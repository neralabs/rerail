// ukl/delta/fns.h: the functions a rule calls (R13; the *Incremental Primitives* page, §9), a `map` step's: one
// evaluator of the whole table, its twin `rerail_delta_twins::functions` step for step, for every device. A function's
// number and its signature are the twin's (`FN_*`, `FN_SIGS`: `<ukl/delta/layout.h>`).
//
// The pieces copied at many sites, or large, are calls (`UKL_LARGE`: `uc_word`, `sv_put`, `sv_range`, `fn_convert`,
// ...): forced inlining made the wave module's functions large enough that ptxas took 115 s on it (`wave.uglykl`).
//
// A text argument is an atom's bytes, read where the atoms hold them (always UTF-8: the atoms hold `str`s). A text
// result is made by `Fo`: counted (a `map` step's `count`: its length), written into the room the count gave (its
// `write`), or compared as it is made with a bound result's text (a test): the same code all three times.
//
// The floats are Soufflé's, as keys that order as the floats do (the twin's `float_key`). Their arithmetic is IEEE
// binary64's, rounded to nearest, ties to even, in integer operations (a device without doubles runs the same code):
// `fl_add`, `fl_mul`, `fl_div`. A float's text is Rust's `Display` of it (the shortest digits that read back as it,
// by Rust's `flt2dec::strategy::dragon::format_shortest`, ported); a text's float is Rust's `str::parse::<f64>` (its
// value correctly rounded, by exact integer arithmetic over its first 800 digits and a sticky digit past them).
#pragma once
#include <ukl/delta/op.h>
#include <ukl/delta/text.h>
#include <ukl/delta/unicode.h>

// ---- texts ------------------------------------------------------------------------------------------------------------

// A text: bytes `at..at + len` of `b`.
typedef struct Ft {
    CBlk b;
    uint32_t at, len;
} Ft;
UKL_INLINE Ft ft_of(CBlk b, uint32_t at, uint32_t len) {
    Ft x;
    x.b = b;
    x.at = at;
    x.len = len;
    return x;
}
UKL_INLINE uint32_t ft_byte(Ft x, uint32_t k) { return (uint32_t)x.b[x.at + k]; }
// Bytes `a..b` of `x`, a text of their own.
UKL_INLINE Ft ft_cut(Ft x, uint32_t a, uint32_t b) { return ft_of(x.b, x.at + a, b - a); }

// The character at byte `*k` of `x` (its UTF-8 read), `*k` moved past it.
UKL_LARGE uint32_t ft_char(Ft x, UKL_PRIVATE uint32_t* k) {
    uint32_t b0 = ft_byte(x, *k);
    if (b0 < 0x80u) { *k += 1u; return b0; }
    if (b0 < 0xE0u) { uint32_t c = (b0 & 0x1Fu) << 6 | (ft_byte(x, *k + 1u) & 0x3Fu); *k += 2u; return c; }
    if (b0 < 0xF0u) {
        uint32_t c = (b0 & 0x0Fu) << 12 | (ft_byte(x, *k + 1u) & 0x3Fu) << 6 | (ft_byte(x, *k + 2u) & 0x3Fu);
        *k += 3u;
        return c;
    }
    uint32_t c = (b0 & 0x07u) << 18 | (ft_byte(x, *k + 1u) & 0x3Fu) << 12 | (ft_byte(x, *k + 2u) & 0x3Fu) << 6 | (ft_byte(x, *k + 3u) & 0x3Fu);
    *k += 4u;
    return c;
}
// The character ending at byte `*k` of `x`, `*k` moved to its start.
UKL_INLINE uint32_t ft_char_back(Ft x, UKL_PRIVATE uint32_t* k) {
    uint32_t a = *k - 1u;
    while (a > 0u && (ft_byte(x, a) & 0xC0u) == 0x80u) a--;
    *k = a;
    uint32_t at = a;
    return ft_char(x, &at);
}
// Its characters.
UKL_INLINE uint32_t ft_chars(Ft x) {
    uint32_t n = 0u;
    for (uint32_t k = 0u; k < x.len; k++) n += (ft_byte(x, k) & 0xC0u) != 0x80u ? 1u : 0u;
    return n;
}
// The byte character `c` starts at (its length past its last).
UKL_INLINE uint32_t ft_char_at(Ft x, uint32_t c) {
    uint32_t k = 0u;
    for (uint32_t i = 0u; i < c && k < x.len; i++) ft_char(x, &k);
    return k;
}
// Whether `x` holds character `c`.
UKL_INLINE bool ft_holds(Ft x, uint32_t c) {
    for (uint32_t k = 0u; k < x.len;)
        if (ft_char(x, &k) == c) return true;
    return false;
}
// Whether bytes `at..` of `x` start with `y`.
UKL_INLINE bool ft_has_at(Ft x, uint32_t at, Ft y) {
    if (at + y.len > x.len) return false;
    for (uint32_t k = 0u; k < y.len; k++)
        if (ft_byte(x, at + k) != ft_byte(y, k)) return false;
    return true;
}
// The first byte from `from` where `y` lies in `x` (NONE: nowhere).
UKL_INLINE uint32_t ft_find(Ft x, Ft y, uint32_t from) {
    for (uint32_t at = from; at + y.len <= x.len; at++)
        if (ft_has_at(x, at, y)) return at;
    return NONE;
}
// The first byte `c` (ASCII) is at in `x` (NONE: nowhere), and its last.
UKL_INLINE uint32_t ft_first(Ft x, uint32_t c) {
    for (uint32_t k = 0u; k < x.len; k++)
        if (ft_byte(x, k) == c) return k;
    return NONE;
}
UKL_INLINE uint32_t ft_last(Ft x, uint32_t c) {
    for (uint32_t k = x.len; k > 0u; k--)
        if (ft_byte(x, k - 1u) == c) return k - 1u;
    return NONE;
}
// Whether `c` is Unicode's White_Space (Rust's `char::is_whitespace`).
UKL_INLINE bool fn_space(uint32_t c) {
    return (c >= 0x09u && c <= 0x0Du) || c == 0x20u || c == 0x85u || c == 0xA0u || c == 0x1680u || (c >= 0x2000u && c <= 0x200Au) || c == 0x2028u ||
           c == 0x2029u || c == 0x202Fu || c == 0x205Fu || c == 0x3000u;
}
// `x` without its White_Space at either end (Rust's `str::trim`; `start` only: `trim_start`).
UKL_INLINE Ft ft_trim(Ft x, bool start_only) {
    uint32_t a = 0u, b = x.len;
    while (a < b) {
        uint32_t k = a;
        if (!fn_space(ft_char(x, &k))) break;
        a = k;
    }
    while (!start_only && b > a) {
        uint32_t k = b;
        if (!fn_space(ft_char_back(x, &k))) break;
        b = k;
    }
    return ft_cut(x, a, b);
}

// ---- a text result ----------------------------------------------------------------------------------------------------

#define FO_COUNT 0u
#define FO_WRITE 1u
#define FO_COMPARE 2u
// A text made: counted; written at byte `base` of `buf` (its room `cap` bytes, the count's); or compared with bytes
// `base..base + cap` of `want`. `n`: its length so far.
typedef struct Fo {
    Blk buf;
    CBlk want;
    uint32_t base, cap, mode, n;
    bool differs;
} Fo;
UKL_INLINE Fo fo_make(uint32_t mode, Blk buf, CBlk want, uint32_t base, uint32_t cap) {
    Fo o;
    o.buf = buf;
    o.want = want;
    o.base = base;
    o.cap = cap;
    o.mode = mode;
    o.n = 0u;
    o.differs = false;
    return o;
}
// Byte `c` at place `at` of the text (written, or compared where it would be).
UKL_INLINE void fo_put_at(UKL_PRIVATE Fo* o, uint32_t at, uint32_t c) {
    if (o->mode == FO_WRITE) {
        if (at < o->cap) o->buf[o->base + at] = (uint8_t)c;
    } else if (o->mode == FO_COMPARE) {
        if (at >= o->cap || (uint32_t)o->want[o->base + at] != (c & 0xFFu)) o->differs = true;
    }
}
UKL_INLINE void fo_byte(UKL_PRIVATE Fo* o, uint32_t c) {
    fo_put_at(o, o->n, c);
    o->n++;
}
UKL_INLINE void fo_text(UKL_PRIVATE Fo* o, Ft x) {
    for (uint32_t k = 0u; k < x.len; k++) fo_byte(o, ft_byte(x, k));
}
UKL_INLINE void fo_char(UKL_PRIVATE Fo* o, uint32_t c) {
    uint32_t u = 0u, n = text_utf8(c, &u);
    for (uint32_t k = 0u; k < n; k++) fo_byte(o, u >> (8u * k) & 0xFFu);
}
// Whether the text made is the one compared with: every byte, and its length.
UKL_INLINE bool fo_matches(Fo o) { return !o.differs && o.n == o.cap; }

// `v` in decimal, `width` wide at least, zeros after its sign (Rust's `{:0width$}`).
UKL_INLINE void fo_dec(UKL_PRIVATE Fo* o, int64_t v, uint32_t width) {
    uint64_t m = v < 0 ? (uint64_t)0 - (uint64_t)v : (uint64_t)v, p = 1u;
    uint32_t nd = 1u, sign = v < 0 ? 1u : 0u;
    for (uint64_t t = m; t >= 10u; t /= 10u) {
        nd++;
        p *= 10u;
    }
    if (sign != 0u) fo_byte(o, '-');
    for (uint32_t k = sign + nd; k < width; k++) fo_byte(o, '0');
    for (; p > 0u; p /= 10u) fo_byte(o, (uint32_t)('0' + m / p % 10u));
}
// A nibble's lower-case hex digit.
UKL_INLINE uint32_t fn_hex(uint32_t v) { return v < 10u ? '0' + v : 'a' + v - 10u; }

// ---- the table's signatures ----------------------------------------------------------------------------------------

// Each function's: its arguments' count (bits 0-1), each argument a text (bit 4 + its place), its result a text (8).
UKL_TABLE uint32_t FN_SIG[FN_COUNT] = FN_SIGS;
UKL_INLINE uint32_t fn_args(uint32_t f) { return FN_SIG[f] & 3u; }
UKL_INLINE bool fn_arg_text(uint32_t f, uint32_t i) { return (FN_SIG[f] >> (4u + i) & 1u) != 0u; }
UKL_INLINE bool fn_ret_text(uint32_t f) { return (FN_SIG[f] >> 8u & 1u) != 0u; }

// An argument: a number, or a text.
typedef struct Fa {
    int64_t n;
    Ft t;
} Fa;

// A call's answer: no value, a number (`*num`), or a text (its `Fo`'s).
#define FN_NONE 0u
#define FN_NUM 1u
#define FN_TEXT 2u

// ---- integers ----------------------------------------------------------------------------------------------------------

#define FN_I64_MIN ((int64_t)0x8000000000000000ull)
#define FN_I64_MAX ((int64_t)0x7FFFFFFFFFFFFFFFull)

// `a + b`, `a - b`, `a * b` where they fit (Rust's `checked_*`); `sat`: saturated where they do not.
UKL_INLINE bool fn_add(int64_t a, int64_t b, UKL_PRIVATE int64_t* r) {
    *r = (int64_t)((uint64_t)a + (uint64_t)b);
    return ((a ^ *r) & (b ^ *r)) >= 0;
}
UKL_INLINE bool fn_sub(int64_t a, int64_t b, UKL_PRIVATE int64_t* r) {
    *r = (int64_t)((uint64_t)a - (uint64_t)b);
    return ((a ^ b) & (a ^ *r)) >= 0;
}
UKL_INLINE int64_t fn_sat_add(int64_t a, int64_t b) {
    int64_t r = 0;
    if (fn_add(a, b, &r)) return r;
    return a < 0 ? FN_I64_MIN : FN_I64_MAX;
}
// `a * b`'s 128 bits: its high word, its low in `*lo`.
UKL_INLINE uint64_t fn_mul128(uint64_t a, uint64_t b, UKL_PRIVATE uint64_t* lo) {
    uint64_t a0 = a & 0xFFFFFFFFu, a1 = a >> 32, b0 = b & 0xFFFFFFFFu, b1 = b >> 32;
    uint64_t p00 = a0 * b0, p01 = a0 * b1, p10 = a1 * b0, p11 = a1 * b1;
    uint64_t mid = (p00 >> 32) + (p01 & 0xFFFFFFFFu) + (p10 & 0xFFFFFFFFu);
    *lo = (mid << 32) | (p00 & 0xFFFFFFFFu);
    return p11 + (p01 >> 32) + (p10 >> 32) + (mid >> 32);
}
UKL_INLINE bool fn_mul(int64_t a, int64_t b, UKL_PRIVATE int64_t* r) {
    uint64_t ua = a < 0 ? (uint64_t)0 - (uint64_t)a : (uint64_t)a, ub = b < 0 ? (uint64_t)0 - (uint64_t)b : (uint64_t)b, lo = 0u;
    uint64_t hi = fn_mul128(ua, ub, &lo);
    bool neg = (a < 0) != (b < 0) && lo != 0u;
    if (hi != 0u || lo > (neg ? 0x8000000000000000ull : 0x7FFFFFFFFFFFFFFFull)) return false;
    *r = neg ? (int64_t)((uint64_t)0 - lo) : (int64_t)lo;
    return true;
}

// `flat_bin(op, x, y)`: a flat lattice's `+`, `-` or `*` (sides below 2^40 for `*`), `top` (2^62) else.
UKL_INLINE int64_t fn_flat_bin(Ft op, int64_t x, int64_t y) {
    int64_t top = (int64_t)1 << 62, r = 0;
    if (x == top || y == top || op.len != 1u) return top;
    uint32_t c = ft_byte(op, 0u);
    uint64_t ax = x < 0 ? (uint64_t)0 - (uint64_t)x : (uint64_t)x, ay = y < 0 ? (uint64_t)0 - (uint64_t)y : (uint64_t)y;
    bool ok = c == '+' ? fn_add(x, y, &r) : c == '-' ? fn_sub(x, y, &r) : c == '*' && ax < (1ull << 40) && ay < (1ull << 40) ? fn_mul(x, y, &r) : false;
    return ok ? r : top;
}

// The digit `c` is in `base` (2, 10 or 16), or `base` where it is none.
UKL_INLINE uint32_t fn_digit(uint32_t c, uint32_t base) {
    uint32_t d = c - '0' < 10u ? c - '0' : (c | 0x20u) - 'a' < 6u ? (c | 0x20u) - 'a' + 10u : 99u;
    return d < base ? d : base;
}
// C's `strtoll` over bytes `k..` of `s` as C++'s `stoll` uses it (the twin's `strtoll`): false where it has no value.
UKL_INLINE bool fn_strtoll(Ft s, uint32_t k, uint32_t base, bool signed_, UKL_PRIVATE int64_t* out) {
    bool neg = signed_;
    if (!signed_) {
        while (k < s.len && (ft_byte(s, k) == ' ' || (ft_byte(s, k) >= 0x09u && ft_byte(s, k) <= 0x0Du))) k++;
        if (k < s.len && ft_byte(s, k) == '-') { neg = true; k++; }
        else if (k < s.len && ft_byte(s, k) == '+') k++;
    }
    if (base == 16u && k + 2u < s.len && ft_byte(s, k) == '0' && (ft_byte(s, k + 1u) | 0x20u) == 'x' && fn_digit(ft_byte(s, k + 2u), 16u) < 16u) k += 2u;
    uint64_t m = 0u;
    bool over = false;
    uint32_t start = k;
    for (; k < s.len && fn_digit(ft_byte(s, k), base) < base; k++) {
        uint64_t d = fn_digit(ft_byte(s, k), base);
        if (m > (0xFFFFFFFFFFFFFFFFull - d) / base) over = true;
        else m = m * base + d;
    }
    if (k == start || over || m > (neg ? 0x8000000000000000ull : 0x7FFFFFFFFFFFFFFFull)) return false;
    *out = neg ? (int64_t)((uint64_t)0 - m) : (int64_t)m;
    return true;
}
// Soufflé's `to_number`: `0x…` and `0b…` (either after a `-`), else decimal.
UKL_INLINE bool fn_to_number(Ft s, UKL_PRIVATE int64_t* out) {
    bool b0 = s.len >= 1u && ft_byte(s, 0u) == '0', m0 = s.len >= 2u && ft_byte(s, 0u) == '-' && ft_byte(s, 1u) == '0';
    if (m0 && s.len >= 3u && ft_byte(s, 2u) == 'b') return fn_strtoll(s, 3u, 2u, true, out);
    if (b0 && s.len >= 2u && ft_byte(s, 1u) == 'b') return fn_strtoll(s, 2u, 2u, false, out);
    bool hex = (b0 && s.len >= 2u && ft_byte(s, 1u) == 'x') || (m0 && s.len >= 3u && ft_byte(s, 2u) == 'x');
    return fn_strtoll(s, 0u, hex ? 16u : 10u, false, out);
}
// SQLite's `CAST(x AS INTEGER)` of text: its leading integer after White_Space, 0 where it has none (or past 64 bits).
UKL_INLINE int64_t fn_cast_int(Ft x) {
    Ft t = ft_trim(x, true);
    uint32_t k = 0u;
    bool neg = false;
    if (k < t.len && ft_byte(t, k) == '-') { neg = true; k++; }
    else if (k < t.len && ft_byte(t, k) == '+') k++;
    uint64_t m = 0u;
    uint32_t start = k;
    for (; k < t.len && ft_byte(t, k) - '0' < 10u; k++) {
        uint64_t d = ft_byte(t, k) - '0';
        if (m > (0x7FFFFFFFFFFFFFFFull - d) / 10u) return 0;
        m = m * 10u + d;
    }
    if (k == start) return 0;
    return neg ? -(int64_t)m : (int64_t)m;
}

// ---- texts' functions --------------------------------------------------------------------------------------------------

