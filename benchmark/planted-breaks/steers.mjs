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

// The hook's answer as JSON, wrapped so that a body of `null` still reads as parsed.
function parsedAnswer(body) {
  try {
    return { answer: JSON.parse(body) };
  } catch {
    return undefined;
  }
}

// Whether a SessionStart answer opens with Rerail's start note; undefined for any other answer.
function startNote(answer, event) {
  const output = answer?.hookSpecificOutput;
  const context = output?.additionalContext ?? answer?.additionalContext;
  if (event !== "SessionStart" || (output?.hookEventName ?? event) !== event || typeof context !== "string") return undefined;
  return /^Rerail (?:is on (?:in this repo|here, but this repo)|runs none of the rules of the repository)\b/mu.test(context);
}

function answerTexts(answer) {
  const output = answer?.hookSpecificOutput;
  return [
    output?.additionalContext,
    answer?.additionalContext,
    answer?.systemMessage,
    answer?.decision === "block" ? answer.reason : undefined,
  ];
}

function answerFields(answer, event, fields) {
  const note = startNote(answer, event);
  if (note !== undefined) fields.startNote = note;
  const findings = answerTexts(answer).flatMap(steerFindings);
  return findings.length ? { ...fields, findings } : fields;
}

export function hookFindingFields(body, ok, event) {
  const fields = event === "SessionStart" ? { startNote: false } : {};
  if (!ok || !/additionalContext|systemMessage|"reason"/u.test(body)) return fields;
  const parsed = parsedAnswer(body);
  return parsed ? answerFields(parsed.answer, event, fields) : fields;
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

// Whether the answer came in the break's own turn, before that turn's Stop.
function inTurn(answer, broken, stop) {
  return answer.turn != null && answer.turn === broken.turn && (!stop || order(answer, stop) <= 0);
}

function landedBucket(answer, broken, stop, windowS) {
  if (answer.t >= windowS) return "afterWindow";
  if (!inTurn(answer, broken, stop)) return "laterTurn";
  return answer.ev === "PostToolUse" && answer.call === broken.call ? "underWrite" : "sameTurn";
}

function landing(broken, answer, stop, windowS) {
  if (!answer) return { ...broken, landed: "never", delayS: null, hook: null };
  const { ev: event, call, turn, t, finishedAtMs } = answer;
  return {
    ...broken,
    landed: landedBucket(answer, broken, stop, windowS),
    delayS: Math.round((t - broken.t) * 1000) / 1000,
    hook: { event, call: call ?? null, turn: turn ?? null, t, atMs: finishedAtMs ?? null },
  };
}

// Replaced files and the answers that can carry findings, in the order they happened.
function timelineOf(hooks, writes) {
  return [
    ...(writes ?? []).filter(row => row.effect === "replace"),
    ...hooks.filter(row => row.ok && (toolEvent(row) || row.ev === "Stop" || row.ev === "UserPromptSubmit")),
  ].sort(order);
}

// The one break a finding names among those whose file no later write replaced, else undefined.
function matchedBreak({ match, replaced, platform }, row, finding) {
  const candidates = match(row, finding).filter(broken => {
    const replacement = replaced.get(locations(broken.path, broken, platform)[0]);
    return !replacement || order(replacement, broken) < 0;
  });
  return candidates.length === 1 ? candidates[0] : undefined;
}

// Records the row as the first answer of each break of its own session that its findings name.
function takeFindings(state, row) {
  for (const finding of row.findings ?? []) {
    const broken = matchedBreak(state, row, finding);
    if (broken && broken.s === row.s && !state.first.has(broken)) state.first.set(broken, row);
  }
}

// Each break's first answer naming it, and each turn's first Stop.
function firstAnswers(expected, hooks, writes, platform) {
  const state = { match: indexBreaks(expected, platform), replaced: new Map(), first: new Map(), platform };
  const stops = new Map();
  for (const row of timelineOf(hooks, writes)) {
    if (row.effect === "replace") {
      state.replaced.set(locations(row.path, row, platform)[0], row);
      continue;
    }
    if (row.ev === "Stop" && !stops.has(turnOf(row))) stops.set(turnOf(row), row);
    takeFindings(state, row);
  }
  return { first: state.first, stops };
}

export function countSteers(breaks, hooks, platform, writes = null, windowS = Infinity) {
  const expected = breaks.flatMap(broken => broken.rules.map(rule => ({ ...broken, rules: [rule] })));
  const { first, stops } = firstAnswers(expected, hooks, writes, platform);
  const records = expected.map(broken => landing(broken, first.get(broken), stops.get(turnOf(broken)), windowS));
  const counts = { underWrite: 0, sameTurn: 0, laterTurn: 0, ...(windowS < Infinity ? { afterWindow: 0 } : {}), never: 0 };
  for (const row of records) counts[row.landed] += 1;
  return { counts, breaks: records };
}
