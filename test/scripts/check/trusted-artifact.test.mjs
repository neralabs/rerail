// scripts/check/ci/trusted-artifact.mjs: which run's artifact a CI or release build may start from. Main's artifacts
// come only from main's own pushes, schedules and dispatches in this repository of a commit in main's history, never
// from a pull request whose head branch is named main, nor from a run on a tag named main outside main's history.
import { describe, expect, it } from "vitest";
import { findArtifact, mergedPull, parseArgs, PER_PAGE, trusted } from "../../../scripts/check/ci/trusted-artifact.mjs";

const REPOSITORY = 1;
const FORK = 2;
const DIGEST_A = `sha256:${"a".repeat(64)}`;
const DIGEST_B = `sha256:${"b".repeat(64)}`;
const CANARY_WORKFLOW = ".github/workflows/release-canary.yml";
const CI_WORKFLOW = ".github/workflows/ci.yml";

/** A workflow run as the REST API returns it. */
const run = (id, { branch = "main", event = "push", head = REPOSITORY, sha = "on-main", path = ".github/workflows/ci.yml" } = {}) => ({
  id,
  event,
  path,
  head_branch: branch,
  head_sha: sha,
  repository: { id: REPOSITORY },
  head_repository: { id: head },
});

/** An artifact listing's entry for `of`, a run from `run`, or one whose run the listing does not name (`null`). */
const artifact = (id, of, expired = false, digest = null, name = "engine-x") => ({
  id,
  name,
  expired,
  ...(digest !== null ? { digest } : {}),
  workflow_run: of && { id: of.id, head_branch: of.head_branch, repository_id: of.repository.id, head_repository_id: of.head_repository.id },
});

/** main's history, tip last: the commits `compare/<sha>...<tip>` finds nothing on that the tip lacks. */
const MAIN = ["older", "on-main", "tip"];

/** One page of the artifact listing over `entries`, as `actions/artifacts?…&per_page=<n>&page=<p>` asks. */
function listing(entries, path) {
  const query = new URLSearchParams(path.slice(path.indexOf("?") + 1));
  const size = Number(query.get("per_page"));
  const start = (Number(query.get("page")) - 1) * size;
  // Named as asked unless the entry names another (an artifact a looser name filter could return).
  return {
    artifacts: entries
      .slice(start, start + size)
      .map(([id, of, expired, digest, name]) => artifact(id, of, expired, digest, name ?? query.get("name"))),
  };
}

/**
 * The API over `runs` and their artifacts, newest first, and main's history, recording the paths it was asked for. A
 * path `fails` names throws, as gh does on an HTTP error. `pulls` maps a commit to the pull requests GitHub lists for it.
 */
function api(entries, { fails = () => false, pulls = {} } = {}) {
  const runs = new Map(entries.filter(([, of]) => of !== null).map(([, of]) => [of.id, of]));
  const asked = [];
  const get = (path) => {
    asked.push(path);
    if (fails(path)) throw new Error(`gh api ${path}: HTTP 404`);
    if (path.startsWith("actions/artifacts?")) return listing(entries, path);
    if (path === "branches/main") return { commit: { sha: MAIN.at(-1) } };
    if (path.startsWith("compare/")) return { behind_by: MAIN.includes(path.slice("compare/".length).split("...")[0]) ? 0 : 1 };
    if (path.startsWith("commits/")) return pulls[path.slice("commits/".length).split("/")[0]] ?? [];
    return runs.get(Number(path.slice("actions/runs/".length)));
  };
  return { get, asked };
}

