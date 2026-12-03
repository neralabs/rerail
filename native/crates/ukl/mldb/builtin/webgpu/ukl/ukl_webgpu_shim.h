/** ukl_webgpu_shim.h                                  -*- C -*-
    Copyright (c) Jeremy Barnes.  All rights reserved.
    Used here under the Apache License, Version 2.0: MLDB's license is https://github.com/mldbai/mldb/blob/e3caed6fa44782d08eb640702fd60e9a2576d939/LICENSE
    This file is part of MLDB.

    UKL's shim for WebGPU: a kernel as C that `rerail-ukl-vec`'s WGSL printer (`wgsl.rs`) writes as WGSL, construct by
    construct. Written in Rerail, for the printer alone: no other compiler reads it.
    - The names of the machine's operations are WGSL's own (`ukl/backend.h`'s `UKL_WEBGPU` section: `workgroupBarrier`,
      `atomicAdd`, `countOneBits`), so the printer writes a call as it is.
    - A kernel is one function, `ukl_kernel`, whose parameters are its rows, each marked with its kind
      (`ukl_row_ro`, `ukl_row_rw`, `ukl_row_args`, `ukl_row_shared`, `ukl_row_gid0`, ...): the printer makes a binding
      of a buffer or an argument, a workgroup variable of a threadgroup array, and a `let` of a position. A launch
      fact's row is no parameter.
    - Pointers have no address space: a pointer's place is the printer's.
*/

#pragma once
#include "ukl_auto_macros.h"
#include "ukl_macros.h"

#ifndef UKL_SIMD_WIDTH
#error "UKL_SIMD_WIDTH is the device's subgroup size, given by the preprocessing (rerail_ukl::Preprocess::webgpu)"
#endif

typedef uint32_t atomic_uint;
typedef int32_t atomic_int;

#define __UKL_PARAMS
#define __UKL_ARGS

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
#define UKL_LOCAL_PTR(Type) Type *
#define UKL_GLOBAL_PTR(Type) Type *

#define KERNEL_RETURN() return

// Reflection is the printer's: it has every layout from the program's own types.
#define UKL_REFLECT_STRUCT(Type, ...)

// A kernel's rows as its parameters, each marked with its kind.
#define __UKL_ROW(kind) __attribute__((ukl_row_##kind))
#define GEN_WGPU_ROW_ROBUFFER(Type, Name, Bounds) __UKL_ROW(ro) const Type * Name
#define GEN_WGPU_ROW_CONSTBUFFER(Type, Name, Bounds) __UKL_ROW(ro) const Type * Name
#define GEN_WGPU_ROW_RWBUFFER(Type, Name, Bounds) __UKL_ROW(rw) Type * Name
#define GEN_WGPU_ROW_WOBUFFER(Type, Name, Bounds) __UKL_ROW(rw) Type * Name
#define GEN_WGPU_ROW_OUTBUF(...) GEN_WGPU_ROW_RWBUFFER(__VA_ARGS__)
#define GEN_WGPU_ROW_ROOM(...) GEN_WGPU_ROW_RWBUFFER(__VA_ARGS__)
#define GEN_WGPU_ROW_WORD(...) GEN_WGPU_ROW_RWBUFFER(__VA_ARGS__)
#define GEN_WGPU_ROW_SCRATCH(...) GEN_WGPU_ROW_RWBUFFER(__VA_ARGS__)
#define GEN_WGPU_ROW_ARGS(Type, Name, Bounds) __UKL_ROW(args) Type Name
#define GEN_WGPU_ROW_LITERAL(Type, Name, Bounds) __UKL_ROW(args) Type Name
#define GEN_WGPU_ROW_TUNEABLE(Type, Name, Bounds) __UKL_ROW(args) Type Name
#define GEN_WGPU_ROW_SHARED(Type, Name, Bounds) __UKL_ROW(shared) Type Name[Bounds]
#define GEN_WGPU_ROW_RWLOCAL(Type, Name, Bounds) __UKL_ROW(local) Type * Name
#define GEN_WGPU_ROW_LOCAL(...) GEN_WGPU_ROW_RWLOCAL(__VA_ARGS__)
#define GEN_WGPU_ROW_GID0(Type, Name, Bounds) __UKL_ROW(gid0) Type Name
#define GEN_WGPU_ROW_GID1(Type, Name, Bounds) __UKL_ROW(gid1) Type Name
#define GEN_WGPU_ROW_GID2(Type, Name, Bounds) __UKL_ROW(gid2) Type Name
#define GEN_WGPU_ROW_GSZ0(Type, Name, Bounds) __UKL_ROW(gsz0) Type Name
#define GEN_WGPU_ROW_GSZ1(Type, Name, Bounds) __UKL_ROW(gsz1) Type Name
#define GEN_WGPU_ROW_GSZ2(Type, Name, Bounds) __UKL_ROW(gsz2) Type Name
#define GEN_WGPU_ROW_LID0(Type, Name, Bounds) __UKL_ROW(lid0) Type Name
#define GEN_WGPU_ROW_LID1(Type, Name, Bounds) __UKL_ROW(lid1) Type Name
#define GEN_WGPU_ROW_LID2(Type, Name, Bounds) __UKL_ROW(lid2) Type Name
#define GEN_WGPU_ROW_LSZ0(Type, Name, Bounds) __UKL_ROW(lsz0) Type Name
#define GEN_WGPU_ROW_LSZ1(Type, Name, Bounds) __UKL_ROW(lsz1) Type Name
#define GEN_WGPU_ROW_LSZ2(Type, Name, Bounds) __UKL_ROW(lsz2) Type Name
#define GEN_WGPU_ROW_TGID0(Type, Name, Bounds) __UKL_ROW(tgid0) Type Name
#define GEN_WGPU_ROW_TGID1(Type, Name, Bounds) __UKL_ROW(tgid1) Type Name
#define GEN_WGPU_ROW_TGID2(Type, Name, Bounds) __UKL_ROW(tgid2) Type Name
#define GEN_WGPU_ROW_LANE(Type, Name, Bounds) __UKL_ROW(lane) Type Name
#define GEN_WGPU_ROW_NLANES(Type, Name, Bounds) __UKL_ROW(nlanes) Type Name
#define GEN_WGPU_ROW2(Access, Type, Name, Bounds) __UKL_UNLESS_FACT(Access)(CALL2_A(GEN_WGPU_ROW_, Access, Type, Name, Bounds))

// A kernel: one function of its rows, its body the kernel's.
#define UKL_DEFINE_KERNEL(Library, Name, ...) \
    __attribute__((ukl_kernel)) void Name( __UKL_FOREACH_QUAD(GEN_WGPU_ROW2, __VA_ARGS__) )
