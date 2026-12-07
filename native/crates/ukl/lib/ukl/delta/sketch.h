// ukl/delta/sketch.h: a column's sketch worked in fixed memory and kept as its bytes (`rerail_delta_core::sketch`'s
// `SketchW`, form by form): its rows, its registers, its join counters, and its exact counts while they fit (a few
// values, a page of them, a label set, then rank counts). Its kept bytes are `SketchW::encode_into`'s, so every reader
// reads it as the host's (`sketch::reading`). A working sketch lies in a region of the launch's scratch slot.
#pragma once
#include <ukl/delta/op.h>
#include <ukl/reads/relation.h>
#include <ukl/group.h>
// The relation writer's rows (`rel_own`) and the state's reads (`state_get`).
#include <ukl/delta/relw.h>
#include <ukl/delta/trace.h>

#define SK_NO_VALUE (-1ll)
#define SK_PAST 0xFFFFFFFFFFFFFFFFull
#define SK_FEW_FORM 0u
#define SK_PAGE_FORM 1u
#define SK_LABELS_FORM 2u
#define SK_RANKS_FORM 3u

typedef struct SketchWork {
    uint64_t rows, form, few_len;
    int64_t page_base;
    uint64_t page_ndv, page_sq, label_cap, label_len, label_sq, label_zero;
    uint8_t registers[SKETCH_REGISTERS];
    int32_t counters[SKETCH_BUCKETS];
    int64_t few[SKETCH_FEW][2];
    uint32_t page[SKETCH_DENSE_WIDTH];
    int64_t labels[SKETCH_SPARSE_SLOTS][2];
    uint32_t ranks[SKETCH_REGISTERS * SKETCH_RANKS];
} SketchWork;
typedef CLIF_BLOCK_SPACE SketchWork* Sk;
typedef char sketch_work_fits[sizeof(SketchWork) <= SKETCH_WORK ? 1 : -1];

UKL_INLINE uint64_t sk_hash(int64_t v) { return clif_bloom_hash((CLIF_BLOCK_SPACE const uint8_t*)0, 0u, (uint64_t)v); }
UKL_INLINE uint32_t sk_bucket(uint64_t h) { return (uint32_t)((h >> 8) & 0xFFu); }
UKL_INLINE int32_t sk_sign(uint64_t h) { return (h & 1u) == 0u ? 1 : -1; }
UKL_INLINE uint32_t sk_reg(uint64_t h) { return (uint32_t)(h >> 56); }
UKL_INLINE uint32_t sk_rho(uint64_t h) {
    uint64_t x = (h << 8) | 0x80u;
    uint32_t z = 0u;
    while ((x & 0x8000000000000000ull) == 0u) { x <<= 1; z++; }
    return z + 1u;
}
UKL_INLINE uint32_t sk_cell(uint32_t r, uint32_t rho) { return r * SKETCH_RANKS + (rho < SKETCH_RANKS ? rho : SKETCH_RANKS) - 1u; }
UKL_INLINE bool sk_labelled(int64_t v) { return v >= 0 && v < SKETCH_LABEL_LIMIT; }

UKL_INLINE void sk_clear(Sk w) {
    w->rows = 0u;
    w->form = SK_FEW_FORM;
    w->few_len = 0u;
    for (uint32_t r = 0u; r < SKETCH_REGISTERS; r++) w->registers[r] = 0u;
    for (uint32_t b = 0u; b < SKETCH_BUCKETS; b++) w->counters[b] = 0;
}

UKL_INLINE void sk_counter_add(Sk w, uint64_t h, int64_t n) {
    uint32_t b = sk_bucket(h);
    w->counters[b] = (int32_t)((uint32_t)w->counters[b] + (uint32_t)sk_sign(h) * (uint32_t)n);
}

// A register's rank: its highest rank of any row, from its rank counts.
UKL_INLINE uint8_t sk_register(Sk w, uint32_t r) {
    for (uint32_t i = SKETCH_RANKS; i > 0u; i--)
        if (w->ranks[r * SKETCH_RANKS + i - 1u] > 0u) return (uint8_t)i;
    return 0u;
}
UKL_INLINE void sk_ranks_begin(Sk w) {
    for (uint32_t i = 0u; i < SKETCH_REGISTERS * SKETCH_RANKS; i++) w->ranks[i] = 0u;
}
UKL_INLINE void sk_rank_put(Sk w, int64_t x, uint64_t n) {
    uint64_t h = sk_hash(x);
    w->ranks[sk_cell(sk_reg(h), sk_rho(h))] += (uint32_t)n;
}
UKL_INLINE void sk_ranks_made(Sk w) {
    for (uint32_t r = 0u; r < SKETCH_REGISTERS; r++) w->registers[r] = sk_register(w, r);
    w->form = SK_RANKS_FORM;
    w->few_len = SK_PAST;
}

// -- the few values

UKL_INLINE bool sk_few_add(Sk w, int64_t v, int64_t n) {
    for (uint32_t i = 0u; i < w->few_len; i++)
        if (w->few[i][0] == v) { w->few[i][1] += n; return true; }
    if (w->few_len == SKETCH_FEW) return false;
    w->few[w->few_len][0] = v;
    w->few[w->few_len][1] = n;
    w->few_len++;
    return true;
}
// The value's count left, or -1 when it has none to take.
UKL_INLINE int64_t sk_few_remove(Sk w, int64_t v, int64_t n) {
    for (uint32_t i = 0u; i < w->few_len; i++) {
        if (w->few[i][0] != v) continue;
        if (w->few[i][1] <= 0) return -1;
        w->few[i][1] = w->few[i][1] - n > 0 ? w->few[i][1] - n : 0;
        return w->few[i][1];
    }
    return -1;
}

// -- a page

