/**
 * One store for fetched data and one for view state. Render modules read both; user actions (the shell, `actions.js`,
 * `sheet.js`, the frame and each view's own actions) write `ui` and optimistic `data`, and `poll.js` writes fetches.
 * Rules are keyed by id so a poll can patch the row that changed and nothing else.
 */
import { CUSTOM_RULES, isFromPack, isLog, isRunning, isWorktreePack, packOriginName, riskLabel, ruleTitle, rulePrefix, scopeText, violationsOf } from "./derive.js";
import { startOfDay } from "./format.js";

/**
 * The repository the page shows, from `?repository=<key>&checkout=<path>` (either names it; the checkout also
 * names the worktree whose own settings the page can change). `null` without either: the page lists repositories.
 */
export function readScope(search) {
  const params = new URLSearchParams(search);
  const repository = params.get("repository") || undefined;
  const checkout = params.get("checkout") || undefined;
  return repository === undefined && checkout === undefined ? null : { repository, checkout };
}

/** Show `scope`. A worktree in it narrows what the page reads; every change still belongs to the repository. */
export function setScope(scope) {
  ui.scope = scope;
}

/**
 * A list the daemon pages with a cursor: `key` is its URL without the cursor (a new key starts over), `owner` what it
 * lists (a rule or session id, when it lists one), `rows` the loaded pages newest first, `total` every matching row,
 * `next` the cursor past the last loaded row (`null`: nothing further), `pages` how many pages are loaded (0: none yet).
 */
export const pagedList = (key = null, owner = null) => ({ key, owner, rows: [], total: 0, next: null, pages: 0 });

export const data = {
  /** These reads keep their collections usable by writers even before their first reply. */
  repositoriesAnswered: false,
  rulesAnswered: false,
  packsAnswered: false,
  /** The scoped repository (`repository_context_get`): name, key, set up, started; `null` until loaded. */
  repository: null,
  /** The scoped checkout as the daemon resolved it (`{checkoutPath, folder, state}`), or `null`. */
  checkout: null,
  /** Every repository Rerail knows (`GET /api/repositories`): the picker and Settings. */
  repositories: [],
  /** id → stored rule, insertion order = catalog order. */
  rules: new Map(),
  /**
   * Pack id → the folders it is attached at in the scoped repository: the packs added here. A pack shown added by a
   * write still waiting for the recommendations has a promise of its folder until they arrive or the poll reads it back.
   */
  attachedPacks: new Map(),
  /**
   * id → activity for the last answered range, and for all time (`since=0`). The range's slots can still hold an
   * earlier range's reply: views read them through `rangeActivity`, `activityOf` and `rangeSessions`.
   */
  activity: {},
  activityAll: {},
  /** The request window of `activity` and `activitySessions`, or null before the first answer. */
  activityWindow: null,
  /** `{ started, withViolations }`: sessions in the range, and since install, from the activity answers. */
  activitySessions: null,
  activityAllSessions: null,
  /** History: the shown rule's violations in range, newest first, the pages loaded so far (`owner`: `findingsOwner`). */
  findings: pagedList(),
  /** The open rule panel's violations in range (`owner`: the rule id). */
  ruleFindings: pagedList(),
  /** Sessions view: session summaries, newest first, the pages loaded so far. */
  sessions: pagedList(),
  /** The selected session's violations, all time (`owner`: the session id). */
  sessionFindings: pagedList(),
  /**
   * Overview's Recent sessions: the range's five newest sessions (`rows`, rows of GET /api/sessions), `total` started in
   * range and the `window` they answer; null until loaded. Views read it through `rangeRecentSessions`.
   */
  recentSessions: null,
  /**
   * sessionId → { head, events, nextAfter, loaded, earlier, loading }: `head` is the session's summary from
   * `GET /api/sessions/{id}`, `events` the transcript loaded so far (the newest page first), `earlier` while older ones may be left.
   */
  sessionDetail: new Map(),
  /** sessionId → first useful user prompt (null while unknown). */
  titles: new Map(),
  /** Every rule pack installed on this machine (`GET /api/rule-packs`), languages first, then frameworks, and the scoped checkout's own rules. */
  packs: [],
  /** The installed packs left out, and the scoped checkout's `.rerail/rules` files left out, with why (`GET /api/rule-packs` `skipped`). */
  packsSkipped: [],
  /** `/healthz`: version, database path; `null` until the daemon answers once. */
  health: null,
  /** Coding agents found and connected (`GET /api/coding-agents`); loaded for Settings. */
  agents: null,
  /** The database-wide status line preference: "compact" (Show) or "silent" (Do not show). */
  presence: null,
  /** The scoped repository's Follow .gitignore setting (`repository_context_get`); loaded for Settings, `null` until then. */
  followGitignore: null,
  /** Recommended packs for the scoped repository, each with its folder; fetched only when needed. */
  recommendations: null,
  /**
   * The rule packs published on npm, matched to the scoped repository (`GET /api/rule-packs/published`), read when Add
   * rule packs opens: `null` until then, else `{ packs, unread }`, `unread` saying why they could not be read (`null`
   * when they were, or when the daemon reads no npm, as a checkout's build does not).
   */
  publishedPacks: null,
  /** Merge Assist for the scoped checkout (`GET /api/merge-assist`, `MergeAssistStatus`); `null` until loaded. */
  mergeAssist: null,
  /** Why the last Merge Assist read failed; `null` once one succeeds. */
  mergeAssistError: null,
  /**
   * Whether `/healthz` lists the daemon's Merge Assist experiment: `null` until health reports it, then `false` when
   * absent or `true` when present. The sidebar follows this even if a Merge Assist read fails. It belongs to the daemon,
   * so it persists across scope changes.
   */
  mergeAssistExperiment: null,
  /** Why the coding agents could not be checked, when `GET /api/coding-agents` failed. */
  agentsError: null,
  /**
   * Freshness: the last successful poll (views that read more after each poll key on it), the last message of the
   * daemon's change stream (the status reads the later of the two as when the daemon was last heard), since when the
   * page knows the daemon holds something it has not read yet (0 while it holds what the daemon had: a read begun
   * after that moment answered), since when a read it started has not answered (0 while none is out), and whether
   * the last attempt failed.
   */
  updatedAt: 0,
  heardAt: 0,
  behindSince: 0,
  readingSince: 0,
  disconnected: false,
  /** The daemon answered that it does not know the scoped repository or checkout. */
  missing: false,
  /** The daemon answered `401`: this browser has not opened the dashboard link, so it holds no capability. */
  accessRequired: false,
  /** The last poll for this scope answered. A failed poll clears it. */
  loaded: false,
  /** A poll for this scope has answered since it was chosen. A failed poll leaves it set; a scope change clears it. */
  everLoaded: false,
};

