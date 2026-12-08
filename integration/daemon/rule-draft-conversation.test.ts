import { execFile, spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtemp, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { promisify } from "node:util";
import { expect, it } from "vitest";
import { ENTRY_POINTS } from "../../src/engine/index.js";
import { DAEMON_STATE_FILE, probeDaemon, readDaemonState, stopDaemon } from "../../src/runtime/index.js";
import { removeFolder } from "../../test/support/platform/remove-folder.js";

const CLI = resolve("dist/cli/cli.js");
const DAEMON = resolve(ENTRY_POINTS.daemon);
const run = promisify(execFile);
const RULE_ID = "local:ask-before-delete";
const FLAG = "RERAIL_EXPERIMENTAL_CONVERSATION_RULES";

const DRAFT = {
  kind: "conversation",
  rule: {
    id: RULE_ID, title: "Ask before deleting files", mode: "steer",
    match: { field: "input.command", regex: "^rm " },
    sample: { source: "tool:Bash", boundary: "tool-call" },
    action: { content: "Check before deleting files." }, repeat: { mode: "always" },
  },
};

function rerail(cwd: string, env: NodeJS.ProcessEnv, args: readonly string[]) {
  return run(process.execPath, [CLI, "--rerail-managed-child", "rules", ...args], { cwd, env, timeout: 30_000, windowsHide: true });
}

function start(stateFile: string, env: NodeJS.ProcessEnv) {
  const child = spawn(process.execPath, [DAEMON, "--port", "0", "--state-file", stateFile], {
    env, stdio: ["ignore", "ignore", "pipe"], windowsHide: true,
  });
  let stderr = "";
  child.stderr.on("data", bytes => { stderr += String(bytes); });
  return { child, closed: once(child, "close"), stderr: () => stderr };
}

async function daemonHealth(stateFile: string, pid: number | undefined, signal: AbortSignal) {
  const state = await readDaemonState(stateFile);
  if (state === undefined || state.pid !== pid) return undefined;
  const answer = await probeDaemon(state, { signal });
  return answer.status === "ok" && answer.health.pid === pid ? answer.health : undefined;
}

async function waitForHealth(stateFile: string, daemon: ReturnType<typeof start>) {
  const stopped = new AbortController();
  void daemon.closed.then(
    ([code, signal]) => stopped.abort(new Error(`Daemon exited (${code ?? signal}): ${daemon.stderr()}`)),
    error => stopped.abort(error),
  );
  const signal = AbortSignal.any([stopped.signal, AbortSignal.timeout(15_000)]);
  for (;;) {
    signal.throwIfAborted();
    const health = await daemonHealth(stateFile, daemon.child.pid, signal);
    signal.throwIfAborted();
    if (health !== undefined) return health;
    await delay(25, undefined, { signal });
  }
}

it.for(["0", "1"] as const)("reports from the daemon with conversation rules set to %s even when the CLI has the other setting", { timeout: 60_000 }, async (setting) => {
  const repo = await realpath(await mkdtemp(join(tmpdir(), "rr-conv-")));
  const home = join(repo, "home");
  const env = { ...process.env, RERAIL_HOME: home, RERAIL_AUTOSTART: "0", BROWSER: "none" };
  const file = join(repo, "draft.json");
  const add = () => rerail(repo, { ...env, [FLAG]: "1" }, ["add", file]);
  try {
    await run("git", ["init", "-q", "-b", "main"], { cwd: repo, timeout: 15_000 });
    await writeFile(file, JSON.stringify(DRAFT));
    if (setting === "1") await add();
    const stateFile = join(home, DAEMON_STATE_FILE);
    const daemon = start(stateFile, { ...env, [FLAG]: setting });
    try {
      const health = await waitForHealth(stateFile, daemon);
      expect(health.experiments.includes("CONVERSATION_RULES")).toBe(setting === "1");
      const added = setting === "0" ? await add() : undefined;
      const { stdout, stderr } = await rerail(repo, { ...env, [FLAG]: setting === "1" ? "0" : "1" }, ["show", RULE_ID]);
      expect(JSON.parse(stdout)).toEqual(DRAFT);
      if (added !== undefined) {
        expect(added.stdout).toMatch(/stored.*does not run/);
        expect(added.stdout).toContain(`start the Rerail daemon with ${FLAG}=1`);
        expect(stderr).toMatch(/stored.*does not run/);
        expect(stderr).toContain(`start the Rerail daemon with ${FLAG}=1`);
      } else {
        expect(stderr).not.toMatch(/stored.*does not run|could not tell/i);
      }
    } finally {
      if (daemon.child.exitCode === null) await stopDaemon(home).finally(() => daemon.child.kill());
      await daemon.closed;
    }
  } finally {
    await removeFolder(repo);
  }
});
