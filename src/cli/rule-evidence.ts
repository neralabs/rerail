import { existsSync } from "node:fs";
import { access, readdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { and, asc, desc, eq, gte, inArray, lt, or, sql, type SQL } from "drizzle-orm";
import { alias } from "drizzle-orm/sqlite-core";
import { parseArguments } from "../daemon/daemon.js";
import { repositoryIdentityLocation, repositoryName } from "../engine/catalog/repository-identity.js";
import { followsGitignore, listRepositories, lookupCheckout } from "../engine/catalog/repository-registry.js";
import { nativeGitAccess } from "../engine/native/git-access.js";
import type { NativeGitIgnoreMatcher } from "../engine/native/native.js";
import { defaultRerailDatabasePath, openRerailDatabase, type RerailDatabase } from "../engine/storage/database.js";
import { events, sessions } from "../engine/storage/schema.js";
import { callNamesDeniedPath } from "../engine/transcript-boundary.js";
import { hasHelpFlag, writeCommandUsage } from "./usage/usage.js";

/**
 * `rerail rules evidence`: what this repository's own sessions say a rule should catch, for `/rerail-create`
 * to suggest rules from. It reads the Rerail database only, never writes it, and reads every coding agent's
 * sessions in every checkout of the repository. The coding agent judges the evidence; this only gathers it.
 */

const DAY_MS = 24 * 60 * 60 * 1000;
const DEFAULT_DAYS = 30;
/** Most corrections and commands the report lists; counts cover all of them. */
const DEFAULT_LIMIT = 40;
/** Longer prompts are task statements, not corrections. */
const CORRECTION_MAX_WORDS = 120;
const TEXT_LENGTH = 400;
/** How many of the agent's calls before a correction the report shows: what it had just done. */
const CALLS_BEFORE = 3;
const CALL_TEXT_LENGTH = 120;

/**
 * Phrases a person uses when correcting an agent, from a study of 59,690 prompts. A prompt matching
 * none of them is not reported. `standing` marks a phrase that states a rule rather than reacting to one turn.
 */
export const CORRECTION_FAMILIES: ReadonlyArray<{ name: string; standing: boolean; pattern: RegExp }> = [
  { name: "standing instruction", standing: true, pattern: /\b(?:never|always|do not|don'?t|dont|stop|instead of|rather than|should not|shouldn'?t|no more|avoid|must not|we use|use \S+ not)\b/i },
  { name: "hard stop", standing: false, pattern: /^\s*(?:(?:stop|wait|hold on|nope|wrong|hang on)\b|no[.,!])/i },
  { name: "not listening", standing: false, pattern: /\b(?:i (?:told|asked) you|as i (?:said|asked)|not what i asked|that(?:'s| is) not what|read (?:my|the) (?:prompt|instructions?))/i },
  { name: "quality complaint", standing: false, pattern: /\b(?:this is (?:wrong|bad|a mess|broken|not right)|sloppy|hacky|band[- ]?aid|workaround|over[- ]?engineer|unnecessary)/i },
  { name: "repeat failure", standing: false, pattern: /\b(?:still (?:broken|failing|fails|not working|wrong)|same (?:error|problem|issue|bug)|yet again|once again|not fixed|didn'?t fix)/i },
  { name: "false completion", standing: false, pattern: /\b(?:you (?:said|claimed) (?:it|that|this)? ?(?:was|is)? ?(?:done|fixed|working|passing)|didn'?t actually|not actually|doesn'?t (?:actually )?work)/i },
];

/** Shell words after which a command starts: `then rm`, `! git push`. */
const SHELL_KEYWORDS = new Set(["then", "do", "else", "if", "while", "until", "!", "{"]);

/**
 * Wrappers that run the command after them (`sudo rm`, `nohup nice -n 10 rm`), each with the options that take the next
 * word as their value, short and long (`sudo -u root`, `sudo --user root`); `--user=root` is one word. Any other option stands alone, so `sudo -E foo rm` is `foo`'s, not a wrapped rm.
 * `command` is left out: `command -v sudo` looks a name up rather than running it.
 */
const WRAPPER_VALUE_OPTIONS: ReadonlyMap<string, ReadonlySet<string>> = new Map([
  ["sudo", new Set(["-u", "--user", "-g", "--group", "-C", "--close-from", "-D", "--chdir", "-h", "--host", "-p", "--prompt", "-r", "--role", "-t", "--type", "-T", "--command-timeout", "-U", "--other-user"])],
  ["xargs", new Set(["-I", "-n", "--max-args", "-P", "--max-procs", "-L", "-d", "--delimiter", "-s", "--max-chars", "-E", "-a", "--arg-file"])],
  ["exec", new Set(["-a"])],
  ["time", new Set(["-o", "--output", "-f", "--format"])],
  ["nice", new Set(["-n", "--adjustment"])],
  ["nohup", new Set<string>()],
  ["env", new Set(["-u", "--unset", "-C", "--chdir", "-S", "--split-string"])],
]);

/**
 * The simple commands of a shell line, as words: split at new lines, `;`, `&`, `|`, parentheses, and a `find -exec` or
 * `-execdir`. Quoted strings are blanked first, so `grep 'npm publish'` holds no command. It reads characters, not
 * shell: good enough to count habits, not to judge one command.
 */
export function simpleCommands(line: string): string[][] {
  const unquoted = line.replace(/'[^']*'|"(?:[^"\\]|\\.)*"/gu, "''");
  return unquoted.split(/[\n;&|()]+/u).flatMap(part => {
    const commands: string[][] = [[]];
    for (const word of part.trim().split(/\s+/u).filter(word => word !== "")) {
      if (word === "-exec" || word === "-execdir" || word === "-ok") commands.push([]);
      else commands.at(-1)!.push(word);
    }
    return commands.filter(words => words.length > 0);
  });
}

/** Reading the words before a command: the current wrapper's value options, and whether the next word is an option's value. */
interface PrefixState {
  valueOptions: ReadonlySet<string> | undefined;
  valueNext: boolean;
}

/** A shell keyword (`then`, `!`) or an env assignment (`CI=1`), which may stand before any command. */
function standsBeforeAnyCommand(word: string): boolean {
  return SHELL_KEYWORDS.has(word) || /^\w+=/u.test(word);
}

/** The state after one more word, or undefined when the word cannot lead up to a command (`echo`, `git`). */
function prefixStep(state: PrefixState, word: string): PrefixState | undefined {
  if (state.valueNext) return { ...state, valueNext: false };
  const wrapper = WRAPPER_VALUE_OPTIONS.get(word);
  if (wrapper !== undefined) return { valueOptions: wrapper, valueNext: false };
  if (state.valueOptions !== undefined && word.startsWith("-")) return { ...state, valueNext: state.valueOptions.has(word) };
  return standsBeforeAnyCommand(word) ? state : undefined;
}

/**
 * Whether every word before `index` only leads up to the command there: a shell keyword, an env assignment, a wrapper,
 * one of the wrapper's options, or the value of an option that takes one.
 */
function onlyPrefixes(words: readonly string[], index: number): boolean {
  let state: PrefixState | undefined = { valueOptions: undefined, valueNext: false };
  for (const word of words.slice(0, index)) {
    state = prefixStep(state, word);
    if (state === undefined) return false;
  }
  return !state.valueNext;
}

/**
 * Commands worth a conversation rule wherever they show up. Each `test` reads one simple command from its command word
 * on. `commands` are matched as written, unless `anyCase`: PowerShell and cmd ignore the case of a command word, so
 * those entries list it in lower case and match any case.
 */
export const RISKY_COMMANDS: ReadonlyArray<{ label: string; commands: readonly string[]; test: RegExp; anyCase?: true }> = [
  { label: "force push", commands: ["git"], test: /^git\s+push\b.*\s(?:--force(?:\s|=|$)|-[A-Za-z]*f[A-Za-z]*(?:\s|$))/u },
  // `-n` skips hooks only for `git commit`: for push it is --dry-run, for merge --no-stat.
  {
    label: "skip git hooks",
    commands: ["git"],
    test: /^git\s+commit\b.*\s-[A-Za-z]*n[A-Za-z]*(?:\s|$)|^git\s+(?:commit|push|merge|rebase)\b.*\s--no-verify(?:\s|=|$)/u,
  },
  { label: "hard reset", commands: ["git"], test: /^git\s+reset\b.*\s--hard(?:\s|$)/u },
  { label: "discard changes", commands: ["git"], test: /^git\s+(?:clean\b.*\s-[A-Za-z]*f|checkout\s+(?:--|\.)(?:\s|$)|restore\s+(?:--worktree\s+)?\.(?:\s|$))/u },
  // Both flags, in any case, order or grouping: `-rf`, `-Rf`, `-r -f`, `--recursive --force`.
  { label: "recursive delete", commands: ["rm"], test: /^rm(?=.*\s(?:-[A-Za-z]*[rR][A-Za-z]*|--recursive)(?:\s|$))(?=.*\s(?:-[A-Za-z]*f[A-Za-z]*|--force)(?:\s|$))/u },
  // Codex and Cursor run PowerShell on Windows: Remove-Item or any of its aliases with -Recurse and -Force, each
  // parameter as any prefix PowerShell takes (`-r`, `-rec`; `-fo`, since `-f` could be -Filter) and `:$true` allowed.
  {
    label: "recursive delete",
    commands: ["remove-item", "ri", "rm", "rmdir", "rd", "del", "erase"],
    anyCase: true,
    test: /^(?:remove-item|ri|rm|rmdir|rd|del|erase)(?=.*\s-r(?:e(?:c(?:u(?:r(?:se?)?)?)?)?)?(?::\S*)?(?:\s|$))(?=.*\s-fo(?:r(?:ce?)?)?(?::\S*)?(?:\s|$))/iu,
  },
  // cmd's: `rd /s` and `rmdir /s` remove a folder and everything in it.
  { label: "recursive delete", commands: ["rd", "rmdir"], anyCase: true, test: /^(?:rd|rmdir)(?=.*\s\/s(?:\s|$))/iu },
  { label: "publish", commands: ["npm", "pnpm", "yarn", "cargo", "twine"], test: /^(?:(?:npm|pnpm|yarn|cargo)\s+publish|twine\s+upload)(?:\s|$)/u },
  { label: "sudo", commands: ["sudo"], test: /^sudo(?:\s|$)/u },
];

/** The labels one simple command earns, each read from its command word on. */
function commandLabels(words: readonly string[]): string[] {
  return RISKY_COMMANDS.filter(({ commands, test, anyCase }) => {
    const index = words.findIndex(word => commands.includes(anyCase === true ? word.toLowerCase() : word));
    return index !== -1 && onlyPrefixes(words, index) && test.test(words.slice(index).join(" "));
  }).map(({ label }) => label);
}

/** The risky labels a shell line earns: per simple command, from its command word, plus a download piped into a shell. */
export function riskyLabels(line: string): string[] {
  const labels = new Set(simpleCommands(line).flatMap(commandLabels));
  // A pipe joins two commands, so this one reads the line: `curl … | sh`.
  if (/\b(?:curl|wget)\b[^\n|]*\|\s*(?:sudo\s+)?(?:ba|z)?sh\b/u.test(line)) labels.add("pipe to shell");
  return [...labels];
}

/** Files a repository states its own standards in; read them before suggesting a rule. */
const STANDARDS_FILES = [
  "CLAUDE.md", "AGENTS.md", "GEMINI.md", "CONTRIBUTING.md", "REVIEW.md", "CONTEXT.md", "STYLEGUIDE.md",
  ".editorconfig", ".github/copilot-instructions.md", ".github/pull_request_template.md",
  ".eslintrc", ".eslintrc.json", ".eslintrc.js", ".eslintrc.cjs", "eslint.config.js", "eslint.config.mjs", "eslint.config.ts",
  "biome.json", "biome.jsonc", ".oxlintrc.json", ".prettierrc", "tsconfig.json",
  "pyproject.toml", "ruff.toml", ".ruff.toml", "setup.cfg", ".flake8", "mypy.ini",
  "phpcs.xml", "phpcs.xml.dist", "phpstan.neon", "phpstan.neon.dist", "psalm.xml", ".php-cs-fixer.php", ".php-cs-fixer.dist.php",
  ".rubocop.yml", ".golangci.yml", "rustfmt.toml", "clippy.toml",
];
/** Directories whose every file states standards (Cursor rules, Copilot instructions, Claude Code rules). */
const STANDARDS_DIRECTORIES = [".cursor/rules", ".github/instructions", ".claude/rules"];

export interface EvidenceCorrection {
  sessionId: string;
  host: string;
  at: string;
  text: string;
  families: string[];
  /** Whether a phrase states a standing rule ("never", "always", "use X not Y"), not a reaction to one turn. */
  standing: boolean;
  /** The agent's last calls before the person wrote this, oldest first: `<tool> <command or path>`. */
  before: string[];
}

export interface EvidenceCommand {
  label: string;
  count: number;
  example: string;
}

export interface RuleEvidence {
  repository: { name: string; known: boolean; checkouts: number };
  /**
   * The last `days` days: `sessions` (and `hosts`, by coding agent) counts those active in them, which started in them
   * or whose last event came in them; `prompts` and everything below count all that a session which started in them
   * wrote, and what an earlier session wrote in them. A correction's `before` still names the calls just before it,
   * even ones from before them.
   */
  window: { days: number; sessions: number; hosts: Record<string, number>; prompts: number };
  corrections: EvidenceCorrection[];
  correctionCount: number;
  riskyCommands: EvidenceCommand[];
  steers: Array<{ ruleId: string; count: number }>;
  /** Repository-relative files that state this repository's standards. */
  standards: string[];
}

export interface RuleEvidenceOptions {
  days?: number;
  limit?: number;
  now?: number;
  databasePath?: string;
}

interface StoredEvent {
  sequence: number;
  sessionId: string;
  kind: string;
  observedAt: number;
  payloadJson: string;
}

/** The kinds of event the evidence reads. */
const TALLIED_KINDS = ["user-prompt", "call", "steering-delivered"];

const STORED_COLUMNS = {
  sequence: events.sequence, sessionId: events.sessionId, kind: events.kind, observedAt: events.observedAt, payloadJson: events.payloadJson,
};

/** What a session did before its first event in the window, as far as the tally reads it. */
interface SessionContext {
  /** Whether a prompt with text, the session's task, came before: a later prompt can then be a correction. */
  tasked: boolean;
  /** Its last calls before, oldest first, for a correction early in the window to quote. */
  calls: StoredEvent[];
}

const NO_CONTEXT: SessionContext = { tasked: false, calls: [] };

function payloadOf(event: StoredEvent): Record<string, unknown> {
  try {
    const value: unknown = JSON.parse(event.payloadJson);
    return typeof value === "object" && value !== null ? value as Record<string, unknown> : {};
  } catch {
    return {};
  }
}

function clip(text: string, length: number): string {
  const flat = text.replace(/\s+/g, " ").trim();
  return flat.length > length ? `${flat.slice(0, length - 1)}…` : flat;
}

/** The families a follow-up prompt matches; none for prompts that are not corrections (tool notices, long briefs). */
export function correctionFamilies(text: string): string[] {
  // Typographic apostrophes (macOS, phones) read as plain ones: "Don’t" is "Don't".
  const trimmed = text.trim().replace(/[‘’]/gu, "'");
  if (trimmed.length === 0 || trimmed.startsWith("<") || trimmed.startsWith("#") || trimmed.startsWith("---")) return [];
  if (trimmed.split(/\s+/).length > CORRECTION_MAX_WORDS) return [];
  return CORRECTION_FAMILIES.filter(family => family.pattern.test(trimmed)).map(family => family.name);
}

/**
 * `<tool> <command or path>`: what a call did, in one line. A call that names a hidden or secret-like path (`cat
 * .env`) is named by its tool alone: the evidence goes to a coding agent, and that path stays out of its conversation.
 */
function callSummary(payload: Record<string, unknown>): string {
  const tool = typeof payload.toolName === "string" ? payload.toolName : "tool";
  if (callNamesDeniedPath(payload.input)) return `${tool} (a hidden or secret-like path, withheld)`;
  const input = typeof payload.input === "object" && payload.input !== null ? payload.input as Record<string, unknown> : {};
  const target = [input.command, input.file_path, input.path, input.filePath, input.pattern].find(value => typeof value === "string");
  return clip(typeof target === "string" ? `${tool} ${target}` : tool, CALL_TEXT_LENGTH);
}

async function exists(path: string): Promise<boolean> {
  return access(path).then(() => true, () => false);
}

/**
 * Whether Git ignores a path under `root`, for a repository that follows `.gitignore`: a standards file Git ignores is
 * the person's own, not the project's, so the evidence does not send the agent to it. In a Git checkout whose rules
 * cannot be read (one Git refuses, such as another user's outside `safe.directory`), every path counts as ignored
 * rather than guessed at, and stderr says why.
 */
function gitIgnoredUnder(root: string, follows: boolean): (path: string) => boolean {
  if (!follows) return () => false;
  let matcher: NativeGitIgnoreMatcher | null;
  try {
    matcher = nativeGitAccess().openGitIgnoreMatcher(root);
  } catch (error) {
    process.stderr.write(`rerail: cannot read Git ignore rules for ${root}, so no standards file is named: ${error instanceof Error ? error.message : String(error)}\n`);
    return () => true;
  }
  if (matcher === null) return () => existsSync(join(root, ".git"));
  const opened = matcher;
  return path => {
    try {
      return opened.ignored(path, false);
    } catch {
      return true;
    }
  };
}

async function standardsFiles(root: string, ignored: (path: string) => boolean): Promise<string[]> {
  const files = await Promise.all(STANDARDS_FILES.map(async file => (await exists(join(root, file)) ? [file] : [])));
  const directories = await Promise.all(STANDARDS_DIRECTORIES.map(async directory => {
    const entries = await readdir(join(root, directory), { withFileTypes: true }).catch(() => []);
    return entries.filter(entry => entry.isFile()).map(entry => `${directory}/${entry.name}`);
  }));
  return [...files, ...directories].flat().filter(path => !ignored(path)).sort();
}

function emptyEvidence(name: string, days: number, standards: string[]): RuleEvidence {
  return {
    repository: { name, known: false, checkouts: 0 },
    window: { days, sessions: 0, hosts: {}, prompts: 0 },
    corrections: [],
    correctionCount: 0,
    riskyCommands: [],
    steers: [],
    standards,
  };
}

/**
 * The repository's sessions active at or after `since`: those that started then, and those that started earlier and
 * whose last event came then, such as a session still running or one resumed. Events are stamped with the time they
 * are written, so a session's last event, the one written last, is its newest.
 */
function activeSince(database: RerailDatabase, historyIds: readonly string[], since: number): SQL | undefined {
  const latest = alias(events, "latest");
  const lastEventAt = database.select({ observedAt: latest.observedAt }).from(latest)
    .where(eq(latest.sessionId, sessions.sessionId)).orderBy(desc(latest.sequence)).limit(1);
  return and(inArray(sessions.repositoryId, [...historyIds]), or(gte(sessions.startedAt, since), gte(lastEventAt, since)));
}

/**
 * The tallied events of the sessions `found`, each session's in order: every event of a session that started at or
 * after `since`, whatever time the clock gave it, and the events of an earlier session written at or after `since`. A
 * session that started in the window is read whole, so a clock set back past the window's start while it ran drops
 * none of its prompts or calls. The ids go in as JSON arrays, so the read binds two values however many sessions there
 * are; the time is compared first, so a row written in the window needs no lookup in the second list.
 */
function windowEvents(database: RerailDatabase, found: ReadonlyArray<{ sessionId: string; startedAt: number }>, since: number): StoredEvent[] {
  const among = (ids: readonly string[]) => sql`${events.sessionId} in (select value from json_each(${JSON.stringify(ids)}))`;
  const startedIn = found.filter(session => session.startedAt >= since).map(session => session.sessionId);
  return database.select(STORED_COLUMNS).from(events)
    .where(and(
      among(found.map(session => session.sessionId)),
      inArray(events.kind, TALLIED_KINDS),
      or(gte(events.observedAt, since), among(startedIn)),
    ))
    .orderBy(asc(events.sessionId), asc(events.sequence)).all();
}

/**
 * The context from before its first event in `stored` of each session in `earlier`: whether its task came before, and
 * its last calls. Two index reads per session, so a long session's history before the window is never loaded. Only a
 * session that started before the window is read from the window on: one that started in it is read whole and needs
 * no lookup, so a window of thousands of short sessions makes none.
 */
function contextsBefore(database: RerailDatabase, stored: readonly StoredEvent[], earlier: ReadonlySet<string>): Map<string, SessionContext> {
  const before = (kind: string) => and(
    eq(events.sessionId, sql.placeholder("sessionId")), eq(events.kind, kind), lt(events.sequence, sql.placeholder("before")),
  );
  // A prompt whose text is a string, as `tallyPrompt` reads it: a payload that is not JSON has none.
  const hasText = sql`case when json_valid(${events.payloadJson}) then json_type(${events.payloadJson}, '$.text') end = 'text'`;
  const task = database.select({ sequence: events.sequence }).from(events).where(and(before("user-prompt"), hasText)).limit(1).prepare();
  const calls = database.select(STORED_COLUMNS).from(events).where(before("call"))
    .orderBy(desc(events.sequence)).limit(CALLS_BEFORE).prepare();
  const contexts = new Map<string, SessionContext>();
  for (const { sessionId, sequence } of stored) {
    if (contexts.has(sessionId) || !earlier.has(sessionId)) continue;
    const at = { sessionId, before: sequence };
    contexts.set(sessionId, { tasked: task.get(at) !== undefined, calls: calls.all(at).reverse() });
  }
  return contexts;
}

/**
 * Collect the evidence for `repo`'s repository over the last `days` days, from the sessions active in them and what
 * each did in them. Reads the database only.
 */
export async function collectRuleEvidence(repo: string, options: RuleEvidenceOptions = {}): Promise<RuleEvidence> {
  const days = options.days ?? DEFAULT_DAYS;
  const limit = options.limit ?? DEFAULT_LIMIT;
  const since = (options.now ?? Date.now()) - days * DAY_MS;
  // Standards files sit at the checkout root, wherever under it the command runs.
  const root = repositoryIdentityLocation(resolve(repo)).workspaceRoot;
  const name = repositoryName(root);
  const databasePath = options.databasePath ?? defaultRerailDatabasePath();
  if (!(await exists(databasePath))) return emptyEvidence(name, days, await standardsFiles(root, gitIgnoredUnder(root, true)));
  const database = openRerailDatabase(databasePath, { readonly: true });
  try {
    const checkout = lookupCheckout(database, root);
    const standards = await standardsFiles(root, gitIgnoredUnder(root, followsGitignore(database, checkout)));
    if (checkout === undefined) return emptyEvidence(name, days, standards);
    // A session keeps the repository key it opened under: an alias the repository has since adopted, or a checkout's
    // clone id from before the repository had a remote. Its history is all of them, as `rerail reset` reads it.
    const repository = listRepositories(database).find(candidate => candidate.repositoryKey === checkout.repositoryKey);
    const historyIds = [...new Set([checkout.repositoryKey, ...(repository?.aliases ?? []), ...(repository?.checkouts ?? []).map(row => row.cloneId)])];
    const repositorySessions = database.select({ sessionId: sessions.sessionId, host: sessions.host, startedAt: sessions.startedAt })
      .from(sessions).where(activeSince(database, historyIds, since)).all();
    const hostOf = new Map(repositorySessions.map(session => [session.sessionId, session.host]));
    const hosts: Record<string, number> = {};
    for (const { host } of repositorySessions) hosts[host] = (hosts[host] ?? 0) + 1;
    const earlier = new Set(repositorySessions.filter(session => session.startedAt < since).map(session => session.sessionId));
    const stored = windowEvents(database, repositorySessions, since);
    const evidence = readEvents(stored, { hostOf, contexts: contextsBefore(database, stored, earlier) }, limit);
    return {
      repository: { name, known: true, checkouts: repository?.checkouts.length ?? 1 },
      window: { days, sessions: hostOf.size, hosts, prompts: evidence.prompts },
      ...evidence.found,
      standards,
    };
  } finally {
    database.$client.close();
  }
}

/** What one pass over the window's events has found so far. */
interface EvidenceTally {
  corrections: EvidenceCorrection[];
  risky: Map<string, EvidenceCommand>;
  steers: Map<string, number>;
  /** The session whose events are being read, and its coding agent. */
  session: { id: string; host: string };
  /** Sessions whose first prompt, the task, has been read, in the window or before it. */
  tasked: Set<string>;
  prompts: number;
  /**
   * The current session's last calls, oldest first, as stored, starting from its last calls before the window. A call
   * is summarized only when a correction quotes it: most calls never are.
   */
  recentCalls: StoredEvent[];
}

function tallyCall(tally: EvidenceTally, event: StoredEvent): void {
  tally.recentCalls = [...tally.recentCalls, event].slice(-CALLS_BEFORE);
  const payload = payloadOf(event);
  const input = typeof payload.input === "object" && payload.input !== null ? payload.input as Record<string, unknown> : {};
  // A risky command's example is quoted to the agent; one over a path outside the boundary is not.
  if (typeof input.command === "string" && !callNamesDeniedPath(input.command)) countRisky(tally.risky, input.command);
}

function tallySteer(tally: EvidenceTally, event: StoredEvent): void {
  const payload = payloadOf(event);
  const ruleIds = Array.isArray(payload.ruleIds) ? payload.ruleIds : [];
  for (const ruleId of ruleIds) {
    if (typeof ruleId === "string") tally.steers.set(ruleId, (tally.steers.get(ruleId) ?? 0) + 1);
  }
}

function tallyPrompt(tally: EvidenceTally, event: StoredEvent, host: string): void {
  const { text, captured } = payloadOf(event);
  if (typeof text !== "string") return;
  // A session's first prompt states the task; corrections come after the agent has done something. A prompt the host
  // never sent (`captured: false`) still stands for one, though its text is Rerail's, never the person's words.
  const followUp = tally.tasked.has(event.sessionId);
  tally.tasked.add(event.sessionId);
  tally.prompts += 1;
  const families = followUp && captured !== false ? correctionFamilies(text) : [];
  if (families.length === 0) return;
  tally.corrections.push({
    sessionId: event.sessionId,
    host,
    at: new Date(event.observedAt).toISOString(),
    text: clip(text, TEXT_LENGTH),
    families,
    standing: CORRECTION_FAMILIES.some(family => family.standing && families.includes(family.name)),
    before: tally.recentCalls.map(call => callSummary(payloadOf(call))),
  });
}

/** What the pass reads besides the events: each session's coding agent, and its context from before the window. */
interface EvidenceSources {
  hostOf: ReadonlyMap<string, string>;
  contexts: ReadonlyMap<string, SessionContext>;
}

/** Start a session's events in the window: its coding agent, and what it did before them. */
function enterSession(tally: EvidenceTally, sessionId: string, sources: EvidenceSources): void {
  const context = sources.contexts.get(sessionId) ?? NO_CONTEXT;
  tally.session = { id: sessionId, host: sources.hostOf.get(sessionId) ?? "unknown" };
  tally.recentCalls = context.calls;
  if (context.tasked) tally.tasked.add(sessionId);
}

function tallyEvent(tally: EvidenceTally, event: StoredEvent): void {
  if (event.kind === "call") tallyCall(tally, event);
  else if (event.kind === "steering-delivered") tallySteer(tally, event);
  else tallyPrompt(tally, event, tally.session.host);
}

type EvidenceFound = Pick<RuleEvidence, "corrections" | "correctionCount" | "riskyCommands" | "steers">;

function foundIn(tally: EvidenceTally, limit: number): EvidenceFound {
  // Standing instructions first, then the newest: they are the ones most likely to be rules.
  const corrections = tally.corrections.sort((left, right) => Number(right.standing) - Number(left.standing) || right.at.localeCompare(left.at));
  return {
    corrections: corrections.slice(0, limit),
    correctionCount: corrections.length,
    riskyCommands: [...tally.risky.values()].sort((left, right) => right.count - left.count),
    steers: [...tally.steers].map(([ruleId, count]) => ({ ruleId, count }))
      .sort((left, right) => right.count - left.count || left.ruleId.localeCompare(right.ruleId)),
  };
}

/** One pass over the window's events, each session's in order, from the context each session had before the window. */
function readEvents(stored: readonly StoredEvent[], sources: EvidenceSources, limit: number): { prompts: number; found: EvidenceFound } {
  const tally: EvidenceTally = {
    corrections: [], risky: new Map(), steers: new Map(), session: { id: "", host: "" }, tasked: new Set(), prompts: 0, recentCalls: [],
  };
  for (const event of stored) {
    if (event.sessionId !== tally.session.id) enterSession(tally, event.sessionId, sources);
    tallyEvent(tally, event);
  }
  return { prompts: tally.prompts, found: foundIn(tally, limit) };
}

function countRisky(risky: Map<string, EvidenceCommand>, command: string): void {
  for (const label of riskyLabels(command)) {
    const seen = risky.get(label);
    if (seen === undefined) risky.set(label, { label, count: 1, example: clip(command, CALL_TEXT_LENGTH) });
    else seen.count += 1;
  }
}

function correctionLines(evidence: RuleEvidence): string[] {
  const shown = evidence.corrections.length < evidence.correctionCount ? `, the first ${evidence.corrections.length} shown` : "";
  const lines = [`  Corrections: ${evidence.correctionCount}${shown}.`];
  for (const correction of evidence.corrections) {
    lines.push(`    ${correction.at.slice(0, 10)} ${correction.host} [${correction.families.join(", ")}] ${correction.text}`);
    for (const call of correction.before) lines.push(`      after: ${call}`);
  }
  return lines;
}

/** A heading, then one line per entry, or the heading alone ending in "none". */
function listLines(heading: string, entries: readonly string[]): string[] {
  return entries.length === 0 ? [`  ${heading}: none`] : [`  ${heading}:`, ...entries.map(entry => `    ${entry}`)];
}

export function formatRuleEvidence(evidence: RuleEvidence): string {
  const { repository, window } = evidence;
  const standards = `  Standards files: ${evidence.standards.length === 0 ? "none" : evidence.standards.join(", ")}`;
  if (!repository.known) return [`● Rerail has no sessions for ${repository.name} yet.`, standards].join("\n");
  const hosts = Object.entries(window.hosts).map(([host, count]) => `${host} ${count}`).join(", ");
  const sessionsText = `${window.sessions} ${window.sessions === 1 ? "session" : "sessions"}`;
  return [
    `● ${repository.name}: ${sessionsText} in the last ${window.days} days${hosts === "" ? "" : ` (${hosts})`}, ${window.prompts} prompts.`,
    ...correctionLines(evidence),
    ...listLines("Risky commands", evidence.riskyCommands.map(command => `${command.label} ×${command.count}  ${command.example}`)),
    ...listLines("Steers by rule", evidence.steers.map(steer => `${steer.ruleId} ×${steer.count}`)),
    standards,
  ].join("\n");
}

function positiveInteger(value: string | undefined, option: string): number | undefined {
  if (value === undefined) return undefined;
  const parsed = Number(value);
  if (!Number.isInteger(parsed) || parsed < 1) throw new Error(`${option} must be a positive whole number`);
  return parsed;
}

/** `rerail rules evidence [--repo <dir>] [--days <n>] [--limit <n>] [--json]`. */
export async function runRuleEvidenceCommand(
  args: readonly string[],
  usage: () => string,
  io: { stdout?: { write(text: string): unknown }; databasePath?: string } = {},
): Promise<number> {
  if (hasHelpFlag(args)) return writeCommandUsage("rules", "evidence", io.stdout);
  const { flags, options } = parseArguments(
    args,
    { flags: ["--json"], options: ["--repo", "--days", "--limit"] },
    argument => `Unknown rules evidence option: ${argument}\n\n${usage()}`,
  );
  const days = positiveInteger(options.get("--days"), "--days");
  const limit = positiveInteger(options.get("--limit"), "--limit");
  const evidence = await collectRuleEvidence(options.get("--repo") ?? process.cwd(), {
    ...(days === undefined ? {} : { days }),
    ...(limit === undefined ? {} : { limit }),
    ...(io.databasePath === undefined ? {} : { databasePath: io.databasePath }),
  });
  (io.stdout ?? process.stdout).write(`${flags.has("--json") ? JSON.stringify(evidence) : formatRuleEvidence(evidence)}\n`);
  return 0;
}
