#!/usr/bin/env node
// The newest artifact of a name that a build may start from (.github/actions/cargo-target, rust-compile-cache,
// engine-artifact; package.yml's release builds through rust-compile-cache): one a run of this repository uploaded
//   - on `ref` (main, unless a manual run on another branch names one) from an event only that branch's own history
//     makes: a push, the nightly schedule, a manual dispatch; and of a commit in the branch's history; or
//   - on `own`, the running pull request's branch when it is not `ref`, from any event of this repository: its earlier
//     pushes.
// A pull request runs the workflow its base and head merge into, so a pull request whose head branch is named `main`
// (a fork's, or this repository's against a base whose workflow uploads what it likes) reports `main` as its head
// branch, but its artifacts are never main's: its event is `pull_request`. A run on a tag named `main` reports `main`
// too, with event `push` or `workflow_dispatch`, and runs the tagged commit's workflow: it qualifies only when that
// commit is in the branch's history, and ci.yml saves nothing from a run on a tag. A run whose head repository is not
// this one (a fork) is never read.
//
// With `--merged-pulls` (release-canary.yml's reuse of the engines ci.yml built, .github/actions/engine-artifact's
// `ci-workflow`; `--workflow` required), when no run on `ref` uploaded the artifact, also a `pull_request` run of that
// workflow in this repository whose head commit belongs to a pull request of this repository merged into `ref`, with
// its merge commit in `ref`'s history: the code a reviewed, merged pull request held, never an open one's or a fork's.
// The artifact's name carries the hash of the engine's inputs, so it holds the engine of the merged source.
//
//   node scripts/check/ci/trusted-artifact.mjs <name> <ref> [<own>] [--workflow <path>] [--with-digest] [--merged-pulls]
//     `<artifact id> <run id>` (or `<artifact id> <run id> <sha256:digest>` with `--with-digest`) on stdout, or nothing
//     when no artifact qualifies or the lookup fails (a cold build).
import { spawnSync } from "node:child_process";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

/** The events of a run that only a branch's own history makes, never a pull request. */
export const BRANCH_EVENTS = new Set(["push", "schedule", "workflow_dispatch"]);

/** Format of a GitHub Actions artifact SHA-256 zip digest. */
export const SHA256_DIGEST = /^sha256:[0-9a-f]{64}$/u;

/** Whether `run` (the API's workflow run) ran this repository's code, not a fork's. */
const ownRepository = (run) => run.head_repository?.id === run.repository?.id;

/** Whether `run` is `ref`'s own: a push, schedule or dispatch on it. */
const onRef = (run, ref) => run.head_branch === ref && BRANCH_EVENTS.has(run.event);

/** Whether `run` is one of the running pull request's own earlier runs (`own` is its branch, `ref` the base's). */
const onOwn = (run, { ref, own }) => own !== undefined && own !== "" && own !== ref && run.head_branch === own;

/**
 * Whether a build on `branches` (`{ ref, own, workflow }`) may start from what `run` uploaded, by the run alone: a run
 * on `ref` qualifies only when its commit is in the branch's history too (`findArtifact` reads that). When
 * `branches.workflow` is non-empty, only runs of that workflow path qualify (never falling back to `onOwn` for another
 * workflow).
 */
export function trusted(run, branches) {
  const workflow = branches.workflow ?? "";
  return ownRepository(run) && (workflow === "" || run.path === workflow) && (onRef(run, branches.ref) || onOwn(run, branches));
}

/**
 * Whether an artifact's summary of its run can name a trusted run at all, before the run is read: named `name` exactly,
 * unexpired, uploaded by a run of this repository's code, with a digest when one is required, and (unless `anyBranch`,
 * the merged pull requests' pass) on `ref` or `own`.
 */
function candidate(artifact, name, { ref, own, requireDigest = false }, anyBranch = false) {
  const run = artifact.workflow_run;
  if (artifact.name !== name || run == null || artifact.expired || run.head_repository_id !== run.repository_id) return false;
  if (!anyBranch && ![ref, own].includes(run.head_branch)) return false;
  if (requireDigest && (typeof artifact.digest !== "string" || !SHA256_DIGEST.test(artifact.digest))) {
    return false;
  }
  return true;
}

/**
 * Whether `run` is a `pull_request` run of `workflow` in this repository whose head commit belongs to a pull request of
 * this repository merged into `ref`, its merge commit in `ref`'s history. GitHub lists the pull requests a commit belongs
 * to (`commits/<sha>/pulls`), merged and open; a listing that fails counts the run out.
 */
export function mergedPull(api, run, { ref, workflow }, inHistory) {
  if (run.event !== "pull_request" || run.path !== workflow || !ownRepository(run)) return false;
  let pulls;
  try {
    pulls = api(`commits/${run.head_sha}/pulls`);
  } catch (error) {
    console.error(`trusted-artifact: pull requests of ${run.head_sha}: ${error.message}`);
    return false;
  }
  return pulls.some(
    (pull) =>
      pull.merged_at != null &&
      pull.base?.ref === ref &&
      pull.head?.repo?.id === run.repository.id &&
      typeof pull.merge_commit_sha === "string" &&
      inHistory(pull.merge_commit_sha),
  );
}

/** `ref`'s tip, or null when it can't be read (a dispatch naming a ref that is no branch): then no run on it qualifies. */
function tipOf(api, ref) {
  try {
    return api(`branches/${encodeURIComponent(ref)}`).commit.sha;
  } catch (error) {
    console.error(`trusted-artifact: ${ref}'s tip: ${error.message}`);
    return null;
  }
}