UKL_INLINE uint32_t sk_page_at(Sk w, int64_t v) {
    if (v < w->page_base) return NONE;
    uint64_t d = (uint64_t)v - (uint64_t)w->page_base;
    return d < (uint64_t)SKETCH_DENSE_WIDTH ? (uint32_t)d : NONE;
}
UKL_INLINE bool sk_page_add(Sk w, int64_t v, uint64_t k) {
    uint32_t i = sk_page_at(w, v);
    if (i == NONE) return false;
    uint64_t n = w->page[i];
    if (n == 0u) w->page_ndv++;
    w->page_sq += 2u * n * k + k * k;
    w->page[i] += (uint32_t)k;
    return true;
}
UKL_INLINE void sk_page_remove(Sk w, int64_t v, uint64_t k) {
    uint32_t i = sk_page_at(w, v);
    if (i == NONE) return;
    uint64_t n = w->page[i];
    k = k < n ? k : n;
    if (k == 0u) return;
    w->page_sq -= 2u * n * k - k * k;
    w->page[i] -= (uint32_t)k;
    if (w->page[i] == 0u) w->page_ndv--;
}

// -- a label set

UKL_INLINE uint32_t sk_label_slot(Sk w, int64_t v) {
    uint32_t m = (uint32_t)w->label_cap - 1u, at = (uint32_t)sk_hash(v) & m;
    while (w->labels[at][0] != SK_NO_VALUE && w->labels[at][0] != v) at = (at + 1u) & m;
    return at;
}
// Room for one more value: its slots doubled, each entry placed again in slot order (its old slots held in the rank
// counts' words meanwhile, four a slot).
UKL_INLINE void sk_label_grow(Sk w) {
    uint32_t cap = (uint32_t)w->label_cap;
    if (2u * ((uint32_t)w->label_len + 1u) <= cap || cap >= SKETCH_SPARSE_SLOTS) return;
    for (uint32_t i = 0u; i < cap; i++)
        for (uint32_t j = 0u; j < 2u; j++) {
            uint64_t x = (uint64_t)w->labels[i][j];
            w->ranks[4u * i + 2u * j] = (uint32_t)x;
            w->ranks[4u * i + 2u * j + 1u] = (uint32_t)(x >> 32);
        }
    w->label_cap = 2u * cap;
    for (uint32_t i = 0u; i < 2u * cap; i++) { w->labels[i][0] = SK_NO_VALUE; w->labels[i][1] = 0; }
    w->label_len = 0u;
    for (uint32_t i = 0u; i < cap; i++) {
        int64_t e0 = (int64_t)((uint64_t)w->ranks[4u * i] | ((uint64_t)w->ranks[4u * i + 1u] << 32));
        int64_t e1 = (int64_t)((uint64_t)w->ranks[4u * i + 2u] | ((uint64_t)w->ranks[4u * i + 3u] << 32));
        if (e0 == SK_NO_VALUE) continue;
        uint32_t at = sk_label_slot(w, e0);
        w->labels[at][0] = e0;
        w->labels[at][1] = e1;
        w->label_len++;
    }
}
UKL_INLINE void sk_labels_begin(Sk w) {
    w->label_cap = SKETCH_SPARSE_FIRST;
    for (uint32_t i = 0u; i < SKETCH_SPARSE_FIRST; i++) { w->labels[i][0] = SK_NO_VALUE; w->labels[i][1] = 0; }
    w->label_len = w->label_sq = w->label_zero = 0u;
    w->form = SK_LABELS_FORM;
    w->few_len = SK_PAST;
}
UKL_INLINE void sk_label_put(Sk w, int64_t v, uint64_t n) {
    if (n == 0u) return;
    sk_label_grow(w);
    uint32_t at = sk_label_slot(w, v);
    if (w->labels[at][0] == SK_NO_VALUE) w->label_len++;
    w->labels[at][0] = v;
    w->labels[at][1] = (int64_t)n;
    w->label_sq += n * n;
}
UKL_INLINE bool sk_label_add(Sk w, int64_t v, uint64_t k) {
    if (!sk_labelled(v)) return false;
    if (w->label_len >= SKETCH_SPARSE_LIMIT && w->labels[sk_label_slot(w, v)][0] == SK_NO_VALUE) return false;
    sk_label_grow(w);
    uint32_t at = sk_label_slot(w, v);
    if (w->labels[at][0] == SK_NO_VALUE) {
        w->labels[at][0] = v;
        w->labels[at][1] = 0;
        w->label_len++;
    } else if (w->labels[at][1] == 0) {
        w->label_zero--;
    }
    uint64_t n = (uint64_t)w->labels[at][1];
    w->label_sq += 2u * n * k + k * k;
    w->labels[at][1] += (int64_t)k;
    return true;
}
UKL_INLINE void sk_label_remove(Sk w, int64_t v, uint64_t k) {
    if (!sk_labelled(v)) return;
    uint32_t at = sk_label_slot(w, v);
    uint64_t n = (uint64_t)w->labels[at][1];
    k = k < n ? k : n;
    if (w->labels[at][0] != v || k == 0u) return;
    w->label_sq -= 2u * n * k - k * k;
    w->labels[at][1] -= (int64_t)k;
    if (n == k) w->label_zero++;
}

// Its `FEW + 1`th value: a page when they lie in one, else a label set when they are labels, else rank counts.
UKL_INLINE void sk_end_few(Sk w, int64_t v, uint64_t n) {
    int64_t base = v & ~((int64_t)SKETCH_DENSE_WIDTH - 1);
    uint32_t len = (uint32_t)w->few_len;
    bool in_page = sk_labelled(v), labels = sk_labelled(v);
    for (uint32_t i = 0u; i < len; i++) {
        in_page = in_page && w->few[i][0] >= base && w->few[i][0] - base < SKETCH_DENSE_WIDTH;
        labels = labels && sk_labelled(w->few[i][0]);
    }
    if (in_page) {
        for (uint32_t i = 0u; i < SKETCH_DENSE_WIDTH; i++) w->page[i] = 0u;
        w->page_base = base;
        w->page_ndv = 0u;
        w->page_sq = 0u;
        for (uint32_t i = 0u; i < len; i++) {
            w->page_ndv += w->few[i][1] > 0 ? 1u : 0u;
            w->page[(uint32_t)(w->few[i][0] - base)] = (uint32_t)w->few[i][1];
            w->page_sq += (uint64_t)w->few[i][1] * (uint64_t)w->few[i][1];
        }
        sk_page_add(w, v, n);
        w->form = SK_PAGE_FORM;
        w->few_len = SK_PAST;
    } else if (labels) {
        sk_labels_begin(w);
        for (uint32_t i = 0u; i < len; i++) sk_label_put(w, w->few[i][0], (uint64_t)w->few[i][1]);
        sk_label_add(w, v, n);
    } else {
        sk_ranks_begin(w);
        for (uint32_t i = 0u; i < len; i++) sk_rank_put(w, w->few[i][0], (uint64_t)w->few[i][1]);
        sk_rank_put(w, v, n);
        sk_ranks_made(w);
    }
}

