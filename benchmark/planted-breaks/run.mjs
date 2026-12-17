#!/usr/bin/env node
// Planted-breaks simulator for Rerail: runs the load harness's scripted half under Claude Code
// and/or Codex registered hook forms, planting bandit-b101-assert-used (on, steer mode) breaks
// and recording each break's write time, daemon queue/worker-start/finish times, delivery event,
// and daemon reason. Runs identically on Linux and Windows 11 under Node and Git Bash (no /proc, no ps).

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { loadavg, tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { checkoutRuleReader } from "./breaks.mjs";
import {
  buildRunEnv,
  DaemonInspector,
  readDaemonAudits,
  readDaemonLogNotes,
  registerClientHooks,
  setupOfflinePacksAndRepos,
  startDaemon,
  stopDaemon,
  waitForCatalogReady,
} from "./daemon.mjs";
import { buildField, removeDirWithRetry } from "./field.mjs";
import { buildReport, formatSummaryTable } from "./report.mjs";
import { buildSessionSpecs, ClaudeHookRunner, CodexHookRunner, measureHookFloor, Session } from "./sessions.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));

const DEFAULTS = {
  repo: resolve(HERE, "..", ".."),
  client: "both",
  minutes: 20,
  sessions: 8,
  streams: 2,
  thinkMs: 15_000,
  fleetStreams: 12,
  fleetThinkMs: 8_000,
  crossShare: 0.4,
  crossWorktrees: 8,
  turnCalls: 35,
  worktrees: 190,
  files: 2500,
  dirty: 0.3,
  sideWorktrees: 12,
  otherRepos: 12,
  nested: 3,
  seed: 503,
  violationShare: 0.1,
  hookTimeoutMs: 60_000,
  drainSeconds: -1,
  seedCutoffSeconds: -1,
  localWorkers: 0,
  deadlineMs: 0,
  workDir: process.env.NF_SEAT_DISK || tmpdir(),
  out: "",
  secondWriter: false,
  secondWriterOnly: false,
  keep: false,
};

function optionValue(key, arg, val) {
  if (!(key in DEFAULTS)) throw new Error(`Unknown option: ${arg}`);
  if (val === undefined) throw new Error(`${arg} requires a value`);
  if (typeof DEFAULTS[key] === "string") return val;
  const num = Number(val);
  if (Number.isNaN(num)) throw new Error(`${arg} expects a number, got ${val}`);
  return num;
}

function parseArgs(argv) {
  const opts = { ...DEFAULTS };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--help" || arg === "-h") {
      console.log(
        "Usage: node benchmark/planted-breaks/run.mjs [--repo DIR] [--client both|claude-code|codex-cli] [--minutes N] [--sessions N] [--worktrees N] [--files N] [--side-worktrees N] [--other-repos N] [--nested N] [--think-ms N] [--fleet-streams N] [--fleet-think-ms N] [--violation-share F] [--drain-seconds N] [--seed-cutoff-seconds N] [--local-workers N] [--deadline-ms N] [--seed N] [--work-dir DIR] [--out FILE] [--second-writer] [--second-writer-only] [--keep]",
      );
      process.exit(0);
    }
    const key = arg.replace(/^--/, "").replace(/-([a-z])/g, (_, c) => c.toUpperCase());
    opts[key] = typeof DEFAULTS[key] === "boolean" ? true : optionValue(key, arg, argv[++i]);
  }
  return runOptions(opts);
}

function runOptions(opts) {
  if (opts.secondWriterOnly) opts.secondWriter = true;
  if (!["both", "claude-code", "codex-cli"].includes(opts.client)) {
    throw new Error(`--client must be both, claude-code, or codex-cli (got ${opts.client})`);
  }
  const durationS = opts.minutes * 60;
  if (opts.drainSeconds < 0) opts.drainSeconds = Math.min(180, Math.max(40, Math.round(durationS * 0.25)));
  if (opts.seedCutoffSeconds < 0) opts.seedCutoffSeconds = opts.minutes >= 10 ? 120 : Math.min(30, Math.floor(durationS * 0.15));
  return opts;
}

