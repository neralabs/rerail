/**
 * Typings for the plain-ES-module UI files the tests import. `tsconfig` has no `allowJs`, so a
 * relative `.js` import is an implicit `any` under `strict`; wildcard ambient modules are the
 * one form TypeScript matches against a relative specifier. Only the surface the tests use.
 */
declare module "*/ui/sessions-model.js" {
  export interface Correction {
    key: string;
    finding: { path?: string | null; at: number; span?: { startLine: number } | null; [k: string]: unknown };
    rule: unknown;
    /** The coding agent's reasons for declining the steer, oldest first; null when it recorded none. */
    declined?: string[] | null;
  }
  export interface CallView {
    key: string;
    verb: string;
    label: string;
    level: string;
    toolName: string;
    input: unknown;
    target: string;
    title: string;
    kind: string | null;
    callSeq: number;
    callTime: number;
    resSeq: number | null;
    resTime: number | null;
    output: unknown;
    failed: boolean;
    dur: number | null;
    lines?: number;
    corrections: Correction[];
    raw: unknown[];
  }
  export interface TurnView {
    key: string;
    ti: number;
    u: string | null;
    a: string | null;
    uSeq: number | null;
    aSeq: number | null;
    uTime: number | null;
    aTime: number | null;
    tools: CallView[];
    orphans: Correction[];
    ended: boolean;
  }
  export function sessionTurns(events: readonly unknown[]): TurnView[];
  export function placeCorrections(turns: TurnView[], corrections: readonly Correction[]): TurnView[];
  export function resumeCommand(s: { host: string; cwd: string; sessionId: string }): { name: string; cmd: string | null; cwd?: string };
  export function droppedEvents(s: { sessionId: string }): number;
  export function lostEvents(s: { sessionId: string }): number;
  export function uncheckedBoundaries(s: { sessionId: string }): number;
  export function codeRulesPendingBoundaries(s: { sessionId: string }): number;
  export function discoveryGapPlaces(s: { sessionId: string }): Array<{ path?: string; reason: string; boundary: string; observedAt: number }>;
  export function discoveryGapsMore(s: { sessionId: string }): boolean;
  export function sessionCorrections(sessionId: string): Correction[];
  export function mcpToolLabel(toolName: unknown): string;
  export function callToolLabel(call: { verb: string; level: string; label: string; toolName: string }): string | null;
  export function sessionViolationTotal(sessionId: string): number | null;
  export function sessionDeclinedTotal(s: SessionRow): number;
  export function loadedFrom(sessionId: string): number;
  export const STALE_MIN: number;
  export function dayKey(daysAgo: number): string;
  export function groupByDay<T extends SessionRow>(sessions: readonly T[]): Array<{ key: string; name: string; rows: T[] }>;
  export interface SessionRow { sessionId: string; startedAt: number; endedAt: number | null; lastEventAt?: number | null; violationCount?: number; steers?: number; steeredViolations?: number; deliveredViolations?: number; declinedViolations?: number; declinedDeliveredViolations?: number; sharedViolations?: number }
  export function lastEventAt(s: SessionRow): number;
  export function openState(s: SessionRow, now?: number): "live" | "stale" | null;
  export function sessionEnd(s: SessionRow): number;
  export function rowWhen(s: SessionRow, now?: number): { started: string; ended: string };
  export function violationCounts(s: SessionRow): { logged: number; steered: number; declined: number };
}

declare module "*/ui/frame/topbar.js" {
  /** Draws the status pill from the store, and draws it again once when time alone would change its words. */
  export function renderStatus(): void;
}
declare module "*/ui/poll.js" {
  /** Two missed beats of the change stream: the status stops saying Live, and the stream is opened again. */
  export const LIVE_MS: number;
  export function titleFromPrompts(prompts: readonly string[]): string | null;
  export function titleFromEvents(events: ReadonlyArray<{ kind: string; payload?: { text?: unknown; captured?: unknown } }>): string | null;
  /** What each poll loads for a repository in scope, by need name (`NEEDS` in poll.js). */
  export function setNeeds(needs: () => Iterable<string>): void;
  export function attachedPacksOf(
    entries: ReadonlyArray<{ folder: string; source: { kind: string; id: string } }>,
    unavailable: ReadonlyArray<{ sourceKind: string; sourceId: string; folder: string; reason?: string }>,
  ): Map<string, string[]>;
  export interface Scope { target: { repository?: string; checkout?: string }; token: number }
  export function captureScope(): Scope;
  export function inScope(scope: Scope): boolean;
  export function sendInScope(scope: Scope, method: string, path: string, body: object): Promise<boolean>;
  /** `body` may be a promise of the body; `null` sends nothing. */
  export function queueInScope(scope: Scope, method: string, path: string, body: object | Promise<object | null> | null): Promise<boolean>;
  export function recommendationsFor(scope: Scope): Promise<Array<{ packId: string; folder: string }>>;
  export function saveFollowGitignore(follow: boolean, page: { toast(message: string): void; invalidate(): void }): Promise<void>;
  export function writeMergeAssist(scope: Scope, method: string, path: string, body: object): Promise<import("../../src/engine/index.js").MergeAssistStatus | null>;
  export function mergeAssistMark(): number;
  export function mergeAssistReadAfter(mark: number): boolean;
  export function changeScope(scope: { repository?: string; checkout?: string } | null): void;
  /** Follow the daemon's change stream while the tab shows; `listener` runs after each read and each beat. */
  export function startPolling(listener: (changed: boolean) => void): void;
  export function refresh(): Promise<void>;
  export function refreshNow(): Promise<void>;
  export function loadMoreFindings(): Promise<boolean>;
  export function loadMoreSessions(): Promise<boolean>;
  export function loadSessionFindings(id: string): Promise<boolean>;
  export function loadSession(id: string): Promise<boolean>;
  export function loadEarlier(id: string): Promise<boolean>;
  export type Suppressions = "honour" | "ignore";
  /** One folder's own on, mode and suppressions, what decided its suppressions, and what added the rule there. */
  export interface FolderState { folder: string; on: boolean; mode: string; suppressions: Suppressions; suppressionsSource: object; source: { kind: string; id: string } }
  /** A rule as the page stores it from `GET /api/repository/rules`; only the fields the tests read. */
  export interface StoredRule {
    rule: { id: string; mode: string };
    source: { kind: string; id: string };
    /** "pack" for a rule a rule pack brings, "user" for one created by you. */
    origin: string;
    enabled: boolean;
    folders: string[];
    folderStates: FolderState[];
    mixed: boolean;
    /** The rule an edited copy was edited from; `null` for any other rule. */
    copiedFromRuleId: string | null;
    /** True when a `.rerail/rules/` rule still has a movable local fallback copy in the library. */
    hasLocalFallback: boolean;
    suppressions: Suppressions;
    suppressionsSource: object;
    config: Record<string, unknown> | null;
    configSource: Record<string, object>;
    /** Why the configured options don't apply; the rule then runs nowhere. */
    configError: string | null;
    /** Why Rerail keeps the rule but never evaluates it; the rule then runs nowhere. */
    inactive: { code: string; reason: string } | null;
  }
  export function toStoredRules(entries: readonly object[]): Map<string, StoredRule>;
}

