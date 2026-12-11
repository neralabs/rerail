#!/usr/bin/env node
// Runs one Cursor cloud agent on a branch of this repository through Cursor's Cloud Agents API, for
// .github/workflows/cursor-cloud.yml (docs/cursor-cloud-agents-prd.md, "Pre-merge test plan"). The agent's VM sets
// Rerail up from that branch's head (.cursor/environment.json, ci-vm.sh). The agent's opening prompt makes an edit that
// breaks the rule ci-vm.sh adds, and a follow-up run makes another; each reply carries the VM's diagnostics. Then it
// downloads what log-hook.sh copied to the agent's artifacts, writes everything under the output folder and deletes the
// agent, and any an earlier run left.
//
//   CURSOR_API_KEY=… node scripts/dev/cursor-cloud/run-agent.mjs --repo https://github.com/o/r --branch <b> --ref <sha> --out <dir>
//     [--candidate <version> --packs <pack@version>] [--name-prefix <name>] [--no-slash-command] [--deadline-ms <ms>]
//     [--cleanup-ms <ms>]
//
// With --candidate, the VM sets up that published release candidate from npm instead of building the branch
// (ci-vm.sh), for the release journeys' Cursor Cloud journey; --name-prefix keeps its agents apart from cursor-cloud.yml's.
// --deadline-ms ends the whole run that long after it starts, before whoever started it gives up on it, so it still
// writes summary.json, saves what the agent recorded and deletes the agent: every request, one under way at the
// deadline included, ends by it. The clean-up then takes at most --cleanup-ms (2 minutes unless given) to download, 90 s
// to delete the agent, retries included, and 30 s to read Cursor's environments. RERAIL_CURSOR_API points it at a stand-in
// for Cursor's API on this machine, for its tests.
//
// Cursor refuses a commit as the agent's starting point (`400 [invalid_argument]`, though its docs say it takes one),
// so the agent starts on the branch; `--ref` is the commit expected there, and the diagnostics print the one the VM
// booted at. Exits 1 when a run does not finish. What Rerail did is checked from the output by check-run.mjs.
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { parseArgs } from "node:util";

/** Cursor's API, or a stand-in on this machine (its tests): never another address, which would get Cursor's key. */
const API = process.env.RERAIL_CURSOR_API || "https://api.cursor.com";
if (API !== "https://api.cursor.com" && !/^http:\/\/127\.0\.0\.1:\d+$/u.test(API)) {
  console.error(`run-agent.mjs: RERAIL_CURSOR_API must be http://127.0.0.1:<port>, not ${JSON.stringify(API)}`);
  process.exit(64);
}
const TERMINAL = new Set(["FINISHED", "ERROR", "CANCELLED", "EXPIRED"]);
const POLL_MS = 15_000;
const RUN_DEADLINE_MS = 45 * 60_000;

const { values } = parseArgs({
  options: {
    repo: { type: "string" }, ref: { type: "string" }, branch: { type: "string" }, out: { type: "string" }, model: { type: "string" },
    "build-after": { type: "string" }, candidate: { type: "string" }, packs: { type: "string" },
    "name-prefix": { type: "string", default: "Rerail cloud CI" },
    "no-slash-command": { type: "boolean", default: false },
    "deadline-ms": { type: "string" },
    "cleanup-ms": { type: "string", default: "120000" },
  },
});
const key = process.env.CURSOR_API_KEY;
if (!key || !values.repo || !values.branch || !values.ref || !values.out || !values["build-after"]) {
  console.error("usage: CURSOR_API_KEY=… run-agent.mjs --repo <url> --branch <branch> --ref <sha> --build-after <iso time> --out <dir> [--model <id>]"
    + " [--candidate <version> --packs <pack@version>] [--name-prefix <name>] [--no-slash-command] [--deadline-ms <ms>] [--cleanup-ms <ms>]");
  process.exit(64);
}
for (const option of ["deadline-ms", "cleanup-ms"]) {
  if (values[option] !== undefined && !/^[1-9][0-9]*$/u.test(values[option])) {
    console.error(`run-agent.mjs: --${option} takes a whole number of milliseconds (got ${JSON.stringify(values[option])})`);
    process.exit(64);
  }
}
// Both are spliced into the agent's shell command, so only the shapes a version and a pack spec take (ci-vm.sh checks
// the same). A candidate needs its packs: install.sh sets up none without them.
const candidateGiven = values.candidate !== undefined || values.packs !== undefined;
if (candidateGiven && !(/^[0-9A-Za-z.+-]+$/u.test(values.candidate ?? "") && /^[a-z0-9-]+@[0-9A-Za-z.+-]+$/u.test(values.packs ?? ""))) {
  console.error(`run-agent.mjs: --candidate takes a version and --packs one pack@version, both or neither (got ${JSON.stringify(values.candidate)} and ${JSON.stringify(values.packs)})`);
  process.exit(64);
}