const options = parseArgs(process.argv.slice(2));
const REPO_ROOT = resolve(options.repo);

function gitRevision() {
  try {
    return execFileSync("git", ["rev-parse", "--short=10", "HEAD"], { cwd: REPO_ROOT, encoding: "utf8", windowsHide: true }).trim();
  } catch {
    return "unknown";
  }
}

function scaleLabel(opts) {
  return `${opts.sessions}s-${opts.worktrees}wt-${opts.minutes}m`;
}

const activeCleanups = new Set();
let signalHandled = false;
function registerCleanup(fn) {
  activeCleanups.add(fn);
  return () => activeCleanups.delete(fn);
}
for (const sig of ["SIGINT", "SIGTERM"]) {
  process.on(sig, () => {
    if (signalHandled) return;
    signalHandled = true;
    for (const fn of [...activeCleanups]) {
      try { fn(); } catch { /* best-effort cleanup */ }
    }
    process.exit(130);
  });
}

// The worker count and deadline the run sets for the daemon, each only when given.
function extraEnvOf(opts) {
  const extraEnv = {};
  if (opts.localWorkers > 0) extraEnv.RERAIL_RR_LOCAL_WORKERS = String(opts.localWorkers);
  if (opts.deadlineMs > 0) extraEnv.RERAIL_RR_DEADLINE_MS = String(opts.deadlineMs);
  return extraEnv;
}

// Stops a daemon still running, then removes the run's folder unless the run keeps it.
async function endRun({ daemon, env, runRoot, opts, kept = () => {} }) {
  if (daemon) stopDaemon({ repoRoot: REPO_ROOT, env, state: daemon.state });
  if (!opts.keep) await removeDirWithRetry(runRoot);
  else kept();
}

