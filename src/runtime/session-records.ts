import { constants } from "node:fs";
import { type FileHandle } from "node:fs/promises";
import { dirname } from "node:path";
import type { CallEffect } from "../engine/adapter-contract.js";
import { VIOLATION_IDENTITY } from "../engine/audit/audit-store.js";
import { ledgerPreimage, type Preimage } from "../engine/code-rule/code-rule-bridge.js";
import type { Watermark, WatermarkAssignment } from "../engine/native/semantic-types.js";
import { scrubValue, scrubValueBut } from "../engine/secret-scrub.js";
import { makeLedgerFolder, openLedgerFile, writeLedgerFile } from "../engine/storage/ledger-paths.js";
import type { OwedEntry, OwedFinding, OwedSteer } from "./owed-ledger.js";
import type { LedgerEntry } from "./runtime.js";

/**
 * The folder of a checkout's session records (`<checkout>/.rerail/sessions`, or `RERAIL_STORAGE_ROOT`) a store's files
 * lie in: the records folder itself, a session's own folder (`<records>/<SHA-256 of its id>/`), or a host's held-steers
 * folder (`<records>/<host>-pending/`), where each file is named by the SHA-256 of its session's id and the store's
 * `file` after it.
 */
export type RecordFolder = "records" | "session" | "held";

/** A store's disk form: the value as every writer of the store and `rerail scrub` write it; `value` itself when nothing changes. */
type DiskForm = <Value>(value: Value) => Value;

interface StoreFile {
  readonly folder: RecordFolder;
  /** The file's name, or, in the held-steers folder, how its name ends after its session's digest. */
  readonly file: string;
  /** What `rerail scrub`'s report calls one such file. */
  readonly noun: string;
}

/** A store appended a JSON value a line at a time, each line in its disk form. */
export interface LineStore extends StoreFile {
  readonly kind: "lines";
  readonly form: DiskForm;
}

/** A store whose file is replaced whole with one JSON value in its disk form. */
export interface WholeStore extends StoreFile {
  readonly kind: "whole";
  readonly form: DiskForm;
}

/**
 * A store whose file holds Rerail's own `text` alone: its writers give no value, so no text a person or an agent wrote
 * reaches it, and `rerail scrub` has nothing to read there. `mode` is the file's, set whole, where it is not `0600`.
 */
export interface FixedStore extends StoreFile {
  readonly kind: "fixed";
  readonly text: string;
  readonly mode?: number;
}

/** One kind of file a session's records hold, and how it is written. */
export type RecordStore = LineStore | WholeStore | FixedStore;

/** Whether `value` is a JSON object: a record of keys, not a list. */
function isRecord(value: unknown): value is Readonly<Record<string, unknown>> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

type RuleMutationEntry = Extract<LedgerEntry, { type: "rule-mutation" }>;
type RestoredCall = Extract<LedgerEntry, { type: "policy-call" }>;
type EditEffect = Extract<CallEffect, { kind: "edit" }>;

/** What a conversation rule's line keeps as written: its rule, which a session opened again gives back as it was made. */
const RULE_LINE_KEPT: ReadonlySet<keyof RuleMutationEntry> = new Set(["mutation"] satisfies Array<keyof RuleMutationEntry>);
/**
 * What a code-rule call's line keeps out of the walk: the files it names and the folder it ran in, as written, since a
 * session opened again checks the call by them, and its effect and preimages, which take their own forms
 * (`callLineForDisk`).
 */
const CALL_LINE_KEPT: ReadonlySet<keyof RestoredCall> = new Set(["paths", "cwd", "effect", "preimages"] satisfies Array<keyof RestoredCall>);
/** What a code-rule call's effect keeps as written: the files an edit wrote, which a session opened again checks. */
const EFFECT_KEPT: ReadonlySet<keyof EditEffect> = new Set(["files"] satisfies Array<keyof EditEffect>);
/** What a preimage keeps as written: its text, which `ledgerPreimage` has judged and a rewind puts back as the file. */
const PREIMAGE_KEPT: ReadonlySet<keyof Preimage> = new Set(["text"] satisfies Array<keyof Preimage>);
/** What an owed line keeps out of the walk: its steers and findings, which take their own form (`owedPlaceForDisk`). */
const OWED_LINE_KEPT: ReadonlySet<keyof OwedEntry> = new Set(["steers", "findings"] satisfies Array<keyof OwedEntry>);
/**
 * What an owed steer or finding keeps out of the walk: the files it speaks of (`scope`), as written, since a session
 * opened again judges it stale by them (`changedFiles`), and what each held (`digests`) and its finding (`violation`),
 * which take their own forms (`owedPlaceForDisk`).
 */
const OWED_PLACE_KEPT: ReadonlySet<keyof OwedSteer | keyof OwedFinding> = new Set(
  ["scope", "digests", "violation"] satisfies Array<keyof OwedSteer | keyof OwedFinding>,
);

