/** ukl_shim.h                                     -*- C++ -*-
    Jeremy Barnes, 31 January 2022
    Copyright (c) Jeremy Barnes.  All rights reserved.
    Used here under the Apache License, Version 2.0: MLDB's license is https://github.com/mldbai/mldb/blob/e3caed6fa44782d08eb640702fd60e9a2576d939/LICENSE
    This file is part of MLDB.

    Shims for the ugly kernel language.
*/

#define UKL_STRINGIFY(x) x
#define UKL_CONCAT_3(w, x, y) w ## x ## y
#define UKL_CONCAT_STRINGS_3(w, x, y) UKL_CONCAT_3(w, x, y)
#define UKL_CONCAT_4(w, x, y, z) w ## x ## y ## z
#define UKL_CONCAT_STRINGS_4(w, x, y, z) UKL_CONCAT_4(w, x, y, z)

#define UKL_TOKEN(x) x
#define UKL_PASTE_6(w,x,y,z,a,b) UKL_TOKEN(w)UKL_TOKEN(x)UKL_TOKEN(y)UKL_TOKEN(z)UKL_TOKEN(a)UKL_TOKEN(b)

#if defined(UKL_IMPL)
#elif defined(__METAL_VERSION__)
#  define UKL_METAL 1
#  define UKL_IMPL metal
#  define UKL_PLATFORM_INCLUDE(x) UKL_PASTE_6(<,ukl_metal_,x,.,h,>)
#elif defined(__UKL_WEBGPU_PREPROCESSING)
#  define UKL_WEBGPU 1
#  define UKL_IMPL webgpu
#  define UKL_PLATFORM_INCLUDE(x) UKL_PASTE_6(<,ukl_webgpu_,x,.,h,>)
#elif defined(__UKL_VEC_PREPROCESSING)
#  define UKL_VEC 1
#  define UKL_IMPL vec
#  define UKL_PLATFORM_INCLUDE(x) UKL_PASTE_6(<,ukl_vec_,x,.,h,>)
#elif defined(__OPENCL_VERSION__)
#  define UKL_OPENCL 1
#  define UKL_IMPL opencl
#  define UKL_PLATFORM_INCLUDE(x) UKL_PASTE_6(<,ukl_opencl_,x,.,h,>)
#elif defined(__HIP_DEVICE_COMPILE__)
/* HIP: CUDA's language (UKL_CUDA, the CUDA shim) with AMD's SIMD-group operations (UKL_HIP). */
#  define UKL_CUDA 1
#  define UKL_HIP 1
#  define UKL_IMPL cuda
#  define UKL_PLATFORM_INCLUDE(x) UKL_PASTE_6(<,ukl_cuda_,x,.,h,>)
#elif defined(__CUDA_ARCH__)
#  define UKL_CUDA 1
#  define UKL_IMPL cuda
#  define UKL_PLATFORM_INCLUDE(x) UKL_PASTE_6(<,ukl_cuda_,x,.,h,>)
#else
#  if ! defined(UKL_CPU_BACKEND)
#    warning No UKL backend defined; assuming UKL_CPU_BACKEND
#  endif
#  define UKL_CPU 1
#  define UKL_IMPL cpu
#  define UKL_PLATFORM_INCLUDE(x) UKL_PASTE_6(<,ukl_cpu_,x,.,h,>)
#endif /* detect ukl kernel type */

#define UKL_GET_INCLUDE(x) UKL_CONCAT_STRINGS_3(x, _, UKL_IMPL)

#define UKL_ADD_H(x) #x

#include UKL_PLATFORM_INCLUDE(shim)

// A build of the source (decision 0731's declarations, rerail): `UKL_BUILD(name, "DEFINE=1 ...")` names the source
// compiled with those defines, which a kernel under them needs. Nothing in a kernel; with `UKL_DECLARATIONS` the CPU
// shim writes it as a marker (`rerail_ukl::declared`), and the loader takes a build's defines from it.
#ifndef UKL_BUILD
#define UKL_BUILD(Name, Defines)
#endif

//#include UKL_ADD_H(UKL_GET_INCLUDE(ukl_shim))
