import { mkdtempSync, realpathSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setImmediate as settle } from "node:timers/promises";
import { afterEach, describe, expect, it, vi } from "vitest";
import { CheckoutRrSession, type ResidentRrSession } from "../../../src/engine/rr/rr-checkout-session.js";
import { RrRunSlots } from "../../../src/engine/rr/rr-run-slots.js";
import type { RrRunOutcome } from "../../../src/engine/rr/rr-runner.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

// Spied on so the case can answer for a folder made again at the checkout's path: no test can make the disk hand a
// removed folder's file number to the next one. The spy is the reason this case has a file of its own.
vi.mock("node:fs", { spy: true });
const actual = await vi.importActual<typeof import("node:fs")>("node:fs");

afterEach(() => {
  vi.mocked(statSync).mockReset();
});

const RULES = { policies: ["/packs/a.rerail"], options: {}, fingerprints: { a: "a@1" } };
const COMPLETED: RrRunOutcome = { status: "completed", findings: [], failures: [], files: 1, wallMs: 1, peakRssBytes: 1 };

/** A resident session whose runs end when the case says: each run's deadline and end, and whether it was closed. */
function fakeSession() {
  const runs: { readonly deadlineMs: number; readonly end: (outcome: RrRunOutcome) => void }[] = [];
  let closed = false;
  const session: ResidentRrSession = {
    lost: undefined,
    run: (_root, _run, deadlineMs) => {
      const { promise, resolve } = Promise.withResolvers<RrRunOutcome>();
      runs.push({ deadlineMs, end: resolve });
      return promise;
    },
    forget: () => undefined,
    close: async () => {
      closed = true;
    },
  };
  return { session, runs, closed: () => closed };
}

describe("a checkout's resident .rerail session", () => {
  it("closes its process and starts another, reading cold, where a folder with the old one's file number, born later, is at the checkout's path", async () => {
    const root = realpathSync(mkdtempSync(join(tmpdir(), "rr-checkout-born-later-")));
    const fake = fakeSession();
    let starts = 0;
    const shared = new CheckoutRrSession(root, () => {
      starts += 1;
      return fake.session;
    }, new RrRunSlots());
    shared.hold();
    try {
      shared.warm(RULES);
      await settle();
      fake.runs[0]!.end(COMPLETED);
      const kept = shared.check(RULES);
      await settle();
      fake.runs[1]!.end(COMPLETED);
      expect((await kept).before).toBeDefined();
      // As a clone removed and cloned again, or a worktree added in its place, can be on ext4: the old folder's device
      // and file number, born one tick of the file clock (4 ms on some Linux kernels) later. Every other read goes to
      // the disk.
      const later = actual.statSync(root, { bigint: true });
      later.birthtimeNs += 4_000_000n;
      vi.mocked(statSync).mockImplementation((path, options) => (path === root && options?.bigint === true ? later : actual.statSync(path, options)));
      const checked = shared.check(RULES);
      await settle();
      expect([fake.closed(), starts]).toEqual([true, 2]);
      expect(fake.runs[2]!.deadlineMs).toBe(10 * 60_000);
      fake.runs[2]!.end(COMPLETED);
      expect((await checked).before).toBeUndefined();
    } finally {
      await removeFolder(root);
    }
  });
});
