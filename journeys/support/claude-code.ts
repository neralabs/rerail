/**
 * The agent tier: real coding agents, Claude Code first, run against the candidate installed in a sandbox. A real agent
 * runs only with `RERAIL_JOURNEY_AGENT=1`, and then only with the provider variables CI's provider jobs set
 * (`provider-smoke`, `real-sessions` in `.github/workflows/ci.yml`): a model is never reached through the login of
 * whoever runs the journeys, and nothing is copied from the real home into a sandbox.
 *
 * Claude Code runs in print mode (`claude -p <prompt> --output-format stream-json`) in the sandbox's repository, as a
 * person starts it there: the sandbox's home holds what the candidate's set-up registered (`~/.claude/settings.json`'s
 * hooks, `~/.claude/commands/`), and its model is Microsoft Foundry's, as `provider-smoke` reaches it, at the version
 * `RERAIL_JOURNEY_CLAUDE_MODEL` pins. Each run's transcript is kept under `<root>/artifacts`. A journey asserts what the
 * run left in state (the daemon's API, files, `rerail state`); a transcript is read only for what the product printed
 * in a tool call's result, never for what the model said.
 */
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect } from "vitest";
import { prerelease } from "semver";
import { z } from "zod";
import { configureHostAuth, hostCli, run } from "../../scripts/host/host-harness.js";
import { PLUGIN_PINS, setPluginVersion } from "../../scripts/release/core.mjs";
import { CORE_PACKAGE, readPublishedManifest, type CandidateSet } from "./candidate-set.js";
import { journeyCandidate } from "./run-config.js";
import { createSandbox, type RepositoryKind, type Sandbox } from "./sandbox.js";

/** Whether this run includes the agent tier: real coding agents cost a provider call each, so it is asked for by name. */
export const AGENT_TIER = process.env.RERAIL_JOURNEY_AGENT === "1";

/** What Claude Code needs to reach its model: `provider-smoke`'s Foundry endpoint and key, and the pinned model. */
export const CLAUDE_PROVIDER_VARIABLES = ["ANTHROPIC_FOUNDRY_API_KEY", "ANTHROPIC_FOUNDRY_BASE_URL", "RERAIL_JOURNEY_CLAUDE_MODEL"] as const;

/** How long one Claude Code run may take; a skill run that takes longer fails its journey. */
export const CLAUDE_RUN_LIMIT_MS = 600_000;

/** A transcript is kept whole: a `rules evidence --json` result alone can be large. */
const TRANSCRIPT_LIMIT = 50_000_000;

/**
 * Variables that choose a model provider, carry a coding agent's login, or point a coding agent at its configuration:
 * Anthropic's, Claude Code's, OpenAI's and Azure's, Cursor's, Codex's, and Pi's and OMP's. None reaches a run from the
 * shell that started the journeys; a run gets only what {@link requireProviderVariables} checked.
 */
const PROVIDER_SETTING = /^(?:ANTHROPIC|CLAUDE|OPENAI|AZURE|CURSOR|CODEX|PI|OMP)_/u;

/** `env` without any provider, coding-agent login or coding-agent configuration variable. */
export function withoutProviderSettings(env: NodeJS.ProcessEnv): NodeJS.ProcessEnv {
  return Object.fromEntries(Object.entries(env).filter(([name]) => !PROVIDER_SETTING.test(name)));
}

/**
 * What an agent's process inherits from the shell that started the journeys, beyond what the sandbox sets: where
 * programs are, the locale and terminal, the time zone, temporary files, a proxy and its certificates, the user's name,
 * and the variables Windows needs to start a program. Everything else inherited, a token or a cloud login among it, is
 * left out.
 */
const AGENT_INHERITS = new Set([
  "PATH", "Path", "PATHEXT", "SystemRoot", "SYSTEMROOT", "windir", "ComSpec", "TEMP", "TMP", "TMPDIR",
  "LANG", "LC_ALL", "LC_CTYPE", "TERM", "TZ", "USER", "USERNAME", "LOGNAME", "SHELL",
  "HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "NO_PROXY", "http_proxy", "https_proxy", "all_proxy", "no_proxy",
  "SSL_CERT_FILE", "SSL_CERT_DIR", "NODE_EXTRA_CA_CERTS",
]);

