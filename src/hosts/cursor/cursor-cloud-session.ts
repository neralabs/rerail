import {
  answeredFacts, type AdapterDelivery, type AdapterEvent, type AdapterSession, type EventAnswerFacts, type RerailEventLoop,
} from "../../engine/adapter-contract.js";
import { steers } from "../../engine/catalog/rule-mode.js";
import { readHeldFile, type HeldFile, type HeldRead } from "../../harness/pending/held-file.js";
import { pendingPath, persistPending } from "../../harness/hook-adapter.js";
import { hookSessionStartNote, linkedByAnswer } from "../../presentation/hook-presentation.js";
import { recordSendsOwnText } from "./cursor-transcript.js";

/**
 * The text Rerail records for a Cursor cloud agent's prompt it never received: the prompt that starts a new agent, or
 * one that boots a new VM for it, reaches the agent before Rerail's hooks run there, so no `beforeSubmitPrompt` sends it.
 */
export const CLOUD_PROMPT_NOT_CAPTURED =
  "Rerail could not record this prompt: Cursor sent it before the cloud agent's VM was running, so no hook received it.";

/** The stand-in for the prompt a Cursor cloud session's start had no hook for (`CLOUD_PROMPT_NOT_CAPTURED`). */
function notCapturedPrompt(descriptor: AdapterSession): AdapterEvent {
  return {
    kind: "user-prompt",
    eventId: `${descriptor.sessionId}:prompt:not-captured`,
    sessionId: descriptor.sessionId,
    session: descriptor,
    text: CLOUD_PROMPT_NOT_CAPTURED,
    captured: false,
  };
}

/**
 * What a Cursor cloud session's hooks record of its start, beside its held steers' file (`<pending>.cloud-start`, read
 * and written under the session's lock): that the file is there says its start was sent, and `owedNote` is the
 * session-start note the model has not been given yet. That is the note's text as the daemon's answer to the start
 * gave it, or null where the start was left for a daemon that was not reading and so had no answer: the hook that
 * carries the note then builds it from its own answer. Once given, the file holds no note.
 */
interface CloudStart {
  readonly owedNote?: string | null | undefined;
}

function parseCloudStart(value: unknown): CloudStart | undefined {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return undefined;
  const record = value as Record<string, unknown>;
  const keys = Object.keys(record);
  if (keys.length === 0) return {};
  if (keys.length !== 1 || !("owedNote" in record)) return undefined;
  const { owedNote } = record;
  if (owedNote !== undefined && owedNote !== null && typeof owedNote !== "string") return undefined;
  return { owedNote };
}

const CLOUD_START_SUFFIX = ".cloud-start";

/**
 * A start file that does not read as one still says the start was sent, so it reads as owing nothing and is written
 * so: sending the start again would do no harm, but the note would reach the model twice.
 */
const RECORDED_START: HeldFile<CloudStart> = {
  holds: "the record that this Cursor cloud agent's session start was sent",
  lost: "the start counts as sent, and any note still owed to the agent is not given",
  decode: parseCloudStart,
  replacement: () => ({}),
};

/** The session's recorded start, or undefined when none was sent (`readHeldFile`, `read` saying how), for the hook `hook`. */
async function readCloudStart(pending: string, hook: string, read?: HeldRead): Promise<CloudStart | undefined> {
  return await readHeldFile(`${pending}${CLOUD_START_SUFFIX}`, RECORDED_START, hook, read);
}

async function writeCloudStart(pending: string, start: CloudStart): Promise<void> {
  const { CURSOR_CLOUD_START, writeRecord } = await import("../../runtime/session-records.js");
  await writeRecord(CURSOR_CLOUD_START, `${pending}${CLOUD_START_SUFFIX}`, start);
}

