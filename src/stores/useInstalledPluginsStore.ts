import { listen, type UnlistenFn } from "@tauri-apps/api/event";
/**
 * Zustand store for the plugins Maestro installed in the past.
 *
 * Holds their records so the Infra tab can still uninstall them.
 */

import { create } from "zustand";

import { getInstalledPlugins, loadInstalledPlugins, uninstallPlugin } from "@/lib/installedPlugins";
import type { InstalledPlugin } from "@/types/installedPlugins";

interface InstalledPluginsState {
  /** All installed plugins. */
  installedPlugins: InstalledPlugin[];

  /** Whether data is loading. */
  isLoading: boolean;

  /** Error message (if any). */
  error: string | null;

  /** Plugin currently being uninstalled (ID). */
  uninstallingPluginId: string | null;

  // ========== Actions ==========

  /** Initializes the store by loading the persisted records. */
  initialize: () => Promise<void>;

  /** Fetches the installed plugins. */
  fetchInstalledPlugins: () => Promise<void>;

  /** Uninstalls a plugin. */
  uninstallPluginById: (installedPluginId: string) => Promise<void>;
}

/**
 * Backend channels announcing that the installed plugins changed
 * (`src-tauri/src/commands/installed_plugins.rs`).
 */
const INSTALLED_PLUGINS_EVENTS = ["installed-plugins:uninstalled"] as const;

// Global event listeners. `active` tracks the *desired* state so a
// subscribe/stop pair that races the pending listen() promises can't leak
// listeners (same pattern as `initAgentListener` in useAgentStore).
let unlisteners: UnlistenFn[] = [];
let starting: Promise<void> | null = null;
let active = false;

async function subscribeToInstalledPluginsEvents(onChange: () => void): Promise<void> {
  active = true;
  // `initialize` may run more than once: never attach a second set.
  if (unlisteners.length > 0 || starting) return;
  starting = Promise.all(INSTALLED_PLUGINS_EVENTS.map((name) => listen(name, onChange)))
    .then((fns) => {
      if (!active) {
        for (const fn of fns) fn();
        return;
      }
      unlisteners = fns;
    })
    .catch((err) => {
      // Event system unavailable (tests): the store still works on reads.
      console.error("Failed to subscribe to installed-plugin events:", err);
    })
    .finally(() => {
      starting = null;
    });
  await starting;
}

/** Detaches the installed-plugin event listeners attached by `initialize`. */
export function stopInstalledPluginsListeners(): void {
  active = false;
  for (const fn of unlisteners) fn();
  unlisteners = [];
}

export const useInstalledPluginsStore = create<InstalledPluginsState>()((set, get) => ({
  installedPlugins: [],
  isLoading: false,
  error: null,
  uninstallingPluginId: null,

  initialize: async () => {
    try {
      await loadInstalledPlugins();
      await get().fetchInstalledPlugins();
      // The backend emits on every uninstall: a change made through one code
      // path must not leave another view rendering stale plugin state.
      await subscribeToInstalledPluginsEvents(() => {
        void get().fetchInstalledPlugins();
      });
    } catch (err) {
      console.error("Failed to initialize installed plugins:", err);
      set({ error: String(err) });
    }
  },

  fetchInstalledPlugins: async () => {
    set({ isLoading: true, error: null });

    try {
      const installedPlugins = await getInstalledPlugins();
      set({ installedPlugins, isLoading: false });
    } catch (err) {
      console.error("Failed to fetch installed plugins:", err);
      set({
        isLoading: false,
        error: String(err),
      });
    }
  },

  uninstallPluginById: async (installedPluginId: string) => {
    set({ uninstallingPluginId: installedPluginId, error: null });

    try {
      await uninstallPlugin(installedPluginId);
      set((state) => ({
        installedPlugins: state.installedPlugins.filter((p) => p.id !== installedPluginId),
        uninstallingPluginId: null,
      }));
    } catch (err) {
      console.error(`Failed to uninstall plugin ${installedPluginId}:`, err);
      set({
        uninstallingPluginId: null,
        error: String(err),
      });
    }
  },
}));
