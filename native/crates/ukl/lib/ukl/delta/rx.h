// ukl/delta/rx.h: regexes (R13; `rerail_delta_twins::functions::rx`). So far: which named group of a pattern a name
// is, the lexer fed the pattern's bytes one at a time, comparing each group's name with the name as it reads it.
#pragma once
#include <ukl/delta/text.h>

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
// where the name's comparison is, whether it still holds, and the group found (NONE: none).
typedef struct RxGroupOf {
    TextIt name;
    uint32_t st, depth, ord, found;
    bool same;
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
    g->same = g->same && text_byte(&g->name) == (int32_t)b;
}

// The pattern's next byte (`GroupOf::feed`).
UKL_INLINE void rx_feed(UKL_PRIVATE RxGroupOf* g, uint32_t b, Text name) {
    uint32_t st = g->st;
    if (st == RX_OUT) rx_out(g, b);
    else if (st == RX_ESC) g->st = RX_OUT;
    else if (st == RX_PAREN && b == '?') g->st = RX_Q;
    else if (st == RX_Q && b == 'P') g->st = RX_QP;
    else if ((st == RX_Q || st == RX_QP) && b == '<') g->st = RX_LT;
    else if (st == RX_PAREN || st == RX_Q || st == RX_QP) rx_out(g, b);
    else if (st == RX_LT && (b == '=' || b == '!' || b == '>')) g->st = RX_OUT;
    else if (st == RX_LT) {
        g->st = RX_NAME;
        g->name = text_it(name);
        g->same = true;
        rx_name_byte(g, b);
    } else if (st == RX_NAME && b == '>') {
        if (g->same && text_byte(&g->name) == -1 && g->found == NONE) g->found = g->ord;
        g->ord++;
        g->st = RX_OUT;
    } else if (st == RX_NAME) rx_name_byte(g, b);
    else if (st == RX_OPEN && b == '^') g->st = RX_CARET;
    else if ((st == RX_OPEN || st == RX_CARET) && b == ']') g->st = RX_IN;
    else if (st == RX_IN_ESC) g->st = RX_IN;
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
    g.same = true;
    TextIt it = text_it(p);
    for (int32_t b = text_byte(&it); b >= 0; b = text_byte(&it)) rx_feed(&g, (uint32_t)b, name);
    return g.found;
}
