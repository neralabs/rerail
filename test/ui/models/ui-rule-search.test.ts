import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { data, ui } from "../../../ui/state.js";
import {
  alsoRules, applied, appliedSets, carryToSearch, choices, clearCriteria, comeFrom, criteria, customPackLabel, customPacksCount, homeOf, languageCount, languageRules, languagesOf,
  matches, menuCustomPacks, menuGroups, offeredChoices, openGroup, packLanguage, pageShown, recentSearches, rememberSearch, searchCount, sourceOf, stateOf, tableRows, tick,
} from "../../../ui/models/rule-search.js";
import { filedLanguage, languageName, languagesShown, packsByLanguage } from "../../../ui/models/languages.js";

type SourceKind = "pack" | "library_rule";

interface StoredRule {
  kind: string;
  origin: "pack" | "user";
  source: { kind: SourceKind; id: string; packId: string | null };
  folders: string[];
  enabled: boolean;
  languages: string[];
  rule: { id: string; mode: string; clauses: unknown[]; scope?: { include: string[]; exclude: string[] }; language?: string };
}

/** A rule as `poll.js` stores it: present through pack `packId`, or kept on this computer when `packId` is null. */
const rule = (id: string, packId: string | null, fields: { include?: string[]; languages?: string[]; language?: string; enabled?: boolean; mode?: string } = {}): StoredRule => ({
  kind: "file",
  origin: packId === null ? "user" : "pack",
  source: { kind: packId === null ? "library_rule" : "pack", id: packId ?? id, packId },
  folders: [""],
  enabled: fields.enabled ?? true,
  // The languages whose files it reads, as the daemon sends them on each rule of GET /api/repository/rules.
  languages: fields.languages ?? [],
  rule: {
    id, mode: fields.mode ?? "steer", clauses: [{ id: "c", violation: { message: id } }],
    ...(fields.include ? { scope: { include: fields.include, exclude: [] } } : {}), ...(fields.language ? { language: fields.language } : {}),
  },
});

const pack = (id: string, name: string, category: string, publisher: string, rules: Array<{ id: string; dimensions?: object; tags?: string[]; group?: string }>, more: { repositoryPath?: string; languages?: string[] } = {}) => ({
  id, name, category, publisher, covers: `${name} rules.`, languages: [], ...more,
  rules: rules.map(r => ({ title: `Title of ${r.id}`, group: name, mode: "steer", on: true, ...r })),
});

const ui2 = ui as unknown as { view: string; pack: string | null; language: string | null; query: string };
const ids = (rows: Array<{ rule: { id: string } }>) => rows.map(r => r.rule.id);
const all = () => [...(data.rules as Map<string, StoredRule>).values()];
/** Open `view` (and its pack, or its language), as the menu's click does: the page is drawn, so the rule lists hear of it. */
const open = (view: string, id: string | null = null) => {
  Object.assign(ui2, { view, pack: view === "pack" ? id : null, language: view === "language" ? id : null });
  pageShown();
};
/** The packs as the menu's items: every pack added here but the checkout's own rules; `current` marks the pack whose page shows. */
const menuItems = () => (data.packs as Array<{ id: string; name: string; category: string; publisher: string }>).filter(p => p.publisher !== "worktree")
  .map(p => ({ hash: `pack/${p.id}`, label: p.name, pack: p, current: ui2.view === "pack" && ui2.pack === p.id }));
/** Add pack `id` to the repository with `n` rules for Python. */
function addPack(id: string, name: string, n: number, category = "framework") {
  const rules = Array.from({ length: n }, (_, i) => `${id}:rule-${String(i + 1).padStart(2, "0")}`);
  (data.packs as unknown[]).push(pack(id, name, category, "rerail", rules.map(rid => ({ id: rid }))));
  (data.attachedPacks as Map<string, string[]>).set(id, [""]);
  for (const rid of rules) (data.rules as Map<string, StoredRule>).set(rid, rule(rid, id, { include: ["**/*.py"], languages: ["python"] }));
}

let kept: Record<string, string>;

