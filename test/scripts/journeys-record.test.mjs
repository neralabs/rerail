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
import { candidateSetHash, NOT_ON_NPM, publishedPackNames } from "../../scripts/release/candidates/candidate-set.mjs";
import { findRecord, main } from "../../scripts/release/candidates/journeys-record.mjs";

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
const REPOSITORY = "neralabs/rerail";
/** Commits on main in the stubbed API; `abc123` is every run's by default. */
const ON_MAIN = new Set(["abc123", "fed999"]);

/**
 * An artifact as the GitHub API lists it, with the workflow run that uploaded it: by default a successful dispatch run
 * of journeys.yml on main in this repository, at a commit on main. `run` overrides the run's fields.
 */
function artifact(name, { expired = false, runId = 77, run = {} } = {}) {
  return {
    id: runId * 10,
    name,
    expired,
    expires_at: expired ? "2026-01-01T00:00:00Z" : "2027-03-01T00:00:00Z",
    workflow_run: { id: runId, repository_id: REPOSITORY_ID, head_repository_id: REPOSITORY_ID, head_branch: "main", head_sha: "abc123" },
    run: {
      id: runId,
      event: "workflow_dispatch",
      path: ".github/workflows/journeys.yml",
      head_branch: "main",
      head_sha: "abc123",
      status: "completed",
      conclusion: "success",
      repository: { id: REPOSITORY_ID, full_name: REPOSITORY },
      head_repository: { id: REPOSITORY_ID, full_name: REPOSITORY },
      ...run,
    },
  };
}

/** What the stubbed API answers for `url`, or undefined for a 404. */
function answer(url, artifacts, { tags, listed }) {
  const runId = /\/actions\/runs\/(\d+)$/u.exec(url)?.[1];
  const tag = /\/git\/ref\/tags\/([^/]+)$/u.exec(url)?.[1];
  const compared = /\/compare\/main\.\.\.([^/]+)$/u.exec(url)?.[1];
  if (tag !== undefined) return tags[decodeURIComponent(tag)] === undefined ? undefined : { object: { type: "commit", sha: tags[decodeURIComponent(tag)] } };
  if (runId !== undefined) return artifacts.find((one) => String(one.run.id) === runId)?.run;
  // compare/main...<sha>: `behind` when main descends from the commit, `ahead` when the commit is on a branch off main.
  if (compared !== undefined) return { status: ON_MAIN.has(compared) ? "behind" : "ahead" };
  return { total_count: listed.length, artifacts: listed };
}

/**
 * A GitHub API whose artifact listing holds `artifacts` (ignoring the name filter, as a test of the script's own), whose
 * runs are theirs, whose tags are `tags`, and whose main holds ON_MAIN. `status` answers every request that finds
 * something.
 */
function github(artifacts, { status = 200, tags = { "v0.2.3": "abc123", "v0.2.3-next.1": "abc123" } } = {}) {
  const requests = [];
  const listed = artifacts.map(({ run: _run, ...rest }) => rest);
  const fetch = async (url, init) => {
    requests.push({ url: String(url), headers: init?.headers ?? {} });
    const body = answer(String(url), artifacts, { tags, listed });
    return new Response(JSON.stringify(body ?? {}), { status: body === undefined ? 404 : status, headers: { "content-type": "application/json" } });
  };
  return { fetch, requests };
}

const ENV = { GITHUB_REPOSITORY: "neralabs/rerail", GH_TOKEN: "token-for-tests", GITHUB_API_URL: "https://api.github.test", GITHUB_SERVER_URL: "https://github.test" };

/** Runs the script's entry point with npm, GitHub, the environment and output stubbed: its exit code and what it printed. */
async function run(argv, { fetch = github([]).fetch, env = ENV, npm = view } = {}) {
  const lines = [];
  const root = repository();
  const packNames = async () => publishedPackNames(root);
  const code = await main(argv, { view: npm, packNames, fetch, env, root, cwd: mkdtempSync(join(scratch, "cwd-")), print: (line) => lines.push(line) });
  return { code, output: lines.join("\n") };
}

