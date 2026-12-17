/** What `rerail status` says of the folder it runs in. */
import { spawnSync, type SpawnSyncReturns } from "node:child_process";
import {
  chmodSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, renameSync, rmSync, symlinkSync, writeFileSync,
} from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { pathToFileURL } from "node:url";
import Database from "better-sqlite3";
import { afterAll, describe, expect, it, type TestContext, vi } from "vitest";
import { stubUserHome } from "../../support/user-home.js";
import { damageTable, putBackDamagedTable } from "../../support/engine/damaged-page.js";
import { closeNativeTestDaemons, startNativeTestDaemon } from "../../support/native-daemon.js";
import { DATABASE_RECOVERY_ADVICE, LOCKS_DIR, openRerailDatabase, PACKAGE_ROOT, RERAIL_DATABASE_FILE, repositoryIdentityLocation } from "../../../src/engine/index.js";
import { collectSupportBundle } from "../../../src/cli/support-bundle.js";
import { addRemote, workspaceStartState } from "../../../src/runtime/index.js";
import { holdHomeAsDaemon } from "../../support/processes/home-lock.js";
import { registerHarnesses } from "../../../src/setup/index.js";
import { symlinkOrSkip } from "../../support/platform/links.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../support/repository-rules.js";
import { startTestRepository } from "../../support/started-repository.js";

// By its file URL: the run starts outside the package, where a bare `tsx` does not resolve.
const TSX = pathToFileURL(createRequire(import.meta.url).resolve("tsx")).href;

/** The folder under the user's home whose presence makes each coding agent found on this computer. */
const AGENT_FOLDERS = { "claude-code": ".claude", codex: ".codex", cursor: ".cursor", omp: join(".omp", "agent"), pi: join(".pi", "agent") } as const;
type Agent = keyof typeof AGENT_FOLDERS;

/** `rerail status` from the source in `cwd`, with `env` over this process's environment and no daemon started. */
function status(cwd: string, env: NodeJS.ProcessEnv): SpawnSyncReturns<string> {
  return spawnSync(process.execPath, ["--import", TSX, join(PACKAGE_ROOT, "src/cli/cli.ts"), "--rerail-managed-child", "status"], {
    cwd,
    encoding: "utf8",
    env: { ...process.env, ...env, RERAIL_AUTOSTART: "0" },
    // The test's own timeout cannot end a synchronous spawn, so a hung child is ended here, before it.
    timeout: 50_000,
  });
}

function runningDaemon(path: string, damageObserved: boolean) {
  vi.doMock("../../../src/runtime/daemon-control.js", async importOriginal => ({
    ...await importOriginal<Record<string, unknown>>(),
    lookupDaemon: async () => ({
      status: "running", state: { version: "test", pid: 123, url: "http://127.0.0.1:1/" },
      health: { ui: "bundled", database: { path, exists: true, damageObserved }, healthy: true, native: { ok: true, kernelVersion: "test" }, model: { ok: true, message: "ok" } },
    }),
  }));
}

