/**
 * Rules written in `.rerail` fire in a Claude Code session and in `rerail scan`: the built hook replays a session's
 * events against a daemon of this build in this file's own Rerail home, as `claude-hook-rules.test.ts` does. The
 * repository runs the fixture pack `rr-sample` from this checkout, with `rr-sample-print-call` set to Log and
 * `rr-sample-assert` turned off in `app/off/`, beside the complexity pack as it ships. A small JavaScript package runs
 * the node pack, and a small Django application the Django pack, as they ship.
 *
 * A `.rerail` rule is checked at the edit (decision 0727): the checkout's engine session made its first run of the
 * rules as they opened, and its run after the edit reads again only what the edit changed, so the edit's turn carries
 * the steer: for a one-file rule, for rules that read other files, and for a finding the edit caused in a file it did
 * not write. The hook's answer to the edit carries it when the check ends within the second that answer waits for it;
 * a check that runs longer, as on a loaded machine, steers in a later answer, at the latest the turn's Stop, which waits
 * for the turn's checks. The Django pack's checks take longer than a hook waits, so its steers may come a step later.
 * Each check is an audit of its own. Where the session is lost, the edits wait for a run over the whole checkout, as
 * before.
 */
import { execFile, spawn, type ChildProcess } from "node:child_process";
import { once } from "node:events";
import { cp, mkdir, mkdtemp, readFile, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve, win32 } from "node:path";
import { text } from "node:stream/consumers";
import { promisify } from "node:util";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import {
  type AuditRecord,
  defaultRerailDatabasePath,
  ENTRY_POINTS,
  openRerailDatabase,
  setRuleSetting,
  SqliteAuditReader,
} from "../src/engine/index.js";
import { DAEMON_STATE_FILE } from "../src/runtime/index.js";
import { fixturesPath } from "../test/support/oracles.js";
import { removeFolder } from "../test/support/platform/remove-folder.js";
import { readProcessList } from "../test/support/processes/process-list.js";
import { setUpTestRepository } from "../test/support/repository-rules.js";
import { awaitCodeRulesOpenThrough } from "./support/code-rules-open.js";

const PACKAGE_ROOT = resolve(".");
const CLI = join(PACKAGE_ROOT, "dist", "cli", "cli.js");
const HOOK = [join(PACKAGE_ROOT, "dist", "harness", "hook-launcher.js"), process.execPath, join(PACKAGE_ROOT, "dist", "hosts", "claude", "claude-hook.js")];
const COMPLEXITY_RULE = "complexity-cyclomatic-python";
let djangoRepo: string;
let webRepo: string;

let root: string;
let repo: string;
let daemon: ChildProcess | undefined;

const environment = (extra: NodeJS.ProcessEnv = {}): NodeJS.ProcessEnv => ({ ...process.env, BROWSER: "none", ...extra });

async function rerail(args: readonly string[], extra: NodeJS.ProcessEnv = {}): Promise<string> {
  const { stdout } = await promisify(execFile)(process.execPath, [CLI, ...args], { cwd: repo, env: environment(extra), windowsHide: true });
  return stdout;
}

async function git(args: readonly string[], checkout: string): Promise<void> {
  await promisify(execFile)("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@example.invalid", ...args], { cwd: checkout, windowsHide: true });
}

/**
 * A daemon of this build in the file's Rerail home, with `extra` in its environment, answering once its state file is
 * written. Its quiet period is longer than any test, so each `.rerail` run starts at a turn's end with all the turn's
 * writes.
 */
async function startDaemon(extra: NodeJS.ProcessEnv = {}): Promise<void> {
  const home = process.env.RERAIL_HOME!;
  const child = spawn(process.execPath, [join(PACKAGE_ROOT, ENTRY_POINTS.daemon), "--port", "0", "--state-file", join(home, DAEMON_STATE_FILE)], {
    env: environment({ RERAIL_RR_QUIET_MS: "3600000", ...extra }), stdio: ["ignore", "pipe", "ignore"], windowsHide: true,
  });
  daemon = child;
  await Promise.race([
    once(child.stdout!, "data"),
    once(child, "close").then(([code]) => { throw new Error(`daemon exited with code ${String(code)}`); }),
  ]);
  child.stdout!.resume();
}

