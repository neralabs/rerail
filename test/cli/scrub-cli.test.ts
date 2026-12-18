import { createHash, randomUUID } from "node:crypto";
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { appendFileSync, chmodSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, unlinkSync, utimesSync, writeFileSync } from "node:fs";
import { type FileHandle, mkdtemp, open } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { deserialize, serialize } from "node:v8";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import { runResetCommand } from "../../src/cli/project-cli.js";
import { rewriteAppendedFile, runScrubCommand, scrubHintOnce } from "../../src/cli/scrub-cli.js";
import {
  DATABASE_RECOVERY_ADVICE, HOOK_FAILURES_FILE, openRerailDatabase, readHookFailures, recordCheckout, recordFindings, RR_CHILDREN_FOLDER, stableJsonText,
  TEMP_CHILD_FOLDER_PREFIX,
} from "../../src/engine/index.js";
import { withPendingFileLock } from "../../src/harness/index.js";
import { damageTable } from "../support/engine/damaged-page.js";
import { createFileBeforeStateBasedHistory } from "../support/storage/schema-before-state-based-history.js";
import { backupPrivilegeSwitch } from "../support/platform/backup-privileges.js";
import { NO_POSIX_MODES, POSIX_MODES } from "../support/platform/file-mode.js";
import { linkFolder } from "../support/platform/links.js";
import { removeFolder } from "../support/platform/remove-folder.js";

