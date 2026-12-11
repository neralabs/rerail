/**
 * The headless `rerail scan` (no `--session`). It audits one checkout in this process, with no daemon
 * and no session, and reports a stable JSON document (`rerail.scan/1`, docs/headless-scan.md) a CI job or another tool
 * can read. Nothing is added to the Rerail database's session history: the audit is recorded in memory. (With the
 * home's configuration it opens that database as the daemon would, which applies this version's schema to it.)
 *
 * Which rules run:
 * - When the scan's tree declares its packs (`.rerail/packs.json`, in the working tree or at `--rules-ref`) and no
 *   `--pack` is given, exactly those packs, fetched or read for this scan (`scan-packs.ts`), with the option values
 *   the file sets for their rules, and the tree's own rules, on a throwaway database: the Rerail home's attachments,
 *   settings and installed packs are not used, so every machine runs the same rules for the same commit.
 * - Otherwise the Rerail home's configuration for the checkout, when Rerail is started and set up in it there (packs
 *   attached, settings), the tree declares no packs, and neither `--pack` nor `--rules-ref` is given.
 * - Otherwise a throwaway database: the checkout's own `.rerail/rules/`, plus each `--pack` installed in the Rerail
 *   home. `--pack` replaces the packs `.rerail/packs.json` declares, which is then not
 *   read: a scan of experimental packs. With `--rules-ref <ref>` the rules come from `.rerail/rules/` at that Git ref
 *   instead of the working tree, which the change under review cannot edit.
 * Either way every rule runs in Log, whatever it is set to, and every finding is reported as logged: the scan triggered
 * the check, not a coding agent's tool call, so nothing it finds is a steer.
 */
import { createHash, randomUUID } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, truncateSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, isAbsolute, join, posix, relative, resolve, sep } from "node:path";
import { eq } from "drizzle-orm";
import type { AuditInput, AuditRecorder, AuditResult, AuditRuleProvenance } from "../engine/audit/audit.js";
import { CheckoutOwners } from "../engine/catalog/checkout-owner.js";
import { acceptCheckout, checkoutStatus, cliRecordedBy, createCheckoutResolver, lookupCheckout, placedCheckout, recordCheckout } from "../engine/catalog/repository-registry.js";
import { loadRuleCatalog } from "../engine/catalog/rule-catalog.js";
import { listGitWorktreeFiles } from "../engine/catalog/rule-pack-matcher.js";
import { rulePackPackageOf } from "../engine/catalog/rule-packs.js";
import { setRuleSetting, setUpRepository } from "../engine/catalog/rule-configuration.js";
import { storeLibraryRule, upsertLibraryRule } from "../engine/catalog/rule-library.js";
import type { DeclaredRuleConfig } from "../engine/catalog/packs-file/pack-config.js";
import type { RuleCatalog, RuleSetting } from "../engine/catalog/repository-model.js";
import type { RuleDocument } from "../engine/catalog/rule-store.js";
import { isWorktreePack, WORKTREE_PACK_ID, WORKTREE_RULES_FOLDER, worktreeRuleCatalog } from "../engine/catalog/worktree-pack.js";
import { CheckoutCodeRuleRouter } from "../engine/code-rule/checkout-code-rule-router.js";
import { READS_LEFT_OUT_TOKEN_CODE } from "../engine/code-rule/code-rule-compile.js";
import { clean } from "../harness/setup-screens.js";
import type { CodeRuleViolation } from "../engine/code-rule/code-rule.js";
import { CheckoutCatalogs, type CheckoutEligibility, startingCheckout } from "../engine/code-rule/code-rule-dsl-catalog.js";
import { IGNORED_DIRECTORIES, UNNAMED_IGNORED_DIRECTORIES } from "../engine/code-rule/ignored-directories.js";
import { readGitBlobs, runGit, runGitWithoutBlocking, type GitQuestion, type GitResult } from "../engine/git.js";
import { defaultRerailDatabasePath, openRerailDatabase, openRerailDatabaseAsIs, type RerailDatabase } from "../engine/storage/database.js";
import { libraryRules, repositories } from "../engine/storage/schema.js";
import { compareDeterministicStrings, ruleDocumentDigest } from "../engine/stable-json.js";
import { tableColumns } from "../engine/storage/table-probe.js";
import { setRepositoryStarted, stateOf } from "../runtime/repository-start.js";
import type { PackStore } from "../setup/rule-pack-store.js";
import { declaredPacksOf, declaredScanPacks, type DeclaredPacks, type DeclaredScanPacks, type ScanPack, type ScanPackAttachment } from "./scan-packs.js";

export const SCAN_SCHEMA = "rerail.scan/1";

export interface ScanPosition {
  /** 1-based. */
  line: number;
  /** 1-based, in characters as the engine counts them. */
  column: number;
}

export interface ScanRule {
  ruleId: string;
  payloadHash: string;
  mode: string;
  source: { kind: string; id: string; packId: string | null; ref?: string };
}

export interface ScanViolation {
  ruleId: string;
  payloadHash: string | null;
  /**
   * Always `log`, whatever the rule is set to: the scan triggered the check, not a coding agent's tool call, so no
   * finding of a scan is a steer. The rule's set mode is its entry's in `rules`.
   */
  mode: "log";
  code: string;
  clauseId: string;
  path: string | null;
  /** Inclusive start. */
  start: ScanPosition | null;
  /** Exclusive end: the position just past the match. */
  end: ScanPosition | null;
  message: string;
  /** Stable across scans while the rule, path and matched text are unchanged (see docs/headless-scan.md). */
  fingerprint: string;
}

export interface ScanFailure {
  code: string;
  message: string;
  path: string | null;
  ruleId: string | null;
}

