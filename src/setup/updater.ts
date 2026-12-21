import type { ChildProcess } from "node:child_process";
import { randomUUID } from "node:crypto";
import { once } from "node:events";
import { existsSync } from "node:fs";
import {
  lstat,
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  realpath,
  rmdir,
  symlink,
  unlink,
  writeFile,
} from "node:fs/promises";
import { tmpdir } from "node:os";
import { setTimeout as sleep } from "node:timers/promises";
import { basename, dirname, isAbsolute, join, relative, resolve, sep, win32 as windowsPath } from "node:path";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";
import { endProcessTree, execFile, spawn } from "../engine/child-process.js";
import { removeScratch, removeWithRetry, renameWithRetry, replaceFile } from "../engine/file-replace.js";
import { withHomeLock, type LockEngine } from "../engine/native/file-lock.js";
import { loadNativeBinding, nativeEnginePackageName, noEngineForSystem } from "../engine/native/native.js";
import { processState } from "../engine/process-liveness.js";
import { makeRerailHome } from "../engine/storage/private-files.js";
import { daemonUsesPackageRoot, lookupDaemon, stopFoundDaemon } from "../runtime/daemon-control.js";
import { RERAIL_EVENT_PROTOCOL_PREFACE } from "../runtime/event-protocol.js";
import { auditSignatures, checkRegistry, NPM_QUERY_TIMEOUT_MS, npmPackageRefusal, outsideAnyProject, prefixInstallNpm, runNpm, type NpmPackageRefusal, type NpmRunner } from "../runtime/npm.js";
import { formatDuration, NO_PROGRESS, type Progress, type StallWarning } from "../runtime/progress.js";
import { ensureSqlite, type SqliteRepairResult } from "../runtime/sqlite-repair.js";
import { CURRENT_LINK, defaultRerailHome, LAUNCHER_DIR, UPDATE_STATE_FILE, VERSIONS_DIR } from "../engine/storage/rerail-home.js";
import { ENTRY_POINTS, RERAIL_PACKAGE_NAME } from "../engine/package-root.js";
import { pinnedNodePath } from "../engine/node/node-path.js";
import { personalRulesIncompatibleWithReader, withHomeRulesLock } from "../engine/catalog/home-rules/home-rule-sync.js";

export const DEFAULT_UPDATE_CHANNEL = "latest";

export { CURRENT_LINK, LAUNCHER_DIR, UPDATE_STATE_FILE, VERSIONS_DIR };
/** The lock an update holds, `locks/update.lock` in the Rerail home. */
const UPDATE_LOCK = "update";
/**
 * In the Rerail home: the folder Rerail before `locks/` held as the update lock. Uninstall keeps it with the home and
 * names it there as one of Rerail's own entries (`RERAIL_HOME_ENTRIES` in setup-cli.ts).
 */
export const UPDATE_LOCK_DIR = "update.lock";

const UPDATE_STATE_VERSION = 1;
const EVENT_HEALTH_TIMEOUT_MS = 15_000;
/** Loading the staged engine in a child takes seconds; one that hangs is stopped. */
const NATIVE_HEALTH_TIMEOUT_MS = 2 * 60_000;
const STAGING_RENAME_RETRY_MS = 10_000;
/**
 * Installing core and this machine's engine downloads about 50 MB, and core's dependencies (about 250 MB installed):
 * seconds on a fast line, minutes on a slow one. It warns at 3 minutes and is stopped at 20, which a line of about
 * 1 Mbit/s still finishes within.
 */
const NPM_INSTALL_STALL_MS = 3 * 60_000;
const NPM_INSTALL_TIMEOUT_MS = 20 * 60_000;
/** An npm request that downloads no package answers in seconds. */
const NPM_QUERY_STALL_MS = 30_000;
/** Checking that a version starts takes seconds; each of its children is stopped well before this would repeat. */
const VALIDATION_STALL_MS = 60_000;

/** What to check when npm seems stuck, and when it is stopped. */
function npmStall(afterMs: number, stopsAtMs: number): StallWarning {
  return {
    afterMs,
    hint: `npm may be stuck: check your network or proxy, and the registry npm uses (\`npm config get registry\`). Rerail stops it at ${formatDuration(stopsAtMs)}.`,
  };
}

const VALIDATION_STALL: StallWarning = {
  afterMs: VALIDATION_STALL_MS,
  hint: "It usually takes seconds; a part of it that hangs is stopped within 2 min.",
};

export interface Installation {
  version: string;
  packageRoot: string;
}

export interface UpdateState {
  schemaVersion: 1;
  channel: string;
  current: Installation;
  previous?: Installation;
  lastCheckAt?: string;
}

export interface UpdateStatus {
  channel: string;
  current: Installation;
  previous?: Installation;
  lastCheckAt?: string;
}

export interface UpdateCheck extends UpdateStatus {
  /** The channel asked about: the one given, else `latest`. */
  availableChannel: string;
  availableVersion: string;
  updateAvailable: boolean;
}

export interface UpdateResult extends UpdateStatus {
  changed: boolean;
  /** What an update asked npm: the channel and the version it has. Absent for an install. */
  asked?: { channel: string; version: string };
  /** The channel recorded before, when the update recorded another. */
  channelBefore?: string;
}

export interface PackageRegistry {
  resolveVersion(channel: string): Promise<string>;
  /** Installs `version` into `prefix`, reporting each of its steps to `progress`. */
  installVersion(version: string, prefix: string, progress?: Progress): Promise<void>;
}

export interface ManagedUpdaterOptions {
  home?: string;
  packageRoot: string;
  packageVersion: string;
  registry?: PackageRegistry;
  now?: () => Date;
  platform?: NodeJS.Platform;
  validateInstallation?: (installation: Installation) => Promise<void>;
  /** Rebuilds the SQLite binding below a package root that fails validation; tests substitute it. */
  repairInstallation?: (packageRoot: string) => Promise<SqliteRepairResult>;
  /** Stops a daemon running from a package root before its SQLite binding is rebuilt in place; tests substitute it. */
  stopDaemonUsing?: (packageRoot: string) => Promise<void>;
  /** Loads the engine for update and personal-rule compatibility locks; tests can model an unavailable source engine. */
  lockEngine?: () => LockEngine;
}

export function assertChannel(channel: string): void {
  if (!/^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/u.test(channel)) {
    throw new Error(`Invalid npm update channel: ${channel}`);
  }
}

interface ParsedSemver {
  major: number;
  minor: number;
  patch: number;
  prerelease: Array<number | string>;
}

function parseSemver(version: string): ParsedSemver {
  const match = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?$/u.exec(version);
  if (match === null) throw new Error(`Registry returned an invalid semantic version: ${version}`);
  const prerelease =
    match[4] === undefined
      ? []
      : match[4].split(".").map((identifier) => (/^(0|[1-9]\d*)$/u.test(identifier) ? Number(identifier) : identifier));
  return {
    major: Number(match[1]),
    minor: Number(match[2]),
    patch: Number(match[3]),
    prerelease,
  };
}

function compareCoreSemver(left: ParsedSemver, right: ParsedSemver): number {
  for (const key of ["major", "minor", "patch"] as const) {
    if (left[key] !== right[key]) return left[key] < right[key] ? -1 : 1;
  }
  return 0;
}

function comparePrereleaseIdentifier(left: number | string | undefined, right: number | string | undefined): number {
  if (left === undefined) return -1;
  if (right === undefined) return 1;
  if (left === right) return 0;
  if (typeof left === "number" && typeof right === "string") return -1;
  if (typeof left === "string" && typeof right === "number") return 1;
  return left < right ? -1 : 1;
}

