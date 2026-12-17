/**
 * Branch-aware visibility of recorded main-checkout rules for a target checkout (#1613).
 *
 * A main checkout's uncommitted `.rerail/rules/` (untracked, gitignored, staged-only) and rules newly committed on
 * main after a linked worktree branched off must spread to that worktree (#1568). However, a committed rule that the
 * target worktree's branch intentionally deleted or renamed (`git rm` + commit, ID rename, or uncommitted deletion in
 * the target checkout) must not be resurrected from main's recorded copy.
 *
 * Truth table for a recorded rule `(fileName, ruleId)` from main checkout `M` evaluated in target checkout `W` (`M !== W`):
 *   - `inM = committedRuleIds(M, headM).has(ruleId)`:
 *     - `false`: uncommitted in `M` -> always spreads (no `W` or `merge-base` check needed).
 *     - `true`:
 *       - `inW = committedRuleIds(W, headW).has(ruleId)` -> when `true` (and `W` is not a sparse checkout), suppress
 *         `M`'s copy (`W`'s own working-tree copy runs if present; uncommitted `git rm`/`rm` stays deleted).
 *       - else `B = mergeBaseOid(W, headM, headW)`:
 *         - if `B` holds `ruleId`: `W`'s branch deleted or renamed `ruleId` since branching off -> suppress.
 *         - if `B` does not hold `ruleId`: newly committed on `M` after `W` branched off -> spreads.
 *       - separate-clone fallback when `commonM !== commonW` and `headM` is absent from `W`'s objects: check whether
 *         `W`'s history previously committed `ruleId` at `.rerail/rules/<fileName>`.
 *
 * Hot-path performance: `readHeadState` reads `<gitFolder>/HEAD`, loose refs, and stat-cached `packed-refs` directly
 * from the filesystem (zero Git subprocesses). Per-commit rule-ID sets, per-commit file rule IDs, per-blob rule IDs,
 * and `merge-base` answers are immutable and cached in bounded LRU maps, so steady-state hook/audit events execute zero
 * Git subprocesses. Partial clones whose historical rule blobs are absent locally fail fast via `GIT_NO_LAZY_FETCH=1`
 * (inherited from `gitEnvironment`) and settle as `permanent-fail-open` without lazy network fetches or retries.
 * `runGit` and `runGitBytes` inherit `GIT_NO_LAZY_FETCH=1` from `gitEnvironment` (`src/engine/git.ts`), so missing
 * blobs in a `--filter=blob:none` partial clone fail fast locally rather than fetching over the network; transient
 * Git failures fail open and are cached in `filteredCheckoutCache` for {@link TRANSIENT_ERROR_BACKOFF_MS} so persistent
 * local errors do not re-spawn Git on every event.
 */
import { lstatSync } from "node:fs";
import { join } from "node:path";
import { filePlacementInputs, fileText } from "../checkouts/git-placement.js";
import { GitUnavailableError, runGit, runGitBytes } from "../../git.js";
import { RERAIL_DOCUMENT_EXTENSION } from "../rerail-rules/rerail-rule.js";
import { fileStamp, MAX_RULE_DOCUMENT_BYTES, ruleIdOfText, WORKTREE_RULES_FOLDER, type RuleFile } from "../worktree-pack.js";

/** Git object id: 40 hex chars (SHA-1) or 64 hex chars (SHA-256). */
const OID_RE = /^[0-9a-f]{40}(?:[0-9a-f]{24})?$/iu;
/** Symbolic ref line in a Git `HEAD` file. */
const SYMREF_RE = /^ref:[\t ]+(refs\/[^\0\r\n]+)$/u;
/** One `git ls-tree -l -z` metadata header before the tab-separated path. */
const LS_TREE_HEADER_RE = /^([0-7]{6}) (blob|tree|commit) ([0-9a-f]{40,64}) +(-|\d+)$/u;

