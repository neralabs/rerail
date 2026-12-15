import { existsSync, lstatSync, readFileSync } from "node:fs";
import { writeFile } from "node:fs/promises";
import { homedir } from "node:os";
import { join } from "node:path";
import { z } from "zod";
import type { CodingAgentState } from "../engine/adapter-contract.js";
import { makeRerailHome } from "../engine/storage/private-files.js";
import { CURRENT_LINK } from "../engine/storage/rerail-home.js";
import {
  CODEX_TRUST_NOTE,
  detectHarnesses,
  HARNESS_RESTART_NOTE,
  HARNESSES,
  isAbsent,
  loadsOmpPluginCopy,
  NODE_HOOK_FALLBACK_NOTE,
  OMP_PLUGIN_NOTE,
  piHoldsGalleryBeside,
  registerHarnesses,
  UnreadableConfigError,
  unregisterHarnesses,
  type Harness,
  type RegistrationChange,
  type RegistrationOptions,
} from "./harness-registration.js";

/** The names people see for each coding agent `--agents` takes. */
export const CODING_AGENT_NAMES: Readonly<Record<Harness, string>> = {
  omp: "OMP",
  pi: "Pi",
  "claude-code": "Claude Code",
  codex: "Codex",
  cursor: "Cursor",
};

export type { CodingAgentState };

/**
 * Coding agent config lives under the user's home (`~/.cursor`, `~/.claude`, …), not under the Rerail home: the home
 * the coding agents read, which is `HOME` on macOS and Linux and the profile folder (`USERPROFILE`) on Windows, where
 * Git Bash's own `HOME` may name another folder.
 */
export function codingAgentHome(): string {
  return homedir();
}

/**
 * What `<rerail home>/current` holds: set-up's install (`installed`); nothing, though set-up made it (`gone`: its
 * version folders were deleted, so the coding agents connected to it and the `rerail` launcher, which runs it too, name
 * files that are gone), or nothing this account can look at (`gone` too); or no entry at all (`absent`), as before
 * set-up runs.
 */
export type ManagedInstall = "installed" | "gone" | "absent";

export function managedInstall(rerailHome: string): ManagedInstall {
  const current = join(rerailHome, CURRENT_LINK);
  if (existsSync(join(current, "package.json"))) return "installed";
  try {
    // A link whose target is gone is still there: lstat reads the link, where existsSync follows it.
    lstatSync(current);
    return "gone";
  } catch (error) {
    // Only a path that cannot exist is no entry. Any other failure (EACCES, EPERM) means one is there that this account
    // cannot look at, which holds no install this account can run.
    return isAbsent(error) ? "absent" : "gone";
  }
}

/** Registrations point at `<rerail home>/current` while it holds set-up's install; otherwise at the running package. */
export function registrationRoot(rerailHome: string, packageRoot: string): string {
  return managedInstall(rerailHome) === "installed" ? join(rerailHome, CURRENT_LINK) : packageRoot;
}

/** Where `codingAgentStates` looks for what keeps a coding agent out of Rerail's data; defaults are this computer's. */
export interface DataAccessOptions {
  /** The platform whose registration counts as connected, and whose rules keep a coding agent out of Rerail's data. */
  platform?: NodeJS.Platform;
  /** Claude Code's managed settings file (`claudeManagedSettingsPath`); null for none. */
  claudeManagedSettings?: string | null;
  /** Test seam: registration's start of cmd.exe (`RegistrationOptions.cmdRuns`), which this check never makes. */
  cmdRuns?: (path: string) => boolean | Promise<boolean>;
}

/**
 * Every coding agent Rerail works with: whether it is on this computer, whether Rerail is connected
 * to it (a dry run of registering it against `root` would write nothing), and whether its tools can read Rerail's
 * data. One dry run per coding agent, so a config that cannot be read marks only that one, with the reason. Changes nothing.
 */
