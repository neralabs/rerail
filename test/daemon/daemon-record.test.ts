import { existsSync } from "node:fs";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { afterEach, expect, it, vi } from "vitest";
import { RerailDaemon } from "../../src/daemon/daemon.js";
import { DAEMON_STATE_FILE } from "../../src/runtime/index.js";
import { removeFolder } from "../support/platform/remove-folder.js";

/** What the next file replace waits for before it writes, once; a test sets it. */
const gate = vi.hoisted(() => ({ next: undefined as (() => Promise<void>) | undefined }));

vi.mock("../../src/engine/file-replace.js", async () => {
  const real = await vi.importActual<typeof import("../../src/engine/file-replace.js")>("../../src/engine/file-replace.js");
  return {
    ...real,
    replaceFile: async (...args: Parameters<typeof real.replaceFile>): Promise<void> => {
      const wait = gate.next;
      gate.next = undefined;
      await wait?.();
      await real.replaceFile(...args);
    },
  };
});

const originalRerailHome = process.env.RERAIL_HOME;
const homes: string[] = [];

afterEach(async () => {
  vi.useRealTimers();
  gate.next = undefined;
  if (originalRerailHome === undefined) delete process.env.RERAIL_HOME;
  else process.env.RERAIL_HOME = originalRerailHome;
  await Promise.all(homes.splice(0).map(async home => await removeFolder(home)));
});

it("lets a write of daemon.json its record check has in flight land before its close removes the file, never after", async () => {
  const home = await mkdtemp(join(tmpdir(), "rerail-record-"));
  homes.push(home);
  process.env.RERAIL_HOME = home;
  const stateFile = join(home, DAEMON_STATE_FILE);
  const daemon = await RerailDaemon.start({
    version: "0.0.0-test",
    databasePath: join(home, "rerail.sqlite"),
    workspaceRoot: home,
    port: 0,
    stateFile,
    recordCheck: { everyMs: 20, home, holdsHome: () => true },
    nativeHealth: () => ({ ok: true, kernelVersion: "1" }),
  });
  const started = Promise.withResolvers<void>();
  const release = Promise.withResolvers<void>();
  // The check's next write of daemon.json waits for `release`, as a write held up by a slow disk or a scanner does.
  gate.next = async () => {
    started.resolve();
    await release.promise;
  };
  await rm(stateFile);
  await started.promise;
  const closing = daemon.close();
  const closedBeforeTheWrite = await Promise.race([closing.then(() => true), delay(1_000).then(() => false)]);
  release.resolve();
  await closing;
  expect(closedBeforeTheWrite).toBe(false);
  // Landing after the close, the write would leave a daemon.json that names a daemon that is gone.
  expect(existsSync(stateFile)).toBe(false);
}, 20_000);

it("stops writing daemon.json, saying why once, when it no longer holds its home, keeps it while it does, and leaves another daemon's at its close", async () => {
  const home = await mkdtemp(join(tmpdir(), "rerail-record-"));
  homes.push(home);
  process.env.RERAIL_HOME = home;
  const stateFile = join(home, DAEMON_STATE_FILE);
  let holds = true;
  let checks = 0;
  const said: string[] = [];
  const othersRecord = `${JSON.stringify({ pid: process.pid + 1, url: "http://127.0.0.1:1/" })}\n`;
  const write = vi.spyOn(process.stderr, "write").mockImplementation((chunk: string | Uint8Array) => {
    said.push(String(chunk));
    return true;
  });
  vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
  const daemon = await RerailDaemon.start({
    version: "0.0.0-test",
    databasePath: join(home, "rerail.sqlite"),
    workspaceRoot: home,
    port: 0,
    stateFile,
    recordCheck: { everyMs: 20, home, holdsHome: () => { checks += 1; return holds; } },
    nativeHealth: () => ({ ok: true, kernelVersion: "1" }),
  });
  try {
    await rm(stateFile);
    await vi.advanceTimersByTimeAsync(20);
    await vi.waitFor(() => expect(existsSync(stateFile)).toBe(true));
    // The home was moved or removed, and maybe made again at its path: a record written there would name this daemon.
    holds = false;
    await rm(stateFile);
    await vi.advanceTimersByTimeAsync(20);
    await vi.waitFor(() => expect(said.join("")).toContain(`no longer holds the Rerail home at ${home}`));
    const asked = checks;
    await vi.advanceTimersByTimeAsync(200);
    expect(existsSync(stateFile)).toBe(false);
    // The check ended for good: it asks no more and says so once.
    expect(checks).toBe(asked);
    expect(said.filter(line => line.includes("no longer holds"))).toHaveLength(1);
    // The daemon of the home made again at the path records itself there.
    await writeFile(stateFile, othersRecord);
  } finally {
    write.mockRestore();
    await daemon.close();
  }
  expect(await readFile(stateFile, "utf8")).toBe(othersRecord);
}, 20_000);

it("keeps writing daemon.json when it cannot tell whether it holds its home, and still closes", async () => {
  const home = await mkdtemp(join(tmpdir(), "rerail-record-"));
  homes.push(home);
  process.env.RERAIL_HOME = home;
  const stateFile = join(home, DAEMON_STATE_FILE);
  const daemon = await RerailDaemon.start({
    version: "0.0.0-test",
    databasePath: join(home, "rerail.sqlite"),
    workspaceRoot: home,
    port: 0,
    stateFile,
    recordCheck: { everyMs: 20, home, holdsHome: () => { throw new Error("EIO: the file system could not say"); } },
    nativeHealth: () => ({ ok: true, kernelVersion: "1" }),
  });
  try {
    await rm(stateFile);
    await vi.waitFor(() => expect(existsSync(stateFile)).toBe(true));
  } finally {
    await daemon.close();
  }
  expect(existsSync(stateFile)).toBe(false);
}, 20_000);

it("gives its home's lock up as the last step of its close, so the next daemon a restart launches finds the home free", async () => {
  const home = await mkdtemp(join(tmpdir(), "rerail-record-"));
  homes.push(home);
  process.env.RERAIL_HOME = home;
  const stateFile = join(home, DAEMON_STATE_FILE);
  const given: string[] = [];
  const daemon = await RerailDaemon.start({
    version: "0.0.0-test",
    databasePath: join(home, "rerail.sqlite"),
    workspaceRoot: home,
    port: 0,
    stateFile,
    homeLease: { release: () => { given.push(existsSync(stateFile) ? "the home, its record still there" : "the home"); } },
    nativeHealth: () => ({ ok: true, kernelVersion: "1" }),
  });
  expect(given).toEqual([]);

  await daemon.close();
  await daemon.close();
  expect(given).toEqual(["the home"]);
}, 20_000);
