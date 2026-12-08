import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync } from "node:fs";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import { codeRuleSchema, defaultRerailDatabasePath, sessionStartNote, type AdapterDelivery, type AdapterEvent, type RerailEventLoop } from "../../../src/engine/index.js";
import { CLOUD_PROMPT_NOT_CAPTURED } from "../../../src/hosts/cursor/cursor-cloud-session.js";
import { markCursorCloud } from "../../../src/hosts/cursor/cursor-cloud.js";
import { CURSOR_FOLLOWUP_LOOP_LIMIT, handleCursorEvent, runCursorHook } from "../../../src/hosts/cursor/cursor-hook.js";
import { HOOK_FAILURES_FILE, pendingPath, withSessionLock, type HookInput, type HookOptions, type HookOutput } from "../../../src/harness/index.js";
import { answering, scriptedLoop, temporaryDirectories } from "../../support/hook-events.js";
import { closeNativeTestDaemons, startNativeTestDaemon } from "../../support/native-daemon.js";
import { setUpTestRepository } from "../../support/repository-rules.js";
import { rewrittenAsScrubbed } from "../../support/ledger/scrubbed-record.js";
import { steeredRules } from "../../support/steers.js";

const temporaryDirectory = temporaryDirectories("rerail-cursor-cloud-");

/**
 * The paths whose removal (`removeWithRetry`) or replacement (`replaceFile`) is refused, with the code of each refusal,
 * as Windows refuses a file another program holds open past every retry.
 */
const refused = vi.hoisted(() => new Map<string, string>());
vi.mock("../../../src/engine/file-replace.js", async () => {
  const actual = await vi.importActual<typeof import("../../../src/engine/file-replace.js")>("../../../src/engine/file-replace.js");
  const refusal = (path: string) => Object.assign(new Error(`${refused.get(path)}: another program held ${path} open`), { code: refused.get(path) });
  return {
    ...actual,
    removeWithRetry: async (path: string, options?: Parameters<typeof actual.removeWithRetry>[1]) => {
      if (refused.has(path)) throw refusal(path);
      await actual.removeWithRetry(path, options);
    },
    replaceFile: async (path: string, text: string, options: Parameters<typeof actual.replaceFile>[2]) => {
      if (refused.has(path)) throw refusal(path);
      await actual.replaceFile(path, text, options);
    },
  };
});

afterEach(async () => {
  refused.clear();
  vi.unstubAllEnvs();
  await closeNativeTestDaemons();
});

/** What the daemon's answer to a session's start says of its rules, as a daemon that knows it answers. */
const NOTE_RULES = { setUp: true, ruleCount: 3 } as const;
/** The note a Cursor session's start carries where the answer names no dashboard and those rules. */
const note = (sessionId: string) => sessionStartNote(undefined, "cursor", sessionId, NOTE_RULES);

/** A loop whose answers carry the facts a daemon's do: no dashboard to open, and at a start what the note says. */
function daemonLoop(script: Readonly<Record<string, readonly AdapterDelivery[]>> = {}): RerailEventLoop & { events: AdapterEvent[] } {
  return answering(scriptedLoop(script), { dashboard: null, sessionNote: NOTE_RULES });
}

/** A loop that leaves each event for a daemon that is not reading, as a hook does once one was left untaken. */
function untakenLoop(): RerailEventLoop & { events: AdapterEvent[] } {
  return { ...scriptedLoop({}), untaken: true };
}

function steer(sessionId: string, content: string): AdapterDelivery {
  return { sessionId, requested: "steer", mechanism: "deferred-context", content, ruleIds: ["acme:no-print"], rules: steeredRules(["acme:no-print"]) };
}

/** A Cursor cloud agent's hooks for one tool call, its end of run and one more tool call: no `sessionStart`. */
function cloudRun(sessionId: string, cwd: string) {
  const common = { conversation_id: sessionId, generation_id: "g1", cwd };
  const tool = (id: string) => ({ ...common, tool_use_id: id, tool_name: "Shell", tool_input: { command: "ls" } });
  return {
    call: { ...tool("t1"), hook_event_name: "preToolUse" },
    result: { ...tool("t1"), hook_event_name: "postToolUse", tool_output: "a" },
    stop: { ...common, hook_event_name: "stop", status: "completed", loop_count: 0 },
    nextResult: { ...tool("t2"), hook_event_name: "postToolUse", tool_output: "b" },
  };
}

/** The stand-in a cloud session's start records for the prompt that started it, which fired no hook. */
function placeholder(sessionId: string, cwd: string): AdapterEvent {
  return {
    kind: "user-prompt",
    eventId: `${sessionId}:prompt:not-captured`,
    sessionId,
    session: { host: "cursor", sessionId, cwd },
    text: CLOUD_PROMPT_NOT_CAPTURED,
    captured: false,
  };
}

/** The event and reason of each line of this test's hook failure log that names `path`. */
async function failuresNaming(path: string): Promise<Array<{ event: unknown; reason: unknown }>> {
  const lines = (await readFile(join(process.env.RERAIL_HOME!, HOOK_FAILURES_FILE), "utf8")).split("\n").filter(line => line !== "");
  return lines.map(line => JSON.parse(line) as Record<string, unknown>)
    .filter(({ reason }) => typeof reason === "string" && reason.includes(path))
    .map(({ event, reason }) => ({ event, reason }));
}

/** A transcript at `path` holding one prompt as Cursor writes it, which a hook naming it would read. */
async function transcriptWithPrompt(path: string, prompt: string): Promise<string> {
  const text = `<timestamp>now</timestamp>\n<user_query>\n${prompt}\n</user_query>`;
  await writeFile(path, `${JSON.stringify({ role: "user", message: { content: [{ type: "text", text }] } })}\n`);
  return path;
}

