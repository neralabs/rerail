import { existsSync, realpathSync, writeFileSync } from "node:fs";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { eq } from "drizzle-orm";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  libraryRuleMigrationStatusLines,
  migrateLibraryRulesOnRefresh,
  runRuleMigrationCommand,
  runRulesMigrateCommand,
  type RuleMigrationIo,
} from "../../../src/cli/migration/rule-migration-cli.js";
import { usage } from "../../../src/cli/usage/usage.js";
import {
  addAttachment,
  createdRulesDirectory,
  getLibraryRule,
  LANGUAGE_REGISTRY,
  libraryRules,
  loadPersonalCatalog,
  loadRuleCatalog,
  migratePersonalRulesIfNeeded,
  openRerailDatabase,
  personalConfigPath,
  personalRulesDirectory,
  readCreatedRerailRule,
  recordCheckout,
  RERAIL_DATABASE_FILE,
  ruleAttachments,
  ruleSettings,
  setRuleSetting,
  setUpRepository,
  withoutAgentMarkers,
  storeLibraryRule,
  upsertLibraryRule,
  WORKTREE_RULES_FOLDER,
  type RerailDatabase,
} from "../../../src/engine/index.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { runProgram } from "../../support/processes/run-program.js";
import { codeRule, unsupportedCompilerReason } from "../../support/rule-configuration-builders.js";

/** Reading `.rerail` rules starts the runner child; allow generous time on loaded machines. */
const CHILD_TIMEOUT = 120_000;

const cleanupDirs: string[] = [];

afterEach(async () => {
  vi.restoreAllMocks();
  await Promise.all(cleanupDirs.splice(0).map(dir => removeFolder(dir)));
});

async function makeTempDir(prefix: string): Promise<string> {
  const dir = realpathSync(await mkdtemp(join(tmpdir(), prefix)));
  cleanupDirs.push(dir);
  return dir;
}