describe("trusted", () => {
  const main = { ref: "main", own: "" };

  it("takes main's pushes, schedules and dispatches in this repository", () => {
    for (const event of ["push", "schedule", "workflow_dispatch"]) expect(trusted(run(1, { event }), main)).toBe(true);
  });

  it("refuses a pull request whose head branch is named main, from this repository or a fork", () => {
    expect(trusted(run(1, { event: "pull_request" }), main)).toBe(false);
    expect(trusted(run(1, { event: "pull_request_target" }), main)).toBe(false);
    expect(trusted(run(1, { event: "pull_request", head: FORK }), main)).toBe(false);
    expect(trusted(run(1, { event: "push", head: FORK }), main)).toBe(false);
  });

  it("refuses another branch's runs", () => {
    expect(trusted(run(1, { branch: "feature" }), main)).toBe(false);
  });

  it("takes the running pull request's own earlier runs, never a fork's", () => {
    const own = { ref: "main", own: "feature" };
    expect(trusted(run(1, { branch: "feature", event: "pull_request" }), own)).toBe(true);
    expect(trusted(run(1, { branch: "feature", event: "pull_request", head: FORK }), own)).toBe(false);
  });

  it("gives a run on main no more trust when its own branch is main", () => {
    expect(trusted(run(1, { event: "pull_request" }), { ref: "main", own: "main" })).toBe(false);
  });

  it("enforces workflow provenance when branches.workflow is set and never falls back to onOwn for another workflow", () => {
    const scoped = { ref: "main", own: "feature", workflow: CANARY_WORKFLOW };
    expect(trusted(run(1, { path: CANARY_WORKFLOW }), scoped)).toBe(true);
    expect(trusted(run(2, { path: ".github/workflows/ci.yml" }), scoped)).toBe(false);
    expect(trusted(run(3, { path: ".github/workflows/env-matrix.yml" }), scoped)).toBe(false);
    expect(trusted(run(4, { branch: "feature", event: "pull_request", path: ".github/workflows/ci.yml" }), scoped)).toBe(false);
    expect(trusted(run(5, { branch: "feature", event: "pull_request", path: CANARY_WORKFLOW }), scoped)).toBe(true);
    expect(trusted(run(6, { path: CANARY_WORKFLOW, event: "pull_request" }), scoped)).toBe(false);
    expect(trusted(run(7, { path: CANARY_WORKFLOW, head: FORK }), scoped)).toBe(false);
  });
});

describe("parseArgs", () => {
  it("parses positional args with optional --workflow and --with-digest flags", () => {
    expect(parseArgs(["engine-x", "main", "feature"])).toEqual({
      name: "engine-x",
      ref: "main",
      own: "feature",
      workflow: "",
      withDigest: false,
      mergedPulls: false,
    });
    expect(parseArgs(["engine-x", "main", "--workflow", CANARY_WORKFLOW, "--with-digest"])).toEqual({
      name: "engine-x",
      ref: "main",
      own: undefined,
      workflow: CANARY_WORKFLOW,
      withDigest: true,
      mergedPulls: false,
    });
    expect(() => parseArgs(["engine-x"])).toThrow(/<name> and <ref>/);
    expect(() => parseArgs(["engine-x", "main", "--workflow"])).toThrow(/--workflow requires a value/);
    expect(() => parseArgs(["engine-x", "main", "--bogus"])).toThrow(/unknown argument/);
    expect(parseArgs(["engine-x", "main", "--workflow", CI_WORKFLOW, "--with-digest", "--merged-pulls"])).toMatchObject({ workflow: CI_WORKFLOW, mergedPulls: true });
    expect(() => parseArgs(["engine-x", "main", "--merged-pulls"])).toThrow(/--merged-pulls requires --workflow/);
  });
});

