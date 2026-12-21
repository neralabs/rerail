#!/usr/bin/env node

import { existsSync } from "node:fs";
import { join, resolve } from "node:path";
import { spawn } from "../engine/child-process.js";
import { requireExperiment } from "../engine/experimental-features.js";
import { ADAPTER_CAPABILITIES, type RerailHost } from "../engine/adapter-contract.js";
import { ENTRY_POINTS, PACKAGE_ROOT as packageRoot, RERAIL_PACKAGE_NAME } from "../engine/package-root.js";
import { claudeWorkspace } from "../hosts/claude/claude-event-adapter.js";
import { readRerailSummary, readRulesDashboard, type RerailSummaryRead } from "../presentation/session-presentation.js";
import { renderRerailSummary, type RerailSummaryInput } from "../harness/rerail-summary.js";
import { rerailNeverStartedHere } from "../harness/off-here.js";
import {
  assertLocalEngineEntitlement,
  authorizedUpdateChannel,
  runActivateCommand,
  runActivationRequestCommand,
  runProfileCommand,
  signedUpdatePolicy,
  takeOption,
  type SignedUpdatePolicy,
} from "./activation-cli.js";
import { CustomerActivationManager, CustomerProfileStore } from "../activation/customer-profile.js";
import {
  idRefusedStatus, onRuleCount, readOnlyStartState, readWorkspaceStatus, startedRepositories, stopRerail, unacceptedStatusMessage, workspaceSetUp, workspaceStartState, type RepositoryStopOptions,
} from "../runtime/repository-start.js";
import type { CheckoutContext } from "../engine/catalog/repository-model.js";
import { repositoryFolderName, repositoryName } from "../engine/catalog/repository-identity.js";
import { gitExecutable, GitUnavailableError } from "../engine/git.js";
import { checkSetupAnswer, setupAgents, setupPacks, startRerail } from "./repository-setup.js";
import { CURSOR_CLOUD_FLAG, startForCursorCloud } from "../hosts/cursor/cursor-cloud-start.js";
import { isPreSetupHealthCheck, skipsSessionsApproval, startForPreSetupHealthCheck } from "../runtime/pre-setup-health-check.js";
import {
  assertHostBindable,
  DAEMON_TRANSPORT_FLAGS,
  DAEMON_TRANSPORT_OPTIONS,
  DEFAULT_DAEMON_HOST,
  loopbackOnlyNotice,
  parseArguments,
  parseDaemonTransport,
  parsePort,
  parsePublicHosts,
  type ParsedArguments,
} from "../daemon/daemon.js";
import { commitEveryWriteDurably, DatabaseUpgradeWaitError, defaultRerailDatabasePath, openRerailDatabase, RERAIL_DATABASE_FILE, upgradeNoticeLines } from "../engine/storage/database.js";
import {
  commandOpeningLine,
  dashboardAccessLink,
  dashboardCode,
  dashboardLink,
  DASHBOARD_CODE_TTL_MS,
  daemonNotRunningMessage,
  daemonUpgrading,
  foundRunning,
  homeDaemonInStart,
  lookupDaemon,
  NOT_HOME_DAEMON_NOTE,
  olderDaemonMessage,
  olderDaemonReplacedMessage,
  openDashboardFromCommand,
  startDaemon,
  startingDaemonNoticeTo,
  upgradingWords,
  HOOK_EVENTS_KEPT,
  STOP_ANSWERS,
  recordPersonPathAtStop,
  stopDaemon,
  keepAutostartClaim,
  DAEMON_LOG_FILE,
  type DaemonLaunchOptions,
  type DaemonLookup,
  type DaemonState,
  type CommandOpening,
  type RunningDaemon,
} from "../runtime/daemon-control.js";
import { databaseDamageLine, databaseDamageObserved, DATABASE_RECOVERY_ADVICE, sqliteCorruption } from "../engine/storage/damage/database-damage.js";
import { deviceSecretStore } from "../activation/device-keystore.js";
import { runRerailMcpBridge } from "../api/mcp-bridge.js";
import { runResetCommand, runRulesCommand, updateWithSnapshot } from "./project-cli.js";
import { runScrubCommand } from "./scrub-cli.js";
import { cliRecordedBy, lookupCheckout, parentCheckouts, recordCheckout, refuseUnacceptedForAgent } from "../engine/catalog/repository-registry.js";
import { listRepositoryRules, setUpRepository } from "../engine/catalog/rule-configuration.js";
import { installedPackDirectories, loadRuleCatalog } from "../engine/catalog/rule-catalog.js";
import { MOCK_CONVERSATION_RULES, MOCK_CODE_RULES, seedRerailDatabase } from "./seed.js";
import { runAuditCommand } from "./audit-cli.js";
import { deleteNamedAnalysisScope } from "../engine/native/analysis-scope.js";
import { listAnalysisStores, retireAnalysisStore } from "../engine/native/analysis-store-retirement.js";
import { runProvenanceCommand } from "./provenance/provenance-cli.js";
import { describeRemoteStatus, runRemoteCommand } from "./remote-cli.js";
import { RemoteOutbox } from "../runtime/remote-outbox.js";
import { runRuleDraftCommand } from "./rule-draft.js";
import { runRuleEvidenceCommand } from "./rule-evidence.js";
import { libraryRuleMigrationStatusLines, runRuleMigrationCommand } from "./migration/rule-migration-cli.js";
import { runEngineCommand } from "./engine-cli.js";
import { hasHelpFlag, isHelpAction, packageManifest, type PackageManifest, usage, writeCommandUsage } from "./usage/usage.js";
import { runShowMeCommand } from "./show-me.js";
import { endOnceWritten, runMergeAssistCommand } from "./merge-assist-cli.js";
import { runSupportBundleCommand } from "./support-bundle.js";
import { refreshPacksForCore, runPacksCommand } from "./packs-cli.js";
import { needsInstalledPackRefresh } from "../setup/installed-pack-refresh.js";
import { installedPackRefreshPending } from "../engine/catalog/migration/installed-pack-refresh-state.js";
import { runConfigCommand } from "./config/config-cli.js";
import { runMigrateCommand, terminalAsk } from "./migration/migrate-cli.js";
import { pendingMigrationLines } from "../engine/migration/pending-migrations.js";
import { runFeedbackCommand } from "./feedback-cli.js";
import {
  CARRIED_FLAG_NAMES, carriedFlags, errorStep, JSON_FLAG, machinePlace, runInstallCommand, runSetupCommand, setupAnswerCommand, setupEnvironment, setupIo,
  startStep, type CarriedFlags, type SetupContext,
} from "./setup-cli.js";
import { checkNodeVersion } from "../setup/node-version.js";
import { codingAgentHome, codingAgentStates, managedInstall, registrationRoot, type CodingAgentState, type ManagedInstall } from "../setup/coding-agents.js";
import { missingClaudeHookScripts } from "../setup/registered-hooks.js";
import { HOOK_FAILURE_WINDOW_MS, hookFailureLines, lateCheckLines, readHookFailures, untakenWaitingLines } from "../engine/storage/hook-records/hook-failures.js";
import { hostsWithSessions, lastObservedEventAt } from "../runtime/session-store.js";
import { modelStatusLine } from "../engine/native/model-status.js";
import { andList, SETUP_FLAGS } from "../harness/setup-screens.js";
import { CURRENT_LINK, defaultRerailHome } from "../engine/storage/rerail-home.js";
import {
  ManagedUpdater,
  type UpdateCheck,
  type UpdateResult,
  type UpdateStatus,
} from "../setup/updater.js";
import { npmPackStore, packsLeftOutByCore } from "../setup/rule-pack-store.js";
import { CHANNEL_VARIABLE, checkoutChannel, updateChannelSlot } from "../setup/configuration-resolution.js";
import { isRerailChannel } from "../engine/catalog/repository-rules/repository-manifest.js";
import { formatDuration, streamProgress } from "../runtime/progress.js";

const MANAGED_CHILD_ARGUMENT = "--rerail-managed-child";

/**
 * Set-up as a person runs it with no managed install: through npx, since the `rerail` launcher runs
 * `<home>/current` and fails while that holds no install. Set-up installs a version and points `current` at it.
 */
const SETUP_STEP = `npx ${RERAIL_PACKAGE_NAME} setup`;

async function runChild(command: string, args: readonly string[], environment = process.env): Promise<number> {
  const { promise, resolve: resolveExit, reject } = Promise.withResolvers<number>();
  const child = spawn(command, [...args], { env: environment, stdio: "inherit" });
  child.once("error", reject);
  child.once("exit", (code, signal) => {
    if (signal !== null) {
      process.kill(process.pid, signal);
      return;
    }
    resolveExit(code ?? 1);
  });
  return await promise;
}

function printStatus(status: UpdateStatus): void {
  process.stdout.write(`Channel: ${status.channel}\n`);
  process.stdout.write(`Current: ${status.current.version}\n`);
  process.stdout.write(`Location: ${status.current.packageRoot}\n`);
  process.stdout.write(`Previous: ${status.previous?.version ?? "none"}\n`);
  process.stdout.write(`Last check: ${status.lastCheckAt ?? "never"}\n`);
}

