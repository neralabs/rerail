/**
 * The sheet. A rule, as the v8 design reads it: the switch and "Edit with coding agent" in the header, then what
 * Rerail does on a violation (with the Steer · Log choice), its numbers (seen and declined in the range, seen since install),
 * its description, where it came from and when, where it
 * applies, what the coding agent sees (Edit hands a new text to the coding agent), its recent violations, and for a
 * rule created by you a Delete in a footer at the end. A rule pack's contents render here too (`pack-panel.js`).
 */
import { h, setAttr, setText, setContent, icon } from "../dom.js";
import { checkoutOf, fmt, whenLabel, clock, violationOwner } from "../format.js";
import { ruleMode, modeLabel, isLog, IN_REPO, ON_COMPUTER, PERSONAL, packOriginName, UNKNOWN_PACK_ORIGIN, notRunningReason, isBudgetStopped, scopeText, conditionText, messageText, MODE_PLAIN } from "../derive.js";
import { data, ui, rangeLabel, fires, allFires, isMeasured, ruleFindings, ruleFindingsTotal, titleOf, packOfRule, attachedPackOf, packDefinitionPending, packsAnswer, dimensionsOf, repoName, isCustomRule, isRepoRule, editIsCopy } from "../state.js";
import { renderPackPanel } from "./pack-panel.js";
import { editRows, editRowsKey } from "./rule-changes.js";
import { tagsOf } from "../models/rule-search.js";
import { riskChip } from "./search-rows.js";
import { enforcementTag, modeChoice, updateEnforcementTag, updateModeChoice } from "./enforcement.js";
import { outcomesOf } from "../history-model.js";
import { ASK, ASK_OPEN, LOG_NOTE, askPrompt, agentSeesHint, askHint, fmtDay, canDelete, canMoveToRepo, canRemoveLocalCopy, cleanWaitNote, deleteConsequences, editedCopyNote, movePromptNote, splitPath } from "./rule-sheet-model.js";
import { sheetState, syncSheetState, askRule } from "./rule-sheet-actions.js";

const kv = rows => rows.flatMap(([k, v, cls]) => [h("dt", null, k), h("dd", { class: cls }, v)]);
const RECENT_SHOWN = 3;

/** At most two sentences of a description; the pack copy keeps them short upstream too. */
function twoSentences(text) {
  const sentences = String(text).match(/[^.!?]+[.!?]+(\s|$)/gu);
  return sentences && sentences.length > 2 ? `${sentences.slice(0, 2).join("").trim()}…` : String(text).trim();
}

const capitalize = s => (s ? s[0].toUpperCase() + s.slice(1) : s);
const repoLabel = () => repoName() || "this repo";

/** What the coding agent is told on a violation: the newest violation's message, else the rule's own. */
const agentSees = (stored, id) => ruleFindings(id)[0]?.message ?? messageText(stored);

/* ---------- rule ---------- */

let p = null;

