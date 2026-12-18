/**
 * Decouples the registry's checkout changes (`repository-registry.ts`) from the recorded-rules memo
 * (`recorded-rules.ts`) so callers that only read checkout start state do not pull rule-catalog, Zod, or semver into
 * their bundles.
 */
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
