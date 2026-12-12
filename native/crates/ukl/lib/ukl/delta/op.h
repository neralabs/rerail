// ukl/delta/op.h: what every kernel of a delta operation's UKL version shares (decision 0736): its head, its slots'
// blocks, and a block's words, read and written where they lie. The layouts are the twins' (`<ukl/delta/layout.h>`,
// generated from them). Included first by every `delta_exec/ukl/*.uglykl`.
#pragma once
#ifndef RERAIL_TRUST_MAPPED
#define RERAIL_TRUST_MAPPED 0
#endif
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
// The meter's words past the fronts: the refusal (`FAULT`), whether a claim or a reach overflowed, then each slot's
// used body bytes as the launch ended (`DELTA_SEAL`'s, 0 for none).
#define DELTA_FAULT_AT (3u * MAX_SLOTS)
#define DELTA_OVER_AT (3u * MAX_SLOTS + 1u)
#define DELTA_SEALED_AT (3u * MAX_SLOTS + 2u)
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
#define DELTA_METER_WORDS (4u * MAX_SLOTS + 2u)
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
// them (none once its launch is over), its first turn counted; then the phase's whole grid. The launch's first (phase
// 0's) zeroes the validation mode's word first, in the launch's command (AD-003 A4: the host writes none of it).
#define DELTA_COUNT(name)                                                                                           \
    UKL_INLINE uint32_t name##_n(DELTA_KPARAMS);                                                                    \
    DELTA_ARGS(name, GID0, uint32_t, i, )                                                                           \
    {                                                                                                               \
        DELTA_TAB;                                                                                                  \
        if (i != 0u) return;                                                                                        \
        if (ph.k == 0u) delta_work_reset(t);                                                                        \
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
    DELTA_INSTANCE(k);                                                                                              \
    DELTA_ITEM_OF(k)
// `DELTA_ITEM` in two: the instance's part, alike in every lane of the group (its table `t`, the arguments moved to
// it, or a return once its launch is over), then each lane's item `k`, or its return past the phase's items. What a
// kernel builds of its instance alone between the two (a context, `Fx`) is built under every lane, one value for all,
// not each lane's copy under the lanes that have an item.
#define DELTA_INSTANCE(k)                                                                                           \
    DELTA_TAB;                                                                                                      \
    uint32_t k##_of = delta_instance(meter, ph, lg_);                                                               \
    if (k##_of == NONE) return;                                                                                     \
    uint32_t k##_first = delta_first(meter, ph, k##_of);                                                            \
    DELTA_MOVE_TO(k##_of);                                                                                          \
    if (DELTA_STOPPED) return
#define DELTA_ITEM_OF(k)                                                                                            \
    uint32_t k = (lg_ - k##_first) * DELTA_TG + ll_;                                                                \
    if (k >= DELTA_N) return
// `DELTA_ITEM` of a phase of one item (`DELTA_ONE`'s, or one whose count is at most 1): the item 0, said so the
// compiler sees one lane run past it (each lane's `k` its own), and compiles what follows for it alone.
#define DELTA_ONE_ITEM(k)                                                                                           \
    DELTA_ITEM(k);                                                                                                  \
    if (k != 0u) return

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
// The batch's words begin with the run's answer (AD-003 A3): its refusal word (AD-001's stop word: an earlier launch
// overflowed or faulted), the refusal's reason (the refusing launch's place in the batch, and how: 1 faulted, 2
// overflowed), and its counters (the launches run). The host reads the answer once, at the batch's end.
#define ANSWER_REFUSAL_AT 0u
#define ANSWER_REASON_AT 1u
#define ANSWER_LAUNCHES_AT 2u
#define ANSWER_WORDS 8u
#define BATCH_STOP_AT ANSWER_REFUSAL_AT
#define BATCH_SKIPPED_AT ANSWER_WORDS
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
    else batch[ANSWER_LAUNCHES_AT] += 1u;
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
        if (delta_stopped(m) && batch[BATCH_STOP_AT] == 0u) {
            batch[ANSWER_REASON_AT] = (bp.launch << 2u) | (m[DELTA_FAULT_AT] != 0u ? 1u : 0u) | (m[DELTA_OVER_AT] != 0u ? 2u : 0u);
            batch[BATCH_STOP_AT] = 1u;
        }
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
// A small read every state's and row's read reaches: `UKL_SHARED` (decision 0576 §22), a call where a backend compiles
// each inlined copy (NVRTC: the search's expression at each of 812 sites was 2.1 MB of the trace program's 5.5 MB).
UKL_SHARED Blk blk(DT t, uint32_t id) {
    uint64_t r = desc_row(t.tab, id)->ref;
    return (Blk)(UKL_BLOCK_OF(t.B, (uint32_t)(r >> 32)) + (uint32_t)r);
}

// A guarded launch's first kernel (one thread; the executor's `Guard`, UglyCL's guard of a loop the device ends): the
// guard's `n` words of block `ctl`'s body (`w0`.., each by its place), each non-zero (zero, where its bit of `negated`
// is set). Where one fails, no phase of any of the launch's `w` instances runs: each phase's count kernel sizes it 0.
// Its blocks bound as the phases' are (`UKL_BLOCKS`, `blkd`): `ctl` resolved by its row's reference (decision 0749).
UKL_DEFINE_KERNEL(delta_exec, delta_guard, ROBUFFER, uint8_t, tab, "[table]", ARGS, GuardP, gp, , RWBUFFER, uint32_t, ctl, "[ctl]",
                  UKL_BLOCKS, GID0, uint32_t, i, )
{
    if (i != 0u) return;
    DELTA_TAB;
    CBlk c = blk(t, gp.ctl);
    uint32_t at[8] = {gp.w0, gp.w1, gp.w2, gp.w3, gp.w4, gp.w5, gp.w6, gp.w7};
    bool holds = true;
    for (uint32_t k = 0u; k < gp.n && k < 8u; k++) {
        bool set = *(CLIF_BLOCK_SPACE const uint32_t*)(c + BODY_AT + 4u * at[k]) != 0u;
        if (set == (((gp.negated >> k) & 1u) != 0u)) holds = false;
    }
    if (holds) return;
    for (uint32_t j = 0u; j < gp.w; j++) {
        for (uint32_t k = 0u; k < DELTA_PHASES; k++) ctl[j * DELTA_STATE_WORDS + DELTA_GO_AT + k] = 0u;
    }
}

// The executor's validation mode: the word a launch's kernels count their state reads into (its `kind::WORK` block's
// body, named by the table's last row, `DESC_WORK_ROW`), or none (0) when the launch is not validated: one load.
UKL_SHARED CLIF_BLOCK_SPACE uint32_t* delta_work(DT t) {
    uint64_t n = *(CLIF_BLOCK_SPACE const uint64_t*)t.tab;
    CLIF_BLOCK_SPACE const DescRow* last = (CLIF_BLOCK_SPACE const DescRow*)(t.tab + 8) + (n - 1u);
    if (n == 0u || last->id != DESC_WORK_ROW) return 0;
    return (CLIF_BLOCK_SPACE uint32_t*)(UKL_BLOCK_OF(t.B, (uint32_t)(last->ref >> 32)) + (uint32_t)last->ref + BODY_AT);
}

// The validation mode's words zeroed, where the launch counts (its first kernel's: `DELTA_COUNT`): its state reads,
// its walked rows, then its reads of versions no fold has removed.
UKL_INLINE void delta_work_reset(DT t) {
    CLIF_BLOCK_SPACE uint32_t* w = delta_work(t);
    if (w != 0) {
        w[0] = 0u;
        w[1] = 0u;
        w[2] = 0u;
    }
}

// `n` state reads counted, where the launch counts them (the twins' `State::touch`).
UKL_INLINE void delta_touch(CLIF_BLOCK_SPACE uint32_t* work, uint32_t n) {
    if (work != 0) ukl_atomic_add((UKL_GLOBAL uint32_t*)work, n);
}

// `n` rows walked (a probe's candidates, a walk of a change's ids or a round's runs: P1's touched rows), where the
// launch counts them (the twins' `State::walk`, `Table::walk`): the validation mode's second word.
UKL_INLINE void delta_walk(CLIF_BLOCK_SPACE uint32_t* work, uint32_t n) {
    if (work != 0) ukl_atomic_add((UKL_GLOBAL uint32_t*)work + 1, n);
}

// `n` versions read that no fold has removed yet (a probe's candidate of the key killed above), where the launch
// counts them (the twins' `State::unfold`): the trace's log-structured work, the validation mode's third word.
UKL_INLINE void delta_unfold(CLIF_BLOCK_SPACE uint32_t* work, uint32_t n) {
    if (work != 0) ukl_atomic_add((UKL_GLOBAL uint32_t*)work + 2, n);
}
#define SLOT(k) blk(t, slots[k])

// The params, as their struct.
#define PARAMS(T) (*(UKL_GLOBAL const T*)p)

// A word at byte `at` of a block, aligned.
#define U32(b, at) (*(CLIF_BLOCK_SPACE uint32_t*)((b) + (at)))
#define I32(b, at) (*(CLIF_BLOCK_SPACE int32_t*)((b) + (at)))
#define U64(b, at) (*(CLIF_BLOCK_SPACE uint64_t*)((b) + (at)))
#define I64(b, at) (*(CLIF_BLOCK_SPACE int64_t*)((b) + (at)))

// A span (`flat::RelSpan<T>`) at byte `f` of `b`: where its items start, in units of `align` from its field aligned
// down, and how many.
UKL_INLINE uint32_t span_at(CBlk b, uint32_t f, uint32_t align) { return (uint32_t)((int64_t)(f & ~(align - 1u)) + (int64_t)I32(b, f) * align); }
UKL_INLINE uint32_t span_len(CBlk b, uint32_t f) { return U32(b, f + 4u); }

// The body bytes slot `k`'s block holds as the launch ends, said by the operation that filled it, in its last phase
// (AD-003 A4; the twins' `Ctx::seal`): what the block's freeze keeps, read back with the meter. 0: none said (a block
// its operation sizes exactly, kept whole).
#define DELTA_SEAL(k, used) (meter[DELTA_SEALED_AT + (k)] = (uint32_t)(used))

// A block's reference table, written by the operation that fills it in its header phase (AD-003 A4; the twins'
// `write_refs`): its mark, then each of the `n` pairs at `pairs` (a block id, then the offset in it) whose id is not
// NONE, in order, then their count.
UKL_INLINE void delta_refer(Blk b, UKL_GLOBAL const uint32_t* pairs, uint32_t n) {
    U32(b, REFS_AT) = REFS_MAGIC;
    uint32_t k = 0u;
    for (uint32_t i = 0u; i < n; i++) {
        if (pairs[2u * i] == NONE || k >= MAX_REFS) continue;
        U32(b, REFS_AT + 8u + 8u * k) = pairs[2u * i];
        U32(b, REFS_AT + 12u + 8u * k) = pairs[2u * i + 1u];
        k++;
    }
    U32(b, REFS_AT + 4u) = k;
}

// A begun runs block's index words (its slots' keys and nets, each key column's buckets and nexts: from its keys to its
// body's end), which its first writer clears where its memory may hold earlier bytes (the twins' `runs_index`). Its
// offsets' low words: a block's offsets are 32 bits.
UKL_INLINE uint32_t delta_runs_index_words(Blk r) {
    return (BODY_AT + U32(r, BODY_AT) - U32(r, RUNS_KEYS_AT)) / 4u;
}

// Runs block `r`'s rows' shape, the runs region `g`'s (a block start: its header at BODY_AT): a `RUNS` row's `like`.
UKL_INLINE void delta_runs_shape_like(Blk r, CBlk g) {
    for (uint32_t k = 0u; k < SHAPE_BYTES / 4u; k++) U32(r, RUNS_SHAPE_AT + 4u * k) = U32(g, RUNS_SHAPE_AT + 4u * k);
}

// Runs block `r`'s rows' shape, the chain member `l`'s (its header's, where it lies: a layer's, or a delta's, AD-004):
// a `RUNS` row's `of` (AD-003 A4).
UKL_INLINE void delta_runs_shape_of(Blk r, CBlk l) {
    uint32_t at = U32(l, RUNS_MAGIC_AT) == RUNS_MAGIC ? RUNS_SHAPE_AT : LAYER_SHAPE_AT;
    for (uint32_t k = 0u; k < SHAPE_BYTES / 4u; k++) U32(r, RUNS_SHAPE_AT + 4u * k) = U32(l, at + 4u * k);
}

// The slots of a runs block of `cap` places' value index (`runs_slots`): at least twice its places, a power of two.
UKL_INLINE uint64_t delta_runs_slots(uint64_t cap) {
    uint64_t s = 16u;
    while (s < 2u * cap) s *= 2u;
    return s;
}

UKL_INLINE uint64_t delta_r64(uint64_t at) { return (at + 63u) / 64u * 64u; }

// Whether a runs block `r` indexes column `c` by key (the twins' `runs::key_cols`): its order's first, or a declared
// index's first.
UKL_INLINE bool delta_key_col(CBlk r, uint32_t c) {
    CBlk s = r + RUNS_SHAPE_AT;
    if (c >= U32(s, SHAPE_ARITY_AT)) return false;
    if (s[SHAPE_ORDER_AT] == c) return true;
    uint32_t n = U32(s, SHAPE_NIDX_AT);
    for (uint32_t x = 0u; x < n && x < MAX_IX; x++) {
        CBlk ix = s + SHAPE_INDEXES_AT + x * SHAPE_INDEX_BYTES;
        if (U32(ix, SHAPE_INDEX_NCOLS_AT) > 0u && ix[SHAPE_INDEX_COLS_AT] == c) return true;
    }
    return false;
}

// A key `v`'s bucket in a key index of `mask + 1` buckets (the twins' `runs::key_slot`).
UKL_INLINE uint32_t delta_key_slot(int64_t v, uint32_t mask) { return (uint32_t)(((uint64_t)v * 0x9E3779B97F4A7C15ull) >> 32) & mask; }

// Where a key index at `kix` keeps each place's next (the twins' `runs::key_next_at`).
UKL_INLINE uint64_t delta_key_next_at(uint64_t kix, uint32_t mask) { return delta_r64(kix + 4u * ((uint64_t)mask + 1u)); }

// Where a runs block of `cap` rows of the `arity` columns its header's shape holds ends, from its start (the twins'
// `runs_bytes` past `BODY_AT`): its columns, then its diffs, its places' slots, its index's keys and nets, each at 64
// bytes.
UKL_INLINE uint64_t delta_runs_end(Blk r, uint32_t arity, uint64_t cap) {
    uint64_t at = delta_r64(BODY_AT + RUNS_HEAD_BYTES);
    for (uint32_t c = 0u; c < arity; c++) at = delta_r64(at + (r[RUNS_TYPES_AT + c] == 1u ? 8u : 4u) * cap);
    at = delta_r64(delta_r64(at + 4u * cap) + 4u * cap);
    uint64_t slots = delta_runs_slots(cap);
    at = delta_r64(delta_r64(at + 4u * slots) + 4u * slots);
    for (uint32_t c = 0u; c < arity; c++)
        if (delta_key_col(r, c)) at = delta_r64(delta_r64(at + 4u * slots) + 4u * cap);
    return at;
}

// The rows of its header's shape a runs block of `len` bytes holds (the twins' `runs_cap`): the most that fit, by a
// binary search (the bytes grow with the rows).
UKL_INLINE uint32_t delta_runs_cap(Blk r, uint64_t len) {
    uint32_t arity = U32(r, RUNS_SHAPE_AT + SHAPE_ARITY_AT);
    uint64_t lo = 0u, hi = len;
    while (lo < hi) {
        uint64_t m = lo + (hi - lo + 1u) / 2u;
        if (BODY_AT + (delta_runs_end(r, arity, m) - BODY_AT) <= len) lo = m; else hi = m - 1u;
    }
    return (uint32_t)lo;
}

// A δ runs block begun (AD-003 A4: by the launch that writes it first, its header phase), its rows' shape already in
// its header (`delta_runs_shape_of`, or a shape its operation fixes): empty, room for the rows its `len` bytes hold,
// its arrays laid out as the twins' `init_runs` lays them, each at 64 bytes; its value index's keys and nets are the
// block's zeros (a new block is made zero).
UKL_INLINE void delta_begin_runs(Blk r, uint64_t len) {
    uint32_t cap = delta_runs_cap(r, len), arity = U32(r, RUNS_SHAPE_AT + SHAPE_ARITY_AT);
    U32(r, RUNS_MAGIC_AT) = RUNS_MAGIC;
    U32(r, RUNS_CAP_AT) = cap;
    U32(r, RUNS_CLAIMED_AT) = 0u;
    U32(r, RUNS_NEEDED_AT) = 0u;
    uint64_t at = delta_r64(BODY_AT + RUNS_HEAD_BYTES);
    for (uint32_t c = 0u; c < MAX_COLS; c++) {
        U64(r, RUNS_COL_AT + 8u * c) = c < arity ? at : 0u;
        if (c < arity) at = delta_r64(at + (r[RUNS_TYPES_AT + c] == 1u ? 8u : 4u) * (uint64_t)cap);
    }
    U64(r, RUNS_DIFF_AT) = at;
    at = delta_r64(at + 4u * (uint64_t)cap);
    U64(r, RUNS_SLOT_AT) = at;
    at = delta_r64(at + 4u * (uint64_t)cap);
    uint64_t slots = delta_runs_slots(cap);
    U64(r, RUNS_KEYS_AT) = at;
    at = delta_r64(at + 4u * slots);
    U64(r, RUNS_NETS_AT) = at;
    at = delta_r64(at + 4u * slots);
    // Its key index, column by column: the buckets, then each place's next.
    for (uint32_t c = 0u; c < MAX_COLS; c++) {
        bool k = c < arity && delta_key_col(r, c);
        U64(r, RUNS_KIX_AT + 8u * c) = k ? at : 0u;
        if (k) at = delta_r64(delta_r64(at + 4u * slots) + 4u * (uint64_t)cap);
    }
    U32(r, RUNS_MASK_AT) = (uint32_t)(slots - 1u);
    // Its bounds empty: every min the most, every max the least (the twins' `NO_BOUNDS`).
    for (uint32_t c = 0u; c < MAX_COLS; c++) {
        U32(r, RUNS_BOUNDS_AT + 16u * c) = 0xFFFFFFFFu;
        U32(r, RUNS_BOUNDS_AT + 16u * c + 4u) = 0u;
        U32(r, RUNS_BOUNDS_AT + 16u * c + 8u) = 0xFFFFFFFFu;
        U32(r, RUNS_BOUNDS_AT + 16u * c + 12u) = 0u;
    }
    U32(r, RUNS_DIGEST_LO_AT) = 0u;
    U32(r, RUNS_DIGEST_HI_AT) = 0u;
    U32(r, RUNS_CHANGED_AT) = 0u;
    U32(r, RUNS_INDEXED_AT) = 0u;
    U32(r, RUNS_INDEX_FROM_AT) = 0u;
    U64(r, BODY_AT) = at - BODY_AT;
}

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
        // Compute alignment in uint64_t so `at` near `0xFFFFFFFFu` cannot wrap `start` back to 0.
        uint64_t start64 = ((uint64_t)at + (uint64_t)(align - 1u)) & ~(uint64_t)(align - 1u);
        uint64_t end64 = start64 + (uint64_t)bytes;
        if (end64 > (uint64_t)RERAIL_MAX_BLOCK_BYTES || !reach(meter, k, end64)) return NONE;
        uint32_t start = (uint32_t)start64;
        uint32_t was = ukl_atomic_cas(front, at, (uint32_t)end64);
        if (was == at) return start;
        at = was;
    }
}
#define CLAIM(k, bytes, align) claim(meter, k, bytes, align)
