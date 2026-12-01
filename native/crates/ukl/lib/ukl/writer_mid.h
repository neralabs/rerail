// ukl/writer_mid.h: format 16's cursor from the middle on the device (decision 0726): `writer16::Cursor<X, true>`'s
// ops, one function each, the bytes they write the same. A cursor writes one chunk of a tape's nodes, from node `n`
// with the frames of the nodes open there, while other cursors write the other chunks at once: every block is made
// before (`State::make_blocks`), and none is settled by a cursor (`finish` makes each final).
//
// Chunks write next to each other in one block, so each cell is stored at its width alone (a byte at a time), never as
// the word with the bytes past it kept that `ukl_w_cell_put` stores. Each side-list entry's row is marked in its
// list's mask (an atomic or, two 32-bit words of each 64-bit word) and the entry kept at its row in `kept` (decision
// 0726's Part 2b: `writer16::kept_at`'s, two words a value); once every chunk is written, Part 2c places each kept
// entry at its rank among its mask's rows (`ukl_wmid_place`).
//
// The frames are the cursor's own, `UKL_WMID_FRAME` words each in `f` (in `UKL_WMID_F` memory) (the node, its children so far, its last child
// or `CLIF_W_NONE`, its start's low and high words), as `Cursor`'s are its `OPEN` bytes each.
#pragma once
#include <ukl/writer.h>

#define UKL_WMID_FRAME 5u
// The frames' address space: a caller's choice (Part 2b's are its thread's own), else the device's memory.
#ifndef UKL_WMID_F
#define UKL_WMID_F UKL_GLOBAL
#endif
// A side area's masks: after its counts and its four lists (`writer16::SIDE_MASKS`).
#define UKL_WMID_SIDE_MASKS (16u + 4u * CLIF_W_SIDE_LIST)

// The cursor's cells are stored through `o`, the region's bytes as plain device memory: nothing reads a cell while
// cursors write (Part 2b), so they need none of the writer's coherent stores (volatile on CUDA: an L2 trip each). The
// state's constants are read once, at `resume`; a block's room and side area from its table entry once a block.
typedef struct UklWMid {
    UKL_GLOBAL const uint8_t* t;
    UKL_GLOBAL uint8_t* o;
    uint64_t s;
    uint64_t room;
    uint64_t area;
    uint32_t hb;
    uint32_t n;
    uint64_t prev_start;
    UKL_WMID_F uint32_t* f;
    uint32_t open_len;
    UKL_GLOBAL uint32_t* kept;
    // The rooms' and side areas' first bytes, a block's stride; each array's escape and width, each column's offset
    // in a room; the code byte's cutoff and the numbers a prefix byte covers; the checkpoints' width.
    uint64_t rooms, sides, table;
    uint64_t esc0, esc1, esc2;
    uint32_t w0, w1, w2;
    uint32_t at1, at2, at3, at4;
    uint32_t cut, per, cw;
} UklWMid;

// Row `j`'s entry of list `q` of block `b` in the kept entries: its first word (`writer16::kept_at`, two words a value).
UKL_INLINE uint64_t ukl_wmid_kept_at(uint32_t b, uint32_t q, uint32_t j) { return 2u * (((uint64_t)b * 4u + q) * CLIF_W_Z + j); }

// `v`'s low `w` bytes at `a`: one store where `a` is aligned to a width of 1, 2, 4 or 8 (every column is: its rows `w`
// apart from a multiple of 8), else a byte at a time. Never a word with the bytes past it kept: cursors write next to
// each other in one block.
UKL_INLINE void ukl_wmid_store(UKL_GLOBAL uint8_t* o, uint64_t a, uint32_t w, uint64_t v)
{
    if (w == 1u) {
        o[a] = (uint8_t)v;
    } else if (w == 2u && (a & 1u) == 0u) {
        *(UKL_GLOBAL uint16_t*)(o + a) = (uint16_t)v;
    } else if (w == 4u && (a & 3u) == 0u) {
        *(UKL_GLOBAL uint32_t*)(o + a) = (uint32_t)v;
    } else if (w == 8u && (a & 7u) == 0u) {
        *(UKL_GLOBAL uint64_t*)(o + a) = v;
    } else {
        for (uint32_t k = 0u; k < w; k++)
            o[a + k] = (uint8_t)(v >> (8u * k));
    }
}

