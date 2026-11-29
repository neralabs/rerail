// ukl/t2_phases.h: tier 2 as phases on the device (decision 0726 step 4), over `<ukl/phases_run.h>`: from tier 1's
// records (`starts`, its pool's count) the phases the CPU's `Phases::run` runs, each item a chunk of `size` records,
// each block operator the grammar's, printed from the Rust the CPU runs (`ukl_t2_*`).
//
//   The layout (each tree's and array's offset) is no phase: `t2_layout`, printed from the Rust, a function of what the
//   host gives (the records a chunk, the records' room, the blocks' room), which each phase computes where it reads it
//   and the host sizes the buffers by. So nothing can need more room than the host laid out.
//   B    each chunk's bracket word's counts (`b_run`), a leaf of B's tree (`b_merge`); BW its anti-opens' and opens'
//        kinds pushed at the places its sum gives (`b_write`), read later by a walk on the tree (`b_find`).
//   Part 1   each chunk walked from every place (`ukl_t2_part1`), its levels B's (`b_depth`, `b_rets`): its lanes,
//        a leaf of Part 1's tree (`part1_merge`); Part 2a each chunk's sum on the tree (`part1_sum`), the first chunk
//        refused at its place (a min), and its frames pushed from its place (`ukl_t2_part2a`, `frame_push`), read later
//        by a walk on the tree (`f_find`).
//   MAKE each of the tape's blocks (`make_blocks`, from Part 1's nodes); Part 2b each chunk from its state (its
//        place, B's levels, its frames by the frame walk, its sum's nodes and last start) on the cursor from the
//        middle on the writer's region `t` (`ukl_t2_write`, `write_step`), its rows once, each side-list entry's row
//        marked in its list's mask and the entry kept; Part 2c each chunk's nodes' kept entries at their ranks
//        (`ukl_wmid_place`).
//   F    END each block's side lists counted, the last block ending the middle (`end_middle`); FIN each block final,
//        its laid bytes and faults a leaf of B (an add); TAIL the tail from B's root; PIECES each block's lists laid
//        from its sum, and the newline index, where they go.
//   Z    16z by phases (`Writer::finish_by_phases_with` and the device's encoder, `lz4_greedy`), from the finished
//        tape: ZP1 each piece's bytes where they lie, their hash and their LZ4 block's length (a group a piece, its
//        table the group's); ZS the pieces sorted by their hash's low 16 bits (the library's sort of rows,
//        `<ukl/stages.h>`, a stage a launch of `json_t2_sort`); ZH each sorted piece's run of like hashes from its
//        head (a Last scan) and ZF its first piece of the same bytes in it (a group a piece, its lanes comparing);
//        ZP3 each piece's stored bytes (a repeat's 4, its LZ4 block's, or its own) and their prefix sum; ZP3W each
//        one's place; ZP4 each piece at its place (a group a piece: its LZ4 block made again, written), the head, the piece
//        index and the tail's runs.

#pragma once
#include <ukl/writer_mid.h>
#include <ukl/z16_pieces.h>
#include <ukl/stages.h>
#define UKL_PH_GROUP
#define UKL_PH_FIELDS UKL_GLOBAL const uint8_t* src; UKL_GLOBAL const uint32_t* starts; UKL_GLOBAL uint32_t* arrays; UKL_GLOBAL const uint32_t* toks; \
    UKL_GLOBAL uint8_t* rets; UKL_GLOBAL const uint8_t* t; UKL_GLOBAL uint32_t* f2; UKL_GLOBAL uint8_t* z; UKL_LOCAL uint32_t* table; uint32_t n; uint32_t len; bool refused;
#include <ukl/phases_run.h>

// The program's header, after the runner's: the host's (the records a chunk, the records' room, the blocks' room), then
// what the phases count and say. The trees (in the pool, past the header) and the arrays (in `arrays`: what later
// phases read, never read in the launch that writes them) are where the layout puts them.
#define UKL_T2_SIZE (UKL_PH_H + 0u)
// The host's: the records' room (the layout's, `ukl_t2_at`).
#define UKL_T2_RECS (UKL_PH_H + 3u)
// The first chunk refused at its place (`NONE`: none), the last node's start, the nodes, the tape's blocks.
#define UKL_T2_REFUSED_AT (UKL_PH_H + 18u)
#define UKL_T2_LAST_START (UKL_PH_H + 19u)
#define UKL_T2_NODES (UKL_PH_H + 21u)
#define UKL_T2_NB (UKL_PH_H + 27u)
// The host's: the blocks its region has room for.
#define UKL_T2_MOST (UKL_PH_H + 28u)
#define UKL_T2_G_END (UKL_PH_H + 29u)
#define UKL_T2_ENDED (UKL_PH_H + 30u)
#define UKL_T2_TAILED (UKL_PH_H + 31u)
// The finish's layout (`UKL_T2_F_*` words from it).
#define UKL_T2_F (UKL_PH_H + 32u)
#define UKL_T2_F_TAIL 0u
#define UKL_T2_F_BLOCKS_END 10u
#define UKL_T2_F_HOME 11u
#define UKL_T2_F_ERRORS0 12u
#define UKL_T2_F_FAULTS 13u
#define UKL_T2_F_WORDS 14u
#define UKL_T2_F_COUNT 15u
#define UKL_T2_F_LAID0 16u
#define UKL_T2_F_SIZE 17u
// 16z's: its room (the host's), its pieces, their chunks, its arrays, its tape's end.
#define UKL_T2_ZROOM (UKL_PH_H + 50u)
#define UKL_T2_NP (UKL_PH_H + 51u)
#define UKL_T2_ZCHUNKS (UKL_PH_H + 52u)
#define UKL_T2_ZEND (UKL_PH_H + 62u)
#define UKL_T2_G_FIN (UKL_PH_H + 64u)
#define UKL_T2_FIN_TARGET (UKL_PH_H + 65u)
// 1 once the tape is finished.
#define UKL_T2_DONE (UKL_PH_H + 66u)
#define UKL_T2_NLINES (UKL_PH_H + 67u)
// Each chunk's stop where it failed (the first: its kind and chunk).
#define UKL_T2_STOPPED (UKL_PH_H + 68u)
#define UKL_T2_H (UKL_PH_H + 80u)
// The arrays, each `ukl_t2_at`'s index (in the order the layout lays them).
#define UKL_T2_O_AT 0u
#define UKL_T2_O_ANTI 1u
#define UKL_T2_O_OPENS 2u
#define UKL_T2_O_FRAMES 3u
#define UKL_T2_O_KEPT 4u
#define UKL_T2_O_ZR 5u
#define UKL_T2_O_ZL 6u
#define UKL_T2_O_ZITEMS 7u
#define UKL_T2_O_SK1 8u
#define UKL_T2_O_SK2 9u
#define UKL_T2_O_SV1 10u
#define UKL_T2_O_SV2 11u
#define UKL_T2_O_SHIST 12u
#define UKL_T2_O_SSUMS 13u
#define UKL_T2_O_ZREP 14u
#define UKL_T2_O_ZSTORED 15u
#define UKL_T2_O_ZSTART 16u
#define UKL_T2_O_ZKIND 17u
#define UKL_T2_LINE_BYTES 512u

// B, the brackets (decision 0726's four functions, version 4): each chunk's bracket word's counts, a leaf of its tree
// (`b_run`, `b_merge`); BW each chunk's anti-opens' and opens' kinds pushed from its sum (`b_write`).
#define UKL_T2_PH_B 0u
#define UKL_T2_PH_BW 1u
// Part 1 and Part 2a (above).
#define UKL_T2_PH_PART1 2u
#define UKL_T2_PH_PART2A 3u
// The tape's blocks made; Part 2b, the rows; Part 2c, the side lists' entries placed.
#define UKL_T2_PH_MAKE 4u
#define UKL_T2_PH_PART2B 5u
#define UKL_T2_PH_PART2C 6u
#define UKL_T2_PH_END 7u
#define UKL_T2_PH_FIN 8u
#define UKL_T2_PH_TAIL 9u
#define UKL_T2_PH_PIECES 10u
#define UKL_T2_PH_ZP1 11u
// 16z's sort of the pieces by their hash: `UKL_T2_SORT` stages of the library's sort of rows (`json_t2_sort`'s
// launches).
#define UKL_T2_SORT UKL_SORT_ROWS_STAGES(16u)
#define UKL_T2_PH_ZS 12u
#define UKL_T2_PH_ZH (UKL_T2_PH_ZS + UKL_T2_SORT)
#define UKL_T2_PH_ZF (UKL_T2_PH_ZH + 1u)
#define UKL_T2_PH_ZP3 (UKL_T2_PH_ZH + 2u)
#define UKL_T2_PH_ZP3W (UKL_T2_PH_ZH + 3u)
#define UKL_T2_PH_ZP4 (UKL_T2_PH_ZH + 4u)
#define UKL_T2_PHASES (UKL_T2_PH_ZH + 5u)
// A repeat's fewest bytes, and its kind's (`writer16`'s REPEAT_MIN, RAW, LZ4, REPEAT).
#define UKL_T2_REPEAT_MIN 8u
#define UKL_T2_ZRAW 0u
#define UKL_T2_ZLZ4 1u
#define UKL_T2_ZREPEAT 2u

