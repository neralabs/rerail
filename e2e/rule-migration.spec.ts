import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import Database from "better-sqlite3";
import type { Page } from "@playwright/test";
import { expect, SEED_NOW, test } from "./dashboard-test.js";
import { REPOSITORY_ROOT, scenarioDashboardUrl, seedScenarioFolder, startScenarioDaemon } from "./support/scenario-daemon.js";

test.use({ timezoneId: "UTC" });

const MOVABLE_MATURE_RULE = "storefront-no-raw-fetch";
const CLI_ENTRY = join(REPOSITORY_ROOT, "dist", "cli", "cli.js");
const REGISTER_TSX = pathToFileURL(join(REPOSITORY_ROOT, "e2e", "support", "register-tsx.mjs")).href;

const AGENT_MARKERS = new Set([
  "CLAUDECODE",
  "CODEX_THREAD_ID",
  "CURSOR_AGENT",
  "PI_CODING_AGENT",
  "OMP_CODING_AGENT",
  "AI_AGENT",
]);

const sheet = (page: Page) => page.locator("#panel");

/** Clean environment isolated from the machine's Rerail home, outer Git variables, and coding-agent session markers. */
function isolatedEnv(rerailHome: string, userHome: string): NodeJS.ProcessEnv {
  const inherited = Object.fromEntries(
    Object.entries(process.env).filter(
      ([name]) => !name.startsWith("RERAIL_") && !name.startsWith("GIT_") && !AGENT_MARKERS.has(name),
    ),
  );
  return {
    ...inherited,
    RERAIL_HOME: rerailHome,
    HOME: userHome,
    RERAIL_AUTOSTART: "0",
    RERAIL_DEVICE_SECRET_STORE: "file",
    RERAIL_MODIFY_PATH: "0",
    GIT_CONFIG_NOSYSTEM: "1",
    TZ: "UTC",
  };
}

function runGit(cwd: string, args: readonly string[], env: NodeJS.ProcessEnv): string {
  const result = spawnSync(
    "git",
    ["-c", "user.name=Rerail E2E", "-c", "user.email=e2e@rerail.local", ...args],
    { cwd, env, encoding: "utf8" },
  );
  if (result.status !== 0) {
    throw new Error(`git ${args.join(" ")} failed in ${cwd} (exit ${String(result.status)}):\n${result.stderr}`);
  }
  return result.stdout.trim();
}

function runBuiltCli(
  cwd: string,
  args: readonly string[],
  env: NodeJS.ProcessEnv,
): { readonly status: number | null; readonly stdout: string; readonly stderr: string } {
  const result = spawnSync(process.execPath, [CLI_ENTRY, ...args], {
    cwd,
    env,
    encoding: "utf8",
    timeout: 60_000,
  });
  if (result.error !== undefined) throw result.error;
  return { status: result.status, stdout: result.stdout, stderr: result.stderr };
}

/** Query SQLite counts for a library rule, its library attachments, and its repository-level settings. */
function readRuleDbState(databasePath: string, ruleId: string): {
  readonly libraryRows: number;
  readonly attachmentRows: number;
  readonly repoSettings: readonly { readonly on: number | null; readonly mode: string | null }[];
} {
  const sqlite = new Database(databasePath, { readonly: true });
  try {
    const libraryRow = sqlite
      .prepare("SELECT COUNT(*) AS count FROM library_rules WHERE rule_id = ?")
      .get(ruleId) as { count: number };
    const attachmentRow = sqlite
      .prepare("SELECT COUNT(*) AS count FROM rule_attachments WHERE source_kind = 'library_rule' AND source_id = ?")
      .get(ruleId) as { count: number };
    const repoSettings = sqlite
      .prepare(
        "SELECT \"on\", mode FROM rule_settings WHERE owner_kind = 'repository' AND target_kind = 'rule' AND target_id = ?",
      )
      .all(ruleId) as { on: number | null; mode: string | null }[];
    return {
      libraryRows: libraryRow.count,
      attachmentRows: attachmentRow.count,
      repoSettings,
    };
  } finally {
    sqlite.close();
  }
}

/**
 * Seeds a real SQLite DB in `rerailHome` through the engine's own stores (in a child process, matching `seed-scenario.ts`)
 * with both `mainCheckout` and `worktreeCheckout` recorded, one movable library rule, and a repo-level `rule_settings`
 * override (`mode: "log"` on a rule whose default mode is `"steer"`).
 */
