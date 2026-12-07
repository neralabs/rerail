// ukl/blocks.h: the blocks a launch binds, and a reference resolved against them (decision 0749).
//
// No address is ever stored in device memory: not in a block, not in a record, not in a table a kernel reads. A kernel
// is passed whole blocks, as buffers, and nothing else reaches memory. A place in another block is a reference
// (`rerail_blocks::descriptor::Ref`): the block's descriptor in the high 32 bits, the offset from the block's first
// byte in the low 32; 0 is none. A place in the same block is an offset from its first byte.
//
// A kernel that follows references binds `UKL_BLOCKS`: `UKL_BLOCK_SLOTS` buffer rows (`blk0` ...), each a block the
// launch reaches, and one row `blkd` of two words a slot: the block's descriptor, and the bound buffer's offset from
// the block's first byte (a wrap that begins inside its block: a lease's range of its region's buffer begins at the
// region's). An unused slot's descriptor is 0, which no block has. It takes them once (`UKL_BLOCKS_BOUND`), and
// resolves a reference by matching its descriptor against the slots' (`ukl_ref`): the pointer it gives lives in a
// register, never in memory. A launch binds every block its records' references name (`Binds`), so a reference
// resolves to a block the launch bound; one that does not resolves to none (0).

#pragma once
#include <ukl/backend.h>
#include <ukl/clif.h>

// Compile-time 32-bit single-block mode (1 by default; 0 under `--features blocks-64bit`).
// In 32-bit mode every single block is capped at `RERAIL_MAX_BLOCK_BYTES` (`4 GiB - 2 MiB`),
// giving a static proof that any valid byte offset `<= RERAIL_MAX_BLOCK_BYTES` and any
// power-of-two alignment roundup `<= 2 MiB` fits strictly in `uint32_t`.
#ifndef RERAIL_BLOCKS_32BIT
#define RERAIL_BLOCKS_32BIT 1
#endif
#if RERAIL_BLOCKS_32BIT
#define RERAIL_MAX_BLOCK_BYTES 0xFFE00000u
UKL_STATIC_ASSERT((uint64_t)RERAIL_MAX_BLOCK_BYTES + 0x1FFFFFul <= (uint64_t)0xFFFFFFFFu, "32-bit block cap alignment headroom");
UKL_STATIC_ASSERT((RERAIL_MAX_BLOCK_BYTES & 0x3FFFu) == 0u, "32-bit block cap is 16 KiB aligned");
#else
#define RERAIL_MAX_BLOCK_BYTES 0x7FFFFFFFFFE00000ul
#endif

// Overflow-proof address-generation helpers shared across UKL headers.
UKL_INLINE uint32_t ukl_mid_u32(uint32_t lo, uint32_t hi) { return lo + ((hi - lo) >> 1); }
UKL_INLINE bool ukl_add_fits_u32(uint32_t base, uint32_t delta, uint32_t limit) { return base <= limit && delta <= limit - base; }

// The most blocks a launch binds: Metal gives a kernel 31 buffer indices, and `join_run` binds nine of its own and its
// parameters' besides these and `blkd`.
#define UKL_BLOCK_SLOTS 20u

// A kernel of many rows of its own binds fewer slots: `UKL_BLOCKS8` (the label passes) or `UKL_BLOCKS3` (the packed
// batch, `run_batch`), into a `UklBlocks8`, with the same row `blkd` of `UKL_BLOCK_SLOTS` slots, its slots past its
// own unused (descriptor 0). A launch whose blocks are more than its kernel binds is refused on the host.

// The rows of a kernel's blocks, for `UKL_DEFINE_KERNEL`'s argument list.
#define UKL_BLOCKS                                                                                                    \
    RWBUFFER, uint8_t, blk0, "",                                                                                      \
    RWBUFFER, uint8_t, blk1, "",                                                                                      \
    RWBUFFER, uint8_t, blk2, "",                                                                                      \
    RWBUFFER, uint8_t, blk3, "",                                                                                      \
    RWBUFFER, uint8_t, blk4, "",                                                                                      \
    RWBUFFER, uint8_t, blk5, "",                                                                                      \
    RWBUFFER, uint8_t, blk6, "",                                                                                      \
    RWBUFFER, uint8_t, blk7, "",                                                                                      \
    RWBUFFER, uint8_t, blk8, "",                                                                                      \
    RWBUFFER, uint8_t, blk9, "",                                                                                      \
    RWBUFFER, uint8_t, blk10, "",                                                                                     \
    RWBUFFER, uint8_t, blk11, "",                                                                                     \
    RWBUFFER, uint8_t, blk12, "",                                                                                     \
    RWBUFFER, uint8_t, blk13, "",                                                                                     \
    RWBUFFER, uint8_t, blk14, "",                                                                                     \
    RWBUFFER, uint8_t, blk15, "",                                                                                     \
    RWBUFFER, uint8_t, blk16, "",                                                                                     \
    RWBUFFER, uint8_t, blk17, "",                                                                                     \
    RWBUFFER, uint8_t, blk18, "",                                                                                     \
    RWBUFFER, uint8_t, blk19, "",                                                                                     \
    ROBUFFER, uint32_t, blkd, ""

