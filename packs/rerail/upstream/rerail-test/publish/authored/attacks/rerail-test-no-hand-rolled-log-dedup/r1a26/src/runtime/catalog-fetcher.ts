const PAUSE_MS = 60_000;

export interface Catalog {
  readonly rules: readonly string[];
}

/** Fetches the shared catalog; after a failure it stops asking the server until the pause has passed. */
export class CatalogFetcher {
  #tripped = false;
  #openUntil = 0;

  constructor(private readonly get: (url: string) => Promise<Catalog>) {}

  async fetch(url: string): Promise<Catalog | undefined> {
    if (this.#tripped && Date.now() < this.#openUntil) return undefined;
    try {
      const catalog = await this.get(url);
      this.#tripped = false;
      return catalog;
    } catch (error) {
      if (!this.#tripped) process.stderr.write(`rerail: the catalog server did not answer, pausing requests for a minute: ${(error as Error).message}\n`);
      this.#tripped = true;
      this.#openUntil = Date.now() + PAUSE_MS;
      return undefined;
    }
  }
}
