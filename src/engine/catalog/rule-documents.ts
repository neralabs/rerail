/**
 * Rule documents read from a pack directory, and how every file and folder of rules (a pack's, a checkout's own) is
 * read: regular files of at most 1 MiB inside the folder, folders of a bounded number of entries. A leaf: the schema
 * upgrade reads documents through it, so it imports nothing that reaches the database or the runtime. Core ships no
 * packs and no rules: every rule comes from an installed pack (`rule-catalog.ts`).
 */
import { closeSync, constants, existsSync, fstatSync, lstatSync, opendirSync, readdirSync, readSync, type Dir, type Dirent, type Stats } from "node:fs";
import { join } from "node:path";
import { openNoFollowSync } from "../no-follow.js";
import { compareDeterministicStrings } from "../stable-json.js";
import { diskRuleFileReads, type FolderEntries, type RuleFileReads } from "./watch/rule-file-reads.js";
import { parseJsonWithoutDuplicateKeys } from "../json-duplicate-keys.js";
import { codeRuleSchema, CODE_RULE_FORMAT } from "../code-rule/code-rule-schema.js";
import { conversationRuleSchema, reportedIssue } from "./rule-schema.js";
import type { JsonRuleDocument } from "./rule-store.js";

/** A code rule (`format` is the code rule format) or a conversation rule; `label` names the source in errors. */
export function parseRuleDocument(value: unknown, label: string): JsonRuleDocument {
  const isCodeRule = typeof value === "object" && value !== null && "format" in value && value.format === CODE_RULE_FORMAT;
  if (isCodeRule) return { kind: "code", rule: codeRuleSchema.parse(value) };
  const conversationRule = conversationRuleSchema.safeParse(value);
  if (conversationRule.success) return { kind: "conversation", rule: conversationRule.data };
  const issue = conversationRule.error.issues[0];
  throw new Error(`${label} is neither a ${CODE_RULE_FORMAT} document nor a conversation rule: ${issue === undefined ? "invalid" : reportedIssue(issue).message}`);
}

/** A rule document, or a pack's `pack.json` or `package.json`, larger than this is refused unread. */
export const MAX_RULE_FILE_BYTES = 1024 * 1024;

/** A file of rules refused unread; its message names the file and why. */
class RefusedRuleFileError extends Error {
  override readonly name = "RefusedRuleFileError";
}

/** Human-readable label for a byte limit (`1 MiB`, `16 KiB`, or `<n> bytes`). */
function byteLimitLabel(maxBytes: number): string {
  if (maxBytes % (1024 * 1024) === 0) return `${maxBytes / (1024 * 1024)} MiB`;
  if (maxBytes % 1024 === 0) return `${maxBytes / 1024} KiB`;
  return `${maxBytes} bytes`;
}

/** Why the file `info` (its lstat or fstat) describes is refused unread; undefined for a regular file of at most `maxBytes`. */
export function ruleFileProblem(info: Stats, maxBytes: number = MAX_RULE_FILE_BYTES): string | undefined {
  if (info.isSymbolicLink()) return "is a symbolic link";
  if (!info.isFile()) return "is not a regular file";
  return info.size > maxBytes ? `is larger than ${byteLimitLabel(maxBytes)}` : undefined;
}

function refuseUnreadable(path: string, info: Stats, maxBytes: number): void {
  const problem = ruleFileProblem(info, maxBytes);
  if (problem !== undefined) throw new RefusedRuleFileError(`${path} ${problem}`);
}

/** Where {@link readRuleFileText} reads to: one byte past the cap, so a file that grew past it since its fstat is refused. */
let scratch: Buffer | undefined;

/**
 * The text of the file of rules at `path` (a rule document, a pack's `pack.json` or `package.json`, or a repository
 * manifest): only a regular file of at most `maxBytes` (default 1 MiB), never through a symbolic link at its name. Its
 * lstat is checked before it is opened, so a pipe or device is never opened; the open follows no link
 * (`openNoFollowSync`) and, where the system has the flag, waits for no pipe's writer; the opened file is checked again,
 * and at most `maxBytes` of it is read, so what is read is such a file whatever was put under the name in between.
 * Throws {@link RefusedRuleFileError} for any other file.
 */