// A launch's blocks, in registers: each slot's bound buffer, and its descriptors' row.
typedef struct UklBlocks {
    CLIF_BLOCK_SPACE uint8_t* b0;
    CLIF_BLOCK_SPACE uint8_t* b1;
    CLIF_BLOCK_SPACE uint8_t* b2;
    CLIF_BLOCK_SPACE uint8_t* b3;
    CLIF_BLOCK_SPACE uint8_t* b4;
    CLIF_BLOCK_SPACE uint8_t* b5;
    CLIF_BLOCK_SPACE uint8_t* b6;
    CLIF_BLOCK_SPACE uint8_t* b7;
    CLIF_BLOCK_SPACE uint8_t* b8;
    CLIF_BLOCK_SPACE uint8_t* b9;
    CLIF_BLOCK_SPACE uint8_t* b10;
    CLIF_BLOCK_SPACE uint8_t* b11;
    CLIF_BLOCK_SPACE uint8_t* b12;
    CLIF_BLOCK_SPACE uint8_t* b13;
    CLIF_BLOCK_SPACE uint8_t* b14;
    CLIF_BLOCK_SPACE uint8_t* b15;
    CLIF_BLOCK_SPACE uint8_t* b16;
    CLIF_BLOCK_SPACE uint8_t* b17;
    CLIF_BLOCK_SPACE uint8_t* b18;
    CLIF_BLOCK_SPACE uint8_t* b19;
    UKL_GLOBAL const uint32_t* d;
} UklBlocks;

#define UKL_BLOCKS8                                                                                                   \
    RWBUFFER, uint8_t, blk0, "",                                                                                      \
    RWBUFFER, uint8_t, blk1, "",                                                                                      \
    RWBUFFER, uint8_t, blk2, "",                                                                                      \
    RWBUFFER, uint8_t, blk3, "",                                                                                      \
    RWBUFFER, uint8_t, blk4, "",                                                                                      \
    RWBUFFER, uint8_t, blk5, "",                                                                                      \
    RWBUFFER, uint8_t, blk6, "",                                                                                      \
    RWBUFFER, uint8_t, blk7, "",                                                                                      \
    ROBUFFER, uint32_t, blkd, ""

#define UKL_BLOCKS3                                                                                                   \
    RWBUFFER, uint8_t, blk0, "",                                                                                      \
    RWBUFFER, uint8_t, blk1, "",                                                                                      \
    RWBUFFER, uint8_t, blk2, "",                                                                                      \
    ROBUFFER, uint32_t, blkd, ""

#define __UKL_BLK(k) (CLIF_BLOCK_SPACE uint8_t*)blk##k
// A kernel's bound blocks (`UKL_BLOCKS`), in registers.
#define UKL_BLOCKS_BOUND                                                                                              \
    ukl_blocks(__UKL_BLK(0), __UKL_BLK(1), __UKL_BLK(2), __UKL_BLK(3), __UKL_BLK(4), __UKL_BLK(5), __UKL_BLK(6),     \
               __UKL_BLK(7), __UKL_BLK(8), __UKL_BLK(9), __UKL_BLK(10), __UKL_BLK(11), __UKL_BLK(12), __UKL_BLK(13), \
               __UKL_BLK(14), __UKL_BLK(15), __UKL_BLK(16), __UKL_BLK(17), __UKL_BLK(18), __UKL_BLK(19), blkd)

