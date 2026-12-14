import { open, stat, type FileHandle } from "node:fs/promises";
import type { AdapterEvent, AdapterSession, RerailEventLoop } from "../../engine/adapter-contract.js";
import { createHash } from "node:crypto";
import { readHeldFile, type HeldFile, type HeldRead } from "../../harness/pending/held-file.js";
import { pendingPath, type HookInput, persistPending } from "../../harness/hook-adapter.js";
import { steers } from "../../engine/catalog/rule-mode.js";
import type { CursorTranscriptState } from "../../runtime/session-records.js";

interface TranscriptPart {
  type: string;
  text?: string | undefined;
  [key: string]: unknown;
}

interface TranscriptRecord {
  role?: string | undefined;
  type?: string | undefined;
  status?: string | undefined;
  message?: { content: TranscriptPart[]; [key: string]: unknown } | undefined;
  [key: string]: unknown;
}

function isObjectRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function parseTranscriptPart(value: unknown): TranscriptPart | undefined {
  if (!isObjectRecord(value) || typeof value.type !== "string") return undefined;
  if (value.text !== undefined && typeof value.text !== "string") return undefined;
  return value as TranscriptPart;
}

function parseTranscriptRecord(value: unknown): TranscriptRecord | undefined {
  if (!isObjectRecord(value)) return undefined;
  if (value.role !== undefined && typeof value.role !== "string") return undefined;
  if (value.type !== undefined && typeof value.type !== "string") return undefined;
  if (value.status !== undefined && typeof value.status !== "string") return undefined;
  if (value.message !== undefined) {
    if (!isObjectRecord(value.message) || !Array.isArray(value.message.content)) return undefined;
    for (const part of value.message.content) if (parseTranscriptPart(part) === undefined) return undefined;
  }
  return value as TranscriptRecord;
}

function parseTranscriptState(value: unknown): CursorTranscriptState | undefined {
  if (!isObjectRecord(value) || Object.keys(value).length !== 4) return undefined;
  if (value.path !== null && typeof value.path !== "string") return undefined;
  if (typeof value.offset !== "number" || !Number.isInteger(value.offset) || value.offset < 0) return undefined;
  if (typeof value.latestAssistantText !== "string" || typeof value.nativeTextMode !== "boolean") return undefined;
  return { path: value.path, offset: value.offset, latestAssistantText: value.latestAssistantText, nativeTextMode: value.nativeTextMode };
}

const INITIAL_STATE: CursorTranscriptState = {
  path: null,
  offset: 0,
  latestAssistantText: "",
  nativeTextMode: false,
};

function isErrno(error: unknown, code: string): boolean {
  return error instanceof Error && (error as NodeJS.ErrnoException).code === code;
}

function transcriptStatePath(storageRoot: string, sessionId: string): string {
  return `${pendingPath(storageRoot, "cursor", sessionId)}.transcript`;
}

/**
 * A sidecar that does not parse, as a hand edit or a system crash right after its write can leave it, holds no offset
 * the reader can trust, so the reader starts again from the transcript's first line, as for a session with no sidecar:
 * each line keeps its event id (`recordEventId`), so the daemon drops the lines it recorded before and checks the ones
 * it never had. Nothing is read from the damaged text: a session that sends its own text (`sendsOwnText`) reads its
 * transcript until its next prompt marks it again, and the prompts and replies its hooks sent are recorded once more
 * under the transcript's ids. The sidecar is replaced by the start, so no later hook meets it.
 */
const TRANSCRIPT_MARK: HeldFile<CursorTranscriptState> = {
  holds: "how far Rerail has read this Cursor session's transcript",
  lost: "the transcript is read again from its first line",
  decode: parseTranscriptState,
  replacement: () => ({ ...INITIAL_STATE }),
};

/**
 * The session's sidecar at `path` (`readHeldFile`, naming a damaged one for the hook `event`, `read` saying how), or the
 * transcript's start where there is none.
 */
async function readState(path: string, event: string, read?: HeldRead): Promise<CursorTranscriptState> {
  return (await readHeldFile(path, TRANSCRIPT_MARK, event, read)) ?? { ...INITIAL_STATE };
}

