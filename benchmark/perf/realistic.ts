// The `realistic` daemon suite: exercises the production multi-agent failure modes that the 9-file quiet `worktrees`
// suite does not reach:
//
//   1. Real repository sizes from scripts/ship/corpora.json (`rerail-repository` with complexity + javascript +
//      typescript packs, and `rerail-native` with the rust pack), exported from git history with no external S3
//      fixture pull required.
//   2. Multiple repositories on one daemon, so distinct RepositoryRrSession children compete for PROCESS_SLOTS and
//      PoolMemory.
//   3. Short-lived subagent sessions (`Math.floor(count / 2)` per repository — 6 of 12 at default K=12, leaving at
//      least one persistent session per repository) that end 250 ms after Stop and remove their worktree mid-queue
//      asynchronously; persistent sessions wait at most a bounded drain window (30 s).
//   4. Rapid back-to-back edits to the same file (Write + 3 consecutive Edits per module), triggering `asWritten` disk
//      races whenever an edit's check did not finish inside PostToolUse.
//   5. Both quiet (`multi-repo-k<K>`) and CPU-loaded (`multi-repo-k<K>-loaded`, competing CPU burners on half the
//      machine's cores) workloads.

import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { availableParallelism, loadavg } from "node:os";
import { dirname, join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

import { hashTree } from "../../scripts/ship/corpus-tree.js";
import { exportGitCorpus, MANIFEST, type Manifest, readJson } from "../../scripts/ship/translation-corpora.js";
import { DEV_CLOSE_UNUSED_RUNTIMES_PATH } from "../../src/daemon/index.js";
import { DAEMON_ACCESS_HEADER } from "../../src/runtime/index.js";
import {
  awaitChecks,
  type Daemon,
  every,
  git,
  gitAsync,
  health,
  HEALTH_EVERY_MS,
  hook,
  type HookContext,
  inheritedEnv,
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
  startCpuBurners,
  startDaemon,
  stopDaemon,
  storeBytes,
  UNITS,
} from "./daemon-harness.js";
import { type Context, findingsHash, type PerfRecord, record } from "./record.js";
import { editChecks, findingLines, firstCoverageGapMessage, verdicts } from "./verdicts.js";

export const REALISTIC_SUITE = "realistic";

/** Bounded drain after persistent sessions stop (30 s, instead of worktrees.ts's 15-minute drain). */
const PERSISTENT_DRAIN_MS = 30_000;
/** Short pause between an ephemeral subagent's Stop and SessionEnd + worktree removal. */
const EPHEMERAL_CLOSE_MS = 250;
/** Edits to the same file per burst (1 Write + 3 rapid Edits), inducing asWritten races when checks queue. */
const BURST_SIZE = 4;

export interface RealisticOptions {
  out: string;
  sessions: number;
  edits: number;
  repeats: number;
  hooksAtOnce: number;
  keep: boolean;
  tsCorpus: string;
  rustCorpus: string;
  loadWorkers: number;
  drainMs: number;
}

interface RepoKind {
  key: string;
  corpusName: string;
  packs: string[];
  language: "ts" | "rust";
}

interface BuiltRepo {
  kind: RepoKind;
  main: string;
  worktrees: string[];
}

interface RealisticSession extends Session {
  repo: BuiltRepo;
  ephemeral: boolean;
  editsCount: number;
}

/**
 * Ensures the pinned git corpus `name` from scripts/ship/corpora.json is exported and verified under `cacheDir`.
 *
 * Corpora in `corpora.json` were pinned by two paths: `shipbar.ts` exports with default `git archive` (smudging LFS
 * objects such as `rerail-native`'s `names.bin`, matching `perf-nightly.yml`'s `./.github/actions/lfs`), whereas
 * `translation-corpora.ts` (`exportGitCorpus`) keeps LFS pointers unsmudged. Try default `git archive` first, then
 * fall back to `exportGitCorpus` so both pin styles verify cleanly.
 */
function ensureGitCorpus(name: string, cacheDir: string): string {
  const manifest = readJson<Manifest>(MANIFEST);
  const spec = manifest.corpora[name];
  if (spec === undefined) throw new Error(`corpora.json names no corpus ${name}`);
  if (spec.kind !== "git") throw new Error(`corpus ${name} is ${spec.kind}, not a git corpus`);
  if (spec.files === null || spec.sha256 === null) throw new Error(`corpus ${name} is not pinned in corpora.json`);
  const dir = join(cacheDir, name);
  if (existsSync(dir)) {
    const existing = hashTree(dir);
    if (existing.files === spec.files && existing.sha256 === spec.sha256) return dir;
  }
  console.log(`  exporting pinned git corpus ${name} (${spec.files} files, ${spec.commit.slice(0, 10)})...`);
  if (spawnSync("git", ["-C", ROOT, "cat-file", "-e", `${spec.commit}^{commit}`], { encoding: "utf8" }).status !== 0) {
    const fetched = spawnSync("git", ["-C", ROOT, "fetch", "--no-tags", "--depth=1", "origin", spec.commit], { encoding: "utf8" });
    if (fetched.status !== 0) throw new Error(`corpus ${name}: commit ${spec.commit} is missing and could not be fetched`);
  }
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  const tar = `${dir}.tar`;
  const archived = spawnSync("git", ["-C", ROOT, "archive", "-o", tar, spec.commit, "--", ...spec.paths], { encoding: "utf8" });
  if (archived.status !== 0) throw new Error(`corpus ${name}: git archive ${spec.commit}: ${archived.stderr.trim()}`);
  const extracted = spawnSync("tar", ["-xf", tar, "-C", dir], { encoding: "utf8" });
  rmSync(tar, { force: true });
  if (extracted.status !== 0) throw new Error(`corpus ${name}: could not extract ${tar}: ${extracted.stderr.trim()}`);
  let actual = hashTree(dir);
  if (actual.files !== spec.files || actual.sha256 !== spec.sha256) {
    exportGitCorpus(name, spec, dir);
    actual = hashTree(dir);
  }
  if (actual.files !== spec.files || actual.sha256 !== spec.sha256) {
    throw new Error(`corpus ${name} built to ${actual.files} files (${actual.sha256}); corpora.json pins ${spec.files} (${spec.sha256})`);
  }
  return dir;
}

function makeGitRepo(
  root: string,
  kind: RepoKind,
  corpusDir: string,
  worktreeCount: number,
  env: Record<string, string>,
): BuiltRepo {
  const main = join(root, `repo-${kind.key}`);
  cpSync(corpusDir, main, { recursive: true });
  git(main, env, "init", "-q", "-b", "main");
  git(main, env, "add", "-A");
  git(main, env, "commit", "-qm", "base");
  const worktrees: string[] = [];
  for (let w = 0; w < worktreeCount; w += 1) {
    const wt = join(root, `wt-${kind.key}`, `w${w}`);
    git(main, env, "worktree", "add", "-q", "-b", `w${w}`, wt);
    worktrees.push(wt);
  }
  return { kind, main, worktrees };
}

/**
 * Generates back-to-back edits to the same file in bursts of BURST_SIZE (1 Write followed by 3 rapid Edits to that
 * file), with a known default-on pack rule violation on every third edit.
 */
function editOf(
  session: RealisticSession,
  i: number,
): { tool: string; path: string; before: string | null; after: string; input: Record<string, unknown> } {
  const burst = Math.floor(i / BURST_SIZE);
  const offset = i % BURST_SIZE;
  const write = offset === 0;
  const bad = i % 3 === 0;
  if (session.repo.kind.language === "ts") {
    const file = `perf/s${session.index}/m${burst}.ts`;
    const body = bad
      ? `\nexport function run_${i}(value: any): any {\n  debugger;\n  return value;\n}\n`
      : `\nexport function add_${i}(value: number): number {\n  return value + ${i};\n}\n`;
    if (write) {
      const after = `// Session ${session.index}'s module ${burst}.${body}`;
      return { tool: "Write", path: file, before: null, after, input: { file_path: join(session.worktree, file), content: after } };
    }
    const before = readFileSync(join(session.worktree, file), "utf8");
    const last = before.trimEnd().split("\n").at(-1)!;
    const after = `${before.trimEnd()}${body}`;
    return {
      tool: "Edit",
      path: file,
      before,
      after,
      input: { file_path: join(session.worktree, file), old_string: last, new_string: `${last}${body.trimEnd()}`, replace_all: false },
    };
  }
  const file = `perf/s${session.index}/m${burst}.rs`;
  const body = bad
    ? `\npub fn run_${i}() -> u32 {\n    0xAbCd\n}\n`
    : `\npub fn add_${i}(value: i32) -> i32 {\n    value + ${i}\n}\n`;
  if (write) {
    const after = `// Session ${session.index}'s module ${burst}.${body}`;
    return { tool: "Write", path: file, before: null, after, input: { file_path: join(session.worktree, file), content: after } };
  }
  const before = readFileSync(join(session.worktree, file), "utf8");
  const last = before.trimEnd().split("\n").at(-1)!;
  const after = `${before.trimEnd()}${body}`;
  return {
    tool: "Edit",
    path: file,
    before,
    after,
    input: { file_path: join(session.worktree, file), old_string: last, new_string: `${last}${body.trimEnd()}`, replace_all: false },
  };
}

/**
 * Replays a session. Ephemeral subagents close shortly after Stop and remove their worktree immediately (exercising
 * interrupted/dropped checks mid-queue); persistent sessions wait for `ending` before SessionEnd.
 */
async function replayRealistic(
  session: RealisticSession,
  context: HookContext,
  env: Record<string, string>,
  stopped: () => void,
  ending: Promise<void>,
): Promise<void> {
  await hook(session, context, { hook_event_name: "SessionStart", source: "startup", model: "claude-sonnet-4-5" });
  await hook(session, context, { hook_event_name: "UserPromptSubmit", prompt_id: "prompt-1", prompt: "Implement and refine the modules." });
  for (let i = 0; i < session.editsCount; i += 1) {
    const e = editOf(session, i);
    const tool = { tool_name: e.tool, tool_use_id: `toolu_real_s${session.index}_${i}`, tool_input: e.input };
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
  if (session.ephemeral) {
    await delay(EPHEMERAL_CLOSE_MS);
    await hook(session, context, { hook_event_name: "SessionEnd", reason: "other" });
    await gitAsync(session.repo.main, env, "worktree", "remove", "--force", session.worktree);
    return;
  }
  await ending;
  await hook(session, context, { hook_event_name: "SessionEnd", reason: "other" });
}

interface RealisticRepetition {
  measured: Partial<Record<string, number>>;
  findings: string;
  findingLines: string[];
  load: number | null;
  /** Why the repetition failed (daemon crashes, failed hooks, leaked runtimes, or persistent sessions missing clean verdicts). */
  failures: string[];
}

async function runRealisticRepetition(
  o: RealisticOptions,
  launch: Launch,
  corpusDirs: ReadonlyMap<string, string>,
  loadWorkers: number,
  cleanups: Set<() => Promise<void>>,
): Promise<RealisticRepetition> {
  const root = realpathSync(mkdtempSync(join(process.platform === "win32" ? (process.env.TEMP ?? "C:\\Temp") : "/tmp", "rpr-")));
  let daemon: Daemon | undefined;
  const samplers: { stop: () => Promise<void> }[] = [];
  let burners: { stop: () => Promise<void> } | undefined;
  const cleanup = async (): Promise<void> => {
    if (burners !== undefined) await burners.stop();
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

    const tsKind: RepoKind = { key: "ts", corpusName: o.tsCorpus, packs: ["complexity", "javascript", "typescript"], language: "ts" };
    const rustKind: RepoKind = { key: "rust", corpusName: o.rustCorpus, packs: ["rust"], language: "rust" };
    // Split sessions ~2/3 on the larger TS repository and ~1/3 on the Rust repository (at least 1 each when K >= 2).
    const tsSessionCount = o.sessions === 1 ? 1 : Math.max(1, Math.round((o.sessions * 2) / 3));
    const rustSessionCount = o.sessions - tsSessionCount;
    const repos: BuiltRepo[] = [makeGitRepo(root, tsKind, corpusDirs.get(tsKind.corpusName)!, tsSessionCount, env)];
    if (rustSessionCount > 0) {
      repos.push(makeGitRepo(root, rustKind, corpusDirs.get(rustKind.corpusName)!, rustSessionCount, env));
    }
    await setUpRepositories(
      launch,
      env,
      repos.map((r) => ({ main: r.main, packs: r.kind.packs })),
    );
    const databasePath = join(rerailHome, "rerail.sqlite");

    daemon = await startDaemon(launch, env, root, rerailHome, repos[0]!.main);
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

    if (loadWorkers > 0) burners = startCpuBurners(loadWorkers);

    const context: HookContext = { env: { ...env, RERAIL_ENGINE_SOCKET: d.kernelSocketPath }, root, slots: new Slots(o.hooksAtOnce) };
    const sessions: RealisticSession[] = [];
    const addSessionsFor = (repo: BuiltRepo, count: number): void => {
      const ephemeralCount = Math.floor(count / 2);
      for (let i = 0; i < count; i += 1) {
        const ephemeral = i < ephemeralCount;
        sessions.push({
          index: sessions.length,
          id: crypto.randomUUID(),
          worktree: repo.worktrees[i]!,
          repo,
          ephemeral,
          // Ephemeral subagents perform one rapid burst (4 edits) and exit; persistent sessions perform --edits.
          editsCount: ephemeral ? Math.min(BURST_SIZE, o.edits) : o.edits,
          hooks: [],
          edits: [],
        });
      }
    };
    addSessionsFor(repos[0]!, tsSessionCount);
    if (repos[1] !== undefined) addSessionsFor(repos[1], rustSessionCount);

    const since = Date.now();
    let maxLoad: number | null = process.platform === "win32" ? null : loadavg()[0]!;
    const healthMs: number[] = [];
    const pids = new Set<number>();
    const healthSampler = every(HEALTH_EVERY_MS, async () => {
      try {
        const answer = await health(d);
        healthMs.push(answer.ms);
        pids.add(answer.pid);
        if (process.platform !== "win32") maxLoad = Math.max(maxLoad ?? 0, loadavg()[0]!);
      } catch (error) {
        failures.push(`/healthz: ${error instanceof Error ? error.message : String(error)}`);
      }
    });
    samplers.push(healthSampler);

    const { promise: ending, resolve: end } = Promise.withResolvers<void>();
    const stops = sessions.map(() => Promise.withResolvers<void>());
    const replays = Promise.allSettled(
      sessions.map((s, k) => replayRealistic(s, context, env, stops[k]!.resolve, ending).finally(stops[k]!.resolve)),
    );
    await Promise.all(stops.map((stop) => stop.promise));
    await healthSampler.stop();

    // Only persistent sessions wait for a bounded drain; ephemeral subagents already sent SessionEnd & deleted worktrees.
    const persistentEdits = sessions.filter((s) => !s.ephemeral).flatMap((s) => s.edits);
    await awaitChecks(databasePath, persistentEdits, since, o.drainMs, Math.min(o.drainMs, 15_000));
    const steady = await settledRss(d.pid);
    end();
    const replayed = await replays;
    for (const outcome of replayed) {
      if (outcome.status === "rejected") {
        failures.push(`a session failed: ${outcome.reason instanceof Error ? outcome.reason.message : String(outcome.reason)}`);
      }
    }
    if (burners !== undefined) {
      await burners.stop();
      burners = undefined;
    }
    await quiet(databasePath, 15_000);
    const closed = await fetch(`${d.origin}${DEV_CLOSE_UNUSED_RUNTIMES_PATH}`, {
      method: "POST",
      headers: { [DAEMON_ACCESS_HEADER]: d.accessToken },
    });
    if (!closed.ok) throw new Error(`${DEV_CLOSE_UNUSED_RUNTIMES_PATH} answered ${closed.status}: this daemon does not serve it`);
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

    const edits = sessions.flatMap((s) => s.edits);
    const checks = editChecks(databasePath, since);
    const v = verdicts(edits, checks);
    const persistentV = verdicts(persistentEdits, checks);
    if (persistentV.coverageGap > 0) {
      const gap = firstCoverageGapMessage(checks);
      failures.push(`${persistentV.coverageGap} of ${persistentEdits.length} persistent edits ended with a coverage gap${gap === undefined ? "" : ` (${gap})`}`);
    }
    if (persistentV.missing > 0) {
      failures.push(`${persistentV.missing} of ${persistentEdits.length} persistent edits have no clean verdict`);
    }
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
    const totalWorktrees = repos.reduce((sum, r) => sum + r.worktrees.length, 0);
    const measured: Partial<Record<string, number>> = {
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
      "rss-per-worktree": round((steady - idle) / Math.max(1, totalWorktrees), 2),
      "healthz-p95": round(percentile(healthMs, 95), 2),
      "store-bytes": storeBytes(rerailHome),
    };
    const gapMsg = firstCoverageGapMessage(checks);
    console.log(
      `  k=${sessions.length} (${sessions.filter((s) => s.ephemeral).length} ephemeral, loadWorkers=${loadWorkers}): ${edits.length} edits, ${v.missing} missing (${v.coverageGap} coverage-gap, ${v.interrupted} interrupted), ${v.overHookBudget} over-hook-budget; verdict-p95=${measured["verdict-p95"]} ms; rss-peak=${measured["rss-peak"]} MB${gapMsg === undefined ? "" : `; gap: ${gapMsg}`}`,
    );
    const allWorktrees = repos.flatMap((r) => r.worktrees);
    const found = findingLines(checks, allWorktrees, 0);
    const lines = found.lines.sort();
    return { measured, findings: findingsHash(lines), findingLines: lines, load: maxLoad, failures };
  } finally {
    cleanups.delete(cleanup);
    await cleanup();
  }
}

export function defaultLoadWorkers(): number {
  return Math.max(1, Math.floor(availableParallelism() / 2));
}

export const DEFAULT_REALISTIC_DRAIN_MS = PERSISTENT_DRAIN_MS;

/** Runs the realistic suite (quiet + loaded workloads) and appends its `rerail-perf/v1` records via `keep`. */
export async function runRealisticSuite(
  o: RealisticOptions,
  launch: Launch,
  context: Context,
  cleanups: Set<() => Promise<void>>,
  keep: (records: PerfRecord[]) => void,
): Promise<string[]> {
  const corpusCache = join(o.out, "corpora");
  const corpusDirs = new Map<string, string>();
  corpusDirs.set(o.tsCorpus, ensureGitCorpus(o.tsCorpus, corpusCache));
  if (o.sessions > 1) corpusDirs.set(o.rustCorpus, ensureGitCorpus(o.rustCorpus, corpusCache));

  const workloads: { name: string; loadWorkers: number }[] = [
    { name: `multi-repo-k${o.sessions}`, loadWorkers: 0 },
    ...(o.loadWorkers > 0 ? [{ name: `multi-repo-k${o.sessions}-loaded`, loadWorkers: o.loadWorkers }] : []),
  ];

  const allFailures: string[] = [];
  for (const w of workloads) {
    const started = Date.now();
    console.log(`perf ${REALISTIC_SUITE} ${w.name}:`);
    const runs: RealisticRepetition[] = [];
    const failures: string[] = [];
    try {
      for (let rep = 0; rep < o.repeats; rep += 1) {
        const repStarted = Date.now();
        const r = await runRealisticRepetition(o, launch, corpusDirs, w.loadWorkers, cleanups);
        runs.push(r);
        failures.push(...r.failures.map((f) => `${w.name} repetition ${rep}: ${f}`));
        mkdirSync(join(o.out, "findings"), { recursive: true });
        writeFileSync(join(o.out, "findings", `${REALISTIC_SUITE}-${w.name}-r${rep}.tsv`), r.findingLines.map((line) => `${line}\n`).join(""));
        console.log(`  ${w.name} repetition ${rep}: ${Math.round((Date.now() - repStarted) / 1000)} s, findings ${r.findings.slice(0, 12)} (${r.findingLines.length})`);
      }
    } catch (error) {
      failures.push(`${w.name}: ${error instanceof Error ? error.message : String(error)}`);
    }
    if (runs.length > 0) {
      const loads = runs.flatMap((r) => (r.load === null ? [] : [r.load]));
      const hashes = new Set(runs.map((r) => r.findings));
      const fields = {
        suite: REALISTIC_SUITE,
        workload: w.name,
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
    if (failures.length > 0) {
      allFailures.push(...failures);
      for (const failure of failures) console.error(`perf ${REALISTIC_SUITE} ${w.name} failed: ${failure}`);
    } else {
      console.log(`perf ${REALISTIC_SUITE} ${w.name}: ${Math.round((Date.now() - started) / 1000)} s`);
    }
  }
  return allFailures;
}
