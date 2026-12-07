import { existsSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { spawnSync } from "../child-process.js";
import { launcherRecordedNode } from "./launcher-node.js";
import { REQUIRED_NODE_MAJOR } from "../package-root.js";
import { defaultRerailHome } from "../storage/rerail-home.js";
import { programOnPath } from "../system-programs.js";

function resolved(path: string): string | undefined {
  try {
    return realpathSync.native(path);
  } catch {
    return undefined;
  }
}

/**
 * The node set-up records for the hooks, the status line and the launcher: the one running, by a path its next
 * upgrade keeps. Homebrew runs node from its versioned keg (`<prefix>/Cellar/node/26.5.0/bin/node`), which
 * `brew upgrade` and its cleanup delete, so there the link Homebrew keeps to the same binary is recorded: `<prefix>/bin/node`,
 * or `<prefix>/opt/<formula>/bin/node` for a formula it does not link there, such as `node@24`. Both follow the formula
 * to its next version. Any other path is recorded as it is: a version manager (nvm, fnm, Volta) keeps each version in
 * a folder of its own, and a link it keeps follows whichever version a shell last chose, so once that folder goes the
 * recorded-first fallback runs `node` from PATH.
 */
export function pinnedNodePath(execPath: string = process.execPath): string {
  const keg = /^(.+)\/Cellar\/([^/]+)\/[^/]+\/bin\/node$/u.exec(execPath);
  const binary = keg === null ? undefined : resolved(execPath);
  if (keg === null || binary === undefined) return execPath;
  const links = [join(keg[1]!, "bin", "node"), join(keg[1]!, "opt", keg[2]!, "bin", "node")];
  return links.find(link => resolved(link) === binary) ?? execPath;
}

/**
 * The node this process started on, by the path its next upgrade keeps (`pinnedNodePath`), read as this module loads:
 * the binary is there then, and only while it is can its Homebrew link be told by where it leads.
 */
const STARTED_ON = pinnedNodePath();

/** How long a node may take to say its version (`runsRerail`): a start takes about 40 ms, seconds on a busy machine. */
const VERSION_ASK_MS = 10_000;

/** `v24.1.0`: what `node --version` prints, the major first. */
const NODE_VERSION = /^v(\d+)\./u;

/** The nodes that said they are Rerail's (`runsRerail`): one that did is not asked again while it is there. */
const answered = new Set<string>();

/** Whether this process said, on its error output, that it found no node to start its children with. */
let toldMissing = false;

/**
 * Whether the node at `path` starts and is one Rerail runs on (`REQUIRED_NODE_MAJOR` or newer), as `--version` says,
 * which it prints before any preload in NODE_OPTIONS runs.
 */
function runsRerail(path: string): boolean {
  if (answered.has(path)) return true;
  const asked = spawnSync(path, ["--version"], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"], timeout: VERSION_ASK_MS });
  const major = NODE_VERSION.exec(asked.stdout?.trim() ?? "")?.[1];
  if (asked.error !== undefined || major === undefined || Number.parseInt(major, 10) < REQUIRED_NODE_MAJOR) return false;
  answered.add(path);
  return true;
}

/** Where `nodeForChildren` looks for a node: this process's own, the path it started on, set-up's record, and PATH. */
export interface NodeSearch {
  readonly execPath: string;
  /** This process's node by the path its next upgrade keeps, read as it started (`pinnedNodePath`). */
  readonly startedOn: string;
  /** The Rerail home whose launcher records the node set-up ran on (`launcherRecordedNode`). */
  readonly home: string;
  /** The environment whose PATH is searched for `node` last. */
  readonly env: NodeJS.ProcessEnv;
}

/** The node a child is started with, or why there is none: a sentence that says what to do. */
export type NodeForChildren = { readonly node: string } | { readonly missing: string };

/**
 * The node this process starts its Node children with: its own while its binary is there, else, once an upgrade of
 * Node has removed it (Homebrew's cleanup deletes the versioned keg a daemon runs from), the first of these that is
 * there and runs Rerail's Node (`runsRerail`): the path this process started on by the link its upgrade keeps
 * (`pinnedNodePath`), the node the `rerail` launcher records (`launcherRecordedNode`), then `node` from PATH, as the
 * launcher and hooks fall back to it. Without one, every child would fail to start with `spawn … ENOENT` until the
 * process restarts; the answer says so and what to do instead, and the first such answer goes to this process's error
 * output (`daemon.log` in the daemon).
 */
export function nodeForChildren(
  search: NodeSearch = { execPath: process.execPath, startedOn: STARTED_ON, home: defaultRerailHome(), env: process.env },
): NodeForChildren {
  if (existsSync(search.execPath)) return { node: search.execPath };
  const candidates = [...new Set([search.startedOn, launcherRecordedNode(search.home), programOnPath("node", { env: search.env })])]
    .filter((path): path is string => path !== undefined && path !== search.execPath && existsSync(path));
  const node = candidates.find(runsRerail);
  if (node !== undefined) return { node };
  const tried = candidates.length === 0 ? "no other node was found in its place" : `none of ${candidates.join(", ")} runs as Node ${REQUIRED_NODE_MAJOR} or newer in its place`;
  const missing = `the Node this Rerail process runs on, ${search.execPath}, is gone, as an upgrade of Node removes the version it replaced, and ${tried}. Put Node ${REQUIRED_NODE_MAJOR} or newer first on PATH, run rerail install --refresh, then rerail daemon stop: the daemon starts again on that Node with a coding agent's next event, or with rerail daemon start`;
  if (!toldMissing) {
    toldMissing = true;
    process.stderr.write(`rerail: ${missing}\n`);
  }
  return { missing };
}
