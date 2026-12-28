import { existsSync, statSync } from "node:fs";
import type { Progress } from "../runtime/progress.js";
import { readRemoteConfig } from "../runtime/remote-config.js";
import { homedir } from "node:os";
import { posix, win32 } from "node:path";
import { and, eq } from "drizzle-orm";
import { isHomeFolder } from "../engine/catalog/checkout-control.js";
import type { RulesDashboardScope } from "../api/session-contracts.js";
import { databaseChangeFeed, type ChangeFeedOptions } from "../api/change-feed.js";
import { CODING_AGENT_NAMES, type ConnectResult } from "../setup/coding-agents.js";
import { defaultRerailDatabasePath, openRerailDatabase, type RerailDatabase } from "../engine/storage/database.js";
import { HARNESSES, type Harness } from "../setup/harness-registration.js";
import type { CheckoutContext, RepositoryKey, RepositoryStartState, RuleSetting } from "../engine/catalog/repository-model.js";
import { readCloneIdOrThrow, repositoryIdentityLocation } from "../engine/catalog/repository-identity.js";
import { cliRecordedBy, lookupCheckout, recordCheckout, refuseUnacceptedForAgent, startedRepositoryNames } from "../engine/catalog/repository-registry.js";
import {
  checkoutName,
  checkoutStatus,
  createWorkspaceStartProbe,
  onRuleCount,
  checkoutRulesNotRun,
  setStarted,
  startedRepositories,
  startSetUpRepository,
  stateOf,
  workspaceStartState,
  type RepositorySetupIo,
  workspaceSetUp,
} from "../runtime/repository-start.js";
import { recordSetUp } from "../engine/catalog/rule-configuration.js";
import { loadRulePacks, packIdOfPackage, recommendRulePacks, RERAIL_PUBLISHER, rulePackShortName, rulesStartingOn, type NoFitExplanation, type RulePack, type RulePackRecommendation } from "../engine/catalog/rule-packs.js";
import { managedCoreVersion, loadRuleCatalog } from "../engine/catalog/rule-catalog.js";
import type { RuleCatalog } from "../engine/catalog/repository-model.js";
import { readRepositoryLintConfig } from "../engine/catalog/lint-config/repository-lint-config.js";
import { requestPreparation } from "../engine/rr/programs/rr-preparation-requests.js";
import {
  discoverPacks,
  installedPackVersion,
  installPackVersions,
  parsePackVersions,
  npmResolutionRegistry,
  type PackDiscovery,
  type PackStore,
  type PackVersion,
  type ResolutionRegistry,
} from "../setup/rule-pack-store.js";
import { resolvePackVersion } from "../setup/configuration-resolution.js";
import semver from "semver";
import { ruleAttachments, ruleSettings } from "../engine/storage/schema.js";
import { setupReviewOffered } from "../engine/catalog/setup-review.js";
import {
  CONFIRM_PACKS_ANSWERS,
  confirmPacksAnswers,
  NO_AGENTS,
  NO_PACKS,
  NO_REPO_ANSWERS,
  PACKS_NOT_DOWNLOADED_ANSWERS,
  PICK_PACKS_ANSWERS,
  packsNotDownloadedQuestion,
  pickPacksQuestion,
  noRepoQuestion,
  READ_REPO_ANSWERS,
  readRepoQuestion,
  REPO_CONFIG_ANSWERS,
  repoConfigQuestion,
  SESSIONS_ANSWERS,
  sessionsQuestion,
  SETUP_FLAGS,
  recommendedPacksQuestion,
  renderPacksPrompt,
  renderAnswerHint,
  renderAnswerPrompt,
  renderFolderNotFound,
  renderFolderPrompt,
  renderNotNow,
  renderMenu,
  renderQuestion,
  renderQuestionHead,
  renderSkipped,
  renderSessionsDeclined,
  renderStoppedRepo,
  renderSummary,
  setupQuestion,
  type AgentsConnection,
  type AvailablePack,
  type CodingAgent,
  type DashboardLink,
  type QuestionForm,
  type QuestionStep,
  type ConfiguredPackLine,
  type RecommendedPacksInput,
  type SetupCommand,
} from "../harness/setup-screens.js";
import { configurationLeftOut, configurationProblems, repositoryConfiguration, type ConfiguredPack, type RepositoryConfiguration } from "../setup/repository-configuration.js";
import { declaredPackRuleConfigs, type DeclaredRuleConfig } from "../engine/catalog/packs-file/pack-config.js";
import { packAttachmentFolders, PacksFileError } from "../engine/catalog/packs-file/packs-file.js";
import { listedPackCatalog } from "../engine/catalog/packs-file/checkout-packs.js";
import { sentence } from "../engine/diagnostics/sentence.js";
import type { SetupQuestion, SetupQuestionId, SetupStep } from "../harness/setup-step.js";

/**
 * The six-step set-up behind `rerail setup` and `rerail start`: ask before reading the
 * repository, recommend rule packs, confirm, start in this repository only, then the summary. Nothing
 * is written to the repository, its Git metadata, or the database before the person says yes.
 *
 * Terminal lane: one run, asking through `io.ask`. Agent lane: no `io.ask`; each run prints the next
 * question and stops, and the coding agent runs set-up again with `--answer`, `--repo` and `--agents`.
 * Every answer re-run starts from what it is told, so repeating one repeats no earlier side effect.
 */

/** `--agents claude-code,cursor`; each entry is an id or the name people see ("Claude Code"). */
export function parseCodingAgents(list: string): Harness[] {
  const entries = list.split(",").map(entry => entry.trim()).filter(Boolean);
  if (entries.length === 0) throw new Error(`Name at least one coding agent: ${HARNESSES.join(", ")}`);
  return [...new Set(entries.map(entry => {
    const wanted = entry.toLowerCase();
    const agent = HARNESSES.find(id => id === wanted || CODING_AGENT_NAMES[id].toLowerCase() === wanted);
    if (agent === undefined) throw new Error(`Unknown coding agent: ${entry}. Rerail works with ${HARNESSES.join(", ")}.`);
    return agent;
  }))];
}

/**
 * `--agents` as set-up takes it, or `none` to connect none. A fresh run fails on a bad list before anything changes. An
 * answer's bad list (`--answer`, relayed from a person's typing) becomes `agentsError`, and set-up asks its confirm
 * question again. `rerail install --agents` takes no `none`: it would do nothing.
 */
export function setupAgents(list: string | undefined, answer: string | undefined): Pick<RepositorySetupOptions, "agents" | "agentsError"> {
  if (list === undefined) return {};
  if (list.trim().toLowerCase() === NO_AGENTS) return { agents: [] };
  try {
    return { agents: parseCodingAgents(list) };
  } catch (error) {
    if (answer === undefined) throw error;
    return { agentsError: error instanceof Error ? error.message : String(error) };
  }
}

/**
 * `--packs typescript@0.1.1,complexity@0.1.1`, or `none` for no pack, as `setupAgents` takes `--agents`: an answer's
 * bad list asks again.
 */
export function setupPacks(list: string | undefined, answer: string | undefined): Pick<RepositorySetupOptions, "packs" | "packsError"> {
  if (list === undefined) return {};
  if (list.trim() === NO_PACKS) return { packs: [] };
  try {
    return { packs: parsePackVersions(list) };
  } catch (error) {
    if (answer === undefined) throw error;
    return { packsError: error instanceof Error ? error.message : String(error) };
  }
}

export type DashboardPage = "rules";

/**
 * Which running daemon a dashboard link keeps. `active`: only the active install's, as set-up ends: one from another
 * package is replaced. `running`: whichever runs, as `rerail start` ends in a repository set up before, in both its
 * forms: the daemon serves every repository and session of the home, and a coding agent's next hook replaces one from
 * another package anyway. Both start the active install's where none runs.
 */
export type DashboardDaemon = "active" | "running";

/**
 * How set-up shows a dashboard page. `link`: the link alone. `open`: the daemon also opens it, with a code it mints and
 * hands its own opener, so the code reaches neither set-up's output (which a coding agent may read) nor an opener its
 * environment chose, the link set-up prints carries none, and the browser it connects is remembered.
 */
export type DashboardOpen = "link" | "open";

/** What set-up needs from the machine; the CLI builds it (`setupEnvironment`), tests fake it. */
export interface SetupEnvironment {
  /** Coding agents installed on this computer. */
  agentsFound(): readonly Harness[];
  /**
   * Coding agents an earlier set-up or `rerail install` found or was named (`seenCodingAgents`), or undefined when there
   * is no record to go by.
   */
  agentsSeen(): readonly Harness[] | undefined;
  /**
   * Connect these coding agents, each on its own, and record every one found or named as seen, but one that could not
   * be connected, which leaves the record. `repoRoot` is the repository the person said yes to, if any. `onlyNamed`
   * (`--agents none`): change no coding agent's config but those in `agents` (`connectCodingAgents`).
   */
  connect(agents: readonly Harness[], repoRoot: string | undefined, options?: { onlyNamed?: boolean }): Promise<ConnectResult>;
  /** Whether the person has let Rerail read their coding agent sessions on this computer (T2b, asked once). */
  sessionsApproved(): boolean;
  /** Record their answer: yes is kept, no takes back an earlier yes. */
  setSessionsApproved(approved: boolean): Promise<void>;
  /**
   * A dashboard page scoped to `scope`'s repository and checkout; the link is always returned. `open`: how to show it
   * ({@link DashboardOpen}); where a browser was tried and none opened, E6 says why. `daemon`: which running daemon it
   * keeps.
   */
  dashboard(scope: RulesDashboardScope, page: DashboardPage, open: DashboardOpen, daemon: DashboardDaemon): Promise<DashboardLink>;
  /** Where rule packs are fetched from and installed to: npm, into the Rerail home. */
  readonly packs: PackStore;
  /** Where the version of a pack that follows the repository's channel is read (Decision 0807); npm when absent. */
  readonly resolutionRegistry?: ResolutionRegistry;
  /** Progress for steps that wait on npm (pack discovery); silent when absent. */
  readonly progress?: Progress;
}