/**
 * What an update did and how long it took, and, when it changed the active core, the installed rule packs that
 * version leaves out by their core range: every repository that adds one runs none of its rules until a version that
 * fits is in.
 */
function printUpdateResult(result: UpdateResult, home: string, tookMs: number): void {
  const from = result.previous === undefined ? "" : `${result.previous.version} → `;
  process.stdout.write(result.changed
    ? `Updated Rerail ${from}${result.current.version} in ${formatDuration(tookMs)}; new harness sessions will use it.\n`
    : `${unchangedLine(result)}\n`);
  if (result.channelBefore !== undefined) process.stdout.write(`Rerail and its rule packs now update from ${result.channel}, not ${result.channelBefore}.\n`);
  if (!result.changed) return;
  const leftOut = packsLeftOutByCore(home, result.current.version, result.previous?.version);
  if (leftOut.length > 0) process.stdout.write(`${leftOutPackLines(result.current.version, leftOut).join("\n")}\n`);
}

/**
 * What an update that installed nothing says: the version is current, or, ahead of the channel asked about (a `next`
 * build `latest` has not reached), that it stays.
 */
function unchangedLine({ current, channel, asked }: UpdateResult): string {
  if (asked === undefined || asked.version === current.version) return `Rerail ${current.version} is current for channel ${asked?.channel ?? channel}.`;
  return `Rerail ${current.version} is newer than ${asked.version} on ${asked.channel}, so it stays until ${asked.channel} reaches it.`;
}

/** The installed rule packs core `coreVersion` leaves out, each with why, and how to install a version that fits. */
function leftOutPackLines(coreVersion: string, leftOut: readonly string[]): string[] {
  const one = leftOut.length === 1;
  return [
    `Rerail ${coreVersion} leaves out ${one ? "this rule pack" : `these ${leftOut.length} rule packs`}, so repositories that add ${one ? "it run none of its" : "them run none of their"} rules:`,
    ...leftOut.map(line => `  ${line}`),
    "Once your coding agents are refreshed, `rerail packs update` moves each rule pack to the newest version that fits; one with no such version stays left out.",
  ];
}

/**
 * After an update, whether or not it changed core, since packs are released without it: the version `current` names
 * moves each installed rule pack to the newest version it loads (`rerail packs update`), as its own CLI, so a pack made
 * for that core is checked by that core's engine. Nothing to do with no pack installed.
 */
async function updatePacksWithActiveVersion(home: string, updater: ManagedUpdater, channel: string | undefined, profile: string | undefined): Promise<number> {
  if (installedPackDirectories(home).length === 0) return 0;
  // The packs follow the channel core was updated on: as the caller's channel (`RERAIL_CHANNEL`), which the checkout's
  // file outranks as it did for core, and a signed profile's recorded channel too. A dist-tag that is no channel is the
  // recorded one already.
  const environment = Object.fromEntries(Object.entries(process.env).filter(([name]) => name !== CHANNEL_VARIABLE));
  const env = channel !== undefined && isRerailChannel(channel) ? { ...environment, [CHANNEL_VARIABLE]: channel } : environment;
  // A profile `--profile` named for the update holds the packs too: the child reads it as this run did (a selected
  // profile it reads on its own).
  const held = profile === undefined ? [] : ["--profile", profile];
  return await runChild(process.execPath, [join(updater.currentLink, ENTRY_POINTS.cli), MANAGED_CHILD_ARGUMENT, ...held, "packs", "update"], env);
}

/**
 * Whether a signed profile restricts the update channel, so `packs update` keeps the recorded one. A profile `--profile`
 * names that cannot be loaded fails the command, as it does `rerail update`. A selected one that cannot be loaded
 * (expired, not yet valid) counts as a restriction: the recorded channel is kept, as before Decision 0807, rather than
 * leave the packs without an update.
 */
async function restrictsChannel(context: CommandContext): Promise<boolean> {
  try {
    return await signedUpdatePolicy(context.activation, context.profileStore, context.profile) !== undefined;
  } catch (error) {
    if (context.profile !== undefined) throw error;
    return true;
  }
}

function selectedChannel(args: readonly string[]): string | undefined {
  const index = args.indexOf("--channel");
  if (index === -1) return undefined;
  const value = args[index + 1];
  if (value === undefined || value.startsWith("--")) throw new Error("--channel requires an npm dist-tag");
  return value;
}

function printDaemon(daemon: RunningDaemon): void {
  const { state, health } = daemon;
  process.stdout.write(`Rerail daemon ${state.version} running at ${state.url} (pid ${state.pid}, ${health.ui} UI)\n`);
  process.stdout.write(`Database: ${health.database.path}${health.database.exists ? "" : " (not created yet)"}\n`);
  process.stdout.write(health.native.ok
    ? `Engine: ok (version ${health.native.kernelVersion})\n`
    : `Engine: unavailable: ${health.native.error}\n`);
  process.stdout.write(`${modelStatusLine(health.model)}\n`);
  // Started with a TLS key others can read, it serves this computer alone, over plain http, until the key is fixed.
  if (state.remoteRefused !== undefined) process.stdout.write(`${loopbackOnlyNotice(state.remoteRefused)}\n`);
  if (state.portTaken !== undefined) process.stdout.write(`${portTakenNotice(state.portTaken, state.port)}\n`);
}

/**
 * What `rerail status` and `rerail daemon start` say of a daemon that found the port it tried first held by another
 * process: dashboard tabs and links still point there, at that process.
 */
function portTakenNotice(taken: number, port: number): string {
  return `Port ${taken}, where dashboard links and open dashboard tabs point, is held by another process, so the daemon listens on ${port}. `
    + `Close dashboard tabs still open on port ${taken}, and find out what holds it.`;
}

async function runDaemonStartCommand(args: readonly string[], home: string): Promise<number> {
  const parsed = parseArguments(
    args,
    { flags: ["--dev", "--open", "--allow-remote", ...DAEMON_TRANSPORT_FLAGS], options: ["--port", "--host", "--public-host", "--workspace-root", ...DAEMON_TRANSPORT_OPTIONS] },
    argument => `Unknown daemon start option: ${argument}\n\n${usage()}`,
  );
  const launch = daemonStartLaunch(parsed);
  // A daemon still in its start, one set-up or another start launched, is waited for; the person is told whose.
  const result = await startDaemon({ home, packageRoot, onWaiting: startingDaemonNoticeTo(home) }, launch);
  if (result.replaced !== undefined) process.stdout.write(`${olderDaemonReplacedMessage(result.replaced)}\n`);
  if (!result.started) process.stdout.write("The Rerail daemon is already running.\n");
  printDaemon(result.daemon);
  process.stdout.write(`Logs: ${join(home, DAEMON_LOG_FILE)}\n`);
  await printDashboardLink(result.daemon.state);
  if (parsed.flags.has("--open")) reportOpening(await openDashboardFromCommand(result.daemon.state.url, process.stdout), result.daemon.state.url);
  return remoteAccessExit(launch, result.daemon.state);
}

/**
 * The exit code of a `rerail daemon start` whose daemon, started or found, runs: 1 when the start asked for other
 * machines (`--allow-remote`, `--public-host`) and the daemon serves this computer alone (`remoteRefused`), as for a
 * start that fails, so a script or a remote client never takes it for started as asked, with the refusal on stderr;
 * the loopback daemon keeps running. 0 for every other start.
 */
function remoteAccessExit(launch: DaemonLaunchOptions, state: DaemonState): number {
  const askedRemote = launch.allowRemote === true || launch.publicHosts !== undefined;
  if (!askedRemote || state.remoteRefused === undefined) return 0;
  process.stderr.write(`rerail: other machines cannot reach this daemon, though this start asked for them, until its TLS key is fixed: ${state.remoteRefused}. Then run rerail daemon stop and this start again.\n`);
  return 1;
}

/** What `rerail daemon start`'s flags and options launch: where the daemon binds and answers, its port and its folder. */
function daemonStartLaunch(parsed: ParsedArguments): DaemonLaunchOptions {
  const port = parsed.options.get("--port");
  // The folder the daemon serves and looks for Git from, when the launcher runs elsewhere (autostart runs it in the home).
  const workspaceRoot = parsed.options.get("--workspace-root");
  return {
    dev: parsed.flags.has("--dev"),
    ...daemonStartReach(parsed),
    ...(port === undefined ? {} : { port: parsePort(port) }),
    ...(workspaceRoot === undefined ? {} : { cwd: resolve(workspaceRoot) }),
  };
}

/**
 * Where `rerail daemon start` asks the daemon to bind and answer, and how it serves, checked as the daemon checks them:
 * `--host` (off loopback only with `--allow-remote`), `--public-host`, and https or plain http.
 */
