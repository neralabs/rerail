//! SVE2 vocabulary implementing NEON's operation names on `uint32x4_t` (`v`/`z` shared register
//! file) plus native SVE/SVE2 predicated memory, gather/scatter, compaction, `umulh`, `smulh`,
//! `cnt`, and `eor3` instructions.
//!
//! Every function here is `#[inline(always)]` with no `#[target_feature]` of its own so it inlines
//! directly into callers carrying `#[target_feature(enable = "sve,sve2")]`.
#![allow(clippy::missing_safety_doc)]

use core::arch::aarch64 as a;
use core::arch::asm;

pub type Reg = a::uint32x4_t;
pub type RegI = a::uint32x4_t;
pub type Half = a::uint16x4_t;
pub type Reg2 = a::uint32x4x2_t;

// Re-export the 1-cycle shared-register unsigned operations directly from `core::arch::aarch64`.
pub use a::{
    vaddq_u32, vaddvq_u32, vandq_u32, vbicq_u32, vbslq_u32, vceqq_u32, vceqzq_u32, vcgeq_u32,
    vcgtq_u32, vcleq_u32, vcltq_u32, vclzq_u32, vdupq_n_u32, veorq_u32, vgetq_lane_u32, vld1_u16,
    vld1q_lane_u32, vld1q_u32, vld2q_u32, vmaxq_u32, vmaxvq_u32, vminq_u32, vminvq_u32, vmlaq_u32,
    vmovl_u16, vmovn_u32, vmulq_u32, vmvnq_u32, vorrq_u32, vsetq_lane_u32, vshlq_n_u32, vst1_u16,
    vst1q_lane_u32, vst1q_u32, vst2q_u32, vsubq_u32, vtstq_u32, vuzp1q_u32, vuzp2q_u32,
};

#[inline(always)]
pub unsafe fn arr(x: Reg) -> [u32; 4] {
    unsafe { core::mem::transmute::<Reg, [u32; 4]>(x) }
}

#[inline(always)]
pub unsafe fn reg(x: [u32; 4]) -> Reg {
    unsafe { core::mem::transmute::<[u32; 4], Reg>(x) }
}

#[inline(always)]
pub unsafe fn vreinterpretq_s32_u32(x: Reg) -> RegI {
    x
}
#[inline(always)]
pub unsafe fn vreinterpretq_u32_s32(x: RegI) -> Reg {
    x
}
#[inline(always)]
pub unsafe fn vreinterpretq_u8_u32(x: Reg) -> Reg {
    x
}
#[inline(always)]
pub unsafe fn vreinterpretq_u32_u8(x: Reg) -> Reg {
    x
}

#[inline(always)]
pub unsafe fn vdupq_n_s32(x: i32) -> RegI {
    unsafe { a::vdupq_n_u32(x as u32) }
}
#[inline(always)]
pub unsafe fn vsubq_s32(x: RegI, y: RegI) -> RegI {
    unsafe { a::vsubq_u32(x, y) }
}
#[inline(always)]
pub unsafe fn vnegq_s32(x: RegI) -> RegI {
    unsafe { a::vreinterpretq_u32_s32(a::vnegq_s32(a::vreinterpretq_s32_u32(x))) }
}
#[inline(always)]
pub unsafe fn vcgtq_s32(x: RegI, y: RegI) -> Reg {
    unsafe { a::vcgtq_s32(a::vreinterpretq_s32_u32(x), a::vreinterpretq_s32_u32(y)) }
}
#[inline(always)]
pub unsafe fn vcltq_s32(x: RegI, y: RegI) -> Reg {
    unsafe { a::vcltq_s32(a::vreinterpretq_s32_u32(x), a::vreinterpretq_s32_u32(y)) }
}
#[inline(always)]
pub unsafe fn vcgeq_s32(x: RegI, y: RegI) -> Reg {
    unsafe { a::vcgeq_s32(a::vreinterpretq_s32_u32(x), a::vreinterpretq_s32_u32(y)) }
}
#[inline(always)]
pub unsafe fn vcleq_s32(x: RegI, y: RegI) -> Reg {
    unsafe { a::vcleq_s32(a::vreinterpretq_s32_u32(x), a::vreinterpretq_s32_u32(y)) }
}
#[inline(always)]
pub unsafe fn vshlq_u32(x: Reg, c: RegI) -> Reg {
    unsafe { a::vshlq_u32(x, a::vreinterpretq_s32_u32(c)) }
}
#[inline(always)]
pub unsafe fn vshlq_s32(x: RegI, c: RegI) -> RegI {
    unsafe { a::vreinterpretq_u32_s32(a::vshlq_s32(a::vreinterpretq_s32_u32(x), a::vreinterpretq_s32_u32(c))) }
}
#[inline(always)]
pub unsafe fn vshrq_n_u32<const N: i32>(x: Reg) -> Reg {
    unsafe { a::vshrq_n_u32::<N>(x) }
}
#[inline(always)]
pub unsafe fn vshrq_n_s32<const N: i32>(x: RegI) -> RegI {
    unsafe { a::vreinterpretq_u32_s32(a::vshrq_n_s32::<N>(a::vreinterpretq_s32_u32(x))) }
}
#[inline(always)]
pub unsafe fn vcntq_u8(x: Reg) -> Reg {
    unsafe { a::vreinterpretq_u32_u8(a::vcntq_u8(a::vreinterpretq_u8_u32(x))) }
}
#[inline(always)]
pub unsafe fn vpaddlq_u8(x: Reg) -> Reg {
    unsafe { a::vreinterpretq_u32_u16(a::vpaddlq_u8(a::vreinterpretq_u8_u32(x))) }
}
#[inline(always)]
pub unsafe fn vpaddlq_u16(x: Reg) -> Reg {
    unsafe { a::vpaddlq_u16(a::vreinterpretq_u16_u32(x)) }
}
#[inline(always)]
pub unsafe fn vld1_s16(p: *const i16) -> Half {
    unsafe { a::vld1_u16(p as *const u16) }
}
#[inline(always)]
pub unsafe fn vmovl_s16(x: Half) -> RegI {
    unsafe { a::vreinterpretq_u32_s32(a::vmovl_s16(a::vreinterpret_s16_u16(x))) }
}

