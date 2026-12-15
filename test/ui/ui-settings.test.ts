import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { changeScope, refresh, setNeeds } from "../../ui/poll.js";
import { loadRepoRuleCounts, repoRuleCounts } from "../../ui/repo-rule-counts.js";
import { repoLine, repoTag, ruleCountsOf } from "../../ui/repo-rules.js";
import { agentStatus, availableRelease, installedLabel, isNewerVersion, preReleaseNote, promotedNote, releaseHeadline, releaseUrl } from "../../ui/settings-model.js";
import { data, setScope, ui } from "../../ui/state.js";
import { actions as settingsActions, enter as enterSettings, render as renderSettings } from "../../ui/views/settings.js";
import { installDom } from "./support/dom-stub.js";
import type * as Shell from "../../ui/shell.js";

const { toast } = vi.hoisted(() => ({ toast: vi.fn() }));
// The page's toast, and no redraw: Settings' switches are driven without a page.
vi.mock("../../ui/shell.js", async importOriginal => ({ ...(await importOriginal<typeof Shell>()), invalidate: () => {}, toast }));

type DataAccess = "kept-out" | "file-tools" | "open";
const agent = (over: Partial<{ found: boolean; connected: boolean; problem: string | null; access: DataAccess; fix: string | null }>) => {
  const { access = "open", fix = null, ...rest } = over;
  return { id: "claude-code", name: "Claude Code", found: false, connected: false, problem: null, rerailData: { access, why: `${access} because`, fix }, ...rest };
};

/** One entry of `GET /api/repository/rules`, as `toStoredRules` reads it. */
const entry = (id: string, { on = true, folder = "", configError = null as string | null } = {}) => ({
  kind: "code", rule: { id }, folder, on, mode: "log", source: { kind: "pack", id: "typescript", packId: "typescript" },
  onSource: "default", modeSource: "default", suppressions: "honour", suppressionsSource: "default",
  config: null, configSource: {}, configError, revision: 1, payloadHash: "x", addedAt: null, updatedAt: null,
});

describe("a coding agent's state in Settings", () => {
  it("offers the disconnect command for a connected agent, by its id", () => {
    expect(agentStatus(agent({ found: true, connected: true }))).toMatchObject({
      state: "Connected", tone: "on", command: { text: "rerail install --remove --agents claude-code" },
    });
  });

  it("says whether a connected agent's tools can read Rerail's data, warning only when there is something to do", () => {
    expect(agentStatus(agent({ found: true, connected: true, access: "kept-out" })).data).toEqual({ text: "kept-out because", warn: false, fix: null });
    // Not wholly kept out, with nothing the person can change (Cursor, Codex, Claude Code on Windows): a fact, not a warning.
    expect(agentStatus(agent({ found: true, connected: true, access: "file-tools" })).data).toEqual({ text: "file-tools because", warn: false, fix: null });
    expect(agentStatus(agent({ found: true, connected: true, access: "open" })).data).toEqual({ text: "open because", warn: false, fix: null });
    expect(agentStatus(agent({ found: true, connected: true, access: "file-tools", fix: "Run /sandbox." })).data).toEqual({ text: "file-tools because", warn: true, fix: "Run /sandbox." });
    expect(agentStatus(agent({ found: true, connected: true, problem: "settings.json is not valid JSON" })).data).toBeUndefined();
    expect(agentStatus(agent({ found: true })).data).toBeUndefined();
  });

  it("offers the connect command for an agent on this computer that is not connected", () => {
    expect(agentStatus(agent({ found: true }))).toMatchObject({
      state: "On this computer, not connected", command: { text: "rerail install --agents claude-code" },
    });
  });

  it("offers nothing for an agent not on this machine", () => {
    expect(agentStatus(agent({}))).toMatchObject({ state: "Not found on this machine", tone: "off", command: null });
  });

  it("says the check did not finish when there is a problem, even for an agent that reads connected", () => {
    expect(agentStatus(agent({ found: true, connected: true, problem: "settings.json is not valid JSON" }))).toMatchObject({
      state: "Couldn’t check", command: null, problem: "settings.json is not valid JSON",
    });
  });
});

