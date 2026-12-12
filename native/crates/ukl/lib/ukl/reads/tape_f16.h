// ukl/reads/tape_f16.h: format 16's reads over the tape in place (decision 0576): `clif_f16_*`, format 16's body
// (`<ukl/body/tape_f16.h>`) read through the tape's one load, and the reads that walk the tape (a parent) or
// read its newline index, which a 16z tape holds in place too. Included by `<ukl/reads/tape.h>` and
// `<ukl/reads/tape_z.h>`.

#pragma once
#include <ukl/reads/tape_common.h>

// The body's helpers: the view where the kernel holds it, the bytes in place.
UKL_INLINE uint32_t clif_f16_view(CLIF_T_ARGS, uint32_t a) { return clif_view(v, a); }
UKL_INLINE uint64_t clif_f16_ld(CLIF_T_ARGS, uint32_t base, uint32_t off, uint32_t w) { return clif_t_ld(t, base, off, w); }

#define CLIF_16(name) clif_f16_##name
#define CLIF_16_ARGS CLIF_T_ARGS
#define CLIF_16_PASS t, v, zc
// The side read, the rare case (`UKL_RARE`: a call, but on OpenCL, ukl/backend.h). On the CPU's vector path it is
// inlined, the lanes' own: a wide array's escapes are as many as its nodes past the array's width (a list of 100,000
// numbers' slots), not few lanes' (decision 0739's scalar calls, a lane at a time, cost the label passes' parents 1%).
#if defined(UKL_VEC)
#define CLIF_16_RARE UKL_INLINE
#else
#define CLIF_16_RARE UKL_RARE
#endif
#include <ukl/body/tape_f16.h>

// A parent walk's first step from node `i` (`CLIF_T_NONE` at the root): the parent, or (`CLIF_T_LINK` set) the node
// `j` the walk goes on from, a previous sibling's: the node before is the parent (an inner node), or a leaf naming the
// previous sibling or, every K-th sibling, the parent. A walk's only state is its node, so `i`'s parent is `j`'s, and
// `j` is before `i`; a step that would not move back (a slot no tape's) ends the walk.
#define CLIF_T_LINK (((uint64_t)1) << 32)
UKL_INLINE uint64_t clif_f16_parent_step(CLIF_T_ARGS, uint32_t i)
{
    if (i == 0u)
        return CLIF_T_NONE;
    uint32_t before = i - 1u;
    uint64_t s = clif_f16_slot(t, v, zc, before);
    if ((s & 1u) == 0u)
        return before;
    uint32_t step = (uint32_t)(s >> 2);
    if (step - 1u >= i)
        return CLIF_T_NONE;
    uint32_t j = i - step;
    if ((s & 2u) != 0u)
        return j;
    if (j == 0u)
        return CLIF_T_NONE;
    return CLIF_T_LINK | j;
}

// The node's parent, or NONE at the root: its walk's steps, each to a node before the last (at most K - 1 siblings;
// bounded to K hops to prevent quadratic work on corrupted tapes).
UKL_INLINE uint32_t clif_f16_parent(CLIF_T_ARGS, uint32_t i)
{
    uint64_t r = clif_f16_parent_step(t, v, zc, i);
    uint32_t hops = 0u;
    while ((r & CLIF_T_LINK) != 0u) {
        if (hops >= CLIF_T_K)
            return CLIF_T_NONE;
        hops += 1u;
        r = clif_f16_parent_step(t, v, zc, (uint32_t)r);
    }
    return (uint32_t)r;
}

// ---- the newline index (`rerail_tape_format::newlines`) ---------------------------------------------------------------

// The index's u32 field `k` (0 the newlines' count, 1 the low parts' width, 2 and 3 the zero and one samples' counts,
// 4 the high bits' words).
UKL_INLINE uint32_t clif_f16_lines_field(CLIF_T_ARGS, uint32_t k) { return (uint32_t)clif_t_ld(t, clif_view(v, CLIF_T_LINES), 4u * k, 4u); }

