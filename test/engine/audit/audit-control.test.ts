import { execFileSync } from "node:child_process";
import { realpathSync } from "node:fs";
import { mkdir, mkdtemp, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it } from "vitest";
import { eq } from "drizzle-orm";
import { z } from "zod/v4";
import { SqliteAuditControlStore } from "../../../src/engine/audit/audit-control.js";
import { SqliteSessionStore } from "../../../src/runtime/index.js";
import { SqliteAuditStore } from "../../../src/engine/audit/audit-store.js";
import { omittedFailuresSummary, type AuditFailure } from "../../../src/engine/audit/audit.js";
import { openRerailDatabase, type RerailDatabase } from "../../../src/engine/storage/database.js";
import { openRecordWriter } from "../../../src/engine/storage/record-writes.js";
import { auditSettings } from "../../../src/engine/storage/schema.js";
import { recordCheckout } from "../../../src/engine/catalog/repository-registry.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const directories: string[] = [];
afterEach(async () => { await Promise.all(directories.splice(0).map(path => removeFolder(path))); });

async function fixture() {
  const root = await mkdtemp(join(tmpdir(), "rerail-scan-control-"));
  directories.push(root);
  const path = join(root, "rerail.sqlite");
  const sessionStore = new SqliteSessionStore(path);
  sessionStore.openSession({ host: "omp", sessionId: "a", cwd: root });
  sessionStore.openSession({ host: "omp", sessionId: "b", cwd: join(root, "other") });
  return { root, sessionStore: sessionStore, controls: new SqliteAuditControlStore(path) };
}

