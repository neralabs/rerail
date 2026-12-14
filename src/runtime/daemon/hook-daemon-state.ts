import { readFileSync } from "node:fs";
import { readFile, realpath } from "node:fs/promises";
import { isAbsolute, join, resolve } from "node:path";
import { PACKAGE_ROOT } from "../../engine/package-root.js";
import { processState } from "../../engine/node/process-state.js";
import { untakenFor } from "../../engine/storage/hook-records/untaken-check.js";
import { DAEMON_STATE_FILE, defaultRerailHome } from "../../engine/storage/rerail-home.js";
import { PROBE_TIMEOUT_MS } from "./daemon-waits.js";
import { httpRequestOverNet } from "./http-over-net.js";
import type { HookDaemon } from "../daemon-control.js";

/** What `rerail status` and the launcher need to find a running daemon. */
export interface DaemonState {
  pid: number;
  host: string;
  port: number;
  url: string;
  version: string;
  /** The Rerail database: rules and every repository's history. */
  databasePath: string;
  /** Local IPC endpoint used by host adapters: a Unix socket or Windows named pipe. */
  kernelSocketPath: string;
  /**
   * `bundled` serves the packaged page from `dist/ui`; `dev` is a daemon started with `--dev`
   * (or `RERAIL_DEV=1`), serving the committed `ui/` source, or one embedded without any page.
   */
  ui: "bundled" | "dev";
  startedAt: number;
  /**
   * The package the daemon was launched from; `rerail setup`, and `rerail install --refresh`, which every update ends
   * with, restart a daemon whose root is no longer `current`.
   */
  packageRoot: string;
  workspaceRoot?: string;
  /** Same-user capability for normal native sessions; never exposed by health/API responses. */
  nativeToken?: string;
  /**
   * The capability every request must carry, minted on every start, so one a process captured stops working once the
   * daemon that minted it stops; a loopback daemon also writes it to the home's access-token file. Absent only in a
   * state file an older daemon wrote. Never exposed by health/API responses.
   */
  accessToken?: string;
  /**
   * The port this daemon's start tried first, where dashboard links and open tabs point, when another process held it
   * and the daemon listens on `port` instead: that process now receives what an open tab sends to the old port.
   * Absent when the daemon listens where it tried first, or its start asked for any free port or a port of its own.
   */
  portTaken?: number;
  /**
   * The SHA-256 fingerprint (`AA:BB:…`, as `X509Certificate.fingerprint256` writes it) of the certificate a daemon
   * started with `--tls-cert` presents; present exactly when `url` is `https:`.
   */
  tlsFingerprint256?: string;
  /**
   * Why a daemon started with a TLS key serves this computer alone, over plain http on loopback.
   */
  remoteRefused?: string;
  /**
   * The id of the home's untaken folder (`untakenFolderId`) the daemon watches, taking each event hooks leave there as
   * soon as its event loop runs.
   */
  untakenFolder?: string;
  /**
   * True where the daemon's `GET /api/presentation` takes `spelling`, the folder as a Windows host spelt it.
   */
  readsSpelling?: boolean;
}

/** Header a Rerail process, and the dashboard page, send the daemon's {@link DaemonState.accessToken} in. */
export const DAEMON_ACCESS_HEADER = "x-rerail-access";

/** The headers that admit a request to the daemon `state` records: its access capability, when it has one. */
export function daemonAccessHeaders(state: Pick<DaemonState, "accessToken">): Record<string, string> {
  return state.accessToken === undefined ? {} : { [DAEMON_ACCESS_HEADER]: state.accessToken };
}

/** Where a hook sends events: the daemon's engine socket and the capability that socket requires. */
export interface EngineEndpoint {
  socketPath: string;
  accessToken?: string;
  /**
   * How long, in ms, the engine took to answer a proof asked before the event on Windows.
   */
  proofTookMs?: number;
}

export function engineEndpointOf(state: Pick<DaemonState, "kernelSocketPath" | "accessToken">): EngineEndpoint {
  return state.accessToken === undefined ? { socketPath: state.kernelSocketPath } : { socketPath: state.kernelSocketPath, accessToken: state.accessToken };
}

