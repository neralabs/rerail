/**
 * Synchronises pending work items.
 * TODO(#42): add exponential backoff on transient failures
 */
export async function syncWork(items: string[]): Promise<number> {
  //todo handle empty batch cleanly
  let done = 0;
  for (const item of items) {
    // TODO(alice) deduplicate before dispatch
    if (!item) continue;
    /* TODO: flush cache after write */
    done += 1;
  }
  // to-do: emit telemetry counter
  // FIXME: remove temporary fallback path
  return done;
}
