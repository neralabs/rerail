import { existsSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it } from "vitest";
import { startWatch } from "../../../src/engine/code-rule/tree-watch.js";

const sleep = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));

/** Polls until `check` holds, failing once ten seconds have gone by. */
async function until(check: () => boolean): Promise<void> {
  const started = Date.now();
  const poll = async (): Promise<void> => {
    if (check()) return;
    if (Date.now() - started > 10_000) throw new Error("not ready within 10 s");
    await sleep(20);
    return poll();
  };
  return poll();
}

it("writes its ready marker once it watches the tree", async () => {
  const root = mkdtempSync(join(tmpdir(), "rerail-watch-"));
  writeFileSync(join(root, "a.ts"), "export {};\n");
  const watch = startWatch(root);
  try {
    await until(() => existsSync(join(root, ".ready")));
    expect(watch.watched()).toContain("a.ts");
  } finally {
    await watch.close();
  }
}, 30_000);
