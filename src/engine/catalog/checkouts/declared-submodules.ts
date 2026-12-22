/**
 * The submodules a checkout declares: each path its `.gitmodules` names that its index holds as a gitlink, as Git reads
 * them. Every lookup of a file in a checkout nested in another asks it, and so does every walk of a checkout; Git's
 * answer is kept per checkout while what Git read for it reads the same: where Git places the checkout
 * ({@link PlacementInputs.stamp}), the `.gitmodules` text, and the index file, which Git replaces whole at every write,
 * so a new file stands under its name. A checkout with no `.gitmodules` declares none, and Git is not started to say so.
 * Where Git ran past its time limit for that read, the checkout is kept as Git gave no answer ({@link PastLimit}): each
 * call after it answers at once, with no Git on its thread, and Git is asked again off it until Git answers.
 */
import { existsSync, lstatSync } from "node:fs";
import { join } from "node:path";
import { checkoutRecords } from "./checkout-removal.js";
import { fileText, placementInputs, type PlacementInputs } from "./git-placement.js";
import { GitReads, runGit, runGitAsync, type GitReadOptions, type GitResult } from "../../git.js";

/** Git's answer for a checkout: its declared submodule paths, relative to its top level, and the facts it rested on. */
interface Answered {
  readonly facts: string;
  readonly paths: readonly string[];
  /** The real path of the checkout's common Git folder, by which the answer leaves once the checkout is gone. */
  readonly common: string;
}

/**
 * A checkout whose read Git ran past its time limit for, whatever its facts read since: each call answers that it
 * declares none, as for a read Git gave no answer to, and asks Git again off the thread when no ask is in flight
 * ({@link askedAgain}). Git's answer replaces it; a Git that runs past its limit again leaves it, and so does a learning
 * stopped or failed meanwhile ({@link keepLearnt}).
 */
interface PastLimit {
  readonly common: string;
  /** The ask off the thread in flight, settling once its Git has exited; undefined while none runs. */
  asking: Promise<void> | undefined;
}

/**
 * Each checkout's kept answer, by its top level, which leaves with the checkout once it is gone
 * ({@link forgetGoneSubmodules}).
 */
const kept = new Map<string, Answered | PastLimit>();
checkoutRecords(kept);

/** The owner of the asks off the thread: {@link stopAskingSubmodules} stops it and puts a new one in its place. */
let asks = new GitReads();

/** What Git's answer for a checkout rests on, and the real path of the checkout's common Git folder. */
interface Facts {
  readonly text: string;
  readonly common: string;
}

/** Drops the answer kept for each checkout of the repository whose common Git folder is `common` once it is gone. */
export function forgetGoneSubmodules(common: string): void {
  for (const [root, answer] of kept) if (answer.common === common && !existsSync(root)) kept.delete(root);
}

/** How many checkouts' submodules are kept: for tests, which count what a removed worktree leaves behind. */
export function keptSubmoduleCount(): number {
  return kept.size;
}

/**
 * The paths, relative to `root` (a checkout's top level), of the submodules it declares: kept while its facts read the
 * same, else asked of Git. Empty when Git cannot answer, and at once while Git's last answer ran past its time limit.
 */
export function declaredSubmodulePaths(root: string): readonly string[] {
  return declaredSubmoduleAnswer(root) ?? [];
}

/** A caller that keeps the result must distinguish an empty list from a failed or pending read. */
export function declaredSubmoduleAnswer(root: string): readonly string[] | undefined {
  const facts = submoduleFacts(root);
  if (facts === NONE) return [];
  const known = keptPaths(root, facts);
  if (known !== undefined) return known.paths;
  const answers: GitResult[] = [];
  for (let step = submoduleStep(answers); "ask" in step; step = submoduleStep(answers)) answers.push(runGit(root, step.ask, { question: "read-submodules" }));
  const paths = keep(root, facts, answers);
  // Git refuses a conflicted .gitmodules with 128. The owner's stamp expires when the file changes.
  return answers[0]?.status === 128 || answers.every(answeredToItsEnd) ? paths : undefined;
}

/**
 * {@link declaredSubmodulePaths} of `root` learnt without blocking the caller's thread: Git asked as processes no thread
 * waits on, unless a kept answer stands, and kept for the calls after it.
 * The paths learnt, or none where Git's answer is left to the calls after it.
 */
export async function learnDeclaredSubmodules(root: string, options: GitReadOptions = {}): Promise<readonly string[]> {
  const facts = submoduleFacts(root);
  if (facts === undefined || facts === NONE) return [];
  const known = keptPaths(root, facts);
  if (known !== undefined) return known.paths ?? [];
  const before = kept.get(root);
  return keepLearnt(root, facts, before, await askedWithoutBlocking(root, options));
}

