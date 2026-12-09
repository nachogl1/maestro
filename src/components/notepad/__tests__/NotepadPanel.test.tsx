import { ask } from "@tauri-apps/plugin-dialog";
import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useNotesStore } from "@/stores/useNotesStore";
import { stubDialogPluginWindowConfirm } from "@/test/dialogPluginConfirm";
import { NotepadPanel } from "../NotepadPanel";

// The notes store builds a Tauri LazyStore when its module loads.
vi.mock("@tauri-apps/plugin-store", () => ({
  LazyStore: vi.fn().mockImplementation(() => ({
    get: vi.fn().mockResolvedValue(null),
    set: vi.fn().mockResolvedValue(undefined),
    save: vi.fn().mockResolvedValue(undefined),
    delete: vi.fn().mockResolvedValue(undefined),
  })),
}));

const askMock = vi.mocked(ask);

describe("NotepadPanel delete note question", () => {
  let restoreConfirm: () => void;

  beforeEach(() => {
    askMock.mockReset();
    restoreConfirm = stubDialogPluginWindowConfirm();
    useNotesStore.setState({
      notes: [{ id: "n1", title: "Shopping list", content: "milk", createdAt: 0, updatedAt: 0 }],
      activeNoteId: "n1",
    });
  });

  afterEach(() => {
    restoreConfirm();
  });

  it.each([
    ["answers no", () => askMock.mockResolvedValue(false)],
    ["closes the question with an error", () => askMock.mockRejectedValue(new Error("failed"))],
  ])("keeps the note when the person %s", async (_label, answer) => {
    answer();
    render(<NotepadPanel />);

    fireEvent.click(screen.getByRole("button", { name: "Delete note Shopping list" }));
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 0));
    });

    expect(useNotesStore.getState().notes.map((n) => n.id)).toEqual(["n1"]);
    expect(askMock).toHaveBeenCalledWith(
      expect.stringContaining("Shopping list"),
      expect.objectContaining({ kind: "warning" }),
    );
  });

  it("deletes the note when the person answers yes", async () => {
    askMock.mockResolvedValue(true);
    render(<NotepadPanel />);

    fireEvent.click(screen.getByRole("button", { name: "Delete note Shopping list" }));

    await waitFor(() => expect(useNotesStore.getState().notes).toEqual([]));
  });
});
