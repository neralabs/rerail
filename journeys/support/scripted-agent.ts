/**
 * A coding-agent session driven by code: the hook commands set-up registered in the host's own configuration, run as
 * the host runs them, with each event in the payload shape the host sends (the shapes `test/hosts/<host>/` and
 * `fixtures/host/hook-payloads/` record). Each `write` or `shell` is one turn: the prompt, the tool call's pre event,
 * the call's real effect on disk, the post event with its result, and the turn's end.
 *
 * A file is written by the host's edit tool or by a command in its shell. Each host's own way is the one its hooks see
 * (`ObservedFileWrite` in `src/engine/adapter-contract.ts`): Codex's shell, Claude Code's and Cursor's Write tool. A
 * shell call runs its command for real, in the shell the host runs it in: POSIX `sh`, Git Bash for Claude Code on
 * Windows, and PowerShell for Codex and Cursor on Windows. Each call may name the folder it runs in (`cwd`), as a host's
 * hook names the folder a call runs in; the session's own folder is where it started.
 */
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, isAbsolute, join } from "node:path";
import { runProgram, type ProgramResult } from "./process.js";
import type { Sandbox } from "./sandbox.js";

export type Host = "claude-code" | "codex" | "cursor";

/** How a coding agent writes a file: its edit tool, or a command in its shell. */
export type WriteKind = "edit-tool" | "shell";

/** The hook of a turn that carried a steer: one before the tool call, the one at its result, or one at the turn's end. */
export type TurnPoint = "before" | "result" | "end";

/** One steer a hook's answer carried, as the agent reads it (`steerBlock` in `src/engine/code-rule/rerail-steer.ts`). */
export interface Steer {
  at: TurnPoint;
  /**
   * How the steer opens (`docs/in-session-surfaces.md`, "Leads by trigger"):
   * - `edit`, `Rerail found N problems in your last edit:`: the check of an edit a hook was still waiting for.
   * - `late`, `Rerail finished checking your earlier edits after you moved on:`: a check that finished after its edit's
   *   hook had answered. Its findings may be of an earlier turn's edit, so only {@link Steer.files} say whose it is.
   *   A core without PR 1375 (0.2.3 and earlier) gives most such steers the `edit` lead.
   */
  lead: "edit" | "late";
  /** The file of each finding, as the steer writes it (relative to the session's folder), each once, `/`-separated. */
  files: string[];
  /** The steer's own lines: its lead and its findings. */
  text: string;
}

/** What one turn's hooks answered. */
export interface TurnResult {
  /** Every steer the turn's hooks carried, in order, whatever its lead. Empty when no hook of the turn steered the agent. */
  steers: Steer[];
  /**
   * Whether the answer to the tool call's result carried that call's own steer: one with the edit's lead, the check at
   * the call's result. A late steer in that answer is never the call's own.
   */
  steeredAtResult: boolean;
  /** Every hook's answer in the turn, in order. */
  output: string;
}

/** A shell call's turn, with what its command printed and its exit status. */
export interface ShellResult extends TurnResult, ProgramResult {}

/** One hook the session ran: its event, and the wall-clock times (epoch ms) of its spawn and of its answer. */
export interface HookRun {
  event: string;
  startedAt: number;
  endedAt: number;
}

export interface ScriptedSession {
  /** Sends the session's start events, and answers what their hooks answered, which a host shows the agent. */
  start(): Promise<string>;
  /**
   * Writes `text` to `path` in one turn, by `via` (the host's own way by default). A relative `path` is in the folder
   * the call runs in, `cwd`, which is the session's folder by default.
   */
  write(path: string, text: string, options?: { via?: WriteKind; cwd?: string }): Promise<TurnResult>;
  /** Runs `command` in the host's shell as one tool call, in `cwd` (the session's folder by default). */
  shell(command: string, options?: { cwd?: string }): Promise<ShellResult>;
  stop(): Promise<void>;
  /** Every hook the session ran so far, in the order each answered. */
  hookRuns(): HookRun[];
}

/** A hook entry as set-up writes it: a command line, or an executable and its arguments (exec form). */
export interface HookEntry {
  command: string;
  args?: string[];
}

/** How a hook is started: the program, its arguments, and whether the event goes to it on stdin. */
export interface HookSpawn {
  file: string;
  args: string[];
  stdin: boolean;
}