/// High 32 bits of unsigned 32×32→64 product: single-instruction SVE `umulh z0.s, p0/m, z0.s, z1.s`.
#[inline(always)]
pub unsafe fn vmulhiq_u32(mut x: Reg, y: Reg) -> Reg {
    unsafe {
        asm!(
            ".arch_extension sve",
            "ptrue p0.s, vl4",
            "umulh z0.s, p0/m, z0.s, z1.s",
            inout("v0") x,
            in("v1") y,
            out("p0") _,
            options(pure, nomem, nostack),
        );
    }
    x
}

/// High 32 bits of signed 32×32→64 product: single-instruction SVE `smulh z0.s, p0/m, z0.s, z1.s`.
#[inline(always)]
pub unsafe fn vmulhiq_s32(mut x: RegI, y: RegI) -> RegI {
    unsafe {
        asm!(
            ".arch_extension sve",
            "ptrue p0.s, vl4",
            "smulh z0.s, p0/m, z0.s, z1.s",
            inout("v0") x,
            in("v1") y,
            out("p0") _,
            options(pure, nomem, nostack),
        );
    }
    x
}

/// Single-instruction SVE 32-bit per-lane popcount (`cnt z0.s, p0/m, z1.s`).
#[inline(always)]
pub unsafe fn vpopcntq_u32(x: Reg) -> Reg {
    let out: Reg;
    unsafe {
        asm!(
            ".arch_extension sve",
            "ptrue p0.s, vl4",
            "cnt z0.s, p0/m, z1.s",
            lateout("v0") out,
            in("v1") x,
            out("p0") _,
            options(pure, nomem, nostack),
        );
    }
    out
}

/// Single-instruction SVE2 3-way XOR (`eor3 z0.d, z0.d, z1.d, z2.d`).
#[inline(always)]
pub unsafe fn veor3q_u32(mut x: Reg, y: Reg, z: Reg) -> Reg {
    unsafe {
        asm!(
            ".arch_extension sve2",
            "eor3 z0.d, z0.d, z1.d, z2.d",
            inout("v0") x,
            in("v1") y,
            in("v2") z,
            options(pure, nomem, nostack),
        );
    }
    x
}

/// Predicated contiguous load of up to 4 `u32` lanes (`ld1w {z0.s}, p0/z, [ptr]`): masked-off lanes
/// read 0 without faulting even if `ptr` points past the end of a page for inactive lanes.
#[inline(always)]
pub unsafe fn load_masked_u32(ptr: *const u32, mask: Reg) -> Reg {
    let out: Reg;
    unsafe {
        asm!(
            ".arch_extension sve",
            "ptrue p1.s, vl4",
            "cmpne p0.s, p1/z, z1.s, #0",
            "ld1w {{z0.s}}, p0/z, [{ptr}]",
            lateout("v0") out,
            in("v1") mask,
            ptr = in(reg) ptr,
            out("p0") _,
            out("p1") _,
            options(readonly, nostack),
        );
    }
    out
}