// release-canary.yml's reuse of the engines ci.yml built (.github/actions/engine-artifact's `ci-workflow`): main's own
// runs first, then the runs of pull requests of this repository merged into main, never an open one's or a fork's.
describe("merged pull requests", () => {
  const ci = { ref: "main", own: undefined, workflow: CI_WORKFLOW, requireDigest: true, mergedPulls: true };
  /** A pull request GitHub lists for a commit. */
  const pull = ({ merged = true, base = "main", head = REPOSITORY, merge = "on-main" } = {}) => ({
    merged_at: merged ? "2026-12-17T00:00:00Z" : null,
    base: { ref: base },
    head: { repo: { id: head } },
    merge_commit_sha: merged ? merge : null,
  });
  const prRun = (id, sha, extra = {}) => run(id, { branch: `feature-${id}`, event: "pull_request", sha, ...extra });

  it("takes the run of a merged pull request's commit when main's runs uploaded none", () => {
    const { get } = api([[10, prRun(100, "pr-head"), false, DIGEST_A]], { pulls: { "pr-head": [pull()] } });
    expect(findArtifact(get, "engine-x", ci)).toEqual({ artifact: 10, run: 100, digest: DIGEST_A });
  });

  it("prefers main's own push however old over a newer merged pull request's run", () => {
    const { get } = api(
      [
        [10, prRun(100, "pr-head"), false, DIGEST_A],
        [11, run(101), false, DIGEST_B],
      ],
      { pulls: { "pr-head": [pull()] } },
    );
    expect(findArtifact(get, "engine-x", ci)).toEqual({ artifact: 11, run: 101, digest: DIGEST_B });
  });

  it("refuses a fork's pull request, an open one, one merged elsewhere or outside main's history, and another workflow's run", () => {
    const refused = [
      // A fork's run, even of a merged pull request.
      [prRun(100, "fork-head", { head: FORK }), { "fork-head": [pull({ head: FORK })] }],
      // This repository's run of a fork's pull request's commit.
      [prRun(101, "fork-pr"), { "fork-pr": [pull({ head: FORK })] }],
      [prRun(102, "open"), { open: [pull({ merged: false })] }],
      [prRun(103, "other-base"), { "other-base": [pull({ base: "release" })] }],
      [prRun(104, "unmerged-history"), { "unmerged-history": [pull({ merge: "orphan" })] }],
      [prRun(105, "no-pull"), {}],
      [prRun(106, "env", { path: ".github/workflows/env-matrix.yml" }), { env: [pull()] }],
      // A push on another branch is no pull request's run.
      [run(107, { branch: "feature", sha: "pushed" }), { pushed: [pull()] }],
    ];
    for (const [of, pulls] of refused) {
      const { get } = api([[10, of, false, DIGEST_A]], { pulls });
      expect(findArtifact(get, "engine-x", ci), String(of.id)).toBeUndefined();
    }
  });

  it("refuses an artifact of another engine's inputs, and one without a digest", () => {
    const pulls = { "pr-head": [pull()] };
    const otherHash = api([[10, prRun(100, "pr-head"), false, DIGEST_A, "engine-y"]], { pulls });
    expect(findArtifact(otherHash.get, "engine-x", ci)).toBeUndefined();
    expect(otherHash.asked).not.toContain("actions/runs/100");
    const noDigest = api([[10, prRun(100, "pr-head"), false, null]], { pulls });
    expect(findArtifact(noDigest.get, "engine-x", ci)).toBeUndefined();
  });

  it("counts a run out when its pull requests can't be listed, and reads none without --merged-pulls", () => {
    const failing = api([[10, prRun(100, "pr-head"), false, DIGEST_A]], { fails: (path) => path.startsWith("commits/") });
    expect(findArtifact(failing.get, "engine-x", ci)).toBeUndefined();
    const plain = api([[10, prRun(100, "pr-head"), false, DIGEST_A]], { pulls: { "pr-head": [pull()] } });
    expect(findArtifact(plain.get, "engine-x", { ...ci, mergedPulls: false })).toBeUndefined();
    expect(plain.asked.some((path) => path.startsWith("commits/"))).toBe(false);
    expect(mergedPull(plain.get, prRun(100, "pr-head"), ci, () => true)).toBe(true);
  });
});

