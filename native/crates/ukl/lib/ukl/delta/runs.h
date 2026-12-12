// ukl/delta/runs.h: a δ runs block (`rerail_delta_core::runs`): a run's `(row, diff)` pairs, column by column, then
// the diffs. A writer claims its places with one atomic add, then writes its cells. A claim past the capacity writes
// nothing and counts what was needed, and the driver runs the step again at that size.
//
// Its value index (AD-004: a delta read in place): each pair's value's slot is claimed, its diff added to the slot's
// net and its digest's move to the block's, as `runs_set_in` and `RunsW::push` do. A claim compares the cells of the
// place that holds the slot. Where groups of a dispatch share plain data (`<ukl/msg.h>`'s `UKL_SHARE`), that is as each
// pair's diff is written (`runs_diff`, its cells before it, a fence between). Where they do not (WebGPU, OpenCL C
// 1.2's devices), another group's cells written in this launch cannot be read: each operation's index phase (`<op>_index`,
// `rerail_delta_exec::ukl::header_kernels`) indexes the places claimed since the last (`RUNS_INDEXED_AT`) in a launch
// after each of its dispatches, every cell it compares written by a launch before.
#pragma once
#include <ukl/delta/op.h>
// The fence between groups (`ukl_share_fence`): `<ukl/msg.h>`'s alone.
#include <ukl/msg.h>
#include <ukl/reads/relation.h>

// Claims `n` places at once: the first, or NONE when they do not all fit (the claims past the capacity counted).
UKL_INLINE uint32_t runs_claim(Blk r, uint32_t n) {
    uint32_t cap = U32(r, RUNS_CAP_AT);
    uint32_t old = ukl_atomic_add((UKL_GLOBAL uint32_t*)(r + RUNS_CLAIMED_AT), n);
    if (old > cap || n > cap - old) {
        uint64_t end64 = (uint64_t)old + (uint64_t)n;
        uint64_t base64 = old > cap ? (uint64_t)old : (uint64_t)cap;
        uint64_t over = end64 > base64 ? end64 - base64 : 0ul;
        ukl_atomic_add((UKL_GLOBAL uint32_t*)(r + RUNS_NEEDED_AT), over > 0xFFFFFFFFul ? 0xFFFFFFFFu : (uint32_t)over);
        return NONE;
    }
    return old;
}

// Place `k`'s cell in column `c`, at the column's width.
UKL_INLINE void runs_set(Blk r, uint32_t k, uint32_t c, int64_t v) {
    uint64_t at = U64(r, RUNS_COL_AT + 8u * c);
    if (r[RUNS_TYPES_AT + c] != 0u) I64(r, at + 8ul * (uint64_t)k) = v;
    else I32(r, at + 4ul * (uint64_t)k) = (int32_t)v;
}

// Its rows: the claims within its capacity.
UKL_INLINE uint32_t runs_len(CBlk r) {
    uint32_t n = U32(r, RUNS_CLAIMED_AT), cap = U32(r, RUNS_CAP_AT);
    return n < cap ? n : cap;
}

// Row `k`'s cell in column `c`, and its diff.
UKL_INLINE int64_t runs_get(CBlk r, uint32_t k, uint32_t c) {
    uint64_t at = U64(r, RUNS_COL_AT + 8u * c);
    return r[RUNS_TYPES_AT + c] != 0u ? I64(r, at + 8ul * (uint64_t)k) : (int64_t)I32(r, at + 4ul * (uint64_t)k);
}
UKL_INLINE int32_t runs_sign(CBlk r, uint32_t k) { return I32(r, U64(r, RUNS_DIFF_AT) + 4ul * (uint64_t)k); }
UKL_INLINE uint32_t runs_arity(CBlk r) { return U32(r, RUNS_SHAPE_AT + SHAPE_ARITY_AT); }

// The value index's words: slot `s`'s key (its value's first place plus one, 0 empty) and net, place `k`'s slot.
UKL_INLINE UKL_GLOBAL uint32_t* runs_keys(CBlk r) { return (UKL_GLOBAL uint32_t*)(r + U64(r, RUNS_KEYS_AT)); }
UKL_INLINE UKL_GLOBAL uint32_t* runs_nets(CBlk r) { return (UKL_GLOBAL uint32_t*)(r + U64(r, RUNS_NETS_AT)); }
UKL_INLINE uint32_t runs_slot(CBlk r, uint32_t k) { return U32(r, U64(r, RUNS_SLOT_AT) + 4ul * (uint64_t)k); }
UKL_INLINE int32_t runs_net_at(CBlk r, uint32_t s) { return (int32_t)ukl_atomic_load(runs_nets(r) + s); }
// Whether place `k` is its value's first (the place whose id stands for the value), and its value's net.
UKL_INLINE bool runs_first(CBlk r, uint32_t k) { return ukl_atomic_load(runs_keys(r) + runs_slot(r, k)) == k + 1u; }
UKL_INLINE int32_t runs_net(CBlk r, uint32_t k) { return runs_net_at(r, runs_slot(r, k)); }