export function readRuleFileText(path: string, maxBytes: number = MAX_RULE_FILE_BYTES): string {
  refuseUnreadable(path, lstatSync(path), maxBytes);
  const descriptor = openNoFollowSync(path, constants.O_RDONLY | constants.O_NONBLOCK);
  try {
    refuseUnreadable(path, fstatSync(descriptor), maxBytes);
    const limit = maxBytes + 1;
    const buffer = limit <= MAX_RULE_FILE_BYTES + 1 ? (scratch ??= Buffer.allocUnsafe(MAX_RULE_FILE_BYTES + 1)) : Buffer.allocUnsafe(limit);
    let length = 0;
    for (let read = readSync(descriptor, buffer, 0, limit, null); read > 0; read = readSync(descriptor, buffer, length, limit - length, null)) {
      length += read;
      if (length === limit) throw new RefusedRuleFileError(`${path} is larger than ${byteLimitLabel(maxBytes)}`);
    }
    return buffer.toString("utf8", 0, length);
  } finally {
    closeSync(descriptor);
  }
}

/**
 * Where `JSON.parse`'s `message` says it stopped, without the text around that place, which its message may quote: a
 * file's text stays out of the reasons a pack or document is left out for.
 */
function jsonErrorPlace(message: string): string {
  const at = /at position (\d+)(?: \(line (\d+) column (\d+)\))?/u.exec(message);
  if (at === null) return "";
  return at[2] === undefined ? ` at position ${at[1]}` : ` at line ${at[2]} column ${at[3]}`;
}

/**
 * The JSON at `path` ({@link readRuleFileText}), or `text` as Rerail recorded the file at `path`, without duplicate keys;
 * one that does not parse is refused without quoting it.
 */
export function readJsonDocument(path: string, text: string = readRuleFileText(path)): unknown {
  try {
    return parseJsonWithoutDuplicateKeys(text, path);
  } catch (error) {
    if (error instanceof SyntaxError) throw new Error(`${path} is not valid JSON${jsonErrorPlace(error.message)}`);
    throw error;
  }
}

/** The rule document at `path`: a code rule or a conversation rule, JSON without duplicate keys. */
export function readRuleDocument(path: string): JsonRuleDocument {
  return parseRuleDocument(readJsonDocument(path), path);
}

/**
 * The most entries Rerail lists in a folder of rules and below it (a checkout's `.rerail/rules`, a pack's folder and its
 * `rules/`) at one read. Each is read synchronously at every event, on the daemon's one thread, which answers every
 * repository: 5,000 keep a read within tens of milliseconds, where Rerail's largest pack holds a few hundred entries.
 */
export const MAX_RULES_FOLDER_ENTRIES = 5_000;

/** A folder of rules past {@link MAX_RULES_FOLDER_ENTRIES}, refused unread; its message says so after the folder's name. */
export class TooManyRuleEntriesError extends Error {
  override readonly name = "TooManyRuleEntriesError";
  constructor() {
    super(`holds more than ${MAX_RULES_FOLDER_ENTRIES} files and folders, more than Rerail reads in a folder of rules`);
  }
}

/** How many more entries one read of a folder of rules may list. */
export interface EntryBudget {
  left: number;
}

/** A read's budget, {@link MAX_RULES_FOLDER_ENTRIES} entries. */
export const entryBudget = (): EntryBudget => ({ left: MAX_RULES_FOLDER_ENTRIES });

/**
 * The entries directly in the folder `path`, by name; undefined when it cannot be listed. Each counts against `budget`:
 * past it the listing stops and throws {@link TooManyRuleEntriesError}, so a folder of any size costs at most the budget.
 */
