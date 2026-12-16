/**
 * Page-side derivations from a rule as `toStoredRules` maps it from `GET /api/repository/rules`. Nothing
 * here is persisted; the rule document, its effective `mode`, `origin`, `source` and per-folder states are the inputs.
 */
import { checkoutOf, collapse, fmt, limitLabel, plural, shortStamp } from "./format.js";

/** `origin`: "pack" for rules that come in an installed rule pack, "user" for rules created by you (the library). */
export const isFromPack = stored => stored.origin === "pack";

/**
 * Whether a pack (`GET /api/rule-packs`) is one of Rerail's own, as published: any other publisher is a third party
 * Rerail has not reviewed, and a pack installed from a folder or tarball (`installedFrom`) is whatever that folder
 * says it is.
 */
export const isRerailPack = pack => pack.publisher === "rerail" && pack.installedFrom === undefined;
/** Whether a pack is the checkout's own rules (`.rerail/rules`): never installed or added, it runs in that worktree alone. */
export const isWorktreePack = pack => pack.publisher === "worktree";
/**
 * Whether a pack is a custom pack: a folder of rules kept in the repo, which the repo's `.rerail/packs.json` lists by
 * `path`. The daemon marks such a pack with that path (`repositoryPath`), whatever its publisher: a listed folder with
 * its own pack.json keeps that file's. People get it with the repo, so it is not added or removed from the dashboard,
 * and the menu lists it with Custom rules.
 */
export const isCustomPack = pack => pack?.repositoryPath !== undefined;
export const CUSTOM_PACK = "Custom pack";
/**
 * The list of the rules that come from no installed pack: the checkout's own (`.rerail/rules`) and the ones kept on
 * this computer (the library). It is named for what it holds, never for who wrote a rule: Rerail cannot know that.
 */
export const CUSTOM_RULES = "Custom rules";
/** The two places a custom rule lives, as its details say them. Search rules' Source filter says In the repo for every custom rule and custom pack. */
export const IN_REPO = "In the repo";
export const ON_COMPUTER = "On this computer";
/**
 * Who publishes a pack, as the page names it: "By Rerail", "In this repository", "By @acme · not reviewed", and for one
 * installed from a folder or tarball "From a folder · not reviewed" (a third party's: "By @acme · From a folder · not
 * reviewed"). A third party is always marked as one, so a scope that reads like Rerail's (`@rerail`) is never mistaken
 * for it, and a folder never passes for Rerail's published pack whatever its package.json says.
 */
export const publisherLabel = pack => {
  if (isWorktreePack(pack)) return "In this repository";
  if (isRerailPack(pack)) return "By Rerail";
  const by = pack.publisher === "rerail" ? "" : `By ${pack.publisher} · `;
  return pack.installedFrom === undefined ? `${by}not reviewed` : `${by}From a ${pack.installedFrom} · not reviewed`;
};
/**
 * A pack as a rule's origin names it: its name, with its publisher when that is a third party ("Acme SQL · By @acme ·
 * not reviewed"). The checkout's own rules are listed in Custom rules, so that is their origin's name.
 */
export const packOriginName = pack => (isWorktreePack(pack) ? CUSTOM_RULES : isRerailPack(pack) ? pack.name : `${pack.name} · ${publisherLabel(pack)}`);

/** The origin of a rule that came in a rule pack this page does not know (its pack was removed): no publisher is claimed. */
export const UNKNOWN_PACK_ORIGIN = "From a rule pack";

/**
 * The files of the worktree at `checkoutPath` in its `.rerail/rules` (or its `.rerail/rerail.json` repository version
 * manifest, including one propagated from its repository's main checkout) that were left out (`GET /api/rule-packs`
 * `skipped`), each by its name in the folder (the folder's own name when the whole folder was), with why. Manifest
 * entries carry `manifest`: `"checkout"` for this checkout's own `.rerail/rerail.json`, `"main"` when propagated from
 * a main checkout into a linked worktree, or `"repository"` in repository scope. A file left out only while Rerail
 * reads it (`beingRead`) is not: nothing is wrong with it, and it loads once read.
 */
