//! `wide_lanes` at 8 lanes (2 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Lane `j`'s index in its register's `j`: `[0, 1, 2, 3]`, then `[4, 5, 6, 7]`, ...: a chunk's lanes.
const LANE: [[u32; 4]; 2] = [[0, 1, 2, 3], [4, 5, 6, 7]];

/// Whether a lane of mask `k` is on: a comparison of its bits, which the compiler folds where it knows `k`.
#[inline(always)]
unsafe fn any(k: &[uint32x4_t; 2]) -> bool {
    let mut x = k[0];
    for r in 1..2 {
        x = vorrq_u32(x, k[r]);
    }
    core::mem::transmute::<uint32x4_t, u128>(x) != 0
}

/// Whether every lane of mask `k` is on, the same way.
#[inline(always)]
unsafe fn all(k: &[uint32x4_t; 2]) -> bool {
    let mut x = k[0];
    for r in 1..2 {
        x = vandq_u32(x, k[r]);
    }
    core::mem::transmute::<uint32x4_t, u128>(x) == u128::MAX
}

/// Mask `k`'s lanes as bits, lane `j` bit `j`.
#[inline(always)]
unsafe fn bits(k: &[uint32x4_t; 2]) -> u32 {
    let w = vld1q_u32([1u32, 2, 4, 8].as_ptr());
    let mut b = 0u32;
    for r in 0..2 {
        b |= vaddvq_u32(vandq_u32(k[r], w)) << (4 * r);
    }
    b
}

/// The largest and the least of the lanes of `a`; the largest of those mask `k` has on (0 for one off).
#[inline(always)]
unsafe fn maxv(a: &[uint32x4_t; 2]) -> u32 {
    let mut m = a[0];
    for r in 1..2 {
        m = vmaxq_u32(m, a[r]);
    }
    vmaxvq_u32(m)
}
#[inline(always)]
unsafe fn minv(a: &[uint32x4_t; 2]) -> u32 {
    let mut m = a[0];
    for r in 1..2 {
        m = vminq_u32(m, a[r]);
    }
    vminvq_u32(m)
}
#[inline(always)]
unsafe fn maxv_on(k: &[uint32x4_t; 2], a: &[uint32x4_t; 2]) -> u32 {
    let mut m = vandq_u32(k[0], a[0]);
    for r in 1..2 {
        m = vmaxq_u32(m, vandq_u32(k[r], a[r]));
    }
    vmaxvq_u32(m)
}