describe("the version in About Rerail and the top bar", () => {
  it("links a version to its release page on GitHub", () => {
    expect(releaseUrl("0.2.0")).toBe("https://github.com/neralabs/rerail/releases/tag/v0.2.0");
  });

  it("orders versions by number, a prerelease before its release", () => {
    expect(isNewerVersion("0.2.0", "0.1.15")).toBe(true);
    expect(isNewerVersion("0.10.0", "0.9.9")).toBe(true);
    expect(isNewerVersion("0.2.0", "0.2.0")).toBe(false);
    expect(isNewerVersion("0.1.9", "0.2.0")).toBe(false);
    expect(isNewerVersion("0.2.0", "0.2.0-beta.1")).toBe(true);
    expect(isNewerVersion("0.2.0-beta.2", "0.2.0-beta.10")).toBe(false);
    expect(isNewerVersion("latest", "0.2.0")).toBe(false);
  });

  it("orders prereleases by semver precedence, the release candidates' -next.N included", () => {
    // semver 11.4's own example, each one after the one before.
    const chain = ["1.0.0-alpha", "1.0.0-alpha.1", "1.0.0-alpha.beta", "1.0.0-beta", "1.0.0-beta.2", "1.0.0-beta.11", "1.0.0-rc.1", "1.0.0"];
    for (const [i, later] of chain.entries()) {
      if (i === 0) continue;
      expect(isNewerVersion(later, chain[i - 1]!)).toBe(true);
      expect(isNewerVersion(chain[i - 1]!, later)).toBe(false);
    }
    expect(isNewerVersion("0.3.0-next.10", "0.3.0-next.9")).toBe(true);
    // ASCII order, not the browser's locale: uppercase sorts before lowercase.
    expect(isNewerVersion("1.0.0-alpha", "1.0.0-Beta")).toBe(true);
  });

  it("names a newer version only when the daemon reports one above the version running", () => {
    expect(availableRelease({ version: "0.2.0", update: { latest: "0.3.0", checkedAt: 1 } })).toBe("0.3.0");
    expect(availableRelease({ version: "0.2.0", update: { latest: "0.2.0", checkedAt: 1 } })).toBeNull();
    expect(availableRelease({ version: "0.3.0", update: { latest: "0.2.0", checkedAt: 1 } })).toBeNull();
    // A daemon that doesn't check, or hasn't had an answer yet, says nothing; a page that has not heard from it has no health.
    expect(availableRelease({ version: "0.2.0" })).toBeNull();
    expect(availableRelease({ version: "0.2.0", update: null })).toBeNull();
    expect(availableRelease(null)).toBeNull();
  });

  it("names the release a pre-release install reaches: the same version once promoted, or a newer one, never an older one", () => {
    const on = (version: string, updateChannel: string | null, latest: string) => ({ version, updateChannel, update: { latest, checkedAt: 1 } });
    // 0.3.0 installed from next, then promoted to latest: updating moves this computer to latest.
    expect(availableRelease(on("0.3.0", "next", "0.3.0"))).toBe("0.3.0");
    expect(availableRelease(on("0.3.0-beta.1", "beta", "0.3.0"))).toBe("0.3.0");
    expect(availableRelease(on("0.3.0-next.2", "next", "0.3.1"))).toBe("0.3.1");
    // A next build latest has not reached yet: nothing to update to.
    expect(availableRelease(on("0.3.0", "next", "0.2.1"))).toBeNull();
    expect(availableRelease(on("0.3.0-next.2", "next", "0.2.1"))).toBeNull();
    // On latest, or where the daemon cannot tell the channel, the same version is up to date.
    expect(availableRelease(on("0.3.0", "latest", "0.3.0"))).toBeNull();
    expect(availableRelease(on("0.3.0", null, "0.3.0"))).toBeNull();
  });

  it("says a promoted version running is now a release, and that updating moves this computer to releases", () => {
    const promoted = { version: "0.3.0", updateChannel: "next", update: { latest: "0.3.0", checkedAt: 1 } };
    expect(releaseHeadline(promoted, "0.3.0")).toBe("Rerail 0.3.0 is now a release");
    expect(promotedNote(promoted, "0.3.0")).toBe("Updating moves this computer from next to releases.");
    const newer = { version: "0.3.0", updateChannel: "next", update: { latest: "0.3.1", checkedAt: 1 } };
    expect(releaseHeadline(newer, "0.3.1")).toBe("Rerail 0.3.1 is available");
    expect(promotedNote(newer, "0.3.1")).toBeNull();
  });

  it("marks a pre-release: a version from a channel other than latest, or one with a prerelease part", () => {
    expect(preReleaseNote({ version: "0.2.2", updateChannel: "next" })).toBe("This computer updates from next, a pre-release channel: versions still in QA, not releases.");
    expect(preReleaseNote({ version: "0.2.0-beta.1", updateChannel: "beta" })).toContain("updates from beta");
    expect(preReleaseNote({ version: "0.3.0-next.1", updateChannel: "latest" })).toBe("Rerail 0.3.0-next.1 is a pre-release, still in QA.");
    // A daemon that cannot tell the channel (a checkout's, a signed customer profile's): the version alone decides.
    expect(preReleaseNote({ version: "0.3.0-next.1", updateChannel: null })).toBe("Rerail 0.3.0-next.1 is a pre-release, still in QA.");
    expect(preReleaseNote({ version: "0.2.2", updateChannel: "latest" })).toBeNull();
    expect(preReleaseNote({ version: "0.2.2", updateChannel: null })).toBeNull();
    expect(preReleaseNote(null)).toBeNull();
  });
});