#define UKL_T2_TPART1 0u
#define UKL_T2_TB 1u
// 16z's: the heads' (Last), the stored bytes'.
#define UKL_T2_TZH 2u
#define UKL_T2_TZ3 3u
// B's (the brackets').
#define UKL_T2_TBR 4u
#define UKL_T2_OP_LAST 3u
#define UKL_T2_OP_PART1 4u
#define UKL_T2_OP_B 7u
#define UKL_T2_NONE 4294967295u
// The sorts' tiles at most (`json_t2_sort`'s threadgroups).
#define UKL_T2_SORT_TILES 1024u

// The grammar's block operators (the printer's).
UKL_INLINE uint32_t ukl_t2_write(UKL_GLOBAL const uint8_t* src, UKL_GLOBAL const uint32_t* starts, uint32_t n, uint32_t len, UKL_GLOBAL const uint8_t* t,
                                 uint32_t c, uint32_t a, uint32_t b, UKL_COHERENT const uint32_t* bsum, UKL_COHERENT const uint32_t* bown,
                                 UKL_GLOBAL const uint32_t* bnodes, uint32_t leaves, UKL_GLOBAL const uint32_t* opens, UKL_GLOBAL uint8_t* ret,
                                 UKL_GLOBAL const uint32_t* nodes, UKL_GLOBAL const uint32_t* at, UKL_GLOBAL const uint32_t* frames,
                                 UKL_COHERENT const uint32_t* own, UKL_GLOBAL uint32_t* room, UKL_GLOBAL uint32_t* kept);
UKL_INLINE uint32_t ukl_t2_places(void);
UKL_INLINE void ukl_t2_part1(UKL_GLOBAL const uint8_t* src, UKL_GLOBAL const uint32_t* starts, uint32_t n, uint32_t len, UKL_GLOBAL const uint32_t* toks,
                             uint32_t c, uint32_t a, uint32_t b, UKL_COHERENT const uint32_t* bsum, UKL_COHERENT const uint32_t* bown,
                             UKL_GLOBAL const uint32_t* bnodes, uint32_t leaves, UKL_GLOBAL const uint32_t* opens, UKL_GLOBAL uint8_t* ret,
                             UKL_GLOBAL uint32_t* frames, UKL_COHERENT uint32_t* leaf);
UKL_INLINE bool ukl_t2_part2a(UKL_GLOBAL const uint8_t* src, UKL_GLOBAL const uint32_t* starts, uint32_t n, uint32_t len, UKL_GLOBAL const uint32_t* toks,
                              uint32_t c, uint32_t a, uint32_t b, UKL_COHERENT const uint32_t* bsum, UKL_COHERENT const uint32_t* bown,
                              UKL_GLOBAL const uint32_t* bnodes, uint32_t leaves, UKL_GLOBAL const uint32_t* opens, UKL_GLOBAL uint8_t* ret,
                              UKL_GLOBAL const uint32_t* nodes, UKL_GLOBAL uint32_t* at, UKL_GLOBAL uint32_t* frames);
UKL_INLINE uint32_t ukl_t2_place(UKL_GLOBAL const uint32_t* at, uint32_t c);
// Chunk `c`'s first node (its sum's); the file's nodes and its last node's start (Part 1's root's lane from the first
// place, `root`).
UKL_INLINE uint32_t ukl_t2_first_node(UKL_GLOBAL const uint32_t* at, uint32_t c);
UKL_INLINE void ukl_t2_file(UKL_COHERENT const uint32_t* root, UKL_PRIVATE uint32_t* nodes, UKL_PRIVATE uint32_t* last_start);
// The layout (`t2_layout`): word `k` from the records a chunk, the records' room and the blocks' room; where its
// trees', arrays' and widths' words begin.
UKL_INLINE uint32_t ukl_t2_layout(uint32_t size, uint32_t recs, uint32_t most, uint32_t k);
UKL_INLINE uint32_t ukl_t2_lay_tree(void);
UKL_INLINE uint32_t ukl_t2_lay_arrays(void);
UKL_INLINE uint32_t ukl_t2_lay_widths(void);
UKL_INLINE uint32_t ukl_t2_depth(void);
UKL_INLINE void ukl_t2_b_run(UKL_GLOBAL const uint8_t* src, UKL_GLOBAL const uint32_t* starts, uint32_t n, uint32_t a, uint32_t b, UKL_COHERENT uint32_t* out);
UKL_INLINE void ukl_t2_b_write(UKL_GLOBAL const uint8_t* src, UKL_GLOBAL const uint32_t* starts, uint32_t n, uint32_t a, uint32_t b, UKL_COHERENT const uint32_t* sum,
                               UKL_COHERENT const uint32_t* own, UKL_GLOBAL uint32_t* anti, UKL_GLOBAL uint32_t* opens);

// The layout (the printer's `t2_layout`, the host's too): a function of the host's words (the records a chunk, the
// records' room, the blocks' room), computed where it is read. Array `x`'s offset in `arrays`.
UKL_INLINE uint32_t ukl_t2_lay_at(UklPhPool m, uint32_t k) { return ukl_t2_layout(m[UKL_T2_SIZE], m[UKL_T2_RECS], m[UKL_T2_MOST], k); }
UKL_INLINE uint32_t ukl_t2_at(UklPhPool m, uint32_t x) { return ukl_t2_lay_at(m, ukl_t2_lay_arrays() + x); }
// The file's chunks of records (its records and the end).
UKL_INLINE uint32_t ukl_t2_chunks(UKL_PRIVATE UklPh* r) { uint32_t size = r->m[UKL_T2_SIZE]; return (r->n + 1u + size - 1u) / size; }

// The runner's trees (`<ukl/phases_run.h>`): tree `t`'s offsets and width the layout's, its op its phase's, its leaves
// the file's chunks (Part 1's, B's) or what the phase before it counted (the blocks, 16z's pieces').
UKL_INLINE uint32_t ukl_ph_tree(UKL_PRIVATE UklPh* r, uint32_t t, uint32_t k)
{
    UklPhPool m = r->m;
    if (k < 2u)
        return ukl_t2_lay_at(m, ukl_t2_lay_tree() + 2u * t + k);
    if (k == 2u)
        return ukl_t2_lay_at(m, ukl_t2_lay_widths() + t);
    if (k == 4u) {
        if (t == UKL_T2_TPART1)
            return UKL_T2_OP_PART1;
        if (t == UKL_T2_TBR)
            return UKL_T2_OP_B;
        if (t == UKL_T2_TB || t == UKL_T2_TZ3)
            return UKL_PH_OP_ADD;
        return UKL_T2_OP_LAST;
    }
    if (t == UKL_T2_TB)
        return m[UKL_T2_NB];
    if (t == UKL_T2_TZH || t == UKL_T2_TZ3)
        return m[UKL_T2_ZCHUNKS];
    return ukl_t2_chunks(r);
}

// The sort (ZS, 16z's pieces by their hash's low 16 bits): `UKL_T2_SORT` stages of the library's stable sort of rows
// (`<ukl/stages.h>`'s `ukl_sort_rows_stage`), a launch each of `json_t2_sort` over `UKL_T2_SORT_TILES` tiles at most,
// the rows in place where they were written.
UKL_INLINE bool ukl_t2_sorting(uint32_t ph) { return ph >= UKL_T2_PH_ZS && ph < UKL_T2_PH_ZH; }