async function runClientHalf(client, opts, revision) {
  const log = msg => console.error(`[${client}] ${msg}`);
  const runRoot = mkdtempSync(join(opts.workDir, `pb-${client}-`));
  const fieldRoot = join(runRoot, "field");
  const profileDir = join(runRoot, "profile");
  const rerailHome = join(profileDir, ".rerail");
  mkdirSync(fieldRoot, { recursive: true });
  mkdirSync(rerailHome, { recursive: true });

  const env = buildRunEnv({ repoRoot: REPO_ROOT, profileDir, rerailHome, client, extraEnv: extraEnvOf(opts) });
  let daemon = null;
  let inspector = null;
  const unregister = registerCleanup(() => {
    inspector?.close();
    if (daemon) stopDaemon({ repoRoot: REPO_ROOT, env, state: daemon.state });
  });

  try {
    const field = await buildField({ ...opts, fieldRoot }, log);
    log("setting up offline rule packs and repositories...");
    await setupOfflinePacksAndRepos({ repoRoot: REPO_ROOT, env, repositories: field.repositories });
    log("starting daemon...");
    daemon = await startDaemon({ repoRoot: REPO_ROOT, env });
    log(`daemon pid ${daemon.state.pid} at ${daemon.state.url}`);
    await waitForCatalogReady({ state: daemon.state, repositories: field.repositories });
    log("rule catalog ready");

    inspector = await DaemonInspector.open(daemon.state.pid, daemon.inspectPort);
    const observerOk = inspector ? await inspector.installWorkerObserver() : false;
    log(`V8 inspector worker observer: ${observerOk ? "active" : "unavailable"}`);

    const settingsFile = await registerClientHooks({ repoRoot: REPO_ROOT, env, client });
    log(`hooks registered at ${settingsFile}`);

    const hooks = [];
    const writes = [];
    const breaks = [];
    const skippedBreaks = [];
    let order = 0;

    const recordHook = row => {
      if (row.s < 0) return;
      hooks.push({ ...row, order: ++order });
    };
    const runner =
      client === "codex-cli"
        ? new CodexHookRunner({ env, settingsFile, timeoutMs: opts.hookTimeoutMs, record: recordHook })
        : new ClaudeHookRunner({ env, settingsFile, timeoutMs: opts.hookTimeoutMs, record: recordHook });

    const hookFloorMs = await measureHookFloor(runner, field.home);
    log(`hook floor: ${hookFloorMs} ms`);

    const transcriptDir = join(fieldRoot, "transcripts");
    mkdirSync(transcriptDir, { recursive: true });
    const specs = buildSessionSpecs(opts, field, transcriptDir);
    const durationMs = opts.minutes * 60_000;
    const t0 = Date.now();
    const at = () => (Date.now() - t0) / 1000;
    const rules = checkoutRuleReader(() => daemon.state);
    const abort = new AbortController();
    const journal = {
      hooks: runner,
      options: { ...opts, repoRoot: REPO_ROOT },
      at,
      sleep,
      signal: abort.signal,
      ruleFor: rules.forFixture,
      recordBreak: row => breaks.push({ ...row, order: ++order }),
      recordSkippedBreak: row => skippedBreaks.push(row),
      recordWrite: row => writes.push({ ...row, order: ++order }),
    };

    const sessions = specs.map(spec => new Session(journal, spec));
    const plans = sessions.map((session, i) => session.plan(durationMs, Math.min(i * 3_000, Math.floor(durationMs * 0.15))));
    const totalStreams = specs.reduce((s, sp) => s + sp.streams, 0);
    const totalPlannedCalls = plans.reduce((s, p) => s + p.steps.filter(st => st.call).length, 0);
    log(`replaying ${sessions.length} sessions (${totalStreams} streams, ${totalPlannedCalls} planned calls) for ${opts.minutes} min + up to ${opts.drainSeconds} s drain...`);

    const workerRuns = [];
    const pollTimer = setInterval(async () => {
      if (!inspector) return;
      const batch = await inspector.drainWorkerRuns(false);
      if (batch.length) workerRuns.push(...batch);
      log(`progress t=${Math.round(at())}s hooks=${hooks.length} breaks=${breaks.length} inflight=${runner.inflight}`);
    }, 30_000);
    pollTimer.unref();

    const deadline = t0 + durationMs;
    try {
      await Promise.all(
        sessions.map((session, i) =>
          session.replay(plans[i], t0, deadline, {
            drainMs: opts.drainSeconds * 1000,
            seedCutoffMs: opts.seedCutoffSeconds * 1000,
          }),
        ),
      );
    } finally {
      clearInterval(pollTimer);
    }

    if (inspector) {
      const remaining = await inspector.drainWorkerRuns(true);
      workerRuns.push(...remaining);
      inspector.close();
      inspector = null;
    }

    // Give SQLite a brief moment to flush final audit rows before stopping daemon.
    await sleep(500);
    const audits = readDaemonAudits(rerailHome, t0 - 5_000);
    const daemonLog = readDaemonLogNotes(rerailHome);
    stopDaemon({ repoRoot: REPO_ROOT, env, state: daemon.state });
    daemon = null;

    return buildReport({
      client,
      scale: scaleLabel(opts),
      revision,
      t0Ms: t0,
      windowS: durationMs / 1000,
      hookFloorMs,
      hooks,
      writes,
      breaks,
      skippedBreaks,
      audits,
      workerRuns,
      daemonLog,
    });
  } finally {
    unregister();
    inspector?.close();
    await endRun({ daemon, env, runRoot, opts, kept: () => log(`kept temp dir: ${runRoot}`) });
  }
}

/**
 * Verifies second-writer parity: another process edits a watched Python file outside hooks,
 * and the daemon's file-local findings match a fresh full runRerailPolicies analysis.
 */