/** The headless scan's report: contract `rerail.scan/1`. */
export interface ScanReport {
  schema: typeof SCAN_SCHEMA;
  scanId: string;
  tool: { name: "rerail"; version: string };
  startedAt: number;
  finishedAt: number;
  repository: { key: string; displayName: string };
  checkout: { path: string; head: string | null; ref: string | null };
  scope: "repository" | "git-diff";
  base: { ref: string; mergeBase: string } | null;
  paths: string[] | null;
  /** Null when the scan had something to scan and ran no audit, so no configuration's rules ran: `failures` says why. */
  rulesSource: { kind: "home" } | { kind: "worktree" } | { kind: "ref"; ref: string } | null;
  /** The rule packs the scan ran, besides the tree's own rules: what `.rerail/packs.json` lists, else the home's (its configuration or `--pack`). */
  packs: ScanPack[];
  status: "completed" | "failed";
  rules: ScanRule[];
  violations: ScanViolation[];
  failures: ScanFailure[];
  /**
   * The rules on in the checkouts scanned that this Rerail does not run: an installed pack writes them in a form it no
   * longer runs (they test a token parsed files now leave out). Neither a violation nor a failure; the pack's next
   * version runs them again.
   */
  notRun: ScanNotRun[];
  /**
   * Non-VCS folders in the checkout whose non-ignored files the scan left out because their name is on Rerail's
   * built-in ignore list (`IGNORED_DIRECTORIES`), sorted by path. Best-effort: empty when Git does not answer, and a
   * nested checkout under a skipped folder counts as one entry. Neither violations nor failures, so they do not fail
   * the scan.
   */
  skippedFolders: ScanSkippedFolder[];
  summary: { violations: number; failures: number };
}

export interface ScanNotRun {
  ruleId: string;
  reason: string;
}

/** A folder in the checkout whose files the scan did not enter because its name is on Rerail's built-in ignore list. */
export interface ScanSkippedFolder {
  /** Repository-relative path of the folder (`src/main/java/com/example/build`), with `/` separators. */
  path: string;
  /** How many non-ignored files in the checkout sit under this folder. */
  fileCount: number;
  /** Why the scan did not enter the folder. */
  reason: string;
}

export interface HeadlessScanOptions {
  repo: string;
  scope: "repository" | "git-diff";
  base?: string;
  rulesRef?: string;
  packs: readonly string[];
  /**
   * With `scope: "repository"`, scan only these files (relative to the checkout) instead of the whole checkout; those
   * that do not exist there are left out. Undefined scans everything.
   */
  paths?: readonly string[];
  version: string;
  /** Defaults to `$RERAIL_HOME/rerail.sqlite`. */
  databasePath?: string;
  /**
   * Filled with the documents of the rules read from `rulesRef`, by payload hash: they exist nowhere else afterwards,
   * so a remote that receives the scan gets them from here.
   */
  ruleDocuments?: Map<string, RuleDocument>;
  /** Installs the published packs `.rerail/packs.json` lists into a scan's own home; npm (`npmPackStore`) by default. */
  packStore?: (home: string) => PackStore;
}

const SCAN_GIT_BUFFER = 256 * 1024 * 1024;
/** Maximum skipped folders printed individually in human-readable `rerail scan` output; `--json` lists all. */
const MAX_DESCRIBED_SKIPPED_FOLDERS = 10;

function git(cwd: string, args: readonly string[], question: GitQuestion): string {
  return answered(args, runGit(cwd, args, { maxBuffer: SCAN_GIT_BUFFER, question }));
}

/** {@link git} without blocking: a diff asks a checkout's submodules at once, within the call's one time limit. */
async function gitWithoutBlocking(cwd: string, args: readonly string[], question: GitQuestion): Promise<string> {
  return answered(args, await runGitWithoutBlocking(cwd, args, { maxBuffer: SCAN_GIT_BUFFER, question }));
}

/** The stdout of Git's `args`, which gave `result`; throws how it failed. */
function answered(args: readonly string[], result: GitResult): string {
  if (result.error !== undefined) throw result.error;
  if (result.status !== 0) throw new Error(`git ${args.join(" ")} failed: ${result.stderr.trim()}`);
  return result.stdout;
}

function gitMaybe(cwd: string, args: readonly string[], question: GitQuestion): string | null {
  const result = runGit(cwd, args, { question });
  return result.status === 0 ? result.stdout.trim() : null;
}

function nulList(text: string): string[] {
  return text.split("\0").filter(entry => entry.length > 0);
}

/**
 * Changed files against `against` (the working tree, staged changes included) plus untracked files, sorted. With
 * `--no-renames` a rename is its new path, and Git needs no blob it would fetch to detect one: lazy fetch is off.
 */
async function diffPaths(root: string, against: string): Promise<string[]> {
  const changed = nulList(await gitWithoutBlocking(root, ["diff", "--name-only", "--no-renames", "--relative", "--diff-filter=ACMRTUXB", "-z", against, "--"], "list-changed-files"));
  const untracked = nulList(await gitWithoutBlocking(root, ["ls-files", "--others", "--exclude-standard", "-z", "--"], "list-changed-files"));
  return [...new Set([...changed, ...untracked])].sort((left, right) => left.localeCompare(right));
}

/** A rule read from `--rules-ref`, and what loading the ref's rules left out (each with why), as a session would. */
interface RefRules {
  readonly documents: RuleDocument[];
  readonly skipped: ScanFailure[];
}

/** An entry of `git ls-tree` below the rules folder at a ref: its mode, type, object and path in that folder. */
interface RefEntry {
  readonly mode: string;
  readonly type: string;
  readonly object: string;
  readonly name: string;
}

/**
 * Whether `name`, a path in the rules folder at a ref in `/` form, stays inside that folder on every platform: it has
 * no empty, `.` or `..` part, and no part holding a `\` or a `:` (a separator or a drive on Windows).
 */
export function staysInRulesFolder(name: string): boolean {
  return name.split("/").every(part => part !== "" && part !== "." && part !== ".." && !part.includes("\\") && !part.includes(":"));
}

/**
 * The entries of `.rerail/rules/` at the commit `resolved`, its subfolders' among them: the files a `.rerail` rule
 * includes from beside it (`lib/<name>.rerail`). `<mode> <type> <object>\t<name>`; a name that would leave the folder
 * on some platform is left out ({@link staysInRulesFolder}).
 */
function refRuleEntries(root: string, resolved: string): RefEntry[] {
  return nulList(git(root, ["ls-tree", "-r", "-z", `${resolved}:${WORKTREE_RULES_FOLDER}`], "read-objects")).flatMap(entry => {
    const match = /^(\d+) (\w+) ([0-9a-f]+)\t(.+)$/su.exec(entry);
    if (match === null) return [];
    const [, mode, type, object, name] = match as unknown as [string, string, string, string, string];
    return staysInRulesFolder(name) ? [{ mode, type, object, name }] : [];
  });
}

/**
 * Writes `.rerail/rules/` at the commit `resolved` into `folder`: regular files as they are, anything else as what it
 * is, so the loader leaves it out as it would leave it out of a checkout.
 */