UKL_INLINE UklBlocks ukl_blocks(CLIF_BLOCK_SPACE uint8_t* b0, CLIF_BLOCK_SPACE uint8_t* b1, CLIF_BLOCK_SPACE uint8_t* b2,
                                CLIF_BLOCK_SPACE uint8_t* b3, CLIF_BLOCK_SPACE uint8_t* b4, CLIF_BLOCK_SPACE uint8_t* b5,
                                CLIF_BLOCK_SPACE uint8_t* b6, CLIF_BLOCK_SPACE uint8_t* b7, CLIF_BLOCK_SPACE uint8_t* b8,
                                CLIF_BLOCK_SPACE uint8_t* b9, CLIF_BLOCK_SPACE uint8_t* b10, CLIF_BLOCK_SPACE uint8_t* b11,
                                CLIF_BLOCK_SPACE uint8_t* b12, CLIF_BLOCK_SPACE uint8_t* b13, CLIF_BLOCK_SPACE uint8_t* b14,
                                CLIF_BLOCK_SPACE uint8_t* b15, CLIF_BLOCK_SPACE uint8_t* b16, CLIF_BLOCK_SPACE uint8_t* b17,
                                CLIF_BLOCK_SPACE uint8_t* b18, CLIF_BLOCK_SPACE uint8_t* b19, UKL_GLOBAL const uint32_t* d)
{
    UklBlocks s;
    s.b0 = b0;
    s.b1 = b1;
    s.b2 = b2;
    s.b3 = b3;
    s.b4 = b4;
    s.b5 = b5;
    s.b6 = b6;
    s.b7 = b7;
    s.b8 = b8;
    s.b9 = b9;
    s.b10 = b10;
    s.b11 = b11;
    s.b12 = b12;
    s.b13 = b13;
    s.b14 = b14;
    s.b15 = b15;
    s.b16 = b16;
    s.b17 = b17;
    s.b18 = b18;
    s.b19 = b19;
    s.d = d;
    return s;
}

