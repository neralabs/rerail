import { Dir, existsSync } from "node:fs";
import { rename, writeFile } from "node:fs/promises";
import { basename, isAbsolute, join } from "node:path";
import { getHeapSnapshot } from "node:v8";
import { expect, it, vi } from "vitest";
import { type ObservedSource, type SourceObservationCache } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import { RepositoryWorktreeWalks } from "../../../../src/engine/code-rule/worktree-walks.js";
import { effectOf } from "../../../support/engine/tool-effects.js";
import { auditor, checkoutsAt, createBridge, git, registerBridgeCleanup, response, workingIn, workspace } from "./support/bridge-harness.js";

registerBridgeCleanup();

const path = "same_file_in_two_active_checkouts.py";

interface HeapSnapshot {
  readonly snapshot: { readonly meta: {
    readonly node_fields: string[];
    readonly node_types: [string[], ...unknown[]];
    readonly edge_fields: string[];
    readonly edge_types: [string[], ...unknown[]];
  } };
  readonly nodes: number[];
  readonly edges: number[];
  readonly strings: string[];
}

// V8 labels sliced strings alike. The marker finds the retained strings; their parent edges show what they keep alive.
class CheckedStrings extends Array<string> {}

async function retainedStrings(strings: CheckedStrings): Promise<{ copies: number; absoluteBackings: number }> {
  const chunks: Buffer[] = [];
  for await (const chunk of getHeapSnapshot()) chunks.push(chunk);
  const heap: HeapSnapshot = JSON.parse(Buffer.concat(chunks).toString("utf8"));
  const { node_fields: nodes, node_types: [nodeKinds], edge_fields: edges, edge_types: [kinds] } = heap.snapshot.meta;
  const name = nodes.indexOf("name");
  const count = nodes.indexOf("edge_count");
  const type = edges.indexOf("type");
  const target = edges.indexOf("to_node");
  const edgeName = edges.indexOf("name_or_index");
  const element = kinds.indexOf("element");
  const internal = kinds.indexOf("internal");
  const parent = heap.strings.indexOf("parent");
  const marker = heap.strings.indexOf(CheckedStrings.name);
  const typeOf = nodes.indexOf("type");
  const sliced = nodeKinds.indexOf("sliced string");
  const ids: number[] = [];
  const absolute = new Set<number>();
  let edge = 0;
  for (let node = 0; node < heap.nodes.length; node += nodes.length) {
    const end = edge + heap.nodes[node + count]! * edges.length;
    if (heap.nodes[node + name] === marker || heap.nodes[node + typeOf] === sliced) {
      for (; edge < end; edge += edges.length) {
        const to = heap.edges[edge + target]!;
        if (heap.nodes[node + name] === marker && heap.edges[edge + type] === element) ids.push(to);
        if (heap.edges[edge + type] === internal && heap.edges[edge + edgeName] === parent
          && isAbsolute(heap.strings[heap.nodes[to + name]!]!)) absolute.add(node);
      }
    }
    edge = end;
  }
  expect(ids).toHaveLength(strings.length);
  const copies = new Set(ids);
  return { copies: copies.size, absoluteBackings: [...copies].filter(id => absolute.has(id)).length };
}

function capture(observations: ReadonlyMap<string, ObservedSource> | undefined, strings: CheckedStrings): void {
  const found = [...observations ?? []].find(([key]) => key === path);
  if (found === undefined) throw new Error(`No observation of ${path}`);
  const [key, source] = found;
  expect(source.path).toBe(path);
  expect(source.digest).toBe("86b05bda3acae91a13cf140a2ab3571d5f90635bfe247a3b54420a6ab6736450");
  strings.push(key, source.path, source.digest!);
}

