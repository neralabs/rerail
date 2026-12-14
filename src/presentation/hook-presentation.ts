import { realpath } from "node:fs/promises";
import { request as httpRequest } from "node:http";
import { join, resolve } from "node:path";
import type { AdapterDelivery, AdapterSession, EventAnswerFacts, RerailHost } from "../engine/adapter-contract.js";
import { REPOSITORY_START_STATES, type RepositoryStartState } from "../engine/catalog/repository-model.js";
import { ruleUrl, sessionStartNote } from "../engine/code-rule/rerail-steer.js";
import { conflictUrl } from "../engine/merge-assist/conflict-note.js";
import { PRESENTATION_PRESENCES } from "../engine/storage/presentation-presence.js";
import { defaultRerailHome } from "../engine/storage/rerail-home.js";
import {
  DAEMON_STATE_FILE,
  daemonAccessHeaders,
  readDaemonState,
  recordedDaemonStatusForEvent,
  type DaemonState,
} from "../runtime/daemon-control.js";

const READ_TIMEOUT_MS = 2_000;
const MAX_RESPONSE_BYTES = 1_048_576;
const FOOTER_DAEMON_HOSTS: readonly string[] = ["127.0.0.1", "[::1]", "localhost"];
const START_STATE_SET: ReadonlySet<string> = new Set(REPOSITORY_START_STATES);
const PRESENCE_SET: ReadonlySet<string> = new Set(PRESENTATION_PRESENCES);

function isBareOrigin({ username, password, pathname, search, hash }: URL): boolean {
  return [username, password, search, hash].every(part => part === "") && pathname === "/";
}

function isFooterDaemonOrigin(origin: URL, state: DaemonState): boolean {
  const transport = origin.protocol === "http:" || (origin.protocol === "https:" && state.tlsFingerprint256 !== undefined);
  return transport && FOOTER_DAEMON_HOSTS.includes(origin.hostname) && isBareOrigin(origin);
}

interface VerifiedDaemon {
  workspace: string;
  state: DaemonState;
  origin: URL;
}

