import { randomUUID } from "node:crypto";
import { resolve } from "node:path";
import { markAgentShell, PI_AGENT_VARIABLE } from "../../engine/agent-session.js";
import type { ExtensionAPI, ExtensionContext, ExtensionFactory } from "@earendil-works/pi-coding-agent";
import {
  sendNativeDeliveries,
  type AdapterDelivery,
  type AdapterSample,
  type AdapterSession,
} from "../../engine/adapter-contract.js";
import { LiveConversationRules } from "../../engine/catalog/conversation-rule-sync.js";
import { isRerailStarted, sessionNoteRules } from "../../runtime/repository-start.js";
import { offHereNote } from "../../harness/off-here.js";
import { PACKAGE_ROOT } from "../../engine/package-root.js";
import { resolveSessionPaths, type SessionPaths } from "../../runtime/session-paths.js";
import type { SessionDatabaseOptions } from "../../harness/session-database-options.js";
import type { ModelFingerprint } from "../../engine/native/native.js";
import type { NativeSemanticToolRuntime } from "../../harness/native-semantic-tools.js";
import { NativeSemanticRuntime } from "../../runtime/native-semantic-runtime.js";
import type { NativeSessionClient } from "../../harness/native-session-client.js";
import { createOmpPresentation } from "../../presentation/omp-presentation.js";
import { linkDeliveries } from "../../presentation/session-presentation.js";
import { PiNativeSession } from "./pi-native-session.js";
import { passLineage, piSession } from "./pi-events.js";
import { registerPiHostAdapter } from "./pi-host-adapter.js";
import { registerPiFixTool } from "./pi-fix-tool.js";
import { registerPiConflictRenderer } from "./pi-conflict-renderer.js";
import { ConversationRuleRegistry, type RuleMatch } from "../../engine/catalog/registry.js";
import { openCheckoutConversationRules } from "../../engine/code-rule/code-rule-dsl-catalog.js";
import { defaultRerailDatabasePath } from "../../engine/storage/database.js";
import { RerailRuntime } from "../../runtime/runtime.js";
import { messageSteer } from "../../engine/code-rule/rerail-steer.js";
import { MERGE_ASSIST_NOTE_LEAD } from "../../engine/merge-assist/conflict-note.js";
import { MATCH_ENTRY_TYPE, replaySessionState, TURN_ENTRY_TYPE, type DroppedEvents } from "../../runtime/session-state.js";

export interface PiConversationRulesOptions extends SessionDatabaseOptions {
  modelPath?: string;
  maxInputTokens?: number;
  maxRules?: number;
  registerTool?: boolean;
  registerCommand?: boolean;
}
interface MatchEntryData {
  ruleId: string;
  kind: RuleMatch["kind"];
  similarity?: number | undefined;
  threshold?: number | undefined;
  operator?: RuleMatch["operator"];
  tokenCount?: number | undefined;
  source: AdapterSample["source"];
  boundary: AdapterSample["boundary"];
  mode: RuleMatch["mode"];
  turn: number;
  modelFingerprint: ModelFingerprint;
}


function configuredDatabasePath(options: PiConversationRulesOptions, cwd: string): string {
  return options.databasePath === undefined ? defaultRerailDatabasePath() : resolve(cwd, options.databasePath);
}

interface InitializeOptions {
  rebuild?: boolean;
  /** Only (re)attach while the context is still the host's current one; a stale caller becomes a no-op. */
  onlyIfCurrent?: boolean;
}