declare module "*/ui/derive.js" {
  export function violationOutcome(finding: { mode?: string; logged: boolean; delivered?: boolean }): "logged" | "steered" | "unsent";
  /** A rule's distinct violations in a range, each in one outcome (`rules_activity` counts). */
  export function violationsOf(a: { violations?: number; distinctViolations?: number }): number;
  export function violationOutcomes(a: { violations?: number; distinctViolations?: number; loggedViolations?: number; declinedViolations?: number; declinedLoggedViolations?: number; deliveredViolations?: number; declinedDeliveredViolations?: number }): { all: number; logged: number; steered: number; unsent: number; declined: number };
  export function isRunning(stored: { enabled: boolean; configError?: string | null; inactive?: { reason: string } | null }): boolean;
  export function notRunningReason(stored: { enabled: boolean; configError?: string | null; inactive?: { reason: string } | null }): string | null;
  export function isBudgetStopped(stored: { inactive?: { code?: string } | null }): boolean;
  export const RISK_LABELS: ReadonlyArray<readonly [string, string]>;
  export function packSuppressions(rules: readonly object[]): string;
  export function inPack(rule: object, packId: string): boolean;
  /** Whether a stored rule came in a rule pack (`origin` "pack"), rather than from the library ("user"). */
  export function isFromPack(stored: { origin: string }): boolean;
  export function publisherLabel(pack: { publisher: string }): string;
  /** The skipped entries that are files of the worktree at `checkoutPath`'s `.rerail/rules` or `.rerail/rerail.json`, by file name, with why; none still being read. */
  export function worktreeLeftOut(
    skipped: ReadonlyArray<{ path: string; reason: string; beingRead?: true }>,
    checkoutPath: string | null | undefined,
  ): Array<{ file: string; reason: string; manifest?: "checkout" | "main" | "repository" }>;
  /** Heading and Fix-the-file hint for Overview's left-out banner. */
  export function leftOutBanner(
    leftOut: ReadonlyArray<{ file: string; reason: string; manifest?: "checkout" | "main" | "repository" }>,
  ): { heading: string; fixHint: boolean } | null;
  /** The sentence a rule's row leads with: its title, else its first message (or reference), else its id. */
  export function ruleTitle(stored: { kind: string; rule: object }): string;
}

declare module "*/ui/frame/sidenav.js" {
  export function renderSidenav(root: unknown): void;
}

declare module "*/ui/render/pack-panel.js" {
  export function packKind(pack: { category: string; publisher: string }): string;
  export function renderPackPanel(root: unknown, pack: object): void;
}

declare module "*/ui/render/timeline.js" {
  /** What Rerail did not see of the session, in a sentence's clauses: empty when it saw all of it. */
  export function coverageGaps(s: { sessionId: string }): string;
  /** The heading over the `shown` places a session's shell-write check could not check, from the session's count and whether it met more. */
  export function placesHeading(s: { sessionId: string }, shown: number): string;
  /** A card's outcome badge: its text, and what it means on hover. */
  export function outcomeBadge(result: "logged" | "steered" | "unsent"): readonly [string, string];
  /** A card's outcome (`violationOutcome`), steered for one a note declined. */
  export function cardOutcome(c: { finding: { logged: boolean; delivered?: boolean }; declined: readonly string[] | null }): "logged" | "steered" | "unsent";
}