/**
 * What an agent's process also inherits on Windows, where a program, and Claude Code's search for Git Bash, need them:
 * the system's folders and shell, the program folders, the processor, and the temporary folders. Windows spells a
 * variable's name in any case, so these match in any case.
 */
const WINDOWS_INHERITS = new Set([
  "SystemRoot", "windir", "ComSpec", "PATHEXT", "ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "ProgramData",
  "SystemDrive", "PROCESSOR_ARCHITECTURE", "NUMBER_OF_PROCESSORS", "TEMP", "TMP",
].map((name) => name.toLowerCase()));

/** Where Git Bash is, for Claude Code on Windows: a path, not a credential, so the `CLAUDE_` filter lets it through. */
const GIT_BASH_PATH = "claude_code_git_bash_path";

/**
 * The environment an agent runs in: every variable the sandbox sets (`Sandbox.ownEnv`: its home, Rerail's settings,
 * npm's, Git's and `gh`'s configuration, the browser, `PATH`), whatever its value; and of what the shell that started
 * the journeys passes on, only {@link AGENT_INHERITS}, and on Windows ({@link WINDOWS_INHERITS}) Windows' own and
 * `CLAUDE_CODE_GIT_BASH_PATH`. The sandbox's value wins where both set a name. Never a provider setting: the provider
 * variables a host needs are added to it by name.
 */
export function agentEnvironment(own: NodeJS.ProcessEnv, inherited: NodeJS.ProcessEnv = process.env, platform: NodeJS.Platform = process.platform): NodeJS.ProcessEnv {
  const windows = platform === "win32";
  const inherits = (name: string): boolean => AGENT_INHERITS.has(name) || (windows && WINDOWS_INHERITS.has(name.toLowerCase()));
  const passedOn = Object.fromEntries(Object.entries(inherited).filter(([name]) => inherits(name)));
  const gitBash = windows ? Object.entries(inherited).filter(([name]) => name.toLowerCase() === GIT_BASH_PATH) : [];
  return { ...withoutProviderSettings({ ...passedOn, ...own }), ...Object.fromEntries(gitBash) };
}

/**
 * Throws unless this run is on a disposable machine: CI's (`CI=true`), or one a person named as such with
 * `RERAIL_JOURNEY_AGENT_LOCAL=1`. The agent tier runs coding agents with every permission (Claude Code's
 * `bypassPermissions`, Codex's full access, Cursor's `--force`): the sandbox's home keeps them from a person's
 * configuration and logins, but nothing keeps a command they run from the rest of the machine.
 */
export function requireDisposableRunner(env: NodeJS.ProcessEnv = process.env): void {
  if (env.CI === "true" || env.RERAIL_JOURNEY_AGENT_LOCAL === "1") return;
  throw new Error("the agent tier runs real coding agents with full permissions: a command they run can reach anything this machine can. It belongs on a disposable runner, VM or container: CI's runner (CI=true), or one you name as disposable with RERAIL_JOURNEY_AGENT_LOCAL=1.");
}

/** Throws, naming each, when a variable in `names` is not set: an agent journey asked for cannot run without them. */
export function requireProviderVariables(names: readonly string[]): void {
  const missing = names.filter((name) => !process.env[name]);
  if (missing.length > 0) {
    throw new Error(`RERAIL_JOURNEY_AGENT=1 runs real coding agents, which need ${missing.join(", ")}: the provider variables CI's provider-smoke and real-sessions jobs set. They are not set here.`);
  }
}

/**
 * Every reference to core in `text`, `@neralabs/rerail` with the version it names (none for an unversioned one); a
 * pack's name is not one. A version ends in a letter or digit, so a sentence's full stop after it is not part of it.
 */
export function coreReferences(text: string): Array<string | undefined> {
  return [...text.matchAll(/@neralabs\/rerail(?![\w-])(?:@([\w.+-]*[A-Za-z0-9]))?/gu)].map((match) => match[1]);
}

/**
 * The versions of Rerail the Claude Code plugin at `pluginDir` pins: its manifest's `version`, and each reference to
 * `@neralabs/rerail` in its manifest and its install skill, with the version it names (`undefined` for an unversioned
 * one).
 */