/** The Since install range: every range button's `data-i` is its days, and this one reaches back to the first record. */
export const ALL_TIME = 9999;
export const RANGES = [[0, "Today"], [7, "7 days"], [30, "30 days"], [ALL_TIME, "Since install"]];

export const ui = {
  /** Set by `setScope` before the first poll; `null` lists repositories. */
  scope: null,
  /** The open view (`routes.js`), and the pack the `pack` view shows. */
  view: "overview",
  pack: null,
  range: 7,
  filter: "all",
  query: "",
  sort: "violations",
  /** The sheet: `{ kind: "rule", id }`, `{ kind: "pack", id }`, or null. */
  panel: null,
  /** Where Back goes from a rule opened inside a pack's panel. */
  backToPack: null,
  askOpen: false,
  askIntent: "ask",
  /** History: the rule chosen (a `?rule=` link or a click); null shows the top-ranked one. */
  actRule: null,
  /** History by rule's chip ("all", "logged" read Log only, "steered", "declined"): what it counts (`?outcome=`). */
  histOutcome: "all",
  /** History: "unattributed" lists only the shown rule's violations no agent claimed (`?attribution=`); null lists them all. */
  histAttribution: null,
  /** Rule packs page: cards (as it opens) or list, and the pack whose Remove waits for its second click. */
  catView: "cards",
  removeAsk: null,
  /** Packs removed from the catalog during this visit: their row reads Removed with Undo until the page is left. */
  removedPacks: new Set(),
  /** Overview's day-one banner, dismissed for this repository. */
  welcomeDismissed: false,
  selectedSession: null,
  sessQuery: "",
  sessFilter: "all",
  /** History by session: the one rule the selected session's timeline is filtered to, or null for every rule. */
  sessRule: null,
  showAll: false,
  openDays: new Set(["d0"]),
  openEvents: new Set(),
  closedEvents: new Set(),
  openFolds: new Set(),
  resumeOpen: false,
  /** Merge Assist conflicts being dismissed, by id, while their write is out (`merge-model.js` `conflictSections`). */
  mergeDismissing: new Set(),
  /** Merge Assist's open disclosures: "problems", "dismissed", "settings". */
  mergeOpen: new Set(),
  /** The Settings form while the person edits it: `{ command, timeout, problem, field }`, or `null` for the saved values. */
  mergeSettings: null,
  /** Merge Assist's settings being saved, while their request is out for the repository shown. */
  mergeSaving: false,
  /** Merge Assist being turned on or off, and a Scan now, while their request is out for the repository shown. */
  mergeSwitching: false,
  mergeScanning: false,
  theme: "",
};