async function runSecondWriterCheck(opts) {
  const runRoot = mkdtempSync(join(opts.workDir, "pb-second-writer-"));
  const repoDir = join(runRoot, "repo");
  const profileDir = join(runRoot, "profile");
  const rerailHome = join(profileDir, ".rerail");
  mkdirSync(join(repoDir, "src"), { recursive: true });
  mkdirSync(rerailHome, { recursive: true });
  const env = buildRunEnv({ repoRoot: REPO_ROOT, profileDir, rerailHome, client: "claude-code", extraEnv: extraEnvOf(opts) });
  let daemon = null;
  const unregister = registerCleanup(() => {
    if (daemon) stopDaemon({ repoRoot: REPO_ROOT, env, state: daemon.state });
  });

  try {
    const file = join(repoDir, "src", "watched.py");
    writeFileSync(file, "def clean(x):\n    return x + 1\n");
    execFileSync("git", ["-c", "user.name=Load", "-c", "user.email=load@example.invalid", "init", "-q", "-b", "main"], { cwd: repoDir, windowsHide: true });
    execFileSync("git", ["-c", "user.name=Load", "-c", "user.email=load@example.invalid", "add", "-A"], { cwd: repoDir, windowsHide: true });
    execFileSync("git", ["-c", "user.name=Load", "-c", "user.email=load@example.invalid", "commit", "-q", "-m", "Base"], { cwd: repoDir, windowsHide: true });

    await setupOfflinePacksAndRepos({ repoRoot: REPO_ROOT, env, repositories: [{ main: repoDir, language: "python" }] });
    daemon = await startDaemon({ repoRoot: REPO_ROOT, env });
    await waitForCatalogReady({ state: daemon.state, repositories: [{ main: repoDir, language: "python" }] });
    const settingsFile = await registerClientHooks({ repoRoot: REPO_ROOT, env, client: "claude-code" });
    const runner = new ClaudeHookRunner({ env, settingsFile, timeoutMs: 30_000, record: () => {} });
    const sessionId = "22222222-load-4000-8000-000000000000";
    const base = { session_id: sessionId, transcript_path: join(runRoot, "t.jsonl"), cwd: repoDir, permission_mode: "default" };
    const meta = { projectDir: repoDir, checkout: repoDir, session: 0, at: () => 0 };

    await runner.run({ ...base, hook_event_name: "SessionStart", source: "startup" }, repoDir, meta);
    await runner.run({ ...base, hook_event_name: "UserPromptSubmit", prompt_id: "p1", prompt: "Inspect watched.py" }, repoDir, meta);

    // Edit via a separate child process completely outside Rerail hooks.
    const tWrite = Date.now();
    execFileSync(
      process.execPath,
      ["-e", "require('node:fs').writeFileSync(process.argv[1], 'def check(user):\\n    assert user.is_admin\\n    return user\\n')", file],
      { windowsHide: true },
    );

    // Send a subsequent Read + Stop so the daemon's watcher / turn-end walk sees the external edit.
    await sleep(500);
    const readTool = { prompt_id: "p1", tool_use_id: "toolu_sw1", tool_name: "Read", tool_input: { file_path: file } };
    await runner.run({ ...base, hook_event_name: "PreToolUse", ...readTool }, repoDir, meta);
    await runner.run({ ...base, hook_event_name: "PostToolUse", ...readTool, tool_response: { type: "text" } }, repoDir, meta);
    await runner.run({ ...base, hook_event_name: "Stop", prompt_id: "p1", stop_hook_active: false, last_assistant_message: "Done." }, repoDir, meta);

    // Wait up to 150 s for the daemon's B101 audit to complete on the externally edited file
    // (a fresh 1-thread file-local worker compiles the full Python pack cold on its first run).
    let daemonFindings = [];
    const deadline = Date.now() + 150_000;
    while (Date.now() < deadline) {
      const audits = readDaemonAudits(rerailHome, tWrite - 2_000).filter(
        a => a.status === "completed" && a.paths.some(p => p.endsWith("watched.py")) && a.ruleIds.includes("bandit-b101-assert-used"),
      );
      const found = audits.flatMap(a =>
        a.violations
          .filter(v => v.ruleId === "bandit-b101-assert-used")
          .map(v => {
            const line = typeof v?.span?.startLine === "number" ? v.span.startLine + 1 : (v?.span?.start?.line ?? v?.span?.line ?? v?.line);
            return `${v.ruleId}:${String(v.path).replaceAll("\\", "/")}:${line}`;
          }),
      );
      if (found.length > 0) {
        daemonFindings = [...new Set(found)].sort();
        break;
      }
      await sleep(500);
    }

    const finalAudits = readDaemonAudits(rerailHome, tWrite - 2_000)
      .filter(a => a.paths.some(p => p.endsWith("watched.py")) && a.ruleIds.includes("bandit-b101-assert-used"))
      .map(a => ({ status: a.status, wallMs: a.finishedAt !== null ? a.finishedAt - a.startedAt : null, violations: a.violations.length, failureCodes: [...new Set(a.failures.map(f => f.code))] }));

    stopDaemon({ repoRoot: REPO_ROOT, env, state: daemon.state });
    daemon = null;

    // Compare against a fresh full runRerailPolicies analysis.
    const engine = await import(pathToFileURL(join(REPO_ROOT, "dist", "engine", "index.js")).href);
    const b101Path = join(REPO_ROOT, "packs", "python", "rules", "bandit-b101-assert-used.rerail");
    const freshOutcome = await engine.runRerailPolicies({ root: repoDir, policies: [b101Path], inputFiles: ["src/watched.py"] });
    const freshFindings =
      freshOutcome.status === "completed"
        ? [...new Set(freshOutcome.findings.map(f => `bandit-b101-assert-used:${String(f.path).replaceAll("\\", "/")}:${f.line}`))].sort()
        : [];

    const equal = JSON.stringify(daemonFindings) === JSON.stringify(freshFindings) && freshFindings.length === 1;
    return { equal, daemonFindings, freshFindings, audits: finalAudits };
  } finally {
    unregister();
    await endRun({ daemon, env, runRoot, opts });
  }
}

