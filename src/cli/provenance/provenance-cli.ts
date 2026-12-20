import { realpathSync } from "node:fs";
import { resolve } from "node:path";
import { daemonEndpoint, findRunningDaemon, olderDaemonMessage, type DaemonEndpoint } from "../../runtime/daemon-control.js";
import { hasHelpFlag, isHelpAction, writeCommandUsage } from "../usage/usage.js";

const REQUEST_TIMEOUT_MS = 10_000;

const USAGE = [
  "Usage: rerail provenance claim [--session <id>] [--agent <id>] [--until <epoch-ms>] <path>...",
  "       rerail provenance dispatch --session <id> [--by <session-id>] [--by-agent <id>]",
  "The session defaults to RERAIL_SESSION_ID, which Rerail sets in the shell of a Claude Code or Pi agent.",
].join("\n");

export interface ProvenanceCliOptions {
  home: string;
  env?: NodeJS.ProcessEnv;
  cwd?: string;
  stdout?: Pick<NodeJS.WriteStream, "write">;
}

interface Parsed {
  readonly values: ReadonlyMap<string, string>;
  readonly positionals: readonly string[];
}

/** `--name value` pairs and the arguments left; a `--name` with no value, or one not in `known`, is refused. */
function parse(args: readonly string[], known: ReadonlySet<string>): Parsed {
  const values = new Map<string, string>();
  const positionals: string[] = [];
  for (let index = 0; index < args.length; index++) {
    const argument = args[index]!;
    if (!argument.startsWith("--")) {
      positionals.push(argument);
      continue;
    }
    const value = args[index + 1];
    if (!known.has(argument) || value === undefined || value.startsWith("--")) throw new Error(USAGE);
    values.set(argument, value);
    index++;
  }
  return { values, positionals };
}

/** The session `--session` names, else the one the agent's shell carries. */
function sessionOf(parsed: Parsed, option: string, env: NodeJS.ProcessEnv): string {
  const session = (parsed.values.get(option) ?? env.RERAIL_SESSION_ID)?.trim();
  if (!session) throw new Error(`No session: pass ${option} or run this from an agent's shell, which sets RERAIL_SESSION_ID.\n\n${USAGE}`);
  return session;
}

/** A path as the engine names a file it reads: absolute, through its links where it exists. */
function absolute(cwd: string, path: string): string {
  const full = resolve(cwd, path);
  try {
    return realpathSync(full);
  } catch {
    return full;
  }
}

async function targetDaemon(home: string): Promise<DaemonEndpoint> {
  const daemon = await findRunningDaemon(home);
  if (daemon === undefined) throw new Error("Rerail is not running. Start it with rerail daemon start.");
  if (daemon.status === "older") throw new Error(olderDaemonMessage(daemon.state));
  return daemonEndpoint(daemon.state);
}

async function put<T>(base: DaemonEndpoint, path: string, body: unknown): Promise<T> {
  const response = await base.fetch(new URL(path, base.url), {
    signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS),
    method: "PUT",
    headers: { ...base.headers, "content-type": "application/json" },
    body: JSON.stringify(body),
  });
  const payload = await response.json() as T | { error?: string; message?: string };
  if (!response.ok) {
    const error = payload as { error?: string; message?: string };
    throw new Error(error.message === undefined ? `Rerail API request failed (${response.status})` : `${error.error ?? "request-failed"}: ${error.message}`);
  }
  return payload as T;
}

/**
 * `rerail provenance claim` records that an agent wrote files a program wrote for it (`provenance_claims_add`);
 * `rerail provenance dispatch` records the agent that started a session (`provenance_dispatch`).
 */
export async function runProvenanceCommand(args: readonly string[], options: ProvenanceCliOptions): Promise<number> {
  const env = options.env ?? process.env;
  const stdout = options.stdout ?? process.stdout;
  const [verb, ...rest] = args;
  if (isHelpAction(verb)) return writeCommandUsage("provenance", undefined, stdout);
  if (verb === "claim") {
    if (hasHelpFlag(rest)) return writeCommandUsage("provenance", "claim", stdout);
    const parsed = parse(rest, new Set(["--session", "--agent", "--until"]));
    if (parsed.positionals.length === 0) throw new Error(USAGE);
    const until = parsed.values.get("--until");
    if (until !== undefined && !/^\d+$/.test(until)) throw new Error(`--until takes epoch milliseconds.\n\n${USAGE}`);
    const agentId = parsed.values.get("--agent");
    const cwd = options.cwd ?? process.cwd();
    const body = {
      sessionId: sessionOf(parsed, "--session", env),
      ...(agentId === undefined ? {} : { agentId }),
      paths: parsed.positionals.map(path => absolute(cwd, path)),
      ...(until === undefined ? {} : { until: Number(until) }),
    };
    const { claims } = await put<{ claims: number }>(await targetDaemon(options.home), "/api/provenance/claims", body);
    stdout.write(`Recorded ${claims} ${claims === 1 ? "file" : "files"}.\n`);
    return 0;
  }
  if (verb === "dispatch") {
    if (hasHelpFlag(rest)) return writeCommandUsage("provenance", "dispatch", stdout);
    const parsed = parse(rest, new Set(["--session", "--by", "--by-agent"]));
    const sessionId = parsed.values.get("--session")?.trim();
    if (!sessionId || parsed.positionals.length > 0) throw new Error(USAGE);
    const byAgent = parsed.values.get("--by-agent");
    const body = { sessionId, by: { sessionId: sessionOf(parsed, "--by", env), ...(byAgent === undefined ? {} : { agentId: byAgent }) } };
    await put(await targetDaemon(options.home), "/api/provenance/dispatch", body);
    stdout.write(`Recorded who started ${sessionId}.\n`);
    return 0;
  }
  throw new Error(USAGE);
}
