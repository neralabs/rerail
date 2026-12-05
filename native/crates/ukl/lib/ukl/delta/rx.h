// ukl/delta/rx.h: regexes (R13; `rerail_delta_twins::functions::rx`): which named group of a pattern a name is (the
// lexer fed the pattern's bytes one at a time, comparing each group's name as it reads it), and the Pike VM a compiled
// pattern runs on (`rx_search`), step for step the twin's. A program's and the VM's constants are layout.h's `RX_*`.
#pragma once
#include <ukl/delta/text.h>
#include <ukl/delta/unicode.h>

// The lexer's states (`rx::St`): outside a class; past a `\`; past `(`, `(?`, `(?P`; past `(?<`; in a name; in a
// class just opened, past its `^`, within it, past a `\` in it.
#define RX_OUT 0u
#define RX_ESC 1u
#define RX_PAREN 2u
#define RX_Q 3u
#define RX_QP 4u
#define RX_LT 5u
#define RX_NAME 6u
#define RX_OPEN 7u
#define RX_CARET 8u
#define RX_IN 9u
#define RX_IN_ESC 10u

// `rx::GroupOf`: the name's bytes (a text read as written), the state, the class depth, the named groups so far,
// where the name's comparison is, whether it still holds, and the group found (NONE: none). Words only: a thread's
// struct the vector backend keeps as an array is of one width.
typedef struct RxGroupOf {
    TextIt name;
    uint32_t st, depth, ord, found, backref, same;
} RxGroupOf;

UKL_INLINE void rx_out(UKL_PRIVATE RxGroupOf* g, uint32_t b) {
    if (b == '\\') g->st = RX_ESC;
    else if (b == '[') { g->depth = 1u; g->st = RX_OPEN; }
    else if (b == '(') g->st = RX_PAREN;
    else g->st = RX_OUT;
}

UKL_INLINE void rx_class(UKL_PRIVATE RxGroupOf* g, uint32_t b) {
    if (b == '\\') g->st = RX_IN_ESC;
    else if (b == '[') { g->depth++; g->st = RX_OPEN; }
    else if (b == ']') { g->depth--; g->st = g->depth == 0u ? RX_OUT : RX_IN; }
    else g->st = RX_IN;
}

UKL_INLINE void rx_name_byte(UKL_PRIVATE RxGroupOf* g, uint32_t b) {
    g->same = (uint32_t)(g->same != 0u && text_byte(&g->name) == (int32_t)b);
}

// The pattern's next byte (`GroupOf::feed`).
UKL_INLINE void rx_feed(UKL_PRIVATE RxGroupOf* g, uint32_t b, Text name) {
    uint32_t st = g->st;
    if (st == RX_OUT) rx_out(g, b);
    else if (st == RX_ESC) { g->backref |= (uint32_t)(b >= '0' && b <= '9'); g->st = RX_OUT; }
    else if (st == RX_PAREN && b == '?') g->st = RX_Q;
    else if (st == RX_Q && b == 'P') g->st = RX_QP;
    else if ((st == RX_Q || st == RX_QP) && b == '<') g->st = RX_LT;
    else if (st == RX_PAREN || st == RX_Q || st == RX_QP) rx_out(g, b);
    else if (st == RX_LT && (b == '=' || b == '!' || b == '>')) g->st = RX_OUT;
    else if (st == RX_LT) {
        g->st = RX_NAME;
        g->name = text_it(name);
        g->same = 1u;
        rx_name_byte(g, b);
    } else if (st == RX_NAME && b == '>') {
        if (g->same != 0u && text_byte(&g->name) == -1 && g->found == NONE) g->found = g->ord;
        g->ord++;
        g->st = RX_OUT;
    } else if (st == RX_NAME) rx_name_byte(g, b);
    else if (st == RX_OPEN && b == '^') g->st = RX_CARET;
    else if ((st == RX_OPEN || st == RX_CARET) && b == ']') g->st = RX_IN;
    else if (st == RX_IN_ESC) { g->backref |= (uint32_t)(b >= '0' && b <= '9'); g->st = RX_IN; }
    else rx_class(g, b);
}

