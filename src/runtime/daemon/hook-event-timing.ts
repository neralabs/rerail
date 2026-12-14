/**
 * How long a hook's event took in the daemon, and what it waited for there. A Claude Code or Codex hook gives up on its
 * event after its own time limit with no more than "Kernel request timed out"; the daemon log line written here says
 * which session's event it was, how long it was in the daemon, and where that time went, while the stall is still
 * fresh: a stall rarely happens again when someone looks for it.
 */
import { synchronousGitTime } from "../../engine/git-start.js";

/**
 * A hook event that takes longer than this in the daemon gets a log line; a quicker one gets none, unless its hook
 * disconnected. Above most waits a hook event makes by design while its hook still waits (a result's 1 s for its
 * edit's checks, a prompt's 5 s for rules that changed), so a call, result or prompt logs only where it took long.
 * Not above a stop's: its file-system scan (up to 10 s) and then its edit checks (`RUN_END_WAIT_MS`, 15 s) can take
 * 25 s, and a stop that uses that budget logs too, as the runtime's own `turn end … waited` line does past 1 s.
 */
export const SLOW_HOOK_EVENT_MS = 10_000;

/**
 * A finished wait shorter than this is not named in the line: its time counts as unattributed. The wait in progress
 * when the line is written is always named, however short: it is where the hook disconnected.
 */
const NAMED_WAIT_MS = 100;

/** What a hook's event can wait for in the daemon, and how its log line says so. */
const WAITS = {
  "request": "reading the request",
  "left-events": "queued behind hook events left while the daemon was unresponsive",
  "earlier-events": "queued behind the session's earlier events",
  "session-open": "opening the session",
  "rules": "waiting for the session's rules",
  "code-rules": "waiting for code rules to load",
  "edit-checks": "waiting for edit checks",
} as const;

export type HookEventWait = keyof typeof WAITS;

/** Where the work of one event notes what it waits for: the waits of an event that no hook waits for are not timed. */
export interface EventWaits {
  /** Starts a wait for `wait`; the function returned ends it, and ends it once however often it is called. */
  begin(wait: HookEventWait): () => void;
}

/** `work`, timed as a wait for `wait` among `waits` when there are any. */
export async function waitingFor<T>(waits: EventWaits | undefined, wait: HookEventWait, work: () => Promise<T>): Promise<T> {
  if (waits === undefined) return await work();
  const end = waits.begin(wait);
  try {
    return await work();
  } finally {
    end();
  }
}

/** How the hook's event ended in the daemon, as its line says. */
type HookEventEnd = "answered" | "failed" | "the hook disconnected before the answer";

interface OpenWait {
  readonly wait: HookEventWait;
  readonly startedAt: number;
}

/**
 * The timing of one hook's event, from when the daemon took the hook's request: the waits its work notes
 * (`EventWaits`), and the time synchronous Git calls blocked the event loop meanwhile, from any session. It writes one
 * line to `log`, at most: when the hook gives up (`gaveUp`), with the wait still going then, or when the event ends
 * (`ended`) after more than `slowMs` ({@link SLOW_HOOK_EVENT_MS}).
 *
 * The Git time is the whole process's, so it can overlap the named waits. A database write that waits for another
 * process's lock is no wait of its own: its time counts in the wait it happens in, or as unattributed.
 */
export class HookEventTiming implements EventWaits {
  readonly #log: (line: string) => void;
  readonly #slowMs: number;
  readonly #now: () => number;
  readonly #startedAt: number;
  readonly #gitAtStart = synchronousGitTime();
  readonly #waited = new Map<HookEventWait, number>();
  readonly #open = new Set<OpenWait>();
  #event: string | undefined;
  #written = false;

  constructor(log: (line: string) => void, slowMs: number = SLOW_HOOK_EVENT_MS, now: () => number = () => performance.now()) {
    this.#log = log;
    this.#slowMs = slowMs;
    this.#now = now;
    this.#startedAt = now();
  }

  /** The event the hook's request carried, once it is read. */
  read(kind: string, sessionId: string): void {
    this.#event = `${kind} of session ${sessionId}`;
  }

  begin(wait: HookEventWait): () => void {
    const open = { wait, startedAt: this.#now() };
    this.#open.add(open);
    return () => {
      if (!this.#open.delete(open)) return;
      this.#waited.set(wait, (this.#waited.get(wait) ?? 0) + this.#now() - open.startedAt);
    };
  }

  /** The hook closed its connection before its answer: the line is written now, whatever the time. */
  gaveUp(): void {
    this.#write("the hook disconnected before the answer");
  }

  /** The event's answer was written, or its work failed: the line is written if the event was slow. */
  ended(end: Exclude<HookEventEnd, "the hook disconnected before the answer">): void {
    if (this.#now() - this.#startedAt > this.#slowMs) this.#write(end);
  }

  #write(end: HookEventEnd): void {
    if (this.#written) return;
    this.#written = true;
    this.#log(this.#line(end));
  }

  #line(end: HookEventEnd): string {
    const now = this.#now();
    const total = now - this.#startedAt;
    const waited = new Map(this.#waited);
    const ongoing = new Set<HookEventWait>();
    for (const { wait, startedAt } of this.#open) {
      waited.set(wait, (waited.get(wait) ?? 0) + now - startedAt);
      ongoing.add(wait);
    }
    const named = [...waited].filter(([wait, ms]) => ms >= NAMED_WAIT_MS || ongoing.has(wait)).sort(([, a], [, b]) => b - a);
    const other = total - named.reduce((sum, [, ms]) => sum + ms, 0);
    const parts = named.map(([wait, ms]) => `${Math.round(ms)} ms ${WAITS[wait]}${ongoing.has(wait) ? " (in progress)" : ""}`);
    if (other >= NAMED_WAIT_MS || parts.length === 0) parts.push(`${Math.round(Math.max(0, other))} ms unattributed`);
    const git = synchronousGitTime() - this.#gitAtStart;
    const gitPart = git >= NAMED_WAIT_MS ? `; synchronous Git calls, from any session, blocked the event loop for ${Math.round(git)} ms of it` : "";
    return `rerail: hook event ${this.#event ?? "(request not read yet)"} took ${Math.round(total)} ms in the daemon, ${end}: ${parts.join(", ")}${gitPart}\n`;
  }
}
