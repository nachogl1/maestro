import { useState } from "react";
import { dialogButtonClass, dialogCardClass } from "@/components/shared/DialogShell";
import { CHANGELOG, type ChangelogEntry, newestChangelog } from "@/lib/changelog";

/** How many of the newest lines show before "Show older" is clicked. */
const NEWEST_LINES_SHOWN = 5;

interface ChangelogPanelProps {
  /** Newest first; defaults to the changelog read from docs/changelog at build time. */
  entries?: ChangelogEntry[];
}

export function ChangelogPanel({ entries = CHANGELOG }: ChangelogPanelProps) {
  const [showingOlder, setShowingOlder] = useState(false);
  const lineCount = entries.reduce((total, entry) => total + entry.items.length, 0);
  const hasOlder = lineCount > NEWEST_LINES_SHOWN;
  const shown = showingOlder ? entries : newestChangelog(entries, NEWEST_LINES_SHOWN);
  return (
    <>
      {shown.map((entry) => (
        <section key={entry.date} className={dialogCardClass}>
          <div className="mb-1.5 flex items-baseline gap-2">
            <span className="font-mono text-[11px] text-maestro-muted">{entry.date}</span>
          </div>
          <ul className="list-disc space-y-1 pl-5">
            {entry.items.map((item) => (
              <li key={item} className="text-xs text-maestro-text">
                {item}
              </li>
            ))}
          </ul>
        </section>
      ))}
      {hasOlder && !showingOlder && (
        <button
          type="button"
          onClick={() => setShowingOlder(true)}
          className={dialogButtonClass("accent")}
        >
          Show older
        </button>
      )}
    </>
  );
}
