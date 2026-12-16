import { describe, expect, it, vi } from "vitest";
import type { RerailDatabase } from "../../../src/engine/storage/database.js";
import type { RuleCatalog, EffectiveRule, RuleSetting } from "../../../src/engine/catalog/repository-model.js";
import { codeRuleSchema } from "../../../src/engine/code-rule/code-rule-schema.js";
import {
  addAttachment,
  listRepositoryRules,
  loadCheckoutRuleSet,
  removeAttachment,
  repositoryRulesVersionReader,
  ruleConfigurationSignature,
  setRuleSetting,
  setUpRepository,
} from "../../../src/engine/catalog/rule-configuration.js";
import { removeLibraryRule, writeLibraryRule } from "../../../src/engine/catalog/rule-library.js";
import { WORKTREE_PACK_ID, WORKTREE_PUBLISHER } from "../../../src/engine/catalog/worktree-pack.js";
import {
  addRepository,
  checkout,
  OTHER_REPOSITORY,
  codeRule,
  REPOSITORY,
  RUNNING,
  temporaryDatabase,
  testBundle,
} from "../../support/rule-configuration-builders.js";
import { eq } from "drizzle-orm";
import { repositories, ruleSettings, sessions } from "../../../src/engine/storage/schema.js";

const WORKTREE = "/work/app-feature";
const OTHER_CHECKOUT = "/work/app";
const ruleCatalog = testBundle();

type SettingValue = Omit<RuleSetting, "owner" | "folder" | "targetKind" | "targetId">;

function repositorySetting(folder: string, targetKind: "rule" | "pack", targetId: string, value: SettingValue): RuleSetting {
  return { owner: { kind: "repository", repositoryKey: REPOSITORY }, folder, targetKind, targetId, ...value };
}

function checkoutSetting(checkoutPath: string, folder: string, targetKind: "rule" | "pack", targetId: string, value: SettingValue): RuleSetting {
  return { owner: { kind: "checkout", checkoutPath }, folder, targetKind, targetId, ...value };
}

function ruleAt(db: RerailDatabase, checkoutPath: string, path: string, id: string, parents: readonly string[] = []): EffectiveRule | undefined {
  return loadCheckoutRuleSet(db, ruleCatalog, checkout(checkoutPath), RUNNING, parents).rulesFor(path).find(rule => rule.document.rule.id === id);
}

/** The proposal §5 worked example: the lint pack in `web/`, pack Log for the repository, `no-console` off in `web/legacy/`, Steer in this worktree. */
async function workedExample(): Promise<RerailDatabase> {
  const db = await temporaryDatabase();
  addRepository(db, REPOSITORY);
  setUpRepository(db, REPOSITORY, {
    packs: [{ packId: "lint", folder: "web/" }],
    settings: [
      repositorySetting("", "pack", "lint", { on: null, mode: "log" }),
      repositorySetting("web/legacy", "rule", "no-console", { on: false, mode: null }),
    ],
  }, 10);
  setRuleSetting(db, checkoutSetting(WORKTREE, "", "rule", "no-console", { on: null, mode: "steer" }));
  return db;
}

