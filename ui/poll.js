/**
 * Fetch orchestration. While the tab shows, the page follows the daemon's change stream (`GET /api/changes`: a token
 * that moves when the database commits or the scope's rule catalog changes, a `conflicts` message at each Merge Assist
 * conflict event, and the token again at the daemon's 5 s beat) and reads again when it says something changed: one
 * conditional GET per resource (`If-None-Match`; 304 means nothing changed), at once after a quiet spell and at most
 * every 5 s while changes keep coming. Nothing is read while nothing changes or the tab is hidden. When the stream
 * ends (the daemon stopped) the page reads once, which says whether the daemon answers; while it does not, the page
 * reads again after a pause that backs off to 30 s, as the poll did, and follows a new stream once a read answers. A
 * stream that misses two beats before its first message (something between holds it whole) makes the page read at the
 * 5 s pace until a message comes. Data lands in the store; the caller re-renders and
 * reconciles in place. Every poll reads the repository list and the daemon's health, and with a repository in scope
 * its context; beyond that only the needs the page names (`setNeeds`: the open view's, the sidebar's and an open
 * sheet's, from `views/index.js`). Long lists are paged with a cursor: a poll refreshes their first page and keeps the
 * further pages the person loaded.
 */
import { ACCESS_KEY, follow, get, madeButUnconfirmed, send } from "./api.js";
import { data, ui, sinceFor, setScope, pagedList, packById, panelRuleId, keepRestoredDates } from "./state.js";
import { toStoredRules } from "./derive.js";
import { findingsOutcome, findingsOwner, historyRuleId } from "./history-model.js";
import { promptText } from "./sessions-model.js";
import { failed } from "./format.js";

export { toStoredRules };

/**
 * The most often the page reads while the daemon keeps changing, the old poll's pace: the daemon never answers more of
 * the page's reads than it did while it polled, so a busy daemon's hooks wait behind no more of them. Also the pause
 * before the stream is opened again after it ended with the daemon answering.
 */
const INTERVAL = 5_000;
const MAX_BACKOFF = 30_000;
/**
 * Two missed beats of the change stream (the daemon beats every 5 s): the status stops saying Live, and the stream is
 * opened again. A daemon whose event loop is stuck, or a connection a network dropped without closing it, keeps the
 * stream open with nothing in it, so only the beat that does not come can tell.
 */
export const LIVE_MS = 12_000;
/**
 * The most tabs of this browser that hold a stream to the daemon at once (Web Locks name the slots). A browser gives a
 * page's origin six HTTP/1.1 connections, shared by all its tabs, and a stream holds one, so the tabs past these read
 * at the pace as every tab did before. A tab that closes or crashes gives its slot back.
 */
const STREAM_SLOTS = 3;
/** Page sizes: History's selected rule's violations, a rule sheet's, the sessions list, the selected session's violations, its transcript. */
const FINDINGS_PAGE = 25;
/** Overview's Recent sessions. */
const RECENT_SESSIONS = 5;
const RULE_FINDINGS_PAGE = 50;
const SESSIONS_PAGE = 50;
const SESSION_FINDINGS_PAGE = 200;
const EVENTS_PAGE = 500;

/**
 * ETag per data slot, not per URL: range-scoped resources fetch a different URL for every range,
 * and the tag must describe what `data.*` currently holds so that returning to a range whose body
 * the daemon already served once still answers 200 instead of a 304 that leaves the other range's
 * data in place.
 */
const etags = new Map();
let onChange = () => {};
let backoff = INTERVAL;
/** When (`performance.now()`) a failed read last doubled `backoff`. */
let doubledAt = -Infinity;
/**
 * When the last read a change asked for began (`performance.now()`, which a changed wall clock does not move), for
 * the pace; a new stream starts it over, and the person's own reads do not count.
 */
let lastChangeRead = -Infinity;
/**
 * Where the pace's 5 s ticks count from: the stream's first message, which no change of the daemon's times. A change
 * within the pace of the last read is read at the next tick, as the poll's ticks fell where they fell; ticks counted
 * from that read, which a change began, fall just before a write of a source that writes once a second, each time.
 */
let paceOrigin = 0;
/** The capability the page's last read went with (`ACCESS_KEY`): a beat reads again when it is gone or another. */
let accessRead = null;
/** The read the pace holds back, if any; the stream opened again after its end, if waiting; two missed beats. */
let paceTimer = null;
let retryTimer = null;
let stallTimer = null;
/** The open change stream's controller, and the token the page last read at. */
let stream = null;
let token = null;
/**
 * Whether the page reads at the pace, as the poll did: from when it opens, shows again or changes scope until its
 * stream's first message, and when its last stream missed two beats before its first message. Something between the
 * browser and the daemon may hold a streamed response until it ends (a proxy or a scanner that buffers responses), so
 * that stream may never bring one. Decided by each stream alone, since a path that held one stream may hand on
 * another's messages (a proxy passes on what it held when the daemon's connection closes). A message ends it.
 */
let atPace = false;
/** The activity window's start (`sinceFor`) the last read asked for. */
let windowRead = null;
let inFlight = null;
let queued = false;
/** Bumped when the scope changes, so a response for the previous repository lands nowhere. */
let generation = 0;

/**
 * Conditional GET; resolves `undefined` on 304, after a scope change, or once `wanted()` says the answer no longer
 * belongs where it would land (its ETag is then not kept either); the body on 200. `slot` names the ETag's data slot.
 */
async function fetchFresh(path, slot = path, wanted = () => true) {
  const started = generation;
  const { status, etag, body } = await get(path, { etag: etags.get(slot) });
  if (started !== generation || status === 304 || !wanted()) return undefined;
  if (etag !== undefined) etags.set(slot, etag);
  return body;
}

/**
 * Fetch slot `slot` in full on the next poll, not conditionally: after a write failed, what the page shows was
 * changed by hand and may differ from what the daemon holds although the daemon's body did not change.
 */
export const refetch = slot => { etags.delete(slot); };

/** `repository=…&checkout=…` from the page's scope: the target every repository read and write names. */
function scopeTarget() {
  const target = {};
  const repository = data.repository?.repositoryKey ?? ui.scope?.repository;
  if (repository !== undefined) target.repository = repository;
  if (ui.scope?.checkout !== undefined) target.checkout = ui.scope.checkout;
  return target;
}

/**
 * The scope a write belongs to, fixed at the click: its `target` and a `token` that goes stale once the page
 * shows another repository. A write sends to `target` and touches the page's state only while `inScope`.
 */
export const captureScope = () => ({ target: scopeTarget(), token: generation });

/** Whether the page still shows the scope `captureScope` fixed. */
export const inScope = scope => scope.token === generation;

/**
 * One write to the captured scope's target. Nothing is sent once the page shows another repository. Resolves
 * `true` when sent and the page still shows the scope, `false` when it does not (so nothing of the answer is the
 * page's); rejects with the write's error only while the page still shows the scope, so a rollback lands there.
 */
export async function sendInScope(scope, method, path, body) {
  if (!inScope(scope)) return false;
  try {
    await send(method, path, { ...scope.target, ...body });
  } catch (error) {
    if (inScope(scope)) throw error;
    return false;
  }
  return inScope(scope);
}

/**
 * The last attachment write queued on this page: the scope `token` it was clicked in, whether it is still
 * `pending`, whether it was sent and its change made (`clear`: answered OK or `madeButUnconfirmed`), and `settled`
 * once those are known.
 */
let lastAttachmentWrite = { token: generation, pending: false, clear: true, settled: Promise.resolve() };