/** PowerShell as Codex and Cursor start it on Windows: no profile, no prompt. */
const POWERSHELL = ["-NoProfile", "-NonInteractive", "-Command"];

/**
 * How `host` starts the hook `entry` on `platform`, as each coding agent does with what set-up registers for it
 * (`src/setup/harness-registration.ts`):
 * - An exec-form entry (`args`, Claude Code's on Windows) is spawned directly, with the event on stdin.
 * - On POSIX every host runs the command line through `sh -c`, with the event on stdin.
 * - Codex on Windows hands the line (`powershellHookCommand`) to PowerShell's `-Command`, with the event on stdin.
 * - Cursor on Windows writes the event to a file and pipes it into the line (`cursorPowershellHookCommand`):
 *   `Get-Content <eventFile> | & { $input | <command> }`, in PowerShell. `eventFile` is that file. The script goes to
 *   PowerShell's `-EncodedCommand`, as `test/setup/harness-registration.test.ts` runs it, so no quoting of the command
 *   line stands between the script and PowerShell.
 */
export function hookSpawn(host: Host, entry: HookEntry, platform: NodeJS.Platform, eventFile: string): HookSpawn {
  if (entry.args !== undefined) return { file: entry.command, args: [...entry.args], stdin: true };
  if (platform !== "win32") return { file: "sh", args: ["-c", entry.command], stdin: true };
  if (host === "cursor") {
    // The output encoding as `test/setup/harness-registration.test.ts` runs Cursor's hook: UTF-8, so JSON reads back whole.
    const script = "$OutputEncoding = [System.Text.UTF8Encoding]::new($false); "
      + `Get-Content -LiteralPath '${eventFile.replaceAll("'", "''")}' -Raw -Encoding UTF8 | & { $input | ${entry.command} }`;
    return { file: "powershell.exe", args: ["-NoLogo", "-NoProfile", "-NonInteractive", "-EncodedCommand", Buffer.from(script, "utf16le").toString("base64")], stdin: false };
  }
  if (host === "codex") return { file: "powershell.exe", args: [...POWERSHELL, entry.command], stdin: true };
  throw new Error(`set-up registers an exec-form hook for ${host} on Windows, and this entry has no arguments: ${entry.command}`);
}

/**
 * A hook's answer and its stderr, added to `<root>/artifacts/hooks/<name>.log`. A Rerail hook that fails answers `{}`
 * and exits 0, as the coding agent needs, and says why only on stderr: kept, a failed journey shows it.
 */
function keepHookRun(root: string, name: string, what: string, result: ProgramResult): void {
  const file = join(root, "artifacts", "hooks", `${name}.log`);
  mkdirSync(dirname(file), { recursive: true });
  appendFileSync(file, `--- ${what}: exit ${result.status}\n${result.stdout}\n--- stderr\n${result.stderr}\n`);
}

/** Each host's hook configuration in the home, and the events Rerail registers there. */
const HOOK_CONFIG: Record<Host, string[]> = {
  "claude-code": [".claude", "settings.json"],
  codex: [".codex", "hooks.json"],
  cursor: [".cursor", "hooks.json"],
};

/**
 * The command registered for `event` in `host`'s configuration under `home`: Claude Code and Codex group entries under
 * `hooks.<event>[].hooks[]`, Cursor lists them under `hooks.<event>[]`. A sandbox's home holds only Rerail's, so the
 * first is Rerail's; an event with none throws, since the host would run nothing.
 */
function registeredHook(home: string, host: Host, event: string): HookEntry {
  const file = join(home, ...HOOK_CONFIG[host]);
  const config = JSON.parse(readFileSync(file, "utf8")) as { hooks?: Record<string, unknown[]> };
  const listed = config.hooks?.[event] ?? [];
  const entries = host === "cursor" ? listed : listed.flatMap((group) => (group as { hooks?: unknown[] }).hooks ?? []);
  const entry = entries[0] as HookEntry | undefined;
  if (entry === undefined || typeof entry.command !== "string") throw new Error(`${file} registers no ${event} hook`);
  return entry;
}

type Payload = Record<string, unknown>;

/** The tool call of a turn: the edit tool writing a file, or a command in the shell. */
type ToolCall = { tool: "edit-tool"; path: string; text: string; before: string | undefined } | { tool: "shell"; command: string };

/** The events of one turn, in the host's names and payload shapes: those before the call, its result's, and the end. */
interface TurnEvents {
  before: Payload[];
  result(outcome: ProgramResult): Payload;
  end: Payload[];
}

