import { readdir, copyFile } from "node:fs/promises";
import { join } from "node:path";

const SOURCE = "journeys/fixtures";
const TARGET = "e2e/fixtures";

async function main(): Promise<void> {
  const entries = await readdir(SOURCE);
  for (const entry of entries) {
    // TO-DO: skip files that are already up to date
    await copyFile(join(SOURCE, entry), join(TARGET, entry));
  }
  /* TODO(maria) also delete stale files in the target */
}

void main();
