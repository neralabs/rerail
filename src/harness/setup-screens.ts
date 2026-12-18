import { ADAPTER_CAPABILITIES, type CommandSigil, type RerailHost } from "../engine/adapter-contract.js";
import { commandLine, placeholderWord, textPlaceholder, type Shell } from "../engine/command-line.js";
import type { NoFitExplanation } from "../engine/catalog/rule-packs.js";
import type { SetupOption, SetupOptionInput, SetupQuestion, SetupQuestionId } from "./setup-step.js";
import { RERAIL_BRAND_FOREGROUND } from "../presentation/terminal-brand.generated.js";
import { rerailMark, type ColourDepth } from "../presentation/rerail-mark.js";

/**
 * The text of every install and set-up screen (T2–T6, C3–C6b, WR,
 * E1–E8), as pure functions of plain data.
 *
 * Three lanes. `terminal` is a person at a TTY: brand colour, dimmed hints, a
 * cursor on the first answer. `agent` is set-up run by a coding agent (no
 * TTY): plain text addressed to the coding agent, which relays each question
 * to the person, waits, and runs set-up again with the answer. `json` is the
 * agent lane for a coding agent's own UI (`--json`): plain text for the person,
 * without the relay instructions; the question goes out as data (`setup-step.ts`).
 */
export type SetupLane = "terminal" | "agent" | "json";

export interface CodingAgent {
  /** The value `--agents` takes, e.g. `claude-code`. */
  readonly id: RerailHost;
  /** The name people see, e.g. `Claude Code`. */
  readonly name: string;
}

export interface RecommendedPack {
  /** How `--packs` names the pack: its id for one of Rerail's own, else its npm package name. */
  readonly id: string;
  readonly name: string;
  readonly ruleCount: number;
  readonly reason: string;
  /** The npm package and exact version set-up installs once the person says yes. */
  readonly packageName: string;
  readonly version: string;
  /** The version installed now, if any. Every repository on this computer runs it, so installing another replaces it there too. */
  readonly installed: string | null;
  /** Who publishes it when that is not Rerail (`@acme`): a pack Rerail has not reviewed. */
  readonly thirdParty?: string;
  /** Set when the installed pack came from a folder or tarball, not npm: whatever its package.json says, unreviewed. */
  readonly installedFrom?: "folder" | "tarball";
}

/** A rule pack "Choose rule packs…" offers: every one set-up fetched, matched or not, and every one installed. */
export interface AvailablePack {
  /** How `--packs` names the pack: its id for one of Rerail's own, else its npm package name. */
  readonly id: string;
  /** The npm package set-up installs. */
  readonly packageName: string;
  readonly version: string;
  readonly name: string;
  /** Why it fits the repository; undefined for a pack that does not. */
  readonly reason?: string;
}

export interface DashboardLink {
  readonly url: string;
  readonly browserOpened: boolean;
  /** Why no browser opened, e.g. "this looks like a remote session". */
  readonly noBrowserReason?: string;
  /** Set-up did not try to open a browser (an earlier run did, or a coding agent runs it): the link alone, with no E6 line. */
  readonly linkOnly?: boolean;
  /**
   * No daemon serves `url`: `RERAIL_AUTOSTART` kept Rerail from starting one, or from replacing the one that runs. The
   * line a session's start says then, which `rerail start` shows in place of the link and its reason.
   */
  readonly notRunning?: string;
}

/**
 * How a coding agent runs set-up again to answer a question: the words before an answer's own (the launcher, `setup`
 * and what the run carries), unquoted, and the shell the agent runs them in, which they are quoted for.
 */
export interface SetupCommand {
  readonly words: readonly string[];
  readonly shell: Shell;
}

/** The set-up command an answer runs when the run names none: `rerail setup` in a POSIX shell. */
const SETUP_COMMAND: SetupCommand = { words: ["rerail", "setup"], shell: "posix" };

/**
 * The flags the agent lane's answer commands use; set-up's argument parser reads the same ones. `relay` picks the
 * agent lane even when a coding agent runs commands in a terminal: `/rerail-start` and every answer pass it.
 * `powershell` says the coding agent runs them in PowerShell (Codex and Cursor on Windows), so they are written for it.
 * `allowSessions` is set-up in a script: it agrees to session reading as `--answer allow` does without using up the
 * run's `--answer`, and no answer command carries it, since the run that has it records the agreement for good.
 */
export const SETUP_FLAGS = {
  answer: "--answer", repo: "--repo", agents: "--agents", packs: "--packs", relay: "--relay", powershell: "--powershell", allowSessions: "--allow-sessions",
} as const;

/** Answer keys in the order each question numbers its answers (answer 1 is index 0). */
export const READ_REPO_ANSWERS = ["yes", "other-folder", "pick-myself"] as const;
/** The repository's own `.rerail` configuration: use it as it is, or scan the repository to suggest packs. */
export const REPO_CONFIG_ANSWERS = ["use-config", "scan"] as const;
export const CONFIRM_PACKS_ANSWERS = ["start", "choose", "not-now"] as const;
export const NO_REPO_ANSWERS = ["folder", "skip"] as const;
/** "Skip, I’ll pick packs": pick some of every pack set-up fetched, or start with none. */
export const PICK_PACKS_ANSWERS = ["choose", "none"] as const;
/** `--packs none`: the answer that starts Rerail with no rule pack. */
export const NO_PACKS = "none";
/** `--agents none`: set-up connects no coding agent and changes no coding agent's config. */
export const NO_AGENTS = "none";
export const SESSIONS_ANSWERS = ["allow", "decline"] as const;
export type ReadRepoAnswer = (typeof READ_REPO_ANSWERS)[number];
export type RepoConfigAnswer = (typeof REPO_CONFIG_ANSWERS)[number];
export type ConfirmPacksAnswer = (typeof CONFIRM_PACKS_ANSWERS)[number];
export type NoRepoAnswer = (typeof NO_REPO_ANSWERS)[number];
export type SessionsAnswer = (typeof SESSIONS_ANSWERS)[number];

// ── Styling ─────────────────────────────────────────────────────────────────

interface Style {
  brand(text: string): string;
  dim(text: string): string;
  bold(text: string): string;
  red(text: string): string;
  yellow(text: string): string;
}

const ESC = "\u001b[";
const TERMINAL_STYLE: Style = {
  brand: text => `${RERAIL_BRAND_FOREGROUND}${text}${ESC}39m`,
  dim: text => `${ESC}2m${text}${ESC}22m`,
  bold: text => `${ESC}1m${text}${ESC}22m`,
  red: text => `${ESC}31m${text}${ESC}39m`,
  yellow: text => `${ESC}33m${text}${ESC}39m`,
};
const plain = (text: string): string => text;
const PLAIN_STYLE: Style = { brand: plain, dim: plain, bold: plain, red: plain, yellow: plain };

const styleFor = (lane: SetupLane): Style => (lane === "terminal" ? TERMINAL_STYLE : PLAIN_STYLE);

