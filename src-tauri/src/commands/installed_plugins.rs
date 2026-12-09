//! IPC commands for the plugins Maestro installed in the past.
//!
//! These commands expose the InstalledPluginsManager to the frontend.

use tauri::{AppHandle, Emitter, State};
use tauri_plugin_store::StoreExt;

use crate::core::installed_plugins_manager::{InstalledPluginsManager, INSTALLED_PLUGINS_KEY};
use crate::core::installed_plugins_models::InstalledPlugin;

/// Store file holding the installed-plugin records. The name is kept from the
/// old marketplace feature: the file already exists on people's computers.
/// Its old `sources` key is neither read nor written.
const INSTALLED_PLUGINS_STORE: &str = "marketplace.json";

/// Saves the installed-plugin records to the Tauri store.
async fn save_installed_plugins(
    app: &AppHandle,
    manager: &InstalledPluginsManager,
) -> Result<(), String> {
    let store = app
        .store(INSTALLED_PLUGINS_STORE)
        .map_err(|e| e.to_string())?;

    let installed = manager.get_installed_plugins();

    store.set(INSTALLED_PLUGINS_KEY, serde_json::json!(installed));
    store.save().map_err(|e| e.to_string())?;

    Ok(())
}

/// Loads the installed-plugin records from the Tauri store.
#[tauri::command]
pub async fn load_installed_plugins(
    app: AppHandle,
    state: State<'_, InstalledPluginsManager>,
) -> Result<(), String> {
    let store = app
        .store(INSTALLED_PLUGINS_STORE)
        .map_err(|e| e.to_string())?;

    state.load_records(store.get(INSTALLED_PLUGINS_KEY));

    Ok(())
}

/// Gets all installed plugins.
#[tauri::command]
pub async fn get_installed_plugins(
    state: State<'_, InstalledPluginsManager>,
) -> Result<Vec<InstalledPlugin>, String> {
    Ok(state.get_installed_plugins())
}

/// Uninstalls a plugin by its installed ID.
#[tauri::command]
pub async fn uninstall_plugin(
    app: AppHandle,
    state: State<'_, InstalledPluginsManager>,
    installed_plugin_id: String,
) -> Result<(), String> {
    state
        .uninstall_plugin(&installed_plugin_id)
        .await
        .map_err(|e| e.to_string())?;

    save_installed_plugins(&app, &state).await?;

    // Emit event
    let _ = app.emit("installed-plugins:uninstalled", &installed_plugin_id);

    Ok(())
}
