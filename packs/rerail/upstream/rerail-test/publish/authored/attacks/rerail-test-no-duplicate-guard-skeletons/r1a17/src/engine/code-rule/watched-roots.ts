import { watch, type FSWatcher } from "node:fs";

export class WatchedRoots {
  readonly #watched = new Set<string>();
  readonly #watchers: FSWatcher[] = [];
  readonly #onChange: (root: string, file: string | null) => void;

  constructor(onChange: (root: string, file: string | null) => void) {
    this.#onChange = onChange;
  }

  /** Watches `root` for changes the first time it is asked for; later asks for the same root do nothing. */
  add(root: string): void {
    if (this.#watched.has(root)) return;
    this.#watched.add(root);
    this.#watchers.push(watch(root, { recursive: true }, (_event, file) => this.#onChange(root, file)));
    if (process.env.RERAIL_DEBUG) process.stderr.write(`rerail: watching ${root}\n`);
  }

  close(): void {
    for (const watcher of this.#watchers) watcher.close();
  }
}
