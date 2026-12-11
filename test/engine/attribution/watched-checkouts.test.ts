/**
 * Which checkouts the engine watches and reads (docs/attribution-registry.md, "Registered checkouts"): each checkout a
 * session works in, once, whichever session registered it, and no other. "Works in": where the session started, where
 * a call ran by the folder its hook names, where an edit tool named a file. A checkout stays registered while the
 * session lives; suspension or the session's end lets it go, and the last session to let a checkout go stops its watch.
 */
import type * as FsPromises from "node:fs/promises";
import { opendir, readFile, writeFile } from "node:fs/promises";
import { join, sep } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { BREAKS, CLEAN, type Scene, type SceneOptions, scene } from "./support/attribution-scene.js";
import { after } from "./support/slices.js";
import { sessionDirectory } from "../../../src/runtime/index.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

vi.mock("node:fs/promises", async importOriginal => {
  const actual = await importOriginal<typeof FsPromises>();
  return { ...actual, opendir: vi.fn(actual.opendir) };
});

/** The folders at or under `root` the engine listed since the last `mockClear`. */
function listedUnder(root: string): string[] {
  return vi.mocked(opendir).mock.calls.map(([folder]) => String(folder)).filter(folder => folder === root || folder.startsWith(`${root}${sep}`));
}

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
    expect((await a.write(join(s.worktrees[2], "src", "named.py"), BREAKS)).steers).toHaveLength(1);
    expect(s.watched()).toEqual([s.main, s.worktrees[2]]);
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
    const s = await opened();
    const a = await s.session("a", s.main);
    const src = join(s.main, "src");
    // The first turn's end reads the checkout whole once more where the watch follows the folders a read found (Linux).
    await a.turnEnd();
    await s.settle();
    vi.mocked(opendir).mockClear();
    // A second session takes the checkout as it was last read: its start lists nothing.
    const b = await s.session("b", s.main, { firstTurn: false });
    await s.settle();
    expect(listedUnder(src)).toEqual([]);
    // A call of each session makes its turn's end read the checkout whole; two turns that end together are one read.
    const round = async (): Promise<void> => {
      await Promise.all([a.run("ls", async () => undefined), b.run("ls", async () => undefined)]);
      await s.settle();
      vi.mocked(opendir).mockClear();
      await Promise.all([a.turnEnd(), b.turnEnd()]);
      await s.settle();
    };
    // Measured from the second round: where the watch follows the folders a read found (Linux), the first round's call
    // results read the checkout whole once more, and its turns' end finds nothing left to read.
    await round();
    await round();
    expect(listedUnder(src)).toHaveLength(1);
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

  // A session opened in a folder of a checkout another session reads joins the checkout's reader: the folder is read
  // once, and what the session's command writes there is its own, audited once.
  after("oneReader")("are read by one reader for a session opened in a folder inside a checkout another session reads", { timeout: 90_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const src = join(s.main, "src");
    const b = await s.session("b", src);
    const round = async (): Promise<void> => {
      await Promise.all([a.run("ls", async () => undefined), b.run("ls", async () => undefined)]);
      await s.settle();
      vi.mocked(opendir).mockClear();
      await Promise.all([a.turnEnd(), b.turnEnd()]);
      await s.settle();
    };
    await round();
    await round();
    expect(listedUnder(src)).toHaveLength(1);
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

  after("registered")("stops watching a worktree removed while the session is open", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const [worktree] = s.worktrees;
    await a.write(join(worktree, "src", "named.py"), CLEAN);
    expect(s.watched()).toEqual([s.main, worktree]);

    await removeFolder(worktree);
    await a.turnEnd();
    await s.settle();
    expect(s.watched()).toEqual([s.main]);
  });
});