// Which named group of pattern `p` (its bytes, a string's escapes read) is named `name`: its place among the named
// groups in the order they open, or NONE (`rx::group_of`).
UKL_INLINE uint32_t rx_group_of(Text p, Text name) {
    RxGroupOf g;
    g.name = text_it(name);
    g.st = RX_OUT;
    g.depth = 0u;
    g.ord = 0u;
    g.found = NONE;
    g.same = 1u;
    g.backref = 0u;
    TextIt it = text_it(p);
    for (int32_t b = text_byte(&it); b >= 0; b = text_byte(&it)) rx_feed(&g, (uint32_t)b, name);
    return g.found;
}

// Whether pattern `p` holds a backreference, a digit escaped (`GroupOf::backreference`): banned (the R13 page §7b).
UKL_INLINE bool rx_backreference(Text p) {
    RxGroupOf g;
    g.name = text_it(p);
    g.st = RX_OUT;
    g.depth = 0u;
    g.ord = 0u;
    g.found = NONE;
    g.same = 1u;
    g.backref = 0u;
    TextIt it = text_it(p);
    for (int32_t b = text_byte(&it); b >= 0; b = text_byte(&it)) rx_feed(&g, (uint32_t)b, p);
    return g.backref != 0u;
}

// ---- the Pike VM (`rx::search`) ------------------------------------------------------------------------------------

// A search's reads: the program (its block and first byte), its states, slots, states' first word and stack entries;
// the text (its block, first byte and length); the scratch (its block and first byte, `rx_scratch_words` words).
typedef struct RxVm {
    CBlk p, x;
    Blk sc;
    uint64_t pa, xa, sa;
    uint32_t n, s, at, k, xn;
} RxVm;

UKL_INLINE uint32_t rx_pw(UKL_PRIVATE const RxVm* v, uint32_t i) { return U32(v->p, v->pa + 4u * (uint64_t)i); }
UKL_INLINE uint32_t rx_st(UKL_PRIVATE const RxVm* v, uint32_t sid, uint32_t k) { return rx_pw(v, v->at + 4u * sid + k); }
UKL_INLINE uint32_t rx_x(UKL_PRIVATE const RxVm* v, uint32_t i) { return (uint32_t)v->x[v->xa + i]; }
#define RX_SC(v, i) U32((v)->sc, (v)->sa + 4u * (uint64_t)(i))

// A program's header word `k` (`rx::header`).
UKL_INLINE uint32_t rx_header(CBlk p, uint64_t pa, uint32_t k) { return U32(p, pa + 4u * (uint64_t)k); }

// Where the match's slots lie in the scratch, and the scratch's words (`rx::out_at`, `rx::scratch_words`).
UKL_INLINE uint32_t rx_out_at(CBlk p, uint64_t pa) {
    uint32_t n = rx_header(p, pa, RX_P_STATES), s = rx_header(p, pa, RX_P_SLOTS), k = rx_header(p, pa, RX_P_STACK);
    return 2u * (2u * n + 1u) + 2u * n * s + 2u * k + s;
}
UKL_INLINE uint32_t rx_scratch_words(CBlk p, uint64_t pa) { return rx_out_at(p, pa) + rx_header(p, pa, RX_P_SLOTS); }

// The rooms (`rx::Rooms`): set `k`'s states in order, its places, its count; set `k`'s slots; the stack; a thread's
// slots.
UKL_INLINE uint32_t rx_set(UKL_PRIVATE const RxVm* v, uint32_t k) { return k * (2u * v->n + 1u); }
UKL_INLINE uint32_t rx_slots(UKL_PRIVATE const RxVm* v, uint32_t k) { return 2u * (2u * v->n + 1u) + k * v->n * v->s; }
UKL_INLINE uint32_t rx_stack(UKL_PRIVATE const RxVm* v) { return rx_slots(v, 2u); }
UKL_INLINE uint32_t rx_cur(UKL_PRIVATE const RxVm* v) { return rx_stack(v) + 2u * v->k; }
UKL_INLINE uint32_t rx_len(UKL_PRIVATE const RxVm* v, uint32_t k) { return RX_SC(v, rx_set(v, k) + 2u * v->n); }

