/**
 * Create a rule (`#create`): rules are written with the coding agent, so the page shows the command to type, what
 * happens next and where the rule appears. "Places to start" lists the rule packs Rerail recommends for this
 * repository that are not added yet; with none, the section is left out.
 */
import { h, setContent, icon } from "../dom.js";
import { CUSTOM_RULES } from "../derive.js";
import { data, ui, packsAnswer, repoName, rulesAnswer } from "../state.js";
import { failed } from "../format.js";
import { loadRecommendations, loadUserConfig } from "../poll.js";
import { invalidate, toast } from "../shell.js";
import { CREATE_COMMAND } from "../render/rules.js";
import { commandBlock } from "../render/command.js";

export const needs = [];

/** The recommended packs not added here, with the name and the reason to show: `[{ packId, name, reason }]`. */
export function createSuggestions(recommendations, attachedPacks, packs) {
  if (attachedPacks === null || packs === null) return [];
  const seen = new Set();
  return (recommendations ?? []).flatMap(({ packId, reason }) => {
    const pack = packs.find(p => p.id === packId);
    if (!pack || attachedPacks.has(packId) || seen.has(packId)) return [];
    seen.add(packId);
    return [{ packId, name: pack.name, reason }];
  });
}

function placesToStart(suggestions) {
  if (suggestions.length === 0) return null;
  return h("section.psec.places", null, h("h3", null, "Places to start"),
    h("p.pintro", null, "Rule packs are best practices, mostly the same ones linters use (ESLint, Ruff, Clippy…). These are suggested for what this repo is built with; Rerail has not checked your code against them."),
    suggestions.map(s => h("div.place", null,
      h("p.pintro", null, `Suggested: the ${s.name} rule pack (${s.reason}). Not added here yet.`),
      h("div.acts", null,
        h("button.btn.sm", { "data-act": "addpack", "data-i": s.packId }, icon("plus"), `Add ${s.name}`),
        h("button.btn.sm.ghost.link", { "data-act": "nav", "data-i": `pack/${s.packId}` }, "See its rules")))));
}

export function render(root) {
  const suggestions = createSuggestions(data.recommendations, rulesAnswer() === null ? null : data.attachedPacks, packsAnswer()), repo = repoName();
  const personalEnabled = data.personalRulesExperiment === true;
  const isPersonalDefault = personalEnabled && data.defaultLocation === "personal";
  setContent(root, JSON.stringify(["create", suggestions, repo, personalEnabled, data.defaultLocation]), () => h("div.cpage.pbody", null,
    h("h1", null, "Create a rule"),
    h("p.pintro", null, "Rules are written with your coding agent. Open a session in this repo and type:"),
    commandBlock(CREATE_COMMAND),
    h("p.pintro", null, "Your coding agent writes a rule in your own words, changes one, or gets rule suggestions for this repo from its sessions and standards. Each is tested on this repo and read back before it’s added."),
    h("p.pintro", null,
      !personalEnabled
        ? [`A new rule goes in ${repo ? `${repo}’s` : "the repo’s"} `, h("span.mono", null, ".rerail/rules"), " folder, shared through Git once committed, and is listed in ", h("b", null, CUSTOM_RULES), "."]
        : isPersonalDefault
          ? ["By default, new rules go in your personal ", h("span.mono", null, "~/.rerail/rules"), " folder (not shared via Git), or you can pick ", h("span.mono", null, ".rerail/rules"), " for the team. Both appear in ", h("b", null, CUSTOM_RULES), ". Change the default in ", h("button.btn.sm.ghost.link", { "data-act": "nav", "data-i": "settings" }, "Settings"), "."]
          : [`By default, new rules go in ${repo ? `${repo}’s` : "the repo’s"} `, h("span.mono", null, ".rerail/rules"), " folder (shared through Git once committed), or you can save a personal rule in ", h("span.mono", null, "~/.rerail/rules"), ". Both appear in ", h("b", null, CUSTOM_RULES), ". Change the default in ", h("button.btn.sm.ghost.link", { "data-act": "nav", "data-i": "settings" }, "Settings"), "."]),
    placesToStart(suggestions)));
}

/** Read the recommendations once per repository, for Places to start, and load default rule location when enabled. */
export function enter() {
  if (data.personalRulesExperiment === true && data.defaultLocation === null) loadUserConfig().then(invalidate, () => {});
  if (ui.scope === null || data.recommendations !== null) return;
  loadRecommendations().then(invalidate, error => toast(failed(`Couldn’t read ${repoName() || "this repo"} to suggest rule packs`, error)));
}
