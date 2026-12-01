// The corpora a pack's rules are compared on both ways, by the translation suite (translations.ts) and the parity
// checks (parity.ts): its examples, its recorded upstream fixtures and its real-code corpora (scripts/ship/corpora.json),
// each prepared and checked against its pin as translations.ts's header describes.

import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { hashTree } from "./corpus-tree.js";
import { EXAMPLES_CORPUS, exampleFiles, FIXTURES_CORPUS, layOutExamples } from "./translations-model.js";

const HERE = dirname(fileURLToPath(import.meta.url));
const SELF = resolve(HERE, "..", "..");
export const MANIFEST = join(HERE, "corpora.json");

/** scripts/ship/corpora.json. */
export interface Manifest {
  format: 1;
  corpora: Record<string, ({ kind: "git"; commit: string; paths: string[] } | { kind: "samples"; pack: string; exclude: string[] }) & { files: number | null; sha256: string | null }>;
  packs: Record<string, string>;
  /** The translation suite's real-code corpora of a pack, where they are not the benchmark's (`packs`). */
  translations?: Record<string, string[]>;
}

/** Why a run cannot go on: the command reports it and exits 2. */
export class Refusal extends Error {}

export function refuse(message: string): never {
  throw new Refusal(message);
}

export function readJson<T>(path: string): T {
  return JSON.parse(readFileSync(path, "utf8")) as T;
}

function git(args: readonly string[]): { status: number; stderr: string } {
  const result = spawnSync("git", ["-C", SELF, ...args], { encoding: "utf8", maxBuffer: 1 << 26 });
  return { status: result.status ?? 1, stderr: (result.stderr ?? String(result.error ?? "")).trim() };
}

/**
 * A git corpus of the manifest, exported from this repository at its commit into `destination`: the commit fetched
 * alone from origin when the clone lacks it (a shallow CI checkout), Git LFS pointers kept as pointers so the tree is
 * the same wherever it is made.
 */
export function exportGitCorpus(name: string, spec: { commit: string; paths: string[] }, destination: string): void {
  if (git(["cat-file", "-e", `${spec.commit}^{commit}`]).status !== 0) {
    const fetched = git(["fetch", "--no-tags", "--depth=1", "origin", spec.commit]);
    if (fetched.status !== 0) refuse(`corpus ${name}: commit ${spec.commit} is not in this clone and could not be fetched: ${fetched.stderr.split("\n").at(-1)}`);
  }
  rmSync(destination, { recursive: true, force: true });
  mkdirSync(destination, { recursive: true });
  const tar = `${destination}.tar`;
  const archived = git(["-c", "filter.lfs.smudge=cat", "-c", "filter.lfs.process=", "-c", "filter.lfs.required=false", "-c", "core.autocrlf=false", "archive", "-o", tar, spec.commit, "--", ...spec.paths]);
  if (archived.status !== 0) refuse(`corpus ${name}: git archive ${spec.commit}: ${archived.stderr.split("\n").at(-1)}`);
  if (spawnSync("tar", ["-xf", tar, "-C", destination]).status !== 0) refuse(`corpus ${name}: could not extract ${tar}`);
  rmSync(tar);
}

/** A corpus to compare on: its directories (several for examples that cannot share one), each finding's path prefix. */
export interface Corpus {
  name: string;
  dirs: { dir: string; prefix: string }[];
  files: number;
}

/** A corpus of the manifest, refused when it names none or the corpus is not pinned (file count and hash). */
function pinnedCorpus(manifest: Manifest, name: string): Manifest["corpora"][string] {
  const spec = manifest.corpora[name];
  if (spec === undefined) refuse(`scripts/ship/corpora.json names no corpus ${name}`);
  if (spec.sha256 === null || spec.files === null) refuse(`corpus ${name} is not pinned in scripts/ship/corpora.json: run \`translations.ts pin ${name}\``);
  return spec;
}

/** A real-code corpus at <corpora>/real/<name>, exported first when it is a git corpus not there yet, checked against its pin. */
function realCorpus(manifest: Manifest, name: string, corpora: string): { dir: string; files: number } | { missing: string } {
  const spec = pinnedCorpus(manifest, name);
  const dir = join(corpora, "real", name);
  if (!existsSync(dir)) {
    if (spec.kind !== "git") return { missing: `${dir} is not prepared: run \`npm run bench:ship -- prepare\` with --corpora ${corpora}` };
    console.log(`translations: exporting corpus ${name} (${spec.commit.slice(0, 10)}) into ${dir}`);
    exportGitCorpus(name, spec, dir);
  }
  const now = hashTree(dir);
  if (now.sha256 !== spec.sha256 || now.files !== spec.files) refuse(`corpus ${dir} is ${now.files} files, ${now.sha256}; corpora.json pins ${spec.files} files, ${spec.sha256}`);
  return { dir, files: now.files };
}

