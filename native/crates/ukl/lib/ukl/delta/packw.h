#pragma once
#include <ukl/delta/packed.h>

// ukl/delta/packw.h: a layer's encoded rows, written (AD-005 step 4): the floor's choice of a column's encoding from
// its statistics (`flat::encode`: `Stats`, `Scan::sizes`, `Sizes::pick`, `Sizes::dict`, `dict_limit`), and how the
// words a choice's values lie in are made, a word at a time (each from the fields whose bits fall in it: no word is
// shared, so none is cleared first). What the values are is the caller's.

// ---- 128-bit integers: the floor's residuals and slopes are `i128` --------------------------------------------------

typedef struct I128 {
    uint64_t lo;
    int64_t hi;
} I128;
UKL_INLINE I128 i128_of(int64_t x) {
    I128 r;
    r.lo = (uint64_t)x;
    r.hi = x >> 63;
    return r;
}
UKL_INLINE I128 i128_sub(I128 a, I128 b) {
    I128 r;
    r.lo = a.lo - b.lo;
    r.hi = (int64_t)((uint64_t)a.hi - (uint64_t)b.hi - (a.lo < b.lo ? 1u : 0u));
    return r;
}
UKL_INLINE bool i128_lt(I128 a, I128 b) { return a.hi < b.hi || (a.hi == b.hi && a.lo < b.lo); }
// A field at a time (a lane's choice of a value, not of a structure).
UKL_INLINE I128 i128_pick(bool t, I128 a, I128 b) {
    I128 r;
    r.lo = t ? a.lo : b.lo;
    r.hi = t ? a.hi : b.hi;
    return r;
}
UKL_INLINE I128 i128_min(I128 a, I128 b) { return i128_pick(i128_lt(b, a), b, a); }
UKL_INLINE I128 i128_max(I128 a, I128 b) { return i128_pick(i128_lt(a, b), b, a); }
// The least and greatest, as the floor's `i128::MAX` and `i128::MIN` start a range.
UKL_INLINE I128 i128_top() {
    I128 r;
    r.lo = ~(uint64_t)0u;
    r.hi = 0x7FFFFFFFFFFFFFFFll;
    return r;
}
UKL_INLINE I128 i128_bottom() {
    I128 r;
    r.lo = 0u;
    r.hi = -0x7FFFFFFFFFFFFFFFll - 1;
    return r;
}
// `(i * slope) >> 16`, exact (`i` under 2^32): the product's high word less `i` for a negative slope (its unsigned
// reading is `slope + 2^64`), then an arithmetic shift.
UKL_INLINE I128 i128_line(uint32_t i, int64_t slope) {
    uint64_t lo = (uint64_t)i * (uint64_t)slope;
    uint64_t hi = ukl_umulhi64((uint64_t)i, (uint64_t)slope) - (slope < 0 ? (uint64_t)i : 0u);
    I128 r;
    r.lo = (lo >> 16) | (hi << 48);
    r.hi = (int64_t)hi >> 16;
    return r;
}
// Value `x`'s residual at position `i` from the line through `first` at `slope` (`encode::resid`).
UKL_INLINE I128 enc_resid(int64_t x, int64_t first, uint32_t i, int64_t slope) {
    I128 f = i128_of(first), t = i128_line(i, slope), at;
    at.lo = f.lo + t.lo;
    at.hi = (int64_t)((uint64_t)f.hi + (uint64_t)t.hi + (at.lo < f.lo ? 1u : 0u));
    return i128_sub(i128_of(x), at);
}

// The line's slope through `n` values from `first` to `last`, in 1/65,536ths a row (`Stats::piece`): the 128-bit
// quotient, toward zero, its low word. The difference's magnitude is under 2^64, so shifted it is under 2^80: its
// quotient by a 32-bit divisor in 32-bit steps.
UKL_INLINE int64_t enc_slope(int64_t first, int64_t last, uint32_t n) {
    if (n < 2u) return 0;
    I128 d = i128_sub(i128_of(last), i128_of(first));
    bool neg = d.hi < 0;
    d = i128_pick(neg, i128_sub(i128_of(0), d), d);
    uint64_t q = (uint64_t)(n - 1u), mlo = d.lo << 16, mhi = d.lo >> 48;
    uint64_t r = mhi % q;
    uint64_t t = (r << 32) | (mlo >> 32), q1 = t / q;
    r = t % q;
    t = (r << 32) | (mlo & 0xFFFFFFFFu);
    uint64_t lo = (q1 << 32) | (t / q);
    return neg ? (int64_t)(0u - lo) : (int64_t)lo;
}

