/**
 * The rule lists: one rule pack's page (`#pack/<packId>`), a language's page (`#language/<id>`: every rule that runs
 * on that language's code, whichever pack it lives in), Custom rules (`#created`: the rules that come from no pack,
 * the checkout's own and the ones kept on this computer) and Search rules (`#search`: every rule of the repository,
 * to find one across packs). The heading leads: the name with Remove pack at its right (an outline button; it asks
 * first, in the counts line), what the pack covers or what the page holds, then how many of its rules steer, log and
 * are off, and its share of the violations. Then the search box, the filters and Sort (`rule-controls.js`)
 * with the whole-pack switch at the right end, on the On/off column, and the rule table. No primary button: the
 * switches are the page's action. A page with nothing to list keeps its own.
 *
 * Search rules and a language's page list every rule from the start, under where each rule lives: a heading row per
 * place, with its numbers and the way into it, and each rule with its own switch, the same one as on its own page. A
 * typed word or a tick narrows the list at once. A long list shows each place's first rules and a line that lists
 * the rest. Neither page has a whole-page switch or a share of the violations: they find rules, they do not manage
 * them in bulk. A pack with two or more groups lists its rules under them. A custom pack's page has no Remove pack:
 * the repo's file lists it.
 */
import { h, setAttr, setClass, setContent, setText, icon } from "../dom.js";
import { fmt, plural } from "../format.js";
import { CUSTOM_RULES, isCustomPack, isWorktreePack } from "../derive.js";
import { data, ui, hasPendingPackDefinitions, packById, packsAnswer, repoName, rulesAnswer, totalFires, rangeLabel, fires, isAttached, isRepoRule, onCustomRules } from "../state.js";
import { invalidate, writes } from "../shell.js";
import { enforcementCounts, pageKey, pageRules, packSwitch, runningOf, shownRules, switchTurnsOn } from "../pack-model.js";
import { acrossPacks, languageCount, languageHere, onSearch, searchCount, tableRows } from "../models/rule-search.js";
import { languageName } from "../models/languages.js";
import { alsoLine } from "../render/search-rows.js";
import { CREATE_COMMAND, renderRuleTable } from "../render/rules.js";
import { ruleControls, ruleControlActions, ruleControlInput, ruleControlChange } from "../render/rule-controls.js";
import { removePackControl } from "../render/pack-panel.js";
import { dismissPackEdits, packEditsKey, packEditsNotice } from "../render/rule-changes.js";
import { moveAllRules } from "../render/rule-migrate.js";
import { canMoveToRepo, checkoutTargetLabel } from "../render/rule-sheet-model.js";

export const needs = ["rules", "packs", "activity"];

/** The pack whose page this is: null on Custom rules, Search rules and a language's page, which no pack holds, and undefined for a pack Rerail does not know. */
const pagePack = () => (onCustomRules() || acrossPacks() ? null : packById(ui.pack));
/** Whether a pack page has its pack definition or knows it is absent (not waiting on an in-flight read for a newly attached pack). */
function packPageReady() {
  if (packById(ui.pack) !== undefined || !data.attachedPacks.has(ui.pack)) return true;
  return !data.packsPending || data.missingPacks.has(ui.pack);
}

/**
 * Whether this page has the rule list and pack definitions it needs: both initial replies must have answered. Custom
 * rules, Search rules and a language's page wait for any newly-pending pack definition, since it says which pack, and
 * so which language and source, a rule is from. A pack page waits for an in-flight packs read for a newly attached
 * pack (while an unavailable pack already known missing resolves to "No rule pack by that name.").
 */
function pageReady() {
  if (rulesAnswer() === null || packsAnswer() === null) return false;
  return onCustomRules() || acrossPacks() ? !hasPendingPackDefinitions() : packPageReady();
}
/**
 * The page's rules: Custom rules', every rule (Search rules), a language's, or the pack's; `null` while waiting for
 * replies or when the pack is not added here.
 */
const pageAll = () => (pageReady() ? pageRules(pageKey(onCustomRules() ? "created" : ui.view, ui.view === "language" ? ui.language : ui.pack)) : null);
/** What Custom rules holds, under its name, as a pack's page says what the pack covers. */
export function customPitch(repo, all) {
  if (data.personalRulesExperiment === true) {
    const base = `Rules made by you or others working in ${repo}, not from a pack. Team rules live in ${repo}’s .rerail/rules folder (shared via Git); personal rules live in ~/.rerail/rules.`;
    return all.some(r => !isRepoRule(r) && !r.copiedFromRuleId && !r.personalOrigin)
      ? `${base} Rules kept on this computer say so on their page, where they can be moved into .rerail/rules.`
      : base;
  }
  const base = `Rules made by you or others working in ${repo}, not from a pack. Custom rules live in ${repo}’s .rerail/rules folder, shared through Git once committed.`;
  return all.some(r => !isRepoRule(r) && !r.copiedFromRuleId)
    ? `${base} Rules kept on this computer say so on their page, where they can be moved into .rerail/rules.`
    : base;
}

