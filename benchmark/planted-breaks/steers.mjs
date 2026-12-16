// Parses steered findings from hook answers and classifies every planted break's landing bucket.

import { posix, win32 } from "node:path";

export function steerFindings(text) {
  if (typeof text !== "string") return [];
  const findings = [];
  const line = /^- `([^`\r\n]+)`[^\r\n]*?\[([\w.:/@-]+)\][ \t]*$/gmu;
  for (const [, location, rule] of text.matchAll(line)) {
    const place = /^(.*?):(\d+)(?::\d+)?$/u.exec(location);
    findings.push({ path: place?.[1] ?? location, line: place ? Number(place[2]) : null, rule });
  }
  return findings;
}

export function hookFindingFields(body, ok, event) {
  const fields = event === "SessionStart" ? { startNote: false } : {};
  if (!ok || !/additionalContext|systemMessage|"reason"/u.test(body)) return fields;
  let answer;
  try {
    answer = JSON.parse(body);
  } catch {
    return fields;
  }
  const output = answer?.hookSpecificOutput;
  const context = output?.additionalContext ?? answer?.additionalContext;
  if (event === "SessionStart" && (output?.hookEventName ?? event) === event && typeof context === "string") {
    fields.startNote = /^Rerail (?:is on (?:in this repo|here, but this repo)|runs none of the rules of the repository)\b/mu.test(context);
  }
  const texts = [
    output?.additionalContext,
    answer?.additionalContext,
    answer?.systemMessage,
    answer?.decision === "block" ? answer.reason : undefined,
  ];
  const findings = texts.flatMap(steerFindings);
  return findings.length ? { ...fields, findings } : fields;
}

function locations(path, hook, platform) {
  const p = platform === "win32" ? win32 : posix;
  const normal = value => (platform === "win32" ? p.normalize(value).toLowerCase() : p.normalize(value));
  if (p.isAbsolute(path)) return [normal(path)];
  return [...new Set([hook.cwd, hook.checkout].filter(Boolean).map(root => normal(p.resolve(root, path))))];
}

const keyOf = (rule, line, path) => `${rule}\0${line}\0${path}`;
const turnOf = row => `${row.s}\0${row.turn}`;
const order = (a, b) => (a.order != null && b.order != null ? a.order - b.order : a.t - b.t);
export const toolEvent = row => ["PreToolUse", "PostToolUse", "PostToolUseFailure"].includes(row.ev);

function indexBreaks(breaks, platform) {
  const byLocation = new Map();
  for (const broken of breaks) {
    const [path] = locations(broken.path, broken, platform);
    const { id, line } = broken.rules[0];
    const key = keyOf(id, line, path);
    const rows = byLocation.get(key) ?? [];
    rows.push(broken);
    byLocation.set(key, rows);
  }
  return (hook, finding) =>
    Number.isInteger(finding.line)
      ? locations(finding.path, hook, platform)
          .flatMap(path => byLocation.get(keyOf(finding.rule, finding.line, path)) ?? [])
          .filter(broken => order(broken, hook) <= 0)
      : [];
}

function landing(broken, answer, stop, windowS) {
  if (!answer) return { ...broken, landed: "never", delayS: null, hook: null };
  const { ev: event, call, turn, t, finishedAtMs } = answer;
  const inTurn = turn != null && turn === broken.turn && (!stop || order(answer, stop) <= 0);
  const underWrite = event === "PostToolUse" && call === broken.call;
  const landed = t >= windowS ? "afterWindow" : !inTurn ? "laterTurn" : underWrite ? "underWrite" : "sameTurn";
  return {
    ...broken,
    landed,
    delayS: Math.round((t - broken.t) * 1000) / 1000,
    hook: { event, call: call ?? null, turn: turn ?? null, t, atMs: finishedAtMs ?? null },
  };
}

export function countSteers(breaks, hooks, platform, writes = null, windowS = Infinity) {
  const expected = breaks.flatMap(broken => broken.rules.map(rule => ({ ...broken, rules: [rule] })));
  const match = indexBreaks(expected, platform);
  const first = new Map();
  const stops = new Map();
  const replaced = new Map();
  const timeline = [
    ...(writes ?? []).filter(row => row.effect === "replace"),
    ...hooks.filter(row => row.ok && (toolEvent(row) || row.ev === "Stop" || row.ev === "UserPromptSubmit")),
  ].sort(order);
  for (const row of timeline) {
    if (row.effect === "replace") {
      replaced.set(locations(row.path, row, platform)[0], row);
      continue;
    }
    if (row.ev === "Stop" && !stops.has(turnOf(row))) stops.set(turnOf(row), row);
    for (const finding of row.findings ?? []) {
      const candidates = match(row, finding).filter(broken => {
        const replacement = replaced.get(locations(broken.path, broken, platform)[0]);
        return !replacement || order(replacement, broken) < 0;
      });
      if (candidates.length !== 1) continue;
      const [broken] = candidates;
      if (broken.s === row.s && !first.has(broken)) first.set(broken, row);
    }
  }
  const records = expected.map(broken => landing(broken, first.get(broken), stops.get(turnOf(broken)), windowS));
  const counts = { underWrite: 0, sameTurn: 0, laterTurn: 0, ...(windowS < Infinity ? { afterWindow: 0 } : {}), never: 0 };
  for (const row of records) counts[row.landed] += 1;
  return { counts, breaks: records };
}
