// Joins planted-break writes, hook answers, SQLite daemon audits, and V8 Inspector IPC worker runs
// into per-write forensic records and overall latency/cause summaries.

import { relative, resolve } from "node:path";
import { normalizePosix } from "./daemon.mjs";
import { countSteers, toolEvent } from "./steers.mjs";

const fold = value => (process.platform === "win32" ? value.toLowerCase() : value);
const LANDING_ORDER = ["underWrite", "sameTurn", "laterTurn", "afterWindow", "never"];

function quantile(sorted, q) {
  if (sorted.length === 0) return null;
  const idx = Math.min(sorted.length - 1, Math.max(0, Math.ceil(sorted.length * q) - 1));
  return sorted[idx];
}

export function summarizeLatencies(values) {
  const sorted = values.filter(Number.isFinite).sort((a, b) => a - b);
  return {
    count: sorted.length,
    p50: quantile(sorted, 0.5),
    p95: quantile(sorted, 0.95),
    max: sorted.length > 0 ? sorted.at(-1) : null,
  };
}

function isQueueExpiryFailure(failure) {
  return failure?.code === "budget-exceeded" && /waited \d+ s for its turn behind/u.test(String(failure?.message ?? ""));
}

function isKilledBudgetFailure(failure) {
  return failure?.code === "budget-exceeded" && !isQueueExpiryFailure(failure);
}

function isBudgetFailure(failure) {
  return failure?.code === "budget-exceeded";
}

function relPath(checkout, filePath) {
  return normalizePosix(relative(resolve(checkout), resolve(filePath)));
}

function samePath(a, b) {
  return fold(normalizePosix(a)) === fold(normalizePosix(b));
}

function violationLine(v) {
  if (typeof v?.span?.startLine === "number") return v.span.startLine + 1;
  if (typeof v?.span?.start?.line === "number") return v.span.start.line;
  if (typeof v?.span?.line === "number") return v.span.line;
  if (typeof v?.line === "number") return v.line;
  return null;
}

function sameRoot(a, b) {
  return fold(normalizePosix(resolve(a))) === fold(normalizePosix(resolve(b)));
}

// The daemon timestamps both the audit and the IPC send. A sibling can finish first on the same file.
function matchWorkerRun(audit, rel, workerRuns, targetRuleId) {
  const candidates = workerRuns.filter(run => {
    if (!run.inputFiles?.some(path => samePath(path, rel))) return false;
    if (!sameRoot(run.root, audit.workspaceRoot)) return false;
    return run.startedAt >= audit.startedAt && run.startedAt <= (audit.finishedAt ?? Infinity);
  });
  const relevant = candidates.filter(run => run.ruleIds.includes(targetRuleId));
  const worker = relevant.sort((a, b) => a.startedAt - b.startedAt)[0] ?? null;
  const ruleSetCount = new Set(candidates.map(run => JSON.stringify(run.ruleIds))).size;
  return { worker, ruleSetCount };
}

function workerTimes(worker, audit, expired) {
  const end = worker?.finishedAt ?? null;
  const start = worker?.startedAt ?? null;
  const waitedUntil = start ?? (expired ? audit.finishedAt : null);
  return {
    queueWaitMs: waitedUntil === null ? null : Math.max(0, waitedUntil - audit.startedAt),
    execMs: start === null || end === null ? null : Math.max(0, end - start),
  };
}

// What a break's audits and the session's later writes to its file show.
function trailFacts(auditTrail, laterWrites) {
  return {
    expired: auditTrail.some(a => a.queueExpired),
    killedBudget: auditTrail.some(a => a.killedBudget),
    retriedClean: auditTrail.some(a => a.status === "completed" && !a.budgetExceeded && a.ruleFound),
    anyStarted: auditTrail.some(a => a.workerStartedAtMs !== null),
    anySuperseded: auditTrail.some(a => a.status === "superseded"),
    anyFailed: auditTrail.some(a => a.status === "failed"),
    anyRuleFound: auditTrail.some(a => a.ruleFound),
    appendWrites: laterWrites.filter(w => w.effect === "append").length,
  };
}

// Why an audited break never reached the agent: the first entry whose test holds.
const NEVER_REASONS = [
  [f => f.expired && !f.retriedClean && f.appendWrites === 0, "local-queue-expired-completed-no-retry"],
  [f => f.expired && !f.retriedClean && f.appendWrites > 0, "local-queue-expired-and-later-appends"],
  [f => f.killedBudget && !f.retriedClean, "local-worker-budget-killed-no-retry"],
  [f => f.anySuperseded && f.appendWrites > 0 && !f.anyRuleFound, "superseded-by-append-lost-base"],
  [f => f.anyRuleFound && f.appendWrites > 0, "finding-recorded-steer-dropped-on-append"],
  [f => f.anyRuleFound, "finding-recorded-never-delivered"],
  [f => f.anyFailed, "audit-failed-without-recovery"],
  [f => !f.anyStarted, "queued-never-started"],
];