export interface RepositorySetupOptions {
  databasePath?: string;
  /** `--agents`: the coding agents to connect. Those found on this computer when absent; none with `--agents none`. */
  agents?: readonly Harness[];
  /** An answer's `--agents` that `parseCodingAgents` rejected: set-up asks its confirm question again, with this error. */
  agentsError?: string;
  /**
   * `--packs`: the rule packs, at exact versions, an answer installs: the ones its question showed, or those the person
   * chose. Nothing is installed before an answer that names them.
   */
  packs?: readonly PackVersion[];
  /** An answer's `--packs` that is not `<id>@<version>,…` (or `<package>@<version>`): set-up asks its confirm question again, with this error. */
  packsError?: string;
  /** `rerail start --repository`: start every checkout of the repository, not just this one and those inside it. */
  repository?: boolean;
  /** `--answer`: the person's answer, relayed by the coding agent. */
  answer?: string;
  /** What the agent lane's answer commands run; `rerail setup` when absent. */
  setupCommand?: SetupCommand;
  /** `--json`: what each answer's `next.args` start with; `setup --json` when absent. */
  nextArgs?: readonly string[];
  /** `--json`: the question a run stopped at. */
  onQuestion?: (question: SetupQuestion) => void;
  /** Watch overrides for tests observing external dashboard/CLI starts while a terminal prompt waits. */
  externalStartWatch?: ExternalStartWatchOptions;
  environment: SetupEnvironment;
}

export interface ExternalStartWatchOptions {
  /** `node:fs`'s `watch` by default; tests pass one to drive notices without waiting on the OS. */
  readonly watch?: ChangeFeedOptions["watch"];
  /** Fallback poll interval while a terminal question waits; {@link EXTERNAL_START_BEAT_MS} by default. */
  readonly beatMs?: number;
}

export interface SetupRequest extends RepositorySetupOptions {
  /** Where set-up ran. Its repository is the one Rerail offers to read. */
  cwd: string;
  /** `--repo`: the folder the person named. Naming it is the go-ahead to read it. */
  repo?: string;
  /**
   * `--allow-sessions`: set-up in a script. The yes to reading sessions, recorded before anything else so the run's own
   * `--answer` goes on to the next question instead of being used up on that one.
   */
  allowSessions?: boolean;
}

/**
 * How a set-up run ended. `waiting`: the agent lane stopped at a question; `cancelled`: terminal input ended;
 * `declined`: the person did not let Rerail read their sessions, so nothing was set up; `not-now`: the person
 * answered "Not now" to the confirm question, so nothing was installed, connected or turned on.
 */
export type SetupOutcome =
  | { status: "waiting" | "cancelled" | "skipped" | "declined" | "not-now" }
  | { status: "started" | "stopped"; repositoryName: string; ruleCount: number };

export interface RepositoryStartReport {
  /** The state before this start. */
  previous: RepositoryStartState;
  /** The repository was not set up, so this start ran set-up's questions. */
  setUpRan: boolean;
  repositoryName: string;
  /** Rules on now; 0 while set-up waits for an answer. */
  ruleCount: number;
  /** Terminal input ended before set-up finished; nothing was turned on. */
  cancelled: boolean;
  /** How it ended: `started` for a repository set up before, the set-up's outcome otherwise. */
  status: SetupOutcome["status"];
}

const DEFAULT_NEXT_ARGS: readonly string[] = ["setup", "--json"];

const ANSWERS: readonly string[] = [...new Set<string>([...SESSIONS_ANSWERS, ...REPO_CONFIG_ANSWERS, ...READ_REPO_ANSWERS, ...CONFIRM_PACKS_ANSWERS, ...NO_REPO_ANSWERS])];

interface Repository {
  root: string;
  name: string;
}

interface Run {
  readonly io: RepositorySetupIo;
  readonly request: SetupRequest;
  readonly databasePath: string;
  /** The main flow's questions this run expects to ask, in order, which the terminal numbers "Step 1 of 3". */
  readonly steps: readonly SetupQuestionId[];
}

const EXTERNAL_START_BEAT_MS = 1_000;

type ExternalStartState = Exclude<RepositoryStartState, "stopped">;

type ChoiceResult<K extends string> =
  | { readonly kind: "picked"; readonly key: K }
  | { readonly kind: "halted" }
  | { readonly kind: "external"; readonly state: ExternalStartState };

type PacksResult =
  | { readonly kind: "picked"; readonly packs: PackVersion[] }
  | { readonly kind: "halted" }
  | { readonly kind: "external"; readonly state: ExternalStartState };

const isInteractiveTerminal = (io: RepositorySetupIo): boolean =>
  io.lane === "terminal" && (io.choose !== undefined || io.ask !== undefined);

/**
 * Watches `databasePath` for another process (the dashboard, another CLI, a coding agent) starting or setting up
 * `root` while a terminal prompt waits. Always fires `onExternal("started")` when `root` becomes `started` (set up
 * and started). When `resolveOnNotSetUp` is true (the final start confirmation prompt), also fires
 * `onExternal("not-set-up")` once `root` has been observed `stopped` and then transitions to `not-set-up` (as
 * `POST /api/repository/start` leaves a recorded-but-not-set-up repository). Returns the stop function that closes the
 * feed and any read-only DB handle.
 */
function watchRepositoryStart(
  root: string,
  databasePath: string,
  onExternal: (state: ExternalStartState) => void,
  options: ExternalStartWatchOptions & { readonly resolveOnNotSetUp?: boolean } = {},
): () => void {
  const probe = createWorkspaceStartProbe(databasePath, root);
  const resolveOnNotSetUp = options.resolveOnNotSetUp === true;
  let closed = false;
  let sawStopped = false;
  let stopListening: (() => void) | undefined;

  const stop = (): void => {
    if (closed) return;
    closed = true;
    stopListening?.();
    stopListening = undefined;
    feed.close();
    probe.close();
  };

  const check = (): void => {
    if (closed) return;
    const state = probe.state();
    if (state === undefined) return;
    if (state === "stopped") {
      sawStopped = true;
      return;
    }
    if (state === "started" || (resolveOnNotSetUp && sawStopped)) {
      stop();
      onExternal(state);
    }
  };

  const feed = databaseChangeFeed(databasePath, () => probe.dataVersion(), {
    beatMs: options.beatMs ?? EXTERNAL_START_BEAT_MS,
    ...(options.watch === undefined ? {} : { watch: options.watch }),
  });
  stopListening = feed.listen(notice => {
    if (notice === "data" || notice === "beat") check();
  });
  // Read once immediately: catches an already-started repo, records `stopped` as the baseline, and establishes SQLite's snapshot.
  check();
  return stop;
}

/**
 * Runs a terminal prompt for `repository`, aborting it cleanly when another process starts or sets up `repository`
 * while it waits. Non-terminal lanes and prompts without a repository run with no watcher.
 */
async function promptWhileWatching<T>(
  run: Run,
  repository: Repository | undefined,
  resolveOnNotSetUp: boolean,
  prompt: (signal?: AbortSignal) => Promise<T>,
): Promise<{ readonly kind: "answered"; readonly value: T } | { readonly kind: "external"; readonly state: ExternalStartState }> {
  if (!isInteractiveTerminal(run.io) || repository === undefined) return { kind: "answered", value: await prompt(undefined) };
  const controller = new AbortController();
  let external: ExternalStartState | undefined;
  const stop = watchRepositoryStart(repository.root, run.databasePath, state => {
    external = state;
    controller.abort();
  }, { ...run.request.externalStartWatch, resolveOnNotSetUp });
  try {
    if (external !== undefined) return { kind: "external", state: external };
    const value = await prompt(controller.signal);
    if (external !== undefined) return { kind: "external", state: external };
    return { kind: "answered", value };
  } finally {
    stop();
  }
}

/**
 * The main flow's questions: whether Rerail may see sessions (asked once), whether to use the repo's own `.rerail`
 * configuration (when it has one), whether to scan the repo (or, without one, which project), and the confirm
 * question, which a repository set up already never gets.
 */
function mainSteps(environment: SetupEnvironment, readRepo: boolean, confirmPacks = true, repoConfig = false): SetupQuestionId[] {
  return [
    ...(environment.sessionsApproved() ? [] : ["sessions" as const]),
    ...(repoConfig ? ["repo-config" as const] : []),
    ...(readRepo ? ["read-repo" as const] : []),
    ...(confirmPacks ? ["confirm-packs" as const] : []),
  ];
}

