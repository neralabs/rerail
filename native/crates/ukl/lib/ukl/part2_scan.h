// ukl/part2_scan.h: Part 2b's node structure as a prefix sum (decision 0726, Part 2b design v2: map, prefix sum,
// write). A SIMD group takes a turn of the walk's events, a lane a stretch of them; each node's rank among its
// siblings, its last sibling and its parent, and each close's node, come from one scan of v4's frame summary and a
// walk back over the scan's rounds: the same for any text, no stack spread over the lanes.
//
//   UklFs        the frame summary of a stretch of events (v4's, Part 1's frame words): its depth change `d`, its low
//                point `m` (0 its start), the nodes started at the low point `n`, the last of them and its start.
//   UklFsLane    a lane's levels, in registers: level `j` below the lane's depth now (`j` 0 its own) holds the nodes
//                at that level since it began, the last of them and its start; a level that began before the lane is
//                `full` (its nodes counted from the lane's start). An open adds a level, a close drops one.
//   ukl_fs_scan  the lanes' summaries scanned over the SIMD group, each round's value kept (`UKL_FS_ROUNDS`).
//   ukl_fs_base  a level's nodes and last node before a lane's start: back over whole lanes by the rounds while the
//                stretch stays at the level or above, then into the lane where it stops by its levels as it left
//                them (`UKL_FS_TW` words a level in `tabs`, `UKL_FS_J` levels a lane); or to the turn's start
//                (`below`: the frames open there add theirs).
//
// The caller defines `UKL_FS_J`: the levels a lane's stack holds, more than the depth its events span (a lane of `R`
// records: `R` times the most levels a record opens or closes, and one).
#pragma once

#ifndef UKL_FS_J
#error "ukl/part2_scan.h: UKL_FS_J, the levels a lane's stack holds"
#endif
#if UKL_FS_J > 32
#error "ukl/part2_scan.h: a lane's levels' flags are a word"
#endif

#define UKL_FS_NONE 0xffffffffu
// The rounds kept: a lane's own value, then each round's (2, 4, ... lanes ending at it).
#define UKL_FS_ROUNDS_MAX 7u
// A level's words in a lane's table: its nodes, the last of them, its start.
#define UKL_FS_TW 3u
// The tables' words, for `n` lanes.
#define UKL_FS_TABS(n) (UKL_FS_TW * UKL_FS_J * (n))

typedef struct UklFs {
    int32_t d, m;
    uint32_t n, last, lstart;
} UklFs;

UKL_INLINE UklFs ukl_fs_id()
{
    UklFs x;
    x.d = 0;
    x.m = 0;
    x.n = 0u;
    x.last = UKL_FS_NONE;
    x.lstart = 0u;
    return x;
}

// `a` then `b` (v4's merge): the low point the lower of the two, the nodes at it each side's at it, the last the
// later side's at it.
UKL_INLINE UklFs ukl_fs_then(UklFs a, UklFs b)
{
    UklFs x;
    int32_t bm = a.d + b.m;
    x.d = a.d + b.d;
    x.m = a.m < bm ? a.m : bm;
    bool ina = a.m == x.m, inb = bm == x.m;
    x.n = (ina ? a.n : 0u) + (inb ? b.n : 0u);
    bool lb = inb && b.last != UKL_FS_NONE;
    x.last = lb ? b.last : ina ? a.last : UKL_FS_NONE;
    x.lstart = lb ? b.lstart : ina ? a.lstart : 0u;
    return x;
}

UKL_INLINE UklFs ukl_fs_shuffle(UklFs v, uint32_t from __UKL_PARAMS)
{
    UklFs x;
    x.d = (int32_t)ukl_sg_shuffle((uint32_t)v.d, from __UKL_ARGS);
    x.m = (int32_t)ukl_sg_shuffle((uint32_t)v.m, from __UKL_ARGS);
    x.n = ukl_sg_shuffle(v.n, from __UKL_ARGS);
    x.last = ukl_sg_shuffle(v.last, from __UKL_ARGS);
    x.lstart = ukl_sg_shuffle(v.lstart, from __UKL_ARGS);
    return x;
}