describe("Cursor hooks on a Cursor cloud agent's VM, where Cursor fires no sessionStart", () => {
  it("records the agent's own session start once, before its first hook's event, and gives the note with its first postToolUse only", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const run = cloudRun("cloud-session", root);

    const call = daemonLoop();
    expect(await handleCursorEvent(run.call, call, storage, undefined, true)).toEqual({ permission: "allow" });
    // The same start Cursor's sessionStart hook sends locally, under the agent's own session id, then a stand-in for the
    // prompt that started the session, which reached the agent before the VM ran any hook.
    expect(call.events).toEqual([
      expect.objectContaining({ kind: "session-start", eventId: "cloud-session:session-start" }),
      placeholder("cloud-session", root),
      expect.objectContaining({ kind: "call", eventId: "cloud-session:tool-call:t1:Shell" }),
    ]);
    expect(call.events[0]).toMatchObject({ session: { host: "cursor", sessionId: "cloud-session", cwd: root } });

    const result = daemonLoop({ result: [steer("cloud-session", "Remove print.")] });
    const first = await handleCursorEvent(run.result, result, storage, undefined, true);
    expect(result.events.map(event => event.kind)).toEqual(["result"]);
    expect(first).toMatchObject({ additional_context: expect.stringMatching(/^Rerail is on in this repo: 3 rules are on\./u) });
    expect(String(first.additional_context)).toContain(note("cloud-session"));
    expect(String(first.additional_context)).toContain("Remove print.");

    const stop = daemonLoop();
    expect(await handleCursorEvent(run.stop, stop, storage, undefined, true)).toEqual({});
    const next = daemonLoop({ result: [steer("cloud-session", "Remove print again.")] });
    const second = await handleCursorEvent(run.nextResult, next, storage, undefined, true);
    expect([...stop.events, ...next.events].map(event => event.kind)).toEqual(["turn-end", "result"]);
    expect(second).toMatchObject({ additional_context: expect.stringContaining("Remove print again.") });
    expect(String(second.additional_context)).not.toContain("Rerail is on in this repo");
  });

  // The file that says the start was sent says so still when it does not parse, or holds something else: the start goes
  // once, and the note it owed, which a hand edit or a crash just after its write left unreadable, is not given. The
  // hand edit's '#' stands where the parser's message would quote the note's first words from.
  it.each([
    { damage: "a hand edit", why: "is not valid JSON", damaged: (text: string) => text.replace('"Rerail is on', "#Rerail is on") },
    { damage: "a list", why: "is valid JSON but not in the format Rerail writes", damaged: (text: string) => JSON.stringify([text]) },
  ])("keeps the start sent past a start file left as $damage, naming the file once, never its text", async ({ why, damaged }) => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const run = cloudRun("cloud-session", root);
    await handleCursorEvent(run.call, daemonLoop(), storage, undefined, true);
    const start = `${pendingPath(storage, "cursor", "cloud-session")}.cloud-start`;
    const written = await readFile(start, "utf8");
    expect(written).toContain('"Rerail is on');
    await writeFile(start, damaged(written));

    const result = daemonLoop();
    expect(await handleCursorEvent(run.result, result, storage, undefined, true)).toEqual({});
    await handleCursorEvent(run.nextResult, daemonLoop(), storage, undefined, true);
    expect(result.events.map(event => event.kind)).toEqual(["result"]);
    expect(JSON.parse(await readFile(start, "utf8"))).toEqual({});
    expect(await readFile(join(process.env.RERAIL_HOME!, HOOK_FAILURES_FILE), "utf8")).not.toContain("Rerail is");
    expect(await failuresNaming(start)).toEqual([{
      event: "postToolUse",
      reason: `Damaged file ${start} (the record that this Cursor cloud agent's session start was sent) ${why}. Rerail rewrote it; the start counts as sent, and any note still owed to the agent is not given`,
    }]);
  });

  /** The hook failure log's reason for the start file at `start` left as `{#`, `done` saying what Rerail did with it. */
  const startNoJson = (start: string, done = "Rerail rewrote it") =>
    `Damaged file ${start} (the record that this Cursor cloud agent's session start was sent) is not valid JSON. ${done}; the start counts as sent, and any note still owed to the agent is not given`;

  // A damaged start file Rerail cannot write again, as when another program holds it open on Windows, stays: the hook
  // still records its event, and its one line says the file stays. The next hook names it again and writes it again.
  it("records a hook's event past a damaged start file it cannot write again, which the next hook puts right", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const run = cloudRun("cloud-session", root);
    await handleCursorEvent(run.call, daemonLoop(), storage, undefined, true);
    const start = `${pendingPath(storage, "cursor", "cloud-session")}.cloud-start`;
    await writeFile(start, "{#");
    refused.set(start, "EPERM");

    const stopped = daemonLoop();
    expect(await handleCursorEvent(run.stop, stopped, storage, undefined, true)).toEqual({});
    expect(stopped.events.map(event => event.kind)).toEqual(["turn-end"]);
    expect(await readFile(start, "utf8")).toBe("{#");
    expect(await failuresNaming(start)).toEqual([
      { event: "stop", reason: startNoJson(start, `Rerail could not rewrite it (EPERM: another program held ${start} open), so the next hook reports it again`) },
    ]);
    refused.clear();
    await handleCursorEvent(run.nextResult, daemonLoop(), storage, undefined, true);
    expect(JSON.parse(await readFile(start, "utf8"))).toEqual({});
    expect((await failuresNaming(start)).slice(1)).toEqual([{ event: "postToolUse", reason: startNoJson(start) }]);
  });

  // A hook that leaves its event for a daemon that is not reading holds no session lock: it takes a damaged start file
  // as a start that owes nothing and leaves it, for the next hook that holds the lock to name and write again.
  it("leaves a damaged start file to the next hook holding the session's lock while the daemon is not reading", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const run = cloudRun("cloud-session", root);
    await handleCursorEvent(run.call, daemonLoop(), storage, undefined, true);
    const start = `${pendingPath(storage, "cursor", "cloud-session")}.cloud-start`;
    await writeFile(start, "{#");

    const left = untakenLoop();
    expect(await handleCursorEvent(run.result, left, storage, undefined, true)).toEqual({});
    expect(left.events.map(event => event.kind)).toEqual(["result"]);
    expect(await readFile(start, "utf8")).toBe("{#");
    await handleCursorEvent(run.nextResult, daemonLoop(), storage, undefined, true);
    expect(JSON.parse(await readFile(start, "utf8"))).toEqual({});
    expect(await failuresNaming(start)).toEqual([{ event: "postToolUse", reason: startNoJson(start) }]);
  });

  // The same holds for Cursor's transcript mark: a hook that leaves its event reads it without the lock and leaves it.
  it("leaves a damaged transcript mark to the next hook holding the session's lock while the daemon is not reading", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const transcript = await transcriptWithPrompt(join(root, "transcript.jsonl"), "Add a users page");
    const tool = (id: string, hook: string) => ({ conversation_id: "mark-session", generation_id: "g1", cwd: root, transcript_path: transcript, tool_use_id: id, tool_name: "Shell", tool_input: { command: "ls" }, hook_event_name: hook });
    await handleCursorEvent(tool("t1", "preToolUse"), daemonLoop(), storage);
    const mark = `${pendingPath(storage, "cursor", "mark-session")}.transcript`;
    await writeFile(mark, "{#");

    await handleCursorEvent(tool("t2", "preToolUse"), untakenLoop(), storage);
    expect(await readFile(mark, "utf8")).toBe("{#");
    await handleCursorEvent(tool("t3", "preToolUse"), daemonLoop(), storage);
    expect(JSON.parse(await readFile(mark, "utf8"))).toMatchObject({ path: transcript });
    expect(await failuresNaming(mark)).toEqual([{
      event: "preToolUse",
      reason: `Damaged file ${mark} (how far Rerail has read this Cursor session's transcript) is not valid JSON. Rerail rewrote it; the transcript is read again from its first line`,
    }]);
  });

  // The recorded start in its store's form, as `rerail scrub` writes a file it changes: the note it owes is a text Rerail
  // wrote, which holds no secret here and stays, so the first postToolUse still gives it, once. Whether the command
  // leaves a clean file's bytes as they are is the scrub's own case (test/cli/scrub-cli.test.ts).
  it("still gives the owed note once, with the first postToolUse, after the recorded start took its store's form", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const run = cloudRun("cloud-session", root);
    await handleCursorEvent(run.call, daemonLoop(), storage, undefined, true);
    const file = join(storage, "cursor-pending", `${createHash("sha256").update("cloud-session").digest("hex")}.json.cloud-start`);

    await rewrittenAsScrubbed(file);

    const first = await handleCursorEvent(run.result, daemonLoop(), storage, undefined, true);
    expect(String(first.additional_context)).toContain(note("cloud-session"));
    await handleCursorEvent(run.stop, daemonLoop(), storage, undefined, true);
    const second = await handleCursorEvent(run.nextResult, daemonLoop({ result: [steer("cloud-session", "Remove print again.")] }), storage, undefined, true);
    expect(String(second.additional_context)).not.toContain("Rerail is on in this repo");
  });

  it("sends no start and gives no note on a person's machine, where Cursor's own sessionStart does both", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const run = cloudRun("local-session", root);
    const loops = [daemonLoop(), daemonLoop({ result: [steer("local-session", "Remove print.")] }), daemonLoop(), daemonLoop()];
    const answers: HookOutput[] = [];
    for (const [index, input] of [run.call, run.result, run.stop, run.nextResult].entries()) answers.push(await handleCursorEvent(input, loops[index]!, storage));
    expect(loops.flatMap(loop => loop.events.map(event => event.kind))).toEqual(["call", "result", "turn-end", "result"]);
    expect(JSON.stringify(answers)).toContain("Remove print.");
    expect(JSON.stringify(answers)).not.toContain("Rerail is on");
  });

  it("leaves the start before the first hook's event for a daemon that is not reading, and owes its note to the first postToolUse the daemon answers", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const run = cloudRun("left-session", root);

    const left = untakenLoop();
    expect(await handleCursorEvent(run.call, left, storage, undefined, true)).toEqual({ permission: "allow" });
    expect(left.events.map(event => event.kind)).toEqual(["session-start", "user-prompt", "call"]);
    expect(left.events[1]).toEqual(placeholder("left-session", root));
    // Left untaken too, the result has no answer to carry the note: it stays owed.
    const leftResult = untakenLoop();
    expect(await handleCursorEvent(run.result, leftResult, storage, undefined, true)).toEqual({});
    expect(leftResult.events.map(event => event.kind)).toEqual(["result"]);

    // The start's answer never came, so the note is built from the answer that carries it.
    const next = daemonLoop();
    expect(await handleCursorEvent(run.nextResult, next, storage, undefined, true)).toEqual({ additional_context: note("left-session") });
    expect(next.events.map(event => event.kind)).toEqual(["result"]);
    expect(await handleCursorEvent({ ...run.nextResult, tool_use_id: "t3" }, daemonLoop(), storage, undefined, true)).toEqual({});
  });

  it("sends no second start after a sessionStart Cursor did fire, whose answer gave the note", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const run = cloudRun("started-session", root);
    const start = daemonLoop();
    const started = { conversation_id: "started-session", cwd: root, hook_event_name: "sessionStart" };
    expect(await handleCursorEvent(started, start, storage, undefined, true)).toEqual({ additional_context: note("started-session") });
    expect(start.events.map(event => event.kind)).toEqual(["session-start"]);
    const result = daemonLoop();
    expect(await handleCursorEvent(run.result, result, storage, undefined, true)).toEqual({});
    expect(result.events.map(event => event.kind)).toEqual(["result"]);
  });

  it("records no stand-in where the session's first hook is its prompt's own beforeSubmitPrompt", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const prompt = { conversation_id: "prompted-session", generation_id: "g1", cwd: root, hook_event_name: "beforeSubmitPrompt", prompt: "Add a users page" };
    const loop = daemonLoop();
    await handleCursorEvent(prompt, loop, storage, undefined, true);
    expect(loop.events.map(event => [event.kind, event.eventId])).toEqual([
      ["session-start", "prompted-session:session-start"],
      ["user-prompt", "prompted-session:prompt:g1"],
    ]);
    expect(loop.events[1]).toMatchObject({ text: "Add a users page" });
    expect(loop.events[1]).not.toHaveProperty("captured");
  });

  it("treats the session as sending its own text from its start, as its beforeSubmitPrompt would have, so a transcript is never read for it", async () => {
    const root = await temporaryDirectory({ started: false });
    const transcript = await transcriptWithPrompt(join(root, "transcript.jsonl"), "Add a users page");
    const reply = (sessionId: string) => ({ conversation_id: sessionId, generation_id: "g1", cwd: root, hook_event_name: "afterAgentResponse", text: "Done.", transcript_path: transcript });

    for (const [sessionId, first] of [["answered-session", daemonLoop()], ["left-session", untakenLoop()]] as const) {
      const storage = join(root, sessionId);
      await handleCursorEvent(cloudRun(sessionId, root).call, first, storage, undefined, true);
      const later = daemonLoop();
      await handleCursorEvent(reply(sessionId), later, storage, undefined, true);
      expect(later.events.map(event => event.kind)).toEqual(["assistant-message"]);
    }

    // On a person's machine, a session that sent no prompt of its own has its prompt read from the transcript.
    const local = daemonLoop();
    await handleCursorEvent(reply("local-session"), local, join(root, "local"));
    expect(local.events.map(event => event.kind)).toEqual(["user-prompt"]);
  });

  it("follows the end of the agent's run up with the steers held for it, each given once, up to the follow-up bound", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const run = cloudRun("held-session", root);
    await handleCursorEvent(run.call, daemonLoop(), storage, undefined, true);
    await handleCursorEvent(run.result, daemonLoop(), storage, undefined, true);

    // A steer the turn's end finds (the session's code rules opened after its edits): the follow-up carries it.
    const followUp = await handleCursorEvent(run.stop, daemonLoop({ "turn-end": [steer("held-session", "Remove print.")] }), storage, undefined, true);
    expect(followUp).toEqual({ followup_message: expect.stringContaining("Remove print.") });
    expect(followUp.followup_message).toContain("Begin your next reply with these lines, exactly as written:\n`◆ Rerail · acme:no-print  steered`");
    // Given at the stop, it is not given again at the next tool result.
    expect(await handleCursorEvent(run.nextResult, daemonLoop(), storage, undefined, true)).toEqual({});

    // A steer held from a preToolUse, which cannot carry it, goes out at the stop.
    const call = { ...run.call, tool_use_id: "t3" };
    expect(await handleCursorEvent(call, daemonLoop({ call: [steer("held-session", "Keep logging.")] }), storage, undefined, true)).toEqual({ permission: "allow" });
    expect(await handleCursorEvent({ ...run.stop, loop_count: 1 }, daemonLoop(), storage, undefined, true)).toEqual({ followup_message: expect.stringContaining("Keep logging.") });

    // At the bound, the stop carries nothing, and its steer waits for the next tool result.
    const bound = { ...run.stop, loop_count: CURSOR_FOLLOWUP_LOOP_LIMIT };
    expect(await handleCursorEvent(bound, daemonLoop({ "turn-end": [steer("held-session", "Remove print again.")] }), storage, undefined, true)).toEqual({});
    expect(await handleCursorEvent({ ...run.nextResult, tool_use_id: "t4" }, daemonLoop(), storage, undefined, true))
      .toEqual({ additional_context: expect.stringContaining("Remove print again.") });
  });

  it("gives a steer a tool result carried at that result only, not again at the end of the run", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const run = cloudRun("carried-session", root);
    await handleCursorEvent(run.call, daemonLoop(), storage, undefined, true);
    const result = await handleCursorEvent(run.result, daemonLoop({ result: [steer("carried-session", "Remove print.")] }), storage, undefined, true);
    expect(String(result.additional_context)).toContain("Remove print.");
    expect(await handleCursorEvent(run.stop, daemonLoop(), storage, undefined, true)).toEqual({});
  });

  it("follows no run the person aborted, or that failed, up: its steers wait for the next tool result", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const run = cloudRun("aborted-session", root);
    await handleCursorEvent(run.call, daemonLoop(), storage, undefined, true);
    await handleCursorEvent(run.result, daemonLoop(), storage, undefined, true);
    for (const status of ["aborted", "error"]) {
      const ended = { ...run.stop, status };
      expect(await handleCursorEvent(ended, daemonLoop({ "turn-end": [steer("aborted-session", `Remove print (${status}).`)] }), storage, undefined, true)).toEqual({});
    }
    const next = String((await handleCursorEvent(run.nextResult, daemonLoop(), storage, undefined, true)).additional_context);
    expect(next).toContain("Remove print (aborted).");
    expect(next).toContain("Remove print (error).");
  });

  it("keeps a person's machine as it was: the end of the run carries no held steer without the missed-steer digest", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const run = cloudRun("local-held-session", root);
    expect(await handleCursorEvent(run.stop, daemonLoop({ "turn-end": [steer("local-held-session", "Remove print.")] }), storage)).toEqual({});
    expect(await handleCursorEvent(run.nextResult, daemonLoop(), storage)).toEqual({ additional_context: expect.stringContaining("Remove print.") });
  });
});

