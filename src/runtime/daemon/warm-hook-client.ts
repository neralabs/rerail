import { existsSync, lstatSync, readdirSync, readFileSync, realpathSync } from "node:fs";
import type { IncomingMessage } from "node:http";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import type {
  AdapterDelivery,
  AdapterEvent,
  ConflictNotice,
  EventAnswerFacts,
  RerailHost,
  SessionNoteRules,
  SteerRule,
} from "../../engine/adapter-contract.js";
import { STEER_STRATEGIES } from "../../engine/adapter-contract.js";
import { REPOSITORY_START_STATES, rerailRunsIn, type RepositoryStartState } from "../../engine/catalog/repository-model.js";
import { RULE_MODES } from "../../engine/catalog/rule-mode.js";
import { bundledModelPath, PACKAGE_ROOT } from "../../engine/package-root.js";
import { PRESENTATION_PRESENCES } from "../../engine/storage/presentation-presence.js";
import { DAEMON_STATE_FILE, defaultRerailHome, RERAIL_DATABASE_FILE } from "../../engine/storage/rerail-home.js";

const warmRequire = createRequire(import.meta.url);
let httpModule: typeof import("node:http") | undefined;
function nodeHttp(): typeof import("node:http") {
  return (httpModule ??= warmRequire("node:http") as typeof import("node:http"));
}

const DAEMON_ACCESS_HEADER = "x-rerail-access";
const EVENT_ANSWER_HEADER = "x-rerail-event-answer";
const EVENT_ANSWER_WITH_UNACCEPTED_NOTE = 3;
const EVENTS_PATH = "/events";
const UNTAKEN_EVENTS_DIR = "untaken-events";
const READ_TIMEOUT_MS = 2_000;
const ENGINE_WAIT_MS = 30_000;
const MAX_RESPONSE_BYTES = 1_048_576;
const FOOTER_DAEMON_HOSTS: ReadonlySet<string> = new Set(["127.0.0.1", "[::1]", "localhost"]);
const PRESENCE_SET: ReadonlySet<string> = new Set(PRESENTATION_PRESENCES);
const START_STATE_SET: ReadonlySet<string> = new Set(REPOSITORY_START_STATES);
const RULE_MODE_SET: ReadonlySet<string> = new Set(RULE_MODES);
const MECHANISM_SET: ReadonlySet<string> = new Set(["observe", "native-queue", "additional-context", "deferred-context"]);
const STEER_STRATEGY_SET: ReadonlySet<string> = new Set(STEER_STRATEGIES);
const REDIRECT_STATUSES: ReadonlySet<number> = new Set([301, 302, 303, 307, 308]);
const SEMVER = /^\s*v?(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*)(?:\.(?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*))*))?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?\s*$/u;

export interface WarmDaemonState {
  readonly pid: number;
  readonly url: string;
  readonly origin: URL;
  readonly version: string;
  readonly kernelSocketPath: string;
  readonly packageRoot: string;
  readonly accessToken?: string | undefined;
}

export interface WarmEventConfiguration {
  readonly storageRoot: string;
  readonly modelPath: string;
  readonly databasePath: string;
  readonly workspaceRoot: string;
}

export interface WarmEventAnswer {
  readonly eventId: string;
  readonly deliveries: AdapterDelivery[];
  readonly facts: EventAnswerFacts;
}

export type WarmDaemonCheck =
  | { readonly status: "ready"; readonly daemon: WarmDaemonState; readonly workspace: string }
  | { readonly status: "stopped" }
  | { readonly status: "fallback" };

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function predatesProofVersion(version: string): boolean {
  const match = SEMVER.exec(version);
  if (match === null) return false;
  const major = Number(match[1]);
  const minor = Number(match[2]);
  const patch = Number(match[3]);
  if (major !== 0) return false;
  if (minor !== 1) return minor < 1;
  if (patch !== 5) return patch < 5;
  return match[4] !== undefined;
}

function isBareLoopbackHttp(origin: URL): boolean {
  return (
    origin.protocol === "http:"
    && FOOTER_DAEMON_HOSTS.has(origin.hostname)
    && origin.username === ""
    && origin.password === ""
    && origin.pathname === "/"
    && origin.search === ""
    && origin.hash === ""
  );
}

