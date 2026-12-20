/** Prepare a pack's combined file-local program without opening a checkout or running an edit. */
import { createHash } from "node:crypto";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { removeScratch } from "../../file-replace.js";
import { engineBuild } from "../../catalog/pack-compile-checks.js";
import type { RuleCatalog } from "../../catalog/repository-model.js";
import { rerailRuleDocuments, rerailRuleFiles, type RerailRuleFile } from "../../catalog/rerail-rules/rerail-rule.js";
import { WORKTREE_PACK_ID } from "../../catalog/worktree-pack.js";
import type { RerailRuleEntry } from "../../code-rule/code-rule-dsl-catalog.js";
import { withHomeLock, type LockRequest } from "../../native/file-lock.js";
import { compareDeterministicStrings } from "../../stable-json.js";
import { formatDuration } from "../../storage/duration.js";
import { OPEN_WAIT_MS, preparationBudgets } from "../rr-budgets.js";
import { runChild, type RrChildOutcome } from "../rr-child-process.js";
import { endInstalledImages, hasImage, ImageTooLarge, publishImage, sealImage, splitImage, stageHalf, usedImage } from "./rr-program-image.js";
import { unchangedRules } from "../rr-rule-files.js";
import { rrRunOptions, rrRunPolicies } from "../rr-runner.js";

import { programSamples } from "../rr-rule-scope.js";
import { pinImage } from "./rr-program-pins.js";

type LocalRule = Pick<RerailRuleEntry, "documents" | "config" | "files">;

export interface LocalProgram {
  readonly policies: readonly string[];
  readonly options: Readonly<Record<string, Readonly<Record<string, unknown>>>>;
  readonly files?: readonly RerailRuleFile[] | undefined;
  /** Keep rule boundaries: a rule's documents, options and library inputs must stay together when split. */
  readonly rules?: readonly LocalRule[];
}

/** Order matters to batching. The files include transitive library reads and the directives selecting each grammar. */
export function programKey(program: LocalProgram, engine = program.files && engineBuild()): string | undefined {
  if (engine === undefined || program.files === undefined) return undefined;
  const { RERAIL_BATCH_PACK, RERAIL_RR_LIB, RERAIL_DEVICE } = process.env;
  const files = program.files.map(({ path, sha256 }) => [path, sha256]);
  const boundaries = program.rules?.map(rule => rule.documents.length);
  // Images built with no dialect inputs lack programs that a file of another dialect selects.
  const inputs = ["scoped-dialects", engine, program.policies, files, program.options, RERAIL_BATCH_PACK, RERAIL_RR_LIB, RERAIL_DEVICE, boundaries];
  return createHash("sha256").update(JSON.stringify(inputs)).digest("hex");
}

export function localProgram(rules: readonly LocalRule[]): LocalProgram {
  return { rules, policies: rrRunPolicies(rules), options: rrRunOptions(rules), files: rules.flatMap(rule => rule.files) };
}

type Grouped = { readonly provenance: { readonly source: { readonly kind: string; readonly packId: string | null } } };

function installedPack(rule: Grouped): boolean {
  const { kind, packId } = rule.provenance.source;
  return kind === "pack" && packId !== null && packId !== WORKTREE_PACK_ID;
}

export function wholePackGroup(group: readonly Grouped[]): boolean {
  return group.length > 0 && group.every(installedPack);
}

/** Keep each installed pack's batch stable across file scopes. Other rules run only their matches. */
export function localGroups<Rule extends Grouped>(active: readonly Rule[], matching: readonly Rule[] = active): Rule[][] {
  const packs = Map.groupBy(active.filter(installedPack), rule => rule.provenance.source.packId);
  const chosen = new Set(matching);
  const groups = [...packs.values()].filter(group => group.some(rule => chosen.has(rule)));
  const rest = matching.filter(rule => !installedPack(rule));
  if (rest.length > 0) groups.push(rest);
  return groups;
}

function halves<T>(rules: readonly T[]): T[][] {
  const middle = Math.floor(rules.length / 2);
  return [rules.slice(0, middle), rules.slice(middle)];
}

/** The directory tree records the cuts. Reconstruct each half from trusted rules, never policy paths on disk. */
function parts<T>(home: string, key: string, rules: T[]): { rules: T[]; key: string }[] {
  if (rules.length < 2 || !splitImage(home, key)) return [{ rules, key }];
  return halves(rules).flatMap((half, side) => parts(home, `${key}/${side}`, half));
}

function stored(home: string, key: string, program: LocalProgram): boolean {
  if (hasImage(home, key)) return true;
  return parts(home, key, [...program.rules ?? []]).every(part => hasImage(home, part.key));
}

export function checkGroups(home: string, rules: RerailRuleEntry[]): { rules: RerailRuleEntry[]; key?: string | null }[] {
  if (!wholePackGroup(rules)) return [{ rules }];
  const key = programKey(localProgram(rules));
  return key === undefined ? [{ rules, key: null }] : parts(home, key, rules);
}