// Block `b`'s room and side area, by its table entry (in 16z a room is any one given back).
UKL_INLINE uint64_t ukl_wmid_room(UKL_PRIVATE const UklWMid* d, uint32_t b) { return d->rooms + ukl_w_ld32(d->t, d->table + (uint64_t)b * CLIF_W_TABLE); }
UKL_INLINE uint64_t ukl_wmid_area(UKL_PRIVATE const UklWMid* d, uint32_t b)
{
    return d->sides + (uint64_t)ukl_w_ld32(d->t, d->table + (uint64_t)b * CLIF_W_TABLE + 4u) * CLIF_W_SIDE_AREA;
}

// Block `b`'s room and side area held.
UKL_INLINE void ukl_wmid_hold(UKL_PRIVATE UklWMid* d, uint32_t b)
{
    d->room = ukl_wmid_room(d, b);
    d->area = ukl_wmid_area(d, b);
    d->hb = b;
}

// Row `j`'s entry `v` in side list `q` of block `b`, its area at `area` (`State::mid_entry`): its row marked in the
// list's mask, the entry kept. Rare (a value past its array's width): a call, not a body at every put.
UKL_RARE void ukl_wmid_entry_at(UKL_GLOBAL uint8_t* o, UKL_GLOBAL uint32_t* kept, uint64_t area, uint32_t b, uint32_t q, uint32_t j, uint64_t v)
{
    uint64_t word = area + UKL_WMID_SIDE_MASKS + (uint64_t)q * (CLIF_W_Z / 8u) + 8u * (uint64_t)(j >> 6);
    uint32_t bit = j & 63u;
    ukl_atomic_or((UKL_GLOBAL uint32_t*)(o + word + (bit >= 32u ? 4u : 0u)), 1u << (bit & 31u));
    uint64_t k = ukl_wmid_kept_at(b, q, j);
    kept[k] = (uint32_t)v;
    kept[k + 1u] = (uint32_t)(v >> 32);
}
UKL_INLINE void ukl_wmid_entry(UKL_PRIVATE UklWMid* d, uint64_t area, uint32_t b, uint32_t q, uint32_t j, uint64_t v)
{
    ukl_wmid_entry_at(d->o, d->kept, area, b, q, j, v);
}

// Row `j`'s value `v` in array `a` (a constant at each call) of block `b` at `room` and `area` (`State::mid_put_x`).
UKL_INLINE void ukl_wmid_put_in(UKL_PRIVATE UklWMid* d, uint64_t room, uint64_t area, uint32_t b, uint32_t a, uint32_t j, uint64_t v)
{
    uint64_t esc = a == 0u ? d->esc0 : a == 1u ? d->esc1 : d->esc2;
    uint32_t w = a == 0u ? d->w0 : a == 1u ? d->w1 : d->w2;
    uint32_t at = a == 0u ? d->at1 : a == 1u ? d->at2 : d->at3;
    if (v >= esc) {
        ukl_wmid_entry(d, area, b, a + 1u, j, v);
        v = esc;
    }
    ukl_wmid_store(d->o, room + at + (uint64_t)j * w, w, v);
}

// In the held block.
UKL_INLINE void ukl_wmid_put(UKL_PRIVATE UklWMid* d, uint32_t a, uint32_t j, uint64_t v) { ukl_wmid_put_in(d, d->room, d->area, d->hb, a, j, v); }

// Row `j`'s code `number` in the held block (`State::mid_code_at`).
UKL_INLINE void ukl_wmid_code(UKL_PRIVATE UklWMid* d, uint32_t j, uint32_t number)
{
    uint32_t cut = d->cut;
    if (number < cut) {
        d->o[d->room + j] = (uint8_t)number;
        return;
    }
    uint32_t past = number - cut;
    d->o[d->room + j] = (uint8_t)(cut + past / d->per);
    ukl_wmid_entry(d, d->area, d->hb, 0u, j, past % d->per);
}

// Row `j`'s checkpoint `start` in the held block.
UKL_INLINE void ukl_wmid_checkpoint(UKL_PRIVATE UklWMid* d, uint32_t j, uint64_t start)
{
    ukl_wmid_store(d->o, d->room + d->at4 + (uint64_t)(j / CLIF_W_K) * d->cw, d->cw, start);
}

