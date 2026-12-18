import type { AgentRef } from "../../adapter-contract.js";
import type { ClaimBasis } from "../../audit/audit.js";
import { reaches } from "./command-reach.js";

/**
 * The calls of every agent of one repository, and who each change is attributed to (docs/attribution-registry.md,
 * "Attribution order"). A walk finds that a file changed and when; the calls running then say who may have written
 * it, and this registry weighs every agent's claim at once, in this order:
 *
 * 1. A file an edit tool named, in a call that ended well, is that call's agent's: its own result checked it.
 * 2. Else a file a command writes to by name (`CommandReach.targets`) is that command's.
 * 3. Else the agents with a call running in the file's checkout: those that work there (their home) before those that
 *    reached in with a `cd`. A call running in another checkout never claims it, nor does a read or a dispatch.
 *
 * The first rank that has any claimant decides. Two or more claimants there is a tie. Paths and checkouts are absolute.
 */
export class RepositoryClaims {
  /** Each agent's calls still running, by agent key, then by call id. */
  readonly #running = new Map<string, Map<string, RunningCall>>();
  /** Each agent's finished calls, oldest first, at most `MAX_FINISHED_CALLS` an agent and `MAX_KEPT_CALLS` in all. */
  readonly #finished = new Map<string, FinishedCall[]>();
  /** How many finished calls `#finished` holds, across every agent. */
  #finishedCount = 0;
  /** The folders each agent works in (its start folder; a subagent's isolated worktree). */
  readonly #homes = new Map<string, Set<string>>();
  /** The agent that started each session (its lineage, `AdapterSession.dispatchedBy`), by session id. */
  readonly #startedBy = new Map<string, AgentRef>();
  /** When each released session, not back since, was released: its calls go `RELEASED_CALLS_MS` later. */
  readonly #released = new Map<string, number>();
  /** The latest time a call began or ended, or a session was released at: the registry's now, on the calls' clock. */
  #now = Number.NEGATIVE_INFINITY;

  /** `agent` works in `folder`: its calls in that folder's checkout outrank those of agents that reached in. */
  home(agent: AgentRef, folder: string): void {
    const key = agentKey(agent);
    this.#released.delete(sessionOf(key));
    let homes = this.#homes.get(key);
    if (homes === undefined) this.#homes.set(key, (homes = new Set()));
    homes.add(folder);
  }

