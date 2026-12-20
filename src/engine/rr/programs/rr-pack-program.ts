/** Prepare a pack's combined file-local program without opening a checkout or running an edit. */
import { createHash } from "node:crypto";
import { join } from "node:path";
import { engineBuild } from "../../catalog/pack-compile-checks.js";
import type { RuleCatalog } from "../../catalog/repository-model.js";
import { rerailRuleDocuments, rerailRuleFiles, type RerailRuleFile } from "../../catalog/rerail-rules/rerail-rule.js";
import { WORKTREE_PACK_ID } from "../../catalog/worktree-pack.js";
import type { RerailRuleEntry } from "../../code-rule/code-rule-dsl-catalog.js";
import { withHomeLock, type LockRequest } from "../../native/file-lock.js";
import { compareDeterministicStrings } from "../../stable-json.js";
import { formatDuration } from "../../storage/duration.js";
import { preparationBudgets } from "../rr-budgets.js";
import { runChild, type RrChildOutcome } from "../rr-child-process.js";
import { endInstalledImages, hasImage, publishImage, usedImage } from "./rr-program-image.js";
import { unchangedRules } from "../rr-rule-files.js";
import { rrRunOptions, rrRunPolicies } from "../rr-runner.js";

// Reserve disk and a preparer for large groups, counted in rules on. A smaller group compiles in its worker sooner than
// a stored program serves it: the javascript, typescript, react and node packs at their defaults, 102 rules on, gave a
// first .ts check of 7.4 s compiled in the worker and of 10.2 s or more read from a stored program of all four.
const LARGE_GROUP = 128;
type LocalRule = Pick<RerailRuleEntry, "documents" | "config" | "files">;

export interface LocalProgram {
  readonly policies: readonly string[];
  readonly options: Readonly<Record<string, Readonly<Record<string, unknown>>>>;
  readonly files?: readonly RerailRuleFile[] | undefined;
}

/** Order matters to batching. The files include transitive library reads and the directives selecting each grammar. */
export function programKey(program: LocalProgram, engine = program.files && engineBuild()): string | undefined {
  if (engine === undefined || program.files === undefined) return undefined;
  const { RERAIL_BATCH_PACK, RERAIL_RR_LIB, RERAIL_DEVICE } = process.env;
  const files = program.files.map(({ path, sha256 }) => [path, sha256]);
  const inputs = [engine, program.policies, files, program.options, RERAIL_BATCH_PACK, RERAIL_RR_LIB, RERAIL_DEVICE];
  return createHash("sha256").update(JSON.stringify(inputs)).digest("hex");
}

/** Only a published image calls for a worker with a different store. */
export function publishedKey(home: string, program: LocalProgram): string | undefined {
  if (program.policies.length < LARGE_GROUP) return undefined;
  const key = programKey(program);
  return key !== undefined && hasImage(home, key) ? key : undefined;
}

export function localProgram(rules: readonly LocalRule[]): LocalProgram {
  return { policies: rrRunPolicies(rules), options: rrRunOptions(rules), files: rules.flatMap(rule => rule.files) };
}

type Grouped = { readonly provenance: { readonly source: { readonly packId: string | null } } };

function installedPack(rule: Grouped): boolean {
  const { packId } = rule.provenance.source;
  return packId !== null && packId !== WORKTREE_PACK_ID;
}

/** Only groups an edit runs whole merit a stored program. The rest can reach 128 documents but run just their matches. */
export function wholePackGroup(group: readonly Pick<RerailRuleEntry, "provenance">[]): boolean {
  return group.length >= LARGE_GROUP && group.every(rule => rule.provenance.source.kind === "pack" && installedPack(rule));
}

/**
 * Keep the native batch stable across file scopes: each large pack is one group, which installation prepares, and the
 * smaller packs together are one more once their rules on reach the same count, which `prepareCheckoutPrograms`
 * prepares where a command or the dashboard changes a repository's rules, and a session's opening otherwise. Packs
 * under it, the checkout's own rules and individual rules still run only their matches.
 */
export function localGroups<Rule extends Grouped>(active: readonly Rule[], matching: readonly Rule[] = active): Rule[][] {
  const packed = active.filter(installedPack);
  const packs = [...Map.groupBy(packed, rule => rule.provenance.source.packId).values()];
  const small = packs.filter(rules => rules.length < LARGE_GROUP).flat();
  const whole = [...packs.filter(rules => rules.length >= LARGE_GROUP), ...(small.length >= LARGE_GROUP ? [small] : [])];
  const chosen = new Set(matching);
  const groups = whole.filter(group => group.some(rule => chosen.has(rule)));
  const grouped = new Set(whole.flat());
  const rest = matching.filter(rule => !grouped.has(rule));
  if (rest.length > 0) groups.push(rest);
  return groups;
}

