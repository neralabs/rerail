# 0761: A chunked kernel's regions make integer arithmetic of the thread's ids again

Status: accepted (2026-12-02).

The w8 profile after decision 0760 still had `label_parents`' load `up[lane * 32 + b]` in the pointer-jumping loop
as an indexed gather (26 instructions for 8 lanes), not as decision 0760's strided form. Its index `lane * 32` is
made before the loop, in an earlier region of the chunked kernel. A region kept it in the save area and read it
back, and a value read back has no steps (`Cg::begin`), so its lanes were not known to be evenly apart.

A region already makes some values again rather than keep them (`ssa::remade`): constants, arguments, addresses,
the group's sizes, the thread's ids, and casts of them. That now includes integer `+`, `-`, `*`, `<<`, `>>`, `&`,
`|` and `^` of such values. Each is a vector operation or two at the region's start, and its steps are known again.
The load takes 13 instructions, a base and a constant `add` for each lane, as in the AOT's Rust.

Test: `tests::an_index_made_before_a_barrier_is_evenly_apart_after_it`. An index `lid * 12` is made before a
barrier and used after it. At 4 to 32 lanes the code has at most 4 addresses of a lane's index scaled; with the
index kept, it had 11, 20 and 36 at 4, 8 and 16 lanes.

## Measured

`label_parents`, records / numbers / random, from `paths::the_label_parents_on_each_cpu_path`:

| | before (0760) | now |
|---|---|---|
| M3, instructions a node, w8 | 211 / 243 / 247 | 211 / 243 / 247 |
| M3, instructions a node, w16 | 187 / 216 / 250 | 188 / 217 / 251 |
| Zen 5, JIT w8, ns a node | 14.0 / 15.3 / 16.5 | 12.9 / 14.8 / 15.5 |
| Zen 5, JIT w16, ns a node | 12.5 / 13.2 / 16.1 | 11.3 / 12.3 / 14.8 |

The M3 runs about as many instructions as before: those the strided load saves go into making the values again
at each region's start. The Zen 5 runs w8 and w16 7 to 10% faster. w32 is not chunked, so this change does not
touch it.

## Seen, not done

The copy loop at the kernel's end, `if (gw < shape.recursive) for (b = 0; b < 32; b++) parents[gw * 32 + b] =
up[lane * 32 + b]`, keeps `b` in lanes. The SSA's `assign` writes a variable under a mask as `Select(mask, new,
old)`, so `b` has no steps and the loop's load and store are indexed (49 and 40 instructions at w8). The AOT keeps
`b` uniform: the tape's level of the condition `b < 32` is uniform. A write under the lanes a variable first got a
value in needs no `Select`. But the SSA builder knows a variable by its bytes, which variables of scopes apart
share, and the vector tape numbers variables by their inlined call, so it cannot find a variable's first value
soundly. It needs the declaration in the tape. The loop is about 5% of the w8 profile.
