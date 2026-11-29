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

// The gate's operations (`rerail_uglycl::gate`).
#define UGLYCL_END 0u
#define UGLYCL_CONST 1u
#define UGLYCL_LOAD 2u
#define UGLYCL_STORE 3u
#define UGLYCL_ADD 4u
#define UGLYCL_SUB 5u
#define UGLYCL_MUL 6u
#define UGLYCL_DIV 7u
#define UGLYCL_CEILDIV 8u
#define UGLYCL_MIN 9u
#define UGLYCL_MAX 10u
#define UGLYCL_LT 11u
#define UGLYCL_LE 12u
#define UGLYCL_EQ 13u
#define UGLYCL_NE 14u
#define UGLYCL_GT 15u
#define UGLYCL_GE 16u
#define UGLYCL_AND 17u
#define UGLYCL_OR 18u
#define UGLYCL_NOT 19u
// The gate's stack (`gate::STACK`): the host checks every program's depth before it is run (`gate::depth`), and
// every slot it names against the control words.
#define UGLYCL_STACK 16u

typedef struct UglyclGateArgs {
    uint32_t n;
    uint32_t words;
} UglyclGateArgs;
UKL_REFLECT_STRUCT(UglyclGateArgs, n, words)

UKL_INLINE uint32_t uglycl_op(uint32_t op, uint32_t a, uint32_t b)
{
    switch (op) {
    case UGLYCL_ADD: return a + b;
    case UGLYCL_SUB: return a - b;
    case UGLYCL_MUL: return a * b;
    case UGLYCL_DIV: return b == 0u ? 0u : a / b;
    case UGLYCL_CEILDIV: return b == 0u ? 0u : a / b + (a % b != 0u ? 1u : 0u);
    case UGLYCL_MIN: return a < b ? a : b;
    case UGLYCL_MAX: return a > b ? a : b;
    case UGLYCL_LT: return a < b ? 1u : 0u;
    case UGLYCL_LE: return a <= b ? 1u : 0u;
    case UGLYCL_EQ: return a == b ? 1u : 0u;
    case UGLYCL_NE: return a != b ? 1u : 0u;
    case UGLYCL_GT: return a > b ? 1u : 0u;
    case UGLYCL_GE: return a >= b ? 1u : 0u;
    case UGLYCL_AND: return a != 0u && b != 0u ? 1u : 0u;
    case UGLYCL_OR: return a != 0u || b != 0u ? 1u : 0u;
    default: return 0u;
    }
}

// One thread runs the gate's `n` words of `code` over the run's `words` control words. A slot past them is not
// touched (the host refuses such a program first).
UKL_DEFINE_KERNEL(uglycl, uglycl_gate,
                  ARGS,     UglyclGateArgs, args,    ,
                  ROBUFFER, uint32_t,       code,    "[n]",
                  RWBUFFER, uint32_t,       control, "[words]",
                  GID0,     uint32_t,       t,       )
{
    if (t != 0u)
        return;
    uint32_t st[UGLYCL_STACK];
    uint32_t d = 0u;
    uint32_t i = 0u;
    while (i < args.n) {
        uint32_t op = code[i];
        if (op == UGLYCL_CONST || op == UGLYCL_LOAD || op == UGLYCL_STORE) {
            uint32_t v = i + 1u < args.n ? code[i + 1u] : 0u;
            i += 2u;
            if (op == UGLYCL_CONST) {
                if (d < UGLYCL_STACK)
                    st[d++] = v;
            } else if (op == UGLYCL_LOAD) {
                if (d < UGLYCL_STACK)
                    st[d++] = v < args.words ? control[v] : 0u;
            } else if (d > 0u) {
                uint32_t x = st[--d];
                if (v < args.words)
                    control[v] = x;
            }
            continue;
        }
        i += 1u;
        if (op == UGLYCL_NOT) {
            if (d > 0u)
                st[d - 1u] = st[d - 1u] == 0u ? 1u : 0u;
        } else if (d > 1u) {
            uint32_t b = st[--d];
            st[d - 1u] = uglycl_op(op, st[d - 1u], b);
        }
    }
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
