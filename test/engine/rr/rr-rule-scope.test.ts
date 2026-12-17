import { describe, expect, it } from "vitest";
import type { RerailRule } from "../../../src/engine/catalog/rerail-rules/rerail-rule.js";
import type { RuleDocument } from "../../../src/engine/catalog/rule-store.js";
import type { RerailRuleEntry, RerailRunDocument } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { codeRuleDialectForPath, languageOfPath } from "../../../src/engine/code-rule/code-rule-languages.js";
import { compileRuleTakes, languagesInScope, ruleLanguages, takes } from "../../../src/engine/rr/rr-rule-scope.js";

/** A Python rule on everywhere, with the scope the engine's describe reports for it, and `parts`: its other documents. */
function rule(scope: Partial<RerailRunDocument["scope"]>, parts: readonly RerailRunDocument[] = []): RerailRuleEntry {
  return {
    id: "rr-scoped",
    documents: [{ path: "/packs/rr/rules/rr-scoped.rerail", scope: { include: [], exclude: [], text: [], ...scope }, language: "python" }, ...parts],
    placement: [{ folder: "", mode: "steer" }],
    files: [],
    config: null,
    provenance: {
      ruleId: "rr-scoped", revision: 1, payloadHash: "hash", source: { kind: "pack", id: "rr", packId: "rr" },
      repositoryKey: "repository", checkoutPath: "/repo", placement: [],
    },
  };
}

describe("which writes a .rerail rule takes, by its .scope", () => {
  it("takes no test file with .scope tests false, which the engine reports as exclude globs, at the top or nested", () => {
    const noTests = rule({ exclude: ["**/test/**", "**/tests/**", "test/**", "tests/**"] });
    expect(takes(noTests, "shop/tests/test_views.py")).toBe(false);
    expect(takes(noTests, "tests/test_views.py")).toBe(false);
    expect(takes(noTests, "shop/views.py")).toBe(true);
  });

  it("takes the files its .scope include globs match, and none an exclude glob matches", () => {
    const scoped = rule({ include: ["**/*.py"], exclude: ["migrations/**"] });
    expect(takes(scoped, "shop/views.py")).toBe(true);
    expect(takes(scoped, "migrations/0001_initial.py")).toBe(false);
  });

  it("takes files of another kind its .scope text globs read as text, never a hidden one, and only in scope", () => {
    const templates = rule({ include: ["shop/**"], text: ["**/*.html"] });
    expect(takes(templates, "shop/templates/home.html")).toBe(true);
    expect(takes(templates, "shop/templates/.draft.html")).toBe(false);
    expect(takes(templates, "docs/index.html")).toBe(false);
    expect(takes(templates, "shop/notes.md")).toBe(false);
  });

  it("takes a file any of its documents takes, each by its own language and scope (decision 0721)", () => {
    const php = { path: "/packs/rr/rules/rr-scoped.php.rerail", scope: { include: ["app/**/*.php"], exclude: [], text: [] }, language: "php" };
    const shell = { path: "/packs/rr/rules/rr-scoped.shell.rerail", scope: { include: ["bin/**/*.sh"], exclude: [], text: ["bin/**/*.sh"] }, language: null };
    const several = rule({ include: ["app/**/*.py"] }, [php, shell]);
    expect(takes(several, "app/views.py")).toBe(true);
    expect(takes(several, "app/views.php")).toBe(true);
    expect(takes(several, "bin/regen.sh")).toBe(true);
    expect(takes(several, "bin/views.py")).toBe(false);
    expect(takes(several, "lib/views.php")).toBe(false);
  });

  it("matches compileRuleTakes identically to takes across deduplicated, nested-placement, multi-language, and text scopes", () => {
    const duplicateTsRules = Array.from({ length: 120 }, (_, i) => ({
      ...rule({ include: ["**/*.{ts,tsx}"], exclude: ["**/dist/**", "**/*.d.ts"] }),
      id: `ts-rule-${i}`,
      documents: [{
        path: `/packs/ts/rules/ts-rule-${i}.rerail`,
        scope: { include: ["**/*.{ts,tsx}"], exclude: ["**/dist/**", "**/*.d.ts"], text: [] },
        language: "typescript",
      }],
    }));
    const nestedOff: RerailRuleEntry = {
      ...rule({ include: ["**/*.py"], exclude: ["**/tests/**"] }),
      id: "py-nested-off",
      placement: [{ folder: "", mode: "steer" }, { folder: "vendor", mode: null }],
    };
    const offEverywhere: RerailRuleEntry = {
      ...rule({}),
      id: "py-off",
      placement: [{ folder: "", mode: null }],
    };
    const textOnly: RerailRuleEntry = {
      ...rule({ include: ["templates/**"], text: ["**/*.html"] }),
      id: "html-text",
    };
    const untyped: RerailRuleEntry = {
      ...rule({}),
      id: "untyped-dockerfile",
      documents: [{
        path: "/packs/ops/rules/docker.rerail",
        scope: { include: ["**/Dockerfile"], exclude: ["archive/**"], text: [] },
        language: null,
      }],
    };
    const rules = [...duplicateTsRules, nestedOff, offEverywhere, textOnly, untyped];
    const compiled = compileRuleTakes(rules);
    const activeCompiled = compileRuleTakes(rules.filter(rule => rule.placement.some(entry => entry.mode !== null)));
    const paths = [
      "src/app.ts",
      "src/Component.tsx",
      "src/types.d.ts",
      "dist/app.ts",
      "src/main.py",
      "src/tests/test_main.py",
      "vendor/lib.py",
      "templates/index.html",
      "templates/.hidden.html",
      "docs/index.html",
      "deploy/Dockerfile",
      "archive/Dockerfile",
      "README.md",
      "Cargo.toml",
      ".ts",
      "Makefile",
      "SRC/UPPER.TS",
    ];
    for (const path of paths) {
      const expected = rules.some(entry => takes(entry, path));
      expect(compiled(path), `compiled mismatch for ${path}`).toBe(expected);
      expect(activeCompiled(path), `activeCompiled mismatch for ${path}`).toBe(expected);
    }
  });

  it("routes dialects and suffixes identically for multi-dot, uppercase, dotfile, and extensionless paths", () => {
    const custom = new Map([
      [".blade.php", "blade"],
      [".php", "php"],
      [".ts", "ts"],
    ]);
    expect(languageOfPath(custom, "views/home.blade.php")).toBe("blade");
    expect(languageOfPath(custom, "views/HOME.BLADE.PHP")).toBe("blade");
    expect(languageOfPath(custom, "src/index.php")).toBe("php");
    expect(languageOfPath(custom, ".php")).toBeUndefined();
    expect(languageOfPath(custom, "Makefile")).toBeUndefined();
    expect(codeRuleDialectForPath("src/app.TSX")).toBe("tsx");
    expect(codeRuleDialectForPath("src/.ts")).toBeUndefined();
    expect(codeRuleDialectForPath("README.md")).toBe("markdown");
    expect(codeRuleDialectForPath("data.bin")).toBeUndefined();
  });
});