function samePhysicalFolder(a: string, b: string): boolean {
  try {
    return realpathSync(a) === realpathSync(b);
  } catch {
    return resolve(a) === resolve(b);
  }
}

function pidAlivePosix(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    return (error as NodeJS.ErrnoException).code === "EPERM";
  }
}

function hasPendingUntakenFiles(home: string): boolean {
  try {
    const entries = readdirSync(join(home, UNTAKEN_EVENTS_DIR));
    return entries.some(name => name.endsWith(".json"));
  } catch (error) {
    return (error as NodeJS.ErrnoException).code !== "ENOENT";
  }
}

function parseWarmDaemonState(text: string): WarmDaemonState | undefined {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    return undefined;
  }
  if (!isRecord(raw)) return undefined;
  if (
    typeof raw.pid !== "number"
    || !Number.isInteger(raw.pid)
    || raw.pid <= 0
    || typeof raw.url !== "string"
    || typeof raw.version !== "string"
    || typeof raw.kernelSocketPath !== "string"
    || raw.kernelSocketPath === ""
    || typeof raw.packageRoot !== "string"
    || raw.packageRoot === ""
  ) {
    return undefined;
  }
  if (raw.accessToken !== undefined && typeof raw.accessToken !== "string") return undefined;
  let origin: URL;
  try {
    origin = new URL(raw.url);
  } catch {
    return undefined;
  }
  if (!isBareLoopbackHttp(origin)) return undefined;
  return {
    pid: raw.pid,
    url: raw.url,
    origin,
    version: raw.version,
    kernelSocketPath: raw.kernelSocketPath,
    packageRoot: raw.packageRoot,
    accessToken: raw.accessToken,
  };
}

async function readIncomingCapped(response: IncomingMessage, maxBytes: number): Promise<string> {
  return await new Promise((resolveText, reject) => {
    const chunks: Buffer[] = [];
    let size = 0;
    response.on("data", (chunk: Buffer) => {
      size += chunk.length;
      if (size > maxBytes) {
        response.destroy(new Error("Daemon response exceeds read budget"));
        return;
      }
      chunks.push(chunk);
    });
    response.once("error", reject);
    response.once("end", () => resolveText(Buffer.concat(chunks, size).toString("utf8")));
  });
}

async function httpGetJson(
  url: URL,
  accessToken: string | undefined,
  timeoutMs: number,
): Promise<{ status: number; json: unknown } | undefined> {
  const { promise, resolve: settle } = Promise.withResolvers<{ status: number; json: unknown } | undefined>();
  const headers: Record<string, string> = accessToken === undefined ? {} : { [DAEMON_ACCESS_HEADER]: accessToken };
  const req = nodeHttp().request(url, { method: "GET", headers, agent: false }, (response) => {
    const status = response.statusCode ?? 0;
    if (REDIRECT_STATUSES.has(status) || status !== 200) {
      response.resume();
      settle(undefined);
      return;
    }
    void readIncomingCapped(response, MAX_RESPONSE_BYTES).then(
      text => {
        try {
          settle({ status, json: JSON.parse(text) as unknown });
        } catch {
          settle(undefined);
        }
      },
      () => settle(undefined),
    );
  });
  const timer = setTimeout(() => {
    req.destroy(new Error("Daemon request timed out"));
    settle(undefined);
  }, timeoutMs);
  timer.unref();
  req.once("error", () => settle(undefined));
  req.end();
  try {
    return await promise;
  } finally {
    clearTimeout(timer);
  }
}

function parsePresentationState(raw: unknown): RepositoryStartState | undefined {
  if (!isRecord(raw)) return undefined;
  if (typeof raw.presence !== "string" || !PRESENCE_SET.has(raw.presence)) return undefined;
  if (typeof raw.repositoryState !== "string" || !START_STATE_SET.has(raw.repositoryState)) return undefined;
  if (raw.accepted !== undefined && raw.accepted !== false) return undefined;
  return raw.repositoryState as RepositoryStartState;
}

/**
 * Verifies a warm, live loopback HTTP daemon for a POSIX hook without loading `daemon-control.ts`:
 * checks no untaken/upgrade state, reads `daemon.json`, verifies package root, release >= 0.1.5, live pid,
 * `GET /api/presentation` (returning `stopped` without calling `/healthz` when stopped), and `GET /healthz`
 * matching `pid === state.pid`. Any mismatch or error returns `fallback` so the full path handles it.
 */
