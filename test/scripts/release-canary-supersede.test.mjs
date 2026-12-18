// The gate that lets one release-canary.yml run at a time past its first job, a newer run superseding an older one that
// has not started publishing (scripts/release/candidates/canary-supersede.mjs). No network: a fake GitHub API.

import { describe, expect, it } from "vitest";
import { GATE_JOB, gateAction, main, PUBLISHING_JOBS } from "../../scripts/release/candidates/canary-supersede.mjs";

const REPO = "neralabs/rerail";
const [PUBLISH, PACK_PUBLISH] = PUBLISHING_JOBS;
const job = (name, status, conclusion = null) => ({ name, status, conclusion });
const BUILDING = [job("Plan canary release", "completed", "success"), job("Package", "in_progress"), job(PUBLISH, "queued")];
/** A gate job that started at minute `minute` of the hour, `status` as given. */
const gateJob = (minute, status = "completed") => ({ ...job(GATE_JOB, status, status === "completed" ? "success" : null), started_at: `2026-12-17T03:${String(minute).padStart(2, "0")}:00Z` });
/** This run: id 100, run number 50, its gate started at 03:30. */
const SELF = { id: 100, run_number: 50, status: "in_progress", jobs: [gateJob(30, "in_progress")] };

/**
 * A GitHub API whose runs are `runs` (`{ id, run_number, event, status, jobs, completesAfter? }`), each on main of this
 * repository unless it says otherwise: a run not completed reports completed after `completesAfter` more readings of it,
 * or once cancelled. Records every call, and refuses to cancel a completed run as GitHub does.
 */
function fakeGitHub(runs) {
  const calls = [];
  const byId = new Map(runs.map((run) => [run.id, { html_url: `https://github.com/${REPO}/actions/runs/${run.id}`, workflow_id: 7, head_repository: { full_name: REPO }, head_branch: "main", ...run }]));
  const gh = async (path, method = "GET") => {
    calls.push(`${method} ${path}`);
    const [, id, rest = ""] = path.match(/actions\/(?:runs\/(\d+)|workflows\/7\/runs)(\/\w+)?/u) ?? [];
    if (id === undefined) {
      const branch = new URL(path, "https://api.github.com/").searchParams.get("branch");
      return { workflow_runs: [...byId.values()].filter((run) => branch === null || run.head_branch === branch) };
    }
    const run = byId.get(Number(id));
    if (rest === "/jobs") return { jobs: run.jobs ?? [] };
    if (rest === "/cancel") {
      if (run.status === "completed") throw new Error("Cannot cancel a workflow run that is completed.");
      run.status = "completed";
      return null;
    }
    if (run.status !== "completed" && run.completesAfter !== undefined && run.completesAfter-- <= 0) run.status = "completed";
    return run;
  };
  return { calls, gh, runs: byId };
}

const env = (event) => ({ GITHUB_REPOSITORY: REPO, GITHUB_RUN_ID: "100", GITHUB_EVENT_NAME: event });

async function gate(event, others) {
  const { calls, gh } = fakeGitHub([{ ...SELF, event }, ...others]);
  const printed = [];
  let naps = 0;
  const code = await main(["gate"], {
    env: env(event),
    gh,
    sleep: async () => {
      naps += 1;
    },
    print: (line) => printed.push(line),
  });
  return { code, cancelled: calls.filter((call) => call.startsWith("POST")).map((call) => Number(call.match(/runs\/(\d+)/u)[1])), naps, printed };
}

describe("gateAction", () => {
  it.each([
    ["a manual run, a nightly run still building", "workflow_dispatch", "schedule", BUILDING, "cancel"],
    ["a manual run, a manual run still building", "workflow_dispatch", "workflow_dispatch", BUILDING, "cancel"],
    ["a nightly run, a nightly run still building", "schedule", "schedule", BUILDING, "cancel"],
    // Its plan may find nothing to publish, where the manual run publishes regardless.
    ["a nightly run, a manual run still building", "schedule", "workflow_dispatch", BUILDING, "wait"],
    ["a manual run, a run publishing core", "workflow_dispatch", "schedule", [job(PUBLISH, "in_progress")], "wait"],
    ["a manual run, a run that published core", "workflow_dispatch", "schedule", [job(PUBLISH, "completed", "success"), job("Published dist-tags", "in_progress")], "wait"],
    ["a manual run, a run whose core publish failed", "workflow_dispatch", "schedule", [job(PUBLISH, "completed", "failure")], "wait"],
    ["a manual run, a run publishing only packs", "workflow_dispatch", "schedule", [job(PUBLISH, "completed", "skipped"), job(PACK_PUBLISH, "in_progress")], "wait"],
    ["a manual run, a run whose publish waits on its environment", "workflow_dispatch", "schedule", [job(PUBLISH, "waiting")], "wait"],
    ["a manual run, a run whose publish was skipped", "workflow_dispatch", "schedule", [job(PUBLISH, "completed", "skipped"), job("Pack the pack canaries", "in_progress")], "cancel"],
  ])("%s: %s", (_label, event, aheadEvent, jobs, action) => {
    expect(gateAction(event, { event: aheadEvent }, jobs)).toBe(action);
  });
});

