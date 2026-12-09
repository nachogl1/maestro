/**
 * Thin wrappers around Tauri `invoke` for the plugins Maestro installed in the past.
 *
 * Each function maps 1:1 to a Rust `#[tauri::command]` handler.
 */

import { invoke } from "@tauri-apps/api/core";
import type { InstalledPlugin } from "@/types/installedPlugins";

/**
 * Loads the persisted installed-plugin records from the store.
 */
export async function loadInstalledPlugins(): Promise<void> {
  return invoke("load_installed_plugins");
}

/**
 * Gets all installed plugins.
 */
export async function getInstalledPlugins(): Promise<InstalledPlugin[]> {
  return invoke<InstalledPlugin[]>("get_installed_plugins");
}

/**
 * Uninstalls a plugin by its installed ID.
 */
export async function uninstallPlugin(installedPluginId: string): Promise<void> {
  return invoke("uninstall_plugin", { installedPluginId });
}