function daemonStartReach({ flags, options }: ParsedArguments): Pick<DaemonLaunchOptions, "host" | "allowRemote" | "publicHosts" | "tls" | "insecureHttp"> {
  const host = options.get("--host");
  if (host !== undefined) assertHostBindable(host, flags.has("--allow-remote"));
  const publicHosts = parsePublicHosts(options.get("--public-host"));
  const transport = parseDaemonTransport({ flags, options }, host ?? DEFAULT_DAEMON_HOST, publicHosts);
  return {
    ...(host === undefined ? {} : { host }),
    ...(flags.has("--allow-remote") ? { allowRemote: true } : {}),
    ...(publicHosts.length === 0 ? {} : { publicHosts }),
    ...transport,
  };
}

/**
 * The dashboard link for the person at a terminal, starting or finding the daemon: it carries a one-time code the
 * daemon issued for it, never the capability. `rerail status` never prints it, and neither does a start whose output is
 * piped, as a coding agent's shell would be: the link would land in its transcript and its provider's logs.
 */
async function printDashboardLink(state: DaemonState): Promise<void> {
  if (state.accessToken === undefined) return;
  if (!process.stdout.isTTY) {
    process.stdout.write("The dashboard needs its access link in a browser; rerail manage opens it, or run rerail daemon start in a terminal to see it.\n");
    return;
  }
  const code = await dashboardCode(state);
  process.stdout.write(code === undefined
    ? `Dashboard: ${state.url} (the daemon gave no access link; rerail manage opens it)\n`
    : `Dashboard link (opens the dashboard once, within ${DASHBOARD_CODE_TTL_MS / 60_000} minutes; until then anyone holding it can read and change your rules): ${dashboardLink(state, code)}\n`);
}

/** Whether a Git Rerail can run is installed, and where it looked when none is. */
function gitLookup(): { found: true } | { found: false; looked: readonly string[] } {
  try {
    gitExecutable();
    return { found: true };
  } catch (error) {
    if (error instanceof GitUnavailableError) return { found: false, looked: error.looked };
    throw error;
  }
}

async function runStatusCommand(home: string): Promise<number> {
  const lookup = await lookupDaemon(home);
  const install = managedInstall(home);
  if (neverSetUp(home, lookup, install)) {
    process.stdout.write(`Rerail is not installed on this computer. Install it with ${SETUP_STEP}.\n`);
    return 3;
  }
  const agents = await connectedCodingAgents(home, install);
  // First, since every other step a line below names runs through the launcher, which needs the install back.
  if (install === "gone") process.stdout.write(`${goneInstallLine(home, agents)}\n`);
  const status = workspaceStatusBesideUpgrade(home, process.cwd());
  process.stdout.write(status.line);
  const code = printStartingDaemon(home, lookup) ?? printDaemonStatus(lookup);
  for (const line of hookHealthLines(home, lookup, install, agents)) process.stdout.write(`${line}\n`);
  for (const line of migrationStatusLines(home, process.cwd(), status.checkout)) process.stdout.write(`${line}\n`);
  printRemoteStatus(home);
  printCodingAgentDataAccess(agents);
  return printDatabaseDamage(code, lookup, status.damagedFile);
}

/**
 * The coding agents connected to the install their registrations name: `<home>/current` while it holds one
 * (`registrationRoot`), and still `current` once its install is gone, since that is what they were connected to.
 */
async function connectedCodingAgents(home: string, install: ManagedInstall): Promise<CodingAgentState[]> {
  const root = install === "gone" ? join(home, CURRENT_LINK) : registrationRoot(home, packageRoot);
  return (await codingAgentStates(root, codingAgentHome())).filter(agent => agent.connected);
}

/**
 * What `rerail status` says once set-up's install is gone (`managedInstall`): Rerail runs in none of the coding agents
 * connected to it, and the `rerail` launcher fails too, so set-up through npx is the one step that runs.
 */
function goneInstallLine(home: string, agents: readonly CodingAgentState[]): string {
  const where = `Rerail's install at ${join(home, CURRENT_LINK)} is gone`;
  const sessions = agents.length === 0 ? "" : `: Rerail does not run in ${andList(agents.map(agent => agent.name))}, so nothing is recorded,`;
  return `${where}${sessions} and the rerail command, which runs from there, does not start. Run ${SETUP_STEP} first.`;
}

/**
 * No managed install, no database and no daemon: Rerail was never set up here, so it is not merely stopped. A `current`
 * whose install is gone still counts as set up: the coding agents connected to it are named.
 */
function neverSetUp(home: string, lookup: DaemonLookup, install: ManagedInstall): boolean {
  return lookup.status === "absent" && install === "absent" && !existsSync(join(home, RERAIL_DATABASE_FILE));
}

/** A hook, the daemon or this command may have been the first reader to meet a damaged page. */
function damagedDatabase(): string | undefined {
  const path = defaultRerailDatabasePath();
  return databaseDamageObserved(path) ? path : undefined;
}

/** Report a damaged file once, keeping the exit codes for a missing or unresponsive daemon. */
function printDatabaseDamage(code: number, lookup: DaemonLookup, local: string | undefined): number {
  const database = lookup.status === "running" ? lookup.health.database : undefined;
  const path = database?.damageObserved ? database.path : local ?? damagedDatabase();
  if (path === undefined) return code;
  process.stdout.write(`${databaseDamageLine(path)}. Hook events may not be recorded. ${DATABASE_RECOVERY_ADVICE}\n`);
  return code === 0 ? 5 : code;
}

/** A locked or damaged database can hide the checkout state. Still print the daemon's status and any recovery steps. */
function workspaceStatusBesideUpgrade(
  home: string,
  workspace: string,
): { readonly line: string; readonly checkout: CheckoutContext | undefined; readonly damagedFile?: string } {
  try {
    return workspaceStatus(home, workspace);
  } catch (error) {
    if (sqliteCorruption(error) !== undefined) {
      return { line: `Rerail in ${repositoryName(workspace)}: unknown, since its database is damaged.\n`, checkout: undefined, damagedFile: defaultRerailDatabasePath() };
    }
    if (!(error instanceof DatabaseUpgradeWaitError)) throw error;
    const until = error.underway === undefined ? "while another process holds the database" : "until the database upgrade finishes";
    return { line: `Rerail in ${repositoryName(workspace)}: unknown ${until}. Run rerail status again then.\n`, checkout: undefined };
  }
}

/** What `rerail status` says of Rerail in `workspace`, reusing the resolved checkout for migration status lines. */
function workspaceStatus(home: string, workspace: string): { readonly line: string; readonly checkout: CheckoutContext | undefined } {
  const { location, state, checkout, unaccepted } = readWorkspaceStatus(workspace, join(home, RERAIL_DATABASE_FILE));
  const name = repositoryFolderName(location);
  const refused = idRefusedStatus(location, name, state);
  if (refused !== undefined) return { line: refused, checkout };
  if (unaccepted) return { line: unacceptedStatusMessage(name), checkout };
  // Without a Git Rerail can run, every folder reads as no repo; say what is actually missing.
  if (!location.git && state === "stopped") return { line: noRepoStatus(workspace), checkout };
  if (state === "stopped") return { line: `Rerail is stopped in ${name}. Start it with rerail start.\n`, checkout };
  if (state === "not-set-up") return { line: `Rerail is on in ${name}, which is not set up yet. Set it up with rerail start.\n`, checkout };
  return { line: `Rerail is on in ${name}.\n`, checkout };
}

/**
 * What `rerail status` says outside a Git repository: that Rerail works in one, and how to start it in one from here;
 * or that it found no Git to tell.
 */
function noRepoStatus(workspace: string): string {
  const git = gitLookup();
  return git.found
    ? `No Git repository here (${workspace}). Rerail works in a Git repository: run rerail status inside one, or start Rerail in one with rerail start --repo <folder>.\n`
    : `Rerail needs Git to tell whether this is a repo, and found none where it looks: ${git.looked.join(", ")}. Install Git, then run rerail status again.\n`;
}

/**
 * Upgrade notices belong to the file, even outside a checkout or when the library rules cannot be read; the migrations
 * `rerail migrate` has pending (`pendingMigrationLines`) come last.
 */
function migrationStatusLines(home: string, workspace: string, checkout: CheckoutContext | undefined): string[] {
  return databaseStatusLines(home, checkout).concat(pendingMigrationLines(home, workspace));
}

/** The database's upgrade notices, and the checkout's custom rules kept on this computer. */
function databaseStatusLines(home: string, checkout: CheckoutContext | undefined): string[] {
  const databasePath = join(home, RERAIL_DATABASE_FILE);
  if (!existsSync(databasePath)) return [];
  let database;
  let notices: string[] = [];
  try {
    database = openRerailDatabase(databasePath, { readonly: true });
    notices = upgradeNoticeLines(database);
    if (checkout === undefined) return notices;
    return notices.concat(libraryRuleMigrationStatusLines(database, loadRuleCatalog(home), checkout.checkoutPath, checkout.repositoryKey));
  } catch {
    return notices;
  } finally {
    database?.$client.close();
  }
}

