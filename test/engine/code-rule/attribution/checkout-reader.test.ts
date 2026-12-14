import { describe, expect, it } from "vitest";
import { CheckoutReaders, MAX_HANDED_FILES } from "../../../../src/engine/code-rule/attribution/checkout-reader.js";

const change = (path: string, stamp: number | undefined, after: string | undefined) => ({ checkout: "/repo", path, stamp, before: undefined, after });

describe("CheckoutReaders", () => {
  it("makes one reader for a folder, which sessions joining take as it is, and drops it as the last leaves", () => {
    const readers = new CheckoutReaders<{ reads: number }, string>();
    let opened = 0;
    const open = () => ({ reads: ++opened });
    const first = readers.join("/repo", "a", open);
    const second = readers.join("/repo", "b", open);
    expect([first.opened, second.opened, second.reader]).toEqual([true, false, first.reader]);
    expect(first.reader.state).toEqual({ reads: 1 });
    expect(first.reader.members).toEqual(["a", "b"]);
    expect(readers.leave(first.reader, "a")).toBe(false);
    // The next session reads through it as the first one left.
    expect(readers.at("/repo")?.members).toEqual(["b"]);
    expect(readers.leave(first.reader, "b")).toBe(true);
    expect(readers.reads("/repo")).toBe(false);
    expect(readers.join("/repo", "c", open).reader.state).toEqual({ reads: 2 });
  });

  it("makes a new reader for a session opening as the last one's is dropped", () => {
    const readers = new CheckoutReaders<object, string>();
    const { reader } = readers.join("/repo", "a", () => ({}));
    readers.drop(reader);
    expect(readers.join("/repo", "b", () => ({})).opened).toBe(true);
    expect(readers.leave(reader, "a")).toBe(true);
    expect(readers.at("/repo")?.members).toEqual(["b"]);
  });

  it("hands each change once, by file, stamp and the digest it left, whichever reader finds it", () => {
    const readers = new CheckoutReaders<object, string>();
    expect(readers.hand(change("/repo/a.py", 10, "x"))).toBe(true);
    expect(readers.hand(change("/repo/a.py", 10, "x"))).toBe(false);
    expect(readers.hand(change("/repo/a.py", 20, "y"))).toBe(true);
    expect(readers.hand(change("/repo/a.py", 30, undefined))).toBe(true);
    // A failed audit is handed again by the next read.
    readers.unhand("/repo/a.py");
    expect(readers.hand(change("/repo/a.py", 30, undefined))).toBe(true);
  });

  it("takes a tool result's reading with no stamp, and a walk's of the digest it left, for one change", () => {
    const readers = new CheckoutReaders<object, string>();
    expect(readers.hand(change("/repo/w/a.py", undefined, "x"))).toBe(true);
    expect(readers.hand(change("/repo/w/a.py", 10, "x"))).toBe(false);
    expect(readers.hand(change("/repo/w/a.py", 20, "y"))).toBe(true);
    // A file gone, or unread, has no digest to tell its changes apart by: only the same stamp is the same change.
    expect(readers.hand(change("/repo/w/a.py", undefined, undefined))).toBe(true);
    expect(readers.hand(change("/repo/w/a.py", 30, undefined))).toBe(true);
    expect(readers.hand(change("/repo/a.py", 30, undefined))).toBe(true);
  });

  it(`keeps the last change handed of at most ${MAX_HANDED_FILES} files`, () => {
    const readers = new CheckoutReaders<object, string>();
    for (let file = 0; file <= MAX_HANDED_FILES; file += 1) readers.hand(change(`/repo/${file}.py`, 1, "x"));
    expect(readers.hand(change("/repo/0.py", 1, "x"))).toBe(true);
    expect(readers.hand(change(`/repo/${MAX_HANDED_FILES}.py`, 1, "x"))).toBe(false);
  });

  it("keeps who the change last handed went to, through a reading of the same change, until another change", () => {
    const readers = new CheckoutReaders<object, string>();
    readers.hand(change("/repo/a.py", undefined, "x"));
    readers.attributed("/repo/a.py", [{ sessionId: "a" }]);
    expect(readers.hand(change("/repo/a.py", 10, "x"))).toBe(false);
    expect(readers.lastHanded("/repo/a.py")).toEqual({ stamp: 10, after: "x", agents: [{ sessionId: "a" }] });
    readers.hand(change("/repo/a.py", 20, "y"));
    expect(readers.lastHanded("/repo/a.py")).toEqual({ stamp: 20, after: "y" });
  });

  it("finds each open session's member until it exits", () => {
    const readers = new CheckoutReaders<object, string>();
    readers.enter("a", "bridge-a");
    readers.enter("a", "bridge-a2");
    readers.exit("a", "bridge-a");
    expect(readers.session("a")).toBe("bridge-a2");
    expect([...readers.sessions()]).toEqual(["bridge-a2"]);
    readers.exit("a", "bridge-a2");
    expect(readers.session("a")).toBeUndefined();
  });
});