function comparePrerelease(left: ParsedSemver["prerelease"], right: ParsedSemver["prerelease"]): number {
  if (left.length === 0 && right.length === 0) return 0;
  if (left.length === 0) return 1;
  if (right.length === 0) return -1;
  const count = Math.max(left.length, right.length);
  for (let index = 0; index < count; index += 1) {
    const comparison = comparePrereleaseIdentifier(left[index], right[index]);
    if (comparison !== 0) return comparison;
  }
  return 0;
}

export function compareSemver(left: string, right: string): number {
  const a = parseSemver(left);
  const b = parseSemver(right);
  const coreComparison = compareCoreSemver(a, b);
  return coreComparison === 0 ? comparePrerelease(a.prerelease, b.prerelease) : coreComparison;
}

/** Whether the release `latest` is newer than the `running` one: the tray's update item; throws as `compareSemver` does. */
export function isNewerRelease(latest: string, running: string): boolean {
  return compareSemver(latest, running) > 0;
}

/** What an npm lockfile records of each package, by its location (`node_modules/<name>`); none where it cannot be read. */
async function lockedPackages(lockfilePath: string): Promise<Record<string, { resolved?: unknown; integrity?: unknown } | undefined>> {
  try {
    return (JSON.parse(await readFile(lockfilePath, "utf8")) as { packages?: Record<string, { resolved?: unknown; integrity?: unknown } | undefined> }).packages ?? {};
  } catch {
    return {};
  }
}

/** The lockfile npm keeps of what it installed into `prefix`. */
const installedLockfile = (prefix: string): string => join(prefix, "node_modules", ".package-lock.json");

/**
 * `prefix`, a folder npm is to install into, by its real path: its parent folder, which exists, with every link in it
 * resolved. npm keys what its lockfile records by the prefix's real path, relative to the prefix it was given, so a
 * prefix reached through a link (a Rerail home under macOS's `/var` or `/tmp`, or a home folder that is a link) has
 * `../../…/node_modules/<name>` where the checks of the install look for `node_modules/<name>`, and they would find
 * none of the packages npm installed.
 */
async function realPrefix(prefix: string): Promise<string> {
  return join(await realpath(dirname(prefix)), basename(prefix));
}

/**
 * The registry npm fetched `@neralabs/rerail` from into `prefix`, as its lockfile records the tarball: the address
 * up to the package's path. Undefined when npm recorded none.
 */
async function installedFromRegistry(prefix: string): Promise<string | undefined> {
  const resolved = (await lockedPackages(installedLockfile(prefix)))[`node_modules/${RERAIL_PACKAGE_NAME}`]?.resolved;
  if (typeof resolved !== "string") return undefined;
  const path = resolved.indexOf(`/${RERAIL_PACKAGE_NAME}/-/`);
  return path > 0 ? resolved.slice(0, path) : URL.parse(resolved)?.origin;
}

/**
 * The npm packages this machine needs for Rerail `version` besides core, as install specs: today the engine package of
 * its system. npm chooses among a package's optional dependencies by their `os` and `cpu` alone, which cannot tell a
 * GPU or a processor's SIMD level, so a package a machine needs for one of those is chosen here. Throws where Rerail
 * has no engine for the system: npm would otherwise be asked for a package that was never published, or refuse one
 * built for another C library, and neither of its errors says so.
 */
export function machinePackageSpecs(version: string, platform: NodeJS.Platform = process.platform, architecture: string = process.arch, musl?: boolean): readonly string[] {
  const none = noEngineForSystem(platform, architecture, musl);
  if (none !== undefined) throw new Error(none);
  return [`${nativeEnginePackageName(platform, architecture)}@${version}`];
}

/** The package an install spec `<name>@<version>` names. */
const specName = (spec: string): string => spec.slice(0, spec.lastIndexOf("@"));

/** What npm's refusal of the engine package `spec` means, and what to do about it. */
function refusalReason({ code, registry }: NpmPackageRefusal, spec: string): string {
  if (code === "EBADPLATFORM") {
    return `npm takes it for another system's engine. It does where the npm on PATH runs on a Node built for another processor than the Node Rerail runs on (${process.execPath}, ${process.arch}): put that Node first on PATH and run this again`;
  }
  return `the registry npm installs from${registry === undefined ? "" : ` (${registry})`} does not have it. A mirror, proxy or allowlist must carry ${specName(spec)} as well as ${RERAIL_PACKAGE_NAME}: check the registry in your npm configuration`;
}

/** npm refused the engine package a version runs on, so nothing was installed: its message says so already. */
export class EngineRefusedError extends Error {}

/**
 * Why npm installed nothing, where it refused one of the packages `machineSpecs` names; undefined where it failed for
 * another reason. npm's own error names the package and says nothing of what it is to Rerail.
 */
function machinePackageRefusal(error: unknown, machineSpecs: readonly string[], coreSpec: string): Error | undefined {
  if (!(error instanceof Error)) return undefined;
  for (const spec of machineSpecs) {
    const refusal = npmPackageRefusal(error.message, specName(spec));
    if (refusal !== undefined) {
      return new EngineRefusedError(`npm could not install ${spec}, the engine ${coreSpec} runs on here (${refusal.code}): ${refusalReason(refusal, spec)}. Nothing was installed.`, { cause: error });
    }
  }
  return undefined;
}

/** The digests of an npm integrity: it can hold several, separated by spaces. */
const digestsOf = (integrity: string): readonly string[] => integrity.split(/\s+/u);

/**
 * The SHA-512 of the tarball npm installed for `spec`, whose lockfile entry, `recorded`, holds none. npm records the
 * digests its registry's document gives for a version, and a registry whose documents carry only a SHA-1
 * (`dist.shasum`, with no `dist.integrity`) leaves nothing there to hold against core's pin. `npm pack --dry-run`
 * reads the same tarball, from npm's cache once the install has fetched it, writes no file, and prints its SHA-512
 * beside its SHA-1. That SHA-1 must be the only digest recorded, so what npm hashed is what it installed: npm takes
 * a download that matches any one digest of the strongest algorithm recorded, and a second digest would let it
 * install another tarball than the one hashed here. Run in a folder no repository configures, as the install is.
 * Throws where npm prints neither, or another tarball's.
 */
async function hashedIntegrity(npm: NpmRunner, spec: string, recorded: string): Promise<string> {
  const { stdout } = await outsideAnyProject(async cwd => await npm(["pack", spec, "--dry-run", "--json", "--ignore-scripts"], { cwd, timeoutMs: NPM_INSTALL_TIMEOUT_MS }));
  const [packed] = JSON.parse(stdout) as [{ integrity?: unknown; shasum?: unknown }?];
  const { integrity, shasum } = packed ?? {};
  if (typeof integrity !== "string" || !integrity.startsWith("sha512-") || typeof shasum !== "string") throw new Error(`npm pack printed no SHA-512 and SHA-1 for ${spec}`);
  const sha1 = `sha1-${Buffer.from(shasum, "hex").toString("base64")}`;
  if (recorded !== sha1) throw new Error(`npm pack read a tarball whose SHA-1 is ${sha1}, which is not the only digest npm recorded`);
  return integrity;
}

/**
 * Fails unless the SHA-512 in `found`, the integrity of the `spec` npm installed, is `expected`, the one core pins.
 * npm takes a download that matches any one SHA-512 it recorded, so an integrity with a second one is refused even
 * where the pin is among them.
 */
