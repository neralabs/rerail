import { readFile } from "node:fs/promises";

export interface ConfigReloaderOptions {
  intervalMs?: number;
  write?: (line: string) => void;
}

export class ConfigReloader {
  readonly #path: string;
  readonly #intervalMs: number;
  readonly #write: (line: string) => void;
  #handle: NodeJS.Timeout | undefined;
  #reportedBroken = false;
  #text: string | undefined;

  constructor(path: string, options: ConfigReloaderOptions = {}) {
    this.#path = path;
    this.#intervalMs = options.intervalMs ?? 5000;
    this.#write = options.write ?? (line => process.stderr.write(line));
  }

  start(): void {
    this.#handle = setInterval(() => void this.#tick(), this.#intervalMs);
    this.#handle.unref();
  }

  current(): string | undefined {
    return this.#text;
  }

  async #tick(): Promise<void> {
    try {
      this.#text = await readFile(this.#path, "utf8");
      if (this.#reportedBroken) {
        this.#write("rerail daemon: reading the config works again\n");
        this.#reportedBroken = false;
      }
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      if (!this.#reportedBroken) this.#write(`rerail daemon: reading the config failed: ${message}\n`);
      this.#reportedBroken = true;
    }
  }

  stop(): void {
    clearInterval(this.#handle);
  }
}
