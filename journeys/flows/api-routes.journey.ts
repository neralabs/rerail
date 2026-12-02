/**
 * The daemon routes a person reaches through the dashboard or the CLI that no other journey drives. The dashboard's
 * page is not opened here (a journey never opens a real browser), so each route is called as the page calls it: the
 * access token in the header `daemonClient` sends, the body and query the page's own code builds (`ui/poll.js`,
 * `ui/actions.js`, `ui/views/settings.js`), and the hooks' own query for the presentation. A route with a CLI command
 * is reached by the command. Each call's answer is asserted, and its effect is read back by a second route or the same
 * one.
 *
 * - presentation: the status line's and the hooks' read (`src/presentation/session-presentation.ts`), and Settings'
 *   preference for showing or hiding it, set, listed and removed;
 * - the coding agents Settings lists, the session's events and work links, the By Rerail rules, and a rule a person
 *   creates, read, replaced and deleted by its id;
 * - the repository's own settings: the address it answers to, Follow .gitignore, stopped and started, and its history
 *   reset;
 * - `rerail settings --session`: a session's ongoing audit settings, read and changed;
 * - the published packs Add rule packs lists, on a candidate that has the route.
 */
import { realpathSync } from "node:fs";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { predatesRelease } from "../support/candidate-features.js";
import { CORE_PACKAGE, type CandidateSet } from "../support/candidate-set.js";
import { draftOf, type CreatedRule } from "../support/created-rule.js";
import { daemonClient } from "../support/daemon-client.js";
import { setUpRerail } from "../support/install.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, type ScriptedSession } from "../support/scripted-agent.js";

/** npx downloads core and its engine package. */
const SETUP_TIMEOUT_MS = 1_200_000;
const STEP_TIMEOUT_MS = 300_000;

/**
 * The first core release with `GET /api/rule-packs/published`, the packs Add rule packs offers (PR #1045). An older
 * core answers 404 not-found, so the check is skipped for it, by the candidate's version alone.
 */
// TODO(PR 1045): set to the first core release that contains 31b8c5d4e5 once one is tagged.
const FIRST_CORE_WITH_PUBLISHED_PACKS = "0.2.3";

const SESSION_ID = "api-routes-session";
/** A rule a person writes in the library, never added to a repository, and on Log. */
const LIBRARY_RULE: CreatedRule = { id: "local:journey-api-library", marker: "apiLibraryCall", mode: "log" };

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
    expect(written.steered, written.output).toBe(false);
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
    const harness = (list: Preference[]): Preference | undefined => list.find((each) => each.repository === "" && each.host === "claude-code");
    expect(harness(before.preferences), "no preference for Claude Code before").toBeUndefined();
    expect((await presentation()).presence).toBe("compact");

    // Settings' switch: the harness default, with no repository (`ui/views/settings.js`).
    const set = await api().put<{ preference: Preference }>("/api/presentation-preferences", { repository: "", host: "claude-code", presence: "silent" });
    expect(set.preference).toEqual({ repository: "", host: "claude-code", presence: "silent" });
    expect(harness((await api().get<{ preferences: Preference[] }>("/api/presentation-preferences")).preferences), "the preference listed").toEqual(set.preference);
    const silent = await presentation();
    expect(silent.presence, "the presentation after the preference").toBe("silent");
    expect(silent.context?.session, "a silent presentation reads no session unless asked").toBeNull();
    expect((await presentation({ onDemand: "true" })).context?.session?.session.sessionId, "a read that asks for it").toBe(SESSION_ID);

    const removed = await api().delete<{ removed: number }>("/api/presentation-preferences", { repository: "", host: "claude-code" });
    expect(removed.removed).toBe(1);
    expect(harness((await api().get<{ preferences: Preference[] }>("/api/presentation-preferences")).preferences), "the preference after its removal").toBeUndefined();
    expect((await presentation()).presence, "the presentation after the removal").toBe("compact");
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
    const all = await api().get<{ rules: Array<{ kind: string; packId: string | null; rule: { id: string } }> }>("/api/rerail-rules");
    expect(all.rules.length, "the rules of the installed packs").toBeGreaterThan(0);
    expect(all.rules.some((rule) => typeof rule.packId === "string"), "a rule that names its pack").toBe(true);
    const code = await api().get<{ rules: Array<{ kind: string }> }>("/api/rerail-rules", { kind: "code" });
    expect(code.rules.every((rule) => rule.kind === "code"), "the kinds listed for code").toBe(true);
    expect(code.rules.length, "the code rules are some of all").toBeLessThanOrEqual(all.rules.length);
  });

  it("creates a rule in the library, reads it by its id, replaces it, deletes it, and refuses it once gone", async () => {
    const path = `/api/library-rules/${encodeURIComponent(LIBRARY_RULE.id)}`;
    const { rule } = draftOf(LIBRARY_RULE) as { rule: { id: string; title: string } };
    const created = await api().put<{ rule: { kind: string; rule: { id: string } }; attached: unknown }>(path, { kind: "code", rule });
    expect(created.rule).toMatchObject({ kind: "code", rule: { id: LIBRARY_RULE.id } });
    expect(created.attached, "added to no repository").toBeNull();
    expect((await api().get<{ rule: { rule: { id: string; title: string } } }>(path)).rule.rule, "the rule read by its id").toMatchObject({ id: LIBRARY_RULE.id, title: rule.title });
    const listed = await api().get<{ rules: Array<{ rule: { id: string } }> }>("/api/library-rules");
    expect(listed.rules.map((each) => each.rule.id), "the library lists it").toContain(LIBRARY_RULE.id);

    const replaced = await api().put<{ rule: { rule: { title: string } } }>(path, { kind: "code", rule: { ...rule, title: "Replaced by the journey" } });
    expect(replaced.rule.rule.title).toBe("Replaced by the journey");
    expect((await api().get<{ rule: { rule: { title: string } } }>(path)).rule.rule.title, "the replacement read back").toBe("Replaced by the journey");

    expect(await api().delete<{ removed: number }>(path)).toEqual({ removed: 1 });
    expect(await api().request("GET", path), "the rule after its deletion").toMatchObject({ status: 404, body: { error: "rule-not-found" } });
    expect(await api().request("DELETE", path), "a second deletion").toMatchObject({ status: 404, body: { error: "rule-not-found" } });
    expect((await api().get<{ rules: Array<{ rule: { id: string } }> }>("/api/library-rules")).rules.map((each) => each.rule.id)).not.toContain(LIBRARY_RULE.id);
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

  it("lists the packs published on npm for the repository, on a candidate that has the route", async () => {
    if (predatesRelease(candidate.core, FIRST_CORE_WITH_PUBLISHED_PACKS)) {
      console.warn(`published packs: skipped: the candidate (${candidate.core}) predates GET /api/rule-packs/published (first in ${FIRST_CORE_WITH_PUBLISHED_PACKS})`);
      return;
    }
    const { repositoryKey } = await repository();
    const published = await api().get<{ repositoryKey: string; checkoutPath: string; packs: unknown[]; unread?: unknown }>("/api/rule-packs/published", { repository: repositoryKey, checkout: checkout() });
    expect(published.repositoryKey).toBe(repositoryKey);
    expect(published.checkoutPath).toBe(checkout());
    expect(Array.isArray(published.packs), "the packs listed").toBe(true);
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
