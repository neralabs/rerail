import type { ChildProcess } from "node:child_process";
import { mkdtemp, readFile, writeFile } from "node:fs/promises";
import { homedir, tmpdir } from "node:os";
import { delimiter, dirname, join } from "node:path";
import { spawn } from "../engine/child-process.js";
import { removeScratch } from "../engine/file-replace.js";
import { pathKey, programOnPath } from "../engine/system-programs.js";
import { formatDuration } from "./progress.js";

export interface CommandResult {
  stdout: string;
  stderr: string;
}

export interface CommandOptions {
  cwd?: string;
  env?: NodeJS.ProcessEnv;
  /**
   * Stops the command once it has run this long, failing with a `CommandTimeoutError`. By default it runs until it ends:
   * until its output closes, which a process it started can keep open after it exits.
   */
  timeoutMs?: number;
}

/** How many of a stopped command's last output lines its `CommandTimeoutError` keeps: npm's retries say why it hung. */
const TIMEOUT_OUTPUT_LINES = 5;

/**
 * A command `runCommand` stopped because it ran past its `timeoutMs`, with the last lines it printed (redacted), if
 * any.
 */
export class CommandTimeoutError extends Error {
  constructor(readonly command: string, readonly timeoutMs: number, readonly output = "", options?: ErrorOptions) {
    super(`${command} did not finish within ${formatDuration(timeoutMs)} and was stopped${output === "" ? "" : `; its last output:\n${output}`}`, options);
    this.name = "CommandTimeoutError";
  }
}

/** The last `TIMEOUT_OUTPUT_LINES` lines of `text` that are not blank. */
const lastLines = (text: string): string => text.split(/\r?\n/u).filter(line => line.trim() !== "").slice(-TIMEOUT_OUTPUT_LINES).join("\n");

/** How long a command stopped for running too long has to exit after SIGTERM before it is killed. */
export const KILL_GRACE_MS = 5_000;

/**
 * Stops `child` once it has run `timeoutMs`, calling `stopping` first: SIGTERM, then SIGKILL if it is still running
 * `KILL_GRACE_MS` later, since a command that ignores SIGTERM would otherwise never end. A child that has already
 * exited gets neither: only `stopping` can end the wait on its output. The function returned cancels both; with no
 * `timeoutMs` there is nothing to cancel.
 */
function stopAfter(child: ChildProcess, timeoutMs: number | undefined, stopping: () => void): () => void {
  if (timeoutMs === undefined) return () => {};
  let kill: NodeJS.Timeout | undefined;
  const term = setTimeout(() => {
    stopping();
    if (child.exitCode !== null || child.signalCode !== null) return;
    child.kill();
    kill = setTimeout(() => child.kill("SIGKILL"), KILL_GRACE_MS);
  }, timeoutMs);
  return () => {
    clearTimeout(term);
    clearTimeout(kill);
  };
}

export interface NpmOptions extends CommandOptions {
  /** The Node the result must serve: npm runs under it, so `npm rebuild` compiles for that Node's ABI. */
  node?: string;
}

export function cleanCommandError(text: string): string {
  return text.replace(/(:_(?:authToken|password)=)\S+/gu, "$1[REDACTED]").trim();
}