#if UKL_SIMD_WIDTH >= 8
// The sort's stage `ph` on its tiles; nothing where the run stopped before it (its rows not written).
UKL_INLINE void ukl_t2_sort_stage(UklPhPool m, bool refused, UKL_GLOBAL uint32_t* arrays, uint32_t ph, UklTiles t, UklSortLocal l, UKL_LOCAL uint32_t* scratch __UKL_PARAMS)
{
    if (refused || ukl_atomic_poll(&m[UKL_PH_FAIL]) != 0u || ukl_atomic_poll(&m[UKL_T2_DONE]) != 1u)
        return;
    UklSortRows b;
    b.keys = (UKL_COHERENT uint64_t*)(arrays + ukl_t2_at(m, UKL_T2_O_SK1));
    b.keys2 = (UKL_COHERENT uint64_t*)(arrays + ukl_t2_at(m, UKL_T2_O_SK2));
    b.values = (UKL_COHERENT uint32_t*)(arrays + ukl_t2_at(m, UKL_T2_O_SV1));
    b.values2 = (UKL_COHERENT uint32_t*)(arrays + ukl_t2_at(m, UKL_T2_O_SV2));
    b.hist = (UKL_COHERENT uint32_t*)(arrays + ukl_t2_at(m, UKL_T2_O_SHIST));
    b.sums = (UKL_COHERENT uint32_t*)(arrays + ukl_t2_at(m, UKL_T2_O_SSUMS));
    ukl_sort_rows_stage(t, ph - UKL_T2_PH_ZS, m + UKL_T2_NP, 16u, (UKL_COHERENT uint32_t*)(arrays + ukl_t2_at(m, UKL_T2_O_ZITEMS)), b, l, scratch __UKL_ARGS);
}
#endif

// ---- The finish (the old middle's, on the phases' pool and B's tree) --------------------------------------------

// The first failure kept.
UKL_INLINE void ukl_t2f_fail(UKL_PRIVATE UklPh* r, uint32_t code) { ukl_ph_fail(r, code); }

// A counter's arrival: whether it brought it to `target`.
UKL_INLINE bool ukl_t2f_arrive(UKL_PRIVATE UklPh* r, uint32_t at, uint32_t target)
{
    ukl_fence_device();
    bool last = ukl_atomic_add(&r->m[at], 1u) + 1u == target;
    ukl_fence_device();
    return last;
}

UKL_INLINE uint32_t ukl_t2f_nodes_blocks(uint32_t n)
{
    uint32_t nb = (n + CLIF_W_Z - 1u) / CLIF_W_Z;
    return nb == 0u ? 1u : nb;
}

// `len` bytes from `from` to `to` in the region, each byte its own store at the ends (a neighbour's bytes another item
// writes are never read and written back), aligned words between.
UKL_INLINE void ukl_t2f_copy(UKL_GLOBAL const uint8_t* t, uint64_t to, uint64_t from, uint64_t len)
{
    uint64_t k = 0u;
    for (; k < len && ((to + k) & 7u) != 0u; k++)
        ukl_w_st8(t, to + k, ukl_w_ld8(t, from + k));
    for (; k + 8u <= len; k += 8u)
        ukl_w_st64(t, to + k, ukl_w_ld64(t, from + k));
    for (; k < len; k++)
        ukl_w_st8(t, to + k, ukl_w_ld8(t, from + k));
}

// `v`'s low `w` bytes at `to`, a byte a store.
UKL_INLINE void ukl_t2f_put_bytes(UKL_GLOBAL const uint8_t* t, uint64_t to, uint64_t v, uint32_t w)
{
    for (uint32_t k = 0u; k < w; k++)
        ukl_w_st8(t, to + k, (v >> (8u * k)) & 0xffu);
}

// Bit `bit` of the presence's words from `word0` at `base`, set by an atomic (blocks set the document's at once).
UKL_INLINE void ukl_t2f_set_bit(UKL_GLOBAL const uint8_t* t, uint64_t base, uint64_t word0, uint32_t bit)
{
    uint64_t at = base + (((uint64_t)(bit >> 6) + word0) << 3) + 4u * ((bit >> 5) & 1u);
    ukl_atomic_or((UKL_GLOBAL uint32_t*)(t + at), 1u << (bit & 31u));
}

// The presence word at `at` given `bits` (its halves by atomics, each only where it has a bit).
UKL_INLINE void ukl_t2f_or_word(UKL_GLOBAL const uint8_t* t, uint64_t at, uint64_t bits)
{
    if ((uint32_t)bits != 0u)
        ukl_atomic_or((UKL_GLOBAL uint32_t*)(t + at), (uint32_t)bits);
    if ((uint32_t)(bits >> 32) != 0u)
        ukl_atomic_or((UKL_GLOBAL uint32_t*)(t + at + 4u), (uint32_t)(bits >> 32));
}

// Block `b`'s rows, its node `j`'s number and its kind field (`finalize`'s), its codes' side list's cursor `low`.
UKL_INLINE uint32_t ukl_t2f_kind_field(UKL_GLOBAL const uint8_t* t, uint64_t room, UklWList codes, uint32_t j, UKL_PRIVATE uint32_t* low)
{
    uint32_t cut = ukl_w_get32(t, 0u, CLIF_W_AT_CUT), per = ukl_w_get32(t, 0u, CLIF_W_AT_PER);
    uint64_t kinds = ukl_w_part(t, 0u, CLIF_W_PART_KINDS), numbers = ukl_w_len(t, 0u, CLIF_W_PART_KINDS) >> 2;
    uint32_t byte = ukl_w_ld8(t, room + j), number = byte;
    if (byte >= cut) {
        uint32_t rest = 0u;
        if (*low < codes.count) {
            if (ukl_w_ld16(t, codes.js + 2u * (uint64_t)*low) == j)
                rest = (uint32_t)ukl_w_ld64(t, codes.vs + 8u * (uint64_t)*low);
            *low += 1u;
        }
        number = cut + (byte - cut) * per + rest;
    }
    return (uint64_t)number < numbers ? ukl_w_ld32(t, kinds + 4u * (uint64_t)number) : 0u;
}

UKL_INLINE uint32_t ukl_t2f_rows(UKL_PRIVATE UklPh* r, uint32_t b)
{
    uint32_t n = r->m[UKL_T2_NODES], rows = n - b * CLIF_W_Z;
    return rows < CLIF_W_Z ? rows : CLIF_W_Z;
}

// Side list `q`'s laid bytes in a block of `rows` (`lay`'s): each sub-block's entries' end, their offsets, values.
UKL_INLINE uint32_t ukl_t2f_laid_len(UKL_GLOBAL const uint8_t* t, uint64_t area, uint32_t q, uint32_t rows)
{
    UklWList l = ukl_w_list(t, area, q);
    uint32_t subs = (rows + CLIF_W_BLOCK - 1u) >> 8;
    return l.count != 0u ? 2u * subs + l.count + l.count * (uint32_t)ukl_w_get32(t, 0u, CLIF_W_AT_VW + 4u * q) : 0u;
}

