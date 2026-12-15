/**
 * The repository-owned rule model: the types every module agrees on.
 *
 * A repository owns its rule configuration. It is recognised on this machine by its key and has checkouts
 * a repository, optionally in one folder. Rule settings change a rule's or a pack's `on` / `mode` / `suppressions`,
 * or a rule's option values (`config`), and belong to the repository or to one checkout. Precedence per field
 * (per option for `config`): this checkout, its parent checkouts (nearest first), the repository; within one owner
 * the deepest folder; within one folder the rule before its pack; then the pack's starting value, then the rule's
 * own default.
 */
import type { CodeRuleDslValue } from "../code-rule/code-rule.js";
import type { RuleMode } from "./rule-mode.js";
import type { RulePack } from "./rule-packs.js";
import type { JsonRuleDocument, RuleDocument } from "./rule-store.js";

/** `remote:<host>/<path>` from the normalised `origin` (or sole) remote address, else `clone:<clone id>`. */
export type RepositoryKey = string;

export interface RepositoryRecord {
  readonly repositoryKey: RepositoryKey;
  readonly displayName: string;
  /** Other keys that resolve to this repository (renames, ssh host aliases, mirrors). */
  readonly aliases: readonly RepositoryKey[];
  /** When set-up ran; `null` means Not set up, and nothing runs. */
  readonly configuredAt: number | null;
  readonly started: boolean;
  /** Whether audits leave out files Git ignores; true until turned off. */
  readonly followGitignore: boolean;
  /** Whether Merge Assist is on for the repository's checkouts; off until a person turns it on. */
  readonly mergeAssist: boolean;
  readonly createdAt: number;
  readonly updatedAt: number;
}

export interface CheckoutRecord {
  /** Physical (symlink-resolved) git top-level of the checkout. */
  readonly checkoutPath: string;
  readonly repositoryKey: RepositoryKey;
  /** The id git already gives the clone (`rerail-repository-id` in the git common dir). */
  readonly cloneId: string;
  /** `null` follows the parent checkout, then the repository. */
  readonly started: boolean | null;
  readonly createdAt: number;
  readonly lastSeenAt: number;
}

/** A recorded (or passively looked-up) checkout. */
export interface CheckoutContext {
  readonly checkoutPath: string;
  readonly repositoryKey: RepositoryKey;
  /** `null`: the clone has no id file yet (passive lookup only); `recordCheckout` always returns a string. */
  readonly cloneId: string | null;
  /** False for a folder outside git (identity in `<folder>/.rerail/repository-id`). */
  readonly git: boolean;
  /** True for a clone's main checkout, false for a linked worktree. */
  readonly main: boolean;
  /**
   * On Windows, for a folder outside git reached under another spelling than the disk stores (a mapped or `subst` drive
   * letter, another letter case): the key Rerail 0.1.4 and earlier recorded it under, the folder as spelt, where the
   * start or stop they saved for it stays. Absent where the two keys agree.
   */
  readonly earlierCheckoutPath?: string;
  /**
   * Set only by a lookup, where the clone id file there is one Rerail refuses (empty, damaged, cut off, no regular file,
   * not readable): its words. The checkout is then the one recorded at its path, and `recordCheckout` throws them for it
   * until the file holds an id again.
   */
  readonly idRefused?: string;
  /**
   * Set with {@link idRefused} where the row recorded at the checkout's path decided: the clone id it was recorded with,
   * the one the file has to hold again.
   */
  readonly recordedCloneId?: string;
}

/** `not-set-up`: started, but the repository has no configuration, so nothing runs. */
export const REPOSITORY_START_STATES = ["started", "stopped", "not-set-up"] as const;
export type RepositoryStartState = (typeof REPOSITORY_START_STATES)[number];

const RUNNING_START_STATES: readonly string[] = ["started", "not-set-up"];

/** Whether Rerail runs in a checkout in `state`, set up or not. `state` may be a daemon's or the CLI's answer, as text. */
export function rerailRunsIn(state: string): boolean {
  return RUNNING_START_STATES.includes(state);
}

export interface RepositoryStatus {
  readonly started: boolean;
  readonly setUp: boolean;
  readonly startedBy: "checkout" | "parent" | "repository";
}

export const RULE_SOURCE_KINDS = ["pack", "rerail_rule", "library_rule"] as const;
export type RuleSourceKind = (typeof RULE_SOURCE_KINDS)[number];