declare module "*/ui/state.js" {
  export function sinceFor(range?: number): number;
  /** A cursor-paged list as the page holds it. */
  export interface PagedList<Row> { key: string | null; owner: string | null; rows: Row[]; total: number; next: string | null; pages: number }
  export function pagedList<Row = never>(key?: string | null, owner?: string | null): PagedList<Row>;
  export interface SessionDetail { head: object | null; gaps: object | null; declined?: { violations: number; notes: Array<{ ruleId: string; auditId: string | null; reason: string; recordedAt: number }> } | null; events: Array<{ sequence: number; observedAt: number; [k: string]: unknown }>; nextAfter: number; loaded: boolean; earlier: boolean; loading: Promise<unknown> | null }
  export type Violation = { id: string; auditId: string; ruleId: string; sessionId: string; mode?: string; at: number; host?: string | null };
  export const data: {
    rulesAnswered: boolean;
    packsAnswered: boolean;
    packsPending: boolean;
    missingPacks: Set<string>;
    rules: Map<string, unknown>;
    findings: PagedList<Violation>;
    ruleFindings: PagedList<Violation>;
    sessions: PagedList<{ sessionId: string; startedAt: number; violationCount: number; eventCount?: number; [k: string]: unknown }>;
    sessionFindings: PagedList<Violation>;
    activity: Record<string, unknown>;
    activityAll: Record<string, unknown>;
    activitySessions: { started: number; active?: number; withViolations: number } | null;
    activityAllSessions: { started: number; active?: number; withViolations: number } | null;
    packs: unknown[];
    packsSkipped: unknown[];
    publishedPacks: { packs: unknown[]; unread: string | null } | null;
    attachedPacks: Map<string, string[]>;
    repository: { setUp: boolean; repositoryKey?: string; name?: string; state?: string } | null;
    checkout: { checkoutPath: string; folder: string; state: string } | null;
    checkoutBranch: string | null;
    recommendations: Array<{ packId: string; folder?: string }> | null;
    followGitignore: boolean | null;
    /** The status line's footer, as Settings shows it. */
    presence: "compact" | "silent" | null;
    sessionDetail: Map<string, SessionDetail>;
    repositories: Array<{ repositoryKey: string; [k: string]: unknown }>;
    updatedAt: number;
    heardAt: number;
    behindSince: number;
    readingSince: number;
    health: { version: string; model?: { ok: boolean; message?: string } } | null;
    missing: boolean;
    disconnected: boolean;
    /** The daemon answered 401: this browser holds no access capability. */
    accessRequired: boolean;
    /** Whether a poll has answered for the scope: the sidebar's Merge Assist count waits for it. */
    loaded: boolean;
    /** The updates Rerail recorded for the scoped repository, newest first (`models/pack-updates.js`). */
    packUpdates: import("*/ui/models/pack-updates.js").PackUpdate[];
    /** `GET /api/merge-assist` for the scoped checkout (`MergeAssistStatus`). */
    mergeAssist: import("../../src/engine/index.js").MergeAssistStatus | null;
    mergeAssistError: string | null;
    /** Whether the daemon runs Merge Assist's experiment: `null` until a read answers, `false` after `404 experimental-off`. */
    mergeAssistExperiment: boolean | null;
  };
  export function setScope(scope: { repository?: string; checkout?: string | null } | null): void;
  export const ui: {
    scope: { repository?: string; checkout?: string | null } | null;
    query: string; range: number; actRule: string | null; histOutcome: "all" | "logged" | "steered" | "declined"; histAttribution: "unattributed" | null; view: string;
    pack: string | null; language: string | null; catView: "cards" | "list"; askOpen: boolean; askIntent: string;
    selectedSession: string | null; panel: object | null;
  };
  export function keptPacks(): readonly string[];
  /** Undo put rule `ruleId` back in repository `repositoryKey`; `addedAt` is when it was first added there. */
  export function noteRestored(repositoryKey: string, ruleId: string, addedAt: number): void;
  /** `rules`, from a read sent at `readAt`, with each rule Undo put back in `repositoryKey` dated as when it was first added. */
  export function keepRestoredDates<T extends { addedAt: number | null }>(rules: Map<string, T>, repositoryKey: string, readAt: number): Map<string, T>;
  export function isAudited(id: string): boolean;
  export function runningCount(): number;
  export function rulesAnswer(): Map<string, unknown> | null;
  export function packsAnswer(): unknown[] | null;
  export function packDefinitionPending(stored: object): boolean;
  export function hasPendingPackDefinitions(): boolean;
  export function editIsCopy(stored: object): boolean | null;
  /** Whether Custom rules lists a rule: no installed pack's, so the repository's own or one kept on this computer. */
  export function isCustomRule(stored: object): boolean;
  /** The pack the page's pack read (`GET /api/rule-packs` for the scope) lists with id `id`. */
  export function packById(id: string): { id: string; publisher: string } | undefined;
  /** The row title: the rule's own title, else its pack's title, else `ruleTitle`'s fallback. */
  export function titleOf(stored: { kind: string; rule: object }): string;
  export interface RuleGroup { name: string; all: Array<{ rule: { id: string }; enabled: boolean }> }
  export function ruleSections(): Array<{ key: string; kind: "mine" | "pack" | "legacy"; groups: RuleGroup[] }>;
}

declare module "*/ui/attachments.js" {
  /** The page's rule pack writes; `toast` and `invalidate` are the page's. */
  export function attachmentWrites(page: { toast: (message: string) => void; invalidate: () => void }): {
    keepPack(id: string, keep: boolean, message: string, failed?: string): Promise<void> | undefined;
    addPacks(ids: readonly string[], message: string, failed?: string): Promise<void> | undefined;
    removePack(id: string, message: string, failed?: string): Promise<void>;
  };
}

declare module "*/ui/api.js" {
  /** One write to the daemon's API; a refusal rejects, a change made but not confirmed on the disk as `NotOnDisk`. */
  export function send(method: string, path: string, body: unknown, options?: { signal?: AbortSignal }): Promise<{ status: number; etag: string | undefined; body: unknown }>;
  /** Where this origin's storage keeps the daemon's access capability. */
  export const ACCESS_KEY: string;
  /** Exchanges the opening link's one-time code for the capability and stores it; whether it did. */
  export function adoptAccessCode(code: string | undefined): Promise<boolean>;
  /** One read of the daemon's API; a 304 answers no body. */
  export function get(path: string, options?: { etag?: string }): Promise<{ status: number; etag: string | undefined; body: unknown }>;
}

declare module "*/ui/format.js" {
  /** "9:02 AM": a list row's end on its start's day. */
  export function shortClock(t: number): string;
  /** "Dec 3, 9:02 AM", with the year only when it is not `now`'s (default: the clock's). */
  export function shortStamp(t: number, now?: number): string;
  /** A failure toast: what did not happen, then the error as a sentence, or a `NotOnDisk` error's words alone. */
  export function failed(what: string, error: unknown): string;
  /** Who a violation is credited to: its session, which its button opens; no session (`session` null) for an unattributed violation, a shared violation or the repository; a shared violation's agents in `claimants`. */
  export interface ViolationOwner { session: string | null; label: string; title: string }
  export function violationOwner(violation: {
    sessionId: string | null; host: string | null; attribution?: "writer" | "tie" | "unattributed" | null;
    claimants?: ReadonlyArray<{ sessionId: string; agentId?: string; host?: string | null }>; claimantsElsewhere?: number;
  }): ViolationOwner & { claimants: ViolationOwner[] };
  /** What a shared violation is, naming whose edits were in it. */
  export function sharedTitle(violation: { claimants?: ReadonlyArray<{ sessionId: string; agentId?: string; host?: string | null }>; claimantsElsewhere?: number }): string;
  /** Why an unattributed violation was told to no one. */
  export const UNATTRIBUTED_TITLE: string;
  /** The checkout or worktree a violation's check ran in, by its folder's name; null when not recorded. */
  export function checkoutOf(violation: { checkout?: string | null }): { name: string; label: string; title: string } | null;
}