// FIN(b): block `b` final, as `finalize` makes it but where its bytes go: its presence (the document's by atomics, its
// own where blocks are kept) and its table entry; its counts a leaf of B: each side list's laid bytes, its faults.
UKL_ONCE void ukl_t2f_fin(UKL_PRIVATE UklPh* r, uint32_t b)
{
    UKL_GLOBAL const uint8_t* t = r->t;
    uint64_t e = ukl_w_entry(t, 0u, b);
    if (ukl_w_ld32(t, e + 8u) != 0u)
        ukl_t2f_fail(r, 2u);
    ukl_w_st32(t, e + 8u, 1u);
    uint32_t rows = ukl_t2f_rows(r, b);
    uint64_t room = ukl_w_room_of(t, 0u, b), area = ukl_w_area_of(t, 0u, b);
    UklWList codes = ukl_w_list(t, area, 0u);
    uint64_t presence = ukl_w_part(t, 0u, CLIF_W_PART_PRESENCE), kw = ukl_w_get32(t, 0u, CLIF_W_AT_KW);
    bool keep = (ukl_w_get32(t, 0u, CLIF_W_AT_FLAGS) & 1u) != 0u;
    uint64_t mine = presence + ((uint64_t)b + 1u) * ukl_w_presence_bytes(t, 0u);
    // The block's kinds and fields gathered in registers (each presence's first word: the bits below 64), and set in
    // the document's words once a block: every block sets the same few words, so an atomic a node serialized them all.
    // A bit past 64 is set as it is met.
    uint32_t low = 0u, faults = 0u;
    uint64_t kinds = 0u, fields = 0u;
    for (uint32_t j = 0u; j < rows; j++) {
        uint32_t kf = ukl_t2f_kind_field(t, room, codes, j, &low);
        uint32_t kind = kf & 0x7fffu, field = kf >> 16, fault = (kf >> 15) & 1u;
        if (kind < 64u)
            kinds |= (uint64_t)1 << kind;
        else {
            ukl_t2f_set_bit(t, presence, 0u, kind);
            if (keep)
                ukl_w_set_bit(t, mine, 0u, kind);
        }
        if (field < 64u)
            fields |= (uint64_t)1 << field;
        else {
            ukl_t2f_set_bit(t, presence, kw, field);
            if (keep)
                ukl_w_set_bit(t, mine, kw, field);
        }
        kinds |= (uint64_t)fault;
        faults += kind == 0u || fault != 0u ? 1u : 0u;
    }
    ukl_t2f_or_word(t, presence, kinds);
    ukl_t2f_or_word(t, presence + 8u * kw, fields);
    if (keep) {
        ukl_w_st64(t, mine, ukl_w_ld64(t, mine) | kinds);
        ukl_w_st64(t, mine + 8u * kw, ukl_w_ld64(t, mine + 8u * kw) | fields);
    }
    // Its side area given back, in block order (`finalize`'s free list).
    uint64_t free0 = ukl_w_len(t, 0u, CLIF_W_PART_FREE);
    ukl_w_st32(t, ukl_w_part(t, 0u, CLIF_W_PART_FREE) + free0 + 4u * (uint64_t)b, ukl_w_ld32(t, e + 4u));
    UklPhPool v = ukl_ph_leaf(r, UKL_T2_TB, b);
    for (uint32_t q = 0u; q < 4u; q++)
        v[q] = ukl_t2f_laid_len(t, area, q, rows);
    v[4] = faults;
    ukl_ph_up(r, UKL_T2_TB, b);
}

// B's root (`finish_tail`'s): the state's lengths, the last block's columns down to its rows, the tail laid out and
// its zeros written, the header, the presence's header and the document's words; then each block's pieces (FIN2) and
// the newline index's (LINES) are written where they go.
UKL_ONCE bool ukl_t2f_tail(UKL_PRIVATE UklPh* r)
{
    UKL_GLOBAL const uint8_t* t = r->t;
    UklPhPool m = r->m;
    UklPhPool tot = ukl_ph_total(r, UKL_T2_TB);
    uint32_t n = m[UKL_T2_NODES], count = m[UKL_T2_NB], f = UKL_T2_F;
    uint64_t laid = (uint64_t)tot[0] + tot[1] + tot[2] + tot[3];
    uint64_t errors0 = ukl_w_len(t, 0u, CLIF_W_PART_ERRORS), nfaults = tot[4];
    m[f + UKL_T2_F_ERRORS0] = (uint32_t)errors0;
    if (ukl_w_room(t, 0u, CLIF_W_PART_ERRORS, errors0 + 4u * nfaults) != 0u) {
        ukl_t2f_fail(r, 4u);
        return false;
    }
    m[f + UKL_T2_F_LAID0] = (uint32_t)ukl_w_len(t, 0u, CLIF_W_PART_LAID);
    ukl_w_set_len(t, 0u, CLIF_W_PART_ERRORS, errors0 + 4u * nfaults);
    ukl_w_set_len(t, 0u, CLIF_W_PART_FREE, ukl_w_len(t, 0u, CLIF_W_PART_FREE) + 4u * (uint64_t)count);
    ukl_w_set_len(t, 0u, CLIF_W_PART_LAID, ukl_w_len(t, 0u, CLIF_W_PART_LAID) + laid);
    ukl_w_set_len(t, 0u, CLIF_W_PART_LAID_AT, (uint64_t)count * CLIF_W_LAID_AT);
    uint64_t out = ukl_w_part(t, 0u, CLIF_W_PART_OUT);
    // The last block's columns down to its rows.
    uint32_t last = count - 1u;
    uint64_t rows = n - last * CLIF_W_Z, room = ukl_w_room_of(t, 0u, last), before = 1u, blocks_end = CLIF_W_HEAD16;
    for (uint32_t c = 1u; c < 5u; c++) {
        uint64_t len = c == 4u ? ((rows + CLIF_W_K - 1u) >> 3) * ukl_w_get32(t, 0u, CLIF_W_AT_CW) : rows * ukl_w_width(t, 0u, c - 1u);
        uint64_t to = room + rows * before;
        clif_w_copy(t, 0u, to, room + ukl_w_col(t, 0u, c), len);
        if (c == 4u)
            blocks_end = to + len - out;
        else
            before += ukl_w_width(t, 0u, c - 1u);
    }
    uint64_t lines_len = ukl_w_len(t, 0u, CLIF_W_PART_LINES);
    uint64_t kw = ukl_w_get32(t, 0u, CLIF_W_AT_KW), fw = ukl_w_get32(t, 0u, CLIF_W_AT_FW);
    bool keep = (ukl_w_get32(t, 0u, CLIF_W_AT_FLAGS) & 1u) != 0u;
    uint64_t pcount = keep ? (uint64_t)count + 1u : 1u;
    uint64_t need = blocks_end + laid + ((uint64_t)count + 1u) * 16u + lines_len + 64u + 16u + 8u * (kw + fw) * pcount + 4u * nfaults;
    if (ukl_w_room(t, 0u, CLIF_W_PART_OUT, need) != 0u) {
        ukl_t2f_fail(r, 5u);
        return false;
    }
    ukl_w_st64(t, out + blocks_end, 0u);
    uint64_t pos = blocks_end + 8u, tail[10];
    for (uint32_t q = 0u; q < 4u; q++) {
        tail[q] = pos;
        pos += tot[q];
        ukl_w_st64(t, out + pos, 0u);
        pos += 8u;
    }
    ukl_w_st64(t, out + pos, 0u);
    pos = (pos + 3u) & ~(uint64_t)3;
    for (uint32_t q = 0u; q < 4u; q++)
        tail[4u + q] = pos + 4u * ((uint64_t)count + 1u) * q;
    pos += 16u * ((uint64_t)count + 1u);
    uint64_t lines_at = pos, end = lines_at + lines_len + 8u;
    ukl_w_st64(t, out + lines_at + lines_len, 0u);
    tail[8] = lines_at;
    tail[9] = end;
    ukl_w_set_len(t, 0u, CLIF_W_PART_OUT, end);
    ukl_w_write_head(t, 0u, out, CLIF_W_MAGIC16, tail);
    for (uint32_t k = 0u; k < 10u; k++)
        m[f + UKL_T2_F_TAIL + k] = (uint32_t)tail[k];
    m[f + UKL_T2_F_BLOCKS_END] = (uint32_t)blocks_end;
    // The presence after the tape (`presence::lay_words`): zeros to a multiple of 8, its header, the words, the faults.
    uint64_t home = (end + 7u) & ~(uint64_t)7;
    for (uint64_t k = end; k < home; k++)
        ukl_w_st8(t, out + k, 0u);
    ukl_w_st32(t, out + home, (uint32_t)kw);
    ukl_w_st32(t, out + home + 4u, (uint32_t)fw);
    ukl_w_st32(t, out + home + 8u, (uint32_t)pcount);
    ukl_w_st32(t, out + home + 12u, (uint32_t)nfaults);
    uint64_t presence = ukl_w_part(t, 0u, CLIF_W_PART_PRESENCE);
    for (uint64_t k = 0u; k < kw + fw; k++)
        ukl_w_st64(t, out + home + 16u + 8u * k, ukl_w_ld64(t, presence + 8u * k));
    m[f + UKL_T2_F_HOME] = (uint32_t)home;
    m[f + UKL_T2_F_WORDS] = (uint32_t)(kw + fw);
    m[f + UKL_T2_F_COUNT] = (uint32_t)pcount;
    m[f + UKL_T2_F_FAULTS] = (uint32_t)(home + 16u + 8u * (kw + fw) * pcount);
    uint32_t nlines = (uint32_t)((lines_len + UKL_T2_LINE_BYTES - 1u) / UKL_T2_LINE_BYTES);
    m[UKL_T2_NLINES] = nlines;
    m[UKL_T2_FIN_TARGET] = count + nlines;
    return true;
}

