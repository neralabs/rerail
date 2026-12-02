// ukl/part2_walk.h: tier 2's Part 2b (decision 0726 §33): Part 2a's walk again, now writing: count, then write.
// Written by hand: generic over the grammar's step table (`UKL_P1_TABLE`, `UKL_P2_*`, the printer's).
//
// Part 2a's walk (in Part 1) counts each run from its true place: its nodes, the frames it leaves open, its run words,
// each record's place and byte classes. A run's cells can only be written once every run before it is counted: its
// first node, and the frames open at its start with their nodes, children so far, last children and starts. So Part 2b
// walks each run once more, a thread a run, from all of that, and writes every cell as it makes the node: through the
// writer's own frame stack (`UklWMid`: open, leaf, leaf in, close), seeded with the frames open at the run's start (the
// frame walk). A record's step is its stored place and classes' table entry, its token the token pass's word: no byte
// of the source is read, no level searched. A token of more than its node and content is walked apart, a thread a
// token (the rare list, `ukl_p2_rare`).

#pragma once

// The rare list's tag (an entry's list, past the side lists'): its first entry's, its second's.
#define UKL_P2_RARE 4u
#define UKL_P2_RARE2 5u

// A record's step: its start, its entry (`UKL_P2_X_*`), its token's answer.
#define UKL_P2_X_NONE 0xffffffffu
#define UKL_P2_X_END 0x80000000u
typedef struct UklP2Rec {
    uint32_t pos, x, te, tl, kt;
} UklP2Rec;

// A record's step from its entry: its ops (`word`), their arguments, what it leaves the last token's end.
typedef struct UklP2Step {
    uint32_t word, a0, a1, eff, kind, tn;
} UklP2Step;
UKL_INLINE UklP2Step ukl_p2_step(UKL_PRIVATE const UklP2Rec* r)
{
    UklP2Step t;
    t.kind = r->kt & 127u;
    t.tn = r->kt >> 8;
    t.eff = UKL_P2_E_KEEP;
    t.word = UKL_P1_PLACES;
    t.a0 = t.a1 = 0u;
    if (r->x == UKL_P2_X_NONE)
        return t;
    if ((r->x & UKL_P2_X_END) != 0u) {
        uint32_t p = r->x & ~UKL_P2_X_END;
        t.word = UKL_P2_END(p);
        t.a0 = UKL_P2_END_ARGS(2u * p);
        t.a1 = UKL_P2_END_ARGS(2u * p + 1u);
    } else {
        t.word = UKL_P1_TABLE(r->x);
        t.a0 = UKL_P2_ARGS(2u * r->x);
        t.a1 = UKL_P2_ARGS(2u * r->x + 1u);
        t.eff = UKL_P2_E(r->x);
    }
    if ((t.word & 63u) == UKL_P1_PLACES)
        t.word = UKL_P1_PLACES;
    return t;
}

// The node number a record's op `o` (its argument `arg`) gives: a token's by its kind.
UKL_INLINE uint32_t ukl_p2_code(UKL_PRIVATE const UklP2Step* t, uint32_t op, uint32_t arg)
{
    return op == UKL_P1_T_OP_TOKEN ? UKL_P2_TOKEN_CODE(arg + t->kind) : arg;
}

// A token's nodes as written: 1 a leaf, 2 a leaf in (a node and its content: the token pass's `leaf_in`, kept in its
// word), else the rare list's.
UKL_INLINE uint32_t ukl_p2_shape(UKL_PRIVATE const UklP2Rec* r)
{
    uint32_t tn = r->kt >> 8;
    return tn == 1u ? 1u : tn == 2u && ((r->kt >> 7) & 1u) != 0u ? 2u : 3u;
}

// Op `k` of a record's step and its argument.
UKL_INLINE uint32_t ukl_p2_op(UKL_PRIVATE const UklP2Step* t, uint32_t k) { return (t->word >> (16u + 4u * k)) & 15u; }
UKL_INLINE uint32_t ukl_p2_arg(UKL_PRIVATE const UklP2Step* t, uint32_t k) { return ((k < 2u ? t->a0 : t->a1) >> (16u * (k & 1u))) & 0xffffu; }