// Adds state `sid` to set `k` unless it is there (`Rooms::insert`).
UKL_INLINE bool rx_insert(UKL_PRIVATE const RxVm* v, uint32_t k, uint32_t sid) {
    uint32_t d = rx_set(v, k), sp = d + v->n, ln = d + 2u * v->n;
    uint32_t i = RX_SC(v, sp + sid), l = RX_SC(v, ln);
    if (i < l && RX_SC(v, d + i) == sid) return false;
    RX_SC(v, d + l) = sid;
    RX_SC(v, sp + sid) = l;
    RX_SC(v, ln) = l + 1u;
    return true;
}

UKL_INLINE bool rx_word_byte(uint32_t b) { return (b - '0' < 10u) || ((b | 0x20u) - 'a' < 26u) || b == '_'; }

// A UTF-8 sequence's length by its first byte (0: no first byte).
UKL_INLINE uint32_t rx_utf8_len(uint32_t b) {
    return b < 0x80u ? 1u : b < 0xC0u ? 0u : b < 0xE0u ? 2u : b < 0xF0u ? 3u : b < 0xF8u ? 4u : 0u;
}

// The character the text's bytes `at..end` start with (`rx::decode`): RX_NO_CHAR for none (empty), TEXT_BAD for no
// character (Rust's `str::from_utf8` of its bytes refuses).
#define RX_NO_CHAR 0xFFFFFFFEu
UKL_INLINE uint32_t rx_decode(UKL_PRIVATE const RxVm* v, uint32_t at, uint32_t end) {
    if (at >= end) return RX_NO_CHAR;
    uint32_t b = rx_x(v, at), len = rx_utf8_len(b);
    if (len == 0u || len > end - at) return TEXT_BAD;
    if (len == 1u) return b;
    uint32_t c = b & (0x7Fu >> len);
    for (uint32_t i = 1u; i < len; i++) {
        uint32_t y = rx_x(v, at + i);
        if ((y & 0xC0u) != 0x80u) return TEXT_BAD;
        c = c << 6 | (y & 0x3Fu);
    }
    // Overlong forms, surrogates and past U+10FFFF are no characters.
    uint32_t least = len == 2u ? 0x80u : len == 3u ? 0x800u : 0x10000u;
    if (c < least || (c >= 0xD800u && c < 0xE000u) || c > 0x10FFFFu) return TEXT_BAD;
    return c;
}

// The character bytes `0..at` end with (`rx::decode_last`).
UKL_INLINE uint32_t rx_decode_last(UKL_PRIVATE const RxVm* v, uint32_t at) {
    if (at == 0u) return RX_NO_CHAR;
    uint32_t start = at - 1u, limit = at > 4u ? at - 4u : 0u;
    while (start > limit && (rx_x(v, start) & 0xC0u) == 0x80u) start--;
    return rx_decode(v, start, at);
}

// Whether `c` is Unicode's word character (`rx::word_char`).
UKL_INLINE bool rx_word_char(uint32_t c) {
    if (c < 0x80u) return rx_word_byte(c);
    uint32_t lo = 0u, hi = RX_WORD_N;
    while (lo < hi) {
        uint32_t m = (lo + hi) / 2u;
        if (RX_WORD[2u * m + 1u] < c) lo = m + 1u;
        else hi = m;
    }
    return lo < RX_WORD_N && RX_WORD[2u * lo] <= c;
}
UKL_INLINE bool rx_is_char(uint32_t c) { return c != RX_NO_CHAR && c != TEXT_BAD; }
UKL_INLINE bool rx_word_after(UKL_PRIVATE const RxVm* v, uint32_t at) { uint32_t c = rx_decode(v, at, v->xn); return rx_is_char(c) && rx_word_char(c); }
UKL_INLINE bool rx_word_before(UKL_PRIVATE const RxVm* v, uint32_t at) { uint32_t c = rx_decode_last(v, at); return rx_is_char(c) && rx_word_char(c); }