export function pluginPins(pluginDir: string): { manifest: string | undefined; references: Array<string | undefined> } {
  const manifestPath = join(pluginDir, ".claude-plugin", "plugin.json");
  const manifestText = existsSync(manifestPath) ? readFileSync(manifestPath, "utf8") : "{}";
  const manifest = (JSON.parse(manifestText) as { version?: unknown }).version;
  const skillPath = join(pluginDir, "skills", "install", "SKILL.md");
  const skill = existsSync(skillPath) ? readFileSync(skillPath, "utf8") : "";
  return { manifest: typeof manifest === "string" ? manifest : undefined, references: [...coreReferences(manifestText), ...coreReferences(skill)] };
}

/**
 * Throws, naming both versions, unless the Claude Code plugin at `pluginDir` pins `version` everywhere: its manifest's
 * `version` (`.claude-plugin/plugin.json`), and every `@neralabs/rerail` its manifest and its install skill
 * (`skills/install/SKILL.md`) name, which must be `@<version>`: an unversioned one fails. The skill must name one.
 */
export function checkPluginPins(pluginDir: string, version: string): void {
  const { manifest, references } = pluginPins(pluginDir);
  if (manifest === undefined) throw new Error(`${join(pluginDir, ".claude-plugin", "plugin.json")} pins no version; the candidate is ${version}`);
  if (references.length === 0) throw new Error(`${join(pluginDir, "skills", "install", "SKILL.md")} names no @neralabs/rerail; the candidate is ${version}`);
  const named = references.map((reference) => reference ?? "no version (unversioned @neralabs/rerail)");
  const other = [manifest, ...named].filter((pinned) => pinned !== version);
  if (other.length > 0) throw new Error(`the Claude Code plugin pins ${[...new Set(other)].join(", ")} (plugin.json ${manifest}; @neralabs/rerail references ${named.join(", ")}), not the candidate's ${version}`);
}

/** Where the repository keeps the Claude Code plugin. */
export const CLAUDE_PLUGIN_PATH = "plugins/claude";

/**
 * Stable releases use their unchanged tagged plugin. Canary builds have no release tag: read their exact public npm
 * manifest, require its recorded commit, and archive that commit's plugin, never the current checkout's. The archived
 * install skill is pinned to the canary version, just as a local build's is.
 */
export async function publishedPlugin(repositoryRoot: string, core: string, manifest: (name: string, version: string) => Promise<unknown> = readPublishedManifest): Promise<{ plugin: string; extracted: string }> {
  const canary = prerelease(core)?.[0] === "canary";
  let ref = `refs/tags/v${core}`;
  if (canary) {
    const published = z.object({ name: z.literal(CORE_PACKAGE), version: z.literal(core), gitHead: z.string().regex(/^[0-9a-f]{40}$/u) })
      .safeParse(await manifest(CORE_PACKAGE, core));
    if (!published.success) {
      const issues = published.error.issues.map((issue) => `${issue.path.join(".")}: ${issue.message}`).join("; ");
      throw new Error(`npm's ${CORE_PACKAGE}@${core} records no usable provenance (${issues}); publish a canary with its build commit recorded`);
    }
    ref = published.data.gitHead;
  }
  if (spawnSync("git", ["cat-file", "-e", `${ref}^{commit}`], { cwd: repositoryRoot }).status !== 0) {
    throw new Error(`the candidate's source ${ref} is not in this checkout, so its Claude Code plugin cannot be read: ${canary ? `fetch its recorded commit (git fetch origin ${ref})` : "fetch the tags (git fetch --tags)"}`);
  }
  const extracted = mkdtempSync(join(tmpdir(), "rerail-journey-plugin-"));
  try {
    const archive = spawnSync("git", ["archive", "--format=tar", ref, CLAUDE_PLUGIN_PATH], { cwd: repositoryRoot, maxBuffer: 64 * 1024 * 1024 });
    if (archive.status !== 0) throw new Error(`git archive ${ref} ${CLAUDE_PLUGIN_PATH} exited ${archive.status}: ${archive.stderr.toString()}`);
    const unpacked = spawnSync("tar", ["-x", "-C", extracted], { input: archive.stdout });
    if (unpacked.status !== 0) throw new Error(`tar could not extract ${ref}'s ${CLAUDE_PLUGIN_PATH}: ${unpacked.stderr.toString()}`);
    if (canary) pinPlugin(extracted, core);
    const plugin = join(extracted, ...CLAUDE_PLUGIN_PATH.split("/"));
    checkPluginPins(plugin, core);
    return { plugin, extracted };
  } catch (error) {
    rmSync(extracted, { recursive: true, force: true });
    throw error;
  }
}

