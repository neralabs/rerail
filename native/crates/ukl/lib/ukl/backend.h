// ukl/backend.h: the intrinsics the UKL library is written over, one section per backend (decision 0440 §5).
//
// Everything else in the library is written once, against these. A backend is added here and nowhere else: its
// qualifiers, its bit counts, its SIMD-group shuffles and ballot, its barriers and its atomics. Where a backend has a
// faster form of a library operation (Metal's `simd_sum`, CUDA's `__reduce_add_sync`), it is defined here as
// `ukl_..._native` with a `UKL_NATIVE_...` flag; the library picks it over its own reference form (`..._ref`), and the
// library's tests check the two equal on every backend.
//
// The SIMD-group operations are convergent: every lane of the group calls them (CUDA's `*_sync` with the full mask,
// Metal's `simd_*`). A 1-D threadgroup's SIMD groups are its threads in order, `UKL_SIMD_WIDTH` at a time.

#pragma once

// A kernel's occupancy hint (`UKL_BOUNDS`, `UKL_KERNEL_ATTR`): the CUDA and Metal shims', none elsewhere.
#ifndef UKL_BOUNDS
#define UKL_BOUNDS(group, resident)
#define UKL_KERNEL_ATTR
#endif
// A kernel's spills into shared memory (`UKL_KERNEL_PROLOGUE` set to `UKL_SMEM_SPILL`): CUDA's, none elsewhere.
#ifndef UKL_SMEM_SPILL
#define UKL_SMEM_SPILL
#define UKL_KERNEL_PROLOGUE
#endif

#include <ukl>

// A SIMD group's lanes as bits, lane `l` at bit `l` (a ballot's, a match's): 32 bits, or 64 where the group is wider
// (AMD's 64 lanes; the CPU at `RERAIL_CPU_SIMD_WIDTH=64`). `ukl_mask_*` below read it whatever its width.
#if UKL_SIMD_WIDTH > 32
typedef uint64_t ukl_mask_t;
#else
typedef uint32_t ukl_mask_t;
#endif

// The most threads one threadgroup barrier spans in the kernels shaped by it: the join kernels' threadgroup
// (`JOIN_TG`), a scan tile's threads (`UKL_SCAN_THREADS`) and a radix tile's (`UKL_RADIX_LSZ`). A tile's values stay
// what they are (a scan's 1,024, a radix's 1,024 rows over 256 digits): a narrower group's threads each take more of
// them. The device's host sets it (`Device::max_barrier_width`), and launches those kernels at it: 256 unless the
// device needs fewer (OpenCL's emulated SIMD group, whose exchange is the threadgroup's barrier: there it is the
// SIMD group, so each SIMD group's barriers are its own, and its default). A power of two from `UKL_SIMD_WIDTH` to 256.
#ifndef UKL_MAX_BARRIER_WIDTH
#if defined(UKL_OPENCL_EMULATED_SG)
#define UKL_MAX_BARRIER_WIDTH UKL_SIMD_WIDTH
#else
#define UKL_MAX_BARRIER_WIDTH 256u
#endif
#endif

// The SIMD group's state, for a backend that keeps it in memory (OpenCL without subgroups: a threadgroup's scratch,
// which its shim defines, decision 0440 §3.5): every function that reaches a SIMD-group operation takes
// `__UKL_PARAMS` after its parameters, and passes `__UKL_ARGS` after its arguments. Empty where the hardware holds the
// group (Metal, CUDA, the CPU).
#ifndef __UKL_PARAMS
#define __UKL_PARAMS
#define __UKL_ARGS
#endif

#if defined(UKL_METAL)

// Qualifiers: a function the library inlines; a struct's method; device memory; device memory another threadgroup
// of the same dispatch writes (coherent); threadgroup memory; a thread's own.
//
// On Metal the compiler decides what it inlines (the user, 2026-11-29, decision 0731): a small function is `static`,
// no hint (`unused`: a header's functions a kernel does not call are not warned of). Only a rare case (`UKL_COLD`) and a
// body compiled once (`UKL_ONCE`, and with it `UKL_LARGE`) are calls by force. A kernel may define `UKL_INLINE`,
// `UKL_SHARED`, `UKL_COLD` and `UKL_ONCE` before its includes.
#ifndef UKL_INLINE
#define UKL_INLINE static __attribute__((unused))
#endif
// A function written as a rare case (a generated read marked cold, decision 0310): a call, not inlined. Inlined at
// every call site, 16z's block decode made the view reads' test kernel take 387 s in Metal's back end (2.9 s as
// calls). A parent walk calling `clif_tape_parent` runs 1.3% slower than with it inlined. A kernel may define
// `UKL_COLD` as `UKL_INLINE` before its includes.
// A function the compiler inlines or calls as it chooses (`UKL_FUNC`): a generated program's (`clif_ukl`), large and
// many, and a small read that should inline where it is called (`clif_t_ld`).
#define UKL_FUNC static
#ifndef UKL_COLD
#define UKL_COLD static __attribute__((noinline))
#endif
// A function compiled once and called, however many sites call it: a stage (`stages.h`) or a program's step (the
// preprocessor's `pp_step`), or a large body at many sites (a kernel's tape reads: 12 to 46 KB each inlined, at
// ~600 sites they made the preprocessor's setup kernel 14 MB of code and its Metal back end's compile minutes).
#ifndef UKL_ONCE
#define UKL_ONCE static __attribute__((noinline))
#endif
// A small read many places of a kernel reach (a tape read, a node's, a relation's column): `UKL_SHARED`, the
// compiler's to inline. A large body many reach (an interpreter's step, its evaluators, a join stage's row writer):
// `UKL_LARGE`, a call (decision 0731, the user, 2026-11-29: "switch to calls"; 0576 §22 inlined it on Metal). Inlined,
// the interpreter and the label sweep took 9 to 13 s in the M3's back end, 2.1 to 2.4 s as calls. On the Apple G13
// (decision 0672) it was a call already: inlined, the interpreter's task, steps and evaluators numbered their loops'
// exits past 255 in one function, which its back end tests by their low byte. A rare case's body, called on every
// backend but OpenCL: `UKL_RARE`.
#ifndef UKL_SHARED
#define UKL_SHARED UKL_INLINE
#endif
#define UKL_LARGE UKL_ONCE
#define UKL_RARE UKL_COLD
#define UKL_GLOBAL device
#define UKL_COHERENT device coherent(device)
#define UKL_LOCAL threadgroup
#define UKL_PRIVATE thread
// A table at file scope (`UKL_TABLE uint32_t t[2]={1u,2u};`: read-only on every backend, the macro its qualifiers) and a
// pointer into one (`UKL_TABLE_SPACE const T*`).
#define UKL_TABLE constant
#define UKL_TABLE_SPACE constant

UKL_INLINE uint32_t ukl_popcount32(uint32_t x) { return popcount(x); }
UKL_INLINE uint32_t ukl_popcount64(uint64_t x) { return (uint32_t)popcount(x); }
UKL_INLINE uint32_t ukl_clz32(uint32_t x) { return clz(x); }
UKL_INLINE uint32_t ukl_clz64(uint64_t x) { return (uint32_t)clz(x); }
// The high 64 bits of the signed 128-bit product (an overflow test of `*`).
UKL_INLINE int64_t ukl_mulhi64(int64_t a, int64_t b) { return mulhi(a, b); }
UKL_INLINE uint64_t ukl_umulhi64(uint64_t a, uint64_t b) { return mulhi(a, b); }
UKL_INLINE uint32_t ukl_ctz32(uint32_t x) { return ctz(x); }
UKL_INLINE uint32_t ukl_ctz64(uint64_t x) { return (uint32_t)ctz(x); }

UKL_INLINE uint32_t ukl_sg_shuffle(uint32_t v, uint32_t lane __UKL_PARAMS) { return simd_shuffle(v, (ushort)lane); }
UKL_INLINE uint32_t ukl_sg_shuffle_up(uint32_t v, uint32_t d __UKL_PARAMS) { return simd_shuffle_up(v, (ushort)d); }
UKL_INLINE uint32_t ukl_sg_shuffle_down(uint32_t v, uint32_t d __UKL_PARAMS) { return simd_shuffle_down(v, (ushort)d); }
UKL_INLINE uint32_t ukl_sg_shuffle_xor(uint32_t v, uint32_t m __UKL_PARAMS) { return simd_shuffle_xor(v, (ushort)m); }
UKL_INLINE ukl_mask_t ukl_sg_ballot(bool b __UKL_PARAMS) { return (ukl_mask_t)(uint64_t)(simd_vote::vote_t)simd_ballot(b); }

UKL_INLINE void ukl_sg_barrier() { simdgroup_barrier(mem_flags::mem_device | mem_flags::mem_threadgroup); }
UKL_INLINE void ukl_tg_barrier() { threadgroup_barrier(mem_flags::mem_threadgroup); }
UKL_INLINE void ukl_tg_barrier_device() { threadgroup_barrier(mem_flags::mem_device | mem_flags::mem_threadgroup); }

// Relaxed atomics on a device word, and a device-wide fence.
UKL_INLINE uint32_t ukl_atomic_load(UKL_GLOBAL uint32_t* p) { return atomic_load_explicit((device atomic_uint*)p, memory_order_relaxed); }
// A poll: the read of a word another threadgroup writes and this thread waits for, again and again (decision 0540).
// On Apple's GPUs a relaxed load in a loop may keep reading the polling core's copy and never see the store (the
// M1 Max, Q123; the Mac mini too: a grid barrier's waiters polled its generation a million times each and saw it
// unchanged, while their compare-and-swaps after found it stepped). A read-modify-write that changes nothing reads
// the coherent copy.
UKL_INLINE uint32_t ukl_atomic_poll(UKL_GLOBAL uint32_t* p) { return atomic_fetch_or_explicit((device atomic_uint*)p, 0u, memory_order_relaxed); }
UKL_INLINE void ukl_atomic_store(UKL_GLOBAL uint32_t* p, uint32_t v) { atomic_store_explicit((device atomic_uint*)p, v, memory_order_relaxed); }
UKL_INLINE uint32_t ukl_atomic_add(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomic_fetch_add_explicit((device atomic_uint*)p, v, memory_order_relaxed); }
UKL_INLINE uint32_t ukl_atomic_sub(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomic_fetch_sub_explicit((device atomic_uint*)p, v, memory_order_relaxed); }
UKL_INLINE uint32_t ukl_atomic_or(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomic_fetch_or_explicit((device atomic_uint*)p, v, memory_order_relaxed); }
UKL_INLINE uint32_t ukl_atomic_and(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomic_fetch_and_explicit((device atomic_uint*)p, v, memory_order_relaxed); }
UKL_INLINE uint32_t ukl_atomic_exchange(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomic_exchange_explicit((device atomic_uint*)p, v, memory_order_relaxed); }
UKL_INLINE uint32_t ukl_atomic_min(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomic_fetch_min_explicit((device atomic_uint*)p, v, memory_order_relaxed); }
UKL_INLINE uint32_t ukl_atomic_max(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomic_fetch_max_explicit((device atomic_uint*)p, v, memory_order_relaxed); }
// A strong compare-and-swap: the value seen, `e` where it swapped. Metal's is weak: a spurious failure is tried
// again, a bounded number of times, then reported as a value other than `e`.
UKL_INLINE uint32_t ukl_atomic_cas(UKL_GLOBAL uint32_t* p, uint32_t e, uint32_t n)
{
    for (uint32_t k = 0u; k < 64u; k++) {
        uint32_t x = e;
        if (atomic_compare_exchange_weak_explicit((device atomic_uint*)p, &x, n, memory_order_relaxed, memory_order_relaxed))
            return e;
        if (x != e)
            return x;
    }
    return ~e;
}
UKL_INLINE void ukl_fence_device() { atomic_thread_fence(mem_flags::mem_device, memory_order_seq_cst, thread_scope_device); }
// A relaxed add on a threadgroup word.
UKL_INLINE uint32_t ukl_atomic_add_local(UKL_LOCAL uint32_t* p, uint32_t v) { return atomic_fetch_add_explicit((threadgroup atomic_uint*)p, v, memory_order_relaxed); }
UKL_INLINE uint32_t ukl_atomic_load_local(UKL_LOCAL uint32_t* p) { return atomic_load_explicit((threadgroup atomic_uint*)p, memory_order_relaxed); }
UKL_INLINE void ukl_atomic_store_local(UKL_LOCAL uint32_t* p, uint32_t v) { atomic_store_explicit((threadgroup atomic_uint*)p, v, memory_order_relaxed); }
// The specialization constant (`UKL_CONSTANT_U32`, below): Metal's function constant 0.
#define UKL_CONSTANT_U32(name) constant uint32_t name [[function_constant(0)]];

