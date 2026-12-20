/**
 * Rules fire in a Claude Code session: the built hook, run as Claude Code runs it on Windows
 * (`dist/harness/hook-launcher.js` starting `dist/hosts/claude/claude-hook.js`, one process per event, with the
 * session's `CLAUDE_PROJECT_DIR`), replays a session's events against a daemon of this build in this file's own Rerail
 * home. Elsewhere Claude Code starts `claude-hook.js` through a shell; the launcher, handed the node it runs on,
 * imports the hook into its own process, so the hook runs there as `node claude-hook.js` runs it.
 *
 * The repository runs the complexity pack from this checkout, so a Python function above the cyclomatic
 * ceiling breaks `complexity-cyclomatic-python`. Each session edits such a function in the session's checkout, through
 * a subagent (whose tool calls Claude Code sends under the parent's session id) and in a linked worktree outside the
 * checkout, and the test reads back what a person reads: the steer in the hook's answers up to the turn's end, the
 * session's rule count from `rerail session`, and the logged violation from `rerail support-bundle`.
 *
 * Two cases go red on causes that left a person's sessions with "rules unavailable" or edits unchecked: a session opened
 * from VS Code, which spells the drive letter `c:` (Windows), and subagents whose hooks run at once while the daemon is
 * slow to answer. The last case checks that a session's edits are still checked after its daemon restarts. One more
 * writes the file through a Bash command while another process keeps it from being read, from its first byte until the
 * session's record shows that the check at the command's result could not read it: the agent's next command is
 * steered on it. Two replace the session's checkout while the session runs, its clone removed and another clone's
 * linked worktree added at its path: the next edit there is checked with the rules of the clone now there.
 */
import { execFile, spawn, type ChildProcess } from "node:child_process";
import Database from "better-sqlite3";
import { once } from "node:events";
import { mkdir, mkdtemp, readFile, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { text } from "node:stream/consumers";
import { setTimeout as delay } from "node:timers/promises";
import { promisify } from "node:util";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { type AuditRecord, defaultRerailDatabasePath, ENTRY_POINTS, SqliteAuditReader } from "../src/engine/index.js";
import { DAEMON_STATE_FILE } from "../src/runtime/index.js";
import { removeFolder } from "../test/support/platform/remove-folder.js";
import { setUpTestRepository } from "../test/support/repository-rules.js";
import { awaitCodeRulesOpenThrough } from "./support/code-rules-open.js";

const PACKAGE_ROOT = resolve(".");
const CLI = join(PACKAGE_ROOT, "dist", "cli", "cli.js");
const HOOK = [join(PACKAGE_ROOT, "dist", "harness", "hook-launcher.js"), process.execPath, join(PACKAGE_ROOT, "dist", "hosts", "claude", "claude-hook.js")];
const RULE = "complexity-cyclomatic-python";

let root: string;
let repo: string;
let worktree: string;
let daemon: ChildProcess | undefined;
/** Where the daemon's slow engine (`SLOW_ENGINE`) listens, new at each start of the daemon. */
let slowEnginePath: string;
/** How many times this file started the daemon, which names each start's slow engine. */
let daemonStarts = 0;

const environment = (extra: NodeJS.ProcessEnv = {}): NodeJS.ProcessEnv => ({ ...process.env, BROWSER: "none", ...extra });

async function rerail(args: readonly string[], cwd = repo): Promise<string> {
  const { stdout } = await promisify(execFile)(process.execPath, [CLI, ...args], { cwd, env: environment(), windowsHide: true });
  return stdout;
}

async function git(args: readonly string[], cwd: string): Promise<void> {
  await promisify(execFile)("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@example.invalid", ...args], { cwd, windowsHide: true });
}

/** How long the daemon's slow engine (`SLOW_ENGINE`) holds each event. */
const SLOW_ENGINE_DELAY_MS = 4_000;

/**
 * An engine endpoint the daemon's own process serves beside its engine's, which holds every event
 * `SLOW_ENGINE_DELAY_MS` before passing it on to that engine with the daemon's capability: a daemon that takes that
 * long to answer each event, as one does while it walks a large checkout. The daemon loads it with `--import` before
 * its entry, so it runs in the daemon daemon.json records, and on Windows a hook sends its events there as to that
 * daemon's own pipe: Windows names that daemon as the pipe's holder. Only the daemon's main thread serves it, at the path
 * `SLOW_ENGINE_PATH` gives, which it takes out of its environment, so the workers and processes the daemon starts
 * serve nothing. A failure to pass an event on is answered 502 with its message, which the hook's failure carries; a
 * failure to listen is written to the daemon's stderr, and the hooks then fail on a pipe nothing listens on. Neither
 * ends the daemon the later cases use.
 */
