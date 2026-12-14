// Seeded-break, latency-sweep, and second-writer parity scenarios for benchmark/hook-latency.

import { randomUUID } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

import { runRerailPolicies } from "../../src/engine/index.js";
import {
  type AuditRow,
  cleanEnv,
  closeUnusedRuntimes,
  computeFileLocalQueueStats,
  createPythonWorktrees,
  type DaemonHandle,
  type HookInvocation,
  isCleanCompletedAudit,
  type LatencyStats,
  makeTempRoot,
  normalizeRoot,
  parseTimelinePhases,
  readEditAudits,
  removeDirWithRetry,
  resolveDefaultLocalWorkerCount,
  resolveLaunch,
  ROOT,
  round,
  runClaudeHook,
  setUpPackRepos,
  startDaemon,
  stopDaemon,
  summarizeHooksByEvent,
  toPosix,
} from "./harness.js";

/** Events on which Claude Code delivers additionalContext steers to the agent. */
const STEER_CAPABLE_EVENTS = new Set(["PreToolUse", "PostToolUse", "PostToolUseFailure", "Stop"]);

export interface SeededBreakOptions {
  sessions: number;
  turns: number;
  turnIntervalMs: number;
  seededBreaks: number;
  ruleId: string;
  packs: string[];
  timeline: boolean;
  localWorkers?: number | undefined;
  deadlineMs?: number | undefined;
  drainMs: number;
  keep: boolean;
}

export interface SeededBreakRecord {
  id: number;
  sessionIndex: number;
  sessionId: string;
  worktree: string;
  path: string;
  kind: "standalone" | "appended";
  turn: number;
  preStart: number;
  postStart: number;
  postEnd: number;
}

export interface SeededBreakOutcome {
  id: number;
  sessionIndex: number;
  path: string;
  kind: "standalone" | "appended";
  checkFinishedAt: number | null;
  steeredAtEvent: string | null;
  steeredHookIndex: number | null;
  steered: boolean;
  steeredAtFirstEvent: boolean;
  interveningEvents: string[];
  auditStatuses: string[];
}

export interface ScenarioResult {
  mode: "latency" | "seeded-breaks";
  sessions: number;
  turns: number;
  turnIntervalMs: number;
  workerCount: number;
  wallMs: number;
  seededBreaksTotal: number;
  seededBreaksNeverSteered: number;
  seededBreaksSteeredAtFirstEvent: number;
  fileLocalAudits: number;
  fileLocalExpiries: number;
  fileLocalFailed: number;
  fileLocalQueueWait: LatencyStats;
  fileLocalAuditDuration: LatencyStats;
  turnEndLatency: LatencyStats;
  hooksByEvent: Record<string, LatencyStats & { failed: number }>;
  failedHooks: number;
  openRuntimesAfterClose: number;
  timelinePhases: Record<string, { count: number; totalCpuS: number }>;
  breakOutcomes: SeededBreakOutcome[];
  daemonLogNotes: string[];
}

interface PlannedEdit {
  path: string;
  mode: "write" | "edit";
  content?: string;
  oldString?: string;
  newString?: string;
  breakKind?: "standalone" | "appended";
  breakId?: number;
}

