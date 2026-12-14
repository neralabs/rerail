/** ukl_cuda_shim.h                                     -*- C++ -*-
    Copyright (c) Jeremy Barnes.  All rights reserved.
    Used here under the Apache License, Version 2.0: MLDB's license is https://github.com/mldbai/mldb/blob/e3caed6fa44782d08eb640702fd60e9a2576d939/LICENSE
    This file is part of MLDB.

    UKL's shim for CUDA: a UKL kernel as CUDA C++ for NVRTC.

    Adapted in Rerail (decision 0440 step 2) from upstream's draft, following the Metal shim beside it:
    - no host code: the C++ registration (`registerCudaKernel`) is gone; the Rust host finds a kernel by its
      unmangled name (`extern "C"`) and binds its arguments in its rows' order;
    - no system headers (NVRTC has none): the fixed-width types and `INFINITY` are defined here;
    - a kernel's threadgroup memory (`RWLOCAL` rows) is CUDA's dynamic shared memory: the kernel takes each
      such row as a byte offset into it, which the host chooses (aligned to 16) with the launch's total size;
    - positions: `GID0` is `blockIdx.x * blockDim.x + threadIdx.x` (upstream multiplied by `gridDim`);
    - SIMD-group operations are warp intrinsics over the full warp (`*_sync(0xffffffff, ...)`): every lane of
      the warp must call them (they are convergent), as Metal's simd_* functions require of their SIMD group.

    HIP (UKL_HIP, decision 0440 "HIP") is CUDA's language for hiprtc: this shim, with a wavefront for a warp (32
    or 64 lanes, `__AMDGCN_WAVEFRONT_SIZE`), AMD's SIMD-group intrinsics (`__shfl*`, `__ballot`, with no mask: a
    wavefront's lanes run together), the integer types as the compiler names them, and every unmarked function a
    device's, as NVRTC's `-default-device` makes it.
*/

#pragma once
#include "ukl_auto_macros.h"
#include "ukl_macros.h"

#if defined(UKL_HIP)
#  define UKL_SIMD_WIDTH __AMDGCN_WAVEFRONT_SIZE
#  pragma clang force_cuda_host_device begin
#  ifndef __align__
#    define __align__(n) __attribute__((aligned(n)))
#  endif
#  ifndef __forceinline__
#    define __forceinline__ inline __attribute__((always_inline))
#  endif
#  ifndef __noinline__
#    define __noinline__ __attribute__((noinline))
#  endif
// A wavefront's lanes run together; the barrier orders their memory (CUDA's `__syncwarp`).
#  define __UKL_SYNCWARP() (__builtin_amdgcn_fence(__ATOMIC_RELEASE, "wavefront"), __builtin_amdgcn_wave_barrier(), \
                            __builtin_amdgcn_fence(__ATOMIC_ACQUIRE, "wavefront"))
#else
#  define UKL_SIMD_WIDTH 32
#  define __UKL_SYNCWARP() __syncwarp()
#endif


// The thread's lane in its warp: its linear index in the block, modulo the warp.
#define __UKL_CUDA_LANE ((threadIdx.x + blockDim.x * (threadIdx.y + blockDim.y * threadIdx.z)) & (UKL_SIMD_WIDTH - 1u))

// Address spaces. CUDA has one generic address space for pointers; `__shared__` and `__constant__` qualify
// variables, never pointers, so only the variable form of `__constant` keeps its qualifier.
#define __constant __constant__
#define __kernel
#define __global
#define __local

#define ukl_assert(x)
#define ukl_assert_equal(x, y)
#define ukl_assert_not_equal(x, y)
#define ukl_assert_less(x, y)
#define ukl_assert_less_equal(x, y)
#define ukl_assert_greater(x, y)
#define ukl_assert_greater_equal(x, y)