const MAX_PACKED_REFS_CACHE = 64;
const MAX_REFTABLE_HEAD_CACHE = 64;
const MAX_COMMIT_RULES_CACHE = 256;
const MAX_COMMIT_FILE_ID_CACHE = 512;
const MAX_BLOB_ID_CACHE = 512;
const MAX_MERGE_BASE_CACHE = 256;
const MAX_HISTORY_CACHE = 256;
const MAX_CHECKOUT_FILTER_CACHE = 64;
/** Match `entryBudget()` (5,000 entries) so pathological trees stay bounded. */
const MAX_TREE_ENTRIES = 5_000;
/** Upper bound on ancestor commits walked by the separate-clone rename/deletion fallback (`rev-list -n`). */
const MAX_HISTORY_COMMITS = 64;
/** Backoff window for caching indeterminate (transient Git failure) fail-open results in `filteredCheckoutCache`. */
export const TRANSIENT_ERROR_BACKOFF_MS = 30_000;
/** Git `cat-file blob` stderr patterns indicating an object absent from the local store (e.g. partial clone under `GIT_NO_LAZY_FETCH=1`). */
const MISSING_OBJECT_RE = /(?:bad file|not a valid object name|missing (?:blob |tree )?object|bad object|lazy fetching disabled)/iu;

/** Touch `key` in an LRU `Map` (moving it to most-recently-used) and return its value. */
function lruGet<K, V>(map: Map<K, V>, key: K): V | undefined {
  const value = map.get(key);
  if (value !== undefined) {
    map.delete(key);
    map.set(key, value);
  }
  return value;
}

/** Store `key` in a bounded LRU `Map`, evicting the least-recently-used entry past `limit`. */
function lruSet<K, V>(map: Map<K, V>, key: K, value: V, limit: number): void {
  map.delete(key);
  map.set(key, value);
  while (map.size > limit) {
    const oldest = map.keys().next().value;
    if (oldest === undefined) break;
    map.delete(oldest);
  }
}

/** Pure-FS snapshot of a checkout's Git HEAD commit and sparse-checkout status. */
export interface HeadState {
  readonly commonDir: string;
  readonly gitFolder: string;
  /** Current HEAD commit OID (lowercase hex), or null for an unborn branch. */
  readonly oid: string | null;
  /** True when `<gitFolder>/info/sparse-checkout` exists (working tree may omit `.rerail/rules/` without deletion). */
  readonly sparse: boolean;
}

/** Outcome of reading a commit's `.rerail/rules/` IDs: resolved IDs, a permanent fail-open (oversized tree or missing Git), or a transient subprocess error. */
export type CommittedRuleIdsResult =
  | { readonly kind: "ids"; readonly ids: ReadonlySet<string> }
  | { readonly kind: "permanent-fail-open" }
  | { readonly kind: "transient-error" };

type BlobRuleIdResult =
  | { readonly kind: "id"; readonly id: string | null }
  | { readonly kind: "permanent-fail-open" }
  | { readonly kind: "transient-error" };

type MergeBaseResult =
  | { readonly kind: "oid"; readonly oid: string | null }
  | { readonly kind: "permanent-fail-open" }
  | { readonly kind: "transient-error" };

type HistoryPriorResult =
  | { readonly kind: "answer"; readonly prior: boolean }
  | { readonly kind: "permanent-fail-open" }
  | { readonly kind: "transient-error" };

const packedRefsCache = new Map<string, { readonly stamp: string; readonly refs: ReadonlyMap<string, string> }>();
const reftableHeadCache = new Map<string, { readonly stamp: string; readonly oid: string | null }>();
const commitRuleIdsCache = new Map<string, ReadonlySet<string> | "permanent-fail-open">();
const commitFileIdCache = new Map<string, string | null | "permanent-fail-open">();
const blobRuleIdCache = new Map<string, string | null | "permanent-fail-open">();
const mergeBaseCache = new Map<string, string | null | "permanent-fail-open">();
const historyPriorCache = new Map<string, boolean | "permanent-fail-open">();

interface FilteredCheckoutCacheEntry {
  readonly baseFiles: readonly RuleFile[];
  readonly stamp: string;
  readonly filtered: RuleFile[];
  /** Epoch ms after which an indeterminate (transient-error) entry should retry, or null for settled results. */
  readonly retryAfter: number | null;
}

