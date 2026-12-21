/**
 * Seeded randomness for the upgrade path's property tests: mulberry32, as `repository-registry.test.ts` draws its
 * trees, so a seed names one case on every machine and every run. A failing property prints its seed; the fuzz
 * workflow runs the same properties over many more seeds (`upgradeSeeds`).
 */

/** Draws from one seed. */
export interface Random {
  /** A number in [0, 1). */
  next(): number;
  /** An integer in [low, high]. */
  int(low: number, high: number): number;
  /** True with probability `p`. */
  chance(p: number): boolean;
  pick<T>(items: readonly T[]): T;
  /** Each of `items` with probability `p`, in their order. */
  subset<T>(items: readonly T[], p?: number): T[];
  shuffle<T>(items: readonly T[]): T[];
}

export function random(seed: number): Random {
  let state = seed >>> 0;
  const next = (): number => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4_294_967_296;
  };
  const int = (low: number, high: number): number => low + Math.floor(next() * (high - low + 1));
  return {
    next,
    int,
    chance: p => next() < p,
    pick: items => {
      if (items.length === 0) throw new Error("pick from no items");
      return items[int(0, items.length - 1)]!;
    },
    subset: (items, p = 0.5) => items.filter(() => next() < p),
    shuffle: items => {
      const copy = [...items];
      for (let index = copy.length - 1; index > 0; index -= 1) {
        const other = int(0, index);
        [copy[index], copy[other]] = [copy[other]!, copy[index]!];
      }
      return copy;
    },
  };
}

/**
 * The seeds a property runs: `RERAIL_UPGRADE_SEEDS` (`<first>-<last>`, as the fuzz workflow sets it), else
 * `1..count`, the fast tier's.
 */
export function upgradeSeeds(count: number): number[] {
  const named = process.env.RERAIL_UPGRADE_SEEDS;
  const match = named === undefined ? null : /^(\d+)-(\d+)$/u.exec(named);
  if (named !== undefined && match === null) throw new Error(`RERAIL_UPGRADE_SEEDS must be <first>-<last>, not ${named}`);
  const [first, last] = match === null ? [1, count] : [Number(match[1]), Number(match[2])];
  return Array.from({ length: last - first + 1 }, (_, index) => first + index);
}
