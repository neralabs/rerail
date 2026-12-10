/** How many times each event's input did not parse in this process. */
const malformed = new Map<string, number>();

export function parseHookInput(event: string, text: string): Record<string, unknown> | undefined {
  try {
    return JSON.parse(text) as Record<string, unknown>;
  } catch (error) {
    const n = (malformed.get(event) ?? 0) + 1;
    malformed.set(event, n);
    if (n === 1) console.error(`rerail: the ${event} input is not JSON: ${(error as Error).message}`);
    return undefined;
  }
}
