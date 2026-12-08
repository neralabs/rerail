import { existsSync, watch } from "node:fs";
import { on } from "node:events";
import { createServer, request as httpRequest, type IncomingMessage } from "node:http";
import { Server as NetServer } from "node:net";
import { chmod, lstat, mkdtemp, mkdir, readdir, readFile, realpath, rename, stat, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StreamableHTTPClientTransport } from "@modelcontextprotocol/sdk/client/streamableHttp.js";
import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { WebStandardStreamableHTTPServerTransport } from "@modelcontextprotocol/sdk/server/webStandardStreamableHttp.js";
import type { Tool } from "@modelcontextprotocol/sdk/types.js";
import { AjvJsonSchemaValidator } from "@modelcontextprotocol/sdk/validation/ajv-provider.js";
import type { JsonSchemaType, JsonSchemaValidator, jsonSchemaValidator } from "@modelcontextprotocol/sdk/validation/types.js";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { z } from "zod";
import { mcpToolRegistration, publicHostSet, operations, presentationResponseSchema } from "../../src/api/index.js";
import {
  assertHostBindable,
  DEFAULT_DAEMON_PORT,
  defaultEngineSocketPath,
  parsePublicHosts,
  RerailDaemon,
  relaunchArguments,
  type RerailDaemonOptions,
  DEV_CLOSE_UNUSED_RUNTIMES_PATH,
} from "../../src/daemon/daemon.js";
import { NativeSessionServer } from "../../src/daemon/native-session-server.js";
import {
  type DaemonHealth,
  type DaemonState,
  type LinkOpening,
  dashboardLink,
  openDashboardThroughDaemon,
  engineRequestBody,
  ingestEngineEvent,
  SqliteSessionReader,
  SqliteSessionStore,
  SESSION_EVENT_PAGE_LIMIT,
} from "../../src/runtime/index.js";
import { MOCK_CONVERSATION_RULES, MOCK_CODE_RULES } from "../../src/cli/index.js";
import {
  type AdapterEvent, CALLER_CWD_HEADER, codeRuleSchema, leaveUntaken, openRerailDatabase, recordHookFailure, RepositoryWorktreeWalks,
  setRuleSetting, SqliteAuditStore, SqliteAuditControlStore, UNTAKEN_EVENTS_DIR, untakenFolderId, type UntakenPass,
} from "../../src/engine/index.js";
import { type ClaudeStatusFiles, keepClaudeStatusFiles, presentedSessionNoteRules, steerDashboard } from "../../src/presentation/index.js";
import { startTestRepository, stopTestRepository } from "../support/started-repository.js";
import { setUpTestRepository } from "../support/repository-rules.js";
import { installJsonPack } from "../support/installed-packs.js";
import { fakeMachine } from "../support/platform/daemon-machine.js";
import { linkFolder } from "../support/platform/links.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { withExperiments } from "../support/environment/experiments.js";

withExperiments("REPOSITORY_SCAN", "CONVERSATION_RULES", "SEMANTIC_TOOLS", "BLOCK_MODE", "MERGE_ASSIST");

const healthyNative = () => ({ ok: true, kernelVersion: "1" });

const originalRerailHome = process.env.RERAIL_HOME;

describe("daemon bind host", () => {
  it("binds loopback spellings freely and anything else only with --allow-remote", () => {
    for (const host of ["127.0.0.1", "localhost", "LOCALHOST", "::1"]) expect(() => assertHostBindable(host, false)).not.toThrow();
    for (const host of ["0.0.0.0", "::", "192.168.1.5", "rerail.example"]) {
      expect(() => assertHostBindable(host, false)).toThrow(/--allow-remote/u);
      expect(() => assertHostBindable(host, true)).not.toThrow();
    }
  });

  it("reads --public-host as a comma-separated list of bare names and refuses a port in one", () => {
    expect(parsePublicHosts(undefined)).toEqual([]);
    expect(parsePublicHosts("rerail.example, Rerail.Internal ,")).toEqual(["rerail.example", "Rerail.Internal"]);
    expect(publicHostSet(["Rerail.Example", "[fd00::1]"])).toEqual(new Set(["rerail.example", "[fd00::1]"]));
    expect(() => publicHostSet(["rerail.example:443"])).toThrow(/Invalid public host/u);
    expect(() => publicHostSet(["::1"])).toThrow(/Invalid public host/u);
  });
});

/** The capability every test daemon requires; the helpers below send it unless a test names another. */
const ACCESS = "test-access-capability";
const ACCESS_HEADER = "x-rerail-access";

/**
 * The SDK client's own check of each tool's answer against the output schema `tools/list` declared, taken at the
 * tool's first answer from {@link answerCheck}, each answer it checks added to `checked`. The SDK's client compiles one
 * for every listed tool as it lists them, and those of the tools a case never calls were most of the case's time.
 */
function checksCompiledAtFirstAnswer(checked: unknown[]): jsonSchemaValidator {
  return {
    getValidator<T>(schema: JsonSchemaType): JsonSchemaValidator<T> {
      let check: JsonSchemaValidator<T> | undefined;
      return input => {
        checked.push(input);
        return (check ??= answerCheck<T>(schema))(input);
      };
    },
  };
}

/** The answer checks compiled in this file, by their schema's JSON text: each client parses its own copy of a schema. */
const answerChecks = new Map<string, JsonSchemaValidator<unknown>>();
const answerCheckCompiler = new AjvJsonSchemaValidator();

/** The check of an answer against `schema`, compiled at the first call for that schema's text in this file. */
function answerCheck<T>(schema: JsonSchemaType): JsonSchemaValidator<T> {
  const text = JSON.stringify(schema);
  let check = answerChecks.get(text);
  if (check === undefined) {
    check = answerCheckCompiler.getValidator<unknown>(schema);
    answerChecks.set(text, check);
  }
  // A check gives back the input it was given; T is its caller's claim, as in the SDK's own provider.
  return check as JsonSchemaValidator<T>;
}