/** Pins only the extracted Claude plugin's version-bearing files, never the checkout. */
function pinPlugin(extracted: string, core: string): void {
  for (const pinned of PLUGIN_PINS.filter((file) => file.startsWith(`${CLAUDE_PLUGIN_PATH}/`))) {
    const path = join(extracted, ...pinned.split("/"));
    writeFileSync(path, setPluginVersion(readFileSync(path, "utf8"), core));
  }
}

/**
 * The Claude Code plugin of a local build (`--build`): the one the checkout at `repositoryRoot` holds, since the build
 * was packed from that commit and no tag names it, copied to a folder of its own with the build's version written into
 * the files that pin core's, as the Release pull request writes a release's (`setPluginVersion`). The pins are checked
 * all the same ({@link checkPluginPins}), which here only shows the files were written: on a build they hold by
 * construction, and the plugin a release tags is checked on that release's own run. Answers the plugin's folder and
 * the folder to remove after.
 */
export function builtPlugin(repositoryRoot: string, core: string): { plugin: string; extracted: string } {
  const extracted = mkdtempSync(join(tmpdir(), "rerail-journey-plugin-"));
  const plugin = join(extracted, ...CLAUDE_PLUGIN_PATH.split("/"));
  cpSync(join(repositoryRoot, CLAUDE_PLUGIN_PATH), plugin, { recursive: true });
  pinPlugin(extracted, core);
  checkPluginPins(plugin, core);
  return { plugin, extracted };
}

/**
 * A failure before an attempt's first agent run: set-up, the person's own steps, a precondition. No model has acted
 * yet, so it is the candidate's or the journey's, never a model's, and another attempt would only hide it.
 */
export class FailedBeforeAgentRun extends Error {
  constructor(cause: unknown) {
    super(`before any coding agent ran: ${messageOf(cause)}`, { cause });
    this.name = "FailedBeforeAgentRun";
  }
}

/** `text` as one line of a GitHub Actions workflow command (`%`, CR and LF escaped). */
function annotation(text: string): string {
  return text.replaceAll("%", "%25").replaceAll("\r", "%0D").replaceAll("\n", "%0A");
}

/**
 * Runs `run` once per attempt, up to `attempts`, and answers the first attempt that passes. A real model fails a
 * journey now and then for reasons of its own (a stalled stream, a turn spent elsewhere), so an agent journey gets one
 * more attempt, in a fresh sandbox; a second failure is the candidate's. A {@link FailedBeforeAgentRun} is not retried:
 * its own error is thrown at once. Each failure that is retried is written as a `::warning::` annotation that names the
 * test, so a journey that passed only on another attempt shows in the run and its summary; the last failure is thrown.
 */
export async function withRetry<T>(attempts: number, run: (attempt: number) => Promise<T>): Promise<T> {
  if (!Number.isSafeInteger(attempts) || attempts < 1) throw new Error(`withRetry needs at least one attempt, not ${attempts}`);
  for (let attempt = 1; ; attempt++) {
    const outcome = await settled(() => run(attempt));
    if ("value" in outcome) return outcome.value;
    retryOrThrow(outcome.error, attempt, attempts);
  }
}

/** What `run` answered, or what it threw. */
async function settled<T>(run: () => Promise<T>): Promise<{ value: T } | { error: unknown }> {
  try {
    return { value: await run() };
  } catch (error) {
    return { error };
  }
}

/** Throws `error` when attempt `attempt` of `attempts` may not be retried; otherwise annotates the retry. */
function retryOrThrow(error: unknown, attempt: number, attempts: number): void {
  if (error instanceof FailedBeforeAgentRun) throw error.cause;
  if (attempt >= attempts) throw error;
  // The test's name leads, so the run summary (journeys-record.mjs summary) can tell which journey passed on its retry.
  const journey = expect.getState().currentTestName;
  const prefix = journey === undefined ? "" : `${journey}: `;
  process.stdout.write(`\n::warning title=Agent journey retried::${annotation(`${prefix}attempt ${attempt} of ${attempts} failed, so another runs in a fresh sandbox: ${messageOf(error)}`)}\n`);
}

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** The sandboxes a coding agent has run in, so an attempt that fails before its first agent run is told apart. */
const agentRanIn = new WeakSet<Sandbox>();

