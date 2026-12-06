// The regex functions over a compiled program (R13 T10): a search's reads (its groups' spans, a walk over a text's
// matches, a replacement's references) and the functions' call, the twin's `functions::rx` and `functions::call_rx`
// step for step. Apart from `rx.h` so that a kernel that only tests a pattern (K0) reads none of the function table.
#pragma once
#include <ukl/delta/fns.h>
#include <ukl/delta/rx.h>
#include <ukl/delta/rx_compile.h>

// Program `p`'s named groups (from byte `pa`): how many (`rx::named_count`).
UKL_INLINE uint32_t rx_named_count(CBlk p, uint64_t pa) { return U32(p, pa + 4u * (uint64_t)rx_header(p, pa, RX_P_NAMES_AT)); }

// The group of program `p`'s named group `k` (its place among the named, in the pattern's order; NONE: past them):
// `rx::named`.
UKL_INLINE uint32_t rx_named(CBlk p, uint64_t pa, uint32_t k) {
    if (k >= rx_named_count(p, pa)) return NONE;
    return U32(p, pa + 4u * ((uint64_t)rx_header(p, pa, RX_P_NAMES_AT) + 1u + k));
}

// Group `g`'s span in the last search's slots (`sc` from byte `sa`, at `rx_out_at`): false past the groups, or where it
// took no part (`rx::group_span`).
UKL_INLINE bool rx_group_span(CBlk p, uint64_t pa, CBlk sc, uint64_t sa, uint32_t g, UKL_PRIVATE uint32_t* a, UKL_PRIVATE uint32_t* b) {
    if (2u * (uint64_t)g >= (uint64_t)rx_header(p, pa, RX_P_SLOTS)) return false;
    uint64_t at = sa + 4u * ((uint64_t)rx_out_at(p, pa) + 2u * g);
    if (U32(sc, at) == NONE) return false;
    *a = U32(sc, at);
    *b = U32(sc, at + 4u);
    return true;
}

// The next of program `p`'s matches in the text's bytes `xa .. xa + xn` of `x` after the one that ended at `last`
// (NONE: none yet), its slots in the scratch (`rx_search`'s): its end, NONE where there is none. regex's iterators,
// each search from where the last match ended; an empty match where the last ended is passed over by a search a byte
// on (`rx::next_match`, its `Walk` the last end alone: a walk's next start is always it).
UKL_INLINE uint32_t rx_next_match(CBlk p, uint64_t pa, CBlk x, uint64_t xa, uint32_t xn, uint32_t last, Blk sc, uint64_t sa, UKL_PRIVATE uint64_t* work) {
    uint32_t at = last == NONE ? 0u : last;
    if (at > xn) return NONE;
    if (!rx_search(p, pa, x, xa, xn, at, false, sc, sa, work)) return NONE;
    uint64_t o = sa + 4u * (uint64_t)rx_out_at(p, pa);
    if (U32(sc, o) == U32(sc, o + 4u) && U32(sc, o + 4u) == last) {
        at++;
        if (at > xn) return NONE;
        if (!rx_search(p, pa, x, xa, xn, at, false, sc, sa, work)) return NONE;
    }
    return U32(sc, o + 4u);
}

// The Unicode scalars of bytes `from .. to` of the text at `xa` of `x` (a match's offsets, as `match_all` gives them):
// `rx::scalars`.
UKL_INLINE uint32_t rx_scalars(CBlk x, uint64_t xa, uint32_t from, uint32_t to) {
    uint32_t n = 0u;
    for (uint32_t i = from; i < to; i++) n += ((uint32_t)x[xa + i] & 0xC0u) != 0x80u ? 1u : 0u;
    return n;
}

// A text of `Ft` as `rx_group_of` reads one: its bytes as they are.
UKL_INLINE Text rx_text_of(Ft x) {
    Text t;
    t.s = x.b;
    t.at = x.at;
    t.end = x.at + x.len;
    t.esc = false;
    return t;
}

// A byte that may be in a capture reference's name: an ASCII letter or digit, or `_`.
UKL_INLINE bool rx_ref_byte(uint32_t b) { return (b - '0' < 10u) || ((b | 0x20u) - 'a' < 26u) || b == '_'; }

// A capture reference's name (bytes `a .. b` of `rep`) read as `usize::from_str` reads a number (a `+` first, then
// digits; past 64 bits none), its group in `*g` where it fits 32 bits (else NONE); false where it is no number
// (`rx::cap_number`).
UKL_INLINE bool rx_cap_number(Ft rep, uint32_t a, uint32_t b, UKL_PRIVATE uint32_t* g) {
    if (a < b && ft_byte(rep, a) == '+') a++;
    if (a >= b) return false;
    uint64_t v = 0u;
    bool over = false;
    for (uint32_t i = a; i < b; i++) {
        uint32_t d = ft_byte(rep, i) - '0';
        if (d >= 10u) return false;
        if (v > (0xFFFFFFFFFFFFFFFFull - d) / 10u) over = true;
        else v = v * 10u + d;
    }
    *g = over || v > 0xFFFFFFFFull ? NONE : (uint32_t)v;
    return !over;
}

