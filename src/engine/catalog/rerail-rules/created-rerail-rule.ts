/**
 * A rule written in `.rerail` that no pack ships: a rule created by you (`rerail rules add <rule>.rerail`). The library
 * keeps it as its file's text and the files it includes from beside it (a pack rule's `lib/<name>.rerail`), by their
 * paths relative to it. The `.rerail` runner reads a rule from its files, so each is written out by its content under
 * `created-rules/` beside the database, and the engine reads it there as it reads a pack's rule (`describeRerailRules`):
 * its includes resolve against core's library first, then beside it. The engine's reading of it is kept beside its
 * folder, per engine build, as a pack's readings are kept (`describeCreated`). It has the limits a pack's `.rerail`
 * rule has (`unsupportedRerailRule`), and two more ({@link unsupportedOutsidePack}): it reads no tool calls and offers
 * no fix.
 */
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { z } from "zod";
import type { RrDescription } from "../../rr/rr-runner.js";
import { isBeingRead, READING_IN_BACKGROUND } from "../../rr/rr-rule-reads.js";
import { replaceFileSync } from "../../file-replace.js";
import { physicalPath } from "../checkout-control.js";
import { PACKAGE_ROOT } from "../../package-root.js";
import { stableJsonText } from "../../stable-json.js";
import { keepPrivate } from "../../storage/private-files.js";
import { CREATED_RULES_FOLDER } from "../../storage/rerail-home.js";
import { engineBuild, KEPT_BUILDS } from "../pack-compile-checks.js";
import { keptDescriptionSchema, keptRerailDescriber } from "./kept-rerail-descriptions.js";
import {
  RERAIL_DOCUMENT_EXTENSION,
  rerailRuleOf,
  unsupportedRerailRule,
  type RerailDescriber,
  type RerailDescription,
  type RerailRule,
} from "./rerail-rule.js";

/**
 * The name of a created rule's file in its folder, whatever its id: an id is any text (`local:no-print`), never a file
 * name, so it never decides where a file is written.
 */
const RULE_FILE = `rule${RERAIL_DOCUMENT_EXTENSION}`;

/** A path of a file a rule includes from beside it: relative, below the rule's folder, in `/` form, and not its own file. */
function isOwnPath(path: string): boolean {
  return path !== RULE_FILE && path.length > 0 && !path.startsWith("/")
    && path.split("/").every(part => part !== "" && part !== "." && part !== ".." && !part.includes("\\") && !part.includes(":"));
}

/** A rule created by you written in `.rerail`, as the library row's document holds it. */
export const storedRerailRuleSchema = z.strictObject({
  id: z.string().min(1),
  /** The rule file's text. */
  source: z.string(),
  /** Each file the rule includes from beside it, by its path relative to the rule's file, with its text. */
  files: z.record(z.string(), z.string()).superRefine((files, context) => {
    for (const path of Object.keys(files).filter(path => !isOwnPath(path))) {
      context.addIssue({ code: "custom", path: [path], message: `${path}: an included file's path is relative and stays below the rule's folder` });
    }
  }),
});
export type StoredRerailRule = z.infer<typeof storedRerailRuleSchema>;

/** The folder of this process's own, made once, for the rules of a database in memory, which has no folder. */
let inMemoryParent: string | undefined;

/**
 * Where the rules created by you in the database at `databaseFile` are written out: beside it, or, for a database in
 * memory, under a folder this process made for itself, never a shared one another user of the machine could own.
 */
export function createdRulesDirectory(databaseFile: string): string {
  const inMemory = databaseFile === "" || databaseFile === ":memory:";
  const parent = inMemory ? (inMemoryParent ??= mkdtempSync(join(tmpdir(), "rerail-"))) : dirname(databaseFile);
  return join(parent, CREATED_RULES_FOLDER);
}

/** The text of the file at `path`, or undefined where it cannot be read. */
function textAt(path: string): string | undefined {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return undefined;
  }
}

/**
 * The path of `stored`'s rule file, written out with the files it includes under `directory`, in a folder named by its
 * content. A file already there with other bytes (a hand edit) is written again, so the engine reads what is stored.
 * `stored` is checked first (`storedRerailRuleSchema`), so every file written is inside that folder. Each folder it
 * makes is `0700` and each file `0600`, as every other file of the Rerail home (`docs/threat-model.md`, B6), and a file
 * it leaves because its text matches loses any group or other access an earlier build gave it.
 */
