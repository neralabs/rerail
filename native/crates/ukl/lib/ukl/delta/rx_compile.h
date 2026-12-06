// ukl/delta/rx_compile.h: a regex's compile (R13 T9; `rerail_delta_twins::functions::rx_compile`), step for step the
// twin's: a pattern's bytes into the program the Pike VM runs (`rx_search`), with the meaning regex 1.13.1 gives it.
// One pass over the pattern, with no recursion: a group is a frame in the scratch, a class a list on a stack in the
// scratch; a fragment's states lie in one run, so a counted repetition copies them. Its Unicode data are rx_tables.h's,
// the twin's; its rooms' sizes are layout.h's `RX_C_*`.
#pragma once
#include <ukl/delta/text.h>
#include <ukl/delta/rx_tables.h>

// `rx_compile`'s answers past a program's words: refused (as regex refuses), or short of room (the caller gives more).
#define RXC_REFUSED 0xFFFFFFFFu
#define RXC_SHORT 0xFFFFFFFEu
#define RXC_FAIL_REFUSED 1u
#define RXC_FAIL_SHORT 2u

// Flags (regex-syntax's `Flags`; `x` is the parser's own).
#define RXC_F_I 1u
#define RXC_F_M 2u
#define RXC_F_S 4u
#define RXC_F_SWAP 8u
#define RXC_F_UNI 16u
#define RXC_F_CRLF 32u
// An item's AST kinds, for the parse's own rules: none yet, a fragment, a `(?flags)`.
#define RXC_LAST_NONE 0u
#define RXC_LAST_FRAG 1u
#define RXC_LAST_FLAGS 2u
// Assertions (regex-syntax's `AssertionKind`).
#define RXC_A_START_LINE 0u
#define RXC_A_END_LINE 1u
#define RXC_A_START_TEXT 2u
#define RXC_A_END_TEXT 3u
#define RXC_A_WORD 4u
#define RXC_A_NOT_WORD 5u
#define RXC_A_WORD_START 6u
#define RXC_A_WORD_END 7u
#define RXC_A_WORD_START_HALF 8u
#define RXC_A_WORD_END_HALF 9u
// Class set operations.
#define RXC_OP_AND 1u
#define RXC_OP_MINUS 2u
#define RXC_OP_XOR 3u
// A primitive's kinds (`rx_compile::Prim`).
#define RXC_P_LIT 0u
#define RXC_P_LOOK 1u
#define RXC_P_DOT 2u
#define RXC_P_CLASS 3u
// Up to 8 ASCII bytes as one word, low first (a name compared at once).
#define RXC_K(a, b, c, d, e, f, g, h)                                                                                   \
    ((uint64_t)(a) | (uint64_t)(b) << 8 | (uint64_t)(c) << 16 | (uint64_t)(d) << 24 | (uint64_t)(e) << 32 |            \
     (uint64_t)(f) << 40 | (uint64_t)(g) << 48 | (uint64_t)(h) << 56)

// A fragment: its states' first slot, its start, its holes' first and last words, the least and most bytes it matches
// (NONE: it matches nothing), its AST's height.
typedef struct RxFrag {
    uint32_t lo, start, head, tail, min, max, h;
} RxFrag;

// A group's level (`rx_compile::Level`).
typedef struct RxLevel {
    RxFrag cat, l, alt;
    uint32_t has, items, hmax, last, alts, pending, cap, cap_sid, flags, xws;
} RxLevel;

// Two words: a hole list's first and last, or a split and its hole.
typedef struct RxPair {
    uint32_t a, b;
} RxPair;

typedef struct RxPrim {
    uint32_t kind, c;
    bool x;
} RxPrim;

// A compile's state (`rx_compile::C`): the pattern (its block, first byte, length) and where the parse is; the program
// (its block, first byte, room in words); the scratch (its block, first byte, words); the scratch's rooms; the states
// so far, the groups, the names, the flags, the depth; the class lists' stack's top and end; the suffix cache's version;
// the first failure (0: none); `x`; the level being read.
typedef struct RxC {
    CBlk p;
    Blk out, sc;
    uint64_t pa, oa, sa;
    uint32_t plen, i, ocap, scap;
    uint32_t levels, classes, nodes, cache, name, names, lists;
    uint32_t n, groups, nnames, flags, depth, ltop, lend, version, fail;
    bool xws;
    RxLevel lv;
} RxC;

#define RXC_O(c, k) U32((c)->out, (c)->oa + 4u * (uint64_t)(k))
#define RXC_S(c, k) U32((c)->sc, (c)->sa + 4u * (uint64_t)(k))

UKL_INLINE void rxc_fail(UKL_PRIVATE RxC* c, uint32_t f) {
    if (c->fail == 0u) c->fail = f;
}

UKL_INLINE RxFrag rxc_frag(uint32_t lo, uint32_t start, uint32_t head, uint32_t tail, uint32_t min, uint32_t max, uint32_t h) {
    RxFrag f;
    f.lo = lo;
    f.start = start;
    f.head = head;
    f.tail = tail;
    f.min = min;
    f.max = max;
    f.h = h;
    return f;
}

UKL_INLINE RxPair rxc_pair(uint32_t a, uint32_t b) {
    RxPair p;
    p.a = a;
    p.b = b;
    return p;
}

UKL_INLINE RxLevel rxc_level_new(void) {
    RxLevel l;
    l.cat = rxc_frag(0u, 0u, NONE, NONE, 0u, 0u, 0u);
    l.l = l.cat;
    l.alt = l.cat;
    l.has = 0u;
    l.items = 0u;
    l.hmax = 0u;
    l.last = RXC_LAST_NONE;
    l.alts = 0u;
    l.pending = NONE;
    l.cap = NONE;
    l.cap_sid = NONE;
    l.flags = 0u;
    l.xws = 0u;
    return l;
}

UKL_INLINE void rxc_frag_save(UKL_PRIVATE RxC* c, uint32_t at, RxFrag f) {
    RXC_S(c, at) = f.lo;
    RXC_S(c, at + 1u) = f.start;
    RXC_S(c, at + 2u) = f.head;
    RXC_S(c, at + 3u) = f.tail;
    RXC_S(c, at + 4u) = f.min;
    RXC_S(c, at + 5u) = f.max;
    RXC_S(c, at + 6u) = f.h;
}

UKL_INLINE RxFrag rxc_frag_load(UKL_PRIVATE const RxC* c, uint32_t at) {
    return rxc_frag(RXC_S(c, at), RXC_S(c, at + 1u), RXC_S(c, at + 2u), RXC_S(c, at + 3u), RXC_S(c, at + 4u), RXC_S(c, at + 5u), RXC_S(c, at + 6u));
}

// `Level::save` and `Level::load`: a level's words at `at`.
UKL_INLINE void rxc_level_save(UKL_PRIVATE RxC* c, uint32_t at) {
    rxc_frag_save(c, at, c->lv.cat);
    rxc_frag_save(c, at + 7u, c->lv.l);
    rxc_frag_save(c, at + 14u, c->lv.alt);
    RXC_S(c, at + 21u) = c->lv.has;
    RXC_S(c, at + 22u) = c->lv.items;
    RXC_S(c, at + 23u) = c->lv.hmax;
    RXC_S(c, at + 24u) = c->lv.last;
    RXC_S(c, at + 25u) = c->lv.alts;
    RXC_S(c, at + 26u) = c->lv.pending;
    RXC_S(c, at + 27u) = c->lv.cap;
    RXC_S(c, at + 28u) = c->lv.cap_sid;
    RXC_S(c, at + 29u) = c->lv.flags;
    RXC_S(c, at + 30u) = c->lv.xws;
}

UKL_INLINE void rxc_level_load(UKL_PRIVATE RxC* c, uint32_t at) {
    c->lv.cat = rxc_frag_load(c, at);
    c->lv.l = rxc_frag_load(c, at + 7u);
    c->lv.alt = rxc_frag_load(c, at + 14u);
    c->lv.has = RXC_S(c, at + 21u);
    c->lv.items = RXC_S(c, at + 22u);
    c->lv.hmax = RXC_S(c, at + 23u);
    c->lv.last = RXC_S(c, at + 24u);
    c->lv.alts = RXC_S(c, at + 25u);
    c->lv.pending = RXC_S(c, at + 26u);
    c->lv.cap = RXC_S(c, at + 27u);
    c->lv.cap_sid = RXC_S(c, at + 28u);
    c->lv.flags = RXC_S(c, at + 29u);
    c->lv.xws = RXC_S(c, at + 30u);
}

UKL_INLINE uint32_t rxc_add_len(uint32_t a, uint32_t b) {
    if (a == NONE || b == NONE) return NONE;
    uint64_t s = (uint64_t)a + (uint64_t)b;
    return s < (uint64_t)(NONE - 1u) ? (uint32_t)s : NONE - 1u;
}

UKL_INLINE uint32_t rxc_mul_len(uint32_t a, uint32_t k) {
    if (a == NONE) return NONE;
    uint64_t s = (uint64_t)a * (uint64_t)k;
    return s < (uint64_t)(NONE - 1u) ? (uint32_t)s : NONE - 1u;
}

UKL_INLINE uint32_t rxc_union_min(uint32_t a, uint32_t b) { return a == NONE || b == NONE ? NONE : (a < b ? a : b); }
UKL_INLINE uint32_t rxc_union_max(uint32_t a, uint32_t b) { return a == NONE || b == NONE ? NONE : (a > b ? a : b); }

UKL_INLINE uint32_t rxc_utf8_len(uint32_t c) { return c < 0x80u ? 1u : c < 0x800u ? 2u : c < 0x10000u ? 3u : 4u; }

// The next and previous characters (a character's ranges never hold a surrogate).
UKL_INLINE uint32_t rxc_inc(uint32_t c) { return c == 0xD7FFu ? 0xE000u : c + 1u; }
UKL_INLINE uint32_t rxc_dec(uint32_t c) { return c == 0xE000u ? 0xD7FFu : c - 1u; }

UKL_INLINE bool rxc_is_hex(uint32_t c) { return (c >= '0' && c <= '9') || ((c | 0x20u) >= 'a' && (c | 0x20u) <= 'f'); }
UKL_INLINE uint32_t rxc_hex_val(uint32_t c) { return c <= '9' ? c - '0' : (c | 0x20u) - 'a' + 10u; }

UKL_INLINE bool rxc_ascii_alpha(uint32_t c) { return (c | 0x20u) >= 'a' && (c | 0x20u) <= 'z'; }
UKL_INLINE bool rxc_ascii_alnum(uint32_t c) { return rxc_ascii_alpha(c) || (c >= '0' && c <= '9'); }

// regex-syntax's `is_meta_character` and `is_escapeable_character`.
UKL_INLINE bool rxc_is_meta(uint32_t c) {
    return c == 0x5Cu || c == 0x2Eu || c == 0x2Bu || c == 0x2Au || c == 0x3Fu || c == 0x28u || c == 0x29u || c == 0x7Cu || c == 0x5Bu ||
           c == 0x5Du || c == 0x7Bu || c == 0x7Du || c == 0x5Eu || c == 0x24u || c == 0x23u || c == 0x26u || c == 0x2Du || c == 0x7Eu;
}

UKL_INLINE bool rxc_is_escapeable(uint32_t c) {
    if (rxc_is_meta(c)) return true;
    if (c >= 0x80u) return false;
    return !(rxc_ascii_alnum(c) || c == '<' || c == '>');
}

// Whether `c` lies in set `id` (rx_tables.h).
UKL_INLINE bool rxc_in_set(uint32_t id, uint32_t c) {
    uint32_t at = RXT_SETS[2u * id], n = RXT_SETS[2u * id + 1u], lo = at, hi = at + n;
    while (lo < hi) {
        uint32_t m = (lo + hi) / 2u;
        if (RXT_RANGES[2u * m + 1u] < c) lo = m + 1u;
        else hi = m;
    }
    return lo < at + n && RXT_RANGES[2u * lo] <= c;
}

UKL_INLINE bool rxc_is_ws(uint32_t c) { return rxc_in_set(RXT_SET_SPACE, c); }

UKL_INLINE bool rxc_is_capture_char(uint32_t c, bool first) {
    if (c == '_' || rxc_in_set(RXT_SET_ALPHABETIC, c)) return true;
    return !first && (c == '.' || c == '[' || c == ']' || rxc_in_set(RXT_SET_NUMBER, c));
}

// ---- the pattern's characters (regex-syntax's `ParserI`) ------------------------------------------------------------

UKL_INLINE uint32_t rxc_pb(UKL_PRIVATE const RxC* c, uint32_t i) { return (uint32_t)c->p[c->pa + i]; }
UKL_INLINE bool rxc_eof(UKL_PRIVATE const RxC* c) { return c->i >= c->plen; }

UKL_INLINE uint32_t rxc_len_at(UKL_PRIVATE const RxC* c, uint32_t i) {
    uint32_t b = rxc_pb(c, i);
    return b < 0x80u ? 1u : b < 0xE0u ? 2u : b < 0xF0u ? 3u : 4u;
}

UKL_INLINE uint32_t rxc_char_at(UKL_PRIVATE const RxC* c, uint32_t i) {
    uint32_t n = rxc_len_at(c, i), b = rxc_pb(c, i);
    uint32_t ch = n == 1u ? b : b & (0x7Fu >> n);
    for (uint32_t k = 1u; k < n; k++) ch = ch << 6 | (rxc_pb(c, i + k) & 0x3Fu);
    return ch;
}

UKL_INLINE uint32_t rxc_ch(UKL_PRIVATE const RxC* c) { return rxc_char_at(c, c->i); }

UKL_INLINE bool rxc_bump(UKL_PRIVATE RxC* c) {
    if (rxc_eof(c)) return false;
    c->i += rxc_len_at(c, c->i);
    return !rxc_eof(c);
}