function checkPinned(spec: string, found: string, expected: string, coreSpec: string): void {
  const sha512 = digestsOf(found).filter(digest => digest.startsWith("sha512-"));
  if (sha512.length > 1) {
    throw new Error(
      `npm recorded more than one SHA-512 for the ${spec} it installed (its integrity is ${found}) and takes a file that matches any of them, so the file it installed cannot be held to the one ${coreSpec} pins, ${expected}. Nothing of it was run.`,
    );
  }
  if (sha512[0] !== expected) {
    throw new Error(
      `The ${spec} npm installed is not the one ${coreSpec} was released with: its integrity is ${found}, and ${coreSpec} pins ${expected}. The registry npm installs from serves another file under that name. Nothing of it was run.`,
    );
  }
}

/**
 * The integrity to hold against core's pin for the `spec` npm installed with the integrity `recorded`: `recorded`
 * itself where it holds a SHA-512, else the tarball's, hashed by npm ({@link hashedIntegrity}). An install whose
 * tarball npm cannot hash is refused: unchecked is not the same as checked.
 */
async function comparableIntegrity(npm: NpmRunner, spec: string, recorded: string, coreSpec: string): Promise<string> {
  if (digestsOf(recorded).some(digest => digest.startsWith("sha512-"))) return recorded;
  try {
    return await hashedIntegrity(npm, spec, recorded);
  } catch (error) {
    throw new Error(
      `npm recorded no SHA-512 for the ${spec} it installed (its integrity is ${recorded}), and its tarball could not be hashed to check it against the one ${coreSpec} pins: ${error instanceof Error ? error.message : String(error)}. Nothing of it was run.`,
      { cause: error },
    );
  }
}

/**
 * Fails unless npm installed each of `machineSpecs` into `prefix` with the integrity the core installed there pins for
 * it in its `npm-shrinkwrap.json`. npm resolves a package named in the install by itself, never through core's
 * shrinkwrap, so this comparison is what ties the engine installed to the core it was released with.
 */
async function checkMachinePackages(npm: NpmRunner, prefix: string, machineSpecs: readonly string[], coreSpec: string): Promise<void> {
  const installed = await lockedPackages(installedLockfile(prefix));
  const pinned = await lockedPackages(join(prefix, "node_modules", ...RERAIL_PACKAGE_NAME.split("/"), "npm-shrinkwrap.json"));
  for (const spec of machineSpecs) {
    const location = `node_modules/${specName(spec)}`;
    const expected = pinned[location]?.integrity;
    const recorded = installed[location]?.integrity;
    if (typeof expected !== "string") {
      throw new Error(`${coreSpec} pins no ${specName(spec)} in its npm-shrinkwrap.json, so the ${spec} npm installed cannot be checked against it. Nothing of either was run.`);
    }
    if (typeof recorded !== "string") throw new Error(`npm installed ${coreSpec} without ${spec}, its engine on this system. Nothing of it was run.`);
    checkPinned(spec, await comparableIntegrity(npm, spec, recorded, coreSpec), expected, coreSpec);
  }
}

/**
 * Installs core, `coreSpec`, into `prefix` with the packages this machine needs for `version`
 * ({@link machinePackageSpecs}), and holds each of those to the integrity core pins for it.
 *
 * Core names every system's engine package as an optional dependency. npm 11.6.2 and later install all of them from
 * core's shrinkwrap, on any system, and `optional=false` in a person's npm settings installs none. So the install
 * leaves optional dependencies out (`--omit=optional`) and names this machine's packages itself: exactly those are
 * installed whichever npm runs and whatever its `omit` and `optional` settings, and npm fails where its registry lacks
 * one. Only `include=optional` in a person's settings changes that: it outranks `--omit`, and npm then installs every
 * system's inside core as well. npm is not run at all on a system Rerail has no engine for
 * ({@link machinePackageSpecs}).
 */
async function installForThisMachine(npm: NpmRunner, coreSpec: string, version: string, prefix: string): Promise<void> {
  const machineSpecs = machinePackageSpecs(version);
  try {
    await npm(
      ["install", "--prefix", prefix, "--ignore-scripts", "--omit=dev", "--omit=optional", "--no-audit", "--no-fund", ...machineSpecs, coreSpec],
      { timeoutMs: NPM_INSTALL_TIMEOUT_MS },
    );
  } catch (error) {
    throw machinePackageRefusal(error, machineSpecs, coreSpec) ?? error;
  }
  await checkMachinePackages(npm, prefix, machineSpecs, coreSpec);
}

export class NpmPackageRegistry implements PackageRegistry {
  private readonly npm: NpmRunner;

  constructor(npm: NpmRunner = runNpm) {
    this.npm = prefixInstallNpm(npm);
  }

  /**
   * Asked from a scratch folder: `rerail update` runs inside repositories, and one's `.npmrc` must not pick the answer.
   * npm's own update notifier stays off, so the daemon's daily check asks the registry for Rerail's version alone.
   */
  async resolveVersion(channel: string): Promise<string> {
    const result = await outsideAnyProject(async cwd => await this.npm(
      ["view", `${RERAIL_PACKAGE_NAME}@${channel}`, "version", "--json", "--no-update-notifier"],
      { cwd, timeoutMs: NPM_QUERY_TIMEOUT_MS },
    ));
    const parsed = JSON.parse(result.stdout) as unknown;
    if (typeof parsed !== "string") {
      throw new TypeError(`npm returned no single version for ${RERAIL_PACKAGE_NAME}@${channel}`);
    }
    parseSemver(parsed);
    return parsed;
  }

  /**
   * Installs `version`, with the packages this machine needs for it ({@link installForThisMachine}), into the staging
   * `prefix` without running any package's install scripts, then checks the registry signatures of everything
   * installed before the caller runs any of it. `--prefix` also keeps a project `.npmrc` in the caller's folder out of
   * the install.
   */
  async installVersion(version: string, prefix: string, progress: Progress = NO_PROGRESS): Promise<void> {
    const spec = `${RERAIL_PACKAGE_NAME}@${version}`;
    const installPrefix = await realPrefix(prefix);
    // npm installs without a word, and a large package on a slow line takes a while: the step says it is still going.
    await progress.step(`Downloading ${spec} from npm`, async () => {
      await checkRegistry(spec, this.npm);
      await installForThisMachine(this.npm, spec, version, installPrefix);
    }, npmStall(NPM_INSTALL_STALL_MS, NPM_INSTALL_TIMEOUT_MS));
    const audited = await progress.step(
      `Checking the registry signatures of ${spec}`,
      async () => await auditSignatures(installPrefix, this.npm),
      npmStall(NPM_QUERY_STALL_MS, NPM_QUERY_TIMEOUT_MS),
    );
    if (audited === "no-signing-keys") {
      const registry = (await installedFromRegistry(installPrefix)) ?? "the registry in your npm configuration";
      process.stderr.write(
        `warning: ${registry} publishes no signing keys, so npm could not check the registry signatures of ${spec} and its dependencies.\n`,
      );
    }
  }
}

function isInstallation(value: unknown): value is Installation {
  if (typeof value !== "object" || value === null) return false;
  const candidate = value as Record<string, unknown>;
  return typeof candidate.version === "string" && typeof candidate.packageRoot === "string";
}

