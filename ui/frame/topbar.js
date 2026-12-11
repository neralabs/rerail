/**
 * The top bar, over the sidebar and content and above the sheet, so nothing in it moves when the sheet opens: the
 * sidebar toggle, the wordmark, the repository the page shows (a pill; with a chevron and a menu only when there is
 * another repository, or another checkout of this one, to choose), and the status, with the version, "Pre-release"
 * while it is one, and, while a newer one is out, "Update available" and its popover. The theme is in Settings → General.
 */
import { h, setAttr, setText, setContent, icon } from "../dom.js";
import { data, ui, repoName, stateHere } from "../state.js";
import { invalidate, showRepository } from "../shell.js";
import { get } from "../api.js";
import { LIVE_MS } from "../poll.js";
import { availableRelease, preReleaseNote, promotedNote, releaseHeadline } from "../settings-model.js";
import { repoOption, repoHint, checkoutRows, checkoutOption } from "../render/repos.js";
import { AGENT_UPDATE_COMMAND, updateCopyButton, updateDetailsLink } from "../render/command.js";

const $ = id => document.getElementById(id);

/* ---------- status ----------
 * One indicator for the daemon and this repo: "Live" while the daemon's change stream comes in, "Updated
 * 3 min ago" when the page has fallen behind (a hidden tab, a daemon that stopped answering), amber when Rerail is not on here or the
 * page is reconnecting, red once the daemon has not answered for a while or reports its model broken (the file at
 * fault named). The repo is in the pill beside the wordmark and the install date in Settings: the bar keeps only the
 * dot and how fresh the data is. */

const DOWN_AFTER_MS = 30_000;
const MINUTE = 60_000;

/** "just now", "3 min ago", "2h ago", "4d ago". */
function updatedAgo(at) {
  const min = Math.max(0, Math.round((Date.now() - at) / MINUTE));
  if (min < 1) return "just now";
  if (min < 60) return `${min} min ago`;
  if (min < 1440) return `${Math.round(min / 60)}h ago`;
  return `${Math.round(min / 1440)}d ago`;
}

/** When the daemon was last heard: a poll's answer, or a message of its change stream. */
const heardAt = () => Math.max(data.updatedAt, data.heardAt);
/**
 * Until when the page is known to show what the daemon holds: the moment it learned of something it has not read yet,
 * or started a read that has not answered, whichever came first; else when the daemon was last heard. A read that
 * hangs while the daemon beats leaves the page behind from then on, whoever asked for it.
 */
const currentAt = () => earliest(data.behindSince, data.readingSince) || heardAt();

/** The earliest of `moments` that is set (not 0), or 0 when none is. */
function earliest(...moments) {
  const set = moments.filter(at => at > 0);
  return set.length === 0 ? 0 : Math.min(...set);
}

/* Labels stay short and leave out the repo (it is in the pill); the tooltip says what is known and what to do. Any
 * failed poll that is not the repository's 404 counts as disconnected, so the words claim only that the daemon did not
 * answer, not why. Only running sessions lose steering: the hook that starts a session may start the daemon. Each
 * reading below says the status, or `null` when its state does not hold; the first that holds is the status. */

/** Before the first answer, or a browser without the dashboard's capability. */
function linkStatus() {
  if (!data.loaded && !data.disconnected && !data.accessRequired) return { cls: "", text: "Connecting…", title: `Waiting for the local daemon at ${location.origin}.` };
  if (!data.accessRequired) return null;
  return { cls: "down", text: "Needs the dashboard link",
    title: `${location.origin} answers only a browser that has opened its dashboard link once. Run rerail manage, or rerail daemon start --open, on this computer.` };
}

/** The last read failed: reconnecting for a moment, then not responding. */
function daemonStatus() {
  if (!data.disconnected) return null;
  const at = heardAt();
  if (at && Date.now() - at <= DOWN_AFTER_MS) {
    const shown = data.updatedAt ? updatedAgo(data.updatedAt) : "never";
    return { cls: "warn", text: "Reconnecting…", title: `The last refresh failed. Showing data from ${shown}; retrying.` };
  }
  const since = at ? ` since ${new Date(at).toLocaleTimeString()}` : "";
  return { cls: "down", text: "Daemon not responding",
    title: `No answer from ${location.origin}${since}. Running sessions aren't steered until it's back; a new session starts it, or run rerail daemon start.` };
}

