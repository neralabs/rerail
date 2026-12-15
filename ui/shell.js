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
import { data, ui, panelRuleId, readScope, setScope, repoName, packById, packRuleOf, isAttached } from "./state.js";
import { isWorktreePack } from "./derive.js";
import { refreshNow, changeScope } from "./poll.js";
import { bootRoute, checkoutUrl, parseRoute, repositoryUrl, urlFor } from "./routes.js";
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

/** Whether `route` leaves the view shown: another view, or another pack's or language's page. */
const leavesView = route => route.view !== ui.view || (route.view === "pack" && route.pack !== ui.pack)
  || (route.view === "language" && route.language !== ui.language);

/** Switch to `route`'s view: close the sheet, forget what the catalog removed when leaving it, and start at the top. */
function moveTo(route) {
  closePanel();
  if (ui.view === "packs") ui.removedPacks.clear();
  ui.view = route.view;
  ui.pack = route.view === "pack" ? route.pack : null;
  ui.language = route.view === "language" ? route.language : null;
  ui.removeAsk = null;
  window.scrollTo(0, 0);
}

/**
 * Show `route` (`routes.js`; `view` set): another view closes the sheet and polls for the new view's data now; leaving
 * the catalog forgets the packs it removed. The view's `enter(route)` runs when it is entered, and again when the
 * route carries a History rule or chip, a session, a Merge Assist conflict, or a Settings section. A conflict link polls now on Merge
 * Assist's page too: the page brings the conflict into view only from a status read after the link.
 */
export function go(route) {
  const moved = leavesView(route);
  if (moved) moveTo(route);
  if (moved || CARRIED.some(key => route[key] !== undefined)) hooks.enter(route);
  invalidate();
  if (moved || route.conflict !== undefined) refreshNow();
}

/** `sessionId` from the boot URL, entered once the first poll is in; `null` once consumed. */
let pendingSession = null;
/** A `#rule/<id>` link, checked once the first rules list is in. */
let pendingRule = null;

/** Mirror the page into the URL (`replaceState`): the view, its pack, language, rule or chip, the open rule sheet and the selected session. */
export function syncUrl() {
  if (pendingSession !== null) return; // the deep link is still to be applied; a render must not overwrite it
  const route = {
    view: ui.view, pack: ui.pack ?? undefined, language: ui.language ?? undefined, filterRule: ui.actRule ?? undefined, outcome: ui.histOutcome, attribution: ui.histAttribution ?? undefined,
    sessionFilter: ui.sessFilter, rule: panelRuleId() ?? undefined,
  };
  const href = urlFor(location.href, route, ui.view === "sessions" ? ui.selectedSession : null);
  if (href !== location.href) history.replaceState(null, "", href);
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

/**
 * Show repository `key`'s Overview, scoped to its checkout at `checkout` when given, or with `null` the page that asks
 * for a repository, as a new history entry.
 */
export function showRepository(key, checkout = null) {
  history.pushState(null, "", checkout === null ? repositoryUrl(location.href, key) : checkoutUrl(location.href, key, checkout));
  pendingSession = null;
  resetRepositoryView();
  ui.view = "overview";
  ui.pack = null;
  ui.language = null;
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
  if (route.rule !== undefined) {
    openRule(route.rule);
    pendingRule = data.loaded ? null : route.rule;
    if (data.loaded) checkRule(route.rule);
  } else if (panelRuleId() !== null) closePanel();
}

function applyRoute(route) {
  if (route.view !== null) go(route);
  applyRule(route);
}

/** Back and forward between repositories: the URL's scope, when it differs from the page's, with its view and rule link. */
function onPopState() {
  const scope = readScope(location.search);
  if (scope?.repository === ui.scope?.repository && scope?.checkout === ui.scope?.checkout) return;
  resetRepositoryView();
  const route = parseRoute(location.hash);
  ui.view = route.view ?? "overview";
  ui.pack = route.pack ?? null;
  ui.language = route.language ?? null;
  changeScope(scope);
  hooks.enter({ ...route, view: ui.view });
  applyRule(route);
  invalidate();
}

/**
 * The URL names no repository and Rerail has seen exactly one: show it. A coding agent always opens the dashboard
 * on a repository; a plain browser or bookmark does not, and with one repository there is nothing to ask. The URL is
 * replaced, not pushed, so Back leaves the page rather than landing on the bare URL to be picked again; the hash's
 * view and rule link are kept. `true` when it switched (its poll is on its way).
 */
function adoptOnlyRepository() {
  if (ui.scope !== null || !data.loaded || data.repositories.length !== 1) return false;
  const url = new URL(repositoryUrl(location.href, data.repositories[0].repositoryKey));
  if (location.hash !== "") url.hash = location.hash;
  history.replaceState(null, "", url.href);
  const route = parseRoute(location.hash);
  changeScope(readScope(location.search));
  hooks.enter({ ...route, view: ui.view });
  applyRule(route);
  return true;
}

/** The deep links waiting on the first lists: a rule link is checked, a session link entered; else the view's `afterPoll`. */
function applyPendingLinks() {
  if (pendingRule !== null) { const id = pendingRule; pendingRule = null; checkRule(id); }
  if (pendingSession === null) { hooks.afterPoll(); return; }
  const session = pendingSession;
  pendingSession = null;
  if (ui.view === "sessions") hooks.enter({ view: "sessions", session });
}

/** After each poll: the only repository is adopted; deep links apply once the first lists are in; then the view's `afterPoll`. */
export function afterPoll() {
  invalidate();
  if (adoptOnlyRepository() || !data.loaded || ui.scope === null || data.missing) return;
  applyPendingLinks();
}

/** Fix the scope and view from the URL before the first render, so a deep link never flashes Overview; then follow it. */
export function startRouting() {
  setScope(readScope(location.search));
  const route = bootRoute(location.search, location.hash);
  ui.view = route.view;
  ui.pack = route.pack ?? null;
  ui.language = route.language ?? null;
  if (route.rule !== undefined && ui.scope !== null) { ui.panel = { kind: "rule", id: route.rule }; pendingRule = route.rule; }
  // A session link is entered once the first sessions list is in, so a missing session can fall back.
  if (route.session !== undefined) pendingSession = route.session; else hooks.enter(route);
  window.addEventListener("popstate", onPopState);
  // A render can replace the address before the browser delivers the hash change.
  window.addEventListener("hashchange", event => applyRoute(parseRoute(new URL(event.newURL).hash)));
  invalidate();
}