/**
 * How long a hook waits for the engine to answer: the event's own request (`ingestEngineEvent`), a proof asked first
 * on Windows included.
 */
export const ENGINE_ANSWER_WAIT_MS = 30_000;

/**
 * What a reader of a state file may make of the daemon it records: it may be this user's and be sent the capability
 * (`alive`), it cannot be (`gone`), or its engine said nothing to the proof in time (`silent`).
 */
export type RecordedDaemon = "alive" | "gone" | "silent";

/** The longest Unix socket path, in bytes, where macOS allows bind. */
export const MAX_MACOS_UNIX_SOCKET_PATH_BYTES = 103;

const MAX_UNIX_SOCKET_PATH_BYTES: Partial<Record<NodeJS.Platform, number>> = { darwin: MAX_MACOS_UNIX_SOCKET_PATH_BYTES };
const PIPE_PREFIX = String.raw`\\.\pipe` + "\\";
const LOCKS_DIR = "locks";
const HOLDER_FILE = "daemon.json";
const LOOPBACK_HOSTS: ReadonlySet<string> = new Set(["127.0.0.1", "[::1]", "localhost"]);
const MAX_HEALTH_BYTES = 64 * 1024;

const isString = (value: unknown): boolean => typeof value === "string";
const isOptionalString = (value: unknown): boolean => value === undefined || typeof value === "string";
const isPositiveFinite = (value: unknown): value is number => typeof value === "number" && Number.isFinite(value) && value > 0;

/** The check each field of daemon.json passes; `kernelSocketPath` is checked for the platform (`isDaemonState`). */
const DAEMON_STATE_FIELDS: Readonly<Record<string, (value: unknown) => boolean>> = {
  pid: value => isPositiveFinite(value) && Number.isInteger(value),
  url: isString,
  host: isString,
  port: Number.isInteger,
  version: isString,
  ui: value => value === "bundled" || value === "dev",
  nativeToken: isOptionalString,
  accessToken: isOptionalString,
  portTaken: value => value === undefined || Number.isInteger(value),
  tlsFingerprint256: isOptionalString,
  remoteRefused: isOptionalString,
  startedAt: isPositiveFinite,
  packageRoot: isString,
  workspaceRoot: isOptionalString,
};

function hasDaemonStateFields(value: unknown): value is Record<string, unknown> {
  if (typeof value !== "object" || value === null) return false;
  const record = value as Record<string, unknown>;
  return Object.entries(DAEMON_STATE_FIELDS).every(([field, check]) => check(record[field]));
}

function isSinglePipePath(path: string): boolean {
  if (!path.startsWith(PIPE_PREFIX)) return false;
  const name = path.slice(PIPE_PREFIX.length);
  return name.length > 0 && !name.includes("\\");
}

export function isUsableEngineSocketPath(
  value: unknown,
  platform: NodeJS.Platform = process.platform,
): value is string {
  if (typeof value !== "string" || value.length <= 1 || value.includes("\0")) return false;
  if (platform === "win32") return isSinglePipePath(value);
  return isAbsolute(value) && Buffer.byteLength(value) <= (MAX_UNIX_SOCKET_PATH_BYTES[platform] ?? Number.POSITIVE_INFINITY);
}

function isDaemonState(value: unknown, platform: NodeJS.Platform): value is DaemonState {
  return hasDaemonStateFields(value) && isUsableEngineSocketPath(value.kernelSocketPath, platform);
}

export async function readDaemonState(stateFile: string, platform: NodeJS.Platform = process.platform): Promise<DaemonState | undefined> {
  let text: string;
  try {
    text = await readFile(stateFile, "utf8");
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined;
    throw error;
  }
  try {
    const value: unknown = JSON.parse(text);
    return isDaemonState(value, platform) ? value : undefined;
  } catch {
    return undefined;
  }
}

/**
 * `RERAIL_AUTOSTART=0` or `RERAIL_AUTOSTART=false`: the person runs the daemon themselves, and neither a hook, a
 * session's start nor set-up starts one.
 */
export function autostartOff(env: NodeJS.ProcessEnv = process.env): boolean {
  return env.RERAIL_AUTOSTART === "0" || env.RERAIL_AUTOSTART === "false";
}