export async function runCommand(command: string, args: readonly string[], options: CommandOptions = {}): Promise<CommandResult> {
  const { promise, resolve: resolveCommand, reject } = Promise.withResolvers<CommandResult>();
  const child = spawn(command, [...args], {
    stdio: ["ignore", "pipe", "pipe"],
    ...(options.cwd === undefined ? {} : { cwd: options.cwd }),
    ...(options.env === undefined ? {} : { env: options.env }),
  });
  let stdout = "";
  let stderr = "";
  let timedOut = false;
  let exited = false;
  /** Reports the stop, and stops reading output that a process the command started may hold open for good. */
  const timeOut = (): void => {
    child.stdout.destroy();
    child.stderr.destroy();
    reject(new CommandTimeoutError(command, options.timeoutMs!, lastLines(cleanCommandError(stderr || stdout))));
  };
  const cancelStop = stopAfter(child, options.timeoutMs, () => {
    timedOut = true;
    if (exited) timeOut();
  });
  child.stdout.setEncoding("utf8");
  child.stderr.setEncoding("utf8");
  child.stdout.on("data", (chunk) => {
    stdout += chunk;
  });
  child.stderr.on("data", (chunk) => {
    stderr += chunk;
  });
  child.once("error", (error) => {
    cancelStop();
    reject(error);
  });
  // A command stopped for running too long is reported as soon as it exits: a process it started may still hold its
  // output open. For the same reason the deadline holds past "exit", until "close".
  child.once("exit", () => {
    exited = true;
    if (!timedOut) return;
    cancelStop();
    timeOut();
  });
  // Any other ends at "close", once the child's output is read to its end. "exit" can come first, and an answer taken
  // then can be missing what the child wrote last: on Linux, about one `npm view --json` in ten under load came back
  // empty, which the caller then read as JSON.
  child.once("close", (code, signal) => {
    cancelStop();
    if (timedOut) return;
    if (code === 0) {
      resolveCommand({ stdout, stderr });
      return;
    }
    const detail = cleanCommandError(stderr || stdout);
    const detailSuffix = detail.length === 0 ? "" : `: ${detail}`;
    reject(new Error(`${command} failed (${signal ?? code ?? "unknown"})${detailSuffix}`));
  });
  return await promise;
}

/** Windows has no `npm` executable a spawned Node can rely on; run the CLI script shipped next to `node`. */
export function windowsNpmCliPath(node: string = process.execPath): string {
  const inherited = process.env.npm_execpath;
  if (inherited !== undefined && /(?:^|[\\/])npm-cli\.js$/iu.test(inherited)) return inherited;
  return join(dirname(programOnPath(node) ?? process.execPath), "node_modules", "npm", "bin", "npm-cli.js");
}

/**
 * The environment in which `npm`, a `#!/usr/bin/env node` script, runs under `node` rather than whichever Node
 * PATH reaches first (nvm and Homebrew disagree routinely). A name PATH cannot resolve leaves the environment alone.
 * A compiled-Bun host only knows Node as the bare name `node`; the probe, the rebuild and the daemon spawn must still
 * agree on one binary, so the name is resolved once, to the program a spawn starts ({@link programOnPath}).
 */
export function environmentForNode(node: string, env: NodeJS.ProcessEnv = process.env): NodeJS.ProcessEnv {
  const executable = programOnPath(node, { env });
  if (executable === undefined) return env;
  const key = pathKey(env);
  const current = env[key];
  const bin = dirname(executable);
  return { ...env, [key]: current === undefined || current.length === 0 ? bin : `${bin}${delimiter}${current}` };
}

export type NpmRunner = (args: readonly string[], options?: NpmOptions) => Promise<CommandResult>;

const NPM_UNAUTHORIZED = /\bE401\b|\b401 Unauthorized\b/u;

/**
 * npm's own error code when it could not reach a registry at all; a failed install script reports its exit code instead.
 * npm 10 and later write `npm error code X`, earlier ones `npm ERR! code X`, and on Windows the line ends in `\r\n`.
 */
const NPM_UNREACHABLE = /\bnpm (?:error|ERR!) code (ECONNREFUSED|ENOTFOUND|EAI_AGAIN|ETIMEDOUT|ECONNRESET|ENETUNREACH|EHOSTUNREACH|ERR_SOCKET_TIMEOUT)\r?$/mu;
/** A registry that accepts the connection and never answers: npm's code is then only `FETCH_ERROR`. */
const NPM_TIMEOUT = /\bnpm (?:error|ERR!) network timeout at: /u;
/** The URL npm's fetch error names: `request to <url> failed, reason: …` or `network timeout at: <url>`. */
const NPM_FETCH_URL = /(?:request to|network timeout at:) (https?:\/\/[^\s,]+)/u;