/** The hook's name for the failure log. */
export function hookName(input: HookInput): string {
  return typeof input.hook_event_name === "string" ? input.hook_event_name : "unknown";
}

async function writeState(path: string, state: CursorTranscriptState): Promise<void> {
  const { CURSOR_TRANSCRIPT_MARK, writeRecord } = await import("../../runtime/session-records.js");
  await writeRecord(CURSOR_TRANSCRIPT_MARK, path, state);
}

function userText(record: TranscriptRecord): string | undefined {
  if (record.role !== "user" || record.message === undefined) return undefined;
  let text = "";
  for (const part of record.message.content) {
    if (part.type === "text" && part.text !== undefined) text += part.text;
  }
  const match = /^<timestamp>[^\r\n]*<\/timestamp>\n<user_query>\n([\s\S]*)\n<\/user_query>$/.exec(text);
  return match?.[1];
}

function assistantText(record: TranscriptRecord): string | undefined {
  if (record.role !== "assistant" || record.message === undefined) return undefined;
  let text = "";
  let hasText = false;
  for (const part of record.message.content) {
    if (part.type === "text" && part.text !== undefined) {
      hasText = true;
      text += part.text;
    }
  }
  return hasText ? text : undefined;
}

function recordEventId(sessionId: string, offset: number, line: Buffer): string {
  const hash = createHash("sha256").update(line).digest("hex");
  return `${sessionId}:transcript:${offset}:${hash}`;
}

function eventForRecord(
  record: TranscriptRecord,
  descriptor: AdapterSession,
  offset: number,
  line: Buffer,
  latestAssistantText: string,
): AdapterEvent | undefined {
  const eventId = recordEventId(descriptor.sessionId, offset, line);
  const prompt = userText(record);
  if (prompt !== undefined) {
    return { kind: "user-prompt", eventId, sessionId: descriptor.sessionId, session: descriptor, text: prompt };
  }
  const assistant = assistantText(record);
  if (assistant !== undefined) {
    return {
      kind: "assistant-message",
      eventId,
      sessionId: descriptor.sessionId,
      session: descriptor,
      messageId: eventId,
      text: assistant,
    };
  }
  if (record.type === "turn_ended" && record.status === "success") {
    return {
      kind: "turn-end",
      eventId,
      sessionId: descriptor.sessionId,
      session: descriptor,
      text: latestAssistantText,
    };
  }
  return undefined;
}

async function readUnreadSnapshot(
  path: string,
  offset: number,
): Promise<{ bytes: Buffer; offset: number } | undefined> {
  let handle: FileHandle;
  try {
    handle = await open(path, "r");
  } catch (error) {
    if (isErrno(error, "ENOENT")) return undefined;
    throw error;
  }
  try {
    const size = (await handle.stat()).size;
    const start = offset > size ? 0 : offset;
    const bytes = Buffer.alloc(size - start);
    const { bytesRead } = await handle.read(bytes, 0, bytes.length, start);
    return { bytes: bytes.subarray(0, bytesRead), offset: start };
  } finally {
    await handle.close();
  }
}

async function ingestCompleteLines(
  complete: Buffer,
  offset: number,
  state: CursorTranscriptState,
  descriptor: AdapterSession,
  runtime: RerailEventLoop,
  pending: string,
  hook: string,
): Promise<SkippedLine[]> {
  // A whole line that holds no record costs only itself: it is passed over, the lines after it are read, and it is
  // returned with a fixed reason (`lineRecord`). The line Cursor may still be writing is never here: it has no newline
  // yet, and `complete` ends at the last newline.
  const skipped: SkippedLine[] = [];
  let lineStart = 0;
  while (lineStart < complete.length) {
    const lineOffset = offset + lineStart;
    const lineEnd = complete.indexOf(0x0a, lineStart);
    const line = complete.subarray(lineStart, lineEnd);
    lineStart = lineEnd + 1;
    const record = lineRecord(line, lineOffset, skipped);
    if (record === undefined) {
      // The line passed over may have held the turn's prompt or last reply, so the reply read before it is not known to
      // be the turn's: the turn's end is checked with no reply, as Cursor's own `stop` hook sends it, never another's.
      state.latestAssistantText = "";
      continue;
    }
    const event = eventForRecord(
      record,
      descriptor,
      lineOffset,
      line,
      state.latestAssistantText,
    );
    if (event === undefined) continue;
    if (event.kind === "user-prompt") state.latestAssistantText = "";
    await persistPending(
      pending,
      (await runtime.ingest(event)).filter((delivery) => steers(delivery.requested)),
      hook,
    );
    if (event.kind === "assistant-message") state.latestAssistantText = event.text;
  }
  return skipped;
}

