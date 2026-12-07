// ukl/part2_chunk.h: tier 2's Part 2b by chunks (decision 0726 §49): a SIMD group a chunk of Part 1's (its 32 runs),
// a run a round, a lane a record, then a lane an event; no walk. Each record's place by the two before it and its
// level's kind (`<ukl/part2_struct.h>`'s), its level from the run's start (B's) and the lanes' brackets before it, its
// kind the latest opener of that level among the lanes before it, else the run's levels below its start
// (`ukl_p1_levels`'s); its step's events into the group's ring; each event's parent, rank and last sibling from the
// events before it among the lanes and the frames' state (`S`, in threadgroup memory, a word each a frame level),
// set after each round of events in their order. Pass A keeps the frames each run leaves open (Part 2a's, as the
// walk does) and writes no cell; after it, the frames open at each chunk's start are found (`ukl_p2_starts`); pass B
// starts its frames' state from them and writes every cell.
// Written by hand: generic over the grammar's step table and sibling tables.
#pragma once

// The frames' state's levels a chunk holds, from the one below its low point; the ring's events (4 a record).
#define UKL_C2_W 128u
// A measurement's cut (`RERAIL_C2_PROBE`): 1 no events' rounds, 2 no step past the places, 3 the records' loads alone.
#ifndef UKL_C2_PROBE
#define UKL_C2_PROBE 0
#endif
#define UKL_C2_RING (4u * UKL_SIMD_WIDTH)
#define UKL_C2_SX 0u
#define UKL_C2_SK (UKL_C2_SX + UKL_C2_W)
#define UKL_C2_SL (UKL_C2_SK + UKL_C2_W)
#define UKL_C2_SS (UKL_C2_SL + UKL_C2_W)
#define UKL_C2_RI (UKL_C2_SS + UKL_C2_W)
#define UKL_C2_RINFO (UKL_C2_RI + UKL_C2_RING)
#define UKL_C2_RX (UKL_C2_RINFO + UKL_C2_RING)
#define UKL_C2_RKEY (UKL_C2_RX + UKL_C2_RING)
#define UKL_C2_RSP (UKL_C2_RKEY + UKL_C2_RING)
#define UKL_C2_RPREV (UKL_C2_RSP + UKL_C2_RING)
#define UKL_C2_RAUX (UKL_C2_RPREV + UKL_C2_RING)
#define UKL_C2_RCODE (UKL_C2_RAUX + UKL_C2_RING)
#define UKL_C2_LV (UKL_C2_RCODE + UKL_C2_RING)
#define UKL_C2_SHARED (UKL_C2_LV + (UKL_SIMD_WIDTH * UKL_P1_LV + 3u) / 4u)

// The latest lane before each that `has` (its number plus one; 0 none).
UKL_INLINE uint32_t ukl_c2_last_before(bool has, uint32_t lane __UKL_PARAMS)
{
    uint32_t v = has ? lane + 1u : 0u;
    for (uint32_t d = 1u; d < UKL_SIMD_WIDTH; d <<= 1) {
        uint32_t u = ukl_sg_shuffle_up(v, d __UKL_ARGS);
        if (lane >= d && u > v)
            v = u;
    }
    uint32_t e = ukl_sg_shuffle_up(v, 1u __UKL_ARGS);
    return lane == 0u ? 0u : e;
}

// A record's brackets and label: its bracket's code, whether it opens a level (not an empty pair's) or ends one.
typedef struct UklC2B {
    uint32_t code, label, cb, cn;
    bool opne, ends;
} UklC2B;
UKL_INLINE UklC2B ukl_c2_brackets(UKL_PRIVATE const UklS2* s, UKL_GLOBAL const uint32_t* rpos, UKL_PRIVATE const UklS2R* r, uint32_t i)
{
    UklC2B k;
    k.code = i < s->count ? UKL_B_BRACKET(r->byte) : 0u;
    uint32_t nc = i < s->count ? UKL_B_BRACKET(r->nbyte) : 0u;
    k.opne = ukl_s2_opener(k.code) && nc + 1u != k.code;
    k.ends = ukl_s2_ends(s, rpos, i);
    k.label = ukl_s2_label(r);
    k.cb = UKL_P1_CLASS(r->byte);
    k.cn = UKL_P1_CLASS(r->nbyte);
    return k;
}

