import { realpath } from "node:fs/promises";
import { isAbsolute, join, resolve } from "node:path";
import { z } from "zod";
import {
  ADAPTER_CAPABILITIES, type AdapterSession, type RerailHost,
} from "../engine/adapter-contract.js";
import {
  presentationDaemonSchema,
  presentationReadSchema,
  rulesDashboardUrl,
  sessionHudSchema,
  type PresentationRead,
  type PresentedSession,
  type RulesDashboardScope,
} from "../api/presentation-contracts.js";
import { withinCheckout } from "../engine/catalog/checkout-control.js";
import {
  DAEMON_STATE_FILE, daemonAccessHeaders, daemonFetch, readDaemonState, recordedDaemonAlive, recordedDaemonStatus,
  type DaemonState, type RecordedDaemon,
} from "../runtime/daemon-control.js";
import type { RepositoryStartState } from "../engine/catalog/repository-model.js";
import type { PresentationPresence } from "../engine/storage/presentation-presence.js";
import { cappedLine, sessionPageUrl } from "../engine/code-rule/rerail-steer.js";
import { conflictUrl } from "../engine/merge-assist/conflict-note.js";
import { colourDepth, RERAIL_MARK_TEXT, rerailMark, stateMark, type TerminalEnv } from "./rerail-mark.js";
import { defaultRerailHome } from "../engine/storage/rerail-home.js";
import {
  dashboardOrigin,
  FOOTER_DAEMON_HOSTS,
  linkDeliveries,
  linkedByAnswer,
  presentedSessionNoteRules,
  presentedSessionStartNote,
  readRepositoryState,
  steerDashboard,
} from "./hook-presentation.js";

export {
  dashboardOrigin,
  FOOTER_DAEMON_HOSTS,
  linkDeliveries,
  linkedByAnswer,
  presentedSessionNoteRules,
  presentedSessionStartNote,
  readRepositoryState,
  steerDashboard,
};

export type { PresentationPresence } from "../engine/storage/presentation-presence.js";

/**
 * The footer's state (design A1f): on here, not on here (stopped in this checkout, or never started; the ambient
 * footer draws nothing then, only reads on demand say so), not set up (started, but the repository has no rules
 * configured yet), not running (no live daemon), not answering (the live daemon took the read but gave no answer in
 * time), starting (on, but this session's start is not recorded yet), or on but missing what it needs to count (a
 * session that does not match).
 */
export type PresentationStatus = "on" | "not-on-here" | "not-set-up" | "not-running" | "not-answering" | "starting" | "unavailable";

export interface PresentationCounts {
  /** Rules on for this session; null when coverage is unknown. */
  rules: number | null;
  /** Steers delivered in this session; null when the history cannot establish a total. */
  steered: number | null;
}

export interface SessionPresentation {
  status: PresentationStatus;
  /** The footer as plain text, e.g. `R E R A I L ● 26 rules · steered 3×`. */
  text: string;
  /** This session's dashboard page; null without a verified session. */
  url: string | null;
  /** The brand, then the footer's items in order, each with its own link. */
  parts: { text: string; url: string | null }[];
  presence: PresentationPresence;
  /** Whether Rerail runs in the session's repository, as the daemon reports it; null when no daemon answered. */
  repositoryState: RepositoryStartState | null;
  /** Counts behind an `on` footer; null in every other state. */
  counts: PresentationCounts | null;
  /**
   * False where the daemon reads the session's checkout as one a coding agent's session recorded by its remote alone,
   * shown as not set up; absent anywhere else.
   */
  accepted?: false;
}

export interface PresentationRequest {
  sessionId: string;
  host: RerailHost;
  cwd: string;
  onDemand?: boolean;
  /**
   * The checkout's start state as the caller reads it locally, consulted only when no daemon answers
   * (this module never opens SQLite); undefined when the caller cannot say without writing. Without it,
   * or when it cannot say, a missing daemon reads as "not running".
   */
  startState?: () => RepositoryStartState | undefined | Promise<RepositoryStartState | undefined>;
}

export interface RulesDashboardRequest {
  cwd: string;
}

export type RulesDashboard = { url: string; reason: null } | { url: null; reason: string };