// Whether look `l` holds at position `at` (`rx::look`).
UKL_INLINE bool rx_look(UKL_PRIVATE const RxVm* v, uint32_t l, uint32_t at) {
    uint32_t n = v->xn;
    bool wb = at > 0u && rx_word_byte(rx_x(v, at - 1u)), wa = at < n && rx_word_byte(rx_x(v, at));
    bool vb = at == 0u || rx_is_char(rx_decode_last(v, at)), va = at == n || rx_is_char(rx_decode(v, at, n));
    switch (l) {
    case RX_L_START: return at == 0u;
    case RX_L_END: return at == n;
    case RX_L_START_LF: return at == 0u || rx_x(v, at - 1u) == '\n';
    case RX_L_END_LF: return at == n || rx_x(v, at) == '\n';
    case RX_L_START_CRLF: return at == 0u || rx_x(v, at - 1u) == '\n' || (rx_x(v, at - 1u) == '\r' && (at >= n || rx_x(v, at) != '\n'));
    case RX_L_END_CRLF: return at == n || rx_x(v, at) == '\r' || (rx_x(v, at) == '\n' && (at == 0u || rx_x(v, at - 1u) != '\r'));
    case RX_L_WORD_ASCII: return wb != wa;
    case RX_L_WORD_ASCII_NEGATE: return wb == wa;
    case RX_L_WORD_UNICODE: return rx_word_before(v, at) != rx_word_after(v, at);
    case RX_L_WORD_UNICODE_NEGATE: return vb && va && rx_word_before(v, at) == rx_word_after(v, at);
    case RX_L_WORD_START_ASCII: return !wb && wa;
    case RX_L_WORD_END_ASCII: return wb && !wa;
    case RX_L_WORD_START_UNICODE: return !rx_word_before(v, at) && rx_word_after(v, at);
    case RX_L_WORD_END_UNICODE: return rx_word_before(v, at) && !rx_word_after(v, at);
    case RX_L_WORD_START_HALF_ASCII: return !wb;
    case RX_L_WORD_END_HALF_ASCII: return !wa;
    case RX_L_WORD_START_HALF_UNICODE: return vb && !rx_word_before(v, at);
    case RX_L_WORD_END_HALF_UNICODE: return va && !rx_word_after(v, at);
    default: return false;
    }
}

#define RX_RESTORE 0x80000000u

// The ε-closure of state `sid` at `at` into set `k` (`rx::closure`).
UKL_INLINE void rx_closure(UKL_PRIVATE const RxVm* v, uint32_t k, uint32_t sid0, uint32_t at, UKL_PRIVATE uint64_t* work) {
    uint32_t st = rx_stack(v), cur = rx_cur(v), top = 0u;
    RX_SC(v, st) = sid0;
    RX_SC(v, st + 1u) = 0u;
    top = 1u;
    while (top > 0u) {
        top--;
        uint32_t a = RX_SC(v, st + 2u * top), b = RX_SC(v, st + 2u * top + 1u);
        if ((a & RX_RESTORE) != 0u) {
            RX_SC(v, cur + (a & ~RX_RESTORE)) = b;
            continue;
        }
        uint32_t sid = a;
        for (;;) {
            if (!rx_insert(v, k, sid)) break;
            *work += 1u;
            uint32_t kind = rx_st(v, sid, 0u), s1 = rx_st(v, sid, 1u), s2 = rx_st(v, sid, 2u);
            if (kind == RX_S_LOOK) {
                if (!rx_look(v, s1, at)) break;
                sid = s2;
            } else if (kind == RX_S_EMPTY) {
                sid = s1;
            } else if (kind == RX_S_SPLIT) {
                RX_SC(v, st + 2u * top) = s2;
                RX_SC(v, st + 2u * top + 1u) = 0u;
                top++;
                sid = s1;
            } else if (kind == RX_S_UNION) {
                if (s1 == 0u) break;
                for (uint32_t i = s1 - 1u; i >= 1u; i--) {
                    RX_SC(v, st + 2u * top) = rx_pw(v, s2 + i);
                    RX_SC(v, st + 2u * top + 1u) = 0u;
                    top++;
                }
                sid = rx_pw(v, s2);
            } else if (kind == RX_S_CAPTURE) {
                if (s1 < v->s) {
                    RX_SC(v, st + 2u * top) = RX_RESTORE | s1;
                    RX_SC(v, st + 2u * top + 1u) = RX_SC(v, cur + s1);
                    top++;
                    RX_SC(v, cur + s1) = at;
                }
                sid = s2;
            } else {
                uint32_t to = rx_slots(v, k) + sid * v->s;
                for (uint32_t j = 0u; j < v->s; j++) RX_SC(v, to + j) = RX_SC(v, cur + j);
                break;
            }
        }
    }
}