/** A whole line of the transcript that holds no record: the byte it starts at, and why in fixed words. */
interface SkippedLine {
  offset: number;
  reason: string;
}

/**
 * The record a whole line of the transcript, starting at byte `offset`, holds: an empty one for a line of whitespace
 * alone. Undefined for a line that holds no record, which goes onto `skipped` with why in fixed words: the parser's
 * message quotes the characters around the damage, a prompt's or a reply's among them, and the reason goes to the hook
 * failure log, which `rerail status` prints.
 */
function lineRecord(line: Buffer, offset: number, skipped: SkippedLine[]): TranscriptRecord | undefined {
  const text = line.toString("utf8");
  if (text.trim() === "") return {};
  let parsed: unknown;
  try {
    parsed = JSON.parse(text) as unknown;
  } catch {
    skipped.push({ offset, reason: "is no JSON" });
    return undefined;
  }
  const record = parseTranscriptRecord(parsed);
  if (record !== undefined) return record;
  skipped.push({ offset, reason: "is not a transcript record" });
  return undefined;
}

/**
 * The first `length` bytes of the transcript at `path`, or none when they cannot be read: the transcript was removed,
 * cut shorter or locked since the hook read it.
 */
async function transcriptStart(path: string, length: number): Promise<Buffer | undefined> {
  try {
    const handle = await open(path, "r");
    try {
      const bytes = Buffer.alloc(length);
      const { bytesRead } = await handle.read(bytes, 0, length, 0);
      return bytesRead === length ? bytes : undefined;
    } finally {
      await handle.close();
    }
  } catch {
    return undefined;
  }
}

/**
 * Where each line of `skipped` (in the order they start) is, with its reason: its number, from 1, counted in one pass
 * over `bytes`, the transcript up to the last of them; its byte offset when there are no bytes.
 */
function placedLines(bytes: Buffer | undefined, skipped: readonly SkippedLine[]): Array<[string, string]> {
  if (bytes === undefined) return skipped.map(({ offset, reason }) => [`the line at byte ${offset}`, reason]);
  let line = 1;
  let at = bytes.indexOf(0x0a);
  return skipped.map(({ offset, reason }) => {
    for (; at !== -1 && at < offset; at = bytes.indexOf(0x0a, at + 1)) line += 1;
    return [`line ${line}`, reason];
  });
}

/**
 * Names each line of `skipped` in the hook failure log, which `rerail status` prints, by its number and fixed reason,
 * never its text, once the sidecar has moved past it, so each is named once. The transcript at `path` is read again,
 * up to the last of them, for the numbers: the sidecar keeps a byte offset only, and a line is skipped rarely. A read
 * that fails names each line by its byte offset and costs the hook nothing else.
 */
async function nameSkippedLines(input: HookInput, path: string, skipped: readonly SkippedLine[]): Promise<void> {
  if (skipped.length === 0) return;
  const bytes = await transcriptStart(path, skipped.reduce((end, { offset }) => Math.max(end, offset), 0));
  const event = typeof input.hook_event_name === "string" ? input.hook_event_name : "unknown";
  const { recordHookFailure } = await import("../../engine/storage/hook-records/hook-failures.js");
  for (const [where, reason] of placedLines(bytes, skipped)) {
    recordHookFailure({ host: "cursor", event, reason: `${where} of the Cursor transcript ${path} ${reason}: Rerail recorded the lines after it, not this one` });
  }
}

/** The transcript the hook names, or none. */
function namedTranscript(input: HookInput): string | undefined {
  return typeof input.transcript_path === "string" && input.transcript_path.trim() !== "" ? input.transcript_path : undefined;
}