// The tape finished: every block's pieces and the newline index written.
UKL_INLINE void ukl_t2f_finished(UKL_PRIVATE UklPh* r)
{
    if (ukl_t2f_arrive(r, UKL_T2_G_FIN, r->m[UKL_T2_FIN_TARGET]))
        ukl_atomic_store(&r->m[UKL_T2_DONE], 1u);
}

// FIN2(b), B's leaf: block `b`'s side lists laid where they go in the tape (`lay`'s bytes, a byte a store), their part
// starts, its faults in the ERRORS part and the presence, its own presence words.
UKL_ONCE void ukl_t2f_fin2(UKL_PRIVATE UklPh* r, uint32_t b, UklPhPool before)
{
    UKL_GLOBAL const uint8_t* t = r->t;
    UklPhPool m = r->m;
    uint32_t f = UKL_T2_F, count = m[UKL_T2_NB];
    UklPhPool mine = ukl_ph_leaf(r, UKL_T2_TB, b);
    uint32_t rows = ukl_t2f_rows(r, b);
    uint64_t out = ukl_w_part(t, 0u, CLIF_W_PART_OUT), area = ukl_w_area_of(t, 0u, b), room = ukl_w_room_of(t, 0u, b);
    uint64_t laid_before = (uint64_t)before[0] + before[1] + before[2] + before[3];
    uint64_t laid_at = ukl_w_part(t, 0u, CLIF_W_PART_LAID_AT) + (uint64_t)b * CLIF_W_LAID_AT;
    uint64_t laid0 = m[f + UKL_T2_F_LAID0];
    uint32_t subs = (rows + CLIF_W_BLOCK - 1u) >> 8;
    uint64_t in_block = 0u;
    for (uint32_t q = 0u; q < 4u; q++) {
        UklWList l = ukl_w_list(t, area, q);
        uint64_t vw = ukl_w_get32(t, 0u, CLIF_W_AT_VW + 4u * q), len = mine[q];
        uint64_t at = out + m[f + UKL_T2_F_TAIL + q] + before[q];
        if (l.count != 0u) {
            uint32_t k = 0u;
            for (uint32_t sub = 0u; sub < subs; sub++) {
                while (k < l.count && ukl_w_ld16(t, l.js + 2u * (uint64_t)k) >> 8 == sub)
                    k++;
                ukl_t2f_put_bytes(t, at + 2u * (uint64_t)sub, k, 2u);
            }
            uint64_t offsets = at + 2u * (uint64_t)subs;
            for (uint32_t j = 0u; j < l.count; j++)
                ukl_w_st8(t, offsets + j, ukl_w_ld16(t, l.js + 2u * (uint64_t)j) & 0xffu);
            uint64_t values = offsets + l.count;
            for (uint32_t j = 0u; j < l.count; j++)
                ukl_t2f_put_bytes(t, values + (uint64_t)j * vw, ukl_w_ld64(t, l.vs + 8u * (uint64_t)j), (uint32_t)vw);
        }
        // Its laid part's entry (the laid bytes in block order, each block's lists in turn), and its part start.
        ukl_w_st32(t, laid_at + 8u * q, (uint32_t)(laid0 + laid_before + in_block));
        ukl_w_st32(t, laid_at + 8u * q + 4u, (uint32_t)len);
        in_block += len;
        uint64_t starts = out + m[f + UKL_T2_F_TAIL + 4u + q];
        ukl_w_st32(t, starts + 4u * (uint64_t)b, before[q]);
        if (b + 1u == count)
            ukl_w_st32(t, starts + 4u * (uint64_t)count, before[q] + (uint32_t)len);
    }
    // Its faults, in row order after the blocks' before it: in the ERRORS part and the presence.
    UklWList codes = ukl_w_list(t, area, 0u);
    uint64_t errors = ukl_w_part(t, 0u, CLIF_W_PART_ERRORS) + m[f + UKL_T2_F_ERRORS0] + 4u * (uint64_t)before[4];
    uint64_t faults = out + m[f + UKL_T2_F_FAULTS] + 4u * (uint64_t)before[4];
    uint32_t low = 0u, k = 0u;
    for (uint32_t j = 0u; j < rows; j++) {
        uint32_t kf = ukl_t2f_kind_field(t, room, codes, j, &low);
        if ((kf & 0x7fffu) == 0u || ((kf >> 15) & 1u) != 0u) {
            ukl_w_st32(t, errors + 4u * (uint64_t)k, b * CLIF_W_Z + j);
            ukl_w_st32(t, faults + 4u * (uint64_t)k, b * CLIF_W_Z + j);
            k++;
        }
    }
    // Its own presence words, where blocks are kept.
    uint32_t words = m[f + UKL_T2_F_WORDS];
    if (m[f + UKL_T2_F_COUNT] > 1u) {
        uint64_t from = ukl_w_part(t, 0u, CLIF_W_PART_PRESENCE) + ((uint64_t)b + 1u) * 8u * words;
        uint64_t to = out + m[f + UKL_T2_F_HOME] + 16u + ((uint64_t)b + 1u) * 8u * words;
        for (uint32_t w = 0u; w < words; w++)
            ukl_w_st64(t, to + 8u * w, ukl_w_ld64(t, from + 8u * w));
    }
    ukl_t2f_finished(r);
}

// LINES(k): bytes `512k..` of the newline index into the tail.
UKL_ONCE void ukl_t2f_lines(UKL_PRIVATE UklPh* r, uint32_t k)
{
    UKL_GLOBAL const uint8_t* t = r->t;
    uint64_t len = ukl_w_len(t, 0u, CLIF_W_PART_LINES), at = (uint64_t)k * UKL_T2_LINE_BYTES;
    uint64_t n = len - at < UKL_T2_LINE_BYTES ? len - at : UKL_T2_LINE_BYTES;
    uint64_t out = ukl_w_part(t, 0u, CLIF_W_PART_OUT) + r->m[UKL_T2_F + UKL_T2_F_TAIL + 8u];
    ukl_t2f_copy(t, out + at, ukl_w_part(t, 0u, CLIF_W_PART_LINES) + at, n);
    ukl_t2f_finished(r);
}

// Every block ended (`end_middle`): `finish_blocks`' checks and the last node's slot; then each block final.
UKL_ONCE void ukl_t2f_ended(UKL_PRIVATE UklPh* r)
{
    UKL_GLOBAL const uint8_t* t = r->t;
    UklPhPool m = r->m;
    uint32_t n = m[UKL_T2_NODES];
    ukl_wmid_ended(t, 0u, n, m[UKL_T2_LAST_START]);
    if (ukl_w_get32(t, 0u, CLIF_W_AT_BAD) != 0u || ukl_w_get32(t, 0u, CLIF_W_AT_OPEN_LEN) != 0u || ukl_w_is_z(t, 0u)) {
        ukl_t2f_fail(r, 6u);
        return;
    }
    if (n != 0u && clif_w_put(t, 0u, 0u, n - 1u, 1u) != 0u) {
        ukl_t2f_fail(r, 7u);
        return;
    }
    // The rooms the blocks write into at once: the free list (a side area a block, in block order), the laid parts'.
    uint32_t nb = m[UKL_T2_NB];
    if (ukl_w_room(t, 0u, CLIF_W_PART_FREE, ukl_w_len(t, 0u, CLIF_W_PART_FREE) + 4u * (uint64_t)nb) != 0u
        || ukl_w_room(t, 0u, CLIF_W_PART_LAID_AT, (uint64_t)nb * CLIF_W_LAID_AT) != 0u) {
        ukl_t2f_fail(r, 4u);
        return;
    }
    ukl_atomic_store(&m[UKL_T2_ENDED], 1u);
}