/**
 * The steps a run for `repository` asks, read before it asks any: undefined, or the home folder, asks which project
 * (counted as the scan step) and then the confirm question; `chosen` (named by the person) skips the scan question, as
 * an earlier set-up's offer of the review does; a repository set up already is asked neither.
 */
function stepsFor(environment: SetupEnvironment, databasePath: string, repository: Repository | undefined, chosen: boolean): SetupQuestionId[] {
  if (repository === undefined || isHomeFolder(repository.root)) return mainSteps(environment, true);
  const state = setUpState(repository.root, databasePath);
  if (state === "set-up") return mainSteps(environment, false, false);
  return mainSteps(environment, !chosen && state === "not-set-up", true, repositoryConfiguration(repository.root, { home: environment.packs.home }) !== undefined);
}

/** The Rerail home set-up installs packs into, and so reads them back from: its pack store's. */
const packsHome = (run: Run): string => run.request.environment.packs.home;

function say(io: RepositorySetupIo, screen: string): void {
  io.say(screen.replace(/\n$/u, ""));
}

function codingAgents(ids: readonly Harness[]): CodingAgent[] {
  return ids.map(id => ({ id, name: CODING_AGENT_NAMES[id] }));
}

function halted(io: RepositorySetupIo): SetupOutcome {
  return { status: io.ask === undefined ? "waiting" : "cancelled" };
}

/**
 * T2b, before set-up reads or connects anything: may Rerail read the person's coding agent sessions? Asked until they
 * allow it, then never again on this computer; declining takes back an earlier yes. The answer is used up here; `repo`
 * is the folder the run is for, which the allow answer carries on (set-up then still asks before reading it). Returns
 * the answer the rest of set-up goes on with, or how the run ended.
 */
async function approveSessions(run: Run, answer: string | undefined, repo: string | undefined): Promise<{ answer: string | undefined } | SetupOutcome> {
  const { environment } = run.request;
  if (answer === "decline") {
    await environment.setSessionsApproved(false);
    say(run.io, renderSessionsDeclined(run.io.lane));
    return { status: "declined" };
  }
  if (answer === "allow") {
    await environment.setSessionsApproved(true);
    return { answer: undefined };
  }
  if (environment.sessionsApproved()) return { answer };
  const picked = await choose(run, sessionsForm(run, repo), SESSIONS_ANSWERS);
  if (picked.kind !== "picked") return halted(run.io);
  return approveSessions(run, picked.key, repo);
}

/** T2b's question; a relayed run asks it of the person reading it in a coding agent session. */
function sessionsForm(run: Run, repo: string | undefined): QuestionForm {
  return sessionsQuestion({
    carriedArgs: repo === undefined ? [] : [SETUP_FLAGS.repo, repo],
    remoteHosts: remoteHostsOf(packsHome(run)),
    inSession: run.io.relayed === true || run.io.lane === "json",
    ...(run.request.setupCommand === undefined ? {} : { setupCommand: run.request.setupCommand }),
  });
}

/** The hosts of this home's remotes (`rerail remote`), or null when their configuration cannot be read. */
function remoteHostsOf(home: string): string[] | null {
  try {
    return readRemoteConfig(home).remotes.map(remote => new URL(remote.url).host);
  } catch {
    return null;
  }
}

/** `""` takes the first answer (the cursor is on it); `2` the second; an answer key itself also works. */
function pickAnswer<K extends string>(line: string, keys: readonly K[]): K | undefined {
  const text = line.trim().toLowerCase();
  if (text === "") return keys[0];
  if (/^\d+$/u.test(text)) return keys[Number.parseInt(text, 10) - 1];
  return keys.find(key => key === text);
}

/** Say the question; in the terminal, wait for a valid answer (a menu at a real terminal) or an external start of `repository`. */
async function choose<K extends string>(
  run: Run,
  form: QuestionForm,
  keys: readonly K[],
  repository?: Repository,
  resolveOnNotSetUp = false,
): Promise<ChoiceResult<K>> {
  const { io } = run;
  // The no-repo question stands where the read-repo question would: a folder typed there is read without asking.
  const index = run.steps.indexOf(form.id === "no-repo" ? "read-repo" : form.id);
  const step: QuestionStep | undefined = index < 0 ? undefined : { index: index + 1, total: run.steps.length };
  const chooseMenu = io.choose;
  if (io.lane === "terminal" && chooseMenu !== undefined) {
    const result = await promptWhileWatching(run, repository, resolveOnNotSetUp, async signal => {
      say(io, renderQuestionHead(form, step));
      return await chooseMenu({ count: keys.length, frame: highlight => renderMenu(form, highlight) }, signal);
    });
    if (result.kind === "external") return result;
    return result.value === undefined ? { kind: "halted" } : { kind: "picked", key: keys[result.value]! };
  }
  const askLine = io.ask;
  if (askLine === undefined) {
    say(io, renderQuestion(form, io.lane, step));
    if (io.lane === "json") run.request.onQuestion?.(setupQuestion(form, run.request.nextArgs ?? DEFAULT_NEXT_ARGS));
    return { kind: "halted" };
  }
  const result = await promptWhileWatching(run, repository, resolveOnNotSetUp, async signal => {
    say(io, renderQuestion(form, io.lane, step));
    for (;;) {
      const line = await askLine(renderAnswerPrompt(), signal);
      if (line === undefined) return undefined;
      const picked = pickAnswer(line, keys);
      if (picked !== undefined) return picked;
      io.say(renderAnswerHint(keys.length));
    }
  });
  if (result.kind === "external") return result;
  return result.value === undefined ? { kind: "halted" } : { kind: "picked", key: result.value };
}

/**
 * The folder a typed answer names, absolute. `~` stands for the home folder, and on Windows so does `~\`, and one pair
 * of double quotes around the answer goes: Explorer's "Copy as path" adds them, and no Windows file name holds one.
 */
export function folderFromAnswer(answer: string, home: string, platform: NodeJS.Platform = process.platform): string {
  const windows = platform === "win32";
  const paths = windows ? win32 : posix;
  let trimmed = answer.trim();
  if (windows && trimmed.length >= 2 && trimmed.startsWith('"') && trimmed.endsWith('"')) trimmed = trimmed.slice(1, -1);
  const fromHome = trimmed === "~" || trimmed.startsWith("~/") || (windows && trimmed.startsWith("~\\"));
  return paths.resolve(fromHome ? paths.join(home, trimmed.slice(1)) : trimmed);
}

/** The repository at a folder the person named: its Git root, or the folder itself outside Git. */
function repositoryAt(folder: string): Repository | undefined {
  const path = folderFromAnswer(folder, homedir());
  try {
    if (!statSync(path).isDirectory()) return undefined;
  } catch {
    return undefined;
  }
  const { workspaceRoot } = repositoryIdentityLocation(path);
  return { root: workspaceRoot, name: checkoutName(workspaceRoot, true) };
}

const HOME_FOLDER_REFUSED = "Start Rerail inside a repository, not your home folder.";

/** The Git repository set-up ran in, if any. A plain folder, or the home folder, is no repository to offer. */
function repositoryHere(cwd: string): Repository | undefined {
  const location = repositoryIdentityLocation(cwd);
  if (!location.git || isHomeFolder(location.workspaceRoot)) return undefined;
  return { root: location.workspaceRoot, name: checkoutName(location.workspaceRoot, true) };
}

async function askFolder(io: RepositorySetupIo): Promise<Repository | undefined> {
  if (io.ask === undefined) return undefined;
  for (;;) {
    const line = await io.ask(renderFolderPrompt());
    if (line === undefined) return undefined;
    if (line.trim() === "") continue;
    const repository = repositoryAt(line);
    if (repository !== undefined) return repository;
    say(io, renderFolderNotFound({ folder: line.trim() }, io.lane));
  }
}

/**
 * The packs a line names: each entry a number from the list, a pack as `--packs` names it (its id, or a third party's
 * package name), or that at the listed version. Undefined, with the reason, for an entry that names none of them.
 */
export function pickPacks(line: string, available: readonly AvailablePack[]): PackVersion[] | string {
  const entries = line.split(",").map(entry => entry.trim()).filter(entry => entry !== "");
  if (entries.length === 0) return "Name at least one rule pack.";
  const picked: PackVersion[] = [];
  for (const entry of entries) {
    const byNumber = /^\d+$/u.test(entry) ? available[Number.parseInt(entry, 10) - 1] : undefined;
    const found = byNumber ?? available.find(pack => pack.id === entry || `${pack.id}@${pack.version}` === entry);
    if (found === undefined) return `${entry} is not one of the rule packs listed.`;
    if (!picked.some(pack => pack.packageName === found.packageName)) picked.push({ packageName: found.packageName, id: packIdOfPackage(found.packageName)!, version: found.version });
  }
  return picked;
}

async function askPacks(run: Run, repository: Repository, available: readonly AvailablePack[]): Promise<PacksResult> {
  const { io } = run;
  const askLine = io.ask;
  if (askLine === undefined) return { kind: "halted" };
  const result = await promptWhileWatching(run, repository, false, async signal => {
    for (;;) {
      const line = await askLine(renderPacksPrompt({ available }), signal);
      if (line === undefined) return undefined;
      const picked = pickPacks(line, available);
      if (typeof picked !== "string") return picked;
      say(io, picked);
    }
  });
  if (result.kind === "external") return result;
  return result.value === undefined ? { kind: "halted" } : { kind: "picked", packs: result.value };
}