const filteredCheckoutCache = new Map<string, FilteredCheckoutCacheEntry>();

/** Clears all in-process branch-visibility caches (for tests and explicit invalidation). */
export function clearBranchVisibilityCaches(): void {
  packedRefsCache.clear();
  reftableHeadCache.clear();
  commitRuleIdsCache.clear();
  commitFileIdCache.clear();
  blobRuleIdCache.clear();
  mergeBaseCache.clear();
  historyPriorCache.clear();
  filteredCheckoutCache.clear();
}

/** Parses `packed-refs` lines into a ref -> lowercase OID map. */
function parsePackedRefs(text: string): ReadonlyMap<string, string> {
  const refs = new Map<string, string>();
  for (const raw of text.split(/\r?\n/u)) {
    if (raw === "" || raw.startsWith("#") || raw.startsWith("^")) continue;
    const space = raw.indexOf(" ");
    if (space < 40) continue;
    const oid = raw.slice(0, space);
    const ref = raw.slice(space + 1).trim();
    if (OID_RE.test(oid) && ref.startsWith("refs/")) refs.set(ref, oid.toLowerCase());
  }
  return refs;
}

/** Resolves `refName` from `<commonDir>/packed-refs`, caching the parsed table by its file stamp. */
function readPackedRef(commonDir: string, refName: string): string | undefined {
  const packedPath = join(commonDir, "packed-refs");
  let stamp: string;
  try {
    const info = lstatSync(packedPath);
    if (!info.isFile()) return undefined;
    stamp = fileStamp(info);
  } catch {
    return undefined;
  }
  const cached = lruGet(packedRefsCache, commonDir);
  if (cached !== undefined && cached.stamp === stamp) return cached.refs.get(refName);
  const read = fileText(packedPath);
  if (read === undefined || read === "none") return undefined;
  const refs = parsePackedRefs(read.text);
  lruSet(packedRefsCache, commonDir, { stamp, refs }, MAX_PACKED_REFS_CACHE);
  return refs.get(refName);
}

/** Resolves `HEAD` in a reftable repository via `git rev-parse`, cached by `reftable/tables.list` stamp. */
function readReftableHead(checkoutPath: string, commonDir: string, gitFolder: string): string | null | undefined {
  const tablesPath = join(commonDir, "reftable", "tables.list");
  let stamp: string;
  try {
    const tablesInfo = lstatSync(tablesPath);
    const headInfo = lstatSync(join(gitFolder, "HEAD"));
    stamp = `${fileStamp(tablesInfo)}\0${fileStamp(headInfo)}`;
  } catch {
    return undefined;
  }
  const cacheKey = `${checkoutPath}\0${gitFolder}`;
  const cached = lruGet(reftableHeadCache, cacheKey);
  if (cached !== undefined && cached.stamp === stamp) return cached.oid;
  try {
    const result = runGit(checkoutPath, ["rev-parse", "--verify", "--quiet", "HEAD"], { question: "read-head" });
    if (result.status === 0) {
      const trimmed = result.stdout.trim();
      const oid = OID_RE.test(trimmed) ? trimmed.toLowerCase() : null;
      lruSet(reftableHeadCache, cacheKey, { stamp, oid }, MAX_REFTABLE_HEAD_CACHE);
      return oid;
    }
    if (result.status === 1) {
      lruSet(reftableHeadCache, cacheKey, { stamp, oid: null }, MAX_REFTABLE_HEAD_CACHE);
      return null;
    }
    return undefined;
  } catch (error) {
    if (error instanceof GitUnavailableError) return undefined;
    throw error;
  }
}

/** Whether `path` exists as any entry (non-throwing, single lstat). */
function entryExists(path: string): boolean {
  try {
    return lstatSync(path, { throwIfNoEntry: false }) !== undefined;
  } catch {
    return false;
  }
}

/**
 * Pure-FS read of `checkoutPath`'s current HEAD commit OID and sparse-checkout status (zero Git subprocesses for
 * standard files-backend repositories; falls back to a stat-cached `rev-parse` only for reftable repos).
 * Returns `undefined` outside Git or when `.git` cannot be read.
 */
