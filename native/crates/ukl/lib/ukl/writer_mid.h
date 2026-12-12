// ukl/writer_mid.h: format 16's cursor from the middle on the device (decision 0726): `writer16::Cursor<X, true>`'s
// ops, one function each, the bytes they write the same. A cursor writes one chunk of a tape's nodes, from node `n`
// with the frames of the nodes open there, while other cursors write the other chunks at once: every block is made
// before (`State::make_blocks`), and none is settled by a cursor (`finish` makes each final).
//
// Chunks write next to each other in one block, so each cell is stored at its width alone (a byte at a time), never as
// the word with the bytes past it kept that `ukl_w_cell_put` stores. Each side-list entry's row is marked in its
// list's mask (an atomic or) and the entry kept in the scratch `kept` at the next place (an atomic add; decision 0726's
// Part 2b: `writer16::kept_init`'s layout); once every chunk is written, Part 2c makes each block's side area for its
// entries (`ukl_wmid_size`) and places each entry at its rank among its mask's rows (`ukl_wmid_place`).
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
// The scratch (`writer16::KEPT_*`, in words): its head (the entries kept so far, their room, the side areas' units
// made, the blocks), each block's four lists' masks (`Z` bits each), then the entries (the node, its list, its value).
#define UKL_WMID_K_COUNT 0u
#define UKL_WMID_K_ROOM 1u
#define UKL_WMID_K_UNITS 2u
#define UKL_WMID_K_BLOCKS 3u
#define UKL_WMID_K_HEAD 4u
#define UKL_WMID_K_LIST (CLIF_W_Z / 32u)
#define UKL_WMID_K_MASKS (4u * UKL_WMID_K_LIST)
#define UKL_WMID_K_ENTRY 4u
// Block `b`'s list `q`'s mask's first word; the entries' first word.
UKL_INLINE uint64_t ukl_wmid_mask(uint32_t b, uint32_t q) { return UKL_WMID_K_HEAD + (uint64_t)b * UKL_WMID_K_MASKS + (uint64_t)q * UKL_WMID_K_LIST; }
UKL_INLINE uint64_t ukl_wmid_pool(UKL_GLOBAL const uint32_t* kept) { return UKL_WMID_K_HEAD + (uint64_t)kept[UKL_WMID_K_BLOCKS] * UKL_WMID_K_MASKS; }

// The cursor's cells are stored through `o`, the region's bytes as plain device memory: nothing reads a cell while
// cursors write (Part 2b), so they need none of the writer's coherent stores (volatile on CUDA: an L2 trip each). The
// state's constants are read once, at `resume`; a block's room from its table entry once a block.
typedef struct UklWMid {
    UKL_GLOBAL const uint8_t* t;
    UKL_GLOBAL uint8_t* o;
    uint64_t s;
    uint64_t room;
    uint32_t hb;
    uint32_t n;
    uint64_t prev_start;
    UKL_WMID_F uint32_t* f;
    uint32_t open_len;
    UKL_GLOBAL uint32_t* kept;
    // The rooms' first byte, the table's; the code byte's cutoff and the numbers a prefix byte covers; the checkpoints'
    // width (the arrays' are constants, `UKL_WMID_W*`).
    uint64_t rooms, table;
    uint32_t cut, per, cw;
    // The write image (`img`, its first node `i0`, `cap` rows; none where `cap` is 0): a SIMD group's nodes' cells
    // gathered in its threadgroup memory, stored by `ukl_wmid_img_flush` a row a lane.
    UKL_LOCAL uint8_t* img;
    uint32_t i0, cap;
} UklWMid;

// `v`'s low `w` bytes at `a`: one store where `a` is aligned to a width of 1, 2, 4 or 8 (every column is: its rows `w`
// apart from a multiple of 8), else a byte at a time. Never a word with the bytes past it kept: cursors write next to
// each other in one block. Its width a constant at every call (the arrays' `UKL_WMID_W*`): one store.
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

// Block `b`'s room, by its table entry (in 16z a room is any one given back).
UKL_INLINE uint64_t ukl_wmid_room(UKL_PRIVATE const UklWMid* d, uint32_t b) { return d->rooms + ukl_w_ld32(d->t, d->table + (uint64_t)b * CLIF_W_TABLE); }

