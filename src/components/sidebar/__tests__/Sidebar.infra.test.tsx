import { invoke } from "@tauri-apps/api/core";
import { ask } from "@tauri-apps/plugin-dialog";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

// The persisted zustand stores hydrate through the Tauri store plugin at
// import time; happy-dom has no Tauri backend, so stub it out.
vi.mock("@tauri-apps/plugin-store", () => ({
  LazyStore: class {
    async get() {
      return undefined;
    }
    async set() {}
    async save() {}
  },
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn().mockResolvedValue(() => {}),
}));

import { useWorkspaceStore, type WorkspaceTab } from "@/stores/useWorkspaceStore";
import { InfraTab } from "../InfraTab";

const invokeMock = vi.mocked(invoke);
// The desktop app asks through the Tauri dialog plugin, mocked in src/test/setup.ts.
const askMock = vi.mocked(ask);

function buildTab(overrides: Partial<WorkspaceTab> = {}): WorkspaceTab {
  return {
    id: "tab-1",
    name: "maestro",
    projectPath: "C:\\git\\maestro",
    active: true,
    sessionIds: [],
    sessionsLaunched: false,
    workspaceType: "single-repo",
    repositories: [],
    selectedRepoPath: null,
    worktreeBasePath: null,
    ...overrides,
  };
}

const OTHER_PATH = "C:\\git\\other-app";

/** Commands issued for `projectPath`, in call order. */
function invokedPaths(cmd: string): string[] {
  return invokeMock.mock.calls
    .filter(([c]) => c === cmd)
    .map(([, args]) => (args as { projectPath: string }).projectPath);
}

describe("InfraTab (one group per open project)", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    // Stores write these results straight into arrays, so they must resolve
    // to the right shapes, not undefined.
    invokeMock.mockImplementation(async (cmd: string) => {
      switch (cmd) {
        case "get_mcp_status":
          return { servers: [], connectors: [] };
        case "get_project_plugins":
        case "refresh_project_plugins":
          return { skills: [], plugins: [] };
        default:
          return [];
      }
    });
    useWorkspaceStore.setState({
      tabs: [
        buildTab(),
        buildTab({ id: "tab-2", name: "other-app", projectPath: OTHER_PATH, active: false }),
      ],
    });
  });

  it("names a header button per project and expands only the active one", () => {
    render(<InfraTab />);
    expect(screen.getByRole("button", { name: "maestro" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "other-app" })).toBeInTheDocument();
    expect(screen.getAllByText("MCP Servers")).toHaveLength(1);
    expect(screen.getAllByText("Plugins & Skills")).toHaveLength(1);
    expect(screen.getAllByText("Project Context")).toHaveLength(1);
  });

  it("expands a collapsed group on click and collapses the active one", () => {
    render(<InfraTab />);
    fireEvent.click(screen.getByRole("button", { name: "other-app" }));
    expect(screen.getAllByText("MCP Servers")).toHaveLength(2);
    fireEvent.click(screen.getByRole("button", { name: "maestro" }));
    expect(screen.getAllByText("MCP Servers")).toHaveLength(1);
  });

  it("fetches each expanded project's infra by its own path", async () => {
    render(<InfraTab />);
    fireEvent.click(screen.getByRole("button", { name: "other-app" }));
    await waitFor(() => {
      for (const cmd of ["get_mcp_status", "get_project_plugins", "list_context_docs"]) {
        expect(invokedPaths(cmd), cmd).toEqual(
          expect.arrayContaining(["C:\\git\\maestro", OTHER_PATH]),
        );
      }
    });
  });

  // Two Plugins & Skills sections used to race the same installed-plugins
  // fetch and re-trigger each other without end; the tab loads it once instead.
  it("loads the installed plugins once for the whole tab", async () => {
    render(<InfraTab />);
    fireEvent.click(screen.getByRole("button", { name: "other-app" }));
    await waitFor(() => {
      expect(invokedPaths("get_project_plugins")).toHaveLength(2);
    });
    await new Promise((resolve) => setTimeout(resolve, 50));
    const installedCalls = invokeMock.mock.calls.filter(([c]) => c === "get_installed_plugins");
    expect(installedCalls).toHaveLength(1);
  });

  it("tells assistive tech whether a group is expanded", () => {
    render(<InfraTab />);
    expect(screen.getByRole("button", { name: "maestro" })).toHaveAttribute(
      "aria-expanded",
      "true",
    );
    expect(screen.getByRole("button", { name: "other-app" })).toHaveAttribute(
      "aria-expanded",
      "false",
    );
  });

  // A collapsed group's choice must not outlive its tab: closing the project
  // and opening it again as the active one starts it expanded, like any
  // other untouched group.
  it("forgets a collapsed group once its project is closed", () => {
    const { rerender } = render(<InfraTab />);
    fireEvent.click(screen.getByRole("button", { name: "maestro" }));
    expect(screen.queryAllByText("MCP Servers")).toHaveLength(0);
    useWorkspaceStore.setState({
      tabs: [buildTab({ id: "tab-2", name: "other-app", projectPath: OTHER_PATH, active: true })],
    });
    rerender(<InfraTab />);
    useWorkspaceStore.setState({
      tabs: [
        buildTab({ id: "tab-2", name: "other-app", projectPath: OTHER_PATH, active: false }),
        buildTab({ id: "tab-3", active: true }),
      ],
    });
    rerender(<InfraTab />);
    expect(screen.getByRole("button", { name: "maestro" })).toHaveAttribute(
      "aria-expanded",
      "true",
    );
  });

  it("skips a tab that has no project folder", () => {
    useWorkspaceStore.setState({
      tabs: [buildTab(), buildTab({ id: "tab-9", name: "", projectPath: "", active: false })],
    });
    render(<InfraTab />);
    expect(screen.queryAllByRole("button", { expanded: false })).toHaveLength(0);
    expect(screen.getByRole("button", { name: "maestro" })).toBeInTheDocument();
  });

  it("shows the user-level sections without a header when no project is open", () => {
    useWorkspaceStore.setState({ tabs: [] });
    render(<InfraTab />);
    expect(screen.queryByRole("button", { name: "maestro" })).not.toBeInTheDocument();
    expect(screen.getByText("MCP Servers")).toBeInTheDocument();
    expect(screen.getByText("Project Context")).toBeInTheDocument();
  });
});

