import { readFileSync, realpathSync } from "node:fs";
import { join, posix, win32 } from "node:path";
import { z } from "zod";
import { ENTRY_POINTS } from "../engine/package-root.js";
import { readTomlTrees, type TomlValue } from "../engine/catalog/lint-config/formats/lint-config-formats.js";
import { andList } from "../harness/setup-screens.js";
import { CODEX_HOOK_EVENTS, generatedHookTarget } from "./harness-registration.js";

/**
 * Codex runs a hook from `hooks.json` only once the person trusts it in `/hooks`, which records the trust in Codex's
 * `config.toml` under `[hooks.state.'<hooks.json path>:<event>:<group index>:<handler index>']` as `trusted_hash`, and
 * a hook turned off there as `enabled = false`. Until then Rerail's hooks never run, so nothing records and nothing
 * Rerail runs can say so; `rerail status` reads it here.
 */

/** Rerail's Codex hooks, by the event `hooks.json` holds them under, and those of them Codex does not run. */
export interface CodexHookTrust {
  /** Every event `hooks.json` holds a hook of Rerail's under. */
  readonly registered: readonly string[];
  /** Hooks with no trust recorded: Codex runs none of them until the person trusts them. */
  readonly untrusted: readonly string[];
  /** Hooks the person turned off in `/hooks` (`enabled = false`). */
  readonly off: readonly string[];
}

/** Where one of Rerail's hooks sits in `hooks.json`: Codex's state key names it by these. */
interface HookPosition {
  readonly event: string;
  readonly group: number;
  readonly handler: number;
}

/** The trust state of one hook as Codex keys it in `config.toml`. */
interface HookState {
  readonly path: string;
  readonly label: string;
  readonly group: number;
  readonly handler: number;
  readonly trusted: boolean;
  readonly off: boolean;
}

/** Codex's name for an event in its state keys (`hook_event_key_label`): `SessionStart` is `session_start`. */
function eventLabel(event: string): string {
  return event.replace(/(?<!^)[A-Z]/gu, letter => `_${letter}`).toLowerCase();
}

/**
 * The parts of `hooks.json` Codex counts a hook's indexes by: each event's array of groups, each group's array of
 * handlers. A group or handler of another shape still takes its index, so each is read on its own.
 */
const codexHooksFile = z.object({ hooks: z.record(z.string(), z.unknown()).optional() });
const hookGroup = z.object({ hooks: z.array(z.unknown()) });
const commandHandler = z.object({ command: z.string() });

/** Each of Rerail's hooks in the `hooks.json` text, at the indexes Codex counts it by; undefined when the text is not JSON. */
function rerailHookPositions(hooksText: string, platform: NodeJS.Platform): HookPosition[] | undefined {
  let value: unknown;
  try {
    value = JSON.parse(hooksText);
  } catch {
    return undefined;
  }
  const hooks = codexHooksFile.safeParse(value).data?.hooks ?? {};
  const positions: HookPosition[] = [];
  for (const event of CODEX_HOOK_EVENTS) {
    const groups = hooks[event];
    if (!Array.isArray(groups)) continue;
    groups.forEach((group: unknown, groupIndex) => {
      hookGroup.safeParse(group).data?.hooks.forEach((handler, handlerIndex) => {
        const command = commandHandler.safeParse(handler).data?.command;
        if (command !== undefined && generatedHookTarget(command, ENTRY_POINTS.codexHook, platform) !== undefined) {
          positions.push({ event, group: groupIndex, handler: handlerIndex });
        }
      });
    });
  }
  return positions;
}

/**
 * Each hook state in the `config.toml` text; undefined when Rerail cannot read the file as TOML, so a file it misreads
 * never reads as one with no trust. Codex's `trusted_hash` is a hash over a normalized TOML form of the hook
 * (`hook_hash` in Codex's hooks discovery) that Rerail cannot recompute reliably, so any recorded hash counts as
 * trusted: a hook trusted before its command changed reads as trusted here, and Codex asks again itself.
 */