/** What Search rules lists, under its name. */
const searchPitch = repo => `Every rule in ${repo}: its custom rules and the rules of each rule pack added here, under where each rule lives. Type a word or pick a filter to narrow the list. A rule’s switch here is the same switch as on its own page.`;
/** What a language's page lists, under the language's name. */
const languagePitch = (name, repo) => `Every rule that runs on ${name} code in ${repo}, under the rule pack it lives in. Open a pack to change how it runs or to remove it. A rule’s switch here is the same switch as on its pack’s page.`;
const SEARCH_RULES = "Search rules";

let page = null;
let notice = null;
let movingAll = false;

/** Movable custom rules kept on this computer that can be moved into `.rerail/rules/` for the scoped checkout. */
function movableCustomRules(all) {
  if (!onCustomRules() || !ui.scope?.checkout || data.personalRulesExperiment === true) return [];
  return all.filter(r => canMoveToRepo(r, true));
}

/** Banner on Custom rules when 2+ rules are still kept on this computer and can move into `.rerail/rules/`. */
function moveAllBanner(movable) {
  if (movable.length < 2) return null;
  const target = checkoutTargetLabel(ui.scope?.checkout, data.checkoutBranch);
  const where = target !== ""
    ? [" into ", h("span.mono", null, ".rerail/rules"), ` in ${target}`]
    : [" into ", h("span.mono", null, ".rerail/rules")];
  return h("div.welcome", { role: "status" }, h("div", null,
    h("b", null, `${fmt(movable.length)} rules are still kept on this computer.`),
    h("p", null, "Move them", ...where, " to share them through Git."),
    h("p.acts", null,
      h("button.btn.sm", { "data-act": "moveall", disabled: movingAll }, movingAll ? "Moving…" : "Move all to repo"))));
}

/** Non-dismissible notice on Custom rules when personal rules in `~/.rerail/rules/` are shadowed by `.rerail/rules/`. */
function shadowedPersonalBanner(shadowed) {
  if (!onCustomRules() || data.personalRulesExperiment !== true || !Array.isArray(shadowed) || shadowed.length === 0) return null;
  const n = shadowed.length;
  return h("div.welcome.warn", { role: "status" }, icon("steered", 22), h("div", null,
    h("b", null, `${fmt(n)} personal ${plural(n, "rule")} ${n === 1 ? "is" : "are"} shadowed by this repo’s .rerail/rules/.`),
    h("p", null, "Team rules in ", h("span.mono", null, ".rerail/rules"), " take precedence over personal rules with the same id while active:"),
    ...shadowed.map(rule => h("p", null,
      h("span.mono", null, rule.ruleId),
      " (", h("span.mono", null, `~/.rerail/rules/${rule.fileName}`), ")")),
  ));
}

function build() {
  const title = h("h2"), removeButton = h("span.rmbtn"), count = h("span.n2"), share = h("span.shr"), ask = h("span.rmslot"), pitch = h("p.pitch");
  // Under what a language's pack covers: the rules for its language that live elsewhere (`alsoLine`).
  const also = h("p.also", { hidden: true });
  const head = h("div.ghead.pk", null, h("div.pkh", null, title, removeButton), pitch, also, h("p.sub", null, count, share, ask));
  const packAllText = h("span.t", null, "All");
  const packAll = h("div.packall", null, packAllText, h("button.sw", { role: "switch", "data-act": "ptoggle" }));
  const controls = h("div");
  const table = h("div");
  // Under the heading: the pack's rules that are off while their edited copy runs in their place.
  const edits = h("div.banners");
  page = { root: h("div.ppage", null, head, edits, controls, table), title, removeButton, count, share, ask, pitch, also, packAll, edits, controls, table };
  notice = h("div.ppage");
}

