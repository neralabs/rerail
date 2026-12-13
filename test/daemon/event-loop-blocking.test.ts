import { describe, expect, it, onTestFinished, vi } from "vitest";
import { watchEventLoopBlocking } from "../../src/daemon/event-loop-blocking.js";

/** Blocks the event loop for `ms`, as a synchronous Git call or a database write waiting for a lock would. */
function blockEventLoop(ms: number): void {
  const until = performance.now() + ms;
  while (performance.now() < until);
}

/**
 * Watches the event loop with a fake timer, so the test says when the watch looks; the event loop's busy time it reads
 * (`eventLoopUtilization`) and the clock a block runs by stay real. Vitest runs a test's clean-ups in reverse order, so
 * the watch ends while its timer is still fake, then the real timers come back.
 */
function watchWithFakeTimer(lines: string[]): void {
  vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
  onTestFinished(() => {
    vi.useRealTimers();
  });
  onTestFinished(watchEventLoopBlocking(line => lines.push(line)));
}

describe("the daemon's watch for a blocked event loop", () => {
  // A hook that waits out a blocked event loop gives up before its event reaches the daemon, and the daemon log said nothing
  // of why (#1042).
  it("writes a line saying how long the event loop was blocked", async () => {
    const lines: string[] = [];
    watchWithFakeTimer(lines);
    blockEventLoop(1_500);
    await vi.advanceTimersByTimeAsync(250);
    expect(lines).toHaveLength(1);
    const [, blocked, git] = /^rerail daemon: the event loop was blocked for (\d+) ms, so no hook, status line or dashboard request was answered meanwhile; synchronous Git calls took (\d+) ms of it\n$/u.exec(lines[0]!) ?? [];
    expect(Number(blocked)).toBeGreaterThan(1_000);
    // No Git ran: the block was this test's own.
    expect(Number(git)).toBeLessThan(100);
  });

  it("writes nothing while the event loop is free", async () => {
    const lines: string[] = [];
    watchWithFakeTimer(lines);
    await vi.advanceTimersByTimeAsync(1_000);
    expect(lines).toEqual([]);
  });
});
