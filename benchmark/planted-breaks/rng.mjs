// Seeded PRNG (mulberry32) matching the load harness so every run sees the same field and session script.

export function random(seed) {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** An exponential wait with mean `mean`, at least `floor`. */
export function exponential(rng, mean, floor = 0) {
  return Math.max(floor, -Math.log(1 - rng()) * mean);
}

export function pick(rng, items) {
  return items[Math.floor(rng() * items.length)];
}

/** One key of `weights` ({key: weight}), chosen in proportion to its weight. */
export function weighted(rng, weights) {
  const entries = Object.entries(weights);
  let roll = rng() * entries.reduce((sum, [, weight]) => sum + weight, 0);
  for (const [key, weight] of entries) {
    roll -= weight;
    if (roll < 0) return key;
  }
  return entries[entries.length - 1][0];
}