function seedCliMigrationDb(
  rerailHome: string,
  mainCheckout: string,
  worktreeCheckout: string,
  ruleId: string,
  env: NodeJS.ProcessEnv,
): void {
  const engineUrl = pathToFileURL(join(REPOSITORY_ROOT, "src", "engine", "index.ts")).href;
  const runtimeUrl = pathToFileURL(join(REPOSITORY_ROOT, "src", "runtime", "index.ts")).href;
  const script = `
    import { join } from "node:path";
    import {
      addAttachment,
      loadRuleCatalog,
      openRerailDatabase,
      recordCheckout,
      RERAIL_DATABASE_FILE,
      setRuleSetting,
      setUpRepository,
      upsertLibraryRule,
    } from ${JSON.stringify(engineUrl)};
    import { setRepositoryStarted } from ${JSON.stringify(runtimeUrl)};

    const [home, mainPath, worktreePath, ruleId] = process.argv.slice(1);
    const db = openRerailDatabase(join(home, RERAIL_DATABASE_FILE));
    try {
      const now = Date.now();
      const recorded = recordCheckout(db, mainPath, "person", now);
      recordCheckout(db, worktreePath, "person", now);
      const catalog = loadRuleCatalog(home);
      setUpRepository(db, recorded.repositoryKey, { packs: [], settings: [] }, now);
      setRepositoryStarted(db, recorded.repositoryKey, true, now);
      upsertLibraryRule(db, catalog, {
        format: "rerail.policy/v1",
        id: ruleId,
        revision: 1,
        mode: "steer",
        title: "Avoid dynamic eval calls",
        description: "Dynamic eval executes arbitrary strings and bypasses static checks.",
        scope: { include: ["src/**/*.ts"], exclude: [] },
        clauses: [{
          id: "no-eval",
          forbid: { regex: { source: "file.content", pattern: "\\\\beval\\\\(" } },
          violation: { anchor: "witness.span", code: "WIDGET-NO-EVAL", message: "Do not call eval()." },
        }],
      }, "code", { now, createdAt: now });
      addAttachment(db, { repositoryKey: recorded.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: ruleId }, now);
      setRuleSetting(db, {
        owner: { kind: "repository", repositoryKey: recorded.repositoryKey },
        folder: "",
        targetKind: "rule",
        targetId: ruleId,
        on: true,
        mode: "log",
      }, now);
    } finally {
      db.$client.close();
    }
  `;
  const result = spawnSync(
    process.execPath,
    ["--import", REGISTER_TSX, "--input-type=module", "-e", script, rerailHome, mainCheckout, worktreeCheckout, ruleId],
    { cwd: REPOSITORY_ROOT, env, encoding: "utf8", timeout: 60_000 },
  );
  if (result.status !== 0) {
    throw new Error(`seeding CLI migration DB failed (exit ${String(result.status)}):\n${result.stderr}`);
  }
}