// The walk's records, in order (decision 0726 §35): a lane block at a time, its records' mask in a register, a bit
// cleared a record; its token-bearing records' mask and its first token's rank read once, where it has records (the
// blocks inside a long token cost their records' mask alone). Part 1's cursor (`UklP1Recs`) answers any record from
// any other, a seek and a block's tokens again at each.
typedef struct UklP2Cur {
    uint32_t q, m, bm, rq, tchunk, tbase, nt, bears;
} UklP2Cur;
// Block `q`'s tokens: its token-bearing records' mask, its first token's rank.
UKL_INLINE void ukl_p2c_tokens(UKL_PRIVATE UklP2Cur* c, UKL_PRIVATE const UklB* b)
{
    UKL_GLOBAL const uint16_t* row = b->mk + b->slots * c->q;
    uint32_t bm = 0u;
    for (uint32_t t = 0u; t < c->nt; t++)
        if (((c->bears >> t) & 1u) != 0u)
            bm |= row[1u + t];
    uint32_t ch = c->q / (UKL_SIMD_WIDTH * b->per);
    if (ch != c->tchunk) {
        c->tchunk = ch;
        c->tbase = ukl_p1_tbase(UKL_B_M(b), ch, c->nt, c->bears);
    }
    c->bm = bm;
    c->rq = c->tbase + row[c->nt + 4u];
}
// The cursor at the record starting at `pos`: its block, that record next.
UKL_INLINE void ukl_p2c_at(UKL_PRIVATE UklP2Cur* c, UKL_PRIVATE const UklB* b, uint32_t pos)
{
    UklBWords m = UKL_B_M(b);
    c->nt = (m[7] >> 16) & 255u;
    c->bears = m[7] >> 24;
    c->tchunk = UKL_P1_NONE;
    c->q = UKL_P1_NONE;
    c->m = 0u;
    if (pos >= b->n)
        return;
    uint32_t rel = pos - b->off;
    c->q = rel / UKL_P1_LB(b);
    c->m = (uint32_t)b->mk[b->slots * c->q] & ~((1u << (rel % UKL_P1_LB(b))) - 1u);
    ukl_p2c_tokens(c, b);
}
// The next record's start (the file's length past its last), its token's place (`UKL_P1_NONE`: none) into `*k`.
UKL_INLINE uint32_t ukl_p2c_next(UKL_PRIVATE UklP2Cur* c, UKL_PRIVATE const UklB* b, UKL_PRIVATE uint32_t* k)
{
    *k = UKL_P1_NONE;
    if (c->q == UKL_P1_NONE)
        return b->n;
    if (c->m == 0u) {
        uint32_t q = c->q, m = 0u;
        while (m == 0u) {
            q++;
            if (q >= b->nw) {
                c->q = UKL_P1_NONE;
                return b->n;
            }
            m = b->mk[b->slots * q];
        }
        c->q = q;
        c->m = m;
        ukl_p2c_tokens(c, b);
    }
    uint32_t p = ukl_ctz32(c->m);
    c->m &= c->m - 1u;
    if (((c->bm >> p) & 1u) != 0u)
        *k = c->rq + ukl_popcount32(c->bm & ((1u << p) - 1u));
    return b->off + UKL_P1_LB(b) * c->q + p;
}