// SQLite's `s LIKE p`: `%` any run, `_` one character, ASCII letters in either case (the twin's recursion, as a walk
// that goes back to the last `%`).
UKL_INLINE uint32_t fn_lower(uint32_t c) { return c - 'A' < 26u ? c + 32u : c; }
UKL_INLINE bool fn_like(Ft p, Ft s) {
    uint32_t pi = 0u, si = 0u, star = NONE, from = 0u;
    while (si < s.len) {
        if (pi < p.len && ft_byte(p, pi) == '%') {
            star = pi++;
            from = si;
            continue;
        }
        if (pi < p.len) {
            uint32_t pk = pi, sk = si, pc = ft_char(p, &pk), sc = ft_char(s, &sk);
            if (pc == '_' || fn_lower(pc) == fn_lower(sc)) {
                pi = pk;
                si = sk;
                continue;
            }
        }
        if (star == NONE) return false;
        pi = star + 1u;
        ft_char(s, &from);
        si = from;
    }
    while (pi < p.len && ft_byte(p, pi) == '%') pi++;
    return pi == p.len;
}

// `@pkg_up(q, k)`: `q` without its last `k` dotted parts; "" past the root.
UKL_INLINE Ft fn_pkg_up(Ft q, int64_t k) {
    if (q.len == 0u) return q;
    uint64_t parts = 1u, drop = k > 0 ? (uint64_t)k : 0u;
    for (uint32_t i = 0u; i < q.len; i++) parts += ft_byte(q, i) == '.' ? 1u : 0u;
    if (drop >= parts) return ft_cut(q, 0u, 0u);
    uint64_t keep = parts - drop, seen = 0u;
    for (uint32_t i = 0u; i < q.len; i++)
        if (ft_byte(q, i) == '.' && ++seen == keep) return ft_cut(q, 0u, i);
    return q;
}

// `@join(dir, rel)`'s kept parts, from the last (the twin's `join`): `rel`'s with `.` and `..` resolved, then `dir`'s as
// they stand (none where `rel` is absolute). Counted (`*len`, `*count`), or written back to front from `end`.
UKL_INLINE void fn_join_walk(Ft dir, Ft rel, UKL_PRIVATE Fo* o, uint32_t end, bool write, UKL_PRIVATE uint32_t* len, UKL_PRIVATE uint32_t* count) {
    uint32_t skip = 0u, i = 0u;
    bool absolute = rel.len > 0u && ft_byte(rel, 0u) == '/';
    for (uint32_t side = 0u; side < 2u; side++) {
        if (side == 1u && absolute) break;
        Ft x = side == 0u ? rel : dir;
        bool resolved = side == 0u, more = true;
        uint32_t pos = x.len;
        while (more) {
            uint32_t a = pos;
            while (a > 0u && ft_byte(x, a - 1u) != '/') a--;
            uint32_t b = pos, l = b - a;
            more = a > 0u;
            pos = a > 0u ? a - 1u : 0u;
            bool dot = l == 1u && ft_byte(x, a) == '.', dots = l == 2u && ft_byte(x, a) == '.' && ft_byte(x, a + 1u) == '.';
            if (l == 0u || (resolved && dot)) continue;
            if (resolved && dots) {
                skip++;
                continue;
            }
            if (skip > 0u) {
                skip--;
                continue;
            }
            if (write) {
                if (i > 0u) fo_put_at(o, --end, '/');
                end -= l;
                for (uint32_t k = 0u; k < l; k++) fo_put_at(o, end + k, ft_byte(x, a + k));
            }
            *len += l;
            *count += 1u;
            i++;
        }
    }
}
UKL_INLINE void fn_join(Ft dir, Ft rel, UKL_PRIVATE Fo* o) {
    uint32_t len = 0u, count = 0u, len2 = 0u, count2 = 0u;
    fn_join_walk(dir, rel, o, 0u, false, &len, &count);
    uint32_t total = len + (count > 0u ? count : 1u) - 1u, start = o->n;
    fn_join_walk(dir, rel, o, start + total, true, &len2, &count2);
    o->n = start + total;
}

// `@glob_sub(pat, to, s)`: `s` matched against `pat` (one `*`, or none), what the `*` matched put in `to`'s first `*`;
// "" where it does not match.
UKL_INLINE void fn_glob_sub(Ft pat, Ft to, Ft s, UKL_PRIVATE Fo* o) {
    uint32_t star = ft_first(pat, '*');
    if (star == NONE) {
        if (s.len == pat.len && ft_has_at(s, 0u, pat)) fo_text(o, to);
        return;
    }
    Ft before = ft_cut(pat, 0u, star), after = ft_cut(pat, star + 1u, pat.len);
    if (s.len < before.len + after.len || !ft_has_at(s, 0u, before) || !ft_has_at(s, s.len - after.len, after)) return;
    Ft mid = ft_cut(s, before.len, s.len - after.len);
    uint32_t ts = ft_first(to, '*');
    if (ts == NONE) {
        fo_text(o, to);
        return;
    }
    fo_text(o, ft_cut(to, 0u, ts));
    fo_text(o, mid);
    fo_text(o, ft_cut(to, ts + 1u, to.len));
}

// Characters `a..b` of `s` (`b` past its last: its end).
UKL_INLINE Ft fn_chars_range(Ft s, uint32_t a, uint32_t b) { return ft_cut(s, ft_char_at(s, a), ft_char_at(s, b)); }

// `@slice(s, start, end)`: characters `start .. end`, a negative place counted from the end.
UKL_INLINE Ft fn_slice(Ft s, int64_t start, int64_t end) {
    int64_t n = (int64_t)ft_chars(s);
    int64_t a = start < 0 ? n + start : start, b = end < 0 ? n + end : end;
    a = a < 0 ? 0 : a > n ? n : a;
    b = b < 0 ? 0 : b > n ? n : b;
    if (a >= b) return ft_cut(s, 0u, 0u);
    return fn_chars_range(s, (uint32_t)a, (uint32_t)b);
}

// SQLite's `substrFunc` range of `len` items (the twin's `substr_range`): `y` from 1 or from the end, `z` (`has_z`)
// its length, a negative `z` the items before `y`.
UKL_INLINE void fn_substr_range(uint32_t len_, int64_t y, bool has_z, int64_t z, UKL_PRIVATE uint32_t* from, UKL_PRIVATE uint32_t* to) {
    int64_t len = (int64_t)len_, p1 = y, p2 = has_z ? z : FN_I64_MAX / 2;
    bool negative = p2 < 0;
    if (negative) p2 = p2 == FN_I64_MIN ? FN_I64_MAX : -p2;
    if (p1 < 0) {
        p1 += len;
        if (p1 < 0) {
            p2 = fn_sat_add(p2, p1);
            if (p2 < 0) p2 = 0;
            p1 = 0;
        }
    } else if (p1 > 0) {
        p1 -= 1;
    } else if (p2 > 0) {
        p2 -= 1;
    }
    if (negative) {
        p1 -= p2;
        if (p1 < 0) {
            p2 += p1;
            p1 = 0;
        }
    }
    int64_t e = fn_sat_add(p1, p2);
    int64_t s = p1 < 0 ? 0 : p1 > len ? len : p1;
    e = e < 0 ? 0 : e > len ? len : e;
    *from = (uint32_t)s;
    *to = (uint32_t)(e > s ? e : s);
}

// SQLite's `substr` over bytes `a..b` of `s`, read back as text: each byte cut from its character's start a U+FFFD,
// and a character cut at the end one (Rust's `utf8_chunks`).
UKL_INLINE void fn_bytes_text(Ft s, uint32_t a, uint32_t b, UKL_PRIVATE Fo* o) {
    uint32_t k = a;
    while (k < b) {
        uint32_t c = ft_byte(s, k), l = c < 0x80u ? 1u : c < 0xC0u ? 0u : c < 0xE0u ? 2u : c < 0xF0u ? 3u : 4u;
        if (l == 0u) {
            fo_char(o, 0xFFFDu);
            k++;
        } else if (k + l > b) {
            fo_char(o, 0xFFFDu);
            break;
        } else {
            for (uint32_t j = 0u; j < l; j++) fo_byte(o, ft_byte(s, k + j));
            k += l;
        }
    }
}

// `s` without the characters of `set` (`space`: a space alone) at its start (`start`) and its end (`end`).
UKL_INLINE Ft fn_trim_set(Ft s, bool space, Ft set, bool start, bool end) {
    uint32_t a = 0u, b = s.len;
    while (start && a < b) {
        uint32_t k = a, c = ft_char(s, &k);
        if (space ? c != ' ' : !ft_holds(set, c)) break;
        a = k;
    }
    while (end && b > a) {
        uint32_t k = b, c = ft_char_back(s, &k);
        if (space ? c != ' ' : !ft_holds(set, c)) break;
        b = k;
    }
    return ft_cut(s, a, b);
}

// `s` as a JSON string literal, quotes included: `"`, `\` and controls escaped, non-ASCII kept.
UKL_INLINE void fn_json_str(Ft s, UKL_PRIVATE Fo* o) {
    fo_byte(o, '"');
    for (uint32_t k = 0u; k < s.len;) {
        uint32_t c = ft_char(s, &k);
        uint32_t e = c == '"' ? '"' : c == '\\' ? '\\' : c == '\n' ? 'n' : c == '\r' ? 'r' : c == '\t' ? 't' : c == 8u ? 'b' : c == 12u ? 'f' : 0u;
        if (e != 0u) {
            fo_byte(o, '\\');
            fo_byte(o, e);
        } else if (c < 0x20u) {
            fo_byte(o, '\\');
            fo_byte(o, 'u');
            for (uint32_t d = 0u; d < 4u; d++) fo_byte(o, fn_hex(c >> (12u - 4u * d) & 15u));
        } else {
            fo_char(o, c);
        }
    }
    fo_byte(o, '"');
}

// A POSIX shell word's value (the twin's `shell_unquote`, a byte at a time: its delimiters are ASCII, and a character's
// other bytes are carried as they stand).
UKL_INLINE void fn_shell_unquote(Ft w, UKL_PRIVATE Fo* o) {
    uint32_t k = 0u;
    while (k < w.len) {
        uint32_t c = ft_byte(w, k++);
        if (c == '\'') {
            while (k < w.len) {
                uint32_t d = ft_byte(w, k++);
                if (d == '\'') break;
                fo_byte(o, d);
            }
        } else if (c == '"') {
            while (k < w.len) {
                uint32_t d = ft_byte(w, k++);
                if (d == '"') break;
                if (d != '\\') {
                    fo_byte(o, d);
                    continue;
                }
                if (k == w.len) {
                    fo_byte(o, '\\');
                    continue;
                }
                uint32_t e = ft_byte(w, k++);
                if (e == '$' || e == '`' || e == '"' || e == '\\') fo_byte(o, e);
                else if (e != '\n') {
                    fo_byte(o, '\\');
                    fo_byte(o, e);
                }
            }
        } else if (c == '\\') {
            if (k == w.len) fo_byte(o, '\\');
            else {
                uint32_t e = ft_byte(w, k++);
                if (e != '\n') fo_byte(o, e);
            }
        } else {
            fo_byte(o, c);
        }
    }
}

// `s` with each `from` (not empty) replaced by `to`, left to right, none overlapping.
UKL_INLINE void fn_replace(Ft s, Ft from, Ft to, UKL_PRIVATE Fo* o) {
    if (from.len == 0u) {
        fo_text(o, s);
        return;
    }
    uint32_t last = 0u, at;
    while ((at = ft_find(s, from, last)) != NONE) {
        fo_text(o, ft_cut(s, last, at));
        fo_text(o, to);
        last = at + from.len;
    }
    fo_text(o, ft_cut(s, last, s.len));
}

// ---- SHA-256 -----------------------------------------------------------------------------------------------------------

UKL_TABLE uint32_t FN_SHA_K[64] = {
    0x428a2f98u, 0x71374491u, 0xb5c0fbcfu, 0xe9b5dba5u, 0x3956c25bu, 0x59f111f1u, 0x923f82a4u, 0xab1c5ed5u, 0xd807aa98u, 0x12835b01u, 0x243185beu,
    0x550c7dc3u, 0x72be5d74u, 0x80deb1feu, 0x9bdc06a7u, 0xc19bf174u, 0xe49b69c1u, 0xefbe4786u, 0x0fc19dc6u, 0x240ca1ccu, 0x2de92c6fu, 0x4a7484aau,
    0x5cb0a9dcu, 0x76f988dau, 0x983e5152u, 0xa831c66du, 0xb00327c8u, 0xbf597fc7u, 0xc6e00bf3u, 0xd5a79147u, 0x06ca6351u, 0x14292967u, 0x27b70a85u,
    0x2e1b2138u, 0x4d2c6dfcu, 0x53380d13u, 0x650a7354u, 0x766a0abbu, 0x81c2c92eu, 0x92722c85u, 0xa2bfe8a1u, 0xa81a664bu, 0xc24b8b70u, 0xc76c51a3u,
    0xd192e819u, 0xd6990624u, 0xf40e3585u, 0x106aa070u, 0x19a4c116u, 0x1e376c08u, 0x2748774cu, 0x34b0bcb5u, 0x391c0cb3u, 0x4ed8aa4au, 0x5b9cca4fu,
    0x682e6ff3u, 0x748f82eeu, 0x78a5636fu, 0x84c87814u, 0x8cc70208u, 0x90befffau, 0xa4506cebu, 0xbef9a3f7u, 0xc67178f2u,
};
UKL_INLINE uint32_t fn_ror(uint32_t x, uint32_t n) { return x >> n | x << (32u - n); }
// Byte `at` of `m`'s padded message (FIPS 180-4: `0x80`, zeros, then its length in bits), `blocks` blocks of 64.
UKL_INLINE uint32_t fn_sha_byte(Ft m, uint32_t at, uint32_t blocks) {
    if (at < m.len) return ft_byte(m, at);
    if (at == m.len) return 0x80u;
    if (at >= blocks * 64u - 8u) return (uint32_t)(((uint64_t)m.len * 8u) >> (8u * (blocks * 64u - 1u - at)) & 0xFFu);
    return 0u;
}
// `m`'s SHA-256, in lower-case hex.
UKL_RARE void fn_sha256(Ft m, UKL_PRIVATE Fo* o) {
    uint32_t h[8] = {0x6a09e667u, 0xbb67ae85u, 0x3c6ef372u, 0xa54ff53au, 0x510e527fu, 0x9b05688cu, 0x1f83d9abu, 0x5be0cd19u};
    uint32_t w[64];
    uint32_t blocks = (m.len + 9u + 63u) / 64u;
    for (uint32_t b = 0u; b < blocks; b++) {
        for (uint32_t i = 0u; i < 64u; i++) {
            if (i < 16u) {
                uint32_t at = b * 64u + 4u * i;
                w[i] = fn_sha_byte(m, at, blocks) << 24 | fn_sha_byte(m, at + 1u, blocks) << 16 | fn_sha_byte(m, at + 2u, blocks) << 8 | fn_sha_byte(m, at + 3u, blocks);
            } else {
                uint32_t s0 = fn_ror(w[i - 15u], 7u) ^ fn_ror(w[i - 15u], 18u) ^ (w[i - 15u] >> 3);
                uint32_t s1 = fn_ror(w[i - 2u], 17u) ^ fn_ror(w[i - 2u], 19u) ^ (w[i - 2u] >> 10);
                w[i] = w[i - 16u] + s0 + w[i - 7u] + s1;
            }
        }
        uint32_t a = h[0], bb = h[1], c = h[2], d = h[3], e = h[4], f = h[5], g = h[6], hh = h[7];
        for (uint32_t i = 0u; i < 64u; i++) {
            uint32_t s1 = fn_ror(e, 6u) ^ fn_ror(e, 11u) ^ fn_ror(e, 25u);
            uint32_t ch = (e & f) ^ (~e & g);
            uint32_t t1 = hh + s1 + ch + FN_SHA_K[i] + w[i];
            uint32_t s0 = fn_ror(a, 2u) ^ fn_ror(a, 13u) ^ fn_ror(a, 22u);
            uint32_t maj = (a & bb) ^ (a & c) ^ (bb & c);
            uint32_t t2 = s0 + maj;
            hh = g;
            g = f;
            f = e;
            e = d + t1;
            d = c;
            c = bb;
            bb = a;
            a = t1 + t2;
        }
        h[0] += a;
        h[1] += bb;
        h[2] += c;
        h[3] += d;
        h[4] += e;
        h[5] += f;
        h[6] += g;
        h[7] += hh;
    }
    for (uint32_t i = 0u; i < 8u; i++)
        for (uint32_t k = 0u; k < 8u; k++) fo_byte(o, fn_hex(h[i] >> (28u - 4u * k) & 15u));
}

// ---- floats ------------------------------------------------------------------------------------------------------------

#define FL_SIGN 0x8000000000000000ull
#define FL_FRAC 0x000FFFFFFFFFFFFFull
#define FL_INF 0x7FF0000000000000ull

// A float key's bits (the twin's `float_of`), and a float's key (`float_key`: -0.0 is 0.0's).
UKL_INLINE uint64_t fl_of(int64_t key) { return (uint64_t)(key < 0 ? key ^ FN_I64_MAX : key); }
UKL_INLINE int64_t fl_key(uint64_t bits) {
    if (bits == FL_SIGN) bits = 0u;
    int64_t b = (int64_t)bits;
    return b < 0 ? b ^ FN_I64_MAX : b;
}
UKL_INLINE bool fl_nan(uint64_t b) { return (b & ~FL_SIGN) > FL_INF; }

// A float taken apart: its class (`FL_ZERO`, `FL_FINITE`, `FL_INFINITE`, `FL_NAN`), its sign, and a finite one's value
// `m × 2^e`.
#define FL_ZERO 0u
#define FL_FINITE 1u
#define FL_INFINITE 2u
#define FL_NAN 3u
typedef struct Fl {
    uint32_t cls;
    bool neg;
    int32_t e;
    uint64_t m;
} Fl;
UKL_INLINE Fl fl_parts(uint64_t b) {
    Fl x;
    x.neg = (b & FL_SIGN) != 0u;
    uint32_t ex = (uint32_t)(b >> 52 & 0x7FFu);
    uint64_t fr = b & FL_FRAC;
    x.m = ex == 0u ? fr : fr | (FL_FRAC + 1u);
    x.e = ex == 0u ? -1074 : (int32_t)ex - 1075;
    x.cls = ex == 0x7FFu ? (fr != 0u ? FL_NAN : FL_INFINITE) : (ex == 0u && fr == 0u) ? FL_ZERO : FL_FINITE;
    return x;
}

