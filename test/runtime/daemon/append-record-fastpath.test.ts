import { mkdirSync, readFileSync, symlinkSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";

const { openSpy, lstatSpy } = vi.hoisted(() => ({ openSpy: vi.fn(), lstatSpy: vi.fn() }));

vi.mock("node:fs/promises", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:fs/promises")>();
  return {
    ...actual,
    open: (...args: Parameters<typeof actual.open>) => {
      openSpy(...args);
      return actual.open(...args);
    },
    lstat: (...args: Parameters<typeof actual.lstat>) => {
      lstatSpy(...args);
      return actual.lstat(...args);
    },
  };
});

import { appendRecordLine, SESSION_LEDGER } from "../../../src/runtime/session-records.js";
import { temporaryDirectories } from "../../support/hook-events.js";

const temporaryDirectory = temporaryDirectories("rerail-append-fastpath-");

describe("appendRecordLine fast path", () => {
  it("appends JSONL lines without async fs/promises opens when the ledger folder already exists and still refuses symlinks", async () => {
    const root = await temporaryDirectory();
    const sessionDir = join(root, ".rerail", "sessions", "abc123");
    const ledgerFile = join(sessionDir, "events.jsonl");
    const state = { prefix: "" as "" | "\n", truncateTo: null as number | null };

    // First write creates the ledger folder.
    await appendRecordLine(SESSION_LEDGER, ledgerFile, { type: "event", i: 0 }, state);

    // Subsequent writes to the existing folder avoid async lstat/open hops on libuv's threadpool.
    openSpy.mockClear();
    lstatSpy.mockClear();
    for (let i = 1; i <= 5; i += 1) {
      await appendRecordLine(SESSION_LEDGER, ledgerFile, { type: "event", i }, state);
    }
    expect(openSpy).not.toHaveBeenCalled();
    expect(lstatSpy).not.toHaveBeenCalled();

    const lines = readFileSync(ledgerFile, "utf8").trim().split("\n").map(line => JSON.parse(line) as { type: string; i: number });
    expect(lines).toHaveLength(6);
    expect(lines[5]).toEqual({ type: "event", i: 5 });

    // Symlink at .rerail or at the file name must still be refused on POSIX without falling back to async opens.
    if (process.platform !== "win32") {
      const outside = join(root, "outside");
      mkdirSync(join(outside, "sessions", "s1"), { recursive: true });
      const linkedRoot = join(root, "linked");
      mkdirSync(linkedRoot, { recursive: true });
      symlinkSync(outside, join(linkedRoot, ".rerail"));
      lstatSpy.mockClear();
      await expect(
        appendRecordLine(SESSION_LEDGER, join(linkedRoot, ".rerail", "sessions", "s1", "events.jsonl"), { type: "event" }, { prefix: "", truncateTo: null }),
      ).rejects.toThrow(/Rerail does not keep session records through.*a symbolic link/u);
      expect(lstatSpy).not.toHaveBeenCalled();

      const fileLink = join(sessionDir, "linked.jsonl");
      symlinkSync(join(outside, "target.jsonl"), fileLink);
      await expect(
        appendRecordLine(SESSION_LEDGER, fileLink, { type: "event" }, { prefix: "", truncateTo: null }),
      ).rejects.toThrow(/Rerail does not keep session records through.*a symbolic link/u);
    }
  });
});
