import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { mkdir, mkdtemp, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { createInterface } from "node:readline";
import Database from "better-sqlite3";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { openRerailDatabase } from "../../../src/engine/storage/database.js";
import { codeRuleSchema, type CodeRule } from "../../../src/engine/code-rule/code-rule-schema.js";
import { loadPackRuleDocuments } from "../../../src/engine/catalog/rule-documents.js";
import { RERAIL_SCHEMA_VERSION } from "../../../src/engine/storage/migrations.js";
import { exportRulesDump, importRulesDump, type RulesDump } from "../../../src/engine/catalog/rule-bootstrap.js";
import { personalConfigPath } from "../../../src/engine/catalog/personal-rules/personal-config.js";
import { createdRulesDirectory, readCreatedRerailRule } from "../../../src/engine/catalog/rerail-rules/created-rerail-rule.js";
import { loadPersonalCatalog, personalRulesDirectory, writePersonalRuleFile } from "../../../src/engine/catalog/personal-rules/personal-pack.js";
import { getLibraryRule, writeLibraryRule } from "../../../src/engine/catalog/rule-library.js";
import { testBundle } from "../../support/rule-configuration-builders.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const temporaryDirectories: string[] = [];

afterEach(async () => {
  await Promise.all(temporaryDirectories.splice(0).map(path => removeFolder(path)));
});

async function temporaryDatabase(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "rerail-bootstrap-"));
  temporaryDirectories.push(root);
  return join(root, ".rerail", "rerail.sqlite");
}

function codeRule(id: string, revision = 1, message = "No print"): CodeRule {
  return codeRuleSchema.parse({
    clauses: [
      {
        id: `${id}:check`,
        violation: { anchor: "witness.span", code: "FORBIDDEN_PRINT", message },
        forbid: { regex: { pattern: "\\bprint\\(", source: "file.content" } },
      },
    ],
    format: "rerail.policy/v1",
    id,
    revision,
    mode: "block",
  });
}

describe("pack rule documents", () => {
  it("reads each pack's rules/ in pack order and by file name, ignoring non-JSON files and a pack without rules/, and rejects a duplicate id", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-pack-documents-"));
    temporaryDirectories.push(root);
    const write = async (path: string, id: string): Promise<void> => {
      await mkdir(dirname(join(root, path)), { recursive: true });
      await writeFile(join(root, path), JSON.stringify(codeRule(id)));
    };
    await write("packs/zeta/rules/a.json", "zeta:a");
    await write("packs/alpha/rules/b.json", "alpha:b");
    await write("packs/alpha/rules/a.json", "alpha:a");
    await writeFile(join(root, "packs", "alpha", "rules", "README.md"), "# alpha pack\n");
    await writeFile(join(root, "packs", "alpha", "rules", ".DS_Store"), "\u0000\u0001binary");
    const packs = [join(root, "packs", "alpha"), join(root, "packs", "absent"), join(root, "packs", "zeta")];
    expect(loadPackRuleDocuments(packs).map(document => document.rule.id)).toEqual([
      "alpha:a",
      "alpha:b",
      "zeta:a",
    ]);

    await write("packs/zeta/rules/b.json", "alpha:a");
    expect(() => loadPackRuleDocuments(packs)).toThrow(/Duplicate rule id: alpha:a/u);
  });
});

