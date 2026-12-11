// What scripts/dev/cursor-cloud/check-run.mjs makes of a Cursor cloud agent's set-up, as the VM's times.txt records it:
// the steps ci-vm.sh ran in the mode the run asked for (a build of the checkout, or a published candidate from npm), and,
// for a candidate, that the Rerail the VM set up is that candidate. The fixture holds only times.txt, so every other
// check fails; these tests read only the set-up and version lines. Also ci-vm.sh's candidate steps, and how run-agent.mjs
// ends at its deadline, against a stand-in for Cursor's API on this machine.
//
//   node --test test/scripts/cursor-cloud-check-run.test.mjs   (part of npm run test:scripts)

import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { createServer } from "node:http";
import { after, describe, it } from "node:test";
import { fileURLToPath } from "node:url";

const CHECK_RUN = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "scripts", "dev", "cursor-cloud", "check-run.mjs");
const scratch = mkdtempSync(join(tmpdir(), "cursor-cloud-check-run-"));
after(() => rmSync(scratch, { recursive: true, force: true }));

const BUILD_STEPS = ["node 24", "model", "npm ci", "build:js", "engine:pull", "pack", "rule", "set-up and start"];
const CANDIDATE_STEPS = ["node 24", "rule", "set-up and start", "candidate"];

/** A last boot that ran `steps`, then `extra` lines, then became ready. */
function times(steps, extra = [], boot = "--- boot 2026-12-09T10:00:00Z at abc123") {
  return [boot, ...extra, ...steps.map((step, index) => `10:00:${String(index).padStart(2, "0")} ${step}: 1 s`), "10:00:59 ready", ""].join("\n");
}

/** check.txt's lines for an agent run whose VM left only `timesText`. */
function check(timesText, env = {}) {
  const out = mkdtempSync(join(scratch, "out-"));
  writeFileSync(join(out, "summary.json"), JSON.stringify({ agentId: "bc-1", ref: "abc123", runs: [] }));
  const vm = join(out, "artifacts", "rerail-cloud-ci-agent", "rerail-cloud-ci");
  mkdirSync(vm, { recursive: true });
  writeFileSync(join(vm, "times.txt"), timesText);
  const { RERAIL_CLOUD_CANDIDATE: _ignored, GITHUB_STEP_SUMMARY: _summary, ...inherited } = process.env;
  spawnSync(process.execPath, ["--disable-warning=ExperimentalWarning", CHECK_RUN, out], { env: { ...inherited, ...env }, encoding: "utf8" });
  return readFileSync(join(out, "check.txt"), "utf8").split("\n");
}

const line = (lines, name) => lines.find((text) => new RegExp(`^(PASS|FAIL|FAIL \\(reported\\)|INFO) ${name}:`, "u").test(text));

describe("check-run.mjs set-up", () => {
  it("expects the build's steps when the run built the checkout, and checks no version", () => {
    const lines = check(times(BUILD_STEPS));
    assert.match(line(lines, "set-up"), /^PASS set-up:/u);
    assert.equal(line(lines, "version"), undefined);
  });

  it("expects the candidate's steps when the run set up a published candidate", () => {
    const lines = check(times(CANDIDATE_STEPS, ["version: 0.2.4"], "--- boot 2026-12-09T10:00:00Z at abc123 (candidate 0.2.4)"), { RERAIL_CLOUD_CANDIDATE: "0.2.4" });
    assert.match(line(lines, "set-up"), /^PASS set-up: .*4\/4 steps done/u);
  });

  it("passes the version check when the VM's Rerail is the candidate", () => {
    const lines = check(times(CANDIDATE_STEPS, ["version: 0.2.4"]), { RERAIL_CLOUD_CANDIDATE: "0.2.4" });
    assert.match(line(lines, "version"), /^PASS version:/u);
  });

  for (const [what, version] of [["an older release", "0.2.3"], ["a prerelease of the candidate", "0.2.4-next.1"], ["a longer version", "0.2.45"]]) {
    it(`fails the version check, enforced, when the VM's Rerail is ${what}`, () => {
      const lines = check(times(CANDIDATE_STEPS, [`version: ${version}`]), { RERAIL_CLOUD_CANDIDATE: "0.2.4" });
      assert.match(line(lines, "version"), /^FAIL version:/u);
      assert.ok(lines.some((text) => /enforced check\(s\) failed: .*version/u.test(text)), lines.join("\n"));
    });
  }

  it("skips the project-command checks, saying why, for a candidate that predates them", () => {
    const why = "the candidate 0.2.4 predates project /rerail commands (first in 0.2.7)";
    const lines = check(times(CANDIDATE_STEPS, ["version: 0.2.4"]), { RERAIL_CLOUD_CANDIDATE: "0.2.4", RERAIL_CLOUD_SKIP_PROJECT_COMMANDS: why });
    for (const name of ["commands", "slash command"]) assert.equal(line(lines, name), `INFO ${name}: skipped: ${why}`);
  });

  it("runs the project-command checks unless told the candidate predates them", () => {
    const lines = check(times(CANDIDATE_STEPS, ["version: 0.2.4"]), { RERAIL_CLOUD_CANDIDATE: "0.2.4" });
    for (const name of ["commands", "slash command"]) assert.match(line(lines, name), /^FAIL /u, name);
  });

  it("fails the version check when the VM recorded no version", () => {
    const lines = check(times(CANDIDATE_STEPS), { RERAIL_CLOUD_CANDIDATE: "0.2.4" });
    assert.match(line(lines, "version"), /^FAIL version: .*no version line/u);
  });
});

