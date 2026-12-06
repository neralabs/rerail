// ukl/reads/tape_common.h: what every format's tape reads share (decision 0576): the view's fields and the formats'
// constants, the one load of the tape in place, and the reads no format changes. A kernel includes
// `<ukl/reads/tape.h>` or `<ukl/reads/tape_z.h>`, never this file.
//
// The host's reads are the CLIF of `rerail_clif::reads` (its Rust and its JIT); the kernels' are written by hand to
// the same functions (decision 0524), and a change is made in both. `the_device_reads_read_every_node_as_the_crate_does`
// (rerail-tape-format) reads every node of a tape of each format through both headers on the device against the host's
// reads, and `the_tape_headers_constants_are_the_views` (rerail-clif) holds the constants below to `view.rs`'s: they
// are defined here and nowhere else.
//
// Every read takes the tape's base `t` (each offset counts from it: the view's, and the cache's) and its view `v`.
// Each keeps its defences (decision 0463): a size is at least 1, a hop moves on and stays in the tape, a side list's
// offsets stay in its part, a span stays in the source, and a 16z read of a block another thread is writing is read
// again or given up.

#pragma once
#include <ukl/memory.h>
#include <ukl/clif.h>

#if !defined(RERAIL_TRUST_MAPPED)
#define RERAIL_TRUST_MAPPED 0
#endif

// ---- the view's fields (`rerail_clif::view::at`, byte offsets in `TapeView`) ----------------------------------------
#define CLIF_T_NODES 4u
#define CLIF_T_FORMAT 12u
#define CLIF_T_WIDTHS 16u
#define CLIF_T_COLUMNS 20u
#define CLIF_T_STRIDE 40u
#define CLIF_T_SIDE 44u
#define CLIF_T_PARTS 60u
#define CLIF_T_CUT 76u
#define CLIF_T_PER 80u
#define CLIF_T_SOURCE_LEN 92u
#define CLIF_T_LINES 96u
#define CLIF_T_LINE_COUNT 100u
#define CLIF_T_PRESENCE 120u
#define CLIF_T_CELLS 132u
#define CLIF_T_TAPE_LEN 136u

// ---- the formats (`view::F16_*`; `rerail_tape_format::newlines`) ------------------------------------------------
#define CLIF_T_NONE 4294967295u
#define CLIF_T_F16Z_FORMAT 1016u
// Format 16: a checkpoint every K nodes, side lists in parts of PART nodes, of SUB blocks of BLOCK nodes.
#define CLIF_T_K 8u
#define CLIF_T_BLOCK 256u
#define CLIF_T_PART 1024u
#define CLIF_T_SUB 4u
// Format 16's newline index: its first fields' bytes; every 256th zero and one of its high bits sampled.
#define CLIF_T_LINES_HEAD 20u
#define CLIF_T_LINES_SAMPLE_SHIFT 8u

// ---- format 17 (`view::F17_FORMAT`, `rerail_reads::tape::f17`): a group of `stride` nodes a 64-byte line ------------
#define CLIF_T_F17_FORMAT 17u
#define CLIF_T_F17_LINE 64u
#define CLIF_T_F17_GROUP 12u
#define CLIF_T_F17_GROUP_NO_PLACES 15u
// A group's fields, a byte a node each at `4 + f stride`: sizes, gaps, lengths, steps to the parent, places.
#define CLIF_T_F17_SIZES 0u
#define CLIF_T_F17_GAPS 1u
#define CLIF_T_F17_LENGTHS 2u
#define CLIF_T_F17_STEPS 3u
#define CLIF_T_F17_PLACES 4u
// A byte of 255 is escaped to its field's side list; a step of 240 to 250 names an earlier node of the group.
#define CLIF_T_F17_ESCAPE 255u
#define CLIF_T_F17_STEP_SAME 240u
// The side lists, by field; each list's starts a block of SIDE_BLOCK nodes.
#define CLIF_T_F17_SIDE_CODES 0u
#define CLIF_T_F17_SIDE_SIZES 1u
#define CLIF_T_F17_SIDE_GAPS 2u
#define CLIF_T_F17_SIDE_LENGTHS 3u
#define CLIF_T_F17_SIDE_STEPS 4u
#define CLIF_T_F17_SIDE_PLACES 5u
#define CLIF_T_F17_SIDE_BLOCK 1024u

