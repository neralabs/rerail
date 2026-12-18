import { existsSync } from "node:fs";
import * as fs from "node:fs/promises";
import { rename, unlink, writeFile } from "node:fs/promises";
import { basename, isAbsolute, join } from "node:path";
import { expect, it, vi } from "vitest";
import { type ObservedSource, type SourceObservationCache } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import { RepositoryWorktreeWalks } from "../../../../src/engine/code-rule/worktree-walks.js";
import { effectOf } from "../../../support/engine/tool-effects.js";
import { linkFolder } from "../../../support/platform/links.js";
import {
  auditor, checkoutsAt, createBridge, git, passes, registerBridgeCleanup, releases, response, withoutSlotWaits, workingIn, workspace,
} from "./support/bridge-harness.js";
import { discovery } from "./support/bridge-mocks.js";
import { CheckedStrings, readHeapStrings } from "./support/heap-strings.js";

vi.mock("node:fs/promises", async importOriginal => (await import("./support/bridge-mocks.js")).mockFsPromises(await importOriginal()));
vi.mock("../../../../src/engine/git-head-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitHeadReader(await importOriginal()));
vi.mock("../../../../src/engine/git-crlf-reader.js", async importOriginal => (await import("./support/bridge-mocks.js")).mockGitCrlfReader(await importOriginal()));

registerBridgeCleanup();

const path = "same_file_in_two_active_checkouts.py";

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

// The deletion is the agent's command's, so its audit runs, and fails.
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
  await first.begin("shell-1", effectOf("Bash", { command: `rm ${path}` }), { command: `rm ${path}` });
  await unlink(join(root, path));
  const turn = first.finish("shell-1");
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
  releases.push(release.resolve);
  discovery.lstats.set(join(root, ".git"), [async () => {
    lookup.resolve();
    await release.promise;
  }]);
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

async function expectSharedWalkStrings(state: Awaited<ReturnType<typeof walkLinked>>, linked: string): Promise<void> {
  const strings = new CheckedStrings();
  capture(state?.observed, strings);
  capture(state?.view.snapshot(basename(linked))?.sources, strings);
  expect(new Set((await readHeapStrings(strings)).map(({ node }) => node)).size).toBe(2);
}

it("shares paths and digests from the real .git file when the listing reports a .GIT folder", async () => {
  const root = await workspace();
  const { linked } = await seedCheckouts(root, false);
  const { opendir } = fs;
  let advertised = false;
  using openListing = vi.spyOn(fs, "opendir").mockImplementation(async folder => {
    const dir = await opendir(folder);
    if (folder !== linked) return dir;
    // Change only the listed entry. Looking up .git by name still finds the real file.
    const entries = dir[Symbol.asyncIterator]();
    dir[Symbol.asyncIterator] = async function* () {
      for await (const entry of entries) {
        if (entry.name === ".git") {
          Object.assign(entry, { name: ".GIT", isFile: () => false, isDirectory: () => true });
          advertised = true;
        }
        yield entry;
      }
      return undefined;
    };
    return dir;
  });
  const state = await walkLinked(root, linked);
  expect(advertised).toBe(true);
  await expectSharedWalkStrings(state, linked);
}, 30_000);

it("shares paths and digests after renaming the real Git file to .GIT", async context => {
  const root = await workspace();
  const { linked } = await seedCheckouts(root, false);
  const lower = join(linked, ".git");
  await rename(lower, join(linked, ".GIT"));
  if (!existsSync(lower)) context.skip("requires case-insensitive lookups");
  expect(await fs.readdir(linked)).toContain(".GIT");
  await expectSharedWalkStrings(await walkLinked(root, linked), linked);
}, 30_000);

it("looks up the common Git folder once when a scanned checkout contains a linked checkout", async () => {
  const root = await workspace();
  const { linked } = await seedCheckouts(root, false);
  git(root, "worktree", "add", "--quiet", "--detach", join(linked, "nested"));
  const common = join(root, ".git", "worktrees", basename(linked), "commondir");
  // Each read of a Git file starts with one `stat` of it, which tells a regular file from a pipe.
  using stat = vi.spyOn(fs, "stat");
  await walkLinked(root, linked);
  expect(stat.mock.calls.filter(([file]) => file === common)).toHaveLength(1);
});