// The rows' and F's items: phase `ph`'s item `c` (a block, or a chunk for Part 2b and Part 2c).
UKL_INLINE void ukl_t2_finish_item(UKL_PRIVATE UklPh* r, uint32_t ph, uint32_t c)
{
    UklPhPool m = r->m;
    UKL_GLOBAL const uint8_t* t = r->t;
    uint32_t nb = m[UKL_T2_NB];
    if (ph == UKL_T2_PH_MAKE) {
        if (ukl_wmid_make_block(t, 0u, c) != 0u)
            ukl_t2f_fail(r, 9u);
        if (c == 0u && ukl_wmid_made(t, 0u, nb) != 0u)
            ukl_t2f_fail(r, 10u);
    } else if (ph == UKL_T2_PH_PART2B) {
        uint32_t n = r->n, size = m[UKL_T2_SIZE], a = c * size, b = a + size < n + 1u ? a + size : n + 1u, chunks = ukl_t2_chunks(r);
        UKL_GLOBAL const uint32_t* at = r->arrays + ukl_t2_at(m, UKL_T2_O_AT);
        uint32_t places = ukl_t2_places();
        if (ukl_t2_place(at, c) >= places)
            return;
        UKL_GLOBAL uint32_t* room = r->f2 + UKL_WMID_FRAME * 5u * (a + c);
        uint32_t x = ukl_t2_write(r->src, r->starts, n, r->len, t, c, a, b, ukl_ph_sum(r, UKL_T2_TBR, c), ukl_ph_leaf(r, UKL_T2_TBR, c),
                                  (UKL_GLOBAL const uint32_t*)ukl_ph_node(r, UKL_T2_TBR, 0u), chunks, r->arrays + ukl_t2_at(m, UKL_T2_O_OPENS),
                                  r->rets + c * ukl_t2_depth(), (UKL_GLOBAL const uint32_t*)ukl_ph_node(r, UKL_T2_TPART1, 0u), at,
                                  r->arrays + ukl_t2_at(m, UKL_T2_O_FRAMES), ukl_ph_leaf(r, UKL_T2_TPART1, c), room, r->arrays + ukl_t2_at(m, UKL_T2_O_KEPT));
        // At its end; the file's end only in the last chunk the walk reaches.
        bool fine = x == 0u || (x == 1u && (c + 1u == chunks || ukl_t2_place(at, c + 1u) >= places));
        if (!fine) {
            ukl_atomic_min(&m[UKL_T2_STOPPED], c);
            ukl_t2f_fail(r, 20u + x);
        }
    } else if (ph == UKL_T2_PH_PART2C) {
        // Its nodes: from its first to the next chunk's.
        UKL_GLOBAL const uint32_t* at = r->arrays + ukl_t2_at(m, UKL_T2_O_AT);
        uint32_t n = m[UKL_T2_NODES], from = ukl_t2_first_node(at, c), to = c + 1u < ukl_t2_chunks(r) ? ukl_t2_first_node(at, c + 1u) : n;
        ukl_wmid_place(t, 0u, r->arrays + ukl_t2_at(m, UKL_T2_O_KEPT), from < n ? from : n, to < n ? to : n);
    } else if (ph == UKL_T2_PH_END) {
        ukl_wmid_end_block(t, 0u, c);
        if (ukl_t2f_arrive(r, UKL_T2_G_END, nb))
            ukl_t2f_ended(r);
    } else if (ph == UKL_T2_PH_FIN) {
        ukl_t2f_fin(r, c);
    } else if (ph == UKL_T2_PH_TAIL) {
        if (ukl_t2f_tail(r))
            ukl_atomic_store(&m[UKL_T2_TAILED], 1u);
    } else if (c < nb) {
        ukl_t2f_fin2(r, c, ukl_ph_sum(r, UKL_T2_TB, c));
    } else {
        ukl_t2f_lines(r, c - nb);
    }
}

// ---- 16z by phases --------------------------------------------------------------------------------------------

// The finished tape: the writer's region's OUT part.
UKL_INLINE UKL_GLOBAL const uint8_t* ukl_t2z_tape(UKL_PRIVATE UklPh* r)
{
    return r->t + ukl_z16_u32(r->t, ukl_w_part_field(CLIF_W_PART_OUT, CLIF_W_AT_P_AT));
}

// The 16z fields (`head::Z`) of a tape of placement `p` whose pieces store `total` bytes: its part starts,
// checkpoints, newline index, piece starts, lengths, kinds, end.
UKL_INLINE void ukl_t2z_fields(UKL_PRIVATE const UklZ16P* p, uint32_t total, UKL_PRIVATE uint32_t* f)
{
    uint32_t np = 4u * p->count;
    f[0] = ukl_z16_round4(UKL_Z16_HEAD + total);
    f[1] = f[0] + (p->lines - p->parts[0]);
    uint32_t ck = p->count == 0u ? 0u : (p->count - 1u) * (UKL_Z16_Z / UKL_Z16_K) * p->cw + (ukl_z16_rows(p, p->count - 1u) + UKL_Z16_K - 1u) / UKL_Z16_K * p->cw;
    f[2] = f[1] + ck + 8u;
    uint32_t lines = p->end - 8u - p->lines;
    f[3] = ukl_z16_round4(f[2] + lines + 8u);
    f[4] = f[3] + 4u * np;
    f[5] = f[4] + 4u * np;
    f[6] = f[5] + np;
}

// The tail's runs of `UKL_Z16_COPY` bytes: the part starts', then the newline index's.
UKL_INLINE uint32_t ukl_t2z_copies(UKL_PRIVATE const UklZ16P* p)
{
    uint32_t lines = p->end - 8u - p->lines;
    return (p->lines - p->parts[0] + UKL_Z16_COPY - 1u) / UKL_Z16_COPY + (lines + UKL_Z16_COPY - 1u) / UKL_Z16_COPY;
}

// A piece's hash (equal bytes, equal hash): its words' (four bytes, from its two spans), each mixed with its place and
// summed across the group's lanes, with its length.
UKL_INLINE uint32_t ukl_t2z_hash(UklLz4Spans s, uint32_t n, uint32_t lane __UKL_PARAMS)
{
    uint32_t h = 0u;
    for (uint32_t k = lane; 4u * k < n; k += UKL_SIMD_WIDTH) {
        uint32_t w = 0u;
        for (uint32_t i = 0u; i < 4u && 4u * k + i < n; i++)
            w |= (uint32_t)ukl_lz4e_byte(s, 4u * k + i) << (8u * i);
        uint32_t x = (w ^ (k * 0x9e3779b9u)) * 0x85ebca6bu;
        h += x ^ (x >> 13);
    }
    h = ukl_sg_sum(h __UKL_ARGS) + n * 0xc2b2ae35u;
    return h ^ (h >> 16);
}

// Phase `ph`'s items: the pieces (or their chunks), once the tape is finished; ZP4's the pieces, the head, the tail's
// runs.
UKL_INLINE uint32_t ukl_t2z_items(UKL_PRIVATE UklPh* r, uint32_t ph)
{
    UklPhPool m = r->m;
    if (ukl_atomic_poll(&m[UKL_PH_FAIL]) != 0u || ukl_atomic_poll(&m[UKL_T2_DONE]) != 1u)
        return 0u;
    if (ph == UKL_T2_PH_ZP1 || ph == UKL_T2_PH_ZF)
        return m[UKL_T2_NP];
    if (ph == UKL_T2_PH_ZP4) {
        UklZ16P p = ukl_z16_placement(ukl_t2z_tape(r));
        return m[UKL_T2_NP] + 1u + ukl_t2z_copies(&p);
    }
    return m[UKL_T2_ZCHUNKS];
}

