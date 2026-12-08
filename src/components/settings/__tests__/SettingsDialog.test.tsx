import { invoke } from "@tauri-apps/api/core";
import { fireEvent, render, screen, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

// The persisted stores hydrate through the Tauri store plugin and the terminal
// settings store listens for zoom events; happy-dom has no Tauri backend.
vi.mock("@tauri-apps/plugin-store", () => ({
  LazyStore: class {
    async get() {
      return undefined;
    }
    async set() {}
    async save() {}
    async delete() {}
  },
}));
vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn().mockResolvedValue(() => {}),
}));

import { usePrivacySettingsStore } from "@/stores/usePrivacySettingsStore";
import { useTerminalSettingsStore } from "@/stores/useTerminalSettingsStore";
import { useWorkJournalSettingsStore } from "@/stores/useWorkJournalSettingsStore";
import { SettingsDialog } from "../SettingsDialog";

const invokeMock = vi.mocked(invoke);

const SECTION_LABELS = [
  "Appearance",
  "Features",
  "Notifications",
  "Updates",
  "Privacy",
  "Terminal",
  "AI command lines",
  "Work Journal",
  "Keyboard shortcuts",
  "Changelog",
];

function nav(): HTMLElement {
  return screen.getByRole("navigation", { name: "Settings sections" });
}

function openSection(label: string) {
  fireEvent.click(within(nav()).getByRole("button", { name: label }));
}

