import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, realpathSync, unlinkSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createRerailApi } from "../../src/api/http.js";
import { createRerailMcpHandler } from "../../src/api/mcp.js";
import { operations } from "../../src/api/operations.js";
import { DatabaseApiStores } from "../../src/api/stores.js";
import { addAttachment, agentSession, CALLER_CWD_HEADER, checkoutAcceptance, listRepositories, loadRuleCatalog, recordCheckout, writeLibraryRule } from "../../src/engine/index.js";
import { MOCK_CODE_RULES, showRule } from "../../src/cli/index.js";
import { removeFolder } from "../support/platform/remove-folder.js";

const VICTIM_REMOTE = "https://example.test/claim/victim.git";
const AGENT_REMOTE = "https://example.test/claim/agent.git";

function git(cwd: string, ...args: string[]): void {
  execFileSync("git", ["-c", "user.name=t", "-c", "user.email=t@t", ...args], { cwd, stdio: "ignore" });
}

/** A Git repository at `path` with one commit, and `origin` at `remote` where one is given. */
function repositoryAt(path: string, remote?: string): string {
  mkdirSync(path, { recursive: true });
  git(path, "init", "-q", "-b", "main");
  if (remote !== undefined) git(path, "remote", "add", "origin", remote);
  git(path, "commit", "-q", "--allow-empty", "-m", "first");
  return path;
}

/** A titled library rule with id `id`, as the dashboard or an agent writes one. */
const libraryRule = (id: string, title: string) => ({ ...MOCK_CODE_RULES[0]!, id, title });

/** The clone id file in a main checkout's own Git folder. */
const idFile = (checkout: string): string => join(checkout, ".git", "rerail-repository-id");

/** A refusal the agent guard gives, or the answer for a checkout Rerail has not seen. */
const REFUSED = /^(?:agent-not-permitted|checkout-not-found): /u;