export async function codingAgentStates(root: string, home: string, options: DataAccessOptions = {}): Promise<CodingAgentState[]> {
  const platform = options.platform ?? process.platform;
  const managed = options.claudeManagedSettings === undefined ? claudeManagedSettingsPath(platform) : options.claudeManagedSettings ?? undefined;
  const found = new Set(detectHarnesses(home));
  const states: CodingAgentState[] = [];
  for (const id of HARNESSES) {
    const base = { id, name: CODING_AGENT_NAMES[id], found: found.has(id) };
    const state = base.found ? await connection(root, home, id, { platform, cmdRuns: options.cmdRuns }) : { connected: false, problem: null };
    states.push({ ...base, ...state, rerailData: rerailDataAccess(id, state.connected, home, platform, managed) });
  }
  return states;
}

/** What a registration reads of this computer that a check of whether Rerail is connected can name. */
type ConnectionFacts = Pick<RegistrationOptions, "platform" | "cmdRuns">;

async function connection(root: string, home: string, id: Harness, facts: ConnectionFacts): Promise<Pick<CodingAgentState, "connected" | "problem">> {
  try {
    // Either form a Claude Code hook entry on Windows can take counts as connected, whatever this process's PATH, and
    // the check reads no PATH and starts no program: the daemon runs it on its event loop each time the dashboard's
    // Settings opens.
    const plan = await registerHarnesses({ root, home, harnesses: [id], dryRun: true, keepHookCommand: true, ...facts });
    return { connected: plan.changes.every(change => change.harness !== id || change.action === "unchanged"), problem: null };
  } catch (error) {
    return { connected: false, problem: errorMessage(error) };
  }
}

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** Claude Code's managed settings file, which no other setting overrides; none on native Windows, where Claude Code has no sandbox. */
export function claudeManagedSettingsPath(platform: NodeJS.Platform = process.platform): string | undefined {
  if (platform === "darwin") return "/Library/Application Support/ClaudeCode/managed-settings.json";
  if (platform === "linux") return "/etc/claude-code/managed-settings.json";
  return undefined;
}

/**
 * What keeps coding agent `id` out of the Rerail home and the content cache, read from its files only. Set-up writes
 * deny entries for Claude Code (`claudeIsolationEntries`) and the Cursor CLI (`planCursorCli`); they hold only where
 * the host enforces them: Claude Code's sandbox rules only while its sandbox is on, and the Cursor CLI's file tools
 * only in an existing `cli-config.json`.
 */
function rerailDataAccess(id: Harness, connected: boolean, home: string, platform: NodeJS.Platform, claudeManagedSettings: string | undefined): CodingAgentState["rerailData"] {
  switch (id) {
    case "claude-code":
      return claudeCodeDataAccess(connected, home, platform, claudeManagedSettings);
    case "cursor":
      return connected && existsSync(join(home, ".cursor", "cli-config.json"))
        ? { access: "file-tools", why: "The Cursor CLI's file tools cannot read Rerail's data; Cursor's editor agent and shell commands can.", fix: null }
        : { access: "open", why: "Nothing keeps Cursor's agent out of Rerail's data.", fix: null };
    case "codex":
      return { access: "open", why: "Codex's sandbox lets commands read every file, Rerail's data included.", fix: null };
    case "omp":
    case "pi":
      return { access: "open", why: `${CODING_AGENT_NAMES[id]} has no sandbox, so its agent can read Rerail's data.`, fix: null };
  }
}

/**
 * Claude Code's set-up deny entries hold for its file tools once it is connected, and for its shell commands only while
 * its sandbox is on. Native Windows has no sandbox, whatever the settings say, so there is nothing to turn on there.
 */
