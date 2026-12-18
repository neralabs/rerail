/**
 * Overview (`#overview`, the default; `#rules` before v8): the banner the repository's first-open state calls for
 * (`first-open.js`), what changed in the rules created by you, a newer Rerail once the daemon reports one, the range's four tiles, then the rules with the most violations and the newest sessions,
 * or the empty block that says what to do next.
 */
import { h, setText, setAttr, setClass, setContent, syncChildren, icon } from "../dom.js";
import { ago, andList, clock, fmt, plural, shortSessionId, whenLabel, HOST_NAME, SHARED_COUNT_TITLE } from "../format.js";
import { isBudgetStopped, isCustomPack, isLog, isRunning, leftOutBanner, worktreeLeftOut, CUSTOM_RULES } from "../derive.js";
import { data, ui, ALL_TIME, activityAllOf, fires, hasPendingPackDefinitions, isSetUp, packById, rangeLabel, repoName, rulesArray, ruleSections, stateHere, titleOf } from "../state.js";
import { availableRelease, promotedNote } from "../settings-model.js";
import { ensureTitle } from "../poll.js";
import { invalidate } from "../shell.js";
import { AGENT_UPDATE_COMMAND, updateCopyButton, updateDetailsLink } from "../render/command.js";
import { rangeControl, syncRange } from "../render/range.js";
import { loggedTip } from "../render/rules.js";
import { rowLabels } from "../render/search-rows.js";
import { dismissRuleChanges, ruleChangesKey, ruleChangesNotice } from "../render/rule-changes.js";
import { enforcementTag, ruleTableHead, updateEnforcementTag } from "../render/enforcement.js";
import { bannerFor, firstOpenState, liveState, overviewBody, removedRuleTally, removedRulesNote, rulesOnSource, steerTally, topRules, welcomeButton, welcomeSources } from "../first-open.js";

export const needs = ["rules", "packs", "migrations", "activity", "recentSessions"];

/** How many of the range's newest sessions Recent sessions lists. */
const RECENT_SESSIONS = 5;

/* ---------- what the page knows ---------- */

/** Rule packs added here with a rule, and the custom rules: the Rules on tile's line and its link. */
function ruleSources() {
  const sections = ruleSections();
  const packs = sections.filter(s => s.kind === "pack");
  const mine = sections.find(s => s.kind === "mine").groups[0].all.length;
  return { packs, mine };
}

function facts() {
  const sessionsEver = data.activityAllSessions?.started ?? 0;
  const ruleCount = data.rules.size;
  return {
    state: firstOpenState({
      scoped: ui.scope !== null, missing: data.missing, setUp: data.repository?.setUp === true,
      stopped: stateHere() === "stopped", ruleCount, sessionsEver,
    }),
    ruleCount, sessionsEver,
  };
}

/* ---------- banners ---------- */

const welcomeKey = () => `rerail-welcome-dismissed:${data.repository?.repositoryKey ?? ""}`;

function welcomeDismissed() {
  if (ui.welcomeDismissed) return true;
  try { return localStorage.getItem(welcomeKey()) === "1"; } catch { return false; /* storage blocked */ }
}

function dismissWelcome() {
  ui.welcomeDismissed = true;
  try { localStorage.setItem(welcomeKey(), "1"); } catch { /* private mode: dismissed for this visit */ }
}

/*
 * The banners for moments where nothing is at stake (day one, a new version, a stop someone may have chosen) carry a
 * little personality in their icon and a word or two. The ones that ask a person to judge or fix something
 * keep plain icons and words.
 */
function stoppedBanner(repo) {
  return h("div.welcome.warn", { role: "status" }, icon("melting", 22), h("div", null,
    h("b", null, `Rerail is stopped in ${repo}.`),
    h("p", null, "No rules run here. Your rules and history are safe. Start it again whenever you’re ready."),
    h("p.acts", null, h("button.btn.sm.solid", { "data-act": "repostart", "data-i": data.repository.repositoryKey, title: `Starts Rerail in every checkout and worktree of ${repo}.` }, "Start Rerail"))));
}

/** The packs added here, by name, as Rule packs in the menu lists them, and whether the repo's own rules are here. */
const welcomeOf = () => welcomeSources([...data.attachedPacks.keys()].map(id => packById(id)).filter(Boolean));

