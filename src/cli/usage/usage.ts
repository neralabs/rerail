import { readFileSync } from "node:fs";
import { join } from "node:path";
import { PACKAGE_ROOT as packageRoot } from "../../engine/package-root.js";
import { internalTesting } from "../../engine/internal-testing.js";

export const ENGINE_USAGE = [
  "  rerail engine dump --rule <file>... [--clause <id>] [--fused] [--setplan]   experimental: rerail engine needs RERAIL_EXPERIMENTAL_ENGINE_TOOLS=1",
  "  rerail engine asm <file.rir>",
  "  rerail engine sql <store.sqlite> <request.json>",
];

export interface PackageManifest {
  name: string;
  version: string;
}

export function packageManifest(root: string): PackageManifest {
  const value = JSON.parse(readFileSync(join(root, "package.json"), "utf8")) as Record<string, unknown>;
  if (typeof value.name !== "string" || typeof value.version !== "string") {
    throw new TypeError(`Invalid Rerail package manifest: ${join(root, "package.json")}`);
  }
  return { name: value.name, version: value.version };
}

/** The text `rerail help` prints, and what every refused command appends. */
export function usage(): string {
  return [
    "Usage:",
    "  rerail setup [--answer <answer>] [--allow-sessions] [--repo <dir>] [--agents omp,pi,claude-code,codex,cursor|none] [--repository] [--port <n>] [--json] [--relay] [--database <file>]",
    "  rerail install [--root <package>] [--agents <list>] [--remove [--keep-data | --delete-data]] [--dry-run]",
    "  rerail install --refresh",
    "  rerail start [--repo <dir>] [--repository] [--agents <list>|none] [--answer <answer>] [--json] [--relay] [--database <file>] [--cursor-cloud]",
    "  rerail stop [<host> [<session-id>]] [--repo <dir>] [--repository] [--database <file>]",
    "  rerail state [--set-up | --never-started] [--repo <dir>] [--database <file>]",
    "  rerail status",
    "  rerail version",
    "  rerail daemon start [--dev] [--port <port>] [--host <host>] [--allow-remote] [--public-host <name,...>] [--tls-cert <pem> --tls-key <pem>] [--insecure-http] [--workspace-root <dir>] [--open]",
    "  rerail daemon stop",
    "  rerail session [<host> [<session-id>]] [--open]",
    "  rerail manage [--print]",
    "  rerail seed",
    "  rerail reset",
    "  rerail scrub",
    "  rerail packs [list]",
    "  rerail packs add <id[@version] | package[@version] | tarball | folder>...",
    "  rerail packs remove <id | package>...",
    "  rerail packs update",
    "  rerail packs recommend [--repo <dir>]",
    "  rerail packs calibrate [--repo <dir>] [--dry-run] [--json]",
    "  rerail config check [--json] [--rules-ref <ref>] [--no-rules] [--repo <dir>]",
    "  rerail config resolve [--json] [--rules-ref <ref>] [--repo <dir>] [--channel <latest|next|canary>]",
    "  rerail config install [--prefix <dir>] [--json] [--rules-ref <ref>] [--repo <dir>] [--channel <latest|next|canary>]",
    "  rerail config migrate [--dry-run] [--every-scanner-updated] [--add-home-packs] [--repo <dir>]",
    "  rerail migrate [--apply | --dry-run | --check] [--repository-files] [--json] [--repo <dir>] [--only <step>[,<step>]] [--choose <question>=<answer>] [--all-repositories]",
    "  rerail rules export [--output <rules.json>]",
    "  rerail rules import <rules.json> [--replace]",
    "  rerail rules show <rule id> [--repo <dir>]",
    "  rerail rules test <draft.json | rule.json | rule.rerail> [--repo <dir>] [--json]",
    "  rerail rules add <draft.json | rule.rerail> [--repo <dir>]",
    "  rerail rules evidence [--repo <dir>] [--days <n>] [--limit <n>] [--json]",
    "  rerail rules move [--repo <dir>] [--rule <id>] [--remove-local [--force]] [--all] [--no-prompt]",
    "  rerail rules migrate [--apply | --dry-run | --check] [--repository-files] [--json] [--repo <dir>]",
    "  rerail show-me [--cleanup] [--repo <dir>] [--json]",
    "  rerail feedback <rule-id> <reason>",
    "  rerail feedback list [--rule <rule-id>]",
    "  rerail support-bundle [--session <id>] [--repo <dir>] [--output <file>] [--json]",
    "  rerail settings --session <id> [--scope repository|touched-files|ai-output] [--mode log|steer] [--json]",
    "  rerail provenance claim [--session <id>] [--agent <id>] [--until <epoch-ms>] <path>...",
    "  rerail provenance dispatch --session <id> [--by <session-id>] [--by-agent <id>]",
    "  rerail update",
    "  rerail update check [--channel <tag>]",
    "  rerail update status",
    "  rerail update --channel <tag>",
    "",
    internalTesting(`Not part of the ${packageManifest(packageRoot).version} release:`),
    "  rerail scan --session <id> [--scope repository|git-diff] [--wait] [--json]   experimental: the daemon needs RERAIL_EXPERIMENTAL_REPOSITORY_SCAN=1",
    "  rerail scan [--repo <dir>] [--scope repository|git-diff] [--base <ref>] [--revision <commit-or-tree> --analysis-scope <name>] [--rules-ref <ref>] [--channel <latest|next|canary>] [--pack <id>]... [--rr <file>]... [--path <p>]... [--paths-from <file>] [--json] [--fail-on-violations] [--no-send]",
    "  rerail scope delete <name> [--store <file>]",
    "  rerail scope stores",
    "  rerail scope retire-store <identity>",
    "  rerail remote add <url> [--name <name>] [--label <machine label>] (--token-stdin | --token-file <file>) [--no-content]   experimental: add and push need RERAIL_EXPERIMENTAL_REMOTE_SINK=1",
    "  rerail remote list|status [--json]",
    "  rerail remote remove <name|url>",
    "  rerail remote push [--json]",
    "  rerail remote exclude|include [--repo <dir>]",
    ...ENGINE_USAGE,
    "  rerail settings --session <id> --steer-strategy message|rewind|subagent   experimental: takes effect with RERAIL_EXPERIMENTAL_STEER_STRATEGIES=1",
    "  rerail merge-assist [status|on|off|scan|conflicts|dismiss <conflict-id>] [--repo <dir>] [--json]   experimental: needs RERAIL_EXPERIMENTAL_MERGE_ASSIST=1",
    "  rerail merge-assist settings [--hook-command '<json argv>' | --no-hook] [--hook-timeout <seconds>] [--repo <dir>] [--json]   experimental: needs RERAIL_EXPERIMENTAL_MERGE_ASSIST=1",
    "  rerail [--profile <name>] events   experimental: needs RERAIL_EXPERIMENTAL_EVENT_STREAM=1",
    "  rerail [--profile <name>] activate --file <profile.jws> --trust-root <roots.json>   experimental: activate, activation, profile select and --profile need RERAIL_EXPERIMENTAL_ACTIVATION_PROFILES=1",
    "  rerail [--profile <name>] activate --code <code> --activation-url <url> --trust-root <roots.json>",
    "  rerail [--profile <name>] activation request --deployment <id> --output <file>",
    "  rerail [--profile <name>] profile [status|select|remove]",
    "  rerail --profile <name> update [check [--channel <tag>]]",
  ].join("\n");
}

