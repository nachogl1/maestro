/**
 * TypeScript types for the plugins Maestro installed in the past.
 * These match the Rust models in installed_plugins_models.rs.
 */

/** Installation scope for plugins. */
export type InstallScope = "user" | "project" | "local";

/** Source of an installed plugin - marketplace variant (the kept source value `marketplace`). */
export interface MarketplaceInstalledSource {
  source: "marketplace";
  /** ID of the marketplace the plugin came from. */
  marketplace_id: string;
  /** Original plugin ID in that marketplace. */
  plugin_id: string;
}

/** Source of an installed plugin - git variant. */
export interface GitInstalledSource {
  source: "git";
  /** Repository URL. */
  repository_url: string;
}

/** Source of an installed plugin - local variant. */
export interface LocalInstalledSource {
  source: "local";
  /** Original source path. */
  source_path: string;
}

/** Union of all installed plugin sources. */
export type InstalledPluginSource =
  | MarketplaceInstalledSource
  | GitInstalledSource
  | LocalInstalledSource;

/** A plugin that has been installed locally. */
export interface InstalledPlugin {
  /** Unique identifier. */
  id: string;
  /** Human-readable name. */
  name: string;
  /** Installed version string. */
  version: string;
  /** Source of the installation. */
  source: InstalledPluginSource["source"];
  /** Additional source details based on source type. */
  marketplace_id?: string;
  plugin_id?: string;
  repository_url?: string;
  source_path?: string;
  /** Installation scope (user, project, local). */
  install_scope: InstallScope;
  /** Path to the installed plugin directory. */
  path: string;
  /** ISO8601 timestamp of installation. */
  installed_at: string;
  /** ISO8601 timestamp of last update (if any). */
  updated_at: string | null;
  /** IDs of skills provided by this plugin. */
  skills: string[];
  /** Names of commands provided by this plugin. */
  commands: string[];
  /** Names of MCP servers provided by this plugin. */
  mcp_servers: string[];
  /** Names of agents provided by this plugin. */
  agents: string[];
  /** Names of hooks provided by this plugin. */
  hooks: string[];
  /** Whether the plugin is enabled. */
  is_enabled: boolean;
}