/**
 * The welcome's lines under its title, which say where things are: that the added rule packs are in the menu under
 * Rule packs (by language, when there are several), that the repo's own rules are in Custom rules and its custom packs listed with them under Custom, and a
 * button to a page where rules show on or off (`welcomeButton`; Add rule packs does not show that). No pack is named:
 * the menu lists them, and a list here would not hold fifty.
 */
function welcomeBody(sources) {
  const { packs, customPacks, repoRules } = sources, one = packs.length === 1, button = welcomeButton(sources);
  // Several packs are listed by language in the menu, so the way in is a language.
  const added = packs.length === 0 ? [] : [h("p", null, one ? "The rule pack you added is in the menu, under Rule packs. " : "The rule packs you added are in the menu under Rule packs, by language. ",
    `${one ? "It starts" : "Each pack starts"} some of its rules on and the rest off. Open ${one ? "it to see which are on" : "a language to see which rules are on"}, and to turn more on.`)];
  const customPackWords = customPacks.length === 1 ? "custom pack is" : `${fmt(customPacks.length)} custom packs are`;
  const custom = customPacks.length > 0
    ? [h("p", null, repoRules
      ? `The rules in the repo’s .rerail/rules folder are in the menu, under ${CUSTOM_RULES}. The repo’s ${customPackWords} listed with it, under Custom.`
      : `The repo’s ${customPackWords} in the menu, under Custom.`)]
    : repoRules ? [h("p", null, `The rules in the repo’s .rerail/rules folder are in the menu, under ${CUSTOM_RULES}.`)] : [];
  return [...added, ...custom, h("p.acts", null, h("button.btn.sm", { "data-act": "nav", "data-i": button.to }, button.label))];
}

/**
 * Day one, before the first session: which rule packs are added, how many rules steer (a pack's rules steer from the
 * start; only the ones it starts off are off), and where the packs are. The welcome shows only where Rerail is
 * started: a repository set up but never started reads as stopped.
 */
function welcomeBanner(repo) {
  const running = rulesArray().filter(isRunning), log = running.filter(isLog).length, steer = running.length - log;
  const welcome = welcomeOf(), n = welcome.packs.length, customN = welcome.customPacks.length;
  const packs = `${n === 0 ? "" : `${fmt(n)} ${plural(n, "rule pack")}, `}${customN === 0 ? "" : `${fmt(customN)} custom ${plural(customN, "pack")}, `}`;
  return h("div.welcome", { role: "status" }, icon("wave", 22), h("div", null,
    h("b", null, `Hi! Rerail is on in ${repo}: ${packs}${fmt(steer)} ${plural(steer, "rule")} steering${log ? `, ${fmt(log)} on Log only` : ""}.`),
    welcomeBody(welcome)),
  h("button.x", { "data-act": "dismisswelcome", "aria-label": "Dismiss" }, "✕"));
}

function renderBanner(root, state) {
  const kind = data.loaded ? bannerFor(state, welcomeDismissed()) : null;
  const repo = repoName();
  const on = rulesArray().filter(isRunning).length;
  setContent(root, JSON.stringify([kind, repo, on, data.repository?.repositoryKey, [...data.attachedPacks.keys()], rulesArray().filter(isRunning).map(r => r.rule.mode)]), () =>
    kind === "stopped" ? stoppedBanner(repo) : kind === "welcome" ? welcomeBanner(repo) : null);
}

/* A release to update to (`availableRelease`): once per version, until dismissed, on a repository that is set up. */

const updateKey = latest => `rerail-update-dismissed:${latest}`;
/** The versions dismissed in this visit, which holds when storage is blocked. */
const updateDismissedHere = new Set();

function updateDismissed(latest) {
  if (updateDismissedHere.has(latest)) return true;
  try { return localStorage.getItem(updateKey(latest)) === "1"; } catch { return false; /* storage blocked */ }
}

function dismissUpdate() {
  const latest = availableRelease(data.health);
  if (latest === null) return;
  updateDismissedHere.add(latest);
  try { localStorage.setItem(updateKey(latest), "1"); } catch { /* private mode: dismissed for this visit */ }
}

/**
 * "Rerail 0.3.0 just launched.", from the release the daemon reports (`/healthz.update`, `availableRelease`), with how to
 * update: the command to paste into a coding agent's session and its Copy, and Details in Settings, which goes to About
 * Rerail and its release notes. The version running, promoted, says updating moves this computer to releases. It sits
 * below the banners that ask for something, since it doesn't.
 */
