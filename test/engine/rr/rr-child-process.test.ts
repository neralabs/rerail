/**
 * Where the `.rerail` runner's children keep what they write (`rr-child-process.ts`): below the Rerail home, this
 * user's alone, or in the system's temporary folder where there is no home this process may write; and removed once
 * their owner is gone, a process killed outright included.
 */
import { createHook } from "node:async_hooks";
import { spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { writeFile } from "node:fs/promises";
import { constants, getPriority, tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { PACKAGE_ROOT } from "../../../src/engine/package-root.js";
import { processState } from "../../../src/engine/process-liveness.js";
import { giveWay, removeLeftoverChildFolders, RR_CHILDREN_FOLDER, type RrChildOutcome, runChild, TEMP_CHILD_FOLDER_PREFIX } from "../../../src/engine/rr/rr-child-process.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

let root: string;
let home: string;
let temp: string;

beforeEach(() => {
  root = realpathSync(mkdtempSync(join(tmpdir(), "rr-child-process-")));
  home = join(root, "home");
  temp = join(root, "temp");
  mkdirSync(home);
  mkdirSync(temp);
  vi.stubEnv("RERAIL_HOME", home);
  // The system's temporary folder, as `os.tmpdir()` reads it, and the children inherit: this test's own.
  for (const name of ["TMPDIR", "TEMP", "TMP"]) vi.stubEnv(name, temp);
});

afterEach(() => {
  vi.unstubAllEnvs();
  chmodSync(home, 0o700);
  removeFolderSync(root);
});

/** The pid of a process that has ended: one started here and waited for. */
function endedPid(): number {
  const { pid } = spawnSync(process.execPath, ["-e", ""]);
  expect(processState(pid!)).toBe("gone");
  return pid!;
}

/** A child's folder named `name` in `parent` (the home's), holding a file, as a run leaves one. */
function childFolder(name: string, parent = join(home, RR_CHILDREN_FOLDER)): string {
  const folder = join(parent, name);
  mkdirSync(join(folder, "out"), { recursive: true });
  writeFileSync(join(folder, "out", "outputs.rro"), "source text a run read");
  return folder;
}

/**
 * A describe child held before it reads its request (a preload it inherits through `NODE_OPTIONS`), so its folder can be
 * looked at while it runs; it ends at its 3 s deadline.
 */
function heldChild(): Promise<RrChildOutcome> {
  const preload = join(root, "stall-rr-child.cjs");
  writeFileSync(preload, "if (process.argv.some(arg => /rr-child\\.[jt]s$/u.test(arg))) Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0);\n");
  vi.stubEnv("NODE_OPTIONS", [process.env.NODE_OPTIONS, `--require ${JSON.stringify(preload)}`].filter(Boolean).join(" "));
  const rule = join(root, "rule.rerail");
  writeFileSync(rule, '.policy "held" revision 1\n');
  return runChild(() => ({ kind: "describe", paths: [rule] }), {
    cwd: PACKAGE_ROOT,
    budgets: { deadlineMs: 3_000, threads: 1, memoryBytes: 2 ** 31, store: false },
  });
}

/** The name of the one folder in `parent` that holds a child's request, once there is one. */
async function requestFolder(parent: string): Promise<string> {
  const holding = (): string[] => (existsSync(parent) ? readdirSync(parent).filter(name => existsSync(join(parent, name, "request.json"))) : []);
  await expect.poll(holding, { timeout: 10_000 }).toHaveLength(1);
  return holding()[0]!;
}

describe("the .rerail children's folders", () => {
  // Windows has no POSIX modes.
  it.skipIf(process.platform === "win32")("are made in the Rerail home, this user's alone, and removed once the child ends", { timeout: 30_000 }, async () => {
    const parent = join(home, RR_CHILDREN_FOLDER);
    const ran = heldChild();
    const name = await requestFolder(parent);
    expect(name).toMatch(new RegExp(`^run-${process.pid}-${Math.round(performance.timeOrigin)}-`, "u"));
    expect(statSync(parent).mode & 0o777).toBe(0o700);
    expect(statSync(join(parent, name)).mode & 0o777).toBe(0o700);
    expect(statSync(join(parent, name, "request.json")).mode & 0o777).toBe(0o600);
    expect(statSync(join(parent, name, "out")).mode & 0o777).toBe(0o700);
    expect(await ran).toMatchObject({ status: "killed", reason: "deadline" });
    expect(readdirSync(parent)).toEqual([]);
    expect(readdirSync(temp)).toEqual([]);
  });

  // A command in a sandbox that may write only its workspace and the temporary folder, or on a machine with no home.
  it.skipIf(process.platform === "win32")("are made in the temporary folder where there is no Rerail home, which is never made for them", { timeout: 60_000 }, async () => {
    const missing = join(root, "no-home");
    vi.stubEnv("RERAIL_HOME", missing);
    const rule = join(root, "works.rerail");
    writeFileSync(rule, '.policy "works" revision 1\n.description "A rule."\n.language python\n.mode log\n.scope include "**/*.py"\n');
    expect(await runChild(() => ({ kind: "describe", paths: [rule] }), { cwd: PACKAGE_ROOT, budgets: { deadlineMs: 60_000, threads: 1, memoryBytes: 2 ** 31, store: false } }))
      .toMatchObject({ status: "completed" });
    const ran = heldChild();
    const name = await requestFolder(temp);
    expect(name).toMatch(new RegExp(`^${TEMP_CHILD_FOLDER_PREFIX}run-${process.pid}-${Math.round(performance.timeOrigin)}-`, "u"));
    expect(statSync(join(temp, name)).mode & 0o777).toBe(0o700);
    expect(await ran).toMatchObject({ status: "killed", reason: "deadline" });
    // The engine keeps its image store in the temporary folder too; no child's folder is left there.
    expect(readdirSync(temp).filter(entry => entry.startsWith(TEMP_CHILD_FOLDER_PREFIX))).toEqual([]);
    expect(existsSync(missing)).toBe(false);
  });

  // The superuser writes in any folder, whatever its mode.
  it.skipIf(process.platform === "win32" || process.getuid?.() === 0)("are made in the temporary folder where the Rerail home is not writable, and nothing in the home", { timeout: 30_000 }, async () => {
    chmodSync(home, 0o500);
    const ran = heldChild();
    expect(await requestFolder(temp)).toMatch(new RegExp(`^${TEMP_CHILD_FOLDER_PREFIX}run-`, "u"));
    expect(await ran).toMatchObject({ status: "killed", reason: "deadline" });
    expect(readdirSync(home)).toEqual([]);
    expect(readdirSync(temp)).toEqual([]);
  });

  it("left by a process that is gone are removed, and those of a running one, and anything else there, are kept", () => {
    const started = Math.round(performance.timeOrigin);
    const dead = childFolder(`session-${endedPid()}-${started}-a1b2c3`);
    const deadRun = childFolder(`run-${endedPid()}-${started}-d4e5f6`);
    const live = childFolder(`run-${process.pid}-${started}-g7h8i9`);
    const other = childFolder("notes");
    const done = removeLeftoverChildFolders(home, temp);
    expect(done.removed.sort()).toEqual([dead, deadRun].sort());
    expect(done.inUse).toEqual([{ folder: live, owner: process.pid }]);
    expect(done.failed).toEqual([]);
    expect(existsSync(dead)).toBe(false);
    expect(existsSync(deadRun)).toBe(false);
    expect(existsSync(live)).toBe(true);
    expect(existsSync(other)).toBe(true);
  });

  it("left by a process whose pid another process took since are removed, and those of the process at the pid are kept", async () => {
    const running = spawn(process.execPath, ["-e", "setInterval(() => {}, 1000)"], { stdio: "ignore" });
    try {
      await once(running, "spawn");
      const pid = running.pid!;
      const startedThen = 1_700_000_000_000;
      // The process at the pid started an hour after the folder's owner did: another process.
      const reused = childFolder(`session-${pid}-${startedThen}-a1b2c3`);
      const ownersNow = childFolder(`run-${pid}-${startedThen + 3_600_000}-d4e5f6`);
      // This process's pid, held by a process before it.
      const mine = childFolder(`run-${process.pid}-${startedThen}-g7h8i9`);
      const done = removeLeftoverChildFolders(home, temp, asked => (asked === pid ? startedThen + 3_600_000 : undefined));
      expect(done.removed.sort()).toEqual([mine, reused].sort());
      expect(done.inUse).toEqual([{ folder: ownersNow, owner: pid }]);
      // Where no start can be read, a running process at the pid keeps its folder.
      const unread = childFolder(`run-${pid}-${startedThen}-j1k2l3`);
      expect(removeLeftoverChildFolders(home, temp, () => undefined).inUse.map(({ folder }) => folder).sort()).toEqual([ownersNow, unread].sort());
    } finally {
      running.kill("SIGKILL");
      await once(running, "exit");
    }
  });

  it("left in the temporary folder by a process that is gone are removed, and only those: a link, or another's folder named alike, is not", () => {
    const started = Math.round(performance.timeOrigin);
    const dead = childFolder(`${TEMP_CHILD_FOLDER_PREFIX}session-${endedPid()}-${started}-a1b2c3`, temp);
    const live = childFolder(`${TEMP_CHILD_FOLDER_PREFIX}run-${process.pid}-${started}-d4e5f6`, temp);
    const notAChild = childFolder(`${TEMP_CHILD_FOLDER_PREFIX}tests-g7h8i9`, temp);
    const linked = join(temp, `${TEMP_CHILD_FOLDER_PREFIX}run-${endedPid()}-${started}-j1k2l3`);
    symlinkSync(notAChild, linked, process.platform === "win32" ? "junction" : "dir");
    const done = removeLeftoverChildFolders(home, temp);
    expect(done).toEqual({ removed: [dead], inUse: [{ folder: live, owner: process.pid }], failed: [] });
    expect([live, notAChild, linked].map(path => existsSync(path))).toEqual([true, true, true]);
  });

  it("are not looked for where the home and the temporary folder have none", () => {
    expect(removeLeftoverChildFolders(join(root, "no-home"), temp)).toEqual({ removed: [], inUse: [], failed: [] });
  });
});

describe("the Node a .rerail child starts with", () => {
  // Homebrew's cleanup after `brew upgrade` deletes the versioned keg a running daemon's `process.execPath` names.
  it("is the one this process started on, by the path its upgrade keeps, once the binary this process runs is gone", { timeout: 60_000 }, async () => {
    const rule = join(root, "works.rerail");
    writeFileSync(rule, '.policy "works" revision 1\n.description "A rule."\n.language python\n.mode log\n.scope include "**/*.py"\n');
    const execPath = process.execPath;
    process.execPath = join(root, "Cellar", "node@24", "24.21.0", "bin", "node");
    try {
      expect(await runChild(() => ({ kind: "describe", paths: [rule] }), { cwd: PACKAGE_ROOT, budgets: { deadlineMs: 60_000, threads: 1, memoryBytes: 2 ** 31, store: false } }))
        .toMatchObject({ status: "completed" });
    } finally {
      process.execPath = execPath;
    }
  });
});

describe("a .rerail child that gives way", () => {
  /** A describe child held as it starts (a preload it inherits), which writes its pid to the file returned. */
  function reportingChild(): string {
    const pidFile = join(root, "child.pid");
    const preload = join(root, "report-pid.cjs");
    writeFileSync(preload, `if (process.argv.some(arg => /rr-child\\.[jt]s$/u.test(arg))) { require("node:fs").writeFileSync(${JSON.stringify(pidFile)}, String(process.pid)); `
      + "Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0); }\n");
    vi.stubEnv("NODE_OPTIONS", [process.env.NODE_OPTIONS, `--require ${JSON.stringify(preload)}`].filter(Boolean).join(" "));
    return pidFile;
  }

  /**
   * `start` called, and a reading of what it opened that keeps this process up now: each resource it made (the child,
   * its channel, its stderr pipe, its deadline timer) whose `hasRef` says so, by type, sorted. Only what `start` made
   * while it ran counts, so what the process does besides, before or after, is never read.
   */
  function opening<T>(start: () => T): { started: T; holding: () => string[] } {
    const made: { type: string; resource: { hasRef?: () => boolean } }[] = [];
    const hook = createHook({ init: (_id, type, _trigger, resource) => { made.push({ type, resource: resource as { hasRef?: () => boolean } }); } }).enable();
    try {
      return { started: start(), holding: () => made.filter(({ resource }) => resource.hasRef?.() === true).map(({ type }) => type).sort() };
    } finally {
      hook.disable();
    }
  }

  it("runs below this process's priority: nice 19, or below normal on Windows, unless this process is lower", { timeout: 30_000 }, async () => {
    const pidFile = reportingChild();
    const stop = new AbortController();
    const ran = runChild(() => ({ kind: "describe", paths: [] }), {
      cwd: PACKAGE_ROOT,
      budgets: { deadlineMs: 30_000, threads: 1, memoryBytes: 2 ** 31, store: false, givesWay: true },
      signal: stop.signal,
    });
    await expect.poll(() => existsSync(pidFile), { timeout: 20_000 }).toBe(true);
    // Read after runChild returned its promise, so after it set the child's priority.
    const priority = getPriority(Number(readFileSync(pidFile, "utf8")));
    stop.abort();
    await ran;
    const lower = process.platform === "win32" ? constants.priority.PRIORITY_BELOW_NORMAL : constants.priority.PRIORITY_LOW;
    expect(priority).toBe(Math.max(getPriority(), lower));
  });

  // At nice 19 either branch leaves the child at this process's priority, so the case could not tell them apart.
  it.skipIf(getPriority() >= constants.priority.PRIORITY_LOW)("puts a child below normal on Windows, unless this process is lower", async () => {
    const child = spawn(process.execPath, ["-e", "setTimeout(() => {}, 60_000)"], { stdio: ["ignore", "ignore", "pipe", "ipc"] });
    try {
      await once(child, "spawn");
      giveWay(child, "win32");
      expect(getPriority(child.pid!)).toBe(Math.max(getPriority(), constants.priority.PRIORITY_BELOW_NORMAL));
    } finally {
      child.kill();
    }
  });

  // A command (`rerail scan`, a hook with no daemon) ends once its own work has: a build no session waits for does not
  // hold it, and is killed as it exits. Its deadline holds no process either way.
  it.each<[string, boolean, unknown]>([
    ["keeps this process up no longer than its own work", true, []],
    ["keeps this process up while it runs where it does not give way", false, expect.arrayContaining(["PROCESSWRAP"])],
  ])("%s", { timeout: 30_000 }, async (_name, givesWay, held) => {
    const pidFile = reportingChild();
    const stop = new AbortController();
    const { started: ran, holding } = opening(() => runChild(() => ({ kind: "describe", paths: [] }), {
      cwd: PACKAGE_ROOT,
      budgets: { deadlineMs: 30_000, threads: 1, memoryBytes: 2 ** 31, store: false, givesWay },
      signal: stop.signal,
    }));
    await expect.poll(() => existsSync(pidFile), { timeout: 20_000 }).toBe(true);
    // Another owner's timer, which keeps the process up, and its write are under way while the child's hold is read.
    const other = setTimeout(() => undefined, 30_000);
    const written = writeFile(join(root, "other.txt"), "another owner's write");
    const holds = holding();
    clearTimeout(other);
    await written;
    stop.abort();
    await ran;
    expect(holds).toEqual(held);
  });
});
