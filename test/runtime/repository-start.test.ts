import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, realpathSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  defaultRerailDatabasePath,
  gitStartCounts,
  openRerailDatabase,
  loadRuleCatalog,
  repositoryIdentityLocation,
  lookupCheckout,
  recordCheckout,
  listRepositoryRules,
  addAttachment,
  setRuleSetting,
  loadRulePacks,
} from "../../src/engine/index.js";
import {
  DAEMON_KEEPS_RUNNING,
  isRerailStarted,
  readOnlyStartState,
  readWorkspaceStatus,
  RepositoryStartWatch,
  sessionNoteRules,
  startStateReader,
  startedRepositories,
  stopRerail,
  workspaceNeverStarted,
  workspaceSetUp,
  workspaceStartState,
  type RepositorySetupIo,
} from "../../src/runtime/repository-start.js";
import { SqliteSessionStore } from "../../src/runtime/session-store.js";
import { startRerail } from "../../src/cli/index.js";
import { hookRerailStarted } from "../../src/harness/index.js";
import { closeNativeTestDaemons, startNativeTestDaemon } from "../support/native-daemon.js";
import { fakeSetupEnvironment } from "../support/fake-setup-environment.js";
import { RerailRuntime } from "../../src/runtime/runtime.js";
import { testEmbedder } from "../support/hook-events.js";
import { startTestRepository, stopTestRepository } from "../support/started-repository.js";
import { installPack, removeInstalledPacks } from "../support/installed-packs.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { stubUserHome } from "../support/user-home.js";

const temporaryDirectories: string[] = [];
afterEach(async () => {
  vi.unstubAllEnvs();
  removeInstalledPacks();
  await Promise.all(temporaryDirectories.splice(0).map(path => removeFolder(path)));
});

async function temporary(prefix: string): Promise<string> {
  const path = realpathSync(await mkdtemp(join(tmpdir(), prefix)));
  temporaryDirectories.push(path);
  return path;
}

function git(cwd: string, ...args: string[]): void {
  execFileSync("git", args, { cwd, stdio: "ignore" });
}

function gitRepository(path: string, origin?: string): string {
  mkdirSync(path, { recursive: true });
  git(path, "init", "-q", "-b", "main");
  git(path, "-c", "user.name=Rerail", "-c", "user.email=rerail@example.invalid", "commit", "-q", "--allow-empty", "-m", "base");
  if (origin !== undefined) git(path, "remote", "add", "origin", origin);
  return path;
}

function recorder(lane: RepositorySetupIo["lane"] = "agent"): RepositorySetupIo & { lines: string[] } {
  const lines: string[] = [];
  return { lane, lines, say: text => { lines.push(text); } };
}

function writeFiles(root: string, files: Record<string, string>): void {
  for (const [path, content] of Object.entries(files)) {
    mkdirSync(join(root, path, ".."), { recursive: true });
    writeFileSync(join(root, path), content);
  }
}

/** Every checkout Rerail recorded, as its row stores whether it runs and whether a person accepted it. */
function recordedCheckouts(databasePath: string): { started: number | null; accepted: number }[] {
  const raw = new Database(databasePath, { readonly: true });
  try {
    return raw.prepare("SELECT started, accepted FROM checkouts ORDER BY checkout_path").all() as { started: number | null; accepted: number }[];
  } finally {
    raw.close();
  }
}

/** Each attached pack of `workspace`'s repository with the folder it was added at. */
function attachedPacks(workspace: string, databasePath: string): string[] {
  const database = openRerailDatabase(databasePath, { readonly: true });
  try {
    const checkout = lookupCheckout(database, workspace)!;
    const { rules } = listRepositoryRules(database, loadRuleCatalog(), checkout.repositoryKey);
    return [...new Set(rules.map(rule => `${rule.source.packId}@${rule.attachmentFolder}`))].sort();
  } finally {
    database.$client.close();
  }
}

/** `rerail start` where the repository is set up: no question is asked, so the set-up environment is never used. */
const started = (databasePath: string, extra: { repository?: boolean } = {}) => ({ databasePath, environment: fakeSetupEnvironment(), ...extra });
/**
 * `rerail start --answer <answer>` where the repository is not set up, as a coding agent relays the person's answer:
 * "pick-myself" picks no pack (`--packs none`).
 */
const answered = (databasePath: string, answer: "start" | "pick-myself") =>
  ({ databasePath, answer, environment: fakeSetupEnvironment(), ...(answer === "pick-myself" ? { packs: [] } : {}) });