export function createPiConversationRulesExtension(options: PiConversationRulesOptions = {}): ExtensionFactory {
  return function piConversationRulesExtension(pi: ExtensionAPI): void {
    // Pi's shell tool inherits Pi's environment; a Pi that does not set its own marker still marks its agent's commands.
    markAgentShell(process.env, PI_AGENT_VARIABLE);
    let registry: ConversationRuleRegistry | undefined;
    let runtime: RerailRuntime | undefined;
    let ruleSync: LiveConversationRules | undefined;
    let currentContext: ExtensionContext | undefined;
    let activeSession: AdapterSession | undefined;
    let turn = 0;
    const pendingBackgroundDeliveries = new Map<RerailRuntime, AdapterDelivery[]>();
    let semantic: NativeSemanticRuntime | undefined;
    const presentation = createOmpPresentation("pi");
    // The environment this pi inherited, before a session of its own names itself there for the pi processes it starts:
    // a later session of this process is not started by an earlier one.
    const inherited: NodeJS.ProcessEnv = { ...process.env };
    // A Merge Assist note shows the person its conflict's line rather than Pi's card of the agent's note.
    registerPiConflictRenderer(pi);
    // The sessions whose start already asked whether Rerail is off there (`noteOffHere`), so each asks, and shows it, once.
    const offHereNoted = new Set<string>();
    /**
     * Tells the person, once per session, that Rerail is off in the repository the session started in and how to turn
     * it on, where Rerail was never started there (`offHereNote`). Without it a session there shows no sign of Rerail,
     * which records nothing, though the person installed it to run there. It is a notification rather than the footer,
     * which a repository Rerail is off in leaves empty (#298). The answer holds for the session, note or not, so a later
     * turn or a re-initialisation of it neither repeats the note nor reads the database again.
     */
    const noteOffHere = (ctx: ExtensionContext): void => {
      const sessionId = ctx.sessionManager.getSessionId();
      if (offHereNoted.has(sessionId)) return;
      offHereNoted.add(sessionId);
      const note = offHereNote("pi", ctx.cwd, configuredDatabasePath(options, ctx.cwd));
      if (note !== undefined) ctx.ui.notify(note, "info");
    };

    const activeRegistry = (): ConversationRuleRegistry => {
      if (registry === undefined) throw new Error("cosine-rules extension received an event before session_start");
      return registry;
    };
    const activeSemantic = (): NativeSemanticToolRuntime => {
      const current = native.current() ?? semantic;
      if (current === undefined) throw new Error("rerail semantic tools received an event before session_start");
      return current;
    };
    const appendMatch = (match: RuleMatch, sample: AdapterSample, matchedTurn: number): void => {
      pi.appendEntry(MATCH_ENTRY_TYPE, {
        ruleId: match.ruleId,
        kind: match.kind,
        similarity: match.similarity,
        threshold: match.threshold,
        operator: match.operator,
        tokenCount: match.tokenCount,
        source: sample.source,
        boundary: sample.boundary,
        mode: match.mode,
        turn: matchedTurn,
        modelFingerprint: activeRegistry().fingerprint(),
      } satisfies MatchEntryData);
    };
    interface Attached {
      registry: ConversationRuleRegistry;
      runtime: RerailRuntime;
      ruleSync: LiveConversationRules;
      session: AdapterSession;
      context: ExtensionContext;
      turn: number;
    }

    const retire = async (attached: Attached | undefined): Promise<void> => {
      if (attached === undefined) return;
      try {
        await attached.runtime.ingest({
          kind: "session-end",
          eventId: `session-end:${attached.session.sessionId}:${randomUUID()}`,
          sessionId: attached.session.sessionId,
          session: attached.session,
        });
      } finally {
        try {
          await attached.runtime.dispose();
        } finally {
          attached.ruleSync.close();
        }
      }
    };

    const detach = (): Attached | undefined => {
      if (runtime === undefined || activeSession === undefined || registry === undefined || ruleSync === undefined || currentContext === undefined) return undefined;
      const current: Attached = { registry, runtime, ruleSync, session: activeSession, context: currentContext, turn };
      runtime = undefined;
      activeSession = undefined;

      ruleSync = undefined;
      return current;
    };

    const attach = (next: Attached): void => {
      registry = next.registry;
      runtime = next.runtime;
      ruleSync = next.ruleSync;
      activeSession = next.session;
      currentContext = next.context;
      turn = next.turn;
      const pending = pendingBackgroundDeliveries.get(next.runtime) ?? [];
      pendingBackgroundDeliveries.delete(next.runtime);
      void sendDeliveries(next.runtime, pending);
    };
    /** Releases the daemon client or the local runtime immediately; callers already inside `attaching` use this. */
    const closeRuntimeNow = async (): Promise<void> => {
      presentation.clearIndexing();
      if (native.current() !== undefined) {
        await native.close();
        return;
      }
      await retire(detach());
    };
    const closeRuntime = (): Promise<void> => {
      const pending = (attaching ?? Promise.resolve()).then(closeRuntimeNow, closeRuntimeNow).finally(() => {
        if (attaching === pending) attaching = undefined;
      });
      attaching = pending;
      return pending;
    };
    /** The tool results being ingested, each with the steers placed in it so far. */
    const openResults = new Map<string, AdapterDelivery[]>();
    let fixToolRegistered = false;
    // The runtime records no links; the rules point at this checkout's dashboard only here.
    const sendDeliveries = async (current: RerailRuntime | NativeSessionClient, deliveries: readonly AdapterDelivery[]): Promise<void> => {
      // A `subagent` steer names `rerail_fix`, so the tool is there before the first one is.
      if (!fixToolRegistered && deliveries.some(delivery => delivery.strategy === "subagent")) {
        fixToolRegistered = true;
        registerPiFixTool(pi);
      }
      // Pi hands the model an extension's message as the user's, so a steer sent as one says it is Rerail's; a Merge
      // Assist note says so already.
      await sendNativeDeliveries(await linkDeliveries(deliveries, (native.context() ?? currentContext)?.cwd),
        (message, options_) => pi.sendMessage(
          message.content.trim() === "" || message.content.startsWith(MERGE_ASSIST_NOTE_LEAD) ? message : { ...message, content: messageSteer(message.content) },
          options_,
        ),
        (sessionId, receiptId, ruleIds) => current.recordSteer(sessionId, receiptId, ruleIds),
        (toolCallId, delivery) => {
          const placed = openResults.get(toolCallId);
          placed?.push(delivery);
          return placed !== undefined;
        });
    };
    /** The session Pi is in: set when a session event delivers it, so a client of a session Pi left cannot write its closing gap marker into this one. */
    let liveSessionId: string | undefined;
    const native = new PiNativeSession({
      entries: context => (context ?? currentContext)?.sessionManager.getBranch() ?? [],
      appendEntry: (customType, data) => pi.appendEntry(customType, data),
      liveSessionId: () => liveSessionId,
      reportDropped: count => presentation.dropped(count),
      deliver: sendDeliveries,
      // Serialized through `attaching` and dropped once its context stopped being current, so a
      // probe that lost the race to a session switch cannot resurrect the old session.
      reattach: context => initialize(context, { onlyIfCurrent: true }),
      closeFallback: async () => {
        presentation.clearIndexing();
        await retire(detach());
      },
    });
    const ingest = async (event: Parameters<RerailRuntime["ingest"]>[0]): Promise<void> => {
      if (native.current() !== undefined) {
        await native.ingest(event);
        return;
      }
      const current = runtime;
      if (current === undefined) throw new Error("cosine-rules extension received an event before session_start");
      await sendDeliveries(current, await current.ingest(event));
    };
    const yieldDeliveries = async (sessionId: string): Promise<void> => {
      const client = native.current();
      // The daemon client delivers what its reply carries, as it does an event's.
      if (client !== undefined) {
        await client.yieldDeliveries();
        return;
      }
      const current = runtime;
      if (current === undefined) return;
      await sendDeliveries(current, await current.yieldDeliveries(sessionId));
    };

    let attaching: Promise<void> | undefined;

    const initialize = (ctx: ExtensionContext, options_: InitializeOptions = {}): Promise<void> => {
      const start = () => initializeNow(ctx, options_);
      const pending = (attaching ?? Promise.resolve()).then(start, start).finally(() => {
        if (attaching === pending) attaching = undefined;
      });
      attaching = pending;
      return pending;
    };

    const sessionFor = async (): Promise<AdapterSession | undefined> => {
      for (let pending = attaching; pending !== undefined; pending = attaching) {
        // An attach that failed with a newer one queued behind it is not the event's outcome: the event waits for the newer one.
        await pending.catch((error: unknown) => {
          if (attaching === undefined) throw error;
        });
      }
      return native.session() ?? activeSession;
    };
    /** The runtime attached to `sessionId` now, which records the gap of what arrived while its attach was failing. */
    const gapRecorder = (sessionId: string): { recordDropped(gaps: readonly DroppedEvents[]): void } | undefined => {
      const client = native.current();
      if (client !== undefined) return native.session()?.sessionId === sessionId ? client : undefined;
      const local = runtime;
      if (local === undefined || activeSession?.sessionId !== sessionId) return undefined;
      return { recordDropped: gaps => { for (const gap of gaps) local.recordDroppedEvents(sessionId, gap); } };
    };

    const initializeNow = async (ctx: ExtensionContext, options_: InitializeOptions = {}): Promise<void> => {
      if (options_.onlyIfCurrent === true && (native.context() ?? currentContext) !== ctx) return;
      if (!isRerailStarted(ctx.cwd, configuredDatabasePath(options, ctx.cwd))) {
        await closeRuntimeNow();
        currentContext = ctx;
        // Nothing runs here, and nothing autostarts, so the footer says so without asking a daemon (as OMP does).
        presentation.start(ctx, { off: true });
        noteOffHere(ctx);
        return;
      }
      const session = piSession(ctx.sessionManager.getSessionId(), ctx.cwd, inherited);
      const paths = resolveSessionPaths(ctx.cwd, { modelPath: options.modelPath });
      const activation = await native.initialize(ctx, session, options_.rebuild === true, { ...options, ...paths });
      if (activation === "attached") {
        passLineage(process.env, session.sessionId);
        presentation.start(ctx);
        const client = native.current();
        // A rebuilt session indexes again behind its new evaluator.
        if (client !== undefined) presentation.watchIndexing(client, () => client.awaitCodeRules(), { rebuild: options_.rebuild === true });
        return;
      }
      semantic ??= new NativeSemanticRuntime({
        modelPath: paths.modelPath,
        sourceId: "pi:message",
      });
      // Navigating within the same session keeps the runtime; only the turn counter is replayed.
      const current = activeSession;
      if (options_.rebuild !== true && current !== undefined && registry !== undefined && current.sessionId === session.sessionId && current.cwd === session.cwd) {
        turn = replaySessionState(registry, ctx.sessionManager.getBranch());
        currentContext = ctx;
        runtime?.recordRuleCoverage(current.sessionId);
        passLineage(process.env, session.sessionId);
        presentation.start(ctx);
        return;
      }
      const built = await build(ctx, session, paths);
      try {
        await built.runtime.ingest({ kind: "session-start", eventId: `session-start:${session.sessionId}:${randomUUID()}`, session });
        if (semantic instanceof NativeSemanticRuntime) {
          semantic.initialize({
            sessionId: session.sessionId,
            entries: () => ctx.sessionManager.getBranch(),
            appendEntry: (customType, data) => pi.appendEntry(customType, data),
          });
        }
      } catch (error) {
        pendingBackgroundDeliveries.delete(built.runtime);
        try {
          await built.runtime.dispose();
        } catch {
          // Cleanup must not replace the startup error.
        }
        try {
          built.ruleSync.close();
        } catch {
          // Still report the startup error if closing the rule store fails.
        }
        throw error;
      }
      const previous = detach();
      if (previous !== undefined) presentation.clearIndexing();
      attach(built);
      passLineage(process.env, session.sessionId);
      await retire(previous);
      presentation.start(ctx);
      presentation.watchIndexing(built.runtime, () => built.runtime.codeRulesOpened(session.sessionId));
    };

    const build = async (ctx: ExtensionContext, session: AdapterSession, paths: SessionPaths): Promise<Attached> => {
      const databasePath = configuredDatabasePath(options, ctx.cwd);
      const next = new ConversationRuleRegistry({
        modelPath: paths.modelPath,
        ...(options.maxInputTokens === undefined ? {} : { maxInputTokens: options.maxInputTokens }),
        ...(options.maxRules === undefined ? {} : { maxRules: options.maxRules }),
      });
      const sync = new LiveConversationRules(openCheckoutConversationRules(databasePath, ctx.cwd), next);
      try {
        sync.prime();
        const nextTurn = replaySessionState(next, ctx.sessionManager.getBranch());
        const nextRuntime = new RerailRuntime({
          ...paths,
          databasePath,
          workspaceRoot: ctx.cwd,
          startGate: true,
          beforeSessionPublish: async nextSession => {
            if (activeSession?.host === nextSession.host && activeSession.sessionId === nextSession.sessionId) {
              await closeRuntimeNow();
            }
          },
          deliverBackground: async delivery => {
            if (runtime === nextRuntime) await sendDeliveries(nextRuntime, [delivery]);
            else pendingBackgroundDeliveries.get(nextRuntime)?.push(delivery);
          },
          nativeSession: {
            registry: next, ruleSync: sync, turn: nextTurn, onMatch: appendMatch,
            onTurn: value => { turn = value; pi.appendEntry(TURN_ENTRY_TYPE, { turn }); },
          },
        });
        pendingBackgroundDeliveries.set(nextRuntime, []);
        return { registry: next, runtime: nextRuntime, ruleSync: sync, session, context: ctx, turn: nextTurn };
      } catch (error) {
        sync.close();
        throw error;
      }

    };

    registerPiHostAdapter(pi, {
      registerTool: options.registerTool !== false,
      registerCommand: options.registerCommand !== false,
      activeSession: () => native.session() ?? activeSession,
      currentContext: () => native.context() ?? currentContext,
      owner: () => native.current() ?? runtime,
      semantic: activeSemantic,
      initialize: (context, rebuild) => {
        liveSessionId = context.sessionManager.getSessionId();
        return initialize(context, { rebuild });
      },
      // Rerail's removal takes the footer down, as OMP's does: a failing attach's dropped count would stay in it after the
      // removal. A reattach draws it again.
      close: async () => {
        presentation.stop();
        await closeRuntime();
      },
      shutdown: async () => {
        try {
          presentation.stop();
          await closeRuntime();
        } finally {
          currentContext = undefined;
          native.clearContext();
          registry = undefined;
          if (semantic instanceof NativeSemanticRuntime) semantic.close();
          semantic = undefined;
        }
      },
      sessionFor,
      attachGaps: {
        reportDropped: count => presentation.dropped(count),
        // With no runtime left, the footer follows the failing session, so it can say what is being dropped.
        failed: context => { if (native.current() === undefined && runtime === undefined) presentation.start(context); },
        recorder: gapRecorder,
      },
      markGapFinal: sessionId => { native.markGapFinal(sessionId); },
      ingest,
      yieldDeliveries,
      conversationRulesTool: {
        registry: activeRegistry,
        turn: () => turn,
        remoteExecute: () => {
          const current = native.current();
          return current === undefined ? undefined : input => current.conversationRules(input);
        },
      },
      conversationRulesCommand: {
        registry: activeRegistry,
        turn: () => turn,
        remoteCommand: () => {
          const current = native.current();
          return current === undefined ? undefined : args => current.conversationRules({ action: "command", args });
        },
      },
      packageRoot: PACKAGE_ROOT,
      started: cwd => isRerailStarted(cwd, configuredDatabasePath(options, cwd)),
      configuredDatabase: cwd => options.databasePath === undefined ? undefined : resolve(cwd, options.databasePath),
      sessionNoteRules: async session => sessionNoteRules(session.cwd, configuredDatabasePath(options, session.cwd)),
      openToolResult: toolCallId => {
        const placed: AdapterDelivery[] = [];
        openResults.set(toolCallId, placed);
        return () => {
          if (openResults.get(toolCallId) === placed) openResults.delete(toolCallId);
          return placed;
        };
      },
    });
  };
}

export default createPiConversationRulesExtension();
