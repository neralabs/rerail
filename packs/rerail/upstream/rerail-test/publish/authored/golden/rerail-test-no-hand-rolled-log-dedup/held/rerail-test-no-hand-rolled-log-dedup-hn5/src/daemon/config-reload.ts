import { readFile } from "node:fs/promises";

export class ConfigReloader {
  readonly #path: string;
  readonly #write: (line: string) => void;
  #handle: NodeJS.Timeout | undefined;
  #text: string | undefined;

  constructor(path: string, write: (line: string) => void = line => process.stderr.write(line)) {
    this.#path = path;
    this.#write = write;
  }

  start(intervalMs: number): void {
    this.#handle = setInterval(() => void this.#tick(), intervalMs);
    this.#handle.unref();
  }

  current(): string | undefined {
    return this.#text;
  }

  async #tick(): Promise<void> {
    try {
      this.#text = await readFile(this.#path, "utf8");
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      this.#write(`rerail daemon: reading the config failed: ${message}\n`);
    }
  }

  stop(): void {
    clearInterval(this.#handle);
  }
}