// Native forms.
#define UKL_NATIVE_SG_REDUCE 1
UKL_INLINE uint32_t ukl_sg_sum_native(uint32_t v __UKL_PARAMS) { return simd_sum(v); }
UKL_INLINE uint32_t ukl_sg_min_native(uint32_t v __UKL_PARAMS) { return simd_min(v); }
UKL_INLINE uint32_t ukl_sg_max_native(uint32_t v __UKL_PARAMS) { return simd_max(v); }
#define UKL_NATIVE_SG_SCAN 1
UKL_INLINE uint32_t ukl_sg_inclusive_sum_native(uint32_t v __UKL_PARAMS) { return simd_prefix_inclusive_sum(v); }
UKL_INLINE uint32_t ukl_sg_exclusive_sum_native(uint32_t v __UKL_PARAMS) { return simd_prefix_exclusive_sum(v); }
// An f16's bits as an f32 (ukl/dot.h): Metal's half. Metal has no integer or mixed-precision dot product, so
// ukl/dot.h's are the reference's arithmetic over this conversion.
#define UKL_NATIVE_F16 1
UKL_INLINE float ukl_f16_to_f32_native(uint32_t h) { return float(as_type<half>((ushort)h)); }

#elif defined(UKL_CUDA)

#define UKL_INLINE static __device__ __forceinline__
// A rare case, called (not inlined): forced inline at every call site, a large cold read (16z's block decode) made
// NVRTC take minutes and gigabytes on a kernel that reads every node's every field.
// A function the compiler inlines or calls as it chooses (`UKL_FUNC`): a generated program's (`clif_ukl`), large and
// many, and a small read that should inline where it is called (`clif_t_ld`).
#define UKL_FUNC static __device__
#ifndef UKL_COLD
#define UKL_COLD static __device__ __noinline__
#endif
// A function compiled once and called, however many sites call it: a stage (`stages.h`) or a program's step (the
// preprocessor's `pp_step`), or a large body at many sites (a kernel's tape reads: 12 to 46 KB each inlined, at
// ~600 sites they made the preprocessor's setup kernel 14 MB of code and its Metal back end's compile minutes).
#ifndef UKL_ONCE
#define UKL_ONCE static __device__ __noinline__
#endif
// A small read many places of a kernel reach (a tape read, a node's, a relation's column): `UKL_SHARED`. A large body
// many reach (an interpreter's step, its evaluators, a join stage's row writer): `UKL_LARGE`. Both calls here
// (decision 0576 §22): NVRTC compiles each inlined copy, and the transducer's tests' interpreter and JIT kernels
// (`all_backends_execute_every_verified_instruction_and_mode`, `wildcard_and_missing_flags_preserve_native_node_meaning`)
// took it 40 s and 26 s with both called, 187 s and 131 s with the reads inlined, over 240 s with both, forced or at
// its choice. A rare case's body, called: `UKL_RARE`.
#define UKL_SHARED static __device__ __noinline__
#define UKL_LARGE UKL_SHARED
#define UKL_RARE UKL_COLD
// A poll of another group's progress (a work queue's idle take, `ukl_wq_idle_sg`): a short sleep, so the groups with
// nothing to take do not hammer the queue's counters while the few with work run (a chain of requests, one ready at a
// time: its GPU time varied 2-5 times run to run on a GB10 with every other group spinning, 2026-11-25).
#if defined(UKL_HIP)
#define ukl_poll_yield() __builtin_amdgcn_s_sleep(2)
#else
#define ukl_poll_yield() __nanosleep(128)
#endif
#define UKL_GLOBAL
#define UKL_COHERENT volatile
#define UKL_LOCAL
#define UKL_PRIVATE
#define UKL_TABLE __constant__
#define UKL_TABLE_SPACE

UKL_INLINE uint32_t ukl_popcount32(uint32_t x) { return __popc(x); }
// The 64-bit intrinsics take their argument as CUDA declares it (`unsigned long long`, `long long`): HIP declares a
// signed and an unsigned overload, and Linux's `uint64_t` (`unsigned long`) converts to both equally, which hiprtc
// refuses ("call to '__ffsll' is ambiguous"); Windows' `uint64_t` is `unsigned long long`.
UKL_INLINE uint32_t ukl_popcount64(uint64_t x) { return __popcll((unsigned long long)x); }
UKL_INLINE uint32_t ukl_clz32(uint32_t x) { return __clz(x); }
UKL_INLINE uint32_t ukl_clz64(uint64_t x) { return __clzll((long long)x); }
UKL_INLINE int64_t ukl_mulhi64(int64_t a, int64_t b) { return __mul64hi(a, b); }
UKL_INLINE uint64_t ukl_umulhi64(uint64_t a, uint64_t b) { return __umul64hi(a, b); }
UKL_INLINE uint32_t ukl_ctz32(uint32_t x) { return x == 0u ? 32u : (uint32_t)(__ffs(x) - 1); }
UKL_INLINE uint32_t ukl_ctz64(uint64_t x) { return x == 0u ? 64u : (uint32_t)(__ffsll((long long)x) - 1); }

#if defined(UKL_HIP)
// HIP (AMD's wavefronts, 32 or 64 lanes): the shuffles take no mask, as every lane of a wavefront runs them together;
// a lane past the group's edge keeps its own value (`__shfl_up`, `__shfl_down`), as CUDA's. The ballot is 64 bits,
// a 32-lane wavefront's in its low half.
UKL_INLINE uint32_t ukl_sg_shuffle(uint32_t v, uint32_t lane __UKL_PARAMS) { return __shfl(v, (int)lane, UKL_SIMD_WIDTH); }
UKL_INLINE uint32_t ukl_sg_shuffle_up(uint32_t v, uint32_t d __UKL_PARAMS) { return __shfl_up(v, d, UKL_SIMD_WIDTH); }
UKL_INLINE uint32_t ukl_sg_shuffle_down(uint32_t v, uint32_t d __UKL_PARAMS) { return __shfl_down(v, d, UKL_SIMD_WIDTH); }
UKL_INLINE uint32_t ukl_sg_shuffle_xor(uint32_t v, uint32_t m __UKL_PARAMS) { return __shfl_xor(v, (int)m, UKL_SIMD_WIDTH); }
UKL_INLINE ukl_mask_t ukl_sg_ballot(bool b __UKL_PARAMS) { return (ukl_mask_t)__ballot(b); }
UKL_INLINE void ukl_sg_barrier() { __UKL_SYNCWARP(); }
#else
UKL_INLINE uint32_t ukl_sg_shuffle(uint32_t v, uint32_t lane __UKL_PARAMS) { return __shfl_sync(0xffffffffu, v, lane); }
UKL_INLINE uint32_t ukl_sg_shuffle_up(uint32_t v, uint32_t d __UKL_PARAMS) { return __shfl_up_sync(0xffffffffu, v, d); }
UKL_INLINE uint32_t ukl_sg_shuffle_down(uint32_t v, uint32_t d __UKL_PARAMS) { return __shfl_down_sync(0xffffffffu, v, d); }
UKL_INLINE uint32_t ukl_sg_shuffle_xor(uint32_t v, uint32_t m __UKL_PARAMS) { return __shfl_xor_sync(0xffffffffu, v, m); }
UKL_INLINE ukl_mask_t ukl_sg_ballot(bool b __UKL_PARAMS) { return __ballot_sync(0xffffffffu, b); }
UKL_INLINE void ukl_sg_barrier() { __syncwarp(); }
#endif
#if defined(UKL_HIP)
// A threadgroup barrier orders threadgroup memory alone, as Metal's (`mem_threadgroup`) and OpenCL's
// (`CLK_LOCAL_MEM_FENCE`): the fences are the workgroup's on LDS ("local"). HIP's `__syncthreads()` fences every
// address space, so at each barrier it waited for the wave's global stores (`s_waitcnt_vscnt 0`) and invalidated the
// vector L0 cache (`buffer_gl0_inv`): in the radix sort's scatter, after each round's writes. That was about 1 ms of
// a 19 ms pass of 4M rows on a Radeon 680M (0440, "HIP's copies and fills, and its other overheads").
UKL_INLINE void ukl_tg_barrier()
{
    __builtin_amdgcn_fence(__ATOMIC_RELEASE, "workgroup", "local");
    __builtin_amdgcn_s_barrier();
    __builtin_amdgcn_fence(__ATOMIC_ACQUIRE, "workgroup", "local");
}
#else
UKL_INLINE void ukl_tg_barrier() { __syncthreads(); }
#endif
UKL_INLINE void ukl_tg_barrier_device() { __syncthreads(); }

UKL_INLINE uint32_t ukl_atomic_load(UKL_GLOBAL uint32_t* p) { return *(volatile uint32_t*)p; }
// A poll of a word another group writes (Metal's comment): a volatile load reaches L2 here.
UKL_INLINE uint32_t ukl_atomic_poll(UKL_GLOBAL uint32_t* p) { return *(volatile uint32_t*)p; }
UKL_INLINE void ukl_atomic_store(UKL_GLOBAL uint32_t* p, uint32_t v) { *(volatile uint32_t*)p = v; }
UKL_INLINE uint32_t ukl_atomic_add(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomicAdd(p, v); }
UKL_INLINE uint32_t ukl_atomic_sub(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomicSub(p, v); }
UKL_INLINE uint32_t ukl_atomic_or(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomicOr(p, v); }
UKL_INLINE uint32_t ukl_atomic_and(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomicAnd(p, v); }
UKL_INLINE uint32_t ukl_atomic_exchange(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomicExch(p, v); }
UKL_INLINE uint32_t ukl_atomic_min(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomicMin(p, v); }
UKL_INLINE uint32_t ukl_atomic_max(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomicMax(p, v); }
UKL_INLINE uint32_t ukl_atomic_cas(UKL_GLOBAL uint32_t* p, uint32_t e, uint32_t n) { return atomicCAS(p, e, n); }
UKL_INLINE void ukl_fence_device() { __threadfence(); }
// The atomics on a coherent word (`UKL_COHERENT`, volatile here) are the C++ backends' overloads, after the sections.
UKL_INLINE uint32_t ukl_atomic_add_local(UKL_LOCAL uint32_t* p, uint32_t v) { return atomicAdd(p, v); }
UKL_INLINE uint32_t ukl_atomic_load_local(UKL_LOCAL uint32_t* p) { return *(volatile uint32_t*)p; }
UKL_INLINE void ukl_atomic_store_local(UKL_LOCAL uint32_t* p, uint32_t v) { *(volatile uint32_t*)p = v; }