// Where the index's part at `offset` bytes past its first fields lies.
UKL_INLINE uint32_t clif_f16_lines_part(CLIF_T_ARGS, uint32_t offset) { return clif_view(v, CLIF_T_LINES) + offset + CLIF_T_LINES_HEAD; }

// Newline `i`'s low part (`l` bits).
UKL_INLINE uint64_t clif_f16_line_low(CLIF_T_ARGS, uint32_t i, uint32_t l)
{
    uint32_t before = (clif_f16_lines_field(t, v, zc, 2u) + clif_f16_lines_field(t, v, zc, 3u) + clif_f16_lines_field(t, v, zc, 4u)) * 8u;
    uint64_t bit = (uint64_t)i * (uint64_t)l;
    uint64_t word = clif_t_ld(t, clif_f16_lines_part(t, v, zc, before), (uint32_t)(bit >> 3), 8u);
    return (word >> (bit & 7u)) & (((uint64_t)1 << (l & 63u)) - 1u);
}

// The position in the index's high bits of its `j`-th one (`ones` 1) or zero (0): from the sample before it, a word
// at a time. Within the index's words: past them (a `j` it does not hold, a line past the last) the position past its
// last word. Unbounded, a word of none was a step of zero, and past the index lies the rest of the slab, zeroed: a
// select there walked it all (2026-11-20, a GPU held; decision 0463).
UKL_INLINE uint32_t clif_f16_line_select(CLIF_T_ARGS, uint32_t ones, uint32_t j)
{
#if !RERAIL_TRUST_MAPPED
    uint64_t tlen = (uint64_t)clif_view(v, CLIF_T_TAPE_LEN);
    uint64_t lbase = (uint64_t)clif_view(v, CLIF_T_LINES);
    if (tlen != 0ul && lbase + (uint64_t)CLIF_T_LINES_HEAD > tlen)
        return 0u;
#endif
    uint32_t zs = clif_f16_lines_field(t, v, zc, 2u);
    uint32_t os = clif_f16_lines_field(t, v, zc, 3u);
    uint32_t words = clif_f16_lines_field(t, v, zc, 4u);
#if !RERAIL_TRUST_MAPPED
    if (tlen != 0ul) {
        uint64_t avail = tlen - (lbase + (uint64_t)CLIF_T_LINES_HEAD);
        uint64_t need = ((uint64_t)zs + (uint64_t)os + (uint64_t)words) * 8ul;
        if (need > avail)
            return 0u;
    }
#endif
    uint32_t idx = j >> CLIF_T_LINES_SAMPLE_SHIFT;
    uint32_t limit = ones != 0u ? os : zs;
    if (idx >= limit)
        return words * 64u;
    uint32_t sample = clif_f16_lines_part(t, v, zc, (ones != 0u ? zs * 8u : 0u) + idx * 8u);
    uint32_t w = (uint32_t)clif_t_ld(t, sample, 0u, 4u);
    uint32_t before = (uint32_t)clif_t_ld(t, sample, 4u, 4u);
    if (before > j)
        return words * 64u;
    uint32_t high = clif_f16_lines_part(t, v, zc, (zs + os) * 8u);
    for (;;) {
        if (w >= words)
            return words * 64u;
        uint64_t word = clif_t_ld(t, high, w * 8u, 8u);
        uint64_t x = ones != 0u ? word : ~word;
        uint32_t through = before + ukl_popcount64(x);
        if (through > j)
            return w * 64u + clif_t_select_in_word(x, j - before);
        w += 1u;
        before = through;
    }
}