declare module "*/ui/settings-writes.js" {
  /** One settings write: the folder, the targets and the values it sets (`on: null` clears). */
  export interface SettingPut { folder: string; targets: Array<{ kind: "rule" | "pack"; id: string }>; setting: { on?: boolean | null } }
  /** The writes the whole-pack switch sends for pack `packId`: per folder, the pack's on, then its rules' own on cleared. */
  export function packSwitchWrites(packId: string, enabled: boolean): SettingPut[];
  /** The page's rule setting writes; `toast`, `invalidate` and `owner` (given the one pack a change is to) are the page's. */
  export function settingWrites(page: { toast: (message: string) => void; invalidate: () => void; owner: (packId?: string) => "repository" | "checkout" }): {
    setEnabled(ids: readonly string[], enabled: boolean, label: string, failed?: string): Promise<void>;
    setMode(ids: readonly string[], mode: "steer" | "log", label: string, failed?: string | ((error: unknown, saved: number) => string)): Promise<void>;
    setPackEnabled(packId: string, enabled: boolean, label: string, failed?: string): Promise<void>;
    setCustomEnabled(packId: string | undefined, ids: readonly string[], enabled: boolean, labelOf: (switched: number) => string, failed?: string): Promise<void>;
  };
}

declare module "*/ui/shell.js" {
  export function connectShell(page: { render?: () => void; enter?: (route: import("*/ui/routes.js").Route) => void }): void;
  export function startRouting(): void;
  export function syncUrl(): void;
  /** Who a change to pack `packId`'s rules belongs to: this worktree for its own rules, else the repository. */
  export function changeOwner(packId?: string): "repository" | "checkout";
  export function go(route: import("*/ui/routes.js").Route): void;
  export function invalidate(): void;
  export const writes: Record<string, (...args: never[]) => unknown>;
}

declare module "*/ui/rule-remove.js" {
  /** Delete rule `id`, created by you, from the repository the page shows; the toast offers Undo. */
  export function removeRule(id: string): Promise<void>;
  /** Undo: add rule `id` back to the repository its delete removed it from. */
  export function restoreRule(id: string): Promise<void>;
}

declare module "*/ui/render/rule-migrate.js" {
  export interface MigrateRuleResult {
    ruleId: string;
    checkoutPath: string;
    branch?: string | null;
    filePath: string;
    relativePath: string;
    alreadyInRepo: boolean;
    warnings: string[];
  }
  export interface MoveAllRulesResult {
    moved: number;
    alreadyInRepo: number;
    failed: number;
    checkoutPath: string | null;
    branch: string | null;
  }
  export interface CleanLocalRuleResult {
    ruleId: string;
    cleaned: boolean;
    waitingForMerge?: { defaultBranch: string | null; reason: string; diverged?: boolean };
    detachedOnly?: boolean;
  }
  /** Write movable library rule `id` into `.rerail/rules/` for the scoped repository/checkout. */
  export function migrateRule(id: string): Promise<MigrateRuleResult | null>;
  /** Write all movable library rules in `ids` into `.rerail/rules/` sequentially and show one summary toast. */
  export function moveAllRules(ids: readonly string[]): Promise<MoveAllRulesResult | null>;
  /** Remove the local fallback copy of migrated rule `id` for the scoped repository/checkout. */
  export function cleanLocalRule(id: string, options?: { force?: boolean }): Promise<CleanLocalRuleResult | null>;
}

declare module "*/ui/views/pack.js" {
  export function customPitch(repo: string, all: ReadonlyArray<object>): string;
  export function render(root: unknown): void;
  export const actions: Record<string, (id?: string, button?: unknown) => unknown>;
}

declare module "*/ui/views/packs.js" {
  export function render(root: unknown): void;
  export const actions: Record<string, (id?: string, button?: unknown) => unknown>;
}

declare module "*/ui/pack-model.js" {
  type Stored = { rule: { id: string }; enabled: boolean; addedAt?: number | null };
  type Pack = { id: string; name: string; category: string; covers?: string; published?: boolean; rules: Array<{ id: string; title: string; group?: string; on?: boolean }> };
  /** A pack as the catalog lists it, installed or only published. */
  type Listed = { id: string; name: string; category: string; published?: boolean };
  /** One entry of `GET /api/rule-packs/published`. */
  type PublishedPack = {
    id: string; name: string; category: string; covers: string; publisher: string; packageName: string; version: string;
    ruleCount: number; installedVersion: string | null; reason?: string; folder?: string;
  };
  export const PAGE_SORTS: ReadonlyArray<readonly [string, string]>;
  export function pageKey(view: string, packId: string | null): string;
  export function pageRules(key: string): Stored[] | null;
  export function sortPageRules<R extends Stored>(rules: readonly R[], sort: string): R[];
  export function shownRules<R extends Stored>(rules: readonly R[]): R[];
  export function runningOf(rules: readonly Stored[]): number;
  export function packSwitch(rules: readonly Stored[]): { on: number; total: number; state: "true" | "false" | "mixed" };
  export function switchTurnsOn(state: "true" | "false" | "mixed"): boolean;
  export function enforcementCounts(rules: ReadonlyArray<Stored & { rule: { mode: string }; configError?: string | null }>): string;
  export function catalogKinds(packs: readonly Listed[]): Array<[string, string]>;
  export function catalogPacks<P extends Listed>(packs: readonly P[], kind: string): P[];
  export function catalogEntries<P extends Pack>(installed: readonly P[] | null, published: { packs: readonly PublishedPack[]; unread: string | null } | null): Array<P | (PublishedPack & { published: true })>;
  export function catalogSuggestions(recommendations: readonly Recommendation[] | null, entries: ReadonlyArray<Listed & { reason?: string }>): Recommendation[] | null;
  export function installCommand(pack: { id: string; packageName: string; version: string }): string;
  export const SHEET_FILTER_AT: number;
  export function sheetRules(pack: Pack, query: string): Pack["rules"];
  type Recommendation = { packId: string; reason?: string };
  export function suggestedReason(recommendations: readonly Recommendation[] | null, packId: string): string | null;
  export function suggestedSplit<P extends Listed>(packs: readonly P[], recommendations: readonly Recommendation[] | null): { suggested: P[]; others: P[] } | null;
  export function startGroups<R extends { on?: boolean }>(rows: readonly R[]): { on: R[]; off: R[] };
  /** What the toast after adding `pack` says it turns on, and which rules it starts on that do not run. */
  export function addedRulesText(pack: { rules: ReadonlyArray<{ on: boolean; inactive?: unknown }> } | undefined): string;
  /** The button on the suggested packs: those installed and not added yet, and its label; null under two. */
  export function suggestedAddition<T extends { id: string; published?: boolean }>(suggested: readonly T[]): { packs: T[]; label: string } | null;
}