/**
 * A session ledger line's value as every writer of the ledger and `rerail scrub` write it, whatever its type and keys:
 * every string scrubbed of secrets (`scrubValue`), under whatever key and at whatever depth, keys included, but what
 * the ledger keeps as written, named once a kind of line: a conversation rule's `mutation` (`RULE_LINE_KEPT`), a
 * code-rule call's files, folder and preimages' text (`callLineForDisk`), and the files and finding an owed steer or
 * finding names (`owedLineForDisk`). The session keeps the original in memory, so matching and steers see it. `line`
 * itself when nothing changes.
 */
function ledgerLineForDisk<Line>(line: Line): Line {
  if (!isRecord(line)) return scrubValue(line);
  // Each form gives back a line of the kind it was given, with every key it held.
  if (line.type === "rule-mutation") return scrubValueBut(line, RULE_LINE_KEPT);
  if (line.type === "policy-call") return callLineForDisk(line) as Line;
  if (line.type === "owed") return owedLineForDisk(line) as Line;
  return scrubValue(line);
}

/**
 * A code-rule call's line as the ledger keeps it: what `CALL_LINE_KEPT` names as written, its effect with what
 * `EFFECT_KEPT` names as written, and each preimage under its path as written, in its ledger form (`preimageForDisk`);
 * every other string scrubbed.
 */
function callLineForDisk(line: Readonly<Record<string, unknown>>): Readonly<Record<string, unknown>> {
  const effect = keptForDisk(line.effect, EFFECT_KEPT);
  const preimages = valuesForDisk(line.preimages, preimageForDisk);
  return withValues(scrubValueBut(line, CALL_LINE_KEPT), { effect, preimages });
}

/**
 * One preimage as the ledger keeps it: one with a text in its ledger form (`ledgerPreimage`), judged on that text
 * alone, whatever its other fields hold: the text whole, every other string scrubbed, or, where it holds a secret, only
 * its SHA-256 and size, never a redacted text, which a rewind would put back as the file. One without a text is
 * scrubbed whole.
 */
function preimageForDisk(preimage: unknown): unknown {
  if (!isRecord(preimage) || typeof preimage.text !== "string") return scrubValue(preimage);
  // A text the session found in a file named like one holding secrets is withheld whatever it holds (`secretTarget`).
  const { withheld } = ledgerPreimage(preimage.secretTarget === true ? { text: preimage.text, secretTarget: true } : { text: preimage.text });
  return withheld === undefined ? scrubValueBut(preimage, PREIMAGE_KEPT) : { withheld };
}

/** What a closed session owes as the ledger keeps it: each steer and finding in its form (`owedPlaceForDisk`). */
function owedLineForDisk(line: Readonly<Record<string, unknown>>): Readonly<Record<string, unknown>> {
  const steers = listForDisk(line.steers, owedPlaceForDisk);
  const findings = listForDisk(line.findings, owedPlaceForDisk);
  return withValues(scrubValueBut(line, OWED_LINE_KEPT), { steers, findings });
}

/**
 * An owed steer or finding as the ledger keeps it: its `scope` as written, what each file held under the file's path
 * as written, and what identifies its finding, as the audit store keeps a violation's (`VIOLATION_IDENTITY`); every
 * other string scrubbed.
 */
function owedPlaceForDisk(place: unknown): unknown {
  if (!isRecord(place)) return scrubValue(place);
  const digests = valuesForDisk(place.digests, scrubValue);
  const violation = keptForDisk(place.violation, VIOLATION_IDENTITY);
  return withValues(scrubValueBut(place, OWED_PLACE_KEPT), { digests, violation });
}

/** What a watermarks line keeps out of the walk: its assignments, which take their own form (`assignmentForDisk`). */
const WATERMARKS_LINE_KEPT: ReadonlySet<"assignments"> = new Set(["assignments"] as const);
/**
 * What an assignment keeps out of the walk: its id and the content it marks, as written, which a session opened again
 * reads back, and its watermark, which takes its own form (`WATERMARK_KEPT`).
 */
const ASSIGNMENT_KEPT: ReadonlySet<keyof WatermarkAssignment> = new Set(["id", "target", "watermark"] satisfies Array<keyof WatermarkAssignment>);
/** What a watermark keeps as written: the names that say which mark it is. */
const WATERMARK_KEPT: ReadonlySet<keyof Watermark> = new Set(["namespace", "key"] satisfies Array<keyof Watermark>);

/**
 * A line of a session's `watermarks.jsonl` as its store writes it: each assignment's id and target and its watermark's
 * namespace and key as written, every other string scrubbed (a mark's value and provenance among them).
 */