/** A model whose files do not match its manifest fails every session's attach, whichever repo the page shows. */
function modelStatus() {
  const model = data.health?.model;
  if (!model || model.ok) return null;
  return { cls: "down", text: `Model: ${model.message}`,
    title: "The engine's model files do not match model/manifest.json, so no session can attach. Reinstall Rerail, or in a source checkout run git lfs install && git lfs pull and rebuild; then run rerail daemon stop and rerail daemon start." };
}

/** The repository the page shows: none picked, unknown, not set up or stopped. */
function repoStatus() {
  if (ui.scope === null) return { cls: "", dot: false, text: "No repo selected", title: "Open the dashboard from a session, or pick a repo." };
  if (data.missing) return { cls: "warn", text: "Repo not found", title: "The daemon has no record of this checkout. Run /rerail-start in a session there, or pick another repo." };
  if (data.checkout?.idRefused) {
    return { cls: "warn", text: "Clone id unreadable", title: data.checkout.idRefused };
  }
  if (data.repository?.setUp === false) {
    return { cls: "warn", text: "Not set up", title: "No rule packs chosen, so no rules run here. Run /rerail-start in a session here." };
  }
  if (stateHere() !== "stopped") return null;
  return { cls: "warn", text: "Stopped", title: "No rules run here, and nothing is logged. Start it from Overview or Settings, or run /rerail-start." };
}

/** Live while the page held what the daemon had within two beats, else how old the data is. */
function freshStatus() {
  const at = currentAt();
  if (Date.now() - at < LIVE_MS) return { cls: "", text: "Live", title: `Connected to daemon${data.health ? ` ${data.health.version}` : ""} · up to date.` };
  return { cls: "", text: `Updated ${at ? updatedAgo(at) : "never"}`, title: `Last refreshed ${new Date(at).toLocaleString()}. Refreshing pauses while the tab is hidden.` };
}

const STATUS_READINGS = [linkStatus, daemonStatus, modelStatus, repoStatus, freshStatus];

function status() {
  for (const reading of STATUS_READINGS) {
    const said = reading();
    if (said !== null) return said;
  }
  return null;
}

/**
 * How long until the status reads otherwise with nothing new from the daemon: Live ends two missed beats after the last
 * message, Reconnecting turns red, an age moves to its next minute; `null` when time alone does not change it.
 */
function untilStatusMoves(s) {
  if (s.text === "Live") return LIVE_MS - (Date.now() - currentAt());
  if (data.disconnected && s.cls === "warn") return DOWN_AFTER_MS - (Date.now() - heardAt());
  return s.text.startsWith("Updated ") && currentAt() ? untilNextMinute(Date.now() - currentAt()) : null;
}

/** From `age` until `updatedAgo` reads another minute (it rounds to the nearest). */
const untilNextMinute = age => (Math.floor(age / MINUTE + 0.5) + 0.5) * MINUTE - age;

let statusTimer = null;

/**
 * The status pill, drawn with each render; between renders it is drawn again once, when time alone would change it
 * (`untilStatusMoves`), since the page renders only when the daemon says something.
 */
export function renderStatus() {
  const s = status(), el = $("status");
  setAttr(el, "class", `status${s.cls ? ` ${s.cls}` : ""}`);
  setAttr(el.querySelector(".dot"), "hidden", s.dot === false);
  setText($("statusText"), s.text);
  setAttr(el, "title", s.title || null);
  clearTimeout(statusTimer);
  const wait = untilStatusMoves(s);
  statusTimer = wait === null ? null : setTimeout(renderStatus, Math.max(0, wait) + 1);
  renderVersion(el);
}

/**
 * The version of Rerail on this computer, "v0.2.0" in quiet text at the start of the status, whatever the status's
 * colour; it opens Settings at About Rerail, where the release notes and how to update are. A pre-release (a `next`
 * install, `preReleaseNote`) says "Pre-release" beside it, in Steer's amber. While a bare `rerail update` would move it to
 * a release (`availableRelease`), a small "Update available" beside it opens a popover with the command that updates
 * Rerail, until Rerail is updated.
 */
function renderVersion(statusEl) {
  const version = data.health?.version ?? null;
  if (version === null) { statusEl.querySelector(".verwrap")?.remove(); return; }
  const latest = availableRelease(data.health), pre = preReleaseNote(data.health), el = versionSlot(statusEl);
  const key = JSON.stringify([version, latest, pre]);
  if (el.dataset.key === key) return;
  el.dataset.key = key;
  el.replaceChildren(...versionButtons(version, latest, pre));
}

