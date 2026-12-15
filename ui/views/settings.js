/**
 * Settings (`#settings`). General: theme, the status line, where history is kept (and clearing the shown repo's), and
 * the shown repo's Follow .gitignore. Repos: every repo Rerail knows, with how many rules it has and a switch where it
 * has any. Coding agents: which are connected, whether each connected one's tools can read Rerail's data, with the
 * command that changes the connection. About Rerail (`#settings?section=about`, where the top bar's version leads):
 * the version, its release notes and how to update, when it was installed, and an Update row while a newer version is
 * out. Uninstall: the command. Settings are the machine's: the page shows with or without a repository in scope.
 */
import { h, setContent, icon } from "../dom.js";
import { andList, failed, fmt, plural } from "../format.js";
import { madeButUnconfirmed, send } from "../api.js";
import { data, ui, repoName } from "../state.js";
import { captureScope, changeScope, inScope, loadAgents, loadPresence, loadFollowGitignore, saveFollowGitignore, loadUserConfig, saveDefaultLocation } from "../poll.js";
import { applyTheme, invalidate, toast } from "../shell.js";
import { loadRepoRuleCounts } from "../repo-rule-counts.js";
import { repoTag } from "../repo-rules.js";
import { repoCounts } from "../render/repos.js";
import { agentStatus, availableRelease, installedLabel, preReleaseNote, promotedNote, releaseHeadline, releaseUrl } from "../settings-model.js";

export const needs = [];

const UNINSTALL_COMMAND = "rerail install --remove";
const UPDATE_COMMAND = "rerail update";

/** Clear history: asked (the row shows the question), then clearing (the request is out). */
let clearAsk = false;
let clearing = false;
/** The poll (`data.updatedAt`) the repos' rule counts were last read after. */
let countsRound = -1;
/** A link to About Rerail (`#settings?section=about`) waits to scroll there until the sections above it have loaded. */
let scrollToAbout = false;
/** Whether this visit's read of the coding agents has answered; a list from an earlier visit may still be showing. */
let agentsAnswered = false;

function row(label, sub, right, attrs = null) {
  return h("div.srow2", attrs, h("div.rt", null, label, sub ? h("span.sub", null, sub) : null), right);
}

function seg(act, options, current) {
  return h("div.rangectl", { role: "group" }, options.map(([v, l]) => h("button", { "data-act": act, "data-i": v, "aria-pressed": String(current === v) }, l)));
}

const copyButton = (command, label) => h("button.btn.sm.ghost.link", { "data-act": "cmdcopy", "data-i": command, title: `${command}, for a terminal` }, icon("copy"), label);

/** History stored at: the database path, and for the repo shown, Clear history, which asks first. */
function historyRow() {
  const path = data.health ? h("span.mono", null, data.health.database.path) : "…";
  const name = repoName() || ui.scope?.repository || "this repo";
  if (ui.scope === null) return row("History stored at", [path, " · stays on this machine"], null);
  if (!clearAsk) return row("History stored at", [path, " · stays on this machine"], h("button.btn.sm.danger", { "data-act": "clearask" }, "Clear history"));
  return row("History stored at",
    h("span.confirm", null, "Clear all history for ", h("span.mono", null, name),
      "? Running sessions keep recording. Rules and settings stay. This cannot be undone. In a terminal this is ", h("code", null, "rerail reset"), "."),
    h("span.btns", null, h("button.btn.sm", { "data-act": "clearcancel", disabled: clearing }, "Cancel"),
      h("button.btn.sm.danger.solid", { "data-act": "cleargo", disabled: clearing }, clearing ? "Clearing…" : "Clear history")));
}

function defaultLocationRow() {
  const sub = data.userConfigError
    ? [`Couldn’t read `, h("span.mono", null, "~/.rerail/config.json"), `: ${data.userConfigError}`]
    : ["Where new rules go by default when you create one. Saved in ", h("span.mono", null, "~/.rerail/config.json"), "; coding agents cannot change this."];
  return row("Default rule location", sub,
    data.defaultLocation !== null
      ? seg("defaultlocation", [["team", "Team (.rerail/rules)"], ["personal", "Personal (~/.rerail/rules)"]], data.defaultLocation)
      : data.userConfigError !== null
        ? h("button.btn.sm", { "data-act": "retryuserconfig" }, "Retry")
        : h("span.val", null, "…"));
}