/**
 * What a learning's `answers` give, kept as any answer is ({@link keep}) where Git answered each question to its end, or
 * where what is kept for the checkout is still `before`, what was kept as the learning began. Else what a call kept or
 * dropped for it meanwhile stands, and a learning stopped, failed or past its limit gives none: a checkout a listing
 * kept past its time limit leaves only by Git's answer or by the end of its own ask again ({@link askedAgain}).
 */
function keepLearnt(root: string, facts: Facts, before: Answered | PastLimit | undefined, answers: readonly GitResult[]): readonly string[] {
  if (kept.get(root) !== before && !answers.every(answeredToItsEnd)) return [];
  return keep(root, facts, answers);
}

/** A pending read has no paths yet. Only a cache miss calls for another Git on the caller's thread. */
const PENDING = { paths: undefined };

function keptPaths(root: string, facts: Facts | undefined): Answered | typeof PENDING | undefined {
  const known = kept.get(root);
  if (known === undefined) return undefined;
  if (pastLimit(known)) {
    known.asking ??= askedAgain(root, known, facts);
    return PENDING;
  }
  return known.facts === facts?.text ? known : undefined;
}

function pastLimit(known: Answered | PastLimit): known is PastLimit {
  return "asking" in known;
}

/**
 * Asks Git off the thread for the submodules `root` declares, for the checkout `known` keeps past its time limit, and
 * keeps the answer as any answer is kept ({@link keep}): Git's paths under `facts`; `known` as it is where Git ran past
 * its limit again; nothing where Git could not start or failed, which leaves the checkout to the next call's Git as
 * before. A stopped ask ({@link stopAskingSubmodules}) keeps nothing, and leaves `known` as it is. No ask follows it.
 */
async function askedAgain(root: string, known: PastLimit, facts: Facts | undefined): Promise<void> {
  const owner = asks;
  const answers = await owner.run(async signal => await askedWithoutBlocking(root, { signal })).catch(() => [NOT_STARTED]);
  known.asking = undefined;
  if (!owner.stopped && kept.get(root) === known) keep(root, facts, answers);
}

/** A read that threw before Git answered, as `runGitAsync` does when no Git is found: Git gave no answer, and not past its limit. */
const NOT_STARTED: GitResult = { status: null, stdout: "", stderr: "" };

/** Git's answer to each question on the way to `root`'s declared submodules, asked as processes no thread waits on. */
async function askedWithoutBlocking(root: string, options: GitReadOptions): Promise<GitResult[]> {
  const answers: GitResult[] = [];
  for (let step = submoduleStep(answers); "ask" in step; step = submoduleStep(answers)) answers.push(await runGitAsync(root, step.ask, { ...options, question: "read-submodules" }));
  return answers;
}

/**
 * Ends every ask off the thread ({@link askedAgain}), settling once each Git it started has exited: a daemon's close
 * waits for it. What each checkout keeps stays as it is; a call after it asks under a new owner, as in a later daemon
 * of the same process.
 */
export async function stopAskingSubmodules(): Promise<void> {
  const stopping = asks;
  asks = new GitReads();
  await stopping.stop();
}

/** Settles once the ask off the thread for `root`'s submodules has ended; at once where none runs. */
export async function submodulesAskedAgain(root: string): Promise<void> {
  const known = kept.get(root);
  if (known !== undefined && pastLimit(known)) await known.asking;
}

const NONE = "none";

/**
 * What Git's answer for `root` rests on, read now: {@link NONE} when it holds no `.gitmodules`; undefined when a fact
 * cannot be read, or Git may read another index (`GIT_INDEX_FILE`) or place the folder otherwise ({@link placementInputs}),
 * or reads the index of a folder another account owns only while a `safe.directory` entry, in a file not read here,
 * trusts it.
 */
function submoduleFacts(root: string): Facts | typeof NONE | undefined {
  const modules = fileText(join(root, ".gitmodules"));
  if (modules === "none") return NONE;
  const inputs = process.env["GIT_INDEX_FILE"] === undefined ? placementInputs(root) : undefined;
  return modules === undefined || inputs?.owned !== true ? undefined : factsOf(inputs, modules.text);
}

/**
 * The facts: the placement, the index, and the Git folder itself, whose entries a split index's shared index is one of
 * (`sharedindex.<id>`, written under a new name each time and removed or moved as an entry), as the owners' stamp of a
 * submodule answer reads it (`submoduleStamp`); and `.gitmodules`' text.
 */