#define ROBUFFER(Type) const Type *
#define RWBUFFER(Type) Type *
#define WOBUFFER(Type) Type *
#define RWLOCAL(Type) Type *
#define CONSTBUFFER(Type) const Type *

#define CAST_RWBUFFER(Buf, Type) reinterpret_cast<Type *>(Buf)
#define CAST_ROBUFFER(Buf, Type) reinterpret_cast<const Type *>(Buf)
#define CAST_RWLOCAL(Buf, Type) reinterpret_cast<Type *>(Buf)
#define CAST_ROLOCAL(Buf, Type) reinterpret_cast<const Type *>(Buf)

#define UKL_LOCAL_PTR(Type) Type *
#define UKL_LOCAL_PTR_CAST(Type) (Type *)
#define UKL_GLOBAL_PTR(Type) Type *
#define UKL_GLOBAL_PTR_CAST(Type) (Type *)

#define ukl_simdgroup_barrier() __UKL_SYNCWARP()
#define ukl_threadgroup_barrier() __syncthreads()
#define printf(...)

// Functions: every one is a device function. One with a barrier inside (SYNC_*) is an ordinary call here; the
// CPU shim runs it as a coroutine.
#define UKL_FUNCTION(Version, Return, Name) __device__ Return Name
#define SYNC_FUNCTION(Version, Return, Name) __device__ Return Name
#define SYNC_RETURN(...) return __VA_ARGS__
#define SYNC_CALL(Fn, ...) Fn(__VA_ARGS__)
#define SYNC_CALL_0(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_1(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_2(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_3(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_4(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_5(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_6(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_7(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_8(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_9(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_10(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_11(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_12(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_13(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_14(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_15(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_16(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_17(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_18(...) SYNC_CALL(__VA_ARGS__)
#define SYNC_CALL_19(...) SYNC_CALL(__VA_ARGS__)

#if defined(UKL_HIP)
// As hiprtc's own headers name them (a 64-bit integer is `long` on Linux, `long long` on Windows).
typedef __UINT32_TYPE__ uint32_t;
typedef __INT32_TYPE__ int32_t;
typedef __UINT16_TYPE__ uint16_t;
typedef __INT16_TYPE__ int16_t;
typedef __UINT8_TYPE__ uint8_t;
typedef __INT8_TYPE__ int8_t;
typedef __UINT64_TYPE__ uint64_t;
typedef __INT64_TYPE__ int64_t;
#else
typedef unsigned int uint32_t;
typedef int int32_t;
typedef unsigned short uint16_t;
typedef short int16_t;
typedef unsigned char uint8_t;
typedef signed char int8_t;
typedef unsigned long long uint64_t;
typedef long long int64_t;
#endif
typedef unsigned int atomic_uint;
typedef int atomic_int;

#ifndef INFINITY
#  define INFINITY __int_as_float(0x7f800000)
#endif
#ifndef NAN
#  define NAN __int_as_float(0x7fffffff)
#endif

// Atomics, relaxed, as Metal's: a plain load or store through `volatile`, and the read-modify-writes.
template<typename T> static __device__ __forceinline__ T ukl_atom_load(T * p) { return *(volatile T *)p; }
template<typename T, typename V> static __device__ __forceinline__ void ukl_atom_store(T * p, V v) { *(volatile T *)p = (T)v; }
#define atom_load(x) ukl_atom_load(x)
#define atom_store(x, y) ukl_atom_store(x, y)
#define atom_add(x, y) atomicAdd(x, y)
#define atom_sub(x, y) atomicSub(x, y)
#define atom_or(x, y) atomicOr(x, y)
#define atom_inc(x) atomicAdd(x, 1)
#define atom_dec(x) atomicSub(x, 1)
#define atom_load_local atom_load
#define atom_store_local atom_store
#define atom_add_local atom_add
#define atom_sub_local atom_sub
#define atom_or_local atom_or
#define atom_inc_local atom_inc
#define atom_dec_local atom_dec