function git(cwd: string, ...args: string[]): string {
  return runProgram("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd }).trim();
}

async function initGitRepo(options: { branch?: string; remoteUrl?: string } = {}): Promise<string> {
  const dir = await makeTempDir("rerail-mig-cli-repo-");
  git(dir, "init", "--quiet", "-b", options.branch ?? "main");
  if (options.remoteUrl !== undefined) git(dir, "remote", "add", "origin", options.remoteUrl);
  await writeFile(join(dir, "README.md"), "# repo\n");
  git(dir, "add", ".");
  git(dir, "commit", "--quiet", "-m", "initial commit");
  return dir;
}

function makeRerailSource(id: string, mode: "steer" | "log" = "steer"): string {
  return [
    `.policy ${JSON.stringify(id)} revision 1`,
    '.description "Use logging, not print."',
    ".language python",
    `.mode ${mode}`,
    '.violation P(at: node) code "P1" "no print"',
    'P(c) :- kind(c, "call"), field(c, "function", f), text(f, "print").',
    "",
  ].join("\n");
}

function createMemoryIo(options: { interactive: boolean; answers?: readonly (string | undefined)[] }): {
  readonly io: RuleMigrationIo;
  readonly lines: string[];
  readonly warnings: string[];
  readonly prompts: string[];
  readonly askedCount: () => number;
} {
  const lines: string[] = [];
  const warnings: string[] = [];
  const prompts: string[] = [];
  const queue = [...(options.answers ?? [])];
  let asked = 0;

  const io: RuleMigrationIo = {
    interactive: options.interactive,
    say: text => {
      lines.push(text);
    },
    warn: text => {
      warnings.push(text);
      lines.push(text);
    },
    ...(options.interactive
      ? {
          ask: async prompt => {
            asked += 1;
            prompts.push(prompt);
            return queue.length > 0 ? queue.shift() : undefined;
          },
        }
      : {}),
  };

  return { io, lines, warnings, prompts, askedCount: () => asked };
}

function humanEnv(home: string): NodeJS.ProcessEnv {
  return { ...withoutAgentMarkers(process.env), RERAIL_HOME: home };
}

function openHomeDb(home: string): RerailDatabase {
  return openRerailDatabase(join(home, RERAIL_DATABASE_FILE));
}

function storeRerailLibraryRule(db: RerailDatabase, home: string, id: string, mode: "steer" | "log" = "steer"): void {
  const catalog = loadRuleCatalog(home);
  const stored = { id, source: makeRerailSource(id, mode), files: {} };
  const read = readCreatedRerailRule(createdRulesDirectory(db.$client.name), stored);
  if (!read.ok) throw new Error(`test .rerail rule failed to read: ${read.reason}`);
  storeLibraryRule(db, catalog, { kind: "rerail", rule: read.rule });
}

function storeJsonLibraryRule(
  db: RerailDatabase,
  home: string,
  id: string,
  options: { copiedFromRuleId?: string; mode?: "steer" | "log" | "block" } = {},
): void {
  const catalog = loadRuleCatalog(home);
  upsertLibraryRule(db, catalog, codeRule(id, { mode: options.mode ?? "steer" }), "code", {
    ...(options.copiedFromRuleId === undefined ? {} : { copiedFromRuleId: options.copiedFromRuleId }),
  });
}

describe("rerail rules move CLI", () => {
  it("moves .rerail and JSON rules with --repo, includes branch, skips copied-from-rerail rules, and is idempotent", async () => {
    const home = await makeTempDir("rerail-mig-cli-home-");
    const repo = await initGitRepo({ branch: "main" });
    const db = openHomeDb(home);
    try {
      const checkout = recordCheckout(db, repo, "person");
      setUpRepository(db, checkout.repositoryKey, { packs: [], rules: [], settings: [] });
      storeRerailLibraryRule(db, home, "local:no-print-rr", "steer");
      storeJsonLibraryRule(db, home, "local:no-print-json", { mode: "log" });
      storeJsonLibraryRule(db, home, "local:edited-builtin", { copiedFromRuleId: "builtin:no-console" });

      addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:no-print-rr" });
      addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:no-print-json" });
      addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:edited-builtin" });
    } finally {
      db.$client.close();
    }

    const env = humanEnv(home);
    const firstIo = createMemoryIo({ interactive: false });
    const firstCode = await runRuleMigrationCommand(["--repo", repo], usage, firstIo.io, env);
    const firstOutput = firstIo.lines.join("\n");

    expect(firstCode).toBe(0);
    expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "no-print-rr.rerail"))).toBe(true);
    expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "no-print-json.json"))).toBe(true);
    expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "edited-builtin.json"))).toBe(false);
    expect(firstOutput).toContain(`Wrote 2 custom rules to ${repo} (main):`);
    expect(firstOutput).toContain(".rerail/rules/no-print-rr.rerail");
    expect(firstOutput).toContain(".rerail/rules/no-print-json.json");
    expect(firstOutput).toContain("copied-from-rerail");
    expect(firstOutput).toContain("local:edited-builtin");
    expect(firstOutput).toContain("Commit and push");
    expect(firstOutput).toContain("To remove your personal copy once merged, run `rerail rules move --remove-local`.");
    expect(firstOutput).not.toContain("local fallback");
    expect(firstOutput).not.toContain("--clean");

    // Second run is idempotent: reports already in repo and writes no duplicates.
    const secondIo = createMemoryIo({ interactive: false });
    const secondCode = await runRuleMigrationCommand(["--repo", repo], usage, secondIo.io, env);
    const secondOutput = secondIo.lines.join("\n");

    expect(secondCode).toBe(0);
    expect(secondOutput).toContain("Already in .rerail/rules/");
    expect(secondOutput).toContain("local:no-print-rr");
    expect(secondOutput).toContain("local:no-print-json");
    expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "no-print-rr-2.rerail"))).toBe(false);
    expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "no-print-json-2.json"))).toBe(false);
  }, CHILD_TIMEOUT);

  it("prints the compiler's reason on stderr when moving a stored JSON code rule that uses an unsupported capability", async ({ skip }) => {
    const language = LANGUAGE_REGISTRY.find(entry => entry.status === "supported" && entry.capabilities.scope === "not-supported-yet")?.id;
    skip(language === undefined, "No fixture language lacks scope");
    const home = await makeTempDir("rerail-mig-cli-unsupported-home-");
    const repo = await initGitRepo({ branch: "main" });
    const rule = {
      format: "rerail.policy/v1" as const,
      id: "local:sem",
      revision: 1,
      mode: "steer" as const,
      title: "Flag unresolved names",
      scope: { include: ["**/*"], exclude: [] },
      clauses: [{
        id: "sem",
        forbid: { ast: { language, rule: { kind: "identifier", resolves: { unresolved: true } } } },
        violation: { anchor: "witness.span" as const, code: "SEM", message: "Resolve this name." },
      }],
    };
    const reason = unsupportedCompilerReason(rule);

    const db = openHomeDb(home);
    try {
      const checkout = recordCheckout(db, repo, "person");
      setUpRepository(db, checkout.repositoryKey, { packs: [], rules: [], settings: [] });
      upsertLibraryRule(db, loadRuleCatalog(home), rule, "code");
      addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:sem" });
    } finally {
      db.$client.close();
    }

    const stdout: string[] = [];
    const stderr: string[] = [];
    const io: RuleMigrationIo = {
      interactive: false,
      say: text => stdout.push(text),
      warn: text => stderr.push(text),
    };
    const exit = await runRuleMigrationCommand(["--repo", repo, "--rule", "local:sem", "--no-prompt"], usage, io, humanEnv(home));

    expect(exit).toBe(0);
    expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "sem.json"))).toBe(true);
    expect(stdout.join("\n")).toContain(".rerail/rules/sem.json (local:sem)");
    expect(stdout.join("\n")).not.toContain("does not run");
    expect(stderr).toEqual([`● local:sem is stored but does not run: ${reason}`]);
  });

  it("auto-retires already-merged local copies before moving remaining rules in single-repo mode", async () => {
    const home = await makeTempDir("rerail-mig-cli-retire-home-");
    const repo = await initGitRepo({ branch: "main" });
    let repositoryKey = "";
    const db = openHomeDb(home);
    try {
      const checkout = recordCheckout(db, repo, "person");
      repositoryKey = checkout.repositoryKey;
      setUpRepository(db, repositoryKey, { packs: [], rules: [], settings: [] });
      storeJsonLibraryRule(db, home, "local:already-merged");
      addAttachment(db, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:already-merged" });
      setRuleSetting(db, {
        owner: { kind: "repository", repositoryKey },
        folder: "",
        targetKind: "rule",
        targetId: "local:already-merged",
        on: true,
        mode: "log",
      });
    } finally {
      db.$client.close();
    }

    const env = humanEnv(home);
    expect(await runRuleMigrationCommand(["--repo", repo], usage, createMemoryIo({ interactive: false }).io, env)).toBe(0);
    git(repo, "add", WORKTREE_RULES_FOLDER);
    git(repo, "commit", "--quiet", "-m", "commit moved rule");

    // Add a second unmoved rule to verify both auto-retire and write happen cleanly in one run.
    const db2 = openHomeDb(home);
    try {
      storeJsonLibraryRule(db2, home, "local:new-rule");
      addAttachment(db2, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:new-rule" });
    } finally {
      db2.$client.close();
    }

    const moveIo = createMemoryIo({ interactive: false });
    const code = await runRuleMigrationCommand(["--repo", repo], usage, moveIo.io, env);
    const output = moveIo.lines.join("\n");

    expect(code).toBe(0);
    expect(output).toContain("Retired 1 merged local copy: local:already-merged");
    expect(output).toContain(`Wrote 1 custom rule to ${repo} (main):`);
    expect(output).toContain(".rerail/rules/new-rule.json");
    expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "new-rule.json"))).toBe(true);

    const check = openHomeDb(home);
    try {
      expect(getLibraryRule(check, "local:already-merged")).toBeUndefined();
      expect(check.select().from(ruleAttachments).where(eq(ruleAttachments.sourceId, "local:already-merged")).all()).toHaveLength(0);
      const settings = check.select().from(ruleSettings).where(eq(ruleSettings.targetId, "local:already-merged")).all();
      expect(settings).toHaveLength(1);
      expect(settings[0]?.mode).toBe("log");
    } finally {
      check.$client.close();
    }
  });

  it("supports repeating --rule to migrate a subset of rules", async () => {
    const home = await makeTempDir("rerail-mig-cli-home-");
    const repo = await initGitRepo();
    const db = openHomeDb(home);
    try {
      const checkout = recordCheckout(db, repo, "person");
      setUpRepository(db, checkout.repositoryKey, { packs: [], rules: [], settings: [] });
      storeJsonLibraryRule(db, home, "local:rule-a");
      storeJsonLibraryRule(db, home, "local:rule-b");
      storeJsonLibraryRule(db, home, "local:rule-c");
      for (const id of ["local:rule-a", "local:rule-b", "local:rule-c"]) {
        addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: id });
      }
    } finally {
      db.$client.close();
    }

    const env = humanEnv(home);
    const mem = createMemoryIo({ interactive: false });
    const code = await runRuleMigrationCommand(["--repo", repo, "--rule", "local:rule-a", "--rule", "local:rule-c"], usage, mem.io, env);

    expect(code).toBe(0);
    expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "rule-a.json"))).toBe(true);
    expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "rule-b.json"))).toBe(false);
    expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "rule-c.json"))).toBe(true);
  });

  it("refuses --remove-local for unmerged rules with default-branch guidance, succeeds after commit on main, and preserves rule_settings", async () => {
    const home = await makeTempDir("rerail-mig-cli-home-");
    const repo = await initGitRepo({ branch: "main" });
    let repositoryKey = "";
    const db = openHomeDb(home);
    try {
      const checkout = recordCheckout(db, repo, "person");
      repositoryKey = checkout.repositoryKey;
      setUpRepository(db, repositoryKey, { packs: [], rules: [], settings: [] });
      storeJsonLibraryRule(db, home, "local:rule-clean");
      addAttachment(db, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:rule-clean" });
      setRuleSetting(db, {
        owner: { kind: "repository", repositoryKey },
        folder: "",
        targetKind: "rule",
        targetId: "local:rule-clean",
        on: true,
        mode: "log",
      });
    } finally {
      db.$client.close();
    }

    const env = humanEnv(home);
    const migrateIo = createMemoryIo({ interactive: false });
    expect(await runRuleMigrationCommand(["--repo", repo], usage, migrateIo.io, env)).toBe(0);

    // Before committing to main, --remove-local refuses with default-branch + --force guidance.
    const refusedIo = createMemoryIo({ interactive: false });
    const refusedCode = await runRuleMigrationCommand(["--repo", repo, "--remove-local"], usage, refusedIo.io, env);
    const refusedText = refusedIo.lines.join("\n");

    expect(refusedCode).toBe(1);
    expect(refusedText).toContain("Waiting for merge");
    expect(refusedText).toContain("not yet on main");
    expect(refusedText).not.toContain("refs/heads/main");
    expect(refusedText).toContain("--force");

    // Library row & attachment are still present.
    const checkBefore = openHomeDb(home);
    try {
      expect(getLibraryRule(checkBefore, "local:rule-clean")).toBeDefined();
    } finally {
      checkBefore.$client.close();
    }

    // Commit to main and run --remove-local again.
    git(repo, "add", WORKTREE_RULES_FOLDER);
    git(repo, "commit", "--quiet", "-m", "add moved rule");

    const removedIo = createMemoryIo({ interactive: false });
    const removedCode = await runRuleMigrationCommand(["--repo", repo, "--remove-local"], usage, removedIo.io, env);
    const removedText = removedIo.lines.join("\n");

    expect(removedCode).toBe(0);
    expect(removedText).toContain("Removed 1 local copy");
    expect(removedText).toContain("local:rule-clean");

    // Library row & attachment are gone, while rule_settings is preserved.
    const checkAfter = openHomeDb(home);
    try {
      expect(checkAfter.select().from(libraryRules).where(eq(libraryRules.ruleId, "local:rule-clean")).all()).toHaveLength(0);
      expect(checkAfter.select().from(ruleAttachments).where(eq(ruleAttachments.sourceId, "local:rule-clean")).all()).toHaveLength(0);
      const settings = checkAfter.select().from(ruleSettings).where(eq(ruleSettings.targetId, "local:rule-clean")).all();
      expect(settings).toHaveLength(1);
      expect(settings[0]?.mode).toBe("log");
    } finally {
      checkAfter.$client.close();
    }
  });

  it("removes unmerged local copies when --remove-local --force is passed and preserves rule_settings", async () => {
    const home = await makeTempDir("rerail-mig-cli-home-");
    const repo = await initGitRepo({ branch: "main" });
    let repositoryKey = "";
    const db = openHomeDb(home);
    try {
      const checkout = recordCheckout(db, repo, "person");
      repositoryKey = checkout.repositoryKey;
      setUpRepository(db, repositoryKey, { packs: [], rules: [], settings: [] });
      storeJsonLibraryRule(db, home, "local:rule-force");
      addAttachment(db, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:rule-force" });
    } finally {
      db.$client.close();
    }

    const env = humanEnv(home);
    expect(await runRuleMigrationCommand(["--repo", repo], usage, createMemoryIo({ interactive: false }).io, env)).toBe(0);

    // Turn off the rule in repository settings after moving, and verify --remove-local --force preserves the setting.
    const updateDb = openHomeDb(home);
    try {
      setRuleSetting(updateDb, {
        owner: { kind: "repository", repositoryKey },
        folder: "",
        targetKind: "rule",
        targetId: "local:rule-force",
        on: false,
        mode: "steer",
      });
    } finally {
      updateDb.$client.close();
    }

    // Without committing to main, --remove-local --force succeeds.
    const forceIo = createMemoryIo({ interactive: false });
    const code = await runRuleMigrationCommand(["--repo", repo, "--remove-local", "--force"], usage, forceIo.io, env);

    expect(code).toBe(0);
    expect(forceIo.lines.join("\n")).toContain("Removed 1 local copy");

    const check = openHomeDb(home);
    try {
      expect(check.select().from(libraryRules).where(eq(libraryRules.ruleId, "local:rule-force")).all()).toHaveLength(0);
      const settings = check.select().from(ruleSettings).where(eq(ruleSettings.targetId, "local:rule-force")).all();
      expect(settings).toHaveLength(1);
      expect(settings[0]?.on).toBe(false);
    } finally {
      check.$client.close();
    }
  });

  it("refuses --remove-local and --remove-local --force inside a coding agent session and leaves library_rules untouched", async () => {
    const home = await makeTempDir("rerail-mig-cli-home-");
    const repo = await initGitRepo({ branch: "main" });
    const db = openHomeDb(home);
    try {
      const checkout = recordCheckout(db, repo, "person");
      setUpRepository(db, checkout.repositoryKey, { packs: [], rules: [], settings: [] });
      storeJsonLibraryRule(db, home, "local:agent-clean");
      addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:agent-clean" });
    } finally {
      db.$client.close();
    }

    const env = humanEnv(home);
    expect(await runRuleMigrationCommand(["--repo", repo], usage, createMemoryIo({ interactive: false }).io, env)).toBe(0);
    git(repo, "add", WORKTREE_RULES_FOLDER);
    git(repo, "commit", "--quiet", "-m", "add moved rule");

    const agentEnv = { ...env, CLAUDECODE: "1" };
    await expect(
      runRuleMigrationCommand(["--repo", repo, "--remove-local"], usage, createMemoryIo({ interactive: false }).io, agentEnv),
    ).rejects.toThrow("only a person removes a moved rule's local copy");
    await expect(
      runRuleMigrationCommand(["--repo", repo, "--remove-local", "--force"], usage, createMemoryIo({ interactive: false }).io, agentEnv),
    ).rejects.toThrow("rules move --remove-local");

    const check = openHomeDb(home);
    try {
      expect(getLibraryRule(check, "local:agent-clean")).toBeDefined();
      expect(check.select().from(ruleAttachments).where(eq(ruleAttachments.sourceId, "local:agent-clean")).all()).toHaveLength(1);
    } finally {
      check.$client.close();
    }
  });

  it("shows dirty and in-progress git state in interactive prompts and defaults Enter to skip unless 1 is entered", async () => {
    const home = await makeTempDir("rerail-mig-cli-home-");
    const dirtyRepo = await initGitRepo({ remoteUrl: "https://github.com/acme/alpha-dirty.git" });
    const rebaseRepo = await initGitRepo({ remoteUrl: "https://github.com/acme/beta-rebase.git" });

    // Make alpha-dirty have uncommitted changes.
    await writeFile(join(dirtyRepo, "README.md"), "# modified\n");
    // Simulate an in-progress rebase in beta-rebase.
    await mkdir(join(rebaseRepo, ".git", "rebase-merge"), { recursive: true });

    const db = openHomeDb(home);
    try {
      for (const [repoPath, ruleId] of [
        [dirtyRepo, "local:dirty-rule"],
        [rebaseRepo, "local:rebase-rule"],
      ] as const) {
        const checkout = recordCheckout(db, repoPath, "person");
        setUpRepository(db, checkout.repositoryKey, { packs: [], rules: [], settings: [] });
        storeJsonLibraryRule(db, home, ruleId);
        addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: ruleId });
      }
    } finally {
      db.$client.close();
    }

    const env = humanEnv(home);

    // Pressing Enter on both dirty and rebasing repos skips both instead of writing.
    const enterIo = createMemoryIo({ interactive: true, answers: ["", ""] });
    expect(await runRuleMigrationCommand(["--all"], usage, enterIo.io, env)).toBe(0);
    const enterOutput = enterIo.lines.join("\n");
    expect(enterOutput).toContain("uncommitted changes");
    expect(enterOutput).toContain("rebase in progress");
    expect(enterOutput).not.toContain("[default]");
    expect(enterIo.prompts).toEqual(["Choose [1/2/3] (Enter to skip): ", "Choose [1/2/3] (Enter to skip): "]);
    expect(existsSync(join(dirtyRepo, WORKTREE_RULES_FOLDER, "dirty-rule.json"))).toBe(false);
    expect(existsSync(join(rebaseRepo, WORKTREE_RULES_FOLDER, "rebase-rule.json"))).toBe(false);

    // Explicitly entering "1" still writes into the dirty checkout when the user confirms.
    const explicitIo = createMemoryIo({ interactive: true, answers: ["1", ""] });
    expect(await runRuleMigrationCommand(["--all"], usage, explicitIo.io, env)).toBe(0);
    expect(existsSync(join(dirtyRepo, WORKTREE_RULES_FOLDER, "dirty-rule.json"))).toBe(true);
    expect(existsSync(join(rebaseRepo, WORKTREE_RULES_FOLDER, "rebase-rule.json"))).toBe(false);
  });

  it("reports per-repo migration errors and continues migrating remaining repositories in interactive --all mode", async () => {
    const home = await makeTempDir("rerail-mig-cli-home-");
    const brokenRepo = await initGitRepo({ remoteUrl: "https://github.com/acme/alpha-broken.git" });
    const healthyRepo = await initGitRepo({ remoteUrl: "https://github.com/acme/beta-healthy.git" });

    // Place a regular file at `.rerail` in alpha-broken so assertSafeWorktreeRulesPath throws,
    // and commit it so the checkout stays clean.
    await writeFile(join(brokenRepo, ".rerail"), "not a directory\n");
    git(brokenRepo, "add", ".rerail");
    git(brokenRepo, "commit", "--quiet", "-m", "add .rerail file");

    const db = openHomeDb(home);
    try {
      for (const [repoPath, ruleId] of [
        [brokenRepo, "local:broken-rule"],
        [healthyRepo, "local:healthy-rule"],
      ] as const) {
        const checkout = recordCheckout(db, repoPath, "person");
        setUpRepository(db, checkout.repositoryKey, { packs: [], rules: [], settings: [] });
        storeJsonLibraryRule(db, home, ruleId);
        addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: ruleId });
      }
    } finally {
      db.$client.close();
    }

    const env = humanEnv(home);
    const mem = createMemoryIo({ interactive: true, answers: ["1", "1"] });
    const code = await runRuleMigrationCommand(["--all"], usage, mem.io, env);
    const text = mem.lines.join("\n");

    expect(code).toBe(1);
    expect(text).toContain("Could not move rules for");
    expect(text).toContain("is not a directory");
    expect(existsSync(join(healthyRepo, WORKTREE_RULES_FOLDER, "healthy-rule.json"))).toBe(true);
  });

  it("prompts interactively with --all: accepts default (Enter), custom checkout path (2), skip (3), and handles EOF cleanly", async () => {
    const home = await makeTempDir("rerail-mig-cli-home-");
    const repo1 = await initGitRepo({ remoteUrl: "https://github.com/acme/alpha.git" });
    const repo2 = await initGitRepo({ remoteUrl: "https://github.com/acme/beta.git" });
    const repo2Worktree = join(await makeTempDir("rerail-mig-cli-wt-"), "beta-wt");
    git(repo2, "worktree", "add", "--quiet", "-b", "migrate-rules", repo2Worktree);
    const repo3 = await initGitRepo({ remoteUrl: "https://github.com/acme/gamma.git" });
    const repo4 = await initGitRepo({ remoteUrl: "https://github.com/acme/delta.git" });

    const db = openHomeDb(home);
    try {
      for (const [repoPath, ruleId] of [
        [repo1, "local:alpha-rule"],
        [repo2, "local:beta-rule"],
        [repo3, "local:gamma-rule"],
        [repo4, "local:delta-rule"],
      ] as const) {
        const checkout = recordCheckout(db, repoPath, "person");
        setUpRepository(db, checkout.repositoryKey, { packs: [], rules: [], settings: [] });
        storeJsonLibraryRule(db, home, ruleId);
        addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: ruleId });
      }
    } finally {
      db.$client.close();
    }

    const env = humanEnv(home);
    // Plans are sorted by repositoryKey (remote:github.com/acme/alpha, beta, delta, gamma):
    // alpha -> "" (Enter = option 1, default main checkout)
    // beta  -> "2", invalid path (repo1 belongs to alpha!), then valid repo2Worktree
    // delta -> "3" (skip)
    // gamma -> undefined (EOF)
    const mem = createMemoryIo({
      interactive: true,
      answers: ["", "2", repo1, repo2Worktree, "3", undefined],
    });

    const code = await runRuleMigrationCommand(["--all"], usage, mem.io, env);
    const text = mem.lines.join("\n");

    expect(code).toBe(0);
    expect(existsSync(join(repo1, WORKTREE_RULES_FOLDER, "alpha-rule.json"))).toBe(true);
    expect(existsSync(join(repo2, WORKTREE_RULES_FOLDER, "beta-rule.json"))).toBe(false);
    expect(existsSync(join(repo2Worktree, WORKTREE_RULES_FOLDER, "beta-rule.json"))).toBe(true);
    expect(existsSync(join(repo4, WORKTREE_RULES_FOLDER, "delta-rule.json"))).toBe(false);
    expect(existsSync(join(repo3, WORKTREE_RULES_FOLDER, "gamma-rule.json"))).toBe(false);
    expect(text).toContain("is not a checkout of");
    expect(text).toContain("Skipped");
    expect(text).toContain("Move paused");

    // Verify valid JSON content written to the custom worktree.
    const writtenJson = JSON.parse(await readFile(join(repo2Worktree, WORKTREE_RULES_FOLDER, "beta-rule.json"), "utf8")) as { id: string };
    expect(writtenJson.id).toBe("local:beta-rule");
  });

  it("prints a non-interactive summary and never prompts when --no-prompt or agent session is active", async () => {
    const home = await makeTempDir("rerail-mig-cli-home-");
    const repo = await initGitRepo({ remoteUrl: "https://github.com/acme/service.git" });
    const db = openHomeDb(home);
    try {
      const checkout = recordCheckout(db, repo, "person");
      setUpRepository(db, checkout.repositoryKey, { packs: [], rules: [], settings: [] });
      storeJsonLibraryRule(db, home, "local:svc-rule");
      addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:svc-rule" });
    } finally {
      db.$client.close();
    }

    // Even with interactive IO, --no-prompt disables prompting.
    const noPromptIo = createMemoryIo({ interactive: true, answers: ["1"] });
    const code1 = await runRuleMigrationCommand(["--all", "--no-prompt"], usage, noPromptIo.io, humanEnv(home));
    expect(code1).toBe(0);
    expect(noPromptIo.askedCount()).toBe(0);
    expect(noPromptIo.lines.join("\n")).toContain("rerail rules move --repo");
    expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "svc-rule.json"))).toBe(false);

    // Inside an agent session (CLAUDECODE=1), prompting is disabled too.
    const agentIo = createMemoryIo({ interactive: true, answers: ["1"] });
    const code2 = await runRuleMigrationCommand(["--all"], usage, agentIo.io, { ...humanEnv(home), CLAUDECODE: "1" });
    expect(code2).toBe(0);
    expect(agentIo.askedCount()).toBe(0);
    expect(agentIo.lines.join("\n")).toContain("rerail rules move --repo");
  });

  it("rejects invalid flag combinations", async () => {
    const env = humanEnv(await makeTempDir("rerail-mig-cli-home-"));
    await expect(runRuleMigrationCommand(["--force"], usage, createMemoryIo({ interactive: false }).io, env)).rejects.toThrow("--force can only be used with --remove-local");
    await expect(runRuleMigrationCommand(["--repo", "/tmp", "--all"], usage, createMemoryIo({ interactive: false }).io, env)).rejects.toThrow("--repo or --all");
    await expect(runRuleMigrationCommand(["--clean"], usage, createMemoryIo({ interactive: false }).io, env)).rejects.toThrow("Unknown rules move option");
    await expect(runRuleMigrationCommand(["--bogus"], usage, createMemoryIo({ interactive: false }).io, env)).rejects.toThrow("Unknown rules move option");
  });

  it("targets the current git repo automatically when cwd has movable library rules, and falls back to multi-repo summary outside a repo", async () => {
    const home = await makeTempDir("rerail-mig-cli-home-");
    const repo = await initGitRepo({ remoteUrl: "https://github.com/acme/cwd-repo.git" });
    const outsideDir = await makeTempDir("rerail-mig-cli-outside-");
    const db = openHomeDb(home);
    try {
      const checkout = recordCheckout(db, repo, "person");
      setUpRepository(db, checkout.repositoryKey, { packs: [], rules: [], settings: [] });
      storeJsonLibraryRule(db, home, "local:cwd-rule");
      addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:cwd-rule" });
    } finally {
      db.$client.close();
    }

    const env = humanEnv(home);

    // Outside any repo (non-TTY): falls back to multi-repo summary without writing.
    vi.spyOn(process, "cwd").mockReturnValue(outsideDir);
    const outsideIo = createMemoryIo({ interactive: false });
    expect(await runRuleMigrationCommand([], usage, outsideIo.io, env)).toBe(0);
    expect(outsideIo.lines.join("\n")).toContain("cwd-repo");
    expect(outsideIo.lines.join("\n")).toContain("rerail rules move --repo");
    expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "cwd-rule.json"))).toBe(false);

    // Inside the repo: moves it directly without needing --repo.
    vi.spyOn(process, "cwd").mockReturnValue(repo);
    const insideIo = createMemoryIo({ interactive: false });
    expect(await runRuleMigrationCommand([], usage, insideIo.io, env)).toBe(0);
    expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "cwd-rule.json"))).toBe(true);
    expect(insideIo.lines.join("\n")).toContain(".rerail/rules/cwd-rule.json");
  });
});

