import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { data, ui } from "../../../ui/state.js";
import {
  answeredLog, asPackSets, changesOf, countsOf, headline, isMoved, isNew, isUpdated, lastUpdate, MARK_DAYS, markedChanges, markedUpdates, marksEnd, marksOver,
  modesOf, removedBy, tickHas, tickLabel, tickListsNew, tickOf, toPackUpdates,
} from "../../../ui/models/pack-updates.js";
import { applied, choices, clearCriteria, matches, pageShown, tick } from "../../../ui/models/rule-search.js";

const DAY = 24 * 60 * 60 * 1000;
const NOW = Date.UTC(2026, 11, 10, 12);
const DEC_3 = Date.UTC(2026, 11, 3, 12);
const NOV_24 = Date.UTC(2026, 10, 24, 12);

interface StoredRule {
  kind: string;
  origin: "pack";
  source: { kind: "pack"; id: string; packId: string };
  folders: string[];
  enabled: boolean;
  languages: string[];
  rule: { id: string; mode: string; clauses: unknown[] };
}

/** A pack's rule as `poll.js` stores it. */
const rule = (id: string, packId: string, fields: { enabled?: boolean; mode?: string } = {}): StoredRule => ({
  kind: "file", origin: "pack", source: { kind: "pack", id: packId, packId }, folders: [""], enabled: fields.enabled ?? true, languages: ["python"],
  rule: { id, mode: fields.mode ?? "steer", clauses: [{ id: "c", violation: { message: id } }] },
});
/** A pack as the daemon lists it; each rule is `[id, the mode its pack starts it on, whether its pack starts it on]`. */
const pack = (id: string, name: string, rules: Array<[string, string?, boolean?]>) => ({
  id, name, category: "language", publisher: "rerail", covers: `${name} rules.`, languages: [],
  rules: rules.map(([rid, mode = "steer", on = true]) => ({ id: rid, title: `Title of ${rid}`, group: name, mode, on })),
});

/** The record of the update on Dec 3, as the daemon would send it: Rerail 0.3.6 → 0.3.7, and the Python and Django packs. */
const december = (more: object = {}) => ({
  at: DEC_3, core: { from: "0.3.6", to: "0.3.7" },
  packs: [
    {
      id: "python", name: "Python", from: "0.3.2", to: "0.4.0",
      added: ["py:new-steer", "py:new-log", "py:new-off"],
      updated: [{ id: "py:updated", change: "It now reads async functions too." }],
      removed: [{ id: "py:gone", title: "Use X | Y in isinstance", why: "Ruff retired this check.", violations: 14 }],
      moved: [],
    },
    { id: "django", name: "Django", from: "0.2.0", to: "0.3.0", added: [], updated: [], removed: [], moved: [{ id: "drf:page-size", from: "drf" }] },
  ],
  retired: [{ id: "drf", name: "Django REST framework", into: "django" }],
  ...more,
});
/** An earlier update, on Nov 24: the Python pack alone, with one new rule. */
const november = { at: NOV_24, core: { from: "0.3.5", to: "0.3.6" }, packs: [{ id: "python", name: "Python", from: "0.3.1", to: "0.3.2", added: ["py:older-new"], updated: [], removed: [], moved: [] }], retired: [] };

const all = () => [...(data.rules as Map<string, StoredRule>).values()];
const stored = (id: string) => (data.rules as Map<string, StoredRule>).get(id)!;
const ids = (rows: Array<{ rule: { id: string } }>) => rows.map(r => r.rule.id);
const said = (pieces: unknown[]) => pieces.join("");
/** What the updates still marked did to pack `id`. */
const changes = (id: string) => markedChanges().find(entry => entry.pack.id === id)!;
/** The Update filter's choices over `rules`, as `[value, label, count]`. */
const updateChoices = (rules: StoredRule[]) => choices(rules).update.flatMap(([, list]) => list);
const ui2 = ui as unknown as { view: string; pack: string | null; language: string | null; query: string };