#define get_global_id(n) ((n) == 0 ? blockIdx.x * blockDim.x + threadIdx.x : (n) == 1 ? blockIdx.y * blockDim.y + threadIdx.y : blockIdx.z * blockDim.z + threadIdx.z)
#define get_global_size(n) ((n) == 0 ? gridDim.x * blockDim.x : (n) == 1 ? gridDim.y * blockDim.y : gridDim.z * blockDim.z)
#define get_local_id(n) ((n) == 0 ? threadIdx.x : (n) == 1 ? threadIdx.y : threadIdx.z)
#define get_local_size(n) ((n) == 0 ? blockDim.x : (n) == 1 ? blockDim.y : blockDim.z)

#define KERNEL_RETURN() return

#define ukl_vec_el(expr, el) (expr).el

#define ukl_popcount __popc
#define ukl_clz __clz

// Metal's `extract_bits`: `bits` bits of `val` from `offset` up.
static __device__ __forceinline__ uint32_t extract_bits(uint32_t val, uint16_t offset, uint32_t bits)
{
    return (val >> offset) & (bits >= 32 ? 0xffffffffu : ((1u << bits) - 1u));
}

static __device__ __forceinline__ int32_t reinterpretFloatAsInt(float val)
{
    return __float_as_int(val);
}

static __device__ __forceinline__ float reinterpretIntAsFloat(int32_t val)
{
    return __int_as_float(val);
}

// SIMD-group operations. `simd_lane` and `tmp` are the signature Metal's and the CPU's share; CUDA needs neither.
// HIP's: a 32-lane wavefront's (these return 32 lanes' bits; ukl/backend.h's are every width's).
#if defined(UKL_HIP)
static __device__ __forceinline__ uint32_t ukl_simdgroup_ballot(bool val, uint16_t simd_lane, atomic_uint * tmp)
{
    return (uint32_t)__ballot(val);
}

static __device__ __forceinline__ uint32_t ukl_simdgroup_sum(uint32_t val, uint16_t simd_lane, atomic_uint * tmp)
{
    for (int d = UKL_SIMD_WIDTH / 2; d > 0; d >>= 1)
        val += __shfl_xor(val, d, UKL_SIMD_WIDTH);
    return val;
}

static __device__ __forceinline__ uint32_t ukl_prefix_exclusive_sum_bitmask(uint32_t bits, uint16_t n)
{
    return __popc(bits & ((1u << n) - 1u));
}

static __device__ __forceinline__ uint32_t ukl_simdgroup_prefix_exclusive_sum_bools(bool val, uint16_t simd_lane, atomic_uint * tmp)
{
    return ukl_prefix_exclusive_sum_bitmask((uint32_t)__ballot(val), simd_lane);
}

static __device__ __forceinline__ uint32_t ukl_simdgroup_broadcast_first(uint32_t val, uint16_t simd_lane, atomic_uint * tmp)
{
    return __shfl(val, __ffsll((unsigned long long)__ballot(1)) - 1, UKL_SIMD_WIDTH);
}
#else
static __device__ __forceinline__ uint32_t ukl_simdgroup_ballot(bool val, uint16_t simd_lane, atomic_uint * tmp)
{
    return __ballot_sync(0xffffffffu, val);
}

static __device__ __forceinline__ uint32_t ukl_simdgroup_sum(uint32_t val, uint16_t simd_lane, atomic_uint * tmp)
{
#if __CUDA_ARCH__ >= 800
    return __reduce_add_sync(0xffffffffu, val);
#else
    for (int d = 16; d > 0; d >>= 1)
        val += __shfl_xor_sync(0xffffffffu, val, d);
    return val;
#endif
}

static __device__ __forceinline__ uint32_t ukl_prefix_exclusive_sum_bitmask(uint32_t bits, uint16_t n)
{
    return __popc(bits & ((1u << n) - 1u));
}

