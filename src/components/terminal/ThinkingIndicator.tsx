import { memo } from "react";
import { type BackendSessionStatus, isBusyStatus, useSessionStore } from "@/stores/useSessionStore";

/**
 * Human label for every session state.
 *
 * The status dot collapses every state into two colors (busy or waiting on the
 * user), but the text must not: `Starting`, `Done`, `Error` and `Timeout` used to read
 * identically to a genuinely idle agent, and a session with no status at all
 * read as nothing (issue #77). Anything unrecognised — including a status the
 * backend added and the frontend has not learned yet — falls back to "No status
 * reported" rather than an empty label.
 */
const STATUS_LABELS: Record<BackendSessionStatus, string> = {
  Starting: "Starting up",
  Idle: "Idle",
  Working: "Model is thinking",
  NeedsInput: "Awaiting user input",
  Done: "Finished",
  Error: "Errored",
  Timeout: "Startup timed out",
};

export function statusLabel(status: BackendSessionStatus | undefined): string {
  return (status && STATUS_LABELS[status]) || "No status reported";
}

/**
 * Two-state dot color shared by the tab strips and the parked chips: green
 * while the agent is busy (working or starting up), red whenever it waits on
 * the user (asked a question, finished, failed or went idle).
 */
export function sessionDotColor(status: BackendSessionStatus | undefined): string {
  return isBusyStatus(status) ? "bg-maestro-green" : "bg-maestro-accent";
}

/**
 * Live status dot for a session (tab strips): see {@link sessionDotColor}.
 * The red dot pulses when the agent asked an explicit question.
 */
export const SessionStatusDot = memo(function SessionStatusDot({
  sessionId,
  className = "",
}: {
  sessionId: number;
  className?: string;
}) {
  const status = useSessionStore((s) => s.sessions.find((x) => x.id === sessionId)?.status);
  const label = statusLabel(status);
  const color = `${sessionDotColor(status)}${status === "NeedsInput" ? " animate-pulse" : ""}`;
  // Labelled: a bare coloured dot says nothing on hover and nothing at all to a
  // screen reader, which is its own flavour of "blank status" (issue #77).
  return (
    <span
      role="img"
      aria-label={label}
      title={label}
      className={`h-1.5 w-1.5 shrink-0 rounded-full ${color} ${className}`}
    />
  );
});
