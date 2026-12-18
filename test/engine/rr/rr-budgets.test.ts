import { totalmem } from "node:os";
import { describe, expect, it } from "vitest";
import { engineCores } from "../../../src/engine/rr/cpu-quota.js";
import { daemonMemoryBytes, describeBudgets, localColdDeadlineMs, localWorkerBudgets, localWorkerCount, rrBudgets, rrMemoryBytes } from "../../../src/engine/rr/rr-budgets.js";

describe("describeBudgets", () => {
  it("reads rule files on every core, for at most 5 minutes", () => {
    const budgets = describeBudgets({});
    expect(budgets.deadlineMs).toBe(5 * 60_000);
    expect(budgets.threads).toBe(engineCores());
  });

  it("takes its deadline and threads from their variables, never the runs' deadline", () => {
    const budgets = describeBudgets({ RERAIL_RR_DESCRIBE_DEADLINE_MS: "5000", RERAIL_RR_THREADS: "3", RERAIL_RR_DEADLINE_MS: "9000" });
    expect(budgets.deadlineMs).toBe(5000);
    expect(budgets.threads).toBe(3);
  });

  it("leaves a run on half the cores", () => {
    expect(rrBudgets(undefined, {}).threads).toBe(Math.max(1, Math.floor(engineCores() / 2)));
  });

  it("caps file-local workers at 1 thread, 60 s default deadline, and one worker per core up to 8", () => {
    const budgets = localWorkerBudgets({});
    expect(budgets.threads).toBe(1);
    expect(budgets.deadlineMs).toBe(60_000);
    expect(budgets.store).toBe(false);
    expect(localWorkerBudgets({ RERAIL_RR_DEADLINE_MS: "12000" }).deadlineMs).toBe(12_000);
    expect(localColdDeadlineMs({})).toBe(180_000);
    expect(localColdDeadlineMs({ RERAIL_RR_DEADLINE_MS: "12000" })).toBe(12_000);
    expect([1, 4, 8, 16].map(cores => localWorkerCount({}, cores))).toEqual([1, 4, 8, 8]);
    expect(localWorkerCount({})).toBe(Math.max(1, Math.min(8, engineCores())));
    expect(localWorkerCount({ RERAIL_RR_LOCAL_WORKERS: "3" })).toBe(3);
    expect(() => localWorkerCount({ RERAIL_RR_LOCAL_WORKERS: "0" })).toThrow("RERAIL_RR_LOCAL_WORKERS");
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