// A frame pushed: node `i`, no children, none last, its start.
UKL_INLINE void ukl_wmid_push(UKL_PRIVATE UklWMid* d, uint32_t i, uint64_t start)
{
    UKL_WMID_F uint32_t* f = d->f + d->open_len * UKL_WMID_FRAME;
    f[0] = i;
    f[1] = 0u;
    f[2] = CLIF_W_NONE;
    f[3] = (uint32_t)start;
    f[4] = (uint32_t)(start >> 32);
    d->open_len += 1u;
}

// A cursor from the middle on the state at `s` of region `t` (`Cursor::resume`): its next node `n`, the start of
// node `n - 1`, the frames of the nodes open there already in `f` (`open_len` of them, outermost first), the kept
// entries' room `kept` (every block's rows).
UKL_INLINE UklWMid ukl_wmid_resume(UKL_W_T, uint64_t s, uint32_t n, uint64_t prev_start, UKL_WMID_F uint32_t* f, uint32_t open_len, UKL_GLOBAL uint32_t* kept)
{
    UklWMid d;
    d.t = t;
    d.o = (UKL_GLOBAL uint8_t*)t;
    d.s = s;
    d.rooms = ukl_w_rooms(t, s);
    d.sides = ukl_w_part(t, s, CLIF_W_PART_SIDES);
    d.table = ukl_w_part(t, s, CLIF_W_PART_TABLE);
    d.esc0 = ukl_w_esc(t, s, 0u);
    d.esc1 = ukl_w_esc(t, s, 1u);
    d.esc2 = ukl_w_esc(t, s, 2u);
    d.w0 = (uint32_t)ukl_w_width(t, s, 0u);
    d.w1 = (uint32_t)ukl_w_width(t, s, 1u);
    d.w2 = (uint32_t)ukl_w_width(t, s, 2u);
    d.at1 = (uint32_t)ukl_w_col(t, s, 1u);
    d.at2 = (uint32_t)ukl_w_col(t, s, 2u);
    d.at3 = (uint32_t)ukl_w_col(t, s, 3u);
    d.at4 = (uint32_t)ukl_w_col(t, s, 4u);
    d.cut = ukl_w_get32(t, s, CLIF_W_AT_CUT);
    d.per = ukl_w_get32(t, s, CLIF_W_AT_PER);
    d.cw = ukl_w_get32(t, s, CLIF_W_AT_CW);
    d.n = n;
    d.prev_start = prev_start;
    d.f = f;
    d.open_len = open_len;
    d.kept = kept;
    ukl_wmid_hold(&d, n == 0u ? 0u : (n - 1u) / CLIF_W_Z);
    return d;
}

// The file's first node (`Cursor::first_from_middle`).
UKL_INLINE void ukl_wmid_first(UKL_PRIVATE UklWMid* d, uint32_t number, uint64_t start, bool push)
{
    ukl_wmid_hold(d, 0u);
    ukl_wmid_code(d, 0u, number);
    ukl_wmid_put(d, 1u, 0u, 0u);
    ukl_wmid_checkpoint(d, 0u, start);
    d->prev_start = start;
    d->n = 1u;
    if (push)
        ukl_wmid_push(d, 0u, start);
}

// Node `n` of `number` at `start` in the held block, its block's first where `first` (`Cursor::node`): its row.
UKL_INLINE uint32_t ukl_wmid_node(UKL_PRIVATE UklWMid* d, bool first, uint32_t number, uint64_t start, bool push)
{
    uint32_t i = d->n;
    uint32_t j = i % CLIF_W_Z;
    if (d->open_len != 0u) {
        UKL_WMID_F uint32_t* f = d->f + (d->open_len - 1u) * UKL_WMID_FRAME;
        uint32_t p = f[0], idx = f[1], last = f[2];
        f[1] = idx + 1u;
        f[2] = i;
        if (i - 1u != p) {
            uint64_t v = idx % CLIF_W_K == 0u ? ((uint64_t)(i - p) << 2) | 3u : ((uint64_t)(i - last) << 2) | 1u;
            if (first) {
                // The node before is the block before's last.
                uint32_t b = (i - 1u) / CLIF_W_Z;
                ukl_wmid_put_in(d, ukl_wmid_room(d, b), ukl_wmid_area(d, b), b, 0u, (i - 1u) % CLIF_W_Z, v);
            } else {
                ukl_wmid_put(d, 0u, j - 1u, v);
            }
        }
    }
    ukl_wmid_code(d, j, number);
    ukl_wmid_put(d, 1u, j, start - d->prev_start);
    if (j % CLIF_W_K == 0u)
        ukl_wmid_checkpoint(d, j, start);
    d->prev_start = start;
    d->n = i + 1u;
    if (push)
        ukl_wmid_push(d, i, start);
    return j;
}

