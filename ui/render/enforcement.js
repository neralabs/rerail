/**
 * A rule's enforcement: Off, Log only or Steer, and why a rule switched on does nothing. A tag in the Enforcement
 * column of a rule table (a pack's page, Custom rules, Overview) and under the title of the rule's sheet, where the
 * Off | Log only | Steer control changes it (`rule-control.js`). Steer and Log only take their outcome colours, with
 * their own icons (a path the coding agent is kept on, a notebook); an Off rule keeps its mode's tag, faded, so the
 * row says what it does once turned on.
 *
 * A rule switched on that Rerail runs nowhere (`notRunningReason`) reads off: its tag says why, by cause, and its
 * switch reads off and can't be turned until it runs again (`heldSwitch`, `heldToggle`).
 */
import { h, icon, setAttr } from "../dom.js";
import { isBudgetStopped, isLog, isRunning, notRunningReason, ruleMode } from "../derive.js";
import { budgetCause } from "./budget-stop.js";

/** Where a table's tag is changed, in its hover. */
export const MODE_CHANGE_HINT = "Open the rule to change it.";

/** The enforcement tags' icons: Steer a path, Log only a notebook. The warning banners keep the "steered" glyph. */
const TAG_GLYPH = { steered: "path", logged: "notebook" };
export const tagGlyph = glyph => TAG_GLYPH[glyph] ?? glyph;

/** The three states a rule's sheet offers, by name. */
export const STATE_NAME = { off: "Off", log: "Log only", steer: "Steer" };

/** Where the rule stands: off, or the mode it runs in (Block shows as Steer, which it does for now). */
export const stateOf = stored => (!stored.enabled ? "off" : ruleMode(stored) === "log" ? "log" : "steer");

const withStop = text => (/[.!?]$/u.test(text) ? text : `${text}.`);

/** The chip of a rule switched on that runs nowhere, by cause. Only options that don't apply are the person's to fix: red. */
function notRunningOf(stored, reason) {
  if (stored.configError) return { kind: "stopped", glyph: null, label: "Not running", tip: `Not running. ${withStop(reason)} Open the rule to fix it.` };
  if (isBudgetStopped(stored)) return { kind: "stopped", glyph: null, label: "Turned off by Rerail", tip: `${budgetCause(stored)} Open the rule to try again or turn it off.` };
  const code = stored.inactive?.code;
  const label = code === "language-not-supported" ? "Not supported yet" : code === "being-read" ? "Starting"
    : code === "reads-left-out-token" ? "Needs pack update" : code === "experimental-off" ? "Internal testing" : "Not running";
  return { kind: "none", glyph: null, label, tip: reason };
}

/**
 * What a rule does as it runs: an Off rule keeps its mode's tag, its hover saying it is off; a rule switched on that
 * runs nowhere says why; otherwise {@link modeEnforcementOf}.
 */
export function enforcementOf(stored) {
  if (!stored.enabled) {
    const mode = modeEnforcementOf(stored);
    return { ...mode, tip: `Off: Rerail doesn’t check this rule. Turn it on with its switch, or open the rule to choose Log only or Steer. Set to ${mode.label} for when it’s on.` };
  }
  const reason = notRunningReason(stored);
  return reason === null ? modeEnforcementOf(stored) : notRunningOf(stored, reason);
}

/** What a rule does once it runs, by its mode: Block steers until blocking ships. */
export function modeEnforcementOf(stored) {
  if (ruleMode(stored) === "log") {
    return { kind: "log", glyph: "logged", label: "Log only", tip: "Log only: Rerail sees its violations; your coding agent isn’t told." };
  }
  return { kind: "steer", glyph: "steered", label: "Steer",
    tip: ruleMode(stored) === "block" ? "Set to Block, which steers for now." : "Steer: Rerail tells your coding agent as it works." };
}

/** An empty tag, filled by `updateEnforcementTag`. */
export const enforcementTag = () => h("span.enftag");

/** Bring a tag up to date with its rule; `hint` ends its hover where the rule's mode can be changed from elsewhere. */
export function updateEnforcementTag(el, stored, hint = MODE_CHANGE_HINT) {
  const e = enforcementOf(stored), key = `${e.kind}\0${e.label}\0${e.tip}`;
  // A rule that does not run is not fixed by changing its mode: its hover says why alone.
  setAttr(el, "title", e.kind === "none" || e.kind === "stopped" || hint === "" ? e.tip : `${e.tip} ${hint}`);
  if (el.dataset.key === key) return;
  el.dataset.key = key;
  setAttr(el, "class", `enftag ${e.kind}`);
  el.replaceChildren(...e.glyph === null ? [] : [icon(tagGlyph(e.glyph), 12)], e.label);
}

/** The column labels over a rule table: Rule · Enforcement · Violations · On/off. */
export const ruleTableHead = () => h("div.colhead.enfcols", { "aria-hidden": "true" },
  h("span", null, "Rule"), h("span", null, "Enforcement"), h("span", null, "Violations"), h("span", null, "On/off"));

/* ---------- a rule switched on that runs nowhere: its switch reads off and can't be turned ---------- */

/** Switched on, set to a mode, but Rerail can't run it: it is held at off until it runs, then back by itself. */
export const isHeld = stored => stored.enabled && !isRunning(stored);
const setModeName = stored => (isLog(stored) ? "Log only" : "Steer");

/** A rule's switch in a table: held off, greyed, with why in its hover. */
export function heldSwitch(sw, stored, title) {
  const held = isHeld(stored);
  if (held) setAttr(sw, "aria-checked", "false");
  setAttr(sw, "aria-disabled", held ? "true" : null);
  if (!held) return;
  setAttr(sw, "title", isBudgetStopped(stored)
    ? `Turned off by Rerail. ${budgetCause(stored)} Open the rule to try again or turn it off.`
    : stored.configError
      ? `Off until its options are fixed. Open the rule to fix them; it then runs as ${setModeName(stored)} again.`
      : `Off until Rerail can run it. It turns back on by itself, as ${setModeName(stored)}.`);
  setAttr(sw, "aria-label", `${title} is off until it can run`);
}

/** A click on a held switch: what to say instead of turning it. Null for any other rule. */
export function heldToggle(stored, title) {
  if (!isHeld(stored)) return null;
  if (isBudgetStopped(stored)) return `Rerail turned ${title} off: ${budgetCause(stored).toLowerCase().replace(/\.$/u, "")}. Open it to try again or turn it off.`;
  return stored.configError
    ? `${title} can’t run until its options are fixed. Open it to fix them.`
    : `${title} turns back on by itself, as ${setModeName(stored)}, once Rerail can run it.`;
}