/**
 * `sendInScope` for attachment writes, in click order. The place is taken at the call, while `body` (the body, or a
 * promise of it, `null` to send nothing) may still be loading. A write called while an earlier one in the same
 * scope is still pending is sent once that one's change is made (`clear`), and dropped (resolves `false`, nothing
 * sent) when it failed or was dropped. Each was clicked against the state the earlier ones would make: a pack added
 * behind a set-up that failed would set the repository up with that pack alone. Rejects when its own body fails to
 * load, as when its send fails, and like a send only while the page still shows the scope: a failure after a switch
 * resolves `false`, so no rollback lands on the other repository's page. A scope switch starts a new queue.
 */
export function queueInScope(scope, method, path, body) {
  const before = lastAttachmentWrite;
  const waits = before.pending && before.token === scope.token;
  const ready = Promise.resolve(body);
  // Read only once the writes before it made their change (`clear`); a dropped write's failing body is nobody's error.
  ready.catch(() => {});
  const sending = (async () => {
    if (waits) {
      await before.settled;
      if (!before.clear) return false;
    }
    let loaded;
    try {
      loaded = await ready;
    } catch (error) {
      if (inScope(scope)) throw error;
      return false;
    }
    return loaded === null ? false : sendInScope(scope, method, path, loaded);
  })();
  const write = { token: scope.token, pending: true, clear: false, settled: null };
  write.settled = sending.then(
    sent => { write.pending = false; write.clear = sent; },
    error => { write.pending = false; write.clear = madeButUnconfirmed(error); },
  );
  lastAttachmentWrite = write;
  return sending;
}

const scopeQuery = () => new URLSearchParams(scopeTarget()).toString();

/** `&repository=<key>` for single-session reads, once the key is known. */
function repositoryFilter() {
  const key = data.repository?.repositoryKey ?? ui.scope?.repository;
  return key === undefined ? "" : `&repository=${encodeURIComponent(key)}`;
}

/** Whether the scoped repository shows per-checkout controls (more than one accepted checkout on disk). */
function multiCheckout() {
  const repo = data.repository ?? data.repositories.find(entry => entry.repositoryKey === ui.scope?.repository);
  return repo !== undefined && (repo.activeCheckoutCount ?? repo.checkoutCount) > 1;
}

/** `&repository=<key>` plus `&checkout=<path>` when scoped to one checkout of a multi-checkout repository, for activity, violations and sessions. */
function historyFilter() {
  let filter = repositoryFilter();
  if (ui.scope?.checkout !== undefined && multiCheckout()) filter += `&checkout=${encodeURIComponent(ui.scope.checkout)}`;
  return filter;
}

async function loadRepositories() {
  const body = await fetchFresh("/api/repositories", "repositories");
  if (body === undefined) return false;
  data.repositories = body.repositories;
  return true;
}

async function loadContext() {
  const hadRepo = data.repository !== null;
  const before = multiCheckout();
  const body = await fetchFresh(`/api/repository?${scopeQuery()}`, "context");
  if (body === undefined) return false;
  data.repository = body.repository;
  data.checkout = body.checkout;
  if (hadRepo && multiCheckout() !== before) {
    for (const slot of ["activity", "activityAll", "recentSessions", "findings", "ruleFindings", "sessions", "sessionFindings"]) {
      etags.delete(slot);
    }
    queued = true;
  }
  return true;
}

/**
 * The packs added to the repository: pack id → every folder it is attached at, from the rules present
 * through a pack and the pack attachments reported unavailable.
 */
export function attachedPacksOf(entries, unavailable) {
  const packs = new Map();
  const add = (id, folder) => {
    const folders = packs.get(id) ?? [];
    if (!folders.includes(folder)) packs.set(id, [...folders, folder]);
  };
  for (const entry of entries) if (entry.source.kind === "pack") add(entry.source.id, entry.folder);
  for (const reference of unavailable) if (reference.sourceKind === "pack") add(reference.sourceId, reference.folder);
  return packs;
}

async function loadRules() {
  const sentAt = Date.now();
  const body = await fetchFresh(`/api/repository/rules?${scopeQuery()}`, "rules");
  if (body === undefined) return false;
  // A rule the toast's Undo put back keeps the date it was first added.
  data.rules = keepRestoredDates(toStoredRules(body.rules), scopeTarget().repository ?? "", sentAt);
  data.attachedPacks = attachedPacksOf(body.rules, body.unavailable);
  data.checkoutBranch = body.checkoutBranch ?? null;
  data.shadowedPersonalRules = Array.isArray(body.shadowedPersonalRules) ? body.shadowedPersonalRules : [];
  data.rulesAnswered = true;
  if (data.packsAnswered && !data.packsPending) recordMissingPacks();
  return true;
}

/** Pack ids referenced by loaded rules or attachments that are still absent after `/api/rule-packs` settles. */
function recordMissingPacks() {
  const referenced = [...data.attachedPacks.keys(), ...[...data.rules.values()].flatMap(r => (r.source?.kind === "pack" ? [r.source.id] : []))];
  data.missingPacks = new Set(referenced.filter(id => packById(id) === undefined));
}

/**
 * The installed packs, and the scoped checkout's own rules (`.rerail/rules`) as the pack `worktree`; with a repository
 * and no checkout in scope, the rules recorded from the repository's main checkouts as that pack, as
 * `/api/repository/rules` lists them for it, so they are filed under Custom rules.
 */
async function loadPacks() {
  const target = scopeTarget();
  const query = target.checkout !== undefined ? { checkout: target.checkout } : target.repository !== undefined ? { repository: target.repository } : undefined;
  const started = generation;
  data.packsPending = true;
  try {
    const body = await fetchFresh(query === undefined ? "/api/rule-packs" : `/api/rule-packs?${new URLSearchParams(query)}`, "packs");
    if (started !== generation) return false;
    if (body !== undefined) {
      data.packs = body.packs;
      data.packsSkipped = body.skipped;
      data.packsAnswered = true;
    }
    if (data.packsAnswered) recordMissingPacks();
    return body !== undefined;
  } finally {
    if (started === generation) data.packsPending = false;
  }
}

/** The daemon's health. Its experiment list gates reads and resets that gate when the daemon restarts. */
async function loadHealth() {
  const { body } = await get("/healthz");
  const changed = data.health?.version !== body.version || data.health?.pid !== body.pid;
  if (changed && data.health !== null) {
    Object.assign(data, {
      mergeAssist: null,
      mergeAssistError: null,
      mergeAssistExperiment: null,
      defaultLocation: null,
      userConfigError: null,
      personalRulesExperiment: null,
    });
  }
  if (Array.isArray(body.experiments)) {
    if (changed || data.mergeAssistExperiment === null) {
      const enabled = body.experiments.includes("MERGE_ASSIST");
      Object.assign(data, {
        mergeAssist: enabled ? data.mergeAssist : null,
        mergeAssistError: enabled ? data.mergeAssistError : null,
        mergeAssistExperiment: enabled,
      });
    }
    if (changed || data.personalRulesExperiment === null) {
      const personalEnabled = body.experiments.includes("PERSONAL_RULES");
      Object.assign(data, {
        defaultLocation: personalEnabled ? data.defaultLocation : null,
        userConfigError: personalEnabled ? data.userConfigError : null,
        personalRulesExperiment: personalEnabled,
      });
      if (personalEnabled && data.defaultLocation === null && (ui.view === "settings" || ui.view === "create")) {
        loadUserConfig().then(
          () => onChange(true),
          error => {
            data.userConfigError = error instanceof Error ? error.message : String(error);
            onChange(true);
          },
        );
      }
    }
  }
  data.health = body;
  return changed;
}

