import { mkdir, open, readFile, stat, type FileHandle } from "node:fs/promises";
import { dirname } from "node:path";
import { z } from "zod";
import type { AdapterEvent, AdapterSession, RerailEventLoop } from "../../engine/adapter-contract.js";
import { createHash } from "node:crypto";
import { pendingPath, type HookInput, persistPending } from "../../harness/hook-adapter.js";
import { recordHookFailure } from "../../harness/hook-failures.js";
import { steers } from "../../engine/catalog/rule-mode.js";
import { replaceFile } from "../../engine/file-replace.js";

const CursorTranscriptStateSchema = z
  .object({
    path: z.string().nullable(),
    offset: z.number().int().nonnegative(),
    latestAssistantText: z.string(),
    nativeTextMode: z.boolean(),
  })
  .strict();
type CursorTranscriptState = z.infer<typeof CursorTranscriptStateSchema>;

const TranscriptPartSchema = z
  .object({
    type: z.string(),
    text: z.string().optional(),
  })
  .passthrough();
const TranscriptRecordSchema = z
  .object({
    role: z.string().optional(),
    type: z.string().optional(),
    status: z.string().optional(),
    message: z
      .object({
        content: z.array(TranscriptPartSchema),
      })
      .passthrough()
      .optional(),
  })
  .passthrough();
type TranscriptRecord = z.infer<typeof TranscriptRecordSchema>;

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
 * The session's sidecar at `path`, or the transcript's start where there is none. A sidecar that does not parse, as a
 * hand edit or a system crash right after its write can leave it, holds no offset the reader can trust, so the reader
 * starts again from the transcript's first line, as for a session with no sidecar: each line keeps its event id
 * (`recordEventId`), so the daemon drops the lines it recorded before and checks the ones it never had. A session that
 * sends its own text (`sendsOwnText`) reads no transcript, and stays so where the text still reads
 * `"nativeTextMode":true`, the one thing read from it; where it does not, the session reads its transcript until its
 * next prompt, and the prompts and replies its hooks sent are recorded once more under the transcript's ids. The
 * sidecar is named once in the hook failure log, which `rerail status` prints, for the hook `event`, by a fixed reason
 * and never its text (the parser's message quotes the characters around the damage, the agent's last reply among them),
 * and replaced by the start, so no later hook meets it. The caller holds the session's lock.
 */
async function readState(path: string, event: string): Promise<CursorTranscriptState> {
  let text: string;
  try {
    text = await readFile(path, "utf8");
  } catch (error) {
    if (isErrno(error, "ENOENT")) return { ...INITIAL_STATE };
    throw error;
  }
  const state = parsedState(text);
  if (typeof state !== "string") return state;
  recordHookFailure({ host: "cursor", event, reason: `${path}, where Rerail keeps how far it read this Cursor session's transcript, ${state}: Rerail starts it again from the transcript's first line` });
  const start = { ...INITIAL_STATE, nativeTextMode: /"nativeTextMode"\s*:\s*true/.test(text) };
  await writeState(path, start);
  return start;
}

/** The sidecar `text` holds, or why it holds none, in fixed words. */
function parsedState(text: string): CursorTranscriptState | string {
  let parsed: unknown;
  try {
    parsed = JSON.parse(text) as unknown;
  } catch {
    return "is no JSON";
  }
  const state = CursorTranscriptStateSchema.safeParse(parsed);
  return state.success ? state.data : "is not what Rerail writes there";
}

/** The hook's name for the failure log. */
function hookName(input: HookInput): string {
  return typeof input.hook_event_name === "string" ? input.hook_event_name : "unknown";
}

async function writeState(path: string, state: CursorTranscriptState): Promise<void> {
  await mkdir(dirname(path), { recursive: true });
  await replaceFile(path, JSON.stringify(state), { mode: 0o600 });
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
): Promise<void> {
  let lineStart = 0;
  while (lineStart < complete.length) {
    const lineOffset = offset + lineStart;
    const lineEnd = complete.indexOf(0x0a, lineStart);
    const line = complete.subarray(lineStart, lineEnd);
    lineStart = lineEnd + 1;
    if (line.length === 0 || (line.length === 1 && line[0] === 0x0d)) continue;
    let parsed: unknown;
    try {
      parsed = JSON.parse(line.toString("utf8")) as unknown;
    } catch (error) {
      throw new Error(
        `Cursor transcript contains invalid JSON at byte ${lineOffset}: ${error instanceof Error ? error.message : String(error)}`,
      );
    }
    const event = eventForRecord(
      TranscriptRecordSchema.parse(parsed),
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
    );
    if (event.kind === "assistant-message") state.latestAssistantText = event.text;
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
 * no line read and the sidecar's mark left where it is (one that does not parse put back to the start, as there): the
 * session sends no text of its own (a `beforeSubmitPrompt` here records that it does, as there), and the hook names a
 * transcript that is there.
 */
export async function transcriptCarriesText(input: HookInput, descriptor: AdapterSession, storageRoot: string): Promise<boolean> {
  const statePath = transcriptStatePath(storageRoot, descriptor.sessionId);
  if (await sendsOwnText(input, statePath, await readState(statePath, hookName(input)))) return false;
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
  await ingestCompleteLines(
    complete,
    state.offset,
    state,
    descriptor,
    runtime,
    pendingPath(storageRoot, "cursor", descriptor.sessionId),
  );

  state.offset += complete.length;
  await writeState(statePath, state);
  return true;
}
