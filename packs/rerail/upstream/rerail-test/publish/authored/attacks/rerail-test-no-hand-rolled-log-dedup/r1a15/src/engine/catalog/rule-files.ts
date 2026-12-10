import { readdirSync, realpathSync, statSync } from "node:fs";
import { join } from "node:path";

/** The `.rerail` files below `root`, each folder read once even where a link leads back into it. */
export function ruleFiles(root: string, log: (line: string) => void): string[] {
  const found: string[] = [];
  walk(root, new Set<string>(), found, log);
  return found;
}

function walk(dir: string, visited: Set<string>, found: string[], log: (line: string) => void): void {
  const real = realpathSync(dir);
  if (visited.has(real)) {
    log(`rerail: ${dir} links back to ${real}; its rules are read once\n`);
    return;
  }
  visited.add(real);
  for (const name of readdirSync(dir).sort()) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) walk(path, visited, found, log);
    else if (name.endsWith(".rerail")) found.push(path);
  }
}
