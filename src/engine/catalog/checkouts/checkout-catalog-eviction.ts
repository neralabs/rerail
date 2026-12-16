/**
 * Decouples checkout pruning (`repository-registry.ts`) from the worktree rule-pack cache (`worktree-pack.ts`) so
 * callers that only read checkout start state do not pull rule-catalog, Zod, or semver into their bundles.
 */
const listeners: ((checkoutRoot: string) => void)[] = [];

/** Registers a callback to drop cached catalog state whenever a removed checkout is pruned. */
export function onForgetCheckoutCatalog(listener: (checkoutRoot: string) => void): void {
  listeners.push(listener);
}

/** Notifies any loaded catalog caches that `checkoutRoot` was forgotten by checkout pruning. */
export function notifyCheckoutForgotten(checkoutRoot: string): void {
  for (const listener of listeners) listener(checkoutRoot);
}

type RecordingInvalidation = (databasePath: string, checkoutPath?: string) => void;
const recordingListeners: RecordingInvalidation[] = [];

/** Only a process that has read recorded rules can have a memo to clear. */
export function onClearRecordedMemo(listener: RecordingInvalidation): void {
  recordingListeners.push(listener);
}

/** A repository merge invalidates the whole database. A checkout change invalidates just that checkout. */
export function clearRecordedMemo(databasePath: string, checkoutPath?: string): void {
  for (const listener of recordingListeners) listener(databasePath, checkoutPath);
}
