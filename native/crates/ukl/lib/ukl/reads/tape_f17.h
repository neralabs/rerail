// ukl/reads/tape_f17.h: format 17's reads over the tape in place (AD-002 to AD-009): `clif_f17_*`,
// `rerail_reads::tape::f17` and the CLIF's format 17 bodies (`rerail_clif::reads`, `f17_*`) read for read. A node's
// group is one 64-byte line: its first node's start, then a byte a node of each field at `4 + f stride`, 255 escaping
// to the field's side list. Its newline index, presence and auxiliary index are format 16's, read as format 16's.
// Included by `<ukl/reads/tape.h>` and `<ukl/reads/tape_z.h>`, after `<ukl/reads/tape_f16.h>`.

#pragma once
#include <ukl/reads/tape_common.h>
#include <ukl/reads/tape_f16.h>

// Node `i`'s group's line (its offset in the tape) above 32 bits, and its place in the group below: the group by the
// view's magic (`side[0]`), `(i m) >> 35`. When `!RERAIL_TRUST_MAPPED`, returns `~(uint64_t)0` (low 32 bits
// `CLIF_T_NONE`) if the 64-byte line does not fit within `tape_len` or `stride`/`r` is out of range.
UKL_INLINE uint64_t clif_f17_group(CLIF_T_ARGS, uint32_t i)
{
    uint64_t g64 = ((uint64_t)i * (uint64_t)clif_view(v, CLIF_T_SIDE)) >> 35;
    uint64_t line64 = (uint64_t)clif_view(v, CLIF_T_COLUMNS) + g64 * (uint64_t)CLIF_T_F17_LINE;
    uint32_t stride = clif_view(v, CLIF_T_STRIDE);
    uint32_t r = i - (uint32_t)g64 * stride;
#if !RERAIL_TRUST_MAPPED
    uint64_t tlen = (uint64_t)clif_view(v, CLIF_T_TAPE_LEN);
    if ((tlen != 0ul && line64 + (uint64_t)CLIF_T_F17_LINE > tlen)
        || stride == 0u || stride > CLIF_T_F17_GROUP_NO_PLACES || r >= stride || r > i)
        return ~(uint64_t)0;
#endif
    return (line64 << 32) | (uint64_t)r;
}

// Field `f`'s offset in a group.
UKL_INLINE uint32_t clif_f17_field(CLIF_T_ARGS, uint32_t f)
{
    uint32_t stride = clif_view(v, CLIF_T_STRIDE);
#if !RERAIL_TRUST_MAPPED
    if (stride > CLIF_T_F17_GROUP_NO_PLACES)
        stride = CLIF_T_F17_GROUP_NO_PLACES;
#endif
    return 4u + f * stride;
}

// The byte at `off` of group line `line`.
UKL_INLINE uint32_t clif_f17_byte(CLIF_T_ARGS, uint32_t line, uint32_t off) { return (uint32_t)clif_t_ld(t, line, off, 1u); }

// Node `i`'s value in side list `f`: its block's entries searched, 0 where it has none.
UKL_COLD uint32_t clif_f17_side(CLIF_T_ARGS, uint32_t f, uint32_t i)
{
    uint64_t table64 = (uint64_t)clif_view(v, CLIF_T_COLUMNS + 4u) + 8ul * (uint64_t)f;
#if !RERAIL_TRUST_MAPPED
    uint64_t tlen = (uint64_t)clif_view(v, CLIF_T_TAPE_LEN);
    if (tlen != 0ul && table64 + 8ul > tlen)
        return 0u;
#endif
    uint32_t table = (uint32_t)table64;
    uint32_t starts = (uint32_t)clif_t_ld(t, table, 0u, 4u);
    uint32_t entries = (uint32_t)clif_t_ld(t, table, 4u, 4u);
    uint32_t b = i / CLIF_T_F17_SIDE_BLOCK;
#if !RERAIL_TRUST_MAPPED
    if (tlen != 0ul && (uint64_t)starts + 4ul * (uint64_t)b + 8ul > tlen)
        return 0u;
#endif
    uint32_t lo = (uint32_t)clif_t_ld(t, starts, 4u * b, 4u);
    uint32_t hi = (uint32_t)clif_t_ld(t, starts, 4u * b + 4u, 4u);
#if !RERAIL_TRUST_MAPPED
    if (lo >= hi || (tlen != 0ul && (uint64_t)entries + 8ul * (uint64_t)hi > tlen))
        return 0u;
#endif
    uint32_t end = hi;
    while (lo < hi) {
        uint32_t mid = lo + ((hi - lo) >> 1);
        if ((uint32_t)clif_t_ld(t, entries, 8u * mid, 4u) < i)
            lo = mid + 1u;
        else
            hi = mid;
    }
    if (lo < end && (uint32_t)clif_t_ld(t, entries, 8u * lo, 4u) == i)
        return (uint32_t)clif_t_ld(t, entries, 8u * lo + 4u, 4u);
    return 0u;
}