export function readHeadState(checkoutPath: string): HeadState | undefined {
  const inputs = filePlacementInputs(checkoutPath);
  if (inputs === undefined || !inputs.takenByGit) return undefined;
  const sparse = entryExists(join(inputs.gitFolder, "info", "sparse-checkout"));
  if (inputs.config.signature.includes("extensions.refstorage=reftable")) {
    const oid = readReftableHead(checkoutPath, inputs.realCommon, inputs.gitFolder);
    return oid === undefined ? undefined : { commonDir: inputs.realCommon, gitFolder: inputs.gitFolder, oid, sparse };
  }
  const headRead = fileText(join(inputs.gitFolder, "HEAD"));
  if (headRead === undefined || headRead === "none") return undefined;
  const headText = headRead.text.trim();
  if (OID_RE.test(headText)) {
    return { commonDir: inputs.realCommon, gitFolder: inputs.gitFolder, oid: headText.toLowerCase(), sparse };
  }
  const symref = SYMREF_RE.exec(headText)?.[1];
  if (symref === undefined) return undefined;
  const segments = symref.split("/");
  if (segments.some(part => part === "" || part === "." || part === "..")) return undefined;
  const looseRead = fileText(join(inputs.realCommon, ...segments));
  if (looseRead !== undefined && looseRead !== "none") {
    const looseOid = looseRead.text.trim();
    if (OID_RE.test(looseOid)) {
      return { commonDir: inputs.realCommon, gitFolder: inputs.gitFolder, oid: looseOid.toLowerCase(), sparse };
    }
  }
  const packedOid = readPackedRef(inputs.realCommon, symref);
  return { commonDir: inputs.realCommon, gitFolder: inputs.gitFolder, oid: packedOid ?? null, sparse };
}

/** Whether `fileName` directly inside `.rerail/rules/` is a rule document name (`.json` or `.rerail`). */
function isRuleFileName(fileName: string): boolean {
  return !fileName.includes("/") && (fileName.endsWith(".json") || fileName.endsWith(RERAIL_DOCUMENT_EXTENSION));
}

/** Parses one NUL-delimited `git ls-tree -l -z` record under `.rerail/rules/`, ignoring symlinks and blobs > 1 MiB. */
function parseRuleBlobEntry(record: string): { readonly blobOid: string; readonly fileName: string } | undefined {
  const prefix = `${WORKTREE_RULES_FOLDER}/`;
  const tab = record.indexOf("\t");
  if (tab < 0) return undefined;
  const header = LS_TREE_HEADER_RE.exec(record.slice(0, tab));
  if (header === null) return undefined;
  const [, mode, type, blobOid, sizeText] = header;
  if (type !== "blob" || (mode !== "100644" && mode !== "100755") || sizeText === "-") return undefined;
  const size = Number(sizeText);
  if (!Number.isFinite(size) || size > MAX_RULE_DOCUMENT_BYTES) return undefined;
  const path = record.slice(tab + 1);
  if (!path.startsWith(prefix)) return undefined;
  const fileName = path.slice(prefix.length);
  if (!isRuleFileName(fileName)) return undefined;
  return { blobOid: blobOid!, fileName };
}

/**
 * Extracts the rule id from a single Git blob OID (`cat-file blob`), cached immutably by `(commonDir, blobOid, ext)`.
 * `runGitBytes` inherits `GIT_NO_LAZY_FETCH=1` from `gitEnvironment`, so missing partial-clone blobs fail fast locally.
 * Distinguishes `GitUnavailableError` (`permanent-fail-open`) from transient Git failures (`transient-error`, never cached).
 */
