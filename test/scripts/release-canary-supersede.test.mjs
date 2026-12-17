// The gate that lets one release-canary.yml run at a time past its first job, a newer run superseding an older one that
// has not started publishing (scripts/release/candidates/canary-supersede.mjs). No network: a fake GitHub API.

import { describe, expect, it } from "vitest";
import { gateAction, main, PUBLISHING_JOBS } from "../../scripts/release/candidates/canary-supersede.mjs";

const REPO = "neralabs/rerail";
const [PUBLISH, PACK_PUBLISH] = PUBLISHING_JOBS;
const job = (name, status, conclusion = null) => ({ name, status, conclusion });
const BUILDING = [job("Plan canary release", "completed", "success"), job("Package", "in_progress"), job(PUBLISH, "queued")];

/**
 * A GitHub API whose runs are `runs` (`{ id, run_number, event, status, jobs, completesAfter? }`, this run being id 100):
 * a run not completed reports completed after `completesAfter` more readings of it, or once cancelled. Records every
 * call, and refuses to cancel a completed run as GitHub does.
 */
function fakeGitHub(runs) {
  const calls = [];
  const byId = new Map(runs.map((run) => [run.id, { html_url: `https://github.com/${REPO}/actions/runs/${run.id}`, workflow_id: 7, ...run }]));
  const gh = async (path, method = "GET") => {
    calls.push(`${method} ${path}`);
    const [, id, rest = ""] = path.match(/actions\/(?:runs\/(\d+)|workflows\/7\/runs)(\/\w+)?/u) ?? [];
    if (id === undefined) return { workflow_runs: [...byId.values()] };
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

async function gate(event, older) {
  const { calls, gh } = fakeGitHub([{ id: 100, run_number: 50, event, status: "in_progress" }, ...older]);
  const printed = [];
  let naps = 0;
  const code = await main(["gate"], {
    env: { GITHUB_REPOSITORY: REPO, GITHUB_RUN_ID: "100", GITHUB_EVENT_NAME: event },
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
    ["a manual run, an older nightly run still building", "workflow_dispatch", "schedule", BUILDING, "cancel"],
    ["a manual run, an older manual run still building", "workflow_dispatch", "workflow_dispatch", BUILDING, "cancel"],
    ["a nightly run, an older nightly run still building", "schedule", "schedule", BUILDING, "cancel"],
    // Its plan may find nothing to publish, where the manual run publishes regardless.
    ["a nightly run, an older manual run still building", "schedule", "workflow_dispatch", BUILDING, "wait"],
    ["a manual run, an older run publishing core", "workflow_dispatch", "schedule", [job(PUBLISH, "in_progress")], "wait"],
    ["a manual run, an older run that published core", "workflow_dispatch", "schedule", [job(PUBLISH, "completed", "success"), job("Published dist-tags", "in_progress")], "wait"],
    ["a manual run, an older run whose core publish failed", "workflow_dispatch", "schedule", [job(PUBLISH, "completed", "failure")], "wait"],
    ["a manual run, an older run publishing only packs", "workflow_dispatch", "schedule", [job(PUBLISH, "completed", "skipped"), job(PACK_PUBLISH, "in_progress")], "wait"],
    ["a manual run, an older run whose publish waits on its environment", "workflow_dispatch", "schedule", [job(PUBLISH, "waiting")], "wait"],
    ["a manual run, an older run whose publish was skipped", "workflow_dispatch", "schedule", [job(PUBLISH, "completed", "skipped"), job("Pack the pack canaries", "in_progress")], "cancel"],
  ])("%s: %s", (_label, event, olderEvent, jobs, action) => {
    expect(gateAction(event, { event: olderEvent }, jobs)).toBe(action);
  });
});

describe("canary-supersede.mjs gate", () => {
  it("passes at once with no older run in progress, whatever newer or completed runs there are", async () => {
    const { code, cancelled, naps } = await gate("schedule", [
      { id: 90, run_number: 49, event: "schedule", status: "completed" },
      { id: 110, run_number: 51, event: "workflow_dispatch", status: "in_progress", jobs: BUILDING },
    ]);
    expect({ code, cancelled, naps }).toEqual({ code: 0, cancelled: [], naps: 0 });
  });

  it("cancels every older run it may supersede before waiting for one that is publishing, and passes once all completed", async () => {
    const { code, cancelled, naps, printed } = await gate("workflow_dispatch", [
      { id: 91, run_number: 47, event: "schedule", status: "in_progress", jobs: [job(PUBLISH, "in_progress")], completesAfter: 3 },
      { id: 92, run_number: 48, event: "workflow_dispatch", status: "in_progress", jobs: BUILDING },
      { id: 93, run_number: 49, event: "schedule", status: "queued", jobs: [] },
    ]);
    expect({ code, cancelled }).toEqual({ code: 0, cancelled: [92, 93] });
    expect(naps).toBe(3);
    expect(printed.at(-1)).toMatch(/^run 49 .* has completed$/u);
  });

  it("waits for an older manual run on a nightly run, never cancelling it", async () => {
    const { code, cancelled, naps } = await gate("schedule", [{ id: 92, run_number: 48, event: "workflow_dispatch", status: "in_progress", jobs: BUILDING, completesAfter: 2 }]);
    expect({ code, cancelled, naps }).toEqual({ code: 0, cancelled: [], naps: 2 });
  });

  it("passes when an older run completes between its listing and its cancel, and fails when GitHub refuses a run still going", async () => {
    const { calls, gh, runs } = fakeGitHub([
      { id: 100, run_number: 50, event: "workflow_dispatch", status: "in_progress" },
      { id: 92, run_number: 48, event: "schedule", status: "in_progress", jobs: BUILDING },
    ]);
    const racing = runs.get(92);
    const io = { env: { GITHUB_REPOSITORY: REPO, GITHUB_RUN_ID: "100", GITHUB_EVENT_NAME: "workflow_dispatch" }, sleep: async () => {}, print: () => {} };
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