// The float nearest `sig × 2^e` (`sig` not 0, its lowest bit a sticky bit below the rounding place), its sign `neg`:
// rounded to nearest, ties to even, to a subnormal or to infinity where it must.
UKL_INLINE uint64_t fl_round(bool neg, uint64_t sig, int32_t e) {
    uint32_t z = ukl_clz64(sig);
    sig <<= z;
    e -= (int32_t)z;
    int32_t e2 = e + 63 - 52;
    if (e2 < -1074) e2 = -1074;
    uint32_t sh = (uint32_t)(e2 - e);
    uint64_t m;
    if (sh >= 64u) {
        m = sh == 64u && sig > 0x8000000000000000ull ? 1u : 0u;
    } else {
        m = sig >> sh;
        uint64_t rem = sig & ((1ull << sh) - 1u), halfway = 1ull << (sh - 1u);
        if (rem > halfway || (rem == halfway && (m & 1u) != 0u)) m++;
    }
    if (m == (1ull << 53)) {
        m = 1ull << 52;
        e2++;
    }
    uint64_t bits;
    if (m >= (1ull << 52)) {
        int32_t biased = e2 + 1075;
        bits = biased >= 2047 ? FL_INF : (uint64_t)biased << 52 | (m & FL_FRAC);
    } else {
        bits = m;
    }
    return neg ? bits | FL_SIGN : bits;
}

// `m`'s highest bit moved to bit `top`, `*e` the less.
UKL_INLINE uint64_t fl_norm(uint64_t m, uint32_t top, UKL_PRIVATE int32_t* e) {
    uint32_t z = ukl_clz64(m) - (63u - top);
    *e -= (int32_t)z;
    return m << z;
}

// `a + b`, `a × b`, `a / b` (IEEE binary64): false where the answer is NaN.
UKL_INLINE bool fl_add(uint64_t ab, uint64_t bb, UKL_PRIVATE uint64_t* out) {
    Fl a = fl_parts(ab), b = fl_parts(bb);
    if (a.cls == FL_NAN || b.cls == FL_NAN) return false;
    if (a.cls == FL_INFINITE) {
        if (b.cls == FL_INFINITE && a.neg != b.neg) return false;
        *out = ab;
        return true;
    }
    if (b.cls == FL_INFINITE) { *out = bb; return true; }
    if (a.cls == FL_ZERO && b.cls == FL_ZERO) { *out = a.neg && b.neg ? FL_SIGN : 0u; return true; }
    if (a.cls == FL_ZERO) { *out = bb; return true; }
    if (b.cls == FL_ZERO) { *out = ab; return true; }
    a.m = fl_norm(a.m, 61u, &a.e);
    b.m = fl_norm(b.m, 61u, &b.e);
    if (a.e < b.e || (a.e == b.e && a.m < b.m)) {
        Fl t = a;
        a = b;
        b = t;
    }
    uint32_t d = (uint32_t)(a.e - b.e);
    uint64_t mb = d >= 63u ? 1u : (b.m >> d) | ((b.m & ((1ull << d) - 1u)) != 0u ? 1u : 0u);
    if (a.neg == b.neg) { *out = fl_round(a.neg, a.m + mb, a.e); return true; }
    uint64_t s = a.m - mb;
    *out = s == 0u ? 0u : fl_round(a.neg, s, a.e);
    return true;
}
UKL_INLINE bool fl_mul(uint64_t ab, uint64_t bb, UKL_PRIVATE uint64_t* out) {
    Fl a = fl_parts(ab), b = fl_parts(bb);
    bool neg = a.neg != b.neg;
    if (a.cls == FL_NAN || b.cls == FL_NAN) return false;
    if (a.cls == FL_INFINITE || b.cls == FL_INFINITE) {
        if (a.cls == FL_ZERO || b.cls == FL_ZERO) return false;
        *out = neg ? FL_INF | FL_SIGN : FL_INF;
        return true;
    }
    if (a.cls == FL_ZERO || b.cls == FL_ZERO) { *out = neg ? FL_SIGN : 0u; return true; }
    uint64_t lo = 0u, hi = fn_mul128(a.m, b.m, &lo), sig = lo;
    int32_t e = a.e + b.e;
    if (hi != 0u) {
        uint32_t z = ukl_clz64(hi);
        sig = hi << z | lo >> (64u - z) | ((lo << z) != 0u ? 1u : 0u);
        e += (int32_t)(64u - z);
    }
    *out = fl_round(neg, sig, e);
    return true;
}
UKL_INLINE bool fl_div(uint64_t ab, uint64_t bb, UKL_PRIVATE uint64_t* out) {
    Fl a = fl_parts(ab), b = fl_parts(bb);
    bool neg = a.neg != b.neg;
    if (a.cls == FL_NAN || b.cls == FL_NAN) return false;
    if (a.cls == FL_INFINITE) {
        if (b.cls == FL_INFINITE) return false;
        *out = neg ? FL_INF | FL_SIGN : FL_INF;
        return true;
    }
    if (b.cls == FL_INFINITE) { *out = neg ? FL_SIGN : 0u; return true; }
    if (b.cls == FL_ZERO) {
        if (a.cls == FL_ZERO) return false;
        *out = neg ? FL_INF | FL_SIGN : FL_INF;
        return true;
    }
    if (a.cls == FL_ZERO) { *out = neg ? FL_SIGN : 0u; return true; }
    uint64_t r = fl_norm(a.m, 52u, &a.e), mb = fl_norm(b.m, 52u, &b.e), q = 0u;
    for (uint32_t i = 0u; i < 62u; i++) {
        q <<= 1;
        if (r >= mb) {
            r -= mb;
            q |= 1u;
        }
        r <<= 1;
    }
    *out = fl_round(neg, q | (r != 0u ? 1u : 0u), a.e - b.e - 61);
    return true;
}

// ---- big integers (a float's text, read and made) ----------------------------------------------------------------------

// A natural number of `n` words, the lowest first, its highest not 0. Room for 4,096 bits: a text's 801 digits over
// 10^1131 at the most (`fl_parse`), and `format_shortest`'s values (Rust's `Big32x40`'s 1,280 bits).
#define BIG_WORDS 128u
typedef struct Big {
    uint32_t d[BIG_WORDS];
    uint32_t n;
} Big;
UKL_INLINE void big_set(UKL_PRIVATE Big* a, uint64_t v) {
    a->d[0] = (uint32_t)v;
    a->d[1] = (uint32_t)(v >> 32);
    a->n = v == 0u ? 0u : (v >> 32) != 0u ? 2u : 1u;
}
UKL_INLINE void big_trim(UKL_PRIVATE Big* a) {
    while (a->n > 0u && a->d[a->n - 1u] == 0u) a->n--;
}
UKL_INLINE uint32_t big_bits(UKL_PRIVATE const Big* a) { return a->n == 0u ? 0u : 32u * a->n - ukl_clz32(a->d[a->n - 1u]); }
// `a × m + c`.
UKL_INLINE void big_mul_add(UKL_PRIVATE Big* a, uint32_t m, uint32_t c) {
    uint64_t carry = c;
    for (uint32_t i = 0u; i < a->n; i++) {
        carry += (uint64_t)a->d[i] * m;
        a->d[i] = (uint32_t)carry;
        carry >>= 32;
    }
    if (carry != 0u) a->d[a->n++] = (uint32_t)carry;
}
// `a × 2^bits`.
UKL_INLINE void big_shl(UKL_PRIVATE Big* a, uint32_t bits) {
    uint32_t n = a->n, w = bits >> 5, b = bits & 31u;
    if (n == 0u) return;
    if (b == 0u) {
        for (uint32_t i = n; i > 0u; i--) a->d[i - 1u + w] = a->d[i - 1u];
    } else {
        a->d[n + w] = a->d[n - 1u] >> (32u - b);
        for (uint32_t i = n - 1u; i > 0u; i--) a->d[i + w] = a->d[i] << b | a->d[i - 1u] >> (32u - b);
        a->d[w] = a->d[0] << b;
    }
    for (uint32_t i = 0u; i < w; i++) a->d[i] = 0u;
    a->n = n + w + (b != 0u ? 1u : 0u);
    big_trim(a);
}
// `a / 2`, rounded down.
UKL_INLINE void big_shr1(UKL_PRIVATE Big* a) {
    for (uint32_t i = 0u; i < a->n; i++) a->d[i] = a->d[i] >> 1 | (i + 1u < a->n ? a->d[i + 1u] << 31 : 0u);
    big_trim(a);
}
// `a × 10^k`: by 5^k, then 2^k.
UKL_INLINE void big_mul_pow10(UKL_PRIVATE Big* a, uint32_t k) {
    uint32_t r = k;
    for (; r >= 13u; r -= 13u) big_mul_add(a, 1220703125u, 0u);
    uint32_t p = 1u;
    for (uint32_t i = 0u; i < r; i++) p *= 5u;
    big_mul_add(a, p, 0u);
    big_shl(a, k);
}
// `a = b`, word by word.
UKL_INLINE void big_copy(UKL_PRIVATE Big* a, UKL_PRIVATE const Big* b) {
    for (uint32_t i = 0u; i < b->n; i++) a->d[i] = b->d[i];
    a->n = b->n;
}
// -1, 0 or 1 as `a` is less than, equal to or more than `b`.
UKL_INLINE int32_t big_cmp(UKL_PRIVATE const Big* a, UKL_PRIVATE const Big* b) {
    if (a->n != b->n) return a->n < b->n ? -1 : 1;
    for (uint32_t i = a->n; i > 0u; i--)
        if (a->d[i - 1u] != b->d[i - 1u]) return a->d[i - 1u] < b->d[i - 1u] ? -1 : 1;
    return 0;
}
// `a + b`, and `a - b` (`a` not less).
UKL_INLINE void big_add(UKL_PRIVATE Big* a, UKL_PRIVATE const Big* b) {
    uint64_t carry = 0u;
    uint32_t n = a->n > b->n ? a->n : b->n;
    for (uint32_t i = 0u; i < n; i++) {
        carry += (uint64_t)(i < a->n ? a->d[i] : 0u) + (uint64_t)(i < b->n ? b->d[i] : 0u);
        a->d[i] = (uint32_t)carry;
        carry >>= 32;
    }
    a->n = n;
    if (carry != 0u) a->d[a->n++] = (uint32_t)carry;
}
UKL_INLINE void big_sub(UKL_PRIVATE Big* a, UKL_PRIVATE const Big* b) {
    int64_t borrow = 0;
    for (uint32_t i = 0u; i < a->n; i++) {
        int64_t v = (int64_t)a->d[i] - (int64_t)(i < b->n ? b->d[i] : 0u) - borrow;
        borrow = v < 0 ? 1 : 0;
        a->d[i] = (uint32_t)(v + (borrow << 32));
    }
    big_trim(a);
}

// ---- a float's text (Rust's `Display` of an `f64`) ---------------------------------------------------------------------

// `format_shortest` (Rust's `flt2dec::strategy::dragon`) of the finite, non-zero float `b` (its sign aside): the
// shortest digits `buf[0..*len]` that read back as it, the value `0.d₁d₂… × 10^k` (`*k`).
UKL_RARE void fl_shortest(uint64_t b, UKL_PRIVATE uint32_t* buf, UKL_PRIVATE uint32_t* len, UKL_PRIVATE int32_t* kk) {
    // `decode`: its mantissa and exponent (`integer_decode`'s), its neighbours' distances, whether they round to it.
    uint32_t ex = (uint32_t)(b >> 52 & 0x7FFu);
    uint64_t fr = b & FL_FRAC, im = ex == 0u ? fr << 1 : fr | (FL_FRAC + 1u);
    int32_t ie = (int32_t)ex - 1075;
    bool inclusive = (im & 1u) == 0u;
    uint64_t dm, dminus = 1u, dplus = 1u;
    int32_t de;
    if (ex == 0u) {
        dm = im;
        de = ie;
    } else if (im == FL_FRAC + 1u) {
        dm = im << 2;
        dplus = 2u;
        de = ie - 2;
    } else {
        dm = im << 1;
        de = ie - 1;
    }
    Big mant, minus, plus, scale, t;
    big_set(&mant, dm);
    big_set(&minus, dminus);
    big_set(&plus, dplus);
    big_set(&scale, 1u);
    if (de < 0) big_shl(&scale, (uint32_t)-de);
    else {
        big_shl(&mant, (uint32_t)de);
        big_shl(&minus, (uint32_t)de);
        big_shl(&plus, (uint32_t)de);
    }
    // `estimate_scaling_factor`: ⌊(nbits + exp) × log₁₀ 2⌋ (2^32 × log₁₀ 2 = 1292913986.…).
    int64_t nbits = 64 - (int64_t)ukl_clz64(dm + dplus - 1u), v = (nbits + de) * 1292913986;
    int32_t k = (int32_t)(v >= 0 ? v >> 32 : -((-v + 0xFFFFFFFFll) >> 32));
    if (k >= 0) big_mul_pow10(&scale, (uint32_t)k);
    else {
        big_mul_pow10(&mant, (uint32_t)-k);
        big_mul_pow10(&minus, (uint32_t)-k);
        big_mul_pow10(&plus, (uint32_t)-k);
    }
    // The estimate's fixup: `scale < mant + plus` (inclusive: `<=`) means it was one too low.
    t = mant;
    big_add(&t, &plus);
    int32_t c = big_cmp(&scale, &t);
    if (inclusive ? c <= 0 : c < 0) k++;
    else {
        big_mul_add(&mant, 10u, 0u);
        big_mul_add(&minus, 10u, 0u);
        big_mul_add(&plus, 10u, 0u);
    }
    uint32_t i = 0u;
    bool down = false, up = false;
    for (;;) {
        uint32_t d = 0u;
        while (big_cmp(&mant, &scale) >= 0) {
            big_sub(&mant, &scale);
            d++;
        }
        buf[i++] = '0' + d;
        int32_t cd = big_cmp(&mant, &minus);
        down = inclusive ? cd <= 0 : cd < 0;
        t = mant;
        big_add(&t, &plus);
        int32_t cu = big_cmp(&scale, &t);
        up = inclusive ? cu <= 0 : cu < 0;
        if (down || up) break;
        big_mul_add(&mant, 10u, 0u);
        big_mul_add(&minus, 10u, 0u);
        big_mul_add(&plus, 10u, 0u);
    }
    // Stopped between two digits: rounded up where it is nearer the higher (a tie: up).
    t = mant;
    big_shl(&t, 1u);
    if (up && (!down || big_cmp(&t, &scale) >= 0)) {
        // `round_up`: the last digit not a 9 up one, the 9s after it zeros; all 9s: a 1, zeros, and one more digit.
        uint32_t j = i;
        while (j > 0u && buf[j - 1u] == '9') j--;
        if (j > 0u) {
            buf[j - 1u]++;
            for (uint32_t z = j; z < i; z++) buf[z] = '0';
        } else {
            buf[0] = '1';
            for (uint32_t z = 1u; z < i; z++) buf[z] = '0';
            buf[i++] = '0';
            k++;
        }
    }
    *len = i;
    *kk = k;
}

// Rust's `Display` of the float of bits `b`: `NaN`, `inf`, its sign, then its shortest digits as a decimal without an
// exponent (`digits_to_dec_str` with no fraction digits asked).
UKL_RARE void fl_display(uint64_t b, UKL_PRIVATE Fo* o) {
    if (fl_nan(b)) {
        fo_byte(o, 'N');
        fo_byte(o, 'a');
        fo_byte(o, 'N');
        return;
    }
    if ((b & FL_SIGN) != 0u) fo_byte(o, '-');
    b &= ~FL_SIGN;
    if (b == FL_INF) {
        fo_byte(o, 'i');
        fo_byte(o, 'n');
        fo_byte(o, 'f');
        return;
    }
    if (b == 0u) {
        fo_byte(o, '0');
        return;
    }
    uint32_t buf[20], len = 0u;
    int32_t k = 0;
    fl_shortest(b, buf, &len, &k);
    if (k <= 0) {
        fo_byte(o, '0');
        fo_byte(o, '.');
        for (int32_t z = 0; z < -k; z++) fo_byte(o, '0');
        for (uint32_t i = 0u; i < len; i++) fo_byte(o, buf[i]);
    } else if ((uint32_t)k < len) {
        for (uint32_t i = 0u; i < (uint32_t)k; i++) fo_byte(o, buf[i]);
        fo_byte(o, '.');
        for (uint32_t i = (uint32_t)k; i < len; i++) fo_byte(o, buf[i]);
    } else {
        for (uint32_t i = 0u; i < len; i++) fo_byte(o, buf[i]);
        for (uint32_t z = len; z < (uint32_t)k; z++) fo_byte(o, '0');
    }
}

// ---- a text's float (Rust's `str::parse::<f64>`) -----------------------------------------------------------------------

