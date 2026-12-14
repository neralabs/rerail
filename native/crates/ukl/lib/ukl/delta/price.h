// ukl/delta/price.h: what a plan prices a chain's steps by (the *Priced Chain Orders* page, §4), read from the traces
// in place: a probe's cost, member by member, from their indexes alone (`State::probe_price`), and a column's
// statistics from the newest layer's kept sketch (`State::stats`' reading).
#pragma once
#include <ukl/delta/trace.h>
#include <ukl/delta/sketch.h>

// Whether an index of layer `l`'s own rows answers a key on the `n` columns `cols` (4 bits a column; `Layer::serves`):
// the canonical order beginning with them, a sorted order whose key begins with them, a packed layer's permutation
// index on its one column, or a hashed index on exactly them.
UKL_INLINE bool layer_serves(Layer l, uint64_t cols, uint32_t n) {
    if (n == 0u) return false;
    bool lead = n <= l.arity;
    for (uint32_t j = 0u; j < n && lead; j++) lead = l.order[j] == ((uint32_t)(cols >> (4u * j)) & (MAX_COLS - 1u));
    if (lead) return true;
    if (n == 1u && l.enc != (CBlk)0 && l.encoding != ENC_RANGED && packed_perm(l.enc, (uint32_t)cols & (MAX_COLS - 1u)) != (CBlk)0) return true;
    for (uint32_t x = 0u, ne = layer_entries(l); x < ne; x++) {
        CBlk ix = layer_entry(l, x);
        uint32_t nk = U32(ix, INDEX_NCOLS_AT), ord = U32(ix, INDEX_ORDERED_AT);
        bool same = (ord == INDEX_ORDER || ord == INDEX_ORDER_ROWS) ? nk >= n : ord == 0u && nk == n;
        for (uint32_t t = 0u; t < n && same; t++) same = entry_col(ix, t) == ((uint32_t)(cols >> (4u * t)) & (MAX_COLS - 1u));
        if (same) return true;
    }
    return false;
}

// What a probe of the state at `head` by the `n` columns `cols` costs (`State::probe_price`): 1 a member whose index
// answers the key (a delta's key index on its first column, a layer's `layer_serves`), else each of its rows. Of no
// key, every row.
UKL_INLINE uint64_t probe_price(DT t, uint32_t head, uint64_t cols, uint32_t n) {
    uint64_t total = 0u;
    for (uint32_t k = head, step = 0u; k != NONE && step < MAX_LAYERS; step++) {
        Layer l = layer_of(t, k);
        uint32_t c0 = (uint32_t)cols & (MAX_COLS - 1u);
        bool served = l.delta ? n > 0u && U64(l.rows, RUNS_KIX_AT + 8u * c0) != 0u : layer_serves(l, cols, n);
        total += served ? 1u : (uint64_t)(l.end - l.start);
        k = l.below;
    }
    return total;
}

// Whether member `l` (a layer, or a delta) answers a key on the `n` columns `cols` by an index.
UKL_INLINE bool member_serves(Layer l, uint64_t cols, uint32_t n) {
    if (n == 0u) return false;
    return l.delta ? U64(l.rows, RUNS_KIX_AT + 8u * ((uint32_t)cols & (MAX_COLS - 1u))) != 0u : layer_serves(l, cols, n);
}

// What a probe of the state at `head` by the `n` columns `cols` costs once its index is built (`State::probe_built`):
// 1 a member; in `*build` each row of a member no index answers, built once. Of no key, every row and no build.
UKL_INLINE uint64_t probe_built(DT t, uint32_t head, uint64_t cols, uint32_t n, UKL_PRIVATE uint64_t* build) {
    *build = 0u;
    if (n == 0u) return probe_price(t, head, cols, n);
    uint64_t total = 0u;
    for (uint32_t k = head, step = 0u; k != NONE && step < MAX_LAYERS; step++) {
        Layer l = layer_of(t, k);
        total += 1u;
        if (!member_serves(l, cols, n)) *build += (uint64_t)(l.end - l.start);
        k = l.below;
    }
    return total;
}

// Whether every member of the state at `head` answers a key on the `n` columns `cols` by an index (`State::serves`).
UKL_INLINE bool state_serves(DT t, uint32_t head, uint64_t cols, uint32_t n) {
    if (n == 0u) return false;
    for (uint32_t k = head, step = 0u; k != NONE && step < MAX_LAYERS; step++) {
        Layer l = layer_of(t, k);
        if (!member_serves(l, cols, n)) return false;
        k = l.below;
    }
    return true;
}

// Column `c`'s kept sketch in layer `l`: its bytes `at..end` of its rows' block; false when it keeps none.
UKL_INLINE bool layer_kept(Layer l, uint32_t c, UKL_PRIVATE uint32_t* at, UKL_PRIVATE uint32_t* end) {
    if (l.delta) return false;
    uint32_t len = span_len(l.rows, REL_SKETCHES_AT);
    if (len == 0u || c >= len / 8u) return false;
    // The directory of `RelSpan<u8>`s, its offset in bytes (a span's unit its element's alignment).
    uint32_t e = span_at(l.rows, REL_SKETCHES_AT, 1u) + 8u * c;
    uint32_t n = span_len(l.rows, e);
    if (n == 0u) return false;
    *at = span_at(l.rows, e, 1u);
    *end = *at + n;
    return true;
}

// Column `c`'s reading in layer `l`'s kept sketch (`Layer::reading`): false when it keeps none.
UKL_INLINE bool layer_reading(Layer l, uint32_t c, UKL_PRIVATE SkReading* r) {
    uint32_t at, end;
    return layer_kept(l, c, &at, &end) && sk_reading(l.rows, at, end, r);
}

// Value `v`'s rows in column `c` of the state at `head`, by its newest layer's sketch's exact counts (`State::count`):
// false when it keeps none.
UKL_INLINE bool state_count(DT t, uint32_t head, uint32_t c, int64_t v, UKL_PRIVATE uint64_t* out) {
    for (uint32_t k = head, step = 0u; k != NONE && step < MAX_LAYERS; step++) {
        Layer l = layer_of(t, k);
        if (!l.delta) {
            uint32_t at, end;
            return layer_kept(l, c, &at, &end) && sk_count_in(l.rows, at, end, v, out);
        }
        k = l.below;
    }
    return false;
}

// Column `c`'s reading of the state at `head` (`State::reading`): its newest layer's sketch, a delta's rows not in it
// (an estimate), into `r`; all 0 when it keeps none.
UKL_INLINE void state_reading(DT t, uint32_t head, uint32_t c, UKL_PRIVATE SkReading* r) {
    r->rows = 0u;
    r->ndv = 0u;
    r->sq = 0u;
    for (uint32_t k = head, step = 0u; k != NONE && step < MAX_LAYERS; step++) {
        Layer l = layer_of(t, k);
        if (!l.delta) {
            if (!layer_reading(l, c, r)) {
                r->rows = 0u;
                r->ndv = 0u;
                r->sq = 0u;
            }
            return;
        }
        k = l.below;
    }
}