/** Records that a coding agent runs in `sandbox` now: a failure from here on may be the model's, and is retried. */
export function noteAgentRun(sandbox: Sandbox): void {
  agentRanIn.add(sandbox);
}

/** What an attempt in `sandbox` throws for `error`: itself once an agent ran there, else a {@link FailedBeforeAgentRun}. */
export function attemptFailure(sandbox: Sandbox, error: unknown): unknown {
  return agentRanIn.has(sandbox) ? error : new FailedBeforeAgentRun(error);
}

/** Runs `step`, which comes before any agent runs (resolving the candidate, making the sandbox): its failure is never retried. */
export async function beforeAgentRuns<T>(step: () => Promise<T>): Promise<T> {
  try {
    return await step();
  } catch (error) {
    throw new FailedBeforeAgentRun(error);
  }
}

/**
 * One attempt of an agent journey: a fresh sandbox (a `repo` repository, with a `gh` as `options.gh` says) whose
 * registry's `latest` is the candidate set, as npm will be the day after promotion. A failed attempt keeps its sandbox,
 * says where, and writes its error to `<root>/artifacts/attempt-failure.txt`; one that failed before any agent ran in
 * it throws a {@link FailedBeforeAgentRun}. The daemon is stopped either way, wherever it listens. A failed attempt's
 * error is the one thrown, even when its sandbox then fails to close.
 */
export async function inFreshSandbox<T>(name: string, repo: RepositoryKind, body: (sandbox: Sandbox, candidate: CandidateSet) => Promise<T>, options: { gh?: "signed-out" | "signed-in" } = {}): Promise<T> {
  const { candidate, sandbox } = await beforeAgentRuns(async () => {
    const resolved = await journeyCandidate();
    const made = await createSandbox({ name, repo, ...options });
    made.registry.setLatest({ [CORE_PACKAGE]: resolved.core, ...resolved.packs });
    return { candidate: resolved, sandbox: made };
  });
  let failed = true;
  try {
    const answer = await body(sandbox, candidate);
    failed = false;
    return answer;
  } catch (error) {
    mkdirSync(join(sandbox.root, "artifacts"), { recursive: true });
    writeFileSync(join(sandbox.root, "artifacts", "attempt-failure.txt"), error instanceof Error ? `${error.stack ?? error.message}\n` : `${String(error)}\n`);
    throw attemptFailure(sandbox, error);
  } finally {
    await sandbox.rerail(["daemon", "stop"]).catch(() => undefined);
    if (failed) console.error(`${name} failed; its sandbox is kept at ${sandbox.root}`);
    // After a failed attempt the attempt's own error is the one to report: a close that fails too is printed.
    await sandbox.close({ keepFiles: failed }).catch((error: unknown) => {
      if (!failed) throw error;
      console.error(`${name}: closing its sandbox failed too: ${messageOf(error)}`);
    });
  }
}

/** A tool call of a transcript: its id, the tool, its input, and the text its result carried (none when no result came). */
export interface TranscriptCall {
  id: string;
  name: string;
  input: Record<string, unknown>;
  output: string | undefined;
  /** Whether its result was an error (`is_error`): a shell command that exited non-zero, a tool that refused. */
  failed: boolean;
}

interface ContentBlock {
  type?: string;
  id?: string;
  name?: string;
  input?: Record<string, unknown>;
  tool_use_id?: string;
  content?: string | Array<{ type?: string; text?: string }>;
  is_error?: boolean;
}

/** The content blocks of one stream-json line's message; none for a line that is not an assistant or user message. */
function contentBlocks(line: string): ContentBlock[] {
  let event: unknown;
  try {
    event = JSON.parse(line);
  } catch {
    return [];
  }
  const content = (event as { message?: { content?: unknown } } | null)?.message?.content;
  return Array.isArray(content) ? (content as ContentBlock[]) : [];
}

/** The text a tool result carried: a string, or text parts. */
function resultText(content: ContentBlock["content"]): string {
  return typeof content === "string" ? content : (content ?? []).map((part) => part.text ?? "").join("");
}

/** Every tool call in a Claude Code stream-json transcript, in order, with the text of its result. */
export function transcriptCalls(transcript: string): TranscriptCall[] {
  const blocks = transcript.split("\n").flatMap(contentBlocks);
  const results = new Map(blocks.filter((block) => block.type === "tool_result" && typeof block.tool_use_id === "string").map((block) => [block.tool_use_id!, block]));
  return blocks
    .filter((block) => block.type === "tool_use" && typeof block.id === "string" && typeof block.name === "string")
    .map((block) => {
      const result = results.get(block.id!);
      return { id: block.id!, name: block.name!, input: block.input ?? {}, output: result === undefined ? undefined : resultText(result.content), failed: result?.is_error === true };
    });
}

