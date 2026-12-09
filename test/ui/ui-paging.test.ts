import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { loadEarlier, loadMoreFindings, loadMoreSessions, loadSession, loadSessionFindings, refresh, refreshNow, setNeeds } from "../../ui/poll.js";
import { placeCorrections, sessionCorrections, sessionTurns } from "../../ui/sessions-model.js";
import { data, pagedList, setScope, ui, type Violation } from "../../ui/state.js";
import { currentNeeds } from "../../ui/views/index.js";

/** How the test daemon answers one GET: the body, a `Response` (another status), or a promise of either. */
type Answer = (url: URL, request?: RequestInit) => unknown;

let requested: URL[] = [];
let answer: Answer = () => ({});

const violation = (n: number, sessionId = "s1", at = 1_000 - n): Violation => ({ id: `v${n}`, auditId: `a${n}`, ruleId: "r", sessionId, at, mode: "steer" });
const ids = (rows: readonly Violation[]) => rows.map(row => row.id);
const delivered = (n: number, declinedReasons: string[] = []) => ({ ...violation(n), logged: false, delivered: true, declinedReasons });
const event = (sequence: number) => ({ sequence, sessionId: "s1", eventId: `e${sequence}`, kind: "assistant-message", observedAt: 10_000 + sequence, payload: { text: "…" } });
const session = { sessionId: "s1", host: "claude-code", cwd: "/w", repositoryId: "A", startedAt: 1, endedAt: null, eventCount: 510, violationCount: 0 };

