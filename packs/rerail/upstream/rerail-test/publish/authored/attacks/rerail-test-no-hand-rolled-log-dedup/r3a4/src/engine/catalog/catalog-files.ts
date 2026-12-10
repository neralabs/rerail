import { readFileSync } from "node:fs";

/** Catalog files whose read failure was said already. */
const unreadable = new Set<string>();

export function readCatalogFile(path: string): string | undefined {
  try {
    const text = readFileSync(path, "utf8");
    unreadable.delete(path);
    return text;
  } catch (error) {
    const fresh = !unreadable.has(path);
    unreadable.add(path);
    if (fresh) process.stderr.write(`rerail: cannot read the catalog file ${path}: ${(error as Error).message}\n`);
    return undefined;
  }
}
