import { spawnSync } from "node:child_process";
import { chmodSync, readdirSync } from "node:fs";
import { chmod, lstat, mkdir, mkdtemp, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import { openRerailDatabase } from "../../../src/engine/storage/database.js";
import { makeLedgerFolder } from "../../../src/engine/storage/ledger-paths.js";
import { RERAIL_MIGRATIONS, type Migration } from "../../../src/engine/storage/migrations.js";
import { keepFilesPrivate, keepFolderPrivate, makeRerailHome, openToOthers } from "../../../src/engine/storage/private-files.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

// Spied, each call still the real one, so a case can make `chmod` fail as a system that refuses it does.
vi.mock("node:fs", { spy: true });

const temporaryDirectories: string[] = [];

afterEach(async () => {
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  vi.mocked(chmodSync).mockReset();
  await Promise.all(temporaryDirectories.splice(0).map(path => removeFolder(path)));
});

async function temporaryDirectory(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "rerail-private-files-"));
  temporaryDirectories.push(root);
  return root;
}

async function mode(path: string): Promise<number> {
  return (await lstat(path)).mode & 0o777;
}

/** `folder` as a person makes it by hand: it and its `created-rules/` `0755`, with a `daemon.json` `0644`. */
async function madeWithMkdir(folder: string): Promise<string> {
  await mkdir(join(folder, "created-rules"), { recursive: true });
  for (const made of [folder, join(folder, "created-rules")]) await chmod(made, 0o755);
  await writeFile(join(folder, "daemon.json"), "{}");
  await chmod(join(folder, "daemon.json"), 0o644);
  return folder;
}

/** The modes of `folder`, its `created-rules/`, its `daemon.json` and its `rerail.sqlite`. */
async function modesIn(folder: string): Promise<number[]> {
  return await Promise.all([folder, ...["created-rules", "daemon.json", "rerail.sqlite"].map(name => join(folder, name))].map(mode));
}

