import { ask } from "@tauri-apps/plugin-dialog";
import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { GraphNode } from "../../../lib/graphLayout";
import { useGitStore } from "../../../stores/useGitStore";
import { stubDialogPluginWindowConfirm } from "../../../test/dialogPluginConfirm";
import { GitGraphPanel } from "../GitGraphPanel";

const COMMIT_HASH = "0123456789abcdef0123456789abcdef01234567";

const commitNode: GraphNode = {
  commit: {
    hash: COMMIT_HASH,
    short_hash: "0123456",
    parent_hashes: [],
    author_name: "Test Author",
    author_email: "author@example.com",
    timestamp: 1_700_000_000,
    summary: "Add the widget",
  },
  column: 0,
  row: 0,
  parentConnections: [],
  railColor: "#888888",
};

// The commit graph needs a real repository; a stand-in list that selects one
// commit is enough to open the commit's detail panel with its Checkout button.
vi.mock("../GitPanelContent", () => ({
  GitPanelContent: ({ onSelectCommit }: { onSelectCommit: (node: GraphNode) => void }) => (
    <button type="button" onClick={() => onSelectCommit(commitNode)}>
      Select commit
    </button>
  ),
}));

describe("GitGraphPanel checkout commit question", () => {
  let restoreConfirm: () => void;
  const checkoutBranch = vi.fn().mockResolvedValue(undefined);

  beforeEach(() => {
    vi.mocked(ask).mockReset();
    checkoutBranch.mockClear();
    restoreConfirm = stubDialogPluginWindowConfirm();
    useGitStore.setState({ checkoutBranch, getCommitFiles: vi.fn().mockResolvedValue([]) });
  });

  afterEach(() => {
    restoreConfirm();
  });

  const renderAndClickCheckout = () => {
    render(
      <GitGraphPanel
        open
        repoPath="/repo"
        currentBranch="main"
        repositories={[]}
        workspaceType="single-repo"
        onRepoChange={vi.fn()}
        activeTab="commits"
        onActiveTabChange={vi.fn()}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: "Select commit" }));
    fireEvent.click(screen.getByRole("button", { name: "Checkout" }));
  };

  it.each([
    ["answers no", () => vi.mocked(ask).mockResolvedValue(false)],
    [
      "closes the question with an error",
      () => vi.mocked(ask).mockRejectedValue(new Error("failed")),
    ],
  ])("stays on the current branch when the person %s", async (_label, answer) => {
    answer();
    renderAndClickCheckout();
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 0));
    });

    expect(checkoutBranch).not.toHaveBeenCalled();
    expect(ask).toHaveBeenCalledWith(
      expect.stringContaining("detached HEAD"),
      expect.objectContaining({ kind: "warning" }),
    );
  });

  it("checks out the commit when the person answers yes", async () => {
    vi.mocked(ask).mockResolvedValue(true);
    renderAndClickCheckout();

    await waitFor(() => expect(checkoutBranch).toHaveBeenCalledWith("/repo", COMMIT_HASH));
  });
});
