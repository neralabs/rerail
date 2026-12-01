import { createHash, randomUUID } from "node:crypto";
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { appendFileSync, chmodSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { type FileHandle, mkdtemp, open } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { deserialize, serialize } from "node:v8";
import { afterEach, describe, expect, it, vi } from "vitest";
import { rewriteAppendedFile, runScrubCommand, scrubHintOnce } from "../../src/cli/scrub-cli.js";
import { openRerailDatabase, recordCheckout } from "../../src/engine/index.js";
import { withPendingFileLock } from "../../src/harness/index.js";
import { backupPrivilegeSwitch } from "../support/platform/backup-privileges.js";
import { NO_POSIX_MODES, POSIX_MODES } from "../support/platform/file-mode.js";
import { linkFolder } from "../support/platform/links.js";
import { removeFolder } from "../support/platform/remove-folder.js";

/** Set to make `eraseFreedPages` fail as a busy database or a full disk makes it fail. */
const erase = vi.hoisted(() => ({ failure: undefined as Error | undefined }));
vi.mock("../../src/engine/storage/database.js", async () => {
  const actual = await vi.importActual<typeof import("../../src/engine/storage/database.js")>("../../src/engine/storage/database.js");
  return {
    ...actual,
    eraseFreedPages: (database: Parameters<typeof actual.eraseFreedPages>[0]) => {
      if (erase.failure !== undefined) throw erase.failure;
      return actual.eraseFreedPages(database);
    },
  };
});

/**
 * The files whose every write by the scrub first waits until another process has appended to the file, with the number
 * of such writes per file. Each write of `rewriteAppendedFile` comes after its read of the file, so an append always
 * lands between the two: the moment a line would be lost if the scrub wrote past what it read. `stalled` names a file
 * no append reached within `APPEND_DEADLINE_MS`.
 */
const appendsBetween = vi.hoisted(() => ({ waited: new Map<string, number>(), stalled: undefined as string | undefined }));
vi.mock("../../src/engine/no-follow.js", async () => {
  const actual = await vi.importActual<typeof import("../../src/engine/no-follow.js")>("../../src/engine/no-follow.js");
  return {
    ...actual,
    openNoFollow: async (...args: Parameters<typeof actual.openNoFollow>) => {
      const handle = await actual.openNoFollow(...args);
      return appendsBetween.waited.has(args[0]) ? writingAfterAnAppend(args[0], handle) : handle;
    },
  };
});

/** A folder whose listing fails as a failing disk fails it (`EIO`): neither of the refusals the scrub reads past. */
const failingListing = vi.hoisted(() => ({ folder: undefined as string | undefined }));
vi.mock("node:fs/promises", async () => {
  const actual = await vi.importActual<typeof import("node:fs/promises")>("node:fs/promises");
  return {
    ...actual,
    opendir: async (...args: Parameters<typeof actual.opendir>) => {
      if (args[0] !== failingListing.folder) return await actual.opendir(...args);
      throw Object.assign(new Error(`EIO: i/o error, opendir '${failingListing.folder}'`), { code: "EIO" });
    },
  };
});

/**
 * How long a write waits for the appender: far past its pace (an append every 1 ms, about every 16 ms on Windows) and
 * well inside the test's own limit, so an appender that stopped is named rather than left to the test's timeout.
 */
const APPEND_DEADLINE_MS = 2_000;

/**
 * `handle`, whose writes each wait until the file at `path` has grown, that is until another process appended to it. A
 * write no append reaches by `APPEND_DEADLINE_MS` fails, and `appendsBetween.stalled` says so: the scrub reports a
 * write that fails as a file it skipped, not as an error.
 */
function writingAfterAnAppend(path: string, handle: FileHandle): FileHandle {
  return new Proxy(handle, {
    get(target, property) {
      const value: unknown = Reflect.get(target, property, target);
      if (property !== "write") return typeof value === "function" ? value.bind(target) : value;
      return async (...args: unknown[]) => {
        const size = statSync(path).size;
        // An appender that stopped appends to no file again, so once one write has waited out the deadline, every later
        // write fails at once, and `stalled` keeps the first file named.
        const deadline = appendsBetween.stalled === undefined ? performance.now() + APPEND_DEADLINE_MS : 0;
        while (statSync(path).size === size) {
          if (performance.now() > deadline) {
            appendsBetween.stalled ??= `no append to ${path} within ${APPEND_DEADLINE_MS} ms: the appender stopped`;
            throw new Error(appendsBetween.stalled);
          }
          await delay(1);
        }
        appendsBetween.waited.set(path, (appendsBetween.waited.get(path) ?? 0) + 1);
        return await (Reflect.apply(target.write, target, args) as Promise<unknown>);
      };
    },
  });
}

const directories: string[] = [];
afterEach(async () => {
  erase.failure = undefined;
  failingListing.folder = undefined;
  appendsBetween.waited.clear();
  appendsBetween.stalled = undefined;
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  await Promise.all(directories.splice(0).map(path => removeFolder(path)));
});

async function temporaryRoot(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "rerail-scrub-"));
  directories.push(root);
  return root;
}

