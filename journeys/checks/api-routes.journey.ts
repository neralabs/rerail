/**
 * The api-routes check, not reviewed: the daemon routes a person reaches that no flow drives. A journey never opens a real browser, so the
 * dashboard's page is not driven; each route is called with the access token in the header `daemonClient` sends.
 *
 * Called as the dashboard's page calls it (the body and query its own code builds, `ui/poll.js`, `ui/actions.js`,
 * `ui/views/settings.js`): the coding agents Settings lists, the preference to show or hide the status line (set and
 * listed), a session's events, Follow .gitignore, stop and start, Try again on rules Rerail turned off for their budget,
 * and the history reset. The presentation is read as the
 * hooks and the status line read it (`src/presentation/session-presentation.ts`), and a session's audit settings are
 * changed by the CLI command, `rerail settings`.
 *
 * Called as a person calling the documented `/api` (docs/reference.md), where no shipped dashboard or CLI caller
 * exists at v0.2.2: a session's work links, the By Rerail rules, a rule in the library by its id, the address linked to a
 * repository, and the removal of a presentation preference.
 *
 * Each call's answer is asserted, and its effect is read back by a second route or the same one. The published packs
 * Add rule packs lists are read on a candidate that has the route.
 */
import { readFileSync, realpathSync, rmSync } from "node:fs";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { FIRST_CORE_TURNING_OVER_BUDGET_RULES_OFF, FIRST_CORE_WITH_PUBLISHED_PACKS, FIRST_CORE_WITH_RULE_MIGRATION, predatesRelease } from "../support/candidate-features.js";
import { CORE_PACKAGE, type CandidateSet } from "../support/candidate-set.js";
import { draftOf, importToLibrary, type CreatedRule } from "../support/created-rule.js";
import { daemonClient } from "../support/daemon-client.js";
import { setUpRerail } from "../support/install.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, type ScriptedSession } from "../support/scripted-agent.js";

/** npx downloads core and its engine package. */
const SETUP_TIMEOUT_MS = 1_200_000;
const STEP_TIMEOUT_MS = 300_000;

const SESSION_ID = "api-routes-session";
/** A rule a person writes in the library, never added to a repository, and on Log. */
const LIBRARY_RULE: CreatedRule = { id: "local:journey-api-library", marker: "apiLibraryCall", mode: "log" };
/** A rule a person keeps in the library and attaches to the repository, then moves into `.rerail/rules/` and removes the local copy of. */
const MOVABLE_RULE: CreatedRule = { id: "local:journey-api-move", marker: "apiMoveCall", mode: "log" };

interface Repository {
  repositoryKey: string;
  name: string;
  aliases: string[];
  started: boolean;
  state: string;
  followGitignore: boolean;
  setUp: boolean;
}
interface RepositoryContext {
  repository: Repository;
  checkout: { checkoutPath: string; state: string } | null;
}
interface Presentation {
  presence: "compact" | "silent";
  repositoryState: string;
  context?: { daemon: unknown; session: { session: { sessionId: string }; hud: unknown } | null };
}
interface Preference {
  repository: string;
  host: string;
  presence: "compact" | "silent";
}
interface WorkLink {
  kind: string;
  reference: string;
  url: string | null;
}
interface AuditControls {
  settings: { scope: string; mode: string };
}

