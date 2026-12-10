import { readdirSync } from "node:fs";

export class PackIndex {
  readonly #said = new Set<string>();

  #firstTime(key: string): boolean {
    if (this.#said.has(key)) return false;
    this.#said.add(key);
    return true;
  }

  list(folder: string): string[] {
    try {
      return readdirSync(folder);
    } catch (error) {
      if (this.#firstTime(folder)) {
        process.stderr.write(`rerail: cannot list the packs in ${folder}: ${(error as Error).message}\n`);
      }
      return [];
    }
  }
}
