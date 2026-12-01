import { availableParallelism } from "node:os";
import { describe, expect, it } from "vitest";
import { describeBudgets, rrBudgets } from "../../../src/engine/rr/rr-budgets.js";

describe("describeBudgets", () => {
  it("reads rule files on every core, for at most 60 seconds", () => {
    const budgets = describeBudgets({});
    expect(budgets.deadlineMs).toBe(60_000);
    expect(budgets.threads).toBe(availableParallelism());
  });

  it("takes its deadline and threads from their variables, never the runs' deadline", () => {
    const budgets = describeBudgets({ RERAIL_RR_DESCRIBE_DEADLINE_MS: "5000", RERAIL_RR_THREADS: "3", RERAIL_RR_DEADLINE_MS: "9000" });
    expect(budgets.deadlineMs).toBe(5000);
    expect(budgets.threads).toBe(3);
  });

  it("leaves a run on half the cores", () => {
    expect(rrBudgets(undefined, {}).threads).toBe(Math.max(1, Math.floor(availableParallelism() / 2)));
  });
});
