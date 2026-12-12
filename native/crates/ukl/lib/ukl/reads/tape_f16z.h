// ukl/reads/tape_f16z.h: 16z's reads (decisions 0353 step 4b, 0576): `clif_f16z_*`. A 16z tape is format 16 cut into
// blocks of Z_BLOCK nodes, each compressed; a read finds its node's block decoded in its batch's rolling cache
// (`rerail_clif::view::cache`, passed by its first byte), decoding it into the cache on a miss, and reads it there with format 16's body
// (`clif_f16b_*`, `<ukl/body/tape_f16.h>` over the entry). Included by `<ukl/reads/tape_z.h>` only.
//
// One helper finds a block (`clif_z_block`), and one check says whether a read stands (`clif_z_kept`): the public
// reads' macro (`<ukl/body/tape_read.h>`) makes it once per read. The cache's protocol below is the cache's own.

#pragma once
#include <ukl/reads/tape_common.h>
#include <ukl/reads/tape_f16.h>
#include <ukl/msg.h>

// ---- the rolling cache (`view::cache`) ----------------------------------------------------------------------------

// The u64 of the view's two u32s at `a`, the low first.
UKL_INLINE uint64_t clif_t_wide(CLIF_VIEW_SPACE const uint32_t* v, uint32_t a) { return (uint64_t)clif_view(v, a) | ((uint64_t)clif_view(v, a + 4u) << 32); }

// The cache is its batch's (decision 0749): a read is passed its first byte (`zc`), and every word and entry of it is an
// offset from there. A block's key: the tape's id (`side[2..4]`) above the block.
UKL_INLINE uint64_t clif_tz_key(CLIF_VIEW_SPACE const uint32_t* v, uint32_t block) { return (clif_t_wide(v, CLIF_T_SIDE + 8u) << 22) | (uint64_t)block; }

// A cache's u32 word at `a`, read and written by any thread.
UKL_INLINE uint32_t clif_tc_load(UKL_GLOBAL const uint8_t* zc, uint64_t a) { return ukl_atomic_load_at(zc, a); }
// A word read where a stale copy would break the cache's protocol, or read again by a wait: a poll (decision 0540;
// on Apple's GPUs a relaxed load may keep reading the core's copy, Q123). A lookup's first turn reads by loads: a
// stale word there is caught by a compare-and-swap or a stamp, or makes a wait whose turns poll.
UKL_INLINE uint32_t clif_tc_poll(UKL_GLOBAL const uint8_t* zc, uint64_t a) { return ukl_atomic_poll_at(zc, a); }
UKL_INLINE uint32_t clif_tc_read(UKL_GLOBAL const uint8_t* zc, uint64_t a, uint32_t fresh) { return fresh != 0u ? clif_tc_poll(zc, a) : clif_tc_load(zc, a); }
UKL_INLINE void clif_tc_store(UKL_GLOBAL const uint8_t* zc, uint64_t a, uint32_t x) { ukl_atomic_store_at(zc, a, x); }
UKL_INLINE uint32_t clif_tc_add(UKL_GLOBAL const uint8_t* zc, uint64_t a, uint32_t x) { return ukl_atomic_add_at(zc, a, x); }
UKL_INLINE uint32_t clif_tc_cas(UKL_GLOBAL const uint8_t* zc, uint64_t a, uint32_t e, uint32_t n) { return ukl_atomic_cas_at(zc, a, e, n); }

// The cache's protocol where plain data is shared between groups within a dispatch (`<ukl/msg.h>`'s `UKL_SHARE`): its
// fences order each entry's bytes against the words that publish it, and it turns when its head is full.
//
// Where it is not (WebGPU), its own: within a dispatch it never turns, and an entry is read only by the invocation that
// filled it, or, once the dispatch's turn (`clif_tc_turn`, the system's step between dispatches) has published it, by
// any. Until then its completion word holds its filler's mark (`clif_tc_mine`: the writing bit and the invocation), a
// claim of another's is passed over, never waited for, and a miss decodes into an entry of its own. A generation is
// cleared only at a turn, so an entry published is not written again while any dispatch reads it, and the dispatch's
// end orders every write before the next's reads. No fence is needed, and none is made (`clif_tc_fence`).
#if UKL_SHARE
UKL_INLINE void clif_tc_fence() { ukl_share_fence(); }
#else
UKL_INLINE void clif_tc_fence() {}
UKL_INLINE uint32_t clif_tc_mine() { return CLIF_T_C_WRITING | ukl_invocation(); }
// The base of the head's probes of this invocation's own entries, past the key's (`h`). Every invocation that misses
// a block in a dispatch decodes it into an entry of its own; the first takes a slot of the key's probes, which the
// turn publishes, the rest slots of their own probes, where their own lookups find them.
UKL_INLINE uint32_t clif_tc_own(uint32_t h) { return h + (ukl_invocation() + 1u) * 0x9E3779B9u; }
#endif

// An entry's completion word while it is filled at `epoch`, and once it is filled.
UKL_INLINE uint32_t clif_tc_filling(uint32_t epoch)
{
#if UKL_SHARE
    return epoch | CLIF_T_C_WRITING;
#else
    (void)epoch;
    return clif_tc_mine();
#endif
}
UKL_INLINE uint32_t clif_tc_filled(uint32_t epoch)
{
#if UKL_SHARE
    return epoch;
#else
    (void)epoch;
    return clif_tc_mine();
#endif
}

// A generation's writers counted (`d`: 1 or ~0u), where it may be cleared within a dispatch: where data is shared.
UKL_INLINE void clif_tc_writers(UKL_GLOBAL const uint8_t* zc, uint64_t gen, uint32_t d)
{
#if UKL_SHARE
    clif_tc_add(zc, gen + CLIF_T_G_WRITERS, d);
#else
    (void)zc;
    (void)gen;
    (void)d;
#endif
}

// A slot of the head's index written: where data is not shared within a dispatch, only where the entry has one
// (`indexed`: a miss whose probes were all taken has an entry with none, `clif_tc_take`).
UKL_INLINE void clif_tc_index(UKL_GLOBAL const uint8_t* zc, uint64_t slot, uint32_t x, uint32_t indexed)
{
#if UKL_SHARE
    (void)indexed;
    clif_tc_store(zc, slot, x);
#else
    if (indexed != 0u)
        clif_tc_store(zc, slot, x);
#endif
}

// The cache's dead entry: what a read with no entry of its own reads (its zeros).
UKL_INLINE uint64_t clif_tc_dead(UKL_GLOBAL const uint8_t* zc) { return clif_tc_load(zc, CLIF_T_C_DEAD); }

// A lookup of slot hash `h`'s count at `a`, where it is one of the sampled (`view::cache::SAMPLE`).
UKL_INLINE void clif_tc_sample(UKL_GLOBAL const uint8_t* zc, uint32_t h, uint32_t a)
{
    if ((h & CLIF_T_C_SAMPLE) == 0u)
        clif_tc_add(zc, a, 1u);
}

// A sampled lookup's hit on a complete entry of the generation stamped `stamp`: carried where it is older than the
// batch's first.
UKL_INLINE void clif_tc_hit(UKL_GLOBAL const uint8_t* zc, uint32_t h, uint32_t stamp)
{
    if ((h & CLIF_T_C_SAMPLE) == 0u) {
        clif_tc_add(zc, CLIF_T_C_HITS, 1u);
        if (stamp < clif_tc_load(zc, CLIF_T_C_FIRST))
            clif_tc_add(zc, CLIF_T_C_CARRIED, 1u);
    }
}