export function worktreeLeftOut(skipped, checkoutPath) {
  const slashed = path => path.replaceAll("\\", "/");
  const root = checkoutPath === undefined || checkoutPath === null ? null : slashed(checkoutPath).replace(/\/$/u, "");
  const folder = root === null ? null : `${root}/.rerail/rules`;
  return skipped.flatMap(({ path, reason, beingRead }) => {
    if (beingRead === true) return [];
    const at = slashed(path);
    if (at === ".rerail/rerail.json" || at.endsWith("/.rerail/rerail.json")) {
      const manifest = root === null
        ? "repository"
        : (at === ".rerail/rerail.json" || at === `${root}/.rerail/rerail.json` ? "checkout" : "main");
      return [{ file: ".rerail/rerail.json", reason, manifest }];
    }
    if (folder === null) return [];
    if (at === folder) return [{ file: ".rerail/rules", reason }];
    return at.startsWith(`${folder}/`) ? [{ file: at.slice(folder.length + 1), reason }] : [];
  });
}

/** Whether a manifest left-out reason asks for another Rerail version rather than fixing the file itself. */
const isManifestVersionMismatch = reason => typeof reason === "string" && reason.startsWith("This repository needs Rerail ");

/**
 * Heading and footer hint for Overview's left-out banner (`worktreeLeftOut`). Distinguishes this checkout's own (or
 * repository-scoped) `.rerail/rerail.json` from a main checkout's propagated manifest, excludes manifest entries from
 * the `.rerail/rules` file count, and keeps the "Fix the file" hint whenever any rule file or invalid/unreadable
 * manifest needs editing (omitting it only when every entry is a Rerail version mismatch).
 */
export function leftOutBanner(leftOut) {
  if (leftOut.length === 0) return null;
  const manifests = leftOut.filter(entry => entry.manifest !== undefined);
  const ruleFiles = leftOut.filter(entry => entry.manifest === undefined);
  const ownManifest = manifests.some(entry => entry.manifest === "checkout" || entry.manifest === "repository");
  const mainManifest = manifests.some(entry => entry.manifest === "main");
  const r = ruleFiles.length;
  let heading;
  if (manifests.length === 0) {
    heading = `${fmt(r)} ${plural(r, "file")} in the repo's .rerail/rules ${r === 1 ? "was" : "were"} left out, so ${r === 1 ? "its rule does" : "their rules do"} not run.`;
  } else if (ownManifest && r === 0) {
    heading = "This repository's .rerail/ configuration was left out, so its rules do not run.";
  } else if (ownManifest) {
    heading = `This repository's .rerail/ configuration and ${fmt(r)} ${plural(r, "file")} in the repo's .rerail/rules were left out, so those rules do not run.`;
  } else if (mainManifest && r === 0) {
    heading = "The main checkout's recorded rules were left out, so they do not run in this checkout.";
  } else {
    heading = `The main checkout's recorded rules and ${fmt(r)} ${plural(r, "file")} in this checkout's .rerail/rules were left out, so those rules do not run.`;
  }
  const fixHint = leftOut.some(entry => entry.manifest === undefined || !isManifestVersionMismatch(entry.reason));
  return { heading, fixHint };
}

/** Pack category as the origin chip names it: "By Rerail · Language", "By Rerail · Repository". */
const CATEGORY_LABEL = { language: "Language", framework: "Framework", repository: "Repository" };
export const categoryLabel = category => CATEGORY_LABEL[category] ?? "";

/** A pack rule's risk (`dimensions.risk`, `RULE_RISKS` in src/engine/catalog/rule-packs.ts) as the dashboard names it, in that order. */
export const RISK_LABELS = [
  ["security", "Security"],
  ["data-safety", "Data safety"],
  ["availability", "Availability"],
  ["correctness", "Correctness"],
  ["performance", "Performance"],
  ["maintainability", "Maintainability"],
  ["test-quality", "Test quality"],
];
const RISK_LABEL = Object.fromEntries(RISK_LABELS);
export const riskLabel = risk => RISK_LABEL[risk] ?? risk;

/** The tags whose name is not their id written as words (`RULE_TAGS` in src/engine/catalog/rule-schema.ts). */
const TAG_LABEL = { http: "HTTP", datetime: "Dates and times" };
/** A rule's tag as the dashboard names it: its id as words, capitalised (`error-handling` is "Error handling"). */
export const tagLabel = tag => TAG_LABEL[tag] ?? `${tag.charAt(0).toUpperCase()}${tag.slice(1).replaceAll("-", " ")}`;

/**
 * Whether the rule runs: switched on, its options apply to its document, and Rerail runs that document. A rule whose
 * stored options no longer apply (`configError`), or that Rerail keeps but never evaluates (`inactive`: a language not
 * read yet, a pack version's form this Rerail no longer runs, or a conversation rule while the daemon runs without
 * them), is left out of the compiled set, so it is not counted as on.
 */