#if defined(UKL_HIP)
// ukl/dot.h on HIP: an f16's conversion (the compiler's `_Float16`), and on RDNA2 (`UKL_HIP_AMD_DOT`, the device's
// define, `CudaDevice::defines`) the byte and f16 dot products, as OpenCL's AMD section (`v_dot2_f32_f16` rounds
// the exact sum once). No bf16 form before RDNA3's.
#define UKL_NATIVE_F16 1
UKL_INLINE float ukl_f16_to_f32_native(uint32_t h) { return (float)__builtin_bit_cast(_Float16, (uint16_t)h); }
#if defined(UKL_HIP_AMD_DOT)
typedef _Float16 __ukl_half2 __attribute__((ext_vector_type(2)));
#define UKL_NATIVE_DOT4 1
UKL_INLINE int32_t ukl_dot4_i8_native(uint32_t a, uint32_t b, int32_t acc) { return __builtin_amdgcn_sdot4((int)a, (int)b, acc, false); }
UKL_INLINE uint32_t ukl_dot4_u8_native(uint32_t a, uint32_t b, uint32_t acc) { return __builtin_amdgcn_udot4(a, b, acc, false); }
#define UKL_NATIVE_DOT2_F16 1
UKL_INLINE float ukl_dot2_f16_native(uint32_t a, uint32_t b, float acc)
{
    return __builtin_amdgcn_fdot2(__builtin_bit_cast(__ukl_half2, a), __builtin_bit_cast(__ukl_half2, b), acc, false);
}
#endif
#else
// The lanes holding the same value as this one (Volta and later).
#define UKL_NATIVE_SG_MATCH 1
UKL_INLINE ukl_mask_t ukl_sg_match_native(uint32_t v __UKL_PARAMS) { return __match_any_sync(0xffffffffu, v); }

// ukl/dot.h: an f16's conversion (PTX's, with no header), and the byte dot products (`dp4a`, sm_61 and later). CUDA
// has no f32-accumulating dot product of f16s or bf16s: those are the reference's arithmetic.
#define UKL_NATIVE_F16 1
UKL_INLINE float ukl_f16_to_f32_native(uint32_t h)
{
    float f;
    asm("cvt.f32.f16 %0, %1;" : "=f"(f) : "h"((unsigned short)h));
    return f;
}
#if __CUDA_ARCH__ >= 610
#define UKL_NATIVE_DOT4 1
UKL_INLINE int32_t ukl_dot4_i8_native(uint32_t a, uint32_t b, int32_t acc) { return __dp4a((int)a, (int)b, acc); }
UKL_INLINE uint32_t ukl_dot4_u8_native(uint32_t a, uint32_t b, uint32_t acc) { return __dp4a(a, b, acc); }
#endif

#endif

#if !defined(UKL_HIP) && __CUDA_ARCH__ >= 800
#define UKL_NATIVE_SG_REDUCE 1
UKL_INLINE uint32_t ukl_sg_sum_native(uint32_t v __UKL_PARAMS) { return __reduce_add_sync(0xffffffffu, v); }
UKL_INLINE uint32_t ukl_sg_min_native(uint32_t v __UKL_PARAMS) { return __reduce_min_sync(0xffffffffu, v); }
UKL_INLINE uint32_t ukl_sg_max_native(uint32_t v __UKL_PARAMS) { return __reduce_max_sync(0xffffffffu, v); }
#endif

#elif defined(UKL_CPU)

// The CPU (ukl_cpu_shim.h): a threadgroup's threads are coroutines on one host thread, so every barrier and SIMD-group
// operation is a suspension, and memory is the host's.
#define UKL_INLINE static inline
// The device's clock for a trace (`ukl_clock_ns`): on arm64 the CPU's virtual counter and its frequency, which a user
// thread reads (the shim includes no system headers); elsewhere none.
#if defined(__aarch64__)
UKL_INLINE uint64_t __ukl_cpu_clock_ns(void) {
    uint64_t c, f;
    __asm__ volatile("mrs %0, cntvct_el0" : "=r"(c));
    __asm__ volatile("mrs %0, cntfrq_el0" : "=r"(f));
    return f == 0u ? 0u : (uint64_t)((unsigned __int128)c * 1000000000u / f);
}
#define ukl_clock_ns() __ukl_cpu_clock_ns()
#endif
// A function the compiler inlines or calls as it chooses (`UKL_FUNC`): a generated program's (`clif_ukl`), large and
// many, and a small read that should inline where it is called (`clif_t_ld`).
#define UKL_FUNC static
#ifndef UKL_COLD
#define UKL_COLD static __attribute__((noinline))
#endif
// A function compiled once and called, however many sites call it: a stage (`stages.h`) or a program's step (the
// preprocessor's `pp_step`), or a large body at many sites (a kernel's tape reads: 12 to 46 KB each inlined, at
// ~600 sites they made the preprocessor's setup kernel 14 MB of code and its Metal back end's compile minutes).
#ifndef UKL_ONCE
#define UKL_ONCE static __attribute__((noinline))
#endif
// A small read many places of a kernel reach (a tape read, a node's, a relation's column): `UKL_SHARED`. A large
// body many reach (an interpreter's step, its evaluators, a join stage's row writer): `UKL_LARGE`. Both inlined
// here; calls on CUDA and OpenCL (decision 0576 §22). A rare case's body, called on every
// backend but OpenCL: `UKL_RARE`.
#define UKL_SHARED UKL_INLINE
#define UKL_LARGE UKL_INLINE
#define UKL_RARE UKL_COLD
#define UKL_GLOBAL
#define UKL_COHERENT volatile
#define UKL_LOCAL
#define UKL_PRIVATE
#define UKL_TABLE static const
#define UKL_TABLE_SPACE

UKL_INLINE uint32_t ukl_popcount32(uint32_t x) { return (uint32_t)__builtin_popcount(x); }
UKL_INLINE uint32_t ukl_popcount64(uint64_t x) { return (uint32_t)__builtin_popcountll(x); }
UKL_INLINE uint32_t ukl_clz32(uint32_t x) { return x == 0u ? 32u : (uint32_t)__builtin_clz(x); }
UKL_INLINE uint32_t ukl_clz64(uint64_t x) { return x == 0u ? 64u : (uint32_t)__builtin_clzll(x); }
UKL_INLINE int64_t ukl_mulhi64(int64_t a, int64_t b) { return (int64_t)(((__int128)a * (__int128)b) >> 64); }
UKL_INLINE uint64_t ukl_umulhi64(uint64_t a, uint64_t b) { return (uint64_t)(((unsigned __int128)a * (unsigned __int128)b) >> 64); }
UKL_INLINE uint32_t ukl_ctz32(uint32_t x) { return x == 0u ? 32u : (uint32_t)__builtin_ctz(x); }
UKL_INLINE uint32_t ukl_ctz64(uint64_t x) { return x == 0u ? 64u : (uint32_t)__builtin_ctzll(x); }

// A lane past the group's end, or the group's own (`shuffle_up` below lane `d`, `shuffle_down` past the last lane),
// reads its own value, as CUDA's do.
UKL_INLINE uint32_t ukl_sg_shuffle(uint32_t v, uint32_t lane __UKL_PARAMS) { return (uint32_t)__ukl_cpu_exchange(v, lane); }
UKL_INLINE uint32_t ukl_sg_shuffle_up(uint32_t v, uint32_t d __UKL_PARAMS)
{
    uint32_t l = __ukl_self->lane;
    return (uint32_t)__ukl_cpu_exchange(v, l >= d ? l - d : l);
}
UKL_INLINE uint32_t ukl_sg_shuffle_down(uint32_t v, uint32_t d __UKL_PARAMS)
{
    uint32_t l = __ukl_self->lane;
    return (uint32_t)__ukl_cpu_exchange(v, l + d < UKL_SIMD_WIDTH ? l + d : l);
}
UKL_INLINE uint32_t ukl_sg_shuffle_xor(uint32_t v, uint32_t m __UKL_PARAMS) { return (uint32_t)__ukl_cpu_exchange(v, __ukl_self->lane ^ m); }
UKL_INLINE ukl_mask_t ukl_sg_ballot(bool b __UKL_PARAMS) { return (ukl_mask_t)__ukl_cpu_ballot(b); }
// Native forms: a reduction or a scan is one wait of the SIMD group, not a shuffle's per step.
#define UKL_NATIVE_SG_REDUCE 1
UKL_INLINE uint32_t ukl_sg_sum_native(uint32_t v __UKL_PARAMS) { return __ukl_cpu_reduce(v, 0u); }
UKL_INLINE uint32_t ukl_sg_min_native(uint32_t v __UKL_PARAMS) { return __ukl_cpu_reduce(v, 1u); }
UKL_INLINE uint32_t ukl_sg_max_native(uint32_t v __UKL_PARAMS) { return __ukl_cpu_reduce(v, 2u); }
#define UKL_NATIVE_SG_SCAN 1
UKL_INLINE uint32_t ukl_sg_inclusive_sum_native(uint32_t v __UKL_PARAMS) { return __ukl_cpu_prefix(v, true); }
UKL_INLINE uint32_t ukl_sg_exclusive_sum_native(uint32_t v __UKL_PARAMS) { return __ukl_cpu_prefix(v, false); }
#define UKL_NATIVE_SG_SEG 1
UKL_INLINE uint32_t ukl_sg_seg_inclusive_native(bool add, uint32_t f, uint32_t v, uint32_t* fin __UKL_PARAMS) { return __ukl_cpu_seg(add, f, v, fin); }
// The scans with the SIMD group's whole aggregate, read from the same operation's results.
#define UKL_NATIVE_SG_TOTALS 1
UKL_INLINE uint32_t ukl_sg_inclusive_sum_total_native(uint32_t v, uint32_t* total __UKL_PARAMS) { return __ukl_cpu_prefix_total(v, total); }
UKL_INLINE uint32_t ukl_sg_seg_inclusive_total_native(bool add, uint32_t f, uint32_t v, uint32_t* fin, uint32_t* tv, uint32_t* tf __UKL_PARAMS)
{
    return __ukl_cpu_seg_total(add, f, v, fin, tv, tf);
}
UKL_INLINE uint32_t ukl_sg_seg_inclusive_ex_native(bool add, uint32_t f, uint32_t v, uint32_t* fin, uint32_t* ev, uint32_t* ef, uint32_t* tv,
                                                  uint32_t* tf __UKL_PARAMS)
{
    return __ukl_cpu_seg_ex(add, f, v, fin, ev, ef, tv, tf);
}
// A scan's tile is 16 values a thread: each of the group's operations switches all its threads.
#define UKL_SCAN_VT 16u

