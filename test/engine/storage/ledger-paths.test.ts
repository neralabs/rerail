import { mkdir, mkdtemp, readFile, realpath, stat } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { writeLedgerFile } from "../../../src/engine/storage/ledger-paths.js";
import { watchPublication } from "../../support/platform/durable-writes.js";
import { NO_POSIX_MODES, POSIX_MODES } from "../../support/platform/file-mode.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

vi.mock("node:fs", async original => {
  const { observingFs } = await import("../../support/platform/durable-writes.js");
  return observingFs(await original<typeof import("node:fs")>());
});
vi.mock("node:fs/promises", async original => {
  const { observingPromises } = await import("../../support/platform/durable-writes.js");
  const fs = observingPromises(await original<typeof import("node:fs/promises")>());
  return { ...fs, default: fs };
});

const roots: string[] = [];
afterEach(async () => {
  await Promise.all(roots.splice(0).map(root => removeFolder(root)));
});

async function scratch(): Promise<string> {
  const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-ledger-paths-")));
  roots.push(root);
  return root;
}

describe("writeLedgerFile", () => {
  it("publishes an empty background marker without making the hook wait for a sync", async () => {
    const root = await scratch();
    const folder = join(root, "sessions", "claude-code-pending");
    const record = join(folder, "held-steers.json.background");
    const crash = watchPublication(folder, record);

    await writeLedgerFile(record, folder, "");

    expect(crash.publication()?.hadTarget).toBe(false);
    expect(await readFile(record, "utf8")).toBe("");
    expect(crash.barriers()).toBe(0);
  });

  it("keeps a session record 0600 under a umask that clears the owner's read bit, so Rerail can still read it", async ({ skip }) => {
    skip(!POSIX_MODES, NO_POSIX_MODES);
    const root = await scratch();
    const folder = join(root, "sessions", "claude-code-pending");
    const record = join(folder, "held-steers.json");
    // The folder first, under the usual umask: one made under 0477 would refuse its own listing at the cleanup.
    await mkdir(folder, { recursive: true });
    const umask = process.umask(0o477);
    try {
      await writeLedgerFile(record, folder, "[]");
    } finally {
      process.umask(umask);
    }

    expect((await stat(record)).mode & 0o777).toBe(0o600);
  });
});