function watermarksLineForDisk<Line>(line: Line): Line {
  if (!isRecord(line)) return scrubValue(line);
  return withValues(scrubValueBut(line, WATERMARKS_LINE_KEPT), { assignments: listForDisk(line.assignments, assignmentForDisk) }) as Line;
}

/** One watermark assignment as `watermarksLineForDisk` keeps it. */
function assignmentForDisk(assignment: unknown): unknown {
  if (!isRecord(assignment)) return scrubValue(assignment);
  return withValues(scrubValueBut(assignment, ASSIGNMENT_KEPT), { watermark: keptForDisk(assignment.watermark, WATERMARK_KEPT) });
}

/** `value` with its own keys in `kept` as it holds them, every other string scrubbed; scrubbed whole when no record. */
function keptForDisk(value: unknown, kept: ReadonlySet<string>): unknown {
  return isRecord(value) ? scrubValueBut(value, kept) : scrubValue(value);
}

/**
 * `record` with each value in the form `form` gives it, under its key as written: the path of a file, which a session
 * opened again reads. Scrubbed whole when it is no record; `record` itself when nothing changes.
 */
function valuesForDisk(record: unknown, form: (value: unknown) => unknown): unknown {
  if (!isRecord(record)) return scrubValue(record);
  const entries = Object.entries(record);
  const stored = entries.map(([key, value]) => [key, form(value)] as const);
  return stored.every(([, value], index) => value === entries[index]![1]) ? record : Object.fromEntries(stored);
}

/** `list` with each item in the form `form` gives it; scrubbed whole when it is no list. `list` itself when nothing changes. */
function listForDisk(list: unknown, form: (item: unknown) => unknown): unknown {
  if (!Array.isArray(list)) return scrubValue(list);
  const stored = list.map((item: unknown) => form(item));
  return stored.every((item, index) => item === list[index]) ? list : stored;
}

/** `record` with `values` laid over it, each under its key; `record` itself when each is the value it holds there. */
function withValues(record: Readonly<Record<string, unknown>>, values: Readonly<Record<string, unknown>>): Readonly<Record<string, unknown>> {
  const changed = Object.entries(values).filter(([key, value]) => value !== record[key]);
  return changed.length === 0 ? record : { ...record, ...Object.fromEntries(changed) };
}

/** What Cursor's tool-call file keeps of each call as written: the digest of its tool and input, and Cursor's id for it. */
const TOOL_CALL_KEPT: ReadonlySet<string> = new Set(["key", "toolUseId"]);
/**
 * What Cursor's transcript mark keeps as written: the transcript's path, which the next hook compares with Cursor's,
 * and the agent's last reply, which the hook that reads the turn's end gives as its text for the rules that check it
 * there, and which Cursor keeps in its own transcript file (docs/threat-model.md).
 */
const TRANSCRIPT_MARK_KEPT: ReadonlySet<string> = new Set(["path", "latestAssistantText"]);

/** The session ledger, `<session>/events.jsonl` (`ledgerLineForDisk`). */
export const SESSION_LEDGER: LineStore = { kind: "lines", folder: "session", file: "events.jsonl", noun: "session ledger", form: ledgerLineForDisk };
/** The session's watermark assignments, a line for each revision (`watermarksLineForDisk`). */
export const WATERMARKS: LineStore = { kind: "lines", folder: "session", file: "watermarks.jsonl", noun: "watermarks file", form: watermarksLineForDisk };
/**
 * The steers a hook holds for its agent's next context event: every string scrubbed, under whatever key and at whatever
 * depth, as the ledger stores a delivery. The hook keeps the original, so a steer delivered now carries its text whole;
 * one held for a later event goes out as it was written here.
 */
export const HELD_STEERS: WholeStore = { kind: "whole", folder: "held", file: ".json", noun: "held steer file", form: scrubValue };
/** That a Cursor cloud session's start was sent, and the session-start note it still owes the model: every string scrubbed. */
export const CURSOR_CLOUD_START: WholeStore = { kind: "whole", folder: "held", file: ".json.cloud-start", noun: "Cursor cloud start file", form: scrubValue };
/** The ids of Codex's shell patch calls waiting for their result, kept as written; anything else in the list scrubbed. */
export const CODEX_PATCH_CALLS: WholeStore = {
  kind: "whole", folder: "held", file: ".patches", noun: "Codex patch call file",
  form: <Value>(calls: Value) => listForDisk(calls, id => (typeof id === "string" ? id : scrubValue(id))) as Value,
};
/** A Cursor session's open tool calls: each call's `TOOL_CALL_KEPT` as written, every other string scrubbed. */
export const CURSOR_TOOL_CALLS: WholeStore = {
  kind: "whole", folder: "held", file: ".json.calls", noun: "Cursor tool call file",
  form: <Value>(calls: Value) => listForDisk(calls, call => keptForDisk(call, TOOL_CALL_KEPT)) as Value,
};
/**
 * How far a hook read a Cursor session's transcript: what `TRANSCRIPT_MARK_KEPT` names as written, every other string
 * scrubbed.
 */
