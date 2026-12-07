// ukl/uglycl.h: UglyCL's runtime on the device (decision 0731 §2): what a program decides there, between its kernels'
// launches, over the run's control words (the words, the queues' control words, each condition's flag, each gated
// launch's counts, each launch by kind's arms, each room's capacity and need). The host reads them only through the
// driver, at a park (§3: after a launch that writes a room) and at the run's end (decision 1).
//
// - `uglycl_gate`: one thread runs a gate's program (`rerail_uglycl::gate`, a stack machine of u32s, whose reference
//   is `gate::run`): a condition's flag, a loop's flag, a launch's counts (an indirect launch's threadgroups).
// - `uglycl_seed`: a queue's slots from a buffer's items (stored + 1, the rest empty: a stale slot would be taken),
//   and its control words at the start (head 0, tail and active the items, overflow 0, base 0).
// - `uglycl_kind_count`, `uglycl_kind_scatter`: a launch by kind, compacted (§4): each arm's items counted, then
//   scattered at its arm's cursor, so that each arm's kernel is launched over its own items alone.
// - `uglycl_kind_item`: an arm kernel's thread's item, compacted or strided (the arm's block of 8 control words: its
//   form, code, start, count, the list's length, its cursor).
// - `uglycl_room_take`, `uglycl_grow`: a room's elements taken at its need, and a short room's grow (§3).
// - `uglycl_fill`: a phase's reset (§3): a buffer it reads and writes, its default before each run of the phase.
// - `uglycl_segment_fix`: a segmented scan from a global one.

#pragma once
#include <ukl/bits.h>
#include <ukl/uglycl/gate.h>

typedef struct UglyclGateArgs {
    uint32_t n;
    uint32_t words;
} UglyclGateArgs;
UKL_REFLECT_STRUCT(UglyclGateArgs, n, words)

// One thread runs the gate's `n` words of `code` over the run's `words` control words (`ukl/uglycl/gate.h`). A slot
// past them is not touched (the host refuses such a program first).
#define UGLYCL_K_CODE(i) code[i]
#define UGLYCL_K_CTL(v) control[v]
UKL_DEFINE_KERNEL(uglycl, uglycl_gate,
                  ARGS,     UglyclGateArgs, args,    ,
                  ROBUFFER, uint32_t,       code,    "[n]",
                  RWBUFFER, uint32_t,       control, "[words]",
                  GID0,     uint32_t,       t,       )
{
    if (t != 0u)
        return;
    uint32_t why;
    UGLYCL_GATE_RUN(UGLYCL_K_CODE, args.n, UGLYCL_K_CTL, args.words, why);
    (void)why;
}

typedef struct UglyclGateTailArgs {
    uint32_t n;
    uint32_t words;
    uint32_t tail_counts;
} UglyclGateTailArgs;
UKL_REFLECT_STRUCT(UglyclGateTailArgs, n, words, tail_counts)

// One thread runs the gate's `n` words of `code` and immediately tail-launches the gated kernel at
// `&control[args.tail_counts]` via `ukl_tail_launch` (eliminating the CUDA indirect trampoline hop).
UKL_DEFINE_KERNEL(uglycl, uglycl_gate_tail,
                  ARGS,     UglyclGateTailArgs, args,    ,
                  ROBUFFER, uint32_t,           code,    "[n]",
                  RWBUFFER, uint32_t,           control, "[words]",
                  GID0,     uint32_t,           t,       )
{
    if (t != 0u)
        return;
    uint32_t why;
    UGLYCL_GATE_RUN(UGLYCL_K_CODE, args.n, UGLYCL_K_CTL, args.words, why);
    (void)why;
    ukl_tail_launch(&control[args.tail_counts]);
}

typedef struct UglyclSeedArgs {
    uint32_t n;
    uint32_t capacity;
} UglyclSeedArgs;
UKL_REFLECT_STRUCT(UglyclSeedArgs, n, capacity)

// A queue's slots: item `i` of `from` for `i` below `n`, the rest empty; its control words by thread 0. A thread a
// slot, over the capacity.
UKL_DEFINE_KERNEL(uglycl, uglycl_seed,
                  ARGS,     UglyclSeedArgs, args,    ,
                  ROBUFFER, uint32_t,       from,    "[n]",
                  RWBUFFER, uint32_t,       slots,   "[capacity]",
                  RWBUFFER, uint32_t,       control, "[8]",
                  GID0,     uint32_t,       i,       )
{
    if (i < args.capacity)
        slots[i] = i < args.n ? from[i] + 1u : 0u;
    if (i == 0u) {
        control[0] = 0u;
        control[1] = args.n;
        control[2] = args.n;
        control[3] = 0u;
        control[4] = 0u;
    }
}

typedef struct UglyclKindArgs {
    uint32_t n;
    uint32_t base;
    uint32_t arms;
} UglyclKindArgs;
UKL_REFLECT_STRUCT(UglyclKindArgs, n, base, arms)

// Each arm's count of the list's items of its code (the arm's block at `base + 8 * arm`: its code at 1, its count at
// 3). A thread an item.
UKL_DEFINE_KERNEL(uglycl, uglycl_kind_count,
                  ARGS,     UglyclKindArgs, args,    ,
                  ROBUFFER, uint32_t,       kinds,   "[n]",
                  RWBUFFER, uint32_t,       control, "[base + 8 * arms]",
                  GID0,     uint32_t,       i,       )
{
    if (i >= args.n)
        return;
    uint32_t k = kinds[i];
    for (uint32_t a = 0u; a < args.arms; a++)
        if (control[args.base + 8u * a + 1u] == k)
            ukl_atomic_add(&control[args.base + 8u * a + 3u], 1u);
}