describe("migrateLibraryRulesOnRefresh", () => {
  it("never prompts even on a TTY, writes no repo files, and prints one concise notice", async () => {
    const home = await makeTempDir("rerail-mig-refresh-home-");
    const repo = await initGitRepo({ remoteUrl: "https://github.com/acme/payments.git" });
    const db = openHomeDb(home);
    try {
      const checkout = recordCheckout(db, repo, "person");
      setUpRepository(db, checkout.repositoryKey, { packs: [], rules: [], settings: [] });
      storeJsonLibraryRule(db, home, "local:pay-rule");
      addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:pay-rule" });
    } finally {
      db.$client.close();
    }

    // 1. Interactive TTY IO: still never prompts and never writes files during refresh.
    const tty = createMemoryIo({ interactive: true, answers: ["1"] });
    await migrateLibraryRulesOnRefresh(home, { io: tty.io, env: {} });
    expect(tty.askedCount()).toBe(0);
    expect(tty.lines).toHaveLength(1);
    expect(tty.lines[0]).toBe(
      "Note: 1 custom rule across 1 repository (payments) is still kept on this computer instead of .rerail/rules/. Run `rerail rules move` to move them into your repository.",
    );
    expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "pay-rule.json"))).toBe(false);

    // 2. Non-TTY IO produces the same single notice line.
    const nonTty = createMemoryIo({ interactive: false });
    await migrateLibraryRulesOnRefresh(home, { io: nonTty.io, env: {} });
    expect(nonTty.askedCount()).toBe(0);
    expect(nonTty.lines).toEqual(tty.lines);

    // 3. Agent session produces the same single notice line.
    const agent = createMemoryIo({ interactive: true, answers: ["1"] });
    await migrateLibraryRulesOnRefresh(home, { io: agent.io, env: { CLAUDECODE: "1" } });
    expect(agent.askedCount()).toBe(0);
    expect(agent.lines).toEqual(tty.lines);
  });

  it("auto-retires already-merged local copies on refresh and stays silent when none remain pending", async () => {
    const home = await makeTempDir("rerail-mig-refresh-retire-home-");
    const repo = await initGitRepo({ branch: "main", remoteUrl: "https://github.com/acme/billing.git" });
    const db = openHomeDb(home);
    try {
      const checkout = recordCheckout(db, repo, "person");
      setUpRepository(db, checkout.repositoryKey, { packs: [], rules: [], settings: [] });
      storeJsonLibraryRule(db, home, "local:bill-rule");
      addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:bill-rule" });
    } finally {
      db.$client.close();
    }

    // Move and commit the rule to main so it is eligible for auto-retirement.
    expect(await runRuleMigrationCommand(["--repo", repo], usage, createMemoryIo({ interactive: false }).io, humanEnv(home))).toBe(0);
    git(repo, "add", WORKTREE_RULES_FOLDER);
    git(repo, "commit", "--quiet", "-m", "commit moved rule");

    // Refresh auto-retires the merged local copy and prints nothing.
    const refreshIo = createMemoryIo({ interactive: true, answers: ["1"] });
    await migrateLibraryRulesOnRefresh(home, { io: refreshIo.io, env: {} });
    expect(refreshIo.askedCount()).toBe(0);
    expect(refreshIo.lines).toEqual([]);

    const check = openHomeDb(home);
    try {
      expect(getLibraryRule(check, "local:bill-rule")).toBeUndefined();
      expect(check.select().from(ruleAttachments).where(eq(ruleAttachments.sourceId, "local:bill-rule")).all()).toHaveLength(0);
    } finally {
      check.$client.close();
    }
  });

  it("auto-retires merged copies while still printing the notice for remaining unmoved rules", async () => {
    const home = await makeTempDir("rerail-mig-refresh-mixed-home-");
    const repo = await initGitRepo({ branch: "main", remoteUrl: "https://github.com/acme/ledger.git" });
    let repositoryKey = "";
    const db = openHomeDb(home);
    try {
      const checkout = recordCheckout(db, repo, "person");
      repositoryKey = checkout.repositoryKey;
      setUpRepository(db, repositoryKey, { packs: [], rules: [], settings: [] });
      storeJsonLibraryRule(db, home, "local:merged-rule");
      addAttachment(db, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:merged-rule" });
    } finally {
      db.$client.close();
    }

    expect(await runRuleMigrationCommand(["--repo", repo], usage, createMemoryIo({ interactive: false }).io, humanEnv(home))).toBe(0);
    git(repo, "add", WORKTREE_RULES_FOLDER);
    git(repo, "commit", "--quiet", "-m", "commit merged rule");

    const db2 = openHomeDb(home);
    try {
      storeJsonLibraryRule(db2, home, "local:pending-rule");
      addAttachment(db2, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:pending-rule" });
    } finally {
      db2.$client.close();
    }

    const refreshIo = createMemoryIo({ interactive: true });
    await migrateLibraryRulesOnRefresh(home, { io: refreshIo.io, env: {} });
    expect(refreshIo.askedCount()).toBe(0);
    expect(refreshIo.lines).toEqual([
      "Note: 1 custom rule across 1 repository (ledger) is still kept on this computer instead of .rerail/rules/. Run `rerail rules move` to move them into your repository.",
    ]);

    const check = openHomeDb(home);
    try {
      expect(getLibraryRule(check, "local:merged-rule")).toBeUndefined();
      expect(getLibraryRule(check, "local:pending-rule")).toBeDefined();
    } finally {
      check.$client.close();
    }
  });

  it("returns silently when no database exists and warns concisely without throwing when the database is unreadable", async () => {
    const missingHome = await makeTempDir("rerail-mig-empty-home-");
    const missingIo = createMemoryIo({ interactive: true });
    await expect(migrateLibraryRulesOnRefresh(missingHome, { io: missingIo.io, env: {} })).resolves.toBeUndefined();
    expect(missingIo.lines).toEqual([]);

    const brokenHome = await makeTempDir("rerail-mig-broken-home-");
    writeFileSync(join(brokenHome, RERAIL_DATABASE_FILE), "not a sqlite file");
    const brokenIo = createMemoryIo({ interactive: true });
    await expect(migrateLibraryRulesOnRefresh(brokenHome, { io: brokenIo.io, env: {} })).resolves.toBeUndefined();
    expect(brokenIo.lines).toEqual([
      "Note: could not check custom rules kept on this computer; run `rerail rules move` to move any into .rerail/rules/.",
    ]);
  });
});

