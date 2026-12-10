/**
 * Moving a rule kept on this computer into the repo's `.rerail/rules/` folder, and removing its local fallback copy
 * once migrated, from the rule sheet. Each call captures the current scope, posts to the daemon, reloads rules and
 * packs on success so the sheet updates in place, and reports the outcome in a toast.
 */
import { send } from "../api.js";
import { captureScope, inScope, refetch, refreshNow } from "../poll.js";
import { toast } from "../shell.js";
import {
  cleanLocalCopyFailedText,
  cleanLocalCopyText,
  moveAllToRepoText,
  moveToRepoFailedText,
  moveToRepoText,
} from "./rule-sheet-model.js";

const movePath = id => `/api/library-rules/${encodeURIComponent(id)}/move`;
const removeLocalPath = id => `/api/library-rules/${encodeURIComponent(id)}/remove-local`;

/** Write movable library rule `id` into `.rerail/rules/` for the scoped repository/checkout. */
export async function migrateRule(id) {
  const scope = captureScope();
  try {
    const { body } = await send("POST", movePath(id), { ...scope.target });
    if (!inScope(scope)) return null;
    refetch("rules");
    refetch("packs");
    await refreshNow();
    if (!inScope(scope)) return null;
    toast(moveToRepoText(body));
    return body;
  } catch (error) {
    if (inScope(scope)) toast(moveToRepoFailedText(error));
    return null;
  }
}

/**
 * Write all movable library rules in `ids` into `.rerail/rules/` for the scoped repository/checkout sequentially,
 * reload rules and packs once at the end, and report the outcome in one summary toast.
 */
export async function moveAllRules(ids) {
  if (!Array.isArray(ids) || ids.length === 0) return null;
  const scope = captureScope();
  let moved = 0;
  let alreadyInRepo = 0;
  let failed = 0;
  let checkoutPath = scope.target.checkout ?? null;
  let branch = null;
  for (const id of ids) {
    if (!inScope(scope)) return null;
    try {
      const { body } = await send("POST", movePath(id), { ...scope.target });
      if (!inScope(scope)) return null;
      if (body?.checkoutPath) checkoutPath = body.checkoutPath;
      if (body?.branch !== undefined && body.branch !== null) branch = body.branch;
      if (body?.alreadyInRepo) alreadyInRepo += 1;
      else moved += 1;
    } catch {
      if (!inScope(scope)) return null;
      failed += 1;
    }
  }
  if (!inScope(scope)) return null;
  if (moved > 0 || alreadyInRepo > 0) {
    refetch("rules");
    refetch("packs");
    await refreshNow();
    if (!inScope(scope)) return null;
  }
  const summary = { moved, alreadyInRepo, failed, checkoutPath, branch };
  toast(moveAllToRepoText(summary));
  return summary;
}

/**
 * Remove the local fallback copy of migrated rule `id` for the scoped repository/checkout.
 * When `force` is false and the rule is not yet on the default branch, the daemon answers `cleaned: false` with
 * `waitingForMerge` so the sheet can offer "Remove anyway".
 */
export async function cleanLocalRule(id, { force = false } = {}) {
  const scope = captureScope();
  const payload = { ...scope.target, ...(force ? { force: true } : {}) };
  try {
    const { body } = await send("POST", removeLocalPath(id), payload);
    if (!inScope(scope)) return null;
    if (body?.cleaned) {
      refetch("rules");
      refetch("packs");
      await refreshNow();
      if (!inScope(scope)) return null;
    }
    toast(cleanLocalCopyText(body));
    return body;
  } catch (error) {
    if (inScope(scope)) toast(cleanLocalCopyFailedText(error));
    return null;
  }
}
