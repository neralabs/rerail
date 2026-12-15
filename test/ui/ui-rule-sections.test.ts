import { afterEach, describe, expect, it } from "vitest";
import { data, editIsCopy, keptPacks, ruleSections, ui } from "../../ui/state.js";
import { historyOrigin } from "../../ui/history-model.js";
import { choices, clearCriteria, sourceOf } from "../../ui/models/rule-search.js";
import { attachedPacksOf } from "../../ui/poll.js";
import { customPitch } from "../../ui/views/pack.js";

type SourceKind = "pack" | "rerail_rule" | "library_rule";

interface StoredRule {
  kind: string;
  origin: "pack" | "user";
  source: { kind: SourceKind; id: string; packId: string | null };
  folders: string[];
  enabled: boolean;
  rule: { id: string; mode: string; clauses: unknown[] };
  personalOrigin?: { fileName: string; scope: "all" | "repositories"; repositories: string[] };
}

/** A rule as `poll.js` stores it: present through a pack, added on its own, or kept on this computer (the library). */
const fileRule = (id: string, kind: SourceKind, sourceId: string = id): StoredRule => ({
  kind: "file",
  origin: kind === "library_rule" ? "user" : "pack",
  source: { kind, id: sourceId, packId: kind === "pack" ? sourceId : null },
  folders: [""],
  enabled: true,
  rule: { id, mode: "steer", clauses: [{ id: "c", violation: { message: id } }] },
});

const pack = (id: string, name: string, rules: Array<[string, string]>, publisher = "rerail") => ({
  id,
  name,
  publisher,
  category: "repository",
  covers: "",
  reason: "",
  rules: rules.map(([ruleId, group]) => ({ id: ruleId, kind: "file", title: ruleId, group, mode: "steer", on: true })),
});

function load(rules: StoredRule[]): void {
  data.rules = new Map(rules.map(r => [r.rule.id, r]));
}

const ids = (rules: Array<{ rule: { id: string } }>) => rules.map(r => r.rule.id);

afterEach(() => {
  clearCriteria();
  ui.query = "";
  data.rules = new Map();
  data.packs = [];
  data.attachedPacks = new Map();
  data.repository = null;
  data.recommendations = null;
});

describe("Rules sections", () => {
  it("puts Custom rules first, then each added pack in Rerail's order with its own groups, then rules added on their own", () => {
    data.packs = [
      pack("tslint", "TSLint", [["tslint:triple-equals", "TSLint"], ["tslint:no-console", "TSLint"]]),
      pack("acme", "acme", [["acme-api:backend-conditional", "acme-api"], ["acme-sql:hand-rolled-sql", "acme-sql"]]),
    ];
    load([
      fileRule("acme-sql:hand-rolled-sql", "pack", "acme"),
      fileRule("acme-api:backend-conditional", "pack", "acme"),
      fileRule("tslint:no-console", "pack", "tslint"),
      fileRule("acme-spirit:raw-fetch", "rerail_rule"),
      fileRule("mine:todo", "library_rule"),
    ]);

    const sections = ruleSections();

    expect(sections.map(s => s.key)).toEqual(["mine", "pack:tslint", "pack:acme", "legacy"]);
    expect(ids(sections[0]!.groups[0]!.all)).toEqual(["mine:todo"]);
    // A pack group with none of its rules present is left out, not shown empty.
    expect(sections[1]!.groups.map(g => [g.name, ids(g.all)])).toEqual([["TSLint", ["tslint:no-console"]]]);
    // Groups follow the pack's order, not the catalog's.
    expect(sections[2]!.groups.map(g => [g.name, ids(g.all)])).toEqual([
      ["acme-api", ["acme-api:backend-conditional"]],
      ["acme-sql", ["acme-sql:hand-rolled-sql"]],
    ]);
    expect(sections[3]!.groups.map(g => g.name)).toEqual(["acme-spirit"]);
  });

  it("keeps an empty Custom rules section", () => {
    data.packs = [pack("tslint", "TSLint", [["tslint:triple-equals", "TSLint"]])];
    load([fileRule("tslint:triple-equals", "pack", "tslint")]);

    const [mine, typescript] = ruleSections();
    expect(mine!.groups[0]!.all).toEqual([]);
    expect(typescript!.groups[0]!.all).toHaveLength(1);
  });

  it("files a pack's rule added on its own under Other rules by Rerail, named after its pack, when the pack is not added", () => {
    data.packs = [pack("tslint", "TSLint", [["tslint:triple-equals", "TSLint"]]), pack("acme", "acme", [["acme-sql:hand-rolled-sql", "acme-sql"]])];
    load([fileRule("tslint:triple-equals", "pack", "tslint"), fileRule("acme-sql:hand-rolled-sql", "rerail_rule")]);

    const sections = ruleSections();

    expect(sections.map(s => s.key)).toEqual(["mine", "pack:tslint", "legacy"]);
    expect(sections[2]!.groups.map(g => [g.name, ids(g.all)])).toEqual([["acme", ["acme-sql:hand-rolled-sql"]]]);
  });

  it("names a third party's pack with its publisher when its rule is filed on its own", () => {
    data.packs = [pack("acme-sql", "Acme SQL", [["acme-sql-raw", "acme-sql"]], "@acme")];
    load([fileRule("acme-sql-raw", "rerail_rule")]);

    expect(ruleSections()[1]!.groups.map(g => g.name)).toEqual(["Acme SQL · By @acme · not reviewed"]);
  });
});