beforeEach(() => {
  kept = {};
  vi.stubGlobal("localStorage", { getItem: (key: string) => kept[key] ?? null, setItem: (key: string, value: string) => { kept[key] = value; } });
  data.packs = [
    pack("python", "Python", "language", "rerail", [{ id: "py:bare-except", dimensions: { risk: "correctness", layer: "server", severity: "high" } }, { id: "py:timeout" }]),
    pack("django", "Django", "framework", "rerail", [{ id: "dj:n-plus-one", dimensions: { risk: "performance", layer: "server", severity: "medium" }, tags: ["database-queries"] }]),
    pack("acme", "Acme platform", "repository", "@acme", [{ id: "acme:logger" }]),
    pack("api-rerail", "api/.rerail", "repository", "folder", [{ id: "api:paginate" }], { repositoryPath: "api/.rerail" }),
    pack("worktree", "This repository's own rules", "repository", "worktree", [{ id: "money-as-decimal" }]),
  ];
  data.attachedPacks = new Map(["python", "django", "acme", "api-rerail", "worktree"].map(id => [id, [""]]));
  data.rules = new Map([
    rule("py:bare-except", "python", { include: ["**/*.py"], languages: ["python"] }),
    rule("py:timeout", "python", { include: ["**/*.py"], languages: ["python"], enabled: false }),
    rule("dj:n-plus-one", "django", { include: ["**/*.py"], languages: ["python"], mode: "log" }),
    rule("acme:logger", "acme"),
    rule("api:paginate", "api-rerail", { include: ["api/**/*.py"], languages: ["python"] }),
    rule("money-as-decimal", "worktree", { include: ["**/*.py", "**/*.sql"], languages: ["python", "sql"] }),
    rule("local:todo", null),
  ].map(r => [r.rule.id, r]));
  open("overview");
});

