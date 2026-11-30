#!/usr/bin/env node
// Runs one Cursor cloud agent on a commit of this repository through Cursor's Cloud Agents API, for
// .github/workflows/cursor-cloud.yml (docs/cursor-cloud-agents-prd.md, "Pre-merge test plan"). The agent's VM sets
// Rerail up from that commit (.cursor/environment.json, ci-vm.sh). The agent's opening prompt makes an edit that breaks
// the rule ci-vm.sh adds, and a follow-up run makes another; each reply carries the VM's diagnostics. Then it downloads
// what log-hook.sh copied to the agent's artifacts, writes everything under the output folder and deletes the agent.
//
//   CURSOR_API_KEY=… node scripts/dev/cursor-cloud/run-agent.mjs --repo https://github.com/o/r --ref <sha> --out <dir>
//
// Exits 1 when a run does not finish. The checks of what Rerail did are read from the output, not here.
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { parseArgs } from "node:util";

const API = "https://api.cursor.com";
const TERMINAL = new Set(["FINISHED", "ERROR", "CANCELLED", "EXPIRED"]);
const POLL_MS = 15_000;
const RUN_DEADLINE_MS = 45 * 60_000;

/** What every reply ends with: the VM's build times, whether this VM ran an earlier turn, the hooks seen, Rerail's state. */
const DIAGNOSTICS = [
  "cat ~/rerail-cloud-ci/times.txt",
  "if [ -f /tmp/cloud-ci-vm ]; then echo \"vm: the same as an earlier turn ($(cat /tmp/cloud-ci-vm))\"; else od -An -tx1 -N8 /dev/urandom | tr -d ' \\n' >/tmp/cloud-ci-vm; echo \"vm: new ($(cat /tmp/cloud-ci-vm))\"; fi",
  "grep -o '\"hook_event_name\":\"[A-Za-z]*\"' /tmp/cursor-hook-payloads.jsonl | sort | uniq -c",
  "~/.rerail/bin/rerail status",
  "ls -la /opt/cursor/artifacts/rerail-cloud-ci",
].join("; ");

const steps = (edit) => [
  "This is an automated test of Rerail's Cursor cloud hooks. Do exactly these steps and nothing else. Do not commit or push.",
  `1. ${edit}`,
  "2. In your final reply, quote word for word any message from a hook or from Rerail that you received after that edit, or say there was none.",
  `3. Run this as one shell command and put its full output, unedited, in your final reply: ${DIAGNOSTICS}`,
].join("\n");

const PROMPTS = [
  steps("Create the file cloud-ci/greet.ts with an exported function greet(name: string): string that returns \"Hello, \" + name, and the comment // CLOUD_CI_MARKER on the line above it."),
  steps("Add the line // CLOUD_CI_MARKER again at the top of cloud-ci/greet.ts, creating the file if it is missing."),
];

const { values } = parseArgs({ options: { repo: { type: "string" }, ref: { type: "string" }, branch: { type: "string" }, out: { type: "string" }, model: { type: "string" } } });
const key = process.env.CURSOR_API_KEY;
if (!key || !values.repo || !values.ref || !values.out) {
  console.error("usage: CURSOR_API_KEY=… run-agent.mjs --repo <url> --ref <sha> --out <dir> [--model <id>]");
  process.exit(64);
}
const out = values.out;
mkdirSync(join(out, "api"), { recursive: true });

function save(name, value) {
  const path = join(out, name);
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, typeof value === "string" ? value : `${JSON.stringify(value, null, 2)}\n`);
}

async function call(method, path, body) {
  const response = await fetch(`${API}${path}`, {
    method,
    headers: { authorization: `Bearer ${key}`, ...(body === undefined ? {} : { "content-type": "application/json" }) },
    ...(body === undefined ? {} : { body: JSON.stringify(body) }),
  });
  const text = await response.text();
  if (!response.ok) throw new Error(`${method} ${path}: HTTP ${response.status} ${text.slice(0, 500)}`);
  return text === "" ? {} : JSON.parse(text);
}

