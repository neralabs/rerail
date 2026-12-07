// ukl/delta/rr.h: a `.rerail` document read where it lies (`rerail_delta_twins::tape::Reads`): its tape by the reads
// written once (`<ukl/reads/tape.h>`), through its view, made from its own header (format 16's or 17's) (offsets from the tape's first byte);
// a node's kind and field by its code's entry in the language's table (`intern::write_language`); its text in its
// source; its symbols in its symbols block (`intern`'s).
#pragma once
#include <ukl/delta/text.h>
#include <ukl/reads/tape.h>

// A word of a format 16 tape's header, at byte `at` of the tape.
UKL_INLINE uint32_t rr_tape_u32(CBlk tp, uint64_t at) { return *(CLIF_BLOCK_SPACE const uint32_t*)(tp + at); }

// A document: its source's and its tape's first bytes, its symbols block, the language's table, and the tape's view
// (the thread's, as the reads take it).
typedef struct Rr {
    CBlk src, tape, syms, lang;
    // A wave's value room (R13: a function's values its frame columns read; `rerail_delta_twins::wave`'s `VL_*`): set
    // by the wave's reads of a document (`wv_doc`); none elsewhere.
    CBlk vals;
    uint32_t v[VIEW_WORDS];
} Rr;

// The view of the tape at `tp` (`len` bytes), from its header where it lies, with the rr language's choices: what its
// reads read it by (`rerail_clif::view::TapeView`; the twins' `f16::view_in_place`). Format 16's (`f16::Placement::view`
// at base 0) or format 17's (`g17::Head17::view`), by its magic (AD-011).
UKL_INLINE void rr_view(CBlk tp, uint64_t len, UKL_PRIVATE uint32_t* v) {
    for (uint32_t k = 0u; k < VIEW_WORDS; k++) v[k] = 0u;
    v[34] = (uint32_t)(len > 0xfffffffful ? 0xfffffffful : len);
#if !RERAIL_TRUST_MAPPED
    if (len < 128ul) return;
#endif
    v[1] = rr_tape_u32(tp, TAPE_NODES_AT);
    v[19] = RR_CUT;
    v[20] = RR_PER;
    v[23] = rr_tape_u32(tp, TAPE_SOURCE_LEN_AT);
    v[25] = rr_tape_u32(tp, TAPE_NEWLINES_AT) + 1u;
    uint32_t end;
    if (rr_tape_u32(tp, 0u) == TAPE17_MAGIC_LO && rr_tape_u32(tp, 4u) == TAPE17_MAGIC_HI) {
        // Its regions' starts (`GROUPS_AT`'s nine words), its groups' nodes by whether it holds places.
        uint32_t places = rr_tape_u32(tp, TAPE17_GROUPS_AT + 28u) == 1u;
        v[3] = TAPE17_FORMAT;
        v[5] = rr_tape_u32(tp, TAPE17_GROUPS_AT);
        v[6] = rr_tape_u32(tp, TAPE17_GROUPS_AT + 4u);
        v[7] = rr_tape_u32(tp, TAPE17_GROUPS_AT + 24u);
        v[8] = places;
        v[9] = rr_tape_u32(tp, TAPE17_GROUPS_AT + 32u);
        v[10] = places ? TAPE17_GROUP : TAPE17_GROUP_NO_PLACES;
        v[11] = places ? TAPE17_GROUP_MAGIC : TAPE17_GROUP_NO_PLACES_MAGIC;
        v[24] = rr_tape_u32(tp, TAPE17_GROUPS_AT + 8u);
        end = rr_tape_u32(tp, TAPE17_GROUPS_AT + 16u);
#if !RERAIL_TRUST_MAPPED
        if (v[5] > end || v[6] > end || v[7] > end || v[9] > end || v[24] > end) {
            v[1] = 0u;
            return;
        }
#endif
    } else {
        uint32_t w0 = tp[TAPE_WIDTHS_AT], w1 = tp[TAPE_WIDTHS_AT + 1u], w2 = tp[TAPE_WIDTHS_AT + 2u];
        uint32_t widths = w0 | (w1 << 4u) | (w2 << 8u) | ((uint32_t)tp[TAPE_CW_AT] << 12u);
        for (uint32_t k = 0u; k < 4u; k++) widths |= (uint32_t)tp[TAPE_VW_AT + k] << (16u + 4u * k);
        v[3] = 16u;
        v[4] = widths;
        v[5] = rr_tape_u32(tp, TAPE_BLOCKS_AT);
        v[6] = 1u;
        v[7] = 1u + w0;
        v[8] = 1u + w0 + w1;
        v[9] = 1u + w0 + w1 + w2;
        v[10] = rr_tape_u32(tp, TAPE_STRIDE_AT);
        for (uint32_t k = 0u; k < 8u; k++) v[11u + k] = rr_tape_u32(tp, TAPE_TAIL_AT + 4u * k);
        v[24] = rr_tape_u32(tp, TAPE_TAIL_AT + 32u);
        end = rr_tape_u32(tp, TAPE_TAIL_AT + 36u);
    }
#if !RERAIL_TRUST_MAPPED
    if ((uint64_t)end > len) {
        v[1] = 0u;
        return;
    }
#endif
    // Its presence, past its end at the next 8 bytes, where its home holds one (rounded in uint64_t so `end` near 4 GiB cannot wrap).
    uint64_t pres64 = ((uint64_t)end + 7ul) & ~(uint64_t)7ul;
    v[30] = (len > (uint64_t)end && pres64 <= 0xFFFFFFFFul) ? (uint32_t)pres64 : 0u;
}