// Replacement `rep` for the last search's match in `x` (its slots in `sc` from `sa`), its capture references read
// (`$$` a `$`; `$n`, `$name`, `${…}` a group's text, nothing where it took no part or there is none), into `o`:
// `rx::expand`, regex-automata's `interpolate::string`. A name is read against pattern `pat` (`rx_group_of`).
UKL_INLINE void rx_expand(CBlk p, uint64_t pa, Ft pat, Ft x, CBlk sc, uint64_t sa, Ft rep, UKL_PRIVATE Fo* o) {
    uint32_t r = 0u, n = rep.len;
    while (r < n) {
        uint32_t i = r;
        while (i < n && ft_byte(rep, i) != '$') i++;
        fo_text(o, ft_cut(rep, r, i));
        if (i >= n) return;
        r = i;
        if (r + 1u < n && ft_byte(rep, r + 1u) == '$') {
            fo_byte(o, '$');
            r += 2u;
            continue;
        }
        // The reference's name (bytes `na .. nb`) and where the text after it starts (`end`).
        uint32_t na = 0u, nb = 0u, end = NONE;
        if (r + 1u < n && ft_byte(rep, r + 1u) == '{') {
            uint32_t k = r + 2u;
            while (k < n && ft_byte(rep, k) != '}') k++;
            if (k < n && rxc_utf8_valid(rep.b, rep.at + r + 2u, k - (r + 2u))) {
                na = r + 2u;
                nb = k;
                end = k + 1u;
            }
        } else {
            uint32_t k = r + 1u;
            while (k < n && rx_ref_byte(ft_byte(rep, k))) k++;
            if (k > r + 1u) {
                na = r + 1u;
                nb = k;
                end = k;
            }
        }
        if (end == NONE) {
            fo_byte(o, '$');
            r += 1u;
            continue;
        }
        r = end;
        uint32_t g = NONE, a = 0u, b = 0u;
        if (!rx_cap_number(rep, na, nb, &g)) g = rx_named(p, pa, rx_group_of(rx_text_of(pat), rx_text_of(ft_cut(rep, na, nb))));
        if (g != NONE && rx_group_span(p, pa, sc, sa, g, &a, &b)) fo_text(o, ft_cut(x, a, b));
    }
}

// Regex function `f` (`FN_RX` .. `FN_COUNT_MATCHES`) of `a`, its pattern's program at byte `pa` of `p` (`has` false:
// regex refuses the pattern), the Pike VM's scratch `sc` from byte `sa` (`rx_scratch_words` of the program): its
// answer as `fn_call`'s, a text made into `o` (`functions::call_rx`). Without a program the call has no value, but a
// test's (`rx`, `irx`), which does not hold (0).
UKL_INLINE uint32_t fn_call_rx(uint32_t f, UKL_PRIVATE const Fa* a, bool has, CBlk p, uint64_t pa, Blk sc, uint64_t sa, UKL_PRIVATE uint64_t* work, UKL_PRIVATE Fo* o, UKL_PRIVATE int64_t* num) {
    Ft t0 = a[0].t, t1 = a[1].t, t2 = a[2].t;
    if (!has) {
        if (f != FN_RX && f != FN_IRX) return FN_NONE;
        *num = 0;
        return FN_NUM;
    }
    if (f == FN_RX || f == FN_IRX) {
        *num = rx_search(p, pa, t0.b, t0.at, t0.len, 0u, false, sc, sa, work) ? 1 : 0;
        return FN_NUM;
    }
    if (f == FN_COUNT_MATCHES) {
        uint32_t last = NONE;
        int64_t k = 0;
        for (;;) {
            last = rx_next_match(p, pa, t1.b, t1.at, t1.len, last, sc, sa, work);
            if (last == NONE) break;
            k++;
        }
        *num = k;
        return FN_NUM;
    }
    if (f == FN_RX_GROUP || f == FN_RX_EXTRACT) {
        if (!rx_search(p, pa, t0.b, t0.at, t0.len, 0u, false, sc, sa, work)) return FN_NONE;
        uint32_t g = NONE, s = 0u, e = 0u;
        if (f == FN_RX_GROUP) g = rx_named(p, pa, rx_group_of(rx_text_of(t1), rx_text_of(t2)));
        else if (a[2].n >= 0 && a[2].n <= 0xFFFFFFFFll) g = (uint32_t)a[2].n;
        if (g == NONE || !rx_group_span(p, pa, sc, sa, g, &s, &e)) return FN_NONE;
        fo_text(o, ft_cut(t0, s, e));
        return FN_TEXT;
    }
    if (f == FN_RX_REPLACE || f == FN_REPLACE_ALL) {
        uint32_t walk = NONE, last = 0u, s = 0u, e = 0u;
        for (;;) {
            walk = rx_next_match(p, pa, t0.b, t0.at, t0.len, walk, sc, sa, work);
            if (walk == NONE) break;
            rx_group_span(p, pa, sc, sa, 0u, &s, &e);
            fo_text(o, ft_cut(t0, last, s));
            rx_expand(p, pa, t1, t0, sc, sa, t2, o);
            last = e;
        }
        fo_text(o, ft_cut(t0, last, t0.len));
        return FN_TEXT;
    }
    return FN_NONE;
}