describe("loadCheckoutRuleSet precedence", () => {
  it("resolves the worked example per checkout and folder", async () => {
    const db = await workedExample();

    const here = ruleAt(db, WORKTREE, "web/src/app.ts", "no-console");
    expect(here).toMatchObject({ on: true, mode: "steer", attachmentFolder: "web", source: { kind: "pack", id: "lint", packId: "lint" } });
    expect(here?.decidedBy).toEqual({
      on: { by: "pack-start", packId: "lint" },
      mode: { by: "checkout", checkoutPath: WORKTREE, folder: "", target: "rule" },
      suppressions: { by: "pack-start", packId: "lint" },
      config: {},
    });
    expect(here).toMatchObject({ suppressions: "honour", config: null, configError: null });
    expect(here?.document.rule.mode).toBe("steer");

    const elsewhere = ruleAt(db, OTHER_CHECKOUT, "web/src/app.ts", "no-console");
    expect(elsewhere).toMatchObject({ on: true, mode: "log", decidedBy: { mode: { by: "repository", folder: "", target: "pack" } } });

    for (const path of [WORKTREE, OTHER_CHECKOUT]) {
      expect(ruleAt(db, path, "web/legacy/old.ts", "no-console")).toMatchObject({
        on: false,
        decidedBy: { on: { by: "repository", folder: "web/legacy", target: "rule" } },
      });
    }
  });

  it("applies an owner's setting before a deeper folder of a later owner", async () => {
    const db = await workedExample();
    setRuleSetting(db, repositorySetting("web/src", "rule", "no-console", { on: null, mode: "block" }));

    expect(ruleAt(db, WORKTREE, "web/src/app.ts", "no-console")?.mode).toBe("steer");
    expect(ruleAt(db, OTHER_CHECKOUT, "web/src/app.ts", "no-console")?.mode).toBe("block");
  });

  it("applies an owner's pack setting before a later owner's rule setting", async () => {
    const db = await workedExample();
    setRuleSetting(db, repositorySetting("", "rule", "no-var", { on: true, mode: null }));
    setRuleSetting(db, checkoutSetting(WORKTREE, "", "pack", "lint", { on: false, mode: null }));

    expect(ruleAt(db, WORKTREE, "web/a.ts", "no-var")?.on).toBe(false);
    expect(ruleAt(db, OTHER_CHECKOUT, "web/a.ts", "no-var")?.on).toBe(true);
  });

  it("lets a parent checkout's setting reach a nested checkout, nearest first", async () => {
    const db = await workedExample();
    const nested = `${WORKTREE}/vendor/app`;
    expect(ruleAt(db, nested, "web/a.ts", "no-console", [WORKTREE])?.decidedBy.mode).toEqual({
      by: "checkout", checkoutPath: WORKTREE, folder: "", target: "rule",
    });

    setRuleSetting(db, checkoutSetting(nested, "", "rule", "no-console", { on: null, mode: "block" }));
    expect(ruleAt(db, nested, "web/a.ts", "no-console", [WORKTREE])?.mode).toBe("block");
  });

  it("treats a rule in an added pack as the pack's even when it is also added on its own", async () => {
    const db = await workedExample();
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "rerail_rule", sourceId: "no-console" });

    expect(ruleAt(db, OTHER_CHECKOUT, "web/a.ts", "no-console")).toMatchObject({ source: { kind: "pack", packId: "lint" }, mode: "log" });
    expect(ruleAt(db, OTHER_CHECKOUT, "api/a.ts", "no-console")).toMatchObject({
      source: { kind: "rerail_rule", id: "no-console", packId: null },
      attachmentFolder: "",
      on: true,
      mode: "block",
      decidedBy: { on: { by: "rule-default" }, mode: { by: "rule-default" } },
    });
  });

  it("ignores a setting for a rule that is not added", async () => {
    const db = await workedExample();
    setRuleSetting(db, repositorySetting("", "rule", "loose", { on: true, mode: "block" }));
    expect(ruleAt(db, OTHER_CHECKOUT, "web/a.ts", "loose")).toBeUndefined();
  });

  it("does not let folder web contain web2", async () => {
    const db = await workedExample();
    const rules = loadCheckoutRuleSet(db, ruleCatalog, checkout(OTHER_CHECKOUT), RUNNING, []);
    expect(rules.rulesFor("web2/x.ts")).toEqual([]);
    expect(rules.rulesFor("web").map(rule => rule.document.rule.id)).toEqual(["no-console", "no-var"]);
  });

  it("reports a missing pack, rule or library rule as unavailable without throwing", async () => {
    const db = await workedExample();
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "pack", sourceId: "gone" });
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "api", sourceKind: "rerail_rule", sourceId: "nope" });
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "library_rule", sourceId: "absent" });

    const rules = loadCheckoutRuleSet(db, ruleCatalog, checkout(OTHER_CHECKOUT), RUNNING, []);
    expect(rules.unavailable).toEqual(expect.arrayContaining([
      { sourceKind: "pack", sourceId: "gone", folder: "", reason: "missing" },
      { sourceKind: "rerail_rule", sourceId: "nope", folder: "api", reason: "missing" },
      { sourceKind: "library_rule", sourceId: "absent", folder: "", reason: "missing" },
    ]));
    expect(rules.unavailable).toHaveLength(3);
    expect(rules.rulesFor("api/a.ts")).toEqual([]);
  });

  it("returns conversation rules for the starting folder", async () => {
    const db = await workedExample();
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "api", sourceKind: "rerail_rule", sourceId: "talk" });
    setRuleSetting(db, repositorySetting("api", "rule", "talk", { on: null, mode: "log" }));
    const rules = loadCheckoutRuleSet(db, ruleCatalog, checkout(OTHER_CHECKOUT), RUNNING, []);

    expect(rules.conversationRules("")).toEqual([]);
    expect(rules.conversationRules("api/routes").map(rule => [rule.document.rule.id, rule.mode])).toEqual([["talk", "log"]]);
    expect(rules.rulesFor("api/routes/a.ts").some(rule => rule.document.kind === "conversation")).toBe(false);
  });

  it("is empty unless the checkout is started and its repository set up", async () => {
    const db = await workedExample();
    for (const status of [{ ...RUNNING, started: false }, { ...RUNNING, setUp: false }]) {
      const rules = loadCheckoutRuleSet(db, ruleCatalog, checkout(OTHER_CHECKOUT), status, []);
      expect(rules.rulesFor("web/a.ts")).toEqual([]);
      expect(rules.conversationRules("web")).toEqual([]);
    }
  });
});

describe("suppressions", () => {
  it("start from the pack's honourSuppressionComments, else honour", async () => {
    const db = await workedExample();
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "rerail_rule", sourceId: "loose" });
    const quiet = testBundle({ honourSuppressionComments: false });
    const at = (catalog: RuleCatalog, id: string) =>
      loadCheckoutRuleSet(db, catalog, checkout(OTHER_CHECKOUT), RUNNING, []).rulesFor("web/a.ts").find(rule => rule.document.rule.id === id);

    expect(at(ruleCatalog, "no-console")).toMatchObject({ suppressions: "honour", decidedBy: { suppressions: { by: "pack-start", packId: "lint" } } });
    expect(at(quiet, "no-console")).toMatchObject({ suppressions: "ignore", decidedBy: { suppressions: { by: "pack-start", packId: "lint" } } });
    expect(at(quiet, "loose")).toMatchObject({ suppressions: "honour", decidedBy: { suppressions: { by: "rule-default" } } });
  });

  it("follow the setting precedence: checkout over repository, deepest folder, rule over pack", async () => {
    const db = await workedExample();
    setRuleSetting(db, repositorySetting("", "pack", "lint", { on: null, mode: "log", suppressions: "ignore" }));
    expect(ruleAt(db, OTHER_CHECKOUT, "web/a.ts", "no-console")).toMatchObject({
      suppressions: "ignore", decidedBy: { suppressions: { by: "repository", folder: "", target: "pack" } },
    });

    setRuleSetting(db, repositorySetting("web/src", "pack", "lint", { on: null, mode: null, suppressions: "honour" }));
    expect(ruleAt(db, OTHER_CHECKOUT, "web/src/a.ts", "no-console")?.suppressions).toBe("honour");
    expect(ruleAt(db, OTHER_CHECKOUT, "web/a.ts", "no-console")?.suppressions).toBe("ignore");

    setRuleSetting(db, repositorySetting("", "rule", "no-var", { on: null, mode: null, suppressions: "honour" }));
    expect(ruleAt(db, OTHER_CHECKOUT, "web/a.ts", "no-var")).toMatchObject({
      suppressions: "honour", decidedBy: { suppressions: { by: "repository", folder: "", target: "rule" } },
    });

    setRuleSetting(db, checkoutSetting(WORKTREE, "", "pack", "lint", { on: null, mode: null, suppressions: "ignore" }));
    expect(ruleAt(db, WORKTREE, "web/src/a.ts", "no-console")).toMatchObject({
      suppressions: "ignore", decidedBy: { suppressions: { by: "checkout", checkoutPath: WORKTREE, folder: "", target: "pack" } },
    });
    expect(ruleAt(db, OTHER_CHECKOUT, "web/src/a.ts", "no-console")?.suppressions).toBe("honour");
  });

  it("is a setting of its own: a row may set only suppressions, and clearing it removes the row", async () => {
    const db = await workedExample();
    setRuleSetting(db, repositorySetting("web/legacy", "rule", "no-console", { on: false, mode: null, suppressions: "ignore" }));
    expect(ruleAt(db, OTHER_CHECKOUT, "web/legacy/a.ts", "no-console")).toMatchObject({ on: false, suppressions: "ignore" });
    setRuleSetting(db, repositorySetting("web/legacy", "rule", "no-console", { on: null, mode: null, suppressions: "ignore" }));
    expect(ruleAt(db, OTHER_CHECKOUT, "web/legacy/a.ts", "no-console")).toMatchObject({ on: true, suppressions: "ignore" });
    setRuleSetting(db, repositorySetting("web/legacy", "rule", "no-console", { on: null, mode: null, suppressions: null }));
    expect(ruleAt(db, OTHER_CHECKOUT, "web/legacy/a.ts", "no-console")?.decidedBy.suppressions).toEqual({ by: "pack-start", packId: "lint" });
  });
});