beforeEach(() => {
  vi.useFakeTimers();
  vi.setSystemTime(NOW);
  data.packs = [
    pack("python", "Python", [["py:new-steer"], ["py:new-log", "log"], ["py:new-off", "steer", false], ["py:updated"], ["py:older-new"], ["py:plain"]]),
    pack("django", "Django", [["drf:page-size"], ["dj:plain"]]),
  ];
  data.attachedPacks = new Map([["python", [""]], ["django", [""]]]);
  data.rules = new Map([
    rule("py:new-steer", "python"), rule("py:new-log", "python", { mode: "log" }), rule("py:new-off", "python", { enabled: false }),
    rule("py:updated", "python"), rule("py:older-new", "python"), rule("py:plain", "python"),
    rule("drf:page-size", "django"), rule("dj:plain", "django"),
  ].map(r => [r.rule.id, r]));
  data.activity = {};
  data.activityAll = {};
  data.loaded = true;
  data.packUpdates = toPackUpdates([december()]);
  Object.assign(ui2, { view: "pack", pack: "python", language: null, query: "" });
  pageShown();
});

afterEach(() => {
  clearCriteria();
  Object.assign(ui2, { view: "overview", pack: null, language: null, query: "" });
  pageShown();
  data.rules = new Map();
  data.packs = [];
  data.attachedPacks = new Map();
  data.activityAll = {};
  data.packUpdates = [];
  data.loaded = false;
  vi.useRealTimers();
});

describe("the record of Rerail's updates, as the dashboard reads it", () => {
  it("shows nothing when the daemon sends no record", () => {
    expect(toPackUpdates(undefined)).toEqual([]);
    expect(toPackUpdates("soon")).toEqual([]);
    data.packUpdates = [];
    expect(lastUpdate()).toBeNull();
    expect(markedChanges()).toEqual([]);
    expect(isNew(stored("py:new-steer"))).toBe(false);
  });

  it("puts the newest update first, and leaves out an entry without a time", () => {
    const updates = toPackUpdates([november, { core: { from: "1", to: "2" } }, december()]);
    expect(updates.map(u => u.at)).toEqual([DEC_3, NOV_24]);
  });

  it("reads each pack's lists, and leaves out what is not shaped as one", () => {
    const update = toPackUpdates([{ at: DEC_3, core: { to: "0.3.7" }, packs: [{ id: "python", added: ["a", 7], updated: [{ id: "u" }, {}], removed: [{ id: "r" }], moved: "none" }, { name: "No id" }] }])[0]!;
    expect(update.core).toEqual({ from: "0.3.7", to: "0.3.7" });
    expect(update.packs).toHaveLength(1);
    expect(update.packs[0]).toMatchObject({ name: "python", added: ["a"], updated: [{ id: "u", change: "" }], moved: [] });
    // A removed rule without a name is named by its id; one without a count had no violations.
    expect(update.removed).toEqual([{ id: "r", packId: "python", title: "r", why: "", violations: 0 }]);
  });

  it("knows which update added a rule, updated it, or brought it from a retired pack", () => {
    expect(isNew(stored("py:new-steer"))).toBe(true);
    expect(isUpdated(stored("py:updated"))).toBe(true);
    expect(isMoved(stored("drf:page-size"))).toBe(true);
    // A rule of a retired pack was here all along: it is not new.
    expect(isNew(stored("drf:page-size"))).toBe(false);
    expect([isNew, isUpdated, isMoved].map(is => is(stored("py:plain")))).toEqual([false, false, false]);
  });

  it("finds a rule an update removed, with the name and the reason the record keeps", () => {
    expect(removedBy("py:gone")).toMatchObject({ rule: { title: "Use X | Y in isinstance", why: "Ruff retired this check.", violations: 14 }, update: { at: DEC_3 } });
    expect(removedBy("py:plain")).toBeNull();
  });
});