/** The version's place at the start of the status, made the first time there is a version. */
function versionSlot(statusEl) {
  let el = statusEl.querySelector(".verwrap");
  if (!el) { el = h("span.verwrap"); statusEl.prepend(el); }
  return el;
}

function versionButtons(version, latest, pre) {
  const ver = h("button.ver", { "data-act": "nav", "data-i": "settings?section=about", title: `Rerail ${version}, on this computer. Open Settings to see how to update.` }, `v${version}`);
  const tag = pre === null ? [] : [h("span.vpre", { title: pre }, "Pre-release")];
  if (latest === null) return [ver, ...tag];
  return [ver, ...tag, h("button.vnew", { "data-act": "updatepop", "aria-haspopup": "dialog", "aria-expanded": String(updateOpen), title: releaseHeadline(data.health, latest) }, "Update available")];
}

/* ---------- the update popover ----------
 * "Update available" opens a small popover under it, at page level (`#updatelayer`) like the repository menu: the
 * command to paste into a coding agent's session, Copy, and Details in Settings. A click opens it, not a hover, so it
 * stays open to reach Copy and works from the keyboard. Copy leaves it open, reading Copied; a click outside it, Esc,
 * or the link closes it. */

let updateOpen = false;
/** Copy takes the focus once the popover has drawn, when it has just opened. */
let focusCopy = false;

/** The "Update available" chip, while a release is available (`availableRelease`). */
const updateChip = () => (availableRelease(data.health) === null ? null : document.querySelector("#status .vnew"));

function renderUpdatePop() {
  const layer = $("updatelayer"), chip = updateChip();
  if (chip === null) updateOpen = false;
  else setAttr(chip, "aria-expanded", String(updateOpen));
  if (!updateOpen) { setContent(layer, "", () => null); return; }
  const latest = availableRelease(data.health);
  setContent(layer, latest, () => updatePopover(latest));
  placeUnder(layer.firstChild, chip);
  if (focusCopy) { focusCopy = false; layer.querySelector(".btn").focus({ preventScroll: true }); }
}

function updatePopover(latest) {
  const headline = releaseHeadline(data.health, latest), promoted = promotedNote(data.health, latest);
  return h("div.updpop", { role: "dialog", "aria-label": headline },
    h("b", null, headline),
    h("div.updrow", null, h("div.updcmd", null, h("code", null, AGENT_UPDATE_COMMAND)), updateCopyButton("button.btn.sm.solid", "Copy")),
    h("p", null, `Paste it into a session with your coding agent. ${promoted === null ? "" : `${promoted} `}Your rule packs update too.`),
    updateDetailsLink());
}

/** The popover hangs under the chip, its right edge on the chip's. */
function placeUnder(pop, chip) {
  const at = chip.getBoundingClientRect();
  pop.style.top = `${Math.round(at.bottom) + 6}px`;
  pop.style.right = `${Math.max(12, Math.round(document.documentElement.clientWidth - at.right))}px`;
}

/** Whether the update popover is open (it follows the chip on resize). */
export const updatePopOpen = () => updateOpen;

/** A click that leaves the popover open: on its chip (which toggles it), or in it but not on the link. */
function keepsUpdatePop(target) {
  if (!(target instanceof Element)) return false;
  if (target.closest("#status .vnew")) return true;
  return target.closest(".updpop") !== null && target.closest("[data-act]:not([data-act=cmdcopy])") === null;
}

/** Close the update popover after a click anywhere it does not stay open for; `true` when it was open. */
export function closeUpdatePop(target) {
  if (!updateOpen || keepsUpdatePop(target)) return false;
  updateOpen = false;
  invalidate();
  return true;
}

/** Esc: close the popover and give the focus back to its chip; `true` when it was open. */
export function escapeUpdatePop() {
  if (!closeUpdatePop(null)) return false;
  updateChip()?.focus();
  return true;
}

/* ---------- the repository and its menu ----------
 * Each repository with more than one checkout has an expander beside it that opens its checkouts under it: the
 * repository's row picks the whole repository, a checkout's row the page scoped to that checkout. A list is read when
 * it opens, each time it opens, never in the poll (the daemon reads every checkout's folder and branch); one list is
 * open at a time. Opening the menu on a page scoped to a checkout opens that repository's list, so the check shows. */

