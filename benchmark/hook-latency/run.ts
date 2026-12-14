#!/usr/bin/env node
// Hook-latency and seeded-break benchmark runner (1, 4, and 8 sessions; seeded-break mode; second-writer parity).

import { writeFileSync } from "node:fs";
import { runHookLatencyScenario, runSecondWriterParity, type ScenarioResult, type SecondWriterResult } from "./seeded-breaks.js";

interface CliOptions {
  mode: "latency" | "seeded-breaks" | "second-writer" | "all";
  sessions: number[];
  turns: number;
  turnIntervalMs: number;
  seededBreaks: number;
  ruleId: string;
  packs: string[];
  timeline: boolean;
  localWorkers?: number | undefined;
  deadlineMs?: number | undefined;
  drainMs: number;
  assertBudgets: boolean;
  jsonPath?: string | undefined;
  keep: boolean;
}

function parsePositiveInt(flag: string, raw: string | undefined): number {
  const n = Number(raw);
  if (!Number.isInteger(n) || n <= 0) throw new Error(`${flag} expects a positive integer, got ${String(raw)}`);
  return n;
}

function parseArgs(argv: readonly string[]): CliOptions {
  const opts: CliOptions = {
    mode: "seeded-breaks",
    sessions: [8],
    turns: 6,
    turnIntervalMs: 2_500,
    seededBreaks: 21,
    ruleId: "bandit-b101-assert-used",
    packs: ["python"],
    timeline: false,
    drainMs: 90_000,
    assertBudgets: false,
    keep: false,
  };
  let explicitSessions = false;
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i]!;
    switch (arg) {
      case "--mode": {
        const value = argv[(i += 1)];
        if (value !== "latency" && value !== "seeded-breaks" && value !== "second-writer" && value !== "all") {
          throw new Error(`--mode must be latency, seeded-breaks, second-writer, or all; got ${String(value)}`);
        }
        opts.mode = value;
        break;
      }
      case "--sessions": {
        const raw = argv[(i += 1)] ?? "";
        opts.sessions = raw.split(",").map((part) => parsePositiveInt("--sessions", part.trim()));
        explicitSessions = true;
        break;
      }
      case "--turns":
        opts.turns = parsePositiveInt("--turns", argv[(i += 1)]);
        break;
      case "--turn-interval-ms":
        opts.turnIntervalMs = parsePositiveInt("--turn-interval-ms", argv[(i += 1)]);
        break;
      case "--breaks":
        opts.seededBreaks = parsePositiveInt("--breaks", argv[(i += 1)]);
        break;
      case "--rule":
        opts.ruleId = argv[(i += 1)] ?? opts.ruleId;
        break;
      case "--packs":
        opts.packs = (argv[(i += 1)] ?? "python").split(",").map((p) => p.trim()).filter(Boolean);
        break;
      case "--timeline":
        opts.timeline = true;
        break;
      case "--local-workers":
        opts.localWorkers = parsePositiveInt("--local-workers", argv[(i += 1)]);
        break;
      case "--deadline-ms":
        opts.deadlineMs = parsePositiveInt("--deadline-ms", argv[(i += 1)]);
        break;
      case "--drain-ms":
        opts.drainMs = parsePositiveInt("--drain-ms", argv[(i += 1)]);
        break;
      case "--assert-budgets":
        opts.assertBudgets = true;
        break;
      case "--json":
        opts.jsonPath = argv[(i += 1)];
        break;
      case "--keep":
        opts.keep = true;
        break;
      default:
        throw new Error(`unknown option: ${arg}`);
    }
  }
  if (!explicitSessions && (opts.mode === "latency" || opts.mode === "all")) {
    opts.sessions = [1, 4, 8];
  }
  return opts;
}