  /**
   * Whether `session` is open in this registry: from its first `home` to its `release`. A session closed, suspended or
   * still opening is not; a change only its agents claim is still theirs, found by another session's reader.
   */
  live(session: string): boolean {
    for (const key of this.#homes.keys()) if (sessionOf(key) === session) return true;
    return false;
  }

  /**
   * `session` was started by `by` (its lineage). An agent that started another is no claimant beside it where only
   * their presence in the checkout claims a change: its call ran while the agent it started did the work.
   */
  dispatched(session: string, by: AgentRef): void {
    if (by.sessionId !== session) this.#startedBy.set(session, by);
  }

  /** `agent` begins call `callId` at `at`. A call begun twice keeps its first start. */
  begin(agent: AgentRef, callId: string, at: number, call: ClaimingCall): void {
    const key = agentKey(agent);
    this.#released.delete(sessionOf(key));
    this.#forgetReleased(at);
    let calls = this.#running.get(key);
    if (calls === undefined) this.#running.set(key, (calls = new Map()));
    if (!calls.has(callId)) calls.set(callId, { ...call, start: at, agent, callId });
  }

  /** The call ends at `at`; `ok` says its result came and did not fail, as only then an edit tool's result checked its write. */
  finish(agent: AgentRef, callId: string, at: number, outcome: CallOutcome): void {
    const key = agentKey(agent);
    const calls = this.#running.get(key);
    const call = calls?.get(callId);
    if (calls === undefined || call === undefined) return;
    calls.delete(callId);
    if (calls.size === 0) this.#running.delete(key);
    let finished = this.#finished.get(key);
    if (finished === undefined) this.#finished.set(key, (finished = []));
    finished.push({ ...call, end: at, outcome });
    this.#finishedCount += 1;
    if (finished.length > MAX_FINISHED_CALLS) this.#finishedCount -= finished.splice(0, finished.length - MAX_FINISHED_CALLS).length;
    while (this.#finishedCount > MAX_KEPT_CALLS) this.#dropOldestFinished();
    this.#forgetReleased(at);
  }

  /**
   * The calls of `session`'s agents still running end at `at`, interrupted: a turn's end, or the session's. Their
   * windows keep what they covered; an edit tool's call among them names nothing, as no result checked it. A command
   * left running in the background (`running`) goes on.
   */
  interrupt(session: string, at: number, running: ReadonlySet<string> = new Set()): void {
    for (const [key, calls] of [...this.#running]) {
      if (sessionOf(key) !== session) continue;
      for (const callId of [...calls.keys()]) if (!running.has(callId)) this.finish(calls.get(callId)!.agent, callId, at, "interrupted");
    }
  }

  /**
   * The session is gone at `at`: its homes and its lineage go. Its calls stay for the readers still to read past them,
   * `RELEASED_CALLS_MS`, then go too, unless the session is back by then (a call or a home of its).
   */
  release(session: string, at: number): void {
    for (const key of [...this.#homes.keys()]) if (sessionOf(key) === session) this.#homes.delete(key);
    this.#startedBy.delete(session);
    this.#released.set(session, at);
    this.#forgetReleased(at);
  }

  /** Forgets the calls of each session released `RELEASED_CALLS_MS` or more before `at` (or the latest time seen). */
  #forgetReleased(at: number): void {
    this.#now = Math.max(this.#now, at);
    for (const [session, released] of [...this.#released]) {
      if (this.#now - released < RELEASED_CALLS_MS) continue;
      this.#released.delete(session);
      for (const key of [...this.#running.keys()]) if (sessionOf(key) === session) this.#running.delete(key);
      for (const [key, finished] of [...this.#finished]) {
        if (sessionOf(key) !== session) continue;
        this.#finished.delete(key);
        this.#finishedCount -= finished.length;
      }
    }
  }

  /** Drops the finished call that ended first, of whichever agent: the registry holds `MAX_KEPT_CALLS` at most. */
  #dropOldestFinished(): void {
    let oldest: [string, FinishedCall[]] | undefined;
    for (const entry of this.#finished) if (oldest === undefined || entry[1][0]!.end < oldest[1][0]!.end) oldest = entry;
    if (oldest === undefined) return;
    const [key, finished] = oldest;
    finished.shift();
    this.#finishedCount -= 1;
    if (finished.length === 0) this.#finished.delete(key);
  }

  /**
   * Who `change` is attributed to: the claimants of the first rank that has any, and the agents with any call that ran
   * across its stamp (`covering`), so an agent this registry judged out is told apart from one it knows nothing of.
   * `checkoutOf` names the checkout a folder is in, as the asker names the change's: asked at each decision, so a
   * worktree Git added after a call began is found where it is now. `declared` are the agents a program said wrote the
   * file (`rerail provenance claim`): each claims it as a call running in its home would, never above that. Each
   * claimant comes with the evidence that put it in its rank (`evidence`), so a wrong tie can be traced (#1617).
   */
  claimsOn(change: ObservedChange, checkoutOf: (folder: string) => string = folder => folder, declared: readonly AgentRef[] = []): Claims {
    // A folder reaches its own checkout, and every checkout nested below it, as a command run there writes anywhere under it.
    const inCheckout = (folders: Iterable<string> | undefined): boolean =>
      [...(folders ?? [])].some(folder => checkoutOf(folder) === change.checkout || reaches(folder, change.checkout));
    // Whether an agent's home is in the change's checkout, asked once an agent however many of its calls ran then.
    const homed = new Map<string, boolean>();
    const atHome = (key: string): boolean => {
      let found = homed.get(key);
      if (found === undefined) homed.set(key, (found = inCheckout(this.#homes.get(key))));
      return found;
    };
    const covering = new Map<string, AgentRef>();
    const rank: Array<Map<string, ClaimEvidence & { readonly start: number }>> = [new Map(), new Map(), new Map(), new Map()];
    // An agent's evidence in a rank is its call that began last there: the one nearest the change.
    const claim = (tier: number, key: string, call: KeptCall, basis: ClaimBasis): void => {
      const held = rank[tier]!.get(key);
      if (held === undefined || held.start <= call.start) rank[tier]!.set(key, { agent: call.agent, basis, callId: call.callId, start: call.start });
    };
    for (const call of this.#calls()) {
      if (!ranAcross(call, change.stamp, change.since)) continue;
      const key = agentKey(call.agent);
      covering.set(key, call.agent);
      // A read writes nothing, and a dispatch's writes are the dispatched agent's own calls: either only covers the stamp.
      if (call.kind === "read" || call.kind === "dispatch") continue;
      const tier = atHome(key) ? 2 : 3;
      const present: ClaimBasis = tier === 2 ? "in-checkout" : "reached-in";
      if (call.kind === "edit") {
        // An edit tool writes only the files it names: one whose result did not check it claims them by time alone.
        if (!call.named.includes(change.path)) continue;
        if (call.end !== undefined && call.outcome === "ok") claim(0, key, call, "edit-tool");
        else claim(tier, key, call, present);
        continue;
      }
      // A call that names no folder runs in its agent's home.
      if (call.targets.some(target => reaches(target, change.path))) claim(1, key, call, "command-target");
      else if (call.folders.length > 0 ? inCheckout(call.folders) : atHome(key)) claim(tier, key, call, present);
    }
    for (const agent of declared) {
      const key = agentKey(agent);
      covering.set(key, agent);
      // A call of the agent's in the rank is evidence enough; the declaration is kept where there is none.
      const tier = atHome(key) ? 2 : 3;
      if (!rank[tier]!.has(key)) rank[tier]!.set(key, { agent, basis: "declared", start: Number.NEGATIVE_INFINITY });
    }
    // Presence alone (rank 3, homed or reached in) never claims for an agent that started another claimant there: a
    // subagent's main agent, or the session whose command started this one.
    const present = [...rank[2]!.values(), ...rank[3]!.values()].map(({ agent }) => agent);
    for (const claimants of [rank[2]!, rank[3]!]) {
      for (const [key, { agent }] of [...claimants]) if (present.some(other => this.#startedAgent(agent, other))) claimants.delete(key);
    }
    const deciding = [...(rank.find(claimants => claimants.size > 0)?.values() ?? [])];
    return {
      agents: deciding.map(({ agent }) => agent),
      evidence: deciding.map(({ agent, basis, callId }) => (callId === undefined ? { agent, basis } : { agent, basis, callId })),
      covering: [...covering.values()],
    };
  }

  /** Whether `ancestor` started `agent`, directly or through the agents between them. */
  #startedAgent(ancestor: AgentRef, agent: AgentRef): boolean {
    const target = agentKey(ancestor);
    const seen = new Set<string>();
    let current: AgentRef | undefined = agent;
    while (current !== undefined && !seen.has(agentKey(current))) {
      seen.add(agentKey(current));
      // A subagent is its session's own agent's; a session's own agent is the agent its lineage names.
      current = current.agentId !== undefined ? { sessionId: current.sessionId } : this.#startedBy.get(current.sessionId);
      if (current !== undefined && agentKey(current) === target) return true;
    }
    return false;
  }

  *#calls(): Iterable<KeptCall> {
    for (const calls of this.#running.values()) yield* calls.values();
    for (const calls of this.#finished.values()) yield* calls;
  }
}

/** What a call may write, as its effect and its command's reach say. */
export interface ClaimingCall {
  /**
   * An edit tool's call writes only the files it names; a command or any other call may write what it reaches; a read
   * or a dispatch writes nothing itself, so it is kept only to tell that its agent had a call running.
   */
  readonly kind: "edit" | "command" | "other" | "read" | "dispatch";
  /** The files an edit tool's call names (absolute). */
  readonly named: readonly string[];
  /** The files and folders a command writes to by name (absolute). */
  readonly targets: readonly string[];
  /** The folders the call runs in (absolute); none where its agent's calls name no folder and it moves nowhere. */
  readonly folders: readonly string[];
}

export type CallOutcome = "ok" | "failed" | "interrupted";

/** A file a walk found changed: where (absolute), in which checkout (its root), and its stamp. */
export interface ObservedChange {
  readonly path: string;
  readonly checkout: string;
  readonly stamp: number;
  /**
   * Where nothing stamps the change (a file gone whose folder could not be stamped): when the read that last saw the
   * file began. A call that ran at any time from then to `stamp` covers it.
   */
  readonly since?: number;
}

export interface Claims {
  /** The agents the change is attributed to; two or more is a tie, none is no claim. */
  readonly agents: readonly AgentRef[];
  /** What put each of `agents` in the deciding rank, in the same order. */
  readonly evidence: readonly ClaimEvidence[];
  /** Every agent with a call that ran across the change's stamp, claimant or not. */
  readonly covering: readonly AgentRef[];
}

/**
 * Why an agent claims a change (`ClaimBasis`), and the call that did, where one did: a program's declaration names none.
 */
export interface ClaimEvidence {
  readonly agent: AgentRef;
  readonly basis: ClaimBasis;
  readonly callId?: string;
}

/** The most finished calls kept for an agent; past this the oldest go, and a change made in one is judged without it. */
export const MAX_FINISHED_CALLS = 1_000;

/**
 * The most finished calls kept across every agent of the repository, which each change's attribution weighs; past this
 * the calls that ended first go, whoever made them.
 */
export const MAX_KEPT_CALLS = 10_000;

/**
 * How long a released session's calls are kept, on the calls' clock (milliseconds). A reader reads what a call wrote
 * at the notice of it, within seconds, and the walk of the other worktrees rereads each every `WORKTREE_FULL_WALK_MS`:
 * twice that is past every read still due, so a change found later is judged without them.
 */
export const RELEASED_CALLS_MS = 1_200_000;

interface RunningCall extends ClaimingCall {
  readonly agent: AgentRef;
  readonly callId: string;
  readonly start: number;
}

interface FinishedCall extends RunningCall {
  readonly end: number;
  readonly outcome: CallOutcome;
}

type KeptCall = RunningCall & { readonly end?: number; readonly outcome?: CallOutcome };

/** Whether `call` ran at `stamp`, or with `since`, at some time from `since` to `stamp`. */
function ranAcross(call: KeptCall, stamp: number, since = stamp): boolean {
  return call.start <= stamp && (call.end === undefined || since <= call.end);
}

/** An agent's key: its session, and its subagent's id after a NUL, which no id holds. */
function agentKey(agent: AgentRef): string {
  return agent.agentId === undefined ? agent.sessionId : `${agent.sessionId}\u0000${agent.agentId}`;
}

function sessionOf(key: string): string {
  const cut = key.indexOf("\u0000");
  return cut < 0 ? key : key.slice(0, cut);
}