describe("audit controls", () => {

  it("persists workspace defaults across reopening without leaking to another checkout", async () => {
    const { controls, sessionStore: sessionStore } = await fixture();
    controls.updateSettings("a", { scope: "repository", mode: "log" });
    expect(controls.getSettings("a").settings).toEqual({ scope: "repository", mode: "log", steerStrategy: "message" });
    expect(controls.getSettings("b").settings).toEqual({ scope: "ai-output", mode: "steer", steerStrategy: "message" });
    controls.close();
    const reopened = new SqliteAuditControlStore(sessionStore.path);
    expect(reopened.getSettings("a").settings).toEqual({ scope: "repository", mode: "log", steerStrategy: "message" });
    reopened.close(); sessionStore.close();
  });

  it("reads settings saved before the steer strategy existed as the message strategy", async () => {
    const { root, controls, sessionStore } = await fixture();
    const database = openRerailDatabase(sessionStore.path);
    try {
      database.insert(auditSettings).values({ workspaceRoot: realpathSync(root), settings: { scope: "ai-output", mode: "log" }, updatedAt: 1 }).run();
    } finally { database.$client.close(); }
    expect(controls.getSettings("a").settings).toEqual({ scope: "ai-output", mode: "log", steerStrategy: "message" });
    controls.updateSettings("a", { steerStrategy: "subagent" });
    expect(controls.getSettings("a").settings).toEqual({ scope: "ai-output", mode: "log", steerStrategy: "subagent" });
    controls.close(); sessionStore.close();
  });

  it("saves the default strategy as rows saved before it existed, which a release that reads only scope and mode still reads", async () => {
    const { root, controls, sessionStore } = await fixture();
    const previousRelease = z.strictObject({ scope: z.enum(["repository", "touched-files", "ai-output"]), mode: z.enum(["log", "steer"]) });
    const row = () => {
      const database = openRerailDatabase(sessionStore.path);
      try {
        return database.select().from(auditSettings).where(eq(auditSettings.workspaceRoot, realpathSync(root))).get()!.settings;
      } finally { database.$client.close(); }
    };
    controls.updateSettings("a", { mode: "log" });
    expect(previousRelease.safeParse(row()).success).toBe(true);
    controls.updateSettings("a", { steerStrategy: "rewind" });
    expect(row()).toEqual({ scope: "ai-output", mode: "log", steerStrategy: "rewind" });
    controls.updateSettings("a", { steerStrategy: "message" });
    expect(previousRelease.safeParse(row()).success).toBe(true);
    controls.close(); sessionStore.close();
  });

  it("saves a checkout's settings by its folder before any session there, and a later patch keeps what it leaves out", async () => {
    const { root, controls, sessionStore } = await fixture();
    const unseen = join(root, "unseen");
    await mkdir(unseen);
    expect(controls.updateWorkspaceSettings(unseen, { steerStrategy: "rewind" })).toEqual({ scope: "ai-output", mode: "steer", steerStrategy: "rewind" });
    expect(controls.getWorkspaceSettings(unseen)).toEqual({ scope: "ai-output", mode: "steer", steerStrategy: "rewind" });
    sessionStore.openSession({ host: "pi", sessionId: "c", cwd: unseen });
    expect(controls.updateSettings("c", { mode: "log" })).toEqual({ scope: "ai-output", mode: "log", steerStrategy: "rewind" });
    expect(() => controls.updateWorkspaceSettings(unseen, { steerStrategy: "undo" as never })).toThrow();
    controls.close(); sessionStore.close();
  });

  // The daemon saves `rerail settings` this way (`writtenWhenFree`). Before, each save read the saved settings and wrote
  // them in a transaction of the store's own, and SQLite fails such a transaction's write at once while another
  // connection holds the write lock: the record writer's transaction, holding the lock, failed it with "database is locked".
  it.each([
    { save: "a session's settings change", act: (controls: SqliteAuditControlStore, database: RerailDatabase): unknown => controls.updateSettings("a", { steerStrategy: "rewind" }, database) },
    { save: "a checkout's settings change by its folder", act: (controls: SqliteAuditControlStore, database: RerailDatabase, root: string): unknown => controls.updateWorkspaceSettings(root, { steerStrategy: "rewind" }, database) },
  ])("makes $save in the record writer's transaction once another connection gives the write lock back, over the settings it left", async ({ act }) => {
    const { root, controls, sessionStore } = await fixture();
    const holder = new Database(sessionStore.path);
    const records = openRecordWriter(sessionStore.path);
    const stop = new AbortController();
    try {
      holder.exec("BEGIN IMMEDIATE");
      holder.prepare("INSERT INTO audit_settings (workspace_root, settings_json, updated_at) VALUES (?, ?, 1)")
        .run(realpathSync(root), JSON.stringify({ scope: "repository", mode: "log" }));
      let saved: unknown;
      const saving = records.writeWhenFree(database => { saved = act(controls, database, root); }, stop.signal);
      // This thread holds the lock's holder too: a save that waited for the lock here failed before this line ran.
      holder.exec("COMMIT");
      expect(await saving).toBe(true);
      expect(saved).toEqual({ scope: "repository", mode: "log", steerStrategy: "rewind" });
      expect(controls.getSettings("a").settings).toEqual({ scope: "repository", mode: "log", steerStrategy: "rewind" });
    } finally {
      stop.abort(); records.close(); holder.close(); controls.close(); sessionStore.close();
    }
  });

  describe.runIf(process.platform === "win32")("on Windows, settings Rerail 0.1.4 saved under the folder as its session spelt it", () => {
    /**
     * A folder `App`, a session there that spells it as VS Code or a typed `cd` can (`c:\…\app`), and the key Rerail
     * 0.1.4's store saved that session's settings under: the JS realpath, which keeps that spelling. This build keys
     * the folder by the spelling the disk stores (`C:\…\App`), and records the session in the folder's repository.
     * Outside Git, 0.1.4 recorded the folder under the same key as the settings when its session opened there; with
     * `recordedHere` this build recorded it too, under the stored spelling. A Git checkout is recorded under Git's top
     * level by both.
     */
    async function spelledFixture({ git = false, recordedHere = true } = {}) {
      const { root, controls, sessionStore } = await fixture();
      const stored = join(realpathSync.native(root), "App");
      await mkdir(stored);
      if (git) execFileSync("git", ["init", "-q", stored]);
      const spelled = join(dirname(stored).replace(/^[A-Z]:/u, drive => drive.toLowerCase()), "app");
      const earlierKey = realpathSync(spelled);
      const inDatabase = <T>(work: (database: ReturnType<typeof openRerailDatabase>) => T): T => {
        const database = openRerailDatabase(sessionStore.path);
        try { return work(database); } finally { database.$client.close(); }
      };
      const sql = (statement: string, ...values: unknown[]) => inDatabase(database => database.$client.prepare(statement).run(...values));
      const recorded = inDatabase(database => recordCheckout(database, spelled, "person"));
      if (!git) sql("INSERT INTO checkouts (checkout_path, repository_key, clone_id, started, created_at, last_seen_at, accepted) VALUES (?, ?, ?, NULL, 1, 1, 1)", earlierKey, recorded.repositoryKey, recorded.cloneId);
      if (!recordedHere) sql("DELETE FROM checkouts WHERE checkout_path = ?", stored);
      sessionStore.openSession({ host: "claude-code", sessionId: "spelled", cwd: spelled }, 1, recorded.repositoryKey);
      const rows = () => inDatabase(database => Object.fromEntries(database.select().from(auditSettings).all().map(row => [row.workspaceRoot, row.settings])));
      const saveAsEarlier = (settings: { scope: "ai-output" | "repository"; mode: "log" | "steer" }) => {
        sql("INSERT INTO audit_settings (workspace_root, settings_json, updated_at) VALUES (?, ?, 1)", earlierKey, JSON.stringify(settings));
      };
      /** What a letter or 8.3 name that led elsewhere when 0.1.4 saved through it leaves: its row under the spelling names that folder's repository. */
      const recordedForAnother = () => {
        sql("INSERT INTO repositories (repository_key, display_name, started, configured_at, created_at, updated_at) VALUES ('clone:another', 'Another', 1, 1, 1, 1)");
        sql("UPDATE checkouts SET repository_key = 'clone:another', clone_id = 'another' WHERE checkout_path = ?", earlierKey);
      };
      return { stored, spelled, earlierKey, repositoryKey: recorded.repositoryKey, controls, sessionStore, rows, saveAsEarlier, recordedForAnother, sql };
    }

    /** `check` on a fresh {@link spelledFixture}, its stores closed however it ends, so the folder can be removed. */
    async function inSpelledFolder(check: (folder: Awaited<ReturnType<typeof spelledFixture>>) => void, options?: Parameters<typeof spelledFixture>[0]): Promise<void> {
      const folder = await spelledFixture(options);
      try {
        expect(folder.earlierKey).not.toBe(folder.stored);
        check(folder);
      } finally {
        folder.controls.close(); folder.sessionStore.close();
      }
    }

    const LOG = { scope: "ai-output", mode: "log", steerStrategy: "message" };
    const STEER = { scope: "ai-output", mode: "steer", steerStrategy: "message" };

    it("reads the audit mode 0.1.4 saved there, for the session and by the folder", () => inSpelledFolder(({ spelled, controls, saveAsEarlier }) => {
      saveAsEarlier({ scope: "ai-output", mode: "log" });
      expect(controls.getSettings("spelled").settings).toEqual(LOG);
      expect(controls.hasUserSettings("spelled")).toBe(true);
      expect(controls.getWorkspaceSettings(spelled)?.mode).toBe("log");
    }));

    it("reads it for a session 0.1.4 recorded, before this build recorded the folder, and a change starts from it", () => inSpelledFolder(({ stored, controls, rows, saveAsEarlier }) => {
      saveAsEarlier({ scope: "repository", mode: "log" });
      expect(controls.getSettings("spelled").settings).toEqual({ ...LOG, scope: "repository" });
      expect(controls.hasUserSettings("spelled")).toBe(true);
      controls.updateSettings("spelled", { steerStrategy: "rewind" });
      expect(rows()[stored]).toEqual({ scope: "repository", mode: "log", steerStrategy: "rewind" });
    }, { recordedHere: false }));

    // The runtime reads a running session's settings by its folder and repository, which another program can leave
    // with no session row: a copy taken while 0.1.4 ran, put back, holds neither the row nor this build's record.
    it("reads it by the folder as the session spelt it and the session's repository, as for the session, once the session's row is gone", () => inSpelledFolder(({ spelled, repositoryKey, controls, saveAsEarlier, sql }) => {
      saveAsEarlier({ scope: "ai-output", mode: "log" });
      expect(controls.getSettings("spelled").settings).toEqual(LOG);
      sql("DELETE FROM sessions WHERE session_id = ?", "spelled");
      expect(controls.getWorkspaceSettings(spelled, repositoryKey)).toEqual(LOG);
    }, { recordedHere: false }));

    it("by the folder as spelt, a change of one setting starts from what 0.1.4 saved there, as a read of it finds it", () => inSpelledFolder(({ spelled, controls, saveAsEarlier }) => {
      saveAsEarlier({ scope: "ai-output", mode: "log" });
      expect(controls.getWorkspaceSettings(spelled)?.mode).toBe("log");
      controls.updateWorkspaceSettings(spelled, { steerStrategy: "rewind" });
      expect(controls.getWorkspaceSettings(spelled)).toEqual({ ...LOG, steerStrategy: "rewind" });
    }));

    it("reads a row saved under the stored spelling before the one 0.1.4 saved", () => inSpelledFolder(({ stored, controls, saveAsEarlier }) => {
      saveAsEarlier({ scope: "ai-output", mode: "log" });
      controls.updateWorkspaceSettings(stored, { mode: "steer" });
      expect(controls.getSettings("spelled").settings.mode).toBe("steer");
    }));

    it("saves a change under the stored spelling over what 0.1.4 saved, and leaves 0.1.4's row as it was", () => inSpelledFolder(({ stored, earlierKey, controls, rows, saveAsEarlier }) => {
      saveAsEarlier({ scope: "repository", mode: "log" });
      controls.updateSettings("spelled", { steerStrategy: "rewind" });
      expect(rows()).toEqual({
        [stored]: { scope: "repository", mode: "log", steerStrategy: "rewind" },
        [earlierKey]: { scope: "repository", mode: "log" },
      });
    }));

    it("outside Git, takes nothing 0.1.4 saved under the spelling for another repository's folder: the session steers, and a change starts from the defaults", () => inSpelledFolder(({ stored, earlierKey, spelled, controls, rows, saveAsEarlier, recordedForAnother }) => {
      saveAsEarlier({ scope: "repository", mode: "log" });
      recordedForAnother();
      expect(controls.getSettings("spelled").settings).toEqual(STEER);
      expect(controls.hasUserSettings("spelled")).toBe(false);
      expect(controls.getWorkspaceSettings(spelled)).toBeUndefined();
      controls.updateSettings("spelled", { steerStrategy: "rewind" });
      expect(rows()).toEqual({ [stored]: { scope: "ai-output", mode: "steer", steerStrategy: "rewind" }, [earlierKey]: { scope: "repository", mode: "log" } });
    }));

    it("outside Git, takes nothing 0.1.4 saved under a spelling it recorded no folder under", () => inSpelledFolder(({ earlierKey, controls, saveAsEarlier, sql }) => {
      saveAsEarlier({ scope: "ai-output", mode: "log" });
      sql("DELETE FROM checkouts WHERE checkout_path = ?", earlierKey);
      expect(controls.getSettings("spelled").settings).toEqual(STEER);
    }));

    it("in a Git checkout, reads what 0.1.4 saved under the spelling though no record says whose folder it was, as 0.1.4 read it", () => inSpelledFolder(({ controls, saveAsEarlier }) => {
      saveAsEarlier({ scope: "ai-output", mode: "log" });
      expect(controls.getSettings("spelled").settings).toEqual(LOG);
    }, { git: true }));
  });

  it("retries an interrupted repository audit in a later session, and never a completed one", async () => {
    const { root, controls, sessionStore } = await fixture();
    const checkout = realpathSync(root);
    expect(controls.claimRepositoryAudit("a", checkout)).toBe(true);
    controls.interruptRepositoryAudit("a");
    sessionStore.openSession({ host: "omp", sessionId: "later", cwd: root });
    expect(controls.claimRepositoryAudit("later", checkout)).toBe(true);
    expect(controls.getSettings("later").repositoryAudit).toMatchObject({ sessionId: "later", auditId: null, status: "running", error: null });
    controls.interruptRepositoryAudit("later");
    sessionStore.openSession({ host: "omp", sessionId: "third", cwd: root });
    expect(controls.claimRepositoryAudit("third", checkout)).toBe(true);
    controls.finishRepositoryAudit("third", checkout, "completed-run", "completed");
    sessionStore.openSession({ host: "omp", sessionId: "fourth", cwd: root });
    expect(controls.claimRepositoryAudit("fourth", checkout)).toBe(false);
    expect(controls.getSettings("fourth").repositoryAudit).toMatchObject({ sessionId: "third", auditId: "completed-run", status: "completed" });
    controls.close(); sessionStore.close();
  });

  describe("a failed repository audit", () => {
    const sourceGap = { clauseId: "source", code: "source-partial" as const, message: "file has syntax errors", path: "a.ts", stage: "read" as const };
    const scanLimit = {
      clauseId: "scan", code: "budget-exceeded" as const, message: "Repository scan stopped after reaching 20 failures", stage: "scan" as const,
    };
    const budget = {
      clauseId: "scan", code: "budget-exceeded" as const, message: "Repository scan exceeded its five-minute work budget", stage: "scan" as const,
    };
    const adapterError = { clauseId: "catalog", code: "adapter-error" as const, message: "Workspace unavailable", stage: "evaluate" as const };

    /** A checkout whose repository audit failed with `failures` against the catalog `ranAgainst`, and a later session. */
    async function failedAudit(failures: AuditFailure[], ranAgainst = "catalog-1") {
      const { root, controls, sessionStore } = await fixture();
      const checkout = realpathSync(root);
      const audits = new SqliteAuditStore(sessionStore.path);
      const auditId = audits.start({
        sessionId: "a", workspaceRoot: checkout, scope: "repository", mode: "log", revision: 0, catalogRevision: ranAgainst, ruleRevisions: [], paths: [],
      });
      audits.finish(auditId, { status: "failed", violations: [], failures });
      audits.close();
      expect(controls.claimRepositoryAudit("a", checkout, ranAgainst)).toBe(true);
      controls.finishRepositoryAudit("a", checkout, auditId, "failed", "Evaluation failed");
      sessionStore.openSession({ host: "omp", sessionId: "later", cwd: root });
      return { checkout, controls, path: sessionStore.path, auditId, close: () => { controls.close(); sessionStore.close(); } };
    }

    // Text an audit record reads as an adapter error: a damaged file's, and a list past the CHECK on `audits`; then
    // failures with no string message or code, which Rerail never writes.
    it.each([
      '[{"clauseId":"source"', "[null]", '[{"path":"a","code":"source-incomplete"}]',
      '[{"path":"a","code":"source-incomplete","message":1}]', '[{"path":"a","blind":"syntax","message":"m"}]',
    ])("does not run again when its stored failures read as %s, until the catalog is another one", async text => {
      const { checkout, controls, path, auditId, close } = await failedAudit([sourceGap]);
      const database = openRerailDatabase(path);
      database.$client.pragma("ignore_check_constraints = ON");
      database.$client.prepare("UPDATE audits SET failures_json = ? WHERE audit_id = ?").run(text, auditId);
      database.$client.close();
      expect(controls.claimRepositoryAudit("later", checkout, "catalog-1")).toBe(false);
      expect(controls.claimRepositoryAudit("later", checkout, "catalog-2")).toBe(true);
      close();
    });

    it("runs again when it failed only for files read in part, which the old rule counted", async () => {
      const { checkout, controls, close } = await failedAudit([sourceGap, scanLimit]);
      expect(controls.claimRepositoryAudit("later", checkout, "catalog-1")).toBe(true);
      close();
    });

    it("runs again when it failed only for files read in part and the failures its cap dropped were counted", async () => {
      const { checkout, controls, close } = await failedAudit([sourceGap, omittedFailuresSummary(4)]);
      expect(controls.claimRepositoryAudit("later", checkout, "catalog-1")).toBe(true);
      close();
    });

    it("does not run again for a budget, while its catalog is the one it ran against", async () => {
      const { checkout, controls, close } = await failedAudit([sourceGap, budget]);
      expect(controls.claimRepositoryAudit("later", checkout, "catalog-1")).toBe(false);
      close();
    });

    it("does not run again for an adapter error, while its catalog is the one it ran against", async () => {
      const { checkout, controls, close } = await failedAudit([adapterError]);
      expect(controls.claimRepositoryAudit("later", checkout, "catalog-1")).toBe(false);
      expect(controls.claimRepositoryAudit("later", checkout)).toBe(false);
      close();
    });

    it("runs again once the compiled catalog is another one, and not before", async () => {
      const { checkout, controls, close } = await failedAudit([adapterError, budget]);
      expect(controls.claimRepositoryAudit("later", checkout, "catalog-1")).toBe(false);
      expect(controls.claimRepositoryAudit("later", checkout, "catalog-2")).toBe(true);
      close();
    });
  });

  it("keeps one repository audit per checkout and shows a session the audit of the checkout it is in", async () => {
    const { root, controls, sessionStore } = await fixture();
    await mkdir(join(root, "other"));
    const checkout = realpathSync(root);
    const nested = join(checkout, "other");
    expect(controls.claimRepositoryAudit("a", checkout)).toBe(true);
    expect(controls.claimRepositoryAudit("a", nested)).toBe(true);
    controls.finishRepositoryAudit("a", checkout, "parent-run", "completed");
    // Session `b` works in `other`: the nearest audited folder at or above it is the nested checkout.
    expect(controls.getSettings("b").repositoryAudit).toMatchObject({ status: "running", auditId: null });
    controls.interruptRepositoryAudit("a");
    expect(controls.getSettings("b").repositoryAudit).toMatchObject({ status: "interrupted" });
    expect(controls.getSettings("a").repositoryAudit).toMatchObject({ status: "completed", auditId: "parent-run" });
    controls.close(); sessionStore.close();
  });

  it("records and interrupts audits without claiming another session's work", async () => {
    const { controls, sessionStore: sessionStore } = await fixture();
    const owner = controls.registerOwner("a", "next-event");
    const queued = (await controls.requestAudit("a", { scope: "repository" }));
    expect(queued.mode).toBe("log");
    expect(controls.claim("b", owner)).toBeUndefined();
    expect(controls.claim("a", owner)).toMatchObject({ id: queued.id, status: "running" });
    controls.endOwnership("a", owner);
    expect(controls.listAuditRequests("a").find(request => request.id === queued.id)).toMatchObject({ status: "interrupted" });
    const interrupted = controls.listAuditRequests("a").find(request => request.id === queued.id);
    controls.finish(queued.id, "interrupted", ["partial-run"], "Late native completion");
    expect(controls.listAuditRequests("a").find(request => request.id === queued.id)).toEqual({
      ...interrupted,
      auditIds: ["partial-run"],
    });
    controls.finish(queued.id, "completed", ["replacement-run"]);
    expect(controls.listAuditRequests("a").find(request => request.id === queued.id)).toEqual({
      ...interrupted,
      auditIds: ["partial-run"],
    });
    controls.close(); sessionStore.close();
  });

  it("resolves git-diff audits to the current tracked and untracked files", async () => {
    const { root, controls, sessionStore: sessionStore } = await fixture();
    await writeFile(join(root, ".gitignore"), "rerail.sqlite*\n");
    await writeFile(join(root, "tracked.ts"), "export const value = 1;\n");
    execFileSync("git", ["init"], { cwd: root });
    execFileSync("git", ["add", ".gitignore", "tracked.ts"], { cwd: root });
    execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@example.invalid", "commit", "-m", "baseline"], { cwd: root });
    await writeFile(join(root, "tracked.ts"), "export const value = 2;\n");
    await writeFile(join(root, "untracked.ts"), "export const added = true;\n");
    const owner = controls.registerOwner("a", "next-event");

    const queued = (await controls.requestAudit("a", { scope: "git-diff" }));

    expect(queued).toMatchObject({
      scope: "touched-files",
      mode: "log",
      paths: ["tracked.ts", "untracked.ts"],
      status: "queued",
    });
    expect(controls.claim("a", owner)).toMatchObject({ id: queued.id, status: "running" });
    controls.finish(queued.id, "completed", ["diff-run"]);
    expect(controls.getSettings("a").repositoryAudit).toMatchObject({
      auditId: "diff-run",
      status: "completed",
    });
    controls.close(); sessionStore.close();
  });

  it("lists a staged rename's new path in a git-diff audit", async () => {
    const { root, controls, sessionStore } = await fixture();
    await writeFile(join(root, ".gitignore"), "rerail.sqlite*\n");
    await writeFile(join(root, "before.ts"), "export const value = 1;\n");
    execFileSync("git", ["init"], { cwd: root });
    execFileSync("git", ["add", ".gitignore", "before.ts"], { cwd: root });
    execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@example.invalid", "commit", "-m", "baseline"], { cwd: root });
    execFileSync("git", ["mv", "before.ts", "after.ts"], { cwd: root });

    expect((await controls.requestAudit("a", { scope: "git-diff" })).paths).toEqual(["after.ts"]);
    controls.close(); sessionStore.close();
  });

  it("lists the own files of a dirty submodule and a recorded nested checkout, and leaves any other nested repository a folder", async () => {
    const { root, controls, sessionStore } = await fixture();
    const git = (cwd: string, ...args: string[]) => execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@example.invalid", "-c", "protocol.file.allow=always", ...args], { cwd, stdio: "pipe" });
    const library = await mkdtemp(join(tmpdir(), "rerail-scan-control-sub-"));
    directories.push(library);
    await writeFile(join(library, "lib.ts"), "export const lib = 1;\n");
    git(library, "init");
    git(library, "add", "lib.ts");
    git(library, "commit", "-m", "lib");
    await writeFile(join(root, ".gitignore"), "rerail.sqlite*\n");
    git(root, "init");
    git(root, "add", ".gitignore");
    git(root, "commit", "-m", "baseline");
    git(root, "submodule", "add", library, "vendor/sub");
    git(root, "commit", "-m", "submodule");
    await writeFile(join(root, "vendor/sub/lib.ts"), "export const lib = 2;\n");
    await writeFile(join(root, "vendor/sub/added.ts"), "export const added = true;\n");
    // Git is never run in a nested repository the checkout does not declare and Rerail never recorded.
    await mkdir(join(root, "nested"));
    git(join(root, "nested"), "init");
    await writeFile(join(root, "nested/scratch.ts"), "export const scratch = 1;\n");
    await mkdir(join(root, "recorded"));
    git(join(root, "recorded"), "init");
    await writeFile(join(root, "recorded/kept.ts"), "export const kept = 1;\n");
    const database = openRerailDatabase(join(root, "rerail.sqlite"));
    try {
      recordCheckout(database, join(root, "recorded"), "person");
    } finally {
      database.$client.close();
    }
    controls.registerOwner("a", "next-event");

    expect((await controls.requestAudit("a", { scope: "git-diff" })).paths)
      .toEqual(["nested", "recorded/kept.ts", "vendor/sub/added.ts", "vendor/sub/lib.ts"]);
    controls.close(); sessionStore.close();
  });

  it("isolates replacement owners and interrupts work stranded by a prior owner", async () => {
    const { controls, sessionStore: sessionStore } = await fixture();
    const first = controls.registerOwner("a", "next-event");
    const queued = (await controls.requestAudit("a", { scope: "repository" }));
    controls.releaseOwner("a", first);
    const replacement = controls.registerOwner("a", "background");
    expect(controls.claim("a", first)).toBeUndefined();
    expect(controls.claim("a", replacement)).toBeUndefined();
    expect(controls.listAuditRequests("a").find(request => request.id === queued.id)).toMatchObject({ status: "interrupted" });
    controls.close(); sessionStore.close();
  });
});