// The inclusive scan of `own` over the SIMD group, each round's value kept in `r` (`r[k]`: the 2^k lanes ending at
// this one, fewer at the group's start): the lanes' to this one's.
UKL_INLINE UklFs ukl_fs_scan(UklFs own, UKL_PRIVATE UklFs* r, uint32_t lane __UKL_PARAMS)
{
    r[0] = own;
    UklFs x = own;
    UKL_UNROLL
    for (uint32_t k = 0u; k + 1u < UKL_FS_ROUNDS_MAX; k++) {
        if ((1u << k) >= UKL_SIMD_WIDTH)
            break;
        uint32_t s = 1u << k;
        UklFs y = ukl_fs_shuffle(x, lane >= s ? lane - s : lane __UKL_ARGS);
        if (lane >= s)
            x = ukl_fs_then(y, x);
        r[k + 1u] = x;
    }
    return x;
}

// The stretch back from lane `lane`'s start (`UKL_SIMD_WIDTH`: the group's end) over whole lanes, by the rounds `r`, while it stays at level `l` or above
// (`l` <= 0, from that start): its summary in `*s`; the first lane it covers (0: it reaches the turn's start, else
// the lane before it dips below `l`). Every lane takes the same steps, whatever the text.
UKL_INLINE uint32_t ukl_fs_back(UKL_PRIVATE const UklFs* r, uint32_t lane, int32_t l, UKL_PRIVATE UklFs* s __UKL_PARAMS)
{
    uint32_t cur = lane;
    UklFs x = ukl_fs_id();
    UKL_UNROLL
    for (int32_t k = (int32_t)UKL_FS_ROUNDS_MAX - 2; k >= 0; k--) {
        // The whole group's round only from past its last lane (the turn's end): from a lane, the rounds below it
        // reach the group's start.
        if ((1u << (uint32_t)k) > UKL_SIMD_WIDTH || ((1u << (uint32_t)k) == UKL_SIMD_WIDTH && lane < UKL_SIMD_WIDTH))
            continue;
        UklFs v = ukl_fs_shuffle(r[k], cur > 0u ? cur - 1u : 0u __UKL_ARGS);
        UklFs t = ukl_fs_then(v, x);
        if (cur > 0u && t.m - t.d >= l) {
            x = t;
            cur = cur >= (1u << (uint32_t)k) ? cur - (1u << (uint32_t)k) : 0u;
        }
    }
    *s = x;
    return cur;
}

// A level's nodes before a lane's start: since the level began (or since the turn's start, `below`: the frame open
// there adds its children), the last of them and its start (`UKL_FS_NONE`: none).
typedef struct UklFsBase {
    uint32_t n, last, lstart;
    bool below;
} UklFsBase;

// Level `l`'s (`l` <= 0, from lane `lane`'s start) nodes before the lane: the whole lanes back by the rounds, then the
// lane where the stretch stops, by its levels at its end in `tabs`.
UKL_INLINE UklFsBase ukl_fs_base(UKL_PRIVATE const UklFs* r, uint32_t lane, int32_t l, UKL_LOCAL const uint32_t* tabs __UKL_PARAMS)
{
    UklFs s;
    uint32_t cur = ukl_fs_back(r, lane, l, &s __UKL_ARGS);
    // The stretch's nodes at the level: its low point there.
    bool at = s.m - s.d == l;
    UklFsBase b;
    b.n = at ? s.n : 0u;
    b.last = at ? s.last : UKL_FS_NONE;
    b.lstart = at ? s.lstart : 0u;
    b.below = cur == 0u;
    if (cur > 0u) {
        // The level, from the end of the lane before: `-l` below the lane's start, which is `s.d` from there.
        int32_t j = -l - s.d;
        if (j >= 0 && j < (int32_t)UKL_FS_J) {
            UKL_LOCAL const uint32_t* e = tabs + UKL_FS_TW * (UKL_FS_J * (cur - 1u) + (uint32_t)j);
            b.n += e[0];
            if (b.last == UKL_FS_NONE) {
                b.last = e[1];
                b.lstart = e[2];
            }
        }
    }
    return b;
}