// A record read ahead (`ukl_p2_fetch`): its entry (place and classes), its start, its token's word (`UKL_TOKEN_NONE`:
// none). The next record's start is found from the cursor's masks alone (a record's mask has no bit inside a token:
// the token's end only told the seek where to start), so the next record's loads go out before this one's ops.
typedef struct UklP2Next {
    uint32_t ent, pos, w;
} UklP2Next;
UKL_INLINE UklP2Next ukl_p2_fetch(UKL_PRIVATE UklP1Recs* recs, UKL_PRIVATE UklP2Cur* cur, UKL_GLOBAL const uint16_t* pb, UKL_GLOBAL const uint32_t* tokens, uint32_t count,
                                  uint32_t i)
{
    UklP2Next x;
    x.w = UKL_TOKEN_NONE;
    if (i >= count) {
        x.ent = pb[ukl_p1_place_at(count - 1u) + 1u];
        x.pos = recs->b->n;
        return x;
    }
    x.ent = pb[ukl_p1_place_at(i)];
    uint32_t k = UKL_P1_NONE;
    x.pos = ukl_p2c_next(cur, recs->b, &k);
    if (k != UKL_P1_NONE)
        x.w = tokens[k];
    return x;
}

// The token pass's answer in its word `w` for the record starting at `pos`: 1 a token (its
// kind, with 128 where it is a leaf in its delimiters alone; its nodes, last node's start, end), else 0.
UKL_INLINE uint32_t ukl_p2_token(UKL_GLOBAL const uint32_t* tokens, uint32_t room, uint32_t w, uint32_t pos, UKL_PRIVATE uint32_t* kind,
                                  UKL_PRIVATE uint32_t* nodes, UKL_PRIVATE uint32_t* last, UKL_PRIVATE uint32_t* end)
{
    uint32_t tag = w & 15u;
    if (tag == UKL_TOKEN_NONE || tag == UKL_TOKEN_REFUSED)
        return 0u;
    if (tag == UKL_TOKEN_LONG) {
        UKL_GLOBAL const uint32_t* t = tokens + room + UKL_TOKEN_LONG_WORDS * (w >> 4);
        if (t[6] != UKL_P1_NONE)
            return 0u;
        *end = t[2];
        *kind = t[3] | (t[7] != 0u ? 128u : 0u);
        *nodes = t[4];
        *last = t[5];
    } else {
        uint32_t f = (w >> 4) & 15u;
        *kind = tag | (f == 0u ? 128u : 0u);
        *nodes = f == 0u ? 2u : f;
        *last = pos + ((w >> 8) & 255u);
        *end = pos + (w >> 16);
    }
    return 1u;
}

// Rare list entry `k` (its first: `UKL_P2_RARE`): the token at its record walked by the grammar's walk (`UklP2`), from
// its node, its parent's frame (its rank and last sibling) and the start before it.
UKL_INLINE void ukl_p2_rare(UKL_PRIVATE const UklB* fb, UKL_GLOBAL const uint32_t* tokens, UKL_GLOBAL const uint8_t* t, UKL_GLOBAL uint32_t* kept, uint32_t k)
{
    if (k + 1u >= kept[UKL_WMID_K_COUNT] || k + 1u >= kept[UKL_WMID_K_ROOM])
        return;
    UKL_GLOBAL const uint32_t* en = kept + ukl_wmid_pool(kept) + (uint64_t)k * UKL_WMID_K_ENTRY;
    if ((en[1] & 7u) != UKL_P2_RARE)
        return;
    UklB bv = *fb;
    UKL_PRIVATE const UklB* b = &bv;
    uint32_t i = en[0], code = en[1] >> 3;
    UklP1Recs recs;
    ukl_p1_recs(&recs, b, b->count, i, ukl_b_locate(b, i));
    uint32_t f[2u * UKL_WMID_FRAME];
    f[0] = en[3];
    f[1] = en[4];
    f[2] = en[6] == UKL_P1_NONE ? CLIF_W_NONE : en[6];
    f[3] = 0u;
    f[4] = 0u;
    UklP2 d;
    d.w = ukl_wmid_resume(t, 0u, en[2], en[7], f, en[3] == UKL_P1_NONE ? 0u : 1u, kept);
    d.tokens = tokens;
    d.room = UKL_B_M(b)[UKL_LEX_ROOM];
    uint32_t n[UKL_P2_PRIM_N];
    for (uint32_t q = 0u; q < UKL_P2_PRIM_N; q++)
        n[q] = code;
    uint32_t ip = i;
    UKL_P2_PRIMITIVE(b->src, &recs, &d, &ip, n);
}

