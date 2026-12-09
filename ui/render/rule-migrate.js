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
  moveToRepoFailedText,
  moveToRepoText,
} from "./rule-sheet-model.js";

const migratePath = id => `/api/library-rules/${encodeURIComponent(id)}/migrate`;
const cleanPath = id => `/api/library-rules/${encodeURIComponent(id)}/clean`;

/** Write movable library rule `id` into `.rerail/rules/` for the scoped repository/checkout. */
export async function migrateRule(id) {
  const scope = captureScope();
  try {
    const { body } = await send("POST", migratePath(id), { ...scope.target });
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
 * Remove the local fallback copy of migrated rule `id` for the scoped repository/checkout.
 * When `force` is false and the rule is not yet on the default branch, the daemon answers `cleaned: false` with
 * `waitingForMerge` so the sheet can offer "Remove anyway".
 */
export async function cleanLocalRule(id, { force = false } = {}) {
  const scope = captureScope();
  const payload = { ...scope.target, ...(force ? { force: true } : {}) };
  try {
    const { body } = await send("POST", cleanPath(id), payload);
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
