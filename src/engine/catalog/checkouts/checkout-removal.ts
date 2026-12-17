import { dirname, resolve, sep } from "node:path";

type Removed = (path: string) => boolean;
type Removal = "missing" | "pruned";
type Release = (removed: Removed, reason: Removal) => void;

/** The daemon prunes on a different connection from the sessions. A folder's lifetime spans both. */
// not checkout-keyed: the subscribers themselves, removed when their owners close.
const holders = new Set<Release>();

/** Subscribe for the holder's lifetime. A reader or catalog calls the returned function on close. */
export function onCheckoutRemoval(release: Release): () => void {
  holders.add(release);
  return () => { holders.delete(release); };
}

/** Keep the release rule with the map, including how its key names a path. */
export function checkoutRecords(records: Pick<Map<string, unknown>, "keys" | "delete">, pathOf: (key: string) => string | undefined = key => key): () => void {
  return onCheckoutRemoval(removed => {
    for (const key of records.keys()) {
      const path = pathOf(key);
      if (path !== undefined && removed(path)) records.delete(key);
    }
  });
}

function keyOf(path: string): string {
  const absolute = resolve(path);
  return sep === "/" ? absolute : absolute.toLowerCase();
}

/** Test each stored path once, not once per checkout in a large pruning pass. No disk access. */
export function releaseCheckouts(roots: Iterable<string>, reason: Removal): void {
  const gone = new Set(Array.from(roots, keyOf));
  if (gone.size === 0) return;
  const removed = (path: string): boolean => {
    for (let here = keyOf(path); ; here = dirname(here)) {
      if (gone.has(here)) return true;
      if (dirname(here) === here) return false;
    }
  };
  for (const release of holders) release(removed, reason);
}
