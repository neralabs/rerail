// Turns one session that live-claude.ts recorded into a hook-payload fixture (fixtures/host/hook-payloads/): ids, paths
// and the run's folder layout made neutral as in the fixtures there, every field and its JSON type kept.
// Usage: node scrub-fixture.mjs <out dir>/out/hooks.jsonl <session id or its prefix> <out dir> > <fixture>.json
// <out dir> is the folder live-claude.ts ran in, as it printed it (its real path). The run fails on any id or path left.
import { readFileSync } from "node:fs";

const [record, prefix, runDir] = process.argv.slice(2);
if (record === undefined || prefix === undefined || runDir === undefined) {
  throw new Error("Usage: node scrub-fixture.mjs <hooks.jsonl> <session id prefix> <out dir>");
}
const payloads = readFileSync(record, "utf8").split("\n").filter(Boolean).map(line => JSON.parse(line))
  .filter(entry => entry.kind === "payload" && String(entry.payload.session_id).startsWith(prefix))
  .map(entry => entry.payload);
if (payloads.length === 0) throw new Error(`no payload of a session ${prefix}… in ${record}`);
const sessionId = payloads[0].session_id;
// Claude Code names a project's folder after its path, every character but a letter or digit made a dash.
const slug = runDir.replace(/[^A-Za-z0-9]/gu, "-");

// Ids named by the field they first appear in, in order of appearance.
const names = new Map([[sessionId, "fixture-subagent-session"]]);
const counters = {};
const name = (id, kind) => {
  if (!names.has(id)) {
    counters[kind] = (counters[kind] ?? 0) + 1;
    names.set(id, `${kind}-${counters[kind]}`);
  }
};
const agents = ["agent-fixture", "agent-fixture-isolated"];
for (const payload of payloads) {
  if (payload.prompt_id) name(payload.prompt_id, "prompt");
  if (payload.turn_id) name(payload.turn_id, "turn");
  if (payload.message_id) name(payload.message_id, "message");
  if (payload.hook_event_name === "SubagentStart" && !names.has(payload.agent_id)) names.set(payload.agent_id, agents.shift());
  if (payload.tool_use_id && !names.has(payload.tool_use_id)) {
    const tool = String(payload.tool_name);
    counters[tool] = (counters[tool] ?? 0) + 1;
    const stem = `toolu_01Fixture${tool}`;
    names.set(payload.tool_use_id, `${stem}${String(counters[tool]).padStart(31 - stem.length, "0")}`);
  }
}

let text = JSON.stringify(payloads);
const paths = [
  [`${runDir}/claude/projects/${slug}-workspace`, "/home/me/.claude/projects/repo"],
  // Claude Code's task output folder: CLAUDE_CODE_TMPDIR, then `claude-<uid>`.
  [new RegExp(`${escape(`${runDir}/tmp/`)}claude-\\d+/${escape(`${slug}-workspace`)}`, "gu"), "/tmp/claude/repo"],
  [`${runDir}/workspace`, "<cwd>"],
];
for (const [from, to] of paths) text = text.replaceAll(from, to);
for (const [from, to] of [...names].sort((a, b) => b[0].length - a[0].length)) text = text.replaceAll(from, to);
for (const leftover of [runDir, slug, "/private/"]) {
  if (text.includes(leftover)) throw new Error(`unscrubbed ${leftover}`);
}
const uuid = text.match(/[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/u);
if (uuid) throw new Error(`unscrubbed id ${uuid[0]}`);
const toolu = text.match(/toolu_(?!01Fixture)[A-Za-z0-9]+/u);
if (toolu) throw new Error(`unscrubbed tool id ${toolu[0]}`);
process.stdout.write(`[\n${JSON.parse(text).map(payload => `  ${JSON.stringify(payload)}`).join(",\n")}\n]\n`);

function escape(literal) {
  return literal.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");
}
