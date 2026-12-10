const syncing = new Set<string>();

export interface Puller {
  pull(root: string): Promise<void>;
}

/** Pulls the checkout at `root`; a second sync of the same checkout while one runs is skipped and said. */
export async function syncCheckout(root: string, puller: Puller, log: (line: string) => void): Promise<boolean> {
  if (syncing.has(root)) {
    log(`rerail: ${root} is already syncing, so this sync is skipped\n`);
    return false;
  }
  syncing.add(root);
  try {
    await puller.pull(root);
    return true;
  } catch (error) {
    log(`rerail: could not sync ${root}: ${error instanceof Error ? error.message : String(error)}\n`);
    return false;
  } finally {
    syncing.delete(root);
  }
}