describe("The daemon's routes, called as the dashboard and the CLI call them", () => {
  let sandbox: Sandbox | undefined;
  let candidate: CandidateSet;
  let session: ScriptedSession | undefined;
  let failed = false;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };
  const api = () => daemonClient(installed());
  const checkout = (): string => realpathSync(installed().repo);
  /** The one repository set-up started, as Settings lists it. */
  const repository = async (): Promise<Repository> => {
    const { repositories } = await api().get<{ repositories: Repository[] }>("/api/repositories");
    expect(repositories.map((each) => each.name), "the repositories the daemon lists").toHaveLength(1);
    return repositories[0]!;
  };
  /** The repository and checkout as the dashboard reads them for its scope (`ui/poll.js`). */
  const context = async (): Promise<RepositoryContext> => api().get("/api/repository", { checkout: checkout() });
  /** What a hook and the status line read of a session (`src/presentation/session-presentation.ts`). */
  const presentation = (query: Record<string, string> = {}): Promise<Presentation> =>
    api().get("/api/presentation", { repository: checkout(), host: "claude-code", sessionId: SESSION_ID, ...query });
  const settingsOf = async (): Promise<AuditControls> => {
    const ran = await installed().rerail(["settings", "--session", SESSION_ID, "--json"]);
    expect(ran.status, `rerail settings --session\n${ran.stdout}\n${ran.stderr}`).toBe(0);
    return JSON.parse(ran.stdout) as AuditControls;
  };
  /** Seed a machine-local rule in the library via `rerail rules import` without altering repository config. */
  const seedLibraryRule = async (entry: CreatedRule): Promise<{ id: string; title: string }> => {
    const { rule } = draftOf(entry);
    await importToLibrary(installed(), rule);
    return rule;
  };

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    candidate = await journeyCandidate();
    sandbox = await createSandbox({ name: "api-routes", repo: "python" });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: ["claude-code"] });
    session = scriptedSession(sandbox, "claude-code", SESSION_ID);
    await session.start();
    // A turn that breaks nothing, so the session has events beyond its start.
    const written = await session.write("src/api_routes_clean.py", "VALUE = 1\n");
    expect(written.steers, written.output).toEqual([]);
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((entry) => {
    if (entry.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await session?.stop().catch(() => undefined);
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`api-routes failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  it("lists the coding agents set-up connected, as Settings does", async () => {
    const { agents } = await api().get<{ agents: Array<{ id: string; found: boolean; connected: boolean }> }>("/api/coding-agents");
    expect(agents.map((agent) => agent.id), "the coding agents listed").toEqual(expect.arrayContaining(["claude-code", "codex", "cursor"]));
    expect(agents.find((agent) => agent.id === "claude-code"), "Claude Code, which set-up connected").toMatchObject({ found: true, connected: true });
  });

  it("answers a hook's and the status line's read of a session with its presence, the repository's state and the session's status", async () => {
    const read = await presentation();
    expect(read.repositoryState, "the repository's state").toBe("started");
    expect(read.presence, "the presence before any preference").toBe("compact");
    expect(read.context?.session?.session.sessionId, "the session the read names").toBe(SESSION_ID);
    expect(read.context?.session?.hud, "the session's status line figures").toBeDefined();
    // Without a session the read is the repository's alone.
    const repositoryOnly = await api().get<Presentation>("/api/presentation", { repository: checkout(), host: "claude-code" });
    expect(repositoryOnly.repositoryState).toBe("started");
    expect(repositoryOnly.context, "a read with no session carries none").toBeUndefined();
  });

  it("sets, lists and removes the preference to show or hide the status line, and the presentation follows each", async () => {
    const before = await api().get<{ preferences: Preference[] }>("/api/presentation-preferences");
    const defaults = (list: Preference[]): Preference | undefined => list.find((each) => each.repository === "" && each.host === "");
    expect(defaults(before.preferences), "no database default before").toBeUndefined();
    expect((await presentation()).presence).toBe("compact");

    // Settings' switch: the database default, for every repository and coding agent (`ui/views/settings.js:218`).
    const set = await api().put<{ preference: Preference }>("/api/presentation-preferences", { repository: "", host: "", presence: "silent" });
    expect(set.preference).toEqual({ repository: "", host: "", presence: "silent" });
    expect(defaults((await api().get<{ preferences: Preference[] }>("/api/presentation-preferences")).preferences), "the default listed").toEqual(set.preference);
    const silent = await presentation();
    expect(silent.presence, "a Claude Code session's presentation after the default").toBe("silent");
    expect(silent.context?.session, "a silent presentation reads no session unless asked").toBeNull();
    expect((await presentation({ onDemand: "true" })).context?.session?.session.sessionId, "a read that asks for it").toBe(SESSION_ID);

    const removed = await api().delete<{ removed: number }>("/api/presentation-preferences", { repository: "", host: "" });
    expect(removed.removed).toBe(1);
    expect(defaults((await api().get<{ preferences: Preference[] }>("/api/presentation-preferences")).preferences), "the default after its removal").toBeUndefined();
    expect((await presentation()).presence, "the presentation after the removal").toBe("compact");
  });

  it("reads and updates the user's default rule location through /api/user-config", async () => {
    const before = await api().get<{ defaultLocation: string }>("/api/user-config");
    expect(before.defaultLocation).toBe("team");
    const updated = await api().put<{ defaultLocation: string }>("/api/user-config", { defaultLocation: "personal" });
    expect(updated.defaultLocation).toBe("personal");
    expect((await api().get<{ defaultLocation: string }>("/api/user-config")).defaultLocation).toBe("personal");
    const restored = await api().put<{ defaultLocation: string }>("/api/user-config", { defaultLocation: "team" });
    expect(restored.defaultLocation).toBe("team");
  });

  it("pages a session's events in order, from where the last page ended", async () => {
    const path = `/api/sessions/${encodeURIComponent(SESSION_ID)}/events`;
    const first = await api().get<{ events: Array<{ sequence: number; kind: string }>; nextAfter: number; pageLimit: number }>(path, { limit: "2" });
    expect(first.events, "the first page").toHaveLength(2);
    expect(first.events.map((event) => event.sequence), "the sequence").toEqual([...first.events.map((event) => event.sequence)].sort((a, b) => a - b));
    expect(first.nextAfter, "where the page ended").toBe(first.events.at(-1)!.sequence);
    const next = await api().get<{ events: Array<{ sequence: number }> }>(path, { after: String(first.nextAfter), limit: "200" });
    expect(next.events.length, "the events after the first page").toBeGreaterThan(0);
    expect(next.events.every((event) => event.sequence > first.nextAfter), "each later event follows the first page").toBe(true);
  });

  it("links a session to a pull request, lists the link, and updates its address when the same reference is linked again", async () => {
    const path = `/api/sessions/${encodeURIComponent(SESSION_ID)}/work-links`;
    expect((await api().get<{ workLinks: WorkLink[] }>(path)).workLinks, "no links before").toEqual([]);
    const linked = await api().put<{ workLinks: WorkLink[] }>(path, { kind: "pull-request", reference: "journey/api-routes#1", url: "https://example.invalid/pull/1" });
    expect(linked.workLinks).toEqual([expect.objectContaining({ kind: "pull-request", reference: "journey/api-routes#1", url: "https://example.invalid/pull/1" })]);
    expect((await api().get<{ workLinks: WorkLink[] }>(path)).workLinks, "the link listed").toEqual(linked.workLinks);
    const relinked = await api().put<{ workLinks: WorkLink[] }>(path, { kind: "pull-request", reference: "journey/api-routes#1", url: "https://example.invalid/pull/1/files" });
    expect(relinked.workLinks, "one link, with the new address").toEqual([expect.objectContaining({ reference: "journey/api-routes#1", url: "https://example.invalid/pull/1/files" })]);
  });

  it("changes a session's ongoing audit settings with rerail settings, and reads them back", async () => {
    const before = (await settingsOf()).settings;
    const mode = before.mode === "log" ? "steer" : "log";
    const changed = await installed().rerail(["settings", "--session", SESSION_ID, "--mode", mode, "--json"]);
    expect(changed.status, `rerail settings --mode ${mode}\n${changed.stdout}\n${changed.stderr}`).toBe(0);
    expect((JSON.parse(changed.stdout) as AuditControls).settings.mode, "the mode the change answers with").toBe(mode);
    expect((await settingsOf()).settings.mode, "the mode read again").toBe(mode);
    expect((await api().get<AuditControls>(`/api/sessions/${encodeURIComponent(SESSION_ID)}/audit-settings`)).settings.mode, "the mode the API reads").toBe(mode);
    const restored = await installed().rerail(["settings", "--session", SESSION_ID, "--mode", before.mode, "--json"]);
    expect(restored.status, `${restored.stdout}\n${restored.stderr}`).toBe(0);
    expect((await settingsOf()).settings.mode, "the mode put back").toBe(before.mode);
  });

  it("lists the By Rerail rules of the installed packs, each with its pack, and only code rules when asked for them", async () => {
    type Listed = { kind: string; packId: string | null; rule: { id: string } };
    const listed = async (query: Record<string, string> = {}): Promise<Listed[]> => (await api().get<{ rules: Listed[] }>("/api/rerail-rules", query)).rules;
    const ids = (rules: Listed[]): string[] => rules.map((each) => each.rule.id).sort();
    const all = await listed();
    expect(all.length, "the rules of the installed packs").toBeGreaterThan(0);
    expect(all.some((rule) => typeof rule.packId === "string"), "a rule that names its pack").toBe(true);
    // The filter is by what a rule checks, source files (`code`) or the coding agent's tool calls (`conversation`), as
    // `ruleKindOf` (`src/engine/catalog/rule-store.ts`) reads it. A record's own `kind` is the format the rule is
    // written in, so a `.rerail` rule, the only kind the packs ship now, is listed as `rerail` under either filter, and
    // the answer does not say which of the two it checks. What is asserted is that the filters split the rules, each
    // rule under exactly one; a `.rerail` rule filed under the wrong one would not be caught here.
    const code = await listed({ kind: "code" });
    const conversation = await listed({ kind: "conversation" });
    // The installed packs ship rules that check source files, so the filter must list some: an empty answer would pass
    // the checks below.
    expect(code.length, "the rules listed for kind=code").toBeGreaterThan(0);
    expect(ids([...code, ...conversation]), "the rules of the two filters together, each listed once").toEqual(ids(all));
    expect(ids(code.filter((rule) => rule.kind === "conversation")), "rules written as conversation rules, listed for kind=code").toEqual([]);
    expect(ids(conversation.filter((rule) => rule.kind === "code")), "rules written as code rules, listed for kind=conversation").toEqual([]);
  });

  it("reads a library rule by its id, updates it, deletes it, and refuses brand-new local rules and deleted rules", async () => {
    const path = `/api/library-rules/${encodeURIComponent(LIBRARY_RULE.id)}`;
    const { rule } = draftOf(LIBRARY_RULE) as { rule: { id: string; title: string } };
    if (predatesRelease(candidate.core, FIRST_CORE_WITH_RULE_MIGRATION)) {
      const created = await api().put<{ rule: { kind: string; rule: { id: string } }; attached: unknown }>(path, { kind: "code", rule });
      expect(created.rule).toMatchObject({ kind: "code", rule: { id: LIBRARY_RULE.id } });
      expect(created.attached, "added to no repository").toBeNull();
    } else {
      expect(await api().request("PUT", path, { body: { kind: "code", rule } }), "brand-new local rule refused").toMatchObject({
        status: 409,
        body: { error: "new-rules-in-repo" },
      });
      await seedLibraryRule(LIBRARY_RULE);
    }
    expect((await api().get<{ rule: { rule: { id: string; title: string } } }>(path)).rule.rule, "the rule read by its id").toMatchObject({ id: LIBRARY_RULE.id, title: rule.title });
    const listed = await api().get<{ rules: Array<{ rule: { id: string } }> }>("/api/library-rules");
    expect(listed.rules.map((each) => each.rule.id), "the library lists it").toContain(LIBRARY_RULE.id);

    const replaced = await api().put<{ rule: { kind: string; rule: { id: string; title: string } }; attached: unknown }>(path, { kind: "code", rule: { ...rule, title: "Replaced by the journey" } });
    expect(replaced.rule).toMatchObject({ kind: "code", rule: { id: LIBRARY_RULE.id, title: "Replaced by the journey" } });
    expect(replaced.attached, "added to no repository").toBeNull();
    expect((await api().get<{ rule: { rule: { title: string } } }>(path)).rule.rule.title, "the replacement read back").toBe("Replaced by the journey");

    expect(await api().delete<{ removed: number }>(path)).toEqual({ removed: 1 });
    expect(await api().request("GET", path), "the rule after its deletion").toMatchObject({ status: 404, body: { error: "rule-not-found" } });
    expect(await api().request("DELETE", path), "a second deletion").toMatchObject({ status: 404, body: { error: "rule-not-found" } });
    expect((await api().get<{ rules: Array<{ rule: { id: string } }> }>("/api/library-rules")).rules.map((each) => each.rule.id)).not.toContain(LIBRARY_RULE.id);
  });

  it("moves a library rule into .rerail/rules/ and removes its local copy, on a candidate that has the routes", async (context) => {
    if (predatesRelease(candidate.core, FIRST_CORE_WITH_RULE_MIGRATION)) context.skip(`the candidate (${candidate.core}) predates POST /api/library-rules/{id}/move and /remove-local (first in ${FIRST_CORE_WITH_RULE_MIGRATION})`);
    const { repositoryKey } = await repository();
    const basePath = `/api/library-rules/${encodeURIComponent(MOVABLE_RULE.id)}`;
    const rule = await seedLibraryRule(MOVABLE_RULE);
    const attached = await api().put<{ rule: { rule: { id: string } }; attached: unknown }>(basePath, { kind: "code", rule, repository: repositoryKey, attach: true });
    expect(attached.rule.rule.id).toBe(MOVABLE_RULE.id);
    expect(attached.attached, "attached to the repository").not.toBeNull();

    const moved = await api().post<{ ruleId: string; filePath: string; relativePath: string; alreadyInRepo: boolean }>(`${basePath}/move`, { repository: repositoryKey, checkout: checkout() });
    expect(moved).toMatchObject({ ruleId: MOVABLE_RULE.id, alreadyInRepo: false });
    expect(moved.relativePath).toMatch(/^\.rerail\/rules\/.*\.json$/u);
    expect(JSON.parse(readFileSync(moved.filePath, "utf8"))).toMatchObject({ id: MOVABLE_RULE.id });
    expect(await api().post<{ alreadyInRepo: boolean }>(`${basePath}/move`, { repository: repositoryKey, checkout: checkout() })).toMatchObject({ alreadyInRepo: true });

    const waiting = await api().post<{ ruleId: string; cleaned: boolean; waitingForMerge?: { reason: string } }>(`${basePath}/remove-local`, { repository: repositoryKey, checkout: checkout() });
    expect(waiting).toMatchObject({ ruleId: MOVABLE_RULE.id, cleaned: false, waitingForMerge: expect.objectContaining({ reason: expect.any(String) }) });
    const removed = await api().post<{ ruleId: string; cleaned: boolean }>(`${basePath}/remove-local`, { repository: repositoryKey, checkout: checkout(), force: true });
    expect(removed).toMatchObject({ ruleId: MOVABLE_RULE.id, cleaned: true });
    expect(await api().request("GET", basePath), "the local copy after remove-local").toMatchObject({ status: 404, body: { error: "rule-not-found" } });
    rmSync(moved.filePath, { force: true });
  });

  it("links another address to the repository, and lists it among the repository's aliases", async () => {
    const { repositoryKey, aliases } = await repository();
    const address = "https://example.invalid/journey/api-routes-renamed.git";
    const linked = await api().post<{ repositoryKey: string; alias: string }>("/api/repository/aliases", { repository: repositoryKey, address });
    expect(linked.repositoryKey).toBe(repositoryKey);
    expect(linked.alias, "the alias the daemon recorded").toContain("api-routes-renamed");
    expect((await repository()).aliases, "the aliases listed").toEqual(expect.arrayContaining([...aliases, linked.alias]));
  });

  it("turns Follow .gitignore off and on for the repository, and the repository reads each back", async () => {
    const { repositoryKey } = await repository();
    expect((await context()).repository.followGitignore, "on by default").toBe(true);
    const off = await api().put<{ repository: Repository }>("/api/repository/follow-gitignore", { repository: repositoryKey, checkout: checkout(), followGitignore: false });
    expect(off.repository.followGitignore).toBe(false);
    expect((await context()).repository.followGitignore, "read back off").toBe(false);
    const on = await api().put<{ repository: Repository }>("/api/repository/follow-gitignore", { repository: repositoryKey, checkout: checkout(), followGitignore: true });
    expect(on.repository.followGitignore).toBe(true);
    expect((await context()).repository.followGitignore, "read back on").toBe(true);
  });

  it("stops Rerail in every checkout of the repository, then starts it again, and the presentation follows each", async () => {
    const { repositoryKey, name } = await repository();
    const stopped = await api().post<{ repository: Repository }>("/api/repository/stop", { repository: repositoryKey, scope: "repository" });
    expect(stopped.repository).toMatchObject({ name, started: false, state: "stopped" });
    expect((await context()).checkout?.state, "the checkout stopped").toBe("stopped");
    expect((await presentation()).repositoryState, "what the hooks read").toBe("stopped");

    const started = await api().post<{ repository: Repository }>("/api/repository/start", { repository: repositoryKey, scope: "repository" });
    expect(started.repository).toMatchObject({ name, started: true, state: "started", setUp: true });
    expect((await context()).checkout?.state, "the checkout started").toBe("started");
    expect((await presentation()).repositoryState, "what the hooks read").toBe("started");
  });

  it("lists the packs published on npm for the repository, on a candidate that has the route", async (context) => {
    if (predatesRelease(candidate.core, FIRST_CORE_WITH_PUBLISHED_PACKS)) context.skip(`the candidate (${candidate.core}) predates GET /api/rule-packs/published (first in ${FIRST_CORE_WITH_PUBLISHED_PACKS}, PR #1045)`);
    const { repositoryKey } = await repository();
    const published = await api().get<{ repositoryKey: string; checkoutPath: string; packs: unknown[]; unread?: unknown }>("/api/rule-packs/published", { repository: repositoryKey, checkout: checkout() });
    expect(published.repositoryKey).toBe(repositoryKey);
    expect(published.checkoutPath).toBe(checkout());
    expect(published.unread, "npm was read").toBeUndefined();
    expect(published.packs.length, "the packs the registry publishes").toBeGreaterThan(0);
  });

  it("runs again the rules Rerail turned off for their budget, as Try again does, and none is turned off here", async (context) => {
    if (predatesRelease(candidate.core, FIRST_CORE_TURNING_OVER_BUDGET_RULES_OFF)) context.skip(`the candidate (${candidate.core}) predates POST /api/repository/rules/try-again (first in ${FIRST_CORE_TURNING_OVER_BUDGET_RULES_OFF}, #1616)`);
    const { repositoryKey } = await repository();
    const listed = await api().get<{ rules: Array<{ rule: { id: string }; inactive?: { code: string } | null }> }>("/api/repository/rules", { repository: repositoryKey, checkout: checkout() });
    expect(listed.rules.filter((rule) => rule.inactive?.code === "budget-stop"), "rules Rerail turned off for their budget").toEqual([]);
    // The dashboard's Try again on one rule, then Try them all again; with nothing turned off, neither ends a stop.
    const ruleId = listed.rules[0]?.rule.id;
    expect(ruleId, "a rule of the repository").toBeDefined();
    expect(await api().post("/api/repository/rules/try-again", { repository: repositoryKey, ruleId })).toEqual({ repositoryKey, cleared: 0 });
    expect(await api().post("/api/repository/rules/try-again", { repository: repositoryKey })).toEqual({ repositoryKey, cleared: 0 });
  });

  it("clears the repository's history once its session has ended, and keeps its rules", async () => {
    const { repositoryKey } = await repository();
    await session!.stop();
    const rulesBefore = await api().get<{ rules: unknown[] }>("/api/repository/rules", { repository: repositoryKey, checkout: checkout() });
    const before = await api().get<{ sessions: Array<{ sessionId: string }> }>("/api/sessions");
    expect(before.sessions.map((each) => each.sessionId), "the session recorded before").toContain(SESSION_ID);

    const reset = await api().post<{ repositoryKey: string; sessions: number; openSessions: number }>("/api/repository/reset", { repository: repositoryKey });
    expect(reset.repositoryKey).toBe(repositoryKey);
    expect({ ended: reset.sessions >= 1, open: reset.openSessions }, `the sessions the reset cleared: ${JSON.stringify(reset)}`).toEqual({ ended: true, open: 0 });
    expect((await api().get<{ sessions: Array<{ sessionId: string }> }>("/api/sessions")).sessions.map((each) => each.sessionId), "the sessions recorded after").not.toContain(SESSION_ID);
    const rulesAfter = await api().get<{ rules: unknown[] }>("/api/repository/rules", { repository: repositoryKey, checkout: checkout() });
    expect(rulesAfter.rules, "the repository's rules, which a reset keeps").toHaveLength(rulesBefore.rules.length);
  }, STEP_TIMEOUT_MS);
});