export const RULE_SETTING_OWNER_KINDS = ["repository", "checkout"] as const;
export type RuleSettingOwnerKind = (typeof RULE_SETTING_OWNER_KINDS)[number];

export const RULE_SETTING_TARGET_KINDS = ["rule", "pack"] as const;
export type RuleSettingTargetKind = (typeof RULE_SETTING_TARGET_KINDS)[number];

/** Whether a linter's suppression comment (`// eslint-disable-line`, `# noqa`, ...) silences a ported rule. */
export const RULE_SUPPRESSIONS = ["honour", "ignore"] as const;
export type RuleSuppressions = (typeof RULE_SUPPRESSIONS)[number];

/**
 * Where a rule setting came from, when not from a person or an agent: `lint-config`, the repository's own lint config,
 * read by set-up or `rerail packs calibrate`. A setting of no origin is a person's (or an agent's), and calibrating
 * never changes it.
 */
export const RULE_SETTING_ORIGINS = ["lint-config"] as const;
export type RuleSettingOrigin = (typeof RULE_SETTING_ORIGINS)[number];

/** Option values for a code rule by Rerail, by option name: they replace the values its `define.options` declare. */
export type RuleConfig = Readonly<Record<string, CodeRuleDslValue>>;

export type SettingOwner =
  | { readonly kind: "repository"; readonly repositoryKey: RepositoryKey }
  | { readonly kind: "checkout"; readonly checkoutPath: string };

/** Adds a pack, a By Rerail rule or a library rule to a repository, in `folder` (`""` = whole repository). */
export interface RuleAttachment {
  readonly repositoryKey: RepositoryKey;
  readonly folder: string;
  readonly sourceKind: RuleSourceKind;
  readonly sourceId: string;
}

/**
 * Changes `on`, `mode` and/or `suppressions` of a rule or a whole pack, or the option values (`config`) of one rule
 * by Rerail; `null` (or omitted) leaves the field to the next owner.
 */
export interface RuleSetting {
  readonly owner: SettingOwner;
  readonly folder: string;
  readonly targetKind: RuleSettingTargetKind;
  readonly targetId: string;
  readonly on: boolean | null;
  readonly mode: RuleMode | null;
  readonly suppressions?: RuleSuppressions | null;
  readonly config?: RuleConfig | null;
  /** Where the setting came from; omitted: a person's or an agent's, so any write that omits it makes the row theirs. */
  readonly origin?: RuleSettingOrigin;
}

/** What decided one field of an effective rule. */
export type Decider =
  | { readonly by: "checkout"; readonly checkoutPath: string; readonly folder: string; readonly target: RuleSettingTargetKind }
  | { readonly by: "repository"; readonly folder: string; readonly target: RuleSettingTargetKind }
  | { readonly by: "pack-start"; readonly packId: string }
  | { readonly by: "rule-default" };

export interface EffectiveRule {
  readonly document: RuleDocument;
  /** Where the rule comes from. A rule in an attached pack belongs to that pack even if also attached alone. */
  readonly source: { readonly kind: RuleSourceKind; readonly id: string; readonly packId: string | null };
  /** Folder of the attachment that made the rule present. */
  readonly attachmentFolder: string;
  readonly on: boolean;
  readonly mode: RuleMode;
  /** `ignore`: no linter suppression comment silences the rule. Defaults from the pack's `honourSuppressionComments`. */
  readonly suppressions: RuleSuppressions;
  /**
   * Option values set by rule settings, merged per option; `null` when no setting sets one. Applies to code rules by
   * Rerail, wherever the rule runs in the checkout: only a setting for the whole repository (folder `""`) sets it.
   */
  readonly config: RuleConfig | null;
  /** Why `config` could not be applied to the document (an option it no longer declares, ...); the rule runs nowhere. */
  readonly configError: string | null;
  /**
   * Why this Rerail does not run the document its pack ships (`RuleCatalog.notRun`); the rule runs nowhere, whatever
   * `on` says, until the pack's next version.
   */
  readonly notRun: string | null;
  readonly decidedBy: {
    readonly on: Decider;
    readonly mode: Decider;
    readonly suppressions: Decider;
    /** The setting that decided each option in `config`. */
    readonly config: Readonly<Record<string, Decider>>;
  };
  readonly revision: number;
  readonly payloadHash: string;
}

