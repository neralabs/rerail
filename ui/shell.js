/**
 * What every view, the frame and the sheet share: rendering on demand, the toast and clipboard, the theme, rule
 * setting and rule pack writes, the sheet, and navigation (views, repositories and the URL, from `routes.js`). It
 * touches the DOM only when called, so modules that import it load in tests; `app.js` connects it to the render
 * pass and the views (`connectShell`) and starts it (`startRouting`).
 */
import { h, icon } from "./dom.js";
import { failed } from "./format.js";
import { settingWrites } from "./settings-writes.js";
import { attachmentWrites } from "./attachments.js";
import { data, ui, panelRuleId, readScope, setScope, repoName, packById, packRuleOf, isAttached, sessionsPage, repositoriesAnswer, rulesAnswer, packsAnswer } from "./state.js";
import { isWorktreePack } from "./derive.js";
import { refreshNow, changeScope } from "./poll.js";
import { bootRoute, parseRoute, repositoryUrl, urlFor } from "./routes.js";
import { resetPanelScroll } from "./render/panel.js";

/* ---------- the page's render pass ---------- */

const hooks = { render: () => {}, enter: () => {}, afterPoll: () => {} };

/**
 * Connect the shell to the page: `render()` reconciles every surface, `enter(route)` runs the `enter` of the view
 * `route.view` names, `afterPoll()` the current view's `afterPoll`.
 */
export function connectShell(page) {
  Object.assign(hooks, page);
}

let scheduled = false;

/** Batch a render into a microtask; several mutations in one task render once, before paint. */
export function invalidate() {
  if (scheduled) return;
  scheduled = true;
  queueMicrotask(() => { if (scheduled) renderNow(); });
}

/** Render now, for a caller that measures or scrolls what it rendered. */
export function renderNow() {
  scheduled = false;
  hooks.render();
  markCopied();
}

/* ---------- toast, clipboard, theme ----------
 * One toast at a time. A success stays long enough to read, one with an action (Undo) a little longer;
 * a failure stays until it is dismissed with its ✕, so a person who looked away still learns the change did not save. */

