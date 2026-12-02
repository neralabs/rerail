// Records each Claude Code hook payload, then runs Rerail's real hook with the same stdin.
// Usage: node record-hook.mjs <record.jsonl> [<real hook.js>]
// Without a real hook the event is only recorded (events Rerail does not register, such as CwdChanged).
import { spawn } from "node:child_process";
import { appendFileSync } from "node:fs";

const [record, realHook] = process.argv.slice(2);
const chunks = [];
for await (const chunk of process.stdin) chunks.push(chunk);
const input = Buffer.concat(chunks);
let payload;
try {
  payload = JSON.parse(input.toString("utf8"));
} catch {
  payload = { unparsed: input.toString("utf8") };
}
const at = new Date().toISOString();
// What lineage the hook process sees: the variable the parent session's env file sets.
const lineage = process.env.RERAIL_SESSION_ID ?? null;
appendFileSync(record, `${JSON.stringify({ at, kind: "payload", inheritedRerailSessionId: lineage, payload })}\n`);
if (realHook === undefined) process.exit(0);

const child = spawn(process.execPath, [realHook], { stdio: ["pipe", "pipe", "pipe"], env: process.env });
const out = [];
const err = [];
child.stdout.on("data", data => out.push(data));
child.stderr.on("data", data => err.push(data));
child.stdin.end(input);
child.on("close", code => {
  const stdout = Buffer.concat(out).toString("utf8");
  const stderr = Buffer.concat(err).toString("utf8");
  appendFileSync(record, `${JSON.stringify({
    at: new Date().toISOString(), kind: "answer", event: payload.hook_event_name, agentId: payload.agent_id ?? null,
    toolUseId: payload.tool_use_id ?? null, exitCode: code, stdout, stderr,
  })}\n`);
  process.stdout.write(stdout);
  process.stderr.write(stderr);
  process.exit(code ?? 1);
});