export async function verifyWarmDaemonForHook(
  host: RerailHost,
  workspace: string,
  options: { env?: NodeJS.ProcessEnv; platform?: NodeJS.Platform; packageRoot?: string } = {},
): Promise<WarmDaemonCheck> {
  const platform = options.platform ?? process.platform;
  if (platform === "win32") return { status: "fallback" };
  const home = defaultRerailHome(options.env ?? process.env);
  const state = warmState(home, workspace, options.packageRoot ?? PACKAGE_ROOT);
  if (!state) return { status: "fallback" };
  return await verifyWarmAnswer(host, state.daemon, state.realWorkspace);
}

function warmState(home: string, workspace: string, packageRoot: string) {
  if (existsSync(`${join(home, RERAIL_DATABASE_FILE)}.upgrading`) || hasPendingUntakenFiles(home)) return undefined;
  try {
    const daemon = parseWarmDaemonState(readFileSync(join(home, DAEMON_STATE_FILE), "utf8"));
    if (!daemon || !currentDaemon(daemon, packageRoot)) return undefined;
    return { daemon, realWorkspace: realpathSync(workspace) };
  } catch {
    return undefined;
  }
}

function currentDaemon(daemon: WarmDaemonState, expectedRoot: string): boolean {
  return !predatesProofVersion(daemon.version) && samePhysicalFolder(daemon.packageRoot, expectedRoot) && pidAlivePosix(daemon.pid);
}

async function verifyWarmAnswer(host: RerailHost, daemon: WarmDaemonState, realWorkspace: string): Promise<WarmDaemonCheck> {
  const presUrl = new URL(`/api/presentation?${new URLSearchParams({ repository: realWorkspace, host })}`, daemon.origin);
  const [pres, health] = await Promise.all([
    httpGetJson(presUrl, daemon.accessToken, READ_TIMEOUT_MS),
    httpGetJson(new URL("/healthz", daemon.origin), daemon.accessToken, READ_TIMEOUT_MS),
  ]);
  const repoState = pres === undefined ? undefined : parsePresentationState(pres.json);
  if (repoState === undefined) return { status: "fallback" };
  if (!rerailRunsIn(repoState)) return { status: "stopped" };

  if (!healthy(health?.json, daemon.pid)) return { status: "fallback" };
  return { status: "ready", daemon, workspace: realWorkspace };
}

function healthy(answer: unknown, pid: number): boolean {
  return isRecord(answer) && answer.status === "ok" && answer.pid === pid;
}

function assertAllowedKeys(obj: Record<string, unknown>, allowed: ReadonlySet<string>, label: string): void {
  for (const key of Object.keys(obj)) {
    if (!allowed.has(key)) throw new Error(`Unexpected key "${key}" in ${label}`);
  }
}

function nonEmptyString(value: unknown, label: string): string {
  if (typeof value !== "string" || value.length === 0) throw new Error(`Invalid ${label}`);
  return value;
}

function stringArray(value: unknown, label: string): string[] {
  if (!Array.isArray(value) || !value.every(item => typeof item === "string")) throw new Error(`Invalid ${label}`);
  return value as string[];
}

const STEER_RULE_KEYS: ReadonlySet<string> = new Set(["id", "title", "state", "origin", "url"]);
const CONFLICT_KEYS: ReadonlySet<string> = new Set(["id", "text", "url"]);
const DELIVERY_KEYS: ReadonlySet<string> = new Set([
  "sessionId", "agentId", "requested", "mechanism", "content", "ruleIds", "rules", "strategy", "toolCallId", "rewound", "conflict",
]);
const SESSION_NOTE_SET_UP_KEYS: ReadonlySet<string> = new Set(["setUp", "ruleCount"]);
const SESSION_NOTE_NOT_SET_UP_KEYS: ReadonlySet<string> = new Set(["setUp", "accepted"]);
const SUCCESS_KEYS: ReadonlySet<string> = new Set(["eventId", "deliveries", "dashboard", "sessionNote"]);