export const isRunning = stored => stored.enabled && !stored.configError && !stored.inactive;

/** Whether Rerail turned the rule off because a run of it passed its budget (decision 0796): the person's setting keeps it on. */
export const isBudgetStopped = stored => stored.inactive?.code === "budget-stop";

/**
 * What the dashboard says of a rule Rerail turned off for its budget (decision 0796), in two short sentences: what
 * happened, from the stop's facts, and what brings it back. The API's `reason`, written for a coding agent and the
 * command line, says the same at length; it stands in where the facts are missing.
 */
export function budgetStopWords(stored) {
  const { passedIn, budget, since, reason } = stored.inactive;
  if (budget === undefined || passedIn === undefined || since === undefined) return { what: reason, fix: "" };
  const limit = budget.kind === "deadline" ? `${limitLabel(budget.deadlineMs)} deadline` : `${budget.memoryMib} MiB memory cap`;
  // The value to beat, in the setting's own unit: the limit above is rounded for reading.
  const raise = budget.kind === "deadline"
    ? `raise RERAIL_RR_DEADLINE_MS above ${budget.deadlineMs} (milliseconds)`
    : `raise RERAIL_RR_MEMORY_MB above ${budget.memoryMib}`;
  return {
    what: `A run in ${checkoutOf({ checkout: passedIn }).name} passed its ${limit} on ${shortStamp(since)}. It stays on in your settings, but no checkout runs it until you act.`,
    fix: `To run it again, ${raise} and restart the daemon. Or narrow its folders and choose Try again.`,
  };
}

/** The dashboard's words for a budget stop, as one hover text. */
function budgetStopText(stored) {
  const { what, fix } = budgetStopWords(stored);
  return fix === "" ? what : `${what} ${fix}`;
}

/** Why a rule switched on runs nowhere, in a sentence; null when it runs, or is off. */
export function notRunningReason(stored) {
  if (!stored.enabled) return null;
  if (stored.configError) return `Its options don't apply: ${stored.configError}`;
  if (isBudgetStopped(stored)) return budgetStopText(stored);
  return stored.inactive?.reason ?? null;
}

const titles = new WeakMap();
/**
 * Sentence the row leads with: the rule's title; else a conversation rule's reference, a file rule's first clause's
 * message, a `.rerail` rule's description, else its id.
 */
export function ruleTitle(stored) {
  let title = titles.get(stored);
  if (title === undefined) {
    title = collapse(stored.rule.title) || collapse(untitledLead(stored)) || stored.rule.id;
    titles.set(stored, title);
  }
  return title;
}

/** What a rule with no title is led by: a conversation rule's reference, a JSON code rule's first message, a `.rerail` rule's description. */
function untitledLead(stored) {
  if (stored.kind === "conversation") return stored.rule.reference;
  // A `.rerail` rule's messages are written in its file, which the dashboard is not given clause by clause.
  if (stored.kind === "rerail") return stored.rule.description;
  return stored.rule.clauses[0]?.violation?.message;
}

/** `rule.id` before the first `:`; the whole id when it has none. */
export function rulePrefix(id) {
  const i = id.indexOf(":");
  return i < 0 ? id : id.slice(0, i);
}

/** Every rule, either kind, carries one mode: what Rerail does on a violation. */
export const ruleMode = stored => stored.rule.mode;

/** A mode as the dashboard names it. Block steers until blocking ships, so it says so wherever a rule is on it. */
export const MODE_LABEL = { log: "Log", steer: "Steer", block: "Block (steers for now)" };
export const modeLabel = stored => MODE_LABEL[ruleMode(stored)] ?? ruleMode(stored);
export const isLog = stored => ruleMode(stored) === "log";
/**
 * How Rerail handled one past violation, as recorded then (the rule may have changed mode since): logged when the
 * audit ran in Log mode or the rule was in Log mode; steered when a steer of it reached the coding agent (`delivered`,
 * read from the ledger's receipts, as the session's own Steered count is); unsent when it was on Steer and no steer of
 * it has reached the agent: Rerail dropped it (a newer edit of its file, or the session's end) or has yet to send it,
 * or the repository's own audit found it, with no session. An answer without `delivered` (an older daemon's) reads
 * steered. Block shows as Steered (not in this version).
 */