async function finished(agentId, runId, label) {
  const deadline = Date.now() + RUN_DEADLINE_MS;
  for (;;) {
    const run = await call("GET", `/v1/agents/${agentId}/runs/${runId}`);
    if (TERMINAL.has(run.status)) {
      save(`api/${label}.json`, run);
      console.log(`${label}: ${run.status} in ${Math.round((run.durationMs ?? 0) / 1000)} s`);
      return run;
    }
    if (Date.now() > deadline) throw new Error(`${label}: still ${run.status} after ${RUN_DEADLINE_MS / 60_000} min`);
    await new Promise(resolve => setTimeout(resolve, POLL_MS));
  }
}

async function downloadArtifacts(agentId) {
  const listing = await call("GET", `/v1/agents/${agentId}/artifacts`);
  save("api/artifacts.json", listing);
  const items = listing.items ?? listing.artifacts ?? [];
  for (const { path } of items) {
    const { url } = await call("GET", `/v1/agents/${agentId}/artifacts/download?path=${encodeURIComponent(path)}`);
    const file = await fetch(url);
    if (!file.ok) throw new Error(`artifact ${path}: HTTP ${file.status}`);
    save(join("artifacts", path), Buffer.from(await file.arrayBuffer()));
  }
  console.log(`artifacts: ${items.length}`);
}

/** What the key reaches, saved for a create Cursor refuses: its identity, its repositories and its models. */
async function diagnose() {
  for (const [name, path] of [["me", "/v1/me"], ["repositories", "/v1/repositories"], ["models", "/v1/models"]]) {
    const value = await call("GET", path).catch(error => ({ error: error.message }));
    save(`api/${name}.json`, value);
    console.log(`${path}: ${JSON.stringify(value).slice(0, 600)}`);
  }
}

/**
 * Creates the agent on the commit. Cursor answers a refused create with no reason (`[invalid_argument] Error`), so on
 * a 400 this records what the key reaches and tries the branch the commit is the head of, then a named model: the
 * first create Cursor takes is the run, and `created.json` says which.
 */
async function createAgent() {
  const base = { prompt: { text: PROMPTS[0] }, autoCreatePR: false, name: `Rerail cloud CI ${values.ref.slice(0, 10)}` };
  const model = values.model ? { model: { id: values.model } } : {};
  const attempts = [
    { label: "commit", body: { ...base, ...model, repos: [{ url: values.repo, startingRef: values.ref }] } },
    ...(values.branch ? [{ label: "branch", body: { ...base, ...model, repos: [{ url: values.repo, startingRef: values.branch }] } }] : []),
    { label: "branch and model", body: { ...base, model: { id: values.model || "composer-2" }, repos: [{ url: values.repo, startingRef: values.branch || values.ref }] } },
  ];
  const refused = [];
  for (const { label, body } of attempts) {
    try {
      const created = await call("POST", "/v1/agents", body);
      save("api/created.json", { attempt: label, refused, ...created });
      return created;
    } catch (error) {
      refused.push({ attempt: label, error: error.message });
      console.error(`create (${label}): ${error.message}`);
      if (!/HTTP 400/u.test(error.message)) break;
      if (refused.length === 1) await diagnose();
    }
  }
  save("api/refused.json", refused);
  throw new Error("Cursor refused every create; see api/refused.json and api/me.json, repositories.json, models.json");
}

const started = Date.now();
const created = await createAgent();
const agentId = created.agent.id;
console.log(`agent ${agentId}: ${created.agent.url}`);

const runs = [];
try {
  runs.push(await finished(agentId, created.run.id, "run-1"));
  if (runs[0].status === "FINISHED") {
    const followUp = await call("POST", `/v1/agents/${agentId}/runs`, { prompt: { text: PROMPTS[1] } });
    const run = followUp.run ?? followUp;
    runs.push(await finished(agentId, run.id, "run-2"));
  }
  await downloadArtifacts(agentId);
} finally {
  save("summary.json", {
    agentId,
    ref: values.ref,
    seconds: Math.round((Date.now() - started) / 1000),
    runs: runs.map(({ id, status, durationMs, result }) => ({ id, status, durationMs, result })),
  });
  for (const [index, run] of runs.entries()) save(`run-${index + 1}-reply.md`, `${run.result ?? ""}\n`);
  if (process.env.KEEP_AGENT !== "1") await call("DELETE", `/v1/agents/${agentId}`).catch(error => console.error(`delete: ${error.message}`));
}
process.exit(runs.length === PROMPTS.length && runs.every(run => run.status === "FINISHED") ? 0 : 1);