function factsOf(inputs: PlacementInputs, modules: string): Facts | undefined {
  const index = fileIdentity(join(inputs.gitFolder, "index"));
  const folder = fileIdentity(inputs.gitFolder);
  if (index === undefined || folder === undefined) return undefined;
  return { text: [inputs.stamp, index, folder, modules].join("\0"), common: inputs.realCommon };
}

/** A file's identity as a fact (device, file id, size and change time), "none" when nothing is there; undefined when unreadable. */
function fileIdentity(path: string): string | undefined {
  try {
    const stats = lstatSync(path, { bigint: true, throwIfNoEntry: false });
    return stats === undefined ? NONE : `${stats.dev}:${stats.ino}:${stats.size}:${stats.mtimeNs}:${stats.ctimeNs}`;
  } catch {
    return undefined;
  }
}

const CONFIG_ARGS: readonly string[] = ["config", "--file", ".gitmodules", "--null", "--get-regexp", String.raw`^submodule\..*\.path$`];

/** The next Git question on the way to a checkout's declared submodules, given the answers so far, or the paths they give. */
type SubmoduleStep = { readonly ask: readonly string[] } | { readonly paths: readonly string[] };

/**
 * Each `.gitmodules` path (`git config` exits 1 when it names none), then which of them the index holds as a gitlink.
 * A Git that failed gives none, as before.
 */
function submoduleStep(answers: readonly GitResult[]): SubmoduleStep {
  const [configured, index] = answers;
  if (configured === undefined) return { ask: CONFIG_ARGS };
  const paths = configured.status === 0 ? configured.stdout.split("\0").filter(Boolean).map(entry => entry.slice(entry.indexOf("\n") + 1)) : [];
  if (paths.length === 0) return { paths: [] };
  if (index === undefined) return { ask: ["--literal-pathspecs", "ls-files", "--stage", "-z", "--", ...paths] };
  return { paths: index.status === 0 ? gitlinks(index.stdout, paths) : [] };
}

/**
 * The gitlinks `ls-files` gave at one of `paths` itself. A path is a pathspec to Git, which lists every entry below it
 * too: a `.gitmodules` path `vendor` lists the gitlink `vendor/sub`, which that path does not declare.
 */
function gitlinks(stdout: string, paths: readonly string[]): string[] {
  const configured = new Set(paths.map(path => path.replace(/\/+$/u, "")));
  return stdout
    .split("\0")
    .filter(entry => entry.startsWith("160000 "))
    .map(entry => entry.slice(entry.indexOf("\t") + 1))
    .filter(path => configured.has(path));
}

/** The paths `answers` give, and what is kept for `root` after them ({@link keptAfter}). */
function keep(root: string, facts: Facts | undefined, answers: readonly GitResult[]): readonly string[] {
  const step = submoduleStep(answers);
  const paths = "paths" in step ? step.paths : [];
  const next = keptAfter(facts, paths, answers, kept.get(root));
  if (next === undefined) kept.delete(root);
  else kept.set(root, next);
  return paths;
}

/**
 * What a checkout keeps after Git's `answers`: past its time limit when a Git ran past it ({@link pastLimitAfter});
 * its `paths` under `facts` when Git answered each question to its end; else nothing, as where a Git could not start or
 * failed otherwise, or no fact could be read, so the next call asks Git as before.
 */
function keptAfter(facts: Facts | undefined, paths: readonly string[], answers: readonly GitResult[], known: Answered | PastLimit | undefined): Answered | PastLimit | undefined {
  if (answers.some(ranPastLimit)) return pastLimitAfter(facts, known);
  if (facts === undefined || !answers.every(answeredToItsEnd)) return undefined;
  return { facts: facts.text, paths, common: facts.common };
}

/**
 * The checkout past its time limit after a Git ran past it: `known` where it is kept so already, whatever its facts
 * read now, else kept so from now where its facts were read, which name the folder it leaves with.
 */
function pastLimitAfter(facts: Facts | undefined, known: Answered | PastLimit | undefined): PastLimit | undefined {
  if (known !== undefined && pastLimit(known)) return known;
  return facts === undefined ? undefined : { common: facts.common, asking: undefined };
}

/** Whether Git answered: `git config --get-regexp` exits 1 when nothing matches, and that is an answer too. */
function answeredToItsEnd(answer: GitResult, index: number): boolean {
  return answer.status === 0 || (index === 0 && answer.status === 1);
}

/** Whether Git ran past its time limit, which {@link runGit} and {@link runGitAsync} give as `spawnSync` does: `ETIMEDOUT`. */
function ranPastLimit(answer: GitResult): boolean {
  return (answer.error as NodeJS.ErrnoException | undefined)?.code === "ETIMEDOUT";
}
