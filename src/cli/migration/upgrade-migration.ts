/**
 * `rerail migrate`'s model: the migrations a Rerail home and a repository need after an upgrade from an earlier
 * release, each a step that plans without writing and applies what it planned, run in one order under one lock, with a
 * backup of everything a step changes taken before it changes it.
 *
 * A step plans from what is on disk now, so the plan after a step that converged has nothing pending: that is how a
 * second run is a no-op and how a run cut short resumes. The runner checks it after every step it applies. Every write
 * a step makes goes through the context's {@link MigrationWriter}, one file or one database transaction at a time, so a
 * test can stop the run between any two writes and run it again.
 */
import { closeSync, copyFileSync, existsSync, mkdirSync, openSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { basename, dirname, join, relative } from "node:path";
import { createTwoFilesPatch } from "diff";
import { replaceFileSync, sidecarWriter } from "../../engine/file-replace.js";
import { processAlive } from "../../runtime/daemon-control.js";
import { withHomeLock } from "../../engine/native/file-lock.js";
import { runningCoreVersion } from "../../engine/catalog/rule-catalog.js";
import { openObservedSqlite } from "../../engine/storage/damage/observed-sqlite.js";
import { RERAIL_DATABASE_FILE } from "../../engine/storage/database.js";

/** The schema id of `rerail migrate --json`'s document. */
export const MIGRATE_SCHEMA = "rerail.migrate/1";

/**
 * The steps, in the order they run: rules kept in the database move to files first, so the steps after them see every
 * rule as a file; the configuration names the repository's packs before the packs are migrated; rule files are
 * rewritten last, the moved ones and the packs' among them.
 */
export const UPGRADE_STEP_ORDER = ["custom-rules", "configuration", "repository-packs", "rule-syntax"] as const;

export type UpgradeStepId = (typeof UPGRADE_STEP_ORDER)[number];

/** A step migrates this machine's Rerail home (and the rules it held for repositories), or one repository's files. */
export type UpgradeStepScope = "machine" | "repository";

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
  write(path: string, text: string): void;
  remove(path: string): void;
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
    if (pid !== undefined && (pid === process.pid || !processAlive(pid))) rmSync(join(dirname(path), name), { force: true });
  }
}

/** Called before each write the migration makes, numbered from 0; a test throws here to stop the run before it. */
export type BeforeWrite = (write: MigrationWrite, index: number) => void;