export function writtenRerailRule(directory: string, stored: StoredRerailRule): string {
  const checked = storedRerailRuleSchema.parse(stored);
  const folder = join(directory, createHash("sha256").update(stableJsonText(checked)!).digest("hex"));
  for (const [path, text] of [[RULE_FILE, checked.source] as const, ...Object.entries(checked.files)]) {
    const target = join(folder, ...path.split("/"));
    if (relative(folder, target).startsWith("..")) throw new Error(`${path} is not inside the rule's folder`);
    if (textAt(target) === text) {
      keepPrivate(target);
      continue;
    }
    mkdirSync(dirname(target), { recursive: true, mode: 0o700 });
    replaceFileSync(target, text, { mode: 0o600 });
  }
  return join(folder, RULE_FILE);
}

/**
 * Core's `.rerail` library, which `#include` reads first, as the engine finds it (`rr::library`): `RERAIL_RR_LIB`, else
 * `docs/rule-syntax/lib` under the engine's root, `RERAIL_SOURCE_ROOT` or the package it is loaded for.
 */
export function coreRerailLibrary(): string {
  const named = process.env.RERAIL_RR_LIB;
  if (named !== undefined && named !== "") return physicalPath(resolve(named));
  const root = process.env.RERAIL_SOURCE_ROOT;
  return physicalPath(join(root === undefined || root === "" ? PACKAGE_ROOT : resolve(root), "docs", "rule-syntax", "lib"));
}

/**
 * Each file `described` includes that is neither below its rule file's folder nor in core's library: a rule created by
 * you stores the first and leaves the second to core, so it cannot keep such a file.
 */
export function includesOutside(described: Pick<RerailDescription, "path" | "files">): string[] {
  const folder = physicalPath(dirname(described.path));
  const library = coreRerailLibrary();
  const below = (parent: string, path: string): boolean => {
    const inside = relative(parent, path);
    return inside !== "" && !inside.startsWith("..") && !isAbsolute(inside);
  };
  return described.files.slice(1).map(file => physicalPath(file.path)).filter(path => !below(folder, path) && !below(library, path));
}

/**
 * Each file `described` read from its rule file's own folder or below it, by its path relative to that folder, with
 * its text: the files the rule includes from beside it, which go with it. The others are core's library.
 */
export function ownRerailFiles(described: Pick<RerailDescription, "path" | "files">): Record<string, string> {
  return Object.fromEntries(ownFilesNow(described).flatMap(file => file.bytes === undefined ? [] : [[file.path, file.bytes.toString("utf8")]]));
}

/** Each file `described` reads from beside its rule file, by its `/` path relative to that folder, with its bytes now. */
function ownFilesNow(described: Pick<RerailDescription, "path" | "files">): Array<{ path: string; sha256: string; bytes: Buffer | undefined }> {
  // The engine names an included file by its real path; the rule's own may run through a link (a pack added from a folder).
  const folder = physicalPath(dirname(described.path));
  return described.files.slice(1).flatMap(file => {
    const path = relative(folder, physicalPath(file.path));
    if (path.startsWith("..") || path === "") return [];
    return [{ path: path.split(sep).join("/"), sha256: file.sha256, bytes: bytesAt(file.path) }];
  });
}

/** The bytes of the file at `path`, or undefined where it cannot be read. */
function bytesAt(path: string): Buffer | undefined {
  try {
    return readFileSync(path);
  } catch {
    return undefined;
  }
}

/** `rule` as the library stores it: its file's text and the files it includes from beside it. */
export function storedRerailRuleOf(rule: Pick<RerailRule, "id" | "source" | "path" | "sha256" | "includes">): StoredRerailRule {
  return { id: rule.id, source: rule.source, files: ownRerailFiles({ path: rule.path, files: [{ path: rule.path, sha256: rule.sha256 }, ...rule.includes] }) };
}

/** `source` with its `.policy` id replaced by `id`, as a copy of a rule is stored under an id of its own. */
export function withPolicyId(source: string, id: string): string {
  return source.replace(/^(\s*\.policy\s+)"(?:[^"\\\n]|\\.)*"/mu, (_whole, head: string) => `${head}${JSON.stringify(id)}`);
}

