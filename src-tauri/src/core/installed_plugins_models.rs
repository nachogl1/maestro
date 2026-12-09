//! Data models for the installed-plugin records.
//!
//! Maestro keeps one record per plugin it installed in the past, under the
//! `installed_plugins` key of the app-data store file `marketplace.json`.
//! Their serialized shape is data already on people's computers, so it does
//! not change.

use serde::{Deserialize, Serialize};

/// Installation scope for plugins.
///
/// Determines where the plugin is installed and who has access to it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InstallScope {
    /// Installed to ~/.claude/plugins/ - available to all projects for this user.
    #[default]
    User,
    /// Installed to <project>/.claude/plugins/ - available to this project only.
    Project,
    /// Installed to <project>/.claude.local/plugins/ - local to this machine/project.
    Local,
}

/// Source of an installed plugin.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "source", rename_all = "lowercase")]
pub enum InstalledPluginSource {
    /// Installed from a marketplace: the source value `marketplace`, kept
    /// because existing records carry it.
    Marketplace {
        /// ID of the marketplace the plugin came from.
        marketplace_id: String,
        /// Original plugin ID in that marketplace.
        plugin_id: String,
    },
    /// Installed manually from a Git repository.
    Git {
        /// Repository URL.
        repository_url: String,
    },
    /// Installed from a local directory.
    Local {
        /// Original source path.
        source_path: String,
    },
}

/// A plugin that has been installed locally.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledPlugin {
    /// Unique identifier.
    pub id: String,
    /// Human-readable name.
    pub name: String,
    /// Installed version string.
    pub version: String,
    /// Source of the installation.
    #[serde(flatten)]
    pub source: InstalledPluginSource,
    /// Installation scope (user, project, local).
    pub install_scope: InstallScope,
    /// Path to the installed plugin directory.
    pub path: String,
    /// ISO8601 timestamp of installation.
    pub installed_at: String,
    /// ISO8601 timestamp of last update (if any).
    pub updated_at: Option<String>,
    /// IDs of skills provided by this plugin.
    pub skills: Vec<String>,
    /// Names of commands provided by this plugin.
    pub commands: Vec<String>,
    /// Names of MCP servers provided by this plugin.
    pub mcp_servers: Vec<String>,
    /// Names of agents provided by this plugin.
    pub agents: Vec<String>,
    /// Names of hooks provided by this plugin.
    pub hooks: Vec<String>,
    /// Whether the plugin is enabled.
    pub is_enabled: bool,
}
