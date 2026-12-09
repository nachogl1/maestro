import { vi } from "vitest";

/**
 * In the desktop app the Tauri dialog plugin replaces `window.confirm` with an
 * async function. Its Promise is truthy before it settles, so code that reads
 * `window.confirm(...)` as true/false goes ahead as if the person said yes.
 * Installing the same shape here makes a return to `window.confirm` fail the
 * "answer no" tests the way it fails in the app. Returns a restore function.
 */
export function stubDialogPluginWindowConfirm(): () => void {
  const original = window.confirm;
  window.confirm = vi.fn().mockResolvedValue(false) as unknown as typeof window.confirm;
  return () => {
    window.confirm = original;
  };
}
