import { execFile, spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";
import { expect, test } from "vitest";
import { z } from "zod";
import { ENTRY_POINTS, openRerailDatabase, RR_CHILDREN_FOLDER, setUpRepository } from "../../src/engine/index.js";
import { DAEMON_STATE_FILE, readDaemonState } from "../../src/runtime/index.js";
import { removeFolder } from "../../test/support/platform/remove-folder.js";
import { DEAD_PID, until } from "../../test/support/processes/daemon-home.js";
import { startTestRepository } from "../../test/support/started-repository.js";

const run = promisify(execFile);
const cli = resolve(ENTRY_POINTS.cli);
const daemon = resolve(ENTRY_POINTS.daemon);
const hookLauncher = resolve(ENTRY_POINTS.hookLauncher);
const claudeHook = resolve(ENTRY_POINTS.claudeHook);

/** Records daemon file loads and can park a separate SQLite probe until the test releases it. */
async function traceStartup(root: string, holdProbe = false) {
  const trace = join(root, "daemon-imports.txt");
  const release = join(root, "release-probe");
  const preload = join(root, "trace-imports.mjs");
  await writeFile(preload, `
    import { appendFileSync, existsSync } from "node:fs";
    import { registerHooks } from "node:module";
    import { extname, isAbsolute, relative, sep } from "node:path";
    import { fileURLToPath, pathToFileURL } from "node:url";
    import { isMainThread } from "node:worker_threads";
    const runnable = process.argv[1] && pathToFileURL(process.argv[1]).href;
    const entry = ${JSON.stringify(pathToFileURL(daemon).href)};
    const dist = ${JSON.stringify(dirname(dirname(daemon)))};
    const launchers = ${JSON.stringify([cli, hookLauncher, claudeHook].map(file => pathToFileURL(file).href))};
    const log = line => appendFileSync(${JSON.stringify(trace)}, line + "\\n");
    if (isMainThread && runnable === entry) {
      log("daemon entry");
      registerHooks({ load(url, context, next) {
        const loaded = next(url, context);
        if (url.startsWith("file:") && url !== entry) {
          const file = relative(dist, fileURLToPath(url));
          if (!isAbsolute(file) && file.split(sep)[0] !== "..") log("daemon module: " + file);
        }
        return loaded;
      } });
    } else if (isMainThread && !launchers.includes(runnable)) {
      const dlopen = process.dlopen;
      process.dlopen = function (module, file, ...args) {
        const loaded = dlopen.call(this, module, file, ...args);
        // Prebuilt and locally built bindings have different file names.
        if (extname(file) === ".node" && file.split(sep).includes("better-sqlite3")) {
          log("SQLite probe child");
          if (${holdProbe}) {
            const pause = new Int32Array(new SharedArrayBuffer(4));
            const deadline = Date.now() + 30_000;
            while (!existsSync(${JSON.stringify(release)})) {
              if (Date.now() > deadline) throw new Error("the test did not release the SQLite probe");
              Atomics.wait(pause, 0, 0, 20);
            }
          }
        }
        return loaded;
      };
    }
  `);
  return { nodeOptions: `--import=${pathToFileURL(preload).href}`, trace, release };
}

async function prepareRepository(repo: string, home: string): Promise<void> {
  await mkdir(repo);
  await mkdir(home);
  await run("git", ["init", "-q"], { cwd: repo });
  const path = join(home, "rerail.sqlite");
  const key = startTestRepository(repo, path);
  const database = openRerailDatabase(path);
  try {
    setUpRepository(database, key, { packs: [] });
  } finally {
    database.$client.close();
  }
}

function sessionInput(repo: string): string {
  return JSON.stringify({ session_id: "cold-start", cwd: repo, hook_event_name: "SessionStart", source: "startup" });
}

function sessionStart(repo: string, env: NodeJS.ProcessEnv): string {
  const args = [hookLauncher, process.execPath, claudeHook];
  const hook = spawnSync(process.execPath, args, { cwd: repo, env, input: sessionInput(repo), encoding: "utf8", timeout: 40_000 });
  const log = join(env.RERAIL_HOME ?? repo, "daemon.log");
  const startup = existsSync(log) ? readFileSync(log, "utf8").slice(-4_000) : "no daemon log";
  expect(hook.status, hook.error?.message ?? hook.stderr).toBe(0);
  expect(hook.stdout.trim(), startup).not.toBe("{}");
  return hook.stdout;
}

interface ColdRepository {
  root: string;
  home: string;
  repo: string;
  env: NodeJS.ProcessEnv;
}

async function coldRepository(check: (fixture: ColdRepository) => Promise<void>, inherited = process.env): Promise<void> {
  const root = await mkdtemp(join(tmpdir(), "rr-hook-"));
  const home = join(root, ".rerail");
  const repo = join(root, "repo");
  const env = {
    ...inherited, HOME: root, USERPROFILE: root, RERAIL_HOME: home, CLAUDE_PROJECT_DIR: repo,
    CLAUDE_ENV_FILE: join(root, "session.env"),
    RERAIL_AUTOSTART: "1", RERAIL_ENGINE_SOCKET: undefined,
  };
  try {
    await prepareRepository(repo, home);
    await check({ root, home, repo, env });
  } finally {
    try {
      await run(process.execPath, [cli, "daemon", "stop"], { env, timeout: 15_000 });
    } finally {
      await removeFolder(root);
    }
  }
}

/** Holds the cleanup before it reads the directory, regardless of how it lists the names. */
async function watchCleanup(root: string, parent: string) {
  const preload = join(root, "cleanup.cjs");
  const report = join(root, "scan.txt");
  const release = join(root, "release");
  const owner = join(root, "daemon-owner.json");
  const state = join(dirname(parent), DAEMON_STATE_FILE);
  await writeFile(preload, `
    const fs = require("node:fs");
    const { pathToFileURL } = require("node:url");
    const { isMainThread } = require("node:worker_threads");
    const daemonMain = isMainThread && process.argv[1] && pathToFileURL(process.argv[1]).href === ${JSON.stringify(pathToFileURL(daemon).href)};
    if (daemonMain) fs.writeFileSync(${JSON.stringify(owner)}, JSON.stringify({ pid: process.pid, origin: performance.timeOrigin }));
    function holdBefore(scan) {
      return function (path, ...options) {
        if (String(path) === ${JSON.stringify(parent)} && !fs.existsSync(${JSON.stringify(report)})) {
          fs.writeFileSync(${JSON.stringify(report + ".pending")}, fs.existsSync(${JSON.stringify(state)}) ? "listening" : "starting");
          fs.renameSync(${JSON.stringify(report + ".pending")}, ${JSON.stringify(report)});
          if (!daemonMain) {
            const pause = new Int32Array(new SharedArrayBuffer(4));
            const deadline = Date.now() + 50_000;
            while (!fs.existsSync(${JSON.stringify(release)})) {
              if (Date.now() > deadline) throw new Error("the test did not release the cleanup scan");
              Atomics.wait(pause, 0, 0, 20);
            }
          }
        }
        return scan.call(this, path, ...options);
      };
    }
    for (const method of ["readdir", "opendir"]) {
      fs[method] = holdBefore(fs[method]);
      fs[method + "Sync"] = holdBefore(fs[method + "Sync"]);
      fs.promises[method] = holdBefore(fs.promises[method]);
    }
    require("node:module").syncBuiltinESMExports();
  `);
  return { owner, report, release, nodeOptions: `--require=${JSON.stringify(preload.replaceAll("\\", "/"))}` };
}

test("a cold Claude Code hook answers while abandoned child folders are still being scanned", { timeout: 90_000 }, async () => {
  await coldRepository(async ({ root, home, repo, env }) => {
    const parent = join(home, RR_CHILDREN_FOLDER);
    const abandoned = join(parent, `run-${DEAD_PID}-${Math.round(performance.timeOrigin)}-test`);
    await mkdir(abandoned, { recursive: true });
    const { owner, report, release, nodeOptions } = await watchCleanup(root, parent);
    let live: string[];
    try {
      expectSetUpSession(contextOf(sessionStart(repo, { ...env, NODE_OPTIONS: nodeOptions })));
      await until(() => existsSync(report), 15_000, "the child folder scan to start");
      expect(await readFile(report, "utf8"), "cleanup started before the daemon announced its endpoint").toBe("listening");
      expect(existsSync(abandoned), "the hook must not wait for cleanup before answering").toBe(true);
      const { pid, origin } = z.object({ pid: z.number().int().positive(), origin: z.number() }).parse(JSON.parse(await readFile(owner, "utf8")));
      live = ["run", "session"].map(kind => join(parent, `${kind}-${pid}-${Math.round(origin)}-x`));
      for (const folder of live) await mkdir(folder);
    } finally {
      await writeFile(release, "");
    }
    // A graceful stop waits for the scan to finish, including folders listed after the abandoned one.
    await run(process.execPath, [cli, "daemon", "stop"], { env, timeout: 15_000 });
    expect(existsSync(abandoned)).toBe(false);
    for (const folder of live) expect(existsSync(folder), "cleanup removed a live daemon child folder").toBe(true);
  });
});

const hookReply = z.object({ hookSpecificOutput: z.object({ hookEventName: z.literal("SessionStart"), additionalContext: z.string() }) });

function contextOf(output: string): string {
  return hookReply.parse(JSON.parse(output)).hookSpecificOutput.additionalContext;
}

function expectSetUpSession(context: string): void {
  expect(context).toContain("Rerail is on in this repo");
  const link = context.match(/This session in the Rerail dashboard: (\S+)/u)?.[1];
  expect(link, "the note's dashboard link").toBeDefined();
  const url = new URL(link ?? "");
  expect(url.searchParams.get("sessionId")).toBe("cold-start");
  expect(url.searchParams.get("host")).toBe("claude-code");
  expect(url.hash).toBe("#sessions");
}

async function expectRecordedSession(home: string): Promise<void> {
  const state = await readDaemonState(join(home, DAEMON_STATE_FILE));
  if (state?.accessToken === undefined) throw new Error("the test daemon did not announce its endpoint");
  const response = await fetch(new URL("/api/sessions/cold-start", state.url), {
    headers: { "x-rerail-access": state.accessToken }, signal: AbortSignal.timeout(5_000),
  });
  expect(response.status).toBe(200);
  expect(await response.json()).toMatchObject({ session: { sessionId: "cold-start", host: "claude-code" } });
}

test("a cold Claude Code hook records its session and returns the same context as a warm hook", { timeout: 90_000 }, async () => {
  await coldRepository(async ({ home, repo, env }) => {
    const cold = contextOf(sessionStart(repo, env));
    expectSetUpSession(cold);
    await expectRecordedSession(home);
    expect(contextOf(sessionStart(repo, env))).toBe(cold);
  });
});

test("a healthy cold hook needs no separate SQLite probe before answering", { timeout: 60_000 }, async () => {
  await coldRepository(async ({ root, repo, env }) => {
    const { nodeOptions, trace, release } = await traceStartup(root, true);
    const args = [hookLauncher, process.execPath, claudeHook];
    const reply = run(process.execPath, args, { cwd: repo, env: { ...env, NODE_OPTIONS: nodeOptions }, timeout: 40_000 });
    reply.child.stdin?.end(sessionInput(repo));
    const abort = new AbortController();
    const observed = (async () => {
      while (!abort.signal.aborted) {
        if (existsSync(trace) && readFileSync(trace, "utf8").includes("SQLite probe child")) return "probe blocked the first hook";
        await new Promise(resolve => setTimeout(resolve, 20));
      }
      return "test ended";
    })();
    try {
      const first = await Promise.race([reply.then(() => "hook answered"), observed]);
      expect(first).toBe("hook answered");
      expectSetUpSession(contextOf((await reply).stdout));
    } finally {
      abort.abort();
      await writeFile(release, "");
      await Promise.allSettled([reply, observed]);
    }
  });
});

/** Makes the binding fail until the launcher requests a rebuild, without changing the installed binding. */
async function brokenSqlite(root: string) {
  const trace = join(root, "sqlite-repair.txt");
  const repaired = join(root, "sqlite-rebuilt");
  const preload = join(root, "broken-sqlite.cjs");
  await writeFile(preload, `
    const { appendFileSync, existsSync, writeFileSync } = require("node:fs");
    const childProcess = require("node:child_process");
    const { extname, sep } = require("node:path");
    const { pathToFileURL } = require("node:url");
    const { isMainThread } = require("node:worker_threads");
    const entry = ${JSON.stringify(pathToFileURL(daemon).href)};
    const launchers = ${JSON.stringify([cli, hookLauncher, claudeHook].map(file => pathToFileURL(file).href))};
    const runnable = process.argv[1] && pathToFileURL(process.argv[1]).href;
    const log = line => appendFileSync(${JSON.stringify(trace)}, line + "\\n");
    const receipt = ${JSON.stringify(repaired)};
    const { dlopen } = process;
    process.dlopen = function (module, file, ...args) {
      if (isMainThread && !launchers.includes(runnable) && extname(file) === ".node" && file.split(sep).includes("better-sqlite3")) {
        const processName = runnable === entry ? "daemon" : "probe";
        const ready = existsSync(receipt);
        log(processName + (ready ? " loaded SQLite" : " could not load SQLite"));
        if (!ready) throw Object.assign(new Error("test binding built for another Node ABI"), { code: "ERR_DLOPEN_FAILED" });
      }
      return dlopen.call(this, module, file, ...args);
    };
    const spawn = childProcess.spawn;
    childProcess.spawn = function (file, args, options) {
      const rebuild = Array.isArray(args) ? args.indexOf("rebuild") : -1;
      if (rebuild >= 0 && args[rebuild + 1] === "better-sqlite3") {
        log("requested SQLite rebuild");
        writeFileSync(receipt, "");
        return spawn(process.execPath, ["--version"], options);
      }
      return spawn(file, args, options);
    };
    require("node:module").syncBuiltinESMExports();
  `);
  return { trace, nodeOptions: `--require=${JSON.stringify(preload.replaceAll("\\", "/"))}` };
}

test("a cold hook repairs an incompatible SQLite binding after the daemon exits", { timeout: 60_000 }, async () => {
  await coldRepository(async ({ root, home, repo, env }) => {
    const { nodeOptions, trace } = await brokenSqlite(root);
    expectSetUpSession(contextOf(sessionStart(repo, { ...env, NODE_OPTIONS: nodeOptions })));
    await expectRecordedSession(home);
    expect((await readFile(trace, "utf8")).trim().split("\n")).toEqual([
      "daemon could not load SQLite", "probe could not load SQLite", "requested SQLite rebuild", "probe loaded SQLite", "daemon loaded SQLite",
    ]);
  });
});

test("a cold Claude Code hook runs one fresh SQLite probe before loading a bundled daemon", { timeout: 60_000 }, async () => {
  await coldRepository(async ({ root, repo, env }) => {
    const { nodeOptions, trace } = await traceStartup(root);
    expectSetUpSession(contextOf(sessionStart(repo, { ...env, NODE_OPTIONS: nodeOptions })));
    expect((await readFile(trace, "utf8")).trim().split("\n")).toEqual(["SQLite probe child", "daemon entry"]);
  });
});

test("the cold hook test leaves the caller's Claude environment file alone", { timeout: 60_000 }, async () => {
  const outer = await mkdtemp(join(tmpdir(), "rr-env-"));
  const sentinel = join(outer, "session.env");
  const original = "export EXISTING_SESSION=untouched\n";
  try {
    await writeFile(sentinel, original);
    await coldRepository(async ({ root, repo, env }) => {
      const reply = contextOf(sessionStart(repo, env));
      expectSetUpSession(reply);
      expect(await readFile(sentinel, "utf8")).toBe(original);
      expect(await readFile(join(root, "session.env"), "utf8")).toContain("cold-start");
    }, { ...process.env, CLAUDE_ENV_FILE: sentinel });
  } finally {
    await removeFolder(outer);
  }
});
