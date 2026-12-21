import { mkdtemp, mkdir, realpath, rm, symlink, writeFile } from "node:fs/promises";
import { createServer, type Server } from "node:http";
import { createServer as createNetServer, type AddressInfo, type Socket } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { stubDaemonRequest } from "../runtime/support/daemon-request.js";
import {
  dashboardOrigin,
  formatTerminalStatus,
  linkDeliveries,
  presentedSessionNoteRules,
  readPresentation,
  readRepositoryState,
  readRerailSummary,
  readRulesDashboard,
} from "../../src/presentation/session-presentation.js";
import { type AdapterDelivery, type RepositoryStartState, sessionStartNote } from "../../src/engine/index.js";
import type { presentationResponseSchema, sessionResponseSchema } from "../../src/api/index.js";
import { hookRerailStarted } from "../../src/harness/index.js";
import type { z } from "zod";
import { holdEngineEndpoint, testEngineEndpoint } from "../support/platform/engine-endpoint.js";
import { startTestRepository } from "../support/started-repository.js";
import { removeFolder } from "../support/platform/remove-folder.js";

let home: string;
let cwd: string;
let database: string;
let state: Record<string, unknown>;
let response: z.infer<typeof presentationResponseSchema>;
let sessionContext: z.infer<typeof sessionResponseSchema>;
const sessionId = "session /?&one";
let requested: string[];
/** Closes the engine endpoint the recorded daemon holds. */
let releaseEndpoint: () => Promise<void>;

beforeEach(async () => {
  home = await mkdtemp(join(tmpdir(), "rerail-presentation-"));
  cwd = join(home, "workspace");
  database = join(home, "rerail.sqlite");
  await mkdir(join(cwd, ".rerail"), { recursive: true });
  await writeFile(database, "");
  await writeFile(join(cwd, ".rerail", "repository-id"), "repository-under-test\n");
  // On Windows a recorded daemon counts as alive only while its engine pipe exists (`recordedDaemonAlive`).
  const kernelSocketPath = testEngineEndpoint(home);
  releaseEndpoint = await holdEngineEndpoint(kernelSocketPath);
  state = { pid: process.pid, host: "127.0.0.1", port: 4737, url: "http://127.0.0.1:4737/", version: "test",
    databasePath: database, kernelSocketPath, ui: "bundled", startedAt: 1, packageRoot: home };
  await writeFile(join(home, "daemon.json"), JSON.stringify(state));
  requested = [];
  sessionContext = { session: { sessionId, host: "claude-code", cwd, repositoryId: "repository-under-test", startedAt: 1, endedAt: null, eventCount: 0, dispatchedBy: null },
    hud: { activeRuleCount: 3, steeringCount: 2 }, audit: null };
  response = { presence: "compact", repositoryState: "started", context: {
    daemon: { pid: process.pid, database: { path: database, exists: true }, native: { ok: true } },
    session: structuredClone(sessionContext),
  } };
  vi.stubEnv("RERAIL_HOME", home);
  stubDaemonRequest(vi.fn(async (input: URL | string) => {
    const url = new URL(input);
    requested.push(url.href);
    if (url.pathname === "/api/presentation") return Response.json(response);
    throw new Error(`Unexpected request ${url.href}`);
  }));
});

afterEach(async () => {
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  await releaseEndpoint();
  await removeFolder(home);
});

const read = (onDemand = false) => readPresentation({ sessionId: "session /?&one", host: "claude-code", cwd, onDemand });
/** `/rerail`'s read where the coding agent names no session (Cursor). */
const summaryWithout = (startState: () => RepositoryStartState) => readRerailSummary({ host: "cursor", sessionId: undefined, cwd, startState });
/** `/rerail`'s read of the session under test. */
const summaryOf = (startState: () => RepositoryStartState) => readRerailSummary({ host: "claude-code", sessionId, cwd, startState });

describe("session-start note rules", () => {
  it("says a repository is not set up even where the person keeps the footer silent", async () => {
    response = { presence: "silent", repositoryState: "not-set-up", context: response.context };
    expect(await presentedSessionNoteRules({ host: "claude-code", sessionId, cwd })).toEqual({ setUp: false });
    response = { ...response, repositoryState: "started" };
    expect(await presentedSessionNoteRules({ host: "claude-code", sessionId, cwd })).toEqual({ setUp: true, ruleCount: 3 });
  });
});

