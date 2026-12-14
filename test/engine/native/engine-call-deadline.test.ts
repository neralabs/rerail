/**
 * A check's engine call past its deadline (`engine-call-deadline.ts`): the check gives up on it, which closes its
 * workspace and so frees the engine's CPU slot for every other workspace (the engine side:
 * `an_apply_whose_workspace_was_closed_holds_the_cpu_slot_no_more`), says so in the log, and fails with why.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { EngineCallTimeout, withinEngineDeadline } from "../../../src/engine/native/engine-call-deadline.js";

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

describe("an engine call of a check", () => {
  it("that never comes back is given up at its deadline: its workspace closed, the log told, and the check failed with why", async () => {
    const giveUp = vi.fn();
    const lines: string[] = [];
    const never = Promise.withResolvers<string>().promise;
    const checked = withinEngineDeadline(never, { what: "checking src/hang.js", giveUp, deadlineMs: 60_000, log: line => lines.push(line) });
    const failed = expect(checked).rejects.toThrow(EngineCallTimeout);

    await vi.advanceTimersByTimeAsync(59_999);
    expect(giveUp).not.toHaveBeenCalled();
    expect(lines).toEqual([]);

    await vi.advanceTimersByTimeAsync(1);
    await failed;
    await expect(checked).rejects.toThrow("the engine did not finish checking src/hang.js within 60 s, so it was stopped for this check; other repositories' checks go on");
    expect(giveUp).toHaveBeenCalledTimes(1);
    expect(lines).toEqual(["rerail: the engine did not finish checking src/hang.js within 60 s, so it was stopped for this check; other repositories' checks go on\n"]);
  });

  it("that answers in time gives its answer, and nothing is given up", async () => {
    const giveUp = vi.fn();
    const checked = withinEngineDeadline(Promise.resolve("result"), { what: "checking src/a.js", giveUp, deadlineMs: 60_000, log: () => undefined });
    expect(await checked).toBe("result");
    await vi.advanceTimersByTimeAsync(120_000);
    expect(giveUp).not.toHaveBeenCalled();
  });

  it("that fails in time fails the check with its own error", async () => {
    const giveUp = vi.fn();
    const busy = new Error("WORKSPACE_BUSY");
    await expect(withinEngineDeadline(Promise.reject(busy), { what: "checking src/a.js", giveUp, log: () => undefined })).rejects.toBe(busy);
    expect(giveUp).not.toHaveBeenCalled();
  });

  it("that fails after it was given up leaves no unhandled rejection", async () => {
    const unhandled = vi.fn();
    process.on("unhandledRejection", unhandled);
    try {
      const { promise: late, reject } = Promise.withResolvers<string>();
      const checked = withinEngineDeadline(late, { what: "checking src/hang.js", giveUp: () => undefined, deadlineMs: 1_000, log: () => undefined });
      const failed = expect(checked).rejects.toThrow(EngineCallTimeout);
      await vi.advanceTimersByTimeAsync(1_000);
      await failed;
      // The closed workspace's call ends at last, with the error a closed workspace gives.
      reject(new Error("policy workspace is closed"));
      await vi.advanceTimersByTimeAsync(0);
      expect(unhandled).not.toHaveBeenCalled();
    } finally {
      process.off("unhandledRejection", unhandled);
    }
  });
});
