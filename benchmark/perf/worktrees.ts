#!/usr/bin/env node
// The daemon's performance (the daemon slice): one daemon process serving many worktrees and concurrent Claude Code
// sessions. Appends rerail-perf/v1 records (record.ts) to <out>/records.jsonl across two suites (`--suites`):
//
//   worktrees  worktree-count scaling on the nine-file CPython fixture with the Python pack, per worktree count N
//              under workload n<N>-k<K> (K = max(--sessions, N)): quiet drain up to 15 minutes before SessionEnd.
//   realistic  real-size multi-repository concurrency (scripts/ship/corpora.json: `rerail-repository` with
//              complexity/javascript/typescript packs, and `rerail-native` with the rust pack), short-lived subagent
//              sessions (`Math.floor(count / 2)` per repository) that close and remove their worktrees mid-queue,
//              rapid back-to-back edits to the same file (inducing `asWritten` races when checks queue), and both
//              quiet (`multi-repo-k<K>`) and CPU-loaded (`multi-repo-k<K>-loaded`) workloads (realistic.ts).
//
//   attach-p50, -p95, -max     per worktree: from its first SessionStart to the first clean completed check of any of
//                              its edits (or that edit's PostToolUse answer, if later): its rules opened and ran
//   verdict-p50, -p95          per edit: from its PostToolUse to its verdict, the later of its edit check's finish and
//                              the PostToolUse answer (scripts/ship/waits.ts editVerdicts)
//   verdicts-missing           edits with no clean completed check (unfinished, failed, interrupted, or completed with
//                              a budget/wait/over-budget coverage gap), or whose PostToolUse failed
//   verdicts-coverage-gap      edits whose check completed with a budget, queue-wait, or over-budget coverage gap
//                              (decision 0781; `status = "completed"` with `budget-exceeded` failures)
//   verdicts-interrupted       edits whose check was interrupted (e.g., session closed or worktree removed mid-queue)
//   verdicts-over-hook-budget  edits that missed `HOOK_EDIT_CHECK_MS` (1,000 ms), including any missing verdict
//   hook-wall-p95              every hook process's own wall time
//   rss-idle, -steady, -peak, -after-close, -per-worktree
//                              resident memory (MB) of the daemon and every child process below it
//   healthz-p95                authenticated /healthz latency while sessions run
//   store-bytes                the store (rerail.sqlite) and its WAL after the run
//
//   node --import tsx benchmark/perf/worktrees.ts --out <dir> [--suites worktrees,realistic]
//       [--worktrees 1,10,50] [--sessions 4] [--edits 20] [--repeats 3] [--hooks-at-once 16]
//       [--realistic-sessions 12] [--realistic-edits 8] [--realistic-corpus rerail-repository]
//       [--realistic-rust-corpus rerail-native] [--load-workers N] [--drain-ms 30000] [--keep]
//
// Runs the daemon from dist/ when dist/cli/daemon-entry.js is newer than every file under src/, else from sources
// through tsx; the hook always runs built (npm run build:ts && npm run build:claude). The exit status is 1 when any
// suite or worktree count failed; the records of the others are still written.