UKL_INLINE void ukl_sg_barrier() { __ukl_cpu_wait(__UKL_AT_SG); }
UKL_INLINE void ukl_tg_barrier() { __ukl_cpu_wait(__UKL_AT_TG); }
UKL_INLINE void ukl_tg_barrier_device() { __ukl_cpu_wait(__UKL_AT_TG); }
// A poll of another group's progress (a bounded wait's): the thread suspends, and once its whole group polls, the
// group yields to the others that run with it (ukl_cpu_shim.h). So a poll there is a round of every other group.
#define ukl_poll_yield() __ukl_cpu_wait(__UKL_YIELD)

UKL_INLINE uint32_t ukl_atomic_load(UKL_GLOBAL uint32_t* p) { return __atomic_load_n(p, __ATOMIC_RELAXED); }
// A poll of a word another group writes (Metal's comment): the host's loads are coherent.
UKL_INLINE uint32_t ukl_atomic_poll(UKL_GLOBAL uint32_t* p) { return __atomic_load_n(p, __ATOMIC_RELAXED); }
UKL_INLINE void ukl_atomic_store(UKL_GLOBAL uint32_t* p, uint32_t v) { __atomic_store_n(p, v, __ATOMIC_RELAXED); }
UKL_INLINE uint32_t ukl_atomic_add(UKL_GLOBAL uint32_t* p, uint32_t v) { return __atomic_fetch_add(p, v, __ATOMIC_RELAXED); }
UKL_INLINE uint32_t ukl_atomic_sub(UKL_GLOBAL uint32_t* p, uint32_t v) { return __atomic_fetch_sub(p, v, __ATOMIC_RELAXED); }
UKL_INLINE uint32_t ukl_atomic_or(UKL_GLOBAL uint32_t* p, uint32_t v) { return __atomic_fetch_or(p, v, __ATOMIC_RELAXED); }
UKL_INLINE uint32_t ukl_atomic_and(UKL_GLOBAL uint32_t* p, uint32_t v) { return __atomic_fetch_and(p, v, __ATOMIC_RELAXED); }
UKL_INLINE uint32_t ukl_atomic_exchange(UKL_GLOBAL uint32_t* p, uint32_t v) { return __atomic_exchange_n(p, v, __ATOMIC_RELAXED); }
UKL_INLINE uint32_t ukl_atomic_min(UKL_GLOBAL uint32_t* p, uint32_t v)
{
    uint32_t x = __atomic_load_n(p, __ATOMIC_RELAXED);
    while (v < x && !__atomic_compare_exchange_n(p, &x, v, true, __ATOMIC_RELAXED, __ATOMIC_RELAXED)) {
    }
    return x;
}
UKL_INLINE uint32_t ukl_atomic_max(UKL_GLOBAL uint32_t* p, uint32_t v)
{
    uint32_t x = __atomic_load_n(p, __ATOMIC_RELAXED);
    while (v > x && !__atomic_compare_exchange_n(p, &x, v, true, __ATOMIC_RELAXED, __ATOMIC_RELAXED)) {
    }
    return x;
}
UKL_INLINE uint32_t ukl_atomic_cas(UKL_GLOBAL uint32_t* p, uint32_t e, uint32_t n)
{
    __atomic_compare_exchange_n(p, &e, n, false, __ATOMIC_RELAXED, __ATOMIC_RELAXED);
    return e;
}
UKL_INLINE void ukl_fence_device() { __atomic_thread_fence(__ATOMIC_SEQ_CST); }
UKL_INLINE uint32_t ukl_atomic_add_local(UKL_LOCAL uint32_t* p, uint32_t v) { return __atomic_fetch_add(p, v, __ATOMIC_RELAXED); }
UKL_INLINE uint32_t ukl_atomic_load_local(UKL_LOCAL uint32_t* p) { return __atomic_load_n(p, __ATOMIC_RELAXED); }
UKL_INLINE void ukl_atomic_store_local(UKL_LOCAL uint32_t* p, uint32_t v) { __atomic_store_n(p, v, __ATOMIC_RELAXED); }

#elif defined(UKL_VEC)

// The CPU's vector code (rerail-ukl-vec, decision 0567; ukl_vec_shim.h): C whose every operation of the machine is
// one intrinsic its compiler knows by name, `__ukl_*`. A pointer has no address space; the SIMD group is the
// vectorizer's, `UKL_SIMD_WIDTH` lanes; memory is the host's, coherent, so an atomic load is a load.
#define UKL_INLINE static inline
// A function on a kernel's hot path (`UKL_HOT`): inlined at every call, as CUDA's `__forceinline__`, and in the Rust
// what it calls too, but a rare case (`UKL_COLD`; rerail-ukl-vec's lib_rs.rs). Every other
// `UKL_INLINE` function is the Rust compiler's to inline or call, by the code it simplifies to: forced everywhere, a
// kernel of 32 lanes was millions of lines of IR (past 25 minutes to build); forced nowhere, the label passes' reads
// of a node's parent, each a loop of early exits long in code and short in a run, stayed calls (50% more instructions).
#define UKL_HOT static inline __attribute__((always_inline))
#define UKL_FUNC static
// A rare case (`UKL_COLD`, and `UKL_RARE`'s body inlined): `cold`, so a call of it under lanes is each lane's call of
// its scalar version in turn (rerail-ukl-vec's rs.rs, `one_calls`; decision 0739), not the lanes' instance.
#ifndef UKL_COLD
#define UKL_COLD static __attribute__((noinline, cold))
#endif
#ifndef UKL_ONCE
#define UKL_ONCE static __attribute__((noinline))
#endif
// An `if`'s condition that most lanes take (`UKL_LIKELY`) or that few do (`UKL_UNLIKELY`): the vectorizer runs the
// favoured side without masks where a chunk's lanes all agree on it (rs.rs), and otherwise both sides, masked.
#define UKL_LIKELY(c) __ukl_likely(c)
#define UKL_UNLIKELY(c) __ukl_unlikely(c)
// The device's clock for a trace (`ukl_clock_ns`): the host's, in nanoseconds, read once by the SIMD group
// (rerail-ukl-vec's `ClockNs`).
#define ukl_clock_ns() __ukl_clock_ns()
// A shared read and a large body are calls (the vectorizer's calls keep the caller's registers): inlined at each
// of many sites, a kernel's code would be the bodies' many times over.
#define UKL_SHARED static __attribute__((noinline))
#define UKL_LARGE UKL_SHARED
#define UKL_RARE static inline __attribute__((cold))
#define UKL_GLOBAL
#define UKL_COHERENT volatile
#define UKL_LOCAL
#define UKL_PRIVATE
#define UKL_TABLE const
#define UKL_TABLE_SPACE const
#define UKL_OVERLOAD __attribute__((overloadable))
#define UKL_STATIC_ASSERT(c, m) _Static_assert(c, m)

UKL_INLINE uint32_t ukl_popcount32(uint32_t x) { return __ukl_popcount(x); }
UKL_INLINE uint32_t ukl_popcount64(uint64_t x) { return (uint32_t)__ukl_popcount(x); }
UKL_INLINE uint32_t ukl_clz32(uint32_t x) { return __ukl_clz(x); }
UKL_INLINE uint32_t ukl_clz64(uint64_t x) { return (uint32_t)__ukl_clz(x); }
UKL_INLINE int64_t ukl_mulhi64(int64_t a, int64_t b) { return __ukl_mulhi(a, b); }
UKL_INLINE uint64_t ukl_umulhi64(uint64_t a, uint64_t b) { return __ukl_mulhi(a, b); }
// The lowest set bit's position from the count of zeros above it.
UKL_INLINE uint32_t ukl_ctz32(uint32_t x) { return x == 0u ? 32u : 31u - __ukl_clz(x & (0u - x)); }
UKL_INLINE uint32_t ukl_ctz64(uint64_t x) { return x == 0ul ? 64u : 63u - (uint32_t)__ukl_clz(x & (0ul - x)); }
// A multiply-add rounded once, by OpenCL C's and MSL's name (`<ukl/dot.h>`).
UKL_INLINE float fma(float a, float b, float c) { return __ukl_fma(a, b, c); }

UKL_INLINE void ukl_tg_barrier() { __ukl_barrier(); }
UKL_INLINE void ukl_tg_barrier_device() { __ukl_barrier(); }

// The SIMD group's operations, each one intrinsic. A lane outside the group, or the group's own (`shuffle_up` below
// lane `d`, `shuffle_down` past the last lane), reads its own value, as CUDA's do.
UKL_INLINE uint32_t ukl_sg_shuffle(uint32_t v, uint32_t lane __UKL_PARAMS) { return __ukl_sg_shuffle(v, lane & (UKL_SIMD_WIDTH - 1u)); }
UKL_INLINE uint32_t ukl_sg_shuffle_up(uint32_t v, uint32_t d __UKL_PARAMS)
{
    uint32_t r = __ukl_sg_shuffle_up(v, d);
    return __ukl_lane() >= d ? r : v;
}
UKL_INLINE uint32_t ukl_sg_shuffle_down(uint32_t v, uint32_t d __UKL_PARAMS)
{
    uint32_t r = __ukl_sg_shuffle_down(v, d);
    return __ukl_lane() + d < UKL_SIMD_WIDTH ? r : v;
}
UKL_INLINE uint32_t ukl_sg_shuffle_xor(uint32_t v, uint32_t m __UKL_PARAMS) { return __ukl_sg_shuffle_xor(v, m & (UKL_SIMD_WIDTH - 1u)); }
UKL_INLINE ukl_mask_t ukl_sg_ballot(bool b __UKL_PARAMS) { return __ukl_sg_ballot(b); }
UKL_INLINE void ukl_sg_barrier() { __ukl_sg_barrier(); }
// The group's reductions in one operation each, whose value is the group's.
#define UKL_NATIVE_SG_REDUCE 1
UKL_INLINE uint32_t ukl_sg_sum_native(uint32_t v __UKL_PARAMS) { return __ukl_sg_sum(v); }
UKL_INLINE uint32_t ukl_sg_min_native(uint32_t v __UKL_PARAMS) { return __ukl_sg_min(v); }
UKL_INLINE uint32_t ukl_sg_max_native(uint32_t v __UKL_PARAMS) { return __ukl_sg_max(v); }
// A poll of another group's progress: the group yields to the groups that run with it, as the CPU's coroutines
// do.
#define ukl_poll_yield() __ukl_yield()