/** A By Rerail rule with two options: the word it forbids before `(` and its message. */
const configurableSource = {
  format: "rerail.policy/v1",
  id: "configurable",
  revision: 1,
  mode: "block",
  clauses: [
    { id: "options", define: { options: { word: { type: "string", default: "print" }, message: { type: "string", default: "No print" } } } },
    {
      id: "configurable:check",
      violation: { anchor: "witness.span", code: "FORBIDDEN_WORD", message: { $option: "message" } },
      forbid: { regex: { pattern: { $option: "word", template: "\\b{}\\(" }, source: "file.content" } },
    },
  ],
};
const configurableBundle: RuleCatalog = {
  ...ruleCatalog,
  documents: new Map([...ruleCatalog.documents, ["configurable", { kind: "code", rule: codeRuleSchema.parse(configurableSource) }]]),
  sources: new Map([...ruleCatalog.sources, ["configurable", configurableSource]]),
};

describe("config", () => {
  function configurableAt(db: RerailDatabase, checkoutPath: string, path = "a.ts"): EffectiveRule | undefined {
    return loadCheckoutRuleSet(db, configurableBundle, checkout(checkoutPath), RUNNING, []).rulesFor(path).find(rule => rule.document.rule.id === "configurable");
  }
  /** The forbidding clause of the effective document, with its option references resolved. */
  const forbidden = (rule: EffectiveRule | undefined) =>
    rule?.document.kind === "code" ? rule.document.rule.clauses.find(clause => clause.id === "configurable:check") : undefined;

  async function configurableExample(): Promise<RerailDatabase> {
    const db = await temporaryDatabase();
    addRepository(db, REPOSITORY);
    setUpRepository(db, REPOSITORY, { packs: [], rules: [{ sourceKind: "rerail_rule", sourceId: "configurable", folder: "" }] }, 10);
    return db;
  }

  it("leaves the document as written when no setting sets an option", async () => {
    const db = await configurableExample();
    expect(configurableAt(db, OTHER_CHECKOUT)).toMatchObject({ config: null, configError: null, decidedBy: { config: {} } });
    expect(forbidden(configurableAt(db, OTHER_CHECKOUT))).toMatchObject({ forbid: { regex: { pattern: "\\bprint\\(" } }, violation: { message: "No print" } });
  });

  it("merges options per option, the checkout's before the repository's, and resolves the document with them", async () => {
    const db = await configurableExample();
    setRuleSetting(db, repositorySetting("", "rule", "configurable", { on: null, mode: null, config: { word: "alert", message: "No alert" } }));
    setRuleSetting(db, checkoutSetting(WORKTREE, "", "rule", "configurable", { on: null, mode: "steer", config: { word: "debug" } }));

    const here = configurableAt(db, WORKTREE);
    expect(here).toMatchObject({ mode: "steer", config: { word: "debug", message: "No alert" }, configError: null });
    expect(here?.decidedBy.config).toEqual({
      word: { by: "checkout", checkoutPath: WORKTREE, folder: "", target: "rule" },
      message: { by: "repository", folder: "", target: "rule" },
    });
    expect(forbidden(here)).toMatchObject({ forbid: { regex: { pattern: "\\bdebug\\(" } }, violation: { message: "No alert" } });
    expect(here?.document.rule.mode).toBe("steer");
    expect(forbidden(configurableAt(db, OTHER_CHECKOUT))).toMatchObject({ forbid: { regex: { pattern: "\\balert\\(" } }, violation: { message: "No alert" } });
  });

  it("reports a stored config the document no longer declares instead of applying part of it", async () => {
    const db = await configurableExample();
    setRuleSetting(db, repositorySetting("", "rule", "configurable", { on: null, mode: null, config: { wrod: "alert" } }));
    const rule = configurableAt(db, OTHER_CHECKOUT);
    expect(rule?.config).toEqual({ wrod: "alert" });
    expect(rule?.configError).toMatch(/`wrod` is not an option this document declares/u);
    expect(forbidden(rule)).toMatchObject({ forbid: { regex: { pattern: "\\bprint\\(" } }, violation: { message: "No print" } });
  });

  it("takes no config from a folder setting, and gives none to a library rule", async () => {
    const db = await configurableExample();
    setRuleSetting(db, repositorySetting("web", "rule", "configurable", { on: null, mode: null, config: { word: "alert" } }));
    expect(configurableAt(db, OTHER_CHECKOUT, "web/a.ts")?.config).toBeNull();

    setRuleSetting(db, repositorySetting("", "rule", "mine", { on: null, mode: null, config: { word: "alert" } }));
    writeLibraryRule(db, configurableBundle, { kind: "code", rule: codeRule("mine") });
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "library_rule", sourceId: "mine" });
    const library = loadCheckoutRuleSet(db, configurableBundle, checkout(OTHER_CHECKOUT), RUNNING, []).rulesFor("a.ts").find(rule => rule.document.rule.id === "mine");
    expect(library).toMatchObject({ source: { kind: "library_rule" }, config: null, configError: null });
  });
});