function buildRule() {
  const el = {};
  el.back = h("button.back", { "data-act": "panelback" }, "← Back to list");
  el.title = h("h2");
  el.sw = h("button.sw", { role: "switch", "aria-checked": "false", "data-act": "toggle" });
  el.swText = h("span");
  el.ask = h("button.btn.sm.solid", { "data-act": "asktoggle", "aria-expanded": "false" }, "Edit with coding agent");
  el.askChips = h("div.chips", null, ASK.map(([k, l]) => h("button.chip", { "data-act": "askintent", "data-i": k, "aria-pressed": "false" }, l)));
  el.askText = h("textarea", { id: "askText", readonly: true, rows: 3, "aria-label": "Prompt for your coding agent" });
  el.askWhere = h("p.why.top");
  el.askWhy = h("p.why");
  el.pask = h("div.pask.sask", { hidden: true },
    h("button.x", { "data-act": "asktoggle", "aria-label": "Close" }, "✕"),
    h("p.lbl", null, "Edit with coding agent"), el.askWhere, el.askChips,
    h("div.cmd", null, el.askText, h("button.btn.sm.solid", { "data-act": "askcopy" }, icon("copy"), "Copy")),
    el.askWhy);
  el.enforcement = enforcementTag();
  el.modeText = h("p");
  el.modes = modeChoice();
  // Each card reads the same three lines, so their numbers and words line up: how many, what, over when.
  const stat = (what, tip) => h("div", { title: tip }, h("b.num"), h("span", null, what), h("small"));
  el.stats = h("div.pstats", null,
    stat("seen", "Violations of this rule Rerail saw in the range, steered or not."),
    stat("declined", "Violations whose steer the coding agent declined, recording why with rerail feedback."),
    stat("seen", "Violations of this rule Rerail saw since it was installed."));
  el.statsNone = h("p.pstats-none");
  el.description = h("p.desc");
  el.source = h("dl.kv");
  el.sourceAction = h("div");
  el.applies = h("p");
  el.sees = h("section.psec.sees");
  el.seesWhy = h("p.why");
  el.recent = h("div");
  el.foot = h("div.pfoot");
  el.notRunning = h("div");
  el.body = h("div.pbody", null, el.pask, el.notRunning,
    h("div.enf", null, h("div.enfhead", null, h("div.lbl", null, "On a violation"), el.enforcement), el.modes, el.modeText),
    el.stats, el.statsNone,
    h("section.psec", null, h("h3", null, "Description"), el.description),
    h("section.psec", null, h("h3", null, "Source"), el.source, el.sourceAction),
    h("section.psec", null, h("h3", null, "Where it applies"), el.applies),
    el.sees,
    h("section.psec.sep", null, h("h3", null, "Recent history"), el.recent),
    el.foot);
  el.root = h("div.pwrap", null,
    h("div.phead", null,
      h("div.ptop", null, h("div", null, el.back, el.title), h("button.x", { "data-act": "close", "aria-label": "Close" }, "✕")),
      h("div.pact", null, el.sw, el.swText, h("span.grow"), el.ask)),
    el.body);
  p = el;
}

/** The note under the prompt box in `renderAsk`: finish-sentence cue plus what saving does. */
function askWhyText(stored) {
  const lead = ASK_OPEN[ui.askIntent] ? "Finish the sentence after pasting." : "";
  const tail = ui.askIntent === "ask"
    ? "Your coding agent answers from the rule and its History."
    : askHint({ copy: editIsCopy(stored) });
  return [lead, tail].filter(Boolean).join(" ");
}

function renderAsk(stored) {
  setAttr(p.ask, "aria-expanded", String(ui.askOpen));
  // An open box marks its button instead of a second primary beside the box's own Copy.
  setAttr(p.ask, "class", ui.askOpen ? "btn sm open" : "btn sm solid");
  setAttr(p.pask, "hidden", !ui.askOpen);
  if (!ui.askOpen) return;
  for (const c of p.askChips.children) setAttr(c, "aria-pressed", String(c.dataset.i === ui.askIntent));
  const prompt = askPrompt(askRule(stored), ui.askIntent);
  if (p.askText.value !== prompt) p.askText.value = prompt;
  setText(p.askWhere, `Pick what to change, then paste the prompt into a coding agent session in ${repoLabel()}.`);
  setText(p.askWhy, askWhyText(stored));
}

/** What the rule does on a violation: the tag on the "On a violation" line, the choice that changes it, and the sentence that says what that means. */
function renderModes(stored) {
  updateEnforcementTag(p.enforcement, stored, "");
  updateModeChoice(p.modes, stored);
  // A rule that runs nowhere does nothing on a violation: the line says what it is set to, for when it runs again.
  setText(p.modeText, notRunningReason(stored) === null
    ? MODE_PLAIN[ruleMode(stored)] ?? ""
    : `Set to ${modeLabel(stored)}. This rule does not run here.`);
}

