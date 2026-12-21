import { realpath } from "node:fs/promises";
import { join, resolve } from "node:path";
import type { PresentationRead } from "../api/presentation-contracts.js";
import type { AdapterDelivery, AdapterSession, EventAnswerFacts, RerailHost } from "../engine/adapter-contract.js";
import { ruleUrl, sessionStartNote, type SessionNoteRules } from "../engine/code-rule/rerail-steer.js";
import { conflictUrl } from "../engine/merge-assist/conflict-note.js";
import { defaultRerailHome } from "../engine/storage/rerail-home.js";
import type { RepositoryStartState } from "../engine/catalog/repository-model.js";
import {
  DAEMON_STATE_FILE, daemonAccessHeaders, daemonFetch, readDaemonState, recordedDaemonStatus, recordedDaemonStatusForEvent,
  type DaemonState, type RecordedDaemon,
} from "../runtime/daemon-control.js";

const READ_TIMEOUT_MS = 2_000;
const MAX_RESPONSE_BYTES = 1_048_576;

export interface VerifiedDaemon {
  workspace: string;
  state: DaemonState;
  origin: URL;
}

/**
 * The hosts a footer reads a daemon on: loopback's. One bound anywhere else gets no read and its links are drawn
 * nowhere, since a browser should not be sent there.
 */
export const FOOTER_DAEMON_HOSTS: readonly string[] = ["127.0.0.1", "[::1]", "localhost"];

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
export async function verifyDaemon(cwd: string): Promise<VerifiedDaemon | string> {
  const workspace = await realpath(cwd);
  const state = await readDaemonState(join(defaultRerailHome(), DAEMON_STATE_FILE));
  if (state === undefined) return "daemon unavailable";
  const origin = new URL(state.url);
  return isFooterDaemonOrigin(origin, state) ? { workspace, state, origin } : "daemon unavailable";
}

/**
 * The daemon took the read but gave no answer within `READ_TIMEOUT_MS`, or its engine said nothing in time to the proof
 * that comes before any read on Windows (`readableDaemon`): it is busy, not gone, so telling the person to start it is
 * wrong.
 */
export class NotAnswering extends Error {}

/**
 * How a reader asks what may be made of the recorded daemon: as a command or the status line does, within the proof's
 * limit (`recordedDaemonStatus`), or as a hook does before its event (`recordedDaemonStatusForEvent`).
 */
type DaemonStatusRead = (state: DaemonState) => Promise<RecordedDaemon>;

/**
 * Whether the daemon `state` records may be read now (`status`): false when it is gone. One whose engine stayed silent
 * to the proof runs but is busy: it is sent nothing, and this throws `NotAnswering`.
 */
export async function readableDaemon(state: DaemonState, status: DaemonStatusRead = recordedDaemonStatus): Promise<boolean> {
  const recorded = await status(state);
  if (recorded === "silent") throw new NotAnswering("The Rerail daemon's engine did not answer in time");
  return recorded === "alive";
}

/**
 * Validate responses with the same contracts used by the daemon, without opening a database. Throws `NotAnswering`
 * once the read's time runs out, whatever the transport threw then.
 */
export async function get<T>(daemon: Pick<VerifiedDaemon, "origin" | "state">, path: string, schema: { parse(value: unknown): T }): Promise<T> {
  const signal = AbortSignal.timeout(READ_TIMEOUT_MS);
  try {
    return await readAnswer(daemon, new URL(path, daemon.origin), schema, signal);
  } catch (error) {
    throw signal.aborted ? new NotAnswering("The Rerail daemon did not answer in time", { cause: error }) : error;
  }
}