beforeEach(() => {
  requested = [];
  answer = () => ({});
  vi.stubGlobal("location", { origin: "http://127.0.0.1:4000" });
  vi.stubGlobal("fetch", async (input: URL, request?: RequestInit) => {
    const url = new URL(input);
    requested.push(url);
    const answered = await answer(url, request);
    return answered instanceof Response ? answered : new Response(JSON.stringify(answered), { status: 200 });
  });
  setScope({ repository: "A" });
  data.repository = { setUp: true, repositoryKey: "A" };
  data.rules = new Map([["r", { rule: { id: "r" } }]]);
  Object.assign(data, { findings: pagedList(), ruleFindings: pagedList(), sessions: pagedList(), sessionFindings: pagedList(), mergeAssist: null, mergeAssistError: null, mergeAssistExperiment: null, loaded: false });
  data.sessionDetail.clear();
  ui.panel = null;
  ui.selectedSession = null;
  ui.actRule = null;
  ui.histOutcome = "all";
  ui.histAttribution = null;
  setNeeds(currentNeeds);
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

/** `sessions_get`'s answer for a session whose coding agent declined no steer. */
const NO_DECLINES = { violations: 0, notes: [] };

/** A daemon with every resource a poll may read, each empty. */
function emptyDaemon(url: URL): unknown {
  if (url.pathname === "/healthz") return { version: "1", pid: 1 };
  if (url.pathname === "/api/repositories") return { repositories: [] };
  if (url.pathname === "/api/repository") return { repository: data.repository, checkout: null };
  if (url.pathname === "/api/repository/rules") return { rules: [], unavailable: [] };
  if (url.pathname === "/api/rule-packs") return { packs: [] };
  if (url.pathname === "/api/rules/activity") return { since: 0, rules: {}, sessions: { started: 0, withViolations: 0 } };
  if (url.pathname === "/api/violations") return { violations: [], total: 0, nextCursor: null };
  if (url.pathname === "/api/sessions") return { sessions: [], total: 0, nextCursor: null };
  if (url.pathname === "/api/sessions/s1") return { session, declined: NO_DECLINES };
  if (url.pathname === "/api/sessions/s1/events") return { events: [], nextAfter: 0, pageLimit: 500 };
  if (url.pathname === "/api/merge-assist") return { enabled: false, conflicts: [] };
  throw new Error(`unexpected ${url.pathname}`);
}

const paths = () => [...new Set(requested.map(url => url.pathname))].sort();

describe("a poll", () => {
  beforeEach(() => { answer = emptyDaemon; });

  it("reads the shown rule's violations in range and the rules' activity on History, besides the shared reads", async () => {
    ui.view = "history";
    ui.actRule = "r";

    await refresh();

    // The sidebar's Merge Assist count is not read in the first poll, which the page waits on.
    expect(paths()).toEqual(["/api/repositories", "/api/repository", "/api/repository/rules", "/api/rule-packs", "/api/rules/activity", "/api/violations", "/healthz"]);
    expect(requested.filter(url => url.pathname === "/api/violations").map(url => url.searchParams.get("ruleId"))).toEqual(["r"]);
  });

  it("reads no violations on History while no rule has any to show", async () => {
    ui.view = "history";

    await refresh();

    expect(paths()).not.toContain("/api/violations");
  });

  it("reads only the sessions list and the selected session on Sessions, besides the sidebar's rules, packs and Merge Assist", async () => {
    data.loaded = true;
    ui.view = "sessions";
    ui.selectedSession = "s1";

    await refresh();

    expect(paths()).toEqual(["/api/merge-assist", "/api/repositories", "/api/repository", "/api/repository/rules", "/api/rule-packs", "/api/sessions", "/api/sessions/s1", "/api/sessions/s1/events", "/api/violations", "/healthz"]);
    const violations = requested.find(url => url.pathname === "/api/violations")!;
    expect(violations.searchParams.get("sessionId")).toBe("s1");
    expect(violations.searchParams.get("since")).toBe("0");
  });

  it("reads nothing beyond the shared reads and the sidebar's rules, packs and Merge Assist on Settings", async () => {
    data.loaded = true;
    ui.view = "settings";

    await refresh();

    expect(paths()).toEqual(["/api/merge-assist", "/api/repositories", "/api/repository", "/api/repository/rules", "/api/rule-packs", "/healthz"]);
  });

  it("reads Merge Assist for the sidebar's count at most every 30 s, and on every poll on its own page", async () => {
    const mergeReads = () => requested.filter(url => url.pathname === "/api/merge-assist").length;
    data.loaded = true;
    ui.view = "settings";

    await refresh();
    await refresh();
    expect(mergeReads()).toBe(1);

    ui.view = "merge";
    await refresh();
    await refresh();
    expect(mergeReads()).toBe(3);
  });

  it("keeps polling when Merge Assist cannot be read, and says why on the page", async () => {
    ui.view = "merge";
    answer = url => (url.pathname === "/api/merge-assist" ? new Response("{}", { status: 500 }) : emptyDaemon(url));

    await refresh();

    expect(data.disconnected).toBe(false);
    expect(data.mergeAssistError).toMatch(/answered 500$/u);
  });

  it("reads only the shared reads without a repository, whatever the view", async () => {
    setScope(null);
    ui.view = "history";

    await refresh();

    expect(paths()).toEqual(["/api/repositories", "/healthz"]);
  });

  it("loads an open rule sheet's violations in range, once, on a view that needs none of its own", async () => {
    ui.view = "settings";
    ui.panel = { kind: "rule", id: "r" };

    await refresh();

    const violations = requested.filter(url => url.pathname === "/api/violations");
    expect(violations.map(url => url.searchParams.get("ruleId"))).toEqual(["r"]);
    expect(requested.filter(url => url.pathname === "/api/repository/rules")).toHaveLength(1);
  });

  it("reads again by itself neither while the tab is hidden nor while it shows: the daemon's change stream says when", async () => {
    ui.view = "settings";
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    vi.stubGlobal("document", { hidden: true });

    await refreshNow();
    const afterFirst = requested.length;
    await vi.advanceTimersByTimeAsync(60_000);
    expect(requested.length).toBe(afterFirst);

    vi.stubGlobal("document", { hidden: false });
    await refreshNow();
    const visible = requested.length;
    await vi.advanceTimersByTimeAsync(60_000);
    expect(requested.length).toBe(visible);
  });
});

describe("Load more on a paged list", () => {
  it("requests the selected outcome on both pages of a rule's History", async () => {
    ui.view = "history";
    ui.actRule = "r";
    ui.histOutcome = "declined";
    answer = url => {
      if (url.pathname !== "/api/violations") return emptyDaemon(url);
      return url.searchParams.has("cursor")
        ? { violations: [delivered(2, ["The generated file is excluded"])], total: 2, nextCursor: null }
        : { violations: [delivered(1, ["The caller handles this"])], total: 2, nextCursor: "c2" };
    };

    await refresh();
    await loadMoreFindings();

    const queries = requested.filter(url => url.pathname === "/api/violations").map(({ searchParams }) =>
      [searchParams.get("ruleId"), searchParams.get("outcome"), searchParams.get("cursor")]);
    expect(queries[0]).toEqual(["r", "declined", null]);
    expect(queries).toContainEqual(["r", "declined", "c2"]);
    for (const [rule, outcome, cursor] of queries) {
      expect([rule, outcome]).toEqual(["r", "declined"]);
      expect([null, "c2"]).toContain(cursor);
    }
    expect(ids(data.findings.rows)).toEqual(["v1", "v2"]);
  });

  it("refreshes the loaded Steered pages after a decline without hiding an older match", async () => {
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(new Date("2026-12-08T12:00:00Z"));
    ui.view = "history";
    ui.actRule = "r";
    ui.histOutcome = "steered";
    const all = [1, 2, 3, 4, 5, 6, 7];
    let steered = [1, 2, 3, 4, 5, 6];
    answer = (url, request) => {
      if (url.pathname !== "/api/violations") return emptyDaemon(url);
      const matches = url.searchParams.get("outcome") === "steered" ? steered : all;
      const cursor = url.searchParams.get("cursor");
      const remaining = cursor === null ? matches : matches.filter(id => id > Number(cursor));
      const page = remaining.slice(0, 2);
      const etag = `"${page.join("-")}-${matches.length}"`;
      const headers = { ETag: etag };
      if (new Headers(request?.headers).get("If-None-Match") === etag) return new Response(null, { status: 304, headers });
      return Response.json({
        violations: page.map(n => steered.includes(n) ? delivered(n) : n === 7 ? violation(n) : delivered(n, ["Already handled"])),
        total: matches.length, nextCursor: remaining.length > 2 ? String(page.at(-1)) : null,
      }, { headers });
    };
    await refresh();
    await loadMoreFindings();
    expect(ids(data.findings.rows)).toEqual(["v1", "v2", "v3", "v4"]);
    expect(data.findings.next).not.toBeNull();

    // The agent declines the newest steer. The first page still overlaps the loaded rows.
    steered = [2, 3, 4, 5, 6];
    await refresh();

    expect(ids(data.findings.rows)).toEqual(["v2", "v3", "v4", "v5"]);
    expect(data.findings.total).toBe(5);

    // A later steer is declined and a receipt arrives for v7. Page one and its total are unchanged.
    steered = [2, 3, 5, 6, 7];
    await refresh();

    expect(ids(data.findings.rows)).toEqual(["v2", "v3", "v5", "v6"]);
    await loadMoreFindings();
    expect(ids(data.findings.rows)).toEqual(["v2", "v3", "v5", "v6", "v7"]);
    expect(data.findings.next).toBeNull();
  });

  it.each(["before", "after"] as const)("does not keep an old Steered page that arrives %s the feedback refresh", async order => {
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(new Date("2026-12-08T12:00:00Z"));
    ui.view = "history";
    ui.actRule = "r";
    ui.histOutcome = "steered";
    const continuationAsked = Promise.withResolvers<void>(), continuation = Promise.withResolvers<unknown>();
    const refreshAsked = Promise.withResolvers<void>(), refreshedFirstPage = Promise.withResolvers<void>();
    const first = { violations: [violation(1)], total: 2, nextCursor: "next" };
    const etag = '"same-first-page"';
    let feedback = false;
    answer = async (url, request) => {
      if (url.pathname !== "/api/violations") return emptyDaemon(url);
      if (url.searchParams.has("cursor")) {
        if (feedback) return { violations: [violation(3)], total: 2, nextCursor: null };
        continuationAsked.resolve();
        return continuation.promise;
      }
      const headers = { ETag: etag };
      const current = new Headers(request?.headers).get("If-None-Match") === etag
        ? new Response(null, { status: 304, headers }) : Response.json(first, { headers });
      if (!feedback) return current;
      refreshAsked.resolve();
      await refreshedFirstPage.promise;
      return current;
    };

    await refresh();
    const oldLoad = loadMoreFindings();
    await continuationAsked.promise;
    // v2 was declined and v3 received a steer. Page one, its cursor and its total did not change.
    feedback = true;
    const updating = refresh();
    await refreshAsked.promise;
    if (order === "after") { refreshedFirstPage.resolve(); await updating; }
    continuation.resolve({ violations: [violation(2)], total: 2, nextCursor: null });
    await oldLoad;
    refreshedFirstPage.resolve();
    await updating;

    expect(ids(data.findings.rows)).not.toContain("v2");
    await loadMoreFindings();
    expect(ids(data.findings.rows)).toEqual(["v1", "v3"]);
  });

  it("starts the sessions list over from its first page when the daemon refuses a cursor an older daemon handed out", async () => {
    data.loaded = true;
    ui.view = "sessions";
    const row = (sessionId: string) => ({ ...session, sessionId });
    let upgraded = false;
    let shownDuringRestart: string[] = [];
    answer = url => {
      if (url.pathname !== "/api/sessions") return emptyDaemon(url);
      const cursor = url.searchParams.get("cursor");
      if (cursor === null && upgraded) shownDuringRestart = data.sessions.rows.map(s => s.sessionId);
      if (cursor === null) return upgraded
        ? { sessions: [row("running"), row("s1")], total: 3, nextCursor: "active-c2" }
        : { sessions: [row("s1"), row("s2")], total: 3, nextCursor: "started-c2" };
      if (cursor === "started-c2") return new Response(JSON.stringify({ error: "invalid-cursor", message: "cursor is not a page cursor from this listing" }), { status: 400 });
      throw new Error(`unexpected cursor ${cursor}`);
    };
    await refresh();
    expect(data.sessions.next).toBe("started-c2");

    // The daemon was upgraded while the page stayed open: its cursor is one the new daemon refuses.
    upgraded = true;
    await loadMoreSessions();

    // The rows already shown stay on screen while the first page is fetched again, then it replaces them.
    expect(shownDuringRestart).toEqual(["s1", "s2"]);
    expect(data.sessions.rows.map(s => s.sessionId)).toEqual(["running", "s1"]);
    expect(data.sessions.next).toBe("active-c2");
    expect(data.sessions.pages).toBe(1);
  });

  it("ignores a refused cursor once the list has moved on, without an error", async () => {
    data.loaded = true;
    ui.view = "sessions";
    answer = url => {
      if (url.pathname !== "/api/sessions") return emptyDaemon(url);
      if (url.searchParams.get("cursor") === null) return { sessions: [{ ...session, sessionId: "s1" }], total: 2, nextCursor: "started-c2" };
      // The list moved on while this page was asked for: another click already took this cursor.
      data.sessions = { ...data.sessions, next: null };
      return new Response(JSON.stringify({ error: "invalid-cursor", message: "cursor is not a page cursor from this listing" }), { status: 400 });
    };
    await refresh();

    await expect(loadMoreSessions()).resolves.toBe(false);
    expect(data.sessions.rows.map(s => s.sessionId)).toEqual(["s1"]);
  });

  it("appends the next cursor page without duplicates, and a first-page refresh keeps the loaded tail and its cursor", async () => {
    ui.view = "history";
    ui.actRule = "r";
    let first = { violations: [violation(1), violation(2)], total: 3, nextCursor: "c2" };
    answer = url => {
      if (url.pathname !== "/api/violations") return emptyDaemon(url);
      const cursor = url.searchParams.get("cursor");
      if (cursor === "c2") return { violations: [violation(2), violation(3)], total: 3, nextCursor: "c3" };
      return first;
    };
    await refresh();

    await loadMoreFindings();

    expect(ids(data.findings.rows)).toEqual(["v1", "v2", "v3"]);
    expect(data.findings.next).toBe("c3");

    // A new violation arrives: the first page shifts, and its own cursor points into what is already loaded.
    first = { violations: [violation(0), violation(1)], total: 4, nextCursor: "c1" };
    await refresh();

    expect(ids(data.findings.rows)).toEqual(["v0", "v1", "v2", "v3"]);
    expect(data.findings.next).toBe("c3");
    expect(data.findings.total).toBe(4);
  });

  it("starts over from the fresh first page when more rows arrived than it reaches, and takes a complete page whole", async () => {
    ui.view = "history";
    ui.actRule = "r";
    let first: { violations: Violation[]; total: number; nextCursor: string | null } = { violations: [violation(5), violation(6)], total: 4, nextCursor: "c6" };
    answer = url => {
      if (url.pathname !== "/api/violations") return emptyDaemon(url);
      return url.searchParams.get("cursor") === "c6" ? { violations: [violation(7), violation(8)], total: 4, nextCursor: null } : first;
    };
    await refresh();
    await loadMoreFindings();
    expect([ids(data.findings.rows), data.findings.next]).toEqual([["v5", "v6", "v7", "v8"], null]);

    // Two more violations than the page holds: v3 and v4 lie between the fresh page and the kept rows. Keeping the
    // old (null) cursor would leave them unreachable; the list starts over with the fresh page's own cursor.
    first = { violations: [violation(1), violation(2)], total: 8, nextCursor: "c2" };
    await refresh();
    expect([ids(data.findings.rows), data.findings.next, data.findings.pages]).toEqual([["v1", "v2"], "c2", 1]);

    // A first page that is the whole list replaces what was loaded, rows deleted since included.
    await loadMoreFindings();
    first = { violations: [violation(1)], total: 1, nextCursor: null };
    await refresh();
    expect([ids(data.findings.rows), data.findings.next]).toEqual([["v1"], null]);
  });
});

describe("paging after an interrupted poll", () => {
  beforeEach(() => {
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(new Date("2026-12-08T12:00:00Z"));
    vi.stubGlobal("document", { hidden: true });
    vi.spyOn(console, "warn").mockImplementation(() => {});
  });
  afterEach(() => { vi.restoreAllMocks(); });

  /** Hold one read open while health fails, then let its buffered answer drain after the retry. */
  function interruptedPoll(matches: (url: URL) => boolean) {
    const normal = answer;
    const asked = Promise.withResolvers<void>();
    const late = Promise.withResolvers<unknown>();
    return {
      async fail() {
        answer = url => {
          if (url.pathname === "/healthz") return asked.promise.then(() => new Response("{}", { status: 500 }));
          if (!matches(url)) return normal(url);
          asked.resolve();
          return late.promise;
        };
        await refresh();
        expect(data.disconnected).toBe(true);
      },
      async finish(body: unknown) {
        late.resolve(body);
        // The response is in memory. Drain its fetch and body promise jobs before inspecting the list.
        await new Promise<void>(resolve => setImmediate(resolve));
      },
    };
  }

  it("does not restore a declined row when an interrupted Steered poll answers after its retry", async () => {
    ui.view = "history";
    ui.actRule = "r";
    ui.histOutcome = "steered";
    const first = { violations: [delivered(1)], total: 2, nextCursor: "next" };
    const last = (id: number) => ({ violations: [delivered(id)], total: 2, nextCursor: null });
    const cursorPage = (url: URL) => url.pathname === "/api/violations" && url.searchParams.get("cursor") === "next";
    let tail = last(2);
    answer = url => url.pathname !== "/api/violations" ? emptyDaemon(url) : cursorPage(url) ? tail : first;
    await refresh();
    await loadMoreFindings();
    expect(ids(data.findings.rows)).toEqual(["v1", "v2"]);

    const old = interruptedPoll(cursorPage);
    await old.fail();
    tail = last(3);
    answer = url => url.pathname !== "/api/violations" ? emptyDaemon(url) : cursorPage(url) ? tail : first;
    await refresh();
    expect(data.disconnected).toBe(false);
    expect(ids(data.findings.rows)).toEqual(["v1", "v3"]);

    await old.finish(last(2));
    expect(ids(data.findings.rows)).toEqual(["v1", "v3"]);
  });

  it.each(["findings", "ruleFindings", "sessionFindings", "sessions"] as const)(
    "keeps the newer first page of %s when an interrupted poll answers last", async slot => {
      ui.view = "history";
      ui.actRule = "r";
      ui.panel = { kind: "rule", id: "r" };
      ui.selectedSession = "s1";
      setNeeds(() => [slot === "sessionFindings" ? "selectedSession" : slot]);
      const sessions = slot === "sessions";
      const pagePath = sessions ? "/api/sessions" : "/api/violations";
      const page = (n: number) => sessions
        ? { sessions: [{ ...session, startedAt: n }], total: 1, nextCursor: null }
        : { violations: [violation(n)], total: 1, nextCursor: null };
      const read = () => data[slot].rows.map(row => "id" in row ? row.id : row.startedAt);

      answer = url => url.pathname === pagePath ? page(1) : emptyDaemon(url);
      await refresh();
      const old = interruptedPoll(url => url.pathname === pagePath);
      await old.fail();
      answer = url => url.pathname === pagePath ? page(3) : emptyDaemon(url);
      await refresh();
      expect(data.disconnected).toBe(false);
      expect(read()).toEqual([sessions ? 3 : "v3"]);

      await old.finish(page(2));
      expect(read()).toEqual([sessions ? 3 : "v3"]);
    },
  );
});

describe("the selected session's violations", () => {
  it("are dropped when another session is selected, and a late answer for the previous one lands nowhere", async () => {
    let held: Promise<unknown> | null = null;
    answer = url => {
      const sessionId = url.searchParams.get("sessionId")!;
      return sessionId === "s1" && held !== null ? held : { violations: [violation(1, sessionId)], total: 1, nextCursor: null };
    };
    data.sessionDetail.set("s1", { head: null, gaps: null, events: [], nextAfter: 0, loaded: true, earlier: false, loading: null });
    await loadSessionFindings("s1");
    expect(sessionCorrections("s1")).toHaveLength(1);

    // s1's next refresh is still out when s2 is selected.
    const late = Promise.withResolvers<unknown>();
    held = late.promise;
    const refreshOfS1 = loadSessionFindings("s1");
    const s2 = loadSessionFindings("s2");

    expect(data.sessionFindings.owner).toBe("s2");
    expect(data.sessionFindings.rows).toEqual([]);
    expect(sessionCorrections("s1")).toEqual([]);
    await s2;
    late.resolve({ violations: [violation(9)], total: 1, nextCursor: null });
    await refreshOfS1;
    expect(data.sessionFindings.rows.map(row => row.sessionId)).toEqual(["s2"]);
  });
});

describe("a session's transcript", () => {
  /** A session of 1,010 events and 300 violations, the newest violation at the last event. */
  function sessionDaemon(url: URL): unknown {
    if (url.pathname === "/api/sessions/s1") return { session: { ...session, eventCount: 1_010 }, declined: NO_DECLINES };
    if (url.pathname === "/api/sessions/s1/events") {
      const before = url.searchParams.get("before"), after = Number(url.searchParams.get("after") ?? 0);
      const all = Array.from({ length: 1_010 }, (_, i) => event(i + 1));
      const page = before === null ? all.filter(e => e.sequence > after).slice(0, 500) : all.filter(e => e.sequence < Number(before)).slice(-500);
      return { events: page, nextAfter: page.at(-1)?.sequence ?? after, pageLimit: 500 };
    }
    if (url.pathname === "/api/violations") {
      const offset = Number(url.searchParams.get("cursor") ?? 0), limit = Number(url.searchParams.get("limit"));
      const rows = Array.from({ length: 300 }, (_, n) => violation(n, "s1", 11_010 - n * 3)).slice(offset, offset + limit);
      return { violations: rows, total: 300, nextCursor: offset + limit < 300 ? String(offset + limit) : null };
    }
    throw new Error(`unexpected ${url.pathname}`);
  }
  const eventQueries = () => requested.filter(url => url.pathname.endsWith("/events")).map(url => url.search.replace(/&limit=500$/u, ""));
  const sequences = () => data.sessionDetail.get("s1")!.events.map(e => e.sequence);

  it("opens on the newest events, and Load earlier reaches back through events and violations together", async () => {
    answer = sessionDaemon;
    await loadSession("s1");
    await loadSessionFindings("s1");

    expect(eventQueries()).toEqual([`?before=${Number.MAX_SAFE_INTEGER}`]);
    expect([sequences()[0], sequences().at(-1)]).toEqual([511, 1_010]);
    // Only violations at or after the oldest loaded event attach: older ones belong to events not loaded yet.
    expect(sessionCorrections("s1")).toHaveLength(167);

    // The events reach back less far than the violations: an earlier events page.
    await loadEarlier("s1");
    expect(eventQueries().at(-1)).toBe("?before=511");
    expect(sequences()[0]).toBe(11);
    // Now the violations limit the window, up to (not including) their oldest loaded audit start.
    expect(sessionCorrections("s1")).toHaveLength(199);

    // The violations reach back less far: their next page, and no events request.
    await loadEarlier("s1");
    expect(eventQueries()).toHaveLength(2);
    expect(data.sessionFindings.rows).toHaveLength(300);
    expect(sessionCorrections("s1")).toHaveLength(300);

    await loadEarlier("s1");
    expect(sequences()).toHaveLength(1_010);
    expect(data.sessionDetail.get("s1")!.earlier).toBe(false);
    expect(await loadEarlier("s1")).toBe(false);

    // A poll appends what the session records next.
    await loadSession("s1");
    expect(eventQueries().at(-1)).toBe("?after=1010");
  });
});

describe("the selected session", () => {
  beforeEach(() => { ui.view = "sessions"; });

  it("refreshes its row in the list every poll, even on a page past the first", async () => {
    // s1 came in on a later page: the first-page refresh (newest session s0, its cursor reaching the kept rows) never
    // rewrites it, its head does.
    const s0 = { ...session, sessionId: "s0", startedAt: 2 };
    data.sessions = { ...pagedList("/api/sessions?limit=50&repository=A"), rows: [s0, { ...session, eventCount: 5 }], total: 60, next: "c1", pages: 2 };
    let eventCount = 5;
    answer = url => {
      if (url.pathname === "/api/sessions") return { sessions: [s0], total: 60, nextCursor: "c0" };
      return url.pathname === "/api/sessions/s1" ? { session: { ...session, eventCount }, declined: NO_DECLINES } : emptyDaemon(url);
    };
    ui.selectedSession = "s1";
    await refresh();
    eventCount = 9;
    await refresh();

    expect(data.sessions.rows).toEqual([expect.objectContaining({ sessionId: "s0" }), expect.objectContaining({ sessionId: "s1", eventCount: 9 })]);
  });

  it("drops the selection when the session goes away, instead of reading as an unknown repository", async () => {
    let gone = false;
    answer = url => (url.pathname === "/api/sessions/s1" && gone
      ? new Response(JSON.stringify({ error: "session-not-found" }), { status: 404 })
      : emptyDaemon(url));
    ui.selectedSession = "s1";
    await refresh();
    expect(data.sessionDetail.get("s1")?.loaded).toBe(true);

    gone = true;
    await refresh();

    expect(data.missing).toBe(false);
    expect(data.disconnected).toBe(false);
    expect(ui.selectedSession).toBeNull();
    expect(data.sessionDetail.has("s1")).toBe(false);
  });

  it("keeps a violation whose rule is no longer in the repository", async () => {
    data.sessionDetail.set("s1", { head: null, gaps: null, events: [], nextAfter: 0, loaded: true, earlier: false, loading: null });
    data.sessionFindings = { ...pagedList<Violation>("k", "s1"), rows: [violation(1), { ...violation(2), ruleId: "removed" }], total: 2, pages: 1 };

    expect(sessionCorrections("s1").map(c => [c.finding.ruleId, c.rule === null])).toEqual([["r", false], ["removed", true]]);
  });
});

describe("a selected session's counts and timeline", () => {
  it("writes its violation total into its list row, past the first page too, so every count of it agrees", async () => {
    data.sessions = { ...pagedList("/api/sessions?limit=50&repository=A"), rows: [{ ...session, violationCount: 0 }], total: 60, next: "c1", pages: 2 };
    answer = url => (url.pathname === "/api/violations" ? { violations: [violation(1)], total: 1, nextCursor: null } : emptyDaemon(url));

    await loadSessionFindings("s1");

    expect(data.sessions.rows).toEqual([expect.objectContaining({ sessionId: "s1", violationCount: 1 })]);
  });

  it("keeps its violations when the loaded window starts between a tool call and its result", () => {
    // Only the result and the turn end of the call that opened the turn are loaded: they make no turn of their own.
    const events = [
      { sequence: 11, sessionId: "s1", eventId: "r", kind: "result", observedAt: 110, payload: { toolCallId: "t1", failed: false } },
      { sequence: 12, sessionId: "s1", eventId: "e", kind: "turn-end", observedAt: 120, payload: {} },
    ];
    const corrections = [{ key: "a1:v1", finding: { ...violation(1), path: "src/a.ts" }, rule: null }];

    const turns = placeCorrections(sessionTurns(events), corrections as never);

    expect(turns.flatMap(turn => turn.orphans.map(c => c.key))).toEqual(["a1:v1"]);
  });
});