describe("findArtifact", () => {
  it("skips a newer pull request's artifact for main's push, reading only the runs that could qualify", () => {
    const { get, asked } = api([
      [10, run(100, { event: "pull_request" })],
      [11, run(101, { branch: "feature" })],
      [12, run(102, { head: FORK })],
      [13, run(103), true],
      [14, run(104, { event: "schedule" })],
      [15, run(105)],
    ]);
    expect(findArtifact(get, "rust-compile-cache-Linux-X64-release-x", { ref: "main", own: "" })).toEqual({ artifact: 14, run: 104, digest: null });
    expect(asked).toEqual([
      `actions/artifacts?name=rust-compile-cache-Linux-X64-release-x&per_page=${PER_PAGE}&page=1`,
      "actions/runs/100",
      "actions/runs/104",
      "branches/main",
      "compare/on-main...tip?per_page=1",
    ]);
  });

  it("finds nothing when only pull requests uploaded on main", () => {
    const { get } = api([[10, run(100, { event: "pull_request" })]]);
    expect(findArtifact(get, "engine-x", { ref: "main", own: "" })).toBeUndefined();
  });

  it("refuses a push of a tag named main: its commit is not in main's history", () => {
    const { get, asked } = api([
      [10, run(100, { sha: "tagged" })],
      [11, run(101)],
    ]);
    expect(findArtifact(get, "engine-x", { ref: "main", own: "" })).toEqual({ artifact: 11, run: 101, digest: null });
    expect(asked).toContain("compare/tagged...tip?per_page=1");
  });

  it("takes main's tip without a comparison, and reads the pull request's own runs without one", () => {
    const tip = api([[10, run(100, { sha: "tip" })]]);
    expect(findArtifact(tip.get, "engine-x", { ref: "main", own: "" })).toEqual({ artifact: 10, run: 100, digest: null });
    expect(tip.asked.some((path) => path.startsWith("compare/"))).toBe(false);
    const own = api([[10, run(100, { branch: "feature", event: "pull_request", sha: "off-main" })]]);
    expect(findArtifact(own.get, "engine-x", { ref: "main", own: "feature" })).toEqual({ artifact: 10, run: 100, digest: null });
    expect(own.asked).toEqual([`actions/artifacts?name=engine-x&per_page=${PER_PAGE}&page=1`, "actions/runs/100"]);
  });

  it("skips an artifact whose run the listing does not name, as the CLI's two-argument form asks", () => {
    const { get } = api([
      [10, null],
      [11, run(101)],
    ]);
    expect(findArtifact(get, "engine-x", { ref: "main", own: undefined })).toEqual({ artifact: 11, run: 101, digest: null });
  });

  it("counts out a commit whose comparison fails and still finds an older artifact of main's", () => {
    const { get } = api(
      [
        [10, run(100, { sha: "orphan" })],
        [11, run(101)],
      ],
      { fails: (path) => path.startsWith("compare/orphan...") },
    );
    expect(findArtifact(get, "engine-x", { ref: "main", own: "" })).toEqual({ artifact: 11, run: 101, digest: null });
  });

  it("reads the pull request's own runs when the base's tip can't be read", () => {
    const { get, asked } = api(
      [
        [10, run(100)],
        [11, run(101)],
        [12, run(102, { branch: "feature", event: "pull_request", sha: "off-main" })],
      ],
      { fails: (path) => path === "branches/main" },
    );
    expect(findArtifact(get, "engine-x", { ref: "main", own: "feature" })).toEqual({ artifact: 12, run: 102, digest: null });
    expect(asked.filter((path) => path === "branches/main")).toHaveLength(1);
  });

  it("reads on past a full page of pull requests' artifacts to main's, and stops at a short page", () => {
    const pullRequests = Array.from({ length: PER_PAGE }, (_, k) => [k, run(1000 + k, { event: "pull_request" })]);
    const { get, asked } = api([...pullRequests, [PER_PAGE, run(2000)]]);
    expect(findArtifact(get, "engine-x", { ref: "main", own: "" })).toEqual({ artifact: PER_PAGE, run: 2000, digest: null });
    expect(asked.filter((path) => path.startsWith("actions/artifacts?"))).toHaveLength(2);
    const none = api(pullRequests.slice(1));
    expect(findArtifact(none.get, "engine-x", { ref: "main", own: "" })).toBeUndefined();
    expect(none.asked.filter((path) => path.startsWith("actions/artifacts?"))).toHaveLength(1);
  });

  it("filters by workflow and skips artifacts lacking a valid sha256 digest when requireDigest is true", () => {
    const { get, asked } = api([
      [10, run(100, { path: CANARY_WORKFLOW }), false, null],
      [11, run(101, { path: CANARY_WORKFLOW }), false, "sha256:not-hex"],
      [12, run(102, { path: ".github/workflows/ci.yml" }), false, DIGEST_A],
      [13, run(103, { path: CANARY_WORKFLOW }), false, DIGEST_B],
    ]);
    expect(
      findArtifact(get, "release-canary-engine-x", { ref: "main", own: "", workflow: CANARY_WORKFLOW, requireDigest: true }),
    ).toEqual({ artifact: 13, run: 103, digest: DIGEST_B });
    // Artifacts 10 and 11 lack a valid digest so their runs are never fetched.
    expect(asked).not.toContain("actions/runs/100");
    expect(asked).not.toContain("actions/runs/101");
    expect(asked).toContain("actions/runs/102");
    expect(asked).toContain("actions/runs/103");

    const noDigest = api([[20, run(200, { path: CANARY_WORKFLOW }), false, null]]);
    expect(
      findArtifact(noDigest.get, "release-canary-engine-x", { ref: "main", own: "", workflow: CANARY_WORKFLOW, requireDigest: true }),
    ).toBeUndefined();
  });
});