function parseSteerRule(value: unknown): SteerRule {
  if (!isRecord(value)) throw new Error("Invalid steer rule");
  assertAllowedKeys(value, STEER_RULE_KEYS, "steer rule");
  const id = nonEmptyString(value.id, "steer rule id");
  if (value.state !== "steered" && value.state !== "logged") throw new Error("Invalid steer rule state");
  if (value.title !== undefined && typeof value.title !== "string") throw new Error("Invalid steer rule title");
  if (value.origin !== undefined && typeof value.origin !== "string") throw new Error("Invalid steer rule origin");
  if (value.url !== undefined && typeof value.url !== "string") throw new Error("Invalid steer rule url");
  return {
    id,
    state: value.state,
    ...(value.title === undefined ? {} : { title: value.title }),
    ...(value.origin === undefined ? {} : { origin: value.origin }),
    ...(value.url === undefined ? {} : { url: value.url }),
  };
}

function parseConflict(value: unknown): ConflictNotice {
  if (!isRecord(value)) throw new Error("Invalid conflict notice");
  assertAllowedKeys(value, CONFLICT_KEYS, "conflict notice");
  const id = nonEmptyString(value.id, "conflict id");
  if (typeof value.text !== "string") throw new Error("Invalid conflict text");
  if (value.url !== undefined && typeof value.url !== "string") throw new Error("Invalid conflict url");
  return { id, text: value.text, ...(value.url === undefined ? {} : { url: value.url }) };
}

function parseDelivery(value: unknown): AdapterDelivery {
  if (!isRecord(value)) throw new Error("Invalid delivery");
  assertAllowedKeys(value, DELIVERY_KEYS, "delivery");
  const sessionId = nonEmptyString(value.sessionId, "delivery.sessionId");
  if (typeof value.requested !== "string" || !RULE_MODE_SET.has(value.requested)) throw new Error("Invalid delivery.requested");
  if (typeof value.mechanism !== "string" || !MECHANISM_SET.has(value.mechanism)) throw new Error("Invalid delivery.mechanism");
  if (typeof value.content !== "string") throw new Error("Invalid delivery.content");
  const ruleIds = stringArray(value.ruleIds, "delivery.ruleIds");
  let rules: SteerRule[];
  if (value.rules === undefined) {
    rules = [];
  } else {
    if (!Array.isArray(value.rules)) throw new Error("Invalid delivery.rules");
    rules = value.rules.map(parseSteerRule);
  }
  const delivery: AdapterDelivery = {
    sessionId,
    requested: value.requested as AdapterDelivery["requested"],
    mechanism: value.mechanism as AdapterDelivery["mechanism"],
    content: value.content,
    ruleIds,
    rules,
  };
  if ("agentId" in value) delivery.agentId = nonEmptyString(value.agentId, "delivery.agentId");
  if ("strategy" in value) {
    if (typeof value.strategy !== "string" || !STEER_STRATEGY_SET.has(value.strategy)) throw new Error("Invalid delivery.strategy");
    delivery.strategy = value.strategy as NonNullable<AdapterDelivery["strategy"]>;
  }
  if ("toolCallId" in value) delivery.toolCallId = nonEmptyString(value.toolCallId, "delivery.toolCallId");
  if ("rewound" in value) delivery.rewound = stringArray(value.rewound, "delivery.rewound");
  if ("conflict" in value) delivery.conflict = parseConflict(value.conflict);
  return delivery;
}

function parseSessionNote(value: unknown): SessionNoteRules {
  if (!isRecord(value) || typeof value.setUp !== "boolean") throw new Error("Invalid sessionNote");
  if (value.setUp) {
    assertAllowedKeys(value, SESSION_NOTE_SET_UP_KEYS, "sessionNote");
    const count = value.ruleCount;
    if (count !== null && (typeof count !== "number" || !Number.isInteger(count) || count < 0)) {
      throw new Error("Invalid sessionNote.ruleCount");
    }
    return { setUp: true, ruleCount: count };
  }
  assertAllowedKeys(value, SESSION_NOTE_NOT_SET_UP_KEYS, "sessionNote");
  if ("accepted" in value) {
    if (value.accepted !== false) throw new Error("Invalid sessionNote.accepted");
    return { setUp: false, accepted: false };
  }
  return { setUp: false };
}