/** Settings: which coding agents are found and connected. A dry run on the daemon, so only on demand. */
export async function loadAgents() {
  const { body } = await get("/api/coding-agents");
  data.agents = body.agents;
}

/** Settings: the database-wide status line preference; no row means Show. */
export async function loadPresence() {
  const { body } = await get("/api/presentation-preferences");
  data.presence = body.preferences.find(p => p.repository === "" && p.host === "")?.presence ?? "compact";
}

/** Settings: the scoped repository's Follow .gitignore; kept for the page only while it still shows that scope. */
export async function loadFollowGitignore() {
  const scope = captureScope();
  const { body } = await get(`/api/repository?${new URLSearchParams(scope.target)}`);
  if (inScope(scope)) data.followGitignore = body.repository.followGitignore;
}

/**
 * Settings: turn the scoped repository's Follow .gitignore on or off. The page shows it at once and puts it back, with
 * a toast, when the write fails (a change made but not confirmed on the disk stays, with the daemon's words); nothing
 * of the answer lands once the page shows another repository.
 */
export async function saveFollowGitignore(follow, { toast, invalidate }) {
  const scope = captureScope(), was = data.followGitignore;
  data.followGitignore = follow; invalidate();
  try {
    if (!(await sendInScope(scope, "PUT", "/api/repository/follow-gitignore", { followGitignore: follow }))) return;
    toast(follow ? "New sessions skip Git-ignored files." : "New sessions include Git-ignored files.");
  } catch (error) {
    if (!madeButUnconfirmed(error)) data.followGitignore = was;
    toast(failed("Couldn’t change Follow .gitignore", error));
  }
  invalidate();
}

/** Settings & Create: read default rule location from `~/.rerail/config.json` when the experiment is enabled. */
export async function loadUserConfig() {
  if (data.personalRulesExperiment !== true) return;
  try {
    const { body } = await get("/api/user-config");
    data.defaultLocation = body.defaultLocation ?? "team";
    data.userConfigError = body.error ?? null;
  } catch (error) {
    if (error.status === 404 && error.code === "experimental-off") {
      Object.assign(data, { defaultLocation: null, userConfigError: null, personalRulesExperiment: false });
      return;
    }
    throw error;
  }
}

/** Settings: save default rule location (`"team" | "personal"`) in `~/.rerail/config.json`. */
export async function saveDefaultLocation(location, { toast, invalidate }) {
  const was = data.defaultLocation;
  data.defaultLocation = location;
  invalidate();
  try {
    await send("PUT", "/api/user-config", { defaultLocation: location });
    data.userConfigError = null;
    toast(location === "personal"
      ? "New rules default to Personal (~/.rerail/rules)."
      : "New rules default to Team (.rerail/rules).");
  } catch (error) {
    if (!madeButUnconfirmed(error)) data.defaultLocation = was;
    toast(failed("Couldn’t change default rule location", error));
  }
  invalidate();
}

/**
 * The packs that fit the scoped repository, each with the folder to add it in: W0, Review, and the folder
 * Add pack uses. Reads the repository, so only when the page needs them.
 */
export async function loadRecommendations() {
  await recommendationsFor(captureScope());
}

/** The packs recommended for a captured scope's target; kept for the page only while it still shows that scope. */
export async function recommendationsFor(scope) {
  const { body } = await get(`/api/rule-packs/recommendations?${new URLSearchParams(scope.target)}`);
  if (inScope(scope)) data.recommendations = body.recommendations;
  return body.recommendations;
}

/**
 * The rule packs published on npm for a captured scope's target, kept for the page only while it still shows that
 * scope. A daemon that reads no npm has none to list, which is no failure; any other failed read is kept as why.
 */
export async function publishedPacksFor(scope) {
  let published;
  try {
    const { body } = await get(`/api/rule-packs/published?${new URLSearchParams(scope.target)}`);
    published = { packs: body.packs, unread: body.unread ?? null };
  } catch (error) {
    published = { packs: [], unread: error.code === "published-packs-unavailable" ? null : error.apiMessage ?? error.message };
  }
  if (inScope(scope)) data.publishedPacks = published;
}

async function loadActivity(since, target) {
  const body = await fetchFresh(`/api/rules/activity?since=${since}${historyFilter()}`, target);
  if (body === undefined) return false;
  data[target] = body.rules;
  data[`${target}Sessions`] = body.sessions;
  return true;
}

/** Overview's Recent sessions: the range's most recently active few, and how many were active in it. */
async function loadRecentSessions(since) {
  const body = await fetchFresh(`/api/sessions?since=${since}&limit=${RECENT_SESSIONS}${historyFilter()}`, "recentSessions");
  if (body === undefined) return false;
  data.recentSessions = { rows: body.sessions, total: body.total };
  return true;
}

/**
 * On a page other than Merge Assist's, the most often a read of the page also reads the sidebar's Merge Assist count,
 * and how soon a failed count read is tried again. A conflict event reads it at once (`mergeAssistCountDue`).
 */
const MERGE_ASSIST_COUNT_EVERY = 30_000;
/** The sidebar's count is read with the next read: a conflict event came, the stream opened, or the scope changed. */
let mergeAssistCountDue = true;
/**
 * The last Merge Assist read: when it last answered, an error included (so the sidebar's count is tried again at most
 * every 30 s while the read fails), and the one in flight with the scope generation it was sent for.
 */
let mergeAssistRead = { at: 0, loading: null, generation: -1 };
/**
 * Merge Assist writes sent and answered. A read in flight while either count moves may hold the checkout's state from
 * before a write, so it lands nowhere; and only the latest write sent replaces the status, so an earlier write that
 * answers last cannot put back what a later one changed.
 */
const mergeAssistWrites = { sent: 0, answered: 0 };
/**
 * Merge Assist requests sent, reads and writes alike, numbered in order (`asked`), and the number of the one whose
 * answer `data.mergeAssist` holds (`held`): a conflict link is looked up only in a status asked for after it.
 */
const mergeAssistRequests = { asked: 0, held: 0 };

/** The number of the last Merge Assist request sent, for `mergeAssistReadAfter`. */
export const mergeAssistMark = () => mergeAssistRequests.asked;

/**
 * Whether `data.mergeAssist` answers a request sent after `mark` (`mergeAssistMark()`): not one read before it, which
 * the sidebar's count may have read half a minute ago, nor one already out then.
 */
export const mergeAssistReadAfter = mark => data.mergeAssist !== null && mergeAssistRequests.held > mark;

/**
 * Merge Assist read `request` answered: `body`, or nothing new on `undefined` (304), which confirms the status held.
 * Whether anything shown changed.
 */
function takeMergeAssist(body, request) {
  mergeAssistRead.at = Date.now();
  mergeAssistRequests.held = request;
  const changed = data.mergeAssistError !== null || data.mergeAssistExperiment !== true;
  Object.assign(data, { mergeAssistError: null, mergeAssistExperiment: true });
  if (body === undefined) return changed;
  holdMergeAssist(body);
  return true;
}

/**
 * When the daemon reads gh's sign-in again for the Merge Assist status the page last read (`performance.now()`, the
 * page's own clock from the moment the status came, so neither clock's time of day counts); `null` where it runs no gh.
 * A write's answered status needs none: its commit starts a read, after which the wake is set.
 */
let githubDueAt = null;

