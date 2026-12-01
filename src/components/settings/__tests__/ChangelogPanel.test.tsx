import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { CHANGELOG, type ChangelogEntry } from "@/lib/changelog";
import { ChangelogPanel } from "../ChangelogPanel";

/** Settings → Changelog shows this many of the newest lines until "Show older" is clicked. */
const NEWEST_SHOWN = 5;

function shownLines(): string[] {
  return screen.getAllByRole("listitem").map((item) => item.textContent ?? "");
}

describe("ChangelogPanel", () => {
  it("shows the 5 newest lines under their day headings, and Show older reveals every day", () => {
    render(<ChangelogPanel />);
    const allLines = CHANGELOG.flatMap((entry) => entry.items);
    expect(allLines.length).toBeGreaterThan(NEWEST_SHOWN);

    expect(shownLines()).toEqual(allLines.slice(0, NEWEST_SHOWN));
    expect(screen.getByText(CHANGELOG[0].date)).toBeTruthy();
    expect(screen.queryByText(CHANGELOG[CHANGELOG.length - 1].date)).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Show older" }));

    for (const entry of CHANGELOG) {
      expect(screen.getByText(entry.date)).toBeTruthy();
    }
    expect(shownLines()).toEqual(allLines);
    expect(screen.queryByRole("button", { name: "Show older" })).toBeNull();
  });

  it("keeps a day heading over the newest lines it holds and drops days with none shown", () => {
    const entries: ChangelogEntry[] = [
      { date: "2026-10-22", items: ["Line 1.", "Line 2.", "Line 3."] },
      { date: "2026-10-21", items: ["Line 4.", "Line 5.", "Line 6."] },
      { date: "2026-10-20", items: ["Line 7."] },
    ];
    render(<ChangelogPanel entries={entries} />);
    expect(shownLines()).toEqual(["Line 1.", "Line 2.", "Line 3.", "Line 4.", "Line 5."]);
    expect(screen.getByText("2026-10-22")).toBeTruthy();
    expect(screen.getByText("2026-10-21")).toBeTruthy();
    expect(screen.queryByText("2026-10-20")).toBeNull();
  });

  it.each([
    ["exactly 5 lines", [{ date: "2026-10-22", items: ["A.", "B.", "C.", "D.", "E."] }]],
    ["fewer than 5 lines", [{ date: "2026-10-22", items: ["A."] }]],
  ])("shows every line and no Show older button with %s", (_label, entries) => {
    render(<ChangelogPanel entries={entries} />);
    expect(shownLines()).toEqual(entries[0].items);
    expect(screen.queryByRole("button", { name: "Show older" })).toBeNull();
  });
});
