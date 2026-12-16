/**
 * The head of a rule's sheet: its enforcement tag under the title, Off | Log only | Steer in place of a switch, one
 * sentence under it that says what the choice means (or, while the rule isn't running, why, with the control held at
 * Off), and two tabs: Overview (what the rule does to the coding agent and how often) and How it works (how Rerail
 * checks it, where, and its file).
 */
import { h, icon, setAttr, setContent } from "../dom.js";
import { notRunningReason, ruleMode } from "../derive.js";
import { data, panelRuleId } from "../state.js";
import { copyText, invalidate, writes } from "../shell.js";
import { modeFailedText, modeSetText } from "./rule-sheet-model.js";
import { STATE_NAME, enforcementTag, isHeld, stateOf, tagGlyph, updateEnforcementTag } from "./enforcement.js";
import { notRunningBanner } from "./rule-not-running.js";
import { renderTold, toggleToldAll } from "./rule-told.js";
import { renderHow, ruleFileOf } from "./rule-how.js";

const CHOICES = [["off", "Off", null], ["log", "Log only", "logged"], ["steer", "Steer", "steered"]];
const TABS = [["one", "Overview"], ["how", "How it works"]];

/** The tab shown: another rule opens on the tab that was open. */
const tabState = { tab: "one" };
/** Show tab `tab` ("one", Overview, or "how", How it works) at the next render. */
export const showTab = tab => { if (tab === "one" || tab === "how") tabState.tab = tab; };

/** The sheet's head parts, built once with the sheet. */
export function controlParts() {
  return {
    ctl: h("div.rangectl.enfctl", { role: "group", "aria-label": "Enforcement" },
      CHOICES.map(([value, label, glyph]) => h("button", { "data-act": "setenf", "data-i": value, "aria-pressed": "false" }, glyph ? icon(tagGlyph(glyph), 12) : null, label))),
    chip: h("div.enfchip", null, enforcementTag()),
    tabs: h("div.ptabs", { role: "tablist", "aria-label": "Rule" },
      TABS.map(([value, label]) => h("button", { role: "tab", "data-act": "settab", "data-i": value, "aria-selected": "false" }, label))),
    say: h("div.enfsay"),
    told: h("section.psec.told"),
    how: h("section.psec.hood"),
  };
}

/** The sentence under the control: what the choice means, from the next edit; while the rule isn't running, why. */
function saying(stored) {
  if (notRunningReason(stored) !== null) return notRunningBanner(stored);
  const state = stateOf(stored);
  if (state === "off") return "Rerail doesn’t check this rule, so nothing is sent to your coding agent.";
  if (state === "log") return "Rerail sees its violations for you to review. Nothing is sent to your coding agent.";
  if (ruleMode(stored) === "block") return "Set to Block, which steers for now: Rerail tells your coding agent when this rule is broken.";
  return "Rerail tells your coding agent when this rule is broken, from its next edit.";
}

/** Bring the head and both tabs up to date; `editBox` is the sheet's own Edit hand-off, open while `editing`. */
export function renderControl(p, stored, id, editBox, editing) {
  const state = stateOf(stored), held = isHeld(stored);
  for (const button of p.ctl.children) {
    setAttr(button, "aria-pressed", String(button.dataset.i === (held ? "off" : state)));
    setAttr(button, "aria-disabled", held ? "true" : null);
    setAttr(button, "title", held ? "Can’t be changed while this rule isn’t running." : null);
  }
  setAttr(p.ctl, "data-state", held ? "held" : state);
  updateEnforcementTag(p.chip.firstChild, stored, "");
  setAttr(p.chip, "class", state === "off" ? "enfchip off" : "enfchip");
  setContent(p.say, JSON.stringify([id, state, notRunningReason(stored), ruleMode(stored)]), () => saying(stored));
  renderTold(p.told, stored, id, editBox, editing);
  renderHow(p.how, stored, id);
  for (const b of p.tabs.children) setAttr(b, "aria-selected", String(b.dataset.i === tabState.tab));
  setAttr(p.paneOne, "hidden", tabState.tab !== "one");
  setAttr(p.paneHow, "hidden", tabState.tab !== "how");
}

const openRule = () => { const id = panelRuleId(); return id === null ? undefined : data.rules.get(id); };

/** Off, Log only or Steer for the open rule: one write, one toast ("Changed from Log only to Steer"). */
function setEnforcement(choice) {
  const stored = openRule();
  if (!stored || !(choice in STATE_NAME) || isHeld(stored)) return;
  const from = stateOf(stored);
  if (from === choice) return;
  const text = modeSetText(STATE_NAME[from], STATE_NAME[choice]), failed = (error, saved) => modeFailedText(STATE_NAME[choice], error, saved);
  const id = stored.rule.id;
  if (choice === "off") return writes.setEnabled([id], false, text, failed);
  if (from === "off") return writes.setEnforcement([id], true, choice, text, failed);
  return writes.setMode([id], choice, text, failed);
}

/** The head's and tabs' clicks. */
export const controlActions = {
  setenf: choice => setEnforcement(choice),
  settab: tab => { showTab(tab); invalidate(); },
  toldall: () => { toggleToldAll(); invalidate(); },
  rulecopy: (_, button) => { const stored = openRule(); if (stored) copyText(ruleFileOf(stored).text, { message: "Rule file copied.", button }); },
};
