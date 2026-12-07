// ukl/part2_struct.h: tier 2's Part 2b in structural form (decision 0726 §48): no walk. A record's place is its
// level's kind's and the one or two records before it among its siblings' (the sibling tables, `UKL_S2_*`); its step
// the table's (`UKL_P1_TABLE`); its nodes' parents, ranks, last siblings and sizes by a sort of its events by their
// frame's depth. It writes the cells Part 2b's walk writes, through the walk's writer (`UklP2W`, every row stored where
// it lies), and keeps the rare tokens' entries the rare walk reads.
// Written by hand: generic over the grammar's step table (`UKL_P1_*`, `UKL_P2_*`) and its sibling tables (`UKL_S2_*`,
// the printer's).
//
// Its phases (`UKL_S2_PH_*`), a thread an item, the host's scans and sorts between them (the arrays `a[k]`, bound by
// phase: `UKL_S2_*` names the slot each phase reads):
//   REC     a lane block each: its records' starts (`rpos`) and tokens' words (`rtok`); the file's end a record past them.
//   LEVEL   a record each: its level's change (`lv`, scanned into its level) and its number (`sval`), sorted by level.
//   HEADS   a sorted record each: whether it starts its level's run of siblings (`flag`, scanned).
//   SEGS    a head each: its run's kind (the opener before it) and first place in the sorted order.
//   PLACE   a sorted record each: its place (`rx`).
//   OPS     a record each: its nodes, its events (ops), its frames' change, whether it sets the last end (all scanned).
//   EV      a record that sets the last end: that end, at its rank.
//   EMIT    a record each: its events (their depth, number, record, op, node) and its nodes' starts.
//   EHEADS  a sorted event each: whether it is the first child of a node (`flag`, scanned), whether a node (scanned).
//   EGRP    a first child each: its parent, its place in the sorted order.
//   CELLS   an event each: its node's cells.
//   LMAX    a record each (after the levels' scan): the deepest level.
#pragma once
#include <ukl/part2_walk.h>

#define UKL_S2_PH_REC 0u
#define UKL_S2_PH_LEVEL 1u
#define UKL_S2_PH_HEADS 2u
#define UKL_S2_PH_SEGS 3u
#define UKL_S2_PH_PLACE 4u
#define UKL_S2_PH_OPS 5u
#define UKL_S2_PH_EV 6u
#define UKL_S2_PH_EMIT 7u
#define UKL_S2_PH_EHEADS 8u
#define UKL_S2_PH_EGRP 9u
#define UKL_S2_PH_CELLS 10u
#define UKL_S2_PH_LMAX 11u
// Places with no sort of the records (§48, spike B): the brackets alone, by level.
#define UKL_S2_PH_BCOMP 12u
#define UKL_S2_PH_BHEAD 13u
#define UKL_S2_PH_BSEG 14u
#define UKL_S2_PH_BAFTER 15u
#define UKL_S2_PH_PLACE2 16u

// The arrays' slots. Records: their starts, tokens' words, levels (scanned), the sort's keys and numbers, the heads'
// flags (scanned), each run's kind and first place, places; nodes, events, frames, last-end setters (each scanned),
// the last ends.
#define UKL_S2_RPOS 0u
#define UKL_S2_RTOK 1u
#define UKL_S2_LV 2u
#define UKL_S2_SKEY 3u
#define UKL_S2_SVAL 4u
#define UKL_S2_FLAG 5u
#define UKL_S2_SEGK 6u
#define UKL_S2_SEGH 7u
#define UKL_S2_RX 8u
#define UKL_S2_NN 9u
#define UKL_S2_NE 10u
#define UKL_S2_FD 11u
#define UKL_S2_EA 12u
#define UKL_S2_EVV 13u
#define UKL_S2_HD 15u
// Events (EMIT on): their depths (the sort's keys) and numbers, records (a close's: its end), ops and kinds, nodes (a
// close's: the nodes made before it); the nodes' starts; after the sort, the first children's flags (scanned), whether
// a node (scanned), each first child's parent and place.
#define UKL_S2_EKEY 2u
#define UKL_S2_EVAL 3u
#define UKL_S2_EREC 4u
#define UKL_S2_EINFO 5u
#define UKL_S2_ENODE 6u
#define UKL_S2_NSTART 7u
#define UKL_S2_GFLAG 9u
#define UKL_S2_NR 10u
#define UKL_S2_GPAR 11u
#define UKL_S2_GHEAD 12u
// The sort's inverse: each event's place in the sorted order (EHEADS on).
#define UKL_S2_INV 14u
// The header's words: the records the places refused (a count), the rare tokens' entries past the room.
#define UKL_S2_HD_BAD 0u
// The deepest level and frame (the sorts' keys' bits).
#define UKL_S2_HD_LV 1u
#define UKL_S2_HD_FD 2u

