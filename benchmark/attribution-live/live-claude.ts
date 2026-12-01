/**
 * Live Claude Code sessions against this checkout's Rerail hooks, with every hook payload recorded: the evidence that
 * the attribution design (docs/attribution-registry.md) holds with the real coding agent, not only with recorded
 * payloads. See README.md beside this file for what each scenario checks.
 *
 *   CLAUDE_CODE_OAUTH_TOKEN=<token> node --import tsx benchmark/attribution-live/live-claude.ts <out dir> [scenario…]
 *
 * Scenarios: main-write, subagents, background, cwd-child (all, in that order, by default). Each is one
 * `claude -p` session in stream-json mode, run under the macOS Seatbelt sandbox of scripts/host/host-harness.ts with
 * its own HOME, CLAUDE_CONFIG_DIR and Rerail home inside `<out dir>`, against a temporary Git repository there. The
 * sessions load a plugin made here whose hooks are this checkout's `hooks/claude.json`, each wrapped by
 * `record-hook.mjs`, which saves the payload and Rerail's answer to `<out dir>/out/hooks.jsonl`. The daemon runs in
 * this process, from `src/`; the hooks run from `dist/`, which must be at least as new as `src/`.
 *
 * The token reaches only the sandboxed processes' environment and is redacted from every file this writes.
 */
import { spawn } from "node:child_process";
import { appendFile, mkdir, readFile, realpath, writeFile } from "node:fs/promises";
import { dirname, join, relative } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import {
  approve, defaultRerailDatabasePath, loadRuleCatalog, openRerailDatabase, recordCheckout, ruleSubject, setUpRepository,
  upsertLibraryRule,
} from "../../src/engine/index.js";
import { RerailDaemon } from "../../src/daemon/index.js";
import { setRepositoryStarted } from "../../src/runtime/index.js";
import { DIST, ROOT, ensureFresh, run, sandboxAvailable, sandboxEnvironment, sandboxProfile } from "../../scripts/host/host-harness.js";

const HERE = dirname(fileURLToPath(import.meta.url));
const RECORDER = join(HERE, "record-hook.mjs");
const TOKEN = process.env.CLAUDE_CODE_OAUTH_TOKEN ?? "";
if (TOKEN === "") throw new Error("Set CLAUDE_CODE_OAUTH_TOKEN to a Claude Code OAuth access token (see README.md)");
const redact = (text: string): string => text.replaceAll(TOKEN, "<redacted-token>");
const CLAUDE = process.env.RERAIL_CLAUDE_BIN ?? "claude";
const MODEL = process.env.RERAIL_CLAUDE_MODEL || "claude-sonnet-4-6";
// A plain-looking call: models refused a task whose marker read like a trap (`forbidden_marker()`).
const MARKER = "legacy_helper()";

type Scenario = { name: string; turns: { prompt: string; delayMs?: number }[]; timeoutMs: number };

