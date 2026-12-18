/**
 * `rerail migrate`'s two custom-rules steps through the runner: `personal-rules` (every database rule into the Rerail
 * home's files) stopped before each of its writes and run again, and `custom-rules` asking team or personal for each rule
 * a repository runs and never guessing.
 */
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { sql } from "drizzle-orm";
import { describe, expect, it } from "vitest";
import { customRulesStep } from "../../../src/cli/migration/steps/custom-rules-step.js";
import { personalRulesStep } from "../../../src/cli/migration/steps/personal-rules-step.js";
import { physicalPath } from "../../../src/engine/catalog/checkout-control.js";
import { recordCheckout } from "../../../src/engine/catalog/repository-registry.js";
import { addAttachment, setUpRepository } from "../../../src/engine/catalog/rule-configuration.js";
import { upsertLibraryRule } from "../../../src/engine/catalog/rule-library.js";
import { loadRuleCatalog } from "../../../src/engine/catalog/rule-catalog.js";
import { applyMigration, planMigration, type MigrationWrite } from "../../../src/engine/migration/upgrade-migration.js";
import { openRerailDatabase, RERAIL_DATABASE_FILE } from "../../../src/engine/storage/database.js";
import { runProgram } from "../../support/processes/run-program.js";
import { codeRule, conversation, temporaryDirectory } from "../../support/rule-configuration-builders.js";

function git(cwd: string, ...args: string[]): string {
  return runProgram("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd }).trim();
}

/** A home whose database holds a repository's custom rules as 0.2.x left them, and that repository's checkout. */
async function machine(): Promise<{ home: string; repo: string }> {
  const home = await temporaryDirectory();
  const repo = physicalPath(await temporaryDirectory());
  git(repo, "init", "--quiet", "-b", "main");
  git(repo, "remote", "add", "origin", "https://github.com/acme/team-app.git");
  await writeFile(join(repo, "README.md"), "# app\n");
  git(repo, "add", ".");
  git(repo, "commit", "--quiet", "-m", "initial");
  const db = openRerailDatabase(join(home, RERAIL_DATABASE_FILE));
  try {
    const installed = loadRuleCatalog(home);
    const checkout = recordCheckout(db, repo, "person");
    setUpRepository(db, checkout.repositoryKey, { packs: [], rules: [], settings: [] });
    upsertLibraryRule(db, installed, codeRule("local:no-print", { mode: "steer" }), "code");
    upsertLibraryRule(db, installed, conversation("local:schema-talk"), "conversation");
    for (const id of ["local:no-print", "local:schema-talk"]) {
      addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: id });
    }
  } finally {
    db.$client.close();
  }
  return { home, repo };
}

function state(home: string, repo: string): unknown {
  const db = openRerailDatabase(join(home, RERAIL_DATABASE_FILE), { readonly: true });
  try {
    const rules = join(home, "rules");
    return {
      files: existsSync(rules) ? readdirSync(rules).sort().map(name => [name, readFileSync(join(rules, name), "utf8")]) : [],
      config: existsSync(join(home, "rules.json")) ? readFileSync(join(home, "rules.json"), "utf8") : null,
      repoRules: existsSync(join(repo, ".rerail", "rules")) ? readdirSync(join(repo, ".rerail", "rules")).sort() : [],
      rows: db.all(sql`SELECT rule_id, document_json FROM library_rules ORDER BY rule_id`),
      records: db.all(sql`SELECT rule_id, text_digest, entry_digest, row_digest, pending_row_digest FROM home_rule_records ORDER BY rule_id`),
    };
  } finally {
    db.$client.close();
  }
}

describe("personal-rules step", () => {
  it("stopped before any one of its writes, the next rerail migrate finishes it to the state of a run never stopped", async () => {
    const clean = await machine();
    const writes: MigrationWrite[] = [];
    const first = await applyMigration({ home: clean.home, steps: [personalRulesStep] }, { beforeWrite: write => void writes.push(write), backup: false });
    expect(first.steps[0]).toMatchObject({ applied: true, converged: true });
    const expected = state(clean.home, clean.repo);
    expect(writes.length).toBeGreaterThan(2);

    for (let stopAt = 0; stopAt < writes.length; stopAt += 1) {
      const m = await machine();
      const stopped = await applyMigration({ home: m.home, steps: [personalRulesStep] }, {
        backup: false,
        beforeWrite: (_write, index) => {
          if (index === stopAt) throw new Error(`stopped before write ${index}`);
        },
      });
      expect(stopped.steps[0]?.stopped, `stop before write ${stopAt}`).toContain(`stopped before write ${stopAt}`);
      const resumed = await applyMigration({ home: m.home, steps: [personalRulesStep] }, { backup: false });
      expect(resumed.steps[0]?.converged ?? true, `stop before write ${stopAt}`).toBe(true);
      expect(state(m.home, m.repo), `stop before write ${stopAt}`).toEqual(expected);
    }
  });
});

describe("custom-rules step", () => {
  it("asks team or personal for each rule the repository runs, writes nothing into it unanswered, and does each answer once", async () => {
    const { home, repo } = await machine();
    await applyMigration({ home, steps: [personalRulesStep] }, { backup: false });

    const unanswered = await planMigration({ home, repository: repo, steps: [customRulesStep], repositoryFiles: true });
    expect(unanswered.steps[0]?.questions.map(question => question.id)).toEqual(["team:local:no-print", "team:local:schema-talk"]);
    expect(unanswered.steps[0]?.items.every(item => item.outcome === "keep")).toBe(true);
    const waiting = await applyMigration({ home, repository: repo, steps: [customRulesStep], repositoryFiles: true }, { backup: false });
    expect(waiting.steps[0]?.applied).toBe(false);
    expect(existsSync(join(repo, ".rerail"))).toBe(false);

    const answers = new Map([["team:local:no-print", "team"], ["team:local:schema-talk", "personal"]]);
    const applied = await applyMigration({ home, repository: repo, steps: [customRulesStep], repositoryFiles: true, answers }, { backup: false });
    expect(applied.steps[0]).toMatchObject({ applied: true, converged: true });
    expect(readdirSync(join(repo, ".rerail", "rules"))).toEqual(["no-print.json"]);
    expect(JSON.parse(readFileSync(join(home, "rules.json"), "utf8")).rules["local:schema-talk"]).toMatchObject({ personal: true });

    // Neither is asked again, with or without the answers.
    const after = await planMigration({ home, repository: repo, steps: [customRulesStep], repositoryFiles: true });
    expect(after.steps[0]).toMatchObject({ pending: false, questions: [] });
    // The database keeps the moved rule's row until its file is on the default branch; the personal one stays in step.
    expect((await planMigration({ home, steps: [personalRulesStep] })).steps[0]?.pending).toBe(false);
  });
});