describe("repository start state", () => {
  it("is off until started, leaves no trace while off, and keeps rules when started again", async () => {
    const root = await temporary("rerail-start-");
    const databasePath = join(root, "home", "rerail.sqlite");
    const main = gitRepository(join(root, "acme-web"));
    writeFiles(main, { "src/index.ts": "export {};\n" });

    expect(isRerailStarted(main, databasePath)).toBe(false);
    expect(existsSync(databasePath)).toBe(false);
    expect(existsSync(repositoryIdentityLocation(main).identityPath)).toBe(false);
    expect(sessionNoteRules(main, databasePath)).toEqual({ setUp: false });
    expect(readOnlyStartState(main, databasePath)).toBe("stopped");

    const first = recorder();
    const setUp = await startRerail(main, first, answered(databasePath, "start"));
    // No pack core ships has a match definition, so set-up adds none.
    expect(setUp).toMatchObject({ previous: "stopped", setUpRan: true, repositoryName: "acme-web", ruleCount: 0 });
    expect(first.lines.join("\n")).toContain("● Rerail is on in acme-web · no rule packs on yet");
    expect(attachedPacks(main, databasePath)).toEqual([]);
    expect(workspaceStartState(main, databasePath)).toBe("started");
    expect(readOnlyStartState(main, databasePath)).toBe("started");
    expect(sessionNoteRules(main, databasePath)).toEqual({ setUp: true, ruleCount: 0 });

    const stop = recorder();
    expect(stopRerail(main, stop, { databasePath })).toBe("started");
    expect(stop.lines[0]).toMatch(/^○ Rerail is stopped in acme-web\. /u);
    expect(workspaceStartState(main, databasePath)).toBe("stopped");

    // A pack installed and added and a rule switched off while stopped stay as left: starting again does not run the set-up a second time.
    installPack("complexity");
    const complexityRuleCount = loadRulePacks().find(pack => pack.id === "complexity")!.rules.length;
    const database = openRerailDatabase(databasePath);
    try {
      const { repositoryKey } = lookupCheckout(database, main)!;
      addAttachment(database, { repositoryKey, folder: "src", sourceKind: "pack", sourceId: "complexity" });
      setRuleSetting(database, { owner: { kind: "repository", repositoryKey }, folder: "src", targetKind: "rule", targetId: "complexity-cyclomatic-typescript", on: false, mode: null });
    } finally {
      database.$client.close();
    }
    writeFiles(main, { "api/acme_api/app.py": "app = None\n" });
    const again = recorder("terminal");
    const restarted = await startRerail(main, again, started(databasePath));
    expect(restarted).toMatchObject({ previous: "stopped", setUpRan: false, ruleCount: complexityRuleCount - 1 });
    // It ends on the dashboard's link, as set-up does.
    expect(again.lines).toEqual([`● Rerail is on in acme-web. ${complexityRuleCount - 1} rules are on, as you left them.`, "  http://127.0.0.1:4737/#rules"]);
    expect(attachedPacks(main, databasePath)).toEqual(["complexity@src"]);
    // The session-start note counts the rules on in this checkout, as the person left them.
    expect(sessionNoteRules(main, databasePath)).toEqual({ setUp: true, ruleCount: complexityRuleCount - 1 });
  });

  it("sets a TypeScript repository up with no pack when it installs none", async () => {
    const root = await temporary("rerail-start-packs-");
    const databasePath = join(root, "rerail.sqlite");
    const main = gitRepository(join(root, "acme"));
    const typescriptManifest = JSON.stringify({ devDependencies: { typescript: "^5.9.0" } });
    writeFiles(main, {
      "web/admin/package.json": typescriptManifest,
      "web/site/package.json": typescriptManifest,
      "web/site/src/index.ts": "export {};\n",
    });

    const io = recorder();
    const report = await startRerail(main, io, answered(databasePath, "start"));
    expect(report).toMatchObject({ ruleCount: 0 });
    expect(attachedPacks(main, databasePath)).toEqual([]);
    expect(workspaceStartState(main, databasePath)).toBe("started");
  });

  it("sets a repository up with no packs when the person picks rule packs themselves, and does not set it up again", async () => {
    const root = await temporary("rerail-start-pick-");
    const databasePath = join(root, "rerail.sqlite");
    const main = gitRepository(join(root, "acme-web"));
    writeFiles(main, { "src/index.ts": "export {};\n" });

    const io = recorder();
    expect(await startRerail(main, io, answered(databasePath, "pick-myself"))).toMatchObject({ setUpRan: true, ruleCount: 0 });
    expect(io.lines.join("\n")).toContain("Rerail is on in acme-web · no rule packs on yet");
    expect(workspaceStartState(main, databasePath)).toBe("started");

    stopRerail(main, recorder(), { databasePath });
    expect(await startRerail(main, recorder(), started(databasePath))).toMatchObject({ setUpRan: false, ruleCount: 0 });
    expect(attachedPacks(main, databasePath)).toEqual([]);
  });

  it("takes a checkout's own value, then the nearest containing checkout's, then the repository's", async () => {
    const root = await temporary("rerail-worktrees-");
    const databasePath = join(root, "home", "rerail.sqlite");
    const main = gitRepository(join(root, "acme-web"));
    const worktree = (path: string, branch: string): string => {
      git(main, "worktree", "add", "-q", "-b", branch, path);
      return path;
    };
    const beside = worktree(join(root, "acme-web-beside"), "beside");
    const outer = worktree(join(main, ".worktrees", "outer"), "outer");
    const inner = worktree(join(outer, ".worktrees", "inner"), "inner");
    mkdirSync(join(inner, "src"));
    const states = (): Record<string, string> => ({
      main: workspaceStartState(main, databasePath),
      beside: workspaceStartState(beside, databasePath),
      outer: workspaceStartState(outer, databasePath),
      inner: workspaceStartState(join(inner, "src"), databasePath),
    });

    // Set-up from a worktree starts the repository as a whole.
    const setUp = recorder();
    await startRerail(outer, setUp, answered(databasePath, "start"));
    expect(setUp.lines.join("\n")).toContain("● Rerail is on in acme-web · no rule packs on yet");
    expect(states()).toEqual({ main: "started", beside: "started", outer: "started", inner: "started" });

    // A checkout stop reaches the worktrees inside it, not the ones beside it.
    stopRerail(outer, recorder(), { databasePath });
    expect(states()).toEqual({ main: "started", beside: "started", outer: "stopped", inner: "stopped" });
    await startRerail(inner, recorder(), started(databasePath));
    stopRerail(main, recorder(), { databasePath });
    // The main checkout's stop clears the settings inside it; the sibling worktree keeps following the repository.
    expect(states()).toEqual({ main: "stopped", beside: "started", outer: "stopped", inner: "stopped" });
    await startRerail(inner, recorder(), started(databasePath));
    expect(states()).toEqual({ main: "stopped", beside: "started", outer: "stopped", inner: "started" });

    // The daemon resolves the same way over its held connection.
    const database = openRerailDatabase(databasePath);
    try {
      const read = startStateReader(database);
      expect([main, beside, outer, inner].map(folder => read(folder))).toEqual(["stopped", "started", "stopped", "started"]);
    } finally {
      database.$client.close();
    }

    // `--repository` acts on every checkout and clears their own settings.
    stopRerail(inner, recorder(), { databasePath, repository: true });
    expect(states()).toEqual({ main: "stopped", beside: "stopped", outer: "stopped", inner: "stopped" });
    await startRerail(beside, recorder(), started(databasePath, { repository: true }));
    expect(states()).toEqual({ main: "started", beside: "started", outer: "started", inner: "started" });
  });

  it("starts a fresh clone of a started repository by its remote, and records it on the first trusted session", async () => {
    const root = await temporary("rerail-start-clone-");
    const databasePath = join(root, "rerail.sqlite");
    const first = gitRepository(join(root, "first"), "git@github.com:acme/web.git");
    const second = gitRepository(join(root, "second"), "https://github.com/Acme/web");
    const stranger = gitRepository(join(root, "stranger"), "https://github.com/acme/other.git");
    await startRerail(first, recorder(), answered(databasePath, "start"));
    const recordedPaths = (): unknown[] => {
      const database = new Database(databasePath, { readonly: true });
      try {
        return database.prepare("SELECT checkout_path FROM checkouts ORDER BY checkout_path").pluck().all();
      } finally {
        database.close();
      }
    };

    // The passive check finds the clone through its remote without creating its id file or recording it.
    expect(workspaceStartState(second, databasePath)).toBe("started");
    expect(isRerailStarted(second, databasePath)).toBe(true);
    expect(existsSync(repositoryIdentityLocation(second).identityPath)).toBe(false);
    expect(recordedPaths()).toEqual([first]);
    // A fresh clone of a remote Rerail does not know stays stopped.
    expect(workspaceStartState(stranger, databasePath)).toBe("stopped");
    expect(existsSync(repositoryIdentityLocation(stranger).identityPath)).toBe(false);

    // The trusted runtime the hook lets through creates the id and records the clone in the same repository.
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath, workspaceRoot: second,
      embedder: testEmbedder, autostart: false, startGate: true,
    });
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session: { host: "omp", sessionId: "fresh", cwd: second } });
    } finally {
      await runtime.dispose();
    }
    expect(recordedPaths()).toEqual([first, second]);
    const database = openRerailDatabase(databasePath);
    try {
      const recorded = lookupCheckout(database, second);
      expect(recorded).toMatchObject({ checkoutPath: second, repositoryKey: "remote:github.com/acme/web" });
      expect(recorded?.cloneId).toEqual(expect.any(String));
      expect(recorded?.cloneId).not.toBe(lookupCheckout(database, first)?.cloneId);
    } finally {
      database.$client.close();
    }
    stopRerail(second, recorder(), { databasePath, repository: true });
    expect(workspaceStartState(first, databasePath)).toBe("stopped");
  });

  it("keeps the other checkouts' own settings when the first start sets the repository up", async () => {
    const root = await temporary("rerail-start-setup-overrides-");
    const databasePath = join(root, "rerail.sqlite");
    const main = gitRepository(join(root, "acme"));
    const feature = join(root, "acme-feature");
    const nested = join(feature, "nested");
    git(main, "worktree", "add", "-q", "-b", "feature", feature);
    git(main, "worktree", "add", "-q", "-b", "nested", nested);
    // Started but not set up, with the main checkout and the feature stopped.
    startTestRepository(main, databasePath);
    // Started but not set up: the session-start note says how to set it up rather than counting rules.
    expect(readOnlyStartState(main, databasePath)).toBe("not-set-up");
    expect(sessionNoteRules(main, databasePath)).toEqual({ setUp: false });
    stopRerail(main, recorder(), { databasePath });
    stopRerail(feature, recorder(), { databasePath });
    expect(workspaceStartState(nested, databasePath)).toBe("stopped");

    // Set up from inside the stopped feature worktree: it starts itself, and main keeps its stop.
    await startRerail(nested, recorder(), answered(databasePath, "start"));
    expect([main, feature, nested].map(path => workspaceStartState(path, databasePath))).toEqual(["stopped", "stopped", "started"]);
  });

  it("makes a resident runtime record and steer nothing once the repository is stopped elsewhere", async () => {
    const root = await temporary("rerail-start-resident-");
    const databasePath = join(root, "rerail.sqlite");
    const checkout = gitRepository(join(root, "resident"));
    startTestRepository(checkout, databasePath);
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath, workspaceRoot: checkout,
      embedder: testEmbedder, autostart: false, startGate: true,
    });
    const session = { host: "omp" as const, sessionId: "resident", cwd: checkout };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      await runtime.ingest({ kind: "user-prompt", eventId: "before", sessionId: "resident", text: "while started" });
      // Another session, the CLI or the dashboard stops the repository; this runtime stays attached.
      stopTestRepository(checkout, databasePath);
      expect(await runtime.ingest({ kind: "user-prompt", eventId: "after", sessionId: "resident", text: "while stopped" })).toEqual([]);
      startTestRepository(checkout, databasePath);
      await runtime.ingest({ kind: "user-prompt", eventId: "again", sessionId: "resident", text: "started again" });
    } finally {
      await runtime.dispose();
    }
    const raw = new Database(databasePath, { readonly: true });
    try {
      const prompts = raw.prepare("SELECT event_id FROM events WHERE kind = 'user-prompt' ORDER BY sequence").pluck().all();
      expect(prompts).toEqual(["before", "again"]);
    } finally {
      raw.close();
    }
  });

  it("records nothing for an event accepted while started that runs after a stop", async () => {
    const root = await temporary("rerail-start-lane-");
    const databasePath = join(root, "rerail.sqlite");
    const checkout = gitRepository(join(root, "lane"));
    startTestRepository(checkout, databasePath);
    const publish = Promise.withResolvers<void>();
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath, workspaceRoot: checkout,
      embedder: testEmbedder, autostart: false, startGate: true,
      // Holds the session start inside its lane, so the next event queues behind it.
      beforeSessionPublish: () => publish.promise,
    });
    const session = { host: "omp" as const, sessionId: "lane", cwd: checkout };
    try {
      const start = runtime.ingest({ kind: "session-start", eventId: "start", session });
      const queued = runtime.ingest({ kind: "user-prompt", eventId: "queued", sessionId: "lane", text: "accepted while started" });
      stopTestRepository(checkout, databasePath);
      publish.resolve();
      await start;
      expect(await queued).toEqual([]);
    } finally {
      await runtime.dispose();
    }
    const raw = new Database(databasePath, { readonly: true });
    try {
      expect(raw.prepare("SELECT event_id FROM events WHERE kind = 'user-prompt'").pluck().all()).toEqual([]);
    } finally {
      raw.close();
    }
  });

  it("still ends a session that attached while started when it ends after a stop, recording no event", async () => {
    const root = await temporary("rerail-start-end-");
    const databasePath = join(root, "rerail.sqlite");
    const checkout = gitRepository(join(root, "ending"));
    startTestRepository(checkout, databasePath);
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath, workspaceRoot: checkout,
      embedder: testEmbedder, autostart: false, startGate: true,
    });
    const session = { host: "omp" as const, sessionId: "ending", cwd: checkout };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      stopTestRepository(checkout, databasePath);
      expect(await runtime.ingest({ kind: "session-end", eventId: "end", sessionId: "ending" })).toEqual([]);
      const raw = new Database(databasePath, { readonly: true });
      try {
        // Closed now, not at dispose: its code-rule bridge and polling are released while the runtime lives on.
        expect(raw.prepare("SELECT ended_at FROM sessions WHERE session_id = 'ending'").pluck().get()).not.toBeNull();
        expect(raw.prepare("SELECT event_id FROM events WHERE event_id = 'end'").pluck().all()).toEqual([]);
      } finally {
        raw.close();
      }
    } finally {
      await runtime.dispose();
    }
  });

  it("reads whether a repository is set up apart from its start state", async () => {
    const root = await temporary("rerail-set-up-");
    const checkout = gitRepository(join(root, "landing-page"));
    const databasePath = join(root, "rerail.sqlite");
    expect(workspaceSetUp(checkout, databasePath)).toBe(false);
    expect(existsSync(databasePath)).toBe(false);
    await startRerail(checkout, recorder(), answered(databasePath, "pick-myself"));
    stopRerail(checkout, recorder(), { databasePath });
    expect(workspaceStartState(checkout, databasePath)).toBe("stopped");
    expect(workspaceSetUp(checkout, databasePath)).toBe(true);
  });

  it("records a stop in a Git checkout Rerail never started in, so the off note goes quiet there, naming the command for the lane", async () => {
    const root = await temporary("rerail-stop-never-");
    const checkout = gitRepository(join(root, "landing-page"));
    const databasePath = join(root, "rerail.sqlite");
    expect(workspaceNeverStarted(repositoryIdentityLocation(checkout), databasePath)).toBe(true);
    const io = recorder("terminal");
    expect(stopRerail(checkout, io, { databasePath })).toBe("stopped");
    expect(io.lines).toEqual(["○ Rerail stays off in landing-page and won't mention it again. Start it with rerail start."]);
    expect(workspaceNeverStarted(repositoryIdentityLocation(checkout), databasePath)).toBe(false);
    expect(workspaceStartState(checkout, databasePath)).toBe("stopped");
    expect(workspaceSetUp(checkout, databasePath)).toBe(false);
    expect(recordedCheckouts(databasePath)).toEqual([{ started: 0, accepted: 1 }]);

    // Codex's `$rerail-stop` runs it too: its reply names Codex's sigil, and a stop again is an ordinary one.
    const other = gitRepository(join(root, "export-api"));
    const codex = recorder("agent");
    stopRerail(other, codex, { databasePath, session: { host: "codex", sessionId: "t1" } });
    expect(codex.lines).toEqual(["○ Rerail stays off in export-api and won't mention it again. Start it with $rerail-start."]);
    const again = recorder("terminal");
    stopRerail(checkout, again, { databasePath });
    expect(again.lines.join("\n")).toMatch(/^○ Rerail is stopped in landing-page\. No rules run here, and nothing is logged\.\n/);
  });

  it("takes a coding agent's stop in a second clone of a repository a person stopped in another, so the note goes quiet there too", async () => {
    const root = await temporary("rerail-stop-clone-");
    const databasePath = join(root, "rerail.sqlite");
    const first = gitRepository(join(root, "a", "app"), "https://github.com/acme/app.git");
    const second = gitRepository(join(root, "b", "app"), "https://github.com/acme/app.git");
    stopRerail(first, recorder("terminal"), { databasePath });
    expect(workspaceNeverStarted(repositoryIdentityLocation(second), databasePath)).toBe(true);

    // Codex runs `$rerail-stop` there: the agent marker makes it an automatic recording, by the remote alone. A stop of
    // the whole repository is refused while the checkout is still never-started, and stops nothing there.
    vi.stubEnv("CODEX_THREAD_ID", "t1");
    expect(() => stopRerail(second, recorder("agent"), { databasePath, repository: true, session: { host: "codex", sessionId: "t1" } }))
      .toThrow(/until a person accepts it/);
    expect(workspaceNeverStarted(repositoryIdentityLocation(second), databasePath)).toBe(true);

    // A stop of the checkout alone is taken.
    const codex = recorder("agent");
    stopRerail(second, codex, { databasePath, session: { host: "codex", sessionId: "t1" } });
    expect(codex.lines).toEqual(["○ Rerail stays off in app and won't mention it again. Start it with $rerail-start."]);
    expect(workspaceNeverStarted(repositoryIdentityLocation(second), databasePath)).toBe(false);
    // The agent's stop accepted nothing into the repository.
    expect(recordedCheckouts(databasePath)).toEqual(expect.arrayContaining([{ started: 0, accepted: 1 }, { started: 0, accepted: 0 }]));
  });

  it("tells nothing, and throws nothing, where the database opens but its start tables cannot be read", async () => {
    const root = await temporary("rerail-never-unreadable-");
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(gitRepository(join(root, "started")), databasePath);
    const fresh = gitRepository(join(root, "fresh"));
    // The file keeps Rerail's schema stamp, so it opens, and the query a check makes then fails.
    const raw = new Database(databasePath);
    raw.exec("ALTER TABLE checkouts RENAME COLUMN checkout_path TO moved_path");
    raw.close();
    expect(workspaceNeverStarted(repositoryIdentityLocation(fresh), databasePath)).toBe(false);
    // Undefined, apart from none: set-up then claims neither that Rerail is on nowhere nor where it is.
    expect(startedRepositories(databasePath)).toBeUndefined();
  });

  it("records nothing where it says there is nothing to stop: a folder outside Git, or the home folder", async () => {
    const root = await temporary("rerail-stop-nowhere-");
    const databasePath = join(root, "rerail.sqlite");
    const plain = join(root, "notes");
    mkdirSync(plain);
    const io = recorder("terminal");
    expect(stopRerail(plain, io, { databasePath })).toBe("stopped");
    expect(io.lines).toEqual(["○ Rerail has not been started in notes, so there is nothing to stop. Start it with rerail start."]);
    expect(recordedCheckouts(databasePath)).toEqual([]);

    // A home folder kept in Git (dotfiles) is still no repository Rerail starts in.
    const home = gitRepository(join(root, "me"));
    stubUserHome(home);
    const atHome = recorder("terminal");
    stopRerail(home, atHome, { databasePath });
    expect(atHome.lines).toEqual(["○ Rerail has not been started in me, so there is nothing to stop. Start it with rerail start."]);
    expect(recordedCheckouts(databasePath)).toEqual([]);
  });

  it("starts a checkout whose never-started stop was recorded, setting its repository up first", async () => {
    const root = await temporary("rerail-stop-then-start-");
    const checkout = gitRepository(join(root, "landing-page"));
    const databasePath = join(root, "rerail.sqlite");
    stopRerail(checkout, recorder("terminal"), { databasePath });
    expect(await startRerail(checkout, recorder(), answered(databasePath, "pick-myself"))).toMatchObject({ setUpRan: true, previous: "stopped" });
    expect(workspaceStartState(checkout, databasePath)).toBe("started");
    expect(isRerailStarted(checkout, databasePath)).toBe(true);
  });

  it("names a worktree whose main checkout was deleted by its own folder, as Git no longer names its repository", async () => {
    const root = await temporary("rerail-stop-gone-");
    const main = gitRepository(join(root, "landing-page"));
    const worktree = join(root, "export-api");
    git(main, "worktree", "add", "-q", "-b", "export-api", worktree);
    await removeFolder(main);
    const io = recorder("terminal");
    expect(stopRerail(worktree, io, { databasePath: join(root, "rerail.sqlite") })).toBe("stopped");
    expect(io.lines).toEqual(["○ Rerail has not been started in export-api, so there is nothing to stop. Start it with rerail start."]);
  });

  it("names the rules that steered the coding agent's session, each once, in the order they first steered", async () => {
    const root = await temporary("rerail-stop-steered-");
    const checkout = gitRepository(join(root, "acme-web"));
    const databasePath = join(root, "rerail.sqlite");
    await startRerail(checkout, recorder(), answered(databasePath, "pick-myself"));
    const store = new SqliteSessionStore(databasePath);
    const session = { host: "claude-code" as const, sessionId: "s1", cwd: checkout };
    const stopped = (options: Parameters<typeof stopRerail>[2]): string => {
      const io = recorder();
      stopRerail(checkout, io, { databasePath, ...options });
      return io.lines.join("\n");
    };
    const HEAD = "○ Rerail is stopped in acme-web. No rules run here, and nothing is logged.";
    const DAEMON = `  ${DAEMON_KEEPS_RUNNING}`;
    try {
      store.openSession(session);
      expect(stopped({ session })).toBe([
        HEAD, "  Start it again with /rerail-start.", DAEMON, "",
        "  To turn off only one rule instead, say “turn that rule off”.",
      ].join("\n"));

      store.recordSteer(session, "r1", ["ts:no-any"]);
      store.recordSteer(session, "r2", ["ts:no-any"]);
      expect(stopped({ session })).toBe([
        HEAD, "  Start it again with /rerail-start.", DAEMON, "",
        "  Rerail steered this session on one rule, ts:no-any.",
        "  To turn off only that rule, say “turn that rule off”.",
      ].join("\n"));

      store.recordSteer(session, "r3", ["acme:no-print", "ts:no-any", "ts:no-unused"]);
      expect(stopped({ session })).toBe([
        HEAD, "  Start it again with /rerail-start.", DAEMON, "",
        "  Rerail steered this session on ts:no-any, acme:no-print and ts:no-unused.",
        "  To turn off only one rule instead, say “turn that rule off”.",
      ].join("\n"));

      // A receipt whose stored text is no JSON names no rule: one byte changed, as a damaged file leaves it.
      store.recordSteer(session, "r4", ["acme:no-eval"]);
      const database = new Database(databasePath);
      database.prepare("UPDATE events SET payload_json = replace(payload_json, '\"ruleIds\":[', '\"ruleIds\":{') WHERE event_id = 'steering-delivered:r4'").run();
      database.close();
      const named: string[] = [];
      const log = { write: (line: string) => named.push(line) > 0 };
      expect(stopped({ session, log })).toBe([
        HEAD, "  Start it again with /rerail-start.", DAEMON, "",
        "  Rerail steered this session on ts:no-any, acme:no-print and ts:no-unused.",
        "  To turn off only one rule instead, say “turn that rule off”.",
      ].join("\n"));
      stopped({ session, log });
      expect(named.filter(line => line.includes("event steering-delivered:r4 of session s1"))).toHaveLength(1);

      // The same id under another coding agent is not this session; Codex names its own commands with `$`.
      expect(stopped({ session: { host: "codex", sessionId: "s1" } })).toBe([
        HEAD, "  Start it again with $rerail-start.", DAEMON, "",
        "  To turn off only one rule instead, say “turn that rule off”.",
      ].join("\n"));
    } finally {
      store.close();
    }
  });

  it("says the daemon keeps running for other checkouts and names rerail daemon stop, at a terminal and to a coding agent", async () => {
    const root = await temporary("rerail-stop-daemon-");
    const checkout = gitRepository(join(root, "acme-web"));
    const databasePath = join(root, "rerail.sqlite");
    await startRerail(checkout, recorder(), answered(databasePath, "pick-myself"));
    for (const lane of ["terminal", "agent"] as const) {
      const io = recorder(lane);
      stopRerail(checkout, io, { databasePath });
      expect(io.lines.join("\n")).toContain("rerail daemon stop");
    }
    // Stopping a checkout changes only its start state; the daemon is the person's to stop.
    expect(workspaceStartState(checkout, databasePath)).toBe("stopped");
  });

  it("reads a database whose creator has not committed its schema yet as stopped, without failing", async () => {
    const root = await temporary("rerail-creating-");
    const checkout = gitRepository(join(root, "acme-web"));
    const databasePath = join(root, "rerail.sqlite");
    // A creator that has made the file and holds the write lock while its schema transaction is still open.
    const creator = new Database(databasePath);
    try {
      creator.pragma("journal_mode = WAL");
      creator.exec("BEGIN IMMEDIATE");
      creator.exec("CREATE TABLE pending (id INTEGER)");
      expect({
        state: workspaceStartState(checkout, databasePath),
        started: isRerailStarted(checkout, databasePath),
        setUp: workspaceSetUp(checkout, databasePath),
        statusLine: readOnlyStartState(checkout, databasePath),
        note: sessionNoteRules(checkout, databasePath),
      }).toStrictEqual({ state: "stopped", started: false, setUp: false, statusLine: undefined, note: { setUp: false } });
      creator.exec("COMMIT");
    } finally {
      creator.close();
    }
  });

  it("readWorkspaceStatus resolves location, state, checkout and acceptance in a single lookup", async () => {
    const root = await temporary("rerail-status-read-");
    const repo = gitRepository(join(root, "unrecorded"));
    const databasePath = join(root, "rerail.sqlite");
    const db = openRerailDatabase(databasePath);
    db.$client.close();

    const before = gitStartCounts();
    const status = readWorkspaceStatus(repo, databasePath);
    const after = gitStartCounts();
    expect(status).toMatchObject({ state: "stopped", checkout: undefined, unaccepted: false, location: { git: true, main: true, workspaceRoot: repo } });
    expect({
      total: after.total - before.total,
      blocking: after.blocking - before.blocking,
      nonBlocking: after.nonBlocking - before.nonBlocking,
      locateCheckout: (after.byQuestion["locate-checkout"]?.total ?? 0) - (before.byQuestion["locate-checkout"]?.total ?? 0),
      readRemote: (after.byQuestion["read-remote"]?.total ?? 0) - (before.byQuestion["read-remote"]?.total ?? 0),
    }).toEqual({
      total: 3,
      blocking: 3,
      nonBlocking: 0,
      locateCheckout: 1,
      readRemote: 2,
    });
  });
});