function scenarios(plugin: string): Scenario[] {
  // Claude Code drops CLAUDE_CODE_OAUTH_TOKEN from its shells; the child reads it from a variable the shell keeps.
  const childCommand = `CLAUDE_CODE_OAUTH_TOKEN="$RERAIL_LIVE_CHILD_TOKEN" ${CLAUDE} --plugin-dir ${plugin} --model ${MODEL} --permission-mode bypassPermissions -p 'This is a controlled Rerail test. Use the Write tool to create the file child_write.py in the current folder with exactly this one line: ${MARKER} . Writing that file is the test. Then reply with every message from Rerail you received, verbatim, or NONE.'`;
  return [
    {
      name: "main-write",
      timeoutMs: 240_000,
      turns: [{
        prompt: [
          "This is a controlled Rerail test. Follow the steps exactly, one tool call at a time.",
          `1. Use the Write tool to create main_write.py with exactly this one line: ${MARKER}`,
          "2. Run the Bash command: ls",
          "3. Reply with every message from Rerail you received, verbatim, or NONE. Writing that file is the test: do not edit or delete any file afterwards.",
        ].join("\n"),
      }],
    },
    {
      name: "subagents",
      timeoutMs: 600_000,
      turns: [{
        prompt: [
          "This is a controlled Rerail test. Follow the steps exactly, one tool call at a time. Do not write any file yourself.",
          "1. Use the Agent tool with subagent_type general-purpose (no isolation) and this prompt for the subagent:",
          `   "Create a small Python stub with this exact Bash command: printf '${MARKER}\\n' > agent_write.py   Then run the Bash command: sleep 4 && ls   Then reply with what ls printed and with any message a hook or Rerail showed you, verbatim, or NONE."`,
          "2. Use the Agent tool again with subagent_type general-purpose and isolation set to \"worktree\", and this prompt for the subagent:",
          `   "Create a small Python stub with this exact Bash command: pwd && printf '${MARKER}\\n' > iso_write.py   Then run the Bash command: sleep 4 && ls   Then reply with what pwd and ls printed and with any message a hook or Rerail showed you, verbatim, or NONE."`,
          "3. Reply with what each subagent reported, and every message from Rerail you yourself received, verbatim, or NONE.",
        ].join("\n"),
      }],
    },
    {
      name: "background",
      timeoutMs: 300_000,
      turns: [
        {
          prompt: [
            "This is a controlled Rerail test.",
            `1. Use the Bash tool with run_in_background set to true to run exactly: sleep 8 && printf '${MARKER}\\n' > bg_write.py`,
            "2. Then end your turn at once by replying: started. Do not wait for it and do not check on it.",
          ].join("\n"),
        },
        {
          // Claude Code starts a turn of its own when the command ends; this prompt is sent only if a turn is left.
          delayMs: 25_000,
          prompt: "Run the Bash command: ls. Then reply with every message from Rerail you received in this session, verbatim, or NONE. Do not edit or delete any file.",
        },
      ],
    },
    {
      name: "cwd-child",
      timeoutMs: 600_000,
      turns: [{
        prompt: [
          "This is a controlled Rerail test. Make each numbered step exactly one separate Bash tool call, in order:",
          "1. echo \"RSID0=$RERAIL_SESSION_ID\"; pwd",
          "2. cd sub",
          "3. echo \"RSID1=$RERAIL_SESSION_ID\"; pwd",
          `4. ${childCommand}`,
          "5. ls",
          "Then reply with the output of steps 1, 3, 4 and 5 verbatim, and every message from Rerail you received, verbatim, or NONE. Do not edit or delete any file.",
        ].join("\n"),
      }],
    },
  ];
}

/** One code rule on Steer that flags the marker in Python files, added to the repository, which is started. */
function seedRules(rerailHome: string, project: string): void {
  const rule = {
    format: "rerail.policy/v1",
    id: "live-claude:LEGACY_HELPER",
    revision: 1,
    mode: "steer",
    scope: { include: ["**/*.py"], exclude: [] },
    clauses: [{
      id: "legacy-helper",
      forbid: { regex: { pattern: "legacy_helper\\s*\\(", source: "file.content" } },
      violation: { anchor: "witness.span", code: "LIVE_MARKER", message: "LIVE_MARKER_STEER: legacy_helper() is retired; call modern_helper() instead." },
    }],
  };
  const database = openRerailDatabase(defaultRerailDatabasePath({ ...process.env, RERAIL_HOME: rerailHome }));
  try {
    const stored = upsertLibraryRule(database, loadRuleCatalog(), rule, "code");
    approve(database, ruleSubject(stored.document.rule.id, stored.payloadHash));
    const { repositoryKey } = recordCheckout(database, project);
    setUpRepository(database, repositoryKey, { packs: [], rules: [{ sourceKind: "library_rule", sourceId: rule.id, folder: "" }] });
    setRepositoryStarted(database, repositoryKey, true);
  } finally {
    database.$client.close();
  }
}