/** The corpora a pack is compared on, and why any it should have is not compared. */
export interface PackCorpora {
  corpora: Corpus[];
  incomplete: Record<string, string>;
}

/** The pack's examples that are files, written out as few directories as hold them: the examples corpus; `callRules`' examples are calls, not files. */
function addExamplesCorpus(found: PackCorpora, pack: string, work: string, notes: string[], callRules: ReadonlyMap<string, string>): void {
  const packJson = readJson<Parameters<typeof exampleFiles>[0]>(join(SELF, "packs", pack, "pack.json"));
  const examples = exampleFiles({ rules: (packJson.rules ?? []).filter((rule) => !callRules.has(rule.id)) });
  for (const skipped of examples.skipped) notes.push(`example not compared: ${skipped}`);
  const bins = layOutExamples(examples.files);
  if (bins.length === 0) {
    notes.push("the pack's examples hold no file");
    return;
  }
  const dirs = bins.map((bin, i) => {
    const dir = join(work, "examples", String(i + 1));
    for (const [path, text] of bin) {
      mkdirSync(dirname(join(dir, path)), { recursive: true });
      writeFileSync(join(dir, path), text);
    }
    return { dir, prefix: bins.length === 1 ? "" : `${i + 1}/` };
  });
  found.corpora.push({ name: EXAMPLES_CORPUS, dirs, files: bins.reduce((n, bin) => n + bin.size, 0) });
}

/** The fixtures corpus checked against corpora.lock.json's hash of it, a note when the lock records none. */
function checkFixturesLock(pack: string, corpora: string, dir: string, sha256: string, notes: string[]): void {
  const lockPath = join(corpora, "corpora.lock.json");
  const locked = existsSync(lockPath) ? readJson<{ fixtures?: Record<string, { sha256?: string }> }>(lockPath).fixtures?.[pack] : undefined;
  if (locked?.sha256 === undefined) notes.push(`fixtures corpus not checked: ${lockPath} records none of ${pack}`);
  else if (locked.sha256 !== sha256) refuse(`${dir} changed since the benchmark prepared it (corpora.lock.json)`);
}

/** The pack's recorded upstream fixtures, when it has a recording: the fixtures corpus, or why it is not compared. */
function addFixturesCorpus(found: PackCorpora, pack: string, corpora: string, notes: string[]): void {
  if (!existsSync(join(SELF, "packs", pack, "conformance.json"))) {
    notes.push("no fixtures corpus: the pack has no upstream recording (no conformance.json)");
    return;
  }
  const dir = join(corpora, "recorded", pack, "files");
  if (!existsSync(dir)) {
    found.incomplete[FIXTURES_CORPUS] = `${dir} is not prepared: run \`npm run bench:ship -- prepare\` with --corpora ${corpora}`;
    return;
  }
  const tree = hashTree(dir);
  checkFixturesLock(pack, corpora, dir, tree.sha256, notes);
  found.corpora.push({ name: FIXTURES_CORPUS, dirs: [{ dir, prefix: "" }], files: tree.files });
}

/** The pack's real-code corpora of scripts/ship/corpora.json, or why each is not compared. */
function addRealCorpora(found: PackCorpora, pack: string, corpora: string, notes: string[]): void {
  const manifest = readJson<Manifest>(MANIFEST);
  const names = manifest.translations?.[pack] ?? (manifest.packs[pack] === undefined ? [] : [manifest.packs[pack]!]);
  if (names.length === 0) notes.push("no real-code corpus: scripts/ship/corpora.json names none for the pack");
  for (const name of names) {
    const real = realCorpus(manifest, name, corpora);
    if ("missing" in real) found.incomplete[name] = real.missing;
    else found.corpora.push({ name, dirs: [{ dir: real.dir, prefix: "" }], files: real.files });
  }
}

/**
 * The pack's corpora of files (its examples, laid out under `work`; its fixtures and its real code, under `corpora`),
 * and why any it should have is not compared. `callRules` are the pack's tool-call rules, whose examples are calls.
 */
export function packCorpora(pack: string, corpora: string, work: string, notes: string[], callRules: ReadonlyMap<string, string>): PackCorpora {
  const found: PackCorpora = { corpora: [], incomplete: {} };
  addExamplesCorpus(found, pack, work, notes, callRules);
  addFixturesCorpus(found, pack, corpora, notes);
  addRealCorpora(found, pack, corpora, notes);
  return found;
}
