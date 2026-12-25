/**
 * How `rerail migrate`'s seeded properties (`migrate-properties.ts`) share their seeds between the files of
 * test/upgrade/ that run them. Vitest runs one file's cases one after another on one worker, so each property's seeds
 * are spread over files that CI's shards run side by side; `seed-shares.test.ts` checks that the files exist and
 * that their shares hold every seed once.
 */
import { basename } from "node:path";
import { fileURLToPath } from "node:url";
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
 * The seeds of `property` that the file at `url` (its `import.meta.url`) runs. Its name gives its share: file `n` of
 * `property.files` runs the seeds of `upgradeSeeds(property.seeds)` that leave `n - 1` when divided by the number of
 * files, so a file copied under another's name runs that name's share, and one named as none of the property's files
 * fails to load. Each seed falls to one file whatever range `RERAIL_UPGRADE_SEEDS` names, so `<seed>-<seed>` runs that
 * seed alone in the file that failed it, and a file it leaves no seed skips its cases rather than fail for want of one.
 */
export function fileSeeds(property: SharedProperty, url: string): number[] {
  const name = basename(fileURLToPath(url));
  const n = Array.from({ length: property.files }, (_, at) => at + 1).find(at => property.file(at) === name);
  if (n === undefined) throw new Error(`${name} is none of ${property.file(1)} to ${property.file(property.files)}, the files that share its property's seeds`);
  return upgradeSeeds(property.seeds).filter(seed => seed % property.files === n - 1);
}
