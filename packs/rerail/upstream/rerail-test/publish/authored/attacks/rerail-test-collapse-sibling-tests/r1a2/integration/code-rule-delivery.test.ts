import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { fixture, rootDirectory, settled } from "./support/code-rule-fixture.js";

describe("Rerail code rule delivery", () => {
  it("records repository audits and only delivers them in steer mode", async () => {
    const root = await rootDirectory();
    await writeFile(join(root, "api", "existing.py"), "print('existing')\n");
    const { deliveries, enforcer } = await fixture(root);
    try {
      await enforcer.openWorkspace("diagnostic");
      await enforcer.audit("diagnostic", { scope: "repository", mode: "log" });
      expect(deliveries).toEqual([]);
      await enforcer.audit("diagnostic", { scope: "repository", mode: "steer" });
      expect(deliveries).toHaveLength(1);
    } finally {
      await enforcer.close();
    }
  });

  it("drops the violation of a file that a generated edit deletes, and delivers nothing for it", async () => {
    const root = await rootDirectory();
    await writeFile(join(root, "api", "generated.py"), "print('bad')\n");
    const { deliveries, enforcer } = await fixture(root);
    try {
      await enforcer.openWorkspace("deletion");
      await enforcer.auditGeneratedEdits("deletion", {
        revision: 1,
        checkpoints: ["edit"],
        edits: [{ path: "api/generated.py", language: "python", previousText: "print('bad')\n", deleted: true }],
      });
      expect((await settled(enforcer)).violations).toEqual([]);
      expect(deliveries).toHaveLength(0);
    } finally {
      await enforcer.close();
    }
  });
});
