/**
 * What the product ships, read from the product itself: the CLI commands, the skills, the slash commands, the
 * dashboard's API routes and the hosts with an adapter. The coverage check compares each list with what the
 * journeys declare they cover, so a new item that no journey exercises fails the check instead of shipping untested.
 * Below them, what an installed candidate and today's `latest` ship, which the generated journeys check against.
 */
import { execFile } from "node:child_process";
import { existsSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { operations } from "../../src/api/index.js";
import { usageLines } from "../../src/cli/index.js";
import { ADAPTER_CAPABILITIES } from "../../src/engine/index.js";
import { RERAIL_COMMANDS } from "../../src/harness/index.js";
import { CORE_PACKAGE, npmView, remoteCommit } from "./candidate-set.js";
import type { Sandbox } from "./sandbox.js";
import type { Host } from "./scripted-agent.js";

const REPOSITORY_ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..");

/** The skill every plugin carries under `plugins/<host>/skills/install` rather than under `skills/`. */
const PLUGIN_SKILL = "install";

/** A word of a command's name, or alternatives of one (`list|status`): lowercase, hyphens inside; not a flag, a placeholder, an optional or a note. */
const NAME_WORD = /^[a-z][a-z-]*(\|[a-z][a-z-]*)*$/u;

/** The words after `rerail`, without a leading `--profile <name>`, which the usage text writes bracketed or bare. */
function withoutProfile(words: string[]): string[] {
  if (words[0] === "[--profile" && words[1] === "<name>]") return words.slice(2);
  return words[0] === "--profile" ? words.slice(2) : words;
}

/**
 * The command keys of one usage line. `rerail remote list|status [--json]` is `remote list` and `remote status`;
 * `rerail packs [list]` is `packs`; `rerail events experimental: …` is `events`.
 */
function commandKeys(line: string): string[] {
  const [program, ...words] = line.trim().split(/\s+/u);
  if (program !== "rerail") return [];
  const rest = withoutProfile(words);
  const end = rest.findIndex((word) => !NAME_WORD.test(word));
  const name = end === -1 ? rest : rest.slice(0, end);
  if (name.length === 0) return [];
  return name.reduce<string[]>((keys, word) => keys.flatMap((key) => word.split("|").map((alternative) => (key === "" ? alternative : `${key} ${alternative}`))), [""]);
}

/** The command keys of usage lines (`rerail …`, indented or not), sorted, one per subcommand. */
export function commandsOfUsage(lines: readonly string[]): string[] {
  return [...new Set(lines.map((line) => line.trim()).filter((line) => line.startsWith("rerail ")).flatMap(commandKeys))].sort();
}

/** The CLI commands the checkout's usage text documents, sorted, one key per subcommand (`daemon start`, `remote list`). */
export function cliCommands(): string[] {
  return commandsOfUsage(usageLines());
}

/** The skills with a `SKILL.md` under `skills/`, plus the plugins' install skill. */
export function skills(): string[] {
  const root = join(REPOSITORY_ROOT, "skills");
  const names = readdirSync(root, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && existsSync(join(root, entry.name, "SKILL.md")))
    .map((entry) => entry.name);
  return [...new Set([...names, PLUGIN_SKILL])].sort();
}

/** The names of the slash commands the hosts register. */
export function slashCommands(): (typeof RERAIL_COMMANDS)[number]["name"][] {
  return RERAIL_COMMANDS.map((command) => command.name);
}

/** The daemon's HTTP routes as `<METHOD> <path>`. The operation table already holds the repository operations. */
export function routes(): string[] {
  return [...new Set(operations.map((operation) => `${operation.method} ${operation.path}`))].sort();
}

/** The hosts the engine has an adapter capability profile for. */
export function hosts(): string[] {
  return Object.keys(ADAPTER_CAPABILITIES);
}

// What the installed candidate ships, read from its own inventory, never by probing a behaviour: the CLI commands its
// `rerail help` documents, and the slash-command files its set-up registered for a coding agent. And what today's
// `latest` shipped, read from its release tag's source (`v<version>`, fetched from `origin` when the checkout lacks it).
//
// The generated journeys run from `main` against a candidate that may be older (the packs' promotion and a rerun by
// hand test core's `next`). An item `main` has that the candidate lacks is skipped as "not in <version>", unless today's
// `latest` had it: then the candidate lost it, and that fails as a regression.

const run = promisify(execFile);

/** The CLI commands the installed candidate documents: the command keys of its own `rerail help`. */
export async function candidateCommands(sandbox: Pick<Sandbox, "rerail">): Promise<string[]> {
  const help = await sandbox.rerail(["help"]);
  if (help.status !== 0) throw new Error(`rerail help exited ${help.status}\n${help.stdout}\n${help.stderr}`);
  return commandsOfUsage(help.stdout.split(/\r?\n/u));
}

/** Where set-up registers a host's slash commands under the home, and how a file there is named. */
const SLASH_FOLDERS: Record<Host, { folder: string[]; name: (entry: { name: string; isFile(): boolean; isDirectory(): boolean }) => string | undefined }> = {
  "claude-code": { folder: [".claude", "commands"], name: (entry) => (entry.isFile() && entry.name.endsWith(".md") ? entry.name.slice(0, -".md".length) : undefined) },
  cursor: { folder: [".cursor", "commands"], name: (entry) => (entry.isFile() && entry.name.endsWith(".md") ? entry.name.slice(0, -".md".length) : undefined) },
  codex: { folder: [".codex", "skills"], name: (entry) => (entry.isDirectory() ? entry.name : undefined) },
};

/** The slash commands the candidate's set-up registered for `host` in the sandbox's home: Rerail's, `rerail` and `rerail-*`. */
export function candidateSlashCommands(sandbox: Pick<Sandbox, "home">, host: Host): string[] {
  const { folder, name } = SLASH_FOLDERS[host];
  const path = join(sandbox.home, ...folder);
  if (!existsSync(path)) return [];
  return readdirSync(path, { withFileTypes: true }).map(name).filter((each): each is string => each !== undefined && /^rerail(?:-[a-z-]+)?$/u.test(each)).sort();
}

/** What today's `latest` release shipped: its version, its CLI commands and its slash commands. */
export interface ReleaseInventory {
  version: string;
  commands: string[];
  slashCommands: string[];
}

/** The usage lines a release's source spells out: each `"  rerail …"` string literal. */
export function usageLiterals(source: string): string[] {
  return [...source.matchAll(/"( {2}rerail [^"\\]*(?:\\.[^"\\]*)*)"/gu)].map((match) => match[1]!.replaceAll('\\"', '"'));
}

/** The slash commands a release's `src/harness/rerail-commands.ts` lists: each `name: "rerail…"`. */
export function slashCommandNames(source: string): string[] {
  return [...new Set([...source.matchAll(/\bname:\s*"(rerail(?:-[a-z-]+)?)"/gu)].map((match) => match[1]!))].sort();
}

/** The file at `path` in `commit`, or "" when the commit has none. */
async function sourceAt(commit: string, path: string): Promise<string> {
  try {
    return (await run("git", ["show", `${commit}:${path}`], { cwd: REPOSITORY_ROOT, maxBuffer: 64 * 1024 * 1024 })).stdout;
  } catch (error) {
    if (/does not exist|exists on disk, but not in/u.test(String((error as { stderr?: unknown }).stderr ?? error))) return "";
    throw error;
  }
}

let latest: Promise<ReleaseInventory> | undefined;

/**
 * Today's `latest` core and what it shipped, read from its tag's source: the usage lines of `src/cli/cli.ts`,
 * `src/cli/usage/usage.ts` and `src/cli/engine-cli.ts`, and the slash commands of `src/harness/rerail-commands.ts`.
 * Read once per process. Fails when it cannot be read, so a regression never reads as an item the release never had.
 */
export function latestInventory(): Promise<ReleaseInventory> {
  latest ??= (async () => {
    const version = (await npmView(CORE_PACKAGE))?.["dist-tags"].latest;
    if (version === undefined) throw new Error(`npm has no latest ${CORE_PACKAGE}, so what today's release shipped cannot be read`);
    const commit = await remoteCommit(REPOSITORY_ROOT, `refs/tags/v${version}`);
    const usage = (await Promise.all(["src/cli/cli.ts", "src/cli/usage/usage.ts", "src/cli/engine-cli.ts"].map((path) => sourceAt(commit, path)))).flatMap(usageLiterals);
    const commands = commandsOfUsage(usage);
    const slashCommands = slashCommandNames(await sourceAt(commit, "src/harness/rerail-commands.ts"));
    if (commands.length === 0 || slashCommands.length === 0) throw new Error(`v${version}'s source (${commit}) lists no ${commands.length === 0 ? "usage line" : "slash command"}: its layout changed, and candidate-inventory.ts must read it anew`);
    return { version, commands, slashCommands };
  })();
  return latest;
}

/**
 * Why `item` (a CLI command or a slash command, as `kind` says), which `main` has, is not checked on the candidate
 * `candidateVersion`, which lacks it: "not in <version>". Throws instead when today's `latest` had it: the candidate lost
 * what users have, a regression.
 */
export async function notShippedReason(kind: "command" | "slash command", item: string, candidateVersion: string, inventory: () => Promise<ReleaseInventory> = latestInventory): Promise<string> {
  const released = await inventory();
  const had = kind === "command" ? released.commands : released.slashCommands;
  const label = kind === "command" ? `rerail ${item}` : `/${item}`;
  if (had.includes(item)) throw new Error(`regression: ${label} is in ${released.version}, today's latest, and not in the candidate ${candidateVersion}`);
  return `${label} is not in ${candidateVersion}`;
}
