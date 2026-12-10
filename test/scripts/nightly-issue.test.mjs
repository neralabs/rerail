// The nightly release journeys' tracking issue (scripts/release/candidates/nightly-issue.mjs): one issue opened by the
// first night that fails, commented on by each later one, and closed by the first night that passes. The GitHub API is
// a stand-in here, so nothing is opened.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, describe, it } from "vitest";
import { MARKER, TITLE, TRACK_JOB, failedComment, issueBody, journeyReview, main, nightOutcome, passedComment } from "../../scripts/release/candidates/nightly-issue.mjs";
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

/** This run of the nightly workflow, as the API describes it: the twelfth, on main. */
const RUN = { workflow_id: 9, run_number: 12, head_branch: "main" };

/** A finished run of the workflow, with the jobs it ran; its id is its number, hundredfold. */
const finishedRun = (number, jobs) => ({ id: number * 100, run_number: number, jobs });
/** The jobs of a night whose tracking job wrote on the issue, or found nothing to write. */
const REPORTED = [{ name: "Scripted journeys (linux)", conclusion: "failure" }, { name: TRACK_JOB, conclusion: "success" }];

/**
 * A stand-in for the GitHub API that lists `open` as the open issues and `finished` as the workflow's finished runs on
 * main, and records every request that is no read.
 */
function api(open, finished = [finishedRun(12, []), finishedRun(11, REPORTED)]) {
  const requests = [];
  const reads = [];
  const read = (path) => {
    reads.push(path);
    if (path === "actions/runs/5") return RUN;
    if (path === "actions/workflows/9/runs?branch=main&status=completed&per_page=100") return { workflow_runs: finished.map(({ id, run_number }) => ({ id, run_number })) };
    // Every attempt's jobs, thirty to a page, as the script asks: GitHub fails this list more often the larger the page.
    const jobsOf = /^actions\/runs\/(\d+)\/jobs\?filter=all&per_page=30&page=(\d+)$/u.exec(path);
    if (jobsOf !== null) return { jobs: finished.find((run) => String(run.id) === jobsOf[1]).jobs.slice((Number(jobsOf[2]) - 1) * 30, Number(jobsOf[2]) * 30) };
    if (path.startsWith("issues?")) return open;
    throw new Error(`the stand-in has no answer to GET ${path}`);
  };
  const fetch = async (url, { method, body }) => {
    const path = url.replace("https://api.github.test/repos/neralabs/rerail/", "");
    if (method !== "GET") requests.push({ method, path, body: JSON.parse(body) });
    return { ok: true, status: 200, json: async () => (method === "GET" ? read(path) : { number: 77 }), text: async () => "" };
  };
  return { requests, reads, fetch };
}

