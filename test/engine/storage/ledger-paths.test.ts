import { mkdir, mkdtemp, realpath, stat } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { writeLedgerFile } from "../../../src/engine/storage/ledger-paths.js";
import { NO_POSIX_MODES, POSIX_MODES } from "../../support/platform/file-mode.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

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