// The rows of a SIMD group's write image (`<ukl/writer_mid.h>`): a group's 32 runs make about 32 nodes each; rows
// past it are stored where they lie.
#ifndef UKL_P2_IMG_ROWS
#define UKL_P2_IMG_ROWS 1024u
#endif
#define UKL_P2_SHARED ((UKL_WMID_IMG_BYTES(UKL_P2_IMG_ROWS) + 3u) / 4u)

// Run `j`'s first node, or `UKL_P1_NONE` where it writes nothing (past the file's end, or refused).
UKL_INLINE uint32_t ukl_p2_first_node(UKL_PRIVATE const UklB* b, uint32_t j)
{
    if (ukl_b_first(b, j) >= b->count || ukl_p1_span_place(b)[j] >= UKL_P1_PLACES)
        return UKL_P1_NONE;
    return (ukl_p1_runs(b) + UKL_P1_RUNW * j)[5];
}

// The walk's writer (decision 0726 §35): the general writer's cells (`<ukl/writer_mid.h>`'s `UklWMid`), in the
// layout it writes, for a lane writing its run into its group's image. Its rows are its nodes' numbers, from the image's
// first `i0`: no block held, no room read. A row outside the image is stored where it lies (`ukl_p2w_far`, rare). Its
// values are 32 bits (a file's bytes and nodes are). Its innermost frame is in registers (`tp`, `tk`, `tl`, `ts`: node,
// children so far, last child, start), those below it in `f` (`UKL_WMID_FRAME` words each), read and written at an
// open or a close alone. Each cell through the general writer was 280 of a record's 570 instructions on ordinary JSON
// (the V100's counts): a 64-bit escape test, the image's bounds, a direct store and a far one, the frame from memory.
typedef struct UklP2W {
    UKL_GLOBAL const uint8_t* t;
    uint64_t rooms, table;
    UKL_GLOBAL uint32_t* kept;
    UKL_LOCAL uint8_t* img;
    uint32_t i0, n, prev, cut, per, cw;
    UKL_PRIVATE uint32_t* f;
    uint32_t open_len, tp, tk, tl, ts;
} UklP2W;

// Row `i`'s cell of column `r` (0 the code, 1 slots, 2 gaps, 3 lengths, 4 its checkpoint), `w` bytes of `v`: where it
// lies, in its block's room.
UKL_RARE void ukl_p2w_far(UKL_GLOBAL const uint8_t* t, uint64_t rooms, uint64_t table, uint32_t i, uint32_t r, uint32_t w, uint64_t v)
{
    uint32_t b = i / CLIF_W_Z, j = i % CLIF_W_Z;
    uint64_t room = rooms + ukl_w_ld32(t, table + (uint64_t)b * CLIF_W_TABLE);
    uint64_t a = r == 0u ? room + j : r == 4u ? room + UKL_WMID_AT(4u) + (uint64_t)(j / CLIF_W_K) * w : room + UKL_WMID_AT(r) + (uint64_t)j * w;
    UKL_GLOBAL uint8_t* o = (UKL_GLOBAL uint8_t*)t;
    for (uint32_t k = 0u; k < w; k++)
        o[a + k] = (uint8_t)(v >> (8u * k));
}

// Row `i`'s value `v` in array `a` (a constant at each call): past its width, a side entry and the escape.
UKL_INLINE void ukl_p2w_put(UKL_PRIVATE UklP2W* d, uint32_t a, uint32_t i, uint32_t v)
{
    uint32_t w = UKL_WMID_WA(a), esc = w >= 4u ? 0xffffffffu : (1u << (8u * w)) - 1u;
    if (w <= 4u && v >= esc) {
        ukl_wmid_entry_at(d->kept, i / CLIF_W_Z, a + 1u, i % CLIF_W_Z, v);
        v = esc;
    }
    uint32_t x = i - d->i0;
    if (x < UKL_P2_IMG_ROWS) {
        ukl_wmid_img_put(d->img, UKL_WMID_IMG_COL(a, UKL_P2_IMG_ROWS) + x * w, w, v);
        return;
    }
    ukl_p2w_far(d->t, d->rooms, d->table, i, a + 1u, w, v);
}