describe("rule configuration writes", () => {
  it("normalises folders and removes a setting when both fields are cleared", async () => {
    const db = await workedExample();
    expect(removeAttachment(db, { repositoryKey: REPOSITORY, folder: "./web/", sourceKind: "pack", sourceId: "lint" })).toBe(true);
    expect(ruleAt(db, OTHER_CHECKOUT, "web/a.ts", "no-console")).toBeUndefined();

    addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "pack", sourceId: "lint" });
    setRuleSetting(db, repositorySetting("", "pack", "lint", { on: null, mode: null }));
    expect(ruleAt(db, OTHER_CHECKOUT, "web/a.ts", "no-console")?.decidedBy.mode).toEqual({ by: "pack-start", packId: "lint" });
  });

  it("rejects folders outside the repository", async () => {
    const db = await workedExample();
    expect(() => addAttachment(db, { repositoryKey: REPOSITORY, folder: "../x", sourceKind: "pack", sourceId: "lint" })).toThrow(/inside the repository/u);
  });

  it("sets up a repository with nothing added and refuses an unknown one", async () => {
    const db = await temporaryDatabase();
    addRepository(db, REPOSITORY);
    setUpRepository(db, REPOSITORY, { packs: [] }, 42);
    expect(listRepositoryRules(db, ruleCatalog, REPOSITORY).rules).toEqual([]);
    expect(() => setUpRepository(db, OTHER_REPOSITORY, { packs: [] })).toThrow(/Unknown repository/u);
  });

  it("keeps where a setting came from, and makes it a person's when a later write does not say", async () => {
    const db = await workedExample();
    const origin = () => db.select({ targetId: ruleSettings.targetId, origin: ruleSettings.origin }).from(ruleSettings)
      .where(eq(ruleSettings.targetId, "no-var")).all();
    setUpRepository(db, REPOSITORY, { packs: [], settings: [repositorySetting("", "rule", "no-var", { on: true, mode: null, origin: "lint-config" })] });
    expect(origin()).toEqual([{ targetId: "no-var", origin: "lint-config" }]);
    // The dashboard, the API and MCP write without an origin: the row is the person's from then on.
    setRuleSetting(db, repositorySetting("", "rule", "no-var", { on: true, mode: "block" }));
    expect(origin()).toEqual([{ targetId: "no-var", origin: null }]);
  });
});

describe("repositoryRulesVersionReader", () => {
  it("stays as it is for a session's records, and moves with a repository's rules, set-up, name or on/off", async () => {
    const db = await workedExample();
    const version = repositoryRulesVersionReader(db);
    let last = version();
    const moved = (): boolean => {
      const now = version();
      const changed = now !== last;
      last = now;
      return changed;
    };

    db.insert(sessions).values({ sessionId: "s1", host: "omp", cwd: "/work/app", repositoryId: REPOSITORY, startedAt: 1 }).run();
    expect(moved()).toBe(false);

    setRuleSetting(db, repositorySetting("web", "rule", "no-var", { on: false, mode: null }));
    expect(moved()).toBe(true);
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "api/", sourceKind: "pack", sourceId: "lint" }, 20);
    expect(moved()).toBe(true);
    removeAttachment(db, { repositoryKey: REPOSITORY, folder: "api/", sourceKind: "pack", sourceId: "lint" });
    expect(moved()).toBe(true);
    db.update(repositories).set({ started: false }).where(eq(repositories.repositoryKey, REPOSITORY)).run();
    expect(moved()).toBe(true);
    db.update(repositories).set({ displayName: "renamed" }).where(eq(repositories.repositoryKey, REPOSITORY)).run();
    expect(moved()).toBe(true);
    addRepository(db, OTHER_REPOSITORY);
    expect(moved()).toBe(true);
    setUpRepository(db, OTHER_REPOSITORY, { packs: [] }, 30);
    expect(moved()).toBe(true);
  });
});

describe("ruleConfigurationSignature", () => {
  it("changes with a setting of this repository or checkout, not of another repository", async () => {
    const db = await workedExample();
    addRepository(db, OTHER_REPOSITORY);
    const before = ruleConfigurationSignature(db, ruleCatalog, REPOSITORY, [WORKTREE]);

    setRuleSetting(db, { owner: { kind: "repository", repositoryKey: OTHER_REPOSITORY }, folder: "", targetKind: "pack", targetId: "lint", on: false, mode: null });
    setRuleSetting(db, checkoutSetting("/elsewhere", "", "pack", "lint", { on: false, mode: null }));
    expect(ruleConfigurationSignature(db, ruleCatalog, REPOSITORY, [WORKTREE])).toBe(before);

    setRuleSetting(db, checkoutSetting(WORKTREE, "web", "rule", "no-var", { on: true, mode: null }));
    const afterCheckout = ruleConfigurationSignature(db, ruleCatalog, REPOSITORY, [WORKTREE]);
    expect(afterCheckout).not.toBe(before);

    setRuleSetting(db, repositorySetting("web", "rule", "no-var", { on: false, mode: null }));
    expect(ruleConfigurationSignature(db, ruleCatalog, REPOSITORY, [WORKTREE])).not.toBe(afterCheckout);
    expect(ruleConfigurationSignature(db, testBundle({ noConsoleRevision: 2 }), REPOSITORY, [WORKTREE]))
      .not.toBe(ruleConfigurationSignature(db, ruleCatalog, REPOSITORY, [WORKTREE]));
  });

  it("changes when only suppressions or config change", async () => {
    const db = await workedExample();
    const before = ruleConfigurationSignature(db, ruleCatalog, REPOSITORY, []);
    setRuleSetting(db, repositorySetting("", "pack", "lint", { on: null, mode: "log", suppressions: "ignore" }));
    const ignored = ruleConfigurationSignature(db, ruleCatalog, REPOSITORY, []);
    expect(ignored).not.toBe(before);
    setRuleSetting(db, repositorySetting("", "rule", "no-console", { on: null, mode: null, config: { word: "alert" } }));
    const configured = ruleConfigurationSignature(db, ruleCatalog, REPOSITORY, []);
    expect(configured).not.toBe(ignored);
    setRuleSetting(db, repositorySetting("", "rule", "no-console", { on: null, mode: null, config: { word: "debug" } }));
    expect(ruleConfigurationSignature(db, ruleCatalog, REPOSITORY, [])).not.toBe(configured);
  });

  it("reports a pack rule a library rule shadows, and changes when that library rule goes", async () => {
    const db = await workedExample();
    writeLibraryRule(db, testBundle(), { kind: "code", rule: codeRule("shared") });
    const pack = ruleCatalog.packs.get("lint")!;
    const withShared: RuleCatalog = {
      ...ruleCatalog,
      documents: new Map([...ruleCatalog.documents, ["shared", { kind: "code", rule: codeRule("shared") }]]),
      packs: new Map([["lint", { ...pack, rules: [...pack.rules, { ...pack.rules[0]!, id: "shared" }] }]]),
    };

    const rules = loadCheckoutRuleSet(db, withShared, checkout(OTHER_CHECKOUT), RUNNING, []);
    expect(rules.unavailable).toEqual([{ sourceKind: "rerail_rule", sourceId: "shared", folder: "web", reason: "conflicts-with-library" }]);
    expect(rules.rulesFor("web/a.ts").map(rule => rule.document.rule.id)).toEqual(["no-console", "no-var"]);

    const before = ruleConfigurationSignature(db, withShared, REPOSITORY, []);
    removeLibraryRule(db, "shared");
    expect(ruleConfigurationSignature(db, withShared, REPOSITORY, [])).not.toBe(before);
    expect(loadCheckoutRuleSet(db, withShared, checkout(OTHER_CHECKOUT), RUNNING, []).rulesFor("web/a.ts").map(rule => rule.document.rule.id))
      .toEqual(["no-console", "no-var", "shared"]);
  });
});