declare module "*/ui/models/languages.js" {
  /** A language's name as the dashboard says it; undefined for an id that is no language here. */
  export function languageName(id: string): string | undefined;
  export function languageIds(): string[];
  export function shownLanguage(id: string): string;
  /** Registry language ids as the dashboard shows them, once each (TypeScript's is JavaScript's). */
  export function languagesShown(ids: readonly string[]): string[];
  /** The language a pack is filed under: its first, as shown; null for none or for many. */
  export function filedLanguage(pack: { languages?: readonly string[] }): string | null;
  /** Packs under their language, in the catalog's order; null when there is one group only. */
  export function packsByLanguage<P extends { id: string; languages?: readonly string[] }>(packs: readonly P[]): Array<[string, P[]]> | null;
}

declare module "*/ui/models/rule-search.js" {
  /** A rule as the page stores it; only what finding it reads. */
  type Stored = { rule: { id: string } };
  /** One filter's choices: groups of `[value, label, count, under?]` under each group's label. */
  type Choice = [string, string, number] | [string, string, number, boolean];
  type Choices = Array<[string, Choice[]]>;
  type Sets = Record<"pack" | "risk" | "tag" | "source" | "state" | "update", Set<string>>;
  type Applied = [string, string, string?];
  export const criteria: Sets;
  export function onSearch(): boolean;
  export function languageHere(): string | null;
  export function acrossPacks(): boolean;
  export function pageShown(): void;
  export function tick(what: string, on?: boolean): void;
  export function clearCriteria(): void;
  export function carryToSearch(): void;
  export function comeFrom(packId: string): void;
  export function openGroup(key: string): void;
  export function criteriaOn(): boolean;
  export function filtering(): boolean;
  export function matches(stored: object): boolean;
  export function choices(base: readonly Stored[]): Record<"pack" | "risk" | "tag" | "source" | "state" | "update", Choices>;
  /** Set the ticks `ticks` and nothing else, and carry them to `place` ("pack:<id>" or "language:<id>"), the page about to open. */
  export function carryTicks(ticks: readonly string[], place: string): void;
  export function offeredChoices(groups: Choices, picked: ReadonlySet<string>): Choices;
  export function applied(): Applied[];
  export function appliedSets(): Array<{ kind: string; items: Applied[] }>;
  export function homeOf(stored: object): { key: string; label: string; hash: string; kind: string };
  export function languagesOf(stored: object): string[];
  export function languageRules(language: string): Stored[];
  export function languageCount(all: readonly Stored[]): string;
  export function tagsOf(stored: object): string[];
  export function sourceOf(stored: object): string;
  export function sourceName(source: string): string;
  export function stateOf(stored: object): "steer" | "log" | "off";
  export function recentSearches(): string[];
  export function rememberSearch(word: string): void;
  export function searchCount(all: readonly Stored[]): string;
  export function tableRows<R extends Stored>(shown: readonly R[]): Array<R | { extra: "group" | "section" | "rest" | "elsewhere"; rule: { id: string }; [field: string]: unknown }>;
  export function packLanguage(pack: { id: string; category: string; languages?: readonly string[] }): string | null;
  export function alsoRules(pack: { id: string; category: string; languages?: readonly string[] }): Stored[];
  type MenuPack = { id: string; name: string; category: string; publisher?: string };
  type MenuItem = { hash: string; label: string; pack: MenuPack; current: boolean };
  /** A row under Rule packs: a pack's item, a language's row, a pack under its language (`sub`), or the line to the rest (`more`). */
  type MenuRow = { hash: string; label: string; pack: MenuPack | null; current: boolean; n?: { short: string; long: string } | null; sub?: boolean; more?: boolean };
  export function menuGroups(items: readonly MenuItem[]): Array<{ label: string | null; items: MenuRow[] }>;
  export function menuCustomPacks<I extends MenuItem>(items: readonly I[]): I[];
  export function customPacksCount(custom: ReadonlyArray<{ pack: { id: string } }>): { short: string; long: string };
  export function customPackLabel(pack: { name: string }): string;
  export function customPackTip(pack: { name: string }): string;
  export const CUSTOM_PACKS_FOLD_OVER: number;
}

declare module "*/ui/routes.js" {
  export type ViewName = "overview" | "pack" | "language" | "created" | "search" | "packs" | "review" | "create" | "history" | "sessions" | "settings" | "merge";
  export interface Route {
    view: ViewName | null; pack?: string; language?: string; filterRule?: string; outcome?: "all" | "logged" | "steered" | "declined";
    attribution?: "unattributed"; sessionFilter?: "all" | "corr" | "declined"; rule?: string; session?: string; jump?: boolean;
    conflict?: string; section?: "about";
  }
  export function parseRoute(hash: string): Route;
  export function hashOf(route: Partial<Route>): string;
  export function bootRoute(search: string, hash: string): Route & { view: ViewName };
  export function urlFor(href: string, route: Partial<Route>, session?: string | null): string;
  export function repositoryUrl(href: string, key: string | null): string;
  export function checkoutUrl(href: string, key: string, checkoutPath: string): string;
}

declare module "*/ui/render/repos.js" {
  /** A checkout as `GET /api/repository/checkouts` lists it. */
  export interface RepositoryCheckout {
    checkoutPath: string; main: boolean; branch: string | null; state: "stopped" | "not-set-up" | "started";
    onlyHere: ReadonlyArray<{ ruleId: string; fileName: string }>;
  }
  export interface CheckoutRow { checkoutPath: string; label: string; line: string; selected: boolean }
  export function checkoutRows(checkouts: readonly RepositoryCheckout[], scopedCheckout: string | null): CheckoutRow[];
}

declare module "*/ui/views/history.js" {
  export function enter(route: import("*/ui/routes.js").Route): void;
}

declare module "*/ui/views/index.js" {
  /** The need names a poll loads for the page now: the sidebar's, the open view's and an open sheet's. */
  export function currentNeeds(): string[];
  /** What `#content` shows: a view's name, or the page in its place ("access", "no-repo", "missing", "not-set-up"). */
  export function pageKey(): string;
}

