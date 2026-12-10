import { afterEach, describe, expect, it, vi } from "vitest";
import { violationOutcome } from "../../ui/derive.js";
import { cardOutcome, coverageGaps, outcomeBadge, placesHeading } from "../../ui/render/timeline.js";
import { shortClock, shortStamp } from "../../ui/format.js";
import { discoveryGapPlaces, groupByDay, lastEventAt, openState, rowWhen, sessionCorrections, sessionDeclinedTotal, STALE_MIN, violationCounts, type SessionRow } from "../../ui/sessions-model.js";
import { data, pagedList } from "../../ui/state.js";

const MIN = 60_000;
const NOW = 1_800_000_000_000;

const row = (fields: Partial<SessionRow> = {}): SessionRow => ({ sessionId: "s1", startedAt: NOW - 120 * MIN, endedAt: null, lastEventAt: null, ...fields });

function loadTranscript(sessionId: string, observedAt: number) {
  data.sessionDetail.set(sessionId, {
    head: null, gaps: null, events: [{ sequence: 1, observedAt }], nextAfter: 1, loaded: true, earlier: false, loading: null,
  });
}

afterEach(() => {
  data.sessionDetail.clear();
  data.sessionFindings = pagedList();
});

describe("live or idle, from the list row's lastEventAt", () => {
  it("is live up to STALE_MIN after the last event and idle (no end recorded) one minute past it", () => {
    expect(openState(row({ lastEventAt: NOW - STALE_MIN * MIN }), NOW)).toBe("live");
    expect(openState(row({ lastEventAt: NOW - (STALE_MIN + 1) * MIN }), NOW)).toBe("stale");
  });

  it("reads the row's last event without the transcript loaded, not the session start", () => {
    const s = row({ startedAt: NOW - 600 * MIN, lastEventAt: NOW - 2 * MIN });
    expect(lastEventAt(s)).toBe(NOW - 2 * MIN);
    expect(openState(s, NOW)).toBe("live");
  });

  it("takes the loaded transcript's newest event when the row lags a poll behind it", () => {
    const s = row({ lastEventAt: NOW - 90 * MIN });
    loadTranscript("s1", NOW - MIN);
    expect(openState(s, NOW)).toBe("live");
  });

  it("keeps the row's time when the loaded transcript page is older than it", () => {
    loadTranscript("s1", NOW - 90 * MIN);
    expect(lastEventAt(row({ lastEventAt: NOW - 5 * MIN }))).toBe(NOW - 5 * MIN);
  });

  it("falls back to the start for a session with no events yet", () => {
    expect(lastEventAt(row({ startedAt: NOW - 3 * MIN }))).toBe(NOW - 3 * MIN);
    expect(openState(row({ startedAt: NOW - 3 * MIN }), NOW)).toBe("live");
  });

  it("has no live state once the session ended, however recent its last event", () => {
    expect(openState(row({ endedAt: NOW - MIN, lastEventAt: NOW - MIN }), NOW)).toBeNull();
  });
});

describe("the list's day groups", () => {
  const DAY = 24 * 60 * MIN;
  // Local midday, so "today" and the days before it are the same in every timezone the tests run in.
  const NOON = new Date(2027, 0, 15, 12).getTime();
  afterEach(() => { vi.useRealTimers(); });

  it("files a session under the day it was last active, so one started days ago and still running is today's", () => {
    vi.useFakeTimers({ now: NOON });
    const groups = groupByDay([
      // As a page from before the long-running session's newest event left them: newest start first.
      row({ sessionId: "yesterday", startedAt: NOON - DAY - 60 * MIN, endedAt: NOON - DAY - 30 * MIN, lastEventAt: NOON - DAY - 30 * MIN }),
      row({ sessionId: "ended-today", startedAt: NOON - 3 * DAY, endedAt: NOON - 30 * MIN, lastEventAt: null }),
      row({ sessionId: "running", startedAt: NOON - 5 * DAY, lastEventAt: NOON - 2 * MIN }),
      row({ sessionId: "untouched", startedAt: NOON - 5 * DAY - 60 * MIN, endedAt: NOON - 5 * DAY, lastEventAt: NOON - 5 * DAY }),
    ]);
    expect(groups.map(g => [g.name, g.rows.map(s => s.sessionId)])).toEqual([
      ["Today", ["running", "ended-today"]],
      ["Yesterday", ["yesterday"]],
      ["5 days ago", ["untouched"]],
    ]);
  });

  it("leaves a session with no end recorded under the day of its last event, not today", () => {
    vi.useFakeTimers({ now: NOON });
    const silent = row({ sessionId: "silent", startedAt: NOON - 4 * DAY - 60 * MIN, endedAt: null, lastEventAt: NOON - 4 * DAY });
    expect(openState(silent, NOON)).toBe("stale");
    expect(groupByDay([silent]).map(g => g.name)).toEqual(["4 days ago"]);
  });

  it("dates a session by its loaded transcript's newest event when the row lags a poll", () => {
    vi.useFakeTimers({ now: NOON });
    loadTranscript("s1", NOON - MIN);
    const groups = groupByDay([row({ sessionId: "s1", startedAt: NOON - 2 * DAY, lastEventAt: NOON - 2 * DAY })]);
    expect(groups.map(g => g.name)).toEqual(["Today"]);
  });
});

