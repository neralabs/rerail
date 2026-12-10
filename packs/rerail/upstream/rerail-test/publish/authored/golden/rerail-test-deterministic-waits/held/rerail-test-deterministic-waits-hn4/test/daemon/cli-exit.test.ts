import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { removeFolderSync } from "../support/platform/remove-folder.js";

const teardown: Array<() => void> = [];
afterEach(() => {
  for (const step of teardown.splice(0).reverse()) step();
});

describe("rerail daemon CLI", () => {
  it("exits cleanly when asked to stop", async () => {
    const home = mkdtempSync(join(tmpdir(), "rerail-cli-exit-"));
    teardown.push(() => removeFolderSync(home));
    const child = spawn(process.execPath, ["dist/cli.js", "daemon", "--home", home], { stdio: "pipe" });

    await once(child.stdout!, "data");
    child.kill("SIGTERM");
    const [code] = await once(child, "exit");
    expect(code).toBe(0);
  });
});