const SLOW_ENGINE = `
import { readFileSync } from "node:fs";
import { createServer, request } from "node:http";
import { join } from "node:path";
import { isMainThread } from "node:worker_threads";
const path = process.env.SLOW_ENGINE_PATH;
delete process.env.SLOW_ENGINE_PATH;
if (isMainThread && path !== undefined) {
  const server = createServer((incoming, outgoing) => {
    const fail = error => outgoing.headersSent ? outgoing.destroy() : outgoing.writeHead(502, { "content-type": "text/plain" }).end(\`slow engine: \${String(error)}\`);
    const chunks = [];
    incoming.on("data", chunk => chunks.push(chunk)).on("end", () => setTimeout(() => {
      try {
        const body = Buffer.concat(chunks);
        const state = JSON.parse(readFileSync(join(process.env.RERAIL_HOME, ${JSON.stringify(DAEMON_STATE_FILE)}), "utf8"));
        const forwarded = request({
          socketPath: state.kernelSocketPath, method: "POST", path: incoming.url,
          headers: { "content-type": "application/json", "content-length": body.length, "x-rerail-access": state.accessToken ?? "" },
        }, answer => {
          outgoing.writeHead(answer.statusCode ?? 502, { "content-type": "application/json" });
          answer.pipe(outgoing);
        });
        forwarded.on("error", fail);
        forwarded.end(body);
      } catch (error) {
        fail(error);
      }
    }, ${SLOW_ENGINE_DELAY_MS}));
  });
  server.on("error", error => process.stderr.write(\`slow engine: \${String(error)}\\n\`));
  server.listen(path);
  server.unref();
}
`;

/**
 * A daemon of this build in the file's Rerail home, in the foreground, answering once its state file is written, with
 * its slow engine (`SLOW_ENGINE`) at a new `slowEnginePath`: a pipe on Windows, elsewhere a socket in the test's folder
 * with a name short enough for the 107 bytes a Linux socket path may take (`run-folder.ts`).
 */
async function startDaemon(): Promise<void> {
  const home = process.env.RERAIL_HOME!;
  daemonStarts += 1;
  slowEnginePath = process.platform === "win32" ? `\\\\.\\pipe\\rerail-slow-engine-${process.pid}-${daemonStarts}` : join(root, `slow-${daemonStarts}.sock`);
  const slowEngine = `data:text/javascript,${encodeURIComponent(SLOW_ENGINE)}`;
  const child = spawn(process.execPath, ["--import", slowEngine, join(PACKAGE_ROOT, ENTRY_POINTS.daemon), "--port", "0", "--state-file", join(home, DAEMON_STATE_FILE)], {
    env: environment({ SLOW_ENGINE_PATH: slowEnginePath }), stdio: ["ignore", "pipe", "ignore"], windowsHide: true,
  });
  daemon = child;
  await Promise.race([
    once(child.stdout!, "data"),
    once(child, "close").then(([code]) => { throw new Error(`daemon exited with code ${String(code)}`); }),
  ]);
  child.stdout!.resume();
}

/** Stops the daemon the way `rerail daemon stop` does, which lets it close itself and remove its state file. */
async function stopDaemon(): Promise<void> {
  const child = daemon;
  if (child === undefined || child.exitCode !== null) return;
  const closed = once(child, "close");
  await rerail(["daemon", "stop"]).catch(() => child.kill());
  await closed;
  daemon = undefined;
}

interface HookAnswer {
  output: { hookSpecificOutput?: { additionalContext?: string } };
  stderr: string;
}

/** One hook event, as Claude Code sends it, in its own process. */
async function hook(input: Record<string, unknown>, projectDir: string, extra: NodeJS.ProcessEnv = {}): Promise<HookAnswer> {
  const child = spawn(process.execPath, HOOK, {
    cwd: projectDir, env: environment({ CLAUDE_PROJECT_DIR: projectDir, ...extra }), stdio: ["pipe", "pipe", "pipe"], windowsHide: true,
  });
  child.stdin.end(JSON.stringify(input));
  const [stdout, stderr] = await Promise.all([text(child.stdout), text(child.stderr), once(child, "close")]);
  return { output: JSON.parse(stdout) as HookAnswer["output"], stderr };
}

const contextOf = (answer: HookAnswer): string => answer.output.hookSpecificOutput?.additionalContext ?? "";

/** A Python function at cyclomatic complexity 10, over the pack's ceiling of 6. */
function tooComplex(name: string): string {
  const branches = ["a", "b", "c", "d", "e", "f", "g"].map((flag, index) => `    if ${flag}:\n        score += ${index + 1}\n`).join("");
  return `def ${name}(a, b, c, d, e, f, g):\n    score = 0\n${branches}    if a and b:\n        score += 8\n    return score\n`;
}

/** What a session replays: its id, the folder Claude Code was opened in, and extra hook environment. */
interface Session {
  id: string;
  projectDir: string;
  env?: NodeJS.ProcessEnv;
}

/**
 * Every answer each session's hooks gave (`sessionHook`), in order, each with the agent it answered: the event's
 * `agent_id`, none for the session's own agent. A PreToolUse's answer reaches the agent as a PostToolUse's does, so a
 * later edit's PreToolUse may carry an earlier edit's steer.
 */
const sessionAnswers = new WeakMap<Session, Array<{ agent: unknown; answer: HookAnswer }>>();

