import { readFileSync } from "node:fs";

export interface Settings {
  readonly intervalMs: number;
  readonly remotes: readonly string[];
}

const defaults: Settings = { intervalMs: 10_000, remotes: [] };

let loadedText: string | undefined;
let settings: Settings = defaults;

function parseSettings(text: string): Settings {
  const parsed = JSON.parse(text) as Partial<Settings>;
  return { ...defaults, ...parsed };
}

/** The settings in `path`, parsed again only when the file's text changed since the last read. */
export function currentSettings(path: string, log: (line: string) => void): Settings {
  const text = readFileSync(path, "utf8");
  if (text !== loadedText) {
    settings = parseSettings(text);
    log(`rerail daemon: settings reloaded from ${path}\n`);
    loadedText = text;
  }
  return settings;
}