/** The database, read only, for set-up's reads before the person says yes. Undefined before it exists. */
function readDatabase<T>(run: Run, read: (database: RerailDatabase) => T): T | undefined {
  if (!existsSync(run.databasePath)) return undefined;
  const database = openRerailDatabase(run.databasePath, { readonly: true });
  try {
    return read(database);
  } finally {
    database.$client.close();
  }
}

/**
 * The database for set-up's writes, with the repository's checkout recorded: only after the person said yes. Every
 * write, the checkout's included, is one immediate transaction, so a failure partway leaves nothing behind and no other
 * process sees half of it. The writes inside nest as savepoints.
 */
function withCheckout<T>(run: Run, repository: Repository, action: (database: RerailDatabase, checkout: CheckoutContext) => T): T {
  const database = openRerailDatabase(run.databasePath);
  const by = cliRecordedBy();
  try {
    return database.transaction(() => {
      const checkout = recordCheckout(database, repository.root, by);
      // Rolled back with the recording where a coding agent would set up a repository its checkout only names.
      refuseUnacceptedForAgent(database, checkout, by);
      return action(database, checkout);
    }, { behavior: "immediate" });
  } finally {
    database.$client.close();
  }
}

/** The rule packs added to a repository, each at the folders it is added in. */
function attachedPacks(database: RerailDatabase, repositoryKey: RepositoryKey): { packId: string; folder: string }[] {
  return database.select({ packId: ruleAttachments.sourceId, folder: ruleAttachments.folder }).from(ruleAttachments)
    .where(and(eq(ruleAttachments.repositoryKey, repositoryKey), eq(ruleAttachments.sourceKind, "pack")))
    .orderBy(ruleAttachments.sourceId, ruleAttachments.folder).all();
}

/** Each added pack once, by name, with the folders it is added in: "TSLint", "Python in api". */
function packLabels(packs: readonly { packId: string; folder: string }[], listed: readonly RulePack[] = []): string[] {
  const folders = new Map<string, string[]>();
  for (const { packId, folder } of packs) folders.set(packId, [...(folders.get(packId) ?? []), folder]);
  for (const pack of listed) for (const folder of pack.checkoutFolders ?? []) folders.set(pack.id, [...(folders.get(pack.id) ?? []), folder]);
  const names = new Map([...loadRulePacks(), ...listed].map(pack => [pack.id, pack.name]));
  return [...folders].map(([packId, at]) => {
    const name = names.get(packId) ?? packId;
    return at.includes("") ? name : `${name} in ${at.join(", ")}`;
  });
}

/**
 * The rule settings the repository's own lint config gives the rules of packs `packIds`, owned by the repository,
 * read from its files now and marked as the lint config's (`origin`), so `rerail packs calibrate` may change them
 * later. None for a rule the repository has a setting of its own for in that folder (one the person made in the
 * dashboard stands).
 */
function lintConfigSettings(database: RerailDatabase, home: string, root: string, repositoryKey: RepositoryKey, packIds: readonly string[]): RuleSetting[] {
  const own = new Set(database.select({ folder: ruleSettings.folder, targetId: ruleSettings.targetId }).from(ruleSettings).where(and(
    eq(ruleSettings.ownerKind, "repository"),
    eq(ruleSettings.ownerId, repositoryKey),
    eq(ruleSettings.targetKind, "rule"),
  )).all().map(row => `${row.folder}\0${row.targetId}`));
  return readRepositoryLintConfig(root, loadRuleCatalog(home), packIds).settings
    .filter(setting => !own.has(`${setting.folder}\0${setting.ruleId}`))
    .map(({ ruleId, folder, on, config }) => ({ owner: { kind: "repository", repositoryKey }, folder, targetKind: "rule", targetId: ruleId, on, mode: null, config, origin: "lint-config" }));
}

/** The packs the configuration at `root` keeps in the repository, as its sessions run them. */
function listedPacks(home: string, root: string): RulePack[] {
  return [...listedPackCatalog(loadRuleCatalog(home), root, managedCoreVersion(home)).packs.values()].filter(pack => pack.checkoutFolders !== undefined);
}

/**
 * Where set-up finds the repository at `root`, read-only, like `workspaceStartState`. `review-offered`: an earlier
 * version's set-up offered the dashboard's review and the person has changed nothing there; set-up goes on to its
 * confirm question. A repository set up any way, the dashboard's review included, is `set-up`: `rerail start` just
 * starts it with the packs it has.
 */
function setUpState(root: string, databasePath: string): "not-set-up" | "review-offered" | "set-up" {
  if (!existsSync(databasePath)) return "not-set-up";
  if (workspaceSetUp(root, databasePath)) return "set-up";
  const database = openRerailDatabase(databasePath, { readonly: true });
  try {
    const checkout = lookupCheckout(database, root);
    return checkout !== undefined && setupReviewOffered(database, checkout.repositoryKey) ? "review-offered" : "not-set-up";
  } finally {
    database.$client.close();
  }
}

/** The dashboard scope of a repository that is set up: its recorded checkout, or the one it resolves to. */
function dashboardScope(run: Run, repository: Repository): RulesDashboardScope {
  const checkout = readDatabase(run, database => lookupCheckout(database, repository.root));
  if (checkout === undefined) throw new Error(`Rerail has not recorded ${repository.root}.`);
  return { repositoryKey: checkout.repositoryKey, checkoutPath: checkout.checkoutPath };
}

/**
 * Step 6: what is on, how to try it, the link to manage rules, and the other started repos. `firstStart`: this run
 * started the repository, so the person gets the dashboard in their browser, which the daemon opens in every lane.
 */
async function summary(run: Run, repository: Repository, firstStart: boolean, agents: AgentsConnection): Promise<SetupOutcome> {
  const open: DashboardOpen = firstStart ? "open" : "link";
  const scope = dashboardScope(run, repository);
  const { packNames, ruleCount, others, notRun } = readDatabase(run, database => {
    const checkout = lookupCheckout(database, repository.root);
    return {
      // The packs the repository's configuration keeps in it run without an attachment row (`checkout-packs.ts`).
      packNames: packLabels(attachedPacks(database, scope.repositoryKey), listedPacks(packsHome(run), repository.root)),
      ruleCount: checkout === undefined ? 0 : onRuleCount(database, checkout),
      others: startedRepositoryNames(database, scope.repositoryKey),
      // Set-up keeps a pack at the version installed, so it says which rules on here those versions have that this
      // Rerail does not run. Neither these nor `ruleCount` count a rule whose options do not apply, or a conversation
      // rule while conversation rules are off.
      notRun: checkout === undefined ? [] : checkoutRulesNotRun(database, checkout),
    };
  }) ?? { packNames: [], ruleCount: 0, others: [], notRun: [] };
  const dashboard = await run.request.environment.dashboard(scope, "rules", open, "active");
  say(run.io, renderSummary({
    repoName: repository.name,
    packNames,
    ruleCount,
    notRun,
    dashboard,
    otherStartedRepos: others,
    agents,
  }, run.io.lane));
  return { status: "started", repositoryName: repository.name, ruleCount };
}

/**
 * Coding agents first, each on its own: one whose config cannot be read is left as it is and named in the summary, and
 * the others are connected. `again`: set-up ran again where it was set up, so without `--agents` it connects only the
 * agents found since an earlier run saw any, never one the person removed or left out. With no record to go by (an
 * install from before there was one) it connects none: what is found now is recorded, and the next agent installed is
 * the first new one. `--agents none` changes no coding agent's config, and records every one found as seen, as a list
 * that leaves them out does.
 */
async function connect(run: Run, repository: Repository | undefined, again = false): Promise<AgentsConnection> {
  const { environment, agents: named } = run.request;
  const found = environment.agentsFound();
  const seen = again ? environment.agentsSeen() : undefined;
  const agents = named ?? (!again ? found : seen === undefined ? [] : found.filter(id => !seen.includes(id)));
  const result = await environment.connect(agents, repository?.root, { onlyNamed: named?.length === 0 });
  // A registration written whose hook then failed is changed and failed at once: it is named only as failed.
  const failed = new Set(result.failures.map(({ agent }) => agent));
  return {
    connected: codingAgents(result.all),
    ...(again && named === undefined ? { added: codingAgents(result.changed.filter(id => !failed.has(id))) } : {}),
    failed: result.failures.map(({ agent, message, file, registered }) => ({
      agent: { id: agent, name: CODING_AGENT_NAMES[agent] },
      message,
      ...(file === undefined ? {} : { file }),
      ...(registered === undefined ? {} : { registered }),
    })),
    codexTrust: result.codexTrust,
    ompPlugin: result.ompPlugin,
    nodeHookFallback: result.nodeHookFallback,
    restartRequired: result.restartRequired,
    anyFound: found.length > 0,
    worksWith: codingAgents(HARNESSES),
  };
}

/** What starting Rerail adds to the repository. */
type StartWith =
  /** The packs set-up recommended, each at its folder. */
  | { readonly kind: "recommended"; readonly packs: readonly RulePackRecommendation[] }
  /**
   * Exactly the packs the person chose. `readRepository`: whether the repository's lint config may be read for them;
   * not when the person said Rerail may not read the repository.
   */
  | { readonly kind: "chosen"; readonly packs: readonly RulePackRecommendation[]; readonly readRepository: boolean }
  /**
   * The repository's own configuration (`.rerail/rerail.json` or `.rerail/packs.json`): each published pack it lists
   * at its folders, with the option values it sets for their rules. The repository is not read for them; its packs
   * kept in the repository need no attachment.
   */
  | { readonly kind: "configured"; readonly attachments: readonly { packId: string; folder: string }[]; readonly configs: readonly DeclaredRuleConfig[] };