/** A document of `language` with `include` (and `exclude`, `text`) as its scope. */
const scoped = (language: string | null, include: string[], more: Partial<RerailRunDocument["scope"]> = {}) =>
  ({ language, scope: { include, exclude: [], text: [], ...more } });

describe("the languages whose files a rule reads, as its .language and .scope select them", () => {
  it.each([
    ["a TypeScript rule over every file reads TypeScript and JavaScript files (runsOn)", scoped("typescript", []), ["typescript", "javascript"]],
    ["a TypeScript rule over .ts files", scoped("typescript", ["src/**/*.ts"]), ["typescript"]],
    ["a TypeScript rule over .js files", scoped("typescript", ["**/*.js", "**/*.mjs"]), ["javascript"]],
    ["braces alternate", scoped("typescript", ["**/*.{tsx,jsx}"]), ["typescript", "javascript"]],
    ["a name pattern before the suffix", scoped("typescript", ["**/*.test.*"]), ["typescript", "javascript"]],
    ["a folder glob with no suffix", scoped("python", ["app/**"]), ["python"]],
    ["the longest suffix routes a file: .blade.php is Blade's, not PHP's", scoped("php", []), ["php"]],
    ["a glob ending in .php takes Blade's .blade.php files for a Blade rule", scoped("blade", ["**/*.php"]), ["blade"]],
    ["an exclude glob that takes every file it would read leaves none", scoped("typescript", ["**/*.ts"], { exclude: ["**/*.ts"] }), []],
    ["an exclude of the top folder's files leaves the files in folders below", scoped("typescript", ["**/*.ts"], { exclude: ["*.ts"] }), ["typescript"]],
    ["an exclude of a folder's own files leaves the files in its subfolders", scoped("typescript", ["src/**/*.ts"], { exclude: ["src/*.ts"] }), ["typescript"]],
    ["a suffix another language owns is none of the rule's", scoped("python", ["**/*.ts"]), []],
    ["files read only as text make no language", scoped("python", [".github/workflows/**/*.yml"], { text: [".github/workflows/**/*.yml"] }), []],
    ["a rule of no language counts for the languages its globs take", scoped(null, ["**/*.py", "**/*.sql"]), ["python", "sql"]],
    ["a rule of no language over every file counts for none", scoped(null, []), []],
    ["a rule of no language over a folder counts for no guest language", scoped(null, ["src/**"]), expect.not.arrayContaining(["eslint-directive", "python-format"])],
    ["a guest language's rule reads the files it is read inside", scoped("eslint-directive", ["**/*.ts"]), ["typescript"]],
    ["a Python format string rule reads Python files", scoped("python-format", []), ["python"]],
  ])("%s", (_name, document, languages) => {
    expect(languagesInScope(document)).toEqual(languages);
  });

  it("joins a .rerail rule's documents, its parts too, each language once", () => {
    const rule = { ...scoped("python", ["**/*.py"]), toolCalls: false, parts: [scoped("php", ["app/**/*.php"]), scoped("python", [])] } as unknown as RerailRule;
    expect(ruleLanguages({ kind: "rerail", rule })).toEqual(["python", "php"]);
  });

  it("gives a rule that reads tool calls, and a conversation rule, no language", () => {
    const toolCalls = { ...scoped("python", []), toolCalls: true, parts: [] } as unknown as RerailRule;
    expect(ruleLanguages({ kind: "rerail", rule: toolCalls })).toEqual([]);
    expect(ruleLanguages({ kind: "conversation", rule: {} } as RuleDocument)).toEqual([]);
  });

  it("reads a JSON code rule's languages from its queries, with the rule's scope", () => {
    const code = (clauses: unknown[], include: string[]) =>
      ({ kind: "code", rule: { format: "rerail.policy/v1", id: "json-rule", revision: 1, mode: "steer", scope: { include, exclude: [] }, clauses } }) as unknown as RuleDocument;
    expect(ruleLanguages(code([{ ast: { language: "typescript", rule: { kind: "call_expression" } } }], ["web/**/*.tsx"]))).toEqual(["typescript"]);
    expect(ruleLanguages(code([{ regex: { pattern: "TODO" } }], ["**/*.rs"]))).toEqual(["rust"]);
  });
});
