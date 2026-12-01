// ukl/delta/op.h: what every kernel of a delta operation's UKL version shares (decision 0736): its head, its slots'
// blocks, and a block's words, read and written where they lie. The layouts are the twins' (`<ukl/delta/layout.h>`,
// generated from them). Included first by every `delta_exec/ukl/*.uglykl`.
#pragma once
#include <ukl/clif.h>
#include <ukl/blocks.h>
#include <ukl/group.h>
#include <ukl/delta/layout.h>

// A block's bytes, where they lie: a slot's, or one a slot refers to, found by its id in the launch's table.
typedef CLIF_BLOCK_SPACE uint8_t* Blk;
typedef CLIF_BLOCK_SPACE const uint8_t* CBlk;

// The launch's table as a kernel reads it (decision 0749): the table (`tab`, its rows each a block's reference, its
// descriptor and offset) and the launch's bound blocks (`UKL_BLOCKS`) a reference is resolved against, in registers.
// Made once a thread (`DELTA_TAB`), and passed by value (`DT`): a value the vector code's uniformity follows, as it
// does not a pointer to a thread's own record.
typedef struct DeltaTab {
    CBlk tab;
    UklBlocks B;
} DeltaTab;
#define DT DeltaTab

// A kernel's `DeltaTab`, made whole by one call and only read after: every lane's the same, so what is read through it
// is the group's, as the table's buffer was.
UKL_INLINE DeltaTab delta_tab(CBlk tab, CLIF_BLOCK_SPACE uint8_t* b0, CLIF_BLOCK_SPACE uint8_t* b1, CLIF_BLOCK_SPACE uint8_t* b2,
                              CLIF_BLOCK_SPACE uint8_t* b3, CLIF_BLOCK_SPACE uint8_t* b4, CLIF_BLOCK_SPACE uint8_t* b5,
                              CLIF_BLOCK_SPACE uint8_t* b6, CLIF_BLOCK_SPACE uint8_t* b7, CLIF_BLOCK_SPACE uint8_t* b8,
                              CLIF_BLOCK_SPACE uint8_t* b9, CLIF_BLOCK_SPACE uint8_t* b10, CLIF_BLOCK_SPACE uint8_t* b11,
                              CLIF_BLOCK_SPACE uint8_t* b12, CLIF_BLOCK_SPACE uint8_t* b13, CLIF_BLOCK_SPACE uint8_t* b14,
                              CLIF_BLOCK_SPACE uint8_t* b15, CLIF_BLOCK_SPACE uint8_t* b16, CLIF_BLOCK_SPACE uint8_t* b17,
                              CLIF_BLOCK_SPACE uint8_t* b18, CLIF_BLOCK_SPACE uint8_t* b19, UKL_GLOBAL const uint32_t* d) {
    DeltaTab s;
    s.tab = tab;
    s.B = ukl_blocks(b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, b17, b18, b19, d);
    return s;
}

// A launch's phases run as one command on the device (`rerail_delta_device`, `OnDevice::program`): each phase's count
// kernel writes its items and sizes the phase's dispatch from them, and the phase runs over that grid, with no wait
// for the host between. A phase that runs again (`Across::Rounds`) is queued up to its bound on turns, each followed by
// its `again` kernel, which sizes the next turn's dispatch, or none after the last.
//
// Every kernel takes the same arguments: the launch's device table, the slots' block ids, the params' bytes, its
// phase (`ph.k`), the launch's control words (`ctl`: each phase's count, whether it runs, its grid, its turns run) and
// its meter: its slots' capacities, the room its items need (`reach`), its fronts (`claim`), its refusal and whether
// it overflowed.
#define DELTA_PHASES 32u
#define DELTA_COUNT_AT 0u
#define DELTA_GO_AT DELTA_PHASES
#define DELTA_GRID_AT (2u * DELTA_PHASES)
#define DELTA_TURNS_AT (5u * DELTA_PHASES)
#define DELTA_CTL_WORDS (6u * DELTA_PHASES)
// The meter's words past the fronts: the refusal (`FAULT`), and whether a claim or a reach overflowed.
#define DELTA_FAULT_AT (3u * MAX_SLOTS)
#define DELTA_OVER_AT (3u * MAX_SLOTS + 1u)
// A threadgroup's threads, where a phase's item is a threadgroup's (`Unit::Threadgroup`), and its words of group
// memory beside `ukl/group.h`'s scratch. A program may define the threads first: the CPU's are one SIMD group (32),
// the groups its Rust runs (`rerail-delta-device`).
#ifndef DELTA_TG
#define DELTA_TG 64u
#endif
#define DELTA_SHARED 1024u