function claudeCodeDataAccess(connected: boolean, home: string, platform: NodeJS.Platform, claudeManagedSettings: string | undefined): CodingAgentState["rerailData"] {
  if (!connected) return { access: "open", why: "Rerail is not connected to Claude Code, so nothing keeps it out of Rerail's data.", fix: null };
  if (platform === "win32") {
    return { access: "file-tools", why: "Claude Code has no sandbox on Windows, so its file tools cannot read Rerail's data but its shell commands can.", fix: null };
  }
  return claudeSandboxOn(join(home, ".claude", "settings.json"), claudeManagedSettings)
    ? { access: "kept-out", why: "Claude Code's sandbox is on, so its commands and file tools cannot read Rerail's data.", fix: null }
    : { access: "file-tools", why: "Claude Code's sandbox is off (sandbox.enabled), so its file tools cannot read Rerail's data but its shell commands can.",
      fix: "Turn it on to keep them out too: run /sandbox in Claude Code." };
}

/** Whether Claude Code's sandbox is on: `sandbox.enabled`, where managed settings that set it win over the user's. */
function claudeSandboxOn(userSettings: string, managedSettings: string | undefined): boolean {
  const managed = managedSettings === undefined ? undefined : sandboxEnabled(managedSettings);
  return (managed ?? sandboxEnabled(userSettings)) === true;
}

/** The part of a Claude Code settings file that says whether its sandbox is on. */
const claudeSandboxSettings = z.object({ sandbox: z.object({ enabled: z.boolean().optional() }).optional() });

/** `sandbox.enabled` in the settings file at `path`; undefined when the file is missing, unreadable, not JSON or does not set it. */
function sandboxEnabled(path: string): boolean | undefined {
  try {
    return claudeSandboxSettings.safeParse(JSON.parse(readFileSync(path, "utf8"))).data?.sandbox?.enabled;
  } catch {
    return undefined;
  }
}

/**
 * Whether coding agent `id` holds any registration of `root`: a dry run of removing Rerail from it would change
 * something. An agent missing part of what this version registers (a command added since) counts, and so does Pi with
 * only Rerail's npm source from Pi's gallery when `root` is the managed install, which that source stands in for. One
 * the person never connected, or connected to another root, does not. Changes nothing; a configuration that cannot be
 * read throws.
 */
async function isRegistered(root: string, home: string, id: Harness): Promise<boolean> {
  const plan = await unregisterHarnesses({ root, home, harnesses: [id], dryRun: true });
  return plan.changes.some(change => change.harness === id && change.action !== "unchanged" && change.action !== "skipped");
}

export interface RefreshProblem {
  agent: Harness;
  message: string;
}

export interface RefreshResult {
  /** The coding agents re-registered: those that held a registration of the root. */
  agents: Harness[];
  changes: RegistrationChange[];
  notes: string[];
  /** Connected coding agents whose registration could not be written, with the reason; the others are refreshed. */
  failures: RefreshProblem[];
  /**
   * Coding agents left alone because their configuration could not be read to tell whether Rerail is connected:
   * one never connected must not fail an update, so these are reported, not failures.
   */
  unchecked: RefreshProblem[];
}

/**
 * Registers `root` again with every coding agent already registered with it, so a new version's commands, skills and
 * hooks arrive and the ones it retired go. One coding agent at a time, so a configuration that cannot be read stops
 * only that one. Agents with no registration of `root` are left alone.
 */
export async function refreshCodingAgents(root: string, home: string): Promise<RefreshResult> {
  const result: RefreshResult = { agents: [], changes: [], notes: [], failures: [], unchecked: [] };
  for (const id of detectHarnesses(home)) {
    try {
      if (!(await isRegistered(root, home, id))) continue;
    } catch (error) {
      result.unchecked.push({ agent: id, message: errorMessage(error) });
      continue;
    }
    try {
      const report = await registerHarnesses({ root, home, harnesses: [id] });
      result.agents.push(id);
      result.changes.push(...report.changes.filter(change => change.harness === id));
      result.notes = [...new Set([...result.notes, ...report.notes])];
    } catch (error) {
      result.failures.push({ agent: id, message: errorMessage(error) });
    }
  }
  return result;
}

export interface ConnectProblem extends RefreshProblem {
  /** The agent's config file when it is not plain JSON; `message` is then the parser's reason. */
  file?: string;
  /** The registration is written, but its hook failed when set-up ran it; otherwise the config is left as it was. */
  registered?: true;
}