// Block `b`'s room held.
UKL_INLINE void ukl_wmid_hold(UKL_PRIVATE UklWMid* d, uint32_t b)
{
    d->room = ukl_wmid_room(d, b);
    d->hb = b;
}

// Row `j`'s entry `v` in side list `q` of block `b` (`State::mid_entry`): its row marked in the list's mask, the entry
// kept at the next place, past the scratch's room only counted. Rare (a value past its array's width): a call, not a
// body at every put.
UKL_RARE void ukl_wmid_entry_at(UKL_GLOBAL uint32_t* kept, uint32_t b, uint32_t q, uint32_t j, uint64_t v)
{
    ukl_atomic_or(kept + ukl_wmid_mask(b, q) + (j >> 5), 1u << (j & 31u));
    uint32_t k = ukl_atomic_add(kept + UKL_WMID_K_COUNT, 1u);
    if (k < kept[UKL_WMID_K_ROOM]) {
        UKL_GLOBAL uint32_t* e = kept + ukl_wmid_pool(kept) + (uint64_t)k * UKL_WMID_K_ENTRY;
        e[0] = b * CLIF_W_Z + j;
        e[1] = q;
        e[2] = (uint32_t)v;
        e[3] = (uint32_t)(v >> 32);
    }
}
UKL_INLINE void ukl_wmid_entry(UKL_PRIVATE UklWMid* d, uint32_t b, uint32_t q, uint32_t j, uint64_t v)
{
    ukl_wmid_entry_at(d->kept, b, q, j, v);
}

// The arrays' widths, slots, gaps and lengths, the language's (a generated parser's `WIDTHS`, as its Rust's `Fixed`):
// each cell one store of its width at a constant offset in its room. Each put inlined with the state's widths was every
// width's store and a byte loop (63 K of Part 2b's 104 K instructions on the GB10). Part 2c fails a state with other
// widths (`CLIF_W_WIDTHS`).
#ifndef UKL_WMID_W0
#error "<ukl/writer_mid.h> needs the arrays' widths: UKL_WMID_W0, UKL_WMID_W1, UKL_WMID_W2 (the language's WIDTHS)"
#endif
#define UKL_WMID_WA(a) ((a) == 0u ? (uint32_t)(UKL_WMID_W0) : (a) == 1u ? (uint32_t)(UKL_WMID_W1) : (uint32_t)(UKL_WMID_W2))
#define UKL_WMID_ESC(a) (UKL_WMID_WA(a) >= 8u ? ~(uint64_t)0 : ((uint64_t)1 << (8u * UKL_WMID_WA(a))) - 1u)
// Column `r`'s offset in a room (1 slots, 2 gaps, 3 lengths, 4 checkpoints): `Fixed::AT`.
#define UKL_WMID_AT(r) (CLIF_W_Z * ((r) == 1u ? 1u : (r) == 2u ? 1u + UKL_WMID_WA(0u) : (r) == 3u ? 1u + UKL_WMID_WA(0u) + UKL_WMID_WA(1u) \
                                                    : 1u + UKL_WMID_WA(0u) + UKL_WMID_WA(1u) + UKL_WMID_WA(2u)))

// The write image (decision 0726 §34). A lane's cells are its own rows, far from its neighbours': stored where they
// lie, each cell was a memory transaction of its own (Part 2b's 24 ms of 5 at 200 MB on the GB10). A SIMD group's
// lanes make one range of nodes, so each lane puts its cells there in the group's image (by node, from `i0`), and
// the group stores it after, a row a lane: neighbouring lanes, neighbouring cells. The image, `cap` rows: the codes,
// the three arrays, the checkpoints (8 bytes each). A cell of a row outside it is stored where it lies, as before.
// Arrays 0 and 2 of a row may be a later group's (a node still open, the link into the last row): the group stores
// them only where it wrote them, which is where they are not 0 (a link, a size past 1, a length past 0; a cell nobody
// writes stays the 0 its block was made with).
#define UKL_WMID_IMG_COL(a, cap) ((cap) * (1u + ((a) >= 1u ? UKL_WMID_WA(0u) : 0u) + ((a) >= 2u ? UKL_WMID_WA(1u) : 0u)))
#define UKL_WMID_IMG_ROW (1u + UKL_WMID_WA(0u) + UKL_WMID_WA(1u) + UKL_WMID_WA(2u))
#define UKL_WMID_IMG_CK(cap) ((cap) * UKL_WMID_IMG_ROW)
#define UKL_WMID_IMG_BYTES(cap) ((cap) * UKL_WMID_IMG_ROW + ((cap) / CLIF_W_K + 2u) * 8u)