const recommended = (packs: readonly RulePackRecommendation[]): StartWith => ({ kind: "recommended", packs });
const chosenPacks = (packs: readonly RulePackRecommendation[], readRepository: boolean): StartWith => ({ kind: "chosen", packs, readRepository });

/**
 * Set the repository up and start Rerail in it: every checkout without its own stop. It adds `startWith`'s packs, each
 * at its folder, and their rules take the settings the repository's lint config gives them, unless the person said
 * Rerail may not read the repository. Returns how many rule packs are added, or undefined when the repository was set
 * up already (another set-up run, the dashboard, `rerail rules add`) and so is left as it is.
 */
function turnOn(run: Run, repository: Repository, startWith: StartWith): number | undefined {
  const readRepository = startWith.kind === "recommended" || (startWith.kind === "chosen" && startWith.readRepository);
  const adding = startWith.kind === "configured" ? startWith.attachments : startWith.packs.map(({ pack, folder }) => ({ packId: pack.id, folder }));
  return withCheckout(run, repository, (database, checkout) => {
    const { repositoryKey } = checkout;
    if (checkoutStatus(database, checkout).setUp) return undefined;
    const configured = startWith.kind !== "configured" ? [] : startWith.configs.map(({ ruleId, config }): RuleSetting =>
      ({ owner: { kind: "repository", repositoryKey }, folder: "", targetKind: "rule", targetId: ruleId, on: null, mode: null, config }));
    recordSetUp(database, repositoryKey, {
      packs: adding,
      settings: readRepository ? lintConfigSettings(database, packsHome(run), repository.root, repositoryKey, adding.map(({ packId }) => packId)) : configured,
    });
    startSetUpRepository(database, checkout, run.request.repository === true);
    return new Set(attachedPacks(database, repositoryKey).map(({ packId }) => packId)).size;
  });
}

async function externalAlreadySetUp(run: Run, repository: Repository): Promise<SetupOutcome> {
  say(run.io, `Rerail was started in ${repository.name} outside this terminal.`);
  return alreadySetUp(run, repository, await connect(run, repository));
}

/** Steps 5 and 6. */
async function start(run: Run, repository: Repository, startWith: StartWith, openBrowser = true): Promise<SetupOutcome> {
  const agents = await connect(run, repository);
  if (turnOn(run, repository, startWith) === undefined) return alreadySetUp(run, repository, agents);
  // The daemon must see the settings written by turnOn, including the checkout's lint options.
  requestPreparation(packsHome(run), repository.root);
  return summary(run, repository, openBrowser, agents);
}

/** E4 with no pack: on, without reading any code, and every rule pack off. */
async function pickMyself(run: Run, repository: Repository): Promise<SetupOutcome> {
  const agents = await connect(run, repository);
  if (turnOn(run, repository, chosenPacks([], false)) === undefined) return alreadySetUp(run, repository, agents);
  return summary(run, repository, true, agents);
}

/**
 * E4: "Skip, I'll pick packs". Every pack set-up fetched, to pick from, unmatched, since Rerail may not read the
 * repository. The packs picked are installed and added for the whole repository, and its lint config is not read;
 * picking none starts Rerail with none. An answer run (`--packs`) installs what it names, `--packs none` nothing.
 */
async function pickPacksMyself(run: Run, repository: Repository): Promise<SetupOutcome> {
  const { packs, packsError } = run.request;
  if (packsError === undefined && packs !== undefined) return startPicked(run, repository, packs);
  const discovery = await discoverPacks(undefined, run.request.environment.packs, run.request.environment.progress);
  const offered = discoveryOffering(discovery);
  // Nothing to pick, and nothing went wrong: on with none. When packs could not be fetched or installed, the person
  // is told why and asked, rather than started without the packs they wanted.
  if (offered.available.length === 0 && offered.unavailable.length === 0 && packsError === undefined) return pickMyself(run, repository);
  const question = pickPacksQuestion({
    repoName: repository.name,
    repoPath: repository.root,
    available: offered.available,
    unavailable: offered.unavailable,
    withoutRules: discovery.withoutRules.map(found => found.pack.name),
    ...(run.request.setupCommand === undefined ? {} : { setupCommand: run.request.setupCommand }),
  }, run.io.lane);
  if (packsError !== undefined) say(run.io, packsError);
  // Only "None for now" when nothing could be fetched; the keys follow the choices the question shows.
  const keys = offered.available.length === 0 ? (["none"] as const) : PICK_PACKS_ANSWERS;
  for (;;) {
    const picked = await choose(run, question, keys, repository);
    if (picked.kind === "external") return externalAlreadySetUp(run, repository);
    if (picked.kind === "halted") return halted(run.io);
    if (picked.key === "none") return pickMyself(run, repository);
    const chosen = await askPacks(run, repository, offered.available);
    if (chosen.kind === "external") return externalAlreadySetUp(run, repository);
    if (chosen.kind === "halted") return halted(run.io);
    const problem = await installAnswered(run, chosen.packs);
    if (problem === undefined) return start(run, repository, chosenPacks(chosenRecommendations(run, repository, chosen.packs, false), false));
    say(run.io, problem);
  }
}

/**
 * An answer run's `--packs` for "I'll pick rule packs myself": installed and started with, each added for the whole
 * repository. When one cannot be installed, nothing is changed and the pick question is asked again, with why.
 */
async function startPicked(run: Run, repository: Repository, chosen: readonly PackVersion[]): Promise<SetupOutcome> {
  if (chosen.length === 0) return pickMyself(run, repository);
  const problem = await installAnswered(run, chosen);
  if (problem !== undefined) return pickPacksMyself(withPacksError(run, problem), repository);
  return start(run, repository, chosenPacks(chosenRecommendations(run, repository, chosen, false), false));
}

/** The run as an answer whose rule packs could not be installed: no packs, and why, so the question is asked again. */
function withPacksError(run: Run, problem: string): Run {
  const { packs: _packs, ...request } = run.request;
  return { ...run, request: { ...request, packsError: problem } };
}

/**
 * Installs the packs an answer names (`installPackVersions`), refusing first to replace an installed pack with an
 * older version: set-up only offers the newer of the two, so an older one did not come from its question, and
 * downgrading would change the rules of every repository on this computer. `rerail packs add` can.
 */
async function installAnswered(run: Run, packs: readonly PackVersion[]): Promise<string | undefined> {
  const older = packs.flatMap(pack => {
    const installed = installedPackVersion(pack.packageName, packsHome(run));
    return installed !== null && semver.valid(installed) !== null && semver.lt(pack.version, installed) ? [`${rulePackShortName(pack.packageName)}@${pack.version} is older than the installed ${installed}`] : [];
  });
  if (older.length > 0) return `${older.join("; ")}: set-up does not downgrade a pack every repository uses; rerail packs add does.`;
  return await installPackVersions(packs, run.request.environment.packs);
}

/**
 * "Not now" at the confirm question: nothing installed, connected or turned on. The start command is written for the
 * coding agents "Yes" would have connected, the ones the person types it in.
 */
function notNow(run: Run): SetupOutcome {
  say(run.io, renderNotNow(codingAgents(agentsToConnect(run)), run.io.lane));
  return { status: "not-now" };
}

/** E5: installed and connected, on in no repo here; where it is on already, if anywhere. */
async function skip(run: Run): Promise<SetupOutcome> {
  const agents = await connect(run, undefined);
  say(run.io, renderSkipped(agents, run.io.lane, startedRepositories(run.databasePath)));
  return { status: "skipped" };
}

/**
 * Set-up ran again where Rerail was set up before: say how things are, and connect the coding agents found since
 * (or those named with `--agents`) unless this run connected them (`connected`); the repository is not changed, and
 * the browser is not opened a second time.
 */
async function alreadySetUp(run: Run, repository: Repository, connected?: AgentsConnection): Promise<SetupOutcome> {
  const agents = connected ?? await connect(run, repository, true);
  if (workspaceStartState(repository.root, run.databasePath) === "started") return summary(run, repository, false, agents);
  say(run.io, renderStoppedRepo({ repoName: repository.name, agents }, run.io.lane));
  return { status: "stopped", repositoryName: repository.name, ruleCount: 0 };
}

/** A rule pack set-up offers to install and add, at the version it installs. */
interface Offer {
  readonly recommendation: RulePackRecommendation;
  /** The pack's npm package, Rerail's own or an installed third party's. */
  readonly packageName: string;
  readonly version: string;
  /** The version installed now, if any; installing another replaces it for every repository on this computer. */
  readonly installed: string | null;
}

/** What the confirm question shows: the packs it offers, every pack "Choose" lists, and where their rules come from. */
interface Offering {
  readonly offers: readonly Offer[];
  readonly available: readonly AvailablePack[];
  /** Packs set-up could not fetch or check, and why. */
  readonly unavailable: readonly string[];
  /** The names of the packs that fit but have no rules yet, so are not offered. */
  readonly withoutRules: readonly string[];
  /** The catalog the offered packs' rules come from, for the lint config's settings. */
  readonly catalog: RuleCatalog;
  /** Why no pack fits, when discovery scanned the repository and had packs to offer. */
  readonly nothingFits?: NoFitExplanation;
}