// Relaxed atomics on a word, and a fence.
UKL_INLINE uint32_t ukl_atomic_load(UKL_GLOBAL uint32_t* p) { return __ukl_atomic_load(p); }
UKL_INLINE uint32_t ukl_atomic_poll(UKL_GLOBAL uint32_t* p) { return __ukl_atomic_load(p); }
UKL_INLINE void ukl_atomic_store(UKL_GLOBAL uint32_t* p, uint32_t v) { __ukl_atomic_store(p, v); }
UKL_INLINE uint32_t ukl_atomic_add(UKL_GLOBAL uint32_t* p, uint32_t v) { return __ukl_atomic_add(p, v); }
UKL_INLINE uint32_t ukl_atomic_sub(UKL_GLOBAL uint32_t* p, uint32_t v) { return __ukl_atomic_sub(p, v); }
UKL_INLINE uint32_t ukl_atomic_or(UKL_GLOBAL uint32_t* p, uint32_t v) { return __ukl_atomic_or(p, v); }
UKL_INLINE uint32_t ukl_atomic_and(UKL_GLOBAL uint32_t* p, uint32_t v) { return __ukl_atomic_and(p, v); }
UKL_INLINE uint32_t ukl_atomic_exchange(UKL_GLOBAL uint32_t* p, uint32_t v) { return __ukl_atomic_xchg(p, v); }
UKL_INLINE uint32_t ukl_atomic_min(UKL_GLOBAL uint32_t* p, uint32_t v) { return __ukl_atomic_min(p, v); }
UKL_INLINE uint32_t ukl_atomic_max(UKL_GLOBAL uint32_t* p, uint32_t v) { return __ukl_atomic_max(p, v); }
UKL_INLINE uint32_t ukl_atomic_cas(UKL_GLOBAL uint32_t* p, uint32_t e, uint32_t n) { return __ukl_atomic_cas(p, e, n); }
UKL_INLINE void ukl_fence_device() { __ukl_fence(); }
UKL_INLINE uint32_t ukl_atomic_add_local(UKL_LOCAL uint32_t* p, uint32_t v) { return __ukl_atomic_add(p, v); }
UKL_INLINE uint32_t ukl_atomic_load_local(UKL_LOCAL uint32_t* p) { return __ukl_atomic_load(p); }
UKL_INLINE void ukl_atomic_store_local(UKL_LOCAL uint32_t* p, uint32_t v) { __ukl_atomic_store(p, v); }

#elif defined(UKL_OPENCL)

// OpenCL C 1.2 (ukl_opencl_shim.h): C with address spaces, clang's `overloadable`, and C11's `_Static_assert`.
#define UKL_INLINE static inline
// A function the compiler inlines or calls as it chooses (`UKL_FUNC`): a generated program's (`clif_ukl`), large and
// many, and a small read that should inline where it is called (`clif_t_ld`).
#define UKL_FUNC static
#ifndef UKL_COLD
#define UKL_COLD static __attribute__((noinline))
#endif
// A function compiled once and called, however many sites call it: a stage (`stages.h`) or a program's step (the
// preprocessor's `pp_step`), or a large body at many sites (a kernel's tape reads: 12 to 46 KB each inlined, at
// ~600 sites they made the preprocessor's setup kernel 14 MB of code and its Metal back end's compile minutes).
#ifndef UKL_ONCE
#define UKL_ONCE static __attribute__((noinline))
#endif
// Intel's compiler (IGC) compiles each inlined copy of a body apart, and its time follows the code reached through
// inlining: the interpreter inlined took 10.7 s on an Arc 140V, its shared bodies called 5.8 s (decision 0576 §13).
// So here a shared read and a large body (`UKL_SHARED`, `UKL_LARGE`) are calls. A rare case's body is inlined:
// called from a kernel with a required sub-group size (every kernel here), IGC misread the 16 format's side read at
// 16 lanes (decision 0576 §19).
#define UKL_SHARED static __attribute__((noinline))
#define UKL_LARGE UKL_SHARED
#define UKL_RARE UKL_INLINE
#define UKL_GLOBAL __global
#define UKL_COHERENT volatile __global
// A group's plain writes seen by another group of the same dispatch, after both fence (`ukl_fence_device`): OpenCL
// 1.2 promises it nowhere. NVIDIA's gives it (volatile loads miss its L1), measured on the GB10; AMD's, a device with
// sub-groups, is taken to (the Radeon's run was lost with its host). A device whose sub-groups the shim emulates
// (Apple's) does not: on the M1 Max a
// join program's group read zeros where the other groups of its dispatch had written an index's keys (decision 0749
// step 6). There `UKL_DISPATCH_INCOHERENT`: a kernel's groups read what other groups wrote only in a later dispatch.
#if defined(UKL_OPENCL_EMULATED_SG)
#define UKL_DISPATCH_INCOHERENT 1
#endif
#define UKL_LOCAL __local
#define UKL_PRIVATE
#define UKL_TABLE __constant
#define UKL_TABLE_SPACE __constant
#define UKL_OVERLOAD __attribute__((overloadable))
#define UKL_STATIC_ASSERT(c, m) _Static_assert(c, m)

UKL_INLINE uint32_t ukl_popcount32(uint32_t x) { return popcount(x); }
UKL_INLINE uint32_t ukl_popcount64(uint64_t x) { return (uint32_t)popcount(x); }
UKL_INLINE uint32_t ukl_clz32(uint32_t x) { return clz(x); }
UKL_INLINE uint32_t ukl_clz64(uint64_t x) { return (uint32_t)clz(x); }
UKL_INLINE int64_t ukl_mulhi64(int64_t a, int64_t b) { return mul_hi(a, b); }
UKL_INLINE uint64_t ukl_umulhi64(uint64_t a, uint64_t b) { return mul_hi(a, b); }
// OpenCL C 1.2 has no `ctz`: the lowest set bit's position from the count of zeros above it.
UKL_INLINE uint32_t ukl_ctz32(uint32_t x) { return x == 0u ? 32u : 31u - clz(x & (0u - x)); }
UKL_INLINE uint32_t ukl_ctz64(uint64_t x) { return x == 0ul ? 64u : 63u - (uint32_t)clz(x & (0ul - x)); }

UKL_INLINE void ukl_tg_barrier() { barrier(CLK_LOCAL_MEM_FENCE); }
UKL_INLINE void ukl_tg_barrier_device() { barrier(CLK_LOCAL_MEM_FENCE | CLK_GLOBAL_MEM_FENCE); }

// ukl/dot.h: an f16's conversion, OpenCL C's own (`vload_half`, which needs no `cl_khr_fp16`). The CPU's vector code
// (`__UKL_VEC`, rerail-ukl-vec) reads this dialect with no `half` type: it converts by dot.h's reference, in lanes.
#if !defined(__UKL_VEC)
#define UKL_NATIVE_F16 1
UKL_INLINE float ukl_f16_to_f32_native(uint32_t h)
{
    ushort v = (ushort)h;
    return vload_half(0, (const __private half*)&v);
}
#endif
#if defined(UKL_OPENCL_AMD_DOT)
// AMD's dot products (RDNA2, `gfx103x`: the host defines `UKL_OPENCL_AMD_DOT` for those alone, whose instructions
// these are): `v_dot4_i32_i8`, `v_dot4_u32_u8` and `v_dot2_f32_f16`, none clamping. The last rounds the exact sum once
// (ukl/dot.h).
#pragma OPENCL EXTENSION cl_khr_fp16 : enable
#define UKL_NATIVE_DOT4 1
UKL_INLINE int32_t ukl_dot4_i8_native(uint32_t a, uint32_t b, int32_t acc) { return __builtin_amdgcn_sdot4((int)a, (int)b, acc, false); }
UKL_INLINE uint32_t ukl_dot4_u8_native(uint32_t a, uint32_t b, uint32_t acc) { return __builtin_amdgcn_udot4(a, b, acc, false); }
#define UKL_NATIVE_DOT2_F16 1
UKL_INLINE float ukl_dot2_f16_native(uint32_t a, uint32_t b, float acc) { return __builtin_amdgcn_fdot2(as_half2(a), as_half2(b), acc, false); }
#elif defined(UKL_OPENCL_INT_DOT)
// `cl_khr_integer_dot_product` (OpenCL C 3.0): the bytes' dot product, added to `acc` wrapping.
#define UKL_NATIVE_DOT4 1
UKL_INLINE int32_t ukl_dot4_i8_native(uint32_t a, uint32_t b, int32_t acc) { return (int32_t)((uint32_t)acc + (uint32_t)dot(as_char4(a), as_char4(b))); }
UKL_INLINE uint32_t ukl_dot4_u8_native(uint32_t a, uint32_t b, uint32_t acc) { return acc + dot(as_uchar4(a), as_uchar4(b)); }
#endif

// A function NVIDIA's OpenCL keeps a call (`UKL_OPENCL_NV_APART`; inlined on every other backend, below): the join
// program's `phase_enter`, on the GB10 (the driver's of 580.95.05). Inlined into `prog_finish`, its optimizer broke
// `join_run` (-36, then -9999 on every launch after); called, or with `prog_finish` alone not optimized, it passes, as
// the same source does under NVIDIA's CUDA compiler (decision 0749 step 6; decision 0731 met this driver's optimizer on
// the join program before).
#if defined(UKL_OPENCL_NVIDIA)
#define UKL_OPENCL_NV_APART static __attribute__((noinline))
#endif