export interface ConnectResult {
  /** The coding agents named whose config this call changed: not connected, or not wholly, before. */
  changed: Harness[];
  /**
   * Every coding agent on this computer that holds a registration of the root now, these included: one whose
   * registration is out of date (its hooks name a Node that has moved since, say) is still connected, its hooks
   * still run, and `rerail update` brings it up to date.
   */
  all: Harness[];
  /**
   * The coding agents named, and Pi when its npm source was to be swapped, that could not be registered, with the
   * reason; their config is left as it was. Set-up adds Claude Code, `registered`, when the hook it wrote fails.
   */
  failures: ConnectProblem[];
  /** Codex's hooks were written: Codex runs them only once the person trusts them with `/hooks`. */
  codexTrust: boolean;
  /** OMP also loads its own plugin install of Rerail (`OMP_PLUGIN_NOTE`): the person removes it with `omp plugin uninstall`. */
  ompPlugin: boolean;
  /** cmd.exe ran no command, so Claude Code's hooks start with `node` (`NODE_HOOK_FALLBACK_NOTE`). */
  nodeHookFallback: boolean;
  /** At least one coding agent's hooks or commands changed (`HARNESS_RESTART_NOTE`), so open sessions must restart. */
  restartRequired: boolean;
}

/**
 * Set-up's connection of `agents` to `root`, one coding agent at a time, as `refreshCodingAgents` does: a config that
 * cannot be read (a comment or trailing comma in a JSON file) stops only its own agent, untouched, and the others are
 * connected. `workspaceDir`: the repository the person said yes to, for Claude Code's project status line.
 *
 * A connected agent not named is otherwise left as it is, out-of-date registration and all, for `rerail update`, but for
 * two copies of Rerail loading in it: Pi is registered again while its settings hold both an entry for `root` and
 * Rerail's npm source (a `pi install npm:@neralabs/rerail` since), which swaps that source for `root`, and OMP's plugin
 * install is looked for whenever OMP is connected. A Pi holding only the gallery entry was never connected by set-up, so
 * one left out of `agents` keeps it; naming Pi or `rerail update` swaps it. `onlyNamed` (`--agents none`) changes no
 * agent's config but those in `agents`, so Pi keeps both entries.
 */
export async function connectCodingAgents(
  root: string, home: string, agents: readonly Harness[], workspaceDir?: string, { onlyNamed = false }: { onlyNamed?: boolean } = {},
): Promise<ConnectResult> {
  const connections: AgentConnection[] = [];
  for (const id of [...agents, ...onlyNamed ? [] : await piToSwap(root, home, agents)]) {
    connections.push(await connectAgent(root, home, id, { named: agents.includes(id), workspaceDir }));
  }
  const notes = connections.flatMap(connection => connection.notes);
  const all = await connectedAgents(root, home);
  // OMP's plugin install is looked for whenever OMP is connected, named or not.
  const ompPlugin = notes.includes(OMP_PLUGIN_NOTE) || (!agents.includes("omp") && all.includes("omp") && await loadsOmpPluginCopy(root, home));
  return {
    changed: connections.filter(connection => connection.changed).map(connection => connection.id),
    all,
    failures: connections.flatMap(connection => connection.problem ?? []),
    codexTrust: notes.includes(CODEX_TRUST_NOTE),
    ompPlugin,
    nodeHookFallback: notes.includes(NODE_HOOK_FALLBACK_NOTE),
    restartRequired: notes.includes(HARNESS_RESTART_NOTE),
  };
}

/** What set-up's connection did with one coding agent: changed its config or not, the notes, or the problem that left it as it was. */
interface AgentConnection {
  id: Harness;
  changed: boolean;
  notes: readonly string[];
  problem?: ConnectProblem;
}

