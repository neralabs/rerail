import { describe, expect, it } from "vitest";
import { setUpTestRepository } from "../test/support/repository-rules.js";
import { startTestRepository } from "../test/support/started-repository.js";
import { removeFolder } from "../test/support/platform/remove-folder.js";
import { codeRule, temporaryDirectory } from "../test/support/rule-configuration-builders.js";
import { rerailStatus } from "./support/status.js";

describe("rerail status", () => {
  it("lists a started repository's code rule", async () => {
    const root = await temporaryDirectory();
    setUpTestRepository(root, {
      library: [{ kind: "code" as const, rule: codeRule("no-console") }],
    });
    startTestRepository(root);
    try {
      expect(await rerailStatus(root)).toContain("no-console");
    } finally {
      await removeFolder(root);
    }
  });

  it("lists a rule added in log mode", async () => {
    const root = await temporaryDirectory();
    setUpTestRepository(root, {
      library: [{ kind: "code" as const, rule: codeRule("no-debugger", { mode: "log" }) }],
    });
    startTestRepository(root);
    try {
      expect(await rerailStatus(root)).toContain("no-debugger (log)");
    } finally {
      await removeFolder(root);
    }
  });
});
