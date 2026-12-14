import { availableParallelism, totalmem } from "node:os";
import { describe, expect, it } from "vitest";
import { daemonMemoryBytes, describeBudgets, localBurstWorkerCount, localWorkerBudgets, localWorkerCount, rrBudgets, rrMemoryBytes } from "../../../src/engine/rr/rr-budgets.js";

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

  it("caps file-local workers at 1 thread, 60 s default deadline, and 1..4 workers", () => {
    const budgets = localWorkerBudgets({});
    expect(budgets.threads).toBe(1);
    expect(budgets.deadlineMs).toBe(60_000);
    expect(budgets.store).toBe(false);
    expect(localWorkerBudgets({ RERAIL_RR_DEADLINE_MS: "12000" }).deadlineMs).toBe(12_000);
    expect(localWorkerCount({})).toBe(Math.max(1, Math.min(4, Math.floor(availableParallelism() / 4))));
    expect(localWorkerCount({ RERAIL_RR_LOCAL_WORKERS: "3" })).toBe(3);
    expect(() => localWorkerCount({ RERAIL_RR_LOCAL_WORKERS: "0" })).toThrow("RERAIL_RR_LOCAL_WORKERS");
    expect(localBurstWorkerCount({})).toBe(Math.max(localWorkerCount({}), Math.floor(availableParallelism() / 2)));
    expect(localBurstWorkerCount({ RERAIL_RR_LOCAL_WORKERS: "2" })).toBe(2);
  });
});

describe("rrMemoryBytes", () => {
  it("caps each child, and the resident sessions together, at half the physical memory or RERAIL_RR_MEMORY_MB", () => {
    expect(rrMemoryBytes({})).toBe(Math.floor(totalmem() / 2));
    expect(rrMemoryBytes({ RERAIL_RR_MEMORY_MB: "512" })).toBe(512 * 1024 ** 2);
    expect(rrBudgets(undefined, { RERAIL_RR_MEMORY_MB: "512" }).memoryBytes).toBe(512 * 1024 ** 2);
  });
});

describe("daemonMemoryBytes", () => {
  it("caps the daemon as a child is capped, at half the physical memory, or at RERAIL_DAEMON_MEMORY_MB", () => {
    expect(daemonMemoryBytes({})).toBe(Math.floor(totalmem() / 2));
    expect(daemonMemoryBytes({ RERAIL_DAEMON_MEMORY_MB: "2048", RERAIL_RR_MEMORY_MB: "512" })).toBe(2048 * 1024 ** 2);
    expect(() => daemonMemoryBytes({ RERAIL_DAEMON_MEMORY_MB: "lots" })).toThrow('RERAIL_DAEMON_MEMORY_MB is "lots"');
  });
});
