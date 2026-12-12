// ukl/rt.h: portable hardware ray-tracing queries for UKL kernels (spike).
//
// A kernel takes a read-only triangle acceleration structure as an `RTACCEL` row:
//   RTACCEL, ukl_rt_accel_t, bvh, "[1]"
// and traces closest-hit or any-hit rays against opaque triangles with `ukl_rt_trace_closest` / `ukl_rt_trace_any`.
//
// Backends:
// - Metal (`UKL_METAL`): inline ray tracing via `metal::raytracing::intersector<triangle_data>` inside a normal
//   compute kernel (hardware-accelerated on Apple9/M3+ and Apple10/M5).
// - CUDA/OptiX (`UKL_CUDA` + `UKL_OPTIX`): OptiX 8/9 inline Hit-Object traversal (`_optix_hitobject_traverse` +
//   `_optix_hitobject_is_hit` + `_optix_hitobject_get_primitive_idx`), zero closest-hit shader callbacks and zero
//   OptiX SDK headers at compile time.
// - Other backends (plain CUDA without OptiX, CPU, OpenCL): stub returning a miss so sources compile everywhere.

#pragma once

#include <ukl/backend.h>

typedef struct ukl_rt_hit_t {
    uint32_t prim_id;
    float distance;
    uint32_t hit;
} ukl_rt_hit_t;

#if defined(UKL_METAL)

#include <metal_raytracing>

typedef metal::raytracing::primitive_acceleration_structure ukl_rt_accel_t;

UKL_INLINE ukl_rt_hit_t ukl_rt_trace_closest(
    ukl_rt_accel_t accel,
    float ox, float oy, float oz,
    float dx, float dy, float dz,
    float tmin, float tmax)
{
    metal::raytracing::intersector<metal::raytracing::triangle_data> inter;
    inter.assume_geometry_type(metal::raytracing::geometry_type::triangle);
    inter.force_opacity(metal::raytracing::forced_opacity::opaque);
    inter.accept_any_intersection(false);
    metal::raytracing::ray r;
    r.origin = float3(ox, oy, oz);
    r.direction = float3(dx, dy, dz);
    r.min_distance = tmin;
    r.max_distance = tmax;
    auto res = inter.intersect(r, accel);
    ukl_rt_hit_t out;
    out.hit = (res.type != metal::raytracing::intersection_type::none) ? 1u : 0u;
    out.prim_id = res.primitive_id;
    out.distance = res.distance;
    return out;
}

UKL_INLINE ukl_rt_hit_t ukl_rt_trace_any(
    ukl_rt_accel_t accel,
    float ox, float oy, float oz,
    float dx, float dy, float dz,
    float tmin, float tmax)
{
    metal::raytracing::intersector<metal::raytracing::triangle_data> inter;
    inter.assume_geometry_type(metal::raytracing::geometry_type::triangle);
    inter.force_opacity(metal::raytracing::forced_opacity::opaque);
    inter.accept_any_intersection(true);
    metal::raytracing::ray r;
    r.origin = float3(ox, oy, oz);
    r.direction = float3(dx, dy, dz);
    r.min_distance = tmin;
    r.max_distance = tmax;
    auto res = inter.intersect(r, accel);
    ukl_rt_hit_t out;
    out.hit = (res.type != metal::raytracing::intersection_type::none) ? 1u : 0u;
    out.prim_id = res.primitive_id;
    out.distance = res.distance;
    return out;
}

#elif defined(UKL_CUDA) && defined(UKL_OPTIX)

typedef unsigned long long ukl_rt_accel_t;

UKL_INLINE uint32_t ukl_optix_launch_index_x()
{
    unsigned int u0 = 0u;
    asm("call (%0), _optix_get_launch_index_x, ();" : "=r"(u0) :);
    return u0;
}