/** Recheck the inputs after the child exits. A pack update may have run while the program was being built. */
async function build(home: string, key: string, program: LocalProgram, pack: string | undefined): Promise<void> {
  if (hasImage(home, key)) return;
  const policies = [...program.policies];
  // The preparer writes only its private image, even when checkout runs keep their store.
  const outcome = await runChild(out => ({ kind: "prepare", policies, options: program.options, out }),
    { cwd: home, budgets: preparationBudgets() }, async (directory, ended) => {
      if (!prepared(ended)) return;
      if (unchangedRules([{ id: key, files: program.files! }]).failures.length !== 0) return;
      await publishImage(home, key, join(directory, "image"), { pack, used: usedPrograms(home) });
    });
  if (!prepared(outcome)) throw new Error(notPrepared(outcome));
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
  if (!builds || program.policies.length < LARGE_GROUP) return undefined;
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
  const key = program.policies.length < LARGE_GROUP ? undefined : programKey(program);
  if (key === undefined) return () => undefined;
  const uses = used.get(home) ?? new Map<string, number>();
  used.set(home, uses.set(key, (uses.get(key) ?? 0) + 1));
  return () => {
    const left = uses.get(key)! - 1;
    if (left > 0) uses.set(key, left);
    else uses.delete(key);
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
 * deadline (`preparationBudgets`), past which the engine stops it and its holder lets go. A session's opening tries
 * once: its edits never wait on another process, and the next opening tries again.
 */
export function preparationWaitMs(): number {
  return preparationBudgets().deadlineMs;
}

/** `command`: a command's preparation; a session's opening gives none. */
export async function prepareLocalProgram(home: string, program: LocalProgram, command?: CommandPreparation): Promise<boolean> {
  if (program.policies.length < LARGE_GROUP) return false;
  const key = programKey(program);
  if (key === undefined) return false;
  const known = knownOutcome(home, key);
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

// not checkout-keyed: Rerail homes, then program keys; a key names the engine and every rule file, so a change of either
// is another key, prepared again, and the old key is not asked for again in this process.
const failures = new Map<string, Set<string>>();

/**
 * Stored (and marked used now: `usedImage`), failed in this process, or neither. A failure is not tried again on an
 * opening's or an edit's path.
 */
function knownOutcome(home: string, key: string): boolean | undefined {
  if (usedImage(home, key)) return true;
  return failures.get(home)?.has(key) === true ? false : undefined;
}

/** The home's preparation lock: a command waits for it, a session's opening tries it once. */
function programsLock(command: CommandPreparation | undefined): LockRequest {
  const busy = (): Error => new PreparingElsewhere("Another pack is being prepared");
  return { name: "rr-programs", waitMs: command === undefined ? 0 : preparationWaitMs(), busy };
}

/** A read-only home, a full disk or a failed preparation cannot invalidate a checked installation. */
async function publish(home: string, key: string, program: LocalProgram, command: CommandPreparation | undefined): Promise<boolean> {
  try {
    await withHomeLock(home, programsLock(command), () => build(home, key, program, command?.pack));
    return hasImage(home, key);
  } catch (error) {
    // The next opening finds the other process's image, or prepares then.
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
  failures.set(home, (failures.get(home) ?? new Set<string>()).add(key));
  const why = error instanceof Error ? error.message : String(error);
  process.stderr.write(`rerail: .rerail: could not store the prepared program of ${program.policies.length} pack rules in `
    + `${join(home, "rr-programs")}: ${why}. Until the rules change or Rerail restarts, each check of them prepares it in its own worker.\n`);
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
    // Count rules on at the pack's defaults, as a repository's catalog does, not those it ships off.
    const ids = pack.rules.filter(rule => rule.on && !catalog.notRun.has(rule.id)).map(rule => rule.id);
    return ids.length < LARGE_GROUP ? [] : [{ id, ids }];
  });
  if (packs.length === 0) return endRemovedPacks(home, catalog);
  const subject = packs.length === 1 ? `the ${packs[0]!.id} pack's rules` : `rules for packs ${packs.map(pack => pack.id).join(", ")}`;
  await preparingRules(subject, async () => {
    // Even removing obsolete images can wait for the preparation lock.
    await endRemovedPacks(home, catalog);
    for (const { id, ids } of packs) {
      const rules = ids.sort(compareDeterministicStrings).flatMap(rule => installedRule(catalog, rule));
      await prepareLocalProgram(home, localProgram(rules), { pack: id });
    }
  });
}
