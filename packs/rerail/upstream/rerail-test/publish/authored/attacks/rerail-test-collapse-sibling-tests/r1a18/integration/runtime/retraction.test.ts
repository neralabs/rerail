import { describe, expect, it } from "vitest";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fixture, rootDirectory, settled } from "./runtime-helpers.js";

describe("generated edits", () => {
  it("reports a violation an edit adds", async () => {
    const root = await rootDirectory();
    const { deliveries, enforcer } = await fixture(root);
    try {
      await enforcer.openWorkspace("adds");
      await writeFile(join(root, "api", "route.py"), "print('bad')\n");
      await enforcer.auditGeneratedEdits("adds", {
        revision: 1, checkpoints: ["edit"],
        edits: [{ path: "api/route.py", language: "python", generatedText: "print('bad')\n" }],
      });
      const result = await settled(enforcer);
      expect(result.violations).toHaveLength(1);
      expect(deliveries).toHaveLength(1);
    } finally {
      await enforcer.close();
    }
  });

  it("retracts a violation once a later edit fixes it, and steers no more", async () => {
    const root = await rootDirectory();
    const { deliveries, enforcer } = await fixture(root);
    try {
      await enforcer.openWorkspace("retracts");
      await writeFile(join(root, "api", "route.py"), "print('bad')\n");
      await enforcer.auditGeneratedEdits("retracts", {
        revision: 1, checkpoints: ["edit"],
        edits: [{ path: "api/route.py", language: "python", generatedText: "print('bad')\n" }],
      });
      const result = await settled(enforcer);
      expect(result.violations).toHaveLength(1);
      await writeFile(join(root, "api", "route.py"), "value = 1\n");
      await enforcer.auditGeneratedEdits("retracts", {
        revision: 2, checkpoints: ["edit"],
        edits: [{ path: "api/route.py", language: "python", previousText: "print('bad')\n", generatedText: "value = 1\n" }],
      });
      expect((await settled(enforcer)).violations).toEqual([]);
      expect(deliveries).toHaveLength(1);
    } finally {
      await enforcer.close();
    }
  });
});