static __device__ __forceinline__ uint32_t ukl_simdgroup_prefix_exclusive_sum_bools(bool val, uint16_t simd_lane, atomic_uint * tmp)
{
    return ukl_prefix_exclusive_sum_bitmask(__ballot_sync(0xffffffffu, val), simd_lane);
}

static __device__ __forceinline__ uint32_t ukl_simdgroup_broadcast_first(uint32_t val, uint16_t simd_lane, atomic_uint * tmp)
{
    return __shfl_sync(0xffffffffu, val, __ffs(__activemask()) - 1);
}
#endif

// A kernel's parameters: what its body sees (inner), what the launch passes (outer), and how the one becomes the
// other. Positions and sizes are no parameters of the launch; they come from CUDA's built-in variables.
#define GEN_INNER_PARAMETER_RWBUFFER(Type) Type *
#define GEN_INNER_PARAMETER_ROBUFFER(Type) const Type *
#define GEN_INNER_PARAMETER_LITERAL(Type) Type
#define GEN_INNER_PARAMETER_RWLOCAL(Type) Type *
#define GEN_INNER_PARAMETER_TUNEABLE(Type) Type
#define GEN_INNER_PARAMETER_GID0(Type) const Type
#define GEN_INNER_PARAMETER_GID1(Type) const Type
#define GEN_INNER_PARAMETER_GID2(Type) const Type
#define GEN_INNER_PARAMETER_GSZ0(Type) const Type
#define GEN_INNER_PARAMETER_GSZ1(Type) const Type
#define GEN_INNER_PARAMETER_GSZ2(Type) const Type
#define GEN_INNER_PARAMETER_LID0(Type) const Type
#define GEN_INNER_PARAMETER_LID1(Type) const Type
#define GEN_INNER_PARAMETER_LID2(Type) const Type
#define GEN_INNER_PARAMETER_LSZ0(Type) const Type
#define GEN_INNER_PARAMETER_LSZ1(Type) const Type
#define GEN_INNER_PARAMETER_LSZ2(Type) const Type

#define GEN_INNER_PARAMETER_ARGS(Type) const Type &
#define GEN_INNER_PARAMETER_CONSTBUFFER(Type) const Type *
#define GEN_INNER_PARAMETER_RTACCEL(Type) Type
#define GEN_INNER_PARAMETER_TGID0(Type) const Type
#define GEN_INNER_PARAMETER_TGID1(Type) const Type
#define GEN_INNER_PARAMETER_TGID2(Type) const Type
#define GEN_INNER_PARAMETER_LANE(Type) const Type
#define GEN_INNER_PARAMETER_NLANES(Type) const Type

#define GEN_INNER_PARAMETER_SHARED(Type) Type *

#define GEN_INNER_PARAMETER2(Access, Type, Name, Bounds) __UKL_UNLESS_FACT(Access)(CALL2_A(GEN_INNER_PARAMETER_, Access, Type) Name)

