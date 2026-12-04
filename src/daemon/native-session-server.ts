import { randomUUID } from "node:crypto";
import { resolve } from "node:path";
import { z } from "zod";
import superjson from "superjson";
import type { AdapterDelivery, AdapterEvent, AdapterSample, AdapterSession, RerailHost } from "../engine/adapter-contract.js";
import { LiveConversationRules } from "../engine/catalog/conversation-rule-sync.js";
import { requireExperiment } from "../engine/experimental-features.js";
import { AdapterEventSchema } from "../runtime/event-protocol.js";
import type { OmpSessionEntryLike } from "../runtime/omp-semantic.js";
import type { ProjectionSpec, RelationSpec, SelectionSpec, WatermarkChange } from "../engine/native/semantic-types.js";
import { SessionLanes } from "../runtime/session-lanes.js";
import { NativeSemanticRuntime } from "../runtime/native-semantic-runtime.js";
import { ConversationRuleRegistry, type RuleMatch } from "../engine/catalog/registry.js";
import { parseSampleSource, SAMPLE_BOUNDARIES } from "../engine/catalog/rule-schema.js";
import { openCheckoutConversationRules } from "../engine/code-rule/code-rule-dsl-catalog.js";
import { withRuleFilesRead } from "../engine/rr/rr-rule-reads.js";
import type { RepositoryWorktreeWalks } from "../engine/code-rule/worktree-walks.js";
import { MATCH_ENTRY_TYPE, MUTATION_ENTRY_TYPE, replaySessionState, TURN_ENTRY_TYPE, type DroppedEvents, type RuleMutation } from "../runtime/session-state.js";
import { RerailRuntime, type RerailRuntimeOptions } from "../runtime/runtime.js";
import type { MergeAssistRuntime } from "../runtime/merge-assist/service.js";
import { resolveSessionPaths } from "../runtime/session-paths.js";
import { DeliveryWait } from "./delivery-wait.js";

export type NativeSessionRequest = z.infer<typeof requestSchema>;

export interface NativeSessionResponse {
  result?: unknown;
  deliveries: readonly AdapterDelivery[];
  resultRevisionEntry?: number;
  entries: Array<{ customType: string; data: unknown }>;
  /** The operation is still running: its reply is collected with `await-reply` and this ticket; this answer carries nothing. */
  pendingReply?: string;
  /** On a poll's answer: this daemon holds an `await-deliveries` until the session has deliveries, so its client asks with that next. */
  waitForDeliveries?: true;
}
const NATIVE_SESSION_LEASE_MS = 60_000;
const NATIVE_SESSION_SWEEP_INTERVAL_MS = 5_000;
/**
 * How long a request that asked for a deferred reply waits for its operation, queued behind the session's earlier ones
 * included, before the daemon answers that it is still working on it. Well inside the client's request timeout, so a
 * busy daemon is never taken for a lost one, however long its audits run.
 */
const NATIVE_REPLY_WITHIN_MS = 10_000;
/** How long a deferred reply that finished is kept for its client to collect; one never collected is then forgotten. */
const DEFERRED_REPLY_TTL_MS = 60_000;

/** What a deferred operation came to, once it has settled. */
type Outcome = { ok: true; value: unknown } | { ok: false; error: unknown };

interface DeferredReply {
  sessionId: string;
  outcome: Promise<Outcome>;
  expiry?: NodeJS.Timeout;
}


interface NativeSession {
  session: AdapterSession;
  registry: ConversationRuleRegistry;
  ruleSync: LiveConversationRules;
  runtime: RerailRuntime;
  semantic: NativeSemanticRuntime;
  entries: readonly SessionEntry[];
  turn: number;
  pendingDeliveries: AdapterDelivery[];
  appendEntries: Array<{ customType: string; data: unknown }>;
  leaseExpiresAt: number;
  deliveryWait: DeliveryWait;
}

type SessionEntry = OmpSessionEntryLike;
type ConversationRulesInput = { action: string; rule?: unknown; replace?: boolean; ids?: unknown; sample?: unknown; args?: unknown };

