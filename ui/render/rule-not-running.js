/**
 * A rule switched on that Rerail runs nowhere (`notRunningReason`): why, in words by cause, in the rule's sheet under
 * its Off | Log only | Steer control, which is held at Off until the rule runs again. Amber with the warning glyph when
 * the person has a choice to make, as Overview's "left out" banner; plain when Rerail sorts it out, so nothing asks for
 * action. Rerail's own reason is folded under "Details". A pack's page names its rules whose options need fixing.
 */
import { h, icon } from "../dom.js";
import { fmt } from "../format.js";
import { isBudgetStopped, notRunningReason } from "../derive.js";
import { titleOf } from "../state.js";
import { STATE_NAME, stateOf } from "./enforcement.js";

/** Rerail's own reason, folded. */
const details = text => h("details.said", null, h("summary", null, "Details"), h("p", null, text));

/** A banner Rerail sorts out by itself: a title, one line, and Rerail's reason when it says more. */
const plain = (title, line, reason) => h("div.welcome.nrbanner", { role: "status" },
  h("div", null, h("b", null, title), h("p", null, ...[line].flat()), reason === null ? null : details(reason)));

/** The banner a rule's sheet shows in place of the control's sentence while it isn't running; null while it runs. */
export function notRunningBanner(stored) {
  const reason = notRunningReason(stored);
  if (reason === null) return null;
  const back = STATE_NAME[stateOf(stored)], code = stored.inactive?.code, said = stored.configError ?? stored.inactive?.reason ?? reason;
  if (stored.configError) return h("div.welcome.warn.nrbanner", { role: "status" }, icon("steered", 22), h("div", null,
    h("b", null, "This rule isn’t running: its options don’t apply."),
    h("p", null, `Once they’re fixed, it’s back to ${back}. Nothing is sent to your coding agent until then.`),
    details(said),
    h("p.acts", null, h("button.btn.sm", { "data-act": "askfix" }, "Fix with coding agent"))));
  if (isBudgetStopped(stored)) return h("div.welcome.warn.nrbanner", { role: "status" }, icon("steered", 22), h("div", null,
    h("b", null, "Turned off by Rerail: over budget."),
    h("p", null, "Nothing is sent to your coding agent until it runs again."),
    details(said),
    h("p.acts", null, h("button.btn.sm.solid", { "data-act": "tryagain", "data-i": stored.rule.id }, "Try again"))));
  if (code === "language-not-supported") return plain("Not running yet: Rerail can’t read this rule’s language.",
    `It’s back to ${back} by itself once a Rerail update can. Nothing to do.`, said);
  if (code === "being-read") return plain("Starting: Rerail is still reading this rule’s file.", `It’s back to ${back} in a moment. Nothing to do.`, null);
  if (code === "reads-left-out-token") return plain("Not running in this version of Rerail.",
    [`It’s back to ${back} with the rule pack’s next version. Once that’s out, run `, h("span.mono", null, "rerail update"), "."], said);
  if (code === "experimental-off") return plain("Not running: conversation rules are off.",
    `They’re in internal testing. It’s back to ${back} if they’re turned on for this Rerail.`, said);
  return plain("This rule isn’t running.", `It’s back to ${back} once it can run.`, said);
}

/** On a pack's page (and Custom rules, and a language's page): the rules switched on whose options need fixing. */
const needsFix = all => all.filter(r => r.enabled && r.configError);
export const packFixKey = all => needsFix(all).map(r => r.rule.id).join(",");
export function packFixBanner(all) {
  const broken = needsFix(all), n = broken.length;
  if (n === 0) return null;
  const link = r => h("span.textlink.inline", { role: "link", tabindex: "0", "data-act": "detail", "data-i": r.rule.id }, titleOf(r));
  const shown = broken.slice(0, 3);
  return h("div.welcome.warn", { role: "status" }, icon("steered", 22), h("div", null,
    h("b", null, n === 1 ? "1 rule here isn’t running: its options need fixing." : `${fmt(n)} rules here aren’t running: their options need fixing.`),
    h("p", null, ...shown.flatMap((r, i) => [i ? ", " : "", link(r)]), n > 3 ? `, and ${fmt(n - 3)} more` : "",
      n === 1 ? ". Open it to fix them with your coding agent." : ". Open each to fix it with your coding agent.")));
}