const READ_TIMEOUT_MS = 2_000;
const MAX_RESPONSE_BYTES = 1_048_576;
const terminalText = (value: string): string => value.replace(/[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/gu, "");

const STATUS_MARKS: Record<PresentationStatus, string> = {
  on: "●", starting: "●", unavailable: "●", "not-answering": "●", "not-on-here": "○", "not-set-up": "○", "not-running": "✕",
};
/** Between the footer's items (plan §3): single spaces, so a stacked footer stays short. */
const ITEM_SEPARATOR = " · ";

interface PresentationInput {
  status: PresentationStatus;
  brandUrl?: string | null;
  items: SessionPresentation["parts"];
  presence: PresentationPresence;
  repositoryState?: RepositoryStartState | null;
  counts?: PresentationCounts | null;
}

function presentation({ status, brandUrl = null, items, presence, repositoryState = null, counts = null }: PresentationInput): SessionPresentation {
  const parts = [{ text: RERAIL_MARK_TEXT, url: brandUrl }, ...items];
  const text = `${RERAIL_MARK_TEXT} ${STATUS_MARKS[status]} ${items.map(item => item.text).join(ITEM_SEPARATOR)}`;
  return { status, text, url: brandUrl, parts, presence, repositoryState, counts };
}

/** A silent footer: nothing to draw, while the state stays known to explicit reads. */
function silent(presence: PresentationPresence, repositoryState: RepositoryStartState | null): SessionPresentation {
  return { status: "on", text: "", url: null, parts: [], presence, repositoryState, counts: null };
}

/**
 * The ramp-coloured `R E R A I L` and the state-coloured mark are the only colour; each label owns its own immutable
 * OSC 8 target. BEL-terminated to match the host TUI, which frames every line with `ESC ] 8 ; ; BEL`. `env` decides the
 * colour depth (`COLORTERM`, `NO_COLOR`). A linked label is underlined at every depth, `NO_COLOR` too: it is not colour,
 * and many terminals (iTerm2's CPU renderer among them) draw an OSC 8 link like plain text until it is hovered.
 */
export function formatTerminalStatus({ status, parts }: SessionPresentation, env: TerminalEnv = process.env): string {
  const link = (part: SessionPresentation["parts"][number], label: string): string => {
    const target = part.url === null ? null : terminalText(part.url);
    return target ? `\u001b]8;;${target}\u0007\u001b[4m${label}\u001b[24m\u001b]8;;\u0007` : label;
  };
  const [brand, ...items] = parts;
  if (brand === undefined) return "";
  const depth = colourDepth(env);
  const mark = stateMark(STATUS_MARKS[status], depth);
  return `${link(brand, rerailMark(depth))} ${mark} ${items.map(item => link(item, terminalText(item.text))).join(ITEM_SEPARATOR)}`;
}

/**
 * A footer drawn without asking any daemon, for hosts whose own read failed: `session unavailable` (●, the session is
 * unknown), or `unavailable` or a Node too old to run Rerail (✕, nothing could be read).
 */
export function fallbackPresentation(reason: "session unavailable" | "unavailable" | `needs Node ${string}`): SessionPresentation {
  return reason === "session unavailable"
    ? unavailable("unavailable", reason, "compact")
    : unavailable("not-running", reason, "compact");
}

function unavailable(
  status: Exclude<PresentationStatus, "on">,
  reason: string,
  presence: PresentationPresence,
  repositoryState: RepositoryStartState | null = null,
): SessionPresentation {
  return presentation({ status, items: [{ text: reason, url: null }], presence, repositoryState });
}

/**
 * The daemon took the read but gave no answer within `READ_TIMEOUT_MS`, or its engine said nothing in time to the proof
 * that comes before any read on Windows (`readableDaemon`): it is busy, not gone, so telling the person to start it is
 * wrong.
 */
class NotAnswering extends Error {}

/**
 * How a reader asks what may be made of the recorded daemon: as a command or the status line does, within the proof's
 * limit (`recordedDaemonStatus`), or as a hook does before its event (`recordedDaemonStatusForEvent`).
 */
type DaemonStatusRead = (state: DaemonState) => Promise<RecordedDaemon>;

/**
 * Whether the daemon `state` records may be read now (`status`): false when it is gone. One whose engine stayed silent
 * to the proof runs but is busy: it is sent nothing, and this throws `NotAnswering`.
 */
async function readableDaemon(state: DaemonState, status: DaemonStatusRead = recordedDaemonStatus): Promise<boolean> {
  const recorded = await status(state);
  if (recorded === "silent") throw new NotAnswering("The Rerail daemon's engine did not answer in time");
  return recorded === "alive";
}

/**
 * Validate responses with the same contracts used by the daemon, without opening a database. Throws `NotAnswering`
 * once the read's time runs out, whatever the transport threw then.
 */
async function get<Schema extends z.ZodType>(daemon: Pick<VerifiedDaemon, "origin" | "state">, path: string, schema: Schema): Promise<z.infer<Schema>> {
  const signal = AbortSignal.timeout(READ_TIMEOUT_MS);
  try {
    return await readAnswer(daemon, new URL(path, daemon.origin), schema, signal);
  } catch (error) {
    throw signal.aborted ? new NotAnswering("The Rerail daemon did not answer in time", { cause: error }) : error;
  }
}

async function readAnswer<Schema extends z.ZodType>(
  daemon: Pick<VerifiedDaemon, "state">, url: URL, schema: Schema, signal: AbortSignal,
): Promise<z.infer<Schema>> {
  const response = await daemonFetch(daemon.state)(url, { headers: daemonAccessHeaders(daemon.state), signal, redirect: "error" });
  if (!response.ok || response.body === null) throw new Error("Rerail read unavailable");
  const reader = response.body.getReader();
  const chunks: Uint8Array[] = [];
  let size = 0;
  try {
    for (;;) {
      const chunk = await reader.read();
      if (chunk.done) break;
      size += chunk.value.byteLength;
      if (size > MAX_RESPONSE_BYTES) throw new Error("Rerail response exceeds read budget");
      chunks.push(chunk.value);
    }
  } finally {
    await reader.cancel();
    reader.releaseLock();
  }
  return schema.parse(JSON.parse(Buffer.concat(chunks, size).toString("utf8")));
}

/** The longest conflict line the footer shows: as long as the conflict hook's status may be. */
const FOOTER_CONFLICT_CHARS = 90;

/**
 * Merge Assist's footer segment, linked to the conflict's card: `◐ <line>` for the newest open one, cut to
 * {@link FOOTER_CONFLICT_CHARS}, with `(+N)` for the others open.
 */
function conflictSegment(dashboard: URL, { conflicts, summary }: NonNullable<z.infer<typeof sessionHudSchema>["mergeAssist"]>): SessionPresentation["parts"][number] {
  return { text: `◐ ${cappedLine(summary.text, FOOTER_CONFLICT_CHARS)}${conflicts > 1 ? ` (+${conflicts - 1})` : ""}`, url: conflictUrl(dashboard.href, summary.id) };
}

/** `steered N×` once Rerail has steered in this session, `steering unavailable` when the count is unknown, else nothing. */
function steerItems(steeringCount: number | null, dashboardUrl: string): SessionPresentation["parts"] {
  if (steeringCount === null) return [{ text: "steering unavailable", url: dashboardUrl }];
  return steeringCount > 0 ? [{ text: `steered ${steeringCount}×`, url: dashboardUrl }] : [];
}

/**
 * `R E R A I L ● 26 rules · worktree · steered 3×`, with each rule overlay in force in the checkout after the count
 * (linked to its pack page), `steered N×` only once Rerail has steered in this session (A1f), and Merge Assist's segment while the checkout has an
 * open conflict that is not quiet (`conflictSegment`). The mark links to this session; the rule and steer counts link to
 * the repository's dashboard, which opens on its Overview (#1518).
 */
function onPresentation(
  origin: URL,
  { session, hud }: PresentedSession,
  scope: RulesDashboardScope | null,
  presence: PresentationPresence,
  health: string[],
): SessionPresentation {
  const dashboardUrl = rulesDashboardUrl(origin, scope);
  // The session page opens on the repository picker unless the link names the repository, as the dashboard link does.
  const sessionUrl = sessionPageUrl(dashboardUrl, session.host, session.sessionId);
  const ruleNoun = hud.activeRuleCount === 1 ? "rule" : "rules";
  const items: SessionPresentation["parts"] = [
    { text: hud.activeRuleCount === null ? "rules unavailable" : `${hud.activeRuleCount} ${ruleNoun}`, url: dashboardUrl },
  ];
  for (const label of hud.overlays ?? []) {
    const packPage = new URL(dashboardUrl);
    packPage.hash = `pack/${encodeURIComponent(label)}`;
    items.push({ text: label, url: packPage.href });
  }
  items.push(...steerItems(hud.steeringCount, dashboardUrl));
  if (hud.mergeAssist !== undefined) {
    const dashboard = new URL(dashboardUrl);
    dashboard.hash = "";
    items.push(conflictSegment(dashboard, hud.mergeAssist));
  }
  items.push(...health.map(text => ({ text, url: null })));
  return presentation({
    status: "on", brandUrl: sessionUrl, items, presence, repositoryState: "started",
    counts: { rules: hud.activeRuleCount, steered: hud.steeringCount },
  });
}

/**
 * The part of `repository_context_get` the dashboard link needs. Not the operation's own strict schema: a daemon of
 * another version may answer with more or fewer repository fields, and the link needs none of them.
 */
const dashboardScopeSchema = z.object({
  repository: z.object({ repositoryKey: z.string() }),
  checkout: z.object({ checkoutPath: z.string() }).nullable(),
});

/** The repository and checkout the daemon records for the verified checkout; null when it cannot say. */
async function dashboardScope(daemon: VerifiedDaemon): Promise<RulesDashboardScope | null> {
  return get(daemon, `/api/repository?${new URLSearchParams({ checkout: daemon.workspace })}`, dashboardScopeSchema)
    .then(context => ({ repositoryKey: context.repository.repositoryKey, checkoutPath: context.checkout?.checkoutPath ?? null }))
    .catch(() => null);
}

/**
 * What is wrong with the Engine or the session's latest audit, and the session's hook events Rerail never got
 * (`hookFailures`); nothing when all are fine. The audit is the session's wherever it ran: an edit in another worktree of
 * the repository is audited under that worktree's root (#642). A failed audit says how many failures it had, those its
 * list leaves out included, or, with one, its file and reason. Coverage gaps of a completed audit are said apart from
 * a failed one: files every rule failed on (blind files), `.rerail` rules a budget kept from the whole checkout
 * (decision 0781), and rules that ran out of work, which the person can simplify, or keep off generated or vendored
 * files.
 */
function healthItems({ audit }: PresentedSession, nativeOk: boolean, hookFailures: number | undefined): string[] {
  return [...nativeOk ? [] : ["engine unavailable"], ...audit === null ? [] : auditItems(audit), ...hookFailureItems(hookFailures)];
}

/** The footer's last item where the session's coding agent could not hand Rerail some hook events: how many. */
function hookFailureItems(hookFailures: number | undefined): string[] {
  return hookFailures === undefined || hookFailures === 0 ? [] : [`${hookFailures} hook ${hookFailures === 1 ? "event" : "events"} not recorded`];
}

/** The most of a failure's reason the footer shows: the start of its first line. */
const FAILURE_REASON_CHARS = 120;

/** What is wrong with an audit (`healthItems`). */
function auditItems(run: NonNullable<PresentedSession["audit"]>): string[] {
  const items: string[] = [];
  const counted = (count: number, one: string, many: string) => `${count} ${count === 1 ? one : many}`;
  const only = run.onlyFailure ?? null;
  // A completed audit may still list files it read only in part; only a failed one is trouble.
  if (run.status === "failed" && only !== null) {
    const line = only.message.split("\n", 1)[0]!.trim();
    const reason = line.length > FAILURE_REASON_CHARS ? `${line.slice(0, FAILURE_REASON_CHARS - 1)}…` : line;
    items.push(`audit failed: ${only.path === null ? "" : `${only.path}: `}${reason}`);
  } else if (run.status === "failed") {
    items.push(run.failureCount > 0 ? `audit failed (${counted(run.failureCount, "failure", "failures")})` : "audit failed");
  } else {
    const outOfBudget = run.outOfBudgetRuleCount ?? 0;
    if (run.blindFileCount > 0) items.push(`${counted(run.blindFileCount, "file", "files")} not checked`);
    if (outOfBudget > 0) items.push(`${counted(outOfBudget, "rule", "rules")} over budget in this checkout`);
    if (run.outOfWorkRuleCount > outOfBudget) items.push(`${counted(run.outOfWorkRuleCount - outOfBudget, "rule", "rules")} ran out of work`);
    if (run.fileWorkStoppedRuleCount > 0) {
      items.push(`${counted(run.fileWorkStoppedRuleCount, "rule", "rules")} stopped by file work`);
    }
  }
  return items;
}

interface VerifiedDaemon {
  workspace: string;
  state: DaemonState;
  origin: URL;
}

/** `/healthz` answers with the daemon's own identity, so a stale locator cannot borrow another listener. */
const healthSchema = presentationDaemonSchema.extend({ status: z.literal("ok") });

/** The footer in a repository where Rerail is not started, or was stopped. */
const NOT_ON_HERE = "not on here";

/** The footer in a started checkout whose repository has no rule configuration yet, so no rules run. */
const NOT_SET_UP = "not set up";
const SET_UP_HINT = "rerail start";

/**
 * `R E R A I L ○ not set up · rerail start`: the rules link opens this repository's rules page to set it up. `accepted`
 * false where the checkout is one a coding agent's session recorded by its remote alone, which the daemon reads as not
 * set up: its session-start note says so ({@link presentedSessionNoteRules}).
 */
function notSetUpPresentation(origin: URL, scope: RulesDashboardScope | null, presence: PresentationPresence, accepted: false | undefined): SessionPresentation {
  const shown = presentation({
    status: "not-set-up", items: [{ text: NOT_SET_UP, url: rulesDashboardUrl(origin, scope) }, { text: SET_UP_HINT, url: null }],
    presence, repositoryState: "not-set-up",
  });
  return accepted === false ? { ...shown, accepted } : shown;
}

/** The footer in a session that has started where the daemon has not recorded the session's start yet. */
const STARTING = "starting";

/**
 * Where Rerail is stopped, or was never started: on demand, `not on here` and how to start it; the ambient footer
 * draws nothing, since a line in a repository Rerail does not run in only takes space (#298).
 */
function notOnHere(presence: PresentationPresence, onDemand: boolean): SessionPresentation {
  return onDemand ? unavailable("not-on-here", NOT_ON_HERE, presence, "stopped")
    : { status: "not-on-here", text: "", url: null, parts: [], presence, repositoryState: "stopped", counts: null };
}

/**
 * A state file records intent, not liveness: the recorded daemon must still be alive (`recordedDaemonAlive`) and the
 * listener must answer `/healthz` as that same pid before any caller is handed a URL.
 */
async function liveHealth(daemon: VerifiedDaemon): Promise<z.infer<typeof healthSchema> | undefined> {
  if (!(await recordedDaemonAlive(daemon.state))) return undefined;
  try {
    const health = await get(daemon, "/healthz", healthSchema);
    return health.pid === daemon.state.pid ? health : undefined;
  } catch {
    return undefined;
  }
}

/** Whether `origin`, the URL `state` records, is one a footer reads: loopback, http or pinned https, and bare. */
function isFooterDaemonOrigin(origin: URL, state: DaemonState): boolean {
  return isFooterDaemonTransport(origin, state) && FOOTER_DAEMON_HOSTS.includes(origin.hostname) && isBareOrigin(origin);
}

/** http, or https with the certificate's fingerprint recorded for Rerail's clients to pin. */
function isFooterDaemonTransport({ protocol }: URL, state: DaemonState): boolean {
  return protocol === "http:" || (protocol === "https:" && state.tlsFingerprint256 !== undefined);
}

/** No credentials, path, query or fragment: nothing a stale or planted locator could carry. */
function isBareOrigin({ username, password, pathname, search, hash }: URL): boolean {
  return [username, password, search, hash].every(part => part === "") && pathname === "/";
}

/**
 * The daemon serving `cwd`'s checkout, or why there is none. Re-reads the locator on every call:
 * installed updates and daemon restarts may change the listener. The Rerail home's daemon reads the
 * one database every session records into, so it serves sessions of every repository.
 */
async function verifyDaemon(cwd: string): Promise<VerifiedDaemon | string> {
  const workspace = await realpath(cwd);
  const state = await readDaemonState(join(defaultRerailHome(), DAEMON_STATE_FILE));
  if (state === undefined) return "daemon unavailable";
  const origin = new URL(state.url);
  return isFooterDaemonOrigin(origin, state) ? { workspace, state, origin } : "daemon unavailable";
}

/**
 * The rules page of the live daemon serving `cwd`'s checkout, or the reason there is none, scoped to the
 * repository and checkout `cwd` is in when the daemon knows them (else the page opens on its repository picker).
 * Probes before answering: a URL a caller is about to open must point at something running. Passive: never
 * starts a daemon and never records the checkout.
 */
export async function readRulesDashboard({ cwd }: RulesDashboardRequest): Promise<RulesDashboard> {
  if (typeof cwd !== "string" || !isAbsolute(cwd)) return { url: null, reason: "daemon unavailable" };
  try {
    const daemon = await verifyDaemon(cwd);
    if (typeof daemon === "string") return { url: null, reason: daemon };
    const health = await liveHealth(daemon);
    if (health === undefined) return { url: null, reason: "daemon unavailable" };
    return { url: rulesDashboardUrl(daemon.origin, await dashboardScope(daemon)), reason: null };
  } catch {
    return { url: null, reason: "unavailable" };
  }
}

/**
 * What `/rerail` says of a repository without a session: its start state, `not-answering` where the live daemon gave no
 * answer in time, or null where no daemon runs (`/rerail` says not running).
 */
export type SummaryState = RepositoryStartState | "not-answering" | null;

/** What the daemon said of a repository without a session, and its answer, which only a live daemon gives. */
interface RepositoryOutcome {
  state: SummaryState;
  answer?: LiveResponse;
}

/**
 * Like `readRepositoryState`, but says `not-answering` when the live daemon gave no answer in time (`NotAnswering`), and
 * asks the recorded daemon's state through `status`.
 */
async function daemonRepositoryState(cwd: string, host: RerailHost, status: DaemonStatusRead = recordedDaemonStatus): Promise<RepositoryOutcome> {
  try {
    const daemon = await verifyDaemon(cwd);
    if (typeof daemon === "string" || !(await readableDaemon(daemon.state, status))) return { state: null };
    const response = await get(daemon, `/api/presentation?${presentationQuery(cwd, daemon, { host })}`, presentationReadSchema);
    return { state: response.repositoryState, answer: { daemon, response } };
  } catch (error) {
    return { state: error instanceof NotAnswering ? "not-answering" : null };
  }
}

/**
 * What a hook and the status line ask `/api/presentation` about `cwd`: `repository`, the folder as its real path gives
 * it, and on Windows `spelling`, the folder as spelt, where the two differ and the daemon reads it
 * ({@link DaemonState.readsSpelling}). Rerail 0.1.4 saved a stop for a folder outside Git under the folder as spelt, a
 * mapped drive letter included, and the daemon's start check reads that key only when it gets the spelling.
 */
function presentationQuery(cwd: string, daemon: VerifiedDaemon, query: Record<string, string>): URLSearchParams {
  const spelling = resolve(cwd);
  const spelt = process.platform === "win32" && spelling !== daemon.workspace && daemon.state.readsSpelling === true;
  return new URLSearchParams({ repository: daemon.workspace, ...query, ...(spelt ? { spelling } : {}) });
}

/** Why no daemon answered in a started checkout: none is running, or the live one gave no answer in time. */
type Silence = "not-running" | "not-answering";
const SILENCE_TEXT: Record<Silence, string> = { "not-running": "not running", "not-answering": "not answering" };
const NOT_RUNNING = SILENCE_TEXT["not-running"];

/**
 * No daemon answered. Nothing autostarts where Rerail is off, so that is only `silence` (not running, or not
 * answering) in a started checkout; elsewhere the caller's own reading of the start state says "not on here".
 */
async function withoutDaemon(
  startState: PresentationRequest["startState"], presence: PresentationPresence, onDemand: boolean, silence: Silence,
): Promise<SessionPresentation> {
  let state: RepositoryStartState | undefined;
  try {
    state = await startState?.();
  } catch {
    state = undefined;
  }
  return silentDaemonPresentation(state, presence, onDemand, silence);
}

/** {@link withoutDaemon} for a start state already read; undefined when it could not be. */
function silentDaemonPresentation(
  state: RepositoryStartState | undefined, presence: PresentationPresence, onDemand: boolean, silence: Silence,
): SessionPresentation {
  if (state === undefined || state === "started") return unavailable(silence, SILENCE_TEXT[silence], presence);
  if (state === "not-set-up") return presentation({
    status: "not-set-up", items: [{ text: NOT_SET_UP, url: null }, { text: SET_UP_HINT, url: null }], presence, repositoryState: state,
  });
  return notOnHere(presence, onDemand);
}

/**
 * The ambient footer of a session once its daemon has stopped, as `readPresentation` draws it with no daemon to ask:
 * `not running` where Rerail is started or `state` is unknown, and nothing where it is not on. The stopping daemon
 * leaves it for the surfaces it keeps drawn ahead of time (`claude-status-files.ts`).
 */
export function stoppedDaemonPresentation(state: RepositoryStartState | undefined): SessionPresentation {
  return silentDaemonPresentation(state, "compact", false, "not-running");
}

/**
 * The repository state `/rerail` shows without a session: the live daemon's answer (`fromDaemon`), else the caller's
 * local reading. A started checkout with no daemon answering stays null, or `not-answering` where the daemon is alive.
 */
async function summaryState(fromDaemon: SummaryState, startState: NonNullable<PresentationRequest["startState"]>): Promise<SummaryState> {
  if (fromDaemon !== null && fromDaemon !== "not-answering") return fromDaemon;
  // In a started checkout, or one whose state cannot be read, what the daemon gave decides: nothing, or no answer in time.
  try {
    const local = await startState();
    return local === undefined || local === "started" ? fromDaemon : local;
  } catch {
    return fromDaemon;
  }
}

function isPresentationRequest(sessionId: unknown, host: RerailHost, cwd: unknown): boolean {
  return Object.hasOwn(ADAPTER_CAPABILITIES, host) && typeof sessionId === "string" && sessionId.trim() !== ""
    && typeof cwd === "string" && isAbsolute(cwd);
}

type PresentationResponse = PresentationRead;
type AnsweredSession = NonNullable<NonNullable<PresentationResponse["context"]>["session"]>;
/**
 * A live daemon, the checkout it was asked about, and what it answered for the session or the repository. The session
 * read's answer is the recorded pid's (`readLiveResponse`); the repository read's names no pid, and is taken as its start
 * state is.
 */
type LiveResponse = { daemon: Pick<VerifiedDaemon, "origin" | "workspace">; response: PresentationResponse };

/** The daemon's answer for the session; undefined when no live daemon of this checkout answers as itself. */
async function readLiveResponse({ sessionId, host, cwd, onDemand = false }: PresentationRequest): Promise<LiveResponse | undefined> {
  // The `/api/presentation` response proves liveness; it must not pay for a second probe.
  const daemon = await verifyDaemon(cwd);
  if (typeof daemon === "string" || !(await readableDaemon(daemon.state))) return undefined;
  const response = await get(daemon, `/api/presentation?${presentationQuery(cwd, daemon, { host, sessionId, onDemand: String(onDemand) })}`, presentationReadSchema);
  const context = response.context;
  return context === undefined || context.daemon.pid !== daemon.state.pid ? undefined : { daemon, response };
}

/** A recorded session as the footer presents it, once it is known to be this session. */
async function answeredSessionPresentation(
  answered: AnsweredSession, native: boolean, { daemon, response }: LiveResponse, { sessionId, host }: PresentationRequest,
): Promise<SessionPresentation> {
  const { session } = answered;
  // The host may sit below its launch root; the session's canonical cwd stays the identity.
  const root = await realpath(session.cwd);
  if (session.sessionId !== sessionId || session.host !== host || !withinCheckout(root, daemon.workspace)) {
    return unavailable("unavailable", "session unavailable", response.presence, "started");
  }
  const health = healthItems(answered, native, response.context?.hookFailures);
  return onPresentation(daemon.origin, answered, response.scope ?? null, response.presence, health);
}

/** What the daemon's answer comes to for this request. */
async function answeredPresentation(answer: LiveResponse, request: PresentationRequest): Promise<SessionPresentation> {
  const { daemon, response } = answer;
  const { presence } = response;
  if (presence === "silent" && request.onDemand !== true) return silent(presence, response.repositoryState);
  // A session in a repository where Rerail is not started is never recorded, so this comes first.
  if (response.repositoryState === "stopped") return notOnHere(presence, request.onDemand === true);
  // A started checkout that is not set up records its sessions, but no rules run there until it is set up.
  if (response.repositoryState === "not-set-up") return notSetUpPresentation(daemon.origin, response.scope ?? null, presence, response.accepted);
  const context = response.context!;
  // The session-start hook records the session; until it has, Rerail is still starting, not failing (#302).
  if (context.session === null) {
    const items = [STARTING, ...hookFailureItems(context.hookFailures)].map(text => ({ text, url: null }));
    return presentation({ status: "starting", items, presence, repositoryState: "started" });
  }
  return await answeredSessionPresentation(context.session, context.daemon.native.ok, answer, request);
}

/**
 * The ambient footer that a daemon's own answer for a session comes to, with no request made: what `readPresentation`
 * draws while the daemon at `origin` answers. `response` is its `presentation_get` answer for `request`, whose `cwd`
 * is the folder it was asked about.
 */
export async function answeredSessionFooter(
  origin: URL, response: PresentationRead, request: Pick<PresentationRequest, "sessionId" | "host" | "cwd">,
): Promise<SessionPresentation> {
  return await answeredPresentation({ daemon: { origin, workspace: await realpath(request.cwd) }, response }, request);
}

/** A session's presentation, and the answer it was made from, which only a daemon that answered as itself gives. */
interface PresentationOutcome {
  presentation: SessionPresentation;
  answer?: LiveResponse;
}

/** `readPresentation`, with the daemon's answer kept for the rules page `/rerail` links (`readRerailSummary`). */
async function presentationOutcome(request: PresentationRequest): Promise<PresentationOutcome> {
  const { sessionId, host, cwd, startState } = request;
  const onDemand = request.onDemand === true;
  if (!isPresentationRequest(sessionId, host, cwd)) return { presentation: unavailable("unavailable", "session unavailable", "compact") };
  let answer: LiveResponse | undefined;
  try {
    answer = await readLiveResponse(request);
    if (answer === undefined) return { presentation: await withoutDaemon(startState, "compact", onDemand, "not-running") };
    return { presentation: await answeredPresentation(answer, request), answer };
  } catch (error) {
    if (answer !== undefined) return { presentation: unavailable("not-running", NOT_RUNNING, answer.response.presence), answer };
    // The locator named a live process, but nothing answered as the daemon: none listens, or it is busy.
    const silence = error instanceof NotAnswering ? "not-answering" : "not-running";
    return { presentation: await withoutDaemon(startState, "compact", onDemand, silence) };
  }
}

/** Passive session reads: never start a daemon, mutate discovery, or open a writable database. */
export async function readPresentation(request: PresentationRequest): Promise<SessionPresentation> {
  return (await presentationOutcome(request)).presentation;
}

/** What `/rerail` shows of the daemon (`renderRerailSummary`), from one read of it (`readRerailSummary`). */
export interface RerailSummaryRead {
  /** The session's presentation, read on demand; null where the coding agent cannot name its session (Cursor). */
  presentation: SessionPresentation | null;
  /** The presentation's repository state; without a session, the repository's (`SummaryState`). */
  repositoryState: SummaryState;
  /** Without a session, false where the daemon read the checkout as one no person accepted (`notSetUpPresentation`). */
  accepted?: false;
  /**
   * The rules page of the daemon that answered the read, scoped to the repository and checkout its answer names (the
   * repository picker where it names none); null when no daemon answered.
   */
  rulesUrl: string | null;
}

export interface RerailSummaryRequest {
  host: RerailHost;
  /** The session to present; undefined where the coding agent cannot name it (Cursor). */
  sessionId: string | undefined;
  cwd: string;
  /** The checkout's start state as the caller reads it locally, for when no daemon answers (`PresentationRequest`). */
  startState: NonNullable<PresentationRequest["startState"]>;
}

/**
 * What `/rerail` shows: the session's presentation (or, without a session, the repository's state) and the rules page,
 * from one read of the daemon. The answer that shows the daemon runs carries the page's origin and scope, so the page
 * is never asked for apart, and a daemon that gave no answer in time is not asked again: the person waits at most one
 * read's time, and gets no link, which the lines for that state never show. Passive, as `readPresentation`.
 */
export async function readRerailSummary({ host, sessionId, cwd, startState }: RerailSummaryRequest): Promise<RerailSummaryRead> {
  if (sessionId === undefined) {
    const { state, answer } = await daemonRepositoryState(cwd, host);
    const read: RerailSummaryRead = { presentation: null, repositoryState: await summaryState(state, startState), rulesUrl: rulesPage(answer) };
    return read.repositoryState === "not-set-up" && answer?.response.accepted === false ? { ...read, accepted: false } : read;
  }
  const { presentation, answer } = await presentationOutcome({ sessionId, host, cwd, onDemand: true, startState });
  return { presentation, repositoryState: presentation.repositoryState, rulesUrl: rulesPage(answer) };
}

/** The rules page of the daemon that gave `answer`, scoped as the answer names; null with no answer. */
function rulesPage(answer: LiveResponse | undefined): string | null {
  return answer === undefined ? null : rulesDashboardUrl(answer.daemon.origin, answer.response.scope ?? null);
}
