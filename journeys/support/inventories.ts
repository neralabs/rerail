/**
 * What the product ships, read from the product itself: the CLI commands, the skills, the slash commands, the
 * dashboard's API routes and the hosts with an adapter. The coverage check compares each list with what the
 * journeys declare they cover, so a new item that no journey exercises fails the check instead of shipping untested.
 */
import { existsSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { operations } from "../../src/api/index.js";
import { usageLines } from "../../src/cli/index.js";
import { ADAPTER_CAPABILITIES } from "../../src/engine/index.js";
import { RERAIL_COMMANDS } from "../../src/harness/index.js";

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

/** The CLI commands the usage text documents, sorted, one key per subcommand (`daemon start`, `remote list`). */
export function cliCommands(): string[] {
  return [...new Set(usageLines().flatMap(commandKeys))].sort();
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