async function stopDaemon(): Promise<void> {
  const child = daemon;
  if (child === undefined || child.exitCode !== null) return;
  const closed = once(child, "close");
  await rerail(["daemon", "stop"]).catch(() => child.kill());
  await closed;
  daemon = undefined;
}

interface HookAnswer {
  output: { hookSpecificOutput?: { additionalContext?: string }; systemMessage?: string };
  stderr: string;
}

async function hook(input: Record<string, unknown>, checkout = repo): Promise<HookAnswer> {
  const child = spawn(process.execPath, HOOK, {
    cwd: checkout, env: environment({ CLAUDE_PROJECT_DIR: checkout }), stdio: ["pipe", "pipe", "pipe"], windowsHide: true,
  });
  child.stdin.end(JSON.stringify(input));
  const [stdout, stderr] = await Promise.all([text(child.stdout), text(child.stderr), once(child, "close")]);
  return { output: JSON.parse(stdout) as HookAnswer["output"], stderr };
}

const contextOf = (answer: HookAnswer): string => answer.output.hookSpecificOutput?.additionalContext ?? "";

/** A session of Claude Code in `checkout`; `known` is a file of it the session reads while it waits for its rules. */
class Session {
  readonly id: string;
  readonly #checkout: string;
  readonly #known: string;
  /** Every answer the session's hooks gave, in order: a PreToolUse's reaches the agent as a PostToolUse's does. */
  readonly #answers: HookAnswer[] = [];
  #prompt = 0;
  #tool = 0;

  constructor(id: string, checkout = repo, known = join("app", "legacy.py")) {
    this.id = id;
    this.#checkout = checkout;
    this.#known = known;
  }

  async #hook(input: Record<string, unknown>): Promise<HookAnswer> {
    const answer = await hook(input, this.#checkout);
    this.#answers.push(answer);
    return answer;
  }

  /** The session's answers from `answer`, one of them, to its latest: all that reached the agent since. */
  answersFrom(answer: HookAnswer): HookAnswer[] {
    const from = this.#answers.indexOf(answer);
    expect(from).toBeGreaterThanOrEqual(0);
    return this.#answers.slice(from);
  }

  async start(): Promise<void> {
    await this.#hook({ session_id: this.id, cwd: this.#checkout, hook_event_name: "SessionStart", source: "startup" });
    await this.prompt();
  }

  async prompt(): Promise<void> {
    this.#prompt += 1;
    await this.#hook({ session_id: this.id, cwd: this.#checkout, hook_event_name: "UserPromptSubmit", prompt_id: `prompt-${this.#prompt}`, prompt: "Go on." });
  }