describe("a repo's rule tag", () => {
  it("reads No rules added for a repo set up with nothing added", () => {
    expect(repoTag(ruleCountsOf([]))).toBe("No rules added");
  });

  it("reads 0 rules on when every rule is off, not No rules added", () => {
    expect(repoTag(ruleCountsOf([entry("a", { on: false }), entry("b", { on: false })]))).toBe("0 rules on");
  });

  it("counts a rule added at two folders once, on only where it is on in both", () => {
    const counts = ruleCountsOf([entry("a"), entry("a", { folder: "web" }), entry("b"), entry("b", { folder: "web", on: false })]);
    expect(counts).toEqual({ total: 2, on: 1 });
    expect(repoTag(counts)).toBe("1 rule on");
  });

  it("does not count a rule whose options do not apply as on", () => {
    expect(ruleCountsOf([entry("a"), entry("b", { configError: "bad option" })])).toEqual({ total: 2, on: 1 });
  });

  it("is unknown until the counts are read", () => {
    expect(repoTag(null)).toBeNull();
  });
});

describe("a repo's line in the repo choices", () => {
  const repo = (over: Partial<{ setUp: boolean; started: boolean; checkoutCount: number }> = {}) =>
    ({ setUp: true, started: true, checkoutCount: 1, ...over });

  it("says set up, then the rules on, then the checkouts when there are several", () => {
    expect(repoLine(repo(), { total: 12, on: 12 })).toBe("Set up · 12 rules on");
    expect(repoLine(repo({ checkoutCount: 2 }), { total: 50, on: 50 })).toBe("Set up · 50 rules on · 2 checkouts");
    expect(repoLine(repo(), { total: 0, on: 0 })).toBe("Set up · No rules added");
  });

  it("says a repo that is not set up runs nothing, whatever it holds", () => {
    expect(repoLine(repo({ setUp: false, started: true }), null)).toBe("Not set up · no rules run");
    expect(repoLine(repo({ setUp: false, checkoutCount: 3 }), { total: 2, on: 2 })).toBe("Not set up · no rules run · 3 checkouts");
  });

  it("says Off with the rules it holds while a repo is off, and only On or Off until the counts are read", () => {
    expect(repoLine(repo({ started: false }), { total: 12, on: 0 })).toBe("Set up · Off · 12 rules");
    expect(repoLine(repo({ started: false, checkoutCount: 2 }), null)).toBe("Set up · Off · 2 checkouts");
    expect(repoLine(repo(), null)).toBe("Set up · On");
  });
});

describe("the install date", () => {
  it("shows the day with its year", () => {
    expect(installedLabel(Date.UTC(2026, 8, 3, 12))).toBe("Sep 3, 2026");
  });

  it("is unknown before the database exists", () => {
    expect(installedLabel(null)).toBeNull();
  });
});