/// Operations of one register NEON has as several: `!=`; a product's high half; a 64-bit value's high half of a sum
/// (less its low half's carry) and of a difference (plus its borrow); and the order and the equality of 64-bit values
/// of their halves (the high halves' order, signed or not, or where they are equal the low halves').
#[inline(always)]
unsafe fn vcneq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
	vmvnq_u32(vceqq_u32(a, b))
}
#[inline(always)]
unsafe fn vmulhiq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
	vuzp2q_u32(vreinterpretq_u32_u64(vmull_u32(vget_low_u32(a), vget_low_u32(b))), vreinterpretq_u32_u64(vmull_high_u32(a, b)))
}
#[inline(always)]
unsafe fn vadcq_u32(a: uint32x4_t, b: uint32x4_t, c: uint32x4_t) -> uint32x4_t {
	vsubq_u32(vaddq_u32(a, b), c)
}
#[inline(always)]
unsafe fn vsbcq_u32(a: uint32x4_t, b: uint32x4_t, c: uint32x4_t) -> uint32x4_t {
	vaddq_u32(vsubq_u32(a, b), c)
}
#[inline(always)]
unsafe fn vlt64q_u32(al: uint32x4_t, ah: uint32x4_t, bl: uint32x4_t, bh: uint32x4_t) -> uint32x4_t {
	vorrq_u32(vcltq_u32(ah, bh), vandq_u32(vceqq_u32(ah, bh), vcltq_u32(al, bl)))
}
#[inline(always)]
unsafe fn vlt64sq_u32(al: uint32x4_t, ah: uint32x4_t, bl: uint32x4_t, bh: uint32x4_t) -> uint32x4_t {
	vorrq_u32(vcltq_s32(vreinterpretq_s32_u32(ah), vreinterpretq_s32_u32(bh)), vandq_u32(vceqq_u32(ah, bh), vcltq_u32(al, bl)))
}
#[inline(always)]
unsafe fn veq64q_u32(al: uint32x4_t, ah: uint32x4_t, bl: uint32x4_t, bh: uint32x4_t) -> uint32x4_t {
	vandq_u32(vceqq_u32(al, bl), vceqq_u32(ah, bh))
}
/// The zero register, and a value in every lane.
const Z: uint32x4_t = unsafe { core::mem::transmute::<[u32; 4], uint32x4_t>([0; 4]) };
#[inline(always)]
unsafe fn splat(x: u32) -> [uint32x4_t; 2] {
	[vdupq_n_u32(x); 2]
}
/// A 64-bit value in every lane: its halves.
#[inline(always)]
unsafe fn splat64(v: u64) -> [uint32x4_t; 4] {
	core::array::from_fn(|r| vdupq_n_u32(if r < 2 { v as u32 } else { (v >> 32) as u32 }))
}
/// Lanes `f + j`.
#[inline(always)]
unsafe fn iota(f: u32) -> [uint32x4_t; 2] {
	core::array::from_fn(|r| vaddq_u32(vdupq_n_u32(f), vld1q_u32(LANE[r].as_ptr())))
}
/// An array's first registers, and those from its 2th (a 64-bit value's halves).
#[inline(always)]
unsafe fn lo<const N: usize, const M: usize>(a: [uint32x4_t; M]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| a[r])
}
#[inline(always)]
unsafe fn hi<const N: usize, const M: usize>(a: [uint32x4_t; M]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| a[r + 2])
}
/// Each register's operation, over the registers.
#[inline(always)]
unsafe fn cne_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vcneq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn mulhi_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vmulhiq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn adc_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N], a2: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vadcq_u32(a0[r], a1[r], a2[r]))
}
#[inline(always)]
unsafe fn sbc_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N], a2: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vsbcq_u32(a0[r], a1[r], a2[r]))
}
#[inline(always)]
unsafe fn lt64_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N], a2: [uint32x4_t; N], a3: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vlt64q_u32(a0[r], a1[r], a2[r], a3[r]))
}
#[inline(always)]
unsafe fn lt64s_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N], a2: [uint32x4_t; N], a3: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vlt64sq_u32(a0[r], a1[r], a2[r], a3[r]))
}
#[inline(always)]
unsafe fn eq64_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N], a2: [uint32x4_t; N], a3: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| veq64q_u32(a0[r], a1[r], a2[r], a3[r]))
}
#[inline(always)]
unsafe fn and_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vandq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn orr_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vorrq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn eor_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| veorq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn bic_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vbicq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn mvn_r<const N: usize>(a0: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vmvnq_u32(a0[r]))
}
#[inline(always)]
unsafe fn bsl_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N], a2: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vbslq_u32(a0[r], a1[r], a2[r]))
}
#[inline(always)]
unsafe fn add_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vaddq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn sub_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vsubq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn mul_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vmulq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn mla_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N], a2: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vmlaq_u32(a0[r], a1[r], a2[r]))
}
#[inline(always)]
unsafe fn max_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vmaxq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn min_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vminq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn ceq_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vceqq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn clt_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vcltq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn cle_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vcleq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn cgt_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vcgtq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn cge_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vcgeq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn tst_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vtstq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn uzp1_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vuzp1q_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn uzp2_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vuzp2q_u32(a0[r], a1[r]))
}
/// The lanes' indexes `a` where mask `k` is on, else the largest of those (a lane that does not run loads where one that does
/// does).
#[inline(always)]
unsafe fn ix_on(k: [uint32x4_t; 2], a: [uint32x4_t; 2]) -> [uint32x4_t; 2] {
	let s = vdupq_n_u32(maxv_on(&k, &a));
	core::array::from_fn(|r| vbslq_u32(k[r], a[r], s))
}
#[inline]
unsafe fn ld_u8(b: *const u8, ix: [uint32x4_t; 2], s: usize) -> [uint32x4_t; 2] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return [vdupq_n_u32((b.add(u as usize * s) as *const u8).read_unaligned() as u32); 2];
	}
	let a = words2(ix);
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (b.add(a[j] as usize * s) as *const u8).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline]
unsafe fn ld_i8(b: *const u8, ix: [uint32x4_t; 2], s: usize) -> [uint32x4_t; 2] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return [vdupq_n_u32((b.add(u as usize * s) as *const i8).read_unaligned() as i32 as u32); 2];
	}
	let a = words2(ix);
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (b.add(a[j] as usize * s) as *const i8).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs2(g)
}
#[inline]
unsafe fn ld_u16(b: *const u8, ix: [uint32x4_t; 2], s: usize) -> [uint32x4_t; 2] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return [vdupq_n_u32((b.add(u as usize * s) as *const u16).read_unaligned() as u32); 2];
	}
	let a = words2(ix);
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (b.add(a[j] as usize * s) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline]
unsafe fn ld_i16(b: *const u8, ix: [uint32x4_t; 2], s: usize) -> [uint32x4_t; 2] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return [vdupq_n_u32((b.add(u as usize * s) as *const i16).read_unaligned() as i32 as u32); 2];
	}
	let a = words2(ix);
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (b.add(a[j] as usize * s) as *const i16).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs2(g)
}
#[inline]
unsafe fn ld_u32(b: *const u8, ix: [uint32x4_t; 2], s: usize) -> [uint32x4_t; 2] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return [vdupq_n_u32((b.add(u as usize * s) as *const u32).read_unaligned() as u32); 2];
	}
	let a = words2(ix);
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (b.add(a[j] as usize * s) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline]
unsafe fn ld_u64(b: *const u8, ix: [uint32x4_t; 2], s: usize) -> [uint32x4_t; 4] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		let v = (b.add(u as usize * s) as *const u64).read_unaligned();
		return core::array::from_fn(|r| vdupq_n_u32(if r < 2 { v as u32 } else { (v >> 32) as u32 }));
	}
	let a = words2(ix);
	let mut g = [0u32; 16];
	for j in 0..8 {
		let v = (b.add(a[j] as usize * s) as *const u64).read_unaligned();
		g[j] = v as u32;
		g[8 + j] = (v >> 32) as u32;
	}
	regs4(g)
}
#[inline]
unsafe fn ldj_u8(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 2] {
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (at(j) as *const u8).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline(always)]
unsafe fn lda_u8(a: [uint32x4_t; 4], k: [uint32x4_t; 2]) -> [uint32x4_t; 2] {
	let at = addrs_w(a, k);
	ldj_u8(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u8(k: [uint32x4_t; 2], v: [uint32x4_t; 2], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words2(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..8 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u8).write_unaligned(x[j] as u8);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on (`stj_u8`), or in all.
#[inline(always)]
unsafe fn sta_u8(a: [uint32x4_t; 4], k: [uint32x4_t; 2], v: [uint32x4_t; 2]) {
	let at = addrs_w(a, k);
	stj_u8(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u8(a: [uint32x4_t; 4], v: [uint32x4_t; 2]) {
	let at = addrs_w(a, [vdupq_n_u32(u32::MAX); 2]);
	stjf_u8(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u8(v: [uint32x4_t; 2], mut at: impl FnMut(usize) -> *mut u8) {
	let x = words2(v);
	for j in 0..8 {
		(at(j) as *mut u8).write_unaligned(x[j] as u8);
	}
}
#[inline]
unsafe fn ldj_i8(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 2] {
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (at(j) as *const i8).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs2(g)
}
#[inline(always)]
unsafe fn lda_i8(a: [uint32x4_t; 4], k: [uint32x4_t; 2]) -> [uint32x4_t; 2] {
	let at = addrs_w(a, k);
	ldj_i8(|j| at[j] as *const u8)
}
#[inline]
unsafe fn ldj_u16(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 2] {
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (at(j) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline(always)]
unsafe fn lda_u16(a: [uint32x4_t; 4], k: [uint32x4_t; 2]) -> [uint32x4_t; 2] {
	let at = addrs_w(a, k);
	ldj_u16(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u16(k: [uint32x4_t; 2], v: [uint32x4_t; 2], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words2(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..8 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u16).write_unaligned(x[j] as u16);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on (`stj_u16`), or in all.
#[inline(always)]
unsafe fn sta_u16(a: [uint32x4_t; 4], k: [uint32x4_t; 2], v: [uint32x4_t; 2]) {
	let at = addrs_w(a, k);
	stj_u16(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u16(a: [uint32x4_t; 4], v: [uint32x4_t; 2]) {
	let at = addrs_w(a, [vdupq_n_u32(u32::MAX); 2]);
	stjf_u16(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u16(v: [uint32x4_t; 2], mut at: impl FnMut(usize) -> *mut u8) {
	let x = words2(v);
	for j in 0..8 {
		(at(j) as *mut u16).write_unaligned(x[j] as u16);
	}
}
#[inline]
unsafe fn ldj_i16(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 2] {
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (at(j) as *const i16).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs2(g)
}
#[inline(always)]
unsafe fn lda_i16(a: [uint32x4_t; 4], k: [uint32x4_t; 2]) -> [uint32x4_t; 2] {
	let at = addrs_w(a, k);
	ldj_i16(|j| at[j] as *const u8)
}
#[inline]
unsafe fn ldj_u32(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 2] {
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (at(j) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline(always)]
unsafe fn lda_u32(a: [uint32x4_t; 4], k: [uint32x4_t; 2]) -> [uint32x4_t; 2] {
	let at = addrs_w(a, k);
	ldj_u32(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u32(k: [uint32x4_t; 2], v: [uint32x4_t; 2], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words2(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..8 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u32).write_unaligned(x[j] as u32);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on (`stj_u32`), or in all.
#[inline(always)]
unsafe fn sta_u32(a: [uint32x4_t; 4], k: [uint32x4_t; 2], v: [uint32x4_t; 2]) {
	let at = addrs_w(a, k);
	stj_u32(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u32(a: [uint32x4_t; 4], v: [uint32x4_t; 2]) {
	let at = addrs_w(a, [vdupq_n_u32(u32::MAX); 2]);
	stjf_u32(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u32(v: [uint32x4_t; 2], mut at: impl FnMut(usize) -> *mut u8) {
	let x = words2(v);
	for j in 0..8 {
		(at(j) as *mut u32).write_unaligned(x[j] as u32);
	}
}
#[inline]
unsafe fn ldj_u64(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 4] {
	let mut g = [0u32; 16];
	for j in 0..8 {
		let v = (at(j) as *const u64).read_unaligned();
		g[j] = v as u32;
		g[8 + j] = (v >> 32) as u32;
	}
	regs4(g)
}
#[inline(always)]
unsafe fn lda_u64(a: [uint32x4_t; 4], k: [uint32x4_t; 2]) -> [uint32x4_t; 4] {
	let at = addrs_w(a, k);
	ldj_u64(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u64(k: [uint32x4_t; 2], v: [uint32x4_t; 4], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words4(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..8 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u64).write_unaligned((x[8 + j] as u64) << 32 | x[j] as u64);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on (`stj_u64`), or in all.
#[inline(always)]
unsafe fn sta_u64(a: [uint32x4_t; 4], k: [uint32x4_t; 2], v: [uint32x4_t; 4]) {
	let at = addrs_w(a, k);
	stj_u64(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u64(a: [uint32x4_t; 4], v: [uint32x4_t; 4]) {
	let at = addrs_w(a, [vdupq_n_u32(u32::MAX); 2]);
	stjf_u64(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u64(v: [uint32x4_t; 4], mut at: impl FnMut(usize) -> *mut u8) {
	let x = words4(v);
	for j in 0..8 {
		(at(j) as *mut u64).write_unaligned((x[8 + j] as u64) << 32 | x[j] as u64);
	}
}
/// Each lane's address of its halves `lo` and `hi`; a lane mask `k` has off, the first on's.
#[inline(always)]
unsafe fn addrs(lo: [uint32x4_t; 2], hi: [uint32x4_t; 2], k: [uint32x4_t; 2]) -> [usize; 8] {
	let (l, h, b) = (words2(lo), words2(hi), bits(&k));
	let f = b.trailing_zeros() as usize % 8;
	core::array::from_fn(|j| {
		let j = if b >> j & 1 != 0 { j } else { f };
		((h[j] as u64) << 32 | l[j] as u64) as usize
	})
}
/// Each lane's address of its 64-bit value `a`'s halves (`addrs`).
#[inline(always)]
unsafe fn addrs_w(a: [uint32x4_t; 4], k: [uint32x4_t; 2]) -> [usize; 8] {
	addrs(lo(a), hi(a), k)
}
#[inline(always)]
unsafe fn bsl_w(k: [uint32x4_t; 2], a: [uint32x4_t; 4], b: [uint32x4_t; 4]) -> [uint32x4_t; 4] {
	core::array::from_fn(|r| vbslq_u32(k[r % 2], a[r], b[r]))
}
/// Each lane's 64-bit values' sum, difference, order and equality, of their halves.
#[inline(always)]
unsafe fn add64(a: [uint32x4_t; 4], b: [uint32x4_t; 4]) -> [uint32x4_t; 4] {
	core::array::from_fn(|r| if r < 2 { vaddq_u32(a[r], b[r]) } else { vadcq_u32(a[r], b[r], vcltq_u32(vaddq_u32(a[r - 2], b[r - 2]), a[r - 2])) })
}
#[inline(always)]
unsafe fn sub64(a: [uint32x4_t; 4], b: [uint32x4_t; 4]) -> [uint32x4_t; 4] {
	core::array::from_fn(|r| if r < 2 { vsubq_u32(a[r], b[r]) } else { vsbcq_u32(a[r], b[r], vcltq_u32(a[r - 2], b[r - 2])) })
}
#[inline(always)]
unsafe fn mul64(a: [uint32x4_t; 4], b: [uint32x4_t; 4]) -> [uint32x4_t; 4] {
	core::array::from_fn(|r| if r < 2 { vmulq_u32(a[r], b[r]) } else { vmlaq_u32(vmlaq_u32(vmulhiq_u32(a[r - 2], b[r - 2]), a[r - 2], b[r]), b[r - 2], a[r]) })
}
#[inline(always)]
unsafe fn shl64(a: [uint32x4_t; 4], c: u32) -> [uint32x4_t; 4] {
	let (c, d) = (vdupq_n_s32((c & 63) as i32), vdupq_n_s32((c & 63) as i32 - 32));
	core::array::from_fn(|r| if r < 2 { vshlq_u32(a[r], c) } else { vorrq_u32(vshlq_u32(a[r], c), vshlq_u32(a[r - 2], d)) })
}
#[inline(always)]
unsafe fn shr64(a: [uint32x4_t; 4], c: u32) -> [uint32x4_t; 4] {
	let (n, u) = (vdupq_n_s32(-((c & 63) as i32)), vdupq_n_s32(32 - (c & 63) as i32));
	core::array::from_fn(|r| if r < 2 { vorrq_u32(vshlq_u32(a[r], n), vshlq_u32(a[r + 2], u)) } else { vshlq_u32(a[r], n) })
}
#[inline(always)]
unsafe fn sar64(a: [uint32x4_t; 4], c: u32) -> [uint32x4_t; 4] {
	let c = c & 63;
	let sr = |x: uint32x4_t, k: i32| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vdupq_n_s32(-k)));
	if c >= 32 {
		return core::array::from_fn(|r| if r < 2 { sr(a[r + 2], c as i32 - 32) } else { sr(a[r], 31) });
	}
	core::array::from_fn(|r| if r < 2 { vorrq_u32(vshlq_u32(a[r], vdupq_n_s32(-(c as i32))), vshlq_u32(a[r + 2], vdupq_n_s32(32 - c as i32))) } else { sr(a[r], c as i32) })
}
#[inline(always)]
unsafe fn shlv64(a: [uint32x4_t; 4], c: [uint32x4_t; 2]) -> [uint32x4_t; 4] {
	core::array::from_fn(|r| {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 2], vdupq_n_u32(63)));
		if r < 2 { vshlq_u32(a[r], c) } else { vorrq_u32(vshlq_u32(a[r], c), vshlq_u32(a[r - 2], vsubq_s32(c, vdupq_n_s32(32)))) }
	})
}
#[inline(always)]
unsafe fn shrv64(a: [uint32x4_t; 4], c: [uint32x4_t; 2]) -> [uint32x4_t; 4] {
	core::array::from_fn(|r| {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 2], vdupq_n_u32(63)));
		if r < 2 { vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + 2], vsubq_s32(vdupq_n_s32(32), c))) } else { vshlq_u32(a[r], vnegq_s32(c)) }
	})
}
#[inline(always)]
unsafe fn sarv64(a: [uint32x4_t; 4], c: [uint32x4_t; 2]) -> [uint32x4_t; 4] {
	let sr = |x: uint32x4_t, k: int32x4_t| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vnegq_s32(k)));
	core::array::from_fn(|r| {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 2], vdupq_n_u32(63)));
		if r < 2 {
			let big = vcgeq_s32(c, vdupq_n_s32(32));
			vbslq_u32(big, sr(a[r + 2], vsubq_s32(c, vdupq_n_s32(32))), vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + 2], vsubq_s32(vdupq_n_s32(32), c))))
		} else {
			sr(a[r], c)
		}
	})
}
/// Each lane's signed 32-bit value as 64 bits.
#[inline(always)]
unsafe fn sx64(a: [uint32x4_t; 2]) -> [uint32x4_t; 4] {
	core::array::from_fn(|r| if r < 2 { a[r] } else { vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(a[r - 2]))) })
}
#[inline(always)]
unsafe fn lt64(a: [uint32x4_t; 4], b: [uint32x4_t; 4]) -> [uint32x4_t; 2] {
	core::array::from_fn(|r| vlt64q_u32(a[r], a[r + 2], b[r], b[r + 2]))
}
#[inline(always)]
unsafe fn lt64s(a: [uint32x4_t; 4], b: [uint32x4_t; 4]) -> [uint32x4_t; 2] {
	core::array::from_fn(|r| vlt64sq_u32(a[r], a[r + 2], b[r], b[r + 2]))
}
#[inline(always)]
unsafe fn ge64(a: [uint32x4_t; 4], b: [uint32x4_t; 4]) -> [uint32x4_t; 2] {
	core::array::from_fn(|r| vmvnq_u32(vlt64q_u32(a[r], a[r + 2], b[r], b[r + 2])))
}
#[inline(always)]
unsafe fn ge64s(a: [uint32x4_t; 4], b: [uint32x4_t; 4]) -> [uint32x4_t; 2] {
	core::array::from_fn(|r| vmvnq_u32(vlt64sq_u32(a[r], a[r + 2], b[r], b[r + 2])))
}
#[inline(always)]
unsafe fn eq64(a: [uint32x4_t; 4], b: [uint32x4_t; 4]) -> [uint32x4_t; 2] {
	core::array::from_fn(|r| veq64q_u32(a[r], a[r + 2], b[r], b[r + 2]))
}
#[inline(always)]
unsafe fn ne64(a: [uint32x4_t; 4], b: [uint32x4_t; 4]) -> [uint32x4_t; 2] {
	core::array::from_fn(|r| vmvnq_u32(veq64q_u32(a[r], a[r + 2], b[r], b[r + 2])))
}
#[inline(always)]
unsafe fn cat_w(a: [uint32x4_t; 2], b: [uint32x4_t; 2]) -> [uint32x4_t; 4] {
	core::array::from_fn(|r| if r < 2 { a[r] } else { b[r - 2] })
}
/// Registers' lanes as words, and words as registers' lanes.
#[inline(always)]
unsafe fn words2(a: [uint32x4_t; 2]) -> [u32; 8] {
    core::mem::transmute::<[uint32x4_t; 2], [u32; 8]>(a)
}
#[inline(always)]
unsafe fn regs2(a: [u32; 8]) -> [uint32x4_t; 2] {
    core::mem::transmute::<[u32; 8], [uint32x4_t; 2]>(a)
}
#[inline(always)]
unsafe fn words4(a: [uint32x4_t; 4]) -> [u32; 16] {
    core::mem::transmute::<[uint32x4_t; 4], [u32; 16]>(a)
}
#[inline(always)]
unsafe fn regs4(a: [u32; 16]) -> [uint32x4_t; 4] {
    core::mem::transmute::<[u32; 16], [uint32x4_t; 4]>(a)
}

/// `wide_lanes_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3sg_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x4 as *const u32).read_unaligned();
    let a1: u64 = (x4.wrapping_add(8u64 as usize) as *const u64).read_unaligned();
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x8, mut x9] = [[Z; 2]; 2];
	let [mut x6, mut x7, mut x11, mut x12] = [[Z; 4]; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
	let t1 = [vdupq_n_u32(a0); 2];
	let t2: [uint32x4_t; 2] = [vcgeq_u32(t0[0], t1[0]), vcgeq_u32(t0[1], t1[1])];
	let t3: [uint32x4_t; 2] = [vandq_u32(live[0], t2[0]), vandq_u32(live[1], t2[1])];
	{
		live = [vbicq_u32(live[0], t3[0]), vbicq_u32(live[1], t3[1])];
	}
	if any(&live) {
		let t4 = (arg0 as *const u8).add(((gid0) as usize) * 8);
		let mut t5: [uint32x4_t; 4];
		if all(&live) {
			let t6 = vld2q_u32((t4 as *const u32).add(0));
			let t7 = vld2q_u32((t4 as *const u32).add(8));
			t5 = [t6.0, t7.0, t6.1, t7.1];
		} else {
			let t8 = vdupq_n_u32(maxv_on(&live, &t0));
			let t9: [uint32x4_t; 2] = [vbslq_u32(live[0], t0[0], t8), vbslq_u32(live[1], t0[1], t8)];
			let mut t10 = [vdupq_n_u32(0); 4];
			let t11 = minv(&t9);
			if t11 == maxv(&t9) {
				let t12 = ((arg0 as *const u8).add(t11 as usize * 8) as *const u64).read_unaligned();
				t10 = [vdupq_n_u32(t12 as u32), vdupq_n_u32(t12 as u32), vdupq_n_u32((t12 >> 32) as u32), vdupq_n_u32((t12 >> 32) as u32)];
			} else {
				{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<0>(t9[0]) as usize * 8) as *const u64).read_unaligned(); t10[0] = vsetq_lane_u32::<0>(v as u32, t10[0]); t10[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t10[2]); }
				{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<1>(t9[0]) as usize * 8) as *const u64).read_unaligned(); t10[0] = vsetq_lane_u32::<1>(v as u32, t10[0]); t10[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t10[2]); }
				{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<2>(t9[0]) as usize * 8) as *const u64).read_unaligned(); t10[0] = vsetq_lane_u32::<2>(v as u32, t10[0]); t10[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t10[2]); }
				{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<3>(t9[0]) as usize * 8) as *const u64).read_unaligned(); t10[0] = vsetq_lane_u32::<3>(v as u32, t10[0]); t10[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t10[2]); }
				{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<0>(t9[1]) as usize * 8) as *const u64).read_unaligned(); t10[1] = vsetq_lane_u32::<0>(v as u32, t10[1]); t10[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t10[3]); }
				{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<1>(t9[1]) as usize * 8) as *const u64).read_unaligned(); t10[1] = vsetq_lane_u32::<1>(v as u32, t10[1]); t10[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t10[3]); }
				{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<2>(t9[1]) as usize * 8) as *const u64).read_unaligned(); t10[1] = vsetq_lane_u32::<2>(v as u32, t10[1]); t10[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t10[3]); }
				{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<3>(t9[1]) as usize * 8) as *const u64).read_unaligned(); t10[1] = vsetq_lane_u32::<3>(v as u32, t10[1]); t10[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t10[3]); }
			}
			t5 = t10;
		}
		x6 = t5;
		let t13 = (arg1 as *const u8).add(((gid0) as usize) * 8);
		let mut t14: [uint32x4_t; 4];
		if all(&live) {
			let t15 = vld2q_u32((t13 as *const u32).add(0));
			let t16 = vld2q_u32((t13 as *const u32).add(8));
			t14 = [t15.0, t16.0, t15.1, t16.1];
		} else {
			let t17 = vdupq_n_u32(maxv_on(&live, &t0));
			let t18: [uint32x4_t; 2] = [vbslq_u32(live[0], t0[0], t17), vbslq_u32(live[1], t0[1], t17)];
			let mut t19 = [vdupq_n_u32(0); 4];
			let t20 = minv(&t18);
			if t20 == maxv(&t18) {
				let t21 = ((arg1 as *const u8).add(t20 as usize * 8) as *const u64).read_unaligned();
				t19 = [vdupq_n_u32(t21 as u32), vdupq_n_u32(t21 as u32), vdupq_n_u32((t21 >> 32) as u32), vdupq_n_u32((t21 >> 32) as u32)];
			} else {
				{ let v = ((arg1 as *const u8).add(vgetq_lane_u32::<0>(t18[0]) as usize * 8) as *const u64).read_unaligned(); t19[0] = vsetq_lane_u32::<0>(v as u32, t19[0]); t19[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t19[2]); }
				{ let v = ((arg1 as *const u8).add(vgetq_lane_u32::<1>(t18[0]) as usize * 8) as *const u64).read_unaligned(); t19[0] = vsetq_lane_u32::<1>(v as u32, t19[0]); t19[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t19[2]); }
				{ let v = ((arg1 as *const u8).add(vgetq_lane_u32::<2>(t18[0]) as usize * 8) as *const u64).read_unaligned(); t19[0] = vsetq_lane_u32::<2>(v as u32, t19[0]); t19[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t19[2]); }
				{ let v = ((arg1 as *const u8).add(vgetq_lane_u32::<3>(t18[0]) as usize * 8) as *const u64).read_unaligned(); t19[0] = vsetq_lane_u32::<3>(v as u32, t19[0]); t19[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t19[2]); }
				{ let v = ((arg1 as *const u8).add(vgetq_lane_u32::<0>(t18[1]) as usize * 8) as *const u64).read_unaligned(); t19[1] = vsetq_lane_u32::<0>(v as u32, t19[1]); t19[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t19[3]); }
				{ let v = ((arg1 as *const u8).add(vgetq_lane_u32::<1>(t18[1]) as usize * 8) as *const u64).read_unaligned(); t19[1] = vsetq_lane_u32::<1>(v as u32, t19[1]); t19[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t19[3]); }
				{ let v = ((arg1 as *const u8).add(vgetq_lane_u32::<2>(t18[1]) as usize * 8) as *const u64).read_unaligned(); t19[1] = vsetq_lane_u32::<2>(v as u32, t19[1]); t19[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t19[3]); }
				{ let v = ((arg1 as *const u8).add(vgetq_lane_u32::<3>(t18[1]) as usize * 8) as *const u64).read_unaligned(); t19[1] = vsetq_lane_u32::<3>(v as u32, t19[1]); t19[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t19[3]); }
			}
			t14 = t19;
		}
		x7 = t14;
		let mut t22: [uint32x4_t; 2];
		if all(&live) {
			let t23 = (arg2 as *const u32).add((gid0) as usize);
			t22 = [vld1q_u32(t23.add(0)), vld1q_u32(t23.add(4))];
		} else {
			let t24 = vdupq_n_u32(maxv_on(&live, &t0));
			let t25: [uint32x4_t; 2] = [vbslq_u32(live[0], t0[0], t24), vbslq_u32(live[1], t0[1], t24)];
			let t26 = arg2 as *const u32;
			let mut t27 = [vdupq_n_u32(0); 2];
			t27[0] = vld1q_lane_u32::<0>(t26.add(vgetq_lane_u32::<0>(t25[0]) as usize), t27[0]);
			t27[0] = vld1q_lane_u32::<1>(t26.add(vgetq_lane_u32::<1>(t25[0]) as usize), t27[0]);
			t27[0] = vld1q_lane_u32::<2>(t26.add(vgetq_lane_u32::<2>(t25[0]) as usize), t27[0]);
			t27[0] = vld1q_lane_u32::<3>(t26.add(vgetq_lane_u32::<3>(t25[0]) as usize), t27[0]);
			t27[1] = vld1q_lane_u32::<0>(t26.add(vgetq_lane_u32::<0>(t25[1]) as usize), t27[1]);
			t27[1] = vld1q_lane_u32::<1>(t26.add(vgetq_lane_u32::<1>(t25[1]) as usize), t27[1]);
			t27[1] = vld1q_lane_u32::<2>(t26.add(vgetq_lane_u32::<2>(t25[1]) as usize), t27[1]);
			t27[1] = vld1q_lane_u32::<3>(t26.add(vgetq_lane_u32::<3>(t25[1]) as usize), t27[1]);
			t22 = t27;
		}
		x8 = t22;
		let t28 = [vdupq_n_u32(63u32); 2];
		x9 = [vandq_u32(x8[0], t28[0]), vandq_u32(x8[1], t28[1])];
		x10 = a0;
		let t29: [uint32x4_t; 2] = [vaddq_u32(x6[0], x7[0]), vaddq_u32(x6[1], x7[1])];
		let t30: [uint32x4_t; 2] = [vcltq_u32(t29[0], x6[0]), vcltq_u32(t29[1], x6[1])];
		let t31: [uint32x4_t; 4] = [t29[0], t29[1], vadcq_u32(x6[2], x7[2], t30[0]), vadcq_u32(x6[3], x7[3], t30[1])];
		let t32 = (arg3 as *const u8).add(((gid0.wrapping_add((0u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t32 as *mut u32).add(0), uint32x4x2_t(t31[0], t31[2]));
			vst2q_u32((t32 as *mut u32).add(8), uint32x4x2_t(t31[1], t31[3]));
		} else {
			let mut t33w = 0u64;
			let t33 = core::hint::black_box(&raw mut t33w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t32 as *mut u64).add(0), t33).write_unaligned(((vgetq_lane_u32::<0>(t31[2]) as u64) << 32 | vgetq_lane_u32::<0>(t31[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t32 as *mut u64).add(1), t33).write_unaligned(((vgetq_lane_u32::<1>(t31[2]) as u64) << 32 | vgetq_lane_u32::<1>(t31[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t32 as *mut u64).add(2), t33).write_unaligned(((vgetq_lane_u32::<2>(t31[2]) as u64) << 32 | vgetq_lane_u32::<2>(t31[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t32 as *mut u64).add(3), t33).write_unaligned(((vgetq_lane_u32::<3>(t31[2]) as u64) << 32 | vgetq_lane_u32::<3>(t31[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t32 as *mut u64).add(4), t33).write_unaligned(((vgetq_lane_u32::<0>(t31[3]) as u64) << 32 | vgetq_lane_u32::<0>(t31[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t32 as *mut u64).add(5), t33).write_unaligned(((vgetq_lane_u32::<1>(t31[3]) as u64) << 32 | vgetq_lane_u32::<1>(t31[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t32 as *mut u64).add(6), t33).write_unaligned(((vgetq_lane_u32::<2>(t31[3]) as u64) << 32 | vgetq_lane_u32::<2>(t31[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t32 as *mut u64).add(7), t33).write_unaligned(((vgetq_lane_u32::<3>(t31[3]) as u64) << 32 | vgetq_lane_u32::<3>(t31[1]) as u64));
		}
		let t34: [uint32x4_t; 2] = [vcltq_u32(x6[0], x7[0]), vcltq_u32(x6[1], x7[1])];
		let t35: [uint32x4_t; 4] = [vsubq_u32(x6[0], x7[0]), vsubq_u32(x6[1], x7[1]), vsbcq_u32(x6[2], x7[2], t34[0]), vsbcq_u32(x6[3], x7[3], t34[1])];
		let t36 = (arg3 as *const u8).add(((gid0.wrapping_add((1u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t36 as *mut u32).add(0), uint32x4x2_t(t35[0], t35[2]));
			vst2q_u32((t36 as *mut u32).add(8), uint32x4x2_t(t35[1], t35[3]));
		} else {
			let mut t37w = 0u64;
			let t37 = core::hint::black_box(&raw mut t37w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t36 as *mut u64).add(0), t37).write_unaligned(((vgetq_lane_u32::<0>(t35[2]) as u64) << 32 | vgetq_lane_u32::<0>(t35[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t36 as *mut u64).add(1), t37).write_unaligned(((vgetq_lane_u32::<1>(t35[2]) as u64) << 32 | vgetq_lane_u32::<1>(t35[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t36 as *mut u64).add(2), t37).write_unaligned(((vgetq_lane_u32::<2>(t35[2]) as u64) << 32 | vgetq_lane_u32::<2>(t35[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t36 as *mut u64).add(3), t37).write_unaligned(((vgetq_lane_u32::<3>(t35[2]) as u64) << 32 | vgetq_lane_u32::<3>(t35[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t36 as *mut u64).add(4), t37).write_unaligned(((vgetq_lane_u32::<0>(t35[3]) as u64) << 32 | vgetq_lane_u32::<0>(t35[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t36 as *mut u64).add(5), t37).write_unaligned(((vgetq_lane_u32::<1>(t35[3]) as u64) << 32 | vgetq_lane_u32::<1>(t35[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t36 as *mut u64).add(6), t37).write_unaligned(((vgetq_lane_u32::<2>(t35[3]) as u64) << 32 | vgetq_lane_u32::<2>(t35[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t36 as *mut u64).add(7), t37).write_unaligned(((vgetq_lane_u32::<3>(t35[3]) as u64) << 32 | vgetq_lane_u32::<3>(t35[1]) as u64));
		}
		let t38: [uint32x4_t; 2] = [x9[0], x9[1]];
		let t39: [uint32x4_t; 2] = [vandq_u32(t38[0], vdupq_n_u32(63)), vandq_u32(t38[1], vdupq_n_u32(63))];
		let t40: [uint32x4_t; 4] = [vshlq_u32(x6[0], vreinterpretq_s32_u32(t39[0])), vshlq_u32(x6[1], vreinterpretq_s32_u32(t39[1])), vorrq_u32(vshlq_u32(x6[2], vreinterpretq_s32_u32(t39[0])), vshlq_u32(x6[0], vsubq_s32(vreinterpretq_s32_u32(t39[0]), vdupq_n_s32(32)))), vorrq_u32(vshlq_u32(x6[3], vreinterpretq_s32_u32(t39[1])), vshlq_u32(x6[1], vsubq_s32(vreinterpretq_s32_u32(t39[1]), vdupq_n_s32(32))))];
		let t41 = (arg3 as *const u8).add(((gid0.wrapping_add((2u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t41 as *mut u32).add(0), uint32x4x2_t(t40[0], t40[2]));
			vst2q_u32((t41 as *mut u32).add(8), uint32x4x2_t(t40[1], t40[3]));
		} else {
			let mut t42w = 0u64;
			let t42 = core::hint::black_box(&raw mut t42w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t41 as *mut u64).add(0), t42).write_unaligned(((vgetq_lane_u32::<0>(t40[2]) as u64) << 32 | vgetq_lane_u32::<0>(t40[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t41 as *mut u64).add(1), t42).write_unaligned(((vgetq_lane_u32::<1>(t40[2]) as u64) << 32 | vgetq_lane_u32::<1>(t40[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t41 as *mut u64).add(2), t42).write_unaligned(((vgetq_lane_u32::<2>(t40[2]) as u64) << 32 | vgetq_lane_u32::<2>(t40[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t41 as *mut u64).add(3), t42).write_unaligned(((vgetq_lane_u32::<3>(t40[2]) as u64) << 32 | vgetq_lane_u32::<3>(t40[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t41 as *mut u64).add(4), t42).write_unaligned(((vgetq_lane_u32::<0>(t40[3]) as u64) << 32 | vgetq_lane_u32::<0>(t40[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t41 as *mut u64).add(5), t42).write_unaligned(((vgetq_lane_u32::<1>(t40[3]) as u64) << 32 | vgetq_lane_u32::<1>(t40[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t41 as *mut u64).add(6), t42).write_unaligned(((vgetq_lane_u32::<2>(t40[3]) as u64) << 32 | vgetq_lane_u32::<2>(t40[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t41 as *mut u64).add(7), t42).write_unaligned(((vgetq_lane_u32::<3>(t40[3]) as u64) << 32 | vgetq_lane_u32::<3>(t40[1]) as u64));
		}
		let t43: [uint32x4_t; 2] = [x9[0], x9[1]];
		let t44: [uint32x4_t; 2] = [vandq_u32(t43[0], vdupq_n_u32(63)), vandq_u32(t43[1], vdupq_n_u32(63))];
		let t45: [uint32x4_t; 4] = [vorrq_u32(vshlq_u32(x6[0], vnegq_s32(vreinterpretq_s32_u32(t44[0]))), vshlq_u32(x6[2], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t44[0])))), vorrq_u32(vshlq_u32(x6[1], vnegq_s32(vreinterpretq_s32_u32(t44[1]))), vshlq_u32(x6[3], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t44[1])))), vshlq_u32(x6[2], vnegq_s32(vreinterpretq_s32_u32(t44[0]))), vshlq_u32(x6[3], vnegq_s32(vreinterpretq_s32_u32(t44[1])))];
		let t46 = (arg3 as *const u8).add(((gid0.wrapping_add((3u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t46 as *mut u32).add(0), uint32x4x2_t(t45[0], t45[2]));
			vst2q_u32((t46 as *mut u32).add(8), uint32x4x2_t(t45[1], t45[3]));
		} else {
			let mut t47w = 0u64;
			let t47 = core::hint::black_box(&raw mut t47w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t46 as *mut u64).add(0), t47).write_unaligned(((vgetq_lane_u32::<0>(t45[2]) as u64) << 32 | vgetq_lane_u32::<0>(t45[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t46 as *mut u64).add(1), t47).write_unaligned(((vgetq_lane_u32::<1>(t45[2]) as u64) << 32 | vgetq_lane_u32::<1>(t45[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t46 as *mut u64).add(2), t47).write_unaligned(((vgetq_lane_u32::<2>(t45[2]) as u64) << 32 | vgetq_lane_u32::<2>(t45[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t46 as *mut u64).add(3), t47).write_unaligned(((vgetq_lane_u32::<3>(t45[2]) as u64) << 32 | vgetq_lane_u32::<3>(t45[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t46 as *mut u64).add(4), t47).write_unaligned(((vgetq_lane_u32::<0>(t45[3]) as u64) << 32 | vgetq_lane_u32::<0>(t45[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t46 as *mut u64).add(5), t47).write_unaligned(((vgetq_lane_u32::<1>(t45[3]) as u64) << 32 | vgetq_lane_u32::<1>(t45[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t46 as *mut u64).add(6), t47).write_unaligned(((vgetq_lane_u32::<2>(t45[3]) as u64) << 32 | vgetq_lane_u32::<2>(t45[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t46 as *mut u64).add(7), t47).write_unaligned(((vgetq_lane_u32::<3>(t45[3]) as u64) << 32 | vgetq_lane_u32::<3>(t45[1]) as u64));
		}
		let t48: [uint32x4_t; 2] = [x9[0], x9[1]];
		let t49: [uint32x4_t; 2] = [vandq_u32(t48[0], vdupq_n_u32(63)), vandq_u32(t48[1], vdupq_n_u32(63))];
		let t50: [uint32x4_t; 2] = [vcgeq_s32(vreinterpretq_s32_u32(t49[0]), vdupq_n_s32(32)), vcgeq_s32(vreinterpretq_s32_u32(t49[1]), vdupq_n_s32(32))];
		let t51: [uint32x4_t; 4] = [vbslq_u32(t50[0], vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x6[2]), vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t49[0])))), vorrq_u32(vshlq_u32(x6[0], vnegq_s32(vreinterpretq_s32_u32(t49[0]))), vshlq_u32(x6[2], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t49[0]))))), vbslq_u32(t50[1], vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x6[3]), vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t49[1])))), vorrq_u32(vshlq_u32(x6[1], vnegq_s32(vreinterpretq_s32_u32(t49[1]))), vshlq_u32(x6[3], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t49[1]))))), vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x6[2]), vnegq_s32(vreinterpretq_s32_u32(t49[0])))), vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x6[3]), vnegq_s32(vreinterpretq_s32_u32(t49[1]))))];
		let t52 = (arg3 as *const u8).add(((gid0.wrapping_add((4u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t52 as *mut u32).add(0), uint32x4x2_t(t51[0], t51[2]));
			vst2q_u32((t52 as *mut u32).add(8), uint32x4x2_t(t51[1], t51[3]));
		} else {
			let mut t53w = 0u64;
			let t53 = core::hint::black_box(&raw mut t53w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t52 as *mut u64).add(0), t53).write_unaligned(((vgetq_lane_u32::<0>(t51[2]) as u64) << 32 | vgetq_lane_u32::<0>(t51[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t52 as *mut u64).add(1), t53).write_unaligned(((vgetq_lane_u32::<1>(t51[2]) as u64) << 32 | vgetq_lane_u32::<1>(t51[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t52 as *mut u64).add(2), t53).write_unaligned(((vgetq_lane_u32::<2>(t51[2]) as u64) << 32 | vgetq_lane_u32::<2>(t51[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t52 as *mut u64).add(3), t53).write_unaligned(((vgetq_lane_u32::<3>(t51[2]) as u64) << 32 | vgetq_lane_u32::<3>(t51[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t52 as *mut u64).add(4), t53).write_unaligned(((vgetq_lane_u32::<0>(t51[3]) as u64) << 32 | vgetq_lane_u32::<0>(t51[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t52 as *mut u64).add(5), t53).write_unaligned(((vgetq_lane_u32::<1>(t51[3]) as u64) << 32 | vgetq_lane_u32::<1>(t51[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t52 as *mut u64).add(6), t53).write_unaligned(((vgetq_lane_u32::<2>(t51[3]) as u64) << 32 | vgetq_lane_u32::<2>(t51[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t52 as *mut u64).add(7), t53).write_unaligned(((vgetq_lane_u32::<3>(t51[3]) as u64) << 32 | vgetq_lane_u32::<3>(t51[1]) as u64));
		}
		let t54: [uint32x4_t; 4] = [vshlq_n_u32::<13>(x6[0]), vshlq_n_u32::<13>(x6[1]), vorrq_u32(vshlq_n_u32::<13>(x6[2]), vshrq_n_u32::<19>(x6[0])), vorrq_u32(vshlq_n_u32::<13>(x6[3]), vshrq_n_u32::<19>(x6[1]))];
		let t55: [uint32x4_t; 2] = [vshrq_n_u32::<19>(x7[2]), vshrq_n_u32::<19>(x7[3])];
		let t56: [uint32x4_t; 4] = [vorrq_u32(t54[0], t55[0]), vorrq_u32(t54[1], t55[1]), t54[2], t54[3]];
		let t57 = (arg3 as *const u8).add(((gid0.wrapping_add((5u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t57 as *mut u32).add(0), uint32x4x2_t(t56[0], t56[2]));
			vst2q_u32((t57 as *mut u32).add(8), uint32x4x2_t(t56[1], t56[3]));
		} else {
			let mut t58w = 0u64;
			let t58 = core::hint::black_box(&raw mut t58w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t57 as *mut u64).add(0), t58).write_unaligned(((vgetq_lane_u32::<0>(t56[2]) as u64) << 32 | vgetq_lane_u32::<0>(t56[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t57 as *mut u64).add(1), t58).write_unaligned(((vgetq_lane_u32::<1>(t56[2]) as u64) << 32 | vgetq_lane_u32::<1>(t56[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t57 as *mut u64).add(2), t58).write_unaligned(((vgetq_lane_u32::<2>(t56[2]) as u64) << 32 | vgetq_lane_u32::<2>(t56[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t57 as *mut u64).add(3), t58).write_unaligned(((vgetq_lane_u32::<3>(t56[2]) as u64) << 32 | vgetq_lane_u32::<3>(t56[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t57 as *mut u64).add(4), t58).write_unaligned(((vgetq_lane_u32::<0>(t56[3]) as u64) << 32 | vgetq_lane_u32::<0>(t56[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t57 as *mut u64).add(5), t58).write_unaligned(((vgetq_lane_u32::<1>(t56[3]) as u64) << 32 | vgetq_lane_u32::<1>(t56[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t57 as *mut u64).add(6), t58).write_unaligned(((vgetq_lane_u32::<2>(t56[3]) as u64) << 32 | vgetq_lane_u32::<2>(t56[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t57 as *mut u64).add(7), t58).write_unaligned(((vgetq_lane_u32::<3>(t56[3]) as u64) << 32 | vgetq_lane_u32::<3>(t56[1]) as u64));
		}
		let t59 = [vdupq_n_u32(0), vdupq_n_u32(0), vshlq_n_u32::<8>(x6[0]), vshlq_n_u32::<8>(x6[1])];
		let t60 = (arg3 as *const u8).add(((gid0.wrapping_add((6u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t60 as *mut u32).add(0), uint32x4x2_t(t59[0], t59[2]));
			vst2q_u32((t60 as *mut u32).add(8), uint32x4x2_t(t59[1], t59[3]));
		} else {
			let mut t61w = 0u64;
			let t61 = core::hint::black_box(&raw mut t61w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t60 as *mut u64).add(0), t61).write_unaligned(((vgetq_lane_u32::<0>(t59[2]) as u64) << 32 | vgetq_lane_u32::<0>(t59[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t60 as *mut u64).add(1), t61).write_unaligned(((vgetq_lane_u32::<1>(t59[2]) as u64) << 32 | vgetq_lane_u32::<1>(t59[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t60 as *mut u64).add(2), t61).write_unaligned(((vgetq_lane_u32::<2>(t59[2]) as u64) << 32 | vgetq_lane_u32::<2>(t59[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t60 as *mut u64).add(3), t61).write_unaligned(((vgetq_lane_u32::<3>(t59[2]) as u64) << 32 | vgetq_lane_u32::<3>(t59[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t60 as *mut u64).add(4), t61).write_unaligned(((vgetq_lane_u32::<0>(t59[3]) as u64) << 32 | vgetq_lane_u32::<0>(t59[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t60 as *mut u64).add(5), t61).write_unaligned(((vgetq_lane_u32::<1>(t59[3]) as u64) << 32 | vgetq_lane_u32::<1>(t59[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t60 as *mut u64).add(6), t61).write_unaligned(((vgetq_lane_u32::<2>(t59[3]) as u64) << 32 | vgetq_lane_u32::<2>(t59[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t60 as *mut u64).add(7), t61).write_unaligned(((vgetq_lane_u32::<3>(t59[3]) as u64) << 32 | vgetq_lane_u32::<3>(t59[1]) as u64));
		}
		let t62: [uint32x4_t; 2] = [vshrq_n_u32::<3>(x6[2]), vshrq_n_u32::<3>(x6[3])];
		let t63: [uint32x4_t; 4] = [t62[0], t62[1], vdupq_n_u32(0), vdupq_n_u32(0)];
		let t64 = (arg3 as *const u8).add(((gid0.wrapping_add((7u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t64 as *mut u32).add(0), uint32x4x2_t(t63[0], t63[2]));
			vst2q_u32((t64 as *mut u32).add(8), uint32x4x2_t(t63[1], t63[3]));
		} else {
			let mut t65w = 0u64;
			let t65 = core::hint::black_box(&raw mut t65w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t64 as *mut u64).add(0), t65).write_unaligned(((vgetq_lane_u32::<0>(t63[2]) as u64) << 32 | vgetq_lane_u32::<0>(t63[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t64 as *mut u64).add(1), t65).write_unaligned(((vgetq_lane_u32::<1>(t63[2]) as u64) << 32 | vgetq_lane_u32::<1>(t63[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t64 as *mut u64).add(2), t65).write_unaligned(((vgetq_lane_u32::<2>(t63[2]) as u64) << 32 | vgetq_lane_u32::<2>(t63[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t64 as *mut u64).add(3), t65).write_unaligned(((vgetq_lane_u32::<3>(t63[2]) as u64) << 32 | vgetq_lane_u32::<3>(t63[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t64 as *mut u64).add(4), t65).write_unaligned(((vgetq_lane_u32::<0>(t63[3]) as u64) << 32 | vgetq_lane_u32::<0>(t63[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t64 as *mut u64).add(5), t65).write_unaligned(((vgetq_lane_u32::<1>(t63[3]) as u64) << 32 | vgetq_lane_u32::<1>(t63[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t64 as *mut u64).add(6), t65).write_unaligned(((vgetq_lane_u32::<2>(t63[3]) as u64) << 32 | vgetq_lane_u32::<2>(t63[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t64 as *mut u64).add(7), t65).write_unaligned(((vgetq_lane_u32::<3>(t63[3]) as u64) << 32 | vgetq_lane_u32::<3>(t63[1]) as u64));
		}
		let t66 = vdupq_n_s32(((((40i64) as u32)) & 63) as i32);
		let t67: [uint32x4_t; 2] = [vcgeq_s32(t66, vdupq_n_s32(32)), vcgeq_s32(t66, vdupq_n_s32(32))];
		let t68: [uint32x4_t; 4] = [vbslq_u32(t67[0], vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x6[2]), vsubq_s32(vdupq_n_s32(32), t66))), vorrq_u32(vshlq_u32(x6[0], vnegq_s32(t66)), vshlq_u32(x6[2], vsubq_s32(vdupq_n_s32(32), t66)))), vbslq_u32(t67[1], vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x6[3]), vsubq_s32(vdupq_n_s32(32), t66))), vorrq_u32(vshlq_u32(x6[1], vnegq_s32(t66)), vshlq_u32(x6[3], vsubq_s32(vdupq_n_s32(32), t66)))), vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x6[2]), vnegq_s32(t66))), vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x6[3]), vnegq_s32(t66)))];
		let t69 = (arg3 as *const u8).add(((gid0.wrapping_add((8u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t69 as *mut u32).add(0), uint32x4x2_t(t68[0], t68[2]));
			vst2q_u32((t69 as *mut u32).add(8), uint32x4x2_t(t68[1], t68[3]));
		} else {
			let mut t6w = 0u64;
			let t6 = core::hint::black_box(&raw mut t6w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t69 as *mut u64).add(0), t6).write_unaligned(((vgetq_lane_u32::<0>(t68[2]) as u64) << 32 | vgetq_lane_u32::<0>(t68[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t69 as *mut u64).add(1), t6).write_unaligned(((vgetq_lane_u32::<1>(t68[2]) as u64) << 32 | vgetq_lane_u32::<1>(t68[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t69 as *mut u64).add(2), t6).write_unaligned(((vgetq_lane_u32::<2>(t68[2]) as u64) << 32 | vgetq_lane_u32::<2>(t68[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t69 as *mut u64).add(3), t6).write_unaligned(((vgetq_lane_u32::<3>(t68[2]) as u64) << 32 | vgetq_lane_u32::<3>(t68[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t69 as *mut u64).add(4), t6).write_unaligned(((vgetq_lane_u32::<0>(t68[3]) as u64) << 32 | vgetq_lane_u32::<0>(t68[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t69 as *mut u64).add(5), t6).write_unaligned(((vgetq_lane_u32::<1>(t68[3]) as u64) << 32 | vgetq_lane_u32::<1>(t68[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t69 as *mut u64).add(6), t6).write_unaligned(((vgetq_lane_u32::<2>(t68[3]) as u64) << 32 | vgetq_lane_u32::<2>(t68[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t69 as *mut u64).add(7), t6).write_unaligned(((vgetq_lane_u32::<3>(t68[3]) as u64) << 32 | vgetq_lane_u32::<3>(t68[1]) as u64));
		}
		let t7: [uint32x4_t; 2] = [vmulhiq_u32(x6[0], x7[0]), vmulhiq_u32(x6[1], x7[1])];
		let t70: [uint32x4_t; 4] = [vmulq_u32(x6[0], x7[0]), vmulq_u32(x6[1], x7[1]), vmlaq_u32(vmlaq_u32(t7[0], x6[0], x7[2]), x7[0], x6[2]), vmlaq_u32(vmlaq_u32(t7[1], x6[1], x7[3]), x7[1], x6[3])];
		let t71 = (arg3 as *const u8).add(((gid0.wrapping_add((9u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t71 as *mut u32).add(0), uint32x4x2_t(t70[0], t70[2]));
			vst2q_u32((t71 as *mut u32).add(8), uint32x4x2_t(t70[1], t70[3]));
		} else {
			let mut t72w = 0u64;
			let t72 = core::hint::black_box(&raw mut t72w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t71 as *mut u64).add(0), t72).write_unaligned(((vgetq_lane_u32::<0>(t70[2]) as u64) << 32 | vgetq_lane_u32::<0>(t70[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t71 as *mut u64).add(1), t72).write_unaligned(((vgetq_lane_u32::<1>(t70[2]) as u64) << 32 | vgetq_lane_u32::<1>(t70[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t71 as *mut u64).add(2), t72).write_unaligned(((vgetq_lane_u32::<2>(t70[2]) as u64) << 32 | vgetq_lane_u32::<2>(t70[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t71 as *mut u64).add(3), t72).write_unaligned(((vgetq_lane_u32::<3>(t70[2]) as u64) << 32 | vgetq_lane_u32::<3>(t70[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t71 as *mut u64).add(4), t72).write_unaligned(((vgetq_lane_u32::<0>(t70[3]) as u64) << 32 | vgetq_lane_u32::<0>(t70[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t71 as *mut u64).add(5), t72).write_unaligned(((vgetq_lane_u32::<1>(t70[3]) as u64) << 32 | vgetq_lane_u32::<1>(t70[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t71 as *mut u64).add(6), t72).write_unaligned(((vgetq_lane_u32::<2>(t70[3]) as u64) << 32 | vgetq_lane_u32::<2>(t70[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t71 as *mut u64).add(7), t72).write_unaligned(((vgetq_lane_u32::<3>(t70[3]) as u64) << 32 | vgetq_lane_u32::<3>(t70[1]) as u64));
		}
		let t73 = [vdupq_n_u32(0u32); 2];
		let t74: [uint32x4_t; 2] = [veq64q_u32(x7[0], x7[2], t73[0], vdupq_n_u32(0)), veq64q_u32(x7[1], x7[3], t73[1], vdupq_n_u32(0))];
		let t75: [uint32x4_t; 2] = [vmvnq_u32(t74[0]), vmvnq_u32(t74[1])];
		let mut t76 = [vdupq_n_u32(0); 4];
		let t77: [uint32x4_t; 2] = [vandq_u32(live[0], t75[0]), vandq_u32(live[1], t75[1])];
		let t78: [uint32x4_t; 2] = [vbicq_u32(live[0], t75[0]), vbicq_u32(live[1], t75[1])];
		{
			let (mut t79xl, mut t79xh, mut t79yl, mut t79yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
			vst1q_u32(t79xl.as_mut_ptr().add(0), x6[0]); vst1q_u32(t79xh.as_mut_ptr().add(0), x6[2]); vst1q_u32(t79yl.as_mut_ptr().add(0), x7[0]); vst1q_u32(t79yh.as_mut_ptr().add(0), x7[2]);
			vst1q_u32(t79xl.as_mut_ptr().add(4), x6[1]); vst1q_u32(t79xh.as_mut_ptr().add(4), x6[3]); vst1q_u32(t79yl.as_mut_ptr().add(4), x7[1]); vst1q_u32(t79yh.as_mut_ptr().add(4), x7[3]);
			for j in 0..8 { let q = (((t79xh[j] as u64) << 32 | t79xl[j] as u64) as u64).checked_div(((t79yh[j] as u64) << 32 | t79yl[j] as u64) as u64).unwrap_or(0) as u64; t79xl[j] = q as u32; t79xh[j] = (q >> 32) as u32; }
			let t80: [uint32x4_t; 4] = [vld1q_u32(t79xl.as_ptr().add(0)), vld1q_u32(t79xl.as_ptr().add(4)), vld1q_u32(t79xh.as_ptr().add(0)), vld1q_u32(t79xh.as_ptr().add(4))];
			t76 = [vbslq_u32(t77[0], t80[0], t76[0]), vbslq_u32(t77[1], t80[1], t76[1]), vbslq_u32(t77[0], t80[2], t76[2]), vbslq_u32(t77[1], t80[3], t76[3])];
		}
		{
			let t81 = [vdupq_n_u32(7u32); 2];
			let t82: [uint32x4_t; 4] = [t81[0], t81[1], vdupq_n_u32(0), vdupq_n_u32(0)];
			t76 = [vbslq_u32(t78[0], t82[0], t76[0]), vbslq_u32(t78[1], t82[1], t76[1]), vbslq_u32(t78[0], t82[2], t76[2]), vbslq_u32(t78[1], t82[3], t76[3])];
		}
		let t83 = (arg3 as *const u8).add(((gid0.wrapping_add((10u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t83 as *mut u32).add(0), uint32x4x2_t(t76[0], t76[2]));
			vst2q_u32((t83 as *mut u32).add(8), uint32x4x2_t(t76[1], t76[3]));
		} else {
			let mut t84w = 0u64;
			let t84 = core::hint::black_box(&raw mut t84w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t83 as *mut u64).add(0), t84).write_unaligned(((vgetq_lane_u32::<0>(t76[2]) as u64) << 32 | vgetq_lane_u32::<0>(t76[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t83 as *mut u64).add(1), t84).write_unaligned(((vgetq_lane_u32::<1>(t76[2]) as u64) << 32 | vgetq_lane_u32::<1>(t76[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t83 as *mut u64).add(2), t84).write_unaligned(((vgetq_lane_u32::<2>(t76[2]) as u64) << 32 | vgetq_lane_u32::<2>(t76[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t83 as *mut u64).add(3), t84).write_unaligned(((vgetq_lane_u32::<3>(t76[2]) as u64) << 32 | vgetq_lane_u32::<3>(t76[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t83 as *mut u64).add(4), t84).write_unaligned(((vgetq_lane_u32::<0>(t76[3]) as u64) << 32 | vgetq_lane_u32::<0>(t76[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t83 as *mut u64).add(5), t84).write_unaligned(((vgetq_lane_u32::<1>(t76[3]) as u64) << 32 | vgetq_lane_u32::<1>(t76[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t83 as *mut u64).add(6), t84).write_unaligned(((vgetq_lane_u32::<2>(t76[3]) as u64) << 32 | vgetq_lane_u32::<2>(t76[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t83 as *mut u64).add(7), t84).write_unaligned(((vgetq_lane_u32::<3>(t76[3]) as u64) << 32 | vgetq_lane_u32::<3>(t76[1]) as u64));
		}
		let t85: [uint32x4_t; 2] = [vlt64q_u32(x6[0], x6[2], x7[0], x7[2]), vlt64q_u32(x6[1], x6[3], x7[1], x7[3])];
		let t86: [uint32x4_t; 2] = [vshrq_n_u32::<31>(t85[0]), vshrq_n_u32::<31>(t85[1])];
		let t87: [uint32x4_t; 2] = [vlt64q_u32(x7[0], x7[2], x6[0], x6[2]), vlt64q_u32(x7[1], x7[3], x6[1], x6[3])];
		let t88: [uint32x4_t; 2] = [vmvnq_u32(t87[0]), vmvnq_u32(t87[1])];
		let t89: [uint32x4_t; 2] = [vshrq_n_u32::<31>(t88[0]), vshrq_n_u32::<31>(t88[1])];
		let t90: [uint32x4_t; 4] = [vshlq_n_u32::<1>(t89[0]), vshlq_n_u32::<1>(t89[1]), vshrq_n_u32::<31>(t89[0]), vshrq_n_u32::<31>(t89[1])];
		let t91: [uint32x4_t; 4] = [vorrq_u32(t86[0], t90[0]), vorrq_u32(t86[1], t90[1]), t90[2], t90[3]];
		let t92: [uint32x4_t; 2] = [veq64q_u32(x6[0], x6[2], x7[0], x7[2]), veq64q_u32(x6[1], x6[3], x7[1], x7[3])];
		let t93: [uint32x4_t; 2] = [vshrq_n_u32::<31>(t92[0]), vshrq_n_u32::<31>(t92[1])];
		let t94: [uint32x4_t; 4] = [vshlq_n_u32::<2>(t93[0]), vshlq_n_u32::<2>(t93[1]), vshrq_n_u32::<30>(t93[0]), vshrq_n_u32::<30>(t93[1])];
		let t95: [uint32x4_t; 4] = [vorrq_u32(t91[0], t94[0]), vorrq_u32(t91[1], t94[1]), vorrq_u32(t91[2], t94[2]), vorrq_u32(t91[3], t94[3])];
		let t96: [uint32x4_t; 2] = [veq64q_u32(x6[0], x6[2], x7[0], x7[2]), veq64q_u32(x6[1], x6[3], x7[1], x7[3])];
		let t97: [uint32x4_t; 2] = [vmvnq_u32(t96[0]), vmvnq_u32(t96[1])];
		let t98: [uint32x4_t; 2] = [vshrq_n_u32::<31>(t97[0]), vshrq_n_u32::<31>(t97[1])];
		let t99: [uint32x4_t; 4] = [vshlq_n_u32::<3>(t98[0]), vshlq_n_u32::<3>(t98[1]), vshrq_n_u32::<29>(t98[0]), vshrq_n_u32::<29>(t98[1])];
		let t100: [uint32x4_t; 4] = [vorrq_u32(t95[0], t99[0]), vorrq_u32(t95[1], t99[1]), vorrq_u32(t95[2], t99[2]), vorrq_u32(t95[3], t99[3])];
		let t101: [uint32x4_t; 2] = [vlt64sq_u32(x6[0], x6[2], x7[0], x7[2]), vlt64sq_u32(x6[1], x6[3], x7[1], x7[3])];
		let t102: [uint32x4_t; 2] = [vshrq_n_u32::<31>(t101[0]), vshrq_n_u32::<31>(t101[1])];
		let t103: [uint32x4_t; 4] = [vshlq_n_u32::<4>(t102[0]), vshlq_n_u32::<4>(t102[1]), vshrq_n_u32::<28>(t102[0]), vshrq_n_u32::<28>(t102[1])];
		let t104: [uint32x4_t; 4] = [vorrq_u32(t100[0], t103[0]), vorrq_u32(t100[1], t103[1]), vorrq_u32(t100[2], t103[2]), vorrq_u32(t100[3], t103[3])];
		let t105: [uint32x4_t; 2] = [vlt64sq_u32(x6[0], x6[2], x7[0], x7[2]), vlt64sq_u32(x6[1], x6[3], x7[1], x7[3])];
		let t106: [uint32x4_t; 2] = [vmvnq_u32(t105[0]), vmvnq_u32(t105[1])];
		let t107: [uint32x4_t; 2] = [vshrq_n_u32::<31>(t106[0]), vshrq_n_u32::<31>(t106[1])];
		let t108: [uint32x4_t; 4] = [vshlq_n_u32::<5>(t107[0]), vshlq_n_u32::<5>(t107[1]), vshrq_n_u32::<27>(t107[0]), vshrq_n_u32::<27>(t107[1])];
		let t109: [uint32x4_t; 4] = [vorrq_u32(t104[0], t108[0]), vorrq_u32(t104[1], t108[1]), vorrq_u32(t104[2], t108[2]), vorrq_u32(t104[3], t108[3])];
		let t110: [uint32x4_t; 2] = [vlt64q_u32(x7[0], x7[2], x6[0], x6[2]), vlt64q_u32(x7[1], x7[3], x6[1], x6[3])];
		let t111: [uint32x4_t; 2] = [vshrq_n_u32::<31>(t110[0]), vshrq_n_u32::<31>(t110[1])];
		let t112: [uint32x4_t; 4] = [vshlq_n_u32::<6>(t111[0]), vshlq_n_u32::<6>(t111[1]), vshrq_n_u32::<26>(t111[0]), vshrq_n_u32::<26>(t111[1])];
		let t113: [uint32x4_t; 4] = [vorrq_u32(t109[0], t112[0]), vorrq_u32(t109[1], t112[1]), vorrq_u32(t109[2], t112[2]), vorrq_u32(t109[3], t112[3])];
		let t114 = (arg3 as *const u8).add(((gid0.wrapping_add((11u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t114 as *mut u32).add(0), uint32x4x2_t(t113[0], t113[2]));
			vst2q_u32((t114 as *mut u32).add(8), uint32x4x2_t(t113[1], t113[3]));
		} else {
			let mut t115w = 0u64;
			let t115 = core::hint::black_box(&raw mut t115w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t114 as *mut u64).add(0), t115).write_unaligned(((vgetq_lane_u32::<0>(t113[2]) as u64) << 32 | vgetq_lane_u32::<0>(t113[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t114 as *mut u64).add(1), t115).write_unaligned(((vgetq_lane_u32::<1>(t113[2]) as u64) << 32 | vgetq_lane_u32::<1>(t113[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t114 as *mut u64).add(2), t115).write_unaligned(((vgetq_lane_u32::<2>(t113[2]) as u64) << 32 | vgetq_lane_u32::<2>(t113[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t114 as *mut u64).add(3), t115).write_unaligned(((vgetq_lane_u32::<3>(t113[2]) as u64) << 32 | vgetq_lane_u32::<3>(t113[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t114 as *mut u64).add(4), t115).write_unaligned(((vgetq_lane_u32::<0>(t113[3]) as u64) << 32 | vgetq_lane_u32::<0>(t113[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t114 as *mut u64).add(5), t115).write_unaligned(((vgetq_lane_u32::<1>(t113[3]) as u64) << 32 | vgetq_lane_u32::<1>(t113[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t114 as *mut u64).add(6), t115).write_unaligned(((vgetq_lane_u32::<2>(t113[3]) as u64) << 32 | vgetq_lane_u32::<2>(t113[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t114 as *mut u64).add(7), t115).write_unaligned(((vgetq_lane_u32::<3>(t113[3]) as u64) << 32 | vgetq_lane_u32::<3>(t113[1]) as u64));
		}
		let t116: [uint32x4_t; 2] = [vaddq_u32(x8[0], x6[0]), vaddq_u32(x8[1], x6[1])];
		let t117: [uint32x4_t; 2] = [vcltq_u32(t116[0], x8[0]), vcltq_u32(t116[1], x8[1])];
		let t118: [uint32x4_t; 4] = [t116[0], t116[1], vadcq_u32(vdupq_n_u32(0), x6[2], t117[0]), vadcq_u32(vdupq_n_u32(0), x6[3], t117[1])];
		let t119 = (arg3 as *const u8).add(((gid0.wrapping_add((12u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t119 as *mut u32).add(0), uint32x4x2_t(t118[0], t118[2]));
			vst2q_u32((t119 as *mut u32).add(8), uint32x4x2_t(t118[1], t118[3]));
		} else {
			let mut t120w = 0u64;
			let t120 = core::hint::black_box(&raw mut t120w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t119 as *mut u64).add(0), t120).write_unaligned(((vgetq_lane_u32::<0>(t118[2]) as u64) << 32 | vgetq_lane_u32::<0>(t118[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t119 as *mut u64).add(1), t120).write_unaligned(((vgetq_lane_u32::<1>(t118[2]) as u64) << 32 | vgetq_lane_u32::<1>(t118[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t119 as *mut u64).add(2), t120).write_unaligned(((vgetq_lane_u32::<2>(t118[2]) as u64) << 32 | vgetq_lane_u32::<2>(t118[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t119 as *mut u64).add(3), t120).write_unaligned(((vgetq_lane_u32::<3>(t118[2]) as u64) << 32 | vgetq_lane_u32::<3>(t118[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t119 as *mut u64).add(4), t120).write_unaligned(((vgetq_lane_u32::<0>(t118[3]) as u64) << 32 | vgetq_lane_u32::<0>(t118[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t119 as *mut u64).add(5), t120).write_unaligned(((vgetq_lane_u32::<1>(t118[3]) as u64) << 32 | vgetq_lane_u32::<1>(t118[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t119 as *mut u64).add(6), t120).write_unaligned(((vgetq_lane_u32::<2>(t118[3]) as u64) << 32 | vgetq_lane_u32::<2>(t118[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t119 as *mut u64).add(7), t120).write_unaligned(((vgetq_lane_u32::<3>(t118[3]) as u64) << 32 | vgetq_lane_u32::<3>(t118[1]) as u64));
		}
		let t121: [uint32x4_t; 2] = [vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x8[0]))), vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x8[1])))];
		let t122: [uint32x4_t; 4] = [x8[0], x8[1], t121[0], t121[1]];
		let t123 = (arg3 as *const u8).add(((gid0.wrapping_add((13u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t123 as *mut u32).add(0), uint32x4x2_t(t122[0], t122[2]));
			vst2q_u32((t123 as *mut u32).add(8), uint32x4x2_t(t122[1], t122[3]));
		} else {
			let mut t124w = 0u64;
			let t124 = core::hint::black_box(&raw mut t124w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t123 as *mut u64).add(0), t124).write_unaligned(((vgetq_lane_u32::<0>(t122[2]) as u64) << 32 | vgetq_lane_u32::<0>(t122[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t123 as *mut u64).add(1), t124).write_unaligned(((vgetq_lane_u32::<1>(t122[2]) as u64) << 32 | vgetq_lane_u32::<1>(t122[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t123 as *mut u64).add(2), t124).write_unaligned(((vgetq_lane_u32::<2>(t122[2]) as u64) << 32 | vgetq_lane_u32::<2>(t122[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t123 as *mut u64).add(3), t124).write_unaligned(((vgetq_lane_u32::<3>(t122[2]) as u64) << 32 | vgetq_lane_u32::<3>(t122[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t123 as *mut u64).add(4), t124).write_unaligned(((vgetq_lane_u32::<0>(t122[3]) as u64) << 32 | vgetq_lane_u32::<0>(t122[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t123 as *mut u64).add(5), t124).write_unaligned(((vgetq_lane_u32::<1>(t122[3]) as u64) << 32 | vgetq_lane_u32::<1>(t122[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t123 as *mut u64).add(6), t124).write_unaligned(((vgetq_lane_u32::<2>(t122[3]) as u64) << 32 | vgetq_lane_u32::<2>(t122[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t123 as *mut u64).add(7), t124).write_unaligned(((vgetq_lane_u32::<3>(t122[3]) as u64) << 32 | vgetq_lane_u32::<3>(t122[1]) as u64));
		}
		let t125: [uint32x4_t; 4] = [vorrq_u32(vshrq_n_u32::<3>(x6[0]), vshlq_n_u32::<29>(x6[2])), vorrq_u32(vshrq_n_u32::<3>(x6[1]), vshlq_n_u32::<29>(x6[3])), vshrq_n_u32::<3>(x6[2]), vshrq_n_u32::<3>(x6[3])];
		let t126: [uint32x4_t; 2] = [t125[0], t125[1]];
		let t127: [uint32x4_t; 4] = [t126[0], t126[1], vdupq_n_u32(0), vdupq_n_u32(0)];
		let t128 = (arg3 as *const u8).add(((gid0.wrapping_add((14u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t128 as *mut u32).add(0), uint32x4x2_t(t127[0], t127[2]));
			vst2q_u32((t128 as *mut u32).add(8), uint32x4x2_t(t127[1], t127[3]));
		} else {
			let mut t129w = 0u64;
			let t129 = core::hint::black_box(&raw mut t129w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t128 as *mut u64).add(0), t129).write_unaligned(((vgetq_lane_u32::<0>(t127[2]) as u64) << 32 | vgetq_lane_u32::<0>(t127[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t128 as *mut u64).add(1), t129).write_unaligned(((vgetq_lane_u32::<1>(t127[2]) as u64) << 32 | vgetq_lane_u32::<1>(t127[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t128 as *mut u64).add(2), t129).write_unaligned(((vgetq_lane_u32::<2>(t127[2]) as u64) << 32 | vgetq_lane_u32::<2>(t127[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t128 as *mut u64).add(3), t129).write_unaligned(((vgetq_lane_u32::<3>(t127[2]) as u64) << 32 | vgetq_lane_u32::<3>(t127[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t128 as *mut u64).add(4), t129).write_unaligned(((vgetq_lane_u32::<0>(t127[3]) as u64) << 32 | vgetq_lane_u32::<0>(t127[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t128 as *mut u64).add(5), t129).write_unaligned(((vgetq_lane_u32::<1>(t127[3]) as u64) << 32 | vgetq_lane_u32::<1>(t127[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t128 as *mut u64).add(6), t129).write_unaligned(((vgetq_lane_u32::<2>(t127[3]) as u64) << 32 | vgetq_lane_u32::<2>(t127[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t128 as *mut u64).add(7), t129).write_unaligned(((vgetq_lane_u32::<3>(t127[3]) as u64) << 32 | vgetq_lane_u32::<3>(t127[1]) as u64));
		}
		let t130 = [vdupq_n_u32(1u32); 2];
		let t131: [uint32x4_t; 2] = [vandq_u32(x6[0], t130[0]), vandq_u32(x6[1], t130[1])];
		let t132: [uint32x4_t; 2] = [vtstq_u32(t131[0], t131[0]), vtstq_u32(t131[1], t131[1])];
		let t133: [uint32x4_t; 2] = [vandq_u32(live[0], t132[0]), vandq_u32(live[1], t132[1])];
		{
			let t134: [uint32x4_t; 4] = [veorq_u32(x6[0], x7[0]), veorq_u32(x6[1], x7[1]), veorq_u32(x6[2], x7[2]), veorq_u32(x6[3], x7[3])];
			x11 = [vbslq_u32(t133[0], t134[0], x11[0]), vbslq_u32(t133[1], t134[1], x11[1]), vbslq_u32(t133[0], t134[2], x11[2]), vbslq_u32(t133[1], t134[3], x11[3])];
		}
		let t135: [uint32x4_t; 2] = [vbicq_u32(live[0], t132[0]), vbicq_u32(live[1], t132[1])];
		{
			let t136: [uint32x4_t; 2] = [vaddq_u32(x6[0], x8[0]), vaddq_u32(x6[1], x8[1])];
			let t137: [uint32x4_t; 2] = [vcltq_u32(t136[0], x6[0]), vcltq_u32(t136[1], x6[1])];
			let t138: [uint32x4_t; 4] = [t136[0], t136[1], vadcq_u32(x6[2], vdupq_n_u32(0), t137[0]), vadcq_u32(x6[3], vdupq_n_u32(0), t137[1])];
			x11 = [vbslq_u32(t135[0], t138[0], x11[0]), vbslq_u32(t135[1], t138[1], x11[1]), vbslq_u32(t135[0], t138[2], x11[2]), vbslq_u32(t135[1], t138[3], x11[3])];
		}
		let t139 = (arg3 as *const u8).add(((gid0.wrapping_add((15u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t139 as *mut u32).add(0), uint32x4x2_t(x11[0], x11[2]));
			vst2q_u32((t139 as *mut u32).add(8), uint32x4x2_t(x11[1], x11[3]));
		} else {
			let mut t140w = 0u64;
			let t140 = core::hint::black_box(&raw mut t140w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t139 as *mut u64).add(0), t140).write_unaligned(((vgetq_lane_u32::<0>(x11[2]) as u64) << 32 | vgetq_lane_u32::<0>(x11[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t139 as *mut u64).add(1), t140).write_unaligned(((vgetq_lane_u32::<1>(x11[2]) as u64) << 32 | vgetq_lane_u32::<1>(x11[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t139 as *mut u64).add(2), t140).write_unaligned(((vgetq_lane_u32::<2>(x11[2]) as u64) << 32 | vgetq_lane_u32::<2>(x11[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t139 as *mut u64).add(3), t140).write_unaligned(((vgetq_lane_u32::<3>(x11[2]) as u64) << 32 | vgetq_lane_u32::<3>(x11[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t139 as *mut u64).add(4), t140).write_unaligned(((vgetq_lane_u32::<0>(x11[3]) as u64) << 32 | vgetq_lane_u32::<0>(x11[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t139 as *mut u64).add(5), t140).write_unaligned(((vgetq_lane_u32::<1>(x11[3]) as u64) << 32 | vgetq_lane_u32::<1>(x11[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t139 as *mut u64).add(6), t140).write_unaligned(((vgetq_lane_u32::<2>(x11[3]) as u64) << 32 | vgetq_lane_u32::<2>(x11[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t139 as *mut u64).add(7), t140).write_unaligned(((vgetq_lane_u32::<3>(x11[3]) as u64) << 32 | vgetq_lane_u32::<3>(x11[1]) as u64));
		}
		let t141 = b1_l_p(l, lid0, live, x6);
		let t142 = b2_l_p(l, lid0, live, x7);
		let t143: [uint32x4_t; 4] = [vshlq_n_u32::<8>(t142[0]), vshlq_n_u32::<8>(t142[1]), vshrq_n_u32::<24>(t142[0]), vshrq_n_u32::<24>(t142[1])];
		let t144: [uint32x4_t; 2] = [vaddq_u32(t141[0], t143[0]), vaddq_u32(t141[1], t143[1])];
		let t145: [uint32x4_t; 2] = [vcltq_u32(t144[0], t141[0]), vcltq_u32(t144[1], t141[1])];
		let t146: [uint32x4_t; 4] = [t144[0], t144[1], vadcq_u32(vdupq_n_u32(0), t143[2], t145[0]), vadcq_u32(vdupq_n_u32(0), t143[3], t145[1])];
		let t147 = (arg3 as *const u8).add(((gid0.wrapping_add((16u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t147 as *mut u32).add(0), uint32x4x2_t(t146[0], t146[2]));
			vst2q_u32((t147 as *mut u32).add(8), uint32x4x2_t(t146[1], t146[3]));
		} else {
			let mut t15w = 0u64;
			let t15 = core::hint::black_box(&raw mut t15w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t147 as *mut u64).add(0), t15).write_unaligned(((vgetq_lane_u32::<0>(t146[2]) as u64) << 32 | vgetq_lane_u32::<0>(t146[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t147 as *mut u64).add(1), t15).write_unaligned(((vgetq_lane_u32::<1>(t146[2]) as u64) << 32 | vgetq_lane_u32::<1>(t146[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t147 as *mut u64).add(2), t15).write_unaligned(((vgetq_lane_u32::<2>(t146[2]) as u64) << 32 | vgetq_lane_u32::<2>(t146[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t147 as *mut u64).add(3), t15).write_unaligned(((vgetq_lane_u32::<3>(t146[2]) as u64) << 32 | vgetq_lane_u32::<3>(t146[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t147 as *mut u64).add(4), t15).write_unaligned(((vgetq_lane_u32::<0>(t146[3]) as u64) << 32 | vgetq_lane_u32::<0>(t146[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t147 as *mut u64).add(5), t15).write_unaligned(((vgetq_lane_u32::<1>(t146[3]) as u64) << 32 | vgetq_lane_u32::<1>(t146[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t147 as *mut u64).add(6), t15).write_unaligned(((vgetq_lane_u32::<2>(t146[3]) as u64) << 32 | vgetq_lane_u32::<2>(t146[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t147 as *mut u64).add(7), t15).write_unaligned(((vgetq_lane_u32::<3>(t146[3]) as u64) << 32 | vgetq_lane_u32::<3>(t146[1]) as u64));
		}
		let t16 = [vdupq_n_u32(x10); 2];
		let mut t148x = [0u32; 8];
		let mut t148y = [0u32; 8];
		for r in 0..2 { vst1q_u32(t148x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t148y.as_mut_ptr().add(4 * r), t16[r]); }
		for j in 0..8 { t148x[j] = (t148x[j] as u32).checked_rem(t148y[j] as u32).unwrap_or(0) as u32; }
		let t149: [uint32x4_t; 2] = [vld1q_u32(t148x.as_ptr().add(0)), vld1q_u32(t148x.as_ptr().add(4))];
		let t150 = vdupq_n_u32(maxv_on(&live, &t149));
		let t151: [uint32x4_t; 2] = [vbslq_u32(live[0], t149[0], t150), vbslq_u32(live[1], t149[1], t150)];
		let mut t152 = [vdupq_n_u32(0); 4];
		let t153 = minv(&t151);
		if t153 == maxv(&t151) {
			let t154 = ((arg0 as *const u8).add(t153 as usize * 8) as *const u64).read_unaligned();
			t152 = [vdupq_n_u32(t154 as u32), vdupq_n_u32(t154 as u32), vdupq_n_u32((t154 >> 32) as u32), vdupq_n_u32((t154 >> 32) as u32)];
		} else {
			{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<0>(t151[0]) as usize * 8) as *const u64).read_unaligned(); t152[0] = vsetq_lane_u32::<0>(v as u32, t152[0]); t152[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t152[2]); }
			{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<1>(t151[0]) as usize * 8) as *const u64).read_unaligned(); t152[0] = vsetq_lane_u32::<1>(v as u32, t152[0]); t152[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t152[2]); }
			{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<2>(t151[0]) as usize * 8) as *const u64).read_unaligned(); t152[0] = vsetq_lane_u32::<2>(v as u32, t152[0]); t152[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t152[2]); }
			{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<3>(t151[0]) as usize * 8) as *const u64).read_unaligned(); t152[0] = vsetq_lane_u32::<3>(v as u32, t152[0]); t152[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t152[2]); }
			{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<0>(t151[1]) as usize * 8) as *const u64).read_unaligned(); t152[1] = vsetq_lane_u32::<0>(v as u32, t152[1]); t152[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t152[3]); }
			{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<1>(t151[1]) as usize * 8) as *const u64).read_unaligned(); t152[1] = vsetq_lane_u32::<1>(v as u32, t152[1]); t152[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t152[3]); }
			{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<2>(t151[1]) as usize * 8) as *const u64).read_unaligned(); t152[1] = vsetq_lane_u32::<2>(v as u32, t152[1]); t152[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t152[3]); }
			{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<3>(t151[1]) as usize * 8) as *const u64).read_unaligned(); t152[1] = vsetq_lane_u32::<3>(v as u32, t152[1]); t152[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t152[3]); }
		}
		let t155 = (arg3 as *const u8).add(((gid0.wrapping_add((17u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t155 as *mut u32).add(0), uint32x4x2_t(t152[0], t152[2]));
			vst2q_u32((t155 as *mut u32).add(8), uint32x4x2_t(t152[1], t152[3]));
		} else {
			let mut t156w = 0u64;
			let t156 = core::hint::black_box(&raw mut t156w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t155 as *mut u64).add(0), t156).write_unaligned(((vgetq_lane_u32::<0>(t152[2]) as u64) << 32 | vgetq_lane_u32::<0>(t152[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t155 as *mut u64).add(1), t156).write_unaligned(((vgetq_lane_u32::<1>(t152[2]) as u64) << 32 | vgetq_lane_u32::<1>(t152[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t155 as *mut u64).add(2), t156).write_unaligned(((vgetq_lane_u32::<2>(t152[2]) as u64) << 32 | vgetq_lane_u32::<2>(t152[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t155 as *mut u64).add(3), t156).write_unaligned(((vgetq_lane_u32::<3>(t152[2]) as u64) << 32 | vgetq_lane_u32::<3>(t152[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t155 as *mut u64).add(4), t156).write_unaligned(((vgetq_lane_u32::<0>(t152[3]) as u64) << 32 | vgetq_lane_u32::<0>(t152[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t155 as *mut u64).add(5), t156).write_unaligned(((vgetq_lane_u32::<1>(t152[3]) as u64) << 32 | vgetq_lane_u32::<1>(t152[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t155 as *mut u64).add(6), t156).write_unaligned(((vgetq_lane_u32::<2>(t152[3]) as u64) << 32 | vgetq_lane_u32::<2>(t152[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t155 as *mut u64).add(7), t156).write_unaligned(((vgetq_lane_u32::<3>(t152[3]) as u64) << 32 | vgetq_lane_u32::<3>(t152[1]) as u64));
		}
		let t157 = b3_ll_p(l, lid0, live, x6, x8);
		let t158 = (arg3 as *const u8).add(((gid0.wrapping_add((18u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t158 as *mut u32).add(0), uint32x4x2_t(t157[0], t157[2]));
			vst2q_u32((t158 as *mut u32).add(8), uint32x4x2_t(t157[1], t157[3]));
		} else {
			let mut t159w = 0u64;
			let t159 = core::hint::black_box(&raw mut t159w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t158 as *mut u64).add(0), t159).write_unaligned(((vgetq_lane_u32::<0>(t157[2]) as u64) << 32 | vgetq_lane_u32::<0>(t157[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t158 as *mut u64).add(1), t159).write_unaligned(((vgetq_lane_u32::<1>(t157[2]) as u64) << 32 | vgetq_lane_u32::<1>(t157[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t158 as *mut u64).add(2), t159).write_unaligned(((vgetq_lane_u32::<2>(t157[2]) as u64) << 32 | vgetq_lane_u32::<2>(t157[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t158 as *mut u64).add(3), t159).write_unaligned(((vgetq_lane_u32::<3>(t157[2]) as u64) << 32 | vgetq_lane_u32::<3>(t157[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t158 as *mut u64).add(4), t159).write_unaligned(((vgetq_lane_u32::<0>(t157[3]) as u64) << 32 | vgetq_lane_u32::<0>(t157[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t158 as *mut u64).add(5), t159).write_unaligned(((vgetq_lane_u32::<1>(t157[3]) as u64) << 32 | vgetq_lane_u32::<1>(t157[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t158 as *mut u64).add(6), t159).write_unaligned(((vgetq_lane_u32::<2>(t157[3]) as u64) << 32 | vgetq_lane_u32::<2>(t157[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t158 as *mut u64).add(7), t159).write_unaligned(((vgetq_lane_u32::<3>(t157[3]) as u64) << 32 | vgetq_lane_u32::<3>(t157[1]) as u64));
		}
		x12 = x6;
		x13 = 0u32;
		let mut t160 = live;
		loop {
			let t161 = bits(&t160);
			if t161.count_ones() <= 2 {
				let mut t162 = t161;
				while t162 != 0 {
					let j = t162.trailing_zeros() as usize;
					t162 &= t162 - 1;
					let t163 = words4(x7);
					let mut x7_j: u64 = ((t163[8 + j] as u64) << 32 | t163[j] as u64);
					let t164 = words2(x8);
					let mut x8_j: u32 = t164[j];
					let t165 = words4(x12);
					let mut x12_j: u64 = ((t165[8 + j] as u64) << 32 | t165[j] as u64);
					let mut x13_j: u32 = x13;
					loop {
						if !(((x13_j) < (((x8_j) & (7u32))))) { break; }
						x12_j = ((x12_j).wrapping_mul(3u64)).wrapping_add(x7_j);
						let t166 = x13_j;
						x13_j = (x13_j).wrapping_add(1u32);
					}
					let mut t167 = words4(x12);
					t167[j] = x12_j as u32;
					t167[8 + j] = (x12_j as u64 >> 32) as u32;
					x12 = regs4(t167);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t168 = [vdupq_n_u32(7u32); 2];
			let t169: [uint32x4_t; 2] = [vandq_u32(x8[0], t168[0]), vandq_u32(x8[1], t168[1])];
			let t170 = [vdupq_n_u32(x13); 2];
			let t171: [uint32x4_t; 2] = [vcltq_u32(t170[0], t169[0]), vcltq_u32(t170[1], t169[1])];
			t160 = [vandq_u32(t160[0], t171[0]), vandq_u32(t160[1], t171[1])];
			if !(any(&t160)) { break; }
			let t172 = [vdupq_n_u32(3u32); 2];
			let t173: [uint32x4_t; 2] = [vmulhiq_u32(x12[0], t172[0]), vmulhiq_u32(x12[1], t172[1])];
			let t174: [uint32x4_t; 4] = [vmulq_u32(x12[0], t172[0]), vmulq_u32(x12[1], t172[1]), vmlaq_u32(t173[0], t172[0], x12[2]), vmlaq_u32(t173[1], t172[1], x12[3])];
			let t175: [uint32x4_t; 2] = [vaddq_u32(t174[0], x7[0]), vaddq_u32(t174[1], x7[1])];
			let t176: [uint32x4_t; 2] = [vcltq_u32(t175[0], t174[0]), vcltq_u32(t175[1], t174[1])];
			let t177: [uint32x4_t; 4] = [t175[0], t175[1], vadcq_u32(t174[2], x7[2], t176[0]), vadcq_u32(t174[3], x7[3], t176[1])];
			x12 = [vbslq_u32(t160[0], t177[0], x12[0]), vbslq_u32(t160[1], t177[1], x12[1]), vbslq_u32(t160[0], t177[2], x12[2]), vbslq_u32(t160[1], t177[3], x12[3])];
			let t178: [uint32x4_t; 2] = [vandq_u32(t160[0], live[0]), vandq_u32(t160[1], live[1])];
			let t179 = x13;
			x13 = (x13).wrapping_add(1u32);
		}
		let t180 = (arg3 as *const u8).add(((gid0.wrapping_add((19u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t180 as *mut u32).add(0), uint32x4x2_t(x12[0], x12[2]));
			vst2q_u32((t180 as *mut u32).add(8), uint32x4x2_t(x12[1], x12[3]));
		} else {
			let mut t181w = 0u64;
			let t181 = core::hint::black_box(&raw mut t181w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t180 as *mut u64).add(0), t181).write_unaligned(((vgetq_lane_u32::<0>(x12[2]) as u64) << 32 | vgetq_lane_u32::<0>(x12[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t180 as *mut u64).add(1), t181).write_unaligned(((vgetq_lane_u32::<1>(x12[2]) as u64) << 32 | vgetq_lane_u32::<1>(x12[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t180 as *mut u64).add(2), t181).write_unaligned(((vgetq_lane_u32::<2>(x12[2]) as u64) << 32 | vgetq_lane_u32::<2>(x12[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t180 as *mut u64).add(3), t181).write_unaligned(((vgetq_lane_u32::<3>(x12[2]) as u64) << 32 | vgetq_lane_u32::<3>(x12[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t180 as *mut u64).add(4), t181).write_unaligned(((vgetq_lane_u32::<0>(x12[3]) as u64) << 32 | vgetq_lane_u32::<0>(x12[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t180 as *mut u64).add(5), t181).write_unaligned(((vgetq_lane_u32::<1>(x12[3]) as u64) << 32 | vgetq_lane_u32::<1>(x12[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t180 as *mut u64).add(6), t181).write_unaligned(((vgetq_lane_u32::<2>(x12[3]) as u64) << 32 | vgetq_lane_u32::<2>(x12[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t180 as *mut u64).add(7), t181).write_unaligned(((vgetq_lane_u32::<3>(x12[3]) as u64) << 32 | vgetq_lane_u32::<3>(x12[1]) as u64));
		}
		let t182: u64 = a1;
		let t183 = [vdupq_n_u32((t182) as u32); 2];
		let t184 = [vdupq_n_u32(((t182) >> 32) as u32); 2];
		let t185: [uint32x4_t; 2] = [vaddq_u32(x6[0], t183[0]), vaddq_u32(x6[1], t183[1])];
		let t186: [uint32x4_t; 2] = [vcltq_u32(t185[0], x6[0]), vcltq_u32(t185[1], x6[1])];
		let t187: [uint32x4_t; 4] = [t185[0], t185[1], vadcq_u32(x6[2], t184[0], t186[0]), vadcq_u32(x6[3], t184[1], t186[1])];
		let t188: u64 = (a1).wrapping_shl((3u64) as u32);
		let t189 = [vdupq_n_u32((t188) as u32); 2];
		let t190 = [vdupq_n_u32(((t188) >> 32) as u32); 2];
		let t191: [uint32x4_t; 2] = [vaddq_u32(t187[0], t189[0]), vaddq_u32(t187[1], t189[1])];
		let t192: [uint32x4_t; 2] = [vcltq_u32(t191[0], t187[0]), vcltq_u32(t191[1], t187[1])];
		let t193: [uint32x4_t; 4] = [t191[0], t191[1], vadcq_u32(t187[2], t190[0], t192[0]), vadcq_u32(t187[3], t190[1], t192[1])];
		let t194 = (arg3 as *const u8).add(((gid0.wrapping_add((20u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t194 as *mut u32).add(0), uint32x4x2_t(t193[0], t193[2]));
			vst2q_u32((t194 as *mut u32).add(8), uint32x4x2_t(t193[1], t193[3]));
		} else {
			let mut t195w = 0u64;
			let t195 = core::hint::black_box(&raw mut t195w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t194 as *mut u64).add(0), t195).write_unaligned(((vgetq_lane_u32::<0>(t193[2]) as u64) << 32 | vgetq_lane_u32::<0>(t193[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t194 as *mut u64).add(1), t195).write_unaligned(((vgetq_lane_u32::<1>(t193[2]) as u64) << 32 | vgetq_lane_u32::<1>(t193[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t194 as *mut u64).add(2), t195).write_unaligned(((vgetq_lane_u32::<2>(t193[2]) as u64) << 32 | vgetq_lane_u32::<2>(t193[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t194 as *mut u64).add(3), t195).write_unaligned(((vgetq_lane_u32::<3>(t193[2]) as u64) << 32 | vgetq_lane_u32::<3>(t193[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t194 as *mut u64).add(4), t195).write_unaligned(((vgetq_lane_u32::<0>(t193[3]) as u64) << 32 | vgetq_lane_u32::<0>(t193[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t194 as *mut u64).add(5), t195).write_unaligned(((vgetq_lane_u32::<1>(t193[3]) as u64) << 32 | vgetq_lane_u32::<1>(t193[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t194 as *mut u64).add(6), t195).write_unaligned(((vgetq_lane_u32::<2>(t193[3]) as u64) << 32 | vgetq_lane_u32::<2>(t193[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t194 as *mut u64).add(7), t195).write_unaligned(((vgetq_lane_u32::<3>(t193[3]) as u64) << 32 | vgetq_lane_u32::<3>(t193[1]) as u64));
		}
		let t196 = [vdupq_n_u32(4294967295u32); 2];
		let t197: [uint32x4_t; 2] = [vandq_u32(x6[0], t196[0]), vandq_u32(x6[1], t196[1])];
		let t198: [uint32x4_t; 2] = [vandq_u32(x7[0], t196[0]), vandq_u32(x7[1], t196[1])];
		let t199: [uint32x4_t; 2] = [vceqq_u32(t197[0], t198[0]), vceqq_u32(t197[1], t198[1])];
		let mut t200 = [vdupq_n_u32(0); 2];
		let t201: [uint32x4_t; 2] = [vandq_u32(live[0], t199[0]), vandq_u32(live[1], t199[1])];
		let t202: [uint32x4_t; 2] = [vbicq_u32(live[0], t199[0]), vbicq_u32(live[1], t199[1])];
		{
			t200 = [vbslq_u32(t201[0], t130[0], t200[0]), vbslq_u32(t201[1], t130[1], t200[1])];
		}
		{
			let t203 = [vdupq_n_u32(2u32); 2];
			t200 = [vbslq_u32(t202[0], t203[0], t200[0]), vbslq_u32(t202[1], t203[1], t200[1])];
		}
		let t204: [uint32x4_t; 4] = [t200[0], t200[1], vdupq_n_u32(0), vdupq_n_u32(0)];
		let t205 = (arg3 as *const u8).add(((gid0.wrapping_add((21u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t205 as *mut u32).add(0), uint32x4x2_t(t204[0], t204[2]));
			vst2q_u32((t205 as *mut u32).add(8), uint32x4x2_t(t204[1], t204[3]));
		} else {
			let mut t206w = 0u64;
			let t206 = core::hint::black_box(&raw mut t206w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t205 as *mut u64).add(0), t206).write_unaligned(((vgetq_lane_u32::<0>(t204[2]) as u64) << 32 | vgetq_lane_u32::<0>(t204[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t205 as *mut u64).add(1), t206).write_unaligned(((vgetq_lane_u32::<1>(t204[2]) as u64) << 32 | vgetq_lane_u32::<1>(t204[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t205 as *mut u64).add(2), t206).write_unaligned(((vgetq_lane_u32::<2>(t204[2]) as u64) << 32 | vgetq_lane_u32::<2>(t204[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t205 as *mut u64).add(3), t206).write_unaligned(((vgetq_lane_u32::<3>(t204[2]) as u64) << 32 | vgetq_lane_u32::<3>(t204[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t205 as *mut u64).add(4), t206).write_unaligned(((vgetq_lane_u32::<0>(t204[3]) as u64) << 32 | vgetq_lane_u32::<0>(t204[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t205 as *mut u64).add(5), t206).write_unaligned(((vgetq_lane_u32::<1>(t204[3]) as u64) << 32 | vgetq_lane_u32::<1>(t204[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t205 as *mut u64).add(6), t206).write_unaligned(((vgetq_lane_u32::<2>(t204[3]) as u64) << 32 | vgetq_lane_u32::<2>(t204[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t205 as *mut u64).add(7), t206).write_unaligned(((vgetq_lane_u32::<3>(t204[3]) as u64) << 32 | vgetq_lane_u32::<3>(t204[1]) as u64));
		}
		let t207: [uint32x4_t; 2] = [vtstq_u32(vorrq_u32(x6[0], x6[2]), vorrq_u32(x6[0], x6[2])), vtstq_u32(vorrq_u32(x6[1], x6[3]), vorrq_u32(x6[1], x6[3]))];
		let mut t208 = [vdupq_n_u32(0); 2];
		let t209: [uint32x4_t; 2] = [vandq_u32(live[0], t207[0]), vandq_u32(live[1], t207[1])];
		let t210: [uint32x4_t; 2] = [vbicq_u32(live[0], t207[0]), vbicq_u32(live[1], t207[1])];
		{
			let t211 = [vdupq_n_u32(5u32); 2];
			t208 = [vbslq_u32(t209[0], t211[0], t208[0]), vbslq_u32(t209[1], t211[1], t208[1])];
		}
		{
			let t212 = [vdupq_n_u32(6u32); 2];
			t208 = [vbslq_u32(t210[0], t212[0], t208[0]), vbslq_u32(t210[1], t212[1], t208[1])];
		}
		let t213: [uint32x4_t; 4] = [t208[0], t208[1], vdupq_n_u32(0), vdupq_n_u32(0)];
		let t214 = (arg3 as *const u8).add(((gid0.wrapping_add((22u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t214 as *mut u32).add(0), uint32x4x2_t(t213[0], t213[2]));
			vst2q_u32((t214 as *mut u32).add(8), uint32x4x2_t(t213[1], t213[3]));
		} else {
			let mut t215w = 0u64;
			let t215 = core::hint::black_box(&raw mut t215w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t214 as *mut u64).add(0), t215).write_unaligned(((vgetq_lane_u32::<0>(t213[2]) as u64) << 32 | vgetq_lane_u32::<0>(t213[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t214 as *mut u64).add(1), t215).write_unaligned(((vgetq_lane_u32::<1>(t213[2]) as u64) << 32 | vgetq_lane_u32::<1>(t213[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t214 as *mut u64).add(2), t215).write_unaligned(((vgetq_lane_u32::<2>(t213[2]) as u64) << 32 | vgetq_lane_u32::<2>(t213[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t214 as *mut u64).add(3), t215).write_unaligned(((vgetq_lane_u32::<3>(t213[2]) as u64) << 32 | vgetq_lane_u32::<3>(t213[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t214 as *mut u64).add(4), t215).write_unaligned(((vgetq_lane_u32::<0>(t213[3]) as u64) << 32 | vgetq_lane_u32::<0>(t213[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t214 as *mut u64).add(5), t215).write_unaligned(((vgetq_lane_u32::<1>(t213[3]) as u64) << 32 | vgetq_lane_u32::<1>(t213[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t214 as *mut u64).add(6), t215).write_unaligned(((vgetq_lane_u32::<2>(t213[3]) as u64) << 32 | vgetq_lane_u32::<2>(t213[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t214 as *mut u64).add(7), t215).write_unaligned(((vgetq_lane_u32::<3>(t213[3]) as u64) << 32 | vgetq_lane_u32::<3>(t213[1]) as u64));
		}
		let t216 = b4_ll_p(l, lid0, live, x6, x7);
		let t217 = (arg3 as *const u8).add(((gid0.wrapping_add((23u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t217 as *mut u32).add(0), uint32x4x2_t(t216[0], t216[2]));
			vst2q_u32((t217 as *mut u32).add(8), uint32x4x2_t(t216[1], t216[3]));
		} else {
			let mut t218w = 0u64;
			let t218 = core::hint::black_box(&raw mut t218w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t217 as *mut u64).add(0), t218).write_unaligned(((vgetq_lane_u32::<0>(t216[2]) as u64) << 32 | vgetq_lane_u32::<0>(t216[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t217 as *mut u64).add(1), t218).write_unaligned(((vgetq_lane_u32::<1>(t216[2]) as u64) << 32 | vgetq_lane_u32::<1>(t216[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t217 as *mut u64).add(2), t218).write_unaligned(((vgetq_lane_u32::<2>(t216[2]) as u64) << 32 | vgetq_lane_u32::<2>(t216[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t217 as *mut u64).add(3), t218).write_unaligned(((vgetq_lane_u32::<3>(t216[2]) as u64) << 32 | vgetq_lane_u32::<3>(t216[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t217 as *mut u64).add(4), t218).write_unaligned(((vgetq_lane_u32::<0>(t216[3]) as u64) << 32 | vgetq_lane_u32::<0>(t216[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t217 as *mut u64).add(5), t218).write_unaligned(((vgetq_lane_u32::<1>(t216[3]) as u64) << 32 | vgetq_lane_u32::<1>(t216[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t217 as *mut u64).add(6), t218).write_unaligned(((vgetq_lane_u32::<2>(t216[3]) as u64) << 32 | vgetq_lane_u32::<2>(t216[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t217 as *mut u64).add(7), t218).write_unaligned(((vgetq_lane_u32::<3>(t216[3]) as u64) << 32 | vgetq_lane_u32::<3>(t216[1]) as u64));
		}
		let t219: u32;
		if ((((a1) & (1u64))) != (0u64)) {
			t219 = 8u32;
		} else {
			t219 = 4u32;
		}
		x14 = t219;
		let t220 = b5_r0ns_p(l, lid0, live, arg0, gid0.wrapping_mul(x14), x14, 8u32);
		let t221 = (arg3 as *const u8).add(((gid0.wrapping_add((24u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t221 as *mut u32).add(0), uint32x4x2_t(t220[0], t220[2]));
			vst2q_u32((t221 as *mut u32).add(8), uint32x4x2_t(t220[1], t220[3]));
		} else {
			let mut t222w = 0u64;
			let t222 = core::hint::black_box(&raw mut t222w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t221 as *mut u64).add(0), t222).write_unaligned(((vgetq_lane_u32::<0>(t220[2]) as u64) << 32 | vgetq_lane_u32::<0>(t220[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t221 as *mut u64).add(1), t222).write_unaligned(((vgetq_lane_u32::<1>(t220[2]) as u64) << 32 | vgetq_lane_u32::<1>(t220[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t221 as *mut u64).add(2), t222).write_unaligned(((vgetq_lane_u32::<2>(t220[2]) as u64) << 32 | vgetq_lane_u32::<2>(t220[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t221 as *mut u64).add(3), t222).write_unaligned(((vgetq_lane_u32::<3>(t220[2]) as u64) << 32 | vgetq_lane_u32::<3>(t220[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t221 as *mut u64).add(4), t222).write_unaligned(((vgetq_lane_u32::<0>(t220[3]) as u64) << 32 | vgetq_lane_u32::<0>(t220[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t221 as *mut u64).add(5), t222).write_unaligned(((vgetq_lane_u32::<1>(t220[3]) as u64) << 32 | vgetq_lane_u32::<1>(t220[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t221 as *mut u64).add(6), t222).write_unaligned(((vgetq_lane_u32::<2>(t220[3]) as u64) << 32 | vgetq_lane_u32::<2>(t220[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t221 as *mut u64).add(7), t222).write_unaligned(((vgetq_lane_u32::<3>(t220[3]) as u64) << 32 | vgetq_lane_u32::<3>(t220[1]) as u64));
		}
		let t223 = if (gid0.wrapping_add(3u32) & 255u32) <= 248u32 { b6_u8_p(l, lid0, live, gid0.wrapping_add(3u32)) } else { b6_i_p(l, lid0, live, gid0.wrapping_add(3u32)) };
		let t224 = (arg3 as *const u8).add(((gid0.wrapping_add((25u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t224 as *mut u32).add(0), uint32x4x2_t(t223[0], t223[2]));
			vst2q_u32((t224 as *mut u32).add(8), uint32x4x2_t(t223[1], t223[3]));
		} else {
			let mut t225w = 0u64;
			let t225 = core::hint::black_box(&raw mut t225w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t224 as *mut u64).add(0), t225).write_unaligned(((vgetq_lane_u32::<0>(t223[2]) as u64) << 32 | vgetq_lane_u32::<0>(t223[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t224 as *mut u64).add(1), t225).write_unaligned(((vgetq_lane_u32::<1>(t223[2]) as u64) << 32 | vgetq_lane_u32::<1>(t223[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t224 as *mut u64).add(2), t225).write_unaligned(((vgetq_lane_u32::<2>(t223[2]) as u64) << 32 | vgetq_lane_u32::<2>(t223[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t224 as *mut u64).add(3), t225).write_unaligned(((vgetq_lane_u32::<3>(t223[2]) as u64) << 32 | vgetq_lane_u32::<3>(t223[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t224 as *mut u64).add(4), t225).write_unaligned(((vgetq_lane_u32::<0>(t223[3]) as u64) << 32 | vgetq_lane_u32::<0>(t223[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t224 as *mut u64).add(5), t225).write_unaligned(((vgetq_lane_u32::<1>(t223[3]) as u64) << 32 | vgetq_lane_u32::<1>(t223[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t224 as *mut u64).add(6), t225).write_unaligned(((vgetq_lane_u32::<2>(t223[3]) as u64) << 32 | vgetq_lane_u32::<2>(t223[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t224 as *mut u64).add(7), t225).write_unaligned(((vgetq_lane_u32::<3>(t223[3]) as u64) << 32 | vgetq_lane_u32::<3>(t223[1]) as u64));
		}
		let t226 = [vdupq_n_u32(3u32); 2];
		let t227: [uint32x4_t; 2] = [vandq_u32(x6[0], t226[0]), vandq_u32(x6[1], t226[1])];
		let t228: [uint32x4_t; 2] = [vceqq_u32(t227[0], t73[0]), vceqq_u32(t227[1], t73[1])];
		let mut t229 = [vdupq_n_u32(0); 4];
		let t230: [uint32x4_t; 2] = [vandq_u32(live[0], t228[0]), vandq_u32(live[1], t228[1])];
		let t231: [uint32x4_t; 2] = [vbicq_u32(live[0], t228[0]), vbicq_u32(live[1], t228[1])];
		if any(&t230) {
			let t232: [uint32x4_t; 4];
			let t233 = bits(&t230);
			if t233.count_ones() <= 2 {
				let t234 = words4(x7);
				let t235 = words2(x8);
				let mut t236 = [0u32; 16];
				let mut t237 = t233;
				while t237 != 0 {
					let j = t237.trailing_zeros() as usize;
					t237 &= t237 - 1;
					let t238 = b7_ss_f(l, lid0, ((t234[8 + j] as u64) << 32 | t234[j] as u64), t235[j]);
					let t239: u64 = t238;
					t236[j] = t239 as u32;
					t236[8 + j] = (t239 >> 32) as u32;
				}
				t232 = regs4(t236);
			} else {
				t232 = b7_ll_p(l, lid0, t230, x7, x8);
			}
			t229 = [vbslq_u32(t230[0], t232[0], t229[0]), vbslq_u32(t230[1], t232[1], t229[1]), vbslq_u32(t230[0], t232[2], t229[2]), vbslq_u32(t230[1], t232[3], t229[3])];
		}
		{
			t229 = [vbslq_u32(t231[0], x6[0], t229[0]), vbslq_u32(t231[1], x6[1], t229[1]), vbslq_u32(t231[0], x6[2], t229[2]), vbslq_u32(t231[1], x6[3], t229[3])];
		}
		let t240 = (arg3 as *const u8).add(((gid0.wrapping_add((26u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t240 as *mut u32).add(0), uint32x4x2_t(t229[0], t229[2]));
			vst2q_u32((t240 as *mut u32).add(8), uint32x4x2_t(t229[1], t229[3]));
		} else {
			let mut t241w = 0u64;
			let t241 = core::hint::black_box(&raw mut t241w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t240 as *mut u64).add(0), t241).write_unaligned(((vgetq_lane_u32::<0>(t229[2]) as u64) << 32 | vgetq_lane_u32::<0>(t229[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t240 as *mut u64).add(1), t241).write_unaligned(((vgetq_lane_u32::<1>(t229[2]) as u64) << 32 | vgetq_lane_u32::<1>(t229[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t240 as *mut u64).add(2), t241).write_unaligned(((vgetq_lane_u32::<2>(t229[2]) as u64) << 32 | vgetq_lane_u32::<2>(t229[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t240 as *mut u64).add(3), t241).write_unaligned(((vgetq_lane_u32::<3>(t229[2]) as u64) << 32 | vgetq_lane_u32::<3>(t229[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t240 as *mut u64).add(4), t241).write_unaligned(((vgetq_lane_u32::<0>(t229[3]) as u64) << 32 | vgetq_lane_u32::<0>(t229[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t240 as *mut u64).add(5), t241).write_unaligned(((vgetq_lane_u32::<1>(t229[3]) as u64) << 32 | vgetq_lane_u32::<1>(t229[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t240 as *mut u64).add(6), t241).write_unaligned(((vgetq_lane_u32::<2>(t229[3]) as u64) << 32 | vgetq_lane_u32::<2>(t229[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t240 as *mut u64).add(7), t241).write_unaligned(((vgetq_lane_u32::<3>(t229[3]) as u64) << 32 | vgetq_lane_u32::<3>(t229[1]) as u64));
		}
		x15 = (((((a1) & (7u64))) as u32)).wrapping_add(1u32);
		let t242 = b5_r0ns_p(l, lid0, live, arg0, gid0.wrapping_mul(x15), x15, x15);
		let t243 = b8_s_p(l, lid0, live, (8u32).wrapping_mul(x15));
		let t244: u64 = t243;
		let t245 = [vdupq_n_u32((t244) as u32); 2];
		let t246 = [vdupq_n_u32(((t244) >> 32) as u32); 2];
		let t247: [uint32x4_t; 4] = [vandq_u32(t242[0], t245[0]), vandq_u32(t242[1], t245[1]), vandq_u32(t242[2], t246[0]), vandq_u32(t242[3], t246[1])];
		let t248 = (arg3 as *const u8).add(((gid0.wrapping_add((27u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t248 as *mut u32).add(0), uint32x4x2_t(t247[0], t247[2]));
			vst2q_u32((t248 as *mut u32).add(8), uint32x4x2_t(t247[1], t247[3]));
		} else {
			let mut t249w = 0u64;
			let t249 = core::hint::black_box(&raw mut t249w) as *mut u64;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (t248 as *mut u64).add(0), t249).write_unaligned(((vgetq_lane_u32::<0>(t247[2]) as u64) << 32 | vgetq_lane_u32::<0>(t247[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (t248 as *mut u64).add(1), t249).write_unaligned(((vgetq_lane_u32::<1>(t247[2]) as u64) << 32 | vgetq_lane_u32::<1>(t247[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (t248 as *mut u64).add(2), t249).write_unaligned(((vgetq_lane_u32::<2>(t247[2]) as u64) << 32 | vgetq_lane_u32::<2>(t247[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (t248 as *mut u64).add(3), t249).write_unaligned(((vgetq_lane_u32::<3>(t247[2]) as u64) << 32 | vgetq_lane_u32::<3>(t247[0]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (t248 as *mut u64).add(4), t249).write_unaligned(((vgetq_lane_u32::<0>(t247[3]) as u64) << 32 | vgetq_lane_u32::<0>(t247[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (t248 as *mut u64).add(5), t249).write_unaligned(((vgetq_lane_u32::<1>(t247[3]) as u64) << 32 | vgetq_lane_u32::<1>(t247[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (t248 as *mut u64).add(6), t249).write_unaligned(((vgetq_lane_u32::<2>(t247[3]) as u64) << 32 | vgetq_lane_u32::<2>(t247[1]) as u64));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (t248 as *mut u64).add(7), t249).write_unaligned(((vgetq_lane_u32::<3>(t247[3]) as u64) << 32 | vgetq_lane_u32::<3>(t247[1]) as u64));
		}
	}
}

/// `ukl_popcount64`.
#[inline(always)]
unsafe fn b1_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: [uint32x4_t; 4]) -> [uint32x4_t; 2] {
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	res = [vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[0])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[2]))))), vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[1])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[3])))))];
	return res;
}

/// `ukl_clz64`.
#[inline(always)]
unsafe fn b2_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: [uint32x4_t; 4]) -> [uint32x4_t; 2] {
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	res = [vbslq_u32(vceqzq_u32(x0[2]), vaddq_u32(vclzq_u32(x0[0]), vdupq_n_u32(32)), vclzq_u32(x0[2])), vbslq_u32(vceqzq_u32(x0[3]), vaddq_u32(vclzq_u32(x0[1]), vdupq_n_u32(32)), vclzq_u32(x0[3]))];
	return res;
}

/// `wide_step`.
#[inline(always)]
unsafe fn b3_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: [uint32x4_t; 4], x1: [uint32x4_t; 2]) -> [uint32x4_t; 4] {
	let mut x2 = [Z; 2];
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	let t0 = [vdupq_n_u32(1u32); 2];
	let t1: [uint32x4_t; 2] = [vandq_u32(x0[0], t0[0]), vandq_u32(x0[1], t0[1])];
	let t2 = [vdupq_n_u32(0u32); 2];
	let t3: [uint32x4_t; 2] = [vceqq_u32(t1[0], t2[0]), vceqq_u32(t1[1], t2[1])];
	let t4: [uint32x4_t; 2] = [vandq_u32(live[0], t3[0]), vandq_u32(live[1], t3[1])];
	{
		let t5: [uint32x4_t; 4] = [x1[0], x1[1], vdupq_n_u32(0), vdupq_n_u32(0)];
		res = [vbslq_u32(t4[0], t5[0], res[0]), vbslq_u32(t4[1], t5[1], res[1]), vbslq_u32(t4[0], t5[2], res[2]), vbslq_u32(t4[1], t5[3], res[3])];
		live = [vbicq_u32(live[0], t4[0]), vbicq_u32(live[1], t4[1])];
	}
	if any(&live) {
		let t6: [uint32x4_t; 4] = [vorrq_u32(vshrq_n_u32::<2>(x0[0]), vshlq_n_u32::<30>(x0[2])), vorrq_u32(vshrq_n_u32::<2>(x0[1]), vshlq_n_u32::<30>(x0[3])), vshrq_n_u32::<2>(x0[2]), vshrq_n_u32::<2>(x0[3])];
		x2 = [t6[0], t6[1]];
		let t7: [uint32x4_t; 2] = [vsubq_u32(x2[0], t0[0]), vsubq_u32(x2[1], t0[1])];
		let t8: [uint32x4_t; 2] = [vcgeq_u32(t7[0], x1[0]), vcgeq_u32(t7[1], x1[1])];
		let t9: [uint32x4_t; 2] = [vandq_u32(live[0], t8[0]), vandq_u32(live[1], t8[1])];
		{
			let t10 = [vdupq_n_u32(4294967295u32); 2];
			let t11: [uint32x4_t; 4] = [t10[0], t10[1], vdupq_n_u32(0), vdupq_n_u32(0)];
			res = [vbslq_u32(t9[0], t11[0], res[0]), vbslq_u32(t9[1], t11[1], res[1]), vbslq_u32(t9[0], t11[2], res[2]), vbslq_u32(t9[1], t11[3], res[3])];
			live = [vbicq_u32(live[0], t9[0]), vbicq_u32(live[1], t9[1])];
		}
		if any(&live) {
			let t12 = [vdupq_n_u32(2u32); 2];
			let t13: [uint32x4_t; 2] = [vandq_u32(x0[0], t12[0]), vandq_u32(x0[1], t12[1])];
			let t14: [uint32x4_t; 2] = [vceqq_u32(t13[0], t2[0]), vceqq_u32(t13[1], t2[1])];
			let t15: [uint32x4_t; 2] = [vmvnq_u32(t14[0]), vmvnq_u32(t14[1])];
			let t16: [uint32x4_t; 2] = [vandq_u32(live[0], t15[0]), vandq_u32(live[1], t15[1])];
			{
				let t17: [uint32x4_t; 2] = [vsubq_u32(x1[0], x2[0]), vsubq_u32(x1[1], x2[1])];
				let t18: [uint32x4_t; 4] = [t17[0], t17[1], vdupq_n_u32(0), vdupq_n_u32(0)];
				res = [vbslq_u32(t16[0], t18[0], res[0]), vbslq_u32(t16[1], t18[1], res[1]), vbslq_u32(t16[0], t18[2], res[2]), vbslq_u32(t16[1], t18[3], res[3])];
				live = [vbicq_u32(live[0], t16[0]), vbicq_u32(live[1], t16[1])];
			}
			if any(&live) {
				let t19: [uint32x4_t; 2] = [vsubq_u32(x1[0], x2[0]), vsubq_u32(x1[1], x2[1])];
				let t20: u64 = (1u64).wrapping_shl((32u64) as u32);
				let t21 = [vdupq_n_u32((t20) as u32); 2];
				let t22 = [vdupq_n_u32(((t20) >> 32) as u32); 2];
				let t23: [uint32x4_t; 4] = [vorrq_u32(t21[0], t19[0]), vorrq_u32(t21[1], t19[1]), t22[0], t22[1]];
				res = [vbslq_u32(live[0], t23[0], res[0]), vbslq_u32(live[1], t23[1], res[1]), vbslq_u32(live[0], t23[2], res[2]), vbslq_u32(live[1], t23[3], res[3])];
				live = [vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])];
			}
		}
	}
	res
}

/// `ukl_umulhi64`.
#[inline(always)]
unsafe fn b4_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: [uint32x4_t; 4], x1: [uint32x4_t; 4]) -> [uint32x4_t; 4] {
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	let (mut t0l, mut t0h) = ([0u32; 8], [0u32; 8]);
	{ let v = (((((vgetq_lane_u32::<0>(x0[2]) as u64) << 32 | vgetq_lane_u32::<0>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<0>(x1[2]) as u64) << 32 | vgetq_lane_u32::<0>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[0] = v as u32; t0h[0] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<1>(x0[2]) as u64) << 32 | vgetq_lane_u32::<1>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<1>(x1[2]) as u64) << 32 | vgetq_lane_u32::<1>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[1] = v as u32; t0h[1] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<2>(x0[2]) as u64) << 32 | vgetq_lane_u32::<2>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<2>(x1[2]) as u64) << 32 | vgetq_lane_u32::<2>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[2] = v as u32; t0h[2] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<3>(x0[2]) as u64) << 32 | vgetq_lane_u32::<3>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<3>(x1[2]) as u64) << 32 | vgetq_lane_u32::<3>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[3] = v as u32; t0h[3] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<0>(x0[3]) as u64) << 32 | vgetq_lane_u32::<0>(x0[1]) as u64) as u64) as u128 * (((vgetq_lane_u32::<0>(x1[3]) as u64) << 32 | vgetq_lane_u32::<0>(x1[1]) as u64) as u64) as u128) >> 64) as u64; t0l[4] = v as u32; t0h[4] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<1>(x0[3]) as u64) << 32 | vgetq_lane_u32::<1>(x0[1]) as u64) as u64) as u128 * (((vgetq_lane_u32::<1>(x1[3]) as u64) << 32 | vgetq_lane_u32::<1>(x1[1]) as u64) as u64) as u128) >> 64) as u64; t0l[5] = v as u32; t0h[5] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<2>(x0[3]) as u64) << 32 | vgetq_lane_u32::<2>(x0[1]) as u64) as u64) as u128 * (((vgetq_lane_u32::<2>(x1[3]) as u64) << 32 | vgetq_lane_u32::<2>(x1[1]) as u64) as u64) as u128) >> 64) as u64; t0l[6] = v as u32; t0h[6] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<3>(x0[3]) as u64) << 32 | vgetq_lane_u32::<3>(x0[1]) as u64) as u64) as u128 * (((vgetq_lane_u32::<3>(x1[3]) as u64) << 32 | vgetq_lane_u32::<3>(x1[1]) as u64) as u64) as u128) >> 64) as u64; t0l[7] = v as u32; t0h[7] = (v >> 32) as u32; }
	res = [vld1q_u32(t0l.as_ptr().add(0)), vld1q_u32(t0l.as_ptr().add(4)), vld1q_u32(t0h.as_ptr().add(0)), vld1q_u32(t0h.as_ptr().add(4))];
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b5_r0ns_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, x1f: u32, x1s: u32, x2: u32) -> [uint32x4_t; 4] {
	let mut x4 = [Z; 2];
	let [mut x3, mut x5] = [[Z; 4]; 2];
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0: [uint32x4_t; 4];
		if (x1s) == 8u32 && ((x1f) as u64) + 7 * ((x1s) as u64) <= u32::MAX as u64 && all(&live) {
			let t1 = (arg0 as *const u8).add(((x1f) as usize) * 1);
			let t2 = vld2q_u32((t1 as *const u32).add(0));
			let t3 = vld2q_u32((t1 as *const u32).add(8));
			t0 = [t2.0, t3.0, t2.1, t3.1];
		} else {
			let mut t4 = [vdupq_n_u32(0); 4];
			if ((x1f) as u64) + 7 * ((x1s) as u64) <= u32::MAX as u64 && all(&live) {
				let t5 = (arg0 as *const u8).add(((x1f) as usize) * 1);
				let t6 = ((x1s) as usize) * 1;
				{ let v = (t5.add(0 * t6) as *const u64).read_unaligned(); t4[0] = vsetq_lane_u32::<0>(v as u32, t4[0]); t4[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t4[2]); }
				{ let v = (t5.add(1 * t6) as *const u64).read_unaligned(); t4[0] = vsetq_lane_u32::<1>(v as u32, t4[0]); t4[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t4[2]); }
				{ let v = (t5.add(2 * t6) as *const u64).read_unaligned(); t4[0] = vsetq_lane_u32::<2>(v as u32, t4[0]); t4[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t4[2]); }
				{ let v = (t5.add(3 * t6) as *const u64).read_unaligned(); t4[0] = vsetq_lane_u32::<3>(v as u32, t4[0]); t4[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t4[2]); }
				{ let v = (t5.add(4 * t6) as *const u64).read_unaligned(); t4[1] = vsetq_lane_u32::<0>(v as u32, t4[1]); t4[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t4[3]); }
				{ let v = (t5.add(5 * t6) as *const u64).read_unaligned(); t4[1] = vsetq_lane_u32::<1>(v as u32, t4[1]); t4[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t4[3]); }
				{ let v = (t5.add(6 * t6) as *const u64).read_unaligned(); t4[1] = vsetq_lane_u32::<2>(v as u32, t4[1]); t4[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t4[3]); }
				{ let v = (t5.add(7 * t6) as *const u64).read_unaligned(); t4[1] = vsetq_lane_u32::<3>(v as u32, t4[1]); t4[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t4[3]); }
			} else {
				let t7: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s)), vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(x1s))];
				let t8 = vdupq_n_u32(maxv_on(&live, &t7));
				let t9: [uint32x4_t; 2] = [vbslq_u32(live[0], t7[0], t8), vbslq_u32(live[1], t7[1], t8)];
				let mut t10 = [vdupq_n_u32(0); 4];
				let t11 = minv(&t9);
				if t11 == maxv(&t9) {
					let t12 = ((arg0 as *const u8).add(t11 as usize * 1) as *const u64).read_unaligned();
					t10 = [vdupq_n_u32(t12 as u32), vdupq_n_u32(t12 as u32), vdupq_n_u32((t12 >> 32) as u32), vdupq_n_u32((t12 >> 32) as u32)];
				} else {
					{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<0>(t9[0]) as usize * 1) as *const u64).read_unaligned(); t10[0] = vsetq_lane_u32::<0>(v as u32, t10[0]); t10[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t10[2]); }
					{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<1>(t9[0]) as usize * 1) as *const u64).read_unaligned(); t10[0] = vsetq_lane_u32::<1>(v as u32, t10[0]); t10[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t10[2]); }
					{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<2>(t9[0]) as usize * 1) as *const u64).read_unaligned(); t10[0] = vsetq_lane_u32::<2>(v as u32, t10[0]); t10[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t10[2]); }
					{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<3>(t9[0]) as usize * 1) as *const u64).read_unaligned(); t10[0] = vsetq_lane_u32::<3>(v as u32, t10[0]); t10[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t10[2]); }
					{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<0>(t9[1]) as usize * 1) as *const u64).read_unaligned(); t10[1] = vsetq_lane_u32::<0>(v as u32, t10[1]); t10[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t10[3]); }
					{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<1>(t9[1]) as usize * 1) as *const u64).read_unaligned(); t10[1] = vsetq_lane_u32::<1>(v as u32, t10[1]); t10[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t10[3]); }
					{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<2>(t9[1]) as usize * 1) as *const u64).read_unaligned(); t10[1] = vsetq_lane_u32::<2>(v as u32, t10[1]); t10[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t10[3]); }
					{ let v = ((arg0 as *const u8).add(vgetq_lane_u32::<3>(t9[1]) as usize * 1) as *const u64).read_unaligned(); t10[1] = vsetq_lane_u32::<3>(v as u32, t10[1]); t10[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t10[3]); }
				}
				t4 = t10;
			}
			t0 = t4;
		}
		res = t0;
		return res;
	}
	if ((x2) == (4u32)) {
		let t13: [uint32x4_t; 2];
		if (x1s) == 4u32 && ((x1f) as u64) + 7 * ((x1s) as u64) <= u32::MAX as u64 && all(&live) {
			let t14 = (arg0 as *const u8).add(((x1f) as usize) * 1);
			t13 = core::array::from_fn(|r| vld1q_u32((t14 as *const u32).add(4 * r)));
		} else {
			let mut t15 = [vdupq_n_u32(0); 2];
			if ((x1f) as u64) + 7 * ((x1s) as u64) <= u32::MAX as u64 && all(&live) {
				let t16 = (arg0 as *const u8).add(((x1f) as usize) * 1);
				let t17 = ((x1s) as usize) * 1;
				t15[0] = vld1q_lane_u32::<0>(t16.add(0 * t17) as *const u32, t15[0]);
				t15[0] = vld1q_lane_u32::<1>(t16.add(1 * t17) as *const u32, t15[0]);
				t15[0] = vld1q_lane_u32::<2>(t16.add(2 * t17) as *const u32, t15[0]);
				t15[0] = vld1q_lane_u32::<3>(t16.add(3 * t17) as *const u32, t15[0]);
				t15[1] = vld1q_lane_u32::<0>(t16.add(4 * t17) as *const u32, t15[1]);
				t15[1] = vld1q_lane_u32::<1>(t16.add(5 * t17) as *const u32, t15[1]);
				t15[1] = vld1q_lane_u32::<2>(t16.add(6 * t17) as *const u32, t15[1]);
				t15[1] = vld1q_lane_u32::<3>(t16.add(7 * t17) as *const u32, t15[1]);
			} else {
				let t18: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s)), vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(x1s))];
				let t19 = vdupq_n_u32(maxv_on(&live, &t18));
				let t20: [uint32x4_t; 2] = [vbslq_u32(live[0], t18[0], t19), vbslq_u32(live[1], t18[1], t19)];
				let mut t21 = [vdupq_n_u32(0); 2];
				let t22 = minv(&t20);
				if t22 == maxv(&t20) {
					t21 = [vdupq_n_u32((((arg0 as *const u8).add(t22 as usize * 1) as *const u32).read_unaligned() as u32)); 2];
				} else {
					t21[0] = vsetq_lane_u32::<0>((((arg0 as *const u8).add(vgetq_lane_u32::<0>(t20[0]) as usize * 1) as *const u32).read_unaligned() as u32), t21[0]);
					t21[0] = vsetq_lane_u32::<1>((((arg0 as *const u8).add(vgetq_lane_u32::<1>(t20[0]) as usize * 1) as *const u32).read_unaligned() as u32), t21[0]);
					t21[0] = vsetq_lane_u32::<2>((((arg0 as *const u8).add(vgetq_lane_u32::<2>(t20[0]) as usize * 1) as *const u32).read_unaligned() as u32), t21[0]);
					t21[0] = vsetq_lane_u32::<3>((((arg0 as *const u8).add(vgetq_lane_u32::<3>(t20[0]) as usize * 1) as *const u32).read_unaligned() as u32), t21[0]);
					t21[1] = vsetq_lane_u32::<0>((((arg0 as *const u8).add(vgetq_lane_u32::<0>(t20[1]) as usize * 1) as *const u32).read_unaligned() as u32), t21[1]);
					t21[1] = vsetq_lane_u32::<1>((((arg0 as *const u8).add(vgetq_lane_u32::<1>(t20[1]) as usize * 1) as *const u32).read_unaligned() as u32), t21[1]);
					t21[1] = vsetq_lane_u32::<2>((((arg0 as *const u8).add(vgetq_lane_u32::<2>(t20[1]) as usize * 1) as *const u32).read_unaligned() as u32), t21[1]);
					t21[1] = vsetq_lane_u32::<3>((((arg0 as *const u8).add(vgetq_lane_u32::<3>(t20[1]) as usize * 1) as *const u32).read_unaligned() as u32), t21[1]);
				}
				t15 = t21;
			}
			t13 = t15;
		}
		res = [t13[0], t13[1], vdupq_n_u32(0), vdupq_n_u32(0)];
		return res;
	}
	if ((x2) == (2u32)) {
		let t23: [uint32x4_t; 2];
		if (x1s) == 2u32 && ((x1f) as u64) + 7 * ((x1s) as u64) <= u32::MAX as u64 && all(&live) {
			let t24 = (arg0 as *const u8).add(((x1f) as usize) * 1);
			t23 = core::array::from_fn(|r| vmovl_u16(vld1_u16((t24 as *const u16).add(4 * r))));
		} else {
			let mut t25 = [vdupq_n_u32(0); 2];
			if ((x1f) as u64) + 7 * ((x1s) as u64) <= u32::MAX as u64 && all(&live) {
				let t26 = (arg0 as *const u8).add(((x1f) as usize) * 1);
				let t27 = ((x1s) as usize) * 1;
				t25[0] = vsetq_lane_u32::<0>((t26.add(0 * t27) as *const u16).read_unaligned() as u32, t25[0]);
				t25[0] = vsetq_lane_u32::<1>((t26.add(1 * t27) as *const u16).read_unaligned() as u32, t25[0]);
				t25[0] = vsetq_lane_u32::<2>((t26.add(2 * t27) as *const u16).read_unaligned() as u32, t25[0]);
				t25[0] = vsetq_lane_u32::<3>((t26.add(3 * t27) as *const u16).read_unaligned() as u32, t25[0]);
				t25[1] = vsetq_lane_u32::<0>((t26.add(4 * t27) as *const u16).read_unaligned() as u32, t25[1]);
				t25[1] = vsetq_lane_u32::<1>((t26.add(5 * t27) as *const u16).read_unaligned() as u32, t25[1]);
				t25[1] = vsetq_lane_u32::<2>((t26.add(6 * t27) as *const u16).read_unaligned() as u32, t25[1]);
				t25[1] = vsetq_lane_u32::<3>((t26.add(7 * t27) as *const u16).read_unaligned() as u32, t25[1]);
			} else {
				let t28: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s)), vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(x1s))];
				let t29 = vdupq_n_u32(maxv_on(&live, &t28));
				let t30: [uint32x4_t; 2] = [vbslq_u32(live[0], t28[0], t29), vbslq_u32(live[1], t28[1], t29)];
				let mut t31 = [vdupq_n_u32(0); 2];
				let t32 = minv(&t30);
				if t32 == maxv(&t30) {
					t31 = [vdupq_n_u32((((arg0 as *const u8).add(t32 as usize * 1) as *const u16).read_unaligned() as u32)); 2];
				} else {
					t31[0] = vsetq_lane_u32::<0>((((arg0 as *const u8).add(vgetq_lane_u32::<0>(t30[0]) as usize * 1) as *const u16).read_unaligned() as u32), t31[0]);
					t31[0] = vsetq_lane_u32::<1>((((arg0 as *const u8).add(vgetq_lane_u32::<1>(t30[0]) as usize * 1) as *const u16).read_unaligned() as u32), t31[0]);
					t31[0] = vsetq_lane_u32::<2>((((arg0 as *const u8).add(vgetq_lane_u32::<2>(t30[0]) as usize * 1) as *const u16).read_unaligned() as u32), t31[0]);
					t31[0] = vsetq_lane_u32::<3>((((arg0 as *const u8).add(vgetq_lane_u32::<3>(t30[0]) as usize * 1) as *const u16).read_unaligned() as u32), t31[0]);
					t31[1] = vsetq_lane_u32::<0>((((arg0 as *const u8).add(vgetq_lane_u32::<0>(t30[1]) as usize * 1) as *const u16).read_unaligned() as u32), t31[1]);
					t31[1] = vsetq_lane_u32::<1>((((arg0 as *const u8).add(vgetq_lane_u32::<1>(t30[1]) as usize * 1) as *const u16).read_unaligned() as u32), t31[1]);
					t31[1] = vsetq_lane_u32::<2>((((arg0 as *const u8).add(vgetq_lane_u32::<2>(t30[1]) as usize * 1) as *const u16).read_unaligned() as u32), t31[1]);
					t31[1] = vsetq_lane_u32::<3>((((arg0 as *const u8).add(vgetq_lane_u32::<3>(t30[1]) as usize * 1) as *const u16).read_unaligned() as u32), t31[1]);
				}
				t25 = t31;
			}
			t23 = t25;
		}
		res = [t23[0], t23[1], vdupq_n_u32(0), vdupq_n_u32(0)];
		return res;
	}
	if ((x2) == (1u32)) {
		let t33: [uint32x4_t; 2];
		if (x1s) == 1u32 && ((x1f) as u64) + 7 * ((x1s) as u64) <= u32::MAX as u64 && all(&live) {
			let t34 = (arg0 as *const u8).add(((x1f) as usize) * 1);
			let t35 = vmovl_u8(vld1_u8(t34.add(0)));
			t33 = [vmovl_u16(vget_low_u16(t35)), vmovl_u16(vget_high_u16(t35))];
		} else {
			let mut t36 = [vdupq_n_u32(0); 2];
			if ((x1f) as u64) + 7 * ((x1s) as u64) <= u32::MAX as u64 && all(&live) {
				let t37 = (arg0 as *const u8).add(((x1f) as usize) * 1);
				let t38 = ((x1s) as usize) * 1;
				t36[0] = vsetq_lane_u32::<0>((t37.add(0 * t38) as *const u8).read_unaligned() as u32, t36[0]);
				t36[0] = vsetq_lane_u32::<1>((t37.add(1 * t38) as *const u8).read_unaligned() as u32, t36[0]);
				t36[0] = vsetq_lane_u32::<2>((t37.add(2 * t38) as *const u8).read_unaligned() as u32, t36[0]);
				t36[0] = vsetq_lane_u32::<3>((t37.add(3 * t38) as *const u8).read_unaligned() as u32, t36[0]);
				t36[1] = vsetq_lane_u32::<0>((t37.add(4 * t38) as *const u8).read_unaligned() as u32, t36[1]);
				t36[1] = vsetq_lane_u32::<1>((t37.add(5 * t38) as *const u8).read_unaligned() as u32, t36[1]);
				t36[1] = vsetq_lane_u32::<2>((t37.add(6 * t38) as *const u8).read_unaligned() as u32, t36[1]);
				t36[1] = vsetq_lane_u32::<3>((t37.add(7 * t38) as *const u8).read_unaligned() as u32, t36[1]);
			} else {
				let t39: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s)), vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(x1s))];
				let t40 = vdupq_n_u32(maxv_on(&live, &t39));
				let t41: [uint32x4_t; 2] = [vbslq_u32(live[0], t39[0], t40), vbslq_u32(live[1], t39[1], t40)];
				let mut t42 = [vdupq_n_u32(0); 2];
				let t43 = minv(&t41);
				if t43 == maxv(&t41) {
					t42 = [vdupq_n_u32((((arg0 as *const u8).add(t43 as usize * 1) as *const u8).read_unaligned() as u32)); 2];
				} else {
					t42[0] = vsetq_lane_u32::<0>((((arg0 as *const u8).add(vgetq_lane_u32::<0>(t41[0]) as usize * 1) as *const u8).read_unaligned() as u32), t42[0]);
					t42[0] = vsetq_lane_u32::<1>((((arg0 as *const u8).add(vgetq_lane_u32::<1>(t41[0]) as usize * 1) as *const u8).read_unaligned() as u32), t42[0]);
					t42[0] = vsetq_lane_u32::<2>((((arg0 as *const u8).add(vgetq_lane_u32::<2>(t41[0]) as usize * 1) as *const u8).read_unaligned() as u32), t42[0]);
					t42[0] = vsetq_lane_u32::<3>((((arg0 as *const u8).add(vgetq_lane_u32::<3>(t41[0]) as usize * 1) as *const u8).read_unaligned() as u32), t42[0]);
					t42[1] = vsetq_lane_u32::<0>((((arg0 as *const u8).add(vgetq_lane_u32::<0>(t41[1]) as usize * 1) as *const u8).read_unaligned() as u32), t42[1]);
					t42[1] = vsetq_lane_u32::<1>((((arg0 as *const u8).add(vgetq_lane_u32::<1>(t41[1]) as usize * 1) as *const u8).read_unaligned() as u32), t42[1]);
					t42[1] = vsetq_lane_u32::<2>((((arg0 as *const u8).add(vgetq_lane_u32::<2>(t41[1]) as usize * 1) as *const u8).read_unaligned() as u32), t42[1]);
					t42[1] = vsetq_lane_u32::<3>((((arg0 as *const u8).add(vgetq_lane_u32::<3>(t41[1]) as usize * 1) as *const u8).read_unaligned() as u32), t42[1]);
				}
				t36 = t42;
			}
			t33 = t36;
		}
		res = [t33[0], t33[1], vdupq_n_u32(0), vdupq_n_u32(0)];
		return res;
	}
	let t44: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s)), vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(x1s))];
	let t45: [uint32x4_t; 2] = [t44[0], t44[1]];
	let t46: u64 = ((((((arg0) as usize as u64)) as usize as *const u8)) as usize as u64);
	let t47 = [vdupq_n_u32((t46) as u32); 2];
	let t48 = [vdupq_n_u32(((t46) >> 32) as u32); 2];
	let t49: [uint32x4_t; 2] = [vaddq_u32(t47[0], t45[0]), vaddq_u32(t47[1], t45[1])];
	let t50: [uint32x4_t; 2] = [vcltq_u32(t49[0], t47[0]), vcltq_u32(t49[1], t47[1])];
	let t51: [uint32x4_t; 4] = [t49[0], t49[1], vadcq_u32(t48[0], vdupq_n_u32(0), t50[0]), vadcq_u32(t48[1], vdupq_n_u32(0), t50[1])];
	let t52 = [vdupq_n_u32(7u32); 2];
	let t53: [uint32x4_t; 2] = [vandq_u32(t51[0], t52[0]), vandq_u32(t51[1], t52[1])];
	let t54: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s)), vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(x1s))];
	let t55: [uint32x4_t; 2] = [t54[0], t54[1]];
	let t56: u64 = ((arg0) as usize as u64);
	let t57 = [vdupq_n_u32((t56) as u32); 2];
	let t58 = [vdupq_n_u32(((t56) >> 32) as u32); 2];
	let t59: [uint32x4_t; 2] = [vaddq_u32(t57[0], t55[0]), vaddq_u32(t57[1], t55[1])];
	let t60: [uint32x4_t; 2] = [vcltq_u32(t59[0], t57[0]), vcltq_u32(t59[1], t57[1])];
	let t61: [uint32x4_t; 4] = [t59[0], t59[1], vadcq_u32(t58[0], vdupq_n_u32(0), t60[0]), vadcq_u32(t58[1], vdupq_n_u32(0), t60[1])];
	let t62: [uint32x4_t; 2] = [vcltq_u32(t61[0], t53[0]), vcltq_u32(t61[1], t53[1])];
	x3 = [vsubq_u32(t61[0], t53[0]), vsubq_u32(t61[1], t53[1]), vsbcq_u32(t61[2], vdupq_n_u32(0), t62[0]), vsbcq_u32(t61[3], vdupq_n_u32(0), t62[1])];
	let t63 = words2([x3[0], x3[1]]);
	let t64 = words2([x3[2], x3[3]]);
	let t65 = bits(&live);
	let t66 = t65.trailing_zeros() as usize % 8;
	let t67: [usize; 8] = [{ let j = if t65 >> 0 & 1 != 0 { 0 } else { t66 }; ((t64[j] as u64) << 32 | t63[j] as u64) as usize }, { let j = if t65 >> 1 & 1 != 0 { 1 } else { t66 }; ((t64[j] as u64) << 32 | t63[j] as u64) as usize }, { let j = if t65 >> 2 & 1 != 0 { 2 } else { t66 }; ((t64[j] as u64) << 32 | t63[j] as u64) as usize }, { let j = if t65 >> 3 & 1 != 0 { 3 } else { t66 }; ((t64[j] as u64) << 32 | t63[j] as u64) as usize }, { let j = if t65 >> 4 & 1 != 0 { 4 } else { t66 }; ((t64[j] as u64) << 32 | t63[j] as u64) as usize }, { let j = if t65 >> 5 & 1 != 0 { 5 } else { t66 }; ((t64[j] as u64) << 32 | t63[j] as u64) as usize }, { let j = if t65 >> 6 & 1 != 0 { 6 } else { t66 }; ((t64[j] as u64) << 32 | t63[j] as u64) as usize }, { let j = if t65 >> 7 & 1 != 0 { 7 } else { t66 }; ((t64[j] as u64) << 32 | t63[j] as u64) as usize }];
	let t68: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s)), vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(x1s))];
	let t69: [uint32x4_t; 2] = [t68[0], t68[1]];
	let t70: u64 = ((((((arg0) as usize as u64)) as usize as *const u8)) as usize as u64);
	let t71 = [vdupq_n_u32((t70) as u32); 2];
	let t72 = [vdupq_n_u32(((t70) >> 32) as u32); 2];
	let t73: [uint32x4_t; 2] = [vaddq_u32(t71[0], t69[0]), vaddq_u32(t71[1], t69[1])];
	let t74: [uint32x4_t; 2] = [vcltq_u32(t73[0], t71[0]), vcltq_u32(t73[1], t71[1])];
	let t75: [uint32x4_t; 4] = [t73[0], t73[1], vadcq_u32(t72[0], vdupq_n_u32(0), t74[0]), vadcq_u32(t72[1], vdupq_n_u32(0), t74[1])];
	let t76: [uint32x4_t; 2] = [vandq_u32(t75[0], t52[0]), vandq_u32(t75[1], t52[1])];
	let t77 = [vdupq_n_u32(8u32); 2];
	x4 = [vmulq_u32(t76[0], t77[0]), vmulq_u32(t76[1], t77[1])];
	let mut t78 = [vdupq_n_u32(0); 4];
	{ let v = (t67[0] as *const u64).read_unaligned(); t78[0] = vsetq_lane_u32::<0>(v as u32, t78[0]); t78[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t78[2]); }
	{ let v = (t67[1] as *const u64).read_unaligned(); t78[0] = vsetq_lane_u32::<1>(v as u32, t78[0]); t78[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t78[2]); }
	{ let v = (t67[2] as *const u64).read_unaligned(); t78[0] = vsetq_lane_u32::<2>(v as u32, t78[0]); t78[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t78[2]); }
	{ let v = (t67[3] as *const u64).read_unaligned(); t78[0] = vsetq_lane_u32::<3>(v as u32, t78[0]); t78[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t78[2]); }
	{ let v = (t67[4] as *const u64).read_unaligned(); t78[1] = vsetq_lane_u32::<0>(v as u32, t78[1]); t78[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t78[3]); }
	{ let v = (t67[5] as *const u64).read_unaligned(); t78[1] = vsetq_lane_u32::<1>(v as u32, t78[1]); t78[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t78[3]); }
	{ let v = (t67[6] as *const u64).read_unaligned(); t78[1] = vsetq_lane_u32::<2>(v as u32, t78[1]); t78[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t78[3]); }
	{ let v = (t67[7] as *const u64).read_unaligned(); t78[1] = vsetq_lane_u32::<3>(v as u32, t78[1]); t78[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t78[3]); }
	let t79: [uint32x4_t; 2] = [x4[0], x4[1]];
	let t80: [uint32x4_t; 2] = [vandq_u32(t79[0], vdupq_n_u32(63)), vandq_u32(t79[1], vdupq_n_u32(63))];
	x5 = [vorrq_u32(vshlq_u32(t78[0], vnegq_s32(vreinterpretq_s32_u32(t80[0]))), vshlq_u32(t78[2], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t80[0])))), vorrq_u32(vshlq_u32(t78[1], vnegq_s32(vreinterpretq_s32_u32(t80[1]))), vshlq_u32(t78[3], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t80[1])))), vshlq_u32(t78[2], vnegq_s32(vreinterpretq_s32_u32(t80[0]))), vshlq_u32(t78[3], vnegq_s32(vreinterpretq_s32_u32(t80[1])))];
	let t81 = [vdupq_n_u32(0u32); 2];
	let t82: [uint32x4_t; 2] = [vcneq_u32(x4[0], t81[0]), vcneq_u32(x4[1], t81[1])];
	let t83 = [vdupq_n_u32((x2).wrapping_mul(8u32)); 2];
	let t84: [uint32x4_t; 2] = [vaddq_u32(x4[0], t83[0]), vaddq_u32(x4[1], t83[1])];
	let t85 = [vdupq_n_u32(64u32); 2];
	let t86: [uint32x4_t; 2] = [vcgtq_u32(t84[0], t85[0]), vcgtq_u32(t84[1], t85[1])];
	let t87: [uint32x4_t; 2] = [vandq_u32(t82[0], t86[0]), vandq_u32(t82[1], t86[1])];
	let mut t88 = [vdupq_n_u32(0); 4];
	let t89: [uint32x4_t; 2] = [vandq_u32(live[0], t87[0]), vandq_u32(live[1], t87[1])];
	let t90: [uint32x4_t; 2] = [vbicq_u32(live[0], t87[0]), vbicq_u32(live[1], t87[1])];
	{
		let t91: u64 = (1u64).wrapping_mul(8u64);
		let t92 = [vdupq_n_u32((t91) as u32); 2];
		let t93 = [vdupq_n_u32(((t91) >> 32) as u32); 2];
		let t94: [uint32x4_t; 2] = [vaddq_u32(x3[0], t92[0]), vaddq_u32(x3[1], t92[1])];
		let t95: [uint32x4_t; 2] = [vcltq_u32(t94[0], x3[0]), vcltq_u32(t94[1], x3[1])];
		let t96: [uint32x4_t; 4] = [t94[0], t94[1], vadcq_u32(x3[2], t93[0], t95[0]), vadcq_u32(x3[3], t93[1], t95[1])];
		let t97: [usize; 8] = core::array::from_fn(|j| t67[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let mut t98 = [vdupq_n_u32(0); 4];
		{ let v = (t97[0] as *const u64).read_unaligned(); t98[0] = vsetq_lane_u32::<0>(v as u32, t98[0]); t98[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t98[2]); }
		{ let v = (t97[1] as *const u64).read_unaligned(); t98[0] = vsetq_lane_u32::<1>(v as u32, t98[0]); t98[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t98[2]); }
		{ let v = (t97[2] as *const u64).read_unaligned(); t98[0] = vsetq_lane_u32::<2>(v as u32, t98[0]); t98[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t98[2]); }
		{ let v = (t97[3] as *const u64).read_unaligned(); t98[0] = vsetq_lane_u32::<3>(v as u32, t98[0]); t98[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t98[2]); }
		{ let v = (t97[4] as *const u64).read_unaligned(); t98[1] = vsetq_lane_u32::<0>(v as u32, t98[1]); t98[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t98[3]); }
		{ let v = (t97[5] as *const u64).read_unaligned(); t98[1] = vsetq_lane_u32::<1>(v as u32, t98[1]); t98[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t98[3]); }
		{ let v = (t97[6] as *const u64).read_unaligned(); t98[1] = vsetq_lane_u32::<2>(v as u32, t98[1]); t98[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t98[3]); }
		{ let v = (t97[7] as *const u64).read_unaligned(); t98[1] = vsetq_lane_u32::<3>(v as u32, t98[1]); t98[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t98[3]); }
		let t99: [uint32x4_t; 2] = [vsubq_u32(t85[0], x4[0]), vsubq_u32(t85[1], x4[1])];
		let t100: [uint32x4_t; 2] = [t99[0], t99[1]];
		let t101: [uint32x4_t; 2] = [vandq_u32(t100[0], vdupq_n_u32(63)), vandq_u32(t100[1], vdupq_n_u32(63))];
		let t102: [uint32x4_t; 4] = [vshlq_u32(t98[0], vreinterpretq_s32_u32(t101[0])), vshlq_u32(t98[1], vreinterpretq_s32_u32(t101[1])), vorrq_u32(vshlq_u32(t98[2], vreinterpretq_s32_u32(t101[0])), vshlq_u32(t98[0], vsubq_s32(vreinterpretq_s32_u32(t101[0]), vdupq_n_s32(32)))), vorrq_u32(vshlq_u32(t98[3], vreinterpretq_s32_u32(t101[1])), vshlq_u32(t98[1], vsubq_s32(vreinterpretq_s32_u32(t101[1]), vdupq_n_s32(32))))];
		let t103: [uint32x4_t; 4] = [vorrq_u32(x5[0], t102[0]), vorrq_u32(x5[1], t102[1]), vorrq_u32(x5[2], t102[2]), vorrq_u32(x5[3], t102[3])];
		t88 = [vbslq_u32(t89[0], t103[0], t88[0]), vbslq_u32(t89[1], t103[1], t88[1]), vbslq_u32(t89[0], t103[2], t88[2]), vbslq_u32(t89[1], t103[3], t88[3])];
	}
	{
		t88 = [vbslq_u32(t90[0], x5[0], t88[0]), vbslq_u32(t90[1], x5[1], t88[1]), vbslq_u32(t90[0], x5[2], t88[2]), vbslq_u32(t90[1], x5[3], t88[3])];
	}
	res = t88;
	return res;
}

/// `wide_part`.
#[inline(always)]
unsafe fn b6_i_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: u32) -> [uint32x4_t; 4] {
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	let t0: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x0), vld1q_u32(LANE[1].as_ptr()))];
	let t1: [uint32x4_t; 2] = [vshlq_u32(t0[0], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))), vshlq_u32(t0[1], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32)))];
	let t2 = [vdupq_n_u32(255u32); 2];
	let t3: [uint32x4_t; 2] = [vandq_u32(t0[0], t2[0]), vandq_u32(t0[1], t2[1])];
	let t4: [uint32x4_t; 2] = [vmulq_u32(t1[0], vdupq_n_u32(1000)), vmulq_u32(t1[1], vdupq_n_u32(1000))];
	let t5: [uint32x4_t; 2] = [vmulhiq_u32(t1[0], vdupq_n_u32(1000)), vmulhiq_u32(t1[1], vdupq_n_u32(1000))];
	let t6: [uint32x4_t; 2] = [vaddq_u32(t4[0], t3[0]), vaddq_u32(t4[1], t3[1])];
	let t7: [uint32x4_t; 2] = [vcltq_u32(t6[0], t4[0]), vcltq_u32(t6[1], t4[1])];
	res = [t6[0], t6[1], vadcq_u32(t5[0], vdupq_n_u32(0), t7[0]), vadcq_u32(t5[1], vdupq_n_u32(0), t7[1])];
	return res;
}

/// `wide_part`.
#[inline(always)]
unsafe fn b6_u8_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: u32) -> [uint32x4_t; 4] {
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	let t0: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32((x0 & 255u32)), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32((x0 & 255u32)), vld1q_u32(LANE[1].as_ptr()))];
	let t1: [uint32x4_t; 2] = [t0[0], t0[1]];
	let t2: u64 = ((((((((x0 >> 8)) as u64)).wrapping_mul(1000u64)) as usize as *const u8)) as usize as u64);
	let t3 = [vdupq_n_u32((t2) as u32); 2];
	let t4 = [vdupq_n_u32(((t2) >> 32) as u32); 2];
	let t5: [uint32x4_t; 2] = [vaddq_u32(t3[0], t1[0]), vaddq_u32(t3[1], t1[1])];
	let t6: [uint32x4_t; 2] = [vcltq_u32(t5[0], t3[0]), vcltq_u32(t5[1], t3[1])];
	let t7: [uint32x4_t; 4] = [t5[0], t5[1], vadcq_u32(t4[0], vdupq_n_u32(0), t6[0]), vadcq_u32(t4[1], vdupq_n_u32(0), t6[1])];
	res = [t7[0], t7[1], t7[2], t7[3]];
	return res;
}

/// `wide_rare`.
#[inline(always)]
unsafe fn b7_ss_f(l: &Launch, lid0: u32, x0: u64, x1: u32) -> u64 {
	let mut x2: u64 = 0;
	let mut x3: u32 = 0;
	let mut live = [vdupq_n_u32(u32::MAX); 2];
	let mut res: u64 = 0;
	x2 = x0;
	x3 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x3) < (((x1) & (15u32))))) { break; }
		x2 = ((x2).wrapping_mul(31u64)).wrapping_add(((x3) as u64));
		x3 = (x3).wrapping_add(2u32);
	}
	res = x2;
	return res;
}

/// `wide_rare`.
#[inline(always)]
unsafe fn b7_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: [uint32x4_t; 4], x1: [uint32x4_t; 2]) -> [uint32x4_t; 4] {
	let mut x3: u32 = 0;
	let mut x2 = [Z; 4];
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	x2 = x0;
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words2(x1);
				let mut x1_j: u32 = t3[j];
				let t4 = words4(x2);
				let mut x2_j: u64 = ((t4[8 + j] as u64) << 32 | t4[j] as u64);
				let mut x3_j: u32 = x3;
				loop {
					if !(((x3_j) < (((x1_j) & (15u32))))) { break; }
					x2_j = ((x2_j).wrapping_mul(31u64)).wrapping_add(((x3_j) as u64));
					x3_j = (x3_j).wrapping_add(2u32);
				}
				let mut t5 = words4(x2);
				t5[j] = x2_j as u32;
				t5[8 + j] = (x2_j as u64 >> 32) as u32;
				x2 = regs4(t5);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t6 = [vdupq_n_u32(15u32); 2];
		let t7: [uint32x4_t; 2] = [vandq_u32(x1[0], t6[0]), vandq_u32(x1[1], t6[1])];
		let t8 = [vdupq_n_u32(x3); 2];
		let t9: [uint32x4_t; 2] = [vcltq_u32(t8[0], t7[0]), vcltq_u32(t8[1], t7[1])];
		t0 = [vandq_u32(t0[0], t9[0]), vandq_u32(t0[1], t9[1])];
		if !(any(&t0)) { break; }
		let t10 = [vdupq_n_u32(31u32); 2];
		let t11: [uint32x4_t; 2] = [vmulhiq_u32(x2[0], t10[0]), vmulhiq_u32(x2[1], t10[1])];
		let t12: [uint32x4_t; 4] = [vmulq_u32(x2[0], t10[0]), vmulq_u32(x2[1], t10[1]), vmlaq_u32(t11[0], t10[0], x2[2]), vmlaq_u32(t11[1], t10[1], x2[3])];
		let t13: u64 = ((x3) as u64);
		let t14 = [vdupq_n_u32((t13) as u32); 2];
		let t15 = [vdupq_n_u32(((t13) >> 32) as u32); 2];
		let t16: [uint32x4_t; 2] = [vaddq_u32(t12[0], t14[0]), vaddq_u32(t12[1], t14[1])];
		let t17: [uint32x4_t; 2] = [vcltq_u32(t16[0], t12[0]), vcltq_u32(t16[1], t12[1])];
		let t18: [uint32x4_t; 4] = [t16[0], t16[1], vadcq_u32(t12[2], t15[0], t17[0]), vadcq_u32(t12[3], t15[1], t17[1])];
		x2 = [vbslq_u32(t0[0], t18[0], x2[0]), vbslq_u32(t0[1], t18[1], x2[1]), vbslq_u32(t0[0], t18[2], x2[2]), vbslq_u32(t0[1], t18[3], x2[3])];
		let t19: [uint32x4_t; 2] = [vandq_u32(t0[0], live[0]), vandq_u32(t0[1], live[1])];
		x3 = (x3).wrapping_add(2u32);
	}
	res = x2;
	return res;
}

/// `ukl_mask64`.
#[inline(always)]
unsafe fn b8_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (64u32)) {
		t0 = !(0u64);
	} else {
		t0 = ((1u64).wrapping_shl((((x0) as u64)) as u32)).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// The group `l.group`'s threads, 8 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn wide_lanes_w8(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let arg3: *const u8 = (*argv.add(3) as *const *const u8).read_unaligned();
	let x4: *const u8 = *argv.add(4);
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let x6: u32 = (*argv.add(6) as *const u32).read_unaligned();
	let mut t447: bool = !(arg5).is_null();
	if t447 {
		let mut t448: bool = ((l.group[0]) >= ((arg5.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t448 {
			t448 = ((l.group[1]) >= ((arg5.wrapping_add(((((x6).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t449: bool = t448;
		if !t449 {
			t449 = ((l.group[2]) >= ((arg5.wrapping_add(((((x6).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t447 = t449;
	}
	if t447 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 8 <= n {
		let mut live = [vdupq_n_u32(u32::MAX); 2];
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2r3sg_p(l, lid0, [vdupq_n_u32(u32::MAX); 2], arg0, arg1, arg2, arg3, x4);
		}
		lid0 += 8;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t450: [uint32x4_t; 2] = [vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[0].as_ptr())), vdupq_n_u32(n)), vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[1].as_ptr())), vdupq_n_u32(n))];
		let mut live = t450;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2r3sg_p(l, lid0, live, arg0, arg1, arg2, arg3, x4);
		}
	}
}