// Each item of an arm's code written at its arm's cursor (at 5, from its start), in `sel`. Within an arm the items
// are in no order: an arm's kernel is one launch over them all.
UKL_DEFINE_KERNEL(uglycl, uglycl_kind_scatter,
                  ARGS,     UglyclKindArgs, args,    ,
                  ROBUFFER, uint32_t,       kinds,   "[n]",
                  RWBUFFER, uint32_t,       control, "[base + 8 * arms]",
                  RWBUFFER, uint32_t,       sel,     "[n]",
                  GID0,     uint32_t,       i,       )
{
    if (i >= args.n)
        return;
    uint32_t k = kinds[i];
    for (uint32_t a = 0u; a < args.arms; a++)
        if (control[args.base + 8u * a + 1u] == k)
            sel[ukl_atomic_add(&control[args.base + 8u * a + 5u], 1u)] = i;
}

// An arm kernel's thread `t`'s item, from its rows `kindSel` and `kindInfo`: compacted (`info[0]` 1), the `t`th of
// its range of `sel` (`info[2]` on, `info[3]` of them); strided (0), item `t` of the list itself (`sel` is the
// kinds), where it is of the arm's code (`info[1]`) and below the list's length (`info[4]`).
UKL_INLINE bool uglycl_kind_item(UKL_GLOBAL const uint32_t* sel, UKL_GLOBAL const uint32_t* info, uint32_t t, UKL_PRIVATE uint32_t* item)
{
    if (info[0] != 0u) {
        if (t >= info[3])
            return false;
        *item = sel[info[2] + t];
        return true;
    }
    if (t >= info[4] || sel[t] != info[1])
        return false;
    *item = t;
    return true;
}

typedef struct UglyclSegmentArgs {
    uint32_t n;
    uint32_t segments;
} UglyclSegmentArgs;
UKL_REFLECT_STRUCT(UglyclSegmentArgs, n, segments)

// A segmented exclusive scan from the global one: `out[i]` = the sum of `in[offsets[s]..i]`, `s` the segment of `i`
// (the last whose offset is at most `i`), from `scanned`, the global exclusive scan of `in`. Offsets rise, the first 0.
UKL_DEFINE_KERNEL(uglycl, uglycl_segment_fix,
                  ARGS,     UglyclSegmentArgs, args,    ,
                  ROBUFFER, uint32_t,          scanned, "[n + 1]",
                  ROBUFFER, uint32_t,          offsets, "[segments + 1]",
                  RWBUFFER, uint32_t,          out,     "[n]",
                  GID0,     uint32_t,          i,       )
{
    if (i >= args.n)
        return;
    // The last segment whose start is at most `i`: lo's offset is at most i, hi's above it.
    uint32_t lo = 0u, hi = args.segments;
    for (uint32_t turn = 0u; turn < 32u && hi - lo > 1u; turn++) {
        uint32_t mid = lo + (hi - lo) / 2u;
        if (offsets[mid] <= i)
            lo = mid;
        else
            hi = mid;
    }
    out[i] = scanned[i] - scanned[offsets[lo]];
}

// Decision 0731 §3: a room's control words (`room.control`, a launch's row of 2 `uint32_t`) are its capacity and its
// need, in its elements. `n` taken at the need: their first, or `UGLYCL_SHORT` where they pass the capacity, and then
// the kernel writes none of them. The need counts them still: the run parks after the launch, grows the room to what
// it needed and runs the launch again.
#define UGLYCL_SHORT 0xffffffffu
UKL_INLINE uint32_t uglycl_room_take(UKL_GLOBAL uint32_t* room, uint32_t n)
{
    uint32_t at = ukl_atomic_add(&room[1], n);
    return at + n <= room[0] ? at : UGLYCL_SHORT;
}

typedef struct UglyclGrowArgs {
    uint32_t n;
} UglyclGrowArgs;
UKL_REFLECT_STRUCT(UglyclGrowArgs, n)

// A room's grow: what the launches before the short one wrote (its first `n` words), in the grown room, which the
// launches after bind in its place (the old one is released at the run's end).
UKL_DEFINE_KERNEL(uglycl, uglycl_grow,
                  ARGS,     UglyclGrowArgs, args, ,
                  ROBUFFER, uint32_t,       from, "[n]",
                  RWBUFFER, uint32_t,       to,   "[n]",
                  GID0,     uint32_t,       i,    )
{
    if (i < args.n)
        to[i] = from[i];
}

typedef struct UglyclFillArgs {
    uint32_t n;
    uint32_t value;
} UglyclFillArgs;
UKL_REFLECT_STRUCT(UglyclFillArgs, n, value)

// Decision 0731 §3: a phase's reset, its buffer's first `n` 32-bit words each its default, before each run of the
// phase (a buffer the phase both reads and writes, `#:accumulates`).
UKL_DEFINE_KERNEL(uglycl, uglycl_fill,
                  ARGS,     UglyclFillArgs, args, ,
                  RWBUFFER, uint32_t,       out,  "[n]",
                  GID0,     uint32_t,       i,    )
{
    if (i < args.n)
        out[i] = args.value;
}