describe("Cursor's postToolUseFailure without its call's id, as its cloud agents send one", () => {
  const common = { conversation_id: "failing-session", generation_id: "g1", cwd: "" };
  const read = (path: string) => ({ ...common, tool_name: "Read", tool_input: { file_path: path } });
  const failure = (path: string) => ({ ...read(path), hook_event_name: "postToolUseFailure", tool_use_id: "", error_message: "File not found", failure_type: "error", is_interrupt: false });

  it("ends the latest call of the same tool and input, and one that matches no call is recorded on its own", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const hooks = [
      { ...read("a.ts"), hook_event_name: "preToolUse", tool_use_id: "t1" },
      { ...read("missing.ts"), hook_event_name: "preToolUse", tool_use_id: "t2" },
      { ...read("a.ts"), hook_event_name: "preToolUse", tool_use_id: "t3" },
      failure("a.ts"),
      failure("missing.ts"),
      failure("never-called.ts"),
    ];
    const events: AdapterEvent[] = [];
    for (const input of hooks) {
      const loop = daemonLoop();
      await handleCursorEvent(input, loop, storage);
      events.push(...loop.events);
    }
    expect(events.filter(event => event.kind === "result").map(event => event.kind === "result" && [event.toolCallId, event.failed])).toEqual([
      ["t3", true],
      ["t2", true],
      [expect.stringMatching(/^unpaired-[0-9a-f]{16}$/u), true],
    ]);
  });

  /** Hooks of the session sent through `handleCursorEvent` over `storage`, and the ids of the results they recorded. */
  function sessionHooks(storage: string) {
    const events: AdapterEvent[] = [];
    return {
      hook: async (input: HookInput) => {
        const loop = daemonLoop();
        await handleCursorEvent(input, loop, storage);
        events.push(...loop.events);
      },
      resultIds: () => events.filter(event => event.kind === "result").map(event => event.kind === "result" && event.toolCallId),
    };
  }

  // A calls' file that does not parse, or holds no list, costs its calls alone: the failure that came for one takes an
  // id of its own, the file is named once, never by its text, and the next calls are kept and paired again.
  it.each([
    { damage: "a hand edit", why: "is not valid JSON", damaged: (text: string, mark: string) => text.replace(`"${mark}`, `#${mark}`) },
    { damage: "an object", why: "is valid JSON but not in the format Rerail writes", damaged: (_text: string, mark: string) => JSON.stringify({ [mark]: true }) },
  ])("goes on past a calls' file left as $damage, naming it once, never its text", async ({ why, damaged }) => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const mark = ["Hs3Wp8", "Lx2Qm7"].join("");
    const calls = `${pendingPath(storage, "cursor", "failing-session")}.calls`;
    const { hook, resultIds } = sessionHooks(storage);
    await hook({ ...read("a.ts"), hook_event_name: "preToolUse", tool_use_id: mark });
    await writeFile(calls, damaged(await readFile(calls, "utf8"), mark));
    await hook(failure("a.ts"));
    expect(existsSync(calls)).toBe(false);
    await hook({ ...read("b.ts"), hook_event_name: "preToolUse", tool_use_id: "t2" });
    await hook(failure("b.ts"));

    expect(resultIds()).toEqual([expect.stringMatching(/^unpaired-[0-9a-f]{16}$/u), "t2"]);
    expect(await failuresNaming(calls)).toEqual([{
      event: "postToolUseFailure",
      reason: `Damaged file ${calls} (this Cursor session's open tool calls) ${why}. Rerail removed it; a failure Cursor reports without a call id gets an id of its own, and the call it failed ends with the agent's turn`,
    }]);
    expect(await readFile(join(process.env.RERAIL_HOME!, HOOK_FAILURES_FILE), "utf8")).not.toContain(mark.slice(0, 6));
  });

  /** The hook failure log's reason for the calls' file at `calls` left as `[#`, `done` saying what Rerail did with it. */
  const callsNoJson = (calls: string, done = "Rerail removed it") =>
    `Damaged file ${calls} (this Cursor session's open tool calls) is not valid JSON. ${done}; a failure Cursor reports without a call id gets an id of its own, and the call it failed ends with the agent's turn`;

  // A damaged calls' file Rerail cannot remove, as when another program holds it open on Windows, stays: the hook still
  // records its event, and its one line says the file stays. The next hook names it again and removes it.
  it.each(["EPERM", "EBUSY"])("records a failure's event past a damaged calls' file it cannot remove (%s), which the next hook removes", async code => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const calls = `${pendingPath(storage, "cursor", "failing-session")}.calls`;
    const { hook, resultIds } = sessionHooks(storage);
    await hook({ ...read("a.ts"), hook_event_name: "preToolUse", tool_use_id: "t1" });
    await writeFile(calls, "[#");
    refused.set(calls, code);

    await hook(failure("a.ts"));
    expect(resultIds()).toEqual([expect.stringMatching(/^unpaired-[0-9a-f]{16}$/u)]);
    expect(await readFile(calls, "utf8")).toBe("[#");
    expect(await failuresNaming(calls)).toEqual([
      { event: "postToolUseFailure", reason: callsNoJson(calls, `Rerail could not remove it (${code}: another program held ${calls} open), so the next hook reports it again`) },
    ]);
    refused.clear();
    await hook({ ...read("b.ts"), hook_event_name: "preToolUse", tool_use_id: "t2" });
    expect((JSON.parse(await readFile(calls, "utf8")) as Array<{ toolUseId: string }>).map(call => call.toolUseId)).toEqual(["t2"]);
    expect((await failuresNaming(calls)).slice(1)).toEqual([{ event: "preToolUse", reason: callsNoJson(calls) }]);
  });

  // Two hooks meet one damaged calls' file: a failure that pairs without the session's lock, its wait for it run out,
  // takes the file as holding no call and leaves it, and the hook holding the lock names it once, removes it and keeps
  // its own call in a new file, which stays. The failure's event is held once it is out, until that hook has written.
  it("leaves a damaged calls' file to the hook holding the session's lock, whose new file stays", { timeout: 20_000 }, async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const calls = `${pendingPath(storage, "cursor", "failing-session")}.calls`;
    await handleCursorEvent({ ...read("a.ts"), hook_event_name: "preToolUse", tool_use_id: "t1" }, daemonLoop(), storage);
    await writeFile(calls, "[#");
    const left = untakenLoop();
    const reached = Promise.withResolvers<void>();
    const go = Promise.withResolvers<void>();
    const unlocked: RerailEventLoop = {
      untaken: true,
      ingest: async event => {
        reached.resolve();
        await go.promise;
        return await left.ingest(event);
      },
    };
    let pairing: Promise<unknown> = Promise.resolve();
    await withSessionLock(storage, "cursor", "failing-session", async () => {
      pairing = handleCursorEvent(failure("a.ts"), unlocked, storage);
      try {
        await reached.promise;
        expect(await readFile(calls, "utf8")).toBe("[#");
        await handleCursorEvent({ ...read("b.ts"), hook_event_name: "preToolUse", tool_use_id: "t2" }, daemonLoop(), storage);
      } finally {
        go.resolve();
      }
    });

    expect(await pairing).toEqual({});
    expect(left.events.flatMap(event => (event.kind === "result" ? [event.toolCallId] : []))).toEqual([expect.stringMatching(/^unpaired-[0-9a-f]{16}$/u)]);
    expect((JSON.parse(await readFile(calls, "utf8")) as Array<{ toolUseId: string }>).map(call => call.toolUseId)).toEqual(["t2"]);
    expect(await failuresNaming(calls)).toEqual([{ event: "preToolUse", reason: callsNoJson(calls) }]);
  });

  // An entry that is not a call, as a hand edit can leave one, costs that entry alone: the calls beside it still pair
  // the failures that come for them, where a list read whole would have lost them all.
  it("passes over an entry of the calls' file that is not a call and keeps the calls beside it", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const calls = `${pendingPath(storage, "cursor", "failing-session")}.calls`;
    const { hook, resultIds } = sessionHooks(storage);
    await hook({ ...read("a.ts"), hook_event_name: "preToolUse", tool_use_id: "t1" });
    await hook({ ...read("b.ts"), hook_event_name: "preToolUse", tool_use_id: "t2" });
    const [first, second] = JSON.parse(await readFile(calls, "utf8")) as unknown[];
    await writeFile(calls, JSON.stringify([first, { key: 7, toolUseId: "t0" }, second]));
    await hook(failure("a.ts"));
    await hook(failure("b.ts"));

    expect(resultIds()).toEqual(["t1", "t2"]);
  });

  // `rerail scrub` writes the open calls in their store's form: each call's digest and id stay as written.
  it("still ends a call whose id holds a token after rerail scrub wrote the open calls' file", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const id = `t-${["glpat", "-x7Kq2mZ9vL4pR8tN1wB6"].join("")}`;
    await handleCursorEvent({ ...read("missing.ts"), hook_event_name: "preToolUse", tool_use_id: id }, daemonLoop(), storage);
    const file = join(storage, "cursor-pending", `${createHash("sha256").update("failing-session").digest("hex")}.json.calls`);

    await rewrittenAsScrubbed(file);

    const calls = JSON.parse(await readFile(file, "utf8")) as Array<{ toolUseId: unknown }>;
    expect(calls.map(call => call.toolUseId)).toContain(id);
    const loop = daemonLoop();
    await handleCursorEvent(failure("missing.ts"), loop, storage);
    expect(loop.events.flatMap(event => (event.kind === "result" ? [[event.toolCallId, event.failed]] : []))).toEqual([[id, true]]);
  });

  it("gives two failures of the same tool and input the ids of both calls, and never the id of a call that ended", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const hooks = [
      { ...read("missing.ts"), hook_event_name: "preToolUse", tool_use_id: "t1" },
      { ...read("missing.ts"), hook_event_name: "preToolUse", tool_use_id: "t2" },
      failure("missing.ts"),
      failure("missing.ts"),
      { ...read("a.ts"), hook_event_name: "preToolUse", tool_use_id: "t3" },
      { ...read("a.ts"), hook_event_name: "postToolUse", tool_use_id: "t3", tool_output: "x" },
      failure("a.ts"),
    ];
    const results: unknown[] = [];
    for (const input of hooks) {
      const loop = daemonLoop();
      await handleCursorEvent(input, loop, storage);
      results.push(...loop.events.flatMap(event => (event.kind === "result" ? [event.toolCallId] : [])));
    }
    expect(results).toEqual(["t2", "t1", "t3", expect.stringMatching(/^unpaired-[0-9a-f]{16}$/u)]);
  });

  // A hook that leaves its event for a daemon that is not reading holds no session lock: parallel calls' hooks then
  // keep their calls under the lock each takes for that write, so no call's entry is lost.
  it("keeps every call of parallel preToolUse hooks that leave their events, so each failure ends its own call", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    const paths = Array.from({ length: 8 }, (_, index) => `missing-${index}.ts`);
    await Promise.all(paths.map(async (path, index) => {
      await handleCursorEvent({ ...read(path), hook_event_name: "preToolUse", tool_use_id: `t${index}` }, untakenLoop(), storage);
    }));
    const results: unknown[] = [];
    for (const path of paths) {
      const loop = daemonLoop();
      await handleCursorEvent(failure(path), loop, storage);
      results.push(...loop.events.flatMap(event => (event.kind === "result" ? [event.toolCallId] : [])));
    }
    expect(results).toEqual(paths.map((_, index) => `t${index}`));
  });

  // Such failures pair and forget their call in one step under the session's lock, so two that run side by side
  // while the daemon is not reading never both take the latest call's id.
  it("gives parallel id-less failures of the same tool and input that leave their events the ids of both calls", async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    for (const id of ["t1", "t2"]) await handleCursorEvent({ ...read("missing.ts"), hook_event_name: "preToolUse", tool_use_id: id }, untakenLoop(), storage);
    const loops = [untakenLoop(), untakenLoop()];
    await Promise.all(loops.map(async loop => await handleCursorEvent(failure("missing.ts"), loop, storage)));
    const results = loops.flatMap(loop => loop.events.flatMap(event => (event.kind === "result" ? [event.toolCallId] : [])));
    expect(results.sort()).toEqual(["t1", "t2"]);
  });

  // A hook the daemon answers holds the session's lock through its run: such a failure then pairs without the lock and
  // leaves its event all the same, and forgets its call once the lock is free.
  it("leaves the event of an id-less failure whose session's lock another hook holds, paired with its call", { timeout: 20_000 }, async () => {
    const root = await temporaryDirectory({ started: false });
    const storage = join(root, "sessions");
    await handleCursorEvent({ ...read("missing.ts"), hook_event_name: "preToolUse", tool_use_id: "t1" }, untakenLoop(), storage);
    const taken = Promise.withResolvers<void>();
    const release = Promise.withResolvers<void>();
    const holding = withSessionLock(storage, "cursor", "failing-session", async () => {
      taken.resolve();
      await release.promise;
    });
    let settled = false;
    try {
      await taken.promise;
      const loop = untakenLoop();
      const answered = handleCursorEvent(failure("missing.ts"), loop, storage).finally(() => {
        settled = true;
      });
      await vi.waitFor(() => {
        expect(loop.events.flatMap(event => (event.kind === "result" ? [event.toolCallId] : []))).toEqual(["t1"]);
      }, { timeout: 10_000 });
      // The event is left while the lock is still held: the hook waits for it only to forget its call (`leftAnswer`).
      expect(settled).toBe(false);
      release.resolve();
      expect(await answered).toEqual({});
    } finally {
      release.resolve();
      await holding;
    }
    // The call is forgotten: a later failure of the same Read matches no open call.
    const later = daemonLoop();
    await handleCursorEvent(failure("missing.ts"), later, storage);
    expect(later.events.flatMap(event => (event.kind === "result" ? [event.toolCallId] : []))).toEqual([expect.stringMatching(/^unpaired-/u)]);
  });
});