// ---- the choice -----------------------------------------------------------------------------------------------------

// The bits a value of range `r` takes (`col::bits_for`).
UKL_INLINE uint32_t enc_bits(uint64_t r) { return 64u - ukl_clz64(r); }

// A sequence's statistics (`Stats` joined, its groups closed): its values' range, run count, `GROUPS`' summed widths
// and greatest group minimum, the line's first value and slope, the residuals' range, and its length.
typedef struct EncStats {
    int64_t lo, hi, ghi, first, slope;
    I128 rlo, rhi;
    uint64_t gbits;
    uint32_t runs, n;
} EncStats;

// A column's encoding (`encode::Choice`).
typedef struct Choice {
    uint32_t tag, bits, rbits, nruns, n;
    int64_t base, slope, rmin;
    uint64_t data_words, runs_words;
} Choice;
UKL_INLINE uint64_t choice_bytes(Choice c) { return c.tag == COL_CONST ? 0u : 8u * (c.data_words + c.runs_words); }

// Past every size: `usize::MAX`, and a `RUNS` past its bound on runs (`usize::MAX / 4` a part).
#define ENC_NO (~(uint64_t)0u)
#define ENC_FAR (ENC_NO / 4u)

// Every encoding's size (`Scan::sizes`, with `Stats::scan`'s line): `is_const` when it is `CONST`. Written through a
// pointer, not returned: a function Metal's compiler chose to call, returning this struct (120 bytes) by value, failed
// the M3's back end ("unable to translate instruction: ret { %struct.EncStats, ... }", `metal-tt`), and with it the
// trace module's `encplan` pipeline.
typedef struct Sizes {
    EncStats s;
    bool is_const;
    Choice done;
    uint32_t bits, rbits, gb, eb, lbits;
    int64_t rmin;
    uint64_t pack, runs0, runs1, groups0, groups1, line, best;
} Sizes;

UKL_INLINE Choice choice_const(uint32_t n, int64_t base) {
    Choice c;
    c.tag = COL_CONST;
    c.bits = 0u;
    c.rbits = 0u;
    c.nruns = 0u;
    c.n = n;
    c.base = base;
    c.slope = 0;
    c.rmin = 0;
    c.data_words = 1u;
    c.runs_words = 0u;
    return c;
}

UKL_INLINE void enc_sizes(EncStats s, uint32_t max_runs, UKL_PRIVATE Sizes* zp) {
    Sizes z;
    z.s = s;
    z.is_const = s.n == 0u || s.lo == s.hi;
    z.done = choice_const(s.n, s.n == 0u ? 0 : s.lo);
    if (z.is_const) {
        *zp = z;
        return;
    }
    uint32_t n = s.n;
    // The line: its residuals' range (no line past 64 bits, or below `i64::MIN`).
    I128 range = i128_sub(s.rhi, s.rlo);
    bool fits = (int64_t)s.rlo.lo >> 63 == s.rlo.hi;
    z.line = ENC_NO;
    z.lbits = 64u;
    z.rmin = 0;
    if (range.hi == 0 && fits) {
        z.lbits = enc_bits(range.lo);
        z.line = ic_words(n, z.lbits);
        z.rmin = (int64_t)s.rlo.lo;
    }
    z.bits = enc_bits((uint64_t)s.hi - (uint64_t)s.lo);
    z.pack = ic_words(n, z.bits);
    z.rbits = enc_bits(n);
    z.runs0 = s.runs > max_runs ? ENC_FAR : ic_words(s.runs, z.bits);
    z.runs1 = s.runs > max_runs ? ENC_FAR : ic_words(s.runs, z.rbits);
    uint32_t ngroups = (n + (1u << COL_GROUP_LOG) - 1u) >> COL_GROUP_LOG;
    z.gb = enc_bits((uint64_t)s.ghi - (uint64_t)s.lo);
    z.eb = COL_WIDTH_BITS + enc_bits(s.gbits);
    z.groups0 = s.gbits / 64u + 2u;
    z.groups1 = ic_words(ngroups, z.gb) + ic_words(ngroups, z.eb);
    uint64_t b = z.pack;
    b = z.runs0 + z.runs1 < b ? z.runs0 + z.runs1 : b;
    b = z.line < b ? z.line : b;
    b = z.groups0 + z.groups1 < b ? z.groups0 + z.groups1 : b;
    z.best = b;
    *zp = z;
}

