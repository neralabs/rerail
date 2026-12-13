/**
 * The daemon answers every hook, status line and dashboard request on one event loop. Synchronous work (a Git call
 * through `runGitSync`, a database write waiting for another process's lock) blocks it and leaves every request
 * unanswered meanwhile. A hook that waits for the daemon then times out with `alive but not answering` before its
 * event reaches the daemon, so no hook-event line (`hook-event-timing.ts`) can say what blocked it. This watch says
 * the event loop was blocked, and for how long.
 */
import { performance, type EventLoopUtilization } from "node:perf_hooks";
import { synchronousGitTime } from "../engine/git-start.js";

/** How often the watch looks. */
const TICK_MS = 250;

/** A block this long matters: it is a good part of what a hook waits for the daemon before it times out. */
export const EVENT_LOOP_BLOCKED_MS = 1_000;

/**
 * Writes a line to `log` each time the event loop was busy for more than {@link EVENT_LOOP_BLOCKED_MS} without a
 * break, with how much of it synchronous Git calls took ({@link synchronousGitTime}). Busy is the event loop's own measure
 * (`eventLoopUtilization`): a process the system stopped or put to sleep was not busy, so a timer that fires late after
 * a laptop's sleep writes nothing. The watch keeps no process alive; the function returned ends it.
 */
export function watchEventLoopBlocking(log: (line: string) => void): () => void {
  let since: EventLoopUtilization = performance.eventLoopUtilization();
  let gitSince = synchronousGitTime();
  const timer = setInterval(() => {
    const { active } = performance.eventLoopUtilization(since);
    const git = Math.min(active, synchronousGitTime() - gitSince);
    since = performance.eventLoopUtilization();
    gitSince = synchronousGitTime();
    if (active <= EVENT_LOOP_BLOCKED_MS) return;
    log(`rerail daemon: the event loop was blocked for ${Math.round(active)} ms, so no hook, status line or dashboard request was answered meanwhile; synchronous Git calls took ${Math.round(git)} ms of it\n`);
  }, TICK_MS);
  timer.unref();
  return () => clearInterval(timer);
}