/**
 * The name every agent this starts carries, so a later run finds one it could not delete. The release journeys give
 * each run its own (`--name-prefix`), so no run deletes another's agent.
 */
const NAME_PREFIX = values["name-prefix"];

/** ci-vm.sh's arguments: a build of the checkout, or the published candidate from npm. */
const START = candidateGiven ? `start --candidate ${values.candidate} --packs ${values.packs}` : "start";

/**
 * Sets Rerail up (ci-vm.sh), unless an earlier turn on this VM did. The agent runs it: booted from a Build, the VM never
 * ran the environment's `start` on the agent's branch (2026-11-30). The Build's hooks file is read at boot, and its
 * entries (ci-hook.sh) run Rerail's hook once this has written `ready`.
 */
const SETUP = `[ -f ~/rerail-cloud-ci/ready ] || scripts/dev/cursor-cloud/ci-vm.sh ${START} >/dev/null 2>&1; `
  + "echo \"ready: $(cat ~/rerail-cloud-ci/ready 2>/dev/null || echo no)\"; cat ~/rerail-cloud-ci/failed 2>/dev/null";

/** What every reply ends with: the VM's commit and set-up, whether this VM ran an earlier turn, the hooks seen, Rerail's state. */
const DIAGNOSTICS = [
  "echo \"head: $(git rev-parse HEAD)\"",
  "cat ~/rerail-cloud-ci/times.txt",
  "cat ~/rerail-cloud-ci/failed 2>/dev/null && tail -n 40 ~/rerail-cloud-ci/start.log",
  "echo \"node: $(command -v node) $(node -v 2>&1); npm: $(command -v npm) $(npm -v 2>&1); user: $(id -un); install log: $(ls ~/rerail-cloud-ci/install.log 2>&1)\"",
  "log=$(ls -t ~/.npm/_logs/*debug*.log 2>/dev/null | head -1); [ -n \"$log\" ] && tail -n 60 \"$log\"",
  "if [ -f /tmp/cloud-ci-vm ]; then echo \"vm: the same as an earlier turn ($(cat /tmp/cloud-ci-vm))\"; else od -An -tx1 -N8 /dev/urandom | tr -d ' \\n' >/tmp/cloud-ci-vm; echo \"vm: new ($(cat /tmp/cloud-ci-vm))\"; fi",
  "grep -o '\"hook_event_name\":\"[A-Za-z]*\"' /tmp/cursor-hook-payloads.jsonl | sort | uniq -c",
  "~/.rerail/bin/rerail status",
  "ls -la /opt/cursor/artifacts/rerail-cloud-ci",
].join("; ");

const steps = (edit) => [
  "This is an automated test of Rerail's Cursor cloud hooks. Do exactly these steps and nothing else. Do not commit or push.",
  `1. Run this shell command and wait for it to finish (up to 10 minutes): ${SETUP}`,
  `2. ${edit}`,
  "3. In your final reply, quote word for word any message from a hook or from Rerail that you received after that edit, or say there was none.",
  `4. Run this as one shell command and put its full output, unedited, in your final reply: ${DIAGNOSTICS}`,
].join("\n");

const PROMPTS = [
  steps("Create the file cloud-ci/greet.ts with an exported function greet(name: string): string that returns \"Hello, \" + name, and the comment // CLOUD_CI_MARKER on the line above it."),
  steps("Add the line // CLOUD_CI_MARKER again at the top of cloud-ci/greet.ts, creating the file if it is missing."),
  // Turn 3: Cursor expands the project's `/rerail` command (check-run.mjs, "slash command"). A candidate older than the
  // first core release that writes `.cursor/commands/` has none, so the release journey leaves it out (--no-slash-command).
  ...(values["no-slash-command"] ? [] : ["/rerail"]),
];

const out = values.out;
mkdirSync(join(out, "api"), { recursive: true });

/** Writes `value` under the output folder: text and bytes (a downloaded artifact) as they are, anything else as JSON. */
function save(name, value) {
  const path = join(out, name);
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, typeof value === "string" || value instanceof Uint8Array ? value : `${JSON.stringify(value, null, 2)}\n`);
}

/** How long one request may take; a follow-up's POST once got no answer at all for 5 minutes. */
const REQUEST_TIMEOUT_MS = 90_000;

