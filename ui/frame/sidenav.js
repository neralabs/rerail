/**
 * The sidebar (`#sidenav`): Overview and Search rules; under Custom, Custom rules once the repository has a rule that
 * comes from no pack, the repo's custom packs (folders of rules its `.rerail` configuration lists; named by folder, and
 * more than five fold into one line with their count) and Create a rule; under Rule packs, one item per language the
 * repository has rules for, with how many of the rules for it are on, the open language's packs set in under it
 * (`menuGroups` in models/rule-search.js), any pack for no language under its kind, and Add rule packs;
 * History by rule and by session; Merge Assist, with how many of its conflicts are open, once the daemon answered that it runs Merge
 * Assist's experiment (none while that is unknown or off); Settings. Each item is a `nav` action to its view's hash
 * (`routes.js`).
 */
import { h, setContent, icon, searchIcon } from "../dom.js";
import { fmt, plural } from "../format.js";
import { CUSTOM_RULES, isCustomPack, isLog, isRunning } from "../derive.js";
import { CUSTOM_PACKS_FOLD_OVER, customPackLabel, customPackTip, customPacksCount, menuCustomPacks, menuGroups, pageShown } from "../models/rule-search.js";
import { data, ui, hasPendingPackDefinitions, ruleSections, repoName, onCustomRules } from "../state.js";
import { packIcon } from "../render/pack-panel.js";
import { openConflictCount } from "../merge-model.js";

/** A section's rules that run, of all of them: "24/71" in the item, "24 of 71 rules on" as its tooltip and accessible name. */
function onCount(section) {
  const all = section.groups.flatMap(g => g.all);
  // "On" is Log only or Steer, and a rule that can't run reads off: its hover splits the count, then any not running.
  const running = all.filter(isRunning), log = running.filter(isLog).length, held = all.filter(r => r.enabled).length - running.length;
  const on = fmt(running.length), total = fmt(all.length);
  return { short: `${on}/${total}`, long: `${on} of ${total} rules on: ${fmt(running.length - log)} steer, ${fmt(log)} log only${held ? `, ${fmt(held)} not running` : ""}` };
}

/** Where a pack sorts, as v8 ranks it: the packs set-up recommended here in their order, then the rest by name. */
function packRank(pack) {
  const at = (data.recommendations ?? []).findIndex(r => r.packId === pack.id);
  return at < 0 ? Number.MAX_SAFE_INTEGER : at;
}

/** Custom rules' hover: what the list holds, since its name alone does not say. */
const CUSTOM_TIP = `${CUSTOM_RULES}: the rules that aren’t from a pack, in the repo’s .rerail/rules folder`;

/** The items the repository adds: Custom rules once it has one (`custom`, else null), and its packs. */
function repositoryItems() {
  const sections = ruleSections();
  const mine = sections.find(s => s.kind === "mine");
  const packs = sections.filter(s => s.kind === "pack")
    .sort((a, b) => packRank(a.pack) - packRank(b.pack) || a.pack.name.localeCompare(b.pack.name, undefined, { sensitivity: "base" }));
  return {
    // Keep the Custom rules link available, but wait for pending pack definitions before showing its count (a rule
    // whose pack has not answered yet may be the checkout's own `.rerail/rules`).
    custom: mine !== undefined && mine.groups[0].all.length > 0
      ? { hash: "created", label: CUSTOM_RULES, n: hasPendingPackDefinitions() ? null : onCount(mine), current: onCustomRules() } : null,
    packs: packs.map(s => ({ hash: `pack/${s.pack.id}`, label: s.pack.name, n: onCount(s), pack: s.pack, current: ui.view === "pack" && ui.pack === s.pack.id })),
  };
}

/** Merge Assist's open conflicts that are not quiet: "3", or nothing at 0 and while the last read failed (the count may no longer hold). */
function mergeCount() {
  const n = data.mergeAssistError === null ? openConflictCount(data.mergeAssist, ui.mergeDismissing) : 0;
  if (n === 0) return null;
  const long = `${fmt(n)} open ${plural(n, "conflict")}`;
  return { short: fmt(n), long, cls: ".due" };
}

/** A sidebar item; a long pack name wraps to a second line, its icon and count staying on the first. */
function item(hash, label, glyph, { current = ui.view === hash, n = null, cls = "", title = label } = {}) {
  return h(`button.sn-item${cls}`, { "data-act": "nav", "data-i": hash, "aria-current": current ? "page" : "false", title },
    glyph, h("span.t", null, label), n === null ? null : h(`span.n${n.cls ?? ""}`, { title: n.long, "aria-label": n.long }, n.short));
}

/**
 * The Experimental section: its key (what it shows) and its nodes, Merge Assist with its count, once the daemon
 * answered that it runs Merge Assist's experiment; nothing while that is unknown or off, or without a repository.
 */
function experimentalSection(scoped) {
  if (!scoped || data.mergeAssistExperiment !== true) return { key: null, nodes: () => [] };
  const n = mergeCount();
  return {
    key: n?.short ?? "",
    nodes: () => [
      h("div.sn-h", null, "Experimental"),
      item("merge", "Merge Assist", icon("repo", 14), { n, title: "See when your work collides with work in flight, before it merges" }),
    ],
  };
}

