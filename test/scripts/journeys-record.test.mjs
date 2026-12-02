// The release journeys' pass record (scripts/release/candidates/journeys-record.mjs): `resolve` names the candidate set
// a run tests, `check` lets a promotion through only when a passing run recorded exactly the set npm holds now, and
// `summary` writes the run's failures, the known bugs a run found fixed, and the agent journeys that passed only on
// their retry. npm and the GitHub API are stubbed: these tests reach no network.
//
//   node --test test/scripts/journeys-record.test.mjs   (part of npm run test:scripts)

import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, describe, it } from "node:test";
import { candidateSetHash } from "../../scripts/release/candidates/candidate-set.mjs";
import { main } from "../../scripts/release/candidates/journeys-record.mjs";

const scratch = mkdtempSync(join(tmpdir(), "journeys-record-"));
after(() => rmSync(scratch, { recursive: true, force: true }));

/** A repository with two published packs and a private one, which no candidate set holds. */
function repository() {
  const root = mkdtempSync(join(scratch, "repo-"));
  for (const [id, manifest] of Object.entries({
    react: { name: "@neralabs/rerail-pack-react" },
    python: { name: "@neralabs/rerail-pack-python" },
    "data-layer": { name: "@neralabs/rerail-pack-data-layer", private: true },
  })) {
    mkdirSync(join(root, "packs", id), { recursive: true });
    writeFileSync(join(root, "packs", id, "package.json"), JSON.stringify(manifest));
  }
  return root;
}

/** npm as it is on the day of the check: core 0.2.3 on next, each pack's next newer than its latest. */
const PACKUMENTS = {
  "@neralabs/rerail": { "dist-tags": { latest: "0.2.2", next: "0.2.3" }, versions: { "0.2.2": {}, "0.2.3": {} } },
  "@neralabs/rerail-pack-react": {
    "dist-tags": { latest: "0.1.12", next: "0.1.13" },
    versions: { "0.1.12": { peerDependencies: { "@neralabs/rerail": ">=0.2.0" } }, "0.1.13": { peerDependencies: { "@neralabs/rerail": ">=0.2.0" } } },
  },
  "@neralabs/rerail-pack-python": {
    "dist-tags": { latest: "0.3.0", next: "0.3.1" },
    versions: { "0.3.0": { peerDependencies: { "@neralabs/rerail": ">=0.2.0" } }, "0.3.1": { peerDependencies: { "@neralabs/rerail": ">=0.2.0" } } },
  },
};
const view = async (name) => {
  const packument = PACKUMENTS[name];
  if (packument === undefined) throw new Error(`npm view ${name}: not stubbed`);
  return packument;
};
/** The set those packuments give for core 0.2.3, and its hash, which names the pass artifact. */
const SET = { core: "0.2.3", packs: { "@neralabs/rerail-pack-python": "0.3.1", "@neralabs/rerail-pack-react": "0.1.13" } };
const HASH = candidateSetHash(SET);

const REPOSITORY_ID = 1001;
/** An artifact as the GitHub API lists it, from a run of this repository on `branch`. */
function artifact(name, { expired = false, branch = "main", headRepositoryId = REPOSITORY_ID, runId = 77 } = {}) {
  return {
    id: runId * 10,
    name,
    expired,
    expires_at: expired ? "2026-01-01T00:00:00Z" : "2027-03-01T00:00:00Z",
    workflow_run: { id: runId, repository_id: REPOSITORY_ID, head_repository_id: headRepositoryId, head_branch: branch, head_sha: "abc123" },
  };
}

/** A GitHub API whose artifact listing holds `artifacts`, ignoring the name filter as a test of the script's own. */
function github(artifacts, { status = 200 } = {}) {
  const requests = [];
  const fetch = async (url, init) => {
    requests.push({ url: String(url), headers: init?.headers ?? {} });
    return new Response(JSON.stringify({ total_count: artifacts.length, artifacts }), { status, headers: { "content-type": "application/json" } });
  };
  return { fetch, requests };
}

const ENV = { GITHUB_REPOSITORY: "neralabs/rerail", GH_TOKEN: "token-for-tests", GITHUB_API_URL: "https://api.github.test", GITHUB_SERVER_URL: "https://github.test" };

/** Runs the script's entry point with npm, GitHub, the environment and output stubbed: its exit code and what it printed. */
async function run(argv, { fetch = github([]).fetch, env = ENV } = {}) {
  const lines = [];
  const code = await main(argv, { view, fetch, env, root: repository(), cwd: mkdtempSync(join(scratch, "cwd-")), print: (line) => lines.push(line) });
  return { code, output: lines.join("\n") };
}

