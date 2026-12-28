import { createPrivateKey, randomBytes, X509Certificate } from "node:crypto";
import { constants, createReadStream, existsSync, realpathSync } from "node:fs";
import { open, readFile, stat, rm, type FileHandle } from "node:fs/promises";
import { createServer, type RequestListener, type Server as HttpServer } from "node:http";
import { createServer as createHttpsServer } from "node:https";
import { createSecureContext } from "node:tls";
import type { AddressInfo, Server as NetServer, Socket } from "node:net";
import { basename, dirname, extname, join, normalize, resolve, sep } from "node:path";
import { tmpdir, userInfo } from "node:os";
import { Readable } from "node:stream";
import { fileURLToPath } from "node:url";
import { PACKAGE_ROOT } from "../engine/package-root.js";
import { spawn } from "../engine/child-process.js";
import { nodeForChildren } from "../engine/node/node-path.js";
import { replaceFile } from "../engine/file-replace.js";
import { gitStartCounts, prepareDaemonGit } from "../engine/git.js";
import { stopAskingSubmodules } from "../engine/catalog/checkouts/declared-submodules.js";
import type { CodingAgentState } from "../engine/adapter-contract.js";
import {
  DAEMON_ACCESS_CODE_PATH, DAEMON_ACCESS_TOKEN_FILE, DAEMON_BROWSER_KEYS_FILE, DAEMON_LOG_FILE, DAEMON_OPEN_PATH, dashboardLink, dashboardOpenRequest, lookupDaemon, openLinkForCommand, readDaemonState,
  relaunchDaemon, sameSecret, type DaemonHealth, type DaemonLaunchOptions, type DaemonState, type DaemonTlsFiles, type LinkOpening, type NativeStatus,
} from "../runtime/daemon-control.js";
import { daemonExit } from "./daemon-exit.js";
import type { TrayDaemon, TrayHandle, TrayRepository } from "./tray.js";
import { watchHeap } from "./heap-ceiling.js";
import { watchEventLoopBlocking } from "./event-loop-blocking.js";
import { watchResidentMemory } from "./memory-ceiling.js";
import { startRemoteSink, type RemoteSinkLoop } from "../runtime/remote-outbox.js";
import { chooseEngineSocketPath, engineWorktreeWalks, startEngineService, type EngineService } from "../runtime/engine-service.js";
import { engineIdentity, enginePipeName, fallbackPipe } from "../runtime/daemon/engine-pipe.js";
import { readTlsPem } from "../runtime/daemon/tls-startup.js";
import { SESSION_LAUNCH_VARIABLE } from "../runtime/daemon-control.js";
import { resolveSessionPaths } from "../runtime/session-paths.js";
import type { UntakenPass } from "../engine/storage/hook-records/untaken-events.js";
import { createMergeAssistService, type MergeAssistRuntime } from "../runtime/merge-assist/service.js";
import { NativeSessionServer } from "./native-session-server.js";
import { startCheckoutPruning, type CheckoutPruning } from "./checkout-pruning.js";
import { startHomeRulesSync, type HomeRulesSync } from "./home-rules-sync.js";
import { startHistorySync, type HistorySync, type HistorySyncOptions } from "./history-sync.js";
import type { RepositoryWorktreeWalks } from "../engine/code-rule/worktree-walks.js";
import { getRequestListener } from "@hono/node-server";
import { Hono, type Context } from "hono";
import { HTTPException } from "hono/http-exception";
import { accessCapability, createRerailApi, DashboardAccessCodes, hostAllowlist, publicHostSet, requestBodyLimit } from "../api/http.js";
import { RememberedBrowsers } from "../api/remembered-browsers.js";
import { createRerailMcpHandler } from "../api/mcp.js";
import type { RerailApiStores } from "../api/operation.js";
import type { PublishedRulePackReader } from "../engine/catalog/rule-packs.js";
import { operations } from "../api/operations.js";
import { DatabaseApiStores } from "../api/stores.js";
import { eventAnswerFacts } from "../api/event-answer.js";
import { repositoriesWithRuleCounts } from "../api/repository-operations.js";
import type { ChangeFeedOptions } from "../api/change-feed.js";
import { nativeHealth as loadNativeHealth, type NativeHealth } from "../engine/native/native.js";
import { modelStatus } from "../engine/native/model-status.js";
import { loadRuleCatalog } from "../engine/catalog/rule-catalog.js";
import { type LeftoverChildFolders, removeLeftoverChildFolders } from "../engine/rr/rr-child-process.js";
import { daemonMemoryBytes } from "../engine/rr/rr-budgets.js";
import { readRuleFilesInBackground, withRuleFilesRead } from "../engine/rr/rr-rule-reads.js";
import { prepareRequestedPrograms } from "../engine/rr/programs/rr-checkout-programs.js";
import { watchPreparations } from "../engine/rr/programs/rr-preparation-requests.js";
import { repositoryRulesVersionReader } from "../engine/catalog/rule-configuration.js";
import { defaultRerailDatabasePath, type RerailDatabase } from "../engine/storage/database.js";
import { moveRuleProvenancesInWorker } from "../engine/storage/rule-provenance-move.js";
import { enabledExperiments, mergeAssistExperimentEnabled, remoteSinkEnabled } from "../engine/experimental-features.js";
import { defaultRerailHome } from "../engine/storage/rerail-home.js";
import { openToOthers, type AccessReader } from "../engine/storage/private-files.js";
import { holdHomeDaemonLock, type HolderRuns, type HomeDaemonLease } from "../engine/native/home-daemon-lock.js";
import { acquireMainInstance, contentStoreProblem } from "../engine/native/main-instance.js";
import { currentRerailBuild, isMainRerailBuild } from "../engine/native/rerail-build.js";
import { collectAnalysisCaches, settleAnalysisScopeReleases } from "../engine/native/analysis-scope.js";

export const DEFAULT_DAEMON_HOST = "127.0.0.1";
export const DEFAULT_DAEMON_PORT = 4737;
/** In the Rerail home: the port the daemon last listened on, which the next start without `--port` prefers. */
export const DAEMON_PORT_FILE = "daemon-port.json";
/** How often the daemon of a home checks that daemon.json still holds its record (`RerailDaemonOptions.recordCheck`). */
const RECORD_CHECK_MS = 1_000;

/**
 * The largest body `/api` and `/mcp` take. Their largest legitimate request is a rule document (a library rule
 * upsert, or the MCP tool call carrying one): conversation rule text is capped at 32 KiB a field and a code rule is a
 * query, not source, so real documents are tens of KiB. 4 MiB leaves room for any of them.
 */
const API_BODY_LIMIT_BYTES = 4 * 1024 * 1024;
/**
 * The largest body `/native/session` takes. Its `initialize`, `semantic` and `cosine` requests carry the host
 * session's whole branch (every entry, tool output included), which reaches tens of MiB in a long session; 256 MiB
 * stays below the size V8 can hold as one string to parse.
 */
const NATIVE_BODY_LIMIT_BYTES = 256 * 1024 * 1024;

/** {@link RerailDaemon.repositories}' last answer, and the version of the rules and the rule catalog it was read at. */
interface RepositoriesRead {
  readonly version: string;
  readonly catalog: ReturnType<RerailApiStores["ruleCatalog"]>;
  readonly list: readonly TrayRepository[];
}

/**
 * How long a client has to send its headers, then its whole request. Both bound receiving the request only, never how
 * long a handler takes to answer, so no response is cut short: `/mcp` answers each POST with one JSON body (no SSE
 * stream: `mcp.ts`), and the dashboard's change stream (`GET /api/changes`) is a GET received at once and answered for
 * as long as the page shows. Loopback carries the largest native body in well under 60 seconds.
 *
 * Between requests a kept-alive connection is its client's to close (`keepAliveTimeout: 0`): only the client knows
 * whether a next request comes. A client whose event loop is held while the daemon closes the connection sends that
 * request before it reads the close, and the request fails unread: an MCP SDK client holds its loop for seconds in
 * `listTools()` while it compiles every tool's output check, then sends its first call at once. Clients close the
 * connections they leave idle, and the peer probes below end one whose client is gone.
 */
const HTTP_TIMEOUTS = { headersTimeout: 10_000, requestTimeout: 60_000, keepAliveTimeout: 0 } as const;
/**
 * How long a connection may carry nothing before the system starts asking its peer whether it is still there (TCP
 * keepalive): a peer that answers none of the probes is gone, and the system closes the connection. Only a request
 * that waits this long meets it, such as a session's held `await-deliveries`: a client whose network drops, or whose
 * machine sleeps, sends no close, and the probes are then what ends its request, so its session's lease runs again. A
 * peer that answers costs one probe and its answer each period, which the system sends with no wake of the daemon.
 */
const PEER_PROBE_AFTER_MS = 30_000;
const INTERNAL_ERROR_MESSAGE = "The Rerail daemon could not answer this request; daemon.log in the Rerail home has the cause.";

export interface RerailDaemonOptions {
  version: string;
  /** Internal testing: false keeps the remote sink's sender off; tests may shorten its interval. */
  remoteSink?: false | { intervalMs: number };
  /** False keeps the hourly forgetting of removed checkouts off ({@link startCheckoutPruning}); tests may shorten its interval. */
  checkoutPruning?: false | { intervalMs: number };
  /** False keeps the sync of the home's personal rule files with the database off ({@link startHomeRulesSync}); tests may shorten its interval. */
  homeRulesSync?: false | { intervalMs: number };
  /** False keeps the history's sync in the background off ({@link startHistorySync}); tests may pass its period and sync. */
  historySync?: false | HistorySyncOptions;
  /** How the dashboard's change stream watches and beats; tests drive its notices and set its beat. */
  changeFeed?: ChangeFeedOptions;
  /** Defaults to `$RERAIL_HOME/rerail.sqlite`; embedding and tests pass their own. */
  databasePath?: string;
  /** Checkout native sessions address; defaults to the current directory. The API serves every repository. */
  workspaceRoot?: string;
  host?: string;
  /** Hostnames besides loopback that requests may be addressed to; anything else is answered 421. */
  publicHosts?: readonly string[];
  /** `0` asks the OS for a free port; omitted, the remembered port, else the default one, unless another process holds it. */
  port?: number;
  /**
   * The port a daemon started in place of another tries first: the one that daemon held, so a dashboard link shown for
   * it still answers. When it cannot be had, the start goes on as `port` says; an explicit `port` other than 0 wins.
   * Taken, it is not written to `portFile`: it stays the port of the daemon this one replaced.
   */
  preferredPort?: number;
  /** Where the port the daemon listens on is remembered, so dashboard links outlive a restart. */
  portFile?: string;
  /**
   * Where a loopback daemon records the access capability it minted for this start, replacing the last start's. Omitted,
   * or for a daemon reachable from other machines (bound off loopback, or answering a `--public-host`), nothing is
   * written. Every start mints a new capability either way.
   */
  accessTokenFile?: string;
  /**
   * Where a loopback daemon keeps the browsers a person connected (`RememberedBrowsers`), which get each start's
   * capability without a new link. Omitted, or for a daemon reachable from other machines, it remembers none.
   */
  browserKeysFile?: string;
  /** The access capability to require, in place of a recorded or minted one; embedding and tests pass their own. */
  accessToken?: string;
  /**
   * Opens a dashboard link a command asked the daemon to open (`DAEMON_OPEN_PATH`), in the Orca tab it names, if any;
   * `openLinkForCommand` by default. Tests pass their own, which opens nothing.
   */
  openPage?: (link: string, orcaTabId: string | undefined) => Promise<LinkOpening>;
  /** Directory holding the page. Omit to serve `/api` and `/healthz` alone. */
  uiRoot?: string;
  /**
   * `uiRoot` is the committed `ui/` source rather than the packaged copy; reported as `ui: "dev"`. A checkout's daemon
   * started so also serves `DEV_CLOSE_UNUSED_RUNTIMES_PATH`; a managed install's never does.
   */
  dev?: boolean;
  /** Written once the server is listening and removed on close, while it still holds what this daemon wrote. */
  stateFile?: string;
  /**
   * Every `everyMs` the daemon checks that `stateFile` still holds what it wrote, and writes it again when it is gone or
   * differs, while `holdsHome` says it still holds the Rerail home at `home`. The daemon of a home passes it
   * (`runHomeDaemon`), since it alone holds the home's lock; omitted, the state file is written once.
   */
  recordCheck?: { readonly everyMs: number; readonly home: string; readonly holdsHome: () => boolean };
  /**
   * The Rerail home's daemon lock this daemon holds (`holdHomeDaemonLock`), given up as the last step of `close`: a
   * daemon restarting at its heap ceiling closes, then launches the next one, so that one finds the home free however
   * long this process then takes to exit. The daemon of a home passes it (`runHomeDaemon`).
   */
  homeLease?: Pick<HomeDaemonLease, "release">;
  nativeHealth?: () => NativeHealth;
  /** Why this daemon's code rules can open no content store, or undefined when they can (default: `contentStoreProblem`). */
  contentStoreProblem?: () => string | undefined;
  /** Local IPC endpoint for the engine service; mainly useful for isolated embedding and tests. */
  kernelSocketPath?: string;
  /**
   * The platform whose default engine endpoint the daemon takes when `kernelSocketPath` names none
   * (`defaultEngineSocketPath`): a named pipe on Windows, a Unix socket elsewhere. Tests take Windows' on any OS.
   */
  enginePlatform?: NodeJS.Platform;
  /** The coding agent check `GET /api/coding-agents` reports; the daemon's entry point passes set-up's. */
  codingAgents?: () => Promise<CodingAgentState[]>;
  /**
   * The rule packs published on npm that `GET /api/rule-packs/published` lists; the daemon's entry point passes
   * set-up's (`publishedPackReader`) in a managed install, which reads npm only when a person asks. Omitted, as for a
   * checkout's daemon and in tests, it answers 503.
   */
  publishedRulePacks?: PublishedRulePackReader;
  /**
   * Hears of each pass over the events hooks left untaken while the daemon did not read, once their checks ended: the
   * daemon's entry point writes it to the hook failure log, where `rerail status` reads it.
   */
  lateChecked?: (pass: UntakenPass) => void;
  /**
   * Starts the daily update check `/healthz.update` reports, stopped when the daemon closes. The entry point of a
   * managed install passes set-up's (`startUpdateChecks`); omitted, as for a checkout's daemon and in tests, nothing
   * asks npm and `update` is null.
   */
  updateChecks?: () => { newest(): DaemonHealth["update"]; stop(): void };
  /**
   * The channel `update-state.json` records, the one this computer's Rerail and rule packs update from, read on every
   * `/healthz` (`updateChannel`). A managed install's
   * entry point passes set-up's, whether or not it checks for updates; omitted, as for a checkout's daemon, it is null.
   */
  updateChannel?: () => string | undefined;
  /**
   * Keeps what a coding agent's status line shows drawn ahead of time, from the daemon's `stores`, until the daemon
   * closes and stops it. The daemon's entry point passes presentation's (`keepClaudeStatusFiles`), a layer above the
   * daemon's; omitted, nothing is drawn ahead.
   */
  statusLines?: (stores: RerailApiStores) => { stop(): Promise<void> };
  /**
   * The certificate (a PEM chain, leaf first) and private key to serve https with; omitted, the daemon serves http.
   * The state file records the leaf's SHA-256 fingerprint, which Rerail's own clients pin.
   */
  tls?: DaemonTlsMaterial;
  /**
   * Why a daemon started with a TLS key serves this computer alone, over plain http on loopback: other accounts can read
   * the key (`serveRerailDaemon`). Its arguments asked for https, and may have asked to be reachable from other
   * machines. The state file records it, for `rerail status` to say. It also names a key that is empty or no key.
   */
  remoteRefused?: string;
  /**
   * Called when a Rerail process asks the daemon to stop (`POST /native/shutdown`, which `rerail daemon stop` sends on
   * Windows, where no signal reaches a handler). Omitted, the daemon serves no such request.
   */
  onShutdownRequest?: () => void;
}