#define PASS_INNER_ARG_RWBUFFER(Type, Name) Name
#define PASS_INNER_ARG_ROBUFFER(Type, Name) Name
#define PASS_INNER_ARG_LITERAL(Type, Name) Name
#define PASS_INNER_ARG_RWLOCAL(Type, Name) reinterpret_cast<Type *>(__ukl_shared + Name)
#define PASS_INNER_ARG_TUNEABLE(Type, Name) Name
// A group's place along x is its virtual group's (`__ukl_bx`, the re-dispatcher's below: decision 0674).
#define PASS_INNER_ARG_GID0(Type, Name) (__ukl_bx * blockDim.x + threadIdx.x)
#define PASS_INNER_ARG_GID1(Type, Name) (blockIdx.y * blockDim.y + threadIdx.y)
#define PASS_INNER_ARG_GID2(Type, Name) (blockIdx.z * blockDim.z + threadIdx.z)
// The grid's size: the launch's, or under an indirect launch the groups its counts give (`__ukl_groups`).
#define PASS_INNER_ARG_GSZ0(Type, Name) (blockDim.x * (__ukl_groups ? __ukl_groups[0] : gridDim.x))
#define PASS_INNER_ARG_GSZ1(Type, Name) (blockDim.y * (__ukl_groups ? __ukl_groups[1] : gridDim.y))
#define PASS_INNER_ARG_GSZ2(Type, Name) (blockDim.z * (__ukl_groups ? __ukl_groups[2] : gridDim.z))
#define PASS_INNER_ARG_LID0(Type, Name) (threadIdx.x)
#define PASS_INNER_ARG_LID1(Type, Name) (threadIdx.y)
#define PASS_INNER_ARG_LID2(Type, Name) (threadIdx.z)
#define PASS_INNER_ARG_LSZ0(Type, Name) (blockDim.x)
#define PASS_INNER_ARG_LSZ1(Type, Name) (blockDim.y)
#define PASS_INNER_ARG_LSZ2(Type, Name) (blockDim.z)

#define PASS_INNER_ARG_ARGS(Type, Name) Name
#define PASS_INNER_ARG_CONSTBUFFER(Type, Name) Name
#define PASS_INNER_ARG_RTACCEL(Type, Name) Name
#define PASS_INNER_ARG_TGID0(Type, Name) (__ukl_bx)
#define PASS_INNER_ARG_TGID1(Type, Name) (blockIdx.y)
#define PASS_INNER_ARG_TGID2(Type, Name) (blockIdx.z)
#define PASS_INNER_ARG_LANE(Type, Name) __UKL_CUDA_LANE
#define PASS_INNER_ARG_NLANES(Type, Name) ((uint32_t)UKL_SIMD_WIDTH)

#define PASS_INNER_ARG_SHARED(Type, Name) Name

#define PASS_INNER_ARG2(Access, Type, Name, Bounds) CALL2_A(PASS_INNER_ARG_, Access, Type, Name)

#define GEN_OUTER_PARAMETER_RWBUFFER(Type, Name) Type * Name
#define GEN_OUTER_PARAMETER_ROBUFFER(Type, Name) const Type * Name
#define GEN_OUTER_PARAMETER_LITERAL(Type, Name) Type Name
#define GEN_OUTER_PARAMETER_RWLOCAL(Type, Name) uint32_t Name
#define GEN_OUTER_PARAMETER_TUNEABLE(Type, Name) Type Name
#define GEN_OUTER_PARAMETER_GID0(Type, Name)
#define GEN_OUTER_PARAMETER_GID1(Type, Name)
#define GEN_OUTER_PARAMETER_GID2(Type, Name)
#define GEN_OUTER_PARAMETER_GSZ0(Type, Name)
#define GEN_OUTER_PARAMETER_GSZ1(Type, Name)
#define GEN_OUTER_PARAMETER_GSZ2(Type, Name)
#define GEN_OUTER_PARAMETER_LID0(Type, Name)
#define GEN_OUTER_PARAMETER_LID1(Type, Name)
#define GEN_OUTER_PARAMETER_LID2(Type, Name)
#define GEN_OUTER_PARAMETER_LSZ0(Type, Name)
#define GEN_OUTER_PARAMETER_LSZ1(Type, Name)
#define GEN_OUTER_PARAMETER_LSZ2(Type, Name)

// A structure of arguments goes by value, in the launch's parameter space (CUDA's limit: 4 KB; 32 KB from 12.1).
#define GEN_OUTER_PARAMETER_ARGS(Type, Name) const Type Name
#define GEN_OUTER_PARAMETER_CONSTBUFFER(Type, Name) const Type * __restrict__ Name
#define GEN_OUTER_PARAMETER_RTACCEL(Type, Name) Type Name
#define GEN_OUTER_PARAMETER_TGID0(Type, Name)
#define GEN_OUTER_PARAMETER_TGID1(Type, Name)
#define GEN_OUTER_PARAMETER_TGID2(Type, Name)
#define GEN_OUTER_PARAMETER_LANE(Type, Name)
#define GEN_OUTER_PARAMETER_NLANES(Type, Name)