// `n` rows of `v` (`SketchW::add_n`).
UKL_INLINE void sk_add(Sk w, int64_t v, uint64_t n) {
    if (n == 0u) return;
    uint64_t h = sk_hash(v);
    uint32_t r = sk_reg(h), rho = sk_rho(h);
    if (rho > w->registers[r]) w->registers[r] = (uint8_t)rho;
    if (w->form == SK_RANKS_FORM) w->ranks[sk_cell(r, rho)] += (uint32_t)n;
    sk_counter_add(w, h, (int64_t)n);
    w->rows += n;
    if (w->form == SK_LABELS_FORM) {
        if (sk_label_add(w, v, n)) return;
        sk_ranks_begin(w);
        for (uint32_t i = 0u; i < w->label_cap; i++)
            if (w->labels[i][0] != SK_NO_VALUE && w->labels[i][1] > 0) sk_rank_put(w, w->labels[i][0], (uint64_t)w->labels[i][1]);
        sk_rank_put(w, v, n);
        sk_ranks_made(w);
    } else if (w->form == SK_PAGE_FORM) {
        if (sk_page_add(w, v, n)) return;
        bool labels = sk_labelled(v) && w->page_ndv < SKETCH_SPARSE_LIMIT;
        if (labels) sk_labels_begin(w); else sk_ranks_begin(w);
        for (uint32_t i = 0u; i < SKETCH_DENSE_WIDTH; i++) {
            uint64_t k = w->page[i];
            if (k == 0u) continue;
            if (labels) sk_label_put(w, w->page_base + (int64_t)i, k); else sk_rank_put(w, w->page_base + (int64_t)i, k);
        }
        if (labels) sk_label_add(w, v, n);
        else { sk_rank_put(w, v, n); sk_ranks_made(w); }
    } else if (w->form == SK_FEW_FORM) {
        if (!sk_few_add(w, v, (int64_t)n)) sk_end_few(w, v, n);
    }
}

// `n` rows of `v` taken out, as they were put in (`SketchW::remove_n`).
UKL_INLINE void sk_remove(Sk w, int64_t v, uint64_t n) {
    n = n < w->rows ? n : w->rows;
    if (n == 0u) return;
    uint64_t h = sk_hash(v);
    uint32_t r = sk_reg(h), rho = sk_rho(h);
    sk_counter_add(w, h, -(int64_t)n);
    w->rows -= n;
    if (w->form == SK_LABELS_FORM) sk_label_remove(w, v, n);
    else if (w->form == SK_PAGE_FORM) sk_page_remove(w, v, n);
    else if (w->form == SK_FEW_FORM) {
        if (sk_few_remove(w, v, (int64_t)n) != 0) return;
        // A value with no rows left: the few values' registers made again from those with rows.
        for (uint32_t q = 0u; q < SKETCH_REGISTERS; q++) w->registers[q] = 0u;
        for (uint32_t i = 0u; i < w->few_len; i++) {
            if (w->few[i][1] <= 0) continue;
            uint64_t g = sk_hash(w->few[i][0]);
            uint32_t q = sk_reg(g), p = sk_rho(g);
            if (p > w->registers[q]) w->registers[q] = (uint8_t)p;
        }
    } else {
        uint32_t at = sk_cell(r, rho);
        w->ranks[at] = w->ranks[at] > (uint32_t)n ? w->ranks[at] - (uint32_t)n : 0u;
        uint32_t capped = rho < SKETCH_RANKS ? rho : SKETCH_RANKS;
        if (w->ranks[at] == 0u && capped >= w->registers[r]) w->registers[r] = sk_register(w, r);
    }
}

// ---- its kept bytes ------------------------------------------------------------------------------------------------

// A reader of kept bytes `at..end` of block `b`: false once past them or past a varint's 64 bits.
typedef struct SkIn {
    CBlk b;
    uint32_t at, end;
    bool ok;
} SkIn;
UKL_INLINE uint8_t sk_byte(UKL_PRIVATE SkIn* in) {
    if (in->at >= in->end) { in->ok = false; return 0u; }
    return in->b[in->at++];
}
UKL_INLINE uint64_t sk_varint(UKL_PRIVATE SkIn* in) {
    uint64_t v = 0u;
    for (uint32_t shift = 0u; shift < 64u; shift += 7u) {
        uint8_t x = sk_byte(in);
        v |= (uint64_t)(x & 0x7Fu) << shift;
        if ((x & 0x80u) == 0u) return v;
    }
    in->ok = false;
    return 0u;
}
UKL_INLINE int64_t sk_unzigzag(uint64_t v) { return (int64_t)(v >> 1) ^ -(int64_t)(v & 1u); }
UKL_INLINE uint64_t sk_zigzag(int64_t v) { return ((uint64_t)v << 1) ^ (uint64_t)(v >> 63); }

// ---- its reading, from its kept bytes ------------------------------------------------------------------------------

// What a kept sketch reads (`sketch::Reading`): its rows, distinct values and sum of squared rows a value.
typedef struct SkReading {
    uint64_t rows, ndv, sq;
} SkReading;

// A register of rank `rank`'s share of the registers' sum, in units of `2^-SKETCH_HLL_UNIT` (`sketch::register_share`).
UKL_INLINE uint64_t sk_share(uint32_t rank) { return rank > SKETCH_HLL_UNIT ? 0u : (uint64_t)1u << (SKETCH_HLL_UNIT - rank); }