describe("Rerail daemon", () => {
  let root: string;
  const daemons: RerailDaemon[] = [];

  /** `fetch` against a test daemon carries its capability, as every Rerail client and a browser holding the cookie does. */
  const fetch = (input: string | URL, init: RequestInit & { headers?: Record<string, string> } = {}): Promise<Response> =>
    globalThis.fetch(input, { ...init, headers: { [ACCESS_HEADER]: ACCESS, ...init.headers } });

  /** A daemon requiring `ACCESS`, unless `minted`: then it records or mints its own, as a real start does. */
  async function start(overrides: Partial<RerailDaemonOptions> = {}, minted = false): Promise<RerailDaemon> {
    process.env.RERAIL_HOME = join(root, "home");
    const daemon = await RerailDaemon.start({
      version: "0.0.0-test",
      databasePath: join(root, "rerail.sqlite"),
      workspaceRoot: root,
      port: 0,
      nativeHealth: healthyNative,
      ...(minted ? {} : { accessToken: ACCESS }),
      ...overrides,
    });
    daemons.push(daemon);
    return daemon;
  }

  /**
   * A status line keeper for the daemon a case starts, writing into `folder`, which the case holds so it can run a pass
   * itself (`refresh`) and read the file after it: after each pass of its own the keeper rests ten times as long as the
   * pass took, so on a loaded machine its next pass can come later than a wait shorter than the case's.
   */
  function statusKeeper(folder: string): { statusLines: NonNullable<RerailDaemonOptions["statusLines"]>; refresh: () => Promise<void> } {
    let keeper: ClaudeStatusFiles | undefined;
    return {
      statusLines: stores => {
        keeper = keepClaudeStatusFiles({ stores, folder, checkEveryMs: 20 });
        return keeper;
      },
      refresh: async () => await keeper!.refresh(),
    };
  }

  async function getJson<T = unknown>(daemon: RerailDaemon, path: string): Promise<{ status: number; body: T }> {
    return await sendJson<T>(daemon, path, "GET");
  }

  async function sendJson<T = unknown>(daemon: RerailDaemon, path: string, method: string, body?: unknown): Promise<{ status: number; body: T }> {
    const response = await fetch(new URL(path, daemon.url), {
      method,
      ...(body === undefined ? {} : { headers: { "content-type": "application/json" }, body: JSON.stringify(body) }),
    });
    // Test boundary: the daemon's JSON is asserted against expectations right after.
    const parsed = await response.json() as T;
    return { status: response.status, body: parsed };
  }

  /** Closes the daemons started since the last call, puts `RERAIL_HOME` back, and removes `root`. */
  async function stopDaemons(): Promise<void> {
    await Promise.all(daemons.splice(0).map(daemon => daemon.close()));
    if (originalRerailHome === undefined) delete process.env.RERAIL_HOME;
    else process.env.RERAIL_HOME = originalRerailHome;
    await removeFolder(root);
  }

  afterEach(stopDaemons);

  /** `fetch` refuses a caller-supplied `Host`; only a raw request can imitate a rebinding page or a port mapping. */
  function rawRequest(
    daemon: RerailDaemon,
    path: string,
    { method = "GET", headers = {}, body }: { method?: string; headers?: Record<string, string>; body?: string } = {},
  ): Promise<{ status: number; body: unknown }> {
    const { promise, resolve, reject } = Promise.withResolvers<{ status: number; body: unknown }>();
    const outgoing = httpRequest(new URL(path, daemon.url), {
      method,
      setHost: false,
      headers: {
        [ACCESS_HEADER]: ACCESS,
        ...(body === undefined ? {} : { "content-type": "application/json", "content-length": Buffer.byteLength(body) }),
        ...headers,
      },
    }, (incoming) => {
      const chunks: Buffer[] = [];
      incoming.on("data", chunk => chunks.push(chunk));
      incoming.on("end", () => {
        const text = Buffer.concat(chunks).toString();
        const json = incoming.headers["content-type"]?.startsWith("application/json") === true;
        resolve({ status: incoming.statusCode!, body: json && text !== "" ? JSON.parse(text) : text });
      });
      incoming.on("error", reject);
    });
    outgoing.on("error", reject);
    outgoing.end(body);
    return promise;
  }

  it("reports health with the native probe and database presence", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start({ nativeHealth: () => { throw new Error("addon missing"); } });
    const { status, body: health } = await getJson<DaemonHealth>(daemon, "/healthz");
    expect(status).toBe(200);
    expect(health).toMatchObject({
      status: "ok",
      version: "0.0.0-test",
      pid: process.pid,
      database: { path: join(root, "rerail.sqlite"), exists: false },
      native: { ok: false, error: "addon missing" },
      ui: "dev",
      installedAt: null,
    });
    const query = new URLSearchParams({ repository: root, host: "omp", sessionId: "missing" });
    expect((await getJson(daemon, `/api/presentation?${query}`)).body).toMatchObject({
      presence: "compact", context: { daemon: { pid: process.pid, native: { ok: false } }, session: null },
    });
    expect(existsSync(join(root, "rerail.sqlite"))).toBe(false);
  });

  // 174 of the reporter's hooks failed while their status line showed nothing wrong: it read no hook failure.
  it("answers a session's hook failures since its newest recorded event with its presentation, and none once there are none", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const databasePath = join(root, "rerail.sqlite");
    setUpTestRepository(root, {}, databasePath);
    const session = { host: "claude-code" as const, sessionId: "failing-session", cwd: root };
    const store = new SqliteSessionStore(databasePath);
    try {
      store.openSession(session, 1_000);
      store.append({ sessionId: session.sessionId, eventId: "recorded", kind: "call", observedAt: 5_000, payload: {} }, session);
    } finally {
      store.close();
    }
    const home = join(root, "home");
    const failed = (sessionId: string, now: number) => recordHookFailure({ host: "claude-code", event: "PostToolUse", reason: "Git could not say", session: sessionId }, { home, now, env: {} });
    failed(session.sessionId, 4_000);
    failed(session.sessionId, 6_000);
    failed(session.sessionId, 7_000);
    failed("another-session", 7_000);
    const daemon = await start();
    const read = async (sessionId: string) => (await getJson<{ context: Record<string, unknown> }>(daemon, `/api/presentation?${new URLSearchParams({ repository: root, host: "claude-code", sessionId })}`)).body;
    expect((await read(session.sessionId)).context).toMatchObject({ session: { session: { sessionId: session.sessionId } }, hookFailures: 2 });
    // A session none of whose events was recorded counts every failure of its own.
    expect((await read("another-session")).context).toMatchObject({ session: null, hookFailures: 1 });
    expect((await read("quiet-session")).context).not.toHaveProperty("hookFailures");
  });

  // A Rerail with no content store loads its kernel, but every code rule audit fails to open its workspace.
  it("reports the engine unavailable, and why, on /healthz and in the footer when its code rules can open no content store", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const databasePath = join(root, "rerail.sqlite");
    const folder = join(root, "status");
    await mkdir(folder);
    setUpTestRepository(root, {}, databasePath);
    const session = { host: "claude-code" as const, sessionId: "claude-session", cwd: root };
    const store = new SqliteSessionStore(databasePath);
    const why = "Rerail at /opt/rerail is neither the managed installation under /home/me/.rerail/versions nor in a Git checkout, so it has no content store";
    try {
      store.openSession(session);
      store.startHudTracking(session, true);
      const status = statusKeeper(folder);
      const daemon = await start({ contentStoreProblem: () => why, statusLines: status.statusLines });
      // `/api/presentation` carries only whether the engine is ok; `/healthz` carries the reason.
      expect((await getJson<DaemonHealth>(daemon, "/healthz")).body).toMatchObject({ native: { ok: false, error: `no code rule can run: ${why}` }, healthy: false });
      // The footer's line for a terminal with no colour.
      const line = async (): Promise<string> => (await readFile(join(folder, session.sessionId), "utf8")).split("\n")[2]!;
      await status.refresh();
      expect(await line()).toContain("engine unavailable");
      await daemon.close();
    } finally {
      store.close();
    }
  }, 60_000);

  // A kernel that does not load, or loads unhealthy, is the first thing to fix: its own error is the one reported, and no
  // store is asked.
  it.each([
    { kernel: "does not load", nativeHealth: (): never => { throw new Error("addon missing"); }, error: "addon missing" },
    { kernel: "reports itself unhealthy", nativeHealth: () => ({ ok: false, kernelVersion: "1" }), error: "Native kernel 1 reported unhealthy" },
  ])("reports a kernel that $kernel before a content store its code rules cannot open", async ({ nativeHealth, error }) => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const storeProblem = vi.fn(() => "no content store");
    const daemon = await start({ nativeHealth, contentStoreProblem: storeProblem });
    expect((await getJson<DaemonHealth>(daemon, "/healthz")).body).toMatchObject({ native: { ok: false, error }, healthy: false });
    expect(storeProblem).not.toHaveBeenCalled();
  });

  it("requires the private capability for every native session and protects its ownership", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const workspaceRoot = join(root, "daemon-workspace");
    const cwd = join(root, "session-workspace");
    await Promise.all([mkdir(workspaceRoot), mkdir(cwd)]);
    const daemon = await start({ workspaceRoot });
    const input = {
      workspaceRoot, sessionId: "private-native", host: "omp", operation: "initialize", entries: [],
      input: { cwd, modelPath: resolve("model"), databasePath: join(cwd, "custom.sqlite"), rules: [] },
    };
    const request = (body: unknown, headers: Record<string, string> = {}) => fetch(new URL("/native/session", daemon.url), {
      method: "POST", headers: { "content-type": "application/json", ...headers }, body: JSON.stringify(body),
    });
    const unauthorized = await request(input);
    expect(unauthorized.status).toBe(403);
    expect(await unauthorized.json()).toEqual({ error: "native-authorization-invalid" });
    expect(existsSync(join(cwd, "custom.sqlite"))).toBe(false);
    const authorization = `Bearer ${daemon.state().nativeToken!}`;
    expect((await request(input, { authorization: "Bearer invalid" })).status).toBe(403);
    const browser = await request(input, { authorization, origin: "http://attacker.test" });
    expect(browser.status).toBe(403);
    expect(await browser.json()).toEqual({ error: "native-origin-forbidden" });
    const initialized = await request(input, { authorization });
    expect(initialized.status).toBe(200);
    expect(existsSync(join(cwd, "custom.sqlite"))).toBe(true);
    const close = { workspaceRoot, sessionId: input.sessionId, host: "omp", operation: "close" };
    expect((await request(close)).status).toBe(403);
    expect((await request({ ...close, operation: "cosine", input: { action: "list" } }, { authorization })).status).toBe(200);
    expect((await request(close, { authorization })).status).toBe(200);
    expect((await getJson(daemon, "/healthz")).body).not.toHaveProperty("nativeToken");
  });

  it("walks its native sessions' other worktrees with the walks of its hook sessions, and lets go of them once both servers closed", async () => {
    root = await realpath(await mkdtemp(join(tmpdir(), "rerail-daemon-")));
    process.env.RERAIL_HOME = join(root, "home");
    startTestRepository(root, join(root, "rerail.sqlite"));
    const of = vi.spyOn(RepositoryWorktreeWalks.prototype, "of");
    const close = vi.spyOn(RepositoryWorktreeWalks.prototype, "close");
    const nativeClose = vi.spyOn(NativeSessionServer.prototype, "close");
    try {
      const daemon = await start();
      const session = { workspaceRoot: root, sessionId: "native", host: "omp" };
      const send = (body: object): Promise<Response> => fetch(new URL("/native/session", daemon.url), {
        method: "POST",
        headers: { "content-type": "application/json", authorization: `Bearer ${daemon.state().nativeToken!}` },
        body: JSON.stringify({ ...session, ...body }),
      });
      expect((await send({ operation: "initialize", entries: [] })).status).toBe(200);
      expect((await send({ operation: "await-code-rules" })).status).toBe(200);
      // The session looks its repository's walk up at its first walk, which a prompt's boundary asks for.
      expect((await send({ operation: "ingest", event: { kind: "user-prompt", sessionId: "native", eventId: "p", text: "hi" } })).status).toBe(200);
      await vi.waitFor(() => expect(of).toHaveBeenCalledTimes(1), { timeout: 10_000 });
      await daemon.close();
      expect(close).toHaveBeenCalledTimes(1);
      expect(close.mock.contexts[0]).toBe(of.mock.contexts[0]);
      expect(close.mock.invocationCallOrder[0]).toBeGreaterThan(nativeClose.mock.invocationCallOrder[0]!);
    } finally {
      of.mockRestore();
      close.mockRestore();
      nativeClose.mockRestore();
    }
  });

  it("stops on a shutdown request that carries the native token, the stop Windows has no signal for", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const requested = Promise.withResolvers<void>();
    const onShutdownRequest = vi.fn(() => requested.resolve());
    const daemon = await start({ onShutdownRequest });
    const request = (headers: Record<string, string> = {}) => fetch(new URL("/native/shutdown", daemon.url), { method: "POST", headers });
    const authorization = `Bearer ${daemon.state().nativeToken!}`;
    expect((await request()).status).toBe(403);
    expect((await request({ authorization: "Bearer invalid" })).status).toBe(403);
    // A page holding the dashboard's capability cannot stop the daemon: a browser always sends Origin.
    expect((await request({ authorization, origin: "http://attacker.test" })).status).toBe(403);
    expect((await globalThis.fetch(new URL("/native/shutdown", daemon.url), { method: "POST", headers: { authorization } })).status).toBe(401);
    expect(onShutdownRequest).not.toHaveBeenCalled();
    const accepted = await request({ authorization });
    expect(accepted.status).toBe(202);
    await requested.promise;
    expect(onShutdownRequest).toHaveBeenCalledTimes(1);
    // A daemon embedded without a stop handler serves no such request.
    const embedded = await start({ databasePath: join(root, "embedded.sqlite") });
    expect((await fetch(new URL("/native/shutdown", embedded.url), { method: "POST", headers: { authorization: `Bearer ${embedded.state().nativeToken!}` } })).status).toBe(405);
  });

  it("serves sessions and paged events read from the session store", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start();
    expect(await getJson(daemon, "/api/sessions")).toEqual({ status: 200, body: { sessions: [], total: 0, nextCursor: null } });
    // Before anything is recorded, a malformed cursor is refused just as it is once history exists.
    expect(existsSync(join(root, "rerail.sqlite"))).toBe(false);
    for (const path of ["/api/sessions?cursor=not-a-cursor", "/api/violations?since=0&cursor=not-a-cursor"]) {
      expect(await getJson(daemon, path), path).toMatchObject({ status: 400, body: { error: "invalid-cursor" } });
    }

    const store = new SqliteSessionStore(join(root, "rerail.sqlite"), { repositoryId: "test-repository" });
    store.openSession({ host: "claude-code", sessionId: "s1", cwd: "/workspace" }, 1_000);
    store.append({ sessionId: "s1", kind: "user-prompt", eventId: "e1", observedAt: 1_001, payload: { text: "hello" } });
    store.append({ sessionId: "s1", kind: "call", eventId: "e2", observedAt: 1_002, payload: { toolName: "read" } });
    store.append({ sessionId: "s1", kind: "turn-end", eventId: "e3", observedAt: 1_003, payload: { text: "done" } });
    store.closeSession("s1", 2_000);
    store.close();

    expect(await getJson(daemon, "/api/sessions")).toEqual({
      status: 200,
      body: {
        sessions: [{
          sessionId: "s1", host: "claude-code", cwd: "/workspace", repositoryId: "test-repository", startedAt: 1_000, endedAt: 2_000,
          eventCount: 3, violationCount: 0, steers: 0, steeredViolations: 0, deliveredViolations: 0, declinedViolations: 0, declinedDeliveredViolations: 0, sharedViolations: 0, lastEventAt: 1_003, dispatchedBy: null,
        }],
        total: 1,
        nextCursor: null,
      },
    });

    const firstPage = await getJson(daemon, "/api/sessions/s1/events?limit=2");
    expect(firstPage).toEqual({
      status: 200,
      body: {
        events: [
          { sequence: 1, sessionId: "s1", eventId: "e1", kind: "user-prompt", observedAt: 1_001, payload: { text: "hello" } },
          { sequence: 2, sessionId: "s1", eventId: "e2", kind: "call", observedAt: 1_002, payload: { toolName: "read" } },
        ],
        nextAfter: 2,
        pageLimit: SESSION_EVENT_PAGE_LIMIT,
      },
    });
    const secondPage = await getJson<{ events: Array<{ eventId: string }>; nextAfter: number }>(daemon, "/api/sessions/s1/events?after=2");
    expect(secondPage.body.nextAfter).toBe(3);
    expect(secondPage.body.events.map(event => event.eventId)).toEqual(["e3"]);
    expect(await getJson(daemon, "/api/sessions/s1/events?after=3")).toMatchObject({ body: { events: [], nextAfter: 3 } });
    // Backward: the newest page, then the page before it, each in sequence order with the tail as `nextAfter`.
    const newest = await getJson<{ events: Array<{ eventId: string }>; nextAfter: number }>(daemon, "/api/sessions/s1/events?before=9007199254740991&limit=2");
    expect(newest.body).toMatchObject({ events: [{ eventId: "e2" }, { eventId: "e3" }], nextAfter: 3 });
    expect((await getJson<{ events: Array<{ eventId: string }> }>(daemon, "/api/sessions/s1/events?before=2&limit=2")).body.events.map(event => event.eventId))
      .toEqual(["e1"]);
    expect(await getJson(daemon, "/api/sessions/missing/events")).toMatchObject({ body: { events: [] } });
    expect(await getJson(daemon, "/api/sessions/s1")).toMatchObject({
      status: 200,
      body: { session: { sessionId: "s1", eventCount: 3 }, hud: { activeRuleCount: null, steeringCount: null } },
    });
    expect(await getJson(daemon, "/api/sessions/missing")).toMatchObject({ status: 404, body: { error: "session-not-found" } });
    // The database this test created dates the install; it is read once and never changes.
    const { installedAt } = (await getJson<DaemonHealth>(daemon, "/healthz")).body;
    expect(installedAt).toBeGreaterThan(0);
    expect(installedAt).toBeLessThanOrEqual(Date.now());
    expect((await getJson(daemon, "/healthz")).body).toMatchObject({ database: { exists: true }, installedAt });
  });

  it("resolves canonical presentation overrides in precedence order and falls through after deletion", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const alias = join(root, "alias");
    linkFolder(root, alias);
    const daemon = await start();
    const repository = await realpath(root);
    const query = new URLSearchParams({ repository: alias, host: "omp" });
    const overrides = [
      { repository: "", host: "", presence: "silent" },
      { repository: "", host: "omp", presence: "compact" },
      { repository: alias, host: "", presence: "silent" },
      { repository: alias, host: "omp", presence: "compact" },
    ];
    // The test repository was never started; presence resolves the same either way.
    expect((await getJson(daemon, `/api/presentation?${query}`)).body).toEqual({ presence: "compact", repositoryState: "stopped", scope: null });
    for (const preference of overrides) {
      const result = await sendJson(daemon, "/api/presentation-preferences", "PUT", preference);
      expect(result).toMatchObject({ status: 200, body: {
        preference: { ...preference, repository: preference.repository === "" ? "" : repository },
      } });
      expect((await getJson(daemon, `/api/presentation?${query}`)).body).toEqual({ presence: preference.presence, repositoryState: "stopped", scope: null });
    }
    for (let index = overrides.length - 1; index >= 0; index--) {
      const preference = overrides[index]!;
      const key = new URLSearchParams({ repository: preference.repository === "" ? "" : repository, host: preference.host });
      expect(await sendJson(daemon, `/api/presentation-preferences?${key}`, "DELETE")).toEqual({ status: 200, body: { removed: 1 } });
      expect((await getJson(daemon, `/api/presentation?${query}`)).body).toEqual({ presence: overrides[index - 1]?.presence ?? "compact", repositoryState: "stopped", scope: null });
    }
  });

  it("keeps a Claude Code session's status line in a file while it runs, and leaves it saying not running when it closes", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const databasePath = join(root, "rerail.sqlite");
    const folder = join(root, "status");
    await mkdir(folder);
    setUpTestRepository(root, {}, databasePath);
    const session = { host: "claude-code" as const, sessionId: "claude-session", cwd: root };
    const store = new SqliteSessionStore(databasePath);
    try {
      store.openSession(session);
      store.startHudTracking(session, true);
      const status = statusKeeper(folder);
      const daemon = await start({ statusLines: status.statusLines });
      const file = join(folder, session.sessionId);
      // The file's last line is the one for a terminal with no colour.
      const line = async (): Promise<string> => (await readFile(file, "utf8")).split("\n")[2]!;
      await status.refresh();
      expect(await line()).toContain("rules unavailable");
      // The links are into this daemon's own dashboard.
      expect(await line()).toContain(`\u001b]8;;${new URL(daemon.url).origin}/?`);
      // A steer another process records, as Claude Code's hook does, reaches the file without anything asking for it: the
      // keeper's own check draws it once the rest its last pass earned is over, so this waits within the case's bound.
      store.recordSteer(session, "receipt", ["team:rule"]);
      await vi.waitFor(async () => expect(await line()).toContain("steered 1×"), { timeout: 50_000 });
      store.closeSession(session.sessionId);
      await status.refresh();
      expect(existsSync(file)).toBe(false);
      store.openSession(session);
      await status.refresh();
      expect(existsSync(file)).toBe(true);
      await daemon.close();
      expect(await line()).toBe("R E R A I L ✕ not running");
    } finally {
      store.close();
    }
  }, 60_000);

  // A failing hook records nothing in the database, whose change the keeper otherwise waits for.
  it("draws a Claude Code session's failed hook events on its status line as the hook failure log changes, until an event of it is recorded", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const databasePath = join(root, "rerail.sqlite");
    const home = join(root, "home");
    const folder = join(home, "claude-status-lines");
    await mkdir(folder, { recursive: true });
    setUpTestRepository(root, {}, databasePath);
    const session = { host: "claude-code" as const, sessionId: "claude-session", cwd: root };
    const store = new SqliteSessionStore(databasePath);
    try {
      store.openSession(session);
      store.startHudTracking(session, true);
      store.append({ sessionId: session.sessionId, eventId: "recorded", kind: "call", observedAt: Date.now() - 60_000, payload: {} }, session);
      const status = statusKeeper(folder);
      await start({ statusLines: status.statusLines });
      const line = async (): Promise<string> => (await readFile(join(folder, session.sessionId), "utf8")).split("\n")[2]!;
      await status.refresh();
      expect(await line()).not.toContain("not recorded");
      for (let count = 0; count < 3; count += 1) {
        recordHookFailure({ host: "claude-code", event: "PostToolUse", reason: "Git could not say", session: session.sessionId }, { home, env: {} });
      }
      await vi.waitFor(async () => expect(await line()).toContain("3 hook events not recorded"), { timeout: 50_000 });
      store.append({ sessionId: session.sessionId, eventId: "recorded again", kind: "call", payload: {} }, session);
      await vi.waitFor(async () => expect(await line()).not.toContain("not recorded"), { timeout: 50_000 });
    } finally {
      store.close();
    }
  }, 120_000);

  it("keeps session status bounded even when an audit contains multi-megabyte violations", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const path = join(root, "rerail.sqlite");
    const sessionStore = new SqliteSessionStore(path, { repositoryId: "test-repository" });
    sessionStore.openSession({ host: "omp", sessionId: "large-run", cwd: root }, 1);
    sessionStore.startHudTracking({ host: "omp", sessionId: "large-run", cwd: root }, true);
    sessionStore.close();
    const audits = new SqliteAuditStore(path);
    const audit = audits.start({ sessionId: "large-run", workspaceRoot: root, scope: "repository", mode: "log", revision: 0, paths: [], catalogRevision: "test", ruleRevisions: [] });
    audits.finish(audit, {
      status: "failed",
      violations: [{
        id: "large-violation", ruleId: "policy", clauseId: "check", code: "code",
        mode: "block", message: "x".repeat(2 * 1024 * 1024),
        path: "source.ts", captures: {}, variables: {},
      }],
      failures: [
        { clauseId: "scan", code: "budget-exceeded", message: "scan exceeded its budget", stage: "scan" },
        { clauseId: "source", code: "budget-exceeded", message: "Source exceeds the per-file byte budget", path: "big.ts", stage: "read" },
        // A file blind for its syntax fails the audit; one blind for its work is a gap.
        { clauseId: "file", code: "source-incomplete", message: "file has syntax errors", path: "broken.ts", stage: "evaluate", blind: "syntax" },
        { clauseId: "file", code: "budget-exceeded", message: "file parsing time budget exceeded", path: "huge.ts", stage: "evaluate", blind: "budget" },
        // A rule that ran out of its own work is a gap, counted per rule.
        { ruleId: "slow", clauseId: "c", code: "budget-exceeded", message: "clause work budget exceeded", path: "a.ts", stage: "evaluate" },
        { ruleId: "slow", clauseId: "c", code: "budget-exceeded", message: "clause work budget exceeded", path: "b.ts", stage: "evaluate" },
        // A rule the file's work stopped is a gap, but did not run out itself.
        { ruleId: "late", clauseId: "c", code: "file-budget-exceeded", message: "file clause work budget exceeded", path: "a.ts", stage: "evaluate" },
        { ruleId: "late", clauseId: "c", code: "file-budget-exceeded", message: "file AST work budget exceeded", path: "b.ts", stage: "evaluate" },
      ],
      // The list holds eight of the run's failures; it had 140 more.
      unlistedFailureCount: 140,
    });
    audits.close();
    const daemon = await start();
    const query = new URLSearchParams({ repository: root, host: "omp", sessionId: "large-run" });
    const response = await fetch(new URL(`/api/presentation?${query}`, daemon.url));
    const text = await response.text();
    expect(response.status).toBe(200);
    // The answer names the test's folder, whose length depends on where the temp folder is, not on Rerail. So the answer
    // is measured as if that folder were /tmp/rerail-daemon-XXXXXX (25 characters), made straight in Linux's /tmp.
    const measured = text.replaceAll(JSON.stringify(root).slice(1, -1), "/tmp/rerail-daemon-XXXXXX");
    expect(Buffer.byteLength(measured)).toBeLessThan(1024);
    const compact = presentationResponseSchema.parse(JSON.parse(text));
    expect(compact.context?.daemon).toEqual({
      pid: process.pid, database: { path, exists: true }, native: { ok: true }, workspaceRoot: root,
    });
    // `sessions_get` adds the transcript's gaps and declined steers, which the status line does not read.
    const { gaps, declined, ...head } = (await getJson<Record<string, unknown>>(daemon, "/api/sessions/large-run")).body;
    expect(compact.context?.session).toEqual(head);
    expect(gaps).toEqual({
      droppedEvents: 0, lostEvents: 0, uncheckedBoundaries: 0, codeRulesPendingBoundaries: 0, ignoredEdits: 0, ignoreRuleChanges: 0, discoveryGaps: 0, discoveryGapsMore: false,
      discoveryGapPlaces: [],
    });
    expect(declined).toEqual({ violations: 0, notes: [] });
    expect(compact.context?.session?.audit).toEqual({
      workspaceRoot: root, scope: "repository", mode: "log", status: "failed", violationCount: 1, failureCount: 148,
      unlistedFailureCount: 140, blindFileCount: 2, gapCount: 5, outOfWorkRuleCount: 1, fileWorkStoppedRuleCount: 1, outOfBudgetRuleCount: 0,
      onlyFailure: null,
    });
    for (const mismatch of [{ host: "claude-code" }, { repository: tmpdir() }, { sessionId: "missing" }]) {
      const wrong = new URLSearchParams({ repository: root, host: "omp", sessionId: "large-run", ...mismatch });
      expect((await getJson(daemon, `/api/presentation?${wrong}`)).body).toMatchObject({ context: { session: null } });
    }
    await sendJson(daemon, "/api/presentation-preferences", "PUT", { repository: root, host: "omp", presence: "silent" });
    expect((await getJson(daemon, `/api/presentation?${query}`)).body).toMatchObject({ presence: "silent", context: { session: null } });
    query.set("onDemand", "true");
    expect((await getJson(daemon, `/api/presentation?${query}`)).body).toMatchObject({ presence: "silent", context: { session: compact.context!.session } });
    // A host below the launch root reads the root's session and its silent preference.
    await mkdir(join(root, "nested"));
    query.set("repository", join(root, "nested"));
    expect((await getJson(daemon, `/api/presentation?${query}`)).body).toMatchObject({ presence: "silent", context: { session: compact.context!.session } });

  });

  it("reads an encoded session id through the read-only API", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start();
    const store = new SqliteSessionStore(join(root, "rerail.sqlite"), { repositoryId: "test-repository" });
    const sessionId = "project/a session";
    store.openSession({ host: "claude-code", sessionId, cwd: "/workspace" }, 1_000);
    store.append({ sessionId, kind: "user-prompt", eventId: "encoded-event", observedAt: 1_001, payload: { text: "hello" } });
    store.close();

    const response = await getJson<{ events: Array<{ sessionId: string; eventId: string }> }>(
      daemon,
      `/api/sessions/${encodeURIComponent(sessionId)}/events`,
    );
    expect(response).toEqual({
      status: 200,
      body: {
        events: [{ sequence: 1, sessionId, eventId: "encoded-event", kind: "user-prompt", observedAt: 1_001, payload: { text: "hello" } }],
        nextAfter: 1,
        pageLimit: SESSION_EVENT_PAGE_LIMIT,
      },
    });
  });

  it("rejects malformed queries, unknown API routes, and mutating methods outside the API", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start();
    expect(await getJson(daemon, "/api/sessions/s1/events?after=-1")).toMatchObject({ status: 400, body: { error: "invalid-request" } });
    expect(await getJson(daemon, "/api/sessions/s1/events?limit=abc")).toMatchObject({ status: 400 });
    expect(await getJson(daemon, "/api/nope")).toEqual({ status: 404, body: { error: "not-found" } });
    expect(await sendJson(daemon, "/api/sessions", "POST")).toMatchObject({ status: 404 });
    expect(await sendJson(daemon, "/", "POST")).toMatchObject({ status: 405, body: { error: "method-not-allowed" } });
  });

  it("closes unused runtimes on request only in a --dev daemon, and only for a caller holding the capability and sending no Origin", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const production = await start();
    expect(await sendJson(production, DEV_CLOSE_UNUSED_RUNTIMES_PATH, "POST")).toEqual({ status: 405, body: { error: "method-not-allowed" } });
    const dev = await start({ dev: true, databasePath: join(root, "dev.sqlite") });
    expect((await globalThis.fetch(new URL(DEV_CLOSE_UNUSED_RUNTIMES_PATH, dev.url), { method: "POST" })).ok).toBe(false);
    // A page holding the capability (the dashboard's own origin) is refused: only a process outside a browser closes runtimes.
    const fromPage = await fetch(new URL(DEV_CLOSE_UNUSED_RUNTIMES_PATH, dev.url), { method: "POST", headers: { origin: new URL(dev.url).origin } });
    expect({ status: fromPage.status, body: await fromPage.json() }).toEqual({ status: 403, body: { error: "dev-origin-forbidden" } });
    expect(await sendJson(dev, DEV_CLOSE_UNUSED_RUNTIMES_PATH, "POST")).toEqual({ status: 200, body: { openRuntimes: 0 } });
  });

  it("writes and reads rules created by you and work links over HTTP with kind-specific validation", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start();
    const codeRule = MOCK_CODE_RULES[0]!;
    const conversationRule = MOCK_CONVERSATION_RULES[0]!;
    expect(await getJson(daemon, "/api/library-rules")).toEqual({ status: 200, body: { rules: [], quarantined: [] } });
    for (const removed of ["/api/rule-context", "/api/rules"]) expect((await getJson(daemon, removed)).status).toBe(404);

    const created = await sendJson(daemon, `/api/library-rules/${codeRule.id}`, "PUT", { kind: "code", rule: codeRule });
    expect(created).toMatchObject({ status: 200, body: { rule: { kind: "code", revision: codeRule.revision, rule: codeRule, copiedFromRuleId: null }, attached: null } });
    expect(await sendJson(daemon, `/api/library-rules/${conversationRule.id}`, "PUT", { kind: "conversation", rule: conversationRule })).toMatchObject({
      status: 200, body: { rule: { kind: "conversation", revision: 1, rule: conversationRule } },
    });

    expect(await sendJson(daemon, "/api/library-rules/other", "PUT", { kind: "code", rule: codeRule })).toMatchObject({ status: 400, body: { error: "rule-id-mismatch" } });
    expect(await sendJson(daemon, `/api/library-rules/${conversationRule.id}`, "PUT", { kind: "code", rule: conversationRule })).toMatchObject({ status: 400, body: { error: "invalid-request" } });
    expect(await sendJson(daemon, `/api/library-rules/${conversationRule.id}`, "PUT", { kind: "conversation", rule: { ...conversationRule, match: { operator: "gte", threshold: 2 } } }))
      .toMatchObject({ status: 400, body: { error: "invalid-request" } });
    // One id keeps one kind.
    expect(await sendJson(daemon, `/api/library-rules/${conversationRule.id}`, "PUT", { kind: "code", rule: { ...codeRule, id: conversationRule.id } })).toMatchObject({ status: 409, body: { error: "rule-conflict" } });
    // Attaching names a repository Rerail knows.
    expect(await sendJson(daemon, `/api/library-rules/${codeRule.id}`, "PUT", { kind: "code", rule: codeRule, attach: true })).toMatchObject({ status: 400, body: { error: "target-required" } });

    expect((await getJson<{ rules: Array<{ rule: { id: string } }> }>(daemon, "/api/library-rules?kind=conversation")).body.rules.map(stored => stored.rule.id)).toEqual([conversationRule.id]);
    expect(await getJson(daemon, "/api/library-rules?kind=nope")).toMatchObject({ status: 400 });
    expect(await sendJson(daemon, `/api/library-rules/${conversationRule.id}`, "DELETE")).toEqual({ status: 200, body: { removed: 1 } });
    expect(await sendJson(daemon, `/api/library-rules/${conversationRule.id}`, "DELETE")).toMatchObject({ status: 404, body: { error: "rule-not-found" } });

    expect(await sendJson(daemon, "/api/sessions/s1/work-links", "PUT", { kind: "linear-issue", reference: "ABC-1", url: "https://linear.app/example/issue/ABC-1" })).toMatchObject({
      status: 200,
      body: { workLinks: [{ sessionId: "s1", kind: "linear-issue", reference: "ABC-1", url: "https://linear.app/example/issue/ABC-1" }] },
    });
    expect(await sendJson(daemon, "/api/sessions/s1/work-links", "PUT", { kind: "git-branch" })).toMatchObject({ status: 400 });
    expect((await getJson<{ workLinks: unknown[] }>(daemon, "/api/sessions/s1/work-links")).body.workLinks).toHaveLength(1);
    expect((await getJson(daemon, "/healthz")).body).toMatchObject({ database: { exists: true } });
  });

  it("saves workspace defaults and rejects unsupported one-shot audit controls", async () => {
    root = await realpath(await mkdtemp(join(tmpdir(), "rerail-daemon-")));
    startTestRepository(root, join(root, "rerail.sqlite"));
    const daemon = await start();
    await ingestEngineEvent({ socketPath: daemon.kernelSocketPath, accessToken: ACCESS }, {
      kind: "session-start", eventId: "start-controls",
      session: { host: "claude-code", sessionId: "audit-session", cwd: root },
    });
    expect(await sendJson(daemon, "/api/sessions/audit-session/audit-settings", "PATCH", { scope: "repository", mode: "log" })).toMatchObject({
      status: 200,
      body: { workspaceRoot: root, active: true, delivery: "next-event", settings: { scope: "repository", mode: "log" } },
    });
    expect(await sendJson(daemon, "/api/sessions/audit-session/audit-settings", "PATCH", { initialMode: "resteer" })).toMatchObject({
      status: 400,
      body: { error: "invalid-request" },
    });
    expect(await sendJson(daemon, "/api/sessions/audit-session/audit-requests", "POST", { scope: "ai-output" })).toMatchObject({
      status: 400,
      body: { error: "invalid-request" },
    });
    expect(await sendJson(daemon, "/api/sessions/audit-session/audit-requests", "POST", { scope: "repository", mode: "steer" })).toMatchObject({
      status: 400,
      body: { error: "invalid-request" },
    });
    expect(await getJson(daemon, "/api/sessions/audit-session/audit-requests")).toMatchObject({
      status: 200,
      body: { auditRequests: [] },
    });
    expect(await getJson(daemon, "/api/sessions/audit-session/audit-settings")).toMatchObject({
      status: 200,
      body: { settings: { scope: "repository", mode: "log" } },
    });
    expect(await getJson(daemon, "/api/sessions/missing/audit-settings")).toMatchObject({
      status: 404,
      body: { error: "session-not-found" },
    });
  });

  /** One event sent to the daemon's engine socket as a hook sends it, with `headers`; the answer as JSON. */
  async function postEvent(daemon: RerailDaemon, event: AdapterEvent, headers: Record<string, string>): Promise<unknown> {
    const body = JSON.stringify({ event });
    const { promise, resolve: answered, reject } = Promise.withResolvers<unknown>();
    const outgoing = httpRequest({
      socketPath: daemon.kernelSocketPath, method: "POST", path: "/events",
      headers: { "content-type": "application/json", "content-length": Buffer.byteLength(body), [ACCESS_HEADER]: ACCESS, ...headers },
    }, (incoming) => {
      const chunks: Buffer[] = [];
      incoming.on("data", chunk => chunks.push(chunk));
      incoming.on("end", () => answered(JSON.parse(Buffer.concat(chunks).toString())));
      incoming.on("error", reject);
    });
    outgoing.on("error", reject);
    outgoing.end(body);
    return await promise;
  }

  /** A session's start in `root`, as Claude Code's hook sends it. */
  const sessionStart = (root: string, sessionId: string) =>
    ({ kind: "session-start", eventId: `${sessionId}:start`, session: { host: "claude-code", sessionId, cwd: root } }) as const;
  /** What a hook that reads the answer's facts sends with its event. */
  const READS_FACTS = { "x-rerail-event-answer": "2" };
  const ONE_RULE = "typescript-eslint-consistent-type-definitions";
  const setUpOneRule = (root: string): string => setUpTestRepository(root, { rerailRules: [ONE_RULE] }, join(root, "rerail.sqlite"));

  /** Turns the repository's one rule off once the daemon's runtime there has loaded its rules for an earlier session. */
  async function turnRuleOffAfterLoad(daemon: RerailDaemon, root: string, repositoryKey: string): Promise<void> {
    // 0: the one rule's setting names a rule this daemon's catalog does not hold (the test home installs no pack), so
    // the count stays 0 through the turn-off, and the later note shows its start read the changed configuration again
    // by giving a count at all.
    expect(await postEvent(daemon, sessionStart(root, "earlier-session"), READS_FACTS))
      .toMatchObject({ sessionNote: { setUp: true, ruleCount: 0 } });
    const database = openRerailDatabase(join(root, "rerail.sqlite"));
    try {
      setRuleSetting(database, { owner: { kind: "repository", repositoryKey }, folder: "", targetKind: "rule", targetId: ONE_RULE, on: false, mode: null });
    } finally {
      database.$client.close();
    }
  }

  interface SessionStartCase {
    readonly state: string;
    /** Records `root`'s repository in that state; returns its key. */
    readonly prepare: (root: string) => string;
    /** What changes once the daemon runs, before the session starts. */
    readonly change?: (daemon: RerailDaemon, root: string, repositoryKey: string) => Promise<void>;
    readonly note: unknown;
  }

  it.each<SessionStartCase>([
    { state: "set up", prepare: setUpOneRule, note: { setUp: true, ruleCount: expect.any(Number) } },
    { state: "not set up", prepare: root => startTestRepository(root, join(root, "rerail.sqlite")), note: { setUp: false } },
    // A session's start reads its checkout's rules again, so the note counts them as the configuration has them now,
    // as the footer does, where rules loaded before the change would give no count.
    { state: "whose rule was turned off after its runtime loaded it", prepare: setUpOneRule, change: turnRuleOffAfterLoad, note: { setUp: true, ruleCount: 0 } },
  ])("answers a hook's session start in a repository $state with the dashboard and rules its HTTP API gives, and an older hook without them", async ({ prepare, change, note }) => {
    root = await realpath(await mkdtemp(join(tmpdir(), "rerail-daemon-")));
    const repositoryKey = prepare(root);
    await mkdir(join(root, "home"), { recursive: true });
    const daemon = await start({ stateFile: join(root, "home", "daemon.json") });
    await change?.(daemon, root, repositoryKey);
    const event = sessionStart(root, "answered-session");
    const answer = await postEvent(daemon, event, READS_FACTS);
    // What the hook reads over HTTP right after the answer when the answer does not carry it.
    expect(answer).toEqual({
      eventId: event.eventId, deliveries: [], dashboard: await steerDashboard(root), sessionNote: await presentedSessionNoteRules(event.session),
    });
    expect(answer).toMatchObject({ sessionNote: note });
    // A hook older than these fields refuses an answer that carries them; it does not ask, so it gets the answer it knows.
    const older = sessionStart(root, "older-session");
    expect(await postEvent(daemon, older, {})).toEqual({ eventId: older.eventId, deliveries: [] });
  });

  it("answers a session start in a checkout stopped since the session opened without facts, so the hook reads them as before", async () => {
    root = await realpath(await mkdtemp(join(tmpdir(), "rerail-daemon-")));
    setUpOneRule(root);
    await mkdir(join(root, "home"), { recursive: true });
    const daemon = await start({ stateFile: join(root, "home", "daemon.json") });
    const event = sessionStart(root, "stopped-session");
    expect(await postEvent(daemon, event, READS_FACTS)).toMatchObject({ sessionNote: { setUp: true, ruleCount: expect.any(Number) } });
    stopTestRepository(root, join(root, "rerail.sqlite"));
    // Its runtime takes no event once stopped, so what it held of the session before the stop is not told.
    expect(await postEvent(daemon, event, READS_FACTS)).toEqual({ eventId: event.eventId, deliveries: [] });
  });

  it("lists machine-wide history by default and one repository's with a repository filter, and reads any session by id", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start();
    const path = join(root, "rerail.sqlite");
    const own = new SqliteSessionStore(path, { repositoryId: "test-repository" });
    const other = new SqliteSessionStore(path, { repositoryId: "other-repository" });
    own.openSession({ host: "omp", sessionId: "own", cwd: join(root, "own") }, 1_000);
    other.openSession({ host: "omp", sessionId: "foreign", cwd: join(root, "foreign") }, 2_000);
    own.recordSteer({ host: "omp", sessionId: "own", cwd: join(root, "own") }, "own-receipt", ["shared"]);
    other.recordSteer({ host: "omp", sessionId: "foreign", cwd: join(root, "foreign") }, "foreign-receipt", ["shared"]);
    own.close();
    other.close();
    const auditStore = new SqliteAuditStore(path);
    const violation = {
      id: "violation", ruleId: "shared", clauseId: "clause", code: "CODE", mode: "steer" as const,
      message: "m", path: "a.ts", captures: {}, variables: {},
    };
    for (const [sessionId, workspaceRoot] of [["own", join(root, "own")], ["foreign", join(root, "foreign")]] as const) {
      const audit = auditStore.start({
        sessionId, workspaceRoot, scope: "repository", mode: "log", revision: 1, catalogRevision: null,
        ruleRevisions: [{ ruleId: "shared", revision: 1 }], paths: [],
      });
      auditStore.finish(audit, { status: "completed", violations: [{ ...violation, id: sessionId, path: `${sessionId}.ts` }] });
    }
    auditStore.close();

    const sessionIds = async (query: string) =>
      (await getJson<{ sessions: Array<{ sessionId: string }> }>(daemon, `/api/sessions${query}`)).body.sessions.map(session => session.sessionId);
    // Newest first: `foreign` opened after `own`.
    expect(await sessionIds("")).toEqual(["foreign", "own"]);
    expect(await sessionIds("?since=0&repository=test-repository")).toEqual(["own"]);
    expect((await getJson(daemon, "/api/audits")).body).toMatchObject({ total: 2 });
    expect((await getJson(daemon, "/api/audits?repository=test-repository")).body)
      .toMatchObject({ total: 1, audits: [expect.objectContaining({ sessionId: "own" })] });
    expect((await getJson(daemon, "/api/audits?sessionId=foreign&repository=test-repository")).body).toEqual({ audits: [], total: 0 });
    expect((await getJson(daemon, "/api/violations?since=0&repository=other-repository")).body)
      .toMatchObject({ total: 1, violations: [expect.objectContaining({ sessionId: "foreign" })] });
    const repositoryAudits = await getJson<{ repositories: Array<{ workspaceRoot: string }> }>(daemon, "/api/repository-audits?repository=test-repository");
    expect(repositoryAudits.body.repositories.map(repository => repository.workspaceRoot)).toEqual([join(root, "own")]);
    // Session-addressed reads find a session whichever repository recorded it.
    expect(await getJson(daemon, "/api/sessions/foreign")).toMatchObject({ status: 200, body: { session: { repositoryId: "other-repository" } } });
  });

  it("lists durable audit history through the read-only API", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start();
    expect(await getJson(daemon, "/api/audits")).toEqual({ status: 200, body: { audits: [], total: 0 } });

    const store = new SqliteSessionStore(join(root, "rerail.sqlite"), { repositoryId: "test-repository" });
    store.openSession({ host: "omp", sessionId: "s1", cwd: "/workspace" });
    store.close();
    const audits = new SqliteAuditStore(join(root, "rerail.sqlite"));
    const auditId = audits.start({
      sessionId: "s1",
      workspaceRoot: "/workspace",
      scope: "touched-files",
      mode: "log",
      revision: 4,
      catalogRevision: null,
      ruleRevisions: [],
      paths: ["src/a.ts"],
      ruleProvenance: [],
    });
    audits.finish(auditId, {
      status: "failed",
      failures: [{ clauseId: "clause-a", code: "adapter-error", message: "native error", path: "src/a.ts", stage: "scan" }],
    });
    audits.close();

    expect(await getJson(daemon, "/api/audits?sessionId=s1&scope=touched-files&mode=log&limit=1")).toMatchObject({
      status: 200,
      body: {
        total: 1,
        audits: [expect.objectContaining({
          auditId: auditId,
          status: "failed",
          scope: "touched-files",
          mode: "log",
          paths: ["src/a.ts"],
          violations: [],
          failures: [{ clauseId: "clause-a", code: "adapter-error", message: "native error", path: "src/a.ts", stage: "scan" }],
          catalogRevision: null,
          ruleRevisions: [],
        })],
      },
    });
    expect(await getJson(daemon, "/api/audits?limit=201")).toMatchObject({ status: 400, body: { error: "invalid-request" } });
    expect(await getJson(daemon, "/api/audits?scope=delivery")).toMatchObject({ status: 400, body: { error: "invalid-request" } });
  });

  it("queries one full audit per historically audited repository", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    // Absolute on this platform, as every session's folder is: the audit control resolves the folder it is given.
    const repoA = resolve("/workspace/repo-a");
    const repoB = resolve("/workspace/repo-b");
    const repoC = resolve("/workspace/repo-c");
    const path = join(root, "rerail.sqlite");
    const sessionStore = new SqliteSessionStore(path, { repositoryId: "test-repository" });
    sessionStore.openSession({ host: "omp", sessionId: "repo-a-session", cwd: repoA });
    sessionStore.openSession({ host: "omp", sessionId: "repo-b-session", cwd: repoB });
    sessionStore.openSession({ host: "omp", sessionId: "repo-c-session", cwd: repoC });
    const controls = new SqliteAuditControlStore(path);
    expect(controls.claimRepositoryAudit("repo-a-session", repoA)).toBe(true);
    const audits = new SqliteAuditStore(path);
    const repositoryAuditId = audits.start({
      sessionId: "repo-a-session",
      workspaceRoot: repoA,
      scope: "repository",
      mode: "log",
      revision: 1,
      catalogRevision: "catalog-a",
      ruleRevisions: [{ ruleId: "security", revision: 2 }],
      paths: [],
    });
    audits.finish(repositoryAuditId, {
      status: "failed",
      violations: [
        {
          id: "unsafe-redirect",
          ruleId: "security",
          clauseId: "redirect",
          code: "UNSAFE_REDIRECT",
          mode: "block",
          message: "Validate redirect targets.",
          path: "src/routes.ts",
          captures: {},
          variables: {},
        },
        {
          id: "debug-log",
          ruleId: "quality",
          clauseId: "logging",
          code: "DEBUG_LOG",
          mode: "steer",
          message: "Remove debug logging.",
          path: "src/logger.ts",
          captures: {},
          variables: {},
        },
      ],
      failures: [{
        clauseId: "parse",
        code: "budget-exceeded",
        message: "Source exceeds the per-file byte budget",
        path: "generated/client.ts",
        stage: "read",
      }],
      // The run had 30 more failures than it lists; the repository listing counts them.
      unlistedFailureCount: 30,
    });
    controls.finishRepositoryAudit("repo-a-session", repoA, repositoryAuditId, "failed", "Source exceeds the per-file byte budget");
    const historicalAuditId = audits.start({
      sessionId: "repo-b-session",
      workspaceRoot: repoB,
      scope: "repository",
      mode: "steer",
      revision: 1,
      catalogRevision: null,
      ruleRevisions: [],
      paths: [],
    });
    audits.finish(historicalAuditId, { status: "completed" });
    const touchedAuditId = audits.start({
      sessionId: "repo-c-session",
      workspaceRoot: repoC,
      scope: "touched-files",
      mode: "log",
      revision: 1,
      catalogRevision: null,
      ruleRevisions: [],
      paths: ["src/file.ts"],
    });
    audits.finish(touchedAuditId, { status: "completed" });
    audits.close(); controls.close(); sessionStore.close();
    const daemon = await start();

    expect(await getJson(daemon, "/api/repository-audits?limit=10")).toEqual({
      status: 200,
      body: {
        repositories: [
          {
            workspaceRoot: repoA,
            repositoryAudit: {
              sessionId: "repo-a-session",
              auditId: repositoryAuditId,
              status: "failed",
              startedAt: expect.any(Number),
              finishedAt: expect.any(Number),
              error: "Source exceeds the per-file byte budget",
            },
            audit: {
              auditId: repositoryAuditId,
              scope: "repository",
              status: "failed",
              startedAt: expect.any(Number),
              finishedAt: expect.any(Number),
              revision: 1,
              catalogRevision: "catalog-a",
              ruleRevisionCount: 1,
              violationCount: 2,
              failureCount: 31,
              unlistedFailureCount: 30,
            },
          },
          {
            workspaceRoot: repoB,
            repositoryAudit: null,
            audit: null,
          },
          {
            workspaceRoot: repoC,
            repositoryAudit: null,
            audit: null,
          },
        ],
        total: 3,
      },
    });
    expect(await getJson(daemon, `/api/repository-audits/${repositoryAuditId}/entries?kind=violation&mode=block&path=routes&q=redirect&limit=20`)).toEqual({
      status: 200,
      body: {
        entries: [{
          kind: "violation",
          violation: expect.objectContaining({
            id: "unsafe-redirect",
            code: "UNSAFE_REDIRECT",
            mode: "block",
            path: "src/routes.ts",
            message: "Validate redirect targets.",
          }),
        }],
        total: 1,
      },
    });
    expect(await getJson(daemon, `/api/repository-audits/${repositoryAuditId}/entries?mode=steer`)).toMatchObject({
      status: 200,
      body: { entries: [{ kind: "violation", violation: { id: "debug-log", mode: "steer" } }], total: 1 },
    });
    expect(await getJson(daemon, `/api/repository-audits/${repositoryAuditId}/entries?severity=error`)).toMatchObject({
      status: 400,
      body: { error: "invalid-request" },
    });
    expect(await getJson(daemon, `/api/repository-audits/${historicalAuditId}/entries`)).toMatchObject({
      status: 404,
      body: { error: "repository-audit-not-found" },
    });
  });

  it("takes a free port when another process holds the default one and no port was asked for", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const blocker = createServer();
    // Either this test holds the default port or another process already does; both leave it taken.
    const held = await new Promise<boolean>((resolveHeld) => {
      blocker.once("error", () => resolveHeld(false));
      blocker.listen(DEFAULT_DAEMON_PORT, "127.0.0.1", () => resolveHeld(true));
    });
    try {
      process.env.RERAIL_HOME = join(root, "home");
      const daemon = await RerailDaemon.start({
        version: "0.0.0-test",
        databasePath: join(root, "rerail.sqlite"),
        workspaceRoot: root,
        nativeHealth: healthyNative,
        accessToken: ACCESS,
      });
      daemons.push(daemon);
      expect(daemon.port).not.toBe(DEFAULT_DAEMON_PORT);
      expect((await getJson(daemon, "/healthz")).status).toBe(200);
    } finally {
      if (held) await new Promise<void>((resolveClosed) => blocker.close(() => resolveClosed()));
    }
  });

  it("refuses an explicit port another process holds", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const blocker = createServer();
    await new Promise<void>((resolveListening) => blocker.listen(0, "127.0.0.1", () => resolveListening()));
    try {
      const { port } = blocker.address() as { port: number };
      await expect(start({ port })).rejects.toMatchObject({ code: "EADDRINUSE" });
    } finally {
      await new Promise<void>((resolveClosed) => blocker.close(() => resolveClosed()));
    }
  });

  it("comes back on the port it last listened on, and moves only when another process holds it", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    process.env.RERAIL_HOME = join(root, "home");
    const portFile = join(root, "daemon-port.json");
    const options = { version: "0.0.0-test", databasePath: join(root, "rerail.sqlite"), workspaceRoot: root, nativeHealth: healthyNative, portFile };
    const probe = createServer();
    await new Promise<void>((resolveListening) => probe.listen(0, "127.0.0.1", () => resolveListening()));
    const { port } = probe.address() as { port: number };
    await new Promise<void>((resolveClosed) => probe.close(() => resolveClosed()));

    // An explicit port is remembered, and a later start without one comes back on it, so dashboard links still work.
    const first = await RerailDaemon.start({ ...options, port });
    daemons.push(first);
    await first.close();
    const second = await RerailDaemon.start(options);
    daemons.push(second);
    expect(second.port).toBe(port);
    expect(second.state().portTaken).toBeUndefined();
    await second.close();

    const blocker = createServer();
    await new Promise<void>((resolveListening) => blocker.listen(port, "127.0.0.1", () => resolveListening()));
    try {
      const third = await RerailDaemon.start(options);
      daemons.push(third);
      expect(third.port).not.toBe(port);
      // Open tabs and links point at the port another process now holds: the record says so, for `rerail status`.
      expect(third.state().portTaken).toBe(port);
      expect(JSON.parse(await readFile(portFile, "utf8"))).toEqual({ port: third.port });
    } finally {
      await new Promise<void>((resolveClosed) => blocker.close(() => resolveClosed()));
    }
  });

  /** `count` distinct ports free a moment ago on loopback: each held at once, then all let go. */
  async function freePorts(count: number): Promise<number[]> {
    const servers = Array.from({ length: count }, () => createServer());
    await Promise.all(servers.map(async server => await new Promise<void>((resolveListening) => server.listen(0, "127.0.0.1", () => resolveListening()))));
    const ports = servers.map(server => (server.address() as { port: number }).port);
    await Promise.all(servers.map(async server => await new Promise<void>((resolveClosed) => server.close(() => resolveClosed()))));
    return ports;
  }

  // A daemon started in place of another tries that daemon's port first, so a dashboard link shown for it still answers:
  // OMP's and Pi's attach asks for any free port, a hook's replacement and the daemon's own restart for none. Where
  // another program holds that port it goes on as it would without one, and its start does not fail. Either way that
  // port stays the other daemon's, so later starts keep the port the home remembers.
  it.each([
    { asked: "any free port", port: 0, then: "a free one" },
    { asked: "no port", port: undefined, then: "the remembered one" },
  ])("asked for $asked in place of another daemon, takes that daemon's port or else $then, and remembers neither", async ({ port }) => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    process.env.RERAIL_HOME = join(root, "home");
    const portFile = join(root, "daemon-port.json");
    const stateFile = join(root, "daemon.json");
    const [old = 0, remembered = 0] = await freePorts(2);
    await writeFile(portFile, `${JSON.stringify({ port: remembered })}\n`);
    const options = { version: "0.0.0-test", databasePath: join(root, "rerail.sqlite"), workspaceRoot: root, nativeHealth: healthyNative, portFile, stateFile, preferredPort: old, ...(port === undefined ? {} : { port }) };

    const blocker = createServer();
    await new Promise<void>((resolveListening) => blocker.listen(old, "127.0.0.1", () => resolveListening()));
    try {
      const moved = await RerailDaemon.start(options);
      daemons.push(moved);
      if (port === undefined) expect(moved.port).toBe(remembered);
      else expect([old, remembered]).not.toContain(moved.port);
      // Every link Rerail shows comes from the state file.
      expect((JSON.parse(await readFile(stateFile, "utf8")) as DaemonState).url).toBe(`http://127.0.0.1:${moved.port}/`);
      await moved.close();
    } finally {
      await new Promise<void>((resolveClosed) => blocker.close(() => resolveClosed()));
    }

    const back = await RerailDaemon.start(options);
    daemons.push(back);
    expect(back.port).toBe(old);
    expect(JSON.parse(await readFile(portFile, "utf8"))).toEqual({ port: remembered });
  });

  // A daemon started on a port the person named restarts with that port and the same one to try first; it is theirs.
  it("remembers a port it was given, even where it is also the port to try first", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const portFile = join(root, "daemon-port.json");
    const [named = 0] = await freePorts(1);
    const daemon = await start({ port: named, preferredPort: named, portFile });
    expect(daemon.port).toBe(named);
    expect(JSON.parse(await readFile(portFile, "utf8"))).toEqual({ port: named });
  });

  it("restarts itself trying first the port it listens on, in place of any it was given to try", () => {
    const entry = "/package/dist/daemon/daemon-entry.js";
    expect(relaunchArguments([entry, "--port", "0", "--state-file", "/home/daemon.json"], 41234))
      .toEqual([entry, "--port", "0", "--state-file", "/home/daemon.json", "--prefer-port", "41234"]);
    expect(relaunchArguments([entry, "--prefer-port", "4737", "--port", "0"], 41234)).toEqual([entry, "--port", "0", "--prefer-port", "41234"]);
  });

  // A port below 1024 is refused (EACCES) to an unprivileged process on most systems, as a port Windows reserved is.
  it("moves on from a remembered port it is refused", async (context) => {
    const probe = createServer();
    const { promise: probed, resolve: refused } = Promise.withResolvers<boolean>();
    probe.once("error", (error: NodeJS.ErrnoException) => refused(error.code === "EACCES"));
    probe.listen(1, "127.0.0.1", () => probe.close(() => refused(false)));
    if (!(await probed)) context.skip();
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    process.env.RERAIL_HOME = join(root, "home");
    const portFile = join(root, "daemon-port.json");
    await writeFile(portFile, `${JSON.stringify({ port: 1 })}\n`);
    const daemon = await RerailDaemon.start({ version: "0.0.0-test", databasePath: join(root, "rerail.sqlite"), workspaceRoot: root, nativeHealth: healthyNative, portFile });
    daemons.push(daemon);
    expect(daemon.port).not.toBe(1);
  });

  /**
   * Runs `body` while a listen on `port` fails as on an address the machine cannot bind (EADDRNOTAVAIL), an error that
   * is neither held nor refused; a listen on any other port goes through. No socket binds `port`, so every system
   * gives the same error.
   */
  async function withPortUnbindable<T>(port: number, body: () => Promise<T>): Promise<T> {
    const listen = NetServer.prototype.listen;
    const unbindable = vi.spyOn(NetServer.prototype, "listen").mockImplementation(function (this: NetServer, ...args: Parameters<NetServer["listen"]>) {
      if (args[0] !== port) return listen.apply(this, args);
      const error = Object.assign(new Error(`listen EADDRNOTAVAIL: address not available 127.0.0.1:${port}`), { code: "EADDRNOTAVAIL" });
      process.nextTick(() => this.emit("error", error));
      return this;
    });
    try {
      return await body();
    } finally {
      unbindable.mockRestore();
    }
  }

  // The port a daemon started in place of another tries first is only a first try: where it cannot be had for any
  // reason, the start goes on as `port` says, as from the remembered port, so the person still has a daemon.
  it("moves on from the port it tries first whatever the error, and runs on a free port", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const tried = DEFAULT_DAEMON_PORT + 1;
    const daemon = await withPortUnbindable(tried, async () => await start({ preferredPort: tried, portFile: join(root, "daemon-port.json") }));
    expect(daemon.port).not.toBe(tried);
    expect((await getJson(daemon, "/healthz")).status).toBe(200);
  });

  // The default port is no wish: an error on it that is neither held nor refused fails the start.
  it("fails the start on an error on the default port that is neither held nor refused", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    process.env.RERAIL_HOME = join(root, "home");
    const options = { version: "0.0.0-test", databasePath: join(root, "rerail.sqlite"), workspaceRoot: root, nativeHealth: healthyNative, portFile: join(root, "daemon-port.json") };
    await expect(withPortUnbindable(DEFAULT_DAEMON_PORT, async () => await RerailDaemon.start(options))).rejects.toMatchObject({ code: "EADDRNOTAVAIL" });
  });

  it("records the engine pipe it listens on when another process holds the default one", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const databasePath = join(root, "rerail.sqlite");
    const held = defaultEngineSocketPath(databasePath, "win32");
    // Off Windows the pipe name is a relative path: a Unix socket in the current folder, held as a pipe would be.
    const previousFolder = process.cwd();
    process.chdir(root);
    const squatter = createServer((_request, response) => response.writeHead(400).end("{}"));
    await new Promise<void>((resolveListening) => squatter.listen(held, () => resolveListening()));
    try {
      const daemon = await start({ databasePath, enginePlatform: "win32", stateFile: join(root, "daemon.json") });
      const recorded = JSON.parse(await readFile(join(root, "daemon.json"), "utf8")) as DaemonState;
      expect(recorded.kernelSocketPath).not.toBe(held);
      expect(recorded.kernelSocketPath.startsWith(`${held}-`)).toBe(true);
      expect(daemon.state().kernelSocketPath).toBe(recorded.kernelSocketPath);
      await daemon.close();
    } finally {
      await new Promise<void>((resolveClosed) => squatter.close(() => resolveClosed()));
      process.chdir(previousFolder);
    }
  });

  // Review of #49 (N1): a resource that fails to close does not keep the next one open.
  it("releases its engine socket on a failed start even when the native session server fails to close", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const databasePath = join(root, "rerail.sqlite");
    const stateFile = join(root, "daemon.json");
    await mkdir(stateFile);
    const close = vi.spyOn(NativeSessionServer.prototype, "close").mockRejectedValueOnce(new Error("close failed"));
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    // Windows refuses to rename the state file over a folder with EPERM; elsewhere the rename fails with EISDIR.
    await expect(start({ stateFile })).rejects.toThrow(process.platform === "win32" ? /EPERM/u : /EISDIR|illegal operation on a directory/u);
    expect(close).toHaveBeenCalledTimes(1);
    expect(existsSync(defaultEngineSocketPath(databasePath))).toBe(false);
    // Review of #49 (N5): the failed close is on record.
    expect(stderr).toHaveBeenCalledWith("rerail daemon: could not close the native session server after a failed start: close failed\n");
    stderr.mockRestore();
  });

  describe.runIf(process.platform !== "win32")("engine socket directory another user took first", () => {
    const originalTmpdir = process.env.TMPDIR;

    /** A short root (a socket path must fit 104 bytes on macOS) whose temp directory already holds `rerail-<uid>`, open to all. */
    async function squattedTemp(): Promise<string> {
      root = await realpath(await mkdtemp("/tmp/rerail-daemon-"));
      process.env.TMPDIR = join(root, "tmp");
      const squatted = join(root, "tmp", `rerail-${process.getuid!()}`);
      await mkdir(squatted, { recursive: true });
      await chmod(squatted, 0o777);
      return squatted;
    }

    afterEach(() => {
      if (originalTmpdir === undefined) delete process.env.TMPDIR;
      else process.env.TMPDIR = originalTmpdir;
    });

    it("listens in a run folder beside its database, which its state file names for hooks", async () => {
      const squatted = await squattedTemp();
      const stateFile = join(root, "daemon.json");
      startTestRepository(root, join(root, "rerail.sqlite"));
      await start({ stateFile });
      // Test boundary: the state file a hook reads, parsed and asserted right after.
      const state = JSON.parse(await readFile(stateFile, "utf8")) as DaemonState;
      expect(dirname(state.kernelSocketPath)).toBe(join(root, "run"));
      expect((await lstat(state.kernelSocketPath)).isSocket()).toBe(true);
      expect(await readdir(squatted)).toEqual([]);
      await ingestEngineEvent({ socketPath: state.kernelSocketPath, accessToken: state.accessToken! }, {
        kind: "session-start", eventId: "start-fallback",
        session: { host: "claude-code", sessionId: "fallback-session", cwd: root },
      });
      const response = await fetch(new URL("/api/sessions", state.url));
      expect(await response.json()).toMatchObject({ sessions: [{ sessionId: "fallback-session" }] });
    });

    it("refuses to start when the run folder is refused too, naming each directory and what to do", async () => {
      const squatted = await squattedTemp();
      await mkdir(join(root, "run"), { mode: 0o700 });
      await chmod(join(root, "run"), 0o755);
      const started = start();
      await expect(started).rejects.toThrow(`${squatted}: it has mode 777, not 700. Remove ${squatted}`);
      await expect(started).rejects.toThrow(`${join(root, "run")}: it has mode 755, not 700. Remove ${join(root, "run")}`);
    });
  });

  it("publishes every operation in the OpenAPI document", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start();
    const { status, body } = await getJson<{ openapi: string; paths: Record<string, Record<string, { operationId: string }>> }>(daemon, "/openapi.json");
    expect(status).toBe(200);
    expect(body.openapi).toBe("3.1.0");
    const operationIds = Object.values(body.paths).flatMap(methods => Object.values(methods).map(route => route.operationId)).sort();
    expect(operationIds).toEqual(operations.map(operation => operation.id).sort());
    expect(body.paths["/api/library-rules/{id}"]?.put).toBeDefined();
  });

  it("declines standalone MCP event streams instead of advertising a connection that immediately closes", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start();
    const response = await fetch(new URL("/mcp", daemon.url), {
      headers: { Accept: "text/event-stream" },
      signal: AbortSignal.timeout(3_000),
    });
    await response.body?.cancel();
    expect(response.status).toBe(405);
    expect(response.headers.get("Allow")).toBe("POST");
  });

  /**
   * A POST to `path` with a `bytes`-byte body: declared in `Content-Length` and never sent, or sent chunked in pieces
   * with no declared length. Resolves with the answer, which a limit gives before the body is read.
   */
  function sizedPost(daemon: RerailDaemon, path: string, bytes: number, sent: "declared" | "chunked"): Promise<{ status: number; body: unknown }> {
    const { promise, resolve, reject } = Promise.withResolvers<{ status: number; body: unknown }>();
    let answered = false;
    const outgoing = httpRequest(new URL(path, daemon.url), {
      method: "POST",
      headers: {
        [ACCESS_HEADER]: ACCESS,
        "content-type": "application/json",
        accept: "application/json, text/event-stream",
        ...(sent === "declared" ? { "content-length": bytes } : {}),
      },
    }, (incoming) => {
      answered = true;
      const chunks: Buffer[] = [];
      incoming.on("data", chunk => chunks.push(chunk));
      incoming.on("end", () => {
        const text = Buffer.concat(chunks).toString();
        const json = incoming.headers["content-type"]?.startsWith("application/json") === true;
        resolve({ status: incoming.statusCode!, body: json ? JSON.parse(text) : text });
        outgoing.destroy();
      });
      incoming.on("error", reject);
    });
    // Writing a body the daemon stopped reading may fail once it has answered; the answer is what is asserted.
    outgoing.on("error", (error) => {
      if (!answered) reject(error);
    });
    if (sent === "declared") {
      outgoing.flushHeaders();
    } else {
      const piece = Buffer.alloc(1024 * 1024, " ");
      for (let left = bytes; left > 0; left -= piece.length) outgoing.write(left >= piece.length ? piece : piece.subarray(0, left));
      outgoing.end();
    }
    return promise;
  }

  it("answers 413 to a body past each route's limit before the route reads it", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start();
    const apiLimit = 4 * 1024 * 1024;
    const tooLarge = { status: 413, body: { error: "request-too-large", message: expect.any(String) } };
    expect(await sizedPost(daemon, "/api/sessions/s1/audit-requests", apiLimit + 1, "declared")).toEqual(tooLarge);
    expect(await sizedPost(daemon, "/api/sessions/s1/audit-requests", apiLimit + 1, "chunked")).toEqual(tooLarge);
    expect((await sizedPost(daemon, "/api/sessions/s1/audit-requests", apiLimit, "chunked")).status).not.toBe(413);
    expect(await sizedPost(daemon, "/mcp", apiLimit + 1, "declared")).toEqual(tooLarge);
    // The native bridge would refuse this request for its missing bearer token (403) had it read it.
    expect(await sizedPost(daemon, "/native/session", 256 * 1024 * 1024 + 1, "declared")).toEqual(tooLarge);
    expect((await getJson(daemon, "/healthz")).status).toBe(200);
  });

  it("answers an internal error without its text, which the daemon log keeps", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const detail = "cannot read /Users/someone/private/rules.sqlite";
    const daemon = await start({ codingAgents: async () => { throw new Error(detail); } });
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    try {
      const { status, body } = await getJson<{ error: string; message: string }>(daemon, "/api/coding-agents");
      expect(status).toBe(500);
      expect(body.error).toBe("internal");
      expect(JSON.stringify(body)).not.toContain("/Users/someone");
      expect(stderr).toHaveBeenCalledWith(expect.stringContaining(detail));
    } finally {
      stderr.mockRestore();
    }
  });

  /** A `tools/list` request to `url` as a coding agent's MCP client sends it. */
  const toolsListRequest = (url: string | URL): Request =>
    new Request(url, {
      method: "POST",
      headers: { accept: "application/json, text/event-stream", "content-type": "application/json", [ACCESS_HEADER]: ACCESS },
      body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/list" }),
    });

  /** The tools an answer to a {@link toolsListRequest} lists. */
  async function listedTools(answer: Response): Promise<Tool[]> {
    expect(answer.status).toBe(200);
    return ((await answer.json()) as { result: { tools: Tool[] } }).result.tools;
  }

  /**
   * An SDK MCP client on `daemon`'s `/mcp`, sending `headers` too, checking each answer as {@link checksCompiledAtFirstAnswer}
   * says and adding each answer it checks to `checked`.
   */
  async function mcpClient(daemon: RerailDaemon, headers: Record<string, string> = {}, checked: unknown[] = []): Promise<Client> {
    const client = new Client({ name: "rerail-test", version: "0.0.0" }, { jsonSchemaValidator: checksCompiledAtFirstAnswer(checked) });
    const transport = new StreamableHTTPClientTransport(new URL("/mcp", daemon.url), { requestInit: { headers: { [ACCESS_HEADER]: ACCESS, ...headers } } });
    await client.connect(transport as Parameters<Client["connect"]>[0]);
    return client;
  }

  /**
   * The tools whose answers the MCP case's client checks against their output schemas. Its call of `library_rules_get`
   * answers an error, which the client checks against no schema.
   */
  const MCP_CASE_CHECKED_TOOLS = { upsert: "library_rules_upsert", list: "library_rules_list" } as const;

  // Set-up, not what a case checks: the first tools/list in a process writes every tool's schemas as JSON Schema, about
  // a quarter of a second at rest and over 3 s on a fifth of one core, and an SDK client compiles a check of each
  // answer against its tool's output schema, the two the MCP case checks among them. The file lists the tools once
  // before its cases, through an SDK client that compiles those
  // two checks, so each case's listing is a later one whichever of them runs first, the MCP case's client finds the
  // checks by their schema's text, and a case's limit holds only what that case checks.
  beforeAll(async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    try {
      const client = await mcpClient(await start());
      try {
        const checked = new Set<string>(Object.values(MCP_CASE_CHECKED_TOOLS));
        for (const tool of (await client.listTools()).tools) {
          // As the SDK client, a check only for a tool that lists an output schema; the SDK types it more loosely.
          if (checked.has(tool.name) && tool.outputSchema !== undefined) answerCheck(tool.outputSchema as JsonSchemaType);
        }
      } finally {
        await client.close();
      }
    } finally {
      await stopDaemons();
    }
  }, 60_000);

  it("writes each MCP tool's schemas as JSON Schema once, not again for each agent that lists the tools", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start();
    const mcp = new URL("/mcp", daemon.url);
    // zod looks a schema up in its metadata registry each time it writes that schema as JSON Schema.
    const lookups = vi.spyOn(z.globalRegistry, "get");
    const outputs = new Set<unknown>(operations.map(operation => operation.output));
    const written = (): number => lookups.mock.calls.filter(([schema]) => outputs.has(schema)).length;
    try {
      const first = await listedTools(await globalThis.fetch(toolsListRequest(mcp)));
      const afterFirst = written();
      expect(await listedTools(await globalThis.fetch(toolsListRequest(mcp)))).toEqual(first);
      expect(written()).toBe(afterFirst);
      // The count moves when one of those schemas is written.
      z.toJSONSchema(operations[0]!.output);
      expect(written()).toBeGreaterThan(afterFirst);
    } finally {
      lookups.mockRestore();
    }
  });

  it("exposes the same operations as MCP tools over Streamable HTTP", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start();
    const client = await mcpClient(daemon);
    try {
      const tools = await client.listTools();
      expect(tools.tools.map(tool => tool.name).sort()).toEqual(operations.map(operation => operation.id).sort());
      const upsert = tools.tools.find(tool => tool.name === MCP_CASE_CHECKED_TOOLS.upsert)!;
      expect(Object.keys(upsert.inputSchema.properties ?? {}).sort())
        .toEqual(["attach", "checkout", "folder", "id", "kind", "repository", "revision", "rule"]);
      expect(upsert.annotations).toMatchObject({ readOnlyHint: false, destructiveHint: false });

      const conversationRule = MOCK_CONVERSATION_RULES[1]!;
      const created = await client.callTool({ name: MCP_CASE_CHECKED_TOOLS.upsert, arguments: { id: conversationRule.id, kind: "conversation", rule: conversationRule } });
      expect(created.isError).toBeFalsy();
      expect(created.structuredContent).toMatchObject({ rule: { kind: "conversation", revision: 1, rule: conversationRule }, attached: null });
      const listed = await client.callTool({ name: MCP_CASE_CHECKED_TOOLS.list, arguments: {} });
      expect(listed.structuredContent).toMatchObject({ rules: [{ rule: { id: conversationRule.id } }] });
      const missing = await client.callTool({ name: "library_rules_get", arguments: { id: "nope" } });
      expect(missing.isError).toBe(true);
      expect(missing.content).toEqual([{ type: "text", text: "rule-not-found: library rule nope does not exist" }]);
      expect(await getJson(daemon, `/api/library-rules/${conversationRule.id}`)).toMatchObject({ status: 200 });
    } finally {
      await client.close();
    }
  });

  /** The name the OpenAPI document gives the code rule document, and the definition a tool's output schema declares open. */
  const CODE_RULE = "CodeRule";

  /** The tools the operations `names` list as the SDK itself writes them from the same registrations, by name. */
  async function sdkOwnListing(names: readonly string[]): Promise<Map<string, Tool>> {
    const sdk = new McpServer({ name: "rerail", version: "0.0.0-test" });
    for (const name of names) sdk.registerTool(name, mcpToolRegistration(operations.find(operation => operation.id === name)!), () => ({ content: [] }));
    const transport = new WebStandardStreamableHTTPServerTransport({ enableJsonResponse: true });
    await sdk.connect(transport);
    try {
      const tools = await listedTools(await transport.handleRequest(toolsListRequest("http://127.0.0.1/mcp")));
      return new Map(tools.map(tool => [tool.name, tool]));
    } finally {
      await sdk.close();
    }
  }

  /** A tool's listing with no output schema, to compare the rest of it. */
  const withoutOutput = (tool: Tool): Tool => ({ ...tool, outputSchema: undefined });

  /** The definitions of a tool's output schema, by name; the SDK types the schema's other keywords as unknown. */
  const outputDefinitions = (tool: Tool): Record<string, unknown> => (tool.outputSchema?.["definitions"] ?? {}) as Record<string, unknown>;

  /** A tool's output schema but its definitions: the body a validator starts from. */
  const outputBody = (tool: Tool): Record<string, unknown> => Object.fromEntries(Object.entries(tool.outputSchema ?? {}).filter(([key]) => key !== "definitions"));

  /** The name after `prefix` (`#/definitions/`) in each `$ref` of `node`'s JSON text. */
  const refNames = (node: unknown, prefix: string): string[] => JSON.stringify(node ?? null).split(`"$ref":"${prefix}`).slice(1).map(rest => rest.slice(0, rest.indexOf('"')));

  /** The entries of `named` that `node` reaches through a `$ref` after `prefix`, directly or through one reached, sorted. */
  function reachedNames(node: unknown, named: Record<string, unknown>, prefix: string): string[] {
    const reached = new Set<string>();
    const pending = refNames(node, prefix);
    for (let name = pending.pop(); name !== undefined; name = pending.pop()) {
      if (!reached.has(name)) pending.push(...refNames(named[name], prefix));
      reached.add(name);
    }
    return [...reached].sort();
  }

  /** The definitions of a tool's output schema that its body reaches through `$ref`, directly or through one reached, sorted. */
  const reachedDefinitions = (tool: Tool): string[] => reachedNames(outputBody(tool), outputDefinitions(tool), "#/definitions/");

  /** Whether `node` is a JSON object or array, whose entries a comparison reads one by one. */
  const isJsonNode = (node: unknown): node is Record<string, unknown> => typeof node === "object" && node !== null;

  /** The definition a node's `$ref` names, or undefined for a node that is no reference to one. */
  function definitionRef(node: unknown): string | undefined {
    const ref = isJsonNode(node) ? node["$ref"] : undefined;
    return typeof ref === "string" && ref.startsWith("#/definitions/") ? ref.slice("#/definitions/".length) : undefined;
  }

  /** `node`, or the definition of `definitions` it refers to. */
  const definedAs = (node: unknown, definitions: Record<string, unknown>): unknown => {
    const name = definitionRef(node);
    return name === undefined ? node : definitions[name];
  };

  /** A listed output schema and the SDK's own for the same tool, as {@link differencesFrom} compares them. */
  interface OwnComparison {
    readonly listed: Record<string, unknown>;
    readonly own: Record<string, unknown>;
    readonly isRuleDocument: (node: unknown) => boolean;
    /** The pairs of definitions already compared, so a recursive part is compared once. */
    readonly compared: Set<string>;
  }

  /**
   * The paths where `mine`, a node of a listed output schema, is not `theirs`, the same node of the SDK's own: every
   * keyword compared, a `$ref` read as its definition on each side, and a reference to the open code rule document
   * only where the SDK's own writes a code rule document out.
   */
  function differencesFrom(mine: unknown, theirs: unknown, path: string, comparison: OwnComparison): string[] {
    const [mineRef, theirRef] = [definitionRef(mine), definitionRef(theirs)];
    if (mineRef === CODE_RULE) return comparison.isRuleDocument(definedAs(theirs, comparison.own)) ? [] : [`${path}: no code rule there`];
    if (mineRef === undefined && theirRef === undefined) return entryDifferences(mine, theirs, path, comparison);
    const pair = `${mineRef}|${theirRef}`;
    if (comparison.compared.has(pair)) return [];
    comparison.compared.add(pair);
    return differencesFrom(definedAs(mine, comparison.listed), definedAs(theirs, comparison.own), path, comparison);
  }

  /** {@link differencesFrom} of two nodes that are no references: a value compared whole, an object or array by entry. */
  function entryDifferences(mine: unknown, theirs: unknown, path: string, comparison: OwnComparison): string[] {
    if (!isJsonNode(mine) || !isJsonNode(theirs) || Array.isArray(mine) !== Array.isArray(theirs)) return Object.is(mine, theirs) ? [] : [path];
    const keys = new Set([...Object.keys(mine), ...Object.keys(theirs)]);
    return [...keys].flatMap(key => differencesFrom(mine[key], theirs[key], `${path}/${key}`, comparison));
  }

  /** Whether a node is the code rule document written out: an object schema with the document's own fields. */
  function codeRuleDocumentTest(): (node: unknown) => boolean {
    const own = z.toJSONSchema(codeRuleSchema, { target: "draft-7", io: "output" }) as { properties?: Record<string, unknown> };
    const fields = JSON.stringify(Object.keys(own.properties ?? {}).sort());
    return node => {
      const properties = isJsonNode(node) ? node["properties"] : undefined;
      return isJsonNode(properties) && JSON.stringify(Object.keys(properties).sort()) === fields;
    };
  }

  /** Whether `node` or a node below it passes `test`. */
  const containsNode = (node: unknown, test: (node: unknown) => boolean): boolean => test(node) || (isJsonNode(node) && Object.values(node).some(value => containsNode(value, test)));

  it("lists each MCP tool as the SDK itself writes it above the code rule document", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start();
    const tools = await listedTools(await globalThis.fetch(toolsListRequest(new URL("/mcp", daemon.url))));
    const own = await sdkOwnListing(tools.map(tool => tool.name));
    expect(tools.map(withoutOutput)).toEqual(tools.map(tool => withoutOutput(own.get(tool.name)!)));
    const isRuleDocument = codeRuleDocumentTest();
    for (const tool of tools) {
      const ownTool = own.get(tool.name)!;
      // Every keyword above the code rule documents is the SDK's own: each record's fields, their types, which are
      // required, and each strict record closed to other fields.
      const comparison = { listed: outputDefinitions(tool), own: outputDefinitions(ownTool), isRuleDocument, compared: new Set<string>() };
      expect(differencesFrom(outputBody(tool), outputBody(ownTool), "", comparison), tool.name).toEqual([]);
      // Each definition left is one the answer reaches: none that only the code rule document reached.
      expect(Object.keys(outputDefinitions(tool)).sort(), tool.name).toEqual(reachedDefinitions(tool));
      if (!(CODE_RULE in outputDefinitions(tool))) expect(tool.outputSchema, tool.name).toEqual(ownTool.outputSchema);
    }
  });

  /** The keywords that only annotate a schema, for which a validator compiles no check. */
  const ANNOTATIONS = new Set(["$schema", "$comment", "title", "description", "examples", "default", "deprecated", "readOnly", "writeOnly"]);

  /** Whether a node is an object with no entries: `{}`, as a schema any value, as named schemas none. */
  const isEmptyObject = (node: unknown): boolean => isJsonNode(node) && !Array.isArray(node) && Object.keys(node).length === 0;

  /**
   * The keywords an object schema may hold that restrict nothing, each with the values at which it restricts nothing:
   * zod writes `z.looseObject({})` with an empty `properties` and an `additionalProperties` of `{}`.
   */
  const UNRESTRICTING: ReadonlyMap<string, (value: unknown) => boolean> = new Map([
    ["type", (value: unknown) => value === "object"],
    ["properties", isEmptyObject],
    ["additionalProperties", (value: unknown) => value === true || isEmptyObject(value)],
  ]);

  /**
   * Whether an output schema's definition is declared open: any object, a schema of type object whose other keywords
   * are annotations or restrict nothing, so none that restricts the object (a `properties` that names a field,
   * `required`, an `additionalProperties` of `false` or of a schema with a keyword, a `$ref`, a combinator).
   */
  const declaredOpen = (definition: unknown): boolean =>
    isJsonNode(definition) && definition["type"] === "object"
    && Object.entries(definition).every(([key, value]) => ANNOTATIONS.has(key) || UNRESTRICTING.get(key)?.(value) === true);

  /** How an output schema's definition of the code rule document declares it: open, written out, or none. */
  const documentDeclared = (definition: unknown): string => (definition === undefined ? "none" : declaredOpen(definition) ? "open" : "written out");

  /** The part of the OpenAPI document the open document case reads. */
  interface OpenApiDocument {
    readonly paths: Record<string, Record<string, { operationId: string; responses: Record<string, { content?: Record<string, { schema: unknown }> }> }>>;
    readonly components: { schemas: Record<string, unknown> };
  }

  /** The operations whose answer, as the OpenAPI document gives it, reaches the component `name`. */
  function operationsReaching(document: OpenApiDocument, name: string): string[] {
    const answers = Object.values(document.paths).flatMap(path => Object.values(path))
      .map(operation => ({ id: operation.operationId, answer: operation.responses["200"]?.content?.["application/json"]?.schema }));
    return answers.filter(({ answer }) => reachedNames(answer, document.components.schemas, "#/components/schemas/").includes(name)).map(({ id }) => id).sort();
  }

  /** The tools whose answers hold a code rule, as the OpenAPI document `daemon` serves gives each answer, sorted. */
  async function codeRuleHolders(daemon: RerailDaemon): Promise<string[]> {
    return operationsReaching((await getJson<OpenApiDocument>(daemon, "/openapi.json")).body, CODE_RULE);
  }

  /** `node` with each `$ref` written as `#`: a part of a schema reads the same whatever its definitions are named. */
  function withRefsBlank(node: unknown): unknown {
    if (!isJsonNode(node)) return node;
    if (Array.isArray(node)) return node.map(withRefsBlank);
    return Object.fromEntries(Object.entries(node).map(([key, value]) => [key, key === "$ref" ? "#" : withRefsBlank(value)]));
  }

  /**
   * The code rule document's recursive parts (AST rules, predicates, queries and the rest), each by its shape with its
   * `$ref`s blank, named by the definition zod gives it as it writes the document alone: zod moves only a schema that
   * recurs into a definition, and writes it the same in every schema that holds it, but for its definitions' names.
   */
  function ruleDocumentParts(): Map<string, string> {
    const alone = z.toJSONSchema(codeRuleSchema, { target: "draft-7", io: "output" }) as { definitions?: Record<string, unknown> };
    return new Map(Object.entries(alone.definitions ?? {}).map(([name, part]) => [JSON.stringify(withRefsBlank(part)), `part ${name}`]));
  }

  /** The nodes of `node` at any depth, itself first; with `stop`, none below a node it passes, nor that node. */
  function nodesOf(node: unknown, stop: (node: unknown) => boolean = () => false): unknown[] {
    if (stop(node)) return [];
    return isJsonNode(node) ? [node, ...Object.values(node).flatMap(value => nodesOf(value, stop))] : [node];
  }

  /** The nodes the body of a tool's output schema reaches, a `$ref` read as its definition, none in a code rule document. */
  function nodesOutsideRules(tool: Tool, isRuleDocument: (node: unknown) => boolean): unknown[] {
    const definitions = outputDefinitions(tool);
    const reached = new Set<string>();
    const nodes: unknown[] = [];
    const pending: unknown[] = [outputBody(tool)];
    while (pending.length > 0) {
      const found = nodesOf(pending.pop(), isRuleDocument);
      nodes.push(...found);
      for (const name of new Set(found.map(definitionRef))) {
        if (name === undefined || reached.has(name)) continue;
        reached.add(name);
        pending.push(definitions[name]);
      }
    }
    return nodes;
  }

  /** The names of the parts of `parts` among `nodes`, sorted. */
  const partsAmong = (nodes: unknown[], parts: ReadonlyMap<string, string>): string[] =>
    [...new Set(nodes.flatMap(node => parts.get(JSON.stringify(withRefsBlank(node))) ?? []))].sort();

  /**
   * The parts of the code rule document `tool`'s listing keeps anywhere, under any name, but those `ownTool`, the SDK's
   * own listing of it, reaches outside a code rule: repository_rules_get's rule records hold rule values in `config`.
   */
  function keptParts(tool: Tool, ownTool: Tool, parts: ReadonlyMap<string, string>, isRuleDocument: (node: unknown) => boolean): string[] {
    const outside = new Set(partsAmong(nodesOutsideRules(ownTool, isRuleDocument), parts));
    return partsAmong(nodesOf(tool.outputSchema), parts).filter(part => !outside.has(part));
  }

  it("declares open in each MCP tool whose answer holds a code rule the document the OpenAPI document names, and none of its parts", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start();
    const tools = await listedTools(await globalThis.fetch(toolsListRequest(new URL("/mcp", daemon.url))));
    const holders = await codeRuleHolders(daemon);
    const holder = tools.find(tool => holders.includes(tool.name));
    expect(holder).toBeDefined();
    const own = await sdkOwnListing(tools.map(tool => tool.name));
    const isRuleDocument = codeRuleDocumentTest();
    // The document's parts, found by their shape: the SDK's own listing of a tool that holds the document has each.
    const parts = ruleDocumentParts();
    expect(parts.size).toBeGreaterThan(0);
    expect(partsAmong(nodesOf(own.get(holder!.name)!.outputSchema), parts)).toEqual([...parts.values()].sort());
    // Each tool whose answer holds a code rule declares the document open by that name; no listing writes the document
    // out, nor keeps one of its parts under any name.
    const listings = tools.map(tool => ({
      tool: tool.name,
      document: documentDeclared(outputDefinitions(tool)[CODE_RULE]),
      parts: keptParts(tool, own.get(tool.name)!, parts, isRuleDocument),
      writtenOut: containsNode(tool.outputSchema ?? {}, isRuleDocument),
    }));
    expect(listings).toEqual(tools.map(tool => ({ tool: tool.name, document: holders.includes(tool.name) ? "open" : "none", parts: [], writtenOut: false })));
  });

  /** The keywords whose value maps names to schemas: each key there is a name, not a keyword. */
  const NAMED_SCHEMAS = new Set(["properties", "patternProperties", "definitions", "$defs"]);

  /** The schema nodes of `node`: each JSON value in it but an annotation's; `named` when `node` maps names to schemas. */
  function schemaNodes(node: unknown, named = false): number {
    if (!isJsonNode(node)) return 1;
    return Object.entries(node).reduce((nodes, [key, value]) => nodes + keywordNodes(key, value, named), 1);
  }

  /** The schema nodes of one entry's value: none for an annotation's. */
  const keywordNodes = (key: string, value: unknown, named: boolean): number =>
    named || !ANNOTATIONS.has(key) ? schemaNodes(value, !named && NAMED_SCHEMAS.has(key)) : 0;

  /**
   * The parts of a tool's output schema a validator compiles, as the SDK's Ajv compiles it: its body; each definition
   * the body reaches that holds a `$ref` once, as one function every reference calls; and each one that holds none once
   * for each reference to it, since Ajv writes such a definition in place at each one (its `inlineRefs` option, on by
   * default).
   */
  function compiledParts(tool: Tool): unknown[] {
    const definitions = outputDefinitions(tool);
    const shared = reachedDefinitions(tool).filter(name => refNames(definitions[name], "").length > 0);
    const compiledOnce = [outputBody(tool), ...shared.map(name => definitions[name])];
    const inPlace = compiledOnce.flatMap(node => refNames(node, "#/definitions/")).filter(name => !shared.includes(name));
    return [...compiledOnce, ...inPlace.map(name => definitions[name])];
  }

  /** The schema nodes a validator compiles of a tool's output schema: those of each of its {@link compiledParts}. */
  const compiledNodes = (tool: Tool): number => compiledParts(tool).reduce<number>((nodes, node) => nodes + schemaNodes(node), 0);

  /**
   * The most schema nodes one tool's answer check may give a validator to compile. An SDK client compiles a check of
   * every listed output schema at each listing, and its compile time follows the nodes it compiles, not the text of their
   * descriptions. Today's largest check, as `compiledNodes` counts it over the test daemon's listing, is
   * repository_rules_get's, 1,398 nodes, whose rule records write their decider fields out once for each kind of rule;
   * the budget leaves it a quarter more. The open code rule document is today's only definition with no `$ref`, and each
   * check refers to it once, so counting such a definition at each reference moves no total. The document written out
   * adds about 5,450 nodes to a check, and its grammar but for its recursive parts about 1,000.
   */
  const ANSWER_CHECK_MAX_NODES = 1_750;

  /** Each tool `daemon` lists with an output schema. */
  async function listedOutputs(daemon: RerailDaemon): Promise<Tool[]> {
    const tools = await listedTools(await globalThis.fetch(toolsListRequest(new URL("/mcp", daemon.url))));
    return tools.filter(tool => tool.outputSchema !== undefined);
  }

  // What each listed tool gives a client to compile, which no load on the machine changes.
  it("lists every MCP tool's answer check within the schema nodes a client compiles for one", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const checks = (await listedOutputs(await start())).map(tool => ({ tool: tool.name, nodes: compiledNodes(tool) }));
    expect(checks.length).toBeGreaterThan(0);
    expect(checks.filter(check => check.nodes > ANSWER_CHECK_MAX_NODES)).toEqual([]);
  });

  /**
   * One node of a compiled check as the repetition bound reads it: its shape, the text a validator compiles from it
   * (annotations left out, each `$ref` written as `#`, so a part reads the same whatever its definitions are named);
   * its schema nodes, as {@link schemaNodes} counts them; and the nodes right below it.
   */
  interface CheckNode {
    readonly shape: string;
    readonly nodes: number;
    readonly below: readonly CheckNode[];
  }

  /** `node` read as a {@link CheckNode}; `named` when `node` maps names to schemas, as {@link schemaNodes} reads it. */
  function checkNode(node: unknown, named = false): CheckNode {
    if (!isJsonNode(node)) return { shape: JSON.stringify(node), nodes: 1, below: [] };
    const entries = Object.entries(node).filter(([key]) => named || !ANNOTATIONS.has(key));
    const below = entries.map(([key, value]) => checkNode(!named && key === "$ref" ? "#" : value, !named && NAMED_SCHEMAS.has(key)));
    const [open, close] = Array.isArray(node) ? ["[", "]"] : ["{", "}"];
    const shape = `${open}${entries.map(([key], index) => `${JSON.stringify(key)}:${below[index]!.shape}`).join(",")}${close}`;
    return { shape, nodes: below.reduce((nodes, entry) => nodes + entry.nodes, 1), below };
  }

  /** `node` and every node below it. */
  const checkNodesOf = (node: CheckNode): CheckNode[] => [node, ...node.below.flatMap(checkNodesOf)];

  /** The nodes of `node` in a part of `least` nodes or more whose shape `before` holds: an earlier check holds it whole. */
  function repeatedNodes(node: CheckNode, before: ReadonlySet<string>, least: number): number {
    if (node.nodes >= least && before.has(node.shape)) return node.nodes;
    return node.below.reduce((nodes, below) => nodes + repeatedNodes(below, before, least), 0);
  }

  /**
   * For each of `tools`' answer checks in listing order, as {@link compiledParts} gives it, the schema nodes that sit
   * in a part of `least` nodes or more that a check listed before it holds whole: what a client compiles again.
   */
  function repeatedAcrossChecks(tools: readonly Tool[], least: number): Array<{ tool: string; repeated: number }> {
    const before = new Set<string>();
    return tools.map(tool => {
      const parts = compiledParts(tool).map(part => checkNode(part));
      const repeated = parts.reduce((nodes, part) => nodes + repeatedNodes(part, before, least), 0);
      for (const node of parts.flatMap(checkNodesOf)) before.add(node.shape);
      return { tool: tool.name, repeated };
    });
  }

  /**
   * The least schema nodes of a part the repetition bound counts. Today the largest part two tools' checks share is a
   * record both answer, 471 nodes (audit_settings_get's and audit_settings_update's settings). With the code rule
   * document written out in the five rule tools, each of them held whole five parts of it of 707 to 1,170 nodes.
   */
  const REPEATED_PART_MIN_NODES = 500;

  /**
   * The most schema nodes a client may compile again at a listing, in parts of {@link REPEATED_PART_MIN_NODES} or more
   * that a check listed before holds whole: what one check may hold ({@link ANSWER_CHECK_MAX_NODES}). Today none. With
   * the code rule document written out in the five rule tools, 21,814 of the listing's 35,643 nodes. A tool added with
   * records of its own adds none, nor does one that answers a smaller record other tools answer; a tool that answers
   * repository_rules_get's rule records again adds 1,347, and a second one fails the case.
   */
  const LISTING_MAX_REPEATED_NODES = ANSWER_CHECK_MAX_NODES;

  // A client compiles each listed check by itself, so a definition written out in several tools' outputs is compiled
  // again for each: the bound for one tool does not see it, and a bound on all checks together trips on each new tool.
  it("repeats in the MCP tools' answer checks no more large parts of earlier checks than one check may hold", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const checks = repeatedAcrossChecks(await listedOutputs(await start()), REPEATED_PART_MIN_NODES);
    expect(checks.length).toBeGreaterThan(0);
    const holding = checks.filter(check => check.repeated > 0);
    const repeated = holding.reduce((nodes, check) => nodes + check.repeated, 0);
    expect(repeated, JSON.stringify(holding)).toBeLessThanOrEqual(LISTING_MAX_REPEATED_NODES);
  });

  /**
   * The tools whose answers the answers case reads, each holding code rule documents whole. Named here on purpose: each
   * needs its own call in {@link ruleToolCalls}, which no listing gives, so the answers case holds this list to the
   * tools the OpenAPI document gives a code rule, and a new one fails it until it is entered here with its call.
   */
  const RULE_TOOLS = ["library_rules_get", "library_rules_list", "library_rules_upsert", "repository_rules_get", "rerail_rules_list"] as const;

  /** The records of a code rule in an answer, each with its rule document. */
  function codeRuleRecordsIn(node: unknown): Array<Record<string, unknown>> {
    if (!isJsonNode(node)) return [];
    const own = node["kind"] === "code" && isJsonNode(node["rule"]) ? [node] : [];
    return [...own, ...Object.values(node).flatMap(codeRuleRecordsIn)];
  }

  /**
   * Copies of `answer`, each with one field of one of its records of a code rule removed or set to a number, and which:
   * a field of the record around the rule, or with `inRule` a field of the rule document itself.
   */
  function brokenCopies(answer: unknown, inRule: boolean): Array<{ broken: string; copy: unknown }> {
    const target = (record: Record<string, unknown>): Record<string, unknown> => (inRule ? record["rule"] as Record<string, unknown> : record);
    const where = inRule ? "its rule's " : "";
    const changes = codeRuleRecordsIn(answer).flatMap((record, index) => Object.keys(target(record)).flatMap(field => [
      { broken: `record ${index} without ${where}${field}`, index, change: (fields: Record<string, unknown>) => Reflect.deleteProperty(fields, field) },
      { broken: `record ${index} with ${where}${field} 42`, index, change: (fields: Record<string, unknown>) => Reflect.set(fields, field, 42) },
    ]));
    return changes.map(({ broken, index, change }) => {
      const copy = structuredClone(answer);
      change(target(codeRuleRecordsIn(copy)[index]!));
      return { broken, copy };
    });
  }

  /** The calls of each rule tool the answers cases make, in order, against the test repository's library. */
  function ruleToolCalls(): Array<{ name: (typeof RULE_TOOLS)[number]; arguments: Record<string, unknown> }> {
    const [attached, other] = MOCK_CODE_RULES;
    return [
      { name: "library_rules_upsert", arguments: { id: other!.id, kind: "code", rule: other } },
      { name: "library_rules_upsert", arguments: { id: attached!.id, kind: "code", rule: attached, attach: true } },
      { name: "library_rules_list", arguments: {} },
      { name: "library_rules_get", arguments: { id: attached!.id } },
      { name: "repository_rules_get", arguments: {} },
      { name: "rerail_rules_list", arguments: {} },
    ];
  }

  /** Each rule tool's answer, called through `client` against the test repository's library. */
  async function ruleToolAnswers(client: Client): Promise<Map<string, unknown>> {
    const answers = new Map<string, unknown>();
    for (const call of ruleToolCalls()) {
      const answer = await client.callTool(call);
      expect(answer.isError, `${call.name}: ${JSON.stringify(answer.content)}`).toBeFalsy();
      answers.set(call.name, answer.structuredContent);
    }
    return answers;
  }

  /**
   * A copy of `answer` whose first record of a code rule has its rule's id a number or, with `removed`, no id: no code
   * rule document has either.
   */
  function withRuleIdBroken(answer: unknown, removed: boolean): unknown {
    const copy = structuredClone(answer);
    const [record] = codeRuleRecordsIn(copy);
    if (record === undefined) throw new Error("the answer holds no code rule to break");
    const rule = record["rule"] as Record<string, unknown>;
    if (removed) Reflect.deleteProperty(rule, "id");
    else Reflect.set(rule, "id", 42);
    return copy;
  }

  /**
   * The SDK client set up as the answers cases use it: a daemon with a real pack, on a test repository the client works
   * in. Once it has listed the tools, the SDK's own client checks each answer that holds structured content against the
   * output schema the daemon listed for its tool, throws for one that fails, and adds each answer it checks to `checked`.
   */
  async function ruleToolsClient(checked: unknown[] = []): Promise<{ client: Client; daemon: RerailDaemon }> {
    root = await realpath(await mkdtemp(join(tmpdir(), "rerail-daemon-")));
    installJsonPack("complexity", ["complexity-cyclomatic-python"], join(root, "home"));
    startTestRepository(root, join(root, "rerail.sqlite"));
    const daemon = await start();
    return { client: await mcpClient(daemon, { [CALLER_CWD_HEADER]: encodeURIComponent(root) }, checked), daemon };
  }

  it("answers an error in place of a rule tool's answer that holds a broken code rule", async () => {
    const { client } = await ruleToolsClient();
    // Every read of a stored or installed code rule parses it, so no handler answers a broken one; here each rule tool's
    // handler stands in for one that does, answering its real answer with one rule's id a number or, at every other
    // call, removed.
    const broken: string[] = [];
    const handlers: Array<{ mockRestore: () => void }> = [];
    try {
      for (const name of RULE_TOOLS) {
        const operation = operations.find(candidate => candidate.id === name)!;
        const real = operation.handler;
        handlers.push(vi.spyOn(operation, "handler").mockImplementation(async (...args) => {
          const answer = withRuleIdBroken(await real(...args), broken.length % 2 === 1);
          broken.push(name);
          return answer;
        }));
      }
      // As a coding agent's client, which lists the tools before it calls one.
      await client.listTools();
      const answers: Array<{ tool: string; refused: boolean; received: boolean }> = [];
      for (const call of ruleToolCalls()) {
        const answer = await client.callTool(call);
        answers.push({ tool: call.name, refused: answer.isError === true, received: answer.structuredContent !== undefined });
      }
      // Each handler answered a broken rule, and the daemon, checking each answer against its operation's own schema
      // before it sends it, answered an error in its place, with no structured content for the client to check.
      expect(broken).toEqual(ruleToolCalls().map(call => call.name));
      expect(answers).toEqual(ruleToolCalls().map(call => ({ tool: call.name, refused: true, received: false })));
    } finally {
      for (const handler of handlers) handler.mockRestore();
      await client.close();
    }
  }, 120_000);

  it("accepts each rule tool's answer by its listing, refusing what the SDK's own listing refuses but in the rule, which the daemon refuses", async () => {
    const checked: unknown[] = [];
    const { client, daemon } = await ruleToolsClient(checked);
    try {
      // As a coding agent's client, which lists the tools before it calls one: the SDK's own client then checks each
      // rule tool's answer against the output schema the daemon lists, and the case's calls throw for one that fails.
      const listed = new Map((await client.listTools()).tools.map(tool => [tool.name, tool]));
      const answers = await ruleToolAnswers(client);
      expect(checked.length, "answers the SDK's client checked").toBe(ruleToolCalls().length);
      // The SDK's client reads the document declared in each tool whose answer holds a code rule, as the OpenAPI
      // document gives each answer, and in no other; those are the rule tools this case calls.
      const declaring = [...listed.values()].filter(tool => CODE_RULE in outputDefinitions(tool)).map(tool => tool.name).sort();
      const holders = await codeRuleHolders(daemon);
      expect(declaring).toEqual(holders);
      expect(holders).toEqual([...RULE_TOOLS]);
      const own = await sdkOwnListing(RULE_TOOLS);
      const ownCompiler = new AjvJsonSchemaValidator();
      for (const name of RULE_TOOLS) {
        // As the SDK client, a check of the output schema each tool lists; the SDK types it more loosely.
        const listedCheck = answerCheck(listed.get(name)!.outputSchema as JsonSchemaType);
        const ownCheck = ownCompiler.getValidator(own.get(name)!.outputSchema as JsonSchemaType);
        const answer = answers.get(name);
        expect(codeRuleRecordsIn(answer).length, name).toBeGreaterThan(0);
        expect([listedCheck(answer).valid, ownCheck(answer).valid], name).toEqual([true, true]);
        const records = brokenCopies(answer, false).map(({ broken, copy }) => ({ broken, listed: listedCheck(copy).valid, own: ownCheck(copy).valid }));
        expect(records.filter(copy => !copy.own).length, name).toBeGreaterThan(0);
        expect(records.filter(copy => copy.listed !== copy.own), name).toEqual([]);
        // In the rule the listing is open. The daemon checks each answer against the operation's own schema before it
        // sends it (the case that answers an error in place of a broken rule sends one through it), and that schema
        // refuses each copy with a rule field removed or of a wrong type that the SDK's own listing refuses.
        const output = operations.find(operation => operation.id === name)!.output;
        const rules = await Promise.all(brokenCopies(answer, true).map(async ({ broken, copy }) =>
          ({ broken, own: ownCheck(copy).valid, operation: (await output.safeParseAsync(copy)).success })));
        expect(rules.filter(copy => !copy.own).length, name).toBeGreaterThan(0);
        expect(rules.filter(copy => !copy.own && copy.operation), name).toEqual([]);
      }
    } finally {
      await client.close();
    }
  }, 120_000);

  it("answers page routes with a plain 404 when it was started without a UI root", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start();
    expect(await getJson(daemon, "/")).toMatchObject({ status: 404, body: { error: "not-found" } });
    expect(await getJson(daemon, "/sessions/abc")).toMatchObject({ status: 404, body: { error: "not-found" } });
  });

  it("supports bodyless HEAD probes on its read-only health endpoint", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start();

    const response = await fetch(new URL("/healthz", daemon.url), { method: "HEAD" });
    expect(response.status).toBe(200);
    expect(await response.text()).toBe("");
  });

  it("serves the bundled UI with an SPA fallback and no path escape", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const uiRoot = join(root, "ui");
    await mkdir(join(uiRoot, "assets"), { recursive: true });
    await writeFile(join(uiRoot, "index.html"), "<!doctype html><title>Rerail</title>");
    await writeFile(join(uiRoot, "assets", "app.js"), "console.log('rerail')");
    await writeFile(join(root, "secret.txt"), "nope");
    const daemon = await start({ uiRoot });

    const index = await fetch(daemon.url);
    expect(index.status).toBe(200);
    expect(index.headers.get("content-type")).toBe("text/html; charset=utf-8");
    // The page is a write-capable origin: never framed by another site, never sniffed into a script.
    expect(index.headers.get("content-security-policy")).toBe("frame-ancestors 'none'");
    expect(index.headers.get("x-frame-options")).toBe("DENY");
    expect(index.headers.get("x-content-type-options")).toBe("nosniff");
    expect(await index.text()).toContain("<title>Rerail</title>");

    const assetUrl = new URL("/assets/app.js", daemon.url);
    const asset = await fetch(assetUrl);
    expect(asset.headers.get("content-type")).toBe("text/javascript; charset=utf-8");
    expect(asset.headers.get("x-content-type-options")).toBe("nosniff");
    expect(asset.headers.get("content-security-policy")).toBeNull();
    // Unversioned URLs: a browser must revalidate, or it keeps the previous release (or, in --dev, the previous edit).
    expect(asset.headers.get("cache-control")).toBe("no-cache");
    expect(await asset.text()).toBe("console.log('rerail')");
    const etag = asset.headers.get("etag")!;
    const unchanged = await fetch(assetUrl, { headers: { "if-none-match": etag } });
    expect(unchanged.status).toBe(304);
    expect(await unchanged.text()).toBe("");
    await writeFile(join(uiRoot, "assets", "app.js"), "console.log('rerail, edited')");
    const edited = await fetch(assetUrl, { headers: { "if-none-match": etag } });
    expect(edited.status).toBe(200);
    expect(await edited.text()).toBe("console.log('rerail, edited')");

    const route = await fetch(new URL("/sessions/abc", daemon.url));
    expect(route.status).toBe(200);
    expect(await route.text()).toContain("<title>Rerail</title>");

    expect((await fetch(new URL("/assets/missing.js", daemon.url))).status).toBe(404);
    expect((await fetch(new URL("/..%2Fsecret.txt", daemon.url))).status).toBe(404);
    expect((await fetch(`${daemon.url}assets/../../secret.txt`)).status).toBe(404);
    expect((await getJson(daemon, "/healthz")).body).toMatchObject({ ui: "bundled" });
  });

  it("writes its state file while listening and removes it on close", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const stateFile = join(root, "daemon.json");
    const daemon = await start({ stateFile });
    expect(existsSync(stateFile)).toBe(true);
    expect(daemon.state()).toMatchObject({ pid: process.pid, port: daemon.port, url: daemon.url, ui: "dev", version: "0.0.0-test" });
    await daemon.close();
    expect(existsSync(stateFile)).toBe(false);
    await expect(fetch(daemon.url)).rejects.toThrow();
  });

  it("checks the events hooks left untaken before its start, oldest first, before any event sent to it, and names the folder it watches", async () => {
    root = await realpath(await mkdtemp(join(tmpdir(), "rerail-daemon-")));
    startTestRepository(root, join(root, "rerail.sqlite"));
    const stateFile = join(root, "daemon.json");
    const session = { host: "claude-code" as const, sessionId: "untaken-session", cwd: root };
    const prompt = (eventId: string) => ({ kind: "user-prompt" as const, eventId, sessionId: session.sessionId, session, text: eventId });
    // Left while no daemon read, the later one written first: the daemon takes them by when their hooks met them.
    await leaveUntaken(root, 1, engineRequestBody(prompt("second")), 2_000);
    await leaveUntaken(root, 1, engineRequestBody(prompt("first")), 1_000);
    await start({ stateFile });
    // Test boundary: the state file a hook reads, parsed and asserted right after.
    const state = JSON.parse(await readFile(stateFile, "utf8")) as DaemonState;
    expect(state.untakenFolder).toBe(untakenFolderId(root));
    const endpoint = { socketPath: state.kernelSocketPath, accessToken: ACCESS };
    await ingestEngineEvent(endpoint, { kind: "session-start", eventId: "start", session });
    await ingestEngineEvent(endpoint, prompt("third"));
    const store = new SqliteSessionReader(join(root, "rerail.sqlite"));
    try {
      const recorded = store.events(session.sessionId).filter(event => ["session-start", "user-prompt"].includes(event.kind));
      expect(recorded.map(event => event.eventId)).toEqual(["first", "second", "start", "third"]);
      expect(recorded.slice(0, 2).map(event => event.observedAt)).toEqual([1_000, 2_000]);
    } finally {
      store.close();
    }
    expect((await readdir(join(root, UNTAKEN_EVENTS_DIR))).filter(name => name.endsWith(".json"))).toEqual([]);
  });

  it("checks the events hooks left before its start once it has written its state file, with no event sent, and says so", async () => {
    root = await realpath(await mkdtemp(join(tmpdir(), "rerail-daemon-")));
    startTestRepository(root, join(root, "rerail.sqlite"));
    const session = { host: "claude-code" as const, sessionId: "untaken-start", cwd: root };
    await leaveUntaken(root, 1, engineRequestBody({ kind: "user-prompt", eventId: "left", sessionId: session.sessionId, session, text: "left" }), 1_000);
    const checked = Promise.withResolvers<UntakenPass>();
    await start({ stateFile: join(root, "daemon.json"), lateChecked: pass => checked.resolve(pass) });
    // Within a bound of its own, under the case's: a daemon that never checks them fails here, not at the case's timeout.
    const none = new Promise(resolve => setTimeout(resolve, 4_000, "no check within 4 s"));
    expect(await Promise.race([checked.promise, none])).toEqual({ events: 1, from: 1_000, to: 1_000, failed: 0 });
  });

  it("checks an event a hook leaves while it runs, as its watch sees it, with no event sent", async () => {
    root = await realpath(await mkdtemp(join(tmpdir(), "rerail-daemon-")));
    startTestRepository(root, join(root, "rerail.sqlite"));
    const session = { host: "claude-code" as const, sessionId: "untaken-watch", cwd: root };
    const checked = Promise.withResolvers<UntakenPass>();
    await start({ stateFile: join(root, "daemon.json"), lateChecked: pass => checked.resolve(pass) });
    await leaveUntaken(root, 1, engineRequestBody({ kind: "user-prompt", eventId: "left", sessionId: session.sessionId, session, text: "left" }), 5_000);
    // Within a bound of its own, under the case's: a daemon that never checks it fails here, not at the case's timeout.
    const none = new Promise(resolve => setTimeout(resolve, 4_000, "no check within 4 s"));
    expect(await Promise.race([checked.promise, none])).toEqual({ events: 1, from: 5_000, to: 5_000, failed: 0 });
  });

  // A watch whose folder was moved or removed makes no folder to follow: a home that `rm -r` removes, or one moved, gets
  // nothing written into it. It follows the folder the next hook makes at the daemon's next event, on Windows too,
  // where a watch of a moved folder hears nothing.
  it.each(["moved away", "removed"] as const)("names in its state file the folder a hook makes once the one it watched is %s, at its next event", async gone => {
    root = await realpath(await mkdtemp(join(tmpdir(), "rerail-daemon-")));
    startTestRepository(root, join(root, "rerail.sqlite"));
    const stateFile = join(root, "daemon.json");
    await start({ stateFile });
    // Test boundary: the state file a hook reads, parsed and asserted.
    const named = async (): Promise<string | undefined> => (JSON.parse(await readFile(stateFile, "utf8")) as DaemonState).untakenFolder;
    const before = await named();
    const session = { host: "claude-code" as const, sessionId: "untaken-follow", cwd: root };
    const home = watch(root);
    const changes = on(home, "change") as AsyncIterableIterator<[string, string | null]>;
    try {
      const folder = join(root, UNTAKEN_EVENTS_DIR);
      if (gone === "removed") await removeFolder(folder);
      else await rename(folder, join(root, "moved-away"));
      await leaveUntaken(root, 1, engineRequestBody({ kind: "user-prompt", eventId: "left", sessionId: session.sessionId, session, text: "left" }), 1_000);
      const { kernelSocketPath } = JSON.parse(await readFile(stateFile, "utf8")) as DaemonState;
      await ingestEngineEvent({ socketPath: kernelSocketPath, accessToken: ACCESS }, { kind: "session-start", eventId: "start", session });
      // Ends on the state file naming the folder the hook made; the write is the daemon's own, after the event's take.
      while ((await named()) !== untakenFolderId(root)) await changes.next();
      expect(untakenFolderId(root)).not.toBe(before);
    } finally {
      home.close();
    }
  });

  it("accepts API writes whose Origin is a known host on the requested port and refuses every other", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start();
    const remove = (headers: Record<string, string>) => rawRequest(daemon, "/api/presentation-preferences?repository=&host=", { method: "DELETE", headers });
    const bound = `127.0.0.1:${daemon.port}`;
    // `port: 0` can bind any ephemeral port, 35831 included: the mapped port must differ from the bound one.
    const mapped = daemon.port === 35831 ? 35832 : 35831;

    expect(await remove({ origin: `http://${bound}`, host: bound })).toEqual({ status: 200, body: { removed: 0 } });

    // Reached through a container port mapping, the browser addresses a port the daemon never bound.
    for (const host of [`localhost:${mapped}`, `127.0.0.1:${mapped}`, `[::1]:${mapped}`]) {
      expect(await remove({ origin: `http://${host}`, host })).toEqual({ status: 200, body: { removed: 0 } });
    }

    const forbidden = { status: 403, body: { error: "api-origin-forbidden" } };
    expect(await remove({ origin: "https://evil.example", host: bound })).toEqual(forbidden);
    expect(await remove({ origin: `http://localhost:${mapped}`, host: bound })).toEqual(forbidden);
  });

  it("answers 421 before any route when Host is not a name the daemon is known by", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const uiRoot = join(root, "ui");
    await mkdir(uiRoot, { recursive: true });
    await writeFile(join(uiRoot, "index.html"), "<!doctype html><title>Rerail</title>");
    const daemon = await start({ uiRoot });
    const misdirected = { status: 421, body: { error: "host-not-allowed" } };
    const mcpCall = JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/list" });

    // A DNS-rebinding page reaches the loopback socket under its own name; that name is the only tell.
    // (Node itself answers a missing, empty, or malformed `Host` with 400 before the app runs.)
    for (const host of ["evil.example:4737", `evil.example:${daemon.port}`, "evil.example"]) {
      expect(await rawRequest(daemon, "/api/sessions/x/events", { headers: { host } })).toEqual(misdirected);
      expect(await rawRequest(daemon, "/healthz", { headers: { host } })).toEqual(misdirected);
      expect(await rawRequest(daemon, "/", { headers: { host } })).toEqual(misdirected);
      expect(await rawRequest(daemon, "/mcp", { method: "POST", headers: { host, accept: "application/json, text/event-stream" }, body: mcpCall })).toEqual(misdirected);
      expect(await rawRequest(daemon, "/native/session", { method: "POST", headers: { host }, body: "{}" })).toEqual(misdirected);
    }

    // Every loopback spelling on any port, since a port mapping may present one the daemon never bound.
    for (const host of ["localhost:4737", "127.0.0.1:4737", "[::1]:4737", "LOCALHOST", `127.0.0.1:${daemon.port}`]) {
      expect(await rawRequest(daemon, "/healthz", { headers: { host } })).toMatchObject({ status: 200, body: { status: "ok" } });
      expect(await rawRequest(daemon, "/api/sessions", { headers: { host } })).toEqual({ status: 200, body: { sessions: [], total: 0, nextCursor: null } });
    }
    expect((await rawRequest(daemon, "/", { headers: { host: "localhost:4737" } })).status).toBe(200);
  });

  it("also answers to the hostnames named by --public-host", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start({ publicHosts: ["Rerail.Example"] });
    expect(await rawRequest(daemon, "/healthz", { headers: { host: "rerail.example:8443" } })).toMatchObject({ status: 200 });
    expect(await rawRequest(daemon, "/healthz", { headers: { host: "127.0.0.1:4737" } })).toMatchObject({ status: 200 });
    expect(await rawRequest(daemon, "/healthz", { headers: { host: "evil.example" } })).toEqual({ status: 421, body: { error: "host-not-allowed" } });
    const remove = "/api/presentation-preferences?repository=&host=";
    expect(await rawRequest(daemon, remove, {
      method: "DELETE", headers: { origin: "https://rerail.example", host: "rerail.example" },
    })).toEqual({ status: 200, body: { removed: 0 } });
    expect(await rawRequest(daemon, remove, {
      method: "DELETE", headers: { origin: "https://evil.example", host: "rerail.example" },
    })).toEqual({ status: 403, body: { error: "api-origin-forbidden" } });
  });

  it("answers under its own bound address when started off loopback, so its state URL stays dialable", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start({ host: "0.0.0.0" });
    expect(daemon.url).toBe(`http://0.0.0.0:${daemon.port}/`);
    // `lookupDaemon` and the container health check dial exactly this URL, sending `Host: 0.0.0.0:<port>`.
    const probed = await fetch(new URL("/healthz", daemon.url));
    expect(probed.status).toBe(200);
    expect(await rawRequest(daemon, "/healthz", { headers: { host: "0.0.0.0:4737" } })).toMatchObject({ status: 200 });
    expect(await rawRequest(daemon, "/healthz", { headers: { host: "evil.example" } })).toEqual({ status: 421, body: { error: "host-not-allowed" } });
  });

  it("requires its access capability on every request but the page's own files, on loopback too", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const uiRoot = join(root, "ui");
    await mkdir(join(uiRoot, "css"), { recursive: true });
    await writeFile(join(uiRoot, "index.html"), "<title>Rerail</title>");
    await writeFile(join(uiRoot, "app.js"), "export {};");
    await writeFile(join(uiRoot, "css", "a.css"), "a{}");
    const daemon = await start({ uiRoot });
    const host = "127.0.0.1";
    const refused = { status: 401, body: { error: "access-required", message: expect.stringContaining("x-rerail-access") } };
    const without = { host, [ACCESS_HEADER]: "" };

    // Every operation the API document lists, and every route beside it: `Host: 127.0.0.1`, a matching `Origin`, a
    // capability one character longer or shorter, or one in a cookie or the query, are not the capability.
    const document = await (await fetch(new URL("/openapi.json", daemon.url))).json() as { paths: Record<string, Record<string, unknown>> };
    const routes = Object.entries(document.paths).flatMap(([path, methods]) =>
      Object.keys(methods).map(method => [path.replaceAll(/\{[^}]+\}/gu, "x"), method.toUpperCase()] as const));
    expect(routes.length).toBeGreaterThan(30);
    for (const [path, method] of [...routes, ["/healthz", "GET"], ["/healthz", "HEAD"], ["/openapi.json", "GET"], ["/mcp", "POST"], ["/native/session", "POST"], ["/sessions/abc", "GET"]] as const) {
      const body = method === "GET" || method === "HEAD" ? {} : { body: "{}" };
      const answer = (headers: Record<string, string>) => rawRequest(daemon, path, { method, headers, ...body });
      const expected = method === "HEAD" ? { status: 401, body: "" } : refused;
      expect(await answer({ ...without, origin: `http://${host}` }), `${method} ${path}`).toEqual(expected);
      expect(await answer({ host, [ACCESS_HEADER]: `${ACCESS}x` }), `${method} ${path}`).toEqual(expected);
      expect(await answer({ host, [ACCESS_HEADER]: ACCESS.slice(0, -1) }), `${method} ${path}`).toEqual(expected);
      expect(await answer({ ...without, cookie: `rerail-access=${ACCESS}` }), `${method} ${path}`).toEqual(expected);
    }
    expect(await rawRequest(daemon, `/api/sessions?rerail-access=${ACCESS}`, { headers: without })).toEqual(refused);
    expect(await rawRequest(daemon, "/api/sessions", { headers: { host } })).toEqual({ status: 200, body: { sessions: [], total: 0, nextCursor: null } });
    // The capability guards the native bridge too, on top of that bridge's own bearer token.
    expect((await rawRequest(daemon, "/native/session", { method: "POST", headers: { host }, body: "{}" })).body).toEqual({ error: "native-authorization-invalid" });

    // The page's own files load without it: they are the package's, and the page then sends the capability it keeps.
    // The address that opened it may carry the capability, so nothing it loads names that address.
    for (const path of ["/", `/?rerail-access=${ACCESS}`, "/index.html", "/app.js", "/css/a.css"]) {
      const page = await globalThis.fetch(new URL(path, daemon.url));
      expect(page.status, path).toBe(200);
      expect(page.headers.get("referrer-policy"), path).toBe("no-referrer");
    }
    expect((await globalThis.fetch(new URL("/app.js", daemon.url), { method: "HEAD" })).status).toBe(200);
    // Only those: no file under `/api/`, and no other method, is one of them.
    expect((await rawRequest(daemon, "/api/x.js", { headers: without })).status).toBe(401);
    expect((await rawRequest(daemon, "/app.js", { method: "POST", headers: without, body: "{}" })).status).toBe(401);
  }, 30_000);

  // An open dashboard tab sends the capability to whatever listens on the daemon's port once the daemon stops; what it
  // captured must not admit it to the daemon that comes back.
  it("mints a new capability on every start, so one captured before a restart is refused after it", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    await mkdir(join(root, "home"), { recursive: true });
    const accessTokenFile = join(root, "home", "access-token");
    const first = await start({ accessTokenFile }, true);
    const captured = first.state().accessToken!;
    expect(captured).toMatch(/^[\w-]{43}$/u);
    expect((await readFile(accessTokenFile, "utf8")).trim()).toBe(captured);
    if (process.platform !== "win32") expect((await stat(accessTokenFile)).mode & 0o777).toBe(0o600);
    expect((await rawRequest(first, "/healthz", { headers: { host: "127.0.0.1", [ACCESS_HEADER]: captured } })).status).toBe(200);
    await first.close();

    const second = await start({ accessTokenFile }, true);
    const current = second.state().accessToken!;
    expect(current).not.toBe(captured);
    // The home's file names the daemon that now runs.
    expect((await readFile(accessTokenFile, "utf8")).trim()).toBe(current);
    expect(await rawRequest(second, "/api/repositories", { headers: { host: "127.0.0.1", [ACCESS_HEADER]: captured } }))
      .toMatchObject({ status: 401, body: { error: "access-required" } });
    expect((await rawRequest(second, "/healthz", { headers: { host: "127.0.0.1", [ACCESS_HEADER]: current } })).status).toBe(200);
    await second.close();

    // Reachable from other machines, the capability is per launch too, and the home's file is left alone.
    const remote = await start({ accessTokenFile, host: "0.0.0.0" }, true);
    expect(remote.state().accessToken).not.toBe(current);
    expect((await readFile(accessTokenFile, "utf8")).trim()).toBe(current);
  });

  it("exchanges a dashboard link's one-time code for the capability once, and only a code it issued", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const daemon = await start();
    const host = "127.0.0.1";
    const exchange = async (code: string) => await rawRequest(daemon, "/access/token", { method: "POST", headers: { host, [ACCESS_HEADER]: "", "x-rerail-access-code": code } });

    // Only a holder of the capability is issued a code.
    expect((await rawRequest(daemon, "/access/code", { method: "POST", headers: { host, [ACCESS_HEADER]: "" } })).status).toBe(401);
    const issued = await rawRequest(daemon, "/access/code", { method: "POST", headers: { host } });
    expect(issued.status).toBe(200);
    const { code } = issued.body as { code: string };
    expect(code).toMatch(/^[\w-]{43}$/u);
    expect(code).not.toBe(ACCESS);

    expect(await exchange(code)).toEqual({ status: 200, body: { accessToken: ACCESS } });
    // The link's second use, from a browser's history or anywhere else, gets nothing.
    expect(await exchange(code)).toMatchObject({ status: 401, body: { error: "access-code-invalid" } });
    expect(await exchange("never-issued")).toMatchObject({ status: 401, body: { error: "access-code-invalid" } });
    expect(await exchange("")).toMatchObject({ status: 401, body: { error: "access-code-invalid" } });
    // The code never stands in for the capability.
    const other = (await rawRequest(daemon, "/access/code", { method: "POST", headers: { host } })).body as { code: string };
    expect((await rawRequest(daemon, "/api/repositories", { headers: { host, [ACCESS_HEADER]: other.code } })).status).toBe(401);
    // The daemon's own links carry a code of their own, never the capability.
    const link = new URL(dashboardLink(daemon.state(), daemon.dashboardCode()));
    expect([...link.searchParams.values()]).not.toContain(ACCESS);
    expect((await exchange(link.searchParams.get("rerail-access")!)).status).toBe(200);
  });

  // `/rerail-manage` runs `rerail manage` with its output piped to the coding agent: the daemon opens the page.
  it("opens a page of its dashboard for a command that asks, with a code minted here that the command never sees", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const home = join(root, "home");
    await mkdir(home, { recursive: true });
    const opened: Array<{ link: string; orcaTabId: string | undefined }> = [];
    let answer: LinkOpening = { opening: "system-browser" };
    const daemon = await start({
      stateFile: join(home, "daemon.json"),
      openPage: async (link, orcaTabId) => {
        opened.push({ link, orcaTabId });
        return answer;
      },
    });
    const host = "127.0.0.1";
    const page = new URL("/?repository=r#rules", daemon.url).href;

    // What piped `rerail manage` does: it gets where the page opened, and nothing of the link.
    expect(await openDashboardThroughDaemon(page, home, fakeMachine(process.platform, { env: { ORCA_TAB_ID: "tab-1" } }))).toEqual({ opening: "system-browser" });
    expect(opened).toHaveLength(1);
    const [{ link, orcaTabId }] = opened as [{ link: string; orcaTabId: string | undefined }];
    expect(orcaTabId).toBe("tab-1");
    const opening = new URL(link);
    expect(opening.origin).toBe(new URL(daemon.url).origin);
    expect(opening.searchParams.get("repository")).toBe("r");
    expect(opening.hash).toBe("#rules");
    const code = opening.searchParams.get("rerail-access")!;
    expect(code).toMatch(/^[\w-]{43}$/u);
    const exchange = async () => await rawRequest(daemon, "/access/token", { method: "POST", headers: { host, [ACCESS_HEADER]: "", "x-rerail-access-code": code } });
    expect(await exchange()).toEqual({ status: 200, body: { accessToken: ACCESS } });
    expect((await exchange()).status).toBe(401);

    // The daemon's answer names where the page opened, never the link or its code.
    const answered = await rawRequest(daemon, "/access/open", { method: "POST", headers: { host }, body: JSON.stringify({ page }) });
    expect(answered).toEqual({ status: 200, body: { opening: "system-browser" } });
    // Only a holder of the capability, and only a page of this dashboard.
    expect((await rawRequest(daemon, "/access/open", { method: "POST", headers: { host, [ACCESS_HEADER]: "" }, body: JSON.stringify({ page }) })).status).toBe(401);
    expect(await rawRequest(daemon, "/access/open", { method: "POST", headers: { host }, body: JSON.stringify({ page: "https://example.test/" }) }))
      .toMatchObject({ status: 400, body: { error: "invalid-request" } });
    expect(opened).toHaveLength(2);

    // No browser could start where the daemon runs: the command is told so, and why, and still gets no link.
    answer = { opening: "none", reason: "xdg-open is not on a PATH entry Rerail may run a program from" };
    expect(await openDashboardThroughDaemon(page, home, fakeMachine(process.platform, { env: {} }))).toEqual(answer);
    expect(await rawRequest(daemon, "/access/open", { method: "POST", headers: { host }, body: JSON.stringify({ page }) })).toEqual({ status: 200, body: answer });
  });

  // As 0.2.3's kept capability let a connected browser in after a restart, a browser connected once gets each later
  // start's new capability by signing a challenge, with no link: only on the origin it connected on, since whoever
  // holds that port while the daemon listens on another serves that origin's pages and can have them sign.
  it("lets a browser it remembers in after a restart, on the origin it connected on alone", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
    const browserKeysFile = join(root, "browser-keys.json");
    const pair = await crypto.subtle.generateKey({ name: "ECDSA", namedCurve: "P-256" }, false, ["sign", "verify"]);
    const publicKey = await crypto.subtle.exportKey("jwk", pair.publicKey);
    const sign = async (challenge: string) =>
      Buffer.from(await crypto.subtle.sign({ name: "ECDSA", hash: "SHA-256" }, pair.privateKey, new TextEncoder().encode(challenge))).toString("base64url");
    const page = (daemon: RerailDaemon) => ({ host: new URL(daemon.url).host, origin: new URL(daemon.url).origin, [ACCESS_HEADER]: "" });
    const resume = async (daemon: RerailDaemon, key: string, headers: Record<string, string> = page(daemon)) => {
      const asked = await rawRequest(daemon, "/access/challenge", { method: "POST", headers });
      if (asked.status !== 200) return asked;
      const { challenge } = asked.body as { challenge: string };
      return await rawRequest(daemon, "/access/resume", { method: "POST", headers, body: JSON.stringify({ key, challenge, signature: await sign(challenge) }) });
    };

    // Whoever holds the capability, or reads a link a command printed, gets a code that registers no key: it could
    // otherwise keep access past every restart with a key of its own.
    const opened: string[] = [];
    const first = await start({ browserKeysFile, openPage: async (link) => { opened.push(link); return { opening: "system-browser" }; } }, true);
    const capability = first.state().accessToken!;
    const exchange = async (code: string) => await rawRequest(first, "/access/token", {
      method: "POST", headers: { ...page(first), "x-rerail-access-code": code }, body: JSON.stringify({ publicKey }),
    });
    const printed = await rawRequest(first, "/access/code", { method: "POST", headers: { host: page(first).host, [ACCESS_HEADER]: capability } });
    expect(await exchange((printed.body as { code: string }).code)).toEqual({ status: 200, body: { accessToken: capability } });
    expect(existsSync(browserKeysFile)).toBe(false);

    // The page the daemon's own opener was handed gives its key's public half with that link's code, which no caller saw.
    const asked = await rawRequest(first, "/access/open", {
      method: "POST", headers: { host: page(first).host, [ACCESS_HEADER]: capability }, body: JSON.stringify({ page: first.url }),
    });
    expect(asked).toEqual({ status: 200, body: { opening: "system-browser" } });
    const exchanged = await exchange(new URL(opened[0]!).searchParams.get("rerail-access")!);
    expect(exchanged).toMatchObject({ status: 200, body: { accessToken: capability, browserKey: expect.any(String) } });
    const { browserKey } = exchanged.body as { browserKey: string };
    const { port } = first;
    await first.close();

    // The next start, on the same port, has a new capability, and the remembered browser gets it.
    const second = await start({ browserKeysFile, port }, true);
    expect(second.state().accessToken).not.toBe(first.state().accessToken);
    expect(await resume(second, browserKey)).toEqual({ status: 200, body: { accessToken: second.state().accessToken } });
    // Another site's page, and a request that is no page's, get no challenge.
    expect(await resume(second, browserKey, { ...page(second), origin: "https://evil.example" })).toEqual({ status: 403, body: { error: "access-origin-forbidden" } });
    expect(await resume(second, browserKey, { host: page(second).host })).toEqual({ status: 403, body: { error: "access-origin-forbidden" } });
    await second.close();

    // A start on another port refuses it.
    const elsewhere = await start({ browserKeysFile }, true);
    expect(elsewhere.port).not.toBe(port);
    expect(await resume(elsewhere, browserKey)).toMatchObject({ status: 401, body: { error: "browser-key-refused" } });
    await elsewhere.close();

    // A daemon reachable off loopback remembers no browser.
    const remote = await start({ browserKeysFile, host: "0.0.0.0" }, true);
    expect((await resume(remote, browserKey)).status).toBe(401);
  });
});