/** The three cards' count and caption: seen and declined in the range, seen since install; dashes if uncounted. */
function statCards(id) {
  if (!isMeasured(id)) return Array.from({ length: 3 }, () => ["–", "not counted yet"]);
  const when = rangeLabel();
  return [[fmt(fires(id)), when], [fmt(outcomesOf(id).declined), when], [fmt(allFires(id)), "since install"]];
}

function renderStats(stored, id) {
  // A measured rule that never saw one says so in a line; the three cells would all read nothing.
  const none = isMeasured(id) && allFires(id) === 0;
  setAttr(p.stats, "hidden", none);
  setAttr(p.statsNone, "hidden", !none);
  // Off is off in every folder: `enabled` also reads off for a rule on in only some of them.
  if (none) { setText(p.statsNone, stored.folderStates.every(state => !state.on) ? "This rule is off. It sees and steers nothing." : "No violations yet."); return; }
  statCards(id).forEach(([count, caption], i) => {
    const card = p.stats.children[i];
    setText(card.firstChild, count);
    setText(card.lastChild, caption);
  });
}

/**
 * For a rule switched on that runs nowhere (its options don't apply, or Rerail does not run its document), that it
 * does not run and why: its switch and mode below say what it would do; nothing for a rule that runs or is off. One
 * Rerail turned off for its budget says so, with Try again (decision 0796).
 */
function renderNotRunning(stored) {
  const reason = notRunningReason(stored);
  const stopped = isBudgetStopped(stored);
  setContent(p.notRunning, JSON.stringify([stored.rule.id, reason, stopped]), () => (reason === null ? null
    : h("div.welcome.warn", { role: "status" }, icon("steered", 22), h("div", null,
      h("b", null, stopped ? "Turned off by Rerail: over budget." : "On, but not running."),
      h("p", null, reason),
      stopped ? h("button.btn.sm.solid", { "data-act": "tryagain", "data-i": stored.rule.id }, "Try again") : null))));
}

/** The pack origin row for a non-custom rule; `null` while pack definitions are pending. */
function packOriginRow(stored, pack) {
  // A third party's pack names its publisher beside it: Rerail has not reviewed it.
  if (pack) return ["Rule pack", packOriginName(pack)];
  return packDefinitionPending(stored) || packsAnswer() === null ? null : ["Origin", `${UNKNOWN_PACK_ORIGIN}, added on its own`];
}

/** The leading Source rows ("Where it lives" for custom rules, else the pack origin); empty while pending. */
function sourceOriginRows(stored) {
  if (isCustomRule(stored)) {
    if (isRepoRule(stored)) {
      return { key: IN_REPO, rows: [["Where it lives", [IN_REPO, ", in ", h("span.mono", null, ".rerail/rules")]]] };
    }
    const personal = data.personalRulesExperiment === true ? stored.personalOrigin : undefined;
    if (personal) {
      const scope = personal.scope === "all"
        ? "All repositories"
        : personal.repositories.length <= 1
          ? "This repository"
          : `${personal.repositories.length} repositories`;
      return {
        key: `personal:${personal.fileName}:${scope}`,
        rows: [
          ["Where it lives", [PERSONAL, ", in ", h("span.mono", null, `~/.rerail/rules/${personal.fileName}`)]],
          ["Personal scope", scope],
        ],
      };
    }
    return { key: ON_COMPUTER, rows: [["Where it lives", ON_COMPUTER]] };
  }
  const from = packOriginRow(stored, attachedPackOf(stored) ?? packOfRule(stored));
  return { key: from, rows: from === null ? [] : [from] };
}

/**
 * Where the rule comes from and when it was added here and last edited. A pack's rule names its pack. A custom rule
 * says where it lives, in the repo's own folder or in `~/.rerail/rules/`, never who made it: Rerail cannot know that. A rule
 * that was edited says what it was edited from, or that its edited copy runs in its place (`rule-changes.js`).
 */