/** One hook event of `session`, in its folder and with its environment unless `extra` gives another; its answer, kept. */
async function sessionHook(session: Session, input: Record<string, unknown>, extra = session.env): Promise<HookAnswer> {
  const answer = await hook(input, session.projectDir, extra);
  const answers = sessionAnswers.get(session) ?? [];
  answers.push({ agent: input.agent_id, answer });
  sessionAnswers.set(session, answers);
  return answer;
}

/**
 * `session`'s answers to the agent `first` answered, from `first` to `stop`, its turn's Stop's: all that reached that
 * agent between. For a subagent they leave out the Stop, which answers the session's own agent.
 */
function answersFrom(session: Session, first: HookAnswer, stop: HookAnswer): HookAnswer[] {
  const answers = sessionAnswers.get(session) ?? [];
  const [from, to] = [answers.findIndex(kept => kept.answer === first), answers.findIndex(kept => kept.answer === stop)];
  expect(from).toBeGreaterThanOrEqual(0);
  expect(to).toBeGreaterThanOrEqual(from);
  return answers.slice(from, to + 1).filter(kept => kept.agent === answers[from]!.agent).map(kept => kept.answer);
}

/** A Write of `file` with `content`: PreToolUse, the write, PostToolUse; the PostToolUse answer. */
async function writePyFile(session: Session, file: string, content: string, agent?: string): Promise<HookAnswer> {
  const name = basename(file, ".py");
  const subagent = agent === undefined ? {} : { agent_id: agent, agent_type: "general-purpose" };
  const tool = { tool_name: "Write", tool_use_id: `toolu_${name}`, tool_input: { file_path: file, content }, ...subagent };
  const common = { session_id: session.id, cwd: session.projectDir, ...tool };
  const pre = await sessionHook(session, { ...common, hook_event_name: "PreToolUse" });
  expect(pre.stderr).toBe("");
  await mkdir(dirname(file), { recursive: true });
  await writeFile(file, content);
  return await sessionHook(session, { ...common, hook_event_name: "PostToolUse", tool_response: { type: "create", filePath: file, content } });
}

/** A Write of `file` with a function that breaks the rule: PreToolUse, the write, PostToolUse; the PostToolUse answer. */
async function writeTooComplex(session: Session, file: string, agent?: string): Promise<HookAnswer> {
  return await writePyFile(session, file, tooComplex(basename(file, ".py")), agent);
}

/**
 * Waits for the checkout's `.rerail` session to have finished its first run of `RULE` (same pattern as
 * `integration/rerail-pack-rules.test.ts`'s `awaitRerailWarm`): a clean Python file written at `relPath` (POSIX
 * relative to `session.projectDir`) is audited once the cold run completes, avoiding false misses when a cold run
 * exceeds the 5s `OPEN_WAIT_MS` / `RULES_CHANGED_WAIT_MS` cap on a loaded runner.
 */
async function awaitRerailWarm(session: Session, relPath: string): Promise<void> {
  const file = join(session.projectDir, ...relPath.split("/"));
  const answer = await writePyFile(session, file, "x = 1\n");
  expect(answer.stderr).toBe("");
  await awaitChecked(session, file);
}

/**
 * Waits until a finished audit of `session` that ran `RULE` names `file`: the session's check of its edit ended. What
 * is left of it, the steer's placement, is no wait for a boundary's budget (`RUN_END_WAIT_MS`), which a check on a
 * loaded runner can spend whole, so the steer then misses the stop that should carry it.
 */
async function awaitChecked(session: Session, file: string): Promise<void> {
  await vi.waitFor(() => {
    const reader = new SqliteAuditReader(defaultRerailDatabasePath());
    let found: AuditRecord | undefined;
    try {
      found = reader.list({ limit: 200 }).audits.find(
        audit => audit.sessionId === session.id && audit.status !== "running" && audit.paths.some(path => basename(path) === basename(file))
          && audit.ruleProvenance.some(entry => entry.ruleId === RULE),
      );
    } finally {
      reader.close();
    }
    expect(found).toBeDefined();
  }, { timeout: 90_000, interval: 250 });
}

async function startSession(session: Session): Promise<void> {
  const common = { session_id: session.id, cwd: session.projectDir };
  const start = await sessionHook(session, { ...common, hook_event_name: "SessionStart", source: "startup" });
  // The session-start note counts the rules on: the session's rules are available.
  expect(contextOf(start)).toMatch(/Rerail is on in this repo: \d+ rules? (?:is|are) on\./u);
  await sessionHook(session, { ...common, hook_event_name: "UserPromptSubmit", prompt_id: "prompt-1", prompt: "Add the classifiers." });
  // A session's first edit waits for its code rules to open (the first index of the checkout, its rules compiled) up
  // to `RULES_OPEN_WAIT_MS`, and the slow engine in front of the daemon holds each event 4 s more. So each session
  // waits for them first, through Read calls that edit nothing and do not wait, sent to the daemon itself so the slow
  // engine does not hold the wait.
  await awaitCodeRulesOpenThrough(session.id, async probe => {
    const read = { ...common, tool_name: "Read", tool_use_id: `toolu_open_probe_${probe}`, tool_input: { file_path: join(session.projectDir, "pyproject.toml") } };
    await sessionHook(session, { ...read, hook_event_name: "PreToolUse" }, {});
    await sessionHook(session, { ...read, hook_event_name: "PostToolUse", tool_response: { type: "text" } }, {});
  });
}