/** Repo names, reasons and paths come from disk; never let them carry escape sequences. */
export const clean = (value: string): string => value.replace(/[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/gu, "");

const MASCOT_HAPPY = ">^ᴥ^<";
const COMMAND_WIDTH = 17;
const MODE_WIDTH = 8;
const MODE_TEXT_WIDTH = 37;
const TABLE_RULES_WIDTH = 7;
const TABLE_MIN_PACK_WIDTH = 16;
const SUMMARY_LABEL_WIDTH = 10;
const TIPS_DIVIDER = "── Good to know ─────────────────────────────────────────────";

const lines = (rows: readonly string[]): string => `${rows.join("\n")}\n`;
const withHint = (text: string, hint: string | undefined, style: Style): string =>
  hint === undefined ? text : `${text}  ${style.dim(hint)}`;
const bullet = (text: string, style: Style): string => `${style.brand("●")} ${text}`;

function plural(count: number, noun: string): string {
  return `${count} ${count === 1 ? noun : `${noun}s`}`;
}

/** "Claude Code", "Claude Code and Cursor", "Claude Code, Cursor and Codex". */
export function andList(names: readonly string[]): string {
  if (names.length <= 1) return names[0] ?? "";
  return `${names.slice(0, -1).join(", ")} and ${names.at(-1)}`;
}

/** How wide the summary's note about rules not run is wrapped, as its other lines are written. */
const SUMMARY_NOTE_WIDTH = 72;

/** An installed pack with rules this Rerail does not run (`RuleCatalog.notRun`), and how many. */
export interface PackNotRun {
  readonly name: string;
  readonly version: string | null;
  readonly ruleCount: number;
}

/**
 * Which installed packs have rules this Rerail does not run, and what runs them again; undefined when every rule runs.
 * Said after an update and at set-up, which both keep a pack at the version installed.
 */
export function notRunLine(packs: readonly PackNotRun[]): string | undefined {
  if (packs.length === 0) return undefined;
  const total = packs.reduce((sum, pack) => sum + pack.ruleCount, 0);
  const which = andList(packs.map(pack => `${clean(pack.name)}${pack.version === null ? "" : ` ${clean(pack.version)}`} (${pack.ruleCount})`));
  const [they, them] = total === 1 ? ["it tests", "it"] : ["they test", "them"];
  const next = packs.length === 1 ? "The pack's next version" : "Each pack's next version";
  return `This Rerail does not run ${plural(total, "rule")} of ${which}: ${they} a token parsed files now leave out. ${next} runs ${them} again; rerail packs list names ${them}.`;
}

function agentNames(agents: readonly CodingAgent[]): string[] {
  return agents.map(agent => clean(agent.name));
}

// ── Questions ───────────────────────────────────────────────────────────────

/** What an answer asks the person for, plus what the agent lane writes in its place. */
interface ChoiceInput extends SetupOptionInput {
  readonly placeholder: string;
  /** The person types it as they like (a folder name), so it may hold a quote; a pack name never does. */
  readonly freeText?: true;
}

interface Choice {
  /** The answer key `--answer` takes for it; also what `--json` reports. */
  readonly answer: string;
  readonly label: string;
  readonly hint?: string;
  /** The arguments after `setup` that give this answer. */
  readonly args: readonly string[];
  /** A value the person names first (a folder, coding agent ids), appended as `[flag, value]`. */
  readonly input?: ChoiceInput;
  /** Agent lane: the sentence around the command, when the command alone does not say enough. */
  readonly agentText?: (command: string) => string;
}

/** One question, in the parts every lane needs: the lines around the question, the question, and its answers. */
export interface QuestionForm {
  readonly id: SetupQuestionId;
  readonly lead: readonly string[];
  readonly prompt: string;
  readonly trail: readonly string[];
  readonly choices: readonly Choice[];
  /** Overrides `rerail setup` in the agent lane's answer commands. */
  readonly setupCommand?: SetupCommand;
}

const AGENT_QUESTION_INTRO = "Rerail set-up is waiting for the person’s answer. Ask them this, as written, and wait for their reply:";
const AGENT_QUESTION_OUTRO = "Do not choose for them. When they answer, run set-up again with their answer:";

/**
 * What the coding agent runs for one answer: the set-up command and the answer's arguments as one line for the agent's
 * shell, then the value it names, where the agent writes it.
 */
function agentCommand(form: QuestionForm, choice: Choice): string {
  const { words, shell } = form.setupCommand ?? SETUP_COMMAND;
  const line = commandLine(shell, [...words, ...choice.args]);
  const command = choice.input === undefined ? line : `${line} ${choice.input.flag} ${inputPlaceholder(shell, choice.input)}`;
  return choice.agentText === undefined ? command : choice.agentText(command);
}

/** Where the agent writes the person's value in `shell`; for text they type as they like, what to do to a quote in it. */
function inputPlaceholder(shell: Shell, { placeholder, freeText }: ChoiceInput): string {
  return freeText === true ? textPlaceholder(shell, placeholder) : placeholderWord(shell, placeholder);
}

/** Where a question sits in the set-up's main flow, shown before it in the terminal: "Step 2 of 3". */
export interface QuestionStep {
  readonly index: number;
  readonly total: number;
}

/**
 * Terminal: the step, the body, then the answers with a cursor on the first.
 * Agent: the body and answers as text to relay, then one command per answer.
 * Json: the body without the question line, which `setupQuestion` carries with the answers.
 */
export function renderQuestion(form: QuestionForm, lane: SetupLane, step?: QuestionStep): string {
  // The blank line the other lanes put between the lead and the question stays between the lead and the trail.
  if (lane === "json") return lines([...form.lead, ...(form.lead.length === 0 || form.trail.length === 0 ? [] : [""]), ...form.trail]);
  if (lane === "terminal") return `${renderQuestionHead(form, step)}${lines(choiceRows(form.choices, TERMINAL_STYLE, 0))}`;
  const style = styleFor(lane);
  return lines([
    AGENT_QUESTION_INTRO,
    "",
    ...questionBody(form, style, form.prompt),
    "",
    ...form.choices.map((choice, index) => answerText(form.choices, choice, index, style)),
    "",
    AGENT_QUESTION_OUTRO,
    ...form.choices.map((choice, index) => `${index + 1}. ${agentCommand(form, choice)}`),
  ]);
}

/** The lines above a question's answers: what leads up to it, the question, and what follows it. */
function questionBody(form: QuestionForm, style: Style, prompt: string): string[] {
  return [...form.lead, ...(form.lead.length === 0 ? [] : [""]), style.bold(prompt), ...form.trail];
}

/** What a menu shows of one answer: its label, and a hint after it. */
export type MenuChoice = Pick<Choice, "label" | "hint">;

/** One answer, numbered; its hint lines up in one column, past the longest answer. */
function answerText(choices: readonly MenuChoice[], choice: MenuChoice, index: number, style: Style): string {
  const width = Math.max(...choices.map((other, otherIndex) => `${otherIndex + 1}. ${other.label}`.length)) + 4;
  const text = `${index + 1}. ${choice.label}`;
  return choice.hint === undefined ? text : `${text.padEnd(width)}${style.dim(choice.hint)}`;
}

/** Terminal: the answers, with the cursor on `highlight`. */
function choiceRows(choices: readonly MenuChoice[], style: Style, highlight: number): string[] {
  return choices.map((choice, index) => `${index === highlight ? style.brand("❯") : " "} ${answerText(choices, choice, index, style)}`);
}

/**
 * Terminal: the step and the body, ending on the blank line the answers follow. A blank line first, so each question
 * stands apart from what the answer before it printed.
 */
export function renderQuestionHead(form: QuestionForm, step?: QuestionStep): string {
  const prompt = step === undefined ? form.prompt : `Step ${step.index} of ${step.total} · ${form.prompt}`;
  return lines(["", ...questionBody(form, TERMINAL_STYLE, prompt), ""]);
}

/**
 * Terminal, where the arrow keys move the cursor: the answers with the cursor on `highlight`, a blank line, and the
 * line to answer on, without a line break after it. The menu draws it again in place each time the cursor moves.
 */
export function renderMenu(form: QuestionForm, highlight: number): string {
  return renderChoiceMenu(form.choices, highlight);
}

/** The keys under a menu. */
const MENU_KEYS = "↑↓ to move, Enter to choose, or type a number:";

/** {@link MENU_KEYS} for a question that may be left unanswered: Ctrl-C there changes nothing. */
export const MENU_KEYS_WITH_CANCEL = "↑↓ to move, Enter to choose, Ctrl-C to cancel, or type a number:";

/** {@link renderMenu} for the answers of a question asked outside set-up, as the uninstall's is, over `keys`. */
export function renderChoiceMenu(choices: readonly MenuChoice[], highlight: number, keys: string = MENU_KEYS): string {
  return [...choiceRows(choices, TERMINAL_STYLE, highlight), "", `${TERMINAL_STYLE.dim(keys)} `].join("\n");
}

/** {@link renderQuestionHead} for a question asked outside set-up: a blank line, the question, the lines under it, a blank line. */
export function renderPromptHead(prompt: string, trail: readonly string[]): string {
  return lines(["", TERMINAL_STYLE.bold(prompt), ...trail, ""]);
}

/** The question as `--json` reports it. `baseArgs` start every answer's arguments: `setup`, `--port`, `--json`. */
export function setupQuestion(form: QuestionForm, baseArgs: readonly string[]): SetupQuestion {
  return {
    id: form.id,
    prompt: form.prompt,
    options: form.choices.map((choice): SetupOption => ({
      answer: choice.answer,
      label: choice.label,
      detail: choice.hint ?? null,
      next: { args: [...baseArgs, ...choice.args] },
      input: choice.input === undefined ? null : { flag: choice.input.flag, prompt: choice.input.prompt, hint: choice.input.hint },
    })),
  };
}

const FOLDER_PLACEHOLDER = "<the folder they name>";
const folderInput = (example: string): ChoiceInput => ({
  flag: SETUP_FLAGS.repo, prompt: "Which folder?", hint: `for example ${example}`, placeholder: FOLDER_PLACEHOLDER, freeText: true,
});

// ── T1 · Banner ────────────────────────────────────────────────────────────

export interface BannerInput {
  readonly version: string;
  /** What the terminal can draw (`colourDepth`); `none` keeps the letters plain. */
  readonly depth: ColourDepth;
}

/** T1: the footer's `R E R A I L` mark, in its colours, heading a set-up run in a terminal. Other lanes have none. */
export function renderBanner(input: BannerInput, lane: SetupLane): string {
  if (lane !== "terminal") return "";
  const style = input.depth === "none" ? PLAIN_STYLE : TERMINAL_STYLE;
  return lines(["", `  ${rerailMark(input.depth)}   ${style.dim(`set-up · ${clean(input.version)}`)}`, ""]);
}

// ── T2 · Installed ─────────────────────────────────────────────────────────

/**
 * Where Rerail is on already, for a run that turned it on nowhere: the repo when it is one, how many when more; undefined
 * when it is on nowhere.
 */
function onAlready(startedRepos: readonly string[]): string | undefined {
  if (startedRepos.length === 0) return undefined;
  return `on in ${startedRepos.length === 1 ? clean(startedRepos[0]!) : plural(startedRepos.length, "repo")}`;
}

/**
 * T2's finished line (terminal), under the banner that names the version; the line C3 opens with (agent, json).
 * `startedRepos`: the repos Rerail is on in already, as an install over an earlier version run outside them finds
 * them; with none, the first run's words; undefined where they could not be read, so the line claims neither. No
 * default: a default would turn that undefined into none, the claim it must not make.
 */
export function renderInstalled(lane: SetupLane, startedRepos: readonly string[] | undefined): string {
  const on = startedRepos === undefined ? undefined : onAlready(startedRepos);
  if (lane !== "terminal") {
    if (startedRepos === undefined) return lines(["Rerail is installed."]);
    return lines([on === undefined ? "Rerail is installed. Nothing is on yet, and your code is untouched." : `Rerail is installed. It is already ${on}.`]);
  }
  const style = styleFor(lane);
  const clause = startedRepos === undefined ? "" : ` ${style.dim(on === undefined ? "· nothing is on yet, your code is untouched" : `· already ${on}`)}`;
  return lines([`${style.brand(MASCOT_HAPPY)}  Rerail installed${clause}`]);
}

// ── T2 · On PATH ───────────────────────────────────────────────────────────

export interface OnPathInput {
  /** The launcher's directory, `~/.rerail/bin`. */
  readonly binDir: string;
  /** The startup files (or the Windows user Path) set-up added it to; empty when it could not. */
  readonly locations: readonly string[];
  /** Why set-up could not add it, when it could not. */
  readonly failure?: string;
  /** The person's home, shown as `~`. */
  readonly home: string;
}

/** The line after T2 when set-up put the launcher on PATH, or could not. */
export function renderOnPath(input: OnPathInput, lane: SetupLane): string {
  const style = styleFor(lane);
  const home = input.home.replace(/[\\/]+$/u, "");
  const tilde = (path: string): string =>
    clean(home !== "" && path.startsWith(home) && /^[\\/]/u.test(path.slice(home.length)) ? `~${path.slice(home.length)}` : path);
  const binDir = tilde(input.binDir);
  if (input.failure !== undefined) {
    return lines([`${style.yellow("△")} Couldn’t add ${binDir} to PATH (${clean(input.failure)}). Add it yourself to run rerail from a terminal.`]);
  }
  const where = input.locations.map(tilde).join(" and ");
  if (lane !== "terminal") return lines([`Added ${binDir} to PATH in ${where}. Open a new terminal to run rerail.`]);
  return lines([bullet("You can run `rerail` from any new terminal", style)]);
}

// ── T2b · May Rerail read sessions ─────────────────────────────────────────

export interface SessionsInput {
  /** What every answer carries on, so the run picks up where it was: `--repo <folder>` when one was named. */
  readonly carriedArgs: readonly string[];
  readonly setupCommand?: SetupCommand;
  /**
   * Internal testing: the hosts of the remotes this computer sends Rerail's data to (`rerail remote`), so the screen
   * never says nothing is sent when something is; null when the remote configuration could not be read.
   */
  readonly remoteHosts?: readonly string[] | null;
  /**
   * A coding agent relays set-up (`--relay`, or the json lane), so the person reads the question in a coding agent
   * session: it asks about sessions like that one, rather than as if sessions were somewhere else. Not "this session":
   * most coding agents load Rerail's hooks only in sessions started after set-up.
   */
  readonly inSession?: boolean;
}

/** What the sessions question says about where sessions go: nowhere, or each remote by its host, and how to stop. */
function sessionsDestination(remoteHosts: readonly string[] | null | undefined): string[] {
  if (remoteHosts === null) return ["  ! Rerail could not read its remote settings; run rerail remote list to see what it sends where."];
  if (remoteHosts === undefined || remoteHosts.length === 0) return ["  ✓ Stays on this computer. Nothing is sent anywhere."];
  const where = remoteHosts.join(", ");
  return [
    `  ! Sent to ${remoteHosts.length === 1 ? "the remote" : "the remotes"} set up on this computer: ${where}.`,
    "    Stop it with rerail remote remove <name> (rerail remote list names them).",
  ];
}

/** T2b: asked once on this computer, before set-up connects anything, so the person agrees to what Rerail reads. */
export function sessionsQuestion(input: SessionsInput): QuestionForm {
  return {
    id: "sessions",
    lead: [],
    prompt: input.inSession === true
      ? "OK for Rerail to read coding agent sessions like this one?"
      : "OK for Rerail to read your coding agent sessions?",
    trail: [
      "Rerail checks your coding agent’s work, not you. It reads what you ask",
      "the agent, what the agent does, and the files it edits.",
      "",
      ...sessionsDestination(input.remoteHosts),
      "  ✓ You’re asked once, for every repo you start Rerail in.",
      "  ✓ Stop Rerail in a repo anytime: run rerail stop in its folder.",
    ],
    choices: [
      { answer: "allow", label: "Yes, that’s OK", args: [SETUP_FLAGS.answer, "allow", ...input.carriedArgs] },
      { answer: "decline", label: "Not now, cancel set-up", hint: "nothing is connected or started", args: [SETUP_FLAGS.answer, "decline"] },
    ],
    ...(input.setupCommand === undefined ? {} : { setupCommand: input.setupCommand }),
  };
}

/**
 * After "No": nothing new is connected or started. Set-up installed Rerail and put `rerail` on PATH before asking (the
 * coding agent's answers run that launcher), so the screen says it stays, off, and how to remove it. Coding agents
 * connected before stay connected until removed.
 */
export function renderSessionsDeclined(lane: SetupLane): string {
  const style = styleFor(lane);
  return lines([
    ...(lane === "terminal" ? [""] : []),
    bullet("Set-up stopped. Nothing new was connected or started.", style),
    `  ${style.dim("Rerail needs your sessions to check rules. Run set-up again whenever you want to allow it.")}`,
    `  ${style.dim("Rerail stays installed, and off; rerail install --remove takes it off this computer.")}`,
  ]);
}

// ── T3 / C3 · Ask before reading ───────────────────────────────────────────

export interface ReadRepoInput {
  readonly repoName: string;
  readonly repoPath: string;
  /** Overrides `rerail setup` in the agent lane's answer commands. */
  readonly setupCommand?: SetupCommand;
}

/** T3 / C3: Rerail names the repo, says what scanning it does, and asks before reading it. */
export function readRepoQuestion(input: ReadRepoInput): QuestionForm {
  const repo = clean(input.repoName);
  const repoFlag = [SETUP_FLAGS.repo, clean(input.repoPath)];
  return {
    id: "read-repo",
    lead: [],
    prompt: `Find rule packs for ${repo}?`,
    trail: [
      "Rule packs are best practices, mostly the same ones linters use",
      "(ESLint, Ruff, Clippy…).",
      "",
      "How they differ from your linter: your linter checks code after it’s",
      "written. Rerail checks while your coding agent writes it, so the agent",
      "fixes problems in the same turn, before review or CI.",
      "",
      "  ✓ Your linter and CI stay as they are. Rerail doesn’t change them.",
      "  ✓ Scanning looks at file types and dependencies to suggest packs, not at",
      "    how your code is written. Your code stays on this computer.",
      "  ✓ It also reads the ESLint, oxlint or Ruff config at the repo’s root:",
      "    rules that config turns off start off in Rerail too.",
      "  ✓ Nothing is installed or turned on until you say yes.",
      "",
      "Tip: Rerail can enforce your linter rules as your agent writes. We",
      "recommend turning those rules off in your linter to avoid duplicate checks.",
    ],
    choices: [
      { answer: "yes", label: `Yes, scan ${repo}`, args: [SETUP_FLAGS.answer, "yes", ...repoFlag] },
      { answer: "other-folder", label: "Scan a different repo…", hint: "e.g. ~/code/landing-page", args: [], input: folderInput("~/code/landing-page") },
      { answer: "pick-myself", label: "Skip, I’ll pick packs", hint: "Rerail won’t scan", args: [SETUP_FLAGS.answer, "pick-myself", ...repoFlag] },
    ],
    ...(input.setupCommand === undefined ? {} : { setupCommand: input.setupCommand }),
  };
}

export function renderReadRepoQuestion(input: ReadRepoInput, lane: SetupLane): string {
  return renderQuestion(readRepoQuestion(input), lane);
}

// ── T3a · The repository's own configuration ───────────────────────────────

/** One pack the repository's configuration in `.rerail` lists, as the question shows it. */
export interface ConfiguredPackLine {
  /** `complexity@0.1.9`, or the folder for a pack kept in the repository. */
  readonly label: string;
  /** Where it comes from and what it holds: `from npm`, `8 rules`. */
  readonly detail: string;
  /** The folders it judges; absent for the whole repository. */
  readonly folders?: readonly string[];
}

export interface RepoConfigInput {
  readonly repoName: string;
  readonly repoPath: string;
  /** The rule documents in `.rerail/rules/`. */
  readonly ownRules: number;
  readonly packs: readonly ConfiguredPackLine[];
  /** Why the configuration cannot be used as it is; "use it" is then not offered. */
  readonly problems: readonly string[];
  /** The rules of its packs this Rerail leaves out, each with why and what fixes it; the packs run without them. */
  readonly leftOut?: readonly string[];
  /** Overrides `rerail setup` in the agent lane's answer commands. */
  readonly setupCommand?: SetupCommand;
}

const ruleCountText = (count: number): string => count === 1 ? "1 rule" : `${count} rules`;

/** The configuration's rows: its own rules, then each listed pack, with where it applies. */
function configurationRows(input: RepoConfigInput): string[] {
  const rows = [
    ...(input.ownRules === 0 ? [] : [{ label: ".rerail/rules", detail: `${ruleCountText(input.ownRules)} of the repo’s own` }]),
    ...input.packs.map(pack => ({ label: clean(pack.label), detail: `${clean(pack.detail)}${pack.folders === undefined ? "" : ` · in ${pack.folders.map(clean).join(", ")}`}` })),
  ];
  const width = Math.max(0, ...rows.map(row => row.label.length)) + 2;
  return rows.map(row => `    ${row.label.padEnd(width)}${row.detail}`);
}

/**
 * T3a, before set-up asks to scan the repository: the repository keeps its own Rerail configuration in `.rerail`, so
 * set-up offers to use it, and only it, or to scan for packs to suggest as it does elsewhere.
 */
export function repoConfigQuestion(input: RepoConfigInput): QuestionForm {
  const repo = clean(input.repoName);
  const repoFlag = [SETUP_FLAGS.repo, clean(input.repoPath)];
  const usable = input.problems.length === 0;
  return {
    id: "repo-config",
    lead: [],
    prompt: `${repo} has its own Rerail configuration. Use it?`,
    trail: [
      "  Found in .rerail:",
      ...configurationRows(input),
      "",
      ...(input.leftOut === undefined || input.leftOut.length === 0
        ? []
        : ["  This Rerail leaves these rules out, and runs the rest:", ...input.leftOut.map(line => `    ${clean(line)}`), ""]),
      ...(usable
        ? [
          "  Using it runs these rules and packs only. Rerail suggests no others and",
          "  doesn’t read your code to choose them. The packs from npm are installed",
          "  at the versions listed.",
        ]
        : [
          "  It can’t be used as it is:",
          ...input.problems.map(problem => `    ${clean(problem)}`),
          "  Fix it in .rerail and run set-up again, or scan to suggest packs.",
        ]),
    ],
    choices: [
      ...(usable ? [{ answer: "use-config", label: "Yes, use this configuration", args: [SETUP_FLAGS.answer, "use-config", ...repoFlag] }] : []),
      { answer: "scan", label: "Scan instead to suggest packs", hint: "Rerail asks before it reads", args: [SETUP_FLAGS.answer, "scan", ...repoFlag] },
    ],
    ...(input.setupCommand === undefined ? {} : { setupCommand: input.setupCommand }),
  };
}

// ── T4 / C4 · Recommended rule packs and the confirm question ──────────────

/** What set-up takes from the repository's own lint config: `repository-lint-config.ts`'s result. */
export interface LintConfigInput {
  /** Rules that start on or off, or with option values (`config`), in a folder or everywhere (`""`), and the config entry that says so. */
  readonly settings: readonly LintConfigInputSetting[];
  /** Files not read, options not mapped, conflicts. */
  readonly notes: readonly string[];
}

/** One rule setting set-up takes from the lint config. */
export interface LintConfigInputSetting {
  readonly ruleId: string;
  readonly folder: string;
  /** `null`: as the pack has it (the setting carries options only). */
  readonly on: boolean | null;
  readonly config: Readonly<Record<string, unknown>> | null;
  /** Whether the config names the rule; not: a linter's defaults or a preset decide, and the screen counts it. */
  readonly explicit: boolean;
  readonly because: string;
}

export interface RecommendedPacksInput {
  readonly repoName: string;
  readonly repoPath: string;
  readonly packs: readonly RecommendedPack[];
  /** Every rule pack "Choose rule packs…" offers, the recommended ones first. */
  readonly available: readonly AvailablePack[];
  /** Rule packs set-up could not fetch or check, and why. */
  readonly unavailable?: readonly string[];
  /** The names of the rule packs that would fit but have no rules yet, so are not offered. */
  readonly withoutRules?: readonly string[];
  /** The coding agents "Yes" connects. */
  readonly agentsFound: readonly CodingAgent[];
  /** `--agents none`: "Yes" connects no coding agent, whichever are found. */
  readonly connectsNone?: boolean;
  readonly setupCommand?: SetupCommand;
  /** The rule settings starting Rerail takes from the repository's lint config; nothing shown when empty. */
  readonly lintConfig?: LintConfigInput;
  /** Why no rule pack fits, when set-up scanned the repository and had packs to offer. */
  readonly nothingFits?: NoFitExplanation;
}

/** At most this many lines say which rule packs set-up could not fetch; the rest are counted. */
const MAX_UNAVAILABLE_LINES = 4;

/** At most this many lint config lines; the rest are counted. */
const MAX_LINT_CONFIG_LINES = 8;

/** One setting the config names, as a row: how the rule starts, where, with which options, and why. */
function explicitRow(setting: LintConfigInputSetting, style: Style): string {
  const options = Object.entries(setting.config ?? {}).map(([name, value]) => `${name} = ${JSON.stringify(value)}`).join(", ");
  const change = [
    `starts${setting.on === null ? "" : setting.on ? " on" : " off"}`,
    ...(setting.folder === "" ? [] : [`in ${clean(setting.folder)}/`]),
    ...(options === "" ? [] : [`with ${options}`]),
  ].join(" ");
  return `    ${clean(setting.ruleId)} ${change}  ${style.dim(clean(setting.because))}`;
}

/**
 * The settings a linter's defaults or a preset decide, one row per state and reason with how many rules it covers:
 * there can be hundreds, and one reason (`not turned on in eslint.config.js`) covers them all.
 */
function implicitRows(settings: readonly LintConfigInputSetting[], style: Style): string[] {
  const groups = Map.groupBy(settings, setting => `${String(setting.on)}\0${setting.because}`);
  return [...groups.values()].map(group => {
    const [{ on, because }] = group as [LintConfigInputSetting];
    const state = on ? "on" : "off";
    const count = group.length === 1 ? `1 rule starts ${state}` : `${group.length} rules start ${state}`;

    return `    ${count}  ${style.dim(clean(because))}`;
  });
}

/** Which rules start on, off or configured from the repository's lint config, and what was not read. */
function lintConfigLines(input: RecommendedPacksInput, style: Style): string[] {
  const settings = input.lintConfig?.settings ?? [];
  const notes = input.lintConfig?.notes ?? [];
  if (settings.length === 0 && notes.length === 0) return [];
  // A setting for the whole repository the config does not name and that carries no options is counted, not listed.
  const counted = (setting: LintConfigInputSetting): boolean => setting.explicit === false && setting.config === null && setting.folder === "";
  // What was not read comes first: it can explain every setting after it (a config not statically readable starts
  // every rule it ports off), then the counts, which say the most per row; the rows are capped.
  const rows = [
    ...notes.map(note => `    ${style.dim(clean(note))}`),
    ...implicitRows(settings.filter(counted), style),
    ...settings.filter(setting => !counted(setting)).map(setting => explicitRow(setting, style)),
  ];
  const shown = rows.length > MAX_LINT_CONFIG_LINES ? rows.slice(0, MAX_LINT_CONFIG_LINES - 1) : rows;
  const more = rows.length - shown.length;
  return [
    "  From your lint config (read as data, never run):",
    ...shown,
    ...(more === 0 ? [] : [`    …and ${more} more.`]),
  ];
}

/** A pack's row name: its name, with its publisher when a third party's and where it came from when not npm. */
function packRowName(pack: RecommendedPack): string {
  const notes = [
    ...(pack.thirdParty === undefined ? [] : [`by ${clean(pack.thirdParty)}`]),
    ...(pack.installedFrom === undefined ? [] : [`from a ${pack.installedFrom}`]),
  ];
  return notes.length === 0 ? clean(pack.name) : `${clean(pack.name)} (${notes.join(", ")})`;
}

/** The packs that fit, one row each; a third party's pack is named with its publisher, and one from a folder says so. */
function packTable(packs: readonly RecommendedPack[], style: Style): string[] {
  const names = packs.map(packRowName);
  const nameWidth = Math.max(TABLE_MIN_PACK_WIDTH, ...names.map(name => name.length + 2));
  const header = style.dim(`  ${"Rule pack".padEnd(nameWidth)}${"Rules".padEnd(TABLE_RULES_WIDTH)}Why suggested`);
  const rows = packs.map(
    (pack, index) => `  ${(names[index] ?? "").padEnd(nameWidth)}${String(pack.ruleCount).padEnd(TABLE_RULES_WIDTH)}${clean(pack.reason)}`,
  );
  return [header, ...rows];
}

/**
 * The packs "Yes" would add that Rerail has not reviewed, a third party's or one installed from a folder or tarball:
 * their rules run as they are set, so their steer text reaches the coding agent, and the person sees that before saying
 * yes.
 */
function unreviewedLines(packs: readonly RecommendedPack[], style: Style): string[] {
  return packs.flatMap(pack => {
    const what = pack.installedFrom !== undefined ? `was installed from a ${pack.installedFrom}, not from npm`
      : pack.thirdParty !== undefined ? `is by ${clean(pack.thirdParty)}, not Rerail`
      : undefined;
    if (what === undefined) return [];
    return [`  ${style.yellow("△")} ${clean(pack.packageName)} ${what}. Rerail has not reviewed it: its rules run as they are set, and their steer text reaches the coding agent.`];
  });
}

/**
 * The packs "Yes" would install over another version: every repository on this computer runs the installed one, so
 * the person sees that before saying yes.
 */
function replaceLines(packs: readonly RecommendedPack[], style: Style): string[] {
  return packs.flatMap(pack => pack.installed === null || pack.installed === pack.version
    ? []
    : [`  ${style.yellow("△")} ${clean(pack.packageName)}@${clean(pack.version)} replaces ${clean(pack.installed)}, which every repo on this computer uses.`]);
}

function unavailableLines(unavailable: readonly string[] | undefined, style: Style): string[] {
  if (unavailable === undefined || unavailable.length === 0) return [];
  const shown = unavailable.length > MAX_UNAVAILABLE_LINES ? unavailable.slice(0, MAX_UNAVAILABLE_LINES - 1) : unavailable;
  const more = unavailable.length - shown.length;
  return [
    "  Rule packs set-up could not use:",
    ...shown.map(problem => `    ${style.dim(clean(problem))}`),
    ...(more === 0 ? [] : [`    …and ${more} more.`]),
  ];
}

/**
 * The packs published before any of their rules is ready: never offered, since adding one would run nothing, but
 * named, so a person who expects one (React in a React repo) is not left wondering where it went.
 */
function withoutRulesLines(names: readonly string[] | undefined, wouldFit: boolean): string[] {
  if (names === undefined || names.length === 0) return [];
  const one = names.length === 1;
  const has = one ? "has" : "have";
  return [`  ${andList(names.map(clean))} ${wouldFit ? `would be suggested, but ${has}` : has} no rules yet, so set-up does not offer ${one ? "it" : "them"}.`];
}

// Why no rule pack fits: labelled rows, each wrapped under its label.
const NO_FIT_LABEL_WIDTH = 16;
/** The text after a label wraps here, so a row fits an 80-column terminal. */
const NO_FIT_TEXT_WIDTH = 60;
const MAX_NEAR_MISSES = 2;
const MAX_EXCLUDED_GLOBS = 3;
const MAX_LOOKS_FOR_FILES = 3;
const MAX_LOOKS_FOR_DEPENDENCIES = 2;
const PACK_NAME_GAP = 2;
/** The pack name column is no wider than this, so one long name does not squeeze every pack's text. */
const MAX_PACK_NAME_WIDTH = 24;

/** `words` joined by spaces into rows of at most `width` characters; a longer word has a row of its own. */
function wrapWords(words: readonly string[], width: number): string[] {
  const rows: string[] = [];
  for (const word of words) {
    const last = rows.at(-1);
    if (last !== undefined && last.length + 1 + word.length <= width) rows[rows.length - 1] = `${last} ${word}`;
    else rows.push(word);
  }
  return rows;
}

/** `items`, each but the last followed by `mark`, as words for `wrapWords`. */
const marked = (items: readonly string[], mark: string): string[] => items.map((item, index) => (index < items.length - 1 ? `${item}${mark}` : item));

/** `label`, dim, then `rows`, each later one indented under the first. */
function labelled(label: string, rows: readonly string[], style: Style): string[] {
  return rows.map((row, index) => `  ${index === 0 ? style.dim(label.padEnd(NO_FIT_LABEL_WIDTH)) : " ".repeat(NO_FIT_LABEL_WIDTH)}${row}`);
}

/** `items` past `max` counted as one more item: `+2 more`. */
function capped(items: readonly string[], max: number, more: (count: number) => string): string[] {
  return items.length <= max ? [...items] : [...items.slice(0, max), more(items.length - max)];
}

/** The files the scan read, counted by ending; files without one are counted only when no file has one. */
function endingRows(explanation: NoFitExplanation): string[] {
  const endings = explanation.endings.map(({ ending, fileCount }) => `${clean(ending)} ${fileCount}`);
  if (endings.length > 0) return wrapWords(marked(endings, " ·"), NO_FIT_TEXT_WIDTH);
  return [explanation.fileCount === 0 ? "no files" : `${plural(explanation.fileCount, "file")}, none with an ending`];
}

/** How the scan read the repository, when that bounds what it found: Git's listing, or a walk that stopped early. */
function howScannedRows(explanation: NoFitExplanation): string[] {
  if (explanation.git) return ["from Git’s list of files, which leaves out what Git ignores"];
  return explanation.stoppedEarly ? [`the scan stopped early, after ${explanation.fileCount.toLocaleString("en-US")} files`] : [];
}

/** The folders the scan skipped that the repository has, with the files Git lists in each. */
function notScannedRows(explanation: NoFitExplanation): string[] {
  const folders = explanation.notScanned.map(({ folder, fileCount }) => `${clean(folder)}/${fileCount === undefined ? "" : ` (${fileCount})`}`);
  return wrapWords(marked(folders, ","), NO_FIT_TEXT_WIDTH);
}

function nearMissRows(explanation: NoFitExplanation): string[] {
  return explanation.nearMisses.slice(0, MAX_NEAR_MISSES).flatMap(({ name, fileCount, excludedBy }) => {
    const globs = capped(excludedBy.map(({ glob, fileCount: count }) => `${clean(glob)} (${count})`), MAX_EXCLUDED_GLOBS, count => `+${count} more`);
    const sentence = `${clean(name)} excludes the ${plural(fileCount, "file")} it looks for:`;
    return wrapWords([...sentence.split(" "), ...marked(globs, ",")], NO_FIT_TEXT_WIDTH);
  });
}

/** A pack's file globs, then its dependencies, each list capped, as words for `wrapWords`. */
function looksForWords(pack: NoFitExplanation["packs"][number]): string[] {
  const more = (count: number): string => `+${count} more`;
  const files = capped(pack.files.map(clean), MAX_LOOKS_FOR_FILES, more);
  const dependencies = marked(capped(pack.dependencies.map(clean), MAX_LOOKS_FOR_DEPENDENCIES, more), ",");
  if (dependencies.length === 0) return marked(files, ",");
  // The label stays with the first name, so a wrap never leaves it alone at the end of a row.
  dependencies[0] = `${pack.dependencies.length === 1 ? "dependency:" : "dependencies:"} ${dependencies[0]}`;
  return [...files.map(file => `${file},`), ...dependencies];
}

/** What a pack looks for, on one line, as `rerail packs recommend` prints it after the pack. */
export const looksForText = (pack: NoFitExplanation["packs"][number]): string => looksForWords(pack).join(" ");

/** Each pack, then what it looks for, wrapped in a column after the names; a name too long for it has its own row. */
function looksForRows(explanation: NoFitExplanation): string[] {
  const nameWidth = Math.min(MAX_PACK_NAME_WIDTH, Math.max(0, ...explanation.packs.map(pack => clean(pack.name).length))) + PACK_NAME_GAP;
  return explanation.packs.flatMap(pack => {
    const name = clean(pack.name);
    const rows = wrapWords(looksForWords(pack), NO_FIT_TEXT_WIDTH - nameWidth);
    if (name.length + PACK_NAME_GAP > nameWidth) return [name, ...rows.map(row => `${" ".repeat(nameWidth)}${row}`)];
    return rows.map((row, index) => `${(index === 0 ? name : "").padEnd(nameWidth)}${row}`);
  });
}

/** What the scan found and left out, and the packs that came closest. */
function scanRows(explanation: NoFitExplanation, style: Style): string[] {
  const notScanned = notScannedRows(explanation);
  const nearMisses = nearMissRows(explanation);
  return [
    ...labelled("Found", [...endingRows(explanation), ...howScannedRows(explanation)], style),
    ...(notScanned.length === 0 ? [] : labelled("Not scanned", notScanned, style)),
    ...(nearMisses.length === 0 ? [] : labelled("Closest", nearMisses, style)),
  ];
}

/** Why no rule pack fits: the scan's rows, then what each pack looks for. */
function noFitRows(explanation: NoFitExplanation, style: Style): string[] {
  return [...scanRows(explanation, style), ...labelled("Packs look for", looksForRows(explanation), style)];
}

/** What the scan found and left out, as `rerail packs recommend` prints it; each pack's line says what it looks for. */
export function noFitScanLines(explanation: NoFitExplanation): string[] {
  return scanRows(explanation, PLAIN_STYLE);
}

/** The packs that fit, as a table, or why none does. */
function fitLines(input: RecommendedPacksInput, style: Style): string[] {
  if (input.packs.length > 0) return ["", ...packTable(input.packs, style)];
  return input.nothingFits === undefined ? [] : ["", ...noFitRows(input.nothingFits, style)];
}

function recommendationLines(input: RecommendedPacksInput, lane: SetupLane): string[] {
  const style = styleFor(lane);
  const repo = clean(input.repoName);
  const count = input.packs.length;
  const scanned = count === 0
    ? `Scanned ${repo}. No rule pack matches what it’s built with.`
    : `Scanned ${repo}. ${count === 1 ? "1 rule pack" : `${count} rule packs`} suggested for what it’s built with:`;
  const connecting = input.connectsNone === true
    ? [`  Will connect to: no coding agent (${SETUP_FLAGS.agents} ${NO_AGENTS})`]
    : input.agentsFound.length === 0
    ? ["  Will connect to: no coding agents found"]
    : [`  Will connect to: ${agentNames(input.agentsFound).join(", ")}`, `  Adds ${sigilIn(input.agentsFound)}rerail commands and a status line to each. Connecting is free.`, "  The commands load Rerail’s skills: instructions your agent follows to write rules and to work out what went wrong."];
  return [
    lane === "terminal" ? bullet(scanned, style) : scanned,
    ...fitLines(input, style),
    ...replaceLines(input.packs, style),
    ...unreviewedLines(input.packs, style),
    ...withoutRulesLines(input.withoutRules, true),
    ...lintConfigLines(input, style),
    ...unavailableLines(input.unavailable, style),
    "",
    ...connecting,
  ];
}

/** `typescript@0.1.1,complexity@0.1.1`: what an answer installs, carried as `--packs`. */
const packList = (packs: readonly { readonly id: string; readonly version: string }[]): string =>
  packs.map(pack => `${clean(pack.id)}@${clean(pack.version)}`).join(",");

/**
 * The confirm question's answers, in its order: no "Choose rule packs…" when set-up has no pack to choose from, since
 * nothing could be typed there and the person could not get back.
 */
export function confirmPacksAnswers(available: readonly unknown[]): readonly ConfirmPacksAnswer[] {
  return available.length === 0 ? CONFIRM_PACKS_ANSWERS.filter(answer => answer !== "choose") : CONFIRM_PACKS_ANSWERS;
}

function startQuestion(input: RecommendedPacksInput): string {
  const repo = clean(input.repoName);
  const count = input.packs.length;
  if (count === 0) return `Start Rerail in ${repo} with no rule packs on?`;
  return `Start Rerail in ${repo} with ${count === 1 ? "this rule pack" : `these ${count} rule packs`}?`;
}

/** T4 / C4: the rule packs that fit, each with its rule count and reason, then the confirm question. */
export function recommendedPacksQuestion(input: RecommendedPacksInput, lane: SetupLane): QuestionForm {
  const repoFlag = [SETUP_FLAGS.repo, clean(input.repoPath)];
  // "Yes" carries the exact versions shown, so a later run installs what the person saw.
  const packsFlag = input.packs.length === 0 ? [] : [SETUP_FLAGS.packs, packList(input.packs)];
  const available = packList(input.available);
  return {
    id: "confirm-packs",
    lead: recommendationLines(input, lane),
    prompt: startQuestion(input),
    trail: [
      "When your coding agent breaks a rule, Rerail tells it, and the agent fixes",
      "its own work. Rerail never edits your code itself.",
    ],
    choices: ([
      { answer: "start", label: "Yes, start Rerail", args: [SETUP_FLAGS.answer, "start", ...repoFlag, ...packsFlag] },
      {
        answer: "choose",
        label: "Change rule packs…",
        hint: "here or in the dashboard",
        args: [SETUP_FLAGS.answer, "choose", ...repoFlag],
        input: { flag: SETUP_FLAGS.packs, prompt: "Which rule packs should Rerail install?", hint: `comma-separated, from: ${available}`, placeholder: "<packs>" },
        agentText: command => `To choose the rule packs: ${command}, with comma-separated packs from: ${available}.`,
      },
      { answer: "not-now", label: "Not now", hint: "nothing is turned on", args: [SETUP_FLAGS.answer, "not-now"] },
    ] satisfies Choice[]).filter(choice => confirmPacksAnswers(input.available).includes(choice.answer as ConfirmPacksAnswer)),
    ...(input.setupCommand === undefined ? {} : { setupCommand: input.setupCommand }),
  };
}

export function renderRecommendedPacks(input: RecommendedPacksInput, lane: SetupLane): string {
  return renderQuestion(recommendedPacksQuestion(input, lane), lane);
}

export interface PacksNotDownloadedInput {
  readonly repoName: string;
  readonly repoPath: string;
  /** Why npm gave no rule pack, each distinct reason once. */
  readonly reasons: readonly string[];
  readonly setupCommand?: SetupCommand;
}

/** The not-downloaded question's answers, in its order: "yes" scans again, as at the read-repo question. */
export const PACKS_NOT_DOWNLOADED_ANSWERS = ["yes", "not-now"] as const;

/**
 * T4 when npm gave no rule pack at all: set-up cannot tell which fit, so it says why and offers to try again, rather
 * than report that none fit and offer to start with none.
 */
export function packsNotDownloadedQuestion(input: PacksNotDownloadedInput, lane: SetupLane): QuestionForm {
  const style = styleFor(lane);
  const repo = clean(input.repoName);
  const headline = `Couldn’t download Rerail’s rule packs, so set-up can’t suggest rule packs for ${repo}.`;
  const shown = input.reasons.length > MAX_UNAVAILABLE_LINES ? input.reasons.slice(0, MAX_UNAVAILABLE_LINES - 1) : input.reasons;
  const more = input.reasons.length - shown.length;
  return {
    id: "confirm-packs",
    lead: [
      lane === "terminal" ? bullet(headline, style) : headline,
      ...shown.map(reason => `  ${style.dim(clean(reason))}`),
      ...(more === 0 ? [] : [`  …and ${more} more.`]),
    ],
    prompt: "Try downloading them again?",
    trail: [],
    choices: [
      { answer: "yes", label: "Yes, try again", args: [SETUP_FLAGS.answer, "yes", SETUP_FLAGS.repo, clean(input.repoPath)] },
      { answer: "not-now", label: "Not now", hint: "nothing is turned on", args: [SETUP_FLAGS.answer, "not-now"] },
    ],
    ...(input.setupCommand === undefined ? {} : { setupCommand: input.setupCommand }),
  };
}

// ── T5 · Not now ───────────────────────────────────────────────────────────

/**
 * After "Not now": no rule pack installed, nothing connected or turned on. Set-up may have installed Rerail itself.
 * `agents`: the coding agents the person would type the start command in.
 */
export function renderNotNow(agents: readonly CodingAgent[], lane: SetupLane): string {
  const style = styleFor(lane);
  const start = lane === "terminal" ? "rerail start" : commandIn(agents, "rerail-start");
  return lines([
    ...(lane === "terminal" ? [""] : []),
    bullet("Set-up stopped. No rule packs were installed and nothing was turned on.", style),
    `  ${style.dim(`Start Rerail in this repo whenever you’re ready with ${start}.`)}`,
    ...(lane === "terminal" ? [] : otherFormLines(agents, "rerail-start").map(line => `  ${line}`)),
  ]);
}

// ── T6 / C6 / E6 · Summary ─────────────────────────────────────────────────

/** A coding agent set-up could not connect; its config was left as it was, unless `registered`. */
export interface AgentProblem {
  readonly agent: CodingAgent;
  /** Why: the parser's reason when `file` is set. */
  readonly message: string;
  /** The agent's config file, when that is not plain JSON. */
  readonly file?: string;
  /** Rerail's hooks are written in the agent's config, but the one set-up ran failed. */
  readonly registered?: true;
}

/** What connecting the coding agents left, which the summary's commands and notes follow. */
export interface AgentsConnection {
  /** Every coding agent Rerail is connected to now. Each types Rerail's commands with its own sigil (`commandSigil`). */
  readonly connected: readonly CodingAgent[];
  /** Connected by set-up run again where it was set up: the coding agents found since. */
  readonly added?: readonly CodingAgent[];
  readonly failed?: readonly AgentProblem[];
  /** Codex's hooks were written: Codex runs them only once the person trusts them with `/hooks`. */
  readonly codexTrust?: boolean;
  /** OMP also loads its own plugin install of Rerail (`omp plugin install`), so two copies run until the person removes it. */
  readonly ompPlugin?: boolean;
  /** cmd.exe ran no command at set-up, so Claude Code's hooks start with `node` from its PATH. */
  readonly nodeHookFallback?: boolean;
  /** At least one coding agent's hooks or commands were written or updated: open sessions need a new session / reload. */
  readonly restartRequired?: boolean;
  /** Whether any coding agent was found on this computer. */
  readonly anyFound: boolean;
  /** Every coding agent Rerail works with, named when none is connected. */
  readonly worksWith: readonly CodingAgent[];
}

export interface SummaryInput {
  readonly repoName: string;
  /** The rule packs now on, by name. Never the rules themselves. */
  readonly packNames: readonly string[];
  /** The rules on that run: those this Rerail does not run (`notRun`) are left out. */
  readonly ruleCount: number;
  /** The packs added with rules on here that this Rerail does not run, and how many: `ruleCount` leaves those out. */
  readonly notRun?: readonly PackNotRun[];
  readonly dashboard: DashboardLink;
  /** Other repos where Rerail is already started; empty on a first set-up. */
  readonly otherStartedRepos?: readonly string[];
  readonly agents: AgentsConnection;
}

const sigilOf = (agent: CodingAgent): CommandSigil => ADAPTER_CAPABILITIES[agent.id].commandSigil;

/** The sigil a screen writes Rerail's commands with: the one every coding agent in `agents` shares, else `/`. */
function sigilIn(agents: readonly CodingAgent[]): CommandSigil {
  const shared = new Set(agents.map(sigilOf));
  return shared.size === 1 ? [...shared][0]! : "/";
}

/** How a screen writes Rerail's command `name` for the coding agents connected. */
function commandIn(agents: readonly CodingAgent[], name: string): string {
  return `${sigilIn(agents)}${name}`;
}

/** With coding agents that type commands differently (Codex and another), the line for those `commandIn` does not fit. */
function otherFormLines(agents: readonly CodingAgent[], name: string): string[] {
  const shown = sigilIn(agents);
  const others = agents.filter(agent => sigilOf(agent) !== shown);
  return others.length === 0 ? [] : [`In ${andList(agentNames(others))}, type ${sigilOf(others[0]!)}${name}.`];
}

/** The coding agents connected by this run, and each one that could not be, with the file and what to do. */
function connectionNotes(agents: AgentsConnection, style: Style): string[] {
  const added = agents.added ?? [];
  return [
    ...(added.length === 0 ? [] : [`  Now also connected: ${andList(agentNames(added))}.`]),
    ...(agents.failed ?? []).flatMap(({ agent, message, file, registered }) => {
      const name = clean(agent.name);
      const retry = `then run rerail setup again to connect ${name}.`;
      const config = registered === true ? "Rerail’s hooks are written, but they fail." : "Rerail left its config as it is.";
      return file === undefined
        ? [`  ${style.yellow("△")} Couldn’t connect ${name}: ${clean(message)}`, `    ${config} Fix that, ${retry}`]
        : [
          `  ${style.yellow("△")} Couldn’t connect ${name}: ${clean(file)} is not plain JSON`,
          `    (${clean(message)}). Rerail left the file as it is.`,
          `    Take out its comments and trailing commas, ${retry}`,
        ];
    }),
  ];
}

/**
 * Codex runs no hook the person has not trusted: once its hooks are written, how to trust them. The Codex app asks
 * nothing in the chat (its Settings > Hooks page only lists them as needing review), so the app's path comes first.
 */
function codexTrustRows(agents: AgentsConnection): string[] {
  return agents.codexTrust === true
    ? summaryRow("Codex", ["Trust Rerail’s hooks once, or Codex runs none of them:", "in the Codex app, Settings > Hooks; in the Codex CLI, /hooks."])
    : [];
}

/** OMP loads its plugin install of Rerail beside the one set-up connected: how to remove it. */
function ompPluginRows(agents: AgentsConnection): string[] {
  return agents.ompPlugin === true
    ? summaryRow("OMP", ["OMP also loads Rerail from its plugin install, so two copies run.", "Run omp plugin uninstall @neralabs/rerail, then restart OMP."])
    : [];
}

/** cmd.exe ran no command at set-up, so Claude Code's hooks start with node: what that costs, and how to try again. */
function nodeHookRows(agents: AgentsConnection): string[] {
  return agents.nodeHookFallback === true
    ? summaryRow("Claude", [
      "cmd.exe could not run a test command, so Rerail’s hooks start",
      "with node. Where Claude Code’s PATH finds another Node first,",
      "each hook event starts a second Node.",
      "Run rerail install --refresh to try cmd.exe again.",
    ])
    : [];
}

/** Coding agents load hooks and commands at session start (Cursor also caches commands per window), so say so once written. */
function restartRows(agents: AgentsConnection): string[] {
  if (agents.restartRequired !== true || agents.connected.length === 0) return [];
  const hasCursor = agents.connected.some(agent => agent.id === "cursor");
  return summaryRow("Restart", hasCursor
    ? ["Open a new agent session (in Cursor, reload the window or restart Cursor)", "so newly installed hooks and commands appear."]
    : ["Open a new agent session so newly installed hooks and commands appear."]);
}

/** What the person does in a coding agent after set-up connected it: trust Codex's hooks, restart/reload, and the like. */
function agentStepRows(agents: AgentsConnection): string[] {
  return [...codexTrustRows(agents), ...ompPluginRows(agents), ...nodeHookRows(agents), ...restartRows(agents)];
}

/**
 * In place of the rows that need a coding agent, when none is connected and none failed to connect (the failure says
 * what to do): none is connected, which ones Rerail works with, and how to connect one.
 */
function noAgentRows(agents: AgentsConnection): string[] {
  if (agents.connected.length > 0 || (agents.failed ?? []).length > 0) return [];
  if (agents.anyFound) {
    const ids = agents.worksWith.map(agent => clean(agent.id)).join(", ");
    return summaryRow("Agents", ["Rerail is connected to no coding agent.", `Connect one with rerail install --agents <id> (${ids}).`]);
  }
  return summaryRow("Agents", ["No coding agent found on this computer.", `Rerail works with ${andList(agentNames(agents.worksWith))}.`, "Install one, then run rerail setup again to connect it."]);
}

/** A summary row: its label, then its lines, each after the first under the one before. */
function summaryRow(label: string, rows: readonly string[]): string[] {
  return rows.map((row, index) => `  ${(index === 0 ? label : "").padEnd(SUMMARY_LABEL_WIDTH)}${row}`);
}

/** The dashboard link, and whether a browser opened it. E6: the link is always shown, with one line when none opened. */
function manageRows(link: DashboardLink, style: Style): string[] {
  const url = clean(link.url);
  if (link.browserOpened) return [url, style.dim("Opening in your browser.")];
  if (link.linkOnly === true) return [url];
  // The reason (a remote session, BROWSER=none) means nothing to the person, so the line leaves it out. The plain link
  // connects no browser the daemon does not remember; `rerail manage` at a terminal opens it, or prints a link that does.
  return [url, `${style.yellow("△")} Couldn’t open your browser. Run rerail manage in a terminal to open it.`];
}

function otherReposLine(repo: string, others: readonly string[], start: string): string {
  const where = others.length === 0 ? `Rerail is only on in ${repo}.` : `Rerail is also on in ${andList(others.map(clean))}.`;
  return `  ${where} To add another repo, ${start} there.`;
}

function summaryLines(input: SummaryInput, style: Style): string[] {
  const repo = clean(input.repoName);
  const packCount = input.packNames.length;
  const { agents } = input;
  const connected = agents.connected;
  // No rule pack fit the repository: say so plainly; the dashboard link is where to add one.
  const packsOn = packCount === 0 ? "no rule packs on yet" : `${plural(packCount, "rule pack")}, ${plural(input.ruleCount, "rule")}`;
  const tryIt = connected.length === 0 ? [] : summaryRow("Try it", [
    `Open a new agent session and type ${commandIn(connected, "rerail-show-me")}`,
    "to watch Rerail catch and fix a broken rule.",
    ...otherFormLines(connected, "rerail-show-me"),
  ]);
  const notRun = notRunLine(input.notRun ?? []);
  return [
    bullet(`Rerail is on in ${repo} · ${packsOn}`, style),
    ...(notRun === undefined ? [] : wrapWords(notRun.split(" "), SUMMARY_NOTE_WIDTH).map(row => `  ${row}`)),
    ...connectionNotes(agents, style),
    "",
    ...agentStepRows(agents),
    ...noAgentRows(agents),
    ...tryIt,
    ...summaryRow("Manage", manageRows(input.dashboard, style)),
    "",
    // Without a coding agent there is no session to type a command in: the terminal's command instead.
    otherReposLine(repo, input.otherStartedRepos ?? [], connected.length === 0 ? "run rerail start" : `type ${commandIn(connected, "rerail-start")}`),
    ...(connected.length === 0 ? [] : [`  Type ${commandIn(connected, "rerail")} in any new session for help and every command.`]),
    "",
  ];
}

const AGENT_SUMMARY_INTRO = "Rerail set-up is done. Show the person this summary, as written:";
const AGENT_TIPS_INTRO = "Only if they ask for tips, tell them this, as written:";

/**
 * T6 / C6. Everything needed sits at or above the link. Terminal: the tips
 * follow below a divider, dimmed. Agent: one line offers the tips (C6b), and
 * the tips follow for the coding agent to use only if the person asks.
 * Json: as the terminal shows it, in plain text, for the person to read.
 */
export function renderSummary(input: SummaryInput, lane: SetupLane): string {
  const style = styleFor(lane);
  const summary = summaryLines(input, style);
  const tips = renderTips(lane, input.agents.connected);
  // In the terminal a blank line first, so the summary stands apart from the answer before it.
  if (lane === "terminal") return lines(["", ...summary]) + tips;
  if (lane === "json") return lines(summary) + tips;
  return lines([AGENT_SUMMARY_INTRO, "", ...summary, "  Want a few tips for your first session? Just ask.", "", AGENT_TIPS_INTRO, ""]) + tips;
}

// ── C6b · Tips ─────────────────────────────────────────────────────────────

/** The tips, with Rerail's commands as the coding agents connected type them (`commandIn`). */
function tipLines(agents: readonly CodingAgent[]): string[] {
  return [
    "  When a rule is broken, Rerail can:",
    `    ${"Steer".padEnd(MODE_WIDTH)}${"tell your agent, so it fixes it".padEnd(MODE_TEXT_WIDTH)}most rules start here`,
    `    ${"Log".padEnd(MODE_WIDTH)}only record it, for you to review`,
    "  Change a rule’s mode in the dashboard.",
    "",
    `  ${commandIn(agents, "rerail-create").padEnd(COMMAND_WIDTH)}write or change a rule, or get suggestions`,
    `  ${commandIn(agents, "rerail-stop").padEnd(COMMAND_WIDTH)}stop Rerail in this repo`,
    ...otherFormLines(agents, "rerail-create").map(line => `  ${line}`),
  ];
}

/** C6b (agent, on request) and the tips below T6's divider (terminal dimmed, json plain). */
export function renderTips(lane: SetupLane, agents: readonly CodingAgent[] = []): string {
  const style = styleFor(lane);
  if (lane === "agent") return lines(["A few things for your first session.", ...tipLines(agents)]);
  return lines([`  ${TIPS_DIVIDER}`, ...tipLines(agents)].map(style.dim));
}

// ── E1 · The coding agent can't install ────────────────────────────────────

export interface CannotInstallInput {
  /** The line to run in a terminal, e.g. `npx rerail`. */
  readonly installCommand: string;
  /** What blocked the install. */
  readonly reason?: string;
}

const DEFAULT_BLOCKED_REASON = "this session can’t write outside the project folder";

/** E1: the install was blocked before changing anything; hand the person the line to run in a terminal. */
export function renderCannotInstall(input: CannotInstallInput, lane: SetupLane): string {
  const style = styleFor(lane);
  const blocked = [
    `${style.red("✕")} Blocked: ${clean(input.reason ?? DEFAULT_BLOCKED_REASON)}.`,
    "  Rerail installs into your home folder, so it stopped before changing anything.",
  ];
  const command = clean(input.installCommand);
  if (lane === "terminal") return lines([...blocked, `  Run ${command} again from a terminal that can write to your home folder.`]);
  return lines([
    ...blocked,
    "",
    "Tell the person this, as written:",
    "",
    "I couldn’t install Rerail from here. This session is sandboxed, and nothing was changed.",
    "  Run this in your own terminal instead. It takes a few minutes:",
    command,
  ]);
}

// ── E2 · Node is too old ───────────────────────────────────────────────────

export interface NodeTooOldInput {
  readonly found: string;
  readonly requiredMajor: number;
  /** The command that upgrades Node the way it was installed here (`brew upgrade node`); undefined when that is unclear. */
  readonly upgradeCommand?: string;
}

/** E2: stop before changing anything, name both versions, and say how to fix it. */
export function renderNodeTooOld(input: NodeTooOldInput, lane: SetupLane): string {
  const style = styleFor(lane);
  return lines([
    `${style.red("✕")} Rerail needs Node ${input.requiredMajor} or newer. You have Node ${clean(input.found)}.`,
    "  Nothing was changed on this machine.",
    input.upgradeCommand === undefined
      ? `  Install Node ${input.requiredMajor} or newer from https://nodejs.org or your package manager.`
      : `  Upgrade Node:  ${clean(input.upgradeCommand)}`,
    "  Then run the same command again.",
  ]);
}

// ── E7 · This computer can't run Rerail ────────────────────────────────────

/** Why Rerail's engine has no build for this computer. */
export type UnsupportedPlatform =
  | { readonly kind: "musl" }
  | { readonly kind: "glibc"; readonly found: string }
  | { readonly kind: "system"; readonly platform: string; readonly arch: string };

export interface UnsupportedPlatformInput {
  readonly problem: UnsupportedPlatform;
  /** The oldest glibc the Linux engines load on. */
  readonly minGlibc: string;
}

/** E7: stop before installing an engine that cannot load here; say what runs Rerail and what to do. */
export function renderUnsupportedPlatform(input: UnsupportedPlatformInput, lane: SetupLane): string {
  const style = styleFor(lane);
  const { problem, minGlibc } = input;
  const reason = problem.kind === "musl"
    ? "this Linux uses musl (Alpine, for example), and Rerail needs glibc"
    : problem.kind === "glibc"
      ? `this Linux has glibc ${clean(problem.found)}, and Rerail needs glibc ${minGlibc} or newer`
      : `Rerail has no engine for ${clean(problem.platform)} on ${clean(problem.arch)}`;
  const fix = problem.kind === "system"
    ? "  Run it on one of those."
    : `  Use a Linux with glibc ${minGlibc} or newer (\`ldd --version\` shows yours), such as a newer release or container image.`;
  return lines([
    `${style.red("✕")} Rerail can’t run on this computer: ${reason}.`,
    "  Nothing was changed on this machine.",
    `  Rerail runs on macOS and Windows, and on Linux with glibc ${minGlibc} or newer, each on arm64 or x64.`,
    fix,
    "  Then run the same command again.",
  ]);
}

// ── E8 · Git is missing ────────────────────────────────────────────────────

export interface GitMissingInput {
  /** Every place set-up looked for Git. */
  readonly looked: readonly string[];
  /** The command that installs Git here, e.g. `sudo apt-get install git`; undefined when set-up can't tell. */
  readonly installCommand?: string;
}

/** E8: Rerail reads every repository through Git; stop before installing and say how to get it. */
export function renderGitMissing(input: GitMissingInput, lane: SetupLane): string {
  const style = styleFor(lane);
  return lines([
    `${style.red("✕")} Rerail needs Git, and found none where it looks:`,
    ...input.looked.map(path => `    ${clean(path)}`),
    "  Nothing was changed on this machine.",
    input.installCommand === undefined
      ? "  Install Git with your package manager, or from https://git-scm.com."
      : `  Install Git:  ${clean(input.installCommand)}`,
    "  Then run the same command again.",
  ]);
}

// ── T2w · Inside WSL, on a Windows drive ───────────────────────────────────

export interface WslNoteInput {
  /** The folder set-up runs for, under `/mnt/<drive>/`. */
  readonly folder: string;
}

/** T2w: set-up runs inside WSL for a repo on the Windows drive; a note, set-up goes on. */
export function renderWslNote(input: WslNoteInput, lane: SetupLane): string {
  const style = styleFor(lane);
  return lines([
    `${style.yellow("△")} This is WSL, and ${clean(input.folder)} is on the Windows drive.`,
    "  Rerail and your coding agent have to be installed on the same side: both in WSL, or both on Windows.",
    "  Repos on the Windows drive are slow from WSL; a clone in the Linux file system (under ~) is faster.",
  ]);
}

// ── E3 · No Git repository here ────────────────────────────────────────────

export interface NoRepoInput {
  readonly setupCommand?: SetupCommand;
}

/** E3: no Git repository where set-up ran; ask which project to start with. Choosing a folder is the go-ahead to read it. */
export function noRepoQuestion(input: NoRepoInput, lane: SetupLane): QuestionForm {
  const style = styleFor(lane);
  return {
    id: "no-repo",
    lead: [`${style.yellow("△")} No Git repository here.  ${style.dim("Rerail needs one project to read.")}`],
    prompt: "Which project do you want to start with?",
    trail: ["Rerail reads it on this computer only, to suggest rule packs."],
    choices: [
      { answer: "folder", label: "Type the folder…", hint: "for example “~/code/acme-web”", args: [], input: folderInput("~/code/acme-web") },
      { answer: "skip", label: "Skip for now", hint: "start Rerail later, in a session", args: [SETUP_FLAGS.answer, "skip"] },
    ],
    ...(input.setupCommand === undefined ? {} : { setupCommand: input.setupCommand }),
  };
}

export function renderNoRepoQuestion(input: NoRepoInput, lane: SetupLane): string {
  return renderQuestion(noRepoQuestion(input, lane), lane);
}

// ── E4 · "Skip, I'll pick packs" ──────────────────────────────────────────

export interface PickPacksInput {
  readonly repoName: string;
  readonly repoPath: string;
  /** Every rule pack set-up fetched, those that fit first when it read the repository. */
  readonly available: readonly AvailablePack[];
  /** Packs set-up could not fetch or check, and why. */
  readonly unavailable: readonly string[];
  /** The names of the rule packs that have no rules yet, so are not offered. */
  readonly withoutRules?: readonly string[];
  /** Overrides `rerail setup` in the agent lane's answer commands. */
  readonly setupCommand?: SetupCommand;
}

/**
 * E4, before it starts: every rule pack set-up fetched, to pick from. The repository is not read, so a pack picked
 * here is added for the whole repository; "None for now" starts Rerail with none, as E4 did before packs were fetched.
 * With nothing fetched, the question says why and offers only "None for now".
 */
export function pickPacksQuestion(input: PickPacksInput, lane: SetupLane): QuestionForm {
  const style = styleFor(lane);
  const repoFlag = [SETUP_FLAGS.repo, clean(input.repoPath)];
  const available = packList(input.available);
  const none = { answer: "none", label: "None for now", hint: "add rule packs later", args: [SETUP_FLAGS.answer, "pick-myself", ...repoFlag, SETUP_FLAGS.packs, NO_PACKS] };
  return {
    id: "pick-packs",
    lead: [
      // The terminal lists the packs once, numbered, after "Choose rule packs…" (`renderPacksPrompt`).
      ...(input.available.length === 0
        ? ["  Set-up could not get any of Rerail’s rule packs."]
        : lane === "terminal" ? [] : [
          "  Rerail’s rule packs, from npm:",
          ...input.available.map(pack => `    ${withHint(`${clean(pack.id)}@${clean(pack.version)}  ${clean(pack.name)}`, pack.reason === undefined ? undefined : clean(pack.reason), style)}`),
        ]),
      ...withoutRulesLines(input.withoutRules, false),
      ...unavailableLines(input.unavailable, style),
    ],
    prompt: `Which rule packs should Rerail start with in ${clean(input.repoName)}?`,
    trail: ["Each one you pick is installed from npm and added for the whole repo. Nothing is installed until you pick."],
    choices: input.available.length === 0 ? [none] : [
      {
        answer: "choose",
        label: "Choose rule packs…",
        args: [SETUP_FLAGS.answer, "pick-myself", ...repoFlag],
        input: { flag: SETUP_FLAGS.packs, prompt: "Which rule packs should Rerail install?", hint: `comma-separated, from: ${available}`, placeholder: "<packs>" },
        agentText: command => `To choose the rule packs: ${command}, with comma-separated packs from: ${available}.`,
      },
      none,
    ],
    ...(input.setupCommand === undefined ? {} : { setupCommand: input.setupCommand }),
  };
}

// ── E5 · Skip for now ──────────────────────────────────────────────────────

/**
 * E5: installed and connected, on in no repo here; how to start it later. `startedRepos`: the repos Rerail is on in
 * already, which a run from a folder outside them (the home folder) still names; undefined where they could not be
 * read, so the summary claims neither that it is on somewhere nor that it is on nowhere.
 */
export function renderSkipped(agents: AgentsConnection, lane: SetupLane, startedRepos: readonly string[] | undefined): string {
  const style = styleFor(lane);
  const { connected } = agents;
  const start = connected.length === 0
    ? summaryRow("Start", ["Run rerail start in one of your repos.", "Rerail asks, suggests rule packs, and starts there."])
    : summaryRow("Start", [`Open a new session in one of your repos and type ${commandIn(connected, "rerail-start")}.`, "Rerail asks, suggests rule packs, and starts there.", ...otherFormLines(connected, "rerail-start")]);
  const where = startedRepos === undefined ? undefined : onAlready(startedRepos) ?? "not on in any repo yet";
  const summary = [
    bullet(where === undefined ? "Rerail is installed" : `Rerail is installed · ${where}`, style),
    ...connectionNotes(agents, style),
    "",
    ...agentStepRows(agents),
    ...noAgentRows(agents),
    ...start,
    "",
    ...(connected.length === 0 ? [] : [`  Type ${commandIn(connected, "rerail")} in any new session for help and every command.`, ""]),
  ];
  if (lane === "terminal") return lines(["", ...summary]);
  return lines(lane === "agent" ? [AGENT_SUMMARY_INTRO, "", ...summary] : summary);
}

// ── Already set up ─────────────────────────────────────────────────────────

export interface StoppedRepoInput {
  readonly repoName: string;
  /** What set-up's run connected, when it connected coding agents found since. */
  readonly agents?: AgentsConnection;
}

/** Set-up ran again in a repo where Rerail was set up and then stopped: it changes nothing there. */
export function renderStoppedRepo(input: StoppedRepoInput, lane: SetupLane): string {
  const style = styleFor(lane);
  const start = lane === "terminal" ? "rerail start" : commandIn(input.agents?.connected ?? [], "rerail-start");
  const notes = input.agents === undefined ? [] : [...connectionNotes(input.agents, style), ...agentStepRows(input.agents)];
  return lines([`  ${style.dim("○")} Rerail is set up in ${clean(input.repoName)}, and stopped there. Start it again with ${start}.`, ...notes]);
}

// ── Terminal prompts ───────────────────────────────────────────────────────

/** Under a question in the terminal: Enter takes the answer the cursor is on. */
export function renderAnswerPrompt(): string {
  return `\n${TERMINAL_STYLE.dim("Enter for 1, or type a number:")} `;
}

/** A typed answer that names none of the question's answers; the question is asked again. */
export function renderAnswerHint(count: number): string {
  return TERMINAL_STYLE.yellow(`Type a number from 1 to ${count}.`);
}

/** After "Scan a different repo…" or "Type the folder…". */
export function renderFolderPrompt(): string {
  return `  ${TERMINAL_STYLE.bold("Which folder?")} `;
}

export interface FolderNotFoundInput {
  readonly folder: string;
}

/** The folder named at set-up is not there; nothing was read. */
export function renderFolderNotFound(input: FolderNotFoundInput, lane: SetupLane): string {
  const style = styleFor(lane);
  return lines([`${style.yellow("△")} There is no folder at ${clean(input.folder)}. Nothing was read.`]);
}

export interface PacksPromptInput {
  readonly available: readonly AvailablePack[];
}

/** After "Choose rule packs…": every rule pack set-up fetched, numbered, then which to install. */
export function renderPacksPrompt(input: PacksPromptInput): string {
  const style = TERMINAL_STYLE;
  const rows = input.available.map((pack, index) =>
    `  ${index + 1}. ${clean(pack.id)}@${clean(pack.version)}  ${withHint(clean(pack.name), pack.reason === undefined ? undefined : clean(pack.reason), style)}`);
  return [...rows, `  ${style.bold("Which rule packs should Rerail install?")} ${style.dim("numbers or ids, comma-separated:")} `].join("\n");
}