async function verifyDaemon(cwd: string): Promise<VerifiedDaemon | undefined> {
  const workspace = await realpath(cwd);
  const state = await readDaemonState(join(defaultRerailHome(), DAEMON_STATE_FILE));
  if (state === undefined) return undefined;
  const origin = new URL(state.url);
  return isFooterDaemonOrigin(origin, state) ? { workspace, state, origin } : undefined;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function parseRepositoryStateBody(text: string): RepositoryStartState | null {
  const value: unknown = JSON.parse(text);
  if (!isRecord(value)) return null;
  if (typeof value.presence !== "string" || !PRESENCE_SET.has(value.presence)) return null;
  if (typeof value.repositoryState !== "string" || !START_STATE_SET.has(value.repositoryState)) return null;
  if (value.accepted !== undefined && value.accepted !== false) return null;
  if (value.scope !== undefined && value.scope !== null) {
    if (!isRecord(value.scope) || typeof value.scope.repositoryKey !== "string") return null;
    if (value.scope.checkoutPath !== null && typeof value.scope.checkoutPath !== "string") return null;
  }
  return value.repositoryState as RepositoryStartState;
}

function httpGetText(url: URL, headers: Record<string, string>, timeoutMs: number): Promise<{ status: number; text: string }> {
  return new Promise((resolvePromise, rejectPromise) => {
    const req = httpRequest(
      url,
      { method: "GET", headers, agent: false, timeout: timeoutMs },
      (res) => {
        const chunks: Buffer[] = [];
        let size = 0;
        res.on("data", (chunk: Buffer) => {
          size += chunk.byteLength;
          if (size > MAX_RESPONSE_BYTES) {
            req.destroy(new Error("Rerail response exceeds read budget"));
            return;
          }
          chunks.push(chunk);
        });
        res.on("error", rejectPromise);
        res.on("end", () => {
          resolvePromise({ status: res.statusCode ?? 0, text: Buffer.concat(chunks, size).toString("utf8") });
        });
      },
    );
    req.on("timeout", () => req.destroy(new Error("The Rerail daemon did not answer in time")));
    req.on("error", rejectPromise);
    req.end();
  });
}

/**
 * Lightweight hook-path check of whether Rerail is started in `cwd`'s repository, using `node:http` directly over
 * loopback HTTP so one-shot hooks avoid loading `zod` and `undici`. Falls back to `session-presentation.js` for pinned
 * HTTPS daemons.
 */
export async function readHookRepositoryState(cwd: string, host: RerailHost): Promise<RepositoryStartState | null> {
  try {
    const daemon = await verifyDaemon(cwd);
    if (daemon === undefined) return null;
    if (daemon.origin.protocol === "https:") {
      const { readRepositoryState } = await import("./session-presentation.js");
      return await readRepositoryState(cwd, host);
    }
    if (await recordedDaemonStatusForEvent(daemon.state) !== "alive") return null;
    const spelling = resolve(cwd);
    const spelt = process.platform === "win32" && spelling !== daemon.workspace && daemon.state.readsSpelling === true;
    const query = new URLSearchParams({ repository: daemon.workspace, host, ...(spelt ? { spelling } : {}) });
    const url = new URL(`/api/presentation?${query}`, daemon.origin);
    const { status, text } = await httpGetText(url, daemonAccessHeaders(daemon.state), READ_TIMEOUT_MS);
    if (status < 200 || status >= 300) return null;
    return parseRepositoryStateBody(text);
  } catch {
    return null;
  }
}

function holdsLink(delivery: AdapterDelivery): boolean {
  return delivery.rules.some(rule => rule.url !== undefined) || delivery.conflict?.url !== undefined;
}

function unlinked(delivery: AdapterDelivery): boolean {
  return delivery.rules.some(rule => rule.url === undefined) || (delivery.conflict !== undefined && delivery.conflict.url === undefined);
}

function linksAt<Delivery extends AdapterDelivery>(delivery: Delivery, origin: string): Delivery {
  const at = (url: string | undefined): string | undefined => (url !== undefined && URL.canParse(url) && new URL(url).origin === origin ? url : undefined);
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

/**
 * `deliveries` linked into the dashboard the daemon's answer named (`answered`), asking nothing: a hook links the steers
 * it holds for a later event with the answer that found them, so that event, whose own answer usually links nothing,
 * reads nothing after it.
 */
export function linkedByAnswer<Delivery extends AdapterDelivery>(deliveries: readonly Delivery[], answered: EventAnswerFacts): Delivery[] {
  const dashboard = answered.dashboard;
  if (dashboard === undefined || dashboard === null) return [...deliveries];
  return deliveries.map(delivery => linked(delivery, dashboard));
}

/**
 * Hook-path delivery linking without loading `session-presentation.js` or `zod` when deliveries are empty or already
 * answered by a current daemon; falls back lazily for older daemons that omit `answered.dashboard`.
 */
export async function linkHookDeliveries<Delivery extends AdapterDelivery>(
  deliveries: readonly Delivery[],
  cwd: string | undefined,
  answered: EventAnswerFacts = {},
): Promise<Delivery[]> {
  if (cwd === undefined || deliveries.length === 0) return deliveries.map(delivery => ({ ...delivery }));
  let current: readonly Delivery[] = deliveries;
  if (deliveries.some(holdsLink)) {
    const daemon = await verifyDaemon(cwd).catch(() => undefined);
    if (daemon !== undefined) current = deliveries.map(delivery => linksAt(delivery, daemon.origin.origin));
  }
  if (!current.some(unlinked)) return current.map(delivery => ({ ...delivery }));
  if (answered.dashboard !== undefined) {
    const dashboard = answered.dashboard ?? undefined;
    return dashboard === undefined ? current.map(delivery => ({ ...delivery })) : current.map(delivery => linked(delivery, dashboard));
  }
  const { linkDeliveries } = await import("./session-presentation.js");
  return await linkDeliveries(current, cwd, answered);
}

/**
 * Hook-path session-start note without loading `session-presentation.js` or `zod` when the daemon's answer carries
 * `dashboard` and `sessionNote`; falls back lazily for older daemons.
 */
export async function hookSessionStartNote(session: AdapterSession, answered: EventAnswerFacts): Promise<string> {
  if (answered.dashboard !== undefined && answered.sessionNote !== undefined) {
    return sessionStartNote(answered.dashboard ?? undefined, session.host, session.sessionId, answered.sessionNote);
  }
  const { presentedSessionStartNote } = await import("./session-presentation.js");
  return await presentedSessionStartNote(session, answered);
}