// Whether the pattern goes on with the `n` bytes of `k` (low first); past them if so.
UKL_INLINE bool rxc_bump_if(UKL_PRIVATE RxC* c, uint64_t k, uint32_t n) {
    if (c->plen - c->i < n) return false;
    for (uint32_t j = 0u; j < n; j++) {
        if (rxc_pb(c, c->i + j) != (uint32_t)(k >> (8u * j) & 0xFFu)) return false;
    }
    c->i += n;
    return true;
}

UKL_INLINE void rxc_bump_space(UKL_PRIVATE RxC* c) {
    if (!c->xws) return;
    while (!rxc_eof(c)) {
        uint32_t ch = rxc_ch(c);
        if (rxc_is_ws(ch)) {
            rxc_bump(c);
        } else if (ch == '#') {
            rxc_bump(c);
            while (!rxc_eof(c)) {
                uint32_t d = rxc_ch(c);
                rxc_bump(c);
                if (d == '\n') break;
            }
        } else {
            break;
        }
    }
}

UKL_INLINE bool rxc_bump_and_bump_space(UKL_PRIVATE RxC* c) {
    if (!rxc_bump(c)) return false;
    rxc_bump_space(c);
    return !rxc_eof(c);
}

UKL_INLINE uint32_t rxc_peek(UKL_PRIVATE const RxC* c) {
    if (rxc_eof(c)) return NONE;
    uint32_t at = c->i + rxc_len_at(c, c->i);
    return at >= c->plen ? NONE : rxc_char_at(c, at);
}

// regex-syntax's `peek_space`, as it is.
UKL_INLINE uint32_t rxc_peek_space(UKL_PRIVATE const RxC* c) {
    if (!c->xws) return rxc_peek(c);
    if (rxc_eof(c)) return NONE;
    uint32_t start = c->i + rxc_len_at(c, c->i), k = start;
    bool in_comment = false;
    while (k < c->plen) {
        uint32_t ch = rxc_char_at(c, k), n = rxc_len_at(c, k);
        if (rxc_is_ws(ch)) {
        } else if (!in_comment && ch == '#') {
            in_comment = true;
        } else if (in_comment && ch == '\n') {
            in_comment = false;
        } else {
            start = k;
            break;
        }
        k += n;
    }
    return start >= c->plen ? NONE : rxc_char_at(c, start);
}

// ---- the program's states -------------------------------------------------------------------------------------------

UKL_INLINE bool rxc_room(UKL_PRIVATE RxC* c, uint64_t words) {
    if (words > (uint64_t)RX_C_LIMIT_WORDS) rxc_fail(c, RXC_FAIL_REFUSED);
    else if (words > (uint64_t)c->ocap) rxc_fail(c, RXC_FAIL_SHORT);
    return c->fail == 0u;
}

// The word of field `k` of state `sid`.
UKL_INLINE uint32_t rxc_fw(uint32_t sid, uint32_t k) { return RX_P_WORDS + 4u * sid + k; }

UKL_INLINE uint32_t rxc_emit(UKL_PRIVATE RxC* c, uint32_t w0, uint32_t w1, uint32_t w2, uint32_t w3) {
    uint32_t at = RX_P_WORDS + 4u * c->n;
    if (!rxc_room(c, (uint64_t)at + 4u)) return NONE;
    RXC_O(c, at) = w0;
    RXC_O(c, at + 1u) = w1;
    RXC_O(c, at + 2u) = w2;
    RXC_O(c, at + 3u) = w3;
    c->n++;
    return c->n - 1u;
}

// Sets each hole of the list at `head` to state `to`.
UKL_INLINE void rxc_patch(UKL_PRIVATE RxC* c, uint32_t head, uint32_t to) {
    uint32_t h = head;
    while (h != NONE) {
        uint32_t next = RXC_O(c, h);
        RXC_O(c, h) = to;
        h = next == NONE ? NONE : next & ~RX_C_HOLE;
    }
}

// Two hole lists as one.
UKL_INLINE RxPair rxc_join(UKL_PRIVATE RxC* c, RxPair a, RxPair b) {
    if (a.a == NONE) return b;
    if (b.a == NONE) return a;
    RXC_O(c, a.b) = RX_C_HOLE | b.a;
    return rxc_pair(a.a, b.b);
}

UKL_INLINE RxFrag rxc_empty(UKL_PRIVATE RxC* c) {
    uint32_t s = rxc_emit(c, RX_S_EMPTY, NONE, 0u, 0u), f = rxc_fw(s, 1u);
    return rxc_frag(s, s, f, f, 0u, 0u, 0u);
}

UKL_INLINE RxFrag rxc_look(UKL_PRIVATE RxC* c, uint32_t l) {
    uint32_t s = rxc_emit(c, RX_S_LOOK, l, NONE, 0u), f = rxc_fw(s, 2u);
    return rxc_frag(s, s, f, f, 0u, 0u, 0u);
}

// A split: `greedy`, state `to` first and the hole second; else the hole first. Its state and its hole.
UKL_INLINE RxPair rxc_split(UKL_PRIVATE RxC* c, uint32_t to, bool greedy) {
    if (greedy) {
        uint32_t s = rxc_emit(c, RX_S_SPLIT, to, NONE, 0u);
        return rxc_pair(s, rxc_fw(s, 2u));
    }
    uint32_t s = rxc_emit(c, RX_S_SPLIT, NONE, to, 0u);
    return rxc_pair(s, rxc_fw(s, 1u));
}

// A character's UTF-8 as a chain of byte states (`c_literal`).
UKL_INLINE RxFrag rxc_literal(UKL_PRIVATE RxC* c, uint32_t ch) {
    uint32_t u = 0u, len = text_utf8(ch, &u), lo = c->n, prev = NONE;
    for (uint32_t k = 0u; k < len; k++) {
        uint32_t b = u >> (8u * k) & 0xFFu;
        uint32_t s = rxc_emit(c, RX_S_RANGE, b, b, NONE);
        if (c->fail) return rxc_frag(0u, 0u, NONE, NONE, 0u, 0u, 0u);
        if (prev != NONE) RXC_O(c, rxc_fw(prev, 3u)) = s;
        prev = s;
    }
    uint32_t f = rxc_fw(prev, 3u);
    return rxc_frag(lo, lo, f, f, len, len, 0u);
}

// A sparse state of `count` transitions at scratch word `at`, its list in the slots after it.
UKL_INLINE uint32_t rxc_sparse(UKL_PRIVATE RxC* c, uint32_t at, uint32_t count) {
    uint32_t slots = 1u + (3u * count + 3u) / 4u, first = RX_P_WORDS + 4u * c->n;
    if (!rxc_room(c, (uint64_t)first + 4u * (uint64_t)slots)) return NONE;
    uint32_t s = c->n;
    RXC_O(c, first) = RX_S_SPARSE;
    RXC_O(c, first + 1u) = count;
    RXC_O(c, first + 2u) = first + 4u;
    RXC_O(c, first + 3u) = 0u;
    for (uint32_t k = 0u; k < 3u * count; k++) RXC_O(c, first + 4u + k) = RXC_S(c, at + k);
    // (The last slot's words past the list: written, so a program is its bytes.)
    for (uint32_t k = first + 4u + 3u * count; k < first + 4u * slots; k++) RXC_O(c, k) = 0u;
    c->n += slots;
    return s;
}

UKL_INLINE uint32_t rxc_reloc(uint32_t v, uint32_t d) {
    if (v == NONE) return NONE;
    if ((v & RX_C_HOLE) != 0u) return RX_C_HOLE | ((v & ~RX_C_HOLE) + 4u * d);
    return v + d;
}

UKL_INLINE uint32_t rxc_rel(uint32_t v, uint32_t d) { return v == NONE ? NONE : v + 4u * d; }

// A copy of fragment `e`'s states (`len` slots, to the program's end), its links relocated.
UKL_INLINE RxFrag rxc_copy(UKL_PRIVATE RxC* c, RxFrag e, uint32_t len) {
    uint32_t d = c->n - e.lo, to = RX_P_WORDS + 4u * c->n;
    if (!rxc_room(c, (uint64_t)to + 4u * (uint64_t)len)) return e;
    uint32_t from = rxc_fw(e.lo, 0u);
    for (uint32_t k = 0u; k < 4u * len; k++) RXC_O(c, to + k) = RXC_O(c, from + k);
    uint32_t s = c->n, end = c->n + len;
    while (s < end) {
        uint32_t w = rxc_fw(s, 0u), kind = RXC_O(c, w);
        if (kind == RX_S_RANGE) {
            RXC_O(c, w + 3u) = rxc_reloc(RXC_O(c, w + 3u), d);
        } else if (kind == RX_S_SPARSE) {
            uint32_t count = RXC_O(c, w + 1u);
            RXC_O(c, w + 2u) += 4u * d;
            uint32_t at = RXC_O(c, w + 2u);
            for (uint32_t k = 0u; k < count; k++) RXC_O(c, at + 3u * k + 2u) += d;
            s += (3u * count + 3u) / 4u;
        } else if (kind == RX_S_SPLIT) {
            RXC_O(c, w + 1u) = rxc_reloc(RXC_O(c, w + 1u), d);
            RXC_O(c, w + 2u) = rxc_reloc(RXC_O(c, w + 2u), d);
        } else if (kind == RX_S_EMPTY) {
            RXC_O(c, w + 1u) = rxc_reloc(RXC_O(c, w + 1u), d);
        } else if (kind == RX_S_CAPTURE || kind == RX_S_LOOK) {
            RXC_O(c, w + 2u) = rxc_reloc(RXC_O(c, w + 2u), d);
        }
        s++;
    }
    c->n = end;
    RxFrag f = e;
    f.lo = e.lo + d;
    f.start = e.start + d;
    f.head = rxc_rel(e.head, d);
    f.tail = rxc_rel(e.tail, d);
    return f;
}

// ---- repetitions (`Hir::repetition`, `c_repetition`) ----------------------------------------------------------------

// Instance `k` of an item of `len` slots: its start, its holes' first and last.
UKL_INLINE uint32_t rxc_inst_start(RxFrag e, uint32_t len, uint32_t k) { return e.start + k * len; }
UKL_INLINE RxPair rxc_inst_holes(RxFrag e, uint32_t len, uint32_t k) { return rxc_pair(rxc_rel(e.head, k * len), rxc_rel(e.tail, k * len)); }

// Instances `0..k` in a row, each's holes to the next's start.
UKL_INLINE void rxc_chain(UKL_PRIVATE RxC* c, RxFrag e, uint32_t len, uint32_t k) {
    for (uint32_t j = 0u; j + 1u < k; j++) rxc_patch(c, rxc_inst_holes(e, len, j).a, rxc_inst_start(e, len, j + 1u));
}

// Item `e` (the program's last states) repeated `rmin` to `rmax` (NONE: no most) times.
UKL_INLINE RxFrag rxc_repeat(UKL_PRIVATE RxC* c, RxFrag e, uint32_t rmin, uint32_t rmax, bool greedy) {
    uint32_t h = e.h + 1u;
    if (e.max == 0u) {
        rmin = rmin < 1u ? rmin : 1u;
        rmax = rmax == NONE ? 1u : (rmax < 1u ? rmax : 1u);
    }
    if (rmin == 0u && rmax == 0u) {
        RxFrag x = rxc_empty(c);
        x.lo = e.lo;
        x.h = h;
        return x;
    }
    if (rmin == 1u && rmax == 1u) {
        e.h = h;
        return e;
    }
    uint32_t min = rxc_mul_len(e.min, rmin), max = rmax == NONE ? NONE : rxc_mul_len(e.max, rmax), len = c->n - e.lo;
    // Every instance of the item first (its copies made while it is whole), then the splits that join them.
    uint64_t count = rmax == NONE ? (uint64_t)(rmin > 1u ? rmin : 1u) : (uint64_t)rmax;
    if ((uint64_t)RX_P_WORDS + 4u * count * (uint64_t)len > (uint64_t)RX_C_LIMIT_WORDS) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return e;
    }
    for (uint64_t k = 1u; k < count; k++) {
        rxc_copy(c, e, len);
        if (c->fail) return e;
    }
    RxFrag out = rxc_frag(e.lo, e.start, NONE, NONE, min, max, h);
    if (rmin == 0u && rmax == 1u) {
        RxPair sp = rxc_split(c, e.start, greedy);
        RxPair holes = rxc_join(c, rxc_pair(e.head, e.tail), rxc_pair(sp.b, sp.b));
        out.start = sp.a;
        out.head = holes.a;
        out.tail = holes.b;
        return out;
    }
    if (rmax == NONE) {
        if (rmin == 0u) {
            if (e.min != NONE && e.min > 0u) {
                RxPair u = rxc_split(c, e.start, greedy);
                rxc_patch(c, e.head, u.a);
                out.start = u.a;
                out.head = u.b;
                out.tail = u.b;
                return out;
            }
            // `x*` as `(x+)?` where `x` can match the empty text (leftmost-first's order).
            RxPair plus = rxc_split(c, e.start, greedy);
            rxc_patch(c, e.head, plus.a);
            RxPair q = rxc_split(c, e.start, greedy);
            RxPair holes = rxc_join(c, rxc_pair(plus.b, plus.b), rxc_pair(q.b, q.b));
            out.start = q.a;
            out.head = holes.a;
            out.tail = holes.b;
            return out;
        }
        rxc_chain(c, e, len, rmin);
        RxPair u = rxc_split(c, rxc_inst_start(e, len, rmin - 1u), greedy);
        rxc_patch(c, rxc_inst_holes(e, len, rmin - 1u).a, u.a);
        out.head = u.b;
        out.tail = u.b;
        return out;
    }
    if (rmin == rmax) {
        rxc_chain(c, e, len, rmin);
        RxPair last = rxc_inst_holes(e, len, rmin - 1u);
        out.head = last.a;
        out.tail = last.b;
        return out;
    }
    // Bounded: `rmin` in a row, then each of the rest optional, its skip to the end.
    RxPair prev;
    if (rmin == 0u) {
        RxFrag x = rxc_empty(c);
        out.start = x.start;
        prev = rxc_pair(x.head, x.tail);
    } else {
        rxc_chain(c, e, len, rmin);
        prev = rxc_inst_holes(e, len, rmin - 1u);
    }
    RxPair skips = rxc_pair(NONE, NONE);
    for (uint32_t k = rmin; k < rmax; k++) {
        RxPair u = rxc_split(c, rxc_inst_start(e, len, k), greedy);
        if (c->fail) return out;
        rxc_patch(c, prev.a, u.a);
        skips = rxc_join(c, skips, rxc_pair(u.b, u.b));
        prev = rxc_inst_holes(e, len, k);
    }
    RxPair holes = rxc_join(c, skips, prev);
    out.head = holes.a;
    out.tail = holes.b;
    return out;
}