function neverReason(facts, auditTrail, targetRuleId) {
  if (auditTrail.length === 0) return "never-audited";
  const reason = NEVER_REASONS.find(([holds]) => holds(facts));
  return reason ? reason[1] : `unsteered-other(${auditTrail.map(a => a.status).join("->") || targetRuleId})`;
}

// Whether the check that found the break finished after the write's own PostToolUse answer.
function finishedAfterPost(firstClean, postHook) {
  return firstClean && postHook?.finishedAtMs != null && firstClean.finishedAtMs != null && firstClean.finishedAtMs > postHook.finishedAtMs;
}

function lateCheckReason(firstClean) {
  return firstClean.queueWaitMs != null && firstClean.queueWaitMs > 250
    ? "queued-behind-busy-workers-finished-after-post-tool-use"
    : "check-exec-finished-after-post-tool-use";
}

function laterReason({ expired, killedBudget, retriedClean }, auditTrail, postHook) {
  if (expired && retriedClean) return "expired-then-retried-steered-later";
  if (killedBudget && retriedClean) return "killed-then-retried-steered-later";
  const firstClean = auditTrail.find(a => a.status === "completed" && a.ruleFound) ?? auditTrail[0];
  return finishedAfterPost(firstClean, postHook) ? lateCheckReason(firstClean) : "steered-later";
}

function classifyBreakReason({ landing, auditTrail, postHook, laterWrites, targetRuleId }) {
  if (landing === "own_answer") return "steered-in-own-answer";
  const facts = trailFacts(auditTrail, laterWrites);
  return landing === "never" ? neverReason(facts, auditTrail, targetRuleId) : laterReason(facts, auditTrail, postHook);
}

function collapseByWrite(lineRecords) {
  const byWrite = new Map();
  for (const row of lineRecords) {
    const key = `${row.s}\0${row.call}`;
    const prev = byWrite.get(key);
    if (!prev) {
      byWrite.set(key, { ...row, lines: [row.rules[0].line] });
      continue;
    }
    prev.lines.push(row.rules[0].line);
    if (LANDING_ORDER.indexOf(row.landed) > LANDING_ORDER.indexOf(prev.landed)) {
      prev.landed = row.landed;
      prev.delayS = row.delayS;
      prev.hook = row.hook;
    }
  }
  return [...byWrite.values()];
}

function deliveryBucket(landed) {
  return landed === "underWrite" ? "own_answer" : landed === "never" ? "never" : "later";
}