/** Internal testing: the remote sink, only when a remote is added. */
function printRemoteStatus(home: string): void {
  try {
    for (const remote of new RemoteOutbox({ home }).status()) process.stdout.write(`${describeRemoteStatus(remote)}\n`);
  } catch (error) {
    process.stdout.write(`Remote sink: status unreadable (${error instanceof Error ? error.message : String(error)})\n`);
  }
}

/** For each connected coding agent, whether its tools can read Rerail's data on this computer, and the step that changes it where there is one. */
function printCodingAgentDataAccess(agents: readonly CodingAgentState[]): void {
  for (const agent of agents) {
    // Each sentence names its coding agent, and its step follows it.
    process.stdout.write(`${agent.rerailData.why}\n`);
    if (agent.rerailData.fix !== null) process.stdout.write(`${agent.rerailData.fix}\n`);
  }
}

/**
 * What `rerail status` says of the hooks: Claude Code's registration naming Rerail scripts that are gone, where every
 * hook fails before Rerail runs, the connected coding agents no session of which ever reached Rerail, the hook events
 * Rerail could not record in the last day, with why, those that wait now for the daemon `lookup` found, and those it
 * checked late.
 */
function hookHealthLines(home: string, lookup: DaemonLookup, install: ManagedInstall, agents: readonly CodingAgentState[]): string[] {
  const log = readHookFailures(home, Date.now() - HOOK_FAILURE_WINDOW_MS);
  const recorded = log.failures.length === 0 ? null : lastObservedEventAt(join(home, RERAIL_DATABASE_FILE));
  // A daemon in its start has no daemon.json yet, but takes the events left for it once it answers.
  const daemonPid = lookup.status === "absent" ? homeDaemonInStart(home) : lookup.state.pid;
  const waiting = daemonPid === undefined ? [] : untakenWaitingLines(home, daemonPid);
  return [
    ...claudeScriptLines(install, agents), ...neverRecordedLines(home, install, agents),
    ...hookFailureLines(log, recorded), ...waiting, ...lateCheckLines(log),
  ];
}

/**
 * A connected coding agent can still run nothing of Rerail's: Codex runs no hook the person has not trusted, and every
 * agent loads hooks or extensions only as a session (Cursor: the app) starts, and none of that fails anywhere Rerail
 * could see. Rerail does not read the agents' own settings or records: it goes by its own, and names each connected
 * agent it never recorded a session of while Rerail is on in a repo, each with the step that makes it run Rerail. An
 * agent's first recorded session takes it off the line for good. Silent once the install is gone (the line `rerail
 * status` printed first says nothing runs) or the database cannot be read.
 */
function neverRecordedLines(home: string, install: ManagedInstall, agents: readonly CodingAgentState[]): string[] {
  const connected = agents.filter(agent => agent.connected);
  if (install === "gone" || connected.length === 0) return [];
  const databasePath = join(home, RERAIL_DATABASE_FILE);
  const recorded = hostsWithSessions(databasePath, connected.map(agent => agent.id));
  if (recorded === undefined) return [];
  const missing = connected.filter(agent => !recorded.has(agent.id));
  if (missing.length === 0 || (startedRepositories(databasePath)?.length ?? 0) === 0) return [];
  return [
    `Rerail has recorded no session yet from ${andList(missing.map(agent => agent.name))}, though Rerail is on in a repo. `
      + `To have ${missing.length === 1 ? "it" : "each"} run Rerail:`,
    ...missing.map(agent => `  ${agent.name}: ${RUN_RERAIL_STEP[agent.id]}`),
  ];
}

/**
 * What makes each coding agent run Rerail, as `neverRecordedLines` gives it: a step, not a diagnosis, since Rerail
 * cannot see why an agent never ran it. Codex's app keeps hook trust under Settings > Hooks, its CLI under `/hooks`.
 */
const RUN_RERAIL_STEP: Readonly<Record<RerailHost, string>> = {
  "claude-code": "start a new session in a repo where Rerail is on. Claude Code loads hooks as a session starts; /hooks lists them.",
  codex: "trust Rerail's hooks (in the Codex app, Settings > Hooks lists them as needing review; in the Codex CLI, run /hooks), then start a new session in a repo where Rerail is on.",
  cursor: "restart Cursor, then open a repo where Rerail is on.",
  omp: "start a new session in a repo where Rerail is on. OMP loads Rerail's extension as a session starts.",
  pi: "start a new session in a repo where Rerail is on. Pi loads Rerail's extension as a session starts.",
};

/**
 * Claude Code's registration naming Rerail scripts that are missing, with the step that brings them back. `install
 * --refresh` registers again only the coding agents connected to the root registrations take (`registrationRoot`),
 * which is the running package unless `<home>/current` holds an install, and no registration of that package names a
 * script that is missing, so the refresh would change nothing there and the step is set-up.
 */
function claudeScriptLines(install: ManagedInstall, agents: readonly CodingAgentState[]): string[] {
  // Once the install is gone, the line `rerail status` printed first names Claude Code with every agent connected to it.
  if (install === "gone" && agents.some(agent => agent.id === "claude-code")) return [];
  const missing = missingClaudeHookScripts(codingAgentHome());
  if (missing.length === 0) return [];
  return [
    `Claude Code's Rerail hooks run ${missing.join(", ")}, which ${missing.length === 1 ? "is" : "are"} missing, so every hook fails before Rerail runs and nothing is recorded. Run ${install === "installed" ? "rerail install --refresh" : SETUP_STEP}.`,
  ];
}

/**
 * What `rerail status` says of a daemon still in its start that does not answer yet, with the exit code of a daemon that
 * does not answer: that it is starting (and upgrading the database, if it is), never to stop it, after the note that
 * the lookup removed a daemon.json naming another process when it did. Undefined when the lookup found it answering, found one of a release before the
 * engine's proof, which holds no lock and so can run beside a daemon in its start, or none is in its start.
 */
function printStartingDaemon(home: string, lookup: DaemonLookup): number | undefined {
  if (foundRunning(lookup) || lookup.status === "refused") return undefined;
  const pid = homeDaemonInStart(home);
  if (pid === undefined) return undefined;
  if (lookup.status === "absent" && lookup.notDaemon !== undefined) process.stdout.write(`${NOT_HOME_DAEMON_NOTE}\n`);
  process.stdout.write(`Rerail daemon (pid ${pid})${startingWords(home, pid)}. See ${join(home, DAEMON_LOG_FILE)}\n`);
  return 4;
}

/** What the daemon `pid`, in its start in `home`, is doing: upgrading the database, or starting. */
function startingWords(home: string, pid: number): string {
  const upgrade = daemonUpgrading(home);
  return upgrade?.pid === pid
    ? `: starting, ${upgradingWords(upgrade)}. ${HOOK_EVENTS_KEPT}`
    : " is still starting and does not answer yet";
}

/** What `rerail status` says of the daemon, and the exit code that goes with it. */
function printDaemonStatus(lookup: DaemonLookup): number {
  if (lookup.status !== "running") return printDaemonWithoutHealth(lookup);
  printDaemon({ state: lookup.state, health: lookup.health });
  return lookup.health.healthy === false ? 5 : 0;
}

/**
 * What `rerail status` says of a daemon it has no health of, and the exit code: 3 when none runs, 4 for one that is
 * alive and not answering, refused the capability, or runs a release before the engine's proof, which is asked nothing.
 */
function printDaemonWithoutHealth(lookup: Exclude<DaemonLookup, { status: "running" }>): number {
  if (lookup.status === "absent") {
    if (lookup.notDaemon !== undefined) process.stdout.write(`${NOT_HOME_DAEMON_NOTE}\n`);
    process.stdout.write(`${daemonNotRunningMessage()}\n`);
    return 3;
  }
  process.stdout.write(`${daemonWithoutHealthLine(lookup)}\n`);
  return 4;
}

/** The line {@link printDaemonWithoutHealth} prints for a daemon that is alive. */
function daemonWithoutHealthLine(lookup: Exclude<DaemonLookup, { status: "absent" | "running" }>): string {
  if (lookup.status === "unresponsive") {
    return `Rerail daemon pid ${lookup.state.pid} is alive but not answering at ${lookup.state.url}; run rerail daemon stop, then rerail daemon start.`;
  }
  if (lookup.status === "refused") {
    return `Rerail daemon pid ${lookup.state.pid} at ${lookup.state.url} refused the access capability in daemon.json (401); run rerail daemon stop, then rerail daemon start.`;
  }
  return olderDaemonMessage(lookup.state);
}

/**
 * Store throwaway mock rules in the library, add them to this checkout's repository (only the first conversation
 * rule on) and set it up; then a session and work links for it.
 */
