/**
 * The registry-faults check, not reviewed (C8): set-up and update when npm misbehaves (`.plan-release-journeys.md`, Task 14). The candidate registry that
 * each sandbox points npm at turns slow, offline or failing ({@link RegistryFault}); nothing outside the sandbox changes.
 *
 * - Slow: set-up (`npx @neralabs/rerail@<candidate> setup`, whose install the candidate's own code runs) and
 *   `rerail update` (today's `latest` updating to the candidate, the path a person takes to it, so `latest`'s updater
 *   prints its steps) each print a step's line as the step starts, while npm is still waiting on the registry (#556,
 *   fixed in PR #562). Nothing on npm is newer than the candidate, so its own updater never reaches a download: once
 *   current, the candidate's `rerail update` is checked for the one step it runs against npm, its check for a newer
 *   Rerail. Its download and signature steps are the ones set-up's install runs (`installVersion`), checked above.
 * - Offline (a network that takes packets and never answers): `rerail start` in a repository not set up yet ends
 *   within 60 s, names the registry, and changes nothing (#633, fixed from FIRST_CORE_BOUNDING_PACK_DISCOVERY).
 * - A registry that drops each connection: `rerail update` fails, changes nothing, and its message names the
 *   registry and says what to do. Open bug #557.
 *
 * "Changes nothing" is read from the files: the Rerail home, the repository and the home folder, which holds the
 * coding agents' configuration, are byte for byte what they were, but for logs, a cache, the records of when npm was
 * last asked, and the record of the launcher's place on PATH ({@link personsFiles}).
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterAll, afterEach, describe, expect, it } from "vitest";
import { candidateCoreVersion, FIRST_CORE_BOUNDING_PACK_DISCOVERY, predatesRelease } from "../support/candidate-features.js";
import { CORE_PACKAGE, resolveLatestSet, type CandidateSet } from "../support/candidate-set.js";
import { changedFiles, fileHashes } from "../support/file-hashes.js";
import { answerArgs, assertCandidateInstalled, AUTOSTART_ALLOWED, setUpRerail, type SetupStep } from "../support/install.js";
import { knownBug } from "../support/known-bugs.js";
import { journeyCandidate } from "../support/run-config.js";
import { buildRepository, createSandbox, type Sandbox } from "../support/sandbox.js";
import { npmStepsPrintedLate } from "../support/step-lines.js";

/** How late the slow registry answers each request: long enough that a line printed after its step's npm work cannot pass for one printed before. */
const SLOW_DELAY_MS = 1_000;

/** #633: offline, set-up ends within this. */
const OFFLINE_BOUND_MS = 60_000;
/** How long an offline set-up may run before it is ended, so the bound, not the test's timeout, is what fails. */
const OFFLINE_CAP_MS = OFFLINE_BOUND_MS + 15_000;
/**
 * How long the steps around the offline set-up may take: the candidate's install is checked, a repository is built, and
 * every file of the Rerail home, the repository and the person's home is hashed before and after. On a machine that
 * runs other journeys beside this one they took over 100 s, where 60 s ended the test before its assertion.
 */
const AROUND_OFFLINE_SETUP_MS = 300_000;

/** npx downloads core and its engine package, and set-up then installs the packs, every answer a second late. */
const SLOW_SETUP_TIMEOUT_MS = 1_800_000;
/** Set-up of today's latest, then an update that downloads the candidate's core, engine and packs, every answer a second late. */
const SLOW_UPDATE_TIMEOUT_MS = 2_400_000;
/** An update against a registry that drops each connection: npm retries once. */
const FAILED_UPDATE_CAP_MS = 600_000;

/** Set-up asks three questions; more steps than this means it is asking something a person was never asked. */
const MOST_SETUP_STEPS = 6;

/** A log a step may append a line to without changing anything. */
const LOG = /\.log$/u;

/**
 * What a person's files hold, for telling whether a step changed anything: each file of the Rerail home, `repo`, and
 * the home folder with the coding agents' configuration. Left out, each for its reason:
 * - logs (`*.log`), which a step appends to;
 * - `update-check.json`, which the running daemon writes on its own once a day, answered or not, whatever the person
 *   does (`src/setup/update-check.ts`);
 * - `pack-compile-checks.json`, a cache of the packs' compile verdicts that a Rerail command may write as it reads the
 *   packs (`src/engine/catalog/pack-compile-checks.ts`);
 * - `launcher-path.json`, which records the launcher's place on PATH (each set-up that handles PATH writes it again,
 *   with the time, `src/setup/shell-path.ts`), not set-up's work on the repository, the coding agents or Rerail's
 *   state: a set-up offline that stops as #633 asks still writes it, so comparing it would keep the known bug known;
 * - `lastCheckAt` of `update-state.json`, the time `rerail update` last asked npm, which it records answered or not (the
 *   updater's `update`, `src/setup/updater.ts`); the rest of that file, the channel and the versions, is compared.
 */