const objectSchema = z.object({}).passthrough();
const requestSchema = objectSchema.extend({
  workspaceRoot: z.string(),
  sessionId: z.string().min(1),
  host: z.union([z.literal("omp"), z.literal("pi")]),
  operation: z.enum(["initialize", "ingest", "cosine", "semantic", "poll", "yield", "close", "record-steering-delivery", "record-gap", "await-reply", "await-code-rules", "await-deliveries"]),
  entries: z.unknown().optional(),
  entriesEncoding: z.literal("superjson").optional(),
  event: z.unknown().optional(),
  eventEncoding: z.literal("superjson").optional(),
  input: z.unknown().optional(),
  /** The client collects a reply the daemon is still working on with `await-reply`; an older one waits for it instead. */
  deferReply: z.boolean().optional(),
});

const entriesSchema = z.array(z.object({ type: z.string(), id: z.string(), timestamp: z.string() }).passthrough());
const steerReceiptSchema = z.object({ receiptId: z.string().min(1), ruleIds: z.array(z.string()) });
const droppedEventsSchema = z.object({
  id: z.string().min(1),
  count: z.number().int().positive(),
  kinds: z.record(z.string(), z.number().int().positive()),
  firstEventId: z.string().nullable(),
  lastEventId: z.string().nullable(),
  firstDroppedAt: z.number().int().nonnegative(),
  lastDroppedAt: z.number().int().nonnegative(),
}) satisfies z.ZodType<DroppedEvents>;
const conversationRulesInputSchema = objectSchema.extend({ action: z.string() });
const awaitReplyInputSchema = z.object({ ticket: z.string().min(1) });
const initializeInputSchema = objectSchema.extend({
  cwd: z.string().optional(),
  modelPath: z.string().optional(),
  databasePath: z.string().optional(),
  storageRoot: z.string().optional(),
  maxInputTokens: z.number().int().positive().optional(),
  maxRules: z.number().int().positive().optional(),
  rebuild: z.boolean().optional(),
  /** The agent that started the session (`AdapterSession.dispatchedBy`), as the host's extension learnt it. */
  dispatchedBy: z.object({ sessionId: z.string().min(1), agentId: z.string().min(1).optional() }).strict().optional(),
});
type InitializeOptions = {
  cwd?: string; modelPath?: string; databasePath?: string; storageRoot?: string;
  maxInputTokens?: number; maxRules?: number; rebuild?: boolean; dispatchedBy?: { sessionId: string; agentId?: string };
};


/** Branch entries carry arbitrary host payloads, so the client encodes them; plain JSON stays accepted. */
function decodeEntries(input: NativeSessionRequest): unknown {
  if (input.entries === undefined || input.entriesEncoding !== "superjson") return input.entries;
  return superjson.deserialize(input.entries as Parameters<typeof superjson.deserialize>[0]);
}

function parseEvent(value: unknown, session: AdapterSession): AdapterEvent {
  const event = AdapterEventSchema.parse(value);
  const sessionId = event.kind === "session-start" ? event.session.sessionId : event.sessionId;
  if (sessionId !== session.sessionId) throw new TypeError("event sessionId does not match request sessionId");
  if (event.kind === "session-start" && (event.session.host !== session.host || resolve(event.session.cwd) !== session.cwd)) {
    throw new TypeError("session-start does not match initialized session");
  }
  return event;
}

/** A session's conversation rules, under the limits its host asked for; a limit left out is the registry's. */
function conversationRuleRegistry(modelPath: string, options: InitializeOptions): ConversationRuleRegistry {
  return new ConversationRuleRegistry({
    modelPath,
    ...(options.maxInputTokens === undefined ? {} : { maxInputTokens: options.maxInputTokens }),
    ...(options.maxRules === undefined ? {} : { maxRules: options.maxRules }),
  });
}