#define DELTA_ARGS(name, ...)                                                                                       \
    UKL_DEFINE_KERNEL(delta_exec, name, ROBUFFER, uint8_t, tab, "[table]", ROBUFFER, uint32_t, slots, "[table]",       \
                   ROBUFFER, uint8_t, p, "[table]", ARGS, PhaseP, ph, , RWBUFFER, uint32_t, ctl, "[ctl]",           \
                   RWBUFFER, uint32_t, meter, "[meter]", UKL_BLOCKS, __VA_ARGS__)

// A kernel's table and blocks (`DeltaTab`), as `t`: the first thing every kernel does (`DELTA_ITEM`,
// `DELTA_GROUP_ITEM`, `DELTA_COUNT`, `DELTA_AGAIN`).
#define DELTA_TAB                                                                                                   \
    DT t = delta_tab(tab, __UKL_BLK(0), __UKL_BLK(1), __UKL_BLK(2), __UKL_BLK(3), __UKL_BLK(4), __UKL_BLK(5),    \
                     __UKL_BLK(6), __UKL_BLK(7), __UKL_BLK(8), __UKL_BLK(9), __UKL_BLK(10), __UKL_BLK(11),         \
                     __UKL_BLK(12), __UKL_BLK(13), __UKL_BLK(14), __UKL_BLK(15), __UKL_BLK(16), __UKL_BLK(17),     \
                     __UKL_BLK(18), __UKL_BLK(19), blkd)

// A wide launch: several instances of one operation, each its own slots (`ph.ns` a one), params (`ph.ps` bytes a one)
// and state, its meter then its control words (`DELTA_STATE_WORDS` a one, `meter` the first's, `ctl` its control).
// Each phase's dispatch is their grids end to end: past every instance's state, the phase's whole grid and the prefix
// of the instances' grids (`DELTA_WIDE_WORDS` a phase), by which an item finds its instance and its place in it, and
// the kernel's arguments are moved to that instance's (`DELTA_ITEM`, `DELTA_GROUP_ITEM`). A count kernel and an
// `again` kernel are one thread, over every instance in turn. One instance is a launch of one.
#define DELTA_MAX_WIDE 32u
#define DELTA_METER_WORDS (3u * MAX_SLOTS + 2u)
#define DELTA_CTL_AT ((DELTA_METER_WORDS + 15u) & ~15u)
#define DELTA_STATE_WORDS (DELTA_CTL_AT + DELTA_CTL_WORDS)
#define DELTA_WIDE_WORDS (4u + DELTA_MAX_WIDE)

// Whether an instance's launch is over: refused, or a slot found too small (it runs again, grown: no phase after does
// work).
UKL_INLINE bool delta_stopped(UKL_GLOBAL const uint32_t* meter) { return meter[DELTA_FAULT_AT] != 0u || meter[DELTA_OVER_AT] != 0u; }
#define DELTA_STOPPED delta_stopped(meter)
// This phase's items, and whether it runs (a round phase stops after its last turn).
#define DELTA_N ctl[DELTA_COUNT_AT + ph.k]
#define DELTA_GO (ctl[DELTA_GO_AT + ph.k] != 0u)

// The arguments every kernel takes, as a function of the kernel's takes them.
#define DELTA_KPARAMS                                                                                               \
    DT t, UKL_GLOBAL const uint32_t *slots, UKL_GLOBAL const uint8_t *p, PhaseP ph,                                \
        UKL_GLOBAL uint32_t *ctl, UKL_GLOBAL uint32_t *meter