const CI_VM = join(dirname(CHECK_RUN), "ci-vm.sh");

/**
 * What ci-vm.sh's candidate set-up hands install.sh when npm's `next` is `next`: its `setup_candidate` function, run in
 * a folder whose install.sh prints the core it was asked for, with an npm that answers `next`'s version.
 */
function candidateSetup(next) {
  const folder = mkdtempSync(join(scratch, "ci-vm-"));
  const fake = join(folder, "scripts", "dev", "cursor-cloud");
  mkdirSync(fake, { recursive: true });
  writeFileSync(join(fake, "install.sh"), '#!/bin/sh\necho "core=${RERAIL_CORE:-latest} packs=$RERAIL_PACKS"\n', { mode: 0o755 });
  mkdirSync(join(folder, "bin"));
  writeFileSync(join(folder, "bin", "npm"), `#!/bin/sh\n[ "$*" = "view @neralabs/rerail dist-tags.next" ] && echo ${next}\n`, { mode: 0o755 });
  const setup = readFileSync(CI_VM, "utf8").match(/^setup_candidate\(\) \{\n[\s\S]*?^\}\n/mu)?.[0];
  assert.ok(setup, "ci-vm.sh has no setup_candidate function");
  const result = spawnSync("bash", ["-c", `set -euo pipefail\nCANDIDATE=0.2.4\nPACKS=complexity@0.1.9\n${setup}setup_candidate`], {
    cwd: folder,
    env: { ...process.env, PATH: `${join(folder, "bin")}:${process.env.PATH}` },
    encoding: "utf8",
  });
  assert.equal(result.status, 0, result.stderr);
  return result.stdout.trim();
}

/**
 * Runs ci-vm.sh's `candidate` step against a stand-in `~/.rerail/bin/rerail` that first prints `installed`, and the
 * candidate once updated; returns each call the stand-in got and the version line written to times.txt.
 */
function candidateStep(installed) {
  const folder = mkdtempSync(join(scratch, "ci-vm-"));
  const bin = join(folder, "home", ".rerail", "bin");
  mkdirSync(bin, { recursive: true });
  writeFileSync(join(bin, "rerail"), [
    "#!/bin/sh",
    `echo "$*" >>"${join(folder, "calls.txt")}"`,
    `if [ "$1" = version ]; then if [ -f "${join(folder, "updated")}" ]; then echo "rerail 0.2.7"; else echo "rerail ${installed}"; fi; fi`,
    `if [ "$1" = update ]; then touch "${join(folder, "updated")}"; fi`,
    "",
  ].join("\n"), { mode: 0o755 });
  const step = readFileSync(CI_VM, "utf8").match(/^candidate\(\) \{\n[\s\S]*?^\}\n/mu)?.[0];
  assert.ok(step, "ci-vm.sh has no candidate function");
  const result = spawnSync("bash", ["-c", `set -euo pipefail\nCANDIDATE=0.2.7\nTIMES=times.txt\n${step}candidate`], {
    cwd: folder,
    env: { ...process.env, HOME: join(folder, "home") },
    encoding: "utf8",
  });
  assert.equal(result.status, 0, result.stderr);
  const calls = readFileSync(join(folder, "calls.txt"), "utf8").trim().split("\n").map(call => call.replaceAll(realpathSync(folder), "<checkout>"));
  return { calls, times: readFileSync(join(folder, "times.txt"), "utf8").trim() };
}

