/**
 * Which checkouts the engine watches and reads (docs/attribution-registry.md, "Registered checkouts"): each checkout a
 * session works in, once, whichever session registered it, and no other. "Works in": where the session started, where
 * a call ran by the folder its hook names, where an edit tool named a file. The session lets go of a reached checkout
 * a walk finds gone, or of all its checkouts at suspension or session end. The last release stops the watch.
 */
import type * as FsPromises from "node:fs/promises";
import { opendir, readFile, writeFile } from "node:fs/promises";
import { join, sep } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { BREAKS, CLEAN, type Scene, type SceneOptions, type SceneSession, scene } from "./support/attribution-scene.js";
import { after } from "./support/slices.js";
import { sessionDirectory } from "../../../src/runtime/index.js";

vi.mock("node:fs/promises", async importOriginal => {
  const actual = await importOriginal<typeof FsPromises>();
  return { ...actual, opendir: vi.fn(actual.opendir) };
});

const listFolder = (await vi.importActual<typeof FsPromises>("node:fs/promises")).opendir;

function atOrUnder(root: string, folder: string): boolean {
  return folder === root || folder.startsWith(`${root}${sep}`);
}

/** The folders at or under `root` the engine listed since the last `mockClear`. */
function listedUnder(root: string): string[] {
  return vi.mocked(opendir).mock.calls.map(([folder]) => String(folder)).filter(folder => atOrUnder(root, folder));
}

/**
 * Runs `during` while the read that `reading` begins is held at its first listing at or under `root`: past the span in
 * which a boundary's ask shares that read (`wholePreparing`). Every listing at or under `root` is held until `during`
 * has settled. A read that lists nothing there leaves the case waiting until its time limit.
 */
async function whileListing<T>(root: string, reading: () => Promise<unknown>, during: () => Promise<T>): Promise<T> {
  const listing = Promise.withResolvers<void>();
  const released = Promise.withResolvers<void>();
  vi.mocked(opendir).mockImplementation(async (folder, options) => {
    if (atOrUnder(root, String(folder))) {
      listing.resolve();
      await released.promise;
    }
    return await listFolder(folder, options);
  });
  const read = reading();
  try {
    await listing.promise;
    return await during();
  } finally {
    released.resolve();
    vi.mocked(opendir).mockImplementation(listFolder);
    await read;
  }
}

/**
 * Two rounds of a call of each session, then the end of their turns, each of which asks for a whole read of the
 * checkout. The first round's turns end at once: where the watch follows the folders a read found (Linux), its call
 * results read the checkout whole once more, and its turns' end finds nothing left to read. In the second, the turn
 * end of `first` begins a read, and the turns of `later` end while it lists the checkout: they ask, together, for the
 * read after it. What is listed is counted from the second round's turn ends.
 */
async function turnsEndWhileOneLists(s: Scene, first: SceneSession, later: readonly SceneSession[]): Promise<void> {
  const sessions = [first, ...later];
  const calls = async (): Promise<void> => {
    await Promise.all(sessions.map(session => session.run("ls", async () => undefined)));
    await s.settle();
    vi.mocked(opendir).mockClear();
  };
  await calls();
  await Promise.all(sessions.map(session => session.turnEnd()));
  await s.settle();
  await calls();
  await whileListing(s.main, () => first.turnEnd(), () => Promise.all(later.map(session => session.turnEnd())));
  await s.settle();
}

/** What the second round of `turnsEndWhileOneLists` lists of a folder its reads list once each. */
const TWO_READS = "listed by the read the first turn end began and by one read the two later turn ends share";

let open: Scene | undefined;
afterEach(async () => {
  await open?.close();
  open = undefined;
});

async function opened(options?: SceneOptions): Promise<Scene> {
  open = await scene(options);
  return open;
}