function buildSessionPlans(
  sessionCount: number,
  turns: number,
  seededBreaks: number,
): { plans: PlannedEdit[][][]; totalBreaks: number } {
  // Distribute seeded breaks round-robin across sessions and turns 0..turns-2 so every break has at least
  // one subsequent turn or follow-up boundary to verify first-event steering.
  const breakSlots = new Map<string, { breakId: number; kind: "standalone" | "appended" }>();
  const maxBreakTurn = Math.max(1, turns - 1);
  let assigned = 0;
  for (let turn = 0; turn < maxBreakTurn && assigned < seededBreaks; turn += 1) {
    for (let s = 0; s < sessionCount && assigned < seededBreaks; s += 1) {
      assigned += 1;
      // Roughly 20% of breaks (4 of 21) receive a clean append on the next turn without fixing the assert.
      const kind: "standalone" | "appended" = assigned % 5 === 0 ? "appended" : "standalone";
      breakSlots.set(`${s}:${turn}`, { breakId: assigned, kind });
    }
  }

  const plans: PlannedEdit[][][] = [];
  for (let s = 0; s < sessionCount; s += 1) {
    const sessionTurns: PlannedEdit[][] = [];
    const pendingAppends = new Map<number, string>();
    for (let t = 0; t < turns; t += 1) {
      const edits: PlannedEdit[] = [];
      const appendPath = pendingAppends.get(t);
      if (appendPath !== undefined) {
        edits.push({
          path: appendPath,
          mode: "edit",
          oldString: "    return token",
          newString: "    # follow-up logging\n    extra = len(token)\n    return token + str(extra)",
        });
      }

      const slot = breakSlots.get(`${s}:${t}`);
      if (slot !== undefined) {
        const path = `app/feature_s${s}_t${t}.py`;
        edits.push({
          path,
          mode: "write",
          content: [
            `def verify_s${s}_t${t}(token: str) -> str:`,
            `    assert token != ""`,
            `    return token`,
            "",
          ].join("\n"),
          breakKind: slot.kind,
          breakId: slot.breakId,
        });
        if (slot.kind === "appended" && t + 1 < turns) {
          pendingAppends.set(t + 1, path);
        }
      } else if (edits.length === 0) {
        const path = `app/clean_s${s}_t${t}.py`;
        edits.push({
          path,
          mode: "write",
          content: [
            `def clean_s${s}_t${t}(value: int) -> int:`,
            `    if value < 0:`,
            `        raise ValueError("value must be non-negative")`,
            `    return value + ${t + 1}`,
            "",
          ].join("\n"),
        });
      }
      sessionTurns.push(edits);
    }
    plans.push(sessionTurns);
  }
  return { plans, totalBreaks: assigned };
}

function hookMentionsBreak(invocation: HookInvocation, path: string, ruleId: string): boolean {
  const normalized = toPosix(path);
  const text = invocation.additionalContext;
  if (text === "") return false;
  for (const line of text.split(/\r?\n/u)) {
    const posixLine = toPosix(line);
    if (posixLine.includes(normalized) && posixLine.includes(ruleId)) return true;
  }
  return false;
}

function evaluateBreakOutcome(
  brk: SeededBreakRecord,
  sessionHooks: readonly HookInvocation[],
  audits: readonly AuditRow[],
  ruleId: string,
): SeededBreakOutcome {
  const relPath = toPosix(brk.path);
  const matchingAudits = audits.filter(
    (audit) =>
      normalizeRoot(audit.workspaceRoot) === normalizeRoot(brk.worktree) &&
      audit.startedAt >= brk.preStart &&
      audit.paths.some((p) => p === relPath || p.endsWith(`/${relPath}`)) &&
      audit.ruleIds.includes(ruleId),
  );

  const findingAudit = matchingAudits.find(
    (audit) =>
      isCleanCompletedAudit(audit) &&
      audit.finishedAt !== null &&
      audit.violations.some((v) => v.ruleId === ruleId && toPosix(v.path ?? "") === relPath),
  );
  const checkFinishedAt = findingAudit?.finishedAt ?? null;

  let steeredHookIndex: number | null = null;
  for (let i = 0; i < sessionHooks.length; i += 1) {
    const h = sessionHooks[i]!;
    if (h.end < brk.postStart) continue;
    if (hookMentionsBreak(h, relPath, ruleId)) {
      steeredHookIndex = i;
      break;
    }
  }

  const steered = steeredHookIndex !== null;
  const steeredHook = steeredHookIndex !== null ? sessionHooks[steeredHookIndex]! : null;

  // T2: steered at the first steer-capable event after the check ended.
  // If check finished within PostToolUse itself, PostToolUse IS the first event.
  // Otherwise, no steer-capable event whose request started strictly after checkFinishedAt
  // may have returned before steeredHook without carrying this steer.
  const interveningEvents: string[] = [];
  if (checkFinishedAt !== null) {
    const endIdx = steeredHookIndex ?? sessionHooks.length;
    for (let i = 0; i < endIdx; i += 1) {
      const h = sessionHooks[i]!;
      if (!STEER_CAPABLE_EVENTS.has(h.event)) continue;
      if (h.start > checkFinishedAt) {
        interveningEvents.push(`${h.event}@t${h.turn}`);
      }
    }
  }

  const steeredAtFirstEvent = steered && checkFinishedAt !== null && interveningEvents.length === 0;

  return {
    id: brk.id,
    sessionIndex: brk.sessionIndex,
    path: relPath,
    kind: brk.kind,
    checkFinishedAt,
    steeredAtEvent: steeredHook === null ? null : `${steeredHook.event}@t${steeredHook.turn}`,
    steeredHookIndex,
    steered,
    steeredAtFirstEvent,
    interveningEvents,
    auditStatuses: matchingAudits.map((a) => `${a.status}${a.failures.length > 0 ? `(${a.failures[0]!.code})` : ""}`),
  };
}