describe("rowWhen: a list row's start and end", () => {
  const NOON = new Date(2027, 0, 15, 12).getTime(), DAY = 24 * 60 * MIN;

  it("gives the end as a time alone when it is on the start's day", () => {
    const s = row({ startedAt: NOON - 3 * DAY, endedAt: NOON - 3 * DAY + 41 * MIN });
    expect(rowWhen(s, NOON)).toEqual({ started: `Started ${shortStamp(s.startedAt, NOON)}`, ended: `Ended ${shortClock(s.endedAt!)}` });
  });

  it("gives the end its own date when the session ran past midnight", () => {
    const s = row({ startedAt: NOON - 2 * DAY, endedAt: NOON - DAY - 3 * 60 * MIN });
    expect(rowWhen(s, NOON).ended).toBe(`Ended ${shortStamp(s.endedAt!, NOON)}`);
    expect(shortStamp(s.endedAt!, NOON)).not.toBe(shortClock(s.endedAt!));
  });

  it("names the year only for a session from another year than now's, whatever the clock says", () => {
    // The clock reads a third year, so a year taken from it rather than from now shows on both rows.
    vi.useFakeTimers({ now: new Date(2030, 5, 1).getTime() });
    try {
      expect(rowWhen(row({ startedAt: NOON - DAY, endedAt: NOON - DAY + MIN }), NOON).started).not.toContain("2027");
      expect(rowWhen(row({ startedAt: NOON - 30 * DAY, endedAt: NOON - 30 * DAY + MIN }), NOON).started).toContain("2026");
    } finally {
      vi.useRealTimers();
    }
  });

  it("reads In progress while open and live, and No end recorded once silent", () => {
    expect(rowWhen(row({ startedAt: NOON - 5 * DAY, lastEventAt: NOON - 2 * MIN }), NOON).ended).toBe("In progress");
    expect(rowWhen(row({ startedAt: NOON - 5 * DAY, lastEventAt: NOON - 4 * DAY }), NOON).ended).toBe("No end recorded");
  });
});

describe("violationCounts", () => {
  it("reports logged, steered and declined from the row", () => {
    expect(violationCounts(row({ violationCount: 7, steeredViolations: 3, declinedViolations: 1 }))).toEqual({ logged: 7, steered: 3, declined: 1 });
  });

  it("reads zero for a row without counts", () => {
    expect(violationCounts(row())).toEqual({ logged: 0, steered: 0, declined: 0 });
  });

  it("counts as steered only the violations a steer reached the agent for", () => {
    expect(violationCounts(row({ violationCount: 3, steeredViolations: 3, deliveredViolations: 1 }))).toEqual({ logged: 3, steered: 1, declined: 0 });
  });

  it("counts a declined violation as steered and declined, as its card reads, whether or not its steer was delivered", () => {
    // Delivered none, declined one: the row keeps it, and the Declined filter lists the session.
    expect(violationCounts(row({ violationCount: 3, steeredViolations: 3, deliveredViolations: 0, declinedViolations: 1 }))).toEqual({ logged: 3, steered: 1, declined: 1 });
    // One delivered and one declined, apart, then the same one.
    expect(violationCounts(row({ violationCount: 2, steeredViolations: 2, deliveredViolations: 1, declinedViolations: 1, declinedDeliveredViolations: 0 }))).toEqual({ logged: 2, steered: 2, declined: 1 });
    expect(violationCounts(row({ violationCount: 2, steeredViolations: 2, deliveredViolations: 1, declinedViolations: 1, declinedDeliveredViolations: 1 }))).toEqual({ logged: 2, steered: 1, declined: 1 });
  });

  it("never reports more steered than logged, or more declined than steered", () => {
    expect(violationCounts(row({ violationCount: 2, steeredViolations: 5, declinedViolations: 9 }))).toEqual({ logged: 2, steered: 2, declined: 2 });
  });
});

