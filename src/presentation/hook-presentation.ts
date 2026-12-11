import { realpath } from "node:fs/promises";
import { join, resolve } from "node:path";
import type { AdapterDelivery, AdapterSession, EventAnswerFacts, RerailHost } from "../engine/adapter-contract.js";
import { REPOSITORY_START_STATES, type RepositoryStartState } from "../engine/catalog/repository-model.js";
import { ruleUrl, sessionStartNote, type SessionNoteRules } from "../engine/code-rule/rerail-steer.js";
import { conflictUrl } from "../engine/merge-assist/conflict-note.js";
import { PRESENTATION_PRESENCES } from "../engine/storage/presentation-presence.js";
import { defaultRerailHome } from "../engine/storage/rerail-home.js";
import {
  DAEMON_STATE_FILE,
  daemonAccessHeaders,
  daemonFetch,
  readDaemonState,
  recordedDaemonStatus,
  recordedDaemonStatusForEvent,
  type DaemonState,
  type RecordedDaemon,
} from "../runtime/daemon-control.js";
import { rulesDashboardUrl, type RulesDashboardScope } from "../api/dashboard-url.js";

const READ_TIMEOUT_MS = 2_000;
const MAX_RESPONSE_BYTES = 1_048_576;
const START_STATE_SET: ReadonlySet<string> = new Set(REPOSITORY_START_STATES);
const PRESENCE_SET: ReadonlySet<string> = new Set(PRESENTATION_PRESENCES);

/**
 * The hosts a footer reads a daemon on: loopback's. One bound anywhere else gets no read and its links are drawn
 * nowhere, since a browser should not be sent there.
 */
export const FOOTER_DAEMON_HOSTS: readonly string[] = ["127.0.0.1", "[::1]", "localhost"];

