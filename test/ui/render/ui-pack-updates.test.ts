import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { data, ui } from "../../../ui/state.js";
import { toPackUpdates } from "../../../ui/models/pack-updates.js";
import { clearCriteria, criteria, pageShown, tick } from "../../../ui/models/rule-search.js";
import { bulkBar, lastUpdateRow, packUpdateActions, packUpdateNote, packUpdateNotice, removedMark, rowMark, updateRows } from "../../../ui/render/pack-updates.js";
import { historyTitle } from "../../../ui/history-model.js";
import { installDom, StubDomNode } from "../support/dom-stub.js";
import type * as Shell from "../../../ui/shell.js";

const { go, setMode, setEnabled } = vi.hoisted(() => ({ go: vi.fn(), setMode: vi.fn(), setEnabled: vi.fn() }));
// No page behind these pieces: a link's route, and the writes of the line over the new rules, are read off the calls.
vi.mock("../../../ui/shell.js", async importOriginal => ({ ...(await importOriginal<typeof Shell>()), invalidate: () => {}, go, writes: { setMode, setEnabled } }));

const NOW = Date.UTC(2026, 11, 10, 12);
const DEC_3 = Date.UTC(2026, 11, 3, 12);
const NOV_24 = Date.UTC(2026, 10, 24, 12);
const DAY = 24 * 60 * 60 * 1000;

interface StoredRule {
  kind: string;
  origin: "pack";
  source: { kind: "pack"; id: string; packId: string };
  folders: string[];
  enabled: boolean;
  languages: string[];
  rule: { id: string; mode: string; clauses: unknown[] };
}
const rule = (id: string, packId: string, fields: { enabled?: boolean; mode?: string } = {}): StoredRule => ({
  kind: "file", origin: "pack", source: { kind: "pack", id: packId, packId }, folders: [""], enabled: fields.enabled ?? true, languages: ["python"],
  rule: { id, mode: fields.mode ?? "steer", clauses: [{ id: "c", violation: { message: id } }] },
});
const pack = (id: string, name: string, rules: Array<[string, string?]>) => ({
  id, name, category: "language", publisher: "rerail", covers: `${name} rules.`, languages: [],
  rules: rules.map(([rid, mode = "steer"]) => ({ id: rid, title: `Title of ${rid}`, group: name, mode, on: true })),
});
const december = (more: object = {}) => ({
  at: DEC_3, core: { from: "0.3.6", to: "0.3.7" },
  packs: [
    {
      id: "python", name: "Python", from: "0.3.2", to: "0.4.0", added: ["py:new-a", "py:new-b"], updated: [{ id: "py:updated", change: "It now reads async functions too." }],
      removed: [{ id: "py:gone", title: "Use X | Y in isinstance", why: "Ruff retired this check.", violations: 14 }, { id: "py:quiet", title: "Quiet rule", why: "", violations: 0 }], moved: [],
    },
    { id: "django", name: "Django", from: "0.2.0", to: "0.3.0", added: ["dj:new"], updated: [], removed: [], moved: [{ id: "drf:page-size", from: "drf" }] },
  ],
  retired: [{ id: "drf", name: "Django REST framework", into: "django" }],
  ...more,
});
const november = { at: NOV_24, core: { from: "0.3.5", to: "0.3.6" }, packs: [{ id: "python", name: "Python", from: "0.3.1", to: "0.3.2", added: ["py:older-new"], updated: [], removed: [], moved: [] }], retired: [] };

const stored = (id: string) => (data.rules as Map<string, StoredRule>).get(id)!;
const all = () => [...(data.rules as Map<string, StoredRule>).values()];
const python = () => (data.packs as Array<{ id: string }>).find(p => p.id === "python")!;
const text = (node: unknown) => (node as StubDomNode).textContent;
const links = (node: unknown, act: string) => (node as StubDomNode).findAll(n => n.getAttribute("data-act") === act).map(n => [n.textContent, n.getAttribute("data-i")]);
const ui2 = ui as unknown as { view: string; pack: string | null; language: string | null; query: string; range: number };
let kept: Record<string, string>;
let repo = 0;