async function seedCheckouts(root: string, hasWalkDonor: boolean) {
  const linked = join(root, "linked");
  await writeFile(join(root, path), "value = 1184\n");
  git(root, "init", "--quiet");
  git(root, "config", "core.autocrlf", "false");
  git(root, "add", path);
  git(root, "commit", "--quiet", "-m", "seed");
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

it.each([
  { donor: "reader", recipient: "walk" },
  { donor: "reader", recipient: "reader" },
  { donor: "walk", recipient: "reader" },
  { donor: "walk", recipient: "walk" },
])("keeps one relative path and digest from $donor to $recipient", async ({ donor, recipient }) => {
  const root = await workspace();
  const { linked, receiver } = await seedCheckouts(root, donor === "walk");
  const repository = new RepositoryWorktreeWalks({ gapMs: 0 });
  const options = { worktreeWalks: () => repository.of(root), readers: repository.readers };
  const codeRules = { ...auditor(async (_id, batch) => response(batch)), ...checkoutsAt(root, [linked, receiver]) };
  const visited = new Set<string>();
  if (donor === "walk") visited.add(linked);
  if (recipient === "walk") visited.add(receiver);
  const first = createBridge(root, codeRules, { ...options, checkouts: workingIn(...visited) });
  const strings = new CheckedStrings();
  await first.openWorkspace("first");
  await first.settleWalk();
  await first.settleWorktreeWalk();
  const state = repository.readers.at(root)?.state;
  const walked = (folder: string) => state?.view.snapshot(basename(folder))?.sources;
  capture(donor === "walk" ? walked(linked) : state?.observed, strings);
  if (recipient === "walk") {
    capture(walked(receiver), strings);
  } else {
    const second = createBridge(receiver, codeRules, options);
    await second.openWorkspace("second");
    await second.settleWalk();
    capture(repository.readers.at(receiver)?.state.observed, strings);
  }
  expect(strings[2]).toBe(strings[5]);
  const { copies, absoluteBackings } = await retainedStrings(strings);
  expect(copies).toBe(2);
  expect(absoluteBackings).toBe(0);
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
  const resumed = createBridge(root, codeRules, { ...options, resume: resume! });
  await resumed.openWorkspace("first");
  await resumed.settleWalk();

  const strings = new CheckedStrings();
  capture(repository.readers.at(linked)?.state.observed, strings);
  capture(repository.readers.at(root)?.state.observed, strings);
  expect((await retainedStrings(strings)).copies).toBe(2);
}, 30_000);

// On a case-sensitive test volume, model only the listing spelling. Lookups and Git still use the real .git file.
async function listUppercaseGit(root: string) {
  const lower = join(root, ".git");
  const upper = join(root, ".GIT");
  await rename(lower, upper);
  if (existsSync(lower)) return undefined;
  await rename(upper, lower);
  const iterate = Dir.prototype[Symbol.asyncIterator];
  return vi.spyOn(Dir.prototype, Symbol.asyncIterator).mockImplementation(async function* (this: Dir) {
    for await (const entry of iterate.call(this)) {
      if (this.path === root && entry.name === ".git") entry.name = ".GIT";
      yield entry;
    }
    return undefined;
  });
}

it("shares paths and digests when the linked checkout lists its Git file as .GIT", async () => {
  const root = await workspace();
  const { linked } = await seedCheckouts(root, false);
  using listing = await listUppercaseGit(linked);
  const repository = new RepositoryWorktreeWalks({ gapMs: 0 });
  const codeRules = { ...auditor(async (_id, batch) => response(batch)), ...checkoutsAt(root, [linked]) };
  const reader = createBridge(root, codeRules, {
    worktreeWalks: () => repository.of(root), readers: repository.readers, checkouts: workingIn(linked),
  });
  await reader.openWorkspace("first");
  await reader.settleWalk();
  await reader.settleWorktreeWalk();

  const state = repository.readers.at(root)?.state;
  const strings = new CheckedStrings();
  capture(state?.observed, strings);
  capture(state?.view.snapshot(basename(linked))?.sources, strings);
  expect((await retainedStrings(strings)).copies).toBe(2);
}, 30_000);
