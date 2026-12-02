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
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { configureHostAuth, hostCli, run } from "../../scripts/host/host-harness.js";
import { CORE_PACKAGE, type CandidateSet } from "./candidate-set.js";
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
 * The environment an agent runs in, from the sandbox's `env` (the person's, or an agent's): each variable the sandbox
 * set (its home, Rerail's settings, npm's and Git's configuration, the fake `gh`), and of what the shell that started the
 * journeys passed on, only {@link AGENT_INHERITS}; never a provider setting. The provider variables a host needs are
 * added to it by name.
 */
export function agentEnvironment(env: NodeJS.ProcessEnv, inherited: NodeJS.ProcessEnv = process.env): NodeJS.ProcessEnv {
  const setBySandbox = (name: string, value: string | undefined): boolean => inherited[name] !== value;
  return withoutProviderSettings(Object.fromEntries(Object.entries(env).filter(([name, value]) => AGENT_INHERITS.has(name) || setBySandbox(name, value))));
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

/** The versions of Rerail the Claude Code plugin at `pluginDir` pins: its manifest's, and each its install skill's npx lines name. */
export function pluginPins(pluginDir: string): { manifest: string | undefined; skill: string[] } {
  const manifestPath = join(pluginDir, ".claude-plugin", "plugin.json");
  const manifest = existsSync(manifestPath) ? (JSON.parse(readFileSync(manifestPath, "utf8")) as { version?: unknown }).version : undefined;
  const skillPath = join(pluginDir, "skills", "install", "SKILL.md");
  const skill = existsSync(skillPath) ? [...readFileSync(skillPath, "utf8").matchAll(/npx (?:--yes )?@neralabs\/rerail@(\S+?)`? setup\b/gu)].map((match) => match[1]!) : [];
  return { manifest: typeof manifest === "string" ? manifest : undefined, skill };
}

/**
 * Throws, naming both versions, unless the Claude Code plugin at `pluginDir` pins `version` everywhere: its manifest
 * (`.claude-plugin/plugin.json`) and every npx line of its install skill (`skills/install/SKILL.md`), which must name one.
 */
export function checkPluginPins(pluginDir: string, version: string): void {
  const { manifest, skill } = pluginPins(pluginDir);
  if (manifest === undefined) throw new Error(`${join(pluginDir, ".claude-plugin", "plugin.json")} pins no version; the candidate is ${version}`);
  if (skill.length === 0) throw new Error(`${join(pluginDir, "skills", "install", "SKILL.md")} runs no npx line of @neralabs/rerail; the candidate is ${version}`);
  const other = [manifest, ...skill].filter((pinned) => pinned !== version);
  if (other.length > 0) throw new Error(`the Claude Code plugin pins ${[...new Set(other)].join(", ")} (plugin.json ${manifest}, install skill ${skill.join(", ")}), not the candidate's ${version}`);
}

/**
 * Runs `run` once per attempt, up to `attempts`, and answers the first attempt that passes. A real model fails a
 * journey now and then for reasons of its own (a stalled stream, a turn spent elsewhere), so an agent journey gets one
 * more attempt, in a fresh sandbox; a second failure is the candidate's. Each failure but the last is printed; the
 * last is thrown.
 */
export async function withRetry<T>(attempts: number, run: (attempt: number) => Promise<T>): Promise<T> {
  if (!Number.isSafeInteger(attempts) || attempts < 1) throw new Error(`withRetry needs at least one attempt, not ${attempts}`);
  for (let attempt = 1; attempt < attempts; attempt++) {
    try {
      return await run(attempt);
    } catch (error) {
      console.warn(`attempt ${attempt} of ${attempts} failed, so another runs in a fresh sandbox: ${messageOf(error)}`);
    }
  }
  return await run(attempts);
}

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/**
 * One attempt of an agent journey: a fresh sandbox (a `repo` repository) whose registry's `latest` is the candidate set,
 * as npm will be the day after promotion. A failed attempt keeps its sandbox and says where; the daemon is stopped
 * either way, wherever it listens. A failed attempt's error is the one thrown, even when its sandbox then fails to close.
 */
export async function inFreshSandbox<T>(name: string, repo: RepositoryKind, body: (sandbox: Sandbox, candidate: CandidateSet) => Promise<T>): Promise<T> {
  const candidate = await journeyCandidate();
  const sandbox = await createSandbox({ name, repo });
  sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
  let failed = true;
  try {
    const answer = await body(sandbox, candidate);
    failed = false;
    return answer;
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
}

interface ContentBlock {
  type?: string;
  id?: string;
  name?: string;
  input?: Record<string, unknown>;
  tool_use_id?: string;
  content?: string | Array<{ type?: string; text?: string }>;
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
  const outputs = new Map(blocks.filter((block) => block.type === "tool_result" && typeof block.tool_use_id === "string").map((block) => [block.tool_use_id!, resultText(block.content)]));
  return blocks
    .filter((block) => block.type === "tool_use" && typeof block.id === "string" && typeof block.name === "string")
    .map((block) => ({ id: block.id!, name: block.name!, input: block.input ?? {}, output: outputs.get(block.id!) }));
}

/** The tool calls of the transcript kept at `transcriptPath`. */
export function readTranscriptCalls(transcriptPath: string): TranscriptCall[] {
  return transcriptCalls(readFileSync(transcriptPath, "utf8"));
}

/** The shell commands a transcript's Bash calls ran, with what each printed. */
export function shellCalls(transcriptPath: string): Array<{ command: string; output: string }> {
  return readTranscriptCalls(transcriptPath).flatMap((call) => (call.name === "Bash" && typeof call.input.command === "string" ? [{ command: call.input.command, output: call.output ?? "" }] : []));
}

/** The words of a shell command line: a quoted run is one word, without its quotes. */
function shellWords(command: string): string[] {
  return [...command.matchAll(/'([^']*)'|"([^"]*)"|(\S+)/gu)].map((match) => match[1] ?? match[2] ?? match[3] ?? "");
}

/**
 * The arguments a shell command passes to Rerail's launcher: what follows the installed CLI (`…/cli.js`, as the
 * command files name it) or a `rerail` program. Undefined for a command that runs no launcher.
 */
export function launcherArgs(command: string): string[] | undefined {
  const words = shellWords(command);
  const launcher = words.findIndex((word) => /(?:^|[/\\])(?:cli\.js|rerail(?:\.cmd)?)$/u.test(word));
  return launcher === -1 ? undefined : words.slice(launcher + 1);
}

/** What each of a transcript's shell calls printed that ran the launcher with arguments starting `prefix`, in order. */
export function launcherOutputs(transcriptPath: string, prefix: readonly string[]): string[] {
  return shellCalls(transcriptPath).flatMap(({ command, output }) => {
    const args = launcherArgs(command);
    return args !== undefined && prefix.every((word, index) => args[index] === word) ? [output] : [];
  });
}

/**
 * The environment Claude Code runs in: the person's in the sandbox ({@link agentEnvironment}: nothing inherited but what
 * a program needs, no provider setting of the shell that started the journeys), with autostart on, as on a person's computer, where nothing turns it off. The Foundry provider is
 * set as `provider-smoke` sets it (`configureHostAuth`), and a shell call may run as long as the run. `configureHostAuth`
 * also points `CLAUDE_CONFIG_DIR` at a folder of its own; it is removed, so Claude Code reads `<home>/.claude`, where
 * the candidate's set-up registered its hooks and commands.
 */
async function claudeEnvironment(sandbox: Sandbox): Promise<NodeJS.ProcessEnv> {
  const { RERAIL_AUTOSTART: _off, ...person } = agentEnvironment(sandbox.env("person"));
  const env: NodeJS.ProcessEnv = { ...person };
  const providerFolder = join(sandbox.root, "claude-provider");
  mkdirSync(join(providerFolder, "tmp"), { recursive: true });
  await configureHostAuth("claude-code", providerFolder, "", env, CLAUDE_RUN_LIMIT_MS);
  delete env.CLAUDE_CONFIG_DIR;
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
  const started = Date.now();
  const result = await run(hostCli("claude-code"), args, { cwd: sandbox.repo, env: await claudeEnvironment(sandbox), timeout: CLAUDE_RUN_LIMIT_MS, outputLimit: TRANSCRIPT_LIMIT });
  const durationMs = Date.now() - started;
  const transcriptPath = join(artifacts, `claude-${sessionId}-${earlier + 1}.jsonl`);
  writeFileSync(transcriptPath, result.stdout);
  writeFileSync(transcriptPath.replace(/\.jsonl$/u, ".stderr.txt"), result.stderr);
  return { transcriptPath, exitCode: result.exitCode, toolCalls: transcriptCalls(result.stdout).length, durationMs };
}