/** The tool calls of the transcript kept at `transcriptPath`. */
export function readTranscriptCalls(transcriptPath: string): TranscriptCall[] {
  return transcriptCalls(readFileSync(transcriptPath, "utf8"));
}

/** A shell call of a transcript: its command, what it printed, whether it failed, and whether its result came at all. */
export interface ShellCall {
  command: string;
  output: string;
  failed: boolean;
  /** False when the transcript ends before the call's result: the run was cut off mid-call. */
  answered: boolean;
}

/** The shell commands a transcript's Bash calls ran, with what each printed and whether it failed. */
export function shellCalls(transcriptPath: string): ShellCall[] {
  return shellCallsOf(readTranscriptCalls(transcriptPath));
}

/** The Bash calls among `calls`. */
export function shellCallsOf(calls: readonly TranscriptCall[]): ShellCall[] {
  return calls.flatMap((call) => (call.name === "Bash" && typeof call.input.command === "string" ? [{ command: call.input.command, output: call.output ?? "", failed: call.failed, answered: call.output !== undefined }] : []));
}

/** Strips Claude Code's `Read` tool line-number prefixes (`   12→` or `   12\t`) from each line. */
function stripReadLineNumbers(text: string): string {
  return text.split("\n").map((line) => line.replace(/^\s*\d+(?:→|\t)/u, "")).join("\n");
}

/**
 * Every shell command output seen in `calls`: each `Bash` tool result, plus any output a `Read` or `TaskOutput` call
 * retrieved for a `Bash` command that Claude Code moved to the background after its timeout.
 */
export function shellOutputsOf(calls: readonly TranscriptCall[]): string[] {
  const outputs: string[] = [];
  const backgroundFiles = new Set<string>();
  const backgroundTasks = new Set<string>();
  for (const call of calls) {
    const output = call.output ?? "";
    if (call.name === "Bash" && typeof call.input.command === "string") {
      outputs.push(output);
      const file = /Output is being written to:\s*(\S+)/u.exec(output)?.[1];
      if (file !== undefined) backgroundFiles.add(file);
      const taskId = /moved to the background \(ID:\s*([^)]+)\)/u.exec(output)?.[1];
      if (taskId !== undefined) backgroundTasks.add(taskId.trim());
    } else if (call.name === "Read" && typeof call.input.file_path === "string" && backgroundFiles.has(call.input.file_path)) {
      outputs.push(stripReadLineNumbers(output));
    } else if (call.name === "TaskOutput" && typeof call.input.task_id === "string" && backgroundTasks.has(call.input.task_id)) {
      outputs.push(output);
    }
  }
  return outputs;
}

/** Every shell command output seen in the transcript at `transcriptPath`, including backgrounded Bash output read via `Read` or `TaskOutput`. */
export function shellOutputs(transcriptPath: string): string[] {
  return shellOutputsOf(readTranscriptCalls(transcriptPath));
}

/** The words of a shell command line: a quoted run is one word, without its quotes. */
function shellWords(command: string): string[] {
  return [...command.matchAll(/'([^']*)'|"([^"]*)"|(\S+)/gu)].map((match) => match[1] ?? match[2] ?? match[3] ?? "");
}

/** A word that ends a command's arguments: a redirection (`2>&1`, `>out`, `<in`, `&>log`) or a pipe, list or separator. */
const SHELL_OPERATOR = /^(?:\d*[<>]|&>|\||&&|;|&$)/u;

/**
 * The arguments a shell command passes to Rerail's launcher: what follows the installed CLI (`…/cli.js`, as the
 * command files name it) or a `rerail` program, up to the first redirection, pipe or separator (`update 2>&1`, `status
 * | head`, `stop; echo done` are `update`, `status`, `stop`). Undefined for a command that runs no launcher.
 */
