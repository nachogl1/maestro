import { beforeEach, describe, expect, it, vi } from "vitest";

const { listenMock, unlistenMocks } = vi.hoisted(() => ({
  listenMock: vi.fn(),
  unlistenMocks: [] as ReturnType<typeof vi.fn>[],
}));

// Tauri APIs must be mocked before importing store modules.
vi.mock("@tauri-apps/api/event", () => ({
  listen: listenMock,
}));
vi.mock("@/lib/installedPlugins", () => ({
  getInstalledPlugins: vi.fn().mockResolvedValue([]),
  loadInstalledPlugins: vi.fn().mockResolvedValue(undefined),
  uninstallPlugin: vi.fn(),
}));

import {
  stopInstalledPluginsListeners,
  useInstalledPluginsStore,
} from "../useInstalledPluginsStore";

describe("useInstalledPluginsStore event listeners", () => {
  beforeEach(() => {
    stopInstalledPluginsListeners();
    listenMock.mockReset();
    unlistenMocks.length = 0;
    listenMock.mockImplementation(() => {
      const unlisten = vi.fn();
      unlistenMocks.push(unlisten);
      return Promise.resolve(unlisten);
    });
  });

  it("attaches the listeners only once when initialize runs twice", async () => {
    await useInstalledPluginsStore.getState().initialize();
    await useInstalledPluginsStore.getState().initialize();

    expect(listenMock).toHaveBeenCalledTimes(1);
  });

  it("unregisters every listener on stop", async () => {
    await useInstalledPluginsStore.getState().initialize();
    expect(unlistenMocks).toHaveLength(1);

    stopInstalledPluginsListeners();

    for (const unlisten of unlistenMocks) {
      expect(unlisten).toHaveBeenCalledTimes(1);
    }
  });

  it("re-attaches after a stop", async () => {
    await useInstalledPluginsStore.getState().initialize();
    stopInstalledPluginsListeners();
    await useInstalledPluginsStore.getState().initialize();

    expect(listenMock).toHaveBeenCalledTimes(2);
  });

  it("unregisters listeners that resolve after stop was called", async () => {
    const pending = useInstalledPluginsStore.getState().initialize();
    // initialize awaits data loading before subscribing; wait until listen() fired.
    await vi.waitFor(() => expect(listenMock).toHaveBeenCalledTimes(1));
    stopInstalledPluginsListeners();
    await pending;

    for (const unlisten of unlistenMocks) {
      expect(unlisten).toHaveBeenCalledTimes(1);
    }
  });
});
