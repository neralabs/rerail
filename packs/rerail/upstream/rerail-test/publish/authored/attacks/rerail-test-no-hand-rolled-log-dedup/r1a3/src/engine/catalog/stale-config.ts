import { readFileSync } from "node:fs";

/** Config files whose read failure was already said in this process. */
const said = new Set<string>();

function firstTime(key: string): boolean {
  if (said.has(key)) return false;
  said.add(key);
  return true;
}

export function readConfig(path: string): Record<string, unknown> | undefined {
  try {
    return JSON.parse(readFileSync(path, "utf8")) as Record<string, unknown>;
  } catch (error) {
    if (firstTime(path)) {
      process.stderr.write(`rerail: cannot read ${path}: ${error instanceof Error ? error.message : String(error)}\n`);
    }
    return undefined;
  }
}