describe("journeys-record findRecord", () => {
  // The consumer canaries' results (canaries.mjs show) are found the same way as a pass: any run can upload an artifact
  // of any name, so only one from a run that could record a pass counts.
  it("finds the newest record from a run that could record a pass, past a newer one that could not", async () => {
    const name = "journeys-canaries-abc";
    const refused = artifact(name, { runId: 90, run: { head_branch: "feature" } });
    const accepted = artifact(name, { runId: 80 });
    const { pass, refusals } = await findRecord(name, { env: ENV, fetch: github([refused, accepted]).fetch });
    assert.equal(pass.workflow_run.id, 80);
    assert.equal(refusals.length, 1);
    assert.match(refusals[0], /run 90: a run on feature/u);
  });

  it("finds none when no run that could record a pass uploaded one", async () => {
    const { pass } = await findRecord("journeys-canaries-abc", { env: ENV, fetch: github([]).fetch });
    assert.equal(pass, undefined);
  });
});

describe("journeys-record check", () => {
  it("passes when a run recorded a pass on exactly the candidate set npm holds now", async () => {
    const api = github([artifact(`journeys-pass-${HASH}`)]);
    const { code, output } = await run(["check", "--core", "0.2.3"], { fetch: api.fetch });
    assert.equal(code, 0, output);
    assert.match(output, /https:\/\/github\.test\/neralabs\/rerail\/actions\/runs\/77/u);
    // The listing, by the artifact's exact name; the run that uploaded it; that no tag is named main; that its commit is
    // on main. All authenticated.
    assert.deepEqual(api.requests.map((request) => request.url), [
      `https://api.github.test/repos/neralabs/rerail/actions/artifacts?name=journeys-pass-${HASH}&per_page=100`,
      "https://api.github.test/repos/neralabs/rerail/actions/runs/77",
      "https://api.github.test/repos/neralabs/rerail/git/ref/tags/main",
      "https://api.github.test/repos/neralabs/rerail/compare/main...abc123",
    ]);
    for (const request of api.requests) assert.equal(request.headers.authorization, "Bearer token-for-tests");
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

  it("counts a release run's pass on its tag, and the checking run's own pass while that run still waits for approval", async () => {
    const tagged = artifact(`journeys-pass-${HASH}`, { run: { event: "push", path: ".github/workflows/release.yml", head_branch: "v0.2.3" } });
    assert.equal((await run(["check", "--core", "0.2.3"], { fetch: github([tagged]).fetch })).code, 0);
    const preview = artifact(`journeys-pass-${HASH}`, { run: { event: "push", path: ".github/workflows/release.yml", head_branch: "v0.2.3-next.1" } });
    assert.equal((await run(["check", "--core", "0.2.3"], { fetch: github([preview]).fetch })).code, 0);
    const waiting = artifact(`journeys-pass-${HASH}`, { runId: 88, run: { event: "push", path: ".github/workflows/release.yml", head_branch: "v0.2.3", status: "waiting", conclusion: null } });
    assert.equal((await run(["check", "--core", "0.2.3"], { fetch: github([waiting]).fetch, env: { ...ENV, GITHUB_RUN_ID: "88" } })).code, 0);
  });

  // Any run can upload an artifact of any name, and the hash is computable from public npm.
  for (const [what, record, reason, options = {}] of [
    ["a fork's run", { run: { head_repository: { id: 9999, full_name: "someone/rerail" } } }, /a run of someone\/rerail's code/u],
    ["a pull_request run whose head is a branch named main", { run: { event: "pull_request", path: ".github/workflows/release-packs.yml" } }, /a pull_request run/u],
    ["a run of a workflow that does not run the journeys", { run: { path: ".github/workflows/ci.yml" } }, /a run of \.github\/workflows\/ci\.yml/u],
    ["a run on main at a commit not on main", { run: { head_sha: "0ff0ff" } }, /a run at 0ff0ff, which is not on main/u],
    ["a run on a release tag at a commit not on main", { run: { event: "push", head_branch: "v9.9.9-x", head_sha: "0ff0ff" } }, /a run at 0ff0ff, which is not on main/u, { tags: { "v9.9.9-x": "0ff0ff" } }],
    ["a run on main while a tag named main exists", {}, /a tag named main exists/u, { tags: { main: "abc123" } }],
    ["a run on a branch named like a release tag, with no such tag", { run: { head_branch: "v1.2.3-x" } }, /a run on v1\.2\.3-x, which is not a release tag at the run's commit/u],
    ["a run on a branch that starts like a release tag", { run: { head_branch: "v0.2.3/fix" } }, /a run on v0\.2\.3\/fix, not main or a release tag/u],
    ["a run on a branch named as a release tag, at another commit", { run: { head_branch: "v0.2.3", head_sha: "fed999" } }, /a run on v0\.2\.3, which is not a release tag at the run's commit/u],
    ["a run on another branch", { run: { head_branch: "someone/branch" } }, /a run on someone\/branch/u],
    ["a run on a release tag that no longer exists, naming no commit", { run: { head_branch: "v0.2.4", head_sha: undefined } }, /a run on v0\.2\.4, which is not a release tag at the run's commit/u],
    ["a run that failed", { run: { conclusion: "failure" } }, /a run that did not succeed \(failure\)/u],
    ["another run still in progress", { run: { status: "waiting", conclusion: null } }, /a run that did not succeed \(waiting\)/u],
  ]) {
    it(`refuses a pass recorded by ${what}, saying why`, async () => {
      const { code, output } = await run(["check", "--core", "0.2.3"], { fetch: github([artifact(`journeys-pass-${HASH}`, record)], options).fetch });
      assert.equal(code, 1, output);
      assert.match(output, reason);
      assert.ok(output.includes("gh workflow run journeys.yml --ref main -f core=0.2.3"), output);
    });
  }

  // docs/release.md, "Promoting": core's promotion is approved first, so the packs' check then resolves core's
  // `latest` to the version core's own release run tested, and that run's pass covers the packs' promotion.
  it("counts core's release run pass for the packs' promotion once core's latest is that version", async () => {
    const promoted = { ...PACKUMENTS, "@neralabs/rerail": { "dist-tags": { latest: "0.2.3", next: "0.2.3" }, versions: { "0.2.2": {}, "0.2.3": {} } } };
    const release = artifact(`journeys-pass-${HASH}`, { run: { event: "push", path: ".github/workflows/release.yml", head_branch: "v0.2.3" } });
    const promote = JSON.stringify([{ id: "react", version: "0.1.13", hold: false, putBack: false }]);
    const { code, output } = await run(["check", "--core", "latest", "--promote", promote], { fetch: github([release]).fetch, npm: async (name) => promoted[name] });
    assert.equal(code, 0, output);
  });

  it("refuses a pack promotion, other than a put-back, to a version the passing set does not hold, promoting none", async () => {
    const pass = github([artifact(`journeys-pass-${HASH}`)]);
    const promote = (entries) => run(["check", "--core", "next", "--promote", JSON.stringify(entries)], { fetch: pass.fetch });
    const tested = await promote([{ id: "react", version: "0.1.13", hold: false, putBack: false }]);
    assert.equal(tested.code, 0, tested.output);
    // A hold above latest moves latest forward, so it too must be the version the passing set tested.
    const untested = await promote([{ id: "react", version: "0.1.14", hold: true, putBack: false }, { id: "python", version: "0.3.1", hold: false, putBack: false }]);
    assert.equal(untested.code, 1, untested.output);
    assert.match(untested.output, /no pack is promoted/u);
    assert.match(untested.output, /@neralabs\/rerail-pack-react 0\.1\.14: the set holds 0\.1\.13/u);
    assert.doesNotMatch(untested.output, /rerail-pack-python 0\.3\.1:/u);
  });

  it("needs no pass for put-backs alone, read from npm's latest as it runs, not from the plan", async () => {
    const promote = (entries, options) => run(["check", "--core", "next", "--promote", JSON.stringify(entries)], options);
    // No pass recorded at all: a hold at or below latest moves latest back or nowhere.
    for (const version of ["0.1.10", "0.1.12"]) {
      const putBack = await promote([{ id: "react", version, hold: true, putBack: true }], { fetch: github([]).fetch });
      assert.equal(putBack.code, 0, putBack.output);
      assert.match(putBack.output, /no journeys pass is needed/u);
    }
    // The plan called it a put-back, but latest fell below the hold before the approval: it now moves latest forward.
    const fallen = { ...PACKUMENTS, "@neralabs/rerail-pack-react": { ...PACKUMENTS["@neralabs/rerail-pack-react"], "dist-tags": { latest: "0.1.9", next: "0.1.13" } } };
    const moved = await promote([{ id: "react", version: "0.1.10", hold: true, putBack: true }], { fetch: github([artifact(`journeys-pass-${HASH}`)]).fetch, npm: async (name) => fallen[name] });
    assert.equal(moved.code, 1, moved.output);
    assert.match(moved.output, /@neralabs\/rerail-pack-react 0\.1\.10: the set holds 0\.1\.13/u);
  });

  it("fails with exit code 2 when a run's provenance cannot be read, rather than count or refuse its pass", async () => {
    const records = [artifact(`journeys-pass-${HASH}`)];
    const fetch = async (url, init) => (String(url).includes("/compare/") ? new Response("boom", { status: 502 }) : github(records).fetch(url, init));
    const { code, output } = await run(["check", "--core", "0.2.3"], { fetch });
    assert.equal(code, 2, output);
    assert.match(output, /502/u);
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

  it("leaves out a pack that merged before npm has it, saying so, instead of failing", async () => {
    const out = join(mkdtempSync(join(scratch, "set-")), "candidate-set.json");
    const unpublished = async (name) => (name === "@neralabs/rerail-pack-python" ? undefined : view(name));
    const { code, output } = await run(["resolve", "--core", "next", "--out", out], { npm: unpublished });
    assert.equal(code, 0, output);
    const set = JSON.parse(readFileSync(out, "utf8"));
    assert.deepEqual(set.packs, { "@neralabs/rerail-pack-react": "0.1.13" });
    assert.deepEqual(set.leftOut, { "@neralabs/rerail-pack-python": NOT_ON_NPM });
  });
});

describe("journeys-record summary", () => {
  /** A job's results: vitest's JSON report, and the run's log, which holds the agent tier's retry annotations. */
  function job(results, name, report, log = "") {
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
    job(results, "scripted-linux", report("journeys/flows/upgrade.journey.ts", [
      test("upgrade keeps the created rule", "passed"),
      test("upgrade moves the packs", "failed", "AssertionError: expected '0.1.12' to be '0.1.13'\n    at upgrade.journey.ts:40:3"),
      test("known bug #642: the daemon restarts after an update", "failed", "Error: known bug #642 no longer holds: its assertion passed. Make the check a plain test, and take the issue out of KNOWN_BUGS."),
      test("known bug #731: rule mode has no control", "passed"),
    ]));
    // A1 failed its first attempt and passed its second; A3 failed both, so it is a failure, not a retry that passed.
    job(results, "agent-linux", report("journeys/agent/skills.journey.ts", [
      test("agent tier A1 the install skill sets Rerail up", "passed"),
      test("agent tier A3 bug report files nothing", "failed", "Error: no shell call ran support-bundle"),
    ]), [
      " RUN  v5.1.0",
      "",
      "::warning title=Agent journey retried::agent tier > A1 the install skill sets Rerail up: attempt 1 of 2 failed, so another runs in a fresh sandbox: the model stalled%0Aat its second turn",
      "",
      "::warning title=Agent journey retried::agent tier > A3 bug report files nothing: attempt 1 of 2 failed, so another runs in a fresh sandbox: no shell call ran support-bundle",
    ].join("\n"));
    // A job that ended before vitest wrote its report.
    job(results, "scripted-windows", undefined);

    const { code, output } = await run(["summary", "--results", results, "--jobs", "scripted-linux,scripted-windows,agent-linux", "--run-url", "https://github.test/runs/5"]);
    assert.equal(code, 0, output);
    assert.match(output, /\*\*3 passed\*\*, 3 failed, 1 job wrote no results\./u);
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
    job(results, "scripted-linux", report("journeys/flows/upgrade.journey.ts", [test("upgrade keeps the created rule", "passed")]));
    const { code, output } = await run(["summary", "--results", results, "--jobs", "scripted-linux"]);
    assert.equal(code, 0, output);
    assert.match(output, /\*\*1 passed\*\*, none failed/u);
    assert.doesNotMatch(output, /Failures|fixed: switch on|retry/u);
    const recorded = await run(["summary", "--results", results, "--jobs", "scripted-linux", "--recorded", "success"]);
    assert.doesNotMatch(recorded.output, /No pass was recorded/u);
  });

  // Every job passed, but `record` refused: the set moved during the run, or the run tested another `ref`.
  it("says no pass was recorded when the record job did not succeed, however many journeys passed", async () => {
    const results = mkdtempSync(join(scratch, "results-"));
    job(results, "scripted-linux", report("journeys/flows/upgrade.journey.ts", [test("upgrade keeps the created rule", "passed")]));
    for (const result of ["failure", "skipped"]) {
      const { code, output } = await run(["summary", "--results", results, "--jobs", "scripted-linux", "--recorded", result]);
      assert.equal(code, 0, output);
      assert.match(output, /\*\*1 passed\*\*, none failed/u);
      assert.match(output, new RegExp(`\\*\\*No pass was recorded\\*\\* \\(the record job: ${result}\\)`, "u"));
    }
  });
});

describe("journeys-record summary of a journey whose set-up failed", () => {
  // vitest 5.1's JSON report and default output (coloured, as on GitHub's runners) for two files: a describe whose
  // beforeAll threw, beside one that passed a known bug's check, and a file-level beforeAll that threw. The report marks
  // each test of a failed set-up skipped and its file failed; only the file-level hook's error is in the report.
  const REPORT = {
    numTotalTests: 4, numPassedTests: 1, numFailedTests: 0, numPendingTests: 3, numTodoTests: 0, success: false,
    testResults: [
      {
        assertionResults: [
          { ancestorTitles: ["fresh install"], fullName: "fresh install checks one thing", status: "skipped", title: "checks one thing", failureMessages: [], meta: {} },
          { ancestorTitles: ["fresh install"], fullName: "fresh install checks another", status: "skipped", title: "checks another", failureMessages: [], meta: {} },
          { ancestorTitles: ["shell writes"], fullName: "shell writes known bug #1325: cursor: a shell write in another worktree is no session's", status: "passed", title: "known bug #1325: cursor: a shell write in another worktree is no session's", duration: 0.8, failureMessages: [], meta: {} },
        ],
        status: "failed",
        message: "",
        name: "/home/runner/work/rerail/rerail/journeys/flows/fresh-install.journey.ts",
      },
      {
        assertionResults: [{ ancestorTitles: [], fullName: "one", status: "skipped", title: "one", failureMessages: [], meta: {} }],
        status: "failed",
        message: "set-up at the top failed",
        name: "/home/runner/work/rerail/rerail/journeys/flows/day-two.journey.ts",
      },
    ],
  };
  const LOG = [
    " \u001b[46m RUN \u001b[49m \u001b[36mv5.1.0 \u001b[39m\u001b[90m/home/runner/work/rerail/rerail\u001b[39m",
    "",
    "\u001b[31m⎯⎯⎯⎯⎯⎯ Failed Suites 2 ⎯⎯⎯⎯⎯⎯⎯\u001b[39m",
    "",
    "\u001b[41m\u001b[1m FAIL \u001b[22m\u001b[49m journeys/flows/fresh-install.journey.ts\u001b[2m > \u001b[22mfresh install",
    "\u001b[31m\u001b[1mError\u001b[22m: rerail version printed \"\" (exit 1), not \"rerail 0.2.2\"\u001b[39m",
    "\u001b[36m \u001b[2m❯\u001b[22m journeys/flows/fresh-install.journey.ts:\u001b[2m4:11\u001b[22m\u001b[39m",
    "",
    "\u001b[41m\u001b[1m FAIL \u001b[22m\u001b[49m journeys/flows/day-two.journey.ts\u001b[2m [ journeys/flows/day-two.journey.ts ]\u001b[22m",
    "\u001b[31m\u001b[1mError\u001b[22m: set-up at the top failed\u001b[39m",
  ].join("\n");

  function results(report, log = LOG) {
    const folder = mkdtempSync(join(scratch, "results-"));
    mkdirSync(join(folder, "journeys-results-scripted-linux"), { recursive: true });
    writeFileSync(join(folder, "journeys-results-scripted-linux", "results.json"), JSON.stringify(report));
    writeFileSync(join(folder, "journeys-results-scripted-linux", "journeys.log"), log);
    return folder;
  }

  it("counts each failed set-up as a failure, with its error from the report or the log", async () => {
    const { code, output } = await run(["summary", "--results", results(REPORT), "--jobs", "scripted-linux"]);
    assert.equal(code, 0, output);
    assert.match(output, /\*\*1 passed\*\*, 2 failed\./u);
    assert.match(output, /\| scripted-linux \| `journeys\/flows\/fresh-install\.journey\.ts` \| set-up failed \(beforeAll\) in fresh install, so its tests did not run \| Error: rerail version printed "" \(exit 1\), not "rerail 0\.2\.2" \|/u);
    assert.match(output, /\| scripted-linux \| `journeys\/flows\/day-two\.journey\.ts` \| set-up failed \(beforeAll\), so its tests did not run \| set-up at the top failed \|/u);
  });

  it("counts a failed teardown after passing tests as a failure, saying its tests ran", async () => {
    // vitest 5.1 for a describe whose afterAll threw (a sandbox whose port block was still held): its tests passed, the
    // file failed with no message, and the error is only in the log.
    const teardown = {
      numPassedTests: 2, numFailedTests: 0, success: false,
      testResults: [{
        assertionResults: [
          { ancestorTitles: ["a journey whose teardown fails"], fullName: "a journey whose teardown fails checks one thing", status: "passed", title: "checks one thing", failureMessages: [], meta: {} },
          { ancestorTitles: ["a journey whose teardown fails"], fullName: "a journey whose teardown fails checks another", status: "passed", title: "checks another", failureMessages: [], meta: {} },
        ],
        status: "failed",
        message: "",
        name: "/home/runner/work/rerail/rerail/journeys/flows/uninstall.journey.ts",
      }],
    };
    const log = [
      "\u001b[41m\u001b[1m FAIL \u001b[22m\u001b[49m journeys/flows/uninstall.journey.ts\u001b[2m > \u001b[22ma journey whose teardown fails",
      "\u001b[31m\u001b[1mError\u001b[22m: the sandbox's port block is still in use: port 20000 (pid 123)\u001b[39m",
    ].join("\n");
    const { output } = await run(["summary", "--results", results(teardown, log), "--jobs", "scripted-linux"]);
    assert.match(output, /\*\*2 passed\*\*, 1 failed\./u);
    assert.match(output, /uninstall\.journey\.ts` \| teardown failed \(afterAll\) in a journey whose teardown fails, after its tests passed \| Error: the sandbox's port block is still in use/u);
  });

  it("still counts a failed set-up whose error is in no log, saying where to look", async () => {
    const { output } = await run(["summary", "--results", results(REPORT, ""), "--jobs", "scripted-linux"]);
    assert.match(output, /2 failed/u);
    // With no suite named, the file's skipped tests beside a passed one leave which hook it was open.
    assert.match(output, /fresh-install\.journey\.ts` \| a set-up or teardown hook failed, so some of its tests did not run \| the error is in the job's log \|/u);
  });

  it("names a job whose vitest failed with no failed test or set-up, and one where no journey ran", async () => {
    const unhandled = { numPassedTests: 2, numFailedTests: 0, success: false, testResults: [{ name: "/r/journeys/flows/a.journey.ts", status: "passed", message: "", assertionResults: [{ title: "a", fullName: "a", status: "passed", failureMessages: [] }] }] };
    assert.match((await run(["summary", "--results", results(unhandled, ""), "--jobs", "scripted-linux"])).output, /scripted-linux \| \| \| vitest failed outside any test \(an unhandled error\); see the job's log/u);
    const skipped = { numPassedTests: 0, numFailedTests: 0, numPendingTests: 3, success: true, testResults: [] };
    assert.match((await run(["summary", "--results", results(skipped, ""), "--jobs", "scripted-linux"])).output, /1 failed[\s\S]*no journey ran: every one was skipped/u);
  });

  it("lists the known bugs whose checks found them still there, once each, and the packs the set left out", async () => {
    const report = { ...REPORT, testResults: [...REPORT.testResults, { name: "/r/journeys/flows/upgrade.journey.ts", status: "passed", message: "", assertionResults: [{ title: "known bug, not filed yet: the update installs every engine", fullName: "upgrade known bug, not filed yet: the update installs every engine", status: "passed", failureMessages: [] }] }] };
    const set = join(mkdtempSync(join(scratch, "set-")), "candidate-set.json");
    writeFileSync(set, JSON.stringify({ core: "0.2.3", packs: {}, leftOut: { "@neralabs/rerail-pack-prisma": "0.1.0 needs @neralabs/rerail >=0.2.3-0, which leaves out 0.2.2", "@neralabs/rerail-pack-fastapi": NOT_ON_NPM } }));
    const { output } = await run(["summary", "--results", results(report), "--jobs", "scripted-linux", "--set", set]);
    assert.match(output, /### Known bugs still open\n\n- known: #1325 cursor: a shell write in another worktree is no session's \(scripted-linux\)\n- known: not filed yet, the update installs every engine \(scripted-linux\)/u);
    assert.match(output, /### Packs left out of the candidate set, so not tested\n\n- @neralabs\/rerail-pack-fastapi: not on npm yet\n- @neralabs\/rerail-pack-prisma: 0\.1\.0 needs/u);
  });
});

describe("journeys-record summary when a report is broken", () => {
  it("never fails, naming the job whose report it could not read", async () => {
    const results = mkdtempSync(join(scratch, "results-"));
    mkdirSync(join(results, "journeys-results-scripted-linux"), { recursive: true });
    writeFileSync(join(results, "journeys-results-scripted-linux", "results.json"), '{"numPassedTests": 3, "testResu');
    const { code, output } = await run(["summary", "--results", results, "--jobs", "scripted-linux"]);
    assert.equal(code, 0, output);
    assert.match(output, /scripted-linux \| \| \| its results could not be read: .*JSON/u);
  });
});

describe("journeys-record ran", () => {
  const report = (counts) => {
    const file = join(mkdtempSync(join(scratch, "report-")), "results.json");
    writeFileSync(file, JSON.stringify({ numPassedTests: 0, numFailedTests: 0, numPendingTests: 0, numTodoTests: 0, ...counts }));
    return file;
  };

  it("passes when at least one journey ran, failed or passed", async () => {
    assert.equal((await run(["ran", "--report", report({ numPassedTests: 2, numPendingTests: 3 })])).code, 0);
    assert.equal((await run(["ran", "--report", report({ numFailedTests: 1 })])).code, 0);
  });

  it("fails a job that ran no journey, every one skipped, or wrote no report", async () => {
    const skipped = await run(["ran", "--report", report({ numPendingTests: 9 })]);
    assert.equal(skipped.code, 1);
    assert.match(skipped.output, /No journey ran \(9 skipped\)/u);
    const missing = await run(["ran", "--report", join(scratch, "no-such-results.json")]);
    assert.equal(missing.code, 1);
    assert.match(missing.output, /wrote no readable report/u);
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