describe("InfraTab skill deletion", () => {
  const SKILL_NAME = "tidy-notes";

  function mockProjectSkill(skillFilePath: string): void {
    invokeMock.mockImplementation(async (cmd: string) => {
      switch (cmd) {
        case "get_mcp_status":
          return { servers: [], connectors: [] };
        case "get_project_plugins":
        case "refresh_project_plugins":
          return {
            skills: [
              {
                id: `project:${SKILL_NAME}`,
                name: SKILL_NAME,
                description: "",
                icon: null,
                plugin_id: null,
                source: { type: "project" },
                path: skillFilePath,
              },
            ],
            plugins: [],
          };
        default:
          return [];
      }
    });
  }

  /** Opens the Plugins & Skills section and clicks the skill's delete button. */
  async function clickDeleteSkill(): Promise<void> {
    render(<InfraTab />);
    // The section opens from the chevron button just before its label.
    const sectionHeader = screen.getByText("Plugins & Skills").parentElement as HTMLElement;
    fireEvent.click(within(sectionHeader).getAllByRole("button")[0]);
    fireEvent.click(await screen.findByTitle("Delete skill"));
  }

  function deletedSkillPaths(): string[] {
    return invokeMock.mock.calls
      .filter(([c]) => c === "delete_skill")
      .map(([, args]) => (args as { skillPath: string }).skillPath);
  }

  beforeEach(() => {
    invokeMock.mockReset();
    askMock.mockReset();
    useWorkspaceStore.setState({ tabs: [buildTab()] });
  });

  // The backend builds Windows paths with backslashes; cutting only at "/"
  // used to send the SKILL.md path itself, which the backend refuses.
  it.each([
    {
      separator: "backslash",
      skillFilePath: "C:\\git\\maestro\\.claude\\skills\\tidy-notes\\SKILL.md",
      skillDir: "C:\\git\\maestro\\.claude\\skills\\tidy-notes",
    },
    {
      separator: "forward-slash",
      skillFilePath: "/home/dev/maestro/.claude/skills/tidy-notes/SKILL.md",
      skillDir: "/home/dev/maestro/.claude/skills/tidy-notes",
    },
  ])("deletes the skill's folder, not its file, for a $separator path", async ({
    skillFilePath,
    skillDir,
  }) => {
    mockProjectSkill(skillFilePath);
    askMock.mockResolvedValue(true);
    await clickDeleteSkill();
    await waitFor(() => expect(deletedSkillPaths()).toEqual([skillDir]));
  });

  it("asks before deleting and deletes nothing when the question is declined", async () => {
    mockProjectSkill("/home/dev/maestro/.claude/skills/tidy-notes/SKILL.md");
    askMock.mockResolvedValue(false);
    await clickDeleteSkill();
    await waitFor(() => expect(askMock).toHaveBeenCalledTimes(1));
    expect(askMock.mock.calls[0][0]).toContain(SKILL_NAME);
    expect(askMock.mock.calls[0][0]).toContain("cannot be undone");
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(deletedSkillPaths()).toEqual([]);
  });
});