/** npm's code where its registry has no such package (E404) or version (ETARGET), or the package is built for another system. */
const NPM_PACKAGE_REFUSED = /\bnpm (?:error|ERR!) code (E404|ETARGET|EBADPLATFORM)\b/u;
/** The address npm's E404 names: `404 Not Found - GET <url>`. */
const NPM_NOT_FOUND_URL = /\bGET (https?:\/\/\S+)/u;

/** npm's refusal of one package an install named, as its own output gives it. */
export interface NpmPackageRefusal {
  /** No such package (E404), no such version (ETARGET), or a package built for another system (EBADPLATFORM). */
  readonly code: "E404" | "ETARGET" | "EBADPLATFORM";
  /** The registry npm asked, where its error names the request. */
  readonly registry: string | undefined;
}

/**
 * npm's refusal of the package `name` in the output of a failed install; undefined where npm failed for another
 * reason, or over another package.
 */
export function npmPackageRefusal(message: string, name: string): NpmPackageRefusal | undefined {
  const code = NPM_PACKAGE_REFUSED.exec(message)?.[1] as NpmPackageRefusal["code"] | undefined;
  if (code === undefined || !message.includes(name)) return undefined;
  const address = NPM_NOT_FOUND_URL.exec(message)?.[1];
  return { code, registry: address === undefined ? undefined : URL.parse(address)?.origin };
}

/**
 * npm waits 10 s, then 60 s, before its two retries of a request, and against a registry that is down it does that for
 * every package an install needs, one after another: many minutes without a word. One quick retry still rides out a
 * dropped connection.
 */
const FETCH_RETRY_OPTIONS = ["--fetch-retries=1", "--fetch-retry-mintimeout=2000", "--fetch-retry-maxtimeout=10000"];

/**
 * How long an npm request that downloads no package (a version, signing keys) may run before it is stopped. npm's own
 * fetch timeout covers one request; a registry or proxy that stalls between requests has none.
 */
export const NPM_QUERY_TIMEOUT_MS = 3 * 60_000;

const REGISTRY_UNUSABLE = Symbol("rerail.npm.registryUnusable");

/** Tags `error` as a registry-wide failure (unreachable or unauthorized), so callers never string-match its wording. */
function markRegistryUnusable(error: Error): Error {
  return Object.assign(error, { [REGISTRY_UNUSABLE]: true });
}

/**
 * Whether `error` means the npm registry itself cannot be used for any package (timed out, unreachable, or
 * missing/expired credentials), whether already wrapped by `runNpm` or thrown raw by a runner, or is the `cause` of an
 * error that says more about it (such as an update's, which adds what is still active).
 */
export function isRegistryUnusable(error: unknown): boolean {
  if (error instanceof CommandTimeoutError) return true;
  if (!(error instanceof Error)) return false;
  if (REGISTRY_UNUSABLE in error || (error.cause !== undefined && isRegistryUnusable(error.cause))) return true;
  return NPM_UNAUTHORIZED.test(error.message) || unreachableRegistryReason(error.message) !== undefined;
}

/** npm's 401 detail is a wall of text; the fix is always the same, so lead with it and keep the one line that proves it. */
function unauthorizedError(error: unknown): Error | undefined {
  if (!(error instanceof Error)) return undefined;
  const line = error.message.split("\n").find(candidate => NPM_UNAUTHORIZED.test(candidate));
  if (line === undefined) return undefined;
  return markRegistryUnusable(new Error(`npm registry credentials are missing or expired. Run \`npm login\` to refresh them. (${line.trim()})`, { cause: error }));
}

/**
 * The debug log npm writes for a failed run: `A complete log of this run can be found in: <path>`, or from npm 8 and
 * earlier the path alone on the next line, after its `npm ERR!` prefix.
 */