// ---- a level's items ------------------------------------------------------------------------------------------------

// The last item into the concatenation.
UKL_INLINE void rxc_settle(UKL_PRIVATE RxC* c) {
    if (c->lv.last == RXC_LAST_FRAG) {
        RxFrag l = c->lv.l;
        c->lv.hmax = c->lv.hmax > l.h ? c->lv.hmax : l.h;
        if (c->lv.has != 0u) {
            RxFrag k = c->lv.cat;
            rxc_patch(c, k.head, l.start);
            c->lv.cat = rxc_frag(k.lo, k.start, l.head, l.tail, rxc_add_len(k.min, l.min), rxc_add_len(k.max, l.max), 0u);
        } else {
            c->lv.cat = l;
            c->lv.has = 1u;
        }
    }
    c->lv.last = RXC_LAST_NONE;
}

UKL_INLINE void rxc_item(UKL_PRIVATE RxC* c, RxFrag f) {
    rxc_settle(c);
    c->lv.last = RXC_LAST_FRAG;
    c->lv.l = f;
    c->lv.items++;
}

UKL_INLINE void rxc_flags_item(UKL_PRIVATE RxC* c) {
    rxc_settle(c);
    c->lv.last = RXC_LAST_FLAGS;
    c->lv.items++;
}

// The concatenation, ended (an empty one an empty state), its height its AST's.
UKL_INLINE RxFrag rxc_cat_frag(UKL_PRIVATE RxC* c) {
    rxc_settle(c);
    uint32_t h = c->lv.items >= 2u ? 1u + c->lv.hmax : c->lv.hmax;
    RxFrag f = c->lv.has != 0u ? c->lv.cat : rxc_empty(c);
    f.h = h;
    c->lv.has = 0u;
    c->lv.items = 0u;
    c->lv.hmax = 0u;
    return f;
}

// A `|`: the branch ended, a split to it and to the next.
UKL_INLINE void rxc_alternate(UKL_PRIVATE RxC* c) {
    RxFrag f = rxc_cat_frag(c);
    if (c->fail) return;
    RxPair sp = rxc_split(c, f.start, true);
    if (c->fail) return;
    if (c->lv.alts == 0u) {
        c->lv.alt = rxc_frag(f.lo, sp.a, f.head, f.tail, f.min, f.max, f.h);
    } else {
        rxc_patch(c, c->lv.pending, sp.a);
        RxFrag a = c->lv.alt;
        RxPair holes = rxc_join(c, rxc_pair(a.head, a.tail), rxc_pair(f.head, f.tail));
        c->lv.alt = rxc_frag(a.lo, a.start, holes.a, holes.b, rxc_union_min(a.min, f.min), rxc_union_max(a.max, f.max), a.h > f.h ? a.h : f.h);
    }
    c->lv.pending = sp.b;
    c->lv.alts++;
}

// The level's alternation, ended.
UKL_INLINE RxFrag rxc_alt_frag(UKL_PRIVATE RxC* c) {
    RxFrag f = rxc_cat_frag(c);
    if (c->fail || c->lv.alts == 0u) return f;
    rxc_patch(c, c->lv.pending, f.start);
    RxFrag a = c->lv.alt;
    RxPair holes = rxc_join(c, rxc_pair(a.head, a.tail), rxc_pair(f.head, f.tail));
    return rxc_frag(a.lo, a.start, holes.a, holes.b, rxc_union_min(a.min, f.min), rxc_union_max(a.max, f.max), 1u + (a.h > f.h ? a.h : f.h));
}

// ---- classes: the lists' stack --------------------------------------------------------------------------------------

// The top list's ranges' first word and count (a list is its count, the previous list's first word, then its pairs).
UKL_INLINE uint32_t rxc_top_at(UKL_PRIVATE const RxC* c) { return c->ltop + 2u; }
UKL_INLINE uint32_t rxc_top_n(UKL_PRIVATE const RxC* c) { return RXC_S(c, c->ltop); }

UKL_INLINE bool rxc_lroom(UKL_PRIVATE RxC* c, uint64_t words) {
    if ((uint64_t)c->lend + words > (uint64_t)c->scap) rxc_fail(c, RXC_FAIL_SHORT);
    return c->fail == 0u;
}

// A list of the `n` pairs at word `from` (past the stack's end, or at its end) put at the stack's end, its top.
UKL_INLINE void rxc_lput(UKL_PRIVATE RxC* c, uint32_t from, uint32_t n) {
    uint32_t at = c->lend;
    if (from != at + 2u) {
        for (uint32_t k = 0u; k < 2u * n; k++) RXC_S(c, at + 2u + k) = RXC_S(c, from + k);
    }
    RXC_S(c, at) = n;
    RXC_S(c, at + 1u) = c->ltop;
    c->ltop = at;
    c->lend = at + 2u + 2u * n;
}

UKL_INLINE void rxc_lpush_from(UKL_PRIVATE RxC* c, uint32_t from, uint32_t n) {
    if (!rxc_lroom(c, 2u + 2u * (uint64_t)n)) return;
    rxc_lput(c, from, n);
}

UKL_INLINE void rxc_lpush_empty(UKL_PRIVATE RxC* c) { rxc_lpush_from(c, c->lend, 0u); }

// A table's set as a new list.
UKL_INLINE void rxc_lpush_set(UKL_PRIVATE RxC* c, uint32_t id) {
    uint32_t at = RXT_SETS[2u * id], n = RXT_SETS[2u * id + 1u];
    if (!rxc_lroom(c, 2u + 2u * (uint64_t)n)) return;
    uint32_t to = c->lend;
    for (uint32_t k = 0u; k < n; k++) {
        RXC_S(c, to + 2u + 2u * k) = RXT_RANGES[2u * (at + k)];
        RXC_S(c, to + 3u + 2u * k) = RXT_RANGES[2u * (at + k) + 1u];
    }
    RXC_S(c, to) = n;
    RXC_S(c, to + 1u) = c->ltop;
    c->ltop = to;
    c->lend = to + 2u + 2u * n;
}

UKL_INLINE void rxc_lpush_range(UKL_PRIVATE RxC* c, uint32_t a, uint32_t b) {
    if (!rxc_lroom(c, 4u)) return;
    uint32_t to = c->lend;
    RXC_S(c, to) = 1u;
    RXC_S(c, to + 1u) = c->ltop;
    RXC_S(c, to + 2u) = a;
    RXC_S(c, to + 3u) = b;
    c->ltop = to;
    c->lend = to + 4u;
}

UKL_INLINE void rxc_lpop(UKL_PRIVATE RxC* c) {
    c->lend = c->ltop;
    c->ltop = RXC_S(c, c->ltop + 1u);
}

// The top two lists replaced by the `n` pairs at `from` (past the stack's end).
UKL_INLINE void rxc_lreplace2(UKL_PRIVATE RxC* c, uint32_t from, uint32_t n) {
    rxc_lpop(c);
    rxc_lpop(c);
    rxc_lput(c, from, n);
}

// The top list replaced by the `n` pairs at `from`.
UKL_INLINE void rxc_lreplace1(UKL_PRIVATE RxC* c, uint32_t from, uint32_t n) {
    rxc_lpop(c);
    rxc_lput(c, from, n);
}

// A pair out at `to` (`*n` there so far), merged with the last where they touch or overlap (in order of their first).
UKL_INLINE void rxc_push_merged(UKL_PRIVATE RxC* c, uint32_t to, UKL_PRIVATE uint32_t* n, uint32_t a, uint32_t b) {
    if (c->fail) return;
    if (*n > 0u) {
        uint32_t last = to + 2u * (*n - 1u), e = RXC_S(c, last + 1u);
        if (a <= e || a == rxc_inc(e)) {
            RXC_S(c, last + 1u) = e > b ? e : b;
            return;
        }
    }
    if ((uint64_t)to + 2u * (uint64_t)*n + 2u > (uint64_t)c->scap) {
        rxc_fail(c, RXC_FAIL_SHORT);
        return;
    }
    RXC_S(c, to + 2u * *n) = a;
    RXC_S(c, to + 2u * *n + 1u) = b;
    *n += 1u;
}

// The union of the sorted pairs at `at` (`an`) and `bt` (`bn`), out at `to`.
UKL_INLINE uint32_t rxc_merge(UKL_PRIVATE RxC* c, uint32_t at, uint32_t an, uint32_t bt, uint32_t bn, uint32_t to) {
    uint32_t i = 0u, j = 0u, n = 0u;
    while ((i < an || j < bn) && c->fail == 0u) {
        bool take_a = j >= bn || (i < an && RXC_S(c, at + 2u * i) <= RXC_S(c, bt + 2u * j));
        uint32_t a, b;
        if (take_a) {
            a = RXC_S(c, at + 2u * i);
            b = RXC_S(c, at + 2u * i + 1u);
            i++;
        } else {
            a = RXC_S(c, bt + 2u * j);
            b = RXC_S(c, bt + 2u * j + 1u);
            j++;
        }
        rxc_push_merged(c, to, &n, a, b);
    }
    return n;
}

// The top two lists' union, as one (`IntervalSet::union`).
UKL_INLINE void rxc_lunion(UKL_PRIVATE RxC* c) {
    if (c->fail) return;
    uint32_t bt = rxc_top_at(c), bn = rxc_top_n(c), below = RXC_S(c, c->ltop + 1u);
    uint32_t to = c->lend, n = rxc_merge(c, below + 2u, RXC_S(c, below), bt, bn, to);
    if (c->fail) return;
    rxc_lreplace2(c, to, n);
}

// The top list's complement, in characters (`unicode`) or bytes.
UKL_INLINE void rxc_lnegate(UKL_PRIVATE RxC* c, bool unicode) {
    if (c->fail) return;
    uint32_t at = rxc_top_at(c), an = rxc_top_n(c), max = unicode ? 0x10FFFFu : 0xFFu, to = c->lend, n = 0u, next = 0u;
    bool open = true;
    for (uint32_t k = 0u; k < an; k++) {
        uint32_t a = RXC_S(c, at + 2u * k), b = RXC_S(c, at + 2u * k + 1u);
        if (a > next) rxc_push_merged(c, to, &n, next, unicode ? rxc_dec(a) : a - 1u);
        if (b >= max) {
            open = false;
            break;
        }
        next = unicode ? rxc_inc(b) : b + 1u;
    }
    if (open && (an == 0u || RXC_S(c, at + 2u * (an - 1u) + 1u) < max)) rxc_push_merged(c, to, &n, next, max);
    if (c->fail) return;
    rxc_lreplace1(c, to, n);
}

// The pairs of A − B (sorted lists at `at` and `bt`) out at `to`.
UKL_INLINE uint32_t rxc_diff_into(UKL_PRIVATE RxC* c, uint32_t at, uint32_t an, uint32_t bt, uint32_t bn, uint32_t to) {
    uint32_t j = 0u, n = 0u;
    for (uint32_t i = 0u; i < an; i++) {
        uint32_t a0 = RXC_S(c, at + 2u * i), a1 = RXC_S(c, at + 2u * i + 1u);
        while (j < bn && RXC_S(c, bt + 2u * j + 1u) < a0) j++;
        uint32_t k = j;
        bool done = false;
        while (k < bn && RXC_S(c, bt + 2u * k) <= a1) {
            uint32_t b0 = RXC_S(c, bt + 2u * k), b1 = RXC_S(c, bt + 2u * k + 1u);
            if (b0 > a0) rxc_push_merged(c, to, &n, a0, b0 - 1u);
            if (b1 >= a1) {
                done = true;
                break;
            }
            a0 = b1 + 1u;
            k++;
        }
        if (!done) rxc_push_merged(c, to, &n, a0, a1);
    }
    return n;
}

// The top two lists, A below B: A ∩ B, A − B, or their symmetric difference, as one.
UKL_INLINE void rxc_lop(UKL_PRIVATE RxC* c, uint32_t op) {
    if (c->fail) return;
    uint32_t bt = rxc_top_at(c), bn = rxc_top_n(c), below = RXC_S(c, c->ltop + 1u);
    uint32_t at = below + 2u, an = RXC_S(c, below), to = c->lend, n = 0u;
    if (op == RXC_OP_XOR) {
        // (A − B) ∪ (B − A): each into its own list, then their union.
        uint32_t first = to, n1 = rxc_diff_into(c, at, an, bt, bn, first);
        uint32_t second = first + 2u * n1 + 2u, n2 = rxc_diff_into(c, bt, bn, at, an, second);
        uint32_t third = second + 2u * n2 + 2u;
        n = rxc_merge(c, first, n1, second, n2, third);
        if (c->fail) return;
        rxc_lreplace2(c, third, n);
        return;
    }
    if (op == RXC_OP_MINUS) {
        n = rxc_diff_into(c, at, an, bt, bn, to);
        if (c->fail) return;
        rxc_lreplace2(c, to, n);
        return;
    }
    uint32_t i = 0u, j = 0u;
    while (i < an && j < bn) {
        uint32_t a0 = RXC_S(c, at + 2u * i), a1 = RXC_S(c, at + 2u * i + 1u), b0 = RXC_S(c, bt + 2u * j), b1 = RXC_S(c, bt + 2u * j + 1u);
        uint32_t lo = a0 > b0 ? a0 : b0, hi = a1 < b1 ? a1 : b1;
        if (lo <= hi) rxc_push_merged(c, to, &n, lo, hi);
        if (a1 < b1) i++;
        else j++;
    }
    if (c->fail) return;
    rxc_lreplace2(c, to, n);
}