// The digits kept exactly; past them a sticky digit (a midpoint between two floats has 767 significant digits at most,
// so the rounding is the exact value's).
#define FL_DIGITS 800u
// Whether bytes `a..a + 3` (or 8) of `x` spell `inf`, `infinity` or `nan`, in either case.
UKL_INLINE bool fl_word(Ft x, uint32_t a, uint32_t l, uint32_t w0, uint32_t w1, uint32_t w2) {
    if (x.len - a != l) return false;
    uint32_t c[8] = {w0, w1, w2, 'i', 'n', 'i', 't', 'y'};
    for (uint32_t i = 0u; i < l; i++)
        if ((ft_byte(x, a + i) | 0x20u) != c[i]) return false;
    return true;
}
// The float `x` spells (Rust's grammar: a sign, then `inf`, `infinity`, `nan`, or digits with a `.` and an exponent):
// false where it spells none, or NaN.
UKL_RARE bool fl_parse(Ft x, UKL_PRIVATE uint64_t* out) {
    uint32_t k = 0u;
    bool neg = false;
    if (k < x.len && (ft_byte(x, k) == '+' || ft_byte(x, k) == '-')) neg = ft_byte(x, k++) == '-';
    uint64_t sign = neg ? FL_SIGN : 0u;
    if (fl_word(x, k, 3u, 'i', 'n', 'f') || fl_word(x, k, 8u, 'i', 'n', 'f')) {
        *out = FL_INF | sign;
        return true;
    }
    if (fl_word(x, k, 3u, 'n', 'a', 'n')) return false;
    // The digits: `D × 10^e10`, `nd` of them kept, the rest a sticky digit.
    Big n, den, t;
    big_set(&n, 0u);
    uint32_t nd = 0u, chunk = 0u, cn = 0u, digits = 0u;
    int64_t e10 = 0;
    bool sticky = false, frac = false;
    for (; k < x.len; k++) {
        uint32_t c = ft_byte(x, k);
        if (c == '.' && !frac) {
            frac = true;
            continue;
        }
        if (c - '0' >= 10u) break;
        uint32_t d = c - '0';
        digits++;
        if (nd == 0u && d == 0u) {
            if (frac) e10--;
            continue;
        }
        if (nd < FL_DIGITS) {
            chunk = chunk * 10u + d;
            if (++cn == 9u) {
                big_mul_add(&n, 1000000000u, chunk);
                chunk = 0u;
                cn = 0u;
            }
            nd++;
            if (frac) e10--;
        } else {
            if (!frac) e10++;
            sticky = sticky || d != 0u;
        }
    }
    if (digits == 0u) return false;
    if (k < x.len && (ft_byte(x, k) | 0x20u) == 'e') {
        k++;
        bool eneg = false;
        if (k < x.len && (ft_byte(x, k) == '+' || ft_byte(x, k) == '-')) eneg = ft_byte(x, k++) == '-';
        uint32_t start = k;
        int64_t ev = 0;
        for (; k < x.len && ft_byte(x, k) - '0' < 10u; k++)
            if (ev < 100000000) ev = ev * 10 + (int64_t)(ft_byte(x, k) - '0');
        if (k == start) return false;
        e10 += eneg ? -ev : ev;
    }
    if (k != x.len) return false;
    if (cn > 0u) {
        uint32_t p = 1u;
        for (uint32_t i = 0u; i < cn; i++) p *= 10u;
        big_mul_add(&n, p, chunk);
    }
    if (nd == 0u) {
        *out = sign;
        return true;
    }
    if (sticky) {
        big_mul_add(&n, 10u, 1u);
        nd++;
        e10--;
    }
    if ((int64_t)nd + e10 > 310) {
        *out = FL_INF | sign;
        return true;
    }
    if ((int64_t)nd + e10 < -330) {
        *out = sign;
        return true;
    }
    // `q = ⌊n × 2^s / den⌋` in [2^54, 2^56), by long division; its remainder a sticky bit.
    big_set(&den, 1u);
    if (e10 >= 0) big_mul_pow10(&n, (uint32_t)e10);
    else big_mul_pow10(&den, (uint32_t)-e10);
    int32_t s = 55 - ((int32_t)big_bits(&n) - (int32_t)big_bits(&den));
    if (s >= 0) big_shl(&n, (uint32_t)s);
    else big_shl(&den, (uint32_t)-s);
    t = den;
    big_shl(&t, 56u);
    uint64_t q = 0u;
    for (int32_t j = 56; j >= 0; j--) {
        if (big_cmp(&n, &t) >= 0) {
            big_sub(&n, &t);
            q |= 1ull << j;
        }
        big_shr1(&t);
    }
    uint64_t st = n.n != 0u ? 1u : 0u;
    if (q >= (1ull << 55)) {
        st |= q & 1u;
        q >>= 1;
        s--;
    }
    *out = fl_round(neg, q << 1 | st, -s - 1);
    return true;
}

// ---- ECMAScript's `toPrecision` (`to_precision`) ---------------------------------------------------------------------

// `Number.prototype.toPrecision(p)` of the finite float of bits `b`, exactly (ECMA-262 §21.1.3.5; the twin's
// `to_precision`): the `p` digits `n` and exponent `e` for which `n × 10^(e - p + 1)` is nearest it, the larger on a
// tie, in fixed notation where `-6 <= e < p`, else exponential. `m × 2^q` as `num / den`, scaled by `10^-e` into
// [1, 10) (`e` estimated from its bits, at most one low), then each digit by subtraction; the rest at least half
// rounds up.
UKL_RARE void fn_to_precision(uint64_t b, uint32_t p, UKL_PRIVATE Fo* o) {
    uint32_t buf[100];
    for (uint32_t i = 0u; i < p; i++) buf[i] = '0';
    int64_t e = 0;
    uint64_t a = b & ~FL_SIGN;
    if (a != 0u) {
        uint32_t ex = (uint32_t)(a >> 52);
        uint64_t fr = a & FL_FRAC, m = ex == 0u ? fr : fr | (FL_FRAC + 1u);
        int64_t q = ex == 0u ? -1074 : (int64_t)ex - 1075;
        Big num, den, ten;
        big_set(&num, m);
        big_set(&den, 1u);
        if (q >= 0) big_shl(&num, (uint32_t)q);
        else big_shl(&den, (uint32_t)-q);
        // The float in [2^(bl - 1), 2^bl): `⌊(bl - 1) × log₁₀ 2⌋` (2^32 × log₁₀ 2 = 1292913986.…) is `e` or one less.
        int64_t bl = 64 - (int64_t)ukl_clz64(m) + q, v = (bl - 1) * 1292913986;
        e = v >= 0 ? v >> 32 : -((-v + 0xFFFFFFFFll) >> 32);
        if (e >= 0) big_mul_pow10(&den, (uint32_t)e);
        else big_mul_pow10(&num, (uint32_t)-e);
        big_copy(&ten, &den);
        big_mul_add(&ten, 10u, 0u);
        if (big_cmp(&num, &ten) >= 0) {
            e++;
            big_copy(&den, &ten);
        }
        for (uint32_t i = 0u; i < p; i++) {
            while (big_cmp(&num, &den) >= 0) {
                big_sub(&num, &den);
                buf[i]++;
            }
            if (i + 1u < p) big_mul_add(&num, 10u, 0u);
        }
        big_shl(&num, 1u);
        if (big_cmp(&num, &den) >= 0) {
            uint32_t i = p;
            while (i > 0u && buf[i - 1u] == '9') {
                buf[i - 1u] = '0';
                i--;
            }
            if (i > 0u) {
                buf[i - 1u]++;
            } else {
                buf[0] = '1';
                e++;
            }
        }
    }
    if ((b & FL_SIGN) != 0u && a != 0u) fo_byte(o, '-');
    int64_t pe = (int64_t)p;
    if (e < -6 || e >= pe) {
        fo_byte(o, buf[0]);
        if (p > 1u) fo_byte(o, '.');
        for (uint32_t i = 1u; i < p; i++) fo_byte(o, buf[i]);
        fo_byte(o, 'e');
        fo_byte(o, e >= 0 ? '+' : '-');
        fo_dec(o, e >= 0 ? e : -e, 1u);
    } else if (e >= 0) {
        for (uint32_t i = 0u; i < p; i++) {
            if (i == (uint32_t)e + 1u) fo_byte(o, '.');
            fo_byte(o, buf[i]);
        }
    } else {
        fo_byte(o, '0');
        fo_byte(o, '.');
        for (int64_t z = 0; z < -(e + 1); z++) fo_byte(o, '0');
        for (uint32_t i = 0u; i < p; i++) fo_byte(o, buf[i]);
    }
}

// ---- Unicode case (`lower`, `convert`) --------------------------------------------------------------------------------

// The twin's tables (`unicode.h`), by number: 0 and 2 a case map's runs (lower, upper; four words each: first, last,
// delta, stride), 1 and 3 its many-character entries (four: the character, its up to three), 4 to 7 ranges (two words:
// first, last): Lowercase, Uppercase, Final_Sigma's Case_Ignorable and Cased (Rust's `char` and `str`); 8 to 11 NFKC's
// (`unicode-normalization`'s): the decompositions (three: the character, where its characters lie in 9, how many),
// their characters (one), the combining classes' runs (three: first, last, class), the primary composites (three:
// first, second, composite); 12 the ranges CPython 3.13's `str.isprintable` rejects (two: first, last).
UKL_LARGE uint32_t uc_word(uint32_t t, uint32_t i) {
    switch (t) {
    case 0u: return UC_LOWER_RUNS[i];
    case 1u: return UC_LOWER_MULTI[i];
    case 2u: return UC_UPPER_RUNS[i];
    case 3u: return UC_UPPER_MULTI[i];
    case 4u: return UC_LOWERCASE[i];
    case 5u: return UC_UPPERCASE[i];
    case 6u: return UC_SIGMA_SKIP[i];
    case 7u: return UC_SIGMA_CASED[i];
    case 8u: return UC_NK_DECOMP[i];
    case 9u: return UC_NK_CHARS[i];
    case 10u: return UC_NK_CLASS[i];
    case 11u: return UC_NK_COMPOSE[i];
    default: return UC_PY_NOT_PRINTABLE[i];
    }
}
UKL_LARGE uint32_t uc_count(uint32_t t) {
    switch (t) {
    case 0u: return UC_LOWER_RUNS_N;
    case 1u: return UC_LOWER_MULTI_N;
    case 2u: return UC_UPPER_RUNS_N;
    case 3u: return UC_UPPER_MULTI_N;
    case 4u: return UC_LOWERCASE_N;
    case 5u: return UC_UPPERCASE_N;
    case 6u: return UC_SIGMA_SKIP_N;
    case 7u: return UC_SIGMA_CASED_N;
    case 8u: return UC_NK_DECOMP_N;
    case 9u: return UC_NK_CHARS_N;
    case 10u: return UC_NK_CLASS_N;
    case 11u: return UC_NK_COMPOSE_N;
    default: return UC_PY_NOT_PRINTABLE_N;
    }
}
// The first entry of table `t` (`w` words each) whose word `at` is `c` or more.
UKL_INLINE uint32_t uc_find(uint32_t t, uint32_t w, uint32_t at, uint32_t c) {
    uint32_t lo = 0u, hi = uc_count(t);
    while (lo < hi) {
        uint32_t m = (lo + hi) / 2u;
        if (uc_word(t, m * w + at) < c) lo = m + 1u;
        else hi = m;
    }
    return lo;
}
// Whether `c` lies in one of range table `t`'s ranges.
UKL_INLINE bool uc_in(uint32_t t, uint32_t c) {
    uint32_t i = uc_find(t, 2u, 1u, c);
    return i < uc_count(t) && uc_word(t, 2u * i) <= c;
}
// `c`'s upper case (`upper`) or its lower: its one to three characters, made into `o`.
UKL_INLINE void uc_case(bool upper, uint32_t c, UKL_PRIVATE Fo* o) {
    uint32_t tm = upper ? 3u : 1u, tr = upper ? 2u : 0u;
    uint32_t i = uc_find(tm, 4u, 0u, c);
    if (i < uc_count(tm) && uc_word(tm, 4u * i) == c) {
        for (uint32_t j = 1u; j < 4u; j++)
            if (uc_word(tm, 4u * i + j) != 0u) fo_char(o, uc_word(tm, 4u * i + j));
        return;
    }
    uint32_t r = uc_find(tr, 4u, 1u, c);
    if (r < uc_count(tr)) {
        uint32_t lo = uc_word(tr, 4u * r);
        if (lo <= c && (c - lo) % uc_word(tr, 4u * r + 3u) == 0u) {
            fo_char(o, c + uc_word(tr, 4u * r + 2u));
            return;
        }
    }
    fo_char(o, c);
}
// Whether the first character of `x` from byte `k` (forwards, or backwards from it: `back`) that is not
// case-ignorable is cased (Final_Sigma's context, as Rust's `str::to_lowercase` reads it).
UKL_INLINE bool uc_then_cased(Ft x, uint32_t from, bool back) {
    uint32_t k = from;
    while (back ? k > 0u : k < x.len) {
        uint32_t c = back ? ft_char_back(x, &k) : ft_char(x, &k);
        if (!uc_in(6u, c)) return uc_in(7u, c);
    }
    return false;
}
// `x.to_lowercase()`: each character's lower case; a capital sigma a final `ς` with a cased letter before it and none
// after it (case-ignorable characters between skipped), else `σ`.
UKL_INLINE void uc_lower(Ft x, UKL_PRIVATE Fo* o) {
    for (uint32_t k = 0u; k < x.len;) {
        uint32_t at = k, c = ft_char(x, &k);
        if (c == 0x3A3u) fo_char(o, uc_then_cased(x, at, true) && !uc_then_cased(x, k, false) ? 0x3C2u : 0x3C3u);
        else uc_case(false, c, o);
    }
}

// `convert`'s names: its cases (0-6: lowerCase upperCase capitalize camelCase pascalCase snakeCase kebabCase), then
// its separators' (7-12: dash underscore dot space slash caseChange), each `UC_NAME_W` characters, 0 past its end.
#define UC_NAME_W 12u
UKL_TABLE uint32_t UC_NAMES[13u * UC_NAME_W] = {
    'l', 'o', 'w', 'e', 'r', 'C', 'a', 's', 'e', 0, 0, 0,  'u', 'p', 'p', 'e', 'r', 'C', 'a', 's', 'e', 0,   0,   0,
    'c', 'a', 'p', 'i', 't', 'a', 'l', 'i', 'z', 'e', 0, 0, 'c', 'a', 'm', 'e', 'l', 'C', 'a', 's', 'e', 0,   0,   0,
    'p', 'a', 's', 'c', 'a', 'l', 'C', 'a', 's', 'e', 0, 0, 's', 'n', 'a', 'k', 'e', 'C', 'a', 's', 'e', 0,   0,   0,
    'k', 'e', 'b', 'a', 'b', 'C', 'a', 's', 'e', 0, 0, 0,  'd', 'a', 's', 'h', 0,   0,   0,   0,   0,   0,   0,   0,
    'u', 'n', 'd', 'e', 'r', 's', 'c', 'o', 'r', 'e', 0, 0, 'd', 'o', 't', 0,   0,   0,   0,   0,   0,   0,   0,   0,
    's', 'p', 'a', 'c', 'e', 0, 0, 0, 0, 0, 0, 0,          's', 'l', 'a', 's', 'h', 0,   0,   0,   0,   0,   0,   0,
    'c', 'a', 's', 'e', 'C', 'h', 'a', 'n', 'g', 'e', 0, 0,
};
// Whether `x` is name `k`.
UKL_INLINE bool uc_named(Ft x, uint32_t k) {
    for (uint32_t i = 0u; i < UC_NAME_W; i++) {
        uint32_t w = UC_NAMES[k * UC_NAME_W + i];
        if (w == 0u) return i == x.len;
        if (i >= x.len || ft_byte(x, i) != w) return false;
    }
    return x.len == UC_NAME_W;
}
// The separators `seps` names (a bit each, in `UC_NAMES`' order from 7; all where it names none), comma-separated,
// each name trimmed.
UKL_INLINE uint32_t uc_seps(Ft seps) {
    if (ft_trim(seps, false).len == 0u) return 0x3Fu;
    uint32_t on = 0u, a = 0u;
    for (uint32_t k = 0u; k <= seps.len; k++) {
        if (k < seps.len && ft_byte(seps, k) != ',') continue;
        Ft p = ft_trim(ft_cut(seps, a, k), false);
        for (uint32_t j = 0u; j < 6u; j++)
            if (uc_named(p, 7u + j)) on |= 1u << j;
        a = k + 1u;
    }
    return on;
}
UKL_INLINE bool uc_sep(uint32_t on, uint32_t c) {
    uint32_t j = c == '-' ? 0u : c == '_' ? 1u : c == '.' ? 2u : c == ' ' ? 3u : c == '/' ? 4u : 6u;
    return j < 6u && (on >> j & 1u) != 0u;
}
// A word of `convert`'s case `mode` (3: camel, 4: pascal, 5: snake, 6: kebab), the first or after one.
UKL_LARGE void uc_word_out(uint32_t mode, Ft w, bool first, UKL_PRIVATE Fo* o) {
    if (mode == 3u && first) {
        uc_lower(w, o);
    } else if (mode == 3u || mode == 4u) {
        uint32_t k = 0u;
        uc_case(true, ft_char(w, &k), o);
        while (k < w.len) uc_case(false, ft_char(w, &k), o);
    } else {
        if (!first) fo_byte(o, mode == 5u ? '_' : '-');
        uc_lower(w, o);
    }
}
// `@convert(s, to, seps)` (the twin's `convert`): `s` in case `to`, its words split at the separators `seps` names and,
// with `caseChange`, before a capital after a lower-case letter or a digit.
UKL_LARGE void fn_convert(Ft s, Ft to, Ft seps, UKL_PRIVATE Fo* o) {
    uint32_t mode = 7u;
    for (uint32_t k = 0u; k < 7u && mode == 7u; k++)
        if (uc_named(to, k)) mode = k;
    if (mode == 0u) {
        uc_lower(s, o);
    } else if (mode == 1u) {
        for (uint32_t k = 0u; k < s.len;) uc_case(true, ft_char(s, &k), o);
    } else if (mode == 2u) {
        if (s.len > 0u) {
            uint32_t k = 0u;
            uc_case(true, ft_char(s, &k), o);
            fo_text(o, ft_cut(s, k, s.len));
        }
    } else if (mode == 7u) {
        fo_text(o, s);
    } else {
        uint32_t on = uc_seps(seps), start = 0u;
        bool change = (on >> 5u & 1u) != 0u, prev_lower = false, first = true;
        for (uint32_t k = 0u; k < s.len;) {
            uint32_t at = k, c = ft_char(s, &k);
            if (uc_sep(on, c)) {
                if (at > start) {
                    uc_word_out(mode, ft_cut(s, start, at), first, o);
                    first = false;
                }
                start = k;
                prev_lower = false;
                continue;
            }
            if (change && prev_lower && uc_in(5u, c)) {
                if (at > start) {
                    uc_word_out(mode, ft_cut(s, start, at), first, o);
                    first = false;
                }
                start = at;
            }
            prev_lower = uc_in(4u, c) || c - '0' < 10u;
        }
        if (s.len > start) uc_word_out(mode, ft_cut(s, start, s.len), first, o);
    }
}

// ---- NFKC (`nfkc`) ----------------------------------------------------------------------------------------------------