// ---- 16z (`view::F16Z_*`, `view::z`): a block of Z_BLOCK nodes in Z_PIECES pieces, decoded into a cache entry --------
#define CLIF_T_Z_BLOCK 1024u
#define CLIF_T_Z_PIECES 4u
// In an entry: the block's view at SLOT_VIEW, its bytes from SLOT_BYTES, and SLACK bytes of room after them.
#define CLIF_T_SLOT_VIEW 16u
#define CLIF_T_SLOT_BYTES 160u
#define CLIF_T_SLACK 64u
// A piece's kind: its bytes, one LZ4 block, or a repeat of the piece its payload names.
#define CLIF_T_RAW 0u
#define CLIF_T_LZ4 1u
#define CLIF_T_REPEAT 2u

// ---- the rolling cache (`view::cache`) ----------------------------------------------------------------------------
// Its header's words.
#define CLIF_T_C_EPOCH 0u
#define CLIF_T_C_GENS 4u
#define CLIF_T_C_ENTRIES 8u
#define CLIF_T_C_MAX 12u
#define CLIF_T_C_SLOTS 16u
#define CLIF_T_C_GEN_STRIDE 20u
#define CLIF_T_C_FIRST_ENTRY 24u
#define CLIF_T_C_DEAD 28u
#define CLIF_T_C_FAILED 32u
#define CLIF_T_C_MISSES 36u
#define CLIF_T_C_PROMOTED 40u
#define CLIF_T_C_ROTATED 44u
// Its statistics (decision 0749, step 3'd): sampled lookups, hits and carried hits (a lookup whose slot hash has
// SAMPLE's bits zero); exact waits, duplicates and the misses' bytes (a u64, its low word first); the batch's first
// epoch.
#define CLIF_T_C_LOOKUPS 48u
#define CLIF_T_C_HITS 52u
#define CLIF_T_C_WAITED 56u
#define CLIF_T_C_DUPLICATES 60u
#define CLIF_T_C_CARRIED 64u
#define CLIF_T_C_BYTES 68u
#define CLIF_T_C_FIRST 76u
// Where plain data is not shared within a dispatch (`UKL_SHARE` 0): a lookup found the head full, and the dispatch's
// turn (`clif_tc_turn`) turns it.
#define CLIF_T_C_TURN 80u
// Not 0 where the cache holds text tests' verdicts (the store's kept cache): its turn merges an invocation's own
// verdict entries into their keys' (`clif_tc_turn`). A verdict entry's masks: the symbols known to pass, then to fail.
#define CLIF_T_C_VERDICTS 84u
#define CLIF_T_V_YES 16u
#define CLIF_T_V_NO 24u
#define CLIF_T_C_SAMPLE 15u
#define CLIF_T_C_HEAD 128u
// A generation's words, then its index (u32 slots) and its entries' offsets (u32s) from INDEX.
#define CLIF_T_G_STAMP 0u
#define CLIF_T_G_USED 4u
#define CLIF_T_G_BUMP 8u
#define CLIF_T_G_WRITERS 12u
#define CLIF_T_G_INDEX 16u
// An entry's words, then its payload.
#define CLIF_T_E_KEY 0u
#define CLIF_T_E_READY 8u
#define CLIF_T_E_LEN 12u
#define CLIF_T_E_PAYLOAD 16u
#define CLIF_T_C_ALIGN 64u
#define CLIF_T_C_CLEARING 4294967295u
#define CLIF_T_C_WRITING 2147483648u
#define CLIF_T_C_PROBES 16u
#define CLIF_T_C_SLOTS_MAX 131072u
#define CLIF_T_C_TRIES 4u
#define CLIF_T_C_SPIN 65536u
// A slot: the key's tag above TAG_SHIFT, its entry's number plus one below (0: pending, no entry yet).
#define CLIF_T_C_TAG_SHIFT 16u
#define CLIF_T_C_NUMBER 65535u

// What a probe of one generation found.
#define CLIF_T_C_NOT_HERE 0u
#define CLIF_T_C_FOUND 1u
#define CLIF_T_C_PENDING 2u

// A tape's reads take its first byte, its view, and its batch's 16z cache's first byte (`zc`, decision 0749: the cache
// is the batch's, never named by the view; a reader of format 16 alone passes its tape's first byte, which no read
// reaches).
#define CLIF_T_ARGS UKL_GLOBAL const uint8_t* t, CLIF_VIEW_SPACE const uint32_t* v, UKL_GLOBAL const uint8_t* zc