typedef struct UklFsLane {
    uint32_t kids[UKL_FS_J], last[UKL_FS_J], lstart[UKL_FS_J];
    // Bit `j`: level `j` began before the lane.
    uint32_t full;
    // The depth now and the lowest, from the lane's start.
    int32_t d, m;
} UklFsLane;

UKL_INLINE void ukl_fs_lane_init(UKL_PRIVATE UklFsLane* s)
{
    UKL_UNROLL
    for (uint32_t j = 0u; j < UKL_FS_J; j++) {
        s->kids[j] = 0u;
        s->last[j] = UKL_FS_NONE;
        s->lstart[j] = 0u;
    }
    s->full = 0xffffffffu;
    s->d = 0;
    s->m = 0;
}

// A node at the level now (its number `x`, its start `start`).
UKL_INLINE void ukl_fs_lane_node(UKL_PRIVATE UklFsLane* s, uint32_t x, uint32_t start)
{
    s->kids[0]++;
    s->last[0] = x;
    s->lstart[0] = start;
}

// An open: a level below the last node, begun here.
UKL_INLINE void ukl_fs_lane_open(UKL_PRIVATE UklFsLane* s)
{
    UKL_UNROLL
    for (uint32_t j = UKL_FS_J - 1u; j > 0u; j--) {
        s->kids[j] = s->kids[j - 1u];
        s->last[j] = s->last[j - 1u];
        s->lstart[j] = s->lstart[j - 1u];
    }
    s->kids[0] = 0u;
    s->last[0] = UKL_FS_NONE;
    s->lstart[0] = 0u;
    s->full <<= 1;
    s->d++;
}

// A close: the level now ended, the one above it the level now; the lowest level begun before the lane.
UKL_INLINE void ukl_fs_lane_close(UKL_PRIVATE UklFsLane* s)
{
    UKL_UNROLL
    for (uint32_t j = 0u; j + 1u < UKL_FS_J; j++) {
        s->kids[j] = s->kids[j + 1u];
        s->last[j] = s->last[j + 1u];
        s->lstart[j] = s->lstart[j + 1u];
    }
    s->kids[UKL_FS_J - 1u] = 0u;
    s->last[UKL_FS_J - 1u] = UKL_FS_NONE;
    s->lstart[UKL_FS_J - 1u] = 0u;
    s->full = (s->full >> 1) | (1u << (UKL_FS_J - 1u));
    s->d--;
    if (s->d < s->m)
        s->m = s->d;
}

// Level `j`'s words (below the level now), `j` a lane's own.
UKL_INLINE void ukl_fs_lane_at(UKL_PRIVATE const UklFsLane* s, uint32_t j, UKL_PRIVATE uint32_t* kids, UKL_PRIVATE uint32_t* last, UKL_PRIVATE uint32_t* lstart)
{
    *kids = 0u;
    *last = UKL_FS_NONE;
    *lstart = 0u;
    UKL_UNROLL
    for (uint32_t k = 0u; k < UKL_FS_J; k++)
        if (k == j) {
            *kids = s->kids[k];
            *last = s->last[k];
            *lstart = s->lstart[k];
        }
}

// The lane's summary: its depth change and low point, the nodes at its low point and the last of them.
UKL_INLINE UklFs ukl_fs_lane_sum(UKL_PRIVATE const UklFsLane* s)
{
    UklFs x;
    x.d = s->d;
    x.m = s->m;
    ukl_fs_lane_at(s, (uint32_t)(s->d - s->m), &x.n, &x.last, &x.lstart);
    return x;
}

// The lane's levels at its end into its table (`ukl_fs_base` reads them).
UKL_INLINE void ukl_fs_lane_table(UKL_PRIVATE const UklFsLane* s, UKL_LOCAL uint32_t* tabs, uint32_t lane)
{
    UKL_LOCAL uint32_t* t = tabs + UKL_FS_TW * UKL_FS_J * lane;
    UKL_UNROLL
    for (uint32_t j = 0u; j < UKL_FS_J; j++) {
        t[UKL_FS_TW * j] = s->kids[j];
        t[UKL_FS_TW * j + 1u] = s->last[j];
        t[UKL_FS_TW * j + 2u] = s->lstart[j];
    }
}