beforeEach(() => {
  vi.useFakeTimers();
  vi.setSystemTime(NOW);
  installDom();
  kept = {};
  vi.stubGlobal("localStorage", { getItem: (key: string) => kept[key] ?? null, setItem: (key: string, value: string) => { kept[key] = value; } });
  data.packs = [pack("python", "Python", [["py:new-a"], ["py:new-b", "log"], ["py:updated"], ["py:older-new"], ["py:plain"]]), pack("django", "Django", [["dj:new"], ["drf:page-size"]])];
  data.attachedPacks = new Map([["python", [""]], ["django", [""]]]);
  data.rules = new Map([
    rule("py:new-a", "python"), rule("py:new-b", "python", { mode: "log" }), rule("py:updated", "python"), rule("py:older-new", "python"), rule("py:plain", "python"),
    rule("dj:new", "django"), rule("drf:page-size", "django"),
  ].map(r => [r.rule.id, r]));
  data.activity = {};
  data.activityAll = {};
  data.loaded = true;
  // A repository of its own for each test: a notice closed in one is not closed in the next.
  repo += 1;
  data.repository = { repositoryKey: `repo-${repo}`, name: "shop" } as never;
  data.packUpdates = toPackUpdates([december()]);
  Object.assign(ui2, { view: "pack", pack: "python", language: null, query: "" });
  pageShown();
  go.mockClear(); setMode.mockClear(); setEnabled.mockClear();
});