export const violationOutcome = finding => (finding.logged ? "logged" : finding.delivered === false ? "unsent" : "steered");

/** One sentence per mode, as the rule panel explains it. */
export const MODE_PLAIN = {
  log: "Rerail only records it, for you to review. Your coding agent isn’t told.",
  steer: "Rerail tells your coding agent as it works, so it fixes it.",
  block: "Block is not in this release. Rerail steers instead.",
};

/** Whether a stored rule is in pack `packId` here: the pack added it at one of its folders. */
export const inPack = (rule, packId) => rule.folderStates.some(state => state.source?.kind === "pack" && state.source.id === packId);

/**
 * How a pack's rules here treat linter suppression comments, from each rule's own value: honoured, ignored, or ignored
 * by some of them. The page only says so; it has no switch for it.
 */
export function packSuppressions(rules) {
  const ignoring = rules.filter(r => r.folderStates.some(state => state.suppressions === "ignore")).length;
  if (ignoring === 0) return "honoured by its rules";
  return ignoring === rules.length ? "ignored by its rules" : `ignored by ${ignoring} of its ${rules.length} rules`;
}

/** Conversation rules are in internal testing (README.md, Internal testing): Rerail's latest release ships code rules only. */
export const INTERNAL_TESTING = "Internal testing";
export const isInternalTesting = stored => stored.kind === "conversation";

/** What a conversation rule samples, as the scope sentence names it. */
function sampleSubject(source) {
  if (source === "user-input") return "what you write";
  if (source === "assistant-text") return "what the coding agent writes";
  if (source === "tool:*") return "every tool call";
  return `${source.slice(5)} tool calls`;
}

/** Where the rule applies, as a sentence. */
export function scopeText(stored) {
  if (stored.kind === "conversation") {
    const { source, boundary } = stored.rule.sample;
    return `Watches ${sampleSubject(source)}, one ${boundary === "tool-call" ? "call" : boundary} at a time.`;
  }
  const scope = stored.rule.scope;
  if (!scope) return "Every file in the repository.";
  const inc = scope.include.join(", ");
  const exclude = scope.exclude ?? [];
  if (exclude.length === 0) return inc;
  const shown = exclude.slice(0, 3).join(", ");
  return exclude.length > 3 ? `${inc}, except ${shown} and ${exclude.length - 3} more` : `${inc}, except ${shown}`;
}

/** The condition in words: a file rule's description, a conversation rule's reference or message. */
export function conditionText(stored) {
  const rule = stored.rule;
  if (stored.kind === "conversation") return collapse(rule.reference || rule.description || "");
  return collapse(rule.description ?? "");
}

/** What the coding agent is told (Steer) or what is recorded (Log), before any violation exists; for a `.rerail` rule, only its violations say. */
export function messageText(stored) {
  if (stored.kind === "conversation") return stored.rule.action.content;
  if (stored.kind === "rerail") return "";
  return stored.rule.clauses[0]?.violation?.message ?? "";
}

/**
 * One row per rule id, in the renderers' shape: on (`enabled`, the switch) only where it is on in every folder it is
 * added at, the first folder's mode, suppressions and options on the rule, and each folder's own on, mode,
 * suppressions and what decided them (`folderStates`; `mixed` when on or mode differ). `configError` is why the rule's
 * options don't apply, from any folder, and `inactive` why Rerail never evaluates its document: the rule then runs
 * nowhere, whatever its switch says. A change from the row is written at every folder.
 */
export function toStoredRules(entries) {
  const rules = new Map();
  for (const entry of entries) {
    const id = entry.rule.id;
    const known = rules.get(id);
    if (known === undefined) rules.set(id, storedRule(entry));
    else addFolder(known, entry);
  }
  return rules;
}

/** Adds `entry`'s folder to `known`, the row of the same rule from an earlier folder; once per folder. */
function addFolder(known, entry) {
  if (known.folders.includes(entry.folder)) return;
  known.folders.push(entry.folder);
  known.folderStates.push(folderState(entry));
  known.enabled = known.enabled && entry.on;
  known.configError ??= entry.configError ?? null;
  known.inactive ??= entry.inactive ?? null;
  known.mixed = known.folderStates.some(state => state.on !== entry.on || state.mode !== entry.mode) || known.mixed;
  known.addedAt = earliest(known.addedAt, entry.addedAt ?? null);
  known.updatedAt = latest(known.updatedAt, entry.updatedAt ?? null);
  known.hasLocalFallback = known.hasLocalFallback || entry.hasLocalFallback === true;
}