#if defined(UKL_OPENCL_NVIDIA)
// NVIDIA's warps, 32 lanes, by their own instructions in inline PTX (NVIDIA's OpenCL compiler takes it): CUDA's
// `__shfl_sync` and `__ballot_sync` of the full warp, as the CUDA shim's. A thread's lane is its index in the
// threadgroup mod 32, as NVIDIA makes warps of it (the host checks both at the device's opening, `nv_warps_are`).
// Each SIMD group's operation is its own warp's: groups of a threadgroup may take different paths, as on CUDA. The
// emulation below, whose exchange is the threadgroup's barrier, needs every group at each one, so it runs at a
// threadgroup of one SIMD group (`UKL_MAX_BARRIER_WIDTH`).
UKL_INLINE uint32_t __ukl_nv_read(uint32_t v, uint32_t from)
{
    uint32_t r;
    asm volatile("shfl.sync.idx.b32 %0, %1, %2, 0x1f, 0xffffffff;" : "=r"(r) : "r"(v), "r"(from & 31u));
    return r;
}
UKL_INLINE uint32_t ukl_sg_shuffle(uint32_t v, uint32_t lane __UKL_PARAMS) { return __ukl_nv_read(v, lane); }
UKL_INLINE uint32_t ukl_sg_shuffle_up(uint32_t v, uint32_t d __UKL_PARAMS)
{
    uint32_t l = __UKL_CL_LANE;
    return __ukl_nv_read(v, l >= d ? l - d : l);
}
UKL_INLINE uint32_t ukl_sg_shuffle_down(uint32_t v, uint32_t d __UKL_PARAMS)
{
    uint32_t l = __UKL_CL_LANE;
    return __ukl_nv_read(v, l + d < UKL_SIMD_WIDTH ? l + d : l);
}
UKL_INLINE uint32_t ukl_sg_shuffle_xor(uint32_t v, uint32_t m __UKL_PARAMS) { return __ukl_nv_read(v, __UKL_CL_LANE ^ m); }
UKL_INLINE ukl_mask_t ukl_sg_ballot(bool b __UKL_PARAMS)
{
    uint32_t r, x = b ? 1u : 0u;
    asm volatile("{ .reg .pred p; setp.ne.u32 p, %1, 0; vote.sync.ballot.b32 %0, p, 0xffffffff; }" : "=r"(r) : "r"(x));
    return r;
}
UKL_INLINE void ukl_sg_barrier()
{
    mem_fence(CLK_LOCAL_MEM_FENCE | CLK_GLOBAL_MEM_FENCE);
    asm volatile("bar.warp.sync 0xffffffff;" ::: "memory");
}
#elif defined(UKL_OPENCL_EMULATED_SG)
// The SIMD group through threadgroup memory: each thread writes its value to its word of `__ukl_sg`, and reads its
// source lane's. A barrier before the write keeps the last operation's reads ahead of it; one after makes the
// writes seen. OpenCL 1.2's barrier is the workgroup's: every live thread of the threadgroup reaches each operation.
// A lane outside the group, or the group's own (`shuffle_up` below lane `d`, `shuffle_down` past the last lane),
// reads its own value, as CUDA's do.
// The exchange and the ballot are functions of their own, never inlined (`__UKL_CL_EXCHANGE`): one barrier pair that
// every operation of the program calls. Inlined, NVIDIA's OpenCL compiler (on a GB10, the driver's of 580.95.05) moved
// the join program's into a form whose barriers its lanes never all reached: `join_phase` faulted (-36), and passed
// with the compiler's optimization off (`-cl-opt-disable`) or with these not inlined (decision 0731).
#define __UKL_CL_EXCHANGE static __attribute__((noinline))
// A threadgroup of one SIMD group: a kernel that runs its groups on paths of their own (a SIMD group a row, the join
// program's text stages) pairs the barriers of different groups at a wider one.
#if UKL_MAX_BARRIER_WIDTH != UKL_SIMD_WIDTH
#  error "ukl/backend.h: OpenCL's emulated SIMD group takes a threadgroup of one SIMD group (UKL_MAX_BARRIER_WIDTH == UKL_SIMD_WIDTH)"
#endif
__UKL_CL_EXCHANGE uint32_t __ukl_cl_exchange(uint32_t v, uint32_t from __UKL_PARAMS)
{
    uint32_t l = __ukl_cl_lid();
    barrier(CLK_LOCAL_MEM_FENCE);
    __ukl_sg[l] = v;
    barrier(CLK_LOCAL_MEM_FENCE);
    return __ukl_sg[(l & ~(UKL_SIMD_WIDTH - 1u)) + (from & (UKL_SIMD_WIDTH - 1u))];
}
UKL_INLINE uint32_t ukl_sg_shuffle(uint32_t v, uint32_t lane __UKL_PARAMS) { return __ukl_cl_exchange(v, lane __UKL_ARGS); }
UKL_INLINE uint32_t ukl_sg_shuffle_up(uint32_t v, uint32_t d __UKL_PARAMS)
{
    uint32_t l = __UKL_CL_LANE;
    return __ukl_cl_exchange(v, l >= d ? l - d : l __UKL_ARGS);
}
UKL_INLINE uint32_t ukl_sg_shuffle_down(uint32_t v, uint32_t d __UKL_PARAMS)
{
    uint32_t l = __UKL_CL_LANE;
    return __ukl_cl_exchange(v, l + d < UKL_SIMD_WIDTH ? l + d : l __UKL_ARGS);
}
UKL_INLINE uint32_t ukl_sg_shuffle_xor(uint32_t v, uint32_t m __UKL_PARAMS) { return __ukl_cl_exchange(v, __UKL_CL_LANE ^ m __UKL_ARGS); }
// The ballot: every lane reads the group's words.
__UKL_CL_EXCHANGE ukl_mask_t ukl_sg_ballot(bool b __UKL_PARAMS)
{
    uint32_t l = __ukl_cl_lid(), base = l & ~(UKL_SIMD_WIDTH - 1u);
    barrier(CLK_LOCAL_MEM_FENCE);
    __ukl_sg[l] = b ? 1u : 0u;
    barrier(CLK_LOCAL_MEM_FENCE);
    uint32_t m = 0u;
    for (uint32_t j = 0u; j < UKL_SIMD_WIDTH; j++)
        m |= __ukl_sg[base + j] << j;
    return m;
}
UKL_INLINE void ukl_sg_barrier() { barrier(CLK_LOCAL_MEM_FENCE | CLK_GLOBAL_MEM_FENCE); }
#elif defined(UKL_OPENCL_SUBGROUPS) && defined(UKL_OPENCL_AMD)
// AMD's waves, `UKL_SIMD_WIDTH` (32) lanes (the host checks the width at the device's opening): AMD's OpenCL 2.0 has
// `cl_khr_subgroups` (reductions, scans, broadcast, barrier) but no shuffle or ballot extension, so those are the
// wave's own: `ds_bpermute` (each lane reads the lane at its byte address, a lane's 4 bytes) and `ballot_w32`. A lane
// outside the group, or the group's own (`shuffle_up` below lane `d`, `shuffle_down` past the last lane), reads its own
// value, as CUDA's and the emulation's do.
UKL_INLINE uint32_t __ukl_amd_read(uint32_t v, uint32_t from) { return (uint32_t)__builtin_amdgcn_ds_bpermute((int)((from & (UKL_SIMD_WIDTH - 1u)) << 2), (int)v); }
UKL_INLINE uint32_t ukl_sg_shuffle(uint32_t v, uint32_t lane __UKL_PARAMS) { return __ukl_amd_read(v, lane); }
UKL_INLINE uint32_t ukl_sg_shuffle_up(uint32_t v, uint32_t d __UKL_PARAMS)
{
    uint32_t l = __UKL_CL_LANE;
    return __ukl_amd_read(v, l >= d ? l - d : l);
}
UKL_INLINE uint32_t ukl_sg_shuffle_down(uint32_t v, uint32_t d __UKL_PARAMS)
{
    uint32_t l = __UKL_CL_LANE;
    return __ukl_amd_read(v, l + d < UKL_SIMD_WIDTH ? l + d : l);
}
UKL_INLINE uint32_t ukl_sg_shuffle_xor(uint32_t v, uint32_t m __UKL_PARAMS) { return __ukl_amd_read(v, __UKL_CL_LANE ^ m); }
UKL_INLINE ukl_mask_t ukl_sg_ballot(bool b __UKL_PARAMS) { return (ukl_mask_t)__builtin_amdgcn_ballot_w32(b); }
UKL_INLINE void ukl_sg_barrier() { sub_group_barrier(CLK_LOCAL_MEM_FENCE | CLK_GLOBAL_MEM_FENCE); }
// No native forms: on a Radeon 680M (gfx1035, driver 32.0.21030.2001) `cl_khr_subgroups`' scans and reductions in
// the engine's kernels worked on each 16-lane row of the 32-lane wave apart, while a small kernel's were right: the
// block interpreter's `sub_group_scan_inclusive_add` scanned the second row without the first row's total, and the
// device scan's `sub_group_reduce_add` gave a 1,024-value tile half its sum (a kind-set axis lost half its rows). So
// both are the shuffles' (`ukl/simd.h`), `ds_bpermute` above.
#elif defined(UKL_OPENCL_SUBGROUPS)
// The device's sub-groups, `UKL_SIMD_WIDTH` lanes (the shim requires it of each kernel): OpenCL 3.0's functions. A lane outside
// the group, or the group's own (`shuffle_up` below lane `d`, `shuffle_down` past the last lane), reads its own
// value, as CUDA's and the emulation's do; the device's functions leave those undefined.
UKL_INLINE uint32_t ukl_sg_shuffle(uint32_t v, uint32_t lane __UKL_PARAMS) { return sub_group_shuffle(v, lane & (UKL_SIMD_WIDTH - 1u)); }
UKL_INLINE uint32_t ukl_sg_shuffle_up(uint32_t v, uint32_t d __UKL_PARAMS)
{
    uint32_t r = sub_group_shuffle_up(v, d);
    return __UKL_CL_LANE >= d ? r : v;
}
UKL_INLINE uint32_t ukl_sg_shuffle_down(uint32_t v, uint32_t d __UKL_PARAMS)
{
    uint32_t r = sub_group_shuffle_down(v, d);
    return __UKL_CL_LANE + d < UKL_SIMD_WIDTH ? r : v;
}
UKL_INLINE uint32_t ukl_sg_shuffle_xor(uint32_t v, uint32_t m __UKL_PARAMS) { return sub_group_shuffle_xor(v, m & (UKL_SIMD_WIDTH - 1u)); }
UKL_INLINE ukl_mask_t ukl_sg_ballot(bool b __UKL_PARAMS) { return sub_group_ballot(b ? 1 : 0).x; }
UKL_INLINE void ukl_sg_barrier() { sub_group_barrier(CLK_LOCAL_MEM_FENCE | CLK_GLOBAL_MEM_FENCE); }
#elif UKL_SIMD_WIDTH == 1
// A group of one lane: every lane reads its own value.
UKL_INLINE uint32_t ukl_sg_shuffle(uint32_t v, uint32_t lane __UKL_PARAMS) { return v; }
UKL_INLINE uint32_t ukl_sg_shuffle_up(uint32_t v, uint32_t d __UKL_PARAMS) { return v; }
UKL_INLINE uint32_t ukl_sg_shuffle_down(uint32_t v, uint32_t d __UKL_PARAMS) { return v; }
UKL_INLINE uint32_t ukl_sg_shuffle_xor(uint32_t v, uint32_t m __UKL_PARAMS) { return v; }
UKL_INLINE ukl_mask_t ukl_sg_ballot(bool b __UKL_PARAMS) { return b ? 1u : 0u; }
UKL_INLINE void ukl_sg_barrier() { mem_fence(CLK_LOCAL_MEM_FENCE | CLK_GLOBAL_MEM_FENCE); }
#else
#  error "ukl/backend.h: OpenCL's emulated SIMD groups are 32 lanes or 1"
#endif