/** A pack "Choose rule packs…" lists, named as `--packs` names it: its id, or a third party's package name. */
const availablePack = (pack: RulePack, packageName: string, version: string): AvailablePack =>
  ({ id: rulePackShortName(packageName), packageName, version, name: pack.name });

/** What discovery found: the packs that fit, offered at the version fetched. */
function discoveryOffering(discovery: PackDiscovery): Offering {
  return {
    offers: discovery.recommended.flatMap(found => found.match === undefined ? [] : [{
      recommendation: { pack: found.pack, ruleCount: found.ruleCount, reason: found.match.reason, folder: found.match.folder },
      packageName: found.packageName,
      version: found.version,
      installed: found.installed,
    }]),
    available: discovery.available.map(found => ({
      ...availablePack(found.pack, found.packageName, found.version),
      ...(found.match === undefined ? {} : { reason: found.match.reason }),
    })),
    unavailable: discovery.problems,
    withoutRules: discovery.withoutRules.flatMap(found => found.match === undefined ? [] : [found.pack.name]),
    catalog: discovery.catalog,
    ...(discovery.nothingFits === undefined ? {} : { nothingFits: discovery.nothingFits }),
  };
}

/**
 * The installed packs `chosen` names, each added where its match puts it, or in the whole repository when it does not
 * fit or `readRepository` is false (the repository is then not read). `installPackVersions` has made sure each is
 * installed and loaded at that version; throws, naming them, when one is not.
 */
function chosenOffering(run: Run, repository: Repository, chosen: readonly PackVersion[], readRepository = true): Offering {
  const catalog = loadRuleCatalog(packsHome(run));
  const missing = chosen.filter(({ id, packageName, version }) => catalog.packs.get(id)?.packageName !== packageName || catalog.packs.get(id)?.version !== version);
  if (missing.length > 0) throw new Error(`These rule packs are not installed: ${missing.map(pack => `${rulePackShortName(pack.packageName)}@${pack.version}`).join(", ")}.`);
  const packs = chosen.map(({ id, packageName }) => ({ pack: catalog.packs.get(id)!, packageName }));
  const matched = new Map((readRepository ? recommendRulePacks(repository.root, packs.map(({ pack }) => pack), catalog.notRun) : []).map(found => [found.pack.id, found]));
  const offers = packs.map(({ pack, packageName }) => ({
    recommendation: matched.get(pack.id) ?? { pack, ruleCount: rulesStartingOn(pack, catalog.notRun), reason: "you chose it", folder: "" },
    packageName,
    version: pack.version!,
    installed: pack.version,
  }));
  return {
    offers,
    available: offers.map(offer => ({ ...availablePack(offer.recommendation.pack, offer.packageName, offer.version), reason: offer.recommendation.reason })),
    unavailable: [],
    withoutRules: [],
    catalog,
  };
}

const offeredVersions = (offering: Offering): PackVersion[] =>
  offering.offers.map(offer => ({ packageName: offer.packageName, id: offer.recommendation.pack.id, version: offer.version }));
const recommendationsOf = (offering: Offering): RulePackRecommendation[] => offering.offers.map(offer => offer.recommendation);
const chosenRecommendations = (run: Run, repository: Repository, chosen: readonly PackVersion[], readRepository: boolean): RulePackRecommendation[] =>
  recommendationsOf(chosenOffering(run, repository, chosen, readRepository));

/** What an answer connects: the agents `--agents` named, or every one found. */
const agentsToConnect = (run: Run): readonly Harness[] => run.request.agents ?? run.request.environment.agentsFound();

function packsInput(run: Run, repository: Repository, offering: Offering): RecommendedPacksInput {
  const connecting = agentsToConnect(run);
  return {
    repoName: repository.name,
    repoPath: repository.root,
    packs: offering.offers.map(({ recommendation: { pack, ruleCount, reason }, packageName, version, installed }) => ({
      id: rulePackShortName(packageName),
      name: pack.name,
      ruleCount,
      reason,
      packageName,
      version,
      installed,
      ...(pack.publisher === RERAIL_PUBLISHER ? {} : { thirdParty: pack.publisher }),
      ...(pack.localSource === undefined ? {} : { installedFrom: pack.localSource.kind }),
    })),
    available: offering.available,
    unavailable: offering.unavailable,
    withoutRules: offering.withoutRules,
    agentsFound: codingAgents(connecting),
    ...(run.request.agents?.length === 0 ? { connectsNone: true } : {}),
    ...(run.request.setupCommand === undefined ? {} : { setupCommand: run.request.setupCommand }),
    lintConfig: readRepositoryLintConfig(repository.root, offering.catalog, offering.offers.map(({ recommendation }) => recommendation.pack.id)),
    ...(offering.nothingFits === undefined ? {} : { nothingFits: offering.nothingFits }),
  };
}

/**
 * Steps 4 and 5: the rule packs that fit, then the confirm question until the person starts Rerail or says not now.
 * Discovery fetches every pack and matches it, installing none. Only an answer installs: an answer run installs
 * exactly the packs its `--packs` names (the versions its question showed, or those the person chose), and never
 * more; asking again after a bad answer installs nothing.
 */
async function confirm(run: Run, repository: Repository, answer: string | undefined): Promise<SetupOutcome> {
  const { agentsError, packsError, packs } = run.request;
  const errors = [agentsError, packsError].filter(error => error !== undefined);
  if (errors.length === 0 && packs !== undefined && (answer === "start" || answer === "choose")) {
    const problem = await installAnswered(run, packs);
    // The question again, with why, as for an answer's coding agents set-up does not know.
    if (problem !== undefined) return confirm(withPacksError(run, problem), repository, undefined);
    if (answer === "choose") return start(run, repository, chosenPacks(chosenRecommendations(run, repository, packs, true), true));
    return start(run, repository, recommended(recommendationsOf(chosenOffering(run, repository, packs))));
  }
  // An answer without `--packs` answers a question that offered no rule pack.
  if (errors.length === 0 && answer === "start") return start(run, repository, recommended([]));
  // A bad answer's coding agents or rule packs: the same question again, as the terminal asks again after one.
  for (const error of errors) say(run.io, error);
  const discovery = await discoverPacks(repository.root, run.request.environment.packs, run.request.environment.progress);
  if (discovery.downloadFailures !== undefined && discovery.available.length === 0) return packsNotDownloaded(run, repository, discovery.downloadFailures);
  const offering = discoveryOffering(discovery);
  return confirmLoop(run, repository, offering, recommendedPacksQuestion(packsInput(run, repository, offering), run.io.lane));
}

/**
 * Step 4 when npm gave no rule pack and none is installed to stand in: set-up cannot tell which fit, so it says why and
 * asks to try again. "None fit" would be wrong, and starting with none is not what the person asked for.
 */
async function packsNotDownloaded(run: Run, repository: Repository, reasons: readonly string[]): Promise<SetupOutcome> {
  const question = packsNotDownloadedQuestion({
    repoName: repository.name,
    repoPath: repository.root,
    reasons,
    ...(run.request.setupCommand === undefined ? {} : { setupCommand: run.request.setupCommand }),
  }, run.io.lane);
  const picked = await choose(run, question, PACKS_NOT_DOWNLOADED_ANSWERS, repository);
  if (picked.kind === "external") return externalAlreadySetUp(run, repository);
  if (picked.kind === "halted") return halted(run.io);
  if (picked.key === "not-now") return notNow(run);
  return confirm(run, repository, picked.key);
}

/**
 * The confirm question until the person answers it; each answer that installs installs first, then starts. Packs that
 * cannot be installed change nothing: the person is told why and asked again. An external start (the dashboard's Start
 * Rerail or another terminal) resolves the prompt: keeping any external set-up, or completing set-up with the offered
 * packs without opening a second browser tab.
 */
async function confirmLoop(run: Run, repository: Repository, offering: Offering, question: QuestionForm): Promise<SetupOutcome> {
  const finishExternalConfirm = async (state: ExternalStartState): Promise<SetupOutcome | undefined> => {
    if (state === "started") return externalAlreadySetUp(run, repository);
    say(run.io, `Rerail was started in ${repository.name} outside this terminal. Finishing set-up…`);
    const problem = await installAnswered(run, offeredVersions(offering));
    if (problem === undefined) return start(run, repository, recommended(recommendationsOf(offering)), false);
    say(run.io, problem);
    return undefined;
  };
  for (;;) {
    const picked = await choose(run, question, confirmPacksAnswers(offering.available), repository, true);
    if (picked.kind === "external") {
      const done = await finishExternalConfirm(picked.state);
      if (done !== undefined) return done;
      continue;
    }
    if (picked.kind === "halted") return halted(run.io);
    if (picked.key === "not-now") return notNow(run);
    if (picked.key === "choose") {
      const chosen = await askPacks(run, repository, offering.available);
      if (chosen.kind === "external") return externalAlreadySetUp(run, repository);
      if (chosen.kind === "halted") return halted(run.io);
      const problem = await installAnswered(run, chosen.packs);
      if (problem === undefined) return start(run, repository, chosenPacks(chosenRecommendations(run, repository, chosen.packs, true), true));
      say(run.io, problem);
      continue;
    }
    // "Yes" installs the packs the question offered.
    const problem = await installAnswered(run, offeredVersions(offering));
    if (problem === undefined) return start(run, repository, recommended(recommendationsOf(offering)));
    say(run.io, problem);
  }
}

