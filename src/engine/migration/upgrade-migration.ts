/**
 * `rerail migrate`'s model: the migrations a Rerail home and a repository need after an upgrade from an earlier
 * release, each a step that plans without writing and applies what it planned, run in one order under one lock, with a
 * backup of everything a step changes taken before it changes it.
 *
 * Apply assumes external file writers are quiescent: close editors, agents and older daemons first. The lock
 * coordinates cooperating Rerail processes, not arbitrary file writers. The models under `formal/upgrade` check
 * their abstractions, not this TypeScript/filesystem implementation.
 *
 * A step plans from what is on disk now, so the plan after a step that converged has nothing pending: that is how a
 * second run is a no-op and how a run cut short resumes. The runner checks it after every step it applies. Every write
 * a step makes goes through the context's {@link MigrationWriter}, one file or one database transaction at a time, so a
 * test can stop the run between any two writes and run it again.
 */
import { createHash, randomUUID } from "node:crypto";
import { chmodSync, closeSync, copyFileSync, existsSync, mkdirSync, openSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { basename, dirname, isAbsolute, join, relative, sep } from "node:path";
import { createTwoFilesPatch } from "diff";
import { replaceFileSync, sidecarWriter } from "../file-replace.js";
import { processState } from "../process-liveness.js";
import { withHomeLock } from "../native/file-lock.js";
import { runningCoreVersion } from "../catalog/rule-catalog.js";
import { openObservedSqlite } from "../storage/damage/observed-sqlite.js";
import { RERAIL_DATABASE_FILE, type RerailDatabase } from "../storage/database.js";

/** The schema id of `rerail migrate --json`'s document. */
export const MIGRATE_SCHEMA = "rerail.migrate/1";

/**
 * The steps, in the order they run. This machine's own first: the rules an earlier Rerail kept in its database become
 * files in the Rerail home (`personal-rules`), which Rerail also does on its own at its first run after an update
 * (Decision 0797 §3). Then the repository's, which write files the team commits and so run only when asked
 * (`repositoryFiles`): rules a person chooses for the team move into `.rerail/rules/` (`custom-rules`), the
 * repository's packs and rule files are brought to this Rerail's formats (`repository-packs`, `rule-syntax`), and the
 * configuration moves into `.rerail/rerail.json` last (`configuration`): it is the one step a release before 0.3.0
 * cannot follow, since it reads packs from `.rerail/packs.json` alone.
 */
/** In the Rerail home: backups written before `rerail migrate` changes files or the database. */
export const MIGRATE_BACKUPS_FOLDER = "backups";

export const UPGRADE_STEP_ORDER = ["personal-rules", "custom-rules", "repository-packs", "rule-syntax", "configuration"] as const;

export type UpgradeStepId = (typeof UPGRADE_STEP_ORDER)[number];

/**
 * A step migrates this machine's Rerail home and database, or the files of the repository it runs in, which the team
 * commits and every teammate's Rerail then reads.
 */
export type UpgradeStepScope = "machine" | "repository";

/** Each step's scope. */
export const UPGRADE_STEP_SCOPES: Readonly<Record<UpgradeStepId, UpgradeStepScope>> = {
  "personal-rules": "machine",
  "custom-rules": "repository",
  "repository-packs": "repository",
  "rule-syntax": "repository",
  configuration: "repository",
};

/**
 * Why a step of the repository's waits for `--repository-files`: what it writes is read by every Rerail that scans the
 * repository, the teammates', the CI's and a hosted scanner's, and an earlier release may not read it, or read it as
 * something else (a release before 0.3.0 reads no packs from `.rerail/rerail.json` and passes without them). So it is
 * for once they all run the release `coreVersion` that writes it, or a later one.
 */
export function repositoryFilesWait(coreVersion: string): string {
  return `It writes this repository's files, which every Rerail that scans it reads: run rerail migrate --apply --repository-files once every teammate, CI job and scanner of this repository runs Rerail ${coreVersion} or later. Until then the repository runs as it is.`;
}

/** One write a migration makes: a file, a file removed, or one transaction on the Rerail database. */
export type MigrationWrite =
  | { readonly kind: "write"; readonly path: string; readonly text: string }
  | { readonly kind: "remove"; readonly path: string }
  | { readonly kind: "database"; readonly label: string };

/**
 * Where every write of a migration goes. A file is replaced whole (a temporary file renamed over it) and left alone
 * when it already holds `text`; a removal of a file that is gone does nothing; a database write is one transaction the
 * step runs inside `action`.
 */
export interface MigrationWriter {
  write(path: string, text: string, validate?: () => void): void;
  remove(path: string, validate?: () => void): void;
  database<T>(label: string, action: () => T): T;
}

/**
 * Removes what an earlier write of `path` that was cut short left beside it: its new text, under the name
 * `replaceFileSync` gives it (`<path>.<pid>.<uuid>.tmp`), written by a process that is gone, or by this one, which
 * writes one file at a time and so has no write of `path` under way. In a repository, `git add -A` would commit it.
 * `path`'s folder must exist.
 */
function removeCutShortWrites(path: string): void {
  for (const name of readdirSync(dirname(path))) {
    if (!name.startsWith(`${basename(path)}.`)) continue;
    const pid = sidecarWriter(name);
    if (pid !== undefined && (pid === process.pid || processState(pid) === "gone")) rmSync(join(dirname(path), name), { force: true });
  }
}

/** Called before each write the migration makes, numbered from 0; a test throws here to stop the run before it. */
export type BeforeWrite = (write: MigrationWrite, index: number) => void;

/**
 * The writer `rerail migrate` and `rerail config migrate` write through, calling `beforeWrite` before each write that
 * changes something. Before a file is written, the replacements of it an earlier run stopped part way left are removed.
 * A home-relative file stays private, and a caller may validate its optimistic snapshot immediately before writing.
 */
export function migrationWriter(beforeWrite?: BeforeWrite, home?: string): MigrationWriter {
  let index = 0;
  const before = (write: MigrationWrite): void => {
    beforeWrite?.(write, index);
    index += 1;
  };
  return {
    write(path, text, validate) {
      // Before the check for the same text: a replacement left beside a file that holds the text by now goes too.
      if (existsSync(dirname(path))) removeCutShortWrites(path);
      const current = readTextIfFile(path);
      if (current === text) return;
      before({ kind: "write", path, text });
      validate?.();
      const fromHome = home === undefined ? undefined : relative(home, path);
      const privateFile = fromHome !== undefined && !isAbsolute(fromHome) && fromHome !== ".." && !fromHome.startsWith(`..${sep}`);
      mkdirSync(dirname(path), { recursive: true, mode: privateFile ? 0o700 : 0o755 });
      if (privateFile && dirname(path) !== home) chmodSync(dirname(path), 0o700);
      // Home rules are private; repository files retain Git's ordinary readable permissions.
      const mode = privateFile ? 0o600 : current === undefined ? 0o644 : statSync(path).mode & 0o777;
      replaceFileSync(path, text, { mode });
    },
    remove(path, validate) {
      if (!existsSync(path)) return;
      before({ kind: "remove", path });
      validate?.();
      rmSync(path);
    },
    database(label, action) {
      before({ kind: "database", label });
      return action();
    },
  };
}

/** The writer a plan runs with: planning never writes. */
const PLANNING_WRITER: MigrationWriter = {
  write: path => {
    throw new Error(`A migration plan wrote ${path}: only applying a plan writes.`);
  },
  remove: path => {
    throw new Error(`A migration plan removed ${path}: only applying a plan writes.`);
  },
  database: label => {
    throw new Error(`A migration plan wrote the Rerail database (${label}): only applying a plan writes.`);
  },
};

/** What a step needs: where it runs, the answers it was given, and the writer every write goes through. */
export interface UpgradeContext {
  /** The Rerail home (`~/.rerail`). */
  readonly home: string;
  /** The top level of the checkout `rerail migrate` runs in; undefined outside Git, where repository steps do nothing. */
  readonly repository: string | undefined;
  /** The running Rerail's version. */
  readonly coreVersion: string;
  readonly env: NodeJS.ProcessEnv;
  /** Answers to the steps' questions (`--choose <question>=<answer>`), by question id. */
  readonly answers: ReadonlyMap<string, string>;
  /** Move rules this machine holds for every repository, not only the one it runs in (`--all-repositories`). */
  readonly allRepositories: boolean;
  /** Default machine planning discovers repository work; an explicit repository preview validates it. Direct step callers default to validation. */
  readonly repositoryPlanning?: "discover" | "validate";
  readonly writer: MigrationWriter;
}

/** A file a step writes or removes, with the unified diff of the change. */
export interface PlannedFile {
  readonly path: string;
  readonly action: "write" | "remove";
  readonly diff: string;
}

/**
 * What a migration does to one thing it migrates: a rule, a setting, a pack entry or a file. `move` and `rewrite`
 * change it; `keep` leaves it as it is, already migrated or needing nothing; `refuse` leaves it and says why
 * (`reason`), and what the person does about it (`fix`).
 */
export interface MigrationItem {
  readonly kind: "rule" | "setting" | "pack" | "file";
  readonly id: string;
  readonly outcome: "move" | "rewrite" | "keep" | "refuse";
  /** Where it is now: a file, or `database` for a row of the Rerail database. */
  readonly from?: string;
  /** Where it goes. */
  readonly to?: string;
  readonly reason?: string;
  readonly fix?: string;
}

/** A choice a step cannot make from the data, which the person makes (`--choose <id>=<answer>`, or asked at a terminal). */
export interface MigrationQuestion {
  readonly id: string;
  readonly prompt: string;
  readonly choices: readonly string[];
}

/** What a step will do, read from what is on disk now. */
export interface StepPlan {
  /** Whether work remains: a file/database write, or a choice needed before those writes can be planned. */
  readonly pending: boolean;
  /** Why this is discovery only, not a validated rule-language write plan. */
  readonly deferred?: string;
  /** What it will do, in words; or why there is nothing to do. */
  readonly lines: readonly string[];
  readonly files: readonly PlannedFile[];
  /** Whether it writes the Rerail database (which is then copied before it does). */
  readonly database: boolean;
  readonly items: readonly MigrationItem[];
  /** Questions it needs answered before it can apply; unanswered, it applies nothing. */
  readonly questions: readonly MigrationQuestion[];
}

/** What a step did. */
export interface StepResult {
  readonly lines: readonly string[];
  readonly items: readonly MigrationItem[];
}

/**
 * One migration. `plan` writes nothing; `apply` writes only through `context.writer`, and only what `plan` gave. Whether
 * it has something to do, told cheaply for `rerail update`, status and the dashboard, is its detector's
 * (`pending-migrations.ts`), and its scope is {@link UPGRADE_STEP_SCOPES}'s.
 */
export interface UpgradeStep {
  readonly id: UpgradeStepId;
  readonly title: string;
  readonly scope: UpgradeStepScope;
  plan(context: UpgradeContext): Promise<StepPlan>;
  apply(context: UpgradeContext, plan: StepPlan): Promise<StepResult>;
}

/** A step as `rerail.migrate/1` reports it: its plan, and what applying it did. */
export interface StepDocument extends StepPlan {
  readonly step: UpgradeStepId;
  readonly title: string;
  readonly scope: UpgradeStepScope;
  /** Whether it was applied in this run. */
  readonly applied: boolean;
  /**
   * After it was applied, whether its plan then had nothing pending; null when it was not applied. A step that did not
   * converge is a bug in the step, reported and exiting 1.
   */
  readonly converged: boolean | null;
  /** What applying it said; empty when it was not applied. */
  readonly result: readonly string[];
  /**
   * Why it was not applied though pending, and is not a failure: a step of the repository's without `--repository-files`
   * ({@link repositoryFilesWait}), or a question no one answered, naming the `--choose` that answers it.
   */
  readonly waiting: string | null;
  /** Why planning, backing up, applying or checking the step failed. */
  readonly stopped: string | null;
}

/** `rerail migrate --json`'s document. */
export interface MigrationDocument {
  readonly schema: typeof MIGRATE_SCHEMA;
  /** Whether this run applied the plan (`--apply`), or only showed it. */
  readonly applied: boolean;
  /** Whether the steps of the repository's were included (`--repository-files`). */
  readonly repositoryFiles: boolean;
  readonly home: string;
  readonly repository: string | null;
  /** The folder the run copied what it changed into, before changing it; null when it changed nothing. */
  readonly backup: string | null;
  readonly steps: readonly StepDocument[];
  /**
   * Whether a step `--apply` would run (with `--repository-files` when this run had it) has something left to do. A
   * step waiting for an answer counts; a step of the repository's without `--repository-files` does not.
   */
  readonly pending: boolean;
  /** Whether a step of the repository's has something to do, applied only with `--repository-files`. */
  readonly repositoryPending: boolean;
  /** The items refused, in every step. */
  readonly refused: readonly MigrationItem[];
}

/** What a migration runs on, and with which steps. */
export interface MigrationOptions {
  readonly home: string;
  readonly repository?: string | undefined;
  readonly coreVersion?: string;
  readonly env?: NodeJS.ProcessEnv;
  readonly answers?: ReadonlyMap<string, string>;
  readonly allRepositories?: boolean;
  /** The steps, in order; the registry's (`UPGRADE_STEPS`) when the caller passes them. */
  readonly steps: readonly UpgradeStep[];
  /** Only these steps. */
  readonly only?: readonly UpgradeStepId[];
  /** Apply the steps of the repository's too (`--repository-files`); without it they are planned and shown only. */
  readonly repositoryFiles?: boolean;
}

/** How an applied migration writes. */
export interface ApplyOptions {
  /** Called before each write; tests stop the run here. */
  readonly beforeWrite?: BeforeWrite;
  /** Called after each step applied, before its plan is checked again. */
  readonly afterStep?: (step: UpgradeStepId) => void;
  /** Copy what is changed before changing it (default true). */
  readonly backup?: boolean;
  /** How long to wait for another `rerail migrate` on this home (default 0: refuse at once). */
  readonly lockWaitMs?: number;
}

function contextOf(options: MigrationOptions, writer: MigrationWriter): UpgradeContext {
  return {
    home: options.home,
    repository: options.repository,
    coreVersion: options.coreVersion ?? runningCoreVersion(),
    env: options.env ?? process.env,
    answers: options.answers ?? new Map(),
    allRepositories: options.allRepositories ?? false,
    repositoryPlanning: options.repositoryFiles === true || options.only !== undefined ? "validate" : "discover",
    writer,
  };
}

type Outcome = Partial<Pick<StepDocument, "applied" | "converged" | "result" | "waiting" | "stopped">>;

/** A failed plan leaves unknown work pending, without claiming any planned writes. */
const UNPLANNED: StepPlan = { pending: true, lines: [], files: [], database: false, items: [], questions: [] };

function stepDocument(step: UpgradeStep, plan: StepPlan, outcome: Outcome = {}): StepDocument {
  return { step: step.id, title: step.title, scope: step.scope, ...plan, applied: false, converged: null, result: [], waiting: null, stopped: null, ...outcome };
}

/**
 * Why `step`, whose plan is `plan`, is not applied though pending, or undefined when it is applied: a step of the
 * repository's without `repositoryFiles`, or questions without answers.
 */
function waitingFor(step: UpgradeStep, plan: StepPlan, context: UpgradeContext, repositoryFiles: boolean): string | undefined {
  if (step.scope === "repository" && !repositoryFiles) return repositoryFilesWait(context.coreVersion);
  const open = plan.questions.filter(question => !context.answers.has(question.id));
  if (open.length === 0) return undefined;
  return `It needs ${open.length === 1 ? "an answer" : "answers"}: ${open.map(question => `--choose ${question.id}=<${question.choices.join("|")}>`).join(" ")}`;
}

/** Configuration cannot repair away an earlier refusal and silently enable that repository step on the next run. */
function configurationWait(step: UpgradeStep, earlier: readonly StepDocument[]): string | undefined {
  if (step.id !== "configuration") return undefined;
  const blocked = earlier.filter(previous => previous.scope === "repository"
    && (previous.stopped !== null || previous.converged === false || (previous.pending && previous.waiting !== null)
      || previous.items.some(item => item.outcome === "refuse")));
  if (blocked.length === 0) return undefined;
  return `Configuration waits for unresolved repository migrations: ${blocked.map(previous => previous.step).join(", ")}. Resolve their reports before rerunning. If an invalid manifest is their only blocker, review rerail migrate --only configuration, then repair it first with rerail migrate --apply --repository-files --only configuration.`;
}

function documentOf(options: MigrationOptions, applied: boolean, backup: string | null, steps: readonly StepDocument[]): MigrationDocument {
  const left = (step: StepDocument): boolean => step.applied ? step.converged === false : step.pending;
  const applicable = (step: StepDocument): boolean => step.scope === "machine" || options.repositoryFiles === true;
  return {
    schema: MIGRATE_SCHEMA,
    applied,
    repositoryFiles: options.repositoryFiles === true,
    home: options.home,
    repository: options.repository ?? null,
    backup,
    steps,
    pending: steps.some(step => applicable(step) && left(step)),
    repositoryPending: steps.some(step => step.scope === "repository" && left(step)),
    refused: steps.flatMap(step => step.items.filter(item => item.outcome === "refuse")),
  };
}

/** Every step's plan, from what is on disk now, each pending one saying why it would wait. Writes nothing. */
export async function planMigration(options: MigrationOptions): Promise<MigrationDocument> {
  const context = contextOf(options, PLANNING_WRITER);
  const steps: StepDocument[] = [];
  for (const step of options.steps) {
    if (options.only !== undefined && !options.only.includes(step.id)) continue;
    let plan = UNPLANNED;
    try {
      plan = await step.plan(context);
      const waiting = plan.pending ? waitingFor(step, plan, context, options.repositoryFiles === true) ?? configurationWait(step, steps) : undefined;
      steps.push(stepDocument(step, plan, waiting === undefined ? {} : { waiting }));
    } catch (error) {
      steps.push(stepDocument(step, plan, { stopped: error instanceof Error ? error.message : String(error) }));
    }
  }
  return documentOf(options, false, null, steps);
}

/**
 * Applies every step in order under the home's `migrate` lock: each is planned again from what the steps before it left
 * on disk, its files and the database copied into the run's backup folder, applied, and planned once more to check
 * that nothing is left pending. A step that waits or throws is reported; independent steps still run, but the final
 * configuration move waits for unresolved repository steps so it cannot enable their refused writes on a rerun.
 */
export async function applyMigration(options: MigrationOptions, apply: ApplyOptions = {}): Promise<MigrationDocument> {
  return await withHomeLock(options.home, {
    name: "migrate",
    waitMs: apply.lockWaitMs ?? 0,
    busy: holder => new Error(`Another rerail migrate (${holder === undefined ? "starting" : `pid ${holder.pid}`}) is running on ${options.home}; run this again once it is done.`),
  }, async () => {
    const context = contextOf(options, migrationWriter(apply.beforeWrite, options.home));
    const backup = new MigrationBackup(options.home, apply.backup !== false);
    const steps: StepDocument[] = [];
    for (const step of options.steps) {
      if (options.only !== undefined && !options.only.includes(step.id)) continue;
      let plan = UNPLANNED;
      let result: StepResult | undefined;
      try {
        plan = await step.plan(context);
        if (!plan.pending) {
          steps.push(stepDocument(step, plan));
          continue;
        }
        const waiting = waitingFor(step, plan, context, options.repositoryFiles === true) ?? configurationWait(step, steps);
        if (waiting !== undefined) {
          steps.push(stepDocument(step, plan, { waiting }));
          continue;
        }
        backup.save(plan);
        result = await step.apply(context, plan);
        apply.afterStep?.(step.id);
        const after = await step.plan(context);
        steps.push(stepDocument(step, { ...plan, items: result.items }, { applied: true, converged: !after.pending, result: result.lines }));
      } catch (error) {
        steps.push(stepDocument(step, result === undefined ? plan : { ...plan, items: result.items }, {
          applied: result !== undefined,
          converged: result === undefined ? null : false,
          result: result?.lines ?? [],
          stopped: error instanceof Error ? error.message : String(error),
        }));
      }
    }
    return documentOf(options, true, backup.folder ?? null, steps);
  });
}

/** A file's text, or undefined when there is no file there. */
export function readTextIfFile(path: string): string | undefined {
  try {
    return readFileSync(path, "utf8");
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT" || (error as NodeJS.ErrnoException).code === "ENOTDIR") return undefined;
    throw error;
  }
}

/** The plan for writing `text` at `path` (`label` naming it in the diff), or undefined when it already holds that. */
export function plannedWrite(path: string, text: string, label: string): PlannedFile | undefined {
  const current = readTextIfFile(path);
  if (current === text) return undefined;
  return { path, action: "write", diff: createTwoFilesPatch(current === undefined ? "/dev/null" : `a/${label}`, `b/${label}`, current ?? "", text) };
}

/** The plan for removing `path` (`label` naming it in the diff), or undefined when it is gone already. */
export function plannedRemove(path: string, label: string): PlannedFile | undefined {
  const current = readTextIfFile(path);
  if (current === undefined) return undefined;
  return { path, action: "remove", diff: createTwoFilesPatch(`a/${label}`, "/dev/null", current, "") };
}

/**
 * One run's copies of what it changes, in `<home>/backups/migrate-<time>-<pid>/`, made only once a step is about to
 * write: each file a step writes or removes as it was (`files/<n>-<name>`, listed in `backup.json` with where it came
 * from), or its prior absence (`copy: null`), and the database once, before the first step that writes it.
 */
export class MigrationBackup {
  folder: string | undefined;
  private readonly saved = new Map<string, string>();
  private readonly entries: { original: string; copy: string | null }[] = [];
  private readonly history: { original: string; copy: string | null }[] = [];
  private databaseSaved = false;
  private databaseCopy: string | null = null;
  // not checkout-keyed: rule ids whose previous rows this backup has saved
  private readonly ruleRows = new Map<string, { digest: string; snapshots: unknown[] }>();

  constructor(private readonly home: string, private readonly enabled: boolean, private readonly trackChanges = false) {}

  save(plan: { readonly files: readonly { readonly path: string }[]; readonly database: boolean }): void {
    if (!this.enabled) return;
    for (const file of plan.files) this.saveFile(file.path);
    if (plan.database && !this.databaseSaved) {
      const database = join(this.home, RERAIL_DATABASE_FILE);
      if (existsSync(database)) {
        const copy = join(this.ensureFolder(), RERAIL_DATABASE_FILE);
        // VACUUM INTO fills an empty file, keeping the mode it was created with: the database is private.
        closeSync(openSync(copy, "wx", 0o600));
        const source = openObservedSqlite(database, { readonly: true, fileMustExist: true });
        try {
          source.pragma("busy_timeout = 5000");
          source.prepare("VACUUM INTO ?").run(copy);
        } finally {
          source.close();
        }
        this.databaseCopy = RERAIL_DATABASE_FILE;
      } else {
        // A later database write must not turn its initial absence into an empty after-image backup.
        for (const path of [database, `${database}-wal`, `${database}-shm`]) this.saveFile(path);
      }
      this.databaseSaved = true;
    }
    if (this.folder !== undefined) {
      const manifest = {
        files: this.entries,
        ...(this.history.length === 0 ? {} : { history: this.history }),
        database: this.databaseCopy,
      };
      writeFileSync(join(this.folder, "backup.json"), `${JSON.stringify(manifest, null, 2)}\n`, { mode: 0o600 });
    }
  }

  private saveFile(path: string): void {
    const previous = this.saved.get(path);
    if (previous !== undefined && !this.trackChanges) return;
    const present = existsSync(path);
    const digest = this.trackChanges ? (present ? createHash("sha256").update(readFileSync(path)).digest("hex") : "absent") : "saved";
    if (previous !== undefined && previous === digest) return;
    const folder = this.ensureFolder();
    const index = this.entries.length + this.history.length;
    const copy = present ? join("files", `${index}-${basename(path)}`) : null;
    if (copy !== null) {
      const target = join(folder, copy);
      copyFileSync(path, target);
      chmodSync(target, 0o600);
    }
    this.saved.set(path, digest);
    (previous === undefined ? this.entries : this.history).push({ original: path, copy });
  }

  /** Ordinary personal-rule saves back up only those rules, never the unrelated session/history database. */
  saveRuleRows(db: RerailDatabase, ids: readonly string[]): void {
    if (!this.enabled) return;
    let changed = false;
    for (const id of ids) {
      const existing = this.ruleRows.get(id);
      if (existing !== undefined && !this.trackChanges) continue;
      const snapshot = {
        rule: db.$client.prepare("SELECT * FROM library_rules WHERE rule_id = ?").get(id) ?? null,
        attachments: db.$client.prepare("SELECT * FROM rule_attachments WHERE source_kind = 'library_rule' AND source_id = ?").all(id),
        settings: db.$client.prepare("SELECT * FROM rule_settings WHERE target_kind = 'rule' AND target_id = ?").all(id),
        identity: db.$client.prepare("SELECT * FROM rule_catalog_identities WHERE rule_id = ?").get(id) ?? null,
        record: db.$client.prepare("SELECT * FROM home_rule_records WHERE rule_id = ?").get(id) ?? null,
      };
      const digest = createHash("sha256").update(JSON.stringify(snapshot)).digest("hex");
      if (existing !== undefined && existing.digest === digest) continue;
      if (existing === undefined) this.ruleRows.set(id, { digest, snapshots: [snapshot] });
      else {
        existing.digest = digest;
        existing.snapshots.push(snapshot);
      }
      changed = true;
    }
    if (!changed) return;
    const output = Object.fromEntries([...this.ruleRows].map(([id, entry]) => [id, entry.snapshots]));
    writeFileSync(join(this.ensureFolder(), "personal-rules.json"), `${JSON.stringify(output, null, 2)}\n`, { mode: 0o600 });
  }

  private ensureFolder(): string {
    if (this.folder === undefined) {
      const stamp = new Date().toISOString().replace(/[:.]/gu, "-");
      const folder = join(this.home, MIGRATE_BACKUPS_FOLDER, `migrate-${stamp}-${process.pid}-${randomUUID()}`);
      mkdirSync(join(folder, "files"), { recursive: true, mode: 0o700 });
      this.folder = folder;
    }
    return this.folder;
  }
}