// A node opened at `start` (`Cursor::open`).
UKL_INLINE void UklWMid_open(UKL_PRIVATE UklWMid* d, uint32_t number, uint64_t start)
{
    if (d->n == 0u) {
        ukl_wmid_first(d, number, start, true);
    } else if (d->n % CLIF_W_Z == 0u) {
        ukl_wmid_hold(d, d->n / CLIF_W_Z);
        ukl_wmid_node(d, true, number, start, true);
    } else {
        ukl_wmid_node(d, false, number, start, true);
    }
}

// A leaf from `start` to `end` (`Cursor::leaf`).
UKL_INLINE void UklWMid_leaf(UKL_PRIVATE UklWMid* d, uint32_t number, uint64_t start, uint64_t end)
{
    if (d->n == 0u) {
        ukl_wmid_first(d, number, start, false);
        ukl_wmid_put(d, 2u, 0u, end - start);
        return;
    }
    bool first = d->n % CLIF_W_Z == 0u;
    if (first)
        ukl_wmid_hold(d, d->n / CLIF_W_Z);
    uint32_t j = ukl_wmid_node(d, first, number, start, false);
    ukl_wmid_put(d, 2u, j, end - start);
}

// A node of one leaf child, both at once (`Cursor::leaf_in`); never a chunk's first node.
UKL_INLINE void UklWMid_leaf_in(UKL_PRIVATE UklWMid* d, uint32_t number, uint32_t child, uint64_t start, uint64_t cs, uint64_t ce, uint64_t end)
{
    bool first = d->n % CLIF_W_Z == 0u;
    if (first)
        ukl_wmid_hold(d, d->n / CLIF_W_Z);
    uint32_t j = ukl_wmid_node(d, first, number, start, false);
    ukl_wmid_put(d, 2u, j, end - start);
    ukl_wmid_put(d, 0u, j, 2u << 1);
    // The child: the node's first, so no slot of the node before describes it.
    uint32_t cj = j + 1u;
    if (cj == CLIF_W_Z)
        ukl_wmid_hold(d, d->n / CLIF_W_Z);
    cj = cj % CLIF_W_Z;
    ukl_wmid_code(d, cj, child);
    ukl_wmid_put(d, 1u, cj, cs - start);
    if (cj % CLIF_W_K == 0u)
        ukl_wmid_checkpoint(d, cj, cs);
    ukl_wmid_put(d, 2u, cj, ce - cs);
    d->prev_start = cs;
    d->n += 1u;
}

// The innermost open node closed at `end` (`Cursor::close`): its length, and an inner node's size.
UKL_INLINE void UklWMid_close(UKL_PRIVATE UklWMid* d, uint64_t end)
{
    UKL_WMID_F uint32_t* f = d->f + (d->open_len - 1u) * UKL_WMID_FRAME;
    uint32_t i = f[0];
    uint64_t start = (uint64_t)f[3] | ((uint64_t)f[4] << 32);
    d->open_len -= 1u;
    uint32_t j = i % CLIF_W_Z;
    uint32_t size = d->n - i;
    // In the held block, or in a block before, made already.
    uint32_t b = i / CLIF_W_Z;
    uint64_t room = d->room, area = d->area;
    if (b != (d->n - 1u) / CLIF_W_Z) {
        room = ukl_wmid_room(d, b);
        area = ukl_wmid_area(d, b);
    }
    ukl_wmid_put_in(d, room, area, b, 2u, j, end - start);
    if (size > 1u)
        ukl_wmid_put_in(d, room, area, b, 0u, j, (uint64_t)size << 1);
}