// Place `k`'s row's digest (`hash::row_digest`).
UKL_INLINE uint64_t runs_row_digest(CBlk r, uint32_t k) {
    uint64_t h = KEY_SEED;
    for (uint32_t c = 0u, a = runs_arity(r); c < a; c++) h = clif_rel_key_mix((CLIF_BLOCK_SPACE const uint8_t*)0, 0u, h, (uint64_t)runs_get(r, k, c));
    return clif_rel_key_mix((CLIF_BLOCK_SPACE const uint8_t*)0, 0u, h, 0x5eedu);
}

// Whether places `a` and `b` hold one row.
UKL_INLINE bool runs_same(CBlk r, uint32_t a, uint32_t b) {
    for (uint32_t c = 0u, n = runs_arity(r); c < n; c++)
        if (runs_get(r, a, c) != runs_get(r, b, c)) return false;
    return true;
}

// Place `k`'s value indexed, its diff `d` (its cells written): its slot claimed by compare-and-swap, a slot another
// place holds compared by that place's cells (fenced on `UKL_SHARE` backends: written before its claim; on
// `UKL_SHARE == 0` backends like OpenCL C 1.2 / WebGPU, indexed in a separate dispatch after the writer dispatch's
// boundary via `runs_index_deferred`), its diff into the slot's net, its digest's move into the block's, the low
// word's carry into the high one (`RunsW::index`).
UKL_INLINE void runs_index(Blk r, uint32_t k, int32_t d) {
    uint64_t h = runs_row_digest(r, k);
#if UKL_SHARE
    ukl_share_fence();
#endif
    UKL_GLOBAL uint32_t* keys = runs_keys(r);
    uint32_t mask = U32(r, RUNS_MASK_AT), s = (uint32_t)h & mask;
    bool first = false;
#if !RERAIL_TRUST_MAPPED
    uint64_t limit = (uint64_t)mask + 1ull;
    uint32_t cas_tries = 0u;
    for (uint64_t step = 0ull; step < limit;) {
        uint32_t cur = ukl_atomic_load(keys + s);
        if (cur == 0u) {
            cur = ukl_atomic_cas(keys + s, 0u, k + 1u);
            if (cur == 0u) {
                first = true;
                break;
            }
            // A weak exchange that failed spuriously throughout (`~0`): retry bounded times.
            if (cur == 0xFFFFFFFFu && cas_tries < 64u) {
                cas_tries++;
                continue;
            }
        }
#if UKL_SHARE
        ukl_share_fence();
#endif
        if (cur != 0u && cur != 0xFFFFFFFFu && runs_same(r, cur - 1u, k)) break;
        s = (s + 1u) & mask;
        step++;
        cas_tries = 0u;
    }
#else
    for (;;) {
        uint32_t cur = ukl_atomic_load(keys + s);
        if (cur == 0u) {
            cur = ukl_atomic_cas(keys + s, 0u, k + 1u);
            if (cur == 0u) {
                first = true;
                break;
            }
            // A weak exchange that failed spuriously throughout (`~0`): the slot tried again.
            if (cur == 0xFFFFFFFFu) continue;
        }
#if UKL_SHARE
        ukl_share_fence();
#endif
        if (runs_same(r, cur - 1u, k)) break;
        s = (s + 1u) & mask;
    }
#endif
    U32(r, U64(r, RUNS_SLOT_AT) + 4ul * (uint64_t)k) = s;
    // The value's first place, linked into its key's bucket on each key column (an exchange of the bucket's head).
    if (first)
        for (uint32_t c = 0u, n = runs_arity(r); c < n; c++) {
            uint64_t kix = U64(r, RUNS_KIX_AT + 8u * c);
            if (kix == 0u) continue;
            uint32_t old = ukl_atomic_exchange((UKL_GLOBAL uint32_t*)(r + kix) + delta_key_slot(runs_get(r, k, c), mask), k + 1u);
            U32(r, delta_key_next_at(kix, mask) + 4ul * (uint64_t)k) = old;
        }
    // Its row's bounds, a row added (`RunsHead::bounds`): each word's min or max taken only when it moves it.
    if (d > 0)
        for (uint32_t c = 0u, n = runs_arity(r); c < n; c++) {
            int64_t v = runs_get(r, k, c);
            bool wide = r[RUNS_TYPES_AT + c] == 1u;
            uint64_t key = (uint64_t)v ^ 0x8000000000000000ull;
            uint32_t lo = wide ? (uint32_t)key : ((uint32_t)(int32_t)v ^ 0x80000000u), hi = wide ? (uint32_t)(key >> 32) : 0u;
            UKL_GLOBAL uint32_t* b = (UKL_GLOBAL uint32_t*)(r + RUNS_BOUNDS_AT + 16u * c);
            if (lo < ukl_atomic_load(b)) ukl_atomic_min(b, lo);
            if (lo > ukl_atomic_load(b + 1)) ukl_atomic_max(b + 1, lo);
            if (hi < ukl_atomic_load(b + 2)) ukl_atomic_min(b + 2, hi);
            if (hi > ukl_atomic_load(b + 3)) ukl_atomic_max(b + 3, hi);
        }
    int32_t was = (int32_t)ukl_atomic_add(runs_nets(r) + s, (uint32_t)d);
    // The count of values changed: one more when the net leaves 0, one less when it comes back (`changed_by`).
    int32_t moved = (was == 0 && d != 0 ? 1 : 0) - (was != 0 && was + d == 0 ? 1 : 0);
    if (moved != 0) ukl_atomic_add((UKL_GLOBAL uint32_t*)(r + RUNS_CHANGED_AT), (uint32_t)moved);
    uint64_t g = h * (uint64_t)(int64_t)d;
    uint32_t lo = ukl_atomic_add((UKL_GLOBAL uint32_t*)(r + RUNS_DIGEST_LO_AT), (uint32_t)g);
    uint32_t carry = lo + (uint32_t)g < lo ? 1u : 0u;
    ukl_atomic_add((UKL_GLOBAL uint32_t*)(r + RUNS_DIGEST_HI_AT), (uint32_t)(g >> 32) + carry);
}