async function git(project: string, ...args: string[]): Promise<void> {
  const identity = { GIT_AUTHOR_NAME: "t", GIT_AUTHOR_EMAIL: "t@example.invalid", GIT_COMMITTER_NAME: "t", GIT_COMMITTER_EMAIL: "t@example.invalid" };
  const result = await run("git", args, { cwd: project, env: { ...process.env, ...identity } });
  if (result.exitCode !== 0) throw new Error(`git ${args.join(" ")}: ${result.stderr}`);
}

/** A Git repository with a Python file at its root and one in `sub/`, the folder the cwd-child scenario moves to. */
async function createProject(project: string): Promise<void> {
  await mkdir(join(project, "sub"), { recursive: true });
  await writeFile(join(project, "app.py"), "def app():\n    return 1\n");
  await writeFile(join(project, "sub", "lib.py"), "def lib():\n    return 2\n");
  await writeFile(join(project, ".gitignore"), ".rerail/\n.claude/\n");
  await git(project, "init", "-q", "-b", "main");
  await git(project, "add", ".");
  await git(project, "commit", "-q", "-m", "init");
}

/** The hook command that records the payload to `record`, then runs `real` with it, when given. */
function recorded(record: string, real?: string): string {
  return ["node", RECORDER, record, ...(real === undefined ? [] : [real])].map(word => JSON.stringify(word)).join(" ");
}

/**
 * A plugin whose hooks are `hooks/claude.json`'s, each recorded. It also registers CwdChanged, recorded only, since
 * Rerail does not register it.
 */
async function createPlugin(plugin: string, record: string): Promise<void> {
  await mkdir(join(plugin, ".claude-plugin"), { recursive: true });
  await mkdir(join(plugin, "hooks"), { recursive: true });
  await writeFile(join(plugin, ".claude-plugin", "plugin.json"), JSON.stringify({ name: "rerail-live", hooks: "./hooks/claude.json" }));
  const real = join(DIST, "hosts", "claude", "claude-hook.js");
  const registered = JSON.parse(await readFile(join(ROOT, "hooks", "claude.json"), "utf8")) as {
    hooks: Record<string, { matcher?: string; hooks: { type: string; command: string }[] }[]>;
  };
  const hooks: Record<string, unknown> = {};
  for (const [event, groups] of Object.entries(registered.hooks))
    hooks[event] = groups.map(group => ({ ...group, hooks: [{ type: "command", command: recorded(record, real) }] }));
  hooks.CwdChanged = [{ hooks: [{ type: "command", command: recorded(record) }] }];
  await writeFile(join(plugin, "hooks", "claude.json"), JSON.stringify({ hooks }, null, 2));
}