// Relaxed atomics on a device word (OpenCL 1.2's are relaxed), and a fence. OpenCL 1.2 has no coherent memory but
// its atomics: a plain load, `volatile` or not, may be answered by a cache another threadgroup's write has not
// reached (Apple's). So an atomic load is an atomic read-modify-write that changes nothing, an atomic store an
// exchange, and a coherent load (`ukl_ldc_*`, ukl/memory.h) reads its words' halves so.
UKL_INLINE uint32_t ukl_atomic_load(UKL_GLOBAL uint32_t* p) { return atomic_or((volatile __global uint32_t*)p, 0u); }
// A poll of a word another group writes (Metal's comment): every atomic load here is already one.
UKL_INLINE uint32_t ukl_atomic_poll(UKL_GLOBAL uint32_t* p) { return ukl_atomic_load(p); }
UKL_INLINE void ukl_atomic_store(UKL_GLOBAL uint32_t* p, uint32_t v) { (void)atomic_xchg((volatile __global uint32_t*)p, v); }
UKL_INLINE uint64_t __ukl_cl_coherent_load64(volatile __global const uint64_t* p)
{
    volatile __global uint32_t* w = (volatile __global uint32_t*)p;
    return (uint64_t)atomic_or(w, 0u) | ((uint64_t)atomic_or(w + 1, 0u) << 32);
}
#define UKL_COHERENT_LOAD64(p) __ukl_cl_coherent_load64(p)
// The bits `m` of the 64-bit word at `p` set to `x`'s, by halves: each half's bits cleared, then set, by atomics that
// leave its other bits as another thread writes them.
UKL_INLINE void __ukl_cl_coherent_store_bits64(volatile __global uint64_t* p, uint64_t m, uint64_t x)
{
    volatile __global uint32_t* w = (volatile __global uint32_t*)p;
    uint32_t ml = (uint32_t)m, mh = (uint32_t)(m >> 32), xl = (uint32_t)x & ml, xh = (uint32_t)(x >> 32) & mh;
    if (ml != 0u) {
        atomic_and(w, ~ml);
        atomic_or(w, xl);
    }
    if (mh != 0u) {
        atomic_and(w + 1, ~mh);
        atomic_or(w + 1, xh);
    }
}
#define UKL_COHERENT_STORE_BITS64(p, m, x) __ukl_cl_coherent_store_bits64(p, m, x)
UKL_INLINE uint32_t ukl_atomic_add(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomic_add((volatile __global uint32_t*)p, v); }
UKL_INLINE uint32_t ukl_atomic_sub(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomic_sub((volatile __global uint32_t*)p, v); }
UKL_INLINE uint32_t ukl_atomic_or(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomic_or((volatile __global uint32_t*)p, v); }
UKL_INLINE uint32_t ukl_atomic_and(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomic_and((volatile __global uint32_t*)p, v); }
UKL_INLINE uint32_t ukl_atomic_exchange(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomic_xchg((volatile __global uint32_t*)p, v); }
UKL_INLINE uint32_t ukl_atomic_min(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomic_min((volatile __global uint32_t*)p, v); }
UKL_INLINE uint32_t ukl_atomic_max(UKL_GLOBAL uint32_t* p, uint32_t v) { return atomic_max((volatile __global uint32_t*)p, v); }
UKL_INLINE uint32_t ukl_atomic_cas(UKL_GLOBAL uint32_t* p, uint32_t e, uint32_t n) { return atomic_cmpxchg((volatile __global uint32_t*)p, e, n); }
// A fence between this thread's device accesses as other threads see them. OpenCL 1.2's `mem_fence` orders a
// work-item's own accesses alone; OpenCL C 3.0 (the device's sub-groups, `UKL_OPENCL_SUBGROUPS`) has a fence of device
// scope (2.0's too: AMD's waves). Without it, on an Arc 140V a pool's taker read a pushed block's link from before its
// push, and a block was handed out twice (`ukl/pool.h`).
#if defined(UKL_OPENCL_SUBGROUPS)
UKL_INLINE void ukl_fence_device() { atomic_work_item_fence(CLK_GLOBAL_MEM_FENCE, memory_order_seq_cst, memory_scope_device); }
#else
UKL_INLINE void ukl_fence_device() { mem_fence(CLK_GLOBAL_MEM_FENCE); }
#endif
UKL_INLINE uint32_t ukl_atomic_add_local(UKL_LOCAL uint32_t* p, uint32_t v) { return atomic_add((volatile __local uint32_t*)p, v); }
UKL_INLINE uint32_t ukl_atomic_load_local(UKL_LOCAL uint32_t* p) { return *(volatile __local uint32_t*)p; }
UKL_INLINE void ukl_atomic_store_local(UKL_LOCAL uint32_t* p, uint32_t v) { atomic_xchg((volatile __local uint32_t*)p, v); }
#define UKL_CONSTANT_U32(name) __constant uint32_t name = (UKL_CONSTANT_0);

#elif defined(UKL_WEBGPU)

// WebGPU (ukl_webgpu_shim.h): C that rerail-ukl-vec's WGSL printer writes as WGSL construct by construct. Each
// intrinsic is WGSL's own builtin, by a macro, so the WGSL calls it where the kernel does; the printer knows WGSL's
// builtins by name. Address spaces are no qualifiers: a pointer's binding is the printer's to find. A function is a
// WGSL function: WGSL's compilers inline as they choose.
#define UKL_INLINE static
#define UKL_FUNC static
#define UKL_COLD static
#define UKL_ONCE static
#define UKL_SHARED static
#define UKL_LARGE static
#define UKL_RARE static
#define UKL_GLOBAL
#define UKL_COHERENT
#define UKL_LOCAL
#define UKL_PRIVATE
#define UKL_TABLE const
#define UKL_TABLE_SPACE const
#define UKL_STATIC_ASSERT(c, m) _Static_assert(c, m)

#define ukl_popcount32(x) countOneBits(x)
#define ukl_clz32(x) countLeadingZeros(x)
#define ukl_ctz32(x) countTrailingZeros(x)

// 64-bit values are two words in WGSL (rerail-ukl-vec's printer: a `vec2u`): their counts of the words', and the high
// half of a product of the four 32-bit products, which the printer writes of 16-bit halves (WGSL has no `mulhi`).
UKL_INLINE uint32_t ukl_popcount64(uint64_t x) { return countOneBits((uint32_t)x) + countOneBits((uint32_t)(x >> 32)); }
UKL_INLINE uint32_t ukl_clz64(uint64_t x)
{
    uint32_t hi = (uint32_t)(x >> 32);
    return hi != 0u ? countLeadingZeros(hi) : 32u + countLeadingZeros((uint32_t)x);
}
UKL_INLINE uint32_t ukl_ctz64(uint64_t x)
{
    uint32_t lo = (uint32_t)x;
    return lo != 0u ? countTrailingZeros(lo) : 32u + countTrailingZeros((uint32_t)(x >> 32));
}
UKL_INLINE uint64_t ukl_umulhi64(uint64_t a, uint64_t b)
{
    uint32_t a0 = (uint32_t)a, a1 = (uint32_t)(a >> 32), b0 = (uint32_t)b, b1 = (uint32_t)(b >> 32);
    uint64_t lh = (uint64_t)a0 * b1, hl = (uint64_t)a1 * b0;
    uint64_t mid = (((uint64_t)a0 * b0) >> 32) + (uint32_t)lh + (uint32_t)hl;
    return (uint64_t)a1 * b1 + (lh >> 32) + (hl >> 32) + (mid >> 32);
}
UKL_INLINE int64_t ukl_mulhi64(int64_t a, int64_t b)
{
    uint64_t h = ukl_umulhi64((uint64_t)a, (uint64_t)b);
    return (int64_t)(h - (a < 0 ? (uint64_t)b : 0u) - (b < 0 ? (uint64_t)a : 0u));
}

#define ukl_tg_barrier() workgroupBarrier()
#define ukl_tg_barrier_device() (storageBarrier(), workgroupBarrier())

// Relaxed atomics on a 32-bit word, in a buffer or in workgroup memory alike (WGSL's are relaxed). A poll is a load:
// WGSL's atomics read the word where its writes meet.
#define ukl_atomic_load(p) atomicLoad(p)
#define ukl_atomic_poll(p) atomicLoad(p)
#define ukl_atomic_store(p, v) atomicStore((p), (v))
#define ukl_atomic_add(p, v) atomicAdd((p), (v))
#define ukl_atomic_sub(p, v) atomicSub((p), (v))
#define ukl_atomic_or(p, v) atomicOr((p), (v))
#define ukl_atomic_and(p, v) atomicAnd((p), (v))
#define ukl_atomic_exchange(p, v) atomicExchange((p), (v))
#define ukl_atomic_cas(p, e, n) __wgsl_cas((p), (e), (n))
// The invocation's index in the dispatch (x fastest), for a protocol of its own where plain data is not shared within
// a dispatch (`<ukl/msg.h>`'s `UKL_SHARE` 0): WebGPU's only.
#define ukl_invocation() __wgsl_invocation()
// A row another group writes holds atomic words in WGSL, every access an atomic: a coherent value (`ukl_ldc_*`,
// `ukl_stc_*`, ukl/memory.h) is read and written by its 32-bit halves, as OpenCL 1.2's. A store sets its bits of
// each half by an and and an or, so a thread writing another byte of the word meanwhile keeps it.
UKL_INLINE uint64_t ukl_wgsl_coherent_load64(UKL_GLOBAL const uint64_t* p)
{
    UKL_GLOBAL uint32_t* w = (UKL_GLOBAL uint32_t*)p;
    return (uint64_t)atomicLoad(&w[0]) | ((uint64_t)atomicLoad(&w[1]) << 32);
}
#define UKL_COHERENT_LOAD64(p) ukl_wgsl_coherent_load64(p)
UKL_INLINE void ukl_wgsl_coherent_store_bits64(UKL_GLOBAL uint64_t* p, uint64_t m, uint64_t x)
{
    UKL_GLOBAL uint32_t* w = (UKL_GLOBAL uint32_t*)p;
    uint32_t ml = (uint32_t)m, mh = (uint32_t)(m >> 32), xl = (uint32_t)x & ml, xh = (uint32_t)(x >> 32) & mh;
    if (ml != 0u) {
        atomicAnd(&w[0], ~ml);
        atomicOr(&w[0], xl);
    }
    if (mh != 0u) {
        atomicAnd(&w[1], ~mh);
        atomicOr(&w[1], xh);
    }
}
#define UKL_COHERENT_STORE_BITS64(p, m, x) ukl_wgsl_coherent_store_bits64(p, m, x)
#define ukl_atomic_min(p, v) atomicMin((p), (v))
#define ukl_atomic_max(p, v) atomicMax((p), (v))
#define ukl_atomic_add_local(p, v) atomicAdd((p), (v))
#define ukl_atomic_load_local(p) atomicLoad(p)
#define ukl_atomic_store_local(p, v) atomicStore((p), (v))

// The SIMD group: WGSL's subgroup, at the device's size (`UKL_SIMD_WIDTH`, which the kernel is compiled for), its
// lanes a 1-D workgroup's invocations in order. Shuffles as Metal's: a lane out of the group reads its own value
// (WGSL leaves it undefined, so those that can be out say so). The ballot is the first word of WGSL's.
#define ukl_sg_shuffle(v, l) subgroupShuffle((v), (l))
#define ukl_sg_shuffle_xor(v, m) subgroupShuffleXor((v), (m))
UKL_INLINE uint32_t ukl_sg_shuffle_up(uint32_t v, uint32_t d)
{
    uint32_t r = subgroupShuffleUp(v, d);
    return subgroupInvocationId() >= d ? r : v;
}
UKL_INLINE uint32_t ukl_sg_shuffle_down(uint32_t v, uint32_t d)
{
    uint32_t r = subgroupShuffleDown(v, d);
    return subgroupInvocationId() + d < UKL_SIMD_WIDTH ? r : v;
}
#if UKL_SIMD_WIDTH <= 32
#define ukl_sg_ballot(b) subgroupBallot(b).x
#endif
#define UKL_NATIVE_SG_REDUCE 1
#define ukl_sg_sum_native(v) subgroupAdd(v)
#define ukl_sg_min_native(v) subgroupMin(v)
#define ukl_sg_max_native(v) subgroupMax(v)
#define UKL_NATIVE_SG_SCAN 1
#define ukl_sg_inclusive_sum_native(v) subgroupInclusiveAdd(v)
#define ukl_sg_exclusive_sum_native(v) subgroupExclusiveAdd(v)