/** A code rule that steers every `print(` in a Python file. */
const NO_PRINT = codeRuleSchema.parse({
  format: "rerail.policy/v1", id: "test:no-print", revision: 1, mode: "steer",
  scope: { include: ["**/*.py"], exclude: [] },
  clauses: [{
    id: "no-print",
    violation: { code: "PRINT", anchor: "witness.span", message: "Use logging" },
    forbid: { regex: { pattern: "\\bprint\\(", source: "file.content" } },
  }],
});

describe("a simulated Cursor cloud run against a running daemon", () => {
  /**
   * A Git repository under `root` with `NO_PRINT` on, served by a daemon, and hook options that take the daemon path a
   * coding agent's hook takes and read the database the daemon serves.
   */
  async function servedRepository(root: string): Promise<{ repository: string; options: HookOptions }> {
    const repository = join(root, "repository");
    await mkdir(repository, { recursive: true });
    execFileSync("git", ["init", "-q"], { cwd: repository });
    execFileSync("git", ["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "first"], { cwd: repository });
    setUpTestRepository(repository, { library: [{ kind: "code", rule: NO_PRINT }] });
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    await startNativeTestDaemon(repository);
    return { repository, options: { storageRoot: join(root, "sessions") } };
  }

  /** The kind and sequence of each event the database records for session `sessionId`, in order. */
  function sessionEvents(sessionId: string): Array<{ kind: string; sequence: number }> {
    const database = new Database(defaultRerailDatabasePath(), { readonly: true });
    try {
      return database.prepare<[string], { kind: string; sequence: number }>("SELECT kind, sequence FROM events WHERE session_id = ? ORDER BY sequence").all(sessionId);
    } finally {
      database.close();
    }
  }

  /**
   * Waits until the daemon's code-rule evaluator for session `sessionId` has opened, and gives the sequence of the
   * session's last event then. A session's first code-rule boundaries are answered while its evaluator opens (CC-8's cold
   * start), and their edits are checked at a later boundary, which on a loaded machine can come after a run's last hook.
   * Each probe is a `stop` of a turn of its own (its `generation_id`, or the daemon takes it for the same turn end again
   * and records nothing) that edits nothing; the evaluator is open once a probe's turn end is recorded with no
   * `code-rules-pending` event beside it.
   */
  async function awaitCodeRulesOpen(repository: string, sessionId: string, options: HookOptions): Promise<number> {
    const count = (kind: string) => sessionEvents(sessionId).filter(event => event.kind === kind).length;
    let probes = 0;
    await expect.poll(async () => {
      const before = { turnEnds: count("turn-end"), pending: count("code-rules-pending") };
      const turn = { session_id: sessionId, cwd: repository, generation_id: `open-probe-${++probes}` };
      await runCursorHook({ ...turn, hook_event_name: "stop", status: "completed", loop_count: 0 }, options);
      return count("turn-end") > before.turnEnds && count("code-rules-pending") === before.pending;
    }, { timeout: 30_000, interval: 20 }).toBe(true);
    return sessionEvents(sessionId).at(-1)!.sequence;
  }

  /**
   * Cursor's hooks for an edit that breaks the rule, the end of the agent's run and one more tool call, with no
   * `sessionStart`, sent once the session's code rules are open: each answer, and the kinds the database records for the
   * session in order, the session's start and prompt and then the events of those hooks.
   */
  async function editRun(repository: string, sessionId: string, options: HookOptions): Promise<{ answers: HookOutput[]; kinds: string[] }> {
    const opened = await awaitCodeRulesOpen(repository, sessionId, options);
    const common = { session_id: sessionId, cwd: repository };
    const file = join(repository, "app.py");
    const content = "print(1)\n";
    const write = { ...common, tool_name: "Write", tool_use_id: "write-1", tool_input: { file_path: file, content } };
    const read = { ...common, tool_name: "Read", tool_use_id: "read-1", tool_input: { file_path: file } };
    const run = (input: HookInput) => runCursorHook(input, options);
    await run({ ...write, hook_event_name: "preToolUse" });
    await writeFile(file, content);
    const answers = [
      await run({ ...write, hook_event_name: "postToolUse", tool_output: "ok" }),
      await run({ ...common, hook_event_name: "stop", status: "completed", loop_count: 0 }),
      await run({ ...read, hook_event_name: "postToolUse", tool_output: content }),
    ];
    const recorded = sessionEvents(sessionId).filter(event =>
      event.kind === "session-start" || event.kind === "user-prompt" || (event.sequence > opened && ["call", "result", "turn-end"].includes(event.kind)));
    return { answers, kinds: recorded.map(event => event.kind) };
  }

  it("records every event under the agent's session id, steers the edit, and gives the note with the first postToolUse only", { timeout: 60_000 }, async () => {
    const root = await temporaryDirectory({ started: false });
    const { repository, options } = await servedRepository(root);
    await markCursorCloud();

    const { answers: [first, stop, second], kinds } = await editRun(repository, "cloud-session", options);

    // The prompt that started the session fired no hook: a stand-in for it follows the start.
    expect(kinds).toEqual(["session-start", "user-prompt", "call", "result", "turn-end", "result"]);
    expect(String(first!.additional_context)).toMatch(/^Rerail is on in this repo/u);
    expect(JSON.stringify(second)).not.toContain("Rerail is on in this repo");
    expect(JSON.stringify([first, stop, second])).toContain("test:no-print");
  });

  it("runs the same hooks as on a person's machine without the marker: the events and the steer, and no note", { timeout: 60_000 }, async () => {
    const root = await temporaryDirectory({ started: false });
    const { repository, options } = await servedRepository(root);

    const { answers, kinds } = await editRun(repository, "local-session", options);

    expect(kinds).toEqual(["call", "result", "turn-end", "result"]);
    expect(JSON.stringify(answers)).not.toContain("Rerail is on in this repo");
    expect(JSON.stringify(answers)).toContain("test:no-print");
  });

  it("checks a Write whose tool_use_id a failed Read of the same file used first, as Cursor was seen to send", { timeout: 60_000 }, async () => {
    const root = await temporaryDirectory({ started: false });
    const { repository, options } = await servedRepository(root);
    const sessionId = "reused-id-session";
    const common = { session_id: sessionId, cwd: repository, tool_use_id: "reused-1" };
    const file = join(repository, "app.py");
    const run = (input: HookInput) => runCursorHook(input, options);
    const read = { ...common, tool_name: "Read", tool_input: { file_path: file } };
    const write = { ...common, tool_name: "Write", tool_input: { file_path: file, content: "print(1)\n" } };
    // The reused id is tested once the rules answer, not by the later walk a cold start leaves the edit to.
    await awaitCodeRulesOpen(repository, sessionId, options);

    await run({ ...read, hook_event_name: "preToolUse" });
    await run({ ...read, hook_event_name: "postToolUseFailure", error_message: "File not found", failure_type: "error", is_interrupt: false });
    await run({ ...write, hook_event_name: "preToolUse" });
    await writeFile(file, "print(1)\n");
    const result = await run({ ...write, hook_event_name: "postToolUse", tool_output: "ok" });

    expect(String(result.additional_context)).toContain("- `app.py:1:1` — Use logging [test:no-print]");
  });
});