describe("reading every repo's rule counts", () => {
  type Answer = { status: number; body?: unknown; etag?: string };
  let answers: Map<string, Answer>;
  let requests: Array<{ key: string; ifNoneMatch: string | null }>;

  beforeEach(() => {
    answers = new Map();
    requests = [];
    vi.stubGlobal("location", { origin: "http://127.0.0.1:4000" });
    vi.stubGlobal("fetch", async (input: URL, init: { headers?: Record<string, string> } = {}) => {
      const key = new URL(input).searchParams.get("repository") ?? "";
      requests.push({ key, ifNoneMatch: init.headers?.["if-none-match"] ?? null });
      const answer = answers.get(key) ?? { status: 404 };
      const headers = answer.etag === undefined ? {} : { etag: answer.etag };
      return new Response(answer.body === undefined ? null : JSON.stringify(answer.body), { status: answer.status, headers });
    });
  });

  afterEach(async () => {
    await loadRepoRuleCounts([]);
    vi.unstubAllGlobals();
  });

  const rules = (...entries: object[]) => ({ repositoryKey: "k", checkoutPath: null, setUp: true, rules: entries, unavailable: [] });

  it("reads each repo's own count, a set-up repo with no rules included", async () => {
    answers.set("store", { status: 200, etag: "\"s1\"", body: rules(entry("a"), entry("b", { on: false })) });
    answers.set("billing", { status: 200, etag: "\"b1\"", body: rules() });

    expect(await loadRepoRuleCounts(["store", "billing", "docs"])).toBe(true);

    expect(repoRuleCounts("store")).toEqual({ total: 2, on: 1 });
    expect(repoRuleCounts("billing")).toEqual({ total: 0, on: 0 });
    expect(repoRuleCounts("docs")).toBeNull();
  });

  it("asks again with the tag it holds and keeps the counts on 304", async () => {
    answers.set("store", { status: 200, etag: "\"s1\"", body: rules(entry("a")) });
    await loadRepoRuleCounts(["store"]);
    answers.set("store", { status: 304, etag: "\"s1\"" });

    expect(await loadRepoRuleCounts(["store"])).toBe(false);

    expect(requests.at(-1)).toEqual({ key: "store", ifNoneMatch: "\"s1\"" });
    expect(repoRuleCounts("store")).toEqual({ total: 1, on: 1 });
  });

  it("drops the count of a repo that is no longer listed or no longer answers", async () => {
    answers.set("store", { status: 200, etag: "\"s1\"", body: rules(entry("a")) });
    answers.set("billing", { status: 200, etag: "\"b1\"", body: rules(entry("a")) });
    await loadRepoRuleCounts(["store", "billing"]);
    answers.delete("store");

    expect(await loadRepoRuleCounts(["store"])).toBe(true);

    expect(repoRuleCounts("store")).toBeNull();
    expect(repoRuleCounts("billing")).toBeNull();
  });
});

describe("Settings Default rule location row gating", () => {
  let priorView: typeof ui.view;
  let priorScope: typeof ui.scope;

  beforeEach(() => {
    priorView = ui.view;
    priorScope = ui.scope;
  });

  afterEach(() => {
    vi.unstubAllGlobals();
    ui.view = priorView;
    setScope(priorScope);
    setNeeds(() => []);
    data.health = null;
    data.personalRulesExperiment = null;
    data.defaultLocation = null;
    data.userConfigError = null;
  });

  it("hides Default rule location and skips /api/user-config when personalRulesExperiment is false, and shows it when true", async () => {
    const requested: string[] = [];
    vi.stubGlobal("location", { origin: "http://127.0.0.1:4000" });
    vi.stubGlobal("fetch", async (input: URL | string) => {
      const path = typeof input === "string" ? input : input.pathname;
      requested.push(path);
      if (path === "/api/coding-agents") return new Response(JSON.stringify({ agents: [] }), { status: 200 });
      if (path === "/api/presentation-preferences") return new Response(JSON.stringify({ preferences: [] }), { status: 200 });
      if (path === "/api/user-config") return new Response(JSON.stringify({ defaultLocation: "personal", error: null }), { status: 200 });
      return new Response(JSON.stringify({}), { status: 200 });
    });

    const root = installDom();
    data.repositories = [];
    data.presence = "compact";

    data.personalRulesExperiment = false;
    enterSettings();
    renderSettings(root);
    await Promise.resolve();
    expect(requested).not.toContain("/api/user-config");
    expect(root.textContent).not.toContain("Default rule location");

    data.personalRulesExperiment = true;
    enterSettings();
    await new Promise(resolve => setTimeout(resolve, 0));
    renderSettings(root);
    expect(requested).toContain("/api/user-config");
    expect(root.textContent).toContain("Default rule location");
    expect(data.defaultLocation).toBe("personal");
  });

  it("drives personalRulesExperiment from /healthz and surfaces first-poll /api/user-config failures instead of sticking on ellipsis (F27)", async () => {
    let pid = 10;
    let experiments: string[] = [];
    let userConfigFails = true;

    const root = installDom();
    vi.stubGlobal("location", { origin: "http://127.0.0.1:4000" });
    vi.stubGlobal("fetch", async (input: URL | string) => {
      const url = typeof input === "string" ? new URL(input, "http://127.0.0.1:4000") : input;
      if (url.pathname === "/healthz") {
        return new Response(JSON.stringify({ version: "1", pid, experiments, database: { path: "/tmp/rerail.sqlite" } }), { status: 200 });
      }
      if (url.pathname === "/api/repositories") return new Response(JSON.stringify({ repositories: [] }), { status: 200 });
      if (url.pathname === "/api/user-config") {
        if (userConfigFails) return new Response(JSON.stringify({ error: "internal", message: "boom reading config" }), { status: 500 });
        return new Response(JSON.stringify({ defaultLocation: "personal", error: null }), { status: 200 });
      }
      return new Response(JSON.stringify({}), { status: 200 });
    });

    setScope(null);
    setNeeds(() => []);
    ui.view = "settings";
    Object.assign(data, {
      health: null,
      repositories: [],
      presence: "compact",
      defaultLocation: null,
      userConfigError: null,
      personalRulesExperiment: null,
    });

    // Drive refresh() directly (no real poll loop or change-stream timers) and check flag-off first.
    await refresh();
    expect(data.personalRulesExperiment).toBe(false);
    renderSettings(root);
    expect(root.textContent).not.toContain("Default rule location");

    // Daemon restarts with PERSONAL_RULES enabled while already on Settings, and /api/user-config fails.
    pid = 11;
    experiments = ["PERSONAL_RULES"];
    await refresh();
    await vi.waitFor(() => expect(data.userConfigError).toMatch(/500|boom/u));
    expect(data.personalRulesExperiment).toBe(true);

    renderSettings(root);
    expect(root.textContent).toContain("Default rule location");
    expect(root.textContent).toContain("Couldn’t read ~/.rerail/config.json:");
    expect(root.findButtons("retryuserconfig").map(b => b.textContent)).toEqual(["Retry"]);

    // Clicking Retry recovers without restarting the daemon (same pid).
    userConfigFails = false;
    settingsActions.retryuserconfig();
    await vi.waitFor(() => expect(data.defaultLocation).toBe("personal"));
    expect(data.userConfigError).toBeNull();
    renderSettings(root);
    expect(root.findButtons("retryuserconfig")).toEqual([]);
    expect(root.findButtons("defaultlocation").map(b => b.textContent)).toEqual(["Team (.rerail/rules)", "Personal (~/.rerail/rules)"]);
  });
});

