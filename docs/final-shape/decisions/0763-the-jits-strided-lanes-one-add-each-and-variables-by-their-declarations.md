# 0763: The JIT's strided lanes one add each, and its variables by their declarations

Status: accepted (2026-12-03).

The w8 profile of `label_parents` on the M3, after decision 0762, has its hottest code in `phase_parents`' rounds of
pointer jumping (`for (b) { e = up[lane*32 + b]; if (...) continue; ... }`) and in the kernel's last loop, which
copies each word's 32 entries (`parents[gw*32 + b] = up[lane*32 + b]`). This record removes four kinds of
instruction there that the AOT's code has no counterpart for.

## Each lane of a strided row one add past the first

Each strided load of the round loop took three instructions a lane for its address:

```
mov x0, #256 ; add x0, x0, x14, lsl #2 ; add x23, x12, x0
```

`cl` makes each lane's address as `at + k` (decision 0760), with `at = (base + c) + (b << 2)`. Cranelift's rewrite
of `((a + b) + c) + d` into `(a + b) + (c + d)` (patched in 0567 not to fire when `c` is a constant) fired with `d`
the lane's constant. This made `(b << 2) + k`, a sum of its own at each lane. The rule now also leaves the sum alone
when `d` is a constant. So each lane is `add xN, at, #k`, with `at` made once a pass (`PATCHES.md`).

## A constant divisor tests nothing

`x / 32u` and `x % 32u` in lanes tested the divisor for 0 and branched to the kernel's failure. The divisor was a
constant, so the test was `icmp 32 == 0`. Cranelift folds that to 0 but keeps the branch, so each division left a
`mov x3, #0 ; cbnz x3` in the loop. `div_lanes` and `u_div` now make no test for a constant divisor that is not 0.

## `if (c) continue;` is masks only

A side of a masked branch that only leaves (`break`, `continue`) changes only masks. Before, it was still guarded: a
branch on `any` of the lanes taking it. The loop then tested `any` again, of the lanes left. That made two
reductions and two branches each pass. `ssa::Fb::only_exit` finds such a side, and the branch runs it without a
guard.

## Variables by their declarations

The SSA builder knew a variable only by its place in the frame. A write where some lanes run was a select of the
new value in those lanes and the old value in the others, which is the SIMT rule. A variable declared in a loop's
body was no exception: its "old" value was the last pass's. So `j` and `jw` of the round loop were each a
`bitselect` with a value carried round the loop, and their copies rotated through registers at the loop's end.

The vector tape now records a declaration:

- **`Store [type, declares]`:** `lower` sets `declares` on the store of a declaration's value when it covers the
  whole variable. An element of an initializer list does not. The SSA writes it in every lane, with no select:
  - A lane that does not run the declaration is outside the variable's scope, or not yet in it, so it reads no
    earlier value of it.
  - Variables in different scopes may share a place, but each has its own number in the tape (instance and
    declaration, `vector::var`).
- **Scoped selects.** The SSA records the lanes running at each declaration (by place and number,
  `decl_cur`). It tags each select of a later write of that variable with them (`scoped`). Once phis are resolved
  (`finish`), a select whose lanes are the declaration's is its new value: no lane outside them has the variable.
  - The kernel's last loop is the case: `if (gw < shape.recursive) for (uint32_t b = 0u; b < 32u; b++)`.
  - Its counter is declared and stepped under the same lanes, so it is one value. That makes the copy's load
    strided (decision 0760), not a gather.

## A pointer's first lane taken once

A call of a function that has a uniform-pointer version (decision 0759) tests whether each pointer argument in lanes
is the same in every running lane: each lane against the first running lane's. The version's call then took that
first lane again, and so did a second call with the same pointer. At 64-bit lanes each take stores the pointer's four
vectors to the stack and loads one lane back. Now the version's call passes the values the test took
(`ssa::Fb::call`). `simplify`'s value numbering also takes in `First`: two of the same value under the same lanes
are one, where the first dominates the second. Its lane can be any running lane, so the two must agree, and as one
value they do.

## Measured

`label_parents`, records / numbers / random, from `paths::the_label_parents_on_each_cpu_path`:

| | before (0762) | now |
|---|---|---|
| M3, instructions a node, w4 | 266 / 304 / 288 | 241 / 270 / 258 |
| M3, instructions a node, w8 | 206 / 238 / 241 | 184 / 207 / 211 |
| M3, instructions a node, w16 | 188 / 217 / 251 | 161 / 182 / 210 |
| M3, instructions a node, w32 | 199 / 216 / 304 | 170 / 181 / 247 |
| M3, JIT w16, ns a node | — | 8.5 / 9.7 / 11.5 |

The AOT is 89 / 111 / 95 instructions a node at w8.

What remains of the JIT's excess in the profile is mostly in `phase_parents`' first loop, which reads each node's
tape slot. Each lane's 64-bit document pointer is four vectors at w8, and they are spilled.

The Zen 5 could not be measured this round: its guest's cloud sign-in had expired. The crate's tests ran on another
x86-64 host with AVX2 instead.

## Tests

- `tests::a_loops_rows_evenly_apart_are_each_one_add_past_the_first`: a loop's strided loads, and a masked loop's
  strided stores at its counter. It asserts that no width adds scaled addresses, and that the SSA has no select.
  Without the rewrite's guard and the scoped selects it found 17 / 29 / 53 / 100 scaled addresses at 4 / 8 / 16 / 32
  lanes.
- `tests::a_continue_alone_is_a_mask_and_a_declaration_drops_the_last_pass`:
  - A loop with `if (c) continue;` has as many `any` tests as the same loop written `if (!c) { ... }`.
  - Only the sum's select is carried round the loop. The declared `j`'s is not.
  - Each part fails without its change.
- `tests::a_division_by_a_constant_tests_no_divisor`: the code calls no failure. Without the change it found 4
  calls at each width on the M3.
- `tests::a_structure_copied_from_a_buffer_is_read_where_it_lies` also asserts that each first lane is taken once.
