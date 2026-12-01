/**
 * Installing Rerail into a sandbox the way a person does: `npx @neralabs/rerail@<version> setup`, answered through
 * set-up's machine-readable lane as `scripts/host/azure/guest.sh` (run_setup) answers it, and then a check that what
 * runs is the candidate's installed bytes, never the repository checkout's.
 */
import { existsSync, mkdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { basename, dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { CORE_PACKAGE } from "./candidate-set.js";
import { readDaemonFile } from "./daemon-client.js";
import { runProgram, type ProgramResult } from "./process.js";
import type { Sandbox } from "./sandbox.js";

const REPOSITORY_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");

/** A person accepting the defaults: allow sessions, scan this repository, start with the packs it suggests. */
const SETUP_ANSWERS: Record<string, string> = { sessions: "allow", "read-repo": "yes", "confirm-packs": "start" };

/** Set-up asks three questions; more steps than this means it is asking something a person was never asked. */
const MOST_SETUP_STEPS = 6;

/** npx downloads core, checks its signatures and installs it and its engine package. */
const INSTALL_TIMEOUT_MS = 900_000;

interface SetupStep {
  step: string;
  screen: string;
  question: { id: string; options: Array<{ answer: string; next: { args: string[] } }> } | null;
}

/**
 * The person's environment with `RERAIL_AUTOSTART` removed: set-up starts the daemon, as it does on a person's
 * computer, where nothing turns autostart off. Every later step runs with the sandbox's `RERAIL_AUTOSTART=0` unless a
 * journey lays this over it, as a person's own steps do.
 */
export const AUTOSTART_ALLOWED: NodeJS.ProcessEnv = { RERAIL_AUTOSTART: undefined };

function withoutAutostart(env: NodeJS.ProcessEnv): NodeJS.ProcessEnv {
  const { RERAIL_AUTOSTART: _off, ...rest } = env;
  return rest;
}

/**
 * The step set-up printed, saved under `<root>/artifacts` as `<name>.json`. A run that printed none throws with what it said, and so
 * does a last step that did not turn Rerail on.
 */
function readStep(root: string, name: string, run: ProgramResult): SetupStep {
  const artifacts = join(root, "artifacts");
  mkdirSync(artifacts, { recursive: true });
  writeFileSync(join(artifacts, `${name}.json`), run.stdout);
  writeFileSync(join(artifacts, `${name}.stderr.txt`), run.stderr);
  let step: SetupStep;
  try {
    step = JSON.parse(run.stdout) as SetupStep;
  } catch {
    throw new Error(`set-up step ${name} exited ${run.status} without a JSON step:\n${run.stdout}\n${run.stderr}`);
  }
  if (step.step === "done" && !step.screen.includes("Rerail is on")) throw new Error(`set-up finished without turning Rerail on:\n${step.screen}`);
  return step;
}

/** The launcher arguments that give the answer a person accepting the defaults gives to `step`'s question. */
function answerArgs(step: SetupStep): string[] {
  if (step.question === null) throw new Error(`set-up stopped at ${step.step}:\n${step.screen}`);
  const want = SETUP_ANSWERS[step.question.id];
  const option = step.question.options.find((candidate) => candidate.answer === want);
  if (option === undefined) throw new Error(`set-up asked ${step.question.id}, which offers no "${String(want)}" answer:\n${step.screen}`);
  return [...option.next.args];
}

/** The first set-up run: npx downloads and installs core, then set-up prints its first question. */
function runNpxSetup(sandbox: Sandbox, options: { version: string; agents?: string[] }): Promise<ProgramResult> {
  const agents = options.agents === undefined ? [] : ["--agents", options.agents.join(",")];
  const npx = process.platform === "win32" ? "npx.cmd" : "npx";
  return runProgram(npx, ["--yes", `${CORE_PACKAGE}@${options.version}`, "setup", "--json", "--port", String(sandbox.ports.first), ...agents], {
    cwd: sandbox.repo,
    env: withoutAutostart(sandbox.env("person")),
    timeoutMs: INSTALL_TIMEOUT_MS,
    // Node starts a .cmd file only through a shell; the arguments hold no character cmd.exe reads.
    shell: process.platform === "win32",
  });
}

/** What set-up showed a person: each question's screen, by the question's id, and the summary it ended with. */
export interface SetupScreens {
  questions: Record<string, string>;
  summary: string;
}

/**
 * Answers set-up's steps from `run`, its first, as a person accepting the defaults, with the installed launcher run in
 * `cwd`, and answers what the steps showed. Each step's JSON is kept under `<root>/artifacts`, named from `label`.
 */
async function answerSetup(sandbox: Sandbox, run: ProgramResult, label: string, cwd: string): Promise<SetupScreens> {
  const questions: Record<string, string> = {};
  for (let index = 1; ; index++) {
    const step = readStep(sandbox.root, `${label}-${index}`, run);
    if (step.step === "done") return { questions, summary: step.screen };
    if (index === MOST_SETUP_STEPS) throw new Error(`set-up did not finish in ${MOST_SETUP_STEPS} steps; the last was ${step.step}`);
    if (step.question !== null) questions[step.question.id] = step.screen;
    run = await sandbox.rerail(answerArgs(step), { env: AUTOSTART_ALLOWED, cwd });
  }
}

/**
 * Runs `npx @neralabs/rerail@<version> setup --json --port <ports.first> [--agents …]` in the sandbox's repository as a
 * person, answers each question with the installed launcher, as the step's options say, and checks the candidate is
 * what is installed and running ({@link assertCandidateInstalled}). Each step's JSON is kept under `<root>/artifacts`.
 * Answers what set-up showed.
 */
export async function setUpRerail(sandbox: Sandbox, options: { version: string; agents?: string[] }): Promise<SetupScreens> {
  const screens = await answerSetup(sandbox, await runNpxSetup(sandbox, options), "setup", sandbox.repo);
  await assertCandidateInstalled(sandbox, options.version);
  return screens;
}

/**
 * Starts Rerail in another repository of the sandbox, `repo`, as a person adds one once Rerail is set up: `rerail start`
 * there, which runs set-up's questions in a repository not set up, answered as {@link setUpRerail} answers them.
 * Answers what it showed.
 */
export async function startRerailIn(sandbox: Sandbox, repo: string): Promise<SetupScreens> {
  const first = await sandbox.rerail(["start", "--json"], { env: AUTOSTART_ALLOWED, cwd: repo });
  return await answerSetup(sandbox, first, `start-${basename(repo)}`, repo);
}

/** Whether the absolute `path` is `folder` or inside it, in either spelling of the folder (`/tmp` is `/private/tmp` on macOS). */
function isInside(path: string, folder: string): boolean {
  const spellings = existsSync(folder) ? [folder, realpathSync(folder)] : [folder];
  return spellings.some((spelling) => {
    const rest = relative(spelling, path);
    return rest === "" || (rest.split(sep)[0] !== ".." && !isAbsolute(rest));
  });
}

/** Every string in `value`, however deep. */
function strings(value: unknown): string[] {
  if (typeof value === "string") return [value];
  if (Array.isArray(value)) return value.flatMap(strings);
  if (value !== null && typeof value === "object") return Object.values(value).flatMap(strings);
  return [];
}

/**
 * The engine package beside core in `versionRoot`: core pins one per system and processor as an optional dependency,
 * and set-up installs exactly this machine's (docs/release.md, "Engine packages"), at core's own version.
 */
function assertEnginePackage(versionRoot: string, version: string): void {
  const read = (folder: string): { version: string; os?: string[]; cpu?: string[]; optionalDependencies?: Record<string, string> } =>
    JSON.parse(readFileSync(join(folder, "package.json"), "utf8"));
  const core = join(versionRoot, "node_modules", CORE_PACKAGE);
  const pinned = Object.keys(read(core).optionalDependencies ?? {});
  const held = pinned.flatMap((name) => [join(versionRoot, "node_modules", name), join(core, "node_modules", name)]).filter((folder) => existsSync(join(folder, "package.json")));
  const own = held.filter((folder) => read(folder).os?.includes(process.platform) === true && read(folder).cpu?.includes(process.arch) === true);
  if (held.length !== 1 || own.length !== 1) throw new Error(`expected one of core's ${pinned.length} engine packages installed, the one for ${process.platform} ${process.arch}; found ${held.join(", ") || "none"}`);
  const engine = read(own[0]!);
  if (engine.version !== version) throw new Error(`the engine package at ${own[0]} is ${engine.version}, not core's ${version}`);
}

/** The running daemon is `version`, serves the bundled dashboard, was started from `versionRoot`, and points nowhere into the checkout. */
function assertDaemonIsCandidate(sandbox: Sandbox, version: string, versionRoot: string): void {
  const state = readDaemonFile(sandbox);
  if (state.version !== version) throw new Error(`daemon.json says the daemon is ${state.version}, not ${version}`);
  if (state.ui !== "bundled") throw new Error(`the daemon serves the ${state.ui} dashboard, not the bundled one`);
  if (!isInside(realpathSync(state.packageRoot), versionRoot)) throw new Error(`the daemon runs from ${state.packageRoot}, outside ${versionRoot}`);
  const intoCheckout = strings(state).filter((value) => isAbsolute(value) && isInside(value, REPOSITORY_ROOT));
  if (intoCheckout.length > 0) throw new Error(`daemon.json points into the repository checkout: ${intoCheckout.join(", ")}`);
}

/**
 * The candidate's own bytes are what runs: `rerail version` prints `rerail <version>`; the running daemon is that
 * version, serves the bundled dashboard, and was started from `<rerailHome>/versions/<version>`; that version holds this
 * machine's engine package at the same version; and nothing in `daemon.json` points into the repository checkout.
 */
export async function assertCandidateInstalled(sandbox: Sandbox, version: string): Promise<void> {
  const printed = await sandbox.rerail(["version"]);
  if (printed.status !== 0 || printed.stdout.trim() !== `rerail ${version}`) throw new Error(`rerail version printed ${JSON.stringify(printed.stdout.trim())} (exit ${printed.status}), not "rerail ${version}"\n${printed.stderr}`);
  const versionRoot = join(sandbox.rerailHome, "versions", version);
  assertDaemonIsCandidate(sandbox, version, versionRoot);
  assertEnginePackage(versionRoot, version);
}