// Pair `i` of the `m` at `at` before pair `j`, by first then last.
UKL_INLINE bool rxc_pair_lt(UKL_PRIVATE const RxC* c, uint32_t at, uint32_t i, uint32_t j) {
    uint32_t a = RXC_S(c, at + 2u * i), b = RXC_S(c, at + 2u * j);
    return a < b || (a == b && RXC_S(c, at + 2u * i + 1u) < RXC_S(c, at + 2u * j + 1u));
}

UKL_INLINE void rxc_pair_swap(UKL_PRIVATE RxC* c, uint32_t at, uint32_t i, uint32_t j) {
    uint32_t a = RXC_S(c, at + 2u * i), b = RXC_S(c, at + 2u * i + 1u);
    RXC_S(c, at + 2u * i) = RXC_S(c, at + 2u * j);
    RXC_S(c, at + 2u * i + 1u) = RXC_S(c, at + 2u * j + 1u);
    RXC_S(c, at + 2u * j) = a;
    RXC_S(c, at + 2u * j + 1u) = b;
}

UKL_INLINE void rxc_sift(UKL_PRIVATE RxC* c, uint32_t at, uint32_t root, uint32_t end) {
    for (;;) {
        uint32_t child = 2u * root + 1u;
        if (child >= end) break;
        if (child + 1u < end && rxc_pair_lt(c, at, child, child + 1u)) child++;
        if (!rxc_pair_lt(c, at, root, child)) break;
        rxc_pair_swap(c, at, root, child);
        root = child;
    }
}

// Heapsort of `m` pairs at `at`.
UKL_INLINE void rxc_sort_pairs(UKL_PRIVATE RxC* c, uint32_t at, uint32_t m) {
    for (uint32_t k = m / 2u; k > 0u; k--) rxc_sift(c, at, k - 1u, m);
    for (uint32_t end = m; end > 1u; end--) {
        rxc_pair_swap(c, at, 0u, end - 1u);
        rxc_sift(c, at, 0u, end - 1u);
    }
}

// One added pair at `adds` (`*m` there so far).
UKL_INLINE void rxc_add_pair(UKL_PRIVATE RxC* c, uint32_t adds, UKL_PRIVATE uint32_t* m, uint32_t a, uint32_t b) {
    if (c->fail) return;
    if ((uint64_t)adds + 2u * (uint64_t)*m + 2u > (uint64_t)c->scap) {
        rxc_fail(c, RXC_FAIL_SHORT);
        return;
    }
    RXC_S(c, adds + 2u * *m) = a;
    RXC_S(c, adds + 2u * *m + 1u) = b;
    *m += 1u;
}

// The top list closed under simple case folding: Unicode's, or ASCII's letters.
UKL_INLINE void rxc_lfold(UKL_PRIVATE RxC* c, bool unicode) {
    if (c->fail) return;
    uint32_t at = rxc_top_at(c), an = rxc_top_n(c), adds = c->lend, m = 0u;
    for (uint32_t k = 0u; k < an; k++) {
        uint32_t a = RXC_S(c, at + 2u * k), b = RXC_S(c, at + 2u * k + 1u);
        if (unicode) {
            uint32_t lo = 0u, hi = RXT_FOLD_N;
            while (lo < hi) {
                uint32_t mid = (lo + hi) / 2u;
                if (RXT_FOLD[4u * mid] < a) lo = mid + 1u;
                else hi = mid;
            }
            while (lo < RXT_FOLD_N && RXT_FOLD[4u * lo] <= b) {
                for (uint32_t j = 1u; j < 4u; j++) {
                    uint32_t f = RXT_FOLD[4u * lo + j];
                    if (f != NONE) rxc_add_pair(c, adds, &m, f, f);
                }
                lo++;
            }
        } else {
            uint32_t lo = a > 0x61u ? a : 0x61u, hi = b < 0x7Au ? b : 0x7Au;
            if (lo <= hi) rxc_add_pair(c, adds, &m, lo - 32u, hi - 32u);
            lo = a > 0x41u ? a : 0x41u;
            hi = b < 0x5Au ? b : 0x5Au;
            if (lo <= hi) rxc_add_pair(c, adds, &m, lo + 32u, hi + 32u);
        }
        if (c->fail) return;
    }
    if (m == 0u) return;
    rxc_sort_pairs(c, adds, m);
    // The additions, merged, as a list; then the two lists' union.
    uint32_t merged = adds + 2u * m, n = 0u;
    for (uint32_t k = 0u; k < m; k++) rxc_push_merged(c, merged, &n, RXC_S(c, adds + 2u * k), RXC_S(c, adds + 2u * k + 1u));
    rxc_lpush_from(c, merged, n);
    rxc_lunion(c);
}

// The top list folded (under `i`) and negated; a byte class that is not ASCII is refused (UTF-8 mode).
UKL_INLINE void rxc_fold_and_negate(UKL_PRIVATE RxC* c, bool unicode, bool negated) {
    if ((c->flags & RXC_F_I) != 0u) rxc_lfold(c, unicode);
    if (negated) rxc_lnegate(c, unicode);
    if (c->fail) return;
    if (!unicode) {
        uint32_t at = rxc_top_at(c), an = rxc_top_n(c);
        if (an > 0u && RXC_S(c, at + 2u * (an - 1u) + 1u) > 0x7Fu) rxc_fail(c, RXC_FAIL_REFUSED);
    }
}

// The top two lists swapped.
UKL_INLINE void rxc_lswap(UKL_PRIVATE RxC* c) {
    if (c->fail) return;
    uint32_t bt = rxc_top_at(c), bn = rxc_top_n(c), below = RXC_S(c, c->ltop + 1u), an = RXC_S(c, below), to = c->lend;
    if (!rxc_lroom(c, 2u * ((uint64_t)an + bn) + 4u)) return;
    for (uint32_t k = 0u; k < 2u * bn; k++) RXC_S(c, to + k) = RXC_S(c, bt + k);
    for (uint32_t k = 0u; k < 2u * an; k++) RXC_S(c, to + 2u * bn + k) = RXC_S(c, below + 2u + k);
    rxc_lpop(c);
    rxc_lpop(c);
    rxc_lpush_from(c, to, bn);
    rxc_lpush_from(c, to + 2u * bn, an);
}

// ---- classes: the named ones ----------------------------------------------------------------------------------------

// `\d`, `\s`, `\w` and their negations.
UKL_INLINE void rxc_perl_class(UKL_PRIVATE RxC* c, uint32_t ch) {
    bool neg = ch < 0x60u;
    uint32_t k = ch | 0x20u;
    if ((c->flags & RXC_F_UNI) != 0u) {
        rxc_lpush_set(c, k == 'd' ? RXT_SET_DIGIT : k == 's' ? RXT_SET_SPACE : RXT_SET_WORD);
        if (neg) rxc_lnegate(c, true);
        return;
    }
    if (neg) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    if (k == 'd') {
        rxc_lpush_range(c, 0x30u, 0x39u);
    } else if (k == 's') {
        rxc_lpush_range(c, 9u, 0x0Du);
        rxc_lpush_range(c, 0x20u, 0x20u);
        rxc_lunion(c);
    } else {
        rxc_lpush_range(c, 0x30u, 0x39u);
        rxc_lpush_range(c, 0x41u, 0x5Au);
        rxc_lunion(c);
        rxc_lpush_range(c, 0x5Fu, 0x5Fu);
        rxc_lunion(c);
        rxc_lpush_range(c, 0x61u, 0x7Au);
        rxc_lunion(c);
    }
}

// The name's characters `a..b` (scratch words) normalized (`symbolic_name_normalize`), as bytes one a word at `to`:
// their count.
UKL_INLINE uint32_t rxc_normalize(UKL_PRIVATE RxC* c, uint32_t a, uint32_t b, uint32_t to) {
    // Its UTF-8, a byte a word, first.
    uint32_t len = 0u;
    for (uint32_t k = a; k < b; k++) {
        uint32_t u = 0u, n = text_utf8(RXC_S(c, k), &u);
        for (uint32_t j = 0u; j < n; j++) RXC_S(c, to + len++) = u >> (8u * j) & 0xFFu;
    }
    uint32_t start = 0u;
    bool is = false;
    if (len >= 2u) {
        uint32_t x = RXC_S(c, to), y = RXC_S(c, to + 1u);
        is = (x == 'i' || x == 'I') && (y == 's' || y == 'S');
        if (is) start = 2u;
    }
    uint32_t w = 0u;
    for (uint32_t k = start; k < len; k++) {
        uint32_t x = RXC_S(c, to + k);
        if (x == ' ' || x == '_' || x == '-') continue;
        if (x >= 'A' && x <= 'Z') RXC_S(c, to + w++) = x + 32u;
        else if (x <= 0x7Fu) RXC_S(c, to + w++) = x;
    }
    if (is && w == 1u && RXC_S(c, to) == 'c') {
        RXC_S(c, to) = 'i';
        RXC_S(c, to + 1u) = 's';
        RXC_S(c, to + 2u) = 'c';
        w = 3u;
    }
    return w;
}

// Whether the `n` bytes at scratch word `at` are the `len` bytes of `k`.
UKL_INLINE bool rxc_name_is(UKL_PRIVATE const RxC* c, uint32_t at, uint32_t n, uint64_t k, uint32_t len) {
    if (n != len) return false;
    for (uint32_t j = 0u; j < n; j++) {
        if (RXC_S(c, at + j) != (uint32_t)(k >> (8u * j) & 0xFFu)) return false;
    }
    return true;
}

// How the normalized name at `at` (`n` bytes) orders against `RXT_NAMES[off..off + len]`: -1, 0 or 1.
UKL_INLINE int32_t rxc_cmp_name(UKL_PRIVATE const RxC* c, uint32_t at, uint32_t n, uint32_t off, uint32_t len) {
    uint32_t m = n < len ? n : len;
    for (uint32_t k = 0u; k < m; k++) {
        uint32_t x = RXC_S(c, at + k), y = RXT_NAMES[off + k];
        if (x != y) return x < y ? -1 : 1;
    }
    return n < len ? -1 : n > len ? 1 : 0;
}

// A property's id by its normalized alias (NONE: none).
UKL_INLINE uint32_t rxc_prop_of(UKL_PRIVATE const RxC* c, uint32_t at, uint32_t n) {
    uint32_t lo = 0u, hi = RXT_PROPS_N;
    while (lo < hi) {
        uint32_t m = (lo + hi) / 2u;
        int32_t o = rxc_cmp_name(c, at, n, RXT_PROPS[3u * m], RXT_PROPS[3u * m + 1u]);
        if (o > 0) lo = m + 1u;
        else if (o < 0) hi = m;
        else return RXT_PROPS[3u * m + 2u];
    }
    return NONE;
}

// A value's row by its property and normalized alias (NONE: the alias names none).
UKL_INLINE uint32_t rxc_value_row(UKL_PRIVATE const RxC* c, uint32_t prop, uint32_t at, uint32_t n) {
    uint32_t lo = 0u, hi = RXT_VALUES_N;
    while (lo < hi) {
        uint32_t m = (lo + hi) / 2u, p = RXT_VALUES[4u * m];
        int32_t o = p != prop ? (prop > p ? 1 : -1) : rxc_cmp_name(c, at, n, RXT_VALUES[4u * m + 1u], RXT_VALUES[4u * m + 2u]);
        if (o > 0) lo = m + 1u;
        else if (o < 0) hi = m;
        else return m;
    }
    return NONE;
}

// A general category by its normalized value: pushed (1), or none named (0); refused where it names one with no set.
UKL_INLINE uint32_t rxc_gencat(UKL_PRIVATE RxC* c, uint32_t at, uint32_t n) {
    if (rxc_name_is(c, at, n, RXC_K('a', 'n', 'y', 0, 0, 0, 0, 0), 3u)) {
        rxc_lpush_range(c, 0u, 0x10FFFFu);
        return 1u;
    }
    if (rxc_name_is(c, at, n, RXC_K('a', 's', 'c', 'i', 'i', 0, 0, 0), 5u)) {
        rxc_lpush_range(c, 0u, 0x7Fu);
        return 1u;
    }
    if (rxc_name_is(c, at, n, RXC_K('a', 's', 's', 'i', 'g', 'n', 'e', 'd'), 8u)) {
        rxc_lpush_set(c, RXT_SET_UNASSIGNED);
        rxc_lnegate(c, true);
        return 1u;
    }
    uint32_t row = rxc_value_row(c, RXT_PROP_GC, at, n);
    if (row == NONE) return 0u;
    uint32_t id = RXT_VALUES[4u * row + 3u];
    if (id == NONE) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return 1u;
    }
    rxc_lpush_set(c, id);
    return 1u;
}

// `\pL`, `\p{Greek}`, `\p{Alphabetic}` (`ClassQuery::Binary`): the name's characters `a..b`.
UKL_INLINE void rxc_binary_query(UKL_PRIVATE RxC* c, uint32_t a, uint32_t b) {
    uint32_t at = c->name + (b - a) + 2u, n = rxc_normalize(c, a, b, at);
    if (!rxc_name_is(c, at, n, RXC_K('c', 'f', 0, 0, 0, 0, 0, 0), 2u) && !rxc_name_is(c, at, n, RXC_K('s', 'c', 0, 0, 0, 0, 0, 0), 2u) &&
        !rxc_name_is(c, at, n, RXC_K('l', 'c', 0, 0, 0, 0, 0, 0), 2u)) {
        uint32_t prop = rxc_prop_of(c, at, n);
        if (prop != NONE) {
            uint32_t set = RXT_PROP_SET[prop];
            if (set == NONE) rxc_fail(c, RXC_FAIL_REFUSED);
            else rxc_lpush_set(c, set);
            return;
        }
    }
    if (rxc_gencat(c, at, n) != 0u) return;
    uint32_t row = rxc_value_row(c, RXT_PROP_SC, at, n);
    if (row != NONE && RXT_VALUES[4u * row + 3u] != NONE) rxc_lpush_set(c, RXT_VALUES[4u * row + 3u]);
    else rxc_fail(c, RXC_FAIL_REFUSED);
}