describe("canary-supersede.mjs gate", () => {
  it("passes at once with no run ahead in progress: completed runs, runs whose gate started later or not at all, other branches, forks and events", async () => {
    const { code, cancelled, naps } = await gate("schedule", [
      { id: 90, run_number: 49, event: "schedule", status: "completed", jobs: [gateJob(1), ...BUILDING] },
      { id: 110, run_number: 51, event: "workflow_dispatch", status: "in_progress", jobs: [gateJob(31), ...BUILDING] },
      { id: 91, run_number: 48, event: "workflow_dispatch", status: "queued", jobs: [gateJob(0, "queued")] },
      { id: 92, run_number: 47, event: "workflow_dispatch", status: "in_progress", jobs: [gateJob(5), ...BUILDING], head_branch: "feature" },
      { id: 93, run_number: 46, event: "workflow_dispatch", status: "in_progress", jobs: [gateJob(5), ...BUILDING], head_repository: { full_name: "someone/rerail" } },
      { id: 94, run_number: 45, event: "push", status: "in_progress", jobs: [gateJob(5), ...BUILDING] },
    ]);
    expect({ code, cancelled, naps }).toEqual({ code: 0, cancelled: [], naps: 0 });
  });

  it("cancels every run ahead it may supersede before waiting for one that is publishing, and passes once all completed", async () => {
    const { code, cancelled, naps, printed } = await gate("workflow_dispatch", [
      { id: 91, run_number: 47, event: "schedule", status: "in_progress", jobs: [gateJob(3), job(PUBLISH, "in_progress")], completesAfter: 3 },
      { id: 92, run_number: 48, event: "workflow_dispatch", status: "in_progress", jobs: [gateJob(10), ...BUILDING] },
      { id: 93, run_number: 49, event: "schedule", status: "in_progress", jobs: [gateJob(20, "in_progress")] },
    ]);
    expect({ code, cancelled }).toEqual({ code: 0, cancelled: [92, 93] });
    expect(naps).toBe(3);
    expect(printed.at(-1)).toMatch(/^run 49 .* has completed$/u);
  });

  it("waits for a manual run ahead on a nightly run, never cancelling it", async () => {
    const { code, cancelled, naps } = await gate("schedule", [{ id: 92, run_number: 48, event: "workflow_dispatch", status: "in_progress", jobs: [gateJob(10), ...BUILDING], completesAfter: 2 }]);
    expect({ code, cancelled, naps }).toEqual({ code: 0, cancelled: [], naps: 2 });
  });

  // A re-run keeps its run number: run 50 re-run at 03:30, behind run 51, whose gate it reached second.
  it("holds a re-run of an older run behind a newer run already past its gate, and orders two gates of one second by run id", async () => {
    const newer = await gate("workflow_dispatch", [{ id: 110, run_number: 51, event: "schedule", status: "in_progress", jobs: [gateJob(20), job(PUBLISH, "in_progress")], completesAfter: 1 }]);
    expect({ cancelled: newer.cancelled, naps: newer.naps }).toEqual({ cancelled: [], naps: 1 });

    const sameSecond = (id) => ({ id, run_number: id, event: "schedule", status: "in_progress", jobs: [gateJob(30, "in_progress")] });
    expect((await gate("schedule", [sameSecond(90)])).cancelled).toEqual([90]);
    expect((await gate("schedule", [sameSecond(110)])).cancelled).toEqual([]);
  });

  // Re-run in full between two readings: its new attempt keeps the run's id, and runs a gate of its own behind this one.
  it("stops waiting for a run ahead once it is re-run as a new attempt, without its completing", async () => {
    const { gh, runs } = fakeGitHub([
      { ...SELF, event: "workflow_dispatch" },
      { id: 91, run_number: 47, run_attempt: 1, event: "schedule", status: "in_progress", jobs: [gateJob(3), job(PUBLISH, "in_progress")] },
    ]);
    let naps = 0;
    const code = await main(["gate"], {
      env: env("workflow_dispatch"),
      gh,
      sleep: async () => {
        naps += 1;
        if (naps === 2) Object.assign(runs.get(91), { run_attempt: 2, status: "queued" });
      },
      print: () => {},
    });
    expect({ code, naps, status: runs.get(91).status }).toEqual({ code: 0, naps: 2, status: "queued" });
  });

  it("passes when a run completes between its listing and its cancel, and fails when GitHub refuses a run still going", async () => {
    const { calls, gh, runs } = fakeGitHub([
      { ...SELF, event: "workflow_dispatch" },
      { id: 92, run_number: 48, event: "schedule", status: "in_progress", jobs: [gateJob(10), ...BUILDING] },
    ]);
    const racing = runs.get(92);
    const io = { env: env("workflow_dispatch"), sleep: async () => {}, print: () => {} };
    const completing = async (path, method) => {
      if (method === "POST") racing.status = "completed";
      return gh(path, method);
    };
    expect(await main(["gate"], { ...io, gh: completing })).toBe(0);
    expect(calls.filter((call) => call.startsWith("POST"))).toHaveLength(1);

    const refusing = async (path, method) => {
      if (method === "POST") throw new Error("HTTP 403: Resource not accessible by integration");
      return gh(path, method);
    };
    racing.status = "in_progress";
    await expect(main(["gate"], { ...io, gh: refusing })).rejects.toThrow(/403/u);
  });

  it("returns 2 with usage for anything but gate", async () => {
    const printed = [];
    expect(await main([], { env: {}, gh: async () => null, sleep: async () => {}, print: (line) => printed.push(line) })).toBe(2);
    expect(printed.join("\n")).toMatch(/usage: .* gate/u);
  });
});
