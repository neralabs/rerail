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
  /** Who asks for this selection (`groupName`): a refusal is kept per group, and the group is no part of the key. */
  readonly group?: string | undefined;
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

export function localProgram(rules: readonly LocalRule[], group?: string): LocalProgram {
  return { rules, policies: rrRunPolicies(rules), options: rrRunOptions(rules), files: rules.flatMap(rule => rule.files), group };
}

/** One installed pack's defaults (`root` empty), or one checkout's pack or its own rules. */
export function groupName(root: string, pack: string | undefined): string {
  return `${root}\0${pack ?? ""}`;
}

type Grouped = { readonly provenance: { readonly source: { readonly kind: string; readonly packId: string | null } } };

function installedPack(rule: Grouped): boolean {
  const { kind, packId } = rule.provenance.source;
  return kind === "pack" && packId !== null && packId !== WORKTREE_PACK_ID;
}

export function wholePackGroup(group: readonly Grouped[]): boolean {
  return group.length > 0 && group.every(installedPack);
}

/** A file selects whole programs. Checkout and individual rules share one, separate from each installed pack. */
export function localGroups<Rule extends Grouped>(active: readonly Rule[], matching: readonly Rule[] = active): Rule[][] {
  const groups = Map.groupBy(active, rule => installedPack(rule) ? rule.provenance.source.packId : null);
  const chosen = new Set(matching);
  return [...groups.values()].filter(group => group.some(rule => chosen.has(rule)));
}