export function launcherArgs(command: string): string[] | undefined {
  const words = shellWords(command);
  const launcher = words.findIndex((word) => /(?:^|[/\\])(?:cli\.js|rerail(?:\.cmd)?)$/u.test(word));
  if (launcher === -1) return undefined;
  const args: string[] = [];
  for (const word of words.slice(launcher + 1)) {
    if (SHELL_OPERATOR.test(word)) break;
    const ended = /^(.*?)(?:;|&&|\|\|?)$/u.exec(word);
    if (ended === null) {
      args.push(word);
      continue;
    }
    if (ended[1] !== "") args.push(ended[1]!);
    break;
  }
  return args;
}

/**
 * A transcript's shell calls that ran the launcher with arguments starting `prefix`, in order: the arguments, what each
 * printed, and whether it failed.
 */
export function launcherCalls(transcriptPath: string, prefix: readonly string[]): Array<{ args: string[]; output: string; failed: boolean; answered: boolean }> {
  return launcherCallsOf(shellCalls(transcriptPath), prefix);
}

/** The calls among `calls` that ran the launcher with arguments starting `prefix`. */
export function launcherCallsOf(calls: readonly ShellCall[], prefix: readonly string[]): Array<{ args: string[]; output: string; failed: boolean; answered: boolean }> {
  return calls.flatMap(({ command, output, failed, answered }) => {
    const args = launcherArgs(command);
    return args !== undefined && prefix.every((word, index) => args[index] === word) ? [{ args, output, failed, answered }] : [];
  });
}

/**
 * The output of `calls`' launcher runs with `prefix` (with exactly those arguments when `exact`), joined; throws unless
 * there is at least one, and each came back without an error. A call with no result (the run was cut off mid-call)
 * is not clean.
 */
export function cleanLauncherOutput(calls: readonly ShellCall[], prefix: readonly string[], label: string, exact = false): string {
  const runs = launcherCallsOf(calls, prefix).filter((call) => !exact || call.args.length === prefix.length);
  expect(runs.length, `calls of rerail ${prefix.join(" ")} (${label})`).toBeGreaterThan(0);
  const unclean = runs.filter((call) => call.failed || !call.answered).map((call) => `${call.args.join(" ")}: ${call.answered ? call.output : "no result: the run ended before the call answered"}`);
  expect(unclean, `failed calls of rerail ${prefix.join(" ")} (${label})`).toEqual([]);
  return runs.map((call) => call.output).join("\n");
}

/**
 * The calls of a stand-in `gh`'s log (`Sandbox.ghLog`: each call's arguments, one line a call) that write to GitHub: an
 * issue filed, commented on or edited, a pull request opened, `gh api graphql` with a mutation, or another `gh api`
 * with a writing method (`-X POST`, `PATCH`, `PUT`, `DELETE`) or a field (`-f`, `-F`, `--field`, `--raw-field`,
 * `--input`), which makes it a POST. A GraphQL query is always a POST with fields, and only a mutation writes; one
 * whose query the log cannot show (read from a file or stdin: `-F query=@…`, `--input`) counts as a write.
 */
export function ghWrites(calls: readonly string[]): string[] {
  const writingApi = /(?:^|\s)(?:-X|--method)(?:\s+|=)?(?:POST|PATCH|PUT|DELETE)\b|(?:^|\s)(?:-f|-F|--field|--raw-field|--input)(?:\s|=|$)/iu;
  const writes = (call: string): boolean => {
    if (/^(?:issue (?:create|comment|edit)|pr create)\b/u.test(call)) return true;
    if (/^api\s+graphql\b/u.test(call)) return /\bmutation\b/u.test(call) || /(?:^|\s)(?:(?:-F|--field)(?:\s+|=)?[^\s=]+=@|--input(?:\s|=|$))/u.test(call);
    return /^api\b/u.test(call) && writingApi.test(call);
  };
  return calls.filter((call) => writes(call.trim()));
}

/** The calls the sandbox's stand-in `gh` recorded, one line a call; none when it was never run. */
export function ghCalls(sandbox: Pick<Sandbox, "ghLog">): string[] {
  return existsSync(sandbox.ghLog) ? readFileSync(sandbox.ghLog, "utf8").split(/\r?\n/u).map((line) => line.trim()).filter(Boolean) : [];
}

/**
 * The environment Claude Code runs in: the person's in the sandbox ({@link agentEnvironment}: nothing inherited but what
 * a program needs, no provider setting of the shell that started the journeys), with autostart on, as on a person's computer, where nothing turns it off. The Foundry provider is
 * set as `provider-smoke` sets it (`configureHostAuth`), and a shell call may run as long as the run. `configureHostAuth`
 * also points `CLAUDE_CONFIG_DIR` at a folder of its own; it is removed, so Claude Code reads `<home>/.claude`, where
 * the candidate's set-up registered its hooks and commands.
 */
