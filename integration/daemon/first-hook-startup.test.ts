import { execFile, spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";
import { expect, test } from "vitest";
import { z } from "zod";
import { ENTRY_POINTS, openRerailDatabase, setUpRepository } from "../../src/engine/index.js";
import { DAEMON_STATE_FILE, readDaemonState } from "../../src/runtime/index.js";
import { removeFolder } from "../../test/support/platform/remove-folder.js";
import { startTestRepository } from "../../test/support/started-repository.js";

const run = promisify(execFile);
const cli = resolve(ENTRY_POINTS.cli);
const daemon = resolve(ENTRY_POINTS.daemon);
const hookLauncher = resolve(ENTRY_POINTS.hookLauncher);
const claudeHook = resolve(ENTRY_POINTS.claudeHook);
const daemonUrl = pathToFileURL(daemon).href;

/** Observe files loaded by the real daemon. SQLite and its binding loader stay outside the bundle. */
async function traceDaemonLoads(root: string) {
  const trace = join(root, "daemon-imports.txt");
  const preload = join(root, "trace-imports.mjs");
  await writeFile(preload, `
    import { appendFileSync } from "node:fs";
    import { registerHooks } from "node:module";
    import { pathToFileURL } from "node:url";
    import { isMainThread } from "node:worker_threads";
    const entry = ${JSON.stringify(daemonUrl)};
    if (isMainThread && process.argv[1] && pathToFileURL(process.argv[1]).href === entry) {
      const log = line => appendFileSync(${JSON.stringify(trace)}, line + "\\n");
      log("daemon entry");
      const sqlite = new Set();
      registerHooks({
        resolve(specifier, context, next) {
          const resolved = next(specifier, context);
          // A loopback HTTP start needs neither HTTPS nor TLS, even through import() or require().
          if (resolved.url === "node:https" || resolved.url === "node:tls") log(resolved.url);
          if ((context.parentURL === entry && specifier === "better-sqlite3") || sqlite.has(context.parentURL)) {
            sqlite.add(resolved.url);
          }
          return resolved;
        },
        load(url, context, next) {
          if (url.startsWith("file:") && url !== entry && !sqlite.has(url)) log(url);
          return next(url, context);
        },
      });
    }
  `);
  return { nodeOptions: `--import=${pathToFileURL(preload).href}`, trace };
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

const hookReply = z.object({ hookSpecificOutput: z.object({ hookEventName: z.literal("SessionStart"), additionalContext: z.string() }) });

function sessionStart(repo: string, env: NodeJS.ProcessEnv): string {
  const input = JSON.stringify({ session_id: "cold-start", cwd: repo, hook_event_name: "SessionStart", source: "startup" });
  const args = [hookLauncher, process.execPath, claudeHook];
  const hook = spawnSync(process.execPath, args, { cwd: repo, env, input, encoding: "utf8", timeout: 40_000 });
  const log = join(env.RERAIL_HOME ?? repo, "daemon.log");
  const startup = existsSync(log) ? readFileSync(log, "utf8").slice(-4_000) : "no daemon log";
  expect(hook.status, hook.error?.message ?? hook.stderr).toBe(0);
  expect(hook.stdout.trim(), startup).not.toBe("{}");
  return hookReply.parse(JSON.parse(hook.stdout)).hookSpecificOutput.additionalContext;
}

interface ColdRepository {
  root: string;
  home: string;
  repo: string;
  env: NodeJS.ProcessEnv;
}

async function coldRepository(check: (fixture: ColdRepository) => Promise<void>): Promise<void> {
  const root = await mkdtemp(join(tmpdir(), "rr-hook-"));
  const home = join(root, ".rerail");
  const repo = join(root, "repo");
  const env = {
    ...process.env, HOME: root, USERPROFILE: root, RERAIL_HOME: home, CLAUDE_PROJECT_DIR: repo,
    CLAUDE_ENV_FILE: join(root, "session.env"), RERAIL_AUTOSTART: "1", RERAIL_ENGINE_SOCKET: undefined,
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

test("a cold Claude Code hook gets context after loading one daemon entry", { timeout: 60_000 }, async () => {
  await coldRepository(async ({ root, repo, env }) => {
    const { nodeOptions, trace } = await traceDaemonLoads(root);
    const context = sessionStart(repo, { ...env, NODE_OPTIONS: nodeOptions });
    const link = context.match(/^This session in the Rerail dashboard: (\S+)$/mu)?.[1];
    expect(link && new URL(link).searchParams.get("sessionId")).toBe("cold-start");
    expect((await readFile(trace, "utf8")).trim().split("\n")).toEqual(["daemon entry"]);
  });
});

/** Fail the native binding only in the daemon and the probe. Simulate the rebuild without replacing a mapped DLL. */
async function brokenSqlite(root: string, home: string) {
  const trace = join(root, "sqlite-repair.txt");
  const repaired = join(root, "sqlite-rebuilt");
  const preload = join(root, "broken-sqlite.cjs");
  await writeFile(preload, `
    const { appendFileSync, existsSync, writeFileSync } = require("node:fs");
    const childProcess = require("node:child_process");
    const { extname, sep } = require("node:path");
    const { pathToFileURL } = require("node:url");
    const { isMainThread } = require("node:worker_threads");
    const entry = ${JSON.stringify(daemonUrl)};
    const launchers = ${JSON.stringify([cli, hookLauncher, claudeHook].map(file => pathToFileURL(file).href))};
    const runnable = process.argv[1] && pathToFileURL(process.argv[1]).href;
    const log = line => appendFileSync(${JSON.stringify(trace)}, line + "\\n");
    const receipt = ${JSON.stringify(repaired)};
    const holder = ${JSON.stringify(join(home, "locks", "daemon.json"))};
    const { dlopen } = process;
    process.dlopen = function (module, file, ...args) {
      if (isMainThread && !launchers.includes(runnable) && extname(file) === ".node" && file.split(sep).includes("better-sqlite3")) {
        const processName = runnable === entry ? "daemon" : "probe";
        const ready = existsSync(receipt);
        const claimed = processName === "daemon" && existsSync(holder) ? " after claiming its home" : "";
        log(processName + (ready ? " loaded SQLite" : " could not load SQLite") + claimed);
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
    const { nodeOptions, trace } = await brokenSqlite(root, home);
    sessionStart(repo, { ...env, NODE_OPTIONS: nodeOptions });
    expect((await readFile(trace, "utf8")).trim().split("\n")).toEqual([
      "daemon could not load SQLite", "probe could not load SQLite", "requested SQLite rebuild", "probe loaded SQLite", "daemon loaded SQLite",
    ]);
    const state = await readDaemonState(join(home, DAEMON_STATE_FILE));
    if (state?.accessToken === undefined) throw new Error("the repaired daemon did not announce its endpoint");
    const response = await fetch(new URL("/api/sessions/cold-start", state.url), {
      headers: { "x-rerail-access": state.accessToken }, signal: AbortSignal.timeout(5_000),
    });
    expect(response.status).toBe(200);
    expect(await response.json()).toMatchObject({ session: { sessionId: "cold-start", host: "claude-code" } });
  });
});