function ruleIdOfBlob(commonDir: string, blobOid: string, fileName: string): BlobRuleIdResult {
  const ext = fileName.endsWith(RERAIL_DOCUMENT_EXTENSION) ? "r" : "j";
  const key = `${commonDir}\0${blobOid}\0${ext}`;
  const cached = lruGet(blobRuleIdCache, key);
  if (cached !== undefined) {
    return cached === "permanent-fail-open" ? { kind: "permanent-fail-open" } : { kind: "id", id: cached };
  }
  let result;
  try {
    result = runGitBytes(commonDir, [`--git-dir=${commonDir}`, "cat-file", "blob", blobOid], {
      maxBuffer: MAX_RULE_DOCUMENT_BYTES + 4096,
      question: "read-objects",
    });
  } catch (error) {
    if (error instanceof GitUnavailableError) {
      lruSet(blobRuleIdCache, key, "permanent-fail-open", MAX_BLOB_ID_CACHE);
      return { kind: "permanent-fail-open" };
    }
    throw error;
  }
  if (result.error !== undefined) return { kind: "transient-error" };
  if (result.status !== 0) {
    if (result.status === 128 && MISSING_OBJECT_RE.test(result.stderr)) {
      // Missing local blob (e.g. `--filter=blob:none` partial clone under `GIT_NO_LAZY_FETCH=1`): settle as fail-open.
      lruSet(blobRuleIdCache, key, "permanent-fail-open", MAX_BLOB_ID_CACHE);
      return { kind: "permanent-fail-open" };
    }
    return { kind: "transient-error" };
  }
  if (result.stdout.length > MAX_RULE_DOCUMENT_BYTES) {
    lruSet(blobRuleIdCache, key, null, MAX_BLOB_ID_CACHE);
    return { kind: "id", id: null };
  }
  const id = ruleIdOfText(fileName, result.stdout.toString("utf8"));
  const resolved = typeof id === "string" ? id : null;
  lruSet(blobRuleIdCache, key, resolved, MAX_BLOB_ID_CACHE);
  return { kind: "id", id: resolved };
}

/**
 * The set of rule IDs committed in `<commitOid>:.rerail/rules/` in `commonDir`, cached immutably by
 * `(commonDir, commitOid)`. Symlinks (`120000`) and oversized blobs (> 1 MiB) are ignored, matching `worktree-pack.ts`.
 * Permanent fail-open outcomes (tree exceeding `MAX_TREE_ENTRIES` or `GitUnavailableError`) are cached so steady-state
 * events never re-spawn Git; transient subprocess failures stay uncached so callers retry on the next read.
 */
export function committedRuleIds(commonDir: string, commitOid: string): CommittedRuleIdsResult {
  const key = `${commonDir}\0${commitOid}`;
  const cached = lruGet(commitRuleIdsCache, key);
  if (cached !== undefined) {
    return cached === "permanent-fail-open" ? { kind: "permanent-fail-open" } : { kind: "ids", ids: cached };
  }
  let result;
  try {
    result = runGitBytes(commonDir, [`--git-dir=${commonDir}`, "ls-tree", "-l", "-z", commitOid, "--", `${WORKTREE_RULES_FOLDER}/`], {
      question: "read-objects",
    });
  } catch (error) {
    if (error instanceof GitUnavailableError) {
      lruSet(commitRuleIdsCache, key, "permanent-fail-open", MAX_COMMIT_RULES_CACHE);
      return { kind: "permanent-fail-open" };
    }
    throw error;
  }
  if (result.status !== 0 || result.error !== undefined) return { kind: "transient-error" };
  const stdout = result.stdout;
  const blobs: Array<{ readonly blobOid: string; readonly fileName: string }> = [];
  let entries = 0;
  for (let start = 0; start < stdout.length;) {
    const end = stdout.indexOf(0, start);
    if (end < 0) break;
    entries += 1;
    if (entries > MAX_TREE_ENTRIES) {
      lruSet(commitRuleIdsCache, key, "permanent-fail-open", MAX_COMMIT_RULES_CACHE);
      return { kind: "permanent-fail-open" };
    }
    const parsed = parseRuleBlobEntry(stdout.subarray(start, end).toString("utf8"));
    start = end + 1;
    if (parsed !== undefined) blobs.push(parsed);
  }
  const ids = new Set<string>();
  for (const { blobOid, fileName } of blobs) {
    const blobResult = ruleIdOfBlob(commonDir, blobOid, fileName);
    if (blobResult.kind === "transient-error") return { kind: "transient-error" };
    if (blobResult.kind === "permanent-fail-open") {
      lruSet(commitRuleIdsCache, key, "permanent-fail-open", MAX_COMMIT_RULES_CACHE);
      return { kind: "permanent-fail-open" };
    }
    if (blobResult.id !== null) ids.add(blobResult.id);
  }
  lruSet(commitRuleIdsCache, key, ids, MAX_COMMIT_RULES_CACHE);
  return { kind: "ids", ids };
}