declare module "*/ui/history-model.js" {
  export type Outcome = "all" | "logged" | "steered" | "declined";
  export interface RankedRule { id: string; title: string; origin: string; count: number; declined: number; unattributed: number }
  export function filterRanked(ranked: RankedRule[], query: string): RankedRule[];
  export function historyOrigin(id: string): string;
  /** A row's title: the stored rule's, else the name the update record keeps for a rule an update removed, else its id. */
  export function historyTitle(id: string): string;
  export function rankedRules(outcome?: Outcome): RankedRule[];
  export function outcomesOf(id: string): Record<Outcome, number>;
  export function inRange(id: string, outcome?: Outcome): number;
  export function unattributedOf(id: string): number;
  export interface Steer { delivered?: boolean; declinedReasons?: readonly string[] }
  export function steerOutcome(steer: Steer): "declined" | "steered" | "unsent";
  export function steerSummary(steers: readonly Steer[]): string;
  export function foundLabel(findings: number | undefined): string;
  export function findingsOwner(id: string): string;
  export function historyRuleId(ranked?: RankedRule[]): string | null;
  export function historyTitle(id: string): string;
  export type HistoryEmpty = { kind: "noRules" } | { kind: "noSessions" } | { kind: "noViolations"; sessions: number } | { kind: "nothingInRange" };
  export function historyEmpty(ranked?: RankedRule[]): HistoryEmpty | null;
}

declare module "*/ui/repo-rules.js" {
  export interface RuleCounts { total: number; on: number }
  export function ruleCountsOf(entries: ReadonlyArray<object>): RuleCounts;
  export function repoTag(counts: RuleCounts | null): string | null;
  export function repoLine(repo: { setUp: boolean; started: boolean; checkoutCount: number }, counts: RuleCounts | null): string;
}

declare module "*/ui/repo-rule-counts.js" {
  export function repoRuleCounts(key: string): { total: number; on: number } | null;
  export function loadRepoRuleCounts(keys: readonly string[]): Promise<boolean>;
}

declare module "*/ui/settings-model.js" {
  export interface AgentStatus {
    state: string;
    tone: "on" | "warn" | "off" | "";
    command: { text: string; label: string } | null;
    problem?: string;
    data?: { text: string; warn: boolean; fix: string | null };
  }
  export function agentStatus(agent: {
    id: string; name: string; found: boolean; connected: boolean; problem: string | null;
    rerailData: { access: "kept-out" | "file-tools" | "open"; why: string; fix: string | null };
  }): AgentStatus;
  export function installedLabel(ms: number | null | undefined): string | null;
  export function releaseUrl(version: string): string;
  export function isNewerVersion(a: string, b: string): boolean;
  type ReleaseHealth = { version?: unknown; updateChannel?: unknown; update?: { latest?: unknown; checkedAt?: unknown } | null } | null | undefined;
  export function availableRelease(health: ReleaseHealth): string | null;
  export function releaseHeadline(health: ReleaseHealth, release: string): string;
  export function promotedNote(health: ReleaseHealth, release: string): string | null;
  export function preReleaseNote(health: { version?: unknown; updateChannel?: unknown } | null | undefined): string | null;
}

declare module "*/ui/render/rule-sheet-model.js" {
  export type AskIntent = "ask" | "check" | "scope" | "delivery";
  export const ASK: ReadonlyArray<[AskIntent, string]>;
  export const ASK_OPEN: Partial<Record<AskIntent, boolean>>;
  export interface AskRule { id: string; title: string; scope: string; mode: string }
  /** The toast once a rule's mode changed from `from` to `to` (the modes' names, Steer or Log). */
  export function modeSetText(from: string, to: string): string;
  /** The toast when a change to mode `to` did not save, given the error and how many of its writes saved before it. */
  export function modeFailedText(to: string, error: unknown, saved: number): string;
  export function askPrompt(rule: AskRule, intent: AskIntent): string;
  export function agentSeesPrompt(id: string, text: string): string;
  export const LOG_NOTE: string;
  export function askHint(rule: { copy: boolean | null }): string;
  export function agentSeesHint(rule: { copy: boolean | null; log: boolean }): string;
  export function fmtDay(t: number | null | undefined): string;
  export interface LibraryAttachment { sourceKind: "library_rule"; sourceId: string; folder: string }
  export function libraryAttachments(stored: object): LibraryAttachment[];
  export function canDelete(stored: object): boolean;
  export function canMoveToRepo(stored: object, hasCheckout?: boolean): boolean;
  export function canRemoveLocalCopy(stored: object, hasCheckout?: boolean): boolean;
  export function editedCopyNote(copiedFromRuleId: string): string;
  export function checkoutTargetLabel(checkoutPath: string | null | undefined, branch?: string | null): string;
  export function movePromptNote(checkoutPath: string | null | undefined, branch?: string | null): string;
  export function moveToRepoText(result: { relativePath?: string; checkoutPath?: string | null; branch?: string | null; alreadyInRepo?: boolean; warnings?: readonly string[] }): string;
  export function moveAllToRepoText(summary?: { moved?: number; alreadyInRepo?: number; failed?: number; checkoutPath?: string | null; branch?: string | null }): string;
  export function moveToRepoFailedText(error: unknown): string;
  export function cleanLocalCopyText(result: { cleaned?: boolean; detachedOnly?: boolean; waitingForMerge?: { defaultBranch: string | null; reason: string; diverged?: boolean } }): string;
  export function cleanWaitNote(wait: { defaultBranch?: string | null; reason?: string; diverged?: boolean } | null | undefined): string;
  export function cleanLocalCopyFailedText(error: unknown): string;
  export function deleteConsequences(input: { repo: string; pastViolations: number; on: boolean }): string[];
  export function splitPath(path: string | null | undefined): { file: string; dir: string };
}

declare module "*/ui/render/panel.js" {
  export function renderPanel(root: unknown): void;
  export function resetPanelScroll(): void;
}

declare module "*/ui/render/rules.js" {
  export function renderRuleTable(root: unknown, rules: readonly unknown[]): void;
}

declare module "*/ui/views/overview.js" {
  /** The Overview's banner of the `.rerail` rules Rerail turned off for their budget (decision 0796). */
  export function renderBudgetStops(root: unknown): void;
}

