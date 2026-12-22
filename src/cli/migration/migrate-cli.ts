/**
 * `rerail migrate`: the one command a person runs after updating Rerail. It finds every migration this machine's Rerail
 * home and the repository it runs in need (`UPGRADE_STEPS`), shows the plan, and applies it only when asked
 * (`--apply`, or yes at a terminal): a backup first, then each step in order, each reported rule by rule with what moved
 * and what was refused and why. Run again, it finds nothing to do. `rerail update` never runs it (Decision 0797 §3).
 */
import { relative, resolve } from "node:path";
import { createInterface } from "node:readline/promises";
import { parseArguments } from "../../daemon/daemon.js";
import { agentSession } from "../../engine/agent-session.js";
import { repositoryAt } from "../../engine/migration/pending-migrations.js";
import { defaultRerailHome } from "../../engine/storage/rerail-home.js";
import { clean } from "../../harness/setup-screens.js";
import {
  applyMigration,
  planMigration,
  UPGRADE_STEP_ORDER,
  type MigrationDocument,
  type MigrationItem,
  type StepDocument,
  type UpgradeStep,
  type UpgradeStepId,
} from "../../engine/migration/upgrade-migration.js";
import { UPGRADE_STEPS } from "./upgrade-steps.js";
import { hasHelpFlag, writeCommandUsage } from "../usage/usage.js";

/** Where `rerail migrate` runs, what it writes to, and how it asks. */
export interface MigratePlace {
  readonly cwd: string;
  readonly out: { write(text: string): unknown };
  readonly env: NodeJS.ProcessEnv;
  /** Asks the person a yes-or-no question at a terminal; undefined where no one can answer. */
  readonly ask?: ((question: string) => Promise<string>) | undefined;
  /** The steps; `UPGRADE_STEPS` unless a test passes its own. */
  readonly steps?: readonly UpgradeStep[];
  /** Filesystem-only pending probe, and the existing pack updater, called only after permission to apply. */
  readonly installedPacks?: { readonly pending: boolean; readonly apply: () => Promise<number> };
}

interface MigrationReport extends MigrationDocument {
  readonly installedPacks?: { readonly pending: boolean; readonly applied: boolean; readonly failed: boolean };
}

const MIGRATE_USAGE = [
  "Usage: rerail migrate [--apply | --dry-run | --check] [--repository-files] [--json] [--repo <dir>] [--only <step>[,<step>]] [--choose <question>=<answer>] [--all-repositories]",
  "",
  "Shows the migrations this computer's Rerail and the repository need after an update; --apply applies this computer's.",
  "--repository-files also applies the repository's, which write files the team commits: run it once everyone who scans",
  "the repository runs this Rerail. --dry-run shows the plan only; --check exits 1 when a migration --apply would run is",
  `pending. Steps, in order: ${UPGRADE_STEP_ORDER.join(", ")}.`,
].join("\n");

/** The `--choose <question>=<answer>` pairs of `args`, and the arguments left. */
function takeAnswers(args: readonly string[]): { answers: Map<string, string>; rest: string[] } {
  const answers = new Map<string, string>();
  const rest: string[] = [];
  for (let index = 0; index < args.length; index += 1) {
    if (args[index] !== "--choose") {
      rest.push(args[index]!);
      continue;
    }
    const pair = args[index + 1] ?? "";
    const equals = pair.indexOf("=");
    if (equals <= 0) throw new Error(`--choose takes <question>=<answer>, not "${pair}".\n\n${MIGRATE_USAGE}`);
    answers.set(pair.slice(0, equals), pair.slice(equals + 1));
    index += 1;
  }
  return { answers, rest };
}

/** One item in a line: what happens to it, and where, and why. */
function itemLine(item: MigrationItem): string {
  const where = item.to === undefined ? item.from ?? "" : `${item.from ?? ""} -> ${item.to}`;
  const why = [item.reason, item.fix].filter(part => part !== undefined).join(" ");
  return `  ${item.outcome.padEnd(7)} ${item.kind} ${item.id}${where === "" ? "" : ` (${where})`}${why === "" ? "" : `: ${why}`}`;
}

/**
 * What `step` will do or did, for a person. Its waiting for `--repository-files` is said once for every step, by
 * {@link report}.
 */