// A miss's entry of `size` bytes taken: a block decoded, its bytes added to a u64 over two words.
UKL_INLINE void clif_tc_decoded(UKL_GLOBAL const uint8_t* zc, uint32_t size)
{
    clif_tc_add(zc, CLIF_T_C_MISSES, 1u);
    uint32_t low = clif_tc_add(zc, CLIF_T_C_BYTES, size);
    if (low + size < low)
        clif_tc_add(zc, CLIF_T_C_BYTES + 4u, 1u);
}

// A key's slot, the high bits of a multiplicative hash; its tag in a slot, 16 bits of a second hash, never 0, so a
// pending slot (no entry yet) is not empty. The reads' (`reads::cache_lookup`) and the host's (`view::cache`) alike.
UKL_INLINE uint32_t clif_tc_hash(uint64_t key) { return (uint32_t)((key * 0x9E3779B97F4A7C15ul) >> 32); }
UKL_INLINE uint32_t clif_tc_tag(uint64_t key) { return ((uint32_t)((key * 0xC2B2AE3D27D4EB4Ful) >> 48) | 1u) << CLIF_T_C_TAG_SHIFT; }

// A cache's shape, from its header.
typedef struct ClifTCache {
    uint32_t gens, max, slots, stride, first, entries;
} ClifTCache;

UKL_INLINE ClifTCache clif_tc_open(UKL_GLOBAL const uint8_t* zc)
{
    ClifTCache c;
    c.gens = clif_tc_load(zc, CLIF_T_C_GENS);
    c.max = clif_tc_load(zc, CLIF_T_C_MAX);
    c.slots = clif_tc_load(zc, CLIF_T_C_SLOTS);
    c.stride = clif_tc_load(zc, CLIF_T_C_GEN_STRIDE);
    c.first = clif_tc_load(zc, CLIF_T_C_FIRST_ENTRY);
    c.entries = clif_tc_load(zc, CLIF_T_C_ENTRIES);
    return c;
}

// The generation of epoch `e`.
UKL_INLINE uint64_t clif_tc_gen(ClifTCache c, uint32_t e) { return CLIF_T_C_HEAD + (uint64_t)((e % c.gens) * c.stride); }

// Where entry `n` of a generation's index's offsets is written, and the entry.
UKL_INLINE uint64_t clif_tc_offset_at(ClifTCache c, uint64_t gen, uint32_t n) { return gen + ((uint64_t)n << 2) + ((uint64_t)c.slots << 2) + CLIF_T_G_INDEX; }
UKL_INLINE uint64_t clif_tc_entry(UKL_GLOBAL const uint8_t* zc, ClifTCache c, uint64_t gen, uint32_t n)
{
    return gen + (uint64_t)clif_tc_load(zc, clif_tc_offset_at(c, gen, n)) + (uint64_t)c.first;
}

// Slot `p` of a key's probes in a generation's index (its hash `h`).
// The index is masked by the most slots too (`SLOTS_MAX`), so the compiler sees its offset bounded: on the M3 Max's
// GPU (G15; its code from macOS 15's compiler and from Xcode 26's alike), a compare-and-swap at an index masked only
// by the header's count did not act on the slot. Two threads both won one, and a load of the slot after found
// neither's tag (decision 0540).
UKL_INLINE uint64_t clif_tc_slot(ClifTCache c, uint64_t gen, uint32_t h, uint32_t p) { return gen + (uint64_t)(((h + p) & (c.slots - 1u) & (CLIF_T_C_SLOTS_MAX - 1u)) * 4u) + CLIF_T_G_INDEX; }

// Generation `gen` (unstamped) cleared and stamped `stamp` as a spare, when no writer is in it: one thread clears it
// (its stamp's compare-and-swap from 0 to CLEARING). With a writer still in it, it stays unstamped, and a later full
// head clears it.
UKL_INLINE void clif_tc_clear(UKL_GLOBAL const uint8_t* zc, ClifTCache c, uint64_t gen, uint32_t stamp)
{
    if (clif_tc_poll(zc, gen + CLIF_T_G_WRITERS) != 0u)
        return;
    if (clif_tc_cas(zc, gen + CLIF_T_G_STAMP, 0u, CLIF_T_C_CLEARING) != 0u)
        return;
    for (uint32_t j = 0u; j < c.slots; j++)
        clif_tc_store(zc, gen + (uint64_t)(j * 4u) + CLIF_T_G_INDEX, 0u);
    clif_tc_store(zc, gen + CLIF_T_G_USED, 0u);
    clif_tc_store(zc, gen + CLIF_T_G_BUMP, 0u);
    clif_tc_fence();
    clif_tc_store(zc, gen + CLIF_T_G_STAMP, stamp);
}

// The head full at `epoch`: the spare (cleared ahead, stamped `epoch + 1`) turned into the head by the thread whose
// compare-and-swap of the epoch wins, which then clears the next spare (the oldest live generation); a spare left
// uncleared (stamped 0: its writers were not done when its turn came) cleared now, if they are.
UKL_INLINE void clif_tc_full(UKL_GLOBAL const uint8_t* zc, ClifTCache c, uint32_t epoch)
{
#if !UKL_SHARE
    // Turned only between dispatches: the dispatch's turn asked to.
    (void)c;
    (void)epoch;
    clif_tc_store(zc, CLIF_T_C_TURN, 1u);
#else
    uint32_t next = epoch + 1u;
    uint64_t spare = clif_tc_gen(c, next);
    uint32_t ready = clif_tc_poll(zc, spare + CLIF_T_G_STAMP);
    if (ready != next) {
        if (ready == 0u)
            clif_tc_clear(zc, c, spare, next);
        return;
    }
    if (clif_tc_cas(zc, CLIF_T_C_EPOCH, epoch, next) != epoch)
        return;
    clif_tc_add(zc, CLIF_T_C_ROTATED, 1u);
    uint64_t gen = clif_tc_gen(c, epoch + 2u);
    clif_tc_store(zc, gen + CLIF_T_G_STAMP, 0u);
    clif_tc_fence();
    clif_tc_clear(zc, c, gen, epoch + 2u);
#endif
}

// `n` bytes from the tape's `s` to the entry's `d`: 8 a copy, then 4, 2 and 1, so no load passes `s + n` (the last
// block's literals end the tape).
UKL_INLINE void clif_tz_copy(UKL_GLOBAL const uint8_t* t, UKL_GLOBAL const uint8_t* zc, uint64_t s, uint64_t d, uint64_t n)
{
    uint64_t whole = n & ~(uint64_t)7;
    for (uint64_t k = 0u; k < whole; k += 8u)
        ukl_stc_u64(clif_written(zc), d + k, ukl_ld_u64(t, s + k));
    uint64_t k = whole;
    if ((n & 4u) != 0u) {
        ukl_stc_u32(clif_written(zc), d + k, ukl_ld_u32(t, s + k));
        k += 4u;
    }
    if ((n & 2u) != 0u) {
        ukl_stc_u16(clif_written(zc), d + k, ukl_ld_u16(t, s + k));
        k += 2u;
    }
    if ((n & 1u) != 0u)
        ukl_stc_u8(clif_written(zc), d + k, ukl_ld_u8(t, s + k));
}

// An LZ4 length of `nibble`: 15 is followed by bytes added to it, the last under 255; the source moved past them.
UKL_INLINE uint32_t clif_tz_length(UKL_GLOBAL const uint8_t* t, uint32_t nibble, UKL_PRIVATE uint64_t* s, uint64_t src_end)
{
    uint32_t n = nibble;
    if (n != 15u)
        return n;
    while (*s < src_end) {
        uint32_t byte = ukl_ld_u8(t, *s);
        n = (0xFFFFFFFFu - n < byte) ? 0xFFFFFFFFu : (n + byte);
        *s += 1u;
        if (byte != 255u)
            break;
    }
    return n;
}