describe("ci-vm.sh candidate set-up", () => {
  it("sets up npm's latest, as a person does, when next is the candidate: the update then takes it to the candidate", () => {
    assert.equal(candidateSetup("0.2.4"), "core=latest packs=complexity@0.1.9");
  });

  it("sets up the candidate itself once next has moved past it, so the journey still tests what is promoted", () => {
    assert.equal(candidateSetup("0.2.5"), "core=0.2.4 packs=complexity@0.1.9");
  });

  it("starts the updated candidate for Cursor Cloud, as the VM's next boot would, so its own start writes the checkout's files", () => {
    const { calls, times } = candidateStep("0.2.6");
    assert.deepEqual(calls, ["version", "update --channel next", "start --cursor-cloud --repo <checkout>", "version"]);
    assert.equal(times, "version: rerail 0.2.7");
  });

  it("leaves a candidate set up as it is when its own start already ran", () => {
    assert.deepEqual(candidateStep("0.2.7").calls, ["version", "version"]);
  });
});

const RUN_AGENT = join(dirname(CHECK_RUN), "run-agent.mjs");

/**
 * A stand-in for Cursor's API in which the agent's first run never finishes. Answers what run-agent.mjs asks on its way
 * to that run, and records every request. `artifacts` are the agent's, each by its path and how its download answers:
 * `ok`, `404`, or `stall` (never). `listing: "stall"` never answers the artifacts' listing.
 */
async function stuckCursor({ artifacts = [], listing = "ok" } = {}) {
  const requests = [];
  const routes = {
    "GET /v1/agents?limit=100": { items: [] },
    "GET /v1/environments?repo=github.com%2Fexample-org%2Frepo": { items: [{ id: "env-1" }] },
    "GET /v1/environments/env-1/builds/active": { type: "build", buildId: "build-1" },
    "GET /v1/environments/env-1/builds/build-1": { id: "build-1", status: "SUCCEEDED", createdAt: "2026-12-11T00:00:00Z" },
    "GET /v1/environments/env-1/builds?limit=5": { items: [] },
    "GET /v1/environments/env-1": { id: "env-1" },
    "POST /v1/agents": { agent: { id: "agent-1", url: "https://cursor.test/agent-1" }, run: { id: "run-1" } },
    "GET /v1/agents/agent-1/runs/run-1": { id: "run-1", status: "RUNNING" },
    "GET /v1/agents/agent-1/artifacts": { items: artifacts.map(({ path }) => ({ path })) },
    "DELETE /v1/agents/agent-1": {},
  };
  const server = createServer((request, response) => {
    const route = `${request.method} ${request.url}`;
    requests.push(route);
    if (route === "GET /v1/agents/agent-1/artifacts" && listing === "stall") return; // never answers
    const download = /^GET \/v1\/agents\/agent-1\/artifacts\/download\?path=(.+)$/u.exec(route);
    if (download !== null) {
      response.writeHead(200, { "content-type": "application/json" });
      return response.end(JSON.stringify({ url: `http://127.0.0.1:${server.address().port}/files/${download[1]}` }));
    }
    const file = artifacts.find(({ path }) => route === `GET /files/${path}`);
    if (file?.answer === "stall") return; // never answers
    if (file !== undefined) {
      response.writeHead(file.answer === "404" ? 404 : 200);
      return response.end(file.answer === "404" ? "" : `${file.path} as the VM wrote it`);
    }
    const body = routes[route];
    response.writeHead(body === undefined ? 404 : 200, { "content-type": "application/json" });
    response.end(JSON.stringify(body ?? { error: "not found" }));
  });
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  const close = () => new Promise((resolve) => {
    server.closeAllConnections();
    server.close(resolve);
  });
  return { url: `http://127.0.0.1:${server.address().port}`, requests, close };
}

/** How long a run of run-agent.mjs may take before the test kills it: one whose deadline does not hold fails, not hangs. */
const RUN_AGENT_BOUND_MS = 20_000;

/** run-agent.mjs against `api`, asynchronously so the stand-in can answer: its exit code (null once killed) and output. */
function runAgent(api, args) {
  return new Promise((resolve) => {
    const child = spawn(process.execPath, [RUN_AGENT, ...args], { env: { ...process.env, CURSOR_API_KEY: "test-key", RERAIL_CURSOR_API: api }, stdio: ["ignore", "pipe", "pipe"] });
    const bound = setTimeout(() => child.kill("SIGKILL"), RUN_AGENT_BOUND_MS);
    let output = "";
    child.stdout.on("data", (chunk) => { output += chunk; });
    child.stderr.on("data", (chunk) => { output += chunk; });
    child.on("close", (code) => {
      clearTimeout(bound);
      resolve({ code, output });
    });
  });
}

