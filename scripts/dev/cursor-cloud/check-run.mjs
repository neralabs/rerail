#!/usr/bin/env node
// Checks what a run of .github/workflows/cursor-cloud.yml recorded (docs/cursor-cloud-agents-prd.md, "Pre-merge test
// plan"): run-agent.mjs's output folder, with the artifacts the agent's VM left (log-hook.sh copies them). It prints one
// line per check, PASS or FAIL with its evidence, writes them to `check.txt` in that folder (and the job's summary on
// GitHub), and exits 1 when an enforced check failed.
//
//   node --disable-warning=ExperimentalWarning scripts/dev/cursor-cloud/check-run.mjs <run-agent.mjs's --out>
//
// The steer check is reported, not enforced, until CC-8 is fixed: RERAIL_CLOUD_ENFORCE_STEER=1 enforces it (the
// workflow sets it). What the model writes, such as whether it quotes the steer, is only ever reported.
import { appendFileSync, copyFileSync, existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { fileURLToPath } from "node:url";

/** The rule ci-vm.sh plants, its message, and the file the test's prompts make break it. */
const RULE = "cloud-ci-marker";
const RULE_MESSAGE = "No CLOUD_CI_MARKER in TypeScript.";
const EDITED = "cloud-ci/greet.ts";

/** The Cursor project command files `rerail start --cursor-cloud` writes, read from `src/harness/rerail-commands.ts`. */
function expectedCommands() {
  const source = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..", "src", "harness", "rerail-commands.ts"), "utf8");
  const block = source.match(/export const RERAIL_COMMANDS[^=]*=\s*\[([\s\S]*?)\];/u)?.[1] ?? "";
  const names = [...block.matchAll(/\{\s*name:\s*"([^"]+)"/gu)].map(match => `${match[1]}.md`);
  if (names.length === 0) throw new Error("check-run.mjs could not read RERAIL_COMMANDS from src/harness/rerail-commands.ts");
  return names;
}

const ENFORCE_STEER = process.env.RERAIL_CLOUD_ENFORCE_STEER === "1";
/**
 * Why the project-command checks do not apply, when the journey runs a candidate older than the first core release that
 * writes `.cursor/commands/` (journeys/support/candidate-features.ts): run-agent.mjs then sends no `/rerail` turn.
 */
const SKIP_PROJECT_COMMANDS = process.env.RERAIL_CLOUD_SKIP_PROJECT_COMMANDS || undefined;

const out = process.argv[2];
if (out === undefined || !existsSync(out)) {
  console.error("usage: check-run.mjs <run-agent.mjs's --out folder>");
  process.exit(64);
}

/** @type {{ status: "PASS" | "FAIL", enforced: boolean, name: string, evidence: string }[]} */
const results = [];

function check(name, pass, evidence, enforced = true) {
  results.push({ status: pass ? "PASS" : "FAIL", enforced, name, evidence });
}

function report(name, evidence) {
  results.push({ status: "INFO", enforced: false, name, evidence });
}

function readText(path) {
  return existsSync(path) ? readFileSync(path, "utf8") : undefined;
}

/** The folder log-hook.sh copied, wherever the artifact download put it under `artifacts/`. */
function findVmFolder(root) {
  if (!existsSync(root)) return undefined;
  for (const entry of readdirSync(root, { withFileTypes: true })) {
    if (!entry.isDirectory()) continue;
    const path = join(root, entry.name);
    if (entry.name === "rerail-cloud-ci") return path;
    const found = findVmFolder(path);
    if (found !== undefined) return found;
  }
  return undefined;
}

/** The hook payloads log-hook.sh logged, each with the time it came; a line that is no JSON is counted, not read. */
function readPayloads(vm) {
  const text = vm === undefined ? undefined : readText(join(vm, "cursor-hook-payloads.jsonl"));
  if (text === undefined) return undefined;
  const payloads = [];
  let unreadable = 0;
  for (const line of text.split("\n")) {
    if (line.trim() === "") continue;
    try {
      const { at, payload } = JSON.parse(line);
      payloads.push({ at, ...payload });
    } catch {
      unreadable += 1;
    }
  }
  return { payloads, unreadable };
}

/**
 * Rerail's database as the VM left it, opened from a copy: the database and its WAL only, so SQLite rebuilds the WAL's
 * index from the WAL's own frames rather than trust an index copied at another moment.
 */
function readDatabase(vm) {
  if (vm === undefined || !existsSync(join(vm, "rerail.sqlite"))) return undefined;
  const scratch = mkdtempSync(join(tmpdir(), "cloud-ci-check-"));
  try {
    for (const name of ["rerail.sqlite", "rerail.sqlite-wal"]) {
      if (existsSync(join(vm, name))) copyFileSync(join(vm, name), join(scratch, name));
    }
    return queryDatabase(join(scratch, "rerail.sqlite"));
  } catch (error) {
    // log-hook.sh copies the files while the daemon may write them: a torn copy is reported, not a crash.
    return { error: `rerail.sqlite could not be read: ${error.message}` };
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

function queryDatabase(path) {
  const db = new DatabaseSync(path);
  try {
    const events = db.prepare("SELECT sequence, session_id, kind, payload_json FROM events ORDER BY sequence").all()
      .map(row => ({ sequence: row.sequence, sessionId: row.session_id, kind: row.kind, payload: parseJson(row.payload_json) }));
    const sessions = db.prepare("SELECT session_id, host FROM sessions").all();
    const violations = db.prepare("SELECT session_id, violations_json FROM audits").all()
      .flatMap(row => (parseJson(row.violations_json) ?? []).map(violation => ({ sessionId: row.session_id, ...violation })));
    return { events, sessions, violations };
  } finally {
    db.close();
  }
}

/** Why the database can't be checked, or undefined when it can. */
function databaseProblem(db) {
  return db === undefined ? "no rerail.sqlite in the artifacts" : db.error;
}

/** Why the payload log and the database can't be checked together, or undefined when they can. */
function inputsProblem(log, db) {
  return log === undefined ? "no cursor-hook-payloads.jsonl in the artifacts" : databaseProblem(db);
}

function parseJson(text) {
  try {
    return JSON.parse(text);
  } catch {
    return undefined;
  }
}

/**
 * The steers Rerail's session ledgers hold (`delivery` entries) for the rule, as log-hook.sh copied the ledgers. A file
 * copied again while Cursor uploaded it comes back twice, the older as `<name>.<time>.<id>.conflict.jsonl`: only the
 * latest copy counts.
 */
function readLedgerSteers(vm) {
  if (vm === undefined) return [];
  return readdirSync(vm).filter(name => name.startsWith("ledger-") && name.endsWith(".jsonl") && !name.endsWith(".conflict.jsonl"))
    .flatMap(name => readFileSync(join(vm, name), "utf8").split("\n").map(parseJson))
    .filter(entry => entry?.type === "delivery" && entry.delivery?.ruleIds?.includes(RULE))
    .map(entry => entry.delivery);
}

/** The published candidate the run set up (ci-vm.sh --candidate), or undefined for a build of the checkout. */
const CANDIDATE = process.env.RERAIL_CLOUD_CANDIDATE || undefined;

/** The steps of the mode the run asked for: the `step "…"` names inside ci-vm.sh's candidate_start or build_start. */
function setupSteps() {
  const script = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "ci-vm.sh"), "utf8");
  const mode = CANDIDATE === undefined ? "build_start" : "candidate_start";
  const body = script.match(new RegExp(`^${mode}\\(\\) \\{\\n([\\s\\S]*?)^\\}`, "mu"))?.[1] ?? "";
  return [...body.matchAll(/^\s+step "([^"]+)"/gmu)].map(match => match[1]);
}

const isWriteOfEdited = payload => payload.tool_name === "Write" && String(payload.tool_input?.file_path ?? "").endsWith(`/${EDITED}`);
const short = (text, length = 120) => (text.length > length ? `${text.slice(0, length)}…` : text).replaceAll("\n", "⏎");

function checkHooks(log) {
  if (log === undefined) return check("hooks", false, "no cursor-hook-payloads.jsonl in the artifacts: Cursor ran no hook of the Build's once set-up was ready, or the artifacts were not downloaded");
  const counts = Object.entries(Object.groupBy(log.payloads, payload => payload.hook_event_name ?? "?"))
    .map(([event, list]) => `${event} ${list.length}`).join(", ");
  const pre = log.payloads.filter(payload => payload.hook_event_name === "preToolUse" && isWriteOfEdited(payload));
  const post = log.payloads.filter(payload => payload.hook_event_name === "postToolUse" && isWriteOfEdited(payload));
  const unreadable = log.unreadable === 0 ? "" : `; ${log.unreadable} unreadable line(s)`;
  check("hooks", pre.length > 0 && post.length > 0,
    `Write of ${EDITED}: preToolUse ${pre.length}, postToolUse ${post.length} (at ${pre.map(payload => payload.at).join(", ") || "-"}); every event: ${counts}${unreadable}`);
}

/** Whether the first `user-prompt` is the CC-6 placeholder, after the session's start and before any call. */
function placeholderFirst(placeholder, starts, firstCall) {
  if (placeholder?.payload?.captured !== false || starts.length === 0) return false;
  return placeholder.sequence > starts[0].sequence && (firstCall === undefined || placeholder.sequence < firstCall.sequence);
}

function checkSession(agentId, db) {
  const problem = databaseProblem(db);
  if (problem !== undefined) return check("session", false, problem);
  const session = db.sessions.find(row => row.session_id === agentId);
  const others = db.sessions.filter(row => row.session_id !== agentId).map(row => row.session_id);
  const events = db.events.filter(event => event.sessionId === agentId);
  const starts = events.filter(event => event.kind === "session-start");
  const firstCall = events.find(event => event.kind === "call");
  const placeholder = events.find(event => event.kind === "user-prompt");
  const recorded = session === undefined ? "not recorded" : `host ${session.host}`;
  const otherText = others.length === 0 ? "" : `; other sessions: ${others.join(", ")}`;
  check("session", session?.host === "cursor" && starts.length === 1 && placeholderFirst(placeholder, starts, firstCall) && firstCall !== undefined,
    `session ${agentId}: ${recorded}, ${events.length} events; session-start ×${starts.length} (${sequences(starts)})`
    + `; first user-prompt #${placeholder?.sequence ?? "-"} captured=${placeholder?.payload?.captured}; first call #${firstCall?.sequence ?? "-"}${otherText}`);
}

/** The events' sequence numbers, `#2, #5`, or `-`. */
function sequences(events) {
  return events.length === 0 ? "-" : events.map(event => `#${event.sequence}`).join(", ");
}

function checkWrites(log, db) {
  const problem = inputsProblem(log, db);
  if (problem !== undefined) return check("writes", false, problem);
  const writes = log.payloads.filter(payload => payload.hook_event_name === "preToolUse" && payload.tool_name === "Write");
  const recorded = (payload, kind) => db.events.some(event => event.kind === kind && event.sessionId === payload.conversation_id
    && event.payload?.toolCallId === payload.tool_use_id && event.payload?.toolName === "Write");
  const missing = writes.flatMap(payload => ["call", "result"].filter(kind => !recorded(payload, kind))
    .map(kind => `${kind} of ${short(String(payload.tool_use_id ?? "(no tool_use_id)"), 60)}`));
  check("writes", writes.length > 0 && missing.length === 0,
    `${writes.length} logged Write(s); ${missing.length === 0 ? "each has its call and result" : `missing: ${missing.join("; ")}`}`);
}

function checkTurnTwo(agentId, log, db) {
  const problem = inputsProblem(log, db);
  if (problem !== undefined) return check("turn 2", false, problem);
  const submitted = log.payloads.filter(payload => payload.hook_event_name === "beforeSubmitPrompt" && typeof payload.prompt === "string");
  const prompts = db.events.filter(event => event.sessionId === agentId && event.kind === "user-prompt");
  const placeholders = prompts.filter(event => event.payload?.captured === false);
  const captured = prompts.filter(event => event.payload?.captured !== false);
  const matched = captured.filter(event => submitted.some(payload => payload.prompt === event.payload?.text));
  const starts = db.events.filter(event => event.sessionId === agentId && event.kind === "session-start").length;
  check("turn 2", submitted.length > 0 && matched.length > 0 && starts === 1 && placeholders.length === 1,
    `beforeSubmitPrompt ×${submitted.length}; user-prompt with the prompt's text ×${matched.length}`
    + ` (${sequences(matched)}: "${short(String(matched[0]?.payload?.text ?? ""), 60)}"); placeholders ×${placeholders.length}; session-start ×${starts}`);
}

function checkSetup(vm) {
  const times = vm === undefined ? undefined : readText(join(vm, "times.txt"));
  if (times === undefined) return check("set-up", false, "no times.txt in the artifacts");
  const boots = times.split(/^(?=--- boot )/mu).filter(section => section.startsWith("--- boot "));
  const last = boots.at(-1) ?? "";
  const done = name => new RegExp(`^\\d\\d:\\d\\d:\\d\\d ${name.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&")}: \\d+ s$`, "mu").test(last);
  const steps = setupSteps();
  const missing = steps.filter(name => !done(name));
  const failed = last.split("\n").filter(line => line.includes(", failed with exit"));
  const ready = /^\d\d:\d\d:\d\d ready$/mu.test(last);
  check("set-up", missing.length === 0 && ready,
    `${boots.length} boot(s), the last: ${last.split("\n")[0].replace("--- boot ", "")}; ${steps.length - missing.length}/${steps.length} steps done`
    + `${missing.length === 0 ? "" : ` (not: ${missing.join(", ")})`}${failed.length === 0 ? "" : `; ${failed.join("; ")}`}; ready: ${ready ? "yes" : "no"}`);
}

/** The last boot's section of times.txt, or undefined when the VM left none. */
function lastBoot(vm) {
  const times = vm === undefined ? undefined : readText(join(vm, "times.txt"));
  return times?.split(/^(?=--- boot )/mu).filter(section => section.startsWith("--- boot ")).at(-1);
}

/** For a published candidate: the Rerail the VM set up (its `version:` line, "rerail <version>") is that candidate. */
function checkVersion(vm) {
  if (CANDIDATE === undefined) return;
  const line = lastBoot(vm)?.match(/^version: (.*)$/mu)?.[1];
  if (line === undefined) return check("version", false, `no version line in the last boot's times.txt; the candidate is ${CANDIDATE}`);
  const version = line.trim().split(/\s+/u).at(-1);
  check("version", version === CANDIDATE, `the VM runs ${line.trim()}; the candidate is ${CANDIDATE}`);
}

/** `git status --short` as ci-vm.sh left it after set-up (must be empty), and at the last turn's end (only the test's folder). */
function checkGitStatus(vm) {
  const lines = name => readText(join(vm ?? "", name))?.split("\n").filter(line => line.trim() !== "");
  const setUp = lines("git-status.txt");
  const turnEnd = lines("git-status-turn-end.txt");
  const foreign = (turnEnd ?? []).filter(line => !line.slice(3).startsWith(`${dirname(EDITED)}/`));
  const show = list => (list === undefined ? "not recorded" : list.length === 0 ? "clean" : list.join(", "));
  check("git status", setUp !== undefined && setUp.length === 0 && turnEnd !== undefined && foreign.length === 0,
    `after set-up: ${show(setUp)}; at the last turn's end: ${show(turnEnd)}${foreign.length === 0 ? "" : ` (not the test's: ${foreign.join(", ")})`}`);
}

/** Checks that `rerail start --cursor-cloud` wrote every `.cursor/commands/rerail*.md` file and excluded each in Git. */
function checkCommands(vm) {
  if (SKIP_PROJECT_COMMANDS !== undefined) return report("commands", `skipped: ${SKIP_PROJECT_COMMANDS}`);
  const text = vm === undefined ? undefined : readText(join(vm, "cloud-commands.txt"));
  if (text === undefined) return check("commands", false, "no cloud-commands.txt in the artifacts");
  const sections = new Map();
  let current;
  for (const raw of text.split("\n")) {
    const header = /^--- (.+) ---$/u.exec(raw.trim());
    if (header !== null) {
      current = [];
      sections.set(header[1], current);
    } else if (current !== undefined && raw.trim() !== "") {
      current.push(raw.trim());
    }
  }
  const expected = expectedCommands();
  const files = new Set(sections.get("commands") ?? []);
  const excludes = new Set(sections.get("exclude") ?? []);
  const missingFiles = expected.filter(name => !files.has(name));
  const missingExcludes = expected.map(name => `.cursor/commands/${name}`).filter(entry => !excludes.has(entry));
  check("commands", missingFiles.length === 0 && missingExcludes.length === 0,
    `${files.size} file(s) in .cursor/commands/ (${missingFiles.length === 0 ? `all ${expected.length} present` : `missing: ${missingFiles.join(", ")}`}); `
    + `excluded: ${expected.length - missingExcludes.length}/${expected.length}${missingExcludes.length === 0 ? "" : ` (not excluded: ${missingExcludes.join(", ")})`}`);
}

/** Verifies turn 3's `/rerail` follow-up was expanded by Cursor Cloud into `cli.js session cursor` without reading the command file. */
function checkSlashCommand(log) {
  if (SKIP_PROJECT_COMMANDS !== undefined) return report("slash command", `skipped: ${SKIP_PROJECT_COMMANDS}`);
  const payloads = log?.payloads ?? [];
  const turn3Start = payloads.findLastIndex(payload => payload.hook_event_name === "beforeSubmitPrompt" && typeof payload.prompt === "string");
  const turn3Prompt = turn3Start === -1 ? undefined : payloads[turn3Start].prompt;
  const turn3Payloads = turn3Start === -1 ? [] : payloads.slice(turn3Start);
  const sessionCalls = turn3Payloads.filter(payload => payload.hook_event_name === "preToolUse"
    && JSON.stringify(payload.tool_input ?? {}).includes("session cursor"));
  const commandReads = turn3Payloads.filter(payload => payload.hook_event_name === "preToolUse"
    && JSON.stringify(payload.tool_input ?? {}).includes(".cursor/commands/rerail"));
  check("slash command", turn3Prompt === "/rerail" && sessionCalls.length > 0 && commandReads.length === 0,
    `turn 3 prompt: "${short(String(turn3Prompt ?? "(none)"), 140)}"; `
    + `session cursor calls ×${sessionCalls.length}; direct reads of .cursor/commands/rerail* ×${commandReads.length}`);
}

function checkSteer(agentId, db, ledgerSteers) {
  const enforcedNote = ENFORCE_STEER ? "" : " [reported, not enforced until CC-8 is fixed: RERAIL_CLOUD_ENFORCE_STEER=1]";
  const problem = databaseProblem(db);
  if (problem !== undefined) return check("steer", false, `${problem}${enforcedNote}`, ENFORCE_STEER);
  const receipts = db.events.filter(event => event.sessionId === agentId && event.kind === "steering-delivered"
    && Array.isArray(event.payload?.ruleIds) && event.payload.ruleIds.includes(RULE));
  const found = db.violations.filter(violation => violation.ruleId === RULE);
  const modes = Object.entries(Object.groupBy(found, violation => violation.mode ?? "?")).map(([mode, list]) => `${mode} ×${list.length}`).join(", ");
  const text = ledgerSteers.length === 0 ? "" : `; the ledger's steer: "${short(ledgerSteers[0].content ?? "", 100)}"`;
  check("steer", receipts.length > 0,
    `${RULE} in a hook's answer (steering-delivered receipts) ×${receipts.length}; its violations: ${modes || "none"}; ledger deliveries ×${ledgerSteers.length}${text}${enforcedNote}`,
    ENFORCE_STEER);
}

/**
 * What each reply says: whether the model quoted the steer, and the set-up's `ready` line and failed step, which are
 * the only word of a set-up that never got ready (no hook copies anything then). The model relays them, so only reported.
 */
function reportReplies() {
  for (const name of readdirSync(out).filter(file => /^run-\d+-reply\.md$/u.test(file)).sort()) {
    const reply = readFileSync(join(out, name), "utf8");
    const ready = reply.match(/^ready: (.+)$/mu)?.[1] ?? "no ready line";
    const failedStep = reply.match(/^(.+ \(exit \d+\))$/mu)?.[1];
    report(`${name.replace("-reply.md", "")} reply`, `${reply.includes(RULE_MESSAGE) ? `quotes the steer ("${RULE_MESSAGE}")` : "quotes no steer"}`
      + `; ready: ${ready}${failedStep === undefined ? "" : `; failed step: ${failedStep}`}`);
  }
}

/** Every check of an agent that ran: what its VM recorded, then what its replies say. */
function checkAgent(summary) {
  const vm = findVmFolder(join(out, "artifacts"));
  const log = readPayloads(vm);
  const db = readDatabase(vm);
  report("run", `agent ${summary.agentId} at ${summary.ref}; turns: ${(summary.runs ?? []).map(run => run.status).join(", ") || "none"}; VM artifacts: ${vm ?? "none"}`);
  checkHooks(log);
  checkSession(summary.agentId, db);
  checkWrites(log, db);
  checkTurnTwo(summary.agentId, log, db);
  checkSetup(vm);
  checkVersion(vm);
  checkCommands(vm);
  checkGitStatus(vm);
  checkSteer(summary.agentId, db, readLedgerSteers(vm));
  checkSlashCommand(log);
  reportReplies();
}

const summary = parseJson(readText(join(out, "summary.json")) ?? "");
// run-agent.mjs writes summary.json once it created the agent; without it nothing ran on a VM, and every other check
// would only repeat that.
if (summary?.agentId === undefined) check("run", false, "no agent ran: run-agent.mjs wrote no summary.json (the \"Run the agent\" step's log says why)");
else checkAgent(summary);

const lines = results.map(({ status, enforced, name, evidence }) =>
  `${status === "FAIL" && !enforced ? "FAIL (reported)" : status} ${name}: ${evidence}`);
const failed = results.filter(result => result.status === "FAIL" && result.enforced);
lines.push(failed.length === 0 ? "every enforced check passed" : `${failed.length} enforced check(s) failed: ${failed.map(result => result.name).join(", ")}`);
const text = `${lines.join("\n")}\n`;
process.stdout.write(text);
writeFileSync(join(out, "check.txt"), text);
if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `### Cursor cloud checks\n\n\`\`\`\n${text}\`\`\`\n`);
process.exit(failed.length === 0 ? 0 : 1);
