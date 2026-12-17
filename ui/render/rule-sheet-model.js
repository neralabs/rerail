/**
 * What the rule sheet says, without the DOM: the "Edit with coding agent" prompts, the "What your coding agent is told" hand-off,
 * dates with the year, which rules the sheet can delete and what deleting one does, and the toasts of a mode change.
 * Pure functions only.
 */
import { failed } from "../format.js";

/** The prompt box's chips: the sheet's own section names; the box title carries the verb. */
export const ASK = [["ask", "Ask"], ["check", "What it looks for"], ["scope", "Where it applies"], ["delivery", "Enforcement"]];
/** Prompts that end mid-sentence: the person finishes them after pasting. */
export const ASK_OPEN = { check: true, scope: true, delivery: true };

const withStop = text => (/[.!?]$/u.test(text) ? text : `${text}.`);

/**
 * The prompt for chip `intent` about rule `rule` (`{ id, title, scope, mode, reason, budget }`, `mode` as the sheet
 * labels it, `reason` why it isn't running or null, `budget` how many others Rerail turned off with it and whether it
 * was too slow, or null). Every prompt names the rule by id, so the coding agent's Rerail skill acts on the right one.
 * "fix" is the not-running banner's Fix with coding agent, which has no chip.
 */
export function askPrompt(rule, intent) {
  const ref = `the rule "${rule.id}" (${rule.title})`;
  if (intent === "fix" && rule.budget) {
    const { others, slow } = rule.budget;
    return `Using Rerail, help me with ${ref}. Rerail turned it off${others > 0 ? `, with ${others} ${others === 1 ? "other" : "others"} checked with it,` : ""} because a check ${slow ? "took too long" : "used too much memory"} on this repo. Explain in two sentences what happened, then help me stop it happening again: narrow the rules to fewer folders, or raise the limit. Rerail says: ${withStop(rule.reason)} Show me any change before saving.`;
  }
  if (intent === "fix") return `Using Rerail, fix ${ref} so it runs again. ${rule.reason === null ? "" : `${withStop(rule.reason)} `}Show me the change before saving.`;
  if (intent === "check") return `Using Rerail, update ${ref}. Show me the change before saving. I want it to look for: `;
  if (intent === "scope") return `Using Rerail, update ${ref}. Currently it applies to: ${withStop(rule.scope)} Show me the change before saving. I want it to apply to: `;
  if (intent === "delivery") return `Using Rerail, update ${ref}. Currently, on a violation: ${rule.mode}. Show me the change before saving. Instead I want it to: `;
  return `Using Rerail, explain ${ref}: what it looks for, where it applies, and its most recent violations.`;
}

/** The hand-off for "What your coding agent is told": the coding agent rewrites the rule's message; the page writes nothing. */
export const agentSeesPrompt = (id, text) =>
  `Using Rerail, update the rule "${id}": change the message the coding agent sees on a violation to: ${text.trim()}`;

/** Why a rule's message on Log only goes nowhere: under the message, and under its draft. */
export const LOG_NOTE = "Not sent while this rule is on Log only.";

const COPY_NOTE = "Added to Custom rules as your edited copy. This one turns off.";

/** What saving a new message does: an edit that is a copy (`copy`, a pack's rule) says so, and on Log nothing reaches the agent.
 * Empty while `copy` is `null` (pack definition pending), so the editor stays available without guessing whether saving makes a copy. */
export const agentSeesHint = ({ copy, log }) => (copy === null ? "" : [
  ...(copy ? [COPY_NOTE] : []),
  log ? LOG_NOTE : "Reaches open sessions once your agent saves it.",
].join(" "));

/** What saving a change from the prompt box does: as `agentSeesHint`, for a change to more than the message. */
export const askHint = ({ copy }) => (copy === null ? "" : [...(copy ? [COPY_NOTE] : []), "Applies in open sessions once your agent saves it."].join(" "));

const DAY_FORMAT = new Intl.DateTimeFormat("en-US", { day: "numeric", month: "short", year: "numeric" });

/** An absolute day with its year ("Sep 3, 2026"); "–" when the daemon has none. */
export const fmtDay = t => (t === null || t === undefined ? "–" : DAY_FORMAT.format(new Date(t)));

/** The attachments that add rule `stored` to this repository on its own, as a library rule, one per folder. */
export const libraryAttachments = stored => stored.folderStates
  .filter(state => state.source?.kind === "library_rule")
  .map(state => ({ sourceKind: "library_rule", sourceId: state.source.id, folder: state.folder }));

