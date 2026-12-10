import { readFileSync } from "node:fs";

export interface DaemonSettings {
  readonly intervalMs: number;
}

let lastText: string | undefined;

/** Applies the settings file when its text changed since the last tick; an unchanged file is not parsed again. */
export function reloadSettings(path: string, apply: (settings: DaemonSettings) => void): void {
  let text: string;
  try {
    text = readFileSync(path, "utf8");
  } catch (error) {
    process.stderr.write(`rerail daemon: cannot read ${path}: ${(error as Error).message}\n`);
    return;
  }
  if (text === lastText) return;
  lastText = text;
  apply(JSON.parse(text) as DaemonSettings);
  process.stderr.write(`rerail daemon: settings reloaded from ${path}\n`);
}