let menuOpen = false;
/** The open checkout list: repository `key`, its `checkouts` once read (`null` until then), the read's `error` text. */
let checkoutList = null;

/** A repository whose checkouts the menu can list: it has more than one accepted checkout on disk. */
const hasCheckouts = repo => repo !== undefined && (repo.activeCheckoutCount ?? repo.checkoutCount) > 1;
/** The repository the page shows, as the list of repositories has it; `undefined` before its context loads. */
const shownRepo = () => data.repositories.find(repo => repo.repositoryKey === data.repository?.repositoryKey);

/** The menu has a choice: another repository to switch to, or another checkout of the one shown. */
const switchable = () => data.repositories.length > (ui.scope === null ? 0 : 1) || hasCheckouts(shownRepo());

/** Read repository `key`'s checkouts into a newly open list; the page draws it again when the read lands, if it is still open. */
function openCheckouts(key) {
  const list = { key, checkouts: null, error: null };
  checkoutList = list;
  get(`/api/repository/checkouts?repository=${encodeURIComponent(key)}`).then(
    ({ body }) => { list.checkouts = body.checkouts; },
    error => { list.error = error.apiMessage ?? error.message; },
  ).then(() => { if (checkoutList === list) invalidate(); });
}

function setMenuOpen(open) {
  menuOpen = open;
  checkoutList = null;
  const shown = shownRepo();
  if (open && ui.scope?.checkout !== undefined && hasCheckouts(shown)) openCheckouts(shown.repositoryKey);
}

/** The name the bar shows: the repository's, its key or path until its context loads, "Pick a repo" without one. */
function repoLabel() {
  if (ui.scope === null) return "Pick a repo";
  return repoName() || ui.scope.repository || ui.scope.checkout;
}

/** The last folder name of `path`, for the checkout chip beside the repository name in the top-bar pill. */
const checkoutFolderName = path => path.split(/[\\/]/u).filter(Boolean).pop() ?? path;

/** The checkout name shown beside the repo name in the pill: only when scoped to a checkout of a multi-checkout repo. */
function checkoutLabel() {
  if (ui.scope?.checkout === undefined || !hasCheckouts(shownRepo())) return null;
  return checkoutFolderName(ui.scope.checkout);
}

function renderRepoPick() {
  const el = $("repopick"), label = repoLabel(), checkout = checkoutLabel(), can = switchable();
  if (!can && menuOpen) setMenuOpen(false);
  const parts = [h("b", null, label), ...(checkout === null ? [] : [h("span.rchk", null, `/ ${checkout}`)])];
  setContent(el, JSON.stringify([label, checkout, ui.scope === null, can, menuOpen, data.repository?.repositoryKey]), () => (can
    ? h(`button.repopill${ui.scope === null ? ".none" : ""}`, { "data-act": "repomenu", "aria-haspopup": "dialog", "aria-expanded": String(menuOpen), title: checkout === null ? "Switch repo or checkout" : `${label} · ${ui.scope.checkout}` },
      ...parts, icon("caret", 11))
    : h(`span.repopill.static${ui.scope === null ? ".none" : ""}`, { title: data.repository?.repositoryKey ?? null }, ...parts)));
  renderRepoMenu(el.firstChild);
}

/**
 * A repository in the menu: its option, which picks the whole repository (checked while the page shows it unscoped),
 * the expander of its checkouts when it has several, and the open list under it.
 */
function repoItem(repo, current) {
  const shown = repo.repositoryKey === current, open = checkoutList?.key === repo.repositoryKey;
  const option = repoOption(repo, shown && ui.scope?.checkout === undefined);
  if (!hasCheckouts(repo)) return option;
  return [
    h("div.repoitem", { role: "none" }, option,
      h("button.rexpand", { "data-act": "repocheckouts", "data-i": repo.repositoryKey, "aria-expanded": String(open), "aria-label": `${repo.name} checkouts`, title: open ? "Hide checkouts" : "Show checkouts" },
        icon("caret", 12))),
    open ? checkoutGroup(repo) : null,
  ];
}

/** The open list of `repo`'s checkouts: "Loading…" while it reads, the error when the read failed, else an option each. */
function checkoutGroup(repo) {
  const { checkouts, error } = checkoutList;
  return h("div.rcheckouts", { role: "group", "aria-label": `${repo.name} checkouts` },
    error !== null ? h("p.rnote.err", null, error)
      : checkouts === null ? h("p.rnote", null, "Loading…")
        : checkoutRows(checkouts, ui.scope?.checkout ?? null).map(row => checkoutOption(repo.repositoryKey, row)));
}

