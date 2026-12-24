/**
 * `rerail packs calibrate`: reads the repository's own lint config again, as set-up does (docs/rule-scoping.md, "The
 * repository's own lint config"), for a repository already set up, and brings the settings it gave the rules of the
 * repository's packs up to date. A setting the lint config gave is marked so (`rule_settings.origin`); a person's
 * setting (no origin, as is every setting set-up wrote before origins were recorded) is never changed. A running daemon
 * follows the change as it follows the dashboard's: each audit compares the repository's rule configuration signature.
 */
import { existsSync } from "node:fs";
import { join, resolve } from "node:path";
import { and, asc, eq } from "drizzle-orm";
import { parseArguments } from "../daemon/daemon.js";
import type { LintConfigOutcome, LintConfigSetting, RepositoryLintConfig } from "../engine/catalog/lint-config/linter-config.js";
import { readRepositoryLintConfig } from "../engine/catalog/lint-config/repository-lint-config.js";
import { repositoryIdentityLocation, repositoryName } from "../engine/catalog/repository-identity.js";
import { folderContains, normalizeFolder, type CheckoutContext, type RepositoryKey, type RuleConfig, type RuleSetting } from "../engine/catalog/repository-model.js";
import { checkoutStatus, lookupCheckout } from "../engine/catalog/repository-registry.js";
import { loadRuleCatalog } from "../engine/catalog/rule-catalog.js";
import { readSettings, setRuleSetting, type ReadSetting } from "../engine/catalog/rule-configuration.js";
import { stderrRowLog } from "../engine/catalog/rule-quarantine.js";
import { openRerailDatabase, RERAIL_DATABASE_FILE, type RerailDatabase } from "../engine/storage/database.js";
import { requestPreparation } from "../engine/rr/programs/rr-preparation-requests.js";
import { defaultRerailHome } from "../engine/storage/rerail-home.js";
import { ruleAttachments, ruleSettings } from "../engine/storage/schema.js";
import { stableJsonText } from "../engine/stable-json.js";
import { clean } from "../harness/setup-screens.js";
import { hasHelpFlag, writeCommandUsage } from "./usage/usage.js";

/** What calibrating did, or with `--dry-run` would do, to one rule's setting in one folder. */
export type CalibrationChangeKind =
  | "turned-on"
  | "turned-off"
  /** The lint config gives the rule options and leaves it as the pack has it. */
  | "options-set"
  /** The lint config no longer gives the setting it gave: the setting is removed, and the pack's value returns. */
  | "returned"
  /** The lint config sets the rule otherwise than a person did themselves: theirs stays. */
  | "kept";

export interface CalibrationChange {
  readonly kind: CalibrationChangeKind;
  readonly ruleId: string;
  /** Relative to the repository root; `""` for the whole repository. */
  readonly folder: string;
  /** The option values the lint config gives, or `null`. */
  readonly config: RuleConfig | null;
  /** Whether the lint config names the rule; not: a linter's defaults or a preset decide. */
  readonly explicit: boolean;
  /** The config entry that says so; `null` for a setting returned to the pack's value. */
  readonly because: string | null;
}

export interface Calibration {
  readonly repositoryName: string;
  /** Nothing was written: `--dry-run`. */
  readonly dryRun: boolean;
  readonly changes: readonly CalibrationChange[];
  /** Files not read, options not mapped and conflicts, as set-up names them. */
  readonly notes: readonly string[];
}

export interface CalibrateOptions {
  /** The Rerail home whose installed packs are read; the default home when omitted. */
  readonly home?: string;
  /** The database; the home's when omitted. */
  readonly databasePath?: string;
  readonly dryRun?: boolean;
}

/** A setting as read: options whose stored text does not read are none, and `unread` says why. */
type SettingRow = ReadSetting;

const settingKey = (folder: string, ruleId: string): string => `${folder}\0${ruleId}`;

/** `config` as compared: no options and empty options alike. */
const configText = (config: RuleConfig | null): string | undefined => stableJsonText(config === null || Object.keys(config).length === 0 ? null : config);

/** Whether `row` already holds what `proposal` sets, and nothing else: options that did not read hold nothing. */
function holds(row: SettingRow, proposal: LintConfigSetting): boolean {
  return row.unread === null && row.on === proposal.on && row.mode === null && row.suppressions === null && configText(row.config) === configText(proposal.config);
}

