import { watch, type FSWatcher } from "node:fs";

export interface WatchTarget {
  readonly root: string;
  readonly onChange: (path: string) => void;
}

const seenWatchErrors = new Set<string>();

function describe(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function noteWatchError(root: string, error: unknown): void {
  const text = describe(error);
  if (seenWatchErrors.has(text)) return;
  seenWatchErrors.add(text);
  console.error(`rerail: watching ${root} failed: ${text}`);
}

export function startWatching(target: WatchTarget): FSWatcher | undefined {
  try {
    const watcher = watch(target.root, { recursive: true }, (_event, file) => {
      if (file) target.onChange(file.toString());
    });
    watcher.on("error", (error) => noteWatchError(target.root, error));
    return watcher;
  } catch (error) {
    noteWatchError(target.root, error);
    return undefined;
  }
}