function runSeedCommand(args: readonly string[]): number {
  if (hasHelpFlag(args)) return writeCommandUsage("seed");
  parseArguments(args, { flags: [], options: [] }, argument => `Unknown seed option: ${argument}\n\n${usage()}`);
  const databasePath = defaultRerailDatabasePath();
  const database = openRerailDatabase(databasePath);
  let result;
  try {
    const by = cliRecordedBy();
    const checkout = recordCheckout(database, process.cwd(), by);
    refuseUnacceptedForAgent(database, checkout, by);
    const { repositoryKey } = checkout;
    result = seedRerailDatabase(databasePath, { repositoryId: repositoryKey });
    setUpRepository(database, repositoryKey, {
      packs: [],
      rules: [...MOCK_CODE_RULES, ...MOCK_CONVERSATION_RULES].map(rule => ({ sourceKind: "library_rule" as const, sourceId: rule.id, folder: "" })),
      settings: MOCK_CONVERSATION_RULES.slice(1).map(rule => ({
        owner: { kind: "repository" as const, repositoryKey }, folder: "", targetKind: "rule" as const, targetId: rule.id, on: false, mode: null,
      })),
    });
  } finally {
    database.$client.close();
  }
  process.stdout.write(
    `Seeded ${databasePath}: ${result.codeRules} code rules, `
    + `${result.conversationRules} conversation rules added to this repository, ${result.sessions} session, ${result.events} events, `
    + `${result.workLinks} work links.\n`,
  );
  return 0;
}

/** What a command says once it asked for `page` to open ({@link commandOpeningLine}). */
function reportOpening(opening: CommandOpening, page: string): void {
  process.stdout.write(`${commandOpeningLine(opening, page)}\n`);
}

/**
 * The rules page of the daemon serving this checkout, opened in a browser; `--print` only reports the URL. At a
 * terminal the printed URL carries a one-time access code, so it opens once in any browser of this machine, and the
 * page opens here with a code of its own. Piped, as a coding agent runs it, the URL is the plain one and the daemon
 * opens the page, so the code never reaches the agent's output.
 */
async function runManageCommand(args: readonly string[]): Promise<number> {
  if (hasHelpFlag(args)) return writeCommandUsage("manage");
  const { flags } = parseArguments(args, { flags: ["--print"], options: [] }, argument => `Unknown manage option: ${argument}\n\n${usage()}`);
  const page = await readRulesDashboard({ cwd: claudeWorkspace(process.cwd()) });
  if (page.url === null) {
    process.stdout.write(`Rerail is not running for this checkout (${page.reason}). Check rerail status, or start the daemon with rerail daemon start --open.\n`);
    return 3;
  }
  process.stdout.write(`${process.stdout.isTTY ? await dashboardAccessLink(page.url, defaultRerailHome()) : page.url}\n`);
  if (!flags.has("--print")) reportOpening(await openDashboardFromCommand(page.url, process.stdout), page.url);
  return 0;
}

async function dispatchToManagedVersion(args: readonly string[], updater: ManagedUpdater): Promise<number | undefined> {
  const state = await updater.readState();
  if (resolve(state.current.packageRoot) === packageRoot) return undefined;
  const managedCli = join(state.current.packageRoot, ENTRY_POINTS.cli);
  if (!existsSync(managedCli)) {
    throw new Error(`Active Rerail launcher is missing: ${managedCli}. Run ${SETUP_STEP} to install Rerail again.`);
  }
  return await runChild(process.execPath, [managedCli, MANAGED_CHILD_ARGUMENT, ...args]);
}

/**
 * The persistent event stream for out-of-process hosts. It never checks for or installs updates; `rerail update` is the only way a new version arrives.
 * Internal testing: `rerail events`; the hooks of the released coding agents do not use it.
 */
async function runEvents(policy?: SignedUpdatePolicy): Promise<number> {
  assertLocalEngineEntitlement(policy);
  return await runChild(process.execPath, [join(packageRoot, ENTRY_POINTS.eventStream)]);
}

/** `rerail update check`: the status, and the version `latest` (or the channel given) offers. */
function printUpdateCheck(result: UpdateCheck): void {
  printStatus(result);
  process.stdout.write(`Available on ${result.availableChannel}: ${result.availableVersion}\n`);
  process.stdout.write(`Update available: ${result.updateAvailable ? "yes" : "no"}\n`);
}

/** Whether `args` for `rerail update` asks for help, and which subcommand (`check` or `status`) if any. */
function updateHelpTarget(args: readonly string[]): { subcommand?: string } | undefined {
  const action = args[0];
  if (isHelpAction(action)) return {};
  if ((action === "status" || action === "check") && hasHelpFlag(args.slice(1))) return { subcommand: action };
  if ((action === undefined || action === "--channel") && hasHelpFlag(args)) return {};
  return undefined;
}

async function runUpdateCommand(
  args: readonly string[],
  updater: ManagedUpdater,
  home: string,
  policy?: SignedUpdatePolicy,
  profile?: string,
): Promise<number> {
  const action = args[0];
  if (action === "status") {
    printStatus(await updater.status());
    return 0;
  }
  // The channel slot (Decision 0807): the one this checkout's `.rerail/rerail.json` names, else `--channel` or
  // `RERAIL_CHANNEL`, else `latest` (the updater's own default); under a signed profile, its channel.
  const slot = updateChannelSlot(checkoutChannel(process.cwd()), selectedChannel(args), process.env, policy?.channel);
  if (slot.note !== undefined) process.stderr.write(`${slot.note}\n`);
  const channel = authorizedUpdateChannel(policy, slot.channel);
  if (action === "check") {
    printUpdateCheck(await updater.check(channel));
    return 0;
  }
  if (action !== undefined && action !== "--channel") throw new Error(`Unknown update action: ${action}`);
  // Each step on stderr as it starts, with how long it has run: npm is silent while it downloads.
  const progress = streamProgress(process.stderr);
  const started = Date.now();
  const result = await updateWithSnapshot(updater, join(home, RERAIL_DATABASE_FILE), channel, progress);
  printUpdateResult(result, home, Date.now() - started);
  // Newer version or not, the version `current` names registers itself again, as its own CLI, with every coding agent
  // already connected (`install --refresh`): its commands, skills and hooks arrive and the ones it retired go. A failure
  // leaves that version active and exits non-zero, naming the command to run once the configuration is fixed. Reading
  // the Claude Code status-line record loads `node:sqlite`, whose experimental warning is not the update's to report.
  const refreshed = await runChild(process.execPath, [
    "--disable-warning=ExperimentalWarning",
    join(updater.currentLink, ENTRY_POINTS.cli),
    MANAGED_CHILD_ARGUMENT,
    "install",
    "--refresh",
  ]);
  // The refresh's failure stays the last thing said, and the packs wait for a refresh that worked.
  if (refreshed !== 0) return refreshed;
  return await updatePacksWithActiveVersion(home, updater, channel, profile);
}

/**
 * Rules on in `workspace`'s checkout, from its repository's configuration, for `/rerail` where the coding agent cannot name its session. A status read: it never
 * writes, and where the configuration cannot be read (busy, or the checkout not recorded) the summary drops the count
 * lines rather than failing.
 */
function repositoryRuleCount(workspace: string): number | null {
  const databasePath = defaultRerailDatabasePath();
  if (!existsSync(databasePath)) return null;
  let database;
  try {
    database = openRerailDatabase(databasePath, { readonly: true });
    const checkout = lookupCheckout(database, workspace);
    if (checkout === undefined) return null;
    return onRuleCount(database, checkout);
  } catch (error) {
    process.stderr.write(`rerail: could not count this repo's rules: ${error instanceof Error ? error.message : String(error)}\n`);
    return null;
  } finally {
    database?.$client.close();
  }
}

const SESSION_USAGE = "Usage: rerail session [<host> [<session-id>]] [--open]; inside Codex, rerail session uses CODEX_THREAD_ID";

/**
 * The coding agent and session `rerail session [<host> [<session-id>]]` names. With no argument it is Codex's own
 * thread (`CODEX_THREAD_ID`); one argument names a coding agent that cannot name its session (Cursor).
 */
function sessionTarget(args: readonly string[]): { host: RerailHost; sessionId: string | undefined } {
  const [host = "", sessionId] = args.length === 0 ? ["codex", process.env.CODEX_THREAD_ID] : args;
  if (args.length > 2 || !Object.hasOwn(ADAPTER_CAPABILITIES, host) || (args.length !== 1 && !sessionId?.trim())) {
    throw new Error(SESSION_USAGE);
  }
  return { host: host as RerailHost, sessionId };
}

/** The rule counts `/rerail` shows where the coding agent cannot name its session, in a started checkout; else none. */
function summaryCounts({ presentation, repositoryState }: RerailSummaryRead, cwd: string): Pick<RerailSummaryInput, "ruleCount"> {
  return { ruleCount: presentation === null && repositoryState === "started" ? repositoryRuleCount(cwd) : null };
}

/**
 * `rerail session --open`: the session's page, else the rules page; exit 3 when there is neither. Where no daemon
 * answered the summary's read, the rules page is asked for once more: the person asked for a page, and a daemon that
 * was busy a moment ago may answer now.
 */
async function openSessionPage({ presentation, rulesUrl }: RerailSummaryRead, cwd: string): Promise<number> {
  const page = presentation?.url ?? rulesUrl ?? (await readRulesDashboard({ cwd })).url;
  if (page === null) return 3;
  reportOpening(await openDashboardFromCommand(page, process.stdout), page);
  return 0;
}

