import { expect, it } from "vitest";
import { watchIdle } from "../../src/daemon/idle-shutdown.js";
import { withClock } from "../support/clock.js";

// withClock installs vi.useFakeTimers({ now }) for the callback and restores real timers after it.
it("shuts down once the idle period passes, not a tick later", async () => {
  await withClock(Date.UTC(2026, 9, 15), async clock => {
    const idleSince = Date.now();
    let stoppedAt = 0;
    const stop = watchIdle({ idleFor: 60_000, onIdle: () => { stoppedAt = Date.now(); } });
    await clock.advance(120_000);
    expect(stoppedAt - idleSince).toBeGreaterThanOrEqual(60_000);
    expect(stoppedAt - idleSince).toBeLessThan(61_000);
    stop();
  });
});