async function track(github, { folder, packageResult = "success", journeys, review = [] }) {
  const lines = [];
  const env = { GITHUB_REPOSITORY: "neralabs/rerail", GITHUB_TOKEN: "token", GITHUB_API_URL: "https://api.github.test", GITHUB_RUN_ID: "5" };
  const argv = ["track", "--build", BUILD, "--commit", COMMIT, "--run-url", RUN_URL, "--package", packageResult, "--journeys", journeys, "--results", folder, "--jobs", "scripted-macos", ...review];
  const code = await main(argv, { fetch: github.fetch, env, print: (line) => lines.push(line), wait: async (ms) => void github.waits?.push(ms) });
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
      `The release journeys failed on the latest nightly build of main, \`${BUILD}\` (${COMMIT}).`,
      "",
      `**1 passed**, 2 failed. [Run](${RUN_URL})`,
      "",
      "- scripted-macos: ``journeys/flows/upgrade.journey.ts › upgrade moves `latest` to the build``",
      "  `Error: npx @neralabs/rerail@0.2.4 update exited 1`",
      "- scripted-macos: `journeys/flows/upgrade.journey.ts › known bug #731: rule mode has no control`",
      "  `known bug #731` no longer reproduces: make its check a plain test",
      "",
      "Each night that fails, the nightly run comments here and brings this description up to that night; the first night that passes closes this issue.",
      "",
      MARKER,
    ].join("\n"));
  });

  it("brings the open issue's description up to a later failed night, keeping its marker, and comments on it", async () => {
    const github = api([tracking(41)]);
    const review = ["--review-url", "https://github.com/neralabs/rerail/actions/runs/5/artifacts/8", "--review-headline", "2 steps need attention on Linux x64"];
    const { output } = await track(github, { folder: FAILED(), journeys: "failure", review });
    assert.equal(output, "updated #41's description and commented on it");
    assert.deepEqual(github.requests.map(({ method, path }) => [method, path]), [["PATCH", "issues/41"], ["POST", "issues/41/comments"]]);
    const [described, commented] = github.requests;
    assert.deepEqual(Object.keys(described.body), ["body"]);
    assert.match(described.body.body, new RegExp(`^The release journeys failed on the latest nightly build of main, \`${BUILD.replaceAll(".", "\\.")}\``, "u"));
    assert.match(described.body.body, /\[Journey review\]\(https:\/\/github\.com\/neralabs\/rerail\/actions\/runs\/5\/artifacts\/8\): 2 steps need attention on Linux x64\./u);
    assert.ok(described.body.body.endsWith(`\n${MARKER}`), "the next night finds the issue by its marker");
    assert.match(commented.body.body, new RegExp(`^Failed again on \`${BUILD.replaceAll(".", "\\.")}\` \\(${COMMIT}\\)\\.\n\n\\*\\*1 passed\\*\\*, 2 failed\\. \\[Run\\]`, "u"));
    assert.doesNotMatch(commented.body.body, new RegExp(MARKER, "u"));
  });

  it("only comments on a later night whose build failed: it tested no journey, so the description stays the last one that did", async () => {
    const github = api([tracking(41)]);
    const { output } = await track(github, { folder: FAILED(), packageResult: "failure", journeys: "skipped" });
    assert.equal(output, "commented on #41");
    assert.deepEqual(github.requests.map(({ method, path }) => [method, path]), [["POST", "issues/41/comments"]]);
  });

  it("opens a new issue on a failed night after the last one closed", async () => {
    const github = api([]);
    assert.equal((await track(github, { folder: FAILED(), journeys: "failure" })).output, "opened #77");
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

  // "Re-run failed jobs" on an older night tests that night's commit again, under the night's own run number.
  it("leaves the issue as it is when a newer night has reported since: an older night's re-run is no news", async () => {
    const left = "run 13 of this workflow has reported since this one (run 12) started, so its night is the newer one: the tracking issue is left as it is";
    // Night 12 failed on a flaky journey, night 13 failed on a broken main and commented. Night 12's re-run passes.
    const kept = api([tracking(41)], [finishedRun(13, REPORTED), finishedRun(12, [])]);
    const passed = await track(kept, { folder: PASSED(), journeys: "success" });
    assert.equal(passed.code, 0);
    assert.equal(passed.output, left);
    assert.deepEqual(kept.requests, []);
    // Night 13 passed and closed the issue; night 12's re-run fails again, on a commit main has moved past.
    const closed = api([], [finishedRun(13, REPORTED)]);
    assert.equal((await track(closed, { folder: FAILED(), journeys: "failure" })).output, left);
    assert.deepEqual(closed.requests, []);
  });

  it("still writes when no newer run's tracking job succeeded: such a run said nothing of its night", async () => {
    const silent = {
      "cancelled before its tracking job ran": [{ name: "Scripted journeys (linux)", conclusion: "cancelled" }, { name: TRACK_JOB, conclusion: "skipped" }],
      "whose tracking job failed": [{ name: TRACK_JOB, conclusion: "failure" }],
      "that never started a job": [],
    };
    for (const [what, jobs] of Object.entries(silent)) {
      const github = api([tracking(41)], [finishedRun(13, jobs), finishedRun(12, [])]);
      assert.equal((await track(github, { folder: PASSED(), journeys: "success" })).output, "the journeys passed: closed #41", `after a newer run ${what}`);
    }
    // A run of exactly thirty jobs, none the tracking job's: the page after its last is empty.
    const thirty = api([tracking(41)], [finishedRun(13, Array.from({ length: 30 }, (_, index) => ({ name: `Job ${index}`, conclusion: "success" })))]);
    assert.equal((await track(thirty, { folder: PASSED(), journeys: "success" })).output, "the journeys passed: closed #41");
    assert.deepEqual(thirty.reads.filter((path) => path.includes("/jobs?")), ["actions/runs/1300/jobs?filter=all&per_page=30&page=1", "actions/runs/1300/jobs?filter=all&per_page=30&page=2"]);
    // The tracking job is past the first page of a newer run's jobs.
    const paged = api([tracking(41)], [finishedRun(13, [...Array.from({ length: 30 }, (_, index) => ({ name: `Job ${index}`, conclusion: "success" })), ...REPORTED])]);
    assert.match((await track(paged, { folder: PASSED(), journeys: "success" })).output, /^run 13 of this workflow has reported/u);
    // Night 13 reported, then its failed jobs were run again and that attempt's tracking job failed: it still reported.
    const rerun = api([tracking(41)], [finishedRun(13, [{ name: TRACK_JOB, conclusion: "failure" }, { name: TRACK_JOB, conclusion: "success" }]), finishedRun(12, [])]);
    assert.match((await track(rerun, { folder: PASSED(), journeys: "success" })).output, /^run 13 of this workflow has reported/u);
    assert.deepEqual(rerun.requests, []);
    // The newest of several newer runs said nothing; the one before it did.
    const earlier = api([tracking(41)], [finishedRun(14, []), finishedRun(13, REPORTED), finishedRun(12, [])]);
    assert.match((await track(earlier, { folder: PASSED(), journeys: "success" })).output, /^run 13 of this workflow has reported since this one \(run 12\) started/u);
  });

  // GitHub answers 502 now and then, to the list of a run's jobs above all.
  it("reads again after a 502, 503 or 504, and never repeats a write", async () => {
    /** The stand-in `github`, answering `status` to the first `times` requests that `matches` picks. */
    const failing = (github, matches, status, times) => {
      let left = times;
      const failed = { ok: false, status, text: async () => ((stand.bodiesRead += 1), "Server Error"), json: async () => ({}) };
      const stand = { ...github, waits: [], bodiesRead: 0, fetch: async (url, options) => (matches(url, options) && left-- > 0 ? failed : github.fetch(url, options)) };
      return stand;
    };
    const jobs = (url) => url.includes("/jobs?");
    const newer = () => api([tracking(41)], [finishedRun(13, REPORTED), finishedRun(12, [])]);
    for (const status of [502, 503, 504]) {
      const twice = failing(newer(), jobs, status, 2);
      assert.match((await track(twice, { folder: PASSED(), journeys: "success" })).output, /^run 13 of this workflow has reported/u, String(status));
      assert.deepEqual(twice.waits, [2000, 4000], String(status));
      // Each failed answer's body was read before the next try, so none keeps its connection open.
      assert.equal(twice.bodiesRead, 2, String(status));
    }
    // A failed answer whose body cannot be read is tried again all the same, and reported by its status once tries run out.
    const unreadable = (times) => {
      const stand = failing(newer(), jobs, 502, times);
      const fetch = async (url, options) => {
        const response = await stand.fetch(url, options);
        return response.ok ? response : { ...response, text: async () => Promise.reject(new Error("terminated")) };
      };
      return { ...stand, fetch };
    };
    assert.match((await track(unreadable(2), { folder: PASSED(), journeys: "success" })).output, /^run 13 of this workflow has reported/u);
    await assert.rejects(track(unreadable(3), { folder: PASSED(), journeys: "success" }), /page=1 answered 502 \(its body could not be read: terminated\)/u);
    await assert.rejects(track(failing(newer(), jobs, 504, 3), { folder: PASSED(), journeys: "success" }), /GET https:\/\/api\.github\.test\/repos\/neralabs\/rerail\/actions\/runs\/1300\/jobs\?filter=all&per_page=30&page=1 answered 504 Server Error/u);
    // A write that answered 502 may have been made, so it is not sent again.
    const written = failing(api([tracking(41)]), (_url, { method }) => method === "POST", 502, 1);
    await assert.rejects(track(written, { folder: FAILED(), journeys: "failure" }), /POST https:\/\/api\.github\.test\/repos\/neralabs\/rerail\/issues\/41\/comments answered 502/u);
    assert.deepEqual(written.waits, []);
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

  it("links the run's journey review under the counts, and adds nothing for a run that built none", async () => {
    const REVIEW_URL = "https://github.test/neralabs/rerail/actions/runs/5/artifacts/42";
    const review = ["--review-url", REVIEW_URL, "--review-headline", "2 steps need attention on Linux x64"];
    const line = `[Journey review](${REVIEW_URL}): 2 steps need attention on Linux x64.`;

    const opening = api([]);
    await track(opening, { folder: FAILED(), journeys: "failure", review });
    const body = opening.requests[0].body.body.split("\n");
    // Its own paragraph, between the counts and the failures: one line ending would join it to the counts.
    assert.deepEqual(body.slice(1, 6), ["", `**1 passed**, 2 failed. [Run](${RUN_URL})`, "", line, ""]);

    const commenting = api([tracking(31)]);
    await track(commenting, { folder: FAILED(), journeys: "failure", review });
    assert.ok(commenting.requests[0].body.body.includes(`\n\n${line}\n\n- scripted-macos`), commenting.requests[0].body.body);

    const closing = api([tracking(31)]);
    await track(closing, { folder: PASSED(), journeys: "success", review: ["--review-url", REVIEW_URL, "--review-headline", "every step within budget on Linux x64"] });
    assert.equal(closing.requests[0].body.body, `Passed on \`${BUILD}\` (${COMMIT}): **1 passed**, none failed. [Run](${RUN_URL}). Closing.\n\n[Journey review](${REVIEW_URL}): every step within budget on Linux x64.`);

    // The workflow passes both empty when journeys.yml built or uploaded no review: the night still reports, unlinked.
    const unreviewed = api([]);
    assert.equal((await track(unreviewed, { folder: FAILED(), journeys: "failure", review: ["--review-url", "", "--review-headline", ""] })).output, "opened #77");
    assert.doesNotMatch(unreviewed.requests[0].body.body, /Journey review/u);

    assert.deepEqual(journeyReview(REVIEW_URL, ""), { url: REVIEW_URL, headline: "" });
    assert.equal(`${failedComment({ build: BUILD, commit: COMMIT, runUrl: RUN_URL, outcome: "failed", run: { passed: 1, failures: [], fixed: [], unreported: [] }, review: journeyReview(REVIEW_URL, "") })}`.split("\n")[4], `[Journey review](${REVIEW_URL}).`);
    // Only an https address that keeps the link whole.
    for (const url of ["http://github.test/a", "https://github.test/a) [x](https://evil.test", "https://github.test/a b", "javascript:alert(1)"]) assert.equal(journeyReview(url, "x"), undefined, url);
  });

  // GitHub reads a lone carriage return as a line ending, and two as the end of the paragraph and of its code span.
  it("keeps an error and a test's name in their code spans, whatever line endings they hold", async () => {
    const github = api([]);
    const folder = results("scripted-macos", "journeys/flows/upgrade.journey.ts", [test("upgrade keeps\r\rthe @neralabs/everyone rule", "failed", "Error: boom\r\r@neralabs/everyone see this")]);
    await track(github, { folder, journeys: "failure" });
    const lines = github.requests[0].body.body.split(/\r\n|\r|\n/u);
    assert.deepEqual(lines.slice(4, 6), ["- scripted-macos: `journeys/flows/upgrade.journey.ts › upgrade keeps  the @neralabs/everyone rule`", "  `Error: boom`"]);
    assert.deepEqual(lines.filter((line) => line.includes("@neralabs/everyone") && !/^- scripted-macos: `[^`]*`$/u.test(line)), []);
  });

  it("fails on an answer of the API's that is no success, and refuses a call that leaves an option out", async () => {
    const refusing = { fetch: async () => ({ ok: false, status: 403, text: async () => "Resource not accessible by integration", json: async () => ({}) }) };
    await assert.rejects(track(refusing, { folder: FAILED(), journeys: "failure" }), /GET https:\/\/api\.github\.test\/repos\/neralabs\/rerail\/actions\/runs\/5 answered 403/u);
    // The issues are listed with the filter GitHub applies; the script checks the author and the marker again.
    const listed = [];
    const listing = api([]);
    await track({ fetch: (url, options) => (listed.push(url), listing.fetch(url, options)) }, { folder: PASSED(), journeys: "success" });
    assert.ok(listed.includes("https://api.github.test/repos/neralabs/rerail/issues?state=open&creator=github-actions%5Bbot%5D&per_page=100"), listed.join("\n"));
    const noRun = [];
    await assert.rejects(main(["track", "--build", BUILD, "--commit", COMMIT, "--run-url", RUN_URL, "--package", "success", "--journeys", "success", "--results", PASSED(), "--jobs", "scripted-macos"], { fetch: listing.fetch, print: (line) => noRun.push(line), env: { GITHUB_REPOSITORY: "neralabs/rerail", GITHUB_TOKEN: "token" } }), /GITHUB_RUN_ID must name this workflow run/u);
    const lines = [];
    assert.equal(await main(["track", "--build", BUILD], { print: (line) => lines.push(line), env: {} }), 2);
    assert.match(lines.join("\n"), /--commit, --run-url, --package, --journeys, --results, --jobs required\nusage: /u);
  });
});