function renderSource(stored, id) {
  const { key, rows } = sourceOriginRows(stored);
  // A rule's tags are listed here, since its row does not show them.
  const tags = [...tagsOf(stored)].sort((a, b) => a.localeCompare(b));
  // Its risk comes first, as the chip its row shows, with the same hover; a rule with no risk has no such row.
  const dimensions = dimensionsOf(stored);
  setContent(p.source, JSON.stringify([id, key, tags, dimensions ?? null, editRowsKey(stored)]), () => kv([
    ...(dimensions === undefined ? [] : [["Risk", riskChip(dimensions)]]),
    ...rows,
    ["Rule id", id, "mono"],
    ...(tags.length > 0 ? [["Tags", tags.join(", ")]] : []),
    ...editRows(stored, fmtDay),
  ]));
  renderSourceAction(stored, id);
}

/**
 * Migration actions inside Source: "Move to repo" for a movable rule kept on this computer (when scoped to a
 * checkout and turned on), quiet muted notes explaining why a local rule cannot move yet (edited copy, turned off, or
 * repository-only view), or "Remove local copy" (with a merge-check confirmation when unmerged or diverged) for a
 * repo rule that still has a local fallback copy.
 */
function renderSourceAction(stored, id) {
  const hasCheckout = Boolean(ui.scope?.checkout);
  const localCustom = isCustomRule(stored) && !isRepoRule(stored);
  const copiedFrom = localCustom && stored.copiedFromRuleId ? stored.copiedFromRuleId : null;
  const turnedOff = localCustom && !copiedFrom && canDelete(stored) && !stored.enabled;
  const needsCheckout = localCustom && !copiedFrom && canDelete(stored) && Boolean(stored.enabled) && !hasCheckout;
  const movable = localCustom && canMoveToRepo(stored, hasCheckout);
  const hasFallback = isRepoRule(stored) && canRemoveLocalCopy(stored, hasCheckout);
  const shadowsPersonal = data.personalRulesExperiment === true && isRepoRule(stored) && stored.shadowsPersonalRule === true;
  const show = movable || hasFallback || shadowsPersonal || copiedFrom !== null || turnedOff || needsCheckout;
  setAttr(p.sourceAction, "hidden", !show);
  if (!show) { setContent(p.sourceAction, "none", () => null); return; }
  const moving = sheetState.movingId === id;
  const cleaning = sheetState.cleaningId === id;
  const wait = hasFallback && sheetState.cleanWait?.ruleId === id ? sheetState.cleanWait : null;
  const checkoutPath = ui.scope?.checkout ?? null;
  const branch = data.checkoutBranch ?? null;
  setContent(p.sourceAction, JSON.stringify([id, movable, hasFallback, shadowsPersonal, copiedFrom, turnedOff, needsCheckout, moving, cleaning, wait?.defaultBranch ?? null, wait?.diverged === true, wait !== null, checkoutPath, branch]), () => {
    if (copiedFrom !== null) {
      return h("div.psrc-act", null, h("p.muted", null, editedCopyNote(copiedFrom)));
    }
    if (turnedOff) {
      return h("div.psrc-act", null,
        h("p.muted", null, "Turn this rule on before moving it to ", h("span.mono", null, ".rerail/rules"), " — repo files run for everyone."));
    }
    if (needsCheckout) {
      return h("div.psrc-act", null,
        h("p.muted", null, "Open a checkout of this repo to move this rule into ", h("span.mono", null, ".rerail/rules"), "."));
    }
    if (movable) {
      return h("div.psrc-act", null,
        h("p.muted", null, movePromptNote(checkoutPath, branch)),
        h("div.psrc-btns", null,
          h("button.btn.sm", { "data-act": "movetorepo", "data-i": id, disabled: moving }, moving ? "Moving…" : "Move to repo")));
    }
    if (wait !== null) {
      return h("div.psrc-act", null,
        h("p.muted", null, cleanWaitNote(wait)),
        h("div.psrc-btns", null,
          h("button.btn.sm", { "data-act": "cleancancel", disabled: cleaning }, "Cancel"),
          h("button.btn.sm", { "data-act": "cleanlocalforce", "data-i": id, disabled: cleaning }, cleaning ? "Removing…" : "Remove anyway")));
    }
    if (shadowsPersonal) {
      return h("div.psrc-act", null,
        h("p.muted", null, "This team rule shadows your personal rule with the same id in ", h("span.mono", null, "~/.rerail/rules"), "."),
        hasFallback
          ? h("div.psrc-btns", null,
            h("button.btn.sm", { "data-act": "cleanlocal", "data-i": id, disabled: cleaning }, cleaning ? "Removing…" : "Remove local copy"))
          : null);
    }
    return h("div.psrc-act", null,
      h("p.muted", null, "A local copy is still kept on this computer as a fallback for branches without ", h("span.mono", null, ".rerail/rules"), "."),
      h("div.psrc-btns", null,
        h("button.btn.sm", { "data-act": "cleanlocal", "data-i": id, disabled: cleaning }, cleaning ? "Removing…" : "Remove local copy")));
  });
}

