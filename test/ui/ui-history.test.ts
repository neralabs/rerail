import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { activityWindow, data, ui } from "../../ui/state.js";
import {
  filterRanked, findingsOwner, foundLabel, historyEmpty, historyRuleId, outcomesOf, rankedRules, steerOutcome, steerSummary, unattributedOf,
} from "../../ui/history-model.js";
import { parseRoute } from "../../ui/routes.js";

const NONE = { measured: true, violations: 0, sessions: 0, lastSeenAt: null, audits: 0, loggedViolations: 0, declinedViolations: 0, declinedLoggedViolations: 0, unattributedViolations: 0, rerails: 0 };
const fired = (violations: number, extra: object = {}) => ({ ...NONE, violations, audits: 1, ...extra });

const storedRule = (id: string, title: string, enabled = true) => ({
  kind: "file",
  origin: "user",
  source: { kind: "library_rule", id, packId: null },
  folders: [""],
  enabled,
  rule: { id, mode: "steer", clauses: [{ violation: { message: title } }] },
});

// Each case's activity answers the selected range, unless the case selects another range after it.
beforeEach(() => {
  data.activityWindow = activityWindow();
});

afterEach(() => {
  data.rules = new Map();
  data.rulesAnswered = false;
  data.activity = {};
  data.activityAll = {};
  data.activityWindow = null;
  data.activitySessions = null;
  data.activityAllSessions = null;
  ui.actRule = null;
  ui.histOutcome = "all";
  ui.histAttribution = null;
  ui.range = 7;
});

describe("History's rule list", () => {
  it("lists only rules with violations in the range, most distinct violations first, ties by title", () => {
    data.rules = new Map([["a", storedRule("a", "Beta")], ["b", storedRule("b", "Alpha")], ["c", storedRule("c", "Gamma")], ["d", storedRule("d", "Delta")]]);
    data.activity = { a: fired(2), b: fired(2), c: fired(5), d: fired(0) };

    expect(rankedRules().map(r => [r.id, r.count])).toEqual([["c", 5], ["b", 2], ["a", 2]]);
  });

  it("leaves out a rule that is not measured, and keeps one no longer here under its id", () => {
    data.rules = new Map([["a", storedRule("a", "Alpha")]]);
    data.rulesAnswered = true;
    data.activity = { a: fired(3, { measured: false }), gone: fired(1) };

    expect(rankedRules()).toEqual([{ id: "gone", title: "gone", origin: "No longer in this repo", count: 1, declined: 0, unattributed: 0 }]);
  });

  it("follows the range: the counts are the range's activity answer", () => {
    data.rules = new Map([["a", storedRule("a", "Alpha")], ["b", storedRule("b", "Beta")]]);
    data.activity = { a: fired(1), b: fired(4) };
    expect(rankedRules().map(r => r.id)).toEqual(["b", "a"]);

    data.activity = { a: fired(1) };
    expect(rankedRules().map(r => r.id)).toEqual(["a"]);
  });

  it("under Steered counts what was recorded on Steer or Block, under Logged what was recorded on Log, each ranked on its own", () => {
    data.rules = new Map([["a", storedRule("a", "Alpha")], ["b", storedRule("b", "Beta")], ["c", storedRule("c", "Gamma")]]);
    data.activity = { a: fired(5, { loggedViolations: 5 }), b: fired(4, { loggedViolations: 1 }), c: fired(2) };

    expect(rankedRules("steered").map(r => [r.id, r.count])).toEqual([["b", 3], ["c", 2]]);
    expect(rankedRules("logged").map(r => [r.id, r.count])).toEqual([["a", 5], ["b", 1]]);
    ui.histOutcome = "logged";
    expect(rankedRules().map(r => r.id)).toEqual(["a", "b"]);
  });

  it("counts each violation in one outcome: a declined one under Declined, never under Steered or Log only", () => {
    data.rules = new Map([["a", storedRule("a", "Alpha")], ["b", storedRule("b", "Beta")], ["c", storedRule("c", "Gamma")]]);
    data.activity = { a: fired(6, { loggedViolations: 1, declinedViolations: 2 }), b: fired(3, { declinedViolations: 3 }), c: fired(2) };

    expect(outcomesOf("a")).toEqual({ all: 6, logged: 1, steered: 3, unsent: 0, declined: 2 });
    expect(outcomesOf("b")).toEqual({ all: 3, logged: 0, steered: 0, unsent: 0, declined: 3 });
    expect(rankedRules("declined").map(r => [r.id, r.count])).toEqual([["b", 3], ["a", 2]]);
    expect(rankedRules("steered").map(r => [r.id, r.count])).toEqual([["a", 3], ["c", 2]]);
    // Whatever the chip, each row says how many of the rule's violations were declined.
    expect(rankedRules("all").map(r => [r.id, r.declined])).toEqual([["a", 2], ["b", 3], ["c", 0]]);
  });

  it("decides each violation once: Declined, else Log only (logged and steered by no audit), else Steered", () => {
    data.activity = { a: fired(5, { loggedViolations: 2, declinedViolations: 2 }), old: { ...fired(2), declinedViolations: undefined } };

    expect(outcomesOf("a")).toEqual({ all: 5, logged: 2, steered: 1, unsent: 0, declined: 2 });
    expect(outcomesOf("old")).toEqual({ all: 2, logged: 0, steered: 2, unsent: 0, declined: 0 });
    expect(outcomesOf("missing")).toEqual({ all: 0, logged: 0, steered: 0, unsent: 0, declined: 0 });
  });

  it("never counts more outcomes than violations, Declined first, from an answer whose figures overlap", () => {
    data.activity = { a: fired(3, { loggedViolations: 3, declinedViolations: 2, declinedLoggedViolations: 1 }) };

    expect(outcomesOf("a")).toEqual({ all: 3, logged: 1, steered: 0, unsent: 0, declined: 2 });
  });
});