/**
 * The bytes of the database and its WAL, read by a child process: closing a descriptor of the file in this process
 * would drop the locks this process's connections hold on it.
 */
function databaseBytes(path: string): string {
  const script = "const fs = require('node:fs'); for (const file of process.argv.slice(1)) if (fs.existsSync(file)) process.stdout.write(fs.readFileSync(file).toString('latin1'));";
  const read = spawnSync(process.execPath, ["-e", script, path, `${path}-wal`], { encoding: "latin1", maxBuffer: 256 * 1024 * 1024 });
  if (read.status !== 0) throw new Error(read.stderr);
  return read.stdout;
}

describe("rerail scrub", () => {
  // The daemon holds the database open across a scrub, so no closing connection checkpoints for it.
  it("redacts secrets earlier builds stored in the database, the session ledgers and daemon.log, and a second run changes nothing", async () => {
    const root = await temporaryRoot();
    const home = join(root, "home");
    vi.stubEnv("RERAIL_HOME", home);
    vi.spyOn(process.stdout, "write").mockReturnValue(true);
    const checkout = join(root, "repo");
    mkdirSync(checkout);
    const path = join(home, "rerail.sqlite");
    const token = `ghp_${randomUUID().replaceAll("-", "")}abcd`;
    const live = openRerailDatabase(path);
    try {
      const { repositoryKey } = recordCheckout(live, checkout);
      const recordedCheckout = live.$client.prepare("SELECT checkout_path FROM checkouts").pluck().get() as string;
      live.$client.prepare("INSERT INTO sessions (session_id, host, cwd, repository_id, started_at, ended_at) VALUES ('s1', 'omp', ?, ?, 1, 2)")
        .run(checkout, repositoryKey);
      const event = live.$client.prepare("INSERT INTO events (session_id, event_id, kind, observed_at, payload_json, payload_v8) VALUES ('s1', ?, ?, 1, ?, ?)");
      const output = { kind: "result", toolName: "Bash", output: `GITHUB_TOKEN=${token}\n` };
      event.run("in-file", "result", JSON.stringify(output), serialize(output));
      const violation = {
        id: "v1", ruleId: "acme:no-token", clauseId: "token", code: "TOKEN", mode: "log", message: `Token ${token} is committed`,
        path: "src/a.ts", captures: {}, variables: { value: token },
      };
      live.$client.prepare(
        "INSERT INTO audits (audit_id, session_id, workspace_root, scope, mode, revision, rule_provenance_json, paths_json, started_at, finished_at, status, violations_json, failures_json) "
          + "VALUES ('a1', 's1', ?, 'repository', 'log', 1, '[]', '[]', 1, 2, 'completed', ?, '[]')",
      ).run(checkout, JSON.stringify([violation]));
      live.$client.pragma("wal_checkpoint(TRUNCATE)");
      // One copy still in the WAL.
      event.run("in-wal", "user-prompt", JSON.stringify({ text: `use ${token} for the release` }), null);
      expect(databaseBytes(path)).toContain(token);
      // The copy `rerail update` keeps for a rollback holds the same history.
      const copy = `${path}.pre-update`;
      live.$client.exec(`VACUUM INTO '${copy}'`);
      expect(databaseBytes(copy)).toContain(token);
      const keyBefore = live.$client.prepare("SELECT violation_key FROM audit_violations WHERE audit_id = 'a1'").pluck().all();

      const ledgerFolder = join(recordedCheckout, ".rerail", "sessions", createHash("sha256").update("s1").digest("hex"));
      mkdirSync(ledgerFolder, { recursive: true });
      const ledger = join(ledgerFolder, "events.jsonl");
      const preimage = `TOKEN = "${token}"\n`;
      writeFileSync(ledger, [
        { type: "event", eventId: "in-file" },
        { type: "sample", item: { ref: { source: "host:event", id: "in-file:tool-call:0" }, text: `GITHUB_TOKEN=${token}\n`, metadata: {} } },
        { type: "policy-call", toolCallId: "w1", toolName: "write", paths: ["src/a.py"], preimages: { "src/a.py": { text: preimage } } },
      ].map(line => `${JSON.stringify(line)}\n`).join(""));
      writeFileSync(join(home, "daemon.log"), `rerail: GET /api failed: token ${token} rejected\nstarted\n`);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const bytes = databaseBytes(path);
      expect(bytes).not.toContain(token);
      expect(bytes).toContain("[redacted:github-token:");
      expect(databaseBytes(copy)).not.toContain(token);
      const stored = live.$client.prepare("SELECT event_id AS id, payload_json AS json, payload_v8 AS v8 FROM events ORDER BY sequence").all() as Array<{ id: string; json: string; v8: Buffer | null }>;
      expect(JSON.parse(stored[0]!.json)).toMatchObject({ output: expect.stringMatching(/^GITHUB_TOKEN=\[redacted:github-token:[0-9a-f]{6}\]\n$/u) });
      expect(deserialize(stored[0]!.v8!)).toEqual(JSON.parse(stored[0]!.json));
      expect(stored[1]!.v8).toBeNull();
      const audit = JSON.parse(live.$client.prepare("SELECT violations_json FROM audits WHERE audit_id = 'a1'").pluck().get() as string) as Array<{ message: string }>;
      expect(audit[0]!.message).toMatch(/^Token \[redacted:github-token:[0-9a-f]{6}\] is committed$/u);
      // History still counts the violation as the same one.
      expect(live.$client.prepare("SELECT violation_key FROM audit_violations WHERE audit_id = 'a1'").pluck().all()).toEqual(keyBefore);

      const ledgerText = readFileSync(ledger, "utf8");
      expect(ledgerText).not.toContain(token);
      const lines = ledgerText.split("\n").filter(Boolean).map(line => JSON.parse(line) as Record<string, unknown>);
      expect(lines[0]).toEqual({ type: "event", eventId: "in-file" });
      expect(lines[2]).toMatchObject({
        preimages: { "src/a.py": { withheld: { sha256: createHash("sha256").update(preimage).digest("hex"), bytes: Buffer.byteLength(preimage) } } },
      });
      const log = readFileSync(join(home, "daemon.log"), "utf8");
      expect(log).not.toContain(token);
      expect(log.endsWith("started\n")).toBe(true);

      const rowsAfterFirst = live.$client.prepare("SELECT payload_json FROM events ORDER BY sequence").pluck().all();
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(live.$client.prepare("SELECT payload_json FROM events ORDER BY sequence").pluck().all()).toEqual(rowsAfterFirst);
      expect(readFileSync(ledger, "utf8")).toBe(ledgerText);
      expect(readFileSync(join(home, "daemon.log"), "utf8")).toBe(log);
    } finally {
      live.$client.close();
    }
  });

  it("follows no link at a checkout's .rerail folder", async () => {
    const root = await temporaryRoot();
    const home = join(root, "home");
    vi.stubEnv("RERAIL_HOME", home);
    vi.spyOn(process.stdout, "write").mockReturnValue(true);
    const checkout = join(root, "repo");
    const elsewhere = join(root, "elsewhere");
    const token = `ghp_${randomUUID().replaceAll("-", "")}abcd`;
    const outside = join(elsewhere, "sessions", "x", "events.jsonl");
    mkdirSync(join(elsewhere, "sessions", "x"), { recursive: true });
    const line = `${JSON.stringify({ type: "sample", item: { ref: { source: "host:event", id: "e" }, text: token, metadata: {} } })}\n`;
    writeFileSync(outside, line);
    mkdirSync(checkout);
    // A Git checkout keeps its identity in .git, so the planted .rerail link is only where its ledgers would be.
    spawnSync("git", ["init", "-q", checkout]);
    linkFolder(elsewhere, join(checkout, ".rerail"));
    const database = openRerailDatabase(join(home, "rerail.sqlite"));
    try {
      recordCheckout(database, checkout);
    } finally {
      database.$client.close();
    }

    expect(await runScrubCommand([], () => "usage")).toBe(0);
    expect(readFileSync(outside, "utf8")).toBe(line);
  });
});