// LZ4's block format decoded from `src..src_end` to `dst..dst_end` (decision 0353 step 4b): a sequence's literals,
// then its match 8 bytes a copy, an offset under 8 widened first as LZ4's reference decoder widens it (its copies may
// run 8 bytes past `dst_end`, into the entry's room). A sequence that would write past `dst_end` or read before
// `dst`, or literals past the source (a corrupt block), ends the decode. Where it ended in the destination.
UKL_INLINE uint64_t clif_tz_lz4(UKL_GLOBAL const uint8_t* t, UKL_GLOBAL const uint8_t* zc, uint64_t src, uint64_t src_end, uint64_t dst, uint64_t dst_end)
{
    uint64_t s = src, d = dst;
    while (s < src_end) {
        uint32_t token = ukl_ld_u8(t, s);
        s += 1u;
        uint64_t lit = clif_tz_length(t, token >> 4, &s, src_end);
        if (lit > dst_end - d || lit > src_end - s)
            return d;
        uint64_t d_lit = d + lit;
        clif_tz_copy(t, zc, s, d, lit);
        s += lit;
        // A match's two offset bytes, else the block's last literals ended it.
        if (src_end - s < 2ul)
            return d_lit;
        uint64_t off = ukl_ld_u16(t, s);
        s += 2u;
        uint64_t m = (uint64_t)clif_tz_length(t, token & 15u, &s, src_end) + 4ul;
        if (off == 0u || off > d_lit - dst || m > dst_end - d_lit)
            return d_lit;
        uint64_t d_end = d_lit + m;
        // The match's place and its source's in the output, as 32-bit offsets from its start (a block's output is
        // far under 4 GB), each address its start plus one of them. On the M3 Max's GPU (G15) an address of the
        // output's place less the zero-extended 16-bit offset was folded as that place plus the offset's 16-bit
        // negation, a byte 2^16 past the source: every match read the entry's zeros (decision 0540).
        uint32_t at = (uint32_t)(d_lit - dst), from = at - (uint32_t)off, end = (uint32_t)(d_end - dst);
        if (off < 8u) {
            // Its first 8 bytes a byte at a time and a word, the source moved on to a multiple of the offset at
            // least 8 back (LZ4's `inc32table` and `dec64table`, a nibble each).
            for (uint32_t j = 0u; j < 4u; j++)
                ukl_stc_u8(clif_written(zc), dst + (at + j), ukl_ldc_u8(clif_coherent(zc), dst + (from + j)));
            uint32_t shift = (uint32_t)off * 4u;
            from += (0x44401210u >> shift) & 15u;
            ukl_stc_u32(clif_written(zc), dst + (at + 4u), ukl_ldc_u32(clif_coherent(zc), dst + from));
            from = from + 4u - ((0x76503444u >> shift) & 15u);
        } else {
            ukl_stc_u64(clif_written(zc), dst + at, ukl_ldc_u64(clif_coherent(zc), dst + from));
            from += 8u;
        }
        // The rest 8 bytes a copy, at least 8 back.
        for (uint32_t to = at + 8u; to < end; to += 8u, from += 8u)
            ukl_stc_u64(clif_written(zc), dst + to, ukl_ldc_u64(clif_coherent(zc), dst + from));
        d = d_end;
    }
    return d;
}