describe("InfraTab plugins", () => {
  const PLUGIN_ID = "legacy:tidy-plugin";
  const PLUGIN_NAME = "tidy-plugin";
  const RECORD_ID = "record-1";

  /**
   * Backend stand-in for one plugin whose source is `marketplace` and whose
   * installed-plugin record sits in the app-data store file. Like the real
   * backend, the record is in the installed list only once the persisted
   * records were loaded, and both disappear once it is uninstalled.
   */
  function mockMarketplacePlugin(): void {
    let loaded = false;
    let uninstalled = false;
    invokeMock.mockImplementation(async (cmd: string) => {
      switch (cmd) {
        case "get_mcp_status":
          return { servers: [], connectors: [] };
        case "load_installed_plugins":
          loaded = true;
          return undefined;
        case "get_installed_plugins":
          return loaded && !uninstalled
            ? [
                {
                  id: RECORD_ID,
                  name: PLUGIN_NAME,
                  version: "1.0.0",
                  source: "marketplace",
                  marketplace_id: "example-marketplace",
                  plugin_id: PLUGIN_ID,
                  install_scope: "user",
                  path: "/home/dev/.claude/plugins/tidy-plugin",
                  installed_at: "2026-01-01T00:00:00Z",
                  updated_at: null,
                  skills: [],
                  commands: [],
                  mcp_servers: [],
                  agents: [],
                  hooks: [],
                  is_enabled: true,
                },
              ]
            : [];
        case "uninstall_plugin":
          uninstalled = true;
          return undefined;
        case "get_project_plugins":
        case "refresh_project_plugins":
          return {
            skills: [],
            plugins: uninstalled
              ? []
              : [
                  {
                    id: PLUGIN_ID,
                    name: PLUGIN_NAME,
                    version: "1.0.0",
                    description: "",
                    icon: null,
                    plugin_source: "marketplace",
                    url: "",
                    cli_id: null,
                    skills: [],
                    mcp_servers: [],
                    hooks: [],
                    enabled_by_default: true,
                    path: null,
                  },
                ],
          };
        default:
          return [];
      }
    });
  }

  /** Opens the Plugins & Skills section from the chevron button before its label. */
  function openPluginsSection(): void {
    const sectionHeader = screen.getByText("Plugins & Skills").parentElement as HTMLElement;
    fireEvent.click(within(sectionHeader).getAllByRole("button")[0]);
  }

  beforeEach(() => {
    invokeMock.mockReset();
    useWorkspaceStore.setState({ tabs: [buildTab()] });
  });

  it("offers no button to add a plugin", () => {
    mockMarketplacePlugin();
    render(<InfraTab />);
    expect(screen.getByTitle("Refresh plugins")).toBeInTheDocument();
    expect(screen.queryByTitle("Add plugin")).not.toBeInTheDocument();
  });

  it("uninstalls a marketplace plugin from its record and refreshes the list", async () => {
    mockMarketplacePlugin();
    render(<InfraTab />);
    openPluginsSection();
    // Wait until the persisted record is in the installed list, as it is after a restart.
    await waitFor(() => {
      const installedCalls = invokeMock.mock.calls.filter(([c]) => c === "get_installed_plugins");
      expect(installedCalls.length).toBeGreaterThan(0);
    });
    fireEvent.click(await screen.findByTitle("Uninstall plugin"));

    await waitFor(() =>
      expect(invokeMock).toHaveBeenCalledWith("uninstall_plugin", {
        installedPluginId: RECORD_ID,
      }),
    );
    await waitFor(() => expect(screen.queryByText(PLUGIN_NAME)).not.toBeInTheDocument());
    const uninstallAt = invokeMock.mock.calls.findIndex(([c]) => c === "uninstall_plugin");
    const refreshedAfter = invokeMock.mock.calls
      .slice(uninstallAt + 1)
      .map(([c]) => c)
      .filter((c) => c === "refresh_project_plugins" || c === "get_installed_plugins");
    expect(refreshedAfter).toEqual(
      expect.arrayContaining(["refresh_project_plugins", "get_installed_plugins"]),
    );
  });
});