// Node `i`'s row: its code `number`, its gap, its checkpoint, its link from the node before it among its parent's
// children (`ukl_wmid_node`'s).
UKL_INLINE void ukl_p2w_node(UKL_PRIVATE UklP2W* d, uint32_t number, uint32_t start, bool push)
{
    uint32_t i = d->n;
    if (d->open_len != 0u) {
        uint32_t p = d->tp, idx = d->tk, last = d->tl;
        d->tk = idx + 1u;
        d->tl = i;
        if (i - 1u != p)
            ukl_p2w_put(d, 0u, i - 1u, idx % CLIF_W_K == 0u ? ((i - p) << 2) | 3u : ((i - last) << 2) | 1u);
    }
    uint32_t c = number;
    if (number >= d->cut) {
        uint32_t past = number - d->cut;
        c = d->cut + past / d->per;
        ukl_wmid_entry_at(d->kept, i / CLIF_W_Z, 0u, i % CLIF_W_Z, past % d->per);
    }
    uint32_t x = i - d->i0;
    if (x < UKL_P2_IMG_ROWS)
        d->img[x] = (uint8_t)c;
    else
        ukl_p2w_far(d->t, d->rooms, d->table, i, 0u, 1u, c);
    ukl_p2w_put(d, 1u, i, i == 0u ? 0u : start - d->prev);
    if (i % CLIF_W_K == 0u) {
        if (x < UKL_P2_IMG_ROWS)
            ukl_wmid_img_put(d->img, UKL_WMID_IMG_CK(UKL_P2_IMG_ROWS) + 8u * (i / CLIF_W_K - d->i0 / CLIF_W_K), d->cw, start);
        else
            ukl_p2w_far(d->t, d->rooms, d->table, i, 4u, d->cw, start);
    }
    d->prev = start;
    d->n = i + 1u;
    if (push) {
        if (d->open_len != 0u) {
            UKL_PRIVATE uint32_t* g = d->f + (d->open_len - 1u) * UKL_WMID_FRAME;
            g[0] = d->tp;
            g[1] = d->tk;
            g[2] = d->tl;
            g[3] = d->ts;
        }
        d->tp = i;
        d->tk = 0u;
        d->tl = CLIF_W_NONE;
        d->ts = start;
        d->open_len += 1u;
    }
}
UKL_INLINE void ukl_p2w_open(UKL_PRIVATE UklP2W* d, uint32_t number, uint32_t start) { ukl_p2w_node(d, number, start, true); }
UKL_INLINE void ukl_p2w_leaf(UKL_PRIVATE UklP2W* d, uint32_t number, uint32_t start, uint32_t end)
{
    uint32_t i = d->n;
    ukl_p2w_node(d, number, start, false);
    ukl_p2w_put(d, 2u, i, end - start);
}
// A node of one leaf child, both at once (`UklWMid_leaf_in`).
UKL_INLINE void ukl_p2w_leaf_in(UKL_PRIVATE UklP2W* d, uint32_t number, uint32_t child, uint32_t start, uint32_t cs, uint32_t ce, uint32_t end)
{
    uint32_t i = d->n;
    ukl_p2w_node(d, number, start, false);
    ukl_p2w_put(d, 2u, i, end - start);
    ukl_p2w_put(d, 0u, i, 2u << 1);
    uint32_t ci = i + 1u, x = ci - d->i0;
    if (x < UKL_P2_IMG_ROWS)
        d->img[x] = (uint8_t)child;
    else
        ukl_p2w_far(d->t, d->rooms, d->table, ci, 0u, 1u, child);
    ukl_p2w_put(d, 1u, ci, cs - start);
    if (ci % CLIF_W_K == 0u) {
        if (x < UKL_P2_IMG_ROWS)
            ukl_wmid_img_put(d->img, UKL_WMID_IMG_CK(UKL_P2_IMG_ROWS) + 8u * (ci / CLIF_W_K - d->i0 / CLIF_W_K), d->cw, cs);
        else
            ukl_p2w_far(d->t, d->rooms, d->table, ci, 4u, d->cw, cs);
    }
    ukl_p2w_put(d, 2u, ci, ce - cs);
    d->prev = cs;
    d->n = ci + 1u;
}
// The innermost open node closed at `end` (`UklWMid_close`): its length, an inner node's size.
UKL_INLINE void ukl_p2w_close(UKL_PRIVATE UklP2W* d, uint32_t end)
{
    uint32_t i = d->tp, size = d->n - i;
    ukl_p2w_put(d, 2u, i, end - d->ts);
    if (size > 1u)
        ukl_p2w_put(d, 0u, i, size << 1);
    d->open_len -= 1u;
    if (d->open_len != 0u) {
        UKL_PRIVATE const uint32_t* g = d->f + (d->open_len - 1u) * UKL_WMID_FRAME;
        d->tp = g[0];
        d->tk = g[1];
        d->tl = g[2];
        d->ts = g[3];
    }
}