/**
 * `/rerail`: what Rerail is doing for the caller's exact session, then every command. Codex supplies its
 * thread identity to shell tools; Cursor names only itself, so it gets the repository's state instead.
 * `--open` also opens the session page (or the dashboard, without a session).
 */
async function runSessionCommand(rawArgs: readonly string[]): Promise<number> {
  if (hasHelpFlag(rawArgs)) return writeCommandUsage("session");
  const open = rawArgs.includes("--open");
  const { host, sessionId } = sessionTarget(rawArgs.filter(argument => argument !== "--open"));
  const cwd = claudeWorkspace(process.cwd());
  // Nothing autostarts where Rerail is off, so with no daemon answering the checkout's own state decides,
  // read without ever taking the write lock.
  const summary = await readRerailSummary({ host, sessionId, cwd, startState: () => readOnlyStartState(cwd) });
  process.stdout.write(`${renderRerailSummary({
    ...summary,
    ...summaryCounts(summary, cwd),
    ...await summaryDamage(),
    repositoryName: repositoryName(cwd),
    sigil: ADAPTER_CAPABILITIES[host].commandSigil,
  })}\n`);
  return open ? await openSessionPage(summary, cwd) : 0;
}

/**
 * The damaged file `/rerail` names: where a daemon runs, its read failed on that file, which stands instead of saying
 * Rerail is not running; where none runs, as after the recovery advice's `rerail daemon stop`, it follows that line.
 */
async function summaryDamage(): Promise<Pick<RerailSummaryInput, "damagedFile" | "noDaemon">> {
  const damagedFile = damagedDatabase();
  if (damagedFile === undefined) return {};
  return (await lookupDaemon(defaultRerailHome())).status === "absent" ? { damagedFile, noDaemon: true } : { damagedFile };
}

/** `rerail daemon start [options]` or `rerail daemon stop`, in `home`. */
async function runDaemonVerb(args: readonly string[], home: string): Promise<number> {
  const [verb, ...rest] = args;
  if (isHelpAction(verb)) return writeCommandUsage("daemon");
  if (verb === "start") return hasHelpFlag(rest) ? writeCommandUsage("daemon", "start") : await runDaemonStartCommand(rest, home);
  if (verb === "stop" && hasHelpFlag(rest)) return writeCommandUsage("daemon", "stop");
  if (verb === "stop" && rest.length === 0) {
    await recordPersonPathAtStop(home);
    process.stdout.write(STOP_ANSWERS[await stopDaemon(home)]);
    return 0;
  }
  throw new Error(`Usage: rerail daemon start [options] | rerail daemon stop\n\n${usage()}`);
}

/** The daemon commands need only the launcher home; they never load an activation policy. */
async function runDaemonCommand(command: string, args: readonly string[], home: string): Promise<number | undefined> {
  if (command === "daemon") return await runDaemonVerb(args, home);
  if (command === "status") return hasHelpFlag(args) ? writeCommandUsage("status") : await runStatusCommand(home);
  if (command === "manage") return await runManageCommand(args);
  return undefined;
}

/**
 * The coding agent `rerail stop [<host> [<session-id>]]` was typed in, named as `rerail session` names it. The host
 * decides the reply's command sigil; `codex` without an id reads its thread from `CODEX_THREAD_ID`. An id the coding
 * agent left empty names no session, and a bare `stop` (a terminal, or Cursor) names no agent: the stop never depends
 * on knowing either.
 */
function stopSession(positionals: readonly string[]): RepositoryStopOptions["session"] {
  if (positionals.length === 0) return undefined;
  const [host, given] = positionals;
  if (positionals.length > 2 || host === undefined || !Object.hasOwn(ADAPTER_CAPABILITIES, host)) {
    throw new Error(`Usage: rerail stop [<host> [<session-id>]] [options]; rerail stop codex uses CODEX_THREAD_ID\n\n${usage()}`);
  }
  const sessionId = (given ?? (host === "codex" ? process.env.CODEX_THREAD_ID : undefined))?.trim();
  return sessionId ? { host: host as RerailHost, sessionId } : { host: host as RerailHost };
}

/**
 * `rerail start` / `rerail stop` act on the checkout of `--repo` or the current directory and the worktrees inside
 * it, or with `--repository` on every checkout of its repository. Starting a repository that is not set up runs
 * set-up there: its questions are answered with `--answer`, then `rerail setup`. Without a terminal, or with `--relay`,
 * the caller is a coding agent relaying the output, so the text names its slash commands and every answer carries
 * `--relay`. `--json` prints one set-up step. `stop` takes the coding agent's session first, as `rerail session` does,
 * so its reply names the rules that steered that session.
 * `--database` names the database an extension was configured with, as `rerail state` takes it.
 */
async function runRepositoryCommand(command: "start" | "stop", rawArgs: readonly string[], context: SetupContext): Promise<number> {
  if (hasHelpFlag(rawArgs)) return writeCommandUsage(command);
  const firstOption = rawArgs.findIndex(argument => argument.startsWith("--"));
  const positionals = command === "stop" ? rawArgs.slice(0, firstOption === -1 ? rawArgs.length : firstOption) : [];
  const args = rawArgs.slice(positionals.length);
  // `stop` never asks, so it gets no reader and what is typed ahead stays for the shell.
  if (command === "stop") return runStopCommand(args, positionals, setupIo(args, false));
  const io = setupIo(args);
  try {
    if (args.includes(JSON_FLAG)) {
      const step = await startStep(args, context, machinePlace(context));
      io.say(JSON.stringify(step));
      return step.step === "error" ? 1 : 0;
    }
    return await runStartCommand(args, context, io);
  } finally {
    io.close();
  }
}

/** The options that have a value: `startRerail`'s, `stopRerail`'s and `setupAnswerCommand`'s take none as absent, not `undefined`. */
function definedOnly<T extends object>(options: T): { [K in keyof T]?: Exclude<T[K], undefined> } {
  return Object.fromEntries(Object.entries(options).filter(([, value]) => value !== undefined)) as { [K in keyof T]?: Exclude<T[K], undefined> };
}

/** `databasePath` when `--database` names one, as `startRerail` and `stopRerail` take it. */
function databasePathOption(options: ReadonlyMap<string, string>): { databasePath?: string } {
  const database = options.get("--database");
  return database === undefined ? {} : { databasePath: resolve(database) };
}

function runStopCommand(args: readonly string[], positionals: readonly string[], io: ReturnType<typeof setupIo>): number {
  const { flags, options } = parseArguments(args, { flags: ["--repository"], options: ["--repo", "--database"] }, argument => `Unknown stop option: ${argument}\n\n${usage()}`);
  const workspace = resolve(options.get("--repo") ?? process.cwd());
  const session = stopSession(positionals);
  stopRerail(workspace, io, {
    ...databasePathOption(options),
    repository: flags.has("--repository"),
    ...definedOnly({ session }),
  });
  return 0;
}

/**
 * `rerail start`; with `--cursor-cloud`, on a Cursor cloud agent's VM, the same start and then what that VM needs for
 * the agent's hooks to reach Rerail (`startForCursorCloud`).
 */
async function runStartCommand(args: readonly string[], context: SetupContext, io: ReturnType<typeof setupIo>): Promise<number> {
  const { flags, options } = parseArguments(
    args,
    { flags: [SETUP_FLAGS.relay, CURSOR_CLOUD_FLAG, ...CARRIED_FLAG_NAMES], options: ["--repo", "--agents", SETUP_FLAGS.packs, "--answer", "--database"] },
    argument => `Unknown start option: ${argument}\n\n${usage()}`,
  );
  const workspace = resolve(options.get("--repo") ?? process.cwd());
  // A release from before set-up checks an update with a bare `start`, which set-up would only ask a question of.
  if (isPreSetupHealthCheck(args, io.lane, workspace)) {
    startForPreSetupHealthCheck(workspace, io);
    return 0;
  }
  const carried = carriedFlags(({ flag }) => flags.has(flag));
  const start = () => startRerail(workspace, io, startOptions(args, carried, options, context, { lane: io.lane, workspace }));
  if (flags.has(CURSOR_CLOUD_FLAG)) {
    await startForCursorCloud({
      workspace, ...databasePathOption(options), root: registrationRoot(context.home, context.packageRoot), say: text => io.say(text), start,
    });
    return 0;
  }
  const report = await start();
  // Ending the set-up's questions early is a failure.
  return report.setUpRan && report.cancelled ? 1 : 0;
}