// Node `i`'s byte of field `field` (at `r` in group line `line`), its escape's value from side list `side`.
UKL_INLINE uint32_t clif_f17_cell(CLIF_T_ARGS, uint32_t line, uint32_t r, uint32_t field, uint32_t side, uint32_t i)
{
    uint32_t b = clif_f17_byte(t, v, zc, line, clif_f17_field(t, v, zc, field) + r);
    return b != CLIF_T_F17_ESCAPE ? b : clif_f17_side(t, v, zc, side, i);
}

// The node's subtree's size, at least 1.
UKL_INLINE uint32_t clif_f17_size(CLIF_T_ARGS, uint32_t i)
{
    uint64_t g = clif_f17_group(t, v, zc, i);
#if !RERAIL_TRUST_MAPPED
    if ((uint32_t)g == CLIF_T_NONE)
        return 1u;
#endif
    return ukl_max(clif_f17_cell(t, v, zc, (uint32_t)(g >> 32), (uint32_t)g, CLIF_T_F17_SIZES, CLIF_T_F17_SIDE_SIZES, i), 1u);
}

// The node's length in bytes.
UKL_INLINE uint32_t clif_f17_length(CLIF_T_ARGS, uint32_t i)
{
    uint64_t g = clif_f17_group(t, v, zc, i);
#if !RERAIL_TRUST_MAPPED
    if ((uint32_t)g == CLIF_T_NONE)
        return 0u;
#endif
    return clif_f17_cell(t, v, zc, (uint32_t)(g >> 32), (uint32_t)g, CLIF_T_F17_LENGTHS, CLIF_T_F17_SIDE_LENGTHS, i);
}

// The node's code's number: its byte in the code column (`columns[2]`), past `cut` a class whose rest is in the side
// list.
UKL_INLINE uint32_t clif_f17_number(CLIF_T_ARGS, uint32_t i)
{
    uint32_t codes = clif_view(v, CLIF_T_COLUMNS + 8u);
#if !RERAIL_TRUST_MAPPED
    uint64_t tlen = (uint64_t)clif_view(v, CLIF_T_TAPE_LEN);
    if (tlen != 0ul && (uint64_t)codes + (uint64_t)i + 1ul > tlen)
        return 0u;
#endif
    uint32_t byte = (uint32_t)clif_t_ld(t, codes, i, 1u);
    uint32_t cut = clif_view(v, CLIF_T_CUT);
    if (byte < cut)
        return byte;
    return cut + (byte - cut) * clif_view(v, CLIF_T_PER) + clif_f17_side(t, v, zc, CLIF_T_F17_SIDE_CODES, i);
}

// The node's start as the tape states it: its group's first start and the gaps after it to its own.
UKL_INLINE uint32_t clif_f17_start_stated(CLIF_T_ARGS, uint32_t i)
{
    uint64_t g = clif_f17_group(t, v, zc, i);
    uint32_t line = (uint32_t)(g >> 32), r = (uint32_t)g;
#if !RERAIL_TRUST_MAPPED
    if (r == CLIF_T_NONE)
        return 0u;
#endif
    uint32_t sum = (uint32_t)clif_t_ld(t, line, 0u, 4u);
    for (uint32_t k = 1u; k <= r; k++)
        sum += clif_f17_cell(t, v, zc, line, k, CLIF_T_F17_GAPS, CLIF_T_F17_SIDE_GAPS, i - r + k);
    return sum;
}

// The node's end as the tape states it.
UKL_INLINE uint32_t clif_f17_end_stated(CLIF_T_ARGS, uint32_t i) { return clif_f17_start_stated(t, v, zc, i) + clif_f17_length(t, v, zc, i); }

