import { describe, expect, it } from "vitest";
import type { RerailRuleEntry, RerailRunDocument } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { codeRuleDialectForPath, languageOfPath } from "../../../src/engine/code-rule/code-rule-languages.js";
import { compileRuleTakes, takes } from "../../../src/engine/rr/rr-rule-scope.js";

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
    const activeCompiled = compileRuleTakes(rules, { activeOnly: true });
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