/** Recheck all inputs after the last child exits. An update may have changed either half during the build. */
async function build(home: string, key: string, program: LocalProgram, pack: string | undefined): Promise<void> {
  if (stored(home, key, program)) return;
  await stageProgram(home, program, async stage => {
    if (unchangedRules([{ id: key, files: program.files! }]).failures.length !== 0) return;
    await publishImage(home, key, stage, { pack, used: usedPrograms(home) });
  });
}

/** Consume the closed store before the child's scratch directory goes away. */
async function stageProgram(home: string, program: LocalProgram, consume: (stage: string) => Promise<void>): Promise<void> {
  const policies = [...program.policies];
  const samples = programSamples(program.rules ?? []);
  const outcome = await runChild(out => ({ kind: "prepare", policies, options: program.options, samples, out }),
    { cwd: home, budgets: preparationBudgets() }, async (directory, ended) => {
      if (!prepared(ended)) return;
      const stage = join(directory, "image");
      await sealOrSplit(home, stage, program.rules ?? []);
      await consume(stage);
    });
  if (!prepared(outcome)) throw new Error(notPrepared(outcome));
}

async function sealOrSplit(home: string, stage: string, rules: readonly LocalRule[]): Promise<void> {
  try {
    return await sealImage(stage);
  } catch (error) {
    if (!(error instanceof ImageTooLarge) || rules.length < 2) throw error;
  }
  // Free the oversized store first. Each half gets the same limits, one child at a time under the same lock.
  await removeScratch(stage);
  await mkdir(stage, { mode: 0o700 });
  for (const [side, half] of halves(rules).entries()) {
    await stageProgram(home, localProgram(half), part => stageHalf(stage, side, part));
  }
}

function prepared(outcome: RrChildOutcome): boolean {
  return outcome.status === "completed" && outcome.value === true;
}

/** Why the engine's child left no program to store. */
function notPrepared(outcome: RrChildOutcome): string {
  if (outcome.status === "failed") return outcome.message;
  if (outcome.status === "killed") return `the engine was stopped (${outcome.reason})`;
  return "the engine did not prepare it";
}

/** Opening registers the work before yielding. An edit can join its own build without occupying a worker. */
// not checkout-keyed: Rerail homes, then program keys; each build's own `finally` ends its entry.
const preparing = new Map<string, Map<string, Promise<boolean>>>();

export function pendingPreparation(home: string, program: LocalProgram): Promise<boolean> | undefined {
  const builds = preparing.get(home);
  if (!builds) return undefined;
  const key = programKey(program);
  return key === undefined ? undefined : builds.get(key);
}

// not checkout-keyed: Rerail homes, then the program keys this process's open sessions use, each with its count of uses;
// the release `useProgram` returns ends a use, and a checkout's next warm-up or close calls it.
const used = new Map<string, Map<string, number>>();

export function usedPrograms(home: string): ReadonlySet<string> {
  return new Set(used.get(home)?.keys());
}

/** Keep `program`'s image while a session uses it: no other session's publish removes it. Returns the release. */
export function useProgram(home: string, program: LocalProgram): () => void {
  const key = programKey(program);
  if (key === undefined) return () => undefined;
  const release = pinImage(home, key);
  const uses = used.get(home) ?? new Map<string, number>();
  used.set(home, uses.set(key, (uses.get(key) ?? 0) + 1));
  return () => {
    release();
    const left = uses.get(key)! - 1;
    if (left > 0) uses.set(key, left);
    else uses.delete(key);
    if (uses.size === 0) used.delete(home);
  };
}

/**
 * A command's preparation (installation, `rerail packs update`, set-up), as against a session opening's: it waits for
 * the home's preparation lock (`preparationWaitMs`) and says what it still left unprepared. `pack`: the pack an
 * installation prepares; set-up's program, like a session's, has none.
 */
export interface CommandPreparation {
  readonly pack?: string | undefined;
}

/**
 * How long a command waits for another process's preparation to let go of the home's lock: that preparation's own
 * deadline (`preparationBudgets`). An opening waits only up to its own budget.
 */
export function preparationWaitMs(): number {
  return preparationBudgets().deadlineMs;
}

/** `command`: a command's preparation; a session's opening gives none. */
export async function prepareLocalProgram(home: string, program: LocalProgram, command?: CommandPreparation): Promise<boolean> {
  if (program.policies.length === 0) return false;
  const key = programKey(program);
  if (key === undefined) return false;
  const known = knownOutcome(home, key, program);
  if (known !== undefined) return known;
  const builds = preparing.get(home) ?? new Map<string, Promise<boolean>>();
  const existing = builds.get(key);
  if (existing) return existing;
  // Only one child in this process spends the preparation budget for a home at a time.
  const result = Promise.all(builds.values()).then(() => publish(home, key, program, command)).finally(() => {
    builds.delete(key);
    if (builds.size === 0) preparing.delete(home);
  });
  builds.set(key, result);
  preparing.set(home, builds);
  return result;
}

/** Another process holds the home's preparation lock: no failure of this program. */
class PreparingElsewhere extends Error {}