/** The id `source`'s `.policy` names, read as `withPolicyId` finds it; undefined where it names none. */
export function policyIdOf(source: string): string | undefined {
  const quoted = /^\s*\.policy\s+("(?:[^"\\\n]|\\.)*")/mu.exec(source)?.[1];
  if (quoted === undefined) return undefined;
  try {
    return JSON.parse(quoted) as string;
  } catch {
    return undefined;
  }
}

/**
 * What reading a `.rerail` rule gives: the rule, or why it cannot run outside a pack. `beingRead`: the daemon is still
 * reading its file off its thread (`isBeingRead`), so nothing is wrong with it yet; it runs once that read lands.
 */
export type CreatedRerailRuleRead =
  | { readonly ok: true; readonly rule: RerailRule }
  | { readonly ok: false; readonly reason: string; readonly beingRead?: true };

/**
 * Why `described`, a rule outside a pack, cannot run where a pack's could, or undefined. A pack's rule reads tool calls
 * and offers fixes (decisions 0720, 0721); a rule of yours or a worktree's does neither yet, since your rules' library
 * and conversation runs take a `.rerail` rule as a code rule without fixes.
 */
function unsupportedOutsidePack(described: RerailDescription): string | undefined {
  if (described.scope.toolCalls) return "a .rerail rule that reads tool calls (.scope tool_calls) is supported only in a rule pack yet";
  if (described.violations.some(violation => violation.fixes.length > 0)) return "a .rerail rule whose findings carry a fix is supported only in a rule pack yet";
  return undefined;
}

/**
 * The engine's reading of `described`'s rule, a rule outside a pack (yours or a worktree's), or why it is refused: the
 * engine's words, a limit a pack's `.rerail` rule has too or one outside a pack ({@link unsupportedOutsidePack}), or a
 * file it includes outside its folder and core's library ({@link includesOutside}), which the library would not store.
 * The engine refuses such an include already.
 */
export function createdRerailRuleOf(described: RrDescription, source: string): CreatedRerailRuleRead {
  if (isBeingRead(described)) return { ok: false, reason: READING_IN_BACKGROUND, beingRead: true };
  if (!described.ok) return { ok: false, reason: described.error };
  const outside = includesOutside(described);
  if (outside.length > 0) {
    return { ok: false, reason: `it includes ${outside.join(", ")}, outside its own folder and core's .rerail library: put the file beside the rule, under a folder of its own such as lib/` };
  }
  const unsupported = unsupportedRerailRule(described, undefined) ?? unsupportedOutsidePack(described);
  if (unsupported !== undefined) return { ok: false, reason: unsupported };
  return { ok: true, rule: rerailRuleOf([{ described, source }]) };
}

/**
 * The engine's readings of the `.rerail` rules outside a pack this process has read, by path: a reading holds while
 * none of the files it came from changed, core's library after an update among them.
 */
const readings = new Map<string, RerailDescription>();

/**
 * Reads `.rerail` rules as `describeRerailRules` does, from this process's earlier reading of a path where none of the
 * files it came from changed: a worktree's own rule.
 */
export const describeKept: RerailDescriber = keptRerailDescriber(readings, (path, description) => readings.set(path, description));

/** The engine's readings of a created rule's file, by engine build (`engineBuild`), the latest first. */
const keptReadingsSchema = z.array(z.object({ build: z.string(), description: keptDescriptionSchema }));
type KeptReadings = z.infer<typeof keptReadingsSchema>;

/**
 * Where the readings of the created rule at `path` are kept: beside its folder, which is named by its content, so no
 * file the rule includes from beside it can be at that path.
 */
function keptReadingsFile(path: string): string {
  return `${dirname(path)}.readings.json`;
}

function readKeptReadings(path: string): KeptReadings {
  try {
    return keptReadingsSchema.parse(JSON.parse(readFileSync(keptReadingsFile(path), "utf8")));
  } catch {
    // Missing, unreadable or not ours: the engine reads the rule again, and its reading replaces the file.
    return [];
  }
}

/** Keeps `description`, the reading of the created rule at `path` under the engine `build`, beside its folder. */
function keepReading(path: string, build: string, description: RerailDescription): void {
  const others = readKeptReadings(path).filter(kept => kept.build !== build).slice(0, KEPT_BUILDS - 1);
  try {
    replaceFileSync(keptReadingsFile(path), `${JSON.stringify([{ build, description }, ...others], null, 2)}\n`, { mode: 0o600 });
  } catch {
    // A reading not kept costs the next process a read, never a wrong answer; replaceFileSync removed its new file.
  }
}

