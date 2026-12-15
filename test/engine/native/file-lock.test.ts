import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { mkdir, mkdtemp, realpath, rm, unlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { LOCKS_DIR, withHomeLock, withHomeLockSync, type LockHolder, type LockRequest } from "../../../src/engine/native/file-lock.js";
import { loadNativeBinding, type NativeBinding } from "../../../src/engine/native/native.js";
import { processState } from "../../../src/engine/process-liveness.js";
import { onlyFileIn, refuseFileOperation, watchPublication } from "../../support/platform/durable-writes.js";
import { holdRemovals } from "../../support/platform/held-removal.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { raceForLock, raceSize, sourceModule } from "../../support/processes/lock-race.js";

vi.mock("node:fs", async original => {
  const { observingFs } = await import("../../support/platform/durable-writes.js");
  const fs = observingFs(await original<typeof import("node:fs")>());
  const rmSync = vi.fn(fs.rmSync);
  return { ...fs, rmSync, default: { ...fs.default, rmSync } };
});
vi.mock("node:fs/promises", async original => {
  const { observingPromises } = await import("../../support/platform/durable-writes.js");
  const fs = observingPromises(await original<typeof import("node:fs/promises")>());
  const calls = { ...fs, rm: vi.fn(fs.rm), unlink: vi.fn(fs.unlink) };
  return { ...calls, default: calls };
});
const { rm: realRm, unlink: realUnlink } = await vi.importActual<typeof import("node:fs/promises")>("node:fs/promises");

const homes: string[] = [];
afterEach(async () => {
  vi.mocked(rm).mockReset();
  vi.mocked(rmSync).mockReset();
  vi.mocked(unlink).mockReset();
  await Promise.all(homes.splice(0).map(home => removeFolder(home)));
});

async function temporaryHome(): Promise<string> {
  const home = await realpath(await mkdtemp(join(tmpdir(), "rerail-file-lock-")));
  homes.push(home);
  return home;
}

class Busy extends Error {
  constructor(readonly holder: LockHolder | undefined) {
    super(`busy (${holder === undefined ? "unknown" : `pid ${holder.pid}`})`);
  }
}

const request = { name: "work", busy: (holder: LockHolder | undefined) => new Busy(holder) } satisfies LockRequest;

/**
 * `promise` with whether it was settled when it was made: a settled promise runs its callback within the turn of the
 * microtask queue awaited here, while one a thread settles needs a turn of the event loop first.
 */
async function settledAtOnce<T>(promise: Promise<T>): Promise<{ readonly atOnce: boolean; readonly value: T }> {
  let settled = false;
  const marked = promise.then(value => { settled = true; return value; });
  await Promise.resolve();
  const atOnce = settled;
  return { atOnce, value: await marked };
}
/** The engine as a Rerail whose engine does not load has it. */
const withoutEngine = {
  ...request,
  engine: () => { throw new Error("Rerail's engine for Linux on x64 is not installed"); },
  withoutEngine: "folder",
} satisfies LockRequest;

const folderOf = (home: string): string => join(home, LOCKS_DIR, "work-without-engine");

/** A pid no process has: above Linux's default limit, and odd, which no Windows pid is. */
const DEAD_PID = 2 ** 22 - 1;

/** The folder lock as a holder with `pid` leaves it. */
async function folderHeldBy(home: string, pid: number): Promise<string> {
  const folder = folderOf(home);
  await mkdir(folder, { recursive: true });
  const owner = join(folder, "owner-00000000-0000-4000-8000-000000000000.json");
  await writeFile(owner, JSON.stringify({ pid, since: "2026-11-10T12:00:00.000Z" }));
  return owner;
}

describe.each<[string, LockRequest]>([
  ["the OS lock", request],
  ["the folder lock, without the engine", withoutEngine],
])("%s", (_lock, lock) => {
  it("refuses a second holder in this process while the first holds it, and names the holder", async () => {
    const home = await temporaryHome();

    const refused = await withHomeLock(home, lock, async () => await withHomeLock(home, lock, async () => "ran").catch((error: unknown) => error));

    expect(refused).toBeInstanceOf(Busy);
    expect((refused as Busy).holder).toMatchObject({ pid: process.pid });
  });

  it("lets go when the work throws", async () => {
    const home = await temporaryHome();

    await expect(withHomeLock(home, lock, async () => { throw new Error("npm failed"); })).rejects.toThrow("npm failed");
    await expect(withHomeLock(home, lock, async () => "ran")).resolves.toBe("ran");
  });

  it("is free at once for processes racing for it after its holder was killed", async () => {
    const home = await temporaryHome();
    const size = raceSize({ processes: 6, rounds: 3 });

    const race = await raceForLock({
      take: `import { withHomeLock } from ${JSON.stringify(sourceModule("src/engine/native/file-lock.ts"))};
const lock = ${JSON.stringify({ name: "work", withoutEngine: lock.withoutEngine })};
${lock.withoutEngine === "folder" ? `lock.engine = () => { throw new Error("no engine"); };` : ""}
const take = inside => withHomeLock(${JSON.stringify(home)}, { ...lock, waitMs: 60_000, busy: () => new Error("busy") }, inside);`,
      busy: /^busy$/u,
      ...size,
    });

    // The OS lock waits, so every racer runs in turn. The folder lock, which only an update takes, tries once: each
    // round one racer at least takes it, and the rest find it held.
    const total = size.processes * size.rounds;
    if (lock.withoutEngine === "folder") {
      expect({ overlaps: race.overlaps, errors: race.errors, takes: race.ran + race.busy }).toEqual({ overlaps: 0, errors: [], takes: total });
      expect(race.ran).toBeGreaterThanOrEqual(size.rounds);
    } else {
      expect(race).toEqual({ overlaps: 0, ran: total, busy: 0, errors: [] });
    }
  }, 600_000);
});

describe("the OS lock", () => {
  it("waits while another holds it in one call to the engine, and is handed the lock at the holder's release", async () => {
    const home = await temporaryHome();
    const events: string[] = [];
    const firstHolds = Promise.withResolvers<void>();
    const firstMayEnd = Promise.withResolvers<void>();
    const first = withHomeLock(home, request, async () => {
      events.push("first runs");
      firstHolds.resolve();
      await firstMayEnd.promise;
      events.push("first ends");
    });
    await firstHolds.promise;
    // The engine itself, counting its calls; the first lets go only once the second waits on the engine.
    const native = loadNativeBinding();
    const waits: number[] = [];
    let tries = 0;
    const engine = (): Pick<NativeBinding, "tryLockExclusive" | "lockExclusive"> => ({
      tryLockExclusive: path => { tries += 1; return native.tryLockExclusive(path); },
      lockExclusive: (path, waitMs) => {
        waits.push(waitMs);
        const waiting = native.lockExclusive(path, waitMs);
        firstMayEnd.resolve();
        return waiting;
      },
    });
    const second = withHomeLock(home, { ...request, waitMs: 60_000, engine }, async () => { events.push("second runs"); });

    await Promise.all([first, second]);
    expect(events).toEqual(["first runs", "first ends", "second runs"]);
    expect({ waits, tries }).toEqual({ waits: [60_000], tries: 0 });
  });

  it("answers at once when it need not wait: the engine settles its promise before the call returns", async () => {
    const path = join(await temporaryHome(), "work.lock");
    const native = loadNativeBinding();

    const free = await settledAtOnce(native.lockExclusive(path, 60_000));
    const held = await settledAtOnce(native.lockExclusive(path, 0));
    free.value?.release();

    expect({ free: free.atOnce, held: held.atOnce }).toEqual({ free: true, held: true });
    expect({ taken: free.value !== null, refused: held.value }).toEqual({ taken: true, refused: null });
  });

  // Windows queues a waiting take's request in the kernel before the call returns and grants it as the holder lets go.
  // Linux and macOS wake a waiting take, which then takes the lock, so a try can come first there.
  it.runIf(process.platform === "win32")("hands a waiting take the lock as its holder lets go, before a handle that only tries", async () => {
    const path = join(await temporaryHome(), "work.lock");
    const native = loadNativeBinding();
    const holder = native.tryLockExclusive(path);
    const waiting = native.lockExclusive(path, 60_000);
    holder?.release();
    const between = native.tryLockExclusive(path);
    between?.release();
    const handed = await waiting;
    handed?.release();

    expect({ held: holder !== null, between: between !== null, handed: handed !== null }).toEqual({ held: true, between: false, handed: true });
  });

  it("names the holder when the lock is still held at the end of the wait", async () => {
    const home = await temporaryHome();

    const refused = await withHomeLock(home, request, async () => await withHomeLock(home, { ...request, waitMs: 20 }, async () => "ran").catch((error: unknown) => error));

    expect(refused).toBeInstanceOf(Busy);
    expect((refused as Busy).holder).toMatchObject({ pid: process.pid });
  });

  it("records its holder while it holds the lock, and keeps the lock file once it lets go", async () => {
    const home = await temporaryHome();
    const locks = join(home, LOCKS_DIR);

    const recorded = await withHomeLock(home, request, async () => JSON.parse(readFileSync(join(locks, "work.json"), "utf8")) as unknown);

    expect(recorded).toEqual({ pid: process.pid, since: expect.any(String) });
    expect(readdirSync(locks)).toEqual(["work.lock"]);
  });

  it("returns the work's result, and lets go, when Windows holds its record past the removal", async () => {
    const home = await temporaryHome();
    vi.mocked(rmSync).mockImplementationOnce(() => {
      throw Object.assign(new Error("EBUSY: resource busy or locked"), { code: "EBUSY" });
    });

    await expect(withHomeLock(home, request, async () => "ran")).resolves.toBe("ran");
    await expect(withHomeLock(home, request, async () => "ran again")).resolves.toBe("ran again");
  });

  it("fails without the engine unless the request takes the folder lock", async () => {
    const home = await temporaryHome();

    await expect(withHomeLock(home, { ...withoutEngine, withoutEngine: "fail" }, async () => "ran")).rejects.toThrow("engine for Linux on x64 is not installed");
  });
});

describe("the folder lock, without the engine", () => {
  it("leaves nothing behind once it lets go", async () => {
    const home = await temporaryHome();

    await withHomeLock(home, withoutEngine, async () => {
      expect(readdirSync(folderOf(home))).toEqual([expect.stringMatching(/^owner-[0-9a-f-]+\.json$/u)]);
    });

    expect(readdirSync(join(home, LOCKS_DIR))).toEqual([]);
  });

  it("leaves a readable holder record if the lock folder survives a crash just after publication", async () => {
    const home = await temporaryHome();
    const folder = folderOf(home);
    const crash = watchPublication(join(home, LOCKS_DIR), folder, onlyFileIn);

    await withHomeLock(home, withoutEngine, async () => {
      const published = crash.publication();
      const live = readFileSync(onlyFileIn(folder) ?? folder, "utf8");
      expect(published?.hadTarget).toBe(false);
      expect(published?.recovered?.toString()).toBe(live);
      expect(JSON.parse(live)).toEqual({ pid: process.pid, since: expect.any(String) });
    });
  });

  it("does not publish a lock or start the guarded work if making the holder record durable fails", async () => {
    const home = await temporaryHome();
    const error = Object.assign(new Error("EIO: i/o error"), { code: "EIO" });
    refuseFileOperation(join(home, LOCKS_DIR), "flush", error);
    const work = vi.fn(async () => "ran");

    await expect(withHomeLock(home, withoutEngine, work)).rejects.toBe(error);
    expect(work).not.toHaveBeenCalled();
    expect(readdirSync(join(home, LOCKS_DIR))).toEqual([]);
  });

  it("takes over the lock of a holder whose process is gone", async () => {
    const home = await temporaryHome();
    const owner = await folderHeldBy(home, DEAD_PID);

    await expect(withHomeLock(home, withoutEngine, async () => existsSync(owner))).resolves.toBe(false);
  });

  it("takes a folder a holder left empty, letting go halfway", async () => {
    const home = await temporaryHome();
    await mkdir(folderOf(home), { recursive: true });

    await expect(withHomeLock(home, withoutEngine, async () => "ran")).resolves.toBe("ran");
  });

  it.runIf(process.platform === "linux")("takes over the lock of a holder that exited and that nothing reaped", async () => {
    // `sh` backgrounds a child, then becomes `sleep`, which never reaps it: a holder that dies where PID 1 is no init
    // stays a zombie, which still answers signal 0.
    const parent = spawn("sh", ["-c", "sleep 0.2 & echo $!; exec sleep 30"], { stdio: ["ignore", "pipe", "ignore"] });
    try {
      const [output] = await once(parent.stdout, "data") as [Buffer];
      const zombie = Number(output.toString());
      // The child exits on the OS's schedule and signals nothing this process can await, so its state is polled.
      await vi.waitFor(() => expect(processState(zombie)).toBe("gone"), { timeout: 5_000, interval: 20 });
      expect(() => process.kill(zombie, 0)).not.toThrow();
      const home = await temporaryHome();
      const owner = await folderHeldBy(home, zombie);

      await expect(withHomeLock(home, withoutEngine, async () => existsSync(owner))).resolves.toBe(false);
    } finally {
      parent.kill("SIGKILL");
    }
  });

  it("leaves alone the lock of a running holder", async () => {
    const home = await temporaryHome();
    const owner = await folderHeldBy(home, process.pid);

    await expect(withHomeLock(home, withoutEngine, async () => "ran")).rejects.toBeInstanceOf(Busy);
    expect(existsSync(owner)).toBe(true);
  });

  it("answers busy, and removes the folder it staged, while Windows holds that folder for a moment", async () => {
    const home = await temporaryHome();
    await folderHeldBy(home, process.pid);
    const refused = holdRemovals(vi.mocked(rm), realRm, 2, path => path.endsWith(".tmp"));

    await expect(withHomeLock(home, withoutEngine, async () => "ran")).rejects.toBeInstanceOf(Busy);

    expect(refused).toHaveLength(2);
    expect(readdirSync(join(home, LOCKS_DIR))).toEqual(["work-without-engine"]);
  });

  it("never removes the lock of a taker that cleared the same dead holder first", async () => {
    const home = await temporaryHome();
    const owner = await folderHeldBy(home, DEAD_PID);
    const othersLetGo = Promise.withResolvers<void>();
    let others: Promise<void> | undefined;
    // Between finding the holder dead and removing its owner file, another taker clears it, takes the lock and holds it.
    vi.mocked(unlink).mockImplementationOnce(async path => {
      expect(path).toBe(owner);
      const holding = Promise.withResolvers<void>();
      others = withHomeLock(home, withoutEngine, async () => { holding.resolve(); await othersLetGo.promise; });
      await holding.promise;
      await realUnlink(path);
    });

    await expect(withHomeLock(home, withoutEngine, async () => "ran")).rejects.toBeInstanceOf(Busy);
    expect(readdirSync(folderOf(home))).toEqual([expect.stringMatching(/^owner-[0-9a-f-]+\.json$/u)]);
    othersLetGo.resolve();
    await others;
  });

  it("recovers a dead holder's folder lock in synchronous withHomeLockSync and refuses a live holder (F13)", async () => {
    const home = await temporaryHome();
    const deadOwner = await folderHeldBy(home, DEAD_PID);
    expect(withHomeLockSync(home, withoutEngine, () => existsSync(deadOwner))).toBe(false);
    expect(readdirSync(join(home, LOCKS_DIR))).toEqual([]);

    const liveOwner = await folderHeldBy(home, process.pid);
    expect(() => withHomeLockSync(home, withoutEngine, () => "ran")).toThrow(Busy);
    expect(existsSync(liveOwner)).toBe(true);
  });
});