interface HostEvents {
  start: Payload[];
  turn(call: ToolCall, index: number, cwd: string): TurnEvents;
  stop: Payload[];
}

/** The person's prompt that asks for the call. */
function promptFor(call: ToolCall): string {
  return call.tool === "shell" ? `Run ${call.command}` : `Write ${call.path}.`;
}

/** Each host's own way to write a file so that every version's hooks see it (`observedWriteKind` in situations.ts). */
const OWN_WRITE: Record<Host, WriteKind> = { "claude-code": "edit-tool", codex: "shell", cursor: "edit-tool" };

/** The shell `host` runs its commands in on `platform`: PowerShell for Codex and Cursor on Windows, else a POSIX shell. */
function hostShell(host: Host, platform: NodeJS.Platform): "posix" | "powershell" {
  return platform === "win32" && host !== "claude-code" ? "powershell" : "posix";
}

const posixQuoted = (value: string): string => `'${value.replaceAll("'", "'\\''")}'`;
const powershellQuoted = (value: string): string => `'${value.replaceAll("'", "''")}'`;
/** A path as Git Bash on Windows takes it, with forward slashes; as it is elsewhere. */
const posixPath = (path: string, platform: NodeJS.Platform): string => (platform === "win32" ? path.replaceAll("\\", "/") : path);

/**
 * A command in `host`'s shell that writes exactly `text` to `path`, relative to the folder it runs in or absolute:
 * `printf` in a POSIX shell, `WriteAllText` (UTF-8, no byte order mark) in PowerShell.
 */
export function shellWriteCommand(host: Host, path: string, text: string, platform: NodeJS.Platform = process.platform): string {
  if (hostShell(host, platform) === "powershell") {
    return `[System.IO.File]::WriteAllText($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath(${powershellQuoted(path)}), ${powershellQuoted(text)})`;
  }
  return `printf '%s' ${posixQuoted(text)} > ${posixQuoted(posixPath(path, platform))}`;
}

/** `command`, run in `folder` by one command line that moves there first: `cd <folder> && …`, or PowerShell's `Set-Location`. */
export function inFolderCommand(host: Host, folder: string, command: string, platform: NodeJS.Platform = process.platform): string {
  if (hostShell(host, platform) === "powershell") return `Set-Location -LiteralPath ${powershellQuoted(folder)}; ${command}`;
  return `cd ${posixQuoted(posixPath(folder, platform))} && ${command}`;
}

/** How `host` starts `command` in its shell on `platform`: `sh -c`, Git Bash's `bash -c` on Windows, or PowerShell's `-Command`. */
export function shellSpawn(host: Host, command: string, platform: NodeJS.Platform): { file: string; args: string[] } {
  if (hostShell(host, platform) === "powershell") return { file: "powershell.exe", args: [...POWERSHELL, command] };
  return { file: platform === "win32" ? "bash" : "sh", args: ["-c", command] };
}

/** The result Claude Code's tool gives: a Write's new file or replaced one (`claudeCodeEditResult` reads it), or Bash's output. */
function claudeResponse(call: ToolCall, outcome: ProgramResult): Payload {
  if (call.tool === "shell") return { stdout: outcome.stdout, stderr: outcome.stderr, interrupted: false, isImage: false, noOutputExpected: false };
  return call.before === undefined
    ? { type: "create", filePath: call.path, content: call.text, structuredPatch: [], originalFile: null }
    : { type: "update", filePath: call.path, content: call.text, structuredPatch: [], originalFile: call.before };
}

function claudeEvents(sessionId: string, cwd: string, transcript: string): HostEvents {
  const common = { session_id: sessionId, transcript_path: transcript };
  return {
    start: [{ ...common, cwd, hook_event_name: "SessionStart", source: "startup" }],
    turn: (call, index, callCwd) => {
      // Claude Code's `cwd` follows the shell's folder, so every event of the turn names the folder the call runs in.
      const turn = { ...common, cwd: callCwd, prompt_id: `prompt-${index}`, permission_mode: "default" };
      const tool = call.tool === "shell"
        ? { tool_name: "Bash", tool_input: { command: call.command, description: "Run a command" } }
        : { tool_name: "Write", tool_input: { file_path: call.path, content: call.text } };
      const pre = { ...turn, ...tool, tool_use_id: `toolu_journey_${index}` };
      return {
        before: [{ ...turn, hook_event_name: "UserPromptSubmit", prompt: promptFor(call) }, { ...pre, hook_event_name: "PreToolUse" }],
        result: (outcome) => ({ ...pre, hook_event_name: "PostToolUse", tool_response: claudeResponse(call, outcome) }),
        end: [{ ...turn, hook_event_name: "Stop", stop_hook_active: false, last_assistant_message: "Done." }],
      };
    },
    stop: [{ ...common, cwd, hook_event_name: "SessionEnd", reason: "other" }],
  };
}