/** What `--tls-cert` and `--tls-key` name, read: PEM text, which `loadDaemonTls` parses before it hands it on. */
export interface DaemonTlsMaterial {
  cert: string;
  key: string;
}

const CONTENT_TYPES: Readonly<Record<string, string>> = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".map": "application/json; charset=utf-8",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".ico": "image/x-icon",
  ".woff": "font/woff",
  ".woff2": "font/woff2",
  ".txt": "text/plain; charset=utf-8",
};

/**
 * The engine is ok when its kernel loads and its code rules can open a content store: without one, every code rule
 * audit fails to open its workspace. `rerail status`, `/healthz`, the footer, daemon.log and the support bundle report
 * this status, so each says why no code rule runs.
 */
function readNativeStatus(probe: () => NativeHealth, storeProblem: () => string | undefined): NativeStatus {
  try {
    const health = probe();
    if (!health.ok) return { ok: false, error: `Native kernel ${health.kernelVersion} reported unhealthy` };
    const problem = storeProblem();
    return problem === undefined ? { ok: true, kernelVersion: health.kernelVersion } : { ok: false, error: `no code rule can run: ${problem}` };
  } catch (error) {
    return { ok: false, error: (error as Error).message };
  }
}

/** The built page, `<package>/dist/ui`; the UI is not present until the package is built. */
export function bundledUiRoot(): string {
  return join(PACKAGE_ROOT, "dist", "ui");
}

/** The committed page itself, `<package>/ui`: editing a file and reloading is the whole dev loop. */
export function sourceUiRoot(): string {
  return join(PACKAGE_ROOT, "ui");
}

/**
 * A short, database-derived local IPC endpoint isolates each Rerail home's engine service. On POSIX it lives in this
 * user's own directory in the temp directory, `rerail-<uid>`, which the engine service makes 0700 and checks before
 * listening; the daemon falls back to a `run` folder beside the database when that one is refused. Names stay short:
 * a socket path must fit 104 bytes on macOS and 108 on Linux.
 */
export function defaultEngineSocketPath(
  databasePath: string,
  platform: NodeJS.Platform = process.platform,
): string {
  return platform === "win32"
    ? enginePipeName(databasePath)
    : join(tmpdir(), `rerail-${process.getuid!()}`, `${engineIdentity(databasePath)}.sock`);
}

/** The listener the daemon serves on: `node:http`'s, or `node:https`'s when it has a certificate. */
type DaemonServer = NetServer & Pick<HttpServer, "closeIdleConnections" | "closeAllConnections">;

async function listen(server: DaemonServer, port: number, host: string): Promise<void> {
  const listening = Promise.withResolvers<void>();
  server.once("error", listening.reject);
  server.listen(port, host, () => {
    server.off("error", listening.reject);
    listening.resolve();
  });
  await listening.promise;
}

/** The ports a start may listen on: the one asked for (`port`), the one to try first, and the one the home remembers. */
interface ListenPorts {
  port: number | undefined;
  preferred: number | undefined;
  remembered: number | undefined;
}

/**
 * An explicit port other than 0 is bound or fails. Otherwise the daemon first tries the port of the daemon it was
 * started in place of (`preferred`), then, without `port`, the port it last listened on and the default port, and when
 * those cannot be had, takes a free port instead; clients find it through the state file, never by the port number. Held
 * (EADDRINUSE) or refused (EACCES: Windows reserves port ranges for Hyper-V and moves them across restarts) both move
 * on; the preferred and remembered ports move on whatever their error, since each is only a wish. Answers the port
 * tried first when another process held it, unless the start asked for any free port (`port` 0): dashboard links and
 * open tabs point there, so that process receives what they send, and the move must be shown, not made silently.
 */
async function listenPreferred(server: DaemonServer, ports: ListenPorts, host: string): Promise<number | undefined> {
  if (ports.port !== undefined && ports.port !== 0) {
    await listen(server, ports.port, host);
    return undefined;
  }
  let taken: number | undefined;
  let first = true;
  for (const candidate of candidatePorts(ports)) {
    const failure = await listenFailure(server, candidate, ports, host);
    if (failure === undefined) return taken;
    if (first && ports.port !== 0 && errorCode(failure) === "EADDRINUSE") taken = candidate;
    first = false;
  }
  await listen(server, 0, host);
  return taken;
}

/**
 * Why the server does not listen on `candidate`, when the start moves on to the next port; undefined once it listens. A
 * wish (the preferred or the remembered port) moves on whatever its error; the default port only when it is held or
 * refused, and any other error is thrown.
 */
async function listenFailure(server: DaemonServer, candidate: number, ports: ListenPorts, host: string): Promise<unknown> {
  try {
    await listen(server, candidate, host);
    return undefined;
  } catch (error) {
    if (candidate !== ports.preferred && candidate !== ports.remembered && !portTaken(error)) throw error;
    return error;
  }
}

/** The ports `listenPreferred` tries in order before a free one: the preferred port, then, without `port` 0, the remembered and the default. */
function candidatePorts({ port, preferred, remembered }: ListenPorts): Set<number> {
  const fallback = port === 0 ? [] : [remembered ?? DEFAULT_DAEMON_PORT, DEFAULT_DAEMON_PORT];
  return new Set(preferred === undefined ? fallback : [preferred, ...fallback]);
}

/** Whether a listen failed because the port is held (EADDRINUSE) or refused (EACCES), which moves a start on. */
function portTaken(error: unknown): boolean {
  const code = errorCode(error);
  return code === "EADDRINUSE" || code === "EACCES";
}

const errorCode = (error: unknown): unknown => (error instanceof Error && "code" in error ? error.code : undefined);

async function readRememberedPort(portFile: string): Promise<number | undefined> {
  try {
    const value: unknown = JSON.parse(await readFile(portFile, "utf8"));
    const port = typeof value === "object" && value !== null && "port" in value ? value.port : undefined;
    return typeof port === "number" && Number.isInteger(port) && port > 0 && port <= 65_535 ? port : undefined;
  } catch {
    return undefined;
  }
}

const errorText = (error: unknown): string => (error instanceof Error ? error.message : String(error));

/**
 * What the record check found in place of the daemon's own record, for its log line. It names the pid another record
 * names, the process a person may have to end, and never the rest of the file, which holds the capabilities.
 */
function foundInstead(text: string | undefined): string {
  if (text === undefined) return "was gone";
  try {
    const { pid } = JSON.parse(text) as { pid?: unknown };
    if (typeof pid === "number") return `named pid ${pid}`;
  } catch {
    // Not JSON, or JSON null: a record no reader takes, named as such below.
  }
  return "held another record";
}

/**
 * The whole error for the daemon log, as a failed request's is written there: its stack, which says where it was
 * thrown, else its message. An error a worker thread threw arrives with the stack it had in that thread.
 */
const errorStack = (error: unknown): string => (error instanceof Error ? error.stack ?? error.message : String(error));

/**
 * Whether a started daemon writes the port it listens on (`port`) as the one links point at, in place of `remembered`.
 * Not after a start that asked for any free port (`0`), which takes a throwaway one, nor for the port it tried first
 * (`preferredPort`), which was the replaced daemon's: a later start keeps the port the person or the default made the
 * home's. A port given as `port`, and one a start went on to past the port it tried first, are written as before.
 */
function remembersPort(options: Pick<RerailDaemonOptions, "port" | "preferredPort">, port: number, remembered: number | undefined): boolean {
  if (options.port === 0 || port === remembered) return false;
  return options.port !== undefined || port !== options.preferredPort;
}

/** Remembering the port is a convenience: a failed write leaves the daemon running and is only reported. */
async function rememberPort(portFile: string, port: number): Promise<void> {
  try {
    await replaceFile(portFile, `${JSON.stringify({ port })}\n`, { mode: 0o600 });
  } catch (error) {
    process.stderr.write(`rerail daemon: could not remember port ${port} in ${portFile}: ${errorText(error)}\n`);
  }
}

/** A fresh 256-bit capability, URL-safe. */
function newAccessToken(): string {
  return randomBytes(32).toString("base64url");
}

/**
 * A fresh capability, written to `file` (mode 0600, the file's whole content) in place of the last start's, so the file
 * names the loopback daemon that now runs (`accessTokenKept`). A write that fails is reported and changes nothing else:
 * every client reads the capability from the state file.
 */
async function recordedAccessToken(file: string): Promise<string> {
  const token = newAccessToken();
  try {
    await replaceFile(file, `${token}\n`, { mode: 0o600 });
  } catch (error) {
    process.stderr.write(`rerail daemon: could not record the access capability in ${file}: ${errorText(error)}\n`);
  }
  return token;
}

async function closeHttpServer(server: DaemonServer): Promise<void> {
  server.closeIdleConnections();
  const closed = Promise.withResolvers<void>();
  server.close((error) => (error === undefined ? closed.resolve() : closed.reject(error)));
  server.closeAllConnections();
  await closed.promise;
}

/** The hosts the daemon binds and answers to, and whether it is reachable off loopback. */
function daemonHosts(options: RerailDaemonOptions): { bindHost: string; publicHosts: ReturnType<typeof publicHostSet>; remote: boolean } {
  const bindHost = options.host ?? DEFAULT_DAEMON_HOST;
  const loopbackBind = loopbackBindHost(bindHost);
  // A daemon bound off loopback (`--allow-remote`) is dialled by its own literal address, e.g. a
  // `http://0.0.0.0:4737/` state URL. An IP literal cannot arrive by DNS rebinding —
  // that attack's `Host` is a DNS name — so the bound address is as safe to answer as loopback.
  const publicHosts = publicHostSet([
    ...(options.publicHosts ?? []),
    ...(loopbackBind ? [] : [bindHost.includes(":") ? `[${bindHost}]` : bindHost]),
  ]);
  return { bindHost, publicHosts, remote: !loopbackBind || (options.publicHosts ?? []).length > 0 };
}

/**
 * Every request carries the daemon's access capability: `Host`/`Origin` are only what a client claims, and on
 * loopback another user of the machine, or a sandboxed process allowed localhost, reaches the socket as the person
 * would. Every start mints a new one, so a capability another process captured (an open dashboard tab sends it to
 * whatever listens on the daemon's old port once the daemon stops) stops working with the daemon that minted it; open
 * tabs of a browser the daemon remembers get the new one by signing a challenge (`RememberedBrowsers`), and others need
 * a fresh link. A loopback daemon records its capability in the home's access-token file; one reachable
 * off loopback (`--allow-remote`, or a `--public-host` a reverse proxy forwards) leaves that file alone.
 *
 * `earlier`: the capabilities the home's earlier starts recorded, read before this start replaces them: the access-token
 * file's and daemon.json's. A daemon of this home still running (an older build's, which takes no lock) proves itself
 * on the engine pipe with its own (`earlierAccessTokens`), so this start never runs beside it.
 */
async function daemonAccessToken(options: RerailDaemonOptions, remote: boolean): Promise<{ accessToken: string; earlier: string[] }> {
  const earlier = await earlierAccessTokens(options);
  const accessToken = options.accessToken
    ?? (remote || options.accessTokenFile === undefined ? newAccessToken() : await recordedAccessToken(options.accessTokenFile));
  return { accessToken, earlier: earlier.filter(token => token !== accessToken) };
}

/** The capabilities the home's earlier daemon starts recorded: in its access-token file and its daemon.json, each once. */
async function earlierAccessTokens(options: Pick<RerailDaemonOptions, "accessTokenFile" | "stateFile">): Promise<string[]> {
  const recorded = options.accessTokenFile === undefined ? undefined : (await readFile(options.accessTokenFile, "utf8").catch(() => "")).trim();
  const stated = options.stateFile === undefined ? undefined : (await readDaemonState(options.stateFile).catch(() => undefined))?.accessToken;
  return [...new Set([recorded, stated].filter((token): token is string => token !== undefined && token !== ""))];
}