declare module "*/ui/render/rule-sheet-actions.js" {
  export const sheetState: {
    ruleId: string | null;
    agentEdit: boolean;
    delConfirm: boolean;
    movingId: string | null;
    cleaningId: string | null;
    cleanWait: { ruleId: string; defaultBranch: string | null; reason: string; diverged?: boolean } | null;
  };
  export function syncSheetState(id: string): void;
  export const ruleSheetActions: Record<string, (id?: string, button?: unknown) => unknown>;
}

declare module "*/ui/views/merge.js" {
  interface Patched { hidden: boolean; textContent: string; getAttribute(name: string): string | null; hasAttribute(name: string): boolean; setAttribute(name: string, value: string): void; removeAttribute(name: string): void }
  export function patchProblem(form: { querySelector(selector: string): Patched | null }, fields: { problem: string | null; field: "command" | "timeout" | null }): void;
  export function stripSignature(status: import("../../src/engine/index.js").MergeAssistStatus): string;
  /** The page's buttons by `data-act`: `maon` turns Merge Assist on in the scoped checkout. */
  export const actions: { maon(): Promise<void> };
}

declare module "*/ui/views/settings.js" {
  /** Settings' controls by `data-act`: the footer's switch and Follow .gitignore's. */
  export const actions: { presence(value: "compact" | "silent"): Promise<void>; gitignore(value: "on" | "off"): Promise<void> };
}

declare module "*/ui/views/create.js" {
  export interface CreateSuggestion { packId: string; name: string; reason: string }
  export function createSuggestions(
    recommendations: ReadonlyArray<{ packId: string; folder: string; reason: string }> | null,
    attachedPacks: ReadonlyMap<string, unknown> | null,
    packs: ReadonlyArray<{ id: string; name: string }> | null,
  ): CreateSuggestion[];
  export function render(root: unknown): void;
}

declare module "*/ui/first-open.js" {
  export type FirstOpenState = "no-repo" | "missing" | "not-set-up" | "stopped" | "no-packs" | "packs-no-session" | "mature";
  export interface RepositoryFacts { scoped: boolean; missing: boolean; setUp: boolean; stopped: boolean; ruleCount: number; sessionsEver: number }
  export function firstOpenState(facts: RepositoryFacts): FirstOpenState;
  export function bannerFor(state: FirstOpenState, welcomeDismissed: boolean): "stopped" | "welcome" | null;
  export function overviewBody(facts: { ruleCount: number; sessionsEver: number; topCount: number }): "no-rules" | "no-sessions" | "no-violations" | "lists";
  export function steerTally(activity: Record<string, { measured?: boolean; violations?: number; distinctViolations?: number; loggedViolations?: number; declinedViolations?: number; declinedLoggedViolations?: number; deliveredViolations?: number; declinedDeliveredViolations?: number; rerails?: number }>, sessions: { steers?: number } | null | undefined): { steers: number; violations: number };
  export function removedRuleTally(activity: Record<string, { measured?: boolean; violations?: number; distinctViolations?: number }>, has: (id: string) => boolean): { rules: number; violations: number };
  export function removedRulesNote(tally: { rules: number; violations: number }): string;
  export const TOP_RULES: number;
  export function topRules<R extends { id: string; title: string; fires: number }>(rules: readonly R[], limit?: number): R[];
  export function rulesOnSource(packCount: number, mineCount: number, customPackCount?: number): string;
  export function welcomeSources<P extends { name: string; publisher: string }>(packs: readonly P[]): { packs: P[]; customPacks: P[]; repoRules: boolean };
  export function welcomeButton(sources: { packs: readonly { id: string; name: string }[]; customPacks?: readonly { id: string }[]; repoRules: boolean }): { to: string; label: string };
  export const LIVE_MINUTES: number;
  export function liveState(session: { endedAt: number | null; startedAt: number; lastEventAt: number | null }, now: number): "live" | "stale" | null;
}

declare module "*/ui/merge-model.js" {
  type Status = import("../../src/engine/index.js").MergeAssistStatus;
  type Conflict = import("../../src/engine/index.js").Conflict;
  type Segment = string | { code: string };
  export function safePeerUrl(url: unknown, context?: { repositoryKey?: string; repository?: string | null }): string | null;
  export function openConflictCount(status: Status | null | undefined, dismissing?: Set<string>): number;
  export function githubText(github: Status["readiness"]["github"]): { ok: boolean; text: string };
  export function scannedWhat(lastScan: NonNullable<Status["lastScan"]>): string;
  export function scanSummary(before: Status | null, after: Status): string;
  export function readinessChecks(readiness: Status["readiness"]): Array<{ key: string; ok: boolean; text: Segment[] }>;
  export function writeError(error: unknown): string;
  export function quoted(text: string): string;
  export function conflictSections(status: Status, dismissing?: Set<string>): { open: Conflict[]; dismissed: Conflict[] };
  export function hunkLines(hunk: string): Array<{ kind: "add" | "del" | "meta" | "ctx"; text: string }>;
  export function dismissToast(conflict: Conflict): { done: string; fail: string };
  export function hookFailure(conflict: Conflict): string | null;
  type MergeAssistSettings = import("../../src/engine/index.js").MergeAssistSettings;
  export interface SettingsFields { command: string; timeout: string }
  export function settingsDraft(settings: MergeAssistSettings): SettingsFields;
  export function settingsChange(fields: SettingsFields): { body: MergeAssistSettings } | { problem: string; field: "command" | "timeout" };
  export function settingsSummary(settings: MergeAssistSettings): string;
  export interface FocusControl { act: string; i: string | null }
  export function refocusIndex(used: FocusControl & { index: number }, controls: readonly FocusControl[]): number;
}