async function measureClient(client, opts, revision) {
  const start = loadavg()[0];
  const report = await runClientHalf(client, opts, revision);
  return { ...report, hostLoad1m: { start, end: loadavg()[0] }, files: opts.files };
}

async function main(opts) {
  const revision = gitRevision();
  const clients = opts.client === "both" ? ["codex-cli", "claude-code"] : [opts.client];
  const results = [];
  if (!opts.secondWriterOnly) {
    for (const client of clients) {
      const report = await measureClient(client, opts, revision);
      console.log(formatSummaryTable(report));
      console.log("");
      results.push(report);
    }
  }
  let secondWriter = null;
  if (opts.secondWriter) {
    secondWriter = await runSecondWriterCheck(opts);
    console.log(`Second-writer parity: ${secondWriter.equal ? "PASS" : "FAIL"} (${JSON.stringify(secondWriter)})`);
  }
  saveResults(opts, revision, results, secondWriter);
}

function saveResults(opts, revision, results, secondWriter) {
  const output = { revision, generatedAt: new Date().toISOString(), results, ...(secondWriter ? { secondWriter } : {}) };
  if (opts.out) {
    mkdirSync(dirname(resolve(opts.out)), { recursive: true });
    writeFileSync(resolve(opts.out), `${JSON.stringify(output, null, 2)}\n`);
  }
  console.log(`JSON_SUMMARY=${JSON.stringify({
    revision,
    counts: results.map(r => ({
      client: r.client,
      scale: r.scale,
      files: r.files,
      hostLoad1m: r.hostLoad1m,
      revision: r.revision,
      own_answer: r.counts.own_answer,
      later: r.counts.later,
      never: r.counts.never,
      tool_p95_ms: r.toolHooks.p95,
      hook_floor_ms: r.hookFloorMs,
      local_expiries: r.audits.localExpiries,
    })),
    ...(secondWriter ? { secondWriter } : {}),
  })}`);
}

main(options).catch(error => {
  console.error(error instanceof Error ? error.stack ?? error.message : String(error));
  process.exit(1);
});
