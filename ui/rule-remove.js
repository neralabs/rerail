/**
 * Deleting a rule created by you from this repository, from the rule sheet: one `PUT /api/repository/attachments`
 * that removes its library-rule attachments, queued among the attachment writes in click order. The rule stays in
 * the library (no `DELETE /api/library-rules`, which would take it out of every repository). The toast's Undo
 * (`ruleundo`) adds the same attachments back, and the rule keeps the date it was first added (`noteRestored` in `state.js`).
 * Deleting an edited copy leaves its original off: the toast says so.
 */
import { data, noteRestored, repoName, titleOf } from "./state.js";
import { failed as failedText } from "./format.js";
import { send } from "./api.js";
import { captureScope, inScope, queueInScope, refreshNow } from "./poll.js";
import { closePanel, toast } from "./shell.js";
import { libraryAttachments } from "./render/rule-sheet-model.js";
import { deletedText } from "./render/rule-changes.js";

const ATTACHMENTS = "/api/repository/attachments";

/**
 * Rule id → its title, the attachments its delete removed, where they were and when it was first added, while its Undo
 * can still add them back.
 */
const removed = new Map();

/** Send one attachment write; `true` once it is answered OK and the page still shows the scope. */
async function write(scope, body, failure) {
  try {
    return await queueInScope(scope, "PUT", ATTACHMENTS, body);
  } catch (error) {
    toast(failedText(failure, error));
    return false;
  }
}

/** Remove rule `id` from this repository; the sheet closes and the toast offers Undo. */
export async function removeRule(id) {
  const stored = data.rules.get(id);
  if (!stored) return;
  const attachments = libraryAttachments(stored), title = titleOf(stored);
  if (attachments.length === 0) return;
  // Undo adds it back here, also once the page shows another repository.
  // Said after the delete, from what the page knew before it: an edited copy's original stays off.
  const scope = captureScope(), repo = repoName() || "this repo", deleted = deletedText(stored, repo);
  if (!(await write(scope, { remove: attachments }, `Couldn’t delete ${title}`))) return;
  removed.set(id, { title, attachments, scope, repo, addedAt: stored.addedAt ?? null });
  closePanel();
  await refreshNow();
  toast(deleted, { action: { label: "Undo", act: "ruleundo", id } });
}

/**
 * Send the write that adds `entry`'s attachments back; `true` once it is made. While the page still shows that
 * repository the write queues among its attachment writes; once it shows another, that queue is the other
 * repository's, so the write goes on its own.
 */
async function addBack(entry) {
  const body = { add: entry.attachments }, failure = `Couldn’t restore ${entry.title}`;
  if (inScope(entry.scope)) return write(entry.scope, body, failure);
  try {
    await send("PUT", ATTACHMENTS, { ...entry.scope.target, ...body });
    return true;
  } catch (error) {
    toast(failedText(failure, error));
    return false;
  }
}

/** Add rule `id` back where its delete removed it, dated as when it was first added there. */
export async function restoreRule(id) {
  const entry = removed.get(id);
  if (!entry || !(await addBack(entry))) return;
  removed.delete(id);
  // The daemon dates the attachments as new: the rule keeps the date it was first added.
  if (entry.scope.target.repository !== undefined && entry.addedAt !== null) noteRestored(entry.scope.target.repository, id, entry.addedAt);
  await refreshNow();
  toast(`Restored to ${entry.repo}.`);
}