// Run `j`'s cells into the writer at `t` (its state at byte 0), its side entries and rare tokens kept in `kept`; its
// rows from `i0` in the group's image `img`. The node past its last.
UKL_INLINE uint32_t ukl_p2_lane(UKL_PRIVATE const UklB* fb, UKL_GLOBAL const uint32_t* tokens, uint32_t j, UKL_GLOBAL const uint8_t* t, UKL_GLOBAL uint32_t* kept,
                                UKL_LOCAL uint8_t* img, uint32_t i0)
{
    UklB bv = *fb;
    UKL_PRIVATE const UklB* b = &bv;
    uint32_t count = b->count, a = ukl_b_first(b, j);
    if (ukl_p2_first_node(b, j) == UKL_P1_NONE)
        return 0u;
    uint32_t stop = a + UKL_B_RUN < count ? a + UKL_B_RUN : count;
    uint32_t room = UKL_B_M(b)[UKL_LEX_ROOM];
    // Part 2a's: its first node, the start before it, its frames' depths.
    UklBWords rw = ukl_p1_runs(b) + UKL_P1_RUNW * j;
    uint32_t n = rw[5], prev = rw[6] == UKL_P1_NONE ? 0u : rw[6];
    // The frames open at its start that it closes or writes into, outermost first: from the one below its low point.
    int32_t fd = (int32_t)rw[0], low = fd + (int32_t)rw[1], l0 = low > 0 ? low - 1 : 0;
    uint32_t f[UKL_WMID_FRAME * UKL_P2_FRAMES], nf = 0u;
    int32_t fe = fd < l0 + (int32_t)UKL_P2_FRAMES ? fd : l0 + (int32_t)UKL_P2_FRAMES;
    if (fe > l0) {
        ukl_p2_frames(b, j, l0, fe, f);
        nf = (uint32_t)(fe - l0);
    }
    UklP1Recs recs;
    ukl_p1_recs(&recs, b, count, a, ukl_b_span(b, j)[5]);
    // The record before it (an empty pair's leaf at its first starts there), and the last token's end before it (`e`,
    // the end a close at its start reads): a closer's byte past it, or its token's end.
    uint32_t bp = 0u, e = 0u;
    if (a > 0u) {
        bp = UklP1Recs_get(&recs, a - 1u);
        uint32_t c0 = UKL_B_BRACKET(b->src[bp]);
        if (c0 != 0u && ((c0 - 1u) & 1u) == 0u) {
            e = bp + 1u;
        } else {
            UklP1Recs before;
            ukl_p1_recs(&before, b, count, a - 1u, bp);
            uint32_t tn = 0u, tl = 0u, te = 0u;
            if (ukl_p1_token(&before, tokens, room, bp, &tn, &tl, &te) == 1u)
                e = te;
        }
    }
    UklP2W w;
    w.t = t;
    w.rooms = ukl_w_rooms(t, 0u);
    w.table = ukl_w_part(t, 0u, CLIF_W_PART_TABLE);
    w.cut = ukl_w_get32(t, 0u, CLIF_W_AT_CUT);
    w.per = ukl_w_get32(t, 0u, CLIF_W_AT_PER);
    w.cw = ukl_w_get32(t, 0u, CLIF_W_AT_CW);
    w.kept = kept;
    w.img = img;
    w.i0 = i0;
    w.n = n;
    w.prev = prev;
    w.f = f;
    w.open_len = nf;
    w.tp = w.tk = w.ts = 0u;
    w.tl = CLIF_W_NONE;
    if (nf != 0u) {
        UKL_PRIVATE const uint32_t* g = f + (nf - 1u) * UKL_WMID_FRAME;
        w.tp = g[0];
        w.tk = g[1];
        w.tl = g[2];
        w.ts = g[3];
    }
    UKL_GLOBAL const uint16_t* pb = (UKL_GLOBAL const uint16_t*)ukl_p1_rec_places(b);
    // The file's last run walks on past its last record: the file's end closes what is open.
    uint32_t until = stop == count ? count + 1u : stop;
    UklP2Cur cur;
    ukl_p2c_at(&cur, b, ukl_b_span(b, j)[5]);
    UklP2Next nx = ukl_p2_fetch(&recs, &cur, pb, tokens, count, a);
    for (uint32_t i = a; i < until; i++) {
        bool at_end = i == count;
        UklP2Next cu = nx;
        // The next record's loads before this one's ops.
        if (i + 1u < until)
            nx = ukl_p2_fetch(&recs, &cur, pb, tokens, count, i + 1u);
        uint32_t ent = cu.ent, p = ent & 255u;
        if (p >= UKL_P1_PLACES)
            break;
        UklP2Rec r;
        r.te = r.tl = r.kt = 0u;
        r.pos = cu.pos;
        if (at_end) {
            r.x = UKL_P2_X_END | p;
        } else {
            uint32_t kind = 0u, tn = 0u;
            if (ukl_p2_token(tokens, room, cu.w, r.pos, &kind, &tn, &r.tl, &r.te) == 1u)
                r.kt = kind | (tn << 8);
            // Its step's entry: its place and the byte classes Part 2a stored.
            r.x = p * UKL_P1_CLASSES * UKL_P1_CLASSES + (ent >> 8);
        }
        UklP2Step s = ukl_p2_step(&r);
        uint32_t ein = e;
        for (uint32_t o = 0u; o < 4u; o++) {
            uint32_t op = ukl_p2_op(&s, o);
            if (op == 0u)
                break;
            uint32_t arg = ukl_p2_arg(&s, o);
            if (op == UKL_P1_T_OP_CLOSE) {
                uint32_t end = arg == UKL_P2_END_E ? ein : arg == UKL_P2_END_TOKEN ? r.te : arg == UKL_P2_END_RECORD ? r.pos + 1u : b->n;
                ukl_p2w_close(&w, end);
                continue;
            }
            uint32_t st = op == UKL_P1_T_OP_CHILD_PREV ? bp : r.pos, code = ukl_p2_code(&s, op, arg);
            if (op == UKL_P1_T_OP_OPEN) {
                ukl_p2w_open(&w, code, st);
            } else if (op != UKL_P1_T_OP_TOKEN) {
                ukl_p2w_leaf(&w, code, st, r.pos + 1u);
            } else {
                uint32_t sh = ukl_p2_shape(&r);
                if (sh == 1u) {
                    ukl_p2w_leaf(&w, code, st, r.te);
                } else if (sh == 2u) {
                    ukl_p2w_leaf_in(&w, code, UKL_P2_CHILD, st, st + 1u, r.te - 1u, r.te);
                } else {
                    // The rare list: its record, number, node, parent, rank, last sibling and the start before it; the
                    // writer past its nodes, as if it wrote them (the rare walk writes them and the link before them).
                    uint32_t xi = w.n, pp = UKL_P1_NONE, rank = 0u, last = UKL_P1_NONE;
                    if (w.open_len != 0u) {
                        pp = w.tp;
                        rank = w.tk;
                        last = w.tl == CLIF_W_NONE ? UKL_P1_NONE : w.tl;
                    }
                    uint32_t kk = ukl_atomic_add(kept + UKL_WMID_K_COUNT, 2u);
                    if (kk + 1u < kept[UKL_WMID_K_ROOM]) {
                        UKL_GLOBAL uint32_t* en = kept + ukl_wmid_pool(kept) + (uint64_t)kk * UKL_WMID_K_ENTRY;
                        en[0] = i;
                        en[1] = UKL_P2_RARE | (code << 3);
                        en[2] = xi;
                        en[3] = pp;
                        en[4] = rank;
                        en[5] = UKL_P2_RARE2;
                        en[6] = last;
                        en[7] = xi == 0u ? st : w.prev;
                    }
                    if (w.open_len != 0u) {
                        w.tk = rank + 1u;
                        w.tl = xi;
                    }
                    w.n = xi + s.tn;
                    w.prev = r.tl;
                }
            }
        }
        if (s.eff == UKL_P2_E_TOKEN)
            e = r.te;
        else if (s.eff == UKL_P2_E_RECORD)
            e = r.pos + 1u;
        bp = r.pos;
    }
    return w.n;
}

