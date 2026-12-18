/**
 * Folders as values, for the upgrade path's property tests: a tree is written from a map of entries, and read back as
 * one, every file by its bytes and every symbolic link by its target, so two runs compare byte for byte.
 */
import { lstatSync, mkdirSync, readdirSync, readFileSync, readlinkSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

/** A file's text, or a symbolic link's target. */
export type TreeEntry = string | { readonly link: string };

/** A tree: each entry by its path, `/`-separated and relative to the tree's root. A folder ends with `/`. */
export type Tree = Readonly<Record<string, TreeEntry>>;

/** Writes `tree` under `root`. */
export function writeTree(root: string, tree: Tree): void {
  for (const [path, entry] of Object.entries(tree)) {
    const at = join(root, ...path.split("/"));
    if (path.endsWith("/")) {
      mkdirSync(at, { recursive: true });
      continue;
    }
    mkdirSync(dirname(at), { recursive: true });
    if (typeof entry === "string") writeFileSync(at, entry);
    else symlinkSync(entry.link, at);
  }
}

/**
 * The tree under `root` as {@link writeTree} writes one, folders that hold nothing among them, leaving out what
 * `skip` names (by its path); `.git` is always left out. Paths sort by code unit, so a read is the same on every
 * platform and file system.
 */
export function readTree(root: string, skip: (path: string) => boolean = () => false): Record<string, TreeEntry> {
  const tree: Record<string, TreeEntry> = {};
  const walk = (folder: string, prefix: string): void => {
    const names = readdirSync(folder).sort();
    if (names.length === 0 && prefix !== "") tree[prefix] = "";
    for (const name of names) {
      const path = `${prefix}${name}`;
      if (name === ".git" || skip(path)) continue;
      const at = join(folder, name);
      const info = lstatSync(at);
      if (info.isSymbolicLink()) tree[path] = { link: readlinkSync(at) };
      else if (info.isDirectory()) walk(at, `${path}/`);
      else tree[path] = readFileSync(at, "latin1");
    }
  };
  walk(root, "");
  return Object.fromEntries(Object.entries(tree).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)));
}

/** The entries in which `after` differs from `before`, one line each: what was added, removed or changed. */
export function treeChanges(before: Tree, after: Tree): string[] {
  const paths = [...new Set([...Object.keys(before), ...Object.keys(after)])].sort();
  const shown = (entry: TreeEntry): string => (typeof entry === "string" ? JSON.stringify(entry.length > 200 ? `${entry.slice(0, 200)}…` : entry) : `-> ${entry.link}`);
  return paths.flatMap(path => {
    const was = before[path];
    const is = after[path];
    if (was === undefined) return [`+ ${path} ${shown(is!)}`];
    if (is === undefined) return [`- ${path}`];
    return JSON.stringify(was) === JSON.stringify(is) ? [] : [`~ ${path} ${shown(was)} => ${shown(is)}`];
  });
}