// `log2 z` for `1 <= z < 2^32`, in units of `2^-30` (`sketch::log2_q30`).
UKL_INLINE uint64_t sk_log2_q30(uint64_t z) {
    uint64_t ip = 63u - (uint64_t)ukl_clz64(z);
    uint64_t y = (z << 30u) >> ip, f = 0u;
    for (uint32_t i = 0u; i < 30u; i++) {
        y = (y * y) >> 30u;
        f <<= 1u;
        if (y >= ((uint64_t)1u << 31u)) {
            y >>= 1u;
            f |= 1u;
        }
    }
    return ip << 30u | f;
}

// Distinct values from the registers' sum and zeros (`sketch::estimate_of`): HyperLogLog in integers, its small-range
// correction `m ln (m / zeros)`; at least 1 and at most `rows`.
UKL_INLINE uint64_t sk_estimate(uint64_t sum, uint32_t zeros, uint64_t rows) {
    if (rows == 0u) return 0u;
    uint64_t m = SKETCH_REGISTERS, est;
    if (sum == 0u) {
        est = rows;
    } else if (zeros > 0u && 2u * (uint64_t)SKETCH_HLL_A <= 5u * m * sum) {
        uint64_t lm = (uint64_t)ukl_ctz64(m) << 30u;
        est = ((lm - sk_log2_q30((uint64_t)zeros)) * (uint64_t)SKETCH_HLL_M_LN2 + ((uint64_t)1u << 45u)) >> 46u;
    } else {
        est = ((uint64_t)SKETCH_HLL_A + sum / 2u) / sum;
    }
    return est < 1u ? 1u : est > rows ? rows : est;
}

UKL_INLINE uint64_t sk_sat_add(uint64_t a, uint64_t b) { return a + b < a ? 0xFFFFFFFFFFFFFFFFull : a + b; }
// `a * b`, saturating, by 32-bit halves: no division. The M5's Metal back end (AGXMetalG17X) crashed compiling
// `plan_order_order` and `plan_lines_fold` with the overflow test `b > MAX / a` of two run-time operands (AD-028).
UKL_INLINE uint64_t sk_sat_mul(uint64_t a, uint64_t b) {
    uint64_t ah = a >> 32, al = a & 0xFFFFFFFFull, bh = b >> 32, bl = b & 0xFFFFFFFFull;
    if (ah != 0u && bh != 0u) return 0xFFFFFFFFFFFFFFFFull;
    // One of `ah` and `bh` is 0: the middle term is one product of two 32-bit halves.
    uint64_t mid = ah * bl + al * bh;
    if (mid > 0xFFFFFFFFull) return 0xFFFFFFFFFFFFFFFFull;
    uint64_t lo = al * bl, r = lo + (mid << 32);
    return r < lo ? 0xFFFFFFFFFFFFFFFFull : r;
}

// The rows of value `v` the kept bytes `b[at..end]` count exactly (`sketch::count`): its few values', a page's or a
// label set's (0 a value it does not hold); false when they keep rank counts alone, or are not a sketch's.
UKL_INLINE bool sk_count_in(CBlk b, uint32_t at, uint32_t end, int64_t v, UKL_PRIVATE uint64_t* out) {
    SkIn in;
    in.b = b;
    in.at = at;
    in.end = end;
    in.ok = true;
    if (sk_byte(&in) != SKETCH_FORMAT) return false;
    uint32_t form = sk_byte(&in);
    sk_varint(&in);
    for (uint32_t x = 0u; x < SKETCH_REGISTERS; x++) sk_byte(&in);
    for (uint32_t x = 0u; x < SKETCH_BUCKETS; x++) sk_varint(&in);
    uint64_t n = sk_varint(&in), found = 0u;
    if (!in.ok) return false;
    if (form == SK_FEW_FORM) {
        for (uint64_t e = 0u; e < n && in.ok; e++) {
            int64_t x = sk_unzigzag(sk_varint(&in));
            uint64_t k = sk_varint(&in);
            if (x == v) found = k;
        }
    } else if (form == SK_PAGE_FORM) {
        int64_t base = sk_unzigzag(sk_varint(&in));
        uint64_t i = 0u;
        for (uint64_t e = 0u; e < n && in.ok; e++) {
            i += sk_varint(&in);
            uint64_t k = sk_varint(&in);
            if ((int64_t)((uint64_t)base + i) == v) found = k;
        }
    } else if (form == SK_LABELS_FORM) {
        for (uint64_t e = 0u; e < n && in.ok; e++) {
            uint64_t x = sk_varint(&in), k = sk_varint(&in);
            if ((int64_t)x == v) found = k;
        }
    } else {
        return false;
    }
    if (!in.ok) return false;
    *out = found;
    return true;
}

// The reading of the kept bytes `b[at..end]` (`sketch::reading`), as they stream: false when they are not a sketch's of
// this format.
UKL_INLINE bool sk_reading(CBlk b, uint32_t at, uint32_t end, UKL_PRIVATE SkReading* r) {
    SkIn in;
    in.b = b;
    in.at = at;
    in.end = end;
    in.ok = true;
    if (sk_byte(&in) != SKETCH_FORMAT) return false;
    uint32_t form = sk_byte(&in);
    uint64_t rows = sk_varint(&in), sum = 0u, squares = 0u;
    uint32_t zeros = 0u;
    for (uint32_t x = 0u; x < SKETCH_REGISTERS; x++) {
        uint32_t rank = sk_byte(&in);
        sum += sk_share(rank);
        zeros += rank == 0u ? 1u : 0u;
    }
    for (uint32_t x = 0u; x < SKETCH_BUCKETS; x++) {
        int64_t c = (int64_t)(int32_t)sk_unzigzag(sk_varint(&in));
        uint64_t a = (uint64_t)(c < 0 ? -c : c);
        squares = sk_sat_add(squares, a * a);
    }
    uint64_t count = sk_varint(&in), ndv = 0u, sq = 0u;
    if (!in.ok) return false;
    if (form == SK_FEW_FORM) {
        if (count > SKETCH_FEW) return false;
        for (uint64_t e = 0u; e < count && in.ok; e++) {
            sk_varint(&in);
            uint64_t k = sk_varint(&in);
            ndv += (int64_t)k > 0 ? 1u : 0u;
            sq += k * k;
        }
    } else if (form == SK_PAGE_FORM) {
        sk_varint(&in);
        uint64_t i = 0u;
        for (uint64_t e = 0u; e < count && in.ok; e++) {
            uint64_t step = sk_varint(&in);
            if ((e > 0u && step == 0u) || step >= (uint64_t)SKETCH_DENSE_WIDTH - i) return false;
            i += step;
            uint64_t k = sk_varint(&in);
            sq += k * k;
        }
        ndv = count;
    } else if (form == SK_LABELS_FORM) {
        for (uint64_t e = 0u; e < count && in.ok; e++) {
            uint64_t v = sk_varint(&in), n = sk_varint(&in);
            if (v >= SKETCH_LABEL_LIMIT) return false;
            if (n > 0u) {
                ndv++;
                sq += n * n;
            }
        }
        if (count > SKETCH_SPARSE_LIMIT) return false;
    } else if (form == SK_RANKS_FORM) {
        uint64_t i = 0u;
        for (uint64_t e = 0u; e < count && in.ok; e++) {
            uint64_t step = sk_varint(&in);
            if ((e > 0u && step == 0u) || step >= (uint64_t)SKETCH_REGISTERS * SKETCH_RANKS - i) return false;
            i += step;
            sk_varint(&in);
        }
        ndv = sk_estimate(sum, zeros, rows);
        uint64_t top = sk_sat_mul(rows, rows);
        sq = squares < rows ? rows : squares > top ? top : squares;
    } else {
        return false;
    }
    if (!in.ok || in.at != end) return false;
    r->rows = rows;
    r->ndv = ndv;
    r->sq = sq;
    return true;
}