#else
#  error "the UKL library has no intrinsics for this backend (ukl/backend.h)"
#endif

#if !defined(UKL_WEBGPU) && !defined(ukl_msg_fence_device)
#define ukl_msg_fence_device ukl_fence_device
#endif

// The same atomics on a coherent word (`UKL_COHERENT`): an atomic is served where the word's writes meet already.
// Overloads in C++ backends whose coherent memory is a qualifier of its own: Metal's `coherent(device)`, and CUDA's
// (and HIP's) `volatile`, which C++ does not drop on its own (a join program's worker, decision 0603, did not compile
// on NVRTC). OpenCL C takes a `volatile` pointer where a plain one is asked; the CPU's blocks are never coherent.
#if defined(UKL_METAL) || defined(UKL_CUDA)
#define __UKL_COHERENT_ATOMIC(op)                                                                                     \
    UKL_INLINE uint32_t ukl_atomic_##op(UKL_COHERENT uint32_t* p, uint32_t v) { return ukl_atomic_##op((UKL_GLOBAL uint32_t*)p, v); }
__UKL_COHERENT_ATOMIC(add)
__UKL_COHERENT_ATOMIC(sub)
__UKL_COHERENT_ATOMIC(or)
__UKL_COHERENT_ATOMIC(and)
__UKL_COHERENT_ATOMIC(exchange)
__UKL_COHERENT_ATOMIC(min)
__UKL_COHERENT_ATOMIC(max)
#undef __UKL_COHERENT_ATOMIC
UKL_INLINE uint32_t ukl_atomic_load(UKL_COHERENT uint32_t* p) { return ukl_atomic_load((UKL_GLOBAL uint32_t*)p); }
UKL_INLINE uint32_t ukl_atomic_poll(UKL_COHERENT uint32_t* p) { return ukl_atomic_poll((UKL_GLOBAL uint32_t*)p); }
UKL_INLINE void ukl_atomic_store(UKL_COHERENT uint32_t* p, uint32_t v) { ukl_atomic_store((UKL_GLOBAL uint32_t*)p, v); }
UKL_INLINE uint32_t ukl_atomic_cas(UKL_COHERENT uint32_t* p, uint32_t e, uint32_t n) { return ukl_atomic_cas((UKL_GLOBAL uint32_t*)p, e, n); }
#endif

// Written once for every backend whose language is C++ (Metal, CUDA, the CPU); a C backend (OpenCL) defines them in
// its section. A function defined for several types (by a macro over the type) is `UKL_OVERLOAD`, so its callers
// need not name the type; a check on types and layouts is `UKL_STATIC_ASSERT`.
#ifndef UKL_OVERLOAD
#define UKL_OVERLOAD
#endif
// A lane mask's set lanes; its lowest set lane (the width when none); lane `l`'s bit; the lanes below `l`; how many
// of `m`'s are below `l` (a compaction's slot).
#if UKL_SIMD_WIDTH > 32
UKL_INLINE uint32_t ukl_mask_count(ukl_mask_t m) { return ukl_popcount64(m); }
UKL_INLINE uint32_t ukl_mask_lowest(ukl_mask_t m) { return ukl_ctz64(m); }
#else
UKL_INLINE uint32_t ukl_mask_count(ukl_mask_t m) { return ukl_popcount32(m); }
UKL_INLINE uint32_t ukl_mask_lowest(ukl_mask_t m) { return ukl_ctz32(m); }
#endif
UKL_INLINE ukl_mask_t ukl_mask_lane(uint32_t l) { return (ukl_mask_t)1u << l; }
UKL_INLINE ukl_mask_t ukl_mask_below(uint32_t l) { return l >= 8u * (uint32_t)sizeof(ukl_mask_t) ? ~(ukl_mask_t)0u : ukl_mask_lane(l) - 1u; }
UKL_INLINE uint32_t ukl_mask_rank(ukl_mask_t m, uint32_t l) { return ukl_mask_count(m & ukl_mask_below(l)); }

#ifndef UKL_STATIC_ASSERT
#define UKL_STATIC_ASSERT(c, m) static_assert(c, m)
#endif
// A field's offset, as a constant for `UKL_STATIC_ASSERT`. NVRTC (its front end is EDG's) has no `offsetof` nor
// `__builtin_offsetof`, and no standard headers; EDG's own `__INTADDR__` makes the address a constant.
#ifndef UKL_OFFSETOF
#if defined(UKL_CUDA) && !defined(UKL_HIP)
#define UKL_OFFSETOF(T, f) ((unsigned long)__INTADDR__(&(((T*)0)->f)))
#else
#define UKL_OFFSETOF(T, f) __builtin_offsetof(T, f)
#endif
#endif

// A word record (decision 0603 step 5b): a struct whose words a kernel writes and other groups read one word at a
// time, coherent: offsets into an arena, counts, sizes, never a pointer. `UKL_WORD_RECORD(T, f, ...)` names every
// field of `T`, and the compiler refuses the record when one is a pointer (a pointer has no remainder) or not 32 bits,
// or when a field is left out (their sizes are not the record's). A word is read by its index (`UKL_WORD_INDEX`),
// which names a record's field only. A coherent load of a struct holding pointers crashed the M1's Metal compiler
// service at each try, and the offline check did not show it: a pointer in a record is an error here instead.
#define __UKL_WORD_SIZE(T, f) + (0u * sizeof(((UKL_PRIVATE T*)0)->f % 1u) + (sizeof(((UKL_PRIVATE T*)0)->f) == 4u ? 4u : 1u))
#define __UKL_EACH_1(m, T, a) m(T, a)
#define __UKL_EACH_2(m, T, a, ...) m(T, a) __UKL_EACH_1(m, T, __VA_ARGS__)
#define __UKL_EACH_3(m, T, a, ...) m(T, a) __UKL_EACH_2(m, T, __VA_ARGS__)
#define __UKL_EACH_4(m, T, a, ...) m(T, a) __UKL_EACH_3(m, T, __VA_ARGS__)
#define __UKL_EACH_5(m, T, a, ...) m(T, a) __UKL_EACH_4(m, T, __VA_ARGS__)
#define __UKL_EACH_6(m, T, a, ...) m(T, a) __UKL_EACH_5(m, T, __VA_ARGS__)
#define __UKL_EACH_7(m, T, a, ...) m(T, a) __UKL_EACH_6(m, T, __VA_ARGS__)
#define __UKL_EACH_8(m, T, a, ...) m(T, a) __UKL_EACH_7(m, T, __VA_ARGS__)
#define __UKL_EACH_9(m, T, a, ...) m(T, a) __UKL_EACH_8(m, T, __VA_ARGS__)
#define __UKL_EACH_10(m, T, a, ...) m(T, a) __UKL_EACH_9(m, T, __VA_ARGS__)
#define __UKL_EACH_11(m, T, a, ...) m(T, a) __UKL_EACH_10(m, T, __VA_ARGS__)
#define __UKL_EACH_12(m, T, a, ...) m(T, a) __UKL_EACH_11(m, T, __VA_ARGS__)
#define __UKL_EACH_N(_1, _2, _3, _4, _5, _6, _7, _8, _9, _10, _11, _12, N, ...) N
#define __UKL_EACH_CAT(a, b) a##b
#define __UKL_EACH_AT(n) __UKL_EACH_CAT(__UKL_EACH_, n)
#define __UKL_EACH(m, T, ...) __UKL_EACH_AT(__UKL_EACH_N(__VA_ARGS__, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0))(m, T, __VA_ARGS__)
#define UKL_WORD_RECORD(T, ...)                                                                                        \
    enum { T##_is_a_word_record = 1 };                                                                                 \
    UKL_STATIC_ASSERT(sizeof(T) == 0u __UKL_EACH(__UKL_WORD_SIZE, T, __VA_ARGS__), #T ": a word record's fields are its 32-bit words, all named")
#define UKL_WORD_INDEX(T, f) ((uint32_t)T##_is_a_word_record * (uint32_t)(UKL_OFFSETOF(T, f) / 4u))

// A program's specialization constant (decision 0440 step B): `UKL_CONSTANT_U32(name)` declares `name`, a uint32_t
// fixed when the program is made, so the compiler folds it (the label passes' tape format). Metal's function constant
// 0; elsewhere the define `UKL_CONSTANT_0` each value's program is compiled with (`rerail_gpu::kernels::program_with`).
#ifndef UKL_CONSTANT_U32
#define UKL_CONSTANT_U32(name) static const uint32_t name = (UKL_CONSTANT_0);
#endif

// An `if`'s condition most of a SIMD group's lanes take, or few do: a hint where the backend's vectorizer reads one
// (`UKL_VEC`'s, above), and the condition itself elsewhere.
#ifndef UKL_LIKELY
#define UKL_LIKELY(c) (c)
#endif
#ifndef UKL_UNLIKELY
#define UKL_UNLIKELY(c) (c)
#endif

// A poll of another group's progress: nothing on a GPU, where the groups run at once.
#ifndef ukl_poll_yield
#define ukl_poll_yield() ((void)0)
#endif

// The device's clock in nanoseconds, for a measurement's trace: CUDA's global timer; on AMD's GPUs the constant-rate
// counter HIP reads (`wall_clock64`, 100 MHz: `the_device_clock_counts_nanoseconds`); the CPU's counter on arm64
// (above). 0 where the backend gives a kernel no clock (Metal, OpenCL C).
#ifndef ukl_clock_ns
#if defined(UKL_HIP)
UKL_INLINE uint64_t ukl_clock_ns(void) { return (uint64_t)wall_clock64() * 10u; }
#elif defined(UKL_CUDA)
UKL_INLINE uint64_t ukl_clock_ns(void) { uint64_t t; asm volatile("mov.u64 %0, %%globaltimer;" : "=l"(t)); return t; }
#else
#define ukl_clock_ns() ((uint64_t)0)
#endif
#endif

// A kernel's tail call of the launch the host bound as its tail, at the counts it wrote (three words; decision 0731):
// the CUDA shim's where the target has it (`UKL_HAS_DEVICE_ENQUEUE`). Elsewhere none: 0, and the host launches the
// tail itself, indirectly, after this launch (`launch_tailed`'s fallback). Called by one thread, after its writes of
// the counts.
#ifndef ukl_tail_launch
#define ukl_tail_launch(Counts) ((void)(Counts), 0)
#endif

// `UKL_OPENCL_NV_APART` (above) on every backend but NVIDIA's OpenCL: inlined.
#ifndef UKL_OPENCL_NV_APART
#define UKL_OPENCL_NV_APART UKL_INLINE
#endif

// A loop of a constant count unrolled whole (its arrays indexed by constants: registers, not a stack): clang's and
// nvcc's take the pragma; a compiler that does not know it ignores it (C99 6.10.6), the loop as written.
#ifndef UKL_UNROLL
#define UKL_UNROLL _Pragma("unroll")
#endif

// A function on a kernel's hot path, inlined at every call: the vector path's own (above), else `UKL_INLINE` (CUDA's
// `__forceinline__`; another backend's compiler's choice).
#ifndef UKL_HOT
#define UKL_HOT UKL_INLINE
#endif