/**
 * The merge-base commit OID of `oidA` and `oidB` in `commonDir`: returns `oidA` with zero Git calls when equal,
 * `null` when unrelated or either commit is absent from `commonDir`, `permanent-fail-open` when Git is unavailable,
 * and `transient-error` on transient Git failure.
 */
function mergeBaseOid(commonDir: string, oidA: string, oidB: string): MergeBaseResult {
  if (oidA === oidB) return { kind: "oid", oid: oidA };
  const [lo, hi] = oidA < oidB ? [oidA, oidB] : [oidB, oidA];
  const key = `${commonDir}\0${lo}\0${hi}`;
  const cached = lruGet(mergeBaseCache, key);
  if (cached !== undefined) {
    return cached === "permanent-fail-open" ? { kind: "permanent-fail-open" } : { kind: "oid", oid: cached };
  }
  let result;
  try {
    result = runGit(commonDir, [`--git-dir=${commonDir}`, "merge-base", "--end-of-options", oidA, oidB], {
      question: "read-history",
    });
  } catch (error) {
    if (error instanceof GitUnavailableError) {
      lruSet(mergeBaseCache, key, "permanent-fail-open", MAX_MERGE_BASE_CACHE);
      return { kind: "permanent-fail-open" };
    }
    throw error;
  }
  if (result.error !== undefined) return { kind: "transient-error" };
  if (result.status === 0) {
    const base = result.stdout.trim().split("\n")[0] ?? "";
    if (!OID_RE.test(base)) return { kind: "transient-error" };
    const normalized = base.toLowerCase();
    lruSet(mergeBaseCache, key, normalized, MAX_MERGE_BASE_CACHE);
    return { kind: "oid", oid: normalized };
  }
  if (result.status === 1 || result.status === 128) {
    // 1 = no common ancestor; 128 = unknown commit in a separate clone's object store (caller runs clone fallback).
    if (result.status === 1) lruSet(mergeBaseCache, key, null, MAX_MERGE_BASE_CACHE);
    return { kind: "oid", oid: null };
  }
  return { kind: "transient-error" };
}

/** Reads the single rule ID at `<commitOid>:.rerail/rules/<fileName>`, cached immutably by `(commonDir, commitOid, fileName)`. */
function committedRuleIdAtFile(commonDir: string, commitOid: string, fileName: string): BlobRuleIdResult {
  const key = `${commonDir}\0${commitOid}\0${fileName}`;
  const cached = lruGet(commitFileIdCache, key);
  if (cached !== undefined) {
    return cached === "permanent-fail-open" ? { kind: "permanent-fail-open" } : { kind: "id", id: cached };
  }
  let result;
  try {
    result = runGitBytes(commonDir, [
      `--git-dir=${commonDir}`, "ls-tree", "-l", "-z", commitOid, "--", `${WORKTREE_RULES_FOLDER}/${fileName}`,
    ], { question: "read-objects" });
  } catch (error) {
    if (error instanceof GitUnavailableError) {
      lruSet(commitFileIdCache, key, "permanent-fail-open", MAX_COMMIT_FILE_ID_CACHE);
      return { kind: "permanent-fail-open" };
    }
    throw error;
  }
  if (result.status !== 0 || result.error !== undefined) return { kind: "transient-error" };
  const end = result.stdout.indexOf(0);
  if (end < 0) {
    lruSet(commitFileIdCache, key, null, MAX_COMMIT_FILE_ID_CACHE);
    return { kind: "id", id: null };
  }
  const parsed = parseRuleBlobEntry(result.stdout.subarray(0, end).toString("utf8"));
  if (parsed === undefined || parsed.fileName !== fileName) {
    lruSet(commitFileIdCache, key, null, MAX_COMMIT_FILE_ID_CACHE);
    return { kind: "id", id: null };
  }
  const blobResult = ruleIdOfBlob(commonDir, parsed.blobOid, fileName);
  if (blobResult.kind === "transient-error") return blobResult;
  lruSet(commitFileIdCache, key, blobResult.kind === "permanent-fail-open" ? "permanent-fail-open" : blobResult.id, MAX_COMMIT_FILE_ID_CACHE);
  return blobResult;
}