// Part 2b's SIMD group `c` of the file whose tier 1 row is `at` (as `ukl_p2_thread`): its runs walked a lane each into
// its write image `sh`, which it stores after (`ukl_wmid_img_flush`).
UKL_INLINE void ukl_p2_group(UKL_GLOBAL uint32_t* blk, UKL_GLOBAL const uint32_t* at, UKL_GLOBAL uint8_t* wt, UKL_GLOBAL uint32_t* aux,
                             UKL_GLOBAL const uint32_t* row, uint32_t c, uint32_t lane, UKL_LOCAL uint32_t* sh __UKL_PARAMS)
{
    UklB b;
    ukl_b_file(&b, blk, blk, at);
    UklBWords m = UKL_B_M(&b);
    if (m[UKL_LEX_REFUSED] != 0u || m[UKL_LEX_SHORT] != 0u || m[UKL_LEX_B_BAD] != UKL_B_NONE || ukl_p1_err(&b)[0] != UKL_P1_NONE)
        return;
    UKL_GLOBAL const uint8_t* t = wt + row[0];
    UKL_GLOBAL uint32_t* kept = aux + row[1];
    uint32_t j = c * UKL_SIMD_WIDTH + lane;
    bool on = j < b.chunks * UKL_SIMD_WIDTH;
    // The group's first node: its image's.
    uint32_t i0 = ukl_sg_min(on ? ukl_p2_first_node(&b, j) : UKL_P1_NONE __UKL_ARGS);
    if (i0 == UKL_P1_NONE)
        return;
    for (uint32_t k = lane; k < UKL_P2_SHARED; k += UKL_SIMD_WIDTH)
        sh[k] = 0u;
    ukl_sg_barrier();
    UKL_LOCAL uint8_t* img = (UKL_LOCAL uint8_t*)sh;
    uint32_t n1 = on ? ukl_p2_lane(&b, blk + at[4], j, t, kept, img, i0) : 0u;
    n1 = ukl_sg_max(n1 __UKL_ARGS);
    ukl_sg_barrier();
    uint32_t f0[UKL_WMID_FRAME];
    UklWMid w = ukl_wmid_resume(t, 0u, 0u, 0u, f0, 0u, kept);
    w.img = img;
    w.i0 = i0;
    w.cap = UKL_P2_IMG_ROWS;
    ukl_wmid_img_flush(&w, n1, lane);
}