// The twin's (`functions::nfkc`), read in place: a place in the text's decomposition is `(k, j)`, the `j`th character of
// the one at byte `k`'s. Hangul's syllables are made of their jamo by arithmetic (Unicode §3.12).
#define NK_S 0xAC00u
#define NK_L 0x1100u
#define NK_V 0x1161u
#define NK_T 0x11A7u
#define NK_SN 11172u
// `c`'s decomposition entry (table 8), else the entries' count.
UKL_INLINE uint32_t nk_entry(uint32_t c) {
    uint32_t i = uc_find(8u, 3u, 0u, c);
    return i < uc_count(8u) && uc_word(8u, 3u * i) == c ? i : uc_count(8u);
}
// The length of `c`'s full compatibility decomposition (1: itself).
UKL_INLINE uint32_t nk_len(uint32_t c) {
    if (c - NK_S < NK_SN) return (c - NK_S) % 28u == 0u ? 2u : 3u;
    uint32_t e = nk_entry(c);
    return e < uc_count(8u) ? uc_word(8u, 3u * e + 2u) : 1u;
}
// The `j`th character of `c`'s full compatibility decomposition.
UKL_INLINE uint32_t nk_part(uint32_t c, uint32_t j) {
    uint32_t s = c - NK_S;
    if (s < NK_SN) return j == 0u ? NK_L + s / 588u : j == 1u ? NK_V + s % 588u / 28u : NK_T + s % 28u;
    uint32_t e = nk_entry(c);
    return e < uc_count(8u) ? uc_word(9u, uc_word(8u, 3u * e + 1u) + j) : c;
}
// The character at place `(k, j)` of `x`'s decomposition.
UKL_INLINE uint32_t nk_at(Ft x, uint32_t k, uint32_t j) {
    uint32_t at = k;
    return nk_part(ft_char(x, &at), j);
}
// `(*k, *j)` moved to the next place.
UKL_INLINE void nk_step(Ft x, UKL_PRIVATE uint32_t* k, UKL_PRIVATE uint32_t* j) {
    uint32_t at = *k, c = ft_char(x, &at);
    if (*j + 1u < nk_len(c)) {
        *j += 1u;
    } else {
        *k = at;
        *j = 0u;
    }
}
// `c`'s canonical combining class (0: a starter).
UKL_INLINE uint32_t nk_class(uint32_t c) {
    uint32_t i = uc_find(10u, 3u, 1u, c);
    return i < uc_count(10u) && uc_word(10u, 3u * i) <= c ? uc_word(10u, 3u * i + 2u) : 0u;
}
// Whether `a` and `b` have a primary composite: it, at `*r`.
UKL_INLINE bool nk_compose(uint32_t a, uint32_t b, UKL_PRIVATE uint32_t* r) {
    if (a - NK_L < 19u && b - NK_V < 21u) {
        *r = NK_S + ((a - NK_L) * 21u + (b - NK_V)) * 28u;
        return true;
    }
    if (a - NK_S < NK_SN && (a - NK_S) % 28u == 0u && b - NK_T - 1u < 27u) {
        *r = a + (b - NK_T);
        return true;
    }
    uint32_t lo = 0u, hi = uc_count(11u);
    while (lo < hi) {
        uint32_t m = (lo + hi) / 2u, ma = uc_word(11u, 3u * m);
        if (ma < a || (ma == a && uc_word(11u, 3u * m + 1u) < b)) lo = m + 1u;
        else hi = m;
    }
    if (lo < uc_count(11u) && uc_word(11u, 3u * lo) == a && uc_word(11u, 3u * lo + 1u) == b) {
        *r = uc_word(11u, 3u * lo + 2u);
        return true;
    }
    return false;
}
// The non-starters of `x`'s decomposition from place `(ak, aj)` to `(bk, bj)`, in canonical order (by class, then
// place: each class present a walk, lowest first), each composed with the starter `*st` (where `have`) when nothing
// between blocks it (a mark left between of its class or more: those left are in order, so the last of them) and the
// two have a primary composite: `*st` the starter they make; whether any is left; each left written to `o` (`emit`).
UKL_INLINE bool nk_marks(Ft x, uint32_t ak, uint32_t aj, uint32_t bk, uint32_t bj, bool have, UKL_PRIVATE uint32_t* st, bool emit, UKL_PRIVATE Fo* o) {
    uint32_t cls = 0u, last = 0u, left = 0u;
    for (;;) {
        uint32_t next = 0xFFFFFFFFu, k = ak, j = aj;
        while (k != bk || j != bj) {
            uint32_t q = nk_class(nk_at(x, k, j));
            if (q > cls && q < next) next = q;
            nk_step(x, &k, &j);
        }
        if (next == 0xFFFFFFFFu) break;
        k = ak;
        j = aj;
        while (k != bk || j != bj) {
            uint32_t c = nk_at(x, k, j), r = 0u;
            nk_step(x, &k, &j);
            if (nk_class(c) != next) continue;
            if (have && last < next && nk_compose(*st, c, &r)) {
                *st = r;
                continue;
            }
            last = next;
            left = 1u;
            if (emit) fo_char(o, c);
        }
        cls = next;
    }
    return left != 0u;
}
// `x`'s NFKC (Unicode §3.11, UAX 15), read in place: its characters' decompositions, each run of non-starters in
// canonical order (`nk_marks`), each character composed with the last starter where nothing between blocks it and the
// two have a primary composite. The starter is held until what follows can no longer change it: a starter it does not
// compose with, or marks left after it.
UKL_RARE void fn_nfkc(Ft x, UKL_PRIVATE Fo* o) {
    uint32_t k = 0u, j = 0u, st = 0u;
    bool have = false;
    while (k < x.len) {
        uint32_t c = nk_at(x, k, j), r = 0u;
        if (nk_class(c) == 0u) {
            if (have && nk_compose(st, c, &r)) {
                st = r;
            } else {
                if (have) fo_char(o, st);
                st = c;
                have = true;
            }
            nk_step(x, &k, &j);
            continue;
        }
        uint32_t bk = k, bj = j;
        while (bk < x.len && nk_class(nk_at(x, bk, bj)) != 0u) nk_step(x, &bk, &bj);
        uint32_t made = st;
        if (nk_marks(x, k, j, bk, bj, have, &made, false, o)) {
            if (have) fo_char(o, made);
            uint32_t again = st;
            nk_marks(x, k, j, bk, bj, have, &again, true, o);
            have = false;
        } else {
            st = made;
        }
        k = bk;
        j = bj;
    }
    if (have) fo_char(o, st);
}

// ---- Python's `repr` (`py_repr`) -------------------------------------------------------------------------------------

// `\` and `esc`, then `p`'s last `digits` hex digits (lower case).
UKL_INLINE void py_hex(UKL_PRIVATE Fo* o, uint32_t esc, uint32_t p, uint32_t digits) {
    fo_byte(o, '\\');
    fo_byte(o, esc);
    for (uint32_t d = digits; d > 0u; d--) fo_byte(o, fn_hex(p >> (4u * (d - 1u)) & 15u));
}
// `repr(x)` of a `str`, as CPython 3.13 makes it (the twin's `py_repr`, rerail-cpython's `str_repr`): `'` quotes unless
// it holds `'` and no `"`; the quote and `\` escaped, `\t \n \r`, other controls and DEL as `\xhh`, a character
// `str.isprintable` rejects (table 12) as `\xhh`, `\uhhhh` or `\Uhhhhhhhh`.
UKL_RARE void fn_py_repr(Ft x, UKL_PRIVATE Fo* o) {
    bool single = false, dbl = false;
    for (uint32_t k = 0u; k < x.len;) {
        uint32_t c = ft_char(x, &k);
        single = single || c == '\'';
        dbl = dbl || c == '"';
    }
    uint32_t q = single && !dbl ? '"' : '\'';
    fo_byte(o, q);
    for (uint32_t k = 0u; k < x.len;) {
        uint32_t c = ft_char(x, &k);
        if (c == q || c == '\\') {
            fo_byte(o, '\\');
            fo_byte(o, c);
        } else if (c == 0x09u) {
            fo_byte(o, '\\');
            fo_byte(o, 't');
        } else if (c == 0x0Au) {
            fo_byte(o, '\\');
            fo_byte(o, 'n');
        } else if (c == 0x0Du) {
            fo_byte(o, '\\');
            fo_byte(o, 'r');
        } else if (c < 0x20u || c == 0x7Fu) {
            py_hex(o, 'x', c, 2u);
        } else if (c < 0x7Fu || !uc_in(12u, c)) {
            fo_char(o, c);
        } else if (c <= 0xFFu) {
            py_hex(o, 'x', c, 2u);
        } else if (c <= 0xFFFFu) {
            py_hex(o, 'u', c, 4u);
        } else {
            py_hex(o, 'U', c, 8u);
        }
    }
    fo_byte(o, q);
}

// ---- Ed25519 (`ed25519_ok`) ------------------------------------------------------------------------------------------