function hookStates(configText: string): HookState[] | undefined {
  let state: ReadonlyMap<string, TomlValue> | undefined;
  try {
    state = readTomlTrees(configText, ["hooks.state"], "1.1").trees.get("hooks.state");
  } catch {
    return undefined;
  }
  const states: HookState[] = [];
  for (const [key, value] of state ?? []) {
    const parts = /^(.+):([a-z_]+):(\d+):(\d+)$/su.exec(key);
    if (parts === null || !(value instanceof Map)) continue;
    const enabled = value.get("enabled");
    states.push({
      path: parts[1]!, label: parts[2]!, group: Number(parts[3]), handler: Number(parts[4]),
      trusted: typeof value.get("trusted_hash") === "string",
      off: typeof enabled === "object" && "scalar" in enabled && enabled.scalar === "false",
    });
  }
  return states;
}

/** Whether `a` and `b` name the same file: on Windows in any letter case, either slash, with or without `\\?\`. */
function sameFile(a: string, b: string, platform: NodeJS.Platform): boolean {
  if (platform !== "win32") return posix.normalize(a) === posix.normalize(b);
  const plain = (path: string): string => win32.normalize(path.replace(/^[\\/]{2}\?[\\/]/u, "")).toLowerCase();
  return plain(a) === plain(b);
}

/**
 * Which of Rerail's hooks in `hooksText` (Codex's `hooks.json`, which Codex names by any of `hooksFiles`) Codex does
 * not run by `configText` (its `config.toml`; undefined when it is missing or unreadable, so nothing is trusted).
 * Undefined when `hooks.json` holds none of Rerail's hooks, or either file is not read.
 */
export function codexHookTrust(
  hooksFiles: readonly string[], hooksText: string, configText: string | undefined, platform: NodeJS.Platform,
): CodexHookTrust | undefined {
  const positions = rerailHookPositions(hooksText, platform);
  if (positions === undefined || positions.length === 0) return undefined;
  const states = configText === undefined ? [] : hookStates(configText);
  if (states === undefined) return undefined;
  const untrusted = new Set<string>();
  const off = new Set<string>();
  for (const position of positions) {
    const label = eventLabel(position.event);
    const own = states.filter(state => state.label === label && state.group === position.group && state.handler === position.handler
      && hooksFiles.some(file => sameFile(state.path, file, platform)));
    if (!own.some(state => state.trusted)) untrusted.add(position.event);
    if (own.some(state => state.off)) off.add(position.event);
  }
  return { registered: [...new Set(positions.map(position => position.event))], untrusted: [...untrusted], off: [...off] };
}

/** The text of `path`; undefined when it cannot be read. */
function readText(path: string): string | undefined {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return undefined;
  }
}

/**
 * What `rerail status` says when Codex, under the coding agent home `home`, runs none or only some of Rerail's hooks:
 * that it runs them once they are trusted, or once they are turned on again, and that `/hooks` in Codex is where.
 * When some are untrusted and others turned off, it names the untrusted ones: `/hooks` lists the others beside them.
 * Undefined when Codex runs them all, or when Rerail cannot tell.
 */
export function codexHookTrustLine(home: string, platform: NodeJS.Platform = process.platform): string | undefined {
  const codex = join(home, ".codex");
  const hooksFile = join(codex, "hooks.json");
  const hooksText = readText(hooksFile);
  if (hooksText === undefined) return undefined;
  // Codex names hooks.json by the path it found it at; a Codex home reached through a link may be named either way.
  const names = [hooksFile];
  try {
    names.push(realpathSync.native(hooksFile));
  } catch {
    // The file was read just now; a path that cannot be resolved again is named as written.
  }
  const trust = codexHookTrust(names, hooksText, readText(join(codex, "config.toml")), platform);
  if (trust === undefined) return undefined;
  const untrusted = trust.untrusted.length > 0;
  const events = untrusted ? trust.untrusted : trust.off;
  if (events.length === 0) return undefined;
  const every = events.length === trust.registered.length;
  const one = events.length === 1;
  const named = `Rerail's ${andList(events)} ${one ? "hook" : "hooks"}`;
  const them = one ? "it" : "them";
  const missed = every ? "Rerail records nothing of Codex sessions" : "Rerail records Codex sessions only in part";
  return untrusted
    ? `Codex ${every ? "runs none of Rerail's hooks" : `does not run ${named}`} until you trust ${them}, so ${missed}. Open Codex and run /hooks to trust ${them}.`
    : `${every ? "Rerail's hooks are" : `${named} ${one ? "is" : "are"}`} turned off in Codex, so ${missed}. Open Codex and run /hooks to turn ${them} on.`;
}