describe.skipIf(process.platform === "win32")("what Rerail keeps private", () => {
  it("is a new Rerail home, made readable by its owner only", async () => {
    const home = join(await temporaryDirectory(), "home");
    makeRerailHome(home);
    expect(await mode(home)).toBe(0o700);
  });

  it("is the folder of the events hooks left while the daemon did not read, kept private as the home is made", async () => {
    const home = join(await temporaryDirectory(), "home");
    await mkdir(join(home, "untaken-events"), { recursive: true });
    await chmod(join(home, "untaken-events"), 0o755);
    makeRerailHome(home);
    expect(await mode(join(home, "untaken-events"))).toBe(0o700);
  });

  it("is the folder of the rules created by you written in .rerail, kept private as the home is made", async () => {
    const home = join(await temporaryDirectory(), "home");
    await mkdir(join(home, "created-rules"), { recursive: true });
    await chmod(join(home, "created-rules"), 0o755);
    makeRerailHome(home);
    expect(await mode(join(home, "created-rules"))).toBe(0o700);
  });

  it("is a folder kept private on every call, made or not, since a chmod starts no program", async () => {
    const folder = join(await temporaryDirectory(), "tokens");
    await mkdir(folder);
    await chmod(folder, 0o755);
    keepFolderPrivate(folder);
    expect(await mode(folder)).toBe(0o700);
  });

  it("takes only the list from a session records folder another program made, so an account it let in still makes its own folder there", async () => {
    const root = await temporaryDirectory();
    // 2775: a folder a person shares with their group (setgid, group-writable); 777 and 755, as Git or `mkdir` leave one
    // under a loose umask; 700, as Rerail makes one. One the group or others may still add to also becomes sticky.
    for (const [found, kept] of [[0o2775, 0o3731], [0o777, 0o1733], [0o755, 0o711], [0o700, 0o700]] as const) {
      const sessions = join(root, found.toString(8), ".rerail", "sessions");
      await mkdir(sessions, { recursive: true });
      await chmod(sessions, found);
      // macOS drops the set-group-ID bit for an account outside the folder's group (wheel, in `/tmp`); it stays dropped.
      const dropped = found & ~((await lstat(sessions)).mode & 0o7777) & 0o7000;
      const session = join(sessions, "a".repeat(64));
      await makeLedgerFolder(session, { repair: true });
      expect((await lstat(sessions)).mode & 0o7777, found.toString(8)).toBe(kept & ~dropped);
      expect(await mode(session)).toBe(0o700);
    }
  });

  it("opens every session in a records folder whose mode change the system refuses, says so once, and tries again once its mode changed", async () => {
    const sessions = join(await temporaryDirectory(), ".rerail", "sessions");
    await mkdir(sessions, { recursive: true });
    await chmod(sessions, 0o755);
    const written = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    vi.mocked(chmodSync).mockImplementation(path => {
      throw Object.assign(new Error(`EPERM: operation not permitted, chmod '${String(path)}'`), { code: "EPERM" });
    });
    const tried = (): number => vi.mocked(chmodSync).mock.calls.filter(([path]) => path === sessions).length;
    const named = (): number => written.mock.calls.filter(([line]) => String(line).startsWith(`rerail: could not keep ${sessions} `)).length;
    const open = async (id: string): Promise<void> => {
      // What the daemon runs as it opens a session (`#openLedger`).
      const session = join(sessions, id.repeat(64));
      await makeLedgerFolder(session, { repair: true });
      keepFolderPrivate(session);
      expect(await mode(session)).toBe(0o700);
      await new Promise(resolve => setImmediate(resolve));
    };
    await open("a");
    await open("b");
    expect([tried(), named()]).toEqual([1, 1]);
    // Its mode changed, then another account's session made its folder there, which sets the change time again.
    await chmod(sessions, 0o750);
    await mkdir(join(sessions, "e".repeat(64)));
    await open("c");
    expect([tried(), named()]).toEqual([2, 2]);
  });

  it("is a secret with no group or other permission, and one with any is named with its mode", async () => {
    const key = join(await temporaryDirectory(), "key.pem");
    await writeFile(key, "key");
    await chmod(key, 0o600);
    expect(await openToOthers(key)).toBeUndefined();
    await chmod(key, 0o620);
    expect(await openToOthers(key)).toBe("is open to other users (mode 0620)");
    await expect(openToOthers(join(key, "..", "missing.pem"))).rejects.toThrow(/ENOENT/u);
  });

  it("takes group and other access from an existing Rerail home and the private files in it", async () => {
    const home = join(await temporaryDirectory(), "home");
    await mkdir(home, { mode: 0o755 });
    await chmod(home, 0o755);
    const privateFiles = [
      "rerail.sqlite.pre-update", "rerail.sqlite-wal", "harness.sqlite", "daemon.json", "access-token", "daemon.log",
      "hook-failures.jsonl", "hook-failures.jsonl.1",
    ];
    for (const name of [...privateFiles, "notes.txt"]) {
      await writeFile(join(home, name), "x");
      await chmod(join(home, name), 0o644);
    }
    makeRerailHome(home);
    expect(await mode(home)).toBe(0o700);
    for (const name of privateFiles) expect(await mode(join(home, name)), name).toBe(0o600);
    // Not Rerail's to change.
    expect(await mode(join(home, "notes.txt"))).toBe(0o644);
  });

  it("follows no symlink in the Rerail home", async () => {
    const root = await temporaryDirectory();
    const home = join(root, "home");
    const outside = join(root, "outside.json");
    await mkdir(home, { mode: 0o700 });
    await writeFile(outside, "{}");
    await chmod(outside, 0o644);
    await symlink(outside, join(home, "daemon.json"));
    makeRerailHome(home);
    expect(await mode(outside)).toBe(0o644);
  });

  it("takes group and other access from a Rerail database a writer opens, and from the files named after it", async () => {
    const path = join(await temporaryDirectory(), "home", "rerail.sqlite");
    openRerailDatabase(path).$client.close();
    expect(await mode(path)).toBe(0o600);
    await chmod(path, 0o644);
    await writeFile(`${path}.pre-update`, "copy");
    await chmod(`${path}.pre-update`, 0o644);
    openRerailDatabase(path).$client.close();
    expect(await mode(path)).toBe(0o600);
    expect(await mode(`${path}.pre-update`)).toBe(0o600);
  });

  it("is a Rerail home a person made with mkdir, with the private files in it, once a writer opens its database there", async () => {
    const home = await madeWithMkdir(join(await temporaryDirectory(), "home"));
    vi.stubEnv("RERAIL_HOME", home);

    openRerailDatabase(join(home, "rerail.sqlite")).$client.close();

    expect(await modesIn(home)).toEqual([0o700, 0o700, 0o600, 0o600]);
  });

  it("is not a folder --database names that the person made, which others may share, but is Rerail's own files in it", async () => {
    const shared = await madeWithMkdir(join(await temporaryDirectory(), "team"));

    openRerailDatabase(join(shared, "rerail.sqlite")).$client.close();

    expect(await modesIn(shared)).toEqual([0o755, 0o700, 0o600, 0o600]);
  });

  it("is every folder a writer's open makes for a path --database names, the missing folders above it included", async () => {
    const root = await temporaryDirectory();
    const made = [join(root, "mnt"), join(root, "mnt", "volume"), join(root, "mnt", "volume", "team")];

    openRerailDatabase(join(made[2]!, "rerail.sqlite")).$client.close();

    // Only the database's folder is set 0700 again after mkdir: the folders above it keep the mode mkdir gave them.
    expect(await Promise.all(made.map(mode))).toEqual([0o700, 0o700, 0o700]);
  });

  it("is a Rerail home made 0755 when a reader's open runs a pending schema step first, as every writer's open keeps it", async () => {
    const home = join(await temporaryDirectory(), "home");
    vi.stubEnv("RERAIL_HOME", home);
    const path = join(home, "rerail.sqlite");
    openRerailDatabase(path).$client.close();
    await chmod(home, 0o755);
    const pending: Migration = { id: "a-step-that-keeps-the-floor", up: () => undefined };

    openRerailDatabase(path, { readonly: true, migrations: [...RERAIL_MIGRATIONS, pending] }).$client.close();

    expect(await mode(home)).toBe(0o700);
  });

  it("is each folder and file an earlier build left open under created-rules/, once a writer opens the database beside it", async () => {
    const home = await temporaryDirectory();
    const lib = join(home, "created-rules", "sha256-rule", "lib");
    const left = [join(home, "created-rules"), join(home, "created-rules", "sha256-rule"), lib, join(lib, "calls.rerail")];
    await mkdir(lib, { recursive: true });
    await writeFile(left[3]!, "");
    for (const path of left) await chmod(path, path === left[3] ? 0o644 : 0o755);

    openRerailDatabase(join(home, "rerail.sqlite")).$client.close();

    expect(await Promise.all(left.map(mode))).toEqual([0o700, 0o700, 0o700, 0o600]);
  });

  it("is a folder beside the database whose name only starts with the file's, as team.sqlite-backups/, but not what it holds", async () => {
    const shared = await temporaryDirectory();
    const held = join(shared, "team.sqlite-backups", "monday");
    await mkdir(held, { recursive: true });
    await chmod(held, 0o755);

    openRerailDatabase(join(shared, "team.sqlite")).$client.close();

    expect(await Promise.all([dirname(held), held].map(mode))).toEqual([0o700, 0o755]);
  });

  it("is a folder under created-rules/ its owner may not list, set 0700 without failing the open", async () => {
    const home = await temporaryDirectory();
    const unlisted = join(home, "created-rules", "sha256-rule");
    await mkdir(unlisted, { recursive: true });
    await chmod(join(home, "created-rules"), 0o755);
    await chmod(unlisted, 0o311);

    openRerailDatabase(join(home, "rerail.sqlite")).$client.close();

    expect(await mode(unlisted)).toBe(0o700);
  });

  it("lists the database's folder once when a writer opens it, for the file and the home's other private files alike", async () => {
    const path = join(await temporaryDirectory(), "home", "rerail.sqlite");
    openRerailDatabase(path).$client.close();
    vi.mocked(readdirSync).mockClear();

    openRerailDatabase(path).$client.close();

    expect(vi.mocked(readdirSync).mock.calls.filter(([folder]) => folder === dirname(path))).toHaveLength(1);
  });

  it("keeps the locks a connection in this process holds while it tightens that database", async () => {
    const path = join(await temporaryDirectory(), "rerail.sqlite");
    const holder = new Database(path);
    try {
      holder.exec("CREATE TABLE t (x); BEGIN IMMEDIATE; INSERT INTO t VALUES (1);");
      await chmod(path, 0o644);
      keepFilesPrivate(join(path, ".."), ["rerail.sqlite"]);
      expect(await mode(path)).toBe(0o600);
      // Another process must still find the database locked: closing a descriptor of the file would have dropped
      // this process's POSIX locks, and with them the write transaction above.
      const writer = spawnSync(process.execPath, ["-e", `
        const Database = require(${JSON.stringify(require.resolve("better-sqlite3"))});
        const db = new Database(${JSON.stringify(path)}, { timeout: 0 });
        try { db.exec("BEGIN IMMEDIATE"); process.stdout.write("acquired"); } catch (error) { process.stdout.write(error.code); }
      `], { encoding: "utf8" });
      expect(writer.stdout).toBe("SQLITE_BUSY");
    } finally {
      holder.close();
    }
  });
});