const NPM_LOG_PATH = /A complete log of this run can be found in:?[ \t]*(?:\r?\nnpm (?:ERR!|error)[ \t]+)?(\S[^\r\n]*?)\r?$/mu;

/** What a passing network fault calls for: the connection opened and dropped, or never answered in time. */
const TRY_AGAIN = "This is usually a passing network problem: try again; if it keeps failing, a VPN, proxy or firewall may be cutting the connection.";
/** The command that shows which registry npm asks, for the faults that point at its address. */
const CHECK_ADDRESS = "the registry address (`npm config get registry`)";

/** What each of npm's network error codes means, and what to try first. */
const UNREACHABLE_ADVICE: Record<string, string> = {
  ECONNRESET: `the connection was reset. ${TRY_AGAIN}`,
  ETIMEDOUT: `the connection timed out. ${TRY_AGAIN}`,
  ERR_SOCKET_TIMEOUT: `the connection timed out. ${TRY_AGAIN}`,
  "timed out": `the registry accepted the connection and never answered. ${TRY_AGAIN}`,
  ENOTFOUND: `its host name did not resolve: check ${CHECK_ADDRESS} and your DNS.`,
  EAI_AGAIN: `its host name did not resolve: check ${CHECK_ADDRESS} and your DNS.`,
  ECONNREFUSED: `nothing accepted the connection: a local proxy or registry may be down, or ${CHECK_ADDRESS} is wrong.`,
  ENETUNREACH: "there is no network route to it: check your network connection or VPN.",
  EHOSTUNREACH: "there is no network route to it: check your network connection or VPN.",
};

/**
 * Why npm could not reach its registry, in one line: the registry (where npm's output names none, `configured`, the one
 * npm's configuration gives), what npm's error code means and what to try first, a command that checks the connection,
 * and npm's own log where it wrote one. Undefined when npm failed for another reason.
 */
export function unreachableRegistryReason(message: string, configured?: string): string | undefined {
  const code = NPM_UNREACHABLE.exec(message)?.[1] ?? (NPM_TIMEOUT.test(message) ? "timed out" : undefined);
  if (code === undefined) return undefined;
  const url = NPM_FETCH_URL.exec(message)?.[1] ?? configured;
  const registry = url === undefined ? undefined : URL.parse(url)?.origin;
  const log = NPM_LOG_PATH.exec(message)?.[1];
  return `could not reach the npm registry (${registry === undefined ? code : `${registry}, ${code}`}): ${UNREACHABLE_ADVICE[code]} \`npm ping\` checks that npm can reach the registry.${log === undefined ? "" : ` npm's full log: ${log}`}`;
}

/** How long the question of which registry npm asks may take, once npm could not reach it. */
const REGISTRY_QUESTION_TIMEOUT_MS = 10_000;

/**
 * The registry npm's configuration gives for the first scoped package `args` name (`@scope:registry`), else its
 * `registry`; undefined where npm cannot say. Asked only once npm could not reach a registry it did not name.
 */