/**
 * Whether a person's `row` gives the rule what the lint config gives it there, `on` with `config`: on or off (a row that
 * leaves it unset has the value around it: the opposite of `on` where the config proposes a state for the row's rule and
 * folder, `stated`, which it does only where that differs from the pack's value or the folder's holding it; `on`
 * otherwise) and, on, for the whole repository, the same options: only those settings' options apply.
 * Modes and suppressions are a person's alone; the lint config sets neither.
 */
function agrees(row: SettingRow, on: boolean, config: RuleConfig | null, stated: boolean): boolean {
  const rowOn = row.on ?? (stated ? !on : on);
  return rowOn === on && (!on || row.folder !== "" || configText(row.config) === configText(config));
}

/** A change and the write that makes it; none for a person's setting kept. */
interface Step {
  readonly change: CalibrationChange;
  readonly write?: RuleSetting;
}

/** The repository's setting of `ruleId` in `folder`: removed (`on` null and nothing else), or as `fields` give it. */
function repositorySetting(repositoryKey: RepositoryKey, folder: string, ruleId: string, fields: Partial<RuleSetting> = {}): RuleSetting {
  return { owner: { kind: "repository", repositoryKey }, folder, targetKind: "rule", targetId: ruleId, on: null, mode: null, ...fields };
}

/**
 * What the lint config's `proposals` do where the repository's own rule settings are `rows`: written, but where the
 * lint config's setting already holds the proposal, or a person's setting has the rule and folder (`keptSteps`).
 */
function proposalSteps(repositoryKey: RepositoryKey, rows: ReadonlyMap<string, SettingRow>, proposals: readonly LintConfigSetting[]): Step[] {
  return proposals.flatMap(proposal => {
    const row = rows.get(settingKey(proposal.folder, proposal.ruleId));
    if (row !== undefined && (row.origin === null || holds(row, proposal))) return [];
    const { ruleId, folder, on, config, explicit, because } = proposal;
    const kind = on === null ? "options-set" : on ? "turned-on" : "turned-off";
    return [{ change: { kind, ruleId, folder, config, explicit, because }, write: repositorySetting(repositoryKey, folder, ruleId, { on, config, origin: "lint-config" }) }];
  });
}

/** The settings the lint config gave and no longer gives: each removed, so the pack's value returns. */
function returnedSteps(repositoryKey: RepositoryKey, rows: readonly SettingRow[], proposed: ReadonlySet<string>): Step[] {
  return rows.filter(row => row.origin === "lint-config" && !proposed.has(settingKey(row.folder, row.targetId))).map(row => ({
    change: { kind: "returned", ruleId: row.targetId, folder: row.folder, config: null, explicit: true, because: null },
    write: repositorySetting(repositoryKey, row.folder, row.targetId),
  }));
}

/**
 * A person's setting `row` kept where the lint config gives its rule otherwise: compared with the outcome in the deepest
 * folder holding the row's that the config has one for (`outcomes`, the rule's), whether or not that outcome differs from
 * the pack's value. Undefined where the setting agrees, or the config gives the rule nothing there, or cannot tell.
 */
function keptChange(row: SettingRow, outcomes: readonly LintConfigOutcome[], stated: boolean): CalibrationChange | undefined {
  const outcome = outcomes.filter(candidate => folderContains(candidate.folder, row.folder)).sort((left, right) => right.folder.length - left.folder.length)[0];
  if (outcome === undefined || outcome.on === "unknown" || agrees(row, outcome.on, outcome.config, stated)) return undefined;
  const { explicit, because } = outcome;
  return { kind: "kept", ruleId: row.targetId, folder: row.folder, config: row.folder === "" ? outcome.config : null, explicit, because };
}

/** The person's settings among `rows` the lint config's `outcomes` give otherwise, each kept; `stated`: the keys a proposal sets the state of. */
function keptSteps(rows: readonly SettingRow[], outcomes: readonly LintConfigOutcome[], stated: ReadonlySet<string>): Step[] {
  const byRule = Map.groupBy(outcomes, outcome => outcome.ruleId);
  return rows.filter(row => row.origin === null).flatMap(row => {
    const change = keptChange(row, byRule.get(row.targetId) ?? [], stated.has(settingKey(row.folder, row.targetId)));
    return change === undefined ? [] : [{ change }];
  });
}

