// ukl/part2_walk.h: tier 2's Part 2b (decision 0726 §33, §36): the one walk of each run that writes it.
// Written by hand: generic over the grammar's step table (`UKL_P1_TABLE`, `UKL_P2_*`, the printer's).
//
// WALK walks each run from every place it can start at and stores what each walk counts (its slots' rows); SUM picks
// each run's from its true place: its nodes, its depths, the frames it leaves open (Part 2a's counts, its run words).
// Part 2b then walks each run once, a thread a run, from its place, its first node and the start before it: each
// record's place by Part 1's step (the levels below the run's start found by the group, as WALK does), its step's
// table entry by that place and the classes of its byte and the next record's, its token the token pass's word. It
// writes every cell as it makes the node, through the writer's own frame stack (open, leaf, leaf in, close), but those
// on the frames open at the run's start, which it cannot know without every run before it walked: their children's
// links and their closes. Those it keeps (the run's deferred cells, `UKL_P2D_*`), and pushes the frames it leaves
// open. The fix-up, a launch after, writes them from the frames open at the run's start (the frame walk's); a run with
// more than its words hold it walks again, writing those alone. A token of more than its node and content is walked
// apart, a thread a token (the rare list, `ukl_p2_rare`).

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

// A record read ahead (`ukl_p2_fetch`): its start, its first byte, its token's word (`UKL_TOKEN_NONE`: none). The
// next record's start is found from the cursor's masks alone (a record's mask has no bit inside a token: the token's
// end only told the seek where to start), so the next record's loads go out before this one's ops. Past the file's
// last record: its length, and the byte there (the walk's column reads it, as Part 1's).
typedef struct UklP2Next {
    uint32_t pos, byte, w;
} UklP2Next;
UKL_INLINE UklP2Next ukl_p2_fetch(UKL_PRIVATE const UklB* b, UKL_PRIVATE UklP2Cur* cur, UKL_GLOBAL const uint32_t* tokens, uint32_t count, uint32_t i)
{
    UklP2Next x;
    x.w = UKL_TOKEN_NONE;
    if (i >= count) {
        x.pos = b->n;
        x.byte = b->src[b->n];
        return x;
    }
    uint32_t k = UKL_P1_NONE;
    x.pos = ukl_p2c_next(cur, b, &k);
    x.byte = b->src[x.pos];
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
// past it are stored where they lie. After it, the lanes' levels below their runs' starts (`ukl_p1_levels`'s).
#ifndef UKL_P2_IMG_ROWS
#define UKL_P2_IMG_ROWS 1024u
#endif
#define UKL_P2_IMG_WORDS ((UKL_WMID_IMG_BYTES(UKL_P2_IMG_ROWS) + 3u) / 4u)
#define UKL_P2_SHARED (UKL_P2_IMG_WORDS + (UKL_SIMD_WIDTH * UKL_P1_LV + 3u) / 4u)

// Part 2b's phases on its kernel (`p2w`): the walk (each run's cells but those on frames open at its start), then the
// fix-up (those cells, the frames known).
#define UKL_P2W_PH_WALK 0u
#define UKL_P2W_PH_FIX 1u
// The file's scratch, from its row (`ukl_p2_thread`'s, `ukl_p2_group`'s).
UKL_INLINE UKL_GLOBAL uint32_t* ukl_p2_kept(UKL_GLOBAL uint32_t* aux, UKL_GLOBAL const uint32_t* row)
{
    UKL_GLOBAL uint32_t* kept = aux + row[1];
#if defined(UKL_CUDA)
    // CUDA 13.0's back end for the GB10 (sm_121) computed `aux + row[1]` as its low 32 bits alone (a `ULEA`, no
    // `ULEA.HI.X`: the high half 0), every kept entry's read and atomic then an illegal address (the walk's rare
    // tokens, the fix-up's). The pointer through an `asm` that takes it in a 64-bit register pair is computed whole.
    asm("" : "+l"(kept));
#endif
    return kept;
}

// A run's deferred cells (decision 0726 §36): those on frames open at its start, which the walk cannot write (it knows
// neither their nodes, their children so far, nor their starts): its children's links into them, and their closes.
// `UKL_P2D_W` words a run, in SUM's slots' rows' words (`ukl_p1_slot_rows`: read before Part 2b), what the fix-up needs
// to write them from those frames: its first word `UKL_P2D_OVER` where the run has more than they hold (the fix-up then
// walks it again), `UKL_P2D_ANY` where it has any, its events' words (its low byte); then its children's nodes, a bit
// each from its first node (`UKL_P2D_KW` words); then its events, in order, in the rest: a close (`UKL_P2D_CLOSE`, the
// nodes made before it from its first node, then its end) or a rare token among the children (its entry's place among
// the kept, `ukl_p2_rare`'s, whose parent, rank and last sibling the fix-up sets). The children before a close are
// those of the frame it closes; those after it, of the frame below. Past its room, the walk keeps nothing more (no
// rare token's entry either: the fix-up's walk keeps those, and sets those it kept). A run of ordinary JSON makes more
// than 64 nodes, or closes more than 2 such frames, in about 3 of 10 runs: with 8 words the fix-up walked a run again in
// every SIMD group.
#define UKL_P2D_W UKL_P1_SRW
#define UKL_P2D_OVER 0x80000000u
#define UKL_P2D_ANY 0x40000000u
#define UKL_P2D_CLOSE 0x80000000u
// The words of children's bits, and the words used of the run's (`UKL_P2D_W`): fewer where a test sets them, so that
// runs run past them and are walked again.
#ifndef UKL_P2D_KW
#define UKL_P2D_KW 6u
#endif
#ifndef UKL_P2D_ROOM
#define UKL_P2D_ROOM UKL_P2D_W
#endif
#define UKL_P2D_KIDS (32u * UKL_P2D_KW)
#define UKL_P2D_EV (1u + UKL_P2D_KW)
#define UKL_P2D_EVW (UKL_P2D_ROOM - UKL_P2D_EV)
#if UKL_P1_SRW < 1u + UKL_P2D_KW + 2u || UKL_P2D_ROOM > UKL_P2D_W || UKL_P2D_ROOM < UKL_P2D_EV + 1u
#error "Part 2b's deferred cells are kept in SUM's slots' rows' words"
#endif
// Interleaved by SIMD group (a column a word): run `j`'s word `k` (`UKL_P2D`) at `k` times the group's width past its
// lane's, so that a group's lanes reading or writing one word touch one line, not one each.
UKL_INLINE UklBWords ukl_p2_deferred(UKL_PRIVATE const UklB* b, uint32_t j)
{
    return ukl_p1_slot_rows(b) + UKL_P2D_W * (j - j % UKL_SIMD_WIDTH) + j % UKL_SIMD_WIDTH;
}
#define UKL_P2D(dw, k) ((dw)[(uint32_t)(k) * UKL_SIMD_WIDTH])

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
// The frames open at the run's start are its first `nf0` (outer): the walk (`mode` 0) writes every cell but those on
// them, and marks the run (`over`) where it has any; the fix-up (`mode` 1) those alone, the frames known.
typedef struct UklP2W {
    UKL_GLOBAL const uint8_t* t;
    uint64_t rooms, table;
    UKL_GLOBAL uint32_t* kept;
    UKL_LOCAL uint8_t* img;
    uint32_t i0, n, prev, cut, per, cw;
    UKL_PRIVATE uint32_t* f;
    uint32_t open_len, tp, tk, tl, ts;
    uint32_t nf0, mode, over;
    // The walk's deferred cells (`UKL_P2D_*`), stored as found in the run's words `dw`: the run's first node, the word
    // of children's bits being made and its index (a node's is past the one before's), the closes so far, whether any.
    UKL_GLOBAL uint32_t* dw;
    uint32_t n0, kw, kbits, ds, any;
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

// Whether the innermost frame is one open at the run's start.
UKL_INLINE bool ukl_p2w_outer(UKL_PRIVATE const UklP2W* d) { return d->open_len != 0u && d->open_len <= d->nf0; }
// Whether a link `v` escapes its array (`ukl_p2w_put`'s test).
UKL_INLINE bool ukl_p2w_escapes(uint32_t v)
{
    uint32_t w = UKL_WMID_WA(0u), esc = w >= 4u ? 0xffffffffu : (1u << (8u * w)) - 1u;
    return w <= 4u && v >= esc;
}
// The walk's child `i` of a frame open at the run's start, deferred; after another of the run's, its link to it
// written where it is a plain one (the fix-up's where its rank makes it a checkpoint's, or where it escapes: a cell
// written twice keeps one side entry).
UKL_INLINE void ukl_p2w_defer_kid(UKL_PRIVATE UklP2W* d, uint32_t i)
{
    uint32_t x = i - d->n0;
    d->any = 1u;
    if (x < UKL_P2D_KIDS) {
        for (; d->kw < x >> 5; d->kw++) {
            UKL_P2D(d->dw, 1u + d->kw) = d->kbits;
            d->kbits = 0u;
        }
        d->kbits |= 1u << (x & 31u);
    } else {
        d->over = 1u;
    }
}
UKL_INLINE void ukl_p2w_defer_child(UKL_PRIVATE UklP2W* d, uint32_t i, uint32_t last)
{
    ukl_p2w_defer_kid(d, i);
    uint32_t v = ((i - last) << 2) | 1u;
    if (last != CLIF_W_NONE && !ukl_p2w_escapes(v))
        ukl_p2w_put(d, 0u, i - 1u, v);
}
UKL_INLINE void ukl_p2w_defer_close(UKL_PRIVATE UklP2W* d, uint32_t end)
{
    d->any = 1u;
    if (d->over == 0u && d->ds + 2u <= UKL_P2D_EVW) {
        UKL_P2D(d->dw, UKL_P2D_EV + d->ds) = UKL_P2D_CLOSE | (d->n - d->n0);
        UKL_P2D(d->dw, UKL_P2D_EV + d->ds + 1u) = end;
        d->ds += 2u;
    } else {
        d->over = 1u;
    }
}
// The walk's rare token at node `xi`, a child of a frame open at the run's start: whether its entry is kept now (its
// place then `ukl_p2w_defer_rare`'s), its parent the fix-up's.
UKL_INLINE bool ukl_p2w_rare_room(UKL_PRIVATE UklP2W* d, uint32_t xi)
{
    ukl_p2w_defer_kid(d, xi);
    if (d->over == 0u && d->ds < UKL_P2D_EVW)
        return true;
    d->over = 1u;
    return false;
}
UKL_INLINE void ukl_p2w_defer_rare(UKL_PRIVATE UklP2W* d, uint32_t kk)
{
    UKL_P2D(d->dw, UKL_P2D_EV + d->ds) = kk;
    d->ds += 1u;
}
// The fix-up's walk's next rare token on a frame open at the run's start that the walk kept: its entry's place
// (`UKL_P1_NONE`: none, the walk's room ran out before it).
UKL_INLINE uint32_t ukl_p2w_kept_rare(UKL_PRIVATE UklP2W* d)
{
    uint32_t n = UKL_P2D(d->dw, 0) & 255u;
    while (d->ds < n) {
        uint32_t v = UKL_P2D(d->dw, UKL_P2D_EV + d->ds);
        d->ds += (v & UKL_P2D_CLOSE) != 0u ? 2u : 1u;
        if ((v & UKL_P2D_CLOSE) == 0u)
            return v;
    }
    return UKL_P1_NONE;
}

// Node `i`'s row: its code `number`, its gap, its checkpoint, its link from the node before it among its parent's
// children (`ukl_wmid_node`'s).
UKL_INLINE void ukl_p2w_node(UKL_PRIVATE UklP2W* d, uint32_t number, uint32_t start, bool push)
{
    uint32_t i = d->n;
    bool walk = d->mode == 0u;
    if (d->open_len != 0u) {
        uint32_t p = d->tp, idx = d->tk, last = d->tl;
        d->tk = idx + 1u;
        d->tl = i;
        bool outer = ukl_p2w_outer(d);
        if (outer && walk)
            ukl_p2w_defer_child(d, i, last);
        else if (outer != walk && i - 1u != p)
            ukl_p2w_put(d, 0u, i - 1u, idx % CLIF_W_K == 0u ? ((i - p) << 2) | 3u : ((i - last) << 2) | 1u);
    }
    if (walk) {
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
    if (d->mode == 0u)
        ukl_p2w_put(d, 2u, i, end - start);
}
// A node of one leaf child, both at once (`UklWMid_leaf_in`).
UKL_INLINE void ukl_p2w_leaf_in(UKL_PRIVATE UklP2W* d, uint32_t number, uint32_t child, uint32_t start, uint32_t cs, uint32_t ce, uint32_t end)
{
    uint32_t i = d->n;
    ukl_p2w_node(d, number, start, false);
    uint32_t ci = i + 1u;
    if (d->mode == 0u) {
        ukl_p2w_put(d, 2u, i, end - start);
        ukl_p2w_put(d, 0u, i, 2u << 1);
        uint32_t x = ci - d->i0;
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
    }
    d->prev = cs;
    d->n = ci + 1u;
}
// The innermost open node closed at `end` (`UklWMid_close`): its length, an inner node's size.
UKL_INLINE void ukl_p2w_close(UKL_PRIVATE UklP2W* d, uint32_t end)
{
    uint32_t i = d->tp, size = d->n - i;
    bool outer = ukl_p2w_outer(d);
    if (outer && d->mode == 0u) {
        ukl_p2w_defer_close(d, end);
    } else if (outer == (d->mode != 0u)) {
        ukl_p2w_put(d, 2u, i, end - d->ts);
        if (size > 1u)
            ukl_p2w_put(d, 0u, i, size << 1);
    }
    if (outer)
        d->nf0 -= 1u;
    d->open_len -= 1u;
    if (d->open_len != 0u) {
        UKL_PRIVATE const uint32_t* g = d->f + (d->open_len - 1u) * UKL_WMID_FRAME;
        d->tp = g[0];
        d->tk = g[1];
        d->tl = g[2];
        d->ts = g[3];
    }
}

// The frames a run opens and leaves open after its last record (before the file's end closes them), outermost first,
// at its place among Part 2a's `fat` (SUM's count: past their room, the host runs the file again with that), for the
// frame walk.
UKL_INLINE void ukl_p2_push_frames(UKL_PRIVATE const UklB* b, UKL_PRIVATE const UklP2W* w, uint32_t fat)
{
    UklBWords fw = ukl_p1_frames(b);
    uint32_t cnt = w->open_len - w->nf0;
    if (fat + cnt > fw[0])
        return;
    for (uint32_t k = 0u; k < cnt; k++) {
        UklBWords to = fw + 2u + UKL_P1_FW * (fat + k);
        uint32_t q = w->nf0 + k;
        if (q + 1u == w->open_len) {
            to[0] = w->tp;
            to[1] = w->tk;
            to[2] = w->tl;
            to[3] = w->ts;
        } else {
            UKL_PRIVATE const uint32_t* g = w->f + q * UKL_WMID_FRAME;
            to[0] = g[0];
            to[1] = g[1];
            to[2] = g[2];
            to[3] = g[3];
        }
    }
}

// Run `j`'s cells into the writer at `t` (its state at byte 0), its side entries and rare tokens kept in `kept`; its
// rows from `i0` in the group's image `img` (the fix-up's: none, every row where it lies). The node past its last.
// Part 1's walk from the run's place (`ukl_p1_run`'s, one slot, no counts): each record's place, its step's table entry
// by it and the byte classes of its first byte and the next record's; the text's levels (its depth `depth` at its start,
// B's less an empty pair's it starts inside, `pe`; those below in `lv`, `ukl_p1_levels`'s). `bp`: the record before
// it's start. `mode` 0 the walk, 1 the fix-up (`UklP2W`'s): the walk pushes the frames it leaves open (Part 2a's, after
// those before it: SUM's count) and marks the run.
UKL_INLINE uint32_t ukl_p2_lane(UKL_PRIVATE const UklB* fb, UKL_GLOBAL const uint32_t* tokens, uint32_t j, UKL_GLOBAL const uint8_t* t, UKL_GLOBAL uint32_t* kept,
                                UKL_GLOBAL const uint32_t* starts, UKL_LOCAL uint8_t* img, uint32_t i0, UKL_LOCAL const uint8_t* lv, uint32_t mode, int32_t depth, bool pe,
                                uint32_t bp)
{
    UklB bv = *fb;
    UKL_PRIVATE const UklB* b = &bv;
    UklBWords m = UKL_B_M(b);
    uint32_t count = b->count, a = ukl_b_first(b, j);
    if (ukl_p2_first_node(b, j) == UKL_P1_NONE)
        return 0u;
    uint32_t stop = a + UKL_B_RUN < count ? a + UKL_B_RUN : count;
    uint32_t room = m[UKL_LEX_ROOM];
    // Part 2a's: its first node, the start before it, its frames' depths.
    UklBWords rw = ukl_p1_runs(b) + UKL_P1_RUNW * j;
    uint32_t n = rw[5], prev = rw[6] == UKL_P1_NONE ? 0u : rw[6];
    // The frames open at its start that it closes or writes into, outermost first: from the one below its low point
    // (the fix-up's: the frame walk's).
    int32_t fd = (int32_t)rw[0], low = fd + (int32_t)rw[1], l0 = low > 0 ? low - 1 : 0;
    uint32_t f[UKL_WMID_FRAME * UKL_P2_FRAMES], nf = 0u;
    int32_t fe = fd < l0 + (int32_t)UKL_P2_FRAMES ? fd : l0 + (int32_t)UKL_P2_FRAMES;
    if (fe > l0) {
        if (mode != 0u)
            ukl_p2_frames(b, starts, j, l0, fe, f);
        nf = (uint32_t)(fe - l0);
    }
    // The last token's end before it (`e`, the end a close at its start reads): the record before it's closer's byte
    // past it, or its token's end.
    uint32_t e = 0u;
    if (a > 0u) {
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
    // The walk's place, and the text's levels: the floor of the run's own (`st` holds those above it), lowered as it
    // closes levels below its start.
    int32_t base = depth, start = depth;
    UklBStack st;
    st.lo = 0u;
    st.hi = 0u;
    st.sp = 0u;
    uint32_t place = ukl_p1_span_place(b)[j], lastc = UKL_P1_CLASS(b->src[m[UKL_LEX_LAST] - 1u]);
    UklP2W w;
    w.t = t;
    w.rooms = ukl_w_rooms(t, 0u);
    w.table = ukl_w_part(t, 0u, CLIF_W_PART_TABLE);
    w.cut = ukl_w_get32(t, 0u, CLIF_W_AT_CUT);
    w.per = ukl_w_get32(t, 0u, CLIF_W_AT_PER);
    w.cw = ukl_w_get32(t, 0u, CLIF_W_AT_CW);
    w.kept = kept;
    w.img = img;
    // The fix-up's rows all where they lie: none in an image.
    w.i0 = mode == 0u ? i0 : 0u - (UKL_P2_IMG_ROWS + 1u);
    w.n = n;
    w.prev = prev;
    w.f = f;
    w.open_len = nf;
    w.nf0 = nf;
    w.mode = mode;
    w.over = 0u;
    w.n0 = n;
    w.dw = ukl_p2_deferred(b, j);
    w.kw = w.kbits = w.ds = w.any = 0u;
    // The walk's frames open at the run's start: no child of theirs yet (`defer_child`'s last).
    if (mode == 0u)
        for (uint32_t q = 0u; q < nf; q++)
            f[q * UKL_WMID_FRAME + 2u] = CLIF_W_NONE;
    w.tp = w.tk = w.ts = 0u;
    w.tl = CLIF_W_NONE;
    if (nf != 0u && mode != 0u) {
        UKL_PRIVATE const uint32_t* g = f + (nf - 1u) * UKL_WMID_FRAME;
        w.tp = g[0];
        w.tk = g[1];
        w.tl = g[2];
        w.ts = g[3];
    }
    // The file's last run walks on past its last record: the file's end closes what is open.
    uint32_t until = stop == count ? count + 1u : stop;
    UklP2Cur cur;
    ukl_p2c_at(&cur, b, ukl_b_span(b, j)[5]);
    UklP2Next nx = ukl_p2_fetch(b, &cur, tokens, count, a);
    for (uint32_t i = a; i < until; i++) {
        bool at_end = i == count;
        if (at_end && mode == 0u)
            ukl_p2_push_frames(b, &w, rw[4]);
        UklP2Next cu = nx;
        // The next record's loads before this one's ops; past a long token, from its end (no record starts inside
        // it), not over its blocks' masks.
        if (i < count) {
            if ((cu.w & 15u) == UKL_TOKEN_LONG)
                ukl_p2c_at(&cur, b, tokens[room + UKL_TOKEN_LONG_WORDS * (cu.w >> 4) + 2u]);
            nx = ukl_p2_fetch(b, &cur, tokens, count, i + 1u);
        }
        uint32_t p = place;
        if (p >= UKL_P1_PLACES)
            break;
        UklP2Rec r;
        r.te = r.tl = r.kt = 0u;
        r.pos = cu.pos;
        if (at_end) {
            r.x = UKL_P2_X_END | p;
        } else {
            uint32_t kind = 0u, tn = 0u;
            bool tk = ukl_p2_token(tokens, room, cu.w, r.pos, &kind, &tn, &r.tl, &r.te) == 1u;
            if (tk)
                r.kt = kind | (tn << 8);
            uint32_t byte = cu.byte, nbyte = nx.byte;
            uint32_t col = UKL_P1_CLASS(byte) * UKL_P1_CLASSES + UKL_P1_CLASS(nbyte);
            r.x = p * UKL_P1_CLASSES * UKL_P1_CLASSES + col;
            // The place after it: its step's (Part 1's), a level it closes returning to its enclosing level's kind's.
            uint32_t code = UKL_B_BRACKET(byte), ncode = UKL_B_BRACKET(nbyte);
            bool opener = code != 0u && ((code - 1u) & 1u) != 0u, closer = code != 0u && !opener;
            bool eo = opener && ncode + 1u == code, ec = closer && pe;
            uint32_t popc = UKL_P1_REFUSED;
            if (closer && !ec && depth > 0) {
                int32_t d2 = depth - 1;
                uint32_t kind2 = UKL_P1_ROOT;
                if (d2 > base)
                    kind2 = ukl_b_at(&st, (uint32_t)(d2 - base - 1));
                else if (d2 > 0 && start - d2 < (int32_t)UKL_P1_LV)
                    kind2 = lv[start - d2];
                popc = UKL_P1_CONT(kind2);
            }
            uint32_t e0 = UKL_P1_TABLE(r.x), e1 = (e0 >> 6) & 15u, np = e0 & 63u;
            bool last = i + 1u == count, top = depth == (int32_t)UKL_B_DEPTH, bottom = depth == 0;
            bool dead = np == UKL_P1_PLACES || ((e1 & UKL_P1_T_CHECK_DEPTH_MAX) != 0u && top) || ((e1 & UKL_P1_T_CHECK_DEPTH_POS) != 0u && bottom) ||
                        ((e1 & UKL_P1_T_CHECK_END) != 0u && !last) || ((e1 & UKL_P1_T_CHECK_LAST) != 0u && ((e0 >> 10) & 63u) != lastc);
            for (uint32_t o = e0 >> 16; o != 0u && !dead; o >>= 4)
                if ((o & 15u) == UKL_P1_T_OP_TOKEN && !tk)
                    dead = true;
            place = dead ? UKL_P1_REFUSED : np == UKL_P1_T_POP ? popc : np;
            // The text's levels after the record.
            if (opener && !eo) {
                ukl_b_push(&st, (code - 1u) >> 1);
                depth++;
            } else if (closer && !ec && depth > 0) {
                if (depth > base)
                    ukl_b_pop(&st);
                else
                    base = depth - 1;
                depth--;
            }
            pe = eo;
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
            uint32_t sp = op == UKL_P1_T_OP_CHILD_PREV ? bp : r.pos, code = ukl_p2_code(&s, op, arg);
            if (op == UKL_P1_T_OP_OPEN) {
                ukl_p2w_open(&w, code, sp);
            } else if (op != UKL_P1_T_OP_TOKEN) {
                ukl_p2w_leaf(&w, code, sp, r.pos + 1u);
            } else {
                uint32_t sh = ukl_p2_shape(&r);
                if (sh == 1u) {
                    ukl_p2w_leaf(&w, code, sp, r.te);
                } else if (sh == 2u) {
                    ukl_p2w_leaf_in(&w, code, UKL_P2_CHILD, sp, sp + 1u, r.te - 1u, r.te);
                } else {
                    // The rare list: its record, number, node, parent, rank, last sibling and the start before it; the
                    // writer past its nodes, as if it wrote them (the rare walk writes them and the link before them).
                    // Kept by the pass that knows its parent.
                    uint32_t xi = w.n, pp = UKL_P1_NONE, rank = 0u, last = UKL_P1_NONE;
                    if (w.open_len != 0u) {
                        pp = w.tp;
                        rank = w.tk;
                        last = w.tl == CLIF_W_NONE ? UKL_P1_NONE : w.tl;
                    }
                    // On a frame open at the run's start: the walk keeps it, its parent the fix-up's, while it has room
                    // to say so; the fix-up's walk sets those it kept and keeps the rest.
                    bool outer = ukl_p2w_outer(&w), keep = outer == (mode != 0u);
                    if (outer && mode == 0u)
                        keep = ukl_p2w_rare_room(&w, xi);
                    uint32_t kk = outer && mode != 0u ? ukl_p2w_kept_rare(&w) : UKL_P1_NONE;
                    if (kk != UKL_P1_NONE) {
                        if (kk + 1u < kept[UKL_WMID_K_ROOM]) {
                            UKL_GLOBAL uint32_t* en = kept + ukl_wmid_pool(kept) + (uint64_t)kk * UKL_WMID_K_ENTRY;
                            en[3] = pp;
                            en[4] = rank;
                            en[6] = last;
                        }
                    } else if (keep) {
                        kk = ukl_atomic_add(kept + UKL_WMID_K_COUNT, 2u);
                        if (outer && mode == 0u)
                            ukl_p2w_defer_rare(&w, kk);
                        if (kk + 1u < kept[UKL_WMID_K_ROOM]) {
                            UKL_GLOBAL uint32_t* en = kept + ukl_wmid_pool(kept) + (uint64_t)kk * UKL_WMID_K_ENTRY;
                            en[0] = i;
                            en[1] = UKL_P2_RARE | (code << 3);
                            en[2] = xi;
                            en[3] = pp;
                            en[4] = rank;
                            en[5] = UKL_P2_RARE2;
                            en[6] = last;
                            en[7] = xi == 0u ? sp : w.prev;
                        }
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
    if (mode == 0u) {
        if (until == stop)
            ukl_p2_push_frames(b, &w, rw[4]);
        // The rest of its children's words, and its first word.
        if (w.any != 0u && w.over == 0u)
            for (; w.kw < UKL_P2D_KW; w.kw++) {
                UKL_P2D(w.dw, 1u + w.kw) = w.kbits;
                w.kbits = 0u;
            }
        UKL_P2D(w.dw, 0) = (w.over != 0u ? UKL_P2D_OVER : 0u) | (w.any != 0u ? UKL_P2D_ANY : 0u) | w.ds;
    }
    return w.n;
}

// The fix-up's state for a run (`ukl_p2_fix`): its writer (its rows where they lie), its words, its first node, its
// children's word being read and its bits left; the frames open at its start (`f`, the frame walk's) and the one its
// children are of now (`q`: its node, children so far, last child, start, whether it has one in the run yet).
typedef struct UklP2Fx {
    UklP2W w;
    UKL_GLOBAL const uint32_t* dw;
    UKL_PRIVATE const uint32_t* f;
    uint32_t n0, kw, bits, p, k, last, ts;
    int32_t q;
    bool first;
    // The block its last cell was in, and its room.
    uint32_t hb;
    uint64_t room;
} UklP2Fx;
// Row `i`'s value `v` in array `a`, the fix-up's: past its width a side entry and the escape (`ukl_p2w_put`'s), stored
// where the row lies (every row it writes is outside an image), the block's room kept from the last cell's.
UKL_INLINE void ukl_p2fx_put(UKL_PRIVATE UklP2Fx* x, uint32_t a, uint32_t i, uint32_t v)
{
    uint32_t w = UKL_WMID_WA(a), esc = w >= 4u ? 0xffffffffu : (1u << (8u * w)) - 1u;
    if (w <= 4u && v >= esc) {
        ukl_wmid_entry_at(x->w.kept, i / CLIF_W_Z, a + 1u, i % CLIF_W_Z, v);
        v = esc;
    }
    uint32_t bk = i / CLIF_W_Z, j = i % CLIF_W_Z, r = a + 1u;
    if (bk != x->hb) {
        x->hb = bk;
        x->room = x->w.rooms + ukl_w_ld32(x->w.t, x->w.table + (uint64_t)bk * CLIF_W_TABLE);
    }
    uint64_t at = r == 4u ? x->room + UKL_WMID_AT(4u) + (uint64_t)(j / CLIF_W_K) * w : x->room + UKL_WMID_AT(r) + (uint64_t)j * w;
    ukl_wmid_store((UKL_GLOBAL uint8_t*)x->w.t, at, w, v);
}
UKL_INLINE void ukl_p2fx_frame(UKL_PRIVATE UklP2Fx* x)
{
    if (x->q < 0)
        return;
    UKL_PRIVATE const uint32_t* g = x->f + (uint32_t)x->q * UKL_WMID_FRAME;
    x->p = g[0];
    x->k = g[1];
    x->last = g[2];
    x->ts = g[3];
    x->first = true;
}
// The children before node `lim` (from the first): each one's link the walk did not write (its frame's first in the
// run, a checkpoint's rank, an escape); node `rare` a rare token's, its entry `en` given its parent, rank and last
// sibling instead (the rare walk writes its link).
UKL_INLINE void ukl_p2fx_kids(UKL_PRIVATE UklP2Fx* x, uint32_t lim, uint32_t rare, UKL_GLOBAL uint32_t* en)
{
    for (;;) {
        while (x->bits == 0u && x->kw + 1u < UKL_P2D_KW) {
            x->kw++;
            x->bits = UKL_P2D(x->dw, 1u + x->kw);
        }
        uint32_t o = 32u * x->kw + ukl_ctz32(x->bits);
        if (x->bits == 0u || o >= lim || x->q < 0)
            return;
        x->bits &= x->bits - 1u;
        uint32_t i = x->n0 + o, plain = ((i - x->last) << 2) | 1u;
        bool cp = x->k % CLIF_W_K == 0u;
        if (o == rare) {
            en[3] = x->p;
            en[4] = x->k;
            en[6] = x->last == CLIF_W_NONE ? UKL_P1_NONE : x->last;
        } else if (i - 1u != x->p && (x->first || cp || ukl_p2w_escapes(plain))) {
            ukl_p2fx_put(x, 0u, i - 1u, cp ? ((i - x->p) << 2) | 3u : plain);
        }
        x->k++;
        x->last = i;
        x->first = false;
    }
}
// Run `j`'s deferred cells (`ukl_p2_deferred`) from the `nf` frames open at its start in `f` (outermost first), its
// events in order: its children's links, its closes' lengths and sizes, its rare tokens' entries' parents.
UKL_INLINE void ukl_p2_fix(UKL_PRIVATE const UklB* b, uint32_t j, UKL_GLOBAL const uint8_t* t, UKL_GLOBAL uint32_t* kept, UKL_PRIVATE const uint32_t* f,
                           int32_t nf)
{
    UklBWords dw = ukl_p2_deferred(b, j), rw = ukl_p1_runs(b) + UKL_P1_RUNW * j;
    UklP2Fx x;
    x.w.t = t;
    x.w.rooms = ukl_w_rooms(t, 0u);
    x.w.table = ukl_w_part(t, 0u, CLIF_W_PART_TABLE);
    x.w.kept = kept;
    x.w.i0 = 0u - (UKL_P2_IMG_ROWS + 1u);
    x.hb = UKL_P1_NONE;
    x.room = 0u;
    x.dw = dw;
    x.f = f;
    x.n0 = rw[5];
    x.kw = 0u;
    x.bits = UKL_P2D(dw, 1);
    x.q = nf - 1;
    ukl_p2fx_frame(&x);
    uint32_t n = UKL_P2D(dw, 0) & 255u;
    for (uint32_t e = 0u; e < n && x.q >= 0;) {
        uint32_t v = UKL_P2D(dw, UKL_P2D_EV + e);
        if ((v & UKL_P2D_CLOSE) != 0u) {
            uint32_t made = v & ~UKL_P2D_CLOSE, end = UKL_P2D(dw, UKL_P2D_EV + e + 1u);
            e += 2u;
            ukl_p2fx_kids(&x, made, UKL_P1_NONE, (UKL_GLOBAL uint32_t*)dw);
            if (x.q < 0)
                break;
            uint32_t size = x.n0 + made - x.p;
            ukl_p2fx_put(&x, 2u, x.p, end - x.ts);
            if (size > 1u)
                ukl_p2fx_put(&x, 0u, x.p, size << 1);
            x.q--;
            ukl_p2fx_frame(&x);
        } else {
            e += 1u;
            if (v + 1u >= kept[UKL_WMID_K_ROOM])
                continue;
            UKL_GLOBAL uint32_t* en = kept + ukl_wmid_pool(kept) + (uint64_t)v * UKL_WMID_K_ENTRY;
            uint32_t o = en[2] - x.n0;
            ukl_p2fx_kids(&x, o + 1u, o, en);
        }
    }
    ukl_p2fx_kids(&x, UKL_P1_NONE, UKL_P1_NONE, (UKL_GLOBAL uint32_t*)dw);
}

// Run `j`'s fix-up, lane `lane` of a SIMD group of runs (`UKL_P2_PH_FIX`, after the walk): its deferred cells written
// from its words and the frames open at its start (the frame walk's: `ukl_p2_fix`); where they ran past its words, its
// group listed in `redo` (by its first such run) to be walked again (`UKL_P2W_PH_FIX`). A launch of its own: in the
// walk's kernel it walked every group again to find the few runs marked over.
UKL_INLINE void ukl_p2_fixup(UKL_PRIVATE const UklB* b, uint32_t j, UKL_GLOBAL const uint8_t* t, UKL_GLOBAL uint32_t* kept, UKL_GLOBAL uint32_t* redo,
                             uint32_t lane __UKL_PARAMS)
{
    bool on = j < b->chunks * UKL_SIMD_WIDTH && ukl_p2_first_node(b, j) != UKL_P1_NONE;
    uint32_t h = on ? UKL_P2D(ukl_p2_deferred(b, j), 0) : 0u;
    ukl_mask_t over = ukl_sg_ballot((h & UKL_P2D_OVER) != 0u __UKL_ARGS);
    if (over != 0u && lane == ukl_mask_lowest(over))
        redo[UKL_P2_REDO_LIST + ukl_atomic_add(redo + UKL_P2_REDO, 1u)] = j / UKL_SIMD_WIDTH;
    // Its frames: from the one below its low point to the one it starts in (`ukl_p2_lane`'s).
    int32_t l0 = 0, fe = 0;
    if (on) {
        UklBWords rw = ukl_p1_runs(b) + UKL_P1_RUNW * j;
        int32_t fd = (int32_t)rw[0], low = fd + (int32_t)rw[1];
        l0 = low > 0 ? low - 1 : 0;
        fe = fd < l0 + (int32_t)UKL_P2_FRAMES ? fd : l0 + (int32_t)UKL_P2_FRAMES;
    }
    bool need = (h & (UKL_P2D_OVER | UKL_P2D_ANY)) == UKL_P2D_ANY && fe > l0;
    if (!need)
        return;
    uint32_t f[UKL_WMID_FRAME * UKL_P2_FRAMES];
    ukl_p2_frames(b, redo, j, l0, fe, f);
    ukl_p2_fix(b, j, t, kept, f, fe - l0);
}

// Part 2b's SIMD group `c` in phase `ph` (`UKL_P2W_PH_*`) of the file whose tier 1 row is `at` (as `ukl_p2_thread`):
// the walk, its runs a lane each into its write image `sh`, which it stores after (`ukl_wmid_img_flush`); or its runs
// marked over walked again for their cells on frames open at their starts, where they lie. The levels below each run's
// start found first, the group's lanes together (`ukl_p1_levels`).
UKL_INLINE void ukl_p2_group(UKL_GLOBAL uint32_t* blk, UKL_GLOBAL const uint32_t* at, UKL_GLOBAL uint8_t* wt, UKL_GLOBAL uint32_t* aux,
                             UKL_GLOBAL const uint32_t* row, UKL_GLOBAL const uint32_t* redo, uint32_t ph, uint32_t c, uint32_t lane, UKL_LOCAL uint32_t* sh __UKL_PARAMS)
{
    UklB b;
    ukl_b_file(&b, blk, blk, at);
    UklBWords m = UKL_B_M(&b);
    if (m[UKL_LEX_REFUSED] != 0u || m[UKL_LEX_SHORT] != 0u || b.long_short != 0u || m[UKL_LEX_B_BAD] != UKL_B_NONE || ukl_p1_err(&b)[0] != UKL_P1_NONE)
        return;
    UKL_GLOBAL const uint8_t* t = wt + row[0];
    UKL_GLOBAL uint32_t* kept = ukl_p2_kept(aux, row);
    bool fix = ph == UKL_P2W_PH_FIX;
    uint32_t j = c * UKL_SIMD_WIDTH + lane;
    bool on = j < b.chunks * UKL_SIMD_WIDTH;
    uint32_t first = on ? ukl_p2_first_node(&b, j) : UKL_P1_NONE;
    // The group's first node: its image's.
    uint32_t i0 = ukl_sg_min(first __UKL_ARGS);
    if (i0 == UKL_P1_NONE)
        return;
    // The re-walk: the runs marked over alone.
    bool walk = first != UKL_P1_NONE && (!fix || (UKL_P2D(ukl_p2_deferred(&b, j), 0) & UKL_P2D_OVER) != 0u);
    if (!fix) {
        for (uint32_t k = lane; k < UKL_P2_IMG_WORDS; k += UKL_SIMD_WIDTH)
            sh[k] = 0u;
        ukl_sg_barrier();
    }
    // The run's start: its depth (B's, less an empty pair's it starts inside), its low point and opens' kinds' place
    // (B's), the record before it. Every run's, walked or not: a lane's levels are found from the lanes' before it.
    int32_t depth = 0, lowme = 0x7fffffff;
    uint32_t kb = 0u, ao = 0u, bp = 0u;
    bool pe = false, live = first != UKL_P1_NONE;
    if (live) {
        UklBWords w = ukl_b_span(&b, j);
        uint32_t a = ukl_b_first(&b, j);
        depth = (int32_t)w[0];
        lowme = depth - (int32_t)w[2];
        kb = w[1] + w[2];
        ao = w[2];
        if (a > 0u) {
            bp = ukl_b_locate(&b, a - 1u);
            uint32_t c1 = UKL_B_BRACKET(b.src[w[5]]), c0 = UKL_B_BRACKET(b.src[bp]);
            pe = c1 != 0u && c0 == c1 + 1u && ((c1 - 1u) & 1u) == 0u;
            if (pe)
                depth--;
        }
    }
    UKL_LOCAL uint8_t* lv = (UKL_LOCAL uint8_t*)(sh + UKL_P2_IMG_WORDS) + UKL_P1_LV * lane;
    ukl_p1_levels(&b, j, lane, live, depth, lowme, kb, ao, lv __UKL_ARGS);
    UKL_LOCAL uint8_t* img = (UKL_LOCAL uint8_t*)sh;
    uint32_t n1 = walk ? ukl_p2_lane(&b, blk + at[4], j, t, kept, redo, img, i0, lv, fix ? 1u : 0u, depth, pe, bp) : 0u;
    if (fix)
        return;
    n1 = ukl_sg_max(n1 __UKL_ARGS);
    ukl_sg_barrier();
    uint32_t f0[UKL_WMID_FRAME];
    UklWMid w = ukl_wmid_resume(t, 0u, 0u, 0u, f0, 0u, kept);
    w.img = img;
    w.i0 = i0;
    w.cap = UKL_P2_IMG_ROWS;
    ukl_wmid_img_flush(&w, n1, lane);
}

// Part 2b's kernel's SIMD group `c` of `n`: in the walk, group `c`; in the re-walk, the groups `redo` lists from its
// `c`th, every `n`th (a launch as wide as the device holds, not the walk's: no run is over in ordinary text).
UKL_INLINE void ukl_p2_groups(UKL_GLOBAL uint32_t* blk, UKL_GLOBAL const uint32_t* at, UKL_GLOBAL uint8_t* wt, UKL_GLOBAL uint32_t* aux,
                              UKL_GLOBAL const uint32_t* row, UKL_GLOBAL const uint32_t* redo, uint32_t ph, uint32_t c, uint32_t n, uint32_t lane,
                              UKL_LOCAL uint32_t* sh __UKL_PARAMS)
{
    if (ph != UKL_P2W_PH_FIX) {
        ukl_p2_group(blk, at, wt, aux, row, redo, ph, c, lane, sh __UKL_ARGS);
        return;
    }
    for (uint32_t g = c; g < redo[UKL_P2_REDO]; g += n) {
        ukl_p2_group(blk, at, wt, aux, row, redo, ph, redo[UKL_P2_REDO_LIST + g], lane, sh __UKL_ARGS);
        ukl_sg_barrier();
    }
}
