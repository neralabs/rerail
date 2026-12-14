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

import { z } from "zod";

import type { MachineInfo } from "../../scripts/ship/platform.js";
import { median, spread } from "../../scripts/ship/verdict.js";

export const SCHEMA = "rerail-perf/v1";

/** engine: one process over one repository. daemon: one daemon over worktrees and sessions. */
const SliceSchema = z.enum(["engine", "daemon"]);
export type Slice = z.infer<typeof SliceSchema>;
const UnitSchema = z.enum(["ms", "mb", "bytes", "count"]);
export type Unit = z.infer<typeof UnitSchema>;

/** What was measured: a commit of main or another ref, or a published release (`version`, for kind release). */
const SubjectSchema = z.object({
  kind: z.enum(["ref", "release"]),
  commit: z.string(),
  ref: z.string().nullable(),
  version: z.string().nullable(),
});
export type Subject = z.infer<typeof SubjectSchema>;

/** `class`, the series key: RERAIL_PERF_MACHINE_CLASS, else derived from the model. Series compare only within a class. */
const MachineSchema = z.object({
  class: z.string(),
  cpu_model: z.string().nullable(),
  logical_cpus: z.number(),
  kernel: z.string(),
  os: z.string().nullable(),
});
export type Machine = z.infer<typeof MachineSchema>;

/**
 * One record. `samples`: every measured sample, in run order. `spread_pct`: (max - min) / median, in percent
 * (scripts/ship/verdict.ts spread). `load`: the highest one-minute load average at any sample's start, null where the
 * platform keeps none. `findings`: a hash of the workload's findings, the same for the same work done, null where the
 * workload has none. `run_id`: the CI run that made it (GITHUB_RUN_ID), null for a local run.
 */
export const PerfRecordSchema = z.object({
  schema: z.literal(SCHEMA),
  slice: SliceSchema,
  suite: z.string(),
  workload: z.string(),
  metric: z.string(),
  unit: UnitSchema,
  samples: z.array(z.number().finite()).min(1),
  median: z.number().finite(),
  spread_pct: z.number(),
  subject: SubjectSchema,
  machine: MachineSchema,
  load: z.number().nullable(),
  findings: z.string().nullable(),
  started_at: z.string(),
  run_id: z.string().nullable(),
});
export type PerfRecord = z.infer<typeof PerfRecordSchema>;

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