describe("how long an update's rules are marked", () => {
  it("marks them for 30 days from the update", () => {
    const update = lastUpdate()!;
    expect(MARK_DAYS).toBe(30);
    expect(marksEnd(update)).toBe(DEC_3 + 30 * DAY);
    expect(marksOver(update)).toBe(false);
    vi.setSystemTime(DEC_3 + 30 * DAY + 1);
    expect(marksOver(update)).toBe(true);
    expect(isNew(stored("py:new-steer"))).toBe(false);
    expect(markedChanges()).toEqual([]);
    // The record itself stays: Settings and a rule's details still say what the update did.
    expect(lastUpdate()).toBe(update);
  });

  it("ends each update's marks on its own date", () => {
    data.packUpdates = toPackUpdates([december(), november]);
    vi.setSystemTime(NOV_24 + 30 * DAY + 1);
    expect(markedUpdates().map(u => u.at)).toEqual([DEC_3]);
    expect(isNew(stored("py:older-new"))).toBe(false);
    expect(isNew(stored("py:new-steer"))).toBe(true);
  });
});

describe("what the updates did, per pack", () => {
  it("lists a pack's new, updated, removed and moved rules", () => {
    const python = changes("python"), django = changes("django");
    expect(python).toMatchObject({ pack: { id: "python", name: "Python", from: "0.3.2", to: "0.4.0" }, times: 1, at: DEC_3, since: DEC_3 });
    expect(ids(python.fresh)).toEqual(["py:new-steer", "py:new-log", "py:new-off"]);
    expect(ids(python.changed)).toEqual(["py:updated"]);
    expect(python.removed.map((r: { id: string }) => r.id)).toEqual(["py:gone"]);
    expect(ids(django.moved)).toEqual(["drf:page-size"]);
    expect(django.retired).toEqual([{ id: "drf", name: "Django REST framework", into: "django" }]);
  });

  it("counts every update still marked that moved the pack, from its first version to its last", () => {
    data.packUpdates = toPackUpdates([december(), november]);
    const python = changes("python");
    expect(python).toMatchObject({ pack: { from: "0.3.1", to: "0.4.0" }, times: 2, at: DEC_3, since: NOV_24 });
    expect(ids(python.fresh)).toEqual(["py:new-steer", "py:new-log", "py:new-off", "py:older-new"]);
  });

  it("leaves out a pack whose update changed no rule that counts here", () => {
    data.packUpdates = toPackUpdates([{ at: DEC_3, packs: [{ id: "python", name: "Python", from: "0.3.2", to: "0.3.3", added: [], updated: [], removed: [], moved: [] }] }]);
    expect(changesOf(data.packUpdates)).toEqual([]);
  });

  it("waits for the first reads", () => {
    data.loaded = false;
    expect(markedChanges()).toEqual([]);
  });
});