describe("a Settings switch after its write", () => {
  const NOT_ON_DISK = "the change was made, but Rerail could not confirm it is on the disk (EIO)";
  let answer: { status: number; body: unknown };
  /** The writes sent. The page's own reads, which `changeScope` starts, are not under test: they stay unanswered. */
  let writes: unknown[];

  beforeEach(() => {
    writes = [];
    toast.mockReset();
    vi.stubGlobal("location", { origin: "http://127.0.0.1:4000" });
    vi.stubGlobal("fetch", async (_input: URL, init: { method?: string; body?: string } = {}) => {
      if (init.method !== "PUT") return await new Promise<Response>(() => {});
      writes.push(JSON.parse(init.body ?? "null"));
      return new Response(JSON.stringify(answer.body), { status: answer.status });
    });
    changeScope({ repository: "A", checkout: "/work/a" });
    data.presence = "compact";
    data.followGitignore = true;
    data.defaultLocation = "team";
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  const switches = [
    { name: "the footer", act: () => settingsActions.presence("silent"), shown: () => data.presence, was: "compact", now: "silent" },
    { name: "Follow .gitignore", act: () => settingsActions.gitignore("off"), shown: () => data.followGitignore, was: true, now: false },
    { name: "Default rule location", act: () => settingsActions.defaultlocation("personal"), shown: () => data.defaultLocation, was: "team", now: "personal" },
  ];

  it.each(switches)("$name keeps its new value when the daemon made the change but could not confirm it on the disk", async ({ act, shown, now }) => {
    answer = { status: 503, body: { error: "not-on-disk", message: NOT_ON_DISK } };
    await act();

    expect(writes).toHaveLength(1);
    expect(shown()).toBe(now);
    expect(toast).toHaveBeenCalledExactlyOnceWith("The change was made, but Rerail could not confirm it is on the disk (EIO).");
  });

  it.each(switches)("$name goes back to its old value when the write fails", async ({ act, shown, was }) => {
    answer = { status: 403, body: { error: "agent-not-permitted", message: "not yours" } };
    await act();

    expect(shown()).toBe(was);
    expect(toast).toHaveBeenCalledExactlyOnceWith(expect.stringMatching(/^Couldn’t change .+ answered 403/u));
  });
});