declare module "*/ui/render/rule-changes.js" {
  type Changed = { origin: string; enabled: boolean; rule: { id: string; mode: string; title?: string; description?: string | null; scope?: object; clauses?: readonly object[] };
    addedAt: number | null; updatedAt: number | null; copiedFromRuleId: string | null };
  /** The rules created by you that were added or edited after `since`; a rule both added and edited counts as added. */
  export function changedSince<T extends Changed>(rules: readonly T[], since: number): { added: T[]; edited: T[] };
  /** "2 added and 1 edited". */
  export function changeCounts(changes: { added: readonly object[]; edited: readonly object[] }): string;
  /** "set to Steer", "set to Log", or the counts of each. */
  export function setToText(rules: readonly Changed[]): string;
  /** When a rule created by you was last edited, if that was after it was added. */
  export function lastEditedAt(stored: Changed): number | null;
  /** The edited copy of `stored` among `rules` that runs in its place: the newest that is on. */
  export function editedCopyIn<T extends Changed>(rules: readonly T[], stored: Changed): T | null;
  /** What the toast says once rule `stored` is deleted from `repo`. */
  export function deletedText(stored: Changed, repo: string): string;
  /** The pack's rules that are off while their edited copy runs in their place, each with that copy. */
  export function editedIn(pack: { id: string } | null): { original: Changed; copy: Changed }[];
  /** The sections of a rule's details that an edit changed, in the details' order. */
  export function changedParts(was: Changed, now: Changed): string[];
}

declare module "*/ui/models/pack-updates.js" {
  type Stored = { rule: { id: string } };
  /** A rule an update removed while it was on, as the record names it. */
  export interface RemovedRule { id: string; packId: string; title: string; why: string; violations: number }
  /** What one update did to one pack: each list is the update's own, taken when it ran. */
  export interface UpdatedPack {
    id: string; name: string; from: string; to: string; added: string[]; updated: Array<{ id: string; change: string }>;
    removed: RemovedRule[]; moved: Array<{ id: string; from: string }>;
  }
  export interface RetiredPack { id: string; name: string; into: string }
  /** One update as the page keeps it. */
  export interface PackUpdate {
    at: number; core: { from: string; to: string } | null; packs: UpdatedPack[]; retired: RetiredPack[]; newRulesSetToLog: boolean;
    fresh: Set<string>; changed: Map<string, string>; removed: RemovedRule[]; moved: Map<string, { id: string; name: string }>;
  }
  /** What the updates did to one pack in this repository. */
  export interface PackChanges<R extends Stored = Stored> {
    pack: { id: string; name: string; from: string; to: string }; at: number; since: number; times: number;
    fresh: R[]; changed: R[]; removed: RemovedRule[]; moved: R[]; retired: RetiredPack[];
  }
  export const MARK_DAYS: number;
  export const NAMED_PACKS: number;
  export function toPackUpdates(raw: unknown): PackUpdate[];
  export function lastUpdate(): PackUpdate | null;
  export function marksEnd(update: PackUpdate): number;
  export function marksOver(update: PackUpdate): boolean;
  export function markedUpdates(): PackUpdate[];
  export function newIn(stored: Stored): PackUpdate | undefined;
  export function updatedIn(stored: Stored): PackUpdate | undefined;
  export function movedIn(stored: Stored): PackUpdate | undefined;
  export function isNew(stored: Stored): boolean;
  export function isUpdated(stored: Stored): boolean;
  export function isMoved(stored: Stored): boolean;
  export function changesOf(from: readonly PackUpdate[]): PackChanges[];
  export function markedChanges(): PackChanges[];
  export function asPackSets(stored: Stored): boolean;
  /** How rules are set now, as the pieces of a list: `[14, "steer"]`, `[4, "log"]`, `[1, "is off"]`. */
  export function modesOf(rules: readonly Stored[]): Array<[number, string]>;
  export function answeredLog<R extends Stored>(fresh: readonly R[]): R[];
  export function dayOf(time: number): string;
  export function headline(entries: readonly PackChanges[]): string;
  /** The pieces of a notice's paragraph; `wrap(kind, words)` turns a count into its link. */
  export function countsOf(fresh: readonly Stored[], changed: readonly Stored[], wrap?: (kind: "new" | "updated", words: string) => unknown): unknown[];
  export function tickOf(kind: "new" | "updated" | "moved", update?: PackUpdate | null): string;
  export function tickHas(value: string, stored: Stored): boolean;
  export function tickListsNew(value: string): boolean;
  export function tickLabel(value: string): string;
  /** The update that removed rule `id` while it was on, with the rule as the record names it. */
  export function removedBy(id: string): { rule: RemovedRule; update: PackUpdate } | null;
}

declare module "*/ui/render/pack-updates.js" {
  type Stored = { rule: { id: string } };
  type Row = [string, unknown];
  /** Overview's notice of what the updates still marked changed; null when there is none, or it was closed. */
  export function packUpdateNotice(): HTMLElement | null;
  export function packUpdateNoticeKey(): string;
  /** A pack's notice, or with no pack the one notice of the language's page that shows. */
  export function packUpdateNote(pack: { id: string; name?: string } | null | undefined): HTMLElement | null;
  export function packUpdateNoteKey(pack: { id: string } | null | undefined): string;
  /** A row's "New" or "Updated" label, into `span`. */
  export function rowMark(span: HTMLElement, stored: Stored): void;
  /** The line over rule table `table` that sets the new rules among `shown` together. */
  export function bulkBar(table: HTMLElement, shown: readonly Stored[], pack: { id: string } | null | undefined): void;
  /** Settings' row for the last update's record; null while Rerail has recorded none. */
  export function lastUpdateRow(): HTMLElement | null;
  export function lastUpdateKey(): string;
  /** A rule's Source rows, with when it arrived or was updated with an update. */
  export function updateRows(rows: Row[], stored: Stored, fmtDay: (time: number) => string): Row[];
  export function updateRowsKey(stored: Stored): string;
  /** What History says of a rule an update removed; null for any other rule. */
  export function removedMark(id: string): HTMLElement | null;
  export function removedMarkKey(id: string): number | null;
  export const packUpdateActions: Record<"pudismiss" | "pumore" | "purecord" | "purecordopen" | "putolog" | "putosteer" | "puoff", () => void>
    & Record<"pudismisspack" | "pushownew" | "pushowupdated" | "pushowmoved" | "pushowpack" | "pushowlanguage" | "puhistory", (target: string) => void>;
}

declare module "*/ui/render/enforcement.js" {
  type Stored = { rule: { mode: string }; enabled?: boolean; configError?: string | null; inactive?: { reason: string } | null };
  export const MODE_CHANGE_HINT: string;
  export const MODE_CHOICES: Array<[mode: "steer" | "log", label: string]>;
  export function enforcementOf(stored: Stored): { kind: "log" | "steer" | "none"; glyph: string | null; label: string; tip: string };
  export function modeEnforcementOf(stored: Stored): { kind: "log" | "steer"; glyph: string; label: string; tip: string };
}
