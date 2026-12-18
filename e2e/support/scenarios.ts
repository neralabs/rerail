/**
 * The dashboard's browser-test scenarios: each builds a throwaway Rerail home, Git checkouts and database under one
 * folder, written through the product's own stores (checkout registry, set-up, attachments, settings, library,
 * session and audit stores, Merge Assist's service and conflict store), at instants before the seed clock
 * ({@link SEED_NOW} unless the caller passes another). Run by `seed-scenario.ts` in a process of its own: the stores
 * that stamp rows with `Date.now()` (audits, steer receipts) are given the seed clock there.
 */
import { spawnSync } from "node:child_process";
import { copyFileSync, cpSync, mkdirSync, readFileSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import {
  type Conflict,
  type ConflictSide,
  addAttachment,
  type AuditInput,
  type CheckoutContext,
  checkoutStatus,
  type CodeRule,
  type CodeRuleViolation,
  type EffectiveRule,
  installedPacksPrefix,
  libraryRules,
  listRepositories,
  listRepositoryRules,
  loadRuleCatalog,
  openRerailDatabase,
  PACK_REFRESH_FOLDER,
  type RerailDatabase,
  type RerailHost,
  type RuleCatalog,
  type RuleMode,
  recordCheckout,
  type RerailRule,
  ruleKindOf,
  rulePackPackageName,
  runningCoreVersion,
  setRuleSetting,
  setUpRepository,
  SqliteAuditStore,
  steerFeedback,
  type StoredLibraryDocument,
  upsertLibraryRule,
} from "../../src/engine/index.js";
import { createMergeAssistService, type GithubClient, setRepositoryStarted, SqliteSessionStore, type StoredConflict, writeConflicts } from "../../src/runtime/index.js";
import {
  DAY, HOSTILE_TEXT, HOUR, MINUTE, OPEN_CONFLICT_ID, OPEN_PR_URL, OTHER_REPOSITORY_URL, SCRIPT_URL, SEED_NOW,
  type ScenarioManifest, type ScenarioName, type ScenarioRepository,
} from "./scenario-manifest.js";

const REPOSITORY_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const HOSTS: readonly RerailHost[] = ["claude-code", "codex", "cursor"];

type RuleSetting = Parameters<typeof setRuleSetting>[1];

/** Runs `action` with `Date.now()` answering `time`: the stores that take no clock stamp their rows with it. */
function atTime<T>(time: number, action: () => T): T {
  const realNow = Date.now;
  Date.now = () => time;
  try {
    return action();
  } finally {
    Date.now = realNow;
  }
}

// ---------------------------------------------------------------------------------------------------------------
// Checkouts and installed packs

interface CheckoutSpec {
  readonly folder: string;
  readonly remote: string;
  readonly files: Readonly<Record<string, string>>;
}

const STOREFRONT_FILES: Readonly<Record<string, string>> = {
  "package.json": `${JSON.stringify({
    name: "storefront",
    private: true,
    // No `vue` dependency and no `.vue` file: the installed vue pack would be recommended for it.
    dependencies: { react: "19.1.0" },
    devDependencies: { typescript: "5.9.3" },
  }, null, 2)}\n`,
  "src/cart/cart.ts": "export function total(prices: number[]): number {\n  return prices.reduce((sum, price) => sum + price, 0);\n}\n",
  "src/checkout/payment.ts": "export async function pay(amount: number): Promise<void> {\n  console.log('paying', amount);\n}\n",
  "src/api/client.ts": "export async function products(): Promise<unknown> {\n  return (await fetch('/api/products')).json();\n}\n",
  "src/components/product-card.tsx": "export function ProductCard({ name }: { name: string }) {\n  return <article>{name}</article>;\n}\n",
  "scripts/seed.js": "console.log('seeding');\n",
};

const STOREFRONT: CheckoutSpec = { folder: "storefront", remote: "https://github.com/acme/storefront.git", files: STOREFRONT_FILES };

const BILLING: CheckoutSpec = {
  folder: "billing",
  remote: "https://github.com/acme/billing.git",
  files: {
    "package.json": `${JSON.stringify({ name: "billing", private: true, devDependencies: { typescript: "5.9.3" } }, null, 2)}\n`,
    "src/invoice.ts": "export const currency = 'EUR';\n",
    "jobs/reconcile.py": "def reconcile(rows):\n    return [row for row in rows if row]\n",
  },
};

const DOCS_SITE: CheckoutSpec = {
  folder: "docs-site",
  remote: "git@github.com:acme/docs-site.git",
  files: { "README.md": "# Docs site\n", "docs/index.md": "# Welcome\n" },
};

/** A Git checkout with an `origin` remote and the given files; no commit is needed for Rerail to record it. */
function createCheckout(reposRoot: string, spec: CheckoutSpec, gitEnvironment: NodeJS.ProcessEnv): string {
  const checkout = join(reposRoot, spec.folder);
  for (const [path, text] of Object.entries(spec.files)) {
    mkdirSync(dirname(join(checkout, path)), { recursive: true });
    writeFileSync(join(checkout, path), text);
  }
  for (const args of [["init", "-q", "-b", "main"], ["remote", "add", "origin", spec.remote]]) {
    const result = spawnSync("git", args, { cwd: checkout, env: gitEnvironment, encoding: "utf8" });
    if (result.status !== 0) throw new Error(`git ${args.join(" ")} failed in ${checkout}: ${result.stderr}`);
  }
  return checkout;
}

/**
 * Installs this repository's `packs/<id>` into the scenario home as `rerail packs add <id>` does from the registry: the
 * package in the prefix's `node_modules` (here a link to the folder) and its version in the prefix's `package.json`, so
 * each loads as Rerail's own pack rather than one installed from a folder. The pack of a `packCopy` is a copy instead,
 * with one rule as the JSON rule it was ({@link writePackCopy}).
 */
function installPacks(home: string, packIds: readonly string[], packCopy?: PackCopy): void {
  const prefix = installedPacksPrefix(home);
  const scope = join(prefix, "node_modules", "@neralabs");
  mkdirSync(scope, { recursive: true });
  const dependencies: Record<string, string> = {};
  for (const id of packIds) {
    const folder = join(REPOSITORY_ROOT, "packs", id);
    const installed = join(scope, `rerail-pack-${id}`);
    if (packCopy?.packId === id) writePackCopy(folder, installed, packCopy);
    else symlinkSync(folder, installed, process.platform === "win32" ? "junction" : "dir");
    dependencies[rulePackPackageName(id)] = (JSON.parse(readFileSync(join(folder, "package.json"), "utf8")) as { version: string }).version;
  }
  writeFileSync(join(prefix, "package.json"), `${JSON.stringify({ dependencies }, null, 2)}\n`);
  // Scenarios seed this repository's current packs for the running core, so first-use pack refresh is already satisfied.
  const coreVersion = runningCoreVersion();
  const refreshFolder = join(home, PACK_REFRESH_FOLDER);
  mkdirSync(refreshFolder, { recursive: true });
  writeFileSync(join(refreshFolder, `${encodeURIComponent(coreVersion)}.json`), `${JSON.stringify({ coreVersion, refreshedAt: SEED_NOW }, null, 2)}\n`);
}

/**
 * A pack rule a scenario installs as the JSON code rule its pack shipped before it was written in `.rerail` (its
 * original, pinned at docs/rule-syntax/packs/<pack>/originals/), and, with `olderToken`, as a version published for an
 * earlier Rerail wrote it.
 */
interface PackCopy {
  readonly packId: string;
  readonly ruleId: string;
  readonly olderToken: boolean;
}

const PACK_COPIES: Partial<Record<ScenarioName, PackCopy>> = {
  "pack-rule-not-running": { packId: "complexity", ruleId: "complexity-cyclomatic-python", olderToken: true },
};

/**
 * Writes to `copy` the pack in `source` with rule `ruleId` as its JSON original in place of its `.rerail` document.
 * Returns the JSON document's path.
 */
function writeJsonRulePack(source: string, copy: string, { packId, ruleId }: PackCopy): string {
  for (const entry of ["pack.json", "package.json", "rules"]) cpSync(join(source, entry), join(copy, entry), { recursive: true });
  const manifest = join(copy, "pack.json");
  const pack = JSON.parse(readFileSync(manifest, "utf8")) as { rules: { id: string; document: string }[] };
  const rule = pack.rules.find(entry => entry.id === ruleId);
  if (rule === undefined) throw new Error(`pack ${packId} has no rule ${ruleId}`);
  rmSync(join(copy, rule.document));
  rule.document = `rules/${ruleId}.json`;
  copyFileSync(join(REPOSITORY_ROOT, "docs", "rule-syntax", "packs", packId, "originals", `${ruleId}.json`), join(copy, rule.document));
  writeFileSync(manifest, JSON.stringify(pack));
  return join(copy, rule.document);
}

/**
 * Writes to `copy` the pack in `source` with the rule of `packCopy` as its JSON original. An `olderToken` rule asks for
 * the `print` token of Python 2's `print >>f, x`, which a print statement implies and parsed files now leave out:
 * Rerail loads the pack and keeps that rule, switched on, without running it (as `withOlderTokenRule` in
 * test/support/installed-packs.ts).
 */
function writePackCopy(source: string, copy: string, packCopy: PackCopy): void {
  const path = writeJsonRulePack(source, copy, packCopy);
  if (!packCopy.olderToken) return;
  const document = JSON.parse(readFileSync(path, "utf8")) as Record<string, unknown>;
  writeFileSync(path, JSON.stringify({
    ...document,
    clauses: [{
      id: "print-token",
      violation: { anchor: "witness.start", code: "PRINT", message: "never" },
      forbid: { ast: { language: "python", rule: { regex: "^print$", inside: { kind: "print_statement" } } } },
    }],
  }));
}

/**
 * Every pack a scenario adds is installed, plus two nobody adds, so the catalog offers packs not added: python, and
 * vue, a framework pack (the others are language packs) that matches nothing in the scenario checkouts (no `.vue`
 * file) and loads on the core this checkout builds (next's range starts at a core not released yet). ci.yml's e2e
 * filter names each one (`npm run check:ci-paths` fails when it misses one).
 */
const INSTALLED_PACKS = ["complexity", "javascript", "python", "typescript", "vue"] as const;

// ---------------------------------------------------------------------------------------------------------------
// Rules created by you

function regexRule(id: string, mode: RuleMode, description: string, pattern: string, code: string, message: string): CodeRule {
  return {
    format: "rerail.policy/v1",
    id,
    revision: 1,
    mode,
    description,
    scope: { include: ["src/**/*.ts", "src/**/*.tsx"], exclude: [] },
    clauses: [{
      id: "match",
      forbid: { regex: { source: "file.content", pattern } },
      violation: { anchor: "witness.span", code, message },
    }],
  };
}

const MONEY_AS_CENTS = regexRule(
  "storefront-money-as-cents",
  "block",
  "Prices are integer cents end to end; parsing them as floats loses cents on every round trip.",
  "parseFloat\\(",
  "STOREFRONT-MONEY",
  "Keep money in integer cents; parseFloat rounds prices.",
);

const NO_RAW_FETCH = regexRule(
  "storefront-no-raw-fetch",
  "steer",
  "Storefront calls its API through the generated client so the OpenAPI schema stays the contract.",
  "fetch\\(\\s*[\"'`]/api/",
  "STOREFRONT-FETCH",
  "Call the API through the generated client in src/api/generated.",
);

// ---------------------------------------------------------------------------------------------------------------
// History: sessions, audits and steer receipts

/** How many violations of `ruleId` session `index` (0-based, oldest first), `daysAgo` days before today, records. */
interface RuleSchedule {
  readonly ruleId: string;
  readonly count: (index: number, daysAgo: number) => number;
}

/** A steer the coding agent declined, and the line it recorded with `rerail feedback` a minute after the steer. */
interface Decline {
  /** The session's index in its repository's plan (0-based, oldest first). */
  readonly index: number;
  readonly ruleId: string;
  readonly reason: string;
}

interface SessionPlan {
  readonly sessionId: string;
  readonly host: RerailHost;
  readonly startedAt: number;
  /** `null`: still open. */
  readonly endedAt: number | null;
  readonly index: number;
  readonly daysAgo: number;
}

/** A place a session's turn end could not check, as its walk records it. */
type WalkGap = Parameters<SqliteSessionStore["recordDiscoveryGap"]>[1];
const OVERSIZE = "Source exceeds 1000000 byte policy limit";
/** What the oldest `mature` session's turn end could not check: a folder, a file too large to read, another worktree's folder. */
const OLDEST_SESSION_WALK_GAPS: readonly WalkGap[] = [
  { boundary: "turn", path: "src/vendor/locked", reason: "EACCES: permission denied, opendir '/work/storefront/src/vendor/locked'", key: JSON.stringify(["src/vendor/locked", "EACCES"]) },
  { boundary: "turn", path: "data/catalog.json", reason: OVERSIZE, key: JSON.stringify(["data/catalog.json", OVERSIZE]) },
  {
    boundary: "turn", path: "../storefront-hotfix/src/cache", reason: "EACCES: permission denied, opendir '/work/storefront-hotfix/src/cache'",
    key: JSON.stringify(["../storefront-hotfix/src/cache", "EACCES"]),
  },
];

/**
 * In `mature`, a step for each of `OLDEST_SESSION_WALK_GAPS`, recorded at the oldest session's turn end, six minutes after
 * it starts (`recordSession`); none in another scenario.
 */
function walkGapSteps(scenario: ScenarioName, context: HistoryContext, plans: readonly SessionPlan[]): Array<{ at: number; run: () => void }> {
  const oldest = plans.find(plan => plan.index === 0);
  if (scenario !== "mature" || oldest === undefined) return [];
  const at = oldest.startedAt + 6 * MINUTE;
  const session = { host: oldest.host, sessionId: oldest.sessionId, cwd: context.checkoutPath };
  return OLDEST_SESSION_WALK_GAPS.map(gap => ({ at, run: () => atTime(at, () => context.sessions.recordDiscoveryGap(session, gap)) }));
}

/** A repository change at an instant: set-up, a setting, a new library rule, a stop. */
interface Change {
  readonly at: number;
  readonly apply: (db: RerailDatabase, repositoryKey: string, at: number) => void;
}

const PROMPTS = [
  "Add a discount code field to the cart.",
  "Fix the rounding in the order total.",
  "Show the delivery estimate on the product card.",
  "Refactor the payment step into its own module.",
  "Make the checkout page load faster.",
  "Add tests for the cart reducer.",
];

const TOUCHED_FILES = ["src/cart/cart.ts", "src/checkout/payment.ts", "src/api/client.ts", "src/components/product-card.tsx"];

/** `days` days before the seed day, at `hour` of it (fractions are minutes). */
type DayAt = (days: number, hour: number) => number;

/** At {@link SEED_NOW} the seed day starts at UTC midnight; another clock keeps the same distance to its day's start. */
function dayClock(now: number): DayAt {
  const dayStart = now - (SEED_NOW % DAY);
  return (days, hour) => dayStart - days * DAY + Math.round(hour * HOUR);
}

/**
 * One session per entry of `days` (days before today, oldest first), each at a distinct hour of its day; `today` gives
 * today's sessions their start hours instead (a fraction is minutes), and the last session of the plan is left open
 * when `openLast`.
 */
function sessionPlans(dayAt: DayAt, prefix: string, days: readonly number[], today: readonly number[], openLast: boolean): SessionPlan[] {
  let todayIndex = 0;
  return days.map((daysAgo, index) => {
    const hour = daysAgo === 0 ? today[todayIndex++] ?? 9 : 9 + ((index * 5) % 8);
    const startedAt = dayAt(daysAgo, hour);
    const host = HOSTS[index % HOSTS.length]!;
    const open = openLast && index === days.length - 1;
    return {
      sessionId: `${prefix}-${String(index + 1).padStart(2, "0")}-${host}`,
      host,
      startedAt,
      endedAt: open ? null : startedAt + (25 + ((index * 7) % 45)) * MINUTE,
      index,
      daysAgo,
    };
  });
}

/** What a `.rerail` rule's finding reports: its first `.violation` (a finding's clause), its first code, its description. */
function rerailReportingClause(rule: RerailRule): { clauseId: string; code: string; message: string } {
  return { clauseId: rule.violations[0]?.name ?? "violation", code: rule.codes[0] ?? rule.id, message: rule.description ?? rule.id };
}

/**
 * The reporting clause of a code rule: the first clause with a `violation`, for the id, code and message it reports (a
 * `.rerail` rule's, {@link rerailReportingClause}).
 */
function reportingClause(rule: EffectiveRule): { clauseId: string; code: string; message: string } {
  if (rule.document.kind === "rerail") return rerailReportingClause(rule.document.rule);
  const document = rule.document.rule as unknown as {
    description?: unknown;
    clauses?: readonly { id?: unknown; violation?: { code?: unknown; message?: unknown } }[];
  };
  const clause = document.clauses?.find(entry => entry.violation !== undefined);
  const description = typeof document.description === "string" ? document.description : rule.document.rule.id;
  return {
    clauseId: typeof clause?.id === "string" ? clause.id : "clause",
    code: typeof clause?.violation?.code === "string" ? clause.violation.code : rule.document.rule.id,
    message: typeof clause?.violation?.message === "string" ? clause.violation.message : description,
  };
}

interface HistoryContext {
  readonly db: RerailDatabase;
  readonly catalog: RuleCatalog;
  readonly sessions: SqliteSessionStore;
  readonly audits: SqliteAuditStore;
  readonly repositoryKey: string;
  readonly checkoutPath: string;
  /** The seed clock: an open session's latest event is just before it, so the session reads live. */
  readonly now: number;
}

/**
 * Records one session the way a coding agent's hooks do: it opens, a prompt and a write are recorded, the touched file
 * is audited against the rules on in the checkout at that instant (each violation carries the mode its rule had then),
 * the violations of rules on Steer or Block are steered, the agent records why it declined any of `declines` it was
 * steered on, and the session ends, except the open one, which gets a second prompt two minutes before the seed clock
 * so it reads live.
 */
function recordSession(
  context: HistoryContext, plan: SessionPlan, schedules: readonly RuleSchedule[], declines: readonly Decline[], violating: Set<string>,
): void {
  const { sessions, audits, repositoryKey, checkoutPath } = context;
  const session = { host: plan.host, sessionId: plan.sessionId, cwd: checkoutPath };
  const rules = listRepositoryRules(context.db, context.catalog, repositoryKey, { checkoutPath }).rules
    .filter(rule => ruleKindOf(rule.document) === "code" && rule.on);
  const path = TOUCHED_FILES[plan.index % TOUCHED_FILES.length]!;
  const at = (offset: number): number => plan.startedAt + offset;

  sessions.openSession(session, plan.startedAt, repositoryKey);
  sessions.append({ sessionId: plan.sessionId, eventId: `${plan.sessionId}-start`, kind: "session-lifecycle", observedAt: at(0), payload: { type: "session-initialize" } });
  sessions.append({ sessionId: plan.sessionId, eventId: `${plan.sessionId}-prompt`, kind: "user-prompt", observedAt: at(MINUTE), payload: { text: PROMPTS[plan.index % PROMPTS.length] } });
  sessions.append({ sessionId: plan.sessionId, eventId: `${plan.sessionId}-write`, kind: "call", observedAt: at(4 * MINUTE), payload: { toolName: "write", args: { path } } });

  const violations = scheduledViolations(context, plan, schedules, rules, path, violating);
  const provenance = ruleProvenance(rules, repositoryKey, checkoutPath);
  const auditAt = at(5 * MINUTE);
  const auditId = atTime(auditAt, () => audits.start({
    sessionId: plan.sessionId,
    workspaceRoot: checkoutPath,
    scope: "touched-files",
    mode: "steer",
    revision: 1,
    catalogRevision: context.catalog.digest,
    ruleRevisions: provenance.map(({ ruleId, revision }) => ({ ruleId, revision })),
    paths: [path],
    ruleProvenance: provenance,
  }));
  atTime(auditAt + 2_000, () => audits.finish(auditId, { status: "completed", violations }));

  const steered = [...new Set(violations.filter(violation => violation.mode !== "log").map(violation => violation.ruleId))];
  if (steered.length > 0) atTime(auditAt + 3_000, () => sessions.recordSteer(session, `${plan.sessionId}-steer`, steered));
  recordDeclines(context, plan, declines.filter(entry => entry.index === plan.index && steered.includes(entry.ruleId)), auditAt + MINUTE);
  sessions.append({ sessionId: plan.sessionId, eventId: `${plan.sessionId}-turn`, kind: "turn-end", observedAt: at(6 * MINUTE), payload: { turn: 1 } });
  endSession(context, plan);
}

/**
 * The violations `schedules` give session `plan` in `path`, each carrying the mode its rule has at the session's start;
 * every rule that reports one is added to `violating`.
 */
function scheduledViolations(
  context: HistoryContext, plan: SessionPlan, schedules: readonly RuleSchedule[], rules: readonly EffectiveRule[], path: string, violating: Set<string>,
): CodeRuleViolation[] {
  const byId = new Map(rules.map(rule => [rule.document.rule.id, rule]));
  const violations: CodeRuleViolation[] = [];
  for (const schedule of schedules) {
    const count = schedule.count(plan.index, plan.daysAgo);
    if (count === 0) continue;
    const rule = byId.get(schedule.ruleId);
    if (rule === undefined) throw new Error(`${plan.sessionId}: ${schedule.ruleId} is not on in ${context.repositoryKey} at ${new Date(plan.startedAt).toISOString()}`);
    for (let ordinal = 0; ordinal < count; ordinal += 1) violations.push(scheduledViolation(plan, rule, path, ordinal));
    violating.add(schedule.ruleId);
  }
  return violations;
}

/** The `ordinal`th violation of `rule` in session `plan`, on a line of its own in `path`. */
function scheduledViolation(plan: SessionPlan, rule: EffectiveRule, path: string, ordinal: number): CodeRuleViolation {
  const ruleId = rule.document.rule.id;
  const { clauseId, code, message } = reportingClause(rule);
  const line = 3 + plan.index * 4 + ordinal * 2;
  return {
    id: `sha256:${createHash("sha256").update(`${plan.sessionId}\0${ruleId}\0${ordinal}`).digest("hex")}`,
    ruleId,
    clauseId,
    code,
    mode: rule.mode,
    message,
    path,
    span: { startByte: line * 40, endByte: line * 40 + 12, startLine: line, startColumn: 3, endLine: line, endColumn: 15 },
    captures: {},
    variables: {},
  };
}

/** Each rule's provenance as an audit records it: where it is attached and the mode and suppressions it has there. */
function ruleProvenance(rules: readonly EffectiveRule[], repositoryKey: string, checkoutPath: string): NonNullable<AuditInput["ruleProvenance"]> {
  return rules.map(rule => ({
    ruleId: rule.document.rule.id,
    revision: rule.revision,
    payloadHash: rule.payloadHash,
    source: { ...rule.source },
    repositoryKey,
    checkoutPath,
    placement: [{
      folder: rule.attachmentFolder, on: rule.on, mode: rule.mode, onFrom: rule.decidedBy.on, modeFrom: rule.decidedBy.mode,
      suppressions: rule.suppressions, suppressionsFrom: rule.decidedBy.suppressions,
    }],
  }));
}

/** The agent's `rerail feedback` notes on the steers it declined in session `plan`, recorded at `recordedAt`. */
function recordDeclines(context: HistoryContext, plan: SessionPlan, declines: readonly Decline[], recordedAt: number): void {
  for (const decline of declines) {
    context.db.insert(steerFeedback).values({
      id: `${plan.sessionId}-decline-${decline.ruleId}`, ruleId: decline.ruleId, host: plan.host, sessionId: plan.sessionId,
      repositoryId: context.repositoryKey, reason: decline.reason, rerailVersion: "0.0.0-e2e", recordedAt,
    }).run();
  }
}

/**
 * Ends session `plan`, except the open one: it reads a pull request through an MCP server after the audit (so no card
 * is on that call) and gets a second prompt two minutes before the seed clock, so it reads live.
 */
function endSession(context: HistoryContext, plan: SessionPlan): void {
  const { sessions } = context;
  if (plan.endedAt !== null) {
    sessions.closeSession(plan.sessionId, plan.endedAt);
    return;
  }
  sessions.append({
    sessionId: plan.sessionId, eventId: `${plan.sessionId}-mcp`, kind: "call", observedAt: plan.startedAt + 5.5 * MINUTE,
    payload: { toolName: "mcp__github__get_pull_request", toolCallId: `${plan.sessionId}-mcp`, input: { pullNumber: 398 } },
  });
  sessions.append({
    sessionId: plan.sessionId, eventId: `${plan.sessionId}-prompt-2`, kind: "user-prompt", observedAt: context.now - 2 * MINUTE,
    payload: { text: "Now add a test for it." },
  });
}

// ---------------------------------------------------------------------------------------------------------------
// Repositories

interface RepositoryPlan {
  readonly checkout: CheckoutSpec;
  /** When Rerail first recorded the checkout. */
  readonly recordedAt: number;
  readonly changes: readonly Change[];
  readonly sessions: readonly SessionPlan[];
  readonly schedules: readonly RuleSchedule[];
  /** Steers the coding agent declined, with its reasons; none when absent. */
  readonly declines?: readonly Decline[];
  /** Merge Assist turned on by a person, with the checkout's in-flight conflicts; off when absent. */
  readonly mergeAssist?: MergeAssistPlan;
  /** Violations found in a change that held edits from more than one session's agent; none when absent. */
  readonly sharedViolations?: readonly SharedViolation[];
  /** A session whose latest audit failed (e.g. a quarantined custom rule); none when absent. */
  readonly failedAudit?: {
    readonly sessionId: string;
    readonly host: RerailHost;
    readonly at: number;
    readonly ruleId: string;
    readonly message: string;
  };
}

/**
 * A violation of `ruleId` found in a change two or more sessions' agents made (attribution `tie`), ten minutes after
 * the last of them started, and found again by each later check, five minutes apart; each check's steer reaches the
 * sessions in `steered` only. Checking it again adds a finding, not a violation (decision 0793).
 */
interface SharedViolation {
  /** The sessions' indexes in their repository's plan (0-based, oldest first). */
  readonly claimants: readonly number[];
  readonly steered: readonly number[];
  readonly ruleId: string;
  readonly path: string;
  /** How many checks find it; one when absent. */
  readonly checks?: number;
  /** How long after each check the next one runs; five minutes when absent. */
  readonly checkEvery?: number;
  /** A steered session that declines the first check's steer, with its reason; none when absent. */
  readonly declined?: { readonly index: number; readonly reason: string };
}

function sharedViolationSteps(context: HistoryContext, plans: readonly SessionPlan[], shared: readonly SharedViolation[]): Array<{ at: number; run: () => void }> {
  return shared.map(planned => {
    const claimants = planned.claimants.map(index => plans.find(plan => plan.index === index)!);
    const at = Math.max(...claimants.map(plan => plan.startedAt)) + 10 * MINUTE;
    return { at, run: () => {
      for (let check = 0; check < (planned.checks ?? 1); check += 1) recordSharedViolation(context, claimants, planned, at + check * (planned.checkEvery ?? 5 * MINUTE), check);
    } };
  });
}

function recordSharedViolation(context: HistoryContext, claimants: readonly SessionPlan[], planned: SharedViolation, at: number, check: number): void {
  const { audits, sessions, repositoryKey, checkoutPath } = context;
  const rule = listRepositoryRules(context.db, context.catalog, repositoryKey, { checkoutPath }).rules.find(entry => entry.document.rule.id === planned.ruleId);
  if (rule === undefined) throw new Error(`${planned.ruleId} is not on in ${repositoryKey}`);
  const provenance = ruleProvenance([rule], repositoryKey, checkoutPath);
  const auditId = atTime(at, () => audits.start({
    sessionId: claimants[0]!.sessionId,
    workspaceRoot: checkoutPath,
    scope: "touched-files",
    mode: "steer",
    revision: 1,
    catalogRevision: context.catalog.digest,
    ruleRevisions: provenance.map(({ ruleId, revision }) => ({ ruleId, revision })),
    paths: [planned.path],
    ruleProvenance: provenance,
    attribution: "tie",
    claimants: claimants.map(plan => ({ sessionId: plan.sessionId })),
  }));
  const violation = scheduledViolation(claimants[0]!, rule, planned.path, 0);
  atTime(at + 2_000, () => audits.finish(auditId, { status: "completed", violations: [violation] }));
  for (const index of planned.steered) {
    const plan = claimants.find(claimant => claimant.index === index)!;
    const steer = check === 0 ? `${plan.sessionId}-shared-steer` : `${plan.sessionId}-shared-steer-${check}`;
    atTime(at + 3_000, () => sessions.recordSteer({ host: plan.host, sessionId: plan.sessionId, cwd: checkoutPath }, steer, [planned.ruleId]));
    if (check === 0 && planned.declined?.index === index) {
      recordDeclines(context, plan, [{ index, ruleId: planned.ruleId, reason: planned.declined.reason }], at + MINUTE);
    }
  }
}

// ---------------------------------------------------------------------------------------------------------------
// Merge Assist

interface MergeAssistPlan {
  /** When the person turned it on. */
  readonly at: number;
  /** The checkout's conflicts as a detection pass stores them, and the person's dismissals. */
  readonly conflicts: readonly StoredConflict[];
}

const isoAt = (at: number): string => new Date(at).toISOString().replace(/\.\d{3}Z$/u, "Z");

function side(over: Partial<ConflictSide> & Pick<ConflictSide, "label" | "ref" | "author" | "summary">): ConflictSide {
  return { sha: createHash("sha1").update(over.ref).digest("hex"), tip: null, url: null, location: null, hunk: null, ...over };
}

function storedConflict(conflict: Omit<Conflict, "kind" | "status" | "dismissal" | "hook"> & Partial<Pick<Conflict, "dismissal">>, file: string): StoredConflict {
  const dismissal = conflict.dismissal ?? null;
  return {
    conflict: { kind: "overlap", status: dismissal === null ? "open" : "dismissed", hook: null, ...conflict, dismissal },
    files: [file],
    anchor: createHash("sha256").update(conflict.question).digest("hex").slice(0, 16),
  };
}

/**
 * The storefront checkout's conflicts: an overlap with PR #398 in the cart total (their summary and hunk carry
 * {@link HOSTILE_TEXT}), a quiet one in `package-lock.json` with a local branch that names another repository's pull
 * request, a quiet one in `CHANGELOG.md` with PR #402 whose URL is a script, and one the person dismissed, whose
 * title, other side and its author are {@link HOSTILE_TEXT} and whose URL is a script too. The page draws a link only
 * on an open card, so the open ones carry the links it must refuse.
 */
function storefrontConflicts(now: number): StoredConflict[] {
  const mine = side({ label: "This branch", ref: "main", author: "akim", summary: "Round the order total to cents." });
  return [
    storedConflict({
      id: OPEN_CONFLICT_ID, shortId: "c4a7e1", quiet: false, question: "src/cart/cart.ts#1-3",
      title: "cart.ts · function total",
      mine: {
        ...mine, location: "src/cart/cart.ts:2",
        hunk: "@@ -1,3 +1,3 @@\n export function total(prices: number[]): number {\n-  return prices.reduce((sum, price) => sum + price, 0);\n+  return Math.round(prices.reduce((sum, price) => sum + price, 0));\n",
      },
      theirs: side({
        label: "PR #398", ref: "refs/pull/398/head", author: "Sam", summary: HOSTILE_TEXT, url: OPEN_PR_URL,
        tip: { at: isoAt(now - 4 * HOUR), pushed: true }, location: "src/cart/cart.ts:2",
        hunk: `@@ -1,3 +1,3 @@\n-  return prices.reduce((sum, price) => sum + price, 0);\n+  return prices.reduce((sum, price) => sum + price, 0); // ${HOSTILE_TEXT}\n`,
      }),
      evidence: ["Both change src/cart/cart.ts lines 1–3."],
      detectedAt: isoAt(now - 3 * HOUR),
      summary: "PR #398 (Sam) is changing function total",
    }, "src/cart/cart.ts"),
    storedConflict({
      id: "conflict:package-lock.json#10-14:bump-react", shortId: "5d02b9", quiet: true, question: "package-lock.json#10-14",
      title: "package-lock.json",
      mine: { ...mine, summary: "edits package-lock.json", location: "package-lock.json:12" },
      theirs: side({
        label: "jdoe/bump-react", ref: "refs/heads/jdoe/bump-react", author: "jdoe", summary: "Bump react to 19.2.0", url: OTHER_REPOSITORY_URL,
        tip: { at: isoAt(now - 2 * HOUR), pushed: false }, location: "package-lock.json:12",
        hunk: "@@ -12 +12 @@\n-      \"version\": \"19.1.0\",\n+      \"version\": \"19.2.0\",\n",
      }),
      evidence: ["Both change package-lock.json lines 10–14."],
      detectedAt: isoAt(now - HOUR),
      summary: "jdoe/bump-react (jdoe) is changing package-lock.json",
    }, "package-lock.json"),
    storedConflict({
      id: "conflict:CHANGELOG.md#3-5:pr402", shortId: "7b19d4", quiet: true, question: "CHANGELOG.md#3-5",
      title: "CHANGELOG.md",
      mine: { ...mine, summary: "edits CHANGELOG.md", location: "CHANGELOG.md:4" },
      theirs: side({
        label: "PR #402", ref: "refs/pull/402/head", author: "Ana", summary: "Note the rounding fix", url: SCRIPT_URL,
        tip: { at: isoAt(now - 3 * HOUR), pushed: true }, location: "CHANGELOG.md:4",
        hunk: "@@ -3,0 +3 @@\n+- Order totals round to cents.\n",
      }),
      evidence: ["Both change CHANGELOG.md lines 3–5."],
      detectedAt: isoAt(now - 2 * HOUR),
      summary: "PR #402 (Ana) is changing CHANGELOG.md",
    }, "CHANGELOG.md"),
    storedConflict({
      id: "conflict:src/checkout/payment.ts#1-3:pr391", shortId: "9e31f0", quiet: false, question: "src/checkout/payment.ts#1-3",
      title: HOSTILE_TEXT,
      mine: { ...mine, location: "src/checkout/payment.ts:2" },
      theirs: side({ label: HOSTILE_TEXT, ref: "refs/pull/391/head", author: HOSTILE_TEXT, summary: "Log payments", url: SCRIPT_URL }),
      evidence: ["Both change src/checkout/payment.ts lines 1–3."],
      detectedAt: isoAt(now - 5 * HOUR),
      dismissal: { name: "akim", at: isoAt(now - 2 * HOUR) },
      summary: "PR #391 (Ana) is changing function pay",
    }, "src/checkout/payment.ts"),
  ];
}

/** A `gh` that is installed and signed out, so seeding reads nothing of the machine's GitHub. */
const signedOutGithub: GithubClient = {
  readiness: async repository => ({ state: "signed-out", login: null, repository: repository === null ? null : `${repository.owner}/${repository.name}` }),
  openPullRequests: async () => ({ pulls: [], truncated: false }),
  // No environment of the daemon's gh is this one, so the daemon's first status reads gh once, as it read it once the
  // seeded reading was past its age.
  signInStamp: () => ({ environment: "seeded", file: Promise.resolve("seeded") }),
};

/** Turns Merge Assist on in the checkout as a person does on its page, then stores its conflicts. */
async function turnOnMergeAssist(db: RerailDatabase, checkoutPath: string, plan: MergeAssistPlan): Promise<void> {
  await createMergeAssistService({ database: db, github: signedOutGithub, now: () => plan.at }).setEnabled(checkoutPath, true);
  writeConflicts(db, checkoutPath, plan.conflicts, plan.at);
}

function setting(repositoryKey: string, targetId: string, on: boolean | null, mode: RuleMode | null): RuleSetting {
  return { owner: { kind: "repository", repositoryKey }, folder: "", targetKind: "rule", targetId, on, mode };
}

/** Set-up with `packIds` added to the whole repository and `settings` (rule id → on, mode), then started. */
function setUpAndStart(packIds: readonly string[], settings: readonly [string, boolean | null, RuleMode | null][] = []): Change["apply"] {
  return (db, repositoryKey, at) => {
    setUpRepository(db, repositoryKey, {
      packs: packIds.map(packId => ({ packId, folder: "" })),
      settings: settings.map(([id, on, mode]) => setting(repositoryKey, id, on, mode)),
    }, at);
    setRepositoryStarted(db, repositoryKey, true, at);
  };
}

/** A rule created by you, stored in the library and added to the whole repository. */
function addLibraryRule(rule: CodeRule, catalog: () => RuleCatalog): Change["apply"] {
  return (db, repositoryKey, at) => {
    upsertLibraryRule(db, catalog(), rule, "code", { now: at, createdAt: at });
    addAttachment(db, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: rule.id }, at);
  };
}