const STUCK_RUN = ["--repo", "https://github.com/example-org/repo", "--branch", "main", "--ref", "0123456789abcdef", "--build-after", "2026-12-01T00:00:00Z"];

describe("run-agent.mjs at its deadline", () => {
  it("stops waiting at --deadline-ms, then still saves what the agent recorded, writes its summary and deletes the agent", { timeout: 2 * RUN_AGENT_BOUND_MS }, async () => {
    const cursor = await stuckCursor();
    const out = mkdtempSync(join(scratch, "run-agent-"));
    try {
      const { code, output } = await runAgent(cursor.url, [...STUCK_RUN, "--out", out, "--deadline-ms", "1500"]);
      assert.equal(code, 1, output);
      assert.match(output, /run-1: still RUNNING at the deadline \(--deadline-ms 1500\)/u);
      assert.equal(JSON.parse(readFileSync(join(out, "summary.json"), "utf8")).agentId, "agent-1");
      assert.ok(cursor.requests.includes("GET /v1/agents/agent-1/artifacts"), cursor.requests.join("\n"));
      assert.ok(cursor.requests.includes("DELETE /v1/agents/agent-1"), cursor.requests.join("\n"));
    } finally {
      await cursor.close();
    }
  });

  it("stops a download that stalls at --cleanup-ms, and still writes its summary and deletes the agent", { timeout: 2 * RUN_AGENT_BOUND_MS }, async () => {
    const cursor = await stuckCursor({ artifacts: [{ path: "hooks.log", answer: "stall" }] });
    const out = mkdtempSync(join(scratch, "run-agent-"));
    try {
      const { code, output } = await runAgent(cursor.url, [...STUCK_RUN, "--out", out, "--deadline-ms", "500", "--cleanup-ms", "1000"]);
      assert.equal(code, 1, output);
      assert.match(output, /artifact hooks\.log: /u);
      assert.ok(cursor.requests.includes("GET /files/hooks.log"), cursor.requests.join("\n"));
      assert.equal(JSON.parse(readFileSync(join(out, "summary.json"), "utf8")).agentId, "agent-1");
      assert.ok(cursor.requests.includes("DELETE /v1/agents/agent-1"), cursor.requests.join("\n"));
    } finally {
      await cursor.close();
    }
  });

  it("deletes the agent when the artifacts' listing never answers, at --cleanup-ms", { timeout: 2 * RUN_AGENT_BOUND_MS }, async () => {
    const cursor = await stuckCursor({ listing: "stall" });
    const out = mkdtempSync(join(scratch, "run-agent-"));
    try {
      const { code, output } = await runAgent(cursor.url, [...STUCK_RUN, "--out", out, "--deadline-ms", "500", "--cleanup-ms", "1000"]);
      assert.equal(code, 1, output);
      // The listing was cut off at the clean-up's own bound, which the error names with what the last try met.
      assert.match(output, /artifacts: GET \/v1\/agents\/agent-1\/artifacts: no time left before --cleanup-ms \(last try: .+\)/u);
      assert.ok(cursor.requests.includes("DELETE /v1/agents/agent-1"), cursor.requests.join("\n"));
    } finally {
      await cursor.close();
    }
  });

  it("names an artifact it could not download, and still downloads the next", { timeout: 2 * RUN_AGENT_BOUND_MS }, async () => {
    const cursor = await stuckCursor({ artifacts: [{ path: "missing.log", answer: "404" }, { path: "hooks.log", answer: "ok" }] });
    const out = mkdtempSync(join(scratch, "run-agent-"));
    try {
      const { code, output } = await runAgent(cursor.url, [...STUCK_RUN, "--out", out, "--deadline-ms", "500"]);
      assert.equal(code, 1, output);
      assert.match(output, /artifact missing\.log: HTTP 404/u);
      assert.equal(readFileSync(join(out, "artifacts", "hooks.log"), "utf8"), "hooks.log as the VM wrote it");
    } finally {
      await cursor.close();
    }
  });

  it("refuses an API address other than this machine's, which would be sent Cursor's key", async () => {
    const { code, output } = await runAgent("https://api.example.test", ["--repo", "https://github.com/example-org/repo"]);
    assert.equal(code, 64);
    assert.match(output, /RERAIL_CURSOR_API/u);
  });
});
