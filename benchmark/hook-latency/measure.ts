#!/usr/bin/env node
// Measures per-hook-kind latency breakdown on a fresh Rerail daemon serving a ~2,000-file repository with 20 linked
// worktrees, for 1 session and then 4 concurrent sessions at a turn every few seconds.
//
// Usage:
//   node --import tsx benchmark/hook-latency/measure.ts [--out <dir>] [--turns-1 12] [--turns-4 10]
//       [--turn-gap-ms 2500] [--files 2000] [--worktrees 20] [--single-session] [--skip-uninstrumented] [--keep]

import { type ChildProcess, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { once } from "node:events";
import {
  closeSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  openSync,
  readFileSync,
  realpathSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { availableParallelism, cpus, loadavg, platform, release, tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { parseArgs } from "node:util";

import { readHookFailures } from "../../src/engine/index.js";
import { DAEMON_ACCESS_HEADER } from "../../src/runtime/index.js";
import {
  chooseLaunch,
  type Daemon,
  DAEMON_START_TIMEOUT_MS,
  git,
  HEALTH_EVERY_MS,
  HOOK,
  HOOK_TIMEOUT_MS,
  inheritedEnv,
  killAllChildren,
  type Launch,
  liveDaemons,
  percentile,
  ROOT,
  round,
  setUpRepositories,
  stopDaemon,
} from "../perf/daemon-harness.js";
import { query } from "../perf/verdicts.js";

// --import takes ESM specifiers, not paths with drive letters.
const HOOK_PROBE = new URL("./hook-probe.mjs", import.meta.url).href;
const DAEMON_PROBE = new URL("./daemon-probe.mjs", import.meta.url).href;

const PACKS = ["complexity", "javascript", "typescript"];

const HOOK_KINDS = [
  "UserPromptSubmit",
  "PreToolUse:Read",
  "PostToolUse:Read",
  "PreToolUse:Edit",
  "PostToolUse:Edit",
  "PreToolUse:Write",
  "PostToolUse:Write",
  "PreToolUse:Bash",
  "PostToolUse:Bash",
  "Stop",
] as const;
type HookKind = (typeof HOOK_KINDS)[number];

interface Options {
  out: string;
  turns1: number;
  turns4: number;
  turnGapMs: number;
  files: number;
  worktrees: number;
  singleSession: boolean;
  skipUninstrumented: boolean;
  keep: boolean;
}

function parseOptions(): Options {
  const { values } = parseArgs({
    options: {
      out: { type: "string" },
      "turns-1": { type: "string", default: "12" },
      "turns-4": { type: "string", default: "10" },
      "turn-gap-ms": { type: "string", default: "2500" },
      files: { type: "string", default: "2000" },
      worktrees: { type: "string", default: "20" },
      "single-session": { type: "boolean", default: false },
      "skip-uninstrumented": { type: "boolean", default: false },
      keep: { type: "boolean", default: false },
    },
  });
  const num = (name: string, raw: string) => {
    const n = Number(raw);
    if (!Number.isInteger(n) || n < 1) throw new Error(`--${name} must be a positive integer, got ${raw}`);
    return n;
  };
  return {
    out: values.out ? resolve(values.out) : mkdtempSync(join(tmpdir(), "rerail-hook-latency-")),
    turns1: num("turns-1", values["turns-1"]),
    turns4: num("turns-4", values["turns-4"]),
    turnGapMs: num("turn-gap-ms", values["turn-gap-ms"]),
    files: num("files", values.files),
    worktrees: num("worktrees", values.worktrees),
    singleSession: values["single-session"],
    skipUninstrumented: values["skip-uninstrumented"],
    keep: values.keep,
  };
}

/**
 * Returns a model directory the native ConversationEngine can load. In checkouts with Git LFS pulled, that is
 * `model/`; in offline containers where `model/model.safetensors` is an LFS pointer, builds a valid same-shape
 * (29528 x 256 int8) safetensors artifact beside `model/tokenizer.json` and `model/config.json` with a matching
 * `manifest.json` so the real native engine runs unmodified.
 */
function ensureModelDir(outDir: string): string {
  const repoModel = join(ROOT, "model");
  const weights = join(repoModel, "model.safetensors");
  if (existsSync(weights) && statSync(weights).size > 1024) return repoModel;
  const synthDir = join(outDir, "synthetic-model");
  if (existsSync(join(synthDir, "manifest.json"))) return synthDir;
  mkdirSync(synthDir, { recursive: true });
  const cfgBuf = readFileSync(join(repoModel, "config.json"));
  const tokBuf = readFileSync(join(repoModel, "tokenizer.json"));
  const tok = JSON.parse(tokBuf.toString("utf8")) as { model: { vocab: Record<string, number> } };
  const rows = Object.keys(tok.model.vocab).length;
  const cols = 256;
  const data = Buffer.alloc(rows * cols, 1);
  const header = Buffer.from(JSON.stringify({ embeddings: { dtype: "I8", shape: [rows, cols], data_offsets: [0, data.length] } }));
  const lenBuf = Buffer.alloc(8);
  lenBuf.writeBigUInt64LE(BigInt(header.length));
  const stBuf = Buffer.concat([lenBuf, header, data]);
  writeFileSync(join(synthDir, "config.json"), cfgBuf);
  writeFileSync(join(synthDir, "tokenizer.json"), tokBuf);
  writeFileSync(join(synthDir, "model.safetensors"), stBuf);
  const sha = (buf: Buffer) => createHash("sha256").update(buf).digest("hex");
  const manifest = {
    formatVersion: 1,
    modelId: "bench/synthetic-potion-base-8M",
    revision: "synthetic",
    dimensions: cols,
    files: {
      "config.json": { sha256: sha(cfgBuf) },
      "tokenizer.json": { sha256: sha(tokBuf) },
      "model.safetensors": { sha256: sha(stBuf) },
    },
  };
  writeFileSync(join(synthDir, "manifest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
  return synthDir;
}

// ---------------------------------------------------------------- repository generation

function makeTsModule(dirIdx: number, fileIdx: number): string {
  const fnName = `compute_${dirIdx}_${fileIdx}`;
  return [
    `export interface Record_${dirIdx}_${fileIdx} {`,
    `  readonly id: string;`,
    `  readonly count: number;`,
    `  readonly tags: readonly string[];`,
    `}`,
    ``,
    `export function ${fnName}(items: readonly Record_${dirIdx}_${fileIdx}[]): number {`,
    `  let total = 0;`,
    `  for (const item of items) {`,
    `    if (item.count > 0 && item.tags.length > 0) {`,
    `      total += item.count * item.tags.length;`,
    `    }`,
    `  }`,
    `  return total;`,
    `}`,
    ``,
    `export function summarize_${dirIdx}_${fileIdx}(items: readonly Record_${dirIdx}_${fileIdx}[]): string {`,
    `  const sum = ${fnName}(items);`,
    `  return \`domain-${dirIdx}/file-${fileIdx}: \${items.length} items, sum=\${sum}\`;`,
    `}`,
    ``,
  ].join("\n");
}

function makeRepository(root: string, targetFiles: number, worktreeCount: number, env: Record<string, string>): { main: string; worktrees: string[]; trackedFiles: number } {
  const main = join(root, "repo");
  mkdirSync(main, { recursive: true });
  writeFileSync(
    join(main, ".gitignore"),
    ["dist/", "node_modules/", ".cache/", "*.log", "coverage/", "tmp/", ""].join("\n"),
  );
  writeFileSync(
    join(main, "package.json"),
    `${JSON.stringify({ name: "bench-repo", version: "1.0.0", type: "module" }, null, 2)}\n`,
  );
  writeFileSync(
    join(main, "tsconfig.json"),
    `${JSON.stringify({ compilerOptions: { target: "ES2022", module: "NodeNext", strict: true } }, null, 2)}\n`,
  );

  let created = 3;
  const domains = 40;
  const tsTarget = Math.max(domains, Math.floor((targetFiles - 3) * 0.9));
  const perDomain = Math.ceil(tsTarget / domains);
  for (let d = 0; d < domains && created < targetFiles - 100; d += 1) {
    const dir = join(main, "src", `domain-${String(d).padStart(2, "0")}`);
    mkdirSync(dir, { recursive: true });
    for (let f = 0; f < perDomain && created < targetFiles - 100; f += 1) {
      writeFileSync(join(dir, `module-${String(f).padStart(2, "0")}.ts`), makeTsModule(d, f));
      created += 1;
    }
  }
  const docsDir = join(main, "docs");
  mkdirSync(docsDir, { recursive: true });
  let docIdx = 0;
  while (created < targetFiles) {
    writeFileSync(join(docsDir, `note-${String(docIdx).padStart(3, "0")}.md`), `# Note ${docIdx}\n\nRepository benchmark file ${docIdx}.\n`);
    docIdx += 1;
    created += 1;
  }

  git(main, env, "init", "-q", "-b", "main");
  git(main, env, "config", "user.email", "bench@example.test");
  git(main, env, "config", "user.name", "Bench");
  git(main, env, "add", "-A");
  git(main, env, "commit", "-qm", "initial corpus");

  const worktrees: string[] = [];
  for (let w = 0; w < worktreeCount; w += 1) {
    const wt = join(root, "wt", `w${String(w).padStart(2, "0")}`);
    git(main, env, "worktree", "add", "-q", "-b", `wt-${w}`, wt);
    // Add realistic ignored files in each worktree (dist/ and node_modules/) so .gitignore filtering is exercised.
    const distDir = join(wt, "dist");
    const nmDir = join(wt, "node_modules", "fake-pkg");
    mkdirSync(distDir, { recursive: true });
    mkdirSync(nmDir, { recursive: true });
    for (let j = 0; j < 20; j += 1) {
      writeFileSync(join(distDir, `bundle-${j}.js`), `export const n = ${j};\n`);
      writeFileSync(join(nmDir, `dep-${j}.js`), `module.exports = ${j};\n`);
    }
    worktrees.push(realpathSync(wt));
  }

  return { main: realpathSync(main), worktrees, trackedFiles: created };
}

// ---------------------------------------------------------------- instrumented daemon

interface DaemonTraceRecord {
  method: string;
  path: string;
  url: string;
  reqInAt: number;
  bodyEndAt: number | null;
  resFinishAt: number | null;
  status: number | null;
  eventId: string | null;
  eventKind: string | null;
  toolName: string | null;
  lanes: Array<{ laneKey: string; queuedAt: number; enterAt: number | null; doneAt: number | null }>;
}

interface DaemonSummary {
  counters: {
    lstatCalls: number;
    opendirCalls: number;
    spawnSyncCalls: number;
    spawnCalls: number;
    execFileCalls: number;
    worktreeReads: number;
    worktreeFirstReads: number;
    worktreeChangedReads: number;
    worktreeTakeTurns: number;
    worktreeTakeWorktrees: number;
  };
  eventLoopDelayMs: {
    min: number;
    mean: number;
    p50: number;
    p95: number;
    p99: number;
    max: number;
  };
}

async function startInstrumentedDaemon(
  launch: Launch,
  env: Record<string, string>,
  runDir: string,
  rerailHome: string,
  cwd: string,
  daemonTraceFile: string,
  cpuProfileFile: string,
  daemonSummaryFile: string,
): Promise<Daemon> {
  const stateFile = join(rerailHome, "daemon.json");
  const logPath = join(runDir, "daemon.log");
  const log = openSync(logPath, "a");
  const child: ChildProcess = spawn(
    process.execPath,
    ["--import", DAEMON_PROBE, ...launch.node, launch.daemonEntry, "--dev", "--port", "0", "--state-file", stateFile],
    {
      cwd,
      env: {
        ...env,
        RERAIL_BENCH_ROOT: ROOT,
        RERAIL_BENCH_DAEMON_TRACE_FILE: daemonTraceFile,
        RERAIL_BENCH_CPU_PROFILE: cpuProfileFile,
        RERAIL_BENCH_DAEMON_SUMMARY_FILE: daemonSummaryFile,
      },
      detached: process.platform !== "win32",
      windowsHide: true,
      stdio: ["ignore", log, log, "ipc"],
    },
  );
  closeSync(log);
  const daemon: Daemon = { child, pid: child.pid!, origin: "", accessToken: "", kernelSocketPath: "", stateFile, exited: null };
  liveDaemons.add(daemon);
  child.once("exit", (code, signal) => {
    daemon.exited = signal ?? `exit ${String(code)}`;
  });
  try {
    await once(child, "spawn");
    const deadline = Date.now() + DAEMON_START_TIMEOUT_MS;
    while (Date.now() < deadline) {
      if (daemon.exited !== null) throw new Error(`daemon stopped early (${daemon.exited}); see ${logPath}`);
      if (daemon.origin === "" && existsSync(stateFile)) {
        const state = JSON.parse(readFileSync(stateFile, "utf8")) as { url: string; accessToken: string; kernelSocketPath: string; pid: number };
        const healthResp = await fetch(`${new URL(state.url).origin}/healthz`, {
          headers: { [DAEMON_ACCESS_HEADER]: state.accessToken },
        }).catch(() => undefined);
        if (healthResp?.ok === true) {
          Object.assign(daemon, { origin: new URL(state.url).origin, accessToken: state.accessToken, kernelSocketPath: state.kernelSocketPath });
        }
      }
      if (daemon.origin !== "") {
        const text = readFileSync(logPath, "utf8");
        if (/ rule packs: /.test(text)) return daemon;
      }
      await delay(HEALTH_EVERY_MS);
    }
    throw new Error(`daemon did not start within ${DAEMON_START_TIMEOUT_MS} ms; see ${logPath}`);
  } catch (error) {
    if (child.pid !== undefined) await stopDaemon(daemon, env);
    else liveDaemons.delete(daemon);
    throw error;
  }
}

async function controlProfile(daemon: Daemon, command: "start-profile" | "stop-profile", waitForFile: string): Promise<void> {
  await new Promise<void>((resolve, reject) => {
    daemon.child.send(command, (error) => error ? reject(error) : resolve());
  });
  const deadline = Date.now() + 15_000;
  while (Date.now() < deadline) {
    if (daemon.exited !== null) throw new Error(`daemon stopped during ${command} (${daemon.exited})`);
    if (existsSync(waitForFile)) return;
    await delay(50);
  }
  throw new Error(`daemon did not produce ${waitForFile} after ${command}`);
}

// ---------------------------------------------------------------- hook invocation & breakdown

interface HookTraceRecord {
  pid: number;
  preloadAt: number;
  moduleLoadedAt: number | null;
  stdinEndAt: number | null;
  stdoutWriteAt: number | null;
  stdoutDoneAt: number | null;
  exitAt: number | null;
  fetches: Array<{
    method: string;
    path: string;
    startAt: number;
    headersAt: number | null;
    endAt: number | null;
    status: number | null;
    error: string | null;
  }>;
  requests: Array<{
    protocol: string;
    method: string;
    path: string;
    socketPath: string | null;
    startAt: number;
    socketAssignedAt: number | null;
    connectAt: number | null;
    writtenAt: number | null;
    responseAt: number | null;
    endAt: number | null;
    status: number | null;
    eventId: string | null;
    error: string | null;
  }>;
}

interface HookSample {
  kind: HookKind | "SessionStart" | "SessionEnd";
  sessionId: string;
  turn: number;
  spawnAt: number;
  closeAt: number;
  wallMs: number;
  status: number | null;
  stderr: string;
  instrumented: boolean;
  trace?: HookTraceRecord | undefined;
  parts?: HookParts | undefined;
}

interface HookParts {
  totalMs: number;
  processStartMs: number;
  moduleLoadMs: number;
  preConnectMs: number;
  presentationCallMs: number;
  healthzCallMs: number;
  connectMs: number;
  daemonQueueMs: number;
  daemonEventWorkMs: number;
  answerBackMs: number;
  eventId: string | null;
}

async function readStream(stream: NodeJS.ReadableStream): Promise<string> {
  let out = "";
  for await (const chunk of stream) out += String(chunk);
  return out;
}

let traceSeq = 0;

async function runHook(
  sessionId: string,
  worktree: string,
  kind: HookSample["kind"],
  turn: number,
  input: Record<string, unknown>,
  ctx: { env: Record<string, string>; runDir: string; traceDir: string; instrumented: boolean },
): Promise<HookSample> {
  const payload = {
    session_id: sessionId,
    transcript_path: join(ctx.runDir, "transcripts", `${sessionId}.jsonl`),
    cwd: worktree,
    permission_mode: "default",
    ...input,
  };
  const traceFile = ctx.instrumented ? join(ctx.traceDir, `hook-${++traceSeq}.json`) : undefined;
  const args = ctx.instrumented ? ["--import", HOOK_PROBE, HOOK] : [HOOK];
  const spawnAt = performance.timeOrigin + performance.now();
  const child = spawn(process.execPath, args, {
    cwd: worktree,
    env: {
      ...ctx.env,
      CLAUDE_PROJECT_DIR: worktree,
      CLAUDE_PLUGIN_ROOT: ROOT,
      ...(traceFile === undefined ? {} : { RERAIL_BENCH_HOOK_TRACE_FILE: traceFile }),
    },
    stdio: ["pipe", "pipe", "pipe"],
    timeout: HOOK_TIMEOUT_MS,
  });
  child.stdin.end(JSON.stringify(payload));
  const [stdout, stderr, [code]] = await Promise.all([
    readStream(child.stdout),
    readStream(child.stderr),
    once(child, "close") as Promise<[number | null]>,
  ]);
  const closeAt = performance.timeOrigin + performance.now();
  if (code !== 0 || stdout.trim() === "") {
    throw new Error(`hook ${kind} (${sessionId}) failed code=${String(code)} stderr=${stderr.trim()}`);
  }
  const trace = traceFile === undefined ? undefined : (JSON.parse(readFileSync(traceFile, "utf8")) as HookTraceRecord);
  return {
    kind,
    sessionId,
    turn,
    spawnAt,
    closeAt,
    wallMs: closeAt - spawnAt,
    status: code,
    stderr,
    instrumented: ctx.instrumented,
    trace,
  };
}

function attachParts(samples: HookSample[], daemonRecords: readonly DaemonTraceRecord[]): void {
  const byEventId = new Map<string, DaemonTraceRecord>();
  for (const rec of daemonRecords) {
    if (rec.eventId !== null) byEventId.set(rec.eventId, rec);
  }
  for (const sample of samples) {
    const t = sample.trace;
    if (!t) continue;
    const eventReqs = t.requests.filter((r) => r.path === "/events");
    const mainReq = eventReqs[eventReqs.length - 1];
    const presFetch = t.fetches.filter((f) => f.path === "/api/presentation");
    const presReq = t.requests.filter((r) => r.path === "/api/presentation");
    const healthFetch = t.fetches.filter((f) => f.path === "/healthz");
    const healthReq = t.requests.filter((r) => r.path === "/healthz");
    const presentationCallMs = presFetch.reduce((s, f) => s + ((f.endAt ?? f.headersAt ?? f.startAt) - f.startAt), 0)
      + presReq.reduce((s, r) => s + ((r.endAt ?? r.responseAt ?? r.startAt) - r.startAt), 0);
    const healthzCallMs = healthFetch.reduce((s, f) => s + ((f.endAt ?? f.headersAt ?? f.startAt) - f.startAt), 0)
      + healthReq.reduce((s, r) => s + ((r.endAt ?? r.responseAt ?? r.startAt) - r.startAt), 0);

    const processStartMs = Math.max(0, t.preloadAt - sample.spawnAt);
    const moduleLoadMs = t.moduleLoadedAt !== null ? Math.max(0, t.moduleLoadedAt - t.preloadAt) : 0;

    let preConnectMs = 0;
    let connectMs = 0;
    let daemonQueueMs = 0;
    let daemonEventWorkMs = 0;
    let answerBackMs = 0;
    const eventId = mainReq?.eventId ?? null;

    if (mainReq) {
      const startRef = t.moduleLoadedAt ?? t.preloadAt;
      preConnectMs = Math.max(0, mainReq.startAt - startRef);
      connectMs = mainReq.connectAt !== null ? Math.max(0, mainReq.connectAt - mainReq.startAt) : 0;

      const dRec = eventId !== null ? byEventId.get(eventId) : undefined;
      if (dRec && dRec.resFinishAt !== null) {
        // Queue wait = socket/event-loop wait before daemon sees request + SessionLanes queue wait.
        const writtenOrConnect = mainReq.writtenAt ?? mainReq.connectAt ?? mainReq.startAt;
        const arrivalWait = Math.max(0, dRec.reqInAt - writtenOrConnect);
        const laneWait = dRec.lanes.reduce((sum, l) => sum + (l.enterAt !== null ? Math.max(0, l.enterAt - l.queuedAt) : 0), 0);
        const totalDaemonSpan = Math.max(0, dRec.resFinishAt - dRec.reqInAt);
        const clampedLaneWait = Math.min(laneWait, totalDaemonSpan);
        daemonQueueMs = arrivalWait + clampedLaneWait;
        daemonEventWorkMs = Math.max(0, totalDaemonSpan - clampedLaneWait);
        answerBackMs = Math.max(0, sample.closeAt - dRec.resFinishAt);
      } else {
        const respEnd = mainReq.endAt ?? mainReq.responseAt ?? mainReq.startAt;
        const writtenOrConnect = mainReq.writtenAt ?? mainReq.connectAt ?? mainReq.startAt;
        daemonEventWorkMs = Math.max(0, respEnd - writtenOrConnect);
        answerBackMs = Math.max(0, sample.closeAt - respEnd);
      }
    }

    sample.parts = {
      totalMs: sample.wallMs,
      processStartMs,
      moduleLoadMs,
      preConnectMs,
      presentationCallMs,
      healthzCallMs,
      connectMs,
      daemonQueueMs,
      daemonEventWorkMs,
      answerBackMs,
      eventId,
    };
  }
}

// ---------------------------------------------------------------- CPU profile summarization

interface CpuProfileNode {
  id: number;
  callFrame: { functionName: string; url: string; lineNumber: number; columnNumber: number };
  hitCount?: number;
  children?: number[];
}

interface CpuProfile {
  nodes: CpuProfileNode[];
  samples?: number[];
  timeDeltas?: number[];
}

interface HotFunction {
  label: string;
  selfMs: number;
  selfPct: number;
  totalMs: number;
  totalPct: number;
}

function summarizeCpuProfile(profilePath: string): { totalMs: number; activeMs: number; idlePct: number; topSelf: HotFunction[]; topTotal: HotFunction[] } {
  const profile = JSON.parse(readFileSync(profilePath, "utf8")) as CpuProfile;
  const nodesById = new Map<number, CpuProfileNode>();
  const parentOf = new Map<number, number>();
  for (const node of profile.nodes) {
    nodesById.set(node.id, node);
    for (const childId of node.children ?? []) parentOf.set(childId, node.id);
  }
  const samples = profile.samples ?? [];
  const deltas = profile.timeDeltas ?? [];
  const selfUs = new Map<string, number>();
  const totalUs = new Map<string, number>();
  let sumUs = 0;
  let idleUs = 0;

  const shortUrl = (url: string): string => {
    if (!url) return "";
    const stripped = url.replace(/^file:\/\//, "");
    if (stripped.startsWith(ROOT)) return stripped.slice(ROOT.length + 1);
    return stripped;
  };
  const labelOf = (node: CpuProfileNode): string => {
    const fn = node.callFrame.functionName || "(anonymous)";
    const file = shortUrl(node.callFrame.url);
    return file ? `${fn} (${file}:${node.callFrame.lineNumber + 1})` : fn;
  };

  for (let i = 0; i < samples.length; i += 1) {
    const id = samples[i]!;
    const dt = deltas[i] ?? 0;
    sumUs += dt;
    const leaf = nodesById.get(id);
    if (!leaf) continue;
    const leafName = leaf.callFrame.functionName;
    if (leafName === "(idle)") {
      idleUs += dt;
      continue;
    }
    const leafLabel = labelOf(leaf);
    selfUs.set(leafLabel, (selfUs.get(leafLabel) ?? 0) + dt);
    const seen = new Set<string>();
    let cur: number | undefined = id;
    while (cur !== undefined) {
      const node = nodesById.get(cur);
      if (node) {
        const lbl = labelOf(node);
        if (!seen.has(lbl)) {
          seen.add(lbl);
          totalUs.set(lbl, (totalUs.get(lbl) ?? 0) + dt);
        }
      }
      cur = parentOf.get(cur);
    }
  }

  const activeUs = Math.max(1, sumUs - idleUs);
  const buildList = (m: Map<string, number>): HotFunction[] =>
    [...m.entries()]
      .filter(([lbl]) => lbl !== "(root)" && lbl !== "(program)")
      .sort((a, b) => b[1] - a[1])
      .slice(0, 25)
      .map(([label]) => ({
        label,
        selfMs: round((selfUs.get(label) ?? 0) / 1000, 1),
        selfPct: round(((selfUs.get(label) ?? 0) / activeUs) * 100, 1),
        totalMs: round((totalUs.get(label) ?? 0) / 1000, 1),
        totalPct: round(((totalUs.get(label) ?? 0) / activeUs) * 100, 1),
      }));

  return {
    totalMs: round(sumUs / 1000, 1),
    activeMs: round((sumUs - idleUs) / 1000, 1),
    idlePct: sumUs > 0 ? round((idleUs / sumUs) * 100, 1) : 100,
    topSelf: buildList(selfUs),
    topTotal: buildList(totalUs),
  };
}

// ---------------------------------------------------------------- workload execution

async function runSessionTurns(
  sessionIndex: number,
  worktree: string,
  turns: number,
  turnGapMs: number,
  ctx: { env: Record<string, string>; runDir: string; traceDir: string; instrumented: boolean },
): Promise<HookSample[]> {
  const sessionId = `bench-s${sessionIndex}`;
  const samples: HookSample[] = [];
  samples.push(await runHook(sessionId, worktree, "SessionStart", 0, { hook_event_name: "SessionStart", source: "startup" }, ctx));

  for (let t = 1; t <= turns; t += 1) {
    if (t > 1) await delay(turnGapMs);
    const promptId = `p-${sessionIndex}-${t}`;
    const modDir = `src/domain-${String((sessionIndex * 7 + t) % 40).padStart(2, "0")}`;
    const readRel = `${modDir}/module-00.ts`;
    const editRel = `${modDir}/module-01.ts`;
    const writeRel = `${modDir}/generated-s${sessionIndex}-t${t}.ts`;
    const readAbs = join(worktree, readRel);
    const editAbs = join(worktree, editRel);
    const writeAbs = join(worktree, writeRel);

    samples.push(await runHook(sessionId, worktree, "UserPromptSubmit", t, {
      hook_event_name: "UserPromptSubmit",
      prompt_id: promptId,
      prompt: `Update ${editRel} and create ${writeRel} for turn ${t}`,
    }, ctx));

    // Read
    const readId = `read-${sessionIndex}-${t}`;
    samples.push(await runHook(sessionId, worktree, "PreToolUse:Read", t, {
      hook_event_name: "PreToolUse",
      tool_name: "Read",
      tool_use_id: readId,
      tool_input: { file_path: readAbs },
    }, ctx));
    const readContent = readFileSync(readAbs, "utf8");
    samples.push(await runHook(sessionId, worktree, "PostToolUse:Read", t, {
      hook_event_name: "PostToolUse",
      tool_name: "Read",
      tool_use_id: readId,
      tool_input: { file_path: readAbs },
      tool_response: { type: "text", file: { filePath: readAbs, content: readContent } },
    }, ctx));

    // Edit
    const editId = `edit-${sessionIndex}-${t}`;
    const beforeEdit = readFileSync(editAbs, "utf8");
    const editLine = `export const turnStamp_${sessionIndex}_${t} = ${t};\n`;
    const afterEdit = `${beforeEdit}${editLine}`;
    samples.push(await runHook(sessionId, worktree, "PreToolUse:Edit", t, {
      hook_event_name: "PreToolUse",
      tool_name: "Edit",
      tool_use_id: editId,
      tool_input: { file_path: editAbs, old_string: beforeEdit.slice(-40), new_string: `${beforeEdit.slice(-40)}${editLine}` },
    }, ctx));
    writeFileSync(editAbs, afterEdit);
    samples.push(await runHook(sessionId, worktree, "PostToolUse:Edit", t, {
      hook_event_name: "PostToolUse",
      tool_name: "Edit",
      tool_use_id: editId,
      tool_input: { file_path: editAbs, old_string: beforeEdit.slice(-40), new_string: `${beforeEdit.slice(-40)}${editLine}` },
      tool_response: { filePath: editAbs, originalFile: beforeEdit },
    }, ctx));

    // Write
    const writeId = `write-${sessionIndex}-${t}`;
    const writeBody = `export function generated_${sessionIndex}_${t}(x: number): number {\n  return x + ${t};\n}\n`;
    samples.push(await runHook(sessionId, worktree, "PreToolUse:Write", t, {
      hook_event_name: "PreToolUse",
      tool_name: "Write",
      tool_use_id: writeId,
      tool_input: { file_path: writeAbs, content: writeBody },
    }, ctx));
    writeFileSync(writeAbs, writeBody);
    samples.push(await runHook(sessionId, worktree, "PostToolUse:Write", t, {
      hook_event_name: "PostToolUse",
      tool_name: "Write",
      tool_use_id: writeId,
      tool_input: { file_path: writeAbs, content: writeBody },
      tool_response: { type: "create", filePath: writeAbs },
    }, ctx));

    // Bash (realistic shell command; every 3rd turn writes a tiny scratch file in the worktree too)
    const bashId = `bash-${sessionIndex}-${t}`;
    const cmd = t % 3 === 0 ? `echo "turn ${t}" > .bench-scratch-${sessionIndex}.txt` : `git status --short`;
    samples.push(await runHook(sessionId, worktree, "PreToolUse:Bash", t, {
      hook_event_name: "PreToolUse",
      tool_name: "Bash",
      tool_use_id: bashId,
      tool_input: { command: cmd },
    }, ctx));
    if (t % 3 === 0) writeFileSync(join(worktree, `.bench-scratch-${sessionIndex}.txt`), `turn ${t}\n`);
    samples.push(await runHook(sessionId, worktree, "PostToolUse:Bash", t, {
      hook_event_name: "PostToolUse",
      tool_name: "Bash",
      tool_use_id: bashId,
      tool_input: { command: cmd },
      tool_response: { stdout: "", stderr: "", interrupted: false },
    }, ctx));

    // Stop
    samples.push(await runHook(sessionId, worktree, "Stop", t, {
      hook_event_name: "Stop",
      prompt_id: promptId,
      last_assistant_message: `Completed turn ${t} in session ${sessionIndex}.`,
      background_tasks: [],
    }, ctx));
  }

  samples.push(await runHook(sessionId, worktree, "SessionEnd", turns + 1, { hook_event_name: "SessionEnd", reason: "clear" }, ctx));
  return samples;
}

interface StatPair {
  p50: number;
  p95: number;
  max: number;
}

function stats(values: readonly number[]): StatPair {
  if (values.length === 0) return { p50: 0, p95: 0, max: 0 };
  return {
    p50: round(percentile(values, 50), 1),
    p95: round(percentile(values, 95), 1),
    max: round(Math.max(...values), 1),
  };
}

interface KindBreakdown {
  kind: HookKind;
  count: number;
  total: StatPair;
  processStart: StatPair;
  moduleLoad: StatPair;
  preConnect: StatPair;
  presentationCall: StatPair;
  healthzCall: StatPair;
  connect: StatPair;
  daemonQueue: StatPair;
  daemonEventWork: StatPair;
  answerBack: StatPair;
}

function summarizeScenario(samples: readonly HookSample[]): KindBreakdown[] {
  return HOOK_KINDS.map((kind) => {
    const rows = samples.filter((s) => s.kind === kind && s.parts !== undefined).map((s) => s.parts!);
    return {
      kind,
      count: rows.length,
      total: stats(rows.map((r) => r.totalMs)),
      processStart: stats(rows.map((r) => r.processStartMs)),
      moduleLoad: stats(rows.map((r) => r.moduleLoadMs)),
      preConnect: stats(rows.map((r) => r.preConnectMs)),
      presentationCall: stats(rows.map((r) => r.presentationCallMs)),
      healthzCall: stats(rows.map((r) => r.healthzCallMs)),
      connect: stats(rows.map((r) => r.connectMs)),
      daemonQueue: stats(rows.map((r) => r.daemonQueueMs)),
      daemonEventWork: stats(rows.map((r) => r.daemonEventWorkMs)),
      answerBack: stats(rows.map((r) => r.answerBackMs)),
    };
  });
}

function formatTable(rows: readonly KindBreakdown[]): string {
  const header = "| Hook kind | N | Total p50 / p95 | Proc start | Mod load | Pre-send (pres + healthz) | Connect | Queue | Daemon work | Answer back |";
  const sep = "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|";
  const fmt = (s: StatPair) => `${s.p50} / ${s.p95}`;
  const lines = rows.map((r) =>
    `| ${r.kind} | ${r.count} | ${fmt(r.total)} | ${fmt(r.processStart)} | ${fmt(r.moduleLoad)} | ${fmt(r.preConnect)} (${r.presentationCall.p50}+${r.healthzCall.p50}) | ${fmt(r.connect)} | ${fmt(r.daemonQueue)} | ${fmt(r.daemonEventWork)} | ${fmt(r.answerBack)} |`,
  );
  return [header, sep, ...lines].join("\n");
}

async function runScenario(
  name: string,
  sessionCount: number,
  turns: number,
  opts: Options,
  launch: Launch,
): Promise<{
  name: string;
  sessions: number;
  turns: number;
  trackedFiles: number;
  worktrees: number;
  auditCounts: { total: number; completed: number; failed: number } | undefined;
  breakdown: KindBreakdown[];
  uninstrumentedMedianMs: Record<string, number>;
  daemonSummary: DaemonSummary | null;
  cpuProfile: ReturnType<typeof summarizeCpuProfile> | null;
  allHookTotal: StatPair;
}> {
  const runDir = join(opts.out, name);
  const rerailHome = join(runDir, "home");
  const traceDir = join(runDir, "traces");
  mkdirSync(rerailHome, { recursive: true });
  mkdirSync(traceDir, { recursive: true });
  mkdirSync(join(runDir, "transcripts"), { recursive: true });

  const modelDir = ensureModelDir(opts.out);
  const env = { ...inheritedEnv(), RERAIL_HOME: rerailHome, RERAIL_AUTOSTART: "0", RERAIL_MODEL_PATH: modelDir };
  const { main, worktrees, trackedFiles } = makeRepository(runDir, opts.files, opts.worktrees, env);
  await setUpRepositories(launch, env, [{ main, packs: PACKS }]);

  const daemonTraceFile = join(runDir, "daemon-trace.jsonl");
  const cpuProfileFile = join(runDir, "daemon.cpuprofile");
  const daemonSummaryFile = join(runDir, "daemon-summary.json");
  const daemon = await startInstrumentedDaemon(launch, env, runDir, rerailHome, main, daemonTraceFile, cpuProfileFile, daemonSummaryFile);

  let allSamples: HookSample[] = [];
  let uninstrumentedSamples: HookSample[] = [];
  try {
    // Wait briefly for initial daemon startup chatter to settle, then start profiling the active workload.
    await delay(300);
    await controlProfile(daemon, "start-profile", `${daemonSummaryFile}.started`);

    const sessionPromises: Promise<HookSample[]>[] = [];
    for (let s = 0; s < sessionCount; s += 1) {
      const wt = worktrees[s % worktrees.length]!;
      sessionPromises.push(
        (async () => {
          if (s > 0) await delay(s * 400);
          return await runSessionTurns(s, wt, turns, opts.turnGapMs, { env, runDir, traceDir, instrumented: true });
        })(),
      );
    }
    allSamples = (await Promise.all(sessionPromises)).flat();

    await controlProfile(daemon, "stop-profile", daemonSummaryFile);

    if (!opts.skipUninstrumented) {
      // Run 3 uninstrumented turns in 1 session to check probe overhead on hook wall time.
      uninstrumentedSamples = await runSessionTurns(99, worktrees[Math.min(sessionCount, worktrees.length - 1)]!, 3, 500, {
        env,
        runDir,
        traceDir,
        instrumented: false,
      });
    }
  } finally {
    await stopDaemon(daemon, env);
  }

  const daemonRecords: DaemonTraceRecord[] = existsSync(daemonTraceFile)
    ? readFileSync(daemonTraceFile, "utf8")
        .trim()
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line) as DaemonTraceRecord)
    : [];
  const failedEvents = daemonRecords.filter((r) => r.path === "/events" && r.status !== 200);
  if (failedEvents.length > 0) {
    throw new Error(`${name}: ${failedEvents.length} /events requests returned non-200 (first: status=${String(failedEvents[0]?.status)} eventId=${String(failedEvents[0]?.eventId)})`);
  }
  const dbPath = join(rerailHome, "rerail.sqlite");
  const [auditCounts] = query<{ total: number; completed: number; failed: number }>(
    dbPath,
    "SELECT count(*) AS total, sum(CASE WHEN status = 'completed' THEN 1 ELSE 0 END) AS completed, sum(CASE WHEN status = 'failed' THEN 1 ELSE 0 END) AS failed FROM audits",
  );
  const { failures } = readHookFailures(rerailHome, 0);
  if (failures.length > 0) {
    throw new Error(`${name}: Rerail recorded ${failures.length} hook failures; first: ${failures[0]?.reason}`);
  }
  if (!auditCounts?.total || auditCounts.completed !== auditCounts.total || auditCounts.failed !== 0) {
    throw new Error(`${name}: expected every audit to complete, got ${JSON.stringify(auditCounts)}`);
  }
  attachParts(allSamples, daemonRecords);

  const breakdown = summarizeScenario(allSamples);
  const allHookRows = allSamples.filter((s) => (HOOK_KINDS as readonly string[]).includes(s.kind));
  const allHookTotal = stats(allHookRows.map((s) => s.wallMs));

  const uninstrumentedMedianMs: Record<string, number> = {};
  for (const kind of HOOK_KINDS) {
    const vals = uninstrumentedSamples.filter((s) => s.kind === kind).map((s) => s.wallMs);
    if (vals.length > 0) uninstrumentedMedianMs[kind] = round(percentile(vals, 50), 1);
  }

  const daemonSummary = existsSync(daemonSummaryFile)
    ? (JSON.parse(readFileSync(daemonSummaryFile, "utf8")) as DaemonSummary)
    : null;
  const cpuProfile = existsSync(cpuProfileFile) ? summarizeCpuProfile(cpuProfileFile) : null;

  writeFileSync(
    join(runDir, "results.json"),
    `${JSON.stringify({ name, sessionCount, turns, trackedFiles, worktrees: worktrees.length, auditCounts, allHookTotal, breakdown, uninstrumentedMedianMs, daemonSummary, cpuProfile }, null, 2)}\n`,
  );

  return { name, sessions: sessionCount, turns, trackedFiles, worktrees: worktrees.length, auditCounts, breakdown, uninstrumentedMedianMs, daemonSummary, cpuProfile, allHookTotal };
}

async function main(): Promise<void> {
  const opts = parseOptions();
  mkdirSync(opts.out, { recursive: true });
  const { launch, notes } = chooseLaunch();
  for (const note of notes) console.error(note);

  const onExit = () => killAllChildren();
  process.on("SIGINT", () => {
    onExit();
    process.exit(130);
  });
  process.on("SIGTERM", () => {
    onExit();
    process.exit(143);
  });
  process.on("exit", onExit);

  console.error(`Output directory: ${opts.out}`);
  console.error(`Host: ${platform()} ${release()}, ${cpus()[0]?.model ?? "unknown"}, ${availableParallelism()} CPUs, load=${loadavg().map((n) => n.toFixed(2)).join(",")}`);

  const s1 = await runScenario("1-session", 1, opts.turns1, opts, launch);
  const s4 = opts.singleSession ? undefined : await runScenario("4-sessions", 4, opts.turns4, opts, launch);

  for (const res of s4 === undefined ? [s1] : [s1, s4]) {
    console.log(`\n## ${res.name} (${res.sessions} session(s), ${res.turns} turns/session, ${res.trackedFiles} tracked files, ${res.worktrees} worktrees)`);
    console.log(`All hooks combined: p50=${res.allHookTotal.p50} ms, p95=${res.allHookTotal.p95} ms, max=${res.allHookTotal.max} ms; audits=${JSON.stringify(res.auditCounts)}\n`);
    console.log(formatTable(res.breakdown));
    console.log("\nUninstrumented hook wall p50 (ms):", JSON.stringify(res.uninstrumentedMedianMs));
    if (res.daemonSummary) {
      console.log("Daemon counters:", JSON.stringify(res.daemonSummary.counters));
      console.log("Daemon event-loop delay (ms):", JSON.stringify(res.daemonSummary.eventLoopDelayMs));
    }
    if (res.cpuProfile) {
      console.log(`\nDaemon CPU profile: total=${res.cpuProfile.totalMs} ms, active=${res.cpuProfile.activeMs} ms, idle=${res.cpuProfile.idlePct}%`);
      console.log("Top total functions:");
      for (const fn of res.cpuProfile.topTotal.slice(0, 15)) {
        console.log(`  total=${String(fn.totalMs).padStart(7)} ms (${String(fn.totalPct).padStart(5)}%)  self=${String(fn.selfMs).padStart(6)} ms (${String(fn.selfPct).padStart(5)}%)  ${fn.label}`);
      }
      console.log("Top self functions:");
      for (const fn of res.cpuProfile.topSelf.slice(0, 12)) {
        console.log(`  self=${String(fn.selfMs).padStart(7)} ms (${String(fn.selfPct).padStart(5)}%)  total=${String(fn.totalMs).padStart(6)} ms  ${fn.label}`);
      }
    }
  }

  writeFileSync(join(opts.out, "summary.json"), `${JSON.stringify({ s1, s4 }, null, 2)}\n`);
  if (!opts.keep) {
    // Keep only summary/results JSON if --out wasn't passed? No, follow standard: clean up workdirs if not --keep.
    for (const sub of ["1-session/repo", "1-session/wt", "4-sessions/repo", "4-sessions/wt", "1-session/traces", "4-sessions/traces"]) {
      rmSync(join(opts.out, sub), { recursive: true, force: true });
    }
  }
}

await main();