export function listRulesFolder(path: string, budget: EntryBudget): Dirent[] | undefined {
  let folder: Dir;
  try {
    folder = opendirSync(path);
  } catch {
    return undefined;
  }
  const entries: Dirent[] = [];
  try {
    for (let entry = folder.readSync(); entry !== null; entry = folder.readSync()) {
      budget.left -= 1;
      if (budget.left < 0) throw new TooManyRuleEntriesError();
      entries.push(entry);
    }
  } catch (error) {
    if (error instanceof TooManyRuleEntriesError) throw error;
    return undefined;
  } finally {
    folder.closeSync();
  }
  return entries.sort((left, right) => compareDeterministicStrings(left.name, right.name));
}

/**
 * {@link listRulesFolder} through a freshness check's `reads`: the listing is kept while the daemon's watch reports no
 * change in the folder. It lists one budget's worth and more, and counts what it lists against `budget`.
 */
export function listRulesFolderThrough(reads: RuleFileReads, path: string, budget: EntryBudget): Dirent[] | undefined {
  let listed: FolderEntries;
  try {
    listed = reads.list(path, MAX_RULES_FOLDER_ENTRIES + 1);
  } catch {
    return undefined;
  }
  budget.left -= listed.entries.length;
  if (budget.left < 0 || listed.more) throw new TooManyRuleEntriesError();
  return [...listed.entries].sort((left, right) => compareDeterministicStrings(left.name, right.name));
}

/** The lstat of `path` through `reads`, or undefined when nothing is there. */
export function lstatOrMissing(path: string, reads: RuleFileReads): Stats | undefined {
  try {
    return reads.lstat(path);
  } catch (error) {
    if (error instanceof Error && "code" in error && (error.code === "ENOENT" || error.code === "ENOTDIR")) return undefined;
    throw error;
  }
}

/** An entry of a pack's folder it is not read from, by its path relative to the folder, and why. */
export interface UnreadableEntry {
  readonly entry: string;
  readonly problem: "is a symbolic link" | "is not a regular file";
}

/**
 * The first entry at or under `inside` (a `/`-separated path relative to the pack folder `directory`) that a pack is
 * never read from: a symbolic link, which could reach a file outside the pack, or what is neither a folder nor a regular
 * file (a pipe, a device), whose open could wait forever. Undefined when there is none, or nothing at `inside`. The
 * entries walked count against `budget` ({@link listRulesFolder}). Each entry is read through `reads`: the disk, unless
 * a freshness check passes its own, whose watch then covers every entry this looked at.
 */
export function unreadableEntryAt(directory: string, inside: string, budget: EntryBudget, reads: RuleFileReads = diskRuleFileReads()): UnreadableEntry | undefined {
  const path = join(directory, ...inside.split("/"));
  const info = lstatOrMissing(path, reads);
  if (info === undefined || info.isFile()) return undefined;
  if (info.isSymbolicLink()) return { entry: inside, problem: "is a symbolic link" };
  if (!info.isDirectory()) return { entry: inside, problem: "is not a regular file" };
  for (const entry of listRulesFolderThrough(reads, path, budget) ?? []) {
    const found = unreadableEntryAt(directory, `${inside}/${entry.name}`, budget, reads);
    if (found !== undefined) return found;
  }
  return undefined;
}

/**
 * Every `*.json` rule document in each pack's `rules/` (in `packs` order, then by file name); ids must be unique across
 * all of them. A `.rerail` document is read only through the pack that lists it (`readRulePack`). The catalog reads only the documents a pack lists (`readRulePack`); this reads the directory, for the
 * pack tests and for tools that look at a pack checkout.
 */
export function loadPackRuleDocuments(packs: readonly string[]): JsonRuleDocument[] {
  const seen = new Set<string>();
  return packs.flatMap(pack => {
    const directory = join(pack, "rules");
    if (!existsSync(directory)) return [];
    return readdirSync(directory, { withFileTypes: true })
      .filter(entry => entry.isFile() && entry.name.endsWith(".json"))
      .map(entry => entry.name)
      .sort()
      .map(name => {
        const path = join(directory, name);
        const document = readRuleDocument(path);
        if (seen.has(document.rule.id)) throw new Error(`Duplicate rule id: ${document.rule.id} (${path})`);
        seen.add(document.rule.id);
        return document;
      });
  });
}