/** No daemon is running, and `RERAIL_AUTOSTART` (`0` or `false`) kept the caller from starting one. */
export class AutostartOffError extends Error {
  override readonly name = "AutostartOffError";
}

/** A daemon runs that the caller may not send events to, and `RERAIL_AUTOSTART` kept the caller from replacing it. */
export class OtherDaemonKeptError extends Error {
  override readonly name = "OtherDaemonKeptError";
}

/** What `rerail status`, and a session's start (`answerAutostartOff`), say when no daemon runs. */
export function daemonNotRunningMessage(env: NodeJS.ProcessEnv = process.env): string {
  return autostartOff(env)
    ? `The Rerail daemon is not running, and RERAIL_AUTOSTART=${env.RERAIL_AUTOSTART} keeps hooks from starting it, so nothing is recorded until it runs. Start it with rerail daemon start.`
    : "The Rerail daemon is not running. Start it with rerail daemon start.";
}

/** What a session's start says (`answerAutostartOff`) when `RERAIL_AUTOSTART` kept it from replacing another daemon. */
export function otherDaemonKeptMessage(env: NodeJS.ProcessEnv = process.env): string {
  return `The running Rerail daemon is from another Rerail package or an earlier release, and RERAIL_AUTOSTART=${env.RERAIL_AUTOSTART} keeps hooks from replacing it, so nothing is recorded until a daemon from the active package runs. Run rerail daemon stop, then rerail daemon start.`;
}

/** What a session's start tells the person when `RERAIL_AUTOSTART` kept the caller from a daemon it may use. */
export function autostartOffLine(error: unknown): string | undefined {
  if (error instanceof AutostartOffError) return daemonNotRunningMessage();
  return error instanceof OtherDaemonKeptError ? otherDaemonKeptMessage() : undefined;
}

/**
 * Per-hook-invocation cache so `hookRerailStarted` and `runHostHook` do not re-read `daemon.json` or re-scan
 * `untaken-events` within a single one-shot hook run.
 */
export interface HookDaemonCache {
  readonly home: string;
  stateRead?: Promise<DaemonState | undefined> | undefined;
  untakenChecked?: Promise<DaemonState | undefined> | undefined;
}

export function createHookDaemonCache(home = defaultRerailHome()): HookDaemonCache {
  return { home };
}

export async function cachedDaemonState(cache?: HookDaemonCache): Promise<DaemonState | undefined> {
  const home = cache?.home ?? defaultRerailHome();
  if (cache !== undefined && cache.home === home) {
    cache.stateRead ??= readDaemonState(join(home, DAEMON_STATE_FILE)).catch(() => undefined);
    return await cache.stateRead;
  }
  return await readDaemonState(join(home, DAEMON_STATE_FILE)).catch(() => undefined);
}

/**
 * Lightweight hook-path liveness check for `state`: on POSIX with a signalable live pid, returns `"alive"` without
 * importing `daemon-control.ts` or native modules; delegates on Windows or `EPERM` (sandboxed macOS).
 */
export async function hookRecordedDaemonStatus(state: DaemonState): Promise<RecordedDaemon> {
  if (process.platform !== "win32") {
    const pidState = processState(state.pid);
    if (pidState === "gone") return "gone";
    if (pidState === "running") return "alive";
  }
  const { recordedDaemonStatusForEvent } = await import("../daemon-control.js");
  return await recordedDaemonStatusForEvent(state);
}

/**
 * Lightweight hook-path untaken check: returns `undefined` without loading `daemon-control.ts` whenever no untaken
 * event is waiting for the recorded daemon in its watched folder. Delegates when an untaken event exists.
 */
export async function hookDaemonLeftEventUntaken(cache?: HookDaemonCache): Promise<DaemonState | undefined> {
  if (cache !== undefined && cache.untakenChecked !== undefined) return await cache.untakenChecked;
  const check = (async (): Promise<DaemonState | undefined> => {
    const home = cache?.home ?? defaultRerailHome();
    const state = await cachedDaemonState(cache);
    if (state?.untakenFolder === undefined || !untakenFor(home, state.pid, state.untakenFolder)) return undefined;
    const { daemonLeftEventUntaken } = await import("../daemon-control.js");
    return await daemonLeftEventUntaken();
  })();
  if (cache !== undefined) cache.untakenChecked = check;
  return await check;
}