describe("declined steers", () => {
  const finding = (id: string, auditId: string, ruleId: string, logged = false) => ({ id, auditId, ruleId, logged, at: 100, sessionId: "s1" });
  const note = (ruleId: string, auditId: string | null, reason: string) => ({ ruleId, auditId, reason, recordedAt: 200 });

  function loadSession(notes: ReturnType<typeof note>[], violations = notes.length) {
    data.sessionDetail.set("s1", {
      head: null, gaps: null, declined: { violations, notes }, events: [], nextAfter: 0, loaded: true, earlier: false, loading: null,
    });
    data.sessionFindings = { ...pagedList(null, "s1"), pages: 1, rows: [
      finding("v1", "a1", "complexity"),
      finding("v2", "a1", "complexity"),
      finding("v3", "a2", "complexity"),
      finding("v4", "a1", "no-any"),
      finding("v5", "a1", "logged-rule", true),
    ] };
  }

  it("gives every steered card of the declined audit and rule the agent's reasons, oldest first, and no other card any", () => {
    loadSession([note("complexity", "a1", "already at 14 on main"), note("complexity", "a1", "only adds a parameter"), note("no-any", null, "never placed")]);
    expect(Object.fromEntries(sessionCorrections("s1").map(c => [c.finding.id, c.declined]))).toEqual({
      v1: ["already at 14 on main", "only adds a parameter"],
      v2: ["already at 14 on main", "only adds a parameter"],
      v3: null,
      v4: null,
      v5: null,
    });
  });

  it("never marks a logged card declined, whatever note names its audit and rule", () => {
    loadSession([note("logged-rule", "a1", "not told, so nothing to decline")]);
    expect(sessionCorrections("s1").find(c => c.finding.id === "v5")?.declined).toBeNull();
  });

  it("counts the header's declined from the loaded session, else from the list row", () => {
    expect(sessionDeclinedTotal(row({ violationCount: 4, steeredViolations: 3, declinedViolations: 1 }))).toBe(1);
    loadSession([note("complexity", "a1", "reason")], 2);
    expect(sessionDeclinedTotal(row({ violationCount: 4, steeredViolations: 3, declinedViolations: 1 }))).toBe(2);
  });
});

describe("a timeline card's outcome badge", () => {
  const badgeOf = (finding: { logged: boolean; delivered?: boolean }) => outcomeBadge(violationOutcome(finding));

  it("reads Steered, Rerail told the coding agent, only for a steer that reached it", () => {
    expect(badgeOf({ logged: false, delivered: true })).toEqual(["Steered", "Rerail told the coding agent."]);
    // As History's row reads it: every violation is logged, and this one was told to no agent.
    expect(badgeOf({ logged: true, delivered: false })).toEqual(["Log only", "Logged. Its rule was on Log, so the coding agent wasn’t told."]);
  });

  it("reads Not sent, never Steered, for a Steer-mode finding whose steer Rerail dropped or has yet to send", () => {
    const [text, tip] = badgeOf({ logged: false, delivered: false });
    expect(text).toBe("Not sent");
    expect(tip).toBe("No steer of it reached the coding agent: Rerail dropped it (a newer edit of its file, or the session ended) or has yet to send it.");
  });

  it("reads Steered, beside Declined, for a card a note declined, as History reads its row Declined", () => {
    const finding = { logged: false, delivered: false };
    expect(cardOutcome({ finding, declined: ["already at 14 on main"] })).toBe("steered");
    expect(cardOutcome({ finding, declined: null })).toBe("unsent");
  });
});