// Block `block` of the tape decoded into the cache entry `e` (`size` bytes) as a format 16 tape of one block
// (decision 0434 §3's stored form): each of its pieces (codes, slots, gaps, lengths) decoded where its view places
// it, the array's column then its side list's part (an LZ4 piece decoded, a raw one copied, a repeat as the piece it
// names), its checkpoints copied, each side list's one part's starts after them, and its view. Column `q` lies at
// `nb * C[q]` (`nb` its nodes), `C[q]` the least that clears the piece before and 16 bytes of room. Whether it fits
// the entry (1), else 0 and nothing written.
//
// The tape's view names its piece index (`columns[0]`: the pieces' starts in the payload, then their lengths, then
// their kinds, a byte each), its side lists' part starts (`columns[1]`), its checkpoints (`columns[2]`) and its
// payload (`stride`).
UKL_INLINE uint32_t clif_tz_decode(CLIF_T_ARGS, uint32_t block, uint64_t e, uint64_t size)
{
    uint32_t nodes = clif_view(v, CLIF_T_NODES);
    uint32_t nb = ukl_min(nodes - (block << 10), CLIF_T_Z_BLOCK);
    uint32_t blocks = (nodes + (CLIF_T_Z_BLOCK - 1u)) >> 10;
    // Each side list's part of the block: from its start to the next's (list `q`'s starts at `4 * q * (blocks + 1)`),
    // never past it.
    uint32_t parts = clif_view(v, CLIF_T_COLUMNS + 4u);
    uint32_t side[4];
    for (uint32_t q = 0u; q < 4u; q++) {
        uint32_t at = ((blocks + 1u) * q + block) * 4u;
        uint32_t from = (uint32_t)clif_t_ld(t, parts, at, 4u);
        side[q] = ukl_max((uint32_t)clif_t_ld(t, parts, at + 4u, 4u), from) - from;
    }
    // The columns' places: column `q` holds `nb * w[q]` bytes, its side part after it, then 16 bytes of room.
    // Widen layout arithmetic to uint64_t so corrupted side lengths cannot wrap uint32_t and bypass the slot-size check.
    if (nb == 0u)
        return 0u;
    uint32_t widths = clif_view(v, CLIF_T_WIDTHS);
    uint32_t cw = (widths >> 12) & 15u;
    uint64_t nb64 = (uint64_t)nb;
    uint64_t c64[5], ends64[4];
    c64[0] = 0ul;
    for (uint32_t q = 0u; q < 4u; q++) {
        uint64_t w = (uint64_t)(q == 0u ? 1u : (widths >> (4u * (q - 1u))) & 15u);
        ends64[q] = nb64 * c64[q] + nb64 * w;
        uint64_t next = ends64[q] + (uint64_t)side[q] + 16ul;
        if (next > size)
            return 0u;
        c64[q + 1u] = (next + nb64 - 1ul) / nb64;
    }
    uint64_t ckpt_at64 = nb64 * c64[4];
    uint64_t ckpt_len64 = (uint64_t)(((nb + CLIF_T_K - 1u) >> 3) * cw);
    uint64_t parts_at64 = (ckpt_at64 + ckpt_len64 + 16ul + 7ul) & ~(uint64_t)7ul;
    if (parts_at64 + 40ul + CLIF_T_SLOT_BYTES + CLIF_T_SLACK > size)
        return 0u;
    uint32_t c[5], ends[4];
    for (uint32_t q = 0u; q < 5u; q++)
        c[q] = (uint32_t)c64[q];
    for (uint32_t q = 0u; q < 4u; q++)
        ends[q] = (uint32_t)ends64[q];
    uint32_t ckpt_at = (uint32_t)ckpt_at64;
    uint32_t ckpt_len = (uint32_t)ckpt_len64;
    uint32_t parts_at = (uint32_t)parts_at64;
    uint64_t dst = e + CLIF_T_SLOT_BYTES;
    // The block's view: its nodes, format 16's, its columns' places, its side parts, the tape's widths and choices.
    uint64_t view = e + CLIF_T_SLOT_VIEW;
    ukl_stc_u32(clif_written(zc), view + CLIF_T_NODES, nb);
    ukl_stc_u32(clif_written(zc), view + CLIF_T_FORMAT, 16u);
    ukl_stc_u32(clif_written(zc), view + CLIF_T_WIDTHS, widths);
    ukl_stc_u32(clif_written(zc), view + CLIF_T_CUT, clif_view(v, CLIF_T_CUT));
    ukl_stc_u32(clif_written(zc), view + CLIF_T_PER, clif_view(v, CLIF_T_PER));
    ukl_stc_u32(clif_written(zc), view + CLIF_T_SOURCE_LEN, clif_view(v, CLIF_T_SOURCE_LEN));
    ukl_stc_u32(clif_written(zc), view + CLIF_T_STRIDE, 0u);
    ukl_stc_u32(clif_written(zc), view + CLIF_T_TAPE_LEN, (uint32_t)(size - CLIF_T_SLOT_BYTES));
    for (uint32_t k = 0u; k < 5u; k++)
        ukl_stc_u32(clif_written(zc), view + CLIF_T_COLUMNS + 4u * k, c[k]);
    // Each side list's one part: its start (0) and its end.
    uint64_t parts_end = dst + parts_at;
    for (uint32_t q = 0u; q < 4u; q++) {
        ukl_stc_u32(clif_written(zc), view + CLIF_T_SIDE + 4u * q, ends[q]);
        ukl_stc_u32(clif_written(zc), view + CLIF_T_PARTS + 4u * q, parts_at + 8u * q);
        ukl_stc_u32(clif_written(zc), parts_end + 8u * q, 0u);
        ukl_stc_u32(clif_written(zc), parts_end + 8u * q + 4u, side[q]);
    }
    // Its checkpoints, raw where the tape stores them (Z_BLOCK / K a block, `cw` bytes each).
#if !RERAIL_TRUST_MAPPED
    uint64_t tlen = (uint64_t)clif_view(v, CLIF_T_TAPE_LEN);
#endif
    uint64_t checkpoints = (uint64_t)clif_view(v, CLIF_T_COLUMNS + 8u)
        + (uint64_t)block * (uint64_t)(CLIF_T_Z_BLOCK / CLIF_T_K) * (uint64_t)cw;
#if !RERAIL_TRUST_MAPPED
    if (tlen != 0ul && checkpoints + (uint64_t)ckpt_len > tlen)
        return 0u;
#endif
    clif_tz_copy(t, zc, checkpoints, dst + ckpt_at, ckpt_len);
    // Its pieces, one a turn: the piece index's start, length and kind (a repeat's, the piece it names, if the
    // tape has it: else itself, read raw).
    uint64_t pieces64 = (uint64_t)blocks * (uint64_t)CLIF_T_Z_PIECES;
    uint32_t starts = clif_view(v, CLIF_T_COLUMNS);
#if !RERAIL_TRUST_MAPPED
    if (tlen != 0ul && (uint64_t)starts + pieces64 * 9ul > tlen)
        return 0u;
#endif
    uint32_t pieces = (uint32_t)pieces64;
    uint32_t lens = starts + pieces * 4u;
    uint32_t kinds = lens + pieces * 4u;
    uint32_t payload = clif_view(v, CLIF_T_STRIDE);
    for (uint32_t q = 0u; q < CLIF_T_Z_PIECES; q++) {
        uint32_t j = block * CLIF_T_Z_PIECES + q;
        uint32_t raw_kind = (uint32_t)clif_t_ld(t, kinds, j, 1u);
        uint32_t k = j;
        if (raw_kind == CLIF_T_REPEAT) {
            uint32_t s0 = (uint32_t)clif_t_ld(t, starts, j * 4u, 4u);
#if !RERAIL_TRUST_MAPPED
            if (tlen == 0ul || (uint64_t)payload + (uint64_t)s0 + 4ul <= tlen) {
                uint32_t named = (uint32_t)clif_t_ld(t, payload, s0, 4u);
                if (named < pieces)
                    k = named;
            }
#else
            uint32_t named = (uint32_t)clif_t_ld(t, payload, s0, 4u);
            if (named < pieces)
                k = named;
#endif
        }
        uint32_t kind = (uint32_t)clif_t_ld(t, kinds, k, 1u);
        uint32_t start = (uint32_t)clif_t_ld(t, starts, k * 4u, 4u);
        uint64_t len = (uint32_t)clif_t_ld(t, lens, k * 4u, 4u);
        uint64_t src = (uint64_t)payload + (uint64_t)start;
        // Where it decodes: its column to its side part's end.
        uint64_t to = dst + (uint64_t)(nb * c[q]);
        uint64_t to_end = dst + (uint64_t)(ends[q] + side[q]);
#if !RERAIL_TRUST_MAPPED
        if (tlen != 0ul && src + len > tlen) {
            for (uint64_t z_at = to; z_at < to_end; z_at++)
                ukl_stc_u8(clif_written(zc), z_at, 0u);
            continue;
        }
#endif
        if (kind == CLIF_T_LZ4)
            clif_tz_lz4(t, zc, src, src + len, to, to_end);
        else
            clif_tz_copy(t, zc, src, to, ukl_min(len, to_end - to));
    }
    return 1u;
}

// The payload of entry `from` (`len` bytes) copied into the entry `e` a word at a time, and whether `from` was still
// complete at `stamp` after (a hit in the oldest generation, promoted into the head).
UKL_INLINE uint32_t clif_tc_copy(UKL_GLOBAL const uint8_t* zc, uint64_t from, uint32_t stamp, uint64_t e, uint32_t len)
{
    for (uint64_t at = CLIF_T_E_PAYLOAD; at < (uint64_t)len; at += 8u)
        ukl_stc_u64(clif_written(zc), e + at, ukl_ldc_u64(clif_coherent(zc), from + at));
    clif_tc_fence();
    return clif_tc_poll(zc, from + CLIF_T_E_READY) == stamp ? 1u : 0u;
}