function renderUpdate(root) {
  const latest = data.loaded && isSetUp() ? availableRelease(data.health) : null;
  const show = latest !== null && !updateDismissed(latest);
  const promoted = show ? promotedNote(data.health, latest) : null;
  setContent(root, show ? `${latest}\0${promoted}` : "", () => (!show ? null : h("div.welcome", { role: "status" }, icon("rocket", 22), h("div", null,
    h("b", null, `Rerail ${latest} just launched.`),
    h("p", null, `${promoted === null ? "" : `${promoted} `}To update, paste `, h("code", null, AGENT_UPDATE_COMMAND), " into a session with your coding agent. It updates your rule packs too, and backs up your rules and history first."),
    h("p.acts", null, updateCopyButton("button.btn.sm", "Copy update command"), updateDetailsLink())),
  h("button.x", { "data-act": "dismissupdate", "aria-label": "Dismiss" }, "✕"))));
}

/** Banner for quarantined custom library rules attached to this repo that failed validation and are skipped. */
export function quarantinedRulesBanner(quarantined) {
  if (!quarantined || quarantined.length === 0) return null;
  const n = quarantined.length;
  const heading = n === 1
    ? "1 custom rule on this computer could not be loaded and is skipped."
    : `${fmt(n)} custom rules on this computer could not be loaded and are skipped.`;
  const firstId = quarantined[0].ruleId;
  return h("div.welcome.warn", { role: "status" }, icon("steered", 22), h("div", null,
    h("b", null, heading),
    ...quarantined.map(({ ruleId, reason }) => h("p", null, h("span.mono", null, ruleId), `: ${reason}`)),
    h("p", null, "Fix the rule and this updates on its own. ", h("span.mono", null, `rerail rules show ${firstId}`), " says the same.")));
}

/** The repo's `.rerail/` files (`.rerail/rerail.json` or `.rerail/rules`) left out, plus any quarantined custom library rules, each with why; they run nothing until fixed. Not dismissible. */
export function renderLeftOut(root) {
  const leftOut = data.loaded ? worktreeLeftOut(data.packsSkipped, data.checkout?.checkoutPath) : [];
  const quarantined = data.loaded ? data.quarantinedRules : [];
  const banner = leftOutBanner(leftOut);
  setContent(root, JSON.stringify([leftOut, quarantined]), () => {
    const items = [];
    if (banner !== null) {
      items.push(h("div.welcome.warn", { role: "status" }, icon("steered", 22), h("div", null,
        h("b", null, banner.heading),
        ...leftOut.map(({ file, reason, manifest }) => h("p", null, ...(manifest === "main" ? ["From main · "] : []), h("span.mono", null, file), `: ${reason}`)),
        h("p", null, ...(banner.fixHint ? ["Fix the file and this updates on its own. "] : []), h("span.mono", null, "rerail packs list"), " in the repo says the same."))));
    }
    const qBanner = quarantinedRulesBanner(quarantined);
    if (qBanner !== null) items.push(qBanner);
    return items.length === 0 ? null : items;
  });
}

/**
 * What `rerail migrate` has pending after an update (`data.migrations`): this computer's, to apply now, and the
 * repository's, which the repository runs without until the team applies them. Not dismissible: it goes once they are
 * applied.
 */
export function renderMigrations(root) {
  const pending = data.loaded ? data.migrations : [];
  setContent(root, JSON.stringify(pending), () => {
    if (pending.length === 0) return null;
    const machine = pending.filter(entry => entry.scope === "machine");
    const team = pending.filter(entry => entry.scope === "repository");
    return h("div.welcome.migrations", { role: "status" }, icon("steered", 22), h("div", null,
      h("b", null, machine.length > 0 ? "A migration of this computer's Rerail is pending." : "This repository can move to this Rerail's formats."),
      ...pending.map(({ summary }) => h("p", null, summary)),
      h("p", null, "Run ", h("span.mono", null, machine.length > 0 ? "rerail migrate --apply" : "rerail migrate"), " in the repo to see the plan",
        ...(team.length > 0 ? [". The repository runs as it is until then; its files move with ", h("span.mono", null, "--repository-files"), " once everyone who scans it runs this Rerail"] : []), ".")));
  });
}