describe("what a notice says", () => {
  it("names Rerail's own version first, then the packs", () => {
    expect(headline(markedChanges())).toBe("Rerail updated to 0.3.7 on Dec 3, and updated 2 rule packs: Python and Django.");
    expect(headline(markedChanges().slice(0, 1))).toBe("Rerail updated to 0.3.7 on Dec 3, and updated the Python pack.");
  });

  it("names the packs alone when Rerail's own version did not move", () => {
    data.packUpdates = toPackUpdates([december({ core: { from: "0.3.7", to: "0.3.7" } })]);
    expect(headline(markedChanges().slice(0, 1))).toBe("Rerail updated the Python pack on Dec 3.");
  });

  it("counts the updates, and says since when, while more than one is marked", () => {
    data.packUpdates = toPackUpdates([december(), november]);
    expect(headline(markedChanges().slice(0, 1))).toBe("Rerail updated 2 times since Nov 24, and updated the Python pack.");
  });

  it("says how the new rules are set now, and counts the updated rules that were on", () => {
    const python = changes("python");
    expect(said(countsOf(python.fresh, python.changed))).toBe("3 new rules: 1 steers, 1 logs only and 1 is off. 1 rule that was on was updated.");
    expect(said(countsOf(python.fresh.slice(0, 1), python.changed))).toBe("1 new rule steers and 1 rule that was on was updated.");
    expect(said(countsOf(python.fresh.slice(0, 1), []))).toBe("1 new rule steers.");
    expect(said(countsOf([], python.changed))).toBe("1 rule that was on was updated.");
    expect(modesOf(python.fresh)).toEqual([[1, "steers"], [1, "logs only"], [1, "is off"]]);
  });

  it("turns a count into its link when asked", () => {
    const python = changes("python");
    const kinds: string[] = [];
    countsOf(python.fresh, python.changed, (kind: string, words: string) => { kinds.push(`${kind}: ${words}`); return words; });
    expect(kinds).toEqual(["new: 3 new rules", "updated: 1 rule that was on"]);
  });

  it("says first when the new rules were set to Log only at the update, with what they logged since", () => {
    data.packUpdates = toPackUpdates([december({ newRulesSetToLog: true })]);
    // The answer set the rule its pack starts on Steer to Log.
    stored("py:new-steer").rule.mode = "log";
    data.activityAll = { "py:new-steer": { measured: true, violations: 9 } };
    const python = changes("python");
    expect(ids(answeredLog(python.fresh))).toEqual(["py:new-steer"]);
    expect(said(countsOf(python.fresh, python.changed))).toBe(
      "Rerail added 3 new rules. 1 is set to Log only, as chosen at the update, and logged 9 violations since. 1 logs only and 1 is off, as their pack sets them. 1 rule that was on was updated.");
  });

  it("knows a rule still set as its pack starts it", () => {
    expect(asPackSets(stored("py:new-steer"))).toBe(true);
    expect(asPackSets(stored("py:new-off"))).toBe(true);
    stored("py:new-steer").rule.mode = "log";
    expect(asPackSets(stored("py:new-steer"))).toBe(false);
  });
});

describe("the Update filter", () => {
  const shown = () => ids(all().filter(matches));

  it("lists New, Updated and the retired pack's rules while a rule here answers to each", () => {
    expect(updateChoices(all().filter(r => r.source.id === "python"))).toEqual([["new", "New", 3], ["updated", "Updated", 1]]);
    expect(updateChoices(all().filter(r => r.source.id === "django"))).toEqual([["moved", "From the Django REST framework pack", 1]]);
  });

  it("has no choice once the marks have ended", () => {
    vi.setSystemTime(DEC_3 + 31 * DAY);
    expect(choices(all()).update).toEqual([["", []]]);
  });

  it("keeps the rules a tick lists, and widens with a second tick", () => {
    tick("update:new", true);
    expect(shown()).toEqual(["py:new-steer", "py:new-log", "py:new-off"]);
    tick("update:updated", true);
    expect(shown()).toEqual(["py:new-steer", "py:new-log", "py:new-off", "py:updated"]);
    expect(applied()).toEqual(expect.arrayContaining([["update:new", "New"], ["update:updated", "Updated"]]));
  });

  it("ticks one update's rules by that update's time, so a count opens the rules it counted", () => {
    data.packUpdates = toPackUpdates([december(), november]);
    const older = data.packUpdates[1]!;
    expect(tickOf("new", older)).toBe(`new@${NOV_24}`);
    expect(tickOf("new")).toBe("new");
    tick(`update:${tickOf("new", older)}`, true);
    expect(shown()).toEqual(["py:older-new"]);
    expect(tickLabel(tickOf("new", older))).toBe("New, update on Nov 24");
    expect(tickListsNew(tickOf("new", older))).toBe(true);
    expect(tickListsNew("updated")).toBe(false);
  });

  it("lets a tick for one update go once that update's marks have ended", () => {
    data.packUpdates = toPackUpdates([december(), november]);
    const value = tickOf("new", data.packUpdates[1]!);
    tick(`update:${value}`, true);
    vi.setSystemTime(NOV_24 + 31 * DAY);
    expect(tickHas(value, stored("py:older-new"))).toBe(false);
    expect(updateChoices(all()).map(choice => choice[0])).toEqual(["new", "updated", "moved"]);
  });
});
