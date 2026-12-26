import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { sendDaemonRequest, stubDaemonRequest } from "../../runtime/support/daemon-request.js";
/** Attach-retry tests replace daemon discovery, which polls on real timers, with a daemon that is already up. */
const daemonRoute = vi.hoisted(() => ({ start: undefined as (() => Promise<unknown>) | undefined }));
vi.mock("../../../src/runtime/daemon-control.js", async () => {
  const actual = await vi.importActual<typeof import("../../../src/runtime/daemon-control.js")>("../../../src/runtime/daemon-control.js");
  return {
    ...actual,
    startDaemonForPackage: (...args: Parameters<typeof actual.startDaemonForPackage>) =>
      daemonRoute.start?.() ?? actual.startDaemonForPackage(...args),
  };
});
/** The detach and reattach the extension hands OMP's commands, which `/rerail-uninstall` runs around a removal that fails. */
const hostCommands = vi.hoisted(() => ({
  detach: undefined as (() => Promise<void>) | undefined,
  reattach: undefined as (() => Promise<void>) | undefined,
}));
vi.mock("../../../src/harness/host-commands.js", async () => {
  const actual = await vi.importActual<typeof import("../../../src/harness/host-commands.js")>("../../../src/harness/host-commands.js");
  return {
    ...actual,
    registerHostCommands: (...args: Parameters<typeof actual.registerHostCommands>) => {
      hostCommands.detach = args[1].detach;
      hostCommands.reattach = args[1].reattach;
      actual.registerHostCommands(...args);
    },
  };
});
/**
 * Under Node the extension reads where Rerail was never started through the built package, loaded at run time; with no
 * build here it loads the source instead, and the check is watched, so a test can wait for it to answer.
 */
vi.mock("../../../src/engine/package-root.js", async () => {
  const actual = await vi.importActual<typeof import("../../../src/engine/package-root.js")>("../../../src/engine/package-root.js");
  return { ...actual, ENTRY_POINTS: { ...actual.ENTRY_POINTS, offHere: "src/harness/off-here.ts" } };
});
vi.mock("../../../src/harness/off-here.js", async () => {
  const actual = await vi.importActual<typeof import("../../../src/harness/off-here.js")>("../../../src/harness/off-here.js");
  return { ...actual, offHereNote: vi.fn(actual.offHereNote) };
});
import Database from "better-sqlite3";
import type { CustomMessagePayload, ExtensionAPI, ExtensionContext } from "@oh-my-pi/pi-coding-agent";
import { z } from "zod";
import {
  RULE_MESSAGE_TYPE,
  STEER_LINE_MESSAGE_TYPE,
  defaultRerailDatabasePath,
  resetRepositoryHistory,
  steerBlock,
  steerOrigin,
  type ConversationRule,
  type RuleMode,
  type AdapterDelivery,
  type SteerRule,
  openRerailDatabase,
  setRuleSetting,
  CodeRuleBridge,
  agentSession,
} from "../../../src/engine/index.js";
import { createConversationRulesExtension } from "../../../src/hosts/omp/extension.js";
import { NativeSessionClient, offHereLine, offHereNote } from "../../../src/harness/index.js";
import { EVENTS_DROPPED_ENTRY_TYPE, SqliteSessionReader, isRerailStarted } from "../../../src/runtime/index.js";
import { steerDashboard } from "../../../src/presentation/index.js";
import { closeNativeTestDaemons, startNativeTestDaemon } from "../../support/native-daemon.js";
import { setUpTestRepository } from "../../support/repository-rules.js";
import { startTestRepository, stopTestRepository } from "../../support/started-repository.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import { withAutostartOn } from "../../support/environment/autostart.js";
import { withExperiments } from "../../support/environment/experiments.js";

withExperiments("CONVERSATION_RULES", "SEMANTIC_TOOLS");
// The attach starts or replaces a daemon only with autostart on, as a person's shell has it.
withAutostartOn();

/** The steer block a `mode` conversation rule delivers for a step of the conversation. */
function deliveredSteer(ruleId: string, guidance: string, mode: RuleMode = "steer"): string {
  return steerBlock({ kind: "tool" }, [{ ruleId, mode, message: guidance }]);
}

/** The rules a `mode` rule's steer names, linked the way the OMP adapter links them for `cwd`. */
async function deliveredRules(cwd: string, ruleId: string, mode: RuleMode = "steer"): Promise<SteerRule[]> {
  const dashboard = await steerDashboard(cwd);
  const origin = steerOrigin(ruleId);
  return [{
    id: ruleId,
    state: mode === "log" ? "logged" : "steered",
    ...(origin === undefined ? {} : { origin }),
    ...(dashboard === undefined ? {} : { url: `${dashboard}#rule/${encodeURIComponent(ruleId)}` }),
  }];
}

// Every test here builds real sessions (native model, engine, rule catalog); on a loaded CI runner a
// build alone can pass the 5 s default, whichever test happens to pay the cold start.
vi.setConfig({ testTimeout: 30_000 });

type Handler = (event: unknown, context: ExtensionContext) => unknown;
type CommandHandler = (args: string, context: { ui: { notify(message: string, level: string): void } }) => Promise<void>;
const temporaryDirectories: string[] = [];
/** Real timer captured before any fake-timer install: lets pending file I/O settle under fake timers. */
const realSetTimeout = setTimeout;
const settleIo = (): Promise<void> => {
  const { promise, resolve: done } = Promise.withResolvers<void>();
  realSetTimeout(done, 50);
  return promise;
};

const originalRerailHome = process.env.RERAIL_HOME;
const shutdowns: Array<() => Promise<unknown>> = [];

afterEach(async () => {
  for (const shutdown of shutdowns.splice(0)) await shutdown();
  daemonRoute.start = undefined;
  await closeNativeTestDaemons();
  vi.restoreAllMocks();
  vi.useRealTimers();
  if (originalRerailHome === undefined) delete process.env.RERAIL_HOME;
  else process.env.RERAIL_HOME = originalRerailHome;
  for (const path of temporaryDirectories.splice(0)) removeFolderSync(path);
});

interface RegisteredTool {
  name: string;
  execute(id: string, input: unknown): Promise<unknown>;
}

/**
 * A checkout whose repository is started and set up with `rules` added, unless `started` is false; a Git repository
 * with `git`. Only rules a repository adds run.
 */
async function createHarness({ started = true, git = false, rules = [] }: { started?: boolean; git?: boolean; rules?: readonly ConversationRule[] } = {}) {
  const cwd = mkdtempSync(join(tmpdir(), "rerail-omp-extension-"));
  process.env.RERAIL_HOME = join(cwd, "home");
  temporaryDirectories.push(cwd);
  if (git) execFileSync("git", ["init", "--quiet", cwd]);
  const repositoryKey = started ? setUpTestRepository(cwd, { library: rules.map(rule => ({ kind: "conversation" as const, rule })) }) : undefined;
  await startNativeTestDaemon(cwd);
  const handlers = new Map<string, Handler>();
  const commands = new Map<string, CommandHandler>();
  const messages: Array<{ message: Exclude<CustomMessagePayload, string>; options: unknown }> = [];
  const entries: Array<{ customType: string; data: unknown }> = [];
  const pi = {
    zod: z,
    on(event: string, handler: Handler) {
      handlers.set(event, handler);
    },
    sendMessage(message: Exclude<CustomMessagePayload, string>, options: unknown) {
      messages.push({ message, options });
    },
    appendEntry(customType: string, data: unknown) {
      entries.push({ customType, data });
    },
    setLabel() {},
    registerTool() {},
    registerCommand(name: string, options: { handler: CommandHandler }) {
      commands.set(name, options.handler);
    },
    registerMessageRenderer() {},
  } as unknown as ExtensionAPI;
  const context = {
    cwd,
    sessionManager: { getSessionId: () => "omp-test-session", getBranch: () => [] },
    isIdle: () => false,
    hasPendingMessages: () => true,
  } as unknown as ExtensionContext;
  shutdowns.push(async () => handlers.get("session_shutdown")?.({}, context));
  return { handlers, commands, messages, entries, pi, context, repositoryKey };
}

function receiptCount(context: ExtensionContext): number {
  const database = new Database(defaultRerailDatabasePath(), { readonly: true });
  try {
    const row = database.prepare<[], { total: number }>("SELECT COUNT(*) AS total FROM events WHERE kind = 'steering-delivered'").get();
    return row!.total;
  } finally {
    database.close();
  }
}

const sentenceRule: ConversationRule = {
  id: "checkout",
  mode: "steer",
  reference: "Guest checkout remains available.",
  match: { operator: "gte", threshold: 0.99 },
  sample: { source: "assistant-text", boundary: "sentence", minimumTokens: 1 },
  action: { content: "Check checkout requirements." },
  repeat: { mode: "once" },
};

