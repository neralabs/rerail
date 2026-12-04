/**
 * The page a repository that is not set up shows in place of Overview and its pack pages: nothing runs there yet.
 * It has one way on, to Add rule packs: that page lists the packs Rerail suggests for the repository first, each with
 * why, and adds them one at a time or all at once. The first pack added sets the repository up; `/rerail-start` in a
 * coding agent session does the same from there.
 */
import { h, setContent, icon } from "../dom.js";
import { repoName } from "../state.js";

export const needs = [];

export function render(root) {
  const name = repoName();
  setContent(root, `not-set-up|${name}`, () => h("div.notsetup", null,
    h("div.welcome.warn", { role: "status" }, icon("steered", 22), h("div", null,
      h("b", null, `${name} is not set up, so no rules run here.`),
      h("p", null, "Add rule packs to set it up, or type ", h("span.mono", null, "/rerail-start"), " in a session in this repo."))),
    h("section.group", null,
      h("div.ghead", null, h("h2", null, "Rule packs ", h("span.n2", null, "0"))),
      h("div.list", null, h("div.empty", null,
        h("h3", null, "No rule packs added yet."),
        h("p", null, `See the rule packs Rerail suggests for ${name}, and the others, and add the ones you want.`),
        h("p.acts", null,
          h("button.btn.sm.solid", { "data-act": "nav", "data-i": "packs" }, icon("plus"), "Add rule packs")))))));
}