/**
 * The rules Rerail turned off because a run of them passed their budget (decision 0796), each opening its panel, which
 * says why and what to do, and Try again for all of them. Not dismissible: it goes once they run or are turned off.
 */
export function renderBudgetStops(root) {
  const stopped = rulesArray().filter(stored => stored.enabled && isBudgetStopped(stored));
  setContent(root, JSON.stringify(stopped.map(stored => stored.rule.id)), () => (stopped.length === 0 ? null : budgetStopsBanner(stopped)));
}

/** The words of the budget-stops banner for one rule or several. */
const STOP_WORDS = {
  one: { them: "it", their: "its", stay: "It stays", do: "does", open: "it", again: "Try again" },
  many: { them: "them", their: "their", stay: "They stay", do: "do", open: "one", again: "Try them all again" },
};

/** The budget-stops banner naming `stopped`, each a button that opens its panel. */
function budgetStopsBanner(stopped) {
  const n = stopped.length;
  const w = n === 1 ? STOP_WORDS.one : STOP_WORDS.many;
  return h("div.welcome.warn", { role: "status" }, icon("steered", 22), h("div", null,
    h("b", null, `Rerail turned ${fmt(n)} ${plural(n, "rule")} off in every checkout of this repo: a run of ${w.them} passed ${w.their} budget.`),
    h("p", null, `${w.stay} on in your settings, but ${w.do} not check any edit until you act. Open ${w.open} for why and what to do: `,
      ...stopped.flatMap((stored, i) => [listSeparator(i, n),
        h("button.btn.sm.ghost.link", { "data-act": "detail", "data-i": stored.rule.id }, titleOf(stored))]), "."),
    h("p.acts", null, h("button.btn.sm.solid", { "data-act": "tryagainall" }, w.again))));
}

/** What goes before item `i` of `n` in a list read as a sentence: "a", "a and b", "a, b and c". */
function listSeparator(i, n) {
  if (i === 0) return "";
  return i === n - 1 ? " and " : ", ";
}

/**
 * What changed in the rules created by you since this notice was last dismissed. A rule added or edited from a coding
 * agent's session or a terminal runs as it is set at once, with nothing asked, and this says so. It has the ✕ of a
 * notice that asks for nothing.
 */
function renderChanges(root) {
  setContent(root, ruleChangesKey(), ruleChangesNotice);
}

/* ---------- tiles ---------- */

/** Each tile lands on the list that produced its number; Rules on opens the first rule pack (`rulesOnHash`). */
const TILES = [
  { key: "steered", label: "Steers", title: "Open History by rule" },
  { key: "sessions", label: "Sessions with violations", title: "Open History by session, with violations" },
  { key: "fired", label: "Rules with violations", title: "Open History by rule" },
  { key: "on", label: "Rules on", title: "Open your rule packs" },
];

const tile = spec => h("button.tile", { "data-act": "nav", "data-tile": spec.key, title: spec.title },
  h("div.k", null, spec.label), h("div.v.num", null, h("span.big"), h("small")), h("div.s"));

/** A figure, " of <of>" beside it when there is something to count against (or `beside`'s words), and the line under it. */
function setTile(el, hash, big, of, line, beside = of > 0 ? ` of ${fmt(of)}` : "") {
  setAttr(el, "data-i", hash);
  setText(el.querySelector(".big"), fmt(big));
  setText(el.querySelector("small"), beside);
  setText(el.querySelector(".s"), line);
}

/** Rules on opens the sidebar's first rule source: Custom rules, else the first pack, else the catalog. */
function rulesOnHash({ packs, mine }) {
  if (mine > 0) return "created";
  const first = [...packs].sort((a, b) => a.pack.name.localeCompare(b.pack.name, undefined, { sensitivity: "base" }))[0];
  return first === undefined ? "packs" : `pack/${first.pack.id}`;
}

/** Before any session the range says nothing, so the activity tiles say there has been none yet. */
const NO_SESSIONS = "no sessions yet";

/**
 * Sessions active in range, however long ago they started, so a session still running counts with the violations it
 * seen in range; an older daemon's answer has only those that started in range.
 */
const activeInRange = () => data.activitySessions?.active ?? data.activitySessions?.started ?? 0;