import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { loadavg } from "node:os";
import { dirname, join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { zstdDecompressSync } from "node:zlib";

import { openPlatform } from "../../scripts/ship/platform.js";
import { DEV_CLOSE_UNUSED_RUNTIMES_PATH } from "../../src/daemon/index.js";
import { DAEMON_ACCESS_HEADER } from "../../src/runtime/index.js";
import {
  awaitChecks,
  chooseLaunch,
  type Daemon,
  every,
  git,
  health,
  HEALTH_EVERY_MS,
  hook,
  type HookContext,
  inheritedEnv,
  killAllChildren,
  type Launch,
  percentile,
  quiet,
  ROOT,
  round,
  RSS_EVERY_MS,
  rssMb,
  type Session,
  settledRss,
  setUpRepositories,
  Slots,
  startDaemon,
  stopDaemon,
  storeBytes,
  UNITS,
} from "./daemon-harness.js";
import { DEFAULT_REALISTIC_DRAIN_MS, defaultLoadWorkers, REALISTIC_SUITE, runRealisticSuite } from "./realistic.js";
import { appendRecords, type Context, findingsHash, machineOf, type PerfRecord, record, refSubject } from "./record.js";
import { editChecks, findingLines, firstCoverageGapMessage, verdicts } from "./verdicts.js";

const FIXTURE = join(ROOT, "native/src/code_rule_dsl/facts/vtab/golden/corpus.json.zst");
const SUITE = "worktrees";
const PACK = "python";
const SUITES = [SUITE, REALISTIC_SUITE] as const;
type Suite = (typeof SUITES)[number];

/**
 * How long every edit's check is waited for once the sessions stopped in the `worktrees` suite; one unfinished then
 * never arrives (SessionEnd interrupts it). Cold checks of many worktrees at once take minutes.
 */
const CHECKS_TIMEOUT_MS = 900_000;

interface Options {
  out: string;
  suites: Suite[];
  worktrees: number[];
  sessions: number;
  edits: number;
  repeats: number;
  keep: boolean;
  hooksAtOnce: number;
  realisticSessions: number;
  realisticEdits: number;
  realisticCorpus: string;
  realisticRustCorpus: string;
  loadWorkers: number;
  drainMs: number;
}

function options(): Options {
  const { values } = parseArgs({
    options: {
      out: { type: "string" },
      suites: { type: "string", default: SUITES.join(",") },
      worktrees: { type: "string", default: "1,10,50" },
      sessions: { type: "string", default: "4" },
      edits: { type: "string", default: "20" },
      repeats: { type: "string", default: "3" },
      "hooks-at-once": { type: "string", default: "16" },
      "realistic-sessions": { type: "string", default: "12" },
      "realistic-edits": { type: "string", default: "8" },
      "realistic-corpus": { type: "string", default: "rerail-repository" },
      "realistic-rust-corpus": { type: "string", default: "rerail-native" },
      "load-workers": { type: "string" },
      "drain-ms": { type: "string", default: String(DEFAULT_REALISTIC_DRAIN_MS) },
      keep: { type: "boolean", default: false },
    },
  });
  if (values.out === undefined) throw new Error("--out is required");
  const suites = values.suites.split(",").map((s) => s.trim());
  for (const suite of suites) {
    if (!(SUITES as readonly string[]).includes(suite)) throw new Error(`--suites: no suite ${suite} (${SUITES.join(", ")})`);
  }
  const count = (name: string, text: string, min = 1): number => {
    const n = Number(text);
    if (!Number.isInteger(n) || n < min) throw new Error(`--${name} ${text}: a whole number of at least ${min}`);
    return n;
  };
  return {
    out: resolve(values.out),
    suites: suites as Suite[],
    worktrees: values.worktrees.split(",").map((n) => count("worktrees", n.trim())),
    sessions: count("sessions", values.sessions),
    edits: count("edits", values.edits),
    repeats: count("repeats", values.repeats),
    hooksAtOnce: count("hooks-at-once", values["hooks-at-once"]),
    realisticSessions: count("realistic-sessions", values["realistic-sessions"]),
    realisticEdits: count("realistic-edits", values["realistic-edits"]),
    realisticCorpus: values["realistic-corpus"],
    realisticRustCorpus: values["realistic-rust-corpus"],
    loadWorkers: values["load-workers"] === undefined ? defaultLoadWorkers() : count("load-workers", values["load-workers"], 0),
    drainMs: count("drain-ms", values["drain-ms"], 0),
    keep: values.keep,
  };
}

// ---------------------------------------------------------------- worktrees suite

/** The nine-file CPython fixture, written out under `dir`. */
function writeFixture(dir: string): void {
  const files = JSON.parse(zstdDecompressSync(readFileSync(FIXTURE)).toString("utf8")) as [string, string][];
  for (const [path, source] of files) {
    mkdirSync(dirname(join(dir, path)), { recursive: true });
    writeFileSync(join(dir, path), source);
  }
}

/** The repository's main checkout and its `n` linked worktrees, each on its own branch, all sharing one object store. */
function makeRepository(root: string, n: number, env: Record<string, string>): { main: string; worktrees: string[] } {
  const main = join(root, "repo");
  writeFixture(main);
  git(main, env, "init", "-q", "-b", "main");
  git(main, env, "add", "-A");
  git(main, env, "commit", "-qm", "base");
  const worktrees: string[] = [];
  for (let w = 0; w < n; w += 1) {
    const path = join(root, "wt", `w${w}`);
    git(main, env, "worktree", "add", "-q", "-b", `w${w}`, path);
    worktrees.push(path);
  }
  return { main, worktrees };
}

/** The session's i-th edit: a Write of a new file at even i, an Edit appending to that file at odd i; every third one an eval(). */
function editOf(session: Session, i: number): { tool: string; path: string; before: string | null; after: string; input: Record<string, unknown> } {
  const write = i % 2 === 0;
  const file = `perf/s${session.index}/m${write ? i : i - 1}.py`;
  const body =
    i % 3 === 0
      ? `\n\ndef run_${i}(text: str) -> object:\n    return eval(text)\n`
      : `\n\ndef add_${i}(value: int) -> int:\n    return value + ${i}\n`;
  if (write) {
    const after = `"""Session ${session.index}'s module ${i}."""${body}`;
    return { tool: "Write", path: file, before: null, after, input: { file_path: join(session.worktree, file), content: after } };
  }
  const before = readFileSync(join(session.worktree, file), "utf8");
  const last = before.trimEnd().split("\n").at(-1)!;
  return {
    tool: "Edit",
    path: file,
    before,
    after: `${before.trimEnd()}${body}`,
    input: { file_path: join(session.worktree, file), old_string: last, new_string: `${last}${body.trimEnd()}`, replace_all: false },
  };
}

/** SessionStart, a prompt, the edits and Stop, in order, then `stopped`; once `ending` settles, SessionEnd. */
async function replay(session: Session, edits: number, context: HookContext, stopped: () => void, ending: Promise<void>): Promise<void> {
  await hook(session, context, { hook_event_name: "SessionStart", source: "startup", model: "claude-sonnet-4-5" });
  await hook(session, context, { hook_event_name: "UserPromptSubmit", prompt_id: "prompt-1", prompt: "Write the session's modules." });
  for (let i = 0; i < edits; i += 1) {
    const e = editOf(session, i);
    const tool = { tool_name: e.tool, tool_use_id: `toolu_perf_s${session.index}_${i}`, tool_input: e.input };
    const pre = await hook(session, context, { hook_event_name: "PreToolUse", ...tool });
    const absolute = join(session.worktree, e.path);
    mkdirSync(dirname(absolute), { recursive: true });
    writeFileSync(absolute, e.after);
    const response =
      e.before === null
        ? { type: "create", filePath: absolute, content: e.after, structuredPatch: [], originalFile: null }
        : {
            filePath: absolute,
            oldString: e.input.old_string,
            newString: e.input.new_string,
            originalFile: e.before,
            structuredPatch: [],
            userModified: false,
            replaceAll: false,
          };
    const post = await hook(session, context, { hook_event_name: "PostToolUse", ...tool, tool_response: response });
    session.edits.push({
      worktree: session.worktree,
      path: e.path,
      preStart: pre.start,
      postStart: post.start,
      postEnd: post.end,
      postMs: post.ms,
      postOk: post.status === 0,
    });
  }
  await hook(session, context, { hook_event_name: "Stop", prompt_id: "prompt-1", stop_hook_active: false, last_assistant_message: "Done." });
  stopped();
  await ending;
  await hook(session, context, { hook_event_name: "SessionEnd", reason: "other" });
}

/** One repetition's measurements, metric to value. */
type Measured = Partial<Record<string, number>>;

interface Repetition {
  measured: Measured;
  findings: string;
  /** What `findings` hashes, sorted: one (rule, path, line) per line. */
  findingLines: string[];
  load: number | null;
  /** Why the repetition fails, when it does; its measurements are still kept. */
  failures: string[];
}

/** Whatever a repetition leaves running or on disk, undone on any exit. */
const cleanups = new Set<() => Promise<void>>();

async function repetition(o: Options, launch: Launch, n: number): Promise<Repetition> {
  const load = process.platform === "win32" ? null : loadavg()[0]!;
  // A short root: the daemon's socket lives under it, and a Unix socket path is at most 104 bytes on macOS.
  const root = realpathSync(mkdtempSync(join(process.platform === "win32" ? (process.env.TEMP ?? "C:\\Temp") : "/tmp", "rpw-")));
  let daemon: Daemon | undefined;
  const samplers: { stop: () => Promise<void> }[] = [];
  const cleanup = async (): Promise<void> => {
    await Promise.all(samplers.map((sampler) => sampler.stop()));
    if (daemon !== undefined) await stopDaemon(daemon);
    if (o.keep) console.log(`  kept ${root}`);
    else rmSync(root, { recursive: true, force: true, maxRetries: 3 });
  };
  cleanups.add(cleanup);
  try {
    const home = join(root, "home");
    const rerailHome = join(root, "rerail");
    for (const dir of [home, rerailHome, join(root, "t"), join(root, "transcripts"), join(root, "store")]) mkdirSync(dir, { recursive: true });
    writeFileSync(join(home, ".gitconfig"), "[user]\n\tname = Rerail perf\n\temail = perf@rerail.invalid\n");
    const env: Record<string, string> = {
      ...inheritedEnv(),
      HOME: home,
      TMPDIR: join(root, "t"),
      BROWSER: "none",
      GIT_CONFIG_NOSYSTEM: "1",
      GIT_CONFIG_GLOBAL: join(home, ".gitconfig"),
      RERAIL_HOME: rerailHome,
      RERAIL_AUTOSTART: "0",
      RERAIL_DEVICE_SECRET_STORE: "file",
      RERAIL_MODIFY_PATH: "0",
      RERAIL_UPDATE_CHECK: "0",
      RERAIL_CONTENT_STORE_PATH: join(root, "store", "content.sqlite"),
    };
    const { main, worktrees } = makeRepository(root, n, env);
    await setUpRepositories(launch, env, [{ main, packs: [PACK] }]);
    const databasePath = join(rerailHome, "rerail.sqlite");

    daemon = await startDaemon(launch, env, root, rerailHome, main);
    const d = daemon;
    const failures: string[] = [];
    const rss: number[] = [];
    const rssSampler = every(RSS_EVERY_MS, async () => {
      const mb = await rssMb(d.pid);
      if (mb !== null) rss.push(mb);
    });
    samplers.push(rssSampler);
    const idle = await settledRss(d.pid);
    rss.push(idle);

    const context: HookContext = { env: { ...env, RERAIL_ENGINE_SOCKET: d.kernelSocketPath }, root, slots: new Slots(o.hooksAtOnce) };
    // Every worktree gets a session: the daemon watches and indexes only the worktrees live sessions registered.
    const sessions: Session[] = Array.from({ length: Math.max(o.sessions, n) }, (_, k) => ({
      index: k,
      id: crypto.randomUUID(),
      worktree: worktrees[k % n]!,
      hooks: [],
      edits: [],
    }));
    const since = Date.now();
    const healthMs: number[] = [];
    const pids = new Set<number>();
    const healthSampler = every(HEALTH_EVERY_MS, async () => {
      try {
        const answer = await health(d);
        healthMs.push(answer.ms);
        pids.add(answer.pid);
      } catch (error) {
        failures.push(`/healthz: ${error instanceof Error ? error.message : String(error)}`);
      }
    });
    samplers.push(healthSampler);
    const { promise: ending, resolve: end } = Promise.withResolvers<void>();
    const stops = sessions.map(() => Promise.withResolvers<void>());
    // A failed session counts as stopped, so the run goes on to report it.
    const replays = Promise.allSettled(sessions.map((s, k) => replay(s, o.edits, context, stops[k]!.resolve, ending).finally(stops[k]!.resolve)));
    // Every session at its Stop before the store is read; SessionEnd waits for `ending`.
    await Promise.all(stops.map((stop) => stop.promise));
    await healthSampler.stop();
    const edits = sessions.flatMap((s) => s.edits);
    await awaitChecks(databasePath, edits, since, CHECKS_TIMEOUT_MS);
    const drained = Date.now();
    const steady = await settledRss(d.pid);
    end();
    const replayed = await replays;
    for (const outcome of replayed) {
      if (outcome.status === "rejected") {
        failures.push(`a session failed: ${outcome.reason instanceof Error ? outcome.reason.message : String(outcome.reason)}`);
      }
    }
    await quiet(databasePath);
    const closed = await fetch(`${d.origin}${DEV_CLOSE_UNUSED_RUNTIMES_PATH}`, {
      method: "POST",
      headers: { [DAEMON_ACCESS_HEADER]: d.accessToken },
    });
    if (!closed.ok) throw new Error(`${DEV_CLOSE_UNUSED_RUNTIMES_PATH} answered ${closed.status}: this daemon does not serve it`);
    // Every session ended, so none should hold a runtime: one still open is memory rss-after-close would not show freed.
    const { openRuntimes } = (await closed.json()) as { openRuntimes: number };
    if (openRuntimes !== 0) failures.push(`${openRuntimes} runtimes still open once every session ended and unused ones were closed`);
    const afterClose = await settledRss(d.pid);
    await rssSampler.stop();
    pids.add((await health(d)).pid);
    if (d.exited !== null || pids.size !== 1 || !pids.has(d.pid)) {
      failures.push(
        `the daemon's process changed mid-run (started as ${d.pid}; /healthz named ${[...pids].join(", ")}${d.exited === null ? "" : `; it exited: ${d.exited}`}): see daemon.log for its memory ceiling`,
      );
    }

    const checks = editChecks(databasePath, since);
    const v = verdicts(edits, checks, drained);
    if (v.coverageGap > 0) {
      const gap = firstCoverageGapMessage(checks);
      failures.push(`${v.coverageGap} of ${edits.length} edits ended with a coverage gap${gap === undefined ? "" : ` (${gap})`}`);
    }
    if (v.missing > 0) failures.push(`${v.missing} of ${edits.length} edits have no clean verdict`);
    const failedHooks = sessions.flatMap((s) =>
      s.hooks.filter((h) => h.status !== 0).map((h) => `${h.event} exited ${h.status}: ${h.stderr.trim().split("\n").at(-1) ?? ""}`),
    );
    if (failedHooks.length > 0) failures.push(`${failedHooks.length} hooks failed, first: ${failedHooks[0]}`);

    const attach: number[] = [];
    for (const worktree of new Set(sessions.map((s) => s.worktree))) {
      const own = sessions.filter((s) => s.worktree === worktree);
      const firstStart = Math.min(...own.map((s) => s.hooks.find((h) => h.event === "SessionStart")!.start));
      const checkedAt = edits.flatMap((e, i) => {
        const at = v.checked[i];
        return e.worktree === worktree && at != null ? [at] : [];
      });
      if (checkedAt.length > 0) attach.push(Math.min(...checkedAt) - firstStart);
    }
    if (attach.length === 0) failures.push("no worktree's edits got a clean completed check");
    const hookMs = sessions.flatMap((s) => s.hooks.map((h) => h.ms));
    const measured: Measured = {
      ...(attach.length > 0
        ? {
            "attach-p50": round(percentile(attach, 50)),
            "attach-p95": round(percentile(attach, 95)),
            "attach-max": round(Math.max(...attach)),
          }
        : {}),
      "verdict-p50": round(percentile(v.ms, 50)),
      "verdict-p95": round(percentile(v.ms, 95)),
      "verdicts-missing": v.missing,
      "verdicts-coverage-gap": v.coverageGap,
      "verdicts-interrupted": v.interrupted,
      "verdicts-over-hook-budget": v.overHookBudget,
      "hook-wall-p95": round(percentile(hookMs, 95)),
      "rss-idle": round(idle),
      "rss-steady": round(steady),
      "rss-peak": round(Math.max(...rss)),
      "rss-after-close": round(afterClose),
      "rss-per-worktree": round((steady - idle) / n, 2),
      "healthz-p95": round(percentile(healthMs, 95), 2),
      "store-bytes": storeBytes(rerailHome),
    };
    console.log(
      `  n=${n} k=${sessions.length}: ${edits.length} edits, ${v.unmatched} unmatched, ${v.missing} missing (${v.coverageGap} coverage-gap, ${v.interrupted} interrupted), ${v.overHookBudget} over-hook-budget; ${hookMs.length} hooks; ${healthMs.length} /healthz samples; ${rss.length} RSS samples`,
    );
    const found = findingLines(checks, worktrees, sessions.length);
    if (found.differs !== null) failures.push(found.differs);
    const lines = found.lines.sort();
    return { measured, findings: findingsHash(lines), findingLines: lines, load, failures };
  } finally {
    cleanups.delete(cleanup);
    await cleanup();
  }
}

// ---------------------------------------------------------------- main

/** The N worktrees' records over every repetition that measured, kept by `keep` even when one failed; why it failed. */
async function worktreeCount(
  o: Options,
  launch: Launch,
  context: Context,
  n: number,
  keep: (records: PerfRecord[]) => void,
): Promise<string[]> {
  const workload = `n${n}-k${Math.max(o.sessions, n)}`;
  const runs: Repetition[] = [];
  const failures: string[] = [];
  try {
    for (let rep = 0; rep < o.repeats; rep += 1) {
      const started = Date.now();
      const r = await repetition(o, launch, n);
      runs.push(r);
      failures.push(...r.failures.map((f) => `repetition ${rep}: ${f}`));
      // The listing a hash stands for, so a change of findings can be read.
      mkdirSync(join(o.out, "findings"), { recursive: true });
      writeFileSync(join(o.out, "findings", `${workload}-r${rep}.tsv`), r.findingLines.map((line) => `${line}\n`).join(""));
      console.log(`  ${workload} repetition ${rep}: ${Math.round((Date.now() - started) / 1000)} s, findings ${r.findings.slice(0, 12)} (${r.findingLines.length})`);
    }
  } catch (error) {
    failures.push(error instanceof Error ? error.message : String(error));
  }
  const hashes = new Set(runs.map((r) => r.findings));
  if (hashes.size > 1) failures.push(`the findings differ between repetitions (${[...hashes].map((h) => h.slice(0, 12)).join(", ")})`);
  if (runs.length > 0) {
    const loads = runs.flatMap((r) => (r.load === null ? [] : [r.load]));
    const fields = {
      suite: SUITE,
      workload,
      load: loads.length === 0 ? null : round(Math.max(...loads), 2),
      findings: hashes.size === 1 ? [...hashes][0]! : null,
    };
    const records: PerfRecord[] = [];
    for (const [metric, unit] of Object.entries(UNITS)) {
      const samples = runs.flatMap((r) => (r.measured[metric] === undefined ? [] : [r.measured[metric]!]));
      if (samples.length > 0) records.push(record(context, { ...fields, metric, unit, samples }));
    }
    keep(records);
  }
  return failures;
}

async function main(): Promise<void> {
  const platform = openPlatform(join(process.env.TMPDIR ?? "/tmp", "rerail-perf-platform"));
  const o = options();
  const { launch, notes } = chooseLaunch();
  for (const note of notes) console.log(note);
  mkdirSync(o.out, { recursive: true });
  const context: Context = {
    slice: "daemon",
    subject: refSubject(ROOT),
    machine: machineOf(platform.machine()),
    started_at: new Date().toISOString(),
    run_id: process.env.GITHUB_RUN_ID ?? null,
  };
  const recordsPath = join(o.out, "records.jsonl");
  rmSync(recordsPath, { force: true });
  const keep = (records: PerfRecord[]): void => appendRecords(recordsPath, records);
  // Every daemon and CPU burner is killed synchronously first, on a signal, an uncaught error or any exit: a step
  // timeout may follow its SIGTERM with SIGKILL before an awaited stop ends, and a daemon left running would weigh on
  // every later run.
  process.on("exit", killAllChildren);
  const interrupted = (signal: NodeJS.Signals): void => {
    killAllChildren();
    void Promise.allSettled([...cleanups].map((cleanup) => cleanup())).then(() => process.exit(signal === "SIGINT" ? 130 : 143));
  };
  process.once("SIGINT", interrupted);
  process.once("SIGTERM", interrupted);
  process.once("uncaughtException", (error) => {
    killAllChildren();
    console.error(error);
    process.exit(1);
  });

  const failed: string[] = [];

  if (o.suites.includes(SUITE)) {
    const findings = new Map<number, string | null>();
    for (const n of o.worktrees) {
      const started = Date.now();
      console.log(`perf ${SUITE} n${n}-k${Math.max(o.sessions, n)}:`);
      const failures = await worktreeCount(o, launch, context, n, (records) => {
        findings.set(n, records[0]?.findings ?? null);
        keep(records);
      });
      if (failures.length > 0) {
        failed.push(`n${n}`);
        for (const failure of failures) console.error(`perf ${SUITE} n${n} failed: ${failure}`);
      } else console.log(`perf ${SUITE} n${n}: ${Math.round((Date.now() - started) / 1000)} s`);
    }
    // The sessions' files and edits do not depend on N, so neither do their findings.
    const across = new Set([...findings.values()].filter((hash) => hash !== null));
    if (across.size > 1) {
      failed.push("findings");
      console.error(`perf ${SUITE} failed: the findings differ between worktree counts`);
    }
  }

  if (o.suites.includes(REALISTIC_SUITE)) {
    const failures = await runRealisticSuite(
      {
        out: o.out,
        sessions: o.realisticSessions,
        edits: o.realisticEdits,
        repeats: o.repeats,
        hooksAtOnce: o.hooksAtOnce,
        keep: o.keep,
        tsCorpus: o.realisticCorpus,
        rustCorpus: o.realisticRustCorpus,
        loadWorkers: o.loadWorkers,
        drainMs: o.drainMs,
      },
      launch,
      context,
      cleanups,
      keep,
    );
    if (failures.length > 0) failed.push(REALISTIC_SUITE);
  }

  console.log(`perf: ${recordsPath}${failed.length === 0 ? "" : `; failed: ${failed.join(", ")}`}`);
  if (failed.length > 0) process.exitCode = 1;
}

await main();
