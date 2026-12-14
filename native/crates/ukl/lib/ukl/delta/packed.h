#pragma once
#include <ukl/delta/op.h>

// ukl/delta/packed.h: a layer's encoded rows, read in place (AD-005 step 4): the floor's reads of a frozen integer
// column (`rerail_delta_core::col::IntCol`), a packed relation's columns and permutation indexes (`::packed`: the
// Packed and Dict encodings), and a ranged relation's (`::ranged`). Each read is arithmetic on the words where they
// lie, as the floor's: a descriptor's spans are relative to it, so a read starts from the descriptor's place.

// Ids `lo..hi`.
typedef struct Span {
    uint32_t lo, hi;
} Span;

// A value's mask of `b` bits (0 to 64).
UKL_INLINE uint64_t ic_mask(uint32_t b) { return b == 0u ? 0u : b >= 64u ? ~(uint64_t)0u : (((uint64_t)1u << b) - 1u); }

// The bits at bit `bit` of the words at `w`, masked (`col::rd_bit`): a column's words end with a spare one, so the
// word after a value's first is always there.
UKL_INLINE uint64_t ic_bits(CBlk w, uint64_t bit, uint64_t mask) {
    uint32_t k = (uint32_t)(bit >> 6), sh = (uint32_t)(bit & 63u);
    uint64_t a = U64(w, 8u * k), b = U64(w, 8u * k + 8u);
    return ((a >> sh) | ((b << 1) << (63u - sh))) & mask;
}

// The words `n` values of `b` bits take, and the spare one (`col::words`).
UKL_INLINE uint64_t ic_words(uint64_t n, uint32_t b) { return (n * b + 63u) / 64u + 1u; }

// `LINE`'s line at position `i`: `(i * slope) >> 16` of the 128-bit product, modulo 2^64 (`col::Dec::on_line`), from
// 64-bit products: the slope's low half's (unsigned, exact) and its high half's (signed, under 2^63).
UKL_INLINE int64_t ic_line(uint32_t i, int64_t slope) {
    uint64_t lo = (uint64_t)i * (uint64_t)(uint32_t)slope;
    int64_t hi = (int64_t)i * (slope >> 32);
    return (int64_t)(((uint64_t)hi << 16) + (lo >> 16));
}

// The column at `c`: its words and its runs' (or groups', or distinct values') words.
UKL_INLINE CBlk ic_data(CBlk c) { return c + span_at(c, IC_DATA_AT, 8u); }
UKL_INLINE CBlk ic_runs(CBlk c) { return c + span_at(c, IC_RUNS_AT, 8u); }
UKL_INLINE uint32_t ic_len(CBlk c) { return U32(c, IC_N_AT); }

// Run `k`'s first position (the length past the last run).
UKL_INLINE uint32_t ic_run_start(CBlk c, uint32_t k) {
    uint32_t rbits = U32(c, IC_RBITS_AT);
    return k >= U32(c, IC_NRUNS_AT) ? ic_len(c) : (uint32_t)ic_bits(ic_runs(c), (uint64_t)k * rbits, ic_mask(rbits));
}

// Value `i` of the column at `c` (`IntCol::get`).
UKL_INLINE int64_t ic_get(CBlk c, uint32_t i) {
    uint32_t tag = U32(c, IC_TAG_AT), bits = U32(c, IC_BITS_AT), rbits = U32(c, IC_RBITS_AT);
    int64_t base = I64(c, IC_BASE_AT);
    if (tag == COL_CONST) return base;
    if (tag == COL_PACK) return base + (int64_t)ic_bits(ic_data(c), (uint64_t)i * bits, ic_mask(bits));
    if (tag == COL_RUNS) {
        // The run holding `i`: the last whose first position is at most `i`.
        uint32_t lo = 0u, hi = U32(c, IC_NRUNS_AT);
        while (hi - lo > 1u) {
            uint32_t mid = lo + ((hi - lo) >> 1);
            if (ic_run_start(c, mid) <= i) lo = mid; else hi = mid;
        }
        return base + (int64_t)ic_bits(ic_data(c), (uint64_t)lo * bits, ic_mask(bits));
    }
    if (tag == COL_LINE) {
        uint64_t r = bits == 0u ? 0u : ic_bits(ic_data(c), (uint64_t)i * bits, ic_mask(bits));
        return base + ic_line(i, I64(c, IC_SLOPE_AT)) + I64(c, IC_RMIN_AT) + (int64_t)r;
    }
    if (tag == COL_GROUPS) {
        // Its group's minimum, then its residual at the group's width from the group's offset.
        CBlk runs = ic_runs(c);
        uint32_t k = i >> COL_GROUP_LOG;
        uint64_t entries = ic_words(U32(c, IC_NRUNS_AT), bits) * 64u;
        uint64_t min = ic_bits(runs, (uint64_t)k * bits, ic_mask(bits));
        uint64_t e = ic_bits(runs, entries + (uint64_t)k * rbits, ic_mask(rbits));
        uint32_t w = (uint32_t)(e & ((1u << COL_WIDTH_BITS) - 1u));
        uint64_t r = ic_bits(ic_data(c), (e >> COL_WIDTH_BITS) + (uint64_t)(i & ((1u << COL_GROUP_LOG) - 1u)) * w, ic_mask(w));
        return base + (int64_t)min + (int64_t)r;
    }
    // DICT: its index among the sorted distinct values, then that value.
    uint64_t k = ic_bits(ic_data(c), (uint64_t)i * rbits, ic_mask(rbits));
    return base + (int64_t)ic_bits(ic_runs(c), k * bits, ic_mask(bits));
}

