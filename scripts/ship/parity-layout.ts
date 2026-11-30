// Where the parity checks (scripts/ship/parity.ts) find a pack's rules both ways: each rule's original JSON document
// and its `.rerail` translation. The shipped rules are the translations (`packs/<pack>/rules/<id>.rerail`, a rule's
// other documents `<id>.<part>.rerail` beside it, the pack's own include tables under `rules/lib/`) and the originals
// are pinned at `docs/rule-syntax/packs/<pack>/originals/<id>.json`. Until a pack has an `originals/` directory its
// rules are still the JSON documents (`packs/<pack>/rules/<id>.json`) and its translations sit, tables among them, in
// `docs/rule-syntax/packs/<pack>/`.

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

/** This checkout's root. */
export const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");

/** A `.rerail` document's `.policy` line: the id of the rule it is a document of. A file without one is a table others include. */
const POLICY_LINE = /^\.policy\s+"([^"]+)"/m;

/** Where one pack's originals and translations are. */
export interface PackLayout {
  pack: string;
  /** The directory holding each original as `<id>.json`. */
  originals: string;
  /** The directory holding the translations: each rule's documents, and the tables they include (in `lib/` once shipped). */
  translations: string;
}

/** The translations of a pack before its switch, and its notes: `docs/rule-syntax/packs/<pack>/`. */
const translationsDirectory = (root: string, pack: string): string => join(root, "docs", "rule-syntax", "packs", pack);

/** Where `pack`'s originals and translations are in the checkout at `root`. */
export function packLayout(root: string, pack: string): PackLayout {
  const pinned = join(translationsDirectory(root, pack), "originals");
  if (existsSync(pinned)) return { pack, originals: pinned, translations: join(root, "packs", pack, "rules") };
  return { pack, originals: join(root, "packs", pack, "rules"), translations: translationsDirectory(root, pack) };
}

/** The ids of the pack's originals, sorted. */
export function originalIds(layout: PackLayout): string[] {
  if (!existsSync(layout.originals)) return [];
  return readdirSync(layout.originals).filter((name) => name.endsWith(".json")).map((name) => name.slice(0, -".json".length)).sort();
}

/** The original of rule `id`. */
export function originalPath(layout: PackLayout, id: string): string {
  return join(layout.originals, `${id}.json`);
}

/** The packs of the checkout that have originals to compare with their translations: each pack with a pack.json, some original, and some translation. */
export function parityPacks(root: string): string[] {
  const packs = join(root, "packs");
  return readdirSync(packs, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && existsSync(join(packs, entry.name, "pack.json")))
    .map((entry) => entry.name)
    .filter((pack) => {
      const layout = packLayout(root, pack);
      return originalIds(layout).length > 0 && translationFiles(layout).size > 0;
    })
    .sort();
}

/** Every `.rerail` file under `directory` (its subdirectories too), as paths relative to it with `/` separators, sorted. */
function rerailFilesUnder(directory: string): string[] {
  if (!existsSync(directory)) return [];
  return readdirSync(directory, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile() && entry.name.endsWith(".rerail"))
    .map((entry) => relative(directory, join(entry.parentPath, entry.name)).split(sep).join("/"))
    .sort();
}

/** The `.policy` id `path`'s text names; undefined for a table. */
export function policyOf(path: string): string | undefined {
  return POLICY_LINE.exec(readFileSync(path, "utf8"))?.[1];
}

/**
 * Each rule's translation files (absolute paths), by its id: its document `<id>.rerail` first, then its parts, sorted.
 * A rule's documents sit at the top of the translations directory; `lib/` holds tables only.
 */
export function translationFiles(layout: PackLayout): Map<string, string[]> {
  const out = new Map<string, string[]>();
  for (const name of rerailFilesUnder(layout.translations).filter((file) => !file.includes("/"))) {
    const path = join(layout.translations, name);
    const policy = policyOf(path);
    if (policy === undefined) continue;
    const list = out.get(policy) ?? [];
    list.push(path);
    out.set(policy, list);
  }
  for (const [policy, files] of out) {
    const first = files.findIndex((file) => basename(file) === `${policy}.rerail`);
    if (first > 0) files.unshift(...files.splice(first, 1));
  }
  return out;
}

/** The tables the translations include: every `.rerail` file of the translations directory with no `.policy` line, relative to it. */
export function translationTables(layout: PackLayout): string[] {
  return rerailFilesUnder(layout.translations).filter((file) => policyOf(join(layout.translations, file)) === undefined);
}