// `\p{name=value}` (`ClassQuery::ByValue`): the name's characters `a..s`, the value's `v..b`.
UKL_INLINE void rxc_value_query(UKL_PRIVATE RxC* c, uint32_t a, uint32_t s, uint32_t v, uint32_t b) {
    uint32_t pa = c->name + (b - a) + 2u, pn = rxc_normalize(c, a, s, pa), prop = rxc_prop_of(c, pa, pn);
    if (prop == NONE) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    uint32_t va = pa + (pn > 1u ? pn : 1u), vn = rxc_normalize(c, v, b, va);
    if (prop == RXT_PROP_GC) {
        if (rxc_gencat(c, va, vn) == 0u) rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    uint32_t row = rxc_value_row(c, prop, va, vn);
    uint32_t id = row == NONE ? NONE : RXT_VALUES[4u * row + 3u];
    if (id == NONE) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    if (prop == RXT_PROP_AGE) {
        rxc_lpush_empty(c);
        for (uint32_t k = 0u; k <= id; k++) {
            rxc_lpush_set(c, RXT_AGES[k]);
            rxc_lunion(c);
        }
        return;
    }
    if (prop == RXT_PROP_SC || prop == RXT_PROP_SCX || prop == RXT_PROP_GCB || prop == RXT_PROP_SB || prop == RXT_PROP_WB) rxc_lpush_set(c, id);
    else rxc_fail(c, RXC_FAIL_REFUSED);
}

// `\p…` and `\P…` (`parse_unicode_class`, then `hir_unicode_class`), its list the stack's top.
UKL_INLINE void rxc_unicode_class(UKL_PRIVATE RxC* c) {
    bool negated = rxc_ch(c) == 'P';
    if (!rxc_bump_and_bump_space(c)) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    // The name's characters (as written, `x`'s white space skipped), and where `!=`, `:` or `=` splits it.
    uint32_t room = c->name, n = 0u;
    if (rxc_ch(c) == '{') {
        while (rxc_bump_and_bump_space(c) && rxc_ch(c) != '}') RXC_S(c, room + n++) = rxc_ch(c);
        if (rxc_eof(c)) {
            rxc_fail(c, RXC_FAIL_REFUSED);
            return;
        }
        rxc_bump(c);
    } else {
        if (rxc_ch(c) == '\\') {
            rxc_fail(c, RXC_FAIL_REFUSED);
            return;
        }
        RXC_S(c, room) = rxc_ch(c);
        rxc_bump_and_bump_space(c);
        if ((c->flags & RXC_F_UNI) == 0u) {
            rxc_fail(c, RXC_FAIL_REFUSED);
            return;
        }
        rxc_binary_query(c, room, room + 1u);
        rxc_fold_and_negate(c, true, negated);
        return;
    }
    if ((c->flags & RXC_F_UNI) == 0u) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    uint32_t split = NONE, skip = 0u;
    for (uint32_t k = 0u; k + 1u < n && split == NONE; k++) {
        if (RXC_S(c, room + k) == '!' && RXC_S(c, room + k + 1u) == '=') split = k;
    }
    if (split != NONE) {
        negated = !negated;
        skip = 2u;
    } else {
        for (uint32_t k = 0u; k < n && split == NONE; k++) {
            if (RXC_S(c, room + k) == ':') split = k;
        }
        for (uint32_t k = 0u; k < n && split == NONE; k++) {
            if (RXC_S(c, room + k) == '=') split = k;
        }
        skip = 1u;
    }
    if (split == NONE) rxc_binary_query(c, room, room + n);
    else rxc_value_query(c, room, room + split, room + split + skip, room + n);
    rxc_fold_and_negate(c, true, negated);
}

// ---- primitives (`parse_primitive`, `parse_escape`) -----------------------------------------------------------------

UKL_INLINE RxPrim rxc_prim(uint32_t kind, uint32_t ch, bool x) {
    RxPrim p;
    p.kind = kind;
    p.c = ch;
    p.x = x;
    return p;
}

// `\b{start}` and the like: its assertion, or NONE where it is none (the `{` left to be read).
UKL_INLINE uint32_t rxc_special_word_boundary(UKL_PRIVATE RxC* c) {
    uint32_t start = c->i;
    if (!rxc_bump_and_bump_space(c)) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return NONE;
    }
    uint32_t ch = rxc_ch(c);
    if (!(ch < 0x80u && (rxc_ascii_alpha(ch) || ch == '-'))) {
        c->i = start;
        return NONE;
    }
    // The word's first 12 bytes as two words, and its length.
    uint64_t k0 = 0u, k1 = 0u;
    uint32_t n = 0u;
    while (!rxc_eof(c)) {
        ch = rxc_ch(c);
        if (!(ch < 0x80u && (rxc_ascii_alpha(ch) || ch == '-'))) break;
        if (n < 8u) k0 |= (uint64_t)ch << (8u * n);
        else if (n < 12u) k1 |= (uint64_t)ch << (8u * (n - 8u));
        n++;
        rxc_bump_and_bump_space(c);
    }
    if (rxc_eof(c) || rxc_ch(c) != '}') {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return NONE;
    }
    rxc_bump(c);
    if (n == 5u && k0 == RXC_K('s', 't', 'a', 'r', 't', 0, 0, 0)) return RXC_A_WORD_START;
    if (n == 3u && k0 == RXC_K('e', 'n', 'd', 0, 0, 0, 0, 0)) return RXC_A_WORD_END;
    if (n == 10u && k0 == RXC_K('s', 't', 'a', 'r', 't', '-', 'h', 'a') && k1 == RXC_K('l', 'f', 0, 0, 0, 0, 0, 0)) return RXC_A_WORD_START_HALF;
    if (n == 8u && k0 == RXC_K('e', 'n', 'd', '-', 'h', 'a', 'l', 'f')) return RXC_A_WORD_END_HALF;
    rxc_fail(c, RXC_FAIL_REFUSED);
    return NONE;
}

// `\x`, `\u`, `\U`: their fixed digits or braces (`parse_hex`).
UKL_INLINE RxPrim rxc_hex(UKL_PRIVATE RxC* c, uint32_t kind) {
    RxPrim bad = rxc_prim(RXC_P_LIT, 0u, false);
    uint32_t digits = kind == 'x' ? 2u : kind == 'u' ? 4u : 8u;
    if (!rxc_bump_and_bump_space(c)) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return bad;
    }
    uint64_t v = 0u;
    if (rxc_ch(c) == '{') {
        bool any = false;
        while (rxc_bump_and_bump_space(c) && rxc_ch(c) != '}') {
            if (!rxc_is_hex(rxc_ch(c))) {
                rxc_fail(c, RXC_FAIL_REFUSED);
                return bad;
            }
            v = v * 16u + rxc_hex_val(rxc_ch(c));
            if (v > (1ull << 40)) v = 1ull << 40;
            any = true;
        }
        if (rxc_eof(c)) {
            rxc_fail(c, RXC_FAIL_REFUSED);
            return bad;
        }
        rxc_bump_and_bump_space(c);
        if (!any || v > 0x10FFFFu || (v >= 0xD800u && v < 0xE000u)) {
            rxc_fail(c, RXC_FAIL_REFUSED);
            return bad;
        }
        return rxc_prim(RXC_P_LIT, (uint32_t)v, false);
    }
    for (uint32_t k = 0u; k < digits; k++) {
        if (k > 0u && !rxc_bump_and_bump_space(c)) {
            rxc_fail(c, RXC_FAIL_REFUSED);
            return bad;
        }
        if (!rxc_is_hex(rxc_ch(c))) {
            rxc_fail(c, RXC_FAIL_REFUSED);
            return bad;
        }
        v = v * 16u + rxc_hex_val(rxc_ch(c));
    }
    rxc_bump_and_bump_space(c);
    if (v > 0x10FFFFu || (v >= 0xD800u && v < 0xE000u)) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return bad;
    }
    return rxc_prim(RXC_P_LIT, (uint32_t)v, kind == 'x');
}

UKL_INLINE RxPrim rxc_escape(UKL_PRIVATE RxC* c) {
    RxPrim bad = rxc_prim(RXC_P_LIT, 0u, false);
    if (!rxc_bump(c)) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return bad;
    }
    uint32_t ch = rxc_ch(c);
    if (ch >= '0' && ch <= '9') {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return bad;
    }
    if (ch == 'x' || ch == 'u' || ch == 'U') return rxc_hex(c, ch);
    if (ch == 'p' || ch == 'P') {
        rxc_unicode_class(c);
        return rxc_prim(RXC_P_CLASS, 0u, false);
    }
    if (ch == 'd' || ch == 's' || ch == 'w' || ch == 'D' || ch == 'S' || ch == 'W') {
        rxc_bump(c);
        rxc_perl_class(c, ch);
        return rxc_prim(RXC_P_CLASS, 0u, false);
    }
    rxc_bump(c);
    if (rxc_is_meta(ch) || rxc_is_escapeable(ch)) return rxc_prim(RXC_P_LIT, ch, false);
    if (ch == 'a') return rxc_prim(RXC_P_LIT, 7u, false);
    if (ch == 'f') return rxc_prim(RXC_P_LIT, 0x0Cu, false);
    if (ch == 't') return rxc_prim(RXC_P_LIT, 9u, false);
    if (ch == 'n') return rxc_prim(RXC_P_LIT, 10u, false);
    if (ch == 'r') return rxc_prim(RXC_P_LIT, 13u, false);
    if (ch == 'v') return rxc_prim(RXC_P_LIT, 0x0Bu, false);
    if (ch == 'A') return rxc_prim(RXC_P_LOOK, RXC_A_START_TEXT, false);
    if (ch == 'z') return rxc_prim(RXC_P_LOOK, RXC_A_END_TEXT, false);
    if (ch == 'b') {
        if (!rxc_eof(c) && rxc_ch(c) == '{') {
            uint32_t k = rxc_special_word_boundary(c);
            if (c->fail) return bad;
            if (k != NONE) return rxc_prim(RXC_P_LOOK, k, false);
        }
        return rxc_prim(RXC_P_LOOK, RXC_A_WORD, false);
    }
    if (ch == 'B') return rxc_prim(RXC_P_LOOK, RXC_A_NOT_WORD, false);
    if (ch == '<') return rxc_prim(RXC_P_LOOK, RXC_A_WORD_START, false);
    if (ch == '>') return rxc_prim(RXC_P_LOOK, RXC_A_WORD_END, false);
    rxc_fail(c, RXC_FAIL_REFUSED);
    return bad;
}

UKL_INLINE RxPrim rxc_primitive(UKL_PRIVATE RxC* c) {
    uint32_t ch = rxc_ch(c);
    if (ch == '\\') return rxc_escape(c);
    rxc_bump(c);
    if (ch == '.') return rxc_prim(RXC_P_DOT, 0u, false);
    if (ch == '^') return rxc_prim(RXC_P_LOOK, RXC_A_START_LINE, false);
    if (ch == '$') return rxc_prim(RXC_P_LOOK, RXC_A_END_LINE, false);
    return rxc_prim(RXC_P_LIT, ch, false);
}

// ---- classes: brackets (`parse_set_class`) --------------------------------------------------------------------------

// A literal of a class added to the top list (bytes mode: ASCII only).
UKL_INLINE void rxc_class_lit(UKL_PRIVATE RxC* c, uint32_t ch, bool unicode) {
    if (!unicode && ch > 0x7Fu) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    rxc_lpush_range(c, ch, ch);
    rxc_lunion(c);
}

UKL_INLINE RxPrim rxc_class_item(UKL_PRIVATE RxC* c) {
    if (rxc_ch(c) == '\\') return rxc_escape(c);
    uint32_t ch = rxc_ch(c);
    rxc_bump(c);
    return rxc_prim(RXC_P_LIT, ch, false);
}

