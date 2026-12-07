import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { data, ui } from "../../../ui/state.js";
import {
  alsoRules, applied, carryToSearch, choices, clearCriteria, clearDraft, criteria, customPackLabel, draft, draftCount, homeOf, languagesOf, matches, menuCustomPacks, menuGroups,
  pageShown, recentSearches, rememberSearch, searchCount, showDraft, sourceOf, stateOf, tableRows, tick,
} from "../../../ui/models/rule-search.js";

type SourceKind = "pack" | "library_rule";

interface StoredRule {
  kind: string;
  origin: "pack" | "user";
  source: { kind: SourceKind; id: string; packId: string | null };
  folders: string[];
  enabled: boolean;
  rule: { id: string; mode: string; clauses: unknown[]; scope?: { include: string[]; exclude: string[] }; language?: string };
}

/** A rule as `poll.js` stores it: present through pack `packId`, or kept on this computer when `packId` is null. */
const rule = (id: string, packId: string | null, fields: { include?: string[]; language?: string; enabled?: boolean; mode?: string } = {}): StoredRule => ({
  kind: "file",
  origin: packId === null ? "user" : "pack",
  source: { kind: packId === null ? "library_rule" : "pack", id: packId ?? id, packId },
  folders: [""],
  enabled: fields.enabled ?? true,
  rule: {
    id, mode: fields.mode ?? "steer", clauses: [{ id: "c", violation: { message: id } }],
    ...(fields.include ? { scope: { include: fields.include, exclude: [] } } : {}), ...(fields.language ? { language: fields.language } : {}),
  },
});

const pack = (id: string, name: string, category: string, publisher: string, rules: Array<{ id: string; dimensions?: object; tags?: string[] }>) => ({
  id, name, category, publisher, covers: `${name} rules.`,
  rules: rules.map(r => ({ title: `Title of ${r.id}`, group: name, mode: "steer", on: true, ...r })),
});

const ui2 = ui as unknown as { view: string; pack: string | null; query: string };
const ids = (rows: Array<{ rule: { id: string } }>) => rows.map(r => r.rule.id);
const all = () => [...(data.rules as Map<string, StoredRule>).values()];
/** Open `view` (and `packId`), as the menu's click does: the page is drawn, so the rule lists hear of it. */
const open = (view: string, packId: string | null = null) => { Object.assign(ui2, { view, pack: packId }); pageShown(); };

let kept: Record<string, string>;

beforeEach(() => {
  kept = {};
  vi.stubGlobal("localStorage", { getItem: (key: string) => kept[key] ?? null, setItem: (key: string, value: string) => { kept[key] = value; } });
  data.packs = [
    pack("python", "Python", "language", "rerail", [{ id: "py:bare-except", dimensions: { risk: "correctness", layer: "server", severity: "high" } }, { id: "py:timeout" }]),
    pack("django", "Django", "framework", "rerail", [{ id: "dj:n-plus-one", dimensions: { risk: "performance", layer: "server", severity: "medium" }, tags: ["Database"] }]),
    pack("acme", "Acme platform", "repository", "@acme", [{ id: "acme:logger" }]),
    pack("api-rerail", "api/.rerail", "repository", "folder", [{ id: "api:paginate" }]),
    pack("worktree", "This repository's own rules", "repository", "worktree", [{ id: "money-as-decimal" }]),
  ];
  data.attachedPacks = new Map(["python", "django", "acme", "api-rerail", "worktree"].map(id => [id, [""]]));
  data.rules = new Map([
    rule("py:bare-except", "python", { include: ["**/*.py"] }),
    rule("py:timeout", "python", { include: ["**/*.py"], enabled: false }),
    rule("dj:n-plus-one", "django", { include: ["**/*.py"], mode: "log" }),
    rule("acme:logger", "acme", { language: "python" }),
    rule("api:paginate", "api-rerail", { include: ["api/**/*.py"] }),
    rule("money-as-decimal", "worktree", { include: ["**/*.py", "**/*.sql"] }),
    rule("local:todo", null),
  ].map(r => [r.rule.id, r]));
  open("overview");
});

afterEach(() => {
  clearCriteria();
  clearDraft();
  Object.assign(ui2, { view: "overview", pack: null, query: "" });
  pageShown();
  data.rules = new Map();
  data.packs = [];
  data.attachedPacks = new Map();
  vi.unstubAllGlobals();
});

