// The one shape every performance measurement is kept in: a JSONL line per workload × metric × subject.
// The history store, its charts, the regression check and the Release pull request's comparison read only this, so a
// runner (engine.ts for the engine core; the daemon slice's runner) owns how it measures and nothing downstream needs
// to know.
//
// A series is (slice, suite, workload, metric, machine.class): a renamed metric or workload starts a new one. Records
// never name the machine itself (AGENTS.md: no hostnames, users or addresses), only its class and model.

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, mkdirSync } from "node:fs";
import { dirname } from "node:path";

import type { MachineInfo } from "../../scripts/ship/platform.js";
import { median, spread } from "../../scripts/ship/verdict.js";

export const SCHEMA = "rerail-perf/v1";

/** engine: one process over one repository. daemon: one daemon over worktrees and sessions. */
export type Slice = "engine" | "daemon";
export type Unit = "ms" | "mb" | "bytes" | "count";

/** What was measured: a commit of main or another ref, or a published release. */
export interface Subject {
  kind: "ref" | "release";
  commit: string;
  ref: string | null;
  /** The release's version, for kind release. */
  version: string | null;
}

export interface Machine {
  /** The series key: RERAIL_PERF_MACHINE_CLASS, else derived from the model. Series compare only within a class. */
  class: string;
  cpu_model: string | null;
  logical_cpus: number;
  kernel: string;
  os: string | null;
}

export interface PerfRecord {
  schema: typeof SCHEMA;
  slice: Slice;
  suite: string;
  workload: string;
  metric: string;
  unit: Unit;
  /** Every measured sample, in run order. */
  samples: number[];
  median: number;
  /** (max - min) / median, in percent (scripts/ship/verdict.ts spread). */
  spread_pct: number;
  subject: Subject;
  machine: Machine;
  /** The highest one-minute load average at any sample's start; null where the platform keeps none. */
  load: number | null;
  /** A hash of the workload's findings, the same for the same work done; null where the workload has none. */
  findings: string | null;
  started_at: string;
  /** The CI run that made it (GITHUB_RUN_ID), null for a local run. */
  run_id: string | null;
}

export interface Context {
  slice: Slice;
  subject: Subject;
  machine: Machine;
  started_at: string;
  run_id: string | null;
}

/** A record of `samples`, which must hold at least one value. */
export function record(
  context: Context,
  fields: { suite: string; workload: string; metric: string; unit: Unit; samples: readonly number[]; load: number | null; findings: string | null },
): PerfRecord {
  if (fields.samples.length === 0) throw new Error(`${fields.suite}/${fields.workload} ${fields.metric}: no samples`);
  const { slice, subject, machine, started_at, run_id } = context;
  return {
    schema: SCHEMA,
    slice,
    suite: fields.suite,
    workload: fields.workload,
    metric: fields.metric,
    unit: fields.unit,
    samples: [...fields.samples],
    median: median(fields.samples),
    spread_pct: Math.round(spread(fields.samples) * 1000) / 10,
    subject,
    machine,
    load: fields.load,
    findings: fields.findings,
    started_at,
    run_id,
  };
}

/**
 * The checkout at `dir` as a subject: its HEAD commit, and the ref it was checked out as: RERAIL_PERF_REF (a workflow
 * that checks out a ref other than its own sets it), else the branch HEAD is on, if any.
 */
export function refSubject(dir: string): Subject {
  const git = (...args: string[]): string => execFileSync("git", args, { cwd: dir, encoding: "utf8" }).trim();
  const commit = git("rev-parse", "HEAD");
  let ref: string | null = process.env.RERAIL_PERF_REF || null;
  if (ref === null) {
    const branch = git("rev-parse", "--abbrev-ref", "HEAD");
    ref = branch === "HEAD" ? null : branch;
  }
  return { kind: "ref", commit, ref, version: null };
}

/** The machine a platform reports, without its host name. */
export function machineOf(info: MachineInfo): Machine {
  const derived = [info.os ?? "unknown-os", info.cpu_model ?? "unknown-cpu", `${info.logical_cpus}cpu`]
    .join("-")
    .toLowerCase()
    .replace(/[^a-z0-9.]+/g, "-")
    .replace(/^-|-$/g, "");
  return { class: process.env.RERAIL_PERF_MACHINE_CLASS || derived, cpu_model: info.cpu_model, logical_cpus: info.logical_cpus, kernel: info.kernel, os: info.os };
}

/** The order-free identity of a findings listing: the sha256 of its sorted, non-empty lines. */
export function findingsHash(lines: Iterable<string>): string {
  const sorted = [...lines].filter((line) => line.length > 0).sort();
  return createHash("sha256").update(sorted.join("\n")).digest("hex");
}

/** Appends `records` to the JSONL file at `path`. */
export function appendRecords(path: string, records: readonly PerfRecord[]): void {
  if (records.length === 0) return;
  mkdirSync(dirname(path), { recursive: true });
  appendFileSync(path, records.map((r) => JSON.stringify(r)).join("\n") + "\n");
}