/** "7 for 3 violations": steers are events, as the status line counts them; their violations count once each (decision 0793). */
function renderSteers(tile, label, ruleCount, sessionsEver) {
  const { steers, violations } = steerTally(data.activity, data.activitySessions);
  const empty = ruleCount === 0 ? "nothing to steer yet" : sessionsEver === 0 ? NO_SESSIONS : `none ${label}`;
  setTile(tile, "history", steers, 0, steers > 0 ? label : empty, violations > 0 ? ` for ${fmt(violations)} ${plural(violations, "violation")}` : "");
}

/** The Rules on tile's line: the packs and custom rules they come from; empty while a pack definition is pending. */
function rulesOnLine(sources) {
  if (hasPendingPackDefinitions()) return "";
  const customPacks = sources.packs.filter(s => isCustomPack(s.pack)).length;
  return rulesOnSource(sources.packs.length - customPacks, sources.mine, customPacks);
}

function renderTiles(tiles, sources, ruleCount, sessionsEver) {
  const label = rangeLabel();
  const rules = rulesArray();
  const on = rules.filter(isRunning).length;
  renderSteers(tiles[0], label, ruleCount, sessionsEver);

  const active = activeInRange();
  setTile(tiles[1], "sessions?filter=violations", active > 0 ? data.activitySessions.withViolations : 0, active,
    active > 0 ? label : sessionsEver > 0 ? `no sessions ${label}` : NO_SESSIONS);

  const fired = rules.filter(r => fires(r.rule.id) > 0).length;
  setTile(tiles[2], "history", fired, on, fired > 0 ? label : sessionsEver === 0 ? NO_SESSIONS : `none ${label}`);

  setTile(tiles[3], rulesOnHash(sources), on, rules.length, rulesOnLine(sources));
}

/* ---------- Most violations ---------- */

const colhead = ruleTableHead;

function ruleRow(item) {
  return h("div.row", { "data-act": "detail", "data-i": item.id },
    h("div.rmain", null,
      h("div.rtitle", null, h("button.t", { "data-act": "detail", "data-i": item.id })),
      h("div.rside", null,
        enforcementTag(),
        h("span.count.num", null, h("b")),
        h("button.sw", { role: "switch", "data-act": "toggle", "data-i": item.id })),
      // The rule table's second line (`render/rules.js`): the rule's labels first, then its id on one line.
      h("div.rmeta", null, h("span.rlabels", { hidden: true }), h("span.mono.rid", { title: item.id }, item.id))));
}

function updateRuleRow(row, item) {
  // Every listed rule has a violation in range, so it has a last sighting; since install it is the newest one.
  // It is in the hover on the rule's name, and under the count's own sentence.
  const lastSeen = activityAllOf(item.id).lastSeenAt, last = lastSeen === null ? null : `Last seen ${whenLabel(lastSeen)}`;
  const title = row.querySelector("button.t");
  setText(title, item.title);
  setAttr(title, "title", last);
  setClass(row, "off", !isRunning(item.stored));
  setText(row.querySelector(".count b"), fmt(item.fires));
  const tip = loggedTip(item.stored, item.fires);
  setAttr(row.querySelector(".count"), "title", last === null ? tip : `${tip}\n${last}`);
  rowLabels(row.querySelector(".rlabels"), item.stored);
  updateEnforcementTag(row.querySelector(".enftag"), item.stored);
  const sw = row.querySelector(".sw");
  setAttr(sw, "aria-checked", String(item.stored.enabled));
  setAttr(sw, "aria-label", `Toggle ${item.title}`);
}

/* ---------- Recent sessions ---------- */

/** "in progress · 4m ago", "no end recorded · 2h ago", else when it was last active: "today 14:20". */
function whenText(s) {
  const live = liveState(s, Date.now());
  const last = s.lastEventAt ?? s.endedAt ?? s.startedAt;
  if (live === "live") return { cls: "live", text: `in progress · ${ago(last)}` };
  if (live === "stale") return { cls: "stale", text: `no end recorded · ${ago(last)}` };
  return { cls: "", text: `${whenLabel(last)} ${clock(last)}` };
}

const sessionRow = s => h("button.sesrow", { "data-act": "session", "data-i": s.sessionId, title: "Open this session" },
  h("span.l", null, h("span.t"), h("span.m", null, h("span.host"), h("span.when"), h("span.sid"))),
  h("span.n.num", null, h("b"), h("small.sh")));

