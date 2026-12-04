// A session record Rerail replaces whole, such as a session's held steers, is synced to the disk before it takes the old
// record's place: without the sync, a power cut or system crash just after the rename can leave the record empty or cut
// short, as the rename may reach the disk before the text.
import { mkdir, mkdtemp, readFile, stat } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { writeLedgerFile } from "../../../src/engine/storage/ledger-paths.js";
import { watchHandleSyncs } from "../../support/platform/durable-writes.js";
import { NO_POSIX_MODES, POSIX_MODES } from "../../support/platform/file-mode.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const roots: string[] = [];
afterEach(async () => {
  vi.restoreAllMocks();
  await Promise.all(roots.splice(0).map(root => removeFolder(root)));
});

async function scratch(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "rerail-ledger-paths-"));
  roots.push(root);
  return root;
}

describe("writeLedgerFile", () => {
  it("syncs a session record's new text to the disk before the rename puts it in the old record's place", async () => {
    const root = await scratch();
    const folder = join(root, "sessions", "claude-code-pending");
    const record = join(folder, "held-steers.json");
    await writeLedgerFile(record, folder, "[]");
    const old = await stat(record, { bigint: true });
    const seen = await watchHandleSyncs(root, record);
    const steers = JSON.stringify([{ sessionId: "s1", mechanism: "additionalContext", content: "Log through the repository's logger." }]);

    await writeLedgerFile(record, folder, steers);

    // A sync or a datasync of the file the rename then put at the record's path, holding all of the new text, while the
    // old record still stood there.
    const placed = await stat(record, { bigint: true });
    expect(seen).toContainEqual({ ino: placed.ino, size: BigInt(Buffer.byteLength(steers)), there: old.ino });
    expect(await readFile(record, "utf8")).toBe(steers);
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