function general() {
  return h("section", null, h("div.ghead", null, h("h2", null, "Settings")),
    h("div.list", null,
      row("Theme", null, seg("theme", [["", "System"], ["light", "Light"], ["dark", "Dark"]], ui.theme)),
      row("Footer", "Shows in Claude Code, OMP and Pi only.",
        data.presence === null ? h("span.val", null, "…") : seg("presence", [["compact", "Show"], ["silent", "Do not show"]], data.presence)),
      data.personalRulesExperiment === true ? defaultLocationRow() : null,
      historyRow(),
      gitignoreRow()));
}

/** Follow .gitignore, for the repo shown: On or Off, which a person sets here. */
function gitignoreRow() {
  if (ui.scope === null) return null;
  return row("Follow .gitignore",
    [`New sessions in ${repoName() || "this repo"} skip Git-ignored files, and so does `, h("code", null, "rerail rules test"),
      ". Agent tools can turn this on, not off."],
    data.followGitignore === null ? h("span.val", null, "…") : seg("gitignore", [["on", "On"], ["off", "Off"]], data.followGitignore ? "on" : "off"));
}

/** One repo: its name (a link to it unless the page shows it), how many rules it has, and On / Off where it has any. */
function repoRow(repo) {
  const current = repo.repositoryKey === data.repository?.repositoryKey;
  const counts = repoCounts(repo);
  const tag = repoTag(counts);
  const name = current ? repo.name : h("button.btn.sm.ghost.link", { "data-act": "pickrepo", "data-i": repo.repositoryKey, title: "Show this repo’s rules" }, repo.name);
  const sub = [h("span.mono", null, repo.repositoryKey), ` · ${fmt(repo.checkoutCount)} ${plural(repo.checkoutCount, "checkout")}`];
  const right = counts === null || counts.total === 0 ? null : h("span.swl", null, h("span", null, repo.started ? "On" : "Off"),
    h("button.sw", { role: "switch", "aria-checked": String(repo.started), "aria-label": `Rerail in ${repo.name}`, "data-act": repo.started ? "repostop" : "repostart", "data-i": repo.repositoryKey }));
  return row([name, h("span.n", null, tag ?? "…")], sub, right, { "data-repo": repo.repositoryKey });
}

function repos() {
  return h("section", null,
    h("div.ghead", null, h("h2", null, "Repos"), h("p", null, "Rerail is installed once on this computer. Each repo has its own rules; switch a repo off to stop Rerail in all its checkouts and worktrees. Its rules and history are kept.")),
    h("div.list", null, data.repositories.length ? data.repositories.map(repoRow) : h("div.empty", null, h("p", null, "Rerail has not seen a repo yet."))));
}

/**
 * One coding agent: its name over its state, for a connected one whether its tools can read Rerail's data (in warning
 * colour only with something to do, which follows on its own line), and the command that changes it.
 */
function agentRow(agent) {
  const status = agentStatus(agent);
  return h(`div.agent${status.tone === "off" ? ".off" : ""}`, { "data-agent": agent.id },
    h("div.rt2", null, h("span", null, agent.name), h(`span.st${stateTone(status.tone)}`, null, status.state),
      ...dataLines(status.data),
      status.problem ? h("span.tip", null, status.problem) : null),
    status.command === null ? null : copyButton(status.command.text, status.command.label));
}

/** The state's colour class: none for a plain state, and none for "off", which greys the whole row instead. */
const stateTone = tone => (tone && tone !== "off" ? `.${tone}` : "");

/** Whether a connected agent's tools can read Rerail's data, in warning colour only with a fix, which follows it. */
function dataLines(data) {
  if (!data) return [];
  return [h(`span.st${data.warn ? ".warn" : ""}`, null, data.text), data.fix ? h("span.st.fix", null, data.fix) : null];
}