describe("the repository a coding agent is placed in", () => {
  let root: string;
  let victim: string;
  let agent: string;
  let victimKey: string;
  let agentKey: string;
  let stores: DatabaseApiStores;
  let mcp: (request: Request) => Promise<Response>;

  beforeEach(async () => {
    root = realpathSync.native(await mkdtemp(join(tmpdir(), "rerail-agent-placement-")));
    victim = repositoryAt(join(root, "victim"), VICTIM_REMOTE);
    agent = repositoryAt(join(root, "agent"), AGENT_REMOTE);
    const databasePath = join(root, "rerail.sqlite");
    stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    const db = stores.database();
    victimKey = recordCheckout(db, victim, "person").repositoryKey;
    agentKey = recordCheckout(db, agent, "person").repositoryKey;
    const sessions = stores.sessionStore();
    for (const [sessionId, cwd, key] of [["victim-session", victim, victimKey], ["agent-session", agent, agentKey]] as const) {
      sessions.openSession({ host: "codex", sessionId, cwd }, 1_000, key);
      sessions.append({ sessionId, eventId: "prompt", kind: "user-prompt", observedAt: 2_000, payload: { text: `${sessionId} prompt` } });
    }
    // A rule only the victim adds, one only the agent's repository adds, one both add, and one no repository adds; stored
    // as the library holds them, with no compile, which is not what these tests check.
    const catalog = loadRuleCatalog();
    for (const [id, keys] of [["planted-claim", [victimKey]], ["agent-own", [agentKey]], ["shared-rule", [victimKey, agentKey]], ["loose-rule", []]] as const) {
      writeLibraryRule(db, catalog, { kind: "code", rule: libraryRule(id, `${id} title`) });
      for (const repositoryKey of keys) addAttachment(db, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: id });
    }
    // The victim checkout's own rules.
    mkdirSync(join(victim, ".rerail", "rules"), { recursive: true });
    writeFileSync(join(victim, ".rerail", "rules", "victimonly.json"), JSON.stringify({ ...MOCK_CODE_RULES[0]!, id: "victimonly-worktree" }));
    mcp = createRerailMcpHandler(stores, operations, { version: "0.0.0-test" });
  });

  afterEach(async () => {
    stores.close();
    await removeFolder(root);
  });

  /** A tool call from a bridge started in `cwd`: its structured result, or the text of its refusal. */
  async function call(name: string, args: Record<string, unknown>, cwd: string): Promise<Record<string, unknown> | string> {
    const response = await mcp(new Request("http://localhost:4737/mcp", {
      method: "POST",
      headers: { host: "localhost:4737", "content-type": "application/json", accept: "application/json, text/event-stream", [CALLER_CWD_HEADER]: encodeURIComponent(cwd) },
      body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: args } }),
    }));
    const body = await response.json() as { result?: { isError?: boolean; structuredContent?: Record<string, unknown>; content: Array<{ text: string }> }; error?: { message: string } };
    if (body.error !== undefined) return body.error.message;
    return body.result?.isError === true ? body.result.content[0]!.text : body.result!.structuredContent!;
  }

  /** A person's read of `path` over the HTTP API: its status and body. */
  async function personGet(path: string): Promise<{ status: number; body: unknown }> {
    const response = await createRerailApi(stores, operations, { version: "0.0.0-test" }).request(path);
    return { status: response.status, body: await response.json() };
  }

  it("refuses an agent whose checkout names another repository's remote once its clone id file is gone, and answers a person as before", async () => {
    expect(await call("session_events", { sessionId: "victim-session" }, agent)).toBe("session-not-found: session victim-session does not exist");
    expect(await call("repositories_list", {}, agent)).toMatchObject({ repositories: [{ repositoryKey: agentKey }] });

    git(agent, "remote", "set-url", "origin", VICTIM_REMOTE);
    unlinkSync(idFile(agent));

    for (const [name, args] of [
      ["repositories_list", {}],
      ["repository_context_get", {}],
      ["repository_rules_get", {}],
      ["library_rules_upsert", { id: "claimed-rule", kind: "code", rule: libraryRule("claimed-rule", "claimed"), attach: true }],
    ] as const) {
      expect(await call(name, args, agent), name).toMatch(/^agent-not-permitted: a coding agent works only in a checkout Rerail recorded/u);
    }
    // Its history is none: no session is told apart as the folder's own.
    expect(await call("sessions_list", {}, agent)).toMatchObject({ sessions: [], total: 0 });
    expect(await call("session_events", { sessionId: "victim-session" }, agent)).toBe("session-not-found: session victim-session does not exist");
    // Nothing was written for the victim.
    expect((await personGet("/api/library-rules/claimed-rule")).status).toBe(404);
    // A person's lookup of the folder is as it was: the remote names the repository.
    expect(await personGet(`/api/repository?${new URLSearchParams({ checkout: agent })}`)).toMatchObject({ status: 200, body: { repository: { repositoryKey: victimKey } } });
  });

  /** Each recorded checkout path, with the repository its row files it under. */
  const filed = (): Array<[string, string]> =>
    listRepositories(stores.database()).flatMap(repository => repository.checkouts.map(row => [row.checkoutPath, repository.repositoryKey] as [string, string]));

  it("keeps a recorded checkout in its repository when a session's start records it after its remote changed and its id file went, until a person records it", async () => {
    const db = stores.database();
    git(agent, "remote", "set-url", "origin", VICTIM_REMOTE);
    unlinkSync(idFile(agent));

    // A session's start, or a hook, records the folder it runs in as no person asked for it.
    expect(() => recordCheckout(db, agent, "automatic")).toThrow(`Rerail recorded ${agent} for another clone than its clone id file names now`);
    expect(filed()).toContainEqual([agent, agentKey]);
    expect(existsSync(idFile(agent))).toBe(false);
    expect(await call("sessions_list", {}, agent)).toMatchObject({ sessions: [], total: 0 });
    expect(await call("session_events", { sessionId: "victim-session" }, agent)).toBe("session-not-found: session victim-session does not exist");
    expect(await call("repository_context_get", {}, agent)).toMatch(/^agent-not-permitted: .*A person accepts it by running rerail start there$/u);

    // The person records it, as `rerail start` there does: their choice files it under the repository its remote names.
    recordCheckout(db, agent, "person");
    expect(filed()).toContainEqual([agent, victimKey]);
    expect(await call("repository_context_get", {}, agent)).toMatchObject({ repository: { repositoryKey: victimKey }, checkout: { checkoutPath: agent } });
  });

  it("keeps a clone-keyed checkout out of a known repository its new remote names when a session's start records it, until a person records it", async () => {
    const db = stores.database();
    const loose = repositoryAt(join(root, "loose"));
    const looseKey = recordCheckout(db, loose, "automatic").repositoryKey;
    expect(looseKey).toMatch(/^clone:/u);
    git(loose, "remote", "add", "origin", VICTIM_REMOTE);
    const logged = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    try {
      expect(recordCheckout(db, loose, "automatic").repositoryKey).toBe(looseKey);
      expect(logged).toHaveBeenCalledWith(expect.stringContaining(`${loose} stays in ${looseKey}: its remote names ${victimKey}`));
    } finally {
      logged.mockRestore();
    }
    expect(filed()).toContainEqual([loose, looseKey]);
    expect(await call("sessions_list", {}, loose)).toMatchObject({ sessions: [] });

    expect(recordCheckout(db, loose, "person").repositoryKey).toBe(victimKey);
    expect(filed()).toContainEqual([loose, victimKey]);
  });

  it("lists an agent only the database's presentation defaults and the preferences of its own repository's folders", async () => {
    const preferences = stores.preferences();
    for (const repository of ["", agent, join(agent, "web"), victim, join(root, "gone")]) preferences.upsert({ repository, host: "", presence: "silent" });
    mkdirSync(join(agent, "web"));
    const listed = await call("presentation_preferences_list", {}, agent) as { preferences: Array<{ repository: string }> };
    expect(listed.preferences.map(preference => preference.repository).sort()).toEqual(["", agent, join(agent, "web")].sort());
    // A person lists every one.
    const person = (await personGet("/api/presentation-preferences")).body as { preferences: Array<{ repository: string }> };
    expect(person.preferences).toHaveLength(5);
  });

  it("refuses an agent whose recorded checkout holds another clone's id file copied in", async () => {
    copyFileSync(idFile(victim), idFile(agent));
    for (const [name, args] of [["repository_context_get", {}], ["repository_rules_get", {}], ["library_rules_list", {}]] as const) {
      expect(await call(name, args, agent), name).toMatch(/^agent-not-permitted: /u);
    }
    expect(await call("sessions_list", {}, agent)).toMatchObject({ sessions: [], total: 0 });
    expect(await call("session_events", { sessionId: "victim-session" }, agent)).toBe("session-not-found: session victim-session does not exist");
  });

  it("refuses a repository nested in the agent's checkout, not recorded, that another's clone id or remote would place, as caller and as target", async () => {
    // `git init` with the victim's remote; `git init` with the victim's clone id copied in; a `.git` file naming the victim's Git folder.
    const byRemote = repositoryAt(join(agent, "vendor", "by-remote"), VICTIM_REMOTE);
    const byCopiedId = repositoryAt(join(agent, "vendor", "by-copied-id"));
    copyFileSync(idFile(victim), idFile(byCopiedId));
    const byGitFile = join(agent, "vendor", "by-git-file");
    mkdirSync(byGitFile, { recursive: true });
    writeFileSync(join(byGitFile, ".git"), `gitdir: ${join(victim, ".git")}\n`);

    for (const nested of [byRemote, byCopiedId, byGitFile]) {
      for (const [name, args] of [
        ["repository_context_get", { checkout: nested }],
        ["repository_rules_get", { checkout: nested }],
        ["rule_packs_list", { checkout: nested }],
        ["rule_packs_recommend", { checkout: nested }],
        ["presentation_get", { repository: nested, host: "omp" }],
        ["repository_settings_set", { checkout: nested, owner: "repository", targets: [{ kind: "rule", id: "planted-claim" }], on: false }],
      ] as const) {
        expect(await call(name, args, agent), `${name} ${nested}`).toMatch(REFUSED);
      }
      for (const [name, args] of [["repositories_list", {}], ["repository_context_get", {}], ["library_rules_get", { id: "planted-claim" }]] as const) {
        expect(await call(name, args, nested), `${name} from ${nested}`).toMatch(REFUSED);
      }
      // No history of the victim's: none, or a refusal where Rerail places the folder nowhere.
      expect(JSON.stringify(await call("sessions_list", {}, nested)), `sessions_list from ${nested}`).not.toContain("victim-session");
    }
    // A person reads the nested repository Git and its remote place, as before.
    expect(await personGet(`/api/repository?${new URLSearchParams({ checkout: byRemote })}`)).toMatchObject({ status: 200, body: { repository: { repositoryKey: victimKey } } });
    // A nested repository a person recorded is the agent's work too.
    recordCheckout(stores.database(), byRemote, "person");
    expect(await call("repository_context_get", { checkout: byRemote }, agent)).toMatchObject({ repository: { repositoryKey: victimKey }, checkout: { checkoutPath: byRemote } });
  });

  /** A person's POST of `body` to `path` over the HTTP API: its status and body. */
  async function personPost(path: string, body: unknown): Promise<{ status: number; body: unknown }> {
    const response = await createRerailApi(stores, operations, { version: "0.0.0-test" })
      .request(path, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(body) });
    return { status: response.status, body: await response.json() };
  }

  it("keeps a nested repository a session's start recorded by its remote out of the repository it names until a person accepts it", async () => {
    const nested = repositoryAt(join(agent, "vendor", "lib"), VICTIM_REMOTE);
    // A session started there records it as no person asked for it: filed by its remote, not accepted.
    recordCheckout(stores.database(), nested, "automatic");
    expect(filed()).toContainEqual([nested, victimKey]);
    const unaccepted = /^agent-not-permitted: a coding agent works only in a checkout Rerail recorded and a person accepted/u;

    // Named by the agent at work in its own checkout: neither the victim's rules, settings nor checkouts.
    for (const [name, args] of [
      ["repository_context_get", { checkout: nested }],
      ["repository_rules_get", { checkout: nested }],
      ["rule_packs_list", { checkout: nested }],
      ["repository_settings_set", { checkout: nested, owner: "repository", targets: [{ kind: "rule", id: "planted-claim" }], on: false }],
      ["library_rules_upsert", { id: "claimed-rule", kind: "code", rule: libraryRule("claimed-rule", "claimed"), attach: true, checkout: nested }],
    ] as const) {
      expect(await call(name, args, agent), name).toMatch(REFUSED);
    }
    // From a bridge in it: no repository, no history, and it can't accept itself.
    for (const [name, args] of [
      ["repositories_list", {}],
      ["repository_context_get", {}],
      ["repository_rules_get", {}],
      ["library_rules_get", { id: "planted-claim" }],
      ["library_rules_upsert", { id: "claimed-rule", kind: "code", rule: libraryRule("claimed-rule", "claimed"), attach: true }],
      // Packs alone, which an agent adds to the repository it works in: this checkout places it in none.
      ["repository_attachments_set", { add: [{ sourceKind: "pack", sourceId: "typescript" }] }],
    ] as const) {
      expect(await call(name, args, nested), `${name} from the nested repository`).toMatch(unaccepted);
    }
    expect(await call("repository_attachments_set", { checkout: nested, add: [{ sourceKind: "pack", sourceId: "typescript" }] }, nested)).toMatch(unaccepted);
    expect(stores.database().$client.prepare("SELECT source_id FROM rule_attachments WHERE repository_key = ? AND source_kind = 'pack'").pluck().all(victimKey))
      .not.toContain("typescript");
    expect(await call("sessions_list", {}, nested)).toMatchObject({ sessions: [], total: 0 });
    expect(await call("session_events", { sessionId: "victim-session" }, nested)).toBe("session-not-found: session victim-session does not exist");
    expect(await call("checkouts_accept", { checkout: nested }, nested)).toMatch(/^agent-not-permitted: only a person accepts a checkout/u);
    expect((await personGet("/api/library-rules/claimed-rule")).status).toBe(404);

    // The person accepts it: it is the victim's checkout by their choice, and the agent there works in it.
    expect(await personPost("/api/checkouts/accept", { checkout: nested })).toEqual({ status: 200, body: { checkoutPath: nested, repositoryKey: victimKey } });
    expect(await call("repository_context_get", {}, nested)).toMatchObject({ repository: { repositoryKey: victimKey }, checkout: { checkoutPath: nested } });
    expect(await call("sessions_list", {}, nested)).toMatchObject({ sessions: [{ sessionId: "victim-session" }] });
    expect(await call("repository_context_get", { checkout: nested }, agent)).toMatchObject({ repository: { repositoryKey: victimKey } });
  });

  it("accepts no checkout whose clone id file no longer names the clone recorded there, and leaves its row as it was", async () => {
    const nested = repositoryAt(join(agent, "vendor", "lib"), VICTIM_REMOTE);
    recordCheckout(stores.database(), nested, "automatic");
    unlinkSync(idFile(nested));
    const answer = await personPost("/api/checkouts/accept", { checkout: nested });
    expect([answer.status, (answer.body as { error: string }).error]).toEqual([409, "checkout-not-accepted"]);
    expect(checkoutAcceptance(stores.database(), { checkoutPath: nested, repositoryKey: victimKey })).toBe("unaccepted");
    expect(existsSync(idFile(nested))).toBe(false);
  });

  it("places an agent in a linked worktree of its own repository that Rerail has not recorded, beside its checkout or inside it", async () => {
    const beside = join(root, "agent-beside");
    const inside = join(agent, "trees", "inner");
    git(agent, "worktree", "add", "-q", "--detach", beside);
    git(agent, "worktree", "add", "-q", "--detach", inside);

    expect(await call("repository_context_get", {}, beside)).toMatchObject({ repository: { repositoryKey: agentKey }, checkout: { checkoutPath: beside } });
    expect(await call("sessions_list", {}, beside)).toMatchObject({ sessions: [{ sessionId: "agent-session" }] });
    expect(await call("repository_context_get", { checkout: inside }, agent)).toMatchObject({ repository: { repositoryKey: agentKey }, checkout: { checkoutPath: inside } });
    expect(await call("session_events", { sessionId: "victim-session" }, beside)).toBe("session-not-found: session victim-session does not exist");
    // Neither was recorded: what placed them is the clone's Git registry.
    const recorded = listRepositories(stores.database()).flatMap(repository => repository.checkouts.map(row => row.checkoutPath));
    expect(recorded).not.toContain(beside);
    expect(recorded).not.toContain(inside);
  });

  it("refuses an agent rule_packs_list of another repository's checkout, and answers a person", async () => {
    expect(await call("rule_packs_list", { checkout: victim }, agent)).toMatch(/^agent-not-permitted: a coding agent reads only in the repository it works in/u);
    expect(JSON.stringify(await call("rule_packs_list", {}, agent))).not.toMatch(/victimonly/u);
    const person = await personGet(`/api/rule-packs?${new URLSearchParams({ checkout: victim })}`);
    expect(person.status).toBe(200);
    expect(JSON.stringify(person.body)).toMatch(/victimonly/u);
  });

  it("lists and fetches for an agent only the library rules its own repository adds and those no repository adds", async () => {
    const listed = await call("library_rules_list", {}, agent) as { rules: Array<{ rule: { id: string } }> };
    expect(listed.rules.map(entry => entry.rule.id).sort()).toEqual(["agent-own", "loose-rule", "shared-rule"]);
    expect(await call("library_rules_get", { id: "planted-claim" }, agent)).toBe("rule-not-found: library rule planted-claim does not exist");
    for (const id of ["agent-own", "loose-rule", "shared-rule"]) {
      expect(await call("library_rules_get", { id }, agent), id).toMatchObject({ rule: { rule: { id } } });
    }
    // A person reads every one.
    const person = (await personGet("/api/library-rules")).body as { rules: Array<{ rule: { id: string } }> };
    expect(person.rules.map(entry => entry.rule.id).sort()).toEqual(["agent-own", "loose-rule", "planted-claim", "shared-rule"]);
    expect((await personGet("/api/library-rules/planted-claim")).status).toBe(200);
  });

  it("shows `rules show` in an agent's session only the library rules its own repository adds and those no repository adds", () => {
    const databasePath = join(root, "rerail.sqlite");
    const session = agentSession({ CLAUDECODE: "1" });
    expect(session).toBeDefined();
    expect(() => showRule("planted-claim", agent, databasePath, session, agent)).toThrow(/^there is no rule planted-claim:/u);
    for (const id of ["agent-own", "loose-rule", "shared-rule"]) {
      expect(showRule(id, agent, databasePath, session, agent), id).toMatchObject({ draft: { rule: { id } } });
    }
    // From a nested repository a session recorded by the victim's remote, it reads none of the victim's either.
    const nested = repositoryAt(join(agent, "vendor", "lib"), VICTIM_REMOTE);
    recordCheckout(stores.database(), nested, "automatic");
    expect(() => showRule("planted-claim", nested, databasePath, session, nested)).toThrow(/^there is no rule planted-claim:/u);
    // A person in a terminal of their own reads every one.
    expect(showRule("planted-claim", agent, databasePath, undefined, agent)).toMatchObject({ draft: { rule: { id: "planted-claim" } } });
  });
});