/**
 * An attachment whose target can't be resolved; reported, never thrown. `being-read`: a rule created by you whose
 * `.rerail` file the daemon is still reading (`rr-rule-reads.ts`), which runs once that read lands.
 */
export interface UnavailableReference {
  readonly sourceKind: RuleSourceKind;
  readonly sourceId: string;
  readonly folder: string;
  readonly reason: "missing" | "being-read" | "conflicts-with-library";
}

/** The effective configuration for one checkout. Empty unless the checkout is started and its repository set up. */
export interface CheckoutRuleSet {
  readonly checkout: CheckoutContext;
  readonly status: RepositoryStatus;
  /** Changes whenever anything that could change `rulesFor` / `conversationRules` changes. */
  readonly signature: string;
  /** Code rules for one path relative to the checkout root. */
  rulesFor(relativePath: string): readonly EffectiveRule[];
  /** Conversation rules for the session's starting folder (relative to the checkout root). */
  conversationRules(startFolder: string): readonly EffectiveRule[];
  readonly unavailable: readonly UnavailableReference[];
}

export interface LibraryRule {
  /** The rule; one written in `.rerail` as the engine read it from its files beside the database. */
  readonly document: RuleDocument;
  readonly revision: number;
  readonly payloadHash: string;
  /** Set when the rule is an edited copy of a By Rerail rule. */
  readonly copiedFromRuleId: string | null;
  readonly createdAt: number;
  readonly updatedAt: number;
  /** Whether a coding agent wrote the rule as it is now; a person's write clears it (`library_rules.changed_by_agent`). */
  readonly changedByAgent: boolean;
}

/** Schema wording for install refusals. The symbol keeps it out of serialized catalog responses. */
export const packInstallReason = Symbol("packInstallReason");

/**
 * Set on a skipped pack left out for its core range: the range its `package.json` gives is not one this core is in, a
 * range that cannot be read included. Another version of it may fit, where a pack left out for another reason does not.
 * The symbol keeps it out of serialized catalog responses, whose schema is strict.
 */
export const packCoreRange = Symbol("packCoreRange");

/** An installed pack the catalog left out, and why. */
export interface SkippedRulePack {
  /** The pack's directory. */
  readonly path: string;
  /** The npm package and version its `package.json` names, where it can be read. */
  readonly packageName: string | null;
  readonly version: string | null;
  readonly reason: string;
  readonly [packInstallReason]?: string;
  /**
   * Set when it is left out only while the daemon reads a `.rerail` rule file of it (`rr-rule-reads.ts`): nothing is
   * wrong with it, and it loads once that read lands.
   */
  readonly beingRead?: true;
  readonly [packCoreRange]?: true;
}

/** The rules and packs installed on this machine (`rule-catalog.ts`). */
export interface RrPolicySource {
  readonly id: string;
  readonly path: string;
  readonly payloadHash: string;
  readonly mode: RuleMode;
  readonly inputs: readonly { path: string; sha256: string | null }[];
}

/** One personal rule loaded from `$RERAIL_HOME/rules/` alongside its targeting from `$RERAIL_HOME/config.json`. */
export interface PersonalRuleEntry {
  readonly ruleId: string;
  readonly document: RuleDocument;
  readonly fileName: string;
  readonly filePath: string;
  /** Repository keys/aliases or `"*"` for all repositories; `[]` means unattached. */
  readonly repositories: readonly string[];
  readonly folders: readonly string[];
  readonly repositoryFolders?: Readonly<Record<string, readonly string[]>>;
  readonly copiedFromRuleId: string | null;
  readonly changedByAgent: boolean;
  readonly revision: number;
  readonly payloadHash: string;
  readonly createdAt: number;
  readonly updatedAt: number;
}

/** One local personal pack declared in `$RERAIL_HOME/config.json` (`packs[]`). */
export interface PersonalPackEntry {
  readonly pack: RulePack;
  readonly documents: ReadonlyMap<string, RuleDocument>;
  readonly sources: ReadonlyMap<string, unknown>;
  readonly notRun: ReadonlyMap<string, string>;
  readonly repositories: readonly string[];
  readonly folders: readonly string[];
  readonly config?: RuleConfig;
  /** Validated per-rule option values resolved from `config` via `declaredPackRuleConfigs`. */
  readonly ruleConfigs?: ReadonlyMap<string, RuleConfig>;
}