function printScenario(result: ScenarioResult): void {
  console.log(`\n=== ${result.mode} | sessions=${result.sessions} | turns=${result.turns} | workers=${result.workerCount} | wall=${result.wallMs} ms ===`);
  if (result.mode === "seeded-breaks") {
    console.log(
      `  T1 seeded breaks never steered:            ${result.seededBreaksNeverSteered} / ${result.seededBreaksTotal}`,
    );
    console.log(
      `  T2 steered at first event after check end: ${result.seededBreaksSteeredAtFirstEvent} / ${result.seededBreaksTotal}`,
    );
  }
  console.log(
    `  T3 file-local queue wait (p50/p95/max):    ${result.fileLocalQueueWait.p50} / ${result.fileLocalQueueWait.p95} / ${result.fileLocalQueueWait.max} ms (expiries=${result.fileLocalExpiries}, failed=${result.fileLocalFailed}, audits=${result.fileLocalAudits})`,
  );
  console.log(
    `     file-local audit total (p50/p95/max):   ${result.fileLocalAuditDuration.p50} / ${result.fileLocalAuditDuration.p95} / ${result.fileLocalAuditDuration.max} ms`,
  );
  console.log(
    `  T4 turn end (Stop) (p50/p95/max):          ${result.turnEndLatency.p50} / ${result.turnEndLatency.p95} / ${result.turnEndLatency.max} ms (n=${result.turnEndLatency.count})`,
  );
  console.log("  Per-hook breakdown (ms):");
  for (const [event, stats] of Object.entries(result.hooksByEvent)) {
    console.log(
      `    ${event.padEnd(18)} n=${String(stats.count).padEnd(4)} p50=${String(stats.p50).padEnd(7)} p95=${String(stats.p95).padEnd(7)} max=${String(stats.max).padEnd(7)} failed=${stats.failed}`,
    );
  }
  const missed = result.breakOutcomes.filter((b) => !b.steered || !b.steeredAtFirstEvent);
  if (missed.length > 0) {
    console.log(`  Breaks missing or delayed (${missed.length}):`);
    for (const b of missed) {
      console.log(
        `    #${b.id} s${b.sessionIndex} ${b.path} (${b.kind}): steered=${b.steered} firstEvent=${b.steeredAtFirstEvent} at=${b.steeredAtEvent ?? "none"} intervening=[${b.interveningEvents.join(",")}] audits=[${b.auditStatuses.join(",")}]`,
      );
    }
  }
  if (result.daemonLogNotes.length > 0) {
    console.log("  Daemon notes:");
    for (const note of result.daemonLogNotes) console.log(`    ${note}`);
  }
}

async function main(): Promise<void> {
  const opts = parseArgs(process.argv.slice(2));
  const results: ScenarioResult[] = [];
  let secondWriter: SecondWriterResult | undefined;

  if (opts.mode === "latency" || opts.mode === "all") {
    for (const sessions of opts.sessions) {
      const res = await runHookLatencyScenario("latency", { ...opts, sessions });
      results.push(res);
      printScenario(res);
    }
  }
  if (opts.mode === "seeded-breaks" || opts.mode === "all") {
    const sessions = opts.mode === "all" ? 8 : opts.sessions[0]!;
    const res = await runHookLatencyScenario("seeded-breaks", { ...opts, sessions });
    results.push(res);
    printScenario(res);
  }
  if (opts.mode === "second-writer" || opts.mode === "all") {
    secondWriter = await runSecondWriterParity(opts);
    console.log(`\n=== second-writer parity: ${secondWriter.passed ? "PASS" : "FAIL"} (${secondWriter.details}) ===`);
  }

  if (opts.jsonPath !== undefined) {
    writeFileSync(opts.jsonPath, `${JSON.stringify({ results, secondWriter }, null, 2)}\n`);
  }

  if (opts.assertBudgets) {
    const violations: string[] = [];
    for (const res of results) {
      if (res.failedHooks > 0) violations.push(`${res.mode} s=${res.sessions}: ${res.failedHooks} hooks failed`);
      if (res.mode === "seeded-breaks") {
        if (res.seededBreaksNeverSteered > 0) {
          violations.push(`T1: ${res.seededBreaksNeverSteered} of ${res.seededBreaksTotal} seeded breaks never steered (target 0)`);
        }
        if (res.seededBreaksSteeredAtFirstEvent < res.seededBreaksTotal) {
          violations.push(`T2: ${res.seededBreaksSteeredAtFirstEvent} of ${res.seededBreaksTotal} steered at first event (target all)`);
        }
        if (res.fileLocalExpiries > 0) {
          violations.push(`T3: ${res.fileLocalExpiries} file-local check expiries (target 0)`);
        }
        if (res.fileLocalQueueWait.p95 > 500) {
          violations.push(`T3: file-local queue wait p95 is ${res.fileLocalQueueWait.p95} ms (target <= 500 ms)`);
        }
      }
    }
    if (secondWriter !== undefined && !secondWriter.passed) {
      violations.push(`second-writer parity failed: ${secondWriter.details}`);
    }
    if (violations.length > 0) {
      console.error("\nBudget assertions failed:");
      for (const v of violations) console.error(`  - ${v}`);
      process.exitCode = 1;
    }
  }
}

await main();
