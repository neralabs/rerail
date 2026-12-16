import { realpath } from "node:fs/promises";
import { join, resolve } from "node:path";
import type { AdapterDelivery, AdapterSession, EventAnswerFacts, RerailHost, SessionNoteRules } from "../../engine/adapter-contract.js";
import { REPOSITORY_START_STATES, type RepositoryStartState } from "../../engine/catalog/repository-model.js";
import { ruleUrl, sessionStartNote } from "../../engine/code-rule/rerail-steer.js";
import { conflictUrl } from "../../engine/merge-assist/conflict-note.js";
import { PRESENTATION_PRESENCES } from "../../engine/storage/presentation-presence.js";
import { defaultRerailHome } from "../../engine/storage/rerail-home.js";
import {
  DAEMON_STATE_FILE,
  daemonAccessHeaders,
  daemonFetch,
  readDaemonState,
  recordedDaemonStatusForEvent,
  type DaemonState,
} from "../daemon-control.js";

const READ_TIMEOUT_MS = 2_000;
const MAX_RESPONSE_BYTES = 1_048_576;
const FOOTER_DAEMON_HOSTS: readonly string[] = ["127.0.0.1", "[::1]", "localhost"];
const PRESENCE_SET: ReadonlySet<string> = new Set(PRESENTATION_PRESENCES);
const START_STATE_SET: ReadonlySet<string> = new Set(REPOSITORY_START_STATES);

interface VerifiedHookDaemon {
  workspace: string;
  state: DaemonState;
  origin: URL;
}