function personsFiles(sandbox: Sandbox, repo: string): Map<string, string> {
  const files = fileHashes([sandbox.rerailHome, repo, sandbox.home]);
  for (const path of files.keys()) if (LOG.test(path)) files.delete(path);
  files.delete(join(sandbox.rerailHome, UPDATE_CHECK_FILE));
  files.delete(join(sandbox.rerailHome, PACK_COMPILE_CHECKS_FILE));
  files.delete(join(sandbox.rerailHome, LAUNCHER_PATH_FILE));
  const state = join(sandbox.rerailHome, UPDATE_STATE_FILE);
  if (files.has(state)) files.set(state, JSON.stringify({ ...(JSON.parse(readFileSync(state, "utf8")) as object), lastCheckAt: undefined }));
  return files;
}

/**
 * Files of the Rerail home, as the release names them (`src/engine/storage/rerail-home.ts`,
 * `src/engine/catalog/pack-compile-checks.ts`, `src/setup/shell-path.ts`).
 */
const UPDATE_CHECK_FILE = "update-check.json";
const UPDATE_STATE_FILE = "update-state.json";
const PACK_COMPILE_CHECKS_FILE = "pack-compile-checks.json";
const LAUNCHER_PATH_FILE = "launcher-path.json";

/** Keeps the registry's requests under the sandbox's artifacts: when each came and was answered, and what it asked for. */
function keepRequests(sandbox: Sandbox): void {
  keep(sandbox, "registry-requests.txt", sandbox.registry.requests().map((request) => `${request.receivedAt} ${request.answeredAt ?? "-"} ${request.method} ${request.path}`).join("\n"));
}

/** Keeps `text` under the sandbox's artifacts as `name`, so a failed run shows what the step printed. */
function keep(sandbox: Sandbox, name: string, text: string): void {
  mkdirSync(join(sandbox.root, "artifacts"), { recursive: true });
  writeFileSync(join(sandbox.root, "artifacts", name), text);
}

/** Each step that waits on npm was printed as it started ({@link npmStepsPrintedLate}); answers the steps checked. */
function assertNpmStepsPrintedFirst(sandbox: Sandbox, lines: Parameters<typeof npmStepsPrintedLate>[0], endedAt: number): string[] {
  const { steps, late } = npmStepsPrintedLate(lines, sandbox.registry.requests(), endedAt);
  expect(late, "steps whose line came only once npm's answers to them had ended").toEqual([]);
  return steps;
}

/** A registry's address as npm's messages write it, `127.0.0.1:<port>`. */
const registryHost = (sandbox: Sandbox): string => new URL(sandbox.registry.url).host;

/** The step a set-up run printed, or none when it printed no JSON (it stopped with a message). */
function parsedStep(stdout: string): SetupStep | undefined {
  try {
    return JSON.parse(stdout) as SetupStep;
  } catch {
    return undefined;
  }
}

/**
 * Runs set-up in `repo` as a person, `rerail start --json` and then each answer until pack discovery finishes and
 * declines `confirm-packs` ("Not now") so nothing is turned on, or `OFFLINE_CAP_MS` passes, when the step running is
 * ended. Answers how it ended, what it printed, and the questions it asked.
 */
async function setUpOffline(sandbox: Sandbox, repo: string): Promise<{ ended: boolean; elapsedMs: number; output: string; asked: string[] }> {
  const started = Date.now();
  const asked: string[] = [];
  let output = "";
  let args = ["start", "--json"];
  for (let index = 1; index <= MOST_SETUP_STEPS; index++) {
    const run = await sandbox.rerail(args, { env: AUTOSTART_ALLOWED, cwd: repo, killAfterMs: Math.max(OFFLINE_CAP_MS - (Date.now() - started), 1) });
    output += `${run.stdout}\n${run.stderr}\n`;
    keep(sandbox, `offline-start-${index}.txt`, `${run.stdout}\n--- stderr ---\n${run.stderr}\n--- exit ${run.status} after ${run.elapsedMs} ms${run.killed ? ", ended at the cap" : ""}`);
    const step = parsedStep(run.stdout);
    if (run.killed || step === undefined || step.question === null) return { ended: !run.killed, elapsedMs: Date.now() - started, output, asked };
    asked.push(step.question.id);
    if (step.question.id === "confirm-packs") {
      const notNow = step.question.options.find((option) => option.answer === "not-now");
      if (notNow === undefined) throw new Error(`set-up asked confirm-packs, which offers no "not-now" answer:\n${step.screen}`);
      args = [...notNow.next.args];
      continue;
    }
    args = answerArgs(step);
  }
  throw new Error(`set-up did not finish in ${MOST_SETUP_STEPS} steps`);
}