afterEach(() => {
  clearCriteria();
  Object.assign(ui2, { view: "overview", pack: null, language: null, query: "" });
  pageShown();
  data.rules = new Map();
  data.packs = [];
  data.attachedPacks = new Map();
  data.activity = {};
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

  it("reads a rule's languages from the daemon, each as the dashboard shows it", () => {
    const languages = (id: string) => languagesOf(all().find(r => r.rule.id === id)!);
    expect(languages("dj:n-plus-one")).toEqual(["python"]);
    expect(languages("money-as-decimal")).toEqual(["python", "sql"]);
    // A rule that reads tool calls, or no language's files in particular, runs on none.
    expect(languages("local:todo")).toEqual([]);
    // A Blade view is no PHP file: the daemon says so, and the dashboard keeps them apart.
    expect(languagesOf(rule("views", "acme", { languages: ["blade"] }))).toEqual(["blade"]);
  });

  it("counts JavaScript and TypeScript as one language, with one name", () => {
    expect(languagesShown(["typescript", "javascript"])).toEqual(["javascript"]);
    expect(languagesShown(["typescript"])).toEqual(["javascript"]);
    expect(languageName("javascript")).toBe("JavaScript and TypeScript");
    expect(languageName("typescript")).toBeUndefined();
    expect(packLanguage({ id: "typescript", category: "language", languages: ["typescript", "javascript"] })).toBe("javascript");
    expect(packLanguage({ id: "django", category: "framework", languages: ["python"] })).toBeNull();
    // Blade's pack is filed under PHP on Add rule packs, the first language it states, but its rules are Blade's: its
    // page counts the Blade rules in other packs, never PHP's.
    expect(packLanguage({ id: "blade", category: "language", languages: ["php", "blade"] })).toBe("blade");
    // Function complexity is a language-category pack for many languages: it is no one language's.
    expect(packLanguage({ id: "complexity", category: "language", languages: ["python", "typescript", "javascript", "php", "rust"] })).toBeNull();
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
    expect(ids(all().filter(matches))).toEqual(["py:bare-except", "py:timeout", "dj:n-plus-one", "api:paginate", "money-as-decimal"]);
  });

  it("offers the languages first, then the packs for no language here, then Custom, each counted by what it would leave", () => {
    open("search");
    tick("state:steer");
    const offered = choices(all());
    expect(offered.pack).toEqual([
      ["", [["l:python", "All Python", 3], ["l:sql", "All SQL", 1]]],
      ["Other packs", [["acme", "Acme platform", 1]]],
      ["Custom", [["custom", "Custom rules", 2], ["api-rerail", "api/.rerail", 1]]],
    ]);
    // A filter's own ticks do not narrow its choices.
    expect(offered.state).toEqual([["", [["steer", "Steer", 5], ["log", "Log only", 1], ["off", "Off", 1]]]]);
    expect(offered.source).toEqual([["", [["rerail", "By Rerail", 1], ["by:@acme", "By @acme", 1], ["repo", "In the repo", 3]]]]);
    expect(offered.tag).toEqual([["", [["database-queries", "Database queries", 0]]]]);
  });

  it("lists a language's packs under it once the language is ticked, the pack named after it as “Python pack”", () => {
    open("search");
    tick("pack:l:python");
    expect(choices(all()).pack[0]).toEqual(["", [["l:python", "All Python", 5], ["django", "Django", 1, true], ["python", "Python pack", 2, true], ["l:sql", "All SQL", 1]]]);
  });

  it("narrows to a pack ticked under its language, and widens back when the language is ticked again", () => {
    open("search");
    tick("pack:l:python");
    tick("pack:django");
    expect([...criteria.pack]).toEqual(["django"]);
    tick("pack:python");
    expect([...criteria.pack]).toEqual(["django", "python"]);
    expect(ids(all().filter(matches))).toEqual(["py:bare-except", "py:timeout", "dj:n-plus-one"]);
    tick("pack:l:python");
    expect([...criteria.pack]).toEqual(["l:python"]);
    // A pack for no language, or a custom pack, is one more tick beside the language: it widens.
    tick("pack:acme");
    expect([...criteria.pack]).toEqual(["l:python", "acme"]);
  });

  it("lists a pack for two of the languages once, with the other packs, and its tick takes no language's tick away", () => {
    (data.packs as unknown[]).push(pack("complexity", "Function complexity", "language", "rerail", [{ id: "cx:python" }, { id: "cx:sql" }]));
    (data.attachedPacks as Map<string, string[]>).set("complexity", [""]);
    (data.rules as Map<string, StoredRule>).set("cx:python", rule("cx:python", "complexity", { include: ["**/*.py"], languages: ["python"] }));
    (data.rules as Map<string, StoredRule>).set("cx:sql", rule("cx:sql", "complexity", { include: ["**/*.sql"], languages: ["sql"] }));
    open("search");
    tick("pack:l:python");
    tick("pack:l:sql");
    const offered = choices(all()).pack;
    // Under neither language, though both are open: one tick box, with the packs for no language.
    expect(offered[0]![1].map(choice => choice[0])).toEqual(["l:python", "django", "python", "l:sql"]);
    expect(offered[1]).toEqual(["Other packs", [["acme", "Acme platform", 1], ["complexity", "Function complexity", 2]]]);
    tick("pack:complexity");
    expect([...criteria.pack]).toEqual(["l:python", "l:sql", "complexity"]);
    // A language ticked again takes the ticks of the packs under it, not this one's.
    tick("pack:django");
    tick("pack:l:python");
    expect([...criteria.pack]).toEqual(["l:sql", "complexity", "l:python"]);
  });

  it("lists such a pack once when a language is still ticked that is no longer offered", () => {
    // Three languages, so the pack brings none of them in by itself: Rust and Go have a row only while they are ticked.
    (data.packs as unknown[]).push(pack("complexity", "Function complexity", "language", "rerail", [{ id: "cx:python" }, { id: "cx:rust" }, { id: "cx:go" }]));
    (data.attachedPacks as Map<string, string[]>).set("complexity", [""]);
    (data.rules as Map<string, StoredRule>).set("cx:python", rule("cx:python", "complexity", { include: ["**/*.py"], languages: ["python"] }));
    (data.rules as Map<string, StoredRule>).set("cx:rust", rule("cx:rust", "complexity", { include: ["**/*.rs"], languages: ["rust"] }));
    (data.rules as Map<string, StoredRule>).set("cx:go", rule("cx:go", "complexity", { include: ["**/*.go"], languages: ["go"] }));
    open("search");
    const under = (language: string) => {
      const rows = choices(all()).pack[0]![1].map(choice => choice[0]), at = rows.indexOf(`l:${language}`), next = rows.findIndex((row, i) => i > at && row.startsWith("l:"));
      return at < 0 ? null : rows.slice(at + 1, next < 0 ? undefined : next);
    };
    const others = () => choices(all()).pack[1]![1].map(choice => choice[0]);
    // Python alone is listed of the three: the pack is for one language listed, so it sits under Python.
    tick("pack:l:python");
    expect(under("rust")).toBeNull();
    expect(under("python")).toEqual(["django", "complexity", "python"]);
    expect(others()).toEqual(["acme"]);
    // Rust is ticked as well: two of its languages are listed, so it is with the other packs, under neither.
    criteria.pack.add("l:rust");
    expect(under("python")).toEqual(["django", "python"]);
    expect(under("rust")).toEqual([]);
    expect(others()).toEqual(["acme", "complexity"]);
    tick("pack:complexity");
    expect([...criteria.pack]).toEqual(["l:python", "l:rust", "complexity"]);
    // Rust unticked: the pack is under Python again, whose tick already keeps its Python rule, so its own tick goes.
    tick("pack:l:rust");
    expect([...criteria.pack]).toEqual(["l:python"]);
    expect(under("python")).toEqual(["django", "complexity", "python"]);
    expect(others()).toEqual(["acme"]);
    // Rust and Go ticked, neither offered: still one tick box, under neither.
    criteria.pack.clear();
    criteria.pack.add("l:rust").add("l:go");
    expect(under("rust")).toEqual([]);
    expect(under("go")).toEqual([]);
    expect(others()).toEqual(["acme", "complexity"]);
  });

  it("offers only the choices that would leave a rule, and keeps a ticked one so it can be unticked", () => {
    const groups: Array<[string, Array<[string, string, number]>]> = [["", [["a", "A", 2], ["b", "B", 0]]], ["Custom", [["c", "C", 0]]]];
    expect(offeredChoices(groups, new Set())).toEqual([["", [["a", "A", 2]]]]);
    expect(offeredChoices(groups, new Set(["c"]))).toEqual([["", [["a", "A", 2]]], ["Custom", [["c", "C", 0]]]]);
  });

  it("finds a rule by a tag the typed word is in, and says what is applied in the filters' order", () => {
    open("search");
    ui2.query = "datab";
    tick("risk:performance");
    expect(ids(all().filter(matches))).toEqual(["dj:n-plus-one"]);
    expect(applied()).toEqual([["word", "“datab”"], ["risk:performance", "Performance", "performance"]]);
  });

  it("names a tag in words, finds a rule by either spelling, and says the tag's name where it is applied", () => {
    open("search");
    (data.packs as Array<{ id: string; rules: Array<{ id: string; tags?: string[] }> }>).find(p => p.id === "python")!.rules[0]!.tags = ["error-handling", "http"];
    expect(choices(all()).tag).toEqual([["", [["database-queries", "Database queries", 1], ["error-handling", "Error handling", 1], ["http", "HTTP", 1]]]]);
    ui2.query = "error handling";
    expect(ids(all().filter(matches))).toEqual(["py:bare-except"]);
    ui2.query = "error-handling";
    expect(ids(all().filter(matches))).toEqual(["py:bare-except"]);
    ui2.query = "";
    tick("tag:http");
    expect(applied()).toEqual([["tag:http", "HTTP"]]);
  });

  it("reads what is applied as sets: the ticks of one filter together, one filter after another", () => {
    open("search");
    ui2.query = "a";
    tick("risk:performance");
    tick("risk:correctness");
    tick("state:off");
    expect(appliedSets().map(set => [set.kind, set.items.map(([what]) => what)])).toEqual([
      ["word", ["word"]], ["risk", ["risk:correctness", "risk:performance"]], ["state", ["state:off"]],
    ]);
  });

  it("counts Language or framework and Source only where rules from several places are listed: any other page is one pack, from one source", () => {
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

  it("opens a language's page with no filter each time, another language's included", () => {
    open("language", "python");
    tick("state:off");
    open("language", "sql");
    expect(criteria.state.size).toBe(0);
    tick("state:steer");
    open("language", "python");
    expect(criteria.state.size).toBe(0);
  });

  it("takes the word and ticks to Search from “Search all packs”", () => {
    open("pack", "django");
    ui2.query = "timeout";
    tick("state:off");
    carryToSearch();
    open("search");
    expect(ui2.query).toBe("timeout");
    expect([...criteria.state]).toEqual(["off"]);
  });
});

describe("Search rules", () => {
  it("lists every rule from the start, under where each rule lives, the place with the most rules first", () => {
    open("search");
    const rows = tableRows(all());
    expect(ids(rows)).toEqual(["group:custom", "money-as-decimal", "local:todo", "group:python", "py:bare-except", "py:timeout",
      "group:acme", "acme:logger", "group:api-rerail", "api:paginate", "group:django", "dj:n-plus-one"]);
    expect(rows[3]).toMatchObject({ extra: "group", label: "Python", name: "Python", kind: "Language", hash: "pack/python", n: 2, on: 1, fired: 0, shown: 2 });
  });

  it("puts the place with the most violations first, and counts a place's own numbers whatever filter is on", () => {
    data.activity = { "dj:n-plus-one": { distinctViolations: 4 }, "py:timeout": { distinctViolations: 1 } };
    open("search");
    tick("state:steer");
    const rows = tableRows(all().filter(matches));
    expect(ids(rows).filter(id => id.startsWith("group:"))).toEqual(["group:python", "group:custom", "group:acme", "group:api-rerail"]);
    expect(rows[0]).toMatchObject({ n: 2, on: 1, fired: 1, shown: 1 });
    clearCriteria();
    expect(ids(tableRows(all())).filter(id => id.startsWith("group:"))[0]).toBe("group:django");
  });

  it("shows each place's first five rules while the list is long, and a line that lists the rest", () => {
    addPack("celery", "Celery", 40);
    open("search");
    const rows = tableRows(all());
    expect(ids(rows).slice(0, 7)).toEqual(["group:celery", "celery:rule-01", "celery:rule-02", "celery:rule-03", "celery:rule-04", "celery:rule-05", "rest:celery"]);
    expect(rows[6]).toMatchObject({ extra: "rest", key: "celery", label: "Celery", n: 40, part: false });
    // A place with six rules or fewer is listed whole.
    expect(ids(rows).slice(7, 10)).toEqual(["group:custom", "money-as-decimal", "local:todo"]);
    // Under a filter the line counts the matches, not the pack.
    ui2.query = "rule-0";
    expect(tableRows(all().filter(matches)).find(r => r.rule.id === "rest:celery")).toBeUndefined();
    ui2.query = "";
    openGroup("celery");
    expect(ids(tableRows(all())).filter(id => id.startsWith("celery:")).length).toBe(40);
    // Another page starts folded again.
    open("overview");
    open("search");
    expect(ids(tableRows(all()))).toContain("rest:celery");
  });

  it("says when a folded line lists only the matches of a filter", () => {
    addPack("celery", "Celery", 60);
    for (const stored of all().filter(r => r.source.id === "celery").slice(0, 10)) stored.enabled = false;
    open("search");
    tick("state:steer");
    const rows = tableRows(all().filter(matches));
    expect(rows.find(r => r.rule.id === "rest:celery")).toMatchObject({ n: 50, part: true });
    expect(rows[0]).toMatchObject({ extra: "group", n: 60, on: 50, shown: 50 });
    // One place alone is listed whole: there is no other place to scroll to.
    tick("pack:celery");
    expect(ids(tableRows(all().filter(matches))).length).toBe(51);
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

describe("a language's page", () => {
  it("lists every rule that runs on the language, under where each lives, and counts them", () => {
    open("language", "python");
    const rules = languageRules("python") as StoredRule[];
    expect(ids(rules)).toEqual(["py:bare-except", "py:timeout", "dj:n-plus-one", "api:paginate", "money-as-decimal"]);
    expect(languageCount(rules)).toBe("5 rules in 4 places · 4 on");
    const rows = tableRows(rules);
    expect(ids(rows).filter(id => id.startsWith("group:"))).toEqual(["group:custom", "group:python", "group:api-rerail", "group:django"]);
    // The pack named after the language reads "Python pack" here; a place counts all its rules, not only the ones for the language.
    expect(rows.find(r => r.rule.id === "group:python")).toMatchObject({ label: "Python", name: "Python pack", n: 2, shown: 2 });
    expect(rows.find(r => r.rule.id === "group:custom")).toMatchObject({ n: 2, shown: 1 });
  });

  it("offers the language's own packs as its first filter, then Custom", () => {
    open("language", "python");
    expect(choices(languageRules("python")).pack).toEqual([
      ["", [["django", "Django", 1], ["python", "Python pack", 2]]],
      ["Custom", [["custom", "Custom rules", 1], ["api-rerail", "api/.rerail", 1]]],
    ]);
    tick("pack:django");
    expect(ids((languageRules("python") as StoredRule[]).filter(matches))).toEqual(["dj:n-plus-one"]);
  });

  it("counts the rules for a language pack's language that live elsewhere, and lists the pack “See them” came from last", () => {
    expect(ids(alsoRules({ id: "python", category: "language", languages: ["python"] }))).toEqual(["dj:n-plus-one", "api:paginate", "money-as-decimal"]);
    expect(alsoRules({ id: "django", category: "framework", languages: ["python"] })).toEqual([]);
    open("pack", "python");
    // "See them" shows as many rules as its line counts: the page's word and ticks stay behind.
    ui2.query = "bare";
    tick("risk:correctness");
    tick("state:steer");
    comeFrom("python");
    open("language", "python");
    expect([...criteria.risk, ...criteria.tag, ...criteria.state]).toEqual([]);
    expect(ui2.query).toBe("");
    expect((languageRules("python") as StoredRule[]).filter(matches).length).toBe(alsoRules({ id: "python", category: "language", languages: ["python"] }).length + 2);
    expect(ids(tableRows(languageRules("python") as StoredRule[])).filter(id => id.startsWith("group:"))).toEqual(["group:custom", "group:api-rerail", "group:django", "group:python"]);
    // Only for that visit.
    open("overview");
    open("language", "python");
    expect(ids(tableRows(languageRules("python") as StoredRule[])).filter(id => id.startsWith("group:"))[1]).toBe("group:python");
  });
});

describe("a pack's page", () => {
  it("lists a pack's rules under the groups the pack files them in, when it has two or more", () => {
    data.packs = [pack("python", "Python", "language", "rerail", [{ id: "py:bare-except", group: "Ruff" }, { id: "py:timeout", group: "Bandit" }, { id: "py:eval", group: "Bandit" }])];
    data.attachedPacks = new Map([["python", [""]]]);
    data.rules = new Map([rule("py:bare-except", "python"), rule("py:timeout", "python", { enabled: false }), rule("py:eval", "python")].map(r => [r.rule.id, r]));
    open("pack", "python");
    const rows = tableRows(all());
    expect(ids(rows)).toEqual(["section:python:Bandit", "py:timeout", "py:eval", "section:python:Ruff", "py:bare-except"]);
    expect(rows[0]).toMatchObject({ extra: "section", label: "Bandit", n: 2, on: 1, shown: 2 });
  });

  it("has no sections for a pack with one group", () => {
    open("pack", "python");
    expect(ids(tableRows(all().filter(r => r.source.id === "python")))).toEqual(["py:bare-except", "py:timeout"]);
  });
});

describe("the menu", () => {
  const labels = () => menuGroups(menuItems()).map(g => [g.label, g.items.map(i => i.label)] as [string | null, string[]]);
  /** The rows of the menu's first group: the languages, with the open one's packs. */
  const first = () => menuGroups(menuItems())[0]!.items;

  it("has one row per language the rule packs bring in, with the rules for it that are on, and a pack for no language under its kind", () => {
    addPack("sqlfluff", "SQL", 2, "language");
    for (const id of ["sqlfluff:rule-01", "sqlfluff:rule-02"]) { const stored = (data.rules as Map<string, StoredRule>).get(id)!; stored.rule.scope = { include: ["**/*.sql"], exclude: [] }; stored.languages = ["sql"]; }
    const groups = menuGroups(menuItems());
    expect(groups.map(g => [g.label, g.items.map(i => i.label)])).toEqual([["Languages", ["Python", "SQL"]], ["Repository", ["Acme platform"]]]);
    expect(groups[0]!.items[0]).toMatchObject({ hash: "language/python", n: { short: "4/5", long: "4 of 5 rules on, in every rule pack for Python" } });
    // SQL counts the custom rule that runs on SQL files too.
    expect(groups[0]!.items[1]).toMatchObject({ hash: "language/sql", n: { short: "3/3" } });
  });

  it("does not add a row for a language only a custom rule runs on, and keeps a repository's one language open", () => {
    expect(labels()).toEqual([["Languages", ["Python", "Python pack", "Django"]], ["Repository", ["Acme platform"]]]);
    expect(menuCustomPacks(menuItems()).map(i => customPackLabel(i.pack))).toEqual(["api"]);
  });

  it("lists the open language's packs under it: on its page, and on the page of one of its packs", () => {
    addPack("sqlfluff", "SQL", 2, "language");
    for (const id of ["sqlfluff:rule-01", "sqlfluff:rule-02"]) { const stored = (data.rules as Map<string, StoredRule>).get(id)!; stored.rule.scope = { include: ["**/*.sql"], exclude: [] }; stored.languages = ["sql"]; }
    expect(labels()[0]).toEqual(["Languages", ["Python", "SQL"]]);
    open("language", "python");
    expect(labels()[0]).toEqual(["Languages", ["Python", "Python pack", "Django", "SQL"]]);
    expect(first().map(i => [i.sub === true, i.current])).toEqual([[false, true], [true, false], [true, false], [false, false]]);
    open("pack", "django");
    expect(first().map(i => [i.label, i.current])).toEqual([["Python", false], ["Python pack", false], ["Django", true], ["SQL", false]]);
    open("pack", "sqlfluff");
    expect(labels()[0]).toEqual(["Languages", ["Python", "SQL", "SQL pack"]]);
  });

  it("lists five of a language's packs, the ones with the most violations first, then a line to the rest; the pack shown is always listed", () => {
    for (const [id, name] of [["alembic", "Alembic"], ["celery", "Celery"], ["fastapi", "FastAPI"], ["pydantic", "Pydantic"], ["pytest", "Pytest"]] as Array<[string, string]>) addPack(id, name, 3);
    data.activity = { "pytest:rule-01": { distinctViolations: 9 } };
    expect(first().map(i => i.label)).toEqual(["Python", "Pytest", "Alembic", "Celery", "FastAPI", "Pydantic", "2 more packs"]);
    expect(first().at(-1)).toMatchObject({ hash: "language/python", sub: true, more: true, n: null });
    open("pack", "django");
    expect(first().map(i => i.label)).toEqual(["Python", "Pytest", "Alembic", "Celery", "FastAPI", "Pydantic", "Django", "1 more pack"]);
  });

  it("lists the packs under a label per kind when no pack brings a language in", () => {
    data.rules = new Map([rule("acme:logger", "acme"), rule("dj:n-plus-one", "django")].map(r => [r.rule.id, r]));
    expect(labels()).toEqual([["Languages", ["Python"]], ["Frameworks", ["Django"]], ["Repository", ["Acme platform"]]]);
    // With packs of one kind only there is nothing to tell apart.
    const one = menuItems().slice(0, 1);
    expect(menuGroups(one)).toEqual([{ label: null, items: one }]);
  });

  it("counts the folded custom packs' rules that are on, across them", () => {
    const custom = menuCustomPacks(menuItems());
    expect(customPacksCount(custom)).toEqual({ short: "1/1", long: "1 of 1 rules on, in 1 custom packs" });
  });
});

describe("Add rule packs", () => {
  it("files the packs under the first language each says it is for, in the catalog's order, the rest under More; one group has no titles", () => {
    const languages: Record<string, string[]> = {
      react: ["javascript", "typescript"], typescript: ["typescript", "javascript"], django: ["python"], acme: [], python: ["python"], sql: ["sql"],
      blade: ["php", "blade"], complexity: ["python", "typescript", "javascript", "php", "blade", "rust", "vue", "java"],
    };
    const packs = ["react", "typescript", "django", "acme", "python", "sql", "blade", "complexity"].map(id => ({ id, languages: languages[id]! }));
    expect(packsByLanguage(packs)!.map(([name, list]) => [name, list.map(p => p.id)])).toEqual([
      ["Python", ["django", "python"]], ["JavaScript and TypeScript", ["react", "typescript"]], ["PHP", ["blade"]], ["SQL", ["sql"]], ["More", ["acme", "complexity"]],
    ]);
    expect(filedLanguage({ languages: ["typescript", "javascript"] })).toBe("javascript");
    // A pack that says no languages, as a third party's may, or that is for many, is no one language's.
    expect(filedLanguage({})).toBeNull();
    expect(packsByLanguage([{ id: "django", languages: ["python"] }, { id: "python", languages: ["python"] }])).toBeNull();
  });
});
