// The nightly release journeys' tracking issue (scripts/release/candidates/nightly-issue.mjs): one issue opened by the
// first night that fails, commented on by each later one, and closed by the first night that passes. The GitHub API is
// a stand-in here, so nothing is opened.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, describe, it } from "vitest";
import { MARKER, TITLE, failedComment, issueBody, main, nightOutcome, passedComment } from "../../scripts/release/candidates/nightly-issue.mjs";
import { removeFolderSync } from "../support/platform/remove-folder.ts";

const scratch = mkdtempSync(join(tmpdir(), "rerail-nightly-issue-"));
afterAll(() => removeFolderSync(scratch));

const COMMIT = "7c883c3d2a1f4b5e6978a0b1c2d3e4f5a6b7c8d9";
const BUILD = "0.2.5-main.g7c883c3";
const RUN_URL = "https://github.test/neralabs/rerail/actions/runs/5";
const BOT = { login: "github-actions[bot]" };

const test = (fullName, status, failure) => ({ fullName, title: fullName, status, failureMessages: failure === undefined ? [] : [failure] });

/** A results folder holding one job's vitest report of `tests`, all in one journey file. */
function results(job, file, tests) {
  const folder = mkdtempSync(join(scratch, "results-"));
  mkdirSync(join(folder, `journeys-results-${job}`));
  const report = { numPassedTests: tests.filter((one) => one.status === "passed").length, numFailedTests: tests.filter((one) => one.status === "failed").length, testResults: [{ name: `/home/runner/work/rerail/rerail/${file}`, assertionResults: tests }] };
  writeFileSync(join(folder, `journeys-results-${job}`, "results.json"), JSON.stringify(report));
  writeFileSync(join(folder, `journeys-results-${job}`, "journeys.log"), "");
  return folder;
}

const FAILED = () => results("scripted-macos", "journeys/flows/upgrade.journey.ts", [
  test("upgrade keeps the created rule", "passed"),
  test("upgrade moves `latest` to the build", "failed", "Error: npx @neralabs/rerail@0.2.4 update exited 1\n    at upgrade.journey.ts:40:3"),
  test("known bug #731: rule mode has no control", "failed", "Error: known bug #731 no longer holds: its assertion passed. Make the check a plain test, and take the issue out of KNOWN_BUGS."),
]);
const PASSED = () => results("scripted-macos", "journeys/flows/upgrade.journey.ts", [test("upgrade keeps the created rule", "passed")]);

/** A stand-in for the GitHub API that lists `open` as the open issues and records every other request. */
function api(open) {
  const requests = [];
  const fetch = async (url, { method, body }) => {
    const path = url.replace("https://api.github.test/repos/neralabs/rerail/", "");
    if (method !== "GET") requests.push({ method, path, body: JSON.parse(body) });
    return { ok: true, status: 200, json: async () => (method === "GET" ? open : { number: 77 }), text: async () => "" };
  };
  return { requests, fetch };
}

async function track(github, { folder, packageResult = "success", journeys }) {
  const lines = [];
  const env = { GITHUB_REPOSITORY: "neralabs/rerail", GITHUB_TOKEN: "token", GITHUB_API_URL: "https://api.github.test" };
  const argv = ["track", "--build", BUILD, "--commit", COMMIT, "--run-url", RUN_URL, "--package", packageResult, "--journeys", journeys, "--results", folder, "--jobs", "scripted-macos"];
  const code = await main(argv, { fetch: github.fetch, env, print: (line) => lines.push(line) });
  return { code, output: lines.join("\n") };
}

const tracking = (number) => ({ number, user: BOT, body: `The release journeys failed.\n\n${MARKER}` });

describe("nightOutcome", () => {
  it("is the build's failure before the journeys', and a pass only when both succeeded", () => {
    assert.equal(nightOutcome("success", "success"), "passed");
    assert.equal(nightOutcome("success", "failure"), "failed");
    // A journeys job that timed out or never started is no pass.
    assert.equal(nightOutcome("success", "cancelled"), "failed");
    assert.equal(nightOutcome("success", "skipped"), "failed");
    assert.equal(nightOutcome("failure", "skipped"), "build-failed");
    // The build is skipped when the job that names its version failed.
    assert.equal(nightOutcome("skipped", "skipped"), "build-failed");
  });
});