/**
 * Whether the session sends its own text: at its `beforeSubmitPrompt`, which records so in the sidecar for the
 * session's later hooks, or since one did.
 */
async function sendsOwnText(input: HookInput, statePath: string, state: CursorTranscriptState): Promise<boolean> {
  if (input.hook_event_name !== "beforeSubmitPrompt") return state.nativeTextMode;
  if (!state.nativeTextMode) await writeState(statePath, { ...state, nativeTextMode: true });
  return true;
}

/**
 * Records that the session sends its own text, as its `beforeSubmitPrompt` would: a Cursor cloud session's start, whose
 * opening prompt fired no such hook. `hook` is the hook that records it, which the failure log names should the
 * sidecar not parse (`readState`). The caller holds the session's lock.
 */
export async function recordSendsOwnText(storageRoot: string, sessionId: string, hook: string): Promise<void> {
  const statePath = transcriptStatePath(storageRoot, sessionId);
  const state = await readState(statePath, hook);
  if (!state.nativeTextMode) await writeState(statePath, { ...state, nativeTextMode: true });
}

/** Whether the file at `path` is there: a transcript Cursor has not written yet carries nothing. */
async function transcriptThere(path: string): Promise<boolean> {
  try {
    await stat(path);
    return true;
  } catch (error) {
    if (isErrno(error, "ENOENT")) return false;
    throw error;
  }
}

/**
 * Whether the session's text comes from its transcript at this hook, what `ingestCursorTranscript` would answer with
 * no line read and the sidecar's mark left where it is (one that does not parse put back to the start, as there, unless
 * `read` says to leave it, for a caller without the session's lock): the session sends no text of its own (a
 * `beforeSubmitPrompt` here records that it does, as there), and the hook names a transcript that is there.
 */
export async function transcriptCarriesText(input: HookInput, descriptor: AdapterSession, storageRoot: string, read?: HeldRead): Promise<boolean> {
  const statePath = transcriptStatePath(storageRoot, descriptor.sessionId);
  if (await sendsOwnText(input, statePath, await readState(statePath, hookName(input), read))) return false;
  const path = namedTranscript(input);
  return path !== undefined && await transcriptThere(path);
}

/** Points `state` at the transcript at `path`, read from its start when the session named another before. */
function followTranscript(state: CursorTranscriptState, path: string): void {
  if (state.path === path) return;
  state.path = path;
  state.offset = 0;
  state.latestAssistantText = "";
}

/**
 * Recovers Cursor's append-only JSONL transcript when the CLI does not supply text hooks.
 * The caller keeps Cursor's per-session hook lock through the whole ingest, its checks included (`SessionLock.kept`),
 * so the cursor sidecar is single-writer.
 */
export async function ingestCursorTranscript(
  input: HookInput,
  descriptor: AdapterSession,
  runtime: RerailEventLoop,
  storageRoot: string,
): Promise<boolean> {
  const statePath = transcriptStatePath(storageRoot, descriptor.sessionId);
  const state = await readState(statePath, hookName(input));

  if (await sendsOwnText(input, statePath, state)) return false;

  const path = namedTranscript(input);
  if (path === undefined) return false;
  followTranscript(state, path);

  const snapshot = await readUnreadSnapshot(path, state.offset);
  const previousOffset = state.offset;
  if (snapshot === undefined) {
    await writeState(statePath, state);
    return false;
  }

  state.offset = snapshot.offset;
  if (state.offset < previousOffset) state.latestAssistantText = "";
  const lastNewline = snapshot.bytes.lastIndexOf(0x0a);
  if (lastNewline === -1) {
    await writeState(statePath, state);
    return true;
  }

  const complete = snapshot.bytes.subarray(0, lastNewline + 1);
  const skipped = await ingestCompleteLines(
    complete,
    state.offset,
    state,
    descriptor,
    runtime,
    pendingPath(storageRoot, "cursor", descriptor.sessionId),
    hookName(input),
  );

  state.offset += complete.length;
  await writeState(statePath, state);
  await nameSkippedLines(input, path, skipped);
  return true;
}