/** Hold a Merge Assist status a read answered, and when the daemon reads gh again for one (`readAgainInMs`). */
function holdMergeAssist(status) {
  data.mergeAssist = status;
  const readAgainInMs = status.readiness?.github?.readAgainInMs;
  githubDueAt = readAgainInMs === undefined ? null : performance.now() + readAgainInMs;
}

/**
 * A Merge Assist read failed with `error`, kept for the page. The sidebar still follows whether `/healthz` lists the
 * experiment; this failure only explains why its page has no status yet. Whether anything shown changed.
 */
function takeMergeAssistFailure(error) {
  mergeAssistRead.at = Date.now();
  // The API's own reason when it answered one ("Rerail does not know the checkout …"), else the status line.
  const why = error.apiMessage ?? error.message;
  const changed = data.mergeAssistError !== why;
  data.mergeAssistError = why;
  return changed;
}

/** The daemon runs without Merge Assist (`404 experimental-off`): nothing of it is shown or read again until it restarts. */
function experimentOff(error) {
  if (error.status !== 404 || error.code !== "experimental-off") return false;
  Object.assign(data, { mergeAssist: null, mergeAssistError: null, mergeAssistExperiment: false });
  return true;
}

/** Whether a Merge Assist read is skipped: the daemon runs without it, or the last answer is younger than `maxAge`. */
function skipMergeAssist(maxAge) {
  if (data.mergeAssistExperiment === false) return true;
  const held = data.mergeAssist !== null || data.mergeAssistError !== null;
  return maxAge > 0 && held && Date.now() - mergeAssistRead.at < maxAge;
}

/** The sidebar's count: read when due, else when the last answer is 30 s old. */
function loadMergeAssistCount() {
  if (!mergeAssistCountDue) return loadMergeAssist(MERGE_ASSIST_COUNT_EVERY);
  mergeAssistCountDue = false;
  return loadMergeAssist();
}

/** Whether the sidebar's count failed and is 30 s old: a beat then reads again, though nothing else changed. */
const mergeAssistCountRetry = () => data.mergeAssistError !== null && !skipMergeAssist(MERGE_ASSIST_COUNT_EVERY);

/** Read Merge Assist and take the answer while `current()` says it still lands. Whether anything shown changed. */
async function readMergeAssist(current) {
  const request = ++mergeAssistRequests.asked;
  try {
    const body = await fetchFresh(`/api/merge-assist?${scopeQuery()}`, "mergeAssist", current);
    return current() && takeMergeAssist(body, request);
  } catch (error) {
    if (error.name === "AccessRequired") throw error;
    return experimentOff(error) || (current() && takeMergeAssistFailure(error));
  }
}

/**
 * Merge Assist for the scoped checkout (`data.mergeAssist`), at most once at a time; `maxAge` skips the read while the
 * last answer is younger. A failure is kept in `data.mergeAssistError` for the page and the sidebar, never failing
 * the poll: the rest of the dashboard does not depend on Merge Assist. A `404 experimental-off` is no failure: the
 * daemon runs without Merge Assist (`data.mergeAssistExperiment` false), and nothing reads it again until it restarts.
 */
function loadMergeAssist(maxAge = 0) {
  if (mergeAssistRead.loading !== null && mergeAssistRead.generation === generation) return mergeAssistRead.loading;
  if (skipMergeAssist(maxAge)) return false;
  const started = generation;
  const { sent, answered } = mergeAssistWrites;
  const current = () => started === generation && sent === mergeAssistWrites.sent && answered === mergeAssistWrites.answered;
  const loading = readMergeAssist(current).finally(() => {
    if (mergeAssistRead.loading === loading) mergeAssistRead.loading = null;
  });
  mergeAssistRead = { at: mergeAssistRead.at, loading, generation: started };
  return loading;
}

/**
 * A write's answered status replaces `data.mergeAssist`, unless a later write was sent meanwhile (`write` is its count;
 * `request` its number among all Merge Assist requests).
 */
function keepWriteStatus(write, request, status) {
  if (status === undefined || write !== mergeAssistWrites.sent) return;
  mergeAssistRequests.held = request;
  data.mergeAssist = status;
  data.mergeAssistError = null;
  mergeAssistRead.at = Date.now();
}

/**
 * One Merge Assist write to a captured scope's target. Every Merge Assist write answers the checkout's status: it
 * replaces `data.mergeAssist` unless a later write was sent meanwhile, and a read sent before it answered lands nowhere.
 * Resolves that status, or `null` when there is none or the page shows another repository by then. Rejects with the
 * write's error only while the page still shows the scope.
 */
export async function writeMergeAssist(scope, method, path, body) {
  const write = ++mergeAssistWrites.sent, request = ++mergeAssistRequests.asked;
  try {
    const { body: status } = await send(method, path, { ...scope.target, ...body });
    if (!inScope(scope)) return null;
    keepWriteStatus(write, request, status);
    return status ?? null;
  } catch (error) {
    if (inScope(scope)) throw error;
    return null;
  } finally {
    // A write to a scope no longer shown has nothing to say about the reads of the one shown now.
    if (inScope(scope)) mergeAssistWrites.answered += 1;
    // The slot's ETag describes the last read, not what the write put in its place.
    refetch("mergeAssist");
  }
}

/** How a row of each paged resource is told apart from the others. */
const ROW_ID = { violations: r => `${r.auditId}:${r.id}`, sessions: r => r.sessionId };

/**
 * The first page of the paged list `data[name]` at `key` (its URL without a cursor; `field` names the rows in the
 * answer), conditionally. Another key starts the list over at once, dropping the previous key's pages. Under the
 * same key, pages loaded beyond the first stay, deduplicated, with the cursor past the last of them, as long as the
 * fresh page reaches them: when more rows arrived than a page holds, the rows between the fresh page and the kept
 * ones could never be loaded, so the list starts over from the fresh page and its own cursor.
 */
async function loadFirstPage(name, field, key, owner = null) {
  if (data[name].key !== key) {
    etags.delete(name);
    data[name] = pagedList(key, owner);
  }
  const body = await fetchFresh(key, name, () => data[name].key === key);
  if (body === undefined) return false;
  const current = data[name], rows = body[field];
  const id = ROW_ID[field];
  const kept = new Set(current.rows.map(id));
  // The fresh page is the whole list, or it does not reach the kept pages: it replaces them.
  const complete = body.nextCursor === null;
  const reaches = rows.length > 0 && kept.has(id(rows.at(-1)));
  if (current.pages <= 1 || complete || !reaches) {
    data[name] = { ...current, rows, total: body.total, next: body.nextCursor, pages: 1 };
    return true;
  }
  const fresh = new Set(rows.map(id));
  data[name] = { ...current, rows: rows.concat(current.rows.filter(r => !fresh.has(id(r)))), total: body.total };
  return true;
}

/**
 * The page after `data[name]`'s cursor, appended without duplicates. `false` when there is none, or when the list
 * moved on meanwhile (another key or scope, or this page already appended by an earlier click). A cursor the daemon
 * refuses (`invalid-cursor`: one an older daemon handed out, kept across an upgrade) starts the list over from its
 * first page, as a fresh visit reads it; the rows already shown stay until that page replaces them.
 */