/** What the coding agent sees, read-only, with Edit handing a new text to the coding agent. */
function renderSees(stored, id) {
  const message = agentSees(stored, id);
  setAttr(p.sees, "hidden", message === "");
  if (message === "") return;
  const editing = sheetState.agentEdit;
  const log = isLog(stored);
  // Keyed on the edit state, not the text, so a poll never rebuilds the draft while it is being written.
  setContent(p.sees, editing ? `edit|${id}` : `show|${id}|${message}|${log}`, () => [
    h("div.h3row", null, h("h3", null, "What the agent sees"),
      editing ? null : h("button.btn.sm.ghost.link", { "data-act": "promptedit" }, "Edit")),
    editing ? agentSeesEdit(message) : [
      h("p", null, h("span.said2", null, message)),
      log ? h("p.muted.note2", null, LOG_NOTE) : null,
    ],
  ]);
  if (editing) {
    const hint = agentSeesHint({ copy: editIsCopy(stored), log });
    setText(p.seesWhy, hint);
    setAttr(p.seesWhy, "hidden", hint === "");
  }
}

/** The hand-off: an editable draft of the text and what saving it does; Copy prompt asks the coding agent to save it. */
function agentSeesEdit(message) {
  const draft = h("textarea", { id: "agentDraft", rows: 3, "aria-label": "New text for what the agent sees" });
  draft.value = message;
  return h("div.pask.sees-edit", null,
    draft,
    p.seesWhy,
    h("div.foot", null, h("span"), h("span.btns",
      null,
      h("button.btn.sm", { "data-act": "promptcancel" }, "Cancel"),
      h("button.btn.sm.solid", { "data-act": "promptcopy" }, icon("copy"), "Copy prompt"))));
}

/** The violation's session button; for a shared violation, one per agent whose edits were in it. */
function ownerButton(owner) {
  const button = o => h("button.open", { "data-act": "session", "data-i": o.session, title: o.title, disabled: o.session === null }, o.label);
  return owner.claimants.length === 0 ? button(owner) : h("span.owners", { title: owner.title }, owner.claimants.map(button));
}

/**
 * One violation: what the agent was told (when it differs from the rule's text), the file and its folder, the
 * checkout or worktree its check ran in, when, and its session.
 */
function violationRow(x, said) {
  const { file, dir } = splitPath(x.path), checkout = checkoutOf(x);
  return h("div.rrow", null,
    x.message && x.message !== said ? h("span.m", null, x.message) : null,
    file ? h("span.file.mono", { title: x.path }, file) : h("span.file.muted", null, "No path recorded"),
    ownerButton(violationOwner(x)),
    h("span.dir", null, h("span.mono", { title: dir }, dir), checkout === null ? null : h("span.ck", { title: checkout.title }, checkout.label)),
    h("span.when", null, `${capitalize(whenLabel(x.at))} · ${clock(x.at)}`));
}