/** Only a rule created by you, added here on its own, has Delete; a pack's rules are switched, the pack removed. */
export const canDelete = stored => stored.origin === "user" && libraryAttachments(stored).length > 0;

/**
 * Only an enabled rule kept on this computer that is not an edited copy of a By Rerail rule can be moved into
 * `.rerail/rules/`, and only when the dashboard is scoped to a checkout so the sheet reads `.rerail/rules/`.
 * Edited copies stay on this computer until `.rerail` holds rule settings.
 */
export const canMoveToRepo = (stored, hasCheckout = true) =>
  Boolean(hasCheckout) && canDelete(stored) && !stored.copiedFromRuleId && Boolean(stored.enabled);

/** A repo rule in `.rerail/rules/` that still has a local fallback copy on this computer can have that local copy removed when scoped to a checkout. */
export const canRemoveLocalCopy = (stored, hasCheckout = true) =>
  Boolean(hasCheckout) && stored.origin === "pack" && stored.hasLocalFallback === true;

/** Quiet explanation shown in Source for an edited copy of a By Rerail rule, which stays on this computer. */
export const editedCopyNote = copiedFromRuleId =>
  `Edited copy of ${copiedFromRuleId}. Stays on this computer until .rerail holds rule settings.`;

/** Strip `refs/heads/` or `refs/remotes/` from a Git ref name for plain display. */
function shortBranchRef(ref) {
  if (typeof ref !== "string" || ref.trim() === "") return null;
  return ref.replace(/^refs\/(?:heads|remotes)\//u, "");
}

/** The last folder segment of a checkout path, handling POSIX and Windows separators; null when absent or root-only. */
function checkoutFolderName(checkoutPath) {
  if (typeof checkoutPath !== "string") return null;
  const trimmed = checkoutPath.replace(/[\\/]+$/u, "");
  if (trimmed === "") return null;
  const name = trimmed.split(/[\\/]/u).pop();
  if (!name || /^[a-z]:$/iu.test(name)) return null;
  return name;
}

/** Checkout target label combining checkout folder name and optional branch, e.g. `storefront (main)` or `storefront`. */
export function checkoutTargetLabel(checkoutPath, branch) {
  const name = checkoutFolderName(checkoutPath);
  if (name === null) return "";
  const cleanBranch = shortBranchRef(branch);
  return cleanBranch !== null ? `${name} (${cleanBranch})` : name;
}

/** Explanation shown above the "Move to repo" button, naming the target checkout and branch when known. */
export function movePromptNote(checkoutPath, branch) {
  const target = checkoutTargetLabel(checkoutPath, branch);
  return target !== ""
    ? `Move this rule into .rerail/rules in ${target} to share it with your team through Git.`
    : "Move this rule into .rerail/rules to share it with your team through Git.";
}

/** The toast once a library rule is written into `.rerail/rules/` (or confirmed already there). */
export function moveToRepoText(result) {
  const path = result?.relativePath || ".rerail/rules/";
  const target = checkoutTargetLabel(result?.checkoutPath, result?.branch);
  const where = target !== "" ? `${path} in ${target}` : path;
  if (result?.alreadyInRepo) return `Already in ${where}.`;
  const base = `Moved to ${where} — commit it to share with your team.`;
  const warning = Array.isArray(result?.warnings) && result.warnings.length > 0 ? result.warnings[0] : null;
  return warning ? `${base} ${warning}` : base;
}

/** Summary toast after moving multiple rules kept on this computer into `.rerail/rules/`. */
export function moveAllToRepoText({ moved = 0, alreadyInRepo = 0, failed = 0, checkoutPath = null, branch = null } = {}) {
  const target = checkoutTargetLabel(checkoutPath, branch);
  const where = target !== "" ? `.rerail/rules/ in ${target}` : ".rerail/rules/";
  const countRules = n => (n === 1 ? "1 rule" : `${n} rules`);
  if (moved > 0 && failed === 0) {
    const extra = alreadyInRepo > 0 ? ` (${alreadyInRepo} already in repo)` : "";
    const pronoun = moved === 1 ? "it" : "them";
    return `Moved ${countRules(moved)} to ${where}${extra} — commit ${pronoun} to share with your team.`;
  }
  if (moved > 0 && failed > 0) {
    return `Moved ${countRules(moved)} to ${where}; ${failed} couldn’t be moved. Commit the moved ${moved === 1 ? "rule" : "rules"} and check the rest.`;
  }
  if (alreadyInRepo > 0 && failed === 0) {
    return alreadyInRepo === 1
      ? `1 rule is already in ${where}.`
      : `All ${alreadyInRepo} rules are already in ${where}.`;
  }
  if (alreadyInRepo > 0 && failed > 0) {
    return `${countRules(alreadyInRepo)} already in ${where}; ${failed} couldn’t be moved.`;
  }
  if (failed > 0) {
    return failed === 1
      ? "Couldn’t move the rule to repo. Try again."
      : `Couldn’t move any of the ${failed} rules to repo. Try again.`;
  }
  return "No rules to move.";
}

/** Plain-English failure toast for a rule migration or local-copy cleanup action. */
function migrationActionFailed(what, error) {
  if (error?.name === "NotOnDisk") return failed(what, error);
  switch (error?.name) {
    case "Unreachable": return `${what}. Can’t reach Rerail; check that it’s running.`;
    case "WriteTimeout": return `${what}. Rerail didn’t respond. Try again.`;
    case "DatabaseBusy":
    case "AccessRequired": return failed(what, error);
    default: break;
  }
  if (typeof error?.apiMessage === "string" && error.apiMessage.trim() !== "") return failed(what, error.apiMessage);
  return `${what}. Try again.`;
}

/** The toast when moving a rule into `.rerail/rules/` fails. */
export const moveToRepoFailedText = error => migrationActionFailed("Couldn’t move to repo", error);

/** The toast after attempting to remove a migrated rule's local fallback copy. */
export function cleanLocalCopyText(result) {
  if (result?.cleaned) {
    return result.detachedOnly
      ? "Removed local copy from this repo. Still kept for other repos."
      : "Removed local copy. This repo now uses the file in .rerail/rules.";
  }
  if (result?.waitingForMerge) {
    const branch = shortBranchRef(result.waitingForMerge.defaultBranch);
    if (result.waitingForMerge.diverged) {
      const target = branch ?? "the default branch";
      return `The file on ${target} differs from your local copy. Review the difference, or choose Remove anyway.`;
    }
    return branch !== null
      ? `Not on ${branch} yet. Merge .rerail/rules/ first, or choose Remove anyway.`
      : "No default branch found to confirm merge. Commit .rerail/rules/ first, or choose Remove anyway.";
  }
  return "No local copy to remove.";
}

/** The note in the Source section while waiting for confirmation to force-remove an unmerged or diverged local copy. */
export function cleanWaitNote(wait) {
  const branch = shortBranchRef(wait?.defaultBranch);
  if (wait?.diverged) {
    const target = branch ?? "the default branch";
    return `The file on ${target} differs from your local copy. Review the difference, or remove your local copy anyway.`;
  }
  return branch !== null
    ? `Not on ${branch} yet. Commit, merge, and run git fetch first, or remove your local copy now.`
    : "No default branch found to confirm merge. Keep the local copy until teammates have .rerail/rules/, or remove it now.";
}

/** The toast when removing a migrated rule's local fallback copy fails. */
export const cleanLocalCopyFailedText = error => migrationActionFailed("Couldn’t remove local copy", error);

/** What deleting a rule from this repository does, before the second click: `{ repo, pastViolations, on }`. */
export function deleteConsequences({ repo, pastViolations, on }) {
  return [
    `Rerail stops checking this rule in ${repo}.`,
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

/** The toast once a rule's mode changed from `from` to `to` (Steer or Log): one line, without the rule's title. */
export const modeSetText = (from, to) => `Changed from ${from} to ${to}`;

/**
 * The toast when a change to `to` (its name: Off, Log only or Steer) did not save, given the `error` that stopped it and how many
 * of its writes (one per folder the rule is added at) `saved` before it: one line, in plain words rather than the
 * request and its answer. Each begins "Couldn’t", so the toast stays until dismissed.
 */
export function modeFailedText(to, error, saved) {
  const what = `Couldn’t change to ${to}`;
  // The daemon made the change but could not confirm it on the disk (`madeButUnconfirmed`): `failed` gives its words.
  if (error?.name === "NotOnDisk") return failed(what, error);
  if (saved > 0) return `Couldn’t change every folder to ${to}. Try again.`;
  switch (error?.name) {
    case "Unreachable": return `${what}. Can’t reach Rerail; check that it’s running.`;
    case "WriteTimeout": return `${what}. Rerail didn’t respond. Try again.`;
    // The daemon's or the page's own words, which say why and what to do.
    case "DatabaseBusy":
    case "AccessRequired": return failed(what, error);
    default: return `${what}. Try again.`;
  }
}
