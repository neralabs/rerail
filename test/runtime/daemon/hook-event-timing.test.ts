import { describe, expect, it } from "vitest";
import { HookEventTiming } from "../../../src/runtime/daemon/hook-event-timing.js";

/** The limit past which these timings write a line for an answered event. */
const SLOW_MS = 1_000;

/** A timing on a clock the test moves, and the lines it wrote. */
function timed() {
  const clock = { now: 0 };
  const lines: string[] = [];
  const timing = new HookEventTiming(line => lines.push(line), SLOW_MS, () => clock.now);
  timing.read("session-start", "s");
  return { clock, lines, timing };
}

describe("a hook event's timing", () => {
  it("writes nothing for an event answered within its limit", () => {
    const { clock, lines, timing } = timed();
    clock.now = 1_000;
    timing.ended("answered");
    expect(lines).toEqual([]);
  });

  it("names the waits of a slow event, longest first, and the rest as unattributed", () => {
    const { clock, lines, timing } = timed();
    const queued = timing.begin("earlier-events");
    clock.now = 8_000;
    queued();
    const rules = timing.begin("rules");
    clock.now = 8_050;
    rules();
    const open = timing.begin("session-open");
    clock.now = 11_000;
    open();
    clock.now = 12_250;
    timing.ended("answered");
    // The 50 ms rules wait is too short to name: it counts as unattributed.
    expect(lines).toEqual([
      "rerail: hook event session-start of session s took 12250 ms in the daemon, answered: 8000 ms queued behind the session's earlier events, 2950 ms opening the session, 1300 ms unattributed\n",
    ]);
  });

  it("writes its line when its hook gives up, with the wait still going, and none again when it ends", () => {
    const { clock, lines, timing } = timed();
    clock.now = 100;
    timing.begin("code-rules");
    clock.now = 400;
    timing.gaveUp();
    clock.now = 40_000;
    timing.ended("answered");
    expect(lines).toEqual([
      "rerail: hook event session-start of session s took 400 ms in the daemon, the hook disconnected before the answer: 300 ms waiting for code rules to load (in progress), 100 ms unattributed\n",
    ]);
  });

  it("names the wait in progress when its hook disconnects, however short", () => {
    const { clock, lines, timing } = timed();
    clock.now = 300;
    timing.begin("edit-checks");
    clock.now = 320;
    timing.gaveUp();
    expect(lines).toEqual([
      "rerail: hook event session-start of session s took 320 ms in the daemon, the hook disconnected before the answer: 20 ms waiting for edit checks (in progress), 300 ms unattributed\n",
    ]);
  });

  it("says so when its hook gives up before its request is read", () => {
    const lines: string[] = [];
    const clock = { now: 0 };
    const timing = new HookEventTiming(line => lines.push(line), SLOW_MS, () => clock.now);
    timing.begin("request");
    clock.now = 30_000;
    timing.gaveUp();
    expect(lines).toEqual([
      "rerail: hook event (request not read yet) took 30000 ms in the daemon, the hook disconnected before the answer: 30000 ms reading the request (in progress)\n",
    ]);
  });
});