/**
 * Each command line of `usage()` without its indent, one per `rerail …` line. The public list of commands the
 * journeys check against, so it cannot drift from what `rerail help` prints.
 */
export function usageLines(): string[] {
  return usage().split("\n").filter(line => line.startsWith("  rerail ")).map(line => line.trim());
}

/** Whether `argument` asks for command help (`--help` or `-h`). */
export function isHelpFlag(argument: string | undefined): boolean {
  return argument === "--help" || argument === "-h";
}

/** Whether `args` asks for command help (`--help` or `-h`). */
export function hasHelpFlag(args: readonly string[]): boolean {
  return args.some(isHelpFlag);
}

/** Whether `argument` is a help flag or the `help` subcommand word. */
export function isHelpAction(argument: string | undefined): boolean {
  return isHelpFlag(argument) || argument === "help";
}

const PROFILE_PREFIX = "rerail [--profile <name>] ";

/** Remainder of a `usageLines()` entry after `rerail <command>` (or with `[--profile <name>]`), or undefined. */
function commandLineRest(line: string, command: string, allowProfilePrefix: boolean): string | undefined {
  const direct = `rerail ${command}`;
  if (line === direct || line.startsWith(`${direct} `)) return line.slice(direct.length).trimStart();
  if (!allowProfilePrefix) return undefined;
  const profiled = `${PROFILE_PREFIX}${command}`;
  if (line === profiled || line.startsWith(`${profiled} `)) return line.slice(profiled.length).trimStart();
  return undefined;
}

/** Whether the leading subcommand token (or bracketed / pipe-separated group) of `rest` names `subcommand`. */
function subcommandMatches(rest: string, subcommand: string): boolean {
  if (rest === "") return false;
  const close = rest.indexOf("]");
  const group = rest.startsWith("[") && close !== -1 ? rest.slice(1, close) : rest.split(" ")[0]!;
  return group.split("|").some(alternative => alternative.trim().split(" ")[0] === subcommand);
}

/**
 * The lines of `rerail help` for `command` (or its `subcommand`), formatted as `Usage:\n  ...`, so per-command
 * `--help` output cannot drift from `rerail help`.
 */
export function commandUsage(command: string, subcommand?: string): string {
  const all = usageLines();
  const direct = all.filter(line => commandLineRest(line, command, false) !== undefined);
  const allowProfilePrefix = direct.length === 0;
  const matchingCommand = allowProfilePrefix ? all.filter(line => commandLineRest(line, command, true) !== undefined) : direct;
  const lines = subcommand === undefined
    ? matchingCommand
    : matchingCommand.filter(line => {
      const rest = commandLineRest(line, command, allowProfilePrefix);
      return rest !== undefined && subcommandMatches(rest, subcommand);
    });
  return lines.length === 0 ? usage() : ["Usage:", ...lines.map(line => `  ${line}`)].join("\n");
}

/** Writes `commandUsage(command, subcommand)` to `stdout` and returns exit code 0. */
export function writeCommandUsage(
  command: string,
  subcommand?: string,
  stdout: { write(text: string): unknown } = process.stdout,
): number {
  stdout.write(`${commandUsage(command, subcommand)}\n`);
  return 0;
}