function updateSessionRow(row, s) {
  setText(row.querySelector(".t"), data.titles.get(s.sessionId) ?? "Untitled session");
  setText(row.querySelector(".host"), HOST_NAME[s.host] ?? s.host);
  const when = whenText(s);
  const whenEl = row.querySelector(".when");
  setText(whenEl, when.text);
  setClass(whenEl, "live", when.cls === "live");
  setClass(whenEl, "stale", when.cls === "stale");
  setText(row.querySelector(".sid"), shortSessionId(s.sessionId, s.host));
  const cell = row.querySelector(".n");
  setClass(cell, "zero", s.violationCount === 0);
  setText(cell.querySelector("b"), fmt(s.violationCount));
  const shared = s.sharedViolations ?? 0;
  setText(cell.querySelector(".sh"), shared === 0 ? "" : `${fmt(shared)} shared`);
  const ofShared = shared === 0 ? "" : `. ${fmt(shared)} ${plural(shared, "is", "are")} shared. ${SHARED_COUNT_TITLE}`;
  setAttr(cell, "title", `${fmt(s.violationCount)} ${plural(s.violationCount, "violation")}${ofShared}`);
}

/* ---------- empty blocks ---------- */

const rulesOffCard = () => h("div.list", null, h("div.empty", null,
  h("h3", null, "Every rule is off."),
  h("p", null, "Turn rules on in a rule pack, then start a coding agent session."),
  h("p.acts", null, h("button.btn.sm.solid", { "data-act": "nav", "data-i": rulesOnHash(ruleSources()) }, "Turn rules on"))));

function emptyBlock(body) {
  if (body === "no-rules") {
    return h("div.list", null, h("div.empty", null,
      h("h3", null, "No rules added yet."),
      h("p", null, "Add a rule pack, or write a rule of your own with your coding agent."),
      h("p.acts", null,
        h("button.btn.sm.solid", { "data-act": "nav", "data-i": "packs" }, icon("plus"), "Add rule packs"),
        h("button.btn.sm", { "data-act": "nav", "data-i": "create" }, "Create a rule"))));
  }
  // The welcome banner above says what to do; this says what the space will hold, so it reads alone once dismissed.
  if (body === "no-sessions") {
    const on = rulesArray().filter(isRunning).length;
    if (on > 0) {
      return h("div.list", null, h("div.empty", null,
        h("h3", null, "No sessions yet."),
        h("p", null, "The rules with the most violations and your recent sessions show here.")));
    }
    return rulesOffCard();
  }
  if (!rulesArray().some(isRunning)) return rulesOffCard();
  return h("div.list", null, h("div.empty", null,
    ...noCurrentViolations(),
    ui.range === ALL_TIME ? null : h("p.acts", null, h("button.btn.sm", { "data-act": "range", "data-i": ALL_TIME }, "Show since install"))));
}

function noCurrentViolations() {
  const label = rangeLabel();
  // The sessions tile includes violations of removed rules, but the list has only current rules.
  if ((data.activitySessions?.withViolations ?? 0) > 0) return [h("h3", null, `No current rule has violations ${label}.`)];
  const sessions = activeInRange();
  const note = sessions > 0 ? `Rerail saw none in ${fmt(sessions)} ${plural(sessions, "session")} ${label}.` : `No sessions ${label}.`;
  return [h("h3", null, `No violations ${label}.`), h("p", null, note)];
}

/* ---------- the view ---------- */

let page = null;

function build() {
  const banner = h("div.banners");
  const leftOut = h("div.banners");
  const migrations = h("div.banners");
  const budgetStops = h("div.banners");
  const changes = h("div.banners");
  const update = h("div.banners");
  const range = rangeControl();
  const tiles = TILES.map(tile);
  const empty = h("div.ovempty");
  const topList = h("div.list");
  const topNote = h("p");
  const top = h("section.ovtop", null,
    h("div.ghead", null, h("h2", null, "Most violations"), topNote,
      h("div.act", null, h("button.btn.sm.ghost.link", { "data-act": "nav", "data-i": "history" }, "View all"))),
    colhead(), topList);
  const recentNote = h("p");
  const recentAll = h("button.btn.sm.ghost.link", { "data-act": "nav", "data-i": "sessions" });
  const recentList = h("div.list");
  const recent = h("section.ovrecent", null,
    h("div.ghead", null, h("h2", null, "Recent sessions"), recentNote, h("div.act", null, recentAll)),
    h("div.colhead.srhead", { "aria-hidden": "true" }, h("span", null, "Session"), h("span", null, "Violations")),
    recentList);
  const lists = h("div.ovlists", null, top, recent);
  const root = h("div.ov", null, banner, budgetStops, leftOut, migrations, changes, update,
    h("div.rollup", null, h("div.rollhead", null, h("h2", null, "Overview"), range), h("div.tiles", null, tiles)),
    empty, lists);
  page = { root, banner, budgetStops, leftOut, migrations, changes, update, range, tiles, empty, lists, top, topList, topNote, recent, recentNote, recentAll, recentList };
}

