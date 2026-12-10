/** End a diagnostic sentence without appending punctuation to punctuation it already has. */
export function sentence(text: string): string {
  return /[.!?]\s*$/u.test(text) ? text : `${text}.`;
}