// An entry of `size` bytes of the head at `epoch` taken for `key` from the head's arena, filled, completed and
// indexed: its address, or 0 where there was none (the head full, its index or its arena; the payload too large).
// It is filled with block `block` decoded, or with entry `from`'s payload (a promotion: `from` not 0).
//
// Its slot in the head's index is claimed first, pending (its tag, no entry yet), so a thread that misses the same
// block at once finds it and waits rather than taking an entry too (`own` 0: it takes nothing). A lookup whose wait
// ran out takes an entry of its own (`own` 1): the first free slot past every slot of the key's. A writer counts
// itself in its generation
// (WRITERS) from before it takes an entry to its completion, and checks the generation is still its epoch's after: a
// generation is cleared only with no writer in it, so no write of an older epoch's lands in an entry of a newer one.
//
// One way out, every step after the claim under `won`: the lanes of a SIMD group that miss one block at once all
// take, one claims it and the rest find it claimed, and all leave together, after the claimant's decode, within the
// lookup's turn (`clif_tc_get`: why a wait is a turn).
// Called apart (`UKL_COLD`): a miss is the rare way, and its decode the largest code of the reads.
UKL_COLD uint64_t clif_tc_take(CLIF_T_ARGS, ClifTCache c, uint32_t epoch, uint64_t key, uint32_t h, uint32_t tag, uint32_t size, uint32_t block, uint64_t from, uint32_t from_stamp, uint32_t own)
{
    uint64_t head = clif_tc_gen(c, epoch);
    uint64_t slot = 0u, e = 0u;
    uint32_t won = 0u, full = 0u;
    // The claim: the first free slot of the key's probes. A slot of the same block already, unless `own`: none (the
    // lookup, tried again, finds it). No slot free: the head full.
    if (clif_tc_load(zc, head + CLIF_T_G_STAMP) == epoch) {
        uint32_t looking = 1u;
#if UKL_SHARE
        uint32_t base = h;
#else
        // A miss that finds the key's probes holding another's claim goes on in its own window (`clif_tc_own`).
        uint32_t base = h, win = 0u;
#endif
        for (uint32_t p = 0u; looking != 0u && p < CLIF_T_C_PROBES; p++) {
            slot = clif_tc_slot(c, head, base, p);
            uint32_t was = clif_tc_cas(zc, slot, 0u, tag);
            if (was == 0u) {
                won = 1u;
                looking = 0u;
#if !UKL_SHARE
            } else if (own != 0u && win == 0u && (was & ~CLIF_T_C_NUMBER) == tag) {
                win = 1u;
                base = clif_tc_own(h);
                p = ~0u;
#endif
            } else if (own == 0u && (was & ~CLIF_T_C_NUMBER) == tag) {
                uint32_t number = was & CLIF_T_C_NUMBER;
#if UKL_SHARE
                // A numbered slot fenced before its entry is read, as the lookup's.
                if (number != 0u) clif_tc_fence();
#endif
                if (number == 0u || ukl_ldc_u64(clif_coherent(zc), clif_tc_entry(zc, c, head, number - 1u) + CLIF_T_E_KEY) == key)
                    looking = 0u;
            }
        }
        full = looking;
    }
#if UKL_SHARE
    uint32_t indexed = 1u;
#else
    // A miss (`own`) whose probes, the key's and its own, were all taken: an entry still, unindexed, which only this
    // lookup reads and the turn never publishes. Only the head's entries or arena run out make it full.
    uint32_t indexed = won;
    if (full != 0u && own != 0u) {
        won = 1u;
        full = 0u;
    }
#endif
    // The claimant counted a writer of the head, the head checked still its epoch's. (Where data is not shared
    // within a dispatch, no generation is cleared in it: no writer is counted.)
#if UKL_SHARE
    if (won != 0u) {
        clif_tc_add(zc, head + CLIF_T_G_WRITERS, 1u);
        clif_tc_fence();
        if (clif_tc_poll(zc, head + CLIF_T_G_STAMP) != epoch) {
            clif_tc_store(zc, slot, 0u);
            clif_tc_add(zc, head + CLIF_T_G_WRITERS, ~0u);
            won = 0u;
        }
    }
#endif
    // An entry's number, then its bytes, rounded to the arena's alignment: past either's end, the slot given back and
    // the head full.
    uint32_t n = 0u, at = 0u;
    if (won != 0u) {
        n = clif_tc_add(zc, head + CLIF_T_G_USED, 1u);
        uint32_t room = 0u;
        if (n < c.entries) {
            uint32_t rounded = (size + (CLIF_T_C_ALIGN - 1u)) & ~(CLIF_T_C_ALIGN - 1u);
            at = clif_tc_add(zc, head + CLIF_T_G_BUMP, rounded);
            room = (uint64_t)at + (uint64_t)rounded <= (uint64_t)(c.stride - c.first) ? 1u : 0u;
        }
        if (room == 0u) {
            clif_tc_index(zc, slot, 0u, indexed);
            clif_tc_writers(zc, head, ~0u);
            won = 0u;
            full = 1u;
        }
    }
    // Its offset under its number, its completion marked as being written and its bytes, its key (a fence after),
    // then its number in the slot, so a waiter finds it being written; then its payload and (a fence after it) its
    // completion, or (too large for an entry) the entry given back.
    if (won != 0u) {
        clif_tc_store(zc, clif_tc_offset_at(c, head, n), at);
        uint64_t entry = clif_tc_entry(zc, c, head, n);
        clif_tc_store(zc, entry + CLIF_T_E_READY, clif_tc_filling(epoch));
        clif_tc_store(zc, entry + CLIF_T_E_LEN, size);
        clif_tc_fence();
        ukl_stc_u64(clif_written(zc), entry + CLIF_T_E_KEY, key);
        clif_tc_fence();
        clif_tc_index(zc, slot, tag | (n + 1u), indexed);
        uint32_t fits = from != 0u ? clif_tc_copy(zc, from, from_stamp, entry, size) : clif_tz_decode(t, v, zc, block, entry, (uint64_t)size);
        clif_tc_fence();
        if (fits != 0u) {
            clif_tc_store(zc, entry + CLIF_T_E_READY, clif_tc_filled(epoch));
            clif_tc_fence();
            e = entry;
        } else {
            // Not filled (too large for its entry, or a promotion whose source turned under its copy): the entry
            // given back, its slot no key's (its number, no tag: every tag has bit 16), so it neither stops a probe
            // nor blocks the next claim of the block. With the key's tag left in it, every lookup of the block in
            // this epoch found it neither complete nor pending, and its take found the block's slot taken: TRIES
            // tries, and a failure (on the Mac mini's Metal, 897,947 lookups of a turning cache, decision 0540).
            clif_tc_store(zc, entry + CLIF_T_E_READY, 0u);
            clif_tc_fence();
            clif_tc_index(zc, slot, n + 1u, indexed);
            clif_tc_fence();
        }
        clif_tc_writers(zc, head, ~0u);
    }
    if (full != 0u)
        clif_tc_full(zc, c, epoch);
    return e;
}


// The key's entry in generation `gen` (stamped `stamp`), by its probes: found complete (`*e`); else, if some slot
// of its probes holds it being written by another thread (claimed with no entry yet, or its entry not complete),
// pending; else not here (an empty slot, or every probe, ends the generation). A key may have two entries (a
// lookup's wait for one ran out: `clif_tc_get`), so a pending one does not end the probes: a complete one may lie
// past it. A probe never waits: the lookup waits, a turn at a time.
UKL_INLINE uint32_t clif_tc_probe(UKL_GLOBAL const uint8_t* zc, ClifTCache c, uint64_t gen, uint32_t stamp, uint64_t key, uint32_t h, uint32_t tag, uint32_t fresh, UKL_PRIVATE uint64_t* e)
{
    uint32_t found = CLIF_T_C_NOT_HERE;
    uint32_t looking = 1u;
    for (uint32_t p = 0u; looking != 0u && p < CLIF_T_C_PROBES; p++) {
        uint32_t x = clif_tc_read(zc, clif_tc_slot(c, gen, h, p), fresh);
        // An empty slot ends the generation; another key's tag, on; the key's tag with no entry yet, pending.
        if (x == 0u) {
            looking = 0u;
        } else if ((x & ~CLIF_T_C_NUMBER) == tag) {
#if UKL_SHARE
            if ((x & CLIF_T_C_NUMBER) == 0u) {
                found = CLIF_T_C_PENDING;
            } else {
                // The number read, then its entry: the fence pairs the writer's before the number (48ce04a06b).
                clif_tc_fence();
                uint64_t entry = clif_tc_entry(zc, c, gen, (x & CLIF_T_C_NUMBER) - 1u);
                if (ukl_ldc_u64(clif_coherent(zc), entry + CLIF_T_E_KEY) == key) {
                    uint32_t ready = clif_tc_read(zc, entry + CLIF_T_E_READY, fresh);
                    if (ready == stamp) {
                        clif_tc_hit(zc, h, stamp);
                        *e = entry;
                        found = CLIF_T_C_FOUND;
                        looking = 0u;
                    } else if (ready == (stamp | CLIF_T_C_WRITING)) {
                        found = CLIF_T_C_PENDING;
                    }
                }
            }
#else
            // Another's claim (no entry yet) passed over, and another's entry being filled: neither is read in this
            // dispatch. An entry complete where a turn published it (its stamp) or this invocation filled it.
            if ((x & CLIF_T_C_NUMBER) != 0u) {
                uint64_t entry = clif_tc_entry(zc, c, gen, (x & CLIF_T_C_NUMBER) - 1u);
                if (ukl_ldc_u64(clif_coherent(zc), entry + CLIF_T_E_KEY) == key) {
                    uint32_t ready = clif_tc_read(zc, entry + CLIF_T_E_READY, fresh);
                    if (ready == stamp || ready == clif_tc_mine()) {
                        clif_tc_hit(zc, h, stamp);
                        *e = entry;
                        found = CLIF_T_C_FOUND;
                        looking = 0u;
                    }
                }
            }
#endif
        }
    }
    return found;
}

