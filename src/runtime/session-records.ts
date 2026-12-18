import { constants } from "node:fs";
import { type FileHandle } from "node:fs/promises";
import { basename, dirname } from "node:path";
import type { AdapterDelivery, CallEffect, ConflictNotice, SteerRule } from "../engine/adapter-contract.js";
import { VIOLATION_IDENTITY } from "../engine/audit/audit.js";
import { ledgerPreimage, type Preimage } from "../engine/code-rule/tool-result/ledger-preimage.js";
import type { SteerRuleSource } from "../engine/code-rule/steer-origin.js";
import type { ContentItem, ContentMetadata, ContentRef, Watermark, WatermarkAssignment } from "../engine/native/semantic-types.js";
import { scrubValue, scrubValueBut } from "../engine/secret-scrub.js";
import { linePrefix, type LastLine } from "../engine/storage/file-lines.js";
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
type DiskForm = (value: unknown) => unknown;

/** The type mark of a listed store. TypeScript drops protected members from a spread. */
class ListedStore {
  declare protected readonly listedStore: true;
}

function listed<Store extends object>(store: Store): Store & ListedStore {
  return Object.assign(new ListedStore(), store);
}

interface StoreFile extends ListedStore {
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

type LineOf<Type extends LedgerEntry["type"]> = Extract<LedgerEntry, { type: Type }>;
type EditEffect = Extract<CallEffect, { kind: "edit" }>;

type MutationOf<Operation extends LineOf<"rule-mutation">["mutation"]["operation"]> = Extract<LineOf<"rule-mutation">["mutation"], { operation: Operation }>;

/** What a conversation rule's line keeps out of the walk: its mutation, which takes its own form (`mutationForDisk`). */
const RULE_LINE_KEPT: ReadonlySet<keyof LineOf<"rule-mutation">> = new Set(["mutation"] satisfies Array<keyof LineOf<"rule-mutation">>);
/** What a removal keeps as written: its operation and the ids of the rules it removes, all a session opened again reads. */
const REMOVAL_KEPT: ReadonlySet<keyof MutationOf<"remove">> = new Set(["operation", "ids"] satisfies Array<keyof MutationOf<"remove">>);
/**
 * What any other mutation keeps as written: its operation, its rule, which a session opened again gives back as it was
 * made, and whether it replaces one, all that session reads of a mutation that is no removal (`applyRuleMutation`).
 */
const UPSERT_KEPT: ReadonlySet<keyof MutationOf<"upsert">> = new Set(["operation", "rule", "replace"] satisfies Array<keyof MutationOf<"upsert">>);
/** What an event's line keeps as written: its id, by which a session opened again skips the event and finds lost ones. */
const EVENT_LINE_KEPT: ReadonlySet<keyof LineOf<"event">> = new Set(["eventId"] satisfies Array<keyof LineOf<"event">>);
/** What a rule match's line keeps as written: its rule's id, by which a session opened again restores the match. */
const MATCH_LINE_KEPT: ReadonlySet<keyof LineOf<"rule-match">> = new Set(["ruleId"] satisfies Array<keyof LineOf<"rule-match">>);
/** What a code-rule call's result or a secret call's line keeps as written: the call's id, by which it closes the call. */
const CALL_ID_KEPT: ReadonlySet<keyof LineOf<"policy-result" | "secret-call">> = new Set(["toolCallId"] satisfies Array<keyof LineOf<"secret-call">>);
/** What a secret call's result keeps as written: its call's id and its event's, whose sample a session leaves out. */
const SECRET_RESULT_KEPT: ReadonlySet<keyof LineOf<"secret-result">> = new Set(["toolCallId", "eventId"] satisfies Array<keyof LineOf<"secret-result">>);
/**
 * What a code-rule call's line keeps out of the walk: its id and its subagent's, by which a session opened again matches
 * the call's result and steer, the files it names and the folder it ran in, as written, since that session checks the
 * call by them, and its effect and preimages, which take their own forms (`callLineForDisk`).
 */
const CALL_LINE_KEPT: ReadonlySet<keyof LineOf<"policy-call">> = new Set(
  ["toolCallId", "agentId", "paths", "cwd", "effect", "preimages"] satisfies Array<keyof LineOf<"policy-call">>,
);
/** The files an edit wrote, which a session opened again checks. Other effects do not name files. */
const EDIT_EFFECT_KEPT: ReadonlySet<keyof EditEffect> = new Set(["files"] satisfies Array<keyof EditEffect>);
/** What a preimage keeps as written: its text, which `ledgerPreimage` has judged and a rewind puts back as the file. */
const PREIMAGE_KEPT: ReadonlySet<keyof Preimage> = new Set(["text"] satisfies Array<keyof Preimage>);
/** What an owed line keeps out of the walk: each list takes its own disk form. */
const OWED_LINE_KEPT: ReadonlySet<keyof OwedEntry> = new Set(["steers", "findings"] satisfies Array<keyof OwedEntry>);
/** Both kinds keep scope and digest paths for the stale-file check. Only a steer has a delivery. */
const OWED_STEER_KEPT: ReadonlySet<keyof OwedSteer> = new Set(
  ["scope", "digests", "delivery"] satisfies Array<keyof OwedSteer>,
);
/** Only a finding has a violation and a rule source. */
const OWED_FINDING_KEPT: ReadonlySet<keyof OwedFinding> = new Set(
  ["scope", "digests", "violation", "source"] satisfies Array<keyof OwedFinding>,
);
/**
 * What an owed finding's violation keeps as written: what identifies it in the database (`VIOLATION_IDENTITY`) but its
 * span, which a session opened again reads as six numbers alone (`OwedEntrySchema`). The walk leaves numbers, so the
 * span reads back as before, and a key added to it is scrubbed. The database keeps a span whole, since its history's
 * key reads the span's whole JSON; nothing reads an owed span so.
 */
const OWED_VIOLATION_KEPT: ReadonlySet<string> = new Set([...VIOLATION_IDENTITY].filter(key => key !== "span"));
/** What an owed finding's rule source keeps as written: its pack's id, by which the steer names the pack it is from. */
const SOURCE_KEPT: ReadonlySet<keyof SteerRuleSource> = new Set(["packId"] satisfies Array<keyof SteerRuleSource>);
/** What a delivery's line keeps out of the walk: its delivery, which takes its own form (`deliveryForDisk`). */
const DELIVERY_LINE_KEPT: ReadonlySet<keyof LineOf<"delivery">> = new Set(["delivery"] satisfies Array<keyof LineOf<"delivery">>);
/**
 * What a delivery keeps out of the walk, wherever a session's records hold one (its ledger line, an owed steer, a held
 * steer): the session, subagent and tool call it is for and the rules it credits, as written, by which a session opened
 * again or a later hook hands it to its agent and counts it (`#takeOwed`, `routeDeliveries`), and its rules and
 * conflict, each of which keeps its id (`deliveryForDisk`). Its text is scrubbed, as every other string.
 */
const DELIVERY_KEPT: ReadonlySet<keyof AdapterDelivery> = new Set(
  ["sessionId", "agentId", "toolCallId", "ruleIds", "rules", "conflict"] satisfies Array<keyof AdapterDelivery>,
);
/** What a delivery's rule keeps as written: its id, by which a hook links the rule's page (`linkDeliveries`). */
const STEER_RULE_KEPT: ReadonlySet<keyof SteerRule> = new Set(["id"] satisfies Array<keyof SteerRule>);
/** What a delivery's conflict keeps as written: its id, by which a hook links the conflict's page. */
const CONFLICT_KEPT: ReadonlySet<keyof ConflictNotice> = new Set(["id"] satisfies Array<keyof ConflictNotice>);
/** What a sample's line keeps out of the walk: the sample, which takes its own form (`sampleForDisk`). */
const SAMPLE_LINE_KEPT: ReadonlySet<keyof LineOf<"sample">> = new Set(["item"] satisfies Array<keyof LineOf<"sample">>);
/**
 * What a sample keeps out of the walk: where it is from (`ref`), which keeps what `REF_KEPT` names, and its `metadata`,
 * which keeps what `SAMPLE_METADATA_KEPT` names. Its text is scrubbed.
 */
const SAMPLE_KEPT: ReadonlySet<keyof ContentItem> = new Set(["ref", "metadata"] satisfies Array<keyof ContentItem>);
/**
 * What a sample's ref and a watermark's target keep as written: the source, id and revision by which a session's samples
 * and the watermarks on them find the content. A session opened again reads a ref through its schema, which reads its
 * span's numbers alone, so the walk leaves those and scrubs a key added to the ref or to its span.
 */
const REF_KEPT: ReadonlySet<keyof ContentRef> = new Set(["source", "id", "revision"] satisfies Array<keyof ContentRef>);
/** What a sample's metadata keeps as written: the owner, session and fields a conversation rule selects samples by. */
const SAMPLE_METADATA_KEPT: ReadonlySet<keyof ContentMetadata> = new Set(["owner", "session", "fields"] satisfies Array<keyof ContentMetadata>);

/** A form of a ledger line of one type. */
type LineForm = (line: Readonly<Record<string, unknown>>) => unknown;

/** The form that keeps the values of `kept` as written and scrubs every other string. */
const keeping = (kept: ReadonlySet<string>): LineForm => line => scrubValueBut(line, kept);

/**
 * The form of each type of ledger line a session opened again reads back: a turn's line and the tracking start's hold
 * nothing it reads, and a line of a type this build does not write is scrubbed whole.
 */
const LEDGER_LINE_FORMS: ReadonlyMap<string, LineForm> = new Map<string, LineForm>([
  ["event", keeping(EVENT_LINE_KEPT)],
  ["sample", line => withValues(scrubValueBut(line, SAMPLE_LINE_KEPT), { item: sampleForDisk(line.item) })],
  ["delivery", line => withValues(scrubValueBut(line, DELIVERY_LINE_KEPT), { delivery: deliveryForDisk(line.delivery) })],
  ["rule-mutation", line => withValues(scrubValueBut(line, RULE_LINE_KEPT), { mutation: mutationForDisk(line.mutation) })],
  ["rule-match", keeping(MATCH_LINE_KEPT)],
  ["policy-call", callLineForDisk],
  ["policy-result", keeping(CALL_ID_KEPT)],
  ["secret-call", keeping(CALL_ID_KEPT)],
  ["secret-result", keeping(SECRET_RESULT_KEPT)],
  ["owed", owedLineForDisk],
] satisfies Array<[LedgerEntry["type"], LineForm]>);

/**
 * A session ledger line's value as every writer of the ledger and `rerail scrub` write it, whatever its type and keys:
 * every string scrubbed of secrets (`scrubValue`), under whatever key and at whatever depth, keys included, but what
 * the ledger keeps as written, named once a type of line (`LEDGER_LINE_FORMS`): each id a session opened again finds a
 * line's event, call, subagent, rule or steer by, what it reads of a conversation rule's mutation (`mutationForDisk`):
 * the rule as made, or the ids a removal names, a sample's source (`REF_KEPT`), a code-rule call's files, folder
 * and preimages' text (`callLineForDisk`), and the files and finding an owed steer or finding names
 * (`owedLineForDisk`). The session keeps the original in memory, so matching and steers see it. `line` itself when
 * nothing changes.
 */
function ledgerLineForDisk(line: unknown): unknown {
  if (!isRecord(line)) return scrubValue(line);
  const form = typeof line.type === "string" ? LEDGER_LINE_FORMS.get(line.type) : undefined;
  return form === undefined ? scrubValue(line) : form(line);
}

/**
 * A delivery as a session's records keep it: what `DELIVERY_KEPT` names as written, each rule with its id
 * (`STEER_RULE_KEPT`) and its conflict with its id (`CONFLICT_KEPT`) as written; every other string scrubbed.
 */
function deliveryForDisk(delivery: unknown): unknown {
  if (!isRecord(delivery)) return scrubValue(delivery);
  const rules = listForDisk(delivery.rules, rule => keptForDisk(rule, STEER_RULE_KEPT));
  return withValues(scrubValueBut(delivery, DELIVERY_KEPT), { rules, conflict: keptForDisk(delivery.conflict, CONFLICT_KEPT) });
}

/**
 * A conversation rule's mutation as the ledger keeps it: what a session opened again reads of a removal
 * (`REMOVAL_KEPT`) or of any other mutation (`UPSERT_KEPT`) as written, every other string scrubbed.
 */
function mutationForDisk(mutation: unknown): unknown {
  return keptForDisk(mutation, isRecord(mutation) && mutation.operation === "remove" ? REMOVAL_KEPT : UPSERT_KEPT);
}

/** A sample as the ledger keeps it: its ref with `REF_KEPT` and its metadata with `SAMPLE_METADATA_KEPT` as written. */
function sampleForDisk(item: unknown): unknown {
  if (!isRecord(item)) return scrubValue(item);
  const ref = keptForDisk(item.ref, REF_KEPT);
  return withValues(scrubValueBut(item, SAMPLE_KEPT), { ref, metadata: keptForDisk(item.metadata, SAMPLE_METADATA_KEPT) });
}

/**
 * A code-rule call keeps its identity, an edit effect's files, and each preimage in its ledger form under its path.
 * Every other string is scrubbed.
 */
function callLineForDisk(line: Readonly<Record<string, unknown>>): Readonly<Record<string, unknown>> {
  const effect = effectForDisk(line.effect);
  const preimages = valuesForDisk(line.preimages, preimageForDisk);
  return withValues(scrubValueBut(line, CALL_LINE_KEPT), { effect, preimages });
}

function effectForDisk(effect: unknown): unknown {
  if (isRecord(effect) && effect.kind === "edit") return scrubValueBut(effect, EDIT_EFFECT_KEPT);
  return scrubValue(effect);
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

function owedLineForDisk(line: Readonly<Record<string, unknown>>): Readonly<Record<string, unknown>> {
  const steers = listForDisk(line.steers, owedSteerForDisk);
  const findings = listForDisk(line.findings, owedFindingForDisk);
  return withValues(scrubValueBut(line, OWED_LINE_KEPT), { steers, findings });
}

function owedSteerForDisk(steer: unknown): unknown {
  if (!isRecord(steer)) return scrubValue(steer);
  const digests = valuesForDisk(steer.digests, scrubValue);
  return withValues(scrubValueBut(steer, OWED_STEER_KEPT), { digests, delivery: deliveryForDisk(steer.delivery) });
}

function owedFindingForDisk(finding: unknown): unknown {
  if (!isRecord(finding)) return scrubValue(finding);
  const digests = valuesForDisk(finding.digests, scrubValue);
  const violation = keptForDisk(finding.violation, OWED_VIOLATION_KEPT);
  const source = keptForDisk(finding.source, SOURCE_KEPT);
  return withValues(scrubValueBut(finding, OWED_FINDING_KEPT), { digests, violation, source });
}

/** What a watermarks line keeps out of the walk: its assignments, which take their own form (`assignmentForDisk`). */
const WATERMARKS_LINE_KEPT: ReadonlySet<"assignments"> = new Set(["assignments"] as const);
/**
 * What an assignment keeps out of the walk: its id, as written, which a session opened again reads back, and the
 * content it marks and its watermark, which take their own forms (`REF_KEPT`, `WATERMARK_KEPT`).
 */
const ASSIGNMENT_KEPT: ReadonlySet<keyof WatermarkAssignment> = new Set(["id", "target", "watermark"] satisfies Array<keyof WatermarkAssignment>);
/** What a watermark keeps as written: the names that say which mark it is, and whose it is, which a rule matches by. */
const WATERMARK_KEPT: ReadonlySet<keyof Watermark> = new Set(["namespace", "key", "owner"] satisfies Array<keyof Watermark>);

/**
 * A line of a session's `watermarks.jsonl` as its store writes it: each assignment's id, its target's source, id and
 * revision, and its watermark's namespace, key and owner as written, every other string scrubbed (a mark's value and
 * provenance among them).
 */
function watermarksLineForDisk(line: unknown): unknown {
  if (!isRecord(line)) return scrubValue(line);
  return withValues(scrubValueBut(line, WATERMARKS_LINE_KEPT), { assignments: listForDisk(line.assignments, assignmentForDisk) });
}

/** One watermark assignment as `watermarksLineForDisk` keeps it. */
function assignmentForDisk(assignment: unknown): unknown {
  if (!isRecord(assignment)) return scrubValue(assignment);
  const target = keptForDisk(assignment.target, REF_KEPT);
  return withValues(scrubValueBut(assignment, ASSIGNMENT_KEPT), { target, watermark: keptForDisk(assignment.watermark, WATERMARK_KEPT) });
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

export interface KeptCall {
  key: string;
  toolUseId: string;
}

export interface CursorTranscriptState {
  path: string | null;
  offset: number;
  latestAssistantText: string;
  nativeTextMode: boolean;
}

type SafeParseResult<T> = { success: true; data: T } | { success: false; data?: undefined; error: Error };

function parseKeptCall(obj: unknown): SafeParseResult<KeptCall> {
  if (!isRecord(obj) || Object.keys(obj).length !== 2 || typeof obj.key !== "string" || typeof obj.toolUseId !== "string") {
    return { success: false, error: new Error("Invalid Cursor tool call entry") };
  }
  return { success: true, data: { key: obj.key, toolUseId: obj.toolUseId } };
}

export const CursorToolCallsSchema = {
  element: {
    safeParse: parseKeptCall,
    parse(value: unknown): KeptCall {
      const result = parseKeptCall(value);
      if (!result.success) throw result.error;
      return result.data;
    },
  },
  safeParse(value: unknown): SafeParseResult<KeptCall[]> {
    if (!Array.isArray(value)) return { success: false, error: new Error("Invalid Cursor tool calls list") };
    const out: KeptCall[] = [];
    for (const item of value) {
      const parsed = parseKeptCall(item);
      if (!parsed.success) return { success: false, error: parsed.error };
      out.push(parsed.data);
    }
    return { success: true, data: out };
  },
  parse(value: unknown): KeptCall[] {
    const result = this.safeParse(value);
    if (!result.success) throw result.error;
    return result.data;
  },
};

function transcriptPosition(obj: Readonly<Record<string, unknown>>): obj is Readonly<Record<string, unknown>> & Pick<CursorTranscriptState, "path" | "offset"> {
  return (obj.path === null || typeof obj.path === "string")
    && typeof obj.offset === "number" && Number.isInteger(obj.offset) && obj.offset >= 0;
}

function parseCursorTranscriptState(obj: unknown): SafeParseResult<CursorTranscriptState> {
  if (!isRecord(obj) || Object.keys(obj).length !== 4 || !transcriptPosition(obj)
    || typeof obj.latestAssistantText !== "string" || typeof obj.nativeTextMode !== "boolean") {
    return { success: false, error: new Error("Invalid Cursor transcript state") };
  }
  return {
    success: true,
    data: {
      path: obj.path,
      offset: obj.offset,
      latestAssistantText: obj.latestAssistantText,
      nativeTextMode: obj.nativeTextMode,
    },
  };
}

export const CursorTranscriptStateSchema = {
  safeParse: parseCursorTranscriptState,
  parse(value: unknown): CursorTranscriptState {
    const result = parseCursorTranscriptState(value);
    if (!result.success) throw result.error;
    return result.data;
  },
};

/** What Cursor's tool-call file keeps of each call as written: the digest of its tool and input, and Cursor's id for it. */
const TOOL_CALL_KEPT: ReadonlySet<keyof KeptCall> = new Set(["key", "toolUseId"] satisfies Array<keyof KeptCall>);
/**
 * What Cursor's transcript mark keeps as written: the transcript's path, which the next hook compares with Cursor's,
 * and the agent's last reply, which the hook that reads the turn's end gives as its text for the rules that check it
 * there, and which Cursor keeps in its own transcript file (docs/threat-model.md).
 */
const TRANSCRIPT_MARK_KEPT: ReadonlySet<keyof CursorTranscriptState> = new Set(
  ["path", "latestAssistantText"] satisfies Array<keyof CursorTranscriptState>,
);

/** The session ledger, `<session>/events.jsonl` (`ledgerLineForDisk`). */
export const SESSION_LEDGER: LineStore = listed({
  kind: "lines", folder: "session", file: "events.jsonl", noun: "session ledger", form: ledgerLineForDisk,
});
/** The session's watermark assignments, a line for each revision (`watermarksLineForDisk`). */
export const WATERMARKS: LineStore = listed({
  kind: "lines", folder: "session", file: "watermarks.jsonl", noun: "watermarks file", form: watermarksLineForDisk,
});
/**
 * The steers a hook holds for its agent's next context event: each one as the ledger stores a delivery
 * (`deliveryForDisk`), every other string scrubbed. The hook keeps the original, so a steer delivered now carries its
 * text whole; one held for a later event goes out as it was written here.
 */
export const HELD_STEERS: WholeStore = listed({
  kind: "whole", folder: "held", file: ".json", noun: "held steer file",
  form: (steers: unknown) => listForDisk(steers, deliveryForDisk),
});
/** That a Cursor cloud session's start was sent, and the session-start note it still owes the model: every string scrubbed. */
export const CURSOR_CLOUD_START: WholeStore = listed({
  kind: "whole", folder: "held", file: ".json.cloud-start", noun: "Cursor cloud start file", form: scrubValue<unknown>,
});
/** The ids of Codex's shell patch calls waiting for their result, kept as written; anything else in the list scrubbed. */
export const CODEX_PATCH_CALLS: WholeStore = listed({
  kind: "whole", folder: "held", file: ".patches", noun: "Codex patch call file",
  form: (calls: unknown) => listForDisk(calls, id => (typeof id === "string" ? id : scrubValue(id))),
});
/** A Cursor session's open tool calls: each call's `TOOL_CALL_KEPT` as written, every other string scrubbed. */
export const CURSOR_TOOL_CALLS: WholeStore = listed({
  kind: "whole", folder: "held", file: ".json.calls", noun: "Cursor tool call file",
  form: (calls: unknown) => listForDisk(calls, call => keptForDisk(call, TOOL_CALL_KEPT)),
});
/**
 * How far a hook read a Cursor session's transcript: what `TRANSCRIPT_MARK_KEPT` names as written, every other string
 * scrubbed. Syncs before the rename so a crash after it does not leave a partial mark.
 */
export const CURSOR_TRANSCRIPT_MARK: WholeStore = listed({
  kind: "whole", folder: "held", file: ".json.transcript", noun: "Cursor transcript mark",
  form: (mark: unknown) => keptForDisk(mark, TRANSCRIPT_MARK_KEPT),
});
/** That a Claude Code session started a command in the background: the file's being there is the record. */
export const CLAUDE_BACKGROUND_MARK: FixedStore = listed({
  kind: "fixed", folder: "held", file: ".json.background", noun: "Claude Code background mark", text: "",
});
/** The records folder's `.gitignore`, `*`: every account recording there may read it, so it is `0644`. */
export const RECORDS_GITIGNORE: FixedStore = listed({
  kind: "fixed", folder: "records", file: ".gitignore", noun: "records .gitignore",
  text: "# Created by Rerail: session records stay out of Git.\n*\n", mode: 0o644,
});

/**
 * The stores a session's writers and `rerail scrub` share. The `session-records` check keeps calls to the ledger
 * file writers in this module. TypeScript rejects fresh literals and spreads as stores: they lack `ListedStore`'s
 * protected mark. A cast or `Object.assign` keeps that mark, so each writer also refuses a store this list does not
 * hold (`assertListed`).
 */
export const SESSION_RECORD_STORES: readonly RecordStore[] = [
  SESSION_LEDGER, WATERMARKS, HELD_STEERS, CURSOR_CLOUD_START, CODEX_PATCH_CALLS, CURSOR_TOOL_CALLS, CURSOR_TRANSCRIPT_MARK,
  CLAUDE_BACKGROUND_MARK, RECORDS_GITIGNORE,
];

/** The stores of `SESSION_RECORD_STORES`, by identity: a copy of one is no member. */
const LISTED_STORES: ReadonlySet<RecordStore> = new Set(SESSION_RECORD_STORES);

/**
 * Throws unless `store` is itself one of `SESSION_RECORD_STORES`, before anything is written: `rerail scrub` reads only
 * the files of the listed stores, so a file written through any other store would never be scrubbed.
 */
function assertListed(store: RecordStore): void {
  if (!LISTED_STORES.has(store)) {
    throw new Error(`${store.noun} (${store.file}) is no store of SESSION_RECORD_STORES: rerail scrub would never read its files`);
  }
}

type Cut = Pick<LastLine, "start" | "end">;

/** The unfinished bytes seen on open or after a failed append, if any. */
export interface JsonlAppendState {
  cut: Cut | null;
}

/**
 * Appends `value` as one line in the store's form, without following symlinks. Check any unfinished write against
 * the live file before trimming it. The last byte on the append descriptor decides whether the new line needs a
 * separator: scrub can leave a cut reserve after the session reads the file.
 */
export async function appendRecordLine(store: LineStore, path: string, value: unknown, state: JsonlAppendState): Promise<void> {
  assertListed(store);
  await makeLedgerFolder(dirname(path));
  if (state.cut !== null) await trimUnfinishedLine(path, state.cut);
  state.cut = null;
  const handle = await openLedgerFile(path, constants.O_RDWR | constants.O_APPEND | constants.O_CREAT);
  try {
    const text = JSON.stringify(store.form(value));
    const { size } = await handle.stat();
    const prefix = linePrefix(handle.fd, size);
    try {
      await handle.appendFile(`${prefix}${text}\n`, "utf8");
    } catch (error) {
      await noteCut(handle, size, state);
      throw error;
    }
  } finally {
    await handle.close();
  }
}

/**
 * Notes in `state` the unfinished bytes a failed append left past `size`. A write of just the separator leaves none. A
 * read that fails here notes nothing, and the append's own error stays the one its caller gets.
 */
async function noteCut(handle: FileHandle, size: number, state: JsonlAppendState): Promise<void> {
  try {
    const { size: end } = await handle.stat();
    if (end > size && linePrefix(handle.fd, end)) state.cut = { start: size, end };
  } catch {
    // The append's error says what failed; this read only looked for what it left.
  }
}

/** Windows refuses truncation on an append descriptor. Check and trim on a separate descriptor to the same file. */
async function trimUnfinishedLine(path: string, cut: Cut): Promise<void> {
  const handle = await openLedgerFile(path, constants.O_RDWR | constants.O_CREAT);
  try {
    // Scrub can move good entries past the old offset. Truncating a shorter replacement would pad it with zeros.
    const { size } = await handle.stat();
    if (size === cut.end && linePrefix(handle.fd, size)) await handle.truncate(cut.start);
  } finally {
    await handle.close();
  }
}

/** Replaces the file at `path` with the store's disk form, synced before the rename. */
export async function writeRecord(store: WholeStore, path: string, value: unknown): Promise<void> {
  assertListed(store);
  await writeLedgerFile(path, dirname(path), JSON.stringify(store.form(value)));
}

/** Writes the file of `store` at `path` whole with the store's own text (`writeLedgerFile`). */
export async function writeFixedRecord(store: FixedStore, path: string): Promise<void> {
  assertListed(store);
  await writeLedgerFile(path, dirname(path), store.text, store.mode);
}

/** A single ledger entry or watermark can be a complete copy even without a final newline. */
export function isRecordLine(value: unknown): boolean {
  return isRecord(value) && (typeof value.type === "string" || Array.isArray(value.assignments));
}

/** A copy has no reliable suffix. Pick the writer's form from the fields its reader keeps. */
export function heldCopyStore(value: unknown, path: string): WholeStore {
  if (!Array.isArray(value)) return heldObjectStore(value);
  if (value.some(item => isRecord(item) && "sessionId" in item)) return HELD_STEERS;
  if (value.some(item => isRecord(item) && "toolUseId" in item)) return CURSOR_TOOL_CALLS;
  // A copied patch list can keep its filename or sit beside the Codex original. Elsewhere a stray string is text.
  if (patchListPath(path) && value.some(item => typeof item === "string")) return CODEX_PATCH_CALLS;
  return HELD_STEERS;
}

const patchListPath = (path: string): boolean => basename(dirname(path)) === "codex-pending" || /^[0-9a-f]{64}\.patches$/iu.test(basename(path));

function heldObjectStore(value: unknown): WholeStore {
  return isRecord(value) && "path" in value && "latestAssistantText" in value ? CURSOR_TRANSCRIPT_MARK : CURSOR_CLOUD_START;
}

/** Scrub opens listed files without following links. A renamed copy has no store name to check. */
export async function openRecordLines(store: LineStore | undefined, path: string, flags: number): Promise<FileHandle> {
  if (store !== undefined) assertListed(store);
  return await openLedgerFile(path, flags);
}

/**
 * A line of a file of `store` as `rerail scrub` writes it back: its value in the store's form, so a text under a key
 * this build does not know, or one a damaged byte or a hand edit renamed or added, is scrubbed as any other is.
 * Undefined when the value stays as it is, or the line is no JSON.
 */
export function scrubbedRecordLine(store: LineStore | undefined, line: string): string | undefined {
  let value: unknown;
  try {
    value = JSON.parse(line);
  } catch {
    return undefined;
  }
  // A watermark revision has assignments, while a ledger entry has a type. Trust the store for originals.
  const source = store ?? (isRecord(value) && Array.isArray(value.assignments) ? WATERMARKS : SESSION_LEDGER);
  const stored = source.form(value);
  return stored === value ? undefined : JSON.stringify(stored);
}