// not checkout-keyed: suppress consecutive failures of the same selection per home. A different selection ends it,
// so reverting a rule change can retry a previously refused program.
const failures = new Map<string, string>();

function knownOutcome(home: string, key: string, program: LocalProgram): boolean | undefined {
  if (stored(home, key, program)) {
    failures.delete(home);
    usedImage(home, key);
    return true;
  }
  if (failures.get(home) === key) return false;
  failures.delete(home);
  return undefined;
}

/** If another process publishes while we wait, `build` sees the completed program under the same lock. */
function programsLock(command: CommandPreparation | undefined): LockRequest {
  const busy = (): Error => new PreparingElsewhere("Another pack is being prepared");
  return { name: "rr-programs", waitMs: command === undefined ? OPEN_WAIT_MS : preparationWaitMs(), busy };
}

/** A read-only home, a full disk or a failed preparation cannot invalidate a checked installation. */
async function publish(home: string, key: string, program: LocalProgram, command: CommandPreparation | undefined): Promise<boolean> {
  try {
    await withHomeLock(home, programsLock(command), () => build(home, key, program, command?.pack));
    return stored(home, key, program);
  } catch (error) {
    // A busy opening can still use an image published as the wait ends.
    if (stored(home, key, program)) return true;
    if (!(error instanceof PreparingElsewhere)) failedOnce(home, key, program, error);
    else if (command !== undefined) leftUnprepared(home, command);
    return false;
  }
}

/** A command that still found another process preparing past its wait says what it left to the next opening. */
function leftUnprepared(home: string, command: CommandPreparation): void {
  const rules = command.pack === undefined ? "this repository's pack rules are" : `the ${command.pack} pack's rules are`;
  process.stderr.write(`rerail: ${rules} not prepared: another Rerail process was preparing rules in ${join(home, "rr-programs")} `
    + `for all of ${preparationWaitMs() / 60_000} minutes. The next session that opens prepares them.\n`);
}

/**
 * Under the lock a preparation holds; another process's preparation, or a failure here, leaves them to the next call.
 * While the daemon still reads a pack's rule files, that pack is installed but not in `catalog` yet: no image goes.
 */
async function endRemovedPacks(home: string, catalog: RuleCatalog): Promise<void> {
  if (catalog.skipped.some(pack => pack.beingRead === true)) return;
  const kept = new Set(catalog.packs.keys());
  try {
    await withHomeLock(home, programsLock({}), () => endInstalledImages(home, kept));
  } catch (error) {
    if (error instanceof PreparingElsewhere) return;
    const why = error instanceof Error ? error.message : String(error);
    process.stderr.write(`rerail: .rerail: could not remove the prepared programs of removed packs in ${join(home, "rr-programs")}: ${why}.\n`);
  }
}

function failedOnce(home: string, key: string, program: LocalProgram, error: unknown): void {
  failures.set(home, key);
  const why = error instanceof Error ? error.message : String(error);
  process.stderr.write(`rerail: .rerail: could not store the prepared program of ${program.policies.length} pack rules in `
    + `${join(home, "rr-programs")}: ${why}. A worker without a stored program prepares it before timing the file check.\n`);
}

function installedRule(catalog: RuleCatalog, id: string): LocalRule[] {
  const document = catalog.documents.get(id);
  if (document?.kind !== "rerail" || document.rule.toolCalls) return [];
  const documents = rerailRuleDocuments(document.rule);
  if (!documents.every(part => part.fileLocal)) return [];
  return [{ documents, config: null, files: rerailRuleFiles(document.rule) }];
}

/** Include the wait for another process's preparation. Command results, including JSON, stay on stdout. */
export async function preparingRules(
  subject: string, prepare: () => Promise<void>, stderr: { write(text: string): unknown } = process.stderr,
): Promise<void> {
  const start = performance.now();
  stderr.write(`Preparing ${subject}…\n`);
  try {
    await prepare();
  } finally {
    stderr.write(`Pack rule preparation took ${formatDuration(performance.now() - start)}.\n`);
  }
}

/** Match the catalog's deterministic order, not the pack manifest's display order. */
export async function prepareInstalledPacks(home: string, catalog: RuleCatalog, installed: readonly { id: string }[]): Promise<void> {
  const packs = installed.flatMap(({ id }) => {
    const pack = catalog.packs.get(id);
    if (!pack) return [];
    const ids = pack.rules.filter(rule => rule.on && !catalog.notRun.has(rule.id)).map(rule => rule.id);
    const rules = ids.sort(compareDeterministicStrings).flatMap(rule => installedRule(catalog, rule));
    return rules.length === 0 ? [] : [{ id, rules }];
  });
  if (packs.length === 0) return endRemovedPacks(home, catalog);
  const subject = packs.length === 1 ? `the ${packs[0]!.id} pack's rules` : `rules for packs ${packs.map(pack => pack.id).join(", ")}`;
  await preparingRules(subject, async () => {
    // Even removing obsolete images can wait for the preparation lock.
    await endRemovedPacks(home, catalog);
    for (const { id, rules } of packs) await prepareLocalProgram(home, localProgram(rules), { pack: id });
  });
}