async function writeRefRules(root: string, resolved: string, folder: string): Promise<void> {
  const entries = refRuleEntries(root, resolved);
  const blobs = await readGitBlobs(root, entries.filter(entry => entry.type === "blob").map(entry => entry.object), { maxBlobBytes: MAX_REF_RULE_BYTES });
  for (const entry of entries) {
    const target = join(folder, ...entry.name.split("/"));
    const inside = relative(folder, target);
    if (inside === "" || inside.startsWith("..") || isAbsolute(inside)) continue;
    mkdirSync(dirname(target), { recursive: true });
    writeRefEntry(target, entry, blobs.get(entry.object));
  }
}

/** Writes `entry` at `target`, with `blob`, its bytes where they were read (undefined: larger than the loader reads). */
function writeRefEntry(target: string, { mode, type }: RefEntry, blob: Buffer | undefined): void {
  // A symlink entry becomes a folder, which the loader leaves out as it leaves out a link: Windows refuses to make a
  // symlink without Developer Mode or admin rights, and the link's target never mattered.
  if (type !== "blob" || mode === "120000") return void mkdirSync(target);
  if (blob !== undefined) return writeFileSync(target, blob);
  // Larger than the loader reads: a file of that size, which it leaves out as too large.
  writeFileSync(target, "");
  truncateSync(target, MAX_REF_RULE_BYTES + 1);
}

/**
 * The rule documents in `.rerail/rules/` at `ref`, loaded exactly as a checkout's own rules are
 * (`worktreeRuleCatalog`): the ref's files are written to a folder of their own and read from there, so a file that is
 * not a regular file, is too large, does not parse or compile, repeats an earlier file's id (the first by file name
 * keeps it) or takes the id of an installed pack's rule is left out with why, and the others load. A ref that is not a
 * commit throws: a typo must not pass as a scan with no rules.
 */
async function rulesAtRef(root: string, ref: string, scratch: string, installed: RuleCatalog): Promise<RefRules> {
  const resolved = gitMaybe(root, ["rev-parse", "--verify", "--quiet", `${ref}^{commit}`], "read-history");
  if (resolved === null) throw new Error(`--rules-ref ${ref} is not a commit in ${root}`);
  if (runGit(root, ["cat-file", "-e", `${resolved}:${WORKTREE_RULES_FOLDER}`], { question: "read-objects" }).status !== 0) return { documents: [], skipped: [] };
  const copy = join(scratch, "rules-ref");
  const folder = join(copy, WORKTREE_RULES_FOLDER);
  mkdirSync(folder, { recursive: true });
  await writeRefRules(root, resolved, folder);
  const catalog = worktreeRuleCatalog(installed, copy);
  const pack = catalog.packs.get(WORKTREE_PACK_ID);
  const documents = pack === undefined || !isWorktreePack(pack)
    ? []
    : pack.rules.flatMap(rule => {
      const document = catalog.documents.get(rule.id);
      return document?.kind === "code" || document?.kind === "rerail" ? [document] : [];
    });
  const skipped = catalog.skipped.filter(entry => !installed.skipped.includes(entry)).map((entry): ScanFailure => ({
    code: "rule-left-out",
    message: `${entry.reason}; it does not run`,
    path: `${ref}:${relative(copy, entry.path).split(sep).join("/")}`,
    ruleId: null,
  }));
  return { documents, skipped };
}

/** Past the loader's own limit for a rule file (1 MiB), so a larger one is left out as it would be in a checkout. */
const MAX_REF_RULE_BYTES = 1024 * 1024;

/**
 * Each `--pack` as the id of a pack installed in the Rerail home, given by its id (`complexity`) or its package name
 * (`@neralabs/rerail-pack-complexity`). One that is not installed is an error: a scan must not pass with its rules
 * silently missing.
 */
function installedPackIds(requested: readonly string[]): string[] {
  if (requested.length === 0) return [];
  const catalog = loadRuleCatalog();
  const installed = [...catalog.packs.values()];
  return requested.map(name => {
    const found = installed.find(pack => pack.id === name || pack.packageName === name || pack.packageName === rulePackPackageOf(name));
    if (found === undefined) {
      const known = installed.map(pack => pack.id).sort().join(", ") || "none";
      throw new Error(`--pack ${name} is not installed in the Rerail home (installed: ${known}); install it with rerail packs add ${name}`);
    }
    return found.id;
  });
}

/**
 * The Rerail home's database, opened read-only and never changed (`openRerailDatabaseAsIs`): a scan from another build
 * must not migrate the installed Rerail's file. Undefined when there is none; a file this build cannot read as it is
 * fails the scan, saying why.
 */
function openHomeDatabase(databasePath: string): RerailDatabase | undefined {
  if (!existsSync(databasePath)) return undefined;
  return openRerailDatabaseAsIs(databasePath);
}

/** Whether the home has Rerail started and set up in `root`: then its configuration is the scan's. */
function homeIsEligible(home: RerailDatabase, root: string): boolean {
  const checkout = lookupCheckout(home, root);
  if (checkout === undefined) return false;
  return stateOf(checkoutStatus(home, checkout)) === "started";
}

/**
 * The tables that say which rules run where: what a scan with the home's configuration copies into its own database.
 * Session history is never read.
 */
const CONFIGURATION_TABLES = ["rules", "rule_catalog_identities", "repositories", "checkouts", "rule_attachments", "rule_settings", "library_rules"] as const;

/**
 * Copies `tables` from the home's database into the scan's, column by column (the columns both have), replacing what
 * the scan's database seeded: the scan then runs on the home's configuration without ever writing the home's file.
 */
function copyTables(home: RerailDatabase, scratch: RerailDatabase, tables: readonly string[]): void {
  scratch.$client.pragma("foreign_keys = OFF");
  try {
    scratch.$client.transaction(() => {
      for (const table of tables) {
        const theirs = new Set(tableColumns(home.$client, table));
        const columns = tableColumns(scratch.$client, table).filter(column => theirs.has(column));
        if (columns.length === 0) continue;
        const list = columns.map(column => `"${column}"`).join(", ");
        const insert = scratch.$client.prepare(`INSERT OR REPLACE INTO ${table} (${list}) VALUES (${columns.map(() => "?").join(", ")})`);
        scratch.$client.prepare(`DELETE FROM ${table}`).run();
        for (const row of home.$client.prepare(`SELECT ${list} FROM ${table}`).raw().iterate()) insert.run(...(row as unknown[]));
      }
    })();
  } finally {
    scratch.$client.pragma("foreign_keys = ON");
  }
}

