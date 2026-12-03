# 0758: The JIT's constants of static storage are their values

Status: accepted (2026-12-02).

A fresh w8 profile of `label_parents` on the M3, after decision 0757, showed `clif_f16_get` loading the same global
before each of its header reads and branching on it. The global is `tape_format`, the label passes' specialization
constant. `label::source()` defines
`clif_view(v,a)` as `(tape_format!=0u&&(a)==12u)?tape_format:(v)[(a)/4u]`, and on the CPU `UKL_CONSTANT_U32` declares
it `static const uint32_t tape_format = (UKL_CONSTANT_0)`, which is 16.

The AOT's Rust (`rs.rs`) folds a scalar load of a global to its bytes in the program's constant memory, so it has
`c(16).ne(c(0))`, and the test folds away. The JIT's SSA builder had no access to those bytes. So it kept a `Load` of
the `Global` each time, which Cranelift cannot merge across the stores between them.

## The change

`ssa::build` takes the program's constant memory (`Program::data`). A `Load` of a scalar (not a float, not a pointer)
directly from a `Global` is a `Const` of its bytes, normalised as a literal is (`ops::norm`): the same rule as the AOT's.
Every variable of static storage is `const` (`lower::global` refuses others), so nothing writes those bytes. A load at a
global plus an offset (an array's element) stays a load.

Test: `tests::a_constant_of_static_storage_is_its_value` holds that no load of a scalar constant's address is left, and
that the kernel runs as the interpreter does. Without the fold, it fails.

## Measured

`label_parents`, records / numbers / random, from `paths::the_label_parents_on_each_cpu_path`:

| | before (0757) | now |
|---|---|---|
| M3, instructions a node, w8 | 280 / 316 / 320 | 273 / 307 / 311 |
| M3, instructions a node, w32 | 241 / 260 / 356 | 238 / 257 / 351 |
| Zen 5, JIT w32, ns a node | 14.6 / 14.9 / 23.4 | 14.3 / 14.5 / 23.0 |

## Tried and dropped: one load for lanes that share an address

The AOT's `load` takes one load where every running lane's index is the same (`At::same`). The same test in the JIT,
with a branch to one load and a splat, cost more than it saved on `label_parents`. Measured in one run with the path
on and off, it was 253 / 270 / 373 instructions a node at w32 on the M3, against 241 / 260 / 356. It is not kept.