describe("what a rule answers to", () => {
  it("names where a rule lives: its pack with its kind, a custom pack, or Custom rules", () => {
    const home = (id: string) => homeOf(all().find(r => r.rule.id === id)!);
    expect(home("dj:n-plus-one")).toEqual({ key: "django", label: "Django", hash: "pack/django", kind: "Framework" });
    expect(home("api:paginate")).toMatchObject({ key: "api-rerail", kind: "Custom pack" });
    expect(home("acme:logger").kind).toBe("Repository · By @acme · not reviewed");
    expect(home("money-as-decimal")).toEqual({ key: "custom", label: "Custom rules", hash: "created", kind: "" });
    expect(home("local:todo").key).toBe("custom");
  });

  it("reads a rule's languages from the files its scope takes, else from the grammar its document names", () => {
    const languages = (id: string) => languagesOf(all().find(r => r.rule.id === id)!);
    expect(languages("dj:n-plus-one")).toEqual(["python"]);
    expect(languages("money-as-decimal")).toEqual(["python", "sql"]);
    expect(languages("acme:logger")).toEqual(["python"]);
    expect(languages("local:todo")).toEqual([]);
  });

  it("reads a scope's language as the engine routes a file, for every language the registry has", () => {
    const of = (include: string[] | undefined, language?: string) => languagesOf(rule("r", "acme", { ...(include ? { include } : {}), ...(language ? { language } : {}) }));
    expect(of(["**/*.go"])).toEqual(["go"]);
    expect(of(["src/**/*.cs", "**/*.cpp"])).toEqual(["csharp", "cpp"]);
    // The longest suffix wins: a Blade view is no PHP file.
    expect(of(["resources/**/*.blade.php"])).toEqual(["blade"]);
    expect(of(["**/*.php"])).toEqual(["php"]);
    // A rule that takes every file counts for every language its rules run on: a TypeScript rule runs on JavaScript too.
    expect(of(["**/*"], "typescript")).toEqual(["typescript", "javascript"]);
    expect(of(undefined, "rust")).toEqual(["rust"]);
  });

  it("says where a rule comes from, never who wrote it: Rerail, the repo, or another publisher", () => {
    expect(Object.fromEntries(all().map(r => [r.rule.id, sourceOf(r)]))).toEqual({
      "py:bare-except": "rerail", "py:timeout": "rerail", "dj:n-plus-one": "rerail", "acme:logger": "by:@acme",
      "api:paginate": "repo", "money-as-decimal": "repo", "local:todo": "repo",
    });
  });

  it("names a rule's state as the State filter does", () => {
    expect(all().map(stateOf)).toEqual(["steer", "off", "log", "steer", "steer", "steer", "steer"]);
  });
});

describe("the filters", () => {
  it("keeps the rules that pass every filter ticked, any of a filter's ticks", () => {
    open("search");
    tick("state:log");
    tick("state:off");
    expect(ids(all().filter(matches))).toEqual(["py:timeout", "dj:n-plus-one"]);
    tick("pack:django");
    expect(ids(all().filter(matches))).toEqual(["dj:n-plus-one"]);
  });

  it("finds every rule that affects a language, wherever it lives", () => {
    open("search");
    tick("pack:l:python");
    expect(ids(all().filter(matches))).toEqual(["py:bare-except", "py:timeout", "dj:n-plus-one", "acme:logger", "api:paginate", "money-as-decimal"]);
  });

  it("counts each choice by what it would leave, given the other filters and the typed word", () => {
    open("search");
    tick("state:steer");
    const offered = choices(all());
    expect(offered.pack).toEqual([
      ["Languages", [["l:python", "Python", 4], ["l:sql", "SQL", 1]]],
      ["Frameworks", [["django", "Django", 0]]],
      ["Repository", [["acme", "Acme platform", 1]]],
      ["Custom", [["custom", "Custom rules", 2], ["api-rerail", "api/.rerail", 1]]],
    ]);
    // A filter's own ticks do not narrow its choices.
    expect(offered.state).toEqual([["", [["steer", "Steer", 5], ["log", "Log only", 1], ["off", "Off", 1]]]]);
    expect(offered.source).toEqual([["", [["rerail", "By Rerail", 1], ["by:@acme", "By @acme", 1], ["repo", "In the repo", 3]]]]);
    expect(offered.tag).toEqual([["", [["Database", "Database", 0]]]]);
  });

  it("finds a rule by a tag the typed word is in, and says what is applied in the filters' order", () => {
    open("search");
    ui2.query = "datab";
    tick("risk:performance");
    expect(ids(all().filter(matches))).toEqual(["dj:n-plus-one"]);
    expect(applied()).toEqual([["word", "“datab”"], ["risk:performance", "Performance", "performance"]]);
  });

  it("counts Language or framework and Source on Search only: any other page is one pack, from one source", () => {
    open("search");
    tick("pack:django");
    tick("source:repo");
    open("pack", "python");
    criteria.pack.add("django");
    expect(ids(all().filter(matches)).length).toBe(7);
  });
});