/** The end of the turn of prompt `promptId`: `Stop`'s answer. */
async function endTurn(session: Session, promptId = "prompt-1"): Promise<HookAnswer> {
  const common = { session_id: session.id, cwd: session.projectDir };
  return await sessionHook(session, { ...common, hook_event_name: "Stop", prompt_id: promptId, last_assistant_message: "Done." });
}

/**
 * The end of subagent `agent`'s work, as Claude Code sends it before the session's agent goes on: `SubagentStop`'s
 * answer. A subagent's steer reaches that subagent alone, at its next call or its stop, which waits for the session's
 * edit checks as a turn's end does; the turn's `Stop` answers the session's own agent and carries none of it.
 */
async function endSubagent(session: Session, agent: string): Promise<HookAnswer> {
  const common = { session_id: session.id, cwd: session.projectDir, agent_id: agent, agent_type: "general-purpose" };
  return await sessionHook(session, { ...common, hook_event_name: "SubagentStop", stop_hook_active: false, last_assistant_message: "Done." });
}

/** The next prompt of `session`, as Claude Code sends it before the agent's next turn. */
async function nextPrompt(session: Session, promptId: string): Promise<void> {
  await sessionHook(session, { session_id: session.id, cwd: session.projectDir, hook_event_name: "UserPromptSubmit", prompt_id: promptId, prompt: "Go on." }, {});
}

/** A Bash command of the session: PreToolUse, what it does (`run`), PostToolUse; both hooks' answers. */
async function runCommand(session: Session, toolUseId: string, run: () => Promise<void>): Promise<readonly HookAnswer[]> {
  const tool = { tool_name: "Bash", tool_use_id: toolUseId, tool_input: { command: "python3 scripts/generate.py" } };
  const common = { session_id: session.id, cwd: session.projectDir, ...tool };
  const pre = await sessionHook(session, { ...common, hook_event_name: "PreToolUse" });
  expect(pre.stderr).toBe("");
  await run();
  const tool_response = { stdout: "", stderr: "", interrupted: false, isImage: false };
  return [pre, await sessionHook(session, { ...common, hook_event_name: "PostToolUse", tool_response })];
}

/**
 * Another process that writes `HOLD_TEXT` to a new file at `HOLD_PATH` and keeps it from being read, from its first
 * byte, until its input ends, saying `held` once it holds the written file and `released` once it let go. So no walk
 * can read the file before the check at the command's result, however the daemon's walks fall. On Windows it creates
 * and writes the file through one handle with no sharing, as a program that scans or copies a file may hold it:
 * libuv's UV_FS_O_EXLOCK flag, which `fs.constants` does not name; the file keeps the write's times when it closes.
 * Elsewhere no process can hold a file from reads without changing its times, which the walk reads as a later write:
 * it writes the file in a folder of its own outside the checkout (`HOLD_STAGING`), takes the search permission off that
 * folder and moves it into place, which leaves the file's times as the write set them.
 */
const HOLDER = `
import { chmodSync, closeSync, constants, mkdirSync, openSync, renameSync, statSync, writeFileSync, writeSync } from "node:fs";
import { basename, dirname, join } from "node:path";
const path = process.env.HOLD_PATH;
const folder = dirname(path);
let release;
if (process.platform === "win32") {
  mkdirSync(folder, { recursive: true });
  const fd = openSync(path, constants.O_CREAT | constants.O_EXCL | constants.O_WRONLY | 0x10000000);
  writeSync(fd, process.env.HOLD_TEXT);
  release = () => closeSync(fd);
} else {
  const staged = join(process.env.HOLD_STAGING, basename(folder));
  mkdirSync(staged, { recursive: true });
  writeFileSync(join(staged, basename(path)), process.env.HOLD_TEXT);
  const mode = statSync(staged).mode & 0o777;
  chmodSync(staged, mode & ~0o111);
  renameSync(staged, folder);
  release = () => chmodSync(folder, mode);
}
process.stdout.write("held\\n");
process.stdin.resume();
process.stdin.on("end", () => { release(); process.stdout.write("released\\n"); });
`;

/** How `HOLDER` ended once let go: its exit code and all it said. */
interface HolderEnd {
  readonly code: number | null;
  readonly said: string;
}

/**
 * Starts `HOLDER` writing `content` to `file` and returns once the file is written and nothing can read it, with what
 * lets it go: it ends the holder's input and waits for the holder to end, which gives the file back. A holder that
 * fails to start, or a file still readable, lets it go before the error is thrown.
 */