function agents() {
  const head = lead => h("div.ghead", null, h("h2", null, "Coding agents"), h("p", null, lead));
  if (data.agentsError !== null) return h("section", null, head(`Couldn’t check the coding agents: ${data.agentsError}`));
  if (data.agents === null) return h("section", null, head("Loading…"));
  const connected = data.agents.filter(a => a.connected && !a.problem).map(a => a.name);
  return h("section", null, head(connected.length ? `Connected to ${andList(connected)}.` : "No coding agent connected yet."),
    h("div.list.agents", null, data.agents.map(agentRow)));
}

const releaseLink = (version, label) =>
  h("a.rel", { href: releaseUrl(version), target: "_blank", rel: "noopener noreferrer", title: `Rerail ${version}’s release notes, on GitHub` }, label, " ↗");

/**
 * About Rerail: Version, Installed and, only while a release is available (`availableRelease`), Update to <version>. Rerail never
 * updates on its own, and the dashboard can't run the update: updating replaces the daemon that serves this page. So
 * the rows give the command. Until the daemon's daily update check has answered (and always for a daemon that doesn't
 * check: a checkout's, or one run with `RERAIL_UPDATE_CHECK=0`), the Version row says how to update; once it has, the
 * steps move to the Update row, and a Rerail that is up to date shows its version alone.
 */
function about() {
  const version = data.health?.version ?? null, installed = installedLabel(data.health?.installedAt);
  if (version === null && installed === null) return null;
  const latest = availableRelease(data.health);
  return h("section", { id: "about" }, h("div.ghead", null, h("h2", null, "About Rerail")),
    h("div.list", null,
      version === null ? null : versionRow(version, latest),
      installed === null ? null : row("Installed", null, h("span.val", null, installed)),
      latest === null ? null : updateRow(latest)));
}

/**
 * Version: how to update while `/healthz.update` is null, and only "never updates on its own" once the daily check has
 * answered, since the Update row then carries the steps. Its release notes show unless a newer one is out. A
 * pre-release (`preReleaseNote`) says "Pre-release", in Steer's amber.
 */
function versionRow(version, latest) {
  const knows = typeof data.health?.update?.latest === "string";
  const how = knows ? [] : [" To update, run ", h("code", null, UPDATE_COMMAND), " in a terminal or ask your coding agent: ", h("code", null, "/rerail-update"), "."];
  const notes = latest === null ? h("span.relline", null, releaseLink(version, `${version} release notes`)) : null;
  const badge = latest === null ? null : h("span.badge.info", { title: releaseHeadline(data.health, latest) }, "Update available");
  const note = preReleaseNote(data.health);
  const pre = note === null ? null : h("span.badge.pre", { title: note }, "Pre-release");
  return row("Version", ["Rerail never updates on its own.", ...how, notes], h("span.val.vrow", null, pre, badge, h("span", null, version)));
}

/**
 * Update to <latest>: the command, what it keeps, and that version's release notes. For the version running, promoted
 * (`promotedNote`), it says updating moves this computer to releases, since no new version comes.
 */
function updateRow(latest) {
  const promoted = promotedNote(data.health, latest);
  return row(promoted === null ? `Update to ${latest}` : `Update to the ${latest} release`,
    ["Run ", h("code", null, UPDATE_COMMAND), " in a terminal, or ask your coding agent: ", h("code", null, "/rerail-update"),
      promoted === null ? ". It backs up your rules and history first; new sessions use the new version." : `. ${promoted}`,
      h("span.relline", null, releaseLink(latest, `What’s new in ${latest}`))],
    copyButton(UPDATE_COMMAND, "Copy update command"));
}

function uninstall() {
  return h("section", null, h("div.ghead", null, h("h2", null, "Uninstall")),
    h("div.list", null, row("Uninstall Rerail from this computer",
      ["Run ", h("code", null, UNINSTALL_COMMAND), " in a terminal. It asks whether to keep your data (the rules kept on this computer, the history and the settings), which setting Rerail up again brings back, or to remove everything."],
      copyButton(UNINSTALL_COMMAND, "Copy uninstall command"))));
}

/** After each poll, read every repo's rule count again (one 304 each when nothing changed). */
function refreshCounts() {
  if (data.updatedAt === 0 || countsRound === data.updatedAt) return;
  countsRound = data.updatedAt;
  loadRepoRuleCounts(data.repositories.map(r => r.repositoryKey)).then(changed => { if (changed) invalidate(); });
}

