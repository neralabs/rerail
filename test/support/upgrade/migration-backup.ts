import { copyFileSync, mkdirSync, readFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";

/** Follow the documented file-rollback records, including paths that did not exist before migration. */
export function restoreMigrationFiles(folder: string): void {
  const manifest = JSON.parse(readFileSync(join(folder, "backup.json"), "utf8")) as {
    files: { original: string; copy: string | null }[];
  };
  for (const { original, copy } of manifest.files) {
    if (copy === null) rmSync(original, { force: true });
    else {
      mkdirSync(dirname(original), { recursive: true });
      copyFileSync(join(folder, copy), original);
    }
  }
}