// Maximum newline count whose `l`-bit low part + 8-byte window fits inside `tape_len` (hoisted outside binary search).
UKL_INLINE uint32_t clif_f16_line_low_bound(CLIF_T_ARGS, uint32_t m, uint32_t l)
{
#if !RERAIL_TRUST_MAPPED
    uint64_t tlen = (uint64_t)clif_view(v, CLIF_T_TAPE_LEN);
    if (tlen != 0ul) {
        uint64_t lbase = (uint64_t)clif_view(v, CLIF_T_LINES);
        if (lbase + (uint64_t)CLIF_T_LINES_HEAD > tlen)
            return 0u;
        uint64_t avail = tlen - (lbase + (uint64_t)CLIF_T_LINES_HEAD);
        uint64_t before = ((uint64_t)clif_f16_lines_field(t, v, zc, 2u) + (uint64_t)clif_f16_lines_field(t, v, zc, 3u) + (uint64_t)clif_f16_lines_field(t, v, zc, 4u)) * 8ul;
        if (before + 8ul > avail)
            return 0u;
        if (l == 0u)
            return m;
        uint64_t max_m = ((avail - before - 8ul) * 8ul) / (uint64_t)l;
        return max_m < (uint64_t)m ? (uint32_t)max_m : m;
    }
#endif
    return m;
}

// The line byte `x` lies in (from 0): the newlines before it, by the index (the zeros before and after its bucket,
// then a search of the bucket's low parts).
UKL_INLINE uint32_t clif_f16_line(CLIF_T_ARGS, uint32_t x)
{
#if !RERAIL_TRUST_MAPPED
    uint64_t tlen = (uint64_t)clif_view(v, CLIF_T_TAPE_LEN);
    if (tlen != 0ul && (uint64_t)clif_view(v, CLIF_T_LINES) + (uint64_t)CLIF_T_LINES_HEAD > tlen)
        return 0u;
#endif
    uint32_t m = clif_f16_lines_field(t, v, zc, 0u);
    if (m == 0u)
        return 0u;
    uint32_t l = clif_f16_lines_field(t, v, zc, 1u);
    if (l >= 32u)
        return 0u;
    uint32_t m_ok = clif_f16_line_low_bound(t, v, zc, m, l);
    uint32_t h = x >> l;
    uint64_t xl = x & ((1u << l) - 1u);
    uint32_t p0 = h == 0u ? 0u : clif_f16_line_select(t, v, zc, 0u, h - 1u);
    uint32_t lo = h == 0u ? 0u : (p0 > h - 1u ? ukl_min(p0 - (h - 1u), m_ok) : 0u);
    uint32_t p1 = clif_f16_line_select(t, v, zc, 0u, h);
    uint32_t hi = p1 > h ? ukl_min(p1 - h, m_ok) : 0u;
    // The bucket's first newline whose low part is at or past `x`'s.
    while (lo < hi) {
        uint32_t middle = lo + ((hi - lo) >> 1);
        if (clif_f16_line_low(t, v, zc, middle, l) < xl)
            lo = middle + 1u;
        else
            hi = middle;
    }
    return lo;
}

// Line `k`'s first byte: 0 for the first; else one past newline `k - 1` (its bucket, from its one's position, and
// its low part).
UKL_INLINE uint32_t clif_f16_line_start(CLIF_T_ARGS, uint32_t k)
{
    if (k == 0u)
        return 0u;
#if !RERAIL_TRUST_MAPPED
    uint64_t tlen = (uint64_t)clif_view(v, CLIF_T_TAPE_LEN);
    if (tlen != 0ul && (uint64_t)clif_view(v, CLIF_T_LINES) + (uint64_t)CLIF_T_LINES_HEAD > tlen)
        return clif_view(v, CLIF_T_SOURCE_LEN);
#endif
    uint32_t m = clif_f16_lines_field(t, v, zc, 0u);
    uint32_t l = clif_f16_lines_field(t, v, zc, 1u);
    if (k > m || l >= 32u || k > clif_f16_line_low_bound(t, v, zc, m, l))
        return clif_view(v, CLIF_T_SOURCE_LEN);
    uint32_t i = k - 1u;
    uint32_t p = clif_f16_line_select(t, v, zc, 1u, i);
    uint32_t bucket = p > i ? p - i : 0u;
    return ((bucket << l) | (uint32_t)clif_f16_line_low(t, v, zc, i, l)) + 1u;
}
