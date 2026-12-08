import { execFile, spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtemp, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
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

function start(home: string, env: NodeJS.ProcessEnv) {
  const child = spawn(process.execPath, [DAEMON, "--port", "0", "--state-file", join(home, DAEMON_STATE_FILE)], {
    env, stdio: ["ignore", "pipe", "pipe"], windowsHide: true,
  });
  let stderr = "";
  child.stderr.on("data", bytes => { stderr += String(bytes); });
  const closed = once(child, "close");
  const ready = Promise.race([
    once(child.stdout, "data").then(() => { child.stdout.resume(); }),
    closed.then(([code]) => { throw new Error(`daemon exited with code ${String(code)}: ${stderr}`); }),
  ]);
  return { child, closed, ready };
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
    const daemon = start(home, { ...env, [FLAG]: setting });
    try {
      await daemon.ready;
      const state = await readDaemonState(join(home, DAEMON_STATE_FILE));
      if (state === undefined) throw new Error("The test daemon did not record its state");
      const health = await probeDaemon(state);
      expect(health).toMatchObject({ status: "ok", health: { pid: daemon.child.pid } });
      if (health.status !== "ok") throw new Error("The test daemon did not answer");
      expect(health.health.experiments.includes("CONVERSATION_RULES")).toBe(setting === "1");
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