/**
 * `since` for the current range: local midnight for "today", 0 for "since install". Sliding
 * ranges are quantized to ten minutes so the poll URL — and therefore its ETag — stays the same
 * between polls instead of shifting by the milliseconds elapsed.
 */
const QUANTUM = 600_000;
export function sinceFor(range = ui.range) {
  if (range === 0) return startOfDay();
  if (range >= ALL_TIME) return 0;
  return Math.floor((Date.now() - range * 86_400_000) / QUANTUM) * QUANTUM;
}

export function activityWindow() {
  const range = ui.range;
  return { range, since: sinceFor(range) };
}

/** A rolling range stays selected as it slides; Today starts a different day at midnight. */
export function sameActivityRange(read, { range, since }) {
  return read?.range === range && (range !== 0 || read.since === since);
}

/** Read results use null for pending. An empty collection or zero is an answer only after its own read. */
const answer = (ready, value) => (ready ? value : null);

/** The activity reply in hand answers the selected range, not a range selected before it. */
export const activityAnswered = () => sameActivityRange(data.activityWindow, activityWindow());
export const selectedActivity = () => answer(activityAnswered(), data.activity);
/** Activity for calculations that never show a figure until the selected range has answered. */
export const rangeActivity = () => selectedActivity() ?? {};
export const rangeSessions = () => answer(activityAnswered(), data.activitySessions);
export const rangeRecentSessions = () => answer(sameActivityRange(data.recentSessions?.window, activityWindow()), data.recentSessions);
export const activityAllAnswered = () => data.activityAllSessions !== null;

export const repositoriesAnswer = () => answer(data.repositoriesAnswered, data.repositories);
export const rulesAnswer = () => answer(data.rulesAnswered, data.rules);
export const packsAnswer = () => answer(data.packsAnswered, data.packs);
export const publishedPacksAnswer = () => answer(data.publishedPacks?.unread === null, data.publishedPacks);
/** An empty title means the events answered, but held no title. */
export const sessionTitleAnswer = id => answer(data.titles.has(id), data.titles.get(id) ?? "");

/** Scope changes clear these pages; changing the range does not let the old page answer for the new one. */
const pageAnswer = (slot, ready = true) => answer(ready && slot.pages > 0, slot);
export const sessionsPage = () => pageAnswer(data.sessions);
export const sessionFindingsPage = id => pageAnswer(data.sessionFindings, data.sessionFindings.owner === id);
const rangePage = (slot, owner) => pageAnswer(slot, slot.owner === owner && sameActivityRange(slot.window, activityWindow()));
export const findingsPage = owner => rangePage(data.findings, owner);
export const ruleFindingsPage = id => rangePage(data.ruleFindings, id);

const RANGE_LABEL = { 0: "today", 7: "in the last 7 days", 30: "in the last 30 days" };
export const rangeLabel = () => RANGE_LABEL[ui.range] ?? "since install";
/** The range on its own, as a count's caption reads it: "last 7 days" under "6 logged". */
const RANGE_CAPTION = { 0: "today", 7: "last 7 days", 30: "last 30 days" };
export const rangeCaption = () => RANGE_CAPTION[ui.range] ?? "since install";

