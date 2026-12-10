import { readFileSync } from "node:fs";

export class ManifestReader {
  #warned = false;

  constructor(private readonly path: string) {}

  #say(line: string): void {
    process.stderr.write(`rerail: ${line}\n`);
  }

  read(): Record<string, unknown> | undefined {
    try {
      return JSON.parse(readFileSync(this.path, "utf8")) as Record<string, unknown>;
    } catch (error) {
      if (!this.#warned) {
        this.#warned = true;
        this.#say(`cannot read the manifest ${this.path}: ${(error as Error).message}`);
      }
      return undefined;
    }
  }
}
