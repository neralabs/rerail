/**
 * The Git the one daemon runs for every session comes from the person's `PATH`, not from that of the session whose
 * launch started it. A tool that runs coding-agent workers puts a Git stand-in first on their `PATH` that refuses
 * Rerail's `-c` options in the person's repository; a daemon a worker's hook started kept that stand-in, and every hook
 * of every session there failed with `Git could not say where the repository of … is` until the daemon restarted.
 *
 * Each launch here is caught at its spawn, which records the environment the daemon would get and exits at once: the
 * start then fails as a launch that exits does, and the test reads which Git that environment's `PATH` finds and what
 * it answers Rerail's ask.
 */
import { spawnSync, type SpawnOptions } from "node:child_process";
import { EventEmitter } from "node:events";
import { statSync } from "node:fs";
import { chmod, mkdir, mkdtemp, readFile, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { delimiter, dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { findGit, LOCATE_ARGS } from "../../../src/engine/index.js";
import {
  DAEMON_PATH_FILE,
  launchAutostart,
  SESSION_LAUNCH_VARIABLE,
  sessionLaunchEnvironment,
  startDaemon,
  type StartedChild,
} from "../../../src/runtime/daemon-control.js";
import { fakeMachine } from "../../support/platform/daemon-machine.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const REFUSAL = "runner: refused: git options that point elsewhere or change its settings.";

describe.skipIf(process.platform === "win32")("the PATH a daemon a session launches gets", () => {
  let root = "";
  let home = "";
  let repository = "";
  /** The person's own `PATH`: a folder holding this machine's Git. */
  let personPath = "";
  /** A worker session's `PATH`: the tool's refusing stand-in first, then the person's. */
  let workerPath = "";
  let standIn = "";
  /** The environment each launch handed the process it started, in order. */
  let launched: NodeJS.ProcessEnv[] = [];

  /** A spawn that notes the environment it is given and whose process exits at once, as a daemon that fails its start. */
  const spawn = (_command: string, _args: readonly string[], options: SpawnOptions): StartedChild => {
    launched.push(options.env ?? {});
    const child = Object.assign(new EventEmitter(), { pid: 4242, unref() {} });
    setImmediate(() => child.emit("exit", 3, null));
    return child;
  };

  /** A start of the daemon with `env` for the repository, as `rerail daemon start` there makes it; the launch fails. */
  async function start(env: NodeJS.ProcessEnv): Promise<void> {
    const machine = fakeMachine("linux", { env: { ...env, RERAIL_HOME: home }, spawn });
    const ensureSqlite = async (prefix: string) => ({ prefix, rebuilt: false });
    await expect(startDaemon({ home, packageRoot: "/nowhere/rerail", ensureSqlite }, { dev: true, cwd: repository }, machine)).rejects.toThrow(/exited with code 3/u);
  }

  /** What the Git `path` finds first answers Rerail's ask of where the repository is (git-locate.ts). */
  function locate(path: string | undefined): { git: string | undefined; status: number | null; stderr: string } {
    const git = findGit({ platform: process.platform, home: root, path, cwd: repository }).path;
    const asked = spawnSync(git ?? "git", ["-c", "core.fsmonitor=false", "-c", "core.hooksPath=/dev/null", "-C", repository, ...LOCATE_ARGS], { encoding: "utf8" });
    return { git, status: asked.status, stderr: asked.stderr.trim() };
  }

  beforeEach(async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-git-path-"));
    home = join(root, "home");
    repository = join(root, "repository");
    await mkdir(repository);
    spawnSync("git", ["init", "--quiet"], { cwd: repository });
    const machineGit = findGit().path!;
    const person = join(root, "person", "bin");
    await mkdir(person, { recursive: true });
    await symlink(machineGit, join(person, "git"));
    personPath = person;
    // The tool's stand-in, cut to the part that decides this refusal: any `-c` before the subcommand.
    const scratch = join(root, "runner-agents", "worker-1", "bin");
    await mkdir(scratch, { recursive: true });
    standIn = join(scratch, "git");
    await writeFile(standIn, `#!/bin/sh\nif [ "$1" = "-c" ]; then echo "${REFUSAL}" >&2; exit 1; fi\nexec "${machineGit}" "$@"\n`);
    await chmod(standIn, 0o755);
    workerPath = [scratch, person].join(delimiter);
    launched = [];
  });

  afterEach(async () => {
    await removeFolder(root);
  });

  it("refuses Rerail's ask through the stand-in a worker's PATH finds first, as the reporter's daemon did", () => {
    expect(locate(workerPath)).toEqual({ git: standIn, status: 1, stderr: REFUSAL });
    expect(locate(personPath)).toMatchObject({ git: join(personPath, "git"), status: 0 });
  });

  it("marks a hook's autostart as a session's launch", () => {
    const machine = fakeMachine("linux", { env: { RERAIL_HOME: home, PATH: workerPath }, spawn });
    expect(launchAutostart(machine)).toBe(true);
    expect(launched).toHaveLength(1);
    expect(launched[0]).toMatchObject({ [SESSION_LAUNCH_VARIABLE]: "1", PATH: workerPath });
  });

  it("hands a daemon a worker's hook launches the PATH the person's own start recorded, whose Git answers", async () => {
    await start({ PATH: personPath });
    await start(sessionLaunchEnvironment({ PATH: workerPath }));
    const [person, worker] = launched;
    expect(person!.PATH).toBe(personPath);
    expect(worker!.PATH).toBe(personPath);
    expect(worker![SESSION_LAUNCH_VARIABLE]).toBe("1");
    expect(locate(worker!.PATH)).toMatchObject({ git: join(personPath, "git"), status: 0, stderr: "" });
  });

  it("records the person's PATH alone, owner-only, and only the entries Rerail may run a program from", async () => {
    const inRepository = join(repository, "bin");
    await start({ PATH: ["relative/bin", join(root, "node_modules", ".bin"), inRepository, personPath].join(delimiter), SECRET_TOKEN: "never-on-disk" });
    const file = join(home, DAEMON_PATH_FILE);
    expect(JSON.parse(await readFile(file, "utf8"))).toEqual({ path: [personPath] });
    expect(statSync(file).mode & 0o777).toBe(0o600);
    expect(statSync(dirname(file)).mode & 0o077).toBe(0);
  });

  it("keeps the person's record when a coding agent runs rerail daemon start in its session", async () => {
    await start({ PATH: personPath });
    const recorded = await readFile(join(home, DAEMON_PATH_FILE), "utf8");
    // A worker's agent runs `rerail daemon start` (or set-up's --relay, /rerail-start) with its own PATH.
    await start({ PATH: workerPath, CLAUDECODE: "1" });
    expect(await readFile(join(home, DAEMON_PATH_FILE), "utf8")).toBe(recorded);
    expect(launched.map(env => env.PATH)).toEqual([personPath, personPath]);
  });

  it("keeps the person's record at a start the daemon or a session launched, which carries the mark on", async () => {
    await start({ PATH: personPath });
    const recorded = await readFile(join(home, DAEMON_PATH_FILE), "utf8");
    // The daemon's own update inherits the mark from the daemon a session launched.
    await start({ PATH: workerPath, [SESSION_LAUNCH_VARIABLE]: "1" });
    expect(await readFile(join(home, DAEMON_PATH_FILE), "utf8")).toBe(recorded);
  });

  it("hands a session's launch its own PATH while no start of the person's has recorded one", async () => {
    await start(sessionLaunchEnvironment({ PATH: workerPath }));
    expect(launched[0]!.PATH).toBe(workerPath);
    await expect(readFile(join(home, DAEMON_PATH_FILE), "utf8")).rejects.toMatchObject({ code: "ENOENT" });
  });
});
