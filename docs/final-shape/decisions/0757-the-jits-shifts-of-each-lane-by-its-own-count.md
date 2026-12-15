# 0757: The JIT's shifts of each lane by its own count

Status: accepted (2026-12-02).

The w8 profile of `label_parents` on the M3, after decision 0756, showed `clif_f16_get` making each mask
`(1 << bits) - 1` one lane at a time. Each 64-bit lane was extracted, shifted as a scalar (`and`, `lsl`), and put
back (`dup`, `mov v.d[1]`). The cause is in Cranelift: a vector's `ishl` takes one scalar amount for every lane. So
`cl` sent a shift by each lane's own count through `per_lane`.

## The instructions

rerail's Cranelift gains `ishl_lanes x, y`, `ushr_lanes x, y` and `sshr_lanes x, y`. Each shifts each lane of `x` by
the same lane of `y`. Each amount must be below the lane's bits: the caller masks it, and a larger amount's result is
whatever the target gives.

- **AArch64:** `ushl` for the left shift. For the right shifts, `ushl` or `sshl` by the negated amount (NEON shifts
  right by a negative count). Every lane size works.
- **x86-64:** AVX2's `vpsllvd`/`vpsllvq`, `vpsrlvd`/`vpsrlvq` and `vpsravd`, at 128 bits and at 256 (added to the
  assembler's `wide.rs`). AVX2 has no signed right shift of 64-bit lanes, which needs AVX-512's `vpsravq`. At 256 bits,
  `split_wide` keeps the forms it has whole.

`cl` uses them for `<<` and `>>` by a lane value wherever the target has them (`lane_shifts`). It masks the count to
the value's bits first, as the kernel's language does. The scalar path stays for the rest: a signed right shift of
64-bit lanes on x86, and x86 without AVX2.

The same round also drops the add of a zero base in `at_lanes`, so a widened integer's `At` no longer adds a splat
of 0 to each part.

Tests:
- `tests::lane_shifts_shift_each_lane_by_its_own_count` covers 128 bits, on both targets;
- `wide_tests::lane_shifts_of_256_bits_shift_each_lane_by_its_own_count` covers 256 bits, on x86 with AVX2.

## Measured

`label_parents`, records / numbers / random, from `paths::the_label_parents_on_each_cpu_path`:

| | before (0756) | now |
|---|---|---|
| M3, instructions a node, w32 | 248 / 266 / 367 | 241 / 260 / 356 |
| M3, instructions a node, w8 | 287 / 323 / 329 | 280 / 316 / 320 |
| Zen 5, JIT w32, ns a node | 15.7 / 15.9 / 25.2 | 14.6 / 14.9 / 23.4 |

The M3's times in this run were all slower, the AOT's included (4.9 against 4.3 ns a node), so its instruction counts
are the comparison there.