describe("rerail status", () => {
  const home = mkdtempSync(join(tmpdir(), "rerail-status-home-"));
  // A folder outside every Git repository, as its real path: the message names `process.cwd()`.
  const folder = realpathSync(mkdtempSync(join(tmpdir(), "rerail-status-folder-")));
  const users: string[] = [];

  afterAll(() => {
    for (const directory of [home, folder, ...users]) removeFolderSync(directory);
  });

  it("outside a Git repository, says Rerail works in one and how to start it in one from here", () => {
    // A database makes the install read as set up, so status goes on to the folder instead of saying it is not installed.
    writeFileSync(join(home, RERAIL_DATABASE_FILE), "");
    expect(spawnSync("git", ["-C", folder, "rev-parse", "--git-dir"]).status).not.toBe(0);

    const run = status(folder, { RERAIL_HOME: home, HOME: home });

    expect(run.stdout.split("\n")[0], run.stderr).toBe(
      `No Git repository here (${folder}). Rerail works in a Git repository: run rerail status inside one, or start Rerail in one with rerail start --repo <folder>.`,
    );
  }, 60_000);

  /** Each state a started clone's id file was put in, and why Rerail refuses it; null where the file is removed. */
  const STATES: ReadonlyArray<readonly [string, (path: string, context: TestContext) => void, string | null]> = [
    ["emptied", path => { writeFileSync(path, ""); }, "malformed Rerail repository identity at <file>"],
    ["given a second line", path => { writeFileSync(path, `${readFileSync(path, "utf8").trim()}\nsecond\n`); }, "malformed Rerail repository identity at <file>"],
    ["cut to 20 characters", path => { writeFileSync(path, readFileSync(path, "utf8").slice(0, 20)); }, "malformed Rerail repository identity at <file>"],
    ["made not readable", (path, context) => {
      if (process.platform === "win32" || process.getuid?.() === 0) context.skip();
      chmodSync(path, 0o000);
    }, "Rerail repository identity at <file> cannot be read: permission denied"],
    ["replaced by a folder", path => { rmSync(path); mkdirSync(path); }, "Rerail repository identity at <file> is not a regular file"],
    ["replaced by a link", (path, context) => {
      writeFileSync(`${path}.elsewhere`, readFileSync(path));
      rmSync(path);
      symlinkOrSkip(context, `${path}.elsewhere`, path);
    }, "Rerail repository identity at <file> is not a regular file"],
    ["removed", path => { rmSync(path); }, null],
  ];

  it.for(STATES)("in a started clone not set up whose id file is %s, says Rerail is on there as recorded, not set up, and names the file, why and the id it was recorded with, never that it is stopped; a removed file reads as before", { timeout: 60_000 }, ([, damage, refusal], context) => {
    const own = mkdtempSync(join(tmpdir(), "rerail-status-id-home-"));
    const clone = realpathSync(mkdtempSync(join(tmpdir(), "rerail-status-id-clone-")));
    let identityPath = join(clone, ".git", "rerail-repository-id");
    try {
      const git = (...args: string[]) => spawnSync("git", ["-c", "user.name=t", "-c", "user.email=t@t", ...args], { cwd: clone });
      git("init", "-q", "-b", "main");
      git("commit", "-q", "--allow-empty", "-m", "first");
      startTestRepository(clone, join(own, RERAIL_DATABASE_FILE));
      identityPath = repositoryIdentityLocation(clone).identityPath;
      const cloneId = readFileSync(identityPath, "utf8").trim();
      damage(identityPath, context);

      const run = status(clone, { RERAIL_HOME: own, HOME: own });

      const name = basename(clone);
      expect(run.stdout.split("\n").slice(0, refusal === null ? 1 : 2), run.stderr).toEqual(refusal === null
        ? [`Rerail is stopped in ${name}. Start it with rerail start.`]
        : [
          `Rerail is on in ${name}, which is not set up yet, as recorded for this checkout.`,
          `Rerail cannot read this clone's id: ${refusal.replace("<file>", identityPath)}. Until that file holds the clone's id again, a session started here is neither checked nor recorded. This checkout was recorded with the id ${cloneId}.`,
        ]);
    } finally {
      if (lstatSync(identityPath, { throwIfNoEntry: false })?.isFile() === true) chmodSync(identityPath, 0o600);
      for (const directory of [own, clone]) removeFolderSync(directory);
    }
  });

  // #1393: status used to fail with SQLite's bare busy error while the daemon upgraded. Here the test's process stands
  // in for that daemon: it holds the home and the write lock, with the last step unrecorded.
  it("while the daemon upgrades the database in its start, says so, and that it cannot tell yet whether Rerail is on", { timeout: 60_000 }, () => {
    const own = mkdtempSync(join(tmpdir(), "rerail-status-upgrade-home-"));
    const clone = realpathSync(mkdtempSync(join(tmpdir(), "rerail-status-upgrade-clone-")));
    const databasePath = join(own, RERAIL_DATABASE_FILE);
    let releaseHome = (): void => undefined;
    let holder: Database.Database | undefined;
    try {
      const git = (...args: string[]) => spawnSync("git", ["-c", "user.name=t", "-c", "user.email=t@t", ...args], { cwd: clone });
      git("init", "-q", "-b", "main");
      startTestRepository(clone, databasePath);
      holder = new Database(databasePath);
      // The last step this build ran, unrecorded again: the file needs it, as one an older Rerail wrote does.
      const step = holder.prepare("SELECT id FROM schema_migrations ORDER BY rowid DESC LIMIT 1").pluck().get() as string;
      holder.prepare("DELETE FROM schema_migrations WHERE id = ?").run(step);
      holder.exec("BEGIN IMMEDIATE");
      releaseHome = holdHomeAsDaemon(own);
      writeFileSync(join(own, LOCKS_DIR, "daemon.json"), JSON.stringify({ pid: process.pid, starting: true }));
      writeFileSync(`${databasePath}.upgrading`, JSON.stringify({ pid: process.pid, since: Date.now() - 125_000, what: `this Rerail's schema steps (${step})` }));

      const run = status(clone, { RERAIL_HOME: own, HOME: own });
      // The child takes a few seconds to start, so the time so far is past the 2 min 5 s recorded.
      const stdout = run.stdout.replaceAll(/\(2 min \d+ s so far/gu, "(2 min N s so far");

      expect(stdout, run.stderr).toContain(
        `Rerail in ${basename(clone)}: unknown until the database upgrade finishes. Run rerail status again then.\n`,
      );
      expect(stdout).toContain(
        `Rerail daemon (pid ${process.pid}): starting, upgrading the database (2 min N s so far; this can take minutes). `
          + "Hook events are kept until it's ready. See ",
      );
      expect(run.stderr).not.toContain("BEGIN IMMEDIATE");
      expect(run.status).toBe(4);
    } finally {
      holder?.exec("ROLLBACK");
      holder?.close();
      releaseHome();
      for (const directory of [own, clone]) removeFolderSync(directory);
    }
  });

  it.each([
    { source: "daemon health", daemon: "running", exit: 5 },
    { source: "checkout read", daemon: "running", exit: 5 },
    { source: "checkout read", daemon: "stopped", exit: 3 },
    { source: "outbox read", daemon: "running", exit: 5 },
  ])("names the damaged file reported by $source with the daemon $daemon and exits $exit", async ({ source, daemon, exit }) => {
    const own = mkdtempSync(join(tmpdir(), "rerail-status-damaged-"));
    users.push(own);
    const path = join(own, source === "daemon health" ? "daemon.sqlite" : RERAIL_DATABASE_FILE);
    if (daemon === "running") runningDaemon(path, source === "daemon health");
    damageLocalRead(source, own, path);
    const { lines, code } = await commandHere(own);
    expect(lines.some(line => line.startsWith("The Rerail daemon is not running"))).toBe(daemon === "stopped");
    if (source === "checkout read") expect(lines[0]).toContain(`Rerail in ${basename(folder)}: unknown`);
    if (source === "outbox read") expect(lines).toContain("Remote sink: status unreadable (database disk image is malformed)");
    expect(lines).toContain(`SQLite reported damage in ${path}. Hook events may not be recorded. ${DATABASE_RECOVERY_ADVICE}`);
    expect(code).toBe(exit);
  });

  function damageLocalRead(source: string, own: string, path: string) {
    if (source === "checkout read") {
      writeFileSync(path, "");
      vi.doMock("../../../src/runtime/repository-start.js", async importOriginal => ({
        ...await importOriginal<Record<string, unknown>>(),
        workspaceStartState() { throw new Database.SqliteError("database disk image is malformed", "SQLITE_CORRUPT"); },
      }));
    }
    if (source === "outbox read") {
      addRemote({ url: "https://example.com", token: "test-token", content: false }, own);
      openRerailDatabase(path).$client.close();
      damageTable(path, "events");
    }
  }

  it("names the scan request a hook upgrade left out in later status and the scrubbed support bundle", async () => {
    const own = realpathSync(mkdtempSync(join(tmpdir(), "rerail-upgrade-")));
    users.push(own);
    const databasePath = join(own, RERAIL_DATABASE_FILE);
    const { $client } = openRerailDatabase(databasePath);
    try {
      $client.exec(`PRAGMA ignore_check_constraints = ON;
        INSERT INTO audit_requests (id, session_id, workspace_root, scope, mode, paths_json, status, created_at, audit_ids_json)
        VALUES ('request-1', 's0', '/w', 'repository', 'log', '[]', 'completed', 1, '["a1","a2');
        DELETE FROM schema_migrations WHERE id = 'audits-origin'`);
    } finally {
      $client.close();
    }
    const notice = "scan request request-1 of session s0";
    const omissions = (lines: readonly string[]) => lines.filter(text => text.includes("request-1"));
    // Session start reads and closes the database before either command runs.
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    try {
      workspaceStartState(folder, databasePath);
      expect(omissions(stderr.mock.calls.map(([chunk]) => String(chunk)))).toEqual([expect.stringContaining(notice)]);
    } finally {
      stderr.mockRestore();
    }
    // A fresh scan would now find nothing. The upgrade still left these audits in history.
    const repaired = new Database(databasePath);
    try {
      repaired.exec(`UPDATE audit_requests SET audit_ids_json = '["a1","a2"]' WHERE id = 'request-1'`);
    } finally {
      repaired.close();
    }
    const { lines } = await commandHere(own);
    const { bundle } = await collectSupportBundle({ repo: folder, home: own, databasePath, sessionId: undefined, packageVersion: "test", packageRoot: PACKAGE_ROOT });
    expect(omissions(lines)).toEqual([expect.stringContaining(notice)]);
    expect(omissions(lines)[0]).toContain(`rerail: ${databasePath}: `);
    const problems = omissions(bundle.problems);
    expect(problems).toEqual([expect.stringContaining(notice)]);
    expect(problems[0]).toContain(`rerail: ${join("<rerail-home>", RERAIL_DATABASE_FILE)}: `);
    expect(problems[0]).not.toContain(own);
  });

  it("reset clears upgrade notices only for the history it removes", async () => {
    const own = realpathSync(mkdtempSync(join(tmpdir(), "rerail-notices-")));
    users.push(own);
    const path = join(own, RERAIL_DATABASE_FILE);
    const here = setUpTestRepository(folder, {}, path);
    const other = setUpTestRepository(own, {}, path);
    const db = new Database(path);
    try {
      db.pragma("ignore_check_constraints = ON");
      db.prepare(`INSERT INTO sessions (session_id, host, cwd, repository_id, started_at)
        VALUES ('a', 'codex', ?, ?, 1), ('b', 'codex', ?, ?, 1)`).run(folder, here, own, other);
      // These audits predate the trigger that fills the history tables on insert.
      db.exec(`DROP TRIGGER audits_history_insert;
        INSERT INTO audits (audit_id, session_id, workspace_root, scope, mode, revision, rule_provenance_json,
          paths_json, started_at, status, violations_json, failures_json)
        SELECT 'audit-' || session_id, session_id, cwd, 'repository', 'log', 1, '[]', '[]', 1, 'completed', '[', '[]' FROM sessions;
        INSERT INTO audit_requests (id, session_id, workspace_root, scope, mode, paths_json, status, created_at, audit_ids_json)
        SELECT 'request-' || session_id, session_id, cwd, 'repository', 'log', '[]', 'completed', 1, '[' FROM sessions;
        DELETE FROM schema_migrations WHERE id IN ('audit-history-derived-tables', 'audits-origin')`);
    } finally {
      db.close();
    }
    workspaceStartState(folder, path);
    const notices = async () => (await commandHere(own)).lines.filter(line => line.includes(`rerail: ${path}: `));
    expect(await notices()).toHaveLength(4);
    expect((await commandHere(own, ["reset"])).code).toBe(0);
    expect(await notices()).toEqual([
      expect.stringContaining("violations of audit audit-b:"),
      expect.stringContaining("scan request request-b of session b:"),
    ]);
  });

  it.each(["events", "sessions"])("session reports %s damage instead of saying the daemon is stopped", async table => {
    const own = realpathSync(mkdtempSync(join(tmpdir(), "rerail-session-")));
    users.push(own);
    vi.stubEnv("RERAIL_HOME", own);
    const path = join(own, RERAIL_DATABASE_FILE);
    try {
      const id = setUpTestRepository(folder, {}, path);
      const database = new Database(path);
      try {
        database.prepare("INSERT INTO sessions (session_id, host, cwd, repository_id, started_at) VALUES ('s', 'codex', ?, ?, 1)").run(folder, id);
        database.exec("INSERT INTO events (session_id, event_id, kind, observed_at, payload_json) VALUES ('s', 'p', 'user-prompt', 1, '{}')");
      } finally {
        database.close();
      }
      await startNativeTestDaemon(folder);
      await putBackDamagedTable(path, table);
      const { lines } = await commandHere(own, ["session", "codex", "s"]);
      expect(lines.slice(0, 2)).toEqual([`SQLite reported damage in ${path}`, `  ${DATABASE_RECOVERY_ADVICE}`]);
    } finally {
      await closeNativeTestDaemons();
      vi.unstubAllEnvs();
    }
  });

  // The recovery advice stops the daemon, and the damage stays recorded until a daemon start finds the file sound.
  it("session with no daemon running says so and how to start it, then names the damage still recorded", async () => {
    const own = realpathSync(mkdtempSync(join(tmpdir(), "rerail-session-stopped-")));
    users.push(own);
    const path = join(own, RERAIL_DATABASE_FILE);
    setUpTestRepository(folder, {}, path);
    damageTable(path, "events");
    const db = openRerailDatabase(path, { readonly: true });
    try {
      expect(() => db.$client.prepare("SELECT * FROM events").all()).toThrow("database disk image is malformed");
    } finally {
      db.$client.close();
    }
    const { lines } = await commandHere(own, ["session", "codex", "s"]);
    expect(lines.slice(0, 4)).toEqual([
      "✕ Rerail is not running.", "  Start it with `rerail daemon start` in a terminal.", `SQLite reported damage in ${path}`, `  ${DATABASE_RECOVERY_ADVICE}`,
    ]);
  });

  it("status still reports damage after restart before any session runs", async () => {
    const own = realpathSync(mkdtempSync(join(tmpdir(), "rerail-restart-")));
    users.push(own);
    vi.stubEnv("RERAIL_HOME", own);
    const path = join(own, RERAIL_DATABASE_FILE);
    try {
      setUpTestRepository(folder, {}, path);
      damageTable(path, "events");
      await startNativeTestDaemon(folder);
      const db = openRerailDatabase(path, { readonly: true });
      try {
        expect(() => db.$client.prepare("SELECT * FROM events").all()).toThrow("database disk image is malformed");
      } finally {
        db.$client.close();
        await closeNativeTestDaemons();
      }
      vi.resetModules();
      const restarted = await import("../../support/native-daemon.js");
      try {
        const daemon = await restarted.startNativeTestDaemon(folder);
        expect(daemon.health().database).toMatchObject({ damageObserved: true });
        const { lines, code } = await commandHere(own);
        expect(lines).toContain(`SQLite reported damage in ${path}. Hook events may not be recorded. ${DATABASE_RECOVERY_ADVICE}`);
        expect(code).toBe(5);
      } finally {
        await restarted.closeNativeTestDaemons();
      }
      renameSync(path, `${path}.old`);
      setUpTestRepository(folder, {}, path);
      expect((await commandHere(own)).lines.join("\n")).not.toContain("SQLite reported damage");
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it("status clears a damage report at daemon start after an in-place restore", async () => {
    const own = realpathSync(mkdtempSync(join(tmpdir(), "rerail-restore-")));
    users.push(own);
    const path = join(own, RERAIL_DATABASE_FILE);
    setUpTestRepository(folder, {}, path);
    const backup = readFileSync(path);
    damageTable(path, "events");
    const db = openRerailDatabase(path, { readonly: true });
    try {
      expect(() => db.$client.prepare("SELECT * FROM events").all()).toThrow("database disk image is malformed");
    } finally {
      db.$client.close();
    }
    expect((await commandHere(own)).lines.join("\n")).toContain(`SQLite reported damage in ${path}`);
    writeFileSync(path, backup);
    vi.stubEnv("RERAIL_HOME", own);
    try {
      await startNativeTestDaemon(folder);
      const { code, lines } = await commandHere(own);
      expect(code).toBe(0);
      expect(lines.join("\n")).not.toContain("SQLite reported damage");
    } finally {
      await closeNativeTestDaemons();
      vi.unstubAllEnvs();
    }
  });

  async function commandHere(own: string, args = ["status"]) {
    vi.stubEnv("RERAIL_HOME", own);
    stubUserHome(own);
    vi.spyOn(process, "cwd").mockReturnValue(folder);
    const stdout = vi.spyOn(process.stdout, "write").mockReturnValue(true);
    const { argv, exitCode } = process;
    try {
      process.argv = [process.execPath, "rerail", "--rerail-managed-child", ...args];
      vi.resetModules();
      await import("../../../src/cli/cli.js");
      const lines = stdout.mock.calls.map(([chunk]) => String(chunk)).join("").split("\n");
      return { lines, code: process.exitCode };
    } finally {
      process.argv = argv;
      process.exitCode = exitCode;
      vi.doUnmock("../../../src/runtime/daemon-control.js");
      vi.doUnmock("../../../src/runtime/repository-start.js");
      vi.restoreAllMocks();
      vi.unstubAllEnvs();
    }
  }

  it("in a set-up clone whose id file is emptied, says Rerail is on there as recorded, and nothing of set-up", { timeout: 60_000 }, () => {
    const own = mkdtempSync(join(tmpdir(), "rerail-status-id-home-"));
    const clone = realpathSync(mkdtempSync(join(tmpdir(), "rerail-status-id-clone-")));
    try {
      const git = (...args: string[]) => spawnSync("git", ["-c", "user.name=t", "-c", "user.email=t@t", ...args], { cwd: clone });
      git("init", "-q", "-b", "main");
      git("commit", "-q", "--allow-empty", "-m", "first");
      setUpTestRepository(clone, {}, join(own, RERAIL_DATABASE_FILE));
      writeFileSync(repositoryIdentityLocation(clone).identityPath, "");

      const run = status(clone, { RERAIL_HOME: own, HOME: own });

      expect(run.stdout.split("\n")[0], run.stderr).toBe(`Rerail is on in ${basename(clone)}, as recorded for this checkout.`);
    } finally {
      for (const directory of [own, clone]) removeFolderSync(directory);
    }
  });

  it("in a clone with no row at its path whose id file is emptied, its repository found by its remote and not set up, names the file and why and no recorded id", { timeout: 60_000 }, () => {
    const own = mkdtempSync(join(tmpdir(), "rerail-status-id-home-"));
    const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-status-id-clones-")));
    try {
      const clone = (name: string): string => {
        const dir = join(root, name);
        mkdirSync(dir);
        const git = (...args: string[]) => spawnSync("git", ["-c", "user.name=t", "-c", "user.email=t@t", ...args], { cwd: dir });
        git("init", "-q", "-b", "main");
        git("commit", "-q", "--allow-empty", "-m", "first");
        git("remote", "add", "origin", "git@github.com:acme/app.git");
        return dir;
      };
      startTestRepository(clone("first"), join(own, RERAIL_DATABASE_FILE));
      const second = clone("second");
      const { identityPath } = repositoryIdentityLocation(second);
      writeFileSync(identityPath, "");

      const run = status(second, { RERAIL_HOME: own, HOME: own });

      expect(run.stdout.split("\n").slice(0, 2), run.stderr).toEqual([
        "Rerail is on in second, which is not set up yet.",
        `Rerail cannot read this clone's id: malformed Rerail repository identity at ${identityPath}. Until that file holds the clone's id again, a session started here is neither checked nor recorded.`,
      ]);
    } finally {
      for (const directory of [own, root]) removeFolderSync(directory);
    }
  });

  /**
   * A user folder whose Rerail home was set up and used (a database), with `agents` (one or several) connected to
   * `<home>/current`, which links to a version folder holding no scripts; then `change` runs on that home. Returns the
   * lines `rerail status` prints, and `current`.
   */
  async function statusOfConnected(agents: Agent | readonly Agent[], change: (rerailHome: string) => void): Promise<{ lines: string[]; current: string }> {
    const harnesses = typeof agents === "string" ? [agents] : agents;
    const user = realpathSync(mkdtempSync(join(tmpdir(), "rerail-status-user-")));
    users.push(user);
    const rerailHome = join(user, ".rerail");
    const version = join(rerailHome, "versions", "0.2.2", "node_modules", "@neralabs", "rerail");
    mkdirSync(join(version, "dist"), { recursive: true });
    writeFileSync(join(version, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "0.2.2" }));
    writeFileSync(join(rerailHome, RERAIL_DATABASE_FILE), "");
    const current = join(rerailHome, "current");
    // A folder link a test account can make on every system: a junction on Windows.
    symlinkSync(version, current, process.platform === "win32" ? "junction" : "dir");
    for (const agent of harnesses) mkdirSync(join(user, AGENT_FOLDERS[agent]), { recursive: true });
    // Registered in the Rerail home `rerail status` reads, as set-up registers: Claude Code's settings keep that home's
    // folders from the agent, so a registration for another home reads as not connected.
    const testHome = process.env.RERAIL_HOME;
    process.env.RERAIL_HOME = rerailHome;
    try {
      await registerHarnesses({ root: current, home: user, harnesses });
    } finally {
      if (testHome === undefined) delete process.env.RERAIL_HOME;
      else process.env.RERAIL_HOME = testHome;
    }
    change(rerailHome);
    // The coding agents' home is HOME on macOS and Linux and USERPROFILE on Windows.
    const run = status(folder, { RERAIL_HOME: rerailHome, HOME: user, USERPROFILE: user });
    return { lines: run.stdout.split("\n").filter(line => line !== ""), current };
  }

  // As a removal by hand or a clean-up tool leaves it: `current` dangles, and `install --refresh` would change nothing.
  const removeVersions = (rerailHome: string): void => removeFolderSync(join(rerailHome, "versions"));

  it.each([["codex", "Codex"], ["cursor", "Cursor"], ["pi", "Pi"], ["claude-code", "Claude Code"]] as const)(
    "once the managed install's version folders are gone and only %s is connected, says so first and once, and names set-up through npx",
    async (agent, name) => {
      const { lines, current } = await statusOfConnected(agent, removeVersions);

      expect(lines[0], lines.join("\n")).toContain(`${current} is gone: Rerail does not run in ${name}, so nothing is recorded`);
      expect(lines[0]).toMatch(/ Run npx @neralabs\/rerail setup first\.$/u);
      expect(lines.filter(line => line.includes("npx @neralabs/rerail setup")), lines.join("\n")).toHaveLength(1);
    },
    60_000,
  );

  it("once the managed install's version folders are gone in a home with no database yet, names the install, not a computer without Rerail", async () => {
    const { lines, current } = await statusOfConnected("codex", rerailHome => {
      removeVersions(rerailHome);
      rmSync(join(rerailHome, RERAIL_DATABASE_FILE));
    });

    expect(lines[0], lines.join("\n")).toContain(`${current} is gone: Rerail does not run in Codex, so nothing is recorded`);
  }, 60_000);

  it("with `current` itself removed, names Claude Code's missing scripts and set-up, since a refresh would register this package", async () => {
    let current = "";
    const { lines } = await statusOfConnected("claude-code", rerailHome => {
      current = join(rerailHome, "current");
      removeFolderSync(join(rerailHome, "versions"));
      removeFolderSync(current);
    });
    const line = lines.find(text => text.startsWith("Claude Code's Rerail hooks run "));

    expect(line, lines.join("\n")).toContain(join(current, "dist", "hosts", "claude"));
    expect(line).toMatch(/ Run npx @neralabs\/rerail setup\.$/u);
  }, 60_000);

  it("while `current` holds an install that lacks the scripts the settings name, as after an update, names the status line's script and install --refresh", async () => {
    const { lines, current } = await statusOfConnected("claude-code", () => undefined);
    const line = lines.find(text => text.startsWith("Claude Code's Rerail hooks run "));

    expect(line, lines.join("\n")).toContain(join(current, "dist", "hosts", "claude", process.platform === "win32" ? "claude-status.js" : "claude-status.sh"));
    expect(line).toMatch(/ Run rerail install --refresh\.$/u);
    expect(lines.join("\n")).not.toContain(" is gone");
  }, 60_000);

  /** A Git repository under a new temporary folder, set up in the database at `databasePath`, and started unless `start` is false. */
  function startedRepository(databasePath: string, start = true): void {
    const repository = realpathSync(mkdtempSync(join(tmpdir(), "rerail-status-repo-")));
    users.push(repository);
    expect(spawnSync("git", ["init", "-q", repository]).status).toBe(0);
    setUpTestRepository(repository, { start }, databasePath);
  }

  /** A session of `host` in the database at `databasePath`, as one whose hooks or extension reached Rerail leaves. */
  function recordSession(databasePath: string, host: Agent): void {
    const database = new Database(databasePath);
    try {
      database.prepare("INSERT INTO sessions (session_id, host, cwd, started_at) VALUES (?, ?, ?, 1)").run(`${host}-1`, host, databasePath);
    } finally {
      database.close();
    }
  }

  /** The line naming the coding agents Rerail never recorded a session of, for `names`. */
  const neverRecorded = (names: string, count: number): string =>
    `Rerail has recorded no session yet from ${names}, though Rerail is on in a repo. To have ${count === 1 ? "it" : "each"} run Rerail:`;

  /** Each coding agent, its name, and the step `rerail status` gives under that line for it to run Rerail. */
  const RUN_RERAIL = [
    ["claude-code", "Claude Code", "start a new session in a repo where Rerail is on. Claude Code loads hooks as a session starts; /hooks lists them."],
    ["codex", "Codex", "trust Rerail's hooks (in the Codex app, Settings > Hooks lists them as needing review; in the Codex CLI, run /hooks), then start a new session in a repo where Rerail is on."],
    ["cursor", "Cursor", "restart Cursor, then open a repo where Rerail is on."],
    ["omp", "OMP", "start a new session in a repo where Rerail is on. OMP loads Rerail's extension as a session starts."],
    ["pi", "Pi", "start a new session in a repo where Rerail is on. Pi loads Rerail's extension as a session starts."],
  ] as const;

  it.each(RUN_RERAIL)("with only %s connected and Rerail on in a repo, but none of its sessions recorded, names it and what makes it run Rerail", async (agent, name, step) => {
    const { lines } = await statusOfConnected(agent, rerailHome => startedRepository(join(rerailHome, RERAIL_DATABASE_FILE)));
    const at = lines.indexOf(neverRecorded(name, 1));

    expect(at, lines.join("\n")).toBeGreaterThanOrEqual(0);
    expect(lines[at + 1]).toBe(`  ${name}: ${step}`);
  }, 60_000);

  it.each(RUN_RERAIL)("with only %s connected, says nothing of it once one of its sessions is recorded, or while Rerail is on in no repo", async agent => {
    const recorded = await statusOfConnected(agent, rerailHome => {
      const databasePath = join(rerailHome, RERAIL_DATABASE_FILE);
      startedRepository(databasePath);
      recordSession(databasePath, agent);
    });
    const nowhere = await statusOfConnected(agent, rerailHome => startedRepository(join(rerailHome, RERAIL_DATABASE_FILE), false));

    expect(recorded.lines.join("\n")).not.toContain("Rerail has recorded no session yet");
    expect(nowhere.lines.join("\n")).not.toContain("Rerail has recorded no session yet");
  }, 120_000);

  it("with two coding agents connected and a session of one recorded, names only the other", async () => {
    const { lines } = await statusOfConnected(["codex", "cursor"], rerailHome => {
      const databasePath = join(rerailHome, RERAIL_DATABASE_FILE);
      startedRepository(databasePath);
      recordSession(databasePath, "codex");
    });
    const at = lines.indexOf(neverRecorded("Cursor", 1));

    expect(at, lines.join("\n")).toBeGreaterThanOrEqual(0);
    expect(lines[at + 1]).toBe("  Cursor: restart Cursor, then open a repo where Rerail is on.");
    expect(lines.filter(line => line.startsWith("  Codex: "))).toEqual([]);
  }, 60_000);

  it("with two coding agents connected and no session of either recorded, names both under one line", async () => {
    const { lines } = await statusOfConnected(["codex", "cursor"], rerailHome => startedRepository(join(rerailHome, RERAIL_DATABASE_FILE)));
    const at = lines.indexOf(neverRecorded("Codex and Cursor", 2));

    expect(at, lines.join("\n")).toBeGreaterThanOrEqual(0);
    expect(lines.slice(at + 1, at + 3).map(line => line.split(":")[0])).toEqual(["  Codex", "  Cursor"]);
  }, 60_000);

  it("says nothing of sessions never recorded while the database cannot be read", async () => {
    const { lines } = await statusOfConnected("codex", rerailHome => {
      const databasePath = join(rerailHome, RERAIL_DATABASE_FILE);
      startedRepository(databasePath);
      writeFileSync(databasePath, "not a database");
    });

    expect(lines.join("\n")).not.toContain("Rerail has recorded no session yet");
  }, 60_000);
});