UKL_INLINE void ukl_c2_group(UKL_GLOBAL uint32_t* blk, UKL_GLOBAL const uint32_t* at, UKL_GLOBAL uint8_t* wt, UKL_GLOBAL uint32_t* aux,
                             UKL_GLOBAL const uint32_t* row, UKL_GLOBAL const uint32_t* starts, UKL_GLOBAL const uint32_t* rpos, UKL_GLOBAL const uint32_t* rtok,
                             UKL_GLOBAL uint32_t* hd, uint32_t pass, uint32_t c, uint32_t lane, UKL_LOCAL uint32_t* sh __UKL_PARAMS)
{
    UklS2 s;
    ukl_b_file(&s.b, blk, blk, at);
    UklBWords m = UKL_B_M(&s.b);
    if (m[UKL_LEX_REFUSED] != 0u || m[UKL_LEX_SHORT] != 0u || s.b.long_short != 0u || m[UKL_LEX_B_BAD] != UKL_B_NONE || ukl_p1_err(&s.b)[0] != UKL_P1_NONE)
        return;
    s.tokens = blk + at[4];
    s.room = m[UKL_LEX_ROOM];
    s.count = s.b.count;
    UKL_PRIVATE const UklB* b = &s.b;
    UKL_GLOBAL const uint8_t* t = wt + row[0];
    UKL_GLOBAL uint32_t* kept = ukl_p2_kept(aux, row);
    UklP2W d = ukl_s2_writer(t, kept);
    uint32_t j = c * UKL_SIMD_WIDTH + lane;
    uint32_t first = j < b->chunks * UKL_SIMD_WIDTH ? ukl_p2_first_node(b, j) : UKL_P1_NONE;
    if (ukl_sg_min(first __UKL_ARGS) == UKL_P1_NONE)
        return;
    // Each run's start (lane `lane`'s run): its level (B's, less an empty pair's it starts inside), the levels below
    // it (`ukl_p1_levels`'s), as Part 2b's walk finds them.
    int32_t depth = 0, lowme = 0x7fffffff;
    uint32_t kb = 0u, ao = 0u;
    bool live = first != UKL_P1_NONE;
    if (live) {
        UklBWords w = ukl_b_span(b, j);
        uint32_t a = ukl_b_first(b, j);
        depth = (int32_t)w[0];
        lowme = depth - (int32_t)w[2];
        kb = w[1] + w[2];
        ao = w[2];
        if (a > 0u) {
            uint32_t bp = ukl_b_locate(b, a - 1u);
            uint32_t c1 = UKL_B_BRACKET(b->src[w[5]]), c0 = UKL_B_BRACKET(b->src[bp]);
            if (c1 != 0u && c0 == c1 + 1u && ((c1 - 1u) & 1u) == 0u)
                depth--;
        }
    }
    UKL_LOCAL uint8_t* lvs = (UKL_LOCAL uint8_t*)(sh + UKL_C2_LV);
    ukl_p1_levels(b, j, lane, live, depth, lowme, kb, ao, lvs + UKL_P1_LV * lane __UKL_ARGS);
    // The chunk's frames: from the one below its low point (Part 2a's), its first run's start's.
    UKL_GLOBAL const uint32_t* runs = ukl_p1_runs(b);
    int32_t low = live ? (int32_t)runs[UKL_P1_RUNW * j] + (int32_t)runs[UKL_P1_RUNW * j + 1u] : 0x7fffffff;
    low = (int32_t)ukl_sg_min((uint32_t)(low + 0x40000000) __UKL_ARGS) - 0x40000000;
    uint32_t j0 = c * UKL_SIMD_WIDTH, base = low > 0 ? (uint32_t)(low - 1) : 0u, fd0 = runs[UKL_P1_RUNW * j0];
    UKL_LOCAL uint32_t* sx = sh + UKL_C2_SX;
    UKL_LOCAL uint32_t* sk = sh + UKL_C2_SK;
    UKL_LOCAL uint32_t* sl = sh + UKL_C2_SL;
    UKL_LOCAL uint32_t* ss = sh + UKL_C2_SS;
    uint32_t bad = 0u;
    if (fd0 > base + UKL_C2_W)
        bad = 1u;
    for (uint32_t l = base + lane; l < fd0 && l < base + UKL_C2_W; l += UKL_SIMD_WIDTH) {
        uint32_t f[UKL_WMID_FRAME];
        f[0] = UKL_P1_NONE;
        f[1] = 0u;
        f[2] = CLIF_W_NONE;
        f[3] = 0u;
        if (pass != 0u)
            ukl_p2_frames(b, starts, j0, (int32_t)l, (int32_t)l + 1, f);
        sx[l - base] = f[0];
        sk[l - base] = f[1];
        sl[l - base] = f[2];
        ss[l - base] = f[3];
    }
    ukl_sg_barrier();
    // The last token's end before the chunk (the walk's at a run's start).
    uint32_t e = 0u, a0 = ukl_b_first(b, j0);
    if (a0 > 0u) {
        uint32_t bp = rpos[a0 - 1u], c0 = UKL_B_BRACKET(b->src[bp]);
        if (c0 != 0u && ((c0 - 1u) & 1u) == 0u) {
            e = bp + 1u;
        } else {
            UklS2R r0 = ukl_s2_rec(&s, rpos, rtok, a0 - 1u);
            if (r0.tk != 0u)
                e = r0.te;
        }
    }
    UKL_LOCAL uint32_t* ri = sh + UKL_C2_RI;
    UKL_LOCAL uint32_t* rinfo = sh + UKL_C2_RINFO;
    UKL_LOCAL uint32_t* rx = sh + UKL_C2_RX;
    UKL_LOCAL uint32_t* rkey = sh + UKL_C2_RKEY;
    UKL_LOCAL uint32_t* rsp = sh + UKL_C2_RSP;
    UKL_LOCAL uint32_t* rprev = sh + UKL_C2_RPREV;
    UKL_LOCAL uint32_t* raux = sh + UKL_C2_RAUX;
    UKL_LOCAL uint32_t* rcode = sh + UKL_C2_RCODE;
    uint32_t lvl_end = 0u;
    // The two records before the chunk's first (carried round to round after).
    uint32_t c1c = 0u, c1l = 0u, c1b = 0u, c1n = 0u, c1f = 0u, c1p = 0u, c2l = 0u, c2f = 0u;
    if (a0 >= 1u) {
        UklS2R r1 = ukl_s2_rec(&s, rpos, rtok, a0 - 1u);
        UklC2B k1 = ukl_c2_brackets(&s, rpos, &r1, a0 - 1u);
        c1c = k1.code;
        c1l = k1.label;
        c1b = k1.cb;
        c1n = k1.cn;
        c1f = (k1.opne ? 1u : 0u) | (k1.ends ? 2u : 0u);
        c1p = r1.pos;
    }
    if (a0 >= 2u) {
        UklS2R r2 = ukl_s2_rec(&s, rpos, rtok, a0 - 2u);
        UklC2B k2 = ukl_c2_brackets(&s, rpos, &r2, a0 - 2u);
        c2l = k2.label;
        c2f = (k2.opne ? 1u : 0u) | (k2.ends ? 2u : 0u);
    }
    for (uint32_t q = 0u; q < UKL_SIMD_WIDTH; q++) {
        uint32_t jr = j0 + q;
        if (jr >= b->chunks * UKL_SIMD_WIDTH || ukl_p2_first_node(b, jr) == UKL_P1_NONE)
            break;
        uint32_t a = ukl_b_first(b, jr), stop = a + UKL_B_RUN < s.count ? a + UKL_B_RUN : s.count;
        UKL_GLOBAL const uint32_t* rw = runs + UKL_P1_RUNW * jr;
        uint32_t x0 = rw[5], prev0 = rw[6] == UKL_P1_NONE ? 0u : rw[6], fdr = rw[0];
        int32_t lowr = (int32_t)rw[0] + (int32_t)rw[1];
        uint32_t dr = ukl_sg_shuffle((uint32_t)depth, q __UKL_ARGS);
        UKL_LOCAL const uint8_t* lv = lvs + UKL_P1_LV * q;
        uint32_t xc = x0, fdc = fdr, prevc = prev0;
        // The run's records, then (the file's last run) the file's end alone: the frames it leaves open kept before.
        for (uint32_t part = 0u; part < 2u; part++) {
            uint32_t ra = part == 0u ? a : s.count, rn = part == 0u ? stop - a : (stop == s.count ? 1u : 0u);
            if (rn == 0u)
                break;
            uint32_t i = ra + lane;
            bool on = lane < rn;
            UklS2R r = ukl_s2_rec(&s, rpos, rtok, on ? i : ra);
            UklC2B k = ukl_c2_brackets(&s, rpos, &r, on ? i : ra);
            if (!on)
                k.opne = k.ends = false;
#if UKL_C2_PROBE == 3
            if (ukl_sg_sum(k.code + r.te __UKL_ARGS) == 0xffffffffu)
                bad = 1u;
            continue;
#endif
            // Its level: the run's start's, the brackets before it.
            uint32_t ld = k.opne ? 1u : k.ends ? 0xffffffffu : 0u;
            uint32_t lvl = (part == 0u ? dr : lvl_end) + ukl_sg_exclusive_sum(ld, lane __UKL_ARGS);
            uint32_t lafter = ukl_sg_shuffle(lvl + ld, rn - 1u __UKL_ARGS);
            // Its kind: the latest opener of its level among the lanes before (a ballot a level), else the run's levels
            // below its start.
            uint32_t okind = (k.code - 1u) >> 1, kind = UKL_P1_NONE, want = on ? lvl : 0xffffffffu, below = (1u << lane) - 1u;
            for (uint32_t it = 0u; it < UKL_SIMD_WIDTH; it++) {
                uint32_t lw = ukl_sg_min(want __UKL_ARGS);
                if (lw == 0xffffffffu)
                    break;
                uint32_t ob = (uint32_t)ukl_sg_ballot(k.opne && lvl + 1u == lw __UKL_ARGS) & below;
                uint32_t v = ukl_sg_shuffle(okind, ob != 0u ? 31u - ukl_clz32(ob) : 0u __UKL_ARGS);
                if (want == lw) {
                    if (ob != 0u)
                        kind = v;
                    want = 0xffffffffu;
                }
            }
            if (kind == UKL_P1_NONE) {
                if (lvl == 0u)
                    kind = UKL_P1_ROOT;
                else if (dr >= lvl && dr - lvl < UKL_P1_LV)
                    kind = lv[dr - lvl];
                else if (on)
                    bad = 1u;
            }
            // The two records before it.
            uint32_t p1c = ukl_sg_shuffle_up(k.code, 1u __UKL_ARGS), p1l = ukl_sg_shuffle_up(k.label, 1u __UKL_ARGS);
            uint32_t p1b = ukl_sg_shuffle_up(k.cb, 1u __UKL_ARGS), p1n = ukl_sg_shuffle_up(k.cn, 1u __UKL_ARGS);
            uint32_t p1f = ukl_sg_shuffle_up((k.opne ? 1u : 0u) | (k.ends ? 2u : 0u), 1u __UKL_ARGS);
            uint32_t p1p = ukl_sg_shuffle_up(r.pos, 1u __UKL_ARGS);
            uint32_t p2l = ukl_sg_shuffle_up(k.label, 2u __UKL_ARGS);
            uint32_t p2f = ukl_sg_shuffle_up((k.opne ? 1u : 0u) | (k.ends ? 2u : 0u), 2u __UKL_ARGS);
            // Lanes 0 and 1: the round before's last two (carried).
            if (lane == 0u) {
                p1c = c1c;
                p1l = c1l;
                p1b = c1b;
                p1n = c1n;
                p1f = c1f;
                p1p = c1p;
                p2l = c2l;
                p2f = c2f;
            } else if (lane == 1u) {
                p2l = c1l;
                p2f = c1f;
            }
            uint32_t p = UKL_P1_PLACES;
            if (part == 0u && lane == 0u) {
                p = ukl_p1_span_place(b)[jr];
            } else if (i == 0u) {
                p = UKL_S2_START(UKL_P1_ROOT);
            } else if ((p1f & 1u) != 0u) {
                p = UKL_S2_START((p1c - 1u) >> 1);
            } else if ((p1f & 2u) != 0u) {
                p = UKL_P1_CONT(kind);
            } else {
                uint32_t id1 = UKL_S2_ID(p1l), id2 = UKL_S2_START_ID;
                if (i >= 2u) {
                    if ((p2f & 2u) != 0u) {
                        uint32_t x = UKL_P1_TABLE(UKL_P1_CONT(kind) * UKL_P1_CLASSES * UKL_P1_CLASSES + p1b * UKL_P1_CLASSES + p1n);
                        p = (x & 63u) < UKL_P1_PLACES ? x & 63u : UKL_P1_PLACES;
                        id2 = UKL_S2_IDS + 1u;
                    } else if ((p2f & 1u) == 0u) {
                        id2 = UKL_S2_ID(p2l);
                    }
                }
                if (id2 <= UKL_S2_START_ID)
                    p = UKL_S2_LB(kind, id2, id1);
            }
#if UKL_C2_PROBE == 2
            if (ukl_sg_sum(p __UKL_ARGS) == 0xffffffffu)
                bad = 1u;
            lvl_end = lafter;
            continue;
#endif
            UklP2Step st = ukl_s2_step(&s, &r, on ? i : ra, p);
            // Its nodes, events, frames' change, the end it leaves, the start of its last node.
            uint32_t nodes = 0u, events = 0u, ups = 0u, downs = 0u;
            bool rbad = on && (p >= UKL_P1_PLACES || st.word == UKL_P1_PLACES);
            for (uint32_t o = 0u; o < 4u && on && !rbad; o++) {
                uint32_t op = ukl_p2_op(&st, o);
                if (op == 0u)
                    break;
                events++;
                if (op == UKL_P1_T_OP_CLOSE) {
                    downs++;
                } else if (op == UKL_P1_T_OP_TOKEN) {
                    if (r.tk == 0u) {
                        rbad = true;
                        break;
                    }
                    UklP2Rec rr;
                    rr.kt = r.kind | (r.tn << 8);
                    nodes += ukl_p2_shape(&rr) == 3u ? r.tn : ukl_p2_shape(&rr);
                } else {
                    nodes += 1u;
                    if (op == UKL_P1_T_OP_OPEN)
                        ups++;
                }
            }
            if (rbad) {
                bad = 1u;
                nodes = events = ups = downs = 0u;
            }
            bool sets = on && !rbad && st.eff != UKL_P2_E_KEEP;
            uint32_t eset = st.eff == UKL_P2_E_TOKEN ? r.te : r.pos + 1u;
            uint32_t lb = ukl_c2_last_before(sets, lane __UKL_ARGS);
            uint32_t ev = ukl_sg_shuffle(eset, lb == 0u ? 0u : lb - 1u __UKL_ARGS);
            uint32_t ein = lb == 0u ? e : ev;
            uint32_t x = xc + ukl_sg_exclusive_sum(nodes, lane __UKL_ARGS);
            uint32_t fd = fdc + ukl_sg_exclusive_sum(ups, lane __UKL_ARGS) - ukl_sg_exclusive_sum(downs, lane __UKL_ARGS);
            uint32_t slot = ukl_sg_exclusive_sum(events, lane __UKL_ARGS), ne = ukl_sg_sum(events __UKL_ARGS);
            // The start of the last node made before it: the run's first node's, the lanes' before.
            uint32_t lastnode = 0u;
            {
                uint32_t ls = 0u;
                bool any = false;
                uint32_t bpv = i > 0u ? p1p : 0u;
                for (uint32_t o = 0u; o < 4u && on && !rbad; o++) {
                    uint32_t op = ukl_p2_op(&st, o);
                    if (op == 0u)
                        break;
                    if (op == UKL_P1_T_OP_CLOSE)
                        continue;
                    uint32_t sp = op == UKL_P1_T_OP_CHILD_PREV ? bpv : r.pos;
                    any = true;
                    ls = sp;
                    if (op == UKL_P1_T_OP_TOKEN) {
                        UklP2Rec rr;
                        rr.kt = r.kind | (r.tn << 8);
                        uint32_t shp = ukl_p2_shape(&rr);
                        ls = shp == 1u ? sp : shp == 2u ? sp + 1u : r.tl;
                    }
                }
                lastnode = ls;
                uint32_t pb = ukl_c2_last_before(any, lane __UKL_ARGS);
                uint32_t pv = ukl_sg_shuffle(lastnode, pb == 0u ? 0u : pb - 1u __UKL_ARGS);
                lastnode = pb == 0u ? prevc : pv;
            }
            uint32_t prev = lastnode;
            // Its events into the ring.
            uint32_t bpv = i > 0u ? p1p : 0u;
            for (uint32_t o = 0u, ee = slot; o < 4u && on && !rbad; o++) {
                uint32_t op = ukl_p2_op(&st, o);
                if (op == 0u)
                    break;
                uint32_t arg = ukl_p2_arg(&st, o);
                if (op == UKL_P1_T_OP_CLOSE) {
                    fd -= 1u;
                    uint32_t end = arg == UKL_P2_END_E ? ein : arg == UKL_P2_END_TOKEN ? r.te : arg == UKL_P2_END_RECORD ? r.pos + 1u : s.b.n;
                    ri[ee] = i;
                    rinfo[ee] = o | (UKL_S2_EV_CLOSE << 2);
                    rx[ee] = x;
                    rkey[ee] = fd;
                    raux[ee] = end;
                    ee++;
                    continue;
                }
                uint32_t sp = op == UKL_P1_T_OP_CHILD_PREV ? bpv : r.pos, ek, aux2 = 0u, nx = 1u, ls = sp;
                if (op == UKL_P1_T_OP_OPEN) {
                    ek = UKL_S2_EV_OPEN;
                } else if (op != UKL_P1_T_OP_TOKEN) {
                    ek = UKL_S2_EV_LEAF;
                    aux2 = r.pos + 1u;
                } else {
                    UklP2Rec rr;
                    rr.kt = r.kind | (r.tn << 8);
                    uint32_t shp = ukl_p2_shape(&rr);
                    if (shp == 1u) {
                        ek = UKL_S2_EV_LEAF;
                        aux2 = r.te;
                    } else if (shp == 2u) {
                        ek = UKL_S2_EV_LEAFIN;
                        aux2 = r.te;
                        nx = 2u;
                        ls = sp + 1u;
                    } else {
                        ek = UKL_S2_EV_RARE;
                        nx = r.tn;
                        ls = r.tl;
                    }
                }
                ri[ee] = i;
                rinfo[ee] = o | (ek << 2);
                rx[ee] = x;
                rkey[ee] = fd;
                rsp[ee] = sp;
                rprev[ee] = prev;
                raux[ee] = aux2;
                rcode[ee] = ukl_p2_code(&st, op, arg);
                ee++;
                x += nx;
                prev = ls;
                if (op == UKL_P1_T_OP_OPEN)
                    fd += 1u;
            }
            // The last end, nodes, depth, last node's start and level after, for the next round.
            {
                uint32_t upto = sets ? lane + 1u : lb, w = ukl_sg_shuffle(upto, rn - 1u __UKL_ARGS);
                uint32_t v = ukl_sg_shuffle(eset, w == 0u ? 0u : w - 1u __UKL_ARGS);
                if (w != 0u)
                    e = v;
                xc = ukl_sg_shuffle(x, rn - 1u __UKL_ARGS);
                fdc = ukl_sg_shuffle(fd, rn - 1u __UKL_ARGS);
                prevc = ukl_sg_shuffle(prev, rn - 1u __UKL_ARGS);
            }
            lvl_end = lafter;
            {
                uint32_t kf = (k.opne ? 1u : 0u) | (k.ends ? 2u : 0u), l1 = rn - 1u, l2 = rn >= 2u ? rn - 2u : 0u;
                uint32_t n1c = ukl_sg_shuffle(k.code, l1 __UKL_ARGS), n1l = ukl_sg_shuffle(k.label, l1 __UKL_ARGS), n1b = ukl_sg_shuffle(k.cb, l1 __UKL_ARGS);
                uint32_t n1n = ukl_sg_shuffle(k.cn, l1 __UKL_ARGS), n1f = ukl_sg_shuffle(kf, l1 __UKL_ARGS), n1p = ukl_sg_shuffle(r.pos, l1 __UKL_ARGS);
                uint32_t n2l = ukl_sg_shuffle(k.label, l2 __UKL_ARGS), n2f = ukl_sg_shuffle(kf, l2 __UKL_ARGS);
                if (rn >= 2u) {
                    c2l = n2l;
                    c2f = n2f;
                } else {
                    c2l = c1l;
                    c2f = c1f;
                }
                c1c = n1c;
                c1l = n1l;
                c1b = n1b;
                c1n = n1n;
                c1f = n1f;
                c1p = n1p;
            }
#if UKL_C2_PROBE == 1
            ne = 0u;
#endif
            ukl_sg_barrier();
            // The events, a lane each in their order.
            for (uint32_t e0 = 0u; e0 < ne; e0 += UKL_SIMD_WIDTH) {
                uint32_t eq = e0 + lane;
                bool eon = eq < ne;
                uint32_t info = eon ? rinfo[eq] : (UKL_S2_EV_CLOSE << 2), ek = info >> 2, key = eon ? rkey[eq] : 0u, ex = eon ? rx[eq] : 0u;
                uint32_t esp = eon && ek != UKL_S2_EV_CLOSE ? rsp[eq] : 0u;
                bool node = eon && ek != UKL_S2_EV_CLOSE, open = eon && ek == UKL_S2_EV_OPEN;
                // Its parent (the latest open of the level below), rank and last sibling; a close's open; the frames'
                // state after these events: a ballot a frame level, from the state before them.
                uint32_t par = UKL_P1_NONE, rank = 0u, lastx = CLIF_W_NONE, xo = UKL_P1_NONE, so = 0u;
                uint32_t fa = node && key > 0u ? key - 1u : 0xffffffffu, fb = open || (eon && ek == UKL_S2_EV_CLOSE) ? key : 0xffffffffu;
                for (uint32_t it = 0u; it < 2u * UKL_SIMD_WIDTH; it++) {
                    uint32_t lf = ukl_sg_min(fa < fb ? fa : fb __UKL_ARGS);
                    if (lf == 0xffffffffu)
                        break;
                    uint32_t sidx = lf - base;
                    if (lf < base || sidx >= UKL_C2_W) {
                        bad = 1u;
                        if (fa == lf)
                            fa = 0xffffffffu;
                        if (fb == lf)
                            fb = 0xffffffffu;
                        continue;
                    }
                    uint32_t om = (uint32_t)ukl_sg_ballot(open && key == lf __UKL_ARGS), nm = (uint32_t)ukl_sg_ballot(node && key == lf + 1u __UKL_ARGS);
                    uint32_t stx = sx[sidx], stk = sk[sidx], stl = sl[sidx], sts = ss[sidx];
                    uint32_t ob = om & below, pb = ob != 0u ? 31u - ukl_clz32(ob) : 0u;
                    uint32_t sibs = nm & below & (ob != 0u ? ~((2u << pb) - 1u) : 0xffffffffu), lb2 = sibs != 0u ? 31u - ukl_clz32(sibs) : 0u;
                    uint32_t vxp = ukl_sg_shuffle(ex, pb __UKL_ARGS), vsp = ukl_sg_shuffle(esp, pb __UKL_ARGS), vxl = ukl_sg_shuffle(ex, lb2 __UKL_ARGS);
                    if (fa == lf) {
                        par = ob != 0u ? vxp : stx;
                        rank = (ob != 0u ? 0u : stk) + ukl_popcount32(sibs);
                        lastx = sibs != 0u ? vxl : ob != 0u ? CLIF_W_NONE : stl;
                        fa = 0xffffffffu;
                    }
                    if (fb == lf) {
                        if (!open) {
                            xo = ob != 0u ? vxp : stx;
                            so = ob != 0u ? vsp : sts;
                        }
                        fb = 0xffffffffu;
                    }
                    uint32_t os = om != 0u ? 31u - ukl_clz32(om) : 0u, np = om != 0u ? nm & ~((2u << os) - 1u) : nm;
                    uint32_t ns = np != 0u ? 31u - ukl_clz32(np) : 0u;
                    uint32_t nr = ukl_sg_shuffle(rank, ns __UKL_ARGS), nx = ukl_sg_shuffle(ex, ns __UKL_ARGS);
                    uint32_t ox = ukl_sg_shuffle(ex, os __UKL_ARGS), osp = ukl_sg_shuffle(esp, os __UKL_ARGS);
                    ukl_sg_barrier();
                    if (lane == 0u) {
                        if (om != 0u) {
                            sx[sidx] = ox;
                            ss[sidx] = osp;
                            sk[sidx] = 0u;
                            sl[sidx] = CLIF_W_NONE;
                        }
                        if (np != 0u) {
                            sk[sidx] = nr + 1u;
                            sl[sidx] = nx;
                        }
                    }
                    ukl_sg_barrier();
                }
                // Its cells (pass B): the rows' rooms, the round's first node's block's and the next's.
                uint32_t rb = ukl_sg_shuffle(ex, 0u __UKL_ARGS) / CLIF_W_Z;
                uint64_t room0 = 0u, room1 = 0u;
                if (pass != 0u) {
                    room0 = ukl_s2_room(&d, rb * CLIF_W_Z);
                    room1 = rb * CLIF_W_Z + CLIF_W_Z < row[2] ? ukl_s2_room(&d, rb * CLIF_W_Z + CLIF_W_Z) : room0;
                }
                if (pass != 0u && eon) {
                    uint32_t ei = ri[eq];
                    if (ek == UKL_S2_EV_CLOSE) {
                        uint32_t size = ex - xo;
                        uint64_t room = xo / CLIF_W_Z == rb ? room0 : xo / CLIF_W_Z == rb + 1u ? room1 : ukl_s2_room(&d, xo);
                        ukl_s2_put(&d, room, 2u, xo, raux[eq] - so);
                        if (size > 1u)
                            ukl_s2_put(&d, room, 0u, xo, size << 1);
                    } else if (ek == UKL_S2_EV_RARE) {
                        uint32_t kk = ukl_atomic_add(kept + UKL_WMID_K_COUNT, 2u);
                        if (kk + 1u < kept[UKL_WMID_K_ROOM]) {
                            UKL_GLOBAL uint32_t* en = kept + ukl_wmid_pool(kept) + (uint64_t)kk * UKL_WMID_K_ENTRY;
                            en[0] = ei;
                            en[1] = UKL_P2_RARE | (rcode[eq] << 3);
                            en[2] = ex;
                            en[3] = par;
                            en[4] = rank;
                            en[5] = UKL_P2_RARE2;
                            en[6] = lastx == CLIF_W_NONE ? UKL_P1_NONE : lastx;
                            en[7] = ex == 0u ? esp : rprev[eq];
                        }
                    } else {
                        uint64_t room = ex / CLIF_W_Z == rb ? room0 : ex / CLIF_W_Z == rb + 1u ? room1 : ukl_s2_room(&d, ex);
                        if (key > 0u && par != UKL_P1_NONE && ex - 1u != par)
                            ukl_s2_put(&d, ex % CLIF_W_Z == 0u ? (ex - 1u) / CLIF_W_Z == rb ? room0 : ukl_s2_room(&d, ex - 1u) : room, 0u, ex - 1u,
                                       rank % CLIF_W_K == 0u ? ((ex - par) << 2) | 3u : ((ex - lastx) << 2) | 1u);
                        ukl_s2_row(&d, room, ex, rcode[eq], esp, rprev[eq]);
                        if (ek == UKL_S2_EV_LEAF) {
                            ukl_s2_put(&d, room, 2u, ex, raux[eq] - esp);
                        } else if (ek == UKL_S2_EV_LEAFIN) {
                            uint32_t ci = ex + 1u, cs = esp + 1u, ce = raux[eq] - 1u;
                            uint64_t croom = ci % CLIF_W_Z == 0u ? (ci / CLIF_W_Z == rb + 1u ? room1 : ukl_s2_room(&d, ci)) : room;
                            ukl_s2_put(&d, room, 2u, ex, raux[eq] - esp);
                            ukl_s2_put(&d, room, 0u, ex, 2u << 1);
                            ukl_s2_cell(t, croom, ci % CLIF_W_Z, 0u, 1u, UKL_P2_CHILD);
                            ukl_s2_put(&d, croom, 1u, ci, cs - esp);
                            if (ci % CLIF_W_K == 0u)
                                ukl_s2_cell(t, croom, ci % CLIF_W_Z, 4u, d.cw, cs);
                            ukl_s2_put(&d, croom, 2u, ci, ce - cs);
                        }
                    }
                }
            }
            // Pass A: the frames the run leaves open (before the file's end closes them), at its place among Part
            // 2a's: its levels from its low point.
            if (part == 0u && pass == 0u) {
                uint32_t fdx = fdc;
                UklBWords fw = ukl_p1_frames(b);
                uint32_t fat = rw[4], lo = (uint32_t)lowr, cntf = fdx > lo ? fdx - lo : 0u;
                if (fat + cntf <= fw[0])
                    for (uint32_t l = lo + lane; l < fdx; l += UKL_SIMD_WIDTH) {
                        UklBWords to = fw + 2u + UKL_P1_FW * (fat + (l - lo));
                        to[0] = sx[l - base];
                        to[1] = sk[l - base];
                        to[2] = sl[l - base];
                        to[3] = ss[l - base];
                    }
            }
            ukl_sg_barrier();
        }
    }
    if (ukl_sg_max(bad __UKL_ARGS) != 0u && lane == 0u)
        ukl_atomic_add(hd + UKL_S2_HD_BAD, 1u);
}