describe("SettingsDialog", () => {
  beforeEach(() => {
    useTerminalSettingsStore.setState({
      isInitialized: true,
      isLoading: false,
      availableFonts: [],
    });
    // The full Work Journal section shows only once the user turned the journal on.
    useWorkJournalSettingsStore.setState({ enabled: true });
    invokeMock.mockReset();
    invokeMock.mockImplementation(async (cmd: string) => {
      if (cmd === "get_app_version") return "0.3.9";
      if (cmd === "load_work_journal") {
        return { layout_version: 1, pages: {}, deleted_dates: [], settings: {} };
      }
      if (cmd === "work_journal_restore_state") return { canUndo: false };
      return null;
    });
  });

  it("lists every settings section in one menu", () => {
    render(<SettingsDialog onClose={vi.fn()} />);
    expect(screen.getByRole("dialog", { name: "Settings" })).toBeInTheDocument();
    for (const label of SECTION_LABELS) {
      expect(within(nav()).getByRole("button", { name: label })).toBeInTheDocument();
    }
    // Samurai is gone from the app, and its settings section with it.
    expect(within(nav()).queryByRole("button", { name: "Samurai" })).not.toBeInTheDocument();
  });

  it("opens on Appearance and marks it as the current section", () => {
    render(<SettingsDialog onClose={vi.fn()} />);
    expect(within(nav()).getByRole("button", { name: "Appearance" })).toHaveAttribute(
      "aria-current",
      "page",
    );
    expect(screen.getByRole("radio", { name: "Dark" })).toBeInTheDocument();
  });

  it("shows the chosen section and only that one", () => {
    render(<SettingsDialog onClose={vi.fn()} />);
    openSection("Terminal");
    expect(
      within(screen.getByRole("region", { name: "Terminal" })).getByText("Font Family"),
    ).toBeInTheDocument();
    expect(screen.queryByRole("radio", { name: "Dark" })).not.toBeInTheDocument();
    expect(within(nav()).getByRole("button", { name: "Terminal" })).toHaveAttribute(
      "aria-current",
      "page",
    );
  });

  it("describes what the Features and Updates sections really hold", () => {
    render(<SettingsDialog onClose={vi.fn()} />);
    const dialog = screen.getByRole("dialog", { name: "Settings" });
    const cases = [
      { label: "Features", text: "Which tools show in the strip on the left.", gone: /top bar/ },
      {
        label: "Updates",
        text: "Maestro's version, licences and updates.",
        gone: /terminal command/,
      },
    ];
    for (const { label, text, gone } of cases) {
      openSection(label);
      expect(within(dialog).getByText(text)).toBeInTheDocument();
      expect(within(dialog).queryByText(gone)).not.toBeInTheDocument();
    }
  });

  it("holds the settings that used to live in the sidebar and in separate dialogs", async () => {
    render(<SettingsDialog onClose={vi.fn()} />);
    openSection("Features");
    expect(screen.getByRole("switch", { name: "Enable the Work Journal" })).toBeInTheDocument();
    openSection("Notifications");
    expect(screen.getByText("Show notifications")).toBeInTheDocument();
    expect(screen.getByRole("switch", { name: "Toggle notifications" })).toBeInTheDocument();
    expect(screen.getByLabelText("Context alert threshold")).toBeInTheDocument();
    openSection("AI command lines");
    expect(screen.getByText("Custom Flags")).toBeInTheDocument();
    openSection("Updates");
    expect(screen.getByText("Auto-check")).toBeInTheDocument();
    openSection("Keyboard shortcuts");
    expect(screen.getByText("Panels")).toBeInTheDocument();
    openSection("Changelog");
    expect(screen.getAllByText(/^\d{4}-\d{2}-\d{2}$/).length).toBeGreaterThan(0);
    openSection("Work Journal");
    expect(await screen.findByText("Backup folder")).toBeInTheDocument();
  });

  it("Privacy switches each feature that sends conversations to Claude, and points to the Work Journal", async () => {
    usePrivacySettingsStore.setState({ workshop: null, historySummaries: false });
    render(<SettingsDialog onClose={vi.fn()} initialSection="privacy" />);
    const workshop = screen.getByRole("switch", { name: "Workshop" });
    const history = screen.getByRole("switch", { name: "History summaries" });
    expect(workshop).toHaveAttribute("aria-checked", "false");
    expect(history).toHaveAttribute("aria-checked", "false");

    fireEvent.click(workshop);

    expect(usePrivacySettingsStore.getState().workshop).toBe(true);
    expect(usePrivacySettingsStore.getState().historySummaries).toBe(false);
    expect(invokeMock).toHaveBeenCalledWith("set_privacy_consent", {
      workshop: true,
      historySummaries: false,
    });
    expect(workshop).toHaveAttribute("aria-checked", "true");

    fireEvent.click(screen.getByRole("button", { name: "Settings → Work Journal" }));
    expect(await screen.findByText("Backup folder")).toBeInTheDocument();
  });

  it("Privacy lists the usage bar switch first, on with no stored choice, and switches it off", () => {
    usePrivacySettingsStore.setState({ usageBar: null });
    render(<SettingsDialog onClose={vi.fn()} initialSection="privacy" />);
    const switches = screen.getAllByRole("switch");
    expect(switches.map((s) => s.getAttribute("aria-label"))).toEqual([
      "Usage bar",
      "Workshop",
      "History summaries",
    ]);
    expect(screen.getByText(/sends only your Claude login/)).toBeInTheDocument();
    expect(switches[0]).toHaveAttribute("aria-checked", "true");

    fireEvent.click(switches[0]);

    expect(usePrivacySettingsStore.getState().usageBar).toBe(false);
    expect(invokeMock).toHaveBeenCalledWith("set_usage_bar_allowed", { allowed: false });
    expect(switches[0]).toHaveAttribute("aria-checked", "false");
  });

  it("can open straight at a given section", async () => {
    render(<SettingsDialog onClose={vi.fn()} initialSection="work-journal" />);
    expect(await screen.findByText("Backup folder")).toBeInTheDocument();
    expect(within(nav()).getByRole("button", { name: "Work Journal" })).toHaveAttribute(
      "aria-current",
      "page",
    );
  });

  it("switches the theme from the Appearance section", () => {
    const onToggleTheme = vi.fn();
    render(<SettingsDialog onClose={vi.fn()} theme="dark" onToggleTheme={onToggleTheme} />);
    expect(screen.getByRole("radio", { name: "Dark" })).toBeChecked();
    fireEvent.click(screen.getByRole("radio", { name: "Dark" }));
    expect(onToggleTheme).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("radio", { name: "Light" }));
    expect(onToggleTheme).toHaveBeenCalledTimes(1);
  });

  it("renders at the top level of the document, above the terminal area", () => {
    const { container } = render(
      <div data-testid="host">
        <SettingsDialog onClose={vi.fn()} />
      </div>,
    );
    const dialog = screen.getByRole("dialog", { name: "Settings" });
    expect(container.querySelector('[data-testid="host"]')?.contains(dialog)).toBe(false);
    const backdrop = dialog.closest(".fixed");
    expect(backdrop?.parentElement).toBe(document.body);
    expect(backdrop?.className).toContain("z-[100]");
  });

  it("closes from the close button", () => {
    const onClose = vi.fn();
    render(<SettingsDialog onClose={onClose} />);
    fireEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(onClose).toHaveBeenCalledTimes(1);
  });
});
