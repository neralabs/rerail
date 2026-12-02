import { resolve } from "node:path";
import { ADAPTER_CAPABILITIES, type CallEffect, type RerailHost } from "../engine/adapter-contract.js";
import type { Shell } from "../engine/command-line.js";

/**
 * What the adapters share in reading a tool call's input (docs/attribution-registry.md, "Harness boundary"): the files
 * an edit tool's input names, in the forms the coding agents write them, and the command a shell tool's input runs.
 * Each adapter keeps its own table of which of its tools edit, run commands, read or dispatch; only the input formats,
 * which several agents share (OMP's `[path#TAG]` hashline headers, the `apply_patch` envelope Codex and OMP use), live here.
 */

/** Keys under which an edit tool's input names the files it writes, or carries a patch that names them. */
const PATH_LIKE_KEY = /^(?:path|paths|file|filename|file_path|filePath|notebook_path|patch|input|command)$/u;

/** Each string in `value`: itself, an array's items, or an object's values under a path-like key, deeply. */
function strings(value: unknown, output: string[]): void {
  if (typeof value === "string") output.push(value);
  else for (const item of nestedValues(value)) strings(item, output);
}

/** What `strings` looks in: an array's items, or an object's values under a path-like key. */
function nestedValues(value: unknown): unknown[] {
  if (Array.isArray(value)) return value;
  if (value === null || typeof value !== "object") return [];
  return Object.entries(value).filter(([key]) => PATH_LIKE_KEY.test(key)).map(([, item]) => item);
}

/** The files a patch in `text` names: OMP's hashline headers, and `apply_patch`'s file lines. */
function patchPaths(text: string): string[] {
  return [
    ...[...text.matchAll(/^\[([^#\r\n]+)#[0-9A-F]{4}\]$/gmu)].map(match => match[1]!),
    ...[...text.matchAll(/^\*\*\* (?:Add File|Update File|Delete File|Move to): ([^\r\n]+)$/gmu)].map(match => match[1]!),
  ];
}

/**
 * The paths an edit tool's input names, as written: each single-line string under a path-like key, or the files a patch
 * in one names. Blank, multi-line and NUL-bearing strings name nothing.
 */
export function namedPaths(input: unknown): string[] {
  const candidates: string[] = [];
  strings(input, candidates);
  const paths = candidates.flatMap(candidate => {
    const patched = patchPaths(candidate);
    return patched.length > 0 ? patched : [candidate];
  });
  return [...new Set(paths.filter(path => path.trim() !== "" && !/[\0\r\n]/u.test(path)))];
}

/**
 * An edit tool's call: the files its input names, each absolute from `folder`; one that names none may write anything.
 * Every path is resolved, absolute ones too, so a path takes the platform's form: on Windows `/abs/b.py` from `D:\repo`
 * is `D:\abs\b.py`, the path the checkout's watcher reports.
 */
export function editEffect(input: unknown, folder: string): CallEffect {
  const files = namedPaths(input).map(path => resolve(folder, path));
  return files.length > 0 ? { kind: "edit", files } : { kind: "other" };
}

/** A shell tool's call: the command its input runs (`command`), in `shell`; one with no command may run anything. */
export function commandEffect(input: unknown, shell: Shell, background = false): CallEffect {
  const command = input !== null && typeof input === "object" && "command" in input ? input.command : undefined;
  return typeof command === "string" && command.trim() !== "" ? { kind: "command", command, shell, background } : { kind: "other" };
}

/** The shell `host` runs its commands in here: its Windows shell on Windows, a POSIX shell everywhere else. */
export function hostShell(host: RerailHost, platform: NodeJS.Platform = process.platform): Shell {
  return platform === "win32" ? ADAPTER_CAPABILITIES[host].windowsCommandShell : "posix";
}
