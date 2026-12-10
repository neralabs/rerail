// A session record Rerail replaces whole, such as a session's held steers, takes the old record's place by one rename of
// a new file and is not synced first: a hook writes it while its coding agent waits, and a sync there added 5.5 ms to a
// hook's median on a Linux test machine.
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
  it("puts a session record's new text in the old record's place whole, with no sync for the hook to wait for", async () => {
    const root = await scratch();
    const folder = join(root, "sessions", "claude-code-pending");
    const record = join(folder, "held-steers.json");
    await writeLedgerFile(record, folder, "[]");
    const crash = watchPublication(folder, record);
    const steers = JSON.stringify([{ sessionId: "s1", mechanism: "additionalContext", content: "Log through the repository's logger." }]);

    await writeLedgerFile(record, folder, steers);

    expect(crash.publication()?.old?.toString()).toBe("[]");
    expect(await readFile(record, "utf8")).toBe(steers);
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