export interface VerifiedHookDaemon {
  workspace: string;
  state: DaemonState;
  origin: URL;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isFooterDaemonTransport({ protocol }: URL, state: DaemonState): boolean {
  return protocol === "http:" || (protocol === "https:" && state.tlsFingerprint256 !== undefined);
}

function isBareOrigin({ username, password, pathname, search, hash }: URL): boolean {
  return [username, password, search, hash].every(part => part === "") && pathname === "/";
}

function isFooterDaemonOrigin(origin: URL, state: DaemonState): boolean {
  return isFooterDaemonTransport(origin, state) && FOOTER_DAEMON_HOSTS.includes(origin.hostname) && isBareOrigin(origin);
}

async function verifyDaemon(cwd: string): Promise<VerifiedHookDaemon | string> {
  const workspace = await realpath(cwd);
  const state = await readDaemonState(join(defaultRerailHome(), DAEMON_STATE_FILE));
  if (state === undefined) return "daemon unavailable";
  const origin = new URL(state.url);
  return isFooterDaemonOrigin(origin, state) ? { workspace, state, origin } : "daemon unavailable";
}

function presentationQuery(cwd: string, daemon: VerifiedHookDaemon, query: Record<string, string>): URLSearchParams {
  const spelling = resolve(cwd);
  const spelt = process.platform === "win32" && spelling !== daemon.workspace && daemon.state.readsSpelling === true;
  return new URLSearchParams({ repository: daemon.workspace, ...query, ...(spelt ? { spelling } : {}) });
}

async function getJson(daemon: Pick<VerifiedHookDaemon, "origin" | "state">, path: string): Promise<unknown> {
  const signal = AbortSignal.timeout(READ_TIMEOUT_MS);
  const response = await daemonFetch(daemon.state)(new URL(path, daemon.origin), {
    headers: daemonAccessHeaders(daemon.state),
    signal,
    redirect: "error",
  });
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
  return JSON.parse(Buffer.concat(chunks, size).toString("utf8")) as unknown;
}

function parseRepositoryState(value: unknown): RepositoryStartState {
  if (!isRecord(value) || typeof value.presence !== "string" || !PRESENCE_SET.has(value.presence)) {
    throw new Error("Invalid presentation read");
  }
  if (typeof value.repositoryState !== "string" || !START_STATE_SET.has(value.repositoryState)) {
    throw new Error("Invalid repositoryState");
  }
  return value.repositoryState as RepositoryStartState;
}

function parseDashboardScope(value: unknown): RulesDashboardScope {
  if (!isRecord(value) || !isRecord(value.repository) || typeof value.repository.repositoryKey !== "string") {
    throw new Error("Invalid repository context");
  }
  if (value.checkout === null) {
    return { repositoryKey: value.repository.repositoryKey, checkoutPath: null };
  }
  if (!isRecord(value.checkout) || typeof value.checkout.checkoutPath !== "string") {
    throw new Error("Invalid checkout context");
  }
  return {
    repositoryKey: value.repository.repositoryKey,
    checkoutPath: value.checkout.checkoutPath,
  };
}

/**
 * Whether Rerail is started in `cwd`'s repository, from the live host daemon, or null when none
 * answers. One request: the recorded pid must be alive and the reply must parse as a presentation.
 * Passive, and free of SQLite and Zod, so hooks ask this first without loading heavy modules.
 */
export async function readRepositoryState(cwd: string, host: RerailHost): Promise<RepositoryStartState | null> {
  try {
    const daemon = await verifyDaemon(cwd);
    if (typeof daemon === "string") return null;
    const status: RecordedDaemon = await recordedDaemonStatusForEvent(daemon.state);
    if (status !== "alive") return null;
    const raw = await getJson(daemon, `/api/presentation?${presentationQuery(cwd, daemon, { host })}`);
    return parseRepositoryState(raw);
  } catch {
    return null;
  }
}

async function dashboardScope(daemon: VerifiedHookDaemon): Promise<RulesDashboardScope | null> {
  return getJson(daemon, `/api/repository?${new URLSearchParams({ checkout: daemon.workspace })}`)
    .then(parseDashboardScope)
    .catch(() => null);
}

/**
 * The dashboard a steer's `why?` links point into for `cwd`: the origin scoped to `cwd`'s repository and checkout
 * (`?repository=&checkout=`) when the daemon names them, else the bare origin. Never starts anything.
 */
export async function steerDashboard(cwd: string, answered: EventAnswerFacts = {}): Promise<string | undefined> {
  if (answered.dashboard !== undefined) return answered.dashboard ?? undefined;
  try {
    const daemon = await verifyDaemon(cwd);
    if (typeof daemon === "string") return undefined;
    const url = new URL(rulesDashboardUrl(daemon.origin, await dashboardScope(daemon)));
    url.hash = "";
    return url.href;
  } catch {
    return undefined;
  }
}

export async function dashboardOrigin(cwd: string): Promise<string | undefined> {
  return steerDashboard(cwd);
}

function holdsLink(delivery: AdapterDelivery): boolean {
  return delivery.rules.some(rule => rule.url !== undefined) || delivery.conflict?.url !== undefined;
}

function linksAt<Delivery extends AdapterDelivery>(delivery: Delivery, origin: string): Delivery {
  const at = (url: string | undefined): string | undefined => url !== undefined && URL.canParse(url) && new URL(url).origin === origin ? url : undefined;
  const { conflict } = delivery;
  return {
    ...delivery,
    rules: delivery.rules.map(rule => ({ ...rule, url: at(rule.url) })),
    ...(conflict === undefined ? {} : { conflict: { ...conflict, url: at(conflict.url) } }),
  };
}

async function currentLinks<Delivery extends AdapterDelivery>(deliveries: readonly Delivery[], cwd: string): Promise<readonly Delivery[]> {
  if (!deliveries.some(holdsLink)) return deliveries;
  const daemon = await verifyDaemon(cwd).catch(() => "daemon unavailable");
  if (typeof daemon === "string") return deliveries;
  return deliveries.map(delivery => linksAt(delivery, daemon.origin.origin));
}

function unlinked(delivery: AdapterDelivery): boolean {
  return delivery.rules.some(rule => rule.url === undefined) || (delivery.conflict !== undefined && delivery.conflict.url === undefined);
}

function linked<Delivery extends AdapterDelivery>(delivery: Delivery, dashboard: string): Delivery {
  const { conflict } = delivery;
  return {
    ...delivery,
    rules: delivery.rules.map(rule => ({ ...rule, url: rule.url ?? ruleUrl(dashboard, rule.id) })),
    ...(conflict === undefined ? {} : { conflict: { ...conflict, url: conflict.url ?? conflictUrl(dashboard, conflict.id) } }),
  };
}

export function linkedByAnswer<Delivery extends AdapterDelivery>(deliveries: readonly Delivery[], answered: EventAnswerFacts): Delivery[] {
  const dashboard = answered.dashboard;
  if (dashboard === undefined || dashboard === null) return [...deliveries];
  return deliveries.map(delivery => linked(delivery, dashboard));
}

export async function linkDeliveries<Delivery extends AdapterDelivery>(
  deliveries: readonly Delivery[],
  cwd: string | undefined,
  answered: EventAnswerFacts = {},
): Promise<Delivery[]> {
  if (cwd === undefined) return deliveries.map(delivery => ({ ...delivery }));
  const current = await currentLinks(deliveries, cwd);
  const dashboard = current.some(unlinked) ? await steerDashboard(cwd, answered) : undefined;
  if (dashboard === undefined) return current.map(delivery => ({ ...delivery }));
  return current.map(delivery => linked(delivery, dashboard));
}

/**
 * What the session-start note says about the session's rules, from the daemon's answer when carried, else from
 * `/api/presentation` for daemons predating `EVENT_ANSWER_WITH_FACTS`.
 */
export async function presentedSessionNoteRules(session: AdapterSession, answered: EventAnswerFacts = {}): Promise<SessionNoteRules> {
  if (answered.sessionNote !== undefined) return answered.sessionNote;
  try {
    const daemon = await verifyDaemon(session.cwd);
    if (typeof daemon === "string" || (await recordedDaemonStatus(daemon.state)) !== "alive") {
      return { setUp: true, ruleCount: null };
    }
    const raw = await getJson(
      daemon,
      `/api/presentation?${presentationQuery(session.cwd, daemon, { host: session.host, sessionId: session.sessionId, onDemand: "true" })}`,
    );
    const repositoryState = parseRepositoryState(raw);
    if (repositoryState === "not-set-up") {
      return isRecord(raw) && raw.accepted === false ? { setUp: false, accepted: false } : { setUp: false };
    }
    if (isRecord(raw) && isRecord(raw.context) && isRecord(raw.context.daemon) && raw.context.daemon.pid === daemon.state.pid) {
      const presented = raw.context.session;
      if (isRecord(presented) && isRecord(presented.hud) && (presented.hud.activeRuleCount === null || typeof presented.hud.activeRuleCount === "number")) {
        return { setUp: true, ruleCount: presented.hud.activeRuleCount };
      }
    }
  } catch {
    // Fall back to unknown rule count when an older daemon cannot be read.
  }
  return { setUp: true, ruleCount: null };
}

export async function presentedSessionStartNote(session: AdapterSession, answered: EventAnswerFacts): Promise<string> {
  const dashboard = await steerDashboard(session.cwd, answered);
  return sessionStartNote(dashboard, session.host, session.sessionId, await presentedSessionNoteRules(session, answered));
}