/**
 * Sets up the scan's own database. With the home's configuration (`useHome`), a copy of it with `root` recorded, as a
 * session started there records its folder, and accepted where the home places a coding agent there. Otherwise a
 * throwaway configuration (`setUpThrowawayConfiguration`). Returns the ids of the rules read from the ref.
 */
function prepareScratchDatabase(
  databasePath: string, root: string, home: RerailDatabase | undefined, useHome: boolean,
  packs: readonly ScanPackAttachment[], ruleConfigs: readonly DeclaredRuleConfig[], refRules: RefRules | undefined,
  ruleDocuments: Map<string, RuleDocument> | undefined, catalog: RuleCatalog,
): Set<string> {
  const database = openRerailDatabase(databasePath);
  try {
    if (!useHome || home === undefined) return setUpThrowawayConfiguration(database, root, packs, ruleConfigs, refRules, ruleDocuments, catalog);
    copyTables(home, database, CONFIGURATION_TABLES);
    // A copy of a started checkout made with its `.git`, or a linked worktree no session recorded, has no row: the home
    // finds it by its clone id or its remote. Recorded here as the command runs (`cliRecordedBy`), it runs the home's
    // rules where the recording accepts it, as a session started in it would. The home's own acceptance decides too: a
    // checkout its records place (its own accepted row, or a worktree an accepted checkout of its clone lists) is
    // accepted here. Anywhere else a coding agent's scan runs no rules, and its failure says a person runs rerail start there.
    const placedByHome = placedCheckout(createCheckoutResolver(home), root)?.recorded === true;
    const recorded = recordCheckout(database, root, cliRecordedBy());
    if (placedByHome) acceptCheckout(database, recorded.checkoutPath);
    return new Set();
  } finally {
    database.$client.close();
  }
}

/**
 * `root` recorded, started and set up with `packs`, each rule's `ruleConfigs` as its whole-repository `config`
 * setting, and the ref's rules, stored against `catalog`, the packs the scan runs. Returns the ids of the rules read
 * from the ref.
 */
function setUpThrowawayConfiguration(
  database: RerailDatabase, root: string,
  packs: readonly ScanPackAttachment[], ruleConfigs: readonly DeclaredRuleConfig[], refRules: RefRules | undefined,
  ruleDocuments: Map<string, RuleDocument> | undefined, catalog: RuleCatalog,
): Set<string> {
  const refRuleIds = new Set<string>();
  const { repositoryKey } = recordCheckout(database, root, cliRecordedBy());
  const libraryRules: Array<{ sourceKind: "library_rule"; sourceId: string; folder: string }> = [];
  if (refRules !== undefined) {
    for (const document of refRules.documents) {
      const stored = storeRefRule(database, catalog, document);
      const ruleId = stored.document.rule.id;
      refRuleIds.add(ruleId);
      ruleDocuments?.set(stored.payloadHash, stored.document);
      libraryRules.push({ sourceKind: "library_rule", sourceId: ruleId, folder: "" });
    }
  }
  const owner = { kind: "repository" as const, repositoryKey };
  const settings = ruleConfigs.map(({ ruleId, config }): RuleSetting => ({ owner, folder: "", targetKind: "rule", targetId: ruleId, on: null, mode: null, config }));
  setUpRepository(database, repositoryKey, { packs: [...packs], rules: libraryRules, settings });
  if (refRules !== undefined) {
    // The working tree's own rules are what the change under review may have edited: they do not run.
    setRuleSetting(database, { owner: { kind: "checkout", checkoutPath: root }, folder: "", targetKind: "pack", targetId: WORKTREE_PACK_ID, on: false, mode: null });
  }
  setRepositoryStarted(database, repositoryKey, true);
  return refRuleIds;
}

/**
 * The ref's rule `document` stored in the scan's database at the digest it has as a worktree's own rule
 * (`ruleDocumentDigest`), which its provenance and the documents a remote receives are keyed by. A `.rerail` rule is
 * stored as its text and its own files, read from the ref's copy while the scan runs; the library's digest of one
 * (`libraryRuleDigest`) leaves core's library out, so its row takes the worktree's digest of the rule that runs here.
 */
function storeRefRule(database: RerailDatabase, catalog: RuleCatalog, document: RuleDocument): { payloadHash: string; document: RuleDocument } {
  if (document.kind !== "rerail") return upsertLibraryRule(database, catalog, document.rule, "code");
  const stored = storeLibraryRule(database, catalog, document);
  const payloadHash = ruleDocumentDigest(stored.document);
  database.update(libraryRules).set({ payloadHash }).where(eq(libraryRules.ruleId, stored.document.rule.id)).run();
  return { payloadHash, document: stored.document };
}

function repositoryOf(databasePath: string, root: string): { key: string; displayName: string } {
  const database = openRerailDatabase(databasePath, { readonly: true });
  try {
    const checkout = lookupCheckout(database, root);
    if (checkout === undefined) throw new Error(`${root} is not recorded`);
    const row = database.select({ displayName: repositories.displayName }).from(repositories)
      .where(eq(repositories.repositoryKey, checkout.repositoryKey)).get();
    return { key: checkout.repositoryKey, displayName: row?.displayName ?? checkout.repositoryKey };
  } finally {
    database.$client.close();
  }
}

/**
 * `sha256(ruleId \0 path \0 matched text)`, the matched text with its whitespace collapsed, so a finding keeps its
 * fingerprint when lines move or are re-indented. Without a span, the rule's code stands in for the text.
 */
export function violationFingerprint(violation: Pick<CodeRuleViolation, "ruleId" | "path" | "span" | "code">, readSource: (path: string) => Buffer | undefined): string {
  let text = `code:${violation.code}`;
  if (violation.path !== undefined && violation.span !== undefined) {
    const source = readSource(violation.path);
    if (source !== undefined) text = source.subarray(violation.span.startByte, violation.span.endByte).toString("utf8").replace(/\s+/gu, " ").trim();
  }
  return createHash("sha256").update(`${violation.ruleId}\0${violation.path ?? ""}\0${text}`).digest("hex").slice(0, 32);
}