export const CURSOR_TRANSCRIPT_MARK: WholeStore = {
  kind: "whole", folder: "held", file: ".json.transcript", noun: "Cursor transcript mark",
  form: <Value>(mark: Value) => keptForDisk(mark, TRANSCRIPT_MARK_KEPT) as Value,
};
/** That a Claude Code session started a command in the background: the file's being there is the record. */
export const CLAUDE_BACKGROUND_MARK: FixedStore = { kind: "fixed", folder: "held", file: ".json.background", noun: "Claude Code background mark", text: "" };
/** The records folder's `.gitignore`, `*`: every account recording there may read it, so it is `0644`. */
export const RECORDS_GITIGNORE: FixedStore = {
  kind: "fixed", folder: "records", file: ".gitignore", noun: "records .gitignore", text: "# Created by Rerail: session records stay out of Git.\n*\n", mode: 0o644,
};

/**
 * Every kind of file a session's records hold. Each is written only here, in its disk form, through `ledger-paths`
 * (the check `session-records` of `scripts/check/check-owned-builtins.mjs` refuses a write anywhere else), and
 * `rerail scrub` scrubs each file of each store this list names with the same form.
 */
export const SESSION_RECORD_STORES: readonly RecordStore[] = [
  SESSION_LEDGER, WATERMARKS, HELD_STEERS, CURSOR_CLOUD_START, CODEX_PATCH_CALLS, CURSOR_TOOL_CALLS, CURSOR_TRANSCRIPT_MARK,
  CLAUDE_BACKGROUND_MARK, RECORDS_GITIGNORE,
];

/** Where the next line of a JSON-lines record file goes: after a newline its last line lacks, or over a write cut short. */
export interface JsonlAppendState {
  prefix: "" | "\n";
  truncateTo: number | null;
}

/**
 * Appends `value` to the file of `store` at `path` as one line in the store's form, through a descriptor that follows
 * no symlink, in a folder checked as `makeLedgerFolder` checks it, first cutting off a last line a write left unfinished
 * (`truncateTo`) through a descriptor of its own: on Windows one opened to append may only append, and its truncate
 * fails with EPERM.
 */
export async function appendRecordLine(store: LineStore, path: string, value: unknown, state: JsonlAppendState): Promise<void> {
  await makeLedgerFolder(dirname(path));
  if (state.truncateTo !== null) await truncateLedgerFile(path, state.truncateTo);
  const handle = await openLedgerFile(path, constants.O_WRONLY | constants.O_APPEND | constants.O_CREAT);
  try {
    await handle.appendFile(`${state.prefix}${JSON.stringify(store.form(value))}\n`, "utf8");
  } finally {
    await handle.close();
  }
  state.prefix = "";
  state.truncateTo = null;
}

/** Cuts the session record file at `path` to its first `bytes` bytes, through a descriptor that follows no symlink. */
async function truncateLedgerFile(path: string, bytes: number): Promise<void> {
  const handle = await openLedgerFile(path, constants.O_WRONLY | constants.O_CREAT);
  try {
    await handle.truncate(bytes);
  } finally {
    await handle.close();
  }
}

/** Replaces the file of `store` at `path` whole with `value` in the store's form (`writeLedgerFile`). */
export async function writeRecord(store: WholeStore, path: string, value: unknown): Promise<void> {
  await writeLedgerFile(path, dirname(path), JSON.stringify(store.form(value)));
}

/** Writes the file of `store` at `path` whole with the store's own text (`writeLedgerFile`). */
export async function writeFixedRecord(store: FixedStore, path: string): Promise<void> {
  await writeLedgerFile(path, dirname(path), store.text, store.mode);
}

/**
 * Opens the file of `store` at `path` with `flags` (`openLedgerFile`), for `rerail scrub`, which rewrites each of its
 * lines in place in the store's form (`scrubbedRecordLine`).
 */
export async function openRecordLines(store: LineStore, path: string, flags: number): Promise<FileHandle> {
  if (!path.endsWith(store.file)) throw new Error(`${path} is no ${store.noun}`);
  return await openLedgerFile(path, flags);
}

/**
 * A line of a file of `store` as `rerail scrub` writes it back: its value in the store's form, so a text under a key
 * this build does not know, or one a damaged byte or a hand edit renamed or added, is scrubbed as any other is.
 * Undefined when the value stays as it is, or the line is no JSON.
 */
export function scrubbedRecordLine(store: LineStore, line: string): string | undefined {
  let value: unknown;
  try {
    value = JSON.parse(line);
  } catch {
    return undefined;
  }
  const stored = store.form(value);
  return stored === value ? undefined : JSON.stringify(stored);
}
