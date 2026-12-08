/**
 * A pack page's rule table (`#pack/<id>`, `#created`): the column labels Rule · Enforcement · Violations · On/off, then one row per
 * rule, reconciled in place on every poll. A row opens the rule's sheet; its switch turns the rule on or off.
 */
import { h, setAttr, setText, setClass, syncChildren } from "../dom.js";
import { fmt, plural, whenLabel } from "../format.js";
import { INTERNAL_TESTING, isFromPack, isInternalTesting, isLog, isRunning, notRunningReason, ON_COMPUTER, riskLabel, violationOutcomes } from "../derive.js";
import {
  isMeasured, isAudited, fires, allFires, activityAnswered, activityAllAnswered, activityOf, activityAllOf, rangeLabel, titleOf, panelRuleId, dimensionsOf, rulesArray,
} from "../state.js";
import { enforcementTag, ruleTableHead, updateEnforcementTag } from "./enforcement.js";
import { editedCopiesIn } from "./rule-changes.js";

export const CREATE_COMMAND = "/rerail-create";

/* ---------- rows ---------- */

function createRow(stored) {
  const id = stored.rule.id;
  const title = h("button.t", { "data-act": "detail", "data-i": id });
  const count = h("span.count.num", null, h("b"));
  const sw = h("button.sw", { role: "switch", "aria-checked": "false", "data-act": "toggle", "data-i": id });
  const enforcement = enforcementTag();
  const stopped = h("span.badge", { hidden: true }, "Not running");
  // A rule that is off while its edited copy runs in its place, from Custom rules.
  const edited = h("span.badge", { hidden: true, title: "Your edited copy of this rule runs from Custom rules. Open the rule to see it." }, "Edited");
  const internal = h("span.badge", { hidden: true, title: "Not in this release." }, INTERNAL_TESTING);
  // On Custom rules, a rule that is not in the repo: usually the few among many, and the ones nobody else gets.
  const local = h("span.badge", { hidden: true }, ON_COMPUTER);
  const folder = h("span.mono", { title: "Added at" });
  const risk = h("span", { hidden: true });
  const last = h("span");
  const row = h("div.row", { "data-act": "detail", "data-i": id },
    h("div.rmain", null, h("div.rtitle", null, title), h("div.rside", null, enforcement, count, sw),
      h("div.rmeta", null, local, internal, stopped, edited, h("span.mono", null, id), risk, folder, last)));
  row._r = { title, count, sw, enforcement, local, internal, stopped, edited, folder, risk, last };
  return row;
}

/**
 * A count's hover: `f` violations in the range, and that the agent wasn't told when every one is Log only (one whose
 * steer was declined before the rule went to Log was told).
 */
export function loggedTip(stored, f) {
  return isLog(stored) && !stored.mixed && violationOutcomes(activityOf(stored.rule.id)).logged === f
    ? `${fmt(f)} logged ${rangeLabel()}. Agent not told.`
    : `${fmt(f)} ${plural(f, "violation")} logged ${rangeLabel()}`;
}

/** The violation count: a number, 0 when audited and clean, a dash when it has never been audited. */
function countContent(stored) {
  const id = stored.rule.id;
  if (!isMeasured(id)) return { text: "–", zero: true, tip: "Not counted in this release." };
  if (!activityAnswered()) return { text: "–", zero: true, tip: "Loading…" };
  const f = fires(id);
  if (f) return { text: fmt(f), zero: false, tip: loggedTip(stored, f) };
  if (!activityAllAnswered()) return { text: "–", zero: true, tip: "Loading…" };
  if (isAudited(id)) return { text: "0", zero: true, tip: `None logged ${rangeLabel()}` };
  return { text: "–", zero: true, tip: "Not run yet." };
}

/** The "Not running" badge: a rule switched on that Rerail runs nowhere, and why in its hover. */
function updateStopped(badge, stored) {
  setAttr(badge, "hidden", isRunning(stored) || !stored.enabled);
  setAttr(badge, "title", notRunningReason(stored));
}

/** The rule's risk and severity, as its pack gives them; its layer and hazard, the id it shares with other packs, on hover. */
function updateRisk(span, stored) {
  const dimensions = dimensionsOf(stored);
  setAttr(span, "hidden", dimensions === undefined);
  if (dimensions === undefined) return;
  setText(span, `${riskLabel(dimensions.risk)} · ${dimensions.severity}`);
  setAttr(span, "title", [`Layer: ${dimensions.layer}`, ...(dimensions.hazard ? [`Hazard: ${dimensions.hazard}`] : [])].join(" · "));
}

function updateRow(row, stored) {
  const id = stored.rule.id, r = row._r, title = titleOf(stored);
  setClass(row, "off", !isRunning(stored));
  updateStopped(r.stopped, stored);
  // Only a rule of the library comes from no pack at all: the checkout's own rules are in the repo.
  setAttr(r.local, "hidden", isFromPack(stored));
  setAttr(r.edited, "hidden", stored.enabled || !table.copies.has(id));
  setAttr(row, "aria-selected", panelRuleId() === id ? "true" : null);
  setText(r.title, title);
  setAttr(r.title, "title", title);
  const count = countContent(stored);
  const b = r.count.firstChild;
  setText(b, count.text);
  setClass(b, "zero", count.zero);
  setAttr(r.count, "title", count.tip);
  updateEnforcementTag(r.enforcement, stored);
  setAttr(r.sw, "aria-checked", String(stored.enabled));
  setAttr(r.sw, "aria-label", `Turn ${title} ${stored.enabled ? "off" : "on"}`);
  setAttr(r.internal, "hidden", !isInternalTesting(stored));
  // The folders the rule is added at, when it is not the whole repository.
  setText(r.folder, stored.folders.filter(f => f !== "").join(", "));
  setAttr(r.folder, "hidden", stored.folders.every(f => f === ""));
  updateRisk(r.risk, stored);
  const lastSeen = activityAllOf(id).lastSeenAt;
  const lastText = allFires(id) && lastSeen ? `last logged ${whenLabel(lastSeen)}` : "";
  setText(r.last, lastText);
  setAttr(r.last, "hidden", lastText === "");
}

/* ---------- the table ---------- */

let table = null;

function build() {
  const list = h("div.list");
  const noMatch = h("div.list", { hidden: true }, h("div.empty", null, h("h3", null, "No matches."), h("p", null, "Try a different search or filter.")));
  const loading = h("div.list", { hidden: true }, h("div.empty", { role: "status" }, "Loading violations…"));
  const head = ruleTableHead();
  table = { root: h("div.rtable", null, head, list, noMatch, loading), head, list, noMatch, loading, copies: new Map() };
}

/** Draw the filtered rules. Null means the filter needs a reply; an empty list means no rules match. */
export function renderRuleTable(root, rules) {
  if (table === null) build();
  if (table.root.parentNode !== root) root.replaceChildren(table.root);
  const rows = rules ?? [], showRows = rows.length > 0;
  setAttr(table.head, "hidden", !showRows);
  setAttr(table.list, "hidden", !showRows);
  setAttr(table.noMatch, "hidden", showRows || rules === null);
  setAttr(table.loading, "hidden", rules !== null);
  // Read once for every row: which rules an edited copy runs in place of, for their Edited tag.
  table.copies = editedCopiesIn(rulesArray());
  syncChildren(table.list, rows, r => r.rule.id, createRow, updateRow);
}