// `make_blocks`' block `b` of a fresh format 16 writer (no node, no block made, none given back), every block at once,
// a thread a block: its room its place in the tape, its side area the `b`-th, its table entry, its counts and its
// side lists' masks 0, its presence 0 where kept. Each part's room checked; `ukl_wmid_made` sets their lengths.
UKL_INLINE uint32_t ukl_wmid_make_block(UKL_W_T, uint64_t s, uint32_t b)
{
    uint64_t stride = ukl_w_get32(t, s, CLIF_W_AT_STRIDE);
    uint64_t room = (uint64_t)b * stride + CLIF_W_HEAD16;
    UKL_W_TRY(ukl_w_room(t, s, CLIF_W_PART_OUT, room + stride));
    UKL_W_TRY(ukl_w_room(t, s, CLIF_W_PART_TABLE, ((uint64_t)b + 1u) * CLIF_W_TABLE));
    UKL_W_TRY(ukl_w_room(t, s, CLIF_W_PART_SIDES, ((uint64_t)b + 1u) * CLIF_W_SIDE_AREA));
    bool keep = (ukl_w_get32(t, s, CLIF_W_AT_FLAGS) & 1u) != 0u;
    uint64_t bytes = keep ? ukl_w_presence_bytes(t, s) : 0u;
    if (keep)
        UKL_W_TRY(ukl_w_room(t, s, CLIF_W_PART_PRESENCE, ((uint64_t)b + 2u) * bytes));
    clif_w_zero(t, s, ukl_w_rooms(t, s) + room, stride);
    uint64_t e = ukl_w_entry(t, s, b);
    ukl_w_st32(t, e, (uint32_t)room);
    ukl_w_st32(t, e + 4u, b);
    ukl_w_st32(t, e + 8u, 0u);
    uint64_t area = ukl_w_area_of(t, s, b);
    ukl_w_st64(t, area, 0u);
    ukl_w_st64(t, area + 8u, 0u);
    for (uint32_t w = 0u; w < 4u * CLIF_W_Z / 64u; w++)
        ukl_w_st64(t, area + UKL_WMID_SIDE_MASKS + 8u * (uint64_t)w, 0u);
    if (keep)
        clif_w_zero(t, s, ukl_w_part(t, s, CLIF_W_PART_PRESENCE) + ((uint64_t)b + 1u) * bytes, bytes);
    return 0u;
}

// `make_blocks`' parts once its `nb` blocks are made: their lengths and the blocks' count (one thread, the state's
// fields read by no block's thread). A writer not fresh, or in 16z, is refused as the Rust refuses it.
UKL_INLINE uint32_t ukl_wmid_made(UKL_W_T, uint64_t s, uint32_t nb)
{
    if (ukl_w_is_z(t, s) || ukl_w_get32(t, s, CLIF_W_AT_N) != 0u || ukl_w_get32(t, s, CLIF_W_AT_BLOCKS) != 0u)
        return clif_w_fail(t, s, CLIF_W_OUTSIDE, 0u);
    uint64_t stride = ukl_w_get32(t, s, CLIF_W_AT_STRIDE);
    ukl_w_grow(t, s, CLIF_W_PART_OUT, (uint64_t)nb * stride + CLIF_W_HEAD16);
    ukl_w_grow(t, s, CLIF_W_PART_TABLE, (uint64_t)nb * CLIF_W_TABLE);
    ukl_w_set_len(t, s, CLIF_W_PART_SIDES, (uint64_t)nb * CLIF_W_SIDE_AREA);
    if ((ukl_w_get32(t, s, CLIF_W_AT_FLAGS) & 1u) != 0u)
        ukl_w_grow(t, s, CLIF_W_PART_PRESENCE, ((uint64_t)nb + 1u) * ukl_w_presence_bytes(t, s));
    ukl_w_set32(t, s, CLIF_W_AT_BLOCKS, nb);
    return 0u;
}

// Part 2c (`State::mid_place`): the kept entries of nodes `from..to` each at its rank among its list's mask's rows.
UKL_INLINE void ukl_wmid_place(UKL_W_T, uint64_t s, UKL_GLOBAL const uint32_t* kept, uint32_t from, uint32_t to)
{
    uint32_t i = from;
    while (i < to) {
        uint32_t b = i / CLIF_W_Z, j0 = i % CLIF_W_Z, end = (to < (b + 1u) * CLIF_W_Z ? to : (b + 1u) * CLIF_W_Z) - b * CLIF_W_Z;
        uint64_t area = ukl_w_area_of(t, s, b);
        for (uint32_t q = 0u; q < 4u; q++) {
            uint64_t masks = area + UKL_WMID_SIDE_MASKS + (uint64_t)q * (CLIF_W_Z / 8u);
            UklWList l = ukl_w_list(t, area, q);
            // The rank of row `j0` in the mask, then each row's past it.
            uint32_t k = ukl_popcount64(ukl_w_ld64(t, masks + 8u * (uint64_t)(j0 >> 6)) & (((uint64_t)1 << (j0 & 63u)) - 1u));
            for (uint32_t w = 0u; w < (j0 >> 6); w++)
                k += ukl_popcount64(ukl_w_ld64(t, masks + 8u * (uint64_t)w));
            for (uint32_t j = j0; j < end; j++) {
                if (((ukl_w_ld64(t, masks + 8u * (uint64_t)(j >> 6)) >> (j & 63u)) & 1u) != 0u) {
                    uint64_t x = ukl_wmid_kept_at(b, q, j);
                    ukl_w_st16(t, l.js + 2u * (uint64_t)k, j);
                    ukl_w_st64(t, l.vs + 8u * (uint64_t)k, (uint64_t)kept[x] | ((uint64_t)kept[x + 1u] << 32));
                    k += 1u;
                }
            }
        }
        i = b * CLIF_W_Z + end;
    }
}