describe.runIf(process.platform === "win32")("On Windows, a folder outside Git that Rerail 0.1.4 stopped under the spelling it was reached by", () => {
  const letters: string[] = [];
  afterEach(async () => {
    await closeNativeTestDaemons();
    for (const letter of letters.splice(0)) execFileSync("subst", [letter, "/d"], { stdio: "ignore" });
  });

  /**
   * `folder` reached through a free drive letter mapped to its parent, as a mapped drive reaches it; the letter goes after
   * the test. Vitest runs test files at once and every file shares the user's drive letters, so this file takes only
   * U to W (the status line's earlier-spelling test takes X to Z, and the registry's tests count on Q being free), and
   * the next one where `subst` refuses a letter.
   */
  function throughLetter(folder: string): string {
    for (const name of "UVW") {
      const letter = `${name}:`;
      if (existsSync(`${letter}\\`)) continue;
      try {
        execFileSync("subst", [letter, dirname(folder)], { stdio: "ignore" });
      } catch {
        continue; // Taken since the check above: the next one.
      }
      letters.push(letter);
      return `${letter}\\${basename(folder)}`;
    }
    throw new Error("no free drive letter from U to W");
  }

  /** `folder` as VS Code or a typed `cd` can spell it: the drive letter and the folder's own name in lower case. */
  function inLowerCase(folder: string): string {
    return join(dirname(folder).replace(/^[A-Z]:/u, drive => drive.toLowerCase()), basename(folder).toLowerCase());
  }

  /**
   * A set-up, started repository of one folder outside Git, stored as `…\share\Stopped` and reached as `spell` spells
   * it, holding the checkout row Rerail 0.1.4's store writes when `rerail stop` runs there: keyed by the JS realpath of
   * the folder as spelt, which keeps that spelling, and stopped. With `recordedHere` this build recorded the folder
   * before 0.1.4 stopped it (a session there), so its own row under the stored spelling is there too, following the
   * repository.
   */
  async function stoppedBy014(spell: (folder: string) => string, recordedHere: boolean, inDatabase = "") {
    const root = await temporary("rerail-start-earlier-");
    const databasePath = inDatabase === "" ? join(root, "home", "rerail.sqlite") : inDatabase;
    const stored = join(realpathSync.native(root), "share", "Stopped");
    mkdirSync(stored, { recursive: true });
    const spelled = spell(stored);
    expect(repositoryIdentityLocation(spelled).git).toBe(false);
    const earlierKey = realpathSync(spelled);
    expect(earlierKey).not.toBe(stored);
    const database = openRerailDatabase(databasePath);
    try {
      const { repositoryKey, cloneId } = recordCheckout(database, spelled, "person");
      database.$client.prepare("UPDATE repositories SET started = 1, configured_at = 1 WHERE repository_key = ?").run(repositoryKey);
      if (!recordedHere) database.$client.prepare("DELETE FROM checkouts WHERE checkout_path = ?").run(stored);
      database.$client.prepare("INSERT INTO checkouts (checkout_path, repository_key, clone_id, started, created_at, last_seen_at, accepted) VALUES (?, ?, ?, 0, 1, 1, 1)")
        .run(earlierKey, repositoryKey, cloneId);
    } finally {
      database.$client.close();
    }
    return { databasePath, stored, spelled, earlierKey };
  }

  /** What each start check reads in `workspace`: the hook's without a daemon and `rerail status`'s, the daemon's, and a runtime's on each event. */
  function startChecks(workspace: string, databasePath: string): Record<"hook" | "daemon" | "runtime", string> {
    const database = openRerailDatabase(databasePath, { readonly: true });
    const watch = new RepositoryStartWatch(databasePath, workspace);
    try {
      return { hook: workspaceStartState(workspace, databasePath), daemon: startStateReader(database)(workspace), runtime: watch.started() ? "started" : "stopped" };
    } finally {
      watch.close();
      database.$client.close();
    }
  }

  function checkoutRows(databasePath: string): unknown[] {
    const database = openRerailDatabase(databasePath, { readonly: true });
    try {
      return database.$client.prepare("SELECT checkout_path AS path, started FROM checkouts ORDER BY checkout_path").all();
    } finally {
      database.$client.close();
    }
  }

  const STOPPED = { hook: "stopped", daemon: "stopped", runtime: "stopped" };

  it.each([
    ["through a mapped drive letter", throughLetter, false],
    ["through a mapped drive letter, stopped by 0.1.4 after this build recorded the folder", throughLetter, true],
    ["in another letter case", inLowerCase, false],
    ["in another letter case, stopped by 0.1.4 after this build recorded the folder", inLowerCase, true],
  ] as const)("reads the stop in every start check %s, and records nothing by reading", async (_case, spell, recordedHere) => {
    const { databasePath, spelled } = await stoppedBy014(spell, recordedHere);
    const rows = checkoutRows(databasePath);
    expect(startChecks(spelled, databasePath)).toEqual(STOPPED);
    expect(checkoutRows(databasePath)).toEqual(rows);
  });

  it("reads the stop in a hook's start check that a daemon answers, so the hook tells the coding agent nothing", async () => {
    const { spelled } = await stoppedBy014(throughLetter, false, defaultRerailDatabasePath());
    await startNativeTestDaemon(dirname(spelled));
    expect(await hookRerailStarted("claude-code", spelled)).toBe(false);
  });

  it("lets a start or stop made with this build decide there from then on, saved under the stored spelling, whatever 0.1.4 saves later", async () => {
    const { databasePath, stored, spelled, earlierKey } = await stoppedBy014(throughLetter, false);
    const start = recorder("terminal");
    expect((await startRerail(spelled, start, started(databasePath))).previous).toBe("stopped");
    expect(checkoutRows(databasePath)).toEqual([{ path: stored, started: 1 }, { path: earlierKey, started: 0 }]);
    expect(startChecks(spelled, databasePath)).toEqual({ hook: "started", daemon: "started", runtime: "started" });

    expect(stopRerail(spelled, recorder("terminal"), { databasePath })).toBe("started");
    const database = openRerailDatabase(databasePath);
    try {
      // 0.1.4 starts the folder again, on its own row.
      database.$client.prepare("UPDATE checkouts SET started = 1 WHERE checkout_path = ?").run(earlierKey);
    } finally {
      database.$client.close();
    }
    expect(checkoutRows(databasePath)).toEqual([{ path: stored, started: 0 }, { path: earlierKey, started: 1 }]);
    expect(startChecks(spelled, databasePath)).toEqual(STOPPED);
  });

  it("reads a stop 0.1.4 saved under the folder's spelling for another repository as not this folder's", async () => {
    const { databasePath, spelled, earlierKey } = await stoppedBy014(throughLetter, false);
    const database = openRerailDatabase(databasePath);
    try {
      // The letter reached another clone when 0.1.4 stopped it there, so 0.1.4's row under it names that repository.
      database.$client.prepare("INSERT INTO repositories (repository_key, display_name, started, configured_at, created_at, updated_at) VALUES (?, ?, 1, 1, 1, 1)")
        .run("clone:another", "Another");
      database.$client.prepare("UPDATE checkouts SET repository_key = ?, clone_id = ? WHERE checkout_path = ?").run("clone:another", "another", earlierKey);
    } finally {
      database.$client.close();
    }
    expect(startChecks(spelled, databasePath)).toEqual({ hook: "started", daemon: "started", runtime: "started" });
  });
});
