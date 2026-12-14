/**
 * One owner per checkout session for every edit whose `.rerail` check did not run, so it is still owed:
 * file-local queue expiry, local worker failure, local worker kill, cross-file turn wait, fallback queue wait,
 * unexpected abort while the session is still open, and disk mismatches (`!asWritten`).
 *
 * Every lane reports unrun edits here instead of closing them as completed or leaving them until the file's next
 * write. Before any recheck runs, this owner verifies the session is open, the checkout still exists, the edit is
 * still the newest revision for its lane and owner, and disk matches (`asWritten`). Rechecks run in the background
 * without lengthening turn end (`settleUnwaited`) for work the turn end cannot finish promptly.
 */
import type { AuditOwner } from "../audit/audit.js";
import { asWritten, type Gathered } from "./rr-edit-runs.js";
import { checkoutRemoved } from "./rr-removed-checkout.js";

export type OwedLane = "local" | "cross" | "fallback";

export type OwedReason = "waited" | "failed" | "killed" | "aborted" | "disk-mismatch";

/** What each `.rerail` lane gives the owed-checks owner to validate and re-run its owed edits. */
export interface OwedLaneAdapter {
  /** Whether `file` is still the newest edit of its path for `owner` in this lane. */
  isCurrent(file: Gathered, owner: AuditOwner): boolean;
  /** Whether the lane can accept a recheck now without immediately queueing behind unrelated work or hitting a stop. */
  canRecheckNow(): boolean;
  /** Whether the lane is blocked only temporarily (still worth scheduling retries) vs stopped (e.g., over-budget). */
  mayRetryLater(): boolean;
  /** Whether a recheck of `files` started at turn end can finish promptly enough for turn end to wait for it. */
  quickAtTurnEnd(files: readonly Gathered[]): boolean;
  /** Clears any kept unreported base for `path` (e.g., when the checkout is removed). */
  clearBase(path: string, owner: AuditOwner): void;
  /** Optional grouping key so owed rechecks only batch edits sharing compatible policy sets and scopes. */
  batchKey?(file: Gathered): string;
  /** Re-runs `files` (already verified current and matching disk) for `owner`. */
  recheck(files: readonly Gathered[], owner: AuditOwner): Promise<void>;
}

interface OwedEntry {
  readonly lane: OwedLane;
  readonly owner: AuditOwner;
  file: Gathered;
  reason: OwedReason;
  /** Earliest timestamp (`Date.now()`) when a timer-driven retry may dispatch; `Infinity` for turn-end-only entries. */
  nextAt: number;
  /** Order in which the edit first became owed, so older owed edits run first. */
  readonly owedOrder: number;
}

interface RevisionAttempts {
  readonly revision: number;
  failures: number;
  waits: number;
}

/** Backoff steps (ms) for transient worker failures, kills, and unexpected aborts. */
const FAILURE_BACKOFF_MS = [50, 250, 1_000] as const;
/** Maximum automatic retries for consecutive deterministic failures/kills/aborts of the same revision. */
const MAX_FAILURE_ATTEMPTS = FAILURE_BACKOFF_MS.length;
/** Backoff steps (ms) while polling for a cross-file or fallback turn slot to become free. */
const WAIT_POLL_MS = [100, 250, 500, 1_000, 2_000] as const;

function entryKey(lane: OwedLane, owner: AuditOwner, path: string): string {
  return `${lane}\0${owner}\0${path}`;
}

export class RerailOwedChecks {
  readonly #workspaceRoot: string;
  readonly #lanes = new Map<OwedLane, OwedLaneAdapter>();
  readonly #owed = new Map<string, OwedEntry>();
  /** Retry counters per `(lane, owner, path)` kept across dispatches so permanent failures stop at `MAX_FAILURE_ATTEMPTS`. */
  readonly #attempts = new Map<string, RevisionAttempts>();
  readonly #inFlight = new Set<Promise<void>>();
  #timer: NodeJS.Timeout | undefined;
  #nextOrder = 0;
  #closed = false;

  constructor(workspaceRoot: string) {
    this.#workspaceRoot = workspaceRoot;
  }

  /** Registers `adapter` as the handler for `lane`. */
  register(lane: OwedLane, adapter: OwedLaneAdapter): void {
    this.#lanes.set(lane, adapter);
  }

  /** Number of currently owed edits across all lanes. */
  get pendingCount(): number {
    return this.#owed.size;
  }