function parseState(text: string): UpdateState {
  const value = JSON.parse(text) as unknown;
  if (typeof value !== "object" || value === null) throw new Error("Rerail update state is not an object");
  const state = value as Record<string, unknown>;
  if (
    state.schemaVersion !== UPDATE_STATE_VERSION ||
    typeof state.channel !== "string" ||
    !isInstallation(state.current)
  ) {
    throw new Error("Rerail update state has an unsupported shape");
  }
  if (state.previous !== undefined && !isInstallation(state.previous)) {
    throw new Error("Rerail update state has an invalid previous installation");
  }
  if (state.lastCheckAt !== undefined && typeof state.lastCheckAt !== "string") {
    throw new Error("Rerail update state has an invalid last check time");
  }
  assertChannel(state.channel);
  parseSemver(state.current.version);
  if (state.previous !== undefined) parseSemver(state.previous.version);
  return {
    schemaVersion: 1,
    channel: state.channel,
    current: state.current,
    ...(state.previous === undefined ? {} : { previous: state.previous }),
    ...(state.lastCheckAt === undefined ? {} : { lastCheckAt: state.lastCheckAt }),
  };
}

/** The line every launcher Rerail writes carries; the uninstall deletes only a launcher that has it. */
export const LAUNCHER_HEADER = "Generated by rerail setup; edits are overwritten on the next update.";

/** The stable launcher written to `<home>/bin`, beside `<home>/current`, for the host command shell. */
export function launcherShim(currentLink: string, nodePath: string, platform: NodeJS.Platform = process.platform): string {
  if (platform === "win32") {
    const home = windowsPath.dirname(currentLink);
    const cliPath = windowsPath.join(currentLink, ENTRY_POINTS.cli);
    return [
      "@echo off",
      `rem ${LAUNCHER_HEADER}`,
      "setlocal",
      // A non-ASCII node outside the Rerail home cannot be spelled, so it, like a node that is gone, falls back to the
      // node.exe on PATH. Found by %~$PATH, which searches PATH alone: a bare `node` would make cmd try the current
      // folder first, where a repository's own node.exe or node.bat would run on every `rerail`.
      `set "RERAIL_NODE=${batchPath(nodePath, home) ?? ""}"`,
      'if not exist "%RERAIL_NODE%" for %%I in (node.exe) do set "RERAIL_NODE=%%~$PATH:I"',
      "if not defined RERAIL_NODE (echo rerail: Node.js is not on PATH. Install Node.js 24 or newer from https://nodejs.org 1>&2 & exit /b 9009)",
      // cmd reads a batch file line by line, so once `install --remove` has deleted this file, any line after node's
      // would end the run with "The batch file cannot be found." `(goto)` ends the batch at once while the rest of
      // its line, already expanded, still runs: node runs last, and its exit code is the command's.
      `(goto) 2>nul & "%RERAIL_NODE%" "${batchPath(cliPath, home) ?? cliPath.replaceAll("%", "%%")}" %*`,
      "",
    ].join("\r\n");
  }
  return shLauncher(nodePath, join(currentLink, ENTRY_POINTS.cli));
}

/**
 * The launcher Git Bash runs on Windows, `<home>/bin/rerail` beside `rerail.cmd`: Git Bash finds a command without
 * an extension or with `.exe`, never `rerail.cmd`.
 *
 * Git Bash's own window, mintty, hands a Windows program pipes, not a console, unless its pseudo console support is on
 * (`enable_pcon` in `MSYS`). Node then reads stdin and stdout as no terminal, and set-up gave a person at that window the
 * text it writes for a coding agent instead of its menu. Run from a terminal there, the launcher starts node through
 * Git for Windows' winpty, which gives it a console, as Git for Windows' own `node` alias does. Windows Terminal and
 * VS Code's terminal give node a console already, and pipes (an agent's shell) never get winpty.
 */
export function gitBashShim(currentLink: string, nodePath: string): string {
  return shLauncher(nodePath, windowsPath.join(currentLink, ENTRY_POINTS.cli), true);
}

function shLauncher(nodePath: string, cliPath: string, mintty = false): string {
  const escapedSingleQuote = String.raw`'\''`;
  const quotedNodePath = `'${nodePath.replaceAll("'", escapedSingleQuote)}'`;
  const quotedCliPath = `'${cliPath.replaceAll("'", escapedSingleQuote)}'`;
  const winpty = [
    'if [ -t 0 ] && [ -t 1 ] && [ "${TERM_PROGRAM-}" = mintty ] && [ -x /usr/bin/winpty ]; then',
    `  case "\${MSYS-}" in *enable_pcon*) ;; *) exec /usr/bin/winpty "$NODE" ${quotedCliPath} "$@" ;; esac`,
    "fi",
  ];
  return [
    "#!/bin/sh",
    `# ${LAUNCHER_HEADER}`,
    `NODE=${quotedNodePath}`,
    '[ -x "$NODE" ] || NODE=node',
    ...(mintty ? winpty : []),
    `exec "$NODE" ${quotedCliPath} "$@"`,
    "",
  ].join("\n");
}

/**
 * `path` as a batch file spells it, or undefined when it cannot. cmd.exe reads a batch file in the console's code page,
 * never UTF-8, so a non-ASCII path written out (a profile folder named José) comes back garbled. Such a path is spelled
 * from the Rerail home the launcher sits in (`%~dp0..`), which cmd expands from the launcher's own location. Never
 * from a variable such as `%LOCALAPPDATA%`: cmd expands it from the environment of whoever runs `rerail`, which a
 * repository can set (direnv), and a value holding `"` would break out of the line.
 */
function batchPath(path: string, rerailHome: string): string | undefined {
  const escape = (text: string) => text.replaceAll("%", "%%");
  if (/^[\x20-\x7e]*$/u.test(path)) return escape(path);
  const relativePath = windowsPath.relative(rerailHome, path);
  if (relativePath === "" || relativePath.startsWith("..") || windowsPath.isAbsolute(relativePath)) return undefined;
  return `%~dp0..\\${escape(relativePath)}`;
}

/**
 * Stops the daemon of `home` when it runs from `packageRoot`, before that package's SQLite binding is rebuilt in place:
 * Windows refuses to overwrite or remove a loaded DLL, and the daemon has `better_sqlite3.node` loaded. The next
 * session starts the daemon again. Elsewhere a rebuild replaces the file under a running daemon, so nothing stops.
 */
async function stopDaemonFrom(home: string, packageRoot: string, platform: NodeJS.Platform): Promise<void> {
  if (platform !== "win32") return;
  const lookup = await lookupDaemon(home);
  if (lookup.status !== "absent" && await daemonUsesPackageRoot(lookup.state, packageRoot)) await stopFoundDaemon(home, lookup);
}

async function repairManagedInstallation(packageRoot: string): Promise<SqliteRepairResult> {
  const result = await ensureSqlite(packageRoot, { log: line => process.stderr.write(`${line}\n`) });
  if (result.rebuilt) process.stderr.write(`Rebuilt better-sqlite3 in ${result.prefix}\n`);
  return result;
}

const REPOSITORY_START_STATES: ReadonlySet<string> = new Set(["started", "stopped", "not-set-up", "never"]);

/**
 * Starts Rerail in the health-check repository; any failure is the staged package's and is thrown. The repository
 * is not set up, so start runs set-up, which asks first: "I'll pick rule packs myself" turns it on reading no code,
 * and the scratch `HOME` gives it no coding agent to connect.
 */
async function startHealthRepository(cli: string, workspace: string, env: NodeJS.ProcessEnv): Promise<void> {
  const run = (args: readonly string[]) => promisify(execFile)(
    process.execPath, [cli, ...args], { cwd: workspace, env, timeout: EVENT_HEALTH_TIMEOUT_MS },
  );
  const state = (await run(["state", "--repo", workspace])).stdout.trim();
  if (!REPOSITORY_START_STATES.has(state)) throw new Error(`rerail state answered ${JSON.stringify(state)}`);
  await run(["start", "--repo", workspace, "--answer", "pick-myself"]);
}