/** The pack is not added here, not one Rerail knows, nothing is created yet, or the rules are still loading. */
function renderNotice(root) {
  if (notice.parentNode !== root) root.replaceChildren(notice);
  const created = onCustomRules(), searching = onSearch(), language = languageHere(), pack = pagePack(), repo = repoName() || "this repo";
  const ready = pageReady();
  const added = pack ? isAttached(pack) : false;
  setContent(notice, JSON.stringify([ready, ui.view, ui.pack, language, pack?.name, added, ui.removeAsk, repo]), () => h("div.list", null, h("div.empty", null,
    !ready ? h("h3", null, "Loading…")
      : created ? [h("h3", null, "No custom rules yet."),
        h("p", null, "Write one with your coding agent: run ", h("span.mono", null, CREATE_COMMAND), " in a session and it lands here."),
        h("p.acts", null, h("button.btn.sm.solid", { "data-act": "nav", "data-i": "create" }, icon("plus"), "Create a rule"))]
      : searching ? [h("h3", null, `No rules in ${repo} yet.`), h("p", null, "Search rules finds a rule in the custom rules or in any rule pack added here."),
        h("p.acts", null, h("button.btn.sm.solid", { "data-act": "nav", "data-i": "packs" }, icon("plus"), "Add rule packs"))]
      : language !== null && languageName(language) === undefined ? [h("h3", null, "No language by that name."), h("p", null, h("span.mono", null, language))]
      : language !== null ? [h("h3", null, `No ${languageName(language)} rules in ${repo} yet.`),
        h("p", null, "A language’s page lists every rule that runs on its code, from any rule pack added here."),
        h("p.acts", null, h("button.btn.sm.solid", { "data-act": "nav", "data-i": "packs" }, icon("plus"), "Add rule packs"))]
      : pack === undefined ? [h("h3", null, "No rule pack by that name."), h("p", null, h("span.mono", null, ui.pack))]
        : added ? [h("h3", null, `No ${pack.name} rules in ${repo} yet.`), h("p", null, pack.covers), h("p.acts", null, removePackControl(pack))]
        : [h("h3", null, `${pack.name} isn’t added to ${repo}.`), h("p", null, pack.covers),
          h("p.acts", null, h("button.btn.sm.solid", { "data-act": "addpack", "data-i": pack.id }, icon("plus"), "Add pack"))])));
}

function renderHead(all, pack) {
  const searching = onSearch(), language = languageHere(), languageTitle = language === null ? null : languageName(language) ?? language;
  const name = searching ? SEARCH_RULES : languageTitle ?? pack?.name ?? CUSTOM_RULES, onN = runningOf(all);
  setText(page.title, name);
  // How many are shown under a filter is said by the line of what is applied (`rule-controls.js`), not here.
  setText(page.count, searching ? searchCount(all) : language !== null ? languageCount(all) : enforcementCounts(all));
  setClass(page.count, "mix", onN < all.length);
  const total = totalFires(), n = all.reduce((sum, r) => sum + fires(r.rule.id), 0);
  setAttr(page.share, "hidden", total === 0 || searching || language !== null);
  setText(page.share, `${fmt(n)} of ${fmt(total)} violations`);
  setAttr(page.share, "title", `Violations of these rules, of all violations ${rangeLabel()}`);
  // Remove pack sits at the title's right; once clicked, its question takes the counts line and the button goes. The
  // worktree's own rules are no attachment to remove: the files in its `.rerail/rules` decide them. Nor is a custom
  // pack: the repo's `.rerail/packs.json` lists it.
  const asking = pack ? ui.removeAsk === pack.id : false;
  setContent(page.removeButton, JSON.stringify([pack?.id, asking]), () => (pack && !asking && !isWorktreePack(pack) && !isCustomPack(pack)
    ? h("button.btn.sm.danger.outline", { "data-act": "removepack", "data-i": pack.id }, "Remove pack")
    : null));
  setContent(page.ask, JSON.stringify([pack?.id, asking, repoName()]), () => (asking ? removePackControl(pack) : null));
  const repo = repoName() || "this repo";
  const pitch = searching ? searchPitch(repo) : language !== null ? languagePitch(languageTitle, repo) : pack ? pack.covers ?? "" : customPitch(repo, all);
  setAttr(page.pitch, "hidden", pitch === "");
  setText(page.pitch, pitch);
  alsoLine(page.also, pack);
}

/** The whole-pack switch, labelled All: on while every rule is on, halfway while some are, with how many beside it. */
function renderPackAll(all, name) {
  const { on, total, state } = packSwitch(all), sw = page.packAll.lastChild;
  setAttr(sw, "aria-checked", state);
  // A switch has no halfway state: while some rules are on it is announced as a checkbox, which has one.
  setAttr(sw, "role", state === "mixed" ? "checkbox" : "switch");
  setText(page.packAll.firstChild, state === "mixed" ? `All · ${fmt(on)} of ${fmt(total)} on` : "All");
  setAttr(sw, "aria-label", `Turn all ${fmt(total)} ${name} rules ${switchTurnsOn(state) ? "on" : "off"}`);
  setAttr(sw, "title", state === "true" ? `Turn all ${fmt(total)} off` : on > 0 ? `Turn the other ${fmt(total - on)} on` : `Turn all ${fmt(total)} on`);
}