export async function runHookLatencyScenario(
  mode: "latency" | "seeded-breaks",
  options: SeededBreakOptions,
): Promise<ScenarioResult> {
  const { launch } = resolveLaunch();
  const root = makeTempRoot(`rerail-hl-${mode}-`);
  const home = join(root, "home");
  const rerailHome = join(root, "rerail");
  const temp = join(root, "tmp");
  const transcripts = join(root, "transcripts");
  const storeDir = join(root, "store");
  for (const dir of [home, rerailHome, temp, transcripts, storeDir]) mkdirSync(dir, { recursive: true });
  writeFileSync(join(home, ".gitconfig"), "[user]\n\tname = Hook Latency\n\temail = bench@rerail.invalid\n");

  const extraEnv: Record<string, string> = {
    HOME: home,
    USERPROFILE: home,
    TMPDIR: temp,
    TEMP: temp,
    TMP: temp,
    BROWSER: "none",
    GIT_CONFIG_NOSYSTEM: "1",
    GIT_CONFIG_GLOBAL: join(home, ".gitconfig"),
    RERAIL_HOME: rerailHome,
    RERAIL_AUTOSTART: "0",
    RERAIL_DEVICE_SECRET_STORE: "file",
    RERAIL_MODIFY_PATH: "0",
    RERAIL_UPDATE_CHECK: "0",
    RERAIL_CONTENT_STORE_PATH: join(storeDir, "content.sqlite"),
  };
  if (options.timeline) extraEnv.RERAIL_TIMELINE = "1";
  if (options.localWorkers !== undefined) extraEnv.RERAIL_RR_LOCAL_WORKERS = String(options.localWorkers);
  if (options.deadlineMs !== undefined) extraEnv.RERAIL_RR_DEADLINE_MS = String(options.deadlineMs);

  const env = cleanEnv(extraEnv);
  const { main, worktrees } = createPythonWorktrees(root, options.sessions, env);
  await setUpPackRepos(launch, env, [{ main, packs: options.packs }]);
  const databasePath = join(rerailHome, "rerail.sqlite");

  let daemon: DaemonHandle | undefined;
  const startedWall = performance.now();
  try {
    daemon = await startDaemon(launch, env, root, rerailHome, main);
    const hookEnv = { ...env, RERAIL_ENGINE_SOCKET: daemon.kernelSocketPath };
    const since = Date.now();

    const breakTarget = mode === "seeded-breaks" ? options.seededBreaks : 0;
    const { plans, totalBreaks } = buildSessionPlans(options.sessions, options.turns, breakTarget);

    const sessionIds = Array.from({ length: options.sessions }, () => randomUUID());
    const hooksBySession: HookInvocation[][] = Array.from({ length: options.sessions }, () => []);
    const seededBreakRecords: SeededBreakRecord[] = [];
    const followUpReady = Promise.withResolvers<void>();

    // Launch all sessions, then wait for all turns to finish before releasing the follow-up delivery probe.
    const turnsDone = Array.from({ length: options.sessions }, () => Promise.withResolvers<void>());
    const sessionPromises = Array.from({ length: options.sessions }, (_, s) =>
      (async () => {
        const sessionId = sessionIds[s]!;
        const worktree = worktrees[s]!;
        const hooks = hooksBySession[s]!;
        const invoke = async (turn: number, input: Record<string, unknown>, toolName?: string, filePath?: string): Promise<HookInvocation> => {
          const res = await runClaudeHook({
            sessionId,
            worktree,
            transcriptDir: transcripts,
            env: hookEnv,
            turn,
            ...(toolName === undefined ? {} : { toolName }),
            ...(filePath === undefined ? {} : { filePath }),
            input,
          });
          hooks.push(res);
          return res;
        };

        // Stagger session starts across one turn interval so all sessions overlap realistically.
        const staggerMs = options.sessions > 1 ? Math.floor((s * options.turnIntervalMs) / options.sessions) : 0;
        if (staggerMs > 0) await delay(staggerMs);

        await invoke(0, { hook_event_name: "SessionStart", source: "startup", model: "claude-sonnet-4-5" });
        const sessionPlan = plans[s]!;
        for (let t = 0; t < sessionPlan.length; t += 1) {
          const turnStarted = performance.now();
          const promptId = `prompt-s${s}-t${t}`;
          await invoke(t, { hook_event_name: "UserPromptSubmit", prompt_id: promptId, prompt: `Turn ${t} edits.` });
          const edits = sessionPlan[t]!;
          for (let eIdx = 0; eIdx < edits.length; eIdx += 1) {
            const edit = edits[eIdx]!;
            const absPath = join(worktree, edit.path);
            const toolUseId = `toolu_hl_s${s}_t${t}_${eIdx}`;
            const toolName = edit.mode === "write" ? "Write" : "Edit";
            const beforeText = edit.mode === "edit" ? readFileSync(absPath, "utf8") : null;
            const afterText =
              edit.mode === "write"
                ? edit.content!
                : beforeText!.replace(edit.oldString!, edit.newString!);
            const toolInput =
              edit.mode === "write"
                ? { file_path: absPath, content: afterText }
                : { file_path: absPath, old_string: edit.oldString!, new_string: edit.newString!, replace_all: false };

            const pre = await invoke(
              t,
              { hook_event_name: "PreToolUse", tool_name: toolName, tool_use_id: toolUseId, tool_input: toolInput },
              toolName,
              edit.path,
            );
            mkdirSync(dirname(absPath), { recursive: true });
            writeFileSync(absPath, afterText);
            const toolResponse =
              edit.mode === "write"
                ? { type: "create", filePath: absPath, content: afterText, structuredPatch: [], originalFile: null }
                : {
                    filePath: absPath,
                    oldString: edit.oldString!,
                    newString: edit.newString!,
                    originalFile: beforeText!,
                    structuredPatch: [],
                    userModified: false,
                    replaceAll: false,
                  };
            const post = await invoke(
              t,
              {
                hook_event_name: "PostToolUse",
                tool_name: toolName,
                tool_use_id: toolUseId,
                tool_input: toolInput,
                tool_response: toolResponse,
              },
              toolName,
              edit.path,
            );
            if (edit.breakId !== undefined && edit.breakKind !== undefined) {
              seededBreakRecords.push({
                id: edit.breakId,
                sessionIndex: s,
                sessionId,
                worktree,
                path: edit.path,
                kind: edit.breakKind,
                turn: t,
                preStart: pre.start,
                postStart: post.start,
                postEnd: post.end,
              });
            }
          }
          await invoke(t, {
            hook_event_name: "Stop",
            prompt_id: promptId,
            stop_hook_active: false,
            last_assistant_message: `Completed turn ${t}.`,
          });
          const remaining = options.turnIntervalMs - (performance.now() - turnStarted);
          if (remaining > 0 && t + 1 < sessionPlan.length) await delay(remaining);
        }
        turnsDone[s]!.resolve();

        await followUpReady.promise;
        const readPath = join(worktree, "app", "__init__.py");
        const readToolId = `toolu_hl_s${s}_followup`;
        await invoke(
          sessionPlan.length,
          { hook_event_name: "PreToolUse", tool_name: "Read", tool_use_id: readToolId, tool_input: { file_path: readPath } },
          "Read",
        );
        await invoke(
          sessionPlan.length,
          {
            hook_event_name: "PostToolUse",
            tool_name: "Read",
            tool_use_id: readToolId,
            tool_input: { file_path: readPath },
            tool_response: { type: "text", filePath: readPath, content: readFileSync(readPath, "utf8") },
          },
          "Read",
        );
        await invoke(sessionPlan.length, { hook_event_name: "SessionEnd", reason: "other" });
      })(),
    );

    await Promise.all(turnsDone.map((d) => d.promise));

    // Wait until every break has a clean completed audit (or audits stay settled and unchanged for 3 s, so
    // pending owed retries after failed/expired attempts finish while non-retrying baselines exit promptly).
    const drainDeadline = Date.now() + options.drainMs;
    let lastSettledSignature = "";
    let settledSince = 0;
    while (Date.now() < drainDeadline) {
      const currentAudits = readEditAudits(databasePath, since);
      const localAudits = currentAudits.filter((a) => a.ruleIds.includes(options.ruleId));
      const allBreaksClean = seededBreakRecords.every((brk) =>
        localAudits.some(
          (a) =>
            normalizeRoot(a.workspaceRoot) === normalizeRoot(brk.worktree) &&
            a.startedAt >= brk.preStart &&
            isCleanCompletedAudit(a) &&
            a.finishedAt !== null &&
            a.paths.some((p) => p === toPosix(brk.path)),
        ),
      );
      const allBreaksSettled = seededBreakRecords.every((brk) =>
        localAudits.some(
          (a) =>
            normalizeRoot(a.workspaceRoot) === normalizeRoot(brk.worktree) &&
            a.startedAt >= brk.preStart &&
            a.finishedAt !== null &&
            a.status !== "superseded" &&
            a.paths.some((p) => p === toPosix(brk.path)),
        ),
      );
      const noneRunning = localAudits.every((a) => a.finishedAt !== null);
      if (allBreaksClean && noneRunning && localAudits.length > 0) break;
      if (allBreaksSettled && noneRunning && localAudits.length > 0) {
        const signature = localAudits.map((a) => `${a.auditId}:${a.status}:${a.finishedAt ?? ""}`).join("|");
        if (signature !== lastSettledSignature) {
          lastSettledSignature = signature;
          settledSince = Date.now();
        } else if (Date.now() - settledSince >= 3_000) {
          break;
        }
      } else {
        lastSettledSignature = "";
        settledSince = 0;
      }
      await delay(200);
    }

    followUpReady.resolve();
    await Promise.all(sessionPromises);

    const runEndAt = Date.now();
    await delay(300);
    const openRuntimesAfterClose = await closeUnusedRuntimes(daemon);

    const audits = readEditAudits(databasePath, since);
    const workerCount = options.localWorkers ?? (await resolveDefaultLocalWorkerCount(launch));
    const queueStats = computeFileLocalQueueStats(audits, options.ruleId, workerCount, runEndAt);

    const allHooks = hooksBySession.flat();
    const hooksByEvent = summarizeHooksByEvent(allHooks);
    const stopHooks = hooksByEvent.Stop ?? { count: 0, p50: 0, p95: 0, max: 0, failed: 0 };

    const breakOutcomes = seededBreakRecords
      .sort((a, b) => a.id - b.id)
      .map((brk) => evaluateBreakOutcome(brk, hooksBySession[brk.sessionIndex]!, audits, options.ruleId));

    const logText = readFileSync(daemon.logPath, "utf8");
    const hookStderrErrors = allHooks
      .filter((h) => h.stderr.includes("rerail hook:"))
      .map((h) => `${h.event}@t${h.turn}: ${h.stderr.trim().split(/\r?\n/u)[0] ?? ""}`)
      .slice(0, 5);
    const daemonLogNotes = [
      ...hookStderrErrors,
      ...logText
        .split(/\r?\n/u)
        .filter((line) => line.includes("waited ") || line.includes("could not") || line.includes("retireOutput") || line.includes("stopped"))
        .slice(0, 15),
    ];

    return {
      mode,
      sessions: options.sessions,
      turns: options.turns,
      turnIntervalMs: options.turnIntervalMs,
      workerCount,
      wallMs: round(performance.now() - startedWall),
      seededBreaksTotal: totalBreaks,
      seededBreaksNeverSteered: breakOutcomes.filter((b) => !b.steered).length,
      seededBreaksSteeredAtFirstEvent: breakOutcomes.filter((b) => b.steeredAtFirstEvent).length,
      fileLocalAudits: queueStats.localAudits,
      fileLocalExpiries: queueStats.expiries,
      fileLocalFailed: queueStats.failedAudits,
      fileLocalQueueWait: queueStats.queueWait,
      fileLocalAuditDuration: queueStats.auditDuration,
      turnEndLatency: { count: stopHooks.count, p50: stopHooks.p50, p95: stopHooks.p95, max: stopHooks.max },
      hooksByEvent,
      failedHooks: allHooks.filter((h) => h.status !== 0 || h.stderr.includes("Kernel request failed")).length,
      openRuntimesAfterClose,
      timelinePhases: options.timeline ? parseTimelinePhases(daemon.logPath) : {},
      breakOutcomes,
      daemonLogNotes,
    };
  } finally {
    if (daemon !== undefined) await stopDaemon(daemon);
    if (!options.keep) await removeDirWithRetry(root);
    else console.log(`  kept ${root}`);
  }
}

