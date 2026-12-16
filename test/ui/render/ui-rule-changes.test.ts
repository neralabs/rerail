import { afterEach, describe, expect, it } from "vitest";
import { changeCounts, changedParts, changedSince, deletedText, editedCopyIn, editedIn, lastEditedAt, setToText } from "../../../ui/render/rule-changes.js";
import { data } from "../../../ui/state.js";
import { toStoredRules } from "../../../ui/poll.js";

const DAY = 24 * 60 * 60 * 1000;
const SEEN = 10 * DAY;

type Extra = { addedAt?: number; updatedAt?: number | null; copiedFromRuleId?: string | null; enabled?: boolean; mode?: string; origin?: string };
const rule = (id: string, extra: Extra = {}) => ({
  kind: "code", origin: extra.origin ?? "user", enabled: extra.enabled ?? true,
  rule: { id, title: id, mode: extra.mode ?? "steer", description: "d", clauses: [{ id: "main", violation: { message: `${id} says` } }] },
  addedAt: extra.addedAt ?? SEEN - DAY, updatedAt: extra.updatedAt ?? null, copiedFromRuleId: extra.copiedFromRuleId ?? null,
});
const ids = (rules: ReadonlyArray<{ rule: { id: string } }>) => rules.map(stored => stored.rule.id);

describe("the rules created by you that changed since the notice was last dismissed", () => {
  it("counts a rule added since then as added, and leaves out one added before", () => {
    const changes = changedSince([rule("new", { addedAt: SEEN + 1 }), rule("old")], SEEN);
    expect(ids(changes.added)).toEqual(["new"]);
    expect(changes.edited).toEqual([]);
  });

  it("counts an edited copy of another rule as edited, not added", () => {
    const changes = changedSince([rule("no-any-copy", { addedAt: SEEN + 1, copiedFromRuleId: "no-any" })], SEEN);
    expect(changes.added).toEqual([]);
    expect(ids(changes.edited)).toEqual(["no-any-copy"]);
  });

  it("counts a rule of yours edited in place since then as edited", () => {
    const changes = changedSince([rule("mine", { updatedAt: SEEN + 5 }), rule("untouched", { updatedAt: SEEN - DAY })], SEEN);
    expect(ids(changes.edited)).toEqual(["mine"]);
  });

  it("counts a rule both added and edited since then once, as added", () => {
    const changes = changedSince([rule("new", { addedAt: SEEN + 1, updatedAt: SEEN + 9 })], SEEN);
    expect(ids(changes.added)).toEqual(["new"]);
    expect(changes.edited).toEqual([]);
  });

  it("leaves out a pack's rules, which the dashboard's own switches change", () => {
    const changes = changedSince([rule("eslint-no-debugger", { origin: "pack", addedAt: SEEN + 1 })], SEEN);
    expect(changes).toEqual({ added: [], edited: [] });
  });

  it("says how many of each", () => {
    expect(changeCounts({ added: [rule("a"), rule("b")], edited: [rule("c")] })).toBe("2 added and 1 edited");
    expect(changeCounts({ added: [rule("a")], edited: [] })).toBe("1 added");
    expect(changeCounts({ added: [], edited: [rule("c")] })).toBe("1 edited");
  });
});

describe("how the changed rules are set", () => {
  it("is one clause when they are all set alike", () => {
    expect(setToText([rule("a"), rule("b")])).toBe("set to Steer");
    expect(setToText([rule("a", { mode: "log" })])).toBe("set to Log only");
  });

  it("counts each setting when they differ, a rule switched off included", () => {
    expect(setToText([rule("a"), rule("b"), rule("c", { mode: "log" })])).toBe("2 set to Steer, 1 set to Log only");
    expect(setToText([rule("a"), rule("b", { enabled: false })])).toBe("1 set to Steer, 1 off");
  });
});

describe("a rule's last edit", () => {
  it("is when a rule created by you was edited after it was added", () => {
    expect(lastEditedAt(rule("mine", { addedAt: 100, updatedAt: 250 }))).toBe(250);
  });

  it("is nothing for a rule never edited, and for a pack's rule", () => {
    expect(lastEditedAt(rule("mine", { addedAt: 100, updatedAt: 100 }))).toBeNull();
    expect(lastEditedAt(rule("mine", { addedAt: 100, updatedAt: null }))).toBeNull();
    expect(lastEditedAt(rule("eslint-no-debugger", { origin: "pack", addedAt: 100, updatedAt: 250 }))).toBeNull();
  });
});