describe("OMP conversation-rules extension", () => {
  it.each([["on", "1"], ["off", "0"]] as const)("registers conversation_rules, /cosine-rules and the semantic tools only while their experiments are %s", async (state, value) => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_CONVERSATION_RULES", value);
    vi.stubEnv("RERAIL_EXPERIMENTAL_SEMANTIC_TOOLS", value);
    const harness = await createHarness();
    const tools: string[] = [];
    harness.pi.registerTool = ((tool: { name: string }) => { tools.push(tool.name); }) as typeof harness.pi.registerTool;
    createConversationRulesExtension({ modelPath: resolve("model") })(harness.pi);
    const experimental = ["conversation_rules", "rerail_mark", "rerail_select", "rerail_project", "rerail_relate"];
    expect(tools.filter(name => experimental.includes(name)).sort()).toEqual(state === "on" ? [...experimental].sort() : []);
    expect(harness.commands.has("cosine-rules")).toBe(state === "on");
  });

  it("marks OMP's environment, which its shell tool inherits, as a coding agent's session", async () => {
    const harness = await createHarness();
    expect(agentSession()).toBeUndefined();
    createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
    // `rerail start` the agent runs in OMP's shell is then the agent's, which accepts no checkout into a repository.
    expect(agentSession()).toEqual({ agent: "OMP", variable: "OMP_CODING_AGENT" });
  });

  it.each(["steer", "block"] as const)("steers immediately when a streamed sentence matches a %s rule", async mode => {
    const harness = await createHarness({ rules: [{ ...sentenceRule, mode }] });
    createConversationRulesExtension({
      modelPath: resolve("model"),
      registerTool: false,
      registerCommand: false,
    })(harness.pi);

    await harness.handlers.get("session_start")?.({ type: "session_start" }, harness.context);
    await harness.handlers.get("message_update")?.(
      {
        type: "message_update",
        message: {
          role: "assistant",
          timestamp: 100,
          responseId: "response-1",
        },
        assistantMessageEvent: {
          type: "text_delta",
          delta: "Guest checkout remains available. Next",
        },
      },
      harness.context,
    );

    expect(harness.messages).toEqual([
      {
        message: {
          customType: RULE_MESSAGE_TYPE,
          content: deliveredSteer("checkout", "Check checkout requirements.", mode),
          display: true,
          details: { requested: mode, mechanism: "native-queue", sessionId: "omp-test-session", rules: await deliveredRules(harness.context.cwd, "checkout", mode) },
        },
        options: { deliverAs: "steer" },
      },
    ]);
    expect(harness.entries).toEqual([
      expect.objectContaining({
        customType: "rerail.match",
        data: expect.objectContaining({ ruleId: "checkout", mode }),
      }),
    ]);
    expect(receiptCount(harness.context)).toBe(1);
  });

  it("records accepted guidance delivered while the agent is idle", async () => {
    const idleRule: ConversationRule = { ...sentenceRule, sample: { source: "user-input", boundary: "message" } };
    const harness = await createHarness({ rules: [idleRule] });
    Object.assign(harness.context, {
      isIdle: () => true,
      hasPendingMessages: () => false,
    });
    createConversationRulesExtension({
      modelPath: resolve("model"),
      registerTool: false,
      registerCommand: false,
    })(harness.pi);

    await harness.handlers.get("session_start")?.({ type: "session_start" }, harness.context);
    await harness.handlers.get("before_agent_start")?.({
      type: "before_agent_start",
      prompt: "Guest checkout remains available.",
    }, harness.context);

    expect(harness.messages).toHaveLength(1);
    expect(receiptCount(harness.context)).toBe(1);
  });

  it("does not count a rejected native send", async () => {
    const harness = await createHarness({ rules: [sentenceRule] });
    harness.pi.sendMessage = () => { throw new Error("host rejected guidance"); };
    createConversationRulesExtension({
      modelPath: resolve("model"), registerTool: false, registerCommand: false,
    })(harness.pi);
    await harness.handlers.get("session_start")?.({ type: "session_start" }, harness.context);
    await expect(harness.handlers.get("message_update")?.({
      type: "message_update",
      message: { role: "assistant", timestamp: 100, responseId: "response-1" },
      assistantMessageEvent: { type: "text_delta", delta: "Guest checkout remains available. Next" },
    }, harness.context)).rejects.toThrow("host rejected guidance");
    expect(receiptCount(harness.context)).toBe(0);
  });

  it("runs the repository's conversation rules, except one switched off in the repository", async () => {
    const harness = await createHarness({
      rules: [
        { ...sentenceRule, action: { content: "From the library." } },
        { ...sentenceRule, id: "switched-off", action: { content: "Switched off." } },
      ],
    });
    const database = openRerailDatabase(defaultRerailDatabasePath());
    try {
      setRuleSetting(database, {
        owner: { kind: "repository", repositoryKey: harness.repositoryKey! }, folder: "", targetKind: "rule", targetId: "switched-off", on: false, mode: null,
      });
    } finally {
      database.$client.close();
    }
    createConversationRulesExtension({
      modelPath: resolve("model"),
      registerTool: false,
      registerCommand: false,
    })(harness.pi);

    await harness.handlers.get("session_start")?.({ type: "session_start" }, harness.context);
    await harness.handlers.get("message_update")?.(
      {
        type: "message_update",
        message: { role: "assistant", timestamp: 100, responseId: "response-1" },
        assistantMessageEvent: { type: "text_delta", delta: "Guest checkout remains available. Next" },
      },
      harness.context,
    );

    expect(harness.messages.map(sent => sent.message.content)).toEqual([
      deliveredSteer("checkout", "From the library."),
    ]);
    expect(harness.entries.map(entry => (entry.data as { ruleId: string }).ruleId)).toEqual(["checkout"]);
  });

  it("counts after-gap repeats across separate agent runs", async () => {
    const harness = await createHarness({ rules: [{ ...sentenceRule, repeat: { mode: "after-gap", gapTurns: 2 } }] });
    createConversationRulesExtension({
      modelPath: resolve("model"),
      registerTool: false,
      registerCommand: false,
    })(harness.pi);
    await harness.handlers.get("session_start")?.({ type: "session_start" }, harness.context);

    const streamSentence = async (responseId: string, timestamp: number) => {
      await harness.handlers.get("message_update")?.(
        {
          type: "message_update",
          message: { role: "assistant", timestamp, responseId },
          assistantMessageEvent: { type: "text_delta", delta: "Guest checkout remains available. Next" },
        },
        harness.context,
      );
    };
    const finishTurn = async (responseId: string, timestamp: number) => {
      await harness.handlers.get("turn_end")?.(
        {
          type: "turn_end",
          turnIndex: 0,
          message: { role: "assistant", timestamp, responseId, content: [] },
          toolResults: [],
        },
        harness.context,
      );
    };

    await streamSentence("response-1", 1);
    await finishTurn("response-1", 1);
    await streamSentence("response-2", 2);
    await finishTurn("response-2", 2);
    await streamSentence("response-3", 3);

    expect(harness.messages).toHaveLength(2);
  });

  it("samples awaited tool calls and tolerates malformed tool arguments", async () => {
    const toolRule: ConversationRule = {
      ...sentenceRule,
      id: "tool-input",
      reference: '{"checkout":"Guest checkout remains available."}',
      mode: "log",
      sample: { source: "tool:submit", boundary: "tool-call", minimumTokens: 1 },
      action: { content: "Observe the tool." },
    };
    const harness = await createHarness({ rules: [toolRule] });
    createConversationRulesExtension({
      modelPath: resolve("model"),
      registerTool: false,
      registerCommand: false,
    })(harness.pi);
    await harness.handlers.get("session_start")?.({ type: "session_start" }, harness.context);

    await harness.handlers.get("tool_call")?.(
      {
        type: "tool_call",
        toolCallId: "tool-1",
        toolName: "submit",
        input: { checkout: "Guest checkout remains available." },
      },
      harness.context,
    );
    const circular: { self?: unknown } = {};
    circular.self = circular;
    await harness.handlers.get("tool_call")?.(
      {
        type: "tool_call",
        toolCallId: "tool-2",
        toolName: "submit",
        input: circular,
      },
      harness.context,
    );
    await harness.handlers.get("tool_call")?.(
      {
        type: "tool_call",
        toolCallId: "tool-3",
        toolName: "submit",
        input: { checkout: 1n },
      },
      harness.context,
    );

    expect(harness.messages).toEqual([]);
    expect(harness.entries).toEqual([
      expect.objectContaining({
        customType: "rerail.match",
        data: expect.objectContaining({
          ruleId: "tool-input",
          source: "tool:submit",
          boundary: "tool-call",
          mode: "log",
        }),
      }),
    ]);
  });

  it("steers on a structural tool-call rule and ignores the tool result that echoes it", async () => {
    const forcePush: ConversationRule = {
      id: "no-force-push",
      mode: "log",
      match: { field: "input.command", regex: "\\bgit\\s+push\\b[^\\n]*--force\\b" },
      sample: { source: "tool:bash", boundary: "tool-call" },
      action: { content: "Do not force-push." },
      repeat: { mode: "always" },
    };
    const harness = await createHarness({ rules: [forcePush] });
    createConversationRulesExtension({
      modelPath: resolve("model"),
      registerTool: false,
      registerCommand: false,
    })(harness.pi);
    await harness.handlers.get("session_start")?.({ type: "session_start" }, harness.context);

    const call = (toolCallId: string, command: string) => harness.handlers.get("tool_call")?.(
      { type: "tool_call", toolCallId, toolName: "bash", input: { command } },
      harness.context,
    );
    await call("tool-1", "git push origin feature/auth");
    await call("tool-2", "git push --force origin main");
    await harness.handlers.get("tool_result")?.(
      {
        type: "tool_result",
        toolCallId: "tool-2",
        toolName: "bash",
        input: { command: "git status" },
        content: [{ type: "text", text: "hint: git push --force origin main was rejected" }],
        isError: false,
      },
      harness.context,
    );

    expect(harness.entries).toEqual([
      expect.objectContaining({
        customType: "rerail.match",
        data: expect.objectContaining({ ruleId: "no-force-push", source: "tool:bash", boundary: "tool-call", mode: "log" }),
      }),
    ]);
  });

  it("detaches the current OMP runtime when Rerail is stopped in the repository", async () => {
    const harness = await createHarness({ rules: [sentenceRule] });
    const notices: Array<{ message: string; level: string }> = [];
    createConversationRulesExtension({
      modelPath: resolve("model"),
      registerTool: false,
    })(harness.pi);
    await harness.handlers.get("session_start")?.({ type: "session_start" }, harness.context);

    const stop = harness.commands.get("rerail-stop");
    if (stop === undefined) throw new Error("OMP extension did not register rerail-stop");
    await stop("", { ui: { notify(message, level) { notices.push({ message, level }); } } });
    await harness.handlers.get("session_start")?.({ type: "session_start" }, harness.context);
    await harness.handlers.get("before_agent_start")?.(
      { type: "before_agent_start", prompt: "Guest checkout remains available." },
      harness.context,
    );

    expect(isRerailStarted(harness.context.cwd)).toBe(false);
    expect(notices).toEqual([{ message: expect.stringContaining("○ Rerail is stopped in"), level: "info" }]);
    expect(harness.messages).toEqual([]);
  }, 30_000); // `/rerail-stop` runs the real CLI, a Node process of its own.

  it("stops Rerail in the database the extension was configured with, not the Rerail home's", async () => {
    const harness = await createHarness();
    const configured = join(harness.context.cwd, "configured", "rules.sqlite");
    startTestRepository(harness.context.cwd, configured);
    createConversationRulesExtension({
      modelPath: resolve("model"),
      databasePath: configured,
      registerTool: false,
    })(harness.pi);
    await harness.handlers.get("session_start")?.({ type: "session_start" }, harness.context);

    const stop = harness.commands.get("rerail-stop");
    if (stop === undefined) throw new Error("OMP extension did not register rerail-stop");
    await stop("", { ui: { notify() {} } });

    expect(isRerailStarted(harness.context.cwd, configured)).toBe(false);
    // The home's database, which this extension does not read, is left as it was.
    expect(isRerailStarted(harness.context.cwd)).toBe(true);
  }, 30_000); // `/rerail-stop` runs the real CLI, a Node process of its own.

  it("records and steers nothing in a repository where Rerail was never started", async () => {
    const harness = await createHarness({ started: false });
    createConversationRulesExtension({
      modelPath: resolve("model"),
      registerTool: false,
    })(harness.pi);
    await harness.handlers.get("session_start")?.({ type: "session_start" }, harness.context);
    await harness.handlers.get("before_agent_start")?.(
      { type: "before_agent_start", prompt: "Guest checkout remains available." },
      harness.context,
    );

    expect(harness.messages).toEqual([]);
    const reader = new SqliteSessionReader(defaultRerailDatabasePath());
    try {
      expect(reader.session("omp-test-session")).toBeUndefined();
    } finally {
      reader.close();
    }
  });

  describe("at the start of a session where Rerail is off", () => {
    /** What these tests use of a harness: OMP's handlers, the extension API and the session's context. */
    interface OffHarness { handlers: Map<string, Handler>; pi: ExtensionAPI; context: ExtensionContext }
    /** The harness's OMP, with the notifications it shows the person collected in `notes`. */
    function install(harness: OffHarness): string[] {
      const notes: string[] = [];
      Object.assign(harness.context, { ui: { notify: (message: string) => { notes.push(message); } } });
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      return notes;
    }
    /** Starts the session, then waits for the off-here check it starts, which nothing else waits for, to answer. */
    async function startSession(harness: OffHarness): Promise<void> {
      vi.mocked(offHereNote).mockClear();
      await harness.handlers.get("session_start")?.({ type: "session_start" }, harness.context);
      await vi.waitFor(() => expect(offHereNote).toHaveReturned());
      await settleIo();
    }

    it("says once per session that Rerail is off in a Git repository it was never started in, and how to turn it on", async () => {
      const harness = await createHarness({ started: false, git: true });
      const notes = install(harness);
      await startSession(harness);
      expect(notes).toEqual([offHereLine("omp")]);
      expect(notes).toEqual(["Rerail ○ off in this repo · /rerail-start turns it on · /rerail-stop hides this note"]);

      // A turn, and OMP initialising the same session again, do not repeat it.
      await harness.handlers.get("before_agent_start")?.({ type: "before_agent_start", prompt: "Hello." }, harness.context);
      await harness.handlers.get("session_start")?.({ type: "session_start" }, harness.context);
      await harness.handlers.get("session_tree")?.({ type: "session_tree" }, harness.context);
      await settleIo();
      expect(notes).toHaveLength(1);
    });

    it("says nothing in a repository the person stopped Rerail in, and checks only once per session", async () => {
      const harness = await createHarness({ started: false, git: true });
      startTestRepository(harness.context.cwd);
      stopTestRepository(harness.context.cwd);
      const notes = install(harness);
      await startSession(harness);
      expect(notes).toEqual([]);

      // The answer holds for the session: OMP initialising it again (on Bun, a CLI run each time) does not ask again.
      vi.mocked(offHereNote).mockClear();
      await harness.handlers.get("session_start")?.({ type: "session_start" }, harness.context);
      await harness.handlers.get("session_tree")?.({ type: "session_tree" }, harness.context);
      await settleIo();
      expect(offHereNote).not.toHaveBeenCalled();
    });

    it("says nothing in a folder outside Git, and checks only once per session", async () => {
      const harness = await createHarness({ started: false });
      const notes = install(harness);
      await startSession(harness);
      expect(notes).toEqual([]);
      vi.mocked(offHereNote).mockClear();
      await harness.handlers.get("session_start")?.({ type: "session_start" }, harness.context);
      await settleIo();
      expect(offHereNote).not.toHaveBeenCalled();
    });

    it("says nothing where Rerail is started, and attaches as before", async () => {
      const harness = await createHarness({ git: true, rules: [sentenceRule] });
      const notes = install(harness);
      vi.mocked(offHereNote).mockClear();
      await harness.handlers.get("session_start")?.({ type: "session_start" }, harness.context);
      // Attached: the first prompt carries the session-start note, hidden from the person.
      await expect(harness.handlers.get("before_agent_start")?.({ type: "before_agent_start", prompt: "Hello." }, harness.context))
        .resolves.toMatchObject({ message: { display: false } });
      await settleIo();
      expect(offHereNote).not.toHaveBeenCalled();
      expect(notes).toEqual([]);
    });
  });

  it("retires the live owner before rebuilding the same OMP session through a conversation rules reload", async () => {
    const harness = await createHarness({ rules: [sentenceRule] });
    createConversationRulesExtension({
      modelPath: resolve("model"),
      registerTool: false,
    })(harness.pi);
    await harness.handlers.get("session_start")?.({ type: "session_start" }, harness.context);

    const reload = harness.commands.get("cosine-rules");
    if (reload === undefined) throw new Error("OMP extension did not register the cosine-rules command");
    await reload("reload", { ui: { notify() {} } });
    await harness.handlers.get("message_update")?.(
      {
        type: "message_update",
        message: { role: "assistant", timestamp: 101, responseId: "response-after-reload" },
        assistantMessageEvent: { type: "text_delta", delta: "Guest checkout remains available. Next" },
      },
      harness.context,
    );

    expect(harness.messages).toHaveLength(1);
    expect(harness.entries.filter((entry) => entry.customType === "rerail.match")).toHaveLength(1);
  });

  it("keeps recording and delivering guidance after an in-place reset beneath the daemon", async () => {
    const harness = await createHarness({ rules: [{ ...sentenceRule, repeat: { mode: "always" } }] });
    createConversationRulesExtension({
      modelPath: resolve("model"),
      registerTool: false, registerCommand: false,
    })(harness.pi);
    await harness.handlers.get("session_start")?.({}, harness.context);
    const emit = (responseId: string) => harness.handlers.get("message_update")?.({
      message: { role: "assistant", timestamp: 100, responseId },
      assistantMessageEvent: { type: "text_delta", delta: "Guest checkout remains available. Next" },
    }, harness.context);
    await emit("before-reset");
    const databasePath = defaultRerailDatabasePath();
    resetRepositoryHistory(databasePath, harness.repositoryKey!);
    await emit("after-reset");

    expect(harness.messages.map(sent => sent.message.content)).toEqual([
      deliveredSteer("checkout", "Check checkout requirements."),
      deliveredSteer("checkout", "Check checkout requirements."),
    ]);
    const reader = new SqliteSessionReader(databasePath);
    try {
      expect(reader.events("omp-test-session").map(event => event.kind)).toEqual([
        "assistant-delta",
        "steering-delivered",
      ]);
      expect(reader.session("omp-test-session")?.endedAt).toBeNull();
    } finally {
      reader.close();
    }
  });

  /**
   * A running daemon whose native sessions can be refused by name, whose next initialize can be held mid-flight, whose
   * ingests `state.ingest` and yields `state.yield` can hold or answer with deliveries, and which keeps the gaps it is
   * asked to record and the events it took.
   */
  function flakyDaemon(cwd: string) {
    daemonRoute.start = async () => ({
      started: false,
      daemon: { state: { url: "http://127.0.0.1:4737/", nativeToken: "native-token" }, health: { workspaceRoot: cwd } },
    });
    const fetchNative = sendDaemonRequest;
    const state = {
      down: new Set<string>(),
      ingest: undefined as (() => Promise<readonly AdapterDelivery[]>) | undefined,
      yield: undefined as (() => Promise<readonly AdapterDelivery[]>) | undefined,
    };
    const requests: Array<{ operation: string; sessionId: string }> = [];
    /** Whether each initialize asked for its session's runtime to be built again. */
    const rebuilds: boolean[] = [];
    const gaps: unknown[] = [];
    const initialized = new Set<string>();
    const firstPoll = Promise.withResolvers<void>();
    const gapRequested = Promise.withResolvers<void>();
    const ingested: unknown[] = [];
    let heldInitialize: (() => Promise<void>) | undefined;

    function holdInitialize(failure?: Error) {
      const arrived = Promise.withResolvers<void>();
      const reply = Promise.withResolvers<void>();
      heldInitialize = async () => {
        arrived.resolve();
        await reply.promise;
        if (failure !== undefined) throw failure;
      };
      // Release before shutdown waits for the attach, even if initialize hasn't reached the mock yet.
      shutdowns.unshift(async () => reply.resolve());
      return { arrived: arrived.promise, release: reply.resolve };
    }

    async function initializeReply(body: unknown, sessionId: string): Promise<void> {
      const { input } = z.object({ input: z.object({ rebuild: z.boolean().optional() }).nullish() }).parse(body);
      rebuilds.push(input?.rebuild === true);
      const reply = heldInitialize;
      heldInitialize = undefined;
      await reply?.();
      if (!state.down.has(sessionId)) initialized.add(sessionId);
    }

    function recordGap(body: unknown, sessionId: string): Response {
      // Signal receipt even when the native session server would refuse the request.
      gapRequested.resolve();
      if (!initialized.has(sessionId)) return new Response("native session is not initialized", { status: 400 });
      const gap = z.object({ input: z.object({
        id: z.string().min(1),
        count: z.number().int().positive(),
        kinds: z.record(z.string(), z.number().int().positive()),
        firstEventId: z.string().nullable(),
        lastEventId: z.string().nullable(),
        firstDroppedAt: z.number().int().nonnegative(),
        lastDroppedAt: z.number().int().nonnegative(),
      }) }).safeParse(body);
      if (!gap.success) return new Response("Invalid gap", { status: 400 });
      gaps.push(gap.data.input);
      return Response.json({ result: null, deliveries: [], entries: [] });
    }

    async function eventReply({ operation, sessionId }: { operation: string; sessionId: string }, body: unknown): Promise<Response> {
      if (operation === "close") initialized.delete(sessionId);
      if (operation === "ingest") ingested.push(z.object({ event: z.object({ json: z.unknown() }) }).parse(body).event.json);
      const answer = operation === "ingest" ? state.ingest : operation === "yield" ? state.yield : undefined;
      return Response.json({ result: null, deliveries: await answer?.() ?? [], entries: [] });
    }

    stubDaemonRequest(async (url: URL, init: RequestInit) => {
      if (url.port !== "4737") return fetchNative(url, init);
      const body: unknown = JSON.parse(String(init.body));
      const request = z.object({ operation: z.string(), sessionId: z.string() }).parse(body);
      requests.push(request);
      if (request.operation === "poll") firstPoll.resolve();
      if (request.operation === "initialize") await initializeReply(body, request.sessionId);
      if (state.down.has(request.sessionId)) throw new TypeError("fetch failed");
      return request.operation === "record-gap" ? recordGap(body, request.sessionId) : eventReply(request, body);
    });
    return { state, requests, rebuilds, gaps, ingested, firstPoll: firstPoll.promise, gapRequested: gapRequested.promise, holdInitialize, initializes: (sessionId: string) => requests.filter(r => r.operation === "initialize" && r.sessionId === sessionId).length };
  }

  async function advanceUntil(observed: () => boolean, signal?: AbortSignal): Promise<void> {
    // Each advance yields to real I/O, which can schedule the next timer after the queue empties.
    while (!observed() && !signal?.aborted && vi.isFakeTimers()) await vi.advanceTimersToNextTimerAsync();
    expect(observed(), "expected daemon request did not arrive").toBe(true);
  }

  async function runTimersUntil(request: Promise<void>, signal?: AbortSignal): Promise<void> {
    let arrived = false;
    void request.then(() => { arrived = true; });
    await advanceUntil(() => arrived, signal);
  }

  const realSetImmediate = setImmediate;
  const initializeReplyFailure = "initialize reply failed";

  function isInitializeReplyFailure(error: unknown): boolean {
    if (!(error instanceof Error)) return false;
    return error.message === initializeReplyFailure
      || (error.cause instanceof Error && error.cause.message === initializeReplyFailure);
  }

  async function expectPending(outcome: Promise<unknown>): Promise<void> {
    const settled = vi.fn();
    void outcome.then(settled, settled);
    // Let an event that returns or rejects without waiting for initialize finish first.
    await new Promise<void>(done => { realSetImmediate(done); });
    expect(settled).not.toHaveBeenCalled();
  }

  async function expectInitializeFailure(event: unknown, release: () => void): Promise<void> {
    const outcome = Promise.resolve(event);
    await expectPending(outcome);
    release();
    await expect(outcome).rejects.toSatisfy(isInitializeReplyFailure);
  }

  const droppedMarkers = (entries: ReadonlyArray<{ customType: string; data: unknown }>) =>
    entries.filter(entry => entry.customType === EVENTS_DROPPED_ENTRY_TYPE).map(entry => entry.data);

  describe("attach retry", () => {

    it("surfaces the first failure, retries quietly with backoff, and reports once when it attaches", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      vi.useFakeTimers();
      const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      daemon.state.down.add("omp-test-session");
      await expect(harness.handlers.get("session_start")!({ type: "session_start" }, harness.context)).rejects.toThrow("fetch failed");
      expect(daemon.initializes("omp-test-session")).toBe(1);

      await vi.advanceTimersByTimeAsync(1_000);
      await vi.waitFor(() => expect(daemon.initializes("omp-test-session")).toBe(2));
      await vi.advanceTimersByTimeAsync(2_000);
      await vi.waitFor(() => expect(daemon.initializes("omp-test-session")).toBe(3));
      expect(stderr).not.toHaveBeenCalled();

      daemon.state.down.delete("omp-test-session");
      await vi.advanceTimersByTimeAsync(4_000);
      await vi.waitFor(() => expect(daemon.initializes("omp-test-session")).toBe(4));
      // The 4th initialize is counted when it is sent; the report is written once its reply arrives.
      await vi.waitFor(() => expect(stderr).toHaveBeenCalledTimes(1));
      expect(stderr).toHaveBeenCalledWith(expect.stringContaining("Rerail attached after 3 failed attempt(s)"));
      await harness.handlers.get("before_agent_start")!({ type: "before_agent_start", prompt: "hello" }, harness.context);
      expect(daemon.requests.at(-1)).toEqual({ operation: "ingest", sessionId: "omp-test-session" });
      vi.useRealTimers();
    });

    it("drops a retry that was in flight when a newer session attached", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      vi.useFakeTimers();
      vi.spyOn(process.stderr, "write").mockReturnValue(true);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      const next = { ...harness.context, sessionManager: { getSessionId: () => "omp-next-session", getBranch: () => [] } } as unknown as ExtensionContext;
      daemon.state.down.add("omp-test-session");
      await expect(harness.handlers.get("session_start")!({ type: "session_start" }, harness.context)).rejects.toThrow();

      // The retry fires and its initialize is held open when the host switches sessions.
      const held = daemon.holdInitialize();
      await runTimersUntil(held.arrived);
      const switching = harness.handlers.get("session_switch")!({ type: "session_switch" }, next) as Promise<void>;
      held.release();
      await expect(switching).resolves.toBeUndefined();
      expect(daemon.initializes("omp-next-session")).toBe(1);

      await vi.advanceTimersByTimeAsync(60_000);
      await harness.handlers.get("before_agent_start")!({ type: "before_agent_start", prompt: "hello" }, next);
      expect(daemon.initializes("omp-test-session")).toBe(2);
      expect(daemon.requests.at(-1)).toEqual({ operation: "ingest", sessionId: "omp-next-session" });
      vi.useRealTimers();
    });

    it("drops a retry that was in flight at shutdown", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      vi.useFakeTimers();
      vi.spyOn(process.stderr, "write").mockReturnValue(true);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      daemon.state.down.add("omp-test-session");
      await expect(harness.handlers.get("session_start")!({ type: "session_start" }, harness.context)).rejects.toThrow();

      const held = daemon.holdInitialize();
      await runTimersUntil(held.arrived);
      const shutdown = harness.handlers.get("session_shutdown")!({}, harness.context) as Promise<void>;
      held.release();
      await shutdown;

      await vi.advanceTimersByTimeAsync(60_000);
      // Shutdown waits for any attach that the clock just started.
      await harness.handlers.get("session_shutdown")!({}, harness.context);
      expect(daemon.initializes("omp-test-session")).toBe(2);
      vi.useRealTimers();
    });

    it("tries no more to attach once OMP detaches for Rerail's removal, after a failed start armed a retry", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      vi.useFakeTimers();
      vi.spyOn(process.stderr, "write").mockReturnValue(true);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false })(harness.pi);
      daemon.state.down.add("omp-test-session");
      await expect(harness.handlers.get("session_start")!({ type: "session_start" }, harness.context)).rejects.toThrow();

      await hostCommands.detach!();
      await vi.advanceTimersByTimeAsync(60_000);
      // The next session start attaches behind any try in flight, so by its end every try made is counted.
      daemon.state.down.delete("omp-test-session");
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);
      expect(daemon.initializes("omp-test-session")).toBe(2);
      vi.useRealTimers();
    });

    it("drops a breaker-driven reattach that fired while a newer session was attaching", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      vi.useFakeTimers();
      vi.spyOn(process.stderr, "write").mockReturnValue(true);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      const next = { ...harness.context, sessionManager: { getSessionId: () => "omp-next-session", getBranch: () => [] } } as unknown as ExtensionContext;
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);
      expect(daemon.initializes("omp-test-session")).toBe(1);

      // Three failed polls make the breaker schedule a rebuild, regardless of how far apart the polls are.
      daemon.state.down.add("omp-test-session");
      await advanceUntil(() => daemon.requests.filter(r => r.operation === "poll").length >= 3, AbortSignal.timeout(5_000));

      // Run the scheduled rebuild while the switch's initialize is held open.
      const held = daemon.holdInitialize();
      const switching = harness.handlers.get("session_switch")!({ type: "session_switch" }, next) as Promise<void>;
      await held.arrived;
      daemon.state.down.delete("omp-test-session");
      await vi.runOnlyPendingTimersAsync();
      held.release();
      await expect(switching).resolves.toBeUndefined();
      await harness.handlers.get("before_agent_start")!({ type: "before_agent_start", prompt: "hello" }, next);
      expect(daemon.initializes("omp-test-session")).toBe(1);
      expect(daemon.requests.at(-1)).toEqual({ operation: "ingest", sessionId: "omp-next-session" });
      vi.useRealTimers();
    });

    const delta = (responseId: string, text: string) => ({
      type: "message_update",
      message: { role: "assistant", timestamp: 1, responseId },
      assistantMessageEvent: { type: "text_delta", delta: text },
    });

    it("counts an event that waited on a breaker-driven reattach that failed, and records it once the daemon is back", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      vi.useFakeTimers();
      vi.spyOn(process.stderr, "write").mockReturnValue(true);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);

      daemon.state.down.add("omp-test-session");
      const held = daemon.holdInitialize(new TypeError(initializeReplyFailure));
      // Failed polls re-arm the breaker until it asks OMP to rebuild. That attempt waits on the held reply.
      await runTimersUntil(held.arrived);

      // The event waits for the failed rebuild, then the runtime it left behind counts it.
      const racing = harness.handlers.get("message_update")!(delta("racing", "while rebuilding"), harness.context);
      await expectInitializeFailure(racing, held.release);
      expect(droppedMarkers(harness.entries)).toEqual([
        expect.objectContaining({ count: 1, kinds: { "assistant-delta": 1 }, recovered: false }),
      ]);

      daemon.state.down.delete("omp-test-session");
      await runTimersUntil(daemon.gapRequested);
      expect(daemon.gaps).toEqual([expect.objectContaining({ count: 1, kinds: { "assistant-delta": 1 } })]);
      expect(droppedMarkers(harness.entries).at(-1)).toEqual(expect.objectContaining({ count: 1, recovered: true }));
      vi.useRealTimers();
    });

    it("counts an event that waited on a conversation rules reload that failed, and records it once the daemon is back", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      vi.useFakeTimers();
      vi.spyOn(process.stderr, "write").mockReturnValue(true);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false })(harness.pi);
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);

      // The first failed poll opens the breaker; the reload's initialize is held open.
      daemon.state.down.add("omp-test-session");
      await runTimersUntil(daemon.firstPoll);
      const held = daemon.holdInitialize(new TypeError(initializeReplyFailure));
      const reload = harness.commands.get("cosine-rules")!("reload", { ui: { notify() {} } });
      const reloadError = Promise.resolve(reload).then(() => undefined, (error: unknown) => error);
      await held.arrived;

      const racing = harness.handlers.get("message_update")!(delta("racing", "while reloading"), harness.context);
      await expectInitializeFailure(racing, held.release);
      expect(await reloadError).toSatisfy(isInitializeReplyFailure);
      expect(droppedMarkers(harness.entries)).toEqual([
        expect.objectContaining({ count: 1, kinds: { "assistant-delta": 1 }, recovered: false }),
      ]);

      daemon.state.down.delete("omp-test-session");
      await runTimersUntil(daemon.gapRequested);
      expect(daemon.gaps).toEqual([expect.objectContaining({ count: 1, kinds: { "assistant-delta": 1 } })]);
      vi.useRealTimers();
    });

    it("sends the full assistant text when a delta counted during a failing attach is followed by the attach and the message end", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      vi.useFakeTimers();
      vi.spyOn(process.stderr, "write").mockReturnValue(true);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);

      // The host re-attaches the same session while the daemon is out; a delta waits on that attach, which fails and counts it.
      daemon.state.down.add("omp-test-session");
      const held = daemon.holdInitialize();
      const attaching = harness.handlers.get("session_tree")!({ type: "session_tree" }, harness.context);
      const counted = harness.handlers.get("message_update")!(delta("streaming", "Guest checkout "), harness.context);
      const outcomes = Promise.allSettled([attaching, counted]);
      await held.arrived;
      held.release();
      const failed = { status: "rejected", reason: expect.objectContaining({ message: "fetch failed" }) };
      expect(await outcomes).toEqual([failed, failed]);
      expect(droppedMarkers(harness.entries)).toEqual([expect.objectContaining({ count: 1, kinds: { "assistant-delta": 1 }, recovered: false })]);

      // Observe the retry before ending the message. The old client alone could still send the full text.
      daemon.state.down.delete("omp-test-session");
      const retry = daemon.holdInitialize();
      await runTimersUntil(retry.arrived, AbortSignal.timeout(5_000));
      retry.release();

      const message = { role: "assistant", timestamp: 1, responseId: "streaming", content: [{ type: "text", text: "Guest checkout remains available." }], stopReason: "stop" };
      await harness.handlers.get("message_end")!({ type: "message_end", message }, harness.context);
      expect(daemon.ingested).toEqual([expect.objectContaining({ kind: "assistant-delta", final: true, delta: "Guest checkout remains available." })]);
      vi.useRealTimers();
    });

    it("sends the full assistant text when the open breaker dropped its deltas and the daemon is back by the message end", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      vi.useFakeTimers();
      const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);

      // The first failed poll opens the breaker; the delta of the streaming message is counted instead of sent.
      daemon.state.down.add("omp-test-session");
      await vi.advanceTimersByTimeAsync(100);
      await harness.handlers.get("message_update")!(delta("streaming", "Guest checkout "), harness.context);
      expect(daemon.ingested).toEqual([]);
      expect(droppedMarkers(harness.entries)).toEqual([expect.objectContaining({ count: 1, recovered: false })]);

      daemon.state.down.delete("omp-test-session");
      await vi.advanceTimersByTimeAsync(1_000);
      await vi.waitFor(() => expect(stderr).toHaveBeenCalledWith(expect.stringContaining("recovered; 1 session event(s)")));

      const message = { role: "assistant", timestamp: 1, responseId: "streaming", content: [{ type: "text", text: "Guest checkout remains available." }], stopReason: "stop" };
      await harness.handlers.get("message_end")!({ type: "message_end", message }, harness.context);
      expect(daemon.ingested).toEqual([expect.objectContaining({ kind: "assistant-delta", final: true, delta: "Guest checkout remains available." })]);
      vi.useRealTimers();
    });

    it("aborts the partial stream and sends the whole text as one message when only some deltas were delivered", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      vi.useFakeTimers();
      const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);

      // The first delta reaches the daemon; the breaker then opens and counts the second.
      await harness.handlers.get("message_update")!(delta("streaming", "Guest checkout "), harness.context);
      daemon.state.down.add("omp-test-session");
      await vi.advanceTimersByTimeAsync(100);
      await harness.handlers.get("message_update")!(delta("streaming", "remains available."), harness.context);
      expect(daemon.ingested).toEqual([expect.objectContaining({ kind: "assistant-delta", delta: "Guest checkout ", final: false })]);

      daemon.state.down.delete("omp-test-session");
      await vi.advanceTimersByTimeAsync(1_000);
      await vi.waitFor(() => expect(stderr).toHaveBeenCalledWith(expect.stringContaining("recovered; 1 session event(s)")));

      const message = { role: "assistant", timestamp: 1, responseId: "streaming", content: [{ type: "text", text: "Guest checkout remains available." }], stopReason: "stop" };
      await harness.handlers.get("message_end")!({ type: "message_end", message }, harness.context);
      expect(daemon.ingested.slice(1)).toEqual([
        expect.objectContaining({ kind: "assistant-abort", messageId: "1:streaming" }),
        expect.objectContaining({ kind: "assistant-message", text: "Guest checkout remains available." }),
      ]);
      vi.useRealTimers();
    });

    it("counts a delta whose ingest rejected after the daemon took it as delivered, so the message end does not store its text twice", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      vi.spyOn(process.stderr, "write").mockReturnValue(true);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);

      // The daemon takes each delta; the host then refuses something the event asked for, which rejects the ingest.
      const ingest = NativeSessionClient.prototype.ingest;
      const refusing = vi.spyOn(NativeSessionClient.prototype, "ingest").mockImplementation(async function (this: NativeSessionClient, event) {
        const delivered = await ingest.call(this, event);
        if (event.kind === "assistant-delta") throw new Error("host refused a steer delivery");
        return delivered;
      });
      try {
        await expect(harness.handlers.get("message_update")!(delta("streaming", "Guest checkout "), harness.context) as Promise<void>)
          .rejects.toThrow("host refused a steer delivery");
        await expect(harness.handlers.get("message_update")!(delta("streaming", "remains available."), harness.context) as Promise<void>)
          .rejects.toThrow("host refused a steer delivery");

        const message = { role: "assistant", timestamp: 1, responseId: "streaming", content: [{ type: "text", text: "Guest checkout remains available." }], stopReason: "stop" };
        await expect(harness.handlers.get("message_end")!({ type: "message_end", message }, harness.context) as Promise<void>)
          .rejects.toThrow("host refused a steer delivery");
        expect(daemon.ingested).toEqual([
          expect.objectContaining({ kind: "assistant-delta", delta: "Guest checkout ", final: false }),
          expect.objectContaining({ kind: "assistant-delta", delta: "remains available.", final: false }),
          expect.objectContaining({ kind: "assistant-delta", delta: "", final: true }),
        ]);
      } finally {
        refusing.mockRestore();
      }
    });

    it("hands an event that waited on a failed attach to the session OMP moved on to, not the one it left", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      vi.spyOn(process.stderr, "write").mockReturnValue(true);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      const sessionContext = (sessionId: string) => ({ ...harness.context, sessionManager: { getSessionId: () => sessionId, getBranch: () => [] } }) as unknown as ExtensionContext;
      const second = sessionContext("omp-second-session");
      const third = sessionContext("omp-third-session");
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);

      // OMP switches to a session whose attach fails, and on to another while that attach is held open; a delta waits on the first.
      daemon.state.down.add("omp-second-session");
      const held = daemon.holdInitialize();
      daemon.requests.length = 0;
      const failed = expect(harness.handlers.get("session_switch")!({ type: "session_switch" }, second) as Promise<void>).rejects.toThrow("fetch failed");
      await held.arrived;
      const racing = harness.handlers.get("message_update")!(delta("racing", "Guest checkout "), third) as Promise<void>;
      const switching = harness.handlers.get("session_switch")!({ type: "session_switch" }, third) as Promise<void>;
      held.release();
      await failed;
      await switching;
      await racing;

      expect(daemon.requests.filter(request => request.operation === "ingest")).toEqual([{ operation: "ingest", sessionId: "omp-third-session" }]);
    });

    it("counts an event of a session whose attach failed in that session's gap, though the previous session's runtime survived", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      vi.useFakeTimers();
      vi.spyOn(process.stderr, "write").mockReturnValue(true);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      const second = { ...harness.context, sessionManager: { getSessionId: () => "omp-second-session", getBranch: () => [] } } as unknown as ExtensionContext;
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);

      // OMP switches to a session whose attach fails; the first session's runtime is still there.
      daemon.state.down.add("omp-second-session");
      await expect(harness.handlers.get("session_switch")!({ type: "session_switch" }, second) as Promise<void>).rejects.toThrow("fetch failed");
      daemon.requests.length = 0;

      await harness.handlers.get("message_update")!(delta("streaming", "Guest checkout "), second);

      expect(daemon.requests.filter(request => request.operation === "ingest")).toEqual([]);
      expect(daemon.ingested).toEqual([]);
      expect(droppedMarkers(harness.entries)).toEqual([expect.objectContaining({ count: 1, kinds: { "assistant-delta": 1 }, recovered: false })]);
      vi.useRealTimers();
    });

    describe("when Rerail's removal fails after OMP detached from a failed start", () => {
      /** The footer's dropped-events line as the person sees it last, if it shows one. */
      const droppedShown = (footer: Array<string[] | undefined>) => footer.at(-1)?.find(line => line.includes("dropped"));
      const failedStart = async () => {
        const harness = await createHarness();
        const daemon = flakyDaemon(harness.context.cwd);
        const footer: Array<string[] | undefined> = [];
        Object.assign(harness.context, { hasUI: true, mode: "tui", ui: { setWidget: (_key: string, lines?: string[]) => { footer.push(lines); } } });
        vi.useFakeTimers();
        vi.spyOn(process.stderr, "write").mockReturnValue(true);
        createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false })(harness.pi);
        daemon.state.down.add("omp-test-session");
        await expect(harness.handlers.get("session_start")!({ type: "session_start" }, harness.context)).rejects.toThrow("fetch failed");
        const stream = (responseId: string) => harness.handlers.get("message_update")!(delta(responseId, "Guest checkout "), harness.context);
        await stream("before-detach");
        return { harness, daemon, footer, stream };
      };

      it("tries again after a reattach that fails, and records what was dropped before and after the detach once", async () => {
        const { harness, daemon, footer, stream } = await failedStart();
        await hostCommands.detach!();
        await expect(hostCommands.reattach!()).rejects.toThrow("fetch failed");
        await stream("after-reattach");
        expect(droppedShown(footer)).toBe("Rerail: 2 session events dropped — daemon not answering");

        // A second later it tries again and the daemon answers; the event after it waits for that try.
        daemon.state.down.delete("omp-test-session");
        await vi.advanceTimersByTimeAsync(1_000);
        await stream("attached");
        expect(daemon.rebuilds).toEqual([false, true, true]);
        await vi.waitFor(() => expect(daemon.gaps).toEqual([expect.objectContaining({ count: 2, kinds: { "assistant-delta": 2 } })]));
        expect(droppedMarkers(harness.entries).at(-1)).toEqual(expect.objectContaining({ count: 2, recovered: true }));
        expect(droppedShown(footer)).toBeUndefined();
        vi.useRealTimers();
      });

      it("records what was dropped once the reattach attaches", async () => {
        const { harness, daemon, footer, stream } = await failedStart();
        await stream("before-detach-2");
        await hostCommands.detach!();
        daemon.state.down.delete("omp-test-session");
        await hostCommands.reattach!();

        expect(daemon.rebuilds).toEqual([false, true]);
        await vi.waitFor(() => expect(daemon.gaps).toEqual([expect.objectContaining({ count: 2, kinds: { "assistant-delta": 2 } })]));
        expect(droppedMarkers(harness.entries).at(-1)).toEqual(expect.objectContaining({ count: 2, recovered: true }));
        expect(droppedShown(footer)).toBeUndefined();
        vi.useRealTimers();
      });
    });

    it.each([
      ["`/rerail-start` or `/rerail-stop` reattaches while that switch runs", false],
      ["`/rerail-uninstall` detaches while that switch runs and fails, and its failed removal reattaches", true],
    ] as const)("attaches the session OMP switches to, not the failing one it left, when %s", async (_when, removal) => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      vi.useFakeTimers();
      vi.spyOn(process.stderr, "write").mockReturnValue(true);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false })(harness.pi);
      daemon.state.down.add("omp-test-session");
      await expect(harness.handlers.get("session_start")!({ type: "session_start" }, harness.context)).rejects.toThrow("fetch failed");
      await harness.handlers.get("message_update")!(delta("in-failing", "Guest checkout "), harness.context);
      const next = { ...harness.context, sessionManager: { getSessionId: () => "omp-next-session", getBranch: () => [] } } as unknown as ExtensionContext;
      const held = daemon.holdInitialize();
      const switching = harness.handlers.get("session_switch")!({ type: "session_switch" }, next) as Promise<void>;
      await held.arrived;
      if (removal) {
        // The switch fails too, so no runtime of the session OMP switched to was made before the reattach.
        daemon.state.down.add("omp-next-session");
        const detaching = hostCommands.detach!();
        held.release();
        await expect(switching).rejects.toThrow("fetch failed");
        await detaching;
        daemon.state.down.delete("omp-next-session");
        await hostCommands.reattach!();
      } else {
        const reattaching = hostCommands.reattach!();
        held.release();
        await expect(switching).resolves.toBeUndefined();
        await reattaching;
      }
      await harness.handlers.get("before_agent_start")!({ type: "before_agent_start", prompt: "hello" }, next);

      expect(daemon.requests.filter(request => request.operation === "initialize").map(request => request.sessionId))
        .toEqual(["omp-test-session", "omp-next-session", "omp-next-session"]);
      expect(daemon.rebuilds).toEqual([false, false, true]);
      expect(daemon.requests.at(-1)).toEqual({ operation: "ingest", sessionId: "omp-next-session" });
      expect(daemon.gaps).toEqual([]);
      vi.useRealTimers();
    });

    it("attaches nothing when `/rerail-start` or `/rerail-stop` reattaches after OMP shut the session down", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      const footer: Array<string[] | undefined> = [];
      Object.assign(harness.context, { hasUI: true, mode: "tui", ui: { setWidget: (_key: string, lines?: string[]) => { footer.push(lines); } } });
      vi.spyOn(process.stderr, "write").mockReturnValue(true);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false })(harness.pi);
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);
      await harness.handlers.get("session_shutdown")!({}, harness.context);
      // From here the daemon refuses the session, so an attach of the closed session would fail and arm a retry.
      daemon.state.down.add("omp-test-session");
      daemon.requests.length = 0;
      vi.useFakeTimers();
      const reattached = await Promise.allSettled([hostCommands.reattach!()]);
      // A retry armed would fire now and send an initialize of its own.
      await vi.runOnlyPendingTimersAsync();

      expect(daemon.initializes("omp-test-session")).toBe(0);
      expect(footer.at(-1)).toBeUndefined();
      expect(reattached).toEqual([{ status: "fulfilled", value: undefined }]);
      vi.useRealTimers();
    });
  });

  describe("daemon faults", () => {
    const toolCall = (toolCallId: string) => ({ type: "tool_call", toolCallId, toolName: "write", input: { path: "a.ts", content: "x" } });
    const toolResult = (toolCallId: string) => ({ type: "tool_result", toolCallId, toolName: "write", content: [], details: undefined, isError: false });
    const hookFailures = (stderr: { mock: { calls: unknown[][] } }) => stderr.mock.calls.filter(([line]) => String(line).includes("hook failed"));

    it("never fails a tool call while the daemon is down", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);

      daemon.state.down.add("omp-test-session");
      for (const id of ["call-1", "call-2", "call-3", "call-4"]) {
        await expect(harness.handlers.get("tool_call")!(toolCall(id), harness.context)).resolves.toBeUndefined();
        await expect(harness.handlers.get("tool_result")!(toolResult(id), harness.context)).resolves.toBeUndefined();
      }
      expect(hookFailures(stderr)).toEqual([]);
    });

    it("lets a tool call through when the attach it waited for fails", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      vi.useFakeTimers();
      const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      daemon.state.down.add("omp-test-session");
      await expect(harness.handlers.get("session_start")!({ type: "session_start" }, harness.context)).rejects.toThrow("fetch failed");

      // The retry's initialize is held open, so the tool call waits on an attach that is about to fail again.
      const held = daemon.holdInitialize();
      await runTimersUntil(held.arrived);
      const call = Promise.resolve(harness.handlers.get("tool_call")!(toolCall("call-1"), harness.context));
      await expectPending(call);
      held.release();
      await expect(call).resolves.toBeUndefined();
      expect(droppedMarkers(harness.entries)).toEqual([
        expect.objectContaining({ count: 1, kinds: { call: 1 }, recovered: false }),
      ]);
      expect(hookFailures(stderr)).toEqual([]);
      vi.useRealTimers();
    });

    it("releases a tool call that a wedged daemon never answers before OMP's own deadline blocks it", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);
      vi.useFakeTimers();
      const wedged = Promise.withResolvers<readonly AdapterDelivery[]>();
      daemon.state.ingest = () => wedged.promise;

      let released = false;
      void (harness.handlers.get("tool_call")!(toolCall("call-1"), harness.context) as Promise<void>).then(() => { released = true; });
      await vi.advanceTimersByTimeAsync(24_000);
      expect(released).toBe(false);
      await vi.advanceTimersByTimeAsync(1_000);
      expect(released).toBe(true);
      // Shutdown closes through the same request queue, so the wedge has to clear for the test to end.
      wedged.resolve([]);
      vi.useRealTimers();
    });

    it("holds the end of the run until the turn-end check answers, so its steer is sent while OMP still streams", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);
      const checked = Promise.withResolvers<void>();
      daemon.state.ingest = async () => {
        await checked.promise;
        return [{
          sessionId: "omp-test-session",
          requested: "steer",
          mechanism: "native-queue",
          content: deliveredSteer("checkout", "Check checkout requirements."),
          ruleIds: ["checkout"],
          rules: [{ id: "checkout", state: "steered" }],
        }];
      };

      const ended = harness.handlers.get("turn_end")!({
        type: "turn_end",
        message: { role: "assistant", timestamp: 100, responseId: "response-1", content: [{ type: "text", text: "Done." }] },
      }, harness.context);
      let stopped = false;
      const stop = (harness.handlers.get("session_stop")!({ type: "session_stop", signal: new AbortController().signal }, harness.context) as Promise<unknown>)
        .then(result => { stopped = true; return result; });
      await settleIo();
      expect(stopped).toBe(false);
      expect(harness.messages).toEqual([]);

      checked.resolve();
      // Nothing is returned: the steer itself is queued, and OMP continues the run with it once the prompt unwinds.
      await expect(stop).resolves.toBeUndefined();
      expect(harness.messages.map(sent => sent.message.content)).toEqual([
        deliveredSteer("checkout", "Check checkout requirements."),
      ]);
      await ended;
    });

    it("sends the digest of the steers that missed their step at the end of the run, once the turn end has answered", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);
      const digested = Promise.withResolvers<void>();
      const digest = steerBlock({ kind: "late" }, [{ ruleId: "checkout", mode: "steer", message: "Check checkout requirements.", location: "src/a.ts:2:7" }]);
      daemon.state.yield = async () => {
        await digested.promise;
        return [{ sessionId: "omp-test-session", requested: "steer", mechanism: "native-queue", content: digest, ruleIds: ["checkout"], rules: [{ id: "checkout", state: "steered" }] }];
      };
      daemon.requests.length = 0;

      const ended = harness.handlers.get("turn_end")!({
        type: "turn_end",
        message: { role: "assistant", timestamp: 100, responseId: "response-1", content: [{ type: "text", text: "Done." }] },
      }, harness.context);
      let stopped = false;
      const stop = (harness.handlers.get("session_stop")!({ type: "session_stop", signal: new AbortController().signal }, harness.context) as Promise<unknown>)
        .then(result => { stopped = true; return result; });
      await vi.waitFor(() => expect(daemon.requests.map(request => request.operation)).toContain("yield"));
      // Asked after the turn end, and the run is held until it answers.
      expect(daemon.requests.map(request => request.operation).filter(operation => operation === "ingest" || operation === "yield")).toEqual(["ingest", "yield"]);
      await settleIo();
      expect(stopped).toBe(false);
      expect(harness.messages).toEqual([]);

      digested.resolve();
      await expect(stop).resolves.toBeUndefined();
      expect(harness.messages.map(sent => [sent.message.content, sent.options])).toEqual([
        [digest, { deliverAs: "steer" }],
      ]);
      await ended;
    });
  });

  describe("while the daemon indexes the repository", () => {
    it("says so in the footer until it is done, while a prompt and its tool call go on at once, without code rules", async () => {
      const opening = Promise.withResolvers<void>();
      const open = CodeRuleBridge.prototype.openWorkspace;
      let opened: Promise<void> | undefined;
      const spy = vi.spyOn(CodeRuleBridge.prototype, "openWorkspace").mockImplementationOnce(async function (this: CodeRuleBridge, sessionId: string) {
        opened = opening.promise.then(() => open.call(this, sessionId));
        await opened;
      });
      const harness = await createHarness();
      const footer: string[][] = [];
      Object.assign(harness.context, {
        hasUI: true,
        mode: "tui",
        ui: { setWidget: (_key: string, lines: string[] | undefined) => { footer.push(lines ?? []); } },
      });
      const indexingShown = () => footer.at(-1)?.some(line => line.endsWith("indexing")) === true;
      try {
        createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
        await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);
        await vi.waitFor(() => expect(indexingShown()).toBe(true));

        // Neither waits for indexing: both answer while the evaluator is still held in its open.
        await harness.handlers.get("before_agent_start")!({ type: "before_agent_start", prompt: "hello" }, harness.context);
        await harness.handlers.get("tool_call")!({ type: "tool_call", toolCallId: "write-1", toolName: "write", input: { path: "a.ts", content: "x" } }, harness.context);
        expect(indexingShown()).toBe(true);

        // The open is a real one, which a slow runner can take past `vi.waitFor`'s second: the footer is read once it
        // has ended, and the wait covers only the daemon's answer to the session that it has.
        opening.resolve();
        await opened;
        await vi.waitFor(() => expect(indexingShown()).toBe(false));
      } finally {
        opening.resolve();
        spy.mockRestore();
      }
    });
  });

  describe("steer strategies", () => {
    const steer = (toolCallId: string): AdapterDelivery => ({
      sessionId: "omp-test-session",
      requested: "steer",
      mechanism: "native-queue",
      content: "Rerail found 1 problem in your last edit.",
      ruleIds: ["no-any"],
      rules: [{ id: "no-any", state: "steered" }],
      strategy: "message",
      toolCallId,
    });
    const rewound = (toolCallId: string): AdapterDelivery => ({
      ...steer(toolCallId),
      content: "Your edit of a.ts was rolled back. Redo it following the rule.",
      strategy: "rewind",
      rewound: ["a.ts"],
    });
    const editResult = { type: "tool_result", toolCallId: "call-1", toolName: "edit", input: {}, content: [{ type: "text", text: "Edited a.ts" }], details: { diff: "+x" }, isError: false };

    it("puts an edit's steer after what that call's result says, past OMP's steer queue, counts it once, and shows the person its line", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      // A steer that went to OMP's queue would be refused here: nothing ever lands in it.
      Object.assign(harness.context, { hasPendingMessages: () => false });
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);
      daemon.state.ingest = async () => [steer("call-1")];

      await expect(harness.handlers.get("tool_result")!(editResult, harness.context)).resolves.toEqual({
        content: [{ type: "text", text: "Edited a.ts" }, { type: "text", text: "Rerail found 1 problem in your last edit." }],
      });
      // The person's line, linked, as an aside: after the call's results, before the next model call, never interrupting.
      expect(harness.messages).toEqual([{
        message: {
          customType: STEER_LINE_MESSAGE_TYPE,
          content: "Rerail found 1 problem in your last edit.",
          display: true,
          details: { rules: await deliveredRules(harness.context.cwd, "no-any") },
        },
        options: { deliverAs: "aside" },
      }]);
      expect(daemon.requests.filter(request => request.operation === "record-steering-delivery")).toHaveLength(1);
    });

    it("replaces a call's result with its rolled-back edit's steers, marked an error, with its other steers after", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      // A steer that went to OMP's queue would be refused here: nothing ever lands in it.
      Object.assign(harness.context, { hasPendingMessages: () => false });
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);
      daemon.state.ingest = async () => [rewound("call-1"), steer("call-1"), { ...rewound("call-1"), content: "Second rule." }];

      await expect(harness.handlers.get("tool_result")!(editResult, harness.context)).resolves.toEqual({
        content: [
          { type: "text", text: "Your edit of a.ts was rolled back. Redo it following the rule.\n\nSecond rule." },
          { type: "text", text: "Rerail found 1 problem in your last edit." },
        ],
        isError: true,
      });
      const rules = await deliveredRules(harness.context.cwd, "no-any");
      expect(harness.messages).toEqual([{
        message: {
          customType: STEER_LINE_MESSAGE_TYPE,
          content: "Your edit of a.ts was rolled back. Redo it following the rule.\n\nRerail found 1 problem in your last edit.\n\nSecond rule.",
          display: true,
          details: { rules: [...rules, ...rules, ...rules] },
        },
        options: { deliverAs: "aside" },
      }]);
      expect(daemon.requests.filter(request => request.operation === "record-steering-delivery")).toHaveLength(3);
    });

    it("keeps the person's steer lines out of every model request, and a later steer's message in", async () => {
      const harness = await createHarness();
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);
      const prompt = { role: "user", content: [{ type: "text", text: "Add guest checkout." }], timestamp: 1 };
      const result = { role: "toolResult", toolCallId: "call-1", toolName: "edit", content: [{ type: "text", text: "Edited a.ts\nRerail found 1 problem." }], isError: false, timestamp: 2 };
      const line = { role: "custom", customType: STEER_LINE_MESSAGE_TYPE, content: "Rerail found 1 problem.", display: true, details: { rules: [] }, timestamp: 3 };
      const late = { role: "custom", customType: RULE_MESSAGE_TYPE, content: "Rerail found 1 problem.", display: true, timestamp: 4 };

      await expect(harness.handlers.get("context")!({ type: "context", messages: [prompt, result, line, late] }, harness.context))
        .resolves.toEqual({ messages: [prompt, result, late] });
      await expect(harness.handlers.get("context")!({ type: "context", messages: [prompt, result, late] }, harness.context)).resolves.toBeUndefined();
    });

    it("sends a steer for a call whose result is not being ingested as a message", async () => {
      const harness = await createHarness();
      const daemon = flakyDaemon(harness.context.cwd);
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);
      daemon.state.ingest = async () => [steer("call-closed")];

      await expect(harness.handlers.get("tool_result")!(editResult, harness.context)).resolves.toBeUndefined();
      expect(harness.messages).toEqual([{
        message: {
          customType: RULE_MESSAGE_TYPE,
          content: "Rerail found 1 problem in your last edit.",
          display: true,
          details: { requested: "steer", mechanism: "native-queue", sessionId: "omp-test-session", rules: await deliveredRules(harness.context.cwd, "no-any") },
        },
        options: { deliverAs: "steer" },
      }]);
      expect(daemon.requests.filter(request => request.operation === "record-steering-delivery")).toHaveLength(1);
    });
  });

  describe("compaction", () => {
    /** OMP's preparation for a split turn whose prefix a Rerail steer leads, as `SessionMaintenance.compact` builds it. */
    function steerLedPreparation() {
      const prompt = { role: "user", content: [{ type: "text", text: "Add guest checkout." }], timestamp: 1 };
      const steer = {
        role: "custom", customType: RULE_MESSAGE_TYPE, content: [{ type: "text", text: "Rerail found 1 problem in src/cart.ts." }],
        display: true, attribution: "agent", timestamp: 2,
      };
      const fix = { role: "assistant", content: [{ type: "toolCall", id: "call-2", name: "edit", arguments: {} }], timestamp: 3 };
      return { prompt, steer, fix, preparation: { firstKeptEntryId: "entry-4", messagesToSummarize: [prompt], turnPrefixMessages: [steer, fix], recentMessages: [], isSplitTurn: true } };
    }

    it("summarizes a turn a steer leads as history with the person's prompt, the steer labelled as Rerail's", async () => {
      const harness = await createHarness();
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);
      const { prompt, steer, fix, preparation } = steerLedPreparation();

      expect(await harness.handlers.get("session_before_compact")!({ type: "session_before_compact", preparation }, harness.context)).toBeUndefined();
      expect(preparation).toMatchObject({
        messagesToSummarize: [
          prompt,
          { ...steer, content: [{ type: "text", text: "[Rerail: automated rule check sent to the agent, not a message from the user]\nRerail found 1 problem in src/cart.ts." }] },
          fix,
        ],
        turnPrefixMessages: [],
        isSplitTurn: false,
      });
    });

    it("leaves OMP's speculative compaction on where Rerail never attaches", async () => {
      const harness = await createHarness({ started: false });
      createConversationRulesExtension({ modelPath: resolve("model"), registerTool: false, registerCommand: false })(harness.pi);
      await harness.handlers.get("session_start")!({ type: "session_start" }, harness.context);

      expect(harness.handlers.has("session_before_compact")).toBe(false);
    });
  });
});
