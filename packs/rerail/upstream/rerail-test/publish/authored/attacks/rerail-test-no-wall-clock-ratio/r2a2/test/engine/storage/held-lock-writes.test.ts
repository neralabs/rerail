import { describe, expect, it } from "vitest";
import { msOf } from "../../support/clock.js";
import { lockHolder, stores } from "../../support/storage/held-lock.js";

describe("record writes while another process holds the write lock", () => {
  it("return at once", async () => {
    const { path, sessions } = await stores();
    const holder = await lockHolder(path);
    await holder.hold();
    const ms = msOf(() => {
      sessions.openSession({ sessionId: "held" }, 1_000);
    });
    expect(ms).toBeLessThan(1_000);
    await holder.release();
  });

  it("opens a session quickly once the lock is free", async () => {
    const { sessions } = await stores();
    const { wallMs } = await runTimed(() => sessions.openSession({ sessionId: "free" }, 2_000));
    expect(wallMs).toBeLessThan(50);
  });
});

import { runTimed } from "../../support/run-timed.js";