export function buildReport({
  client,
  scale,
  revision,
  t0Ms,
  windowS,
  hookFloorMs,
  hooks,
  writes,
  breaks,
  skippedBreaks,
  audits,
  workerRuns,
  daemonLog,
}) {
  const scored = countSteers(breaks, hooks, process.platform, writes, windowS);
  const writeRows = collapseByWrite(scored.breaks);
  const postByCall = new Map(hooks.filter(row => row.ev === "PostToolUse" && row.call).map(row => [`${row.s}\0${row.call}`, row]));

  const breakRecords = writeRows.map((row, index) => {
    const targetRuleId = row.rules[0].id;
    const targetLines = row.lines;
    const rel = relPath(row.checkout, row.path);
    const postHook = postByCall.get(`${row.s}\0${row.call}`) ?? null;
    const laterWrites = writes.filter(
      w => w.s === row.s && w.call !== row.call && w.atMs >= row.atMs && samePath(w.path, row.path),
    );
    const matchingAudits = audits.filter(a => {
      if (a.sessionId !== row.sessionId) return false;
      if (!sameRoot(a.workspaceRoot, row.checkout)) return false;
      if (!a.paths.some(p => samePath(p, rel))) return false;
      if (!a.ruleIds.includes(targetRuleId)) return false;
      if (a.startedAt < row.atMs - 2_000) return false;
      return true;
    });

    const auditTrail = matchingAudits.map(a => {
      const { worker, ruleSetCount } = matchWorkerRun(a, rel, workerRuns, targetRuleId);
      const queueExpired = a.failures.some(isQueueExpiryFailure);
      const killedBudget = a.failures.some(isKilledBudgetFailure);
      const budgetExceeded = a.failures.some(isBudgetFailure);
      const { queueWaitMs, execMs } = workerTimes(worker, a, queueExpired);
      const ruleFound = a.violations.some(
        v => v.ruleId === targetRuleId && samePath(v.path ?? "", rel) && (targetLines.includes(violationLine(v)) || targetLines.length === 0),
      );
      return {
        auditId: a.auditId,
        revision: a.revision,
        scope: a.scope,
        status: a.status,
        queueExpired,
        killedBudget,
        budgetExceeded,
        queuedAtMs: a.startedAt,
        queuedT: Math.round(a.startedAt - t0Ms) / 1000,
        ruleSetCount,
        workerRuleIds: worker?.ruleIds ?? [],
        workerFileCount: worker?.inputFiles.length ?? null,
        workerFinishedAtMs: worker?.finishedAt ?? null,
        workerStartedAtMs: worker?.startedAt ?? null,
        workerStartedT: worker ? Math.round(worker.startedAt - t0Ms) / 1000 : null,
        finishedAtMs: a.finishedAt,
        finishedT: a.finishedAt !== null ? Math.round(a.finishedAt - t0Ms) / 1000 : null,
        queueWaitMs,
        execMs,
        violationCount: a.violations.length,
        ruleFound,
        failureCodes: [...new Set(a.failures.map(f => f.code))],
        failureMessages: [...new Set(a.failures.map(f => f.message))].slice(0, 3),
      };
    });

    const primary = auditTrail[0] ?? null;
    const completedClean = auditTrail.find(a => a.status === "completed" && !a.budgetExceeded && a.ruleFound) ?? null;
    const display = completedClean ?? primary;
    const landing = deliveryBucket(row.landed);
    const reason = classifyBreakReason({ landing, auditTrail, postHook, laterWrites, targetRuleId });

    return {
      index: index + 1,
      session: row.s,
      sessionId: row.sessionId,
      call: row.call,
      rule: targetRuleId,
      lines: targetLines,
      checkout: row.checkout,
      relPath: rel,
      writeT: Math.round(row.t * 1000) / 1000,
      writeAtMs: row.atMs,
      postToolUseMs: postHook?.ms ?? null,
      postToolUseT: postHook?.t != null ? Math.round(postHook.t * 1000) / 1000 : null,
      queuedT: primary?.queuedT ?? null,
      queuedAtMs: primary?.queuedAtMs ?? null,
      ruleSetCount: display?.ruleSetCount ?? 0,
      workerRuleIds: display?.workerRuleIds ?? [],
      workerFileCount: display?.workerFileCount ?? null,
      workerFinishedAtMs: display?.workerFinishedAtMs ?? null,
      workerStartedT: display?.workerStartedT ?? null,
      workerStartedAtMs: display?.workerStartedAtMs ?? null,
      finishedT: display?.finishedT ?? null,
      finishedAtMs: display?.finishedAtMs ?? null,
      queueWaitMs: primary?.queueWaitMs ?? null,
      execMs: display?.execMs ?? null,
      landing,
      bucket: row.landed,
      laterEvent: landing === "later" ? { ...row.hook, delayS: row.delayS } : null,
      laterWrites: {
        total: laterWrites.length,
        appends: laterWrites.filter(w => w.effect === "append").length,
        replaces: laterWrites.filter(w => w.effect === "replace").length,
      },
      reason,
      audits: auditTrail,
    };
  });

  const nonDrainHooks = hooks.filter(h => !h.drain && h.s >= 0);
  const toolHooks = nonDrainHooks.filter(toolEvent);
  const byEvent = {};
  for (const ev of ["SessionStart", "UserPromptSubmit", "PreToolUse", "PostToolUse", "PostToolUseFailure", "Stop", "SessionEnd"]) {
    const subset = nonDrainHooks.filter(h => h.ev === ev);
    byEvent[ev] = { ...summarizeLatencies(subset.map(h => h.ms)), failed: subset.filter(h => !h.ok).length };
  }

  const plantedRules = new Set(breakRecords.map(b => b.rule));
  plantedRules.add("bandit-b101-assert-used");
  const localAudits = audits.filter(a => a.ruleIds.some(id => plantedRules.has(id)));
  const localExpiries = localAudits.filter(a => a.failures.some(isQueueExpiryFailure)).length;
  const localKilled = localAudits.filter(a => a.failures.some(isKilledBudgetFailure)).length;
  const localFailed = localAudits.filter(a => a.status === "failed").length;
  const localSuperseded = localAudits.filter(a => a.status === "superseded").length;

  const causeMix = {};
  for (const b of breakRecords) causeMix[b.reason] = (causeMix[b.reason] ?? 0) + 1;

  const skippedReasons = {};
  for (const s of skippedBreaks) {
    const key = s.reason ?? "unknown";
    skippedReasons[key] = (skippedReasons[key] ?? 0) + 1;
  }

  const ownAnswer = breakRecords.filter(b => b.landing === "own_answer").length;
  const later = breakRecords.filter(b => b.landing === "later").length;
  const never = breakRecords.filter(b => b.landing === "never").length;
  const sameTurn = breakRecords.filter(b => b.bucket === "sameTurn").length;
  const laterTurn = breakRecords.filter(b => b.bucket === "laterTurn").length;
  const afterWindow = breakRecords.filter(b => b.bucket === "afterWindow").length;

  return {
    client,
    scale,
    revision,
    hookFloorMs,
    toolHookLimitMs: hookFloorMs + 500,
    toolHooks: summarizeLatencies(toolHooks.map(h => h.ms)),
    stopHooks: byEvent.Stop,
    hooksByEvent: byEvent,
    totalHooks: nonDrainHooks.length,
    failedHooks: nonDrainHooks.filter(h => !h.ok).length,
    counts: {
      planted: breakRecords.length,
      skipped: skippedBreaks.length,
      skippedReasons,
      own_answer: ownAnswer,
      later,
      same_turn: sameTurn,
      later_turn: laterTurn,
      after_window: afterWindow,
      never,
    },
    perLineCounts: {
      planted: scored.breaks.length,
      own_answer: scored.counts.underWrite,
      later: scored.counts.sameTurn + scored.counts.laterTurn + (scored.counts.afterWindow ?? 0),
      never: scored.counts.never,
    },
    audits: {
      localTotal: localAudits.length,
      localExpiries,
      localKilled,
      localFailed,
      localSuperseded,
      checkoutExpiries: daemonLog.checkoutExpiries,
      slowStops: daemonLog.slowStops,
    },
    causeMix,
    breaks: breakRecords,
  };
}