function stepLines(step: StepDocument, document: MigrationDocument): string[] {
  const root = document.repository ?? undefined;
  const shown = (path: string): string => root === undefined ? path : relative(root, path).split("\\").join("/") || path;
  const forTeam = step.scope === "repository" && !document.repositoryFiles;
  const state = step.stopped !== null ? "failed"
    : step.applied ? step.converged ? "done" : "not finished"
    : step.deferred !== undefined ? "validation deferred"
    : !step.pending ? "nothing to do" : forTeam ? "for the team, later" : step.waiting !== null ? "waiting" : "pending";
  const lines = [`${step.title}: ${state}`, ...step.lines.map(line => `  ${line}`)];
  if (step.deferred !== undefined) lines.push(`  ${step.deferred}`);
  if (step.stopped !== null) lines.push(`  ${step.stopped}`);
  if (step.waiting !== null && !forTeam) lines.push(`  ${step.waiting}`);
  for (const question of step.questions) lines.push(`  Question ${question.id}: ${question.prompt} (${question.choices.join(", ")})`);
  if (!step.applied) for (const file of step.files) lines.push(`  ${file.action === "write" ? "writes " : "removes"} ${shown(file.path)}`);
  lines.push(...step.items.map(itemLine));
  lines.push(...step.result.map(line => `  ${line}`));
  if (step.applied && step.converged === false) lines.push("  This step left changes pending after it ran: please report this as a Rerail bug, with rerail migrate --json.");
  if (!step.applied) for (const file of step.files) if (file.diff !== "") lines.push(...file.diff.trimEnd().split("\n"));
  return lines;
}

/** `document` for a person: each step with something to say, then what to do next. */
function report(document: MigrationReport, check: boolean): string[] {
  const root = document.repository ?? undefined;
  const steps = document.steps.filter(step => step.pending || step.applied || step.stopped !== null || step.items.length > 0 || step.questions.length > 0 || step.lines.length > 0);
  const packs = document.installedPacks;
  const lines = [
    ...(packs?.failed === true ? ["Installed rule packs: refresh failed. Run rerail migrate --apply again when npm is reachable; the refresh remains pending."]
      : packs?.applied === true ? ["Installed rule packs: refreshed for this Rerail."]
      : packs?.pending === true ? ["Installed rule packs: a refresh for this Rerail is pending on this computer; --apply runs it."]
      : []),
    ...steps.flatMap(step => stepLines(step, document)),
  ];
  if (lines.length === 0) lines.push(root === undefined ? "No migration is pending for this computer's Rerail." : `No migration is pending for this computer's Rerail or ${root}.`);
  if (document.backup !== null) lines.push(`Copied what changed, as it was, into ${document.backup}.`);
  const waiting = document.steps.find(step => step.scope === "repository" && step.pending && !step.applied && !document.repositoryFiles)?.waiting;
  if (waiting != null) lines.push(waiting);
  if (!document.applied && document.pending && !check) lines.push(`Run rerail migrate --apply${document.repositoryFiles ? " --repository-files" : ""} to apply this.`);
  if (document.refused.length > 0) lines.push(`${document.refused.length === 1 ? "1 item was" : `${document.refused.length} items were`} not migrated; each says why above.`);
  return lines;
}

/**
 * The exit code: 1 when an applicable step refused something, failed or did not finish, or (`--check`) a step
 * `--apply` would run is pending. A step waiting for an answer or for `--repository-files` is no failure.
 */
function exitCode(document: MigrationReport, check: boolean): number {
  const failed = document.installedPacks?.failed === true || document.steps.some(step =>
    step.stopped !== null
    || ((step.scope === "machine" || document.repositoryFiles)
      && (step.converged === false || step.items.some(item => item.outcome === "refuse"))));
  return failed || (check && document.pending) ? 1 : 0;
}

/** `line` without the characters a terminal would act on; a tab, which a diff of a file may hold, stays. */
const printable = (line: string): string => line.split("\t").map(clean).join("\t");