describe("listRepositoryRules", () => {
  it("lists each rule at its attachment folder with the source of each value", async () => {
    const db = await workedExample();
    const repositoryView = listRepositoryRules(db, ruleCatalog, REPOSITORY);
    expect(repositoryView.rules.map(rule => [rule.document.rule.id, rule.attachmentFolder, rule.on, rule.mode])).toEqual([
      ["no-console", "web", true, "log"],
      ["no-var", "web", false, "log"],
    ]);
    const worktreeView = listRepositoryRules(db, ruleCatalog, REPOSITORY, { checkoutPath: WORKTREE });
    expect(worktreeView.rules.find(rule => rule.document.rule.id === "no-console")?.decidedBy.mode).toMatchObject({ by: "checkout" });
  });
});

describe("a library rule or a setting whose stored text is no JSON", () => {
  /**
   * The quote that opens the first string value of one stored JSON text changed to `#`, as one damaged byte leaves it,
   * and the stored characters after it, which the parser's message quotes and no line naming the row may copy.
   */
  function damage(db: RerailDatabase, table: "library_rules" | "rule_settings", column: string, where: string): string {
    const text = db.$client.prepare(`SELECT ${column} FROM ${table} WHERE ${where}`).pluck().get() as string;
    const at = text.indexOf(':"') + 1;
    db.$client.prepare(`UPDATE ${table} SET ${column} = ? WHERE ${where}`).run(`${text.slice(0, at)}#${text.slice(at + 1)}`);
    return text.slice(at + 1, at + 8);
  }

  /** The lines written to the process's error output while `read` runs, and what it gave. */
  function logged<T>(read: () => T): { value: T; lines: string[] } {
    const write = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    try {
      const value = read();
      return { value, lines: write.mock.calls.map(([chunk]) => String(chunk)) };
    } finally {
      write.mockRestore();
    }
  }

  it("quarantines a library rule whose document is no JSON, names it once, and runs every other rule of the repository", async () => {
    const db = await workedExample();
    for (const id of ["mine", "broken"]) {
      writeLibraryRule(db, ruleCatalog, { kind: "code", rule: codeRule(id) });
      addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "library_rule", sourceId: id });
    }
    const beside = damage(db, "library_rules", "document_json", "rule_id = 'broken'");

    const { value: rules, lines } = logged(() => {
      const loaded = loadCheckoutRuleSet(db, ruleCatalog, checkout(OTHER_CHECKOUT), RUNNING, []);
      listRepositoryRules(db, ruleCatalog, REPOSITORY);
      return loaded;
    });
    expect(rules.rulesFor("web/a.ts").map(rule => rule.document.rule.id)).toEqual(["mine", "no-console", "no-var"]);
    expect(rules.unavailable).toEqual([{ sourceKind: "library_rule", sourceId: "broken", folder: "", reason: "missing" }]);
    expect(listRepositoryRules(db, ruleCatalog, REPOSITORY).rules.map(rule => rule.document.rule.id)).toEqual(["mine", "no-console", "no-var"]);
    expect(rules.signature.startsWith(`${ruleConfigurationSignature(db, ruleCatalog, REPOSITORY, [OTHER_CHECKOUT])}:`)).toBe(true);
    expect(lines.join("")).not.toContain(beside);
    expect(lines).toEqual([expect.stringMatching(
      /^rerail: .+rerail\.sqlite: library rule broken is quarantined and runs nowhere: the document_json of its row is no JSON object \(it is no JSON\), which only a damaged file or a hand edit leaves\.\n$/u,
    )]);
  });

  it("runs the rule by Rerail a setting gives options that are no JSON nowhere, with why, and every other rule as before", async () => {
    const db = await temporaryDatabase();
    addRepository(db, REPOSITORY);
    setUpRepository(db, REPOSITORY, { packs: [{ packId: "lint", folder: "" }], rules: [{ sourceKind: "rerail_rule", sourceId: "configurable", folder: "" }] }, 10);
    setRuleSetting(db, repositorySetting("", "rule", "configurable", { on: null, mode: "steer", config: { word: "alert" } }));
    setRuleSetting(db, repositorySetting("", "rule", "no-var", { on: null, mode: "steer", config: { word: "alert" } }));
    const read = () => loadCheckoutRuleSet(db, configurableBundle, checkout(OTHER_CHECKOUT), RUNNING, []);
    const before = read().rulesFor("a.ts").map(rule => [rule.document.rule.id, rule.on, rule.mode, rule.configError === null]);
    const version = repositoryRulesVersionReader(db);
    const beside = damage(db, "rule_settings", "config_json", "target_id = 'configurable'");
    const damagedVersion = version();

    const { value: rules, lines } = logged(() => [read(), read()][1]!);
    const byId = new Map(rules.rulesFor("a.ts").map(rule => [rule.document.rule.id, rule]));
    expect([byId.get("configurable")?.configError, ...lines].join("")).not.toContain(beside);
    expect(byId.get("configurable")).toMatchObject({
      on: true, mode: "steer", config: null,
      configError: expect.stringMatching(/^the options a setting gives it in the database are no JSON object \(it is no JSON\), which only a damaged file or a hand edit leaves; set them again to run it$/u),
    });
    expect([...byId.values()].filter(rule => rule.document.rule.id !== "configurable").map(rule => [rule.document.rule.id, rule.on, rule.mode, rule.configError === null]))
      .toEqual(before.filter(([id]) => id !== "configurable"));
    expect(rules.signature.startsWith(`${ruleConfigurationSignature(db, configurableBundle, REPOSITORY, [OTHER_CHECKOUT])}:`)).toBe(true);
    expect(lines).toEqual([expect.stringMatching(
      /^rerail: .+rerail\.sqlite: the rule setting of configurable by repository .+ at folder "" reads with no options, .+: the config_json of its row is no JSON object \(it is no JSON\), which only a damaged file or a hand edit leaves\.\n$/u,
    )]);

    setRuleSetting(db, repositorySetting("", "rule", "configurable", { on: null, mode: "steer", config: { word: "debug" } }));
    expect(read().rulesFor("a.ts").find(rule => rule.document.rule.id === "configurable")).toMatchObject({ config: { word: "debug" }, configError: null });
    expect(version()).not.toBe(damagedVersion);
  });

  it("gives one signature by both reads, another when a setting's options stop reading, and another when it is written again", async () => {
    const db = await workedExample();
    const setting = (config: { word: string } | null) => repositorySetting("", "rule", "no-console", { on: null, mode: "steer", config });
    const signature = () => logged(() => ruleConfigurationSignature(db, ruleCatalog, REPOSITORY, [WORKTREE])).value;
    const loaded = () => logged(() => loadCheckoutRuleSet(db, ruleCatalog, checkout(WORKTREE), RUNNING, [])).value.signature;
    setRuleSetting(db, setting({ word: "alert" }));
    const readable = signature();
    expect(loaded().startsWith(`${readable}:`)).toBe(true);
    damage(db, "rule_settings", "config_json", "owner_kind = 'repository' AND target_id = 'no-console' AND folder = ''");
    const damaged = signature();
    expect(damaged).not.toBe(readable);
    expect(loaded().startsWith(`${damaged}:`)).toBe(true);
    // Written with no options, as the Rules page writes a change of the mode alone over options that do not read.
    setRuleSetting(db, setting(null));
    expect(signature()).not.toBe(damaged);
  });
});