/**
 * When every request must have ended, retries included: the run's deadline, then each step of the clean-up's own (the
 * downloads, the agent's deletion, the environments). A request under way then is stopped.
 */
let requestsUntil = Infinity;
/** Which bound `requestsUntil` is, for an error: `--deadline-ms`, `--cleanup-ms`, or the deletion's or environments' own. */
let requestsBound = "--deadline-ms";

/** Sets the bound every request from now on must end by, and its name. */
function boundRequests(until, name) {
  requestsUntil = until;
  requestsBound = name;
}

/**
 * One API request. A read or a delete that fails without an answer, or with a 5xx, is tried up to three times, all
 * within `requestsUntil`.
 */
async function call(method, path, body) {
  const retries = method === "GET" || method === "DELETE" ? 3 : 1;
  /** What the last try met, for the error once no time is left for another. */
  let lastTry;
  for (let attempt = 1; ; attempt += 1) {
    const left = requestsUntil - Date.now();
    if (left <= 0) throw new Error(`${method} ${path}: no time left before ${requestsBound}${lastTry === undefined ? "" : ` (last try: ${lastTry})`}`);
    let response;
    let text;
    try {
      // The answer's body too: a timeout may stop it after its headers came.
      response = await fetch(`${API}${path}`, {
        method,
        headers: { authorization: `Bearer ${key}`, ...(body === undefined ? {} : { "content-type": "application/json" }) },
        ...(body === undefined ? {} : { body: JSON.stringify(body) }),
        signal: AbortSignal.timeout(Math.min(REQUEST_TIMEOUT_MS, left)),
      });
      text = await response.text();
    } catch (error) {
      lastTry = error.cause?.message ?? error.message;
      if (attempt >= retries) throw new Error(`${method} ${path}: ${lastTry}`);
      await new Promise(resolve => setTimeout(resolve, Math.max(0, Math.min(attempt * 5_000, requestsUntil - Date.now()))));
      continue;
    }
    if (response.status >= 500 && attempt < retries) {
      lastTry = `HTTP ${response.status}`;
      continue;
    }
    if (!response.ok) throw new Error(`${method} ${path}: HTTP ${response.status} ${text.slice(0, 500)}`);
    return text === "" ? {} : JSON.parse(text);
  }
}

/**
 * Starts the follow-up run. Its POST can fail with no answer although Cursor started the run, or answer `409
 * agent_busy` for a run it already started; then the agent's latest run, once it is not `previousRunId`, is the one.
 */
async function followUp(agentId, previousRunId, text) {
  try {
    const created = await call("POST", `/v1/agents/${agentId}/runs`, { prompt: { text } });
    return created.run ?? created;
  } catch (error) {
    console.error(`follow-up: ${error.message}`);
    const until = Math.min(Date.now() + 180_000, DEADLINE);
    while (Date.now() < until) {
      const { latestRunId } = await call("GET", `/v1/agents/${agentId}`);
      if (latestRunId !== undefined && latestRunId !== previousRunId) return { id: latestRunId };
      await pause(until);
    }
    throw error;
  }
}