#define DELTA_KARGS t, slots, p, ph, ctl, meter
// Instance `j`'s arguments.
#define DELTA_KARGS_OF(j) t, slots + (j) * ph.ns, p + (j) * ph.ps, ph, ctl + (j) * DELTA_STATE_WORDS, meter + (j) * DELTA_STATE_WORDS
// The kernel's arguments moved to instance `j`'s.
#define DELTA_MOVE_TO(j)                                                                                            \
    slots += (j) * ph.ns;                                                                                           \
    p += (j) * ph.ps;                                                                                               \
    ctl += (j) * DELTA_STATE_WORDS;                                                                                 \
    meter += (j) * DELTA_STATE_WORDS

// Phase `ph`'s items, `n`, and its dispatch's grid: a threadgroup an item (`ph.group`), else a lane an item.
UKL_INLINE void delta_set_grid(UKL_GLOBAL uint32_t* ctl, PhaseP ph, uint32_t n) {
    ctl[DELTA_COUNT_AT + ph.k] = n;
    ctl[DELTA_GRID_AT + 3u * ph.k] = ph.group != 0u ? n : (n + DELTA_TG - 1u) / DELTA_TG;
    ctl[DELTA_GRID_AT + 3u * ph.k + 1u] = 1u;
    ctl[DELTA_GRID_AT + 3u * ph.k + 2u] = 1u;
}

// Phase `ph`'s words past the instances' state: its whole grid (three words), then the prefix of its instances' grids,
// in threadgroups.
UKL_INLINE UKL_GLOBAL uint32_t* delta_wide(UKL_GLOBAL uint32_t* meter, PhaseP ph) { return meter + ph.w * DELTA_STATE_WORDS + ph.k * DELTA_WIDE_WORDS; }

// The phase's whole grid, from each instance's (`meter` the first's).
UKL_INLINE void delta_wide_grid(UKL_GLOBAL uint32_t* meter, PhaseP ph) {
    UKL_GLOBAL uint32_t* w = delta_wide(meter, ph);
    uint32_t run = 0u;
    for (uint32_t j = 0u; j < ph.w; j++) {
        w[3u + j] = run;
        run += meter[j * DELTA_STATE_WORDS + DELTA_CTL_AT + DELTA_GRID_AT + 3u * ph.k];
    }
    w[3u + ph.w] = run;
    w[0] = run;
    w[1] = 1u;
    w[2] = 1u;
}

// The instance whose part of the phase's grid holds threadgroup `g` (its first threadgroup `delta_first`'s): NONE past
// the grid (a backend may launch more).
UKL_INLINE uint32_t delta_instance(UKL_GLOBAL uint32_t* meter, PhaseP ph, uint32_t g) {
    UKL_GLOBAL const uint32_t* pre = delta_wide(meter, ph) + 3u;
    if (g >= pre[ph.w]) return NONE;
    uint32_t j = 0u;
    while (pre[j + 1u] <= g) j++;
    return j;
}
// Instance `j`'s first group in the phase's grid. A value, not written through a pointer by `delta_instance`: a
// thread variable written through its address is each lane's in vector code, so a group's item was each lane's.
UKL_INLINE uint32_t delta_first(UKL_GLOBAL uint32_t* meter, PhaseP ph, uint32_t j) { return (delta_wide(meter, ph) + 3u)[j]; }