/** A sandbox per describe, closed after it, and kept when a test of it failed. */
function sandboxHolder(name: string): { get(): Sandbox; set(sandbox: Sandbox): void } {
  let sandbox: Sandbox | undefined;
  let failed = false;
  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });
  afterAll(async () => {
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`${name} failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);
  return {
    get() {
      if (sandbox === undefined) throw new Error("the sandbox was not set up");
      return sandbox;
    },
    set(made) {
      sandbox = made;
    },
  };
}

describe("set-up when npm is slow, then offline", () => {
  const holder = sandboxHolder("registry faults: set-up");
  let candidate: CandidateSet;

  it("prints each step of set-up's install before npm's answers to it end (#556)", async () => {
    candidate = await journeyCandidate();
    const sandbox = await createSandbox({ name: "faults-setup" });
    holder.set(sandbox);
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    sandbox.registry.fault("slow", { delayMs: SLOW_DELAY_MS });
    const screens = await setUpRerail(sandbox, { version: candidate.core, agents: ["claude-code"] });
    keep(sandbox, "setup-stderr-timed.txt", screens.firstRunStderr.map((line) => `${line.at} ${line.text}`).join("\n"));
    keepRequests(sandbox);
    const steps = assertNpmStepsPrintedFirst(sandbox, screens.firstRunStderr, screens.firstRunEndedAt);
    expect(steps).toEqual(expect.arrayContaining([`Downloading ${CORE_PACKAGE}@${candidate.core} from npm…`, `Checking the registry signatures of ${CORE_PACKAGE}@${candidate.core}…`]));
    sandbox.registry.fault(undefined);
  }, SLOW_SETUP_TIMEOUT_MS);

  it("offline, set-up in a new repository ends within 60 s, names the registry, and changes nothing (#633)", async (context) => {
    if (predatesRelease(candidate.core, FIRST_CORE_BOUNDING_PACK_DISCOVERY)) {
      context.skip(`core ${candidate.core} predates bounded pack discovery (${FIRST_CORE_BOUNDING_PACK_DISCOVERY})`);
    }
    const sandbox = holder.get();
    await assertCandidateInstalled(sandbox, candidate.core);
    const repo = join(sandbox.root, "repo-offline");
    buildRepository(repo, "react-ts");
    const before = personsFiles(sandbox, repo);
    const sentBefore = sandbox.registry.requests().length;
    sandbox.registry.fault("offline");
    const offline = await setUpOffline(sandbox, repo);
    const heldOffline = sandbox.registry.requests().slice(sentBefore);
    keep(sandbox, "offline-requests.txt", heldOffline.map((request) => `${request.receivedAt} ${request.answeredAt ?? "-"} ${request.method} ${request.path}`).join("\n"));
    sandbox.registry.fault(undefined);
    const changed = changedFiles(before, personsFiles(sandbox, repo));
    keep(sandbox, "offline-changed.txt", changed.join("\n"));
    // Set-up began: it asked its first question, so what follows is set-up meeting the registry.
    expect(offline.asked.length, `set-up's questions before it stopped:\n${offline.output}`).toBeGreaterThan(0);
    // Set-up went to the registry once it was offline, so a wait that follows is a wait on npm.
    expect(heldOffline.length, "requests the registry took while offline").toBeGreaterThan(0);
    expect(offline.ended, `set-up ended by itself, within ${OFFLINE_CAP_MS / 1000} s`).toBe(true);
    expect(offline.elapsedMs).toBeLessThanOrEqual(OFFLINE_BOUND_MS);
    expect(offline.output, "set-up names the registry").toContain(registryHost(sandbox));
    expect(changed, "files set-up changed").toEqual([]);
  }, OFFLINE_CAP_MS + AROUND_OFFLINE_SETUP_MS);
});

