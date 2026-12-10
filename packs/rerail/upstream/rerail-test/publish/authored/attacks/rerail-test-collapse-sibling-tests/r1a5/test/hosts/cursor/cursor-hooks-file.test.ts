import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { writeCursorHooks } from "../../../src/hosts/cursor/index.js";

const posixOnly = it.skipIf(process.platform === "win32");

describe("writeCursorHooks keeps the checkout's own hooks", () => {
  posixOnly("beside an empty hooks list", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-cursor-hooks-"));
    try {
      await writeFile(join(root, ".cursor", "hooks.json"), JSON.stringify({ version: 1, hooks: {} }));
      const result = await writeCursorHooks(root);
      const written = JSON.parse(await readFile(join(root, ".cursor", "hooks.json"), "utf8"));
      expect(result.changed).toBe(true);
      expect(written.hooks.beforeShellExecution).toEqual([{ command: "rerail hook cursor" }]);
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });

  posixOnly("beside a hook of its own on the same event", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-cursor-hooks-"));
    try {
      await writeFile(join(root, ".cursor", "hooks.json"), JSON.stringify({ version: 1, hooks: { beforeShellExecution: [{ command: "./audit.sh" }] } }));
      const result = await writeCursorHooks(root);
      const written = JSON.parse(await readFile(join(root, ".cursor", "hooks.json"), "utf8"));
      expect(result.changed).toBe(true);
      expect(written.hooks.beforeShellExecution).toEqual([{ command: "./audit.sh" }, { command: "rerail hook cursor" }]);
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });

  posixOnly("beside a hook of its own on another event", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-cursor-hooks-"));
    try {
      await writeFile(join(root, ".cursor", "hooks.json"), JSON.stringify({ version: 1, hooks: { stop: [{ command: "./notify.sh" }] } }));
      const result = await writeCursorHooks(root);
      const written = JSON.parse(await readFile(join(root, ".cursor", "hooks.json"), "utf8"));
      expect(result.changed).toBe(true);
      expect(written.hooks.stop).toEqual([{ command: "./notify.sh" }]);
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });
});