function ruleOf(provenance: AuditRuleProvenance, refRuleIds: ReadonlySet<string>, rulesRef: string | undefined): ScanRule {
  const placement = "placement" in provenance ? provenance.placement : [];
  const mode = (placement.find(entry => entry.folder === "") ?? placement[0])?.mode ?? "log";
  const source = "source" in provenance
    ? { kind: provenance.source.kind as string, id: provenance.source.id, packId: provenance.source.packId }
    : { kind: "unknown", id: provenance.ruleId, packId: null };
  const fromRef = rulesRef !== undefined && refRuleIds.has(provenance.ruleId) && source.kind === "library_rule";
  return {
    ruleId: provenance.ruleId,
    payloadHash: "payloadHash" in provenance ? provenance.payloadHash : "",
    mode,
    source: fromRef ? { kind: "ref", id: provenance.ruleId, packId: null, ref: rulesRef! } : source,
  };
}

/** Converts the engine's position to 1-based. The engine's lines and columns are 0-based (verified by test). */
function position(line: number, column: number): ScanPosition {
  return { line: line + 1, column: column + 1 };
}

/** The checkout `options.repo` is in, once the options that depend on the scope are checked. */
function scanRoot(options: HeadlessScanOptions): string {
  const requested = realpathSync(resolve(options.repo));
  const top = gitMaybe(requested, ["rev-parse", "--show-toplevel"], "locate-checkout");
  if (top === null) throw new Error(`${requested} is not inside a Git checkout`);
  const root = realpathSync(top);
  if (options.base !== undefined && options.scope !== "git-diff") throw new Error("--base applies only to --scope git-diff");
  if (options.paths !== undefined && options.scope !== "repository") throw new Error("--path and --paths-from apply only to --scope repository");
  return root;
}

function homeIsScanConfiguration(options: HeadlessScanOptions, home: RerailDatabase | undefined, root: string, packs: readonly string[]): boolean {
  try {
    return home !== undefined && options.rulesRef === undefined && packs.length === 0 && homeIsEligible(home, root);
  } catch (error) {
    home?.$client.close();
    throw error;
  }
}

/** `run` with a scratch folder that holds the scan's own content store, restoring the environment and removing the folder after. */
async function withScanScratch<T>(home: RerailDatabase | undefined, run: (scratch: string) => Promise<T>): Promise<T> {
  const scratch = mkdtempSync(join(tmpdir(), "rerail-scan-"));
  const previousStore = process.env.RERAIL_CONTENT_STORE_PATH;
  // The machine-wide content store belongs to the daemon; this process keeps its own, thrown away after.
  if (previousStore === undefined || previousStore === "") process.env.RERAIL_CONTENT_STORE_PATH = join(scratch, "content.sqlite");
  try {
    return await run(scratch);
  } finally {
    if (home?.$client.open === true) home.$client.close();
    if (previousStore === undefined) delete process.env.RERAIL_CONTENT_STORE_PATH;
    else process.env.RERAIL_CONTENT_STORE_PATH = previousStore;
    rmSync(scratch, { recursive: true, force: true });
  }
}