/** A Rerail home recording one checkout, with an event that holds a token earlier builds stored. */
async function scrubFixture() {
  const root = await temporaryRoot();
  const home = join(root, "home");
  vi.stubEnv("RERAIL_HOME", home);
  const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);
  const checkout = join(root, "repo");
  mkdirSync(checkout);
  const token = `ghp_${randomUUID().replaceAll("-", "")}abcd`;
  const live = openRerailDatabase(join(home, "rerail.sqlite"));
  const { repositoryKey } = recordCheckout(live, checkout);
  const recordedCheckout = live.$client.prepare("SELECT checkout_path FROM checkouts").pluck().get() as string;
  live.$client.prepare("INSERT INTO sessions (session_id, host, cwd, repository_id, started_at, ended_at) VALUES ('s1', 'omp', ?, ?, 1, 2)")
    .run(checkout, repositoryKey);
  live.$client.prepare("INSERT INTO events (session_id, event_id, kind, observed_at, payload_json) VALUES ('s1', 'e1', 'user-prompt', 1, ?)")
    .run(JSON.stringify({ text: `use ${token}` }));
  const sessions = join(recordedCheckout, ".rerail", "sessions");
  const ledger = join(sessions, createHash("sha256").update("s1").digest("hex"), "events.jsonl");
  mkdirSync(join(ledger, ".."), { recursive: true });
  const printed = () => output.mock.calls.map(([chunk]) => String(chunk)).join("");
  return { root, home, checkout: recordedCheckout, sessions, ledger, token, live, printed };
}