async function loadNextPage(name, field) {
  const { key, next, owner } = data[name];
  if (key === null || next === null) return false;
  const started = generation;
  let body;
  try {
    ({ body } = await get(`${key}&cursor=${encodeURIComponent(next)}`));
  } catch (error) {
    if (error.code !== "invalid-cursor") throw error;
    if (started !== generation || data[name].key !== key || data[name].next !== next) return false;
    // One page and no cursor: the first page's answer replaces the rows, and a render meanwhile keeps showing them.
    etags.delete(name);
    data[name] = { ...data[name], next: null, pages: 1 };
    return loadFirstPage(name, field, key, owner);
  }
  const current = data[name];
  if (started !== generation || current.key !== key || current.next !== next) return false;
  const id = ROW_ID[field], have = new Set(current.rows.map(id));
  data[name] = {
    ...current, rows: current.rows.concat(body[field].filter(r => !have.has(id(r)))),
    total: body.total, next: body.nextCursor, pages: current.pages + 1,
  };
  return true;
}

function historyPageKey(id, since, outcome, attribution) {
  const only = attribution === null ? "" : `&attribution=${encodeURIComponent(attribution)}`;
  const selected = outcome === null ? "" : `&outcome=${encodeURIComponent(outcome)}`;
  return `/api/violations?since=${since}&ruleId=${encodeURIComponent(id)}${only}${selected}&limit=${FINDINGS_PAGE}${historyFilter()}`;
}

/** History: the first page for the selected rule and filter, independent of the rest of a poll. */
export async function readHistoryRule(since = sinceFor()) {
  const id = historyRuleId();
  if (id === null) return false;
  const key = historyPageKey(id, since, findingsOutcome(), ui.histAttribution), owner = findingsOwner(id);
  return loadFirstPage("findings", "violations", key, owner);
}

/** History: the next page of the shown rule's violations. */
export const loadMoreFindings = () => loadNextPage("findings", "violations");

/** Sessions view: the next page of the list. */
export const loadMoreSessions = () => loadNextPage("sessions", "sessions");

/**
 * The selected session's violations, all time, newest first; selecting another session drops the previous one's.
 * Their total goes into the session's list row too, so its count, the With violations filter and its day agree
 * however old the page the row came with.
 */
export async function loadSessionFindings(id) {
  const changed = await loadFirstPage("sessionFindings", "violations",
    `/api/violations?since=0&sessionId=${encodeURIComponent(id)}&limit=${SESSION_FINDINGS_PAGE}${historyFilter()}`, id);
  const slot = data.sessionFindings;
  if (slot.owner === id && slot.pages > 0) patchSessionRow({ sessionId: id, violationCount: slot.total });
  return changed;
}

/** One page of a session's transcript, `query` saying where (`after=…` or `before=…`). */
async function eventsPage(id, query) {
  const { body } = await get(`/api/sessions/${encodeURIComponent(id)}/events?${query}&limit=${EVENTS_PAGE}`);
  return body;
}

/** Runs `load` as the session's one transcript load; a call while one runs joins it. */
async function sessionLoad(detail, load) {
  if (detail.loading) return detail.loading;
  detail.loading = load();
  try { return await detail.loading; } finally { detail.loading = null; }
}

/** Writes a session's fresh fields over its row in the loaded list, so a row past the first page stays current too. */
function patchSessionRow(fields) {
  const rows = data.sessions.rows;
  if (!rows.some(s => s.sessionId === fields.sessionId)) return;
  data.sessions = { ...data.sessions, rows: rows.map(s => (s.sessionId === fields.sessionId ? { ...s, ...fields } : s)) };
}

/** Forgets a session the daemon no longer has; the view then falls back to another, as for a session never selected. */
function dropSession(id) {
  data.sessionDetail.delete(id);
  data.sessions = { ...data.sessions, rows: data.sessions.rows.filter(s => s.sessionId !== id) };
  if (data.sessionFindings.owner === id) data.sessionFindings = pagedList();
  if (ui.selectedSession === id) ui.selectedSession = null;
}

/**
 * One session's head and the newest page of its transcript; later calls refresh the head (it is one row, and the
 * list may hold an old copy of it) and append the events recorded since. The head is fetched before any events: a
 * session missing on its first load fails with its 404 rather than looking like an empty transcript, while one that
 * disappears later (a reset) is dropped. Older events come with Load earlier (`loadEarlier`); `earlier` says some
 * may be left. `gaps` is what the whole transcript says it missed, from the daemon.
 */
export async function loadSession(id) {
  let detail = data.sessionDetail.get(id);
  if (detail === undefined) {
    detail = { head: null, gaps: null, declined: null, events: [], nextAfter: 0, loaded: false, earlier: false, loading: null };
    data.sessionDetail.set(id, detail);
  }
  return sessionLoad(detail, () => refreshSession(id, detail));
}

/** One load of a session: its head, then its newer events. Whether anything shown changed. */
async function refreshSession(id, detail) {
  const body = await sessionHead(id, detail);
  // A session the daemon no longer has is dropped, which changes what the page shows.
  if (body === null) return true;
  const changed = applySessionHead(detail, body);
  const added = await loadNewerEvents(id, detail);
  return added || changed;
}

/** The session's head from the daemon; null when a session already loaded is gone (it is dropped). */
async function sessionHead(id, detail) {
  try {
    // In one repository's dashboard the session's declined count is that repository's, as its row and list are.
    return (await get(`/api/sessions/${encodeURIComponent(id)}${repositoryFilter().replace(/^&/u, "?")}`)).body;
  } catch (error) {
    if (!detail.loaded || !/answered 404$/u.test(error.message)) throw error;
    dropSession(id);
    return null;
  }
}

/** Stores the head, its gaps and its declined steers, patches its list row, and says whether any of them changed. */
function applySessionHead(detail, body) {
  const before = [detail.head?.eventCount, detail.head?.endedAt, detail.gaps, detail.declined];
  detail.head = body.session;
  detail.gaps = body.gaps;
  detail.declined = body.declined;
  patchSessionRow({ ...body.session, declinedViolations: body.declined.violations });
  return JSON.stringify(before) !== JSON.stringify([body.session.eventCount, body.session.endedAt, body.gaps, body.declined]);
}

/** The newest transcript page on a first load, else the events after the last loaded one; whether any arrived. */
async function loadNewerEvents(id, detail) {
  const page = await eventsPage(id, detail.loaded ? `after=${detail.nextAfter}` : `before=${Number.MAX_SAFE_INTEGER}`);
  if (!detail.loaded) detail.earlier = page.events.length === EVENTS_PAGE;
  detail.loaded = true;
  detail.nextAfter = page.nextAfter;
  if (page.events.length === 0) return false;
  detail.events = detail.events.concat(page.events);
  return true;
}

/**
 * Load earlier: reach one page further back in the selected session. The transcript and the session's violations
 * page back together (`loadedFrom` in `sessions-model.js`): whichever reaches back less far loads its next page.
 */
export async function loadEarlier(id) {
  const detail = data.sessionDetail.get(id);
  if (detail?.loading) await detail.loading.catch(() => {});
  if (detail === undefined || !detail.loaded) return false;
  const slot = data.sessionFindings;
  const oldestViolation = slot.rows.at(-1)?.at ?? Infinity;
  const oldestEvent = detail.earlier ? detail.events[0]?.observedAt ?? -Infinity : -Infinity;
  if (slot.owner === id && slot.next !== null && oldestViolation >= oldestEvent) return loadNextPage("sessionFindings", "violations");
  if (!detail.earlier) return false;
  return sessionLoad(detail, async () => {
    const page = await eventsPage(id, `before=${detail.events[0]?.sequence ?? Number.MAX_SAFE_INTEGER}`);
    detail.earlier = page.events.length === EVENTS_PAGE;
    detail.events = page.events.concat(detail.events);
    return page.events.length > 0;
  });
}