// Part 2c's block `b` of `rows` rows, a SIMD group a block (lane `lane`): each side list's kept entries at their ranks
// among its rows, then its count (`ukl_wmid_place` and `ukl_wmid_end_block` in one). The lanes take consecutive rows,
// so their loads of the kept entries and the stores share lines and pages: a thread a block touched as many pages at
// once as there were blocks, and the GB10's translations thrashed (10 s at 200 MB, 2.8 ms at 20 MB). A lane's rank is
// the marked rows before it in the mask word they share (a SIMD group is at most 64 lanes, its rows within a word).
UKL_INLINE void ukl_wmid_place_sg(UKL_W_T, uint64_t s, UKL_GLOBAL const uint32_t* kept, uint32_t b, uint32_t rows, uint32_t lane)
{
    uint64_t area = ukl_w_area_of(t, s, b);
    uint32_t sw = UKL_SIMD_WIDTH;
    uint64_t below = lane == 0u ? 0u : (((uint64_t)1 << lane) - 1u);
    uint64_t span = sw >= 64u ? ~(uint64_t)0 : (((uint64_t)1 << sw) - 1u);
    for (uint32_t q = 0u; q < 4u; q++) {
        uint64_t masks = area + UKL_WMID_SIDE_MASKS + (uint64_t)q * (CLIF_W_Z / 8u);
        UklWList l = ukl_w_list(t, area, q);
        uint32_t base = 0u;
        for (uint32_t r0 = 0u; r0 < CLIF_W_Z; r0 += sw) {
            uint64_t bits = (ukl_w_ld64(t, masks + 8u * (uint64_t)(r0 >> 6)) >> (r0 & 63u)) & span;
            uint32_t j = r0 + lane;
            if (j < rows && ((bits >> lane) & 1u) != 0u) {
                uint32_t k = base + ukl_popcount64(bits & below);
                uint64_t x = ukl_wmid_kept_at(b, q, j);
                ukl_w_st16(t, l.js + 2u * (uint64_t)k, j);
                ukl_w_st64(t, l.vs + 8u * (uint64_t)k, (uint64_t)kept[x] | ((uint64_t)kept[x + 1u] << 32));
            }
            base += ukl_popcount64(bits);
        }
        if (lane == 0u)
            ukl_w_st32(t, area + 4u * (uint64_t)q, base);
    }
}

// `end_middle`'s block `b`, a thread a block: each side list's count, its mask's rows.
UKL_INLINE void ukl_wmid_end_block(UKL_W_T, uint64_t s, uint32_t b)
{
    uint64_t area = ukl_w_area_of(t, s, b);
    for (uint32_t q = 0u; q < 4u; q++) {
        uint64_t masks = area + UKL_WMID_SIDE_MASKS + (uint64_t)q * (CLIF_W_Z / 8u);
        uint32_t c = 0u;
        for (uint32_t w = 0u; w < CLIF_W_Z / 64u; w++)
            c += ukl_popcount64(ukl_w_ld64(t, masks + 8u * (uint64_t)w));
        ukl_w_st32(t, area + 4u * (uint64_t)q, c);
    }
}

// `end_middle`'s state (one thread): `n` nodes, the last one's start, none open, each node final as written.
UKL_INLINE void ukl_wmid_ended(UKL_W_T, uint64_t s, uint32_t n, uint64_t prev_start)
{
    ukl_w_set32(t, s, CLIF_W_AT_N, n);
    ukl_w_set64(t, s, CLIF_W_AT_PREV_START, prev_start);
    ukl_w_set32(t, s, CLIF_W_AT_OPEN_LEN, 0u);
    ukl_w_set32(t, s, CLIF_W_AT_FRONTIER, n);
}
