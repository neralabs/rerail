/**
 * The agent tier's Cursor Cloud journey (`.design-release-journeys-canaries.md`, "Cursor Cloud setup test"): a real
 * Cursor cloud agent, on a VM booted from this repository's Cursor Build, sets the candidate up from npm as a person
 * does, and is steered by it.
 *
 * - C1: the agent's VM runs `ci-vm.sh start --candidate` (scripts/dev/cursor-cloud/run-agent.mjs): install.sh sets up
 *   npm's `latest` with the complexity pack, then `rerail update --channel next` takes it to the candidate. The agent
 *   then breaks the rule the set-up added, twice, in two turns. `check-run.mjs` reads what the VM recorded: the set-up's
 *   steps, the Rerail version it runs (the candidate's), the hooks Cursor sent, the session, the writes and the steer.
 *   The steer is reported only while `RERAIL_CLOUD_ENFORCE_STEER` is `0`, as in cursor-cloud.yml.
 *
 * It runs only when asked for (`RERAIL_JOURNEY_CURSOR_CLOUD=1`, journeys.yml's `cursor-cloud` job), with Cursor's key
 * and the branch whose `ci-vm.sh` the agent runs: the agent tier's other jobs skip it. It asserts what check-run.mjs
 * decided from the VM's own records, never what the model says. It runs inside `withRetry(2, …)`, an attempt on a new
 * agent, in a folder of its own.
 */
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { withRetry } from "../support/claude-code.js";
import { journeyCandidate } from "../support/run-config.js";

const REPOSITORY_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const CURSOR_CLOUD = join(REPOSITORY_ROOT, "scripts", "dev", "cursor-cloud");

/** Whether this run includes the journey: a Cursor cloud agent costs a VM and two model runs, so it is asked for by name. */
const ASKED = process.env.RERAIL_JOURNEY_CURSOR_CLOUD === "1";
/** What the journey needs besides being asked for: Cursor's key, and the branch, its head and its Build's last change. */
const REQUIRED = ["CURSOR_API_KEY", "RERAIL_CLOUD_BRANCH", "RERAIL_CLOUD_SHA", "RERAIL_CLOUD_BUILD_AFTER"] as const;
/** The pack the set-up installs, whose rule the agent breaks; its version is the set's. */
const PACK = "@neralabs/rerail-pack-complexity";
/**
 * The agents this journey starts are named apart from cursor-cloud.yml's and from every other run's: run-agent.mjs
 * deletes the agents of its prefix it finds, running ones too, and journeys runs overlap (a core release and a packs
 * promotion). So a run deletes only an earlier attempt's agent.
 */
const NAME_PREFIX = `Rerail cloud journey ${process.env.GITHUB_RUN_ID ?? `local-${process.pid}`}`;

/** An attempt's bound: a Build when the active one is stale, the set-up, and two agent turns; run-agent.mjs ends a turn at 45 minutes. */
const ATTEMPT_MS = 50 * 60_000;
/** check-run.mjs reads files only. */
const CHECK_MS = 60_000;

/** The folder an attempt writes: under `RERAIL_CLOUD_OUT` when the job names one, so the job uploads it. */
function attemptFolder(attempt: number): string {
  const root = process.env.RERAIL_CLOUD_OUT ?? mkdtempSync(join(tmpdir(), "rerail-cursor-cloud-"));
  const folder = join(root, `attempt-${attempt}`);
  mkdirSync(folder, { recursive: true });
  return folder;
}

/** What a process printed, for a failure message. */
const printed = (result: ReturnType<typeof spawnSync>): string => `${String(result.stdout ?? "")}${String(result.stderr ?? "")}${result.error ? `\n${result.error.message}` : ""}`;

/** One attempt: a new agent on the branch sets the candidate up and breaks the rule; check-run.mjs must pass what it recorded. */
function attempt(attemptNumber: number, core: string, pack: string): void {
  const out = attemptFolder(attemptNumber);
  const env = process.env;
  const agent = spawnSync(process.execPath, [
    join(CURSOR_CLOUD, "run-agent.mjs"),
    "--repo", `https://github.com/${env.GITHUB_REPOSITORY ?? "neralabs/rerail"}`,
    "--branch", env.RERAIL_CLOUD_BRANCH as string,
    "--ref", env.RERAIL_CLOUD_SHA as string,
    "--build-after", env.RERAIL_CLOUD_BUILD_AFTER as string,
    "--candidate", core,
    "--packs", `complexity@${pack}`,
    "--name-prefix", NAME_PREFIX,
    "--out", out,
  ], { cwd: REPOSITORY_ROOT, encoding: "utf8", timeout: ATTEMPT_MS, maxBuffer: 64 * 1024 * 1024 });
  // A turn that did not finish still leaves what the VM recorded; check-run.mjs says what it shows.
  const check = spawnSync(process.execPath, ["--disable-warning=ExperimentalWarning", join(CURSOR_CLOUD, "check-run.mjs"), out], {
    cwd: REPOSITORY_ROOT,
    encoding: "utf8",
    timeout: CHECK_MS,
    env: { ...env, RERAIL_CLOUD_CANDIDATE: core, RERAIL_CLOUD_ENFORCE_STEER: env.RERAIL_CLOUD_ENFORCE_STEER ?? "0", GITHUB_STEP_SUMMARY: "" },
  });
  const checked = existsSync(join(out, "check.txt")) ? readFileSync(join(out, "check.txt"), "utf8") : `no check.txt:\n${printed(check)}`;
  expect(agent.status, `run-agent.mjs exited ${agent.status} (attempt ${attemptNumber}, ${out}):\n${printed(agent).slice(-4000)}\n${checked}`).toBe(0);
  expect(check.status, `check-run.mjs found an enforced check failed (attempt ${attemptNumber}, ${out}):\n${checked}`).toBe(0);
}

describe.runIf(ASKED)("Cursor Cloud: a cloud agent sets the candidate up from npm and is steered by it", () => {
  it("C1: the VM runs the candidate and records the session, its writes and the steer", async (context) => {
    const missing = REQUIRED.filter((name) => !process.env[name]);
    if (missing.length > 0) context.skip(`needs ${missing.join(", ")} (journeys.yml's cursor-cloud job sets them)`);
    const set = await journeyCandidate();
    const pack = set.packs[PACK];
    expect(pack, `the candidate set (core ${set.core}, packs ${JSON.stringify(set.packs)}) holds no ${PACK}, whose rule the agent breaks`).toBeDefined();
    await withRetry(2, async (attemptNumber) => attempt(attemptNumber, set.core, pack as string));
  }, 2 * (ATTEMPT_MS + CHECK_MS) + 60_000);
});