UKL_INLINE Rr rr_of(CBlk src, uint64_t src_at, CBlk tape, uint64_t tape_at, uint64_t tape_len, CBlk syms, CBlk lang) {
    Rr r;
    r.src = src + src_at;
    r.tape = tape + tape_at;
    r.syms = syms;
    r.lang = lang;
    r.vals = 0;
    rr_view(r.tape, tape_len, r.v);
    return r;
}

// The tape's reads, each its format's by the view's (`clif_tape_*`: format 16's or 17's, AD-011), take a 16z cache's
// first byte (decision 0749 step 3'd): a tape read in place passes its own, which no read reaches.

// The document's nodes: its tape's.
UKL_INLINE uint32_t rr_nodes(UKL_PRIVATE const Rr* r) { return r->v[1]; }

// Node `n`'s entry in the language's table: its kind, its field, whether it is extra (a comment).
UKL_INLINE uint32_t rr_entry(UKL_PRIVATE const Rr* r, uint32_t n) {
    uint32_t code = clif_tape_number(r->tape, r->v, r->tape, n);
    uint32_t nc = U32(r->lang, LANG_CODES_N_AT);
    return code < nc ? U32(r->lang, LANG_CODES_AT + 4u * code) : 0u;
}
UKL_INLINE uint32_t rr_kind(UKL_PRIVATE const Rr* r, uint32_t n) { return rr_entry(r, n) & 0xFFFFu; }
UKL_INLINE uint32_t rr_field(UKL_PRIVATE const Rr* r, uint32_t n) { return (rr_entry(r, n) & ~LANG_EXTRA) >> LANG_FIELD; }
UKL_INLINE bool rr_extra(UKL_PRIVATE const Rr* r, uint32_t n) { return (rr_entry(r, n) & LANG_EXTRA) != 0u; }

// Whether node `n` is counted (named, no comment), and whether it is a leaf (no children, no comment).
UKL_INLINE bool rr_counted(UKL_PRIVATE const Rr* r, uint32_t n) { return !rr_extra(r, n) && rr_kind(r, n) < FIRST_ANONYMOUS; }
UKL_INLINE bool rr_leaf(UKL_PRIVATE const Rr* r, uint32_t n) { return !rr_extra(r, n) && clif_tape_first_child(r->tape, r->v, r->tape, n) == CLIF_T_NONE; }

// Node `p`'s first child, and the child after `c`; NONE past the last.
UKL_INLINE uint32_t rr_first(UKL_PRIVATE const Rr* r, uint32_t p) { return clif_tape_first_child(r->tape, r->v, r->tape, p); }
UKL_INLINE uint32_t rr_next(UKL_PRIVATE const Rr* r, uint32_t p, uint32_t c) {
    uint32_t e = clif_tape_end_of(r->tape, r->v, r->tape, c);
    return e < clif_tape_end_of(r->tape, r->v, r->tape, p) ? e : NONE;
}
#define RR_CHILDREN(r, p, c) for (uint32_t c = rr_first(r, p); c != NONE; c = rr_next(r, p, c))