/** What the repository's own rule settings `rows` and the lint config's settings and outcomes reconcile to. */
function reconcile(repositoryKey: RepositoryKey, rows: readonly SettingRow[], lintConfig: RepositoryLintConfig): Step[] {
  const proposed = lintConfig.settings.map(proposal => ({ ...proposal, folder: normalizeFolder(proposal.folder) }));
  const outcomes = lintConfig.outcomes.map(outcome => ({ ...outcome, folder: normalizeFolder(outcome.folder) }));
  const byKey = new Map(rows.map(row => [settingKey(row.folder, row.targetId), row]));
  return [
    ...proposalSteps(repositoryKey, byKey, proposed),
    ...returnedSteps(repositoryKey, rows, new Set(proposed.map(proposal => settingKey(proposal.folder, proposal.ruleId)))),
    ...keptSteps(rows, outcomes, new Set(proposed.filter(proposal => proposal.on !== null).map(proposal => settingKey(proposal.folder, proposal.ruleId)))),
  ];
}

/** The packs added to the repository, each once, whatever the folders. */
function packIdsOf(database: RerailDatabase, repositoryKey: RepositoryKey): string[] {
  const rows = database.select({ packId: ruleAttachments.sourceId }).from(ruleAttachments)
    .where(and(eq(ruleAttachments.repositoryKey, repositoryKey), eq(ruleAttachments.sourceKind, "pack"))).all();
  return [...new Set(rows.map(row => row.packId))].sort();
}

/**
 * The repository's own rule settings, every folder, by rule and folder. A setting whose stored options do not read has
 * none here (`readSettings`), so one the lint config gave is written again, with the options it gives or none (`holds`), and
 * a person's is kept as any of theirs is; it is named on the command's error output.
 */
function repositoryRuleRows(database: RerailDatabase, repositoryKey: RepositoryKey): SettingRow[] {
  return readSettings(database, {
    where: and(eq(ruleSettings.ownerKind, "repository"), eq(ruleSettings.ownerId, repositoryKey), eq(ruleSettings.targetKind, "rule")),
    order: [asc(ruleSettings.targetId), asc(ruleSettings.folder)],
    named: stderrRowLog(database),
  });
}

/** Reconciles `lintConfig` with the repository's own rule settings as stored now; writes only when `write`. */
function reconcileIn(database: RerailDatabase, repositoryKey: RepositoryKey, lintConfig: RepositoryLintConfig, write: boolean): Step[] {
  const steps = reconcile(repositoryKey, repositoryRuleRows(database, repositoryKey), lintConfig);
  if (write) {
    const now = Date.now();
    for (const { write: setting } of steps) if (setting !== undefined) setRuleSetting(database, setting, now);
  }
  return steps;
}

const notSetUp = (name: string): Error => new Error(`${name} is not set up, so it has no rule packs to calibrate. Set it up with rerail start.`);

/** The checkout `workspace` is in, recorded and its repository set up; throws otherwise. */
function setUpCheckout(database: RerailDatabase, workspace: string, name: string): CheckoutContext {
  const checkout = lookupCheckout(database, workspace);
  if (checkout === undefined || !checkoutStatus(database, checkout).setUp) throw notSetUp(name);
  return checkout;
}

/**
 * Calibrates the set-up repository of the checkout `repo` is in from its lint config. The rule catalog is loaded and the
 * config read first; only reading the repository's settings, reconciling and writing hold the immediate transaction.
 * With `dryRun`, reads only. Throws when the repository is not set up.
 */
export function calibratePacks(repo: string, options: CalibrateOptions = {}): Calibration {
  const workspace = resolve(repo);
  const name = repositoryName(workspace);
  const home = options.home ?? defaultRerailHome();
  const databasePath = options.databasePath ?? join(home, RERAIL_DATABASE_FILE);
  if (!existsSync(databasePath)) throw notSetUp(name);
  const dryRun = options.dryRun === true;
  const database = openRerailDatabase(databasePath, { readonly: dryRun });
  try {
    const { repositoryKey } = setUpCheckout(database, workspace, name);
    const root = repositoryIdentityLocation(workspace).workspaceRoot;
    const lintConfig = readRepositoryLintConfig(root, loadRuleCatalog(home), packIdsOf(database, repositoryKey));
    const steps = dryRun
      ? reconcileIn(database, repositoryKey, lintConfig, false)
      : database.transaction(() => reconcileIn(database, repositoryKey, lintConfig, true), { behavior: "immediate" });
    return { repositoryName: name, dryRun, changes: steps.map(step => step.change), notes: lintConfig.notes };
  } finally {
    database.$client.close();
  }
}

