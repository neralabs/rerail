//! `exits_lanes` at 8 lanes (2 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `exits_lanes_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgis_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32, x8: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
    let a1: u32 = (x5.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	let mut x15: u32 = 0;
	let [mut x9, mut x11, mut x12, mut x14, mut x16, mut x13_0, mut x13_4, mut x13_8, mut x13_12, mut x13_16] = [[Z; 2]; 10];
	let mut x10 = [Z; 4];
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
		let mut t4: [uint32x4_t; 2];
		if all(&live) {
			let t5 = (arg0 as *const u32).add((gid0) as usize);
			t4 = [vld1q_u32(t5.add(0)), vld1q_u32(t5.add(4))];
		} else {
			let t6 = vdupq_n_u32(maxv_on(&live, &t0));
			let t7: [uint32x4_t; 2] = [vbslq_u32(live[0], t0[0], t6), vbslq_u32(live[1], t0[1], t6)];
			let t8 = arg0 as *const u32;
			let mut t9 = [vdupq_n_u32(0); 2];
			t9[0] = vld1q_lane_u32::<0>(t8.add(vgetq_lane_u32::<0>(t7[0]) as usize), t9[0]);
			t9[0] = vld1q_lane_u32::<1>(t8.add(vgetq_lane_u32::<1>(t7[0]) as usize), t9[0]);
			t9[0] = vld1q_lane_u32::<2>(t8.add(vgetq_lane_u32::<2>(t7[0]) as usize), t9[0]);
			t9[0] = vld1q_lane_u32::<3>(t8.add(vgetq_lane_u32::<3>(t7[0]) as usize), t9[0]);
			t9[1] = vld1q_lane_u32::<0>(t8.add(vgetq_lane_u32::<0>(t7[1]) as usize), t9[1]);
			t9[1] = vld1q_lane_u32::<1>(t8.add(vgetq_lane_u32::<1>(t7[1]) as usize), t9[1]);
			t9[1] = vld1q_lane_u32::<2>(t8.add(vgetq_lane_u32::<2>(t7[1]) as usize), t9[1]);
			t9[1] = vld1q_lane_u32::<3>(t8.add(vgetq_lane_u32::<3>(t7[1]) as usize), t9[1]);
			t4 = t9;
		}
		x9 = t4;
		let t10 = b1_r1sl_p(l, lid0, live, arg1, a1, x9);
		if ((gid0.wrapping_mul(4u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
			let t11 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32)) as usize);
			let t12 = (4u32) as usize;
			let mut t13w = 0u32;
			let t13 = core::hint::black_box(&raw mut t13w);
			vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t11.add(0 * t12), t13), t10[0]);
			vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t11.add(1 * t12), t13), t10[0]);
			vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t11.add(2 * t12), t13), t10[0]);
			vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t11.add(3 * t12), t13), t10[0]);
			vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t11.add(4 * t12), t13), t10[1]);
			vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t11.add(5 * t12), t13), t10[1]);
			vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t11.add(6 * t12), t13), t10[1]);
			vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t11.add(7 * t12), t13), t10[1]);
		} else {
			let t14: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
			let mut t15w = 0u32;
			let t15 = core::hint::black_box(&raw mut t15w);
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t14[0]) as usize), t15).write(vgetq_lane_u32::<0>(t10[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t14[0]) as usize), t15).write(vgetq_lane_u32::<1>(t10[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t14[0]) as usize), t15).write(vgetq_lane_u32::<2>(t10[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t14[0]) as usize), t15).write(vgetq_lane_u32::<3>(t10[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t14[1]) as usize), t15).write(vgetq_lane_u32::<0>(t10[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t14[1]) as usize), t15).write(vgetq_lane_u32::<1>(t10[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t14[1]) as usize), t15).write(vgetq_lane_u32::<2>(t10[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t14[1]) as usize), t15).write(vgetq_lane_u32::<3>(t10[1]));
		}
		let t16: [uint32x4_t; 2] = [vmulq_u32(x9[0], vdupq_n_u32(977)), vmulq_u32(x9[1], vdupq_n_u32(977))];
		let t17: [uint32x4_t; 2] = [vmulhiq_u32(x9[0], vdupq_n_u32(977)), vmulhiq_u32(x9[1], vdupq_n_u32(977))];
		x10 = [t16[0], t16[1], t17[0], t17[1]];
		x11 = b2_ssl_p(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u32, x10);
		x12 = b3_r3nl_p(l, lid0, live, arg3, gid0.wrapping_mul(16u32), 16u32, x10);
		let t18 = [vdupq_n_u32(100u32); 2];
		let t19: [uint32x4_t; 2] = [vmulq_u32(x11[0], t18[0]), vmulq_u32(x11[1], t18[1])];
		let t20: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(16u32))];
		let t21: [uint32x4_t; 2] = [vsubq_u32(x12[0], t20[0]), vsubq_u32(x12[1], t20[1])];
		let t22: [uint32x4_t; 2] = [vaddq_u32(t19[0], t21[0]), vaddq_u32(t19[1], t21[1])];
		if ((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
			let t23 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as usize);
			let t24 = (4u32) as usize;
			let mut t25w = 0u32;
			let t25 = core::hint::black_box(&raw mut t25w);
			vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t23.add(0 * t24), t25), t22[0]);
			vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t23.add(1 * t24), t25), t22[0]);
			vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t23.add(2 * t24), t25), t22[0]);
			vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t23.add(3 * t24), t25), t22[0]);
			vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t23.add(4 * t24), t25), t22[1]);
			vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t23.add(5 * t24), t25), t22[1]);
			vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t23.add(6 * t24), t25), t22[1]);
			vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t23.add(7 * t24), t25), t22[1]);
		} else {
			let t26: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
			let mut t27w = 0u32;
			let t27 = core::hint::black_box(&raw mut t27w);
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t26[0]) as usize), t27).write(vgetq_lane_u32::<0>(t22[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t26[0]) as usize), t27).write(vgetq_lane_u32::<1>(t22[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t26[0]) as usize), t27).write(vgetq_lane_u32::<2>(t22[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t26[0]) as usize), t27).write(vgetq_lane_u32::<3>(t22[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t26[1]) as usize), t27).write(vgetq_lane_u32::<0>(t22[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t26[1]) as usize), t27).write(vgetq_lane_u32::<1>(t22[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t26[1]) as usize), t27).write(vgetq_lane_u32::<2>(t22[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t26[1]) as usize), t27).write(vgetq_lane_u32::<3>(t22[1]));
		}
		let t28 = b4_l_p(l, lid0, live, x9);
		let t29: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[1].as_ptr()))];
		let t30 = vdupq_n_u32(maxv_on(&live, &t29));
		let t31: [uint32x4_t; 2] = [vbslq_u32(live[0], t29[0], t30), vbslq_u32(live[1], t29[1], t30)];
		let mut t32 = [vdupq_n_u32(0); 2];
		let t33 = minv(&t31);
		if t33 == maxv(&t31) {
			t32 = [vdupq_n_u32(((((t28.as_ptr() as *const u8) as *const u8).add(t33 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t32[0] = vsetq_lane_u32::<0>(((((t28.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t31[0]) as usize * 20) as *const u32).read_unaligned() as u32), t32[0]);
			t32[0] = vsetq_lane_u32::<1>(((((t28.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t31[0]) as usize * 20) as *const u32).read_unaligned() as u32), t32[0]);
			t32[0] = vsetq_lane_u32::<2>(((((t28.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t31[0]) as usize * 20) as *const u32).read_unaligned() as u32), t32[0]);
			t32[0] = vsetq_lane_u32::<3>(((((t28.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t31[0]) as usize * 20) as *const u32).read_unaligned() as u32), t32[0]);
			t32[1] = vsetq_lane_u32::<0>(((((t28.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t31[1]) as usize * 20) as *const u32).read_unaligned() as u32), t32[1]);
			t32[1] = vsetq_lane_u32::<1>(((((t28.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t31[1]) as usize * 20) as *const u32).read_unaligned() as u32), t32[1]);
			t32[1] = vsetq_lane_u32::<2>(((((t28.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t31[1]) as usize * 20) as *const u32).read_unaligned() as u32), t32[1]);
			t32[1] = vsetq_lane_u32::<3>(((((t28.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t31[1]) as usize * 20) as *const u32).read_unaligned() as u32), t32[1]);
		}
		x13_0 = t32;
		let t34 = vdupq_n_u32(maxv_on(&live, &t29));
		let t35: [uint32x4_t; 2] = [vbslq_u32(live[0], t29[0], t34), vbslq_u32(live[1], t29[1], t34)];
		let mut t36 = [vdupq_n_u32(0); 2];
		let t37 = minv(&t35);
		if t37 == maxv(&t35) {
			t36 = [vdupq_n_u32(((((t28.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(t37 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t36[0] = vsetq_lane_u32::<0>(((((t28.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t35[0]) as usize * 20) as *const u32).read_unaligned() as u32), t36[0]);
			t36[0] = vsetq_lane_u32::<1>(((((t28.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t35[0]) as usize * 20) as *const u32).read_unaligned() as u32), t36[0]);
			t36[0] = vsetq_lane_u32::<2>(((((t28.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t35[0]) as usize * 20) as *const u32).read_unaligned() as u32), t36[0]);
			t36[0] = vsetq_lane_u32::<3>(((((t28.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t35[0]) as usize * 20) as *const u32).read_unaligned() as u32), t36[0]);
			t36[1] = vsetq_lane_u32::<0>(((((t28.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t35[1]) as usize * 20) as *const u32).read_unaligned() as u32), t36[1]);
			t36[1] = vsetq_lane_u32::<1>(((((t28.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t35[1]) as usize * 20) as *const u32).read_unaligned() as u32), t36[1]);
			t36[1] = vsetq_lane_u32::<2>(((((t28.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t35[1]) as usize * 20) as *const u32).read_unaligned() as u32), t36[1]);
			t36[1] = vsetq_lane_u32::<3>(((((t28.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t35[1]) as usize * 20) as *const u32).read_unaligned() as u32), t36[1]);
		}
		x13_4 = t36;
		let t38 = vdupq_n_u32(maxv_on(&live, &t29));
		let t39: [uint32x4_t; 2] = [vbslq_u32(live[0], t29[0], t38), vbslq_u32(live[1], t29[1], t38)];
		let mut t40 = [vdupq_n_u32(0); 2];
		let t41 = minv(&t39);
		if t41 == maxv(&t39) {
			t40 = [vdupq_n_u32(((((t28.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(t41 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t40[0] = vsetq_lane_u32::<0>(((((t28.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t39[0]) as usize * 20) as *const u32).read_unaligned() as u32), t40[0]);
			t40[0] = vsetq_lane_u32::<1>(((((t28.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t39[0]) as usize * 20) as *const u32).read_unaligned() as u32), t40[0]);
			t40[0] = vsetq_lane_u32::<2>(((((t28.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t39[0]) as usize * 20) as *const u32).read_unaligned() as u32), t40[0]);
			t40[0] = vsetq_lane_u32::<3>(((((t28.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t39[0]) as usize * 20) as *const u32).read_unaligned() as u32), t40[0]);
			t40[1] = vsetq_lane_u32::<0>(((((t28.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t39[1]) as usize * 20) as *const u32).read_unaligned() as u32), t40[1]);
			t40[1] = vsetq_lane_u32::<1>(((((t28.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t39[1]) as usize * 20) as *const u32).read_unaligned() as u32), t40[1]);
			t40[1] = vsetq_lane_u32::<2>(((((t28.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t39[1]) as usize * 20) as *const u32).read_unaligned() as u32), t40[1]);
			t40[1] = vsetq_lane_u32::<3>(((((t28.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t39[1]) as usize * 20) as *const u32).read_unaligned() as u32), t40[1]);
		}
		x13_8 = t40;
		let t42 = vdupq_n_u32(maxv_on(&live, &t29));
		let t43: [uint32x4_t; 2] = [vbslq_u32(live[0], t29[0], t42), vbslq_u32(live[1], t29[1], t42)];
		let mut t44 = [vdupq_n_u32(0); 2];
		let t45 = minv(&t43);
		if t45 == maxv(&t43) {
			t44 = [vdupq_n_u32(((((t28.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(t45 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t44[0] = vsetq_lane_u32::<0>(((((t28.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<0>(t43[0]) as usize * 20) as *const u32).read_unaligned() as u32), t44[0]);
			t44[0] = vsetq_lane_u32::<1>(((((t28.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<1>(t43[0]) as usize * 20) as *const u32).read_unaligned() as u32), t44[0]);
			t44[0] = vsetq_lane_u32::<2>(((((t28.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<2>(t43[0]) as usize * 20) as *const u32).read_unaligned() as u32), t44[0]);
			t44[0] = vsetq_lane_u32::<3>(((((t28.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<3>(t43[0]) as usize * 20) as *const u32).read_unaligned() as u32), t44[0]);
			t44[1] = vsetq_lane_u32::<0>(((((t28.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<0>(t43[1]) as usize * 20) as *const u32).read_unaligned() as u32), t44[1]);
			t44[1] = vsetq_lane_u32::<1>(((((t28.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<1>(t43[1]) as usize * 20) as *const u32).read_unaligned() as u32), t44[1]);
			t44[1] = vsetq_lane_u32::<2>(((((t28.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<2>(t43[1]) as usize * 20) as *const u32).read_unaligned() as u32), t44[1]);
			t44[1] = vsetq_lane_u32::<3>(((((t28.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<3>(t43[1]) as usize * 20) as *const u32).read_unaligned() as u32), t44[1]);
		}
		x13_12 = t44;
		let t46 = vdupq_n_u32(maxv_on(&live, &t29));
		let t47: [uint32x4_t; 2] = [vbslq_u32(live[0], t29[0], t46), vbslq_u32(live[1], t29[1], t46)];
		let mut t48 = [vdupq_n_u32(0); 2];
		let t49 = minv(&t47);
		if t49 == maxv(&t47) {
			t48 = [vdupq_n_u32(((((t28.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(t49 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t48[0] = vsetq_lane_u32::<0>(((((t28.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<0>(t47[0]) as usize * 20) as *const u32).read_unaligned() as u32), t48[0]);
			t48[0] = vsetq_lane_u32::<1>(((((t28.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<1>(t47[0]) as usize * 20) as *const u32).read_unaligned() as u32), t48[0]);
			t48[0] = vsetq_lane_u32::<2>(((((t28.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<2>(t47[0]) as usize * 20) as *const u32).read_unaligned() as u32), t48[0]);
			t48[0] = vsetq_lane_u32::<3>(((((t28.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<3>(t47[0]) as usize * 20) as *const u32).read_unaligned() as u32), t48[0]);
			t48[1] = vsetq_lane_u32::<0>(((((t28.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<0>(t47[1]) as usize * 20) as *const u32).read_unaligned() as u32), t48[1]);
			t48[1] = vsetq_lane_u32::<1>(((((t28.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<1>(t47[1]) as usize * 20) as *const u32).read_unaligned() as u32), t48[1]);
			t48[1] = vsetq_lane_u32::<2>(((((t28.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<2>(t47[1]) as usize * 20) as *const u32).read_unaligned() as u32), t48[1]);
			t48[1] = vsetq_lane_u32::<3>(((((t28.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<3>(t47[1]) as usize * 20) as *const u32).read_unaligned() as u32), t48[1]);
		}
		x13_16 = t48;
		let t50: [uint32x4_t; 2] = [vsubq_u32(x13_4[0], x13_0[0]), vsubq_u32(x13_4[1], x13_0[1])];
		let t51 = [vdupq_n_u32(2u32); 2];
		let t52: [uint32x4_t; 2] = [vmulq_u32(t51[0], t50[0]), vmulq_u32(t51[1], t50[1])];
		let t53: [uint32x4_t; 2] = [vaddq_u32(x13_12[0], t52[0]), vaddq_u32(x13_12[1], t52[1])];
		let t54 = [vdupq_n_u32(16u32); 2];
		let t55: [uint32x4_t; 2] = [vmulq_u32(t54[0], x13_8[0]), vmulq_u32(t54[1], x13_8[1])];
		let t56: [uint32x4_t; 2] = [vaddq_u32(t53[0], t55[0]), vaddq_u32(t53[1], t55[1])];
		let t57 = [vdupq_n_u32(64u32); 2];
		let t58: [uint32x4_t; 2] = [vmulq_u32(t57[0], x13_16[0]), vmulq_u32(t57[1], x13_16[1])];
		let t59: [uint32x4_t; 2] = [vaddq_u32(t56[0], t58[0]), vaddq_u32(t56[1], t58[1])];
		if ((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
			let t60 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as usize);
			let t61 = (4u32) as usize;
			let mut t62w = 0u32;
			let t62 = core::hint::black_box(&raw mut t62w);
			vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t60.add(0 * t61), t62), t59[0]);
			vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t60.add(1 * t61), t62), t59[0]);
			vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t60.add(2 * t61), t62), t59[0]);
			vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t60.add(3 * t61), t62), t59[0]);
			vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t60.add(4 * t61), t62), t59[1]);
			vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t60.add(5 * t61), t62), t59[1]);
			vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t60.add(6 * t61), t62), t59[1]);
			vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t60.add(7 * t61), t62), t59[1]);
		} else {
			let t63: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
			let mut t64w = 0u32;
			let t64 = core::hint::black_box(&raw mut t64w);
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t63[0]) as usize), t64).write(vgetq_lane_u32::<0>(t59[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t63[0]) as usize), t64).write(vgetq_lane_u32::<1>(t59[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t63[0]) as usize), t64).write(vgetq_lane_u32::<2>(t59[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t63[0]) as usize), t64).write(vgetq_lane_u32::<3>(t59[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t63[1]) as usize), t64).write(vgetq_lane_u32::<0>(t59[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t63[1]) as usize), t64).write(vgetq_lane_u32::<1>(t59[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t63[1]) as usize), t64).write(vgetq_lane_u32::<2>(t59[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t63[1]) as usize), t64).write(vgetq_lane_u32::<3>(t59[1]));
		}
		let t65: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[1].as_ptr()))];
		x14 = [vsubq_u32(t0[0], t65[0]), vsubq_u32(t0[1], t65[1])];
		x15 = b5_ssil_p(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u32, x7, x9);
		let t66: [uint32x4_t; 2] = [vmulq_u32(t54[0], x14[0]), vmulq_u32(t54[1], x14[1])];
		let t67 = [vdupq_n_u32(10u32); 2];
		let t68: [uint32x4_t; 2] = [vaddq_u32(t66[0], t67[0]), vaddq_u32(t66[1], t67[1])];
		let t69 = b6_r3lil_p(l, lid0, live, arg3, t68, x7, x9);
		x15 = (x15).wrapping_add(t69);
		x16 = [vdupq_n_u32(((-2i32) as u32)); 2];
		let t70 = [vdupq_n_u32(0u32); 2];
		let t71: [uint32x4_t; 2] = [vceqq_u32(t65[0], t70[0]), vceqq_u32(t65[1], t70[1])];
		let t72: [uint32x4_t; 2] = [vandq_u32(live[0], t71[0]), vandq_u32(live[1], t71[1])];
		{
			let t73: *const u8 = arg2.wrapping_add((((((2u32).wrapping_mul(a1)).wrapping_mul(x8)) as u64)).wrapping_mul(4u64) as usize);
			let t74 = b7_sss_p(l, lid0, t72, t73, a1, (((5u32).wrapping_mul(x8)).wrapping_add(3u32)).checked_rem(a1).unwrap_or(0));
			x16 = [vbslq_u32(t72[0], t74[0], x16[0]), vbslq_u32(t72[1], t74[1], x16[1])];
		}
		let t75 = [vdupq_n_u32(x15); 2];
		let t76: [uint32x4_t; 2] = [vaddq_u32(x16[0], t75[0]), vaddq_u32(x16[1], t75[1])];
		if ((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
			let t77 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as usize);
			let t78 = (4u32) as usize;
			let mut t79w = 0u32;
			let t79 = core::hint::black_box(&raw mut t79w);
			vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t77.add(0 * t78), t79), t76[0]);
			vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t77.add(1 * t78), t79), t76[0]);
			vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t77.add(2 * t78), t79), t76[0]);
			vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t77.add(3 * t78), t79), t76[0]);
			vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t77.add(4 * t78), t79), t76[1]);
			vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t77.add(5 * t78), t79), t76[1]);
			vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t77.add(6 * t78), t79), t76[1]);
			vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t77.add(7 * t78), t79), t76[1]);
		} else {
			let t80: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
			let mut t81w = 0u32;
			let t81 = core::hint::black_box(&raw mut t81w);
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t80[0]) as usize), t81).write(vgetq_lane_u32::<0>(t76[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t80[0]) as usize), t81).write(vgetq_lane_u32::<1>(t76[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t80[0]) as usize), t81).write(vgetq_lane_u32::<2>(t76[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t80[0]) as usize), t81).write(vgetq_lane_u32::<3>(t76[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t80[1]) as usize), t81).write(vgetq_lane_u32::<0>(t76[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t80[1]) as usize), t81).write(vgetq_lane_u32::<1>(t76[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t80[1]) as usize), t81).write(vgetq_lane_u32::<2>(t76[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t80[1]) as usize), t81).write(vgetq_lane_u32::<3>(t76[1]));
		}
	}
}

/// `exits_lanes_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgis_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32, x8: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
    let a1: u32 = (x5.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	let mut x15: u32 = 0;
	let [mut x9, mut x11, mut x12, mut x14, mut x16, mut x13_0, mut x13_4, mut x13_8, mut x13_12, mut x13_16] = [[Z; 2]; 10];
	let mut x10 = [Z; 4];
	let mut live = [vdupq_n_u32(u32::MAX); 2];
	if ((gid0) as u64 + 7) < ((a0) as u64) {
		let t0 = (arg0 as *const u32).add((gid0) as usize);
		x9 = [vld1q_u32(t0.add(0)), vld1q_u32(t0.add(4))];
		let t1 = b1_r1sl_f(l, lid0, arg1, a1, x9);
		if ((gid0.wrapping_mul(4u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
			let t2 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32)) as usize);
			let t3 = (4u32) as usize;
			vst1q_lane_u32::<0>(t2.add(0 * t3), t1[0]);
			vst1q_lane_u32::<1>(t2.add(1 * t3), t1[0]);
			vst1q_lane_u32::<2>(t2.add(2 * t3), t1[0]);
			vst1q_lane_u32::<3>(t2.add(3 * t3), t1[0]);
			vst1q_lane_u32::<0>(t2.add(4 * t3), t1[1]);
			vst1q_lane_u32::<1>(t2.add(5 * t3), t1[1]);
			vst1q_lane_u32::<2>(t2.add(6 * t3), t1[1]);
			vst1q_lane_u32::<3>(t2.add(7 * t3), t1[1]);
		} else {
			let t4: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
			(arg4 as *mut u32).add(vgetq_lane_u32::<0>(t4[0]) as usize).write(vgetq_lane_u32::<0>(t1[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<1>(t4[0]) as usize).write(vgetq_lane_u32::<1>(t1[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<2>(t4[0]) as usize).write(vgetq_lane_u32::<2>(t1[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<3>(t4[0]) as usize).write(vgetq_lane_u32::<3>(t1[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<0>(t4[1]) as usize).write(vgetq_lane_u32::<0>(t1[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<1>(t4[1]) as usize).write(vgetq_lane_u32::<1>(t1[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<2>(t4[1]) as usize).write(vgetq_lane_u32::<2>(t1[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<3>(t4[1]) as usize).write(vgetq_lane_u32::<3>(t1[1]));
		}
		let t5: [uint32x4_t; 2] = [vmulq_u32(x9[0], vdupq_n_u32(977)), vmulq_u32(x9[1], vdupq_n_u32(977))];
		let t6: [uint32x4_t; 2] = [vmulhiq_u32(x9[0], vdupq_n_u32(977)), vmulhiq_u32(x9[1], vdupq_n_u32(977))];
		x10 = [t5[0], t5[1], t6[0], t6[1]];
		x11 = b2_ssl_f(l, lid0, ((0u64) as u64 as usize as *const u8), 0u32, x10);
		x12 = b3_r3nl_f(l, lid0, arg3, gid0.wrapping_mul(16u32), 16u32, x10);
		let t7 = [vdupq_n_u32(100u32); 2];
		let t8: [uint32x4_t; 2] = [vmulq_u32(x11[0], t7[0]), vmulq_u32(x11[1], t7[1])];
		let t9: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(16u32))];
		let t10: [uint32x4_t; 2] = [vsubq_u32(x12[0], t9[0]), vsubq_u32(x12[1], t9[1])];
		let t11: [uint32x4_t; 2] = [vaddq_u32(t8[0], t10[0]), vaddq_u32(t8[1], t10[1])];
		if ((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
			let t12 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as usize);
			let t13 = (4u32) as usize;
			vst1q_lane_u32::<0>(t12.add(0 * t13), t11[0]);
			vst1q_lane_u32::<1>(t12.add(1 * t13), t11[0]);
			vst1q_lane_u32::<2>(t12.add(2 * t13), t11[0]);
			vst1q_lane_u32::<3>(t12.add(3 * t13), t11[0]);
			vst1q_lane_u32::<0>(t12.add(4 * t13), t11[1]);
			vst1q_lane_u32::<1>(t12.add(5 * t13), t11[1]);
			vst1q_lane_u32::<2>(t12.add(6 * t13), t11[1]);
			vst1q_lane_u32::<3>(t12.add(7 * t13), t11[1]);
		} else {
			let t14: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
			(arg4 as *mut u32).add(vgetq_lane_u32::<0>(t14[0]) as usize).write(vgetq_lane_u32::<0>(t11[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<1>(t14[0]) as usize).write(vgetq_lane_u32::<1>(t11[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<2>(t14[0]) as usize).write(vgetq_lane_u32::<2>(t11[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<3>(t14[0]) as usize).write(vgetq_lane_u32::<3>(t11[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<0>(t14[1]) as usize).write(vgetq_lane_u32::<0>(t11[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<1>(t14[1]) as usize).write(vgetq_lane_u32::<1>(t11[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<2>(t14[1]) as usize).write(vgetq_lane_u32::<2>(t11[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<3>(t14[1]) as usize).write(vgetq_lane_u32::<3>(t11[1]));
		}
		let t15 = b4_l_f(l, lid0, x9);
		let t16: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[1].as_ptr()))];
		let mut t17 = [vdupq_n_u32(0); 2];
		let t18 = minv(&t16);
		if t18 == maxv(&t16) {
			t17 = [vdupq_n_u32(((((t15.as_ptr() as *const u8) as *const u8).add(t18 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t17[0] = vsetq_lane_u32::<0>(((((t15.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t17[0]);
			t17[0] = vsetq_lane_u32::<1>(((((t15.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t17[0]);
			t17[0] = vsetq_lane_u32::<2>(((((t15.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t17[0]);
			t17[0] = vsetq_lane_u32::<3>(((((t15.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t17[0]);
			t17[1] = vsetq_lane_u32::<0>(((((t15.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t17[1]);
			t17[1] = vsetq_lane_u32::<1>(((((t15.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t17[1]);
			t17[1] = vsetq_lane_u32::<2>(((((t15.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t17[1]);
			t17[1] = vsetq_lane_u32::<3>(((((t15.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t17[1]);
		}
		x13_0 = t17;
		let mut t19 = [vdupq_n_u32(0); 2];
		let t20 = minv(&t16);
		if t20 == maxv(&t16) {
			t19 = [vdupq_n_u32(((((t15.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(t20 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t19[0] = vsetq_lane_u32::<0>(((((t15.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t19[0]);
			t19[0] = vsetq_lane_u32::<1>(((((t15.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t19[0]);
			t19[0] = vsetq_lane_u32::<2>(((((t15.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t19[0]);
			t19[0] = vsetq_lane_u32::<3>(((((t15.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t19[0]);
			t19[1] = vsetq_lane_u32::<0>(((((t15.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t19[1]);
			t19[1] = vsetq_lane_u32::<1>(((((t15.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t19[1]);
			t19[1] = vsetq_lane_u32::<2>(((((t15.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t19[1]);
			t19[1] = vsetq_lane_u32::<3>(((((t15.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t19[1]);
		}
		x13_4 = t19;
		let mut t21 = [vdupq_n_u32(0); 2];
		let t22 = minv(&t16);
		if t22 == maxv(&t16) {
			t21 = [vdupq_n_u32(((((t15.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(t22 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t21[0] = vsetq_lane_u32::<0>(((((t15.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t21[0]);
			t21[0] = vsetq_lane_u32::<1>(((((t15.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t21[0]);
			t21[0] = vsetq_lane_u32::<2>(((((t15.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t21[0]);
			t21[0] = vsetq_lane_u32::<3>(((((t15.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t21[0]);
			t21[1] = vsetq_lane_u32::<0>(((((t15.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t21[1]);
			t21[1] = vsetq_lane_u32::<1>(((((t15.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t21[1]);
			t21[1] = vsetq_lane_u32::<2>(((((t15.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t21[1]);
			t21[1] = vsetq_lane_u32::<3>(((((t15.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t21[1]);
		}
		x13_8 = t21;
		let mut t23 = [vdupq_n_u32(0); 2];
		let t24 = minv(&t16);
		if t24 == maxv(&t16) {
			t23 = [vdupq_n_u32(((((t15.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(t24 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t23[0] = vsetq_lane_u32::<0>(((((t15.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<0>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t23[0]);
			t23[0] = vsetq_lane_u32::<1>(((((t15.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<1>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t23[0]);
			t23[0] = vsetq_lane_u32::<2>(((((t15.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<2>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t23[0]);
			t23[0] = vsetq_lane_u32::<3>(((((t15.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<3>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t23[0]);
			t23[1] = vsetq_lane_u32::<0>(((((t15.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<0>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t23[1]);
			t23[1] = vsetq_lane_u32::<1>(((((t15.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<1>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t23[1]);
			t23[1] = vsetq_lane_u32::<2>(((((t15.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<2>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t23[1]);
			t23[1] = vsetq_lane_u32::<3>(((((t15.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<3>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t23[1]);
		}
		x13_12 = t23;
		let mut t25 = [vdupq_n_u32(0); 2];
		let t26 = minv(&t16);
		if t26 == maxv(&t16) {
			t25 = [vdupq_n_u32(((((t15.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(t26 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t25[0] = vsetq_lane_u32::<0>(((((t15.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<0>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t25[0]);
			t25[0] = vsetq_lane_u32::<1>(((((t15.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<1>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t25[0]);
			t25[0] = vsetq_lane_u32::<2>(((((t15.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<2>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t25[0]);
			t25[0] = vsetq_lane_u32::<3>(((((t15.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<3>(t16[0]) as usize * 20) as *const u32).read_unaligned() as u32), t25[0]);
			t25[1] = vsetq_lane_u32::<0>(((((t15.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<0>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t25[1]);
			t25[1] = vsetq_lane_u32::<1>(((((t15.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<1>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t25[1]);
			t25[1] = vsetq_lane_u32::<2>(((((t15.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<2>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t25[1]);
			t25[1] = vsetq_lane_u32::<3>(((((t15.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<3>(t16[1]) as usize * 20) as *const u32).read_unaligned() as u32), t25[1]);
		}
		x13_16 = t25;
		let t27: [uint32x4_t; 2] = [vsubq_u32(x13_4[0], x13_0[0]), vsubq_u32(x13_4[1], x13_0[1])];
		let t28 = [vdupq_n_u32(2u32); 2];
		let t29: [uint32x4_t; 2] = [vmulq_u32(t28[0], t27[0]), vmulq_u32(t28[1], t27[1])];
		let t30: [uint32x4_t; 2] = [vaddq_u32(x13_12[0], t29[0]), vaddq_u32(x13_12[1], t29[1])];
		let t31 = [vdupq_n_u32(16u32); 2];
		let t32: [uint32x4_t; 2] = [vmulq_u32(t31[0], x13_8[0]), vmulq_u32(t31[1], x13_8[1])];
		let t33: [uint32x4_t; 2] = [vaddq_u32(t30[0], t32[0]), vaddq_u32(t30[1], t32[1])];
		let t34 = [vdupq_n_u32(64u32); 2];
		let t35: [uint32x4_t; 2] = [vmulq_u32(t34[0], x13_16[0]), vmulq_u32(t34[1], x13_16[1])];
		let t36: [uint32x4_t; 2] = [vaddq_u32(t33[0], t35[0]), vaddq_u32(t33[1], t35[1])];
		if ((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
			let t37 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as usize);
			let t38 = (4u32) as usize;
			vst1q_lane_u32::<0>(t37.add(0 * t38), t36[0]);
			vst1q_lane_u32::<1>(t37.add(1 * t38), t36[0]);
			vst1q_lane_u32::<2>(t37.add(2 * t38), t36[0]);
			vst1q_lane_u32::<3>(t37.add(3 * t38), t36[0]);
			vst1q_lane_u32::<0>(t37.add(4 * t38), t36[1]);
			vst1q_lane_u32::<1>(t37.add(5 * t38), t36[1]);
			vst1q_lane_u32::<2>(t37.add(6 * t38), t36[1]);
			vst1q_lane_u32::<3>(t37.add(7 * t38), t36[1]);
		} else {
			let t39: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
			(arg4 as *mut u32).add(vgetq_lane_u32::<0>(t39[0]) as usize).write(vgetq_lane_u32::<0>(t36[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<1>(t39[0]) as usize).write(vgetq_lane_u32::<1>(t36[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<2>(t39[0]) as usize).write(vgetq_lane_u32::<2>(t36[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<3>(t39[0]) as usize).write(vgetq_lane_u32::<3>(t36[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<0>(t39[1]) as usize).write(vgetq_lane_u32::<0>(t36[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<1>(t39[1]) as usize).write(vgetq_lane_u32::<1>(t36[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<2>(t39[1]) as usize).write(vgetq_lane_u32::<2>(t36[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<3>(t39[1]) as usize).write(vgetq_lane_u32::<3>(t36[1]));
		}
		let t40: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
		let t41: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[1].as_ptr()))];
		x14 = [vsubq_u32(t40[0], t41[0]), vsubq_u32(t40[1], t41[1])];
		x15 = b5_ssil_f(l, lid0, ((0u64) as u64 as usize as *const u8), 0u32, x7, x9);
		let t42: [uint32x4_t; 2] = [vmulq_u32(t31[0], x14[0]), vmulq_u32(t31[1], x14[1])];
		let t43 = [vdupq_n_u32(10u32); 2];
		let t44: [uint32x4_t; 2] = [vaddq_u32(t42[0], t43[0]), vaddq_u32(t42[1], t43[1])];
		let t45 = b6_r3lil_f(l, lid0, arg3, t44, x7, x9);
		x15 = (x15).wrapping_add(t45);
		x16 = [vdupq_n_u32(((-2i32) as u32)); 2];
		if (((x7) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x7) as u64) || ((0u32) as u64) > ((x7) as u64 + 7))) {
		} else if false {
			let t46: *const u8 = arg2.wrapping_add((((((2u32).wrapping_mul(a1)).wrapping_mul(x8)) as u64)).wrapping_mul(4u64) as usize);
			x16 = b7_sss_f(l, lid0, t46, a1, (((5u32).wrapping_mul(x8)).wrapping_add(3u32)).checked_rem(a1).unwrap_or(0));
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t47 = [vdupq_n_u32(0u32); 2];
			let t48: [uint32x4_t; 2] = [vceqq_u32(t41[0], t47[0]), vceqq_u32(t41[1], t47[1])];
			let t49: [uint32x4_t; 2] = [vandq_u32(live[0], t48[0]), vandq_u32(live[1], t48[1])];
			{
				let t50: *const u8 = arg2.wrapping_add((((((2u32).wrapping_mul(a1)).wrapping_mul(x8)) as u64)).wrapping_mul(4u64) as usize);
				let t51 = b7_sss_p(l, lid0, t49, t50, a1, (((5u32).wrapping_mul(x8)).wrapping_add(3u32)).checked_rem(a1).unwrap_or(0));
				x16 = [vbslq_u32(t49[0], t51[0], x16[0]), vbslq_u32(t49[1], t51[1], x16[1])];
			}
		}
		let t52 = [vdupq_n_u32(x15); 2];
		let t53: [uint32x4_t; 2] = [vaddq_u32(x16[0], t52[0]), vaddq_u32(x16[1], t52[1])];
		if ((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
			let t54 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as usize);
			let t55 = (4u32) as usize;
			vst1q_lane_u32::<0>(t54.add(0 * t55), t53[0]);
			vst1q_lane_u32::<1>(t54.add(1 * t55), t53[0]);
			vst1q_lane_u32::<2>(t54.add(2 * t55), t53[0]);
			vst1q_lane_u32::<3>(t54.add(3 * t55), t53[0]);
			vst1q_lane_u32::<0>(t54.add(4 * t55), t53[1]);
			vst1q_lane_u32::<1>(t54.add(5 * t55), t53[1]);
			vst1q_lane_u32::<2>(t54.add(6 * t55), t53[1]);
			vst1q_lane_u32::<3>(t54.add(7 * t55), t53[1]);
		} else {
			let t56: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
			(arg4 as *mut u32).add(vgetq_lane_u32::<0>(t56[0]) as usize).write(vgetq_lane_u32::<0>(t53[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<1>(t56[0]) as usize).write(vgetq_lane_u32::<1>(t53[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<2>(t56[0]) as usize).write(vgetq_lane_u32::<2>(t53[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<3>(t56[0]) as usize).write(vgetq_lane_u32::<3>(t53[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<0>(t56[1]) as usize).write(vgetq_lane_u32::<0>(t53[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<1>(t56[1]) as usize).write(vgetq_lane_u32::<1>(t53[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<2>(t56[1]) as usize).write(vgetq_lane_u32::<2>(t53[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<3>(t56[1]) as usize).write(vgetq_lane_u32::<3>(t53[1]));
		}
	} else if (((gid0) as u64 + 7) <= u32::MAX as u64 && ((gid0) as u64) >= ((a0) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t57: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
		let t58 = [vdupq_n_u32(a0); 2];
		let t59: [uint32x4_t; 2] = [vcgeq_u32(t57[0], t58[0]), vcgeq_u32(t57[1], t58[1])];
		let t60: [uint32x4_t; 2] = [vandq_u32(live[0], t59[0]), vandq_u32(live[1], t59[1])];
		{
			live = [vbicq_u32(live[0], t60[0]), vbicq_u32(live[1], t60[1])];
		}
		if any(&live) {
			let mut t61: [uint32x4_t; 2];
			if all(&live) {
				let t62 = (arg0 as *const u32).add((gid0) as usize);
				t61 = [vld1q_u32(t62.add(0)), vld1q_u32(t62.add(4))];
			} else {
				let t63 = vdupq_n_u32(maxv_on(&live, &t57));
				let t64: [uint32x4_t; 2] = [vbslq_u32(live[0], t57[0], t63), vbslq_u32(live[1], t57[1], t63)];
				let t65 = arg0 as *const u32;
				let mut t66 = [vdupq_n_u32(0); 2];
				t66[0] = vld1q_lane_u32::<0>(t65.add(vgetq_lane_u32::<0>(t64[0]) as usize), t66[0]);
				t66[0] = vld1q_lane_u32::<1>(t65.add(vgetq_lane_u32::<1>(t64[0]) as usize), t66[0]);
				t66[0] = vld1q_lane_u32::<2>(t65.add(vgetq_lane_u32::<2>(t64[0]) as usize), t66[0]);
				t66[0] = vld1q_lane_u32::<3>(t65.add(vgetq_lane_u32::<3>(t64[0]) as usize), t66[0]);
				t66[1] = vld1q_lane_u32::<0>(t65.add(vgetq_lane_u32::<0>(t64[1]) as usize), t66[1]);
				t66[1] = vld1q_lane_u32::<1>(t65.add(vgetq_lane_u32::<1>(t64[1]) as usize), t66[1]);
				t66[1] = vld1q_lane_u32::<2>(t65.add(vgetq_lane_u32::<2>(t64[1]) as usize), t66[1]);
				t66[1] = vld1q_lane_u32::<3>(t65.add(vgetq_lane_u32::<3>(t64[1]) as usize), t66[1]);
				t61 = t66;
			}
			x9 = t61;
			let t67 = b1_r1sl_p(l, lid0, live, arg1, a1, x9);
			if ((gid0.wrapping_mul(4u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
				let t68 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32)) as usize);
				let t69 = (4u32) as usize;
				let mut t70w = 0u32;
				let t70 = core::hint::black_box(&raw mut t70w);
				vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t68.add(0 * t69), t70), t67[0]);
				vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t68.add(1 * t69), t70), t67[0]);
				vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t68.add(2 * t69), t70), t67[0]);
				vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t68.add(3 * t69), t70), t67[0]);
				vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t68.add(4 * t69), t70), t67[1]);
				vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t68.add(5 * t69), t70), t67[1]);
				vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t68.add(6 * t69), t70), t67[1]);
				vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t68.add(7 * t69), t70), t67[1]);
			} else {
				let t71: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
				let mut t72w = 0u32;
				let t72 = core::hint::black_box(&raw mut t72w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t71[0]) as usize), t72).write(vgetq_lane_u32::<0>(t67[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t71[0]) as usize), t72).write(vgetq_lane_u32::<1>(t67[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t71[0]) as usize), t72).write(vgetq_lane_u32::<2>(t67[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t71[0]) as usize), t72).write(vgetq_lane_u32::<3>(t67[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t71[1]) as usize), t72).write(vgetq_lane_u32::<0>(t67[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t71[1]) as usize), t72).write(vgetq_lane_u32::<1>(t67[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t71[1]) as usize), t72).write(vgetq_lane_u32::<2>(t67[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t71[1]) as usize), t72).write(vgetq_lane_u32::<3>(t67[1]));
			}
			let t73: [uint32x4_t; 2] = [vmulq_u32(x9[0], vdupq_n_u32(977)), vmulq_u32(x9[1], vdupq_n_u32(977))];
			let t74: [uint32x4_t; 2] = [vmulhiq_u32(x9[0], vdupq_n_u32(977)), vmulhiq_u32(x9[1], vdupq_n_u32(977))];
			x10 = [t73[0], t73[1], t74[0], t74[1]];
			x11 = b2_ssl_p(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u32, x10);
			x12 = b3_r3nl_p(l, lid0, live, arg3, gid0.wrapping_mul(16u32), 16u32, x10);
			let t75 = [vdupq_n_u32(100u32); 2];
			let t76: [uint32x4_t; 2] = [vmulq_u32(x11[0], t75[0]), vmulq_u32(x11[1], t75[1])];
			let t77: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(16u32))];
			let t78: [uint32x4_t; 2] = [vsubq_u32(x12[0], t77[0]), vsubq_u32(x12[1], t77[1])];
			let t79: [uint32x4_t; 2] = [vaddq_u32(t76[0], t78[0]), vaddq_u32(t76[1], t78[1])];
			if ((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
				let t80 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as usize);
				let t81 = (4u32) as usize;
				let mut t82w = 0u32;
				let t82 = core::hint::black_box(&raw mut t82w);
				vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t80.add(0 * t81), t82), t79[0]);
				vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t80.add(1 * t81), t82), t79[0]);
				vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t80.add(2 * t81), t82), t79[0]);
				vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t80.add(3 * t81), t82), t79[0]);
				vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t80.add(4 * t81), t82), t79[1]);
				vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t80.add(5 * t81), t82), t79[1]);
				vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t80.add(6 * t81), t82), t79[1]);
				vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t80.add(7 * t81), t82), t79[1]);
			} else {
				let t83: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
				let mut t84w = 0u32;
				let t84 = core::hint::black_box(&raw mut t84w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t83[0]) as usize), t84).write(vgetq_lane_u32::<0>(t79[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t83[0]) as usize), t84).write(vgetq_lane_u32::<1>(t79[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t83[0]) as usize), t84).write(vgetq_lane_u32::<2>(t79[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t83[0]) as usize), t84).write(vgetq_lane_u32::<3>(t79[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t83[1]) as usize), t84).write(vgetq_lane_u32::<0>(t79[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t83[1]) as usize), t84).write(vgetq_lane_u32::<1>(t79[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t83[1]) as usize), t84).write(vgetq_lane_u32::<2>(t79[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t83[1]) as usize), t84).write(vgetq_lane_u32::<3>(t79[1]));
			}
			let t85 = b4_l_p(l, lid0, live, x9);
			let t86: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[1].as_ptr()))];
			let t87 = vdupq_n_u32(maxv_on(&live, &t86));
			let t88: [uint32x4_t; 2] = [vbslq_u32(live[0], t86[0], t87), vbslq_u32(live[1], t86[1], t87)];
			let mut t89 = [vdupq_n_u32(0); 2];
			let t90 = minv(&t88);
			if t90 == maxv(&t88) {
				t89 = [vdupq_n_u32(((((t85.as_ptr() as *const u8) as *const u8).add(t90 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
			} else {
				t89[0] = vsetq_lane_u32::<0>(((((t85.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t88[0]) as usize * 20) as *const u32).read_unaligned() as u32), t89[0]);
				t89[0] = vsetq_lane_u32::<1>(((((t85.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t88[0]) as usize * 20) as *const u32).read_unaligned() as u32), t89[0]);
				t89[0] = vsetq_lane_u32::<2>(((((t85.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t88[0]) as usize * 20) as *const u32).read_unaligned() as u32), t89[0]);
				t89[0] = vsetq_lane_u32::<3>(((((t85.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t88[0]) as usize * 20) as *const u32).read_unaligned() as u32), t89[0]);
				t89[1] = vsetq_lane_u32::<0>(((((t85.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t88[1]) as usize * 20) as *const u32).read_unaligned() as u32), t89[1]);
				t89[1] = vsetq_lane_u32::<1>(((((t85.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t88[1]) as usize * 20) as *const u32).read_unaligned() as u32), t89[1]);
				t89[1] = vsetq_lane_u32::<2>(((((t85.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t88[1]) as usize * 20) as *const u32).read_unaligned() as u32), t89[1]);
				t89[1] = vsetq_lane_u32::<3>(((((t85.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t88[1]) as usize * 20) as *const u32).read_unaligned() as u32), t89[1]);
			}
			x13_0 = t89;
			let t91 = vdupq_n_u32(maxv_on(&live, &t86));
			let t92: [uint32x4_t; 2] = [vbslq_u32(live[0], t86[0], t91), vbslq_u32(live[1], t86[1], t91)];
			let mut t93 = [vdupq_n_u32(0); 2];
			let t94 = minv(&t92);
			if t94 == maxv(&t92) {
				t93 = [vdupq_n_u32(((((t85.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(t94 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
			} else {
				t93[0] = vsetq_lane_u32::<0>(((((t85.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t92[0]) as usize * 20) as *const u32).read_unaligned() as u32), t93[0]);
				t93[0] = vsetq_lane_u32::<1>(((((t85.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t92[0]) as usize * 20) as *const u32).read_unaligned() as u32), t93[0]);
				t93[0] = vsetq_lane_u32::<2>(((((t85.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t92[0]) as usize * 20) as *const u32).read_unaligned() as u32), t93[0]);
				t93[0] = vsetq_lane_u32::<3>(((((t85.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t92[0]) as usize * 20) as *const u32).read_unaligned() as u32), t93[0]);
				t93[1] = vsetq_lane_u32::<0>(((((t85.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t92[1]) as usize * 20) as *const u32).read_unaligned() as u32), t93[1]);
				t93[1] = vsetq_lane_u32::<1>(((((t85.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t92[1]) as usize * 20) as *const u32).read_unaligned() as u32), t93[1]);
				t93[1] = vsetq_lane_u32::<2>(((((t85.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t92[1]) as usize * 20) as *const u32).read_unaligned() as u32), t93[1]);
				t93[1] = vsetq_lane_u32::<3>(((((t85.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t92[1]) as usize * 20) as *const u32).read_unaligned() as u32), t93[1]);
			}
			x13_4 = t93;
			let t95 = vdupq_n_u32(maxv_on(&live, &t86));
			let t96: [uint32x4_t; 2] = [vbslq_u32(live[0], t86[0], t95), vbslq_u32(live[1], t86[1], t95)];
			let mut t97 = [vdupq_n_u32(0); 2];
			let t98 = minv(&t96);
			if t98 == maxv(&t96) {
				t97 = [vdupq_n_u32(((((t85.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(t98 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
			} else {
				t97[0] = vsetq_lane_u32::<0>(((((t85.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t96[0]) as usize * 20) as *const u32).read_unaligned() as u32), t97[0]);
				t97[0] = vsetq_lane_u32::<1>(((((t85.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t96[0]) as usize * 20) as *const u32).read_unaligned() as u32), t97[0]);
				t97[0] = vsetq_lane_u32::<2>(((((t85.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t96[0]) as usize * 20) as *const u32).read_unaligned() as u32), t97[0]);
				t97[0] = vsetq_lane_u32::<3>(((((t85.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t96[0]) as usize * 20) as *const u32).read_unaligned() as u32), t97[0]);
				t97[1] = vsetq_lane_u32::<0>(((((t85.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t96[1]) as usize * 20) as *const u32).read_unaligned() as u32), t97[1]);
				t97[1] = vsetq_lane_u32::<1>(((((t85.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t96[1]) as usize * 20) as *const u32).read_unaligned() as u32), t97[1]);
				t97[1] = vsetq_lane_u32::<2>(((((t85.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t96[1]) as usize * 20) as *const u32).read_unaligned() as u32), t97[1]);
				t97[1] = vsetq_lane_u32::<3>(((((t85.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t96[1]) as usize * 20) as *const u32).read_unaligned() as u32), t97[1]);
			}
			x13_8 = t97;
			let t99 = vdupq_n_u32(maxv_on(&live, &t86));
			let t100: [uint32x4_t; 2] = [vbslq_u32(live[0], t86[0], t99), vbslq_u32(live[1], t86[1], t99)];
			let mut t101 = [vdupq_n_u32(0); 2];
			let t102 = minv(&t100);
			if t102 == maxv(&t100) {
				t101 = [vdupq_n_u32(((((t85.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(t102 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
			} else {
				t101[0] = vsetq_lane_u32::<0>(((((t85.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<0>(t100[0]) as usize * 20) as *const u32).read_unaligned() as u32), t101[0]);
				t101[0] = vsetq_lane_u32::<1>(((((t85.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<1>(t100[0]) as usize * 20) as *const u32).read_unaligned() as u32), t101[0]);
				t101[0] = vsetq_lane_u32::<2>(((((t85.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<2>(t100[0]) as usize * 20) as *const u32).read_unaligned() as u32), t101[0]);
				t101[0] = vsetq_lane_u32::<3>(((((t85.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<3>(t100[0]) as usize * 20) as *const u32).read_unaligned() as u32), t101[0]);
				t101[1] = vsetq_lane_u32::<0>(((((t85.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<0>(t100[1]) as usize * 20) as *const u32).read_unaligned() as u32), t101[1]);
				t101[1] = vsetq_lane_u32::<1>(((((t85.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<1>(t100[1]) as usize * 20) as *const u32).read_unaligned() as u32), t101[1]);
				t101[1] = vsetq_lane_u32::<2>(((((t85.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<2>(t100[1]) as usize * 20) as *const u32).read_unaligned() as u32), t101[1]);
				t101[1] = vsetq_lane_u32::<3>(((((t85.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<3>(t100[1]) as usize * 20) as *const u32).read_unaligned() as u32), t101[1]);
			}
			x13_12 = t101;
			let t103 = vdupq_n_u32(maxv_on(&live, &t86));
			let t104: [uint32x4_t; 2] = [vbslq_u32(live[0], t86[0], t103), vbslq_u32(live[1], t86[1], t103)];
			let mut t105 = [vdupq_n_u32(0); 2];
			let t106 = minv(&t104);
			if t106 == maxv(&t104) {
				t105 = [vdupq_n_u32(((((t85.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(t106 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
			} else {
				t105[0] = vsetq_lane_u32::<0>(((((t85.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<0>(t104[0]) as usize * 20) as *const u32).read_unaligned() as u32), t105[0]);
				t105[0] = vsetq_lane_u32::<1>(((((t85.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<1>(t104[0]) as usize * 20) as *const u32).read_unaligned() as u32), t105[0]);
				t105[0] = vsetq_lane_u32::<2>(((((t85.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<2>(t104[0]) as usize * 20) as *const u32).read_unaligned() as u32), t105[0]);
				t105[0] = vsetq_lane_u32::<3>(((((t85.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<3>(t104[0]) as usize * 20) as *const u32).read_unaligned() as u32), t105[0]);
				t105[1] = vsetq_lane_u32::<0>(((((t85.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<0>(t104[1]) as usize * 20) as *const u32).read_unaligned() as u32), t105[1]);
				t105[1] = vsetq_lane_u32::<1>(((((t85.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<1>(t104[1]) as usize * 20) as *const u32).read_unaligned() as u32), t105[1]);
				t105[1] = vsetq_lane_u32::<2>(((((t85.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<2>(t104[1]) as usize * 20) as *const u32).read_unaligned() as u32), t105[1]);
				t105[1] = vsetq_lane_u32::<3>(((((t85.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<3>(t104[1]) as usize * 20) as *const u32).read_unaligned() as u32), t105[1]);
			}
			x13_16 = t105;
			let t107: [uint32x4_t; 2] = [vsubq_u32(x13_4[0], x13_0[0]), vsubq_u32(x13_4[1], x13_0[1])];
			let t108 = [vdupq_n_u32(2u32); 2];
			let t109: [uint32x4_t; 2] = [vmulq_u32(t108[0], t107[0]), vmulq_u32(t108[1], t107[1])];
			let t110: [uint32x4_t; 2] = [vaddq_u32(x13_12[0], t109[0]), vaddq_u32(x13_12[1], t109[1])];
			let t111 = [vdupq_n_u32(16u32); 2];
			let t112: [uint32x4_t; 2] = [vmulq_u32(t111[0], x13_8[0]), vmulq_u32(t111[1], x13_8[1])];
			let t113: [uint32x4_t; 2] = [vaddq_u32(t110[0], t112[0]), vaddq_u32(t110[1], t112[1])];
			let t114 = [vdupq_n_u32(64u32); 2];
			let t115: [uint32x4_t; 2] = [vmulq_u32(t114[0], x13_16[0]), vmulq_u32(t114[1], x13_16[1])];
			let t116: [uint32x4_t; 2] = [vaddq_u32(t113[0], t115[0]), vaddq_u32(t113[1], t115[1])];
			if ((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
				let t117 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as usize);
				let t118 = (4u32) as usize;
				let mut t119w = 0u32;
				let t119 = core::hint::black_box(&raw mut t119w);
				vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t117.add(0 * t118), t119), t116[0]);
				vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t117.add(1 * t118), t119), t116[0]);
				vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t117.add(2 * t118), t119), t116[0]);
				vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t117.add(3 * t118), t119), t116[0]);
				vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t117.add(4 * t118), t119), t116[1]);
				vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t117.add(5 * t118), t119), t116[1]);
				vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t117.add(6 * t118), t119), t116[1]);
				vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t117.add(7 * t118), t119), t116[1]);
			} else {
				let t120: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
				let mut t121w = 0u32;
				let t121 = core::hint::black_box(&raw mut t121w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t120[0]) as usize), t121).write(vgetq_lane_u32::<0>(t116[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t120[0]) as usize), t121).write(vgetq_lane_u32::<1>(t116[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t120[0]) as usize), t121).write(vgetq_lane_u32::<2>(t116[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t120[0]) as usize), t121).write(vgetq_lane_u32::<3>(t116[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t120[1]) as usize), t121).write(vgetq_lane_u32::<0>(t116[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t120[1]) as usize), t121).write(vgetq_lane_u32::<1>(t116[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t120[1]) as usize), t121).write(vgetq_lane_u32::<2>(t116[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t120[1]) as usize), t121).write(vgetq_lane_u32::<3>(t116[1]));
			}
			let t122: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[1].as_ptr()))];
			x14 = [vsubq_u32(t57[0], t122[0]), vsubq_u32(t57[1], t122[1])];
			x15 = b5_ssil_p(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u32, x7, x9);
			let t123: [uint32x4_t; 2] = [vmulq_u32(t111[0], x14[0]), vmulq_u32(t111[1], x14[1])];
			let t124 = [vdupq_n_u32(10u32); 2];
			let t125: [uint32x4_t; 2] = [vaddq_u32(t123[0], t124[0]), vaddq_u32(t123[1], t124[1])];
			let t126 = b6_r3lil_p(l, lid0, live, arg3, t125, x7, x9);
			x15 = (x15).wrapping_add(t126);
			x16 = [vdupq_n_u32(((-2i32) as u32)); 2];
			let t127 = [vdupq_n_u32(0u32); 2];
			let t128: [uint32x4_t; 2] = [vceqq_u32(t122[0], t127[0]), vceqq_u32(t122[1], t127[1])];
			let t129: [uint32x4_t; 2] = [vandq_u32(live[0], t128[0]), vandq_u32(live[1], t128[1])];
			{
				let t130: *const u8 = arg2.wrapping_add((((((2u32).wrapping_mul(a1)).wrapping_mul(x8)) as u64)).wrapping_mul(4u64) as usize);
				let t131 = b7_sss_p(l, lid0, t129, t130, a1, (((5u32).wrapping_mul(x8)).wrapping_add(3u32)).checked_rem(a1).unwrap_or(0));
				x16 = [vbslq_u32(t129[0], t131[0], x16[0]), vbslq_u32(t129[1], t131[1], x16[1])];
			}
			let t132 = [vdupq_n_u32(x15); 2];
			let t133: [uint32x4_t; 2] = [vaddq_u32(x16[0], t132[0]), vaddq_u32(x16[1], t132[1])];
			if ((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
				let t134 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as usize);
				let t135 = (4u32) as usize;
				let mut t136w = 0u32;
				let t136 = core::hint::black_box(&raw mut t136w);
				vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t134.add(0 * t135), t136), t133[0]);
				vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t134.add(1 * t135), t136), t133[0]);
				vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t134.add(2 * t135), t136), t133[0]);
				vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t134.add(3 * t135), t136), t133[0]);
				vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t134.add(4 * t135), t136), t133[1]);
				vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t134.add(5 * t135), t136), t133[1]);
				vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t134.add(6 * t135), t136), t133[1]);
				vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t134.add(7 * t135), t136), t133[1]);
			} else {
				let t137: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
				let mut t138w = 0u32;
				let t138 = core::hint::black_box(&raw mut t138w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t137[0]) as usize), t138).write(vgetq_lane_u32::<0>(t133[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t137[0]) as usize), t138).write(vgetq_lane_u32::<1>(t133[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t137[0]) as usize), t138).write(vgetq_lane_u32::<2>(t133[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t137[0]) as usize), t138).write(vgetq_lane_u32::<3>(t133[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t137[1]) as usize), t138).write(vgetq_lane_u32::<0>(t133[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t137[1]) as usize), t138).write(vgetq_lane_u32::<1>(t133[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t137[1]) as usize), t138).write(vgetq_lane_u32::<2>(t133[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t137[1]) as usize), t138).write(vgetq_lane_u32::<3>(t133[1]));
			}
		}
	}
}

/// `find`.
#[inline(always)]
unsafe fn b1_r1sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg1: *const u8, x1: u32, x2: [uint32x4_t; 2]) -> [uint32x4_t; 2] {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = [vdupq_n_u32(if ((x3) < (x1)) { u32::MAX } else { 0 }); 2];
		t0 = [vandq_u32(t0[0], t1[0]), vandq_u32(t0[1], t1[1])];
		if !(any(&t0)) { break; }
		let t2 = [vdupq_n_u32((arg1.wrapping_add((((x3) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()); 2];
		let t3: [uint32x4_t; 2] = [vceqq_u32(t2[0], x2[0]), vceqq_u32(t2[1], x2[1])];
		let t4: [uint32x4_t; 2] = [vandq_u32(t0[0], t3[0]), vandq_u32(t0[1], t3[1])];
		{
			let t5 = [vdupq_n_u32(x3); 2];
			res = [vbslq_u32(t4[0], t5[0], res[0]), vbslq_u32(t4[1], t5[1], res[1])];
			live = [vbicq_u32(live[0], t4[0]), vbicq_u32(live[1], t4[1])];
		}
		let t6: [uint32x4_t; 2] = [vandq_u32(t0[0], live[0]), vandq_u32(t0[1], live[1])];
		let t7 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = [vandq_u32(t0[0], live[0]), vandq_u32(t0[1], live[1])];
	}
	if any(&live) {
		let t8 = [vdupq_n_u32(4294967295u32); 2];
		res = [vbslq_u32(live[0], t8[0], res[0]), vbslq_u32(live[1], t8[1], res[1])];
		live = [vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])];
	}
	res
}

/// `find`.
#[inline(always)]
unsafe fn b1_r1sl_f(l: &Launch, lid0: u32, arg1: *const u8, x1: u32, x2: [uint32x4_t; 2]) -> [uint32x4_t; 2] {
	let mut x3: u32 = 0;
	let mut live = [vdupq_n_u32(u32::MAX); 2];
	let mut res = [vdupq_n_u32(0); 2];
	x3 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = [vdupq_n_u32(if ((x3) < (x1)) { u32::MAX } else { 0 }); 2];
		t0 = [vandq_u32(t0[0], t1[0]), vandq_u32(t0[1], t1[1])];
		if !(any(&t0)) { break; }
		let t2 = [vdupq_n_u32((arg1.wrapping_add((((x3) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()); 2];
		let t3: [uint32x4_t; 2] = [vceqq_u32(t2[0], x2[0]), vceqq_u32(t2[1], x2[1])];
		let t4: [uint32x4_t; 2] = [vandq_u32(t0[0], t3[0]), vandq_u32(t0[1], t3[1])];
		{
			let t5 = [vdupq_n_u32(x3); 2];
			res = [vbslq_u32(t4[0], t5[0], res[0]), vbslq_u32(t4[1], t5[1], res[1])];
			live = [vbicq_u32(live[0], t4[0]), vbicq_u32(live[1], t4[1])];
		}
		let t6: [uint32x4_t; 2] = [vandq_u32(t0[0], live[0]), vandq_u32(t0[1], live[1])];
		let t7 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = [vandq_u32(t0[0], live[0]), vandq_u32(t0[1], live[1])];
	}
	if any(&live) {
		let t8 = [vdupq_n_u32(4294967295u32); 2];
		res = [vbslq_u32(live[0], t8[0], res[0]), vbslq_u32(live[1], t8[1], res[1])];
		live = [vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])];
	}
	res
}

/// `vput`.
#[inline(always)]
unsafe fn b2_ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: *const u8, mut x1: u32, mut x2: [uint32x4_t; 4]) -> [uint32x4_t; 2] {
	let t0 = [vdupq_n_u32(x1); 2];
	let mut x1_w: [uint32x4_t; 2] = t0;
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	if !any(&live) { return res; }
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = [vdupq_n_u32(128u32); 2];
		let t3: [uint32x4_t; 2] = [vlt64q_u32(x2[0], x2[2], t2[0], vdupq_n_u32(0)), vlt64q_u32(x2[1], x2[3], t2[1], vdupq_n_u32(0))];
		let t4: [uint32x4_t; 2] = [vmvnq_u32(t3[0]), vmvnq_u32(t3[1])];
		t1 = [vandq_u32(t1[0], t4[0]), vandq_u32(t1[1], t4[1])];
		if !(any(&t1)) { break; }
		if ((x0) != (((0u64) as u64 as usize as *const u8))) {
			let t5: [uint32x4_t; 4] = [vorrq_u32(x2[0], t2[0]), vorrq_u32(x2[1], t2[1]), x2[2], x2[3]];
			let t6: [uint32x4_t; 2] = [t5[0], t5[1]];
			let t7: [uint32x4_t; 2] = [vandq_u32(t6[0], vdupq_n_u32(255)), vandq_u32(t6[1], vdupq_n_u32(255))];
			let mut t8w = 0u64;
			let t8 = core::hint::black_box(&raw mut t8w) as *mut u8;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(t1[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[0]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<0>(t7[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(t1[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[0]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<1>(t7[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(t1[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[0]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<2>(t7[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(t1[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[0]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<3>(t7[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(t1[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[1]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<0>(t7[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(t1[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[1]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<1>(t7[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(t1[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[1]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<2>(t7[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(t1[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[1]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<3>(t7[1]) as u8));
		}
		let t9 = x1_w;
		x1_w = [vsubq_u32(x1_w[0], t1[0]), vsubq_u32(x1_w[1], t1[1])];
		let t10: [uint32x4_t; 2] = [vandq_u32(t1[0], live[0]), vandq_u32(t1[1], live[1])];
		let t11: [uint32x4_t; 4] = [vorrq_u32(vshrq_n_u32::<7>(x2[0]), vshlq_n_u32::<25>(x2[2])), vorrq_u32(vshrq_n_u32::<7>(x2[1]), vshlq_n_u32::<25>(x2[3])), vshrq_n_u32::<7>(x2[2]), vshrq_n_u32::<7>(x2[3])];
		x2 = [vbslq_u32(t10[0], t11[0], x2[0]), vbslq_u32(t10[1], t11[1], x2[1]), vbslq_u32(t10[0], t11[2], x2[2]), vbslq_u32(t10[1], t11[3], x2[3])];
	}
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t12: [uint32x4_t; 2] = [x2[0], x2[1]];
		let t13: [uint32x4_t; 2] = [vandq_u32(t12[0], vdupq_n_u32(255)), vandq_u32(t12[1], vdupq_n_u32(255))];
		let mut t14w = 0u64;
		let t14 = core::hint::black_box(&raw mut t14w) as *mut u8;
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[0]) as usize * 1) as *mut u8), t14).write_unaligned((vgetq_lane_u32::<0>(t13[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[0]) as usize * 1) as *mut u8), t14).write_unaligned((vgetq_lane_u32::<1>(t13[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[0]) as usize * 1) as *mut u8), t14).write_unaligned((vgetq_lane_u32::<2>(t13[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[0]) as usize * 1) as *mut u8), t14).write_unaligned((vgetq_lane_u32::<3>(t13[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[1]) as usize * 1) as *mut u8), t14).write_unaligned((vgetq_lane_u32::<0>(t13[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[1]) as usize * 1) as *mut u8), t14).write_unaligned((vgetq_lane_u32::<1>(t13[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[1]) as usize * 1) as *mut u8), t14).write_unaligned((vgetq_lane_u32::<2>(t13[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[1]) as usize * 1) as *mut u8), t14).write_unaligned((vgetq_lane_u32::<3>(t13[1]) as u8));
	}
	let t15 = [vdupq_n_u32(1u32); 2];
	res = [vaddq_u32(x1_w[0], t15[0]), vaddq_u32(x1_w[1], t15[1])];
	return res;
}

/// `vput`.
#[inline(always)]
unsafe fn b2_ssl_f(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, mut x2: [uint32x4_t; 4]) -> [uint32x4_t; 2] {
	let t0 = [vdupq_n_u32(x1); 2];
	let mut x1_w: [uint32x4_t; 2] = t0;
	let mut live = [vdupq_n_u32(u32::MAX); 2];
	let mut res = [vdupq_n_u32(0); 2];
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = [vdupq_n_u32(128u32); 2];
		let t3: [uint32x4_t; 2] = [vlt64q_u32(x2[0], x2[2], t2[0], vdupq_n_u32(0)), vlt64q_u32(x2[1], x2[3], t2[1], vdupq_n_u32(0))];
		let t4: [uint32x4_t; 2] = [vmvnq_u32(t3[0]), vmvnq_u32(t3[1])];
		t1 = [vandq_u32(t1[0], t4[0]), vandq_u32(t1[1], t4[1])];
		if !(any(&t1)) { break; }
		if ((x0) != (((0u64) as u64 as usize as *const u8))) {
			let t5: [uint32x4_t; 4] = [vorrq_u32(x2[0], t2[0]), vorrq_u32(x2[1], t2[1]), x2[2], x2[3]];
			let t6: [uint32x4_t; 2] = [t5[0], t5[1]];
			let t7: [uint32x4_t; 2] = [vandq_u32(t6[0], vdupq_n_u32(255)), vandq_u32(t6[1], vdupq_n_u32(255))];
			let mut t8w = 0u64;
			let t8 = core::hint::black_box(&raw mut t8w) as *mut u8;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(t1[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[0]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<0>(t7[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(t1[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[0]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<1>(t7[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(t1[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[0]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<2>(t7[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(t1[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[0]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<3>(t7[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(t1[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[1]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<0>(t7[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(t1[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[1]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<1>(t7[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(t1[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[1]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<2>(t7[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(t1[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[1]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<3>(t7[1]) as u8));
		}
		let t9 = x1_w;
		x1_w = [vsubq_u32(x1_w[0], t1[0]), vsubq_u32(x1_w[1], t1[1])];
		let t10: [uint32x4_t; 2] = [vandq_u32(t1[0], live[0]), vandq_u32(t1[1], live[1])];
		let t11: [uint32x4_t; 4] = [vorrq_u32(vshrq_n_u32::<7>(x2[0]), vshlq_n_u32::<25>(x2[2])), vorrq_u32(vshrq_n_u32::<7>(x2[1]), vshlq_n_u32::<25>(x2[3])), vshrq_n_u32::<7>(x2[2]), vshrq_n_u32::<7>(x2[3])];
		x2 = [vbslq_u32(t10[0], t11[0], x2[0]), vbslq_u32(t10[1], t11[1], x2[1]), vbslq_u32(t10[0], t11[2], x2[2]), vbslq_u32(t10[1], t11[3], x2[3])];
	}
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t12: [uint32x4_t; 2] = [x2[0], x2[1]];
		let t13: [uint32x4_t; 2] = [vandq_u32(t12[0], vdupq_n_u32(255)), vandq_u32(t12[1], vdupq_n_u32(255))];
		let mut t14w = 0u64;
		let t14 = core::hint::black_box(&raw mut t14w) as *mut u8;
		((x0 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[0]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<0>(t13[0]) as u8));
		((x0 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[0]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<1>(t13[0]) as u8));
		((x0 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[0]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<2>(t13[0]) as u8));
		((x0 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[0]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<3>(t13[0]) as u8));
		((x0 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[1]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<0>(t13[1]) as u8));
		((x0 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[1]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<1>(t13[1]) as u8));
		((x0 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[1]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<2>(t13[1]) as u8));
		((x0 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[1]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<3>(t13[1]) as u8));
	}
	let t15 = [vdupq_n_u32(1u32); 2];
	res = [vaddq_u32(x1_w[0], t15[0]), vaddq_u32(x1_w[1], t15[1])];
	return res;
}

/// `vput`.
#[inline(always)]
unsafe fn b3_r3nl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg3: *const u8, x1f: u32, x1s: u32, mut x2: [uint32x4_t; 4]) -> [uint32x4_t; 2] {
	let t0: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s)), vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(x1s))];
	let mut x1_w: [uint32x4_t; 2] = t0;
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	if !any(&live) { return res; }
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = [vdupq_n_u32(128u32); 2];
		let t3: [uint32x4_t; 2] = [vlt64q_u32(x2[0], x2[2], t2[0], vdupq_n_u32(0)), vlt64q_u32(x2[1], x2[3], t2[1], vdupq_n_u32(0))];
		let t4: [uint32x4_t; 2] = [vmvnq_u32(t3[0]), vmvnq_u32(t3[1])];
		t1 = [vandq_u32(t1[0], t4[0]), vandq_u32(t1[1], t4[1])];
		if !(any(&t1)) { break; }
		if ((arg3) != (((0u64) as u64 as usize as *const u8))) {
			let t5: [uint32x4_t; 4] = [vorrq_u32(x2[0], t2[0]), vorrq_u32(x2[1], t2[1]), x2[2], x2[3]];
			let t6: [uint32x4_t; 2] = [t5[0], t5[1]];
			let t7: [uint32x4_t; 2] = [vandq_u32(t6[0], vdupq_n_u32(255)), vandq_u32(t6[1], vdupq_n_u32(255))];
			let mut t8w = 0u64;
			let t8 = core::hint::black_box(&raw mut t8w) as *mut u8;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(t1[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[0]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<0>(t7[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(t1[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[0]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<1>(t7[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(t1[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[0]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<2>(t7[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(t1[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[0]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<3>(t7[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(t1[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[1]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<0>(t7[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(t1[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[1]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<1>(t7[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(t1[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[1]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<2>(t7[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(t1[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[1]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<3>(t7[1]) as u8));
		}
		let t9 = x1_w;
		x1_w = [vsubq_u32(x1_w[0], t1[0]), vsubq_u32(x1_w[1], t1[1])];
		let t10: [uint32x4_t; 2] = [vandq_u32(t1[0], live[0]), vandq_u32(t1[1], live[1])];
		let t11: [uint32x4_t; 4] = [vorrq_u32(vshrq_n_u32::<7>(x2[0]), vshlq_n_u32::<25>(x2[2])), vorrq_u32(vshrq_n_u32::<7>(x2[1]), vshlq_n_u32::<25>(x2[3])), vshrq_n_u32::<7>(x2[2]), vshrq_n_u32::<7>(x2[3])];
		x2 = [vbslq_u32(t10[0], t11[0], x2[0]), vbslq_u32(t10[1], t11[1], x2[1]), vbslq_u32(t10[0], t11[2], x2[2]), vbslq_u32(t10[1], t11[3], x2[3])];
	}
	if ((arg3) != (((0u64) as u64 as usize as *const u8))) {
		let t12: [uint32x4_t; 2] = [x2[0], x2[1]];
		let t13: [uint32x4_t; 2] = [vandq_u32(t12[0], vdupq_n_u32(255)), vandq_u32(t12[1], vdupq_n_u32(255))];
		let mut t14w = 0u64;
		let t14 = core::hint::black_box(&raw mut t14w) as *mut u8;
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[0]) as usize * 1) as *mut u8), t14).write_unaligned((vgetq_lane_u32::<0>(t13[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[0]) as usize * 1) as *mut u8), t14).write_unaligned((vgetq_lane_u32::<1>(t13[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[0]) as usize * 1) as *mut u8), t14).write_unaligned((vgetq_lane_u32::<2>(t13[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[0]) as usize * 1) as *mut u8), t14).write_unaligned((vgetq_lane_u32::<3>(t13[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[1]) as usize * 1) as *mut u8), t14).write_unaligned((vgetq_lane_u32::<0>(t13[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[1]) as usize * 1) as *mut u8), t14).write_unaligned((vgetq_lane_u32::<1>(t13[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[1]) as usize * 1) as *mut u8), t14).write_unaligned((vgetq_lane_u32::<2>(t13[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[1]) as usize * 1) as *mut u8), t14).write_unaligned((vgetq_lane_u32::<3>(t13[1]) as u8));
	}
	let t15 = [vdupq_n_u32(1u32); 2];
	res = [vaddq_u32(x1_w[0], t15[0]), vaddq_u32(x1_w[1], t15[1])];
	return res;
}

/// `vput`.
#[inline(always)]
unsafe fn b3_r3nl_f(l: &Launch, lid0: u32, arg3: *const u8, x1f: u32, x1s: u32, mut x2: [uint32x4_t; 4]) -> [uint32x4_t; 2] {
	let t0: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s)), vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(x1s))];
	let mut x1_w: [uint32x4_t; 2] = t0;
	let mut live = [vdupq_n_u32(u32::MAX); 2];
	let mut res = [vdupq_n_u32(0); 2];
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = [vdupq_n_u32(128u32); 2];
		let t3: [uint32x4_t; 2] = [vlt64q_u32(x2[0], x2[2], t2[0], vdupq_n_u32(0)), vlt64q_u32(x2[1], x2[3], t2[1], vdupq_n_u32(0))];
		let t4: [uint32x4_t; 2] = [vmvnq_u32(t3[0]), vmvnq_u32(t3[1])];
		t1 = [vandq_u32(t1[0], t4[0]), vandq_u32(t1[1], t4[1])];
		if !(any(&t1)) { break; }
		if ((arg3) != (((0u64) as u64 as usize as *const u8))) {
			let t5: [uint32x4_t; 4] = [vorrq_u32(x2[0], t2[0]), vorrq_u32(x2[1], t2[1]), x2[2], x2[3]];
			let t6: [uint32x4_t; 2] = [t5[0], t5[1]];
			let t7: [uint32x4_t; 2] = [vandq_u32(t6[0], vdupq_n_u32(255)), vandq_u32(t6[1], vdupq_n_u32(255))];
			let mut t8w = 0u64;
			let t8 = core::hint::black_box(&raw mut t8w) as *mut u8;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(t1[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[0]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<0>(t7[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(t1[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[0]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<1>(t7[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(t1[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[0]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<2>(t7[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(t1[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[0]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<3>(t7[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(t1[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[1]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<0>(t7[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(t1[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[1]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<1>(t7[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(t1[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[1]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<2>(t7[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(t1[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[1]) as usize * 1) as *mut u8), t8).write_unaligned((vgetq_lane_u32::<3>(t7[1]) as u8));
		}
		let t9 = x1_w;
		x1_w = [vsubq_u32(x1_w[0], t1[0]), vsubq_u32(x1_w[1], t1[1])];
		let t10: [uint32x4_t; 2] = [vandq_u32(t1[0], live[0]), vandq_u32(t1[1], live[1])];
		let t11: [uint32x4_t; 4] = [vorrq_u32(vshrq_n_u32::<7>(x2[0]), vshlq_n_u32::<25>(x2[2])), vorrq_u32(vshrq_n_u32::<7>(x2[1]), vshlq_n_u32::<25>(x2[3])), vshrq_n_u32::<7>(x2[2]), vshrq_n_u32::<7>(x2[3])];
		x2 = [vbslq_u32(t10[0], t11[0], x2[0]), vbslq_u32(t10[1], t11[1], x2[1]), vbslq_u32(t10[0], t11[2], x2[2]), vbslq_u32(t10[1], t11[3], x2[3])];
	}
	if ((arg3) != (((0u64) as u64 as usize as *const u8))) {
		let t12: [uint32x4_t; 2] = [x2[0], x2[1]];
		let t13: [uint32x4_t; 2] = [vandq_u32(t12[0], vdupq_n_u32(255)), vandq_u32(t12[1], vdupq_n_u32(255))];
		let mut t14w = 0u64;
		let t14 = core::hint::black_box(&raw mut t14w) as *mut u8;
		((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[0]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<0>(t13[0]) as u8));
		((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[0]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<1>(t13[0]) as u8));
		((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[0]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<2>(t13[0]) as u8));
		((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[0]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<3>(t13[0]) as u8));
		((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[1]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<0>(t13[1]) as u8));
		((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[1]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<1>(t13[1]) as u8));
		((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[1]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<2>(t13[1]) as u8));
		((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[1]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<3>(t13[1]) as u8));
	}
	let t15 = [vdupq_n_u32(1u32); 2];
	res = [vaddq_u32(x1_w[0], t15[0]), vaddq_u32(x1_w[1], t15[1])];
	return res;
}

/// `item`.
#[inline(always)]
unsafe fn b4_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: [uint32x4_t; 2]) -> [[u8; 20]; 8] {
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16] = [[Z; 2]; 5];
	let mut live = k;
	let mut res: [[u8; 20]; 8] = [[0u8; 20]; 8];
	if !any(&live) { return res; }
	x1_12 = [vdupq_n_u32(1u32); 2];
	x1_16 = x0;
	let t0 = [vdupq_n_u32(3u32); 2];
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x0[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), t0[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_rem(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: [uint32x4_t; 2] = [vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))];
	let t3 = [vdupq_n_u32(0u32); 2];
	let t4: [uint32x4_t; 2] = [vceqq_u32(t2[0], t3[0]), vceqq_u32(t2[1], t3[1])];
	let t5: [uint32x4_t; 2] = [vandq_u32(live[0], t4[0]), vandq_u32(live[1], t4[1])];
	if any(&t5) {
		x1_12 = [vbslq_u32(t5[0], t3[0], x1_12[0]), vbslq_u32(t5[1], t3[1], x1_12[1])];
		let t6 = b8_ss_p(l, lid0, t5, 0u32, 0u32);
		let t7 = [vdupq_n_u32((t6.as_ptr() as *const u32).read_unaligned()); 2];
		x1_0 = [vbslq_u32(t5[0], t7[0], x1_0[0]), vbslq_u32(t5[1], t7[1], x1_0[1])];
		let t8 = [vdupq_n_u32((t6.as_ptr().wrapping_add(4) as *const u32).read_unaligned()); 2];
		x1_4 = [vbslq_u32(t5[0], t8[0], x1_4[0]), vbslq_u32(t5[1], t8[1], x1_4[1])];
		let t9 = [vdupq_n_u32((t6.as_ptr().wrapping_add(8) as *const u32).read_unaligned()); 2];
		x1_8 = [vbslq_u32(t5[0], t9[0], x1_8[0]), vbslq_u32(t5[1], t9[1], x1_8[1])];
		let mut t10 = [[0u8; 20]; 8];
		let t11 = words2(x1_0);
		let t12 = words2(x1_4);
		let t13 = words2(x1_8);
		let t14 = words2(x1_12);
		let t15 = words2(x1_16);
		for j in 0..8 { (t10[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t11[j]); (t10[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t12[j]); (t10[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t13[j]); (t10[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t14[j]); (t10[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t15[j]); }
		let t16 = words2(t5);
		for j in 0..8 { if t16[j] != 0 { res[j] = (((t10.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(20)) as *const [u8; 20]).read_unaligned(); } }
		live = [vbicq_u32(live[0], t5[0]), vbicq_u32(live[1], t5[1])];
	}
	if any(&live) {
		let t17 = [vdupq_n_u32(5u32); 2];
		let t18: [uint32x4_t; 2] = [vaddq_u32(x0[0], t17[0]), vaddq_u32(x0[1], t17[1])];
		let t19 = b9_ll_p(l, lid0, live, x0, t18);
		let t20: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[1].as_ptr()))];
		let t21 = vdupq_n_u32(maxv_on(&live, &t20));
		let t22: [uint32x4_t; 2] = [vbslq_u32(live[0], t20[0], t21), vbslq_u32(live[1], t20[1], t21)];
		let mut t23 = [vdupq_n_u32(0); 2];
		let t24 = minv(&t22);
		if t24 == maxv(&t22) {
			t23 = [vdupq_n_u32(((((t19.as_ptr() as *const u8) as *const u8).add(t24 as usize * 12) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t23[0] = vsetq_lane_u32::<0>(((((t19.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t22[0]) as usize * 12) as *const u32).read_unaligned() as u32), t23[0]);
			t23[0] = vsetq_lane_u32::<1>(((((t19.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t22[0]) as usize * 12) as *const u32).read_unaligned() as u32), t23[0]);
			t23[0] = vsetq_lane_u32::<2>(((((t19.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t22[0]) as usize * 12) as *const u32).read_unaligned() as u32), t23[0]);
			t23[0] = vsetq_lane_u32::<3>(((((t19.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t22[0]) as usize * 12) as *const u32).read_unaligned() as u32), t23[0]);
			t23[1] = vsetq_lane_u32::<0>(((((t19.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t22[1]) as usize * 12) as *const u32).read_unaligned() as u32), t23[1]);
			t23[1] = vsetq_lane_u32::<1>(((((t19.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t22[1]) as usize * 12) as *const u32).read_unaligned() as u32), t23[1]);
			t23[1] = vsetq_lane_u32::<2>(((((t19.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t22[1]) as usize * 12) as *const u32).read_unaligned() as u32), t23[1]);
			t23[1] = vsetq_lane_u32::<3>(((((t19.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t22[1]) as usize * 12) as *const u32).read_unaligned() as u32), t23[1]);
		}
		x1_0 = t23;
		let t25 = vdupq_n_u32(maxv_on(&live, &t20));
		let t26: [uint32x4_t; 2] = [vbslq_u32(live[0], t20[0], t25), vbslq_u32(live[1], t20[1], t25)];
		let mut t27 = [vdupq_n_u32(0); 2];
		let t28 = minv(&t26);
		if t28 == maxv(&t26) {
			t27 = [vdupq_n_u32(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(t28 as usize * 12) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t27[0] = vsetq_lane_u32::<0>(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t26[0]) as usize * 12) as *const u32).read_unaligned() as u32), t27[0]);
			t27[0] = vsetq_lane_u32::<1>(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t26[0]) as usize * 12) as *const u32).read_unaligned() as u32), t27[0]);
			t27[0] = vsetq_lane_u32::<2>(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t26[0]) as usize * 12) as *const u32).read_unaligned() as u32), t27[0]);
			t27[0] = vsetq_lane_u32::<3>(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t26[0]) as usize * 12) as *const u32).read_unaligned() as u32), t27[0]);
			t27[1] = vsetq_lane_u32::<0>(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t26[1]) as usize * 12) as *const u32).read_unaligned() as u32), t27[1]);
			t27[1] = vsetq_lane_u32::<1>(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t26[1]) as usize * 12) as *const u32).read_unaligned() as u32), t27[1]);
			t27[1] = vsetq_lane_u32::<2>(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t26[1]) as usize * 12) as *const u32).read_unaligned() as u32), t27[1]);
			t27[1] = vsetq_lane_u32::<3>(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t26[1]) as usize * 12) as *const u32).read_unaligned() as u32), t27[1]);
		}
		x1_4 = t27;
		let t29 = vdupq_n_u32(maxv_on(&live, &t20));
		let t30: [uint32x4_t; 2] = [vbslq_u32(live[0], t20[0], t29), vbslq_u32(live[1], t20[1], t29)];
		let mut t31 = [vdupq_n_u32(0); 2];
		let t32 = minv(&t30);
		if t32 == maxv(&t30) {
			t31 = [vdupq_n_u32(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(t32 as usize * 12) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t31[0] = vsetq_lane_u32::<0>(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t30[0]) as usize * 12) as *const u32).read_unaligned() as u32), t31[0]);
			t31[0] = vsetq_lane_u32::<1>(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t30[0]) as usize * 12) as *const u32).read_unaligned() as u32), t31[0]);
			t31[0] = vsetq_lane_u32::<2>(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t30[0]) as usize * 12) as *const u32).read_unaligned() as u32), t31[0]);
			t31[0] = vsetq_lane_u32::<3>(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t30[0]) as usize * 12) as *const u32).read_unaligned() as u32), t31[0]);
			t31[1] = vsetq_lane_u32::<0>(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t30[1]) as usize * 12) as *const u32).read_unaligned() as u32), t31[1]);
			t31[1] = vsetq_lane_u32::<1>(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t30[1]) as usize * 12) as *const u32).read_unaligned() as u32), t31[1]);
			t31[1] = vsetq_lane_u32::<2>(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t30[1]) as usize * 12) as *const u32).read_unaligned() as u32), t31[1]);
			t31[1] = vsetq_lane_u32::<3>(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t30[1]) as usize * 12) as *const u32).read_unaligned() as u32), t31[1]);
		}
		x1_8 = t31;
		let mut t33 = [[0u8; 20]; 8];
		let t34 = words2(x1_0);
		let t35 = words2(x1_4);
		let t36 = words2(x1_8);
		let t37 = words2(x1_12);
		let t38 = words2(x1_16);
		for j in 0..8 { (t33[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t34[j]); (t33[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t35[j]); (t33[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t36[j]); (t33[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t37[j]); (t33[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t38[j]); }
		let t39 = words2(live);
		for j in 0..8 { if t39[j] != 0 { res[j] = (((t33.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(20)) as *const [u8; 20]).read_unaligned(); } }
		live = [vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])];
	}
	res
}

/// `item`.
#[inline(always)]
unsafe fn b4_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 2]) -> [[u8; 20]; 8] {
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16] = [[Z; 2]; 5];
	let mut live = [vdupq_n_u32(u32::MAX); 2];
	let mut res: [[u8; 20]; 8] = [[0u8; 20]; 8];
	x1_12 = [vdupq_n_u32(1u32); 2];
	x1_16 = x0;
	let t0 = [vdupq_n_u32(3u32); 2];
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x0[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), t0[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_rem(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: [uint32x4_t; 2] = [vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))];
	let t3 = [vdupq_n_u32(0u32); 2];
	let t4: [uint32x4_t; 2] = [vceqq_u32(t2[0], t3[0]), vceqq_u32(t2[1], t3[1])];
	if any(&t4) {
		x1_12 = [vbslq_u32(t4[0], t3[0], x1_12[0]), vbslq_u32(t4[1], t3[1], x1_12[1])];
		let t5 = b8_ss_p(l, lid0, t4, 0u32, 0u32);
		let t6 = [vdupq_n_u32((t5.as_ptr() as *const u32).read_unaligned()); 2];
		x1_0 = [vbslq_u32(t4[0], t6[0], x1_0[0]), vbslq_u32(t4[1], t6[1], x1_0[1])];
		let t7 = [vdupq_n_u32((t5.as_ptr().wrapping_add(4) as *const u32).read_unaligned()); 2];
		x1_4 = [vbslq_u32(t4[0], t7[0], x1_4[0]), vbslq_u32(t4[1], t7[1], x1_4[1])];
		let t8 = [vdupq_n_u32((t5.as_ptr().wrapping_add(8) as *const u32).read_unaligned()); 2];
		x1_8 = [vbslq_u32(t4[0], t8[0], x1_8[0]), vbslq_u32(t4[1], t8[1], x1_8[1])];
		let mut t9 = [[0u8; 20]; 8];
		let t10 = words2(x1_0);
		let t11 = words2(x1_4);
		let t12 = words2(x1_8);
		let t13 = words2(x1_12);
		let t14 = words2(x1_16);
		for j in 0..8 { (t9[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t10[j]); (t9[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t11[j]); (t9[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t12[j]); (t9[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t13[j]); (t9[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t14[j]); }
		let t15 = words2(t4);
		for j in 0..8 { if t15[j] != 0 { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(20)) as *const [u8; 20]).read_unaligned(); } }
		live = [vbicq_u32(live[0], t4[0]), vbicq_u32(live[1], t4[1])];
	}
	if any(&live) {
		let t16 = [vdupq_n_u32(5u32); 2];
		let t17: [uint32x4_t; 2] = [vaddq_u32(x0[0], t16[0]), vaddq_u32(x0[1], t16[1])];
		let t18 = b9_ll_p(l, lid0, live, x0, t17);
		let t19: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[1].as_ptr()))];
		let t20 = vdupq_n_u32(maxv_on(&live, &t19));
		let t21: [uint32x4_t; 2] = [vbslq_u32(live[0], t19[0], t20), vbslq_u32(live[1], t19[1], t20)];
		let mut t22 = [vdupq_n_u32(0); 2];
		let t23 = minv(&t21);
		if t23 == maxv(&t21) {
			t22 = [vdupq_n_u32(((((t18.as_ptr() as *const u8) as *const u8).add(t23 as usize * 12) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t22[0] = vsetq_lane_u32::<0>(((((t18.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t21[0]) as usize * 12) as *const u32).read_unaligned() as u32), t22[0]);
			t22[0] = vsetq_lane_u32::<1>(((((t18.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t21[0]) as usize * 12) as *const u32).read_unaligned() as u32), t22[0]);
			t22[0] = vsetq_lane_u32::<2>(((((t18.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t21[0]) as usize * 12) as *const u32).read_unaligned() as u32), t22[0]);
			t22[0] = vsetq_lane_u32::<3>(((((t18.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t21[0]) as usize * 12) as *const u32).read_unaligned() as u32), t22[0]);
			t22[1] = vsetq_lane_u32::<0>(((((t18.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t21[1]) as usize * 12) as *const u32).read_unaligned() as u32), t22[1]);
			t22[1] = vsetq_lane_u32::<1>(((((t18.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t21[1]) as usize * 12) as *const u32).read_unaligned() as u32), t22[1]);
			t22[1] = vsetq_lane_u32::<2>(((((t18.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t21[1]) as usize * 12) as *const u32).read_unaligned() as u32), t22[1]);
			t22[1] = vsetq_lane_u32::<3>(((((t18.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t21[1]) as usize * 12) as *const u32).read_unaligned() as u32), t22[1]);
		}
		x1_0 = t22;
		let t24 = vdupq_n_u32(maxv_on(&live, &t19));
		let t25: [uint32x4_t; 2] = [vbslq_u32(live[0], t19[0], t24), vbslq_u32(live[1], t19[1], t24)];
		let mut t26 = [vdupq_n_u32(0); 2];
		let t27 = minv(&t25);
		if t27 == maxv(&t25) {
			t26 = [vdupq_n_u32(((((t18.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(t27 as usize * 12) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t26[0] = vsetq_lane_u32::<0>(((((t18.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t25[0]) as usize * 12) as *const u32).read_unaligned() as u32), t26[0]);
			t26[0] = vsetq_lane_u32::<1>(((((t18.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t25[0]) as usize * 12) as *const u32).read_unaligned() as u32), t26[0]);
			t26[0] = vsetq_lane_u32::<2>(((((t18.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t25[0]) as usize * 12) as *const u32).read_unaligned() as u32), t26[0]);
			t26[0] = vsetq_lane_u32::<3>(((((t18.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t25[0]) as usize * 12) as *const u32).read_unaligned() as u32), t26[0]);
			t26[1] = vsetq_lane_u32::<0>(((((t18.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t25[1]) as usize * 12) as *const u32).read_unaligned() as u32), t26[1]);
			t26[1] = vsetq_lane_u32::<1>(((((t18.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t25[1]) as usize * 12) as *const u32).read_unaligned() as u32), t26[1]);
			t26[1] = vsetq_lane_u32::<2>(((((t18.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t25[1]) as usize * 12) as *const u32).read_unaligned() as u32), t26[1]);
			t26[1] = vsetq_lane_u32::<3>(((((t18.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t25[1]) as usize * 12) as *const u32).read_unaligned() as u32), t26[1]);
		}
		x1_4 = t26;
		let t28 = vdupq_n_u32(maxv_on(&live, &t19));
		let t29: [uint32x4_t; 2] = [vbslq_u32(live[0], t19[0], t28), vbslq_u32(live[1], t19[1], t28)];
		let mut t30 = [vdupq_n_u32(0); 2];
		let t31 = minv(&t29);
		if t31 == maxv(&t29) {
			t30 = [vdupq_n_u32(((((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(t31 as usize * 12) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t30[0] = vsetq_lane_u32::<0>(((((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t29[0]) as usize * 12) as *const u32).read_unaligned() as u32), t30[0]);
			t30[0] = vsetq_lane_u32::<1>(((((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t29[0]) as usize * 12) as *const u32).read_unaligned() as u32), t30[0]);
			t30[0] = vsetq_lane_u32::<2>(((((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t29[0]) as usize * 12) as *const u32).read_unaligned() as u32), t30[0]);
			t30[0] = vsetq_lane_u32::<3>(((((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t29[0]) as usize * 12) as *const u32).read_unaligned() as u32), t30[0]);
			t30[1] = vsetq_lane_u32::<0>(((((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t29[1]) as usize * 12) as *const u32).read_unaligned() as u32), t30[1]);
			t30[1] = vsetq_lane_u32::<1>(((((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t29[1]) as usize * 12) as *const u32).read_unaligned() as u32), t30[1]);
			t30[1] = vsetq_lane_u32::<2>(((((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t29[1]) as usize * 12) as *const u32).read_unaligned() as u32), t30[1]);
			t30[1] = vsetq_lane_u32::<3>(((((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t29[1]) as usize * 12) as *const u32).read_unaligned() as u32), t30[1]);
		}
		x1_8 = t30;
		let mut t32 = [[0u8; 20]; 8];
		let t33 = words2(x1_0);
		let t34 = words2(x1_4);
		let t35 = words2(x1_8);
		let t36 = words2(x1_12);
		let t37 = words2(x1_16);
		for j in 0..8 { (t32[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t34[j]); (t32[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t35[j]); (t32[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t36[j]); (t32[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t37[j]); }
		let t38 = words2(live);
		for j in 0..8 { if t38[j] != 0 { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(20)) as *const [u8; 20]).read_unaligned(); } }
		live = [vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])];
	}
	res
}

/// `emit`.
#[inline(always)]
unsafe fn b5_ssil_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: *const u8, x1: u32, x2: u32, x3: [uint32x4_t; 2]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x2), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x2), vld1q_u32(LANE[1].as_ptr()))];
	let t1 = [vdupq_n_u32(0u32); 2];
	let t2: [uint32x4_t; 2] = [vceqq_u32(t0[0], t1[0]), vceqq_u32(t0[1], t1[1])];
	let t3: [uint32x4_t; 2] = [vandq_u32(vdupq_n_u32(if ((x0) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t2[0]), vandq_u32(vdupq_n_u32(if ((x0) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t2[1])];
	let t4: [uint32x4_t; 2] = [vandq_u32(live[0], t3[0]), vandq_u32(live[1], t3[1])];
	{
		if any(&t4) { (x0.wrapping_add(((x1) as u64) as usize) as *mut u8).write_unaligned(7u8); }
		let t5: [uint32x4_t; 2] = [vandq_u32(x3[0], vdupq_n_u32(255)), vandq_u32(x3[1], vdupq_n_u32(255))];
		let t6 = words2(t5);
		let t7 = bits(&t4);
		if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; (x0.wrapping_add((((x1).wrapping_add(1u32)) as u64) as usize) as *mut u8).write_unaligned(((t6[j]) as u8)); }
	}
	res = 2u32;
	return res;
}

/// `emit`.
#[inline(always)]
unsafe fn b5_ssil_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: [uint32x4_t; 2]) -> u32 {
	let mut live = [vdupq_n_u32(u32::MAX); 2];
	let mut res: u32 = 0;
	let t0: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x2), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x2), vld1q_u32(LANE[1].as_ptr()))];
	let t1 = [vdupq_n_u32(0u32); 2];
	let t2: [uint32x4_t; 2] = [vceqq_u32(t0[0], t1[0]), vceqq_u32(t0[1], t1[1])];
	let t3: [uint32x4_t; 2] = [vandq_u32(vdupq_n_u32(if ((x0) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t2[0]), vandq_u32(vdupq_n_u32(if ((x0) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t2[1])];
	{
		if any(&t3) { (x0.wrapping_add(((x1) as u64) as usize) as *mut u8).write_unaligned(7u8); }
		let t4: [uint32x4_t; 2] = [vandq_u32(x3[0], vdupq_n_u32(255)), vandq_u32(x3[1], vdupq_n_u32(255))];
		let t5 = words2(t4);
		let t6 = bits(&t3);
		if t6 != 0 { let j = 31 - t6.leading_zeros() as usize; (x0.wrapping_add((((x1).wrapping_add(1u32)) as u64) as usize) as *mut u8).write_unaligned(((t5[j]) as u8)); }
	}
	res = 2u32;
	return res;
}

/// `emit`.
#[inline(always)]
unsafe fn b6_r3lil_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg3: *const u8, x1: [uint32x4_t; 2], x2: u32, x3: [uint32x4_t; 2]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x2), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x2), vld1q_u32(LANE[1].as_ptr()))];
	let t1 = [vdupq_n_u32(0u32); 2];
	let t2: [uint32x4_t; 2] = [vceqq_u32(t0[0], t1[0]), vceqq_u32(t0[1], t1[1])];
	let t3: [uint32x4_t; 2] = [vandq_u32(vdupq_n_u32(if ((arg3) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t2[0]), vandq_u32(vdupq_n_u32(if ((arg3) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t2[1])];
	let t4: [uint32x4_t; 2] = [vandq_u32(live[0], t3[0]), vandq_u32(live[1], t3[1])];
	{
		let t5 = [vdupq_n_u32(((7u8) as u32)); 2];
		let mut t6w = 0u64;
		let t6 = core::hint::black_box(&raw mut t6w) as *mut u8;
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(t4[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1[0]) as usize * 1) as *mut u8), t6).write_unaligned((vgetq_lane_u32::<0>(t5[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(t4[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1[0]) as usize * 1) as *mut u8), t6).write_unaligned((vgetq_lane_u32::<1>(t5[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(t4[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1[0]) as usize * 1) as *mut u8), t6).write_unaligned((vgetq_lane_u32::<2>(t5[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(t4[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1[0]) as usize * 1) as *mut u8), t6).write_unaligned((vgetq_lane_u32::<3>(t5[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(t4[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1[1]) as usize * 1) as *mut u8), t6).write_unaligned((vgetq_lane_u32::<0>(t5[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(t4[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1[1]) as usize * 1) as *mut u8), t6).write_unaligned((vgetq_lane_u32::<1>(t5[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(t4[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1[1]) as usize * 1) as *mut u8), t6).write_unaligned((vgetq_lane_u32::<2>(t5[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(t4[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1[1]) as usize * 1) as *mut u8), t6).write_unaligned((vgetq_lane_u32::<3>(t5[1]) as u8));
		let t7: [uint32x4_t; 2] = [vandq_u32(x3[0], vdupq_n_u32(255)), vandq_u32(x3[1], vdupq_n_u32(255))];
		let t8 = [vdupq_n_u32(1u32); 2];
		let t9: [uint32x4_t; 2] = [vaddq_u32(x1[0], t8[0]), vaddq_u32(x1[1], t8[1])];
		let mut t10w = 0u64;
		let t10 = core::hint::black_box(&raw mut t10w) as *mut u8;
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(t4[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(t9[0]) as usize * 1) as *mut u8), t10).write_unaligned((vgetq_lane_u32::<0>(t7[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(t4[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(t9[0]) as usize * 1) as *mut u8), t10).write_unaligned((vgetq_lane_u32::<1>(t7[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(t4[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(t9[0]) as usize * 1) as *mut u8), t10).write_unaligned((vgetq_lane_u32::<2>(t7[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(t4[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(t9[0]) as usize * 1) as *mut u8), t10).write_unaligned((vgetq_lane_u32::<3>(t7[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(t4[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(t9[1]) as usize * 1) as *mut u8), t10).write_unaligned((vgetq_lane_u32::<0>(t7[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(t4[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(t9[1]) as usize * 1) as *mut u8), t10).write_unaligned((vgetq_lane_u32::<1>(t7[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(t4[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(t9[1]) as usize * 1) as *mut u8), t10).write_unaligned((vgetq_lane_u32::<2>(t7[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(t4[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(t9[1]) as usize * 1) as *mut u8), t10).write_unaligned((vgetq_lane_u32::<3>(t7[1]) as u8));
	}
	res = 2u32;
	return res;
}

/// `emit`.
#[inline(always)]
unsafe fn b6_r3lil_f(l: &Launch, lid0: u32, arg3: *const u8, x1: [uint32x4_t; 2], x2: u32, x3: [uint32x4_t; 2]) -> u32 {
	let mut live = [vdupq_n_u32(u32::MAX); 2];
	let mut res: u32 = 0;
	let t0: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x2), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x2), vld1q_u32(LANE[1].as_ptr()))];
	let t1 = [vdupq_n_u32(0u32); 2];
	let t2: [uint32x4_t; 2] = [vceqq_u32(t0[0], t1[0]), vceqq_u32(t0[1], t1[1])];
	let t3: [uint32x4_t; 2] = [vandq_u32(vdupq_n_u32(if ((arg3) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t2[0]), vandq_u32(vdupq_n_u32(if ((arg3) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t2[1])];
	{
		let t4 = [vdupq_n_u32(((7u8) as u32)); 2];
		let mut t5w = 0u64;
		let t5 = core::hint::black_box(&raw mut t5w) as *mut u8;
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(t3[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1[0]) as usize * 1) as *mut u8), t5).write_unaligned((vgetq_lane_u32::<0>(t4[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(t3[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1[0]) as usize * 1) as *mut u8), t5).write_unaligned((vgetq_lane_u32::<1>(t4[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(t3[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1[0]) as usize * 1) as *mut u8), t5).write_unaligned((vgetq_lane_u32::<2>(t4[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(t3[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1[0]) as usize * 1) as *mut u8), t5).write_unaligned((vgetq_lane_u32::<3>(t4[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(t3[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1[1]) as usize * 1) as *mut u8), t5).write_unaligned((vgetq_lane_u32::<0>(t4[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(t3[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1[1]) as usize * 1) as *mut u8), t5).write_unaligned((vgetq_lane_u32::<1>(t4[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(t3[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1[1]) as usize * 1) as *mut u8), t5).write_unaligned((vgetq_lane_u32::<2>(t4[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(t3[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1[1]) as usize * 1) as *mut u8), t5).write_unaligned((vgetq_lane_u32::<3>(t4[1]) as u8));
		let t6: [uint32x4_t; 2] = [vandq_u32(x3[0], vdupq_n_u32(255)), vandq_u32(x3[1], vdupq_n_u32(255))];
		let t7 = [vdupq_n_u32(1u32); 2];
		let t8: [uint32x4_t; 2] = [vaddq_u32(x1[0], t7[0]), vaddq_u32(x1[1], t7[1])];
		let mut t9w = 0u64;
		let t9 = core::hint::black_box(&raw mut t9w) as *mut u8;
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(t3[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(t8[0]) as usize * 1) as *mut u8), t9).write_unaligned((vgetq_lane_u32::<0>(t6[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(t3[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(t8[0]) as usize * 1) as *mut u8), t9).write_unaligned((vgetq_lane_u32::<1>(t6[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(t3[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(t8[0]) as usize * 1) as *mut u8), t9).write_unaligned((vgetq_lane_u32::<2>(t6[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(t3[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(t8[0]) as usize * 1) as *mut u8), t9).write_unaligned((vgetq_lane_u32::<3>(t6[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(t3[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(t8[1]) as usize * 1) as *mut u8), t9).write_unaligned((vgetq_lane_u32::<0>(t6[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(t3[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(t8[1]) as usize * 1) as *mut u8), t9).write_unaligned((vgetq_lane_u32::<1>(t6[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(t3[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(t8[1]) as usize * 1) as *mut u8), t9).write_unaligned((vgetq_lane_u32::<2>(t6[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(t3[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(t8[1]) as usize * 1) as *mut u8), t9).write_unaligned((vgetq_lane_u32::<3>(t6[1]) as u8));
	}
	res = 2u32;
	return res;
}

/// `take`.
#[inline(always)]
unsafe fn b7_sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: *const u8, x1: u32, x2: u32) -> [uint32x4_t; 2] {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = [vdupq_n_u32(if ((x3) < (x1)) { u32::MAX } else { 0 }); 2];
		t0 = [vandq_u32(t0[0], t1[0]), vandq_u32(t0[1], t1[1])];
		if !(any(&t0)) { break; }
		let mut t2 = [vdupq_n_u32(0); 2];
		if (((x0.wrapping_add(((((2u32).wrapping_mul(x3)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (x2)) {
			t2 = [vorrq_u32(t2[0], t0[0]), vorrq_u32(t2[1], t0[1])];
		}
		let t3: [uint32x4_t; 2] = [vbicq_u32(vandq_u32(t0[0], live[0]), t2[0]), vbicq_u32(vandq_u32(t0[1], live[1]), t2[1])];
		if any(&t3) {
			if (((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
				let t4 = [vdupq_n_u32(((-1i32) as u32)); 2];
				res = [vbslq_u32(t0[0], t4[0], res[0]), vbslq_u32(t0[1], t4[1], res[1])];
				live = [vbicq_u32(live[0], t0[0]), vbicq_u32(live[1], t0[1])];
			}
			let t5: [uint32x4_t; 2] = [vbicq_u32(vandq_u32(t0[0], live[0]), t2[0]), vbicq_u32(vandq_u32(t0[1], live[1]), t2[1])];
			if any(&t5) {
				if any(&t0) { (x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_sub(1u32)); }
				let t6 = [vdupq_n_u32((((((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as i32)) as u32)); 2];
				res = [vbslq_u32(t0[0], t6[0], res[0]), vbslq_u32(t0[1], t6[1], res[1])];
				live = [vbicq_u32(live[0], t0[0]), vbicq_u32(live[1], t0[1])];
			}
		}
		let t7: [uint32x4_t; 2] = [vandq_u32(t0[0], live[0]), vandq_u32(t0[1], live[1])];
		let t8 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = [vandq_u32(t0[0], live[0]), vandq_u32(t0[1], live[1])];
	}
	if any(&live) {
		let t9 = [vdupq_n_u32(((-1i32) as u32)); 2];
		res = [vbslq_u32(live[0], t9[0], res[0]), vbslq_u32(live[1], t9[1], res[1])];
		return res;
	}
	res
}

/// `take`.
#[inline(always)]
unsafe fn b7_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> [uint32x4_t; 2] {
	let mut x3: u32 = 0;
	let mut live = [vdupq_n_u32(u32::MAX); 2];
	let mut res = [vdupq_n_u32(0); 2];
	x3 = 0u32;
	loop {
		// Full rounds: every lane goes on.
		if !(((x3) < (x1))) { break; }
		't0: {
			if (((x0.wrapping_add(((((2u32).wrapping_mul(x3)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (x2)) {
				break 't0;
			}
			if (((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
				res = [vdupq_n_u32(((-1i32) as u32)); 2];
				return res;
			}
			(x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_sub(1u32));
			res = [vdupq_n_u32((((((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as i32)) as u32)); 2];
			return res;
		}
		let t1 = x3;
		x3 = (x3).wrapping_add(1u32);
	}
	let mut t2 = live;
	loop {
		// Lanes part: each its own rounds.
		let t3 = [vdupq_n_u32(if ((x3) < (x1)) { u32::MAX } else { 0 }); 2];
		t2 = [vandq_u32(t2[0], t3[0]), vandq_u32(t2[1], t3[1])];
		if !(any(&t2)) { break; }
		let mut t4 = [vdupq_n_u32(0); 2];
		if (((x0.wrapping_add(((((2u32).wrapping_mul(x3)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (x2)) {
			t4 = [vorrq_u32(t4[0], t2[0]), vorrq_u32(t4[1], t2[1])];
		}
		let t5: [uint32x4_t; 2] = [vbicq_u32(vandq_u32(t2[0], live[0]), t4[0]), vbicq_u32(vandq_u32(t2[1], live[1]), t4[1])];
		if any(&t5) {
			if (((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
				let t6 = [vdupq_n_u32(((-1i32) as u32)); 2];
				res = [vbslq_u32(t2[0], t6[0], res[0]), vbslq_u32(t2[1], t6[1], res[1])];
				live = [vbicq_u32(live[0], t2[0]), vbicq_u32(live[1], t2[1])];
			}
			let t7: [uint32x4_t; 2] = [vbicq_u32(vandq_u32(t2[0], live[0]), t4[0]), vbicq_u32(vandq_u32(t2[1], live[1]), t4[1])];
			if any(&t7) {
				if any(&t2) { (x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_sub(1u32)); }
				let t8 = [vdupq_n_u32((((((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as i32)) as u32)); 2];
				res = [vbslq_u32(t2[0], t8[0], res[0]), vbslq_u32(t2[1], t8[1], res[1])];
				live = [vbicq_u32(live[0], t2[0]), vbicq_u32(live[1], t2[1])];
			}
		}
		let t9: [uint32x4_t; 2] = [vandq_u32(t2[0], live[0]), vandq_u32(t2[1], live[1])];
		let t10 = x3;
		x3 = (x3).wrapping_add(1u32);
		t2 = [vandq_u32(t2[0], live[0]), vandq_u32(t2[1], live[1])];
	}
	if any(&live) {
		let t11 = [vdupq_n_u32(((-1i32) as u32)); 2];
		res = [vbslq_u32(live[0], t11[0], res[0]), vbslq_u32(live[1], t11[1], res[1])];
		return res;
	}
	res
}

/// `span`.
#[inline(always)]
unsafe fn b8_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: u32, x1: u32) -> [u8; 12] {
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut live = k;
	let mut res: [u8; 12] = [0u8; 12];
	if !any(&live) { return res; }
	x2_0 = x0;
	x2_4 = x1;
	x2_8 = 0u32;
	let mut t0 = [0u8; 12];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	res = (t0.as_ptr() as *const [u8; 12]).read_unaligned();
	return res;
}

/// `span`.
#[inline(always)]
unsafe fn b9_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: [uint32x4_t; 2], x1: [uint32x4_t; 2]) -> [[u8; 12]; 8] {
	let mut x2_8: u32 = 0;
	let [mut x2_0, mut x2_4] = [[Z; 2]; 2];
	let mut live = k;
	let mut res: [[u8; 12]; 8] = [[0u8; 12]; 8];
	if !any(&live) { return res; }
	x2_0 = x0;
	x2_4 = x1;
	x2_8 = 0u32;
	let mut t0 = [[0u8; 12]; 8];
	let t1 = words2(x2_0);
	let t2 = words2(x2_4);
	for j in 0..8 { (t0[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t1[j]); (t0[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t2[j]); (t0[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8); }
	for j in 0..8 { { res[j] = (((t0.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(12)) as *const [u8; 12]).read_unaligned(); } }
	return res;
}

/// The group `l.group`'s threads, 8 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn exits_lanes_w8(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let arg3: *const u8 = (*argv.add(3) as *const *const u8).read_unaligned();
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let x5: *const u8 = *argv.add(5);
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t509: bool = !(arg6).is_null();
	if t509 {
		let mut t510: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t510 {
			t510 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t511: bool = t510;
		if !t511 {
			t511 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t509 = t511;
	}
	if t509 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 8 <= n {
		let mut live = [vdupq_n_u32(u32::MAX); 2];
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2r3r4sgis_f(l, lid0, arg0, arg1, arg2, arg3, arg4, x5, lid0, l.group[0]);
		}
		lid0 += 8;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t512: [uint32x4_t; 2] = [vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[0].as_ptr())), vdupq_n_u32(n)), vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[1].as_ptr())), vdupq_n_u32(n))];
		let mut live = t512;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2r3r4sgis_p(l, lid0, live, arg0, arg1, arg2, arg3, arg4, x5, lid0, l.group[0]);
		}
	}
}
