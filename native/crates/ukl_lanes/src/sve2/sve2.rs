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
    vaddq_u32, vaddvq_u32, vandq_u32, vbicq_u32, vbslq_u32, vbslq_u64, vceqq_u32, vceqzq_u32,
    vcgeq_u32, vcgtq_u32, vcleq_u32, vcltq_u32, vclzq_u32, vdupq_n_u32, vdupq_n_u64, veorq_u32,
    vgetq_lane_u32, vgetq_lane_u64, vld1_u16, vld1q_lane_u32, vld1q_u32, vld2q_u32, vmaxq_u32,
    vmaxvq_u32, vminq_u32, vminvq_u32, vmlaq_u32, vmovl_u16, vmovn_u32, vmulq_u32, vmvnq_u32,
    vorrq_u32, vreinterpretq_u64_u32, vsetq_lane_u32, vshlq_n_u32, vst1_u16, vst1q_lane_u32,
    vst1q_u32, vst2q_u32, vsubq_u32, vtstq_u32, vuzp1q_u32, vuzp2q_u32, vzip1q_u32, vzip2q_u32,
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

// ============================================================================
// P7: Non-streaming SVE2 data ops: HISTCNT, MATCH, LDFF1B, CLASTB
// ============================================================================

/// SVE2 hardware histogram conflict count (`histcnt z0.s, p0/z, z2.s, z2.s`):
/// for each active lane `j` (`mask[j] != 0`), returns the number of active lanes `k <= j` with
/// `idx[k] == idx[j]` (1 for the first occurrence in the vector, 2 for a duplicate, etc.), and
/// `0` for inactive lanes.
#[inline(always)]
pub unsafe fn histcnt_u32(idx: Reg, mask: Reg) -> Reg {
    let out: Reg;
    unsafe {
        asm!(
            ".arch_extension sve2",
            "ptrue p1.s, vl4",
            "cmpne p0.s, p1/z, z1.s, #0",
            "histcnt z0.s, p0/z, z2.s, z2.s",
            lateout("v0") out,
            in("v1") mask,
            in("v2") idx,
            out("p0") _,
            out("p1") _,
            options(pure, nomem, nostack),
        );
    }
    out
}

/// SVE2 16-byte × 16-delimiter hardware character match (`match p0.b, p1/z, z0.b, z1.b`):
/// compares every byte `j in 0..16` of `haystack` against ALL 16 delimiter bytes in `needles`
/// simultaneously in a single SVE2 instruction, returning a 16-bit mask with bit `j` set iff
/// `haystack[j]` equals any byte in `needles`.
#[inline(always)]
pub unsafe fn match_u8(haystack: a::uint8x16_t, needles: a::uint8x16_t) -> u16 {
    let flags: a::uint8x16_t;
    unsafe {
        asm!(
            ".arch_extension sve2",
            "ptrue p1.b, vl16",
            "match p0.b, p1/z, z0.b, z1.b",
            "mov z2.b, p0/z, #1",
            in("v0") haystack,
            in("v1") needles,
            lateout("v2") flags,
            out("p0") _,
            out("p1") _,
            options(pure, nomem, nostack),
        );
        // Pack 16 0/1 byte flags into a u16 bitmask in 2 NEON ops (lo 8 bits + hi 8 bits).
        let w = a::vld1q_u8([1u8, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128].as_ptr());
        let weighted = a::vmulq_u8(flags, w);
        let lo = u16::from(a::vaddv_u8(a::vget_low_u8(weighted)));
        let hi = u16::from(a::vaddv_u8(a::vget_high_u8(weighted)));
        lo | (hi << 8)
    }
}

/// SVE first-faulting speculative 16-byte load (`setffr` + `ldff1b` + `rdffr` + `cntp`):
/// safely reads up to 16 bytes from `ptr` stopping before any unmapped page fault, returning
/// `(bytes, valid_count)` where `valid_count <= 16`.
#[inline(always)]
pub unsafe fn load_first_fault_u8(ptr: *const u8) -> (a::uint8x16_t, u32) {
    let out: a::uint8x16_t;
    let count: u64;
    unsafe {
        asm!(
            ".arch_extension sve",
            "setffr",
            "ptrue p1.b, vl16",
            "ldff1b {{z0.b}}, p1/z, [{ptr}]",
            "rdffr p0.b",
            "cntp {cnt}, p1, p0.b",
            lateout("v0") out,
            cnt = lateout(reg) count,
            ptr = in(reg) ptr,
            out("p0") _,
            out("p1") _,
            options(readonly, nostack),
        );
    }
    (out, count as u32)
}