// An item of a class, or a range of two (`parse_set_class_range`), added to the top list.
UKL_INLINE void rxc_class_range(UKL_PRIVATE RxC* c, bool unicode) {
    RxPrim p1 = rxc_class_item(c);
    if (c->fail) return;
    rxc_bump_space(c);
    if (rxc_eof(c)) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    if (rxc_ch(c) != '-' || rxc_peek_space(c) == ']' || rxc_peek_space(c) == '-') {
        if (p1.kind == RXC_P_LIT) rxc_class_lit(c, p1.c, unicode);
        else if (p1.kind == RXC_P_CLASS) rxc_lunion(c);
        else rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    if (!rxc_bump_and_bump_space(c)) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    RxPrim p2 = rxc_class_item(c);
    if (c->fail) return;
    if (p1.kind != RXC_P_LIT || p2.kind != RXC_P_LIT || p1.c > p2.c) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    if (!unicode && (p1.c > 0x7Fu || p2.c > 0x7Fu)) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    rxc_lpush_range(c, p1.c, p2.c);
    rxc_lunion(c);
}

// `[:alpha:]` within a class (`maybe_parse_ascii_class`): added to the top list (true), or none (the parser where it
// was).
UKL_INLINE bool rxc_ascii_class(UKL_PRIVATE RxC* c, bool unicode) {
    uint32_t start = c->i;
    if (!rxc_bump(c) || rxc_ch(c) != ':' || !rxc_bump(c)) {
        c->i = start;
        return false;
    }
    bool negated = false;
    if (rxc_ch(c) == '^') {
        negated = true;
        if (!rxc_bump(c)) {
            c->i = start;
            return false;
        }
    }
    uint32_t name_start = c->i;
    while (rxc_ch(c) != ':' && rxc_bump(c)) {
    }
    if (rxc_eof(c)) {
        c->i = start;
        return false;
    }
    uint32_t name_end = c->i;
    if (!rxc_bump_if(c, RXC_K(':', ']', 0, 0, 0, 0, 0, 0), 2u)) {
        c->i = start;
        return false;
    }
    uint32_t n = name_end - name_start;
    uint64_t k = 0u;
    for (uint32_t j = 0u; j < n && j < 8u; j++) k |= (uint64_t)rxc_pb(c, name_start + j) << (8u * j);
    // The class's ranges, as 4 pairs at most.
    uint32_t r[8];
    uint32_t m = 0u;
    if (n == 5u && k == RXC_K('a', 'l', 'n', 'u', 'm', 0, 0, 0)) {
        r[0] = 0x30u; r[1] = 0x39u; r[2] = 0x41u; r[3] = 0x5Au; r[4] = 0x61u; r[5] = 0x7Au; m = 3u;
    } else if (n == 5u && k == RXC_K('a', 'l', 'p', 'h', 'a', 0, 0, 0)) {
        r[0] = 0x41u; r[1] = 0x5Au; r[2] = 0x61u; r[3] = 0x7Au; m = 2u;
    } else if (n == 5u && k == RXC_K('a', 's', 'c', 'i', 'i', 0, 0, 0)) {
        r[0] = 0u; r[1] = 0x7Fu; m = 1u;
    } else if (n == 5u && k == RXC_K('b', 'l', 'a', 'n', 'k', 0, 0, 0)) {
        r[0] = 9u; r[1] = 9u; r[2] = 0x20u; r[3] = 0x20u; m = 2u;
    } else if (n == 5u && k == RXC_K('c', 'n', 't', 'r', 'l', 0, 0, 0)) {
        r[0] = 0u; r[1] = 0x1Fu; r[2] = 0x7Fu; r[3] = 0x7Fu; m = 2u;
    } else if (n == 5u && k == RXC_K('d', 'i', 'g', 'i', 't', 0, 0, 0)) {
        r[0] = 0x30u; r[1] = 0x39u; m = 1u;
    } else if (n == 5u && k == RXC_K('g', 'r', 'a', 'p', 'h', 0, 0, 0)) {
        r[0] = 0x21u; r[1] = 0x7Eu; m = 1u;
    } else if (n == 5u && k == RXC_K('l', 'o', 'w', 'e', 'r', 0, 0, 0)) {
        r[0] = 0x61u; r[1] = 0x7Au; m = 1u;
    } else if (n == 5u && k == RXC_K('p', 'r', 'i', 'n', 't', 0, 0, 0)) {
        r[0] = 0x20u; r[1] = 0x7Eu; m = 1u;
    } else if (n == 5u && k == RXC_K('p', 'u', 'n', 'c', 't', 0, 0, 0)) {
        r[0] = 0x21u; r[1] = 0x2Fu; r[2] = 0x3Au; r[3] = 0x40u; r[4] = 0x5Bu; r[5] = 0x60u; r[6] = 0x7Bu; r[7] = 0x7Eu; m = 4u;
    } else if (n == 5u && k == RXC_K('s', 'p', 'a', 'c', 'e', 0, 0, 0)) {
        r[0] = 9u; r[1] = 0x0Du; r[2] = 0x20u; r[3] = 0x20u; m = 2u;
    } else if (n == 5u && k == RXC_K('u', 'p', 'p', 'e', 'r', 0, 0, 0)) {
        r[0] = 0x41u; r[1] = 0x5Au; m = 1u;
    } else if (n == 4u && k == RXC_K('w', 'o', 'r', 'd', 0, 0, 0, 0)) {
        r[0] = 0x30u; r[1] = 0x39u; r[2] = 0x41u; r[3] = 0x5Au; r[4] = 0x5Fu; r[5] = 0x5Fu; r[6] = 0x61u; r[7] = 0x7Au; m = 4u;
    } else if (n == 6u && k == RXC_K('x', 'd', 'i', 'g', 'i', 't', 0, 0)) {
        r[0] = 0x30u; r[1] = 0x39u; r[2] = 0x41u; r[3] = 0x46u; r[4] = 0x61u; r[5] = 0x66u; m = 3u;
    } else {
        c->i = start;
        return false;
    }
    rxc_lpush_empty(c);
    for (uint32_t j = 0u; j < m; j++) {
        rxc_lpush_range(c, r[2u * j], r[2u * j + 1u]);
        rxc_lunion(c);
    }
    rxc_fold_and_negate(c, unicode, negated);
    rxc_lunion(c);
    return true;
}

// The class frames' word: [kind (0 open, else an op), negated, the enclosing union's items and height, the lhs's
// height, unused].
UKL_INLINE uint32_t rxc_class_frame(UKL_PRIVATE const RxC* c, uint32_t frames) { return c->classes + frames * RX_C_CLASS_WORDS; }

UKL_INLINE void rxc_class_frame_put(UKL_PRIVATE RxC* c, uint32_t f, uint32_t w0, uint32_t w1, uint32_t w2, uint32_t w3, uint32_t w4) {
    RXC_S(c, f) = w0;
    RXC_S(c, f + 1u) = w1;
    RXC_S(c, f + 2u) = w2;
    RXC_S(c, f + 3u) = w3;
    RXC_S(c, f + 4u) = w4;
    RXC_S(c, f + 5u) = 0u;
}

// A `[` opened: its frame, its union started with any `-`s and a first `]`.
UKL_INLINE void rxc_class_open(UKL_PRIVATE RxC* c, UKL_PRIVATE uint32_t* frames, UKL_PRIVATE uint32_t* items, UKL_PRIVATE uint32_t* hmax, bool unicode) {
    if (*frames > RX_C_NEST || !rxc_bump_and_bump_space(c)) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    uint32_t negated = 0u;
    if (rxc_ch(c) == '^') {
        if (!rxc_bump_and_bump_space(c)) {
            rxc_fail(c, RXC_FAIL_REFUSED);
            return;
        }
        negated = 1u;
    }
    rxc_class_frame_put(c, rxc_class_frame(c, *frames), 0u, negated, *items, *hmax, 0u);
    *frames += 1u;
    *items = 0u;
    *hmax = 0u;
    rxc_lpush_empty(c);
    while (c->fail == 0u && rxc_ch(c) == '-') {
        rxc_class_lit(c, '-', unicode);
        *items += 1u;
        if (!rxc_bump_and_bump_space(c)) {
            rxc_fail(c, RXC_FAIL_REFUSED);
            return;
        }
    }
    if (c->fail == 0u && *items == 0u && rxc_ch(c) == ']') {
        rxc_class_lit(c, ']', unicode);
        *items += 1u;
        if (!rxc_bump_and_bump_space(c)) rxc_fail(c, RXC_FAIL_REFUSED);
    }
}

// `pop_class_op`: where the frame on top is an operation, it applied to its lhs (the list below) and the union (the
// top list), both folded under `i`; the result's height.
UKL_INLINE uint32_t rxc_pop_op(UKL_PRIVATE RxC* c, UKL_PRIVATE uint32_t* frames, uint32_t rhs_h, bool unicode) {
    uint32_t f = rxc_class_frame(c, *frames - 1u), op = RXC_S(c, f);
    if (op == 0u) return rhs_h;
    uint32_t lh = RXC_S(c, f + 4u);
    *frames -= 1u;
    if ((c->flags & RXC_F_I) != 0u) {
        rxc_lfold(c, unicode);
        // Fold the lhs, below: swap it to the top and back.
        rxc_lswap(c);
        rxc_lfold(c, unicode);
        rxc_lswap(c);
    }
    rxc_lop(c, op);
    return 1u + (lh > rhs_h ? lh : rhs_h);
}

// A bracketed class, its list the stack's top: its AST's height.
UKL_INLINE uint32_t rxc_parse_set_class(UKL_PRIVATE RxC* c) {
    bool unicode = (c->flags & RXC_F_UNI) != 0u;
    uint32_t frames = 0u, items = 0u, hmax = 0u;
    rxc_class_open(c, &frames, &items, &hmax, unicode);
    while (c->fail == 0u) {
        rxc_bump_space(c);
        if (rxc_eof(c)) {
            rxc_fail(c, RXC_FAIL_REFUSED);
            break;
        }
        uint32_t ch = rxc_ch(c);
        if (ch == '[') {
            if (rxc_ascii_class(c, unicode)) {
                items++;
                continue;
            }
            rxc_class_open(c, &frames, &items, &hmax, unicode);
            continue;
        }
        if (ch == ']') {
            // The union ended, any operation before it applied, the bracket folded and negated.
            uint32_t uh = items >= 2u ? 1u + hmax : hmax, kind_h = rxc_pop_op(c, &frames, uh, unicode);
            frames--;
            uint32_t f = rxc_class_frame(c, frames), negated = RXC_S(c, f + 1u), pitems = RXC_S(c, f + 2u), phmax = RXC_S(c, f + 3u);
            rxc_bump(c);
            rxc_fold_and_negate(c, unicode, negated != 0u);
            uint32_t h = 1u + kind_h;
            if (frames == 0u) return h;
            rxc_lunion(c);
            items = pitems + 1u;
            hmax = phmax > h ? phmax : h;
            continue;
        }
        uint32_t pk = rxc_peek(c);
        uint32_t op = ch == '&' && pk == '&' ? RXC_OP_AND : ch == '-' && pk == '-' ? RXC_OP_MINUS : ch == '~' && pk == '~' ? RXC_OP_XOR : 0u;
        if (op != 0u) {
            c->i += 2u;
            uint32_t uh = items >= 2u ? 1u + hmax : hmax, lh = rxc_pop_op(c, &frames, uh, unicode);
            rxc_class_frame_put(c, rxc_class_frame(c, frames), op, 0u, 0u, 0u, lh);
            frames++;
            items = 0u;
            hmax = 0u;
            rxc_lpush_empty(c);
            continue;
        }
        rxc_class_range(c, unicode);
        items++;
    }
    return 0u;
}

// ---- regex-automata's `Utf8Compiler` and regex-syntax's `Utf8Sequences` ----------------------------------------------

UKL_INLINE uint32_t rxc_node(UKL_PRIVATE const RxC* c, uint32_t k) { return c->nodes + k * RX_C_NODE; }

// `set_last_transition`.
UKL_INLINE void rxc_freeze(UKL_PRIVATE RxC* c, uint32_t nd, uint32_t next) {
    if (RXC_S(c, nd + 1u) != 0u) {
        uint32_t k = RXC_S(c, nd);
        RXC_S(c, nd + 4u + 3u * k) = RXC_S(c, nd + 2u);
        RXC_S(c, nd + 4u + 3u * k + 1u) = RXC_S(c, nd + 3u);
        RXC_S(c, nd + 4u + 3u * k + 2u) = next;
        RXC_S(c, nd) = k + 1u;
        RXC_S(c, nd + 1u) = 0u;
    }
}

// `Utf8Compiler::compile`: a node's transitions as a sparse state, or the same one this class made already.
UKL_INLINE uint32_t rxc_utf8_compile(UKL_PRIVATE RxC* c, uint32_t tr, uint32_t count) {
    uint64_t h = 14695981039346656037ull;
    for (uint32_t k = 0u; k < 3u * count; k++) h = (h ^ (uint64_t)RXC_S(c, tr + k)) * 1099511628211ull;
    uint32_t slot = c->cache + 2u * (uint32_t)(h % (uint64_t)RX_C_CACHE);
    if (RXC_S(c, slot) == c->version) {
        uint32_t sid = RXC_S(c, slot + 1u), w = rxc_fw(sid, 0u), at = RXC_O(c, w + 2u);
        bool same = RXC_O(c, w + 1u) == count;
        for (uint32_t k = 0u; same && k < 3u * count; k++) same = RXC_O(c, at + k) == RXC_S(c, tr + k);
        if (same) return sid;
    }
    uint32_t sid = rxc_sparse(c, tr, count);
    if (c->fail) return NONE;
    RXC_S(c, slot) = c->version;
    RXC_S(c, slot + 1u) = sid;
    return sid;
}

// `Utf8Compiler::compile_from`.
UKL_INLINE void rxc_compile_from(UKL_PRIVATE RxC* c, uint32_t from, UKL_PRIVATE uint32_t* un, uint32_t target) {
    uint32_t next = target;
    while (from + 1u < *un) {
        *un -= 1u;
        uint32_t nd = rxc_node(c, *un);
        rxc_freeze(c, nd, next);
        next = rxc_utf8_compile(c, nd + 4u, RXC_S(c, nd));
        if (c->fail) return;
    }
    rxc_freeze(c, rxc_node(c, *un - 1u), next);
}

// `Utf8Compiler::add`: a sequence of `len` byte ranges (`qa..qb`).
UKL_INLINE void rxc_utf8_add(UKL_PRIVATE RxC* c, UKL_PRIVATE const uint32_t* qa, UKL_PRIVATE const uint32_t* qb, uint32_t len, UKL_PRIVATE uint32_t* un, uint32_t target) {
    uint32_t prefix = 0u;
    while (prefix < len && prefix < *un) {
        uint32_t nd = rxc_node(c, prefix);
        if (RXC_S(c, nd + 1u) != 0u && RXC_S(c, nd + 2u) == qa[prefix] && RXC_S(c, nd + 3u) == qb[prefix]) prefix++;
        else break;
    }
    rxc_compile_from(c, prefix, un, target);
    if (c->fail) return;
    // `add_suffix`.
    uint32_t last = rxc_node(c, *un - 1u);
    RXC_S(c, last + 1u) = 1u;
    RXC_S(c, last + 2u) = qa[prefix];
    RXC_S(c, last + 3u) = qb[prefix];
    for (uint32_t j = prefix + 1u; j < len; j++) {
        uint32_t nd = rxc_node(c, *un);
        RXC_S(c, nd) = 0u;
        RXC_S(c, nd + 1u) = 1u;
        RXC_S(c, nd + 2u) = qa[j];
        RXC_S(c, nd + 3u) = qb[j];
        *un += 1u;
    }
}

// A class of `an` ranges at `at` (past ASCII) as states to `target`: its start.
UKL_INLINE uint32_t rxc_utf8_class(UKL_PRIVATE RxC* c, uint32_t at, uint32_t an, uint32_t target) {
    // A new version for this class's entries; the entries written first, at a compile's first.
    if (c->version == 0u) {
        for (uint32_t k = 0u; k < 2u * RX_C_CACHE; k++) RXC_S(c, c->cache + k) = 0u;
    }
    c->version++;
    // The uncompiled nodes: the root, empty.
    uint32_t un = 1u, root = rxc_node(c, 0u);
    RXC_S(c, root) = 0u;
    RXC_S(c, root + 1u) = 0u;
    uint32_t ss[16], se[16], qa[4], qb[4];
    for (uint32_t k = 0u; k < an && c->fail == 0u; k++) {
        uint32_t sn = 1u;
        ss[0] = RXC_S(c, at + 2u * k);
        se[0] = RXC_S(c, at + 2u * k + 1u);
        // Each sequence of the range (`Utf8Sequences::next`).
        while (sn > 0u && c->fail == 0u) {
            sn--;
            uint32_t s = ss[sn], e = se[sn];
            bool more = true;
            while (more) {
                more = false;
                if (s < 0xE000u && e > 0xD7FFu) {
                    ss[sn] = 0xE000u;
                    se[sn] = e;
                    sn++;
                    e = 0xD7FFu;
                    more = true;
                    continue;
                }
                if (s > e) break;
                bool split = false;
                for (uint32_t i = 1u; i < 4u && !split; i++) {
                    uint32_t max = i == 1u ? 0x7Fu : i == 2u ? 0x7FFu : 0xFFFFu;
                    if (s <= max && max < e) {
                        ss[sn] = max + 1u;
                        se[sn] = e;
                        sn++;
                        e = max;
                        split = true;
                    }
                }
                if (split) {
                    more = true;
                    continue;
                }
                if (e <= 0x7Fu) {
                    qa[0] = s;
                    qb[0] = e;
                    rxc_utf8_add(c, qa, qb, 1u, &un, target);
                    break;
                }
                for (uint32_t i = 1u; i < 4u && !split; i++) {
                    uint32_t m = (1u << (6u * i)) - 1u;
                    if ((s & ~m) != (e & ~m)) {
                        if ((s & m) != 0u) {
                            ss[sn] = (s | m) + 1u;
                            se[sn] = e;
                            sn++;
                            e = s | m;
                            split = true;
                        } else if ((e & m) != m) {
                            ss[sn] = e & ~m;
                            se[sn] = e;
                            sn++;
                            e = (e & ~m) - 1u;
                            split = true;
                        }
                    }
                }
                if (split) {
                    more = true;
                    continue;
                }
                uint32_t ua = 0u, ub = 0u, la = text_utf8(s, &ua);
                text_utf8(e, &ub);
                for (uint32_t j = 0u; j < la; j++) {
                    qa[j] = ua >> (8u * j) & 0xFFu;
                    qb[j] = ub >> (8u * j) & 0xFFu;
                }
                rxc_utf8_add(c, qa, qb, la, &un, target);
            }
        }
    }
    if (c->fail) return NONE;
    // `finish`: everything compiled, then the root.
    rxc_compile_from(c, 0u, &un, target);
    if (c->fail) return NONE;
    return rxc_utf8_compile(c, root + 4u, RXC_S(c, root));
}

// The top list (a class) as states, popped: FAIL for an empty class; one sparse state for ASCII; else regex-automata's
// `Utf8Compiler` over each range's UTF-8 sequences.
UKL_INLINE RxFrag rxc_class_frag(UKL_PRIVATE RxC* c) {
    RxFrag bad = rxc_frag(0u, 0u, NONE, NONE, 0u, 0u, 0u);
    if (c->fail) return bad;
    uint32_t at = rxc_top_at(c), an = rxc_top_n(c);
    if (an == 0u) {
        rxc_lpop(c);
        uint32_t s = rxc_emit(c, RX_S_FAIL, 0u, 0u, 0u);
        return rxc_frag(s, s, NONE, NONE, NONE, NONE, 0u);
    }
    uint32_t min = rxc_utf8_len(RXC_S(c, at)), max = rxc_utf8_len(RXC_S(c, at + 2u * an - 1u));
    uint32_t target = rxc_emit(c, RX_S_EMPTY, NONE, 0u, 0u), hole = rxc_fw(target, 1u), start;
    if (c->fail) return bad;
    if (RXC_S(c, at + 2u * an - 1u) <= 0x7Fu) {
        uint32_t tr = c->nodes;
        for (uint32_t k = 0u; k < an; k++) {
            RXC_S(c, tr + 3u * k) = RXC_S(c, at + 2u * k);
            RXC_S(c, tr + 3u * k + 1u) = RXC_S(c, at + 2u * k + 1u);
            RXC_S(c, tr + 3u * k + 2u) = target;
        }
        start = rxc_sparse(c, tr, an);
    } else {
        start = rxc_utf8_class(c, at, an, target);
    }
    if (c->fail) return bad;
    rxc_lpop(c);
    return rxc_frag(target, start, hole, hole, min, max, 0u);
}

// ---- an item's fragment ---------------------------------------------------------------------------------------------

// A primitive outside a class: its fragment.
UKL_INLINE RxFrag rxc_prim_frag(UKL_PRIVATE RxC* c, RxPrim p) {
    RxFrag bad = rxc_frag(0u, 0u, NONE, NONE, 0u, 0u, 0u);
    bool unicode = (c->flags & RXC_F_UNI) != 0u;
    if (c->fail) return bad;
    if (p.kind == RXC_P_LIT) {
        // A `\xHH` past ASCII is a byte, refused in UTF-8 mode.
        if (!unicode && p.x && p.c > 0x7Fu) {
            rxc_fail(c, RXC_FAIL_REFUSED);
            return bad;
        }
        if ((c->flags & RXC_F_I) != 0u) {
            bool folds;
            if (unicode) {
                uint32_t lo = 0u, hi = RXT_FOLD_N;
                while (lo < hi) {
                    uint32_t mid = (lo + hi) / 2u;
                    if (RXT_FOLD[4u * mid] < p.c) lo = mid + 1u;
                    else hi = mid;
                }
                folds = lo < RXT_FOLD_N && RXT_FOLD[4u * lo] == p.c;
            } else {
                folds = p.c < 0x80u && rxc_ascii_alpha(p.c);
            }
            if (folds) {
                rxc_lpush_range(c, p.c, p.c);
                rxc_lfold(c, unicode);
                return rxc_class_frag(c);
            }
        }
        return rxc_literal(c, p.c);
    }
    if (p.kind == RXC_P_DOT) {
        if (!unicode) {
            rxc_fail(c, RXC_FAIL_REFUSED);
            return bad;
        }
        rxc_lpush_range(c, 0u, 0x10FFFFu);
        if ((c->flags & RXC_F_S) == 0u) {
            rxc_lpush_range(c, 0x0Au, 0x0Au);
            rxc_lop(c, RXC_OP_MINUS);
            if ((c->flags & RXC_F_CRLF) != 0u) {
                rxc_lpush_range(c, 0x0Du, 0x0Du);
                rxc_lop(c, RXC_OP_MINUS);
            }
        }
        return rxc_class_frag(c);
    }
    if (p.kind == RXC_P_LOOK) {
        bool m = (c->flags & RXC_F_M) != 0u, crlf = (c->flags & RXC_F_CRLF) != 0u;
        uint32_t a = p.c, l;
        if (a == RXC_A_START_LINE) l = m ? (crlf ? RX_L_START_CRLF : RX_L_START_LF) : RX_L_START;
        else if (a == RXC_A_END_LINE) l = m ? (crlf ? RX_L_END_CRLF : RX_L_END_LF) : RX_L_END;
        else if (a == RXC_A_START_TEXT) l = RX_L_START;
        else if (a == RXC_A_END_TEXT) l = RX_L_END;
        else if (a == RXC_A_WORD) l = unicode ? RX_L_WORD_UNICODE : RX_L_WORD_ASCII;
        else if (a == RXC_A_NOT_WORD) l = unicode ? RX_L_WORD_UNICODE_NEGATE : RX_L_WORD_ASCII_NEGATE;
        else if (a == RXC_A_WORD_START) l = unicode ? RX_L_WORD_START_UNICODE : RX_L_WORD_START_ASCII;
        else if (a == RXC_A_WORD_END) l = unicode ? RX_L_WORD_END_UNICODE : RX_L_WORD_END_ASCII;
        else if (a == RXC_A_WORD_START_HALF) l = unicode ? RX_L_WORD_START_HALF_UNICODE : RX_L_WORD_START_HALF_ASCII;
        else l = unicode ? RX_L_WORD_END_HALF_UNICODE : RX_L_WORD_END_HALF_ASCII;
        return rxc_look(c, l);
    }
    return rxc_class_frag(c);
}

// ---- the parse (`ParserI::parse_with_comments`) ---------------------------------------------------------------------

UKL_INLINE void rxc_uncounted(UKL_PRIVATE RxC* c) {
    uint32_t ch = rxc_ch(c), rmin = ch == '+' ? 1u : 0u, rmax = ch == '?' ? 1u : NONE;
    if (c->lv.last != RXC_LAST_FRAG) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    bool greedy = true;
    if (rxc_bump(c) && rxc_ch(c) == '?') {
        greedy = false;
        rxc_bump(c);
    }
    if ((c->flags & RXC_F_SWAP) != 0u) greedy = !greedy;
    c->lv.l = rxc_repeat(c, c->lv.l, rmin, rmax, greedy);
}

// regex-syntax's `parse_decimal`: NONE for no digits (past 32 bits: refused).
UKL_INLINE uint32_t rxc_decimal(UKL_PRIVATE RxC* c) {
    while (!rxc_eof(c) && rxc_is_ws(rxc_ch(c))) rxc_bump(c);
    uint64_t v = 0u;
    bool any = false, big = false;
    while (!rxc_eof(c) && rxc_ch(c) >= '0' && rxc_ch(c) <= '9') {
        v = v * 10u + (rxc_ch(c) - '0');
        if (v > 0xFFFFFFFFull) {
            big = true;
            v = 0x100000000ull;
        }
        any = true;
        rxc_bump_and_bump_space(c);
    }
    while (!rxc_eof(c) && rxc_is_ws(rxc_ch(c))) rxc_bump_and_bump_space(c);
    if (big) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return NONE;
    }
    return any ? (uint32_t)v : NONE;
}