const WEAK = /^(continue|yes|no|ok|okay|go|try again|thanks|thank you|do it|next|y|n)\.?$/i;
const TITLE_MAX = 96;
/**
 * First user prompt with three or more words that is not a bare acknowledgement; its first line, trimmed to a title.
 * Text the coding agent's harness wrote into a prompt (`promptText`) is never the title.
 */
export function titleFromPrompts(texts) {
  const prompts = texts.map(promptText).filter(Boolean);
  const t = prompts.find(u => u.split(/\s+/).length >= 3 && !WEAK.test(u.trim())) || prompts[0];
  if (!t) return null;
  const line = t.trim().split("\n")[0].replace(/\s+/g, " ").trim();
  return line.length > TITLE_MAX ? `${line.slice(0, TITLE_MAX - 1).trimEnd()}…` : line;
}

const titleQueue = [];
let titleWorkers = 0;
const TITLE_WORKERS = 4;
/** sessionId → `eventCount` the current or last lookup covered; a retry waits for new events. */
const titleTried = new Map();

/**
 * The title of a session from its first events (`titleFromPrompts`). A prompt Rerail never received (`captured: false`,
 * a stand-in it recorded in its place) is never the title.
 */
export function titleFromEvents(events) {
  const prompts = events.filter(e => e.kind === "user-prompt" && e.payload?.captured !== false);
  return titleFromPrompts(prompts.map(e => String(e.payload?.text ?? "")).filter(Boolean));
}

/**
 * Titles come from the first user prompts; sessions_list carries none, so they load lazily per visible
 * row. Cached transcripts resolve synchronously, so the caller's `titleOf` sees the result in the same
 * render. A session without a usable prompt stays "Untitled" until it records more events; it is never
 * re-fetched (or re-rendered) just because it rendered again.
 */
export function ensureTitle(session) {
  const id = session.sessionId;
  if (typeof data.titles.get(id) === "string") return;
  const tried = titleTried.get(id);
  if (tried !== undefined && (session.endedAt !== null || session.eventCount <= tried)) return;
  titleTried.set(id, session.eventCount);
  // Only a transcript loaded from its start holds the first prompts; a newer page would name a later one.
  const detail = data.sessionDetail.get(id);
  if (detail?.loaded && !detail.earlier && detail.events.length) { data.titles.set(id, titleFromEvents(detail.events)); return; }
  if (!titleQueue.includes(id)) titleQueue.push(id);
  pumpTitles();
}

function pumpTitles() {
  while (titleWorkers < TITLE_WORKERS && titleQueue.length) {
    const id = titleQueue.shift();
    titleWorkers += 1;
    (async () => {
      try {
        const { body } = await get(`/api/sessions/${encodeURIComponent(id)}/events?after=0&limit=60`);
        const title = titleFromEvents(body.events);
        if (title !== null || data.titles.get(id) === undefined) data.titles.set(id, title);
        onChange();
      } catch { titleTried.delete(id); /* the row keeps "Untitled session" and retries on a later render */ }
      finally { titleWorkers -= 1; pumpTitles(); }
    })();
  }
}

/**
 * What a page can ask a poll for, by name; each loads with the range's `since`. A view declares the names it shows
 * (`needs` in its module) and the poll loads each name once, whoever else asked for it.
 * - `rules`: the repository's rules (`data.rules`, `attachedPacks`).
 * - `packs`: every rule pack installed on this machine, and the scoped checkout's own rules (`data.packs`).
 * - `activity`: each rule's activity in the range and since install (`data.activity`, `activityAll`, their sessions).
 * - `recentSessions`: the range's five most recently active sessions and how many were active in it (`data.recentSessions`).
 * - `findings`: History's shown rule's violations in the range, only its unattributed ones under that filter
 *   (`data.findings`, owner `findingsOwner`); nothing without a rule.
 * - `ruleFindings`: the open rule sheet's violations in the range (`data.ruleFindings`); nothing without one.
 * - `sessions`: the first page of the sessions list (`data.sessions`).
 * - `selectedSession`: the selected session's head, new transcript events and violations; nothing without one.
 * - `mergeAssist`: Merge Assist for the scoped checkout (`data.mergeAssist`), every poll.
 * - `mergeAssistCount`: the same, the sidebar's count of open conflicts: read at a conflict event, a new stream or
 *   scope, else at most every 30 s. Not in a scope's first poll, which the page waits on to draw, so the count never
 *   holds the page up.
 */
const NEEDS = {
  rules: () => loadRules(),
  packs: () => loadPacks(),
  activity: since => [loadActivity(since, "activity"), since === 0 ? false : loadActivity(0, "activityAll")],
  recentSessions: since => loadRecentSessions(since),
  findings: readHistoryRule,
  ruleFindings: since => {
    const ruleId = panelRuleId();
    return ruleId === null ? [] : loadFirstPage("ruleFindings", "violations",
      `/api/violations?since=${since}&ruleId=${encodeURIComponent(ruleId)}&limit=${RULE_FINDINGS_PAGE}${historyFilter()}`, ruleId);
  },
  sessions: () => loadFirstPage("sessions", "sessions", `/api/sessions?limit=${SESSIONS_PAGE}${historyFilter()}`),
  selectedSession: () => (ui.selectedSession ? [loadSession(ui.selectedSession), loadSessionFindings(ui.selectedSession)] : []),
  mergeAssist: () => loadMergeAssist(),
  mergeAssistCount: () => (data.loaded ? loadMergeAssistCount() : false),
};

/** The names of what the page needs now, beyond the shared reads; set once by the page (`setNeeds`). */
let pageNeeds = () => [];

/** Name what each poll loads for a repository in scope: `needs()` returns names from `NEEDS`, in any order, repeats allowed. */
export function setNeeds(needs) {
  pageNeeds = needs;
}

function neededJobs(since, health) {
  const jobs = [];
  for (const name of new Set(pageNeeds())) {
    const load = NEEDS[name];
    if (load === undefined) throw new Error(`No poll need is called "${name}"`);
    if (name === "mergeAssist" || name === "mergeAssistCount") jobs.push(health.then(() => load(since)));
    else jobs.push(...[load(since)].flat());
  }
  return jobs;
}

/** The scoped repository's context (first, when its key is not known yet), then what the page needs. */
async function scopedJobs(since, health) {
  const context = data.repository === null ? [await loadContext()] : [loadContext()];
  return [...context, ...neededJobs(since, health)];
}

async function poll() {
  const since = sinceFor();
  const started = generation;
  try {
    // Every read is under the one `Promise.all` from the start: a context read that fails while the shared reads are
    // still out must not leave their failures unhandled.
    const health = loadHealth();
    const scoped = ui.scope === null ? [] : scopedJobs(since, health).then(jobs => Promise.all(jobs));
    const results = (await Promise.all([loadRepositories(), health, scoped])).flat();
    if (started !== generation) return;
    pollAnswered(results, since);
  } catch (error) {
    if (started === generation) pollFailed(error);
  }
}

/** A poll's reads all answered: the page holds what the daemon had, and the pause is the pace again. */
function pollAnswered(results, since) {
  if (since === 0) { data.activityAll = data.activity; data.activityAllSessions = data.activitySessions; }
  data.updatedAt = Date.now();
  data.disconnected = false;
  data.accessRequired = false;
  data.missing = false;
  data.loaded = true;
  backoff = INTERVAL;
  onChange(results.some(Boolean));
}

