/**
 * What the rule sheet says, without the DOM: the "Edit with coding agent" prompts, the "What the agent sees" hand-off,
 * dates with the year, which rules the sheet can delete and what deleting one does, and the toasts of a mode change.
 * Pure functions only.
 */
import { madeButUnconfirmed } from "../api.js";
import { failed } from "../format.js";

/** The prompt box's chips: the sheet's own section names; the box title carries the verb. */
export const ASK = [["ask", "Ask"], ["check", "What it looks for"], ["scope", "Where it applies"], ["delivery", "On a violation"]];
/** Prompts that end mid-sentence: the person finishes them after pasting. */
export const ASK_OPEN = { check: true, scope: true, delivery: true };

const withStop = text => (/[.!?]$/u.test(text) ? text : `${text}.`);

/**
 * The prompt for chip `intent` about rule `rule` (`{ id, title, scope, mode }`, `mode` as the sheet labels it).
 * Every prompt names the rule by id, so the coding agent's Rerail skill acts on the right one.
 */
export function askPrompt(rule, intent) {
  const ref = `the rule "${rule.id}" (${rule.title})`;
  if (intent === "check") return `Using Rerail, update ${ref}. Show me the change before saving. I want it to look for: `;
  if (intent === "scope") return `Using Rerail, update ${ref}. Currently it applies to: ${withStop(rule.scope)} Show me the change before saving. I want it to apply to: `;
  if (intent === "delivery") return `Using Rerail, update ${ref}. Currently, on a violation: ${rule.mode}. Show me the change before saving. Instead I want it to: `;
  return `Using Rerail, explain ${ref}: what it looks for, where it applies, and its most recent violations.`;
}

/** The hand-off for "What the agent sees": the coding agent rewrites the rule's message; the page writes nothing. */
export const agentSeesPrompt = (id, text) =>
  `Using Rerail, update the rule "${id}": change the message the coding agent sees on a violation to: ${text.trim()}`;

/** Why a rule on Log's message goes nowhere: under the message, and under its draft. */
export const LOG_NOTE = "Not sent while this rule is on Log.";

const COPY_NOTE = "Added to Custom rules as your edited copy. This one turns off.";

/** What saving a new message does: an edit that is a copy (`copy`, a pack's rule) says so, and on Log nothing reaches the agent. */
export const agentSeesHint = ({ copy, log }) => [
  ...(copy ? [COPY_NOTE] : []),
  log ? LOG_NOTE : "Reaches open sessions once your agent saves it.",
].join(" ");

/** What saving a change from the prompt box does: as `agentSeesHint`, for a change to more than the message. */
export const askHint = ({ copy }) => [...(copy ? [COPY_NOTE] : []), "Applies in open sessions once your agent saves it."].join(" ");

const DAY_FORMAT = new Intl.DateTimeFormat("en-US", { day: "numeric", month: "short", year: "numeric" });

/** An absolute day with its year ("Sep 3, 2026"); "–" when the daemon has none. */
export const fmtDay = t => (t === null || t === undefined ? "–" : DAY_FORMAT.format(new Date(t)));

/** The attachments that add rule `stored` to this repository on its own, as a library rule, one per folder. */
export const libraryAttachments = stored => stored.folderStates
  .filter(state => state.source?.kind === "library_rule")
  .map(state => ({ sourceKind: "library_rule", sourceId: state.source.id, folder: state.folder }));

/** Only a rule created by you, added here on its own, has Delete; a pack's rules are switched, the pack removed. */
export const canDelete = stored => stored.origin === "user" && libraryAttachments(stored).length > 0;

/** What deleting a rule from this repository does, before the second click: `{ repo, pastViolations, on }`. */
export function deleteConsequences({ repo, pastViolations, on }) {
  return [
    `Rerail stops logging and steering it in ${repo}.`,
    ...(pastViolations > 0 ? [`Its ${pastViolations} past ${pastViolations === 1 ? "violation stays" : "violations stay"} in History.`] : []),
    "It stays in your library.",
    ...(on ? ["To pause it instead, turn it off."] : []),
  ];
}

/** A violation's path as the sheet shows it: the file, and the folder it is in ("" at the root). */
export function splitPath(path) {
  if (!path) return { file: "", dir: "" };
  const i = path.lastIndexOf("/");
  return i === -1 ? { file: path, dir: "" } : { file: path.slice(i + 1), dir: path.slice(0, i) };
}

/** The toast once a rule's mode changed from `from` to `to` (the chips' labels): one line, without the rule's title. */
export const modeSetText = (from, to) => `Changed from ${from} to ${to}`;

/**
 * The toast when a change to mode `to` (its chip's label) did not save, given the `error` that stopped it and how many
 * of its writes (one per folder the rule is added at) `saved` before it: one line, in plain words rather than the
 * request and its answer. Each begins "Couldn’t", so the toast stays until dismissed.
 */
export function modeFailedText(to, error, saved) {
  const what = `Couldn’t change to ${to}`;
  // The daemon made the change but could not confirm it on the disk: its own words say so.
  if (madeButUnconfirmed(error)) return failed(what, error);
  if (saved > 0) return `Couldn’t change every folder to ${to}. Try again.`;
  switch (error?.name) {
    // What fetch throws when nothing answers at the daemon's address.
    case "TypeError": return `${what}. Can’t reach Rerail; check that it’s running.`;
    case "WriteTimeout": return `${what}. Rerail didn’t respond. Try again.`;
    // The daemon's or the page's own words, which say why and what to do.
    case "DatabaseBusy":
    case "AccessRequired": return failed(what, error);
    default: return `${what}. Try again.`;
  }
}
