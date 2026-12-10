import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join, sep } from "node:path";
import { getHeapSnapshot } from "node:v8";
import { expect, it, vi } from "vitest";
import { WorktreeView, WorktreeWalks } from "../../../../src/engine/code-rule/worktree-walks.js";
import { checkoutsAt, createBridge, git, registerBridgeCleanup, workingIn, workspace } from "./support/bridge-harness.js";

registerBridgeCleanup();

// Keep names long enough for V8 to slice them. The root names have no separators for Windows to replace.
const paths = Array.from({ length: 10 }, (_, file) => [
  `module_at_checkout_root_${file}.py`,
  `src/module_in_a_subdirectory_${file}.py`,
]).flat();

async function populate(root: string, watched: string): Promise<void> {
  for (const path of paths) {
    const file = join(root, path);
    await mkdir(dirname(file), { recursive: true });
    await writeFile(file, "value = 1\n");
  }
  git(root, "init", "--quiet");
  git(root, "add", ".");
  git(root, "commit", "--quiet", "-m", "seed");
  git(root, "worktree", "add", "--quiet", "--detach", watched);
}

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

// V8 labels every slice "(sliced string)". This array identifies the exact string nodes for the checked names.
class KeptNames extends Array<string> {}

/**
 * Counts slices only among names handed to the session by WorktreeView.take.
 * A name joined from a copied folder and a sliced basename does not count.
 * V8 records only the first 1,024 characters of each string, so the checkout prefix must appear there.
 * A root basename counts if the walk and another owner share the same slice.
 */
function countPathSlices(heap: HeapSnapshot, checkout: string, names: KeptNames): number {
  const { node_fields: nodes, node_types: [nodeKinds], edge_fields: edges, edge_types: [edgeKinds] } = heap.snapshot.meta;
  const type = nodes.indexOf("type");
  const name = nodes.indexOf("name");
  const edgeCount = nodes.indexOf("edge_count");
  const slice = nodeKinds.indexOf("sliced string");
  const object = nodeKinds.indexOf("object");
  const edgeType = edges.indexOf("type");
  const edgeName = edges.indexOf("name_or_index");
  const target = edges.indexOf("to_node");
  const internal = edgeKinds.indexOf("internal");
  const element = edgeKinds.indexOf("element");
  const parent = heap.strings.indexOf("parent");
  const arrayName = heap.strings.indexOf(KeptNames.name);
  expect(Math.min(type, name, edgeCount, slice, object, edgeType, edgeName, target, internal, element, parent, arrayName))
    .toBeGreaterThanOrEqual(0);

  const checked: number[] = [];
  const slices = new Set<number>();
  const prefix = `${checkout.replaceAll(sep, "/")}/`;
  let edge = 0;
  for (let node = 0; node < heap.nodes.length; node += nodes.length) {
    const end = edge + heap.nodes[node + edgeCount]! * edges.length;
    const kind = heap.nodes[node + type];
    const checkedNames = kind === object && heap.nodes[node + name] === arrayName;
    if (checkedNames || kind === slice) {
      for (; edge < end; edge += edges.length) {
        const child = heap.edges[edge + target]!;
        if (checkedNames && heap.edges[edge + edgeType] === element) checked.push(child);
        if (kind !== slice || heap.edges[edge + edgeType] !== internal || heap.edges[edge + edgeName] !== parent) continue;
        const text = heap.strings[heap.nodes[child + name]!]!;
        if (text.replaceAll(sep, "/").includes(prefix)) slices.add(node);
      }
    }
    edge = end;
  }
  expect(checked).toHaveLength(names.length);
  return new Set(checked.filter(node => slices.has(node))).size;
}

async function keptPathSlices(checkout: string, names: KeptNames): Promise<number> {
  const chunks: Buffer[] = [];
  for await (const chunk of getHeapSnapshot()) chunks.push(chunk);
  const heap: HeapSnapshot = JSON.parse(Buffer.concat(chunks).toString("utf8"));
  return countPathSlices(heap, checkout, names);
}

it("does not keep absolute file paths behind a watched checkout's relative paths", async () => {
  const folder = await workspace();
  const root = join(folder, "main");
  const watched = join(folder, "watched");
  await populate(root, watched);
  const walks = new WorktreeWalks({ gapMs: 0 });
  const bridge = createBridge(root, {
    openWorkspace: async () => undefined,
    acceptsPath: path => path.endsWith(".py"),
    auditGeneratedEdits: async (_session, { revision }) => ({ revision, disposition: "continue", violations: [], failures: [] }),
    close: async () => undefined,
    ...checkoutsAt(root, [watched]),
  }, { worktreeWalks: walks, checkouts: workingIn(watched) });
  const names = new KeptNames();
  // Drop the spy's recorded calls before taking the heap snapshot.
  {
    using take = vi.spyOn(WorktreeView.prototype, "take");
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    await walks.idle();
    const sources = take.mock.lastCall?.[1].sources;
    const keys = [...sources?.keys() ?? []];
    const valuePaths = Array.from(sources?.values() ?? [], source => source.path);
    const expected = [...paths].sort();
    expect(keys.sort()).toEqual(expected);
    expect(valuePaths.sort()).toEqual(expected);
    names.push(...keys, ...valuePaths);
  }
  expect(await keptPathSlices(watched, names)).toBe(0);
}, 30_000);