// The sketch whose kept bytes are `b[at..end]` (`SketchW::decode`): false, and cleared, when they are not a sketch's of
// this format. With `cleared`, its form's page or rank counts are already 0 (a group cleared them, `sk_clear_form`).
UKL_INLINE bool sk_decode_in(Sk w, CBlk b, uint32_t at, uint32_t end, bool cleared) {
    SkIn in = {b, at, end, true};
    if (sk_byte(&in) != SKETCH_FORMAT) return false;
    uint32_t form = sk_byte(&in);
    sk_clear(w);
    w->rows = sk_varint(&in);
    for (uint32_t r = 0u; r < SKETCH_REGISTERS; r++) w->registers[r] = sk_byte(&in);
    for (uint32_t k = 0u; k < SKETCH_BUCKETS; k++) w->counters[k] = (int32_t)sk_unzigzag(sk_varint(&in));
    uint64_t count = sk_varint(&in);
    if (!in.ok) return false;
    if (form == SK_FEW_FORM) {
        if (count > SKETCH_FEW) return false;
        for (uint32_t k = 0u; k < count; k++) {
            w->few[k][0] = sk_unzigzag(sk_varint(&in));
            w->few[k][1] = (int64_t)sk_varint(&in);
            w->few_len = k + 1u;
        }
    } else if (form == SK_PAGE_FORM) {
        w->page_base = sk_unzigzag(sk_varint(&in));
        if (!cleared)
            for (uint32_t i = 0u; i < SKETCH_DENSE_WIDTH; i++) w->page[i] = 0u;
        w->page_ndv = w->page_sq = 0u;
        uint64_t i = 0u;
        for (uint64_t e = 0u; e < count; e++) {
            uint64_t step = sk_varint(&in);
            if ((e > 0u && step == 0u) || step >= (uint64_t)SKETCH_DENSE_WIDTH - i) return false;
            i += step;
            uint64_t k = sk_varint(&in);
            w->page[i] = (uint32_t)k;
            w->page_ndv++;
            w->page_sq += k * k;
        }
        w->form = SK_PAGE_FORM;
        w->few_len = SK_PAST;
    } else if (form == SK_LABELS_FORM) {
        // Read once to check them, then made as `label_put` makes them.
        SkIn from = in;
        for (uint64_t e = 0u; e < count; e++) {
            int64_t v = (int64_t)sk_varint(&in);
            sk_varint(&in);
            if (!sk_labelled(v)) return false;
        }
        if (count > SKETCH_SPARSE_LIMIT || !in.ok) return false;
        sk_labels_begin(w);
        for (uint64_t e = 0u; e < count; e++) {
            int64_t v = (int64_t)sk_varint(&from);
            sk_label_put(w, v, sk_varint(&from));
        }
    } else if (form == SK_RANKS_FORM) {
        if (!cleared) sk_ranks_begin(w);
        uint64_t i = 0u;
        for (uint64_t e = 0u; e < count; e++) {
            uint64_t step = sk_varint(&in);
            if ((e > 0u && step == 0u) || step >= (uint64_t)SKETCH_REGISTERS * SKETCH_RANKS - i) return false;
            i += step;
            w->ranks[i] = (uint32_t)sk_varint(&in);
        }
        w->form = SK_RANKS_FORM;
        w->few_len = SK_PAST;
    } else {
        return false;
    }
    return in.ok && in.at == end;
}
UKL_INLINE bool sk_decode(Sk w, CBlk b, uint32_t at, uint32_t end) {
    bool ok = sk_decode_in(w, b, at, end, false);
    if (!ok) sk_clear(w);
    return ok;
}
UKL_INLINE bool sk_decode_cleared(Sk w, CBlk b, uint32_t at, uint32_t end) {
    bool ok = sk_decode_in(w, b, at, end, true);
    if (!ok) sk_clear(w);
    return ok;
}

// A writer of kept bytes from `at` of block `b`, or a count of them alone (`b` unset).
typedef struct SkOut {
    Blk b;
    uint32_t at, n;
} SkOut;
UKL_INLINE void sk_put(UKL_PRIVATE SkOut* o, uint8_t x) {
    if (o->b != 0) o->b[o->at + o->n] = x;
    o->n++;
}
UKL_INLINE void sk_put_varint(UKL_PRIVATE SkOut* o, uint64_t v) {
    while (v >= 0x80u) { sk_put(o, (uint8_t)(v | 0x80u)); v >>= 7; }
    sk_put(o, (uint8_t)v);
}

