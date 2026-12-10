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

describe("a repository's own rules read with no checkout", () => {
  it("are listed for the repository, as the dashboard's repository view and its counts read them, and a setting on one is checked", async () => {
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
      mkdirSync(join(main, ".rerail", "rules"), { recursive: true });
      writeFileSync(join(main, ".rerail", "rules", "no-print.json"), JSON.stringify(codeRule("no-print", { mode: "steer" })));
      const app = createRerailApi(stores, operations, { version: "0.0.0-test" });
      const rulesOf = async (query: Record<string, string>): Promise<string[]> => {
        const response = await app.request(`/api/repository/rules?${new URLSearchParams(query)}`);
        expect(response.status).toBe(200);
        return ((await response.json()) as { rules: Array<{ rule: { id: string } }> }).rules.map(rule => rule.rule.id);
      };

      // A checkout's read records the file; the repository's read then lists it, with no checkout named.
      expect(await rulesOf({ checkout: join(root, "linked") })).toContain("no-print");
      expect(await rulesOf({ repository: repositoryKey })).toContain("no-print");

      const set = await app.request("/api/repository/settings", {
        method: "PUT",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ repository: repositoryKey, owner: "repository", targets: [{ kind: "rule", id: "no-print" }], mode: "log" }),
      });
      expect(set.status).toBe(200);
    } finally {
      stores.close();
    }
  });
});