/** The search box, the filters and Sort over the table, with the whole-pack switch at the end of their row; none on Search rules or a language's page. */
function renderControls(all, pack) {
  const controls = ruleControls(all);
  if (controls.root.parentNode !== page.controls) page.controls.replaceChildren(controls.root);
  setAttr(controls.slot, "hidden", acrossPacks());
  if (acrossPacks()) return;
  if (page.packAll.parentNode !== controls.slot) controls.slot.replaceChildren(page.packAll);
  renderPackAll(all, pack?.name ?? "custom");
}

export function render(root) {
  if (page === null) build();
  const all = pageAll();
  if (all === null || all.length === 0) { renderNotice(root); return; }
  if (page.root.parentNode !== root) root.replaceChildren(page.root);
  setClass(page.root, "find", acrossPacks());
  const pack = pagePack(), shown = shownRules(all);
  renderHead(all, pack);
  // Custom rules names the checkout's own rules that an edited copy runs in place of, as their pack's page did,
  // and offers a batch "Move all to repo" banner when 2+ movable rules are still kept on this computer (or a
  // shadowed-personal-rules notice when PERSONAL_RULES is enabled). Search rules and a language's page have none:
  // they are no pack's page.
  const editsOf = acrossPacks() ? null : pack ?? data.packs.find(isWorktreePack) ?? null;
  const movable = movableCustomRules(all);
  const moveKey = movable.length >= 2
    ? [movable.length, ui.scope?.checkout ?? null, data.checkoutBranch ?? null, movingAll]
    : null;
  const shadowed = onCustomRules() && data.personalRulesExperiment === true ? data.shadowedPersonalRules : [];
  const shadowedKey = shadowed.map(rule => `${rule.ruleId}:${rule.fileName}`);
  setContent(page.edits, JSON.stringify([packEditsKey(editsOf), moveKey, shadowedKey]), () => [
    packEditsNotice(editsOf),
    moveAllBanner(movable),
    shadowedPersonalBanner(shadowed),
  ]);
  renderControls(all, pack);
  renderRuleTable(page.table, tableRows(shown));
}

/**
 * The whole-pack switch's toast once saved, and the start of the one when a write fails, for `n` rules of `pack`
 * (Custom rules when null).
 */
function switchToasts(pack, n, state) {
  const many = pack ? `All ${fmt(n)} ${pack.name} rules are ${state}.` : `All ${fmt(n)} custom rules are ${state}.`;
  const one = pack ? `The ${pack.name} rule is ${state}.` : `The custom rule is ${state}.`;
  return { label: n === 1 ? one : many, failure: `Couldn’t turn ${pack ? `${pack.name} rules` : "the custom rules"} ${state}` };
}

/** The whole-pack switch: a mixed or all-off page turns every rule on, an all-on page turns them all off. */
function togglePage() {
  const all = pageAll();
  if (all === null || all.length === 0) return;
  const turnOn = switchTurnsOn(packSwitch(all).state), pack = pagePack(), state = turnOn ? "on" : "off";
  const { label, failure } = switchToasts(pack, all.length, state);
  // A pack's rules follow one setting for the pack.
  if (pack) { writes.setPackEnabled(pack.id, turnOn, label, failure); return; }
  // Custom rules holds two kinds: the checkout's own rules follow one setting, their pack's, and the rules kept on this
  // computer have no pack, so each gets its own. One change switches both (`setCustomEnabled`); its toast counts the
  // rows that switched, which leaves out the checkout's own while their folder is loading.
  const own = all.find(isRepoRule);
  writes.setCustomEnabled(own?.source.id, all.filter(r => !isRepoRule(r)).map(r => r.rule.id), turnOn, n => switchToasts(pack, n, state).label, failure);
}

/** Move all movable computer-local rules on Custom rules into `.rerail/rules/` for the scoped checkout. */
async function moveAllCustom() {
  if (movingAll) return;
  const all = pageAll();
  const ids = all === null ? [] : movableCustomRules(all).map(r => r.rule.id);
  if (ids.length === 0) return;
  movingAll = true;
  invalidate();
  try {
    await moveAllRules(ids);
  } finally {
    movingAll = false;
    invalidate();
  }
}

export const actions = {
  ...ruleControlActions,
  ptoggle: togglePage,
  dismisspackedits: id => { dismissPackEdits(id); invalidate(); },
  moveall: moveAllCustom,
};
export const onInput = ruleControlInput;
export const onChange = ruleControlChange;