// Its kept bytes (`SketchW::emit`), written or counted.
UKL_INLINE void sk_emit(Sk w, UKL_PRIVATE SkOut* o) {
    sk_put(o, SKETCH_FORMAT);
    sk_put(o, (uint8_t)w->form);
    sk_put_varint(o, w->rows);
    for (uint32_t r = 0u; r < SKETCH_REGISTERS; r++) sk_put(o, w->registers[r]);
    for (uint32_t k = 0u; k < SKETCH_BUCKETS; k++) sk_put_varint(o, sk_zigzag(w->counters[k]));
    if (w->form == SK_FEW_FORM) {
        sk_put_varint(o, w->few_len);
        for (uint32_t i = 0u; i < w->few_len; i++) { sk_put_varint(o, sk_zigzag(w->few[i][0])); sk_put_varint(o, (uint64_t)w->few[i][1]); }
    } else if (w->form == SK_PAGE_FORM) {
        uint64_t n = 0u;
        for (uint32_t i = 0u; i < SKETCH_DENSE_WIDTH; i++) n += w->page[i] > 0u ? 1u : 0u;
        sk_put_varint(o, n);
        sk_put_varint(o, sk_zigzag(w->page_base));
        uint32_t last = 0u;
        for (uint32_t i = 0u; i < SKETCH_DENSE_WIDTH; i++) {
            if (w->page[i] == 0u) continue;
            sk_put_varint(o, i - last);
            sk_put_varint(o, w->page[i]);
            last = i;
        }
    } else if (w->form == SK_LABELS_FORM) {
        uint64_t n = 0u;
        for (uint32_t i = 0u; i < w->label_cap; i++) n += w->labels[i][0] != SK_NO_VALUE && w->labels[i][1] > 0 ? 1u : 0u;
        sk_put_varint(o, n);
        for (uint32_t i = 0u; i < w->label_cap; i++) {
            if (w->labels[i][0] == SK_NO_VALUE || w->labels[i][1] <= 0) continue;
            sk_put_varint(o, (uint64_t)w->labels[i][0]);
            sk_put_varint(o, (uint64_t)w->labels[i][1]);
        }
    } else {
        uint64_t n = 0u;
        for (uint32_t i = 0u; i < SKETCH_REGISTERS * SKETCH_RANKS; i++) n += w->ranks[i] > 0u ? 1u : 0u;
        sk_put_varint(o, n);
        uint32_t last = 0u;
        for (uint32_t i = 0u; i < SKETCH_REGISTERS * SKETCH_RANKS; i++) {
            if (w->ranks[i] == 0u) continue;
            sk_put_varint(o, i - last);
            sk_put_varint(o, w->ranks[i]);
            last = i;
        }
    }
}

// Its kept bytes settled into an exact claim of slot `k`'s block `b`: their offset, and their length in `*len`; NONE
// when the block has no room.
UKL_INLINE uint32_t sk_settle(Sk w, Blk b, UKL_GLOBAL uint32_t* meter, uint32_t k, UKL_PRIVATE uint32_t* len) {
    SkOut count = {0, 0u, 0u};
    sk_emit(w, &count);
    uint32_t at = claim(meter, k, count.n, 8u);
    if (at == NONE) return NONE;
    SkOut out = {b, at, 0u};
    sk_emit(w, &out);
    *len = count.n;
    return at;
}

// ---- by a threadgroup -----------------------------------------------------------------------------------------------
//
// What a sketch's work does across its arrays, by the threads of a group (every one calls each, holding barriers): the
// arrays a kept form decodes into cleared, and its kept bytes counted and written, each entry at its place by a scan
// of the entries' lengths (the same bytes `sk_emit` writes).

// The page or rank counts the kept bytes `b[at..end]` decode into, cleared (`sk_decode_cleared` reads them so).
UKL_INLINE void sk_clear_form(Sk w, CBlk b, uint32_t at, uint32_t end, uint32_t lid, uint32_t lsz) {
    uint32_t form = (end >= at && end - at >= 2u) ? b[at + 1u] : NONE;
    if (form == SK_PAGE_FORM)
        for (uint32_t i = lid; i < SKETCH_DENSE_WIDTH; i += lsz) w->page[i] = 0u;
    if (form == SK_RANKS_FORM)
        for (uint32_t i = lid; i < SKETCH_REGISTERS * SKETCH_RANKS; i += lsz) w->ranks[i] = 0u;
}

UKL_INLINE uint32_t sk_vlen(uint64_t v) {
    uint32_t n = 1u;
    for (; v >= 0x80u; v >>= 7) n++;
    return n;
}
// `v` as a varint at `at` of `b`: where it ends.
UKL_INLINE uint32_t sk_vput(Blk b, uint32_t at, uint64_t v) {
    for (; v >= 0x80u; v >>= 7) b[at++] = (uint8_t)(v | 0x80u);
    b[at++] = (uint8_t)v;
    return at;
}

// The `n` counts' entries that are not 0, each its index's step from the one before it (from 0) and its count: their
// bytes from `pos`, written at `at + pos` of `b` when `b` is set; where they end.
UKL_INLINE uint32_t sk_group_steps(CLIF_BLOCK_SPACE const uint32_t* counts, uint32_t n, Blk b, uint32_t at, uint32_t pos, uint32_t lid, uint32_t lsz, UKL_LOCAL uint32_t* scratch __UKL_PARAMS) {
    uint32_t last = 0u;
    for (uint32_t base = 0u; base < n; base += lsz) {
        uint32_t i = base + lid, k = i < n ? counts[i] : 0u;
        UklScan m = ukl_tg_exclusive_max(k != 0u ? i + 1u : 0u, lid, lsz, scratch __UKL_ARGS);
        uint32_t prev = m.exclusive != 0u ? m.exclusive - 1u : last;
        UklScan o = ukl_tg_exclusive_sum(k != 0u ? sk_vlen(i - prev) + sk_vlen(k) : 0u, lid, lsz, scratch __UKL_ARGS);
        if (b != 0 && k != 0u) sk_vput(b, sk_vput(b, at + pos + o.exclusive, i - prev), k);
        pos += o.total;
        if (m.total != 0u) last = m.total - 1u;
    }
    return pos;
}

