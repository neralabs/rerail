/**
 * The dashboard's reads of one scope, against a real daemon API (not stubbed answers): each page reads a scope's rules
 * (`/api/repository/rules`) and its packs (`/api/rule-packs`) apart, and files a rule by the pack the second read lists
 * for the source the first names. Two reads of one scope that disagree misfile rules with no error anywhere, as the
 * repository picked with no checkout once filed its `.rerail/rules` rules as pack rules, not Custom rules. So for every
 * scope the dashboard opens a repository in: every pack a rule names is one the page's pack read lists, and Custom
 * rules hold the same rules.
 */
import { execFileSync } from "node:child_process";
import { mkdirSync, realpathSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { changeScope, refreshNow, setNeeds, startPolling } from "../../../ui/poll.js";
import { data, isCustomRule, packById } from "../../../ui/state.js";
import { createRerailApi, DatabaseApiStores, operations } from "../../../src/api/index.js";
import { addAttachment, loadRuleCatalog, recordCheckout, setUpRepository, writeLibraryRule } from "../../../src/engine/index.js";
import { codeRule } from "../../support/rule-configuration-builders.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const roots: string[] = [];
let visibility: Array<() => void> = [];

function setHidden(hidden: boolean): void {
  vi.stubGlobal("document", { hidden, addEventListener: (_: string, listener: () => void) => visibility.push(listener) });
  for (const listener of visibility) listener();
}

afterEach(async () => {
  // A hidden tab ends every read and timer the page holds, so no later test sees this page's.
  setHidden(true);
  visibility = [];
  vi.unstubAllGlobals();
  await Promise.all(roots.splice(0).map(root => removeFolder(root)));
});

function git(cwd: string, ...args: string[]): void {
  execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd, stdio: "ignore" });
}

/** The page's rules, by how it files them: under Custom rules, or under the pack it names. */
function filed(): { custom: string[]; unknownPacks: string[] } {
  const rules = [...(data.rules as Map<string, { rule: { id: string }; source?: { kind: string; id: string } }>).values()];
  return {
    custom: rules.filter(isCustomRule).map(stored => stored.rule.id).sort(),
    unknownPacks: rules.filter(stored => stored.source?.kind === "pack" && packById(stored.source.id) === undefined)
      .map(stored => `${stored.rule.id} (pack ${stored.source!.id})`),
  };
}

describe("the dashboard's reads of one scope agree, against the daemon", () => {
  it("files a repository's own rules and the rules kept on this computer as Custom rules, whatever the scope it opens", async () => {
    const root = realpathSync.native(await mkdtemp(join(tmpdir(), "rerail-ui-scopes-")));
    roots.push(root);
    const main = join(root, "main");
    const linked = join(root, "linked");
    mkdirSync(main);
    git(main, "init", "-q", "-b", "main");
    git(main, "commit", "-q", "--allow-empty", "-m", "init");
    git(main, "worktree", "add", "-q", "-b", "linked", linked);
    const databasePath = join(root, "rerail.sqlite");
    const stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    try {
      const db = stores.database();
      const { repositoryKey } = recordCheckout(db, main, "person");
      recordCheckout(db, linked, "person");
      setUpRepository(db, repositoryKey, { packs: [] });
      // One rule of each kind the page lists under Custom rules: a main checkout's file, and one kept on this computer.
      mkdirSync(join(main, ".rerail", "rules"), { recursive: true });
      writeFileSync(join(main, ".rerail", "rules", "in-repo.json"), JSON.stringify(codeRule("in-repo", { mode: "steer" })));
      writeLibraryRule(db, loadRuleCatalog(), { kind: "code", rule: codeRule("on-this-computer", { mode: "log" }) });
      addAttachment(db, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "on-this-computer" });

      const app = createRerailApi(stores, operations, { version: "0.0.0-test" });
      vi.stubGlobal("location", { origin: "http://127.0.0.1:4737" });
      vi.stubGlobal("fetch", async (input: URL | string, init: RequestInit = {}) => {
        const url = new URL(input);
        // No change stream: the page reads when asked, as against a daemon that predates it. The daemon's own health
        // route sits outside the operations this app mounts.
        if (url.pathname === "/api/changes") return new Response(JSON.stringify({ error: "not-found" }), { status: 404 });
        if (url.pathname === "/healthz") return new Response(JSON.stringify({ version: "0.0.0-test", pid: process.pid }));
        return app.request(`${url.pathname}${url.search}`, init);
      });
      setHidden(false);
      setNeeds(() => ["rules", "packs"]);
      startPolling(() => {});

      // Every scope a person opens the repository in: picked from the list, and each of its checkouts.
      for (const scope of [{ repository: repositoryKey }, { repository: repositoryKey, checkout: main }, { repository: repositoryKey, checkout: linked }]) {
        changeScope(scope);
        // A read already in flight for the scope before answers first; the page's own read of this scope follows it.
        await vi.waitFor(async () => {
          await refreshNow();
          expect(data.rules.size, `the rules read for ${JSON.stringify(scope)}`).toBeGreaterThan(0);
        }, { timeout: 10_000, interval: 50 });
        expect(filed(), `the rules as the page files them for ${JSON.stringify(scope)}`).toEqual({ custom: ["in-repo", "on-this-computer"], unknownPacks: [] });
      }
    } finally {
      // The page stops reading before the daemon's database closes under it.
      setHidden(true);
      stores.close();
    }
  });
});