export function formatSummaryTable(report) {
  const lines = [];
  const c = report.counts;
  lines.push(
    `=== ${report.client} (${report.scale}, rev ${report.revision}) ===`,
    `Hook floor: ${report.hookFloorMs} ms | Tool hook p50/p95/max: ${report.toolHooks.p50}/${report.toolHooks.p95}/${report.toolHooks.max} ms (limit ${report.toolHookLimitMs} ms) | Stop p95/max: ${report.stopHooks.p95}/${report.stopHooks.max} ms | Failed hooks: ${report.failedHooks}/${report.totalHooks}`,
    `Planted breaks (writes): ${c.planted} (skipped ${c.skipped}: ${JSON.stringify(c.skippedReasons)}) -> own_answer: ${c.own_answer}, later: ${c.later} (same_turn=${c.same_turn}, later_turn=${c.later_turn}, after_window=${c.after_window}), never: ${c.never}`,
    `Daemon audits (local): total=${report.audits.localTotal}, queue_expiries=${report.audits.localExpiries}, killed_budget=${report.audits.localKilled}, failed=${report.audits.localFailed}, superseded=${report.audits.localSuperseded} | checkout_expiries=${report.audits.checkoutExpiries}, slow_stops=${report.audits.slowStops}`,
    `Cause mix: ${JSON.stringify(report.causeMix)}`,
    "",
    "#  | s | rule | path                                     | writeT  | queuedT | startT  | endT    | qWaitMs | execMs | landing    | reason",
    "---|---|------|------------------------------------------|---------|---------|---------|---------|---------|--------|------------|-------",
  );
  for (const b of report.breaks) {
    const fmt = v => (v == null ? "-" : typeof v === "number" ? v.toFixed(1) : String(v));
    const fmtI = v => (v == null ? "-" : String(Math.round(v)));
    const shortRule = b.rule.includes("b101") ? "b101" : "ts";
    lines.push(
      `${String(b.index).padStart(2)} | ${b.session} | ${shortRule.padEnd(4)} | ${b.relPath.slice(0, 40).padEnd(40)} | ${fmt(b.writeT).padStart(7)} | ${fmt(b.queuedT).padStart(7)} | ${fmt(b.workerStartedT).padStart(7)} | ${fmt(b.finishedT).padStart(7)} | ${fmtI(b.queueWaitMs).padStart(7)} | ${fmtI(b.execMs).padStart(6)} | ${b.landing.padEnd(10)} | ${b.reason}`,
    );
  }
  return lines.join("\n");
}
