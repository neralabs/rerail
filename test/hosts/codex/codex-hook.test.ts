import { execFileSync } from "node:child_process";
import { createHash, randomUUID } from "node:crypto";
import { existsSync } from "node:fs";
import { mkdir, readFile, realpath, writeFile } from "node:fs/promises";
import { basename, dirname, join, resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { CallEffect } from "../../../src/engine/index.js";
import { type AdapterDelivery, codeRuleSchema, conflictNote, HOOK_FAILURES_FILE, NativeCodeRuleEnforcer, type RerailEventLoop, sessionStartNote, SqliteAuditStore } from "../../../src/engine/index.js";
import { codexCallEffect, codexHookEvents, codexToolName } from "../../../src/hosts/codex/codex-event-adapter.js";
import { codexHookOutput, handleCodexEvent } from "../../../src/hosts/codex/codex-hook-adapter.js";
import { runCodexHook } from "../../../src/hosts/codex/codex-hook.js";
import { bindSteerReceipt, hostShell, offHereLine, pendingPath, withSessionLock, type HookInput, type HookOptions } from "../../../src/harness/index.js";
import { RerailRuntime } from "../../../src/runtime/index.js";
import { dashboardOrigin, presentedSessionNoteRules } from "../../../src/presentation/index.js";
import { rewrittenAsScrubbed } from "../../support/ledger/scrubbed-record.js";
import { answering, countingDaemon, hookOptions, scriptedLoop, serveText, temporaryDirectories, sessionDatabaseQuery, eventRows, testEmbedder } from "../../support/hook-events.js";
import { testCodeRuleCatalog } from "../../support/repository-rules.js";
import { startTestRepository, stopTestRepository } from "../../support/started-repository.js";
import { gitRepository } from "../../support/repository-setup.js";
import { editSteer, steeredRules } from "../../support/steers.js";
import { stubUserHome } from "../../support/user-home.js";

/** Resolves once `acquireLock` sees `EEXIST` on `path`, proving a contender reached the held lock file. */
const lockContended = vi.hoisted(() => ({ path: undefined as string | undefined, onContended: undefined as (() => void) | undefined }));
vi.mock("node:fs/promises", async () => {
  const actual = await vi.importActual<typeof import("node:fs/promises")>("node:fs/promises");
  return {
    ...actual,
    writeFile: async (...args: Parameters<typeof actual.writeFile>) => {
      try {
        return await actual.writeFile(...args);
      } catch (error) {
        if (args[0] === lockContended.path && (error as NodeJS.ErrnoException).code === "EEXIST") lockContended.onContended?.();
        throw error;
      }
    },
  };
});

const temporaryDirectory = temporaryDirectories("rerail-codex-hook-");
afterEach(() => {
  lockContended.path = undefined;
  lockContended.onContended = undefined;
  vi.unstubAllEnvs();
});

/** Words no other place in a case writes: a shell patch call's id, which a parser's message quotes. */
const PATCH_MARK = ["Vb3Qm8", "Tz5Rk2Lw"].join("");

/** A file of waiting shell patch calls left with no bytes, by a write cut short, by a hand edit, or by a writer of another shape. */
const damagedPatches: Array<{ damage: string; why: string; damaged: (text: string) => string }> = [
  { damage: "no bytes", why: "is not valid JSON", damaged: () => "" },
  { damage: "a write cut short", why: "is not valid JSON", damaged: text => text.slice(0, text.indexOf(PATCH_MARK) + 6) },
  { damage: "a hand edit", why: "is not valid JSON", damaged: text => text.replace(`"${PATCH_MARK}`, `#${PATCH_MARK}`) },
  { damage: "an object", why: "is valid JSON but not in the format Rerail writes", damaged: () => JSON.stringify({ [PATCH_MARK]: true }) },
];

/** The file beside the session's held steers where its hooks keep Codex's shell patch calls waiting for their result. */
function waitingPatches(storageRoot: string, sessionId: string): string {
  const held = pendingPath(storageRoot, "codex", sessionId);
  return join(dirname(held), `${basename(held, ".json")}.patches`);
}

function delivery(requested: AdapterDelivery["requested"], content: string, ruleIds: readonly string[] = [], rules = steeredRules(ruleIds)): AdapterDelivery {
  return { sessionId: "codex-session", requested, mechanism: "additional-context", content, ruleIds, rules };
}

describe("Codex one-shot hook", () => {
  it("persists the documented hook lifecycle into the SQLite session store across separate hook processes", async () => {
    const root = await temporaryDirectory();
    const options = hookOptions(root);
    const common = { session_id: "codex-session", cwd: root, transcript_path: null, model: "gpt-5-codex", permission_mode: "default" };

    const note = sessionStartNote(await dashboardOrigin(root), "codex", "codex-session", await presentedSessionNoteRules({ host: "codex", sessionId: "codex-session", cwd: root }));
    expect(await runCodexHook({ ...common, hook_event_name: "SessionStart", source: "startup" }, options)).toEqual({
      hookSpecificOutput: { hookEventName: "SessionStart", additionalContext: note },
    });
    expect(await runCodexHook({ ...common, hook_event_name: "UserPromptSubmit", turn_id: "t1", prompt: "Refactor auth" }, options)).toEqual({});
    expect(await runCodexHook({
      ...common,
      hook_event_name: "PreToolUse",
      turn_id: "t1",
      tool_name: "Bash",
      tool_use_id: "call-1",
      tool_input: { command: "ls" },
    }, options)).toEqual({});
    expect(await runCodexHook({
      ...common,
      hook_event_name: "Stop",
      turn_id: "t1",
      stop_hook_active: false,
      last_assistant_message: "Done.",
    }, options)).toEqual({});

    expect(eventRows(root, ["session-start", "user-prompt", "call", "assistant-message", "turn-end"])).toEqual([
      ["codex-session:session-start:startup", "session-start"],
      ["codex-session:prompt:t1", "user-prompt"],
      ["codex-session:tool-call:call-1", "call"],
      ["codex-session:assistant:t1", "assistant-message"],
      ["codex-session:turn:t1", "turn-end"],
    ]);
  });

  it("ignores hook events the adapter does not model without touching storage", async () => {
    const root = await temporaryDirectory();
    const output = await runCodexHook(
      { session_id: "codex-session", cwd: root, hook_event_name: "PreCompact", turn_id: "t1", trigger: "auto" },
      hookOptions(root),
    );
    expect(output).toEqual({});
    expect(sessionDatabaseQuery(root, "SELECT session_id FROM sessions")).toEqual([]);
  });

  it("does not start or record hook activity where Rerail is not started", async () => {
    const root = await temporaryDirectory({ started: false });
    const start = { session_id: "codex-session", cwd: root, hook_event_name: "SessionStart", source: "startup" };

    expect(await runCodexHook(start, hookOptions(root))).toEqual({});
    await expect(readFile(join(root, "rerail.sqlite"))).rejects.toMatchObject({ code: "ENOENT" });

    startTestRepository(root, hookOptions(root).databasePath);
    stopTestRepository(root, hookOptions(root).databasePath);
    expect(await runCodexHook(start, hookOptions(root))).toEqual({});
    expect(sessionDatabaseQuery(root, "SELECT session_id FROM sessions")).toEqual([]);
  });

  it("says once, at a session's start, that Rerail is off in a Git repository nobody ever started it in, writing nothing", async () => {
    const root = await temporaryDirectory({ started: false });
    const { databasePath } = hookOptions(root);
    const repository = gitRepository(join(root, "acme-api"));
    const nested = join(repository, "src");
    await mkdir(nested);
    const common = { session_id: "codex-session", cwd: nested };
    const start = { ...common, hook_event_name: "SessionStart", source: "startup" };

    expect(await runCodexHook(start, hookOptions(root))).toEqual({ systemMessage: "Rerail ○ off in this repo · $rerail-start turns it on · $rerail-stop hides this note" });
    await expect(readFile(databasePath!)).rejects.toMatchObject({ code: "ENOENT" });
    // Only the start says it: every later hook of the session stays silent.
    expect(await runCodexHook({ ...common, hook_event_name: "UserPromptSubmit", turn_id: "t1", prompt: "Refactor auth" }, hookOptions(root))).toEqual({});
    // A resumed, compacted or forked session starts again without saying it again; a cleared one, or one with no source, says it.
    for (const source of ["compact", "resume", "fork"]) expect(await runCodexHook({ ...start, source }, hookOptions(root))).toEqual({});
    expect(await runCodexHook({ ...start, source: "clear" }, hookOptions(root))).toEqual({ systemMessage: offHereLine("codex") });
    expect(await runCodexHook({ ...common, hook_event_name: "SessionStart" }, hookOptions(root))).toEqual({ systemMessage: offHereLine("codex") });

    // Another repository started in the same database leaves this one never started.
    startTestRepository(gitRepository(join(root, "acme-web")), databasePath);
    expect(await runCodexHook(start, hookOptions(root))).toEqual({ systemMessage: offHereLine("codex") });
    expect(sessionDatabaseQuery(root, "SELECT session_id FROM sessions")).toEqual([]);
  });

  it("stays silent at a session's start in a repository the person stopped, outside Git, and in the home folder", async () => {
    const root = await temporaryDirectory({ started: false });
    const { databasePath } = hookOptions(root);
    const startIn = (cwd: string) => runCodexHook({ session_id: "codex-session", cwd, hook_event_name: "SessionStart", source: "startup" }, hookOptions(root));

    expect(await startIn(root)).toEqual({});

    const stopped = gitRepository(join(root, "acme-api"));
    startTestRepository(stopped, databasePath);
    stopTestRepository(stopped, databasePath);
    expect(await startIn(stopped)).toEqual({});

    const home = gitRepository(join(root, "me"));
    stubUserHome(home);
    expect(await startIn(home)).toEqual({});
  });


  it("answers {} on stdout and exits cleanly when stdin is malformed or a hook after the session's start fails", async () => {
    const root = await temporaryDirectory();
    // The runtime failures below read the default database, so the repository is started there too.
    startTestRepository(root);
    const serve = (stdin: string, options: HookOptions) => serveText(input => runCodexHook(input, options), stdin);
    const unreachable = { storageRoot: join(root, "sessions"), kernelSocketPath: join(root, "missing-engine.sock") };

    const malformed = await serve("[]", hookOptions(root));
    expect(JSON.parse(malformed.stdout)).toEqual({});
    expect(malformed.stderr).toMatch(/^rerail hook: /);

    const toolFailure = await serve(JSON.stringify({
      hook_event_name: "PostToolUse", session_id: "s", cwd: root, turn_id: "t", tool_name: "Bash", tool_use_id: "c", tool_response: "ok",
    }), unreachable);
    expect(JSON.parse(toolFailure.stdout)).toEqual({});
    expect(toolFailure.stderr).toMatch(/^rerail hook: /);
  });

  it("tells the person once, when the session starts, that Rerail is not running, since Codex has no footer", async () => {
    const root = await temporaryDirectory();
    startTestRepository(root);
    const start = await serveText(input => runCodexHook(input, { storageRoot: join(root, "sessions"), kernelSocketPath: join(root, "missing-engine.sock") }),
      JSON.stringify({ hook_event_name: "SessionStart", session_id: "s", cwd: root, source: "startup" }));
    expect(JSON.parse(start.stdout)).toEqual({ systemMessage: "Rerail ✕ not running · start it with: rerail daemon start" });
  });

  it("shows one plain line per steered rule with the link printed", () => {
    const linked = (id: string) => delivery("steer", editSteer(id, `Fix ${id}.`), [id], steeredRules([id], "http://127.0.0.1:4791/"));
    expect(codexHookOutput("PostToolUse", [linked("a"), linked("b")])).toMatchObject({
      systemMessage: "◆ Rerail · a  steered  ·  why? → http://127.0.0.1:4791/#rule/a\n◆ Rerail · b  steered  ·  why? → http://127.0.0.1:4791/#rule/b",
    });
  });

  it("shows the person a plain line for a conflict a note surfaces, with its card's link printed", () => {
    const note = conflictNote({ file: "src/model.ts", peer: "jdoe/shape", author: null, summary: "SQLite stays the system of record", pullRequest: false });
    const conflict = { id: "conflict:overlap:abc:12345678", text: "your edit overlaps jdoe/shape: model.ts", url: "http://127.0.0.1:4791/#merge?conflict=conflict:overlap:abc:12345678" };
    expect(codexHookOutput("PostToolUse", [{ ...delivery("steer", note), conflict }])).toEqual({
      systemMessage: "◆ Rerail · your edit overlaps jdoe/shape: model.ts  ·  open → http://127.0.0.1:4791/#merge?conflict=conflict:overlap:abc:12345678",
      hookSpecificOutput: { hookEventName: "PostToolUse", additionalContext: note },
    });
    expect(note).toContain("End your final message with one line telling the user which branch overlaps and what you did.");
  });

  it("builds the session note and a steer's link from the daemon's answer, asking it nothing more, and reads an older daemon after it", async () => {
    const root = await temporaryDirectory();
    const daemon = await countingDaemon(join(root, "home"));
    try {
      const common = { session_id: "codex-session", cwd: root };
      const dashboard = "http://127.0.0.1:4791/?repository=clone%3Aapp&checkout=%2Fwork%2Fapp";
      const sessionNote = { setUp: false as const };
      const start = await handleCodexEvent({ ...common, hook_event_name: "SessionStart", source: "startup" }, answering(scriptedLoop({}), { dashboard, sessionNote }), join(root, "sessions"));
      expect(start).toEqual({ hookSpecificOutput: { hookEventName: "SessionStart", additionalContext: sessionStartNote(dashboard, "codex", "codex-session", sessionNote) } });

      const steer = [delivery("steer", editSteer("acme:no-print", "Remove print."), ["acme:no-print"])];
      const result = { ...common, hook_event_name: "PostToolUse", turn_id: "t1", tool_name: "Bash", tool_response: "ok" };
      const linked = await handleCodexEvent({ ...result, tool_use_id: "call-1" }, answering(scriptedLoop({ result: steer }), { dashboard }), join(root, "sessions"));
      expect(JSON.stringify(linked)).toContain(`${dashboard}#rule/acme%3Ano-print`);
      expect(daemon.requests).toEqual([]);

      // A daemon older than these facts answers without them: the hook reads the dashboard from it, as before.
      const older = await handleCodexEvent({ ...result, tool_use_id: "call-2" }, scriptedLoop({ result: steer }), join(root, "sessions"));
      expect(JSON.stringify(older)).toContain(`${daemon.origin}#rule/acme%3Ano-print`);
      expect(daemon.requests).toContain("/api/repository");
    } finally {
      await daemon.close();
    }
  });

  it("links a steer it holds at Stop with the answer that found it, so the next prompt's hook asks the daemon nothing after its answer", async () => {
    const root = await temporaryDirectory();
    const daemon = await countingDaemon(join(root, "home"));
    try {
      const common = { session_id: "codex-session", cwd: root };
      const dashboard = `${daemon.origin}?repository=clone%3Aapp&checkout=%2Fwork%2Fapp`;
      const steer = [delivery("steer", editSteer("acme:no-print", "Remove print."), ["acme:no-print"])];
      await handleCodexEvent({ ...common, hook_event_name: "Stop", turn_id: "t1", last_assistant_message: "Done." }, answering(scriptedLoop({ "turn-end": steer }), { dashboard }), join(root, "sessions"));

      // The prompt's answer links nothing of its own, so it carries no dashboard.
      const prompt = await handleCodexEvent({ ...common, hook_event_name: "UserPromptSubmit", turn_id: "t2", prompt: "next" }, scriptedLoop({}), join(root, "sessions"));
      expect(JSON.stringify(prompt)).toContain(`${dashboard}#rule/acme%3Ano-print`);
      expect(daemon.requests).toEqual([]);
    } finally {
      await daemon.close();
    }
  });

  it("routes steer and block deliveries through additionalContext or the pending file, never a Stop block", async () => {
    const root = await temporaryDirectory();
    const storageRoot = join(root, "sessions");
    const common = { session_id: "codex-session", cwd: root };

    const startLoop = scriptedLoop({ "session-start": [delivery("steer", "Read the conventions."), delivery("log", "hidden")] });
    expect(await handleCodexEvent({ ...common, hook_event_name: "SessionStart", source: "startup" }, startLoop, storageRoot)).toEqual({
      hookSpecificOutput: {
        hookEventName: "SessionStart",
        additionalContext: `${sessionStartNote(await dashboardOrigin(root), "codex", "codex-session", await presentedSessionNoteRules({ host: "codex", sessionId: "codex-session", cwd: root }))}\n\nRead the conventions.`,
      },
    });

    const toolLoop = scriptedLoop({
      result: [delivery("steer", "Generated file."), delivery("block", "Run the tests."), delivery("log", "Recorded only.")],
    });
    expect(await handleCodexEvent({
      ...common,
      hook_event_name: "PostToolUse",
      turn_id: "t1",
      tool_name: "Bash",
      tool_use_id: "call-1",
      tool_response: "ok",
    }, toolLoop, storageRoot)).toEqual({
      hookSpecificOutput: { hookEventName: "PostToolUse", additionalContext: "Generated file.\n\nRun the tests." },
    });

    const stopLoop = scriptedLoop({ "turn-end": [delivery("steer", "Deferred steer."), delivery("block", "Deferred block.")] });
    expect(await handleCodexEvent({
      ...common,
      hook_event_name: "Stop",
      turn_id: "t1",
      last_assistant_message: "Done.",
    }, stopLoop, storageRoot)).toEqual({});
    expect(stopLoop.events.map(event => event.kind)).toEqual(["assistant-message", "turn-end"]);

    // Codex adds UserPromptSubmit's context as a developer message of its own, so a held steer goes out there.
    expect(await handleCodexEvent(
      { ...common, hook_event_name: "UserPromptSubmit", turn_id: "t2", prompt: "next" },
      scriptedLoop({}),
      storageRoot,
    )).toEqual({ hookSpecificOutput: { hookEventName: "UserPromptSubmit", additionalContext: "Deferred steer.\n\nDeferred block." } });

    expect(await handleCodexEvent({ ...common, hook_event_name: "Stop", turn_id: "t2", last_assistant_message: "Done." }, scriptedLoop({}), storageRoot)).toEqual({});
    expect(codexHookOutput("SessionEnd", [delivery("steer", "ignored")])).toEqual({});
  });

  it("holds a turn-end steer, line and all, for the next message, and counts it when its block reaches the agent", async () => {
    const root = await temporaryDirectory();
    const storageRoot = join(root, "sessions");
    const common = { session_id: "codex-session", cwd: root };
    const receipts: Array<readonly string[]> = [];
    const serve = async (input: HookInput, loop: RerailEventLoop) => JSON.parse((await serveText(
      parsed => handleCodexEvent(parsed, loop, storageRoot).then(output => bindSteerReceipt(output, (_receipt, ruleIds) => { receipts.push(ruleIds); })),
      JSON.stringify(input),
    )).stdout) as unknown;
    const late = [delivery("steer", editSteer("a", "Fix a."), ["a"]), delivery("steer", editSteer("b", "Fix b."), ["b"])];

    expect(await serve({ ...common, hook_event_name: "Stop", turn_id: "t1", last_assistant_message: "Done." }, scriptedLoop({ "turn-end": late }))).toEqual({});
    expect(receipts).toEqual([]);

    // Without a daemon the rules stay unlinked, so each line is the header alone.
    expect(await serve(
      { ...common, hook_event_name: "PostToolUse", turn_id: "t2", tool_name: "Bash", tool_use_id: "call-2", tool_response: "ok" },
      scriptedLoop({ result: [delivery("steer", editSteer("c", "Fix c."), ["c"])] }),
    )).toEqual({
      systemMessage: "◆ Rerail · a  steered\n◆ Rerail · b  steered\n◆ Rerail · c  steered",
      hookSpecificOutput: {
        hookEventName: "PostToolUse",
        // The held steers reached the agent after it had moved on, and their lead says so; the new one leads as an edit's.
        additionalContext: [
          editSteer("a", "Fix a.").replace("Rerail found 1 problem in your last edit:", "Rerail finished checking your earlier edits after you moved on:"),
          editSteer("b", "Fix b.").replace("Rerail found 1 problem in your last edit:", "Rerail finished checking your earlier edits after you moved on:"),
          editSteer("c", "Fix c."),
        ].join("\n\n"),
      },
    });
    expect(receipts).toEqual([["a", "b", "c"]]);
    expect(await serve({ ...common, hook_event_name: "Stop", turn_id: "t2", last_assistant_message: "Done." }, scriptedLoop({}))).toEqual({});
  });

  it("delivers a tool's steering at its own PostToolUse, leaving nothing for the next tool call or Stop", async () => {
    const root = await temporaryDirectory();
    const storageRoot = join(root, "sessions");
    const common = { session_id: "codex-session", cwd: root, turn_id: "t1" };

    expect(await handleCodexEvent(
      { ...common, hook_event_name: "PostToolUse", tool_name: "Bash", tool_use_id: "call-1", tool_response: "ok" },
      scriptedLoop({ result: [delivery("block", "Revert the generated edit.")] }),
      storageRoot,
    )).toEqual({ hookSpecificOutput: { hookEventName: "PostToolUse", additionalContext: "Revert the generated edit." } });
    expect(await handleCodexEvent(
      { ...common, hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: "call-2", tool_input: { command: "ls" } },
      scriptedLoop({}),
      storageRoot,
    )).toEqual({});
    expect(await handleCodexEvent({ ...common, hook_event_name: "Stop", last_assistant_message: "Done." }, scriptedLoop({}), storageRoot)).toEqual({});
  });

  it("finishes a shell patch Codex applied itself, which has no PostToolUse, at the session's next hook, its steer riding that hook", async () => {
    const root = await temporaryDirectory();
    const storageRoot = join(root, "sessions");
    const common = { session_id: "codex-session", cwd: root, turn_id: "t1" };
    const patch = "apply_patch <<'PATCH'\n*** Begin Patch\n*** Update File: api/route.py\n@@\n-a\n+b\n*** End Patch\nPATCH";

    const patchLoop = scriptedLoop({});
    expect(await handleCodexEvent(
      { ...common, hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: "patch-1", tool_input: { command: patch } },
      patchLoop,
      storageRoot,
    )).toEqual({});
    expect(patchLoop.events).toMatchObject([{ kind: "call", toolCallId: "patch-1", toolName: "apply_patch", effect: { kind: "edit", files: [join(root, "api", "route.py")] } }]);

    const catLoop = scriptedLoop({ result: [delivery("steer", "Use the transaction helper.")] });
    expect(await handleCodexEvent(
      { ...common, hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: "cat-1", tool_input: { command: "cat api/route.py" } },
      catLoop,
      storageRoot,
    )).toEqual({ hookSpecificOutput: { hookEventName: "PreToolUse", additionalContext: "Use the transaction helper." } });
    expect(catLoop.events).toEqual([
      { kind: "result", eventId: "codex-session:tool-result:patch-1", toolCallId: "patch-1", sessionId: "codex-session", session: { host: "codex", sessionId: "codex-session", cwd: root }, toolName: "apply_patch", output: null },
      expect.objectContaining({ kind: "call", toolCallId: "cat-1", toolName: "Bash" }),
    ]);

    // The patch is finished once: the hooks after it bring only their own events.
    const later = scriptedLoop({});
    await handleCodexEvent({ ...common, hook_event_name: "PostToolUse", tool_name: "Bash", tool_use_id: "cat-1", tool_input: { command: "cat api/route.py" }, tool_response: "b" }, later, storageRoot);
    await handleCodexEvent({ ...common, hook_event_name: "Stop", last_assistant_message: "Done." }, later, storageRoot);
    expect(later.events.map(event => event.kind)).toEqual(["result", "assistant-message", "turn-end"]);
  });

  // `rerail scrub` writes the waiting calls in their store's form: a call's id stays as written, whatever it holds.
  it("finishes a waiting shell patch whose id holds a token after rerail scrub wrote its file", async () => {
    const root = await temporaryDirectory();
    const storageRoot = join(root, "sessions");
    const common = { session_id: "codex-session", cwd: root, turn_id: "t1" };
    const patch = "apply_patch <<'PATCH'\n*** Begin Patch\n*** Update File: api/route.py\n@@\n-a\n+b\n*** End Patch\nPATCH";
    const id = `patch-${["glpat", "-x7Kq2mZ9vL4pR8tN1wB6"].join("")}`;
    await handleCodexEvent({ ...common, hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: id, tool_input: { command: patch } }, scriptedLoop({}), storageRoot);
    const file = join(storageRoot, "codex-pending", `${createHash("sha256").update("codex-session").digest("hex")}.patches`);

    const token = `ghp_${randomUUID().replaceAll("-", "")}abcd`;
    await rewrittenAsScrubbed(file, token);

    expect(await readFile(file, "utf8")).not.toContain(token);
    const next = scriptedLoop({});
    await handleCodexEvent({ ...common, hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: "cat-1", tool_input: { command: "cat api/route.py" } }, next, storageRoot);
    expect(next.events[0]).toMatchObject({ kind: "result", toolCallId: id, toolName: "apply_patch" });
  });

  // A hook whose events cannot go out leaves the patch waiting for the next, and a hook that leaves its events for a
  // daemon that is not reading takes the session's lock for the patches file, as no lock is held for it.
  it("keeps a shell patch waiting when its result could not go out, and takes the session's lock for it when events are left", async () => {
    const root = await temporaryDirectory();
    const storageRoot = join(root, "sessions");
    const common = { session_id: "codex-session", cwd: root, turn_id: "t1" };
    const patch = "apply_patch <<'PATCH'\n*** Begin Patch\n*** Update File: api/route.py\n@@\n-a\n+b\n*** End Patch\nPATCH";
    const untaken = (): RerailEventLoop & { events: unknown[] } => ({ ...scriptedLoop({}), untaken: true });

    const left = untaken();
    await handleCodexEvent({ ...common, hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: "patch-1", tool_input: { command: patch } }, left, storageRoot);
    const cat = { ...common, hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: "cat-1", tool_input: { command: "cat api/route.py" } };
    const failing: RerailEventLoop = { ingest: async () => { throw new Error("the daemon went away"); } };
    await expect(handleCodexEvent(cat, failing, storageRoot)).rejects.toThrow("the daemon went away");

    const next = untaken();
    await handleCodexEvent(cat, next, storageRoot);
    expect(next.events).toEqual([expect.objectContaining({ kind: "result", toolCallId: "patch-1" }), expect.objectContaining({ kind: "call", toolCallId: "cat-1" })]);
    // Held by another hook of the session, the lock keeps an untaken hook from the patches file, and so from sending
    // anything, until it is let go of.
    const [taken, released, contended] = [Promise.withResolvers<void>(), Promise.withResolvers<void>(), Promise.withResolvers<void>()];
    const holding = withSessionLock(storageRoot, "codex", "codex-session", async () => {
      taken.resolve();
      await released.promise;
    });
    await taken.promise;
    lockContended.path = join(storageRoot, "codex-locks", `${createHash("sha256").update("codex-session").digest("hex")}.lock`);
    lockContended.onContended = contended.resolve;
    const blocked = untaken();
    const waiting = handleCodexEvent({ ...cat, tool_use_id: "cat-2" }, blocked, storageRoot);
    await contended.promise;
    const sentWhileHeld = [...blocked.events];
    released.resolve();
    await Promise.all([holding, waiting]);
    expect({ sentWhileHeld, sent: blocked.events }).toEqual({ sentWhileHeld: [], sent: [expect.objectContaining({ kind: "call", toolCallId: "cat-2" })] });
  });

  it("leaves a shell patch Codex ran as a command to its own PostToolUse", async () => {
    const root = await temporaryDirectory();
    const storageRoot = join(root, "sessions");
    const common = { session_id: "codex-session", cwd: root, turn_id: "t1" };
    const tool_input = { command: "bash -lc 'apply_patch <<EOF\n*** Begin Patch\n*** Delete File: a.py\n*** End Patch\nEOF'" };

    await handleCodexEvent({ ...common, hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: "patch-1", tool_input }, scriptedLoop({}), storageRoot);
    const loop = scriptedLoop({});
    await handleCodexEvent({ ...common, hook_event_name: "PostToolUse", tool_name: "Bash", tool_use_id: "patch-1", tool_input, tool_response: "Done!" }, loop, storageRoot);
    await handleCodexEvent({ ...common, hook_event_name: "Stop", last_assistant_message: "Done." }, loop, storageRoot);
    expect(loop.events).toEqual([
      expect.objectContaining({ kind: "result", toolCallId: "patch-1", toolName: "apply_patch", output: "Done!" }),
      expect.objectContaining({ kind: "assistant-message" }),
      expect.objectContaining({ kind: "turn-end" }),
    ]);
  });

  // A file of waiting shell patch calls that does not parse holds no call the hook can trust: the session's hooks go on
  // past it, its calls end with the turn, and it is named once in the hook failure log, never by its text.
  it.each(damagedPatches)("goes on past waiting shell patch calls left as $damage, naming the file once, never its text", async ({ why, damaged }) => {
    const root = await temporaryDirectory();
    const options = hookOptions(root);
    const common = { session_id: "codex-session", cwd: root, turn_id: "t1" };
    const patch = "apply_patch <<'PATCH'\n*** Begin Patch\n*** Update File: api/route.py\n@@\n-a\n+b\n*** End Patch\nPATCH";
    const call = (id: string, command: string) => ({ ...common, hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: id, tool_input: { command } });
    await runCodexHook({ ...common, hook_event_name: "SessionStart", source: "startup" }, options);
    await runCodexHook(call(PATCH_MARK, patch), options);
    const patches = waitingPatches(options.storageRoot!, "codex-session");
    await writeFile(patches, damaged(await readFile(patches, "utf8")));

    expect(await runCodexHook(call("cat-1", "cat api/route.py"), options)).toEqual({});
    expect(existsSync(patches)).toBe(false);
    await runCodexHook(call("patch-2", patch), options);
    expect(await runCodexHook({ ...common, hook_event_name: "Stop", last_assistant_message: "Done." }, options)).toEqual({});
    expect(eventRows(root, ["call", "result", "turn-end"])).toEqual([
      [`codex-session:tool-call:${PATCH_MARK}`, "call"],
      ["codex-session:tool-call:cat-1", "call"],
      ["codex-session:tool-call:patch-2", "call"],
      ["codex-session:tool-result:patch-2", "result"],
      ["codex-session:turn:t1", "turn-end"],
    ]);
    const log = await readFile(join(process.env.RERAIL_HOME!, HOOK_FAILURES_FILE), "utf8");
    // Each line is parsed before it is matched: JSON writes a Windows path's backslashes twice.
    const failures = log.split("\n").filter(line => line !== "").map(line => JSON.parse(line) as Record<string, unknown>);
    const naming = failures.filter(({ reason }) => typeof reason === "string" && reason.includes(patches));
    expect(naming.map(({ host, event, reason }) => ({ host, event, reason }))).toEqual([{
      host: "codex",
      event: "PreToolUse",
      reason: `Damaged file ${patches} (Codex's shell patch calls waiting for their results) ${why}. Rerail removed it; the calls it held are checked when the agent's turn ends`,
    }]);
    expect(log).not.toContain(PATCH_MARK.slice(0, 6));
  });
});

// The calls a damaged file of waiting shell patch calls held get no result from a later hook: each counts as running
// until the agent's turn ends, and the turn's end checks what it wrote, as for any call whose result never comes.
describe("a Codex shell patch call whose waiting file was damaged", () => {
  const NEEDLE = codeRuleSchema.parse({
    format: "rerail.policy/v1", id: "test:needle", revision: 1, mode: "steer", scope: { include: ["**/*.py"], exclude: [] },
    clauses: [{ id: "needle", violation: { code: "NEEDLE", anchor: "witness.span", message: "No needle" }, forbid: { regex: { pattern: "NEEDLE", source: "file.content" } } }],
  });

  /** The paths the checkout's completed ai-output audits found the needle in. */
  function findings(databasePath: string): string[] {
    const audits = new SqliteAuditStore(databasePath);
    try {
      return audits.list({}).audits
        .filter(audit => audit.scope === "ai-output" && audit.status === "completed")
        .flatMap(audit => audits.get(audit.auditId)?.violations ?? [])
        .map(violation => violation.path ?? "")
        .toSorted();
    } finally {
      audits.close();
    }
  }

  it("is checked when the agent's turn ends", async () => {
    const root = await realpath(await temporaryDirectory({ started: false }));
    const databasePath = join(root, "rerail.sqlite");
    const storageRoot = join(root, "sessions");
    await writeFile(join(root, ".gitignore"), "sessions/\nhome/\nrerail.sqlite*\n");
    await mkdir(join(root, "api"));
    await writeFile(join(root, "api", "route.py"), "a\n");
    execFileSync("git", ["init", "--quiet"], { cwd: root });
    startTestRepository(root, databasePath);
    const runtime = new RerailRuntime({
      storageRoot, databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
      createAuditor: options => new NativeCodeRuleEnforcer(testCodeRuleCatalog([NEEDLE]), options),
    });
    const common = { session_id: "codex-session", cwd: root };
    const patch = "apply_patch <<'PATCH'\n*** Begin Patch\n*** Update File: api/route.py\n@@\n-a\n+NEEDLE\n*** End Patch\nPATCH";
    const call = (id: string, command: string) => ({ ...common, turn_id: "t1", hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: id, tool_input: { command } });
    try {
      await handleCodexEvent({ ...common, hook_event_name: "SessionStart", source: "startup" }, runtime, storageRoot);
      await runtime.codeRulesOpened("codex-session");
      await handleCodexEvent({ ...common, turn_id: "t0", hook_event_name: "Stop", last_assistant_message: "Ready." }, runtime, storageRoot);
      await handleCodexEvent(call("patch-1", patch), runtime, storageRoot);
      // Codex applies the patch itself, and the file of calls waiting for their result is left with no bytes.
      await writeFile(join(root, "api", "route.py"), "NEEDLE\n");
      await writeFile(waitingPatches(storageRoot, "codex-session"), "");
      await handleCodexEvent(call("cat-1", "cat api/route.py"), runtime, storageRoot);
      expect(findings(databasePath)).toEqual([]);
      await handleCodexEvent({ ...common, turn_id: "t1", hook_event_name: "Stop", last_assistant_message: "Done." }, runtime, storageRoot);
    } finally {
      await runtime.dispose();
    }
    expect(findings(databasePath)).toEqual(["api/route.py"]);
  });
});

describe("a Codex hook while the daemon is not reading", () => {
  it("leaves its event and answers as with nothing to deliver, keeping the steers held for the session for the next hook the daemon answers", async () => {
    const root = await temporaryDirectory();
    const storageRoot = join(root, "sessions");
    const common = { session_id: "codex-session", cwd: root };
    const stopLoop = scriptedLoop({ "turn-end": [delivery("steer", "Deferred steer.")] });
    expect(await handleCodexEvent({ ...common, hook_event_name: "Stop", turn_id: "t1", last_assistant_message: "Done." }, stopLoop, storageRoot)).toEqual({});
    const left = { ...scriptedLoop({}), untaken: true as const };
    // Before, the hook routed the held steer into its own answer and emptied the session's file, under the lock.
    expect(await handleCodexEvent({ ...common, hook_event_name: "UserPromptSubmit", turn_id: "t2", prompt: "next" }, left, storageRoot)).toEqual({});
    expect(left.events.map(event => event.kind)).toEqual(["user-prompt"]);
    expect(await handleCodexEvent({ ...common, hook_event_name: "UserPromptSubmit", turn_id: "t3", prompt: "later" }, scriptedLoop({}), storageRoot))
      .toEqual({ hookSpecificOutput: { hookEventName: "UserPromptSubmit", additionalContext: "Deferred steer." } });
  });
});

describe("Codex's call effects", () => {
  // A hook's folder is absolute in the platform's form: on Windows it has a drive.
  const cwd = resolve("/", "repo", "w1");
  const command = (line: string): CallEffect => ({ kind: "command", command: line, shell: hostShell("codex"), background: false });

  it.each<[string, unknown, CallEffect]>([
    ["apply_patch", { command: "*** Begin Patch\n*** Update File: src/a.py\n@@\n-x = 0\n+x = 1\n*** Add File: /abs/b.py\n+y\n*** End Patch\n" },
      { kind: "edit", files: [join(cwd, "src", "a.py"), resolve("/abs/b.py")] }],
    ["apply_patch", { command: "" }, { kind: "other" }],
    ["Bash", { command: "make test" }, command("make test")],
    ["shell", { command: ["bash", "-lc", "make"] }, command("bash -lc make")],
    ["exec_command", { cmd: "make", workdir: "src" }, command("make")],
    ["Bash", { description: "no command" }, { kind: "other" }],
    ["local_shell", { command: "ls" }, command("ls")],
    ["container.exec", { command: ["ls", "-la"] }, command("ls -la")],
    ["Read", { file_path: "src/a.py" }, { kind: "read" }],
    ["mcp__acme__deploy", { path: "src/a.py" }, { kind: "other" }],
    ["toString", {}, { kind: "other" }],
  ])("reads %s with %j", (toolName, input, effect) => {
    expect(codexCallEffect(toolName, input, cwd)).toEqual(effect);
  });

  // A shell call that is a patch Codex applies itself, as Codex recognises one; any other stays a command.
  const patch = (headers: string): string => `*** Begin Patch\n${headers}\n*** End Patch`;
  it.each<[string, unknown, CallEffect]>([
    ["Bash", { command: `apply_patch <<'PATCH'\n${patch("*** Update File: api/route.py\n@@\n-a\n+b")}\nPATCH` }, { kind: "edit", files: [join(cwd, "api", "route.py")] }],
    ["exec_command", { cmd: `cd src && applypatch <<EOF\n${patch("*** Add File: b.py\n+y")}\nEOF\n` }, { kind: "edit", files: [join(cwd, "src", "b.py")] }],
    ["Bash", { command: `bash -lc 'apply_patch <<"EOF"\n${patch("*** Delete File: a.py")}\nEOF'` }, { kind: "edit", files: [join(cwd, "a.py")] }],
    ["shell", { command: ["/bin/zsh", "-lc", `cd 'my dir' && apply_patch <<'EOF'\n${patch("*** Update File: a.py\n*** Move to: c.py")}\nEOF`] },
      { kind: "edit", files: [join(cwd, "my dir", "a.py"), join(cwd, "my dir", "c.py")] }],
    ["local_shell", { command: ["applypatch", patch("*** Update File: /abs/a.py")] }, { kind: "edit", files: [resolve("/abs/a.py")] }],
    ["container.exec", { command: ["powershell.exe", "-NoProfile", "-Command", `apply_patch <<'EOF'\n${patch("*** Add File: a.py")}\nEOF`] },
      { kind: "edit", files: [join(cwd, "a.py")] }],
  ])("reads %s with %j as the patch's edit", (toolName, input, effect) => {
    expect(codexCallEffect(toolName, input, cwd)).toEqual(effect);
    expect(codexToolName(toolName, input)).toBe("apply_patch");
  });

  it.each([
    `echo hi; apply_patch <<'EOF'\n${patch("*** Add File: a.py")}\nEOF`,
    `apply_patch <<'EOF'\n${patch("*** Add File: a.py")}\nEOF\necho done`,
    `cd a && cd b && apply_patch <<'EOF'\n${patch("*** Add File: a.py")}\nEOF`,
    `cd a || apply_patch <<'EOF'\n${patch("*** Add File: a.py")}\nEOF`,
    `cat <<'EOF'\n${patch("*** Add File: a.py")}\nEOF`,
    "apply_patch <<'EOF'\nnot a patch\nEOF",
    `bash -lc 'apply_patch <<EOF\n${patch("*** Add File: a.py")}\nEOF' extra`,
    `fish -c 'apply_patch <<EOF\n${patch("*** Add File: a.py")}\nEOF'`,
  ])("keeps %j a command", line => {
    expect(codexCallEffect("Bash", { command: line }, cwd)).toEqual(command(line));
    expect(codexToolName("Bash", { command: line })).toBe("Bash");
  });

  it("gives a PreToolUse call its effect beside its tool and input", () => {
    const [event] = codexHookEvents({
      session_id: "s", cwd, hook_event_name: "PreToolUse", tool_use_id: "t", tool_name: "Bash", tool_input: { command: "make" },
    });
    expect(event).toEqual({
      kind: "call", eventId: "s:tool-call:t", toolCallId: "t", sessionId: "s", session: { host: "codex", sessionId: "s", cwd },
      toolName: "Bash", input: { command: "make" }, cwd, effect: command("make"),
    });
  });

  it("names the session that started this one from the RERAIL_SESSION_ID it inherited, on its start only", () => {
    const start = (sessionId: string, environment: NodeJS.ProcessEnv) =>
      codexHookEvents({ session_id: sessionId, cwd, hook_event_name: "SessionStart", source: "startup" }, environment);
    expect(start("worker", { RERAIL_SESSION_ID: "orchestrator" })).toEqual([{
      kind: "session-start", eventId: "worker:session-start:startup",
      session: { host: "codex", sessionId: "worker", cwd, dispatchedBy: { sessionId: "orchestrator" } },
    }]);
    for (const environment of [{}, { RERAIL_SESSION_ID: " " }, { RERAIL_SESSION_ID: "worker" }]) {
      expect(start("worker", environment)).toEqual([{ kind: "session-start", eventId: "worker:session-start:startup", session: { host: "codex", sessionId: "worker", cwd } }]);
    }
    const [prompt] = codexHookEvents({ session_id: "worker", cwd, hook_event_name: "UserPromptSubmit", turn_id: "t1", prompt: "Go" }, { RERAIL_SESSION_ID: "orchestrator" });
    expect(prompt).toMatchObject({ session: { host: "codex", sessionId: "worker", cwd } });
    expect(prompt).not.toHaveProperty("session.dispatchedBy");
  });
});