function decodeWarmResult(text: string, expectedEventId: string): WarmEventAnswer {
  const raw: unknown = JSON.parse(text);
  if (!isRecord(raw)) throw new Error("Invalid event result frame");
  assertAllowedKeys(raw, SUCCESS_KEYS, "event result frame");
  const eventId = nonEmptyString(raw.eventId, "eventId");
  if (eventId !== expectedEventId) throw new Error("Kernel response event identity mismatch");
  if (!Array.isArray(raw.deliveries)) throw new Error("Invalid deliveries");
  const deliveries = raw.deliveries.map(parseDelivery);
  let dashboard: string | null | undefined;
  if ("dashboard" in raw) {
    if (raw.dashboard !== null && typeof raw.dashboard !== "string") throw new Error("Invalid dashboard");
    dashboard = raw.dashboard;
  }
  const sessionNote = "sessionNote" in raw ? parseSessionNote(raw.sessionNote) : undefined;
  const facts: EventAnswerFacts = {
    ...(dashboard === undefined ? {} : { dashboard }),
    ...(sessionNote === undefined ? {} : { sessionNote }),
  };
  return { eventId, deliveries, facts };
}

/** Sends one event to a verified warm Unix-socket engine without keeping a keep-alive agent open. */
export async function warmPostEvent(
  daemon: WarmDaemonState,
  event: AdapterEvent,
  configuration: WarmEventConfiguration,
): Promise<WarmEventAnswer> {
  const body = JSON.stringify({ event, configuration });
  if (Buffer.byteLength(body) > MAX_RESPONSE_BYTES) throw new RangeError("Kernel event exceeds frame limit");
  const { promise, resolve: settle, reject } = Promise.withResolvers<{ status: number; text: string }>();
  const req = nodeHttp().request(
    {
      socketPath: daemon.kernelSocketPath,
      method: "POST",
      path: EVENTS_PATH,
      agent: false,
      headers: {
        "content-type": "application/json",
        "content-length": Buffer.byteLength(body),
        [EVENT_ANSWER_HEADER]: String(EVENT_ANSWER_WITH_UNACCEPTED_NOTE),
        ...(daemon.accessToken === undefined ? {} : { [DAEMON_ACCESS_HEADER]: daemon.accessToken }),
      },
    },
    (response) => {
      const chunks: Buffer[] = [];
      response.on("data", (chunk: Buffer) => chunks.push(chunk));
      response.once("error", reject);
      response.once("end", () => settle({ status: response.statusCode ?? 0, text: Buffer.concat(chunks).toString("utf8") }));
    },
  );
  req.setTimeout(ENGINE_WAIT_MS, () => req.destroy(new Error("Kernel request timed out")));
  req.once("error", reject);
  req.end(body);
  const { status, text } = await promise;
  if (status !== 200) throw new Error(`Kernel request failed (${status}): ${text}`);
  return decodeWarmResult(text, event.eventId);
}

/** Resolves storageRoot, modelPath and databasePath identically to `resolveSessionPaths` without importing `node:crypto`. */
export function warmSessionConfiguration(
  workspace: string,
  env: NodeJS.ProcessEnv = process.env,
  given: { storageRoot?: string | undefined; modelPath?: string | undefined } = {},
): WarmEventConfiguration {
  const pick = (explicit: string | undefined, envVal: string | undefined): string | undefined => {
    if (explicit !== undefined && explicit !== "") return explicit;
    return envVal === undefined || envVal === "" ? undefined : envVal;
  };
  const storageRaw = pick(given.storageRoot, env.RERAIL_STORAGE_ROOT);
  const modelRaw = pick(given.modelPath, env.RERAIL_MODEL_PATH);
  const storageRoot = storageRaw === undefined ? join(resolve(workspace), ".rerail", "sessions") : resolve(workspace, storageRaw);
  const modelPath = modelRaw === undefined ? bundledModelPath() : resolve(workspace, modelRaw);
  const databasePath = join(defaultRerailHome(env), RERAIL_DATABASE_FILE);
  return { storageRoot, modelPath, databasePath, workspaceRoot: workspace };
}

/** True only when a host's pending or locks folder already exists (skipping SHA-256 hashing when neither exists). */
export function sessionFoldersExist(storageRoot: string, host: "claude-code" | "codex" | "cursor"): boolean {
  return (
    lstatSync(join(storageRoot, `${host}-pending`), { throwIfNoEntry: false }) !== undefined
    || lstatSync(join(storageRoot, `${host}-locks`), { throwIfNoEntry: false }) !== undefined
  );
}