// The twin's `ed25519_ok`: `ed25519_dalek`'s `verify_strict` over TweetNaCl's field (sixteen signed limbs of 16 bits,
// carried lazily) and points (four elements: extended coordinates), its constants `unicode.h`'s `ED_*` (the twin's).
// One workspace: field elements as registers of 16 limbs, a point four of them, and bytes one to a word.
#define ED_REGS 32u
#define ED_NA 0u    // -A
#define ED_NR 4u    // -R
#define ED_SB 8u    // [s]B, or a point tested for small order
#define ED_B 12u    // the base point
#define ED_P 16u    // [k](-A), then the sum
#define ED_T 20u    // twelve temporaries
#define ED_KEY 0u   // A's bytes
#define ED_RB 32u   // R's
#define ED_SS 64u   // s's
#define ED_K 96u    // k's
#define ED_H 128u   // SHA-512(R ‖ A ‖ M): 64 bytes
#define ED_P1 192u  // a packed element
#define ED_P2 224u  // another
typedef struct Ed {
    int64_t g[ED_REGS * 16u];
    uint32_t b[256];
} Ed;
UKL_INLINE void ed_add(UKL_PRIVATE Ed* e, uint32_t o, uint32_t a, uint32_t b) {
    for (uint32_t i = 0u; i < 16u; i++) e->g[16u * o + i] = e->g[16u * a + i] + e->g[16u * b + i];
}
UKL_INLINE void ed_sub(UKL_PRIVATE Ed* e, uint32_t o, uint32_t a, uint32_t b) {
    for (uint32_t i = 0u; i < 16u; i++) e->g[16u * o + i] = e->g[16u * a + i] - e->g[16u * b + i];
}
UKL_INLINE void ed_set(UKL_PRIVATE Ed* e, uint32_t o, uint32_t a) {
    for (uint32_t i = 0u; i < 16u; i++) e->g[16u * o + i] = e->g[16u * a + i];
}
UKL_INLINE void ed_small_gf(UKL_PRIVATE Ed* e, uint32_t o, int64_t x) {
    for (uint32_t i = 0u; i < 16u; i++) e->g[16u * o + i] = i == 0u ? x : 0;
}
// Constant `k` of `ED_GF`: 0 d, 1 2d, 2 sqrt(-1), 3 the base point's x, 4 its y.
UKL_INLINE void ed_const(UKL_PRIVATE Ed* e, uint32_t o, uint32_t k) {
    for (uint32_t i = 0u; i < 16u; i++) e->g[16u * o + i] = (int64_t)ED_GF[16u * k + i];
}
// Each limb back under 2^16, its carry into the next, the top's times 38 (2^256 = 38) into the lowest.
UKL_LARGE void ed_carry(UKL_PRIVATE Ed* e, uint32_t o) {
    for (uint32_t i = 0u; i < 16u; i++) {
        e->g[16u * o + i] += 65536;
        int64_t c = e->g[16u * o + i] >> 16;
        if (i < 15u) e->g[16u * o + i + 1u] += c - 1;
        else e->g[16u * o] += 38 * (c - 1);
        e->g[16u * o + i] -= c * 65536;
    }
}
// `o = a × b` (`o` may be `a` or `b`: the product is made before it is written).
UKL_LARGE void ed_mul(UKL_PRIVATE Ed* e, uint32_t o, uint32_t a, uint32_t b) {
    int64_t t[31];
    for (uint32_t i = 0u; i < 31u; i++) t[i] = 0;
    for (uint32_t i = 0u; i < 16u; i++)
        for (uint32_t j = 0u; j < 16u; j++) t[i + j] += e->g[16u * a + i] * e->g[16u * b + j];
    for (uint32_t i = 0u; i < 15u; i++) t[i] += 38 * t[i + 16u];
    for (uint32_t i = 0u; i < 16u; i++) e->g[16u * o + i] = t[i];
    ed_carry(e, o);
    ed_carry(e, o);
}
// `o = a^(p - 2)` = 1/a (`o` not `a`): 2^255 - 21's bits, every one set but those of 2 and 8.
UKL_INLINE void ed_inv(UKL_PRIVATE Ed* e, uint32_t o, uint32_t a) {
    ed_set(e, o, a);
    for (uint32_t k = 254u; k > 0u; k--) {
        ed_mul(e, o, o, o);
        if (k - 1u != 2u && k - 1u != 4u) ed_mul(e, o, o, a);
    }
}
// `o = a^((p - 5)/8)` = a^(2^252 - 3) (`o` not `a`).
UKL_INLINE void ed_pow2523(UKL_PRIVATE Ed* e, uint32_t o, uint32_t a) {
    ed_set(e, o, a);
    for (uint32_t k = 251u; k > 0u; k--) {
        ed_mul(e, o, o, o);
        if (k - 1u != 1u) ed_mul(e, o, o, a);
    }
}
// Register `a`'s canonical 32 bytes at `at` (its value mod p, the lowest byte first).
UKL_INLINE void ed_pack(UKL_PRIVATE Ed* e, uint32_t at, uint32_t a) {
    int64_t t[16], m[16];
    for (uint32_t i = 0u; i < 16u; i++) t[i] = e->g[16u * a + i];
    for (uint32_t r = 0u; r < 3u; r++) {
        for (uint32_t i = 0u; i < 16u; i++) {
            t[i] += 65536;
            int64_t c = t[i] >> 16;
            if (i < 15u) t[i + 1u] += c - 1;
            else t[0] += 38 * (c - 1);
            t[i] -= c * 65536;
        }
    }
    for (uint32_t r = 0u; r < 2u; r++) {
        m[0] = t[0] - 0xffed;
        for (uint32_t i = 1u; i < 15u; i++) {
            m[i] = t[i] - 0xffff - ((m[i - 1u] >> 16) & 1);
            m[i - 1u] &= 0xffff;
        }
        m[15] = t[15] - 0x7fff - ((m[14] >> 16) & 1);
        m[14] &= 0xffff;
        if (((m[15] >> 16) & 1) == 0)
            for (uint32_t i = 0u; i < 16u; i++) t[i] = m[i];
    }
    for (uint32_t i = 0u; i < 32u; i++) e->b[at + i] = (uint32_t)(t[i / 2u] >> (8u * (i % 2u))) & 0xFFu;
}
// Whether 32 bytes at `a` and at `b` are the same.
UKL_INLINE bool ed_same(UKL_PRIVATE const Ed* e, uint32_t a, uint32_t b) {
    bool same = true;
    for (uint32_t i = 0u; i < 32u; i++) same = same && e->b[a + i] == e->b[b + i];
    return same;
}
// `p += q` by the complete formula of the twisted Edwards curve (`p` may be `q`: it doubles).
UKL_INLINE void ed_padd(UKL_PRIVATE Ed* e, uint32_t p, uint32_t q) {
    ed_sub(e, ED_T, p + 1u, p);
    ed_sub(e, ED_T + 8u, q + 1u, q);
    ed_mul(e, ED_T, ED_T, ED_T + 8u);
    ed_add(e, ED_T + 1u, p, p + 1u);
    ed_add(e, ED_T + 8u, q, q + 1u);
    ed_mul(e, ED_T + 1u, ED_T + 1u, ED_T + 8u);
    ed_mul(e, ED_T + 2u, p + 3u, q + 3u);
    ed_const(e, ED_T + 8u, 1u);
    ed_mul(e, ED_T + 2u, ED_T + 2u, ED_T + 8u);
    ed_mul(e, ED_T + 3u, p + 2u, q + 2u);
    ed_add(e, ED_T + 3u, ED_T + 3u, ED_T + 3u);
    ed_sub(e, ED_T + 4u, ED_T + 1u, ED_T);
    ed_sub(e, ED_T + 5u, ED_T + 3u, ED_T + 2u);
    ed_add(e, ED_T + 6u, ED_T + 3u, ED_T + 2u);
    ed_add(e, ED_T + 7u, ED_T + 1u, ED_T);
    ed_mul(e, p, ED_T + 4u, ED_T + 5u);
    ed_mul(e, p + 1u, ED_T + 7u, ED_T + 6u);
    ed_mul(e, p + 2u, ED_T + 6u, ED_T + 5u);
    ed_mul(e, p + 3u, ED_T + 4u, ED_T + 7u);
}
// `p = [s]q`, the scalar's 32 bytes at `at`, its 256 bits from the highest.
UKL_INLINE void ed_pmul(UKL_PRIVATE Ed* e, uint32_t p, uint32_t q, uint32_t at) {
    ed_small_gf(e, p, 0);
    ed_small_gf(e, p + 1u, 1);
    ed_small_gf(e, p + 2u, 1);
    ed_small_gf(e, p + 3u, 0);
    for (uint32_t i = 256u; i > 0u; i--) {
        ed_padd(e, p, p);
        if (((e->b[at + (i - 1u) / 8u] >> ((i - 1u) % 8u)) & 1u) != 0u) ed_padd(e, p, q);
    }
}
// Point `p`'s compressed bytes at `at`: y's, x's parity in the top bit.
UKL_INLINE void ed_ppack(UKL_PRIVATE Ed* e, uint32_t at, uint32_t p) {
    ed_inv(e, ED_T + 9u, p + 2u);
    ed_mul(e, ED_T + 10u, p, ED_T + 9u);
    ed_mul(e, ED_T + 11u, p + 1u, ED_T + 9u);
    ed_pack(e, at, ED_T + 11u);
    ed_pack(e, ED_P2, ED_T + 10u);
    e->b[at + 31u] ^= (e->b[ED_P2] & 1u) << 7;
}
// Point `p` the negation of the one the 32 bytes at `at` name (`curve25519_dalek`'s `decompress`, then `-`): y their
// low 255 bits, x the root of (y² - 1)/(dy² + 1) of the top bit's parity; false when that is no square.
UKL_INLINE bool ed_unpack_neg(UKL_PRIVATE Ed* e, uint32_t p, uint32_t at) {
    for (uint32_t i = 0u; i < 16u; i++) e->g[16u * (p + 1u) + i] = (int64_t)(e->b[at + 2u * i] | e->b[at + 2u * i + 1u] << 8);
    e->g[16u * (p + 1u) + 15u] &= 0x7fff;
    ed_small_gf(e, p + 2u, 1);
    ed_mul(e, ED_T, p + 1u, p + 1u);
    ed_const(e, ED_T + 8u, 0u);
    ed_mul(e, ED_T + 1u, ED_T, ED_T + 8u);
    ed_sub(e, ED_T, ED_T, p + 2u);           // num = y² - 1
    ed_add(e, ED_T + 1u, p + 2u, ED_T + 1u); // den = dy² + 1
    ed_mul(e, ED_T + 2u, ED_T + 1u, ED_T + 1u);
    ed_mul(e, ED_T + 3u, ED_T + 2u, ED_T + 2u);
    ed_mul(e, ED_T + 4u, ED_T + 3u, ED_T + 2u);
    ed_mul(e, ED_T + 5u, ED_T + 4u, ED_T);
    ed_mul(e, ED_T + 5u, ED_T + 5u, ED_T + 1u);
    ed_pow2523(e, ED_T + 6u, ED_T + 5u);
    ed_mul(e, ED_T + 6u, ED_T + 6u, ED_T);
    ed_mul(e, ED_T + 6u, ED_T + 6u, ED_T + 1u);
    ed_mul(e, ED_T + 6u, ED_T + 6u, ED_T + 1u);
    ed_mul(e, p, ED_T + 6u, ED_T + 1u);
    ed_pack(e, ED_P2, ED_T);
    for (uint32_t r = 0u; r < 2u; r++) {
        ed_mul(e, ED_T + 7u, p, p);
        ed_mul(e, ED_T + 7u, ED_T + 7u, ED_T + 1u);
        ed_pack(e, ED_P1, ED_T + 7u);
        if (!ed_same(e, ED_P1, ED_P2)) {
            if (r == 1u) return false;
            ed_const(e, ED_T + 8u, 2u);
            ed_mul(e, p, p, ED_T + 8u);
        }
    }
    ed_pack(e, ED_P1, p);
    if ((e->b[ED_P1] & 1u) == e->b[at + 31u] >> 7) {
        ed_small_gf(e, ED_T + 8u, 0);
        ed_sub(e, p, ED_T + 8u, p);
    }
    ed_mul(e, p + 3u, p, p + 1u);
    return true;
}
// Whether `[8]p` is the identity.
UKL_INLINE bool ed_small_order(UKL_PRIVATE Ed* e, uint32_t p) {
    for (uint32_t i = 0u; i < 4u; i++) ed_set(e, ED_SB + i, p + i);
    for (uint32_t r = 0u; r < 3u; r++) ed_padd(e, ED_SB, ED_SB);
    ed_ppack(e, ED_P1, ED_SB);
    bool one = e->b[ED_P1] == 1u;
    for (uint32_t i = 1u; i < 32u; i++) one = one && e->b[ED_P1 + i] == 0u;
    return one;
}
UKL_INLINE uint64_t ed_ror(uint64_t x, uint32_t n) { return x >> n | x << (64u - n); }
// Byte `at` of `R ‖ A ‖ m`'s padded message (FIPS 180-4: `0x80`, zeros, its length in bits), `blocks` of 128.
UKL_INLINE uint32_t ed_sha_byte(UKL_PRIVATE const Ed* e, Ft m, uint32_t at, uint32_t blocks) {
    uint32_t len = 64u + m.len;
    if (at < 32u) return e->b[ED_RB + at];
    if (at < 64u) return e->b[ED_KEY + at - 32u];
    if (at < len) return ft_byte(m, at - 64u);
    if (at == len) return 0x80u;
    if (at >= blocks * 128u - 8u) return (uint32_t)(((uint64_t)len * 8u) >> (8u * (blocks * 128u - 1u - at)) & 0xFFu);
    return 0u;
}
// SHA-512(R ‖ A ‖ m) into the 64 bytes at `ED_H`.
UKL_INLINE void ed_sha512(UKL_PRIVATE Ed* e, Ft m) {
    uint64_t h[8], w[80];
    for (uint32_t i = 0u; i < 8u; i++) h[i] = (uint64_t)ED_SHA512_H[2u * i] << 32 | ED_SHA512_H[2u * i + 1u];
    uint32_t blocks = (64u + m.len + 17u + 127u) / 128u;
    for (uint32_t b = 0u; b < blocks; b++) {
        for (uint32_t i = 0u; i < 80u; i++) {
            if (i < 16u) {
                uint64_t v = 0u;
                for (uint32_t j = 0u; j < 8u; j++) v = v << 8 | ed_sha_byte(e, m, b * 128u + 8u * i + j, blocks);
                w[i] = v;
            } else {
                uint64_t s0 = ed_ror(w[i - 15u], 1u) ^ ed_ror(w[i - 15u], 8u) ^ (w[i - 15u] >> 7);
                uint64_t s1 = ed_ror(w[i - 2u], 19u) ^ ed_ror(w[i - 2u], 61u) ^ (w[i - 2u] >> 6);
                w[i] = w[i - 16u] + s0 + w[i - 7u] + s1;
            }
        }
        uint64_t a = h[0], bb = h[1], c = h[2], d = h[3], x = h[4], f = h[5], g = h[6], hh = h[7];
        for (uint32_t i = 0u; i < 80u; i++) {
            uint64_t s1 = ed_ror(x, 14u) ^ ed_ror(x, 18u) ^ ed_ror(x, 41u);
            uint64_t ch = (x & f) ^ (~x & g);
            uint64_t k = (uint64_t)ED_SHA512_K[2u * i] << 32 | ED_SHA512_K[2u * i + 1u];
            uint64_t t1 = hh + s1 + ch + k + w[i];
            uint64_t s0 = ed_ror(a, 28u) ^ ed_ror(a, 34u) ^ ed_ror(a, 39u);
            uint64_t maj = (a & bb) ^ (a & c) ^ (bb & c);
            hh = g;
            g = f;
            f = x;
            x = d + t1;
            d = c;
            c = bb;
            bb = a;
            a = t1 + s0 + maj;
        }
        h[0] += a;
        h[1] += bb;
        h[2] += c;
        h[3] += d;
        h[4] += x;
        h[5] += f;
        h[6] += g;
        h[7] += hh;
    }
    for (uint32_t i = 0u; i < 64u; i++) e->b[ED_H + i] = (uint32_t)(h[i / 8u] >> (8u * (7u - i % 8u))) & 0xFFu;
}
// The 64 bytes at `ED_H` mod ℓ, into `ED_K` (TweetNaCl's `modL`).
UKL_INLINE void ed_reduce(UKL_PRIVATE Ed* e) {
    int64_t x[64];
    for (uint32_t i = 0u; i < 64u; i++) x[i] = (int64_t)e->b[ED_H + i];
    for (uint32_t i = 63u; i >= 32u; i--) {
        int64_t carry = 0;
        uint32_t j = i - 32u;
        for (; j < i - 12u; j++) {
            x[j] += carry - 16 * x[i] * (int64_t)ED_L[j - (i - 32u)];
            carry = (x[j] + 128) >> 8;
            x[j] -= carry * 256;
        }
        x[j] += carry;
        x[i] = 0;
    }
    int64_t carry = 0;
    for (uint32_t j = 0u; j < 32u; j++) {
        x[j] += carry - (x[31] >> 4) * (int64_t)ED_L[j];
        carry = x[j] >> 8;
        x[j] &= 255;
    }
    for (uint32_t j = 0u; j < 32u; j++) x[j] -= carry * (int64_t)ED_L[j];
    for (uint32_t i = 0u; i < 32u; i++) {
        x[i + 1u] += x[i] >> 8;
        e->b[ED_K + i] = (uint32_t)(x[i] & 255);
    }
}
UKL_INLINE uint32_t ed_hex(uint32_t c) {
    return c >= '0' && c <= '9' ? c - '0' : c >= 'a' && c <= 'f' ? c - 'a' + 10u : c >= 'A' && c <= 'F' ? c - 'A' + 10u : 16u;
}
UKL_INLINE uint32_t ed_b64(uint32_t c) {
    return c >= 'A' && c <= 'Z' ? c - 'A' : c >= 'a' && c <= 'z' ? c - 'a' + 26u : c >= '0' && c <= '9' ? c - '0' + 52u : c == '+' ? 62u : c == '/' ? 63u : 64u;
}
// `ed25519_dalek`'s `VerifyingKey::from_bytes(key).verify_strict(m, signature)` (the twin's `ed25519_ok`): the key 64
// hex digits; the signature `STANDARD` base64, so 88 characters with its `==` and its last 4 bits unset; `s` below ℓ;
// `R` and `A` points, neither of small order; `R`'s own bytes those of `[s]B - [k]A`, `k` = SHA-512(R ‖ A ‖ m) mod ℓ.
UKL_RARE bool fn_ed25519_ok(Ft key, Ft m, Ft sig) {
    Ed e;
    if (key.len != 64u || sig.len != 88u || ft_byte(sig, 86u) != '=' || ft_byte(sig, 87u) != '=') return false;
    for (uint32_t i = 0u; i < 32u; i++) {
        uint32_t hi = ed_hex(ft_byte(key, 2u * i)), lo = ed_hex(ft_byte(key, 2u * i + 1u));
        if (hi > 15u || lo > 15u) return false;
        e.b[ED_KEY + i] = hi * 16u + lo;
    }
    uint32_t acc = 0u, bits = 0u, n = 0u;
    for (uint32_t i = 0u; i < 86u; i++) {
        uint32_t v = ed_b64(ft_byte(sig, i));
        if (v > 63u) return false;
        acc = acc << 6 | v;
        bits += 6u;
        if (bits >= 8u) {
            bits -= 8u;
            e.b[ED_RB + n] = acc >> bits & 0xFFu;
            n++;
            acc &= (1u << bits) - 1u;
        }
    }
    if (acc != 0u) return false;
    // `s` below ℓ, compared from the highest byte.
    uint32_t below = 2u;
    for (uint32_t i = 32u; i > 0u; i--)
        if (below == 2u && e.b[ED_SS + i - 1u] != ED_L[i - 1u]) below = e.b[ED_SS + i - 1u] < ED_L[i - 1u] ? 1u : 0u;
    if (below != 1u) return false;
    if (!ed_unpack_neg(&e, ED_NA, ED_KEY) || !ed_unpack_neg(&e, ED_NR, ED_RB)) return false;
    if (ed_small_order(&e, ED_NR) || ed_small_order(&e, ED_NA)) return false;
    ed_sha512(&e, m);
    ed_reduce(&e);
    ed_const(&e, ED_B, 3u);
    ed_const(&e, ED_B + 1u, 4u);
    ed_small_gf(&e, ED_B + 2u, 1);
    ed_mul(&e, ED_B + 3u, ED_B, ED_B + 1u);
    ed_pmul(&e, ED_P, ED_NA, ED_K);
    ed_pmul(&e, ED_SB, ED_B, ED_SS);
    ed_padd(&e, ED_P, ED_SB);
    ed_ppack(&e, ED_P1, ED_P);
    return ed_same(&e, ED_P1, ED_RB);
}

// ---- npm's version ranges -------------------------------------------------------------------------------------------
//
// `semver_valid` and `semver_subset`: node-semver 7's grammar, the twin's `functions::semver` step for step (its
// documentation has the grammar). Every comparator is read anew from the range's text: none is kept.

#define SV_MAX_LENGTH 256u
#define SV_MAX_SAFE 0x1FFFFFFFFFFFFFull
#define SV_EQ 0u
#define SV_GT 1u
#define SV_GTE 2u
#define SV_LT 3u
#define SV_LTE 4u
#define SV_TILDE 5u
#define SV_CARET 6u
// A prerelease: none, the `0` a short-hand puts (`<2.0.0-0`), or bytes of the text.
#define SV_PRE_NO 0u
#define SV_PRE_ZERO 1u
#define SV_PRE_AT 2u

// JS `\s` at byte `i` of `t`: its length in UTF-8, else 0.
UKL_LARGE uint32_t sv_ws(Ft t, uint32_t i) {
    uint32_t c = ft_byte(t, i);
    uint32_t c1 = i + 1u < t.len ? ft_byte(t, i + 1u) : 0u;
    uint32_t c2 = i + 2u < t.len ? ft_byte(t, i + 2u) : 0u;
    if ((c >= 0x09u && c <= 0x0Du) || c == 0x20u) return 1u;
    if (c == 0xC2u && c1 == 0xA0u) return 2u;
    if (c == 0xE1u && c1 == 0x9Au && c2 == 0x80u) return 3u;
    if (c == 0xE2u && c1 == 0x80u && ((c2 >= 0x80u && c2 <= 0x8Au) || c2 == 0xA8u || c2 == 0xA9u || c2 == 0xAFu)) return 3u;
    if (c == 0xE2u && c1 == 0x81u && c2 == 0x9Fu) return 3u;
    if (c == 0xE3u && c1 == 0x80u && c2 == 0x80u) return 3u;
    if (c == 0xEFu && c1 == 0xBBu && c2 == 0xBFu) return 3u;
    return 0u;
}
// The end of the whitespace from `i`, before `hi`; the end of the token (no whitespace).
UKL_INLINE uint32_t sv_skip_ws(Ft t, uint32_t i, uint32_t hi) {
    while (i < hi && sv_ws(t, i) > 0u) i += sv_ws(t, i);
    return i;
}
UKL_INLINE uint32_t sv_token_end(Ft t, uint32_t i, uint32_t hi) {
    while (i < hi && sv_ws(t, i) == 0u) i++;
    return i;
}
UKL_INLINE bool sv_digit(uint32_t c) { return c - 0x30u < 10u; }
UKL_INLINE bool sv_id_byte(uint32_t c) { return sv_digit(c) || (c | 0x20u) - 0x61u < 26u || c == 0x2Du; }

// A version's number: its value (`SV_MAX_SAFE + 1` for any past it) and its length in digits.
typedef struct SvNum {
    uint64_t v;
    uint32_t len;
} SvNum;
UKL_INLINE SvNum sv_num(uint64_t v, uint32_t len) {
    SvNum x;
    x.v = v;
    x.len = len;
    return x;
}
UKL_INLINE SvNum sv_succ(SvNum x) {
    uint64_t v = x.v + 1u > SV_MAX_SAFE + 1u ? SV_MAX_SAFE + 1u : x.v + 1u;
    uint32_t len = 1u;
    for (uint64_t y = v; y >= 10u; y /= 10u) len++;
    return sv_num(v, len);
}

// A comparator, or a version (`op` aside): its prerelease's bytes are `pat..pat + plen` of `pb`.
typedef struct SvCmp {
    CBlk pb;
    uint32_t op, pk, pat, plen;
    uint64_t n0, n1, n2;
} SvCmp;
// A comparator moves only by its address, copied field by field.
UKL_LARGE void sv_cmp_set(UKL_PRIVATE SvCmp* c, uint32_t op, uint64_t n0, uint64_t n1, uint64_t n2, uint32_t pk, CBlk pb, uint32_t pat, uint32_t plen) {
    c->op = op;
    c->n0 = n0;
    c->n1 = n1;
    c->n2 = n2;
    c->pk = pk;
    c->pb = pb;
    c->pat = pat;
    c->plen = plen;
}
UKL_INLINE void sv_cmp_copy(UKL_PRIVATE SvCmp* d, UKL_PRIVATE const SvCmp* s) { sv_cmp_set(d, s->op, s->n0, s->n1, s->n2, s->pk, s->pb, s->pat, s->plen); }
UKL_INLINE uint32_t sv_pre_len(UKL_PRIVATE const SvCmp* c) { return c->pk == SV_PRE_NO ? 0u : c->pk == SV_PRE_ZERO ? 1u : c->plen; }
UKL_INLINE uint32_t sv_pre_byte(UKL_PRIVATE const SvCmp* c, uint32_t k) { return c->pk == SV_PRE_ZERO ? 0x30u : (uint32_t)c->pb[c->pat + k]; }
UKL_INLINE bool sv_pre_same(UKL_PRIVATE const SvCmp* a, UKL_PRIVATE const SvCmp* b) {
    if (sv_pre_len(a) != sv_pre_len(b)) return false;
    for (uint32_t k = 0u; k < sv_pre_len(a); k++)
        if (sv_pre_byte(a, k) != sv_pre_byte(b, k)) return false;
    return true;
}
UKL_INLINE bool sv_tuple_same(UKL_PRIVATE const SvCmp* a, UKL_PRIVATE const SvCmp* b) { return a->n0 == b->n0 && a->n1 == b->n1 && a->n2 == b->n2; }
// `>=0.0.0` (ANY), and the null set `<0.0.0-0`.
UKL_INLINE bool sv_is_minimum(UKL_PRIVATE const SvCmp* c) { return c->op == SV_GTE && c->n0 == 0u && c->n1 == 0u && c->n2 == 0u && c->pk == SV_PRE_NO; }
UKL_INLINE bool sv_is_null(UKL_PRIVATE const SvCmp* c) {
    return c->op == SV_LT && c->n0 == 0u && c->n1 == 0u && c->n2 == 0u && sv_pre_len(c) == 1u && sv_pre_byte(c, 0u) == 0x30u;
}

// An alternative's comparators, read one at a time: a token's (at most two) in `c0`, `c1`; `ok` 0 for a token outside
// the grammar.
typedef struct SvRd {
    uint32_t i, hi, k, n, ok;
    SvCmp c0, c1;
} SvRd;