// ZP1 (group items), piece `j`: its bytes' number, its hash's key (where it can repeat), its LZ4 block's length where
// it saves a tenth (`NONE` else); its item for the sort (key, piece, whether it can repeat).
UKL_INLINE void ukl_t2z_zp1(UKL_PRIVATE UklPh* r, uint32_t j, uint32_t lane __UKL_PARAMS)
{
    UklPhPool m = r->m;
    UKL_GLOBAL const uint8_t* t = ukl_t2z_tape(r);
    UklZ16P p = ukl_z16_placement(t);
    if (4u * p.count != m[UKL_T2_NP]) {
        if (lane == 0u)
            ukl_t2f_fail(r, 30u);
        return;
    }
    uint32_t raw = 0u;
    UklLz4Spans s = ukl_z16_piece(t, &p, j, &raw);
    uint32_t h = ukl_t2z_hash(s, raw, lane __UKL_ARGS);
    uint32_t len = UKL_NONE;
    if (raw >= UKL_Z16_LZ4_MIN)
        len = ukl_lz4_encode2_sg(s, raw, r->z, raw * 9u / 10u, false, r->table, lane __UKL_ARGS);
    if (lane == 0u) {
        bool keyed = raw >= UKL_T2_REPEAT_MIN;
        UKL_GLOBAL uint32_t* items = r->arrays + ukl_t2_at(m, UKL_T2_O_ZITEMS);
        r->arrays[ukl_t2_at(m, UKL_T2_O_ZR) + j] = raw;
        r->arrays[ukl_t2_at(m, UKL_T2_O_ZL) + j] = len;
        items[3u * j] = keyed ? h & 0xffffu : 0u;
        items[3u * j + 1u] = j;
        items[3u * j + 2u] = keyed ? 1u : 0u;
    }
}

// ZP4 (group items): piece `j` at its place (its LZ4 block made again, written; its bytes; or the piece it repeats),
// its block's checkpoints with its first piece; then the head, its pads and the piece index; then the tail's runs.
UKL_INLINE void ukl_t2z_zp4(UKL_PRIVATE UklPh* r, uint32_t i, uint32_t lane __UKL_PARAMS)
{
    UklPhPool m = r->m;
    UKL_GLOBAL const uint8_t* t = ukl_t2z_tape(r);
    UKL_GLOBAL uint8_t* z = r->z;
    UklZ16P p = ukl_z16_placement(t);
    uint32_t np = m[UKL_T2_NP], f[7];
    ukl_t2z_fields(&p, ukl_ph_total(r, UKL_T2_TZ3)[0], f);
    if (f[6] > m[UKL_T2_ZROOM]) {
        if (lane == 0u)
            ukl_t2f_fail(r, 31u);
        return;
    }
    UKL_GLOBAL const uint32_t* stored = r->arrays + ukl_t2_at(m, UKL_T2_O_ZSTORED);
    UKL_GLOBAL const uint32_t* start = r->arrays + ukl_t2_at(m, UKL_T2_O_ZSTART);
    UKL_GLOBAL const uint32_t* kind = r->arrays + ukl_t2_at(m, UKL_T2_O_ZKIND);
    if (i < np) {
        uint32_t raw = 0u;
        UklLz4Spans s = ukl_z16_piece(t, &p, i, &raw);
        UKL_GLOBAL uint8_t* to = z + UKL_Z16_HEAD + start[i];
        if (kind[i] == UKL_T2_ZLZ4) {
            if (ukl_lz4_encode2_sg(s, raw, to, stored[i], true, r->table, lane __UKL_ARGS) != stored[i])
                if (lane == 0u)
                    ukl_t2f_fail(r, 32u);
        } else if (kind[i] == UKL_T2_ZREPEAT) {
            if (lane == 0u)
                ukl_z16_put32(to, r->arrays[ukl_t2_at(m, UKL_T2_O_ZREP) + i]);
        } else {
            ukl_z16_copy(s, raw, to, lane);
        }
        uint32_t b = i / 4u;
        if (i % 4u == 0u) {
            uint32_t n = (ukl_z16_rows(&p, b) + UKL_Z16_K - 1u) / UKL_Z16_K * p.cw;
            ukl_z16_copy1(t + ukl_z16_column(&p, b, 4u), n, z + f[1] + b * (UKL_Z16_Z / UKL_Z16_K) * p.cw, lane);
        }
    } else if (i == np) {
        uint32_t at = UKL_Z16_HEAD + ukl_ph_total(r, UKL_T2_TZ3)[0], lines = p.end - 8u - p.lines;
        for (uint32_t k = lane; k < UKL_Z16_HEAD; k += UKL_SIMD_WIDTH) {
            uint32_t w = (k - UKL_Z16_HZ) / 4u;
            z[k] = k == 7u ? (uint8_t)'Z' : k < UKL_Z16_HZ ? t[k] : w < 7u ? (uint8_t)(f[w] >> (8u * ((k - UKL_Z16_HZ) % 4u))) : 0u;
        }
        ukl_z16_zeros(z + at, f[0] - at, lane);
        ukl_z16_zeros(z + f[2] - 8u, 8u, lane);
        ukl_z16_zeros(z + f[2] + lines, f[3] - f[2] - lines, lane);
        for (uint32_t j = lane; j < np; j += UKL_SIMD_WIDTH) {
            ukl_z16_put32(z + f[3] + 4u * j, start[j]);
            ukl_z16_put32(z + f[4] + 4u * j, stored[j]);
            z[f[5] + j] = (uint8_t)kind[j];
        }
        if (lane == 0u)
            m[UKL_T2_ZEND] = f[6];
    } else {
        uint32_t k = i - np - 1u, parts = p.lines - p.parts[0], na = (parts + UKL_Z16_COPY - 1u) / UKL_Z16_COPY;
        uint32_t from = 0u, to = 0u, n = 0u;
        if (k < na) {
            from = p.parts[0] + k * UKL_Z16_COPY;
            to = f[0] + k * UKL_Z16_COPY;
            n = parts - k * UKL_Z16_COPY;
        } else {
            uint32_t x = (k - na) * UKL_Z16_COPY;
            from = p.lines + x;
            to = f[2] + x;
            n = p.end - 8u - p.lines - x;
        }
        ukl_z16_copy1(t + from, n < UKL_Z16_COPY ? n : UKL_Z16_COPY, z + to, lane);
    }
}

// 16z's lane items: the sort (ZS), the heads (ZH), each piece's first like it (ZF), the stored bytes (ZP3) and their
// places (ZP3W), each over chunk `c` (of the sorted items, or of the pieces by number).
UKL_INLINE void ukl_t2z_item(UKL_PRIVATE UklPh* r, uint32_t ph, uint32_t c)
{
    UklPhPool m = r->m;
    uint32_t np = m[UKL_T2_NP], size = m[UKL_T2_SIZE], a = c * size, b = a + size < np ? a + size : np;
    UKL_GLOBAL uint32_t* items = r->arrays + ukl_t2_at(m, UKL_T2_O_ZITEMS);
    UKL_GLOBAL uint32_t* rep = r->arrays + ukl_t2_at(m, UKL_T2_O_ZREP);
    if (ph == UKL_T2_PH_ZH) {
        // The last head's place in the chunk (a run of like keys starts at a head).
        UklPhPool leaf = ukl_ph_leaf(r, UKL_T2_TZH, c);
        uint32_t v = UKL_NONE;
        for (uint32_t x = a; x < b; x++)
            if (x == 0u || items[3u * (x - 1u)] != items[3u * x])
                v = x;
        leaf[0] = 0u;
        leaf[1] = v;
        ukl_ph_up(r, UKL_T2_TZH, c);
    } else if (ph == UKL_T2_PH_ZP3) {
        UKL_GLOBAL const uint32_t* zr = r->arrays + ukl_t2_at(m, UKL_T2_O_ZR);
        UKL_GLOBAL const uint32_t* zl = r->arrays + ukl_t2_at(m, UKL_T2_O_ZL);
        UKL_GLOBAL uint32_t* stored = r->arrays + ukl_t2_at(m, UKL_T2_O_ZSTORED);
        UKL_GLOBAL uint32_t* kind = r->arrays + ukl_t2_at(m, UKL_T2_O_ZKIND);
        uint32_t sum = 0u;
        for (uint32_t j = a; j < b; j++) {
            uint32_t k = rep[j] != j ? UKL_T2_ZREPEAT : zl[j] != UKL_NONE ? UKL_T2_ZLZ4 : UKL_T2_ZRAW;
            uint32_t n = k == UKL_T2_ZREPEAT ? 4u : k == UKL_T2_ZLZ4 ? zl[j] : zr[j];
            kind[j] = k;
            stored[j] = n;
            sum += n;
        }
        ukl_ph_leaf(r, UKL_T2_TZ3, c)[0] = sum;
        ukl_ph_up(r, UKL_T2_TZ3, c);
    } else {
        UKL_GLOBAL const uint32_t* stored = r->arrays + ukl_t2_at(m, UKL_T2_O_ZSTORED);
        UKL_GLOBAL uint32_t* start = r->arrays + ukl_t2_at(m, UKL_T2_O_ZSTART);
        uint32_t at = ukl_ph_sum(r, UKL_T2_TZ3, c)[0];
        for (uint32_t j = a; j < b; j++) {
            start[j] = at;
            at += stored[j];
        }
    }
}