  /** A Write of `content` to `path` (relative to the checkout): PreToolUse, the write, PostToolUse; the PostToolUse answer. */
  async write(path: string, content: string): Promise<HookAnswer> {
    const file = join(this.#checkout, path);
    const tool = { session_id: this.id, cwd: this.#checkout, tool_name: "Write", tool_use_id: `toolu_${this.id}_${(this.#tool += 1)}`, tool_input: { file_path: file, content } };
    expect((await this.#hook({ ...tool, hook_event_name: "PreToolUse" })).stderr).toBe("");
    await mkdir(dirname(file), { recursive: true });
    await writeFile(file, content);
    return await this.#hook({ ...tool, hook_event_name: "PostToolUse", tool_response: { type: "create", filePath: file, content } });
  }

  /**
   * Waits for the session's code rules, through Read calls that edit nothing. A session's first start answers its tool
   * calls without code rules while they open (the first index of the checkout, its rules compiled, the `.rerail`
   * session's first run), and the first pass after checks what was edited meanwhile; only an edit made once they run
   * is steered at its own result.
   */
  async awaitCodeRules(): Promise<void> {
    await awaitCodeRulesOpenThrough(this.id, async () => {
      const tool = { session_id: this.id, cwd: this.#checkout, tool_name: "Read", tool_use_id: `toolu_${this.id}_${(this.#tool += 1)}`, tool_input: { file_path: join(this.#checkout, this.#known) } };
      await this.#hook({ ...tool, hook_event_name: "PreToolUse" });
      await this.#hook({ ...tool, hook_event_name: "PostToolUse", tool_response: { type: "text" } });
    });
  }

  /** A Read of the session's known file, the session's next step: what both its hooks' answers told the agent. */
  async read(): Promise<string> {
    const tool = { session_id: this.id, cwd: this.#checkout, tool_name: "Read", tool_use_id: `toolu_${this.id}_${(this.#tool += 1)}`, tool_input: { file_path: join(this.#checkout, this.#known) } };
    const pre = await this.#hook({ ...tool, hook_event_name: "PreToolUse" });
    const post = await this.#hook({ ...tool, hook_event_name: "PostToolUse", tool_response: { type: "text" } });
    return `${contextOf(pre)}${contextOf(post)}`;
  }

  /** The turn's end: `Stop`'s answer. */
  async endTurn(): Promise<HookAnswer> {
    return await this.#hook({ session_id: this.id, cwd: this.#checkout, hook_event_name: "Stop", prompt_id: `prompt-${this.#prompt}`, last_assistant_message: "Done." });
  }
}

/**
 * Every audit recorded, newest first. The reader is closed after each read: on Windows a database this process still
 * holds open cannot be deleted, so the Rerail home's removal after the file would fail with EBUSY.
 */
function audits(): AuditRecord[] {
  const reader = new SqliteAuditReader(defaultRerailDatabasePath());
  try {
    return reader.list({ limit: 200 }).audits;
  } finally {
    reader.close();
  }
}

/**
 * Waits for the finished audit of a `.rerail` check or run (one that carried `rule`) over `path`; with `sessionId`, one
 * of that session's, so an earlier test's audit of the same file is not taken for it.
 */
async function rerailAuditOf(path: string, rule = "rr-sample-assert", sessionId?: string): Promise<AuditRecord> {
  let found: AuditRecord | undefined;
  await vi.waitFor(() => {
    found = audits().find(audit => audit.paths.includes(path) && audit.status !== "running"
      && audit.ruleProvenance.some(entry => entry.ruleId === rule) && (sessionId === undefined || audit.sessionId === sessionId));
    expect(found).toBeDefined();
  }, { timeout: 120_000, interval: 250 });
  return found!;
}

/**
 * One of `answers`, an edit's answer and the session's later ones up to its turn's Stop's, steered on `rule`, naming
 * `file`, and each hook answered without an error. An edit's result waits at most a second for its check, and while a
 * check runs past that the results behind it answer at once, so a slow check's steer rides a later answer, a later
 * edit's PreToolUse among them. The Stop waits for every check of the turn (within `RUN_END_WAIT_MS`), so its
 * answer is the last a steer needs.
 */
function expectSteeredByStop(answers: readonly HookAnswer[], rule: string, file: string): void {
  for (const answer of answers) expect(answer.stderr).toBe("");
  expect(answers.map(contextOf).filter(context => context.includes(`[${rule}]`)).join("\n")).toContain(file);
}

/**
 * What reached the agent from `answer`, an edit's, until a steer named `rule`: the answer itself, else the session's
 * next steps (Reads) until one carries it.
 */
async function steeredBy(session: Session, answer: HookAnswer, rule: string): Promise<string> {
  expect(answer.stderr).toBe("");
  let told = contextOf(answer);
  await vi.waitFor(async () => {
    if (!told.includes(`[${rule}]`)) told += await session.read();
    expect(told).toContain(`[${rule}]`);
  }, { timeout: 60_000, interval: 250 });
  return told;
}

/**
 * Waits for the checkout's `.rerail` session to have made its first run of `rule` and the rest: a write of `text`, a
 * file that breaks no rule, at `path` is checked by the run after that one and recorded then. The rules open after at
 * most a few seconds of the first run, so on a slow machine an edit made at once would wait behind it and steer late.
 */
async function awaitRerailWarm(session: Session, path: string, text: string, rule: string): Promise<void> {
  await session.write(path, text);
  await rerailAuditOf(path, rule);
}

/** The `.rerail` runner's children of the daemon still running, by their command lines. */
async function runnerChildren(): Promise<string[]> {
  const parent = daemon!.pid!;
  return (process.platform === "win32" ? await windowsChildren(parent) : await posixChildren(parent)).filter(line => line.includes("rr-child"));
}

async function posixChildren(parent: number): Promise<string[]> {
  const stdout = await readProcessList("ps", ["-A", "-o", "ppid=,command="]);
  return stdout.split("\n").filter(line => line.trim().startsWith(`${parent} `));
}

/**
 * Windows has no `ps` of its own, and Git Bash's answers `unknown option -- A`: Windows PowerShell reads the process
 * table through CIM there, its cmdlet named with its module, so PowerShell loads that one module by its name and reads
 * no other installed module first.
 */
async function windowsChildren(parent: number): Promise<string[]> {
  const powershell = win32.join(process.env.SystemRoot ?? String.raw`C:\Windows`, "System32", "WindowsPowerShell", "v1.0", "powershell.exe");
  const { stdout } = await promisify(execFile)(powershell, [
    "-NoLogo", "-NoProfile", "-NonInteractive", "-Command",
    `(CimCmdlets\\Get-CimInstance -ClassName Win32_Process -Filter 'ParentProcessId=${parent}').CommandLine`,
  ], { windowsHide: true });
  return stdout.split(/\r?\n/u).filter(line => line.trim() !== "");
}

const VIEWS = "def view(user):\n    assert user.is_admin\n    return user\n";
const REPORT = "from app.legacy import old_total\n\n\ndef report(items):\n    return old_total(items)\n";
const MAIN = "print(\"starting\")\n";
const OFF = "assert True\n";
const LEGACY = "@deprecated\ndef old_total(items):\n    return sum(items)\n\n\ndef new_total(items):\n    return sum(items)\n";
/** `LEGACY` with `new_total` marked deprecated too: `app/summary.py`, which calls it, breaks `rr-sample-deprecated-call`. */
const LEGACY_NEXT = LEGACY.replace("\n\n\ndef new_total", "\n\n\n@deprecated\ndef new_total");
const SUMMARY = "from app.legacy import new_total\n\n\ndef summary(items):\n    return new_total(items)\n";
/** A Python function at cyclomatic complexity 10, over the complexity pack's ceiling, with an assert in it. */
const TOO_COMPLEX = `def classify(a, b, c, d, e, f, g):\n    score = 0\n${["a", "b", "c", "d", "e", "f", "g"].map((flag, index) => `    if ${flag}:\n        score += ${index + 1}\n`).join("")}    assert score >= 0\n    if a and b:\n        score += 8\n    return score\n`;

/**
 * The Django pack's rule whose model is resolved across files: a row's related object loaded only to read the key the
 * row holds, where the row's model, in another file, declares the field a foreign key.
 */
const DJANGO_RULE = "django-practice-fk-id-not-relation";
const MODELS = "from django.db import models\n\n\nclass Author(models.Model):\n    name = models.CharField(max_length=80)\n\n\nclass Article(models.Model):\n    title = models.CharField(max_length=100)\n    author = models.CharField(max_length=80)\n";
/** `MODELS` with `author` a foreign key: `shop/views.py`, which reads its key through the related row, breaks `DJANGO_RULE`. */
const MODELS_NEXT = MODELS.replace("author = models.CharField(max_length=80)", "author = models.ForeignKey(Author, on_delete=models.CASCADE)");
const SHOP_VIEWS = "from shop.models import Article\n\n\ndef view(request, pk):\n    article = Article.objects.get(pk=pk)\n    return article.author.id\n";
const LIKES = "from shop.models import Article\n\n\ndef author_key(request, pk):\n    article = Article.objects.get(pk=pk)\n    return article.author.pk\n";

/** The node pack's rule that resolves an import as Node does, against the files of the checkout. */
const IMPORT_RULE = "n-no-missing-import";
const WEB_PACKAGE = "{\n  \"name\": \"web\",\n  \"version\": \"1.0.0\",\n  \"type\": \"module\"\n}\n";
const WEB_MATH = "export function add(a, b) {\n  return a + b;\n}\n";
const WEB_MAIN = "import { add } from \"./math.js\";\n\nexport const total = add(1, 2);\n";
const WEB_APP = "import { sum } from \"./sum.js\";\n\nexport const total = sum(1, 2);\n";

/** A repository at `checkout` holding `files` (relative path, content), in one commit. */
async function repository(checkout: string, files: Record<string, string>): Promise<void> {
  for (const [path, content] of Object.entries(files)) {
    await mkdir(dirname(join(checkout, path)), { recursive: true });
    await writeFile(join(checkout, path), content);
  }
  for (const args of [["init", "-q", "-b", "main"], ["add", "."], ["commit", "-q", "-m", "base"]]) await git(args, checkout);
}

/**
 * A copy at `folder` of this checkout's Django pack, its rules as they ship, for this build's core: the pack names the
 * core release it ships with as the oldest it runs on, which this build, numbered as the last release, is not yet.
 */
async function djangoPack(folder: string): Promise<string> {
  await cp(join(PACKAGE_ROOT, "packs", "django"), folder, { recursive: true });
  const corePackage = JSON.parse(await readFile(join(PACKAGE_ROOT, "package.json"), "utf8")) as { version: string };
  const core = corePackage.version;
  const manifest = join(folder, "package.json");
  const packageJson = JSON.parse(await readFile(manifest, "utf8")) as { peerDependencies: Record<string, string> };
  await writeFile(manifest, JSON.stringify({ ...packageJson, peerDependencies: { ...packageJson.peerDependencies, "@neralabs/rerail": `>=${core}-0` } }, null, 2));
  return folder;
}

beforeAll(async () => {
  root = await realpath(await mkdtemp(join(tmpdir(), "rerail-rr-rules-")));
  repo = join(root, "app-repo");
  djangoRepo = join(root, "django-repo");
  webRepo = join(root, "web-repo");
  await repository(repo, { "app/__init__.py": "", "app/legacy.py": LEGACY, "app/summary.py": SUMMARY });
  await repository(djangoRepo, { "shop/__init__.py": "", "shop/models.py": MODELS, "shop/views.py": SHOP_VIEWS });
  await repository(webRepo, { "package.json": WEB_PACKAGE, "src/math.js": WEB_MATH });
  await rerail(["packs", "add", fixturesPath("packs", "rr-sample")]);
  for (const folder of [join(PACKAGE_ROOT, "packs", "complexity"), join(PACKAGE_ROOT, "packs", "node"), await djangoPack(join(root, "django-pack"))]) {
    await rerail(["packs", "add", folder]);
  }
  const repositoryKey = setUpTestRepository(repo, { packs: ["rr-sample", "complexity"] });
  setUpTestRepository(djangoRepo, { packs: ["django"] });
  setUpTestRepository(webRepo, { packs: ["node"] });
  const database = openRerailDatabase(defaultRerailDatabasePath());
  try {
    const owner = { kind: "repository" as const, repositoryKey };
    setRuleSetting(database, { owner, folder: "", targetKind: "rule", targetId: "rr-sample-print-call", on: null, mode: "log" });
    setRuleSetting(database, { owner, folder: "app/off", targetKind: "rule", targetId: "rr-sample-assert", on: false, mode: null });
  } finally {
    database.$client.close();
  }
  await startDaemon();
}, 180_000);

afterAll(async () => {
  await stopDaemon();
  await removeFolder(root);
}, 60_000);

describe("rules written in .rerail, against a daemon of this build", () => {
  it("steers each edit by its turn's end on a one-file rule, a rule that reads another file and a finding the edit caused in another file, records a Log rule's finding without steering it, and keeps each span", async () => {
    const session = new Session("rr-rules-session");
    await session.start();
    await session.awaitCodeRules();
    await awaitRerailWarm(session, "app/probe.py", "x = 1\n", "rr-sample-assert");
    const views = await session.write("app/views.py", VIEWS);
    // `old_total`'s decorator is in `app/legacy.py`.
    const report = await session.write("app/report.py", REPORT);
    const main = await session.write("app/main.py", MAIN);
    expect(main.stderr).toBe("");
    expect(contextOf(main)).not.toContain("[rr-sample-print-call]");
    // Marking `new_total` deprecated breaks the rule in `app/summary.py`, which the edit did not write.
    const legacy = await session.write("app/legacy.py", LEGACY_NEXT);
    const slow = await session.write("app/slow.py", TOO_COMPLEX);
    await session.endTurn();
    // Each edit's steer is read in its own answer and the session's later ones, up to the Stop's (`expectSteeredByStop`).
    expectSteeredByStop(session.answersFrom(views), "rr-sample-assert", "views.py");
    expectSteeredByStop(session.answersFrom(report), "rr-sample-deprecated-call", "report.py");
    expectSteeredByStop(session.answersFrom(legacy), "rr-sample-deprecated-call", "summary.py");
    expectSteeredByStop(session.answersFrom(slow), COMPLEXITY_RULE, "slow.py");
    const found = async (path: string, rule = "rr-sample-assert") =>
      (await rerailAuditOf(path, rule)).violations.map(({ ruleId, path: at, mode, span }) => ({ ruleId, path: at, mode, line: span?.startLine }));
    expect(await found("app/views.py", "rr-sample-assert")).toEqual([{ ruleId: "rr-sample-assert", path: "app/views.py", mode: "steer", line: 1 }]);
    expect(await found("app/report.py", "rr-sample-deprecated-call")).toEqual([{ ruleId: "rr-sample-deprecated-call", path: "app/report.py", mode: "steer", line: 4 }]);
    expect(await found("app/main.py", "rr-sample-print-call")).toEqual([{ ruleId: "rr-sample-print-call", path: "app/main.py", mode: "log", line: 0 }]);
    expect(await found("app/legacy.py", "rr-sample-deprecated-call")).toEqual([{ ruleId: "rr-sample-deprecated-call", path: "app/summary.py", mode: "steer", line: 4 }]);
    expect((await rerailAuditOf("app/views.py")).status).toBe("completed");
    // The person's line names each rule by the title its pack.json gives it, in the answer its steer rode.
    const lines = session.answersFrom(views).map(answer => answer.output.systemMessage ?? "").join("\n");
    expect(lines).toContain("No assert statements");
    expect(lines).toContain("No calls to deprecated functions");
  }, 240_000);

  it("steers a shipped rule that resolves an import against the checkout's other files by the edit's turn's end", async () => {
    const session = new Session("rr-node-session", webRepo, join("src", "math.js"));
    await session.start();
    await session.awaitCodeRules();
    await awaitRerailWarm(session, "src/probe.js", "export const x = 1;\n", IMPORT_RULE);
    // `src/math.js` is a file of the checkout, `src/sum.js` none.
    expect(contextOf(await session.write("src/main.js", WEB_MAIN))).not.toContain(`[${IMPORT_RULE}]`);
    const app = await session.write("src/app.js", WEB_APP);
    await session.endTurn();
    expectSteeredByStop(session.answersFrom(app), IMPORT_RULE, "app.js");
  }, 240_000);

  it("does not report a rule turned off where the file was written", async () => {
    const session = new Session("rr-rule-off-session");
    await session.start();
    await session.awaitCodeRules();
    const answer = await session.write("app/off/check.py", OFF);
    expect(contextOf(answer)).not.toContain("[rr-sample-assert]");
    const audit = await rerailAuditOf("app/off/check.py", "rr-sample-print-call");
    expect(audit.ruleProvenance.map(entry => entry.ruleId)).not.toContain("rr-sample-assert");
    expect(audit.violations).toEqual([]);
  }, 240_000);

  it("checks a shipped rule that resolves a model across files at each edit, in the file it wrote and in a file whose model the edit changed", async () => {
    const session = new Session("rr-django-session", djangoRepo, join("shop", "models.py"));
    await session.start();
    await session.awaitCodeRules();
    await awaitRerailWarm(session, "shop/probe.py", "x = 1\n", DJANGO_RULE);
    // `Article.author` is a text field: its `.id` loads nothing, so it breaks no rule.
    await session.write("shop/drafts.py", SHOP_VIEWS.replace("def view", "def draft"));
    expect((await rerailAuditOf("shop/drafts.py", DJANGO_RULE)).violations).toEqual([]);
    // The Django pack's typing phases run again at each check: about 1.3 s here on 2 threads, past a hook's 1 s
    // (decision 0727, Gaps), so its steer reaches the agent in the edit's answer or at the session's next step.
    // A foreign key now: the view that reads its key through the related row, in a file the edit did not write, breaks
    // the rule.
    expect(await steeredBy(session, await session.write("shop/models.py", MODELS_NEXT), DJANGO_RULE)).toContain("views.py");
    expect((await rerailAuditOf("shop/models.py", DJANGO_RULE)).violations.map(({ path }) => path)).toContain("shop/views.py");
    // And a view written now, whose model is in another file.
    expect(await steeredBy(session, await session.write("shop/likes.py", LIKES), DJANGO_RULE)).toContain("likes.py");
    expect((await rerailAuditOf("shop/likes.py", DJANGO_RULE)).violations.map(({ ruleId, path, span }) => ({ ruleId, path, line: span?.startLine })))
      .toEqual([{ ruleId: DJANGO_RULE, path: "shop/likes.py", line: 5 }]);
  }, 240_000);

  it("records a session and a run killed past their deadline as their rules' coverage gaps, and leaves no runner", async () => {
    await stopDaemon();
    await startDaemon({ RERAIL_RR_DEADLINE_MS: "1" });
    try {
      const session = new Session("rr-deadline-session");
      await session.start();
      // The checkout's session is lost at its first run: the edit waits for a run over the whole checkout, at the
      // turn's end, which is killed past its deadline too.
      await session.awaitCodeRules();
      const answer = await session.write("app/slow.py", TOO_COMPLEX);
      expect(contextOf(answer)).not.toContain(`[${COMPLEXITY_RULE}]`);
      await session.endTurn();
      const audit = await rerailAuditOf("app/slow.py", "rr-sample-assert", "rr-deadline-session");
      // A budget stop is a coverage gap: the audit completes, each rule listing why it could not finish (0781, 5).
      expect(audit.status).toBe("completed");
      expect(audit.failures).toEqual(expect.arrayContaining([
        expect.objectContaining({ ruleId: "rr-sample-assert", code: "budget-exceeded", message: expect.stringContaining("RERAIL_RR_DEADLINE_MS") }),
        expect.objectContaining({ ruleId: COMPLEXITY_RULE, code: "budget-exceeded" }),
      ]));
      expect(audit.violations).toEqual([]);
      expect(await runnerChildren()).toEqual([]);
    } finally {
      await stopDaemon();
      await startDaemon();
    }
  }, 240_000);

  it("reports the .rerail rules' findings in rerail scan", async () => {
    const report = JSON.parse(await rerail(["scan", "--repo", repo, "--json", "--no-send"])) as {
      rules: { ruleId: string }[]; violations: { ruleId: string; path: string; start: { line: number } | null }[];
    };
    expect(report.rules.map(rule => rule.ruleId)).toEqual(expect.arrayContaining(["rr-sample-assert", "rr-sample-deprecated-call", COMPLEXITY_RULE]));
    expect(report.violations.map(({ ruleId, path, start }) => ({ ruleId, path, line: start?.line }))).toEqual(expect.arrayContaining([
      { ruleId: "rr-sample-assert", path: "app/views.py", line: 2 },
      { ruleId: "rr-sample-deprecated-call", path: "app/report.py", line: 5 },
      { ruleId: COMPLEXITY_RULE, path: "app/slow.py", line: 1 },
    ]));
    expect(report.violations.map(violation => violation.path)).not.toContain("app/off/check.py");
  }, 240_000);
});