/** The writers of a session's records and their stores, which the runtime's index does not export. */
const sessionRecords = await vi.importActual<typeof import("../../src/runtime/session-records.js")>("../../src/runtime/session-records.js");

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
/** Resolves once `acquireLock` hits `EEXIST` on `path`, proving a contender reached the held lock file. */
const lockContended = vi.hoisted(() => ({ path: undefined as string | undefined, onContended: undefined as (() => void) | undefined }));
vi.mock("node:fs/promises", async () => {
  const actual = await vi.importActual<typeof import("node:fs/promises")>("node:fs/promises");
  return {
    ...actual,
    opendir: async (...args: Parameters<typeof actual.opendir>) => {
      if (args[0] !== failingListing.folder) return await actual.opendir(...args);
      throw Object.assign(new Error(`EIO: i/o error, opendir '${failingListing.folder}'`), { code: "EIO" });
    },
    writeFile: async (...args: Parameters<typeof actual.writeFile>) => {
      try {
        return await actual.writeFile(...args);
      } catch (error) {
        if (args[0] === lockContended.path && (error as NodeJS.ErrnoException).code === "EEXIST") lockContended.onContended?.();
        throw error;
      }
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
  lockContended.path = undefined;
  lockContended.onContended = undefined;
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
  it("scrubs both parts of the hook failure log and keeps the failures readable", async () => {
    const home = await temporaryRoot();
    vi.stubEnv("RERAIL_HOME", home);
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);
    const path = join(home, HOOK_FAILURES_FILE);
    const key = "AKIA" + "Z3MPLE7Q2XK4RT6W";
    const marker = "[redacted:aws-access-key:2e9119]";
    const first = { at: 1, host: "codex", event: "SessionStart", session: key, rerail: "0.2.4", agent: null };
    const last = { ...first, at: 2, event: "Stop" };
    writeFileSync(`${path}.1`, `${JSON.stringify({ ...first, reason: `read ${key} failed` })}\n`);
    writeFileSync(path, `{"startedAt":2,"detail":"${key}"}\ncut ${key}\n${JSON.stringify({ ...last, reason: key, agent: `agent ${key}` })}\n`);

    expect(await runScrubCommand([], () => "usage")).toBe(0);
    expect(readFileSync(path, "utf8")).toContain(`{"startedAt":2,"detail":"${marker}"}\ncut ${marker}\n`);
    expect(readHookFailures(home, 0).failures).toEqual([
      { ...first, reason: `read ${marker} failed` }, { ...last, reason: marker, agent: `agent ${marker}` },
    ]);
    expect(output).toHaveBeenCalledWith("Scrubbed 4 lines in the hook failure log.\n");

    // A hook may still be appending to the live part. No hook appends to the part moved aside.
    const cut = `{"reason":"${key}`;
    writeFileSync(path, cut);
    writeFileSync(`${path}.1`, cut);
    expect(await runScrubCommand([], () => "usage")).toBe(1);
    expect(readFileSync(path, "utf8")).toBe(cut);
    expect(readFileSync(`${path}.1`, "utf8")).toBe(`{"reason":"${marker}`);
    expect(output).toHaveBeenCalledWith(`Unfinished last line in ${path} may still hold a secret.\n`);
  });

  // The copy `rerail update` keeps is the earlier build's file: its own triggers derive its history as scrub writes it.
  it("scrubs the findings of the copy an update from a build before decision 0801 kept, and exits 0", async () => {
    const root = await temporaryRoot();
    const home = join(root, "home");
    mkdirSync(home);
    vi.stubEnv("RERAIL_HOME", home);
    vi.spyOn(process.stdout, "write").mockReturnValue(true);
    openRerailDatabase(join(home, "rerail.sqlite")).$client.close();
    const token = `ghp_${randomUUID().replaceAll("-", "")}abcd`;
    const copy = join(home, "rerail.sqlite.pre-update");
    const older = createFileBeforeStateBasedHistory(copy);
    try {
      older.prepare("INSERT INTO sessions (session_id, host, cwd, started_at) VALUES ('s1', 'omp', ?, 1)").run(root);
      const violation = {
        id: "v1", ruleId: "acme:no-token", clauseId: "token", code: "TOKEN", mode: "log", message: `Token ${token} is committed`,
        path: "src/a.ts", captures: {}, variables: { value: token },
      };
      older.prepare(
        "INSERT INTO audits (audit_id, session_id, workspace_root, scope, mode, revision, rule_provenance_json, paths_json, started_at, finished_at, status, violations_json, failures_json) "
          + "VALUES ('a1', 's1', ?, 'repository', 'log', 1, '[]', '[]', 1, 2, 'completed', ?, '[]')",
      ).run(root, JSON.stringify([violation]));
      const history = older.prepare("SELECT rule_id, violation_key FROM audit_violations WHERE audit_id = 'a1'");
      const before = history.all();
      expect(before).toHaveLength(1);
      older.close();

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      expect(databaseBytes(copy)).not.toContain(token);
      const after = new Database(copy, { readonly: true });
      try {
        expect(after.prepare("SELECT rule_id, violation_key FROM audit_violations WHERE audit_id = 'a1'").all()).toEqual(before);
      } finally {
        after.close();
      }
    } finally {
      if (older.open) older.close();
    }
  });

  // An audit's rewrite and the facts recorded from it are one savepoint: a failure of the facts keeps the old text whole.
  it("keeps the text of an audit whose facts could not be recorded, names its row, scrubs the next, and scrubs it on the next run", async () => {
    const { checkout, token, live, printed } = await scrubFixture();
    try {
      const audit = live.$client.prepare(
        "INSERT INTO audits (audit_id, session_id, workspace_root, scope, mode, revision, rule_provenance_json, paths_json, started_at, finished_at, status, violations_json, failures_json) "
          + "VALUES (?, 's1', ?, 'repository', 'log', 1, '[]', '[]', 1, 2, 'completed', ?, '[]')",
      );
      for (const auditId of ["a1", "a2"]) {
        audit.run(auditId, checkout, JSON.stringify([{
          id: "v1", ruleId: "acme:no-token", clauseId: "token", code: "TOKEN", mode: "log", message: `Token ${token} is committed`,
          path: "src/a.ts", captures: {}, variables: { value: token },
        }]));
      }
      // The facts of a1 cannot be written, as when the disk is full.
      live.$client.exec("CREATE TRIGGER refuse_a1_facts BEFORE INSERT ON audit_violations WHEN NEW.audit_id = 'a1' BEGIN SELECT RAISE(ABORT, 'disk full'); END");
      const stored = live.$client.prepare("SELECT audit_id AS audit, instr(violations_json, ?) > 0 AS secret, (SELECT count(*) FROM audit_violations fact WHERE fact.audit_id = audits.audit_id) AS facts FROM audits ORDER BY audit_id");

      expect(await runScrubCommand([], () => "usage")).toBe(1);
      expect(printed()).toContain("In read order: audits row 1.");
      expect(stored.all(token)).toEqual([{ audit: "a1", secret: 1, facts: 0 }, { audit: "a2", secret: 0, facts: 1 }]);

      live.$client.exec("DROP TRIGGER refuse_a1_facts");
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(stored.all(token)).toEqual([{ audit: "a1", secret: 0, facts: 1 }, { audit: "a2", secret: 0, facts: 1 }]);
    } finally {
      live.$client.close();
    }
  });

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
      const { repositoryKey } = recordCheckout(live, checkout, "person");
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
      // Its facts, as the build that stored it recorded them.
      recordFindings(live, "a1");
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
      recordCheckout(database, checkout, "person");
    } finally {
      database.$client.close();
    }

    expect(await runScrubCommand([], () => "usage")).toBe(0);
    expect(readFileSync(outside, "utf8")).toBe(line);
  });

  it("redacts a password in escaped quotes where JSON text holds it: a ledger's sample, a stored JSON file and daemon.log", async () => {
    const { home, ledger, live } = await scrubFixture();
    const password = "Zk9xQ2mP7vLw8s";
    try {
      // A tool call's sample is its input as JSON text, and a Read of a JSON file stores the file's text.
      const input = { command: `PGPASSWORD="${password}" psql -h localhost -c "select 1"`, description: "Query the database" };
      writeFileSync(ledger, sampleLine(JSON.stringify(input)));
      const packageJson = JSON.stringify({ scripts: { db: `export DB_PASSWORD="${password}" && npm test` } }, null, 2);
      live.$client.prepare("INSERT INTO events (session_id, event_id, kind, observed_at, payload_json) VALUES ('s1', 'e2', 'result', 1, ?)")
        .run(JSON.stringify({ kind: "result", toolName: "Read", output: packageJson }));
      writeFileSync(join(home, "daemon.log"), `rerail: hook input ${JSON.stringify({ command: `export DB_PASSWORD="${password}" && npm test` })}\n`);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const ledgerText = readFileSync(ledger, "utf8");
      expect(ledgerText).not.toContain(password);
      const sample = JSON.parse(ledgerText) as { item: { text: string } };
      expect(JSON.parse(sample.item.text)).toEqual({ ...input, command: 'PGPASSWORD="[redacted:password]" psql -h localhost -c "select 1"' });
      const stored = live.$client.prepare("SELECT payload_json FROM events WHERE event_id = 'e2'").pluck().get() as string;
      expect(stored).not.toContain(password);
      const file = JSON.parse((JSON.parse(stored) as { output: string }).output) as unknown;
      expect(file).toEqual({ scripts: { db: 'export DB_PASSWORD="[redacted:password]" && npm test' } });
      expect(readFileSync(join(home, "daemon.log"), "utf8")).not.toContain(password);
    } finally {
      live.$client.close();
    }
  });

  it("keeps a tool call's text and a daemon.log line JSON when it redacts a private key cut off before a quote", async () => {
    const { home, ledger, live } = await scrubFixture();
    const keyLines = ["MIIEvQIBADANBgkqhkiG9w0B", "Zq8Lm2Vx9Rt4Kp7Wn1Xc5Ty3"];
    try {
      // An earlier build stored both unredacted: a tool call's sample is its input as JSON text.
      const input = { command: `printf '%s\\n' "-----BEGIN PRIVATE KEY-----\n${keyLines.join("\n")}" > key.pem` };
      writeFileSync(ledger, sampleLine(JSON.stringify(input)));
      writeFileSync(join(home, "daemon.log"), `rerail: hook input ${JSON.stringify(input)}\n`);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const ledgerText = readFileSync(ledger, "utf8");
      const logLine = readFileSync(join(home, "daemon.log"), "utf8");
      const sample = JSON.parse(ledgerText) as { item: { text: string } };
      for (const text of [sample.item.text, logLine.slice(logLine.indexOf("{"))]) {
        expect(JSON.parse(text), text).toEqual({ command: expect.stringMatching(/^printf '%s\\n' "\[redacted:private-key:[0-9a-f]{6}\]" > key\.pem$/u) });
      }
      for (const line of keyLines) expect(ledgerText + logLine).not.toContain(line);
    } finally {
      live.$client.close();
    }
  });

  // A daemon killed outright leaves its `.rerail` children's folders: copies of source text and findings, unredacted.
  it("removes the .rerail child folders a stopped Rerail process left in the home and the temporary folder, and keeps those of a running one", async () => {
    const { root, home, live, printed } = await scrubFixture();
    const temp = join(root, "temp");
    mkdirSync(temp);
    for (const name of ["TMPDIR", "TEMP", "TMP"]) vi.stubEnv(name, temp);
    try {
      const { pid: gone } = spawnSync(process.execPath, ["-e", ""]);
      const started = Math.round(performance.timeOrigin);
      const left = join(home, RR_CHILDREN_FOLDER, `session-${gone}-${started}-a1b2c3`);
      const running = join(home, RR_CHILDREN_FOLDER, `run-${process.pid}-${started}-d4e5f6`);
      // A command's, run with no home it could write.
      const leftInTemp = join(temp, `${TEMP_CHILD_FOLDER_PREFIX}run-${gone}-${started}-g7h8i9`);
      for (const folder of [left, running, leftInTemp]) {
        mkdirSync(join(folder, "out"), { recursive: true });
        writeFileSync(join(folder, "out", "outputs.rro"), "the source a run read");
      }

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      expect(readdirSync(join(home, RR_CHILDREN_FOLDER))).toEqual([`run-${process.pid}-${started}-d4e5f6`]);
      expect(readdirSync(temp)).toEqual([]);
      expect(printed()).toContain("Removed 2 .rerail child folders a stopped Rerail process left.");
      expect(printed()).toContain(`Left ${running}: Rerail process ${process.pid} still uses it`);
    } finally {
      live.$client.close();
    }
  });

  it("keeps a Rerail home a person made with mkdir private, as a daemon start keeps it", async ({ skip }) => {
    skip(!POSIX_MODES, NO_POSIX_MODES);
    const home = join(await temporaryRoot(), "home");
    mkdirSync(home);
    vi.stubEnv("RERAIL_HOME", home);
    openRerailDatabase(join(home, "rerail.sqlite")).$client.close();
    // After the database is made: making it tightens the home too.
    chmodSync(home, 0o755);
    vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runScrubCommand([], () => "usage")).toBe(0);

    expect(statSync(home).mode & 0o777).toBe(0o700);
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
  const { repositoryKey } = recordCheckout(live, checkout, "person");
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

/** A stored findings list as a damaged file leaves it. */
type Damage = (list: string) => string;

/** The first byte changed, `[` to `{`: the text is no JSON. */
const FIRST_BYTE: Damage = list => `{${list.slice(1)}`;

/** One byte changed inside the list's first key `key`, its first letter to `n`: still JSON, but its item lacks that key. */
const keyByte = (key: string): Damage => list => list.replace(`"${key}":`, `"n${key.slice(1)}":`);

/**
 * The list's one item twice: first with its `message` key changed (`keyByte`), then whole with a message that quotes
 * `password` under a key, whose quotes the list's JSON text escapes (`\"`).
 */
const besideKeyedSecret = (password: string): Damage => list => {
  const item = list.slice(1, -1);
  return `[${keyByte("message")(item)},${item.replace(/"message":"[^"]*"/u, `"message":${JSON.stringify(`DB_PASSWORD="${password}"`)}`)}]`;
};

/** A second `message` key after the first, a number: `JSON.parse` keeps only the number, so the item has no message text. */
const DUPLICATED_MESSAGE: Damage = list => list.replace(/("message":"[^"]*")/u, `$1,"message":1`);

/**
 * The list's one item three times: with a second `message` key (`DUPLICATED_MESSAGE`); with `token` as a key of its
 * captures and its variables; and with a message that quotes `password` under a key, as `besideKeyedSecret` gives it.
 */
const secretsBesideDuplicatedKey = (token: string, password: string): Damage => list => {
  const item = list.slice(1, -1);
  const tokenKey = `{${JSON.stringify(token)}:"x"}`;
  const tokenKeys = item.replace(`"captures":{}`, `"captures":${tokenKey}`).replace(`"variables":{}`, `"variables":${tokenKey}`);
  const quoting = item.replace(/"message":"[^"]*"/u, `"message":${JSON.stringify(`DB_PASSWORD="${password}"`)}`);
  return `[${DUPLICATED_MESSAGE(item)},${tokenKeys},${quoting}]`;
};

/** The file and the statement printed on the two lines after `line`: the delete that finishes the scrub. */
function deletionAfter(printed: string, line: string): { file: string; statement: string } {
  const lines = printed.split("\n");
  const at = lines.indexOf(line);
  return { file: lines[at + 1]!, statement: lines[at + 2]! };
}

/**
 * Four audits a1 to a4 of session s1 and a first result page of a1 whose findings hold `token`, then, as `damage` gives
 * them, a2's violations, a3's failures and the page's violations (a list it does not name stays whole), and the page's
 * failures where `pageFailures` gives them (else none): the history's triggers and the CHECKs, which would refuse such a
 * write, are set aside for it and put back. With `blobs`, each list it writes after the insert is a BLOB of the same
 * bytes, as a damaged type byte leaves it; `a2Key` is a2's key as stored after them, by default its text.
 */
function damageAudits(
  live: ReturnType<typeof openRerailDatabase>,
  root: string,
  token: string,
  damage: { a2Violations?: Damage; a3Failures?: Damage; pageViolations?: Damage; pageFailures?: Damage; blobs?: true; a2Key?: string | Buffer },
): { damagedViolations: string } {
  const stored = (list: string): string | Buffer => (damage.blobs === true ? Buffer.from(list) : list);
  const violations = JSON.stringify([{
    id: "v1", ruleId: "acme:no-token", clauseId: "token", code: "TOKEN", mode: "log", message: `Token ${token}`, path: "a.ts", captures: {}, variables: {},
    fix: { span: { start: { line: 1, column: 1 }, end: { line: 1, column: 6 } }, text: "remove it" },
  }]);
  const failures = JSON.stringify([{ clauseId: "read", code: "adapter-error", stage: "evaluate", message: `read ${token} failed` }]);
  const audit = live.$client.prepare(
    "INSERT INTO audits (audit_id, session_id, workspace_root, scope, mode, revision, rule_provenance_json, paths_json, started_at, finished_at, status, violations_json, failures_json) "
      + "VALUES (?, 's1', ?, 'repository', 'log', 1, '[]', '[]', 1, 2, 'completed', ?, ?)",
  );
  for (const id of ["a1", "a2", "a3", "a4"]) audit.run(id, root, violations, failures);
  const whole: Damage = list => list;
  live.$client.pragma("ignore_check_constraints = ON");
  const triggers = live.$client.prepare("SELECT name, sql FROM sqlite_master WHERE type = 'trigger' AND tbl_name = 'audits'").all() as Array<{ name: string; sql: string }>;
  live.$client.transaction(() => {
    for (const trigger of triggers) live.$client.exec(`DROP TRIGGER "${trigger.name}"`);
    live.$client.prepare("UPDATE audits SET violations_json = ?, audit_id = ? WHERE audit_id = 'a2'")
      .run(stored((damage.a2Violations ?? whole)(violations)), damage.a2Key ?? "a2");
    live.$client.prepare("UPDATE audits SET failures_json = ? WHERE audit_id = 'a3'").run(stored((damage.a3Failures ?? whole)(failures)));
    for (const trigger of triggers) live.$client.exec(trigger.sql);
  })();
  live.$client.prepare("INSERT INTO audit_result_pages (audit_id, page_index, violations_json, failures_json) VALUES ('a1', 0, ?, ?)")
    .run(stored((damage.pageViolations ?? whole)(violations)), stored(damage.pageFailures?.(failures) ?? "[]"));
  live.$client.pragma("ignore_check_constraints = OFF");
  return { damagedViolations: (damage.a2Violations ?? whole)(violations) };
}

describe("rerail scrub alongside running sessions", () => {
  it("scrubs past unreadable event copies, rebuilding only those with a JSON payload", async () => {
    const { home, checkout, token, live, printed } = await scrubFixture();
    try {
      const path = join(home, "rerail.sqlite");
      const payload = { text: `use ${token}` };
      const copy = serialize(payload);
      const damaged = Buffer.from(copy);
      damaged[0] = 0x00;
      live.$client.prepare("UPDATE events SET payload_v8 = ? WHERE event_id = 'e1'").run(copy);
      const event = live.$client.prepare("INSERT INTO events (session_id, event_id, kind, observed_at, payload_json, payload_v8) VALUES ('s1', ?, 'user-prompt', 1, ?, ?)");
      event.run("middle", JSON.stringify(payload), damaged);
      event.run("after", JSON.stringify(payload), copy);
      event.run("clean", "false", copy.subarray(0, 3));
      const placeholder = '{"encoding":"node:v8"}';
      event.run("placeholder", placeholder, damaged);
      event.run("plain", `use ${token}`, damaged);
      // The same placeholder can stand for a readable value that JSON cannot encode.
      const readable = serialize(undefined);
      event.run("undefined", placeholder, readable);
      live.$client.prepare(
        "INSERT INTO audits (audit_id, session_id, workspace_root, scope, mode, revision, rule_provenance_json, paths_json, started_at, finished_at, status, violations_json, failures_json) "
          + "VALUES ('a1', 's1', ?, 'repository', 'log', 1, '[]', '[]', 1, 2, 'completed', '[]', ?)",
      ).run(checkout, JSON.stringify([{ message: `read ${token} failed` }]));

      expect(await runScrubCommand([], () => "usage"), printed()).toBe(0);
      expect(databaseBytes(path)).not.toContain(token);
      const rows = live.$client.prepare<[], { json: string; v8: Buffer | null }>("SELECT payload_json AS json, payload_v8 AS v8 FROM events ORDER BY sequence").all();
      const clean = { text: redacted(payload.text, token) };
      const pair = [JSON.stringify(clean), clean];
      expect(rows.pop()).toEqual({ json: placeholder, v8: readable });
      expect(rows.map(row => row.v8 === null ? [row.json] : [row.json, deserialize(row.v8)]))
        .toEqual([pair, pair, pair, ["false", false], [placeholder], [clean.text]]);

      const first = printed();
      expect(first).toContain(`Rebuilt the unreadable binary copies of 2 events in ${path} from their scrubbed text.\n`);
      expect(first).toContain(`Removed the unreadable binary copies of 2 events in ${path}; their text held no payload to rebuild them from, so those payloads are lost.\n`);
      expect(first).not.toContain(token);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(printed().slice(first.length)).toContain("0 of 7 events, 0 of 1 audit,");
      expect(printed().slice(first.length)).not.toContain("unreadable");
    } finally {
      live.$client.close();
    }
  });

  it("reports a row SQLite refuses to rewrite and scrubs both neighbours and later tables", async () => {
    const { home, token, live, printed, checkout } = await scrubFixture();
    try {
      const client = live.$client;
      const text = JSON.stringify({ text: `use ${token}` });
      client.prepare("INSERT INTO events (session_id, event_id, kind, observed_at, payload_json, payload_v8) VALUES ('s1', 'bad', 'user-prompt', 2, ?, X'00'), ('s1', 'next', 'user-prompt', 3, ?, NULL)")
        .run(text, text);
      client.exec("CREATE TRIGGER refuse BEFORE UPDATE ON events WHEN OLD.event_id = 'bad' BEGIN SELECT RAISE(ABORT, 'cannot write'); END");
      damageAudits(live, checkout, token, {});

      expect(await runScrubCommand([], () => "usage")).toBe(1);
      const clean = redacted(text, token);
      expect(client.prepare("SELECT payload_json FROM events ORDER BY sequence").pluck().all()).toEqual([clean, text, clean]);
      expect(printed()).toContain("2 of 3 events, 4 of 4 audits,");
      const warning = printed().split("\n").find(line => /\b1 row\b/u.test(line));
      expect(warning).toContain(join(home, "rerail.sqlite"));
      expect(warning).toContain("secrets");
      expect(printed()).toMatch(/\bevents row 2\b/u);
      expect(printed()).not.toContain("unreadable");
      expect(printed()).not.toContain(token);
    } finally {
      live.$client.close();
    }
  });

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

  it("redacts a password in the work-link URLs earlier builds stored, one stored as a BLOB too, counts them, and a second run changes nothing", async () => {
    const { home, live, printed } = await scrubFixture();
    try {
      const path = join(home, "rerail.sqlite");
      const password = randomUUID().replaceAll("-", "").slice(0, 18);
      const marker = `[redacted:url-password:${createHash("sha256").update(password).digest("hex").slice(0, 6)}]`;
      const link = live.$client.prepare("INSERT INTO work_links (session_id, kind, reference, url, created_at) VALUES ('s1', ?, ?, ?, 1)");
      link.run("github-pr", "acme/app#7", `https://deploy:${password}@git.example.com/acme/app/pull/7`);
      link.run("linear-issue", "ABC-1", "https://linear.app/example/issue/ABC-1");
      link.run("git-branch", "feature/x", null);
      // A damaged file or a hand edit leaves a URL as a BLOB.
      link.run("git-branch", "deploy", Buffer.from(`https://ci:${password}@git.example.com/acme/app/tree/deploy`));
      const scrubbed = [
        `https://deploy:${marker}@git.example.com/acme/app/pull/7`,
        "https://linear.app/example/issue/ABC-1",
        null,
        `https://ci:${marker}@git.example.com/acme/app/tree/deploy`,
      ];
      const urls = () => live.$client.prepare("SELECT url FROM work_links ORDER BY link_id").pluck().all();

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      expect(urls()).toEqual(scrubbed);
      expect(databaseBytes(path)).not.toContain(password);
      expect(printed()).toMatch(/^Scrubbed .+, 2 work-link URLs[.,]/mu);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(urls()).toEqual(scrubbed);
      expect(printed()).toMatch(/^Scrubbed .+, 0 work-link URLs[.,]/mu);
    } finally {
      live.$client.close();
    }
  });

  it("redacts a key in the audit error messages stored as BLOBs, counts them, exits 0, and a second run changes nothing", async () => {
    const { home, token, live, printed } = await scrubFixture();
    try {
      // A damaged file or a hand edit leaves an error as a BLOB.
      const error = Buffer.from(`git fetch failed: GITHUB_TOKEN=${token} was refused`);
      live.$client.prepare("INSERT INTO repository_audits (workspace_root, session_id, status, started_at, error) VALUES ('/w1', 's1', 'failed', 1, ?)")
        .run(error);
      live.$client.prepare(
        "INSERT INTO audit_requests (id, session_id, workspace_root, scope, mode, paths_json, status, created_at, audit_ids_json, error) "
          + "VALUES ('q1', 's1', '/w1', 'repository', 'log', '[]', 'failed', 1, '[]', ?)",
      ).run(error);
      const errors = () => [
        live.$client.prepare("SELECT error FROM repository_audits WHERE workspace_root = '/w1'").pluck().get(),
        live.$client.prepare("SELECT error FROM audit_requests WHERE id = 'q1'").pluck().get(),
      ];

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const scrubbed = errors();
      const redacted = expect.stringMatching(/^git fetch failed: GITHUB_TOKEN=\[redacted:github-token:[0-9a-f]{6}\] was refused$/u);
      expect(scrubbed).toEqual([redacted, redacted]);
      expect(databaseBytes(join(home, "rerail.sqlite"))).not.toContain(token);
      expect(printed()).toContain(", 2 error messages, ");
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(errors()).toEqual(scrubbed);
      expect(printed()).toContain(", 0 error messages, ");
    } finally {
      live.$client.close();
    }
  });

  it("scrubs the audits around one whose stored violations are no JSON, names it with the delete that finishes, erases the old text and exits 1 until it is deleted", async () => {
    const { root, home, token, live, printed } = await scrubFixture();
    try {
      const path = join(home, "rerail.sqlite");
      const { damagedViolations } = damageAudits(live, root, token, { a2Violations: FIRST_BYTE, a3Failures: FIRST_BYTE, pageViolations: FIRST_BYTE });

      expect(await runScrubCommand([], () => "usage")).toBe(1);

      const rows = live.$client.prepare("SELECT audit_id AS id, violations_json AS v, failures_json AS f FROM audits ORDER BY audit_id").all() as Array<{ id: string; v: string; f: string }>;
      expect(rows.map(row => [row.id, row.v.includes(token), row.f.includes(token)])).toEqual([
        ["a1", false, false], ["a2", true, false], ["a3", false, false], ["a4", false, false],
      ]);
      expect(rows[1]!.v).toBe(damagedViolations);
      expect(rows[2]!.f.startsWith(`{{"clauseId":"read"`)).toBe(true);
      const page = live.$client.prepare("SELECT violations_json FROM audit_result_pages").pluck().get() as string;
      expect(page).not.toContain(token);
      expect(page.startsWith(`{{"id":"v1"`)).toBe(true);
      // The one copy left is a2's violations: the replaced text is gone from the file's free pages and WAL.
      expect(databaseBytes(path).split(token)).toHaveLength(2);
      const lines = printed().split("\n").filter(line => line.startsWith(`In ${path}, `));
      expect(lines).toEqual([
        expect.stringMatching(/^In .+, the stored violations of audit a2 do not read as a findings list \(it is no JSON\), which only a damaged file or a hand edit leaves; left as they are, since a text written there must be JSON where Rerail's violation history reads it, so a secret in them stays until that audit is deleted: to delete it, open the file on the next line with sqlite3 and run the statement on the line after it at its prompt, then run rerail scrub again\.$/u),
        expect.stringMatching(/^In .+, the stored failures of audit a3 do not read as a findings list \(it is no JSON\), which only a damaged file or a hand edit leaves; scrubbed as they are\.$/u),
        expect.stringMatching(/^In .+, the stored violations of result page 0 of audit a1 do not read as a findings list \(it is no JSON\), .+; scrubbed as they are\.$/u),
      ]);
      expect(await runScrubCommand([], () => "usage")).toBe(1);

      // The delete the lines after it name, run as they read, over the schema's triggers and foreign keys: the run after it finishes.
      const { file, statement } = deletionAfter(printed(), lines[0]!);
      expect(file).toBe(path);
      expect(statement).toBe("PRAGMA foreign_keys = ON; DELETE FROM audits WHERE audit_id = 'a2';");
      live.$client.exec(statement);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(live.$client.prepare("SELECT audit_id FROM audits ORDER BY audit_id").pluck().all()).toEqual(["a1", "a3", "a4"]);
      expect(databaseBytes(path).split(token)).toHaveLength(1);
    } finally {
      live.$client.close();
    }
  });

  it("scrubs a stored failures list and a result page's list that are no JSON as text, names each, and exits 0", async () => {
    const { root, home, token, live, printed } = await scrubFixture();
    try {
      const path = join(home, "rerail.sqlite");
      damageAudits(live, root, token, { a3Failures: FIRST_BYTE, pageViolations: FIRST_BYTE });

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const rows = live.$client.prepare("SELECT violations_json || failures_json FROM audits ORDER BY audit_id").pluck().all() as string[];
      expect(rows.map(row => row.includes(token))).toEqual([false, false, false, false]);
      expect(databaseBytes(path).split(token)).toHaveLength(1);
      expect(printed().split("\n").filter(line => line.startsWith(`In ${path}, `))).toEqual([
        expect.stringMatching(/^In .+, the stored failures of audit a3 do not read as a findings list \(.+\), .+; scrubbed as they are\.$/u),
        expect.stringMatching(/^In .+, the stored violations of result page 0 of audit a1 do not read as a findings list \(.+\), .+; scrubbed as they are\.$/u),
      ]);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
    } finally {
      live.$client.close();
    }
  });

  it("names a stored list that is no JSON by a fixed reason, never the parser's message, which quotes the stored text", async () => {
    const { root, home, token, live, printed } = await scrubFixture();
    try {
      const path = join(home, "rerail.sqlite");
      // The parser stops at the token's first byte, and its message quotes the text from there.
      damageAudits(live, root, token, { a3Failures: () => `[${token}]` });

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      expect(printed()).not.toContain(token.slice(0, 8));
      expect(printed().split("\n").filter(line => line.startsWith(`In ${path}, `))).toEqual([
        `In ${path}, the stored failures of audit a3 do not read as a findings list (it is no JSON), which only a damaged file or a hand edit leaves; scrubbed as they are.`,
      ]);
    } finally {
      live.$client.close();
    }
  });

  // The audit store walks every string of an item but what identifies it, whatever its keys, so a list whose item lacks
  // its message reads as any other, stays JSON where the violation history reads it, and needs no delete.
  it("scrubs an audit whose stored violations lack a message, as JSON, with the audits around it, names nothing and exits 0", async () => {
    const { root, home, token, live, printed } = await scrubFixture();
    try {
      const path = join(home, "rerail.sqlite");
      const { damagedViolations } = damageAudits(live, root, token, { a2Violations: keyByte("message") });

      const exitCode = await runScrubCommand([], () => "usage");
      expect(printed()).not.toContain(`Could not scrub ${path}`);
      expect(exitCode).toBe(0);

      const rows = live.$client.prepare("SELECT audit_id AS id, violations_json AS v, failures_json AS f FROM audits ORDER BY audit_id").all() as Array<{ id: string; v: string; f: string }>;
      expect(rows.map(row => [row.id, row.v.includes(token), row.f.includes(token)])).toEqual([
        ["a1", false, false], ["a2", false, false], ["a3", false, false], ["a4", false, false],
      ]);
      expect(JSON.parse(rows[1]!.v)).toEqual(JSON.parse(redacted(damagedViolations, token)));
      expect(live.$client.prepare("SELECT violations_json FROM audit_result_pages").pluck().get()).not.toContain(token);
      expect(databaseBytes(path).split(token)).toHaveLength(1);
      expect(printed().split("\n").filter(line => line.startsWith(`In ${path}, `))).toEqual([]);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(printed()).toContain(", 0 of 4 audits,");
    } finally {
      live.$client.close();
    }
  });

  it("scrubs a stored failures list whose item lacks its message and a result page's list whose fix lacks its text, names neither, and exits 0", async () => {
    const { root, home, token, live, printed } = await scrubFixture();
    try {
      const path = join(home, "rerail.sqlite");
      damageAudits(live, root, token, { a3Failures: keyByte("message"), pageViolations: keyByte("text") });

      const exitCode = await runScrubCommand([], () => "usage");
      expect(printed()).not.toContain(`Could not scrub ${path}`);
      expect(exitCode).toBe(0);

      const rows = live.$client.prepare("SELECT violations_json || failures_json FROM audits ORDER BY audit_id").pluck().all() as string[];
      expect(rows.map(row => row.includes(token))).toEqual([false, false, false, false]);
      // Scrubbed as they are: the damaged key stays as the file left it, its text scrubbed, and the page keeps its fix.
      const failures = live.$client.prepare("SELECT failures_json FROM audits WHERE audit_id = 'a3'").pluck().get() as string;
      expect(JSON.parse(failures)).toEqual([{ clauseId: "read", code: "adapter-error", stage: "evaluate", nessage: redacted(`read ${token} failed`, token) }]);
      const page = JSON.parse(live.$client.prepare("SELECT violations_json FROM audit_result_pages").pluck().get() as string) as Array<{ fix?: unknown }>;
      expect(page.map(violation => violation.fix)).toEqual([{ span: { start: { line: 1, column: 1 }, end: { line: 1, column: 6 } }, next: "remove it" }]);
      expect(databaseBytes(path).split(token)).toHaveLength(1);
      expect(printed().split("\n").filter(line => line.startsWith(`In ${path}, `))).toEqual([]);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
    } finally {
      live.$client.close();
    }
  });

  it("scrubs each string of a failures list and a result page's list whose item lacks its message, so a quoted keyed secret beside a damaged key goes, and exits 0", async () => {
    const { root, home, token, live, printed } = await scrubFixture();
    try {
      const path = join(home, "rerail.sqlite");
      const password = randomUUID().replaceAll("-", "");
      damageAudits(live, root, token, { a3Failures: besideKeyedSecret(password), pageViolations: besideKeyedSecret(password) });

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      expect(databaseBytes(path)).not.toContain(password);
      expect(databaseBytes(path).split(token)).toHaveLength(1);
      const failures = live.$client.prepare("SELECT failures_json FROM audits WHERE audit_id = 'a3'").pluck().get() as string;
      expect((JSON.parse(failures) as unknown[]).map(item => Object.keys(item as object).includes("nessage"))).toEqual([true, false]);
      expect(printed().split("\n").filter(line => line.startsWith(`In ${path}, `))).toEqual([]);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
    } finally {
      live.$client.close();
    }
  });

  it("scrubs a token under a duplicated key or held as a key, beside a quoted keyed secret, in lists whose item lacks its message, and exits 0", async () => {
    const { root, home, token, live, printed } = await scrubFixture();
    try {
      const path = join(home, "rerail.sqlite");
      const password = randomUUID().replaceAll("-", "");
      damageAudits(live, root, token, { a3Failures: DUPLICATED_MESSAGE, pageViolations: secretsBesideDuplicatedKey(token, password) });

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      expect(databaseBytes(path)).not.toContain(password);
      expect(databaseBytes(path).split(token)).toHaveLength(1);
      expect(printed().split("\n").filter(line => line.startsWith(`In ${path}, `))).toEqual([]);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
    } finally {
      live.$client.close();
    }
  });

  it("scrubs as text the findings lists stored as BLOBs that are no JSON, leaves an audit's own violations as stored, and exits 1 until that audit is deleted", async () => {
    const { root, home, token, live, printed } = await scrubFixture();
    try {
      const path = join(home, "rerail.sqlite");
      damageAudits(live, root, token, { a2Violations: FIRST_BYTE, a3Failures: FIRST_BYTE, pageViolations: FIRST_BYTE, pageFailures: FIRST_BYTE, blobs: true });

      const exitCode = await runScrubCommand([], () => "usage");
      expect(printed()).not.toContain(`Could not scrub ${path}`);
      expect(exitCode).toBe(1);

      // Each list's type and whether it holds the token: a2's violations stay as the file left them, a BLOB, and a2's
      // failures, which held the token, are rewritten beside them.
      const audits = live.$client.prepare("SELECT audit_id, typeof(violations_json), instr(CAST(violations_json AS TEXT), ?) > 0, "
        + "typeof(failures_json), instr(CAST(failures_json AS TEXT), ?) > 0 FROM audits ORDER BY audit_id").raw().all(token, token);
      expect(audits).toEqual([
        ["a1", "text", 0, "text", 0], ["a2", "blob", 1, "text", 0], ["a3", "text", 0, "text", 0], ["a4", "text", 0, "text", 0],
      ]);
      const page = live.$client.prepare("SELECT typeof(violations_json), instr(violations_json, ?) > 0, typeof(failures_json), "
        + "instr(failures_json, ?) > 0 FROM audit_result_pages").raw().get(token, token);
      expect(page).toEqual(["text", 0, "text", 0]);
      expect(databaseBytes(path).split(token)).toHaveLength(2);
      const lines = printed().split("\n").filter(line => line.startsWith(`In ${path}, `));
      expect(lines).toEqual([
        expect.stringMatching(/^In .+, the stored violations of audit a2 do not read as a findings list \(.+\), .+; left as they are, .+: to delete it, .+, then run rerail scrub again\.$/u),
        expect.stringMatching(/^In .+, the stored failures of audit a3 do not read as a findings list \(.+\), .+; scrubbed as they are\.$/u),
        expect.stringMatching(/^In .+, the stored violations of result page 0 of audit a1 do not read as a findings list \(.+\), .+; scrubbed as they are\.$/u),
        expect.stringMatching(/^In .+, the stored failures of result page 0 of audit a1 do not read as a findings list \(.+\), .+; scrubbed as they are\.$/u),
      ]);
      expect(await runScrubCommand([], () => "usage")).toBe(1);

      live.$client.exec(deletionAfter(printed(), lines[0]!).statement);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(databaseBytes(path).split(token)).toHaveLength(1);
    } finally {
      live.$client.close();
    }
  });

  it.each<[string, string | Buffer, string, string]>([
    ["stored as a BLOB", Buffer.from("a2"), "a2", "X'6132'"],
    ["a text holding a newline", "a\n2", "CAST(X'610a32' AS TEXT)", "CAST(X'610a32' AS TEXT)"],
  ])("names an audit whose key is %s by its bytes in the delete that finishes, and exits 0 once it runs", async (_, key, named, literal) => {
    const { root, home, token, live, printed } = await scrubFixture();
    try {
      const path = join(home, "rerail.sqlite");
      damageAudits(live, root, token, { a2Violations: FIRST_BYTE, a2Key: key });

      const exitCode = await runScrubCommand([], () => "usage");
      expect(printed()).not.toContain(`Could not scrub ${path}`);
      expect(exitCode).toBe(1);
      const lines = printed().split("\n").filter(line => line.startsWith(`In ${path}, `));
      expect(lines).toEqual([expect.stringMatching(/; left as they are, .+: to delete it, .+, then run rerail scrub again\.$/u)]);
      expect(lines[0]).toContain(`, the stored violations of audit ${named} do not read as a findings list (`);

      // The key as stored, on the statement's one line: a text literal never equals a BLOB, and a newline in one cuts the line.
      const { statement } = deletionAfter(printed(), lines[0]!);
      expect(statement).toBe(`PRAGMA foreign_keys = ON; DELETE FROM audits WHERE audit_id = ${literal};`);
      live.$client.exec(statement);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(live.$client.prepare("SELECT audit_id FROM audits ORDER BY audit_id").pluck().all()).toEqual(["a1", "a3", "a4"]);
      expect(databaseBytes(path).split(token)).toHaveLength(1);
    } finally {
      live.$client.close();
    }
  });

  // Scrub reads events directly. Both commands first reach audit_settings when VACUUM rewrites the file.
  it.each([
    ["scrub", "events", runScrubCommand],
    ["scrub", "audit_settings", runScrubCommand],
    ["reset", "audit_settings", runResetCommand],
  ] as const)("%s gives recovery advice for a damaged %s page", async (command, table, run) => {
    const { home, checkout, token, live, printed } = await scrubFixture();
    live.$client.close();
    const path = join(home, "rerail.sqlite");
    damageTable(path, table);
    vi.spyOn(process, "cwd").mockReturnValue(checkout);

    expect(await run([], () => "usage"), printed()).toBe(1);
    expect(printed()).toContain(path);
    expect(printed()).toContain(table === "events" ? "secrets" : `${path}-wal`);
    expect(printed()).toContain(DATABASE_RECOVERY_ADVICE);
    expect(printed()).not.toContain(`rerail ${command} again`);
    expect(printed()).not.toContain(token);
  });

  it("reports a database rewrite that fails, still scrubs the rows, ledgers and daemon.log, and exits 1", async () => {
    const { home, ledger, token, live, printed } = await scrubFixture();
    try {
      writeFileSync(ledger, sampleLine(`GITHUB_TOKEN=${token}`));
      writeFileSync(join(home, "daemon.log"), `token ${token} rejected\n`);
      erase.failure = new Error("database is locked");

      expect(await runScrubCommand([], () => "usage")).toBe(1);

      expect(printed()).toContain("database is locked");
      expect(printed()).toContain("rerail scrub again");
      expect(printed()).not.toContain(DATABASE_RECOVERY_ADVICE);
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
      const folder = join(ledger, "..");
      chmodSync(sessions, 0o311);
      try {
        chmodSync(folder, 0o311);
        expect(() => readdirSync(sessions)).toThrow(/EACCES/u);
        expect(await runScrubCommand([], () => "usage")).toBe(0);
      } finally {
        chmodSync(sessions, 0o700);
        chmodSync(folder, 0o700);
      }
      expect(readFileSync(ledger, "utf8")).not.toContain(token);
      expect(printed()).toContain(`Could not list ${folder} (EACCES): scrubbed the 1 session file the database records there; unlisted copies are left.\n`);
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

  it("scrubs held steers and their copies without asking for a retry", async () => {
    const { sessions, token, live, printed } = await scrubFixture();
    try {
      const folder = join(sessions, "cursor-pending");
      mkdirSync(folder);
      const id = "AKIA" + "Z3MPLE7Q2XK4RT6W";
      const steer = steerWithIds(token, id);
      const digest = createHash("sha256").update(steer.sessionId).digest("hex");
      const text = JSON.stringify([steer]);
      const files = new Map(["", " (copy)", " - Copy"].map(suffix => [join(folder, `${digest}${suffix}.json`), text]));
      files.set(join(folder, randomUUID()), text);
      files.set(join(folder, `${digest}.json.background`), text);
      files.set(join(folder, "loose text"), JSON.stringify([token]));
      writeFileSync(join(folder, "empty marker"), "");
      files.set(join(folder, `${digest}.json - Copy.calls`), JSON.stringify([{ key: digest, toolUseId: id, note: token }]));
      files.set(join(folder, `mark-${randomUUID()}`), JSON.stringify({ path: id, offset: 0, latestAssistantText: id, nativeTextMode: false, note: token }));
      files.set(join(folder, `start-${randomUUID()}`), JSON.stringify({ owedNote: token }));
      const patches = join(sessions, "codex-pending");
      mkdirSync(patches);
      files.set(join(patches, randomUUID()), JSON.stringify([id, { note: token }]));
      files.set(join(patches, "steers"), JSON.stringify([steer, token]));
      for (const [file, value] of files) writeFileSync(file, value);

      for (const changed of [files.size, 0]) {
        expect(await runScrubCommand([], () => "usage"), printed()).toBe(0);
        expect(printed()).toContain(`and ${changed} held steer files across`);
        for (const [file, value] of files) expect(readFileSync(file, "utf8"), file).toBe(redacted(value, token));
      }
      expect(printed()).toContain(join(folder, `${digest} (copy).json`));
      expect(printed()).not.toContain(`Left ${folder}`);
    } finally {
      live.$client.close();
    }
  });

  it.each(["claude-code-pending - Copy", "claude-code-pending copy", "claude-code-pending (copy)", "archive-pending"])(
    "scrubs held files in a copied folder named %s", async name => {
      const { sessions, token, live, printed } = await scrubFixture();
      try {
        const folder = join(sessions, name);
        mkdirSync(folder);
        const file = join(folder, `${sessionDigest}.json`);
        const text = JSON.stringify([steerWithIds(token, "AKIA" + "Z3MPLE7Q2XK4RT6W")]);
        writeFileSync(file, text);

        expect(await runScrubCommand([], () => "usage"), printed()).toBe(0);
        expect(readFileSync(file, "utf8")).toBe(redacted(text, token));
        expect(printed()).toContain("and 1 held steer file across");
      } finally {
        live.$client.close();
      }
    },
  );

  it("scrubs held steers under the lock their hook takes, keeping a steer a hook holds meanwhile", async () => {
    const { sessions, token, live } = await scrubFixture();
    try {
      const file = join(sessions, "claude-code-pending", `${createHash("sha256").update("s1").digest("hex")}.json`);
      mkdirSync(join(file, ".."), { recursive: true });
      const steer = (content: string) => ({ sessionId: "s1", requested: "steer", mechanism: "deferred-context", content, ruleIds: [], rules: [] });
      writeFileSync(file, JSON.stringify([steer(`use ${token}`)]));
      const locked = Promise.withResolvers<void>();
      const release = Promise.withResolvers<void>();
      const contended = Promise.withResolvers<void>();
      const hook = withPendingFileLock(file, async () => {
        locked.resolve();
        await release.promise;
        writeFileSync(file, JSON.stringify([steer(`use ${token}`), steer("a later steer")]));
      });
      await locked.promise;
      lockContended.path = join(sessions, "claude-code-locks", `${createHash("sha256").update("s1").digest("hex")}.lock`);
      lockContended.onContended = contended.resolve;
      const scrub = runScrubCommand([], () => "usage");
      await contended.promise;
      release.resolve();
      await hook;
      expect(await scrub).toBe(0);

      const held = JSON.parse(readFileSync(file, "utf8")) as Array<{ content: string }>;
      expect(held.map(delivery => delivery.content)).toEqual([expect.stringMatching(/^use \[redacted:github-token:[0-9a-f]{6}\]$/u), "a later steer"]);
    } finally {
      live.$client.close();
    }
  });

  // `rerail feedback` notes an earlier build stored as the coding agent wrote them.
  it("redacts a key in the feedback notes' reasons, one stored as a BLOB too, erases its old text from the file, counts the notes, and a second run changes nothing", async () => {
    const { home, token, live, printed } = await scrubFixture();
    try {
      const note = live.$client.prepare(
        "INSERT INTO steer_feedback (id, rule_id, repository_id, reason, rerail_version, recorded_at) VALUES (?, 'acme:no-log', 'r1', ?, '0.2.2', 1)",
      );
      note.run("n1", `Kept the log: the user runs GITHUB_TOKEN=${token} npm run deploy`);
      // A damaged file or a hand edit leaves a reason as a BLOB.
      note.run("n2", Buffer.from(`Kept the log: CI sets GITHUB_TOKEN=${token}`));
      const reasons = live.$client.prepare("SELECT reason FROM steer_feedback ORDER BY id").pluck();

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const scrubbed = reasons.all();
      expect(scrubbed).toEqual([
        expect.stringMatching(/^Kept the log: the user runs GITHUB_TOKEN=\[redacted:github-token:[0-9a-f]{6}\] npm run deploy$/u),
        expect.stringMatching(/^Kept the log: CI sets GITHUB_TOKEN=\[redacted:github-token:[0-9a-f]{6}\]$/u),
      ]);
      expect(databaseBytes(join(home, "rerail.sqlite"))).not.toContain(token);
      expect(printed()).toContain(", 2 feedback notes.\n");
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(reasons.all()).toEqual(scrubbed);
      expect(printed()).toContain(", 0 feedback notes.\n");
    } finally {
      live.$client.close();
    }
  });

  it("redacts a token held as a key, and one under the first of two equal keys, which the stored value drops", async () => {
    const { root, token, live, printed } = await scrubFixture();
    try {
      const event = live.$client.prepare("INSERT INTO events (session_id, event_id, kind, observed_at, payload_json, payload_v8) VALUES ('s1', ?, 'call', 1, ?, ?)");
      const grant = { kind: "call", toolName: "mcp__vault__grant", input: { grants: { [token]: "read" } } };
      event.run("as-key", stableJsonText(grant), serialize(grant));
      // Only a hand edit repeats a key, and an event's text is read only where its node:v8 copy is gone too.
      event.run("repeated", `{"kind":"call","toolName":"note","input":{"note":"${token}","note":"x"}}`, null);
      // A quoted value only the text rule reads, from one string's quote to the next string (`token='` ... `'`): no
      // string of the stored value holds a secret, so the store writes the row as it is.
      const asStored = stableJsonText({ kind: "call", toolName: "pin", input: { a: "token='", b: "Zk9xQ2mP7vLw8s'" } })!;
      event.run("as-stored", asStored, null);
      const violations = JSON.stringify([{
        id: "v1", ruleId: "acme:no-token", clauseId: "token", code: "TOKEN", mode: "log", message: "x", path: "src/a.ts", captures: {}, variables: {},
      }]);
      live.$client.prepare(
        "INSERT INTO audits (audit_id, session_id, workspace_root, scope, mode, revision, rule_provenance_json, paths_json, started_at, finished_at, status, violations_json, failures_json) "
          + "VALUES ('a1', 's1', ?, 'repository', 'log', 1, '[]', '[]', 1, 2, 'completed', ?, '[]')",
      ).run(join(root, "repo"), violations.replace('"message":', `"message":"${token}","message":`));

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const rows = live.$client.prepare("SELECT event_id AS id, payload_json AS json, payload_v8 AS v8 FROM events ORDER BY sequence")
        .all() as Array<{ id: string; json: string; v8: Buffer | null }>;
      for (const row of rows) expect(row.json, row.id).not.toContain(token);
      const stored = new Map(rows.map(row => [row.id, row]));
      const marker = `[redacted:github-token:${createHash("sha256").update(token).digest("hex").slice(0, 6)}]`;
      expect(JSON.parse(stored.get("as-key")!.json)).toEqual({ ...grant, input: { grants: { [marker]: "read" } } });
      expect(deserialize(stored.get("as-key")!.v8!)).toEqual(JSON.parse(stored.get("as-key")!.json));
      expect(JSON.parse(stored.get("repeated")!.json)).toEqual({ kind: "call", toolName: "note", input: { note: "x" } });
      expect(stored.get("as-stored")!.json).toBe(asStored);
      expect(live.$client.prepare("SELECT violations_json FROM audits WHERE audit_id = 'a1'").pluck().get()).toBe(violations);
      expect(printed()).toContain("3 of 4 events, 1 of 1 audit,");

      const rowsAfterFirst = live.$client.prepare("SELECT payload_json FROM events ORDER BY sequence").pluck().all();
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(live.$client.prepare("SELECT payload_json FROM events ORDER BY sequence").pluck().all()).toEqual(rowsAfterFirst);
      expect(printed()).toContain("0 of 4 events, 0 of 1 audit,");
    } finally {
      live.$client.close();
    }
  });
});

/** `text` with each copy of `token`, a fixture's, as the scrub redacts it. */
const redacted = (text: string, token: string): string => text.replaceAll(token, `[redacted:github-token:${createHash("sha256").update(token).digest("hex").slice(0, 6)}]`);

function expectCleanCopy(path: string, before: string, token: string) {
  const after = readFileSync(path, "utf8");
  const entries = (text: string) => text.trimEnd().split("\n").map(line => JSON.parse(line) as unknown);
  expect(after, path).not.toContain(token);
  expect(entries(after), path).toEqual(entries(redacted(before, token)));
}

/** A steer whose every id holds `kept` and whose text and rule's title hold `token`, as a ledger or a hook holds one. */
const steerWithIds = (token: string, kept: string) => ({
  sessionId: `s-${kept}`, agentId: `agent-${kept}`, toolCallId: `call-${kept}`, requested: "steer", mechanism: "additional-context", content: `key ${token}`,
  ruleIds: [`acme:${kept}`], rules: [{ id: `acme:${kept}`, state: "steered", title: `never paste ${token}` }], conflict: { id: `c-${kept}`, text: `overlaps ${token}` },
});

// Every release writes these records under the same keys, so a key the scrub does not know comes from one byte a damaged
// file changed in a key's name, or from a hand edit that added a key. The added key's name is made for each run, so a
// scrub that reads a list of names, however long, fails these cases.
describe("rerail scrub under a key the record's writer does not use", () => {
  const added = `note-${randomUUID().slice(0, 8)}`;

  it("scrubs a stored violation's secret under a renamed variables or fix key, an added key or its fix's own text, and a failure's, keeps what identifies each, and exits 0", async () => {
    const { root, home, token, live, printed } = await scrubFixture();
    try {
      const path = join(home, "rerail.sqlite");
      // A file named like a key: the path identifies the violation and the failure, so the scrub keeps it in both.
      const keyFile = `keys/${["AKIA", "Q3EGRVXL", "5TBN2W7K"].join("")}.pem`;
      const span = { start: { line: 1, column: 1 }, end: { line: 1, column: 6 } };
      const violation = { id: "v1", ruleId: "acme:no-token", clauseId: "token", code: "TOKEN", mode: "log", message: "x", path: keyFile, span, captures: {} };
      const lists: Array<[string, unknown[], unknown[]]> = [
        ["b1", [{ ...violation, wariables: { note: `key ${token}` } }], []],
        ["b2", [{ ...violation, variables: {}, gix: { span, text: `// key ${token}` } }], []],
        ["b3", [{ ...violation, variables: {}, [added]: `key ${token}` }], [{ clauseId: "read", code: "adapter-error", path: keyFile, stage: "evaluate", message: "read failed", [added]: `key ${token}` }]],
        // A secret in the fix's text under its own key: the fix is no part of what identifies the violation.
        ["b4", [{ ...violation, variables: {}, fix: { span, text: `// key ${token}` } }], []],
      ];
      const audit = live.$client.prepare(
        "INSERT INTO audits (audit_id, session_id, workspace_root, scope, mode, revision, rule_provenance_json, paths_json, started_at, finished_at, status, violations_json, failures_json) "
          + "VALUES (?, 's1', ?, 'repository', 'log', 1, '[]', '[]', 1, 2, 'completed', ?, ?)",
      );
      for (const [id, violations, failures] of lists) {
        audit.run(id, root, JSON.stringify(violations), JSON.stringify(failures));
        recordFindings(live, id);
      }
      const history = live.$client.prepare("SELECT audit_id, violation_key FROM audit_violations ORDER BY audit_id, ordinal");
      const keysBefore = history.all();

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      expect(databaseBytes(path)).not.toContain(token);
      const stored = live.$client.prepare("SELECT violations_json AS v, failures_json AS f FROM audits ORDER BY audit_id").all() as Array<{ v: string; f: string }>;
      expect(stored.map(row => [JSON.parse(row.v), JSON.parse(row.f)])).toEqual(lists.map(([, v, f]) => [JSON.parse(redacted(JSON.stringify(v), token)), JSON.parse(redacted(JSON.stringify(f), token))]));
      expect(history.all()).toEqual(keysBefore);
      expect(printed()).toContain(", 4 of 4 audits,");
      expect(printed()).not.toContain(`In ${path}, `);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(printed()).toContain(", 0 of 4 audits,");
    } finally {
      live.$client.close();
    }
  });

  it("names a stray non-JSON file without a newline and exits 1 on every scrub until removal", async () => {
    const { ledger, token, live, printed } = await scrubFixture();
    try {
      const path = join(ledger, "..", "notes");
      writeFileSync(path, `key ${token}`);
      for (let run = 0; run < 2; run++) {
        const start = printed().length;
        expect(await runScrubCommand([], () => "usage")).toBe(1);
        expect(printed().slice(start)).toContain(`Left ${path}: it is not JSON. Delete it to remove what it holds.\n`);
        expect(printed()).not.toContain(token);
      }
      expect(readFileSync(path, "utf8")).toBe(`key ${token}`);
      unlinkSync(path);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
    } finally {
      live.$client.close();
    }
  });

  it("scrubs file-manager copies of the ledger and watermarks, not hook locks", async () => {
    const { sessions, ledger, token, live, printed } = await scrubFixture();
    try {
      const locks = join(sessions, "cursor-locks");
      mkdirSync(locks);
      const lock = join(locks, `${sessionDigest}.lock`);
      writeFileSync(lock, `${token}\n`);
      const id = "AKIA" + "Z3MPLE7Q2XK4RT6W";
      const event = { type: "event", eventId: id, [added]: `key ${token}` };
      const marks = { revision: 1, assignments: [{ id, [added]: `key ${token}` }] };
      const copies = new Map([
        ...["events (copy).jsonl", "events copy.jsonl", "events - Copy (2).jsonl", randomUUID()].map(name => [name, JSON.stringify(event)] as const),
        ...["watermarks - Copy.jsonl", `backup-${randomUUID()}`].map(name => [name, JSON.stringify(marks)] as const),
      ]);
      for (const [name, line] of copies) writeFileSync(join(ledger, "..", name), `${line}\n`);

      expect(await runScrubCommand([], () => "usage"), printed()).toBe(0);
      for (const [name, line] of copies) expectCleanCopy(join(ledger, "..", name), line, token);
      expect(readFileSync(lock, "utf8")).toBe(`${token}\n`);
      expect(printed()).toContain("Scrubbed 6 lines in 6 session ledgers ");
    } finally {
      live.$client.close();
    }
  });

  it.each(["the records root", "an archived session"])(
    "names and scrubs a detached ledger in %s through its last byte", async location => {
      const { root, sessions, token, live, printed } = await scrubFixture();
      try {
        const folder = location === "the records root" ? sessions : join(sessions, "archive", sessionDigest);
        const copy = join(folder, "events.jsonl");
        mkdirSync(folder, { recursive: true });
        const text = sampleLine("first") + sampleLine(token).trimEnd();
        writeFileSync(copy, text);
        const outside = join(root, "outside");
        mkdirSync(outside);
        writeFileSync(join(outside, "events.jsonl"), text);
        linkFolder(outside, join(folder, "link"));

        expect(await runScrubCommand([], () => "usage"), printed()).toBe(0);
        expectCleanCopy(copy, text, token);
        expect(readFileSync(join(outside, "events.jsonl"), "utf8")).toBe(text);
        expect(printed()).toContain(copy);
        expect(printed()).not.toContain(token);
      } finally {
        live.$client.close();
      }
    },
  );

  it("scrubs the last entry of a copied ledger beside a held file even without a final newline", async () => {
    const { sessions, token, live, printed } = await scrubFixture();
    try {
      const folder = join(sessions, "saved-locks");
      mkdirSync(folder);
      const id = "AKIA" + "Z3MPLE7Q2XK4RT6W";
      const lines = sampleLine("first") + JSON.stringify({ type: "event", eventId: id, note: token });
      const steer = JSON.stringify([steerWithIds(token, id)]);
      const calls = JSON.stringify([id, { note: token }]);
      writeFileSync(join(folder, "events.jsonl"), lines);
      writeFileSync(join(folder, "backup"), steer);
      writeFileSync(join(folder, `${sessionDigest}.patches`), calls);
      writeFileSync(join(folder, "entry"), JSON.stringify({ type: "event", eventId: id, note: "password=k7Qm2xVp9Lw4" }));

      expect(await runScrubCommand([], () => "usage"), printed()).toBe(0);
      expectCleanCopy(join(folder, "events.jsonl"), lines, token);
      expect(readFileSync(join(folder, "backup"), "utf8")).toBe(redacted(steer, token));
      expect(readFileSync(join(folder, `${sessionDigest}.patches`), "utf8")).toBe(redacted(calls, token));
      expect(readFileSync(join(folder, "entry"), "utf8")).toBe(JSON.stringify({ type: "event", eventId: id, note: "password=[redacted:password]" }));
      expect(printed()).toContain("Scrubbed 2 lines in 2 session ledgers and 2 held steer files across");
    } finally {
      live.$client.close();
    }
  });

  it("scrubs a joined ledger line as text but leaves the same unfinished entry at the end", async () => {
    const { ledger, token, live, printed } = await scrubFixture();
    try {
      const cut = `{"type":"sample","item":{"text":"use ${token}`;
      const joined = cut + sampleLine("next").trimEnd();
      const before = sampleLine("before");
      const after = sampleLine("after");
      writeFileSync(ledger, `${before}${joined}\n${after}${cut}`);

      expect(await runScrubCommand([], () => "usage"), printed()).toBe(1);
      expect(readFileSync(ledger, "utf8")).toBe(`${before}${redacted(joined, token).padEnd(joined.length)}\n${after}${cut}`);
      expect(printed()).toContain("Scrubbed 1 line in 1 session ledger ");
      expect(printed()).toContain(`Unfinished last line in ${ledger} may still hold a secret.\n`);
    } finally {
      live.$client.close();
    }
  });

  it("scrubs a ledger line's secret under a renamed or added key of a sample, a delivery and an owed finding, and leaves a conversation rule's line as made", async () => {
    const { ledger, token, live, printed } = await scrubFixture();
    try {
      const sample = (texts: Record<string, string>) => ({ type: "sample", item: { ref: { source: "host:event", id: `e:${randomUUID()}` }, metadata: {}, ...texts } });
      const delivery = (texts: Record<string, string>) => ({ type: "delivery", delivery: { sessionId: "s1", requested: "steer", mechanism: "additional-context", ruleIds: [], ...texts } });
      const finding = { id: "v1", ruleId: "acme:no-token", clauseId: "token", code: "TOKEN", mode: "steer", message: "x", path: "a.ts" };
      const span = { startByte: 0, endByte: 5, startLine: 1, startColumn: 1, endLine: 1, endColumn: 6 };
      const owed = { type: "owed", steers: [], findings: [{ violation: { ...finding, gix: { span, text: `// key ${token}` }, [added]: `key ${token}` }, source: null, scope: ["a.ts"], digests: {} }] };
      const rule = { type: "rule-mutation", mutation: { operation: "upsert", replace: false, rule: { id: "r1", title: `never paste ${token}` } } };
      const lines = [
        sample({ uext: `key ${token}` }), sample({ text: "clean", [added]: `key ${token}` }),
        delivery({ dontent: `key ${token}` }), delivery({ content: "clean", [added]: `key ${token}` }), owed, rule,
      ].map(line => JSON.stringify(line));
      writeFileSync(ledger, lines.map(line => `${line}\n`).join(""));

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const after = readFileSync(ledger, "utf8");
      const read = after.split("\n").filter(Boolean);
      expect(read.slice(0, 5).map(line => JSON.parse(line) as unknown)).toEqual(lines.slice(0, 5).map(line => JSON.parse(redacted(line, token)) as unknown));
      // A session opened again gives the rule back as it was made.
      expect(read[5]).toBe(lines[5]);
      expect(printed()).toMatch(/Scrubbed 5 lines in 1 session ledger\b/u);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(readFileSync(ledger, "utf8")).toBe(after);
      expect(printed()).toMatch(/Scrubbed 0 lines in 0 session ledgers\b/u);
    } finally {
      live.$client.close();
    }
  });

  it("scrubs a held steer's secret under a renamed content key or an added key", async () => {
    const { sessions, token, live, printed } = await scrubFixture();
    try {
      const file = join(sessions, "claude-code-pending", `${createHash("sha256").update("s1").digest("hex")}.json`);
      mkdirSync(join(file, ".."), { recursive: true });
      const steer = { sessionId: "s1", requested: "steer", mechanism: "additional-context", ruleIds: [] };
      const held = JSON.stringify([{ ...steer, dontent: `key ${token}` }, { ...steer, content: "clean", [added]: `key ${token}` }]);
      writeFileSync(file, held);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      expect(JSON.parse(readFileSync(file, "utf8"))).toEqual(JSON.parse(redacted(held, token)));
      expect(printed()).toMatch(/\b1 held steer file\b/u);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(printed()).toMatch(/\b0 held steer files\b/u);
    } finally {
      live.$client.close();
    }
  });

  // A session opened again reads an upsert's operation, rule and replace, and a removal's operation and ids, so those
  // stay as written, the rule as made: each holds `kept`, so a form that keeps too little fails. A secret beside the rule,
  // under a key the other operation reads or beside the mutation on its line is scrubbed, so a form that keeps the whole
  // mutation, or reads the wrong operation's keys, fails.
  const upsert = (kept: string) => ({ operation: "upsert", replace: false, rule: { id: `r-${kept}`, title: `never paste ${kept}` } });
  const ruleMutations: Array<[string, (token: string, kept: string) => Record<string, unknown>]> = [
    ["beside an upsert's rule", (token, kept) => ({ type: "rule-mutation", mutation: { ...upsert(kept), [added]: `key ${token}` } })],
    ["in ids, which an upsert does not read", (token, kept) => ({ type: "rule-mutation", mutation: { ...upsert(kept), ids: [`key ${token}`] } })],
    ["beside a removal's ids", (token, kept) => ({ type: "rule-mutation", mutation: { operation: "remove", ids: [`r-${kept}`], [added]: `key ${token}` } })],
    ["in a rule, which a removal does not read", (token, kept) => ({
      type: "rule-mutation", mutation: { operation: "remove", ids: [`r-${kept}`], rule: { id: "r1", title: `never paste ${token}` } },
    })],
    ["beside the mutation, on its line", (token, kept) => ({ type: "rule-mutation", mutation: upsert(kept), [added]: `key ${token}` })],
  ];

  it.each(ruleMutations)("keeps what a session reads of a conversation rule's mutation as written, and scrubs a secret %s", async (_place, line) => {
    await expectLineRedacted(line);
  });

  // A session opened again reads a sample's ref through its schema: its source, id, span and revision. The span holds
  // numbers alone; a key added to the ref or to its span is read by nothing, and is scrubbed.
  it("keeps as written the source, id and revision of a sample's ref, and scrubs a secret under a key added to it or to its span", async () => {
    await expectLineRedacted((token, kept) => ({
      type: "sample",
      item: {
        ref: { source: `host:${kept}`, id: `e-${kept}`, revision: `r-${kept}`, span: { start: 0, end: 4, [added]: `key ${token}` }, [added]: `key ${token}` },
        text: "clean", metadata: {},
      },
    }));
  });

  /**
   * Writes `line(token, kept)` as the ledger's one line and expects the scrub to write it with each copy of the token
   * redacted, and `kept`, a token of another shape where the line names a file or a finding, as written.
   */
  async function expectLineRedacted(line: (token: string, kept: string) => Record<string, unknown>): Promise<void> {
    const { ledger, token, live, printed } = await scrubFixture();
    try {
      const written = JSON.stringify(line(token, ["glpat", `-${randomUUID().replaceAll("-", "").slice(0, 20)}`].join("")));
      writeFileSync(ledger, `${written}\n`);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const after = readFileSync(ledger, "utf8");
      expect(JSON.parse(after)).toEqual(JSON.parse(redacted(written, token)));
      expect(printed()).toMatch(/Scrubbed 1 line in 1 session ledger\b/u);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(readFileSync(ledger, "utf8")).toBe(after);
      expect(printed()).toMatch(/Scrubbed 0 lines in 0 session ledgers\b/u);
    } finally {
      live.$client.close();
    }
  }

  // A session opened again finds a line's event, call, subagent, rule or steer by the ids the line holds, so each is
  // kept as written: an id a host made that the scrub takes for a token still finds what it names. Each id holds `kept`,
  // so a form that leaves one out fails, id by id; the second run in `expectLineRedacted` counts nothing.
  const linesWithIds: Array<[string, (token: string, kept: string) => Record<string, unknown>]> = [
    ["an event's", (token, kept) => ({ type: "event", eventId: `e-${kept}`, kind: "call", observedAt: 1, [added]: `key ${token}` })],
    ["a rule match's", (token, kept) => ({ type: "rule-match", ruleId: `acme:${kept}`, turn: 1, [added]: `key ${token}` })],
    ["a code-rule call's", (token, kept) => ({
      type: "policy-call", toolCallId: `call-${kept}`, toolName: "Write", agentId: `agent-${kept}`, paths: ["a.ts"], effect: { kind: "edit", files: ["a.ts"] }, [added]: `key ${token}`,
    })],
    ["a code-rule call result's", (token, kept) => ({ type: "policy-result", toolCallId: `call-${kept}`, [added]: `key ${token}` })],
    ["a secret call's", (token, kept) => ({ type: "secret-call", toolCallId: `call-${kept}`, [added]: `key ${token}` })],
    ["a secret call result's", (token, kept) => ({ type: "secret-result", toolCallId: `call-${kept}`, eventId: `e-${kept}`, [added]: `key ${token}` })],
    ["a sample's", (token, kept) => ({
      type: "sample",
      item: {
        ref: { source: "host:event", id: `e-${kept}` }, text: `key ${token}`,
        metadata: { owner: `user-${kept}`, session: `s-${kept}`, fields: { eventId: `e-${kept}`, sampleSource: "user-input", boundary: "message" } },
      },
    })],
    ["a delivery's", (token, kept) => ({ type: "delivery", delivery: steerWithIds(token, kept) })],
    ["an owed steer's and finding's", (token, kept) => ({
      type: "owed",
      steers: [{ delivery: steerWithIds(token, kept), scope: ["a.ts"], digests: {} }],
      findings: [{
        violation: { id: "v1", ruleId: "acme:no-token", clauseId: "token", code: "TOKEN", mode: "steer", message: `key ${token}`, path: "a.ts" },
        source: { kind: "pack", packId: `pack-${kept}`, title: `never paste ${token}` }, scope: ["a.ts"], digests: {},
      }],
    })],
  ];

  it.each(linesWithIds)("keeps as written each id %s line holds, and scrubs a secret in any other string", async (_line, line) => {
    await expectLineRedacted(line);
  });

  it("scrubs a command effect's added files, which only an edit effect uses", async () => {
    await expectLineRedacted(token => ({
      type: "policy-call", toolCallId: "c1", toolName: "Bash", paths: [],
      effect: { kind: "command", command: "pwd", shell: "posix", background: false, files: [`key ${token}`] },
    }));
  });

  it("scrubs an owed steer's added source, which only an owed finding uses", async () => {
    await expectLineRedacted(token => ({
      type: "owed",
      steers: [{ delivery: steerWithIds("clean", "kept"), scope: ["a.ts"], digests: {}, source: { kind: "pack", packId: `key ${token}` } }],
      findings: [],
    }));
  });

  it("scrubs an owed steer's added violation identity, which only an owed finding uses", async () => {
    await expectLineRedacted(token => ({
      type: "owed",
      steers: [{ delivery: steerWithIds("clean", "kept"), scope: ["a.ts"], digests: {}, violation: { ruleId: `key ${token}` } }],
      findings: [],
    }));
  });

  it("scrubs an owed finding's added delivery identity, which only an owed steer uses", async () => {
    await expectLineRedacted(token => ({
      type: "owed", steers: [],
      findings: [{
        violation: { id: "v1", ruleId: "acme:no-token", clauseId: "token", code: "TOKEN", mode: "steer", message: "clean", path: "a.ts" },
        source: null, scope: ["a.ts"], digests: {}, delivery: { sessionId: `key ${token}` },
      }],
    }));
  });

  // A session opened again checks a call that was open by the files and folder its line names, so they are kept as
  // written; its preimages take their own form, and the rest of its line is walked as any line is.
  it("keeps as written a code-rule call's folder and paths, scrubs a secret in its command and under an added key, and keeps its preimage's text", async () => {
    await expectLineRedacted((token, kept) => ({
      type: "policy-call", toolCallId: "c1", toolName: "Bash", paths: [`keys/${kept}.txt`], preimagesFrom: "checkout",
      preimages: { "a.ts": { text: "export const a = 1;\n", [added]: `key ${token}` } },
      cwd: `/work/${kept}`, effect: { kind: "command", command: `echo ${token} > key.txt`, shell: "posix", background: false },
      [added]: `key ${token}`,
    }));
  });

  // The keyed rule redacts each `password=` path below to one marker, with no hash: scrubbed, two files would be one.
  it("keeps as written the paths of a code-rule call's preimages and of the files its edit wrote, two the scrub makes one among them, and scrubs a secret under an added key", async () => {
    await expectLineRedacted((token, kept) => {
      const files = [`keys/${kept}.txt`, ...[1, 2].map(() => `env/password=${randomUUID().replaceAll("-", "")}`)];
      return {
        type: "policy-call", toolCallId: "c1", toolName: "Write", paths: files, preimagesFrom: "checkout",
        preimages: Object.fromEntries(files.map(file => [file, { text: "export const a = 1;\n", [added]: `key ${token}` }])),
        effect: { kind: "edit", files, [added]: `key ${token}` },
      };
    });
  });

  // A session opened again judges what it owes stale by the files each item names and what each held, and steers on
  // what identifies a finding (`VIOLATION_IDENTITY`), so they are kept as written. Each identity name holds `kept`.
  it("keeps as written the files an owed steer and finding name and what identifies the finding, and scrubs a secret in any other string", async () => {
    await expectLineRedacted((token, kept) => {
      const file = `keys/${kept}.ts`;
      const files = [file, ...[1, 2].map(() => `env/password=${randomUUID().replaceAll("-", "")}`)];
      const digests = Object.fromEntries(files.map(path => [path, "0".repeat(64)]));
      const delivery = { sessionId: "s1", requested: "steer", mechanism: "additional-context", content: `key ${token}`, ruleIds: [], [added]: `key ${token}` };
      const span = { startByte: 0, endByte: 5, startLine: 1, startColumn: 1, endLine: 1, endColumn: 6 };
      const violation = {
        id: `v-${kept}`, ruleId: `acme:${kept}`, clauseId: `c-${kept}`, code: `C-${kept}`, mode: `steer ${kept}`, path: file, span,
        message: `key ${token}`, fix: { span: { startByte: 0, endByte: 5 }, text: `// key ${token}` }, [added]: `key ${token}`,
      };
      return {
        type: "owed",
        steers: [{ delivery, scope: files, digests: { ...digests, [`old/${kept}.ts`]: `key ${token}` }, [added]: `key ${token}` }],
        findings: [{ violation, source: null, scope: [file], digests, [added]: `key ${token}` }],
        [added]: `key ${token}`,
      };
    });
  });

  // A session opened again reads an owed finding's span as its six numbers alone, which the scrub leaves, so a text
  // under a key added to the span is scrubbed as any other, and the finding reads back as it did.
  it("scrubs a secret under a key added to the span of an owed finding a session reads back", async () => {
    await expectLineRedacted(token => ({
      type: "owed", steers: [],
      findings: [{
        violation: {
          id: "v1", ruleId: "acme:no-token", clauseId: "token", code: "TOKEN", mode: "steer", message: "clean", path: "a.ts",
          span: { startByte: 0, endByte: 5, startLine: 1, startColumn: 1, endLine: 1, endColumn: 6, [added]: `key ${token}` },
        },
        source: null, scope: ["a.ts"], digests: {},
      }],
    }));
  });

  // Only a damaged file or a hand edit gives a preimage a read error that is no text. A rewind puts a preimage's text back
  // as the file, so one that holds a secret is kept as its SHA-256 and size alone, never redacted.
  it("keeps only the SHA-256 and size of a code-rule call preimage whose text holds a secret, whatever its read error holds", async () => {
    const { ledger, token, live, printed } = await scrubFixture();
    try {
      const text = `const key = "${token}";\n`;
      const line = { type: "policy-call", toolCallId: "c1", toolName: "Write", paths: ["a.ts"], preimagesFrom: "checkout", preimages: { "a.ts": { text, readError: null } } };
      writeFileSync(ledger, `${JSON.stringify(line)}\n`);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const withheld = { sha256: createHash("sha256").update(text).digest("hex"), bytes: Buffer.byteLength(text) };
      expect(JSON.parse(readFileSync(ledger, "utf8"))).toEqual({ ...line, preimages: { "a.ts": { withheld } } });
      expect(printed()).toMatch(/Scrubbed 1 line in 1 session ledger\b/u);
    } finally {
      live.$client.close();
    }
  });

  /**
   * Stores one audit whose violations and failures are `lists`, runs the scrub, and expects both lists as stored: each
   * value holds the token under a name that identifies a finding, which the scrub keeps as written.
   */
  async function expectIdentityKept(lists: (token: string) => { violations: unknown[]; failures: unknown[] }): Promise<void> {
    const { root, token, live, printed } = await scrubFixture();
    try {
      const { violations, failures } = lists(token);
      live.$client.prepare(
        "INSERT INTO audits (audit_id, session_id, workspace_root, scope, mode, revision, rule_provenance_json, paths_json, started_at, finished_at, status, violations_json, failures_json) "
          + "VALUES ('b1', 's1', ?, 'repository', 'log', 1, '[]', '[]', 1, 2, 'completed', ?, ?)",
      ).run(root, JSON.stringify(violations), JSON.stringify(failures));

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const stored = live.$client.prepare("SELECT violations_json AS v, failures_json AS f FROM audits").get() as { v: string; f: string };
      expect([JSON.parse(stored.v), JSON.parse(stored.f)]).toEqual([violations, failures]);
      expect(printed()).toContain(", 0 of 1 audit,");
    } finally {
      live.$client.close();
    }
  }

  // What identifies a finding (docs/reference.md names it) is kept as written, so a violation's history counts it as
  // before, and a hand edit that puts a secret there keeps it. Each name holds the token, so a set that leaves one out
  // fails.
  it("keeps as written each value that identifies a stored violation", async () => {
    await expectIdentityKept(token => ({
      violations: [{
        id: `v-${token}`, ruleId: `acme:${token}`, clauseId: `c-${token}`, code: `C-${token}`, mode: `log ${token}`, path: `keys/${token}.pem`,
        span: { start: { line: 1, column: 1 }, end: { line: 1, column: 6 }, note: token }, message: "x", variables: {}, captures: {},
      }],
      failures: [],
    }));
  });

  it("keeps as written each value that identifies a stored failure", async () => {
    await expectIdentityKept(token => ({
      violations: [],
      failures: [{ ruleId: `acme:${token}`, clauseId: `c-${token}`, code: `C-${token}`, path: `keys/${token}.pem`, stage: `read ${token}`, blind: `syntax ${token}`, message: "x" }],
    }));
  });
});

// Existing installations already use these paths. A fixture taken from scrub's registry would move with a bad lookup.
const sessionDigest = createHash("sha256").update("s1").digest("hex");
const legacyRecords = {
  ledger: join(sessionDigest, "events.jsonl"),
  watermarks: join(sessionDigest, "watermarks.jsonl"),
  steers: join("claude-code-pending", `${sessionDigest}.json`),
  cloudStart: join("cursor-pending", `${sessionDigest}.json.cloud-start`),
  patchCalls: join("codex-pending", `${sessionDigest}.patches`),
  toolCalls: join("cursor-pending", `${sessionDigest}.json.calls`),
  transcript: join("cursor-pending", `${sessionDigest}.json.transcript`),
  background: join("claude-code-pending", `${sessionDigest}.json.background`),
  ignore: ".gitignore",
};

describe("rerail scrub over each store of a session's records", () => {
  const added = `note-${randomUUID().slice(0, 8)}`;
  const records = [
    [legacyRecords.ledger, /Scrubbed 1 line in 1 session ledger\b/u],
    [legacyRecords.watermarks, /Scrubbed 1 line in 1 session ledger\b/u],
    ...[legacyRecords.steers, legacyRecords.cloudStart, legacyRecords.patchCalls, legacyRecords.toolCalls, legacyRecords.transcript]
      .map(file => [file, /\b1 held steer file\b/u] as const),
  ] as const;

  it.each(records)("scrubs a secret under an added key in %s, and a second run changes nothing", async (relative, summary) => {
    const { sessions, token, live, printed } = await scrubFixture();
    try {
      const file = join(sessions, relative);
      mkdirSync(join(file, ".."), { recursive: true });
      const written = JSON.stringify({ [added]: `key ${token}` });
      writeFileSync(file, `${written}\n`);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const after = readFileSync(file, "utf8");
      expect(JSON.parse(after)).toEqual(JSON.parse(redacted(written, token)));
      expect(printed()).toMatch(summary);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(readFileSync(file, "utf8")).toBe(after);
    } finally {
      live.$client.close();
    }
  });

  // Each reader reads back as written what it needs: an assignment's id, its target's source, id and revision and its
  // mark's names and owner, a held steer's ids, a Codex patch call's id, a Cursor call's digest and id, the transcript a
  // Cursor hook read and its last reply. Each holds a token of another shape than the one scrubbed, so a form that keeps
  // too little fails, value by value; a key added to a target is read by nothing, and is scrubbed.
  it("keeps as written what each store beside the ledger reads back, and scrubs every other string", async () => {
    const { sessions, token, live } = await scrubFixture();
    try {
      const kept = ["glpat", `-${randomUUID().replaceAll("-", "").slice(0, 20)}`].join("");
      const watermark = { namespace: `ns-${kept}`, key: `k-${kept}`, value: `key ${token}`, owner: `o-${kept}`, visibility: "private", createdAt: 1, provenance: `from ${token}`, [added]: `key ${token}` };
      const values = new Map<string, unknown>([
        [legacyRecords.steers, [{ ...steerWithIds(token, kept), late: true, [added]: `key ${token}` }]],
        [legacyRecords.watermarks, {
          revision: 1, [added]: `key ${token}`,
          assignments: [{ id: `a-${kept}`, target: { source: `host:${kept}`, id: `e-${kept}`, revision: `r-${kept}`, [added]: `key ${token}` }, watermark, [added]: `key ${token}` }],
        }],
        [legacyRecords.patchCalls, [`call-${kept}`, { [added]: `key ${token}` }]],
        [legacyRecords.toolCalls, [{ key: "0".repeat(64), toolUseId: `tool-${kept}`, [added]: `key ${token}` }]],
        // The last reply is kept as Cursor keeps it in its own transcript, for the rules that check the turn's end.
        [legacyRecords.transcript, { path: `/work/${kept}.jsonl`, offset: 10, latestAssistantText: `here is ${kept}`, nativeTextMode: false, [added]: `key ${token}` }],
        [legacyRecords.cloudStart, { owedNote: `note ${token}` }],
      ]);
      const files = new Map([...values].map(([relative, value]) => [join(sessions, relative), JSON.stringify(value)]));
      for (const [file, text] of files) {
        mkdirSync(join(file, ".."), { recursive: true });
        writeFileSync(file, `${text}\n`);
      }

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      for (const [file, text] of files) expect(JSON.parse(readFileSync(file, "utf8")), file).toEqual(JSON.parse(redacted(text, token)));
      const after = new Map([...files.keys()].map(file => [file, readFileSync(file, "utf8")]));
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      for (const [file, text] of after) expect(readFileSync(file, "utf8"), file).toBe(text);
    } finally {
      live.$client.close();
    }
  });

  // A store whose writers give no value holds Rerail's own text alone: the scrub has nothing to read there.
  it("leaves as it is the file of each store that holds Rerail's own text alone", async () => {
    const { sessions, live } = await scrubFixture();
    try {
      const background = join(sessions, legacyRecords.background);
      const ignore = join(sessions, legacyRecords.ignore);
      const ignored = "# Created by Rerail: session records stay out of Git.\n*\n";
      mkdirSync(join(background, ".."), { recursive: true });
      writeFileSync(background, "");
      writeFileSync(ignore, ignored);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      expect(readFileSync(background, "utf8")).toBe("");
      expect(readFileSync(ignore, "utf8")).toBe(ignored);
    } finally {
      live.$client.close();
    }
  });

  // A hook writes a Cursor cloud session's recorded start as one JSON value; an editor saves one with a newline at its
  // end. Neither holds a secret, so the command reads each and leaves its bytes as they are, and counts no file.
  it("leaves a clean Cursor cloud start as it was written, with or without a newline at its end", async () => {
    const { sessions, live, printed } = await scrubFixture();
    try {
      const file = join(sessions, legacyRecords.cloudStart);
      mkdirSync(join(file, ".."), { recursive: true });
      for (const text of [JSON.stringify({ owedNote: "Rerail is on in this repo: 3 rules." }), `${JSON.stringify({ owedNote: null })}\n`]) {
        writeFileSync(file, text);
        const before = printed().length;

        expect(await runScrubCommand([], () => "usage")).toBe(0);

        expect(readFileSync(file, "utf8")).toBe(text);
        expect(printed().slice(before)).toMatch(/\b0 held steer files across 1 checkout\b/u);
      }
    } finally {
      live.$client.close();
    }
  });

  // tsc refuses a store made as a fresh literal or a spread, but one built by a cast or by Object.assign from a listed
  // store passes it, and the command reads only the files of the stores SESSION_RECORD_STORES holds. Each store here
  // writes its value as given, so a file written through it would keep the token after the command.
  const asGiven = (value: unknown): unknown => value;
  const notes = { folder: "held" as const, file: ".json.notes", noun: "notes file" };
  const heldNotes = join("cursor-pending", `${sessionDigest}.json.notes`);
  const unlisted: Array<[string, string, (file: string, token: string) => Promise<void>]> = [
    ["a whole store built by Object.assign from a listed one", heldNotes, async (file, token) =>
      await sessionRecords.writeRecord(Object.assign({}, sessionRecords.HELD_STEERS, { ...notes, form: asGiven }), file, { note: `key ${token}` })],
    ["a whole store built by a cast", heldNotes, async (file, token) =>
      await sessionRecords.writeRecord({ ...notes, kind: "whole", form: asGiven } as typeof sessionRecords.HELD_STEERS, file, { note: `key ${token}` })],
    ["a line store built by Object.assign from the ledger", join(sessionDigest, "notes.jsonl"), async (file, token) =>
      await sessionRecords.appendRecordLine(
        Object.assign({}, sessionRecords.SESSION_LEDGER, { file: "notes.jsonl", noun: "notes file", form: asGiven }), file, { note: `key ${token}` },
        { cut: null },
      )],
    ["a fixed store built by a cast", heldNotes, async (file, token) =>
      await sessionRecords.writeFixedRecord({ ...notes, kind: "fixed", text: `key ${token}` } as typeof sessionRecords.RECORDS_GITIGNORE, file)],
  ];

  it.each(unlisted)("refuses to write through %s that SESSION_RECORD_STORES does not hold, so no secret lies where the command never reads", async (_how, relative, write) => {
    const { sessions, token, live } = await scrubFixture();
    try {
      const file = join(sessions, relative);
      const refused = await write(file, token).then(() => undefined, (error: unknown) => error);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      expect(existsSync(file) ? readFileSync(file, "utf8") : "", "what the store's file holds after the command").not.toContain(token);
      expect(String(refused)).toMatch(/\bnotes file \(.+\) is no store of SESSION_RECORD_STORES\b/u);
    } finally {
      live.$client.close();
    }
  });
});

// A hook writes held steers as a JSON list, and drops a file holding anything else unread (`readPending`): only a hand
// edit leaves one. Each is written as an editor saves it, a newline at its end, or as `JSON.stringify` writes it.
describe("rerail scrub over a held-steers file that is no list", () => {
  const heldFile = (sessions: string, sessionId: string): string =>
    join(sessions, "claude-code-pending", `${createHash("sha256").update(sessionId).digest("hex")}.json`);

  it("scrubs a held-steers file whose JSON is an object, a string or a list inside an object, and counts each", async () => {
    const { sessions, token, live, printed } = await scrubFixture();
    try {
      mkdirSync(join(sessions, "claude-code-pending"), { recursive: true });
      const steer = { sessionId: "s1", requested: "steer", mechanism: "additional-context", ruleIds: [], content: `key ${token}` };
      const texts = new Map([
        [heldFile(sessions, "s1"), `${JSON.stringify(steer, null, 2)}\n`],
        [heldFile(sessions, "s2"), JSON.stringify(`key ${token}`)],
        [heldFile(sessions, "s3"), `${JSON.stringify({ steers: [steer] }, null, 2)}\n`],
      ]);
      for (const [file, text] of texts) writeFileSync(file, text);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const after = new Map([...texts.keys()].map(file => [file, readFileSync(file, "utf8")]));
      for (const [file, text] of texts) expect(JSON.parse(after.get(file)!), file).toEqual(JSON.parse(redacted(text, token)));
      expect(printed()).toMatch(/\b3 held steer files\b/u);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      for (const [file, text] of after) expect(readFileSync(file, "utf8"), file).toBe(text);
      expect(printed()).toMatch(/\b0 held steer files\b/u);
    } finally {
      live.$client.close();
    }
  });

  it.runIf(process.platform === "linux" || process.platform === "win32")("scrubs a temporary file older than the process now holding its pid", async () => {
    const { sessions, token, live, printed } = await scrubFixture();
    try {
      mkdirSync(join(sessions, "claude-code-pending"));
      const file = `${heldFile(sessions, "s1")}.${process.pid}.${randomUUID()}.tmp`;
      const text = JSON.stringify([{ sessionId: "s1", content: token }]);
      writeFileSync(file, text);
      utimesSync(file, 1, 1);

      expect(await runScrubCommand([], () => "usage"), printed()).toBe(0);
      expect(readFileSync(file, "utf8")).toBe(redacted(text, token));
      expect(printed()).not.toContain("run rerail scrub again");
    } finally {
      live.$client.close();
    }
  });

  // No JSON reader reads such a file, and its text is no value the scrub can write back as the JSON a hook writes: the
  // scrub names it as left and exits 1, as it does for an audit's list it cannot read. The hook that reads it next names
  // it in the hook failure log and drops it.
  it("names a held-steers file that is no JSON as left, with what removes its secret, and exits 1", async () => {
    const { sessions, token, live, printed } = await scrubFixture();
    try {
      mkdirSync(join(sessions, "claude-code-pending"), { recursive: true });
      const file = heldFile(sessions, "s1");
      const text = `[{"sessionId":"s1","content":"key ${token}"`;
      writeFileSync(file, text);

      expect(await runScrubCommand([], () => "usage")).toBe(1);
      expect(readFileSync(file, "utf8")).toBe(text);
      expect(printed()).toContain("and 0 held steer files across");
      expect(printed()).toContain(`Left ${file}: it is not JSON. Delete it to remove what it holds.\n`);

      // The same bytes in a hook's temporary replacement call for a retry, not deletion.
      const writing = `${file}.${process.pid}.${randomUUID()}.tmp`;
      writeFileSync(file, "[]");
      writeFileSync(writing, text);
      expect(await runScrubCommand([], () => "usage")).toBe(1);
      expect(readFileSync(writing, "utf8")).toBe(text);
      expect(printed()).toContain(`Left ${writing} (a hook may still be writing it); run rerail scrub again.\n`);
      expect(printed()).not.toContain(token.slice(4));
    } finally {
      live.$client.close();
    }
  });

  // Where the system does not say when a process started, a later process given the hook's pid looks like the hook to
  // every run, so the scrub asks for the file's deletion instead of another run.
  it("leaves a temporary replacement whose writer's pid another process may hold to be deleted, and exits 1", async () => {
    const { sessions, token, live, printed } = await scrubFixture();
    // Past Linux's largest pid, so no real process holds it. The stand-in process table has one running there, whose
    // start it does not say, as a system whose start times Rerail does not read; every other pid is this computer's.
    const reused = 2 ** 22 + 1;
    type Read = (pid: number, ...rest: unknown[]) => unknown;
    vi.doMock("../../src/engine/process-liveness.js", async importOriginal => {
      const actual = await importOriginal<{ processState: Read; processStartedAtThroughEngine: Read }>();
      return {
        ...actual,
        processState: (pid: number, ...rest: unknown[]) => (pid === reused ? "running" : actual.processState(pid, ...rest)),
        processStartedAtThroughEngine: (pid: number, ...rest: unknown[]) =>
          (pid === reused ? undefined : actual.processStartedAtThroughEngine(pid, ...rest)),
      };
    });
    try {
      vi.resetModules();
      const scrub = (await import("../../src/cli/scrub-cli.js")).runScrubCommand;
      mkdirSync(join(sessions, "claude-code-pending"), { recursive: true });
      const writing = `${heldFile(sessions, "s1")}.${reused}.${randomUUID()}.tmp`;
      const text = JSON.stringify([{ sessionId: "s1", content: `key ${token}` }]);
      writeFileSync(writing, text);

      expect(await scrub([], () => "usage")).toBe(1);
      expect(readFileSync(writing, "utf8")).toBe(text);
      expect(printed()).toContain(
        `Left ${writing}: a running process holds the id of the process that wrote it, and this system does not say when that process `
          + "started, so Rerail cannot tell whether a hook is still writing it. Delete it when no coding agent is running.\n",
      );
      expect(printed()).not.toContain("run rerail scrub again");
    } finally {
      vi.doUnmock("../../src/engine/process-liveness.js");
      live.$client.close();
    }
  });
});

/** `text` with each character written as a JSON `\u` escape: `JSON.parse` reads `text` back, a text rule reads no token. */
const unicodeEscaped = (text: string): string => [...text].map(char => `\\u${char.charCodeAt(0).toString(16).padStart(4, "0")}`).join("");

// Only a hand edit repeats a key in a record. `JSON.parse` keeps the last of two equal keys, so a walk of the value never
// meets what the first holds. A text holding a member its value lacks is written again from the value, whatever that
// member holds and however it is spelled: in JSON's `\u` escapes a token is no token to a text rule.
describe("rerail scrub under the first of two equal keys", () => {
  /** How the first member's name and the token in it are spelled: the name, then the member. */
  const spellings: Array<[string, (name: string, token: string) => string]> = [
    ["as it is", (name, token) => `"${name}":"key ${token}"`],
    ["in JSON's \\u escapes", (name, token) => `"${name}":"key ${unicodeEscaped(token)}"`],
    ["in JSON's \\u escapes, the name too", (name, token) => `"${unicodeEscaped(name)}":"key ${unicodeEscaped(token)}"`],
  ];

  it.each(spellings)("scrubs a secret a ledger line holds %s under the first of two equal keys, which the line's value drops", async (_spelling, first) => {
    const { ledger, token, live, printed } = await scrubFixture();
    try {
      const line = `{"type":"sample","item":{"ref":{"source":"host:event","id":"e:1"},"metadata":{},${first("text", token)},"text":"clean"}}`;
      writeFileSync(ledger, `${line}\n`);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const after = readFileSync(ledger, "utf8");
      expect(after.trimEnd()).toBe(JSON.stringify(JSON.parse(line)));
      expect(printed()).toMatch(/Scrubbed 1 line in 1 session ledger\b/u);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(readFileSync(ledger, "utf8")).toBe(after);
    } finally {
      live.$client.close();
    }
  });

  it.each(spellings)("scrubs a secret a held steer holds %s under the first of two equal keys, which the steer's value drops", async (_spelling, first) => {
    const { sessions, token, live, printed } = await scrubFixture();
    try {
      const file = join(sessions, "claude-code-pending", `${createHash("sha256").update("s1").digest("hex")}.json`);
      mkdirSync(join(file, ".."), { recursive: true });
      const held = `[{"sessionId":"s1","requested":"steer","mechanism":"additional-context","ruleIds":[],${first("content", token)},"content":"clean"}]`;
      writeFileSync(file, held);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const after = readFileSync(file, "utf8");
      expect(after).toBe(JSON.stringify(JSON.parse(held)));
      expect(printed()).toMatch(/\b1 held steer file\b/u);
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(readFileSync(file, "utf8")).toBe(after);
    } finally {
      live.$client.close();
    }
  });

  // A quote a string escapes does not end it: a clean line whose text holds one before a colon holds no hidden member,
  // so the scrub leaves it and counts nothing.
  it("leaves as written a clean ledger line whose text holds an escaped quote before a colon, and counts no line", async () => {
    const { ledger, live, printed } = await scrubFixture();
    try {
      const line = JSON.stringify({ type: "sample", item: { ref: { source: "host:event", id: "e:1" }, metadata: {}, text: 'say "a: b" and "c"' } });
      writeFileSync(ledger, `${line}\n`);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      expect(readFileSync(ledger, "utf8")).toBe(`${line}\n`);
      expect(printed()).toMatch(/Scrubbed 0 lines in 0 session ledgers\b/u);
    } finally {
      live.$client.close();
    }
  });

  // An event's text is read where its node:v8 copy is gone, and beside it, where a hand edit may change it alone; a
  // findings list is read whole, or, where an item of it is no object, scrubbed as text.
  it("scrubs a token in JSON's \\u escapes under the first of two equal keys of an event's text, with or without its node:v8 copy, of one edited beside that copy, and of a findings list, read or not", async () => {
    const { root, token, live, printed } = await scrubFixture();
    try {
      const hidden = `"note":"key ${unicodeEscaped(token)}"`;
      const call = { kind: "call", toolName: "note", input: { note: "x" } };
      const text = `{"kind":"call","toolName":"note","input":{${hidden},"note":"x"}}`;
      const event = live.$client.prepare("INSERT INTO events (session_id, event_id, kind, observed_at, payload_json, payload_v8) VALUES ('s1', ?, 'call', 1, ?, ?)");
      event.run("text", text, null);
      event.run("beside-v8", text, serialize(call));
      // A hand edit of the text alone, beside the node:v8 copy the scrub reads as the event's value.
      event.run("edited-beside-v8", `{"kind":"call","toolName":"note","input":{${hidden}}}`, serialize(call));
      // A text that is no JSON beside its node:v8 copy, as a damaged file leaves it, is read as text.
      event.run("no-json-beside-v8", `{"note":"key ${token}"`, serialize(call));
      const violation = { id: "v1", ruleId: "acme:no-token", clauseId: "token", code: "TOKEN", mode: "log", message: "x", path: "src/a.ts", captures: {}, variables: {} };
      const violations = JSON.stringify([violation]).replace('"message":', `${hidden.replace("note", "message")},"message":`);
      const failures = `[{"clauseId":"read","code":"adapter-error","stage":"evaluate",${hidden},"note":"x"},1]`;
      live.$client.prepare(
        "INSERT INTO audits (audit_id, session_id, workspace_root, scope, mode, revision, rule_provenance_json, paths_json, started_at, finished_at, status, violations_json, failures_json) "
          + "VALUES ('a1', 's1', ?, 'repository', 'log', 1, '[]', '[]', 1, 2, 'completed', ?, ?)",
      ).run(join(root, "repo"), violations, failures);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const rows = live.$client.prepare("SELECT event_id AS id, payload_json AS json, payload_v8 AS v8 FROM events WHERE event_id <> 'e1' ORDER BY sequence")
        .all() as Array<{ id: string; json: string; v8: Buffer | null }>;
      expect(rows.map(row => [row.id, [token, unicodeEscaped(token)].some(held => row.json.includes(held)), JSON.parse(row.json), row.v8 === null ? null : deserialize(row.v8)]))
        .toEqual([["text", false, call, null], ["beside-v8", false, call, call], ["edited-beside-v8", false, call, call], ["no-json-beside-v8", false, call, call]]);
      const audit = live.$client.prepare("SELECT violations_json AS violations, failures_json AS failures FROM audits").get() as { violations: string; failures: string };
      expect(audit.violations).toBe(JSON.stringify([violation]));
      expect(audit.failures.includes(unicodeEscaped(token))).toBe(false);
      expect(JSON.parse(audit.failures)).toEqual([{ clauseId: "read", code: "adapter-error", stage: "evaluate", note: "x" }, 1]);
      expect(printed()).toContain("5 of 5 events, 1 of 1 audit,");
      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(printed()).toContain("0 of 5 events, 0 of 1 audit,");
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
      recordCheckout(live, next, "person");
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

describe("rerail scrub with a reserve-shaped ledger line", () => {
  it("keeps a record with other keys beside a rewritten record", async () => {
    const { ledger, token, live } = await scrubFixture();
    try {
      const sample = sampleLine(`GITHUB_TOKEN=${token} was in a note`);
      const record = sample.replace(/^\{/u, '{"rerail-scrub-reserve":"   ",');
      writeFileSync(ledger, record + sample);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const after = readFileSync(ledger, "utf8");
      expect(after.trimEnd().split("\n").map(line => JSON.parse(line) as unknown)).toEqual(
        [record, sample].map(line => JSON.parse(redacted(line, token)) as unknown),
      );
    } finally {
      live.$client.close();
    }
  });

  it("scrubs free text in a lone record", async () => {
    const { ledger, token, live } = await scrubFixture();
    try {
      const record = JSON.stringify({ "rerail-scrub-reserve": `GITHUB_TOKEN=${token} was in a note` });
      writeFileSync(ledger, `${record}\n`);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      const after = readFileSync(ledger, "utf8");
      expect(after.includes(token), "the ledger still contains the synthetic token").toBe(false);
      expect(JSON.parse(after)).toEqual(JSON.parse(redacted(record, token)));
    } finally {
      live.$client.close();
    }
  });

  it("keeps a repeated-key record across two scrubs", async () => {
    const { ledger, token, live } = await scrubFixture();
    try {
      // Rewrite the neighbour too, so the spare spaces go there instead of protecting the first line.
      const repeated = `{"rerail-scrub-reserve":"key ${token}","rerail-scrub-reserve":" "}`;
      writeFileSync(ledger, `${repeated}\n{"note":"old","note":"keep"}\n`);
      const records = [{ "rerail-scrub-reserve": " " }, { note: "keep" }];

      expect(await runScrubCommand([], () => "usage")).toBe(0);
      const afterFirst = readFileSync(ledger, "utf8");
      expect(afterFirst).not.toContain(token);
      expect(afterFirst.trimEnd().split("\n").map(row => JSON.parse(row) as unknown)).toEqual(records);

      expect(await runScrubCommand([], () => "usage")).toBe(0);
      expect(readFileSync(ledger, "utf8"), "the second scrub keeps both repaired records").toBe(afterFirst);
    } finally {
      live.$client.close();
    }
  });

  it("drops exact reserve padding next to a clean record", async () => {
    const { ledger, live } = await scrubFixture();
    try {
      const sample = sampleLine("keep this note");
      const padding = '{"rerail-scrub-reserve":"   "}\n';
      writeFileSync(ledger, sample + padding);

      expect(await runScrubCommand([], () => "usage")).toBe(0);

      // Keep any spare spaces before the final LF so the next append starts on a new line.
      expect(readFileSync(ledger, "utf8")).toBe(`${sample.trimEnd()}${" ".repeat(padding.length)}\n`);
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
