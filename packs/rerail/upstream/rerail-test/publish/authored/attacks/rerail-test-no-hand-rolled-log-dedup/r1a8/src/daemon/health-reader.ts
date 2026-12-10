import { readFileSync } from "node:fs";

const ASK_AGAIN_MS = 30_000;

export interface DaemonHealthFile {
  readonly pid: number;
  readonly startedAt: number;
}

/**
 * Reads daemon.json for the tray. While the file cannot be read the reader stays down and does not touch the disk
 * again until `#askAgainAt`, so a broken home is not read on every tick; the first failure and the recovery are said.
 */
export class DaemonHealthReader {
  #down = false;
  #askAgainAt = 0;

  constructor(readonly path: string, readonly now: () => number = Date.now) {}

  read(): DaemonHealthFile | undefined {
    if (this.#down && this.now() < this.#askAgainAt) return undefined;
    try {
      const health = JSON.parse(readFileSync(this.path, "utf8")) as DaemonHealthFile;
      if (this.#down) process.stderr.write(`rerail: ${this.path} reads again\n`);
      this.#down = false;
      return health;
    } catch (error) {
      if (!this.#down) process.stderr.write(`rerail: cannot read ${this.path}, asking again in ${ASK_AGAIN_MS} ms: ${(error as Error).message}\n`);
      this.#down = true;
      this.#askAgainAt = this.now() + ASK_AGAIN_MS;
      return undefined;
    }
  }
}
