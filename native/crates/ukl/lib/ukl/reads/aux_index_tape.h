// ukl/reads/aux_index_tape.h: the reads of a tape and its auxiliary index together (decision 0656): a child's place among its
// named siblings and a parent's i-th named child, from the auxiliary index's every-K-th named children and the tape's steps.
// `aux_index::place` and `aux_index::child` in Rust; `rerail-ukl-vec`'s `aux_index_tests` hold them equal.
//
// The tape's reads are `<ukl/reads/tape.h>`'s, or `tape_z.h`'s where a kernel included that first.

#pragma once
#if !defined(CLIF_READS_TAPE_Z)
#include <ukl/reads/tape.h>
#endif
#include <ukl/reads/aux_index.h>

// Where the tape's auxiliary index lies in a home that holds one (decision 0656 step 3), counted as its presence's
// offset is (from `t`): after the presence (the view's `presence`), its bytes rounded up to 16 from it;
// `f16::presence::aux_at` in Rust. 0 where the tape has no presence. Whether the home holds one is the host's to know
// (`Tape16::aux_bytes`; every home the engine writes since layout 8 does): past a presence that is its home's last
// part lie no bytes of the home to read.
UKL_INLINE uint32_t ukl_aux_in_home(CLIF_T_ARGS)
{
    uint32_t at = clif_view(v, CLIF_T_PRESENCE);
    if (at == 0u)
        return 0u;
#if !RERAIL_TRUST_MAPPED
    uint64_t tlen = (uint64_t)clif_view(v, CLIF_T_TAPE_LEN);
    if (tlen != 0ul && (uint64_t)at + 16ul > tlen)
        return 0u;
#endif
    uint64_t words = (uint64_t)(uint32_t)clif_t_ld(t, at, 0u, 4u) + (uint64_t)(uint32_t)clif_t_ld(t, at, 4u, 4u);
    uint64_t count = (uint64_t)(uint32_t)clif_t_ld(t, at, 8u, 4u);
    uint64_t tail = (uint64_t)(uint32_t)clif_t_ld(t, at, 12u, 4u);
#if !RERAIL_TRUST_MAPPED
    if (tlen != 0ul && words != 0ul && count != 0ul) {
        uint64_t max_words = tlen >> 3;
        if (words > max_words || count > max_words)
            return 0u;
    }
#endif
    uint64_t len = 16ul + 8ul * words * count + 4ul * tail;
    uint64_t aux = (uint64_t)at + ((len + 15ul) & ~(uint64_t)15ul);
#if !RERAIL_TRUST_MAPPED
    if (tlen != 0ul && aux + 32ul > tlen)
        return 0u;
#endif
    return (uint32_t)aux;
}

// `node`'s place among its named siblings, bounded by `aux_len` bytes of the auxiliary index.
UKL_INLINE uint32_t ukl_aux_place_in(CLIF_T_ARGS, UKL_AUX_ARGS, uint32_t aux_len, uint32_t node)
{
    uint32_t p = clif_tape_parent(t, v, zc, node);
    if (p == CLIF_T_NONE)
        return 0u;
    uint64_t e = ukl_aux_eighth_at_or_before_in(s, aux_len, p, node);
    uint32_t c = p + 1u, i = 0u;
    if ((uint32_t)e != UKL_AUX_NONE) {
        c = (uint32_t)e;
        i = (uint32_t)(e >> 32) * UKL_AUX_K;
    }
    uint32_t target = ukl_min(node, clif_view(v, CLIF_T_NODES));
    while (c < target) {
        i += ukl_aux_named_in(s, aux_len, clif_tape_number(t, v, zc, c));
        uint32_t next = clif_tape_end_of(t, v, zc, c);
        if (next <= c)
            break;
        c = next;
    }
    return i;
}

// `node`'s place among its named siblings: the named children of its parent before it (0 for the first, and for the
// root), the tokens between stepped over.
UKL_INLINE uint32_t ukl_aux_place(CLIF_T_ARGS, UKL_AUX_ARGS, uint32_t node)
{
    return ukl_aux_place_in(t, v, zc, s, 0xffffffffu, node);
}

// `node`'s place among its named siblings that are no comment, bounded by `aux_len` bytes of the auxiliary index.
UKL_INLINE uint32_t ukl_aux_place_past_comments_in(CLIF_T_ARGS, UKL_AUX_ARGS, uint32_t aux_len, uint32_t node)
{
    uint32_t p = clif_tape_parent(t, v, zc, node);
    if (p == CLIF_T_NONE)
        return 0u;
    uint32_t c = p + 1u, i = 0u;
    uint64_t e = ukl_aux_entry_at_or_before_in(s, aux_len, p, node);
    if ((uint32_t)e != UKL_AUX_NONE && ukl_aux_section_in(s, aux_len, UKL_AUX_COMMENTS) != 0u) {
        uint32_t sib = ukl_aux_section_in(s, aux_len, UKL_AUX_SIBLINGS);
        if (sib != 0u) {
            c = ukl_aux_pair_node(s, sib, (uint32_t)e);
            i = (uint32_t)(e >> 32) * UKL_AUX_K - ukl_aux_comments_before_in(s, aux_len, (uint32_t)e);
        }
    }
    uint32_t target = ukl_min(node, clif_view(v, CLIF_T_NODES));
    while (c < target) {
        uint32_t code = clif_tape_number(t, v, zc, c);
        i += ukl_aux_named_in(s, aux_len, code) & (ukl_aux_comment_in(s, aux_len, code) ^ 1u);
        uint32_t next = clif_tape_end_of(t, v, zc, c);
        if (next <= c)
            break;
        c = next;
    }
    return i;
}