/// SVE conditional extract of last active lane (`clastb w, p0, w, z.s`):
/// returns the value of the highest-numbered active lane (`mask[j] != 0`) in `val`, or
/// `fallback` unchanged when all lanes of `mask` are zero. Ideal for carry propagation across
/// masked chunks.
#[inline(always)]
pub unsafe fn clastb_u32(mut fallback: u32, val: Reg, mask: Reg) -> u32 {
    unsafe {
        asm!(
            ".arch_extension sve",
            "ptrue p1.s, vl4",
            "cmpne p0.s, p1/z, z1.s, #0",
            "clastb {acc:w}, p0, {acc:w}, z2.s",
            acc = inout(reg) fallback,
            in("v1") mask,
            in("v2") val,
            out("p0") _,
            out("p1") _,
            options(pure, nomem, nostack),
        );
    }
    fallback
}

/// SVE2 `HISTCNT`-accelerated u32 histogram: increments `bins[k]` for every `k` in `keys`
/// (all keys must be `< bins.len()`). Processes 4 keys at a time using hardware `histcnt` to
/// resolve duplicate keys within a vector without losing increments.
#[inline(always)]
pub unsafe fn histogram_u32_sve2(bins: &mut [u32], keys: &[u32]) {
    let n = keys.len();
    let ptr = bins.as_mut_ptr();
    let mut i = 0usize;
    unsafe {
        let all_on = vdupq_n_u32(u32::MAX);
        while i + 4 <= n {
            let k = vld1q_u32(keys.as_ptr().add(i));
            let cnt = histcnt_u32(k, all_on);
            let cur = gather_u32(ptr, k, all_on);
            // Since scatter writes in lane order (0..3), adding the running conflict count `cnt`
            // (1 for first occurrence, 2 for second, ..., 4 for fourth) guarantees the final
            // lane written to any repeated bin stores `cur + total_duplicates`!
            scatter_u32(ptr, k, vaddq_u32(cur, cnt), all_on);
            i += 4;
        }
    }
    while i < n {
        bins[keys[i] as usize] = bins[keys[i] as usize].wrapping_add(1);
        i += 1;
    }
}