// A cell outside the image, `w` bytes of `v` at `a`: stored where it lies. Rare (a row of a group before, or past the
// image): a call, so each put inlined is the image's store alone.
UKL_RARE void ukl_wmid_far(UKL_GLOBAL uint8_t* o, uint64_t a, uint32_t w, uint64_t v)
{
    for (uint32_t k = 0u; k < w; k++)
        o[a + k] = (uint8_t)(v >> (8u * k));
}

// Row `j` of block `b`'s place in the image, or past its `cap`.
UKL_INLINE uint32_t ukl_wmid_img_at(UKL_PRIVATE const UklWMid* d, uint32_t b, uint32_t j) { return b * CLIF_W_Z + j - d->i0; }

// `w` bytes of `v` into the image at `at`; the image's `w` bytes at `at`.
UKL_INLINE void ukl_wmid_img_put(UKL_LOCAL uint8_t* img, uint32_t at, uint32_t w, uint64_t v)
{
    for (uint32_t k = 0u; k < w; k++)
        img[at + k] = (uint8_t)(v >> (8u * k));
}
UKL_INLINE uint64_t ukl_wmid_img_get(UKL_LOCAL const uint8_t* img, uint32_t at, uint32_t w)
{
    uint64_t v = 0u;
    for (uint32_t k = 0u; k < w; k++)
        v |= (uint64_t)img[at + k] << (8u * k);
    return v;
}

// Row `j`'s value `v` in array `a` (a constant at each call) of block `b` at `room` (`State::mid_put_x`).
UKL_INLINE void ukl_wmid_put_in(UKL_PRIVATE UklWMid* d, uint64_t room, uint32_t b, uint32_t a, uint32_t j, uint64_t v)
{
    uint64_t esc = UKL_WMID_ESC(a);
    uint32_t w = UKL_WMID_WA(a);
    uint32_t at = UKL_WMID_AT(a + 1u);
    if (v >= esc) {
        ukl_wmid_entry(d, b, a + 1u, j, v);
        v = esc;
    }
    uint32_t x = ukl_wmid_img_at(d, b, j);
    if (x < d->cap) {
        ukl_wmid_img_put(d->img, UKL_WMID_IMG_COL(a, d->cap) + x * w, w, v);
        return;
    }
    if (d->cap != 0u) {
        ukl_wmid_far(d->o, room + at + (uint64_t)j * w, w, v);
        return;
    }
    ukl_wmid_store(d->o, room + at + (uint64_t)j * w, w, v);
}

// In the held block.
UKL_INLINE void ukl_wmid_put(UKL_PRIVATE UklWMid* d, uint32_t a, uint32_t j, uint64_t v) { ukl_wmid_put_in(d, d->room, d->hb, a, j, v); }

// Row `j`'s code `number` in the held block (`State::mid_code_at`).
UKL_INLINE void ukl_wmid_code(UKL_PRIVATE UklWMid* d, uint32_t j, uint32_t number)
{
    uint32_t cut = d->cut, x = ukl_wmid_img_at(d, d->hb, j);
    uint8_t c = (uint8_t)number;
    if (number >= cut) {
        uint32_t past = number - cut;
        c = (uint8_t)(cut + past / d->per);
        ukl_wmid_entry(d, d->hb, 0u, j, past % d->per);
    }
    if (x < d->cap)
        d->img[x] = c;
    else if (d->cap != 0u)
        ukl_wmid_far(d->o, d->room + j, 1u, c);
    else
        d->o[d->room + j] = c;
}

