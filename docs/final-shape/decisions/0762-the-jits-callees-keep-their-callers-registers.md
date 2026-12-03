# 0762: The JIT's callees keep their callers' registers wherever a caller keeps vectors across a call

Status: accepted (2026-12-02).

The w8 profile of `label_parents` after decision 0761 still spent 27% of its samples on the stack, against the
AOT's 16%. Most of it was `q` registers stored and loaded again in the loop of `phase_parents` that calls
`clif_f16_get` (its uniform version, decision 0759). The loop carries 8 lane values. The call is seldom made
(`clif_f16_get` itself has 1% of the samples), but its uniform version used the platform's convention. Under that
convention a value live across the call is the caller's to keep, and the register allocator stored each such value
where it was made, on every path, every round.

`pressure::keeps_callers` chose `CallConv::PreserveAll` only where a callee's callers keep more vector registers
across a call of it than the callee takes itself. `clif_f16_get` takes many, so it kept the platform's convention.
That compared what each side saves at one call. But the caller's stores are not at the call: they are where its
values are made, however seldom the call runs. The callee's saves (decision 0755's `PreserveAll`) run only when it is
called, and only for the registers it writes.

A callee now keeps its callers' registers wherever a caller keeps any vector register live across a call of it.
`tests::a_small_callee_keeps_its_callers_registers` still holds.

## Measured

`label_parents`, records / numbers / random, from `paths::the_label_parents_on_each_cpu_path`:

| | before (0761) | now |
|---|---|---|
| M3, instructions a node, w4 | 277 / 315 / 299 | 266 / 304 / 288 |
| M3, instructions a node, w8 | 211 / 243 / 247 | 206 / 238 / 241 |
| M3, instructions a node, w16 | 188 / 217 / 251 | 188 / 217 / 251 |
| M3, instructions a node, w32 | 200 / 217 / 305 | 199 / 216 / 304 |
| Zen 5, JIT w4, ns a node | 19.2 / 22.3 / 21.4 | 18.4 / 21.8 / 21.4 |
| Zen 5, JIT w16, ns a node | 11.3 / 12.3 / 14.8 | 11.1 / 12.0 / 14.6 |
| Zen 5, JIT w32, ns a node | 11.3 / 11.5 / 19.0 | 11.0 / 11.1 / 18.6 |

The Zen 5's figures are the better of two runs each; w8 there is level (12.9 / 14.8 / 15.5 against 12.9 / 15.0 /
16.0).

## Tried, not taken

Inlining `clif_f16_get` (`RERAIL_PATHS_INLINE=clif_f16_get`) is worse: 271 instructions a node at w8 against 211.
Inlined into a caller whose pointers are in lanes, its reads are gathers again, without the uniform version's one
load for every lane. Inlining `tape_parent` too stops the SSA builder.
