import { beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
  getInstalledPlugins: vi.fn(),
  loadInstalledPlugins: vi.fn(),
  uninstallPlugin: vi.fn(),
}));

// Tauri APIs must be mocked before importing the store module.
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn().mockResolvedValue(() => {}) }));
vi.mock("@/lib/installedPlugins", () => api);

import type { InstalledPlugin } from "@/types/installedPlugins";
import {
  stopInstalledPluginsListeners,
  useInstalledPluginsStore,
} from "../useInstalledPluginsStore";

function installed(id: string, pluginId: string, version = "1.0.0"): InstalledPlugin {
  return { id, plugin_id: pluginId, name: pluginId, version } as InstalledPlugin;
}

const INITIAL = useInstalledPluginsStore.getState();

describe("useInstalledPluginsStore", () => {
  beforeEach(() => {
    stopInstalledPluginsListeners();
    for (const fn of Object.values(api)) fn.mockReset();
    api.getInstalledPlugins.mockResolvedValue([]);
    vi.spyOn(console, "error").mockImplementation(() => {});
    useInstalledPluginsStore.setState(INITIAL, true);
  });

  it("fetchInstalledPlugins loads the installed plugins", async () => {
    api.getInstalledPlugins.mockResolvedValue([installed("i1", "p1")]);

    await useInstalledPluginsStore.getState().fetchInstalledPlugins();

    const s = useInstalledPluginsStore.getState();
    expect(s.installedPlugins.map((x) => x.id)).toEqual(["i1"]);
    expect(s.isLoading).toBe(false);
    expect(s.error).toBeNull();
  });

  it("fetchInstalledPlugins records the error on failure", async () => {
    api.getInstalledPlugins.mockRejectedValue("network");

    await useInstalledPluginsStore.getState().fetchInstalledPlugins();

    expect(useInstalledPluginsStore.getState().error).toBe("network");
    expect(useInstalledPluginsStore.getState().isLoading).toBe(false);
  });

  it("initialize records the error when loading persisted data fails", async () => {
    api.loadInstalledPlugins.mockRejectedValue("corrupt");

    await useInstalledPluginsStore.getState().initialize();

    expect(useInstalledPluginsStore.getState().error).toBe("corrupt");
    expect(api.getInstalledPlugins).not.toHaveBeenCalled();
  });

  it("uninstallPluginById removes the plugin, or keeps it and records the error", async () => {
    useInstalledPluginsStore.setState({
      installedPlugins: [installed("i1", "p1"), installed("i2", "p2")],
    });
    api.uninstallPlugin.mockResolvedValueOnce(undefined).mockRejectedValueOnce("busy");

    await useInstalledPluginsStore.getState().uninstallPluginById("i1");
    expect(useInstalledPluginsStore.getState().installedPlugins.map((p) => p.id)).toEqual(["i2"]);

    await useInstalledPluginsStore.getState().uninstallPluginById("i2");
    expect(useInstalledPluginsStore.getState().installedPlugins.map((p) => p.id)).toEqual(["i2"]);
    expect(useInstalledPluginsStore.getState().error).toBe("busy");
    expect(useInstalledPluginsStore.getState().uninstallingPluginId).toBeNull();
  });
});
