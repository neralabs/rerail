// Session planner, replayer, Claude Code hook runner, and Codex CLI hook runner,
// matching load/sessions.mjs and load/client-codex.mjs for the scripted half of the load test.

import { spawn } from "node:child_process";
import { appendFileSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { breakRuleId, eligibleFixture } from "./breaks.mjs";
import { exponential, pick, random, weighted } from "./rng.mjs";
import { countSteers, hookFindingFields } from "./steers.mjs";

export const TOOL_MIX = { Bash: 57, Edit: 15, Read: 14, Grep: 9, Write: 3, Glob: 2 };
const SEND_LIMIT_MS = 50_000;
const OTHER_HOOK_MS = 30_000;
const DRAIN_STEP_MS = 10_000;

function requestClock() {
  const start = performance.now();
  const startedAt = performance.timeOrigin + start;
  const elapsed = () => performance.now() - start;
  let sentMs = null;
  let firstReplyMs = null;
  return {
    sent() { sentMs ??= elapsed(); },
    reply() { firstReplyMs ??= elapsed(); },
    finish(sent) {
      const totalMs = elapsed();
      return {
        ms: Math.round(totalMs),
        startedAtMs: Math.round(startedAt),
        finishedAtMs: Math.round(startedAt + totalMs),
        request: { startedAt, sentMs: sent ? sentMs : null, firstReplyMs, totalMs },
      };
    },
  };
}

export function referenceShellTarget(command) {
  const match = /^(?:sed -i 's\/limit=\/limit =\/' (.+) && python -m pytest -q|python scripts\/report\.py > (.+))$/u.exec(command);
  return { edit: match?.[1], write: match?.[2] };
}

function claudeCallPaths({ cwd, tool_name, tool_input }) {
  const { file_path, path, command } = tool_input ?? {};
  const { edit, write } = tool_name === "Bash" ? referenceShellTarget(command) : {};
  return [cwd, file_path, path, edit ?? write].filter(value => typeof value === "string" && value !== "");
}

function dispatchPaths(payload, sentAt) {
  return sentAt === undefined ? { sent: false } : { sent: true, sentAt, namedPaths: claudeCallPaths(payload) };
}

function hookPlacement(payload, meta) {
  return { turn: payload.prompt_id, cwd: payload.cwd, checkout: meta.checkout, ...(meta.drain ? { drain: true } : {}) };
}

function isRerailClaudeCommand(entry) {
  return entry?.type === "command" && /claude-hook\.js/iu.test(`${entry.command ?? ""} ${JSON.stringify(entry.args ?? "")}`);
}

// Why a Claude Code hook never read its event, for a row whose event was not sent.
function claudeSendError(sentAt, sendError, timedOut) {
  if (sentAt !== undefined) return {};
  return { sendError: sendError ?? (timedOut ? "hook command timed out" : "event did not reach hook stdin") };
}

// How a Claude Code hook ended: its failure line, a timeout, a non-zero exit and whether it steered.
function claudeExitFields(failure, timedOut, code, stdout) {
  return {
    ...(failure === undefined ? {} : { err: failure }),
    ...(timedOut ? { to: true } : {}),
    ...(code !== 0 && !timedOut ? { code } : {}),
    ...(/additionalContext|systemMessage/.test(stdout) ? { steer: true } : {}),
  };
}

/** Spawns Claude Code's registered command hook, identical to load/sessions.mjs HookRunner. */
export class ClaudeHookRunner {
  #env;
  #timeoutMs;
  #record;
  #settingsFile;
  #settings = { mtimeMs: -1, value: {} };
  inflight = 0;

  constructor({ env, settingsFile, timeoutMs, record }) {
    this.#env = env;
    this.#settingsFile = settingsFile;
    this.#timeoutMs = timeoutMs;
    this.#record = record;
  }

  #registered(event) {
    try {
      const { mtimeMs } = statSync(this.#settingsFile);
      if (mtimeMs !== this.#settings.mtimeMs) {
        this.#settings = { mtimeMs, value: JSON.parse(readFileSync(this.#settingsFile, "utf8")) };
      }
    } catch {
      return undefined;
    }
    const groups = this.#settings.value.hooks?.[event] ?? [];
    return groups.flatMap(g => g.hooks ?? []).find(isRerailClaudeCommand);
  }

  run(payload, cwd, meta) {
    const lookupEvent = payload.hook_event_name === "Notification" ? "PreToolUse" : payload.hook_event_name;
    const entry = this.#registered(lookupEvent);
    if (entry === undefined) {
      return Promise.resolve({
        t: meta.at(),
        ms: 0,
        ok: true,
        sent: true,
        ev: payload.hook_event_name,
        s: meta.session,
        ...hookPlacement(payload, meta),
      });
    }
    this.inflight += 1;
    const clock = requestClock();
    return new Promise(resolveRun => {
      let stdout = "";
      let stderr = "";
      let timedOut = false;
      let sentAt;
      let sendError;
      const [file, args, shell] = Array.isArray(entry.args) ? [entry.command, entry.args, false] : [entry.command, [], true];
      const child = spawn(file, args, {
        cwd,
        env: { ...this.#env, ...(this.#settings.value.env ?? {}), CLAUDE_PROJECT_DIR: meta.projectDir },
        stdio: ["pipe", "pipe", "pipe"],
        windowsHide: true,
        shell,
      });
      const timer = setTimeout(() => {
        timedOut = true;
        child.kill("SIGKILL");
      }, Math.min(this.#timeoutMs, meta.timeoutMs ?? Infinity));
      child.stdout.on("data", chunk => { clock.reply(); stdout += chunk; });
      child.stderr.on("data", chunk => { stderr += chunk; });
      child.stdin.on("error", () => { sendError ??= "hook stdin closed before accepting the event"; });
      child.stdin.end(JSON.stringify(payload), error => {
        if (!error) {
          clock.sent();
          sentAt = meta.at();
        }
      });
      const finish = code => {
        clearTimeout(timer);
        this.inflight -= 1;
        const timing = clock.finish(sentAt !== undefined);
        const failure = /rerail hook: (.*)/.exec(stderr)?.[1]?.slice(0, 200);
        const ok = code === 0 && failure === undefined && !timedOut;
        const row = {
          ...dispatchPaths(payload, sentAt),
          ...hookPlacement(payload, meta),
          t: meta.at(),
          ...timing,
          ...claudeSendError(sentAt, sendError, timedOut),
          ev: payload.hook_event_name,
          tool: payload.tool_name,
          call: payload.tool_use_id,
          s: meta.session,
          ok,
          form: "command",
          ...hookFindingFields(stdout, ok, payload.hook_event_name),
          ...claudeExitFields(failure, timedOut, code, stdout),
        };
        this.#record(row);
        resolveRun(row);
      };
      child.once("error", () => { sendError = "could not start the hook command"; });
      child.once("close", code => finish(code ?? -1));
    });
  }
}

const psQuote = text => `'${String(text).replaceAll("'", "''")}'`;
const shQuote = text => `'${String(text).replaceAll("'", "'\\''")}'`;
const patchLines = (prefix, text) => text.replace(/\r\n/g, "\n").replace(/\n$/, "").split("\n").map(line => prefix + line).join("\n");

// The commands Codex's shell tool runs for each kind of call, in bash and in PowerShell; each takes quoted paths.
const BASH_SHELL = {
  quote: shQuote,
  read: file => `cat -- ${file}`,
  glob: root => `rg --files -g '*.py' ${root}`,
  write: file => `python scripts/report.py > ${file}`,
  edit: file => `sed -i 's/limit=/limit =/' ${file} && python -m pytest -q`,
  other: command => command,
};
const POWERSHELL = {
  quote: psQuote,
  read: file => `Get-Content -LiteralPath ${file}`,
  glob: root => `Get-ChildItem -LiteralPath ${root} -Filter '*.py' -Recurse -Name`,
  write: file => `python scripts/report.py | Set-Content -LiteralPath ${file}`,
  edit: file => `Add-Content -LiteralPath ${file} -Value '# touched by a command'; python -m pytest -q`,
  other: command => (command === "ls -la" ? "Get-ChildItem -Force" : command),
};

// A Bash call's command in the shell: the reference report write and rename edit, else the command itself.
function commandBody(shell, command) {
  const { write, edit } = referenceShellTarget(command);
  if (write) return shell.write(shell.quote(write));
  if (edit) return shell.edit(shell.quote(edit));
  return shell.other(command);
}

function shellBody(tool, input, cwd, win) {
  const shell = win ? POWERSHELL : BASH_SHELL;
  const q = shell.quote;
  if (tool === "Read") return shell.read(q(input.file_path));
  const root = q(input.path ?? cwd);
  if (tool === "Grep") return `rg -l ${q(input.pattern)} ${root}`;
  if (tool === "Glob") return shell.glob(root);
  return commandBody(shell, input.command);
}

function patchBody(tool, input) {
  const file = input.file_path;
  const body =
    tool === "Edit"
      ? `*** Update File: ${file}\n@@\n${patchLines("-", input.old_string)}\n${patchLines("+", input.new_string)}`
      : `*** Add File: ${file}\n${patchLines("+", input.content)}`;
  return `*** Begin Patch\n${body}\n*** End Patch`;
}

// Codex's own tool for a call: apply_patch for an edit or a write, else its shell, through bash -lc off Windows.
function codexTool(toolName, toolInput, cwd, win) {
  if (toolName === "Edit" || toolName === "Write") return { patch: true, name: "apply_patch", command: patchBody(toolName, toolInput) };
  const body = shellBody(toolName, toolInput, cwd, win);
  return { patch: false, name: "Bash", command: win ? body : `bash -lc ${shQuote(body)}` };
}

function codexResponse(patch, toolInput, toolResponse) {
  return patch
    ? `Success. Updated the following files:\n${toolInput.file_path}`
    : toolResponse.stdout ?? toolResponse.file?.content ?? toolResponse.filenames?.join("\n") ?? "";
}

export function codexLoadEvent(input, platform = process.platform) {
  const { prompt_id, tool_name, tool_input, tool_response, ...base } = input;
  const result = {
    ...base,
    ...(prompt_id ? { turn_id: prompt_id } : {}),
    model: "gpt-6.2-sol",
    permission_mode: "bypassPermissions",
  };
  if (!tool_name) return result;
  const tool = codexTool(tool_name, tool_input, input.cwd, platform === "win32");
  result.tool_name = tool.name;
  result.tool_input = { command: tool.command };
  if (tool_response !== undefined) result.tool_response = codexResponse(tool.patch, tool_input, tool_response);
  return result;
}

function commandFor(entry) {
  return process.platform === "win32" ? (entry.commandWindows ?? entry.command) : entry.command;
}

// The shell Codex runs a hook command in: Windows PowerShell on Windows, else bash -lc.
function codexShell(entry, env) {
  const ps = `${env.SystemRoot ?? env.SYSTEMROOT ?? "C:\\Windows"}\\System32\\WindowsPowerShell\\v1.0\\powershell.exe`;
  return process.platform === "win32" ? [ps, ["-NoProfile", "-Command", commandFor(entry)]] : ["bash", ["-lc", commandFor(entry)]];
}

// Why a Codex hook never read its event, for a row whose event was not sent.
function codexSendError({ failedToStart, timedOut, sent }) {
  if (!failedToStart && sent !== undefined) return {};
  return { sendError: failedToStart ? "could not start the hook shell" : timedOut ? "hook command timed out" : "event did not reach hook stdin" };
}

function codexFailure(ok, code, fault, failedToStart) {
  return !ok ? { code, err: (fault ?? (failedToStart ? "could not start the hook shell" : "hook command failed")).slice(0, 200) } : {};
}

function timeoutAndSteer(timedOut, stdout) {
  return {
    ...(timedOut ? { to: true } : {}),
    ...(/additionalContext|systemMessage/.test(stdout) ? { steer: true } : {}),
  };
}

// A Codex hook's row once its shell closed; `sentAt` is the time the event reached the hook, when it did.
function codexHookRow(run) {
  const { code, stdout, stderr, timedOut, failedToStart, sent, clock, event } = run;
  const fault = /rerail hook: ([^\r\n]*)/iu.exec(stderr)?.[1];
  const ok = code === 0 && !fault && !timedOut && !failedToStart;
  return {
    ...clock.finish(!failedToStart && sent !== undefined),
    ok,
    sentAt: failedToStart ? undefined : sent,
    ...hookFindingFields(stdout, ok, event),
    ...codexSendError(run),
    ...codexFailure(ok, code, fault, failedToStart),
    ...timeoutAndSteer(timedOut, stdout),
  };
}

/** Spawns Codex's registered command hook through PowerShell (Windows) or bash -lc (Linux). */
export class CodexHookRunner {
  inflight = 0;
  #env;
  #settingsFile;
  #timeoutMs;
  #record;
  #doc;

  constructor({ env, settingsFile, timeoutMs, record }) {
    this.#env = env;
    this.#settingsFile = settingsFile;
    this.#timeoutMs = timeoutMs;
    this.#record = record;
    this.#doc = JSON.parse(readFileSync(settingsFile, "utf8"));
  }

  // The event as Codex sends it; with no PostToolUseFailure hook registered, a failed call reaches PostToolUse.
  #payload(input) {
    const ev = input.hook_event_name;
    const payload = codexLoadEvent(input);
    if (ev === "PostToolUseFailure" && !this.#doc.hooks?.[ev]) {
      payload.hook_event_name = "PostToolUse";
      payload.tool_response = input.error;
      delete payload.error;
      delete payload.is_interrupt;
    }
    return payload;
  }

  #entry(ev, payload) {
    const event = ev === "Notification" ? "PreToolUse" : payload.hook_event_name;
    const entry = this.#doc.hooks?.[event]
      ?.flatMap(group => group.hooks ?? [])
      .find(h => h.type === "command" && /codex-hook\.js/iu.test(commandFor(h)));
    if (!entry) throw new Error(`No Rerail Codex command registered for ${event} in ${this.#settingsFile}`);
    return entry;
  }

  // Runs the hook command in its shell with the event on stdin; resolves with its row once the shell closes.
  #spawn(entry, payload, cwd, meta) {
    const clock = requestClock();
    const [file, args] = codexShell(entry, this.#env);
    const timeoutMs = Math.min(this.#timeoutMs, meta.timeoutMs ?? Infinity);
    return new Promise(resolveRun => {
      const run = { stdout: "", stderr: "", timedOut: false, failedToStart: false, sent: undefined, clock, event: payload.hook_event_name };
      const child = spawn(file, args, { cwd, env: this.#env, windowsHide: true, stdio: ["pipe", "pipe", "pipe"] });
      const timer = setTimeout(() => {
        run.timedOut = true;
        child.kill("SIGKILL");
      }, timeoutMs);
      child.stdout.on("data", b => { clock.reply(); run.stdout += b; });
      child.stderr.on("data", b => { run.stderr += b; });
      child.stdin.on("error", () => {});
      child.stdin.end(JSON.stringify(payload), error => {
        if (!error) {
          clock.sent();
          run.sent = meta.at();
        }
      });
      child.on("error", () => { run.failedToStart = true; });
      child.on("close", code => {
        clearTimeout(timer);
        resolveRun(codexHookRow({ ...run, code }));
      });
    });
  }

  async run(input, cwd, meta) {
    const ev = input.hook_event_name;
    if (ev === "SessionEnd" && !this.#doc.hooks?.[ev]) return { ms: 0, ok: true, sent: true };
    const payload = this.#payload(input);
    const entry = this.#entry(ev, payload);
    this.inflight += 1;
    try {
      const { sentAt, ...row } = await this.#spawn(entry, payload, cwd, meta);
      const result = {
        ...row,
        ...dispatchPaths(input, sentAt),
        ...hookPlacement(input, meta),
        t: meta.at(),
        ev,
        tool: payload.tool_name,
        call: payload.tool_use_id,
        s: meta.session,
        form: "command",
      };
      this.#record(result);
      return result;
    } finally {
      this.inflight -= 1;
    }
  }
}

export async function measureHookFloor(hooks, folder) {
  const times = [];
  for (let i = 0; i < 9; i += 1) {
    const row = await hooks.run(
      { hook_event_name: "Notification", session_id: "floor", cwd: folder },
      folder,
      { projectDir: folder, checkout: folder, session: -1, at: () => -1 },
    );
    times.push(row.ms);
  }
  return times.sort((a, b) => a - b)[4];
}

function text(rng, mean, cap, line) {
  const length = Math.min(cap, Math.round(exponential(rng, mean, 80)));
  let out = "";
  for (let i = 0; out.length < length; i += 1) out += `${line(i)}\n`;
  return out.slice(0, length);
}

const pendingWrites = new WeakMap();

async function withWrite(options, filePath, action) {
  if (!filePath) return action();
  const pending = pendingWrites.get(options) ?? new Map();
  pendingWrites.set(options, pending);
  const job = (pending.get(filePath) ?? Promise.resolve()).then(action);
  const settled = job.catch(() => undefined);
  pending.set(filePath, settled);
  try {
    return await job;
  } finally {
    if (pending.get(filePath) === settled) pending.delete(filePath);
  }
}

function prepareEdit(file, addition, seeded) {
  let original = "";
  try {
    original = readFileSync(file, "utf8");
  } catch {
    original = "";
  }
  const trimmed = original.trimEnd();
  const lines = trimmed.split("\n");
  const oldString = lines.at(-1);
  const newString = `${oldString}${addition}`;
  return {
    input: { file_path: file, old_string: oldString, new_string: newString, replace_all: false },
    fixture: seeded?.fixture,
    rules: seeded?.expected.map(line => ({ id: seeded.rule, line: lines.length + line })),
    apply: () => writeFileSync(file, `${trimmed.slice(0, trimmed.length - oldString.length)}${newString}\n`),
    response: () => ({
      filePath: file,
      oldString,
      newString,
      originalFile: original,
      replaceAll: false,
      userModified: false,
      structuredPatch: [{ oldStart: lines.length, oldLines: 1, newStart: lines.length, newLines: newString.split("\n").length, lines: [`-${oldString}`, `+${newString}`] }],
    }),
  };
}

export function placements(field, count) {
  const byName = name => field.repositories.find(repository => repository.name === name);
  const factory = byName("factory");
  const graph = byName("graph") ?? factory;
  const tool = byName("tool") ?? factory;
  const others = field.repositories.filter(repository => repository.name.startsWith("repo-"));
  const spot = (repository, cwd, checkout = cwd, role = "plain") => ({ repository, cwd, checkout, role });
  const cycle = [
    spot(factory, factory.main, factory.main, "lead"),
    spot(factory, field.scratchWork, factory.main, "lead"),
    spot(graph, graph.main, graph.main, "fleet"),
    spot(factory, factory.worktrees[0] ?? factory.main),
    spot(tool, tool.main),
    spot(factory, factory.main),
    spot(factory, factory.worktrees[Math.floor(factory.worktrees.length / 2)] ?? factory.main),
    spot(others[0] ?? factory, (others[0] ?? factory).main),
    spot(graph, graph.worktrees[0] ?? graph.main),
    spot(factory, field.scratchWork, factory.main, "lead"),
  ];
  return Array.from({ length: count }, (_, i) => cycle[i % cycle.length]);
}

function codeFiles(rng, repository, root, count) {
  const code = repository.files.filter(filePath => /\.(py|ts)$/u.test(filePath));
  return Array.from({ length: count }, () => join(root, pick(rng, code)));
}

// The worktrees a lead session also edits in, drawn from its repository's.
function crossRootsOf(rng, place, options) {
  const { worktrees } = place.repository;
  return place.role === "lead" && worktrees.length > 0
    ? Array.from({ length: Math.min(options.crossWorktrees, worktrees.length) }, () => pick(rng, worktrees))
    : [];
}

// A fleet session runs the fleet's streams and think time; every other session runs a lead session's.
function paceOf(place, options) {
  const fleet = place.role === "fleet" && options.fleetStreams > 0;
  return fleet
    ? { streams: options.fleetStreams, thinkMs: options.fleetThinkMs }
    : { streams: options.streams, thinkMs: options.thinkMs };
}

export function buildSessionSpecs(options, field, transcriptDir) {
  return placements(field, options.sessions).map((place, index) => {
    const rng = random(options.seed + 1000 * (index + 1));
    const hex = (n => n.toString(16).padStart(8, "0"))(Math.floor(rng() * 0xffffffff));
    const crossRoots = crossRootsOf(rng, place, options);
    return {
      index,
      rng,
      cwd: place.cwd,
      checkout: place.checkout,
      transcriptDir,
      role: place.role,
      files: codeFiles(rng, place.repository, place.checkout, 40),
      crossRoots,
      crossFiles: crossRoots.flatMap(root => codeFiles(rng, place.repository, root, 5)),
      crossShare: crossRoots.length > 0 ? options.crossShare : 0,
      ...paceOf(place, options),
      id: `${hex}-load-4000-8000-${String(index).padStart(12, "0")}`,
    };
  });
}

export class Session {
  constructor(context, spec) {
    this.context = context;
    this.spec = spec;
    this.rng = spec.rng;
    this.calls = 0;
    this.prompts = 0;
    this.base = {
      session_id: spec.id,
      transcript_path: join(spec.transcriptDir, `${spec.id}.jsonl`),
      cwd: spec.cwd,
      permission_mode: "default",
    };
  }

  async hook(event, extra = {}, timing = {}) {
    const row = await this.context.hooks.run(
      { ...this.base, hook_event_name: event, ...extra },
      this.spec.cwd,
      { projectDir: this.spec.cwd, checkout: this.spec.checkout, session: this.spec.index, at: this.context.at, ...timing },
    );
    if (this.observation && row?.ok && row.findings?.length) {
      this.observation.answers.push({ ...row, order: ++this.observation.order });
    }
    return row;
  }

  #prompt() {
    this.prompts += 1;
    this.promptId = `${this.spec.id.slice(0, 8)}-prompt-${this.prompts}`;
    this.turnLength = Math.round(exponential(this.rng, this.context.options.turnCalls, 5));
    this.turnCalls = 0;
    return {
      event: "UserPromptSubmit",
      extra: {
        prompt_id: this.promptId,
        prompt: text(this.rng, 400, 3000, i => `Please continue with step ${i} of the plan and keep the tests green.`),
      },
    };
  }

  #stop() {
    return {
      event: "Stop",
      extra: {
        stop_hook_active: false,
        prompt_id: this.promptId,
        last_assistant_message: text(this.rng, 600, 4000, i => `Done with item ${i}; the suite passes.`),
      },
    };
  }

  // One tool call on the stream; on the first stream the turn's last call also ends the turn. True when it did.
  #callStep(steps, at, stream) {
    this.calls += 1;
    const tool = weighted(this.rng, TOOL_MIX);
    const id = `toolu_load${this.spec.index}x${this.calls}`;
    steps.push({ at, stream, id, tool, turn: this.promptId, call: this.#tool(tool) });
    if (stream !== 0 || ++this.turnCalls < this.turnLength) return false;
    steps.push({ at, stream, ...this.#stop() });
    return true;
  }

  // When the stream acts next: a short pause before the first stream's next prompt, else a think time.
  #nextAt(at, stream, promptNext) {
    return at + (stream === 0 && promptNext ? 2_000 + this.rng() * 8_000 : exponential(this.rng, this.spec.thinkMs, 500));
  }

  plan(durationMs, offsetMs = 0) {
    const first = this.#prompt();
    const next = Array.from({ length: this.spec.streams }, () => offsetMs + this.rng() * this.spec.thinkMs);
    const steps = [];
    let promptNext = false;
    while (next.length && Math.min(...next) < durationMs) {
      const at = Math.min(...next);
      const stream = next.indexOf(at);
      if (stream === 0 && promptNext) {
        steps.push({ at, stream, ...this.#prompt() });
        promptNext = false;
      } else if (this.#callStep(steps, at, stream)) {
        promptNext = true;
      }
      next[stream] = this.#nextAt(at, stream, promptNext);
    }
    const last = this.#stop();
    return { offset: offsetMs, first, steps, last };
  }

  async replay(plan, t0, deadline, { drainMs, seedCutoffMs }) {
    const { sleep, now = Date.now, signal } = this.context;
    const cutoff = deadline - seedCutoffMs;
    this.observation = { breaks: [], answers: [], order: 0 };
    const wait = async at => {
      const ms = Math.max(0, t0 + at - now());
      if (Number.isFinite(ms) && ms > 0) await sleep(ms);
      signal?.throwIfAborted();
    };
    const ordinary = (event, extra) => this.hook(event, extra, { timeoutMs: OTHER_HOOK_MS });
    await wait(plan.offset);
    const beganAt = this.context.at();
    const start = await ordinary("SessionStart", { source: "startup", model: "claude-opus" });
    const answerMs = now();
    const answeredAt = this.context.at();
    const noteAt = start?.startNote === true ? answeredAt : null;
    const opening = { beganAt, answeredAt, noteAt };
    const shift = noteAt !== null ? answerMs - t0 - plan.offset : 0;
    await ordinary(plan.first.event, plan.first.extra);
    let turn = plan.first.extra.prompt_id;

    await Promise.all(
      Array.from({ length: this.spec.streams }, async (_, stream) => {
        for (const step of plan.steps.filter(s => s.stream === stream)) {
          await wait(step.at + shift);
          if (step.call) {
            const limit = Math.min(deadline + SEND_LIMIT_MS, t0 + step.at + shift + SEND_LIMIT_MS);
            const seed = () => now() < cutoff && noteAt !== null;
            await this.#sendStep(step, () => turn, { now, limit, seed, signal }, opening);
          } else {
            if (step.event === "UserPromptSubmit") turn = step.extra.prompt_id;
            await ordinary(step.event, { ...step.extra, prompt_id: turn });
          }
        }
      }),
    );

    await wait(deadline - t0);
    await ordinary(plan.last.event, { ...plan.last.extra, prompt_id: turn });
    const drained = await this.#drain(deadline, drainMs);
    await this.hook("SessionEnd", { reason: "other" }, { drain: drained, timeoutMs: OTHER_HOOK_MS });
  }

  // True when there is nothing to drain: no planted break, no drain time, the drain's end passed, or the run stopped.
  #skipDrain(end, drainMs) {
    const { now = Date.now, signal } = this.context;
    return !this.observation?.breaks.length || drainMs <= 0 || now() >= end || signal?.aborted;
  }

  // One inspecting call every DRAIN_STEP_MS while a planted break is still unanswered and the drain lasts.
  async #drainCalls({ turn, deadline, end, pending, send }) {
    const { now = Date.now, sleep } = this.context;
    let next = deadline;
    for (let n = 0; next < end && now() < end && pending(); n += 1) {
      if (next > now()) await sleep(next - now());
      if (!pending()) break;
      const pair = {
        prompt_id: turn,
        tool_use_id: `toolu_drain${this.spec.index}x${n}`,
        tool_name: "Bash",
        tool_input: { command: "git status --short", description: "Inspect the checkout" },
      };
      await send("PreToolUse", pair);
      await send("PostToolUse", { ...pair, tool_response: { stdout: "", stderr: "", interrupted: false } });
      next = Math.max(next + DRAIN_STEP_MS, deadline + Math.ceil((now() - deadline) / DRAIN_STEP_MS) * DRAIN_STEP_MS);
    }
  }

  async #drain(deadline, drainMs) {
    const observation = this.observation;
    const { now = Date.now, signal } = this.context;
    const end = deadline + drainMs;
    if (this.#skipDrain(end, drainMs)) return false;
    const pending = () => countSteers(observation.breaks, observation.answers, process.platform).counts.never > 0;
    if (!pending()) return false;
    const send = (event, extra) => now() < end && !signal?.aborted && this.hook(event, extra, { drain: true, timeoutMs: Math.max(1_000, end - now()) });
    const turn = `${this.spec.id.slice(0, 8)}-drain`;
    await send("UserPromptSubmit", { prompt_id: turn, prompt: "Check for any remaining findings." });
    await this.#drainCalls({ turn, deadline, end, pending, send });
    await send("Stop", { prompt_id: turn, stop_hook_active: false, last_assistant_message: "Finished checking." });
    return true;
  }

  async #sendStep(step, turn, { now, limit, seed, signal }, opening) {
    if (signal?.aborted || now() >= limit) return;
    const send = async (event, payload) => {
      if (signal?.aborted || now() >= limit) return null;
      return this.hook(event, payload, { timeoutMs: Math.max(1_000, limit - now()) });
    };
    try {
      await this.#toolCall(step, turn, { seed, send }, opening);
    } catch {
      // Keep the remaining streams running even if a single call hits an error.
    }
  }

  #skipBreak(step, reason) {
    this.context.recordSkippedBreak?.({
      s: this.spec.index,
      call: step.id,
      path: step.call.writePath,
      reason,
      t: this.context.at(),
    });
  }

  #recordBreak(broken) {
    if (this.observation) this.observation.breaks.push({ ...broken, order: ++this.observation.order });
    this.context.recordBreak?.(broken);
  }

  // Records the call's write, the break it planted, and a break it could not plant with the reason.
  #recordCall({ call, step, write, effect, opening }) {
    if (write.path && effect !== false) this.context.recordWrite?.({ ...write, effect: step.call.writeEffect });
    if (call.rules) this.#recordBreak({ ...write, rules: call.rules, fixture: call.fixture, ruleState: call.ruleState, opening });
    if (call.skipped) this.#skipBreak(step, opening.noteAt === null ? "start note not observed" : call.skipped);
  }

  async #toolCall(step, activeTurn, window, opening) {
    const action = async () => {
      const call = (await step.call.ready?.(window.seed)) ?? step.call;
      const extra = { tool_name: step.tool, tool_input: call.input, tool_use_id: step.id };
      await window.send("PreToolUse", { ...extra, prompt_id: activeTurn() });
      if (call.rules && !window.seed()) {
        this.#skipBreak(step, "window cutoff");
        return { ...extra, prompt_id: activeTurn(), error: "Seeded edit did not run: load window cutoff", is_interrupt: false };
      }
      const effect = call.apply?.();
      const writeAtMs = Date.now();
      const turn = activeTurn();
      const write = {
        s: this.spec.index,
        sessionId: this.spec.id,
        call: step.id,
        turn,
        tool: step.tool,
        path: step.call.writePath,
        checkout: step.call.checkout ?? this.spec.checkout,
        t: this.context.at(),
        atMs: writeAtMs,
      };
      this.#recordCall({ call, step, write, effect, opening });
      return { ...extra, prompt_id: turn, tool_response: call.response(effect) };
    };
    const answer = await withWrite(this.context.options, step.call.writePath, action);
    await window.send(answer.error === undefined ? "PostToolUse" : "PostToolUseFailure", answer);
  }

  #target() {
    const { checkout, files, crossRoots, crossFiles, crossShare } = this.spec;
    if (crossRoots.length > 0 && this.rng() < crossShare) {
      const i = Math.floor(this.rng() * crossFiles.length);
      return { root: crossRoots[Math.floor(i / (crossFiles.length / crossRoots.length))] ?? crossRoots[0], file: crossFiles[i] };
    }
    return { root: checkout, file: pick(this.rng, files) };
  }

  // An appending edit; with the violation share it plants the file's rule once the call is ready to run.
  #edit() {
    const { file, root } = this.#target();
    const rule = this.rng() < this.context.options.violationShare ? breakRuleId(file, root) : undefined;
    const name = `LOAD_${this.spec.index}_${this.calls}`;
    const clean = file.endsWith(".ts") ? `\nexport const ${name} = ${this.calls};` : `\n${name} = ${this.calls}`;
    return {
      input: { file_path: file, clean, rule },
      writePath: file,
      writeEffect: "append",
      checkout: root,
      ready: async canSeed => {
        if (!rule) return prepareEdit(file, clean);
        const outside = ruleState => ({ ...prepareEdit(file, clean), ruleState, skipped: "window cutoff" });
        if (!canSeed()) return outside({ id: rule, status: "not-checked" });
        const { ruleState, source, reason } = await eligibleFixture(this.context, root, file);
        if (!canSeed()) return outside(ruleState);
        return {
          ...prepareEdit(file, source?.addition ?? clean, source),
          ruleState,
          skipped: source ? undefined : reason ?? ruleState.status,
        };
      },
    };
  }

  #write() {
    const targetRoot = this.#target().root;
    const file = join(targetRoot, "src", `load_${this.spec.index}`, `w_${this.calls % 12}.py`);
    const content = text(this.rng, 1500, 6000, i => `def written_${i}(value):\n    return value + ${i}\n`);
    return {
      input: { file_path: file, content },
      writePath: file,
      writeEffect: "replace",
      checkout: targetRoot,
      apply: () => {
        mkdirSync(dirname(file), { recursive: true });
        writeFileSync(file, content);
      },
      response: () => ({ type: "create", filePath: file, content, structuredPatch: [] }),
    };
  }

  #tool(toolName) {
    const rng = this.rng;
    const { checkout, files } = this.spec;
    if (toolName === "Edit") return this.#edit();
    if (toolName === "Write") return this.#write();
    if (toolName === "Bash") return this.#bash();
    if (toolName === "Read") return this.#read(pick(rng, files));
    const sample = Array.from({ length: 20 }, () => pick(rng, files));
    if (toolName === "Grep") {
      return {
        input: { pattern: "def \\w+_step", path: checkout, output_mode: "files_with_matches" },
        response: () => ({ mode: "files_with_matches", filenames: sample, numFiles: sample.length }),
      };
    }
    return {
      input: { pattern: "**/*.py", path: checkout },
      response: () => ({ filenames: sample, durationMs: 14, numFiles: sample.length, truncated: false }),
    };
  }

  #read(file) {
    return {
      input: { file_path: file },
      response: () => {
        let content = "";
        try {
          content = readFileSync(file, "utf8").slice(0, 8000);
        } catch {
          content = "";
        }
        const lines = content.split("\n").length;
        return { type: "text", file: { filePath: file, content, numLines: lines, startLine: 1, totalLines: lines } };
      },
    };
  }

  #bash() {
    const rng = this.rng;
    const { checkout } = this.spec;
    const roll = rng();
    const stdout = text(rng, 2500, 30000, i => `tests/pkg_${i % 9}/test_mod_${i % 25}.py::test_step_${i % 6} PASSED [${i % 100}%]`);
    const response = () => ({ stdout, stderr: "", interrupted: false, isImage: false });
    if (roll < 0.15) {
      const { file, root } = this.#target();
      const call = this.calls;
      return {
        input: { command: `sed -i 's/limit=/limit =/' ${file} && python -m pytest -q`, description: "Apply the rename and run the tests" },
        writePath: file,
        writeEffect: "append",
        checkout: root,
        apply: () => {
          try {
            appendFileSync(file, `# touched by a command ${call}\n`);
          } catch {
            return false;
          }
        },
        response,
      };
    }
    if (roll < 0.25) {
      const ignored = rng() < 0.5;
      const file = join(checkout, ignored ? "out" : "notes", `load_${this.spec.index}_${this.calls % 8}.txt`);
      return {
        input: { command: `python scripts/report.py > ${file}`, description: "Write the report" },
        writePath: file,
        writeEffect: "replace",
        checkout,
        apply: () => {
          mkdirSync(dirname(file), { recursive: true });
          writeFileSync(file, stdout);
        },
        response,
      };
    }
    const command = pick(rng, [
      "git status --short",
      "python -m pytest tests/pkg_01 -q",
      "rg -n 'def ' src",
      "ls -la",
      "git log --oneline -5",
      "git diff --stat",
    ]);
    return { input: { command, description: "Inspect the checkout" }, response };
  }
}