// Its kept bytes (`sk_emit`'s), by the group: their length; written at `at` of `b` when `b` is set.
UKL_INLINE uint32_t sk_group_emit(Sk w, Blk b, uint32_t at, uint32_t lid, uint32_t lsz, UKL_LOCAL uint32_t* scratch __UKL_PARAMS) {
    uint32_t form = (uint32_t)w->form, pos = 2u + sk_vlen(w->rows);
    if (b != 0 && lid == 0u) {
        b[at] = SKETCH_FORMAT;
        b[at + 1u] = (uint8_t)form;
        sk_vput(b, at + 2u, w->rows);
    }
    if (b != 0)
        for (uint32_t r = lid; r < SKETCH_REGISTERS; r += lsz) b[at + pos + r] = w->registers[r];
    pos += SKETCH_REGISTERS;
    for (uint32_t base = 0u; base < SKETCH_BUCKETS; base += lsz) {
        uint32_t k = base + lid;
        uint64_t z = k < SKETCH_BUCKETS ? sk_zigzag(w->counters[k]) : 0u;
        UklScan o = ukl_tg_exclusive_sum(k < SKETCH_BUCKETS ? sk_vlen(z) : 0u, lid, lsz, scratch __UKL_ARGS);
        if (b != 0 && k < SKETCH_BUCKETS) sk_vput(b, at + pos + o.exclusive, z);
        pos += o.total;
    }
    if (form == SK_FEW_FORM) {
        // At most `FEW` entries: each thread counts them, one writes them.
        uint32_t n = (uint32_t)w->few_len, len = sk_vlen(n);
        for (uint32_t i = 0u; i < n; i++) len += sk_vlen(sk_zigzag(w->few[i][0])) + sk_vlen((uint64_t)w->few[i][1]);
        if (b != 0 && lid == 0u) {
            uint32_t q = sk_vput(b, at + pos, n);
            for (uint32_t i = 0u; i < n; i++) q = sk_vput(b, sk_vput(b, q, sk_zigzag(w->few[i][0])), (uint64_t)w->few[i][1]);
        }
        return pos + len;
    }
    if (form == SK_LABELS_FORM) {
        uint32_t cap = (uint32_t)w->label_cap, n = 0u;
        for (uint32_t i = lid; i < cap; i += lsz) n += w->labels[i][0] != SK_NO_VALUE && w->labels[i][1] > 0 ? 1u : 0u;
        n = ukl_tg_sum(n, lid, lsz, scratch __UKL_ARGS);
        if (b != 0 && lid == 0u) sk_vput(b, at + pos, n);
        pos += sk_vlen(n);
        for (uint32_t base = 0u; base < cap; base += lsz) {
            uint32_t i = base + lid;
            bool f = i < cap && w->labels[i][0] != SK_NO_VALUE && w->labels[i][1] > 0;
            UklScan o = ukl_tg_exclusive_sum(f ? sk_vlen((uint64_t)w->labels[i][0]) + sk_vlen((uint64_t)w->labels[i][1]) : 0u, lid, lsz, scratch __UKL_ARGS);
            if (b != 0 && f) sk_vput(b, sk_vput(b, at + pos + o.exclusive, (uint64_t)w->labels[i][0]), (uint64_t)w->labels[i][1]);
            pos += o.total;
        }
        return pos;
    }
    bool page = form == SK_PAGE_FORM;
    CLIF_BLOCK_SPACE const uint32_t* counts = page ? (CLIF_BLOCK_SPACE const uint32_t*)w->page : (CLIF_BLOCK_SPACE const uint32_t*)w->ranks;
    uint32_t len = page ? SKETCH_DENSE_WIDTH : SKETCH_REGISTERS * SKETCH_RANKS, n = 0u;
    for (uint32_t i = lid; i < len; i += lsz) n += counts[i] != 0u ? 1u : 0u;
    n = ukl_tg_sum(n, lid, lsz, scratch __UKL_ARGS);
    if (b != 0 && lid == 0u) {
        uint32_t q = sk_vput(b, at + pos, n);
        if (page) sk_vput(b, q, sk_zigzag(w->page_base));
    }
    pos += sk_vlen(n) + (page ? sk_vlen(sk_zigzag(w->page_base)) : 0u);
    return sk_group_steps(counts, len, b, at, pos, lid, lsz, scratch __UKL_ARGS);
}


// ---- its rows, by a threadgroup ------------------------------------------------------------------------------------
//
// A column's rows added, then its kills taken, as `sk_add` and `sk_remove` do them in order (the twin's), by the
// threads of a group in rounds of a row a thread. What is commutative runs on every thread at once, by atomics on the
// working sketch: the registers' maxima, the buckets' counters, the rank counts (the ranks form, the last: none leaves
// it) and a page's counts while every value of the round lies in the page. A round that may change the form (a value
// outside the page, the few values, a label set: their bytes follow the order rows came in) runs on one thread, in
// order.

UKL_INLINE void sk_atomic_add(CLIF_BLOCK_SPACE uint32_t* p, uint32_t v) { ukl_atomic_add((UKL_GLOBAL uint32_t*)p, v); }
// Register `r` raised to `rho` by a CAS of the word holding it (four registers a word).
UKL_INLINE void sk_atomic_register(Sk w, uint32_t r, uint32_t rho) {
    UKL_GLOBAL uint32_t* word = (UKL_GLOBAL uint32_t*)(w->registers + (r & ~3u));
    uint32_t at = 8u * (r & 3u);
    for (uint32_t was = *word;;) {
        if ((was >> at & 0xFFu) >= rho) return;
        uint32_t got = ukl_atomic_cas(word, was, (was & ~(0xFFu << at)) | (rho << at));
        if (got == was) return;
        was = got;
    }
}
// A count less one, never below 0 (a CAS), as `sk_remove` takes a rank count.
UKL_INLINE void sk_atomic_less(CLIF_BLOCK_SPACE uint32_t* p) {
    UKL_GLOBAL uint32_t* q = (UKL_GLOBAL uint32_t*)p;
    for (uint32_t was = *q; was != 0u;) {
        uint32_t got = ukl_atomic_cas(q, was, was - 1u);
        if (got == was) return;
        was = got;
    }
}