export interface SecondWriterResult {
  passed: boolean;
  daemonFindings: string[];
  freshFindings: string[];
  details: string;
}

/**
 * Verifies Rule 2: a second external process edits a watched file outside the hooks; findings after the next
 * boundary equal a fresh full analysis over the file.
 */
export async function runSecondWriterParity(options: Pick<SeededBreakOptions, "packs" | "ruleId" | "keep">): Promise<SecondWriterResult> {
  const { launch } = resolveLaunch();
  const root = makeTempRoot("rerail-hl-second-writer-");
  const home = join(root, "home");
  const rerailHome = join(root, "rerail");
  const temp = join(root, "tmp");
  const transcripts = join(root, "transcripts");
  const storeDir = join(root, "store");
  for (const dir of [home, rerailHome, temp, transcripts, storeDir]) mkdirSync(dir, { recursive: true });
  writeFileSync(join(home, ".gitconfig"), "[user]\n\tname = Second Writer\n\temail = bench@rerail.invalid\n");

  const env = cleanEnv({
    HOME: home,
    USERPROFILE: home,
    TMPDIR: temp,
    TEMP: temp,
    TMP: temp,
    BROWSER: "none",
    GIT_CONFIG_NOSYSTEM: "1",
    GIT_CONFIG_GLOBAL: join(home, ".gitconfig"),
    RERAIL_HOME: rerailHome,
    RERAIL_AUTOSTART: "0",
    RERAIL_DEVICE_SECRET_STORE: "file",
    RERAIL_MODIFY_PATH: "0",
    RERAIL_UPDATE_CHECK: "0",
    RERAIL_CONTENT_STORE_PATH: join(storeDir, "content.sqlite"),
  });

  const { main, worktrees } = createPythonWorktrees(root, 1, env, 10);
  await setUpPackRepos(launch, env, [{ main, packs: options.packs }]);
  const databasePath = join(rerailHome, "rerail.sqlite");
  const worktree = worktrees[0]!;
  let daemon: DaemonHandle | undefined;
  try {
    daemon = await startDaemon(launch, env, root, rerailHome, main);
    const hookEnv = { ...env, RERAIL_ENGINE_SOCKET: daemon.kernelSocketPath };
    const sessionId = randomUUID();
    const invoke = (turn: number, input: Record<string, unknown>) =>
      runClaudeHook({ sessionId, worktree, transcriptDir: transcripts, env: hookEnv, turn, input });

    await invoke(0, { hook_event_name: "SessionStart", source: "startup", model: "claude-sonnet-4-5" });
    await invoke(0, { hook_event_name: "UserPromptSubmit", prompt_id: "p0", prompt: "Create watched file." });

    const relPath = "app/watched.py";
    const absPath = join(worktree, relPath);
    const initial = "def check(x: int) -> int:\n    return x + 1\n";
    await invoke(0, {
      hook_event_name: "PreToolUse",
      tool_name: "Write",
      tool_use_id: "toolu_sw_0",
      tool_input: { file_path: absPath, content: initial },
    });
    writeFileSync(absPath, initial);
    await invoke(0, {
      hook_event_name: "PostToolUse",
      tool_name: "Write",
      tool_use_id: "toolu_sw_0",
      tool_input: { file_path: absPath, content: initial },
      tool_response: { type: "create", filePath: absPath, content: initial, structuredPatch: [], originalFile: null },
    });
    await invoke(0, { hook_event_name: "Stop", prompt_id: "p0", stop_hook_active: false, last_assistant_message: "Created." });

    // Second process edits watched file directly outside any hook, introducing a rule break.
    const sinceExternal = Date.now();
    const externalText = "def check(x: int) -> int:\n    assert x > 0\n    return x + 1\n";
    writeFileSync(absPath, externalText);

    // Next turn triggers source walk and repository-owned check of the external write.
    await invoke(1, { hook_event_name: "UserPromptSubmit", prompt_id: "p1", prompt: "Verify file." });
    await invoke(1, { hook_event_name: "Stop", prompt_id: "p1", stop_hook_active: false, last_assistant_message: "Verified." });

    // Drain until the external write audit completes.
    const deadline = Date.now() + 20_000;
    while (Date.now() < deadline) {
      const audits = readEditAudits(databasePath, sinceExternal);
      if (audits.some((a) => isCleanCompletedAudit(a) && a.paths.includes(relPath) && a.ruleIds.includes(options.ruleId))) break;
      await delay(200);
    }

    await invoke(1, { hook_event_name: "SessionEnd", reason: "other" });

    const audits = readEditAudits(databasePath, sinceExternal).filter(
      (a) => isCleanCompletedAudit(a) && a.paths.includes(relPath) && a.ruleIds.includes(options.ruleId),
    );
    const daemonFindings = [
      ...new Set(
        audits.flatMap((a) =>
          a.violations
            .filter((v) => v.ruleId === options.ruleId && toPosix(v.path ?? "") === relPath)
            .map((v) => `${v.ruleId}:${toPosix(v.path ?? "")}:${(v.span?.startLine ?? 0) + 1}`),
        ),
      ),
    ].sort();

    // Fresh full analysis of the same rule over the file on disk.
    const policyPath = join(ROOT, "packs", "python", "rules", `${options.ruleId}.rerail`);
    const freshOutcome = await runRerailPolicies({ root: worktree, policies: [policyPath], inputFiles: [relPath] });
    if (freshOutcome.status !== "completed") {
      return {
        passed: false,
        daemonFindings,
        freshFindings: [],
        details: `fresh analysis did not complete: ${freshOutcome.status}`,
      };
    }
    const freshFindings = [
      ...new Set(freshOutcome.findings.map((f) => `${f.policy}:${toPosix(f.path)}:${f.line}`)),
    ].sort();

    const passed = JSON.stringify(daemonFindings) === JSON.stringify(freshFindings) && freshFindings.length > 0;
    return {
      passed,
      daemonFindings,
      freshFindings,
      details: passed
        ? `daemon findings matched fresh analysis (${freshFindings.join(", ")})`
        : `mismatch: daemon=[${daemonFindings.join(", ")}] vs fresh=[${freshFindings.join(", ")}]`,
    };
  } finally {
    if (daemon !== undefined) await stopDaemon(daemon);
    if (!options.keep) await removeDirWithRetry(root);
    else console.log(`  kept ${root}`);
  }
}