// ZF (group items), sorted piece `x`: the first piece of its run of like hashes (from its head: ZH's sum, then its
// chunk's items before it) with the same bytes, compared by the group's lanes together; itself where none is.
UKL_INLINE void ukl_t2z_zf(UKL_PRIVATE UklPh* r, uint32_t x, uint32_t lane __UKL_PARAMS)
{
    UklPhPool m = r->m;
    UKL_GLOBAL const uint32_t* items = r->arrays + ukl_t2_at(m, UKL_T2_O_ZITEMS);
    uint32_t j = items[3u * x + 1u], e = j;
    if (items[3u * x + 2u] != 0u) {
        UKL_GLOBAL const uint8_t* t = ukl_t2z_tape(r);
        UklZ16P p = ukl_z16_placement(t);
        uint32_t size = m[UKL_T2_SIZE], c = x / size, v = ukl_ph_sum(r, UKL_T2_TZH, c)[1];
        for (uint32_t y = c * size; y <= x; y++)
            if (y == 0u || items[3u * (y - 1u)] != items[3u * y])
                v = y;
        uint32_t nj = 0u;
        UklLz4Spans b = ukl_z16_piece(t, &p, j, &nj);
        for (uint32_t k = v; k < x && e == j; k++) {
            if (items[3u * k + 2u] == 0u)
                continue;
            uint32_t i = items[3u * k + 1u], ni = 0u;
            UklLz4Spans a = ukl_z16_piece(t, &p, i, &ni);
            if (ni != nj)
                continue;
            bool differs = false;
            for (uint32_t q = lane; q < ni && !differs; q += UKL_SIMD_WIDTH)
                differs = ukl_lz4e_byte(a, q) != ukl_lz4e_byte(b, q);
            if (ukl_sg_count(differs __UKL_ARGS) == 0u)
                e = i;
        }
    }
    if (lane == 0u)
        r->arrays[ukl_t2_at(m, UKL_T2_O_ZREP) + j] = e;
}

UKL_INLINE void ukl_ph_item_sg(UKL_PRIVATE UklPh* r, uint32_t ph, uint32_t c, uint32_t lane __UKL_PARAMS)
{
    if (ph == UKL_T2_PH_ZP1)
        ukl_t2z_zp1(r, c, lane __UKL_ARGS);
    else if (ph == UKL_T2_PH_ZF)
        ukl_t2z_zf(r, c, lane __UKL_ARGS);
    else
        ukl_t2z_zp4(r, c, lane __UKL_ARGS);
}

UKL_INLINE uint32_t ukl_ph_items(UKL_PRIVATE UklPh* r, uint32_t ph)
{
    if (r->refused)
        return 0u;
    if (ukl_t2_sorting(ph))
        return 0u;
    if (ph >= UKL_T2_PH_MAKE && ukl_atomic_poll(&r->m[UKL_T2_REFUSED_AT]) != UKL_T2_NONE)
        return 0u;
    if (ph >= UKL_T2_PH_MAKE && ukl_atomic_poll(&r->m[UKL_PH_FAIL]) != 0u)
        return 0u;
    if (ph >= UKL_T2_PH_ZP1)
        return ukl_t2z_items(r, ph);
    if (ph == UKL_T2_PH_MAKE || ph == UKL_T2_PH_END)
        return r->m[UKL_T2_NB];
    if (ph == UKL_T2_PH_FIN)
        return ukl_atomic_poll(&r->m[UKL_T2_ENDED]) == 1u ? r->m[UKL_T2_NB] : 0u;
    if (ph == UKL_T2_PH_TAIL)
        return ukl_atomic_poll(&r->m[UKL_T2_ENDED]) == 1u ? 1u : 0u;
    if (ph == UKL_T2_PH_PIECES)
        return ukl_atomic_poll(&r->m[UKL_T2_TAILED]) == 1u ? r->m[UKL_T2_NB] + r->m[UKL_T2_NLINES] : 0u;
    return ukl_t2_chunks(r);
}

UKL_INLINE void ukl_ph_item(UKL_PRIVATE UklPh* r, uint32_t ph, uint32_t c)
{
    UklPhPool m = r->m;
    uint32_t n = r->n, size = m[UKL_T2_SIZE], a = c * size, b = a + size < n + 1u ? a + size : n + 1u;
    if (ph == UKL_T2_PH_B) {
        ukl_t2_b_run(r->src, r->starts, n, a, b, ukl_ph_leaf(r, UKL_T2_TBR, c));
        ukl_ph_up(r, UKL_T2_TBR, c);
    } else if (ph == UKL_T2_PH_BW) {
        ukl_t2_b_write(r->src, r->starts, n, a, b, ukl_ph_sum(r, UKL_T2_TBR, c), ukl_ph_leaf(r, UKL_T2_TBR, c), r->arrays + ukl_t2_at(m, UKL_T2_O_ANTI),
                       r->arrays + ukl_t2_at(m, UKL_T2_O_OPENS));
    } else if (ph == UKL_T2_PH_PART1 || ph == UKL_T2_PH_PART2A) {
        // Its levels B's: its sum, its own record, B's tree and its opens' kinds.
        UklPhPool bsum = ukl_ph_sum(r, UKL_T2_TBR, c), bown = ukl_ph_leaf(r, UKL_T2_TBR, c);
        UKL_GLOBAL const uint32_t* bnodes = (UKL_GLOBAL const uint32_t*)ukl_ph_node(r, UKL_T2_TBR, 0u);
        UKL_GLOBAL const uint32_t* opens = r->arrays + ukl_t2_at(m, UKL_T2_O_OPENS);
        UKL_GLOBAL uint8_t* ret = r->rets + c * ukl_t2_depth();
        UKL_GLOBAL uint32_t* frames = r->arrays + ukl_t2_at(m, UKL_T2_O_FRAMES);
        uint32_t leaves = ukl_t2_chunks(r);
        if (ph == UKL_T2_PH_PART1) {
            ukl_t2_part1(r->src, r->starts, n, r->len, r->toks, c, a, b, bsum, bown, bnodes, leaves, opens, ret, frames, ukl_ph_leaf(r, UKL_T2_TPART1, c));
            ukl_ph_up(r, UKL_T2_TPART1, c);
            return;
        }
        if (ukl_t2_part2a(r->src, r->starts, n, r->len, r->toks, c, a, b, bsum, bown, bnodes, leaves, opens, ret,
                          (UKL_GLOBAL const uint32_t*)ukl_ph_node(r, UKL_T2_TPART1, 0u), r->arrays + ukl_t2_at(m, UKL_T2_O_AT), frames)) {
            ukl_atomic_min(&m[UKL_T2_REFUSED_AT], c);
        }
        if (c == 0u) {
            // The file's nodes and its last node's start (Part 1's root), the tape's blocks, 16z's pieces (four a
            // block) and their chunks.
            uint32_t nodes = 0u, last_start = 0u;
            ukl_t2_file(ukl_ph_total(r, UKL_T2_TPART1), &nodes, &last_start);
            m[UKL_T2_NODES] = nodes;
            m[UKL_T2_LAST_START] = last_start;
            uint32_t nb = ukl_t2f_nodes_blocks(nodes);
            m[UKL_T2_NB] = nb;
            m[UKL_T2_NP] = 4u * nb;
            m[UKL_T2_ZCHUNKS] = (4u * nb + size - 1u) / size;
            if (nb > m[UKL_T2_MOST])
                ukl_t2f_fail(r, 8u);
        }
    } else if (ph >= UKL_T2_PH_ZP1) {
        ukl_t2z_item(r, ph, c);
    } else if (ph >= UKL_T2_PH_MAKE) {
        ukl_t2_finish_item(r, ph, c);
    }
}