// One row of `v` added in the ranks form or a page holding it, by atomics: in a page, its square's growth.
UKL_INLINE uint64_t sk_add_shared(Sk w, int64_t v) {
    uint64_t h = sk_hash(v);
    uint32_t r = sk_reg(h), rho = sk_rho(h);
    sk_atomic_register(w, r, rho);
    sk_atomic_add((CLIF_BLOCK_SPACE uint32_t*)&w->counters[sk_bucket(h)], (uint32_t)sk_sign(h));
    if (w->form == SK_RANKS_FORM) {
        sk_atomic_add(&w->ranks[sk_cell(r, rho)], 1u);
        return 0u;
    }
    uint64_t n = ukl_atomic_add((UKL_GLOBAL uint32_t*)&w->page[sk_page_at(w, v)], 1u);
    return 2u * n + 1u;
}

// The rows of column `c` a reader `R` reads (`len(o)` of them, row `i`'s value `get(o, i, c)`) added (`sk_add` of each,
// in order), by the group: `name` (`name##_rows`, one thread, adds the rows `from..to` in order: a call, so that in
// vector code its one lane runs the function's scalar version). A layer's rows are its relation's, or its encoded
// form's (AD-005 step 4), so the operation says how they are read.
#define SK_GROUP_ADD(name, R, len, get)                                                                             \
    UKL_INLINE void name##_rows(Sk w, R o, uint32_t c, uint32_t from, uint32_t to) {                                \
        for (uint32_t i = from; i < to; i++) sk_add(w, get(o, i, c), 1u);                                           \
    }                                                                                                               \
    UKL_INLINE void name(Sk w, R o, uint32_t c, uint32_t lid, uint32_t lsz, UKL_LOCAL uint32_t* scratch __UKL_PARAMS) { \
        uint32_t n = len(o);                                                                                        \
        for (uint32_t base = 0u; base < n; base += lsz) {                                                           \
            uint32_t i = base + lid, form = (uint32_t)w->form;                                                      \
            int64_t v = i < n ? get(o, i, c) : 0;                                                                   \
            bool fits = form == SK_RANKS_FORM || (form == SK_PAGE_FORM && (i >= n || sk_page_at(w, v) != NONE));    \
            bool all = ukl_tg_agree(ukl_tg_min(fits ? 1u : 0u, lid, lsz, scratch __UKL_ARGS), lid, scratch) != 0u;  \
            if (all) {                                                                                              \
                uint64_t sq = i < n ? sk_add_shared(w, v) : 0u;                                                     \
                /* a square's growth is under 2^33: its low 16 bits and the rest summed apart, each under 32 bits */ \
                uint32_t lo = ukl_tg_sum((uint32_t)(sq & 0xFFFFu), lid, lsz, scratch __UKL_ARGS);                  \
                uint32_t hi = ukl_tg_sum((uint32_t)(sq >> 16), lid, lsz, scratch __UKL_ARGS);                      \
                uint32_t fresh = ukl_tg_sum(sq == 1u ? 1u : 0u, lid, lsz, scratch __UKL_ARGS);                     \
                if (lid == 0u) {                                                                                    \
                    w->rows += (n - base < lsz ? n - base : lsz);                                                   \
                    if (form == SK_PAGE_FORM) {                                                                     \
                        w->page_sq += (uint64_t)lo + ((uint64_t)hi << 16);                                          \
                        w->page_ndv += fresh;                                                                       \
                    }                                                                                               \
                }                                                                                                   \
            } else if (lid == 0u) {                                                                                 \
                name##_rows(w, o, c, base, n - base < lsz ? n : base + lsz);                                        \
            }                                                                                                       \
            ukl_tg_barrier_device();                                                                                \
        }                                                                                                           \
    }

// The kills `from..to` of `gone` (their ids at column 1 of relation `rel` of `b`) taken from column `c` of the state
// `below` of `t`, in order (one thread).
UKL_INLINE void sk_remove_rows(Sk w, DT t, uint32_t below, CBlk b, uint32_t rel, uint32_t c, uint32_t from, uint32_t to) {
    for (uint32_t j = from; j < to; j++) sk_remove(w, state_get(t, below, (uint32_t)rel_own(b, rel, j, 1u), c), 1u);
}

// The kills taken (`sk_remove` of each, in order), by the group. In the ranks form a kill takes a row, a bucket's count
// and a rank count (to 0 at the least), each by an atomic, while rows are left (the first ones, in order, as the
// twin's do while it has rows); then each register at most the ranks' last is its ranks' highest again, which is what
// the twin's lowering of it, kill by kill, ends at. In any other form, one thread in order.
UKL_INLINE void sk_group_remove(Sk w, DT t, uint32_t below, CBlk b, uint32_t rel, uint32_t c, uint32_t lid, uint32_t lsz, UKL_LOCAL uint32_t* scratch __UKL_PARAMS) {
    uint32_t n = rel_own_len(b, rel);
    if (n == 0u) return;
    if (w->form != SK_RANKS_FORM) {
        if (lid == 0u) sk_remove_rows(w, t, below, b, rel, c, 0u, n);
        ukl_tg_barrier_device();
        return;
    }
    uint64_t rows = w->rows;
    uint32_t take = rows < (uint64_t)n ? (uint32_t)rows : n;
    for (uint32_t j = lid; j < take; j += lsz) {
        uint64_t h = sk_hash(state_get(t, below, (uint32_t)rel_own(b, rel, j, 1u), c));
        sk_atomic_add((CLIF_BLOCK_SPACE uint32_t*)&w->counters[sk_bucket(h)], (uint32_t)(-sk_sign(h)));
        sk_atomic_less(&w->ranks[sk_cell(sk_reg(h), sk_rho(h))]);
    }
    ukl_tg_barrier_device();
    if (lid == 0u) w->rows = rows - take;
    if (take != 0u)
        for (uint32_t r = lid; r < SKETCH_REGISTERS; r += lsz)
            if (w->registers[r] <= SKETCH_RANKS) w->registers[r] = sk_register(w, r);
    ukl_tg_barrier_device();
}