describe("update when npm is slow, then failing", () => {
  const holder = sandboxHolder("registry faults: update");
  let candidate: CandidateSet;

  it("prints each step of rerail update, today's latest's updater, before npm's answers to it end (#556)", async () => {
    candidate = await journeyCandidate();
    const previous = await resolveLatestSet();
    const sandbox = await createSandbox({ name: "faults-update" });
    holder.set(sandbox);
    sandbox.registry.setLatest({ [CORE_PACKAGE]: previous.core, ...previous.packs });
    await setUpRerail(sandbox, { version: previous.core, agents: ["claude-code"] });

    // npm's `latest` moves to the candidate, as on promotion, and the registry turns slow.
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    sandbox.registry.fault("slow", { delayMs: SLOW_DELAY_MS });
    const updated = await sandbox.rerail(["update"], { env: AUTOSTART_ALLOWED });
    sandbox.registry.fault(undefined);
    keep(sandbox, "update-slow.txt", `${updated.stdout}\n--- stderr ---\n${updated.stderrLines.map((line) => `${line.at} ${line.text}`).join("\n")}`);
    expect(updated.status, `${updated.stdout}\n${updated.stderr}`).toBe(0);
    keepRequests(sandbox);
    const steps = assertNpmStepsPrintedFirst(sandbox, updated.stderrLines, updated.endedAt);
    expect(steps).toEqual(expect.arrayContaining([
      "Checking npm for the newest Rerail on latest…",
      `Downloading ${CORE_PACKAGE}@${candidate.core} from npm…`,
      `Checking the registry signatures of ${CORE_PACKAGE}@${candidate.core}…`,
    ]));
    const status = await sandbox.rerail(["update", "status"]);
    expect(status.stdout).toContain(`Current: ${candidate.core}`);
  }, SLOW_UPDATE_TIMEOUT_MS);

  it("prints the candidate's own rerail update's check of npm, while current, before npm answers it (#556)", async () => {
    const sandbox = holder.get();
    expect(await candidateCoreVersion(sandbox)).toBe(candidate.core);
    sandbox.registry.fault("slow", { delayMs: SLOW_DELAY_MS });
    const checked = await sandbox.rerail(["update"], { env: AUTOSTART_ALLOWED });
    sandbox.registry.fault(undefined);
    keep(sandbox, "update-current-slow.txt", `${checked.stdout}\n--- stderr ---\n${checked.stderrLines.map((line) => `${line.at} ${line.text}`).join("\n")}`);
    keepRequests(sandbox);
    expect(checked.status, `${checked.stdout}\n${checked.stderr}`).toBe(0);
    expect(await candidateCoreVersion(sandbox)).toBe(candidate.core);
    expect(assertNpmStepsPrintedFirst(sandbox, checked.stderrLines, checked.endedAt)).toContain("Checking npm for the newest Rerail on latest…");
  }, SLOW_UPDATE_TIMEOUT_MS);

  knownBug(557, "a registry that drops the connection: rerail update names the registry and what to do, and changes nothing", async (bug) => {
    const sandbox = holder.get();
    // The update above made the candidate current; the daemon of today's latest runs until a hook replaces it.
    expect(await candidateCoreVersion(sandbox)).toBe(candidate.core);
    const before = personsFiles(sandbox, sandbox.repo);
    sandbox.registry.fault("error");
    const failed = await sandbox.rerail(["update"], { killAfterMs: FAILED_UPDATE_CAP_MS });
    sandbox.registry.fault(undefined);
    keep(sandbox, "update-error.txt", `${failed.stdout}\n--- stderr ---\n${failed.stderr}\n--- exit ${failed.status}`);
    const output = `${failed.stdout}\n${failed.stderr}`;
    // The update failed on the registry, by itself, and left everything as it was: the candidate is still what runs.
    expect(failed.killed, output).toBe(false);
    expect(failed.status, output).not.toBe(0);
    expect(output).toMatch(/ECONNRESET|socket hang up/u);
    expect(changedFiles(before, personsFiles(sandbox, sandbox.repo)), "files the failed update changed").toEqual([]);
    expect(await candidateCoreVersion(sandbox)).toBe(candidate.core);
    bug.expectFixed(() => {
      expect(output, "the message names the registry").toContain(registryHost(sandbox));
      expect(output, "the message says nothing was changed").toMatch(/nothing (?:was|has been) changed/iu);
      expect(output, "the message names a command that checks the registry").toContain("npm ping");
    });
  }, FAILED_UPDATE_CAP_MS + 60_000);
});
