import { describe, expect, it } from "vitest";
import { checkRepositoryFile } from "../../src/runtime/index.js";
import { setUpTestRepository } from "../support/repository-rules.js";
import { codeRule, temporaryDirectory } from "../support/rule-configuration-builders.js";

describe("repository rules", () => {
  it("steers on a function over the complexity ceiling", async () => {
    const root = await temporaryDirectory();
    setUpTestRepository(root, {
      library: [{ kind: "code" as const, rule: codeRule("complexity-cyclomatic-python") }],
    });
    const result = await checkRepositoryFile(root, "src/app/score.py");
    expect(result.ruleIds).toEqual(["complexity-cyclomatic-python"]);
  });

  it("steers on a bare except", async () => {
    const root = await temporaryDirectory();
    setUpTestRepository(root, {
      library: [{ kind: "code" as const, rule: codeRule("python-bare-except") }],
    });
    const result = await checkRepositoryFile(root, "src/app/worker.py");
    expect(result.ruleIds).toEqual(["python-bare-except"]);
  });
});