/**
 * Reads rules created by you as {@link describeKept} does, and where this process has no reading of one, from the
 * reading kept beside its folder under this engine build (`keepReading`), as a pack's readings are kept
 * (`pack-compile-checks.ts`). Each reading the engine makes is kept there: the reading `rerail rules add` makes is the
 * daemon's at once, which reads rule files off its thread and would otherwise leave the rule out as being read until
 * its own read lands, and a daemon started again reads none of them again.
 */
const describeCreated: RerailDescriber = paths => {
  let build: string | undefined;
  const buildOnce = (): string | undefined => (build ??= engineBuild());
  for (const path of paths) {
    if (readings.has(path)) continue;
    const current = buildOnce();
    const kept = current === undefined ? undefined : readKeptReadings(path).find(reading => reading.build === current)?.description;
    if (kept?.path === path) readings.set(path, kept);
  }
  return keptRerailDescriber(readings, (path, description) => {
    if (readings.get(path) === description) return;
    readings.set(path, description);
    const current = buildOnce();
    if (current !== undefined) keepReading(path, current, description);
  })(paths);
};

/**
 * Reads personal `.rerail` rules in `$RERAIL_HOME/rules/` as {@link describeCreated} does, caching readings per
 * `(path, build)` in `$RERAIL_HOME/rules.readings.json` (`0o600`, outside `rules/`) so a fresh daemon process gets
 * readings written by `rerail rules add` immediately without waiting for background reads.
 */
export const describePersonalRerail: RerailDescriber = paths => {
  let build: string | undefined;
  const buildOnce = (): string | undefined => (build ??= engineBuild());
  const byFile = new Map<string, KeptReadings>();
  const loadFor = (path: string): KeptReadings => {
    const file = keptReadingsFile(path);
    let list = byFile.get(file);
    if (list === undefined) {
      list = readKeptReadings(path);
      byFile.set(file, list);
    }
    return list;
  };
  for (const path of paths) {
    if (readings.has(path)) continue;
    const current = buildOnce();
    const kept = current === undefined ? undefined : loadFor(path).find(reading => reading.build === current && reading.description.path === path)?.description;
    if (kept !== undefined) readings.set(path, kept);
  }
  return keptRerailDescriber(readings, (path, description) => {
    if (readings.get(path) === description) return;
    readings.set(path, description);
    const current = buildOnce();
    if (current === undefined) return;
    const file = keptReadingsFile(path);
    const existing = readKeptReadings(path);
    const samePath = existing.filter(kept => kept.description.path === path && kept.build !== current).slice(0, KEPT_BUILDS - 1);
    const otherPaths = existing.filter(kept => kept.description.path !== path);
    const next = [{ build: current, description }, ...samePath, ...otherPaths];
    try {
      replaceFileSync(file, `${JSON.stringify(next, null, 2)}\n`, { mode: 0o600 });
      byFile.set(file, next);
    } catch {
      // A reading not kept costs the next process a read, never a wrong answer.
    }
  })(paths);
};

/**
 * `stored` written out under `directory` and read by the engine there, as {@link createdRerailRuleOf} says. `describe`
 * replaces the engine's reading, for tests; without it, a reading of the same files this process made or another kept
 * (`describeCreated`) is reused.
 */
export function readCreatedRerailRule(directory: string, stored: StoredRerailRule, describe?: RerailDescriber): CreatedRerailRuleRead {
  const checked = storedRerailRuleSchema.safeParse(stored);
  if (!checked.success) return { ok: false, reason: checked.error.issues[0]?.message ?? "it is not stored as Rerail stores a .rerail rule" };
  let path: string;
  try {
    path = writtenRerailRule(directory, checked.data);
  } catch (error) {
    return { ok: false, reason: `its file could not be written for the engine to read: ${error instanceof Error ? error.message : String(error)}` };
  }
  const [described] = (describe ?? describeCreated)([path]);
  const read = createdRerailRuleOf(described!, stored.source);
  if (read.ok && read.rule.id !== stored.id) return { ok: false, reason: `its .policy id is ${read.rule.id}, not ${stored.id}` };
  return read;
}