describe("journeys-record check", () => {
  it("passes when a run recorded a pass on exactly the candidate set npm holds now", async () => {
    const api = github([artifact(`journeys-pass-${HASH}`)]);
    const { code, output } = await run(["check", "--core", "0.2.3"], { fetch: api.fetch });
    assert.equal(code, 0, output);
    assert.match(output, /https:\/\/github\.test\/neralabs\/rerail\/actions\/runs\/77/u);
    // One listing, by the artifact's exact name, authenticated.
    assert.equal(api.requests.length, 1);
    assert.equal(api.requests[0].url, `https://api.github.test/repos/neralabs/rerail/actions/artifacts?name=journeys-pass-${HASH}&per_page=100`);
    assert.equal(api.requests[0].headers.authorization, "Bearer token-for-tests");
  });

  it("resolves core's next when asked for next, so the packs' promotion checks the set as it stands", async () => {
    const { code, output } = await run(["check", "--core", "next"], { fetch: github([artifact(`journeys-pass-${HASH}`)]).fetch });
    assert.equal(code, 0, output);
  });

  it("refuses a stale pass: a record for another set, naming the set now, its hash and the command that runs the journeys on it", async () => {
    const stale = candidateSetHash({ core: "0.2.3", packs: { ...SET.packs, "@neralabs/rerail-pack-react": "0.1.12" } });
    const { code, output } = await run(["check", "--core", "next"], { fetch: github([artifact(`journeys-pass-${stale}`)]).fetch });
    assert.equal(code, 1);
    assert.match(output, new RegExp(HASH, "u"));
    assert.match(output, /@neralabs\/rerail 0\.2\.3/u);
    assert.match(output, /@neralabs\/rerail-pack-react 0\.1\.13/u);
    assert.match(output, /@neralabs\/rerail-pack-python 0\.3\.1/u);
    assert.ok(output.includes("gh workflow run journeys.yml --ref main -f core=next"), output);
  });

  it("refuses an expired pass, saying it expired", async () => {
    const { code, output } = await run(["check", "--core", "0.2.3"], { fetch: github([artifact(`journeys-pass-${HASH}`, { expired: true })]).fetch });
    assert.equal(code, 1);
    assert.match(output, /expired/u);
    assert.ok(output.includes("gh workflow run journeys.yml --ref main -f core=0.2.3"), output);
  });

  it("refuses a pass a fork or a branch other than main or a release tag recorded, since such a run can upload any artifact", async () => {
    for (const record of [artifact(`journeys-pass-${HASH}`, { headRepositoryId: 9999 }), artifact(`journeys-pass-${HASH}`, { branch: "someone/branch" })]) {
      const { code, output } = await run(["check", "--core", "0.2.3"], { fetch: github([record]).fetch });
      assert.equal(code, 1, output);
    }
    const tagged = await run(["check", "--core", "0.2.3"], { fetch: github([artifact(`journeys-pass-${HASH}`, { branch: "v0.2.3" })]).fetch });
    assert.equal(tagged.code, 0, tagged.output);
  });

  it("fails with exit code 2, not as a missing pass, when the GitHub API cannot be read", async () => {
    const { code, output } = await run(["check", "--core", "0.2.3"], { fetch: github([], { status: 403 }).fetch });
    assert.equal(code, 2);
    assert.match(output, /403/u);
  });
});

describe("journeys-record resolve", () => {
  it("writes the candidate set with its hash, prints the hash, and sets the step's outputs", async () => {
    const outputs = join(mkdtempSync(join(scratch, "outputs-")), "github-output");
    writeFileSync(outputs, "");
    const out = join(mkdtempSync(join(scratch, "set-")), "candidate-set.json");
    const { code, output } = await run(["resolve", "--core", "next", "--out", out], { env: { ...ENV, GITHUB_OUTPUT: outputs } });
    assert.equal(code, 0, output);
    assert.equal(output.trim(), HASH);
    assert.deepEqual(JSON.parse(readFileSync(out, "utf8")), { ...SET, leftOut: {}, hash: HASH });
    assert.equal(readFileSync(outputs, "utf8"), `hash=${HASH}\ncore=0.2.3\n`);
  });
});

