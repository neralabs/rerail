// ukl/delta/range.h: a chain step's range probe (R14; the *Incremental Primitives* page, §11), read where the chain
// block lays it out: by `chains` (the steps it marks) and by the wave (its probe's narrowing). The twins: `chains`'
// `range_read` and `range_of`, the wave's `range_bounds`.

#pragma once
#include <ukl/delta/trace.h>

// Whether a comparison's code is one a range reads: `<`, `<=`, `>`, `>=` (the filter's codes 2 to 5).
UKL_INLINE bool rg_ranges(uint32_t code) { return code >= 2u && code <= 5u; }

// The step after step `s`.
UKL_INLINE uint32_t rg_next(CBlk ch, uint32_t s) { return s + 4u * (CH_STEP_WORDS + CH_COL_WORDS * U32(ch, s + 8u)); }

// Filter step `q`'s comparison as trace step `s`'s range: true, the entry (0 or 1) that reads a column `s` binds in
// `*j` (its frame column `adds`, a column bound there and not one its probe is keyed by) and that column in `*c`; the
// other entry a constant or a frame column bound before `s`. False: not a range of `s`.
UKL_INLINE bool rg_read(CBlk ch, uint32_t s, uint32_t q, UKL_PRIVATE uint32_t* j, UKL_PRIVATE uint32_t* c) {
    uint32_t f = U32(ch, s + 24u);
    if (f == NONE || U32(ch, q) != CH_OP_FILTER || !rg_ranges(U32(ch, q + 12u) & 0xFFu)) return false;
    uint32_t e0 = q + 4u * CH_STEP_WORDS, e1 = e0 + 4u * CH_COL_WORDS;
    bool r0 = U32(ch, e0) == CH_TAG_READ && (U32(ch, e0 + 4u) & 0xFFu) == f;
    bool r1 = U32(ch, e1) == CH_TAG_READ && (U32(ch, e1 + 4u) & 0xFFu) == f;
    if (r0 == r1) return false;
    uint32_t mine = r0 ? e0 : e1, other = r0 ? e1 : e0, ot = U32(ch, other);
    bool before = ot == CH_TAG_SYM || ot == CH_TAG_NUM || (ot == CH_TAG_READ && (U32(ch, other + 4u) & 0xFFu) != f);
    uint32_t col = U32(ch, mine + 4u) >> 16u & 0xFFu;
    if (!before || col >= U32(ch, s + 8u) || col >= 32u) return false;
    if (U32(ch, s + 4u * (CH_STEP_WORDS + CH_COL_WORDS * col)) != CH_TAG_BIND || (U32(ch, s + 28u) >> col & 1u) != 0u) return false;
    *j = r0 ? 0u : 1u;
    *c = col;
    return true;
}

// Trace step `s`'s range probe (CH_WH_RANGE_*): true, its filter's place in `*q`, the entry of the filter that reads the
// step's column in `*j` and that column in `*c`. False: not ranged.
UKL_INLINE bool rg_of(CBlk ch, uint32_t s, UKL_PRIVATE uint32_t* q, UKL_PRIVATE uint32_t* j, UKL_PRIVATE uint32_t* c) {
    uint32_t d = (U32(ch, s + 12u) & CH_WH_RANGE_MASK) >> CH_WH_RANGE_SHIFT;
    if (d == 0u) return false;
    uint32_t at = s;
    for (uint32_t k = 0u; k < d; k++) at = rg_next(ch, at);
    *q = at;
    return rg_read(ch, s, at, j, c);
}

// The inclusive range `*lo..=*hi` of the values `x` for which comparison `code` holds, `x code v` when `first`, else
// `v code x`; empty (`*lo > *hi`) when none does. The filter's meaning: a signed order.
UKL_INLINE void rg_bounds(uint32_t code, bool first, int64_t v, UKL_PRIVATE int64_t* lo, UKL_PRIVATE int64_t* hi) {
    int64_t mn = (int64_t)0x8000000000000000ull, mx = (int64_t)0x7FFFFFFFFFFFFFFFull;
    // `v < x` is `x > v`: the converse.
    uint32_t k = first ? code : code == 2u ? 4u : code == 3u ? 5u : code == 4u ? 2u : 3u;
    *lo = mn;
    *hi = mx;
    if (k == 2u) {
        if (v == mn) { *lo = mx; *hi = mn; } else *hi = v - 1;
    } else if (k == 3u) {
        *hi = v;
    } else if (k == 4u) {
        if (v == mx) { *lo = mx; *hi = mn; } else *lo = v + 1;
    } else {
        *lo = v;
    }
}