// An event's kind (`EINFO`'s bits 2 and up; its op's index in its record's step the low 2).
#define UKL_S2_EV_OPEN 0u
#define UKL_S2_EV_LEAF 1u
#define UKL_S2_EV_LEAFIN 2u
#define UKL_S2_EV_RARE 3u
#define UKL_S2_EV_CLOSE 4u

typedef struct UklS2 {
    UklB b;
    UKL_GLOBAL const uint32_t* tokens;
    uint32_t room, count;
} UklS2;

// A record: its start, byte, the next record's byte, its token (whether one; its kind, nodes, last node's start, end).
typedef struct UklS2R {
    uint32_t pos, byte, nbyte, tk, kind, tn, tl, te;
} UklS2R;

UKL_INLINE UklS2R ukl_s2_rec(UKL_PRIVATE const UklS2* s, UKL_GLOBAL const uint32_t* rpos, UKL_GLOBAL const uint32_t* rtok, uint32_t i)
{
    UklS2R r;
    r.pos = rpos[i];
    r.byte = s->b.src[r.pos];
    r.nbyte = i < s->count ? s->b.src[rpos[i + 1u]] : r.byte;
    r.tk = r.kind = r.tn = r.tl = r.te = 0u;
    if (i < s->count)
        r.tk = ukl_p2_token(s->tokens, s->room, rtok[i], r.pos, &r.kind, &r.tn, &r.tl, &r.te);
    return r;
}

UKL_INLINE bool ukl_s2_opener(uint32_t code) { return code != 0u && ((code - 1u) & 1u) != 0u; }
UKL_INLINE bool ukl_s2_closer(uint32_t code) { return code != 0u && ((code - 1u) & 1u) == 0u; }
// Record `i` a closer that ends its level (not the second of an empty pair, which is its opener's sibling).
UKL_INLINE bool ukl_s2_ends(UKL_PRIVATE const UklS2* s, UKL_GLOBAL const uint32_t* rpos, uint32_t i)
{
    if (i >= s->count)
        return false;
    uint32_t code = UKL_B_BRACKET(s->b.src[rpos[i]]);
    if (!ukl_s2_closer(code))
        return false;
    return i == 0u || UKL_B_BRACKET(s->b.src[rpos[i - 1u]]) != code + 1u;
}
// A record's label: its byte's class, the next record's, whether it bears a token.
UKL_INLINE uint32_t ukl_s2_label(UKL_PRIVATE const UklS2R* r)
{
    return (UKL_P1_CLASS(r->byte) * UKL_P1_CLASSES + UKL_P1_CLASS(r->nbyte)) * 2u + (r->tk != 0u ? 1u : 0u);
}
// Record `i`'s step (Part 2b's `UklP2Rec`) from place `p`: the file's end's past the last record.
UKL_INLINE UklP2Step ukl_s2_step(UKL_PRIVATE const UklS2* s, UKL_PRIVATE const UklS2R* r, uint32_t i, uint32_t p)
{
    UklP2Rec rr;
    rr.pos = r->pos;
    rr.te = r->te;
    rr.tl = r->tl;
    rr.kt = r->tk != 0u ? r->kind | (r->tn << 8) : 0u;
    if (p >= UKL_P1_PLACES)
        rr.x = UKL_P2_X_NONE;
    else if (i == s->count)
        rr.x = UKL_P2_X_END | p;
    else
        rr.x = p * UKL_P1_CLASSES * UKL_P1_CLASSES + UKL_P1_CLASS(r->byte) * UKL_P1_CLASSES + UKL_P1_CLASS(r->nbyte);
    return ukl_p2_step(&rr);
}