// The entry of block `block`'s `key` in the rolling cache: looked up in its live generations, head first,
// a hit in the oldest copied into the head; on a miss, an entry of `size` bytes taken from the head and the block
// decoded into it (`clif_tc_take`). A full head turns the spare into the head. After TRIES tries without room, or for
// a `size` past the cache's most, a failure counted and the dead entry given.
//
// An entry pending (another thread writing it) is waited for by turns of this one loop, SPIN turns at most, then
// decoded here too into an entry of its own (a duplicate). The thread waited for waits for nothing: from its claim
// to its entry's completion it runs its take, a decode and some stores, so it is resident and goes on. Decoding
// instead of waiting loses: on a GPU the threads that miss one block at once are thousands (every turn of the cache
// makes them), and their copies fill the head, or (written into the pending entry beside its writer) multiply the
// decodes a thousandfold (decision 0540: measured, 21.8 s and 121,577 failed lookups against 7.2 s and none).
//
// Every turn ends at the loop's one way back, at its foot: no `continue`, and no wait in a loop of its own. On a
// GPU whose lanes do not each go their own way (Apple's), lanes of a SIMD group that take a way back while others of
// the group are still in the turn run round it again and again, the others standing still: a lane waiting for a
// block that one of those others had claimed ran its wait to its end while the claimant stood before its decode,
// and every one gave up. A turn so ends for every lane of the group before any begins the next, and a claim of the
// group's is decoded within the turn that made it: a lane never waits for its own group.
#if UKL_SHARE
UKL_INLINE uint64_t clif_tc_get(CLIF_T_ARGS, uint64_t key, uint32_t size, uint32_t block)
{
    ClifTCache c = clif_tc_open(zc);
    uint32_t h = clif_tc_hash(key), tag = clif_tc_tag(key);
    uint32_t live = c.gens - 1u;
    clif_tc_sample(zc, h, CLIF_T_C_LOOKUPS);
    uint32_t tries = 0u, waits = 0u, waited = 0u;
    uint64_t got = 0u;
    for (uint32_t done = 0u; done == 0u;) {
        // A turn after a wait polls what it reads again.
        uint32_t fresh = waits != 0u ? 1u : 0u;
        uint32_t epoch = clif_tc_read(zc, CLIF_T_C_EPOCH, fresh);
        uint32_t found = CLIF_T_C_NOT_HERE;
        uint64_t e = 0u;
        // The generation it was found in (`k`), and its stamp.
        uint32_t k = 0u, stamp = 0u;
        for (uint32_t j = 0u; found == CLIF_T_C_NOT_HERE && j < live; j++) {
            uint32_t want = epoch - j;
            uint64_t gen = clif_tc_gen(c, want);
            uint32_t s = clif_tc_read(zc, gen + CLIF_T_G_STAMP, fresh);
            if (s == want) {
                found = clif_tc_probe(zc, c, gen, s, key, h, tag, fresh, &e);
                k = j;
                stamp = s;
            }
        }
        // Pending: another turn, after a fence; past SPIN turns, a miss decoded into an entry of its own. Once any
        // lookup of the cache has failed, no more turns: the run that shares it is refused (decision 0463), so a wait
        // gains nothing, and a launch whose lookups go wrong ends in a few turns of each, not in SPIN turns of every
        // lane. (Left pending, it is neither found nor taken below: the lookup fails.)
        uint32_t own = 0u;
        if (found == CLIF_T_C_PENDING && clif_tc_poll(zc, CLIF_T_C_FAILED) != 0u) {
            done = 1u;
        } else if (found == CLIF_T_C_PENDING) {
            waited = 1u;
            waits += 1u;
            if (waits >= CLIF_T_C_SPIN) {
                clif_tc_add(zc, CLIF_T_C_DUPLICATES, 1u);
                waits = 0u;
                own = 1u;
                found = CLIF_T_C_NOT_HERE;
            } else {
                clif_tc_fence();
            }
        }
        if (found == CLIF_T_C_FOUND) {
            if (waited != 0u)
                clif_tc_add(zc, CLIF_T_C_WAITED, 1u);
            got = e;
            // A hit in the oldest live generation (of two or more): copied into the head (where there is room).
            if (k == live - 1u && live > 1u) {
                uint64_t copied = clif_tc_take(t, v, zc, c, epoch, key, h, tag, clif_tc_load(zc, e + CLIF_T_E_LEN), block, e, stamp, 0u);
                if (copied != 0u) {
                    clif_tc_add(zc, CLIF_T_C_PROMOTED, 1u);
                    got = copied;
                }
            }
            done = 1u;
        } else if (found == CLIF_T_C_NOT_HERE) {
            // A miss: an entry of the head taken and filled, else (the head full, or the block claimed by another
            // thread meanwhile) tried again, TRIES turns at most. A size of 0 has no entry (the dead one); an entry
            // past the most is never taken (no generation turns for it).
            if (size == 0u) {
                got = clif_tc_dead(zc);
                done = 1u;
            } else if (size > c.max) {
                done = 1u;
            } else {
                got = clif_tc_take(t, v, zc, c, epoch, key, h, tag, size, block, 0u, 0u, own);
                if (got != 0u) {
                    clif_tc_decoded(zc, size);
                    done = 1u;
                } else {
                    tries += 1u;
                    done = tries >= CLIF_T_C_TRIES ? 1u : 0u;
                }
            }
        }
    }
    if (got == 0u) {
        clif_tc_add(zc, CLIF_T_C_FAILED, 1u);
        got = clif_tc_dead(zc);
    }
    return got;
}
#else
// Where plain data is not shared within a dispatch: one look, since nothing changes the cache within a dispatch that
// this lookup could wait for (its epoch is fixed until the dispatch's turn, and another's entry is not read). A hit
// (a published entry, or this invocation's own), a hit in the oldest generation copied into the head; a miss, the
// block decoded into an entry of its own; a full head, a failure (the turn turns it: `CLIF_T_C_TURN`).
UKL_INLINE uint64_t clif_tc_get(CLIF_T_ARGS, uint64_t key, uint32_t size, uint32_t block)
{
    ClifTCache c = clif_tc_open(zc);
    uint32_t h = clif_tc_hash(key), tag = clif_tc_tag(key);
    uint32_t live = c.gens - 1u;
    clif_tc_sample(zc, h, CLIF_T_C_LOOKUPS);
    uint32_t epoch = clif_tc_load(zc, CLIF_T_C_EPOCH);
    uint32_t found = CLIF_T_C_NOT_HERE;
    uint64_t e = 0u;
    uint32_t k = 0u, stamp = 0u;
    for (uint32_t j = 0u; found == CLIF_T_C_NOT_HERE && j < live; j++) {
        uint32_t want = epoch - j;
        uint64_t gen = clif_tc_gen(c, want);
        if (clif_tc_load(zc, gen + CLIF_T_G_STAMP) == want) {
            found = clif_tc_probe(zc, c, gen, want, key, h, tag, 0u, &e);
            // In the head, this invocation's own entries' window too.
            if (found == CLIF_T_C_NOT_HERE && j == 0u)
                found = clif_tc_probe(zc, c, gen, want, key, clif_tc_own(h), tag, 0u, &e);
            k = j;
            stamp = want;
        }
    }
    uint64_t got = 0u;
    if (found == CLIF_T_C_FOUND) {
        got = e;
        if (k == live - 1u && live > 1u) {
            uint64_t copied = clif_tc_take(t, v, zc, c, epoch, key, h, tag, clif_tc_load(zc, e + CLIF_T_E_LEN), block, e, stamp, 0u);
            if (copied != 0u) {
                clif_tc_add(zc, CLIF_T_C_PROMOTED, 1u);
                got = copied;
            }
        }
    } else if (size == 0u) {
        got = clif_tc_dead(zc);
    } else if (size <= c.max) {
        got = clif_tc_take(t, v, zc, c, epoch, key, h, tag, size, block, 0u, 0u, 1u);
        if (got != 0u)
            clif_tc_decoded(zc, size);
    }
    if (got == 0u) {
        clif_tc_add(zc, CLIF_T_C_FAILED, 1u);
        got = clif_tc_dead(zc);
    }
    return got;
}
#endif