async function configuredRegistry(args: readonly string[], options: NpmOptions): Promise<string | undefined> {
  const scope = args.map(argument => /^(@[^/@\s]+)\//u.exec(argument)?.[1]).find(found => found !== undefined);
  for (const key of [...(scope === undefined ? [] : [`${scope}:registry`]), "registry"]) {
    const answer = await spawnNpm(["config", "get", key], { ...options, timeoutMs: REGISTRY_QUESTION_TIMEOUT_MS }).catch(() => undefined);
    const registry = answer?.stdout.trim();
    if (registry !== undefined && /^https?:\/\//u.test(registry)) return registry;
  }
  return undefined;
}

async function unreachableError(error: unknown, args: readonly string[], options: NpmOptions): Promise<Error | undefined> {
  if (!(error instanceof Error) || unreachableRegistryReason(error.message) === undefined) return undefined;
  const configured = NPM_FETCH_URL.test(error.message) ? undefined : await configuredRegistry(args, options);
  return markRegistryUnusable(new Error(unreachableRegistryReason(error.message, configured), { cause: error }));
}

async function spawnNpm(args: readonly string[], options: NpmOptions): Promise<CommandResult> {
  const { node: requested, ...command } = options;
  const node = requested === undefined ? undefined : programOnPath(requested, { env: command.env ?? process.env });
  // Options first: a caller's `--` ends them.
  const npmArgs = [...FETCH_RETRY_OPTIONS, ...args];
  if (process.platform === "win32") {
    // npm runs install scripts (prebuild-install, node-gyp) through shims that start `node` from PATH, so that node
    // must be the one the rebuild targets, as on POSIX.
    return await runCommand(node ?? process.execPath, [windowsNpmCliPath(node ?? process.execPath), ...npmArgs], node === undefined ? command : { ...command, env: environmentForNode(node, command.env) });
  }
  return await runCommand("npm", npmArgs, node === undefined ? command : { ...command, env: environmentForNode(node, command.env) });
}

/** npm's subcommand in `args`, the first argument that is not an option: what a timeout names. */
const npmSubcommand = (args: readonly string[]): string | undefined => args.find(argument => !argument.startsWith("-"));

export const runNpm: NpmRunner = async (args, options = {}) => {
  try {
    return await spawnNpm(args, options);
  } catch (error) {
    // Named as a person runs it (`npm install`), not as spawned: on Windows that is node running npm's script.
    if (error instanceof CommandTimeoutError) {
      const subcommand = npmSubcommand(args);
      throw new CommandTimeoutError(subcommand === undefined ? "npm" : `npm ${subcommand}`, error.timeoutMs, error.output, { cause: error });
    }
    throw unauthorizedError(error) ?? await unreachableError(error, args, options) ?? error;
  }
};

/**
 * Runs `operation` in a new empty folder and removes it afterwards. npm reads a project `.npmrc` from the folder it
 * runs in, or the nearest above with a `package.json`, so a command run from inside a repository would let that
 * repository choose the registry. The person's own `~/.npmrc` still applies.
 */
export async function outsideAnyProject<T>(operation: (directory: string) => Promise<T>): Promise<T> {
  const directory = await mkdtemp(join(tmpdir(), "rerail-npm-"));
  try {
    return await operation(directory);
  } finally {
    // A scan can still hold npm's private cache in it on Windows; a leftover folder never fails the command.
    await removeScratch(directory);
  }
}

export interface CheckRegistryOptions {
  /** npm's own per-request fetch timeout (`--fetch-timeout`). Defaults to 30 s. */
  readonly fetchTimeoutMs?: number;
  /** Hard limit on the `npm view` child process. Defaults to `NPM_QUERY_TIMEOUT_MS`. */
  readonly timeoutMs?: number;
}

/**
 * Fails, as `runNpm` words it, when npm cannot fetch `spec`'s metadata from its registry now. Against a registry that
 * is down npm answers from its cache, however stale, once its retries are spent, so an install waits them out for every
 * package in turn; one request with an empty cache finds out in seconds. npm set to work offline is left to it. npm
 * writes no log of it (`--logs-max=0`): it would go in that cache, removed with the folder, and a failure would name it.
 */
export async function checkRegistry(spec: string, npm: NpmRunner = runNpm, options: CheckRegistryOptions = {}): Promise<void> {
  const fetchTimeoutMs = options.fetchTimeoutMs ?? 30_000;
  const timeoutMs = options.timeoutMs ?? NPM_QUERY_TIMEOUT_MS;
  await outsideAnyProject(async (directory) => {
    try {
      await npm(
        ["view", spec, "version", "--cache", join(directory, "cache"), "--logs-max=0", "--no-update-notifier", `--fetch-timeout=${fetchTimeoutMs}`],
        { cwd: directory, timeoutMs },
      );
    } catch (error) {
      if (!(error instanceof Error) || !/\bENOTCACHED\b/u.test(error.message)) throw error;
    }
  });
}

/** npm's words when no installed package came from a registry that publishes signing keys, as a private mirror may not. */
const NPM_NO_SIGNING_KEYS = /found no dependencies to audit that were installed from a supported registry/u;

/**
 * Checks the registry signature and any provenance attestation of every package installed below `prefix` with
 * `npm audit signatures`. Fails when one does not verify, or has no signature where its registry publishes keys.
 * Resolves `"no-signing-keys"` when no package came from a registry that publishes keys, so nothing could be checked.
 */
export async function auditSignatures(prefix: string, npm: NpmRunner = runNpm): Promise<"verified" | "no-signing-keys"> {
  try {
    await npm(["audit", "signatures", "--prefix", prefix], { timeoutMs: NPM_QUERY_TIMEOUT_MS });
    return "verified";
  } catch (error) {
    if (error instanceof Error && NPM_NO_SIGNING_KEYS.test(error.message)) return "no-signing-keys";
    // Stopped is not unverified: it says so as it is.
    if (error instanceof CommandTimeoutError) throw error;
    const detail = error instanceof Error ? error.message : String(error);
    throw new Error(`npm could not verify the registry signatures of the packages in ${prefix}: ${detail}`, { cause: error });
  }
}

/** An npm setting line that makes npm 11 refuse an install into `--prefix`, as `allow-scripts=…` or `allow-scripts[]=…`. */
const PREFIX_INSTALL_REFUSED_LINE = /^\s*allow-scripts\s*(?:\[\])?\s*=/iu;
/** The same setting given in the environment. */
const PREFIX_INSTALL_REFUSED_VARIABLE = /^npm_config_allow[-_]scripts$/iu;
const USERCONFIG_VARIABLE = /^npm_config_userconfig$/iu;

/**
 * The environment for one of Rerail's own `--prefix` installs, run from `directory`: the person's npm user config
 * (registry, proxy, credentials) copied into `directory` without its allow-scripts lines, and no allow-scripts variable.
 */
export async function prefixInstallEnvironment(directory: string, env: NodeJS.ProcessEnv = process.env): Promise<NodeJS.ProcessEnv> {
  const configured = Object.entries(env).find(([name]) => USERCONFIG_VARIABLE.test(name))?.[1];
  const userconfig = configured === undefined || configured === "" ? join(homedir(), ".npmrc") : configured;
  const text = await readFile(userconfig, "utf8").catch(() => "");
  const copy = join(directory, "npmrc");
  await writeFile(copy, text.split(/\r?\n/u).filter(line => !PREFIX_INSTALL_REFUSED_LINE.test(line)).join("\n"), { mode: 0o600 });
  const kept = Object.entries(env).filter(([name]) => !PREFIX_INSTALL_REFUSED_VARIABLE.test(name) && !USERCONFIG_VARIABLE.test(name));
  return { ...Object.fromEntries(kept), npm_config_userconfig: copy };
}

/**
 * `npm` for Rerail's own installs into a `--prefix`: run from an empty folder of its own, with the person's npm config
 * minus allow-scripts (`prefixInstallEnvironment`). npm 11 refuses any `--prefix` install while allow-scripts is set
 * ("--allow-scripts is not allowed in project-scoped installs"), whether ~/.npmrc, the environment or a project .npmrc
 * in the folder Rerail runs from sets it. These installs pass --ignore-scripts, so the setting changes nothing they need.
 */
export function prefixInstallNpm(npm: NpmRunner): NpmRunner {
  return async (args, options = {}) => {
    if (!args.includes("--prefix")) return await npm(args, options);
    return await outsideAnyProject(async directory =>
      await npm(args, { ...options, cwd: directory, env: await prefixInstallEnvironment(directory, options.env ?? process.env) }));
  };
}