// The walk's writer, every row stored where it lies (no image).
UKL_INLINE UklP2W ukl_s2_writer(UKL_GLOBAL const uint8_t* t, UKL_GLOBAL uint32_t* kept)
{
    UklP2W w;
    w.t = t;
    w.rooms = ukl_w_rooms(t, 0u);
    w.table = ukl_w_part(t, 0u, CLIF_W_PART_TABLE);
    w.cut = ukl_w_get32(t, 0u, CLIF_W_AT_CUT);
    w.per = ukl_w_get32(t, 0u, CLIF_W_AT_PER);
    w.cw = ukl_w_get32(t, 0u, CLIF_W_AT_CW);
    w.kept = kept;
    w.img = (UKL_LOCAL uint8_t*)0;
    w.i0 = 0u - (UKL_P2_IMG_ROWS + 1u);
    return w;
}
// A row's room (its block's), and a cell of it (column `r`, `w` bytes: `ukl_p2w_far`'s place, stored whole where
// aligned).
UKL_INLINE uint64_t ukl_s2_room(UKL_PRIVATE const UklP2W* d, uint32_t x) { return d->rooms + ukl_w_ld32(d->t, d->table + (uint64_t)(x / CLIF_W_Z) * CLIF_W_TABLE); }
UKL_INLINE void ukl_s2_cell(UKL_GLOBAL const uint8_t* t, uint64_t room, uint32_t j, uint32_t r, uint32_t w, uint64_t v)
{
    uint64_t a = r == 0u ? room + j : r == 4u ? room + UKL_WMID_AT(4u) + (uint64_t)(j / CLIF_W_K) * w : room + UKL_WMID_AT(r) + (uint64_t)j * w;
    ukl_wmid_store((UKL_GLOBAL uint8_t*)t, a, w, v);
}
// Row `x`'s value `v` in array `a`, `room` its room (`ukl_p2w_put`'s).
UKL_INLINE void ukl_s2_put(UKL_PRIVATE UklP2W* d, uint64_t room, uint32_t a, uint32_t x, uint32_t v)
{
    uint32_t w = UKL_WMID_WA(a), esc = w >= 4u ? 0xffffffffu : (1u << (8u * w)) - 1u;
    if (w <= 4u && v >= esc) {
        ukl_wmid_entry_at(d->kept, x / CLIF_W_Z, a + 1u, x % CLIF_W_Z, v);
        v = esc;
    }
    ukl_s2_cell(d->t, room, x % CLIF_W_Z, a + 1u, w, v);
}
// Row `x`'s code `number` (a side entry past the cut), gap from the row before's start, checkpoint.
UKL_INLINE void ukl_s2_row(UKL_PRIVATE UklP2W* d, uint64_t room, uint32_t x, uint32_t number, uint32_t start, uint32_t prev)
{
    uint32_t c = number;
    if (number >= d->cut) {
        uint32_t past = number - d->cut;
        c = d->cut + past / d->per;
        ukl_wmid_entry_at(d->kept, x / CLIF_W_Z, 0u, x % CLIF_W_Z, past % d->per);
    }
    ukl_s2_cell(d->t, room, x % CLIF_W_Z, 0u, 1u, c);
    ukl_s2_put(d, room, 1u, x, x == 0u ? 0u : start - prev);
    if (x % CLIF_W_K == 0u)
        ukl_s2_cell(d->t, room, x % CLIF_W_Z, 4u, d->cw, start);
}