describe("installed session presentation", () => {
  it("renders exact-session counters, the mark linked to the session and both counts to the dashboard", async () => {
    const result = await read();
    expect(result).toMatchObject({ status: "on", text: "R E R A I L ● 3 rules · steered 2×", counts: { rules: 3, steered: 2 } });
    expect(requested).toHaveLength(1);
    const request = new URL(requested[0]!);
    expect(request.pathname).toBe("/api/presentation");
    expect(request.searchParams.get("sessionId")).toBe(sessionId);
    const session = new URL(result.parts[0]!.url!);
    expect(session.searchParams.get("sessionId")).toBe("session /?&one");
    expect(session.searchParams.get("host")).toBe("claude-code");
    expect(session.hash).toBe("#sessions");
    // The steer count opens the dashboard, as the rule count does, not this session's timeline (#1518).
    expect(result.parts[2]!.url).toBe(result.parts[1]!.url);
    // Without a scope from the daemon the rules link opens the repository picker; with one it opens that repository.
    expect(new URL(result.parts[1]!.url!).hash).toBe("#rules");
    expect(new URL(result.parts[1]!.url!).search).toBe("");
    response.scope = { repositoryKey: "remote:github.com/acme/app", checkoutPath: cwd };
    const scopedResult = await read();
    const rules = new URL(scopedResult.parts[1]!.url!);
    expect(Object.fromEntries(rules.searchParams)).toEqual({ repository: "remote:github.com/acme/app", checkout: cwd });
    expect(rules.hash).toBe("#rules");
    expect(scopedResult.parts[2]!.url).toBe(rules.href);
    // The session page needs the scope too: without it the page opens the repository picker, not the session.
    const scopedSession = new URL(scopedResult.parts[0]!.url!);
    expect(Object.fromEntries(scopedSession.searchParams)).toEqual({
      repository: "remote:github.com/acme/app", checkout: cwd, sessionId: "session /?&one", host: "claude-code",
    });
    expect(scopedSession.hash).toBe("#sessions");
    const rendered = formatTerminalStatus(result);
    expect(rendered.split("\u001b]8;;http")).toHaveLength(4);
  });

  it("shows the steered count only once Rerail has steered, and names Engine and audit trouble", async () => {
    response.context!.session!.hud.steeringCount = 0;
    expect((await read()).text).toBe("R E R A I L ● 3 rules");
    response.context!.daemon.native.ok = false;
    response.context!.session!.audit = { workspaceRoot: cwd, scope: "touched-files", mode: "steer", status: "failed", violationCount: 0, failureCount: 1, unlistedFailureCount: 0, blindFileCount: 0, gapCount: 0, outOfWorkRuleCount: 0, fileWorkStoppedRuleCount: 0 };
    expect((await read()).text).toBe("R E R A I L ● 3 rules · engine unavailable · audit failed (1 failure)");
    // A completed repository audit that lists files it read only in part is no trouble.
    response.context!.session!.audit = { workspaceRoot: cwd, scope: "repository", mode: "log", status: "completed", violationCount: 4, failureCount: 3, unlistedFailureCount: 0, blindFileCount: 0, gapCount: 0, outOfWorkRuleCount: 0, fileWorkStoppedRuleCount: 0 };
    expect((await read()).text).toBe("R E R A I L ● 3 rules · engine unavailable");
  });

  it("names each rule overlay in force after the rule count, linked to its pack page in the checkout's repository", async () => {
    response.context!.session!.hud.overlays = ["worktree"];
    response.scope = { repositoryKey: "remote:github.com/acme/app", checkoutPath: cwd };
    const result = await read();

    expect(result.text).toBe("R E R A I L ● 3 rules · worktree · steered 2×");
    const pack = new URL(result.parts[2]!.url!);
    expect(Object.fromEntries(pack.searchParams)).toEqual({ repository: "remote:github.com/acme/app", checkout: cwd });
    expect(pack.hash).toBe("#pack/worktree");
    // A daemon from before overlays sends none, and the footer reads as it did.
    delete response.context!.session!.hud.overlays;
    expect((await read()).text).toBe("R E R A I L ● 3 rules · steered 2×");
  });

  it("counts every failure of a failed audit, those its list leaves out included", async () => {
    response.context!.session!.hud.steeringCount = 0;
    response.context!.session!.audit = {
      workspaceRoot: cwd, scope: "repository", mode: "log", status: "failed", violationCount: 0,
      failureCount: 143, unlistedFailureCount: 123, blindFileCount: 0, gapCount: 0, outOfWorkRuleCount: 0, fileWorkStoppedRuleCount: 0,
    };
    expect((await read()).text).toBe("R E R A I L ● 3 rules · audit failed (143 failures)");
    // Coverage gaps the list leaves out do not fail a completed audit.
    response.context!.session!.audit = {
      workspaceRoot: cwd, scope: "repository", mode: "log", status: "completed", violationCount: 0,
      failureCount: 30, unlistedFailureCount: 9, blindFileCount: 0, gapCount: 21, outOfWorkRuleCount: 2, fileWorkStoppedRuleCount: 0,
    };
    expect((await read()).text).toBe("R E R A I L ● 3 rules · 2 rules ran out of work");
  });

  it("names the coverage gaps of a completed audit, apart from a failed one", async () => {
    response.context!.session!.hud.steeringCount = 0;
    const audit = { workspaceRoot: cwd, scope: "repository", mode: "log", violationCount: 3 } as const;
    const gaps = { blindFileCount: 0, outOfWorkRuleCount: 0, fileWorkStoppedRuleCount: 0, unlistedFailureCount: 0 };
    response.context!.session!.audit = { ...audit, ...gaps, status: "completed", failureCount: 1, gapCount: 1, blindFileCount: 1 };
    expect((await read()).text).toBe("R E R A I L ● 3 rules · 1 file not checked");
    response.context!.session!.audit = { ...audit, ...gaps, status: "completed", failureCount: 2, gapCount: 2, blindFileCount: 2 };
    expect((await read()).text).toBe("R E R A I L ● 3 rules · 2 files not checked");
    // A rule that ran out of work on a file is a gap the person can close: by simplifying it, or excluding the file.
    response.context!.session!.audit = { ...audit, ...gaps, status: "completed", failureCount: 3, gapCount: 3, blindFileCount: 1, outOfWorkRuleCount: 1 };
    expect((await read()).text).toBe("R E R A I L ● 3 rules · 1 file not checked · 1 rule ran out of work");
    response.context!.session!.audit = { ...audit, ...gaps, status: "completed", failureCount: 2, gapCount: 2, outOfWorkRuleCount: 2 };
    expect((await read()).text).toBe("R E R A I L ● 3 rules · 2 rules ran out of work");
    // A rule the file's work stopped is a gap too, named apart: the file, not the rule, needs changing.
    response.context!.session!.audit = { ...audit, ...gaps, status: "completed", failureCount: 2, gapCount: 2, fileWorkStoppedRuleCount: 2 };
    expect((await read()).text).toBe("R E R A I L ● 3 rules · 2 rules stopped by file work");
    // A failure besides the gaps still fails the audit.
    response.context!.session!.audit = { ...audit, ...gaps, status: "failed", failureCount: 3, gapCount: 2, blindFileCount: 2 };
    expect((await read()).text).toBe("R E R A I L ● 3 rules · audit failed (3 failures)");
  });

  it("names a failed audit's one failure by its file and reason, and the .rerail rules a budget kept from the checkout apart", async () => {
    response.context!.session!.hud.steeringCount = 0;
    const audit = { workspaceRoot: cwd, scope: "touched-files", mode: "steer", violationCount: 0, unlistedFailureCount: 0, blindFileCount: 0, fileWorkStoppedRuleCount: 0 } as const;
    const failed = { ...audit, status: "failed", failureCount: 1, gapCount: 0, outOfWorkRuleCount: 0 } as const;
    response.context!.session!.audit = { ...failed, onlyFailure: { path: "web/openapi.json", message: "Source exceeds 1000000 byte policy limit" } };
    expect((await read()).text).toBe("R E R A I L ● 3 rules · audit failed: web/openapi.json: Source exceeds 1000000 byte policy limit");
    // A reason that names no file, its first line cut short.
    response.context!.session!.audit = { ...failed, onlyFailure: { path: null, message: `The .rerail run failed: ${"x".repeat(200)}\nmore` } };
    expect((await read()).text).toBe(`R E R A I L ● 3 rules · audit failed: ${`The .rerail run failed: ${"x".repeat(200)}`.slice(0, 119)}…`);
    // 99 pack rules whose run over the checkout passed its deadline, beside one rule out of its own work on a file.
    response.context!.session!.audit = { ...audit, status: "completed", failureCount: 100, gapCount: 100, outOfWorkRuleCount: 100, outOfBudgetRuleCount: 99, onlyFailure: null };
    expect((await read()).text).toBe("R E R A I L ● 3 rules · 99 rules over budget in this checkout · 1 rule ran out of work");
  });

  it("names the .rerail rules Rerail turned off in the repository for their budget, linked to the dashboard", async () => {
    response.context!.session!.hud.steeringCount = 0;
    response.context!.session!.hud.turnedOffRuleCount = 2;
    const presented = await read();
    expect(presented.text).toBe("R E R A I L ● 3 rules · 2 rules turned off by Rerail: over budget");
    expect(presented.parts.find(part => part.text.includes("turned off"))?.url).toBe(presented.parts.find(part => part.text === "3 rules")?.url);
    response.context!.session!.hud.turnedOffRuleCount = 1;
    expect((await read()).text).toBe("R E R A I L ● 3 rules · 1 rule turned off by Rerail: over budget");
  });

  it("says last how many of the session's hook events Rerail never got, starting or not", async () => {
    response.context!.hookFailures = 174;
    expect((await read()).text).toBe("R E R A I L ● 3 rules · steered 2× · 174 hook events not recorded");
    response.context!.hookFailures = 1;
    expect((await read()).text).toBe("R E R A I L ● 3 rules · steered 2× · 1 hook event not recorded");
    response.context!.hookFailures = 0;
    expect((await read()).text).toBe("R E R A I L ● 3 rules · steered 2×");
    response.context!.session = null;
    response.context!.hookFailures = 2;
    expect(await read()).toMatchObject({ status: "starting", text: "R E R A I L ● starting · 2 hook events not recorded" });
  });

  // #642: a session's edits are audited in whichever worktree of the repository they land in, each under its own root.
  it("reads the session's latest audit wherever it ran, another worktree or one since removed", async () => {
    response.context!.session!.hud.steeringCount = 0;
    const worktree = join(home, "worktree");
    await mkdir(worktree);
    const counts = { violationCount: 0, unlistedFailureCount: 0, blindFileCount: 0, gapCount: 0, outOfWorkRuleCount: 0, fileWorkStoppedRuleCount: 0 };
    const audit = { ...counts, workspaceRoot: worktree, scope: "ai-output", mode: "log", status: "completed", failureCount: 0 } as const;
    response.context!.session!.audit = audit;
    expect((await read()).text).toBe("R E R A I L ● 3 rules");
    // Its trouble is the session's too.
    response.context!.session!.audit = { ...audit, status: "failed", failureCount: 1 };
    expect((await read()).text).toBe("R E R A I L ● 3 rules · audit failed (1 failure)");
    // A worktree is removed once its work is done; the audit it held is still the session's latest.
    await removeFolder(worktree);
    response.context!.session!.audit = audit;
    expect((await read()).text).toBe("R E R A I L ● 3 rules");
  });

  it("honors silent without session/history reads but exposes on-demand counts", async () => {
    response.presence = "silent";
    response.context!.session = null;
    expect((await read()).parts).toEqual([]);
    expect(requested.some(url => url.includes("/api/sessions/"))).toBe(false);
    response.context!.session = structuredClone(sessionContext);
    expect(await read(true)).toMatchObject({ presence: "silent", status: "on", counts: { rules: 3, steered: 2 } });
  });

  it.each(["host", "cwd", "sessionId"])("refuses navigation and counts for mismatched %s", async dimension => {
    const session = response.context!.session!.session;
    if (dimension === "host") session.host = "omp";
    if (dimension === "cwd") session.cwd = join(cwd, "nested");
    if (dimension === "sessionId") session.sessionId = "another-session";
    await mkdir(join(cwd, "nested"));
    const result = await read();
    expect(result).toMatchObject({ status: "unavailable", text: "R E R A I L ● session unavailable" });
    expect(result.parts.every(part => part.url === null)).toBe(true);
  });

  it("reads the launch root's database and session from a directory below it", async () => {
    const nested = join(cwd, "nested");
    await mkdir(nested);
    const result = await readPresentation({ sessionId, host: "claude-code", cwd: nested });
    expect(result.text).toBe("R E R A I L ● 3 rules · steered 2×");
    expect(new URL(requested[0]!).searchParams.get("repository")).toBe(await realpath(nested));
  });

  it("says starting, not unavailable, while the daemon has not recorded the session's start yet (#302)", async () => {
    response.context!.session = null;
    expect(await read()).toMatchObject({ status: "starting", text: "R E R A I L ● starting", repositoryState: "started", counts: null });
    expect(await read(true)).toMatchObject({ status: "starting" });
  });

  it("does not fabricate links for a missing session or zero counts for unavailable counters", async () => {
    const session = response.context!.session!;
    response.context!.session = null;
    expect((await read()).parts.every(part => part.url === null)).toBe(true);
    response.context!.session = session;
    session.hud = { activeRuleCount: null, steeringCount: null };
    const unavailable = await read();
    expect(unavailable.text).toBe("R E R A I L ● rules unavailable · steering unavailable");
    // An unknown steer count still opens the dashboard, as `steered N×` does (#1518).
    expect(new URL(unavailable.parts[2]!.url!).hash).toBe("#rules");
    expect(unavailable.parts[2]!.url).toBe(unavailable.parts[1]!.url);
  });

  it("adds Merge Assist's segment: the newest conflict's line with the others counted, linked to its card", async () => {
    const session = response.context!.session!;
    const summary = { id: "conflict:overlap:abc:12345678", text: "PR #398 (jdoe) shares compiled matchers you clone" };
    session.hud = { activeRuleCount: 3, steeringCount: 2, mergeAssist: { conflicts: 3, summary } };
    const overlaps = await read();
    expect(overlaps.text).toBe("R E R A I L ● 3 rules · steered 2× · ◐ PR #398 (jdoe) shares compiled matchers you clone (+2)");
    expect(overlaps.parts.at(-1)!.url).toMatch(/#merge\?conflict=conflict:overlap:abc:12345678$/u);
    session.hud = { activeRuleCount: 3, steeringCount: 2, mergeAssist: { conflicts: 1, summary } };
    expect((await read()).text).toBe("R E R A I L ● 3 rules · steered 2× · ◐ PR #398 (jdoe) shares compiled matchers you clone");
  });

  it("cuts a long conflict line in Merge Assist's segment short, keeping the others' count", async () => {
    const session = response.context!.session!;
    const text = `origin/akim/${"long-branch-".repeat(20)} (${"Someone ".repeat(10)}) is changing src/a/very/deep/path/to/a/file.ts`;
    session.hud = { activeRuleCount: 3, steeringCount: 0, mergeAssist: { conflicts: 2, summary: { id: "conflict:a", text } } };
    const segment = (await read()).parts.at(-1)!.text;
    expect(segment).toMatch(/^◐ origin\/akim\/long-branch-.*… \(\+1\)$/u);
    expect([...segment.replace(/^◐ /u, "").replace(/ \(\+1\)$/u, "")]).toHaveLength(90);
  });

  it("draws no footer where Rerail is stopped, says not on here on demand, and Not set up with the start command where no rules are configured", async () => {
    response.repositoryState = "stopped";
    // The ambient footer takes no space in a repository Rerail does not run in (#298).
    expect(await read()).toMatchObject({ status: "not-on-here", text: "", parts: [], repositoryState: "stopped" });
    const stopped = await read(true);
    expect(stopped).toMatchObject({ status: "not-on-here", text: "R E R A I L ○ not on here", repositoryState: "stopped" });
    expect(stopped.parts.every(part => part.url === null)).toBe(true);
    response.presence = "silent";
    expect(await read()).toMatchObject({ parts: [], repositoryState: "stopped" });
    response.presence = "compact";
    response.repositoryState = "not-set-up";
    const notSetUp = await read();
    expect(notSetUp).toMatchObject({ status: "not-set-up", text: "R E R A I L ○ not set up · rerail start", repositoryState: "not-set-up" });
    // Recorded or not, the footer says why nothing runs, linking the scoped rules page.
    response.context!.session = null;
    response.scope = { repositoryKey: "remote:github.com/acme/app", checkoutPath: cwd };
    const unrecorded = await read();
    expect(unrecorded.text).toBe(notSetUp.text);
    expect(new URL(unrecorded.parts[1]!.url!).searchParams.get("repository")).toBe("remote:github.com/acme/app");
  });

  it("with no daemon, follows the caller's start state: not on here, not set up, or not running where started", async () => {
    await rm(join(home, "daemon.json"));
    const withState = (startState: () => RepositoryStartState, onDemand = false) =>
      readPresentation({ sessionId, host: "claude-code", cwd, startState, onDemand });
    expect(await withState(() => "stopped")).toMatchObject({ status: "not-on-here", text: "", parts: [], repositoryState: "stopped" });
    expect(await withState(() => "stopped", true)).toMatchObject({ status: "not-on-here", text: "R E R A I L ○ not on here", repositoryState: "stopped" });
    expect(await withState(() => "not-set-up")).toMatchObject({ status: "not-set-up", text: "R E R A I L ○ not set up · rerail start" });
    expect(await withState(() => "started")).toMatchObject({ status: "not-running", text: "R E R A I L ✕ not running" });
    expect(await withState(() => { throw new Error("database unreadable"); })).toMatchObject({ status: "not-running" });
    expect(await read()).toMatchObject({ status: "not-running" });
    expect(requested).toEqual([]);
  });

  it("summarizes a repository without a session from the daemon first, else the local state", async () => {
    response = { presence: "compact", repositoryState: "not-set-up" };
    expect(await summaryWithout(() => "stopped")).toEqual({ presentation: null, repositoryState: "not-set-up", rulesUrl: "http://127.0.0.1:4737/#rules" });
    // A checkout a coding agent's session recorded and no person accepted reads as not set up, and says so.
    response = { presence: "compact", repositoryState: "not-set-up", accepted: false };
    expect(await summaryWithout(() => "stopped")).toEqual({ presentation: null, repositoryState: "not-set-up", accepted: false, rulesUrl: "http://127.0.0.1:4737/#rules" });
    await rm(join(home, "daemon.json"));
    expect(await summaryWithout(() => "stopped")).toEqual({ presentation: null, repositoryState: "stopped", rulesUrl: null });
    expect(await summaryWithout(() => "started")).toEqual({ presentation: null, repositoryState: null, rulesUrl: null });
  });

  it("gives /rerail the rules page from the daemon's one answer, scoped as the answer names it", async () => {
    const repositoryKey = "remote:github.com/acme/app";
    response.scope = { repositoryKey, checkoutPath: cwd };
    const rulesPage = `http://127.0.0.1:4737/?${new URLSearchParams({ repository: repositoryKey, checkout: cwd })}#rules`;
    expect(await summaryOf(() => "started")).toMatchObject({ presentation: { status: "on" }, repositoryState: "started", rulesUrl: rulesPage });
    expect(await summaryWithout(() => "started")).toEqual({ presentation: null, repositoryState: "started", rulesUrl: rulesPage });
    // The answer that shows the daemon runs carries the page: no health or repository read follows it.
    expect(requested.map(href => new URL(href).pathname)).toEqual(["/api/presentation", "/api/presentation"]);
  });

  it("links /rerail to the repository picker where the daemon's answer names no checkout", async () => {
    response.scope = null;
    expect((await summaryWithout(() => "started")).rulesUrl).toBe("http://127.0.0.1:4737/#rules");
    expect((await summaryOf(() => "started")).rulesUrl).toBe("http://127.0.0.1:4737/#rules");
  });

  it("gives /rerail no rules page where no daemon answered as itself, and asks it nothing more", async () => {
    response.context!.daemon.pid++;
    expect(await summaryOf(() => "started")).toMatchObject({ presentation: { status: "not-running" }, repositoryState: null, rulesUrl: null });
    expect(requested).toHaveLength(1);
  });

  it("rereads the daemon locator after restart", async () => {
    await read();
    state.url = "http://127.0.0.1:5737/";
    state.port = 5737;
    await writeFile(join(home, "daemon.json"), JSON.stringify(state));
    expect((await read()).url).toContain(":5737/");
  });

  it("rejects replaced daemon identity, remote locators, and oversized responses", async () => {
    response.context!.daemon.pid++;
    expect(await read()).toMatchObject({ status: "not-running", text: "R E R A I L ✕ not running" });
    response.context!.daemon.pid = process.pid;
    response.context!.session!.session.sessionId = "x".repeat(1_048_576);
    expect((await read()).url).toBeNull();
    state.url = "http://example.com/";
    await writeFile(join(home, "daemon.json"), JSON.stringify(state));
    requested = [];
    expect((await read()).url).toBeNull();
    expect(requested).toEqual([]);
  });

  it("strips terminal control injection from labels and link targets", () => {
    const rendered = formatTerminalStatus({ status: "on", text: "", url: null, presence: "compact", repositoryState: "started", counts: null, parts: [
      { text: "R E R A I L", url: "http://127.0.0.1/\u001b\u0007\u202e" },
      { text: "2 rules\u001b\n\u202e", url: "http://127.0.0.1/#rules" },
    ] }, { NO_COLOR: "1" });
    expect(rendered).not.toContain("\u202e");
    expect(rendered).not.toContain("\n");
    // A BEL smuggled into the target is stripped, so it cannot close the sequence early.
    // Each linked label is underlined, so it reads as a link where the terminal draws OSC 8 like plain text.
    expect(rendered).toContain("\u001b]8;;http://127.0.0.1/\u0007\u001b[4mR E R A I L\u001b[24m\u001b]8;;\u0007");
    expect(rendered).toContain("\u001b]8;;http://127.0.0.1/#rules\u0007\u001b[4m2 rules\u001b[24m\u001b]8;;\u0007");
    expect(rendered).not.toContain("\u001b\\");
  });
});

describe("the folder as spelt, which the daemon's start check reads what Rerail 0.1.4 saved under", () => {
  /** `folder` with its drive letter in the other case, as VS Code spells it on Windows; as it is elsewhere. */
  const otherCase = (folder: string) => folder.replace(/^[a-z](?=:)/iu, letter => letter === letter.toLowerCase() ? letter.toUpperCase() : letter.toLowerCase());
  const askedFor = () => requested.map(href => new URL(href).searchParams).map(query => [query.get("repository"), query.get("spelling")]);

  it("goes on Windows apart from `repository`, which stays the real path, to a daemon that says it reads it", async () => {
    await writeFile(join(home, "daemon.json"), JSON.stringify({ ...state, readsSpelling: true }));
    const spelt = otherCase(cwd);
    await readPresentation({ sessionId, host: "claude-code", cwd: spelt });
    await readRepositoryState(spelt, "claude-code");
    const stored = await realpath(cwd);
    expect(askedFor()).toEqual(Array(2).fill([stored, process.platform === "win32" && spelt !== stored ? spelt : null]));
  });

  it("does not go to a daemon whose state does not say so, which refuses a query value it does not know", async () => {
    const spelt = otherCase(cwd);
    await readPresentation({ sessionId, host: "claude-code", cwd: spelt });
    await readRepositoryState(spelt, "claude-code");
    expect(askedFor()).toEqual(Array(2).fill([await realpath(cwd), null]));
  });

  it("goes only on Windows where a link makes the folder's spelling another path than its real one", async () => {
    await writeFile(join(home, "daemon.json"), JSON.stringify({ ...state, readsSpelling: true }));
    const link = join(home, "linked-workspace");
    await symlink(cwd, link, "junction");
    await readRepositoryState(link, "claude-code");
    expect(askedFor()).toEqual([[await realpath(cwd), process.platform === "win32" ? link : null]]);
  });

  it("does not go where the folder is spelt as its real path", async () => {
    await writeFile(join(home, "daemon.json"), JSON.stringify({ ...state, readsSpelling: true }));
    const stored = await realpath(cwd);
    await readPresentation({ sessionId, host: "claude-code", cwd: stored });
    await readRepositoryState(stored, "claude-code");
    expect(askedFor()).toEqual(Array(2).fill([stored, null]));
  });
});

describe("a live daemon that does not answer in time", () => {
  let held: Server | undefined;
  /** The paths the held listener was asked for. */
  let asked: string[];

  afterEach(async () => {
    const server = held;
    held = undefined;
    server?.closeAllConnections();
    if (server !== undefined) await new Promise<void>(resolve => server.close(() => resolve()));
  });

  /**
   * A listener that takes every request and never answers it, as a daemon whose main thread is busy does, recorded
   * with `recorded` over the state the daemon writes.
   */
  const holdRequests = async (recorded: Record<string, unknown> = {}): Promise<void> => {
    vi.restoreAllMocks();
    asked = [];
    // The answer never comes.
    held = createServer(request => { asked.push(new URL(request.url ?? "/", "http://daemon").pathname); });
    await new Promise<void>((resolve, reject) => held!.once("error", reject).listen(0, "127.0.0.1", () => resolve()));
    const { port } = held.address() as AddressInfo;
    await writeFile(join(home, "daemon.json"), JSON.stringify({ ...state, pid: process.pid, port, url: `http://127.0.0.1:${port}/`, ...recorded }));
  };

  /** An engine endpoint that takes each connection and never answers, as a busy daemon's engine does; closes it. */
  const silentEngine = async (endpoint: string): Promise<() => Promise<void>> => {
    const sockets = new Set<Socket>();
    const engine = createNetServer((socket) => {
      sockets.add(socket);
      socket.once("close", () => sockets.delete(socket));
    });
    await new Promise<void>((resolve, reject) => engine.once("error", reject).listen(endpoint, () => resolve()));
    return async () => {
      for (const socket of sockets) socket.destroy();
      await new Promise<void>(resolve => engine.close(() => resolve()));
    };
  };

  const readWith = (startState: () => RepositoryStartState, onDemand = true) =>
    readPresentation({ sessionId, host: "claude-code", cwd, startState, onDemand });

  it("says not answering, never not running, where the checkout is started, and /rerail asks it once", async () => {
    await holdRequests();
    // Each read waits out its time, so they wait together.
    const [started, stopped, summary, stoppedSummary, sessionSummary, hookState] = await Promise.all([
      readWith(() => "started"),
      readWith(() => "stopped", false),
      summaryWithout(() => "started"),
      summaryWithout(() => "stopped"),
      summaryOf(() => "started"),
      readRepositoryState(cwd, "omp"),
    ]);
    expect(started).toMatchObject({ status: "not-answering", text: "R E R A I L ● not answering", repositoryState: null, counts: null });
    // Where Rerail is off here, the ambient footer still draws nothing.
    expect(stopped).toMatchObject({ status: "not-on-here", text: "", repositoryState: "stopped" });
    expect(summary).toEqual({ presentation: null, repositoryState: "not-answering", rulesUrl: null });
    expect(stoppedSummary).toEqual({ presentation: null, repositoryState: "stopped", rulesUrl: null });
    expect(sessionSummary).toMatchObject({ presentation: { status: "not-answering" }, repositoryState: null, rulesUrl: null });
    // The hook start check reads the database when no answer comes, as it did.
    expect(hookState).toBeNull();
    // One request per read: /rerail does not ask a daemon that gave no answer again for its rules page.
    expect(asked).toEqual(Array.from({ length: 6 }, () => "/api/presentation"));
  });

  it("says not answering where the daemon's engine says nothing to the proof of its capability either", async () => {
    // On Windows the daemon is sent the capability daemon.json records only once its engine proves it holds it, and a
    // busy daemon's engine stays silent through that proof. Elsewhere the read itself goes unanswered.
    const engine = testEngineEndpoint(home);
    const closeEngine = await silentEngine(engine);
    try {
      await holdRequests({ kernelSocketPath: engine, accessToken: "capability" });
      const [started, summary, hookState] = await Promise.all([
        readWith(() => "started"),
        summaryWithout(() => "started"),
        readRepositoryState(cwd, "omp"),
      ]);
      expect(started).toMatchObject({ status: "not-answering", text: "R E R A I L ● not answering" });
      expect(summary).toEqual({ presentation: null, repositoryState: "not-answering", rulesUrl: null });
      expect(hookState).toBeNull();
    } finally {
      await closeEngine();
    }
  });

  it("still says not running where the recorded pid is alive but nothing listens", async () => {
    await holdRequests();
    const server = held!;
    held = undefined;
    await new Promise<void>(resolve => server.close(() => resolve()));
    expect(await readWith(() => "started")).toMatchObject({ status: "not-running", text: "R E R A I L ✕ not running" });
    expect(await summaryWithout(() => "started")).toEqual({ presentation: null, repositoryState: null, rulesUrl: null });
  });
});

describe("dashboard links", () => {
  const steer = {
    sessionId: "s", requested: "steer" as const, mechanism: "additional-context" as const, content: "Rerail found 1 problem in your last edit:",
    ruleIds: ["a:b"], rules: [{ id: "a:b", state: "steered" as const }],
  };

  it("links steers' rules to the Rerail home daemon when it is bound to loopback, and leaves the agent's text as it is", async () => {
    expect(await dashboardOrigin(cwd)).toBe("http://127.0.0.1:4737/");
    const [linked] = await linkDeliveries([steer], cwd);
    expect(linked).toEqual({ ...steer, rules: [{ id: "a:b", state: "steered", url: "http://127.0.0.1:4737/#rule/a%3Ab" }] });
  });

  it("links a Merge Assist note's conflict to its card, though the note names no rule", async () => {
    const note = { ...steer, ruleIds: [], rules: [], conflict: { id: "conflict:src/x.ts:1-4:ab12", text: "your edit overlaps PR #398 (Sam): x.ts" } };
    const [linked] = await linkDeliveries([note], cwd);
    expect(linked).toEqual({ ...note, conflict: { ...note.conflict, url: "http://127.0.0.1:4737/#merge?conflict=conflict:src%2Fx.ts:1-4:ab12" } });
  });

  it("asks the daemon nothing when no delivery has a rule or a conflict to link, as on most events", async () => {
    expect(await linkDeliveries([], cwd)).toEqual([]);
    const note = { ...steer, ruleIds: [], rules: [] };
    expect(await linkDeliveries([note], cwd)).toEqual([note]);
    expect(requested).toEqual([]);
  });

  it("leaves rules unlinked for a daemon bound to 0.0.0.0, which no browser should be sent to", async () => {
    await writeFile(join(home, "daemon.json"), JSON.stringify({ ...state, host: "0.0.0.0", url: "http://0.0.0.0:4737/" }));
    expect(await dashboardOrigin(cwd)).toBeUndefined();
    const [linked] = await linkDeliveries([steer], cwd);
    expect(linked).toEqual(steer);
  });
});

describe("rules page", () => {
  let stub: Server | undefined;
  let health: Record<string, unknown>;
  /** Whether the stub daemon has recorded the checkout, so `GET /api/repository?checkout=` answers. */
  let knownCheckout: boolean;
  /** The paths the stub daemon was asked for. */
  let served: string[];
  const repositoryKey = "remote:github.com/acme/app";

  const stop = async (): Promise<void> => {
    const server = stub;
    stub = undefined;
    if (server !== undefined) await new Promise<void>(resolve => server.close(() => resolve()));
  };

  const repositoryContext = (checkoutPath: string) => ({
    repository: { repositoryKey, name: "app", aliases: [], setUp: true, configuredAt: 1, started: true, state: "started", checkoutCount: 1 },
    clones: [],
    checkout: { checkoutPath, folder: "", state: "started" },
  });

  /** Liveness is only provable over the wire, so these fixtures answer `/healthz` from a real listener. */
  const listen = async (pid: number = process.pid): Promise<number> => {
    vi.restoreAllMocks();
    knownCheckout = true;
    served = [];
    health = { status: "ok", pid, database: { path: database, exists: true }, native: { ok: true } };
    const checkoutPath = await realpath(cwd);
    stub = createServer((request, response) => {
      const url = new URL(request.url ?? "/", "http://127.0.0.1");
      served.push(url.pathname);
      const answers: Record<string, unknown> = {
        "/healthz": health,
        "/api/presentation": { presence: "compact", repositoryState: "stopped" },
        ...(knownCheckout && url.searchParams.get("checkout") === checkoutPath ? { "/api/repository": repositoryContext(checkoutPath) } : {}),
      };
      const body = answers[url.pathname];
      response.writeHead(body === undefined ? 404 : 200, { "content-type": "application/json" });
      response.end(JSON.stringify(body ?? { error: "checkout-not-found" }));
    });
    await new Promise<void>(resolve => stub!.listen(0, "127.0.0.1", () => resolve()));
    return (stub!.address() as AddressInfo).port;
  };

  const record = async (file: string, fields: Record<string, unknown>): Promise<void> => {
    Object.assign(state, fields);
    await writeFile(file, JSON.stringify(state));
  };

  const scoped = async (origin: string): Promise<string> =>
    `${origin}/?${new URLSearchParams({ repository: repositoryKey, checkout: await realpath(cwd) })}#rules`;

  afterEach(stop);

  it("links the rules view scoped to the checkout's repository, from the daemon that answers as itself", async () => {
    const port = await listen();
    await record(join(home, "daemon.json"), { pid: process.pid, port, url: `http://127.0.0.1:${port}/` });
    expect(await readRulesDashboard({ cwd })).toEqual({ url: await scoped(`http://127.0.0.1:${port}`), reason: null });
    // The stub answers only what every daemon version answers, so the link is scoped whichever version runs.
    expect(served).toEqual(["/healthz", "/api/repository"]);
    await rm(join(home, "daemon.json"));
    expect(await readRulesDashboard({ cwd })).toEqual({ url: null, reason: "daemon unavailable" });
  });

  it("links the repository picker when the daemon has not seen the checkout, whichever repository it started in", async () => {
    const port = await listen();
    await record(join(home, "daemon.json"), { pid: process.pid, port, url: `http://127.0.0.1:${port}/` });
    knownCheckout = false;
    expect(await readRulesDashboard({ cwd })).toEqual({ url: `http://127.0.0.1:${port}/#rules`, reason: null });
  });

  it("scopes the session note's session link to the checkout's repository when the daemon knows it", async () => {
    const port = await listen();
    await record(join(home, "daemon.json"), { pid: process.pid, port, url: `http://127.0.0.1:${port}/` });
    const page = new URL((await scoped(`http://127.0.0.1:${port}`)).replace("#rules", "#sessions"));
    page.searchParams.set("sessionId", "s1");
    page.searchParams.set("host", "omp");
    expect(sessionStartNote(await dashboardOrigin(cwd), "omp", "s1", { setUp: true, ruleCount: 1 })).toContain(page.href);
  });

  it("scopes steers' why? links to the checkout's repository when the daemon knows it", async () => {
    const port = await listen();
    await record(join(home, "daemon.json"), { pid: process.pid, port, url: `http://127.0.0.1:${port}/` });
    const steer: AdapterDelivery = {
      sessionId: "s", requested: "steer", mechanism: "additional-context", content: "Fix it.", ruleIds: ["a:b"], rules: [{ id: "a:b", state: "steered" }],
    };
    const rulePage = (await scoped(`http://127.0.0.1:${port}`)).replace("#rules", "#rule/a%3Ab");
    expect((await linkDeliveries([steer], cwd))[0]?.rules[0]?.url).toBe(rulePage);
    knownCheckout = false;
    expect((await linkDeliveries([steer], cwd))[0]?.rules[0]?.url).toBe(`http://127.0.0.1:${port}/#rule/a%3Ab`);
  });

  it("reads the repository's start state from a live daemon, and nothing from a dead one", async () => {
    const port = await listen();
    await record(join(home, "daemon.json"), { pid: process.pid, port, url: `http://127.0.0.1:${port}/` });
    expect(await readRepositoryState(cwd, "omp")).toBe("stopped");
    await record(join(home, "daemon.json"), { pid: 999_999 });
    expect(await readRepositoryState(cwd, "omp")).toBeNull();
  });

  it("lets a live daemon's answer decide the hook start check, and reads the database only once none answers", async () => {
    startTestRepository(cwd, database);
    const port = await listen();
    await record(join(home, "daemon.json"), { pid: process.pid, port, url: `http://127.0.0.1:${port}/` });
    // The daemon says stopped; this process's database, which says started, is not read.
    expect(await hookRerailStarted("claude-code", cwd)).toBe(false);
    await record(join(home, "daemon.json"), { pid: 999_999 });
    expect(await hookRerailStarted("claude-code", cwd)).toBe(true);
  });

  it("refuses a recorded daemon whose pid is gone or whose port is vacant", async () => {
    const port = await listen();
    await stop();
    await record(join(home, "daemon.json"), { pid: 999_999, port, url: `http://127.0.0.1:${port}/` });
    expect(await readRulesDashboard({ cwd })).toEqual({ url: null, reason: "daemon unavailable" });
    await record(join(home, "daemon.json"), { pid: process.pid });
    expect(await readRulesDashboard({ cwd })).toEqual({ url: null, reason: "daemon unavailable" });
  });

  it("refuses a listener that answers as a different daemon", async () => {
    const port = await listen(999_999);
    await record(join(home, "daemon.json"), { pid: process.pid, port, url: `http://127.0.0.1:${port}/` });
    expect(await readRulesDashboard({ cwd })).toEqual({ url: null, reason: "daemon unavailable" });
  });

});
