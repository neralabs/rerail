import { describe, expect, it } from "vitest";

interface Provenance { rule: string; path: string }

function provenanceFor(root: string, n: number): Provenance[] {
  return Array.from({ length: n }, (_, i) => ({ rule: `rule-${i}`, path: `${root}/file-${i}.ts` }));
}

function dedupe(entries: Provenance[]): Provenance[] {
  const seen = new Map<string, Provenance>();
  for (const entry of entries) seen.set(`${entry.rule}:${entry.path}`, entry);
  return [...seen.values()];
}

function clock(work: () => void): number {
  const t0 = Date.now();
  work();
  return Date.now() - t0;
}

describe("provenance dedupe", () => {
  it("grows linearly with the number of entries", () => {
    const small = provenanceFor("/home/dev/app", 10_000);
    const large = provenanceFor("/home/dev/app", 100_000);

    const smallTook = Math.max(1, clock(() => dedupe(small)));
    const largeTook = clock(() => dedupe(large));
    const ratio = largeTook / smallTook;

    expect(dedupe(large)).toHaveLength(100_000);
    expect(ratio).toBeLessThan(15);
  });
});
