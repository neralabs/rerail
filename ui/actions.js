/**
 * Actions any region of the page may carry (`data-act`): the ones that open the sheet, move to another view or
 * repository, or act on something more than one view shows (a rule's switch, a pack's Add and Remove, the time
 * range). A click looks up its region's own actions first (the current view's, the sheet's or the frame's), then
 * these. Each is `(id, element) => void`, `id` being the element's `data-i`.
 */
import { send } from "./api.js";
import { data, ui, titleOf, packOfRule, packById, rulesArray, reviewing } from "./state.js";
import { refreshNow } from "./poll.js";
import { failed } from "./format.js";
import { packName } from "./attachments.js";
import { addedRulesText } from "./pack-model.js";
import { parseRoute } from "./routes.js";
import { closePanel, copyText, go, invalidate, openPack, openRule, showRepository, toast, writes } from "./shell.js";
import { restoreRule } from "./rule-remove.js";
import { heldToggle } from "./render/enforcement.js";
import { batchOf } from "./render/budget-stop.js";
import { isBudgetStopped } from "./derive.js";

function toggleRule(id) {
  const stored = data.rules.get(id);
  if (!stored) return;
  // A rule switched on that runs nowhere is held at off: its switch says why instead of turning.
  const held = heldToggle(stored, titleOf(stored));
  if (held !== null) { toast(held); return; }
  const enabled = !stored.enabled, title = titleOf(stored), state = enabled ? "on" : "off";
  writes.setEnabled([id], enabled, enabled ? `${title} is on from the coding agent’s next turn.` : `${title} is off.`,
    `Couldn’t turn ${title} ${state}`);
}

/** After a switch in the review. */
const keptMessage = (id, keep) => `${packName(id)} ${keep ? "kept" : "left out"}.`;

/**
 * After a pack is removed: its rules that stay are the ones added to the repository on their own. No view lists them
 * yet (`ruleSections()` keeps them in a section nothing draws), so the toast names no place to find them.
 */
function removedMessage(id) {
  const kept = rulesArray().filter(r => packOfRule(r)?.id === id).length;
  return kept === 0 ? `${packName(id)} removed. Its rules no longer run here.`
    : `${packName(id)} removed. ${kept} of its ${kept === 1 ? "rules stays" : "rules stay"}, added on their own.`;
}

/** Keep or switch off pack `id` during the review of a repository not set up yet. */
export const keepPack = (id, keep) => writes.keepPack(id, keep, keptMessage(id, keep), `Couldn’t turn ${packName(id)} ${keep ? "on" : "off"}`);

/**
 * Runs again the rules Rerail turned off with rule `id` because a run of them passed its budget (its batch,
 * `budget-stop.js`), at their next check: one request for every stopped rule of the repository when the batch is all
 * of them, else one per rule.
 */
async function tryAgain(id) {
  const stored = data.rules.get(id), key = data.repository?.repositoryKey;
  if (!stored || key === undefined) return;
  const batch = batchOf(stored), n = batch.length;
  const all = rulesArray().filter(r => r.enabled && isBudgetStopped(r)).length === n;
  const what = n > 1 ? `${n} rules` : titleOf(stored);
  try {
    if (all) await send("POST", "/api/repository/rules/try-again", { repository: key });
    else await Promise.all(batch.map(r => send("POST", "/api/repository/rules/try-again", { repository: key, ruleId: r.rule.id })));
    toast(`${what} ${n > 1 ? "run" : "runs"} again at the next check.`);
  } catch (error) {
    toast(failed(`Couldn’t run ${n > 1 ? "them" : what} again`, error));
  }
  await refreshNow();
}

/** Turn off every rule of rule `id`'s batch: the banner goes, and they stay off until turned on. */
function turnBatchOff(id) {
  const stored = data.rules.get(id);
  if (!stored) return;
  const batch = batchOf(stored), n = batch.length;
  return writes.setEnabled(batch.map(r => r.rule.id), false, n > 1 ? `Turned ${n} rules off. Turn them on again from their rows.` : `${titleOf(stored)} is off.`,
    `Couldn’t turn ${n > 1 ? "them" : titleOf(stored)} off`);
}

/** Start or stop every checkout of a repository (people only; it clears each checkout's own value). */
async function setRepository(key, verb) {
  // Settings lists every repository, so the one acted on is named from that list, not from the repository shown.
  const name = data.repositories.find(r => r.repositoryKey === key)?.name ?? (data.repository?.repositoryKey === key ? data.repository.name : "this repo");
  try {
    const { body: { repository } } = await send("POST", `/api/repository/${verb}`, { repository: key, scope: "repository" });
    toast(verb === "stop" ? `Rerail stopped in every checkout of ${repository.name}. Your rules and history are kept.`
      : repository.setUp ? `Rerail started in every checkout of ${repository.name}.`
        : `Rerail started in every checkout of ${repository.name}. Add rule packs to run rules here.`);
  } catch (error) {
    toast(failed(`Couldn’t ${verb} Rerail in ${name}`, error));
  }
  await refreshNow();
}

export const commonActions = {
  /** `data-i` is a view's hash (`routes.js`): "overview", "pack/<id>", "packs", "create", "history"… */
  nav: hash => { const route = parseRoute(hash); if (route.view !== null) go(route); },
  detail: id => openRule(id),
  viewpack: id => openPack(id),
  close: () => closePanel(),
  toggle: id => toggleRule(id),
  // The budget-stop banner's: Try again, Fix with coding agent from Overview (the rule's page, with its fix prompt
  // open), and Turn all off.
  budgetrun: id => tryAgain(id),
  budgetfix: id => { openRule(id); ui.askOpen = true; ui.askIntent = "fix"; invalidate(); },
  budgetoff: id => turnBatchOff(id),
  // During the review of a repository not set up yet, Add and Remove are the review's switch.
  addpack: id => (reviewing() ? keepPack(id, true) : writes.addPacks([id], `${packName(id)} added. ${addedRulesText(packById(id))}`, `Couldn’t add ${packName(id)}`)),
  removepack: id => {
    if (ui.removeAsk !== id) { ui.removeAsk = id; invalidate(); return; }
    if (reviewing()) { keepPack(id, false); return; }
    // Removed from the catalog: its row reads Removed, with Undo, until the page is left.
    if (ui.view === "packs") ui.removedPacks.add(id);
    writes.removePack(id, () => removedMessage(id), `Couldn’t remove ${packName(id)}`);
  },
  cancelremove: () => { ui.removeAsk = null; invalidate(); },
  session: id => { closePanel(); go({ view: "sessions", session: id, jump: true }); },
  actrule: id => go({ view: "history", filterRule: id }),
  range: id => { ui.range = Number(id); invalidate(); refreshNow(); },
  cmdcopy: (text, button) => copyText(text, { message: `Copied ${text}.`, button }),
  pickrepo: key => showRepository(key),
  repostart: key => setRepository(key, "start"),
  repostop: key => setRepository(key, "stop"),
  /** The Undo on a deleted rule's toast. */
  ruleundo: id => restoreRule(id),
};