/**
 * Whether a commit is in `ref`'s history: the branch's tip, or an ancestor of it. The tip is read once. A comparison
 * that fails (GitHub answers 404 for a commit with no history in common, such as a tag named main on an orphan commit)
 * counts that commit out and leaves the older artifacts and the pull request's own to be read.
 */
function history(api, ref) {
  let tip;
  return (sha) => {
    if (tip === undefined) tip = tipOf(api, ref);
    if (tip === null) return false;
    if (sha === tip) return true;
    try {
      return api(`compare/${sha}...${tip}?per_page=1`).behind_by === 0;
    } catch (error) {
      console.error(`trusted-artifact: ${sha} against ${ref}: ${error.message}`);
      return false;
    }
  };
}

/** Whether a build may start from what `run` uploaded: a trusted run that is the pull request's own or `ref`'s commit. */
function qualifies(run, branches, inHistory) {
  return trusted(run, branches) && (onOwn(run, branches) || inHistory(run.head_sha));
}

/**
 * The first of `artifacts` (one listing page, newest first) named `name` whose run `accepts`, or undefined. `anyBranch`
 * reads runs on any branch (the merged pull requests' pass).
 */
function firstQualifying(api, artifacts, name, branches, accepts, anyBranch = false) {
  for (const artifact of artifacts) {
    if (!candidate(artifact, name, branches, anyBranch)) continue;
    const run = api(`actions/runs/${artifact.workflow_run.id}`);
    if (accepts(run)) {
      const digest = typeof artifact.digest === "string" && artifact.digest.length > 0 ? artifact.digest : null;
      return { artifact: artifact.id, run: run.id, digest };
    }
  }
  return undefined;
}

/**
 * The listing's page size and how many pages are read: pull requests upload under the same names, so main's newest
 * can sit behind a page of theirs, and past 1,000 artifacts the build starts cold rather than read on.
 */
export const PER_PAGE = 100;
const MAX_PAGES = 10;

/** The first artifact named `name`, newest first over the listing's pages, that `first` takes from a page. */
function scan(api, name, first) {
  for (let page = 1; page <= MAX_PAGES; page++) {
    const { artifacts = [] } = api(`actions/artifacts?name=${encodeURIComponent(name)}&per_page=${PER_PAGE}&page=${page}`);
    const found = first(artifacts);
    if (found !== undefined || artifacts.length < PER_PAGE) return found;
  }
  return undefined;
}

/**
 * The newest artifact named `name` that a trusted run uploaded: `{ artifact, run, digest }`, or undefined. With
 * `branches.mergedPulls`, when no run on `ref` (or `own`) uploaded one, the newest a merged pull request's run of
 * `branches.workflow` uploaded (`mergedPull`): a run on `ref` is preferred however old. `api(path)` returns the parsed
 * JSON of a GET of the repository's REST path (`actions/artifacts?…`, `actions/runs/<id>`, `branches/<ref>`,
 * `compare/<sha>...<sha>`, `commits/<sha>/pulls`).
 */
export function findArtifact(api, name, branches) {
  const inHistory = history(api, branches.ref);
  const onBranch = scan(api, name, (artifacts) =>
    firstQualifying(api, artifacts, name, branches, (run) => qualifies(run, branches, inHistory)),
  );
  if (onBranch !== undefined || !branches.mergedPulls) return onBranch;
  if (!branches.workflow) throw new Error("trusted-artifact: merged pull requests are read only for one workflow");
  return scan(api, name, (artifacts) =>
    firstQualifying(api, artifacts, name, branches, (run) => mergedPull(api, run, branches, inHistory), true),
  );
}

/** Parses CLI arguments: `<name> <ref> [<own>] [--workflow <path>] [--with-digest] [--merged-pulls]`. */
export function parseArgs(argv) {
  const positional = [];
  let workflow = "";
  let withDigest = false;
  let mergedPulls = false;
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === "--workflow") {
      const value = argv[++i];
      if (value === undefined || value === "") throw new Error("trusted-artifact: --workflow requires a value");
      workflow = value;
    } else if (arg === "--with-digest") {
      withDigest = true;
    } else if (arg === "--merged-pulls") {
      mergedPulls = true;
    } else if (arg.startsWith("-")) {
      throw new Error(`trusted-artifact: unknown argument ${arg}`);
    } else {
      positional.push(arg);
    }
  }
  const [name, ref, own] = positional;
  if (!name || !ref) throw new Error("trusted-artifact: <name> and <ref> are required");
  if (positional.length > 3) throw new Error(`trusted-artifact: unexpected argument ${positional[3]}`);
  if (mergedPulls && workflow === "") throw new Error("trusted-artifact: --merged-pulls requires --workflow");
  return { name, ref, own, workflow, withDigest, mergedPulls };
}

/** A GET of `path` under this repository through gh (GH_TOKEN, GITHUB_REPOSITORY). */
function gh(path) {
  const out = spawnSync("gh", ["api", `repos/${process.env.GITHUB_REPOSITORY}/${path}`], { encoding: "utf8", maxBuffer: 1 << 26 });
  if (out.status !== 0) throw new Error(`gh api ${path}: ${out.stderr || out.error}`);
  return JSON.parse(out.stdout);
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const { name, ref, own, workflow, withDigest, mergedPulls } = parseArgs(process.argv.slice(2));
    const found = findArtifact(gh, name, { ref, own, workflow, requireDigest: withDigest, mergedPulls });
    if (found !== undefined) {
      if (withDigest) {
        if (found.digest !== null && SHA256_DIGEST.test(found.digest)) {
          console.log(`${found.artifact} ${found.run} ${found.digest}`);
        }
      } else {
        console.log(`${found.artifact} ${found.run}`);
      }
    }
  } catch (error) {
    console.error(`trusted-artifact: ${error.message}`);
  }
}