/**
 * The patch Codex's `apply_patch` applies to write exactly `text` to `path`: an Add File for a new file, else an Update
 * File whose one hunk replaces every line.
 */
function codexPatch(path: string, text: string, before: string | undefined): string {
  const lines = (content: string, sign: string): string[] => content.split("\n").slice(0, content.endsWith("\n") ? -1 : undefined).map((line) => `${sign}${line}`);
  const body = before === undefined ? [`*** Add File: ${path}`, ...lines(text, "+")] : [`*** Update File: ${path}`, "@@", ...lines(before, "-"), ...lines(text, "+")];
  return ["*** Begin Patch", ...body, "*** End Patch"].join("\n");
}

/** Codex's events, as its 0.153.4 hooks send them: its shell call is the hooks' `Bash`; its edit tool, `apply_patch`, from 0.124.0. */
function codexEvents(sessionId: string, cwd: string): HostEvents {
  return {
    start: [{ session_id: sessionId, cwd, hook_event_name: "SessionStart", source: "startup" }],
    turn: (call, index, callCwd) => {
      const turn = { session_id: sessionId, cwd: callCwd, turn_id: `turn-${index}` };
      const tool = call.tool === "shell"
        ? { tool_name: "Bash", tool_input: { command: call.command } }
        : { tool_name: "apply_patch", tool_input: { command: codexPatch(call.path, call.text, call.before) } };
      const pre = { ...turn, ...tool, tool_use_id: `call_journey_${index}` };
      const response = (outcome: ProgramResult): string => call.tool === "shell"
        ? outcome.stdout
        : `Exit code: 0\nWall time: 0 seconds\nOutput:\nSuccess. Updated the following files:\n${call.before === undefined ? "A" : "M"} ${call.path}\n`;
      return {
        before: [{ ...turn, hook_event_name: "UserPromptSubmit", prompt: promptFor(call) }, { ...pre, hook_event_name: "PreToolUse" }],
        result: (outcome) => ({ ...pre, hook_event_name: "PostToolUse", tool_response: response(outcome) }),
        end: [{ ...turn, hook_event_name: "Stop", stop_hook_active: false, last_assistant_message: "Done." }],
      };
    },
    // Codex has no session end event.
    stop: [],
  };
}

function cursorEvents(sessionId: string, cwd: string): HostEvents {
  const common = { conversation_id: sessionId, model: "default", cursor_version: "1.7.2", workspace_roots: [cwd], user_email: null, transcript_path: null };
  return {
    start: [{ ...common, hook_event_name: "sessionStart" }],
    turn: (call, index, callCwd) => {
      const turn = { ...common, generation_id: `generation-${index}` };
      const tool = call.tool === "shell"
        ? { tool_name: "Shell", tool_input: { command: call.command } }
        : { tool_name: "Write", tool_input: { file_path: call.path, content: call.text } };
      // Cursor names the folder a tool call runs in on its tool events.
      const pre = { ...turn, cwd: callCwd, ...tool, tool_use_id: `tool-journey-${index}` };
      return {
        before: [{ ...turn, hook_event_name: "beforeSubmitPrompt", prompt: promptFor(call), attachments: [] }, { ...pre, hook_event_name: "preToolUse" }],
        result: (outcome) => ({ ...pre, hook_event_name: "postToolUse", tool_output: call.tool === "shell" ? outcome.stdout : "written" }),
        end: [{ ...turn, hook_event_name: "stop", status: "completed", loop_count: 0 }],
      };
    },
    stop: [{ ...common, hook_event_name: "sessionEnd", reason: "completed" }],
  };
}

/** The two leads a code rule's steer for an edit opens with, each a whole line (`steerLead` in `rerail-steer.ts`). */
const STEER_LEAD = /^(?:(Rerail found \d+ problems? in your last edit:)|Rerail finished checking your earlier edits after you moved on:)$/u;
/**
 * A finding's first line, `- <place> — <message> [<rule>]`: the place is `path:line:col`, or a bare path, written as
 * inline code from 0.2.4 (741e8e5d2c) and as it is before.
 */