/** The writer `rerail migrate` writes through, calling `beforeWrite` before each write that changes something. */
export function migrationWriter(beforeWrite?: BeforeWrite): MigrationWriter {
  let index = 0;
  const before = (write: MigrationWrite): void => {
    beforeWrite?.(write, index);
    index += 1;
  };
  return {
    write(path, text) {
      const current = readTextIfFile(path);
      if (current === text) return;
      before({ kind: "write", path, text });
      mkdirSync(dirname(path), { recursive: true });
      removeCutShortWrites(path);
      // A file the person made keeps its permissions; a new one is readable by all, as Git checks one out.
      const mode = current === undefined ? 0o644 : statSync(path).mode & 0o777;
      replaceFileSync(path, text, { mode });
    },
    remove(path) {
      if (!existsSync(path)) return;
      before({ kind: "remove", path });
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
  /** Whether it writes anything: a file or the database. */
  readonly pending: boolean;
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

/** One migration. `plan` writes nothing; `apply` writes only through `context.writer`, and only what `plan` gave. */
export interface UpgradeStep {
  readonly id: UpgradeStepId;
  readonly title: string;
  readonly scope: UpgradeStepScope;
  /**
   * Whether it has something to do, in one line, cheaply: no engine, no network, the database read-only. `rerail
   * update`, `rerail status` and the dashboard call it to say a migration is pending. Undefined when nothing is.
   */
  detect(context: Omit<UpgradeContext, "writer">): string | undefined;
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
  /** Why it was not applied though pending: an unanswered question, or an error. */
  readonly stopped: string | null;
}

/** `rerail migrate --json`'s document. */
export interface MigrationDocument {
  readonly schema: typeof MIGRATE_SCHEMA;
  /** Whether this run applied the plan (`--apply`), or only showed it. */
  readonly applied: boolean;
  readonly home: string;
  readonly repository: string | null;
  /** The folder the run copied what it changed into, before changing it; null when it changed nothing. */
  readonly backup: string | null;
  readonly steps: readonly StepDocument[];
  /** Whether a step has something left to do. */
  readonly pending: boolean;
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
    writer,
  };
}

function stepDocument(step: UpgradeStep, plan: StepPlan, applied: Partial<Pick<StepDocument, "applied" | "converged" | "result" | "stopped">> = {}): StepDocument {
  return { step: step.id, title: step.title, scope: step.scope, ...plan, applied: false, converged: null, result: [], stopped: null, ...applied };
}

function documentOf(options: MigrationOptions, applied: boolean, backup: string | null, steps: readonly StepDocument[]): MigrationDocument {
  return {
    schema: MIGRATE_SCHEMA,
    applied,
    home: options.home,
    repository: options.repository ?? null,
    backup,
    steps,
    pending: steps.some(step => step.applied ? step.converged === false : step.pending),
    refused: steps.flatMap(step => step.items.filter(item => item.outcome === "refuse")),
  };
}

/** Every step's plan, from what is on disk now. Writes nothing. */
export async function planMigration(options: MigrationOptions): Promise<MigrationDocument> {
  const context = contextOf(options, PLANNING_WRITER);
  const steps: StepDocument[] = [];
  for (const step of options.steps) {
    if (options.only === undefined || options.only.includes(step.id)) steps.push(stepDocument(step, await step.plan(context)));
  }
  return documentOf(options, false, null, steps);
}

/**
 * Applies every step in order under the home's `migrate` lock: each is planned again from what the steps before it left
 * on disk, its files and the database copied into the run's backup folder, applied, and planned once more to check
 * that nothing is left pending. A step with an unanswered question, or one that throws, is reported and the steps after
 * it still run: each plans from the disk, so what one leaves undone is theirs to see.
 */
export async function applyMigration(options: MigrationOptions, apply: ApplyOptions = {}): Promise<MigrationDocument> {
  return await withHomeLock(options.home, {
    name: "migrate",
    waitMs: apply.lockWaitMs ?? 0,
    busy: holder => new Error(`Another rerail migrate (${holder === undefined ? "starting" : `pid ${holder.pid}`}) is running on ${options.home}; run this again once it is done.`),
  }, async () => {
    const context = contextOf(options, migrationWriter(apply.beforeWrite));
    const backup = new MigrationBackup(options.home, apply.backup !== false);
    const steps: StepDocument[] = [];
    for (const step of options.steps) {
      if (options.only !== undefined && !options.only.includes(step.id)) continue;
      const plan = await step.plan(context);
      if (!plan.pending) {
        steps.push(stepDocument(step, plan));
        continue;
      }
      const open = plan.questions.filter(question => !context.answers.has(question.id));
      if (open.length > 0) {
        steps.push(stepDocument(step, plan, { stopped: `It needs an answer: ${open.map(question => `--choose ${question.id}=<${question.choices.join("|")}>`).join(", ")}.` }));
        continue;
      }
      backup.save(plan);
      let result: StepResult;
      try {
        result = await step.apply(context, plan);
      } catch (error) {
        steps.push(stepDocument(step, plan, { stopped: error instanceof Error ? error.message : String(error) }));
        continue;
      }
      apply.afterStep?.(step.id);
      const after = await step.plan(context);
      steps.push(stepDocument(step, { ...plan, items: result.items }, { applied: true, converged: !after.pending, result: result.lines }));
    }
    return documentOf(options, true, backup.folder ?? null, steps);
  });
}

/** One line per step with something to do, cheaply (`UpgradeStep.detect`), for `rerail update`, status and the dashboard. */
export interface PendingMigration {
  readonly step: UpgradeStepId;
  readonly scope: UpgradeStepScope;
  readonly summary: string;
}

/** The steps with something to do for `home` and the repository at `repository`. Never throws: a step that fails to tell is skipped. */
export function pendingMigrations(options: Omit<MigrationOptions, "answers" | "only">): PendingMigration[] {
  const context = contextOf(options, PLANNING_WRITER);
  return options.steps.flatMap(step => {
    if (step.scope === "repository" && options.repository === undefined) return [];
    try {
      const summary = step.detect(context);
      return summary === undefined ? [] : [{ step: step.id, scope: step.scope, summary }];
    } catch {
      return [];
    }
  });
}

/** The command that runs the pending migrations for the repository at `repository` (or this machine's alone). */
export function migrateCommand(repository: string | undefined, cwd: string = process.cwd()): string {
  if (repository === undefined || relative(cwd, repository) === "") return "rerail migrate";
  return `rerail migrate --repo ${/[\s"'$`\\]/u.test(repository) ? JSON.stringify(repository) : repository}`;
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
 * from), and the database once, before the first step that writes it.
 */
class MigrationBackup {
  folder: string | undefined;
  private readonly saved = new Set<string>();
  private readonly entries: { original: string; copy: string }[] = [];
  private databaseSaved = false;

  constructor(private readonly home: string, private readonly enabled: boolean) {}

  save(plan: StepPlan): void {
    if (!this.enabled) return;
    for (const file of plan.files) {
      if (this.saved.has(file.path) || !existsSync(file.path)) continue;
      const copy = join("files", `${this.entries.length}-${basename(file.path)}`);
      copyFileSync(file.path, join(this.ensureFolder(), copy));
      this.saved.add(file.path);
      this.entries.push({ original: file.path, copy });
    }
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
      }
      this.databaseSaved = true;
    }
    if (this.folder !== undefined) {
      writeFileSync(join(this.folder, "backup.json"), `${JSON.stringify({ files: this.entries, database: this.databaseSaved ? RERAIL_DATABASE_FILE : null }, null, 2)}\n`, { mode: 0o600 });
    }
  }

  private ensureFolder(): string {
    if (this.folder === undefined) {
      const stamp = new Date().toISOString().replace(/[:.]/gu, "-");
      this.folder = join(this.home, "backups", `migrate-${stamp}-${process.pid}`);
      mkdirSync(join(this.folder, "files"), { recursive: true, mode: 0o700 });
    }
    return this.folder;
  }
}