describe("database schema", () => {
  it("creates and stamps a fresh database with the current schema version", async () => {
    const path = await temporaryDatabase();
    openRerailDatabase(path).$client.close();
    const stamped = new Database(path, { readonly: true });
    expect(stamped.pragma("user_version", { simple: true })).toBe(RERAIL_SCHEMA_VERSION);
    expect(stamped.prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'audit_result_pages'").get()).toEqual({
      name: "audit_result_pages",
    });
    stamped.close();
  });

  it("refuses a database written by a newer Rerail and leaves its stamp alone", async () => {
    const path = await temporaryDatabase();
    openRerailDatabase(path).$client.close();
    const newer = new Database(path);
    newer.exec(`PRAGMA user_version = ${RERAIL_SCHEMA_VERSION + 1}`);
    newer.close();

    expect(() => openRerailDatabase(path)).toThrow("written by a newer Rerail");
    const reopened = new Database(path, { readonly: true });
    expect(reopened.pragma("user_version", { simple: true })).toBe(RERAIL_SCHEMA_VERSION + 1);
    reopened.close();
  });

  // contract: any number of processes may create the same database at once; every one succeeds and the file
  // ends stamped and in WAL. The WAL switch races (SQLite skips the busy handler on the deadlock-avoidance
  // path), so this runs enough rounds that a missing wait cannot slip through by luck. Eight processes each load Rerail
  // once, then open a new file each round, all at once, on the round's path written to their stdin: the opens start
  // together, not as each process happens to finish loading, and loading eight processes instead of one per open keeps
  // the test short. Without the wait, 17 to 43 rounds in a hundred have an open fail, so 48 rounds leave about a 0.01%
  // chance of a false pass at the lowest of those rates.
  it("creates one database when many processes open it at the same time", async () => {
    const opener = `
      import { createInterface } from "node:readline";
      import { openRerailDatabase } from ${JSON.stringify(pathToFileURL(resolve("dist/engine/storage/database.js")).href)};
      process.stdout.write("ready\\n");
      for await (const path of createInterface({ input: process.stdin })) {
        try {
          openRerailDatabase(path).$client.close();
          process.stdout.write("opened\\n");
        } catch (error) {
          process.stdout.write(JSON.stringify(error instanceof Error ? error.stack : String(error)) + "\\n");
        }
      }
    `;
    const openers = Array.from({ length: 8 }, () => {
      const child = spawn(process.execPath, ["--input-type=module", "-e", opener], { stdio: ["pipe", "pipe", "pipe"] });
      let stderr = "";
      child.stderr.on("data", chunk => { stderr += String(chunk); });
      const exited = once(child, "close").then(([code]) => ({ code: code as number | null, stderr }));
      const lines = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
      const next = async (): Promise<string> => {
        const line = await lines.next();
        if (line.done === true) throw new Error(`an opener exited: ${(await exited).stderr}`);
        return line.value;
      };
      return { child, exited, next };
    });
    try {
      expect(await Promise.all(openers.map(async ({ next }) => await next()))).toEqual(Array.from({ length: 8 }, () => "ready"));
      for (let round = 0; round < 48; round += 1) {
        const path = await temporaryDatabase();
        await mkdir(dirname(path), { recursive: true });
        for (const { child } of openers) child.stdin.write(`${path}\n`);
        expect(await Promise.all(openers.map(async ({ next }) => await next()))).toEqual(Array.from({ length: 8 }, () => "opened"));
        const created = new Database(path, { readonly: true });
        expect(created.pragma("journal_mode", { simple: true })).toBe("wal");
        expect(created.pragma("user_version", { simple: true })).toBe(RERAIL_SCHEMA_VERSION);
        expect(created.prepare("SELECT count(*) AS tables FROM sqlite_master WHERE type = 'table' AND name = 'library_rules'").get()).toEqual({ tables: 1 });
        created.close();
      }
    } finally {
      for (const { child } of openers) child.stdin.end();
    }
    const ended = await Promise.all(openers.map(async ({ exited }) => await exited));
    expect(ended.map(result => result.stderr).join("")).toBe("");
    expect(ended.map(result => result.code)).toEqual(Array.from({ length: 8 }, () => 0));
  }, 60_000);
});