const systemTool = (name: string): string => join(process.env.SystemRoot ?? "C:\\Windows", "System32", name);

/**
 * Takes from this account the right to list `folder` and no other: a deny entry on the folder alone on Windows (its own
 * `whoami` and `icacls` by path, as Git Bash puts a `whoami` of its own first on PATH), mode `0300` elsewhere.
 */
function denyListing(folder: string): { restore: () => void } {
  if (process.platform !== "win32") {
    chmodSync(folder, 0o300);
    return { restore: () => chmodSync(folder, 0o700) };
  }
  const me = /"(S-1-[\d-]+)"\s*$/u.exec(execFileSync(systemTool("whoami.exe"), ["/user", "/fo", "csv", "/nh"], { encoding: "utf8" }))?.[1] ?? "";
  execFileSync(systemTool("icacls.exe"), [folder, "/deny", `*${me}:(RD)`], { stdio: "ignore" });
  return { restore: () => execFileSync(systemTool("icacls.exe"), [folder, "/remove:d", `*${me}`], { stdio: "ignore" }) };
}

/**
 * Whether listing `folder` is refused: root reads past a mode, and on Windows a process whose Backup privilege is on past
 * a deny entry, which {@link backupPrivilegeSwitch} turns off.
 */
function refusesListing(folder: string): boolean {
  try {
    readdirSync(folder);
    return false;
  } catch {
    return true;
  }
}

function sampleLine(text: string): string {
  return `${JSON.stringify({ type: "sample", item: { ref: { source: "host:event", id: `e:${randomUUID()}` }, text, metadata: {} } })}\n`;
}