describe("unattributed violations in History", () => {
  it("stay out of every outcome, and list beside the rule's figures under All only", () => {
    data.rules = new Map([["a", storedRule("a", "Alpha")], ["b", storedRule("b", "Beta")], ["c", storedRule("c", "Gamma")]]);
    data.activity = {
      a: fired(2, { unattributedViolations: 4 }),
      b: fired(0, { unattributedViolations: 3 }),
      c: fired(1, { loggedViolations: 1 }),
      off: fired(0, { measured: false, unattributedViolations: 5 }),
    };

    expect(outcomesOf("a")).toEqual({ all: 2, logged: 0, steered: 2, unsent: 0, declined: 0 });
    expect(unattributedOf("a")).toBe(4);
    expect(unattributedOf("off")).toBe(0);
    // A rule whose only violations in range are unattributed lists under All, after those with counted ones.
    expect(rankedRules("all").map(r => [r.id, r.count, r.unattributed])).toEqual([["a", 2, 4], ["c", 1, 0], ["b", 0, 3]]);
    expect(rankedRules("steered").map(r => r.id)).toEqual(["a"]);
    expect(rankedRules("logged").map(r => r.id)).toEqual(["c"]);
  });

  it("keep History from reading empty, in range or before it", () => {
    data.rules = new Map([["a", storedRule("a", "Alpha")]]);
    data.activity = { a: fired(0, { unattributedViolations: 1 }) };
    expect(historyEmpty()).toBeNull();

    data.activity = {};
    data.activityAll = { a: fired(0, { unattributedViolations: 1 }) };
    data.activityAllSessions = { started: 2, withViolations: 0 };
    expect(historyEmpty()).toEqual({ kind: "nothingInRange" });
  });

  it("are fetched apart: the filtered list is held under its own owner, from #history?attribution=unattributed", () => {
    expect(findingsOwner("lib:a")).toBe("lib:a");
    ui.histAttribution = parseRoute("#history?rule=lib:a&attribution=unattributed").attribution ?? null;
    expect(findingsOwner("lib:a")).toBe("lib:a\u0000unattributed");
  });
});

describe("History's rule search", () => {
  it("matches title, id or where the rule comes from, in any case, keeping the ranking", () => {
    data.rules = new Map([["lib:cents", storedRule("lib:cents", "Store money as cents")], ["lib:fetch", storedRule("lib:fetch", "No raw fetch")]]);
    data.activity = { "lib:cents": fired(1), "lib:fetch": fired(4), gone: fired(2) };
    const ranked = rankedRules();

    expect(filterRanked(ranked, "  MONEY ").map(r => r.id)).toEqual(["lib:cents"]);
    expect(filterRanked(ranked, "lib:").map(r => r.id)).toEqual(["lib:fetch", "lib:cents"]);
    expect(filterRanked(ranked, "custom rules").map(r => r.id)).toEqual(["lib:fetch", "lib:cents"]);
    expect(filterRanked(ranked, "")).toEqual(ranked);
    expect(filterRanked(ranked, "nothing like it")).toEqual([]);
  });
});

describe("History after the range changes", () => {
  it("does not list earlier activity as belonging to the selected range", () => {
    data.rules = new Map([["a", storedRule("a", "Alpha")]]);
    data.activity = { a: fired(2, { loggedViolations: 2, unattributedViolations: 1 }) };
    ui.range = 30;

    expect(rankedRules()).toEqual([]);
    expect(outcomesOf("a")?.all ?? 0).toBe(0);
    expect(unattributedOf("a")).not.toBe(1);

    data.activityWindow = activityWindow();
    expect(outcomesOf("a")?.all).toBe(2);
    expect(rankedRules().map(r => [r.id, r.count, r.unattributed])).toEqual([["a", 2, 1]]);
  });
});

