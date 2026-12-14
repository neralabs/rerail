import { getHeapSnapshot } from "node:v8";
import { expect } from "vitest";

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

/** V8 labels every slice alike. One live marker array identifies the exact string nodes under test. */
export class CheckedStrings extends Array<string> {}

interface HeapString {
  readonly node: number;
  readonly backing: string | undefined;
}

/**
 * Reads the marked strings in array order. Only slices report backing text: the first 1,024 characters V8 gives for
 * the direct parent. This does not reveal an absolute backing behind a joined string.
 */
export async function readHeapStrings(names: CheckedStrings): Promise<readonly HeapString[]> {
  const chunks: Buffer[] = [];
  for await (const chunk of getHeapSnapshot()) chunks.push(chunk);
  const heap: HeapSnapshot = JSON.parse(Buffer.concat(chunks).toString("utf8"));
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
  const arrayName = heap.strings.indexOf(CheckedStrings.name);
  expect(Math.min(type, name, edgeCount, slice, object, edgeType, edgeName, target, internal, element, parent, arrayName))
    .toBeGreaterThanOrEqual(0);

  const checked: number[] = [];
  const readElements = (start: number, end: number): void => {
    for (let edge = start; edge < end; edge += edges.length) {
      if (heap.edges[edge + edgeType] === element) checked[heap.edges[edge + edgeName]!] = heap.edges[edge + target]!;
    }
  };
  const backings = new Map<number, string>();
  const readBacking = (node: number, start: number, end: number): void => {
    for (let edge = start; edge < end; edge += edges.length) {
      if (heap.edges[edge + edgeType] === internal && heap.edges[edge + edgeName] === parent) {
        const child = heap.edges[edge + target]!;
        backings.set(node, heap.strings[heap.nodes[child + name]!]!);
      }
    }
  };
  let edge = 0;
  for (let node = 0; node < heap.nodes.length; node += nodes.length) {
    const end = edge + heap.nodes[node + edgeCount]! * edges.length;
    const kind = heap.nodes[node + type];
    if (kind === object && heap.nodes[node + name] === arrayName) readElements(edge, end);
    if (kind === slice) readBacking(node, edge, end);
    edge = end;
  }
  expect(checked).toHaveLength(names.length);
  expect(Object.keys(checked)).toHaveLength(names.length);
  return checked.map(node => ({ node, backing: backings.get(node) }));
}