async function holdFromReads(file: string, content: string): Promise<() => Promise<HolderEnd>> {
  const child = spawn(process.execPath, ["--input-type=module", "-e", HOLDER], {
    env: environment({ HOLD_PATH: file, HOLD_TEXT: content, HOLD_STAGING: join(root, "staged") }), stdio: ["pipe", "pipe", "inherit"], windowsHide: true,
  });
  let said = "";
  child.stdout.setEncoding("utf8");
  const closed = once(child, "close");
  await new Promise<void>((held, failed) => {
    child.stdout.on("data", (chunk: string) => { said += chunk; if (said.includes("held\n")) held(); });
    void closed.then(([code]) => { failed(new Error(`the holder ended before it held ${file}, code ${String(code)}`)); }, failed);
  });
  const release = async (): Promise<HolderEnd> => {
    child.stdin.end();
    const [code] = await closed;
    return { code: code as number | null, said };
  };
  try {
    await expect(readFile(file)).rejects.toThrow();
  } catch (error) {
    await release();
    throw error;
  }
  return release;
}

/**
 * The steer reached the coding agent in one of the hook answers given, naming the rule and the file, and each hook
 * answered without an error.
 */
function expectSteeredInOne(answers: readonly HookAnswer[], file: string): void {
  for (const answer of answers) expect(answer.stderr).toBe("");
  expect(answers.map(contextOf).filter(context => context.includes(`[${RULE}]`)).join("\n")).toContain(basename(file));
}

/**
 * Each file's steer reached the agent that made its edit, at the edit's answer or a later answer of `session` to that
 * agent (`answersFrom`), up to the Stop's, which answered without an error: `answers` holds the edits' answers in the
 * order of `files`, then the Stop's. An edit's result waits at most a second for its check, and while a check runs past
 * that the results behind it answer at once, so a slow check's steer rides a later answer, a later edit's PreToolUse
 * among them. The Stop waits for every check of the turn (within `RUN_END_WAIT_MS`), so its answer is the last a
 * steer of the session's own agent needs; a subagent's steer rides that subagent's answers alone, up to its stop
 * (`endSubagent`), which a case sends before the Stop.
 */
function expectSteeredByStop(session: Session, answers: readonly HookAnswer[], files: readonly string[]): void {
  const stop = answers[answers.length - 1]!;
  expect(stop.stderr).toBe("");
  files.forEach((file, index) => expectSteeredInOne(answersFrom(session, answers[index]!, stop), file));
}

/** No steer of the rule reached the coding agent in `answers`, and each hook answered without an error. */
function expectNoSteer(answers: readonly HookAnswer[]): void {
  for (const answer of answers) {
    expect(answer.stderr).toBe("");
    expect(contextOf(answer)).not.toContain(`[${RULE}]`);
  }
}

interface SupportBundle {
  session: {
    gaps: { codeRulesPendingBoundaries: number };
    audits: Array<{ violations: Array<{ ruleId: string; path: string }>; failures: Array<{ path: string | null }> }>;
  };
}

let bundles = 0;

/** The session's record as `rerail support-bundle` writes it, each time to a file of its own. */
async function supportBundle(session: Session): Promise<SupportBundle> {
  bundles += 1;
  const bundleFile = join(root, `${session.id}-${bundles}.json`);
  await rerail(["support-bundle", "--session", session.id, "--output", bundleFile]);
  return JSON.parse(await readFile(bundleFile, "utf8")) as SupportBundle;
}

/** How many of the session's boundaries its record counts as answered before its code rules ran. */
async function codeRulesPending(session: Session): Promise<number> {
  return (await supportBundle(session)).session.gaps.codeRulesPendingBoundaries;
}

/** Waits until the session's record holds a failure to read `file`: a check of the session met the held file. */
async function expectReadFailed(session: Session, file: string): Promise<void> {
  await vi.waitFor(async () => {
    const failed = (await supportBundle(session)).session.audits.flatMap(audit => audit.failures).map(failure => basename(failure.path ?? ""));
    expect(failed).toContain(basename(file));
  }, { timeout: 60_000, interval: 250 });
}

/** `rerail session` counts the session's rules, and the support bundle logs the rule's violation in each file. */
async function expectRulesFired(session: Session, files: readonly string[]): Promise<void> {
  const status = await rerail(["session", "claude-code", session.id]);
  expect(status).not.toContain("rules unavailable");
  expect(status).toMatch(/\d+ rules? · steered \d+× in this session/u);
  const bundle = await supportBundle(session);
  const logged = bundle.session.audits.flatMap(audit => audit.violations).filter(violation => violation.ruleId === RULE).map(violation => basename(violation.path));
  expect(new Set(logged)).toEqual(new Set(files.map(file => basename(file))));
}

/** Each audit in the daemon's database that found the rule broken in `file`: the session it is of, and its mode. */
function auditsOf(file: string): unknown[] {
  const database = new Database(join(process.env.RERAIL_HOME!, "rerail.sqlite"), { readonly: true });
  try {
    return database.prepare(`SELECT audit.session_id AS session, audit.mode AS mode FROM audits audit, json_each(audit.violations_json) violation
      WHERE json_extract(violation.value, '$.ruleId') = ? AND json_extract(violation.value, '$.path') LIKE ?`).all(RULE, `%${basename(file)}`);
  } finally {
    database.close();
  }
}

