// ukl/slabs.h: a launch's slabs, and a reference into one of them (decision 0749).
//
// No pointer is ever stored in device memory. A reference within a slab is an offset from the slab's start; a
// reference to another slab is a `SlabRef` (`rerail_blocks::SlabRef`): the slab's slot among those the launch binds,
// in the word's top 8 bits, and the byte offset in it below. 0 is none.
//
// A kernel that reads more than its own buffers binds its slabs as eight buffer rows, `slab0` to `slab7` (`UKL_SLABS`
// lists them), each bound by the launch (`Launch::slabs`; an unused slot is bound to slot 0's buffer). It takes them
// into registers once (`UKL_SLABS_BOUND`), and resolves a reference against them where it starts a job (`ukl_slab_at`):
// the pointer it gives lives in a register, never in memory. Every backend binds a buffer it names, so no buffer is
// reached that the launch did not bind.

#pragma once
#include <ukl/backend.h>

// The most slabs a launch binds. A batch that reads more is split into launches that fit.
#define UKL_SLAB_SLOTS 8u

typedef uint64_t SlabRef;

#define UKL_SLAB_OFFSET_MASK 0x00FFFFFFFFFFFFFFul

// The eight rows of a kernel's slabs, for `UKL_DEFINE_KERNEL`'s argument list.
#define UKL_SLABS                                                                                                     \
    RWBUFFER, uint8_t, slab0, "",                                                                                     \
    RWBUFFER, uint8_t, slab1, "",                                                                                     \
    RWBUFFER, uint8_t, slab2, "",                                                                                     \
    RWBUFFER, uint8_t, slab3, "",                                                                                     \
    RWBUFFER, uint8_t, slab4, "",                                                                                     \
    RWBUFFER, uint8_t, slab5, "",                                                                                     \
    RWBUFFER, uint8_t, slab6, "",                                                                                     \
    RWBUFFER, uint8_t, slab7, ""

// A launch's slabs in registers.
typedef struct UklSlabs {
    UKL_GLOBAL uint8_t* s0;
    UKL_GLOBAL uint8_t* s1;
    UKL_GLOBAL uint8_t* s2;
    UKL_GLOBAL uint8_t* s3;
    UKL_GLOBAL uint8_t* s4;
    UKL_GLOBAL uint8_t* s5;
    UKL_GLOBAL uint8_t* s6;
    UKL_GLOBAL uint8_t* s7;
} UklSlabs;

UKL_INLINE UklSlabs ukl_slabs(UKL_GLOBAL uint8_t* s0, UKL_GLOBAL uint8_t* s1, UKL_GLOBAL uint8_t* s2, UKL_GLOBAL uint8_t* s3, UKL_GLOBAL uint8_t* s4, UKL_GLOBAL uint8_t* s5, UKL_GLOBAL uint8_t* s6, UKL_GLOBAL uint8_t* s7)
{
    UklSlabs s;
    s.s0 = s0;
    s.s1 = s1;
    s.s2 = s2;
    s.s3 = s3;
    s.s4 = s4;
    s.s5 = s5;
    s.s6 = s6;
    s.s7 = s7;
    return s;
}

// A kernel's bound slabs (`UKL_SLABS`), in registers.
#define UKL_SLABS_ARGS slab0, slab1, slab2, slab3, slab4, slab5, slab6, slab7
#define UKL_SLABS_BOUND ukl_slabs(UKL_SLABS_ARGS)
// The four-slot form, for a kernel whose other rows leave fewer than eight of a backend's buffer indices (Metal has 31):
// `slab0` to `slab3`. Its slots 4 to 7 are none (0), never another slab: the launch refuses a table of more slots than
// the kernel binds (`Launch::slabs`), so no view names one.
#define UKL_SLABS4                                                                                                    \
    RWBUFFER, uint8_t, slab0, "",                                                                                     \
    RWBUFFER, uint8_t, slab1, "",                                                                                     \
    RWBUFFER, uint8_t, slab2, "",                                                                                     \
    RWBUFFER, uint8_t, slab3, ""
#define UKL_SLABS4_BOUND ukl_slabs(slab0, slab1, slab2, slab3, (UKL_GLOBAL uint8_t*)0, (UKL_GLOBAL uint8_t*)0, (UKL_GLOBAL uint8_t*)0, (UKL_GLOBAL uint8_t*)0)
// A function's parameters of the kernel's slabs, passed as `UKL_SLABS_ARGS`: for a function a barrier parts into
// phases, whose arguments are evaluated again in each, so no structure of them is held across a barrier.
#define UKL_SLABS_PARAMS UKL_GLOBAL uint8_t* slab0, UKL_GLOBAL uint8_t* slab1, UKL_GLOBAL uint8_t* slab2, UKL_GLOBAL uint8_t* slab3, UKL_GLOBAL uint8_t* slab4, UKL_GLOBAL uint8_t* slab5, UKL_GLOBAL uint8_t* slab6, UKL_GLOBAL uint8_t* slab7

UKL_INLINE uint32_t ukl_slab_slot(SlabRef r) { return (uint32_t)(r >> 56); }
UKL_INLINE uint64_t ukl_slab_offset(SlabRef r) { return r & UKL_SLAB_OFFSET_MASK; }

// The slab bound at slot `k`.
UKL_INLINE UKL_GLOBAL uint8_t* ukl_slab(UklSlabs s, uint32_t k)
{
    return k == 0u ? s.s0 : k == 1u ? s.s1 : k == 2u ? s.s2 : k == 3u ? s.s3 : k == 4u ? s.s4 : k == 5u ? s.s5 : k == 6u ? s.s6 : s.s7;
}

// Where `r` refers to, in a register; 0 where `r` is none.
UKL_INLINE UKL_GLOBAL uint8_t* ukl_slab_at(UklSlabs s, SlabRef r)
{
    return r == 0ul ? (UKL_GLOBAL uint8_t*)0 : ukl_slab(s, ukl_slab_slot(r)) + ukl_slab_offset(r);
}