describe("rules dump", () => {
  // Self-review round 5: a later Rerail may store a setting that sets only fields this one does not know; exporting it
  // with on and mode both null made this version's own import refuse the dump.
  it("leaves out a setting that sets neither on nor mode, so the dump imports", async () => {
    const path = await temporaryDatabase();
    const source = openRerailDatabase(path);
    let dump: unknown;
    try {
      source.$client.exec("INSERT INTO repositories (repository_key, display_name, created_at, updated_at) VALUES ('repo', 'repo', 0, 0)");
      const insert = source.$client.prepare(
        "INSERT INTO rule_settings (owner_kind, owner_id, folder, target_kind, target_id, \"on\", mode, updated_at) VALUES ('repository', 'repo', ?, 'pack', 'lint', ?, NULL, 0)",
      );
      insert.run("", 0);
      // The later version's table allows it; this one's CHECK does not.
      source.$client.pragma("ignore_check_constraints = ON");
      insert.run("web", null);
      source.$client.pragma("ignore_check_constraints = OFF");
      dump = JSON.parse(JSON.stringify(exportRulesDump(source)));
    } finally {
      source.$client.close();
    }
    expect((dump as RulesDump).repositories[0]?.settings).toEqual([{ folder: "", targetKind: "pack", targetId: "lint", on: false, mode: null }]);

    const target = openRerailDatabase(await temporaryDatabase());
    try {
      expect(importRulesDump(target, testBundle(), dump)).toEqual({
        library: 0, repositories: 1, onBlock: [], repositoryRules: { written: [], keptExisting: [], onThisComputer: [], refused: [] },
      });
      expect(exportRulesDump(target).repositories[0]?.settings).toEqual([{ folder: "", targetKind: "pack", targetId: "lint", on: false, mode: null }]);
    } finally {
      target.$client.close();
    }
  });

  it("refuses to export a setting whose stored options are no JSON, and names it", async () => {
    const source = openRerailDatabase(await temporaryDatabase());
    const log = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    try {
      source.$client.exec("INSERT INTO repositories (repository_key, display_name, created_at, updated_at) VALUES ('repo', 'repo', 0, 0)");
      // The closing brace gone, as a damaged file or a hand edit leaves it.
      source.$client.exec(`INSERT INTO rule_settings (owner_kind, owner_id, folder, target_kind, target_id, config_json, updated_at)
        VALUES ('repository', 'repo', '', 'rule', 'no-console', '{"word":"alert"', 0)`);
      expect(() => exportRulesDump(source)).toThrow(/^cannot export 1 rule setting\(s\) whose stored options are no JSON object$/u);
      expect(log.mock.calls.map(([line]) => String(line))).toEqual([
        expect.stringMatching(/^rerail: .+: the rule setting of no-console by repository repo at folder "" reads with no options, .+ the config_json of its row is no JSON object/u),
      ]);
    } finally {
      log.mockRestore();
      source.$client.close();
    }
  });

  it("keeps a setting the lint config gave as the lint config's through export and import, and a person's as theirs", async () => {
    const source = openRerailDatabase(await temporaryDatabase());
    let dump: unknown;
    try {
      source.$client.exec("INSERT INTO repositories (repository_key, display_name, created_at, updated_at) VALUES ('repo', 'repo', 0, 0)");
      source.$client.exec(`INSERT INTO rule_settings (owner_kind, owner_id, folder, target_kind, target_id, "on", origin, updated_at) VALUES
        ('repository', 'repo', '', 'rule', 'calibrated', 0, 'lint-config', 0), ('repository', 'repo', '', 'rule', 'mine', 1, NULL, 0)`);
      dump = JSON.parse(JSON.stringify(exportRulesDump(source)));
    } finally {
      source.$client.close();
    }
    const target = openRerailDatabase(await temporaryDatabase());
    try {
      importRulesDump(target, testBundle(), dump);
      expect(target.$client.prepare("SELECT target_id, origin FROM rule_settings ORDER BY target_id").all()).toEqual([
        { target_id: "calibrated", origin: "lint-config" },
        { target_id: "mine", origin: null },
      ]);
    } finally {
      target.$client.close();
    }
  });

  it("keeps a rule a coding agent wrote as the agent's through export and import, and a person's as theirs", async () => {
    const source = openRerailDatabase(await temporaryDatabase());
    let dump: unknown;
    try {
      writeLibraryRule(source, testBundle(), { kind: "code", rule: codeRule("acme:by-agent") }, { changedByAgent: true });
      writeLibraryRule(source, testBundle(), { kind: "code", rule: codeRule("acme:by-person") });
      dump = JSON.parse(JSON.stringify(exportRulesDump(source)));
    } finally {
      source.$client.close();
    }
    const target = openRerailDatabase(await temporaryDatabase());
    try {
      importRulesDump(target, testBundle(), dump);
      expect(["acme:by-agent", "acme:by-person"].map(id => getLibraryRule(target, id)?.changedByAgent)).toEqual([true, false]);
    } finally {
      target.$client.close();
    }
  });

  describe("with RERAIL_EXPERIMENTAL_PERSONAL_RULES=1", () => {
    let priorPersonalEnv: string | undefined;

    beforeEach(() => {
      priorPersonalEnv = process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES;
      process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES = "1";
    });

    afterEach(() => {
      if (priorPersonalEnv === undefined) delete process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES;
      else process.env.RERAIL_EXPERIMENTAL_PERSONAL_RULES = priorPersonalEnv;
    });

    it("allows re-importing an existing personal .rerail rule with updated helper (B4) and refuses on-this-computer helper clashes before writing (F18)", async () => {
    const dbPath = await temporaryDatabase();
    const home = dirname(dbPath);
    const db = openRerailDatabase(dbPath);
    const lib1 = '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name).\n';
    const lib2 = '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name), name != "ok".\n';
    const makeSource = (id: string) => [
      `.policy "${id}" revision 1`,
      `.description "Rule ${id}"`,
      ".language python",
      ".mode steer",
      '#include "lib/shared.rerail"',
      '.violation P(at: node) code "P1" "No print."',
      'P(c) :- named_call(c, "print").',
      "",
    ].join("\n");
    try {
      const readExisting = readCreatedRerailRule(createdRulesDirectory(db.$client.name), {
        id: "local:existing-rr",
        source: makeSource("local:existing-rr"),
        files: { "lib/shared.rerail": lib1 },
      });
      if (!readExisting.ok) throw new Error(readExisting.reason);
      writePersonalRuleFile(home, { kind: "rerail", rule: readExisting.rule }, { repositories: ["*"] });

      // Dump updates local:existing-rr's helper to lib2 AND includes an on-this-computer repo rule with conflicting lib1.
      const dump = {
        version: 2,
        exportedAt: new Date(0).toISOString(),
        library: [{
          kind: "code",
          written: "rerail",
          rule: { id: "local:existing-rr", source: makeSource("local:existing-rr"), files: { "lib/shared.rerail": lib2 } },
          revision: 1,
          copiedFromRuleId: null,
          createdAt: 1,
          updatedAt: 2,
        }],
        repositories: [{
          repositoryKey: "remote:github.com/acme/no-checkout-here",
          displayName: "no-checkout-here",
          aliases: [],
          configuredAt: 1,
          attachments: [],
          settings: [],
          rules: [{
            ruleId: "repo:clashing-helper",
            fileName: "clashing-helper.rerail",
            document: {
              kind: "rerail",
              stored: { id: "repo:clashing-helper", source: makeSource("repo:clashing-helper"), files: { "lib/shared.rerail": lib1 } },
            },
          }],
        }],
      };

      const report = importRulesDump(db, testBundle(), dump);
      expect(report.library).toBe(1);
      expect(report.repositoryRules.onThisComputer).toEqual([]);
      expect(report.repositoryRules.refused).toEqual([
        expect.objectContaining({
          ruleId: "repo:clashing-helper",
          reason: expect.stringContaining("lib/shared.rerail"),
        }),
      ]);
      expect(loadPersonalCatalog(home).rules.has("local:existing-rr")).toBe(true);
      expect(readFileSync(join(personalRulesDirectory(home), "lib", "shared.rerail"), "utf8")).toBe(lib2);
    } finally {
      db.$client.close();
    }
  }, 30_000);

  it("updates a shared helper file cleanly when a dump replaces both personal .rerail rules that include it (B5)", async () => {
    const dbPath = await temporaryDatabase();
    const home = dirname(dbPath);
    const db = openRerailDatabase(dbPath);
    const lib1 = '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name).\n';
    const lib2 = '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name), name != "allowed".\n';
    const makeSource = (id: string, fn: string) => [
      `.policy "${id}" revision 1`,
      `.description "Rule ${id}"`,
      ".language python",
      ".mode steer",
      '#include "lib/shared.rerail"',
      `.violation P(at: node) code "P1" "No ${fn}."`,
      `P(c) :- named_call(c, "${fn}").`,
      "",
    ].join("\n");
    try {
      for (const [id, fn] of [["local:shared-a", "print"], ["local:shared-b", "eval"]] as const) {
        const read = readCreatedRerailRule(createdRulesDirectory(db.$client.name), {
          id,
          source: makeSource(id, fn),
          files: { "lib/shared.rerail": lib1 },
        });
        if (!read.ok) throw new Error(read.reason);
        writePersonalRuleFile(home, { kind: "rerail", rule: read.rule }, { repositories: ["*"] });
      }

      const dump = {
        version: 1,
        exportedAt: new Date(0).toISOString(),
        library: [
          {
            kind: "code",
            written: "rerail",
            rule: { id: "local:shared-a", source: makeSource("local:shared-a", "print"), files: { "lib/shared.rerail": lib2 } },
            revision: 1,
            copiedFromRuleId: null,
            createdAt: 1,
            updatedAt: 2,
          },
          {
            kind: "code",
            written: "rerail",
            rule: { id: "local:shared-b", source: makeSource("local:shared-b", "eval"), files: { "lib/shared.rerail": lib2 } },
            revision: 1,
            copiedFromRuleId: null,
            createdAt: 1,
            updatedAt: 2,
          },
        ],
        repositories: [],
      };

      const report = importRulesDump(db, testBundle(), dump);
      expect(report.library).toBe(2);
      expect(readFileSync(join(personalRulesDirectory(home), "lib", "shared.rerail"), "utf8")).toBe(lib2);
      const personal = loadPersonalCatalog(home);
      expect([...personal.rules.keys()].sort()).toEqual(["local:shared-a", "local:shared-b"]);
    } finally {
      db.$client.close();
    }
  }, 30_000);

  it("rolls back earlier rule and shared helper writes when a later rule in the same import batch fails (F22)", async () => {
    const dbPath = await temporaryDatabase();
    const home = dirname(dbPath);
    const db = openRerailDatabase(dbPath);
    const lib1 = '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name).\n';
    const lib2 = '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name), name != "allowed".\n';
    const extraLib = '.decl extra_call(n: node)\nextra_call(n) :- kind(n, "call").\n';
    const makeSource = (id: string, fn: string, extraInclude = false, mode: "steer" | "log" = "steer") => [
      `.policy "${id}" revision 1`,
      `.description "Rule ${id}"`,
      ".language python",
      `.mode ${mode}`,
      '#include "lib/shared.rerail"',
      ...(extraInclude ? ['#include "blocked/extra.rerail"'] : []),
      `.violation P(at: node) code "P1" "No ${fn}."`,
      `P(c) :- named_call(c, "${fn}").`,
      "",
    ].join("\n");
    try {
      const writtenById = new Map<string, string>();
      for (const [id, fn] of [["local:batch-a", "print"], ["local:batch-b", "eval"]] as const) {
        const read = readCreatedRerailRule(createdRulesDirectory(db.$client.name), {
          id,
          source: makeSource(id, fn),
          files: { "lib/shared.rerail": lib1 },
        });
        if (!read.ok) throw new Error(read.reason);
        const written = writePersonalRuleFile(home, { kind: "rerail", rule: read.rule }, {
          repositories: ["remote:github.com/acme/original"],
        });
        writtenById.set(id, written.filePath);
      }
      const ruleAPath = writtenById.get("local:batch-a")!;
      const ruleBPath = writtenById.get("local:batch-b")!;
      const ruleABefore = readFileSync(ruleAPath, "utf8");
      const ruleBBefore = readFileSync(ruleBPath, "utf8");
      const configBefore = readFileSync(personalConfigPath(home), "utf8");

      // Place a regular file at `$RERAIL_HOME/rules/blocked` (no .json/.rerail extension so the catalog ignores it).
      // When batch-b tries to create helper `blocked/extra.rerail`, mkdirSync fails deterministically AFTER batch-a
      // has already overwritten `lib/shared.rerail` with lib2 and updated `batch-a.rerail` + `config.json`.
      writeFileSync(join(personalRulesDirectory(home), "blocked"), "blocker", "utf8");

      const dump = {
        version: 1,
        exportedAt: new Date(0).toISOString(),
        library: [
          {
            kind: "code",
            written: "rerail",
            rule: { id: "local:batch-a", source: makeSource("local:batch-a", "print", false, "log"), files: { "lib/shared.rerail": lib2 } },
            revision: 1,
            copiedFromRuleId: null,
            createdAt: 1,
            updatedAt: 2,
          },
          {
            kind: "code",
            written: "rerail",
            rule: {
              id: "local:batch-b",
              source: makeSource("local:batch-b", "eval", true, "log"),
              files: { "lib/shared.rerail": lib2, "blocked/extra.rerail": extraLib },
            },
            revision: 1,
            copiedFromRuleId: null,
            createdAt: 1,
            updatedAt: 2,
          },
        ],
        repositories: [],
        personal: { defaultLocation: "personal" as const },
      };

      expect(() => importRulesDump(db, testBundle(), dump)).toThrow();

      // Batch rollback must restore lib/shared.rerail, batch-a, batch-b, and config.json to their exact pre-batch state.
      expect(readFileSync(join(personalRulesDirectory(home), "lib", "shared.rerail"), "utf8")).toBe(lib1);
      expect(readFileSync(ruleAPath, "utf8")).toBe(ruleABefore);
      expect(readFileSync(ruleBPath, "utf8")).toBe(ruleBBefore);
      expect(readFileSync(personalConfigPath(home), "utf8")).toBe(configBefore);
      expect(existsSync(join(personalRulesDirectory(home), "blocked", "extra.rerail"))).toBe(false);
    } finally {
      db.$client.close();
    }
  }, 30_000);
  });
});