/** What `rerail start` passes to `startRerail`: the answers given so far, and how the set-up may ask for the rest. */
function startOptions(
  args: readonly string[], carried: CarriedFlags, options: ReadonlyMap<string, string>, context: SetupContext,
  { lane, workspace }: { lane: ReturnType<typeof setupIo>["lane"]; workspace: string },
): Parameters<typeof startRerail>[2] {
  const answer = checkSetupAnswer(options.get("--answer"));
  const { agents, agentsError } = setupAgents(options.get("--agents"), answer);
  const packs = setupPacks(options.get(SETUP_FLAGS.packs), answer);
  const database = databasePathOption(options);
  const setupCommand = setupAnswerCommand(context, {
    ...database, ...carried, ...(lane === "agent" ? { relay: true } : {}), ...definedOnly({ agents }),
  });
  const environment = setupEnvironment(context);
  // An update's health check (`skipsSessionsApproval`) reads no one's sessions, so it is not asked to allow it, and
  // its "I'll pick rule packs myself" starts with none, as `--packs none` does: no pack fits its empty folder, the
  // releases that run it expect Rerail on there, and it fetches nothing from npm.
  const healthCheck = skipsSessionsApproval(args, lane, workspace, () => environment.agentsFound());
  return {
    ...database,
    ...definedOnly({ agents, agentsError, answer, setupCommand }),
    ...(healthCheck ? { packs: [] } : packs),
    repository: carried.repository === true,
    environment: healthCheck ? { ...environment, sessionsApproved: () => true } : environment,
  };
}

/**
 * `rerail state`: started, stopped or not-set-up for the checkout, for callers that cannot open SQLite (OMP runs on
 * Bun). With `--set-up`, whether its repository is set up (`set-up` or `not-set-up`); with `--never-started`, whether
 * nobody ever started, stopped or set up Rerail in this Git checkout (`never-started`, else `not-never-started`, also
 * where Git or the database cannot be read), which OMP's session-start note asks. The two ask different questions, so
 * both at once is a usage error rather than an answer to one of them. `--database` names the database file when a
 * caller configured one other than the home's default. It reads only, and starts nothing.
 */
function runStateCommand(args: readonly string[]): number {
  if (hasHelpFlag(args)) return writeCommandUsage("state");
  const { flags, options } = parseArguments(args, { flags: ["--set-up", "--never-started"], options: ["--repo", "--database"] }, argument => `Unknown state option: ${argument}\n\n${usage()}`);
  if (flags.has("--set-up") && flags.has("--never-started")) throw new Error(`rerail state takes --set-up or --never-started, not both\n\n${usage()}`);
  const databasePath = options.get("--database");
  const database = databasePath === undefined ? undefined : resolve(databasePath);
  const workspace = resolve(options.get("--repo") ?? process.cwd());
  const answer = flags.has("--never-started")
    ? (neverStartedQuietly(workspace, database) ? "never-started" : "not-never-started")
    : flags.has("--set-up")
      ? (workspaceSetUp(workspace, database) ? "set-up" : "not-set-up")
      : workspaceStartState(workspace, database);
  process.stdout.write(`${answer}\n`);
  return 0;
}

/** {@link rerailNeverStartedHere}, false where Git or the database cannot be read: OMP then shows no note. */
function neverStartedQuietly(workspace: string, database: string | undefined): boolean {
  try {
    return rerailNeverStartedHere(workspace, database);
  } catch {
    return false;
  }
}

/** `rerail version`, or the flags people try first. */
function isVersionRequest(command: string | undefined): boolean {
  return command === "version" || command === "--version" || command === "-v";
}

/** Commands that read shared launcher state or this project's database and must run from whichever launcher the user invoked. */
function isVersionIndependentCommand(args: readonly string[]): boolean {
  const commandArgs = takeOption(args, "--profile").args;
  const command = commandArgs[0];
  // `setup` installs the package it was invoked from, so it must not forward to an older active version.
  // `seed`, `rules`, `show-me`, `reset`, `scrub`, `feedback` and `merge-assist` write the Rerail database with the invoking package's schema (a checkout build, say).
  // `support-bundle` reports the version it was invoked as, and has to run where the active version cannot.
  // `config` and `migrate` plan against the invoking core, as a headless `scan` does, not an older managed version.
  if (["setup", "install", "start", "stop", "state", "status", "session", "manage", "seed", "rules", "show-me", "reset", "scrub", "merge-assist", "support-bundle", "feedback", "remote", "config", "migrate"].includes(command ?? "")) return true;
  // A headless `scan` (no `--session`) runs in this process, so it scans with the package invoked.
  if (command === "scan") return !commandArgs.includes("--session");
  if (command === "scope") return true;
  if (command === "daemon") return commandArgs[1] === "stop";
  return command === "update" && commandArgs[1] === "status";
}

/**
 * The launcher runs `node` from PATH once the node set-up recorded is gone, and that one can be older than Rerail runs
 * on. Every command but `setup`, which makes the same check in its own output, refuses there with set-up's message,
 * as one set-up step under `--json`; undefined where this Node is new enough.
 */
function refuseUnsupportedNode(args: readonly string[]): number | undefined {
  if (takeOption(args, "--profile").args[0] === "setup") return undefined;
  const json = args.includes(JSON_FLAG);
  const terminal = !args.includes(SETUP_FLAGS.relay) && process.stdin.isTTY && process.stdout.isTTY;
  const node = checkNodeVersion(process.versions.node, json ? "json" : terminal ? "terminal" : "agent");
  if (node.ok) return undefined;
  if (json) process.stdout.write(`${JSON.stringify(errorStep(node.message.replace(/\n$/u, "")))}\n`);
  else process.stderr.write(node.message);
  return 1;
}

async function main(): Promise<number> {
  const manifest = packageManifest(packageRoot);
  const home = defaultRerailHome();
  const updater = new ManagedUpdater({
    home,
    packageRoot,
    packageVersion: manifest.version,
  });
  const profileStore = new CustomerProfileStore(home);
  const activation = new CustomerActivationManager(profileStore, deviceSecretStore());
  const rawArgs = process.argv.slice(2);
  const managedChild = rawArgs[0] === MANAGED_CHILD_ARGUMENT;
  const args = managedChild ? rawArgs.slice(1) : rawArgs;
  const answered = await runBeforeDispatch(args, manifest);
  if (answered !== undefined) return answered;
  keepClaimOfLauncher(rawArgs, home);

  if (!managedChild && !isVersionIndependentCommand(args)) {
    const exit = await dispatchToManagedVersion(args, updater);
    if (exit !== undefined) return exit;
  }
  const commandArgs = takeOption(args, "--profile");
  const context = { home, updater, activation, profileStore, packageVersion: manifest.version, profile: commandArgs.value };
  if (needsInstalledPackRefresh(commandArgs.args, managedChild)) {
    const refreshed = await refreshPacksForCore({ ...npmPackStore(home), coreVersion: manifest.version }, await restrictsChannel(context));
    if (refreshed !== 0) process.stderr.write("warning: Installed rule-pack refresh is still pending; continuing with the packs this Rerail can load. Run `rerail packs update` to retry.\n");
  }
  return await runCommand(args, context);
}

/**
 * What this package answers before any hand-off to the active version: a Node too old to run on, the MCP bridge, and
 * `rerail version`. Undefined for every other command.
 */
async function runBeforeDispatch(args: readonly string[], manifest: PackageManifest): Promise<number | undefined> {
  const tooOld = refuseUnsupportedNode(args);
  if (tooOld !== undefined) return tooOld;
  if (args[0] === "mcp-bridge") {
    if (args.length !== 1) throw new Error("mcp-bridge takes no arguments");
    await runRerailMcpBridge();
    return 0;
  }
  // The version of the package answering: through the launcher, the active one. Nothing else is read for it, and a
  // `--profile` (internal testing) changes nothing about it.
  const versionArgs = takeOption(args, "--profile").args;
  if (isVersionRequest(versionArgs[0])) {
    if (hasHelpFlag(versionArgs.slice(1))) return writeCommandUsage("version");
    if (versionArgs.length !== 1) throw new Error(`${versionArgs[0]} takes no arguments`);
    process.stdout.write(`${manifest.name.split("/").pop()} ${manifest.version}\n`);
    return 0;
  }
  return undefined;
}

/**
 * A `rerail daemon start` an autostart launched keeps its claim held while it runs, a hand-off to the active version
 * included, so the processes that find the daemon down leave the start to it (`keepAutostartClaim`). `rawArgs` are the
 * process's own: the active version's CLI it hands the start to starts with {@link MANAGED_CHILD_ARGUMENT}, and the
 * claim never names it, so it renews none.
 */
function keepClaimOfLauncher(rawArgs: readonly string[], home: string): void {
  const commandArgs = takeOption(rawArgs, "--profile").args;
  if (commandArgs[0] === "daemon" && commandArgs[1] === "start" && !hasHelpFlag(commandArgs.slice(2))) keepAutostartClaim(home);
}

/**
 * What bare `rerail` says: often the first thing a person types after installing, so it points at `rerail setup`
 * rather than burying it in the whole usage, which `rerail help` prints. Still a missing command, so it fails.
 */
const MISSING_COMMAND = "Missing command.\nTo get started, run rerail setup inside one of your repositories.\nrerail help lists every command.";