test("dashboard migrates a computer-local rule to .rerail/rules, guards unmerged cleanup, and removes the local copy after commit on main", async ({ browser }) => {
  test.setTimeout(180_000);
  const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-e2e-rule-migration-")));
  const manifest = await seedScenarioFolder("mature", join(root, "mature"));
  const checkoutPath = manifest.primary.checkoutPath;
  const gitEnv = isolatedEnv(manifest.rerailHome, join(manifest.root, "user"));

  // Establish a real initial commit on `main` so `refs/heads/main` exists before the daemon starts.
  runGit(checkoutPath, ["add", "-A"], gitEnv);
  runGit(checkoutPath, ["commit", "-q", "-m", "initial commit"], gitEnv);

  const running = await startScenarioDaemon(manifest);
  const context = await browser.newContext({ timezoneId: "UTC" });
  const databasePath = join(manifest.rerailHome, "rerail.sqlite");
  const expectedRuleFile = join(checkoutPath, ".rerail", "rules", `${MOVABLE_MATURE_RULE}.json`);

  try {
    await context.addInitScript(([origin, token]) => {
      if (location.origin === origin) localStorage.setItem("rerail-access", token);
    }, [running.origin, running.accessToken] as const);

    const page = await context.newPage();
    await page.clock.setFixedTime(SEED_NOW);
    await page.goto(scenarioDashboardUrl(running.origin, manifest.primary, `rule/${MOVABLE_MATURE_RULE}`));

    // 1. Starts as a computer-local rule with "Move to repo".
    await expect(sheet(page).locator("dl.kv")).toContainText("Where it lives");
    await expect(sheet(page).locator("dl.kv")).toContainText("On this computer");
    const moveButton = sheet(page).locator('[data-act="movetorepo"]');
    await expect(moveButton).toBeVisible();
    await expect(moveButton).toHaveText("Move to repo");

    // 2. Move to repo writes `.rerail/rules/<id>.json`, updates the sheet in place, and persists across reload.
    await moveButton.click();
    await expect(page.locator("#toast")).toContainText(`.rerail/rules/${MOVABLE_MATURE_RULE}.json`);

    expect(existsSync(expectedRuleFile)).toBe(true);
    const writtenRule = JSON.parse(readFileSync(expectedRuleFile, "utf8")) as { id: string };
    expect(writtenRule.id).toBe(MOVABLE_MATURE_RULE);

    await expect(sheet(page).locator("dl.kv")).toContainText("In the repo, in .rerail/rules");
    await expect(moveButton).toHaveCount(0);
    const cleanButton = sheet(page).locator('[data-act="cleanlocal"]');
    await expect(cleanButton).toBeVisible();
    await expect(cleanButton).toHaveText("Remove local copy");

    await page.reload();
    await expect(sheet(page).locator("dl.kv")).toContainText("In the repo, in .rerail/rules");
    await expect(cleanButton).toBeVisible();

    // 3. Clicking "Remove local copy" before committing on `main` triggers the merge-wait prompt and keeps the DB fallback.
    await cleanButton.click();
    const forceButton = sheet(page).locator('[data-act="cleanlocalforce"]');
    const cancelButton = sheet(page).locator('[data-act="cleancancel"]');
    await expect(forceButton).toBeVisible();
    await expect(forceButton).toHaveText("Remove anyway");
    await expect(cancelButton).toBeVisible();
    await expect(cancelButton).toHaveText("Cancel");
    await expect(sheet(page)).toContainText("Not on main yet.");
    await expect(page.locator("#toast")).toContainText("Not on main yet.");

    const beforeCommitDb = readRuleDbState(databasePath, MOVABLE_MATURE_RULE);
    expect(beforeCommitDb.libraryRows).toBe(1);
    expect(beforeCommitDb.attachmentRows).toBe(1);

    await cancelButton.click();
    await expect(forceButton).toHaveCount(0);
    await expect(cleanButton).toBeVisible();

    // 4. Commit `.rerail/rules/` on `main`, then click "Remove local copy" again to complete cleanup.
    runGit(checkoutPath, ["add", ".rerail/rules"], gitEnv);
    runGit(checkoutPath, ["commit", "-q", "-m", "add rule"], gitEnv);

    await cleanButton.click();
    await expect(page.locator("#toast")).toContainText("Removed local copy. This repo now uses the file in .rerail/rules.");
    await expect(cleanButton).toHaveCount(0);
    await expect(moveButton).toHaveCount(0);
    await expect(sheet(page).locator("dl.kv")).toContainText("In the repo, in .rerail/rules");

    await page.reload();
    await expect(sheet(page).locator("dl.kv")).toContainText("In the repo, in .rerail/rules");
    await expect(cleanButton).toHaveCount(0);
    await expect(moveButton).toHaveCount(0);

    const afterCleanDb = readRuleDbState(databasePath, MOVABLE_MATURE_RULE);
    expect(afterCleanDb.libraryRows).toBe(0);
    expect(afterCleanDb.attachmentRows).toBe(0);
  } finally {
    await context.close();
    await running.stop();
    rmSync(root, { recursive: true, force: true });
  }
});