describe("nightly-issue track", () => {
  it("opens the issue on the first failed night, with the failures, the counts and the run, and no assignee or label", async () => {
    const github = api([]);
    const { code, output } = await track(github, { folder: FAILED(), journeys: "failure" });
    assert.equal(code, 0, output);
    assert.equal(output, "opened #77");
    assert.equal(github.requests.length, 1);
    const [{ method, path, body }] = github.requests;
    assert.deepEqual([method, path], ["POST", "issues"]);
    assert.deepEqual(Object.keys(body).sort(), ["body", "title"]);
    assert.equal(body.title, TITLE);
    assert.equal(body.body, [
      `The release journeys failed on the nightly build of main, \`${BUILD}\` (${COMMIT}).`,
      "",
      `**1 passed**, 2 failed. [Run](${RUN_URL})`,
      "",
      "- scripted-macos: ``journeys/flows/upgrade.journey.ts › upgrade moves `latest` to the build``",
      "  `Error: npx @neralabs/rerail@0.2.4 update exited 1`",
      "- scripted-macos: `journeys/flows/upgrade.journey.ts › known bug #731: rule mode has no control`",
      "  `known bug #731` no longer reproduces: make its check a plain test",
      "",
      "The nightly run comments here each night it fails, and closes this issue the first night it passes.",
      "",
      MARKER,
    ].join("\n"));
  });

  it("comments on the open issue on a later failed night", async () => {
    const github = api([tracking(41)]);
    const { output } = await track(github, { folder: FAILED(), journeys: "failure" });
    assert.equal(output, "commented on #41");
    assert.equal(github.requests.length, 1);
    assert.deepEqual([github.requests[0].method, github.requests[0].path], ["POST", "issues/41/comments"]);
    assert.match(github.requests[0].body.body, new RegExp(`^Failed again on \`${BUILD.replaceAll(".", "\\.")}\` \\(${COMMIT}\\)\\.\n\n\\*\\*1 passed\\*\\*, 2 failed\\. \\[Run\\]`, "u"));
    assert.doesNotMatch(github.requests[0].body.body, new RegExp(MARKER, "u"));
  });

  it("comments that the journeys passed and closes the issue, and does nothing when none is open", async () => {
    const github = api([tracking(41)]);
    const { output } = await track(github, { folder: PASSED(), journeys: "success" });
    assert.equal(output, "the journeys passed: closed #41");
    assert.deepEqual(github.requests, [
      { method: "POST", path: "issues/41/comments", body: { body: `Passed on \`${BUILD}\` (${COMMIT}): **1 passed**, none failed. [Run](${RUN_URL}). Closing.` } },
      { method: "PATCH", path: "issues/41", body: { state: "closed", state_reason: "completed" } },
    ]);
    const none = api([]);
    assert.equal((await track(none, { folder: PASSED(), journeys: "success" })).output, "the journeys passed, and no tracking issue is open");
    assert.deepEqual(none.requests, []);
  });

  it("says the build failed, whatever the journeys' folder holds", async () => {
    const github = api([]);
    await track(github, { folder: PASSED(), packageResult: "failure", journeys: "skipped" });
    assert.equal(github.requests[0].body.body.split("\n")[0], `The nightly build of main at ${COMMIT} failed, so no journey ran. [Run](${RUN_URL})`);
    assert.doesNotMatch(github.requests[0].body.body, /passed/u);
  });

  it("takes only an open issue the workflow's own token opened that holds the marker, never a pull request", async () => {
    const github = api([
      { number: 1, user: { login: "someone" }, body: MARKER },
      { number: 2, user: BOT, body: "another issue of the bot's" },
      { number: 3, user: BOT, body: MARKER, pull_request: {} },
    ]);
    assert.equal((await track(github, { folder: FAILED(), journeys: "failure" })).output, "opened #77");
  });

  it("names a job that wrote no results, and lists no more than twenty failures", async () => {
    assert.match(failedComment({ build: BUILD, commit: COMMIT, runUrl: RUN_URL, outcome: "failed", run: { passed: 0, failures: [], fixed: [], unreported: [{ job: "agent-linux", file: "", test: "", error: "no results: the job ended before the journeys wrote their report; see its log" }] } }), /1 job wrote no results\. \[Run\][\s\S]*\n- agent-linux: `no results: the job ended/u);
    const failures = Array.from({ length: 23 }, (_, index) => ({ job: "scripted-linux", file: "journeys/flows/a.journey.ts", test: `test ${index}`, error: "x".repeat(400) }));
    const body = issueBody({ build: BUILD, commit: COMMIT, runUrl: RUN_URL, outcome: "failed", run: { passed: 3, failures, fixed: [], unreported: [] } });
    assert.equal(body.split("\n").filter((line) => line.startsWith("- scripted-linux")).length, 20);
    assert.match(body, /\n- and 3 more, in the run's summary\n/u);
    assert.match(body, new RegExp(`\`${"x".repeat(300)}…\``, "u"));
    assert.equal(passedComment({ build: BUILD, commit: COMMIT, runUrl: RUN_URL, run: { passed: 215, failures: [], fixed: [], unreported: [] } }), `Passed on \`${BUILD}\` (${COMMIT}): **215 passed**, none failed. [Run](${RUN_URL}). Closing.`);
    // The jobs passed and their results could not be downloaded: no count is better than "0 passed".
    const unread = { passed: 0, failures: [], fixed: [], unreported: [{ job: "scripted-linux", file: "", test: "", error: "no results" }] };
    assert.equal(passedComment({ build: BUILD, commit: COMMIT, runUrl: RUN_URL, run: unread }), `Passed on \`${BUILD}\` (${COMMIT}). [Run](${RUN_URL}). Closing.`);
  });

  it("fails on an answer of the API's that is no success, and refuses a call that leaves an option out", async () => {
    const refusing = { fetch: async () => ({ ok: false, status: 403, text: async () => "Resource not accessible by integration", json: async () => ({}) }) };
    await assert.rejects(track(refusing, { folder: FAILED(), journeys: "failure" }), /GET https:\/\/api\.github\.test\/repos\/neralabs\/rerail\/issues\?state=open&creator=github-actions%5Bbot%5D&per_page=100 answered 403/u);
    const lines = [];
    assert.equal(await main(["track", "--build", BUILD], { print: (line) => lines.push(line), env: {} }), 2);
    assert.match(lines.join("\n"), /--commit, --run-url, --package, --journeys, --results, --jobs required\nusage: /u);
  });
});