beforeAll(async () => {
  root = await realpath(await mkdtemp(join(tmpdir(), "rerail-claude-rules-")));
  repo = join(root, "app");
  worktree = join(root, "lanes", "lane");
  await mkdir(join(repo, "src", "app"), { recursive: true });
  await writeFile(join(repo, "src", "app", "__init__.py"), "");
  await writeFile(join(repo, "pyproject.toml"), "[project]\nname = \"app\"\nversion = \"0.1.0\"\n");
  await git(["init", "-q", "-b", "main"], repo);
  await git(["add", "."], repo);
  await git(["commit", "-q", "-m", "base"], repo);
  await git(["worktree", "add", "-q", "-b", "lane", worktree], repo);
  await rerail(["packs", "add", join(PACKAGE_ROOT, "packs", "complexity")], root);
  setUpTestRepository(repo, { packs: ["complexity"] });
  await startDaemon();
}, 120_000);

afterAll(async () => {
  await stopDaemon();
  await removeFolder(root);
}, 60_000);

describe("the Claude Code hook against a daemon of this build", () => {
  it("steers and logs a broken rule in the session's checkout, in a subagent's edit and in a linked worktree", async () => {
    const session: Session = { id: "rules-fire-session", projectDir: repo };
    const files = [join(repo, "src", "app", "main_edit.py"), join(repo, "src", "app", "subagent_edit.py"), join(worktree, "src", "app", "worktree_edit.py")];
    await startSession(session);
    await awaitRerailWarm(session, "src/app/warm_probe.py");
    const edits = [await writeTooComplex(session, files[0]!), await writeTooComplex(session, files[1]!, "agent-1")];
    // The subagent's steer rides its stop at the latest: its check ends first (`awaitChecked`), as do the others'
    // before the turn's.
    await awaitChecked(session, files[1]!);
    await endSubagent(session, "agent-1");
    edits.push(await writeTooComplex(session, files[2]!));
    for (const file of [files[0]!, files[2]!]) await awaitChecked(session, file);
    expectSteeredByStop(session, [...edits, await endTurn(session)], files);
    await expectRulesFired(session, files);
  }, 120_000);

  // A folder with no search permission keeps no file from root, which reads it all the same.
  it.skipIf(process.platform !== "win32" && process.getuid?.() === 0)("steers and logs a Bash command's write at the next command when another program held the file through the check at its result", async () => {
    const session: Session = { id: "held-write-session", projectDir: repo };
    const file = join(repo, "src", "app", "held", "held_write.py");
    await startSession(session);
    let release = async (): Promise<HolderEnd | undefined> => undefined;
    let ended: HolderEnd | undefined;
    try {
      await runCommand(session, "toolu_held_write", async () => { release = await holdFromReads(file, tooComplex("held_write")); });
      // The state the steer below is about: the session's checks met the file only held, and recorded the failed read.
      await expectReadFailed(session, file);
    } finally {
      ended = await release();
    }
    // Checked after the holder let go, so a failure above is the one reported.
    expect(ended).toEqual({ code: 0, said: expect.stringContaining("released\n") });
    expectSteeredInOne([...await runCommand(session, "toolu_after_held_write", async () => undefined), await endTurn(session)], file);
    await expectRulesFired(session, [file]);
  }, 120_000);

  it.runIf(process.platform === "win32")("steers and logs it in a session opened from VS Code, which spells the drive letter in lower case", async () => {
    const projectDir = repo.replace(/^[A-Z]:/u, drive => drive.toLowerCase());
    const session: Session = { id: "vscode-spelling-session", projectDir };
    const files = [join(projectDir, "src", "app", "vscode_edit.py"), join(projectDir, "src", "app", "vscode_subagent_edit.py")];
    await startSession(session);
    const edits = [await writeTooComplex(session, files[0]!), await writeTooComplex(session, files[1]!, "agent-1")];
    await endSubagent(session, "agent-1");
    expectSteeredByStop(session, [...edits, await endTurn(session)], files);
    await expectRulesFired(session, files);
  }, 120_000);

  it("steers and logs it in every edit of subagents whose hooks run at once while the daemon takes seconds per event", async () => {
    // Eight subagents' hooks, each event held 4 s: hooks that waited on each other's whole round trip passed 30 s.
    const session: Session = { id: "parallel-subagents-session", projectDir: repo, env: { RERAIL_ENGINE_SOCKET: slowEnginePath } };
    const files = Array.from({ length: 8 }, (_, agent) => join(repo, "src", "app", `parallel_edit_${agent}.py`));
    await startSession(session);
    const edits = await Promise.all(files.map(async (file, agent) => {
      const edit = await writeTooComplex(session, file, `agent-${agent}`);
      await endSubagent(session, `agent-${agent}`);
      return edit;
    }));
    // The eight edits reach the daemon in any order, and each file's steer rides an answer of its own subagent, up to
    // that subagent's stop (`expectSteeredByStop`).
    expectSteeredByStop(session, [...edits, await endTurn(session)], files);
    await expectRulesFired(session, files);
  }, 180_000);

  // #535: the session that wrote it from the shell, its command running in the worktree, was never steered on it.
  // #534: every other session open recorded it in its own history. Decision 0801: a write no call that ran there claims
  // is no agent's change, gets no audit, and reaches the history through the scan at the session's end.
  it("steers a shell write in a linked worktree on the session whose command ran there, and audits none aimed there from elsewhere", async () => {
    const writer: Session = { id: "worktree-shell-writer", projectDir: repo };
    const reader: Session = { id: "worktree-shell-reader", projectDir: repo };
    await startSession(writer);
    await startSession(reader);
    const ranThere = join(worktree, "src", "app", "shell_there.py");
    const aimedThere = join(worktree, "src", "app", "shell_aimed.py");
    let call = 0;
    /** A Bash call of `session` whose command runs in `cwd` and writes `file`, if any; what its two answers told the agent. */
    const bash = async (session: Session, cwd: string, file?: string): Promise<string> => {
      const common = { session_id: session.id, cwd, tool_name: "Bash", tool_use_id: `toolu_bash_${call += 1}`, tool_input: { command: "./write.sh" } };
      const pre = await hook({ ...common, hook_event_name: "PreToolUse" }, session.projectDir);
      if (file !== undefined) await writeFile(file, tooComplex(basename(file, ".py")));
      const post = await hook({ ...common, hook_event_name: "PostToolUse", tool_response: { stdout: "", stderr: "" } }, session.projectDir);
      return `${contextOf(pre)}${contextOf(post)}`;
    };
    // The walk of the other worktrees runs behind the command, so the steer comes with a later answer of the session.
    const steerOf = async (session: Session, cwd: string, first: string): Promise<string> => {
      let told = first;
      for (let tries = 0; !told.includes(`[${RULE}]`) && tries < 20; tries += 1) {
        await delay(500);
        told = await bash(session, cwd);
      }
      return told;
    };

    expect(await steerOf(writer, worktree, await bash(writer, worktree, ranThere))).toContain(basename(ranThere));
    expect(await steerOf(writer, repo, await bash(writer, repo, aimedThere))).not.toContain(basename(aimedThere));
    await bash(reader, repo);
    await endTurn(writer);
    await endTurn(reader);
    // Once the walks have settled: the writer's history holds what it wrote there, and no one's the write aimed there
    // from the main checkout.
    await delay(6_000);
    expect(auditsOf(ranThere)).toEqual([expect.objectContaining({ session: writer.id, mode: "steer" })]);
    expect(auditsOf(aimedThere)).toEqual([]);
  }, 180_000);

  // Two sessions in one checkout whose calls overlap (#1028): the Write names its file, so the session whose command
  // ran as it was made does not take it.
  it("steers an edit tool's write only on the session that made it, though another session's command ran as it was written", async () => {
    const writer: Session = { id: "named-write-writer", projectDir: repo };
    const commander: Session = { id: "named-write-commander", projectDir: repo };
    await startSession(writer);
    await startSession(commander);
    const file = join(repo, "src", "app", "named_write.py");
    const command = { session_id: commander.id, cwd: repo, tool_name: "Bash", tool_use_id: "toolu_named_long", tool_input: { command: "sleep 2" } };
    const told: string[] = [];
    told.push(contextOf(await hook({ ...command, hook_event_name: "PreToolUse" }, repo)));
    const written = await writeTooComplex(writer, file);
    told.push(contextOf(await hook({ ...command, hook_event_name: "PostToolUse", tool_response: { stdout: "", stderr: "" } }, repo)));
    told.push(contextOf(await endTurn(commander)));
    // A slow check's steer rides a later answer of the writer, up to its Stop's (#1336).
    expectSteeredByStop(writer, [written, await endTurn(writer)], [file]);
    expect(told.join("\n")).not.toContain(`[${RULE}]`);
    expect(auditsOf(file)).toEqual([expect.objectContaining({ session: writer.id, mode: "steer" })]);
  }, 120_000);

  // The walk of the other worktrees runs behind the turn's end, which does not wait for it: the last write of a turn
  // there is told at the session's next answer, the next turn's first tool call.
  it("steers a shell write in a linked worktree made just before the turn ends, at the session's next tool call", async () => {
    const writer: Session = { id: "worktree-last-write", projectDir: repo };
    await startSession(writer);
    const file = join(worktree, "src", "app", "last_write.py");
    const write = { session_id: writer.id, cwd: worktree, tool_name: "Bash", tool_use_id: "toolu_last_1", tool_input: { command: "./write.sh" } };
    const told: string[] = [];
    told.push(contextOf(await hook({ ...write, hook_event_name: "PreToolUse" }, repo)));
    await writeFile(file, tooComplex("last_write"));
    told.push(contextOf(await hook({ ...write, hook_event_name: "PostToolUse", tool_response: { stdout: "", stderr: "" } }, repo)));
    told.push(contextOf(await endTurn(writer)));
    // The walk that reads the write starts once the walk before it is `WORKTREE_WALK_GAP_MS` (5 s) past, and its read and
    // check of the write take seconds more on a slow runner. The steer is queued as that check's audit is recorded, so
    // the next turn comes once it is.
    await vi.waitFor(() => expect(auditsOf(file)).toEqual([expect.objectContaining({ session: writer.id, mode: "steer" })]), { timeout: 60_000, interval: 250 });
    await hook({ session_id: writer.id, cwd: worktree, hook_event_name: "UserPromptSubmit", prompt_id: "prompt-2", prompt: "Next." }, repo);
    const next = { session_id: writer.id, cwd: worktree, tool_name: "Bash", tool_use_id: "toolu_last_2", tool_input: { command: "ls" } };
    told.push(contextOf(await hook({ ...next, hook_event_name: "PreToolUse" }, repo)));
    expect(told.join("\n")).toContain(`last_write.py:1:1`);
    expect(told.join("\n")).toContain(`[${RULE}]`);
  }, 120_000);

  describe("in a checkout replaced at its path while the session runs", () => {
    /**
     * Two clones in a folder of their own, `app` and `other`, each with one commit and set up with `appRules` and
     * `otherRules`; the session starts in `app`, whose clone is then removed and `other`'s linked worktree added there,
     * as `git worktree add` into a reused folder leaves it.
     */
    async function twoClones(name: string, appRules: Parameters<typeof setUpTestRepository>[1], otherRules: Parameters<typeof setUpTestRepository>[1]) {
      const app = join(root, name, "app");
      const other = join(root, name, "other");
      for (const [clone, packageName] of [[app, "a"], [other, "b"]] as const) {
        await mkdir(join(clone, "src", packageName), { recursive: true });
        await writeFile(join(clone, "src", packageName, "__init__.py"), "");
        await writeFile(join(clone, "pyproject.toml"), `[project]\nname = "${packageName}"\nversion = "0.1.0"\n`);
        await git(["init", "-q", "-b", "main"], clone);
        await git(["add", "."], clone);
        await git(["commit", "-q", "-m", "base"], clone);
      }
      setUpTestRepository(app, appRules);
      setUpTestRepository(other, otherRules);
      const replace = async (): Promise<void> => {
        await removeFolder(app);
        await git(["worktree", "add", "-q", "-b", "side", app], other);
      };
      return { app, replace };
    }

    // Each turn ends with its Stop, as Claude Code sends it before the next prompt, so what each edit is steered on, or
    // not, is read up to its turn's Stop (`expectSteeredByStop`).
    it("checks the next edit with no rule of the removed clone's when the clone there has none", async () => {
      const { app, replace } = await twoClones("replaced-by-none", { packs: ["complexity"] }, {});
      const session: Session = { id: "replaced-by-none-session", projectDir: app };
      await startSession(session);
      await awaitRerailWarm(session, "src/a/warm_probe.py");
      const before = join(app, "src", "a", "before_replace.py");
      expectSteeredByStop(session, [await writeTooComplex(session, before), await endTurn(session)], [before]);

      await replace();
      await nextPrompt(session, "prompt-2");
      expectNoSteer([await writeTooComplex(session, join(app, "src", "b", "after_replace.py")), await endTurn(session, "prompt-2")]);
    }, 120_000);

    it("checks the next edit with the rules of the clone there, which the removed clone did not have", async () => {
      const { app, replace } = await twoClones("replaced-by-rules", {}, { packs: ["complexity"] });
      const session: Session = { id: "replaced-by-rules-session", projectDir: app };
      await startSession(session);
      expectNoSteer([await writeTooComplex(session, join(app, "src", "a", "before_replace.py")), await endTurn(session)]);

      await replace();
      await nextPrompt(session, "prompt-2");
      await awaitRerailWarm(session, "src/b/warm_probe.py");
      const after = join(app, "src", "b", "after_replace.py");
      expectSteeredByStop(session, [await writeTooComplex(session, after), await endTurn(session, "prompt-2")], [after]);
    }, 120_000);
  });

  it("steers and logs it after the daemon restarts mid-session", async () => {
    const session: Session = { id: "daemon-restart-session", projectDir: repo };
    const files = [join(repo, "src", "app", "before_restart.py"), join(repo, "src", "app", "after_restart.py")];
    await startSession(session);
    expectSteeredByStop(session, [await writeTooComplex(session, files[0]!), await endTurn(session)], [files[0]!]);
    await nextPrompt(session, "prompt-2");
    await stopDaemon();
    await startDaemon();
    // The edit's own PreToolUse reopens the session on the new daemon. Its call waits for the session's rules to open
    // (`REOPENED_RULES_WAIT_MS`), so the edit is checked at its own result, as before the restart: the session's record
    // counts none of its boundaries as answered before the rules ran.
    const pending = await codeRulesPending(session);
    const after = await writeTooComplex(session, files[1]!, "agent-1");
    expect(await codeRulesPending(session)).toBe(pending);
    await endSubagent(session, "agent-1");
    expectSteeredByStop(session, [after, await endTurn(session, "prompt-2")], [files[1]!]);
    await expectRulesFired(session, files);
  }, 120_000);
});
