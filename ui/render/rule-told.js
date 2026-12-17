/**
 * "What your coding agent is told", first on a rule's Overview tab: the words a steer of this rule carries, once, as
 * the coding agent reads them, Rerail's own lines quieter than the rule's message. The newest violation's own words
 * when there is one; else the rule's message, its {placeholders} marked as the parts Rerail fills in. Off, Log only or
 * not running: the same card, dimmed, under "would be told". A rule that can say more than one thing lists the others
 * on request.
 *
 * A `.rerail` rule's messages come from its `.violation` lines (`rule.messages`: code, name, message) once the rules
 * API sends them; until then, such a rule shows its newest violation, or says it can't show its text yet.
 */
import { h, setContent } from "../dom.js";
import { whenLabel } from "../format.js";
import { notRunningReason } from "../derive.js";
import { ruleFindings } from "../state.js";
import { stateOf } from "./enforcement.js";

/** The words the rule can say: a `.rerail` rule's `.violation` lines, a conversation rule's message, a JSON rule's clauses. */
export function messagesOf(stored) {
  const rule = stored.rule;
  if (stored.kind === "rerail") return (rule.messages ?? []).map(m => ({ code: m.code ?? m.name, real: m.code != null, text: m.message }));
  if (stored.kind === "conversation") return [{ code: rule.id, real: false, text: rule.action?.content ?? "" }];
  return (rule.clauses ?? []).map(c => ({ code: c.id, real: false, text: c.violation?.message ?? "" })).filter(m => m.text !== "");
}

/** A message that is nothing but placeholders ("{msg}"): Rerail writes all of it from what it finds. */
const allFilled = text => text.replace(/\{\w+\}/g, "").trim() === "";
/** A message with its {placeholders} as marked words. */
const withSlots = text => text.split(/(\{\w+\})/g).filter(Boolean).map(part => (/^\{\w+\}$/.test(part) ? h("span.slot", null, part.slice(1, -1)) : part));
const fileName = path => String(path ?? "").split("/").pop();

/** Whether the list of the rule's other messages is open, for rule `ruleId`; a different rule starts closed. */
const toldState = { ruleId: null, all: false };
export const toggleToldAll = () => { toldState.all = !toldState.all; };

/**
 * The steer as the coding agent reads it (src/engine/code-rule/rerail-steer.ts): Rerail's lead, where, the rule's
 * message and id, and the closing line; dimmed (`quiet`) when nothing is sent.
 */
function steerCard(id, where, message, quiet) {
  return h(quiet ? "div.steercard.quiet" : "div.steercard", null,
    h("p.sc-lead", null, "Rerail found 1 problem in your last edit:"),
    where === null ? null : h("p.sc-where.mono", null, where),
    h("p.sc-msg", null, message, " ", h("span.sc-id.mono", null, `[${id}]`)),
    h("p.sc-close", null, "Fix it, or tell the user in one line why you won’t and run ", h("span.mono", null, `rerail feedback ${id} '<that line>'`), "."));
}

/** Bring the section up to date; `editBox` is the sheet's own Edit hand-off, open while `editing`. */
export function renderTold(el, stored, id, editBox, editing) {
  if (toldState.ruleId !== id) Object.assign(toldState, { ruleId: id, all: false });
  const latest = ruleFindings(id)[0] ?? null, messages = messagesOf(stored);
  const sent = stateOf(stored) === "steer" && notRunningReason(stored) === null;
  const first = stored.rule.examples?.first ?? null;
  const shownText = latest?.message ?? messages[0]?.text ?? "";
  // Keyed on the edit state, not the text, so a poll never rebuilds the draft while it is being written.
  const key = editing ? `edit|${id}` : JSON.stringify([id, latest?.id ?? null, latest?.message ?? null, sent, toldState.all, messages.map(m => m.text)]);
  setContent(el, key, () => {
    const head = h("div.h3row", null, h("h3", null, sent ? "What your coding agent is told" : "What your coding agent would be told"),
      editing || shownText === "" ? null : h("button.btn.sm.ghost.link", { "data-act": "promptedit" }, "Edit"));
    if (editing) return [head, editBox(shownText)];
    if (latest === null && messages.length === 0) return [head, h("p.muted", null, "Rerail can’t show this rule’s text here yet. It shows once the rule finds something.")];
    if (latest === null && messages.every(m => allFilled(m.text))) {
      return [head, h("p.muted", null, "This rule writes its whole message from the code it finds, so there’s nothing to show until it finds something.")];
    }
    const slots = latest === null && /\{\w+\}/.test(messages[0].text);
    const caption = latest !== null
      ? h("p.toldcap", null, "From the violation in ", h("span.mono", null, fileName(latest.path) || "a file"), `, ${whenLabel(latest.at)}.`)
      : h("p.toldcap", null, first !== null ? "Example, at a place the rule’s tests catch." : "Example.",
        slots ? [" Rerail fills in the ", h("span.slot", null, "marked"), " parts from the code it finds."] : null);
    const where = latest !== null ? (latest.path ? `${latest.path}:${latest.span?.startLine ?? 1}:${latest.span?.startColumn ?? 1}` : null)
      : first !== null ? `${first.path}:${first.line}` : null;
    const card = steerCard(id, where, latest !== null ? latest.message : withSlots(messages[0].text), !sent);
    const others = messages.filter(m => m.text !== (latest === null ? messages[0].text : latest.message));
    const more = messages.length > 1 ? [
      h("button.textlink.toldmore", { "data-act": "toldall", "aria-expanded": String(toldState.all) },
        toldState.all ? "Hide the others" : `This rule can say ${messages.length} different things. Show the other ${others.length}`),
      toldState.all ? h("ul.toldlist", null, others.map(m => h("li", null, withSlots(m.text)))) : null,
    ] : [];
    return [head, caption, card, more];
  });
}
