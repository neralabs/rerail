import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { getHeapSnapshot } from "node:v8";
import { expect, it, vi } from "vitest";
import { type ObservedSource } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import { RepositoryWorktreeWalks, WorktreeView } from "../../../../src/engine/code-rule/worktree-walks.js";
import { auditor, checkoutsAt, createBridge, git, registerBridgeCleanup, response, workingIn, workspace } from "./support/bridge-harness.js";

registerBridgeCleanup();

const path = "same_file_in_two_active_checkouts.py";

interface HeapSnapshot {
  readonly snapshot: { readonly meta: {
    readonly node_fields: string[];
    readonly edge_fields: string[];
    readonly edge_types: [string[], ...unknown[]];
  } };
  readonly nodes: number[];
  readonly edges: number[];
  readonly strings: string[];
}

// V8 labels sliced strings alike. The marker lets the snapshot identify the exact strings by their array edges.
class CheckedStrings extends Array<string> {}

async function retainedCopies(strings: CheckedStrings): Promise<number> {
  const chunks: Buffer[] = [];
  for await (const chunk of getHeapSnapshot()) chunks.push(chunk);
  const heap: HeapSnapshot = JSON.parse(Buffer.concat(chunks).toString("utf8"));
  const { node_fields: nodes, edge_fields: edges, edge_types: [kinds] } = heap.snapshot.meta;
  const name = nodes.indexOf("name");
  const count = nodes.indexOf("edge_count");
  const type = edges.indexOf("type");
  const target = edges.indexOf("to_node");
  const element = kinds.indexOf("element");
  const marker = heap.strings.indexOf(CheckedStrings.name);
  const ids: number[] = [];
  let edge = 0;
  for (let node = 0; node < heap.nodes.length; node += nodes.length) {
    const end = edge + heap.nodes[node + count]! * edges.length;
    if (heap.nodes[node + name] === marker) {
      for (; edge < end; edge += edges.length) {
        if (heap.edges[edge + type] === element) ids.push(heap.edges[edge + target]!);
      }
    }
    edge = end;
  }
  expect(ids).toHaveLength(strings.length);
  return new Set(ids).size;
}

function capture(observations: ReadonlyMap<string, ObservedSource> | undefined, strings: CheckedStrings): void {
  const found = [...observations ?? []].find(([key]) => key === path);
  if (found === undefined) throw new Error(`No observation of ${path}`);
  const [key, source] = found;
  expect(source.path).toBe(path);
  expect(source.digest).toBe("86b05bda3acae91a13cf140a2ab3571d5f90635bfe247a3b54420a6ab6736450");
  strings.push(key, source.path, source.digest!);
}

it.each(["walk", "reader"])("keeps one relative path and digest for a file shared with a checkout's %s", async layout => {
  const root = await workspace();
  const linked = join(root, "linked");
  await writeFile(join(root, path), "value = 1184\n");
  git(root, "init", "--quiet");
  git(root, "config", "core.autocrlf", "false");
  git(root, "add", path);
  git(root, "commit", "--quiet", "-m", "seed");
  git(root, "worktree", "add", "--quiet", "--detach", linked);
  const repository = new RepositoryWorktreeWalks({ gapMs: 0 });
  const options = { worktreeWalks: () => repository.of(root), readers: repository.readers };
  const codeRules = { ...auditor(async (_id, batch) => response(batch)), ...checkoutsAt(root, [linked]) };
  const first = createBridge(root, codeRules, { ...options, checkouts: workingIn(...(layout === "walk" ? [linked] : [])) });
  const strings = new CheckedStrings();
  {
    using take = vi.spyOn(WorktreeView.prototype, "take");
    await first.openWorkspace("first");
    await first.settleWalk();
    await first.settleWorktreeWalk();
    capture(repository.readers.at(root)?.state.observed, strings);
    if (layout === "walk") {
      capture(take.mock.lastCall?.[1].sources, strings);
    } else {
      const second = createBridge(linked, codeRules, options);
      await second.openWorkspace("second");
      await second.settleWalk();
      capture(repository.readers.at(linked)?.state.observed, strings);
    }
  }
  expect(strings[2]).toBe(strings[5]);
  expect(await retainedCopies(strings)).toBe(2);
}, 30_000);