function daemonUi(options: RerailDaemonOptions): { uiRoot: string | undefined; ui: DaemonState["ui"] } {
  const uiRoot = options.uiRoot === undefined ? undefined : realpathSync(options.uiRoot);
  return { uiRoot, ui: uiRoot === undefined || options.dev === true ? "dev" : "bundled" };
}

/**
 * The answer that refuses a `/native/session` request before its body is read: browsers always send Origin, and Rerail
 * processes always send JSON with the private capability.
 */
function nativeRefusal(context: Context, nativeToken: string): Response | undefined {
  if (context.req.header("origin") !== undefined) return context.json({ error: "native-origin-forbidden" }, 403);
  if (context.req.header("content-type") !== "application/json") return context.json({ error: "native-content-type-required" }, 415);
  if (!sameSecret(context.req.header("authorization"), `Bearer ${nativeToken}`)) return context.json({ error: "native-authorization-invalid" }, 403);
  return undefined;
}

/** A `/native/session` request's body when it is a JSON object addressed to `workspaceRoot`, else the answer that refuses it. */
async function nativeBody(context: Context, workspaceRoot: string): Promise<{ body: { workspaceRoot: string } } | { refused: Response }> {
  let body: unknown;
  try {
    body = await context.req.json();
  } catch {
    return { refused: context.json({ error: "native-request-invalid" }, 400) };
  }
  if (!addressedBody(body)) return { refused: context.json({ error: "native-request-invalid" }, 400) };
  if (resolve(body.workspaceRoot) !== workspaceRoot) return { refused: context.json({ error: "native-workspace-mismatch" }, 403) };
  return { body };
}

function addressedBody(body: unknown): body is { workspaceRoot: string } {
  return body !== null && typeof body === "object" && !Array.isArray(body) && "workspaceRoot" in body && typeof body.workspaceRoot === "string";
}

/**
 * A dev daemon's (`--dev`, from a checkout) request that closes every checkout runtime no session uses now
 * (`EngineService.closeUnusedRuntimes`), as the heap watch does before a restart, and answers how many runtimes are
 * still open: a benchmark (benchmark/perf/worktrees.ts) then reads the memory closed sessions' runtimes held without
 * waiting out their keep (`kept-runtimes.ts`). It carries the capability every request does; no daemon of a managed
 * install, nor one started without `--dev`, serves it.
 */
export const DEV_CLOSE_UNUSED_RUNTIMES_PATH = "/dev/close-unused-runtimes";

/** What the HTTP app serves. `health` asks the daemon the app ends up behind; `browsers`, a loopback daemon's alone. */
function daemonApp({ stores, options, publicHosts, accessToken, accessCodes, browsers, nativeToken, sessions, workspaceRoot, uiRoot, health, closeUnusedRuntimes }: {
  stores: DatabaseApiStores; options: RerailDaemonOptions; publicHosts: ReturnType<typeof publicHostSet>; accessToken: string;
  accessCodes: DashboardAccessCodes; browsers: RememberedBrowsers | undefined; nativeToken: string; sessions: NativeSessionServer;
  workspaceRoot: string; uiRoot: string | undefined; health: () => ReturnType<RerailDaemon["health"]>; closeUnusedRuntimes: () => Promise<number>;
}): Hono {
  const mcp = createRerailMcpHandler(stores, operations, { version: options.version, publicHosts });
  const app = new Hono();
  app.use("*", hostAllowlist(publicHosts));
  // The access routes read their bodies before the capability is checked, so their limit comes first.
  app.use("/access/*", requestBodyLimit(API_BODY_LIMIT_BYTES));
  app.use("*", accessCapability(accessToken, accessCodes, browsers === undefined ? undefined : { browsers, origin: () => stores.dashboardOrigin() }));
  app.use("/api/*", requestBodyLimit(API_BODY_LIMIT_BYTES));
  app.use("/mcp", requestBodyLimit(API_BODY_LIMIT_BYTES));
  app.use("/native/*", requestBodyLimit(NATIVE_BODY_LIMIT_BYTES));
  app.get("/healthz", context => context.json(health()));
  // A Rerail process holding the capability asks for a dashboard link's one-time code here, for a link it prints; the
  // link never carries the capability itself. Such a code connects a browser until this daemon stops and remembers
  // none: the caller saw it, and anything that holds the capability can ask for one.
  app.post(DAEMON_ACCESS_CODE_PATH, (context) => {
    context.header("cache-control", "no-store");
    return context.json({ code: accessCodes.issue() });
  });
  // A Rerail command asks the daemon to open its dashboard: the link's code is minted and used here, so it never
  // reaches the command or its output, and the daemon's own opener and environment open it. No caller sees that code,
  // so the browser it connects is remembered (`RememberedBrowsers`).
  app.post(DAEMON_OPEN_PATH, async (context) => {
    const state = { url: stores.dashboardOrigin() };
    const request = dashboardOpenRequest(state, await context.req.json().catch(() => undefined));
    if (request === undefined) return context.json({ error: "invalid-request", message: "Give the page of this daemon's dashboard to open." }, 400);
    const link = dashboardLink(state, accessCodes.issue({ remember: true }), request.page);
    const { opening, reason } = await (options.openPage ?? openLinkForCommand)(link, request.orcaTabId);
    return context.json(reason === undefined ? { opening } : { opening, reason });
  });
  const requestShutdown = options.onShutdownRequest;
  if (requestShutdown !== undefined) {
    // The stop Windows has no signal for. The native token is in daemon.json alone, which only this user reads, so a
    // page holding the dashboard's capability cannot stop the daemon; a browser always sends Origin.
    app.post("/native/shutdown", (context) => {
      if (context.req.header("origin") !== undefined) return context.json({ error: "native-origin-forbidden" }, 403);
      if (!sameSecret(context.req.header("authorization"), `Bearer ${nativeToken}`)) {
        return context.json({ error: "native-authorization-invalid" }, 403);
      }
      // After the answer is on its way: closing the server ends this connection too.
      setImmediate(requestShutdown);
      return context.json({ stopping: true }, 202);
    });
  }
  if (options.dev === true && !isMainRerailBuild()) {
    app.post(DEV_CLOSE_UNUSED_RUNTIMES_PATH, async (context) => {
      if (context.req.header("origin") !== undefined) return context.json({ error: "dev-origin-forbidden" }, 403);
      return context.json({ openRuntimes: await closeUnusedRuntimes() });
    });
  }

  app.post("/native/session", async (context) => {
    const refused = nativeRefusal(context, nativeToken);
    if (refused !== undefined) return refused;
    const read = await nativeBody(context, workspaceRoot);
    if ("refused" in read) return read.refused;
    try {
      // The request's signal ends with its connection, which is how a held `await-deliveries` learns its client went away:
      // by its close, or by the system's probes when it left with none (`PEER_PROBE_AFTER_MS`).
      return context.json(await sessions.handle(read.body, context.req.raw.signal));
    } catch (error) {
      return context.json({
        error: "native-request-invalid",
        message: error instanceof Error ? error.message : String(error),
      }, 400);
    }
  });
  app.route("/", createRerailApi(stores, operations, { version: options.version, publicHosts }));
  app.all("/mcp", (context) => mcp(context.req.raw));
  app.all("/api/*", (context) => context.json({ error: "not-found" }, 404));
  app.all("*", (context) => {
    if (context.req.method !== "GET" && context.req.method !== "HEAD") {
      return context.json({ error: "method-not-allowed" }, 405);
    }
    if (uiRoot === undefined) return context.json({ error: "not-found" }, 404);
    return serveStatic(context.req.path, context.req.method === "HEAD", uiRoot, context.req.header("if-none-match"));
  });
  // A client hears that something failed, never why: an error's text can name paths, rule text or SQL. The daemon
  // log (`daemon.log` in the Rerail home, which only this user can read) keeps the whole error. An `HTTPException`
  // is the framework's own answer to a malformed request (a body that is not JSON) and goes out as it is.
  app.onError((error, context) => {
    if (error instanceof HTTPException) return error.getResponse();
    process.stderr.write(`rerail daemon: ${context.req.method} ${context.req.path} failed: ${error.stack ?? error.message}\n`);
    return context.json({ error: "internal", message: INTERNAL_ERROR_MESSAGE }, 500);
  });
  return app;
}

/** `answered` is called as each answer ends. */
function createDaemonServer(options: RerailDaemonOptions, app: Hono, answered: () => void): DaemonServer {
  const listener = getRequestListener(app.fetch);
  const handle: RequestListener = (request, response) => {
    response.once("close", answered);
    void listener(request, response);
  };
  const server = options.tls === undefined
    ? createServer(HTTP_TIMEOUTS, handle)
    : createHttpsServer({ ...HTTP_TIMEOUTS, cert: options.tls.cert, key: options.tls.key }, handle);
  // The TCP connection itself, before any TLS: the system's probes go below it.
  server.on("connection", (socket: Socket) => socket.setKeepAlive(true, PEER_PROBE_AFTER_MS));
  return server;
}

/** What a start has running so far, for a failed one to close. */
interface StartedServices {
  engineService?: EngineService;
  nativeServer?: NativeSessionServer;
  server?: DaemonServer;
  worktreeWalks?: RepositoryWorktreeWalks;
}

/**
 * Every one of them, whatever another does: a socket left bound makes every later start fail (EADDRINUSE); the
 * database last, once nothing uses it. The start's own error is the one thrown; a close that failed too is written to
 * stderr, so a later EADDRINUSE has its cause on record.
 */
async function closeAfterFailedStart({ engineService, nativeServer, server, worktreeWalks }: StartedServices, stores: DatabaseApiStores): Promise<void> {
  // A watch of the untaken folder holds it open, and on Windows keeps the home from being removed: the engine service's
  // close ends it first.
  const failed = (what: string, reason: unknown): void => {
    process.stderr.write(`rerail daemon: could not close ${what} after a failed start: ${reason instanceof Error ? reason.message : String(reason)}\n`);
  };
  const closing: [string, () => unknown][] = [
    ["the HTTP server", () => (server?.listening === true ? closeHttpServer(server) : undefined)],
    ["the native session server", () => nativeServer?.close()],
    ["the engine service", () => engineService?.close()],
  ];
  const settled = await Promise.allSettled(closing.map(async ([, close]) => await close()));
  settled.forEach((outcome, index) => {
    if (outcome.status === "rejected") failed(closing[index]![0], outcome.reason);
  });
  // After both servers: their sessions have let go of the worktrees.
  worktreeWalks?.close();
  try {
    stores.close();
  } catch (reason) {
    failed("the database", reason);
  }
}

/**
 * The Merge Assist a daemon shares between its API and sessions, over the database `database` opens; none while the
 * experiment is off ({@link mergeAssistExperimentEnabled}), so nothing of it runs in this daemon.
 */
function daemonMergeAssist(database: () => RerailDatabase): { mergeAssist?: MergeAssistRuntime } {
  return mergeAssistExperimentEnabled() ? { mergeAssist: createMergeAssistService({ database }) } : {};
}

/**
 * The engine service's option naming the home whose untaken events it checks (`EngineService.untaken`): the one
 * `stateFile` is in, since hooks find the daemon there; none for a daemon no state file names. Each pass goes to
 * daemon.log and to `lateChecked`.
 */
function untakenEventsOption(
  stateFile: string | undefined, lateChecked: RerailDaemonOptions["lateChecked"],
): { untakenEvents?: { home: string; lateChecked: (pass: UntakenPass) => void } } {
  if (stateFile === undefined) return {};
  return {
    untakenEvents: {
      home: dirname(stateFile),
      lateChecked: pass => {
        process.stdout.write(`rerail daemon: ${lateCheckLine(pass)}\n`);
        lateChecked?.(pass);
      },
    },
  };
}

/** What daemon.log says of a pass over the events hooks left while the daemon did not read. */
function lateCheckLine({ events, from, to, failed }: UntakenPass): string {
  const what = events === 1 ? "1 hook event" : `${events} hook events`;
  const lost = failed === 0 ? "" : `; ${failed} could not be checked and ${failed === 1 ? "is" : "are"} lost`;
  return `checked late ${what} left from ${new Date(from).toISOString()} to ${new Date(to).toISOString()} while it did not read${lost}`;
}