/// Predicated contiguous store of up to 4 `u32` lanes (`st1w {z0.s}, p0, [ptr]`): masked-off lanes
/// do not touch memory.
#[inline(always)]
pub unsafe fn store_masked_u32(ptr: *mut u32, val: Reg, mask: Reg) {
    unsafe {
        asm!(
            ".arch_extension sve",
            "ptrue p1.s, vl4",
            "cmpne p0.s, p1/z, z1.s, #0",
            "st1w {{z0.s}}, p0, [{ptr}]",
            in("v0") val,
            in("v1") mask,
            ptr = in(reg) ptr,
            out("p0") _,
            out("p1") _,
            options(nostack),
        );
    }
}

/// Predicated 32-bit vector gather (`ld1w {z0.s}, p0/z, [base, z2.s, uxtw #2]`): reads
/// `base[idx[j]]` for active lanes (`mask[j] != 0`) and returns 0 for inactive lanes.
#[inline(always)]
pub unsafe fn gather_u32(base: *const u32, idx: Reg, mask: Reg) -> Reg {
    let out: Reg;
    unsafe {
        asm!(
            ".arch_extension sve",
            "ptrue p1.s, vl4",
            "cmpne p0.s, p1/z, z1.s, #0",
            "ld1w {{z0.s}}, p0/z, [{base}, z2.s, uxtw #2]",
            lateout("v0") out,
            in("v1") mask,
            in("v2") idx,
            base = in(reg) base,
            out("p0") _,
            out("p1") _,
            options(readonly, nostack),
        );
    }
    out
}

/// Predicated 32-bit vector scatter (`st1w {z0.s}, p0, [base, z2.s, uxtw #2]`): writes
/// `base[idx[j]] = val[j]` for active lanes (`mask[j] != 0`) in lane order.
#[inline(always)]
pub unsafe fn scatter_u32(base: *mut u32, idx: Reg, val: Reg, mask: Reg) {
    unsafe {
        asm!(
            ".arch_extension sve",
            "ptrue p1.s, vl4",
            "cmpne p0.s, p1/z, z1.s, #0",
            "st1w {{z0.s}}, p0, [{base}, z2.s, uxtw #2]",
            in("v0") val,
            in("v1") mask,
            in("v2") idx,
            base = in(reg) base,
            out("p0") _,
            out("p1") _,
            options(nostack),
        );
    }
}

/// Hardware stream compaction (`compact z0.s, p0, z2.s` + `cntp`): packs the active lanes of `val`
/// (`mask[j] != 0`) contiguously at the low lanes of the returned register and returns the count.
#[inline(always)]
pub unsafe fn compact_u32(val: Reg, mask: Reg) -> (Reg, u32) {
    let out: Reg;
    let count: u64;
    unsafe {
        asm!(
            ".arch_extension sve",
            "ptrue p1.s, vl4",
            "cmpne p0.s, p1/z, z1.s, #0",
            "compact z0.s, p0, z2.s",
            "cntp {cnt}, p1, p0.s",
            lateout("v0") out,
            cnt = lateout(reg) count,
            in("v1") mask,
            in("v2") val,
            out("p0") _,
            out("p1") _,
            options(pure, nomem, nostack),
        );
    }
    (out, count as u32)
}

/// Each lane's top bit, lane `j` bit `j`.
#[inline(always)]
pub unsafe fn vmaskq_u32(x: Reg) -> u32 {
    unsafe {
        let top = vshrq_n_u32::<31>(x);
        let w = vld1q_u32([1u32, 2, 4, 8].as_ptr());
        vaddvq_u32(vmulq_u32(top, w))
    }
}

/// Alias expected by `crate::each::vocabulary!`.
#[inline(always)]
pub unsafe fn mask_bits(x: Reg) -> u32 {
    unsafe { vmaskq_u32(x) }
}

/// 4 bytes from `p`, widened to 32-bit lanes (zero-extended or sign-extended), and truncated back.
#[inline(always)]
pub unsafe fn vldw_u8(p: *const u8) -> Reg {
    unsafe { reg((p as *const [u8; 4]).read_unaligned().map(u32::from)) }
}

#[inline(always)]
pub unsafe fn vldw_s8(p: *const u8) -> Reg {
    unsafe { reg((p as *const [u8; 4]).read_unaligned().map(|x| x as i8 as i32 as u32)) }
}

#[inline(always)]
pub unsafe fn vstn_u8(p: *mut u8, x: Reg) {
    unsafe { (p as *mut [u8; 4]).write_unaligned(arr(x).map(|v| v as u8)) }
}