/** The installed package's manifest names Rerail at the version installed. */
async function checkPackageIdentity(installation: Installation): Promise<void> {
  const manifestPath = join(installation.packageRoot, "package.json");
  const manifest = JSON.parse(await readFile(manifestPath, "utf8")) as Record<string, unknown>;
  if (manifest.name !== RERAIL_PACKAGE_NAME || manifest.version !== installation.version) {
    throw new Error(`Installed package identity mismatch at ${manifestPath}`);
  }
}

/** Why the native health check failed: a child that ran past `NATIVE_HEALTH_TIMEOUT_MS` was stopped, not broken. */
function nativeHealthError(error: unknown): Error {
  // `execFile` sets `killed` on the error when it stopped the child for running past its `timeout`.
  if ((error as { killed?: unknown } | null)?.killed === true) {
    return new Error(`Installed native runtime health check did not finish within ${formatDuration(NATIVE_HEALTH_TIMEOUT_MS)} and was stopped`, { cause: error });
  }
  return new Error(`Installed native runtime health check failed: ${error instanceof Error ? error.message : String(error)}`, { cause: error });
}

/** The installed engine loads and reports itself healthy, in a child stopped at `NATIVE_HEALTH_TIMEOUT_MS`. */
async function checkNativeHealth(installation: Installation): Promise<void> {
  const entrypoint = join(installation.packageRoot, ENTRY_POINTS.index);
  // A child loads the staged engine: on Windows a process with the engine mapped cannot rename the staging
  // directory into place or remove it, so an in-process check failed every install there with EPERM.
  const healthScript = [
    `const loaded = await import(${JSON.stringify(pathToFileURL(entrypoint).href)});`,
    `if (typeof loaded.nativeHealth !== "function") throw new Error("Installed package does not export nativeHealth");`,
    `process.stdout.write("\\n" + JSON.stringify(loaded.nativeHealth()));`,
  ].join("\n");
  let health: unknown;
  try {
    const { stdout } = await promisify(execFile)(process.execPath, ["--input-type=module", "--eval", healthScript], {
      env: { ...process.env, RERAIL_AUTOSTART: "0" },
      timeout: NATIVE_HEALTH_TIMEOUT_MS,
    });
    health = JSON.parse(stdout.slice(stdout.lastIndexOf("\n") + 1));
  } catch (error) {
    throw nativeHealthError(error);
  }
  if (typeof health !== "object" || health === null || (health as Record<string, unknown>).ok !== true) {
    throw new Error("Installed native runtime health check failed");
  }
}

/** A scratch repository the installed CLI started, for the event-stream round-trip, and the environment it runs in. */
interface HealthRepository {
  readonly root: string;
  readonly workspace: string;
  readonly storageRoot: string;
  readonly env: NodeJS.ProcessEnv;
}

/**
 * The round-trip runs in a scratch repository with its own Rerail home and user home, so it neither autostarts a
 * daemon from a staging directory, connects a coding agent, nor writes into a database or user file shared with
 * anything else; a candidate that does not speak this build's protocol fails here without touching the real home.
 */
async function startHealthCheckRepository(installation: Installation): Promise<HealthRepository> {
  const root = await mkdtemp(join(tmpdir(), "rerail-update-health-"));
  const workspace = join(root, "workspace");
  const storageRoot = join(root, "sessions");
  const userHome = join(root, "user");
  const env = {
    ...process.env,
    HOME: userHome,
    USERPROFILE: userHome,
    BROWSER: "none",
    RERAIL_HOME: join(root, "home"),
    RERAIL_STORAGE_ROOT: storageRoot,
    RERAIL_AUTOSTART: "0",
  };
  try {
    await mkdir(workspace);
    await mkdir(userHome);
    await startHealthRepository(join(installation.packageRoot, ENTRY_POINTS.cli), workspace, env);
  } catch (error) {
    // A Git the timed-out CLI left running can still hold the workspace on Windows; the health check's error is the one thrown.
    await removeScratch(root);
    throw new Error(`Installed CLI could not start a health-check repository: ${error instanceof Error ? error.message : String(error)}`);
  }
  return { root, workspace, storageRoot, env };
}

export async function validateManagedInstallation(installation: Installation): Promise<void> {
  await checkPackageIdentity(installation);
  await checkNativeHealth(installation);
  const { root, workspace, storageRoot, env } = await startHealthCheckRepository(installation);
  const child = spawn(process.execPath, [join(installation.packageRoot, ENTRY_POINTS.eventStream)], {
    cwd: workspace,
    env,
    stdio: ["pipe", "pipe", "pipe"],
  });
  const response = Promise.withResolvers<string>();
  const exited = Promise.withResolvers<void>();
  let output = "";
  let errors = "";
  child.stdout.on("data", (chunk) => {
    output += Buffer.from(chunk).toString("utf8");
    const newline = output.indexOf("\n");
    if (newline >= 0) response.resolve(output.slice(0, newline));
  });
  child.stderr.on("data", (chunk) => {
    errors += Buffer.from(chunk).toString("utf8");
  });
  child.once("error", (error) => {
    response.reject(error);
    exited.reject(error);
  });
  child.once("exit", (code) => {
    if (code === 0) exited.resolve();
    else exited.reject(new Error(`Installed event stream exited ${String(code)}: ${errors}`));
  });
  const timeoutResult = Promise.withResolvers<never>();
  const timeout = setTimeout(
    () => timeoutResult.reject(new Error("Installed event stream health check timed out")),
    EVENT_HEALTH_TIMEOUT_MS,
  );
  const eventId = `health:${randomUUID()}`;
  child.stdin.end(
    `${RERAIL_EVENT_PROTOCOL_PREFACE}\n${JSON.stringify({
      event: {
        kind: "session-start",
        eventId,
        session: { host: "claude-code", sessionId: eventId, cwd: workspace },
      },
    })}\n`,
  );
  try {
    const [line] = await Promise.race([Promise.all([response.promise, exited.promise]), timeoutResult.promise]);
    const result = JSON.parse(line) as Record<string, unknown>;
    if (result.eventId !== eventId || !Array.isArray(result.deliveries)) {
      throw new Error("Installed event stream returned an invalid health response");
    }
    // A reply alone proves little: a stopped repository answers with no deliveries too.
    if ((await readdir(storageRoot).catch(() => [])).length === 0) {
      throw new Error("Installed event stream answered without opening a session");
    }
  } finally {
    clearTimeout(timeout);
    await stopChild(child);
    await removeScratch(root);
  }
}

/** How long a killed health-check child gets to exit before its scratch folder is removed anyway. */
const CHILD_EXIT_WAIT_MS = 5_000;

/**
 * Ends `child` and what it started (`endProcessTree`) if it still runs, and waits for it to exit, up to
 * {@link CHILD_EXIT_WAIT_MS}: on Windows the kill returns before the process is gone, the SQLite files it holds open
 * cannot be removed until it is, and a Git it started holds the scratch repository until it is ended too.
 */
async function stopChild(child: ChildProcess): Promise<void> {
  if (child.exitCode !== null || child.signalCode !== null) return;
  const gone = once(child, "exit").then(() => undefined, () => undefined);
  endProcessTree(child);
  await Promise.race([gone, sleep(CHILD_EXIT_WAIT_MS, undefined, { ref: false })]);
}
async function pathEntryExists(path: string): Promise<boolean> {
  try {
    await lstat(path);
    return true;
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return false;
    throw error;
  }
}