async function claudeEnvironment(sandbox: Sandbox): Promise<NodeJS.ProcessEnv> {
  const { RERAIL_AUTOSTART: _off, ...person } = agentEnvironment(sandbox.ownEnv("person"));
  const env: NodeJS.ProcessEnv = { ...person };
  const providerFolder = join(sandbox.root, "claude-provider");
  mkdirSync(join(providerFolder, "tmp"), { recursive: true });
  await configureHostAuth("claude-code", providerFolder, "", env, CLAUDE_RUN_LIMIT_MS);
  delete env.CLAUDE_CONFIG_DIR;
  // provider-smoke turns Claude Code's own retries off for its one write an attempt; an attempt here makes many runs,
  // each of many requests, and a passing 429 or 529 is Claude Code's to retry, not the journey's to fail on.
  delete env.CLAUDE_CODE_MAX_RETRIES;
  // A shell call may take as long as the run: set-up's npx download takes minutes, past the Bash tool's 2-minute default.
  env.BASH_DEFAULT_TIMEOUT_MS = String(CLAUDE_RUN_LIMIT_MS);
  env.BASH_MAX_TIMEOUT_MS = String(CLAUDE_RUN_LIMIT_MS);
  return env;
}

/** The transcripts kept of session `sessionId` so far, by file name. */
function keptTranscripts(artifacts: string, sessionId: string): string[] {
  return readdirSync(artifacts).filter((name) => name.startsWith(`claude-${sessionId}-`) && name.endsWith(".jsonl"));
}

/**
 * Runs Claude Code once in the sandbox's repository with `prompt`, in print mode, on a disposable runner only
 * ({@link requireDisposableRunner}), as `options.sessionId`: a new session
 * by that id, or that session resumed when it ran before in this sandbox (a person's reply to what it asked). A
 * `pluginDir` is loaded as `--plugin-dir` loads a plugin a person installs. The run is ended at
 * {@link CLAUDE_RUN_LIMIT_MS}. Answers where its transcript is kept, its exit code, how many tool calls it made and how
 * long it took.
 */
export async function claude(sandbox: Sandbox, prompt: string, options: { sessionId?: string; pluginDir?: string } = {}): Promise<{ transcriptPath: string; exitCode: number; toolCalls: number; durationMs: number }> {
  requireDisposableRunner();
  requireProviderVariables(CLAUDE_PROVIDER_VARIABLES);
  const sessionId = options.sessionId ?? crypto.randomUUID();
  const artifacts = join(sandbox.root, "artifacts");
  mkdirSync(artifacts, { recursive: true });
  const earlier = keptTranscripts(artifacts, sessionId).length;
  const args = [
    "-p", prompt,
    "--output-format", "stream-json",
    // Print mode writes stream-json only with --verbose.
    "--verbose",
    "--model", process.env.RERAIL_JOURNEY_CLAUDE_MODEL!,
    // No one is there to grant a permission: the session runs every call, as provider-smoke's does.
    "--permission-mode", "bypassPermissions",
    ...(earlier === 0 ? ["--session-id", sessionId] : ["--resume", sessionId]),
    ...(options.pluginDir === undefined ? [] : ["--plugin-dir", options.pluginDir]),
  ];
  // The provider's set-up is the journey's: a failure there is never the model's, so the agent counts as running only after it.
  const env = await claudeEnvironment(sandbox);
  noteAgentRun(sandbox);
  const started = Date.now();
  const result = await run(hostCli("claude-code"), args, { cwd: sandbox.repo, env, timeout: CLAUDE_RUN_LIMIT_MS, outputLimit: TRANSCRIPT_LIMIT });
  const durationMs = Date.now() - started;
  const transcriptPath = join(artifacts, `claude-${sessionId}-${earlier + 1}.jsonl`);
  writeFileSync(transcriptPath, result.stdout);
  writeFileSync(transcriptPath.replace(/\.jsonl$/u, ".stderr.txt"), result.stderr);
  return { transcriptPath, exitCode: result.exitCode, toolCalls: transcriptCalls(result.stdout).length, durationMs };
}