interface RulesScope {
  repositoryKey: string;
  checkoutPath: string | null;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isBareOrigin({ username, password, pathname, search, hash }: URL): boolean {
  return username === "" && password === "" && search === "" && hash === "" && pathname === "/";
}

function isFooterDaemonOrigin(origin: URL, state: DaemonState): boolean {
  const validTransport = origin.protocol === "http:" || (origin.protocol === "https:" && state.tlsFingerprint256 !== undefined);
  return validTransport && FOOTER_DAEMON_HOSTS.includes(origin.hostname) && isBareOrigin(origin);
}

function rulesDashboardHref(origin: URL, scope: RulesScope | null): string {
  const url = new URL(origin);
  url.search = "";
  if (scope !== null) {
    url.searchParams.set("repository", scope.repositoryKey);
    if (scope.checkoutPath !== null) url.searchParams.set("checkout", scope.checkoutPath);
  }
  url.hash = "rules";
  return url.href;
}

async function verifyHookDaemon(cwd: string): Promise<VerifiedHookDaemon | undefined> {
  const workspace = await realpath(cwd);
  const state = await readDaemonState(join(defaultRerailHome(), DAEMON_STATE_FILE));
  if (state === undefined) return undefined;
  const origin = new URL(state.url);
  return isFooterDaemonOrigin(origin, state) ? { workspace, state, origin } : undefined;
}

function presentationQuery(cwd: string, daemon: VerifiedHookDaemon, query: Record<string, string>): URLSearchParams {
  const spelling = resolve(cwd);
  const spelt = process.platform === "win32" && spelling !== daemon.workspace && daemon.state.readsSpelling === true;
  return new URLSearchParams({ repository: daemon.workspace, ...query, ...(spelt ? { spelling } : {}) });
}

async function readJsonCapped(daemon: VerifiedHookDaemon, path: string): Promise<unknown> {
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

interface ParsedHookPresentation {
  repositoryState: RepositoryStartState;
  accepted?: false;
  daemonPid?: number;
  activeRuleCount?: number | null;
}

function parseHookPresentation(raw: unknown): ParsedHookPresentation | undefined {
  if (!isRecord(raw)) return undefined;
  if (typeof raw.presence !== "string" || !PRESENCE_SET.has(raw.presence)) return undefined;
  if (typeof raw.repositoryState !== "string" || !START_STATE_SET.has(raw.repositoryState)) return undefined;
  if (raw.accepted !== undefined && raw.accepted !== false) return undefined;
  if (raw.scope !== undefined && raw.scope !== null) {
    if (!isRecord(raw.scope) || typeof raw.scope.repositoryKey !== "string") return undefined;
    if (raw.scope.checkoutPath !== null && typeof raw.scope.checkoutPath !== "string") return undefined;
  }
  let daemonPid: number | undefined;
  let activeRuleCount: number | null | undefined;
  if (raw.context !== undefined) {
    if (!isRecord(raw.context) || !isRecord(raw.context.daemon)) return undefined;
    const pid = raw.context.daemon.pid;
    if (typeof pid !== "number" || !Number.isInteger(pid) || pid <= 0) return undefined;
    daemonPid = pid;
    const session = raw.context.session;
    if (session !== null && session !== undefined) {
      if (!isRecord(session) || !isRecord(session.hud)) return undefined;
      const count = session.hud.activeRuleCount;
      if (count !== null && (typeof count !== "number" || !Number.isInteger(count) || count < 0)) return undefined;
      activeRuleCount = count;
    }
  }
  return {
    repositoryState: raw.repositoryState as RepositoryStartState,
    ...(raw.accepted === false ? { accepted: false as const } : {}),
    ...(daemonPid === undefined ? {} : { daemonPid }),
    ...(activeRuleCount === undefined ? {} : { activeRuleCount }),
  };
}

/**
 * Passive, zero-zod hook check of whether Rerail is started in `cwd`'s repository, from the live daemon,
 * or null when no daemon answers. Matches `readRepositoryState` in `session-presentation.ts`.
 */
export async function readHookRepositoryState(cwd: string, host: RerailHost): Promise<RepositoryStartState | null> {
  try {
    const daemon = await verifyHookDaemon(cwd);
    if (daemon === undefined) return null;
    if ((await recordedDaemonStatusForEvent(daemon.state)) !== "alive") return null;
    const parsed = parseHookPresentation(
      await readJsonCapped(daemon, `/api/presentation?${presentationQuery(cwd, daemon, { host })}`),
    );
    return parsed === undefined ? null : parsed.repositoryState;
  } catch {
    return null;
  }
}

async function readDashboardScope(daemon: VerifiedHookDaemon): Promise<RulesScope | null> {
  try {
    const raw = await readJsonCapped(daemon, `/api/repository?${new URLSearchParams({ checkout: daemon.workspace })}`);
    if (!isRecord(raw) || !isRecord(raw.repository) || typeof raw.repository.repositoryKey !== "string") return null;
    if (raw.checkout !== null && (!isRecord(raw.checkout) || typeof raw.checkout.checkoutPath !== "string")) return null;
    return {
      repositoryKey: raw.repository.repositoryKey,
      checkoutPath: raw.checkout === null ? null : (raw.checkout.checkoutPath as string),
    };
  } catch {
    return null;
  }
}

async function steerDashboardUrl(cwd: string, answered: EventAnswerFacts = {}): Promise<string | undefined> {
  if (answered.dashboard !== undefined) return answered.dashboard ?? undefined;
  try {
    const daemon = await verifyHookDaemon(cwd);
    if (daemon === undefined) return undefined;
    const url = new URL(rulesDashboardHref(daemon.origin, await readDashboardScope(daemon)));
    url.hash = "";
    return url.href;
  } catch {
    return undefined;
  }
}

function holdsLink(delivery: AdapterDelivery): boolean {
  return delivery.rules.some(rule => rule.url !== undefined) || delivery.conflict?.url !== undefined;
}

function unlinked(delivery: AdapterDelivery): boolean {
  return delivery.rules.some(rule => rule.url === undefined) || (delivery.conflict !== undefined && delivery.conflict.url === undefined);
}

function linksAt<Delivery extends AdapterDelivery>(delivery: Delivery, origin: string): Delivery {
  const at = (url: string | undefined): string | undefined =>
    url !== undefined && URL.canParse(url) && new URL(url).origin === origin ? url : undefined;
  const { conflict } = delivery;
  return {
    ...delivery,
    rules: delivery.rules.map(rule => ({ ...rule, url: at(rule.url) })),
    ...(conflict === undefined ? {} : { conflict: { ...conflict, url: at(conflict.url) } }),
  };
}

function linked<Delivery extends AdapterDelivery>(delivery: Delivery, dashboard: string): Delivery {
  const { conflict } = delivery;
  return {
    ...delivery,
    rules: delivery.rules.map(rule => ({ ...rule, url: rule.url ?? ruleUrl(dashboard, rule.id) })),
    ...(conflict === undefined ? {} : { conflict: { ...conflict, url: conflict.url ?? conflictUrl(dashboard, conflict.id) } }),
  };
}

export function linkedByAnswer<Delivery extends AdapterDelivery>(
  deliveries: readonly Delivery[],
  answered: EventAnswerFacts,
): Delivery[] {
  const dashboard = answered.dashboard;
  if (dashboard === undefined || dashboard === null) return [...deliveries];
  return deliveries.map(delivery => linked(delivery, dashboard));
}

export async function linkHookDeliveries<Delivery extends AdapterDelivery>(
  deliveries: readonly Delivery[],
  cwd: string | undefined,
  answered: EventAnswerFacts = {},
): Promise<Delivery[]> {
  if (cwd === undefined) return deliveries.map(delivery => ({ ...delivery }));
  let current: readonly Delivery[] = deliveries;
  if (deliveries.some(holdsLink)) {
    const daemon = await verifyHookDaemon(cwd).catch(() => undefined);
    if (daemon !== undefined) current = deliveries.map(delivery => linksAt(delivery, daemon.origin.origin));
  }
  const dashboard = current.some(unlinked) ? await steerDashboardUrl(cwd, answered) : undefined;
  if (dashboard === undefined) return current.map(delivery => ({ ...delivery }));
  return current.map(delivery => linked(delivery, dashboard));
}

async function fallbackSessionNoteRules(session: AdapterSession): Promise<SessionNoteRules> {
  try {
    const daemon = await verifyHookDaemon(session.cwd);
    if (daemon === undefined) return { setUp: true, ruleCount: null };
    if ((await recordedDaemonStatusForEvent(daemon.state)) !== "alive") return { setUp: true, ruleCount: null };
    const parsed = parseHookPresentation(
      await readJsonCapped(
        daemon,
        `/api/presentation?${presentationQuery(session.cwd, daemon, {
          host: session.host,
          sessionId: session.sessionId,
          onDemand: "true",
        })}`,
      ),
    );
    if (parsed === undefined || parsed.daemonPid !== daemon.state.pid) return { setUp: true, ruleCount: null };
    if (parsed.repositoryState !== "not-set-up") return { setUp: true, ruleCount: parsed.activeRuleCount ?? null };
    return parsed.accepted === false ? { setUp: false, accepted: false } : { setUp: false };
  } catch {
    return { setUp: true, ruleCount: null };
  }
}

export async function hookSessionStartNote(session: AdapterSession, answered: EventAnswerFacts): Promise<string> {
  const dashboard = await steerDashboardUrl(session.cwd, answered);
  const rules = answered.sessionNote ?? await fallbackSessionNoteRules(session);
  return sessionStartNote(dashboard, session.host, session.sessionId, rules);
}