describe("the checkouts the engine watches", () => {
  after("registered")("are the one a session starts in, and not a worktree no session works in", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    expect(s.watched()).toEqual([s.main]);

    vi.mocked(opendir).mockClear();
    const unregistered = join(s.worktrees[1], "src", "person.py");
    await s.personWrites(unregistered, BREAKS);
    await a.turnEnd();
    expect((await a.next()).steers).toEqual([]);
    expect(listedUnder(s.worktrees[1])).toEqual([]);
    expect(s.auditsOf(unregistered)).toEqual([]);
    expect(s.watched()).toEqual([s.main]);
  });

  after("registered")("take in a checkout at the first call that runs there, by the folder its hook names", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const file = join(s.worktrees[0], "src", "made.py");
    const result = await a.run("python3 gen.py", () => writeFile(file, BREAKS), { cwd: s.worktrees[0], touches: file });
    expect([...result.steers, ...(await a.next()).steers]).toHaveLength(1);
    expect(s.watched()).toEqual([s.main, s.worktrees[0]]);
  });

  after("registered")("take in a checkout at the first file an edit tool names there", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const written = await a.write(join(s.worktrees[2], "src", "named.py"), BREAKS);
    expect(s.watched()).toEqual([s.main, s.worktrees[2]]);
    // A check that outlasts the write's one-second wait steers at the turn's end.
    expect([...written.steers, ...(await a.turnEnd()).steers]).toHaveLength(1);
  });

  after("registered")("let a checkout go when the last session working in it ends", { timeout: 90_000 }, async () => {
    const s = await opened();
    await s.session("c", s.main);
    const a = await s.session("a", s.worktrees[0]);
    const b = await s.session("b", s.worktrees[0]);
    expect(s.watched()).toEqual([s.main, s.worktrees[0]]);
    await a.end();
    expect(s.watched()).toEqual([s.main, s.worktrees[0]]);
    await b.end();
    expect(s.watched()).toEqual([s.main]);
  });

  after("registered")("let go at suspension of what a session's calls took in; its resumption takes in its start folder again", { timeout: 90_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    await a.write(join(s.worktrees[0], "src", "named.py"), BREAKS);
    expect(s.watched()).toEqual([s.main, s.worktrees[0]]);
    await a.suspend();
    expect(s.watched()).toEqual([]);
    await a.next();
    expect(s.watched()).toEqual([s.main]);
  });

  after("oneReader")("are read by one reader, however many sessions work in them", { timeout: 60_000 }, async () => {
    // A turn end answers once its ask is made, so the later ones answer while the first one's read is held.
    const s = await opened({ discoveryWaitMs: 0 });
    const a = await s.session("a", s.main);
    const src = join(s.main, "src");
    // The first turn's end reads the checkout whole once more where the watch follows the folders a read found (Linux).
    await a.turnEnd();
    await s.settle();
    vi.mocked(opendir).mockClear();
    // Two more sessions take the checkout as it was last read: their start lists nothing.
    const b = await s.session("b", s.main, { firstTurn: false });
    const c = await s.session("c", s.main, { firstTurn: false });
    await s.settle();
    expect(listedUnder(src), "listed by the start of a session that joins the checkout's reader").toEqual([]);
    await turnsEndWhileOneLists(s, a, [b, c]);
    expect(listedUnder(src), TWO_READS).toHaveLength(2);
  });

  it("after a restart, keep a shell write in a session's checkout its own at its next call", { timeout: 90_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.worktrees[0]);
    await s.restart();
    const file = join(s.worktrees[0], "src", "after.py");
    const result = await a.run("python3 gen.py", () => writeFile(file, BREAKS), { touches: file });
    expect([...result.steers, ...(await a.next()).steers]).toHaveLength(1);
    expect(s.auditsOf(file)).toEqual([expect.objectContaining({ sessionId: "a", mode: "steer" })]);
  });

  // A ledger written before sessions inside a checkout read it through its one reader keys a call's preimages from the
  // session's folder: after a restart the call's result is still measured from what the file held as it began.
  after("oneReader")("after a restart, measure a call of a session opened inside the checkout from the preimage an older ledger kept", { timeout: 90_000 }, async () => {
    const s = await opened();
    const src = join(s.main, "src");
    const file = join(src, "held.py");
    await writeFile(file, BREAKS);
    const b = await s.session("b", src);
    const write = await b.beginWrite(file, `${BREAKS}y = 2\n`);
    await s.restart();
    // The call as a ledger written before kept it: its preimage named from the session's folder, with no mark.
    const ledger = join(sessionDirectory(join(s.root, "sessions"), "b"), "events.jsonl");
    const lines = (await readFile(ledger, "utf8")).split("\n");
    const calls = lines.flatMap((line, index) => (line.includes(`"type":"policy-call"`) && line.includes("held.py") ? [index] : []));
    expect(calls).toHaveLength(1);
    const call = JSON.parse(lines[calls[0]!]!) as { preimages: Record<string, unknown>; preimagesFrom?: string };
    expect([Object.keys(call.preimages), call.preimagesFrom]).toEqual([["src/held.py"], "checkout"]);
    const { preimagesFrom: _from, ...older } = { ...call, preimages: { "held.py": call.preimages["src/held.py"] } };
    lines[calls[0]!] = JSON.stringify(older);
    await writeFile(ledger, lines.join("\n"));
    expect([...(await write.end()).steers, ...(await b.next()).steers]).toEqual([]);
    expect(s.auditsOf(file)).toEqual([expect.objectContaining({ sessionId: "b", ruleIds: [] })]);
  });

  // Nothing is watched between the restart and a session's next event: what changed meanwhile is first sight then,
  // as it is for what changed while the daemon was down.
  after("registered")("after a restart, are taken in again from a session's next event, and only its own", { timeout: 90_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.worktrees[0]);
    await s.restart();
    expect(s.watched()).toEqual([]);
    await a.next();
    expect(s.watched()).toEqual([s.worktrees[0]]);
  });

  // Sessions opened in a folder of a checkout another session reads join the checkout's reader: one read of the folder
  // serves them all, and what a session's command writes there is its own, audited once.
  after("oneReader")("are read by one reader for a session opened in a folder inside a checkout another session reads", { timeout: 90_000 }, async () => {
    // A turn end answers once its ask is made, so the later ones answer while the first one's read is held.
    const s = await opened({ discoveryWaitMs: 0 });
    const a = await s.session("a", s.main);
    const src = join(s.main, "src");
    const b = await s.session("b", src);
    const c = await s.session("c", src);
    await turnsEndWhileOneLists(s, a, [b, c]);
    expect(listedUnder(src), TWO_READS).toHaveLength(2);
    const file = join(src, "made.py");
    const told = await b.run("python3 gen.py", () => writeFile(file, BREAKS), { touches: file });
    expect([...told.steers, ...(await b.next()).steers]).toHaveLength(1);
    expect([...(await a.turnEnd()).steers, ...(await a.next()).steers]).toEqual([]);
    expect(s.auditsOf(file)).toEqual([expect.objectContaining({ sessionId: "b", mode: "steer" })]);
  });

  // Rerail's own records kept inside a checkout (`RERAIL_STORAGE_ROOT`) change at every event: no change of them is a
  // change a session's reader takes in.
  after("registered", "unattributed")("never read Rerail's own records kept inside a checkout", { timeout: 60_000 }, async () => {
    const s = await opened({ recordsIn: "rerail-records" });
    const a = await s.session("a", s.main);
    const records = join(s.main, "rerail-records");
    vi.mocked(opendir).mockClear();
    const stray = join(records, "stray.py");
    await s.personWrites(stray, BREAKS);
    await a.write(join(s.main, "src", "own.py"), CLEAN);
    await a.turnEnd();
    await a.next();
    expect(listedUnder(records)).toEqual([]);
    expect(s.auditsOf(stray)).toEqual([]);
  });
});
