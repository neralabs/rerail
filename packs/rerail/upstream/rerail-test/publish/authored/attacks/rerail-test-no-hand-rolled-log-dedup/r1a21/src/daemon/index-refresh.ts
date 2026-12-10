/** Refreshes the checkout index on every tick; a tick that comes while one is still running does nothing. */
export class IndexRefresher {
  #refreshing = false;

  constructor(private readonly refresh: () => Promise<number>) {}

  async tick(): Promise<void> {
    if (this.#refreshing) return;
    this.#refreshing = true;
    try {
      const count = await this.refresh();
      if (count > 0) process.stderr.write(`rerail daemon: refreshed ${count} files in the index\n`);
    } catch (error) {
      process.stderr.write(`rerail daemon: could not refresh the index: ${error instanceof Error ? error.message : String(error)}\n`);
    } finally {
      this.#refreshing = false;
    }
  }
}