#define GEN_OUTER_PARAMETER_SHARED(Type, Name)
#define GEN_SHARED_DECL_SHARED(Type, Name, Bounds) __shared__ Type Name[Bounds];
// An indirect launch's group counts (0 for a direct launch), a parameter after the rows' that no row names
// (decision 0440 step B). CUDA has no indirect launch: a device-side enqueue where the device runs one
// (`__UKL_ENQUEUE`), else the re-dispatcher (decision 0674). The host launches the groups the device holds at once,
// and each runs the virtual groups `blockIdx.x`, `blockIdx.x + gridDim.x`, … below the counts'
// (none for a count of 0, all of a count past the groups launched), its barrier between two, so a kernel sees the
// grid Metal's indirect dispatch gives.
#define GEN_OUTER_PARAMETER_GROUPS(Type, Name) const Type * __restrict__ Name

#define GEN_OUTER_PARAMETER2(Access, Type, Name, Bounds) CALL2_A(GEN_OUTER_PARAMETER_, Access, Type, Name)

// What the host binds a kernel by (NVRTC has no reflection): beside each kernel, its rows as written
// (`Name__ukl_params`, the text of UKL_DEFINE_KERNEL's rows), and each row's type's size, alignment and kind
// (`Name__ukl_rows`, three numbers a row; the kind is ukl_type_code's). The host reads them from the module.
template<typename T> struct ukl_type_code { static constexpr unsigned long long value = __is_class(T) ? 's' : 'u'; };
template<> struct ukl_type_code<float> { static constexpr unsigned long long value = 'f'; };
template<> struct ukl_type_code<double> { static constexpr unsigned long long value = 'd'; };
template<> struct ukl_type_code<bool> { static constexpr unsigned long long value = 'b'; };
template<> struct ukl_type_code<char> { static constexpr unsigned long long value = 'i'; };
template<> struct ukl_type_code<signed char> { static constexpr unsigned long long value = 'i'; };
template<> struct ukl_type_code<short> { static constexpr unsigned long long value = 'i'; };
template<> struct ukl_type_code<int> { static constexpr unsigned long long value = 'i'; };
template<> struct ukl_type_code<long> { static constexpr unsigned long long value = 'i'; };
template<> struct ukl_type_code<long long> { static constexpr unsigned long long value = 'i'; };

#define GEN_ROW_LAYOUT2(Access, Type, Name, Bounds) sizeof(Type), alignof(Type), ukl_type_code<Type>::value

// A structure passed by value (an `ARGS` row), reflected for the host, which fills it field by field: the fields'
// names (`Type__ukl_fields`), and a one-thread kernel (`Type__ukl_layout`) that writes the structure's size and
// alignment, then each field's offset, size and kind, measured on an instance (NVRTC has no constant `offsetof`).
// Every field must be named: the host refuses a structure its fields do not cover.
#define __UKL_FIELD_LAYOUT(Type, Field) \
    (unsigned long long)((const char *)&__ukl_v.Field - (const char *)&__ukl_v), sizeof(__ukl_v.Field), \
    ukl_type_code<decltype(__ukl_v.Field)>::value
#define UKL_REFLECT_STRUCT(Type, ...) \
    extern "C" __device__ const char Type ## __ukl_fields[] = #__VA_ARGS__; \
    extern "C" __global__ void Type ## __ukl_layout(unsigned long long * __ukl_out) \
    { \
        Type __ukl_v; \
        const unsigned long long __ukl_l[] = \
            { sizeof(Type), alignof(Type), __UKL_FOREACH_CTX(__UKL_FIELD_LAYOUT, Type, __VA_ARGS__) }; \
        for (unsigned __ukl_i = 0; __ukl_i < sizeof(__ukl_l) / sizeof(__ukl_l[0]); ++__ukl_i) \
            __ukl_out[__ukl_i] = __ukl_l[__ukl_i]; \
    }