/** Personal rules and packs loaded from `$RERAIL_HOME/rules/` and `$RERAIL_HOME/config.json`. */
export interface PersonalCatalog {
  readonly home: string;
  readonly defaultLocation: "team" | "personal";
  readonly rules: ReadonlyMap<string, PersonalRuleEntry>;
  readonly packs: readonly PersonalPackEntry[];
  readonly skipped: readonly SkippedRulePack[];
  readonly digest: string;
  /** True when `$RERAIL_HOME/personal-rules-migration.json` exists, so archived SQLite `library_rules` rows are ignored. */
  readonly migrated: boolean;
  /** Non-null when `$RERAIL_HOME/config.json` could not be read or failed validation. */
  readonly configError: string | null;
}

/** A personal rule targeting a repository that is currently shadowed by a team rule in `<repo>/.rerail/rules/`. */
export interface ShadowedPersonalRule {
  readonly ruleId: string;
  readonly title: string;
  readonly kind: "code" | "conversation" | "rerail";
  readonly fileName: string;
  readonly filePath: string;
  readonly folders: readonly string[];
  readonly shadowedBy: "worktree";
}

export interface RuleCatalog {
  readonly rrPolicies?: readonly RrPolicySource[];
  readonly documents: ReadonlyMap<string, RuleDocument>;
  readonly packs: ReadonlyMap<string, RulePack>;
  /** Rule id → id of the pack that holds it (a rule is in at most one pack). */
  readonly packOf: ReadonlyMap<string, string>;
  /**
   * Rule id → the code rule's document as written, its `$option` references unresolved (`documents` holds it
   * resolved). A rule setting's `config` is applied to this one.
   */
  readonly sources: ReadonlyMap<string, unknown>;
  /** Changes whenever a pack is added, removed or updated. */
  readonly digest: string;
  /** Installed packs left out because they failed a check; the others load. */
  readonly skipped: readonly SkippedRulePack[];
  /**
   * Rule id → why this Rerail does not run that rule of a loaded pack: it reads a token parsed files now leave out
   * (`readsLeftOutToken`). The rule stays in `documents` and keeps its settings; it is shown as not running.
   */
  readonly notRun: ReadonlyMap<string, string>;
  /** Personal rules and packs loaded from `$RERAIL_HOME/rules/` and `$RERAIL_HOME/config.json`, when attached. */
  readonly personal?: PersonalCatalog;
}

/**
 * Native placement of one compiled code rule in one checkout: for a path, the entry with the deepest folder that
 * contains it decides; `mode: null` means off there. A path no entry contains is not evaluated. `suppressions:
 * "ignore"` means no linter suppression comment silences a violation there; omitted means honour. Folders are
 * normalised (see {@link normalizeFolder}); entries are sorted by folder.
 */
export interface CodeRulePlacementEntry {
  readonly folder: string;
  readonly mode: RuleMode | null;
  readonly suppressions?: "ignore";
}
export type CodeRulePlacement = readonly CodeRulePlacementEntry[];

/**
 * Who is calling the API: `/api` callers are people, `/mcp` callers are coding agents. An agent's checkout scopes the
 * history its tools return to its own repository and keeps the person's choices (Follow .gitignore off, set-up
 * repositories' rules) out of its reach; it is not authentication, since any local process can call `/api`.
 */
export type ApiCaller =
  | { readonly kind: "person" }
  | { readonly kind: "agent"; readonly checkout: string | undefined; readonly folder: string };

/** Header the MCP bridge sends on every request: the URI-encoded real path of the folder it was started in. */
export const CALLER_CWD_HEADER = "x-rerail-caller-cwd";

/**
 * A folder relative to the repository root, in POSIX form: `""` is the whole repository, otherwise no leading or
 * trailing `/`, no `.` or `..` segments. Throws on an absolute path or `..`.
 */
export function normalizeFolder(folder: string): string {
  const posix = folder.replaceAll("\\", "/").trim();
  if (posix.startsWith("/") || /^[A-Za-z]:\//.test(posix)) throw new Error(`Folder must be relative to the repository: ${folder}`);
  const segments = posix.split("/").filter(segment => segment !== "" && segment !== ".");
  if (segments.includes("..")) throw new Error(`Folder must stay inside the repository: ${folder}`);
  return segments.join("/");
}

/** Whether `folder` (normalised) contains `path` (relative to the repository root, POSIX). `web` does not contain `web2/x`. */
export function folderContains(folder: string, path: string): boolean {
  return folder === "" || path === folder || path.startsWith(`${folder}/`);
}
