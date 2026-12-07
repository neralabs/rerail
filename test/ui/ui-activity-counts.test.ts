import { afterEach, describe, expect, it } from "vitest";
import { activityWindow, data, fires, isAudited, totalFires, ui } from "../../ui/state.js";
import { violationOutcome, violationOutcomes } from "../../ui/derive.js";

const NONE = { measured: true, distinctViolations: 0, sessions: 0, lastSeenAt: null, audits: 0, loggedViolations: 0, rerails: 0 };

const storedRule = (id: string, mode: string, enabled: boolean) => ({
  kind: "file",
  origin: "user",
  source: { kind: "library_rule", id, packId: null },
  folders: [""],
  enabled,
  rule: { id, mode, clauses: [] },
});

afterEach(() => {
  data.rules = new Map();
  data.activity = {};
  data.activityAll = {};
  data.activityWindow = null;
  ui.range = 7;
});

describe("past violations keep the outcome they were recorded with", () => {
  it("labels a past violation by whether the agent was told, not by its rule's mode", () => {
    expect(violationOutcome({ mode: "steer", logged: false })).toBe("steered");
    expect(violationOutcome({ mode: "log", logged: true })).toBe("logged");
    // An audit in Log mode told the agent nothing, whatever the rule's mode.
    expect(violationOutcome({ mode: "steer", logged: true })).toBe("logged");
  });

  it("labels a Steer-mode violation steered only when a steer of it reached the agent, else not sent", () => {
    expect(violationOutcome({ mode: "steer", logged: false, delivered: true })).toBe("steered");
    // Dropped (a newer edit of its file, or the session's end) or still waiting: its ledger holds no receipt for it.
    expect(violationOutcome({ mode: "steer", logged: false, delivered: false })).toBe("unsent");
    expect(violationOutcome({ mode: "steer", logged: true, delivered: false })).toBe("logged");
    // An older daemon's answer says nothing of delivery: it reads as before.
    expect(violationOutcome({ mode: "steer", logged: false })).toBe("steered");
  });
});

describe("History by rule's counts", () => {
  it("counts as steered only the violations a steer reached the agent for, and the rest on Steer as not sent", () => {
    expect(violationOutcomes({ distinctViolations: 3, loggedViolations: 0, deliveredViolations: 1 }))
      .toEqual({ all: 3, logged: 0, steered: 1, unsent: 2, declined: 0 });
    // A declined violation the daemon also counts delivered counts as declined, and leaves the delivered count.
    expect(violationOutcomes({ distinctViolations: 4, loggedViolations: 1, declinedViolations: 1, declinedLoggedViolations: 0, deliveredViolations: 2, declinedDeliveredViolations: 1 }))
      .toEqual({ all: 4, logged: 1, steered: 1, unsent: 1, declined: 1 });
    // A1's steer reached the agent; the note sits on A2, whose steer did not: nothing comes off A1's delivered count.
    expect(violationOutcomes({ distinctViolations: 2, loggedViolations: 0, declinedViolations: 1, declinedLoggedViolations: 0, deliveredViolations: 1, declinedDeliveredViolations: 0 }))
      .toEqual({ all: 2, logged: 0, steered: 1, unsent: 0, declined: 1 });
    // A declined one also logged was never in the delivered count, so nothing comes off it.
    expect(violationOutcomes({ distinctViolations: 3, loggedViolations: 1, declinedViolations: 1, declinedLoggedViolations: 1, deliveredViolations: 2 }))
      .toEqual({ all: 3, logged: 0, steered: 2, unsent: 0, declined: 1 });
    // An older daemon's answer has no delivered count: every violation on Steer reads steered, as before.
    expect(violationOutcomes({ distinctViolations: 3, loggedViolations: 1 })).toEqual({ all: 3, logged: 1, steered: 2, unsent: 0, declined: 0 });
  });
});

describe("a rule's count in the selected range", () => {
  it("is nothing from an earlier range's reply until the selected range answers", () => {
    data.rules = new Map([["r", storedRule("r", "steer", true)]]);
    data.activity = { r: { ...NONE, distinctViolations: 3 } };
    data.activityWindow = activityWindow();
    expect([fires("r"), totalFires()]).toEqual([3, 3]);

    ui.range = 30;
    expect(fires("r")).not.toBe(3);
    expect(totalFires()).not.toBe(3);

    data.activityWindow = activityWindow();
    expect([fires("r"), totalFires()]).toEqual([3, 3]);
  });
});

describe("whether a rule has been audited", () => {
  it("is yes for a rule that ran clean and was then switched off", () => {
    data.rules = new Map([["r", storedRule("r", "steer", false)]]);
    data.activityAll = { r: { ...NONE, audits: 4 } };

    expect(isAudited("r")).toBe(true);
  });

  it("is no for a rule switched on that no audit has run yet", () => {
    data.rules = new Map([["r", storedRule("r", "steer", true)]]);
    data.activityAll = { r: NONE };

    expect(isAudited("r")).toBe(false);
  });
});