#if !UKL_SHARE
// Generation `gen`'s index and counts cleared by a group's lanes (`lid` of `lsz`), at a turn.
UKL_INLINE void clif_tc_clear_by(UKL_GLOBAL const uint8_t* zc, ClifTCache c, uint64_t gen, uint32_t lid, uint32_t lsz)
{
    for (uint32_t j = lid; j < c.slots; j += lsz)
        clif_tc_store(zc, gen + (uint64_t)(j * 4u) + CLIF_T_G_INDEX, 0u);
    if (lid == 0u) {
        clif_tc_store(zc, gen + CLIF_T_G_USED, 0u);
        clif_tc_store(zc, gen + CLIF_T_G_BUMP, 0u);
        clif_tc_store(zc, gen + CLIF_T_G_WRITERS, 0u);
    }
}

// An entry `e` of the head filled in the dispatch now ending, in a cache that holds verdicts (`CLIF_T_C_VERDICTS`):
// where its key is a verdict's (bit 63 clear: a text's has it) and `e` is an invocation's own entry, not the one its
// key's lookups find (the first of the key's probes that holds an entry of the key), its masks are ORed into that
// one. A verdict put by an invocation other than the key's entry's filler lands in an entry of its own
// (`clif_tc_own`), which no lookup of the key reaches; so it is kept. None where the key has no entry on its probes
// (its claim given back: the head ran out of room), as where data is shared.
UKL_INLINE void clif_tc_merge(UKL_GLOBAL const uint8_t* zc, ClifTCache c, uint64_t head, uint64_t e)
{
    uint64_t key = ukl_ldc_u64(clif_coherent(zc), e + CLIF_T_E_KEY);
    uint32_t h = clif_tc_hash(key), tag = clif_tc_tag(key);
    uint64_t to = 0u;
    uint32_t looking = (key >> 63) == 0u ? 1u : 0u;
    for (uint32_t p = 0u; looking != 0u && p < CLIF_T_C_PROBES; p++) {
        uint32_t x = clif_tc_load(zc, clif_tc_slot(c, head, h, p));
        if (x == 0u) {
            looking = 0u;
        } else if ((x & ~CLIF_T_C_NUMBER) == tag && (x & CLIF_T_C_NUMBER) != 0u) {
            uint64_t k = clif_tc_entry(zc, c, head, (x & CLIF_T_C_NUMBER) - 1u);
            if (ukl_ldc_u64(clif_coherent(zc), k + CLIF_T_E_KEY) == key) {
                to = k;
                looking = 0u;
            }
        }
    }
    if (to != 0u && to != e) {
        for (uint32_t w = 0u; w < 16u; w += 4u) {
            uint32_t m = clif_tc_load(zc, e + CLIF_T_V_YES + w);
            if (m != 0u)
                ukl_atomic_or_at(zc, to + CLIF_T_V_YES + w, m);
        }
    }
}

// The cache's turn at a dispatch's end, where plain data is not shared within a dispatch: the system's step between
// a dispatch that reads the cache and the next (one group, its lanes `lid` of `lsz`, every lane calling it). First the
// head's entries filled in the dispatch are published (each indexed entry still marked: its completion word the
// head's epoch), an invocation's own verdict entries merged into their keys' where the cache holds verdicts
// (`clif_tc_merge`). Then the cache turns, as a full head turns it where it is shared (`clif_tc_full`), where a lookup
// found the head full or it is past half its entries or its arena: the spare, cleared if it is not, becomes the head,
// and the generation it retires is cleared as the next spare. Its barriers are each lane's, its choices every lane's
// alike (made from words no lane writes before them), so it runs in WGSL's uniform control.
UKL_INLINE void clif_tc_turn(UKL_GLOBAL const uint8_t* zc, uint32_t lid, uint32_t lsz)
{
    ClifTCache c = clif_tc_open(zc);
    uint32_t epoch = clif_tc_load(zc, CLIF_T_C_EPOCH), next = epoch + 1u;
    uint64_t head = clif_tc_gen(c, epoch), spare = clif_tc_gen(c, next), retired = clif_tc_gen(c, epoch + 2u);
    uint32_t verdicts = clif_tc_load(zc, CLIF_T_C_VERDICTS);
    for (uint32_t j = lid; j < c.slots; j += lsz) {
        uint32_t x = clif_tc_load(zc, head + (uint64_t)(j * 4u) + CLIF_T_G_INDEX);
        if ((x & CLIF_T_C_NUMBER) != 0u && (x & ~CLIF_T_C_NUMBER) != 0u) {
            uint64_t e = clif_tc_entry(zc, c, head, (x & CLIF_T_C_NUMBER) - 1u);
            if ((clif_tc_load(zc, e + CLIF_T_E_READY) & CLIF_T_C_WRITING) != 0u) {
                if (verdicts != 0u)
                    clif_tc_merge(zc, c, head, e);
                clif_tc_store(zc, e + CLIF_T_E_READY, epoch);
            }
        }
    }
    uint32_t bump_room = (c.stride - c.first) / 2u;
    bool turn = clif_tc_load(zc, CLIF_T_C_TURN) != 0u || clif_tc_load(zc, head + CLIF_T_G_USED) >= c.entries / 2u ||
                clif_tc_load(zc, head + CLIF_T_G_BUMP) >= bump_room;
    bool clear = clif_tc_load(zc, spare + CLIF_T_G_STAMP) != next;
    ukl_tg_barrier_device();
    if (turn && clear)
        clif_tc_clear_by(zc, c, spare, lid, lsz);
    if (turn && retired != spare)
        clif_tc_clear_by(zc, c, retired, lid, lsz);
    ukl_tg_barrier_device();
    if (turn && lid == 0u) {
        clif_tc_store(zc, spare + CLIF_T_G_STAMP, next);
        clif_tc_store(zc, CLIF_T_C_EPOCH, next);
        clif_tc_add(zc, CLIF_T_C_ROTATED, 1u);
        clif_tc_store(zc, retired + CLIF_T_G_STAMP, epoch + 2u);
        clif_tc_store(zc, CLIF_T_C_TURN, 0u);
    }
}
#endif

// ---- a block, found ---------------------------------------------------------------------------------------------------

// The cache entry that holds the tape's block `block` decoded (its offset in the cache): found in the batch's cache, or
// decoded into its head. The dead entry (its zeros) where the cache had no room, or for a block past the tape's last
// (a node read that is no node of it: a failure counted, so its run is refused, decision 0463).
UKL_LARGE uint64_t clif_z_block(CLIF_T_ARGS, uint32_t block)
{
    uint32_t blocks = (clif_view(v, CLIF_T_NODES) + (CLIF_T_Z_BLOCK - 1u)) >> 10;
    if (block >= blocks) {
        clif_tc_add(zc, CLIF_T_C_FAILED, 1u);
        return clif_tc_dead(zc);
    }
    return clif_tc_get(t, v, zc, clif_tz_key(v, block), clif_view(v, CLIF_T_COLUMNS + 12u), block);
}