// A phase's count kernel (one thread), its body a function returning its items: each instance's dispatch sized by
// them (none once its launch is over), its first turn counted; then the phase's whole grid.
#define DELTA_COUNT(name)                                                                                           \
    UKL_INLINE uint32_t name##_n(DELTA_KPARAMS);                                                                    \
    DELTA_ARGS(name, GID0, uint32_t, i, )                                                                           \
    {                                                                                                               \
        DELTA_TAB;                                                                                                  \
        if (i != 0u) return;                                                                                        \
        for (uint32_t j = 0u; j < ph.w; j++) {                                                                      \
            UKL_GLOBAL uint32_t *c = ctl + j * DELTA_STATE_WORDS, *m = meter + j * DELTA_STATE_WORDS;               \
            bool on = c[DELTA_GO_AT + ph.k] != 0u && !delta_stopped(m);                                             \
            if (on) c[DELTA_TURNS_AT + ph.k] += 1u;                                                                 \
            delta_set_grid(c, ph, on ? name##_n(DELTA_KARGS_OF(j)) : 0u);                                           \
        }                                                                                                           \
        delta_wide_grid(meter, ph);                                                                                 \
    }                                                                                                               \
    UKL_INLINE uint32_t name##_n(DELTA_KPARAMS)

// A round phase `name`'s `again` kernel (one thread, after each turn), its body a function returning whether it runs
// another: for each instance still going, if so, its next turn's dispatch sized by its count (`name_items`'s) and the
// turn counted; else none. Then the phase's whole grid.
#define DELTA_AGAIN(name)                                                                                           \
    UKL_INLINE bool name##_more(DELTA_KPARAMS);                                                                     \
    DELTA_ARGS(name##_again, GID0, uint32_t, i, )                                                                   \
    {                                                                                                               \
        DELTA_TAB;                                                                                                  \
        if (i != 0u) return;                                                                                        \
        for (uint32_t j = 0u; j < ph.w; j++) {                                                                      \
            UKL_GLOBAL uint32_t *c = ctl + j * DELTA_STATE_WORDS, *m = meter + j * DELTA_STATE_WORDS;               \
            if (c[DELTA_GO_AT + ph.k] == 0u || delta_stopped(m)) {                                                  \
                delta_set_grid(c, ph, 0u);                                                                          \
                continue;                                                                                           \
            }                                                                                                       \
            bool more = name##_more(DELTA_KARGS_OF(j));                                                             \
            c[DELTA_GO_AT + ph.k] = more ? 1u : 0u;                                                                 \
            if (more) c[DELTA_TURNS_AT + ph.k] += 1u;                                                               \
            delta_set_grid(c, ph, more ? name##_items_n(DELTA_KARGS_OF(j)) : 0u);                                   \
        }                                                                                                           \
        delta_wide_grid(meter, ph);                                                                                 \
    }                                                                                                               \
    UKL_INLINE bool name##_more(DELTA_KPARAMS)

// A phase of lanes: each thread an item of its instance; `DELTA_ITEM(k)` names it, the arguments moved to its
// instance's, or returns past the phase's items. Its groups are `DELTA_TG` threads (every phase's, the host's
// launch), so a thread's place is its group's `lg_` and its own in it, `ll_`: its instance is its group's, one value
// of the group, which the global id divided by `DELTA_TG` was not to the vector code (each lane's instance, its
// arguments each lane's, every pointer read from them each lane's 64 bits).
#define DELTA_LANES(name) DELTA_ARGS(name, TGID0, uint32_t, lg_, , LID0, uint32_t, ll_, )
#define DELTA_ITEM(k)                                                                                               \
    DELTA_TAB;                                                                                                      \
    uint32_t k##_of = delta_instance(meter, ph, lg_);                                                               \
    if (k##_of == NONE) return;                                                                                     \
    uint32_t k##_first = delta_first(meter, ph, k##_of);                                                            \
    DELTA_MOVE_TO(k##_of);                                                                                          \
    uint32_t k = (lg_ - k##_first) * DELTA_TG + ll_;                                                                \
    if (k >= DELTA_N || DELTA_STOPPED) return

// A phase of threadgroups: each group an item of its instance, thread `lid` of `lsz` (`DELTA_TG`), its group memory
// `sh` beside `ukl/group.h`'s `scratch`. `DELTA_GROUP_ITEM(k)` names the item, the arguments moved to its instance's,
// or returns the whole group past the phase's items or once the instance's launch is over (read once, by one thread:
// a group's threads all return or none).
#define DELTA_GROUPS(name)                                                                                          \
    DELTA_ARGS(name, SHARED, uint32_t, scratch, UKL_TG_SCRATCH, SHARED, uint32_t, sh, DELTA_SHARED, TGID0, uint32_t, \
               g, , LID0, uint32_t, lid, , LSZ0, uint32_t, lsz, )
#define DELTA_GROUP_ITEM(k)                                                                                         \
    DELTA_TAB;                                                                                                      \
    uint32_t k##_of = delta_instance(meter, ph, g);                                                                 \
    if (k##_of == NONE) return;                                                                                     \
    uint32_t k##_first = delta_first(meter, ph, k##_of);                                                            \
    DELTA_MOVE_TO(k##_of);                                                                                          \
    uint32_t k = g - k##_first;                                                                                     \
    if (lid == 0u) scratch[0] = (k >= DELTA_N || DELTA_STOPPED) ? 1u : 0u;                                          \
    ukl_tg_barrier();                                                                                               \
    bool k##_out = scratch[0] != 0u;                                                                                \
    ukl_tg_barrier();                                                                                               \
    if (k##_out) return

// ---- a batch: a run's launches queued as one command (AD-001) ----------------------------------------------------
//
// The batch's words (`batch`, u32s): its stop word (an earlier launch overflowed or faulted); each launch's skipped
// word; the fronts table, a word a block the batch writes; then each launch's map, a word an instance's slot: its
// block's place in the fronts table, or NONE (a slot read). `BatchP`: the launch's width, its slots an instance, its
// place in the batch and its map's first word.
#define BATCH_STOP_AT 0u
#define BATCH_SKIPPED_AT 1u
#define BATCH_LAUNCHES 64u
#define BATCH_FRONTS_AT (BATCH_SKIPPED_AT + BATCH_LAUNCHES)
#define BATCH_FRONTS 4096u
#define BATCH_MAPS_AT (BATCH_FRONTS_AT + BATCH_FRONTS)

// A launch's first kernel in a batch (one thread): each written slot's front from the fronts table, where the launches
// before it left it; when the batch stopped, each instance stopped (its phases do nothing) and the launch skipped.
UKL_DEFINE_KERNEL(delta_exec, delta_batch_in, ARGS, BatchP, bp, , RWBUFFER, uint32_t, meter, "[meter]", RWBUFFER, uint32_t, batch, "[batch]",
                  GID0, uint32_t, i, )
{
    if (i != 0u) return;
    bool stop = batch[BATCH_STOP_AT] != 0u;
    if (stop) batch[BATCH_SKIPPED_AT + bp.launch] = 1u;
    for (uint32_t j = 0u; j < bp.w; j++) {
        UKL_GLOBAL uint32_t* m = meter + j * DELTA_STATE_WORDS;
        if (stop) m[DELTA_OVER_AT] = 1u;
        for (uint32_t k = 0u; k < bp.ns; k++) {
            uint32_t f = batch[bp.map_at + j * bp.ns + k];
            if (f != NONE) m[2u * MAX_SLOTS + k] = batch[BATCH_FRONTS_AT + f];
        }
    }
}

// A launch's last kernel in a batch (one thread): each written slot's front back into the fronts table; an instance
// that overflowed or faulted stops the batch (every later launch skipped: it may read what this one did not write).
UKL_DEFINE_KERNEL(delta_exec, delta_batch_out, ARGS, BatchP, bp, , RWBUFFER, uint32_t, meter, "[meter]", RWBUFFER, uint32_t, batch, "[batch]",
                  GID0, uint32_t, i, )
{
    if (i != 0u) return;
    for (uint32_t j = 0u; j < bp.w; j++) {
        UKL_GLOBAL uint32_t* m = meter + j * DELTA_STATE_WORDS;
        if (delta_stopped(m)) batch[BATCH_STOP_AT] = 1u;
        for (uint32_t k = 0u; k < bp.ns; k++) {
            uint32_t f = batch[bp.map_at + j * bp.ns + k];
            if (f != NONE) batch[BATCH_FRONTS_AT + f] = m[2u * MAX_SLOTS + k];
        }
    }
}

// A phase of one item (its count kernel, then the item's lane).
#define DELTA_ONE(name)                                                                                             \
    DELTA_COUNT(name##_items) { return 1u; }                                                                        \
    DELTA_LANES(name)

// Block `id`'s bytes, and slot `k`'s: its row's reference resolved against the launch's bound blocks (decision 0749).
// The table's blocks are the group's: their search is an expression here, not `ukl_block_in`'s call (`UKL_BLOCK_OF`).
UKL_INLINE Blk blk(DT t, uint32_t id) {
    uint64_t r = desc_row(t.tab, id)->ref;
    return (Blk)(UKL_BLOCK_OF(t.B, (uint32_t)(r >> 32)) + (uint32_t)r);
}

// The executor's validation mode: the word a launch's kernels count their state reads into (its `kind::WORK` block's
// body, named by the table's last row, `DESC_WORK_ROW`), or none (0) when the launch is not validated: one load.
UKL_INLINE CLIF_BLOCK_SPACE uint32_t* delta_work(DT t) {
    uint64_t n = *(CLIF_BLOCK_SPACE const uint64_t*)t.tab;
    CLIF_BLOCK_SPACE const DescRow* last = (CLIF_BLOCK_SPACE const DescRow*)(t.tab + 8) + (n - 1u);
    if (n == 0u || last->id != DESC_WORK_ROW) return 0;
    return (CLIF_BLOCK_SPACE uint32_t*)(UKL_BLOCK_OF(t.B, (uint32_t)(last->ref >> 32)) + (uint32_t)last->ref + BODY_AT);
}

// `n` state reads counted, where the launch counts them (the twins' `State::touch`).
UKL_INLINE void delta_touch(CLIF_BLOCK_SPACE uint32_t* work, uint32_t n) {
    if (work != 0) ukl_atomic_add((UKL_GLOBAL uint32_t*)work, n);
}
#define SLOT(k) blk(t, slots[k])

// The params, as their struct.
#define PARAMS(T) (*(UKL_GLOBAL const T*)p)

// A word at byte `at` of a block, aligned.
#define U32(b, at) (*(CLIF_BLOCK_SPACE uint32_t*)((b) + (at)))
#define I32(b, at) (*(CLIF_BLOCK_SPACE int32_t*)((b) + (at)))
#define U64(b, at) (*(CLIF_BLOCK_SPACE uint64_t*)((b) + (at)))
#define I64(b, at) (*(CLIF_BLOCK_SPACE int64_t*)((b) + (at)))

// Whether slot `k`'s block holds `end` bytes from its start (its capacity, `meter[k]`); else what it needs recorded
// (`meter[MAX_SLOTS + k]`), and the item writes nothing past the capacity: the executor grows the block within its
// reservation and runs the phase, or the launch, again (decision 0736 D6, the twins' `Ctx::reach`).
UKL_INLINE bool reach(UKL_GLOBAL uint32_t* meter, uint32_t k, uint64_t end) {
    if (end <= meter[k]) return true;
    ukl_atomic_max(&meter[MAX_SLOTS + k], end > 0xFFFFFFFFull ? 0xFFFFFFFFu : (uint32_t)end);
    meter[DELTA_OVER_AT] = 1u;
    return false;
}
#define REACH(k, end) reach(meter, k, end)

// The launch refused, by reason `why` (not 0): it is one its kernels do not do, and the host fails it, naming it. The
// word after the fronts (`meter[3 * MAX_SLOTS]`).
#define FAULT(why) (meter[DELTA_FAULT_AT] = (why))
// A refusal of the launch's data (AD-002), its reason in the operation's control (`why`, the low bits): a fault like
// any, so the batch's later launches bail at once, and the host's check of the control names it.
#define DELTA_REFUSED 0x80000000u

// `bytes` of slot `k`'s block claimed at `align` (a power of two) from its front (`meter[2 * MAX_SLOTS + k]`): their
// offset in the block. Past its capacity, NONE: what it needs is recorded (`reach`), and nothing is claimed. The host
// takes the front back after the launch (`Block::claimed_to`): the claims are the block's, as `try_claim`'s are.
UKL_INLINE uint32_t claim(UKL_GLOBAL uint32_t* meter, uint32_t k, uint32_t bytes, uint32_t align) {
    UKL_GLOBAL uint32_t* front = &meter[2u * MAX_SLOTS + k];
    for (uint32_t at = *front;;) {
        uint32_t start = (at + align - 1u) & ~(align - 1u);
        if (!reach(meter, k, (uint64_t)start + bytes)) return NONE;
        uint32_t was = ukl_atomic_cas(front, at, start + bytes);
        if (was == at) return start;
        at = was;
    }
}
#define CLAIM(k, bytes, align) claim(meter, k, bytes, align)
