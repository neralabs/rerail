/**
 * A rule's enforcement: what Rerail does with it on a violation, as it runs now. A tag in the Enforcement column of a
 * rule table (a pack's page, Custom rules, Overview) and on the "On a violation" line of the rule's sheet, where
 * the Steer · Log only choice under it changes the mode. The tag takes the mode's own outcome colours and icon, as
 * History shows them.
 */
import { h, icon, setAttr } from "../dom.js";
import { isBudgetStopped, notRunningReason, ruleMode } from "../derive.js";

/** Where a table's tag is changed, in its hover. */
export const MODE_CHANGE_HINT = "Open the rule to change it.";

/** The modes the sheet offers, by the setting each writes: Block is not offered until it ships. */
export const MODE_CHOICES = [["steer", "Steer"], ["log", "Log only"]];

/** The choice pressed for `stored`: Block, which steers for now, shows as Steer. */
export const shownMode = stored => (ruleMode(stored) === "log" ? "log" : "steer");

/**
 * What a rule does as it runs: a rule switched on that runs nowhere (`notRunningReason`) does nothing, and its hover
 * says why, "Turned off by Rerail" where Rerail turned it off for its budget (decision 0796); otherwise
 * {@link modeEnforcementOf}.
 */
export function enforcementOf(stored) {
  const notRunning = notRunningReason(stored);
  if (notRunning !== null) return { kind: "none", glyph: null, label: isBudgetStopped(stored) ? "Turned off by Rerail" : "Not running", tip: notRunning };
  return modeEnforcementOf(stored);
}

/** What a rule does once it runs, by its mode: Block steers until blocking ships. */
export function modeEnforcementOf(stored) {
  if (ruleMode(stored) === "log") {
    return { kind: "log", glyph: "logged", label: "Log only", tip: "Log only: Rerail records its violations; your coding agent isn’t told." };
  }
  return { kind: "steer", glyph: "steered", label: "Steer",
    tip: ruleMode(stored) === "block" ? "Set to Block, which steers for now." : "Steer: Rerail tells your coding agent as it works." };
}

/** An empty tag, filled by `updateEnforcementTag`. */
export const enforcementTag = () => h("span.enftag");

/** Bring a tag up to date with its rule; `hint` ends its hover where the rule's mode can be changed from elsewhere. */
export function updateEnforcementTag(el, stored, hint = MODE_CHANGE_HINT) {
  const e = enforcementOf(stored), key = `${e.kind}\0${e.tip}`;
  // A rule that does not run is not fixed by changing its mode: its hover says why alone.
  setAttr(el, "title", e.kind === "none" || hint === "" ? e.tip : `${e.tip} ${hint}`);
  if (el.dataset.key === key) return;
  el.dataset.key = key;
  setAttr(el, "class", `enftag ${e.kind}`);
  el.replaceChildren(...e.glyph === null ? [] : [icon(e.glyph, 12)], e.label);
}

/** The sheet's Steer · Log only choice, each a `setmode` button; `updateModeChoice` marks the one the rule is set to. */
export const modeChoice = () => h("div.modechoice", { role: "group", "aria-label": "Mode" },
  MODE_CHOICES.map(([mode, label]) => h("button.chip", { "data-act": "setmode", "data-i": mode, "aria-pressed": "false" }, label)));

/** Mark the choice `stored` shows (`shownMode`). */
export function updateModeChoice(el, stored) {
  const set = shownMode(stored);
  for (const button of el.children) setAttr(button, "aria-pressed", String(button.dataset.i === set));
}

/** The column labels over a rule table: Rule · Enforcement · Violations · On/off. */
export const ruleTableHead = () => h("div.colhead.enfcols", { "aria-hidden": "true" },
  h("span", null, "Rule"), h("span", null, "Enforcement"), h("span", null, "Violations"), h("span", null, "On/off"));
