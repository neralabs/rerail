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

// The most blocks a launch binds: Metal gives a kernel 31 buffer indices, and `join_run` binds nine of its own and its
// parameters' besides these and `blkd`.
#define UKL_BLOCK_SLOTS 20u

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
UKL_INLINE CLIF_BLOCK_SPACE uint8_t* ukl_block(UklBlocks B, uint32_t desc)
{
#define __UKL_BLOCK_SLOT(k) if (B.d[2u * k##u] == desc) return B.b##k - B.d[2u * k##u + 1u];
    __UKL_BLOCK_SLOT(0) __UKL_BLOCK_SLOT(1) __UKL_BLOCK_SLOT(2) __UKL_BLOCK_SLOT(3) __UKL_BLOCK_SLOT(4)
    __UKL_BLOCK_SLOT(5) __UKL_BLOCK_SLOT(6) __UKL_BLOCK_SLOT(7) __UKL_BLOCK_SLOT(8) __UKL_BLOCK_SLOT(9)
    __UKL_BLOCK_SLOT(10) __UKL_BLOCK_SLOT(11) __UKL_BLOCK_SLOT(12) __UKL_BLOCK_SLOT(13) __UKL_BLOCK_SLOT(14)
    __UKL_BLOCK_SLOT(15) __UKL_BLOCK_SLOT(16) __UKL_BLOCK_SLOT(17) __UKL_BLOCK_SLOT(18) __UKL_BLOCK_SLOT(19)
#undef __UKL_BLOCK_SLOT
    return (CLIF_BLOCK_SPACE uint8_t*)0;
}

// Where reference `r` refers to, in a register; 0 where `r` is none.
UKL_INLINE CLIF_BLOCK_SPACE uint8_t* ukl_ref(UklBlocks B, uint64_t r)
{
    return r == 0ul ? (CLIF_BLOCK_SPACE uint8_t*)0 : ukl_block(B, (uint32_t)(r >> 32)) + (uint32_t)r;
}