test("built CLI status, rules migrate, and --clean work end-to-end across main checkout and linked worktree while preserving rule_settings", async () => {
  test.setTimeout(120_000);
  expect(existsSync(CLI_ENTRY), `built CLI missing at ${CLI_ENTRY}; run npm run build:js`).toBe(true);

  const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-e2e-cli-migration-")));
  const rerailHome = join(root, "home");
  const userHome = join(root, "user");
  const mainCheckout = join(root, "widget-main");
  const worktreeCheckout = join(root, "widget-feature");
  const ruleId = "widget-no-eval";
  const env = isolatedEnv(rerailHome, userHome);

  try {
    mkdirSync(rerailHome, { recursive: true });
    mkdirSync(userHome, { recursive: true });
    mkdirSync(join(mainCheckout, "src"), { recursive: true });

    // Create a real Git repo on `main` plus a linked worktree on a feature branch.
    runGit(mainCheckout, ["init", "-q", "-b", "main"], env);
    runGit(mainCheckout, ["remote", "add", "origin", "https://github.com/acme/widget.git"], env);
    writeFileSync(join(mainCheckout, "README.md"), "# Widget\n");
    writeFileSync(join(mainCheckout, "src", "app.ts"), "export const answer = 42;\n");
    runGit(mainCheckout, ["add", "-A"], env);
    runGit(mainCheckout, ["commit", "-q", "-m", "initial commit"], env);
    runGit(mainCheckout, ["worktree", "add", "-q", "-b", "feat/work", worktreeCheckout], env);

    // Seed isolated SQLite DB with both checkouts, a movable library rule, and a repo-level `rule_settings` override.
    seedCliMigrationDb(rerailHome, mainCheckout, worktreeCheckout, ruleId, env);
    const databasePath = join(rerailHome, "rerail.sqlite");

    // 1. `rerail status` in main checkout (and linked worktree) flags the unmigrated rule.
    const statusBefore = runBuiltCli(mainCheckout, ["status"], env);
    expect(statusBefore.stdout).toContain("Custom rules on this computer: 1 rule");
    expect(statusBefore.stdout).toContain("not yet in .rerail/rules/");
    expect(statusBefore.stdout).toContain("run rerail rules migrate");

    const worktreeStatusBefore = runBuiltCli(worktreeCheckout, ["status"], env);
    expect(worktreeStatusBefore.stdout).toContain("not yet in .rerail/rules/");
    expect(worktreeStatusBefore.stdout).toContain("run rerail rules migrate");

    // 2. `rerail rules migrate --repo <main>` writes `.rerail/rules/<id>.json` with effective mode baked in.
    const migrateResult = runBuiltCli(mainCheckout, ["rules", "migrate", "--repo", mainCheckout], env);
    expect(migrateResult.status, migrateResult.stderr).toBe(0);
    expect(migrateResult.stdout).toContain(`.rerail/rules/${ruleId}.json`);
    expect(migrateResult.stdout).toContain(ruleId);

    const writtenFile = join(mainCheckout, ".rerail", "rules", `${ruleId}.json`);
    expect(existsSync(writtenFile)).toBe(true);
    const writtenDoc = JSON.parse(readFileSync(writtenFile, "utf8")) as { id: string; mode: string };
    expect(writtenDoc.id).toBe(ruleId);
    expect(writtenDoc.mode).toBe("log");
    // The linked worktree on the feature branch does not have the file yet.
    expect(existsSync(join(worktreeCheckout, ".rerail", "rules", `${ruleId}.json`))).toBe(false);

    // 3. `rerail status` in main checkout now flags the dual-present local fallback copy.
    const statusAfterMigrate = runBuiltCli(mainCheckout, ["status"], env);
    expect(statusAfterMigrate.stdout).toContain("1 migrated rule still has a local fallback copy");
    expect(statusAfterMigrate.stdout).toContain("rerail rules migrate --clean");

    // 4. `rerail rules migrate --clean --repo <main>` before committing holds off because it is not yet on `main`.
    const cleanBeforeCommit = runBuiltCli(mainCheckout, ["rules", "migrate", "--clean", "--repo", mainCheckout], env);
    expect(cleanBeforeCommit.status).toBe(1);
    expect(cleanBeforeCommit.stdout).toContain("Waiting for merge");
    expect(cleanBeforeCommit.stdout).toContain(ruleId);
    expect(cleanBeforeCommit.stdout).toContain("not yet on main");
    expect(cleanBeforeCommit.stdout).not.toContain("refs/heads/main");

    const dbBeforeCommit = readRuleDbState(databasePath, ruleId);
    expect(dbBeforeCommit.libraryRows).toBe(1);
    expect(dbBeforeCommit.attachmentRows).toBe(1);

    // 5. Commit `.rerail/rules/` on `main`, then `--clean` removes the local fallback copy while keeping `rule_settings`.
    runGit(mainCheckout, ["add", ".rerail/rules"], env);
    runGit(mainCheckout, ["commit", "-q", "-m", "add migrated rule"], env);

    const cleanAfterCommit = runBuiltCli(mainCheckout, ["rules", "migrate", "--clean", "--repo", mainCheckout], env);
    expect(cleanAfterCommit.status, cleanAfterCommit.stderr).toBe(0);
    expect(cleanAfterCommit.stdout).toContain("Cleaned up 1 local library rule");
    expect(cleanAfterCommit.stdout).toContain(ruleId);
    expect(cleanAfterCommit.stdout).toContain("removed from local library");

    const dbAfterClean = readRuleDbState(databasePath, ruleId);
    expect(dbAfterClean.libraryRows).toBe(0);
    expect(dbAfterClean.attachmentRows).toBe(0);
    expect(dbAfterClean.repoSettings).toEqual([{ on: 1, mode: "log" }]);

    // 6. `rerail status` in main checkout no longer shows any migration warning.
    const statusAfterClean = runBuiltCli(mainCheckout, ["status"], env);
    expect(statusAfterClean.stdout).not.toContain("Custom rules on this computer");
    expect(statusAfterClean.stdout).not.toContain("rerail rules migrate");
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