afterEach(() => {
  clearCriteria();
  Object.assign(ui2, { view: "overview", pack: null, language: null, query: "" });
  pageShown();
  data.rules = new Map();
  data.packs = [];
  data.attachedPacks = new Map();
  data.packUpdates = [];
  data.repository = null as never;
  data.loaded = false;
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

describe("Overview's notice of what the updates changed", () => {
  it("shows nothing while Rerail has recorded no update", () => {
    data.packUpdates = [];
    expect(packUpdateNotice()).toBeNull();
    expect(packUpdateNote(python())).toBeNull();
    expect(lastUpdateRow()).toBeNull();
  });

  it("says what Rerail updated, counts the rules, and links each pack and the release notes", () => {
    const notice = packUpdateNotice();
    expect(text(notice)).toContain("Rerail updated to 0.3.7 on Dec 3, and updated 2 rule packs: Python and Django.");
    expect(text(notice)).toContain("3 new rules: 2 steer and 1 logs only. 1 rule that was on was updated. 2 rules that were on were removed.");
    expect(text(notice)).toContain("Rerail retired the Django REST framework pack. Its 1 rule is in Django now, with its settings and history.");
    expect(text(notice)).toContain("New rules start as their pack sets them. See the new and updated rules in Python and Django.");
    expect(links(notice, "pushowpack")).toEqual([["Python", "python"], ["Django", "django"]]);
    expect(links(notice, "purecordopen")).toEqual([["2 rules that were on", ""]]);
    const notes = (notice as unknown as StubDomNode).findAll(n => n.tag === "a");
    expect(notes.map(a => [a.textContent, a.getAttribute("href")])).toEqual([["What’s new in Rerail 0.3.7 ↗", "https://github.com/neralabs/rerail/releases/tag/v0.3.7"]]);
  });

  it("makes the counts the links when one pack was updated", () => {
    data.packUpdates = toPackUpdates([december({ packs: december().packs.slice(0, 1), retired: [] })]);
    const notice = packUpdateNotice();
    expect(links(notice, "pushownew")).toEqual([["2 new rules", "python"]]);
    expect(links(notice, "pushowupdated")).toEqual([["1 rule that was on", "python"]]);
  });

  it("stops saying new rules start as their pack sets them once a person set one another way", () => {
    stored("py:new-a").enabled = false;
    expect(text(packUpdateNotice())).not.toContain("New rules start as their pack sets them.");
  });

  it("stays closed once dismissed, until a later update", () => {
    packUpdateActions.pudismiss();
    expect(packUpdateNotice()).toBeNull();
    // A pack's own notice has its own ✕.
    expect(packUpdateNote(python())).not.toBeNull();
    vi.setSystemTime(NOW + DAY);
    data.packUpdates = toPackUpdates([{ ...november, at: NOW + DAY - 1000 }, december()]);
    expect(packUpdateNotice()).not.toBeNull();
  });

  it("goes away with the marks, 30 days after the update", () => {
    vi.setSystemTime(DEC_3 + 31 * DAY);
    expect(packUpdateNotice()).toBeNull();
    expect(packUpdateNote(python())).toBeNull();
  });
});

describe("a pack's notice", () => {
  it("names the pack and its version, and has one link that ticks New and Updated", () => {
    const note = packUpdateNote(python());
    expect(text(note)).toContain("Rerail updated the Python pack to 0.4.0 on Dec 3.");
    expect(text(note)).toContain("2 new rules: 1 steers and 1 logs only. 1 rule that was on was updated. 2 rules that were on were removed.");
    expect(links(note, "pushowpack")).toEqual([["Show the new and updated rules", "python|new,updated"]]);
  });

  it("offers the way back while the Update filter lists those rules", () => {
    tick("update:new", true);
    tick("update:updated", true);
    expect(links(packUpdateNote(python()), "pushowpack")).toEqual([["Show all rules", "python|"]]);
  });

  it("opens the pack's page with the link's ticks and nothing else applied", () => {
    tick("risk:correctness", true);
    packUpdateActions.pushowpack("django|new");
    expect([...criteria.update]).toEqual(["new"]);
    expect(criteria.risk.size).toBe(0);
    expect(go).toHaveBeenCalledWith(expect.objectContaining({ view: "pack", pack: "django" }));
  });

  it("counts the pack's own updates when more than one is still marked", () => {
    data.packUpdates = toPackUpdates([december(), november]);
    expect(text(packUpdateNote(python()))).toContain("Rerail updated the Python pack 2 times since Nov 24. It is on 0.4.0 now.");
  });

  it("can be closed on its own", () => {
    packUpdateActions.pudismisspack("python");
    expect(packUpdateNote(python())).toBeNull();
    expect(packUpdateNotice()).not.toBeNull();
  });
});

describe("a rule's row and details", () => {
  it("labels a row New or Updated, with the update's date and until when", () => {
    const span = new StubDomNode("span") as unknown as HTMLElement;
    rowMark(span, stored("py:new-a"));
    expect([text(span), span.getAttribute("data-kind"), span.getAttribute("title")]).toEqual(["New", "new", "New with the Rerail update on Dec 3. Marked until Jan 2."]);
    rowMark(span, stored("py:updated"));
    expect([text(span), span.getAttribute("data-kind")]).toEqual(["Updated", "updated"]);
    rowMark(span, stored("py:plain"));
    expect(span.hidden).toBe(true);
  });

  it("says in a rule's details when it arrived or was updated, and what the update changed", () => {
    const day = () => "Dec 3, 2026";
    expect(updateRows([["Added", "Dec 1, 2026"]], stored("py:new-a"), day)).toEqual([["Added", "Dec 3, 2026, with a Rerail update (Python 0.4.0)"]]);
    expect(updateRows([["Added", "Oct 2, 2026"]], stored("py:updated"), day)).toEqual([
      ["Added", "Oct 2, 2026"], ["Updated", "Dec 3, 2026, with a Rerail update (Python 0.3.2 → 0.4.0)"], ["What the update changed", "It now reads async functions too."]]);
    expect(updateRows([["Added", "Oct 2, 2026"]], stored("drf:page-size"), day)).toEqual([
      ["Added", "Oct 2, 2026"], ["Moved", "Dec 3, 2026, from the Django REST framework pack, with a Rerail update (Django 0.2.0 → 0.3.0)"]]);
    expect(updateRows([["Added", "Oct 2, 2026"]], stored("py:plain"), day)).toEqual([["Added", "Oct 2, 2026"]]);
  });

  it("keeps the details after the marks end", () => {
    vi.setSystemTime(DEC_3 + 31 * DAY);
    expect(updateRows([["Added", "x"]], stored("py:updated"), () => "Dec 3, 2026")).toHaveLength(3);
  });
});

describe("the new rules, set together", () => {
  const table = () => { const parent = new StubDomNode("div"), el = new StubDomNode("div"); parent.append(el); return { parent, el }; };
  const barOf = (parent: StubDomNode) => parent.children.find(node => node.className.includes("newbar"));

  it("shows only while the Update filter lists the new rules", () => {
    const { parent, el } = table();
    bulkBar(el as unknown as HTMLElement, all(), python());
    expect(barOf(parent)).toBeUndefined();
    tick("update:updated", true);
    bulkBar(el as unknown as HTMLElement, all(), python());
    expect(barOf(parent)).toBeUndefined();
  });

  it("says how the new rules that show are set, and sets the steering ones to Log only", () => {
    const { parent, el } = table();
    tick("update:new", true);
    bulkBar(el as unknown as HTMLElement, all().filter(r => r.source.id === "python"), python());
    const bar = barOf(parent)!;
    expect(bar.textContent).toContain("2 new rules: 1 steers and 1 logs only.");
    expect(bar.findButtons().map(b => b.textContent)).toEqual(["Set the 1 to Log only", "Turn all 2 off"]);
    packUpdateActions.putolog();
    expect(setMode).toHaveBeenCalledWith(["py:new-a"], "log", "Changed 1 new rule from Steer to Log", "Couldn’t set the new rules to Log only");
    packUpdateActions.puoff();
    expect(setEnabled).toHaveBeenCalledWith(["py:new-a", "py:new-b"], false, "2 new rules are off.", "Couldn’t turn the new rules off");
  });

  it("offers Steer again only for the rules their pack starts on Steer", () => {
    const { parent, el } = table();
    stored("py:new-a").rule.mode = "log";
    tick("update:new", true);
    bulkBar(el as unknown as HTMLElement, all().filter(r => r.source.id === "python"), python());
    expect(barOf(parent)!.findButtons().map(b => b.textContent)).toEqual(["Set 1 back to Steer", "Turn all 2 off"]);
    packUpdateActions.putosteer();
    expect(setMode).toHaveBeenCalledWith(["py:new-a"], "steer", "Changed 1 new rule from Log to Steer", "Couldn’t set the new rules to Steer");
  });
});

describe("Settings' record of the last update", () => {
  it("lists each updated pack with its versions and counts, and names the removed rules behind one click", () => {
    const row = lastUpdateRow();
    expect(text(row)).toContain("Rerail 0.3.6 → 0.3.7. In shop, it updated 2 rule packs:");
    expect(text(row)).toContain("Python 0.3.2 → 0.4.0: 2 new rules, 1 updated rule, 2 removed rules.");
    expect(text(row)).toContain("Django 0.2.0 → 0.3.0: 1 new rule, 1 rule from the Django REST framework pack, which Rerail retired.");
    expect(text(row)).toContain("Rerail marks these rules New and Updated until Jan 2.");
    expect(text(row)).toContain("Dec 3, 2026");
    expect(text(row)).not.toContain("Use X | Y in isinstance");
    expect((row as unknown as StubDomNode).findButtons("purecord").map(b => b.textContent)).toEqual(["Show the 2 removed rules"]);
    expect(links(row, "pushowpack")).toEqual([["2 new rules", "python|new"], ["1 updated rule", "python|updated"], ["1 new rule", "django|new"], ["1 rule", "django|moved"]]);
  });

  it("names each removed rule with why it went, and links the violations it had", () => {
    packUpdateActions.purecord();
    const row = lastUpdateRow();
    expect(text(row)).toContain("2 removed rules, which Rerail no longer checks for:");
    expect(text(row)).toContain("Use X | Y in isinstance. Ruff retired this check. 14 violations in History");
    expect(text(row)).toContain("Quiet rule.");
    // A removed rule that had no violations has nothing to open.
    expect(links(row, "puhistory")).toEqual([["14 violations in History", "py:gone"]]);
    packUpdateActions.purecord();
  });

  it("is a snapshot: its counts do not move when a person changes a rule afterwards", () => {
    stored("py:new-a").enabled = false;
    (data.rules as Map<string, StoredRule>).delete("py:updated");
    expect(text(lastUpdateRow())).toContain("Python 0.3.2 → 0.4.0: 2 new rules, 1 updated rule, 2 removed rules.");
  });

  it("stays after the marks end, with its counts as plain text", () => {
    vi.setSystemTime(DEC_3 + 31 * DAY);
    const row = lastUpdateRow();
    expect(text(row)).toContain("Rerail marked these rules New and Updated until Jan 2.");
    expect(links(row, "pushowpack")).toEqual([]);
  });

  it("ticks one update's own rules while more than one update is marked, and lists the earlier one", () => {
    data.packUpdates = toPackUpdates([december(), november]);
    const row = lastUpdateRow();
    expect(links(row, "pushowpack").slice(0, 2)).toEqual([["2 new rules", `python|new@${DEC_3}`], ["1 updated rule", `python|updated@${DEC_3}`]]);
    expect(text(row)).toContain("Earlier updates in the last 30 days:");
    expect(text(row)).toContain("Nov 24: Rerail 0.3.5 → 0.3.6. Python 0.3.1 → 0.3.2: 1 new rule. Marked until Dec 24.");
  });

  it("says so when the update moved no rule pack here", () => {
    data.packUpdates = toPackUpdates([{ at: DEC_3, core: { from: "0.3.6", to: "0.3.7" }, packs: [], retired: [] }]);
    expect(text(lastUpdateRow())).toContain("Rerail 0.3.6 → 0.3.7. It updated no rule pack in shop.");
  });
});

describe("History of a rule an update removed", () => {
  it("names the rule and says the update removed it, in place of “Deleted rule”", () => {
    expect(historyTitle("py:gone")).toBe("Use X | Y in isinstance");
    expect(text(removedMark("py:gone"))).toBe("Removed with the Rerail update on Dec 3. Ruff retired this check.");
    expect(removedMark("py:plain")).toBeNull();
    expect(historyTitle("someone-deleted-this")).toBe("someone-deleted-this");
  });

  it("opens History on the rule since install, so the list holds every violation the link counted", () => {
    ui2.range = 7;
    packUpdateActions.puhistory("py:gone");
    expect(ui2.range).toBeGreaterThan(30);
    expect(go).toHaveBeenCalledWith(expect.objectContaining({ view: "history" }));
  });
});