const NONE = { measured: true, violations: 0, sessions: 0, lastSeenAt: null, audits: 0, loggedViolations: 0, declinedViolations: 0, declinedLoggedViolations: 0, unattributedViolations: 0, rerails: 0 };
export const activityOf = id => rangeActivity()[id] ?? NONE;
export const activityAllOf = id => data.activityAll[id] ?? NONE;
export const isMeasured = id => activityOf(id).measured !== false;
/** The number a row shows: the rule's violations in range (`violationsOf`; Q20b). Cosine rules read 0 (Q22a). */
export const fires = id => (isMeasured(id) ? violationsOf(activityOf(id)) : 0);
export const allFires = id => answer(activityAllAnswered(), activityAllOf(id).measured === false ? 0 : violationsOf(activityAllOf(id)));
/** Whether any audit since install evaluated or flagged the rule: what makes a zero mean "clean" rather than "never run". */
export const isAudited = id => isMeasured(id) && (activityAllOf(id).audits > 0 || violationsOf(activityAllOf(id)) > 0);
export const rerails = id => activityOf(id).rerails;

export const rulesArray = () => [...data.rules.values()];

/* ---------- the scoped repository ---------- */

/** The scoped repository's name, once its context has loaded. */
export const repoName = () => data.repository?.name ?? "";
/** Rerail's state where the page looks: the checkout's effective state, else the repository's own. */
export const stateHere = () => data.checkout?.state ?? data.repository?.state;
/** The repository has a configuration: something was attached, or it was set up with none. */
export const isSetUp = () => data.repository?.setUp === true;
/**
 * The packs kept on: the packs attached to a repository that is set up; before it is, the ones set-up
 * recommends, until the first switch writes the kept set and sets the repository up.
 */
export function keptPacks() {
  if (isSetUp()) return [...data.attachedPacks.keys()];
  return (data.recommendations ?? []).map(r => r.packId);
}
/** The review of a repository that is not set up yet: a pack is on there when it is kept, and changes write the kept set. */
export const reviewing = () => ui.view === "review" && !isSetUp();

/* ---------- rule packs ---------- */

let packIndex = { packs: null, byId: new Map(), rules: new Map() };
/** Pack id → pack, and rule id → `{ pack, rule }` from the pack data, rebuilt when the packs change. */
function packs() {
  if (packIndex.packs !== data.packs) {
    const byId = new Map(), rules = new Map();
    for (const pack of data.packs) {
      byId.set(pack.id, pack);
      for (const rule of pack.rules) rules.set(rule.id, { pack, rule });
    }
    packIndex = { packs: data.packs, byId, rules };
  }
  return packIndex;
}
export const packById = id => packs().byId.get(id);
/** The pack's own entry for a rule: title, group and its caught and passing examples. */
export const packRuleOf = id => packs().rules.get(id);
/** The rule pack a pack's rule ships in, whether or not that pack is added here. */
export const packOfRule = stored => packRuleOf(stored.rule.id)?.pack;
/** The added pack a rule is present through; `undefined` for a rule added on its own. */
export const attachedPackOf = stored => (stored.source?.kind === "pack" ? packById(stored.source.id) : undefined);
/** Whether a rule is one of the checkout's own (`.rerail/rules`): in the repo, where everyone who has the file gets it. */
export const isRepoRule = stored => {
  const pack = attachedPackOf(stored);
  return pack !== undefined && isWorktreePack(pack);
};
/** Whether Custom rules lists a rule: it comes from no installed pack, so it is the checkout's own or kept on this computer. */
export const isCustomRule = stored => !isFromPack(stored) || isRepoRule(stored);
/** Whether the coding agent saves an edit of a rule as the person's edited copy, turning this one off: a pack's rule.
 * A custom rule is changed in place, the repo's own by writing over its file. */
export const editIsCopy = stored => !isCustomRule(stored);
/** Whether the page shown is Custom rules: `#created`, and the address the checkout's own rules had as a pack's page. */
export const onCustomRules = () => ui.view === "created" || (ui.view === "pack" && isWorktreePack(packById(ui.pack) ?? {}));
/** A pack is added here when the repository has an attachment for it, at any folder. */
export const isAttached = pack => data.attachedPacks.has(pack.id);
export const packGroups = pack => [...new Set(pack.rules.map(r => r.group))];
/** The folder set-up adds a pack in: its folder in `recommendations` (fetched for the write's scope), else the whole repository. */
export const packFolder = (recommendations, id) => recommendations.find(r => r.packId === id)?.folder ?? "";