/** `rerail migrate`. */
export async function runMigrateCommand(args: readonly string[], place: MigratePlace): Promise<number> {
  if (hasHelpFlag(args)) return writeCommandUsage("migrate", undefined, place.out);
  const { answers, rest } = takeAnswers(args);
  const { flags, options } = parseArguments(rest, { flags: ["--apply", "--dry-run", "--check", "--json", "--repository-files", "--all-repositories"], options: ["--repo", "--only"] }, argument => `Unknown migrate option: ${argument}\n\n${MIGRATE_USAGE}`);
  const modes = ["--apply", "--dry-run", "--check"].filter(flag => flags.has(flag));
  if (modes.length > 1) throw new Error(`${modes.join(" and ")} cannot be used together.\n\n${MIGRATE_USAGE}`);
  const only = options.get("--only")?.split(",").map(step => step.trim()) as UpgradeStepId[] | undefined;
  const unknown = only?.filter(step => !(UPGRADE_STEP_ORDER as readonly string[]).includes(step)) ?? [];
  if (unknown.length > 0) throw new Error(`Unknown step ${unknown.join(", ")}: the steps are ${UPGRADE_STEP_ORDER.join(", ")}.`);
  const repository = repositoryAt(resolve(place.cwd, options.get("--repo") ?? "."));
  if (options.has("--repo") && repository === undefined) throw new Error(`${options.get("--repo")} is not in a Git repository.`);
  const migration = {
    home: defaultRerailHome(place.env),
    repository,
    env: place.env,
    answers,
    allRepositories: flags.has("--all-repositories"),
    repositoryFiles: flags.has("--repository-files"),
    steps: place.steps ?? UPGRADE_STEPS,
    ...only === undefined ? {} : { only },
  };
  const check = flags.has("--check");
  const installedPacks = only === undefined ? place.installedPacks : undefined;
  let packs: MigrationReport["installedPacks"] = installedPacks === undefined ? undefined : { pending: installedPacks.pending, applied: false, failed: false };
  const withPacks = (document: MigrationDocument): MigrationReport => packs === undefined ? document : { ...document, pending: document.pending || packs.pending, installedPacks: packs };
  const apply = async (): Promise<MigrationDocument> => {
    if (packs?.pending === true) {
      const failed = await installedPacks!.apply() !== 0;
      packs = { pending: failed, applied: !failed, failed };
    }
    return await applyMigration(migration);
  };
  let document = withPacks(flags.has("--apply") ? await apply() : await planMigration(migration));
  const mayAsk = !document.applied && modes.length === 0 && !flags.has("--json") && place.ask !== undefined && agentSession(place.env) === undefined;
  if (mayAsk) {
    const asked = new Set<string>();
    for (const step of document.steps) {
      if (step.scope === "repository" && !document.repositoryFiles) continue;
      for (const question of step.questions) {
        if (answers.has(question.id) || asked.has(question.id)) continue;
        asked.add(question.id);
        const answer = (await place.ask!(printable(`${question.prompt} (${question.choices.join(", ")}; Enter to leave pending) `))).trim();
        if (question.choices.includes(answer)) answers.set(question.id, answer);
      }
    }
    // A choice can change the files in the plan: show that plan before asking permission to write it.
    if (asked.size > 0) document = withPacks(await planMigration(migration));
  }
  if (mayAsk && document.pending) {
    for (const line of report(document, true)) place.out.write(`${printable(line)}\n`);
    const answer = await place.ask!("Apply these changes? [y/N] ");
    if (!/^y(es)?$/iu.test(answer.trim())) {
      place.out.write("Nothing was changed. Run rerail migrate --apply to apply it.\n");
      return exitCode(document, false);
    }
    document = withPacks(await apply());
  }
  if (flags.has("--json")) place.out.write(`${JSON.stringify(document, null, 2)}\n`);
  else for (const line of report(document, check)) place.out.write(`${printable(line)}\n`);
  return exitCode(document, check);
}

/** A yes-or-no question at this process's terminal, or undefined when it has none. */
export function terminalAsk(): ((question: string) => Promise<string>) | undefined {
  if (process.stdin.isTTY !== true || process.stdout.isTTY !== true) return undefined;
  return async question => {
    const terminal = createInterface({ input: process.stdin, output: process.stdout });
    try {
      return await terminal.question(question);
    } finally {
      terminal.close();
    }
  };
}
