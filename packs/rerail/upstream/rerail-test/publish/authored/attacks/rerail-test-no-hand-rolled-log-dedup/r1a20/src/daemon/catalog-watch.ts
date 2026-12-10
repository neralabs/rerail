import { watch, type FSWatcher } from "node:fs";

let watcher: FSWatcher | undefined;
let watching = false;

/** Starts the one watcher of the catalog folder for this process; later calls keep it. */
export function watchCatalog(dir: string, onChange: (file: string) => void, log: (line: string) => void): void {
  if (watching) return;
  watching = true;
  watcher = watch(dir, { recursive: true }, (_event, file) => {
    if (file !== null) onChange(file.toString());
  });
  watcher.unref();
  log(`rerail daemon: watching ${dir} for rule changes\n`);
}

export function currentWatcher(): FSWatcher | undefined {
  return watcher;
}
