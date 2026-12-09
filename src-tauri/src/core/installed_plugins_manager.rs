//! The plugins Maestro installed in the past, so they can still be uninstalled.
//!
//! Maestro no longer installs plugins; it keeps the records of the ones it
//! installed earlier (persisted under the `installed_plugins` key of the
//! app-data store file `marketplace.json`) and uninstalls them on request.

use std::path::Path;
use std::sync::{PoisonError, RwLock};

use super::installed_plugins_error::{InstalledPluginsError, InstalledPluginsResult};
use super::installed_plugins_models::InstalledPlugin;

/// Key of the installed-plugin records in the store file. Kept as it is:
/// records already on people's computers sit under it.
pub const INSTALLED_PLUGINS_KEY: &str = "installed_plugins";

/// Holds the installed-plugin records in memory.
///
/// Thread-safe via `RwLock`.
#[derive(Default)]
pub struct InstalledPluginsManager {
    /// All installed plugins.
    installed_plugins: RwLock<Vec<InstalledPlugin>>,
}

impl InstalledPluginsManager {
    /// Replaces the records in memory with the persisted ones: the value
    /// stored under [`INSTALLED_PLUGINS_KEY`]. A missing or unreadable value
    /// leaves no records.
    pub fn load_records(&self, records: Option<serde_json::Value>) {
        let installed_plugins = records
            .and_then(|v| serde_json::from_value::<Vec<InstalledPlugin>>(v).ok())
            .unwrap_or_default();

        *self
            .installed_plugins
            .write()
            .unwrap_or_else(PoisonError::into_inner) = installed_plugins;
    }

    /// Uninstalls a plugin by its record ID: drops the record and removes
    /// the plugin's directory.
    pub async fn uninstall_plugin(&self, installed_plugin_id: &str) -> InstalledPluginsResult<()> {
        // Extract the plugin path while holding the lock, then release it
        let plugin_path_string = {
            let mut installed = self
                .installed_plugins
                .write()
                .unwrap_or_else(PoisonError::into_inner);

            let idx = installed
                .iter()
                .position(|p| p.id == installed_plugin_id)
                .ok_or_else(|| {
                    InstalledPluginsError::NotInstalled(installed_plugin_id.to_string())
                })?;

            let plugin = installed.remove(idx);
            plugin.path
        };

        // Remove the plugin directory (lock is released)
        let plugin_path = Path::new(&plugin_path_string);
        if plugin_path.exists() {
            tokio::fs::remove_dir_all(plugin_path).await?;
        }

        Ok(())
    }

    /// Gets all installed plugins.
    pub fn get_installed_plugins(&self) -> Vec<InstalledPlugin> {
        self.installed_plugins
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::installed_plugins_models::{InstallScope, InstalledPluginSource};

    /// A store file as the current version writes it: the old marketplace
    /// `sources` beside the installed-plugin records (one installed from a
    /// marketplace, one from Git). Every name and path is made up.
    const STORE_FILE: &str = r#"{
  "sources": [
    {
      "id": "official-anthropic-claude-code",
      "name": "Claude Code Official",
      "repository_url": "https://github.com/anthropics/claude-code",
      "is_official": true,
      "is_enabled": true,
      "last_fetched": null,
      "last_error": "Invalid JSON: invalid type: map, expected a string"
    }
  ],
  "installed_plugins": [
    {
      "id": "0000000000000000181a2b3c4d5e6f70",
      "name": "example-plugin",
      "version": "1.2.0",
      "source": "marketplace",
      "marketplace_id": "official-anthropic-claude-code",
      "plugin_id": "example-plugin",
      "install_scope": "user",
      "path": "/home/dev/.claude/plugins/example-plugin",
      "installed_at": "2026-01-01T00:00:00Z",
      "updated_at": null,
      "skills": ["example-skill"],
      "commands": [],
      "mcp_servers": [],
      "agents": [],
      "hooks": [],
      "is_enabled": true
    },
    {
      "id": "0000000000000000181a2b3c4d5e6f71",
      "name": "other-plugin",
      "version": "0.1.0",
      "source": "git",
      "repository_url": "https://example.com/other-plugin.git",
      "install_scope": "project",
      "path": "/home/dev/project/.claude/plugins/other-plugin",
      "installed_at": "2026-01-02T00:00:00Z",
      "updated_at": null,
      "skills": [],
      "commands": ["tidy"],
      "mcp_servers": [],
      "agents": [],
      "hooks": [],
      "is_enabled": false
    }
  ]
}"#;

    /// The store file's value under the installed-plugins key.
    fn stored_records(file: &str) -> Option<serde_json::Value> {
        let file: serde_json::Value = serde_json::from_str(file).expect("store file is JSON");
        file.get(INSTALLED_PLUGINS_KEY).cloned()
    }

    #[test]
    fn loads_the_records_the_current_version_wrote_beside_the_old_sources() {
        let manager = InstalledPluginsManager::default();

        manager.load_records(stored_records(STORE_FILE));

        let loaded = manager.get_installed_plugins();
        assert_eq!(loaded.len(), 2);
        let first = &loaded[0];
        assert_eq!(first.id, "0000000000000000181a2b3c4d5e6f70");
        assert_eq!(first.name, "example-plugin");
        assert_eq!(first.path, "/home/dev/.claude/plugins/example-plugin");
        assert_eq!(first.install_scope, InstallScope::User);
        assert_eq!(first.skills, vec!["example-skill".to_string()]);
        assert!(matches!(
            &first.source,
            InstalledPluginSource::Marketplace { marketplace_id, plugin_id }
                if marketplace_id == "official-anthropic-claude-code"
                    && plugin_id == "example-plugin"
        ));
        assert!(matches!(
            &loaded[1].source,
            InstalledPluginSource::Git { repository_url }
                if repository_url == "https://example.com/other-plugin.git"
        ));
    }

    #[tokio::test]
    async fn uninstalls_a_loaded_marketplace_plugin_and_removes_its_folder() {
        let temp = tempfile::tempdir().expect("temp dir");
        let plugin_dir = temp.path().join("example-plugin");
        std::fs::create_dir_all(plugin_dir.join("skills")).expect("plugin dir");
        let mut records = stored_records(STORE_FILE).expect("records");
        records[0]["path"] = serde_json::json!(plugin_dir.to_string_lossy());
        let manager = InstalledPluginsManager::default();
        manager.load_records(Some(records));

        manager
            .uninstall_plugin("0000000000000000181a2b3c4d5e6f70")
            .await
            .expect("uninstalled");

        assert!(!plugin_dir.exists());
        let left: Vec<String> = manager
            .get_installed_plugins()
            .into_iter()
            .map(|p| p.name)
            .collect();
        assert_eq!(left, vec!["other-plugin".to_string()]);
    }
}