describe("Custom rules", () => {
  /** The checkout's own rules (`.rerail/rules`), as `GET /api/rule-packs?checkout=` lists them: the pack `worktree`. */
  const ownRules = (...ruleIds: string[]) => pack("worktree", "This repository's own rules", ruleIds.map(id => [id, "Other"]), "worktree");
  const custom = () => ruleSections()[0]!.groups[0]!;

  it("lists the checkout's own rules beside the ones kept on this computer, in one section and not as a pack", () => {
    data.packs = [pack("tslint", "TSLint", [["tslint:no-console", "TSLint"]]), ownRules("money-in-cents")];
    load([fileRule("tslint:no-console", "pack", "tslint"), fileRule("money-in-cents", "pack", "worktree"), fileRule("mine:todo", "library_rule")]);

    expect(ruleSections().map(s => s.key)).toEqual(["mine", "pack:tslint"]);
    expect([custom().name, ids(custom().all)]).toEqual(["Custom rules", ["money-in-cents", "mine:todo"]]);
  });

  it("leaves an installed pack that holds the id worktree a pack: only the checkout's own rules have that publisher", () => {
    data.packs = [pack("worktree", "Worktree helpers", [["wt:a", "Other"]], "@acme")];
    load([fileRule("wt:a", "pack", "worktree")]);

    expect(ruleSections().map(s => s.key)).toEqual(["mine", "pack:worktree"]);
    expect(custom().all).toEqual([]);
  });

  it("does not tell a rule file in the repo from a rule kept on this computer: both are In the repo, so the page has no source to choose", () => {
    data.packs = [ownRules("money-in-cents", "cart-service")];
    load([fileRule("money-in-cents", "pack", "worktree"), fileRule("cart-service", "pack", "worktree"), fileRule("mine:todo", "library_rule")]);

    expect(ids(custom().all)).toEqual(["money-in-cents", "cart-service", "mine:todo"]);
    expect(custom().all.map(sourceOf)).toEqual(["repo", "repo", "repo"]);
    expect(choices(custom().all).source).toEqual([["", []]]);
  });

  it("is where History says a custom rule comes from, in the repo or on this computer", () => {
    data.packs = [ownRules("money-in-cents")];
    load([fileRule("money-in-cents", "pack", "worktree"), fileRule("mine:todo", "library_rule")]);

    expect(["money-in-cents", "mine:todo"].map(historyOrigin)).toEqual(["Custom rules", "Custom rules"]);
  });

  it("are changed in place by Edit with coding agent, the repo's file included: only a pack's rule is saved as a copy", () => {
    data.packs = [pack("tslint", "TSLint", [["tslint:no-console", "TSLint"]]), ownRules("money-in-cents")];
    load([fileRule("tslint:no-console", "pack", "tslint"), fileRule("money-in-cents", "pack", "worktree"), fileRule("mine:todo", "library_rule")]);
    const copies = (id: string) => editIsCopy((data.rules as Map<string, object>).get(id)!);

    expect(["tslint:no-console", "money-in-cents", "mine:todo"].map(copies)).toEqual([true, false, false]);
  });

  it("describes Custom rules as living in .rerail/rules (and ~/.rerail/rules when PERSONAL_RULES is enabled)", () => {
    data.packs = [ownRules("money-in-cents")];
    try {
      // Flag off: original team-only Custom rules copy.
      data.personalRulesExperiment = false;
      load([fileRule("money-in-cents", "pack", "worktree")]);
      const flagOffRepoOnly = customPitch("acme", custom().all);
      expect(flagOffRepoOnly).toContain("Custom rules live in acme’s .rerail/rules folder, shared through Git once committed.");
      expect(flagOffRepoOnly).not.toContain("~/.rerail/rules");

      // Flag off: #1435 team-only Custom rules copy, noting computer-local rules on their page.
      load([fileRule("money-in-cents", "pack", "worktree"), fileRule("mine:todo", "library_rule")]);
      const flagOffWithLocal = customPitch("acme", custom().all);
      expect(flagOffWithLocal).toContain("Custom rules live in acme’s .rerail/rules folder");
      expect(flagOffWithLocal).toContain("Rules kept on this computer say so on their page, where they can be moved into .rerail/rules.");

      // Flag on: personal rules copy, mentioning legacy migration only for unmigrated rules.
      data.personalRulesExperiment = true;
      load([fileRule("money-in-cents", "pack", "worktree")]);
      const repoOnly = customPitch("acme", custom().all);
      expect(repoOnly).toContain("Team rules live in acme’s .rerail/rules folder (shared via Git); personal rules live in ~/.rerail/rules.");
      expect(repoOnly).not.toMatch(/on this computer/iu);

      load([
        fileRule("money-in-cents", "pack", "worktree"),
        { ...fileRule("mine:personal", "library_rule"), personalOrigin: { fileName: "personal.json", scope: "all", repositories: ["*"] } },
      ]);
      const withPersonal = customPitch("acme", custom().all);
      expect(withPersonal).toContain("personal rules live in ~/.rerail/rules.");
      expect(withPersonal).not.toMatch(/on this computer/iu);

      load([fileRule("money-in-cents", "pack", "worktree"), fileRule("mine:todo", "library_rule")]);
      const withLocal = customPitch("acme", custom().all);
      expect(withLocal).toContain("Team rules live in acme’s .rerail/rules folder");
      expect(withLocal).toContain("Rules kept on this computer say so on their page, where they can be moved into .rerail/rules.");
    } finally {
      data.personalRulesExperiment = null;
    }
  });
});