// The state byte state `sid` goes to on byte `b`, or NONE (`rx::step`).
UKL_INLINE uint32_t rx_step(UKL_PRIVATE const RxVm* v, uint32_t sid, uint32_t b) {
    uint32_t kind = rx_st(v, sid, 0u), s1 = rx_st(v, sid, 1u), s2 = rx_st(v, sid, 2u);
    if (kind == RX_S_RANGE) return s1 <= b && b <= s2 ? rx_st(v, sid, 3u) : NONE;
    if (kind != RX_S_SPARSE) return NONE;
    for (uint32_t i = 0u; i < s1; i++) {
        uint32_t w = s2 + 3u * i;
        if (rx_pw(v, w) <= b && b <= rx_pw(v, w + 1u)) return rx_pw(v, w + 2u);
    }
    return NONE;
}

// `rx_search`'s one search from `start` (`rx::search_from`).
UKL_INLINE bool rx_search_from(UKL_PRIVATE const RxVm* v, uint32_t start, bool anchored, UKL_PRIVATE uint64_t* work) {
    uint32_t cur = 0u, next = 1u, out = rx_out_at(v->p, v->pa), tc = rx_cur(v);
    uint32_t start_id = rx_header(v->p, v->pa, RX_P_START);
    RX_SC(v, rx_set(v, 0u) + 2u * v->n) = 0u;
    RX_SC(v, rx_set(v, 1u) + 2u * v->n) = 0u;
    bool found = false;
    for (uint32_t at = start; at <= v->xn; at++) {
        if (rx_len(v, cur) == 0u && (found || (anchored && at > start))) break;
        if (!found && (!anchored || at == start)) {
            for (uint32_t j = 0u; j < v->s; j++) RX_SC(v, tc + j) = NONE;
            rx_closure(v, cur, start_id, at, work);
        }
        uint32_t len = rx_len(v, cur);
        for (uint32_t i = 0u; i < len; i++) {
            uint32_t sid = RX_SC(v, rx_set(v, cur) + i);
            uint32_t from = rx_slots(v, cur) + sid * v->s;
            if (rx_st(v, sid, 0u) == RX_S_MATCH) {
                for (uint32_t j = 0u; j < v->s; j++) RX_SC(v, out + j) = RX_SC(v, from + j);
                found = true;
                break;
            }
            if (at >= v->xn) continue;
            uint32_t to = rx_step(v, sid, rx_x(v, at));
            if (to == NONE) continue;
            for (uint32_t j = 0u; j < v->s; j++) RX_SC(v, tc + j) = RX_SC(v, from + j);
            rx_closure(v, next, to, at + 1u, work);
        }
        uint32_t t = cur;
        cur = next;
        next = t;
        RX_SC(v, rx_set(v, next) + 2u * v->n) = 0u;
    }
    return found;
}

// The leftmost-first match of program `p` (at byte `pa` of its block) in the text's bytes `xa .. xa + xn` of `x`,
// from `start` (anchored: there only), its slots at `rx_out_at` of the scratch (`sc` at byte `sa`, never cleared): `rx::search`. `work`
// counts the states visited.
UKL_INLINE bool rx_search(CBlk p, uint64_t pa, CBlk x, uint64_t xa, uint32_t xn, uint32_t start, bool anchored, Blk sc, uint64_t sa, UKL_PRIVATE uint64_t* work) {
    RxVm v;
    v.p = p;
    v.pa = pa;
    v.x = x;
    v.xa = xa;
    v.xn = xn;
    v.sc = sc;
    v.sa = sa;
    v.n = rx_header(p, pa, RX_P_STATES);
    v.s = rx_header(p, pa, RX_P_SLOTS);
    v.at = rx_header(p, pa, RX_P_STATES_AT);
    v.k = rx_header(p, pa, RX_P_STACK);
    uint32_t out = rx_out_at(p, pa);
    for (uint32_t from = start;; from++) {
        if (!rx_search_from(&v, from, anchored, work)) return false;
        uint32_t end = RX_SC(&v, out + 1u);
        bool boundary = end >= xn ? end == xn : (rx_x(&v, end) <= 0x7Fu || rx_x(&v, end) >= 0xC0u);
        if (rx_header(p, pa, RX_P_EMPTY) == 0u || boundary) return true;
        if (anchored) return false;
    }
}