// Node `p`'s first child of field `f`, or NONE.
UKL_INLINE uint32_t rr_child(UKL_PRIVATE const Rr* r, uint32_t p, uint32_t f) {
    RR_CHILDREN(r, p, c) if (rr_field(r, c) == f) return c;
    return NONE;
}

// Node `n`'s source text.
UKL_INLINE Text rr_text(UKL_PRIVATE const Rr* r, uint32_t n) {
    Text x = {r->src, clif_tape_start(r->tape, r->v, r->tape, n), clif_tape_end(r->tape, r->v, r->tape, n), false};
    return x;
}

// A string's value, when node `n` is one and its escapes are: its body between its quotes, its escapes read.
UKL_INLINE bool rr_string(UKL_PRIVATE const Rr* r, uint32_t n, UKL_PRIVATE Text* x) {
    Text s = rr_text(r, n);
    if (rr_kind(r, n) != KIND_STRING || s.end < s.at || s.end - s.at < 2u || s.s[s.at] != '"' || s.s[s.end - 1u] != '"') return false;
    Text b = {s.s, s.at + 1u, s.end - 1u, true};
    *x = b;
    return text_ok(b);
}

// A number's value, when node `n` is one and its text is an i64 (Rust's `str::parse::<i64>`: a sign, then digits).
UKL_INLINE bool rr_number(UKL_PRIVATE const Rr* r, uint32_t n, UKL_PRIVATE int64_t* v) {
    if (rr_kind(r, n) != KIND_NUMBER) return false;
    Text s = rr_text(r, n);
    uint32_t at = s.at;
    bool neg = at < s.end && s.s[at] == '-';
    if (at < s.end && (s.s[at] == '-' || s.s[at] == '+')) at++;
    if (at == s.end) return false;
    uint64_t m = 0u, limit = neg ? 0x8000000000000000ull : 0x7FFFFFFFFFFFFFFFull;
    for (; at < s.end; at++) {
        uint32_t d = (uint32_t)s.s[at] - '0';
        if (d > 9u || m > (limit - d) / 10u) return false;
        m = m * 10u + d;
    }
    *v = neg ? (int64_t)(0u - m) : (int64_t)m;
    return true;
}

// Node `n`'s symbols (`intern`'s): its text's, and its value's (a string's), 0 for none.
UKL_INLINE uint64_t rr_sym_at(UKL_PRIVATE const Rr* r, uint32_t n) { return (uint64_t)SYMS_NODES_AT + 8ul * (uint64_t)n; }
UKL_INLINE uint32_t rr_sym_text(UKL_PRIVATE const Rr* r, uint32_t n) { return U32(r->syms, rr_sym_at(r, n)); }
UKL_INLINE uint32_t rr_sym_value(UKL_PRIVATE const Rr* r, uint32_t n) { return U32(r->syms, rr_sym_at(r, n) + 4u); }

// The language's `k`-th name (`intern::language_names`), as a text in the table.
UKL_INLINE Text rr_lang_name(CBlk lang, uint32_t k) {
    uint32_t nc = U32(lang, LANG_CODES_N_AT), nn = U32(lang, LANG_NAMES_N_AT);
    uint32_t ends = LANG_CODES_AT + 4u * nc, first = ends + 4u * nn;
    Text x = {lang, first + (k > 0u ? U32(lang, ends + 4u * (k - 1u)) : 0u), first + U32(lang, ends + 4u * k), false};
    return x;
}
UKL_INLINE uint32_t rr_lang_names(CBlk lang) { return U32(lang, LANG_NAMES_N_AT); }
// Where the language's function names' words lie (`intern::lang_fns_at`): the word past its names' bytes.
UKL_INLINE uint32_t rr_lang_fns_at(CBlk lang) {
    uint32_t nc = U32(lang, LANG_CODES_N_AT), nn = U32(lang, LANG_NAMES_N_AT);
    uint32_t ends = LANG_CODES_AT + 4u * nc;
    return (ends + 4u * nn + U32(lang, ends + 4u * (nn - 1u)) + 3u) & ~3u;
}