export class RerailDaemon {
  #scopeReleaseTimer: ReturnType<typeof setInterval> | undefined;
  readonly host: string;
  readonly port: number;
  readonly url: string;
  readonly startedAt: number;
  /** Settles once this daemon has answered its first request: whatever started it asks once the state file names it. */
  readonly answered: Promise<void>;
  readonly #server: DaemonServer;
  readonly #engineService: EngineService;
  readonly #stores: DatabaseApiStores;
  readonly #ui: DaemonState["ui"];
  readonly #native: NativeStatus;
  readonly #options: RerailDaemonOptions;
  readonly #databasePath: string;
  readonly #workspaceRoot: string;
  readonly kernelSocketPath: string;
  readonly #nativeServer: NativeSessionServer;
  /** The walks of the repositories' other worktrees, shared by the sessions of both servers; closed after both. */
  readonly #worktreeWalks: RepositoryWorktreeWalks;
  readonly #nativeToken: string;
  readonly #accessToken: string;
  /** The one-time codes this daemon's dashboard links carry; exchanged for the capability at most once each. */
  readonly #accessCodes: DashboardAccessCodes;
  /** The port this start tried first when another process held it ({@link DaemonState.portTaken}). */
  readonly #portTaken: number | undefined;
  readonly #tlsFingerprint256: string | undefined;
  #closed = false;
  /** The Merge Assist the API and every session share, while the experiment is on: stopped before the database closes. */
  readonly #mergeAssist: MergeAssistRuntime | undefined;
  #remoteSink: RemoteSinkLoop | undefined;
  #checkoutPruning: CheckoutPruning | undefined;
  #homeRulesSync: HomeRulesSync | undefined;
  #historySync: HistorySync | undefined;
  /** What `RerailDaemonOptions.updateChecks` started, once nothing can fail the start. */
  #updateChecks: ReturnType<NonNullable<RerailDaemonOptions["updateChecks"]>> | undefined;
  #recordCheck: NodeJS.Timeout | undefined;
  /** The check of the state file in flight, which a close waits for before it removes the file. */
  #recordChecked: Promise<void> = Promise.resolve();
  /** What this daemon wrote to the state file, which its close removes only while the file still holds it. */
  #recordText: string | undefined;
  #provenanceMove: { readonly stop: AbortController; readonly done: Promise<void> } | undefined;
  /** The id of the untaken folder its watch watches, which the state file names so hooks leave events there unasked. */
  #untakenFolder: string | undefined;
  /** What `RerailDaemonOptions.statusLines` started: stopped first on close, while the stores it reads are open. */
  #statusLines: { stop(): Promise<void> } | undefined;
  /** What {@link repositories} last read, and the version of the rules and the rule catalog it read them at. */
  #repositoriesRead: RepositoriesRead | undefined;
  /** What {@link repositories} keys its last answer on, read on the daemon's own connection once the database exists. */
  #repositoriesVersion: (() => string) | undefined;

  private constructor({
    server, engineService, kernelSocketPath, stores, options, databasePath, native, ui, workspaceRoot, nativeServer, nativeToken, accessToken, accessCodes,
    portTaken, mergeAssist, worktreeWalks, tlsFingerprint256, answered,
  }: {
    server: DaemonServer;
    engineService: EngineService;
    kernelSocketPath: string;
    stores: DatabaseApiStores;
    options: RerailDaemonOptions;
    databasePath: string;
    native: NativeStatus;
    ui: DaemonState["ui"];
    workspaceRoot: string;
    nativeServer: NativeSessionServer;
    worktreeWalks: RepositoryWorktreeWalks;
    nativeToken: string;
    accessToken: string;
    accessCodes: DashboardAccessCodes;
    portTaken: number | undefined;
    mergeAssist?: MergeAssistRuntime;
    tlsFingerprint256: string | undefined;
    answered: Promise<void>;
  }) {
    const address = server.address() as AddressInfo;
    this.host = address.address;
    this.port = address.port;
    this.url = `${tlsFingerprint256 === undefined ? "http" : "https"}://${this.host}:${this.port}/`;
    this.startedAt = Date.now();
    this.#server = server;
    this.#engineService = engineService;
    this.kernelSocketPath = kernelSocketPath;
    this.#stores = stores;
    this.#options = options;
    this.#databasePath = databasePath;
    this.#native = native;
    this.#ui = ui;
    this.#workspaceRoot = workspaceRoot;
    this.#nativeServer = nativeServer;
    this.#worktreeWalks = worktreeWalks;
    this.#nativeToken = nativeToken;
    this.#accessToken = accessToken;
    this.#accessCodes = accessCodes;
    this.#portTaken = portTaken;
    this.#mergeAssist = mergeAssist;
    this.#tlsFingerprint256 = tlsFingerprint256;
    this.answered = answered;
  }

  static async start(options: RerailDaemonOptions): Promise<RerailDaemon> {
    // Before anything is opened or bound: a file that holds no certificate is the start's whole failure.
    const tlsFingerprint256 = options.tls === undefined ? undefined : certificateFingerprint(options.tls.cert);
    const { bindHost, publicHosts, remote } = daemonHosts(options);
    // A daemon reachable off loopback remembers no browser: it does not keep its capability in the home either.
    const browsers = remote || options.browserKeysFile === undefined ? undefined : new RememberedBrowsers(options.browserKeysFile);
    const { accessToken, earlier: earlierTokens } = await daemonAccessToken(options, remote);
    const { uiRoot, ui } = daemonUi(options);
    // A main build's entry point (`runRerailDaemon`) takes the main-instance lease before this start; a checkout or npx
    // build takes none and never names the machine-wide store unless RERAIL_CONTENT_STORE_PATH does. Only the main
    // instance may open that store, so the store question is asked here, once.
    const native = readNativeStatus(options.nativeHealth ?? loadNativeHealth, options.contentStoreProblem ?? contentStoreProblem);
    const databasePath = resolve(options.databasePath ?? defaultRerailDatabasePath());
    // Anyone on the machine can make `rerail-<uid>` in a shared temp directory first, so a refused one falls back to a
    // `run` folder beside the database, checked the same way. Clients find the socket through the state file, never by
    // computing it. A socket path the caller named is used or refused, never replaced.
    const defaultSocketPath = defaultEngineSocketPath(databasePath, options.enginePlatform);
    const kernelSocketPath = options.kernelSocketPath
      ?? await chooseEngineSocketPath([defaultSocketPath, join(dirname(databasePath), "run", basename(defaultSocketPath))]);
    const workspaceRoot = resolve(options.workspaceRoot ?? process.cwd());
    // The paths of a session whose host sends none.
    const { storageRoot, modelPath } = resolveSessionPaths(workspaceRoot);
    let daemon: RerailDaemon | undefined;
    const started: StartedServices = {};
    // One Merge Assist for the API and every session this daemon runs, so a scan runs once per checkout and gh's
    // readiness is read once; its database opens with the stores', on first use.
    const sharedMergeAssist = daemonMergeAssist(() => stores.database());
    // Open the database before binding anything: a refused open (a file this build cannot read, say) must leave no
    // engine socket behind, or every later start fails with EADDRINUSE.
    const stores = new DatabaseApiStores(databasePath, {
      health: () => daemon!.health(),
      origin: () => new URL(daemon!.url).origin,
      ...(options.codingAgents === undefined ? {} : { codingAgents: options.codingAgents }),
      publishedRulePacks: options.publishedRulePacks,
      // The server listens only once the engine service runs, so a scan request always finds it. The engine service
      // reports a failure itself, and its close waits for the open.
      resumeSession: sessionId => void started.engineService?.resumeSession(sessionId),
      ...sharedMergeAssist,
      changeFeed: options.changeFeed,
    });
    try {
      // One walk of each repository's other worktrees for the sessions of both servers: hook sessions and native OMP and
      // Pi sessions in worktrees of one repository read them once, through the engine's one watch.
      const worktreeWalks = engineWorktreeWalks();
      started.worktreeWalks = worktreeWalks;
      const engineService = await startEngineService({
        socketPath: kernelSocketPath,
        storageRoot,
        modelPath,
        databasePath,
        workspaceRoot,
        accessToken,
        earlierAccessTokens: earlierTokens,
        ...untakenEventsOption(options.stateFile, options.lateChecked),
        worktreeWalks,
        ...sharedMergeAssist,
        // The timing lines of hook sessions, and the line of a hook event that was slow or whose hook disconnected, go to
        // the daemon's log. Resolved per line so the daemon's stderr (its log file) is whatever it is when the line is written.
        timingLog: line => process.stderr.write(line),
        // Until the dashboard listens, a hook reads what it needs as it did before answers carried it.
        answerFacts: (event, deliveries, held) => daemon === undefined ? undefined : eventAnswerFacts(stores.dashboardOrigin(), event, deliveries, held),
        // On Windows any local user can create the default pipe first; the engine then listens on a random name.
        ...(options.kernelSocketPath === undefined
          ? { pipeFallback: () => fallbackPipe(kernelSocketPath) }
          : {}),
      });
      started.engineService = engineService;
      const nativeToken = randomBytes(32).toString("hex");
      const sessions = new NativeSessionServer({ workspaceRoot, modelPath, databasePath, worktreeWalks, ...sharedMergeAssist });
      started.nativeServer = sessions;
      const accessCodes = new DashboardAccessCodes();
      const app = daemonApp({
        stores, options, publicHosts, accessToken, accessCodes, browsers, nativeToken, sessions, workspaceRoot, uiRoot, health: () => daemon!.health(),
        closeUnusedRuntimes: async () => {
          await engineService.closeUnusedRuntimes();
          return engineService.openRuntimes();
        },
      });
      const answered = Promise.withResolvers<void>();
      const server = createDaemonServer(options, app, () => answered.resolve());
      started.server = server;
      const remembered = options.portFile === undefined ? undefined : await readRememberedPort(options.portFile);
      const portTaken = await listenPreferred(server, { port: options.port, preferred: options.preferredPort, remembered }, bindHost);
      if (portTaken !== undefined) process.stderr.write(`rerail daemon: port ${portTaken} is held by another process; listening on another port\n`);
      daemon = new RerailDaemon({
        server, engineService, kernelSocketPath: engineService.socketPath, stores, options, databasePath, native, ui, workspaceRoot,
        nativeServer: sessions, nativeToken, accessToken, accessCodes, portTaken, tlsFingerprint256, worktreeWalks, ...sharedMergeAssist,
        answered: answered.promise,
      });
      await daemon.#announce(remembered);
      daemon.#statusLines = options.statusLines?.(stores);
      daemon.#startCheckoutPruning();
      daemon.#startHomeRulesSync();
      daemon.#startHistorySync();
      daemon.#startUpdateChecks();
      daemon.#startProvenanceMove();
      let collecting = false;
      const releaseScopes = async () => {
        if (collecting) return;
        collecting = true;
        try {
          try { settleAnalysisScopeReleases(databasePath); }
          catch (error) { process.stderr.write(`rerail: analysis scope release failed: ${String(error)}\n`); }
          await collectAnalysisCaches(databasePath);
        }
        catch (error) { process.stderr.write(`rerail: analysis cache collection failed: ${String(error)}\n`); }
        finally { collecting = false; }
      };
      void releaseScopes();
      daemon.#scopeReleaseTimer = setInterval(releaseScopes, 5_000);
      daemon.#scopeReleaseTimer.unref();
      return daemon;
    } catch (error) {
      await closeAfterFailedStart(started, stores);
      throw error;
    }
  }

