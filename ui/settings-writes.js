/**
 * The page's rule setting writes: rules on or off, rules' mode, and a whole rule pack on or off. Each change is one
 * `PUT /api/repository/settings` per folder and setting it writes, owned by this worktree or the repository
 * (`owner(packId)`, given the pack the change is to, when it is to one pack), sent in click order. The page shows the change at once; after a failed write it puts back what nothing saved and reads
 * the rules in full, so it ends on what the daemon holds. `toast` and `invalidate` are the page's.
 */
import { madeButUnconfirmed, send } from "./api.js";
import { data } from "./state.js";
import { inPack } from "./derive.js";
import { captureScope, inScope, refetch, refreshNow } from "./poll.js";
import { failed as failedText } from "./format.js";

const SETTINGS = "/api/repository/settings";
/** A failed write's toast when the action names no failure of its own. */
const SAVE_FAILED = "Couldn’t save";

/**
 * How long one setting write waits for the daemon. A write it never answers then fails like any other, so the writes
 * clicked after it for the same repository go out.
 */
const WRITE_TIMEOUT = 30_000;

/** One setting write, given up after `WRITE_TIMEOUT`. */
async function put(body) {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(Object.assign(new Error(`the daemon did not answer within ${WRITE_TIMEOUT / 1000} s`), { name: "WriteTimeout" })), WRITE_TIMEOUT);
  try {
    return await send("PUT", SETTINGS, body, { signal: controller.signal });
  } finally {
    clearTimeout(timer);
  }
}

/**
 * Send `puts` in order to `scope`'s target for owner `by` (a put's own `owner`, when it has one), while the page shows
 * that scope. Resolves how many were `saved` and the `failure` that stopped the rest (null when none did). A change the daemon made but could not confirm
 * on the disk (`madeButUnconfirmed`) stops nothing: the writes after it go out, and it is the `failure` only when no
 * other write failed.
 */
async function sendAll(scope, by, puts) {
  let saved = 0, unconfirmed = null;
  for (const { folder, targets, setting, owner = by } of puts) {
    if (!inScope(scope)) break;
    try {
      await put({ ...scope.target, folder, owner, targets, ...setting });
    } catch (error) {
      if (!madeButUnconfirmed(error)) return { saved, failure: error };
      unconfirmed = error;
    }
    saved += 1;
  }
  return { saved, failure: unconfirmed };
}

/** One entry per folder: the targets written there. */
function byFolder(pairs) {
  const folders = new Map();
  for (const [folder, target] of pairs) folders.set(folder, [...(folders.get(folder) ?? []), target]);
  return folders;
}

/** One write per folder of `folders` (folder → targets), each setting `setting`. */
const writesOf = (folders, setting) => [...folders].map(([folder, targets]) => ({ folder, targets, setting }));

const storedRules = ids => ids.map(id => data.rules.get(id)).filter(r => r !== undefined);
const ruleTargets = rules => byFolder(rules.flatMap(r => r.folders.map(folder => [folder, { kind: "rule", id: r.rule.id }])));

/** The folders pack `packId` is added at whose folder is known (one still loading for an add is not written yet). */
const packFolders = packId => (data.attachedPacks.get(packId) ?? []).filter(folder => typeof folder === "string");

/**
 * The writes that switch every rule of pack `packId` on or off: at each folder the pack is added at, the pack's own
 * setting, then its rules' own on cleared (`on: null`) for the same owner and folder. A rule's own setting outranks its
 * pack's at one owner and folder, so without the clearing a rule switched on its own would keep its old state; cleared,
 * one pack setting per folder decides them all, and a rule the pack gains later follows it too. A cleared rule keeps
 * its other values (mode, suppressions), and one with no setting stays without one.
 */
export function packSwitchWrites(packId, enabled) {
  const rules = [...data.rules.values()].filter(r => inPack(r, packId));
  return packFolders(packId).flatMap(folder => {
    // The rules the pack added at this folder (a rule may also be added on its own elsewhere).
    const own = rules.filter(r => r.folderStates.some(state => state.folder === folder && state.source?.kind === "pack" && state.source.id === packId))
      .map(r => ({ kind: "rule", id: r.rule.id }));
    const pack = { folder, targets: [{ kind: "pack", id: packId }], setting: { on: enabled } };
    return own.length === 0 ? [pack] : [pack, { folder, targets: own, setting: { on: null } }];
  });
}

/**
 * The last setting write queued per repository and worktree the page has shown (keyed by its target): each is sent
 * once the one clicked before it for the same target is answered, in click order, even after the page has shown
 * another repository and come back. Another target's writes never wait on these.
 */
const writing = new Map();

