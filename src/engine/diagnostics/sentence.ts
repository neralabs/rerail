/** End a diagnostic sentence without appending punctuation to punctuation it already has. */
export function sentence(text: string): string {
  const trimmed = text.trimEnd();
  return /[.!?]$/u.test(trimmed) ? trimmed : `${trimmed}.`;
}

/**
 * Join diagnostic reasons into one sentence separated by semicolons, dropping a single closing period from a reason
 * before a semicolon so `a.; b.` never prints. Dots inside quotes (`"no-pass."`) or backticks (`` `.` ``) stay intact.
 */
export function joinReasons(reasons: readonly string[]): string {
  if (reasons.length === 0) return "";
  return sentence(reasons.map(reason => reason.trimEnd().replace(/(?<!\.)\.$/u, "")).join("; "));
}