/**
 * On a Cursor cloud agent's VM (`isCursorCloud`), where Cursor fires no `sessionStart`, records the start of the
 * agent's own session at its first hook, `hook`. Rerail does not start or open a Cursor session: Cursor's agent started
 * it, and this sends the daemon the same start event Cursor's `sessionStart` hook sends locally (`cursorHookEvent`),
 * once, before that first hook's own event. The note the start's answer carries is kept in the session's sidecar until
 * the first `postToolUse` the daemon answers, the first hook whose answer Cursor lets carry it to the model
 * (`owedCloudNote`). Steers the start's answer brings are held for the next hook that can carry them.
 *
 * The prompt that started the session fired no `beforeSubmitPrompt`, unless that hook is this one: Cursor sent it before
 * the VM ran Rerail's hooks. The start is then followed by a stand-in for it (`CLOUD_PROMPT_NOT_CAPTURED`, recorded
 * `captured: false`), so the session's first turn shows a prompt Rerail could not record rather than none; steers its
 * answer brings are held as the start's are. The session is put where a `beforeSubmitPrompt` would have put it: it
 * sends its own text (`recordSendsOwnText`).
 *
 * A later hook finds the sidecar and sends no start, so the daemon is never sent one for a session it already holds
 * open from an earlier hook; a session the idle sweep closed is opened again by its next event, as everywhere. The
 * caller keeps the session's lock through this (`SessionLock.kept`), so a parallel first hook waits for the record
 * rather than sending a second start. While the daemon is not reading (`RerailEventLoop.untaken`) the start and the
 * stand-in are left for it as the hook's own event is, the hook holds no lock, and the start is recorded once that
 * event is left (`recordLeftCloudStart`): returns true then. Such a hook leaves a damaged start file as it is
 * (`HeldRead.repair`), for the next hook that holds the lock.
 */
export async function cloudSessionStart(hook: string, descriptor: AdapterSession, eventLoop: RerailEventLoop, storageRoot: string): Promise<boolean> {
  const pending = pendingPath(storageRoot, "cursor", descriptor.sessionId);
  if (await readCloudStart(pending, hook, { repair: eventLoop.untaken !== true }) !== undefined) return false;
  // One id for every hook's start of the session, so a start two parallel hooks both left is recorded once.
  const start: AdapterEvent = { kind: "session-start", eventId: `${descriptor.sessionId}:session-start`, session: descriptor };
  const started = await heldSteers(eventLoop, start);
  const prompted = hook === "beforeSubmitPrompt" ? [] : (await heldSteers(eventLoop, notCapturedPrompt(descriptor))).held;
  if (eventLoop.untaken === true) return true;
  await persistPending(pending, [...started.held, ...prompted], hook);
  await recordSendsOwnText(storageRoot, descriptor.sessionId, hook);
  await writeCloudStart(pending, { owedNote: await hookSessionStartNote(descriptor, started.answered) });
  return false;
}

/**
 * `event` ingested, with the facts its own answer carried and the steers it brings to hold for a later hook, each keeping
 * that answer's links, so that hook's answer need carry none.
 */
async function heldSteers(eventLoop: RerailEventLoop, event: AdapterEvent): Promise<{ held: AdapterDelivery[]; answered: EventAnswerFacts }> {
  const deliveries = await eventLoop.ingest(event);
  const answered = answeredFacts(eventLoop);
  return { held: linkedByAnswer(deliveries.filter(delivery => steers(delivery.requested)), answered), answered };
}

/**
 * Records a start `cloudSessionStart` left for a daemon that was not reading, owing a note its answer never gave, unless
 * another hook of the session recorded one meanwhile, and that the session sends its own text (`recordSendsOwnText`,
 * for `hook`). The caller holds the session's lock.
 */
export async function recordLeftCloudStart(storageRoot: string, sessionId: string, hook: string): Promise<void> {
  const pending = pendingPath(storageRoot, "cursor", sessionId);
  if (await readCloudStart(pending, hook) !== undefined) return;
  await recordSendsOwnText(storageRoot, sessionId, hook);
  await writeCloudStart(pending, { owedNote: null });
}

/**
 * The session-start note the Cursor cloud session still owes the model, taken for this `postToolUse`'s answer and
 * marked given, so no later hook repeats it; undefined once given, or where no start was recorded. A start left
 * untaken has no text: the note is built from this hook's answer (`answered`), which reads what the daemon did not say.
 */
export async function owedCloudNote(pending: string, descriptor: AdapterSession, answered: EventAnswerFacts): Promise<string | undefined> {
  const start = await readCloudStart(pending, "postToolUse");
  if (start?.owedNote === undefined) return undefined;
  const note = start.owedNote ?? await hookSessionStartNote(descriptor, answered);
  await writeCloudStart(pending, {});
  return note;
}

/**
 * Records that a Cursor cloud session's own `sessionStart`, which the daemon answered, gave the model its note, so its
 * later hooks send no start and owe none: Cursor fires none in its cloud agents, but a VM that does fire one is served
 * as a local session is.
 */
export async function recordCloudNoteGiven(pending: string): Promise<void> {
  await writeCloudStart(pending, {});
}