// `node`'s place among its named siblings that are no comment (T's shape's places): as `ukl_aux_place`, the comments
// before the every-K-th taken off, and the steps counting no comment.
UKL_INLINE uint32_t ukl_aux_place_past_comments(CLIF_T_ARGS, UKL_AUX_ARGS, uint32_t node)
{
    return ukl_aux_place_past_comments_in(t, v, zc, s, 0xffffffffu, node);
}

// `parent`'s named child `i`, or `CLIF_T_NONE`.
UKL_INLINE uint32_t ukl_aux_child(CLIF_T_ARGS, UKL_AUX_ARGS, uint32_t parent, uint32_t i)
{
    uint32_t end = clif_tape_end_of(t, v, zc, parent);
    uint32_t c = i < UKL_AUX_K ? parent + 1u : ukl_aux_eighth(s, parent, i / UKL_AUX_K);
    if (c == UKL_AUX_NONE)
        return CLIF_T_NONE;
    uint32_t left = i % UKL_AUX_K;
    while (c < end) {
        if (ukl_aux_named(s, clif_tape_number(t, v, zc, c)) != 0u) {
            if (left == 0u)
                return c;
            left--;
        }
        uint32_t next = clif_tape_end_of(t, v, zc, c);
        if (next <= c)
            break;
        c = next;
    }
    return CLIF_T_NONE;
}

// `tape_place(node)` (decision 0656 step 4): the CLIF read's UKL, which the views' reads call (`view_child`'s place,
// `CLIF_F(place)` in the generated `<ukl/reads/view.h>`): `ukl_aux_place` over the index in the tape's home, through
// the tape's public reads, so one body serves every format. `CLIF_T_NONE` for a tape without presence.
UKL_INLINE uint32_t clif_tape_place(CLIF_T_ARGS, uint32_t node)
{
    uint32_t aux = ukl_aux_in_home(t, v, zc);
    if (aux == 0u)
        return CLIF_T_NONE;
    uint32_t tlen = clif_view(v, CLIF_T_TAPE_LEN);
    uint32_t aux_len = tlen == 0u ? 0xffffffffu : (aux < tlen ? tlen - aux : 0u);
    return ukl_aux_place_in(t, v, zc, t + aux, aux_len, node);
}
UKL_INLINE uint32_t clif_f15_place(CLIF_T_ARGS, uint32_t node) { return clif_tape_place(t, v, zc, node); }
UKL_INLINE uint32_t clif_f16_place(CLIF_T_ARGS, uint32_t node) { return clif_tape_place(t, v, zc, node); }
// Format 17's held place where it holds places, else the index's.
UKL_INLINE uint32_t clif_f17_place(CLIF_T_ARGS, uint32_t node)
{
    uint32_t held = clif_f17_held_place(t, v, zc, node);
    return held != CLIF_T_NONE ? held : clif_tape_place(t, v, zc, node);
}
#if defined(CLIF_READS_TAPE_Z)
UKL_INLINE uint32_t clif_f16z_place(CLIF_T_ARGS, uint32_t node) { return clif_tape_place(t, v, zc, node); }
#endif

// `tape_place_past_comments(node)`: `ukl_aux_place_past_comments` over the index in the tape's home, as
// `clif_tape_place` (`CLIF_F(place_past_comments)`).
UKL_INLINE uint32_t clif_tape_place_past_comments(CLIF_T_ARGS, uint32_t node)
{
    uint32_t aux = ukl_aux_in_home(t, v, zc);
    if (aux == 0u)
        return CLIF_T_NONE;
    uint32_t tlen = clif_view(v, CLIF_T_TAPE_LEN);
    uint32_t aux_len = tlen == 0u ? 0xffffffffu : (aux < tlen ? tlen - aux : 0u);
    return ukl_aux_place_past_comments_in(t, v, zc, t + aux, aux_len, node);
}
UKL_INLINE uint32_t clif_f15_place_past_comments(CLIF_T_ARGS, uint32_t node) { return clif_tape_place_past_comments(t, v, zc, node); }
UKL_INLINE uint32_t clif_f16_place_past_comments(CLIF_T_ARGS, uint32_t node) { return clif_tape_place_past_comments(t, v, zc, node); }
UKL_INLINE uint32_t clif_f17_place_past_comments(CLIF_T_ARGS, uint32_t node) { return clif_tape_place_past_comments(t, v, zc, node); }
#if defined(CLIF_READS_TAPE_Z)
UKL_INLINE uint32_t clif_f16z_place_past_comments(CLIF_T_ARGS, uint32_t node) { return clif_tape_place_past_comments(t, v, zc, node); }
#endif