/** The menu's focused control as `[act, i]`, so the focus stays on it when the menu draws anew (a list opens or lands). */
function menuFocus(layer) {
  const el = document.activeElement;
  return el !== null && layer.contains(el) && el.dataset.act !== undefined ? [el.dataset.act, el.dataset.i] : null;
}

/** The menu renders at page level (`#repolayer`), under the pill, so the bar's own surface never clips it. */
function renderRepoMenu(pill) {
  const layer = $("repolayer");
  if (!menuOpen) { setContent(layer, "", () => null); return; }
  const current = data.repository?.repositoryKey, focus = menuFocus(layer);
  setContent(layer, JSON.stringify([data.repositories, current, ui.scope?.checkout, checkoutList]), () => h("div.repomenu", { role: "dialog", "aria-label": "Repos" },
    h("div.rmenulist", { role: "listbox", "aria-label": "Repositories and checkouts" },
      data.repositories.map(repo => repoItem(repo, current))),
    h("p.sub", null, repoHint())));
  if (focus !== null && !layer.contains(document.activeElement)) {
    [...layer.querySelectorAll("[data-act]")].find(el => el.dataset.act === focus[0] && el.dataset.i === focus[1])?.focus({ preventScroll: true });
  }
  const at = pill.getBoundingClientRect(), menu = layer.firstChild;
  menu.style.left = `${Math.round(at.left)}px`;
  menu.style.top = `${Math.round(at.bottom) + 6}px`;
}

/** Whether the repository menu is open (it follows the pill on scroll and resize). */
export const repoMenuOpen = () => menuOpen;

/** A click that leaves the menu open: on its pill (which toggles it), or in it but not on a repository or checkout. */
const keepsRepoMenu = target => Boolean(target?.closest?.(".repopill") || (target?.closest?.(".repomenu") && !target.closest("[role=option]")));

/** Close the repository menu after a click anywhere it does not stay open for; `true` when it was open. */
export function closeRepoMenu(target) {
  if (!menuOpen || keepsRepoMenu(target)) return false;
  setMenuOpen(false);
  invalidate();
  return true;
}

/* ---------- the sidebar toggle ----------
 * Far left of the bar, icon only, the words in its tooltip; the choice is kept on this computer and applied before
 * first paint (`index.html`), as `html[data-nav="hidden"]`. */

const NAV_KEY = "rerail-nav-hidden";
const navHidden = () => document.documentElement.dataset.nav === "hidden";

function toggleNav() {
  const hide = !navHidden();
  if (hide) document.documentElement.dataset.nav = "hidden"; else delete document.documentElement.dataset.nav;
  try { localStorage.setItem(NAV_KEY, hide ? "1" : "0"); } catch { /* private mode: the choice lasts the session */ }
  invalidate();
}

function renderNavToggle() {
  const b = $("navToggle"), hidden = navHidden();
  setAttr(b, "aria-pressed", String(!hidden));
  setAttr(b, "title", hidden ? "Show the menu" : "Hide the menu");
  setText(b.querySelector(".lbl"), hidden ? "Show menu" : "Hide menu");
}

export function renderTopbar() {
  renderNavToggle();
  renderRepoPick();
  renderStatus();
  renderUpdatePop();
}

/** The bar's height as `--tb`: the sheet and the History views sit under it, and it wraps taller on a narrow page. */
export function trackTopbarHeight() {
  const bar = document.querySelector(".topbar");
  const measure = () => document.documentElement.style.setProperty("--tb", `${bar.offsetHeight}px`);
  measure();
  if (window.ResizeObserver) new ResizeObserver(measure).observe(bar); else window.addEventListener("resize", measure);
}

export const topbarActions = {
  repomenu: () => { setMenuOpen(!menuOpen); invalidate(); },
  repocheckouts: key => {
    if (checkoutList?.key === key) checkoutList = null; else openCheckouts(key);
    invalidate();
  },
  pickcheckout: (path, b) => showRepository(b.dataset.repo, path),
  navtoggle: () => toggleNav(),
  updatepop: () => { updateOpen = !updateOpen; focusCopy = updateOpen; invalidate(); },
};