/**
 * Whether the process that moved `name` (`current.<pid>.<uuid>.old`) aside still runs, and so is mid-swap. A pid that
 * runs as another account's process (`EPERM`) counts too: the swap may be its.
 */
function swapRuns(name: string): boolean {
  const pid = /^current\.(\d+)\./u.exec(name)?.[1];
  return pid !== undefined && processState(Number(pid)) !== "gone";
}

/** The most recently modified of `names` in `folder`, by `lstat`; undefined when none is there. */
async function newestEntry(folder: string, names: readonly string[]): Promise<string | undefined> {
  let newest: { path: string; time: number } | undefined;
  for (const name of names) {
    const path = join(folder, name);
    const time = await lstat(path).then(info => info.mtimeMs, () => undefined);
    if (time !== undefined && (newest === undefined || time > newest.time)) newest = { path, time };
  }
  return newest?.path;
}

async function unlinkIfPresent(path: string): Promise<void> {
  try {
    await unlink(path);
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
  }
}

/** The channel the person named, where it is not the one already recorded. */
function changedChannel(named: string | undefined, recorded: string): string | undefined {
  return named !== undefined && named !== recorded ? named : undefined;
}

/**
 * The line an update that stopped before switching versions ends with: which version is still active, and that nothing
 * was changed. Where its error already says nothing was installed (`EngineRefusedError`), only the first. Where a
 * channel the person named was recorded all the same (`recordedChannel`), the line says so in place of "nothing was
 * changed".
 */
export function stoppedUpdateLine(error: Error, active: string, recordedChannel?: string): string {
  const still = `Rerail ${active} is still active`;
  if (recordedChannel !== undefined) return `${still}; updates now follow ${recordedChannel}.`;
  return error instanceof EngineRefusedError ? `${still}.` : `Nothing was changed; ${still}.`;
}

export class ManagedUpdater {
  readonly home: string;
  readonly statePath: string;
  readonly versionsRoot: string;
  private readonly packageRoot: string;
  private readonly packageVersion: string;
  private readonly registry: PackageRegistry;
  private readonly now: () => Date;
  private readonly validate: (installation: Installation) => Promise<void>;
  private readonly repair: (packageRoot: string) => Promise<SqliteRepairResult>;
  private readonly stopDaemonUsing: (packageRoot: string) => Promise<void>;
  private readonly platform: NodeJS.Platform;
  private readonly lockEngine: (() => LockEngine) | undefined;

  constructor(options: ManagedUpdaterOptions) {
    this.home = options.home ?? defaultRerailHome();
    this.statePath = join(this.home, UPDATE_STATE_FILE);
    this.versionsRoot = join(this.home, VERSIONS_DIR);
    this.packageRoot = resolve(options.packageRoot);
    this.packageVersion = options.packageVersion;
    parseSemver(this.packageVersion);
    this.registry = options.registry ?? new NpmPackageRegistry();
    this.now = options.now ?? (() => new Date());
    this.platform = options.platform ?? process.platform;
    this.validate = options.validateInstallation ?? validateManagedInstallation;
    this.repair = options.repairInstallation ?? repairManagedInstallation;
    this.stopDaemonUsing = options.stopDaemonUsing ?? (async packageRoot => await stopDaemonFrom(this.home, packageRoot, this.platform));
    this.lockEngine = options.lockEngine;
  }

  /** The version of the package this updater runs from; what `install()` activates by default. */
  get packageVersionLabel(): string {
    return this.packageVersion;
  }

  async readState(): Promise<UpdateState> {
    await this.restoreCurrentLink();
    try {
      return parseState(await readFile(this.statePath, "utf8"));
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
      return {
        schemaVersion: 1,
        channel: DEFAULT_UPDATE_CHANNEL,
        current: { version: this.packageVersion, packageRoot: this.packageRoot },
      };
    }
  }

  /** `<home>/current` always points at the active package root; harness registrations reference it. */
  get currentLink(): string {
    return join(this.home, CURRENT_LINK);
  }

  /** Stable launcher every hook and shell alias runs (`rerail.cmd` on Windows). */
  get launcherPath(): string {
    return join(this.home, LAUNCHER_DIR, this.platform === "win32" ? "rerail.cmd" : "rerail");
  }

  /**
   * Reader support is a staged-package capability, not a language-version floor: early 0.3 readers cannot read the
   * preserved 0.2 payload, and pre-feature main builds share a release family with capable builds. Do not execute
   * target code to discover it. A capable target needs no inventory check or native lock during first install/repair.
   * Only the validated 0.2.7 baseline may use legacy rollback; all other unmarked readers are refused for canonical
   * rules. Hold the reconciler's lock across that compatibility query and activation.
   */
  private async withCompatiblePersonalRules<T>(installation: Installation, action: () => Promise<T>): Promise<T> {
    const manifest = JSON.parse(await readFile(join(installation.packageRoot, "package.json"), "utf8")) as {
      rerailCapabilities?: { personalRuleFiles?: unknown };
    };
    if (manifest.rerailCapabilities?.personalRuleFiles === 1) return await action();
    const reader = installation.version === "0.2.7" ? "legacy-database" : "modern-database";
    const engine = (): LockEngine => {
      try {
        return (this.lockEngine ?? loadNativeBinding)();
      } catch (error) {
        throw new Error(`Cannot activate Rerail ${installation.version} safely: checking personal-rule compatibility needs a working native engine. Run this command from a working file-aware Rerail, then retry this activation.`, { cause: error });
      }
    };
    return await withHomeRulesLock(this.home, async () => {
      const rules = personalRulesIncompatibleWithReader(this.home, reader);
      if (rules.length > 0) {
        throw new Error(`Cannot activate Rerail ${installation.version}: these personal rules need a Rerail with personal-rule file support: ${rules.join(", ")}. Keep your current Rerail, or back up and port these rules before downgrading; rerail migrate shows their current state.`);
      }
      return await action();
    }, engine);
  }

  private async writeState(state: UpdateState): Promise<void> {
    await this.withCompatiblePersonalRules(state.current, async () => {
      makeRerailHome(this.home, { platform: this.platform });
      await replaceFile(this.statePath, `${JSON.stringify(state, null, 2)}\n`, { mode: 0o600, platform: this.platform });
      await this.syncLauncher(state.current);
    });
  }

  /**
   * Puts back a `current` an interrupted swap left out. Windows cannot rename a junction over another, so
   * `syncCurrentLink` moves the old one aside first; a kill or power loss between its two renames leaves only
   * `current.<pid>.<uuid>.old`, and every hook and the launcher fail until `current` is back. The newest one wins.
   * Every CLI call runs this without the update lock, so while the process a `.old` names still runs, its swap is in
   * progress and nothing is put back: that process renames its new link into place next, which fails on a folder put
   * back meanwhile, and it puts the old one back itself if its swap fails.
   */
  private async restoreCurrentLink(): Promise<void> {
    if (await pathEntryExists(this.currentLink)) return;
    const left = (await readdir(this.home).catch(() => [] as string[])).filter(name => name.startsWith(`${CURRENT_LINK}.`) && name.endsWith(".old"));
    if (left.some(name => swapRuns(name))) return;
    const newest = await newestEntry(this.home, left);
    if (newest !== undefined) await renameWithRetry(newest, this.currentLink, { platform: this.platform }).catch(() => undefined);
  }