/**
 * Lightweight hook-path check for a daemon upgrading the database in its start: reads only the small lock holder
 * record and returns `undefined` immediately unless it reports `starting: true`.
 */
export async function hookDaemonUpgrading(home: string): Promise<Pick<DaemonState, "pid"> | undefined> {
  let starting = false;
  try {
    const record = JSON.parse(readFileSync(join(home, LOCKS_DIR, HOLDER_FILE), "utf8")) as { starting?: unknown };
    starting = record?.starting === true;
  } catch {
    return undefined;
  }
  if (!starting) return undefined;
  const { daemonUpgrading } = await import("../daemon-control.js");
  return daemonUpgrading(home);
}

/**
 * Lightweight hook-path endpoint resolution for a named socket (`RERAIL_ENGINE_SOCKET`): avoids importing
 * `daemon-control.ts` on POSIX while keeping full named-pipe verification on Windows.
 */
export async function hookEngineEndpointAt(
  socketPath: string,
  deadline?: number,
  cache?: HookDaemonCache,
): Promise<EngineEndpoint> {
  if (process.platform === "win32") {
    const { engineEndpointAt } = await import("../daemon-control.js");
    return await engineEndpointAt(socketPath, deadline);
  }
  const state = await cachedDaemonState(cache);
  return state !== undefined && resolve(state.kernelSocketPath) === resolve(socketPath)
    ? engineEndpointOf(state)
    : { socketPath };
}

/**
 * Lightweight hook-path lookup for a warm running daemon on POSIX when no socket is named outright: avoids loading
 * `daemon-control.ts` when `daemon.json` names a live loopback HTTP daemon of this package answering `/healthz`.
 * Falls back to `runningDaemonEngineEndpoint` for Windows, HTTPS, unresponsive, absent, or other-package daemons.
 */
export async function hookRunningDaemonEndpoint(
  deadline?: number,
  cache?: HookDaemonCache,
): Promise<HookDaemon> {
  if (process.platform !== "win32") {
    const state = await cachedDaemonState(cache);
    if (state !== undefined && processState(state.pid) === "running") {
      try {
        const origin = new URL(state.url);
        if (origin.protocol === "http:" && LOOPBACK_HOSTS.has(origin.hostname)) {
          const host = origin.hostname.startsWith("[") && origin.hostname.endsWith("]")
            ? origin.hostname.slice(1, -1)
            : origin.hostname;
          const port = origin.port === "" ? 80 : Number(origin.port);
          const remaining = deadline === undefined ? PROBE_TIMEOUT_MS : Math.max(1, Math.min(PROBE_TIMEOUT_MS, deadline - Date.now()));
          const response = await httpRequestOverNet({
            target: { host, port },
            method: "GET",
            path: "/healthz",
            headers: daemonAccessHeaders(state),
            timeoutMs: remaining,
            timeoutMessage: "The Rerail daemon did not answer in time",
            maxBytes: MAX_HEALTH_BYTES,
          });
          if (response.status >= 200 && response.status < 300) {
            const health = JSON.parse(response.body.toString("utf8")) as { status?: unknown; pid?: unknown };
            if (health.status === "ok" && health.pid === state.pid) {
              const [runningRoot, expectedRoot] = await Promise.all([
                realpath(state.packageRoot).catch(() => resolve(state.packageRoot)),
                realpath(PACKAGE_ROOT).catch(() => resolve(PACKAGE_ROOT)),
              ]);
              if (runningRoot === expectedRoot) {
                return { status: "running", endpoint: engineEndpointOf(state) };
              }
            }
          }
        }
      } catch {
        // Fall through to full daemon-control lookup for busy/unresponsive/restarting handling.
      }
    }
  }
  const { runningDaemonEngineEndpoint } = await import("../daemon-control.js");
  return await runningDaemonEngineEndpoint(deadline);
}