/** The row of a rule from the first folder `entry` adds it at. */
function storedRule(entry) {
  return {
    kind: entry.kind,
    rule: { ...entry.rule, mode: entry.mode },
    enabled: entry.on,
    origin: entry.source.kind === "library_rule" ? "user" : "pack",
    source: entry.source,
    // The languages whose files the rule reads, as the daemon works them out (`languagesOf` in models/rule-search.js).
    languages: entry.languages,
    folders: [entry.folder],
    folderStates: [folderState(entry)],
    mixed: false,
    onSource: entry.onSource,
    modeSource: entry.modeSource,
    suppressions: entry.suppressions,
    suppressionsSource: entry.suppressionsSource,
    config: entry.config,
    configSource: entry.configSource,
    configError: entry.configError ?? null,
    inactive: entry.inactive ?? null,
    revision: entry.revision,
    addedAt: entry.addedAt ?? null,
    updatedAt: entry.updatedAt ?? null,
    // The By Rerail rule an edited copy was made from; null for any other rule (`render/rule-changes.js`).
    copiedFromRuleId: entry.copiedFromRuleId ?? null,
    // True when a `.rerail/rules/` rule still has a movable local fallback copy in the library.
    hasLocalFallback: entry.hasLocalFallback === true,
    // For a `.rerail/rules/` rule, whether it came from the scoped checkout (`own`) or a main checkout (`main`).
    ruleOrigin: entry.ruleOrigin ?? null,
  };
}

/** When a rule present in several folders was first added: the earliest folder's; `null` where none says. */
const earliest = (a, b) => (a === null ? b : b === null ? a : Math.min(a, b));
/** When its settings last changed: the latest folder's. */
const latest = (a, b) => (a === null ? b : b === null ? a : Math.max(a, b));

/** One folder's own on, mode and suppressions of a rule, what decided its suppressions, and what added it there. */
const folderState = entry => ({
  folder: entry.folder, on: entry.on, mode: entry.mode, suppressions: entry.suppressions, suppressionsSource: entry.suppressionsSource,
  source: entry.source,
});

/**
 * How many violations a rule has in a range (one `rules_activity` entry): the rule broken at one place in one checkout,
 * once however many checks found it (decision 0793). A daemon older than that names the figure `distinctViolations`,
 * and counts fewer: each place once, whichever checkout it was in.
 * @param {{ violations?: number, distinctViolations?: number }} a
 */
export const violationsOf = a => a.violations ?? a.distinctViolations ?? 0;

/**
 * A rule's violations in a range (one `rules_activity` entry), each in exactly one outcome: Declined (any steer of it
 * the agent declined with `rerail feedback`), else Log (every check recorded it on Log, so the agent was never
 * told), else Steered (a steer of it reached the agent), else Not sent (on Steer, and no steer of it reached the agent).
 * Unattributed violations are in none of them. History by rule's chips and Overview's Steers tile read it. An answer
 * without the declined counts reads none declined; one without `deliveredViolations` reads none not sent.
 * @param {{ violations?: number, distinctViolations?: number, loggedViolations?: number, declinedViolations?: number, declinedLoggedViolations?: number, deliveredViolations?: number, declinedDeliveredViolations?: number }} a
 * @returns {{ all: number, logged: number, steered: number, unsent: number, declined: number }}
 */
export function violationOutcomes(a) {
  const all = violationsOf(a);
  const declined = Math.min(a.declinedViolations ?? 0, all);
  const logged = Math.max(0, Math.min((a.loggedViolations ?? 0) - (a.declinedLoggedViolations ?? 0), all - declined));
  const onSteer = all - logged - declined;
  const steered = Math.min(deliveredNotDeclined(a) ?? onSteer, onSteer);
  return { all, logged, steered, unsent: onSteer - steered, declined };
}

/**
 * Of a rule's delivered violations (`deliveredViolations`: a steer reached the agent, so none is on Log), those
 * not declined: the daemon counts the declined ones among them (`declinedDeliveredViolations`), since a declined
 * violation is not always a delivered one. Undefined without the delivered count.
 */
function deliveredNotDeclined(a) {
  if (a.deliveredViolations === undefined) return undefined;
  return Math.max(0, a.deliveredViolations - (a.declinedDeliveredViolations ?? 0));
}