async function readAnswer<T>(
  daemon: Pick<VerifiedDaemon, "state">, url: URL, schema: { parse(value: unknown): T }, signal: AbortSignal,
): Promise<T> {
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

/**
 * A live daemon, the checkout it was asked about, and what it answered for the session or the repository. The session
 * read's answer is the recorded pid's (`readLiveResponse`); the repository read's names no pid, and is taken as its start
 * state is.
 */
export type LiveResponse = { daemon: Pick<VerifiedDaemon, "origin" | "workspace">; response: PresentationRead };

/**
 * Whether Rerail is started in `cwd`'s repository, from the live host daemon, or null when none
 * answers. One request: the recorded pid must be alive and the reply must parse as a presentation.
 * Passive, and free of SQLite, so hooks and hosts that cannot load the binding (OMP runs on Bun)
 * ask this first.
 */
export async function readRepositoryState(cwd: string, host: RerailHost): Promise<RepositoryStartState | null> {
  // A hook's start check, before its event: it waits for a busy daemon's engine pipe as main's hook did.
  const { state } = await daemonRepositoryState(cwd, host, recordedDaemonStatusForEvent);
  return state === "not-answering" ? null : state;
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
export async function daemonRepositoryState(cwd: string, host: RerailHost, status: DaemonStatusRead = recordedDaemonStatus): Promise<RepositoryOutcome> {
  try {
    const daemon = await verifyDaemon(cwd);
    if (typeof daemon === "string" || !(await readableDaemon(daemon.state, status))) return { state: null };
    const { presentationReadSchema } = await import("../api/presentation-contracts.js");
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
export function presentationQuery(cwd: string, daemon: VerifiedDaemon, query: Record<string, string>): URLSearchParams {
  const spelling = resolve(cwd);
  const spelt = process.platform === "win32" && spelling !== daemon.workspace && daemon.state.readsSpelling === true;
  return new URLSearchParams({ repository: daemon.workspace, ...query, ...(spelt ? { spelling } : {}) });
}

/**
 * The dashboard the session-start note links into for `cwd`: the Rerail home daemon's recorded URL when it is
 * loopback, scoped to `cwd`'s repository and checkout (`?repository=&checkout=`) when the daemon names them, so the
 * session page opens in that repository rather than on the picker. Undefined when there is none, or the daemon is
 * bound somewhere a browser should not be sent (`0.0.0.0`). Passive: never starts anything.
 */
export async function dashboardOrigin(cwd: string): Promise<string | undefined> {
  return steerDashboard(cwd);
}

/**
 * The session-start note of `session` for a hook (Claude Code, Codex, Cursor): its dashboard link and what it says of
 * the rules come from the daemon's answer to the session's start (`answered`), and are read from the daemon after that
 * answer only where it carried none (a daemon older than those facts).
 */
export async function presentedSessionStartNote(session: AdapterSession, answered: EventAnswerFacts): Promise<string> {
  const dashboard = await steerDashboard(session.cwd, answered);
  return sessionStartNote(dashboard, session.host, session.sessionId, await presentedSessionNoteRules(session, answered));
}

/**
 * Deliveries with each of their rules linked to its page on `cwd`'s dashboard, scoped to its repository: the link the
 * person's `why?` opens; and the conflict a note surfaces linked to its card on the Merge Assist page (`open`). The
 * runtime records no link; each coding agent's adapter links them as it hands them over, and without a dashboard
 * leaves them unlinked.
 */
export async function linkDeliveries<Delivery extends AdapterDelivery>(
  deliveries: readonly Delivery[], cwd: string | undefined, answered: EventAnswerFacts = {},
): Promise<Delivery[]> {
  if (cwd === undefined) return deliveries.map(delivery => ({ ...delivery }));
  // Hooks call this on every event, and most events deliver nothing: only a rule or a conflict still to link is worth
  // asking the daemon. A steer a hook held keeps the links of the answer that found it (`linkedByAnswer`) while the
  // daemon still listens where they point.
  const current = await currentLinks(deliveries, cwd);
  const dashboard = current.some(unlinked) ? await steerDashboard(cwd, answered) : undefined;
  if (dashboard === undefined) return current.map(delivery => ({ ...delivery }));
  return current.map(delivery => linked(delivery, dashboard));
}

/**
 * `deliveries` with each link a held steer kept dropped where the Rerail home's state file names a daemon at another
 * origin (one restarted that could not get its port back), so `linkDeliveries` links it again from the daemon that
 * answers. The state file is read only when a delivery holds a link, and nothing is asked of the daemon; where it names
 * no daemon a hook may link to, or cannot be read, nothing says the links moved and they stay.
 */
async function currentLinks<Delivery extends AdapterDelivery>(deliveries: readonly Delivery[], cwd: string): Promise<readonly Delivery[]> {
  if (!deliveries.some(holdsLink)) return deliveries;
  const daemon = await verifyDaemon(cwd).catch(() => "daemon unavailable");
  if (typeof daemon === "string") return deliveries;
  return deliveries.map(delivery => linksAt(delivery, daemon.origin.origin));
}

/** Whether `delivery` holds a rule or a conflict linked already. */
function holdsLink(delivery: AdapterDelivery): boolean {
  return delivery.rules.some(rule => rule.url !== undefined) || delivery.conflict?.url !== undefined;
}

/** `delivery` with each link it holds kept only where it points at `origin`. */
function linksAt<Delivery extends AdapterDelivery>(delivery: Delivery, origin: string): Delivery {
  const at = (url: string | undefined): string | undefined => url !== undefined && URL.canParse(url) && new URL(url).origin === origin ? url : undefined;
  const { conflict } = delivery;
  return {
    ...delivery,
    rules: delivery.rules.map(rule => ({ ...rule, url: at(rule.url) })),
    ...(conflict === undefined ? {} : { conflict: { ...conflict, url: at(conflict.url) } }),
  };
}

/**
 * `deliveries` linked into the dashboard the daemon's answer named (`answered`), asking nothing: a hook links the steers
 * it holds for a later event with the answer that found them, so that event, whose own answer usually links nothing,
 * reads nothing after it. As they are where the answer named no dashboard: the later event links them then.
 */
export function linkedByAnswer<Delivery extends AdapterDelivery>(deliveries: readonly Delivery[], answered: EventAnswerFacts): Delivery[] {
  const dashboard = answered.dashboard;
  if (dashboard === undefined || dashboard === null) return [...deliveries];
  return deliveries.map(delivery => linked(delivery, dashboard));
}

/** Whether `delivery` holds a rule or a conflict with no link yet. */
function unlinked(delivery: AdapterDelivery): boolean {
  return delivery.rules.some(rule => rule.url === undefined) || (delivery.conflict !== undefined && delivery.conflict.url === undefined);
}

/** `delivery` with each rule and its conflict linked into `dashboard`, keeping a link it already holds. */
function linked<Delivery extends AdapterDelivery>(delivery: Delivery, dashboard: string): Delivery {
  const { conflict } = delivery;
  return {
    ...delivery,
    rules: delivery.rules.map(rule => ({ ...rule, url: rule.url ?? ruleUrl(dashboard, rule.id) })),
    ...(conflict === undefined ? {} : { conflict: { ...conflict, url: conflict.url ?? conflictUrl(dashboard, conflict.id) } }),
  };
}

/**
 * The dashboard a steer's `why?` links point into for `cwd`: the origin scoped to `cwd`'s repository and checkout
 * (`?repository=&checkout=`) when the daemon names them, else the bare origin. Never starts anything. The daemon's
 * answer to the event (`answered`) gives it where it carries it, so the hook asks nothing more of a daemon that may be
 * busy again by then; a daemon older than that field is asked as before.
 */
export async function steerDashboard(cwd: string, answered: EventAnswerFacts = {}): Promise<string | undefined> {
  if (answered.dashboard !== undefined) return answered.dashboard ?? undefined;
  const { readSteerDashboard } = await import("./session-presentation.js");
  return readSteerDashboard(cwd);
}

/**
 * What the session-start note says about the session's rules, as the daemon presents them (hosts that cannot open the
 * database). Read on demand: the note is the agent's, so the person's footer preference (silent) must not hide that the
 * repository is not set up. The daemon's answer to the session's start (`answered`) gives it where it carries it.
 */
export async function presentedSessionNoteRules(session: AdapterSession, answered: EventAnswerFacts = {}): Promise<SessionNoteRules> {
  if (answered.sessionNote !== undefined) return answered.sessionNote;
  const { readPresentation } = await import("./session-presentation.js");
  const presentation = await readPresentation({ sessionId: session.sessionId, host: session.host, cwd: session.cwd, onDemand: true });
  if (presentation.status !== "not-set-up") return { setUp: true, ruleCount: presentation.counts?.rules ?? null };
  return presentation.accepted === false ? { setUp: false, accepted: false } : { setUp: false };
}
