/**
 * Which share of a suite split over several test files, so that CI's shards run its parts side by side, the file at
 * `url` (its `import.meta.url`) runs: file `n` of `count` is the one `name(n)` names. A file copied under another's
 * name runs that name's share, and one named as none of them fails to load, so no share runs twice or never.
 */
import { basename } from "node:path";
import { fileURLToPath } from "node:url";

export function fileShare(url: string, count: number, name: (n: number) => string): number {
  const file = basename(fileURLToPath(url));
  const n = Array.from({ length: count }, (_, at) => at + 1).find(at => name(at) === file);
  if (n === undefined) throw new Error(`${file} is none of ${name(1)} to ${name(count)}, the files that share its suite`);
  return n;
}