/**
 * Steps 3 to 6 for one repository. `chosen`: the person named it, which is the go-ahead to read it. The home folder,
 * named or typed, is no repository: set-up says so and asks which project instead. A repository with its own `.rerail`
 * configuration is first offered that (`askToUseConfiguration`); `pastConfiguration`: the person chose to scan instead.
 */
async function setUpOneRepository(run: Run, repository: Repository, chosen: boolean, answer: string | undefined, pastConfiguration = false): Promise<SetupOutcome> {
  if (isHomeFolder(repository.root)) {
    say(run.io, HOME_FOLDER_REFUSED);
    return noRepository(run);
  }
  if (answer === "not-now") return notNow(run);
  const state = setUpState(repository.root, run.databasePath);
  if (state === "set-up") return alreadySetUp(run, repository);
  // An earlier set-up offered the dashboard's review here, so it had the go-ahead to read: never back to the read-repo question.
  const reviewOffered = state === "review-offered";
  const { agentsError, ...request } = run.request;
  if (answer === "use-config") {
    if (agentsError === undefined) return useConfiguration(run, repository, chosen);
    // A bad list of coding agents asks the configuration question again, with why, as the confirm question does.
    const configuration = repositoryConfiguration(repository.root, { home: packsHome(run) });
    if (configuration !== undefined) return askToUseConfiguration({ ...run, request }, repository, chosen, configuration, agentsError);
  }
  // The repository's own configuration is offered before set-up asks to scan it; "scan" goes on past it.
  if (answer === undefined && agentsError === undefined && !pastConfiguration) {
    const configuration = repositoryConfiguration(repository.root, { home: packsHome(run) });
    if (configuration !== undefined) return askToUseConfiguration(run, repository, chosen, configuration);
  }
  if (answer === "scan") return setUpOneRepository(run, repository, chosen, undefined, true);
  if (answer === "pick-myself") {
    if (agentsError === undefined) return pickPacksMyself(run, repository);
    // "Rerail reads no code": a bad list asks again the question that offers it, and leaves the repository unread.
    say(run.io, agentsError);
    return askToRead({ ...run, request }, repository);
  }
  if (agentsError !== undefined) return confirm(run, repository, undefined);
  if (chosen || reviewOffered || answer === "yes" || answer === "start" || answer === "choose") return confirm(run, repository, answer);
  return askToRead(run, repository);
}

/**
 * Whether an answer run's `--repo` is the person's naming of the repository, the go-ahead to read it: not the allow
 * answer's, which carries the folder the run was for, nor "scan instead", which goes on to ask before reading.
 */
const namedByAnswer = (answer: string | undefined): boolean => answer !== "allow" && answer !== "scan";

/** How the question shows a pack the configuration lists, which follows `channel` when it names no version. */
function configuredPackLine(configured: ConfiguredPack, channel: string): ConfiguredPackLine {
  const folders = configured.pack.folders === undefined ? {} : { folders: configured.pack.folders };
  if (configured.kind === "published") {
    const options = configured.pack.config === undefined ? "" : ` · ${Object.entries(configured.pack.config).map(([option, value]) => `${option} ${JSON.stringify(value)}`).join(", ")}`;
    const { packageName, version } = configured.pack;
    const label = version === undefined ? rulePackShortName(packageName) : `${rulePackShortName(packageName)}@${version}`;
    return { label, detail: `from npm${version === undefined ? `, ${channel}` : ""}${options}`, ...folders };
  }
  const rules = configured.ruleCount === undefined ? "doesn’t run" : configured.ruleCount === 1 ? "1 rule" : `${configured.ruleCount} rules`;
  const left = configured.leftOut === undefined ? "" : ` · ${configured.leftOut.length} left out`;
  return { label: configured.pack.path, detail: `${configured.id === undefined ? "" : `pack ${configured.id} · `}${rules}${left}`, ...folders };
}

/** Step 3a: the repository keeps its own configuration in `.rerail`; use it, or scan for packs to suggest? */
async function askToUseConfiguration(run: Run, repository: Repository, chosen: boolean, configuration: RepositoryConfiguration, problem?: string): Promise<SetupOutcome> {
  const problems = configurationProblems(configuration);
  if (problem !== undefined) say(run.io, problem);
  const picked = await choose(run, repoConfigQuestion({
    repoName: repository.name,
    repoPath: repository.root,
    ownRules: configuration.ownRules,
    packs: configuration.packs.map(configured => configuredPackLine(configured, configuration.channel)),
    problems,
    leftOut: configurationLeftOut(configuration),
    ...(run.request.setupCommand === undefined ? {} : { setupCommand: run.request.setupCommand }),
  }), problems.length === 0 ? REPO_CONFIG_ANSWERS : (["scan"] as const), repository);
  if (picked.kind === "external") return externalAlreadySetUp(run, repository);
  if (picked.kind === "halted") return halted(run.io);
  if (picked.key === "use-config") return useConfiguration(run, repository, chosen);
  return setUpOneRepository(run, repository, chosen, undefined, true);
}

/**
 * "Yes, use this configuration": the published packs the repository's configuration lists are installed at their
 * versions and
 * added at their folders, with the option values it sets; the packs it keeps in the repository and `.rerail/rules/`
 * run without being added. Nothing else is suggested, and the repository's code and lint config are not read. A pack
 * that cannot be installed, or an option its rules refuse, adds nothing to the repository: the question again, with
 * why. The option values are checked against the packs' rules once they are installed, so a refused one leaves the
 * packs installed in the Rerail home, and the question says so.
 */
async function useConfiguration(run: Run, repository: Repository, chosen: boolean): Promise<SetupOutcome> {
  const configuration = repositoryConfiguration(repository.root, { home: packsHome(run) });
  if (configuration === undefined) return setUpOneRepository(run, repository, chosen, undefined, true);
  if (configurationProblems(configuration).length > 0) return askToUseConfiguration(run, repository, chosen, configuration);
  const listed = configuration.packs.flatMap(configured => configured.kind === "published" ? [configured] : []);
  const published = listed.map(({ pack }) => pack);
  // A pack two files list is one install, at the one version they agree on (`treeConfiguration`); one that follows the
  // channel at the version it gives for this core, as a scan resolves it.
  const core = managedCoreVersion(packsHome(run));
  const registry = run.request.environment.resolutionRegistry ?? npmResolutionRegistry();
  const unique = [...new Map(listed.map(entry => [entry.pack.packageName, entry] as const)).values()];
  const resolved = await Promise.all(unique.map(async ({ pack, file }) =>
    pack.version === undefined ? { pack, found: await resolvePackVersion(pack, configuration.channel, core, registry, file) } : { pack, found: { version: pack.version } }));
  const unresolved = resolved.flatMap(({ found }) => "problem" in found ? [found.problem.message] : []);
  const installs = resolved.flatMap(({ pack: { packageName, id }, found }) => "version" in found ? [{ packageName, id, version: found.version }] : []);
  const problem = unresolved.length > 0 ? unresolved.join("; ") : published.length === 0 ? undefined : await installAnswered(run, installs);
  if (problem !== undefined) return askToUseConfiguration(run, repository, chosen, configuration, problem);
  const catalog = loadRuleCatalog(packsHome(run));
  let configs: DeclaredRuleConfig[];
  try {
    configs = [...new Map(listed.flatMap(({ pack, file }) => declaredPackRuleConfigs(catalog, pack, pack.id, file)).map(config => [config.ruleId, config] as const)).values()];
  } catch (error) {
    if (!(error instanceof PacksFileError)) throw error;
    return askToUseConfiguration(run, repository, chosen, configuration,
      `${sentence(error.message)} The packs it lists are installed in Rerail, but none was added to ${repository.name}.`);
  }
  const attachments = [...new Map(published.flatMap(pack => packAttachmentFolders(pack).map(folder => [`${pack.id}\0${folder}`, { packId: pack.id, folder }] as const))).values()];
  return start(run, repository, { kind: "configured", attachments, configs });
}

/** Step 3: may Rerail read the repository? Each answer goes on as `--answer` would. */
async function askToRead(run: Run, repository: Repository): Promise<SetupOutcome> {
  const picked = await choose(run, readRepoQuestion({
    repoName: repository.name,
    repoPath: repository.root,
    ...(run.request.setupCommand === undefined ? {} : { setupCommand: run.request.setupCommand }),
  }), READ_REPO_ANSWERS, repository);
  if (picked.kind === "external") return externalAlreadySetUp(run, repository);
  if (picked.kind === "halted") return halted(run.io);
  if (picked.key !== "other-folder") return setUpOneRepository(run, repository, false, picked.key);
  const other = await askFolder(run.io);
  return other === undefined ? halted(run.io) : setUpOneRepository(run, other, true, undefined);
}

/** E3: no repository where set-up ran. Choosing a folder is the go-ahead to read it. */
async function noRepository(run: Run): Promise<SetupOutcome> {
  const picked = await choose(run, noRepoQuestion(run.request.setupCommand === undefined ? {} : { setupCommand: run.request.setupCommand }, run.io.lane), NO_REPO_ANSWERS);
  if (picked.kind !== "picked") return halted(run.io);
  if (picked.key === "skip") return skip(run);
  const repository = await askFolder(run.io);
  return repository === undefined ? halted(run.io) : setUpOneRepository(run, repository, true, undefined);
}