// A comparator added (`v`: its version written with a `v`): none for `>=0.0.0`, which is ANY; a failure for a number
// past `SV_MAX_SAFE` or a version text past `SV_MAX_LENGTH`.
UKL_LARGE void sv_put(UKL_PRIVATE SvRd* r, Ft t, uint32_t op, SvNum a, SvNum b, SvNum c, uint32_t pk, uint32_t pat, uint32_t plen, uint32_t v) {
    if (op == SV_GTE && v == 0u && pk == SV_PRE_NO && a.v == 0u && b.v == 0u && c.v == 0u) return;
    uint32_t pre_len = pk == SV_PRE_NO ? 0u : pk == SV_PRE_ZERO ? 2u : 1u + plen;
    if (a.v > SV_MAX_SAFE || b.v > SV_MAX_SAFE || c.v > SV_MAX_SAFE || v + a.len + b.len + c.len + 2u + pre_len > SV_MAX_LENGTH) {
        r->ok = 0u;
        return;
    }
    if (r->n == 0u) sv_cmp_set(&r->c0, op, a.v, b.v, c.v, pk, t.b, t.at + pat, plen);
    else sv_cmp_set(&r->c1, op, a.v, b.v, c.v, pk, t.b, t.at + pat, plen);
    r->n++;
}
UKL_INLINE void sv_put_up(UKL_PRIVATE SvRd* r, Ft t, uint32_t op, SvNum a, SvNum b, SvNum c) { sv_put(r, t, op, a, b, c, SV_PRE_ZERO, 0u, 0u, 0u); }
UKL_INLINE void sv_put_low(UKL_PRIVATE SvRd* r, Ft t, uint32_t op, SvNum a, SvNum b, SvNum c) { sv_put(r, t, op, a, b, c, SV_PRE_NO, 0u, 0u, 0u); }

// A partial version: which of its three parts are numbers (`have`'s bits; the rest missing, `x`, `X` or `*`), them,
// its prerelease, and whether it was written with a `v`.
typedef struct SvPart {
    uint32_t have, v, pk, pat, plen, l0, l1, l2;
    uint64_t n0, n1, n2;
} SvPart;
UKL_INLINE SvNum sv_part(UKL_PRIVATE const SvPart* p, uint32_t k) {
    return k == 0u ? sv_num(p->n0, p->l0) : k == 1u ? sv_num(p->n1, p->l1) : sv_num(p->n2, p->l2);
}

// Identifiers `[0-9A-Za-z-]+` apart by dots from `i` (a prerelease's: an all-digit one without a leading zero): their
// end, at a byte that is not one of theirs (NONE: none there).
UKL_INLINE uint32_t sv_ids(Ft t, uint32_t i, uint32_t hi, bool pre) {
    for (;;) {
        uint32_t a = i;
        bool digits = true;
        while (i < hi && sv_id_byte(ft_byte(t, i))) {
            digits = digits && sv_digit(ft_byte(t, i));
            i++;
        }
        if (i == a || (pre && digits && i - a > 1u && ft_byte(t, a) == 0x30u)) return NONE;
        if (i >= hi || ft_byte(t, i) != 0x2Eu) return i;
        i++;
    }
}

// `'v'? partial` over the whole of `i..hi`.
UKL_INLINE bool sv_partial(Ft t, uint32_t i, uint32_t hi, UKL_PRIVATE SvPart* p) {
    p->have = 0u;
    p->v = 0u;
    p->pk = SV_PRE_NO;
    p->pat = 0u;
    p->plen = 0u;
    p->n0 = 0u;
    p->n1 = 0u;
    p->n2 = 0u;
    p->l0 = 1u;
    p->l1 = 1u;
    p->l2 = 1u;
    if (i < hi && ft_byte(t, i) == 0x76u) {
        p->v = 1u;
        i++;
    }
    for (uint32_t k = 0u; k < 3u; k++) {
        if (k > 0u) {
            if (i >= hi || ft_byte(t, i) != 0x2Eu) break;
            i++;
        }
        uint32_t c = i < hi ? ft_byte(t, i) : 0u;
        if (c == 0x78u || c == 0x58u || c == 0x2Au) {
            i++;
        } else if (sv_digit(c)) {
            uint32_t a = i, len = 0u;
            uint64_t v = 0u;
            while (i < hi && sv_digit(ft_byte(t, i))) {
                v = v * 10u + (ft_byte(t, i) - 0x30u);
                if (v > SV_MAX_SAFE + 1u) v = SV_MAX_SAFE + 1u;
                len++;
                i++;
            }
            if (len > 1u && ft_byte(t, a) == 0x30u) return false;
            p->have |= 1u << k;
            if (k == 0u) {
                p->n0 = v;
                p->l0 = len;
            } else if (k == 1u) {
                p->n1 = v;
                p->l1 = len;
            } else {
                p->n2 = v;
                p->l2 = len;
            }
        } else {
            return false;
        }
        if (k == 2u && i < hi && ft_byte(t, i) == 0x2Du) {
            uint32_t a = i + 1u;
            i = sv_ids(t, a, hi, true);
            if (i == NONE) return false;
            p->pk = SV_PRE_AT;
            p->pat = a;
            p->plen = i - a;
        }
    }
    if (i < hi && ft_byte(t, i) == 0x2Bu) {
        i = sv_ids(t, i + 1u, hi, false);
        if (i == NONE) return false;
    }
    return i == hi;
}

// The operator a token `i..hi` starts with; `*v`: where its version starts.
UKL_INLINE uint32_t sv_op(Ft t, uint32_t i, uint32_t hi, UKL_PRIVATE uint32_t* v) {
    uint32_t c = i < hi ? ft_byte(t, i) : 0u, d = i + 1u < hi ? ft_byte(t, i + 1u) : 0u;
    *v = i + 1u;
    if (c == 0x5Eu) return SV_CARET;
    if (c == 0x7Eu) {
        if (d == 0x3Eu) *v = i + 2u;
        return SV_TILDE;
    }
    if ((c == 0x3Cu || c == 0x3Eu) && d == 0x3Du) {
        *v = i + 2u;
        return c == 0x3Cu ? SV_LTE : SV_GTE;
    }
    if (c == 0x3Cu) return SV_LT;
    if (c == 0x3Eu) return SV_GT;
    if (c == 0x3Du) return SV_EQ;
    *v = i;
    return SV_EQ;
}

// A token's comparators: `op` over the partial version `p`.
UKL_INLINE void sv_token(UKL_PRIVATE SvRd* r, Ft t, uint32_t op, UKL_PRIVATE const SvPart* p) {
    SvNum z = sv_num(0u, 1u), a = sv_part(p, 0u), b = sv_part(p, 1u), c = sv_part(p, 2u);
    uint32_t h = p->have;
    if (op == SV_CARET || op == SV_TILDE) {
        // Caret: up to the bump of its first nonzero part; tilde: up to the next minor (the next major without one).
        if ((h & 1u) == 0u) return;
        if ((h & 2u) == 0u) {
            sv_put_low(r, t, SV_GTE, a, z, z);
            sv_put_up(r, t, SV_LT, sv_succ(a), z, z);
            return;
        }
        if ((h & 4u) == 0u) {
            sv_put_low(r, t, SV_GTE, a, b, z);
            if (op == SV_CARET && a.v != 0u) sv_put_up(r, t, SV_LT, sv_succ(a), z, z);
            else sv_put_up(r, t, SV_LT, a, sv_succ(b), z);
            return;
        }
        sv_put(r, t, SV_GTE, a, b, c, p->pk, p->pat, p->plen, 0u);
        if (op == SV_TILDE || (a.v == 0u && b.v != 0u)) sv_put_up(r, t, SV_LT, a, sv_succ(b), z);
        else if (a.v != 0u) sv_put_up(r, t, SV_LT, sv_succ(a), z, z);
        else sv_put_up(r, t, SV_LT, a, b, sv_succ(c));
        return;
    }
    if (h == 7u) {
        sv_put(r, t, op, a, b, c, p->pk, p->pat, p->plen, p->v);
    } else if (((h & 1u) == 0u && (h & 2u) != 0u) || ((h & 2u) == 0u && (h & 4u) != 0u)) {
        // `x.1`, `1.x.2`: no version.
        r->ok = 0u;
    } else if ((h & 1u) == 0u) {
        // `*`: ANY; nothing is past or before it.
        if (op == SV_GT || op == SV_LT) sv_put_up(r, t, SV_LT, z, z, z);
    } else {
        // `1`, `1.2`: the versions from `lo` up to before `up`.
        bool minor = (h & 2u) != 0u;
        SvNum lb = minor ? b : z, ub = minor ? sv_succ(b) : z, ua = minor ? a : sv_succ(a);
        if (op == SV_EQ) {
            sv_put_low(r, t, SV_GTE, a, lb, z);
            sv_put_up(r, t, SV_LT, ua, ub, z);
        } else if (op == SV_GT) {
            sv_put_low(r, t, SV_GTE, ua, ub, z);
        } else if (op == SV_LTE) {
            sv_put_up(r, t, SV_LT, ua, ub, z);
        } else if (op == SV_LT) {
            sv_put_up(r, t, SV_LT, a, lb, z);
        } else {
            sv_put_low(r, t, SV_GTE, a, lb, z);
        }
    }
}

// `X - Y` as the whole alternative `lo..hi`, if it is one (its comparators then in `r`): from `X` (a partial one's
// first version) up to `Y` (a partial one's next, not taken).
UKL_INLINE bool sv_hyphen(UKL_PRIVATE SvRd* r, Ft t, uint32_t lo, uint32_t hi) {
    uint32_t xe = sv_token_end(t, lo, hi), m = sv_skip_ws(t, xe, hi), me = sv_token_end(t, m, hi), ys = sv_skip_ws(t, me, hi);
    if (m == xe || me != m + 1u || ft_byte(t, m) != 0x2Du || ys == me || sv_token_end(t, ys, hi) != hi) return false;
    SvPart x, y;
    if (!sv_partial(t, lo, xe, &x) || !sv_partial(t, ys, hi, &y)) {
        r->ok = 0u;
        return true;
    }
    SvNum z = sv_num(0u, 1u), x0 = sv_part(&x, 0u), x1 = sv_part(&x, 1u), y0 = sv_part(&y, 0u), y1 = sv_part(&y, 1u);
    if ((x.have & 3u) == 1u) sv_put_low(r, t, SV_GTE, x0, z, z);
    else if (x.have == 3u) sv_put_low(r, t, SV_GTE, x0, x1, z);
    else if (x.have == 7u) sv_put(r, t, SV_GTE, x0, x1, sv_part(&x, 2u), x.pk, x.pat, x.plen, x.v);
    if ((y.have & 3u) == 1u) sv_put_up(r, t, SV_LT, sv_succ(y0), z, z);
    else if (y.have == 3u) sv_put_up(r, t, SV_LT, y0, sv_succ(y1), z);
    else if (y.have == 7u) sv_put(r, t, SV_LTE, y0, y1, sv_part(&y, 2u), y.pk, y.pat, y.plen, y.v);
    return true;
}

UKL_INLINE void sv_reader(UKL_PRIVATE SvRd* r, Ft t, uint32_t lo, uint32_t hi) {
    r->hi = hi;
    r->k = 0u;
    r->n = 0u;
    r->ok = 1u;
    r->i = sv_hyphen(r, t, lo, hi) ? hi : lo;
}
// A reader of the one comparator `<0.0.0-0` (`null`) or `>=0.0.0`.
UKL_INLINE void sv_reader_one(UKL_PRIVATE SvRd* r, bool null, CBlk b) {
    r->i = 0u;
    r->hi = 0u;
    r->k = 0u;
    r->n = 1u;
    r->ok = 1u;
    sv_cmp_set(&r->c0, null ? SV_LT : SV_GTE, 0u, 0u, 0u, null ? SV_PRE_ZERO : SV_PRE_NO, b, 0u, 0u);
}
// The next comparator into `*out` (1), none left (0), or one outside the grammar (2).
UKL_LARGE uint32_t sv_next(UKL_PRIVATE SvRd* r, Ft t, UKL_PRIVATE SvCmp* out) {
    for (;;) {
        if (r->ok == 0u) {
            r->ok = 1u;
            r->n = 0u;
            r->i = r->hi;
            return 2u;
        }
        if (r->k < r->n) {
            if (r->k == 0u) sv_cmp_copy(out, &r->c0);
            else sv_cmp_copy(out, &r->c1);
            r->k++;
            return 1u;
        }
        if (r->i >= r->hi) return 0u;
        // A token; an operator alone takes the next one as its version.
        uint32_t e = sv_token_end(t, r->i, r->hi), v = 0u;
        uint32_t op = sv_op(t, r->i, e, &v);
        if (v == e && e < r->hi) {
            v = sv_skip_ws(t, e, r->hi);
            e = sv_token_end(t, v, r->hi);
        }
        r->n = 0u;
        r->k = 0u;
        SvPart p;
        if (v < e && sv_partial(t, v, e, &p)) sv_token(r, t, op, &p);
        else r->ok = 0u;
        r->i = sv_skip_ws(t, e, r->hi);
    }
}

// An alternative: its bytes `lo..hi`, trimmed; whether it parses, is the null set, is ANY.
typedef struct SvAlt {
    uint32_t lo, hi, ok, null, any;
} SvAlt;
// The alternative from `at`; `*next`: where the next starts (past the text's end for the last).
UKL_LARGE SvAlt sv_alt(Ft t, uint32_t at, UKL_PRIVATE uint32_t* next) {
    uint32_t e = at;
    while (e < t.len && !(ft_byte(t, e) == 0x7Cu && e + 1u < t.len && ft_byte(t, e + 1u) == 0x7Cu)) e++;
    *next = e + 2u;
    SvAlt x;
    x.lo = sv_skip_ws(t, at, e);
    x.hi = x.lo;
    for (uint32_t i = x.lo; i < e;) {
        uint32_t j = sv_token_end(t, i, e);
        if (j > i) x.hi = j;
        i = sv_skip_ws(t, j, e);
    }
    x.ok = 1u;
    x.null = 0u;
    x.any = 1u;
    SvRd r;
    SvCmp c;
    sv_cmp_set(&c, SV_EQ, 0u, 0u, 0u, SV_PRE_NO, t.b, 0u, 0u);
    sv_reader(&r, t, x.lo, x.hi);
    for (uint32_t s = sv_next(&r, t, &c); s != 0u; s = sv_next(&r, t, &c)) {
        if (s == 2u) {
            x.ok = 0u;
            break;
        }
        x.any = 0u;
        if (sv_is_null(&c)) x.null = 1u;
    }
    return x;
}
// Its comparators as `subset` reads them: the null set alone, `>=0.0.0` for ANY.
UKL_LARGE void sv_each(UKL_PRIVATE SvRd* r, Ft t, SvAlt x) {
    if (x.null != 0u || x.any != 0u) sv_reader_one(r, x.null != 0u, t.b);
    else sv_reader(r, t, x.lo, x.hi);
}
// Whether `x` of `t` and `y` of `u` have the same tokens, their build metadata aside.
UKL_INLINE bool sv_same(Ft t, SvAlt x, Ft u, SvAlt y) {
    uint32_t i = x.lo, j = y.lo;
    for (;;) {
        uint32_t e = sv_token_end(t, i, x.hi), f = sv_token_end(u, j, y.hi), ev = i, fv = j;
        while (ev < e && ft_byte(t, ev) != 0x2Bu) ev++;
        while (fv < f && ft_byte(u, fv) != 0x2Bu) fv++;
        if (ev - i != fv - j) return false;
        for (uint32_t k = 0u; k < ev - i; k++)
            if (ft_byte(t, i + k) != ft_byte(u, j + k)) return false;
        if (e == x.hi || f == y.hi) return e == x.hi && f == y.hi;
        i = sv_skip_ws(t, e, x.hi);
        j = sv_skip_ws(u, f, y.hi);
    }
}

// The bits of a numeric prerelease identifier's binary64 (they order as its values: all are positive).
UKL_INLINE uint64_t sv_id_f64(UKL_PRIVATE const SvCmp* c, uint32_t a, uint32_t b) {
    uint64_t bits = 0u;
    if (c->pk == SV_PRE_AT) fl_parse(ft_of(c->pb, c->pat + a, b - a), &bits);
    return bits;
}
// `SemVer.comparePre`: no prerelease ranks above any; identifiers in turn, numbers (as JS numbers) below the rest,
// which compare as text.
UKL_INLINE int32_t sv_compare_pre(UKL_PRIVATE const SvCmp* a, UKL_PRIVATE const SvCmp* b) {
    uint32_t la = sv_pre_len(a), lb = sv_pre_len(b);
    if (la != 0u && lb == 0u) return -1;
    if (la == 0u && lb != 0u) return 1;
    if (la == 0u) return 0;
    uint32_t i = 0u, j = 0u;
    for (;;) {
        if (i > la && j > lb) return 0;
        if (j > lb) return 1;
        if (i > la) return -1;
        uint32_t ie = i, je = j;
        bool na = true, nb = true;
        while (ie < la && sv_pre_byte(a, ie) != 0x2Eu) {
            na = na && sv_digit(sv_pre_byte(a, ie));
            ie++;
        }
        while (je < lb && sv_pre_byte(b, je) != 0x2Eu) {
            nb = nb && sv_digit(sv_pre_byte(b, je));
            je++;
        }
        int32_t o = 0;
        for (uint32_t k = 0u; o == 0 && i + k < ie && j + k < je; k++)
            o = sv_pre_byte(a, i + k) < sv_pre_byte(b, j + k) ? -1 : sv_pre_byte(a, i + k) > sv_pre_byte(b, j + k) ? 1 : 0;
        if (o == 0) o = ie - i < je - j ? -1 : ie - i > je - j ? 1 : 0;
        if (o == 0) {
            i = ie + 1u;
            j = je + 1u;
            continue;
        }
        if (na && nb) {
            uint64_t x = sv_id_f64(a, i, ie), y = sv_id_f64(b, j, je);
            return x < y ? -1 : x > y ? 1 : 0;
        }
        return na ? -1 : nb ? 1 : o;
    }
}
// `SemVer.compare`.
UKL_INLINE int32_t sv_compare(UKL_PRIVATE const SvCmp* a, UKL_PRIVATE const SvCmp* b) {
    if (a->n0 != b->n0) return a->n0 < b->n0 ? -1 : 1;
    if (a->n1 != b->n1) return a->n1 < b->n1 ? -1 : 1;
    if (a->n2 != b->n2) return a->n2 < b->n2 ? -1 : 1;
    return sv_compare_pre(a, b);
}
// `Comparator.test(v)`: the operator alone.
UKL_INLINE bool sv_test(UKL_PRIVATE const SvCmp* c, UKL_PRIVATE const SvCmp* v) {
    int32_t o = sv_compare(v, c);
    return c->op == SV_EQ ? o == 0 : c->op == SV_GT ? o > 0 : c->op == SV_GTE ? o >= 0 : c->op == SV_LT ? o < 0 : o <= 0;
}
// `satisfies(v, c)`: `c` alone (ANY for `>=0.0.0`), and a prerelease `v` only beside a prerelease of its tuple.
UKL_INLINE bool sv_satisfies(UKL_PRIVATE const SvCmp* v, UKL_PRIVATE const SvCmp* c) {
    bool pre = v->pk != SV_PRE_NO;
    if (sv_is_minimum(c)) return !pre;
    return sv_test(c, v) && (!pre || (c->pk != SV_PRE_NO && sv_tuple_same(c, v)));
}
// Whether `b` is the tighter of two lower bounds (`low`) or two upper ones: `>` over `>=` on a tie, `<` over `<=`.
UKL_INLINE bool sv_tighter(UKL_PRIVATE const SvCmp* a, UKL_PRIVATE const SvCmp* b, bool low) {
    int32_t o = sv_compare(a, b);
    if (o == 0) return low ? b->op == SV_GT && a->op == SV_GTE : b->op == SV_LT && a->op == SV_LTE;
    return low ? o < 0 : o > 0;
}