// ---- the one load of the tape in place ------------------------------------------------------------------------------

// `w` bytes (1, 2, 4 or 8), little-endian, at byte `base + off` of the tape: one read of the words that hold them,
// whatever the width (a load a width, the width known only at run time, put four loads in each of a read's 38 copies:
// the interpreter's `tape_end` compiled 152 of them on an Arc 140V).
UKL_FUNC uint64_t clif_t_ld(UKL_GLOBAL const uint8_t* t, uint32_t base, uint32_t off, uint32_t w)
{
    uint64_t x = ukl_ld_window(t, (uint64_t)base + (uint64_t)off, w);
    return w >= 8u ? x : x & ukl_mask64(8u * w);
}

// ---- small helpers ---------------------------------------------------------------------------------------------------

// The low `w` bytes' mask (all ones at 8 or more).
UKL_INLINE uint64_t clif_t_mask(uint32_t w) { return w >= 8u ? ~(uint64_t)0 : ((uint64_t)1 << (w * 8u)) - 1u; }

// `c + size`, past `c` however `size` wraps, and no further than the tape's nodes.
// Past `c` after the clamp too: from the view's last node (a short count, a node asked past it) a hop clamped to the
// nodes was a step of zero, and a walk stopped only past its end never stopped (decision 0463).
UKL_INLINE uint32_t clif_t_hop(CLIF_T_ARGS, uint32_t c, uint32_t size)
{
    uint32_t next1 = c == 0xFFFFFFFFu ? 0xFFFFFFFFu : c + 1u;
    uint32_t sum = (uint64_t)c + (uint64_t)size > 0xFFFFFFFFul ? 0xFFFFFFFFu : c + size;
    return ukl_max(ukl_min(ukl_max(sum, next1), clif_view(v, CLIF_T_NODES)), next1);
}

// The position of the `r`-th set bit of `x` (one is there): six halvings, each a popcount.
UKL_INLINE uint32_t clif_t_select_in_word(uint64_t x, uint32_t r)
{
    uint32_t pos = 0u;
    for (uint32_t s = 32u; s != 0u; s >>= 1) {
        uint32_t c = ukl_popcount64(x & (((uint64_t)1 << s) - 1u));
        if (r >= c) {
            r -= c;
            x >>= s;
            pos += s;
        }
    }
    return pos;
}

// ---- the reads no format changes ----------------------------------------------------------------------------------

// Whether the tape's block `block` (its nodes `PART * block ..`; NONE: the whole document) has a node of kind
// `kind`, by its presence (the view's `presence`, decision 0434 §4): 1 where the tape has none to tell by (one stored
// without it), and the document's answer where its blocks' presences are not held.
UKL_INLINE uint32_t clif_tape_has_kind(CLIF_T_ARGS, uint32_t block, uint32_t kind)
{
    uint32_t at = clif_view(v, CLIF_T_PRESENCE);
    if (at == 0u)
        return 1u;
#if !RERAIL_TRUST_MAPPED
    uint64_t tlen = (uint64_t)clif_view(v, CLIF_T_TAPE_LEN);
    if (tlen != 0ul && (uint64_t)at + 16ul > tlen)
        return 0u;
#endif
    uint32_t kinds = (uint32_t)clif_t_ld(t, at, 0u, 4u);
    uint32_t word = kind >> 6;
    if (word >= kinds)
        return 0u;
    uint32_t fields = (uint32_t)clif_t_ld(t, at, 4u, 4u);
    uint32_t count = (uint32_t)clif_t_ld(t, at, 8u, 4u);
    // The block's presence follows the document's; NONE + 1 is the document's (0).
    uint32_t index = block + 1u < count ? block + 1u : 0u;
    uint64_t row_words = (uint64_t)kinds + (uint64_t)fields;
#if !RERAIL_TRUST_MAPPED
    if (tlen != 0ul) {
        uint64_t max_words = tlen >> 3;
        if (row_words > max_words || (uint64_t)index > max_words || (uint64_t)word > max_words)
            return 0u;
    }
#endif
    uint64_t k64 = (((uint64_t)index * row_words + (uint64_t)word) << 3) + 16ul;
#if !RERAIL_TRUST_MAPPED
    if (tlen != 0ul && (uint64_t)at + k64 + 8ul > tlen)
        return 0u;
#endif
    return (uint32_t)((clif_t_ld(t, at, (uint32_t)k64, 8u) >> (kind & 63u)) & 1u);
}
