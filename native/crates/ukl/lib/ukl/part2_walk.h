// ukl/part2_walk.h: tier 2's Part 2b (decision 0726 §33) as Part 2a's walk again, now writing: count, then write.
// Written by hand: generic over the grammar's step table (`UKL_P1_TABLE`, `UKL_P2S_*`).
//
// Part 2a's walk (in Part 1) counts each run from its true place: its nodes, the frames it leaves open, its run words,
// each record's place and byte classes. A run's cells can only be written once every run before it is counted: its
// first node, and the frames open at its start with their nodes, children so far, last children and starts. So Part 2b
// walks each run once more, a thread a run, from all of that, and writes every cell as it makes the node: through the
// writer's own frame stack (`UklWMid`: open, leaf, leaf in, close), seeded with the frames open at the run's start (the
// frame walk). A record's step is its stored place and classes' table entry, its token the token pass's word: no byte
// of the source is read, no level searched. A token of more than its node and content is the rare list's (`ukl_p2s_rare`).

#pragma once

#define UKL_P2_PH_WALK 4u

// Run `j`'s cells into the writer at `t` (its state at byte 0), its side entries and rare tokens kept in `kept`.
UKL_INLINE void ukl_p2w_lane(UKL_PRIVATE const UklB* fb, UKL_GLOBAL const uint32_t* tokens, uint32_t j, UKL_GLOBAL const uint8_t* t, UKL_GLOBAL uint32_t* kept)
{
    UklB bv = *fb;
    UKL_PRIVATE const UklB* b = &bv;
    uint32_t count = b->count, a = ukl_b_first(b, j);
    if (a >= count)
        return;
    uint32_t stop = a + UKL_B_RUN < count ? a + UKL_B_RUN : count;
    // Its place: a run past the file's end or its refusal writes nothing.
    if (ukl_p1_span_place(b)[j] >= UKL_P1_PLACES)
        return;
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
    UklWMid w = ukl_wmid_resume(t, 0u, n, prev, f, nf, kept);
    UKL_GLOBAL const uint16_t* pb = (UKL_GLOBAL const uint16_t*)ukl_p1_rec_places(b);
    // The file's last run walks on past its last record: the file's end closes what is open.
    uint32_t until = stop == count ? count + 1u : stop;
    for (uint32_t i = a; i < until; i++) {
        bool at_end = i == count;
        uint32_t ent = pb[at_end ? ukl_p1_place_at(count - 1u) + 1u : ukl_p1_place_at(i)], p = ent & 255u;
        if (p >= UKL_P1_PLACES)
            break;
        UklP2sRec r;
        r.te = r.tl = r.kt = 0u;
        if (at_end) {
            r.pos = b->n;
            r.x = UKL_P2S_X_END | p;
        } else {
            r.pos = UklP1Recs_get(&recs, i);
            uint32_t kind = 0u, tn = 0u;
            if (ukl_p2s_token(tokens, room, ukl_p1_token_at(&recs, r.pos), r.pos, &kind, &tn, &r.tl, &r.te) == 1u) {
                r.kt = kind | (tn << 8);
                recs.skip = r.te;
            }
            // Its step's entry: its place and the byte classes Part 2a stored.
            r.x = p * UKL_P1_CLASSES * UKL_P1_CLASSES + (ent >> 8);
        }
        UklP2sStep s = ukl_p2s_step(&r);
        uint32_t ein = e;
        for (uint32_t o = 0u; o < 4u; o++) {
            uint32_t op = ukl_p2s_op(&s, o);
            if (op == 0u)
                break;
            uint32_t arg = ukl_p2s_arg(&s, o);
            if (op == UKL_P1_T_OP_CLOSE) {
                uint32_t end = arg == UKL_P2S_END_E ? ein : arg == UKL_P2S_END_TOKEN ? r.te : arg == UKL_P2S_END_RECORD ? r.pos + 1u : b->n;
                UklWMid_close(&w, end);
                continue;
            }
            uint32_t st = op == UKL_P1_T_OP_CHILD_PREV ? bp : r.pos, code = ukl_p2s_code(&s, op, arg);
            if (op == UKL_P1_T_OP_OPEN) {
                UklWMid_open(&w, code, st);
            } else if (op != UKL_P1_T_OP_TOKEN) {
                UklWMid_leaf(&w, code, st, r.pos + 1u);
            } else {
                uint32_t sh = ukl_p2s_shape(&r);
                if (sh == 1u) {
                    UklWMid_leaf(&w, code, st, r.te);
                } else if (sh == 2u) {
                    UklWMid_leaf_in(&w, code, UKL_P2S_CHILD, st, st + 1u, r.te - 1u, r.te);
                } else {
                    // The rare list: its record, number, node, parent, rank, last sibling and the start before it; the
                    // writer past its nodes, as if it wrote them (the rare walk writes them and the link before them).
                    uint32_t xi = w.n, pp = UKL_FS_NONE, rank = 0u, last = UKL_FS_NONE;
                    UKL_WMID_F uint32_t* top = w.f + (w.open_len - 1u) * UKL_WMID_FRAME;
                    if (w.open_len != 0u) {
                        pp = top[0];
                        rank = top[1];
                        last = top[2] == CLIF_W_NONE ? UKL_FS_NONE : top[2];
                    }
                    uint32_t kk = ukl_atomic_add(kept + UKL_WMID_K_COUNT, 2u);
                    if (kk + 1u < kept[UKL_WMID_K_ROOM]) {
                        UKL_GLOBAL uint32_t* en = kept + ukl_wmid_pool(kept) + (uint64_t)kk * UKL_WMID_K_ENTRY;
                        en[0] = i;
                        en[1] = UKL_P2S_RARE | (code << 3);
                        en[2] = xi;
                        en[3] = pp;
                        en[4] = rank;
                        en[5] = UKL_P2S_RARE2;
                        en[6] = last;
                        en[7] = xi == 0u ? st : (uint32_t)w.prev_start;
                    }
                    if (w.open_len != 0u) {
                        top[1] = rank + 1u;
                        top[2] = xi;
                    }
                    w.n = xi + s.tn;
                    w.prev_start = r.tl;
                    if (w.n % CLIF_W_Z != 0u && w.n / CLIF_W_Z != w.hb)
                        ukl_wmid_hold(&w, w.n / CLIF_W_Z);
                }
            }
        }
        if (s.eff == UKL_P2S_E_TOKEN)
            e = r.te;
        else if (s.eff == UKL_P2S_E_RECORD)
            e = r.pos + 1u;
        bp = r.pos;
    }
}