export function render(root) {
  refreshCounts();
  const counts = data.repositories.map(repoCounts);
  const sig = JSON.stringify([ui.theme, data.presence, data.personalRulesExperiment, data.defaultLocation, data.userConfigError, ui.scope, data.followGitignore, data.health?.installedAt, data.health?.version, data.health?.update, data.health?.database.path,
    data.repositories, data.repository?.repositoryKey, data.repository?.name, counts, data.agents, data.agentsError, clearAsk, clearing]);
  setContent(root, sig, () => h("div.settings", null, general(), repos(), agents(), about(), uninstall()));
  if (scrollToAbout) scrollToAboutSection();
}

/**
 * Scroll to About Rerail, which shows once `/healthz` is in. The coding agents above it load after the page opens and
 * push it down, so the link keeps scrolling until the section is there and the agents' answer is in, whichever is last.
 */
function scrollToAboutSection() {
  const section = document.getElementById("about");
  if (!section) return;
  section.scrollIntoView({ block: "start" });
  if (agentsAnswered) scrollToAbout = false;
}

/** The coding agents, the status line and Follow .gitignore are read on demand, each time Settings opens. */
export function enter(route) {
  scrollToAbout = route?.section === "about";
  agentsAnswered = false;
  clearAsk = false;
  countsRound = -1;
  data.agentsError = null;
  loadAgents().catch(error => { data.agentsError = error.message; }).then(() => { agentsAnswered = true; invalidate(); });
  loadPresence().then(invalidate, error => toast(failed("Couldn’t load the footer setting", error)));
  if (data.personalRulesExperiment === true) {
    loadUserConfig().then(invalidate, error => {
      data.userConfigError = error instanceof Error ? error.message : String(error);
      toast(failed("Couldn’t load default rule location", error));
      invalidate();
    });
  }
  if (ui.scope !== null) loadFollowGitignore().then(invalidate, error => toast(failed("Couldn’t load Follow .gitignore", error)));
}

async function savePresence(presence) {
  const was = data.presence;
  data.presence = presence; invalidate();
  try {
    await send("PUT", "/api/presentation-preferences", { repository: "", host: "", presence });
    toast(presence === "silent" ? "Footer hidden." : "Footer shown.");
  } catch (error) {
    if (!madeButUnconfirmed(error)) data.presence = was;
    toast(failed("Couldn’t change the footer setting", error));
  }
  invalidate();
}

/** "History cleared for storefront." plus the sessions still running, which keep recording. */
function clearedMessage({ openSessions }, name) {
  const running = openSessions === 0 ? "" : ` ${fmt(openSessions)} running ${plural(openSessions, "session keeps", "sessions keep")} recording.`;
  return `History cleared for ${name}.${running}`;
}

/** Clear the shown repo's history (`rerail reset`), then read everything of it again. */
async function clearHistory() {
  if (clearing) return;
  const scope = captureScope(), name = repoName() || "this repo";
  clearing = true; invalidate();
  try {
    const { body } = await send("POST", "/api/repository/reset", scope.target);
    toast(clearedMessage(body, name));
    if (inScope(scope)) {
      changeScope(ui.scope);
      loadFollowGitignore().then(invalidate, () => {});
    }
  } catch (error) {
    toast(failed(`Couldn’t clear history for ${name}`, error));
  }
  clearing = false; clearAsk = false;
  invalidate();
}

export const actions = {
  theme: v => applyTheme(v),
  presence: v => savePresence(v),
  defaultlocation: v => saveDefaultLocation(v, { toast, invalidate }),
  retryuserconfig: () => {
    data.userConfigError = null;
    invalidate();
    loadUserConfig().then(invalidate, error => {
      data.userConfigError = error instanceof Error ? error.message : String(error);
      toast(failed("Couldn’t load default rule location", error));
      invalidate();
    });
  },
  gitignore: v => saveFollowGitignore(v === "on", { toast, invalidate }),
  clearask: () => { clearAsk = true; invalidate(); },
  clearcancel: () => { clearAsk = false; invalidate(); },
  cleargo: () => clearHistory(),
};
