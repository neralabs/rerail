/**
 * Create a rule (`#create`): rules are written with the coding agent, so the page shows the command to type, what
 * happens next and where the rule appears. "Places to start" lists the rule packs Rerail recommends for this
 * repository that are not added yet; with none, the section is left out.
 */
import { h, setContent, icon } from "../dom.js";
import { CUSTOM_RULES } from "../derive.js";
import { data, ui, repoName, packsAnswer, rulesAnswer } from "../state.js";
import { failed } from "../format.js";
import { loadRecommendations } from "../poll.js";
import { invalidate, toast } from "../shell.js";
import { CREATE_COMMAND } from "../render/rules.js";
import { commandBlock } from "../render/command.js";

export const needs = [];

/** The recommended packs not added here, with the name and the reason to show: `[{ packId, name, reason }]`. */
export function createSuggestions(recommendations, attachedPacks, packs) {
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
  const packs = packsAnswer(), repo = repoName();
  const suggestions = packs === null || rulesAnswer() === null ? [] : createSuggestions(data.recommendations, data.attachedPacks, packs);
  setContent(root, JSON.stringify(["create", suggestions, repo]), () => h("div.cpage.pbody", null,
    h("h1", null, "Create a rule"),
    h("p.pintro", null, "Rules are written with your coding agent. Open a session in this repo and type:"),
    commandBlock(CREATE_COMMAND),
    h("p.pintro", null, "Your coding agent writes a rule in your own words, changes one, or gets rule suggestions for this repo from its sessions and standards. Each is tested on this repo and read back before it’s added."),
    // Where a new rule goes: the repo first, where it is shared through Git; this computer only when the person asks.
    h("p.pintro", null, `A new rule goes in ${repo ? `${repo}’s` : "the repo’s"} `, h("span.mono", null, ".rerail/rules"),
      " folder, where everyone using Rerail in this repo gets it. You can also keep a rule on this computer only. Your coding agent asks which you want. New rules are listed in ",
      h("b", null, CUSTOM_RULES), "."),
    placesToStart(suggestions)));
}

/** Read the recommendations once per repository, for Places to start. */
export function enter() {
  if (ui.scope === null || data.recommendations !== null) return;
  loadRecommendations().then(invalidate, error => toast(failed(`Couldn’t read ${repoName() || "this repo"} to suggest rule packs`, error)));
}