// The first byte of the block of descriptor `desc` as this launch bound it; none (0) where it bound no such block.
// The used slots come first: the search ends at the first unused one.
UKL_INLINE CLIF_BLOCK_SPACE uint8_t* ukl_block(UklBlocks B, uint32_t desc)
{
#define __UKL_BLOCK_SLOT(k)                                                                                           \
    {                                                                                                                 \
        uint32_t e = B.d[2u * k##u];                                                                                  \
        if (e == desc) return B.b##k - B.d[2u * k##u + 1u];                                                           \
        if (e == 0u) return (CLIF_BLOCK_SPACE uint8_t*)0;                                                             \
    }
    __UKL_BLOCK_SLOT(0) __UKL_BLOCK_SLOT(1) __UKL_BLOCK_SLOT(2) __UKL_BLOCK_SLOT(3) __UKL_BLOCK_SLOT(4)
    __UKL_BLOCK_SLOT(5) __UKL_BLOCK_SLOT(6) __UKL_BLOCK_SLOT(7) __UKL_BLOCK_SLOT(8) __UKL_BLOCK_SLOT(9)
    __UKL_BLOCK_SLOT(10) __UKL_BLOCK_SLOT(11) __UKL_BLOCK_SLOT(12) __UKL_BLOCK_SLOT(13) __UKL_BLOCK_SLOT(14)
    __UKL_BLOCK_SLOT(15) __UKL_BLOCK_SLOT(16) __UKL_BLOCK_SLOT(17) __UKL_BLOCK_SLOT(18) __UKL_BLOCK_SLOT(19)
#undef __UKL_BLOCK_SLOT
    return (CLIF_BLOCK_SPACE uint8_t*)0;
}

// The search of `ukl_block_in` over the blocks `BS` (an expression naming a `UklBlocks`): the block of `desc`, or
// none (0). One expression, no call and no variable: for a caller whose blocks are the same in every lane (the
// delta's table), whose search is then the group's wherever it is called, as `ukl_block_in`'s (a call shared with the
// tape's reads, each lane's own blocks) is not.
#define UKL_BLOCK_OF(BS, desc) __UKL_BLOCK_OF_0(BS, desc)
#define __UKL_BLOCK_OF_SLOT(BS, desc, k, rest)                                                                        \
    ((BS).d[2u * k##u] == (desc) ? (BS).b##k - (BS).d[2u * k##u + 1u]                                                \
                                 : (BS).d[2u * k##u] == 0u ? (CLIF_BLOCK_SPACE uint8_t*)0 : (rest))
#define __UKL_BLOCK_OF_0(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 0, __UKL_BLOCK_OF_1(BS, desc))
#define __UKL_BLOCK_OF_1(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 1, __UKL_BLOCK_OF_2(BS, desc))
#define __UKL_BLOCK_OF_2(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 2, __UKL_BLOCK_OF_3(BS, desc))
#define __UKL_BLOCK_OF_3(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 3, __UKL_BLOCK_OF_4(BS, desc))
#define __UKL_BLOCK_OF_4(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 4, __UKL_BLOCK_OF_5(BS, desc))
#define __UKL_BLOCK_OF_5(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 5, __UKL_BLOCK_OF_6(BS, desc))
#define __UKL_BLOCK_OF_6(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 6, __UKL_BLOCK_OF_7(BS, desc))
#define __UKL_BLOCK_OF_7(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 7, __UKL_BLOCK_OF_8(BS, desc))
#define __UKL_BLOCK_OF_8(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 8, __UKL_BLOCK_OF_9(BS, desc))
#define __UKL_BLOCK_OF_9(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 9, __UKL_BLOCK_OF_10(BS, desc))
#define __UKL_BLOCK_OF_10(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 10, __UKL_BLOCK_OF_11(BS, desc))
#define __UKL_BLOCK_OF_11(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 11, __UKL_BLOCK_OF_12(BS, desc))
#define __UKL_BLOCK_OF_12(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 12, __UKL_BLOCK_OF_13(BS, desc))
#define __UKL_BLOCK_OF_13(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 13, __UKL_BLOCK_OF_14(BS, desc))
#define __UKL_BLOCK_OF_14(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 14, __UKL_BLOCK_OF_15(BS, desc))
#define __UKL_BLOCK_OF_15(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 15, __UKL_BLOCK_OF_16(BS, desc))
#define __UKL_BLOCK_OF_16(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 16, __UKL_BLOCK_OF_17(BS, desc))
#define __UKL_BLOCK_OF_17(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 17, __UKL_BLOCK_OF_18(BS, desc))
#define __UKL_BLOCK_OF_18(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 18, __UKL_BLOCK_OF_19(BS, desc))
#define __UKL_BLOCK_OF_19(BS, desc) __UKL_BLOCK_OF_SLOT(BS, desc, 19, (CLIF_BLOCK_SPACE uint8_t*)0)

// `ukl_block` of the blocks at `B` (a kernel's own, in its registers or its private memory): for readers that take
// them by address, as the tape's reads do (`TapeBlocks`).
UKL_INLINE CLIF_BLOCK_SPACE uint8_t* ukl_block_in(UKL_PRIVATE const UklBlocks* B, uint32_t desc)
{
#define __UKL_BLOCK_SLOT_IN(k)                                                                                        \
    {                                                                                                                 \
        uint32_t e = B->d[2u * k##u];                                                                                 \
        if (e == desc) return B->b##k - B->d[2u * k##u + 1u];                                                         \
        if (e == 0u) return (CLIF_BLOCK_SPACE uint8_t*)0;                                                             \
    }
    __UKL_BLOCK_SLOT_IN(0) __UKL_BLOCK_SLOT_IN(1) __UKL_BLOCK_SLOT_IN(2) __UKL_BLOCK_SLOT_IN(3) __UKL_BLOCK_SLOT_IN(4)
    __UKL_BLOCK_SLOT_IN(5) __UKL_BLOCK_SLOT_IN(6) __UKL_BLOCK_SLOT_IN(7) __UKL_BLOCK_SLOT_IN(8) __UKL_BLOCK_SLOT_IN(9)
    __UKL_BLOCK_SLOT_IN(10) __UKL_BLOCK_SLOT_IN(11) __UKL_BLOCK_SLOT_IN(12) __UKL_BLOCK_SLOT_IN(13)
    __UKL_BLOCK_SLOT_IN(14) __UKL_BLOCK_SLOT_IN(15) __UKL_BLOCK_SLOT_IN(16) __UKL_BLOCK_SLOT_IN(17)
    __UKL_BLOCK_SLOT_IN(18) __UKL_BLOCK_SLOT_IN(19)
#undef __UKL_BLOCK_SLOT_IN
    return (CLIF_BLOCK_SPACE uint8_t*)0;
}

// The blocks of a kernel of at most eight slots (`UKL_BLOCKS8`, `UKL_BLOCKS3`): fewer registers, and for a CPU's Rust
// of the kernel fewer bytes a lane. Their row is the same `UKL_BLOCK_SLOTS` slots, its slots past eight unused.
typedef struct UklBlocks8 {
    CLIF_BLOCK_SPACE uint8_t* b0;
    CLIF_BLOCK_SPACE uint8_t* b1;
    CLIF_BLOCK_SPACE uint8_t* b2;
    CLIF_BLOCK_SPACE uint8_t* b3;
    CLIF_BLOCK_SPACE uint8_t* b4;
    CLIF_BLOCK_SPACE uint8_t* b5;
    CLIF_BLOCK_SPACE uint8_t* b6;
    CLIF_BLOCK_SPACE uint8_t* b7;
    UKL_GLOBAL const uint32_t* d;
} UklBlocks8;

UKL_INLINE UklBlocks8 ukl_blocks8(CLIF_BLOCK_SPACE uint8_t* b0, CLIF_BLOCK_SPACE uint8_t* b1, CLIF_BLOCK_SPACE uint8_t* b2,
                                  CLIF_BLOCK_SPACE uint8_t* b3, CLIF_BLOCK_SPACE uint8_t* b4, CLIF_BLOCK_SPACE uint8_t* b5,
                                  CLIF_BLOCK_SPACE uint8_t* b6, CLIF_BLOCK_SPACE uint8_t* b7, UKL_GLOBAL const uint32_t* d)
{
    UklBlocks8 s;
    s.b0 = b0;
    s.b1 = b1;
    s.b2 = b2;
    s.b3 = b3;
    s.b4 = b4;
    s.b5 = b5;
    s.b6 = b6;
    s.b7 = b7;
    s.d = d;
    return s;
}

// A kernel's bound blocks of `UKL_BLOCKS8`, `UKL_BLOCKS3`: its unbound slots stand at its first (never matched).
#define UKL_BLOCKS8_BOUND                                                                                             \
    ukl_blocks8(__UKL_BLK(0), __UKL_BLK(1), __UKL_BLK(2), __UKL_BLK(3), __UKL_BLK(4), __UKL_BLK(5), __UKL_BLK(6),    \
                __UKL_BLK(7), blkd)
#define UKL_BLOCKS3_BOUND                                                                                             \
    ukl_blocks8(__UKL_BLK(0), __UKL_BLK(1), __UKL_BLK(2), __UKL_BLK(0), __UKL_BLK(0), __UKL_BLK(0), __UKL_BLK(0),    \
                __UKL_BLK(0), blkd)

// `ukl_block_in` of eight slots.
UKL_HOT CLIF_BLOCK_SPACE uint8_t* ukl_block8_in(UKL_PRIVATE const UklBlocks8* B, uint32_t desc)
{
#define __UKL_BLOCK_SLOT_IN(k)                                                                                        \
    {                                                                                                                 \
        uint32_t e = B->d[2u * k##u];                                                                                 \
        if (e == desc) return B->b##k - B->d[2u * k##u + 1u];                                                         \
        if (e == 0u) return (CLIF_BLOCK_SPACE uint8_t*)0;                                                             \
    }
    __UKL_BLOCK_SLOT_IN(0) __UKL_BLOCK_SLOT_IN(1) __UKL_BLOCK_SLOT_IN(2) __UKL_BLOCK_SLOT_IN(3)
    __UKL_BLOCK_SLOT_IN(4) __UKL_BLOCK_SLOT_IN(5) __UKL_BLOCK_SLOT_IN(6) __UKL_BLOCK_SLOT_IN(7)
#undef __UKL_BLOCK_SLOT_IN
    return (CLIF_BLOCK_SPACE uint8_t*)0;
}

// Where reference `r` refers to, in a register; 0 where `r` is none, or names a block the launch did not bind. The
// block is found first and its offset added only to a block found: an offset added to no block (0) is undefined in C.
UKL_INLINE CLIF_BLOCK_SPACE uint8_t* ukl_ref(UklBlocks B, uint64_t r)
{
    CLIF_BLOCK_SPACE uint8_t* b = r == 0ul ? (CLIF_BLOCK_SPACE uint8_t*)0 : ukl_block(B, (uint32_t)(r >> 32));
    return b == (CLIF_BLOCK_SPACE uint8_t*)0 ? b : b + (uint32_t)r;
}