describe("journeys-record summary", () => {
  /** A lane's results: vitest's JSON report, and the run's log, which holds the agent tier's retry annotations. */
  function lane(results, name, report, log = "") {
    const folder = join(results, `journeys-results-${name}`);
    mkdirSync(folder, { recursive: true });
    if (report !== undefined) writeFileSync(join(folder, "results.json"), JSON.stringify(report));
    writeFileSync(join(folder, "journeys.log"), log);
  }
  const test = (fullName, status, failure) => ({ fullName, title: fullName, status, failureMessages: failure === undefined ? [] : [failure] });
  const report = (file, tests) => ({
    numPassedTests: tests.filter((one) => one.status === "passed").length,
    numFailedTests: tests.filter((one) => one.status === "failed").length,
    testResults: [{ name: `/home/runner/work/rerail/rerail/${file}`, assertionResults: tests }],
  });

  it("lists failures only, with the passed count, known bugs found fixed as switch-ons, and agent journeys that passed only on their retry", async () => {
    const results = mkdtempSync(join(scratch, "results-"));
    lane(results, "scripted-linux", report("journeys/flows/upgrade.journey.ts", [
      test("upgrade keeps the created rule", "passed"),
      test("upgrade moves the packs", "failed", "AssertionError: expected '0.1.12' to be '0.1.13'\n    at upgrade.journey.ts:40:3"),
      test("known bug #642: the daemon restarts after an update", "failed", "Error: known bug #642 no longer holds: its assertion passed. Make the check a plain test, and take the issue out of KNOWN_BUGS."),
      test("known bug #731: rule mode has no control", "passed"),
    ]));
    // A1 failed its first attempt and passed its second; A3 failed both, so it is a failure, not a retry that passed.
    lane(results, "agent-linux", report("journeys/agent/skills.journey.ts", [
      test("agent tier A1 the install skill sets Rerail up", "passed"),
      test("agent tier A3 bug report files nothing", "failed", "Error: no shell call ran support-bundle"),
    ]), [
      " RUN  v5.1.0",
      "",
      "::warning title=Agent journey retried::agent tier > A1 the install skill sets Rerail up: attempt 1 of 2 failed, so another runs in a fresh sandbox: the model stalled%0Aat its second turn",
      "",
      "::warning title=Agent journey retried::agent tier > A3 bug report files nothing: attempt 1 of 2 failed, so another runs in a fresh sandbox: no shell call ran support-bundle",
    ].join("\n"));
    // A lane whose job failed before vitest wrote its report.
    lane(results, "scripted-windows", undefined);

    const { code, output } = await run(["summary", "--results", results, "--lanes", "scripted-linux,scripted-windows,agent-linux", "--run-url", "https://github.test/runs/5"]);
    assert.equal(code, 0, output);
    assert.match(output, /\*\*3 passed\*\*, 3 failed, 1 lane wrote no results\./u);
    assert.match(output, /scripted-linux.*journeys\/flows\/upgrade\.journey\.ts.*upgrade moves the packs.*expected '0\.1\.12' to be '0\.1\.13'/u);
    assert.doesNotMatch(output, /upgrade keeps the created rule/u);
    assert.match(output, /fixed: switch on.*#642/u);
    assert.match(output, /scripted-windows.*no results/u);
    assert.match(output, /agent-linux.*A3 bug report files nothing.*no shell call ran support-bundle/u);
    assert.match(output, /passed on retry\n\n- agent-linux: agent tier A1 the install skill sets Rerail up \(first attempt: the model stalled\)/u);
    assert.doesNotMatch(output, /passed on retry[\s\S]*A3 bug report/u);
    assert.match(output, /https:\/\/github\.test\/runs\/5/u);
  });

  it("says every journey passed, with the count, when nothing failed", async () => {
    const results = mkdtempSync(join(scratch, "results-"));
    lane(results, "scripted-linux", report("journeys/flows/upgrade.journey.ts", [test("upgrade keeps the created rule", "passed")]));
    const { code, output } = await run(["summary", "--results", results, "--lanes", "scripted-linux"]);
    assert.equal(code, 0, output);
    assert.match(output, /\*\*1 passed\*\*, none failed/u);
    assert.doesNotMatch(output, /Failures|fixed: switch on|retry/u);
  });
});

describe("journeys-record redact", () => {
  it("blanks each named variable's value in every file under the folder, leaving other files byte for byte", async () => {
    const folder = mkdtempSync(join(scratch, "artifacts-"));
    mkdirSync(join(folder, "sandboxes", "rerail-journey-a", "artifacts"), { recursive: true });
    const transcript = join(folder, "sandboxes", "rerail-journey-a", "artifacts", "claude-1.jsonl");
    writeFileSync(transcript, '{"tool_result":"AZURE=sk-secret-azure-value CURSOR=crsr-secret-value"}\n');
    const binary = join(folder, "trace.zip");
    const bytes = Buffer.from([0x50, 0x4b, 0x03, 0x04, 0xff, 0xfe, 0x00, 0x80]);
    writeFileSync(binary, bytes);
    const env = { ...ENV, AZURE_OPENAI_API_KEY: "sk-secret-azure-value", CURSOR_API_KEY: "crsr-secret-value" };
    const { code, output } = await run(["redact", "--folder", folder, "--variables", "AZURE_OPENAI_API_KEY,CURSOR_API_KEY"], { env });
    assert.equal(code, 0, output);
    assert.equal(readFileSync(transcript, "utf8"), '{"tool_result":"AZURE=*** CURSOR=***"}\n');
    assert.deepEqual(readFileSync(binary), bytes);
    assert.match(output, /1 file/u);
  });

  it("changes nothing when the variables are unset", async () => {
    const folder = mkdtempSync(join(scratch, "artifacts-"));
    writeFileSync(join(folder, "log.txt"), "nothing secret\n");
    const { code } = await run(["redact", "--folder", folder, "--variables", "AZURE_OPENAI_API_KEY"]);
    assert.equal(code, 0);
    assert.equal(readFileSync(join(folder, "log.txt"), "utf8"), "nothing secret\n");
  });
});

describe("journeys-record usage", () => {
  it("refuses an unknown command or a missing --core, printing how to call it", async () => {
    for (const argv of [["promote"], ["check"], ["resolve", "--core"]]) {
      const { code, output } = await run(argv);
      assert.equal(code, 2, argv.join(" "));
      assert.match(output, /journeys-record\.mjs (resolve|check|summary)/u);
    }
  });
});