describe("libraryRuleMigrationStatusLines", () => {
  it("reports unmoved rules, dual-present local copies, and 0 lines for clean repos", async () => {
    const home = await makeTempDir("rerail-mig-status-home-");
    const repo = await initGitRepo({ remoteUrl: "https://github.com/acme/orders.git" });
    const db = openHomeDb(home);
    const catalog = loadRuleCatalog(home);
    try {
      const checkout = recordCheckout(db, repo, "person");
      setUpRepository(db, checkout.repositoryKey, { packs: [], rules: [], settings: [] });

      // 1. Clean repo -> 0 lines.
      expect(libraryRuleMigrationStatusLines(db, catalog, checkout.checkoutPath, checkout.repositoryKey)).toEqual([]);

      // Only copied-from-rerail rule -> still 0 lines (not movable).
      storeJsonLibraryRule(db, home, "local:copied-only", { copiedFromRuleId: "builtin:no-var" });
      addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:copied-only" });
      expect(libraryRuleMigrationStatusLines(db, catalog, checkout.checkoutPath, checkout.repositoryKey)).toEqual([]);

      // Turned-off library rule -> still 0 lines (`move` would skip it).
      storeJsonLibraryRule(db, home, "local:turned-off-only");
      addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:turned-off-only" });
      setRuleSetting(db, {
        owner: { kind: "repository", repositoryKey: checkout.repositoryKey },
        folder: "",
        targetKind: "rule",
        targetId: "local:turned-off-only",
        on: false,
        mode: null,
      });
      expect(libraryRuleMigrationStatusLines(db, catalog, checkout.checkoutPath, checkout.repositoryKey)).toEqual([]);

      // 2. Add movable library rule not yet in .rerail/rules/ -> unmoved status line.
      storeJsonLibraryRule(db, home, "local:orders-rule");
      addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:orders-rule" });
      const unmoved = libraryRuleMigrationStatusLines(db, catalog, checkout.checkoutPath, checkout.repositoryKey);
      expect(unmoved).toHaveLength(1);
      expect(unmoved[0]).toContain("Custom rules on this computer:");
      expect(unmoved[0]).toContain("1 rule");
      expect(unmoved[0]).toContain("not yet in .rerail/rules/");
      expect(unmoved[0]).toContain("rerail rules move");

      // 3. Move rule into .rerail/rules/ while local copy remains -> dual-present status line.
      await mkdir(join(repo, WORKTREE_RULES_FOLDER), { recursive: true });
      await writeFile(
        join(repo, WORKTREE_RULES_FOLDER, "orders-rule.json"),
        `${JSON.stringify(codeRule("local:orders-rule", { mode: "steer" }), null, 2)}\n`,
      );
      const dual = libraryRuleMigrationStatusLines(db, catalog, checkout.checkoutPath, checkout.repositoryKey);
      expect(dual).toHaveLength(1);
      expect(dual[0]).toContain("Custom rules on this computer:");
      expect(dual[0]).toContain("1 moved rule still has a local copy");
      expect(dual[0]).toContain("rerail rules move --remove-local once merged");
      expect(dual[0]).not.toContain("fallback");
    } finally {
      db.$client.close();
    }

    // Closed DB never throws.
    expect(libraryRuleMigrationStatusLines(db, catalog, repo, "remote:github.com/acme/orders")).toEqual([]);
  });

  it("retires the legacy move nag once migrated, and reports shadowed personal rules and invalid personal config", async () => {
    const prior = process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES;
    process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES = "1";
    try {
      const home = await makeTempDir("rerail-mig-status-personal-");
      const repo = await initGitRepo({ remoteUrl: "https://github.com/acme/orders.git" });
      let repositoryKey = "";
      const db = openHomeDb(home);
      try {
        const checkout = recordCheckout(db, repo, "person");
        repositoryKey = checkout.repositoryKey;
        setUpRepository(db, repositoryKey, { packs: [], rules: [], settings: [] });
        storeJsonLibraryRule(db, home, "local:orders-personal");
        addAttachment(db, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:orders-personal" });
      } finally {
        db.$client.close();
      }

      await migratePersonalRulesIfNeeded(home);

      const dbAfter = openHomeDb(home);
      const catalog = loadRuleCatalog(home);
      try {
        // Migrated personal rule produces NO legacy "not yet in .rerail/rules/" move nag.
        expect(libraryRuleMigrationStatusLines(dbAfter, catalog, repo, repositoryKey)).toEqual([]);

        // Adding a team rule with the same id surfaces the shadowed personal rule status line.
        await mkdir(join(repo, WORKTREE_RULES_FOLDER), { recursive: true });
        await writeFile(
          join(repo, WORKTREE_RULES_FOLDER, "orders-personal.json"),
          `${JSON.stringify(codeRule("local:orders-personal", { mode: "steer" }), null, 2)}\n`,
        );
        const shadowed = libraryRuleMigrationStatusLines(dbAfter, catalog, repo, repositoryKey);
        expect(shadowed).toEqual([
          "Shadowed personal rules: local:orders-personal (.rerail/rules/ takes precedence)",
        ]);

        // Malformed config.json is surfaced cleanly in status lines.
        await writeFile(personalConfigPath(home), "{ broken");
        const broken = libraryRuleMigrationStatusLines(dbAfter, catalog, repo, repositoryKey);
        expect(broken.some(line => line.includes("Personal config") && line.includes("not valid JSON"))).toBe(true);
      } finally {
        dbAfter.$client.close();
      }
    } finally {
      if (prior === undefined) delete process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES;
      else process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES = prior;
    }
  });
});

describe("rerail rules migrate CLI", () => {
  it("refuses personal migration outside a repo when RERAIL_EXPERIMENTAL_PERSONAL_RULES is unset, while still validating .rerail/rules/ inside a repo", async () => {
    const home = await makeTempDir("rerail-rules-migrate-off-home-");
    const repo = await initGitRepo({ branch: "main", remoteUrl: "https://github.com/acme/migrate-off.git" });
    const outsideDir = await makeTempDir("rerail-rules-migrate-off-outside-");
    const env = humanEnv(home);
    vi.spyOn(process, "cwd").mockReturnValue(outsideDir);

    const outsideIo = createMemoryIo({ interactive: false });
    expect(await runRulesMigrateCommand([], usage, outsideIo.io, env)).toBe(1);
    expect(outsideIo.warnings.join("\n")).toContain("RERAIL_EXPERIMENTAL_PERSONAL_RULES=1");
    expect(outsideIo.warnings.join("\n")).toContain(".rerail/rules/");

    const repoIo = createMemoryIo({ interactive: false });
    expect(await runRulesMigrateCommand(["--repo", repo], usage, repoIo.io, env)).toBe(0);
    expect(repoIo.lines.join("\n")).toContain("This repository's .rerail/rules/ loaded cleanly");
  });

  it("migrates SQLite library_rules to ~/.rerail/rules/ outside a repo, is idempotent, and reports repo status with --repo", async () => {
    const prior = process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES;
    process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES = "1";
    try {
      const home = await makeTempDir("rerail-rules-migrate-home-");
      const repo = await initGitRepo({ branch: "main", remoteUrl: "https://github.com/acme/migrate-demo.git" });
      const outsideDir = await makeTempDir("rerail-rules-migrate-outside-");
      let repositoryKey = "";
      const db = openHomeDb(home);
      try {
        const checkout = recordCheckout(db, repo, "person");
        repositoryKey = checkout.repositoryKey;
        setUpRepository(db, repositoryKey, { packs: [], rules: [], settings: [] });
        storeJsonLibraryRule(db, home, "local:personal-one");
        addAttachment(db, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "local:personal-one" });
      } finally {
        db.$client.close();
      }

      const env = { ...humanEnv(home), RERAIL_EXPERIMENTAL_PERSONAL_RULES: "1" };
      vi.spyOn(process, "cwd").mockReturnValue(outsideDir);

      const first = createMemoryIo({ interactive: false });
      expect(await runRulesMigrateCommand([], usage, first.io, env)).toBe(0);
      expect(first.lines.join("\n")).toContain("Migrated 1 personal rule");
      expect(existsSync(join(personalRulesDirectory(home), "personal-one.json"))).toBe(true);
      expect(loadPersonalCatalog(home).rules.has("local:personal-one")).toBe(true);

      // Second run outside a repo is idempotent and mentions running inside a checkout.
      const second = createMemoryIo({ interactive: false });
      expect(await runRulesMigrateCommand([], usage, second.io, env)).toBe(0);
      expect(second.lines.join("\n")).toContain("Personal rules are already up to date.");
      expect(second.lines.join("\n")).toContain(".rerail/rules/");

      // With --repo, reports both personal rules and repo .rerail/rules/ validated cleanly.
      const withRepo = createMemoryIo({ interactive: false });
      expect(await runRulesMigrateCommand(["--repo", repo], usage, withRepo.io, env)).toBe(0);
      expect(withRepo.lines.join("\n")).toContain("Personal rules are already up to date.");
      expect(withRepo.lines.join("\n")).toContain("This repository's .rerail/rules/ loaded cleanly");

      // Non-git folder with --repo is rejected (F7).
      await expect(runRulesMigrateCommand(["--repo", outsideDir], usage, createMemoryIo({ interactive: false }).io, env))
        .rejects.toThrow(/Not a Git repository/i);

      // Invalid file in .rerail/rules/ fails validation and exits 1 (F7).
      await mkdir(join(repo, WORKTREE_RULES_FOLDER), { recursive: true });
      await writeFile(join(repo, WORKTREE_RULES_FOLDER, "broken.json"), "{ invalid json");
      const invalidRepoIo = createMemoryIo({ interactive: false });
      expect(await runRulesMigrateCommand(["--repo", repo], usage, invalidRepoIo.io, env)).toBe(1);
      expect(invalidRepoIo.warnings.join("\n")).toContain("broken.json");
      await rm(join(repo, WORKTREE_RULES_FOLDER, "broken.json"));

      // Explicit `rerail rules move` promotes the migrated personal rule into .rerail/rules/ and `--remove-local`
      // removes the personal file while keeping archived SQLite rows intact.
      const moveIo = createMemoryIo({ interactive: false });
      expect(await runRuleMigrationCommand(["--repo", repo], usage, moveIo.io, env)).toBe(0);
      expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "personal-one.json"))).toBe(true);
      git(repo, "add", WORKTREE_RULES_FOLDER);
      git(repo, "commit", "--quiet", "-m", "promote personal rule");

      const cleanIo = createMemoryIo({ interactive: false });
      expect(await runRuleMigrationCommand(["--repo", repo, "--remove-local"], usage, cleanIo.io, env)).toBe(0);
      expect(existsSync(join(personalRulesDirectory(home), "personal-one.json"))).toBe(false);
      const checkDb = openHomeDb(home);
      try {
        // Legacy SQLite row stays archived in place after migration.
        expect(checkDb.select().from(libraryRules).where(eq(libraryRules.ruleId, "local:personal-one")).all()).toHaveLength(1);
      } finally {
        checkDb.$client.close();
      }
    } finally {
      if (prior === undefined) delete process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES;
      else process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES = prior;
    }
  });

  it("prints migration failure to stderr and exits 1 when personal migration fails (B3)", async () => {
    const home = await makeTempDir("rerail-rules-migrate-fail-home-");
    const outsideDir = await makeTempDir("rerail-rules-migrate-fail-outside-");
    const db = openHomeDb(home);
    try {
      storeJsonLibraryRule(db, home, "local:cannot-migrate");
    } finally {
      db.$client.close();
    }
    await writeFile(personalConfigPath(home), "{ broken json");

    vi.spyOn(process, "cwd").mockReturnValue(outsideDir);
    const io = createMemoryIo({ interactive: false });
    expect(await runRulesMigrateCommand([], usage, io.io, { ...humanEnv(home), RERAIL_EXPERIMENTAL_PERSONAL_RULES: "1" })).toBe(1);
    expect(io.warnings.join("\n")).toContain("Personal rules migration failed:");
    expect(io.lines.join("\n")).not.toContain("already up to date");
  });
});