/** What the scan covers: the paths asked for, what differs from the base or HEAD, or null for the whole repository. */
async function scanTarget(options: HeadlessScanOptions, root: string): Promise<{ base: ScanReport["base"]; paths: string[] | null }> {
  if (options.paths !== undefined) {
    const paths = [...new Set(options.paths.map(path => path.replace(/^\.\//u, "")).filter(path => path.length > 0))]
      .filter(path => existsSync(join(root, path)))
      .sort((left, right) => left.localeCompare(right));
    return { base: null, paths };
  }
  if (options.scope !== "git-diff") return { base: null, paths: null };
  if (options.base === undefined) {
    return { base: null, paths: await diffPaths(root, gitMaybe(root, ["rev-parse", "--verify", "--quiet", "HEAD"], "read-head") === null ? git(root, ["hash-object", "-t", "tree", "/dev/null"], "read-objects").trim() : "HEAD") };
  }
  const mergeBase = gitMaybe(root, ["merge-base", options.base, "HEAD"], "read-history");
  if (mergeBase === null) throw new Error(`--base ${options.base} has no merge base with HEAD in ${root}`);
  return { base: { ref: options.base, mergeBase }, paths: await diffPaths(root, mergeBase) };
}

type ScanAudit = AuditInput & { result?: AuditResult };

/**
 * Runs the audits of one session over `paths` (or the whole repository), recording them rather than storing them, on
 * `ruleCatalog` when the repository lists its packs, else the installed packs. When there was something to scan and
 * no audit ran, `unaudited` says why for each checkout the scan meant to audit.
 */
async function runScanAudits(
  databasePath: string, root: string, sessionId: string, paths: readonly string[] | null, ruleCatalog: RuleCatalog | undefined,
): Promise<{ audits: ScanAudit[]; unaudited: ScanFailure[]; notRun: ScanNotRun[] }> {
  const audits: ScanAudit[] = [];
  const recorder: AuditRecorder = {
    start(input) { audits.push({ ...input, paths: [...input.paths] }); return String(audits.length - 1); },
    finish(auditId, result) { audits[Number(auditId)]!.result = result; },
    // Progress is not a result: an audit that never finishes stays `interrupted`, and the scan fails.
    progress(auditId, result) { audits[Number(auditId)]!.result = { status: "interrupted", ...result }; },
    interrupt() {},
  };
  // The scan's packs are its own (`scan-packs.ts`, `--pack`): the working tree's packs.json never adds to them.
  const catalogs = new CheckoutCatalogs(databasePath, { listedPacks: false, ...ruleCatalog === undefined ? {} : { ruleCatalog } });
  const owners = new CheckoutOwners();
  const start = startingCheckout(owners, root).checkoutRoot;
  const router = new CheckoutCodeRuleRouter({
    sessionRoot: root,
    startingCheckout: start,
    owners,
    catalogs,
    steerDelivery: { requestSteer: async () => undefined },
    audits: recorder,
    followGitignore: catalogs.followsGitignore(root),
    // No `editCheckWaitMs`: a scan makes no edits, so its checkouts' `.rerail` rules open no resident session; its
    // audits run them as a scan's runs do (`CheckoutRerailRuns.beginAudit`).
  });
  try {
    await router.openWorkspace(sessionId);
    if (paths === null) await router.audit(sessionId, { scope: "repository", mode: "log" });
    else if (paths.length > 0) await router.audit(sessionId, { scope: "touched-files", mode: "log", paths: [...paths] });
    const nothingRan = audits.length === 0 && paths?.length !== 0;
    return { audits, unaudited: nothingRan ? unauditedCheckouts(router, catalogs, start, paths) : [], notRun: rulesNotRun(catalogs, start, audits) };
  } finally {
    await router.close();
    catalogs.close();
  }
}

/**
 * The rules on that this Rerail does not run in the checkout the scan starts in and in each other checkout it audited (a
 * submodule's own, say), each named once.
 */
function rulesNotRun(catalogs: CheckoutCatalogs, start: string, audits: readonly ScanAudit[]): ScanNotRun[] {
  const notRun = new Map<string, ScanNotRun>();
  for (const checkout of new Set([start, ...audits.map(audit => audit.workspaceRoot)])) {
    for (const { ruleId, reason, code } of catalogs.catalog(checkout).quarantined()) {
      if (code === READS_LEFT_OUT_TOKEN_CODE && !notRun.has(ruleId)) notRun.set(ruleId, { ruleId, reason });
    }
  }
  return [...notRun.values()].sort((left, right) => left.ruleId.localeCompare(right.ruleId));
}

/**
 * A `checkout-not-audited` failure for each checkout a scan that ran no audit meant to audit: the one it starts in, or
 * those that own `paths` (a submodule's own, say), each with why the router runs no rules there.
 */
function unauditedCheckouts(router: CheckoutCodeRuleRouter, catalogs: CheckoutCatalogs, start: string, paths: readonly string[] | null): ScanFailure[] {
  const owners = (paths ?? []).map(path => router.sourceRoot(path)).filter((owner): owner is string => owner !== undefined);
  const checkouts = owners.length === 0 ? [start] : [...new Set(owners)].sort((left, right) => left.localeCompare(right));
  return checkouts.map(checkout => notAudited(checkout, router.whyNoRules(checkout), catalogs));
}

/** Why the router runs no rules in a checkout, as that checkout's eligibility says. */
const NO_RULES_BECAUSE: Record<Exclude<CheckoutEligibility, "ok">, (checkout: string) => string> = {
  unrecorded: checkout => `Rerail has no record of ${checkout}`,
  stopped: checkout => `Rerail is stopped in ${checkout}`,
  "not-set-up": checkout => `Rerail is not set up in ${checkout}'s repository`,
};

/** Why no rules run in a checkout recorded where no person accepted it into its repository ({@link CheckoutCatalogs.unaccepted}). */
const unacceptedBecause = (checkout: string): string =>
  `no person accepted ${checkout} into the repository it is recorded under, so Rerail checks nothing there until a person runs rerail start there, in a terminal of their own`;

/** The failure that stands for a checkout a scan meant to audit and did not, so no rules ran there. */
function notAudited(checkout: string, why: ReturnType<CheckoutCodeRuleRouter["whyNoRules"]>, catalogs: CheckoutCatalogs): ScanFailure {
  const reason = why === undefined ? "Rerail runs in it, but no audit started"
    : why.eligibility === "unrecorded" && catalogs.unaccepted(why.checkoutRoot) ? unacceptedBecause(why.checkoutRoot)
      : NO_RULES_BECAUSE[why.eligibility](why.checkoutRoot);
  return { code: "checkout-not-audited", message: `${checkout} was not audited, so no rules ran: ${reason}`, path: null, ruleId: null };
}

function scanRules(audits: readonly ScanAudit[], refRuleIds: ReadonlySet<string>, rulesRef: string | undefined): Map<string, ScanRule> {
  const rules = new Map<string, ScanRule>();
  for (const audit of audits)
    for (const provenance of audit.ruleProvenance ?? []) if (!rules.has(provenance.ruleId)) rules.set(provenance.ruleId, ruleOf(provenance, refRuleIds, rulesRef));
  return rules;
}

function scanSourceReader(root: string): (path: string) => Buffer | undefined {
  const sources = new Map<string, Buffer | undefined>();
  return (path: string): Buffer | undefined => {
    if (!sources.has(path)) {
      try { sources.set(path, readFileSync(join(root, path))); } catch { sources.set(path, undefined); }
    }
    return sources.get(path);
  };
}

function scanViolations(audits: readonly ScanAudit[], rules: ReadonlyMap<string, ScanRule>, root: string): ScanViolation[] {
  const readSource = scanSourceReader(root);
  const violations = audits.flatMap(audit => audit.result?.violations ?? []).map((violation): ScanViolation => ({
    ruleId: violation.ruleId,
    payloadHash: rules.get(violation.ruleId)?.payloadHash ?? null,
    mode: "log",
    code: violation.code,
    clauseId: violation.clauseId,
    path: violation.path ?? null,
    start: violation.span === undefined ? null : position(violation.span.startLine, violation.span.startColumn),
    end: violation.span === undefined ? null : position(violation.span.endLine, violation.span.endColumn),
    message: violation.message,
    fingerprint: violationFingerprint(violation, readSource),
  }));
  // Identical matches of one rule in one file share a text: the second and later take their ordinal too, in the
  // engine's report order, so every finding of a scan has its own fingerprint.
  const seen = new Map<string, number>();
  for (const violation of violations) {
    const count = seen.get(violation.fingerprint) ?? 0;
    seen.set(violation.fingerprint, count + 1);
    if (count > 0) violation.fingerprint = createHash("sha256").update(`${violation.fingerprint}\0${count}`).digest("hex").slice(0, 32);
  }
  return violations;
}

function auditFailures(audits: readonly ScanAudit[]): ScanFailure[] {
  return audits.flatMap(audit => audit.result?.failures ?? []).map((failure): ScanFailure => ({
    code: failure.code,
    message: failure.message,
    path: failure.path ?? null,
    ruleId: failure.ruleId ?? null,
  }));
}

/**
 * Whether the scan audited what it had to, whether it completed, and its failures after the rules the ref left out. A
 * scan with something to scan that ran no audit failed, and its `unaudited` failures say why.
 */
function scanOutcome(
  audits: readonly ScanAudit[], unaudited: readonly ScanFailure[], skipped: readonly ScanFailure[],
): { audited: boolean; completed: boolean; failures: ScanFailure[] } {
  const audited = unaudited.length === 0;
  const failures = [...skipped, ...auditFailures(audits), ...unaudited];
  return { audited, completed: audited && audits.every(audit => audit.result?.status === "completed"), failures };
}

function scanRulesSource(rulesRef: string | undefined, useHome: boolean): ScanReport["rulesSource"] {
  if (rulesRef !== undefined) return { kind: "ref", ref: rulesRef };
  return useHome ? { kind: "home" } : { kind: "worktree" };
}

/** The home's packs that `rules` came from, for a scan that ran the home's configuration or `--pack`. */
function homePacks(rules: ReadonlyMap<string, ScanRule>): ScanPack[] {
  const ids = new Set([...rules.values()].flatMap(rule => rule.source.packId === null || rule.source.packId === WORKTREE_PACK_ID ? [] : [rule.source.packId]));
  const installed = loadRuleCatalog();
  return [...ids].sort().flatMap(id => {
    const pack = installed.packs.get(id);
    return pack === undefined ? [] : [{ id, packageName: pack.packageName, version: pack.version, from: "home" as const }];
  });
}

/** Normalized POSIX directory path (`.` for root, no leading `./` or trailing `/`), or undefined if empty. */
function normalizeWalkDir(path: string): string | undefined {
  const slashed = path.replace(/\\/gu, "/");
  if (slashed.length === 0) return undefined;
  const normalized = posix.normalize(slashed).replace(/^\.\//u, "").replace(/\/+$/u, "");
  return normalized.length === 0 ? "." : normalized;
}

const walkDirDepth = (dir: string): number => (dir === "." ? 0 : dir.split("/").length);

/** Non-symlink directories in `paths` under `root`, deepest first so an explicit subfolder overrides a parent walk. */
function walkedSubdirectories(root: string, paths: readonly string[]): string[] {
  const normalized = paths.flatMap(path => {
    const dir = normalizeWalkDir(path);
    if (dir === undefined) return [];
    try { return lstatSync(join(root, dir)).isDirectory() ? [dir] : []; } catch { return []; }
  });
  return [...new Set(normalized)].sort((left, right) => walkDirDepth(right) - walkDirDepth(left));
}

/**
 * The first built-in ignored folder in `file` at or below `fromSegment`, or undefined when none is named (version
 * control and `.rerail` hold no project code, so they are skipped without being named).
 */
function skippedFolderOfFile(file: string, fromSegment: number): { path: string; name: string } | undefined {
  const segments = file.split("/");
  for (let index = fromSegment; index < segments.length - 1; index += 1) {
    const name = segments[index]!;
    if (!IGNORED_DIRECTORIES.has(name)) continue;
    return UNNAMED_IGNORED_DIRECTORIES.has(name) ? undefined : { path: segments.slice(0, index + 1).join("/"), name };
  }
  return undefined;
}

/**
 * Segment index where a directory walk checks entries for `file`: `0` for a whole-repository scan (`dirs === null`),
 * the deepest matching walked directory's depth when `file` sits below one of `dirs` (`.`, depth 0, matched last), or
 * undefined outside walked directories.
 */
function walkStartSegment(file: string, dirs: readonly string[] | null): number | undefined {
  if (dirs === null) return 0;
  for (const dir of dirs) {
    if (dir === ".") return 0;
    if (file.startsWith(`${dir}/`)) return dir.split("/").length;
  }
  return undefined;
}

/** Increments the skipped-folder file count for `file` when a walk over `dirs` skips one of its parent folders. */
function recordSkippedFile(file: string, dirs: readonly string[] | null, counts: Map<string, { name: string; fileCount: number }>): void {
  const start = walkStartSegment(file, dirs);
  const found = start === undefined ? undefined : skippedFolderOfFile(file, start);
  if (found === undefined) return;
  const existing = counts.get(found.path);
  if (existing === undefined) counts.set(found.path, { name: found.name, fileCount: 1 });
  else existing.fileCount += 1;
}

/** Whether `nestedPrefix` (ending in `/`) overlaps the walked area `dirs` (`null`: whole checkout). */
function nestedRepoOverlapsWalk(nestedPrefix: string, dirs: readonly string[] | null): boolean {
  if (dirs === null) return true;
  return dirs.some(dir => dir === "." || `${dir}/`.startsWith(nestedPrefix) || nestedPrefix.startsWith(`${dir}/`));
}

/** Whether `absolute` is a real (non-symlink) directory holding a `.git` entry of its own. */
function isNestedGitDirectory(absolute: string): boolean {
  try {
    return lstatSync(absolute).isDirectory() && existsSync(join(absolute, ".git"));
  } catch {
    return false;
  }
}

/** Whether an untracked nested-repo entry (`path/`) inside `root` should be listed for skipped folders under `dirs`. */
function shouldExpandNestedRepo(root: string, file: string, dirs: readonly string[] | null, visited: ReadonlySet<string>): boolean {
  if (visited.has(file) || !nestedRepoOverlapsWalk(file, dirs)) return false;
  const start = walkStartSegment(file, dirs);
  if (start !== undefined && skippedFolderOfFile(file, start) !== undefined) return false;
  return isNestedGitDirectory(join(root, file.slice(0, -1)));
}

/**
 * Expands untracked nested Git repositories (`path/`) inside the walked area with `listGitWorktreeFiles` and prefixes
 * their paths, so skipped folders inside walked nested repositories are reported too.
 */
function expandNestedWorktreeFiles(root: string, files: readonly string[], dirs: readonly string[] | null): string[] {
  const expanded: string[] = [];
  const pending = [...files];
  const visited = new Set<string>();
  while (pending.length > 0) {
    const file = pending.pop()!;
    if (!file.endsWith("/") || !shouldExpandNestedRepo(root, file, dirs, visited)) {
      expanded.push(file);
      continue;
    }
    visited.add(file);
    const inner = listGitWorktreeFiles(join(root, file.slice(0, -1)));
    if (inner === undefined) expanded.push(file);
    else for (const entry of inner) pending.push(`${file}${entry}`);
  }
  return expanded;
}

/**
 * Folders in `root` whose non-ignored files a repository walk skips because their name is in `IGNORED_DIRECTORIES`
 * (excluding VCS and `.rerail`). Best-effort: empty when Git does not answer, and a nested checkout under a skipped
 * folder counts as one entry. File-only scans (`--scope git-diff` or `--path <file>`) do not walk folders, so they
 * report none unless a directory was passed via `--path`.
 */
function skippedScanFolders(root: string, paths: readonly string[] | null, audited: boolean): ScanSkippedFolder[] {
  if (!audited) return [];
  const dirs = paths === null ? null : walkedSubdirectories(root, paths);
  if (dirs !== null && dirs.length === 0) return [];
  const counts = new Map<string, { name: string; fileCount: number }>();
  const files = expandNestedWorktreeFiles(root, listGitWorktreeFiles(root) ?? [], dirs);
  for (const file of files) recordSkippedFile(file, dirs, counts);
  return [...counts]
    .sort(([left], [right]) => compareDeterministicStrings(left, right))
    .map(([path, { name, fileCount }]) => ({ path, fileCount, reason: `Rerail skips folders named ${name}` }));
}

/** Runs the scan in its scratch folder and reports it: the scan's own database, always, with the home's only read and closed before the scan runs. */
async function scanReport(
  scratch: string, options: HeadlessScanOptions,
  { root, home, useHome, packs, declared, scanId, startedAt }: {
    root: string; home: RerailDatabase | undefined; useHome: boolean; packs: readonly string[]; declared: DeclaredPacks | undefined; scanId: string; startedAt: number;
  },
): Promise<ScanReport> {
  const databasePath = join(scratch, "rerail.sqlite");
  const declaredPacks: DeclaredScanPacks | undefined = declared === undefined ? undefined : await declaredScanPacks(root, declared, scratch, options.packStore);
  const catalog = declaredPacks?.catalog ?? loadRuleCatalog();
  const refRules = options.rulesRef === undefined ? undefined : await rulesAtRef(root, options.rulesRef, scratch, catalog);
  let refRuleIds: Set<string>;
  try {
    const attached = declaredPacks?.attachments ?? packs.map(packId => ({ packId, folder: "" }));
    refRuleIds = prepareScratchDatabase(databasePath, root, home, useHome, attached, declaredPacks?.ruleConfigs ?? [], refRules, options.ruleDocuments, catalog);
  } finally {
    home?.$client.close();
  }
  const repository = repositoryOf(databasePath, root);
  const { base, paths } = await scanTarget(options, root);
  const { audits, unaudited, notRun } = await runScanAudits(databasePath, root, `scan-${scanId}`, paths, declaredPacks?.catalog);
  const rules = scanRules(audits, refRuleIds, options.rulesRef);
  const violations = scanViolations(audits, rules, root);
  const { audited, completed, failures } = scanOutcome(audits, unaudited, refRules?.skipped ?? []);
  const skippedFolders = skippedScanFolders(root, paths, audited);
  return {
    schema: SCAN_SCHEMA,
    scanId,
    tool: { name: "rerail", version: options.version },
    startedAt,
    finishedAt: Date.now(),
    repository,
    checkout: {
      path: root,
      head: gitMaybe(root, ["rev-parse", "--verify", "--quiet", "HEAD"], "read-head"),
      ref: gitMaybe(root, ["symbolic-ref", "--quiet", "HEAD"], "read-head"),
    },
    scope: options.scope,
    base,
    paths,
    rulesSource: audited ? scanRulesSource(options.rulesRef, useHome) : null,
    packs: declaredPacks === undefined ? homePacks(rules) : [...declaredPacks.packs],
    status: completed ? "completed" : "failed",
    rules: [...rules.values()].sort((left, right) => left.ruleId.localeCompare(right.ruleId)),
    violations,
    failures,
    notRun,
    skippedFolders,
    summary: { violations: violations.length, failures: failures.length },
  };
}

/** Runs one headless scan. Throws on bad input (not a checkout, unknown ref); an audit that fails is `status: "failed"`. */
export async function runHeadlessScan(options: HeadlessScanOptions): Promise<ScanReport> {
  const startedAt = Date.now();
  const scanId = randomUUID();
  const root = scanRoot(options);
  const homeDatabase = options.databasePath ?? defaultRerailDatabasePath();
  // `--pack` replaces the declared packs: the file is not read, and the scan runs the home's installed version of each.
  const declared = options.packs.length > 0 ? undefined : await declaredPacksOf(root, options.rulesRef);
  const packs = installedPackIds(options.packs);
  const home = openHomeDatabase(homeDatabase);
  const useHome = declared === undefined && homeIsScanConfiguration(options, home, root, packs);
  return withScanScratch(home, scratch => scanReport(scratch, options, { root, home, useHome, packs, declared, scanId, startedAt }));
}

/** One line per skipped folder (up to `MAX_DESCRIBED_SKIPPED_FOLDERS`, with a `+N more` line if capped). */
function describeSkippedFolders(skippedFolders: readonly ScanSkippedFolder[]): string[] {
  const lines = skippedFolders.slice(0, MAX_DESCRIBED_SKIPPED_FOLDERS).map(({ path, fileCount, reason }) => {
    const files = `${fileCount} ${fileCount === 1 ? "file" : "files"}`;
    return `skipped folder ${clean(path)}/ (${files}): ${clean(reason)}`;
  });
  const extra = skippedFolders.length - MAX_DESCRIBED_SKIPPED_FOLDERS;
  if (extra > 0) lines.push(`skipped folders: +${extra} more (pass --json to list all)`);
  return lines;
}

/** One line per violation, failure, rule on that does not run and skipped folder, then a summary: the text `rerail scan` prints without `--json`. */
export function describeScan(report: ScanReport): string {
  const lines = report.violations.map(violation => {
    const at = violation.path === null ? "" : `${violation.path}${violation.start === null ? "" : `:${violation.start.line}:${violation.start.column}`} `;
    return `${at}[${violation.ruleId}] ${violation.message}`;
  });
  for (const failure of report.failures) lines.push(`failure ${failure.code}${failure.path === null ? "" : ` ${failure.path}`}: ${failure.message}`);
  // A pack's name, in the reason, is what its pack.json says: no control characters reach the terminal.
  for (const { ruleId, reason } of report.notRun) lines.push(`not run [${clean(ruleId)}]: ${clean(reason)}`);
  lines.push(...describeSkippedFolders(report.skippedFolders));
  const scope = report.scope === "git-diff" ? `git-diff${report.base === null ? "" : ` against ${report.base.ref}`}` : "repository";
  lines.push(`Scan ${report.status}: ${report.repository.displayName} (${scope}), ${report.rules.length} rules, ${report.summary.violations} violations, ${report.summary.failures} failures`);
  return lines.join("\n");
}