/**
 * A poll's read failed with `error`. A repository or checkout the daemon does not know is an answer, not a lost
 * connection: the context or rules read answering 404, not some other read (a session that went away is handled where
 * it is read). Neither is a 401: the daemon is up, and this browser has not opened its link.
 */
function pollFailed(error) {
  data.accessRequired = error.name === "AccessRequired";
  data.missing = !data.accessRequired && /^\/api\/repository(\/rules)?\?.* answered 404$/u.test(error.message);
  data.disconnected = !data.missing && !data.accessRequired;
  data.loaded = data.missing;
  // Only a daemon that did not answer is asked less often. One that refused this browser is asked at the usual pace,
  // so the page that asks to connect it continues soon after `rerail manage` does.
  backoff = data.disconnected ? failedPause() : INTERVAL;
  // A refused browser or an unknown repository is an answer the page shows; only a daemon that did not answer warns.
  if (data.disconnected) console.warn("poll failed", error);
  onChange(data.missing);
}

/**
 * One poll: everything the current view needs, in parallel. A call during a poll joins it and
 * asks for one more afterwards, since what to fetch (the range) may have changed meanwhile. Whoever asked (a change,
 * the person, a retry), the page holds a read out from its start until it answers (`data.readingSince`), so a read
 * that hangs ends Live as a missed poll did.
 */
export async function refresh() {
  if (inFlight) { queued = true; return inFlight; }
  const asked = Date.now();
  data.readingSince = asked;
  accessRead = storedAccess();
  windowRead = sinceFor();
  inFlight = poll();
  try { await inFlight; } finally { inFlight = null; }
  afterRead(asked);
  if (queued) { queued = false; await refresh(); }
}

/**
 * What a read's outcome moves, whatever asked for it: one that failed is tried again at the poll's own pace (`backoff`),
 * as the poll tried it, even while the stream stays open, and so is every read while the page reads at the pace
 * (`atPace`); one that answered holds what the daemon had when it began. A read that answers once the tab hid arms
 * nothing: showing again follows the stream, whose first message reads.
 */
function afterRead(asked) {
  data.readingSince = 0;
  if (!data.disconnected && data.behindSince <= asked) data.behindSince = 0;
  if (hidden()) return;
  if (data.disconnected || atPace) retryLater();
  armGithubRead();
}

/** The tab is in the background: nothing is followed or read until it shows again. */
const hidden = () => typeof document !== "undefined" && document.hidden;

/** A read a change asked for, counted for the pace. */
function changeRead() {
  clearTimeout(paceTimer);
  paceTimer = null;
  lastChangeRead = performance.now();
  void refresh();
}

/**
 * Read again for a change: at once when the last such read began `INTERVAL` ago or more, else at the pace's next tick
 * (`paceOrigin`), so the page reads no more often than the poll did while the daemon keeps changing.
 */
function readSoon() {
  const now = performance.now();
  if (now - lastChangeRead >= INTERVAL) changeRead();
  else paceTimer ??= setTimeout(changeRead, paceOrigin + (Math.floor((now - paceOrigin) / INTERVAL) + 1) * INTERVAL - now);
}

/** This origin's stored capability (`ACCESS_KEY`), or null; a browser that refuses storage has none. */
function storedAccess() {
  try {
    return globalThis.localStorage?.getItem(ACCESS_KEY) ?? null;
  } catch {
    return null;
  }
}

/**
 * A message of the stream: the daemon is alive. Its first, a new token or a conflict event reads again; a beat with
 * nothing new renders, so relative times and the status move as they did with each poll, or retries a failed count.
 */
function onMessage({ event, data: next }, first) {
  data.heardAt = Date.now();
  endPace();
  if (event === "conflicts") mergeAssistCountDue = true;
  if (first) startOver(next);
  else if (asksRead(event, next)) readFor(next);
  else onChange(false);
}

/** A stream's message ends the pace, and the pace's next read with it, unless a read failed: that one is tried again. */
function endPace() {
  if (atPace && !data.disconnected) {
    clearTimeout(retryTimer);
    retryTimer = null;
  }
  atPace = false;
}

/** Read for a message that asked: a new token says the page is behind the daemon until a read begun after it answers. */
function readFor(next) {
  if (next !== token) data.behindSince ||= Date.now();
  token = next;
  readSoon();
}

/**
 * Whether a message asks for a read: a new token, a conflict event, a failed count to try again, or a capability gone or
 * changed since the last read (another tab's change tells this one; this tab's own does not), which the poll found at its
 * next read.
 */
const asksRead = (event, next) =>
  next !== token || event === "conflicts" || mergeAssistCountRetry() || windowMoved() || mergeAssistMoves() || storedAccess() !== accessRead;

/**
 * Whether the activity window the page shows has moved past what the last read asked for: Today at local midnight, a
 * sliding range at its next ten-minute step (`sinceFor`). Nothing commits at that moment, so the first beat past it reads.
 */
const windowMoved = () => windowRead !== null && sinceFor() !== windowRead;

/**
 * gh's states a person changes outside Rerail, by signing in or installing it. Not `unchecked`: Merge Assist is off
 * there and runs no gh, and turning it on is a commit.
 */
const GITHUB_WAITING = new Set(["signed-out", "missing", "unavailable"]);

/** The Merge Assist status the page shows, when it shows the Merge Assist page; else `null`. */
const mergeAssistShown = () => (new Set(pageNeeds()).has("mergeAssist") ? data.mergeAssist : null);

/**
 * Whether the Merge Assist page shows what moves with no commit and no notice: a scan running (its process can end,
 * or go stale, unheard) or gh not ready. Each beat then reads again, as the poll did, until it no longer shows.
 */
function mergeAssistMoves() {
  const status = mergeAssistShown();
  if (status === null) return false;
  return status.scanning || GITHUB_WAITING.has(status.readiness.github.state);
}

let githubTimer = null;

/**
 * While the Merge Assist page shows gh signed in, ask for the status once when the daemon says it reads gh again for
 * one (`githubDueAt`): a sign-out, an expired token or another account then shows as soon as the poll showed it,
 * though nothing commits or tells of it. One wake at that moment, on that page only; at least the pace away, so a
 * reading the daemon has not read again yet costs no more reads than the poll did.
 */
function armGithubRead() {
  clearTimeout(githubTimer);
  githubTimer = null;
  if (mergeAssistShown()?.readiness?.github?.state !== "signed-in" || githubDueAt === null) return;
  const wait = Math.max(INTERVAL, githubDueAt - performance.now());
  githubTimer = setTimeout(() => { githubTimer = null; if (mergeAssistShown() !== null) void refresh(); }, wait);
}

/**
 * A new stream's first message: what changed while none was open is not known, a conflict event included, so read
 * now, the sidebar's count too; the pace starts over.
 */
function startOver(next) {
  clearTimeout(paceTimer);
  paceTimer = null;
  lastChangeRead = -Infinity;
  paceOrigin = performance.now();
  mergeAssistCountDue = true;
  data.behindSince ||= Date.now();
  token = next;
  void refresh();
}

const changesPath = () => {
  if (ui.scope?.checkout !== undefined) return `/api/changes?${new URLSearchParams({ checkout: ui.scope.checkout })}`;
  const repo = data.repository?.repositoryKey ?? ui.scope?.repository;
  return repo === undefined ? "/api/changes" : `/api/changes?${new URLSearchParams({ repository: repo })}`;
};