// OptiX 8/9 inline Hit-Object traversal (ABI 105): 100% hardware BVH + triangle intersection with zero
// closest-hit/miss shader invocations and zero payload registers.
UKL_INLINE ukl_rt_hit_t ukl_rt_trace_optix(
    ukl_rt_accel_t accel,
    float ox, float oy, float oz,
    float dx, float dy, float dz,
    float tmin, float tmax,
    unsigned int ray_flags)
{
    unsigned int p0 = 0u, p1 = 0u, p2 = 0u, p3 = 0u, p4 = 0u, p5 = 0u, p6 = 0u, p7 = 0u;
    unsigned int p8 = 0u, p9 = 0u, p10 = 0u, p11 = 0u, p12 = 0u, p13 = 0u, p14 = 0u, p15 = 0u;
    unsigned int p16 = 0u, p17 = 0u, p18 = 0u, p19 = 0u, p20 = 0u, p21 = 0u, p22 = 0u, p23 = 0u;
    unsigned int p24 = 0u, p25 = 0u, p26 = 0u, p27 = 0u, p28 = 0u, p29 = 0u, p30 = 0u, p31 = 0u;
    unsigned int payload_type = 0u;
    unsigned int mask = 0xffu;
    unsigned int sbt_off = 0u;
    unsigned int sbt_stride = 0u;
    unsigned int miss_idx = 0u;
    int payload_size = 0;
    float ray_time = 0.0f;
    asm volatile(
        "call"
        " (%0,%1,%2,%3,%4,%5,%6,%7,%8,%9,%10,%11,%12,%13,%14,%15,%16,%17,%18,%19,%20,%21,%22,%23,%24,%25,%26,%27,%28,%29,%30,%31),"
        " _optix_hitobject_traverse,"
        " (%32,%33,%34,%35,%36,%37,%38,%39,%40,%41,%42,%43,%44,%45,%46,%47,%48,%49,%50,%51,%52,%53,%54,%55,%56,%57,%58,%59,%60,%61,%62,%63,%64,%65,%66,%67,%68,%69,%70,%71,%72,%73,%74,%75,%76,%77,%78,%79,%80);"
        : "=r"(p0), "=r"(p1), "=r"(p2), "=r"(p3), "=r"(p4), "=r"(p5), "=r"(p6), "=r"(p7),
          "=r"(p8), "=r"(p9), "=r"(p10), "=r"(p11), "=r"(p12), "=r"(p13), "=r"(p14), "=r"(p15),
          "=r"(p16), "=r"(p17), "=r"(p18), "=r"(p19), "=r"(p20), "=r"(p21), "=r"(p22), "=r"(p23),
          "=r"(p24), "=r"(p25), "=r"(p26), "=r"(p27), "=r"(p28), "=r"(p29), "=r"(p30), "=r"(p31)
        : "r"(payload_type), "l"(accel),
          "f"(ox), "f"(oy), "f"(oz),
          "f"(dx), "f"(dy), "f"(dz),
          "f"(tmin), "f"(tmax), "f"(ray_time),
          "r"(mask), "r"(ray_flags),
          "r"(sbt_off), "r"(sbt_stride), "r"(miss_idx), "r"(payload_size),
          "r"(p0), "r"(p1), "r"(p2), "r"(p3), "r"(p4), "r"(p5), "r"(p6), "r"(p7),
          "r"(p8), "r"(p9), "r"(p10), "r"(p11), "r"(p12), "r"(p13), "r"(p14), "r"(p15),
          "r"(p16), "r"(p17), "r"(p18), "r"(p19), "r"(p20), "r"(p21), "r"(p22), "r"(p23),
          "r"(p24), "r"(p25), "r"(p26), "r"(p27), "r"(p28), "r"(p29), "r"(p30), "r"(p31)
        :);
    unsigned int is_hit = 0u;
    asm volatile("call (%0), _optix_hitobject_is_hit, ();" : "=r"(is_hit) : :);
    unsigned int prim_id = 0xffffffffu;
    if (is_hit) {
        asm volatile("call (%0), _optix_hitobject_get_primitive_idx, ();" : "=r"(prim_id) : :);
    }
    ukl_rt_hit_t out;
    out.hit = is_hit ? 1u : 0u;
    out.prim_id = prim_id;
    out.distance = 0.0f;
    return out;
}

UKL_INLINE ukl_rt_hit_t ukl_rt_trace_closest(
    ukl_rt_accel_t accel,
    float ox, float oy, float oz,
    float dx, float dy, float dz,
    float tmin, float tmax)
{
    // OPTIX_RAY_FLAG_DISABLE_ANYHIT (1u) | OPTIX_RAY_FLAG_DISABLE_CLOSESTHIT (8u)
    return ukl_rt_trace_optix(accel, ox, oy, oz, dx, dy, dz, tmin, tmax, 9u);
}

UKL_INLINE ukl_rt_hit_t ukl_rt_trace_any(
    ukl_rt_accel_t accel,
    float ox, float oy, float oz,
    float dx, float dy, float dz,
    float tmin, float tmax)
{
    // OPTIX_RAY_FLAG_DISABLE_ANYHIT (1u) | TERMINATE_ON_FIRST_HIT (4u) | DISABLE_CLOSESTHIT (8u)
    return ukl_rt_trace_optix(accel, ox, oy, oz, dx, dy, dz, tmin, tmax, 13u);
}

#else

typedef uint64_t ukl_rt_accel_t;

UKL_INLINE ukl_rt_hit_t ukl_rt_trace_closest(
    ukl_rt_accel_t accel,
    float ox, float oy, float oz,
    float dx, float dy, float dz,
    float tmin, float tmax)
{
    (void)accel; (void)ox; (void)oy; (void)oz; (void)dx; (void)dy; (void)dz; (void)tmin; (void)tmax;
    ukl_rt_hit_t out = { 0xffffffffu, 0.0f, 0u };
    return out;
}

UKL_INLINE ukl_rt_hit_t ukl_rt_trace_any(
    ukl_rt_accel_t accel,
    float ox, float oy, float oz,
    float dx, float dy, float dz,
    float tmin, float tmax)
{
    (void)accel; (void)ox; (void)oy; (void)oz; (void)dx; (void)dy; (void)dz; (void)tmin; (void)tmax;
    ukl_rt_hit_t out = { 0xffffffffu, 0.0f, 0u };
    return out;
}

#endif