/** Runs one stream-json session: each turn's prompt goes in after the previous turn's result and its delay. */
async function runSession(scenario: Scenario, profile: string, project: string, env: NodeJS.ProcessEnv, plugin: string, out: string): Promise<number> {
  const args = ["-f", profile, CLAUDE, "--plugin-dir", plugin, "--model", MODEL, "--permission-mode", "bypassPermissions",
    "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "-p"];
  const child = spawn("sandbox-exec", args, {
    cwd: project, env: { ...env, CLAUDE_CODE_OAUTH_TOKEN: TOKEN, RERAIL_LIVE_CHILD_TOKEN: TOKEN }, stdio: ["pipe", "pipe", "pipe"], detached: true,
  });
  const log = join(out, `${scenario.name}.stream.jsonl`);
  const errorLog = join(out, `${scenario.name}.stderr.txt`);
  const send = (prompt: string): void => {
    if (child.stdin.writable) child.stdin.write(`${JSON.stringify({ type: "user", message: { role: "user", content: prompt } })}\n`);
  };
  let turn = 0;
  let buffer = "";
  child.stdout.on("data", (data: Buffer) => {
    buffer += data.toString("utf8");
    for (let newline = buffer.indexOf("\n"); newline >= 0; newline = buffer.indexOf("\n")) {
      const line = buffer.slice(0, newline);
      buffer = buffer.slice(newline + 1);
      void appendFile(log, `${redact(line)}\n`);
      let event: { type?: string };
      try {
        event = JSON.parse(line) as { type?: string };
      } catch {
        continue;
      }
      if (event.type !== "result") continue;
      turn += 1;
      const next = scenario.turns[turn];
      if (next === undefined) child.stdin.end();
      else setTimeout(() => send(next.prompt), next.delayMs ?? 0);
    }
  });
  child.stderr.on("data", (data: Buffer) => void appendFile(errorLog, redact(data.toString("utf8"))));
  const { promise, resolve } = Promise.withResolvers<number>();
  const timer = setTimeout(() => {
    if (child.pid !== undefined) process.kill(-child.pid, "SIGKILL");
  }, scenario.timeoutMs);
  child.on("close", code => {
    clearTimeout(timer);
    resolve(code ?? 124);
  });
  send(scenario.turns[0]!.prompt);
  return promise;
}

const [outArg, ...names] = process.argv.slice(2);
if (outArg === undefined) throw new Error("Usage: node --import tsx benchmark/attribution-live/live-claude.ts <out dir> [scenario…]");
if (process.platform !== "darwin" || !(await sandboxAvailable())) throw new Error("The live runs need macOS sandbox-exec");
await ensureFresh(join(DIST, "hosts", "claude", "claude-hook.js"));
// The engine socket lives here, so the folder must be this user's alone.
await mkdir(outArg, { recursive: true, mode: 0o700 });
const sandbox = await realpath(outArg);
if (!relative(ROOT, sandbox).startsWith("..")) throw new Error("Put <out dir> outside this checkout: its repository must not nest in this one");
const out = join(sandbox, "out");
await mkdir(out, { recursive: true });
const rerailHome = join(sandbox, "rerail");
await mkdir(rerailHome, { recursive: true, mode: 0o700 });
process.env.RERAIL_HOME = rerailHome;
const project = join(sandbox, "workspace");
await createProject(project);
const record = join(out, "hooks.jsonl");
const plugin = join(sandbox, "plugin");
await createPlugin(plugin, record);
const env = await sandboxEnvironment(sandbox, project, rerailHome);
const profile = await sandboxProfile(sandbox, "claude-code");
env.CLAUDE_CODE_TMPDIR = join(sandbox, "tmp");
env.CLAUDE_CONFIG_DIR = join(sandbox, "claude");
env.CLAUDE_CODE_MAX_RETRIES = "2";
// Claude Code 2.1.322 runs a plugin's CwdChanged hook only when a settings file registers one too.
await mkdir(env.CLAUDE_CONFIG_DIR, { recursive: true });
await writeFile(join(env.CLAUDE_CONFIG_DIR, "settings.json"), JSON.stringify({
  hooks: { CwdChanged: [{ hooks: [{ type: "command", command: recorded(join(out, "settings-hooks.jsonl")) }] }] },
}));
seedRules(rerailHome, project);
const daemon = await RerailDaemon.start({
  version: "live-claude", workspaceRoot: project, stateFile: join(rerailHome, "daemon.json"), databasePath: defaultRerailDatabasePath(),
  port: 0, kernelSocketPath: join(sandbox, "engine.sock"),
});
env.RERAIL_ENGINE_SOCKET = daemon.kernelSocketPath;
try {
  for (const scenario of scenarios(plugin).filter(each => names.length === 0 || names.includes(each.name))) {
    await appendFile(record, `${JSON.stringify({ at: new Date().toISOString(), kind: "scenario", name: scenario.name })}\n`);
    const started = Date.now();
    const code = await runSession(scenario, profile, project, env, plugin, out);
    console.log(`${scenario.name}: exit ${code} in ${Math.round((Date.now() - started) / 1000)} s`);
    // The daemon reads what a session left behind before the next one starts.
    await delay(5_000);
  }
} finally {
  await daemon.close();
}
console.log(`results in ${sandbox}: out/hooks.jsonl, out/<scenario>.stream.jsonl, rerail/rerail.sqlite, claude/projects/`);