/**
 * Separate-clone fallback: when `headM` is not in `commonW`'s object store, walks up to {@link MAX_HISTORY_COMMITS}
 * commits touching `.rerail/rules/<fileName>` in `headW`'s ancestry to check whether `ruleId` was previously committed
 * there (and has since been deleted or ID-renamed, even if subsequent commits edited the renamed rule).
 * Returns `permanent-fail-open` when Git is unavailable (cached), and `transient-error` on transient Git failure
 * (never cached in `historyPriorCache`).
 */
function wasCommittedBeforeInHistory(commonW: string, headW: string, fileName: string, ruleId: string): HistoryPriorResult {
  const key = `${commonW}\0${headW}\0${fileName}\0${ruleId}`;
  const cached = lruGet(historyPriorCache, key);
  if (cached !== undefined) {
    return cached === "permanent-fail-open" ? { kind: "permanent-fail-open" } : { kind: "answer", prior: cached };
  }
  let result;
  try {
    result = runGit(commonW, [
      `--git-dir=${commonW}`, "rev-list", "-n", String(MAX_HISTORY_COMMITS), headW, "--", `${WORKTREE_RULES_FOLDER}/${fileName}`,
    ], { question: "read-history" });
  } catch (error) {
    if (error instanceof GitUnavailableError) {
      lruSet(historyPriorCache, key, "permanent-fail-open", MAX_HISTORY_CACHE);
      return { kind: "permanent-fail-open" };
    }
    throw error;
  }
  if (result.status !== 0 || result.error !== undefined) return { kind: "transient-error" };
  const oids = result.stdout.trim().split("\n").map(line => line.trim()).filter(line => OID_RE.test(line));
  for (const priorOid of oids) {
    const entry = committedRuleIdAtFile(commonW, priorOid.toLowerCase(), fileName);
    if (entry.kind === "transient-error") return { kind: "transient-error" };
    if (entry.kind === "permanent-fail-open") {
      lruSet(historyPriorCache, key, "permanent-fail-open", MAX_HISTORY_CACHE);
      return { kind: "permanent-fail-open" };
    }
    if (entry.id === ruleId) {
      lruSet(historyPriorCache, key, true, MAX_HISTORY_CACHE);
      return { kind: "answer", prior: true };
    }
  }
  lruSet(historyPriorCache, key, false, MAX_HISTORY_CACHE);
  return { kind: "answer", prior: false };
}

/**
 * Filters `recorded` main-checkout rule files for `checkoutPath`, suppressing any committed main-checkout rule that
 * `checkoutPath` deleted or renamed (committed on its branch or deleted locally from its `HEAD`), while preserving
 * all uncommitted main-checkout rules and rules newly committed on main after `checkoutPath` branched off.
 */