UKL_INLINE void rxc_counted(UKL_PRIVATE RxC* c) {
    if (c->lv.last != RXC_LAST_FRAG || !rxc_bump_and_bump_space(c)) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    uint32_t lo = rxc_decimal(c), rmin, rmax;
    if (c->fail) return;
    if (rxc_eof(c)) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    if (rxc_ch(c) == ',') {
        if (!rxc_bump_and_bump_space(c)) {
            rxc_fail(c, RXC_FAIL_REFUSED);
            return;
        }
        if (rxc_ch(c) != '}') {
            uint32_t hi = rxc_decimal(c);
            if (c->fail) return;
            if (lo == NONE || hi == NONE) {
                rxc_fail(c, RXC_FAIL_REFUSED);
                return;
            }
            rmin = lo;
            rmax = hi;
        } else {
            if (lo == NONE) {
                rxc_fail(c, RXC_FAIL_REFUSED);
                return;
            }
            rmin = lo;
            rmax = NONE;
        }
    } else {
        if (lo == NONE) {
            rxc_fail(c, RXC_FAIL_REFUSED);
            return;
        }
        rmin = lo;
        rmax = lo;
    }
    if (rxc_eof(c) || rxc_ch(c) != '}') {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    bool greedy = true;
    if (rxc_bump_and_bump_space(c) && rxc_ch(c) == '?') {
        greedy = false;
        rxc_bump(c);
    }
    if (rmax != NONE && rmin > rmax) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    if ((c->flags & RXC_F_SWAP) != 0u) greedy = !greedy;
    c->lv.l = rxc_repeat(c, c->lv.l, rmin, rmax, greedy);
}

// The flags of `(?flags` to its `:` or `)`: the set and cleared masks, and `x`'s state (NONE: not written).
UKL_INLINE void rxc_parse_flags(UKL_PRIVATE RxC* c, UKL_PRIVATE uint32_t* on, UKL_PRIVATE uint32_t* off, UKL_PRIVATE uint32_t* x) {
    uint32_t seen = 0u;
    bool enable = true, neg = false, last_neg = false;
    *on = 0u;
    *off = 0u;
    *x = NONE;
    for (;;) {
        uint32_t ch = rxc_ch(c);
        if (ch == ':' || ch == ')') break;
        if (ch == '-') {
            if (neg) {
                rxc_fail(c, RXC_FAIL_REFUSED);
                return;
            }
            neg = true;
            enable = false;
            last_neg = true;
        } else {
            last_neg = false;
            uint32_t bit, k;
            if (ch == 'i') { bit = RXC_F_I; k = 0u; }
            else if (ch == 'm') { bit = RXC_F_M; k = 1u; }
            else if (ch == 's') { bit = RXC_F_S; k = 2u; }
            else if (ch == 'U') { bit = RXC_F_SWAP; k = 3u; }
            else if (ch == 'u') { bit = RXC_F_UNI; k = 4u; }
            else if (ch == 'R') { bit = RXC_F_CRLF; k = 5u; }
            else if (ch == 'x') { bit = 0u; k = 6u; }
            else {
                rxc_fail(c, RXC_FAIL_REFUSED);
                return;
            }
            if ((seen & (1u << k)) != 0u) {
                rxc_fail(c, RXC_FAIL_REFUSED);
                return;
            }
            seen |= 1u << k;
            if (k == 6u) *x = enable ? 1u : 0u;
            else if (enable) *on |= bit;
            else *off |= bit;
        }
        if (!rxc_bump(c)) {
            rxc_fail(c, RXC_FAIL_REFUSED);
            return;
        }
    }
    // A dangling `-`; `(?)`: no flags, a repetition missing its item.
    if (last_neg || (seen == 0u && !neg && rxc_ch(c) == ')')) rxc_fail(c, RXC_FAIL_REFUSED);
}

// A capture's name to its `>`, checked (`parse_capture_name`), and none like it before.
UKL_INLINE void rxc_capture_name(UKL_PRIVATE RxC* c) {
    if (rxc_eof(c)) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    uint32_t start = c->i;
    for (;;) {
        if (rxc_ch(c) == '>') break;
        if (!rxc_is_capture_char(rxc_ch(c), c->i == start)) {
            rxc_fail(c, RXC_FAIL_REFUSED);
            return;
        }
        if (!rxc_bump(c)) break;
    }
    uint32_t end = c->i;
    if (rxc_eof(c)) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    rxc_bump(c);
    if (end == start) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    for (uint32_t k = 0u; k < c->nnames; k++) {
        uint32_t a = RXC_S(c, c->names + 3u * k), b = RXC_S(c, c->names + 3u * k + 1u);
        bool same = b - a == end - start;
        for (uint32_t j = 0u; same && j < end - start; j++) same = rxc_pb(c, a + j) == rxc_pb(c, start + j);
        if (same) {
            rxc_fail(c, RXC_FAIL_REFUSED);
            return;
        }
    }
    RXC_S(c, c->names + 3u * c->nnames) = start;
    RXC_S(c, c->names + 3u * c->nnames + 1u) = end;
    RXC_S(c, c->names + 3u * c->nnames + 2u) = c->groups;
    c->nnames++;
}

// A `(`: a group opened, or flags set.
UKL_INLINE void rxc_open_group(UKL_PRIVATE RxC* c) {
    rxc_bump(c);
    rxc_bump_space(c);
    if (rxc_bump_if(c, RXC_K('?', '=', 0, 0, 0, 0, 0, 0), 2u) || rxc_bump_if(c, RXC_K('?', '!', 0, 0, 0, 0, 0, 0), 2u) ||
        rxc_bump_if(c, RXC_K('?', '<', '=', 0, 0, 0, 0, 0), 3u) || rxc_bump_if(c, RXC_K('?', '<', '!', 0, 0, 0, 0, 0), 3u)) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    uint32_t cap = NONE, on = 0u, off = 0u, x = NONE;
    if (rxc_bump_if(c, RXC_K('?', 'P', '<', 0, 0, 0, 0, 0), 3u) || rxc_bump_if(c, RXC_K('?', '<', 0, 0, 0, 0, 0, 0), 2u)) {
        c->groups++;
        cap = c->groups;
        rxc_capture_name(c);
        if (c->fail) return;
    } else if (rxc_bump_if(c, RXC_K('?', 0, 0, 0, 0, 0, 0, 0), 1u)) {
        if (rxc_eof(c)) {
            rxc_fail(c, RXC_FAIL_REFUSED);
            return;
        }
        rxc_parse_flags(c, &on, &off, &x);
        if (c->fail) return;
        uint32_t end = rxc_ch(c);
        rxc_bump(c);
        if (end == ')') {
            c->flags = (c->flags | on) & ~off;
            if (x != NONE) c->xws = x != 0u;
            rxc_flags_item(c);
            return;
        }
    } else {
        c->groups++;
        cap = c->groups;
    }
    c->depth++;
    if (c->depth > RX_C_NEST) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    rxc_level_save(c, c->levels + c->depth * RX_C_LEVEL_WORDS);
    RxLevel lv = rxc_level_new();
    lv.cap = cap;
    lv.flags = c->flags;
    lv.xws = c->xws ? 1u : 0u;
    c->flags = (c->flags | on) & ~off;
    if (x != NONE) c->xws = x != 0u;
    if (cap != NONE) lv.cap_sid = rxc_emit(c, RX_S_CAPTURE, 2u * cap, NONE, 0u);
    c->lv = lv;
}

// A `)`: the group ended, an item of the level around it.
UKL_INLINE void rxc_close_group(UKL_PRIVATE RxC* c) {
    if (c->depth == 0u) {
        rxc_fail(c, RXC_FAIL_REFUSED);
        return;
    }
    RxFrag inner = rxc_alt_frag(c);
    if (c->fail) return;
    RxLevel lv = c->lv;
    RxFrag g;
    if (lv.cap != NONE) {
        rxc_patch(c, rxc_fw(lv.cap_sid, 2u), inner.start);
        uint32_t e = rxc_emit(c, RX_S_CAPTURE, 2u * lv.cap + 1u, NONE, 0u);
        if (c->fail) return;
        rxc_patch(c, inner.head, e);
        uint32_t f = rxc_fw(e, 2u);
        g = rxc_frag(lv.cap_sid, lv.cap_sid, f, f, inner.min, inner.max, inner.h + 1u);
    } else {
        g = inner;
        g.h = inner.h + 1u;
    }
    rxc_level_load(c, c->levels + c->depth * RX_C_LEVEL_WORDS);
    c->depth--;
    c->flags = lv.flags;
    c->xws = lv.xws != 0u;
    rxc_bump(c);
    rxc_item(c, g);
}

// The program's words, or RXC_REFUSED or RXC_SHORT; `whole`: its match the whole text (`^(?:p)$`).
UKL_INLINE uint32_t rxc_run(UKL_PRIVATE RxC* c, bool whole) {
    // Group 0, the whole match.
    uint32_t cap0 = rxc_emit(c, RX_S_CAPTURE, 0u, NONE, 0u);
    for (;;) {
        if (c->fail) break;
        rxc_bump_space(c);
        if (rxc_eof(c)) break;
        uint32_t ch = rxc_ch(c);
        if (ch == '(') {
            rxc_open_group(c);
        } else if (ch == ')') {
            rxc_close_group(c);
        } else if (ch == '|') {
            rxc_alternate(c);
            rxc_bump(c);
        } else if (ch == '[') {
            uint32_t h = rxc_parse_set_class(c);
            RxFrag f = rxc_class_frag(c);
            f.h = h;
            if (c->fail == 0u) rxc_item(c, f);
        } else if (ch == '?' || ch == '*' || ch == '+') {
            rxc_uncounted(c);
        } else if (ch == '{') {
            rxc_counted(c);
        } else {
            RxPrim p = rxc_primitive(c);
            RxFrag f = rxc_prim_frag(c, p);
            if (c->fail == 0u) rxc_item(c, f);
        }
    }
    if (c->fail == 0u && c->depth > 0u) rxc_fail(c, RXC_FAIL_REFUSED);
    RxFrag root = c->fail ? rxc_frag(0u, 0u, NONE, NONE, 0u, 0u, 0u) : rxc_alt_frag(c);
    if (c->fail == 0u && root.h > RX_C_NEST) rxc_fail(c, RXC_FAIL_REFUSED);
    uint32_t e = NONE, m = NONE;
    if (c->fail == 0u) e = rxc_emit(c, RX_S_CAPTURE, 1u, NONE, 0u);
    if (c->fail == 0u && whole) {
        // `^(?:p)$`: the text's start before it, its end after.
        uint32_t st = rxc_emit(c, RX_S_LOOK, RX_L_START, root.start, 0u);
        uint32_t t = c->fail ? NONE : rxc_emit(c, RX_S_LOOK, RX_L_END, e, 0u);
        if (c->fail == 0u) {
            rxc_patch(c, rxc_fw(cap0, 2u), st);
            rxc_patch(c, root.head, t);
        }
    } else if (c->fail == 0u) {
        rxc_patch(c, rxc_fw(cap0, 2u), root.start);
        rxc_patch(c, root.head, e);
    }
    if (c->fail == 0u) m = rxc_emit(c, RX_S_MATCH, 0u, 0u, 0u);
    if (c->fail) return c->fail == RXC_FAIL_REFUSED ? RXC_REFUSED : RXC_SHORT;
    RXC_O(c, rxc_fw(e, 2u)) = m;
    // The closure's stack: one entry, and one for each split and capture.
    uint32_t stack = 1u, s = 0u;
    while (s < c->n) {
        uint32_t w = rxc_fw(s, 0u), kind = RXC_O(c, w);
        if (kind == RX_S_SPLIT || kind == RX_S_CAPTURE) stack++;
        else if (kind == RX_S_SPARSE) s += (3u * RXC_O(c, w + 1u) + 3u) / 4u;
        s++;
    }
    for (uint32_t k = 0u; k < RX_P_WORDS; k++) RXC_O(c, k) = 0u;
    RXC_O(c, RX_P_STATES) = c->n;
    RXC_O(c, RX_P_SLOTS) = 2u * (c->groups + 1u);
    RXC_O(c, RX_P_START) = cap0;
    RXC_O(c, RX_P_STACK) = stack;
    RXC_O(c, RX_P_STATES_AT) = RX_P_WORDS;
    RXC_O(c, RX_P_EMPTY) = root.min == 0u ? 1u : 0u;
    // The named groups: their count, then each one's group.
    uint32_t at = RX_P_WORDS + 4u * c->n;
    if (!rxc_room(c, (uint64_t)at + 1u + c->nnames)) return c->fail == RXC_FAIL_REFUSED ? RXC_REFUSED : RXC_SHORT;
    RXC_O(c, RX_P_NAMES_AT) = at;
    RXC_O(c, at) = c->nnames;
    for (uint32_t k = 0u; k < c->nnames; k++) RXC_O(c, at + 1u + k) = RXC_S(c, c->names + 3u * k + 2u);
    return at + 1u + c->nnames;
}

// ---- the compile ----------------------------------------------------------------------------------------------------

// The scratch's rooms for a pattern of `plen` bytes (`rx_compile::Rooms`): the levels' frames, the class frames, the
// Utf8Compiler's nodes and suffix cache, the name, the capture names (3 words each), then the class lists' stack.
UKL_INLINE uint32_t rxc_lists_at(uint32_t plen) {
    uint32_t classes = (RX_C_NEST + 2u) * RX_C_LEVEL_WORDS, nodes = classes + (RX_C_NEST + 2u) * RX_C_CLASS_WORDS;
    uint32_t cache = nodes + 5u * RX_C_NODE, name = cache + 2u * RX_C_CACHE, names = name + 2u * plen + 8u;
    return names + plen + 4u;
}

// The scratch words a compile of a pattern of `plen` bytes takes at least (`rx_compile::scratch_floor`).
UKL_INLINE uint32_t rx_scratch_floor(uint32_t plen) { return rxc_lists_at(plen) + 4096u; }

// Whether bytes `0..n` of `p` (from `pa`) are UTF-8 (`str::from_utf8`).
UKL_INLINE bool rxc_utf8_valid(CBlk p, uint64_t pa, uint32_t n) {
    uint32_t i = 0u;
    while (i < n) {
        uint32_t b = (uint32_t)p[pa + i];
        uint32_t len = b < 0x80u ? 1u : (b & 0xE0u) == 0xC0u ? 2u : (b & 0xF0u) == 0xE0u ? 3u : (b & 0xF8u) == 0xF0u ? 4u : 0u;
        if (len == 0u || len > n - i) return false;
        uint32_t ch = len == 1u ? b : b & (0x7Fu >> len);
        for (uint32_t k = 1u; k < len; k++) {
            uint32_t y = (uint32_t)p[pa + i + k];
            if ((y & 0xC0u) != 0x80u) return false;
            ch = ch << 6 | (y & 0x3Fu);
        }
        uint32_t least = len == 1u ? 0u : len == 2u ? 0x80u : len == 3u ? 0x800u : 0x10000u;
        if (ch < least || (ch >= 0xD800u && ch < 0xE000u) || ch > 0x10FFFFu) return false;
        i += len;
    }
    return true;
}

// Compiles pattern `p` (its `plen` bytes from `pa`) into `out` (from `oa`, room for `ocap` words), a program, as `how`
// says (RX_C_WHOLE, RX_C_FOLD), with scratch `sc` (from `sa`, `scap` words, `rx_scratch_floor` or more): its words,
// or RXC_REFUSED or RXC_SHORT (`rx_compile::compile`). Past its states, its named groups: their count, then each one's
// group (RX_P_NAMES_AT).
UKL_INLINE uint32_t rx_compile(CBlk p, uint64_t pa, uint32_t plen, uint32_t how, Blk out, uint64_t oa, uint32_t ocap, Blk sc, uint64_t sa, uint32_t scap) {
    if (!rxc_utf8_valid(p, pa, plen)) return RXC_REFUSED;
    uint32_t lists = rxc_lists_at(plen);
    if (scap < lists + 8u || ocap < RX_P_WORDS) return RXC_SHORT;
    RxC c;
    c.p = p;
    c.pa = pa;
    c.plen = plen;
    c.i = 0u;
    c.out = out;
    c.oa = oa;
    c.ocap = ocap;
    c.sc = sc;
    c.sa = sa;
    c.scap = scap;
    c.levels = 0u;
    c.classes = (RX_C_NEST + 2u) * RX_C_LEVEL_WORDS;
    c.nodes = c.classes + (RX_C_NEST + 2u) * RX_C_CLASS_WORDS;
    c.cache = c.nodes + 5u * RX_C_NODE;
    c.name = c.cache + 2u * RX_C_CACHE;
    c.names = c.name + 2u * plen + 8u;
    c.lists = lists;
    c.n = 0u;
    c.groups = 0u;
    c.nnames = 0u;
    c.flags = (how & RX_C_FOLD) != 0u ? RXC_F_UNI | RXC_F_I : RXC_F_UNI;
    c.depth = 0u;
    c.ltop = NONE;
    c.lend = lists;
    c.version = 0u;
    c.fail = 0u;
    c.xws = false;
    c.lv = rxc_level_new();
    return rxc_run(&c, (how & RX_C_WHOLE) != 0u);
}
