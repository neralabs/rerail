import { type Dir, Dirent, existsSync } from "node:fs";
import * as fs from "node:fs/promises";
import { rename, unlink, writeFile } from "node:fs/promises";
import { basename, isAbsolute, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { expect, it, vi } from "vitest";
import { type ObservedSource, type SourceObservationCache } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import { RepositoryWorktreeWalks } from "../../../../src/engine/code-rule/worktree-walks.js";
import { effectOf } from "../../../support/engine/tool-effects.js";
import { linkFolder } from "../../../support/platform/links.js";
import {
  auditor, checkoutsAt, createBridge, git, passes, registerBridgeCleanup, releases, response, withoutSlotWaits, workingIn, workspace,
} from "./support/bridge-harness.js";
import { discovery, gitFileReads } from "./support/bridge-mocks.js";
import { CheckedStrings, readHeapStrings } from "./support/heap-strings.js";

vi.mock("node:fs/promises", async importOriginal => (await import("./support/bridge-mocks.js")).mockFsPromises(await importOriginal()));
vi.mock("../../../../src/engine/git-head-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitHeadReader(await importOriginal()));
vi.mock("../../../../src/engine/git-crlf-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitCrlfReader(await importOriginal()));

registerBridgeCleanup();

const path = "same_file_in_two_active_checkouts.py";

function resolvedFsPath(file: Parameters<typeof fs.open>[0]): string {
  return resolve(file instanceof URL ? fileURLToPath(file) : String(file));
}

function capture(observations: ReadonlyMap<string, ObservedSource> | undefined, strings: CheckedStrings): void {
  const found = [...observations ?? []].find(([key]) => key === path);
  if (found === undefined) throw new Error(`No observation of ${path}`);
  const [key, source] = found;
  expect(source.path).toBe(path);
  expect(source.digest).toBe("86b05bda3acae91a13cf140a2ab3571d5f90635bfe247a3b54420a6ab6736450");
  strings.push(key, source.path, source.digest!);
}

async function seedCheckouts(root: string, hasWalkDonor: boolean, gitFolder?: string) {
  const linked = join(root, "linked");
  await writeFile(join(root, path), "value = 1184\n");
  git(root, "init", "--quiet");
  git(root, "config", "core.autocrlf", "false");
  git(root, "add", path);
  git(root, "commit", "--quiet", "-m", "seed");
  if (gitFolder !== undefined) {
    await rename(join(root, ".git"), gitFolder);
    linkFolder(gitFolder, join(root, ".git"));
  }
  git(root, "worktree", "add", "--quiet", "--detach", linked);
  if (!hasWalkDonor) return { linked, receiver: linked };
  const receiver = join(root, "receiver");
  git(root, "worktree", "add", "--quiet", "--detach", receiver);
  // The first reader has the path but only the walked checkout has the digest the receiver reads.
  await writeFile(join(root, path), "value = 0\n");
  return { linked, receiver };
}

it.each(["a second session's baseline", "an unchanged walk"])("keeps the earlier observation on %s", async pass => {
  const root = await workspace();
  git(root, "init", "--quiet");
  await writeFile(join(root, path), "value = 1184\n");
  discovery.stamps.set(join(root, path), 1);
  const observations: SourceObservationCache = new Map();
  const repository = new RepositoryWorktreeWalks({ gapMs: 0 });
  const options = { observations, readers: repository.readers };
  const codeRules = auditor(async (_id, batch) => response(batch));
  const first = createBridge(root, codeRules, options);
  await first.openWorkspace("first");
  await first.settleWalk();
  const observed = () => repository.readers.at(root)?.state.observed.get(path);
  const earlier = observed();
  expect(earlier?.digest).toBeDefined();

  if (pass === "a second session's baseline") {
    await first.close();
    expect(observations.get(root)?.get(path)).toBe(earlier);
    const second = createBridge(root, codeRules, options);
    await second.openWorkspace("second");
    await second.settleWalk();
  } else {
    await first.checkpoint("turn");
    await first.settleWalk();
  }
  expect(observed()).toBe(earlier);
});

type Holder = "reader" | "walk";

async function capturePair(donor: Holder, recipient: Holder, strings: CheckedStrings): Promise<void> {
  const root = await workspace();
  const { linked, receiver } = await seedCheckouts(root, donor === "walk");
  const repository = new RepositoryWorktreeWalks({ gapMs: 0 });
  const options = { worktreeWalks: () => repository.of(root), readers: repository.readers };
  const codeRules = { ...auditor(async (_id, batch) => response(batch)), ...checkoutsAt(root, [linked, receiver]) };
  const visited = new Set<string>();
  if (donor === "walk") visited.add(linked);
  if (recipient === "walk") visited.add(receiver);
  const first = createBridge(root, codeRules, { ...options, checkouts: workingIn(...visited) });
  await first.openWorkspace("first");
  await first.settleWalk();
  await first.settleWorktreeWalk();
  if (recipient === "reader") {
    const second = createBridge(receiver, codeRules, options);
    await second.openWorkspace("second");
    await second.settleWalk();
  }
  const state = repository.readers.at(root)?.state;
  const walked = (folder: string) => state?.view.snapshot(basename(folder))?.sources;
  capture(donor === "walk" ? walked(linked) : state?.observed, strings);
  capture(recipient === "walk" ? walked(receiver) : repository.readers.at(receiver)?.state.observed, strings);
}

it("keeps one relative path and digest for each pair of checkout readers and walks", async () => {
  const pairs = [
    ["reader", "walk"],
    ["reader", "reader"],
    ["walk", "reader"],
    ["walk", "walk"],
  ] as const;
  const strings = new CheckedStrings();
  for (const [donor, recipient] of pairs) await capturePair(donor, recipient, strings);
  const kept = await readHeapStrings(strings);
  const counts = pairs.map(([donor, recipient], i) => {
    // Each pair marks two sets of three strings: the map key, the observation's path and its digest.
    const row = kept.slice(i * 6, (i + 1) * 6);
    const copies = new Set(row.map(({ node }) => node)).size;
    const absoluteBackings = new Set(row.flatMap(({ node, backing }) => backing !== undefined && isAbsolute(backing) ? [node] : [])).size;
    return { pair: `${donor} to ${recipient}`, copies, absoluteBackings };
  });
  expect(counts).toEqual(pairs.map(([donor, recipient]) => ({ pair: `${donor} to ${recipient}`, copies: 2, absoluteBackings: 0 })));
}, 30_000);

it("shares strings with a linked checkout when the main .git is a directory link", async () => {
  const root = await workspace();
  const { linked } = await seedCheckouts(root, false, join(await workspace(), "main.git"));
  const repository = new RepositoryWorktreeWalks({ gapMs: 0 });
  const codeRules = auditor(async (_id, batch) => response(batch));
  for (const checkout of [root, linked]) {
    const bridge = createBridge(checkout, codeRules, { readers: repository.readers });
    await bridge.openWorkspace(basename(checkout));
    await bridge.settleWalk();
  }

  const strings = new CheckedStrings();
  capture(repository.readers.at(root)?.state.observed, strings);
  capture(repository.readers.at(linked)?.state.observed, strings);
  expect(new Set((await readHeapStrings(strings)).map(({ node }) => node)).size).toBe(2);
}, 30_000);

it("shares strings restored after a deletion audit rejects", async () => {
  const root = await workspace();
  const { linked } = await seedCheckouts(root, false);
  const repository = new RepositoryWorktreeWalks({ gapMs: 0 });
  const options = { readers: repository.readers };
  const submitted = Promise.withResolvers<void>();
  const reject = Promise.withResolvers<void>();
  releases.push(reject.resolve);
  const codeRules = auditor(async (id, batch) => {
    if (id === "first" && batch.edits.some(edit => edit.path === path && edit.deleted === true)) {
      submitted.resolve();
      await reject.promise;
      throw new Error("Deletion audit rejected");
    }
    return response(batch);
  });
  const first = createBridge(root, codeRules, options);
  await first.openWorkspace("first");
  await first.settleWalk();
  await unlink(join(root, path));
  const turn = first.checkpoint("turn");
  passes.push(turn.catch(() => undefined));
  await submitted.promise;
  expect(repository.readers.at(root)?.state.observed.has(path)).toBe(false);

  const peer = createBridge(linked, codeRules, options);
  await peer.openWorkspace("peer");
  await peer.settleWalk();
  reject.resolve();
  await turn;
  await first.settleWalk();

  const strings = new CheckedStrings();
  capture(repository.readers.at(root)?.state.observed, strings);
  capture(repository.readers.at(linked)?.state.observed, strings);
  expect(new Set((await readHeapStrings(strings)).map(({ node }) => node)).size).toBe(2);
}, 30_000);

it("shares cached strings when a checkout reopens beside an active peer", async () => {
  const root = await workspace();
  const { linked } = await seedCheckouts(root, false);
  discovery.stamps.set(join(root, path), 1);
  const observations: SourceObservationCache = new Map();
  const repository = new RepositoryWorktreeWalks({ gapMs: 0 });
  const options = { observations, readers: repository.readers };
  const codeRules = auditor(async (_id, batch) => response(batch));

  const first = createBridge(root, codeRules, options);
  await first.openWorkspace("first");
  await first.settleWalk();
  await first.close();
  expect(observations.get(root)?.get(path)?.digest).toBeDefined();
  expect(repository.readers.at(root)).toBeUndefined();

  const peer = createBridge(linked, codeRules, options);
  await peer.openWorkspace("peer");
  await peer.settleWalk();
  const openSource = vi.fn(async () => undefined);
  discovery.opens.set(join(root, path), [openSource]);
  const reopened = createBridge(root, codeRules, options);
  await reopened.openWorkspace("reopened");
  await reopened.settleWalk();
  expect(openSource).not.toHaveBeenCalled();

  const strings = new CheckedStrings();
  capture(repository.readers.at(linked)?.state.observed, strings);
  capture(repository.readers.at(root)?.state.observed, strings);
  expect(new Set((await readHeapStrings(strings)).map(({ node }) => node)).size).toBe(2);
}, 30_000);

it("shares a resumed reader's held observation with a checkout opened during suspension", async () => {
  const root = await workspace();
  const { linked } = await seedCheckouts(root, false);
  await writeFile(join(root, path), "value = 0\n");
  const repository = new RepositoryWorktreeWalks({ gapMs: 0 });
  const options = { readers: repository.readers };
  const codeRules = auditor(async (_id, batch) => response(batch));
  const first = createBridge(root, codeRules, options);
  await first.openWorkspace("first");
  await first.settleWalk();
  await first.begin("edit", effectOf("write", { path }), { path });
  await writeFile(join(root, path), "value = 1184\n");
  await first.finish("edit");
  const resume = await first.walkResume();
  expect(resume?.held.get(path)).toBeDefined();
  await first.close();

  const peer = createBridge(linked, codeRules, options);
  await peer.openWorkspace("peer");
  await peer.settleWalk();
  let restored: ReadonlyMap<string, ObservedSource> | undefined;
  const resumed = createBridge(root, {
    ...codeRules,
    walkView: () => {
      restored ??= new Map(repository.readers.at(root)?.state.observed);
      return codeRules;
    },
  }, { ...options, resume: resume! });
  const lookup = Promise.withResolvers<void>();
  const release = Promise.withResolvers<void>();
  const gitEntry = join(root, ".git");
  let pending = true;
  releases.push(release.resolve);
  async function holdLookup(entry: Parameters<typeof fs.lstat>[0]): Promise<void> {
    if (!pending || resolvedFsPath(entry) !== gitEntry || gitFileReads.reading.includes(root)) return;
    pending = false;
    lookup.resolve();
    await release.promise;
  }
  const { lstat, stat } = fs;
  using holdLstat = vi.spyOn(fs, "lstat").mockImplementation(async (...args) => {
    await holdLookup(args[0]);
    return lstat(...args);
  });
  using holdStat = vi.spyOn(fs, "stat").mockImplementation(async (...args) => {
    await holdLookup(args[0]);
    return stat(...args);
  });
  const opening = resumed.openWorkspace("first");
  passes.push(opening.catch(() => undefined));
  await Promise.race([lookup.promise, opening.then(() => { throw new Error("The resume did not look up .git"); })]);
  const ready = await withoutSlotWaits(() => Promise.race([
    resumed.heldTextsRead().then(() => "fulfilled", () => "rejected"),
    new Promise<string>(resolve => setImmediate(() => resolve("pending"))),
  ]));
  release.resolve();
  await opening;
  await resumed.settleWalk();

  expect(ready).toBe("fulfilled");
  expect(restored?.get(path)).toEqual(resume?.held.get(path));
  const strings = new CheckedStrings();
  capture(restored, strings);
  capture(repository.readers.at(linked)?.state.observed, strings);
  expect(new Set((await readHeapStrings(strings)).map(({ node }) => node)).size).toBe(2);
}, 30_000);

async function walkLinked(root: string, linked: string) {
  const repository = new RepositoryWorktreeWalks({ gapMs: 0 });
  const codeRules = { ...auditor(async (_id, batch) => response(batch)), ...checkoutsAt(root, [linked]) };
  const reader = createBridge(root, codeRules, {
    worktreeWalks: () => repository.of(root), readers: repository.readers, checkouts: workingIn(linked),
  });
  await reader.openWorkspace("first");
  await reader.settleWalk();
  await reader.settleWorktreeWalk();
  return repository.readers.at(root)?.state;
}

async function expectSharedWalkStrings(root: string, linked: string): Promise<void> {
  const state = await walkLinked(root, linked);
  const strings = new CheckedStrings();
  capture(state?.observed, strings);
  capture(state?.view.snapshot(basename(linked))?.sources, strings);
  expect(new Set((await readHeapStrings(strings)).map(({ node }) => node)).size).toBe(2);
}

function changeListedEntry(dir: Dir, change: (entry: Dirent | null) => void): void {
  const read = dir.read.bind(dir);
  const iterate = dir[Symbol.asyncIterator].bind(dir);
  function next(): Promise<Dirent | null>;
  function next(callback: Parameters<Dir["read"]>[0]): void;
  function next(callback?: Parameters<Dir["read"]>[0]): Promise<Dirent | null> | void {
    if (callback) return read((error, entry) => { change(entry); callback(error, entry); });
    return read().then(entry => { change(entry); return entry; });
  }
  dir.read = next;
  dir[Symbol.asyncIterator] = async function* () {
    for await (const entry of { [Symbol.asyncIterator]: iterate }) {
      change(entry);
      yield entry;
    }
    return undefined;
  };
}

it("shares paths and digests from the real .git file when the listing reports a .GIT folder", async () => {
  const root = await workspace();
  const { linked } = await seedCheckouts(root, false);
  const { opendir, readdir } = fs;
  let advertised = false;
  // Change only the Git entry. Its parent path, the rest of the listing and exact-name lookups stay real.
  const change = (entry: Dirent<string | Buffer> | null): void => {
    if (entry?.name !== ".git") return;
    Object.assign(entry, { name: ".GIT", isFile: () => false, isDirectory: () => true });
    advertised = true;
  };
  using openListing = vi.spyOn(fs, "opendir").mockImplementation(async (folder, options) => {
    const dir = await opendir(folder, options);
    if (resolvedFsPath(folder) === linked) changeListedEntry(dir, change);
    return dir;
  });
  using readListing = vi.spyOn(fs, "readdir").mockImplementation(async (folder, options) => {
    const entries = await readdir(folder, options);
    if (resolvedFsPath(folder) === linked) for (const entry of entries) if (entry instanceof Dirent) change(entry);
    return entries;
  });
  await expectSharedWalkStrings(root, linked);
  expect(advertised).toBe(true);
}, 30_000);

it("shares paths and digests after renaming the real Git file to .GIT", async context => {
  const root = await workspace();
  const { linked } = await seedCheckouts(root, false);
  const lower = join(linked, ".git");
  await rename(lower, join(linked, ".GIT"));
  if (!existsSync(lower)) context.skip("requires case-insensitive lookups");
  expect(await fs.readdir(linked)).toContain(".GIT");
  await expectSharedWalkStrings(root, linked);
}, 30_000);

it("looks up the common Git folder once when a scanned checkout contains a linked checkout", async () => {
  const root = await workspace();
  const { linked } = await seedCheckouts(root, false);
  git(root, "worktree", "add", "--quiet", "--detach", join(linked, "nested"));
  const common = join(root, ".git", "worktrees", basename(linked), "commondir");
  const { open, readFile } = fs;
  let reads = 0;
  // A handle that returns contents counts once, even if it reads in chunks and reads again at EOF.
  const unreadHandles = new WeakSet<fs.FileHandle>();
  const isScanRead = (file: Parameters<typeof open>[0]) =>
    resolvedFsPath(file) === common && !gitFileReads.reading.includes(linked);
  using byPath = vi.spyOn(fs, "readFile").mockImplementation(async (...args) => {
    const [file] = args;
    const fromHandle = typeof file === "object" && "fd" in file;
    const byName = !fromHandle && isScanRead(file);
    const contents = await readFile(...args);
    if (contents.length > 0 && (byName || (fromHandle && unreadHandles.delete(file)))) reads += 1;
    return contents;
  });
  using byHandle = vi.spyOn(fs, "open").mockImplementation(async (...args) => {
    const tracked = isScanRead(args[0]);
    const handle = await open(...args);
    if (!tracked) return handle;
    unreadHandles.add(handle);
    const { readFile, read, readv } = handle;
    const count = <Args extends unknown[], Result extends { bytesRead: number } | string | Buffer>(
      readContents: (...args: Args) => Promise<Result>,
    ) => async (...args: Args): Promise<Result> => {
      const result = await readContents(...args);
      const length = typeof result === "object" && "bytesRead" in result ? result.bytesRead : result.length;
      if (length > 0 && unreadHandles.delete(handle)) reads += 1;
      return result;
    };
    vi.spyOn(handle, "readFile").mockImplementation(count(readFile.bind(handle)));
    vi.spyOn(handle, "read").mockImplementation(count(read.bind(handle)));
    vi.spyOn(handle, "readv").mockImplementation(count(readv.bind(handle)));
    return handle;
  });
  await walkLinked(root, linked);
  expect(reads).toBe(1);
});
