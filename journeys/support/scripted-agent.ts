/**
 * A coding-agent session driven by code: the hook commands set-up registered in the host's own configuration, run as
 * the host runs them, with each event in the payload shape the host sends (the shapes `test/hosts/<host>/` and
 * `fixtures/host/hook-payloads/` record). Each `write` is one turn: the prompt, the tool call's pre event, the file
 * written to disk, the post event, and the turn's end. Codex writes files with its shell tool, which its hooks see, so
 * its write is a shell call (`ObservedFileWrite` in `src/engine/adapter-contract.ts`); Claude Code and Cursor use their
 * Write tool.
 */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, isAbsolute, join } from "node:path";
import { runProgram } from "./process.js";
import type { Sandbox } from "./sandbox.js";

export type Host = "claude-code" | "codex" | "cursor";

export interface ScriptedSession {
  start(): Promise<void>;
  /** Writes `text` to `path` (relative to the repository) in one turn; `steered` when a hook of that turn steered the agent. */
  write(path: string, text: string): Promise<{ steered: boolean; output: string }>;
  stop(): Promise<void>;
}

/** How a host starts a hook's command line: through `sh -c` on POSIX, and `cmd.exe /d /s /c` on Windows. */
export function hookSpawn(command: string, platform: NodeJS.Platform): [string, string[]] {
  return platform === "win32" ? ["cmd.exe", ["/d", "/s", "/c", command]] : ["sh", ["-c", command]];
}

/** A hook entry as set-up writes it: a command line, or on Windows an executable and its arguments (exec form). */
interface HookEntry {
  command: string;
  args?: string[];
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

/** The events of one turn that writes a file, in the host's names and payload shapes. */
interface HostEvents {
  start: Array<Record<string, unknown>>;
  turn(write: { path: string; text: string; before: string | undefined; index: number }): { before: Array<Record<string, unknown>>; after: Array<Record<string, unknown>> };
  stop: Array<Record<string, unknown>>;
}

/** A shell command that writes `text` to `path`, as Codex's shell tool would run it. */
function shellWrite(path: string, text: string): string {
  return `cat > '${path.replaceAll("'", "'\\''")}' <<'RERAIL_EOF'\n${text}RERAIL_EOF`;
}

function claudeEvents(sessionId: string, cwd: string, transcript: string): HostEvents {
  const common = { session_id: sessionId, transcript_path: transcript, cwd };
  return {
    start: [{ ...common, hook_event_name: "SessionStart", source: "startup" }],
    turn: ({ path, text, before, index }) => {
      const turn = { ...common, prompt_id: `prompt-${index}`, permission_mode: "default" };
      const call = { ...turn, tool_name: "Write", tool_input: { file_path: path, content: text }, tool_use_id: `toolu_journey_${index}` };
      // The result Claude Code's Write gives (`claudeCodeEditResult` reads it): a new file, or one it replaced.
      const response = before === undefined
        ? { type: "create", filePath: path, content: text, structuredPatch: [], originalFile: null }
        : { type: "update", filePath: path, content: text, structuredPatch: [], originalFile: before };
      return {
        before: [{ ...turn, hook_event_name: "UserPromptSubmit", prompt: `Write ${path}.` }, { ...call, hook_event_name: "PreToolUse" }],
        after: [{ ...call, hook_event_name: "PostToolUse", tool_response: response }, { ...turn, hook_event_name: "Stop", stop_hook_active: false, last_assistant_message: "Done." }],
      };
    },
    stop: [{ ...common, hook_event_name: "SessionEnd", reason: "other" }],
  };
}

function codexEvents(sessionId: string, cwd: string): HostEvents {
  const common = { session_id: sessionId, cwd };
  return {
    start: [{ ...common, hook_event_name: "SessionStart", source: "startup" }],
    turn: ({ path, text, index }) => {
      const turn = { ...common, turn_id: `turn-${index}` };
      const call = { ...turn, tool_name: "Bash", tool_use_id: `call_journey_${index}`, tool_input: { command: shellWrite(path, text) } };
      return {
        before: [{ ...turn, hook_event_name: "UserPromptSubmit", prompt: `Write ${path}.` }, { ...call, hook_event_name: "PreToolUse" }],
        after: [{ ...call, hook_event_name: "PostToolUse", tool_response: "" }, { ...turn, hook_event_name: "Stop", stop_hook_active: false, last_assistant_message: "Done." }],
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
    turn: ({ path, text, index }) => {
      const turn = { ...common, generation_id: `generation-${index}` };
      const call = { ...turn, cwd, tool_name: "Write", tool_use_id: `tool-journey-${index}`, tool_input: { file_path: path, content: text } };
      return {
        before: [{ ...turn, hook_event_name: "beforeSubmitPrompt", prompt: `Write ${path}.`, attachments: [] }, { ...call, hook_event_name: "preToolUse" }],
        after: [{ ...call, hook_event_name: "postToolUse", tool_output: "written" }, { ...turn, hook_event_name: "stop", status: "completed", loop_count: 0 }],
      };
    },
    stop: [{ ...common, hook_event_name: "sessionEnd", reason: "completed" }],
  };
}

/** The text a hook's answer carries when it steers the agent: the agent-facing list every host's steer starts with. */
const STEER = /Rerail found \d+ problems? in your last edit/u;

export function scriptedSession(sandbox: Sandbox, host: Host, sessionId: string): ScriptedSession {
  const cwd = sandbox.repo;
  const events = host === "claude-code"
    ? claudeEvents(sessionId, cwd, join(sandbox.root, "transcripts", `${sessionId}.jsonl`))
    : host === "codex" ? codexEvents(sessionId, cwd) : cursorEvents(sessionId, cwd);
  const env = sandbox.env({ agent: host, sessionId });

  /** Runs the hook registered for the payload's event, with the payload on stdin; a hook that fails throws. */
  const send = async (payload: Record<string, unknown>): Promise<string> => {
    const event = String(payload.hook_event_name);
    const entry = registeredHook(sandbox.home, host, event);
    // Set-up registers a PowerShell command for Cursor on Windows (`cursorPowershellHookCommand`), which cmd.exe cannot run.
    if (process.platform === "win32" && host === "cursor") throw new Error("Cursor runs its hooks in PowerShell on Windows, which the scripted session does not do yet");
    const [file, args] = entry.args === undefined ? hookSpawn(entry.command, process.platform) : [entry.command, entry.args];
    const result = await runProgram(file, args, { cwd, env, input: JSON.stringify(payload), timeoutMs: 60_000 });
    if (result.status !== 0) throw new Error(`${host}'s ${event} hook exited ${result.status}:\n${result.stdout}\n${result.stderr}`);
    return result.stdout;
  };
  const sendAll = async (payloads: Array<Record<string, unknown>>): Promise<string[]> => {
    const outputs: string[] = [];
    for (const payload of payloads) outputs.push(await send(payload));
    return outputs;
  };

  let turns = 0;
  return {
    start: async () => {
      await sendAll(events.start);
    },
    write: async (path, text) => {
      const absolute = isAbsolute(path) ? path : join(cwd, path);
      const before = existsSync(absolute) ? readFileSync(absolute, "utf8") : undefined;
      const turn = events.turn({ path: absolute, text, before, index: ++turns });
      const outputs = await sendAll(turn.before);
      mkdirSync(dirname(absolute), { recursive: true });
      writeFileSync(absolute, text);
      outputs.push(...(await sendAll(turn.after)));
      const output = outputs.join("\n");
      return { steered: STEER.test(output), output };
    },
    stop: async () => {
      await sendAll(events.stop);
    },
  };
}