UKL_INLINE void ukl_s2_thread(UKL_GLOBAL uint32_t* blk, UKL_GLOBAL const uint32_t* at, UKL_GLOBAL uint8_t* wt, UKL_GLOBAL uint32_t* aux,
                              UKL_GLOBAL const uint32_t* row, uint32_t ph, uint32_t n, uint32_t j, UKL_GLOBAL uint32_t* a0, UKL_GLOBAL uint32_t* a1,
                              UKL_GLOBAL uint32_t* a2, UKL_GLOBAL uint32_t* a3, UKL_GLOBAL uint32_t* a4, UKL_GLOBAL uint32_t* a5, UKL_GLOBAL uint32_t* a6,
                              UKL_GLOBAL uint32_t* a7, UKL_GLOBAL uint32_t* a8, UKL_GLOBAL uint32_t* a9, UKL_GLOBAL uint32_t* a10, UKL_GLOBAL uint32_t* a11,
                              UKL_GLOBAL uint32_t* a12, UKL_GLOBAL uint32_t* a13, UKL_GLOBAL uint32_t* a14, UKL_GLOBAL uint32_t* a15)
{
    if (j >= n)
        return;
    UklS2 s;
    ukl_b_file(&s.b, blk, blk, at);
    UklBWords m = UKL_B_M(&s.b);
    if (m[UKL_LEX_REFUSED] != 0u || m[UKL_LEX_SHORT] != 0u || s.b.long_short != 0u || m[UKL_LEX_B_BAD] != UKL_B_NONE)
        return;
    s.tokens = blk + at[4];
    s.room = m[UKL_LEX_ROOM];
    s.count = s.b.count;
    UKL_GLOBAL uint32_t* rpos = a0;
    UKL_GLOBAL uint32_t* rtok = a1;
    if (ph == UKL_S2_PH_REC) {
        uint32_t q = j;
        if (q >= s.b.nw)
            return;
        if (q == 0u) {
            rpos[s.count] = s.b.n;
            rtok[s.count] = UKL_TOKEN_NONE;
        }
        UklP2Cur c;
        c.nt = (m[7] >> 16) & 255u;
        c.bears = m[7] >> 24;
        c.tchunk = UKL_P1_NONE;
        c.q = q;
        c.m = s.b.mk[s.b.slots * q];
        if (c.m == 0u)
            return;
        ukl_p2c_tokens(&c, &s.b);
        uint32_t i = ukl_b_rank(&s.b, q);
        while (c.m != 0u) {
            uint32_t k = UKL_P1_NONE;
            rpos[i] = ukl_p2c_next(&c, &s.b, &k);
            rtok[i] = k == UKL_P1_NONE ? UKL_TOKEN_NONE : s.tokens[k];
            i++;
        }
        return;
    }
    if (ph == UKL_S2_PH_LEVEL) {
        uint32_t i = j, d = 0u;
        if (i < s.count) {
            uint32_t code = UKL_B_BRACKET(s.b.src[rpos[i]]);
            uint32_t ncode = UKL_B_BRACKET(s.b.src[rpos[i + 1u]]);
            if (ukl_s2_opener(code) && ncode + 1u != code)
                d = 1u;
            else if (ukl_s2_ends(&s, rpos, i))
                d = 0xffffffffu;
        }
        a2[i] = d;
        a4[i] = i;
        a5[i] = d != 0u ? 1u : 0u;
        return;
    }
    // The brackets (a record that opens or ends a level): `a3` the records' levels, `a5` the brackets before each record
    // (scanned), `a6` each bracket's record, `a7` its level (an opener's, a closer's after it: a pair one level's), `a9`
    // its number (the two sorted by level), `a10` the first of a run of siblings (scanned), `a11` each run's kind, `a12`
    // each bracket's kind after it (an opener's own, a closer's its level's).
    if (ph == UKL_S2_PH_BCOMP) {
        uint32_t i = j;
        if (a5[i + 1u] == a5[i])
            return;
        uint32_t g = a5[i], code = UKL_B_BRACKET(s.b.src[rpos[i]]);
        a6[g] = i;
        a7[g] = ukl_s2_opener(code) ? a3[i] : a3[i] - 1u;
        a9[g] = g;
        return;
    }
    if (ph == UKL_S2_PH_BHEAD) {
        // A bracket starts a run of siblings where the bracket before it opens (a closer follows its opener).
        uint32_t sx = j, g = a9[sx];
        bool head = g == 0u || ukl_s2_opener(UKL_B_BRACKET(s.b.src[rpos[a6[g - 1u]]]));
        a10[sx] = head && ukl_s2_opener(UKL_B_BRACKET(s.b.src[rpos[a6[g]]])) ? 1u : 0u;
        return;
    }
    if (ph == UKL_S2_PH_BSEG) {
        uint32_t sx = j, h = a10[sx];
        if (a10[sx + 1u] == h)
            return;
        uint32_t g = a9[sx];
        a11[h] = g == 0u ? UKL_P1_ROOT : (UKL_B_BRACKET(s.b.src[rpos[a6[g - 1u]]]) - 1u) >> 1;
        return;
    }
    if (ph == UKL_S2_PH_BAFTER) {
        uint32_t sx = j, g = a9[sx], code = UKL_B_BRACKET(s.b.src[rpos[a6[g]]]);
        a12[g] = ukl_s2_opener(code) ? (code - 1u) >> 1 : a10[sx + 1u] == 0u ? UKL_P1_ROOT : a11[a10[sx + 1u] - 1u];
        return;
    }
    if (ph == UKL_S2_PH_PLACE2) {
        // A record's place by the two records before it (a level opened between them its opener's step: its kind's
        // return place), its level's kind the bracket before it's kind after it.
        uint32_t i = j, p;
        uint32_t k = a5[i] == 0u ? UKL_P1_ROOT : a12[a5[i] - 1u];
        if (i == 0u) {
            p = UKL_S2_START(UKL_P1_ROOT);
        } else {
            UklS2R r1 = ukl_s2_rec(&s, rpos, rtok, i - 1u);
            uint32_t c1 = UKL_B_BRACKET(r1.byte), c0 = UKL_B_BRACKET(r1.nbyte);
            bool open1 = ukl_s2_opener(c1) && c0 + 1u != c1, end1 = ukl_s2_ends(&s, rpos, i - 1u);
            if (open1) {
                p = UKL_S2_START((c1 - 1u) >> 1);
            } else if (end1) {
                p = UKL_P1_CONT(k);
            } else {
                uint32_t id1 = UKL_S2_ID(ukl_s2_label(&r1)), id2 = UKL_S2_START_ID;
                p = UKL_P1_PLACES;
                if (i >= 2u) {
                    UklS2R r2 = ukl_s2_rec(&s, rpos, rtok, i - 2u);
                    uint32_t c2 = UKL_B_BRACKET(r2.byte);
                    if (ukl_s2_ends(&s, rpos, i - 2u)) {
                        uint32_t e = UKL_P1_TABLE(UKL_P1_CONT(k) * UKL_P1_CLASSES * UKL_P1_CLASSES + UKL_P1_CLASS(r1.byte) * UKL_P1_CLASSES + UKL_P1_CLASS(r1.nbyte));
                        p = (e & 63u) < UKL_P1_PLACES ? e & 63u : UKL_P1_PLACES;
                        id2 = UKL_S2_IDS + 1u;
                    } else if (!(ukl_s2_opener(c2) && c1 + 1u != c2)) {
                        id2 = UKL_S2_ID(ukl_s2_label(&r2));
                    }
                }
                if (id2 <= UKL_S2_START_ID)
                    p = UKL_S2_LB(k, id2, id1);
            }
        }
        a8[i] = p;
        return;
    }
    UKL_GLOBAL const uint32_t* skey = a3;
    UKL_GLOBAL const uint32_t* sval = a4;
    if (ph == UKL_S2_PH_HEADS) {
        uint32_t sx = j;
        bool head = sx == 0u || skey[sx - 1u] != skey[sx] || ukl_s2_ends(&s, rpos, sval[sx - 1u]);
        a5[sx] = head ? 1u : 0u;
        return;
    }
    if (ph == UKL_S2_PH_SEGS) {
        uint32_t sx = j, g = a5[sx];
        if (a5[sx + 1u] == g)
            return;
        uint32_t i = sval[sx];
        a6[g] = skey[sx] == 0u ? UKL_P1_ROOT : (UKL_B_BRACKET(s.b.src[rpos[i - 1u]]) - 1u) >> 1;
        a7[g] = sx;
        return;
    }
    if (ph == UKL_S2_PH_PLACE) {
        uint32_t sx = j, g = a5[sx + 1u] - 1u, k = a6[g], idx = sx - a7[g], p;
        if (idx == 0u) {
            p = UKL_S2_START(k);
        } else {
            UklS2R r1 = ukl_s2_rec(&s, rpos, rtok, sval[sx - 1u]);
            uint32_t id2 = UKL_S2_START_ID;
            if (idx > 1u) {
                UklS2R r2 = ukl_s2_rec(&s, rpos, rtok, sval[sx - 2u]);
                id2 = UKL_S2_ID(ukl_s2_label(&r2));
            }
            p = UKL_S2_LB(k, id2, UKL_S2_ID(ukl_s2_label(&r1)));
        }
        a8[sval[sx]] = p;
        return;
    }
    UKL_GLOBAL uint32_t* rx = a8;
    if (ph == UKL_S2_PH_OPS) {
        uint32_t i = j;
        UklS2R r = ukl_s2_rec(&s, rpos, rtok, i);
        UklP2Step st = ukl_s2_step(&s, &r, i, rx[i]);
        uint32_t nodes = 0u, events = 0u, fd = 0u;
        bool bad = st.word == UKL_P1_PLACES;
        for (uint32_t o = 0u; o < 4u && !bad; o++) {
            uint32_t op = ukl_p2_op(&st, o);
            if (op == 0u)
                break;
            events++;
            if (op == UKL_P1_T_OP_CLOSE) {
                fd -= 1u;
            } else if (op == UKL_P1_T_OP_TOKEN) {
                if (r.tk == 0u) {
                    bad = true;
                    break;
                }
                UklP2Rec rr;
                rr.kt = r.kind | (r.tn << 8);
                nodes += ukl_p2_shape(&rr) == 3u ? r.tn : ukl_p2_shape(&rr);
            } else {
                nodes += 1u;
                if (op == UKL_P1_T_OP_OPEN)
                    fd += 1u;
            }
        }
        if (bad) {
            ukl_atomic_add(a15 + UKL_S2_HD_BAD, 1u);
            nodes = events = fd = 0u;
        }
        a9[i] = nodes;
        a10[i] = events;
        a11[i] = fd;
        a12[i] = st.eff != UKL_P2_E_KEEP && !bad ? 1u : 0u;
        return;
    }
    if (ph == UKL_S2_PH_EV) {
        uint32_t i = j;
        if (a12[i + 1u] == a12[i])
            return;
        UklS2R r = ukl_s2_rec(&s, rpos, rtok, i);
        UklP2Step st = ukl_s2_step(&s, &r, i, rx[i]);
        a13[a12[i]] = st.eff == UKL_P2_E_TOKEN ? r.te : r.pos + 1u;
        return;
    }
    if (ph == UKL_S2_PH_EMIT) {
        // Records' arrays at their slots (rpos, rtok, rx, the scans of nodes, events, frames, last ends, the ends),
        // the events' at theirs (`UKL_S2_E*`); the events' deepest frame into the header.
        uint32_t i = j;
        UklS2R r = ukl_s2_rec(&s, rpos, rtok, i);
        UklP2Step st = ukl_s2_step(&s, &r, i, rx[i]);
        uint32_t x = a9[i], e = a10[i], d = a11[i], ein = a12[i] == 0u ? 0u : a13[a12[i] - 1u], dm = d;
        uint32_t bp = i > 0u ? rpos[i - 1u] : 0u;
        for (uint32_t o = 0u; o < 4u; o++) {
            uint32_t op = ukl_p2_op(&st, o);
            if (op == 0u || e == a10[i + 1u])
                break;
            uint32_t arg = ukl_p2_arg(&st, o), sp = op == UKL_P1_T_OP_CHILD_PREV ? bp : r.pos, kind;
            if (op == UKL_P1_T_OP_CLOSE) {
                d -= 1u;
                uint32_t end = arg == UKL_P2_END_E ? ein : arg == UKL_P2_END_TOKEN ? r.te : arg == UKL_P2_END_RECORD ? r.pos + 1u : s.b.n;
                a2[e] = d;
                a3[e] = e;
                a4[e] = end;
                a5[e] = o | (UKL_S2_EV_CLOSE << 2);
                a6[e] = x;
                e++;
                continue;
            }
            a2[e] = d;
            a3[e] = e;
            a4[e] = i;
            a6[e] = x;
            dm = d > dm ? d : dm;
            a7[x] = sp;
            if (op == UKL_P1_T_OP_OPEN) {
                kind = UKL_S2_EV_OPEN;
                x += 1u;
                d += 1u;
            } else if (op != UKL_P1_T_OP_TOKEN) {
                kind = UKL_S2_EV_LEAF;
                x += 1u;
            } else {
                UklP2Rec rr;
                rr.kt = r.kind | (r.tn << 8);
                uint32_t sh = ukl_p2_shape(&rr);
                if (sh == 1u) {
                    kind = UKL_S2_EV_LEAF;
                    x += 1u;
                } else if (sh == 2u) {
                    kind = UKL_S2_EV_LEAFIN;
                    a7[x + 1u] = sp + 1u;
                    x += 2u;
                } else {
                    kind = UKL_S2_EV_RARE;
                    a7[x + r.tn - 1u] = r.tl;
                    x += r.tn;
                }
            }
            a5[e] = o | (kind << 2);
            e++;
        }
        if (dm > a15[UKL_S2_HD_FD])
            ukl_atomic_max(a15 + UKL_S2_HD_FD, dm);
        return;
    }
    if (ph == UKL_S2_PH_LMAX) {
        if (a3[j] > a15[UKL_S2_HD_LV])
            ukl_atomic_max(a15 + UKL_S2_HD_LV, a3[j]);
        return;
    }
    // The events, sorted by depth: `a2` their depths, `a3` their numbers.
    UKL_GLOBAL const uint32_t* ekey = a2;
    UKL_GLOBAL const uint32_t* ev = a3;
    UKL_GLOBAL const uint32_t* erec = a4;
    UKL_GLOBAL const uint32_t* einfo = a5;
    UKL_GLOBAL const uint32_t* enode = a6;
    if (ph == UKL_S2_PH_EHEADS) {
        uint32_t sx = j, e = ev[sx], k = einfo[e] >> 2;
        bool node = k != UKL_S2_EV_CLOSE;
        a9[sx] = node && (e == 0u || (einfo[e - 1u] >> 2) == UKL_S2_EV_OPEN) ? 1u : 0u;
        a10[sx] = node ? 1u : 0u;
        a14[e] = sx;
        return;
    }
    if (ph == UKL_S2_PH_EGRP) {
        uint32_t sx = j, g = a9[sx];
        if (a9[sx + 1u] == g)
            return;
        uint32_t e = ev[sx];
        a11[g] = e == 0u ? CLIF_W_NONE : enode[e - 1u];
        a12[g] = sx;
        return;
    }
    if (ph == UKL_S2_PH_CELLS) {
        // An event a thread in their order (the nodes' rows in order, stored together: in the sorted order, a depth's
        // rows apart, 2.7 times the time on the M5), its place in the sorted order by the sort's inverse (`a14`; each
        // node's facts stored in the events' order instead, 4 words, 24.0 ms against the inverse's 5.3 on the M5).
        uint32_t e = j, info = einfo[e], kind = info >> 2;
        if (kind == UKL_S2_EV_CLOSE)
            return;
        UKL_GLOBAL const uint32_t* nstart = a7;
        uint32_t sx = a14[e], i = erec[e], o = info & 3u, x = enode[e], g = a9[sx + 1u] - 1u;
        uint32_t p = ekey[sx] == 0u ? CLIF_W_NONE : a11[g], rank = a10[sx] - a10[a12[g]], last = CLIF_W_NONE;
        if (rank != 0u)
            last = (einfo[ev[sx - 1u]] >> 2) == UKL_S2_EV_CLOSE ? enode[ev[sx - 2u]] : enode[ev[sx - 1u]];
        UklS2R r = ukl_s2_rec(&s, rpos, rtok, i);
        UklP2Step st = ukl_s2_step(&s, &r, i, rx[i]);
        uint32_t op = ukl_p2_op(&st, o), arg = ukl_p2_arg(&st, o), code = ukl_p2_code(&st, op, arg);
        uint32_t sp = op == UKL_P1_T_OP_CHILD_PREV ? rpos[i - 1u] : r.pos;
        UKL_GLOBAL const uint8_t* t = wt + row[0];
        UKL_GLOBAL uint32_t* kept = ukl_p2_kept(aux, row);
        UklP2W d = ukl_s2_writer(t, kept);
        uint32_t prev = x == 0u ? 0u : nstart[x - 1u];
        if (kind == UKL_S2_EV_RARE) {
            uint32_t kk = ukl_atomic_add(kept + UKL_WMID_K_COUNT, 2u);
            if (kk + 1u < kept[UKL_WMID_K_ROOM]) {
                UKL_GLOBAL uint32_t* en = kept + ukl_wmid_pool(kept) + (uint64_t)kk * UKL_WMID_K_ENTRY;
                en[0] = i;
                en[1] = UKL_P2_RARE | (code << 3);
                en[2] = x;
                en[3] = p == CLIF_W_NONE ? UKL_P1_NONE : p;
                en[4] = rank;
                en[5] = UKL_P2_RARE2;
                en[6] = last == CLIF_W_NONE ? UKL_P1_NONE : last;
                en[7] = x == 0u ? sp : prev;
            }
            return;
        }
        uint64_t room = ukl_s2_room(&d, x);
        if (p != CLIF_W_NONE && x - 1u != p)
            ukl_s2_put(&d, x % CLIF_W_Z == 0u ? ukl_s2_room(&d, x - 1u) : room, 0u, x - 1u, rank % CLIF_W_K == 0u ? ((x - p) << 2) | 3u : ((x - last) << 2) | 1u);
        ukl_s2_row(&d, room, x, code, sp, prev);
        if (kind == UKL_S2_EV_LEAF) {
            ukl_s2_put(&d, room, 2u, x, (op == UKL_P1_T_OP_TOKEN ? r.te : r.pos + 1u) - sp);
        } else if (kind == UKL_S2_EV_LEAFIN) {
            uint32_t ci = x + 1u, cs = sp + 1u, ce = r.te - 1u;
            uint64_t croom = ci % CLIF_W_Z == 0u ? ukl_s2_room(&d, ci) : room;
            ukl_s2_put(&d, room, 2u, x, r.te - sp);
            ukl_s2_put(&d, room, 0u, x, 2u << 1);
            ukl_s2_cell(t, croom, ci % CLIF_W_Z, 0u, 1u, UKL_P2_CHILD);
            ukl_s2_put(&d, croom, 1u, ci, cs - sp);
            if (ci % CLIF_W_K == 0u)
                ukl_s2_cell(t, croom, ci % CLIF_W_Z, 4u, d.cw, cs);
            ukl_s2_put(&d, croom, 2u, ci, ce - cs);
        } else {
            uint32_t ce = ev[sx + 1u], size = enode[ce] - x;
            ukl_s2_put(&d, room, 2u, x, erec[ce] - sp);
            if (size > 1u)
                ukl_s2_put(&d, room, 0u, x, size << 1);
        }
    }
}