  private async syncCurrentLink(target: string): Promise<void> {
    const linkTarget = resolve(target);
    const canonicalTarget = await realpath(linkTarget).catch(() => linkTarget);
    const canonicalCurrent = await realpath(this.currentLink).catch(() => undefined);
    const equal =
      this.platform === "win32"
        ? canonicalCurrent?.toLowerCase() === canonicalTarget.toLowerCase()
        : canonicalCurrent === canonicalTarget;
    if (equal) return;

    const temporaryLink = `${this.currentLink}.${process.pid}.${randomUUID()}.tmp`;
    await symlink(linkTarget, temporaryLink, this.platform === "win32" ? "junction" : undefined);
    if (this.platform !== "win32") {
      await renameWithRetry(temporaryLink, this.currentLink, { platform: this.platform });
      return;
    }

    const previousLink = `${this.currentLink}.${process.pid}.${randomUUID()}.old`;
    const hadCurrent = await pathEntryExists(this.currentLink);
    try {
      if (hadCurrent) await renameWithRetry(this.currentLink, previousLink, { platform: this.platform });
      await renameWithRetry(temporaryLink, this.currentLink, { platform: this.platform });
      if (hadCurrent) await unlink(previousLink);
    } catch (error) {
      await unlinkIfPresent(temporaryLink);
      if (hadCurrent && !(await pathEntryExists(this.currentLink))) await renameWithRetry(previousLink, this.currentLink, { platform: this.platform });
      throw error;
    }
  }

  /**
   * Write the launcher again for the active install, naming the node this process runs on; true when that changed
   * it. `install --refresh` runs it with the hooks, so a launcher that recorded a node since upgraded or removed
   * stops falling back to whichever `node` PATH has. Where no install wrote a launcher there is nothing to refresh.
   */
  async refreshLauncher(): Promise<boolean> {
    const before = await readFile(this.launcherPath, "utf8").catch(() => undefined);
    if (before === undefined) return false;
    const installation = (await this.readState()).current;
    await this.withCompatiblePersonalRules(installation, async () => await this.syncLauncher(installation));
    return await readFile(this.launcherPath, "utf8") !== before;
  }

  /** Re-point `current` and refresh the platform launchers without changing registrations. */
  private async syncLauncher(installation: Installation): Promise<void> {
    await this.syncCurrentLink(resolve(installation.packageRoot));
    const node = pinnedNodePath();
    const launchers: [path: string, shim: string][] = [[this.launcherPath, launcherShim(this.currentLink, node, this.platform)]];
    if (this.platform === "win32") launchers.push([join(this.home, LAUNCHER_DIR, "rerail"), gitBashShim(this.currentLink, node)]);
    for (const [path, shim] of launchers) {
      const current = await readFile(path, "utf8").catch(() => undefined);
      if (current === shim) continue;
      await mkdir(dirname(path), { recursive: true, mode: 0o700 });
      await replaceFile(path, shim, { mode: 0o755, platform: this.platform });
    }
  }

  /**
   * Runs `operation` holding the update lock (`locks/update.lock`, `withHomeLock`); throws at once while another update
   * holds it. `rerail update` is how a person replaces a Rerail whose engine does not load, so where this one's does not,
   * the update takes the folder lock that works without it.
   */
  /** Runs `operation` holding the update lock; `firstInstall` removes the `locks/` it made where `operation` fails. */
  private async withLock<T>(operation: () => Promise<T>, firstInstall = false): Promise<T> {
    return await withHomeLock(this.home, {
      name: UPDATE_LOCK,
      engine: this.lockEngine,
      withoutEngine: "folder",
      busy: () => new Error("Another Rerail update is already running"),
      removeMadeFolderOnFailure: firstInstall,
    }, operation);
  }

  async status(): Promise<UpdateStatus> {
    const state = await this.readState();
    return {
      channel: state.channel,
      current: state.current,
      ...(state.previous === undefined ? {} : { previous: state.previous }),
      ...(state.lastCheckAt === undefined ? {} : { lastCheckAt: state.lastCheckAt }),
    };
  }

  /**
   * The version `update(channel)` would install, `latest`'s without a channel. An update is available when it would
   * change something: a newer version, or the version running from another channel, which the update records
   * (`0.3.0` from `next` once `0.3.0` is promoted to `latest`).
   */
  async check(channel?: string): Promise<UpdateCheck> {
    const state = await this.readState();
    const selectedChannel = channel ?? DEFAULT_UPDATE_CHANNEL;
    assertChannel(selectedChannel);
    const availableVersion = await this.registry.resolveVersion(selectedChannel);
    const order = compareSemver(availableVersion, state.current.version);
    return {
      channel: state.channel,
      current: state.current,
      ...(state.previous === undefined ? {} : { previous: state.previous }),
      ...(state.lastCheckAt === undefined ? {} : { lastCheckAt: state.lastCheckAt }),
      availableChannel: selectedChannel,
      availableVersion,
      updateAvailable: order > 0 || (order === 0 && state.channel !== selectedChannel),
    };
  }

  /**
   * Install `version` below `versions/` unless it is already there, validating
   * either way, and return its package root. Staging keeps a failed install
   * out of the versions directory.
   */
  private async materializeVersion(version: string, progress: Progress): Promise<Installation> {
    await mkdir(this.versionsRoot, { recursive: true, mode: 0o700 });
    const finalPrefix = join(this.versionsRoot, version);
    const installation: Installation = {
      version,
      packageRoot: join(finalPrefix, "node_modules", "@neralabs", "rerail"),
    };
    if (existsSync(installation.packageRoot)) {
      await this.validateOrRepair(installation, progress);
      return installation;
    }
    const stagingPrefix = join(this.versionsRoot, `.${version}.${randomUUID()}.staging`);
    try {
      await this.registry.installVersion(version, stagingPrefix, progress);
      const staged = { version, packageRoot: join(stagingPrefix, "node_modules", "@neralabs", "rerail") };
      await progress.step(`Checking that Rerail ${version} starts`, async () => await this.validate(staged), VALIDATION_STALL);
      await this.renameStaging(stagingPrefix, finalPrefix);
    } catch (error) {
      await this.removeStaging(stagingPrefix, error);
      throw error;
    }
    return installation;
  }

  /**
   * Removes the staging folder of an install that failed with `failure`. When that fails too, the error thrown carries
   * both, `failure` first: its message leads with why the install failed, then names the folder left behind and why.
   */
  private async removeStaging(stagingPrefix: string, failure: unknown): Promise<void> {
    try {
      await removeWithRetry(stagingPrefix, { platform: this.platform });
    } catch (cleanup) {
      const reason = (error: unknown): string => (error instanceof Error ? error.message : String(error));
      throw new AggregateError(
        [failure, cleanup],
        `${reason(failure)}; the staging folder ${stagingPrefix} it left could not be removed: ${reason(cleanup)}`,
      );
    }
  }

  /**
   * Windows denies renaming a directory for a moment after its files were loaded or written: the health-check
   * children have exited but their handles, or an antivirus scan of the new native modules, linger. Retry for a
   * few seconds, as npm does, instead of failing the install.
   */
  private async renameStaging(stagingPrefix: string, finalPrefix: string): Promise<void> {
    await renameWithRetry(stagingPrefix, finalPrefix, { platform: this.platform, retryMs: STAGING_RENAME_RETRY_MS });
  }