// Row `j`'s checkpoint `start` in the held block: at the checkpoints' width, the source's (the state's), a byte at a
// time (a store a width at every place a checkpoint is written was each width's code there).
UKL_INLINE void ukl_wmid_checkpoint(UKL_PRIVATE UklWMid* d, uint32_t j, uint64_t start)
{
    uint32_t x = ukl_wmid_img_at(d, d->hb, j);
    if (x < d->cap) {
        uint32_t row = d->hb * CLIF_W_Z + j;
        ukl_wmid_img_put(d->img, UKL_WMID_IMG_CK(d->cap) + 8u * (row / CLIF_W_K - d->i0 / CLIF_W_K), d->cw, start);
        return;
    }
    uint64_t a = d->room + UKL_WMID_AT(4u) + (uint64_t)(j / CLIF_W_K) * d->cw;
    if (d->cap != 0u) {
        ukl_wmid_far(d->o, a, d->cw, start);
        return;
    }
    for (uint32_t k = 0u; k < d->cw; k++)
        d->o[a + k] = (uint8_t)(start >> (8u * k));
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
// scratch `kept` (`writer16::kept_init`'s).
UKL_INLINE UklWMid ukl_wmid_resume(UKL_W_T, uint64_t s, uint32_t n, uint64_t prev_start, UKL_WMID_F uint32_t* f, uint32_t open_len, UKL_GLOBAL uint32_t* kept)
{
    UklWMid d;
    d.t = t;
    d.o = (UKL_GLOBAL uint8_t*)t;
    d.s = s;
    d.rooms = ukl_w_rooms(t, s);
    d.table = ukl_w_part(t, s, CLIF_W_PART_TABLE);
    d.cut = ukl_w_get32(t, s, CLIF_W_AT_CUT);
    d.per = ukl_w_get32(t, s, CLIF_W_AT_PER);
    d.cw = ukl_w_get32(t, s, CLIF_W_AT_CW);
    d.n = n;
    d.prev_start = prev_start;
    d.f = f;
    d.open_len = open_len;
    d.kept = kept;
    d.img = (UKL_LOCAL uint8_t*)0;
    d.i0 = 0u;
    d.cap = 0u;
    ukl_wmid_hold(&d, n == 0u ? 0u : (n - 1u) / CLIF_W_Z);
    return d;
}

// The image's rows stored, `lane` of a SIMD group (the group's nodes `i0` to `n1`, at most its `cap`): each row's code,
// array 1 and checkpoint; arrays 0 and 2 where not 0. A row a lane: neighbouring lanes' cells neighbour.
UKL_INLINE void ukl_wmid_img_flush(UKL_PRIVATE UklWMid* d, uint32_t n1, uint32_t lane)
{
    uint32_t span = n1 > d->i0 ? n1 - d->i0 : 0u, cap = d->cap;
    span = span < cap ? span : cap;
    uint32_t hb = CLIF_W_NONE;
    uint64_t room = 0u;
    for (uint32_t x = lane; x < span; x += UKL_SIMD_WIDTH) {
        uint32_t row = d->i0 + x, b = row / CLIF_W_Z, j = row % CLIF_W_Z;
        if (b != hb) {
            room = ukl_wmid_room(d, b);
            hb = b;
        }
        d->o[room + j] = d->img[x];
        uint64_t v0 = ukl_wmid_img_get(d->img, UKL_WMID_IMG_COL(0u, cap) + x * UKL_WMID_WA(0u), UKL_WMID_WA(0u));
        uint64_t v2 = ukl_wmid_img_get(d->img, UKL_WMID_IMG_COL(2u, cap) + x * UKL_WMID_WA(2u), UKL_WMID_WA(2u));
        if (v0 != 0u)
            ukl_wmid_store(d->o, room + UKL_WMID_AT(1u) + (uint64_t)j * UKL_WMID_WA(0u), UKL_WMID_WA(0u), v0);
        ukl_wmid_store(d->o, room + UKL_WMID_AT(2u) + (uint64_t)j * UKL_WMID_WA(1u), UKL_WMID_WA(1u), ukl_wmid_img_get(d->img, UKL_WMID_IMG_COL(1u, cap) + x * UKL_WMID_WA(1u), UKL_WMID_WA(1u)));
        if (v2 != 0u)
            ukl_wmid_store(d->o, room + UKL_WMID_AT(3u) + (uint64_t)j * UKL_WMID_WA(2u), UKL_WMID_WA(2u), v2);
        if (j % CLIF_W_K == 0u) {
            uint64_t a = room + UKL_WMID_AT(4u) + (uint64_t)(j / CLIF_W_K) * d->cw;
            uint32_t at = UKL_WMID_IMG_CK(cap) + 8u * (row / CLIF_W_K - d->i0 / CLIF_W_K);
            for (uint32_t k = 0u; k < d->cw; k++)
                d->o[a + k] = d->img[at + k];
        }
    }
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
                ukl_wmid_put_in(d, ukl_wmid_room(d, b), b, 0u, (i - 1u) % CLIF_W_Z, v);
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

// A kind's number in the writer's language (`Cursor::number`): the device's tapes take `ENTRIES`' own numbers, as
// a serial walk with no table (`numbers` empty).
UKL_INLINE uint32_t UklWMid_number(UKL_PRIVATE UklWMid* d, uint32_t number)
{
    (void)d;
    return number;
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
    uint64_t room = b != (d->n - 1u) / CLIF_W_Z ? ukl_wmid_room(d, b) : d->room;
    ukl_wmid_put_in(d, room, b, 2u, j, end - start);
    if (size > 1u)
        ukl_wmid_put_in(d, room, b, 0u, j, (uint64_t)size << 1);
}

// `make_blocks`' block `b` of a fresh format 16 writer (no node, no block made, none given back), every block at once,
// a thread a block: its room its place in the tape, no side area yet (Part 2c makes it), its table entry, its presence 0
// where kept. Each part's room checked; `ukl_wmid_made` sets their lengths.
UKL_INLINE uint32_t ukl_wmid_make_block(UKL_W_T, uint64_t s, uint32_t b)
{
    uint64_t stride = ukl_w_get32(t, s, CLIF_W_AT_STRIDE);
    uint64_t room = (uint64_t)b * stride + CLIF_W_HEAD16;
    UKL_W_TRY(ukl_w_room(t, s, CLIF_W_PART_OUT, room + stride));
    UKL_W_TRY(ukl_w_room(t, s, CLIF_W_PART_TABLE, ((uint64_t)b + 1u) * CLIF_W_TABLE));
    bool keep = (ukl_w_get32(t, s, CLIF_W_AT_FLAGS) & 1u) != 0u;
    uint64_t bytes = keep ? ukl_w_presence_bytes(t, s) : 0u;
    if (keep)
        UKL_W_TRY(ukl_w_room(t, s, CLIF_W_PART_PRESENCE, ((uint64_t)b + 2u) * bytes));
    clif_w_zero(t, s, ukl_w_rooms(t, s) + room, stride);
    uint64_t e = ukl_w_entry(t, s, b);
    ukl_w_st32(t, e, (uint32_t)room);
    ukl_w_st32(t, e + 4u, CLIF_W_NONE);
    ukl_w_st32(t, e + 8u, 0u);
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
    if ((ukl_w_get32(t, s, CLIF_W_AT_FLAGS) & 1u) != 0u)
        ukl_w_grow(t, s, CLIF_W_PART_PRESENCE, ((uint64_t)nb + 1u) * ukl_w_presence_bytes(t, s));
    ukl_w_set32(t, s, CLIF_W_AT_BLOCKS, nb);
    return 0u;
}

// Part 2c's first half (`State::mid_areas`), a thread a block: block `b`'s side area made for its lists' rows (the
// masks), at the next units of SIDES (an atomic add; any order: an area is found by its table entry), its counts and
// room set. A scratch past its room fails the run (`CLIF_W_FULL`): the next is given room for its count.
UKL_INLINE void ukl_wmid_size(UKL_W_T, uint64_t s, UKL_GLOBAL uint32_t* kept, uint32_t b)
{
    if (b == 0u) {
        bool same = true;
        for (uint32_t a = 0u; a < 3u; a++)
            same = same && ukl_w_width(t, s, a) == UKL_WMID_WA(a) && ukl_w_esc(t, s, a) == UKL_WMID_ESC(a);
        for (uint32_t r = 1u; r <= 4u; r++)
            same = same && ukl_w_col(t, s, r) == UKL_WMID_AT(r);
        if (!same) {
            clif_w_fail(t, s, CLIF_W_WIDTHS, 0u);
            return;
        }
    }
    if (kept[UKL_WMID_K_COUNT] > kept[UKL_WMID_K_ROOM]) {
        if (b == 0u)
            clif_w_fail(t, s, CLIF_W_FULL + CLIF_W_PART_SIDES, 0u);
        return;
    }
    uint32_t counts[4];
    uint32_t c = 0u;
    for (uint32_t q = 0u; q < 4u; q++) {
        UKL_GLOBAL const uint32_t* m = kept + ukl_wmid_mask(b, q);
        uint32_t n = 0u;
        for (uint32_t w = 0u; w < UKL_WMID_K_LIST; w++)
            n += ukl_popcount32(m[w]);
        counts[q] = n;
        c = n > c ? n : c;
    }
    uint32_t units = (CLIF_W_SIDE_HEAD + 4u * 10u * c + CLIF_W_SIDE_UNIT - 1u) / CLIF_W_SIDE_UNIT;
    uint32_t at = ukl_atomic_add(kept + UKL_WMID_K_UNITS, units);
    if (ukl_w_room(t, s, CLIF_W_PART_SIDES, ((uint64_t)at + units) * CLIF_W_SIDE_UNIT) != 0u)
        return;
    uint64_t area = ukl_w_part(t, s, CLIF_W_PART_SIDES) + (uint64_t)at * CLIF_W_SIDE_UNIT;
    for (uint32_t q = 0u; q < 4u; q++)
        ukl_w_st32(t, area + 4u * q, counts[q]);
    ukl_w_st32(t, area + 16u, c);
    ukl_w_st32(t, area + 20u, 0u);
    ukl_w_st32(t, ukl_w_entry(t, s, b) + 4u, at);
}

// Part 2c's second half (`State::mid_place`), a thread an entry: kept entry `k` at its rank among its list's mask's
// rows, in its block's area; the first sets SIDES' length.
UKL_INLINE void ukl_wmid_place(UKL_W_T, uint64_t s, UKL_GLOBAL const uint32_t* kept, uint32_t k)
{
    if (k == 0u)
        ukl_w_set_len(t, s, CLIF_W_PART_SIDES, (uint64_t)kept[UKL_WMID_K_UNITS] * CLIF_W_SIDE_UNIT);
    if (k >= kept[UKL_WMID_K_COUNT] || k >= kept[UKL_WMID_K_ROOM])
        return;
    // The size phase laid out no areas: the scratch ran past its room (a run again, larger), or the sides' part did
    // (the state failed). A block's area is then not this run's.
    if (kept[UKL_WMID_K_COUNT] > kept[UKL_WMID_K_ROOM] || ukl_w_get32(t, s, CLIF_W_AT_BAD) != 0u)
        return;
    UKL_GLOBAL const uint32_t* e = kept + ukl_wmid_pool(kept) + (uint64_t)k * UKL_WMID_K_ENTRY;
    uint32_t i = e[0], q = e[1], b = i / CLIF_W_Z, j = i % CLIF_W_Z;
    // Past the side lists: another list's entry kept in the pool (Part 2b's rare tokens), not a side entry.
    if (q >= 4u)
        return;
    UKL_GLOBAL const uint32_t* m = kept + ukl_wmid_mask(b, q);
    uint32_t r = ukl_popcount32(m[j >> 5] & ((1u << (j & 31u)) - 1u));
    for (uint32_t w = 0u; w < (j >> 5); w++)
        r += ukl_popcount32(m[w]);
    UklWList l = ukl_w_list(t, ukl_w_area_of(t, s, b), q);
    ukl_w_st16(t, l.js + 2u * (uint64_t)r, j);
    ukl_w_st64(t, l.vs + 8u * (uint64_t)r, (uint64_t)e[2] | ((uint64_t)e[3] << 32));
}

// `end_middle`'s state (one thread): `n` nodes, the last one's start, none open, each node final as written.
UKL_INLINE void ukl_wmid_ended(UKL_W_T, uint64_t s, uint32_t n, uint64_t prev_start)
{
    ukl_w_set32(t, s, CLIF_W_AT_N, n);
    ukl_w_set64(t, s, CLIF_W_AT_PREV_START, prev_start);
    ukl_w_set32(t, s, CLIF_W_AT_OPEN_LEN, 0u);
    ukl_w_set32(t, s, CLIF_W_AT_FRONTIER, n);
}