export function settingWrites({ toast, invalidate, owner }) {
  /**
   * Send `puts` (`{ folder, targets, setting }` each, and an `owner` of its own when it has one) in order, and show
   * the change on `rules` at once with `show`. The repository, owner and rows are fixed when the action starts:
   * switching repository mid-save writes nothing there.
   * `label` is the toast once saved, the daemon's words once a change was made but not confirmed on the disk
   * (`sendAll`); `failed` begins the toast when a write fails, before the error, or is a function that words the whole
   * toast from the error and how many writes `saved` before it. `packId` is the one pack the change is to, which decides
   * its owner.
   */
  async function save(puts, rules, show, label, failed = SAVE_FAILED, packId = undefined) {
    if (puts.length === 0) return;
    const scope = captureScope();
    const by = owner(packId);
    const before = new Map(rules.map(r => [r, { ...r }]));
    rules.forEach(show);
    const shown = new Map(rules.map(r => [r, { ...r }]));
    invalidate();
    const key = JSON.stringify(scope.target);
    const previous = writing.get(key) ?? Promise.resolve();
    const { promise: settled, resolve: done } = Promise.withResolvers();
    writing.set(key, settled);
    let outcome;
    try {
      await previous;
      outcome = await sendAll(scope, by, puts);
    } finally {
      done();
    }
    const { failure, saved } = outcome;
    // Another repository's page now: these rows and the outcome are not its.
    if (!inScope(scope)) return;
    if (failure === null) {
      toast(label);
    } else {
      // A write that saved may decide folders below it: only the reload says what holds where.
      if (saved === 0) for (const r of rules) undo(r, before.get(r), shown.get(r));
      refetch("rules");
      toast(typeof failed === "function" ? failed(failure, saved) : failedText(failed, failure));
    }
    invalidate();
    refreshNow();
  }

  /** Switch rules on or off, at every folder each is added at. */
  function setEnabled(ids, enabled, label, failed) {
    const rules = storedRules(ids);
    return save(writesOf(ruleTargets(rules), { on: enabled }), rules, r => { r.enabled = enabled; }, label, failed, onePackOf(rules));
  }

  /** Set rules' mode (`steer`, `log`), at every folder each is added at; the rule keeps following its pack. */
  function setMode(ids, mode, label, failed) {
    const rules = storedRules(ids);
    return save(writesOf(ruleTargets(rules), { mode }), rules, r => { r.rule = { ...r.rule, mode }; }, label, failed, onePackOf(rules));
  }

  /** Switch every rule of pack `packId` on or off (`packSwitchWrites`). */
  function setPackEnabled(packId, enabled, label, failed) {
    const rules = [...data.rules.values()].filter(r => inPack(r, packId));
    return save(packSwitchWrites(packId, enabled), rules, r => { r.enabled = enabled; }, label, failed, packId);
  }

  /**
   * Switch every rule of Custom rules on or off, as one change: one toast, and every row shown at once. The checkout's
   * own rules (`packId`, the pack of `.rerail/rules`; none when undefined) follow their pack's setting, written for
   * whoever owns that pack (`owner(packId)`, this worktree); the rules kept on this computer (`ids`) are written one
   * by one for the repository. The writes go in that order, and as for any change, a write that fails stops the rest.
   * The checkout's own rows switch only when there is a write for them: none while their pack's folder is unknown.
   * `labelOf(n)` is the toast once saved, for the `n` rows that switched.
   */
  function setCustomEnabled(packId, ids, enabled, labelOf, failed) {
    const packPuts = packId === undefined ? [] : packSwitchWrites(packId, enabled).map(p => ({ ...p, owner: owner(packId) }));
    const own = packPuts.length === 0 ? [] : [...data.rules.values()].filter(r => inPack(r, packId));
    const kept = storedRules(ids), rows = [...own, ...kept];
    const puts = [...packPuts, ...writesOf(ruleTargets(kept), { on: enabled }).map(p => ({ ...p, owner: owner() }))];
    return save(puts, rows, r => { r.enabled = enabled; }, labelOf(rows.length), failed);
  }

  /** Turn rules on or off in one mode with one write and one toast: the sheet's Off → Log only or Steer. */
  function setEnforcement(ids, enabled, mode, label, failed) {
    const rules = storedRules(ids);
    return save(writesOf(ruleTargets(rules), { on: enabled, mode }), rules, r => { r.enabled = enabled; r.rule = { ...r.rule, mode }; }, label, failed, onePackOf(rules));
  }

  return { setEnabled, setMode, setPackEnabled, setCustomEnabled, setEnforcement };
}

/** Rules all present through one pack are a change to that pack's rules: that pack, else undefined. */
function onePackOf(rules) {
  const packs = new Set(rules.map(r => (r.source?.kind === "pack" ? r.source.id : null)));
  return packs.size === 1 ? [...packs][0] ?? undefined : undefined;
}

/** Put back on stored rule `r` what a write that saved nothing showed (`shown`, over `was`), unless a later change has replaced it since. */
function undo(r, was, shown) {
  if (r.enabled === shown.enabled) r.enabled = was.enabled;
  if (r.rule === shown.rule) r.rule = was.rule;
}