describe("Packs added here", () => {
  it("are the packs rules are present through, with every folder each is attached at, plus unavailable pack attachments", () => {
    const entry = (id: string, kind: SourceKind, sourceId: string, folder: string) => ({ rule: { id }, folder, source: { kind, id: sourceId } });
    const attached = attachedPacksOf(
      [
        entry("ts:a", "pack", "typescript", "web"),
        entry("ts:b", "pack", "typescript", "web"),
        entry("ts:a", "pack", "typescript", "api"),
        entry("acme:x", "rerail_rule", "acme:x", ""),
        entry("mine:todo", "library_rule", "mine:todo", ""),
      ],
      [
        { sourceKind: "pack", sourceId: "retired", folder: "", reason: "missing" },
        { sourceKind: "rerail_rule", sourceId: "gone:rule", folder: "", reason: "missing" },
      ],
    );

    expect([...attached]).toEqual([["typescript", ["web", "api"]], ["retired", [""]]]);
  });
});

describe("Review before starting", () => {
  it("keeps the recommended packs on until the repository is set up, then exactly the packs attached to it", () => {
    data.repository = { setUp: false };
    data.recommendations = [{ packId: "tslint" }, { packId: "acme" }];
    expect(keptPacks()).toEqual(["tslint", "acme"]);

    data.repository = { setUp: true };
    data.attachedPacks = new Map([["acme", [""]]]);
    expect(keptPacks()).toEqual(["acme"]);

    // A repository set up with every pack switched off keeps none, not the recommendation.
    data.attachedPacks = new Map();
    expect(keptPacks()).toEqual([]);
  });
});
