// ukl/slabs.h: a launch's slabs, and a reference into one of them (decision 0749).
//
// No pointer is ever stored in device memory. A reference within a slab is an offset from the slab's start; a
// reference to another slab is a `SlabRef` (`rerail_blocks::SlabRef`): the slab's slot among those the launch binds,
// in the word's top 8 bits, and the byte offset in it below. 0 is none.
//
// A kernel that reads more than its own buffers binds its slabs as four buffer rows, `slab0` to `slab3` (`UKL_SLABS`
// lists them), each bound by the launch (`Launch::slabs`; an unused slot is bound to slot 0's buffer). It takes them
// into registers once (`ukl_slabs`), and resolves a reference against them where it starts a job (`ukl_slab_at`):
// the pointer it gives lives in a register, never in memory. Every backend binds a buffer it names, so no buffer is
// reached that the launch did not bind.

#pragma once
#include <ukl/backend.h>

// The most slabs a launch binds. A batch that reads more is split into launches that fit.
#define UKL_SLAB_SLOTS 4u

typedef uint64_t SlabRef;

#define UKL_SLAB_OFFSET_MASK 0x00FFFFFFFFFFFFFFul

// The four rows of a kernel's slabs, for `UKL_DEFINE_KERNEL`'s argument list.
#define UKL_SLABS                                                                                                     \
    RWBUFFER, uint8_t, slab0, "",                                                                                     \
    RWBUFFER, uint8_t, slab1, "",                                                                                     \
    RWBUFFER, uint8_t, slab2, "",                                                                                     \
    RWBUFFER, uint8_t, slab3, ""

// A launch's slabs in registers.
typedef struct UklSlabs {
    UKL_GLOBAL uint8_t* s0;
    UKL_GLOBAL uint8_t* s1;
    UKL_GLOBAL uint8_t* s2;
    UKL_GLOBAL uint8_t* s3;
} UklSlabs;

UKL_INLINE UklSlabs ukl_slabs(UKL_GLOBAL uint8_t* s0, UKL_GLOBAL uint8_t* s1, UKL_GLOBAL uint8_t* s2, UKL_GLOBAL uint8_t* s3)
{
    UklSlabs s;
    s.s0 = s0;
    s.s1 = s1;
    s.s2 = s2;
    s.s3 = s3;
    return s;
}

UKL_INLINE uint32_t ukl_slab_slot(SlabRef r) { return (uint32_t)(r >> 56); }
UKL_INLINE uint64_t ukl_slab_offset(SlabRef r) { return r & UKL_SLAB_OFFSET_MASK; }

// The slab bound at slot `k`.
UKL_INLINE UKL_GLOBAL uint8_t* ukl_slab(UklSlabs s, uint32_t k)
{
    return k == 0u ? s.s0 : k == 1u ? s.s1 : k == 2u ? s.s2 : s.s3;
}

// Where `r` refers to, in a register; 0 where `r` is none.
UKL_INLINE UKL_GLOBAL uint8_t* ukl_slab_at(UklSlabs s, SlabRef r)
{
    return r == 0ul ? (UKL_GLOBAL uint8_t*)0 : ukl_slab(s, ukl_slab_slot(r)) + ukl_slab_offset(r);
}