  /** What a started daemon leaves behind for others: its state file, its remote sink and the port links point at. */
  async #announce(remembered: number | undefined): Promise<void> {
    const options = this.#options;
    if (options.stateFile !== undefined) await this.#record(options.stateFile);
    this.#startRemoteSink();
    if (options.portFile !== undefined && remembersPort(options, this.port, remembered)) await rememberPort(options.portFile, this.port);
  }

  /** Once nothing can fail the start: checkouts whose folder is gone stop costing every read of their repository. */
  #startCheckoutPruning(): void {
    const pruning = this.#options.checkoutPruning;
    if (pruning !== false) this.#checkoutPruning = startCheckoutPruning(this.#databasePath, pruning ?? {});
  }

  /** Once nothing can fail the start: a personal rule's file edited, or its row changed by an earlier Rerail, reaches the other. */
  #startHomeRulesSync(): void {
    const sync = this.#options.homeRulesSync;
    if (sync !== false) this.#homeRulesSync = startHomeRulesSync(this.#databasePath, sync ?? {});
  }

  /** Once nothing can fail the start: the log's sync about every 5 s while commits wait, off the daemon's thread. */
  #startHistorySync(): void {
    const sync = this.#options.historySync;
    if (sync !== false) this.#historySync = startHistorySync(this.#databasePath, sync ?? {});
  }

  /** Once nothing can fail the start: the daily ask for a newer Rerail, where the entry point passes one. */
  #startUpdateChecks(): void {
    this.#updateChecks = this.#options.updateChecks?.();
  }

  /**
   * Watches this daemon's home for the events hooks leave untaken (`untaken-events.ts`), taking each as soon as this
   * daemon's event loop runs. Only while the watch runs does the state file tell hooks they may leave events for it
   * without asking it, naming the folder it watches (`#untakenFollowed`). Without one, events left by a hook that waited
   * out this daemon are still taken at its next event and its next start.
   */
  #watchUntaken(stateFile: string): void {
    this.#untakenFolder = this.#engineService.untaken.watch(folder => this.#untakenFollowed(stateFile, folder));
  }

  /**
   * The watch followed the untaken folder to another one at its path (`folder`), or could follow it no more (undefined):
   * the state file names that folder, or none, so hooks leave events unasked only where this daemon watches.
   */
  #untakenFollowed(stateFile: string, folder: string | undefined): void {
    if (folder === this.#untakenFolder) return;
    this.#untakenFolder = folder;
    this.#recordChecked = this.#recordChecked.then(async () => {
      if (this.#closed) return;
      await this.#writeRecord(stateFile).catch((error: unknown) => {
        process.stderr.write(`rerail daemon: could not write ${stateFile} again: ${errorText(error)}\n`);
      });
    });
  }

  /** Writes this daemon's state to `stateFile`, as what its record check keeps there. */
  async #writeRecord(stateFile: string): Promise<void> {
    const text = `${JSON.stringify(this.state(), null, 2)}\n`;
    await replaceFile(stateFile, text, { mode: 0o600 });
    this.#recordText = text;
  }

  /**
   * Internal testing: the remote sink sends nothing until a remote is added (`rerail remote add`), and nothing at all
   * while it is off in the daemon.
   */
  #startRemoteSink(): void {
    const sink = this.#options.remoteSink;
    if (sink !== false && remoteSinkEnabled()) this.#remoteSink = startRemoteSink({ home: dirname(this.#databasePath), ...(sink ?? {}) });
  }

  /**
   * Writes `stateFile`, the record hooks, starts and stops find this daemon by, and with `recordCheck` keeps it: every
   * `everyMs` it reads the file and writes it again when it is gone or holds anything else. The file can go
   * while the daemon runs: a lookup that takes a live daemon for a dead one removes it, as does the close of a daemon
   * from an earlier build that shared the home. Nothing finds a daemon no file names, and every start beside it refuses
   * to run; one that names this daemon with a capability it does not accept gets every hook refused. Only this daemon
   * writes the file, so anything but what it wrote is wrong. The check reads one small file and writes only when it
   * differs. It ends for good once the daemon no longer holds the home (`holdsHome`): a home moved or removed while it
   * runs, and maybe made again at its path, is no longer its own, and a record it wrote there would name it to every
   * start and hook in that home while it records into a database that home does not hold.
   */
  async #record(stateFile: string): Promise<void> {
    this.#watchUntaken(stateFile);
    await this.#writeRecord(stateFile);
    // After the file, so a launcher waiting for it is not held by a backlog; an event sent meanwhile waits for the pass
    // to begin every check of it first (the engine service's before-event step).
    void this.#engineService.untaken.taken();
    const check = this.#options.recordCheck;
    if (check === undefined) return;
    this.#recordCheck = setInterval(() => {
      this.#recordChecked = this.#recordChecked.then(async () => await this.#restoreRecord(stateFile, this.#recordText!, check));
    }, check.everyMs);
    this.#recordCheck.unref();
  }

  /**
   * Whether this daemon no longer holds its home (`check.holdsHome`); if so, ends the record check for good and says why
   * in daemon.log. A check that throws cannot tell, and the home counts as held: the record is kept, as before the check.
   */
  #lostHome(stateFile: string, check: NonNullable<RerailDaemonOptions["recordCheck"]>): boolean {
    try {
      if (check.holdsHome()) return false;
    } catch {
      return false;
    }
    clearInterval(this.#recordCheck);
    this.#recordCheck = undefined;
    process.stderr.write(`rerail daemon: this daemon (pid ${process.pid}) no longer holds the Rerail home at ${check.home}: it was moved `
      + `or removed. The daemon stops writing ${stateFile}; end it, then run rerail daemon start.\n`);
    return true;
  }

  /** Writes `text` to `stateFile` again unless the file holds it, while this daemon holds its home (`check.holdsHome`). */
  async #restoreRecord(stateFile: string, text: string, check: NonNullable<RerailDaemonOptions["recordCheck"]>): Promise<void> {
    if (this.#closed || this.#recordCheck === undefined || this.#lostHome(stateFile, check)) return;
    const found = await readFile(stateFile, "utf8").catch(() => undefined);
    if (found === text) return;
    try {
      await replaceFile(stateFile, text, { mode: 0o600 });
      process.stderr.write(`rerail daemon: ${stateFile} ${foundInstead(found)}; it holds this daemon's (pid ${process.pid}) again\n`);
    } catch (error) {
      process.stderr.write(`rerail daemon: could not write ${stateFile} again: ${errorText(error)}\n`);
    }
  }

  /**
   * Moves the rule provenance that audits recorded before the upgrade hold inline, a batch per short transaction while
   * the daemon serves (`rule-provenance-move.ts`), so no open holds the write lock for the whole history. The move runs
   * on a worker thread, so this thread keeps answering through its batches. It finds nothing to move on a file it has
   * already moved, and starts no thread then. A failure goes to the daemon log with its stack, and the next start tries
   * again; a stop is no failure and logs nothing. The audits read the same either way.
   */
  #startProvenanceMove(): void {
    const stop = new AbortController();
    const done = moveRuleProvenancesInWorker(this.#databasePath, stop.signal).then(() => undefined, (error: unknown) => {
      process.stderr.write(`rerail daemon: moving audit rule provenance failed: ${errorStack(error)}\n`);
    });
    this.#provenanceMove = { stop, done };
  }

  state(): DaemonState {
    return {
      pid: process.pid,
      host: this.host,
      port: this.port,
      url: this.url,
      version: this.#options.version,
      databasePath: this.#databasePath,
      kernelSocketPath: this.kernelSocketPath,
      ui: this.#ui,
      startedAt: this.startedAt,
      packageRoot: PACKAGE_ROOT,
      workspaceRoot: this.#workspaceRoot,
      nativeToken: this.#nativeToken,
      accessToken: this.#accessToken,
      readsSpelling: true,
      ...(this.#portTaken === undefined ? {} : { portTaken: this.#portTaken }),
      ...(this.#tlsFingerprint256 === undefined ? {} : { tlsFingerprint256: this.#tlsFingerprint256 }),
      ...(this.#options.remoteRefused === undefined ? {} : { remoteRefused: this.#options.remoteRefused }),
      ...(this.#untakenFolder === undefined ? {} : { untakenFolder: this.#untakenFolder }),
    };
  }

  /**
   * A one-time code for a dashboard link to this daemon (`dashboardLink`) that this process opens itself (the tray),
   * for a browser of the person's own: no other process sees it, so it remembers the browser it connects.
   */
  dashboardCode(): string {
    return this.#accessCodes.issue({ remember: true });
  }

  health(): DaemonHealth {
    const model = modelStatus();
    return {
      status: "ok",
      version: this.#options.version,
      pid: process.pid,
      uptimeMs: Date.now() - this.startedAt,
      database: {
        path: this.#databasePath,
        exists: existsSync(this.#databasePath),
        ...(this.#engineService.databaseDamageObserved() ? { damageObserved: true } : {}),
      },
      native: this.#native,
      model,
      healthy: this.#native.ok && model.ok,
      ui: this.#ui,
      workspaceRoot: this.#workspaceRoot,
      installedAt: this.#stores.installedAt(),
      experiments: enabledExperiments(),
      update: this.#updateChecks?.newest() ?? null,
      updateChannel: this.#options.updateChannel?.() ?? null,
      gitStarts: gitStartCounts(),
    };
  }

  /**
   * Every repository Rerail knows on this machine, in the dashboard's order, with how many of its rules run: only its
   * key, name, whether it is set up, its start state and its counts, the fields `repositoryRulesVersionReader` covers.
   * The answer is counted again only once any process changed the repositories or their rules, or the installed packs
   * changed (the cached catalog is another object): a session recording its work changes neither, so a caller that
   * asks every few seconds costs one read of the rule settings while only sessions run. A repository's aliases,
   * checkouts and gitignore setting are not in the answer, since a change to them would not count it again. Before the
   * database exists there is no repository, and asking does not create it.
   */
  repositories(): readonly TrayRepository[] {
    if (!existsSync(this.#databasePath)) return [];
    this.#repositoriesVersion ??= repositoryRulesVersionReader(this.#stores.database());
    const version = this.#repositoriesVersion();
    const catalog = this.#stores.ruleCatalog();
    const read = this.#repositoriesRead;
    if (read !== undefined && read.version === version && read.catalog === catalog) return read.list;
    const list = repositoriesWithRuleCounts(this.#stores).map(({ repository, counts }) => ({
      key: repository.repositoryKey,
      name: repository.name,
      setUp: repository.setUp,
      state: repository.state,
      total: counts.total,
      on: counts.on,
    }));
    this.#repositoriesRead = { version, catalog, list };
    return list;
  }

  /**
   * Closes every checkout runtime no session uses (`EngineService.closeUnusedRuntimes`), settling once their memory was
   * collected: the heap watch asks it before it restarts the daemon at its ceiling.
   */
  async closeUnusedRuntimes(): Promise<void> {
    await this.#engineService.closeUnusedRuntimes();
  }

  async close(): Promise<void> {
    if (this.#closed) return;
    this.#closed = true;
    clearInterval(this.#recordCheck);
    this.#engineService.untaken.close();
    this.#updateChecks?.stop();
    // A write in flight lands before the state file is removed below, never after.
    await this.#recordChecked;
    clearInterval(this.#scopeReleaseTimer);
    try {
      await this.#statusLines?.stop();
      this.#provenanceMove?.stop.abort();
      await this.#provenanceMove?.done;
      // Pruning stops first: a remote sink that fails to stop must not leave a pass free to commit after close begins.
      await this.#checkoutPruning?.stop();
      await this.#homeRulesSync?.stop();
      await this.#remoteSink?.stop();
      await closeHttpServer(this.#server);
    } finally {
      try {
        // Before the database closes: the last connection to close removes the log, which no sync may hold open then.
        await this.#historySync?.stop();
        await this.#nativeServer.close();
        await this.#engineService.close();
      } finally {
        this.#worktreeWalks.close();
        await this.#mergeAssist?.stop();
        // Once the sessions have closed, which list nested checkouts no more: a checkout's submodules asked again off
        // the thread end here, with their Git.
        await stopAskingSubmodules();
        this.#stores.close();
        if (this.#options.stateFile !== undefined) await this.#removeOwnRecord(this.#options.stateFile);
        // Last, once nothing of this daemon is open and its record is gone. Where a step above threw, the process's exit
        // gives the lock up instead.
        this.#options.homeLease?.release();
      }
    }
  }

  /**
   * Removes `stateFile` while it holds what this daemon wrote, and leaves anything else: a home moved away and made again
   * at its path while this daemon ran can have a daemon of its own, whose record names it.
   */
  async #removeOwnRecord(stateFile: string): Promise<void> {
    if (this.#recordText === undefined) return;
    const found = await readFile(stateFile, "utf8").catch(() => undefined);
    if (found === this.#recordText) await rm(stateFile, { force: true });
  }
}

/**
 * Page files with an SPA fallback: a path that escapes the UI root names no file there, so one with an extension is
 * 404 and one without gets the shell like any client route. Every URL the page uses is unversioned (`/app.js`,
 * `/render/*.js`), so nothing may be cached past a revalidation: a browser that kept `app.js` for a year would run the
 * previous release's page, or in `--dev` miss every edit. The validator is a stat, so the common answer is a bodyless
 * 304.
 */
async function serveStatic(pathname: string, headOnly: boolean, uiRoot: string, ifNoneMatch: string | undefined): Promise<Response> {
  const notFound = () => Response.json({ error: "not-found" }, { status: 404 });
  const relative = normalize(decodeURIComponent(pathname)).replace(/^([/\\])+/, "");
  const candidate = resolve(uiRoot, relative);
  const inside = candidate === uiRoot || candidate.startsWith(uiRoot + sep);
  let target = inside ? candidate : undefined;
  if (target !== undefined) {
    const info = await stat(target).catch(() => undefined);
    if (info === undefined || !info.isFile()) target = undefined;
  }
  // Client-side routes have no file; a request that names no extension gets the SPA shell.
  if (target === undefined) {
    if (extname(relative) !== "") return notFound();
    target = join(uiRoot, "index.html");
  }
  const info = await stat(target).catch(() => undefined);
  if (info === undefined) return notFound();
  const etag = `W/"${info.size.toString(16)}-${Math.trunc(info.mtimeMs).toString(16)}"`;
  const contentType = CONTENT_TYPES[extname(target)] ?? "application/octet-stream";
  // The page holds a write-capable API origin: no framing (clickjacking) and no MIME sniffing.
  const headers: Record<string, string> = {
    "content-type": contentType,
    "cache-control": "no-cache",
    "x-content-type-options": "nosniff",
    etag,
    ...(contentType.startsWith("text/html")
      ? { "content-security-policy": "frame-ancestors 'none'", "x-frame-options": "DENY" }
      : {}),
  };
  if (ifNoneMatch?.split(",").some(candidate => candidate.trim() === etag)) return new Response(null, { status: 304, headers });
  const full = { ...headers, "content-length": String(info.size) };
  if (headOnly) return new Response(null, { status: 200, headers: full });
  return new Response(Readable.toWeb(createReadStream(target)) as unknown as ReadableStream, { status: 200, headers: full });
}

/** Parsed `--flag` / `--option value` arguments; every name is validated against the accepted sets. */
export interface ParsedArguments {
  flags: ReadonlySet<string>;
  options: ReadonlyMap<string, string>;
}

export function parseArguments(
  argv: readonly string[],
  accepted: { flags: readonly string[]; options: readonly string[] },
  unknownMessage: (argument: string) => string,
): ParsedArguments {
  const flags = new Set<string>();
  const options = new Map<string, string>();
  let index = 0;
  while (index < argv.length) {
    const argument = argv[index] ?? "";
    if (accepted.flags.includes(argument)) {
      flags.add(argument);
      index += 1;
      continue;
    }
    if (!accepted.options.includes(argument)) throw new Error(unknownMessage(argument));
    const value = argv[index + 1];
    if (value === undefined || value.startsWith("--")) throw new Error(`${argument} requires a value`);
    options.set(argument, value);
    index += 2;
  }
  return { flags, options };
}

interface DaemonArguments {
  host: string;
  publicHosts: readonly string[];
  port?: number;
  /** `--prefer-port`: the port of the daemon this one starts in place of ({@link RerailDaemonOptions.preferredPort}). */
  preferredPort?: number;
  dev: boolean;
  stateFile?: string;
  /** The checkout native sessions address (`--workspace-root`); the folder it runs in when absent. */
  workspaceRoot?: string;
  tls?: DaemonTlsFiles;
}

const LOOPBACK_BIND_HOSTS: readonly string[] = ["127.0.0.1", "localhost", "::1"];

/** Whether a daemon bound to `host` is reached from this computer alone. */
function loopbackBindHost(host: string): boolean {
  return LOOPBACK_BIND_HOSTS.includes(host.toLowerCase());
}

/**
 * Binding off loopback hands the write API to everything on the network, so it is an explicit
 * opt-in (`--allow-remote`), not a side effect of `--host`. Shared by `rerail start` and the daemon
 * itself, so the check holds for whichever launcher ran first.
 */
export function assertHostBindable(host: string, allowRemote: boolean): void {
  if (allowRemote || loopbackBindHost(host)) return;
  throw new Error(
    `--host ${host} is not a loopback address; every host on the network could then read and write this daemon. `
    + "Pass --allow-remote to bind it anyway, and --public-host <name> for each hostname it should answer to.",
  );
}

/** `--public-host a,b`: each entry is a bare hostname, checked case-insensitively against `Host`. */
export function parsePublicHosts(text: string | undefined): readonly string[] {
  return text === undefined ? [] : text.split(",").map(host => host.trim()).filter(host => host !== "");
}

/** The flags and options `parseDaemonTransport` reads; every launcher of the daemon accepts them. */
export const DAEMON_TRANSPORT_FLAGS: readonly string[] = ["--insecure-http"];
export const DAEMON_TRANSPORT_OPTIONS: readonly string[] = ["--tls-cert", "--tls-key"];

/**
 * Whether a daemon on `host` answering `publicHosts` serves https (`--tls-cert` and `--tls-key`, resolved to absolute
 * paths) or plain http. One reachable from other machines (bound off loopback, or answering a `--public-host`) must
 * not serve plain http unless `--insecure-http` says so: every request carries the access capability, which would
 * cross the network in clear. Shared by `rerail daemon start` and the daemon itself, like `assertHostBindable`.
 */
export function parseDaemonTransport(
  arguments_: ParsedArguments,
  host: string,
  publicHosts: readonly string[],
  platform: NodeJS.Platform = process.platform,
): Pick<DaemonLaunchOptions, "tls" | "insecureHttp"> {
  const certFile = arguments_.options.get("--tls-cert");
  const keyFile = arguments_.options.get("--tls-key");
  if ((certFile === undefined) !== (keyFile === undefined)) {
    throw new Error("--tls-cert and --tls-key go together: pass the certificate and its private key, both PEM files.");
  }
  const insecureHttp = arguments_.flags.has("--insecure-http");
  if (certFile !== undefined && keyFile !== undefined) {
    if (insecureHttp) throw new Error("--insecure-http contradicts --tls-cert and --tls-key; pass one or the other.");
    return { tls: { certFile: resolve(certFile), keyFile: resolve(keyFile) } };
  }
  if (insecureHttp) return { insecureHttp: true };
  const offLoopback = !LOOPBACK_BIND_HOSTS.includes(host.toLowerCase());
  if (!offLoopback && publicHosts.length === 0) return {};
  throw new Error(
    `${offLoopback ? `--host ${host}` : `--public-host ${publicHosts.join(",")}`} makes this daemon reachable from other machines, `
    + "and over plain http its access capability, sent with every request, would cross the network in clear. "
    + "Pass --tls-cert <cert.pem> --tls-key <key.pem> to serve https; a self-signed certificate works "
    + "(openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -days 365 -subj /CN=rerail "
    + `-keyout key.pem -out cert.pem, then ${privateKeyHint(platform)}). Pass --insecure-http instead only when the network in `
    + "between is already trusted, such as a container port published on the host's loopback.",
  );
}

/**
 * How to keep a new private key its owner's alone: mode bits elsewhere, and on Windows, which has none and no `chmod`,
 * an ACL that grants only the person's account, named as it is so the command runs in cmd and PowerShell alike.
 */
function privateKeyHint(platform: NodeJS.Platform): string {
  if (platform !== "win32") return "chmod 600 key.pem";
  let account = "<your account>";
  try {
    account = userInfo().username;
  } catch {
    // No user database entry: the placeholder stays.
  }
  return `icacls key.pem /inheritance:r /grant:r "${account}:R"`;
}

/**
 * A TLS private key file this account reads, which parses as a key, that the daemon may not serve with because other
 * accounts can read it too. Its message names the key and the command that makes it its owner's alone.
 */
export class TlsKeyExposedError extends Error {
  override readonly name = "TlsKeyExposedError";
}

/**
 * A TLS private key file that is empty or does not parse as a private key (`unparsedLine`), whether only its owner
 * reads it or others can too (`loadDaemonTls`). The daemon serves this computer alone on it, as on a key others can
 * read, so hooks keep recording; its message names the file and what it must hold, and then, when others can read it,
 * says so as `TlsKeyExposedError`'s does. Node's https server reads an empty key as no key: it would listen, say https,
 * and fail every handshake.
 */
export class TlsKeyUnparsedError extends Error {
  override readonly name = "TlsKeyUnparsedError";
}

/**
 * The PEM files `tls` names, read once at start. The private key must be its owner's alone (`openToOthers`): a key
 * other users can read lets any of them impersonate the daemon, so a key with any group or other permission is refused,
 * as ssh refuses one, and on Windows, which has no mode bits, a key whose ACL lets any account beyond the person,
 * SYSTEM and Administrators read it, as OpenSSH for Windows refuses one. A key outside the profile folder, under
 * `C:\certs` say, inherits an ACL that lets every local user read it. A key file this account reads, which parses as a
 * private key, and others can read too is a `TlsKeyExposedError`, on which the daemon serves this computer alone
 * (`serveRerailDaemon`), when the certificate would serve with it (`certificateServes`). A key file this account reads
 * that is empty or does not parse, such as one that holds the certificate, is a `TlsKeyUnparsedError`, on which the
 * daemon serves this computer alone too: when only its owner reads it, and when others can read it too beside a
 * certificate the start would take, its line then saying both. A key others can read that is no file this account can
 * read (a folder, a FIFO, a file this account may not read, one another program holds with a lease or an oplock, one
 * larger than any key) or that the certificate would not serve with, a key whose readers cannot be read (a missing or
 * misspelled one), and a key only its owner reads that cannot be read (a folder, a file this account may not read), is
 * a mistake in the command and stops the start within seconds. So does a certificate that is empty or does not parse
 * (`refuseUnparsed`), in a line that names the file. On Unix, `readTlsPem` also refuses an input that is not a regular
 * file or pipe, a pipe with no writer, or a pipe whose writer does not finish within the read deadline. `access` is for tests.
 */
export async function loadDaemonTls(tls: DaemonTlsFiles, access: AccessReader = {}): Promise<DaemonTlsMaterial> {
  let others: string | undefined;
  try {
    others = await openToOthers(tls.keyFile, access);
  } catch (error) {
    // Unread is refused, as a key others can read is: the daemon would otherwise serve with it unchecked.
    throw new Error(`Could not read who may read ${tls.keyFile}: ${errorText(error)}`, { cause: error });
  }
  if (others !== undefined) {
    // A function, so a `$` in the key's path is never read as a replacement pattern.
    const hint = privateKeyHint(access.platform ?? process.platform).replace("key.pem", () => `"${tls.keyFile}"`);
    throw await refusedKey(tls, `${tls.keyFile} ${others}; a TLS private key must be readable by its owner only: ${hint}`);
  }
  const [cert, key] = await readTlsPem([{ file: tls.certFile, kind: CERTIFICATE_FILE }, { file: tls.keyFile, kind: PRIVATE_KEY_FILE }]);
  // The certificate first: one the start would refuse beside a good key is refused now, not once the key is fixed.
  refuseUnparsed(CERTIFICATE_FILE, tls.certFile, cert);
  refuseUnparsed(PRIVATE_KEY_FILE, tls.keyFile, key);
  return { cert, key };
}

/**
 * What a TLS file is called, what it must hold, the parse that stands for the one its text meets at start, and what a
 * file that fails it throws.
 */
interface TlsFileKind {
  readonly name: string;
  readonly holds: string;
  readonly parse: (text: string) => unknown;
  readonly refused: (message: string) => Error;
}

// The key is parsed as the https server parses it, so every key a server took before is taken still; the certificate
// as `RerailDaemon.start` parses it for its fingerprint, which refused any other before.
const PRIVATE_KEY_FILE: TlsFileKind = {
  name: "TLS private key", holds: "a PEM private key", parse: key => createSecureContext({ key }), refused: message => new TlsKeyUnparsedError(message),
};
const CERTIFICATE_FILE: TlsFileKind = {
  name: "TLS certificate", holds: "a PEM X.509 certificate", parse: pem => new X509Certificate(pem), refused: message => new Error(message),
};

/**
 * One line that names `file` and says what is wrong when `text`, read from it, is empty or does not parse as `kind`;
 * undefined when it parses. The line says the file could not be read as what it must hold, which stays true of a key
 * that needs a passphrase.
 */
function unparsedLine(kind: TlsFileKind, file: string, text: string): string | undefined {
  if (text === "") return `The ${kind.name} ${file} is empty: it must hold ${kind.holds}`;
  try {
    kind.parse(text);
    return undefined;
  } catch (error) {
    return `The ${kind.name} ${file} could not be read as ${kind.holds}: ${errorText(error)}`;
  }
}

/** Throws `kind.refused` with `unparsedLine`'s line, when it has one. */
function refuseUnparsed(kind: TlsFileKind, file: string, text: string): void {
  const line = unparsedLine(kind, file, text);
  if (line !== undefined) throw kind.refused(line);
}

/**
 * What a start whose key others can read throws, when the key is a file this account reads (`readKeyFile`) beside a
 * certificate that would serve with it (`certificateServes`): `TlsKeyExposedError` for a private key and
 * `TlsKeyUnparsedError` for a file that holds none (`servedAlone`), on each of which the daemon serves this computer
 * alone; else `refusal`, main's message for this command line. On Windows a Node child opens the two files first
 * (`openedInChild`). When its open was still waiting at its bound, the start refuses; when it never got to open them,
 * the refusal says why on a line of its own, since the person would otherwise expect the daemon on loopback.
 */
async function refusedKey(tls: DaemonTlsFiles, refusal: string): Promise<Error> {
  const child = process.platform === "win32" ? await openedInChild([tls.keyFile, tls.certFile]) : OPENED;
  if (child.kind !== "opened") return new Error(child.kind === "held" ? refusal : `${refusal}\n${child.why}`);
  const key = await readKeyFile(tls.keyFile);
  return key !== undefined && (await certificateServes(tls.certFile, key)) ? servedAlone(key, refusal) : new Error(refusal);
}

/** A key file others can read, as this account read it: a private key, or the line saying it is empty or holds none. */
type KeyFile = { readonly kind: "key"; readonly key: Buffer } | { readonly kind: "unparsed"; readonly line: string };

/**
 * The error on which the daemon serves this computer alone for `key`, a file others can read as `refusal` says. For a
 * file that holds no key, its one line first names the file and says so, then gives `refusal`.
 */
function servedAlone(key: KeyFile, refusal: string): Error {
  return key.kind === "key" ? new TlsKeyExposedError(refusal) : new TlsKeyUnparsedError(`${key.line}; ${refusal}`);
}

/**
 * What `path` holds, read once (`readWithoutWaiting`), when it is a regular file this account reads: the key, when it
 * parses as a private key; else the line `unparsedLine` gives it, empty or no key (text, the certificate, a key that
 * needs a passphrase). Undefined for a folder, a FIFO, a file this account may not read or another program holds with a
 * lease, one larger than any key, and one the https server would read though `createPrivateKey` does not.
 */
async function readKeyFile(path: string): Promise<KeyFile | undefined> {
  const text = await readWithoutWaiting(path).catch(() => undefined);
  if (text === undefined) return undefined;
  try {
    createPrivateKey(text);
    return { kind: "key", key: text };
  } catch {
    const line = unparsedLine(PRIVATE_KEY_FILE, path, text.toString("utf8"));
    return line === undefined ? undefined : { kind: "unparsed", line };
  }
}

/**
 * Whether the certificate at `certFile` would serve https with `key`, checked as an https start checks the two (the read
 * in `loadDaemonTls`, then `RerailDaemon.start`'s parse and the server's pairing), for a start whose key others can read,
 * which serves with neither. A key file that holds no key pairs with nothing: its certificate need only be one the
 * start would take, as beside such a key only its owner reads. A certificate that cannot be read, holds no certificate
 * or is not `key`'s throws what that start throws for it beside a private key, naming a folder, whose read error names
 * no file. A file `readWithoutWaiting` does not read (a FIFO, one another program holds with a lease, one larger than
 * any certificate) serves nothing.
 */
async function certificateServes(certFile: string, key: KeyFile): Promise<boolean> {
  const cert = (await readWithoutWaiting(certFile))?.toString("utf8");
  if (cert === undefined) return false;
  refuseUnparsed(CERTIFICATE_FILE, certFile, cert);
  if (key.kind === "key") createSecureContext({ cert, key: key.key });
  return true;
}

/**
 * The most a refused start reads of its key or certificate. A PEM private key, or a certificate with its chain, takes a
 * few kilobytes, so a larger file is no key or certificate a person serves with: it gets the key's refusal, unread past
 * this bound, so a file of gigabytes is refused as fast as a missing one.
 */
const REFUSED_TLS_FILE_MAX_BYTES = 1024 * 1024;

/**
 * Opens for reading without waiting (`O_NONBLOCK`). Where another program holds a lease on the file, as Samba's kernel
 * oplocks and an NFS server's delegations do on Linux, an open that waited would wait for the lease to break, 45 s by
 * default, past `rerail daemon start`'s 15 s wait; this one fails at once (`EAGAIN`). A FIFO opens without waiting for
 * a writer. Windows has no `O_NONBLOCK`: undefined there, it adds nothing, and `openedInChild` waits in its place.
 */
const OPEN_WITHOUT_WAITING = constants.O_RDONLY | (constants.O_NONBLOCK ?? 0);

/**
 * What a refused start's Node child did with the key and the certificate on Windows (`openedInChild`): opened them, or
 * failed to, in time; began but was still in an open at its bound; or never got to open them, with the line a refusal
 * then adds.
 */
type ChildOpen = { readonly kind: "opened" } | { readonly kind: "held" } | { readonly kind: "unstarted"; readonly why: string };

const OPENED: ChildOpen = { kind: "opened" };
const HELD: ChildOpen = { kind: "held" };

/** A child that never got to open the files: why the daemon does not serve this computer meanwhile, as a sentence. */
function unstarted(why: string): ChildOpen {
  return { kind: "unstarted", why: `This daemon would serve this computer alone meanwhile, but the Node process that opens the key and the certificate for it first ${why}.` };
}

/**
 * How long a refused start waits on Windows for its Node child to begin, from the spawn (`openedInChild`). A Node start
 * takes about 40 ms on a quiet machine, and its 95th percentile reached 3.5 s on a laptop busy with coding agents. A
 * child that has not begun within 10 s leaves too little of `rerail daemon start`'s 15 s wait for a daemon on loopback.
 */
const CHILD_START_WAIT_MS = 10_000;

/** How long the child's opens of the key and the certificate may wait, from the moment it begins them (`openedInChild`). */
const CHILD_OPEN_WAIT_MS = 2_000;

/** How long a refused start waits for its Node child to exit once it has ended it: milliseconds, even in an open. */
const CHILD_END_WAIT_MS = 1_000;

/**
 * The child's own pipe, past its stdin, stdout and stderr, which go nowhere: where it says it began and that it is
 * done (`CHILD_OPEN`). A preload in the person's NODE_OPTIONS runs in the child before its script and may print on
 * stdout or stderr; what it prints never reaches this pipe, so it never speaks for the child.
 */
const CHILD_PIPE_FD = 3;

/**
 * The child's work: say it began, open each file named after its script to read it and close it, then say it is done;
 * the daemon reports what an open throws. The writes are synchronous, so the first leaves before an open that waits.
 */
const CHILD_OPEN = `const fs = require('node:fs'); fs.writeSync(${CHILD_PIPE_FD}, 'b'); for (const file of process.argv.slice(1)) { try { fs.closeSync(fs.openSync(file, 'r')); } catch {} } fs.writeSync(${CHILD_PIPE_FD}, 'd');`;

/**
 * Windows: what one Node child did when asked to open `files` to read them. Windows has no open that skips another
 * program's oplock: one that caches writes, as Windows' SMB server holds for a client caching the file, holds every
 * open that reads it until its holder acknowledges the break, and a holder that never does holds it until it closes the
 * file. The child's open waits in the daemon's place: an open waiting in the daemon itself would keep its process from
 * exiting until the holder lets go, long after `rerail daemon start` stopped waiting. The opens get
 * `CHILD_OPEN_WAIT_MS` from the moment the child says on its own pipe (`CHILD_PIPE_FD`) that it began, so a busy
 * machine's slow Node start does not eat into them, and the start gets `CHILD_START_WAIT_MS`; a child past either bound
 * is ended. Only what the child says there counts, never what a preload prints. A child that cannot be spawned,
 * or ends before it began, never leads to an open in the daemon. Once the child's opens are through, any break is
 * acknowledged, and the daemon's own open does not wait.
 */
async function openedInChild(files: readonly string[]): Promise<ChildOpen> {
  const found = nodeForChildren();
  if ("missing" in found) return unstarted(`could not start: ${found.missing}`);
  let child: ReturnType<typeof spawn>;
  try {
    // Its stdin, stdout and stderr go nowhere; the pipe at index `CHILD_PIPE_FD` is what it says.
    child = spawn(found.node, ["-e", CHILD_OPEN, ...files], { stdio: ["ignore", "ignore", "ignore", "pipe"] });
  } catch (error) {
    return unstarted(`could not start: ${errorText(error)}`);
  }
  const exited = new Promise(resolve => {
    child.once("exit", resolve);
    child.once("error", resolve);
  });
  try {
    return await childOpen(child);
  } finally {
    // One that said it is done ends by itself; one still starting, or in an open, is ended here, and the start goes on
    // once it has exited, so nothing it started outlives it, or after `CHILD_END_WAIT_MS` at most.
    child.kill();
    await Promise.race([exited, new Promise(resolve => setTimeout(resolve, CHILD_END_WAIT_MS).unref())]);
  }
}

/** What `child` did (`openedInChild`): said it was done, ran out of time in an open after it began, or never began. */
async function childOpen(child: ReturnType<typeof spawn>): Promise<ChildOpen> {
  let timer: NodeJS.Timeout | undefined;
  try {
    return await new Promise<ChildOpen>(resolve => {
      timer = setTimeout(resolve, CHILD_START_WAIT_MS, unstarted(`did not start within ${CHILD_START_WAIT_MS / 1_000} s`));
      child.on("error", error => resolve(unstarted(`could not start: ${error.message}`)));
      // Only after all its output, so a child that said it is done counts as done however soon it ends.
      child.on("close", code => resolve(unstarted(`ended (exit code ${code ?? "none"}) before it opened them`)));
      // Unset when the spawn failed for want of file handles (EMFILE), which `error` answers.
      const pipe = child.stdio?.[CHILD_PIPE_FD];
      if (!(pipe instanceof Readable)) return;
      // A failed read only ends its output, which `close` or a bound then answers; unheard, it would throw here.
      pipe.on("error", () => undefined);
      // Only the child's own script writes to its pipe: "b" as it begins its opens, then "d" once they are through.
      let said = "";
      pipe.on("data", (chunk: Buffer) => {
        said += chunk.toString();
        if (said === "bd") resolve(OPENED);
        else if (said === "b") {
          clearTimeout(timer);
          timer = setTimeout(resolve, CHILD_OPEN_WAIT_MS, HELD);
        }
      });
    });
  } finally {
    clearTimeout(timer);
  }
}

/**
 * What the file at `path` holds: opened once without waiting (`OPEN_WITHOUT_WAITING`), then checked and read through
 * that handle, so the file checked is the file read. Undefined for a file another program holds under a lease, for a
 * path that is no regular file or folder (a FIFO, a device), which is never read, and for a file larger than
 * `REFUSED_TLS_FILE_MAX_BYTES`, of which no more than that is read. Throws what opening the path throws, and what
 * reading it throws (a folder's `EISDIR`) with the path added, as an error of the open names it.
 */
async function readWithoutWaiting(path: string): Promise<Buffer | undefined> {
  const handle = await open(path, OPEN_WITHOUT_WAITING).catch((error: unknown) => {
    if ((error as NodeJS.ErrnoException).code === "EAGAIN") return undefined;
    throw error;
  });
  if (handle === undefined) return undefined;
  try {
    const found = await handle.stat();
    return found.isFile() || found.isDirectory() ? await readAtMost(handle, REFUSED_TLS_FILE_MAX_BYTES) : undefined;
  } catch (error) {
    throw new Error(`${errorText(error)} '${path}'`, { cause: error });
  } finally {
    await handle.close();
  }
}

/** What `handle` holds from its start, reading at most `limit` bytes and one: undefined past `limit`. */
async function readAtMost(handle: FileHandle, limit: number): Promise<Buffer | undefined> {
  const buffer = Buffer.alloc(limit + 1);
  let filled = 0;
  let bytesRead = -1;
  while (bytesRead !== 0 && filled < buffer.length) {
    ({ bytesRead } = await handle.read(buffer, filled, buffer.length - filled, filled));
    filled += bytesRead;
  }
  return filled > limit ? undefined : buffer.subarray(0, filled);
}

/** The SHA-256 fingerprint of the first certificate in `pem`, the one a TLS server presents as its own. */
function certificateFingerprint(pem: string): string {
  try {
    return new X509Certificate(pem).fingerprint256;
  } catch (error) {
    throw new Error(`The TLS certificate is not a PEM X.509 certificate: ${errorText(error)}`);
  }
}

function parseDaemonArguments(argv: readonly string[]): DaemonArguments {
  const { flags, options } = parseArguments(
    argv,
    { flags: ["--dev", "--allow-remote", ...DAEMON_TRANSPORT_FLAGS], options: ["--host", "--port", "--prefer-port", "--state-file", "--workspace-root", "--public-host", ...DAEMON_TRANSPORT_OPTIONS] },
    (argument) => `Unknown daemon argument: ${argument}`,
  );
  const host = options.get("--host") ?? DEFAULT_DAEMON_HOST;
  assertHostBindable(host, flags.has("--allow-remote"));
  const publicHosts = parsePublicHosts(options.get("--public-host"));
  const { tls } = parseDaemonTransport({ flags, options }, host, publicHosts);
  const stateFile = options.get("--state-file");
  const workspaceRoot = options.get("--workspace-root");
  return {
    host,
    publicHosts,
    ...portArguments(options),
    dev: flags.has("--dev"),
    ...(stateFile === undefined ? {} : { stateFile: resolve(stateFile) }),
    ...(workspaceRoot === undefined ? {} : { workspaceRoot: resolve(workspaceRoot) }),
    ...(tls === undefined ? {} : { tls }),
  };
}

/** `--port` and `--prefer-port`, each where it was given. */
function portArguments(options: ReadonlyMap<string, string>): Pick<DaemonArguments, "port" | "preferredPort"> {
  const port = options.get("--port");
  const preferred = options.get("--prefer-port");
  return {
    ...(port === undefined ? {} : { port: parsePort(port) }),
    ...(preferred === undefined ? {} : { preferredPort: parsePort(preferred) }),
  };
}

export function parsePort(text: string): number {
  const port = Number(text);
  if (!Number.isInteger(port) || port < 0 || port > 65_535) throw new Error(`Invalid port: ${text}`);
  return port;
}

async function packageVersion(): Promise<string> {
  const manifestPath = join(PACKAGE_ROOT, "package.json");
  const manifest = JSON.parse(await readFile(manifestPath, "utf8")) as { version?: unknown };
  return typeof manifest.version === "string" ? manifest.version : "0.0.0";
}

/**
 * What starts the daemon with besides its arguments: what the process entry point (`src/cli/daemon-entry.ts`) supplies
 * from the layers above the daemon, the record check of the home's one daemon, which only `runHomeDaemon` sets, and why
 * it serves this computer alone, which only `serveRerailDaemon`'s loopback restart sets. `tray` starts the tray icon
 * for the daemon once it listens (`startDaemonTray`), and is closed with it: the process's daemon alone has one, never
 * a `RerailDaemon` a test or a check constructs. `openPage` is the dashboard's browser specs' alone
 * (`e2e/support/opener-daemon.ts`); the product's entry point passes none, and the daemon opens with its own opener.
 */
type RerailDaemonServices = Pick<
  RerailDaemonOptions,
  "codingAgents" | "publishedRulePacks" | "lateChecked" | "updateChecks" | "statusLines" | "recordCheck" | "homeLease" | "remoteRefused" | "openPage"
> & { tray?: (daemon: TrayDaemon) => TrayHandle | undefined };

/**
 * Runs the daemon (`serveRerailDaemon`) as the one daemon of its Rerail home, whatever the build. It takes the home's
 * daemon lock before anything opens a store or binds a pipe, a socket or a port, so a second daemon stops here naming
 * the first: two starts at once, or a start whose wait for a slow daemon ran out, could otherwise leave two, one holding
 * the port and the other the one daemon.json names. Only the holder keeps daemon.json (`recordCheck`): two daemons
 * that each did would write over each other. The daemon gives the lock up at the end of its close (`homeLease`), and
 * the lock goes with the process however else it ends; an exit also removes the holder's record beside it. A loopback
 * restart for a TLS key it may not serve with runs in this process and keeps the lock. A restart at the heap ceiling
 * closes the daemon, so the home is free before it launches the next daemon, whatever this process does before it exits.
 * From the lock to the end of its start, the record beside the lock says it is starting (`homeDaemonStarting`), so a
 * start that finds it then waits for it rather than taking it for a daemon that does not answer or launching a second
 * one.
 */
export async function runHomeDaemon(argv: readonly string[], services: Omit<RerailDaemonServices, "remoteRefused"> = {}): Promise<void> {
  const home = defaultRerailHome();
  const homeLock = await holdHomeDaemonLock(home, holderAnswers(home));
  if (homeLock === undefined) return await serveRerailDaemon(argv, services);
  process.once("exit", () => homeLock.release());
  await serveRerailDaemon(argv, {
    ...services,
    recordCheck: { everyMs: RECORD_CHECK_MS, home, holdsHome: () => homeLock.holdsHome() },
    homeLease: homeLock,
  });
  // Its start is over: it has recorded itself, said where it listens, and its one thread is free to answer. Until now
  // its record beside the lock said it was starting, and a start that found it waited for this.
  homeLock.started();
}

/**
 * Whether the process the home's lock record names is the daemon daemon.json records, answering as it does to a start
 * (`lookupDaemon`, its record's proof and its health) within the bound given.
 */
function holderAnswers(home: string): HolderRuns {
  return async (pid, withinMs) => {
    const lookup = await lookupDaemon(home, undefined, withinMs);
    return lookup.status === "running" && lookup.health.pid === pid;
  };
}

/**
 * The daemon flags and options (each followed by its value) that make it reachable from other machines: where it binds
 * and answers, and every transport one (`DAEMON_TRANSPORT_FLAGS`, `DAEMON_TRANSPORT_OPTIONS`), so one added there is
 * left out of a loopback daemon's arguments too.
 */
const REMOTE_FLAGS: readonly string[] = ["--allow-remote", ...DAEMON_TRANSPORT_FLAGS];
const REMOTE_OPTIONS: readonly string[] = ["--host", "--public-host", ...DAEMON_TRANSPORT_OPTIONS];

/** `argv` without the flags and options that make a daemon reachable from other machines: a loopback daemon's. */
export function loopbackArguments(argv: readonly string[]): string[] {
  const kept: string[] = [];
  for (let index = 0; index < argv.length; index += 1) {
    const argument = argv[index] ?? "";
    if (REMOTE_OPTIONS.includes(argument)) index += 1;
    else if (!REMOTE_FLAGS.includes(argument)) kept.push(argument);
  }
  return kept;
}

/** What daemon.log, `rerail daemon start` and `rerail status` say of a daemon that serves this computer alone. */
export function loopbackOnlyNotice(reason: string): string {
  return `This daemon serves this computer alone, over plain http on loopback, until its TLS key is fixed: ${reason}`;
}

/** The daemon argument that names why a daemon serves this computer alone, as its loopback restart leaves it. */
const REMOTE_REFUSED = "--remote-refused";

/** The arguments of a daemon that serves this computer alone for `reason`: `argv`'s loopback ones, then why. */
export function loopbackCommandLine(argv: readonly string[], reason: string): string[] {
  return [...loopbackArguments(argv), REMOTE_REFUSED, reason];
}

/** Why a daemon started with `argv` serves this computer alone (`--remote-refused <why>`), and its other arguments. */
export function remoteRefusal(argv: readonly string[]): { argv: string[]; reason: string } | undefined {
  const at = argv.indexOf(REMOTE_REFUSED);
  const reason = at === -1 ? undefined : argv[at + 1];
  return reason === undefined ? undefined : { argv: [...argv.slice(0, at), ...argv.slice(at + 2)], reason };
}

/**
 * The daemon process: `runRerailDaemon`, except that a TLS key it may not serve with (`TlsKeyExposedError`), which keeps
 * it from serving https and from other machines, no longer keeps it from this one. The daemon starts again without the
 * options that reach other machines (`serveLoopback`): on loopback, over http, as a daemon started with no options is,
 * so hooks keep recording and steering, and the state file, daemon.log, `rerail daemon start` and `rerail status` say
 * why (`loopbackOnlyNotice`). The refusal comes before anything is opened, so the second start begins from nothing. A
 * daemon launched with `--remote-refused`, as a restart of such a daemon is, serves this computer alone from the start.
 * Its caller supplies only the services of the layers above: why the daemon serves this computer alone is this
 * function's alone to say, so no caller can record a daemon other machines reach as one they cannot. A key that is
 * empty or no key (`TlsKeyUnparsedError`) is served on in the same way.
 */
export async function serveRerailDaemon(argv: readonly string[], services: Omit<RerailDaemonServices, "remoteRefused"> = {}): Promise<void> {
  const relaunched = remoteRefusal(argv);
  if (relaunched !== undefined) return await serveLoopback(relaunched.argv, relaunched.reason, services);
  try {
    await runRerailDaemon(argv, services);
  } catch (error) {
    if (!(error instanceof TlsKeyExposedError) && !(error instanceof TlsKeyUnparsedError)) throw error;
    await serveLoopback(argv, error.message, services);
  }
}

/**
 * Runs the daemon for this computer alone, for `reason`: with `argv` less what reaches other machines
 * (`loopbackArguments`), saying why on stderr, which is daemon.log, once for each start. The process takes the arguments
 * of such a daemon (`loopbackCommandLine`) as if it had been started with them, as the hook launcher runs a hook: a
 * restart at the heap ceiling relaunches the daemon with this process's arguments (`runRerailDaemon`), so the next
 * daemon serves this computer alone too, saying why, even once the key is fixed, until someone starts it again.
 */
async function serveLoopback(argv: readonly string[], reason: string, services: Omit<RerailDaemonServices, "remoteRefused">): Promise<void> {
  process.stderr.write(`rerail daemon: ${loopbackOnlyNotice(reason)}\n`);
  process.argv.splice(2, process.argv.length - 2, ...loopbackCommandLine(argv, reason));
  await runRerailDaemon(loopbackArguments(argv), { ...services, remoteRefused: reason });
}

/** The page the daemon serves: `--dev` serves the committed page straight from `ui/`, so an edit needs only a reload. */
function daemonPage(arguments_: DaemonArguments): { dev: boolean; uiRoot: string } {
  const dev = arguments_.dev || process.env.RERAIL_DEV === "1";
  const uiRoot = dev ? sourceUiRoot() : bundledUiRoot();
  if (!existsSync(join(uiRoot, "index.html"))) {
    throw new Error(`Rerail page is missing at ${uiRoot}; run npm run build:ui.`);
  }
  return { dev, uiRoot };
}

/** The daemon options its arguments set only when given: its port, the port it tries first, its state file and its TLS material. */
function optionalDaemonOptions(arguments_: DaemonArguments, tls: DaemonTlsMaterial | undefined): Pick<RerailDaemonOptions, "port" | "preferredPort" | "stateFile" | "tls"> {
  return {
    ...(arguments_.port === undefined ? {} : { port: arguments_.port }),
    ...(arguments_.preferredPort === undefined ? {} : { preferredPort: arguments_.preferredPort }),
    ...(arguments_.stateFile === undefined ? {} : { stateFile: arguments_.stateFile }),
    ...(tls === undefined ? {} : { tls }),
  };
}

/**
 * The arguments a daemon restarting itself (its heap ceiling, the tray's Restart) launches the next one with: its own
 * (`argv`, its entry script first), with the port it listens on to try first (`--prefer-port`) in place of any it was
 * given. A daemon started on any free port (`--port 0`, as OMP's and Pi's attach starts it) then comes back on the port
 * a dashboard link shown for it names, and one another program took meanwhile costs no failed restart.
 */
export function relaunchArguments(argv: readonly string[], port: number): string[] {
  const given = argv.indexOf("--prefer-port");
  const own = given === -1 ? argv : [...argv.slice(0, given), ...argv.slice(given + 2)];
  return [...own, "--prefer-port", String(port)];
}

/** What a started daemon says on stdout, which is daemon.log: where it listens, and what it runs with. */
function reportStart(daemon: RerailDaemon, leftovers: LeftoverChildFolders): void {
  const health = daemon.health();
  process.stdout.write(`rerail daemon ${health.version} listening at ${daemon.url} (pid ${process.pid})\n`);
  const { tlsFingerprint256 } = daemon.state();
  // What a browser shows for a self-signed certificate, to compare before accepting it.
  if (tlsFingerprint256 !== undefined) process.stdout.write(`TLS certificate SHA-256: ${tlsFingerprint256}\n`);
  process.stdout.write(`database: ${health.database.path}\n`);
  process.stdout.write(
    health.native.ok
      ? `native kernel: ok (version ${health.native.kernelVersion})\n`
      : `native kernel: unavailable: ${health.native.error}\n`,
  );
  process.stdout.write(`model: ${health.model.message}\n`);
  if (leftovers.removed.length > 0) process.stdout.write(`removed ${leftovers.removed.length} .rerail child folder(s) a stopped Rerail process left\n`);
  for (const { folder, error } of leftovers.failed) process.stdout.write(`could not remove ${folder}, which a stopped Rerail process left: ${error}\n`);
}

/**
 * The start's preparation waits for the daemon's first answer, so whatever started it is answered first. A session's
 * hook that launched the daemon (`SESSION_LAUNCH_VARIABLE`) did so from `workspaceRoot`, the folder of that session.
 */
function preparePrograms(databasePath: string, workspaceRoot: string, answered: Promise<void>): () => void {
  const launcher = (process.env[SESSION_LAUNCH_VARIABLE] ?? "") === "" ? undefined : workspaceRoot;
  return watchPreparations(defaultRerailHome(), startup => prepareRequestedPrograms(databasePath, startup ? { launcher } : undefined), answered);
}

/** What begins daemon.log's line when the start's read of the installed rule packs fails (`reportRulePacks`). */
export const RULE_PACKS_UNREAD = "rerail daemon: could not read the installed rule packs: ";

/**
 * Says in daemon.log which rule packs the daemon runs, and which it left out. Their rule files are read off the
 * daemon's thread (`withRuleFilesRead`), so it says so once those it has not read before are read, and the daemon
 * answers meanwhile. A pack whose files are still being read then is said to be so, not left out: it loads once read.
 */
async function reportRulePacks(): Promise<void> {
  const catalog = await withRuleFilesRead(() => loadRuleCatalog());
  const packs = [...catalog.packs.values()].map(pack => `${pack.id}@${pack.version ?? "unversioned"}`);
  process.stdout.write(`rule packs: ${packs.length === 0 ? "none installed" : packs.join(", ")}\n`);
  // A pack left out is otherwise only visible to someone who asks (`rerail packs list`, `GET /api/rule-packs`).
  for (const skipped of catalog.skipped) {
    const pack = `${skipped.packageName ?? skipped.path}${skipped.version === null ? "" : `@${skipped.version}`}`;
    process.stdout.write(skipped.beingRead === true ? `rule pack still being read: ${pack}; it loads once that read is done\n` : `rule pack left out: ${pack}: ${skipped.reason}\n`);
  }
}

async function runRerailDaemon(argv: readonly string[], services: RerailDaemonServices = {}): Promise<void> {
  const { tray, ...daemonServices } = services;
  const arguments_ = parseDaemonArguments(argv);
  // The launcher starts the daemon in the Rerail home and names the checkout it serves (`launchDaemonProcess`). Git is
  // looked for from that checkout, before anything runs Git, so its PATH entries are skipped as a hook skips them. Only
  // the daemon, which lives on, asks whether the home share is there: off the network that ask is pending about 21 s,
  // and it would keep a hook or a command alive that long after its work.
  const workspaceRoot = arguments_.workspaceRoot ?? process.cwd();
  prepareDaemonGit(workspaceRoot);
  const tls = arguments_.tls === undefined ? undefined : await loadDaemonTls(arguments_.tls);
  // Before anything opens a store: the main daemon is the machine's one main instance, and a second one stops
  // here naming the first. A checkout's daemon is a dev build with its own content store and skips this lock. Every
  // build, a checkout's included, takes the home's daemon lock before this, in `runHomeDaemon`.
  const build = isMainRerailBuild() ? currentRerailBuild() : undefined;
  const mainInstance = build?.kind === "main" ? acquireMainInstance(build) : undefined;
  const { dev, uiRoot } = daemonPage(arguments_);
  const databasePath = defaultRerailDatabasePath();
  // Read from the environment before anything starts, so a value it does not take stops the start, saying why.
  const memoryCeiling = daemonMemoryBytes();
  // The daemon answers every repository's hooks on one thread: the engine reads rule files off it (`rr-rule-reads.ts`).
  readRuleFilesInBackground();
  // The folders of `.rerail` children a daemon or command killed outright left behind: copies of source and findings.
  const leftovers = removeLeftoverChildFolders();
  // A signal (macOS, Linux) or a shutdown request (Windows, where `process.kill` ends a process without running any
  // handler) closes the daemon. `rerail daemon stop` kills a daemon that has not stopped within its wait.
  let shutdown = (): void => undefined;
  const daemon = await RerailDaemon.start({
    onShutdownRequest: () => shutdown(),
    version: await packageVersion(),
    databasePath,
    workspaceRoot,
    host: arguments_.host,
    publicHosts: arguments_.publicHosts,
    portFile: join(defaultRerailHome(), DAEMON_PORT_FILE),
    accessTokenFile: join(defaultRerailHome(), DAEMON_ACCESS_TOKEN_FILE),
    browserKeysFile: join(defaultRerailHome(), DAEMON_BROWSER_KEYS_FILE),
    uiRoot,
    dev,
    ...daemonServices,
    ...optionalDaemonOptions(arguments_, tls),
  });
  reportStart(daemon, leftovers);
  const stopPreparing = preparePrograms(databasePath, workspaceRoot, daemon.answered);
  let trayHandle: TrayHandle | undefined;
  const way = daemonExit({
    // The icon goes first, so it never offers a daemon that is closing.
    close: async () => {
      trayHandle?.close();
      stopPreparing();
      await daemon.close();
    },
    release: () => mainInstance?.release(),
    // Its own arguments, trying first the port it listens on, and the same launch as `rerail daemon start`, once this
    // daemon's port, socket and state are free.
    relaunch: () => {
      relaunchDaemon(relaunchArguments(process.argv.slice(1), daemon.port), join(defaultRerailHome(), DAEMON_LOG_FILE));
    },
    exit: code => process.exit(code),
    log: line => process.stderr.write(line),
  });
  shutdown = way.stop;
  // The icon is an extra: a tray that throws as it starts is logged, and the daemon serves on without one.
  try {
    trayHandle = tray?.({
      health: () => daemon.health(),
      repositories: () => daemon.repositories(),
      dashboardLink: (view, repository) => {
        const state = daemon.state();
        const page = new URL(state.url);
        if (repository !== undefined) page.searchParams.set("repository", repository);
        if (view !== undefined) page.hash = view;
        return dashboardLink(state, daemon.dashboardCode(), page.href);
      },
      loopback: loopbackBindHost(arguments_.host),
      restart: way.restart,
      stop: way.stop,
    });
  } catch (error) {
    process.stderr.write(`rerail tray: could not start: ${(error as Error).message}\n`);
  }
  process.once("SIGTERM", way.stop);
  process.once("SIGINT", way.stop);
  watchHeap({
    // What the daemon keeps for its checkouts' next sessions goes before a restart that would make every hook wait.
    relieve: () => daemon.closeUnusedRuntimes(),
    onCeiling: ({ used, limit }) => {
      process.stderr.write(`rerail daemon: heap at ${Math.round(used / 1e6)} MB of its ${Math.round(limit / 1e6)} MB limit; restarting before it runs out\n`);
      way.restart();
    },
  });
  // The engine's parsers run in this process: memory they take is outside the heap the watch above reads.
  watchResidentMemory({
    ceilingBytes: memoryCeiling,
    onCeiling: rssBytes => {
      process.stderr.write(`rerail daemon: resident memory at ${Math.round(rssBytes / 2 ** 20)} MiB, past its ${Math.round(memoryCeiling / 2 ** 20)} MiB ceiling (RERAIL_DAEMON_MEMORY_MB raises it); restarting\n`);
      way.restart();
    },
  });
  // A hook that waits out a blocked event loop times out before its event reaches the daemon: this line says why.
  watchEventLoopBlocking(line => process.stderr.write(line));
  void reportRulePacks().catch((error: unknown) => {
    process.stderr.write(`${RULE_PACKS_UNREAD}${error instanceof Error ? error.message : String(error)}\n`);
  });
}