// Place `k`'s diff, the last of its pair written: on `UKL_SHARE` backends, its value indexed immediately; on
// `UKL_SHARE == 0` backends (OpenCL C 1.2 / WebGPU), indexing runs in a launch after via `<op>_index` / `runs_index_deferred`.
UKL_INLINE void runs_diff(Blk r, uint32_t k, int32_t d) {
    I32(r, U64(r, RUNS_DIFF_AT) + 4ul * (uint64_t)k) = d;
#if UKL_SHARE
    runs_index(r, k, d);
#endif
}

#if !UKL_SHARE
// The index phase's places of runs block `r` (its count kernel's, one thread): those claimed since the last, from
// `RUNS_INDEXED_AT`, which moves past them; where they start kept for the lanes (`RUNS_INDEX_FROM_AT`).
UKL_INLINE uint32_t runs_index_take(Blk r) {
    if (U32(r, RUNS_MAGIC_AT) != RUNS_MAGIC) return 0u;
    uint32_t from = U32(r, RUNS_INDEXED_AT), to = runs_len(r);
    if (to < from) to = from;
    U32(r, RUNS_INDEX_FROM_AT) = from;
    U32(r, RUNS_INDEXED_AT) = to;
    return to - from;
}
// The index phase's item `w` of runs block `r`: its `w`th place taken, if it has one, indexed.
UKL_INLINE void runs_index_item(Blk r, uint32_t w) {
    if (U32(r, RUNS_MAGIC_AT) != RUNS_MAGIC) return;
    uint32_t from = U32(r, RUNS_INDEX_FROM_AT);
    if (w >= U32(r, RUNS_INDEXED_AT) - from) return;
    runs_index(r, from + w, runs_sign(r, from + w));
}
#endif
// Deferred value indexing for `UKL_SHARE == 0` backends (OpenCL C 1.2 / WebGPU): called in a post-write dispatch once
// all `runs_set` and `runs_diff` writes from the writer dispatch are ordered by the dispatch boundary.
UKL_INLINE void runs_index_deferred(Blk r, uint32_t k) { runs_index(r, k, runs_sign(r, k)); }

// Its pairs' move of the state digest.
UKL_INLINE uint64_t runs_digest(CBlk r) { return (uint64_t)U32(r, RUNS_DIGEST_HI_AT) << 32 | (uint64_t)U32(r, RUNS_DIGEST_LO_AT); }
