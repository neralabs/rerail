import { execFileSync } from "node:child_process";
import { mkdirSync, realpathSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { createRerailApi, DatabaseApiStores, operations } from "../../../../src/api/index.js";
import { recordCheckout, setUpRepository } from "../../../../src/engine/index.js";
import { codeRule } from "../../../support/rule-configuration-builders.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";

const roots: string[] = [];
afterEach(async () => {
  await Promise.all(roots.splice(0).map(root => removeFolder(root)));
});

function git(cwd: string, ...args: string[]): void {
  execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd, stdio: "ignore" });
}

describe("a repository's own rules read with no checkout, as the dashboard's repository view reads them", () => {
  it("are listed with the rules and as the worktree pack, follow an edit with no session at work, and take a setting", async () => {
    const root = realpathSync.native(await mkdtemp(join(tmpdir(), "rerail-api-own-rules-")));
    roots.push(root);
    const main = join(root, "main");
    mkdirSync(main);
    git(main, "init", "-q", "-b", "main");
    git(main, "commit", "-q", "--allow-empty", "-m", "init");
    git(main, "worktree", "add", "-q", "-b", "linked", join(root, "linked"));
    const databasePath = join(root, "rerail.sqlite");
    const stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    try {
      const db = stores.database();
      const { repositoryKey } = recordCheckout(db, main, "person");
      recordCheckout(db, join(root, "linked"), "person");
      setUpRepository(db, repositoryKey, { packs: [] });
      const rule = join(main, ".rerail", "rules", "no-print.json");
      mkdirSync(join(main, ".rerail", "rules"), { recursive: true });
      writeFileSync(rule, JSON.stringify(codeRule("no-print", { mode: "steer" })));
      const app = createRerailApi(stores, operations, { version: "0.0.0-test" });
      const query = new URLSearchParams({ repository: repositoryKey });
      const rulesRead = async (etag?: string): Promise<Response> =>
        app.request(`/api/repository/rules?${query}`, etag === undefined ? {} : { headers: { "if-none-match": etag } });
      const modeOf = async (response: Response): Promise<{ mode: string; packId: string | null } | undefined> => {
        expect(response.status).toBe(200);
        const { rules } = (await response.json()) as { rules: Array<{ rule: { id: string }; mode: string; source: { packId: string | null } }> };
        const found = rules.find(each => each.rule.id === "no-print");
        return found === undefined ? undefined : { mode: found.mode, packId: found.source.packId };
      };

      // No checkout was read first: the repository's own read records the main checkout's file.
      const first = await rulesRead();
      const etag = first.headers.get("etag") ?? undefined;
      expect(await modeOf(first)).toEqual({ mode: "steer", packId: "worktree" });
      // The packs it reads beside them hold the worktree pack, which files the rule under Custom rules.
      const packs = await app.request(`/api/rule-packs?${query}`);
      expect(packs.status).toBe(200);
      const { packs: listed } = (await packs.json()) as { packs: Array<{ publisher: string; rules: Array<{ id: string }> }> };
      expect(listed.find(pack => pack.publisher === "worktree")?.rules.map(each => each.id)).toEqual(["no-print"]);

      // An edit in the main checkout with no session at work shows at the next read, not as unchanged.
      writeFileSync(rule, JSON.stringify(codeRule("no-print", { mode: "log" })));
      expect(await modeOf(await rulesRead(etag))).toEqual({ mode: "log", packId: "worktree" });

      const set = await app.request("/api/repository/settings", {
        method: "PUT",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ repository: repositoryKey, owner: "repository", targets: [{ kind: "rule", id: "no-print" }], mode: "steer" }),
      });
      expect(set.status).toBe(200);

      // The checkout list reads each checkout as it is: the worktree's own rule, which no main checkout holds, is its alone.
      mkdirSync(join(root, "linked", ".rerail", "rules"), { recursive: true });
      writeFileSync(join(root, "linked", ".rerail", "rules", "no-input.json"), JSON.stringify(codeRule("no-input", { mode: "steer" })));
      const listed2 = await app.request(`/api/repository/checkouts?${query}`);
      expect(listed2.status).toBe(200);
      expect(((await listed2.json()) as { checkouts: unknown[] }).checkouts).toEqual([
        { checkoutPath: main, main: true, branch: "main", state: "stopped", onlyHere: [] },
        { checkoutPath: join(root, "linked"), main: false, branch: "linked", state: "stopped", onlyHere: [{ ruleId: "no-input", fileName: "no-input.json" }] },
      ]);
    } finally {
      stores.close();
    }
  });
});