describe("an edited copy", () => {
  it("is found for its original, the newest when there are several", () => {
    const original = rule("no-any", { origin: "pack" });
    const rules = [original, rule("no-any-copy", { copiedFromRuleId: "no-any", addedAt: 5 }), rule("no-any-copy-2", { copiedFromRuleId: "no-any", addedAt: 9 })];
    expect(editedCopyIn(rules, original)?.rule.id).toBe("no-any-copy-2");
    expect(editedCopyIn(rules, rule("other", { origin: "pack" }))).toBeNull();
  });

  it("runs in its original's place only while it is on", () => {
    const original = rule("no-any", { origin: "pack", enabled: false });
    const rules = [original, rule("no-any-copy", { copiedFromRuleId: "no-any", addedAt: 5 }), rule("no-any-copy-2", { copiedFromRuleId: "no-any", addedAt: 9, enabled: false })];
    expect(editedCopyIn(rules, original)?.rule.id).toBe("no-any-copy");
    expect(editedCopyIn(rules.slice(0, 1).concat(rules[2]!), original)).toBeNull();
  });

  it("names the parts of the details an edit changed, in the details' order", () => {
    const was = rule("no-debugger", { origin: "pack" });
    const now = rule("no-debugger-copy", { copiedFromRuleId: "no-debugger" });
    now.rule.clauses = [{ id: "main", violation: { message: "Remove this debugger statement." } }];
    Object.assign(now.rule, { scope: { include: ["**/*.ts"], exclude: ["scripts/**"] } });
    expect(changedParts(was, now)).toEqual(["What your coding agent is told", "Where it applies"]);
    expect(changedParts(was, { ...was })).toEqual([]);
    expect(changedParts(was, rule("no-debugger-copy", { mode: "log" }))).toContain("Enforcement");
  });

  it("reads which rule it was edited from off the rules answer", () => {
    // Two entries of `GET /api/repository/rules`, as the daemon sends them: an edited copy names its original, any other rule null.
    const entry = (id: string, copiedFromRuleId: string | null) => ({
      kind: "code", rule: { id, mode: "steer", clauses: [] }, folder: "", on: true, mode: "steer",
      source: { kind: "library_rule", id, packId: null }, languages: [], onSource: { by: "rule-default" }, modeSource: { by: "rule-default" },
      suppressions: "honour", suppressionsSource: { by: "rule-default" }, config: null, configSource: {}, configError: null,
      revision: 2, payloadHash: "sha256:0", addedAt: 1, updatedAt: 1, copiedFromRuleId,
    });
    const stored = toStoredRules([entry("no-console-copy", "no-console"), entry("agents-rule", null)]);

    expect(stored.get("no-console-copy")!.copiedFromRuleId).toBe("no-console");
    expect(stored.get("agents-rule")!.copiedFromRuleId).toBeNull();
  });
});

describe("a pack's rules that were edited, and deleting an edited copy", () => {
  const PACKS = [{ id: "javascript", name: "JavaScript", category: "language", rules: [{ id: "no-debugger", title: "No debugger" }, { id: "no-console", title: "No console" }] }];
  const original = (id: string, enabled = false) => ({ ...rule(id, { origin: "pack", enabled }), source: { kind: "pack", id: "javascript" } });
  const load = (...rules: Array<ReturnType<typeof rule>>) => {
    Object.assign(data, { loaded: true, packs: PACKS, rules: new Map(rules.map(stored => [stored.rule.id, stored])) });
  };
  afterEach(() => { Object.assign(data, { loaded: false, packs: [], rules: new Map() }); });

  it("names the pack's rules that are off while an edited copy that is on runs in their place", () => {
    load(original("no-debugger"), rule("no-debugger-copy", { copiedFromRuleId: "no-debugger" }),
      original("no-console"), rule("no-console-copy", { copiedFromRuleId: "no-console", enabled: false }));
    expect(editedIn({ id: "javascript" }).map(({ original: o, copy }) => [o.rule.id, copy.rule.id])).toEqual([["no-debugger", "no-debugger-copy"]]);
    expect(editedIn({ id: "python" })).toEqual([]);
  });

  it("leaves out a rule switched back on: both run, and nothing here is off", () => {
    load(original("no-debugger", true), rule("no-debugger-copy", { copiedFromRuleId: "no-debugger" }));
    expect(editedIn({ id: "javascript" })).toEqual([]);
  });

  it("says, once an edited copy is deleted, that its original is still off and where", () => {
    const copy = rule("no-debugger-copy", { copiedFromRuleId: "no-debugger" });
    load(original("no-debugger"), copy);
    expect(deletedText(copy, "acme-web")).toBe("Deleted from acme-web. “no-debugger” is still off in JavaScript: turn it on there to go back.");
    load(original("no-debugger", true), copy);
    expect(deletedText(copy, "acme-web")).toBe("Deleted from acme-web.");
    expect(deletedText(rule("mine"), "acme-web")).toBe("Deleted from acme-web.");
  });
});