/** The row title: the rule's own title; else the pack's plain title when the rule comes from one; else the rule's fallback. */
export const titleOf = stored => (stored.rule.title?.trim() ? ruleTitle(stored) : packRuleOf(stored.rule.id)?.rule.title ?? ruleTitle(stored));

/** The dimensions a rule's pack gives it (risk, layer, severity, hazard), or undefined. */
export const dimensionsOf = stored => packRuleOf(stored.rule.id)?.rule.dimensions;

const haystacks = new WeakMap();
/** A rule's dimensions as search words: its risk by label and by id (`data safety`, `data-safety`), severity, layer, hazard. */
const dimensionWords = d => (d === undefined ? [] : [riskLabel(d.risk), d.risk, d.severity, d.layer, d.hazard ?? ""]);

/** Text the search box runs over: title, id, description, scope, pack, group, and the dimensions the pack gives. */
function searchText(stored) {
  let hay = haystacks.get(stored);
  if (hay === undefined) {
    const entry = packRuleOf(stored.rule.id);
    hay = [titleOf(stored), stored.rule.id, stored.rule.description ?? "", scopeText(stored), entry?.pack.name ?? "", entry?.rule.group ?? "",
      ...dimensionWords(entry?.rule.dimensions)].join(" ").toLowerCase();
    haystacks.set(stored, hay);
  }
  return hay;
}

/** What each Filter choice keeps (`PAGE_FILTERS`); "all", and any value not here, keeps every rule. */
const FILTER_KEEPS = {
  __proto__: null,
  on: stored => isRunning(stored),
  off: stored => !isRunning(stored),
  steer: stored => isRunning(stored) && !isLog(stored),
  log: stored => isRunning(stored) && isLog(stored),
  fired: stored => fires(stored.rule.id) !== 0,
};
/** A Filter choice for one risk (`pageRiskFilters`): `risk:<risk>` keeps the rules its pack gives that risk. */
export const RISK_FILTER = "risk:";
/** The Filter's choices for where a custom rule lives (`pageWhereFilters`): the checkout's own rules, or the ones on this computer. */
export const WHERE_FILTER = "where:";
export const WHERE_REPO = `${WHERE_FILTER}repo`;
export const WHERE_COMPUTER = `${WHERE_FILTER}computer`;

export function matches(stored) {
  const kept = ui.filter.startsWith(RISK_FILTER)
    ? dimensionsOf(stored)?.risk === ui.filter.slice(RISK_FILTER.length)
    : ui.filter.startsWith(WHERE_FILTER) ? (ui.filter === WHERE_REPO) === isRepoRule(stored)
    : FILTER_KEEPS[ui.filter]?.(stored) ?? true;
  return kept && (!ui.query || searchText(stored).includes(ui.query));
}
export const filtering = () => ui.filter !== "all" || ui.query !== "";

/**
 * The rule list's sections, in order: Custom rules (the checkout's own and the ones kept on this computer), one per
 * rule pack added here, then every other rule from a pack (added on its own, not through it). Each section holds its
 * groups; a group holds every rule (`all`).
 */
export function ruleSections() {
  const mine = [], byPack = new Map(), other = new Map();
  for (const r of data.rules.values()) {
    if (isCustomRule(r)) { mine.push(r); continue; }
    const pack = attachedPackOf(r);
    if (pack === undefined) {
      const known = packOfRule(r);
      const key = known === undefined ? rulePrefix(r.rule.id) : packOriginName(known);
      if (!other.has(key)) other.set(key, []);
      other.get(key).push(r);
      continue;
    }
    if (!byPack.has(pack.id)) byPack.set(pack.id, new Map(packGroups(pack).map(g => [g, []])));
    const group = packRuleOf(r.rule.id)?.rule.group ?? "Other";
    const groups = byPack.get(pack.id);
    if (!groups.has(group)) groups.set(group, []);
    groups.get(group).push(r);
  }
  const group = (name, all) => ({ name, all });
  const sections = [{ key: "mine", kind: "mine", groups: [group(CUSTOM_RULES, mine)] }];
  for (const pack of data.packs) {
    const groups = byPack.get(pack.id);
    if (groups === undefined) continue;
    sections.push({ key: `pack:${pack.id}`, kind: "pack", pack, groups: [...groups].filter(([, all]) => all.length).map(([g, all]) => group(g, all)) });
  }
  if (other.size) {
    sections.push({ key: "legacy", kind: "legacy", groups: [...other].sort(([a], [b]) => a.localeCompare(b)).map(([g, all]) => group(g, all)) });
  }
  return sections;
}