// Device-side enqueue of an indirect launch (decision 0731; `UKL_HAS_DEVICE_ENQUEUE`, a feature of the SASS targets,
// `sm_<N>`, whose relocatable code is linked as it loads). A launch's description (`__UklEnqueue`): the kernel's
// address, where its counts lie, its block and shared memory, and its parameters as they lie in its parameter buffer
// (`cuFuncGetParamInfo`), its own counts and tail parameters none. Its two calls are the device runtime's where the
// host links it, else a stub's whose module never makes them (`NO_DEVRT`).
//
// Beside each kernel:
// - `Name__ukl_enqueue`, one thread: the host's indirect launch, given the description by value; it reads the counts
//   where the device wrote them and launches the kernel at exactly that grid as a tail launch
//   (`cudaStreamTailLaunch`: it runs once its launcher has ended, and the stream's next work waits for it).
// - `Name__ukl_fn`, one thread: writes the kernel's address, which a description names (`ukl_tail_launch`).
// - a last parameter, `__ukl_tail`, after the counts: the description of the launch the host bound as this one's
//   tail (`launch_tailed`), or none. The body reaches it by `ukl_tail_launch(counts)`: the special case of a kernel
//   that writes the next launch's counts and launches it itself, at them, as its tail (decision 0674's finisher),
//   with no trampoline between.
#if defined(UKL_HAS_DEVICE_ENQUEUE) && !defined(UKL_OPTIX)
#define UKL_ENQUEUE_BYTES 3968u
typedef struct __UklEnqueue {
    unsigned long long fn;
    unsigned long long counts;
    unsigned block[3];
    unsigned shared;
    unsigned size;
    unsigned pad;
    unsigned char params[UKL_ENQUEUE_BYTES];
} __UklEnqueue;
__device__ __forceinline__ bool __ukl_enqueue_launch(void* f, const __UklEnqueue& e, const uint32_t* c)
{
    if (c[0] == 0u || c[1] == 0u || c[2] == 0u)
        return true;
    // CDP2's launch by a buffer that names the kernel and its grid (the `V2` pair: on a GB10 with CUDA 13.0,
    // `cudaLaunchDevice` refuses every launch, `cudaErrorInvalidValue`).
    void* p = cudaGetParameterBufferV2(f, dim3(c[0], c[1], c[2]), dim3(e.block[0], e.block[1], e.block[2]), e.shared);
    if (p == nullptr)
        __trap();
    memcpy(p, e.params, e.size);
    if (cudaLaunchDeviceV2(p, cudaStreamTailLaunch) != cudaSuccess)
        __trap();
    return true;
}
// The launch the host bound as this one's tail, at the counts `c` (three words): true where it was launched (or
// its counts were none); false where the host bound none, and launches it itself after this one.
__device__ __forceinline__ bool __ukl_tail_launch(const __UklEnqueue* __restrict__ t, const uint32_t* c)
{
    return t != nullptr && __ukl_enqueue_launch((void*)t->fn, *t, c);
}
#define ukl_tail_launch(Counts) __ukl_tail_launch(__ukl_tail, (const uint32_t*)(Counts))
#define GEN_OUTER_PARAMETER_TAIL(Type, Name) const Type * __restrict__ Name
#define GEN_INNER_PARAMETER_TAIL(Type) const Type * __restrict__
#define PASS_INNER_ARG_TAIL(Type, Name) Name
#define __UKL_TAIL_ROW , TAIL, __UklEnqueue, __ukl_tail,
#define __UKL_ENQUEUE(Name, ...) \
    extern "C" __global__ void UKL_KERNEL_ATTR Name ( __UKL_FOREACH_QUAD(GEN_OUTER_PARAMETER2, __VA_ARGS__, GROUPS, uint32_t, __ukl_groups, __UKL_TAIL_ROW) ); \
    extern "C" __global__ void Name ## __ukl_enqueue(const __UklEnqueue __ukl_e) { __ukl_enqueue_launch((void*)&Name, __ukl_e, (const uint32_t*)__ukl_e.counts); } \
    extern "C" __global__ void Name ## __ukl_fn(unsigned long long* __ukl_out) { *__ukl_out = (unsigned long long)(void*)&Name; }