// The node's start given the node before's: its gap added, or its group's first start.
UKL_INLINE uint32_t clif_f17_start_next(CLIF_T_ARGS, uint32_t i, uint32_t prev)
{
    uint64_t g = clif_f17_group(t, v, zc, i);
    uint32_t line = (uint32_t)(g >> 32), r = (uint32_t)g;
#if !RERAIL_TRUST_MAPPED
    if (r == CLIF_T_NONE)
        return prev;
#endif
    if (r == 0u)
        return (uint32_t)clif_t_ld(t, line, 0u, 4u);
    return prev + clif_f17_cell(t, v, zc, line, r, CLIF_T_F17_GAPS, CLIF_T_F17_SIDE_GAPS, i);
}

// The node's parent, or NONE at the root: its step back; a step of 240 to 250 names an earlier node of the group whose
// parent it shares, 255 is escaped. A step that would not move back is the root's (decision 0463).
UKL_INLINE uint32_t clif_f17_parent(CLIF_T_ARGS, uint32_t i)
{
    uint64_t g = clif_f17_group(t, v, zc, i);
    uint32_t line = (uint32_t)(g >> 32), r = (uint32_t)g;
#if !RERAIL_TRUST_MAPPED
    if (r == CLIF_T_NONE)
        return CLIF_T_NONE;
#endif
    uint32_t at = clif_f17_field(t, v, zc, CLIF_T_F17_STEPS) + r;
    uint32_t b = clif_f17_byte(t, v, zc, line, at);
    uint32_t back = (b >= CLIF_T_F17_STEP_SAME && b != CLIF_T_F17_ESCAPE) ? b - (CLIF_T_F17_STEP_SAME - 1u) : 0u;
    if (back > r)
        return CLIF_T_NONE;
    uint32_t j = i - back;
    uint32_t step = clif_f17_byte(t, v, zc, line, at - back);
    if (step == CLIF_T_F17_ESCAPE)
        step = clif_f17_side(t, v, zc, CLIF_T_F17_SIDE_STEPS, j);
    else if (step >= CLIF_T_F17_STEP_SAME)
        return CLIF_T_NONE;
    return (step == 0u || step > j) ? CLIF_T_NONE : j - step;
}

// The node's place among its named siblings where the tape holds places (`columns[3]`), else NONE: its byte (240 to
// 254: the place of the node its step names, and the byte past 240; 255 escaped).
UKL_INLINE uint32_t clif_f17_held_place(CLIF_T_ARGS, uint32_t i)
{
    if (clif_view(v, CLIF_T_COLUMNS + 12u) == 0u)
        return CLIF_T_NONE;
#if !RERAIL_TRUST_MAPPED
    if (clif_view(v, CLIF_T_STRIDE) > CLIF_T_F17_GROUP)
        return CLIF_T_NONE;
#endif
    uint64_t g = clif_f17_group(t, v, zc, i);
    uint32_t line = (uint32_t)(g >> 32), r = (uint32_t)g;
#if !RERAIL_TRUST_MAPPED
    if (r == CLIF_T_NONE)
        return 0u;
#endif
    uint32_t p = clif_f17_byte(t, v, zc, line, clif_f17_field(t, v, zc, CLIF_T_F17_PLACES) + r);
    if (p < CLIF_T_F17_STEP_SAME)
        return p;
    if (p == CLIF_T_F17_ESCAPE)
        return clif_f17_side(t, v, zc, CLIF_T_F17_SIDE_PLACES, i);
    uint32_t sb = clif_f17_byte(t, v, zc, line, clif_f17_field(t, v, zc, CLIF_T_F17_STEPS) + r);
    if (sb < CLIF_T_F17_STEP_SAME || sb == CLIF_T_F17_ESCAPE)
        return 0u;
    uint32_t back = sb - (CLIF_T_F17_STEP_SAME - 1u);
    if (back > r)
        return 0u;
    return clif_f17_cell(t, v, zc, line, r - back, CLIF_T_F17_PLACES, CLIF_T_F17_SIDE_PLACES, i - back) + (p - CLIF_T_F17_STEP_SAME);
}

// Its newline index is format 16's, as it is.
UKL_INLINE uint32_t clif_f17_line(CLIF_T_ARGS, uint32_t x) { return clif_f16_line(t, v, zc, x); }
UKL_INLINE uint32_t clif_f17_line_start(CLIF_T_ARGS, uint32_t k) { return clif_f16_line_start(t, v, zc, k); }