/** Runs the command `args` name, in this package. */
async function runCommand(args: readonly string[], base: Omit<CommandContext, "profile">): Promise<number> {
  const profileOption = takeOption(args, "--profile");
  const commandArgs = profileOption.args;
  const command = commandArgs[0];
  if (command === undefined) throw new Error(MISSING_COMMAND);
  if (needsActivationProfiles(command, commandArgs.slice(1), profileOption.value)) requireExperiment("ACTIVATION_PROFILES");
  const context: CommandContext = { ...base, profile: profileOption.value };
  const commandArguments = commandArgs.slice(1);
  const exit = (await runAccountCommand(command, commandArguments, context))
    ?? (await runProjectCommand(command, commandArguments, context));
  if (exit !== undefined) return exit;
  return await runReleaseCommand(command, commandArguments, context);
}

interface CommandContext {
  home: string;
  updater: ManagedUpdater;
  activation: CustomerActivationManager;
  profileStore: CustomerProfileStore;
  packageVersion: string;
  profile: ReturnType<typeof takeOption>["value"];
}

/**
 * Internal testing: whether `command` needs activation profiles on. While they are off, `activate`, `activation`,
 * `profile select` and `--profile` refuse, but `profile status` and `profile remove` work: a profile stored earlier
 * still restricts `rerail update`, the channel of `rerail packs update` and `rerail events`, so it can always be seen
 * and taken away.
 */
function needsActivationProfiles(command: string, args: readonly string[], profile: string | undefined): boolean {
  if (command === "profile") {
    const [action = "status", ...rest] = args;
    if (isHelpAction(action) || (["status", "select", "remove"].includes(action) && hasHelpFlag(rest))) return false;
    return !["status", "remove"].includes(action);
  }
  if (profile !== undefined) return true;
  if (command === "activate") return !hasHelpFlag(args);
  if (command === "activation") return !(isHelpAction(args[0]) || (args[0] === "request" && hasHelpFlag(args.slice(1))));
  return false;
}

/** Internal testing: activation profiles (`activate`, `activation request`, `profile`, `--profile`). */
async function runAccountCommand(command: string, args: readonly string[], context: CommandContext): Promise<number | undefined> {
  const { activation, profileStore, packageVersion, profile } = context;
  if (command === "activate") return await runActivateCommand(args, activation, packageVersion, profile);
  if (command === "activation") return await runActivationRequestCommand(args, activation, packageVersion, profile);
  if (command === "profile") return await runProfileCommand(args, activation, profileStore, profile);
  return undefined;
}

/** `rerail rules` and its subcommands. */
async function runRulesFamilyCommand(args: readonly string[]): Promise<number> {
  const [subcommand] = args;
  if (subcommand === "show" || subcommand === "test" || subcommand === "add") return await runRuleDraftCommand(subcommand, args.slice(1), usage);
  if (subcommand === "evidence") return await runRuleEvidenceCommand(args.slice(1), usage);
  if (subcommand === "move") return await runRuleMigrationCommand(args.slice(1), usage);
  if (subcommand === "migrate") {
    const rest = args.slice(1);
    if (hasHelpFlag(rest)) return writeCommandUsage("rules", "migrate");
    return await runMigrateCommand(["--only", "rule-syntax", ...rest], { cwd: process.cwd(), out: process.stdout, env: process.env, ask: terminalAsk() });
  }
  return runRulesCommand(args, usage);
}

/**
 * Every command that runs without the signed update policy, but for `packs update`, which reads only whether one
 * restricts the channel; undefined for a word that is none of them.
 */
async function runProjectCommand(command: string, args: readonly string[], context: CommandContext): Promise<number | undefined> {
  const { home, updater, packageVersion } = context;
  switch (command) {
    case "setup": return await runSetupCommand(args, { home, packageRoot, updater });
    case "install": return await runInstallCommand(args, { home, packageRoot, updater });
    case "session": return await runSessionCommand(args);
    case "seed": return runSeedCommand(args);
    case "rules": return await runRulesFamilyCommand(args);
    case "show-me": return runShowMeCommand(args, usage);
    case "support-bundle": return await runSupportBundleCommand(args, usage, { packageVersion });
    // A signed profile keeps `packs update` on the channel it recorded, whatever a checkout's file names.
    case "packs": return await runPacksCommand(args, usage, npmPackStore(home), args[0] === "update" && !hasHelpFlag(args.slice(1)) && await restrictsChannel(context));
    // Reads the repository's `.rerail` files alone: no database, no daemon, no Rerail set up here.
    case "config": return await runConfigCommand(args, usage);
    case "migrate": {
      const place = {
        cwd: process.cwd(), out: process.stdout, env: process.env, ask: terminalAsk(),
        installedPacks: {
          pending: installedPackRefreshPending(home, packageVersion),
          apply: async () => await refreshPacksForCore({ ...npmPackStore(home), coreVersion: packageVersion }, await restrictsChannel(context)),
        },
      };
      return await runMigrateCommand(args, place);
    }
    case "reset": return runResetCommand(args, usage);
    case "feedback": return await runFeedbackCommand(args, usage, { packageVersion });
    case "engine": return runEngineCommand(args, usage);
    case "scrub": return await runScrubCommand(args, usage);
    case "start":
    case "stop":
      return await runRepositoryCommand(command, args, { home, packageRoot, updater });
    case "state": return runStateCommand(args);
    // Internal testing: a headless scan's analysis scopes.
    case "scope": {
      const [action, name, flag, path] = args;
      if (isHelpAction(action)) return writeCommandUsage("scope");
      if ((action === "stores" || action === "retire-store" || action === "delete") && hasHelpFlag(args.slice(1))) {
        return writeCommandUsage("scope", action);
      }
      if (action === "stores" && args.length === 1) {
        for (const route of listAnalysisStores(defaultRerailDatabasePath())) process.stdout.write(`${route.identity}\t${JSON.stringify(route.path)}\n`);
        return 0;
      }
      if (action === "retire-store" && name?.trim() && args.length === 2) {
        const count = retireAnalysisStore(defaultRerailDatabasePath(), name);
        process.stdout.write(`Retired ${count} maintenance routes for store ${JSON.stringify(name)}.\n`);
        return 0;
      }
      if (action !== "delete" || !name?.trim() || (args.length !== 2 && !(args.length === 4 && flag === "--store" && path))) {
        throw new Error("Usage: rerail scope stores\n       rerail scope retire-store <identity>\n       rerail scope delete <name> [--store <file>]");
      }
      const { store, hadMembers } = await deleteNamedAnalysisScope(defaultRerailDatabasePath(), name, path);
      process.stdout.write(hadMembers ? `Released scope ${JSON.stringify(name)} in ${store}.\n` : `No published ownership for scope ${JSON.stringify(name)} in ${store}.\n`);
      return 0;
    }
    // Internal testing: `scan`, explicit full-repository and git-diff audits. Whether `settings` ships is still open.
    case "scan":
    case "settings":
      return await runAuditCommand(command, args, { home, version: packageVersion });
    case "provenance": return await runProvenanceCommand(args, { home });
    // Internal testing: Merge Assist. It answers once, and its process ends once that answer, or its failure, is out.
    case "merge-assist": return await endOnceWritten(await runMergeAssistCommand(args, usage).catch(failed));
    // Internal testing: the remote sink.
    case "remote": return await runRemoteCommand(args, { home });
    // `daemon`, `status` and `manage`.
    default: return await runDaemonCommand(command, args, home);
  }
}

/** Commands gated by the signed update policy, plus help; anything else is unknown. */
async function runReleaseCommand(command: string, args: readonly string[], context: CommandContext): Promise<number> {
  if (command === "help" || command === "--help" || command === "-h") {
    process.stdout.write(`${usage()}\n`);
    return 0;
  }
  if (command === "events" && hasHelpFlag(args)) return writeCommandUsage("events");
  if (command === "update") {
    const help = updateHelpTarget(args);
    if (help !== undefined) return writeCommandUsage("update", help.subcommand);
  }
  // A profile stored earlier restricts these whether or not activation profiles are on.
  const policy = await signedUpdatePolicy(context.activation, context.profileStore, context.profile);
  if (command === "events") {
    requireExperiment("EVENT_STREAM");
    return await runEvents(policy);
  }
  if (command === "update") return await runUpdateCommand(args, context.updater, context.home, policy, context.profile);
  throw new Error(`Unknown command: ${command}\n\n${usage()}`);
}

// `rerail setup … | head -2` closes the pipe while Rerail still has lines to write. The reader chose not to see them:
// no stack trace, and the command still finishes what it started (an install half done would hold its lock).
for (const stream of [process.stdout, process.stderr]) {
  stream.on("error", (error: NodeJS.ErrnoException) => {
    if (error.code !== "EPIPE") throw error;
  });
}

/** A command that failed: its message on stderr, and exit code 1. */
function failed(error: unknown): number {
  process.stderr.write(`rerail: ${(error as Error).message}\n`);
  return 1;
}

// Every write this command makes is a change a person asked for, and no hook waits on it: each commit is on the disk
// before the command says it is made, so a power cut right after cannot roll it back.
commitEveryWriteDurably();
try {
  process.exitCode = await main();
} catch (error) {
  process.exitCode = failed(error);
}