export function filterRecordedRulesForCheckout(checkoutPath: string, recorded: RuleFile[]): RuleFile[] {
  if (recorded.length === 0) return recorded;
  const contributors = new Set<string>();
  for (const file of recorded) {
    if (file.recorded !== undefined && file.recorded.checkoutPath !== checkoutPath && file.recorded.ruleId !== undefined) {
      contributors.add(file.recorded.checkoutPath);
    }
  }
  if (contributors.size === 0) return recorded;
  const targetHead = readHeadState(checkoutPath);
  if (targetHead === undefined || targetHead.oid === null) return recorded;
  const mainHeads = new Map<string, HeadState | undefined>();
  const stampParts: string[] = [targetHead.commonDir, targetHead.oid, targetHead.sparse ? "1" : "0"];
  for (const mainPath of contributors) {
    const head = readHeadState(mainPath);
    mainHeads.set(mainPath, head);
    stampParts.push(`${mainPath}\0${head?.commonDir ?? ""}\0${head?.oid ?? ""}`);
  }
  const stamp = stampParts.join("\n");
  const now = Date.now();
  const cached = lruGet(filteredCheckoutCache, checkoutPath);
  if (
    cached !== undefined
    && cached.baseFiles === recorded
    && cached.stamp === stamp
    && (cached.retryAfter === null || now < cached.retryAfter)
  ) {
    return cached.filtered;
  }
  let targetCommitted: CommittedRuleIdsResult | undefined;
  const readTargetCommitted = (): CommittedRuleIdsResult => {
    targetCommitted ??= committedRuleIds(targetHead.commonDir, targetHead.oid!);
    return targetCommitted;
  };
  let anySuppressed = false;
  let indeterminate = false;
  const filtered: RuleFile[] = [];
  for (const file of recorded) {
    if (file.recorded === undefined || file.recorded.checkoutPath === checkoutPath || file.recorded.ruleId === undefined) {
      filtered.push(file);
      continue;
    }
    const ruleId = file.recorded.ruleId;
    const mainHead = mainHeads.get(file.recorded.checkoutPath);
    if (mainHead === undefined || mainHead.oid === null) {
      filtered.push(file);
      continue;
    }
    const mainCommitted = committedRuleIds(mainHead.commonDir, mainHead.oid);
    if (mainCommitted.kind !== "ids") {
      if (mainCommitted.kind === "transient-error") indeterminate = true;
      filtered.push(file);
      continue;
    }
    if (!mainCommitted.ids.has(ruleId)) {
      // Uncommitted in main (untracked, gitignored, staged-only, or newly ID-renamed locally) -> always spreads.
      filtered.push(file);
      continue;
    }
    const inTarget = readTargetCommitted();
    if (inTarget.kind !== "ids") {
      if (inTarget.kind === "transient-error") indeterminate = true;
      filtered.push(file);
      continue;
    }
    if (inTarget.ids.has(ruleId)) {
      if (!targetHead.sparse) {
        // Target's own HEAD already holds this rule: its working tree copy runs if present, and local deletion stays deleted.
        anySuppressed = true;
        continue;
      }
      filtered.push(file);
      continue;
    }
    const baseResult = mergeBaseOid(targetHead.commonDir, mainHead.oid, targetHead.oid);
    if (baseResult.kind !== "oid") {
      if (baseResult.kind === "transient-error") indeterminate = true;
      filtered.push(file);
      continue;
    }
    if (baseResult.oid !== null) {
      const baseCommitted = committedRuleIds(targetHead.commonDir, baseResult.oid);
      if (baseCommitted.kind !== "ids") {
        if (baseCommitted.kind === "transient-error") indeterminate = true;
        filtered.push(file);
        continue;
      }
      if (baseCommitted.ids.has(ruleId)) {
        // Present at common ancestor B and absent from target HEAD -> deleted or ID-renamed on target's branch.
        anySuppressed = true;
        continue;
      }
      // Absent from common ancestor B -> newly committed on main after target branched off -> spreads.
      filtered.push(file);
      continue;
    }
    if (mainHead.commonDir !== targetHead.commonDir) {
      const prior = wasCommittedBeforeInHistory(targetHead.commonDir, targetHead.oid, file.name, ruleId);
      if (prior.kind !== "answer") {
        if (prior.kind === "transient-error") indeterminate = true;
        filtered.push(file);
        continue;
      }
      if (prior.prior) {
        anySuppressed = true;
        continue;
      }
    }
    filtered.push(file);
  }
  const result = anySuppressed ? filtered : recorded;
  lruSet(filteredCheckoutCache, checkoutPath, {
    baseFiles: recorded,
    stamp,
    filtered: result,
    retryAfter: indeterminate ? Date.now() + TRANSIENT_ERROR_BACKOFF_MS : null,
  }, MAX_CHECKOUT_FILTER_CACHE);
  return result;
}