describe("rerail scrub alongside running sessions", () => {
  it("scrubs a stored event whose text is no JSON as text, and the events after it", async () => {
    const { token, live } = await scrubFixture();
    try {
      const event = live.$client.prepare("INSERT INTO events (session_id, event_id, kind, observed_at, payload_json) VALUES ('s1', ?, 'user-prompt', 1, ?)");
      // The closing brace gone, as a damaged file or a hand edit leaves it.
      event.run("e2", `{"text":"use ${token}"`);
      event.run("e3", JSON.stringify({ text: `use ${token} again` }));

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const stored = live.$client.prepare("SELECT event_id AS id, payload_json AS json FROM events ORDER BY sequence").all() as Array<{ id: string; json: string }>;
      expect(stored.map(row => row.id)).toEqual(["e1", "e2", "e3"]);
      for (const row of stored) expect(row.json).not.toContain(token);
      expect(stored[1]!.json.startsWith(`{"text":"use `)).toBe(true);
    } finally {
      live.$client.close();
    }
  });

  it("reports a database rewrite that fails, still scrubs the rows, ledgers and daemon.log, and exits 1", async () => {
    const { home, ledger, token, live, printed } = await scrubFixture();
    try {
      writeFileSync(ledger, sampleLine(`GITHUB_TOKEN=${token}`));
      writeFileSync(join(home, "daemon.log"), `token ${token} rejected\n`);
      erase.failure = new Error("database is locked");

      expect(await runScrubCommand([], () => "usage")).toBe(1);

      expect(printed()).toContain("database is locked");
      expect(live.$client.prepare("SELECT payload_json FROM events").pluck().get()).not.toContain(token);
      expect(readFileSync(ledger, "utf8")).not.toContain(token);
      expect(readFileSync(join(home, "daemon.log"), "utf8")).not.toContain(token);
      erase.failure = undefined;
      expect(await runScrubCommand([], () => "usage")).toBe(0);
    } finally {
      live.$client.close();
    }
  });

  it("scrubs the ledgers of the sessions it records in a records folder this account may not list, and names the folder", async ({ skip }) => {
    skip(!POSIX_MODES, NO_POSIX_MODES);
    const { sessions, ledger, token, live, printed } = await scrubFixture();
    try {
      writeFileSync(ledger, sampleLine(`GITHUB_TOKEN=${token}`));
      // As a records folder another account shares is to this one: it may pass through and make a folder, not list.
      chmodSync(sessions, 0o311);
      expect(() => readdirSync(sessions)).toThrow(/EACCES/u);
      try {
        expect(await runScrubCommand([], () => "usage")).toBe(0);
      } finally {
        chmodSync(sessions, 0o700);
      }
      expect(readFileSync(ledger, "utf8")).not.toContain(token);
      expect(printed()).toContain(
        `Could not list ${sessions} (EACCES): scrubbed the 1 session folder the database records there; a session it does not record is left.\n`,
      );
    } finally {
      live.$client.close();
    }
  });

  describe("with this process's Backup and Restore privileges off", () => {
    const { withoutBackupPrivileges } = backupPrivilegeSwitch();

    it("scrubs the held steers of the sessions it records in a held-steer folder this account may not list, and names the folder", async ({ skip }) => {
      const { sessions, token, live, printed } = await scrubFixture();
      const pending = join(sessions, "claude-code-pending");
      const file = join(pending, `${createHash("sha256").update("s1").digest("hex")}.json`);
      try {
        mkdirSync(pending);
        writeFileSync(file, JSON.stringify([{ sessionId: "s1", requested: "steer", mechanism: "deferred-context", content: `use ${token}`, ruleIds: [], rules: [] }]));
        // As a held-steer folder another account made in a records folder both share: this one adds files, never lists.
        const listing = denyListing(pending);
        try {
          await withoutBackupPrivileges(async () => {
            if (!refusesListing(pending)) skip("this process lists past the denial");
            expect(await runScrubCommand([], () => "usage")).toBe(0);
          });
        } finally {
          listing.restore();
        }
        expect(readFileSync(file, "utf8")).not.toContain(token);
        expect(printed()).toContain("Scrubbed 0 lines in 0 session ledgers and 1 held steer file ");
        const unlisted = printed().split("\n").find(line => line.startsWith(`Could not list ${pending} `))?.slice(`Could not list ${pending} `.length);
        expect(unlisted).toMatch(/^\(E(?:ACCES|PERM)\): scrubbed the 1 held steer file the database records there; a session it does not record is left\.$/u);
      } finally {
        live.$client.close();
      }
    });

    it("names a held-steer folder this account may not list when the database records none of its steers", async ({ skip }) => {
      const { sessions, token, live, printed } = await scrubFixture();
      const pending = join(sessions, "claude-code-pending");
      // A steer held for a session this database does not record, as another account's hook would hold one.
      const file = join(pending, `${createHash("sha256").update("s2").digest("hex")}.json`);
      try {
        mkdirSync(pending);
        writeFileSync(file, JSON.stringify([{ sessionId: "s2", requested: "steer", mechanism: "deferred-context", content: `use ${token}`, ruleIds: [], rules: [] }]));
        const listing = denyListing(pending);
        try {
          await withoutBackupPrivileges(async () => {
            if (!refusesListing(pending)) skip("this process lists past the denial");
            expect(await runScrubCommand([], () => "usage")).toBe(0);
          });
        } finally {
          listing.restore();
        }
        expect(readFileSync(file, "utf8")).toContain(token);
        const unlisted = printed().split("\n").find(line => line.startsWith(`Could not list ${pending} `))?.slice(`Could not list ${pending} `.length);
        expect(unlisted).toMatch(/^\(E(?:ACCES|PERM)\): scrubbed the 0 held steer files the database records there; a session it does not record is left\.$/u);
      } finally {
        live.$client.close();
      }
    });
  });

  it("loses no line a process appends to daemon.log or a ledger while it scrubs them", async () => {
    const { root, home, ledger, token, live } = await scrubFixture();
    const log = join(home, "daemon.log");
    try {
      // Redacted, the token is shorter and each password longer, so the ledger is rewritten in place and the log
      // after making room.
      writeFileSync(ledger, sampleLine(`GITHUB_TOKEN=${token}`).repeat(20));
      writeFileSync(log, "password=k7Qm2xVp9Lw4\n".repeat(20));
      const stop = join(root, "stop");
      const appender = "const fs = require('node:fs'); const [log, ledger, stop] = process.argv.slice(1); "
        + "const pause = new Int32Array(new SharedArrayBuffer(4)); "
        + "for (let i = 0; !fs.existsSync(stop); i += 1) { fs.appendFileSync(log, `appended ${i}\\n`); "
        + "fs.appendFileSync(ledger, JSON.stringify({ type: 'event', eventId: `appended-${i}` }) + '\\n'); Atomics.wait(pause, 0, 0, 1); }";
      const child = spawn(process.execPath, ["-e", appender, log, ledger, stop], { stdio: "ignore" });
      const exited = new Promise(resolve => child.once("exit", resolve));
      try {
        while (!readFileSync(log, "utf8").includes("appended 0")) await delay(5);
        // Each write of the scrub to either file first waits for an append after its read of it. Left to the clock, the
        // whole scrub could fall between two appends, as Windows wakes the appender's 1 ms wait only every 15.6 ms or so.
        appendsBetween.waited.set(ledger, 0).set(log, 0);
        const scrubbed = await runScrubCommand([], () => "usage");
        expect(appendsBetween.stalled).toBeUndefined();
        expect(scrubbed).toBe(0);
        expect(appendsBetween.waited.get(ledger)).toBeGreaterThan(0);
        expect(appendsBetween.waited.get(log)).toBeGreaterThan(0);
      } finally {
        writeFileSync(stop, "");
        await exited;
      }

      const logLines = readFileSync(log, "utf8").split("\n").slice(0, -1).map(line => line.trimEnd());
      expect(logLines.slice(0, 20)).toEqual(Array(20).fill("password=[redacted:password]"));
      const appended = logLines.slice(20);
      expect(appended).toEqual(appended.map((_, index) => `appended ${index}`));
      const entries = readFileSync(ledger, "utf8").split("\n").slice(0, -1).map(line => JSON.parse(line) as { type: string; eventId?: string });
      expect(JSON.stringify(entries.slice(0, 20))).not.toContain(token);
      expect(entries.slice(20).map(entry => entry.eventId)).toEqual(appended.map((_, index) => `appended-${index}`));
    } finally {
      live.$client.close();
    }
  });

  it("scrubs held steers under the lock their hook takes, keeping a steer a hook holds meanwhile", async () => {
    const { sessions, token, live } = await scrubFixture();
    try {
      const file = join(sessions, "claude-code-pending", `${createHash("sha256").update("s1").digest("hex")}.json`);
      mkdirSync(join(file, ".."), { recursive: true });
      const steer = (content: string) => ({ sessionId: "s1", requested: "steer", mechanism: "deferred-context", content, ruleIds: [], rules: [] });
      writeFileSync(file, JSON.stringify([steer(`use ${token}`)]));
      const locked = Promise.withResolvers<void>();
      const release = Promise.withResolvers<void>();
      const hook = withPendingFileLock(file, async () => {
        locked.resolve();
        await release.promise;
        writeFileSync(file, JSON.stringify([steer(`use ${token}`), steer("a later steer")]));
      });
      await locked.promise;
      const scrub = runScrubCommand([], () => "usage");
      await delay(100);
      release.resolve();
      await hook;
      expect(await scrub).toBe(0);

      const held = JSON.parse(readFileSync(file, "utf8")) as Array<{ content: string }>;
      expect(held.map(delivery => delivery.content)).toEqual([expect.stringMatching(/^use \[redacted:github-token:[0-9a-f]{6}\]$/u), "a later steer"]);
    } finally {
      live.$client.close();
    }
  });
});

