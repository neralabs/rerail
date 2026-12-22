/**
 * Installing Rerail into a sandbox the way a person does: `npx @neralabs/rerail@<version> setup`, answered through
 * set-up's machine-readable lane as `scripts/host/azure/guest.sh` (run_setup) answers it, and then a check that what
 * runs is the candidate's installed bytes, never the repository checkout's.
 */
import { existsSync, mkdirSync, readdirSync, readFileSync, realpathSync, statSync, writeFileSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { FIRST_CORE_WITH_ENGINE_PACKAGES, predatesRelease } from "./candidate-features.js";
import { CORE_PACKAGE } from "./candidate-set.js";
import { DAEMON_STATE_FILE } from "../../src/runtime/index.js";
import { readDaemonFile } from "./daemon-client.js";
import { runProgram, type ProgramResult, type TimedLine, type WatchedRun } from "./process.js";
import { pollUntil, type Sandbox } from "./sandbox.js";

const REPOSITORY_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");

/**
 * A person accepting the defaults: allow sessions, scan this repository, start with the packs it suggests. In a
 * repository that keeps its own Rerail configuration in `.rerail`, as a teammate's clone does, set-up asks first
 * whether to use it (`repo-config`, from 0.2.3), and the person does, so it asks neither of the last two.
 */
export const SETUP_ANSWERS: Record<string, string> = { sessions: "allow", "repo-config": "use-config", "read-repo": "yes", "confirm-packs": "start" };

/** Set-up asks at most three questions; more steps than this means it is asking something a person was never asked. */
const MOST_SETUP_STEPS = 6;

/** npx downloads core, checks its signatures and installs it and its engine package. */
const INSTALL_TIMEOUT_MS = 900_000;

export interface SetupStep {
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
export function answerArgs(step: SetupStep): string[] {
  if (step.question === null) throw new Error(`set-up stopped at ${step.step}:\n${step.screen}`);
  const want = SETUP_ANSWERS[step.question.id];
  const option = step.question.options.find((candidate) => candidate.answer === want);
  if (option === undefined) throw new Error(`set-up asked ${step.question.id}, which offers no "${String(want)}" answer:\n${step.screen}`);
  return [...option.next.args];
}

/** Installs with npm globally in the sandbox home when asked, otherwise npx; set-up prints its first question. */
async function runSetup(sandbox: Sandbox, options: { version: string; agents?: string[]; global?: boolean }): Promise<WatchedRun> {
  const agents = options.agents === undefined ? [] : ["--agents", options.agents.join(",")];
  const args = ["setup", "--json", "--port", String(sandbox.ports.first), ...agents];
  const env = withoutAutostart(sandbox.env("person"));
  if (options.global === true) {
    const prefix = join(sandbox.home, "npm-global");
    const installed = await runProgram(process.platform === "win32" ? "npm.cmd" : "npm",
      ["install", "--global", "--prefix", prefix, `${CORE_PACKAGE}@${options.version}`],
      { cwd: sandbox.repo, env, timeoutMs: INSTALL_TIMEOUT_MS, shell: process.platform === "win32" });
    if (installed.status !== 0) throw new Error(`global installation failed:\n${installed.stdout}\n${installed.stderr}`);
    const cli = join(prefix, ...(process.platform === "win32" ? [] : ["lib"]), "node_modules", "@neralabs", "rerail", "dist", "cli", "cli.js");
    return runProgram(process.execPath, [cli, ...args], { cwd: sandbox.repo, env, timeoutMs: INSTALL_TIMEOUT_MS });
  }
  const npx = process.platform === "win32" ? "npx.cmd" : "npx";
  return runProgram(npx, ["--yes", `${CORE_PACKAGE}@${options.version}`, ...args], {
    cwd: sandbox.repo,
    env,
    timeoutMs: INSTALL_TIMEOUT_MS,
    // Node starts a .cmd file only through a shell; the arguments hold no character cmd.exe reads.
    shell: process.platform === "win32",
  });
}

/**
 * What set-up showed a person: each question's screen, by the question's id, and the summary it ended with; and each
 * line its first run printed on stderr, with when it arrived (set-up's install says its steps there), and when that
 * run ended.
 */
export interface SetupScreens {
  questions: Record<string, string>;
  summary: string;
  firstRunStderr: TimedLine[];
  firstRunEndedAt: number;
}

/**
 * What set-up has done so far, filled in as it goes, so a caller that times it (the journey review) still knows how far
 * it got when it throws.
 */
export interface SetupProgress {
  /** How long the first run took, npx's download and install included, until set-up's first screen. */
  firstRunElapsedMs?: number;
  firstRunStderr?: TimedLine[];
  /** Each question's screen, by the question's id. */
  questions: Record<string, string>;
  /** Each question answered, in order, and how long the answer took to bring the next screen. */
  answers: Array<{ question: string; elapsedMs: number }>;
  /** The question being answered, until its answer has brought the next screen. */
  answering?: string;
}

/**
 * Answers set-up's steps from `run`, its first, as a person accepting the defaults, with the installed launcher run in
 * `cwd`, and answers what the steps showed. Each step's JSON is kept under `<root>/artifacts`, named from `label`.
 */
async function answerSetup(sandbox: Sandbox, first: WatchedRun, label: string, cwd: string, progress: SetupProgress = { questions: {}, answers: [] }): Promise<SetupScreens> {
  const { questions } = progress;
  let run: ProgramResult = first;
  for (let index = 1; ; index++) {
    const step = readStep(sandbox.root, `${label}-${index}`, run);
    if (step.step === "done") return { questions, summary: step.screen, firstRunStderr: first.stderrLines, firstRunEndedAt: first.endedAt };
    if (index === MOST_SETUP_STEPS) throw new Error(`set-up did not finish in ${MOST_SETUP_STEPS} steps; the last was ${step.step}`);
    if (step.question !== null) questions[step.question.id] = step.screen;
    const args = answerArgs(step);
    progress.answering = step.question?.id ?? step.step;
    const answered = await sandbox.rerail(args, { env: AUTOSTART_ALLOWED, cwd });
    progress.answers.push({ question: progress.answering, elapsedMs: answered.elapsedMs });
    delete progress.answering;
    run = answered;
  }
}

/**
 * Runs `npx @neralabs/rerail@<version> setup --json --port <ports.first> [--agents …]` in the sandbox's repository as a
 * person, answers each question with the installed launcher, as the step's options say, and checks the candidate is
 * what is installed and running ({@link assertCandidateInstalled}). Each step's JSON is kept under `<root>/artifacts`.
 * `global` instead installs with `npm install --global` under the sandbox home and runs that installed CLI.
 * Answers what set-up showed; `progress`, when given, is filled in as set-up goes.
 */
export async function setUpRerail(sandbox: Sandbox, options: { version: string; agents?: string[]; progress?: SetupProgress; global?: boolean }): Promise<SetupScreens> {
  const first = await runSetup(sandbox, options);
  if (options.progress !== undefined) Object.assign(options.progress, { firstRunElapsedMs: first.elapsedMs, firstRunStderr: first.stderrLines });
  const screens = await answerSetup(sandbox, first, "setup", sandbox.repo, options.progress);
  await assertCandidateInstalled(sandbox, options.version);
  return screens;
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

const readPackage = (folder: string): { version: string; os?: string[]; cpu?: string[]; optionalDependencies?: Record<string, string> } => JSON.parse(readFileSync(join(folder, "package.json"), "utf8"));

/** The engine packages core `version` pins, by count, and the folders of those installed with it, beside core or inside it; `own` are this machine's. */
function enginePackagesHeld(sandbox: Pick<Sandbox, "rerailHome">, version: string): { pinned: number; held: string[]; own: string[] } {
  const versionRoot = join(sandbox.rerailHome, "versions", version);
  const core = join(versionRoot, "node_modules", CORE_PACKAGE);
  const pinned = Object.keys(readPackage(core).optionalDependencies ?? {});
  const held = pinned.flatMap((name) => [join(versionRoot, "node_modules", name), join(core, "node_modules", name)]).filter((folder) => existsSync(join(folder, "package.json")));
  const own = held.filter((folder) => readPackage(folder).os?.includes(process.platform) === true && readPackage(folder).cpu?.includes(process.arch) === true);
  return { pinned: pinned.length, held, own };
}

/**
 * The engine package of core `version`: core pins one per system and processor as an optional dependency, and set-up
 * installs exactly this machine's (docs/release.md, "Engine packages"), at core's own version.
 */
function assertEnginePackage(sandbox: Sandbox, version: string): void {
  const { pinned, held, own } = enginePackagesHeld(sandbox, version);
  if (own.length !== 1 || held.length !== 1) throw new Error(`expected one of core's ${pinned} engine packages installed, the one for ${process.platform} ${process.arch}; found ${held.join(", ") || "none"}`);
  const engine = readPackage(own[0]!);
  if (engine.version !== version) throw new Error(`the engine package at ${own[0]} is ${engine.version}, not core's ${version}`);
}

/**
 * The engine a core older than {@link FIRST_CORE_WITH_ENGINE_PACKAGES} bundles: this machine's, in core's own `native/`
 * folder (`rerail_engine.<system>-<processor>[-<libc or toolchain>].node`).
 */
function assertBundledEngine(versionRoot: string): void {
  const native = join(versionRoot, "node_modules", CORE_PACKAGE, "native");
  const prefix = `rerail_engine.${process.platform}-${process.arch}`;
  const engines = existsSync(native) ? readdirSync(native).filter((name) => name.endsWith(".node")) : [];
  if (!engines.some((name) => name === `${prefix}.node` || name.startsWith(`${prefix}-`))) throw new Error(`expected core's bundled engine for ${process.platform} ${process.arch} in ${native}; found ${engines.join(", ") || "none"}`);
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
 * How long the daemon set-up started may take to write its `daemon.json` once set-up has returned. Set-up waits 15 s for
 * the daemon, then reports success even when it did not start (#537), so on a loaded machine the file can come late.
 */
const DAEMON_FILE_WITHIN_MS = 20_000;

/** The last set-up step kept under `<root>/artifacts` (`readStep`): its screen, and what it printed on stderr. */
export function lastSetupScreen(root: string): string {
  const artifacts = join(root, "artifacts");
  const steps = existsSync(artifacts) ? readdirSync(artifacts).filter((name) => /^(?:setup|start-.+)-\d+\.json$/u.test(name)) : [];
  // The newest step written; within one set-up, the highest step number.
  const stepNumber = (name: string): number => Number(/-(\d+)\.json$/u.exec(name)?.[1] ?? 0);
  const last = steps.map((name) => ({ name, at: statSync(join(artifacts, name)).mtimeMs })).sort((one, other) => one.at - other.at || stepNumber(one.name) - stepNumber(other.name)).at(-1)?.name;
  if (last === undefined) return `no set-up step was kept in ${artifacts}`;
  const text = readFileSync(join(artifacts, last), "utf8");
  let screen = text;
  try {
    screen = (JSON.parse(text) as Partial<SetupStep>).screen ?? text;
  } catch {
    // Kept as printed.
  }
  const stderrPath = join(artifacts, last.replace(/\.json$/u, ".stderr.txt"));
  const stderr = existsSync(stderrPath) ? readFileSync(stderrPath, "utf8").trim() : "";
  return `${last}:\n${screen}${stderr === "" ? "" : `\nstderr:\n${stderr}`}`;
}

/**
 * Waits up to {@link DAEMON_FILE_WITHIN_MS} for the daemon's `daemon.json`; when it never comes, fails with set-up's last
 * screen, which names "The dashboard did not start: …" when that is why.
 */
async function awaitDaemonFile(sandbox: Pick<Sandbox, "root" | "rerailHome">): Promise<void> {
  if (await pollUntil(() => existsSync(join(sandbox.rerailHome, DAEMON_STATE_FILE)), DAEMON_FILE_WITHIN_MS)) return;
  throw new Error(`the daemon wrote no ${DAEMON_STATE_FILE} in ${sandbox.rerailHome} within ${DAEMON_FILE_WITHIN_MS / 1000} s of set-up ending. Set-up reports success when its daemon could not start (#537); its last step was ${lastSetupScreen(sandbox.root)}`);
}

/**
 * The candidate's own bytes are what runs: `rerail version` prints `rerail <version>`; the running daemon is that
 * version (its `daemon.json` waited for, as set-up may return before the daemon writes it), serves the bundled
 * dashboard, and was started from `<rerailHome>/versions/<version>`; that version holds this
 * machine's engine package at the same version, and no other (or, before {@link FIRST_CORE_WITH_ENGINE_PACKAGES}, core's
 * bundled engine for this machine); and nothing in `daemon.json` points into the repository checkout.
 */
export async function assertCandidateInstalled(sandbox: Sandbox, version: string): Promise<void> {
  const printed = await sandbox.rerail(["version"]);
  if (printed.status !== 0 || printed.stdout.trim() !== `rerail ${version}`) throw new Error(`rerail version printed ${JSON.stringify(printed.stdout.trim())} (exit ${printed.status}), not "rerail ${version}"\n${printed.stderr}`);
  const versionRoot = join(sandbox.rerailHome, "versions", version);
  await awaitDaemonFile(sandbox);
  assertDaemonIsCandidate(sandbox, version, versionRoot);
  if (predatesRelease(version, FIRST_CORE_WITH_ENGINE_PACKAGES)) assertBundledEngine(versionRoot);
  else assertEnginePackage(sandbox, version);
}