/** The repository's Cursor environments and their latest Builds, as Cursor reports them: whether `install` ran. */
async function saveEnvironments() {
  const repo = values.repo.replace(/^https:\/\//u, "");
  const listing = await call("GET", `/v1/environments?repo=${encodeURIComponent(repo)}`);
  save("api/environments.json", listing);
  for (const { id } of listing.items ?? []) {
    save(`api/environment-${id}.json`, await call("GET", `/v1/environments/${id}`));
    save(`api/environment-${id}-builds.json`, await call("GET", `/v1/environments/${id}/builds?limit=5`));
  }
}

async function finished(agentId, runId, label) {
  const deadline = Math.min(Date.now() + RUN_DEADLINE_MS, DEADLINE);
  let status = "unread";
  for (;;) {
    const reached = Date.now() >= deadline;
    const stillText = (now) => `${label}: still ${now} at the deadline (${deadlineText(deadline, RUN_DEADLINE_MS)})`;
    // At the whole run's deadline no request may start; at a turn's own limit the run is read once more.
    if (reached && deadline === DEADLINE) throw new Error(stillText(status));
    const run = await call("GET", `/v1/agents/${agentId}/runs/${runId}`);
    if (TERMINAL.has(run.status)) {
      save(`api/${label}.json`, run);
      console.log(`${label}: ${run.status} in ${Math.round((run.durationMs ?? 0) / 1000)} s`);
      return run;
    }
    if (reached) throw new Error(stillText(run.status));
    status = run.status;
    await pause(deadline);
  }
}

/**
 * Downloads the agent's artifacts within `requestsUntil` (the clean-up's --cleanup-ms). One that fails is named and the
 * next is still tried; a download still running then is stopped.
 */
async function downloadArtifacts(agentId) {
  const listing = await call("GET", `/v1/agents/${agentId}/artifacts`);
  save("api/artifacts.json", listing);
  const items = listing.items ?? listing.artifacts ?? [];
  let saved = 0;
  for (const { path } of items) {
    try {
      const { url } = await call("GET", `/v1/agents/${agentId}/artifacts/download?path=${encodeURIComponent(path)}`);
      const left = requestsUntil - Date.now();
      if (left <= 0) throw new Error("no time left before --cleanup-ms");
      const file = await fetch(url, { signal: AbortSignal.timeout(Math.min(REQUEST_TIMEOUT_MS, left)) });
      if (!file.ok) throw new Error(`HTTP ${file.status}`);
      save(join("artifacts", path), Buffer.from(await file.arrayBuffer()));
      saved += 1;
    } catch (error) {
      console.error(`artifact ${path}: ${error.cause?.message ?? error.message}`);
    }
  }
  console.log(`artifacts: ${saved} of ${items.length} saved`);
}

/**
 * What the key reaches, for a create Cursor refuses: whether it answers for its owner, how many repositories it reaches
 * and whether this one is among them, and its models. The job log and the artifact are readable by anyone who can read
 * this repository, so neither gets the owner's details or the names of the repositories.
 */
async function diagnose() {
  const me = await call("GET", "/v1/me").catch(error => ({ error: error.message }));
  console.log(`/v1/me: ${me.error ?? `answered (fields: ${Object.keys(me).sort().join(", ")})`}`);
  const repositories = await call("GET", "/v1/repositories").catch(error => ({ error: error.message }));
  const listed = repositories.items ?? repositories.repositories;
  const reaches = Array.isArray(listed) && JSON.stringify(listed).includes(values.repo.replace(/^https:\/\//u, ""));
  console.log(`/v1/repositories: ${repositories.error ?? `${Array.isArray(listed) ? listed.length : "no list of"} repositories; this one ${reaches ? "among them" : "not found among them"}`}`);
  const models = await call("GET", "/v1/models").catch(error => ({ error: error.message }));
  save("api/models.json", models);
  console.log(`/v1/models: ${JSON.stringify(models).slice(0, 600)}`);
}

/**
 * Creates the agent on the branch. Cursor answers a refused create with no reason (`[invalid_argument] Error`), so a
 * refused one records what the key reaches before it fails the run.
 */
async function createAgent() {
  try {
    const created = await call("POST", "/v1/agents", {
      prompt: { text: PROMPTS[0] },
      repos: [{ url: values.repo, startingRef: values.branch }],
      autoCreatePR: false,
      name: `${NAME_PREFIX} ${values.ref.slice(0, 10)}`,
      ...(values.model ? { model: { id: values.model } } : {}),
    });
    save("api/created.json", created);
    return created;
  } catch (error) {
    if (/HTTP 400/u.test(error.message)) await diagnose();
    throw error;
  }
}

/** Deletes the agents earlier runs started and could not delete, by their name. */
async function deleteLeftovers() {
  const { items = [] } = await call("GET", "/v1/agents?limit=100");
  for (const agent of items.filter(agent => agent.name?.startsWith(`${NAME_PREFIX} `))) {
    await call("DELETE", `/v1/agents/${agent.id}`).then(() => console.log(`deleted leftover ${agent.id}`), error => console.error(`leftover ${agent.id}: ${error.message}`));
  }
}

/** How long a Build may take: `install` (ci-build.sh) only writes the hooks file. */
const BUILD_DEADLINE_MS = 30 * 60_000;

/**
 * Makes sure agents boot from a Build that has the hooks file: a cloud agent reads .cursor/hooks.json only as its VM
 * boots, and Cursor runs `install` (ci-build.sh) only from the default branch, about hourly. When the active Build did
 * not succeed after `--build-after` (the last change on main to what `install` writes), this starts one and waits.
 */
async function ensureBuild() {
  const repo = values.repo.replace(/^https:\/\//u, "");
  const { items = [] } = await call("GET", `/v1/environments?repo=${encodeURIComponent(repo)}`);
  if (items.length !== 1) throw new Error(`expected one Cursor environment for ${repo}, found ${items.length}`);
  const environmentId = items[0].id;
  const builds = `/v1/environments/${environmentId}/builds`;
  const active = await call("GET", `${builds}/active`);
  save("api/active-build.json", active);
  if (active.type === "build") {
    const build = await call("GET", `${builds}/${active.buildId}`);
    if (build.status === "SUCCEEDED" && Date.parse(build.createdAt) >= Date.parse(values["build-after"])) {
      console.log(`build ${build.id}: active, from ${build.createdAt}`);
      return;
    }
  }
  const { id } = await call("POST", builds, {});
  console.log(`build ${id}: started, as the active one is ${active.type === "build" ? `older than ${values["build-after"]}` : "Cursor's default image"}`);
  const deadline = Math.min(Date.now() + BUILD_DEADLINE_MS, DEADLINE);
  for (;;) {
    const build = await call("GET", `${builds}/${id}`);
    if (build.status !== "IN_PROGRESS") {
      save("api/build.json", build);
      if (build.status !== "SUCCEEDED") throw new Error(`build ${id}: ${build.status} ${JSON.stringify(build.failure ?? {})}`);
      console.log(`build ${id}: SUCCEEDED`);
      return;
    }
    if (Date.now() >= deadline) throw new Error(`build ${id}: still IN_PROGRESS at the deadline (${deadlineText(deadline, BUILD_DEADLINE_MS)})`);
    await pause(deadline);
  }
}

const started = Date.now();
/** When the whole run ends: `--deadline-ms` after it started, or never. */
const DEADLINE = values["deadline-ms"] === undefined ? Infinity : started + Number(values["deadline-ms"]);
boundRequests(DEADLINE, "--deadline-ms");
/** Which deadline `deadline` is, for an error: the whole run's, or its own `limitMs`. */
function deadlineText(deadline, limitMs) {
  return deadline === DEADLINE ? `--deadline-ms ${values["deadline-ms"]}` : `${limitMs / 60_000} min`;
}
/** Waits one poll, or until `deadline` is past if that comes first. */
function pause(deadline) {
  return new Promise(resolve => setTimeout(resolve, Math.max(0, Math.min(POLL_MS, deadline - Date.now() + 1))));
}
/** How long the agent's deletion may take, its retries included, and then the environments' diagnostics. */
const DELETE_MS = REQUEST_TIMEOUT_MS;
const ENVIRONMENTS_MS = 30_000;
await deleteLeftovers().catch(error => console.error(`leftovers: ${error.message}`));
await ensureBuild();
const created = await createAgent();
const agentId = created.agent.id;
console.log(`agent ${agentId}: ${created.agent.url}`);

const runs = [];
try {
  runs.push(await finished(agentId, created.run.id, "run-1"));
  for (let index = 1; index < PROMPTS.length && runs.at(-1)?.status === "FINISHED"; index += 1) {
    if (Date.now() >= DEADLINE) throw new Error(`run-${index + 1}: not started, at the deadline (${deadlineText(DEADLINE, 0)})`);
    const run = await followUp(agentId, runs.at(-1).id, PROMPTS[index]);
    runs.push(await finished(agentId, run.id, `run-${index + 1}`));
  }
} finally {
  // The summary first, then what the VM recorded (also when a turn did not finish: check-run.mjs says what it shows),
  // within --cleanup-ms, then the agent's deletion, and Cursor's environments last: no download or diagnostic can cost
  // the deletion.
  save("summary.json", {
    agentId,
    ref: values.ref,
    seconds: Math.round((Date.now() - started) / 1000),
    runs: runs.map(({ id, status, durationMs, result }) => ({ id, status, durationMs, result })),
  });
  for (const [index, run] of runs.entries()) save(`run-${index + 1}-reply.md`, `${run.result ?? ""}\n`);
  boundRequests(Date.now() + Number(values["cleanup-ms"]), "--cleanup-ms");
  await downloadArtifacts(agentId).catch(error => console.error(`artifacts: ${error.message}`));
  boundRequests(Date.now() + DELETE_MS, `the deletion's ${DELETE_MS / 1000} s`);
  if (process.env.KEEP_AGENT !== "1") await call("DELETE", `/v1/agents/${agentId}`).catch(error => console.error(`delete: ${error.message}`));
  boundRequests(Date.now() + ENVIRONMENTS_MS, `the environments' ${ENVIRONMENTS_MS / 1000} s`);
  await saveEnvironments().catch(error => console.error(`environments: ${error.message}`));
}
process.exit(runs.length === PROMPTS.length && runs.every(run => run.status === "FINISHED") ? 0 : 1);
