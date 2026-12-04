// A session record Rerail replaces whole, such as a session's held steers, is synced to the disk before it takes the old
// record's place: without the sync, a power cut or system crash just after the rename can leave the record empty or cut
// short, as the rename may reach the disk before the text.
import type { BigIntStats } from "node:fs";
import { mkdir, mkdtemp, open, readFile, rm, stat } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { writeLedgerFile } from "../../../src/engine/storage/ledger-paths.js";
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

/** The part of an open file handle a sync is watched through. */
interface WatchedHandle {
  sync(): Promise<void>;
  stat(options: { bigint: true }): Promise<BigIntStats>;
}

/** What a file handle's sync found as it ran: the file it synced, that file's size, and the text at the record's path. */
interface SyncSeen {
  readonly ino: bigint;
  readonly size: bigint;
  readonly record: string;
}

/** Records each sync of an open file handle made from here on, as `seen`, in place of the sync itself. */
async function watchSyncs(root: string, record: string): Promise<SyncSeen[]> {
  // FileHandle is not exported: its prototype is that of any open handle.
  const probe = await open(join(root, "probe"), "w");
  const prototype = Object.getPrototypeOf(probe) as WatchedHandle;
  await probe.close();
  await rm(join(root, "probe"));
  const seen: SyncSeen[] = [];
  vi.spyOn(prototype, "sync").mockImplementation(async function (this: WatchedHandle) {
    const synced = await this.stat({ bigint: true });
    seen.push({ ino: synced.ino, size: synced.size, record: await readFile(record, "utf8") });
  });
  return seen;
}

describe("writeLedgerFile", () => {
  it("syncs a session record's new text to the disk before the rename puts it in the old record's place", async () => {
    const root = await scratch();
    const folder = join(root, "sessions", "claude-code-pending");
    const record = join(folder, "held-steers.json");
    await writeLedgerFile(record, folder, "[]");
    const seen = await watchSyncs(root, record);
    const steers = JSON.stringify([{ sessionId: "s1", mechanism: "additionalContext", content: "Log through the repository's logger." }]);

    await writeLedgerFile(record, folder, steers);

    // One sync, of the file the rename then put at the record's path, holding all of the new text, while the old
    // record still stood there.
    const placed = await stat(record, { bigint: true });
    expect(seen).toEqual([{ ino: placed.ino, size: BigInt(Buffer.byteLength(steers)), record: "[]" }]);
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