const TOAST_MS = 6000;
const ACTION_TOAST_MS = 10000;
/** Messages that report a failure, from the writers that only have one `toast` (`attachments.js`, `settings-writes.js`, `poll.js`). */
const FAILURE = /^(Could not|Couldn’t|Couldn't|Nothing saved)\b/u;
let toastTimer;

/**
 * Show `message`. `error` (default: the message reads as a failure) keeps it until dismissed; `action`
 * (`{ label, act, id }`) adds a button that runs the common or frame action `act` with `data-i` `id`, then hides the toast.
 */
export function toast(message, { error = FAILURE.test(message), action = null } = {}) {
  const el = document.getElementById("toast");
  el.replaceChildren(...[h("span.msg", null, message),
    action === null ? null : h("button.tact", { "data-act": action.act, "data-i": action.id ?? null }, action.label),
    error ? h("button.tx", { "data-act": "toastclose", "aria-label": "Dismiss" }, "✕") : null].filter(Boolean));
  el.classList.toggle("error", error);
  el.setAttribute("aria-live", error ? "assertive" : "polite");
  el.classList.add("show");
  clearTimeout(toastTimer);
  if (!error) toastTimer = setTimeout(hideToast, action === null ? TOAST_MS : ACTION_TOAST_MS);
}

export function hideToast() {
  clearTimeout(toastTimer);
  document.getElementById("toast").classList.remove("show");
}

/**
 * Copy `text`; where the clipboard is blocked, select it in `field` (when given) and copy that. Once copied, the toast
 * says `message`, and `button` (the Copy that was clicked, when given) reads Copied for a moment.
 */
export function copyText(text, { field = null, message = "Copied. Paste it into your coding agent.", button = null } = {}) {
  const ok = () => { toast(message); showCopied(button); };
  const manual = () => {
    if (field) { field.focus(); field.select(); }
    let done = false;
    try { done = document.execCommand("copy"); } catch { /* clipboard blocked; the field is selected */ }
    done ? ok() : toast(field ? "Couldn’t copy. The text is selected; copy it yourself." : `Couldn’t copy. Copy ${text} yourself.`);
  };
  if (navigator.clipboard?.writeText) navigator.clipboard.writeText(text).then(ok, manual); else manual();
}

/*
 * The Copy that copied reads "✓ Copied" for COPIED_MS, where the person is already looking; the toast is at the foot of
 * the window. A render may rebuild or relabel that button meanwhile, so each render marks the buttons with its
 * `data-act` and `data-i` in its region again, and the label the render gave comes back when the moment is over. The
 * region keeps the mark off a twin elsewhere: the update popover's Copy and Overview's banner copy the same command.
 */
const COPIED_MS = 1600;
/** The page's regions, which a render fills but never replaces. */
const REGIONS = "#content, #panel, #updatelayer, #repolayer";
/** The copy shown as done: `{ act, i, region, timer }`, or `null`. */
let copied = null;
/** Each marked button's own content, put back when the moment is over. */
const labels = new WeakMap();

function showCopied(button) {
  if (button === null) return;
  if (copied !== null) { clearTimeout(copied.timer); unmarkCopied(); }
  copied = {
    act: button.dataset.act, i: button.dataset.i ?? null,
    region: button.closest(REGIONS) ?? document, timer: setTimeout(endCopied, COPIED_MS),
  };
  markCopied();
}

function endCopied() {
  unmarkCopied();
  copied = null;
  invalidate(); // a label a render changed meanwhile is put right
}

const copiedButtons = () => (copied === null ? []
  : [...copied.region.querySelectorAll("[data-act]")].filter(b => b.dataset.act === copied.act && (b.dataset.i ?? null) === copied.i));

function markCopied() {
  for (const b of copiedButtons()) {
    if (b.querySelector(":scope > .copied")) continue;
    labels.set(b, [...b.childNodes]);
    b.style.minWidth = `${b.offsetWidth}px`; // a shorter label must not move what sits beside it
    b.replaceChildren(icon("check"), h("span.copied", null, "Copied"));
  }
}

function unmarkCopied() {
  for (const b of copiedButtons()) {
    if (!b.querySelector(":scope > .copied")) continue;
    b.replaceChildren(...(labels.get(b) ?? []));
    b.style.minWidth = "";
  }
}

const THEME_KEY = "rerail-ui-theme";

/** The theme the person chose last ("" follows the system); `index.html` applied it before first paint. */
export function loadTheme() {
  try { ui.theme = localStorage.getItem(THEME_KEY) || ""; } catch { /* storage blocked: the system's */ }
}

/** Show and keep theme `theme`: "", "light" or "dark". */
export function applyTheme(theme) {
  ui.theme = theme;
  if (theme) document.documentElement.dataset.theme = theme; else delete document.documentElement.dataset.theme;
  try { localStorage.setItem(THEME_KEY, theme); } catch { /* private mode: the choice lasts the session */ }
  invalidate();
}

/** A Load more button: run its load, then show what it brought; a failure is a toast naming `what`, the button stays. */
export async function loadMore(load, what) {
  try { await load(); } catch (error) { toast(failed(`Couldn’t load more ${what}`, error)); }
  invalidate();
}

/* ---------- writes ---------- */

/**
 * Who a change belongs to: the repository (Oct 16: no worktree-or-repository choice), also when the URL names a
 * worktree. A change to the worktree's own rules (`packId` the pack of `.rerail/rules`, which no other checkout has)
 * belongs to this worktree. The writers still take an owner, so a test can write as a worktree.
 */
export const changeOwner = packId => {
  const pack = packId === undefined ? undefined : packById(packId);
  return pack !== undefined && isWorktreePack(pack) && data.checkout?.checkoutPath !== undefined ? "checkout" : "repository";
};

/**
 * The page's writes: a rule's or a pack's settings, written as `changeOwner()` (`settings-writes.js`), and rule
 * packs added, removed or kept, in click order (`attachments.js`).
 */
export const writes = { ...settingWrites({ toast, invalidate, owner: changeOwner }), ...attachmentWrites({ toast, invalidate }) };

/* ---------- the sheet ---------- */

/** Open rule `id`'s sheet; `fromPack` is the pack sheet its Back returns to. */
export function openRule(id, fromPack = null) {
  const changed = panelRuleId() !== id;
  if (changed) { ui.askOpen = false; resetPanelScroll(); }
  ui.backToPack = fromPack;
  ui.panel = { kind: "rule", id };
  invalidate();
  // The sheet shows the rule's violations in range, which only an open sheet loads.
  if (changed && data.loaded) refreshNow();
}

/** Open pack `id`'s sheet. */
export function openPack(id) {
  ui.panel = { kind: "pack", id };
  ui.backToPack = null;
  invalidate();
}

export function closePanel() {
  ui.panel = null; ui.askOpen = false; ui.backToPack = null; ui.removeAsk = null;
  invalidate();
}

/* ---------- navigation ---------- */

/** What a route can carry within its view, each of which runs the view's `enter(route)` again. */
const CARRIED = ["filterRule", "outcome", "attribution", "session", "sessionFilter", "conflict", "section"];

/** Whether `route` leaves the view shown: another view, or another pack's page. */
const leavesView = route => route.view !== ui.view || (route.view === "pack" && route.pack !== ui.pack);

/** Switch to `route`'s view: close the sheet, forget what the catalog removed when leaving it, and start at the top. */
function moveTo(route) {
  pendingSession = null;
  closePanel();
  if (ui.view === "packs") ui.removedPacks.clear();
  ui.view = route.view;
  ui.pack = route.view === "pack" ? route.pack : null;
  ui.removeAsk = null;
  window.scrollTo(0, 0);
}

/**
 * Another view closes the sheet and polls now. Within a view, a dashboard action applies a selection it carries.
 * An address change also applies a bare route: leaving out a filter can ask the view to reset it.
 * A conflict link polls even within Merge Assist because the conflict needs a fresh status read.
 */
export function go(route, enterSameView = CARRIED.some(key => route[key] !== undefined)) {
  const moved = leavesView(route);
  if (moved) moveTo(route);
  if (moved || enterSameView) enterWhenReady(route);
  invalidate();
  if (moved || route.conflict !== undefined) refreshNow();
}

/** A requested session and filter, kept until the scoped Sessions list has answered. */
let pendingSession = null;

function enterWhenReady(route) {
  pendingSession = route.session !== undefined && sessionsPage() === null ? route : null;
  if (pendingSession === null) hooks.enter(route);
}
/** A `#rule/<id>` link, checked once the first rules list is in. */
let pendingRule = null;

/** The address the page last applied, including the session query. A render owns only that address. */
let appliedUrl = null;

const ownsUrl = () => location.href === appliedUrl?.href;

/** Replace the current entry without claiming a navigation that still has an event to deliver. */
function replaceUrl(href) {
  const owned = ownsUrl();
  history.replaceState(null, "", href);
  if (owned) appliedUrl = new URL(location.href);
}

/** Mirror the page into the current entry, without writing a selection into an address not yet applied. */
export function syncUrl() {
  if (pendingSession !== null || !ownsUrl()) return;
  const route = {
    view: ui.view, pack: ui.pack ?? undefined, filterRule: ui.actRule ?? undefined, outcome: ui.histOutcome, attribution: ui.histAttribution ?? undefined,
    sessionFilter: ui.sessFilter, rule: panelRuleId() ?? undefined,
  };
  const href = urlFor(location.href, route, ui.view === "sessions" ? ui.selectedSession : null);
  if (href !== location.href) replaceUrl(href);
}

/** What belongs to one repository's page: its banners, History filters and open sheet. */
function resetRepositoryView() {
  ui.welcomeDismissed = false;
  ui.actRule = null;
  ui.histOutcome = "all";
  ui.histAttribution = null;
  pendingRule = null;
  closePanel();
}

/** Show repository `key`'s Overview, or with `null` the page that asks for a repository, as a new history entry. */
export function showRepository(key) {
  history.pushState(null, "", repositoryUrl(location.href, key));
  appliedUrl = new URL(location.href);
  pendingSession = null;
  resetRepositoryView();
  ui.view = "overview";
  ui.pack = null;
  changeScope(readScope(location.search));
  invalidate();
  window.scrollTo(0, 0);
}

function checkRule(id) {
  if (data.rules.has(id)) return;
  if (panelRuleId() === id) closePanel();
  const pack = packRuleOf(id)?.pack;
  if (pack && !isAttached(pack)) toast(`${pack.name} pack is not added.`, { action: { label: "Open pack", act: "viewpack", id: pack.id } });
  else toast(`${id} isn’t a rule in ${repoName() || "this repo"}.`);
}

/** A route's rule link: its sheet, checked against the rules once they are in; a route without one closes a rule sheet. */
function applyRule(route) {
  pendingRule = route.rule ?? null;
  if (pendingRule !== null) {
    openRule(pendingRule);
    checkPendingRule();
  } else if (panelRuleId() !== null) closePanel();
}

function checkPendingRule() {
  const rules = rulesAnswer();
  if (pendingRule === null || rules === null) return;
  if (!rules.has(pendingRule) && packsAnswer() === null) return;
  const id = pendingRule;
  pendingRule = null;
  if (panelRuleId() === id) checkRule(id);
}

function applyRoute(route) {
  if (route.view !== null) go(route, true);
  applyRule(route);
}

function onHashChange() {
  if (ownsUrl()) return;
  appliedUrl = new URL(location.href);
  const route = parseRoute(appliedUrl.hash);
  // A new Sessions filter changes the fragment, not the session named in the query.
  const session = pendingSession !== null && route.view === "sessions"
    ? appliedUrl.searchParams.get("sessionId") : null;
  applyRoute(session ? { ...route, session } : route);
}

const sameScope = scope => scope?.repository === ui.scope?.repository && scope?.checkout === ui.scope?.checkout;

function restoreRepository(scope, route) {
  resetRepositoryView();
  ui.view = route.view;
  ui.pack = route.pack ?? null;
  changeScope(scope);
  enterWhenReady(route);
  applyRule(route);
  invalidate();
}

/** A fragment link changes the hash alone; traversal can also change the session query in the same checkout. */
function onPopState() {
  if (ownsUrl()) return;
  const scope = readScope(location.search);
  const same = sameScope(scope);
  if (same && location.search === appliedUrl.search) return; // The fragment listener handles a hash-only change.
  appliedUrl = new URL(location.href);
  const route = bootRoute(appliedUrl.search, appliedUrl.hash);
  if (same) applyRoute(route);
  else restoreRepository(scope, route);
}

/**
 * The URL names no repository and Rerail has seen exactly one: show it. A coding agent always opens the dashboard
 * on a repository; a plain browser or bookmark does not, and with one repository there is nothing to ask. The URL is
 * replaced, not pushed, so Back leaves the page rather than landing on the bare URL to be picked again; the hash's
 * view and rule link are kept. `true` when it switched (its poll is on its way).
 */
function adoptOnlyRepository() {
  const repositories = repositoriesAnswer();
  if (ui.scope !== null || repositories?.length !== 1) return false;
  const url = new URL(location.href);
  // Unlike picking a different repository, adoption fills in the scope without changing the link.
  url.searchParams.set("repository", repositories[0].repositoryKey);
  replaceUrl(url.href);
  const route = bootRoute(url.search, url.hash);
  changeScope(readScope(url.search));
  enterWhenReady({ ...route, view: ui.view });
  applyRule(route);
  return true;
}

/** The deep links waiting on the first lists: a rule link is checked, a session link entered; else the view's `afterPoll`. */
function applyPendingLinks() {
  checkPendingRule();
  if (pendingSession === null) {
    if (data.loaded) hooks.afterPoll();
  } else if (sessionsPage() !== null) {
    enterWhenReady(pendingSession);
  }
}

/** After each poll: the only repository is adopted; deep links apply once the first lists are in; then the view's `afterPoll`. */
export function afterPoll() {
  invalidate();
  if (data.accessRequired || data.missing || adoptOnlyRepository() || ui.scope === null) return;
  applyPendingLinks();
}

/** Fix the scope and view from the URL before the first render, so a deep link never flashes Overview; then follow it. */
export function startRouting() {
  setScope(readScope(location.search));
  appliedUrl = new URL(location.href);
  const route = bootRoute(appliedUrl.search, appliedUrl.hash);
  ui.view = route.view;
  ui.pack = route.pack ?? null;
  if (route.rule !== undefined && ui.scope !== null) { ui.panel = { kind: "rule", id: route.rule }; pendingRule = route.rule; }
  // A session link is entered once the first sessions list is in, so a missing session can fall back.
  enterWhenReady(route);
  window.addEventListener("popstate", onPopState);
  window.addEventListener("hashchange", onHashChange);
  invalidate();
}
