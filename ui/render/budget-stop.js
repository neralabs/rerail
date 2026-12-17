/**
 * A proposal, for engineering to decide: `.rerail` rules Rerail turned off because a run of them passed its time or
 * memory limit (inactive code `budget-stop`, decision 0796). Rerail runs the rules that look across many files as one
 * batch over the repo, so a stop turns off every rule of that batch, in every checkout, until the person acts.
 *
 * One amber banner per batch, on Overview and on each of its rules' pages: a title, one line naming the packs (not the
 * rules, so a big batch never fills it), Try again and Fix with coding agent, and a fold with only what helps choose,
 * including turning them all off. How to stop it happening again is the coding agent's job, through the fix prompt.
 *
 * A batch is the rules with the same `inactive.since`: the API does not name the batch yet.
 */
import { h, icon } from "../dom.js";
import { fmt, plural } from "../format.js";
import { isBudgetStopped } from "../derive.js";
import { packOfRule, rulesArray } from "../state.js";

/** The rules turned off with `stored`, itself included: switched on, stopped at the same time. */
export const batchOf = stored => rulesArray().filter(r => r.enabled && isBudgetStopped(r) && r.inactive.since === stored.inactive.since);
/** Whether the run passed its time limit (else its memory). */
export const tooSlow = stored => !/memory/u.test(stored.inactive?.reason ?? "");
/** The time limit the run passed, in minutes, from Rerail's reason ("deadline of 600000 ms"); 10 if it doesn't say. */
export const limitMinutes = stored => {
  const m = /deadline of (\d+) ms/u.exec(stored.inactive?.reason ?? "");
  return m ? Math.max(1, Math.round(Number(m[1]) / 60000)) : 10;
};
/** Why, in a few words, for a tag's or a switch's hover. */
export const budgetCause = stored => (tooSlow(stored) ? "Too slow for this repo." : "It used too much memory.");

/** The packs a batch's rules come from, largest first: [{ id, name, n }]; a rule of no pack counts under Custom rules. */
function batchPacks(batch) {
  const by = new Map();
  for (const r of batch) {
    // A pack's rule whose pack isn't loaded yet keeps its pack, by id.
    const pack = packOfRule(r), id = pack?.id ?? (r.source?.kind === "pack" ? r.source.packId : null), key = id ?? "custom";
    by.set(key, { id, name: pack?.name ?? id ?? "Custom rules", n: (by.get(key)?.n ?? 0) + 1 });
  }
  return [...by.values()].sort((a, b) => b.n - a.n);
}
const link = (act, i, text) => h("span.textlink.inline", { role: "link", tabindex: "0", "data-act": act, "data-i": i }, text);
const packLink = g => (g.id === null ? link("nav", "custom", g.name) : link("viewpack", g.id, g.name));
/** "in Function complexity", "in Function complexity and Python pack", "in 3 rule packs". */
const inPacks = packs => (packs.length > 2 ? [`in ${fmt(packs.length)} rule packs`] : ["in ", ...packs.flatMap((g, i) => [i === 0 ? "" : " and ", packLink(g)])]);

/** The banner on one of the batch's rule pages (`overview` false), or Overview's for the batch (`overview` true). */
export function budgetBanner(stored, { overview = false } = {}) {
  const batch = batchOf(stored), n = batch.length, many = n > 1, packs = batchPacks(batch);
  const slow = tooSlow(stored), mins = limitMinutes(stored), id = stored.rule.id;
  const cause = slow ? "too slow for this repo" : "used too much memory";
  const who = overview ? [`Rerail stopped ${many ? "them" : "it"} `, ...inPacks(packs)]
    : many ? ["Rerail stopped this rule and ", `${fmt(n - 1)} ${plural(n - 1, "other")} `, ...inPacks(packs)] : ["Rerail stopped it"];
  const after = slow ? ` after a check ran past its ${fmt(mins)}-minute limit.` : " after a check used more memory than it allows.";
  return h("div.welcome.warn.nrbanner.budget", { role: "status" }, icon("steered", 22), h("div", null,
    h("b", null, overview ? `${fmt(n)} ${plural(n, "rule")} turned off: ${cause}` : `Turned off: ${cause}`),
    h("p", null, ...who, after, ` Nothing is sent to your coding agent until ${many ? "they run" : "it runs"} again.`),
    h("p.acts", null,
      h("button.btn.sm", { "data-act": "budgetrun", "data-i": id }, "Try again"),
      h("button.btn.sm.ghost", { "data-act": overview ? "budgetfix" : "askfix", "data-i": id }, "Fix with coding agent")),
    h("details.said.more", null, h("summary", null, "More about this"),
      h("p", null, `Try again runs ${many ? `all ${fmt(n)}` : "it"} at the next check, with the same ${slow ? `${fmt(mins)}-minute limit` : "memory limit"}, and ${many ? "they" : "it"} may be turned off again.`),
      h("p", null, "Fix with coding agent explains what happened and helps you stop it happening again: checking fewer folders, or a higher limit."),
      h("p", null, `Don’t need ${many ? "them" : "it"}? `, link("budgetoff", id, many ? `Turn all ${fmt(n)} off` : "Turn it off"),
        `. This message goes away, and ${many ? "they stay" : "it stays"} off until you turn ${many ? "them" : "it"} on.`))));
}

/** Overview: one banner per batch. */
export function budgetOverview(stopped) {
  const firsts = [...new Map(stopped.map(r => [r.inactive.since, r])).values()];
  return h("div", null, ...firsts.map(r => budgetBanner(r, { overview: true })));
}