/** How many of the repository's rules run: switched on, with options that apply. */
export const runningCount = () => [...data.rules.values()].filter(isRunning).length;

/** Every violation of the repository's rules in range: what a pack page's share of violations is of. */
export const totalFires = () => rulesArray().reduce((sum, r) => sum + fires(r.rule.id), 0);

/** The rule a panel shows, when the panel shows one. */
export const panelRuleId = () => (ui.panel?.kind === "rule" ? ui.panel.id : null);

/* ---------- rules Undo put back ---------- */

/**
 * Rules created by you that the rule sheet deleted and its toast's Undo put back (`rule-remove.js`). Undo adds the
 * rule's attachments again, and the daemon dates them as new, so the rule would read as just added: Overview would
 * say it was added, its details would give the Undo as when it was added and drop Last edited, and Newest first would
 * put it at the top. Undo keeps, per repository in this browser's storage, when it put the rule back and when the rule
 * was first added; the page dates the rule as first added for as long as its date is no later than the Undo's.
 */
const restoresKey = repositoryKey => `rerail-rule-restores:${repositoryKey}`;
/** What Undo put back in this visit, by repository, which holds when storage is blocked. */
const restoresHere = new Map();

/** A record as stored: both times are numbers. */
const isRestore = value => Number.isFinite(value?.at) && Number.isFinite(value?.addedAt);

/** Rule id → `{ at, addedAt }`: when Undo put it back in repository `repositoryKey`, and when it was first added. */
function restoresIn(repositoryKey) {
  const key = restoresKey(repositoryKey);
  if (restoresHere.has(key)) return restoresHere.get(key);
  try {
    const stored = JSON.parse(localStorage.getItem(key) ?? "{}");
    return new Map(Object.entries(stored ?? {}).filter(([, value]) => isRestore(value)));
  } catch { return new Map(); /* storage blocked, or not JSON */ }
}

function keepRestores(repositoryKey, restores) {
  const key = restoresKey(repositoryKey);
  restoresHere.set(key, restores);
  try {
    if (restores.size === 0) localStorage.removeItem(key);
    else localStorage.setItem(key, JSON.stringify(Object.fromEntries(restores)));
  } catch { /* private mode: kept for this visit */ }
}

/**
 * Undo put rule `ruleId` back in repository `repositoryKey`, which need not be the one shown now; `addedAt` is when
 * it was first added there, as the page knew it before the delete.
 */
export function noteRestored(repositoryKey, ruleId, addedAt) {
  keepRestores(repositoryKey, new Map(restoresIn(repositoryKey)).set(ruleId, { at: Date.now(), addedAt }));
}

/**
 * `rules` (as `toStoredRules` maps them, from a read sent at `readAt`) with each rule Undo put back in repository
 * `repositoryKey` dated as when it was first added. A record goes once it no longer applies: its rule is dated after
 * its Undo (added again since, from outside the dashboard, and that date stands), or a read sent after the Undo does
 * not hold it (deleted again). A read sent before the Undo may not hold the rule yet, and keeps the record.
 */
export function keepRestoredDates(rules, repositoryKey, readAt) {
  const restores = restoresIn(repositoryKey), applying = new Map();
  for (const [id, restore] of restores) {
    const stored = rules.get(id), dated = stored !== undefined && stored.addedAt !== null;
    if (dated && stored.addedAt <= restore.at) stored.addedAt = restore.addedAt;
    if (dated ? stored.addedAt <= restore.at : readAt <= restore.at) applying.set(id, restore);
  }
  if (applying.size !== restores.size) keepRestores(repositoryKey, applying);
  return rules;
}