/** The program a checkout at `root` runs one of its groups (`localGroups`) in, named for its refusals. */
export function groupProgram(root: string, group: readonly (LocalRule & Grouped)[]): LocalProgram {
  return localProgram(group, groupName(root, group.find(installedPack)?.provenance.source.packId ?? undefined));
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

/** A large program, of 128 rules or more. A smaller one its worker compiles itself, as before packs were prepared. */
export function largeProgram(rules: readonly unknown[]): boolean {
  return rules.length >= 128;
}

/** Keep small packs on one worker. For a large cold pack, give each worker at least 64 rules to amortize its start. */
function divideCold(home: string, key: string, rules: RerailRuleEntry[]): boolean {
  return largeProgram(rules) && wholePackGroup(rules) && !hasImage(home, key) && !splitImage(home, key);
}

/** Whether workers hold a part of a program in memory, having checked files with it. */
export type Held = (rules: RerailRuleEntry[]) => boolean;

/** A cold program runs in halves, and so does one whose halves workers hold: they serve it once the whole is stored. */
function divides(home: string, key: string, rules: RerailRuleEntry[], held: Held): boolean {
  return divideCold(home, key, rules) || halves(rules).every(held);
}

/**
 * The parts a check runs `rules`' program in: two halves on two workers where `divides`, else what is stored, the
 * whole or its split parts.
 */
export function checkGroups(home: string, rules: RerailRuleEntry[], canDivide = false, held: Held = () => false): { rules: RerailRuleEntry[]; key: string | null }[] {
  const key = programKey(localProgram(rules));
  if (key === undefined) return [{ rules, key: null }];
  if (canDivide && divides(home, key, rules, held)) {
    return halves(rules).map((half, side) => ({ rules: half, key: `${key}/${side}` }));
  }
  return parts(home, key, rules);
}

/**
 * Recheck all inputs after the last child exits. An update may have changed either half during the build. A build no
 * session waits for by the time its child starts gives way to the sessions (`buildYields`); one a session's opening or
 * edit waits for (`waitedFor`) runs at the daemon's priority.
 */
async function build(home: string, key: string, program: LocalProgram, pack: string | undefined): Promise<void> {
  if (stored(home, key, program)) return;
  await standBack(home, program);
  const line = lineOf(home, key);
  const givesWay = line?.waited !== true;
  if (line !== undefined) line.yields = givesWay;
  await stageProgram(home, program, givesWay, async stage => {
    if (unchangedRules([{ id: key, files: program.files! }]).failures.length !== 0) return;
    await publishImage(home, key, stage, { pack, used: usedPrograms(home) });
  });
}

/** Consume the closed store before the child's scratch directory goes away. */
async function stageProgram(home: string, program: LocalProgram, givesWay: boolean, consume: (stage: string) => Promise<void>): Promise<void> {
  const policies = [...program.policies];
  const samples = programSamples(program.rules ?? []).all;
  const outcome = await runChild(out => ({ kind: "prepare", policies, options: program.options, samples, out }),
    { cwd: home, budgets: preparationBudgets(givesWay) }, async (directory, ended) => {
      if (!prepared(ended)) return;
      const stage = join(directory, "image");
      await sealOrSplit(home, stage, program.rules ?? [], givesWay);
      await consume(stage);
    });
  if (!prepared(outcome)) throw new Error(notPrepared(outcome));
}

async function sealOrSplit(home: string, stage: string, rules: readonly LocalRule[], givesWay: boolean): Promise<void> {
  try {
    return await sealImage(stage);
  } catch (error) {
    if (!(error instanceof ImageTooLarge) || rules.length < 2) throw error;
  }
  // Free the oversized store first. Each half gets the same limits, one child at a time under the same lock.
  await removeScratch(stage);
  await mkdir(stage, { mode: 0o700 });
  for (const [side, half] of halves(rules).entries()) {
    await stageProgram(home, localProgram(half), givesWay, part => stageHalf(stage, side, part));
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

/** A build in a home's line: its answer, whether a session's opening or edit waits for it, and whether its child gives way. */
interface Line {
  answer: Promise<boolean>;
  waited: boolean;
  yields: boolean;
}

/** The one build of each program: the daemon, a session's opening and an edit that ask for it wait for the same one. */
// not checkout-keyed: Rerail homes, then program keys; each build's own `finally` ends its entry.
const preparing = new Map<string, Map<string, Line>>();

function lineOf(home: string, key: string): Line | undefined {
  return preparing.get(home)?.get(key);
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
 * When preparing on a command's behalf, the daemon waits for the home's lock and reports what it left unprepared.
 * Only the default installed program belongs to a pack. A checkout's selection has no pack here.
 */
export interface CommandPreparation {
  readonly pack?: string | undefined;
}

/**
 * How long the daemon waits for another process's preparation to let go of the home's lock: that preparation's own
 * deadline (`preparationBudgets`). An opening waits only up to its own budget.
 */
export function preparationWaitMs(): number {
  return preparationBudgets().deadlineMs;
}

/** `command`: a command's preparation, the daemon's start's included; a session's opening or edit gives none. */
export async function prepareLocalProgram(home: string, program: LocalProgram, command?: CommandPreparation): Promise<boolean> {
  const key = program.policies.length === 0 ? undefined : programKey(program);
  if (key === undefined) return false;
  return knownOutcome(home, key, program) ?? inLine(home, key, program, command);
}

/** The build of `program` in the home's line, joined where it is there, else put at the line's end. */
function inLine(home: string, key: string, program: LocalProgram, command: CommandPreparation | undefined): Promise<boolean> {
  const builds = preparing.get(home) ?? new Map<string, Line>();
  const joined = builds.get(key);
  if (joined) return joined.answer;
  const line: Line = { answer: Promise.resolve(false), waited: false, yields: false };
  // Only one child in this process spends the preparation budget for a home at a time.
  const before = [...builds.values()].map(other => other.answer);
  line.answer = Promise.all(before).then(() => publish(home, key, program, command)).finally(() => {
    builds.delete(key);
    if (builds.size === 0) preparing.delete(home);
  });
  builds.set(key, line);
  preparing.set(home, builds);
  return line.answer;
}

// not checkout-keyed: per Rerail home, one promise that settles once every warm-up this process's sessions began there
// has ended (`holdBuilds`); one entry a home, kept while the process lives.
const warming = new Map<string, Promise<unknown>>();

/**
 * A session's warm-up of its programs (`RerailLocalChecks.warm`): until it ends, failed or not, a small program's build
 * in `home` does not start its child (`standBack`).
 */
export function holdBuilds(home: string, warmUp: Promise<unknown>): void {
  warming.set(home, Promise.allSettled([warming.get(home), warmUp]));
}

/**
 * Before a small program's build starts its child, the warm-ups going on in `home` end, so no worker compiles a program
 * while this child compiles it too. The build holds the home's lock by then and found nothing stored: a program another
 * process published while this build waited for the lock is used at once. No opening or edit waits for such a build
 * (`largeProgram`): its worker compiles the program itself. A large one starts at once, as a session may wait for it.
 */
async function standBack(home: string, program: LocalProgram): Promise<void> {
  if (!largeProgram(program.rules ?? [])) await warming.get(home);
}

/** A session's opening or edit waits for `program`'s build in the line: a child not started yet runs at the daemon's priority. */
export function waitedFor(home: string, program: LocalProgram): void {
  const key = programKey(program);
  const line = key === undefined ? undefined : lineOf(home, key);
  if (line !== undefined) line.waited = true;
}

/**
 * Whether `program`'s build runs now below the daemon's priority: its child started before any session waited for it.
 * Under load such a child gets little of a core, so a session's worker prepares its own copy rather than wait for it.
 */
export function buildYields(home: string, program: LocalProgram): boolean {
  const key = programKey(program);
  return key !== undefined && lineOf(home, key)?.yields === true;
}

/**
 * Whether the build the home's line runs now is of another program than `program`: each build waits for those asked
 * before it, so the line's first is the one that runs. An edit does not wait behind it; its own build stays in line.
 */
export function buildingOther(home: string, program: LocalProgram): boolean {
  const first = preparing.get(home)?.keys().next().value;
  return first !== undefined && first !== programKey(program);
}

/** Another process holds the home's preparation lock: no failure of this program. */
class PreparingElsewhere extends Error {}

// not checkout-keyed: per home, each group's refused selection. That group's next selection ends its refusal, so
// reverting a rule change can retry a previously refused program; another group's selections leave it.
const refusals = new Map<string, Map<string, string>>();

/** Ends the refusals of `home` that `ended` names, by group and refused key. */
function endRefusals(home: string, ended: (group: string, key: string) => boolean): void {
  const groups = refusals.get(home);
  for (const [group, key] of groups ?? []) {
    if (ended(group, key)) groups!.delete(group);
  }
  if (groups?.size === 0) refusals.delete(home);
}

function knownOutcome(home: string, key: string, program: LocalProgram): boolean | undefined {
  if (stored(home, key, program)) {
    endRefusals(home, (_group, refused) => refused === key);
    usedImage(home, key);
    return true;
  }
  if ([...refusals.get(home)?.values() ?? []].includes(key)) return false;
  endRefusals(home, group => group === (program.group ?? key));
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

/** Report what the daemon left to the next opening when another process held the lock. */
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
  refusals.set(home, (refusals.get(home) ?? new Map<string, string>()).set(program.group ?? key, key));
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

/** The daemon log includes time waiting for another process's preparation. */
export async function preparingRules(subject: string, prepare: () => Promise<void>): Promise<void> {
  const start = performance.now();
  process.stderr.write(`Preparing ${subject}…\n`);
  try {
    await prepare();
  } finally {
    process.stderr.write(`Pack rule preparation took ${formatDuration(performance.now() - start)}.\n`);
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
    for (const { id, rules } of packs) await prepareLocalProgram(home, localProgram(rules, groupName("", id)), { pack: id });
  });
}