  /**
   * An installed version fails validation after a Node upgrade because its SQLite binding was built for the old
   * ABI. Rebuild it once and validate again; when the binding was never the problem, the original failure stands.
   */
  private async validateOrRepair(installation: Installation, progress: Progress): Promise<void> {
    // The repair writes its own lines, so it runs outside any step.
    const validate = async () => await progress.step(
      `Checking that Rerail ${installation.version} starts`,
      async () => await this.validate(installation),
      VALIDATION_STALL,
    );
    try {
      await validate();
    } catch (error) {
      await this.stopDaemonUsing(installation.packageRoot);
      const { rebuilt } = await this.repair(installation.packageRoot);
      if (!rebuilt) throw error;
      await validate();
    }
  }

  /** Whether an installation lives in the managed versions directory (as opposed to an npx cache or a checkout). */
  private isManaged(installation: Installation): boolean {
    const path = relative(resolve(this.versionsRoot), resolve(installation.packageRoot));
    return path !== "" && path !== ".." && !path.startsWith(`..${sep}`) && !isAbsolute(path);
  }

  /**
   * The error an update that failed before switching versions throws, once it has recorded the check and, where the
   * person named one, the channel (a failed bare update leaves the recorded channel as it was). Where the new version
   * was staged apart, its message adds what is still active and that nothing else changed, unless that channel was
   * recorded. Where a version was being repaired in place, or a staging folder could not be removed (an
   * `AggregateError`, from `removeStaging`), something was changed: the error is thrown as it is.
   */
  private async stoppedUpdate(error: unknown, state: UpdateState, channel: string | undefined, checkedAt: string, repairing: boolean): Promise<unknown> {
    const saved = await this.writeState({ ...state, channel: channel ?? state.channel, lastCheckAt: checkedAt }).then(() => true, () => false);
    if (repairing || !(error instanceof Error) || error instanceof AggregateError) return error;
    const recorded = saved ? changedChannel(channel, state.channel) : undefined;
    return new Error(`${error.message}\n${stoppedUpdateLine(error, state.current.version, recorded)}`, { cause: error });
  }

  /**
   * Installs and activates the newest version on `channel`, reporting each step to `progress`, and records the channel,
   * which `rerail packs update` follows. Without a channel it is `latest`, whatever channel is recorded, and recorded
   * only once `latest` has the version running or a newer one: a computer on a `next` build newer than `latest` keeps
   * that version and its channel, so it stays marked Pre-release until `latest` reaches it.
   */
  async update(channel?: string, progress: Progress = NO_PROGRESS): Promise<UpdateResult> {
    return await this.withLock(async () => {
      const state = await this.readState();
      const selectedChannel = channel ?? DEFAULT_UPDATE_CHANNEL;
      assertChannel(selectedChannel);
      const checkedAt = this.now().toISOString();
      let next: Installation;
      // Until a version is repaired in place, a failure leaves every installed version as it was.
      let repairing = false;
      try {
        const availableVersion = await progress.step(
          `Checking npm for the newest Rerail on ${selectedChannel}`,
          async () => await this.registry.resolveVersion(selectedChannel),
          npmStall(NPM_QUERY_STALL_MS, NPM_QUERY_TIMEOUT_MS),
        );
        const order = compareSemver(availableVersion, state.current.version);
        if (order <= 0) {
          // The installed version stays current while Node's ABI may not have: repair it in place rather than skip it.
          repairing = true;
          await this.validateOrRepair(state.current, progress);
          // A channel given is recorded; `latest` by default only once it has this version (a newer one installs).
          const recorded = channel ?? (order === 0 ? selectedChannel : state.channel);
          await this.writeState({ ...state, channel: recorded, lastCheckAt: checkedAt });
          return await this.updated(false, state.channel, { channel: selectedChannel, version: availableVersion });
        }
        // A version already in its folder is checked there, and repaired in place where it does not load.
        repairing = existsSync(join(this.versionsRoot, availableVersion, "node_modules", "@neralabs", "rerail"));
        next = await this.materializeVersion(availableVersion, progress);
      } catch (error) {
        throw await this.stoppedUpdate(error, state, channel, checkedAt, repairing);
      }
      await progress.step(`Switching to Rerail ${next.version}`, async () => await this.writeState({
        schemaVersion: 1,
        channel: selectedChannel,
        current: next,
        previous: state.current,
        lastCheckAt: checkedAt,
      }));
      return await this.updated(true, state.channel, { channel: selectedChannel, version: next.version });
    });
  }

  private async updated(changed: boolean, channelBefore: string, asked: { channel: string; version: string }): Promise<UpdateResult> {
    const status = await this.status();
    return { ...status, changed, asked, ...(status.channel === channelBefore ? {} : { channelBefore }) };
  }

  /**
   * Record `next` as the active installation, re-point `current`, and refresh
   * the launcher. A previous managed version is recorded (`update status`, and
   * what an update names as newly left out); an unmanaged one (npx cache,
   * checkout) is not, since it may vanish at any time. Callers hold the update
   * lock.
   */
  private async adopt(next: Installation): Promise<UpdateResult> {
    const state = await this.readState();
    const unchanged = resolve(state.current.packageRoot) === resolve(next.packageRoot);
    let previous: Installation | undefined;
    if (unchanged) {
      previous = state.previous;
    } else if (this.isManaged(state.current)) {
      previous = state.current;
    }
    await this.writeState({
      schemaVersion: 1,
      channel: state.channel,
      current: next,
      ...(previous === undefined ? {} : { previous }),
      ...(state.lastCheckAt === undefined ? {} : { lastCheckAt: state.lastCheckAt }),
    });
    return { ...(await this.status()), changed: !unchanged };
  }

  /**
   * Bootstrap: make `version` the managed, active installation regardless of
   * what is active now. This is how `npx @neralabs/rerail setup` turns the
   * ephemeral npx copy it runs from into a durable install under `versions/`.
   */
  async install(version = this.packageVersion, progress: Progress = NO_PROGRESS): Promise<UpdateResult> {
    parseSemver(version);
    // A failed install leaves no folder of its own behind (set-up says nothing was changed). `versions/`, when this run
    // made it and it is still empty, goes while the update lock is held, so it is this run's own; the `locks/` it made
    // goes with the lock (`withLock`'s `firstInstall`); then the home, on a first install, once it is empty. Another
    // install that found no home either and lost the lock removes nothing of the one that holds it.
    const created = [this.versionsRoot, this.home].filter(path => !existsSync(path));
    try {
      return await this.withLock(async () => {
        try {
          return await this.adopt(await this.materializeVersion(version, progress));
        } catch (error) {
          if (created.includes(this.versionsRoot)) await rmdir(this.versionsRoot).catch(() => undefined);
          throw error;
        }
      }, true);
    } catch (error) {
      if (created.includes(this.home)) await rmdir(this.home).catch(() => undefined);
      throw error;
    }
  }

  /**
   * Point `current` and the launcher at a package root that stays where it is —
   * a checkout, as `rerail install --root` uses. Recording it as the current
   * installation keeps `status`, the daemon, and the symlink telling the same
   * story; `isManaged` still reports it as unmanaged, so `update` replaces it
   * rather than recording it as the previous version.
   */
  async activateRoot(packageRoot: string): Promise<UpdateResult> {
    const root = resolve(packageRoot);
    const manifestPath = join(root, "package.json");
    const manifest = JSON.parse(await readFile(manifestPath, "utf8")) as Record<string, unknown>;
    const { version } = manifest;
    if (typeof version !== "string") throw new Error(`No package version in ${manifestPath}`);
    parseSemver(version);
    return await this.withLock(async () => await this.adopt({ version, packageRoot: root }));
  }

}