/** Each section of the text, in order: its heading and the changes it lists. */
const SECTIONS: readonly { readonly kind: CalibrationChangeKind; readonly heading: string }[] = [
  { kind: "turned-on", heading: "Turned on:" },
  { kind: "turned-off", heading: "Turned off:" },
  { kind: "options-set", heading: "Options set:" },
  { kind: "returned", heading: "Back to the pack's value (your lint config no longer sets them):" },
  { kind: "kept", heading: "Kept yours (set by you, or by an earlier Rerail release's set-up; your lint config says otherwise):" },
];

/** One change the lint config names, or that has options, as a row: the rule, where, with which options, and why. */
function changeRow(change: CalibrationChange): string {
  const options = Object.entries(change.config ?? {}).map(([name, value]) => `${name} = ${JSON.stringify(value)}`).join(", ");
  const parts = [
    clean(change.ruleId),
    ...(change.folder === "" ? [] : [`in ${clean(change.folder)}/`]),
    ...(options === "" ? [] : [`with ${options}`]),
  ];
  return `    ${parts.join(" ")}${change.because === null ? "" : `  ${clean(change.because)}`}`;
}

/** A change counted with others for its reason: a linter's default or a preset's, for the whole repository, without options. */
const isCounted = (change: CalibrationChange): change is CalibrationChange & { readonly because: string } =>
  !change.explicit && change.config === null && change.folder === "" && change.because !== null;

/**
 * A section's rows: a linter's defaults or a preset decide many rules for one reason, so those settings for the whole
 * repository without options are counted per reason; the rest are listed.
 */
function sectionRows(changes: readonly CalibrationChange[]): string[] {
  const groups = Map.groupBy(changes.filter(isCounted), change => change.because);
  return [
    ...[...groups].map(([because, group]) => (group.length === 1 ? changeRow(group[0] as CalibrationChange) : `    ${group.length} rules  ${clean(because)}`)),
    ...changes.filter(change => !isCounted(change)).map(changeRow),
  ];
}

/** The first line: what calibrating changed or would change; or that nothing, and whether a person's settings differ. */
function headline(calibration: Calibration, changed: boolean): string {
  const name = clean(calibration.repositoryName);
  if (changed) return `● ${calibration.dryRun ? "Calibrating would change" : "Calibrated"} ${name}'s rule settings from its lint config (read as data, never run):`;
  return calibration.changes.length === 0
    ? `● ${name}'s rule settings already follow its lint config (read as data, never run).`
    : `● Nothing to change in ${name}'s rule settings from its lint config (read as data, never run), but some of yours differ from it:`;
}

/** `calibration` as `rerail packs calibrate` prints it. */
export function calibrationText(calibration: Calibration): string {
  const changed = calibration.changes.some(change => change.kind !== "kept");
  const sections = SECTIONS.flatMap(({ kind, heading }) => {
    const changes = calibration.changes.filter(change => change.kind === kind);
    return changes.length === 0 ? [] : [`  ${heading}`, ...sectionRows(changes)];
  });
  return [
    headline(calibration, changed),
    ...sections,
    ...(calibration.notes.length === 0 ? [] : ["  About your lint config:", ...calibration.notes.map(note => `    ${clean(note)}`)]),
    ...(calibration.dryRun && changed ? ["  Nothing was written (--dry-run)."] : []),
  ].join("\n");
}

/** Where `rerail packs calibrate` reads and writes, and prints. */
export interface CalibrateCommandIo extends Omit<CalibrateOptions, "dryRun"> {
  readonly stdout?: { write(text: string): unknown };
}

/** `rerail packs calibrate [--repo <dir>] [--dry-run] [--json]`. */
export function runPacksCalibrateCommand(args: readonly string[], usage: () => string, io: CalibrateCommandIo = {}): number {
  const { stdout = process.stdout, ...where } = io;
  if (hasHelpFlag(args)) return writeCommandUsage("packs", "calibrate", stdout);
  const { flags, options } = parseArguments(
    args,
    { flags: ["--dry-run", "--json"], options: ["--repo"] },
    argument => `Unknown packs calibrate option: ${argument}\n\n${usage()}`,
  );
  const repo = options.get("--repo") ?? process.cwd();
  const calibration = calibratePacks(repo, { ...where, dryRun: flags.has("--dry-run") });
  // Only a calibration that writes settings can change the checkout's program.
  if (!flags.has("--dry-run")) requestPreparation(where.home ?? defaultRerailHome(), resolve(repo));
  stdout.write(`${flags.has("--json") ? JSON.stringify(calibration) : calibrationText(calibration)}\n`);
  return 0;
}