/** A custom `.rerail` rule in the library that fails validation under the current engine (RR324). */
function addQuarantinedLibraryRule(ruleId: string, source: string): Change["apply"] {
  return (db, repositoryKey, at) => {
    db.insert(libraryRules).values({
      ruleId,
      kind: "code",
      document: { kind: "rerail", rule: { id: ruleId, source, files: {} } } as unknown as StoredLibraryDocument,
      revision: 1,
      payloadHash: createHash("sha256").update(source).digest("hex"),
      createdAt: at,
      updatedAt: at,
    }).run();
    addAttachment(db, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: ruleId }, at);
  };
}

const QUARANTINED_RR324_SOURCE = [
  '.policy "storefront:broken-custom" revision 1',
  '.description "Cross-file negation rule valid in 0.2.6, refused by 0.3.0 RR324."',
  ".language python",
  ".mode steer",
  '.scope include "**/*.py"',
  ".decl seen(x: symbol)",
  'seen(x) :- kind(n, "identifier"), text(n, x).',
  ".decl missing(x: symbol)",
  'missing("flag") :- !seen("flag").',
  '.violation Missing(at: node) code "M1" "flag missing"',
  'Missing(n) :- kind(n, "module"), missing("flag").',
  "",
].join("\n");

function plansFor(scenario: ScenarioName, catalog: () => RuleCatalog, now: number): RepositoryPlan[] {
  const dayAt = dayClock(now);
  const noSessions = { sessions: [], schedules: [] };
  switch (scenario) {
    case "no-packs":
      return [{ checkout: { ...STOREFRONT, files: { "README.md": "# Storefront\n" } }, recordedAt: now - 30 * MINUTE, changes: [{ at: now - 30 * MINUTE, apply: setUpAndStart([]) }], ...noSessions }];
    case "packs-no-session":
      return [{ checkout: STOREFRONT, recordedAt: now - HOUR, changes: [{ at: now - HOUR, apply: setUpAndStart(["typescript", "javascript"]) }], ...noSessions }];
    case "pack-rule-not-running":
      // The installed complexity pack is one published for an earlier Rerail (PACK_COPIES), plus a quarantined custom
      // library rule (RR324) and a session whose latest audit failed because of it.
      return [{
        checkout: STOREFRONT,
        recordedAt: now - HOUR,
        changes: [
          { at: now - HOUR, apply: setUpAndStart(["complexity"]) },
          { at: now - 55 * MINUTE, apply: addQuarantinedLibraryRule("storefront:broken-custom", QUARANTINED_RR324_SOURCE) },
        ],
        ...noSessions,
        failedAudit: {
          sessionId: "session-audit-failed",
          host: "claude-code",
          at: now - 15 * MINUTE,
          ruleId: "storefront:broken-custom",
          message: "policy rule storefront:broken-custom (library) is skipped: line 9: RR324: `missing` negates `seen` without binding a document.",
        },
      }];
    case "not-set-up":
      // `rerail start` before set-up: started, but nothing runs until the repository is set up.
      return [{
        checkout: STOREFRONT,
        recordedAt: now - 20 * MINUTE,
        changes: [{ at: now - 20 * MINUTE, apply: (db, repositoryKey, at) => setRepositoryStarted(db, repositoryKey, true, at) }],
        ...noSessions,
      }];
    case "stopped":
      return [{
        checkout: STOREFRONT,
        recordedAt: dayAt(10, 9),
        changes: [
          { at: dayAt(10, 9), apply: setUpAndStart(["typescript", "javascript"], [["eslint-no-console", true, "log"]]) },
          { at: dayAt(2, 17), apply: (db, repositoryKey, at) => setRepositoryStarted(db, repositoryKey, false, at) },
        ],
        sessions: sessionPlans(dayAt, "session", [5, 3], [], false),
        schedules: [
          { ruleId: "eslint-no-console", count: () => 2 },
          { ruleId: "typescript-eslint-no-unused-expressions", count: () => 1 },
        ],
      }];
    case "mature":
      return [{
        checkout: STOREFRONT,
        recordedAt: dayAt(35, 9),
        changes: [
          {
            at: dayAt(35, 9),
            apply: setUpAndStart(["typescript", "javascript", "complexity"], [
              ["eslint-no-console", true, "log"],
              ["typescript-eslint-no-non-null-assertion", true, "log"],
              ["complexity-cyclomatic-typescript", null, "log"],
              ["eslint-no-debugger", null, "block"],
            ]),
          },
          { at: dayAt(30, 10.5), apply: addLibraryRule(MONEY_AS_CENTS, catalog) },
          { at: dayAt(25, 11), apply: (db, repositoryKey, at) => setRuleSetting(db, setting(repositoryKey, "eslint-eqeqeq", true, "block"), at) },
          // Logged for three weeks, then steered: its violations carry the mode they were recorded in.
          {
            at: dayAt(14, 12),
            apply: (db, repositoryKey, at) => setRuleSetting(db, setting(repositoryKey, "typescript-eslint-no-non-null-assertion", true, "steer"), at),
          },
          { at: dayAt(8, 16), apply: addLibraryRule(NO_RAW_FETCH, catalog) },
        ],
        sessions: sessionPlans(
          dayAt,
          "session",
          [34, 33, 31, 29, 28, 26, 24, 23, 21, 20, 18, 16, 15, 13, 12, 10, 9, 8, 6, 5, 4, 3, 2, 2, 1, 1, 0, 0, 0, 0],
          [8, 10, 13, 14 + 20 / 60],
          true,
        ),
        schedules: [
          { ruleId: "eslint-no-console", count: index => 1 + (index % 2) },
          { ruleId: "complexity-cyclomatic-typescript", count: index => (index % 3 === 0 ? 1 : 0) },
          { ruleId: "typescript-eslint-no-non-null-assertion", count: index => (index % 2 === 1 ? 1 : 0) },
          { ruleId: "typescript-eslint-no-empty-object-type", count: (_, daysAgo) => (daysAgo >= 31 ? 1 : 0) },
          { ruleId: MONEY_AS_CENTS.id, count: (index, daysAgo) => (daysAgo <= 29 && index % 4 === 0 ? 1 : 0) },
          { ruleId: "eslint-eqeqeq", count: (index, daysAgo) => (daysAgo <= 20 && index % 5 === 1 ? 2 : 0) },
          { ruleId: "typescript-eslint-no-unused-expressions", count: (index, daysAgo) => (daysAgo <= 6 && index % 2 === 0 ? 1 : 0) },
          { ruleId: NO_RAW_FETCH.id, count: (index, daysAgo) => (daysAgo <= 6 && index % 3 !== 0 ? 1 : 0) },
          { ruleId: "eslint-no-debugger", count: (_, daysAgo) => (daysAgo === 0 ? 1 : 0) },
        ],
        // The open session's agent declines its non-null assertion steer and says why.
        declines: [{
          index: 29,
          ruleId: "typescript-eslint-no-non-null-assertion",
          reason: "The cart is checked for null two lines above; the assertion only narrows a type the compiler cannot follow there.",
        }],
      }];
    case "multi-repo":
      return [
        {
          checkout: STOREFRONT,
          recordedAt: dayAt(21, 9),
          changes: [{ at: dayAt(21, 9), apply: setUpAndStart(["typescript", "javascript"], [["eslint-no-console", true, "log"]]) }],
          sessions: sessionPlans(dayAt, "session", [20, 17, 14, 11, 9, 6, 4, 2, 1, 0], [14 + 30 / 60], true),
          schedules: [
            { ruleId: "eslint-no-console", count: () => 1 },
            { ruleId: "typescript-eslint-no-unused-expressions", count: index => (index % 2 === 0 ? 1 : 0) },
            { ruleId: "eslint-no-debugger", count: index => (index % 3 === 0 ? 1 : 0) },
          ],
        },
        { checkout: BILLING, recordedAt: dayAt(3, 11), changes: [{ at: dayAt(3, 11), apply: setUpAndStart(["typescript", "complexity"]) }], ...noSessions },
        // Recorded by a session hook, never set up or started.
        { checkout: DOCS_SITE, recordedAt: dayAt(2, 16), changes: [], ...noSessions },
      ];
    case "shared-violation":
      // Two sessions with one violation each of their own, and one found in a change both made by two checks a day apart,
      // steered to the newer only, which declined the first steer.
      return [{
        checkout: STOREFRONT,
        recordedAt: dayAt(1, 9),
        changes: [{ at: dayAt(1, 9), apply: setUpAndStart(["typescript", "javascript"]) }],
        sessions: sessionPlans(dayAt, "session", [1, 1], [9, 9.5], false),
        schedules: [{ ruleId: "typescript-eslint-no-unused-expressions", count: () => 1 }],
        sharedViolations: [{
          claimants: [0, 1], steered: [1], ruleId: "typescript-eslint-no-unused-expressions", path: "src/cart/shared.ts",
          checks: 2, checkEvery: DAY, declined: { index: 1, reason: "The expression is a deliberate side effect." },
        }],
      }];
    case "quiet-today":
      // Two sessions two days ago, each with a violation then; the newer is still open and active today, logging none.
      return [{
        checkout: STOREFRONT,
        recordedAt: dayAt(3, 9),
        changes: [{ at: dayAt(3, 9), apply: setUpAndStart(["typescript", "javascript"]) }],
        sessions: sessionPlans(dayAt, "session", [2, 2], [], true),
        schedules: [{ ruleId: "typescript-eslint-no-unused-expressions", count: () => 1 }],
      }];
    case "merge-assist":
      return [
        {
          checkout: STOREFRONT,
          recordedAt: now - 6 * HOUR,
          changes: [{ at: now - 6 * HOUR, apply: setUpAndStart(["typescript"]) }],
          ...noSessions,
          mergeAssist: { at: now - 6 * HOUR, conflicts: storefrontConflicts(now) },
        },
        { checkout: BILLING, recordedAt: now - 6 * HOUR, changes: [{ at: now - 6 * HOUR, apply: setUpAndStart(["typescript"]) }], ...noSessions },
      ];
  }
}

