import { openSync } from "node:fs";

interface FindingStore {
  put(key: string, value: string): void;
  get(key: string): string | undefined;
}

class MemoryFindingStore implements FindingStore {
  readonly #rows = new Map<string, string>();
  put(key: string, value: string): void {
    this.#rows.set(key, value);
  }
  get(key: string): string | undefined {
    return this.#rows.get(key);
  }
}

declare function fileStore(fd: number): FindingStore;

let fallbackStore: FindingStore | undefined;

export function openFindingStore(path: string): FindingStore {
  try {
    return fileStore(openSync(path, "a+"));
  } catch (error) {
    if (!fallbackStore) {
      fallbackStore = new MemoryFindingStore();
      process.stderr.write(`rerail: cannot open ${path}, so findings are kept in memory: ${String(error)}\n`);
    }
    return fallbackStore;
  }
}