/** Closes what a failed initialization built; a runtime that fails to dispose leaves the initialization's error to throw. */
async function discardSession(
  runtime: RerailRuntime | undefined,
  semantic: NativeSemanticRuntime | undefined,
  ruleSync: LiveConversationRules,
): Promise<void> {
  try { await runtime?.dispose(); } catch { /* Preserve the initialization error. */ }
  semantic?.close();
  ruleSync.close();
}
export class NativeSessionServer {
  readonly #workspaceRoot: string;
  readonly #modelPath: string;
  readonly #databasePath: string;
  /** The daemon's Merge Assist, over `#databasePath`; a session over another database makes its own. */
  readonly #mergeAssist: MergeAssistRuntime | undefined;
  /**
   * The daemon's walks of the repositories' other worktrees, over `#databasePath`, which its engine service's sessions
   * share too, so a session here and one there in worktrees of one repository walk them once; a session over another
   * database walks them on its own.
   */
  readonly #worktreeWalks: RepositoryWorktreeWalks | undefined;
  /** What stops the daemon once `#databasePath` is a file this build can no longer open (`RerailRuntimeOptions`). */
  readonly #onDatabaseRefused: ((refusal: string) => void) | undefined;
  readonly #sessionLeaseMs: number;
  readonly #sessions = new Map<string, NativeSession>();
  readonly #lanes = new SessionLanes();
  readonly #sweepIntervalMs: number;
  /** Armed only while some open session can run out of lease: one with no ask held (`#armSweep`). */
  #sweepTimer: NodeJS.Timeout | undefined;
  #sweepTask: Promise<void> | undefined;
  #closed = false;
  /** Disposals of closed sessions still waiting for an evaluator that was opening; the server's own close waits for them. */
  readonly #disposals = new Set<Promise<void>>();
  readonly #replyWithinMs: number;
  /** Replies of deferred operations, by ticket, until their client collects them or they expire. */
  readonly #deferred = new Map<string, DeferredReply>();