function stateOf(db: RerailDatabase, checkout: CheckoutContext): ScenarioRepository["state"] {
  const status = checkoutStatus(db, checkout);
  if (!status.started) return "stopped";
  return status.setUp ? "started" : "not-set-up";
}

/** Seeds `scenario` under `folder` (created; must be empty or absent) as of `now`, and describes what it holds. */
export async function seedScenario(scenario: ScenarioName, folder: string, now: number = SEED_NOW): Promise<ScenarioManifest> {
  mkdirSync(folder, { recursive: true });
  const root = realpathSync(folder);
  const rerailHome = join(root, "home");
  const userHome = join(root, "user");
  const reposRoot = join(root, "repos");
  for (const directory of [rerailHome, userHome, reposRoot]) mkdirSync(directory, { recursive: true });
  if (resolve(process.env.RERAIL_HOME ?? "") !== rerailHome) throw new Error(`seedScenario needs RERAIL_HOME=${rerailHome} in its environment`);
  installPacks(rerailHome, INSTALLED_PACKS, PACK_COPIES[scenario]);
  const catalog = (): RuleCatalog => loadRuleCatalog(rerailHome);
  const databasePath = join(rerailHome, "rerail.sqlite");
  const gitEnvironment = { ...process.env, HOME: userHome, GIT_CONFIG_NOSYSTEM: "1", GIT_CONFIG_GLOBAL: join(userHome, ".gitconfig") };

  const db = openRerailDatabase(databasePath);
  const sessions = new SqliteSessionStore(databasePath);
  const audits = new SqliteAuditStore(databasePath);
  try {
    const plans = plansFor(scenario, catalog, now);
    const repositories = plans.map((plan): ScenarioRepository => {
      const checkout = createCheckout(reposRoot, plan.checkout, gitEnvironment);
      const recorded = recordCheckout(db, checkout, "person", plan.recordedAt);
      const context: HistoryContext = {
        db, catalog: catalog(), sessions, audits, repositoryKey: recorded.repositoryKey, checkoutPath: recorded.checkoutPath, now,
      };
      const violating = new Set<string>();
      const steps = [
        ...plan.changes.map(change => ({ at: change.at, run: () => atTime(change.at, () => change.apply(db, recorded.repositoryKey, change.at)) })),
        ...plan.sessions.map(session => ({ at: session.startedAt, run: () => recordSession(context, session, plan.schedules, plan.declines ?? [], violating) })),
        ...walkGapSteps(scenario, context, plan.sessions),
        ...sharedViolationSteps(context, plan.sessions, plan.sharedViolations ?? []),
        ...(plan.failedAudit === undefined ? [] : [{
          at: plan.failedAudit.at,
          run: () => {
            const failed = plan.failedAudit!;
            const session = { host: failed.host, sessionId: failed.sessionId, cwd: recorded.checkoutPath };
            sessions.openSession(session, failed.at, recorded.repositoryKey);
            sessions.append({ sessionId: failed.sessionId, eventId: `${failed.sessionId}-start`, kind: "session-lifecycle", observedAt: failed.at, payload: { type: "session-initialize" } });
            sessions.append({ sessionId: failed.sessionId, eventId: `${failed.sessionId}-prompt`, kind: "user-prompt", observedAt: failed.at + MINUTE, payload: { text: "Check custom rules." } });
            const auditId = atTime(failed.at + 2 * MINUTE, () => audits.start({
              sessionId: failed.sessionId,
              workspaceRoot: recorded.checkoutPath,
              scope: "touched-files",
              mode: "steer",
              revision: 1,
              catalogRevision: context.catalog.digest,
              ruleRevisions: [],
              paths: [],
            }));
            atTime(failed.at + 2 * MINUTE + 1_000, () => audits.finish(auditId, {
              status: "failed",
              violations: [],
              failures: [{ ruleId: failed.ruleId, clauseId: "catalog", code: "adapter-error", stage: "parse", message: failed.message }],
            }));
            sessions.closeSession(failed.sessionId, failed.at + 5 * MINUTE);
          },
        }]),
      ].sort((left, right) => left.at - right.at);
      for (const step of steps) step.run();
      const listing = listRepositories(db).find(repository => repository.repositoryKey === recorded.repositoryKey)!;
      const rules = listRepositoryRules(db, catalog(), recorded.repositoryKey).rules;
      return {
        repositoryKey: recorded.repositoryKey,
        displayName: listing.displayName,
        checkoutPath: recorded.checkoutPath,
        state: stateOf(db, recorded),
        packIds: [...new Set(rules.filter(rule => rule.source.kind === "pack").map(rule => rule.source.id))].sort(),
        libraryRuleIds: rules.filter(rule => rule.source.kind === "library_rule").map(rule => rule.source.id).sort(),
        violatingRuleIds: [...violating].sort(),
        // By start: two sessions of one day are not always planned in start order.
        sessionIds: [
          ...[...plan.sessions].sort((left, right) => left.startedAt - right.startedAt).map(session => session.sessionId),
          ...(plan.failedAudit === undefined ? [] : [plan.failedAudit.sessionId]),
        ],
        openSessionIds: plan.sessions.filter(session => session.endedAt === null).map(session => session.sessionId),
      };
    });
    for (const [index, plan] of plans.entries()) {
      if (plan.mergeAssist !== undefined) await turnOnMergeAssist(db, repositories[index]!.checkoutPath, plan.mergeAssist);
    }
    const primary = repositories[0]!;
    return { scenario, now, root, rerailHome, userHome, databasePath, primary, sessionIds: primary.sessionIds, repositories };
  } finally {
    audits.close();
    sessions.close();
    db.$client.close();
  }
}