describe("the rule History shows", () => {
  it("is the top-ranked rule before one is chosen, and none when nothing is listed", () => {
    data.activity = { a: fired(1), b: fired(3) };
    expect(historyRuleId()).toBe("b");

    data.activity = {};
    expect(historyRuleId()).toBeNull();
  });

  it("is the linked rule, even one with no violations in the range, from #history?rule= and legacy #activity?rule=", () => {
    data.activity = { a: fired(3) };
    for (const hash of ["#history?rule=lib%3Aquiet", "#activity?rule=lib:quiet"]) {
      ui.actRule = parseRoute(hash).filterRule ?? null;
      expect(historyRuleId()).toBe("lib:quiet");
    }
  });
});

describe("what History says with no rule to list", () => {
  it("says to add rules while none is on, whatever ran", () => {
    data.rules = new Map([["a", storedRule("a", "Alpha", false)]]);
    data.activityAllSessions = { started: 4, withViolations: 0 };

    expect(historyEmpty()).toEqual({ kind: "noRules" });
  });

  it("says nothing is in range, not that there is no history, while every rule is off", () => {
    data.rules = new Map([["a", storedRule("a", "Alpha", false)]]);
    data.activityAllSessions = { started: 4, withViolations: 2 };

    expect(historyEmpty()).toEqual({ kind: "nothingInRange" });
  });

  it("waits for a session while rules are on and none ran since install", () => {
    data.rules = new Map([["a", storedRule("a", "Alpha")]]);
    data.activityAllSessions = { started: 0, withViolations: 0 };

    expect(historyEmpty()).toEqual({ kind: "noSessions" });
  });

  it("counts the sessions since install when none logged a violation", () => {
    data.rules = new Map([["a", storedRule("a", "Alpha")]]);
    data.activitySessions = { started: 1, withViolations: 0 };
    data.activityAllSessions = { started: 6, withViolations: 0 };
    data.activityAll = { a: { ...NONE, audits: 6 } };

    expect(historyEmpty()).toEqual({ kind: "noViolations", sessions: 6 });
  });

  it("reads since install from its own answer, not the 7-day reply still in hand after Since install is chosen", () => {
    data.rules = new Map([["a", storedRule("a", "Alpha")]]);
    data.activitySessions = { started: 1, withViolations: 0 };
    data.activityAllSessions = { started: 6, withViolations: 0 };
    data.activityAll = { a: { ...NONE, audits: 6 } };
    ui.range = 9999;

    expect(historyEmpty()).toEqual({ kind: "noViolations", sessions: 6 });
  });

  it("is nothing in this range when violations exist only before it", () => {
    data.rules = new Map([["a", storedRule("a", "Alpha")]]);
    data.activityAllSessions = { started: 6, withViolations: 2 };
    data.activityAll = { a: fired(3) };

    expect(historyEmpty()).toEqual({ kind: "nothingInRange" });
  });

  it("is null once a rule is listed", () => {
    data.activity = { a: fired(1) };

    expect(historyEmpty()).toBeNull();
  });

  it("is null under a chip that lists nothing while other violations are in range", () => {
    ui.histOutcome = "steered";
    data.activity = { a: fired(2, { loggedViolations: 2 }) };

    expect(rankedRules()).toEqual([]);
    expect(historyEmpty()).toBeNull();
  });
});

// Decision 0793: a row is one violation, however many checks found it, and its steers are events.
describe("a History row's violation", () => {
  const steer = (delivered: boolean, ...declinedReasons: string[]) => ({ delivered, declinedReasons });

  it("says how many checks found it, and nothing for one", () => {
    expect([foundLabel(1), foundLabel(undefined), foundLabel(3), foundLabel(1_200)]).toEqual(["", "", "found 3 times", "found 1,200 times"]);
  });

  it("reads each steer Declined when a note answered it, else Steered when it reached the agent, else Not sent", () => {
    expect([steerOutcome(steer(true, "no")), steerOutcome(steer(false, "no")), steerOutcome(steer(true)), steerOutcome(steer(false))])
      .toEqual(["declined", "declined", "steered", "unsent"]);
  });

  it("sums its steers when it had more than one, a declined one among the steered", () => {
    expect(steerSummary([steer(true)])).toBe("");
    expect(steerSummary([steer(true), steer(true, "not this time")])).toBe("Steered 2× · declined 1×");
    expect(steerSummary([steer(false), steer(true), steer(false)])).toBe("Steered 1× · not sent 2×");
    expect(steerSummary([steer(false), steer(false)])).toBe("Not sent 2×");
  });
});