function renderTop(top) {
  const removed = removedRulesNote(removedRuleTally(data.activity, id => data.rules.has(id)));
  setText(page.topNote, `Rules ranked by violations, ${rangeLabel()}.${removed === "" ? "" : ` ${removed}`}`);
  syncChildren(page.topList, top, item => item.id, ruleRow, updateRuleRow);
}

/** Recent sessions, hidden without a session in range; how many rows it shows. */
function renderRecent(repo) {
  const recent = data.recentSessions;
  const rows = (recent?.rows ?? []).slice(0, RECENT_SESSIONS);
  rows.forEach(ensureTitle);
  page.recent.hidden = rows.length === 0;
  // A shared violation is in more than one row, so the rows can add up to more than the tiles: say so where one shows.
  const shared = rows.some(s => (s.sharedViolations ?? 0) > 0) ? " A shared violation counts in each session it was shared by." : "";
  const shown = data.repositories.find(entry => entry.repositoryKey === data.repository?.repositoryKey);
  const multi = shown !== undefined && (shown.activeCheckoutCount ?? shown.checkoutCount) > 1;
  const place = multi && ui.scope?.checkout !== undefined
    ? `${repo} / ${ui.scope.checkout.split(/[\\/]/u).filter(Boolean).pop() ?? ui.scope.checkout}`
    : repo;
  setText(page.recentNote, `Sessions in ${place}, most recently active first, ${rangeLabel()}.${shared}`);
  setText(page.recentAll, `View all ${fmt(recent?.total ?? 0)}`);
  syncChildren(page.recentList, rows, s => s.sessionId, sessionRow, updateSessionRow);
  return rows.length;
}

export function render(root) {
  if (page === null) build();
  if (page.root.parentNode !== root) root.replaceChildren(page.root);
  const { state, ruleCount, sessionsEver } = facts();
  const sources = ruleSources();
  const repo = repoName();
  renderBanner(page.banner, state);
  renderBudgetStops(page.budgetStops);
  renderLeftOut(page.leftOut);
  renderMigrations(page.migrations);
  renderChanges(page.changes);
  renderUpdate(page.update);
  syncRange(page.range);
  renderTiles(page.tiles, sources, ruleCount, sessionsEver);
  renderBody({ ruleCount, sessionsEver }, sources, repo);
}

/** A range without violations still lists the sessions active in it, below the empty-state message. */
function renderBody({ ruleCount, sessionsEver }, sources, repo) {
  const top = topRules(rulesArray().map(stored => ({ id: stored.rule.id, title: titleOf(stored), fires: fires(stored.rule.id), stored })));
  const body = data.loaded ? overviewBody({ ruleCount, sessionsEver, topCount: top.length }) : "loading";
  page.top.hidden = body !== "lists";
  if (body === "lists") renderTop(top);
  const recentRows = body === "lists" || body === "no-violations" ? renderRecent(repo) : 0;
  page.lists.hidden = body !== "lists" && recentRows === 0;
  page.empty.hidden = body === "lists" || body === "loading";
  if (body !== "lists" && body !== "loading") {
    const on = rulesArray().filter(isRunning).length;
    setContent(page.empty, JSON.stringify([body, repo, on, ui.range, rulesOnHash(sources), data.activitySessions]), () => emptyBlock(body));
  }
}

export const actions = {
  dismisswelcome: () => { dismissWelcome(); invalidate(); },
  dismissupdate: () => { dismissUpdate(); invalidate(); },
  dismissrulechanges: () => { dismissRuleChanges(); invalidate(); },
};