/**
 * Runs `run` holding one of the browser's free stream slots; `false` at once, nothing run, when none is free. Without
 * Web Locks (a browser without them, or a page that is not a secure context, such as a daemon started with
 * --insecure-http opened by its network address) no tab can count the others, so none holds a stream: each reads at the
 * pace, as every tab did before, and never takes one of the six connections the browser gives the daemon's origin.
 */
async function inStreamSlot(run) {
  const locks = globalThis.navigator?.locks;
  if (locks === undefined) return false;
  for (let slot = 0; slot < STREAM_SLOTS; slot += 1) {
    const held = await locks.request(`rerail-changes-${slot}`, { ifAvailable: true }, async lock => {
      if (lock === null) return false;
      await run();
      return true;
    });
    if (held) return true;
  }
  return false;
}

/** Watch the stream `controller` for two missed beats; `heard` says whether it brought a message yet. */
function watchStall(controller, heard) {
  clearTimeout(stallTimer);
  stallTimer = setTimeout(() => stalled(controller, heard), LIVE_MS);
}

/**
 * The stream `controller` missed two beats: the daemon's loop is stuck, a network dropped the connection unclosed, or
 * something between holds the response until it ends. Another is opened, which reads at its first message. When this
 * one brought none (`heard`), whatever earlier streams did, none may ever come: the page reads at the pace from now on,
 * as it read before the stream, until a message does. One that brought messages reopens without the pace, so a page
 * whose stream delivers never polls.
 */
function stalled(controller, heard) {
  if (stream !== controller) return;
  stream = null;
  controller.abort();
  if (!heard) atPace = true;
  followChanges();
}

/**
 * Follow the change stream while the tab shows, in a free slot; its end, or no free slot, reads once and tries again
 * after `backoff` (the pace while the daemon answers), so a tab without a stream reads as every tab did before.
 */
function followChanges() {
  if (stream !== null || hidden()) return;
  const controller = new AbortController();
  stream = controller;
  let first = true;
  const each = message => { watchStall(controller, true); onMessage(message, first); first = false; };
  watchStall(controller, false);
  // How it ended needs no reading here: the read after it says whether the daemon answers.
  inStreamSlot(() => follow(changesPath(), each, controller.signal)).catch(warnUnlessEnded).then(() => changesEnded(controller));
  keepPace();
}

/** Warns of a stream that failed for any cause but its end here (`AbortError`), a render that threw included. */
function warnUnlessEnded(error) {
  if (error?.name !== "AbortError") console.warn("change stream failed", error);
}

/**
 * The pause after a failed read: doubled, to at most 30 s, once per pause, as the poll's was once per failed poll. Reads
 * that fail within one pause (a stream's first message and its end, read at one moment when the daemon stops) count once.
 */
function failedPause() {
  const now = performance.now();
  if (now - doubledAt < backoff) return backoff;
  doubledAt = now;
  return Math.min(MAX_BACKOFF, backoff * 2);
}

/** A page reading at the pace (`atPace`) starts its reads again when none is out or due, as after the tab was hidden. */
function keepPace() {
  if (atPace && retryTimer === null && inFlight === null) void refresh();
}

/**
 * The stream ended, or found no slot: read once unless the page reads at the pace, which says whether the daemon
 * answers, and try again after `backoff`, which that read's outcome moves for the next time. The retry waits for no
 * read, so a read that never answers cannot keep the stream closed.
 */
function changesEnded(controller) {
  if (stream !== controller) return; // ended from here: the tab hid, the scope changed, or two beats were missed
  stream = null;
  clearTimeout(stallTimer);
  retryLater();
  // A page at the pace reads at the retry, as the poll did, and one with no stream to follow so reads once a pace.
  if (!atPace) void refresh();
}

/**
 * Try again after `backoff`, the poll's own pace (doubling to 30 s while reads fail): read again if the last read
 * failed, as the poll did, since a stream something between holds would not say the daemon is back, and follow a new
 * stream once that read answers; else open the stream again if it is closed, or read if the page reads at the pace. The
 * one retry for a stream that ended, a read that failed and a stream that never brought a message.
 */
function retryLater() {
  clearTimeout(retryTimer);
  retryTimer = setTimeout(() => {
    retryTimer = null;
    if (data.disconnected) void refresh().then(followAnswered);
    else if (stream === null) followChanges();
    else if (atPace) void refresh();
  }, backoff);
}

/** After the retry's read: follow a new stream when it answered and none is open or due (the daemon is back). */
function followAnswered() {
  if (!data.disconnected && stream === null && retryTimer === null) followChanges();
}

/** Stop following and reading until `followChanges` again. */
function endChanges() {
  const open = stream;
  stream = null;
  open?.abort();
  for (const timer of [retryTimer, paceTimer, stallTimer, githubTimer]) clearTimeout(timer);
  retryTimer = paceTimer = stallTimer = githubTimer = null;
}

/**
 * Read now and at the pace, as the poll did when the page opened, showed again or changed scope, and follow the
 * stream, whose first message ends the pace: something between that holds the stream's messages holds its first one
 * too. The read is out before the stream opens, so the stream's look at the pace starts no second one.
 */
function readAndFollow() {
  atPace = true;
  void refresh();
  followChanges();
}

export function startPolling(listener) {
  onChange = listener;
  readAndFollow();
  document.addEventListener("visibilitychange", () => { if (hidden()) endChanges(); else readAndFollow(); });
  // Another tab of this origin stored the capability (the link `rerail manage` opens): read with it now.
  // Outside a browser page (a test's Node) there is no window, as there is no document for `hidden`.
  globalThis.window?.addEventListener("storage", event => { if (event.key === ACCESS_KEY && !hidden()) refreshNow(); });
}

/** A user action that changes what to fetch (view, range, selected session) wants data now. */
export async function refreshNow() {
  await refresh();
}

/**
 * Show another repository (`scope` from `readScope`, or `null` for the page that asks for one): drop everything fetched for the
 * previous one, and read the new one now, through a stream of its own. A response still in flight for the previous
 * scope is discarded.
 */
export function changeScope(scope) {
  generation += 1;
  etags.clear();
  setScope(scope);
  ui.panel = null;
  ui.backToPack = null;
  ui.removeAsk = null;
  ui.removedPacks.clear();
  ui.selectedSession = null;
  ui.sessRule = null;
  ui.mergeDismissing.clear();
  ui.mergeOpen.clear();
  ui.mergeSettings = null;
  ui.mergeSaving = false;
  ui.mergeSwitching = false;
  ui.mergeScanning = false;
  Object.assign(data, {
    repository: null, checkout: null, checkoutBranch: null, shadowedPersonalRules: [], rules: new Map(), attachedPacks: new Map(), rulesAnswered: false,
    packs: [], packsSkipped: [], packsAnswered: false, packsPending: false, missingPacks: new Set(), activity: {}, activityAll: {},
    activitySessions: null, activityAllSessions: null, findings: pagedList(), ruleFindings: pagedList(), sessions: pagedList(),
    sessionFindings: pagedList(), recentSessions: null, recommendations: null, publishedPacks: null, followGitignore: null, loaded: false, missing: false,
    mergeAssist: null, mergeAssistError: null, behindSince: 0,
  });
  mergeAssistRead = { at: 0, loading: null, generation: -1 };
  mergeAssistCountDue = true;
  data.sessionDetail.clear();
  // The stream names the checkout, whose own rules it follows. The new scope's read waits only for one still out for
  // the old scope, as the poll's did, whether the page reads at the pace or the stream's first message is held.
  endChanges();
  token = null;
  readAndFollow();
}