// The first position of the sorted column at `c` whose value is not less than `v`.
UKL_INLINE uint32_t ic_lower_bound(CBlk c, int64_t v) {
    uint32_t lo = 0u, hi = ic_len(c);
    while (lo < hi) {
        uint32_t mid = lo + ((hi - lo) >> 1);
        if (ic_get(c, mid) < v) lo = mid + 1u; else hi = mid;
    }
    return lo;
}

// ---- a packed relation (`packed::Packed`) ---------------------------------------------------------------------------

// Its column `c`'s descriptor (`PCol`).
UKL_INLINE CBlk packed_col(CBlk p, uint32_t c) { return p + span_at(p, PACKED_COLS_AT, PCOL_ALIGN) + c * PCOL_BYTES; }

// Column `pc`'s value at `i`, its parts joined (`ColDec::whole`).
UKL_INLINE int64_t pcol_whole(CBlk pc, uint32_t i) {
    uint32_t s = U32(pc, PCOL_SPLIT_AT);
    int64_t hi = ic_get(pc + PCOL_HI_AT, i);
    return (s == 0u || s >= 64u) ? hi : (int64_t)(((uint64_t)hi << s) | (uint64_t)ic_get(pc + PCOL_LO_AT, i));
}

// Row `pos`'s value in column `c` (`Packed::get`): a relative column's parts less column 0's same parts.
UKL_INLINE int64_t packed_get(CBlk p, uint32_t pos, uint32_t c) {
    CBlk pc = packed_col(p, c);
    if (U32(pc, PCOL_REL_AT) == 0u) return pcol_whole(pc, pos);
    int64_t b = pcol_whole(packed_col(p, 0u), pos), hi = ic_get(pc + PCOL_HI_AT, pos);
    uint32_t s = U32(pc, PCOL_SPLIT_AT);
    if (s == 0u || s >= 63u) return hi + b;
    int64_t lo = ic_get(pc + PCOL_LO_AT, pos) + (b & (int64_t)((1ull << s) - 1ull));
    return (int64_t)(((uint64_t)(hi + (b >> s)) << s) | (uint64_t)lo);
}

// Its permutation index on column `c` (`PIndex`), or 0.
UKL_INLINE CBlk packed_perm(CBlk p, uint32_t c) {
    CBlk ixs = p + span_at(p, PACKED_INDEXES_AT, PIX_ALIGN);
    for (uint32_t x = 0u, n = U32(p, PACKED_NINDEX_AT); x < n; x++)
        if (U32(ixs + x * PIX_BYTES, PIX_COL_AT) == c) return ixs + x * PIX_BYTES;
    return (CBlk)0;
}

// The positions in index `ix`'s `perm` of the rows whose column is `v` (`Layer::perm_range`): its key's span of
// `starts`, empty when no key is `v`.
UKL_INLINE Span perm_span(CBlk ix, int64_t v) {
    CBlk keys = ix + PIX_KEYS_AT, starts = ix + PIX_STARTS_AT;
    uint32_t k = ic_lower_bound(keys, v);
    Span s = {0u, 0u};
    if (k < ic_len(keys) && ic_get(keys, k) == v) {
        s.lo = (uint32_t)ic_get(starts, k);
        s.hi = (uint32_t)ic_get(starts, k + 1u);
#if !RERAIL_TRUST_MAPPED
        if (s.hi < s.lo) s.hi = s.lo;
#endif
    }
    return s;
}

// ---- a ranged relation (`ranged::Columns`) --------------------------------------------------------------------------

// Row `i`'s value in column `c` (`RangedCol::get`): its range's column, or its two parts'.
UKL_INLINE int64_t ranged_get(CBlk r, uint32_t i, uint32_t c) {
    CBlk rc = r + span_at(r, RANGED_COLS_AT, RCOL_ALIGN) + c * RCOL_BYTES, ranges = rc + span_at(rc, RCOL_RANGES_AT, IC_ALIGN);
    uint32_t k = i >> RANGE_BITS, j = i & ((1u << RANGE_BITS) - 1u);
    if (U32(rc, RCOL_PARTS_AT) == 1u) return ic_get(ranges + k * IC_BYTES, j);
    int64_t hi = ic_get(ranges + 2u * k * IC_BYTES, j), lo = ic_get(ranges + (2u * k + 1u) * IC_BYTES, j);
    uint32_t s = U32(rc, RCOL_SPLIT_AT);
    return s >= 64u ? hi : (int64_t)(((uint64_t)hi << s) | (uint64_t)lo);
}
