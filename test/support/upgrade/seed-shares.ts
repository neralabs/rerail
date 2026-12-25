/**
 * How `rerail migrate`'s seeded properties (`migrate-properties.ts`) share their seeds between the files of
 * test/upgrade/ that run them. Vitest runs one file's cases one after another on one worker, so each property's seeds
 * are spread over files that CI's shards run side by side; `seed-shares.test.ts` checks that each of those files has a
 * share and that the shares hold every seed once.
 */
import { fileShare } from "../shards/file-share.js";
import { upgradeSeeds } from "./random.js";

/** A seeded property: how many seeds it runs in the fast tier, how many files share them, and file `n`'s name. */
export interface SharedProperty {
  readonly seeds: number;
  readonly files: number;
  file(n: number): string;
}

export const NO_LOSS: SharedProperty = { seeds: 12, files: 3, file: n => `migrate-properties-${n}.test.ts` };
export const CRASH: SharedProperty = { seeds: 4, files: 2, file: n => `migrate-properties-crash-${n}.test.ts` };

/**
 * The seeds of `property` that the file at `url` (its `import.meta.url`) runs. Its name gives its share (`fileShare`):
 * file `n` of `property.files` runs the seeds of `upgradeSeeds(property.seeds)` that leave `n - 1` when divided by the
 * number of files. Each seed falls to one file whatever range `RERAIL_UPGRADE_SEEDS` names, so `<seed>-<seed>` runs
 * that seed alone in the file that failed it, and a file it leaves no seed skips its cases rather than fail for want of
 * one.
 */
export function fileSeeds(property: SharedProperty, url: string): number[] {
  const n = fileShare(url, property.files, property.file);
  return upgradeSeeds(property.seeds).filter(seed => seed % property.files === n - 1);
}