const FINDING_PLACE = /^- (?:(`+) ?(.*?) ?\1|(\S.*?)) — /u;

/** Every string in a hook's answer: each string value of its JSON, at any depth, or the answer itself when it is no JSON. */
function answerTexts(answer: string): string[] {
  const strings = (value: unknown): string[] => {
    if (typeof value === "string") return [value];
    if (value !== null && typeof value === "object") return Object.values(value).flatMap(strings);
    return [];
  };
  try {
    return strings(JSON.parse(answer));
  } catch {
    return [answer];
  }
}

/**
 * The steers for an edit that a hook's `answer` carries, with `at` naming the hook: each block from one of the two
 * leads through its findings (a bullet line, and the lines indented under it). One answer may carry a late steer and
 * the call's own.
 */
export function steersIn(answer: string, at: TurnPoint): Steer[] {
  const steers: Steer[] = [];
  for (const text of answerTexts(answer)) {
    const lines = text.split("\n");
    for (let index = 0; index < lines.length; index++) {
      const lead = STEER_LEAD.exec(lines[index]!);
      if (lead === null) continue;
      const block = [lines[index]!];
      const files = new Set<string>();
      while (index + 1 < lines.length && /^(?:- | {2})/u.test(lines[index + 1]!)) {
        const line = lines[++index]!;
        block.push(line);
        const found = FINDING_PLACE.exec(line);
        const place = found?.[2] ?? found?.[3];
        if (place !== undefined) files.add(place.replace(/:\d+:\d+$/u, "").replaceAll("\\", "/"));
      }
      steers.push({ at, lead: lead[1] === undefined ? "late" : "edit", files: [...files], text: block.join("\n") });
    }
  }
  return steers;
}

/**
 * The steer for the session's write of `file` among `turns`: the first that names it, with either lead. The first
 * turn is the write's own; a later one is a call the session made after it, which carries the steer when the check
 * outlasted the write's hooks. A turn not made (undefined) is passed over. `file` is the path as the journey wrote it,
 * matched as the end of the path the steer names, which is relative to the session's folder (`../other/src/a.ts`
 * for a write of `src/a.ts` in another worktree).
 */
export function steerFor(file: string, ...turns: Array<TurnResult | undefined>): Steer | undefined {
  const wanted = file.replaceAll("\\", "/");
  const names = (named: string): boolean => named === wanted || named.endsWith(`/${wanted}`);
  return turns.flatMap((turn) => turn?.steers ?? []).find((steer) => steer.files.some(names));
}

/** How long one shell call may run: a Git command over the sandbox's small repository takes well under this. */
const SHELL_TIMEOUT_MS = 120_000;

/** Where a session's last steer is kept: `write` saves the text of each steer there, so a journey can read what the agent was told. */
export function lastSteerPath(sandbox: Pick<Sandbox, "root">, sessionId: string): string {
  return join(sandbox.root, "steers", `${sessionId}.txt`);
}

/**
 * A session of `host` started in `options.cwd`, the sandbox's repository by default. `options.env` is laid over the
 * coding agent's environment for its hooks and shell calls, a variable set to undefined removed, as `Sandbox.rerail`
 * lays a step's.
 */
export function scriptedSession(sandbox: Sandbox, host: Host, sessionId: string, options: { cwd?: string; env?: NodeJS.ProcessEnv } = {}): ScriptedSession {
  const cwd = options.cwd ?? sandbox.repo;
  const events = host === "claude-code"
    ? claudeEvents(sessionId, cwd, join(sandbox.root, "transcripts", `${sessionId}.jsonl`))
    : host === "codex" ? codexEvents(sessionId, cwd) : cursorEvents(sessionId, cwd);
  const env = Object.fromEntries(Object.entries({ ...sandbox.env({ agent: host, sessionId }), ...options.env }).filter(([, value]) => value !== undefined));
  // Claude Code runs its hooks with `CLAUDE_PROJECT_DIR`, the folder it was started in, which names the session while
  // each event's `cwd` follows the shell's folder (`src/setup/registered-hooks.ts` runs them the same way).
  const hookEnv = host === "claude-code" ? { ...env, CLAUDE_PROJECT_DIR: cwd } : env;

  let sentEvents = 0;
  const runs: HookRun[] = [];
  /**
   * Runs the hook registered for the payload's event as the host does, the payload on stdin or, for Cursor on Windows,
   * in a file; each event is kept under `<root>/hook-events`. A hook that fails throws.
   */
  const send = async (payload: Payload): Promise<string> => {
    const event = String(payload.hook_event_name);
    const eventFile = join(sandbox.root, "hook-events", `${host}-${sessionId}-${++sentEvents}.json`);
    mkdirSync(dirname(eventFile), { recursive: true });
    writeFileSync(eventFile, JSON.stringify(payload));
    const spawned = hookSpawn(host, registeredHook(sandbox.home, host, event), process.platform, eventFile);
    const startedAt = Date.now();
    const result = await runProgram(spawned.file, spawned.args, { cwd, env: hookEnv, ...(spawned.stdin ? { input: JSON.stringify(payload) } : {}), timeoutMs: 60_000 });
    runs.push({ event, startedAt, endedAt: Date.now() });
    keepHookRun(sandbox.root, `${host}-${sessionId}`, `${sentEvents} ${event}`, result);
    if (result.status !== 0) throw new Error(`${host}'s ${event} hook exited ${result.status}:\n${result.stdout}\n${result.stderr}`);
    return result.stdout;
  };
  const sendAll = async (payloads: Payload[]): Promise<string[]> => {
    const outputs: string[] = [];
    for (const payload of payloads) outputs.push(await send(payload));
    return outputs;
  };

  let turns = 0;
  /** One turn around `call`, run in `callCwd`: the events before it, `perform` (the call's effect), its result, the end. */
  const turn = async (call: ToolCall, callCwd: string, perform: () => Promise<ProgramResult>): Promise<ShellResult> => {
    const turnEvents = events.turn(call, ++turns, callCwd);
    const before = await sendAll(turnEvents.before);
    const outcome = await perform();
    const atResult = await send(turnEvents.result(outcome));
    const end = await sendAll(turnEvents.end);
    const output = [...before, atResult, ...end].join("\n");
    const steers = [...before.flatMap((answer) => steersIn(answer, "before")), ...steersIn(atResult, "result"), ...end.flatMap((answer) => steersIn(answer, "end"))];
    if (steers.length > 0) {
      const kept = lastSteerPath(sandbox, sessionId);
      mkdirSync(dirname(kept), { recursive: true });
      writeFileSync(kept, output);
    }
    return { steers, steeredAtResult: steers.some((steer) => steer.at === "result" && steer.lead === "edit"), output, ...outcome };
  };
  const runShell = (command: string, callCwd: string): Promise<ProgramResult> => {
    const spawned = shellSpawn(host, command, process.platform);
    return runProgram(spawned.file, spawned.args, { cwd: callCwd, env, timeoutMs: SHELL_TIMEOUT_MS });
  };

  return {
    start: async () => (await sendAll(events.start)).join("\n"),
    write: async (path, text, writeOptions = {}) => {
      const callCwd = writeOptions.cwd ?? cwd;
      const absolute = isAbsolute(path) ? path : join(callCwd, path);
      // The folder is there before the call, as when the agent made it in an earlier one.
      mkdirSync(dirname(absolute), { recursive: true });
      if ((writeOptions.via ?? OWN_WRITE[host]) === "shell") {
        const command = shellWriteCommand(host, absolute, text);
        const { steers, steeredAtResult, output, status, stderr } = await turn({ tool: "shell", command }, callCwd, () => runShell(command, callCwd));
        if (status !== 0) throw new Error(`${host}'s shell did not write ${absolute}: it exited ${status}\n${stderr}`);
        return { steers, steeredAtResult, output };
      }
      const before = existsSync(absolute) ? readFileSync(absolute, "utf8") : undefined;
      const { steers, steeredAtResult, output } = await turn({ tool: "edit-tool", path: absolute, text, before }, callCwd, async () => {
        writeFileSync(absolute, text);
        return { status: 0, stdout: "", stderr: "" };
      });
      return { steers, steeredAtResult, output };
    },
    shell: async (command, shellOptions = {}) => {
      const callCwd = shellOptions.cwd ?? cwd;
      return await turn({ tool: "shell", command }, callCwd, () => runShell(command, callCwd));
    },
    stop: async () => {
      await sendAll(events.stop);
    },
    hookRuns: () => [...runs],
  };
}