  /**
   * Records `files` from `lane` as owed because their check did not run (`reason`), preserving the oldest unreported
   * base across edits of the same file. Schedules automatic rechecks without waiting for another write.
   */
  owe(lane: OwedLane, files: readonly Gathered[], owner: AuditOwner, reason: OwedReason): void {
    if (this.#closed || files.length === 0) return;
    const adapter = this.#lanes.get(lane);
    if (adapter === undefined) return;
    if (checkoutRemoved(this.#workspaceRoot)) {
      for (const file of files) {
        const key = entryKey(lane, owner, file.edit.path);
        adapter.clearBase(file.edit.path, owner);
        this.#owed.delete(key);
        this.#attempts.delete(key);
      }
      return;
    }
    const now = Date.now();
    for (const file of files) {
      if (!adapter.isCurrent(file, owner)) continue;
      if (reason === "disk-mismatch" && owner !== "session") continue;
      const key = entryKey(lane, owner, file.edit.path);
      const existing = this.#owed.get(key);
      const merged: Gathered = existing !== undefined ? { ...file, base: existing.file.base } : file;
      const prev = this.#attempts.get(key);
      const counts: RevisionAttempts = prev !== undefined && prev.revision === file.revision
        ? prev
        : { revision: file.revision, failures: 0, waits: 0 };
      const isFailure = reason === "failed" || reason === "killed" || reason === "aborted";
      if (isFailure) {
        counts.failures += 1;
        this.#attempts.set(key, counts);
        if (counts.failures > MAX_FAILURE_ATTEMPTS) {
          this.#owed.delete(key);
          continue;
        }
      } else if (reason === "waited" && lane !== "local") {
        counts.waits += 1;
        this.#attempts.set(key, counts);
      }
      let nextAt: number;
      if (reason === "disk-mismatch") {
        nextAt = Number.POSITIVE_INFINITY;
      } else if (isFailure) {
        const delayMs = FAILURE_BACKOFF_MS[Math.min(counts.failures - 1, FAILURE_BACKOFF_MS.length - 1)]!;
        nextAt = now + delayMs;
      } else if (lane === "local") {
        // Local waited edits dispatch immediately as soon as any worker is free; if one is already free, next tick.
        nextAt = adapter.canRecheckNow() ? now : Number.POSITIVE_INFINITY;
      } else {
        // Cross-file and fallback waited edits wait for the pool turn to clear, polling gently without spamming audits.
        const delayMs = WAIT_POLL_MS[Math.min(Math.max(0, counts.waits - 1), WAIT_POLL_MS.length - 1)]!;
        nextAt = now + delayMs;
      }
      this.#owed.set(key, {
        lane,
        owner,
        file: merged,
        reason,
        nextAt,
        owedOrder: existing?.owedOrder ?? ++this.#nextOrder,
      });
    }
    this.#schedule();
  }

  /** Marks `path` at `revision` as checked (or superseded by a newer check) in `lane` for `owner`. */
  settled(lane: OwedLane, path: string, owner: AuditOwner, revision: number): void {
    const key = entryKey(lane, owner, path);
    const entry = this.#owed.get(key);
    if (entry !== undefined && entry.file.revision <= revision) this.#owed.delete(key);
    const counts = this.#attempts.get(key);
    if (counts !== undefined && counts.revision <= revision) this.#attempts.delete(key);
  }