/** What the sidebar says under Rule packs: why there are none, or nothing. */
function packsNote(scoped, setUp, packs) {
  if (!scoped) return null;
  if (!setUp) return `${repoName()} is not set up.`;
  return packs.length === 0 && data.loaded && !hasPendingPackDefinitions() ? "No rule packs yet." : null;
}

const isScoped = () => ui.scope !== null && !data.missing && data.repository !== null;

/* Whether the person opened or closed the fold of custom packs; null until they do, when it is open only on a custom pack's page. */
let foldOpen = null;
/**
 * The repo's custom packs, right under Custom rules, each drawn by `draw`; more than five fold into one line that
 * opens, with how many there are and, at its right, how many of their rules are on, as every row of the menu has. It
 * opens by itself on a custom pack's page, and otherwise stays as the person left it.
 */
function customPackItems(packs, draw) {
  const custom = menuCustomPacks(packs);
  if (custom.length <= CUSTOM_PACKS_FOLD_OVER) return custom.map(draw);
  const n = customPacksCount(custom);
  const fold = h("details.sn-fold", null,
    h("summary", { title: "Folders of rules kept in the repo, which its .rerail configuration lists" },
      h("span.t", null, `Custom packs (${fmt(custom.length)})`), h("span.n", { title: n.long, "aria-label": n.long }, n.short)), ...custom.map(draw));
  fold.open = foldOpen ?? custom.some(i => i.current);
  // A click on the line is the person's choice; the fold opening by itself is not.
  fold.firstChild.addEventListener("click", () => { foldOpen = !fold.open; });
  return [fold];
}

/** The search box's magnifier, sized as the menu's other icons. */
function searchGlyph() {
  const svg = searchIcon(14);
  svg.setAttribute("class", "ico");
  return svg;
}

export function renderSidenav(root) {
  // The menu is drawn with every page, so this is where a rule list learns that the person left it (its filters are its own).
  pageShown();
  const scoped = isScoped();
  const setUp = scoped && data.repository.setUp;
  const { custom, packs } = setUp ? repositoryItems() : { custom: null, packs: [] };
  const note = packsNote(scoped, setUp, packs.filter(i => !isCustomPack(i.pack)));
  const experimental = experimentalSection(scoped);
  // The rows under Rule packs: a language, one of its packs set in under it (`sub`), the line to the rest of them
  // (`more`, no icon), or a pack for no language.
  const groups = menuGroups(packs);
  const packRow = i => item(i.hash, i.label, i.more ? h("span.picon", { "aria-hidden": "true" }) : packIcon(i.pack), {
    current: i.current, n: i.n, cls: `${i.sub ? ".sub" : ""}${i.more ? ".more" : ""}`,
    ...(i.more ? { title: `${i.label}, on the language’s page` } : {}),
  });
  const signature = JSON.stringify([ui.view, ui.pack, ui.language, setUp, scoped, note, experimental.key, [custom, ...packs].filter(Boolean).map(i => [i.hash, i.label, i.n?.short, i.current]),
    groups.map(g => [g.label, g.items.map(i => [i.hash, i.label, i.n?.short, i.current, i.sub === true])])]);
  setContent(root, signature, () => [
    item("overview", "Overview", icon("overview", 14)),
    // Search rules covers custom rules and rule packs alike, so it sits beside Overview.
    setUp ? item("search", "Search rules", searchGlyph(), { title: "Find a rule in the custom rules or in any rule pack added here" }) : null,
    // What is kept in the repo, above what is installed: Custom rules, the custom packs and Create a rule.
    setUp ? h("div.sn-h", null, "Custom") : null,
    custom === null ? null : item(custom.hash, custom.label, icon("pencil", 14), { current: custom.current, n: custom.n, title: CUSTOM_TIP }),
    // A custom pack is named by its folder, with a folder icon where a rule pack has its two letters.
    customPackItems(packs, i => item(i.hash, customPackLabel(i.pack), icon("folder", 14), { current: i.current, n: i.n, title: customPackTip(i.pack) })),
    setUp ? item("create", "Create a rule", icon("plus", 14), { cls: ".add", title: "Rules are written with your coding agent. Shows the command to type." }) : null,
    h("div.sn-h", null, "Rule packs"),
    // A kind's label is text only: no page, no switch.
    groups.map(g => [g.label === null ? null : h("div.sn-sub", null, g.label), g.items.map(packRow)]),
    // In a narrow window, where the items run in rows, Add rule packs starts a row of its own.
    h("div.sn-break", { "aria-hidden": "true" }),
    note === null ? null : h("div.sn-empty", null, note),
    item("packs", "Add rule packs", icon("plus", 14), { cls: ".add" }),
    h("div.sn-h", null, "History"),
    item("history", "By rule", icon("rule", 14)),
    item("sessions", "By session", icon("session", 14)),
    experimental.nodes(),
    h("div.sn-foot", null, item("settings", "Settings", icon("gear", 14))),
  ]);
}