describe("worktree rules precedence over library_rules", () => {
  /** `base` with a checkout's own `.rerail/rules/` (`worktree`) pack holding `rules`. */
  function withWorktreeRules(base: RuleCatalog, rules: readonly { readonly id: string; readonly mode?: "block" | "steer" | "log"; readonly message?: string }[]): RuleCatalog {
    const documents = new Map(base.documents);
    const packOf = new Map(base.packOf);
    const sources = new Map(base.sources);
    const packRules = rules.map(({ id, mode = "steer", message }) => {
      const rule = codeRule(id, message === undefined ? { mode } : { mode, message });
      documents.set(id, { kind: "code", rule });
      packOf.set(id, WORKTREE_PACK_ID);
      sources.set(id, rule);
      return { id, kind: "code" as const, title: id, group: "This repository's own rules", mode, on: true };
    });
    const packs = new Map(base.packs);
    packs.set(WORKTREE_PACK_ID, {
      id: WORKTREE_PACK_ID,
      name: "This repository's own rules",
      version: null,
      packageName: null,
      publisher: WORKTREE_PUBLISHER,
      category: "repository",
      languages: [],
      covers: "The rules in this repository's .rerail/rules.",
      reason: "has rules in .rerail/rules",
      match: { any: [{ files: [".rerail/rules/*.json"], label: ".rerail/rules" }] },
      honourSuppressionComments: true,
      rules: packRules,
    });
    return { ...base, documents, packs, packOf, sources, digest: `${base.digest}:worktree:${rules.map(r => `${r.id}:${r.mode ?? "steer"}:${r.message ?? ""}`).join(",")}` };
  }

  it("lets a .rerail/rules/ rule win over a library_rules row with the same id without conflicts-with-library", async () => {
    const db = await temporaryDatabase();
    addRepository(db, REPOSITORY);
    setUpRepository(db, REPOSITORY, { packs: [] }, 10);
    writeLibraryRule(db, ruleCatalog, { kind: "code", rule: codeRule("custom-rule", { mode: "block", message: "from library" }) });
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "library_rule", sourceId: "custom-rule" });
    const withWorktree = withWorktreeRules(ruleCatalog, [{ id: "custom-rule", mode: "steer", message: "from worktree" }]);

    const loaded = loadCheckoutRuleSet(db, withWorktree, checkout(WORKTREE), RUNNING, []);
    expect(loaded.unavailable).toEqual([]);
    const rules = loaded.rulesFor("src/app.ts");
    expect(rules).toHaveLength(1);
    expect(rules[0]).toMatchObject({
      source: { kind: "pack", id: WORKTREE_PACK_ID, packId: WORKTREE_PACK_ID },
      attachmentFolder: "",
      on: true,
      mode: "steer",
    });
    expect(rules[0]?.document.kind === "code" && rules[0].document.rule.clauses[0]?.violation?.message).toBe("from worktree");

    const listed = listRepositoryRules(db, withWorktree, REPOSITORY, { checkoutPath: WORKTREE });
    expect(listed.unavailable).toEqual([]);
    expect(listed.rules.map(rule => [rule.document.rule.id, rule.source.kind, rule.source.packId, rule.attachmentFolder])).toEqual([
      ["custom-rule", "pack", WORKTREE_PACK_ID, ""],
    ]);
    expect(loaded.signature.startsWith(`${ruleConfigurationSignature(db, withWorktree, REPOSITORY, [WORKTREE])}:`)).toBe(true);
  });

  it("lets a .rerail/rules/ rule win over an unattached library_rules row with the same id", async () => {
    const db = await temporaryDatabase();
    addRepository(db, REPOSITORY);
    setUpRepository(db, REPOSITORY, { packs: [] }, 10);
    writeLibraryRule(db, ruleCatalog, { kind: "code", rule: codeRule("custom-rule", { mode: "block", message: "from library" }) });
    const withWorktree = withWorktreeRules(ruleCatalog, [{ id: "custom-rule", mode: "steer", message: "from worktree" }]);

    const loaded = loadCheckoutRuleSet(db, withWorktree, checkout(WORKTREE), RUNNING, []);
    expect(loaded.unavailable).toEqual([]);
    expect(loaded.rulesFor("src/app.ts")).toEqual([expect.objectContaining({
      source: { kind: "pack", id: WORKTREE_PACK_ID, packId: WORKTREE_PACK_ID },
      mode: "steer",
    })]);
  });

  it("avoids duplicate entries when the overridden library_rules row is attached at a subfolder", async () => {
    const db = await temporaryDatabase();
    addRepository(db, REPOSITORY);
    setUpRepository(db, REPOSITORY, { packs: [] }, 10);
    writeLibraryRule(db, ruleCatalog, { kind: "code", rule: codeRule("custom-rule", { mode: "block", message: "from library" }) });
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "web", sourceKind: "library_rule", sourceId: "custom-rule" });
    const withWorktree = withWorktreeRules(ruleCatalog, [{ id: "custom-rule", mode: "steer", message: "from worktree" }]);

    const loaded = loadCheckoutRuleSet(db, withWorktree, checkout(WORKTREE), RUNNING, []);
    expect(loaded.unavailable).toEqual([]);
    for (const path of ["web/app.ts", "api/app.ts", "app.ts"]) {
      const rules = loaded.rulesFor(path);
      expect(rules).toHaveLength(1);
      expect(rules[0]).toMatchObject({
        source: { kind: "pack", id: WORKTREE_PACK_ID, packId: WORKTREE_PACK_ID },
        attachmentFolder: "",
        mode: "steer",
      });
    }

    const listed = listRepositoryRules(db, withWorktree, REPOSITORY, { checkoutPath: WORKTREE });
    expect(listed.unavailable).toEqual([]);
    expect(listed.rules.map(rule => [rule.document.rule.id, rule.source.kind, rule.source.packId, rule.attachmentFolder])).toEqual([
      ["custom-rule", "pack", WORKTREE_PACK_ID, ""],
    ]);
  });

  it("falls back to library_rules in a checkout without .rerail/rules/", async () => {
    const db = await temporaryDatabase();
    addRepository(db, REPOSITORY);
    setUpRepository(db, REPOSITORY, { packs: [] }, 10);
    writeLibraryRule(db, ruleCatalog, { kind: "code", rule: codeRule("custom-rule", { mode: "block", message: "from library" }) });
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "web", sourceKind: "library_rule", sourceId: "custom-rule" });

    const loaded = loadCheckoutRuleSet(db, ruleCatalog, checkout(OTHER_CHECKOUT), RUNNING, []);
    expect(loaded.unavailable).toEqual([]);
    expect(loaded.rulesFor("api/app.ts")).toEqual([]);
    const inWeb = loaded.rulesFor("web/app.ts");
    expect(inWeb).toHaveLength(1);
    expect(inWeb[0]).toMatchObject({
      source: { kind: "library_rule", id: "custom-rule", packId: null },
      attachmentFolder: "web",
      mode: "block",
    });
    expect(inWeb[0]?.document.kind === "code" && inWeb[0].document.rule.clauses[0]?.violation?.message).toBe("from library");
  });

  it("still shadows installed/By Rerail pack rules with library_rules and emits conflicts-with-library", async () => {
    const db = await workedExample();
    writeLibraryRule(db, ruleCatalog, { kind: "code", rule: codeRule("shared", { mode: "block" }) });
    writeLibraryRule(db, ruleCatalog, { kind: "code", rule: codeRule("custom-rule", { mode: "block" }) });
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "library_rule", sourceId: "custom-rule" });

    const pack = ruleCatalog.packs.get("lint")!;
    const withShared: RuleCatalog = {
      ...ruleCatalog,
      documents: new Map([...ruleCatalog.documents, ["shared", { kind: "code", rule: codeRule("shared") }]]),
      packs: new Map([["lint", { ...pack, rules: [...pack.rules, { ...pack.rules[0]!, id: "shared" }] }]]),
    };
    const withBoth = withWorktreeRules(withShared, [{ id: "custom-rule", mode: "steer" }]);

    const loaded = loadCheckoutRuleSet(db, withBoth, checkout(WORKTREE), RUNNING, []);
    expect(loaded.unavailable).toEqual([
      { sourceKind: "rerail_rule", sourceId: "shared", folder: "web", reason: "conflicts-with-library" },
    ]);
    expect(loaded.rulesFor("web/a.ts").map(rule => [rule.document.rule.id, rule.source.kind, rule.source.packId])).toEqual([
      ["custom-rule", "pack", WORKTREE_PACK_ID],
      ["no-console", "pack", "lint"],
      ["no-var", "pack", "lint"],
    ]);
  });

  it("applies rule_settings (on, mode) to the winning .rerail/rules/ rule", async () => {
    const db = await temporaryDatabase();
    addRepository(db, REPOSITORY);
    setUpRepository(db, REPOSITORY, { packs: [] }, 10);
    writeLibraryRule(db, ruleCatalog, { kind: "code", rule: codeRule("custom-rule", { mode: "block" }) });
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "library_rule", sourceId: "custom-rule" });
    setRuleSetting(db, repositorySetting("", "rule", "custom-rule", { on: false, mode: "log" }));
    const withWorktree = withWorktreeRules(ruleCatalog, [{ id: "custom-rule", mode: "steer" }]);

    const loaded = loadCheckoutRuleSet(db, withWorktree, checkout(WORKTREE), RUNNING, []);
    const rule = loaded.rulesFor("src/app.ts").find(entry => entry.document.rule.id === "custom-rule");
    expect(rule).toMatchObject({
      source: { kind: "pack", id: WORKTREE_PACK_ID, packId: WORKTREE_PACK_ID },
      on: false,
      mode: "log",
      decidedBy: {
        on: { by: "repository", folder: "", target: "rule" },
        mode: { by: "repository", folder: "", target: "rule" },
      },
    });
    expect(rule?.document.rule.mode).toBe("log");

    setRuleSetting(db, checkoutSetting(WORKTREE, "web", "rule", "custom-rule", { on: true, mode: "block" }));
    const inWeb = loadCheckoutRuleSet(db, withWorktree, checkout(WORKTREE), RUNNING, []).rulesFor("web/app.ts").find(entry => entry.document.rule.id === "custom-rule");
    expect(inWeb).toMatchObject({
      source: { kind: "pack", id: WORKTREE_PACK_ID, packId: WORKTREE_PACK_ID },
      on: true,
      mode: "block",
      decidedBy: {
        on: { by: "checkout", checkoutPath: WORKTREE, folder: "web", target: "rule" },
        mode: { by: "checkout", checkoutPath: WORKTREE, folder: "web", target: "rule" },
      },
    });
  });

  it("yields to a same-id library_rule when the worktree pack itself is turned off, while leaving unshadowed worktree rules off", async () => {
    const db = await temporaryDatabase();
    addRepository(db, REPOSITORY);
    setUpRepository(db, REPOSITORY, { packs: [] }, 10);
    writeLibraryRule(db, ruleCatalog, { kind: "code", rule: codeRule("custom-rule", { mode: "block", message: "from library" }) });
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "library_rule", sourceId: "custom-rule" });
    setRuleSetting(db, checkoutSetting(WORKTREE, "", "pack", WORKTREE_PACK_ID, { on: false, mode: null }));
    const withWorktree = withWorktreeRules(ruleCatalog, [
      { id: "custom-rule", mode: "steer", message: "from worktree" },
      { id: "worktree-only", mode: "steer", message: "only in worktree" },
    ]);

    const loaded = loadCheckoutRuleSet(db, withWorktree, checkout(WORKTREE), RUNNING, []);
    expect(loaded.unavailable).toEqual([]);
    const rules = loaded.rulesFor("src/app.ts");
    expect(rules.map(rule => [rule.document.rule.id, rule.source.kind, rule.on, rule.mode])).toEqual([
      ["custom-rule", "library_rule", true, "block"],
      ["worktree-only", "pack", false, "steer"],
    ]);
    const custom = rules.find(rule => rule.document.rule.id === "custom-rule");
    expect(custom?.document.kind === "code" && custom.document.rule.clauses[0]?.violation?.message).toBe("from library");

    const listed = listRepositoryRules(db, withWorktree, REPOSITORY, { checkoutPath: WORKTREE });
    expect(listed.unavailable).toEqual([]);
    expect(listed.rules.map(rule => [rule.document.rule.id, rule.source.kind, rule.on, rule.attachmentFolder])).toEqual([
      ["custom-rule", "library_rule", true, ""],
      ["worktree-only", "pack", false, ""],
    ]);
    expect(loaded.signature.startsWith(`${ruleConfigurationSignature(db, withWorktree, REPOSITORY, [WORKTREE])}:`)).toBe(true);
  });

  it("keeps the worktree rule winning with on: false when the worktree pack is on and only the individual rule is turned off", async () => {
    const db = await temporaryDatabase();
    addRepository(db, REPOSITORY);
    setUpRepository(db, REPOSITORY, { packs: [] }, 10);
    writeLibraryRule(db, ruleCatalog, { kind: "code", rule: codeRule("custom-rule", { mode: "block", message: "from library" }) });
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "library_rule", sourceId: "custom-rule" });
    setRuleSetting(db, repositorySetting("", "rule", "custom-rule", { on: false, mode: null }));
    const withWorktree = withWorktreeRules(ruleCatalog, [{ id: "custom-rule", mode: "steer", message: "from worktree" }]);

    const loaded = loadCheckoutRuleSet(db, withWorktree, checkout(WORKTREE), RUNNING, []);
    expect(loaded.unavailable).toEqual([]);
    const rules = loaded.rulesFor("src/app.ts");
    expect(rules).toHaveLength(1);
    expect(rules[0]).toMatchObject({
      source: { kind: "pack", id: WORKTREE_PACK_ID, packId: WORKTREE_PACK_ID },
      on: false,
      mode: "steer",
      decidedBy: { on: { by: "repository", folder: "", target: "rule" } },
    });
    expect(rules[0]?.document.kind === "code" && rules[0].document.rule.clauses[0]?.violation?.message).toBe("from worktree");
  });

  it("runs the worktree rule outside a subfolder where the worktree pack is off, and the library_rule inside that subfolder", async () => {
    const db = await temporaryDatabase();
    addRepository(db, REPOSITORY);
    setUpRepository(db, REPOSITORY, { packs: [] }, 10);
    writeLibraryRule(db, ruleCatalog, { kind: "code", rule: codeRule("custom-rule", { mode: "block", message: "from library" }) });
    addAttachment(db, { repositoryKey: REPOSITORY, folder: "web", sourceKind: "library_rule", sourceId: "custom-rule" });
    setRuleSetting(db, repositorySetting("web", "pack", WORKTREE_PACK_ID, { on: false, mode: null }));
    const withWorktree = withWorktreeRules(ruleCatalog, [{ id: "custom-rule", mode: "steer", message: "from worktree" }]);

    const loaded = loadCheckoutRuleSet(db, withWorktree, checkout(WORKTREE), RUNNING, []);
    expect(loaded.unavailable).toEqual([]);

    const outside = loaded.rulesFor("api/app.ts");
    expect(outside).toHaveLength(1);
    expect(outside[0]).toMatchObject({
      source: { kind: "pack", id: WORKTREE_PACK_ID, packId: WORKTREE_PACK_ID },
      attachmentFolder: "",
      on: true,
      mode: "steer",
    });
    expect(outside[0]?.document.kind === "code" && outside[0].document.rule.clauses[0]?.violation?.message).toBe("from worktree");

    const inside = loaded.rulesFor("web/app.ts");
    expect(inside).toHaveLength(1);
    expect(inside[0]).toMatchObject({
      source: { kind: "library_rule", id: "custom-rule", packId: null },
      attachmentFolder: "web",
      on: true,
      mode: "block",
    });
    expect(inside[0]?.document.kind === "code" && inside[0].document.rule.clauses[0]?.violation?.message).toBe("from library");
  });
});