// `simpleSubset(x, y)`: 1 or 0, or 2 where `x` holds no version.
UKL_LARGE uint32_t sv_simple_subset(Ft t, SvAlt x, Ft u, SvAlt y) {
    if ((x.null == 0u && y.null == 0u && sv_same(t, x, u, y)) || (x.any != 0u && y.any != 0u)) return 1u;
    SvRd r;
    SvCmp c, eq, gt, lt;
    sv_cmp_set(&c, SV_EQ, 0u, 0u, 0u, SV_PRE_NO, t.b, 0u, 0u);
    sv_cmp_copy(&eq, &c);
    sv_cmp_copy(&gt, &c);
    sv_cmp_copy(&lt, &c);
    bool has_eq = false, has_g = false, has_l = false;
    sv_each(&r, t, x);
    while (sv_next(&r, t, &c) == 1u) {
        if ((c.op == SV_GT || c.op == SV_GTE) && (!has_g || sv_tighter(&gt, &c, true))) {
            sv_cmp_copy(&gt, &c);
            has_g = true;
        } else if ((c.op == SV_LT || c.op == SV_LTE) && (!has_l || sv_tighter(&lt, &c, false))) {
            sv_cmp_copy(&lt, &c);
            has_l = true;
        } else if (c.op == SV_EQ) {
            // A second `=` of another version.
            if (has_eq && (!sv_tuple_same(&eq, &c) || !sv_pre_same(&eq, &c))) return 2u;
            sv_cmp_copy(&eq, &c);
            has_eq = true;
        }
    }
    int32_t gtlt = 2;
    if (has_g && has_l) {
        gtlt = sv_compare(&gt, &lt);
        if (gtlt > 0 || (gtlt == 0 && (gt.op != SV_GTE || lt.op != SV_LTE))) return 2u;
    }
    if (has_eq) {
        if ((has_g && !sv_satisfies(&eq, &gt)) || (has_l && !sv_satisfies(&eq, &lt))) return 2u;
        sv_each(&r, u, y);
        while (sv_next(&r, u, &c) == 1u)
            if (!sv_satisfies(&eq, &c)) return 0u;
        return 1u;
    }
    // A prerelease bound needs a dom comparator with a prerelease on its tuple; `<x.y.z-0` is exempt, being `<x.y.z`.
    bool need_g = has_g && gt.pk != SV_PRE_NO;
    bool lt_zero = has_l && lt.op == SV_LT && sv_pre_len(&lt) == 1u && sv_pre_byte(&lt, 0u) == 0x30u;
    bool need_l = has_l && lt.pk != SV_PRE_NO && !lt_zero;
    bool dom_g = false, dom_l = false;
    sv_each(&r, u, y);
    while (sv_next(&r, u, &c) == 1u) {
        bool c_g = c.op == SV_GT || c.op == SV_GTE, c_l = c.op == SV_LT || c.op == SV_LTE;
        dom_g = dom_g || c_g;
        dom_l = dom_l || c_l;
        if (has_g) {
            if (need_g && c.pk != SV_PRE_NO && sv_tuple_same(&c, &gt)) need_g = false;
            if ((c_g && sv_tighter(&gt, &c, true)) || (!c_g && gt.op == SV_GTE && !sv_test(&c, &gt))) return 0u;
        }
        if (has_l) {
            if (need_l && c.pk != SV_PRE_NO && sv_tuple_same(&c, &lt)) need_l = false;
            if ((c_l && sv_tighter(&lt, &c, false)) || (!c_l && lt.op == SV_LTE && !sv_test(&c, &lt))) return 0u;
        }
        if (c.op == SV_EQ && (has_g || has_l) && gtlt != 0) return 0u;
    }
    // A one-sided sub is not inside a dom bounded on the other side.
    if ((has_g && dom_l && !has_l) || (has_l && dom_g && !has_g)) return 0u;
    return !need_g && !need_l ? 1u : 0u;
}

// A range's alternatives as `new Range` keeps them: all; or, of more than one, the first where all are null sets,
// else the first ANY where more than one are not null sets, else those not null sets.
typedef struct SvRange {
    uint32_t ok, n, all_null, not_null, first_any;
} SvRange;
UKL_LARGE SvRange sv_range(Ft t) {
    SvRange g;
    g.ok = 1u;
    g.n = 0u;
    g.all_null = 1u;
    g.not_null = 0u;
    g.first_any = NONE;
    for (uint32_t at = 0u, next = 0u; at <= t.len; at = next) {
        SvAlt x = sv_alt(t, at, &next);
        if (x.ok == 0u) {
            g.ok = 0u;
            return g;
        }
        if (x.null == 0u) {
            g.all_null = 0u;
            g.not_null++;
        }
        if (x.any != 0u && g.first_any == NONE) g.first_any = g.n;
        g.n++;
    }
    return g;
}
UKL_INLINE bool sv_keeps(SvRange g, uint32_t i, SvAlt x) {
    if (g.n == 1u) return true;
    if (g.all_null != 0u) return i == 0u;
    if (g.not_null > 1u && g.first_any != NONE) return i == g.first_any;
    return x.null == 0u;
}

// node-semver's `validRange(t)`: whether `t` parses.
UKL_LARGE bool fn_semver_valid(Ft t) { return sv_range(t).ok != 0u; }
// node-semver's `subset(t, u)`: 1 where every version `t` admits `u` admits too, else 0; 2 where either does not parse.
UKL_RARE uint32_t fn_semver_subset(Ft t, Ft u) {
    SvRange gs = sv_range(t), gd = sv_range(u);
    if (gs.ok == 0u || gd.ok == 0u) return 2u;
    bool saw_non_null = false;
    uint32_t i = 0u;
    for (uint32_t at = 0u, next = 0u; at <= t.len; at = next) {
        SvAlt x = sv_alt(t, at, &next);
        if (sv_keeps(gs, i, x)) {
            bool found = false;
            uint32_t j = 0u;
            for (uint32_t bt = 0u, bnext = 0u; !found && bt <= u.len; bt = bnext) {
                SvAlt y = sv_alt(u, bt, &bnext);
                if (sv_keeps(gd, j, y)) {
                    uint32_t s = sv_simple_subset(t, x, u, y);
                    saw_non_null = saw_non_null || s != 2u;
                    found = s == 1u;
                }
                j++;
            }
            if (!found && saw_non_null) return 0u;
        }
        i++;
    }
    return 1u;
}

// ---- the call --------------------------------------------------------------------------------------------------------

// Function `f` of `a` (its signature's kinds, in order): its answer (`FN_NONE`, `FN_NUM` with `*num`, `FN_TEXT` made
// into `o`), the twin's `call`.
UKL_LARGE uint32_t fn_call(uint32_t f, UKL_PRIVATE const Fa* a, UKL_PRIVATE Fo* o, UKL_PRIVATE int64_t* num) {
    int64_t n0 = a[0].n, n1 = a[1].n, n2 = a[2].n;
    Ft t0 = a[0].t, t1 = a[1].t, t2 = a[2].t;
    uint64_t fb = 0u;
    uint32_t x = 0u, y = 0u;
    switch (f) {
    case FN_ADD: return fn_add(n0, n1, num) ? FN_NUM : FN_NONE;
    case FN_SUB: return fn_sub(n0, n1, num) ? FN_NUM : FN_NONE;
    case FN_MUL: return fn_mul(n0, n1, num) ? FN_NUM : FN_NONE;
    case FN_DIV:
        if (n1 == 0 || (n0 == FN_I64_MIN && n1 == -1)) return FN_NONE;
        *num = n0 / n1;
        return FN_NUM;
    case FN_MOD:
        if (n1 == 0 || (n0 == FN_I64_MIN && n1 == -1)) return FN_NONE;
        *num = n0 % n1;
        return FN_NUM;
    case FN_MAX: *num = n0 > n1 ? n0 : n1; return FN_NUM;
    case FN_MIN: *num = n0 < n1 ? n0 : n1; return FN_NUM;
    case FN_FLAT_BIN: *num = fn_flat_bin(t0, n1, n2); return FN_NUM;
    case FN_PLACE: {
        // `located::place`: -2 - (path × 2^32 + line), -1 (unset) where it has none.
        int64_t sc = (int64_t)1 << 32, p = 0, r = 0, v = 0;
        bool ok = n1 >= 0 && n1 < sc && fn_mul(n0, sc, &p) && fn_add(p, n1, &r) && fn_sub(-2, r, &v);
        *num = ok ? v : -1;
        return FN_NUM;
    }
    case FN_PLACE_PATH:
    case FN_PLACE_LINE: {
        int64_t v = 0, sc = (int64_t)1 << 32;
        if (!fn_sub(-2, n0, &v)) return FN_NONE;
        *num = f == FN_PLACE_PATH ? v / sc : v - v / sc * sc;
        return FN_NUM;
    }
    case FN_STRLEN: *num = (int64_t)ft_chars(t0); return FN_NUM;
    case FN_STR_CMP: {
        uint32_t m = t0.len < t1.len ? t0.len : t1.len;
        *num = t0.len < t1.len ? -1 : t0.len > t1.len ? 1 : 0;
        for (uint32_t i = 0u; i < m; i++)
            if (ft_byte(t0, i) != ft_byte(t1, i)) {
                *num = ft_byte(t0, i) < ft_byte(t1, i) ? -1 : 1;
                break;
            }
        return FN_NUM;
    }
    case FN_TO_NUMBER: return fn_to_number(t0, num) ? FN_NUM : FN_NONE;
    case FN_SQL_INSTR:
        x = ft_find(t0, t1, 0u);
        *num = x == NONE ? 0 : (int64_t)ft_chars(ft_cut(t0, 0u, x)) + 1;
        return FN_NUM;
    case FN_SQL_CAST_INT: *num = fn_cast_int(t0); return FN_NUM;
    case FN_SQL_CHAR: {
        bool ok = n0 >= 0 && n0 <= 0x10FFFF && !(n0 >= 0xD800 && n0 <= 0xDFFF);
        fo_char(o, ok ? (uint32_t)n0 : 0xFFFDu);
        return FN_TEXT;
    }
    case FN_SQL_LIKE: *num = fn_like(t1, t0) ? 1 : 0; return FN_NUM;
    case FN_TO_STRING: fo_dec(o, n0, 0u); return FN_TEXT;
    case FN_ZERO_PAD: fo_dec(o, n0, n1 < 0 ? 0u : n1 > 64 ? 64u : (uint32_t)n1); return FN_TEXT;
    case FN_QNAME:
        fo_text(o, t0);
        fo_byte(o, '#');
        fo_text(o, t1);
        return FN_TEXT;
    case FN_PKG_UP: fo_text(o, fn_pkg_up(t0, n1)); return FN_TEXT;
    case FN_HEAD:
        x = ft_first(t0, '.');
        fo_text(o, ft_cut(t0, 0u, x == NONE ? t0.len : x));
        return FN_TEXT;
    case FN_DIR:
        x = ft_last(t0, '/');
        fo_text(o, ft_cut(t0, 0u, x == NONE ? 0u : x));
        return FN_TEXT;
    case FN_JOIN: fn_join(t0, t1, o); return FN_TEXT;
    case FN_GLOB_SUB: fn_glob_sub(t0, t1, t2, o); return FN_TEXT;
    case FN_PACKAGE_OF: fo_text(o, t0); return FN_TEXT;
    case FN_SLICE: fo_text(o, fn_slice(t0, n1, n2)); return FN_TEXT;
    case FN_JSON_STR: fn_json_str(t0, o); return FN_TEXT;
    case FN_SHELL_UNQUOTE: fn_shell_unquote(t0, o); return FN_TEXT;
    case FN_ASCII_LOWER:
        for (uint32_t i = 0u; i < t0.len; i++) fo_byte(o, fn_lower(ft_byte(t0, i)));
        return FN_TEXT;
    case FN_SQL_UPPER:
        for (uint32_t i = 0u; i < t0.len; i++) fo_byte(o, ft_byte(t0, i) - 'a' < 26u ? ft_byte(t0, i) - 32u : ft_byte(t0, i));
        return FN_TEXT;
    case FN_STR_CONCAT:
        fo_text(o, t0);
        fo_text(o, t1);
        return FN_TEXT;
    case FN_STR_BETWEEN:
        if (t0.len < t1.len + t2.len || !ft_has_at(t0, 0u, t1) || !ft_has_at(t0, t0.len - t2.len, t2)) return FN_NONE;
        fo_text(o, ft_cut(t0, t1.len, t0.len - t2.len));
        return FN_TEXT;
    case FN_SQL_SUBSTR:
    case FN_SQL_SUBSTR2:
        fn_substr_range(ft_chars(t0), n1, f == FN_SQL_SUBSTR, n2, &x, &y);
        fo_text(o, fn_chars_range(t0, x, y));
        return FN_TEXT;
    case FN_SQL_SUBSTR_BYTES:
        if (t0.len == 0u) return FN_NONE;
        fn_substr_range(t0.len, n1, true, n2, &x, &y);
        fn_bytes_text(t0, x, y, o);
        return FN_TEXT;
    case FN_SQL_TRIM: fo_text(o, fn_trim_set(t0, true, t0, true, true)); return FN_TEXT;
    case FN_SQL_TRIM2: fo_text(o, fn_trim_set(t0, false, t1, true, true)); return FN_TEXT;
    case FN_SQL_LTRIM: fo_text(o, fn_trim_set(t0, true, t0, true, false)); return FN_TEXT;
    case FN_SQL_LTRIM2: fo_text(o, fn_trim_set(t0, false, t1, true, false)); return FN_TEXT;
    case FN_SQL_RTRIM2: fo_text(o, fn_trim_set(t0, false, t1, false, true)); return FN_TEXT;
    case FN_SQL_REPLACE: fn_replace(t0, t1, t2, o); return FN_TEXT;
    case FN_SUBSTR:
        fn_substr_range(ft_chars(t0), fn_sat_add(n1, 1), true, n2, &x, &y);
        fo_text(o, fn_chars_range(t0, x, y));
        return FN_TEXT;
    case FN_TO_FLOAT:
        if (!fl_parse(ft_trim(t0, false), &fb)) return FN_NONE;
        *num = fl_key(fb);
        return FN_NUM;
    case FN_FLOAT_ADD:
    case FN_FLOAT_SUB: {
        uint64_t b1 = fl_of(n1);
        if (!fl_add(fl_of(n0), f == FN_FLOAT_SUB ? b1 ^ FL_SIGN : b1, &fb)) return FN_NONE;
        *num = fl_key(fb);
        return FN_NUM;
    }
    case FN_FLOAT_MUL:
        if (!fl_mul(fl_of(n0), fl_of(n1), &fb)) return FN_NONE;
        *num = fl_key(fb);
        return FN_NUM;
    case FN_FLOAT_DIV:
        if (!fl_div(fl_of(n0), fl_of(n1), &fb)) return FN_NONE;
        *num = fl_key(fb);
        return FN_NUM;
    case FN_FLOAT_STR: fl_display(fl_of(n0), o); return FN_TEXT;
    case FN_SHA256: fn_sha256(t0, o); return FN_TEXT;
    case FN_LOWER: uc_lower(t0, o); return FN_TEXT;
    case FN_CONVERT: fn_convert(t0, t1, t2, o); return FN_TEXT;
    case FN_NFKC: fn_nfkc(t0, o); return FN_TEXT;
    case FN_PY_REPR: fn_py_repr(t0, o); return FN_TEXT;
    case FN_ED25519_OK: *num = fn_ed25519_ok(t0, t1, t2) ? 1 : 0; return FN_NUM;
    case FN_SEMVER_VALID: *num = fn_semver_valid(t0) ? 1 : 0; return FN_NUM;
    case FN_SEMVER_SUBSET:
        x = fn_semver_subset(t0, t1);
        if (x == 2u) return FN_NONE;
        *num = (int64_t)x;
        return FN_NUM;
    case FN_TO_PRECISION:
        if (n1 < 1 || n1 > 100 || !fl_parse(ft_trim(t0, false), &fb)) return FN_NONE;
        if ((fb & ~FL_SIGN) == FL_INF) {
            if ((fb & FL_SIGN) != 0u) fo_byte(o, '-');
            fo_byte(o, 'I');
            fo_byte(o, 'n');
            fo_byte(o, 'f');
            fo_byte(o, 'i');
            fo_byte(o, 'n');
            fo_byte(o, 'i');
            fo_byte(o, 't');
            fo_byte(o, 'y');
        } else {
            fn_to_precision(fb, (uint32_t)n1, o);
        }
        return FN_TEXT;
    default: return FN_NONE;
    }
}