// SQLite keeps a type with each value: one changed byte in a damaged file, or the SQL edit each case runs, stores a text
// as a BLOB of the same bytes (or a BLOB as a text), which better-sqlite3 reads back as a Buffer (or a string).
describe("rerail scrub over a value stored as another type than its column's", () => {
  const storedValues = (live: Awaited<ReturnType<typeof scrubFixture>>["live"], sql: string) => live.$client.prepare(sql).pluck().all();

  it("reads a checkout path stored as a BLOB as its text, and scrubs that checkout's ledgers and daemon.log", async () => {
    const { home, ledger, token, live, printed } = await scrubFixture();
    try {
      writeFileSync(ledger, sampleLine(`GITHUB_TOKEN=${token}`));
      writeFileSync(join(home, "daemon.log"), `token ${token} rejected\n`);
      live.$client.exec("UPDATE checkouts SET checkout_path = CAST(checkout_path AS BLOB)");
      expect(storedValues(live, "SELECT typeof(checkout_path) FROM checkouts")).toEqual(["blob"]);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      expect(readFileSync(ledger, "utf8")).not.toContain(token);
      expect(readFileSync(join(home, "daemon.log"), "utf8")).not.toContain(token);
      expect(printed()).toContain("Scrubbed 1 line in 1 session ledger and 0 held steer files across 1 checkout; 1 line of daemon.log.\n");
    } finally {
      live.$client.close();
    }
  });

  it("reads an audit's error text stored as a BLOB as its text, and redacts it", async () => {
    const { root, token, live, printed } = await scrubFixture();
    try {
      const error = `Rule audit failed: git fetch said: could not read from https://ci:${token}@git.example.invalid/alpha.git`;
      live.$client.prepare("INSERT INTO repository_audits (workspace_root, session_id, status, started_at, error) VALUES (?, 's1', 'failed', 1, ?)").run(root, error);
      live.$client.prepare(
        "INSERT INTO audit_requests (id, session_id, workspace_root, scope, mode, paths_json, status, created_at, audit_ids_json, error) "
          + "VALUES ('r1', 's1', ?, 'repository', 'log', '[]', 'failed', 1, '[]', ?)",
      ).run(root, error);
      live.$client.exec("UPDATE repository_audits SET error = CAST(error AS BLOB) WHERE error IS NOT NULL");
      live.$client.exec("UPDATE audit_requests SET error = CAST(error AS BLOB) WHERE error IS NOT NULL");
      const errors = "SELECT typeof(error) FROM repository_audits UNION ALL SELECT typeof(error) FROM audit_requests";
      expect(storedValues(live, errors)).toEqual(["blob", "blob"]);

      const code = await runScrubCommand([], () => "usage");

      expect(printed()).not.toContain("Could not scrub");
      expect(code).toBe(0);
      expect(storedValues(live, errors)).toEqual(["text", "text"]);
      for (const stored of storedValues(live, "SELECT error FROM repository_audits UNION ALL SELECT error FROM audit_requests")) {
        expect(stored).toMatch(/^Rule audit failed: git fetch said: could not read from https:\/\/ci:\[redacted:/u);
        expect(stored).not.toContain(token);
      }
      expect(printed()).toContain(", 2 error messages.\n");
    } finally {
      live.$client.close();
    }
  });

  it("scrubs an event text stored as a BLOB that is no JSON as text", async () => {
    const { token, live, printed } = await scrubFixture();
    try {
      live.$client.prepare("INSERT INTO events (session_id, event_id, kind, observed_at, payload_json) VALUES ('s1', 'e2', 'user-prompt', 1, ?)")
        .run(`{"text":"use ${token}"`);
      live.$client.exec("UPDATE events SET payload_json = CAST(payload_json AS BLOB) WHERE event_id = 'e2'");

      const code = await runScrubCommand([], () => "usage");

      expect(printed()).not.toContain("Could not scrub");
      expect(code).toBe(0);
      const stored = live.$client.prepare("SELECT typeof(payload_json) AS type, payload_json AS json FROM events WHERE event_id = 'e2'").get() as { type: string; json: string };
      expect(stored.type).toBe("text");
      expect(stored.json).not.toContain(token);
      expect(stored.json.startsWith(`{"text":"use `)).toBe(true);
    } finally {
      live.$client.close();
    }
  });

  it("reads an event's node:v8 copy stored as a text as its bytes, and scrubs it", async () => {
    const { token, live, printed } = await scrubFixture();
    try {
      const output = { kind: "result", toolName: "Bash", output: `GITHUB_TOKEN=${token}\n` };
      live.$client.prepare("INSERT INTO events (session_id, event_id, kind, observed_at, payload_json, payload_v8) VALUES ('s1', 'e2', 'result', 1, ?, ?)")
        .run(JSON.stringify(output), serialize(output));
      live.$client.exec("UPDATE events SET payload_v8 = CAST(payload_v8 AS TEXT) WHERE event_id = 'e2'");
      expect(storedValues(live, "SELECT typeof(payload_v8) FROM events WHERE event_id = 'e2'")).toEqual(["text"]);

      const code = await runScrubCommand([], () => "usage");

      expect(printed()).not.toContain("Could not scrub");
      expect(code).toBe(0);
      const stored = live.$client.prepare("SELECT payload_json AS json, payload_v8 AS v8 FROM events WHERE event_id = 'e2'").get() as { json: string; v8: Buffer };
      expect(JSON.parse(stored.json)).toMatchObject({ output: expect.stringMatching(/^GITHUB_TOKEN=\[redacted:github-token:[0-9a-f]{6}\]\n$/u) });
      expect(deserialize(stored.v8)).toEqual(JSON.parse(stored.json));
    } finally {
      live.$client.close();
    }
  });

  it("names a checkout whose session files fail to be read as left, and still scrubs the next checkout and daemon.log", async () => {
    const { root, home, checkout, sessions, ledger, token, live, printed } = await scrubFixture();
    try {
      writeFileSync(ledger, sampleLine(`GITHUB_TOKEN=${token}`));
      writeFileSync(join(home, "daemon.log"), `token ${token} rejected\n`);
      // A second checkout, read after the first (`ORDER BY checkout_path`), with a ledger of its own.
      const next = join(root, "repo2");
      mkdirSync(next);
      recordCheckout(live, next);
      const nextSessions = join(live.$client.prepare("SELECT checkout_path FROM checkouts WHERE checkout_path <> ?").pluck().get(checkout) as string, ".rerail", "sessions");
      const nextLedger = join(nextSessions, createHash("sha256").update("s1").digest("hex"), "events.jsonl");
      mkdirSync(join(nextLedger, ".."), { recursive: true });
      writeFileSync(nextLedger, sampleLine(`GITHUB_TOKEN=${token}`));
      failingListing.folder = sessions;

      expect(await runScrubCommand([], () => "usage")).toBe(1);

      expect(readFileSync(ledger, "utf8")).toContain(token);
      expect(readFileSync(nextLedger, "utf8")).not.toContain(token);
      expect(readFileSync(join(home, "daemon.log"), "utf8")).not.toContain(token);
      expect(printed()).toContain("Scrubbed 1 line in 1 session ledger and 0 held steer files across 2 checkouts; 1 line of daemon.log.\n");
      expect(printed()).toContain(`Left the session files of ${checkout} (EIO: i/o error, opendir '${sessions}'); run rerail scrub again.\n`);
    } finally {
      live.$client.close();
    }
  });
});

describe("rewriting a file other processes append to", () => {
  async function appendedFile(text: string): Promise<string> {
    const path = join(await temporaryRoot(), "appended.log");
    writeFileSync(path, text);
    return path;
  }
  const opener = (path: string) => async (flags: number) => await open(path, flags);
  const lines = (path: string) => readFileSync(path, "utf8").split("\n").map(line => line.trimEnd());

  it("writes shorter lines over the old ones and keeps a line appended between its read and its write", async () => {
    const path = await appendedFile("keep 1\nsecret-0123456789abcdef\nkeep 2\n");
    let appended = false;
    const changed = await rewriteAppendedFile(opener(path), line => {
      if (!appended) {
        appended = true;
        appendFileSync(path, "appended\n");
      }
      return line.startsWith("secret-") ? "[redacted]" : undefined;
    });
    expect(changed).toBe(1);
    expect(lines(path)).toEqual(["keep 1", "[redacted]", "keep 2", "appended", ""]);
  });

  it("makes room for longer lines without writing over a line appended before or after the room", async () => {
    const path = await appendedFile("keep 1\nsecret\nkeep 2\n");
    let reads = 0;
    const changed = await rewriteAppendedFile(opener(path), line => {
      if (line === "keep 1") {
        reads += 1;
        appendFileSync(path, `appended ${reads}\n`);
      }
      return line === "secret" ? "[redacted:a-longer-replacement]" : undefined;
    });
    expect(changed).toBe(1);
    expect(lines(path)).toEqual(["keep 1", "[redacted:a-longer-replacement]", "keep 2", "appended 1", "appended 2", ""]);
  });

  it("leaves a file whose unfinished last line would change", async () => {
    const path = await appendedFile("keep\npassword=k7Qm2");
    expect(await rewriteAppendedFile(opener(path), line => (line.startsWith("password=") ? "x" : undefined))).toBeUndefined();
    expect(readFileSync(path, "utf8")).toBe("keep\npassword=k7Qm2");
  });
});

describe("the hint after an update", () => {
  it("is given once where there is a database to scrub, and never where there is none", async () => {
    const withDatabase = join(await temporaryRoot(), "home");
    openRerailDatabase(join(withDatabase, "rerail.sqlite")).$client.close();
    expect(scrubHintOnce(withDatabase)).toContain("rerail scrub");
    expect(scrubHintOnce(withDatabase)).toBeUndefined();

    const empty = await temporaryRoot();
    expect(scrubHintOnce(empty)).toBeUndefined();
    openRerailDatabase(join(empty, "rerail.sqlite")).$client.close();
    expect(scrubHintOnce(empty)).toBeUndefined();
  });
});