// The smallest of PACK, RUNS, LINE and GROUPS, or the constant (`Sizes::pick`).
UKL_INLINE Choice enc_pick(Sizes z) {
    if (z.is_const) return z.done;
    Choice c = choice_const(z.s.n, z.s.lo);
    uint64_t runs = z.runs0 + z.runs1, groups = z.groups0 + z.groups1, other = z.pack;
    other = runs < other ? runs : other;
    other = z.line < other ? z.line : other;
    if (z.best == groups && z.best < other) {
        c.tag = COL_GROUPS;
        c.bits = z.gb;
        c.rbits = z.eb;
        c.nruns = (z.s.n + (1u << COL_GROUP_LOG) - 1u) >> COL_GROUP_LOG;
        c.data_words = z.groups0;
        c.runs_words = z.groups1;
        return c;
    }
    if (z.best == runs) {
        c.tag = COL_RUNS;
        c.bits = z.bits;
        c.rbits = z.rbits;
        c.nruns = z.s.runs;
        c.data_words = z.runs0;
        c.runs_words = z.runs1;
        return c;
    }
    if (z.best == z.line && z.line < z.pack) {
        c.tag = COL_LINE;
        c.bits = z.lbits;
        c.base = z.s.first;
        c.slope = z.s.slope;
        c.rmin = z.rmin;
        c.data_words = z.line;
        return c;
    }
    c.tag = COL_PACK;
    c.bits = z.bits;
    c.data_words = z.pack;
    return c;
}

// The most distinct values a `DICT` could have and win (`Sizes::dict_limit`, `encode::dict_limit`): 0 when none.
UKL_INLINE uint64_t enc_dict_limit(Sizes z) {
    if (z.is_const) return 0u;
    uint64_t most = 0u;
    for (uint32_t cb = 1u; cb < (z.bits < 32u ? z.bits : 32u); cb++) {
        uint64_t w = ic_words(z.s.n, cb);
        if (w >= z.best) continue;
        uint64_t k = (z.best - w - 1u) * 64u / z.bits, room = (uint64_t)1u << cb;
        k = room < k ? room : k;
        most = k > most ? k : most;
    }
    return most;
}

// `DICT` of `distinct` values where it is smaller than every other encoding (`Sizes::dict`); its tag CONST else.
UKL_INLINE Choice enc_dict(Sizes z, uint32_t distinct) {
    Choice c = choice_const(z.s.n, z.s.lo);
    if (z.is_const || distinct < 2u) return c;
    uint32_t cb = enc_bits(distinct - 1u);
    uint64_t dw = ic_words(z.s.n, cb), vw = ic_words(distinct, z.bits);
    if (dw + vw >= z.best) return c;
    c.tag = COL_DICT;
    c.bits = z.bits;
    c.rbits = cb;
    c.nruns = distinct;
    c.data_words = dw;
    c.runs_words = vw;
    return c;
}

// The encoding a column read at random takes (`IntFrom::plan`'s `choose`): `RUNS` only with `RUNS_FOR_READS` runs or
// fewer, `DICT` of its `distinct` values where it is smallest and they are within its limit.
#define ENC_RUNS_FOR_READS 32u
UKL_INLINE Choice enc_for_reads(EncStats s, uint32_t distinct) {
    Sizes z;
    enc_sizes(s, ENC_RUNS_FOR_READS, &z);
    uint64_t limit = enc_dict_limit(z);
    if (limit >= 2u && (uint64_t)distinct <= limit) {
        Choice d = enc_dict(z, distinct);
        if (d.tag == COL_DICT) return d;
    }
    return enc_pick(z);
}

// ---- the words ------------------------------------------------------------------------------------------------------

// Field `f`'s bits (`b` wide, `x` under 2^b) that fall in word `k` of words whose fields lie back to back from bit
// `at`: shifted to their place in the word.
UKL_INLINE uint64_t enc_field_bits(uint64_t at, uint32_t b, uint64_t x, uint32_t k) {
    uint64_t w0 = (uint64_t)k * 64u;
    if (at >= w0 + 64u || at + b <= w0) return 0u;
    return at >= w0 ? x << (uint32_t)(at - w0) : x >> (uint32_t)(w0 - at);
}
// The fields of `b` bits from bit 0 that word `k` holds, of `m`: the first and the one past the last.
UKL_INLINE uint32_t enc_first_field(uint32_t k, uint32_t b) { return (uint32_t)(((uint64_t)k * 64u) / b); }
UKL_INLINE uint32_t enc_end_field(uint32_t k, uint32_t b, uint32_t m) {
    uint64_t e = ((uint64_t)k * 64u + 63u) / b + 1u;
    return e < m ? (uint32_t)e : m;
}