/** Registers `root` with coding agent `id` alone; a change counts only for an agent the person `named`. */
async function connectAgent(
  root: string, home: string, id: Harness, { named, workspaceDir }: { named: boolean; workspaceDir: string | undefined },
): Promise<AgentConnection> {
  try {
    const report = await registerHarnesses({ root, home, harnesses: [id], workspaceDir });
    const wrote = report.changes.some(change => change.harness === id && (change.action === "created" || change.action === "updated"));
    return { id, changed: named && wrote, notes: report.notes };
  } catch (error) {
    const problem = error instanceof UnreadableConfigError
      ? { agent: id, message: error.reason, file: error.path }
      : { agent: id, message: errorMessage(error) };
    return { id, changed: false, notes: [], problem };
  }
}

/** Every coding agent on this computer that holds a registration of `root` (`isRegistered`). */
async function connectedAgents(root: string, home: string): Promise<Harness[]> {
  const connected: Harness[] = [];
  for (const id of detectHarnesses(home)) {
    try {
      if (await isRegistered(root, home, id)) connected.push(id);
    } catch {
      // A config that cannot be read connects nothing; set-up names it when it was asked to connect it.
    }
  }
  return connected;
}

/**
 * `["pi"]` when Pi, not among `agents`, holds an entry for `root` and Rerail's npm source beside it. Only `root`'s own
 * entry shows set-up connected Pi: a gallery entry alone counts as registered for the managed install (`isRegistered`).
 */
async function piToSwap(root: string, home: string, agents: readonly Harness[]): Promise<Harness[]> {
  if (agents.includes("pi") || !detectHarnesses(home).includes("pi")) return [];
  try {
    return await piHoldsGalleryBeside(root, home) ? ["pi"] : [];
  } catch {
    // A config that cannot be read is left as it is, as for any agent not named.
    return [];
  }
}

/**
 * In the Rerail home: `{ "seen": [<agent id>, …] }`, every coding agent set-up or `rerail install` found on this
 * computer or was named, but one it could not connect. Set-up run again in a repository that is set up connects only
 * the agents found since, so it never undoes `rerail install --remove --agents <id>` or an earlier `--agents` that
 * left one out, and does retry an agent whose config it could not read.
 */
export const SEEN_AGENTS_FILE = "coding-agents.json";

/**
 * The coding agents recorded as seen, or undefined when there is no record to go by: none written yet (an install from
 * before the record existed, whose removals and `--agents` choices it never saw) or one that cannot be read. Set-up run
 * again then connects no agent rather than every one found, and the record starts from what is found now.
 */
export function seenCodingAgents(rerailHome: string): Harness[] | undefined {
  try {
    const { seen } = JSON.parse(readFileSync(join(rerailHome, SEEN_AGENTS_FILE), "utf8")) as { seen?: unknown };
    return Array.isArray(seen) ? HARNESSES.filter(id => seen.includes(id)) : undefined;
  } catch {
    return undefined;
  }
}

async function writeSeenCodingAgents(rerailHome: string, seen: ReadonlySet<Harness>): Promise<void> {
  makeRerailHome(rerailHome);
  await writeFile(join(rerailHome, SEEN_AGENTS_FILE), `${JSON.stringify({ seen: HARNESSES.filter(id => seen.has(id)) }, null, 2)}\n`, { mode: 0o600 });
}

/** Adds `agents` to the coding agents recorded as seen, starting the record if there is none; writes nothing when each is recorded already. */
export async function recordSeenCodingAgents(rerailHome: string, agents: readonly Harness[]): Promise<void> {
  const before = seenCodingAgents(rerailHome);
  const seen = new Set([...before ?? [], ...agents]);
  if (before !== undefined && seen.size === before.length) return;
  await writeSeenCodingAgents(rerailHome, seen);
}

/**
 * Takes `agents` out of the record: set-up could not connect them, so set-up run again tries them once more, even one
 * `rerail install` recorded earlier.
 */
export async function forgetSeenCodingAgents(rerailHome: string, agents: readonly Harness[]): Promise<void> {
  const before = seenCodingAgents(rerailHome);
  if (before === undefined || !agents.some(id => before.includes(id))) return;
  await writeSeenCodingAgents(rerailHome, new Set(before.filter(id => !agents.includes(id))));
}