  constructor(options: {
    workspaceRoot: string;
    modelPath: string;
    databasePath: string;
    mergeAssist?: MergeAssistRuntime;
    worktreeWalks?: RepositoryWorktreeWalks;
    onDatabaseRefused?: (refusal: string) => void;
    sessionLeaseMs?: number;
    sessionSweepIntervalMs?: number;
    replyWithinMs?: number;
  }) {
    this.#workspaceRoot = resolve(options.workspaceRoot);
    this.#modelPath = resolve(options.modelPath);
    this.#databasePath = resolve(options.databasePath);
    this.#mergeAssist = options.mergeAssist;
    this.#worktreeWalks = options.worktreeWalks;
    this.#onDatabaseRefused = options.onDatabaseRefused;
    this.#sessionLeaseMs = options.sessionLeaseMs ?? NATIVE_SESSION_LEASE_MS;
    this.#replyWithinMs = options.replyWithinMs ?? NATIVE_REPLY_WITHIN_MS;
    if (this.#replyWithinMs <= 0) throw new RangeError("native reply bound must be positive");
    this.#sweepIntervalMs = options.sessionSweepIntervalMs ?? NATIVE_SESSION_SWEEP_INTERVAL_MS;
    if (this.#sessionLeaseMs <= 0 || this.#sweepIntervalMs <= 0) throw new RangeError("native session lease intervals must be positive");
  }

  /** `signal` ends with the request's connection: an `await-deliveries` whose client went away stops holding its session. */
  async handle(input: unknown, signal?: AbortSignal): Promise<unknown> {
    const parsed = requestSchema.parse(input);
    if (resolve(parsed.workspaceRoot) !== this.#workspaceRoot) throw new RangeError("native workspace mismatch");
    // Outside the session's lane: the lane is what the operation being awaited holds.
    if (parsed.operation === "await-reply") return this.#awaitReply(parsed.sessionId, awaitReplyInputSchema.parse(parsed.input).ticket);
    // Also outside it, and outside the deferred replies: it holds nothing, and waits as long as nothing happens.
    if (parsed.operation === "await-deliveries") return this.#awaitDeliveries(parsed, signal);
    // Also outside it: the session's events go on while its evaluator opens, and only the host's gate waits for it.
    const work = parsed.operation === "await-code-rules" ? this.#codeRulesOpened(parsed.sessionId) : this.#lanes.run(parsed.sessionId, async () => await this.#inLane(parsed));
    if (parsed.deferReply !== true) return work;
    // Answered at once when it finishes within the bound; otherwise it keeps the session's lane, so what the client
    // sends next queues behind it, in order, while the client collects this reply with the ticket.
    const ticket = randomUUID();
    const deferred: DeferredReply = {
      sessionId: parsed.sessionId,
      outcome: work.then((value): Outcome => ({ ok: true, value }), (error: unknown): Outcome => ({ ok: false, error })),
    };
    this.#deferred.set(ticket, deferred);
    void deferred.outcome.then(() => {
      if (this.#deferred.get(ticket) !== deferred) return;
      deferred.expiry = setTimeout(() => this.#deferred.delete(ticket), DEFERRED_REPLY_TTL_MS);
      deferred.expiry.unref();
    });
    return this.#awaitReply(parsed.sessionId, ticket);
  }

  /**
   * An operation of the session, in its lane; any but its close renews its lease. A poll takes what the session has, so
   * an ask after it waits for what comes next, and its answer says this daemon holds such an ask.
   */
  async #inLane(parsed: NativeSessionRequest): Promise<NativeSessionResponse> {
    if (parsed.operation === "poll") this.#sessions.get(parsed.sessionId)?.deliveryWait.taking();
    const response = await this.#handle(parsed);
    if (parsed.operation !== "close") {
      const active = this.#sessions.get(parsed.sessionId);
      if (active !== undefined) active.leaseExpiresAt = Date.now() + this.#sessionLeaseMs;
    }
    return parsed.operation === "poll" ? { ...response, waitForDeliveries: true } : response;
  }

  /** Answers once the session's code-rule evaluator has opened (or failed to): the repository is indexed. */
  async #codeRulesOpened(sessionId: string): Promise<NativeSessionResponse> {
    const session = this.#sessions.get(sessionId);
    if (session === undefined) throw new Error("native session is not initialized");
    await session.runtime.codeRulesOpened(sessionId);
    return { deliveries: [], entries: [] };
  }

  /**
   * Answers, carrying nothing, once the session has deliveries for a poll to take (`DeliveryWait`), closes, or the server
   * does; the client going away (`signal`) ends it too. Its lease holds while it waits, and runs again from its end.
   */
  async #awaitDeliveries(input: NativeSessionRequest, signal: AbortSignal | undefined): Promise<NativeSessionResponse> {
    const session = this.#sessionForRequest(input);
    if (session === undefined) throw new Error("native session is not initialized");
    try {
      await session.deliveryWait.until(signal);
    } finally {
      session.leaseExpiresAt = Date.now() + this.#sessionLeaseMs;
      this.#armSweep();
    }
    return { deliveries: [], entries: [] };
  }

  /** Arms the sweep of expired leases, unless it is armed or the server closed; the sweep disarms itself (`#sweep`). */
  #armSweep(): void {
    if (this.#sweepTimer !== undefined || this.#closed) return;
    this.#sweepTimer = setInterval(() => this.#sweep(), this.#sweepIntervalMs);
    this.#sweepTimer.unref();
  }

  /** One tick: with no open session that can run out of lease (none, or each holding an ask), the timer stops. */
  #sweep(): void {
    if (![...this.#sessions.values()].some(session => !session.deliveryWait.held)) {
      clearInterval(this.#sweepTimer);
      this.#sweepTimer = undefined;
      return;
    }
    this.#sweepTask ??= this.#sweepExpired().finally(() => {
      this.#sweepTask = undefined;
    });
  }

  /** The deferred operation's reply once it is done, or its ticket again, carrying nothing, after another `#replyWithinMs`. */
  async #awaitReply(sessionId: string, ticket: string): Promise<unknown> {
    const deferred = this.#deferred.get(ticket);
    if (deferred === undefined || deferred.sessionId !== sessionId) throw new Error("native deferred reply is unknown");
    const bound = Promise.withResolvers<undefined>();
    const timer = setTimeout(() => bound.resolve(undefined), this.#replyWithinMs);
    timer.unref();
    const settled = await Promise.race([deferred.outcome, bound.promise]).finally(() => clearTimeout(timer));
    if (settled === undefined) return { pendingReply: ticket, deliveries: [], entries: [] } satisfies NativeSessionResponse;
    clearTimeout(deferred.expiry);
    this.#deferred.delete(ticket);
    if (!settled.ok) throw settled.error;
    return settled.value;
  }

  async close(): Promise<void> {
    this.#closed = true;
    clearInterval(this.#sweepTimer);
    this.#sweepTimer = undefined;
    for (const deferred of this.#deferred.values()) clearTimeout(deferred.expiry);
    this.#deferred.clear();
    await this.#sweepTask;
    // Every session closes before the server's close ends, and one whose end fails costs only its own record: after a
    // newer Rerail raised the database's floor, each session's end fails on its settings read, and a close that failed
    // with the first would end the daemon's close there, before the engine service's.
    const sessionIds = [...this.#sessions.keys()];
    const ends = await Promise.allSettled(sessionIds.map(async sessionId =>
      this.#lanes.run(sessionId, () => this.#close(sessionId))));
    ends.forEach((end, index) => {
      if (end.status === "rejected") process.stderr.write(`Rerail native session ${sessionIds[index]} could not end as the server closed: ${String(end.reason)}\n`);
    });
    await Promise.all(this.#disposals);
  }

  async #handle(input: NativeSessionRequest): Promise<NativeSessionResponse> {
    const session = this.#sessionForRequest(input);
    if (input.operation === "initialize") {
      const startedAt = performance.now();
      const reply = await this.#initialize(input);
      process.stderr.write(`rerail: session ${input.sessionId} initialized in ${Math.round(performance.now() - startedAt)} ms\n`);
      return reply;
    }
    if (input.operation === "close") {
      await this.#close(input.sessionId);
      return session === undefined ? { deliveries: [], entries: [] } : this.#reply(session);
    }
    if (session === undefined) throw new Error("native session is not initialized");
    if (input.entries !== undefined) session.entries = entriesSchema.parse(decodeEntries(input)) as SessionEntry[];
    if (input.operation === "record-steering-delivery") {
      const receipt = steerReceiptSchema.parse(input.input);
      session.runtime.recordSteer(input.sessionId, receipt.receiptId, receipt.ruleIds);
      return { deliveries: [], entries: [] };
    }
    if (input.operation === "record-gap") {
      session.runtime.recordDroppedEvents(input.sessionId, droppedEventsSchema.parse(input.input));
      return { deliveries: [], entries: [] };
    }
    if (input.operation === "poll") {
      session.pendingDeliveries.push(...await session.runtime.collectDeliveries(input.sessionId));
      return this.#reply(session);
    }
    // The end of the agent's run: the session's steers, with the digest of those that missed their step.
    if (input.operation === "yield") {
      session.pendingDeliveries.push(...await session.runtime.yieldDeliveries(input.sessionId));
      return this.#reply(session);
    }
    // Its `.rerail` tool-call rules whose files the daemon is still reading wait for those reads (`withRuleFilesRead`).
    await withRuleFilesRead(() => session.ruleSync.refresh());
    if (input.operation === "ingest") {
      const event = input.eventEncoding === "superjson"
        ? superjson.deserialize(input.event as Parameters<typeof superjson.deserialize>[0])
        : input.event;
      const deliveries = await session.runtime.ingest(parseEvent(event, session.session));
      session.pendingDeliveries.push(...deliveries);
      return this.#reply(session);
    }
    if (input.operation === "cosine") {
      // Internal testing: OMP's `conversation_rules` and `/cosine-rules`, refused while the daemon runs without them.
      requireExperiment("CONVERSATION_RULES", "start the Rerail daemon with");
      const result = await this.#conversationRules(session, conversationRulesInputSchema.parse(input.input) as ConversationRulesInput, (customType, data) => session.appendEntries.push({ customType, data }));
      return { ...this.#reply(session), result };
    }
    // Internal testing: OMP's semantic tools, refused while the daemon runs without them.
    requireExperiment("SEMANTIC_TOOLS", "start the Rerail daemon with");
    const semantic = await this.#semantic(session, input.input);
    const reply = this.#reply(session);
    if (semantic.revisionEntry === undefined) return { ...reply, result: semantic.result };
    const resultRevisionEntry = reply.entries.indexOf(semantic.revisionEntry);
    if (resultRevisionEntry < 0) throw new Error("native watermark acknowledgement was not included in its reply");
    return { ...reply, result: semantic.result, resultRevisionEntry };
  }

  #sessionForRequest(input: NativeSessionRequest): NativeSession | undefined {
    const session = this.#sessions.get(input.sessionId);
    if (session !== undefined && session.session.host !== input.host) {
      throw new Error("native session owner mismatch");
    }
    return session;
  }

  #reply(session: NativeSession): NativeSessionResponse {
    return { deliveries: session.pendingDeliveries.splice(0), entries: session.appendEntries.splice(0) };
  }

  /**
   * Model, database, and session storage paths resolve against the session's cwd; the hosts send theirs. A model or
   * database path left out is the daemon's; a storage root left out is resolved again for the session's cwd
   * (`resolveSessionPaths`: `RERAIL_STORAGE_ROOT`, else `<cwd>/.rerail/sessions`).
   */
  #sessionPaths(
    options: { modelPath?: string; databasePath?: string; storageRoot?: string },
    cwd: string,
  ): { modelPath: string; databasePath: string; storageRoot: string } {
    return {
      ...resolveSessionPaths(cwd, { modelPath: options.modelPath ?? this.#modelPath, storageRoot: options.storageRoot }),
      databasePath: options.databasePath === undefined ? this.#databasePath : resolve(cwd, options.databasePath),
    };
  }

  async #initialize(input: NativeSessionRequest): Promise<NativeSessionResponse> {
    const branch = entriesSchema.parse(decodeEntries(input)) as SessionEntry[];
    const options = initializeInputSchema.parse(input.input ?? {}) as InitializeOptions;
    const cwd = resolve(options.cwd ?? this.#workspaceRoot);
    const existing = this.#sessions.get(input.sessionId);
    if (existing !== undefined && existing.session.cwd === cwd && options.rebuild !== true) return await this.#resume(existing, branch);
    return this.#attach(input, options, cwd, branch, existing);
  }

  /** A session initialized again in the same cwd, and not asked to rebuild, keeps its runtime and replays the host's branch. */
  async #resume(existing: NativeSession, branch: SessionEntry[]): Promise<NativeSessionResponse> {
    await withRuleFilesRead(() => existing.ruleSync.prime());
    existing.turn = replaySessionState(existing.registry, branch);
    existing.runtime.restoreNativeTurn(existing.session.sessionId, existing.turn);
    existing.entries = branch;
    return this.#reply(existing);
  }

  /**
   * Builds a new session over the request's paths and publishes it in place of `existing`, if any; what it built is
   * closed again if any step fails.
   */
  async #attach(
    input: NativeSessionRequest,
    options: InitializeOptions,
    cwd: string,
    branch: SessionEntry[],
    existing: NativeSession | undefined,
  ): Promise<NativeSessionResponse> {
    const { modelPath, databasePath, storageRoot } = this.#sessionPaths(options, cwd);
    const { dispatchedBy } = options;
    const session: AdapterSession = { host: input.host as RerailHost, sessionId: input.sessionId, cwd, ...(dispatchedBy === undefined ? {} : { dispatchedBy }) };
    const registry = conversationRuleRegistry(modelPath, options);
    const ruleSync = new LiveConversationRules(openCheckoutConversationRules(databasePath, cwd), registry);
    let runtime: RerailRuntime | undefined;
    let semantic: NativeSemanticRuntime | undefined;
    try {
      await withRuleFilesRead(() => ruleSync.prime());
      const turn = replaySessionState(registry, branch);
      semantic = new NativeSemanticRuntime({ modelPath, sourceId: input.host === "omp" ? "omp:message" : "pi:message" });
      runtime = new RerailRuntime({
        storageRoot, modelPath, databasePath, workspaceRoot: cwd,
        autostart: false, startGate: true,
        ...this.#sharedServices(databasePath),
        // Resolved per line so the daemon's stderr (its log file) is whatever it is when the line is written.
        timingLog: line => process.stderr.write(line),
        beforeSessionPublish: () => this.#replace(existing, attached),
        // No deliverBackground: a result completing during an event rides that event's reply, so the
        // host sees it before its next model call; other results are drained by `poll`, which the session's held
        // `await-deliveries` asks for as they come, and the findings that missed their step by `yield` at the end of the run.
        deliveriesWaiting: () => attached.deliveryWait.wake(),
        nativeSession: {
          registry, ruleSync, turn,
          onMatch: (match, sample, matchedTurn) => attached.appendEntries.push({ customType: MATCH_ENTRY_TYPE, data: matchEntry(registry, match, sample, matchedTurn) }),
          onTurn: value => { attached.turn = value; attached.appendEntries.push({ customType: TURN_ENTRY_TYPE, data: { turn: value } }); },
        },
      });
      const attached: NativeSession = {
        session, registry, ruleSync, runtime, semantic, entries: branch, turn,
        pendingDeliveries: [], appendEntries: [], leaseExpiresAt: Date.now() + this.#sessionLeaseMs,
        deliveryWait: new DeliveryWait(),
      };
      semantic.initialize({
        sessionId: session.sessionId,
        entries: () => attached.entries,
        appendEntry: (customType, data) => attached.appendEntries.push({ customType, data }),
      });
      attached.pendingDeliveries.push(...await runtime.ingest({ kind: "session-start", eventId: `session-start:${session.sessionId}:${randomUUID()}`, session }));
      // A stopped checkout drops the session start before publication, so `beforeSessionPublish` never closed
      // the session this one replaces: close it here, or its runtime, handles and timers outlive the map entry.
      if (this.#sessions.has(input.sessionId)) await this.#close(input.sessionId);
      this.#sessions.set(input.sessionId, attached);
      this.#armSweep();
      return this.#reply(attached);
    } catch (error) {
      await discardSession(runtime, semantic, ruleSync);
      throw error;
    }
  }

  /**
   * The daemon's Merge Assist and worktree walks serve a session only over the daemon's own database, and only a refusal
   * of that file stops the daemon.
   */
  #sharedServices(databasePath: string): Pick<RerailRuntimeOptions, "mergeAssist" | "worktreeWalks" | "onDatabaseRefused"> {
    if (databasePath !== this.#databasePath) return {};
    return {
      ...(this.#mergeAssist === undefined ? {} : { mergeAssist: this.#mergeAssist }),
      ...(this.#worktreeWalks === undefined ? {} : { worktreeWalks: this.#worktreeWalks }),
      ...(this.#onDatabaseRefused === undefined ? {} : { onDatabaseRefused: this.#onDatabaseRefused }),
    };
  }

  /**
   * Before the new session is published, the one it replaces is closed, and the deliveries and entries that one still
   * held move to the new one, so the host still receives them.
   */
  async #replace(existing: NativeSession | undefined, attached: NativeSession): Promise<void> {
    await this.#close(attached.session.sessionId);
    if (existing === undefined) return;
    attached.pendingDeliveries.push(...existing.pendingDeliveries.splice(0));
    attached.appendEntries.push(...existing.appendEntries.splice(0));
  }

  async #conversationRules(session: NativeSession, input: ConversationRulesInput, append: (customType: string, data: unknown) => void): Promise<unknown> {
    const registry = session.registry;
    if (input.action === "add") {
      if (input.rule === undefined) throw new TypeError("rule is required for action=add");
      const replace = input.replace === true;
      const rule = registry.upsert(input.rule, { replace });
      const mutation: RuleMutation = { operation: "upsert", rule, replace };
      append(MUTATION_ENTRY_TYPE, mutation);
      return { operation: "add", ruleId: rule.id, replaced: replace };
    }
    if (input.action === "remove") {
      if (!Array.isArray(input.ids) || input.ids.length === 0 || !input.ids.every(id => typeof id === "string")) throw new TypeError("ids must contain at least one rule id for action=remove");
      const ids = [...new Set(input.ids)];
      const removed = registry.remove(ids);
      append(MUTATION_ENTRY_TYPE, { operation: "remove", ids } satisfies RuleMutation);
      return { operation: "remove", removed, ids };
    }
    if (input.action === "list") return { rules: registry.inspect(), modelFingerprint: registry.fingerprint() };
    if (input.action === "test") return this.#test(registry, session.turn, input.sample);
    if (input.action === "command") return await this.#command(session, input.args);
    throw new TypeError(`unsupported cosine action: ${input.action}`);
  }

  #test(registry: ConversationRuleRegistry, turn: number, sample: unknown): unknown {
    const parsed = objectSchema.extend({
      source: z.string(),
      boundary: z.enum(SAMPLE_BOUNDARIES),
      text: z.string(),
    }).parse(sample);
    return { matches: registry.match({ ...parsed, source: parseSampleSource(parsed.source, "sample.source") } as AdapterSample, { turn, respectRepeat: false }), modelFingerprint: registry.fingerprint() };
  }

  async #command(session: NativeSession, raw: unknown): Promise<unknown> {
    if (typeof raw !== "string") throw new TypeError("command args must be a string");
    const [operation = "list", ...rest] = (raw.trim() || "list").split(/\s+/);
    if (operation === "list") return { operation, rules: session.registry.inspect() };
    if (operation === "model") return { operation, modelFingerprint: session.registry.fingerprint() };
    if (operation === "reload") {
      await withRuleFilesRead(() => session.ruleSync.prime());
      session.turn = replaySessionState(session.registry, session.entries);
      return { operation, reloaded: session.registry.inspect().length };
    }
    if (operation === "test") {
      const [ruleId, ...text] = rest;
      const inspection = session.registry.inspect().find(item => item.rule.id === ruleId);
      if (inspection === undefined) throw new Error(`Unknown cosine rule: ${ruleId ?? ""}`);
      return { operation, ruleId, matches: session.registry.match({ source: inspection.rule.sample.source, boundary: inspection.rule.sample.boundary, text: text.join(" ") }, { turn: session.turn, respectRepeat: false }).filter(match => match.ruleId === ruleId) };
    }
    throw new TypeError("Usage: /cosine-rules [list|model|reload|test <rule-id> <text>]");
  }

  async #semantic(
    session: NativeSession,
    input: unknown,
  ): Promise<{ result: unknown; revisionEntry?: NativeSession["appendEntries"][number] }> {
    const parsed = objectSchema.extend({ action: z.string() }).parse(input);
    if (parsed.action === "mark") {
      const previousEntries = session.appendEntries.length;
      const result = await session.semantic.mark(parsed.change as WatermarkChange);
      const revisionEntry = session.appendEntries[previousEntries];
      return revisionEntry === undefined ? { result } : { result, revisionEntry };
    }
    if (parsed.action === "select") return { result: await session.semantic.select(parsed.spec as SelectionSpec) };
    if (parsed.action === "project" && typeof parsed.selectionId === "string") {
      return { result: await session.semantic.project(parsed.selectionId, parsed.spec as ProjectionSpec) };
    }
    if (parsed.action === "relate" && typeof parsed.leftProjectionId === "string" && typeof parsed.rightProjectionId === "string") {
      return { result: await session.semantic.relate(parsed.leftProjectionId, parsed.rightProjectionId, parsed.spec as RelationSpec) };
    }
    throw new TypeError(`unsupported semantic action: ${parsed.action}`);
  }

  async #sweepExpired(): Promise<void> {
    const expired = [...this.#sessions]
      .filter(([, session]) => leaseRanOut(session))
      .map(([sessionId]) => sessionId);
    const results = await Promise.allSettled(expired.map(async sessionId =>
      this.#lanes.run(sessionId, async () => {
        const session = this.#sessions.get(sessionId);
        if (session !== undefined && leaseRanOut(session)) await this.#close(sessionId);
      })));
    for (const result of results) {
      if (result.status === "rejected") {
        process.stderr.write(`Rerail native session lease cleanup failed: ${String(result.reason)}\n`);
      }
    }
  }

  async #close(sessionId: string): Promise<void> {
    const session = this.#sessions.get(sessionId);
    if (session === undefined) return;
    this.#sessions.delete(sessionId);
    // Its held asks are answered: the client's poll after them finds the session gone, or the one that replaced it.
    session.deliveryWait.wake();
    try {
      await session.runtime.ingest({ kind: "session-end", eventId: `session-end:${sessionId}:${randomUUID()}`, sessionId, session: session.session });
    } finally {
      const opening = session.runtime.evaluatorOpening;
      const disposal = this.#dispose(session);
      if (opening) {
        // An evaluator still opening releases itself, and disposal waits for that release before the stores close
        // under it; the host does not wait for either.
        const detached: Promise<void> = disposal.catch((error: unknown) => {
          process.stderr.write(`Rerail native session ${sessionId} disposal failed: ${String(error)}\n`);
        }).finally(() => { this.#disposals.delete(detached); });
        this.#disposals.add(detached);
      } else {
        await disposal;
      }
    }
  }

  async #dispose(session: NativeSession): Promise<void> {
    try {
      await session.runtime.dispose();
    } finally {
      session.semantic.close();
      session.ruleSync.close();
    }
  }
}

/** A session whose client is gone: no request of it for a whole lease, and no ask of it held (its client still connected). */
function leaseRanOut(session: NativeSession): boolean {
  return !session.deliveryWait.held && session.leaseExpiresAt <= Date.now();
}

function matchEntry(registry: ConversationRuleRegistry, match: RuleMatch, sample: AdapterSample, turn: number): unknown {
  return { ruleId: match.ruleId, kind: match.kind, similarity: match.similarity, threshold: match.threshold, operator: match.operator, tokenCount: match.tokenCount, source: sample.source, boundary: sample.boundary, mode: match.mode, turn, modelFingerprint: registry.fingerprint() };
}