/**
 * `--answer` must be one of the answer keys the questions print; callers check it before changing anything. With
 * `--allow-sessions`, which answers the sessions question itself, that question's own answers are refused: allow says
 * it twice, and decline says the opposite.
 */
export function checkSetupAnswer(answer: string | undefined, allowSessions = false): string | undefined {
  if (allowSessions && (SESSIONS_ANSWERS as readonly string[]).includes(answer ?? "")) {
    throw new Error(`${SETUP_FLAGS.allowSessions} already answers whether Rerail may read your sessions, so it can’t go with ${SETUP_FLAGS.answer} ${answer}. Leave out one of them.`);
  }
  if (answer === undefined || ANSWERS.includes(answer)) return answer;
  throw new Error(`Unknown answer: ${answer} (expected one of ${ANSWERS.join(", ")})`);
}

/**
 * `rerail setup` after the install: T2b once, then steps 3 to 6 for the repository named or found, or E3 and E5 without
 * one. `--allow-sessions` records the yes to T2b before anything else, so the run goes on with its own `--answer`, and
 * its `--repo` is the go-ahead to read that folder as in any run that names one.
 */
export async function runSetup(io: RepositorySetupIo, request: SetupRequest): Promise<SetupOutcome> {
  const checked = checkSetupAnswer(request.answer, request.allowSessions === true);
  if (request.allowSessions === true) await request.environment.setSessionsApproved(true);
  const databasePath = request.databasePath ?? defaultRerailDatabasePath();
  // The allow answer's `--repo` is not the person's naming of it (below).
  const steps = request.repo === undefined
    ? stepsFor(request.environment, databasePath, repositoryHere(request.cwd), false)
    : stepsFor(request.environment, databasePath, repositoryAt(request.repo), namedByAnswer(request.answer));
  const run: Run = { io, request, databasePath, steps };
  const approval = await approveSessions(run, checked, request.repo);
  if ("status" in approval) return approval;
  const { answer } = approval;
  if (answer === "skip") return skip(run);
  if (answer === "not-now") return notNow(run);
  if (request.repo !== undefined) {
    const named = repositoryAt(request.repo);
    // The allow answer's `--repo` is the folder the run was for, which `rerail start` may have found itself: set-up
    // still asks before reading it. Only a folder the person named in this run is the go-ahead.
    if (named !== undefined) return setUpOneRepository(run, named, namedByAnswer(request.answer), answer);
    say(io, renderFolderNotFound({ folder: request.repo }, io.lane));
    return noRepository(run);
  }
  const here = repositoryHere(request.cwd);
  if (here !== undefined) return setUpOneRepository(run, here, false, answer);
  // "Skip, I'll pick packs" needs a repository to start in: without one, the question is which project.
  return noRepository(run);
}

/**
 * First-time set-up of the repository at `workspace`, run by `rerail start` where its repository is not set up:
 * steps 3 to 6. Unlike `rerail setup`, the folder is the repository even outside Git.
 */
export async function runRepositorySetup(workspace: string, io: RepositorySetupIo, options: RepositorySetupOptions): Promise<RepositoryStartReport> {
  const checked = checkSetupAnswer(options.answer);
  const repository = repositoryAt(workspace);
  if (repository === undefined) throw new Error(`There is no folder at ${workspace}. Nothing was read.`);
  if (isHomeFolder(repository.root)) throw new Error(HOME_FOLDER_REFUSED);
  const databasePath = options.databasePath ?? defaultRerailDatabasePath();
  const run: Run = {
    io,
    request: { ...options, cwd: workspace },
    databasePath,
    steps: stepsFor(options.environment, databasePath, repository, false),
  };
  // Read before set-up writes anything: stopped, or started but not set up.
  const previous = workspaceStartState(repository.root, run.databasePath);
  // The allow answer carries the folder on, as one set-up still asks before reading (`runSetup`).
  const approval = await approveSessions(run, checked, repository.root);
  const outcome = "status" in approval ? approval : await setUpOneRepository(run, repository, false, approval.answer);
  return {
    previous,
    setUpRan: true,
    repositoryName: repository.name,
    ruleCount: "ruleCount" in outcome ? outcome.ruleCount : 0,
    cancelled: outcome.status === "cancelled",
    status: outcome.status,
  };
}

const rulesNoun = (count: number): string => `${count} ${count === 1 ? "rule is" : "rules are"} on`;

/**
 * Start Rerail in the checkout `workspace` is in and the checkouts inside it, or with `repository` in every
 * checkout of its repository. A repository that is not set up runs set-up's questions first, which end on the
 * dashboard's link; one set up before ends on it too, shown without opening a browser: the running daemon's, of
 * whichever package, or the active install's started for it (`running`, {@link DashboardDaemon}), and where none could
 * be had, why ({@link dashboardLines}). Both forms of `rerail start` end here, so `--json` changes only the form of the
 * answer.
 */
export async function startRerail(workspace: string, io: RepositorySetupIo, options: RepositorySetupOptions): Promise<RepositoryStartReport> {
  const databasePath = options.databasePath ?? defaultRerailDatabasePath();
  // A clone id file Rerail refuses names no clone, so starting cannot record one: its words go out before any question,
  // which would otherwise be set-up's as for a new repository, failing only once answered.
  readCloneIdOrThrow(workspace);
  // Read-only: a repository that is not set up gets no identity until the person says yes.
  if (setUpState(workspace, databasePath) !== "set-up") return runRepositorySetup(workspace, io, options);
  const wholeRepository = options.repository === true;
  const database = openRerailDatabase(databasePath);
  let previous: RepositoryStartState;
  let ruleCount: number;
  let scope: RulesDashboardScope;
  try {
    // Run by a coding agent (its `/rerail-start`), a recording no person asked for: it accepts no checkout into a
    // repository Rerail knew by what is in the folder alone, and starts nothing in one that names it so.
    const by = cliRecordedBy();
    const checkout = recordCheckout(database, workspace, by);
    refuseUnacceptedForAgent(database, checkout, by);
    previous = stateOf(checkoutStatus(database, checkout));
    setStarted(database, checkout, true, wholeRepository);
    ruleCount = onRuleCount(database, checkout);
    scope = { repositoryKey: checkout.repositoryKey, checkoutPath: checkout.checkoutPath };
  } finally {
    database.$client.close();
  }
  const name = checkoutName(workspace, wholeRepository);
  io.say(previous === "started"
    ? `● Rerail is already on in ${name}. ${rulesNoun(ruleCount)}.`
    : `● Rerail is on in ${name}. ${rulesNoun(ruleCount)}, as you left them.`);
  const link = await options.environment.dashboard(scope, "rules", "link", "running");
  for (const line of dashboardLines(link)) io.say(line);
  return { previous, setUpRan: false, repositoryName: name, ruleCount, cancelled: false, status: "started" };
}

/**
 * What `rerail start` shows for the dashboard (`link`): the link, and on the next line why no daemon serves it where none
 * could be had. Where `RERAIL_AUTOSTART` left none (`notRunning`), that line alone, saying none runs and how to start
 * one: no daemon serves the link until the person starts one, so the link would only refuse the connection.
 */
function dashboardLines(link: DashboardLink): string[] {
  if (link.notRunning !== undefined) return [`  △ ${link.notRunning}`];
  // A link shown without opening a browser carries a reason only where no daemon could be had for it.
  return link.noBrowserReason === undefined ? [`  ${link.url}`] : [`  ${link.url}`, `  △ ${link.noBrowserReason}`];
}

/**
 * `--json`: one run as one `SetupStep`, in the json lane: the agent lane's side effects and answers, the
 * person's text as `screen`, and the question it stopped at as data. A failure is a step too, so the
 * caller's stdout carries exactly one JSON object.
 */
async function collectStep(run: (io: RepositorySetupIo, onQuestion: (question: SetupQuestion) => void) => Promise<SetupOutcome["status"]>): Promise<SetupStep> {
  const said: string[] = [];
  let question: SetupQuestion | null = null;
  const io: RepositorySetupIo = { lane: "json", say: text => { said.push(text); } };
  try {
    const status = await run(io, asked => { question = asked; });
    const screen = said.join("\n");
    if (status === "waiting" && question !== null) return { step: (question as SetupQuestion).id, screen, question };
    return { step: status === "stopped" ? "stopped" : "done", screen, question: null };
  } catch (error) {
    return { step: "error", screen: [...said, error instanceof Error ? error.message : String(error)].join("\n"), question: null };
  }
}

/** `rerail setup --json`. */
export function runSetupStep(request: SetupRequest): Promise<SetupStep> {
  return collectStep(async (io, onQuestion) => (await runSetup(io, { ...request, onQuestion })).status);
}

/**
 * `rerail start --json`: the set-up's step where the repository is not set up. Otherwise `done` with what the text
 * path says, {@link startRerail}'s line and the rules dashboard's link.
 */
export function startRerailStep(workspace: string, options: RepositorySetupOptions): Promise<SetupStep> {
  return collectStep(async (io, onQuestion) => (await startRerail(workspace, io, { ...options, onQuestion })).status);
}