/// SVE2 `MATCH`-accelerated multi-delimiter scanner: finds all positions in `src` where `src[i]`
/// matches any of the 16 delimiter bytes in `needles`, writing indices into `out` and returning
/// the total match count.
#[inline(always)]
pub unsafe fn scan_delimiters_u8_sve2(src: &[u8], needles: &[u8; 16], out: &mut [u32]) -> usize {
    let n = src.len();
    let mut i = 0usize;
    let mut written = 0usize;
    unsafe {
        let vneedles = a::vld1q_u8(needles.as_ptr());
        while i + 16 <= n {
            let chunk = a::vld1q_u8(src.as_ptr().add(i));
            let mut m = match_u8(chunk, vneedles);
            while m != 0 {
                let tz = m.trailing_zeros() as usize;
                out[written] = (i + tz) as u32;
                written += 1;
                m &= m - 1;
            }
            i += 16;
        }
    }
    while i < n {
        let b = src[i];
        if needles.contains(&b) {
            out[written] = i as u32;
            written += 1;
        }
        i += 1;
    }
    written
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

// ============================================================================
// P9: Native SIMD f32 arithmetic/FMA (bit-packed in u32x4) & intra-reg shuffles
// ============================================================================

#[inline(always)]
pub unsafe fn vfaddq_f32_bits(x: Reg, y: Reg) -> Reg {
    unsafe { a::vreinterpretq_u32_f32(a::vaddq_f32(a::vreinterpretq_f32_u32(x), a::vreinterpretq_f32_u32(y))) }
}
#[inline(always)]
pub unsafe fn vfsubq_f32_bits(x: Reg, y: Reg) -> Reg {
    unsafe { a::vreinterpretq_u32_f32(a::vsubq_f32(a::vreinterpretq_f32_u32(x), a::vreinterpretq_f32_u32(y))) }
}
#[inline(always)]
pub unsafe fn vfmulq_f32_bits(x: Reg, y: Reg) -> Reg {
    unsafe { a::vreinterpretq_u32_f32(a::vmulq_f32(a::vreinterpretq_f32_u32(x), a::vreinterpretq_f32_u32(y))) }
}
#[inline(always)]
pub unsafe fn vfdivq_f32_bits(x: Reg, y: Reg) -> Reg {
    unsafe { a::vreinterpretq_u32_f32(a::vdivq_f32(a::vreinterpretq_f32_u32(x), a::vreinterpretq_f32_u32(y))) }
}
#[inline(always)]
pub unsafe fn vsqrtq_f32_bits(x: Reg) -> Reg {
    unsafe { a::vreinterpretq_u32_f32(a::vsqrtq_f32(a::vreinterpretq_f32_u32(x))) }
}
#[inline(always)]
pub unsafe fn vfmaq_f32_bits(x: Reg, y: Reg, z: Reg) -> Reg {
    unsafe { a::vreinterpretq_u32_f32(a::vfmaq_f32(a::vreinterpretq_f32_u32(z), a::vreinterpretq_f32_u32(x), a::vreinterpretq_f32_u32(y))) }
}
#[inline(always)]
pub unsafe fn vfminq_f32_bits(x: Reg, y: Reg) -> Reg {
    unsafe { a::vreinterpretq_u32_f32(a::vminnmq_f32(a::vreinterpretq_f32_u32(x), a::vreinterpretq_f32_u32(y))) }
}
#[inline(always)]
pub unsafe fn vfmaxq_f32_bits(x: Reg, y: Reg) -> Reg {
    unsafe { a::vreinterpretq_u32_f32(a::vmaxnmq_f32(a::vreinterpretq_f32_u32(x), a::vreinterpretq_f32_u32(y))) }
}
#[inline(always)]
pub unsafe fn vfcmpeqq_f32_bits(x: Reg, y: Reg) -> Reg {
    unsafe { a::vceqq_f32(a::vreinterpretq_f32_u32(x), a::vreinterpretq_f32_u32(y)) }
}
#[inline(always)]
pub unsafe fn vfcmpneq_f32_bits(x: Reg, y: Reg) -> Reg {
    unsafe { a::vmvnq_u32(a::vceqq_f32(a::vreinterpretq_f32_u32(x), a::vreinterpretq_f32_u32(y))) }
}
#[inline(always)]
pub unsafe fn vfcmpltq_f32_bits(x: Reg, y: Reg) -> Reg {
    unsafe { a::vcltq_f32(a::vreinterpretq_f32_u32(x), a::vreinterpretq_f32_u32(y)) }
}
#[inline(always)]
pub unsafe fn vfcmpleq_f32_bits(x: Reg, y: Reg) -> Reg {
    unsafe { a::vcleq_f32(a::vreinterpretq_f32_u32(x), a::vreinterpretq_f32_u32(y)) }
}
#[inline(always)]
pub unsafe fn vfcmpgtq_f32_bits(x: Reg, y: Reg) -> Reg {
    unsafe { a::vcgtq_f32(a::vreinterpretq_f32_u32(x), a::vreinterpretq_f32_u32(y)) }
}
#[inline(always)]
pub unsafe fn vfcmpgeq_f32_bits(x: Reg, y: Reg) -> Reg {
    unsafe { a::vcgeq_f32(a::vreinterpretq_f32_u32(x), a::vreinterpretq_f32_u32(y)) }
}
#[inline(always)]
pub unsafe fn vcvtq_f32_s32_bits(x: Reg) -> Reg {
    unsafe { a::vreinterpretq_u32_f32(a::vcvtq_f32_s32(a::vreinterpretq_s32_u32(x))) }
}
#[inline(always)]
pub unsafe fn vcvtq_f32_u32_bits(x: Reg) -> Reg {
    unsafe { a::vreinterpretq_u32_f32(a::vcvtq_f32_u32(x)) }
}
#[inline(always)]
pub unsafe fn vcvtq_s32_f32_bits(x: Reg) -> Reg {
    unsafe { a::vreinterpretq_u32_s32(a::vcvtq_s32_f32(a::vreinterpretq_f32_u32(x))) }
}
#[inline(always)]
pub unsafe fn vcvtq_u32_f32_bits(x: Reg) -> Reg {
    unsafe { a::vcvtq_u32_f32(a::vreinterpretq_f32_u32(x)) }
}
/// Swap adjacent pairs of 32-bit lanes (`lane ^ 1`): single `rev64` instruction.
#[inline(always)]
pub unsafe fn vshuf_xor1_u32(x: Reg) -> Reg {
    unsafe { a::vrev64q_u32(x) }
}
/// Swap low and high 64-bit halves (`lane ^ 2`): single `ext` instruction.
#[inline(always)]
pub unsafe fn vshuf_xor2_u32(x: Reg) -> Reg {
    unsafe { a::vextq_u32::<2>(x, x) }
}
/// Shift up by 1 lane across `(prev, cur)`: `[prev[3], cur[0], cur[1], cur[2]]`.
#[inline(always)]
pub unsafe fn vshuf_up1_u32(prev: Reg, cur: Reg) -> Reg {
    unsafe { a::vextq_u32::<3>(prev, cur) }
}
/// Shift up by 1 lane in the first register (keeping lane 0): `[cur[0], cur[0], cur[1], cur[2]]`.
#[inline(always)]
pub unsafe fn vshuf_up1_first_u32(cur: Reg) -> Reg {
    unsafe { a::vextq_u32::<3>(a::vdupq_laneq_u32::<0>(cur), cur) }
}
/// Shift up by 2 lanes across `(prev, cur)`: `[prev[2], prev[3], cur[0], cur[1]]`.
#[inline(always)]
pub unsafe fn vshuf_up2_u32(prev: Reg, cur: Reg) -> Reg {
    unsafe { a::vextq_u32::<2>(prev, cur) }
}
/// Shift up by 2 lanes in the first register (keeping lanes 0..2): `[cur[0], cur[1], cur[0], cur[1]]`.
#[inline(always)]
pub unsafe fn vshuf_up2_first_u32(cur: Reg) -> Reg {
    unsafe { a::vcombine_u32(a::vget_low_u32(cur), a::vget_low_u32(cur)) }
}