#else
#define __UKL_TAIL_ROW
#define __UKL_ENQUEUE(Name, ...)
#endif

// The rows expanded first: a kernel may give them as a macro (a grid's shared rows), which the body stringizes and
// counts.
// A kernel's occupancy hint (`UKL_BOUNDS(group, resident)`: its groups' threads, and the threads that should be
// resident on an SM, so its registers fit them): what a source sets `UKL_KERNEL_ATTR` to before its kernels.
#undef UKL_BOUNDS
#undef UKL_KERNEL_ATTR
#define UKL_BOUNDS(group, resident) __launch_bounds__((group), (resident) / (group))
#define UKL_KERNEL_ATTR
// A kernel's spills into shared memory, where `UKL_KERNEL_PROLOGUE` is `UKL_SMEM_SPILL` (ptxas's, with the bounds).
#undef UKL_SMEM_SPILL
#undef UKL_KERNEL_PROLOGUE
#define UKL_SMEM_SPILL asm volatile(".pragma \"enable_smem_spilling\";");
#define UKL_KERNEL_PROLOGUE
#define UKL_DEFINE_KERNEL(Library, Name, ...) __UKL_DEFINE_KERNEL(Library, Name, __VA_ARGS__)
#define __UKL_DEFINE_KERNEL(Library, Name, ...) \
    extern "C" __device__ const char Name ## __ukl_params[] = #__VA_ARGS__; \
    extern "C" __device__ const unsigned long long Name ## __ukl_rows[] = \
        { __UKL_FOREACH_QUAD(GEN_ROW_LAYOUT2, __VA_ARGS__) }; \
    __device__ __forceinline__ void Name ## _inner( __UKL_FOREACH_QUAD(GEN_INNER_PARAMETER2, __VA_ARGS__ __UKL_TAIL_ROW) ); \
    __UKL_ENQUEUE(Name, __VA_ARGS__) \
    extern "C" __global__ void UKL_KERNEL_ATTR Name ( __UKL_FOREACH_QUAD(GEN_OUTER_PARAMETER2, __VA_ARGS__, GROUPS, uint32_t, __ukl_groups, __UKL_TAIL_ROW) ) \
    { \
        UKL_KERNEL_PROLOGUE \
        if (__ukl_groups && (blockIdx.y >= __ukl_groups[1] || blockIdx.z >= __ukl_groups[2])) \
            return; \
        extern __shared__ __align__(16) unsigned char __ukl_shared[]; \
        __UKL_FOREACH_QUAD_NOSEP(GEN_SHARED_DECL2, __VA_ARGS__) \
        const unsigned __ukl_nx = __ukl_groups ? __ukl_groups[0] : gridDim.x; \
        for (unsigned __ukl_bx = blockIdx.x; __ukl_bx < __ukl_nx; __ukl_bx += gridDim.x) { \
            if (__ukl_bx != blockIdx.x) __syncthreads(); \
            Name ## _inner ( __UKL_FOREACH_QUAD(PASS_INNER_ARG2, __VA_ARGS__ __UKL_TAIL_ROW)); \
        } \
    } \
    __device__ __forceinline__ void Name ## _inner( __UKL_FOREACH_QUAD(GEN_INNER_PARAMETER2, __VA_ARGS__ __UKL_TAIL_ROW) )