  /**
   * Wakes owed edits in `lane` when capacity opens (e.g., a local worker became free). Dispatches synchronously onto
   * the free worker ahead of newer queued checks so older owed edits keep priority.
   */
  wake(lane: OwedLane): void {
    if (this.#closed) return;
    this.#dispatchLane(lane, false, false);
    this.#schedule();
  }

  /** Wakes owed edits across all lanes (e.g., after rules reload). */
  wakeAll(): void {
    if (this.#closed) return;
    for (const lane of this.#lanes.keys()) this.#dispatchLane(lane, false, false);
    this.#schedule();
  }

  /**
   * Turn end recheck: re-checks disk-mismatched and ready owed edits across all lanes. Returns a promise only for
   * rechecks whose lane reports `quickAtTurnEnd` (work the turn end can show promptly); slower or queued rechecks run
   * in the background so turn end never waits for work it cannot show.
   */
  recheckAtTurnEnd(): Promise<void> | undefined {
    if (this.#closed || this.#owed.size === 0) return undefined;
    const waited: Promise<void>[] = [];
    for (const lane of this.#lanes.keys()) {
      const started = this.#dispatchLane(lane, true, true);
      if (started !== undefined) waited.push(started);
    }
    this.#schedule();
    if (waited.length === 0) return undefined;
    return waited.length === 1 ? waited[0] : Promise.all(waited).then(() => undefined);
  }

  /** Stops all timers and drops all owed edits when the session closes. */
  close(): void {
    this.#closed = true;
    clearTimeout(this.#timer);
    this.#timer = undefined;
    this.#owed.clear();
    this.#attempts.clear();
  }

  #dispatchLane(lane: OwedLane, includeDiskMismatch: boolean, forTurnEnd: boolean): Promise<void> | undefined {
    const adapter = this.#lanes.get(lane);
    if (adapter === undefined || this.#closed) return undefined;

    const candidates = [...this.#owed.entries()]
      .filter(([, entry]) => entry.lane === lane)
      .sort(([, a], [, b]) => a.owedOrder - b.owedOrder);
    if (candidates.length === 0) return undefined;

    if (checkoutRemoved(this.#workspaceRoot)) {
      for (const [key, entry] of candidates) {
        adapter.clearBase(entry.file.edit.path, entry.owner);
        this.#owed.delete(key);
        this.#attempts.delete(key);
      }
      return undefined;
    }

    if (!adapter.mayRetryLater()) {
      for (const [key] of candidates) {
        this.#owed.delete(key);
        this.#attempts.delete(key);
      }
      return undefined;
    }

    const now = Date.now();
    // Prune superseded entries first.
    const eligible: [string, OwedEntry][] = [];
    for (const [key, entry] of candidates) {
      if (!adapter.isCurrent(entry.file, entry.owner)) {
        this.#owed.delete(key);
        this.#attempts.delete(key);
        continue;
      }
      if (entry.reason === "disk-mismatch") {
        if (!includeDiskMismatch) continue;
      } else if (!forTurnEnd && entry.nextAt !== Number.POSITIVE_INFINITY && entry.nextAt > now) {
        continue;
      } else if (forTurnEnd && entry.reason !== "waited" && entry.nextAt !== Number.POSITIVE_INFINITY && entry.nextAt > now) {
        continue;
      }
      eligible.push([key, entry]);
    }
    if (eligible.length === 0) return undefined;

    if (!adapter.canRecheckNow()) {
      this.#deferBlocked(lane, eligible, now);
      return undefined;
    }

    // Group eligible entries by owner and optional adapter batchKey (preserving order), rechecking disk before dispatch.
    const groups = new Map<string, { owner: AuditOwner; entries: [string, OwedEntry][] }>();
    for (const pair of eligible) {
      const owner = pair[1].owner;
      const groupKey = `${owner}\0${adapter.batchKey?.(pair[1].file) ?? ""}`;
      let group = groups.get(groupKey);
      if (group === undefined) {
        group = { owner, entries: [] };
        groups.set(groupKey, group);
      }
      group.entries.push(pair);
    }

    const turnEndPromises: Promise<void>[] = [];
    const groupList = [...groups.values()];
    for (let i = 0; i < groupList.length; i += 1) {
      const { owner, entries } = groupList[i]!;
      if (!adapter.canRecheckNow()) {
        this.#deferBlocked(lane, groupList.slice(i).flatMap(remaining => remaining.entries), now);
        break;
      }
      const ready: Gathered[] = [];
      for (const [key, entry] of entries) {
        if (asWritten(this.#workspaceRoot, entry.file)) {
          this.#owed.delete(key);
          ready.push(entry.file);
        } else if (owner === "session") {
          // Disk changed away from this edit: stay owed as disk-mismatch without busy-spinning.
          entry.reason = "disk-mismatch";
          entry.nextAt = Number.POSITIVE_INFINITY;
        } else {
          this.#owed.delete(key);
        }
      }
      if (ready.length === 0) continue;
      const waitAtTurnEnd = forTurnEnd && owner === "session" && ready.some((f) => f.mode !== "log") && adapter.quickAtTurnEnd(ready);
      const task = adapter.recheck(ready, owner).catch((error: unknown) => {
        process.stderr.write(`rerail: an owed .rerail recheck failed: ${error instanceof Error ? error.message : String(error)}\n`);
      });
      this.#inFlight.add(task);
      void task.finally(() => this.#inFlight.delete(task));
      if (waitAtTurnEnd) turnEndPromises.push(task);
    }

    if (turnEndPromises.length === 0) return undefined;
    return turnEndPromises.length === 1 ? turnEndPromises[0] : Promise.all(turnEndPromises).then(() => undefined);
  }

  /**
   * Parks blocked local entries until `wake("local")` fires on worker completion (preventing 0 ms timer spin),
   * and advances the poll backoff for blocked cross-file or fallback entries.
   */
  #deferBlocked(lane: OwedLane, entries: readonly [string, OwedEntry][], now: number): void {
    if (lane === "local") {
      for (const [, entry] of entries) {
        if (entry.reason !== "disk-mismatch") entry.nextAt = Number.POSITIVE_INFINITY;
      }
      return;
    }
    for (const [key, entry] of entries) {
      if (entry.reason === "disk-mismatch") continue;
      const prev = this.#attempts.get(key);
      const counts: RevisionAttempts = prev !== undefined && prev.revision === entry.file.revision
        ? prev
        : { revision: entry.file.revision, failures: 0, waits: 0 };
      counts.waits += 1;
      this.#attempts.set(key, counts);
      const delayMs = WAIT_POLL_MS[Math.min(Math.max(0, counts.waits - 1), WAIT_POLL_MS.length - 1)]!;
      entry.nextAt = now + delayMs;
    }
  }

  #schedule(): void {
    clearTimeout(this.#timer);
    this.#timer = undefined;
    if (this.#closed) return;
    let earliest = Number.POSITIVE_INFINITY;
    for (const entry of this.#owed.values()) {
      if (entry.nextAt < earliest) earliest = entry.nextAt;
    }
    if (!Number.isFinite(earliest)) return;
    const waitMs = Math.max(0, earliest - Date.now());
    this.#timer = setTimeout(() => {
      this.#timer = undefined;
      if (this.#closed) return;
      for (const lane of this.#lanes.keys()) this.#dispatchLane(lane, false, false);
      this.#schedule();
    }, waitMs);
    this.#timer.unref();
  }
}
