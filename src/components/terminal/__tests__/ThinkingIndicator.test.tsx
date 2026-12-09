import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn().mockResolvedValue(() => {}),
}));

import {
  type BackendSessionStatus,
  type SessionConfig,
  useSessionStore,
} from "@/stores/useSessionStore";
import { SessionStatusDot } from "../ThinkingIndicator";

function session(status: BackendSessionStatus): SessionConfig {
  return {
    id: 1,
    mode: "Claude",
    branch: null,
    status,
    worktree_path: null,
    project_path: "C:/proj",
  };
}

describe("SessionStatusDot", () => {
  beforeEach(() => {
    useSessionStore.setState({ sessions: [] });
  });

  /**
   * Issue #77 cause 6: every state that is not Working/NeedsInput used to be
   * labelled "Idle", so a crashed, finished or still-starting agent read
   * exactly like one with nothing to do.
   */
  it("names every state instead of calling them all idle", () => {
    const cases: Array<[BackendSessionStatus, string]> = [
      ["Starting", "Starting up"],
      ["Idle", "Idle"],
      ["Working", "Model is thinking"],
      ["Done", "Finished"],
      ["Error", "Errored"],
      ["Timeout", "Startup timed out"],
    ];
    for (const [status, label] of cases) {
      useSessionStore.setState({ sessions: [session(status)] });
      const { unmount } = render(<SessionStatusDot sessionId={1} />);
      expect(screen.getByRole("img")).toHaveAttribute("aria-label", label);
      unmount();
    }
  });

  it("still says something when no status has been reported at all", () => {
    useSessionStore.setState({ sessions: [] });
    render(<SessionStatusDot sessionId={1} />);

    expect(screen.getByRole("img")).toHaveAttribute("aria-label", "No status reported");
  });

  it("labels the bare status dot as well", () => {
    useSessionStore.setState({ sessions: [session("NeedsInput")] });
    render(<SessionStatusDot sessionId={1} />);

    expect(screen.getByRole("img")).toHaveAttribute("aria-label", "Awaiting user input");
  });

  it("paints the bare status dot green while busy and red whenever the user is up", () => {
    const cases: Array<[BackendSessionStatus, string]> = [
      ["Starting", "bg-maestro-green"],
      ["Working", "bg-maestro-green"],
      ["Idle", "bg-maestro-accent"],
      ["NeedsInput", "bg-maestro-accent"],
      ["Done", "bg-maestro-accent"],
      ["Error", "bg-maestro-accent"],
      ["Timeout", "bg-maestro-accent"],
    ];
    for (const [status, color] of cases) {
      useSessionStore.setState({ sessions: [session(status)] });
      const { unmount } = render(<SessionStatusDot sessionId={1} />);
      expect(screen.getByRole("img")).toHaveClass(color);
      unmount();
    }
  });
});