describe("what the timeline says Rerail did not see of the session", () => {
  const NO_GAPS = { droppedEvents: 0, uncheckedBoundaries: 0, codeRulesPendingBoundaries: 0, ignoredEdits: 0, ignoreRuleChanges: 0 };
  function withGaps(gaps: object) {
    data.sessionDetail.set("s1", { head: null, gaps, events: [], nextAfter: 0, loaded: true, earlier: false, loading: null });
  }

  it("says each count in its words and its order, and nothing for a session it saw whole", () => {
    withGaps(NO_GAPS);
    expect(coverageGaps(row())).toBe("");
    withGaps({ droppedEvents: 1, uncheckedBoundaries: 1, codeRulesPendingBoundaries: 1, ignoredEdits: 1, ignoreRuleChanges: 1 });
    expect(coverageGaps(row())).toBe([
      "1 event never reached Rerail", "rules had not yet seen shell edits at 1 boundary", "code rules were not yet running at 1 boundary",
      "1 edit went unchecked because Git ignores the file", "Git's ignore rules changed once",
    ].join("; "));
    withGaps({ droppedEvents: 1200, uncheckedBoundaries: 2, codeRulesPendingBoundaries: 3, ignoredEdits: 4, ignoreRuleChanges: 5 });
    expect(coverageGaps(row())).toBe([
      "1,200 events never reached Rerail", "rules had not yet seen shell edits at 2 boundaries",
      "code rules were not yet running at 3 boundaries", "4 edits went unchecked because Git ignores the file", "Git's ignore rules changed 5 times",
    ].join("; "));
  });

  it("says how many events' records a power cut took, after those that never reached Rerail", () => {
    withGaps({ ...NO_GAPS, lostEvents: 2 });
    expect(coverageGaps(row())).toBe("the records of 2 events were lost when the computer stopped");
    withGaps({ ...NO_GAPS, droppedEvents: 1, lostEvents: 1 });
    expect(coverageGaps(row())).toBe("1 event never reached Rerail; the records of 1 event were lost when the computer stopped");
  });

  it("says when rules could not fully check part of the repository, beside the boundaries that answered before their walk ended", () => {
    withGaps({ ...NO_GAPS, discoveryGaps: 1 });
    expect(coverageGaps(row())).toBe("rules could not fully check part of the repository (1 place)");
    withGaps({ ...NO_GAPS, uncheckedBoundaries: 2, discoveryGaps: 3 });
    expect(coverageGaps(row())).toBe("rules had not yet seen shell edits at 2 boundaries; rules could not fully check part of the repository (3 places)");
  });

  it("lists the places the daemon names with why, and says how many of the session's places they are", () => {
    const place = { boundary: "turn", path: "src/locked", reason: "EACCES: permission denied, opendir '/repo/src/locked'", observedAt: 1 };
    withGaps({ ...NO_GAPS, discoveryGaps: 1, discoveryGapPlaces: [place] });
    expect(discoveryGapPlaces(row())).toEqual([place]);
    withGaps({ ...NO_GAPS, discoveryGaps: 1 });
    expect(discoveryGapPlaces(row())).toEqual([]);
    // Words true of every reason a place has: one Rerail could not read went unchecked, one checked in part was not.
    expect(placesHeading(row(), 1)).toBe("Rules could not fully check this place:");
    withGaps({ ...NO_GAPS, discoveryGaps: 3 });
    expect(placesHeading(row(), 3)).toBe("Rules could not fully check these places:");
    withGaps({ ...NO_GAPS, discoveryGaps: 1000 });
    expect(placesHeading(row(), 20)).toBe("Rules could not fully check the first 20 of these 1,000 places:");
  });

  it("says how many places the record holds and that the check met more, once it met more than the record takes", () => {
    // 1,001, 1,500 or 10,000 places met: the record holds the first 1,000, and one more record, no place, says it met more.
    withGaps({ ...NO_GAPS, discoveryGaps: 1000, discoveryGapsMore: true });
    expect(coverageGaps(row())).toBe("rules could not fully check part of the repository (more than 1,000 places; 1,000 recorded)");
    expect(placesHeading(row(), 20)).toBe("Rules could not fully check more than 1,000 places; the first 20 of the 1,000 recorded:");
    withGaps({ ...NO_GAPS, discoveryGaps: 1000, discoveryGapsMore: false });
    expect(coverageGaps(row())).toBe("rules could not fully check part of the repository (1,000 places)");
    expect(placesHeading(row(), 20)).toBe("Rules could not fully check the first 20 of these 1,000 places:");
  });

  it("says nothing of a walk's gaps when the session has none, or the answer counts none", () => {
    withGaps({ ...NO_GAPS, discoveryGaps: 0 });
    expect(coverageGaps(row())).toBe("");
    withGaps(NO_GAPS);
    expect(coverageGaps(row())).toBe("");
  });
});