function renderRecent(stored, id) {
  const top = ruleFindings(id).slice(0, RECENT_SHOWN), all = allFires(id), total = ruleFindingsTotal(id);
  const said = agentSees(stored, id);
  setContent(p.recent, `${id}|${top.map(x => `${x.auditId}:${x.id}`).join(",")}|${total}|${all}|${ui.range}|${said}`, () => {
    // A measured rule that never saw one already says so above the description.
    if (top.length === 0) return h("p.muted", null, all ? "Nothing in this range."
      : isMeasured(id) ? "None yet." : "Not counted in this release.");
    return [h("div.ract", null, top.map(x => violationRow(x, said))),
      h("button.btn.sm.ghost.link", { "data-act": "actrule", "data-i": id, style: "margin-top:6px" },
        total > RECENT_SHOWN ? `See all ${fmt(total)} in History` : "See it in History")];
  });
}

/** Delete, for a rule created by you: a quiet button, then what it does and the second click. */
function renderFoot(stored, id) {
  const deletable = canDelete(stored);
  setAttr(p.foot, "hidden", !deletable);
  if (!deletable) return;
  const confirm = sheetState.delConfirm, past = allFires(id), repo = repoLabel();
  setContent(p.foot, JSON.stringify([id, confirm, past, stored.enabled, repo]), () => (confirm
    ? h("div.pask.pdelbox", null,
      h("p.lbl", null, `Delete “${id}”?`),
      h("ul", null, deleteConsequences({ repo, pastViolations: past, on: stored.enabled }).map(line => h("li", null, line))),
      h("div.foot", null, h("span"), h("span.btns", null,
        h("button.btn.sm", { "data-act": "delcancel" }, "Cancel"),
        h("button.btn.sm.danger.solid", { "data-act": "delgo", "data-i": id }, "Delete rule"))))
    : h("button.btn.sm.danger.quiet", { "data-act": "delask", "aria-expanded": "false" }, "Delete rule")));
}

function renderRule(root, stored) {
  if (p === null) buildRule();
  if (p.root.parentNode !== root) { root.replaceChildren(p.root); delete root.dataset.sig; }
  const id = stored.rule.id;
  syncSheetState(id);
  setText(p.back, ui.backToPack ? `← Back to ${data.packs.find(x => x.id === ui.backToPack)?.name ?? "the rule pack"}` : "← Back to list");
  setAttr(p.back, "class", ui.backToPack ? "back show" : "back");
  setText(p.title, titleOf(stored));
  setAttr(p.title, "title", titleOf(stored));
  setAttr(p.sw, "aria-checked", String(stored.enabled));
  setAttr(p.sw, "aria-label", `Turn ${titleOf(stored)} ${stored.enabled ? "off" : "on"}`);
  setAttr(p.sw, "data-i", id);
  setText(p.swText, stored.enabled ? "On" : "Off");
  renderAsk(stored);
  renderModes(stored);
  renderNotRunning(stored);
  renderStats(stored, id);
  setText(p.description, twoSentences(conditionText(stored) || `${titleOf(stored)}.`));
  renderSource(stored, id);
  setText(p.applies, scopeText(stored));
  renderSees(stored, id);
  renderRecent(stored, id);
  renderFoot(stored, id);
}

/** Render whichever sheet `ui.panel` names, and mark the page so the grid makes room for it. */
export function renderPanel(root) {
  const panel = ui.panel;
  const stored = panel?.kind === "rule" ? data.rules.get(panel.id) : undefined;
  const pack = panel?.kind === "pack" ? data.packs.find(x => x.id === panel.id) : undefined;
  // A browser that lost the daemon's capability still holds what it read before: the page asking to connect it shows
  // alone. `ui.panel` stays, so the sheet opens again once the browser is connected.
  const open = !data.accessRequired && (stored !== undefined || pack !== undefined);
  const state = open ? "open" : "";
  if (document.body.dataset.panel !== state) document.body.dataset.panel = state;
  if (!open) return;
  if (stored) renderRule(root, stored);
  else renderPackPanel(root, pack);
}

/** Scroll the body back to the top when a different rule opens. */
export function resetPanelScroll() {
  if (p !== null) p.body.scrollTop = 0;
}