describe("a page's filters are its own", () => {
  it("opens a pack's page with no filter and no typed word, and keeps Search's for when the person comes back", () => {
    open("search");
    tick("risk:correctness");
    ui2.query = "bare";
    open("pack", "django");
    expect(criteria.risk.size).toBe(0);
    expect(ui2.query).toBe("");
    tick("state:off");
    open("overview");
    open("pack", "django");
    expect(criteria.state.size).toBe(0);
    open("search");
    expect([...criteria.risk]).toEqual(["correctness"]);
    expect(ui2.query).toBe("bare");
  });

  it("takes the word and ticks to Search from “Search all packs”, and a language pack's language from “See them”", () => {
    open("pack", "django");
    ui2.query = "timeout";
    tick("state:off");
    carryToSearch();
    open("search");
    expect(ui2.query).toBe("timeout");
    expect([...criteria.state]).toEqual(["off"]);

    open("pack", "python");
    // "See them" shows as many rules as its line counts: the page's word and ticks stay behind.
    ui2.query = "bare";
    tick("risk:correctness");
    tick("state:steer");
    carryToSearch("python");
    open("search");
    expect([...criteria.pack]).toEqual(["l:python"]);
    expect([...criteria.risk, ...criteria.tag, ...criteria.state]).toEqual([]);
    expect(ui2.query).toBe("");
    expect(all().filter(matches).length).toBe(alsoRules({ id: "python", category: "language" }).length + 2);
  });
});

describe("Search rules", () => {
  it("lists no rule until something is asked, then groups its results by where each rule lives, the most first", () => {
    open("search");
    expect(tableRows(all()).map(r => r.rule.id)).toEqual(["search-start"]);
    tick("pack:l:python");
    const rows = tableRows(all().filter(matches));
    expect(ids(rows)).toEqual(["group:python", "py:bare-except", "py:timeout", "group:acme", "acme:logger", "group:api-rerail", "api:paginate", "group:custom", "money-as-decimal", "group:django", "dj:n-plus-one"]);
    expect(rows[0]).toMatchObject({ extra: "group", label: "Python", kind: "Language", hash: "pack/python", n: 2, on: 1 });
  });

  it("holds the start's ticks until Show rules, with how many rules they would show", () => {
    open("search");
    tick("state:off", true, draft);
    expect(draftCount(all())).toBe(1);
    expect(tableRows(all()).map(r => r.rule.id)).toEqual(["search-start"]);
    showDraft();
    expect(ids(all().filter(matches))).toEqual(["py:timeout"]);
    expect(draft.state.size).toBe(0);
  });

  it("counts what it searches, the custom rules and custom packs apart", () => {
    expect(searchCount(all())).toBe("7 rules: 4 in 3 rule packs, 3 custom");
  });

  it("ends a narrowed pack page with the matches the other places hold", () => {
    open("pack", "django");
    tick("state:steer");
    const rows = tableRows(all().filter(r => r.source.id === "django").filter(matches));
    expect(rows).toEqual([expect.objectContaining({ extra: "elsewhere", n: 5, none: true, where: "elsewhere", names: ["Custom rules (2)", "Acme platform (1)", "api/.rerail (1)", "Python (1)"] })]);
  });

  it("keeps the words searched, newest first, a longer word in place of its own beginning, and only words that find a rule", () => {
    open("search");
    rememberSearch("time");
    rememberSearch("bare");
    rememberSearch("timeout");
    rememberSearch("no-such-rule");
    expect(recentSearches()).toEqual(["timeout", "bare"]);
  });
});

describe("a language pack's page, and the menu", () => {
  it("counts the rules for the pack's language that live elsewhere", () => {
    expect(ids(alsoRules({ id: "python", category: "language" }))).toEqual(["dj:n-plus-one", "acme:logger", "api:paginate", "money-as-decimal"]);
    expect(alsoRules({ id: "django", category: "framework" })).toEqual([]);
  });

  it("lists the installed packs under a label per kind, and the custom packs apart, named by folder", () => {
    const items = (data.packs as Array<{ id: string; name: string; category: string; publisher: string }>).filter(p => p.publisher !== "worktree").map(p => ({ label: p.name, pack: p }));
    expect(menuGroups(items).map(g => [g.label, g.items.map(i => i.label)])).toEqual([["Languages", ["Python"]], ["Frameworks", ["Django"]], ["Repository", ["Acme platform"]]]);
    expect(menuCustomPacks(items).map(i => customPackLabel(i.pack))).toEqual(["api"]);
    // With packs of one kind only there is nothing to tell apart.
    expect(menuGroups(items.slice(0, 1))).toEqual([{ label: null, items: items.slice(0, 1) }]);
  });
});