// ---- a read, checked ------------------------------------------------------------------------------------------------

// Whether threads share the cache (the view's `columns[4]`): else no other thread takes an entry, and every read
// stands.
UKL_INLINE uint32_t clif_z_shared(CLIF_VIEW_SPACE const uint32_t* v) { return clif_view(v, CLIF_T_COLUMNS + 16u); }

// The cache's epoch, before a read.
UKL_INLINE uint32_t clif_z_epoch(CLIF_T_ARGS)
{
    uint32_t epoch = clif_tc_load(zc, CLIF_T_C_EPOCH);
    clif_tc_fence();
    return epoch;
}

// Whether the 16z read just made (try `k`, from 0) stands: 1 it does, 0 it is to be made again, 2 it is given up.
// An entry is cleared only after the epoch moves on (`clif_tc_full`: the epoch's compare-and-swap, then the clear of
// the generation it retired), so a read stands when the epoch after it is the one before it (`*epoch`, then set to
// the epoch seen). After TRIES reads that did not stand, a failure is counted (the run is refused) and the read is
// given up: its value is never used, since it may hold two blocks' bytes.
UKL_INLINE uint32_t clif_z_kept(CLIF_T_ARGS, UKL_PRIVATE uint32_t* epoch, uint32_t k)
{
    if (clif_z_shared(v) == 0u)
        return 1u;
    clif_tc_fence();
    uint32_t now = clif_tc_load(zc, CLIF_T_C_EPOCH);
    if (now == *epoch)
        return 1u;
    *epoch = now;
    if (k + 1u < CLIF_T_C_TRIES)
        return 0u;
    clif_tc_add(zc, CLIF_T_C_FAILED, 1u);
    return 2u;
}

// The one check of a 16z read (decision 0576): `x`, a read of type `type` of tape `tb` and view `tv`, made until it
// stands (`clif_z_kept`), then returned, or 0 where it is given up. The tape's public reads (`<ukl/body/tape_read.h>`)
// and the view reads (`<ukl/reads/view.h>`) check here, each once per read; the reads they make are unchecked.
#define CLIF_Z_READ(type, tb, tv, tz, x)                                   \
    {                                                                      \
        uint32_t clif_epoch = clif_z_epoch(tb, tv, tz);                        \
        for (uint32_t clif_try = 0u;; clif_try++) {                        \
            type clif_x = x;                                               \
            uint32_t clif_kept = clif_z_kept(tb, tv, tz, &clif_epoch, clif_try); \
            if (clif_kept != 0u)                                           \
                return clif_kept == 1u ? clif_x : (type)0;                 \
        }                                                                  \
    }

// ---- format 16's body over a decoded block --------------------------------------------------------------------------

// The block's reads take the cache entry `e` (its view at SLOT_VIEW, its bytes from SLOT_BYTES) and `m`, the entry's
// size less one: every offset into its bytes is held to it, so a read of an entry another thread writes again reads
// nothing outside the cache.
#define CLIF_ZB_ARGS UKL_GLOBAL const uint8_t* zc, uint64_t e, uint64_t m

UKL_INLINE uint32_t clif_f16b_view(CLIF_ZB_ARGS, uint32_t a) { return ukl_ldc_u32(clif_coherent(zc), e + CLIF_T_SLOT_VIEW + a); }

UKL_INLINE uint64_t clif_f16b_ld(CLIF_ZB_ARGS, uint32_t base, uint32_t off, uint32_t w)
{
    uint64_t a = e + CLIF_T_SLOT_BYTES + (((uint64_t)base + (uint64_t)off) & m);
    // One coherent read, of the words that hold the `w` bytes (decision 0576 §15): a read for each width was the
    // same read four times, and inlined at each of a 16z kernel's loads (142 in the tape reads' test kernel).
    uint64_t x = ukl_ldc_window(clif_coherent(zc), a, w);
    return w >= 8u ? x : x & ukl_mask64(8u * w);
}

#define CLIF_16(name) clif_f16b_##name
#define CLIF_16_ARGS CLIF_ZB_ARGS
#define CLIF_16_PASS zc, e, m
// The side read over a decoded block, the rare case: a call (decision 0576 §19).
#define CLIF_16_RARE UKL_COLD
#include <ukl/body/tape_f16.h>

// ---- 16z's reads: each the block's read of the node ---------------------------------------------------------------

// The entry's size less one (every entry's: the cache's slot size, a power of two).
UKL_INLINE uint64_t clif_z_mask(CLIF_VIEW_SPACE const uint32_t* v) { return (uint64_t)clif_view(v, CLIF_T_COLUMNS + 12u) - 1u; }

// Node `i`'s block's entry, and the node's number in the block.
#define CLIF_Z_AT(i) zc, clif_z_block(t, v, zc, (i) >> 10), clif_z_mask(v), (i) & (CLIF_T_Z_BLOCK - 1u)

UKL_INLINE uint64_t clif_f16z_slot(CLIF_T_ARGS, uint32_t i) { return clif_f16b_slot(CLIF_Z_AT(i)); }
UKL_INLINE uint32_t clif_f16z_size(CLIF_T_ARGS, uint32_t i) { return clif_f16b_size(CLIF_Z_AT(i)); }
UKL_INLINE uint32_t clif_f16z_number(CLIF_T_ARGS, uint32_t i) { return clif_f16b_number(CLIF_Z_AT(i)); }
UKL_INLINE uint32_t clif_f16z_start_stated(CLIF_T_ARGS, uint32_t i) { return clif_f16b_start_stated(CLIF_Z_AT(i)); }
UKL_INLINE uint32_t clif_f16z_end_stated(CLIF_T_ARGS, uint32_t i) { return clif_f16b_end_stated(CLIF_Z_AT(i)); }
UKL_INLINE uint32_t clif_f16z_length(CLIF_T_ARGS, uint32_t i) { return clif_f16b_length(CLIF_Z_AT(i)); }
UKL_INLINE uint32_t clif_f16z_start_next(CLIF_T_ARGS, uint32_t i, uint32_t prev) { return clif_f16b_start_next(CLIF_Z_AT(i), prev); }

// The node's parent, or NONE at the root: format 16's walk back over the slots, each read in its block, the block's
// entry found again only where the walk crosses into another.
UKL_INLINE uint32_t clif_f16z_parent(CLIF_T_ARGS, uint32_t i)
{
    uint64_t m = clif_z_mask(v);
    uint32_t held = CLIF_T_NONE;
    uint64_t e = 0u;
    uint32_t j = i;
    uint32_t hops = 0u;
    while (j != 0u) {
        uint32_t before = j - 1u;
        if ((before >> 10) != held) {
            held = before >> 10;
            e = clif_z_block(t, v, zc, held);
        }
        uint64_t s = clif_f16b_slot(zc, e, m, before & (CLIF_T_Z_BLOCK - 1u));
        if ((s & 1u) == 0u)
            return before;
        uint32_t step = (uint32_t)(s >> 2);
        if (step - 1u >= j)
            return CLIF_T_NONE;
        j -= step;
        if ((s & 2u) != 0u)
            return j;
        if (hops >= CLIF_T_K)
            return CLIF_T_NONE;
        hops += 1u;
    }
    return CLIF_T_NONE;
}

// The newline index: held raw, in place, as format 16 holds it.
UKL_INLINE uint32_t clif_f16z_line(CLIF_T_ARGS, uint32_t x) { return clif_f16_line(t, v, zc, x); }
UKL_INLINE uint32_t clif_f16z_line_start(CLIF_T_ARGS, uint32_t k) { return clif_f16_line_start(t, v, zc, k); }
