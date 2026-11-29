//! `parent_back` at 8 lanes (2 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `parent_back_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgi_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
	let [mut x8, mut x9] = [[Z; 2]; 2];
	let mut live = k;
	let t0: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[1].as_ptr()))];
	let t1 = [vdupq_n_u32(31u32); 2];
	x8 = [vandq_u32(t0[0], t1[0]), vandq_u32(t0[1], t1[1])];
	x9 = b1_r3sso4_p(l, lid0, live, arg3, (((a0).wrapping_add(1023u32)).checked_div(1024u32).unwrap_or(0)).wrapping_add(1u32), 0u32, arg4.wrapping_add((32u64).wrapping_mul(4u64) as usize));
	let t2: [uint32x4_t; 2] = [vmvnq_u32(x9[0]), vmvnq_u32(x9[1])];
	let t3: [uint32x4_t; 2] = [vandq_u32(live[0], t2[0]), vandq_u32(live[1], t2[1])];
	{
		let t4 = b2_o4s_p(l, lid0, t3, arg4.wrapping_add((96u64).wrapping_mul(4u64) as usize), 1u32);
	}
	let t5: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
	let t6: [uint32x4_t; 2] = [vsubq_u32(t5[0], t0[0]), vsubq_u32(t5[1], t0[1])];
	b3_r0r1r2r3slllg_p(l, lid0, live, arg0, arg1, arg2, arg3, a0, x9, t6, x8);
}

/// `parent_back_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgi_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
	let [mut x8, mut x9] = [[Z; 2]; 2];
	let mut live = [vdupq_n_u32(u32::MAX); 2];
	let t0: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[1].as_ptr()))];
	let t1 = [vdupq_n_u32(31u32); 2];
	x8 = [vandq_u32(t0[0], t1[0]), vandq_u32(t0[1], t1[1])];
	x9 = b1_r3sso4_f(l, lid0, arg3, (((a0).wrapping_add(1023u32)).checked_div(1024u32).unwrap_or(0)).wrapping_add(1u32), 0u32, arg4.wrapping_add((32u64).wrapping_mul(4u64) as usize));
	let t2: [uint32x4_t; 2] = [vmvnq_u32(x9[0]), vmvnq_u32(x9[1])];
	{
		let t3 = b2_o4s_p(l, lid0, t2, arg4.wrapping_add((96u64).wrapping_mul(4u64) as usize), 1u32);
	}
	let t4: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
	let t5: [uint32x4_t; 2] = [vsubq_u32(t4[0], t0[0]), vsubq_u32(t4[1], t0[1])];
	b3_r0r1r2r3slllg_f(l, lid0, arg0, arg1, arg2, arg3, a0, x9, t5, x8);
}

/// `parent_back_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgu5_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9 = [Z; 2];
	let mut live = k;
	x8 = (x7 & 31u32);
	x9 = b1_r3sso4_p(l, lid0, live, arg3, (((a0).wrapping_add(1023u32)).checked_div(1024u32).unwrap_or(0)).wrapping_add(1u32), 0u32, arg4.wrapping_add((32u64).wrapping_mul(4u64) as usize));
	let t0: [uint32x4_t; 2] = [vmvnq_u32(x9[0]), vmvnq_u32(x9[1])];
	let t1: [uint32x4_t; 2] = [vandq_u32(live[0], t0[0]), vandq_u32(live[1], t0[1])];
	{
		let t2 = b2_o4s_p(l, lid0, t1, arg4.wrapping_add((96u64).wrapping_mul(4u64) as usize), 1u32);
	}
	let t3: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
	let t4: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[1].as_ptr()))];
	let t5: [uint32x4_t; 2] = [vsubq_u32(t3[0], t4[0]), vsubq_u32(t3[1], t4[1])];
	b3_r0r1r2r3sllig_p(l, lid0, live, arg0, arg1, arg2, arg3, a0, x9, t5, x8);
}

/// `parent_back_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgu5_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9 = [Z; 2];
	let mut live = [vdupq_n_u32(u32::MAX); 2];
	x8 = (x7 & 31u32);
	x9 = b1_r3sso4_f(l, lid0, arg3, (((a0).wrapping_add(1023u32)).checked_div(1024u32).unwrap_or(0)).wrapping_add(1u32), 0u32, arg4.wrapping_add((32u64).wrapping_mul(4u64) as usize));
	let t0: [uint32x4_t; 2] = [vmvnq_u32(x9[0]), vmvnq_u32(x9[1])];
	{
		let t1 = b2_o4s_p(l, lid0, t0, arg4.wrapping_add((96u64).wrapping_mul(4u64) as usize), 1u32);
	}
	let t2: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
	let t3: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[1].as_ptr()))];
	let t4: [uint32x4_t; 2] = [vsubq_u32(t2[0], t3[0]), vsubq_u32(t2[1], t3[1])];
	b3_r0r1r2r3sllig_f(l, lid0, arg0, arg1, arg2, arg3, a0, x9, t4, x8);
}

/// `ukl_sg_fill`.
#[inline(always)]
unsafe fn b1_r3sso4_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg3: *const u8, x1: u32, x2: u32, arg4_x3: *const u8) -> [uint32x4_t; 2] {
	let mut x4: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7] = [[Z; 2]; 3];
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	if !any(&live) { return res; }
	x4 = (((x1).wrapping_add(256u32)).wrapping_sub(1u32)).checked_div(256u32).unwrap_or(0);
	let mut t0 = live;
	let mut t1 = [vdupq_n_u32(0); 2];
	loop {
		// Lanes part: each its own rounds.
		let t2 = [vdupq_n_u32(if true { u32::MAX } else { 0 }); 2];
		t0 = [vandq_u32(vbicq_u32(t0[0], t1[0]), t2[0]), vandq_u32(vbicq_u32(t0[1], t1[1]), t2[1])];
		if !(any(&t0)) { break; }
		let t3 = b4_o4_p(l, lid0, t0, arg4_x3.wrapping_add((0u64).wrapping_mul(4u64) as usize));
		let t4: [uint32x4_t; 2];
		if ((t3) < (x4)) {
			t4 = b2_o4s_p(l, lid0, t0, arg4_x3.wrapping_add((0u64).wrapping_mul(4u64) as usize), 1u32);
		} else {
			t4 = [vdupq_n_u32(x4); 2];
		}
		x5 = t4;
		let t5 = [vdupq_n_u32(x4); 2];
		let t6: [uint32x4_t; 2] = [vcgeq_u32(x5[0], t5[0]), vcgeq_u32(x5[1], t5[1])];
		let t7: [uint32x4_t; 2] = [vandq_u32(t0[0], t6[0]), vandq_u32(t0[1], t6[1])];
		if any(&t7) {
			t1 = [vorrq_u32(t1[0], t7[0]), vorrq_u32(t1[1], t7[1])];
		}
		let t8: [uint32x4_t; 2] = [vbicq_u32(vandq_u32(t0[0], live[0]), t1[0]), vbicq_u32(vandq_u32(t0[1], live[1]), t1[1])];
		if any(&t8) {
			let t9 = [vdupq_n_u32(256u32); 2];
			let t10: [uint32x4_t; 2] = [vmulq_u32(x5[0], t9[0]), vmulq_u32(x5[1], t9[1])];
			let t11: [uint32x4_t; 2] = [vaddq_u32(t10[0], t9[0]), vaddq_u32(t10[1], t9[1])];
			let t12 = [vdupq_n_u32(x1); 2];
			let t13: [uint32x4_t; 2] = [vcltq_u32(t11[0], t12[0]), vcltq_u32(t11[1], t12[1])];
			let mut t14 = [vdupq_n_u32(0); 2];
			let t15: [uint32x4_t; 2] = [vandq_u32(t8[0], t13[0]), vandq_u32(t8[1], t13[1])];
			let t16: [uint32x4_t; 2] = [vbicq_u32(t8[0], t13[0]), vbicq_u32(t8[1], t13[1])];
			{
				let t17: [uint32x4_t; 2] = [vmulq_u32(x5[0], t9[0]), vmulq_u32(x5[1], t9[1])];
				let t18: [uint32x4_t; 2] = [vaddq_u32(t17[0], t9[0]), vaddq_u32(t17[1], t9[1])];
				t14 = [vbslq_u32(t15[0], t18[0], t14[0]), vbslq_u32(t15[1], t18[1], t14[1])];
			}
			{
				let t19 = [vdupq_n_u32(x1); 2];
				t14 = [vbslq_u32(t16[0], t19[0], t14[0]), vbslq_u32(t16[1], t19[1], t14[1])];
			}
			x6 = t14;
			x7 = [vmulq_u32(x5[0], t9[0]), vmulq_u32(x5[1], t9[1])];
			let mut t20 = t8;
			loop {
				// Lanes part: each its own rounds.
				let t21: [uint32x4_t; 2] = [vcltq_u32(x7[0], x6[0]), vcltq_u32(x7[1], x6[1])];
				t20 = [vandq_u32(t20[0], t21[0]), vandq_u32(t20[1], t21[1])];
				if !(any(&t20)) { break; }
				let t22 = [vdupq_n_u32(x2); 2];
				let mut t23w = 0u32;
				let t23 = core::hint::black_box(&raw mut t23w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t20[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<0>(x7[0]) as usize), t23).write(vgetq_lane_u32::<0>(t22[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t20[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<1>(x7[0]) as usize), t23).write(vgetq_lane_u32::<1>(t22[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t20[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<2>(x7[0]) as usize), t23).write(vgetq_lane_u32::<2>(t22[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t20[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<3>(x7[0]) as usize), t23).write(vgetq_lane_u32::<3>(t22[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t20[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<0>(x7[1]) as usize), t23).write(vgetq_lane_u32::<0>(t22[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t20[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<1>(x7[1]) as usize), t23).write(vgetq_lane_u32::<1>(t22[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t20[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<2>(x7[1]) as usize), t23).write(vgetq_lane_u32::<2>(t22[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t20[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<3>(x7[1]) as usize), t23).write(vgetq_lane_u32::<3>(t22[1]));
				let t24: [uint32x4_t; 2] = [vandq_u32(t20[0], live[0]), vandq_u32(t20[1], live[1])];
				let t25 = x7;
				x7 = [vsubq_u32(x7[0], t24[0]), vsubq_u32(x7[1], t24[1])];
			}
			b5__p(l, lid0, t8);
			let t26 = b2_o4s_p(l, lid0, t8, arg4_x3.wrapping_add((32u64).wrapping_mul(4u64) as usize), 1u32);
		}
		let t27: [uint32x4_t; 2] = [vbicq_u32(vandq_u32(t0[0], live[0]), t1[0]), vbicq_u32(vandq_u32(t0[1], live[1]), t1[1])];
	}
	if any(&live) {
		x8 = 0u32;
		let mut t28 = live;
		loop {
			// Lanes part: each its own rounds.
			let t29 = [vdupq_n_u32(if ((x8) < (65536u32)) { u32::MAX } else { 0 }); 2];
			t28 = [vandq_u32(t28[0], t29[0]), vandq_u32(t28[1], t29[1])];
			if !(any(&t28)) { break; }
			let t30 = b4_o4_p(l, lid0, t28, arg4_x3.wrapping_add((32u64).wrapping_mul(4u64) as usize));
			if ((t30) >= (x4)) {
				let t31 = [vdupq_n_u32(if ((1i32) != 0) { u32::MAX } else { 0 }); 2];
				res = [vbslq_u32(t28[0], t31[0], res[0]), vbslq_u32(t28[1], t31[1], res[1])];
				live = [vbicq_u32(live[0], t28[0]), vbicq_u32(live[1], t28[1])];
			}
			let t32: [uint32x4_t; 2] = [vandq_u32(t28[0], live[0]), vandq_u32(t28[1], live[1])];
			let t33 = x8;
			x8 = (x8).wrapping_add(1u32);
			t28 = [vandq_u32(t28[0], live[0]), vandq_u32(t28[1], live[1])];
		}
		if any(&live) {
			let t34 = [vdupq_n_u32(if ((0i32) != 0) { u32::MAX } else { 0 }); 2];
			res = [vbslq_u32(live[0], t34[0], res[0]), vbslq_u32(live[1], t34[1], res[1])];
			live = [vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])];
		}
	}
	res
}

/// `ukl_sg_fill`.
#[inline(always)]
unsafe fn b1_r3sso4_f(l: &Launch, lid0: u32, arg3: *const u8, x1: u32, x2: u32, arg4_x3: *const u8) -> [uint32x4_t; 2] {
	let mut x4: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7] = [[Z; 2]; 3];
	let mut live = [vdupq_n_u32(u32::MAX); 2];
	let mut res = [vdupq_n_u32(0); 2];
	x4 = (((x1).wrapping_add(256u32)).wrapping_sub(1u32)).checked_div(256u32).unwrap_or(0);
	let mut t0 = live;
	let mut t1 = [vdupq_n_u32(0); 2];
	loop {
		// Lanes part: each its own rounds.
		let t2 = [vdupq_n_u32(if true { u32::MAX } else { 0 }); 2];
		t0 = [vandq_u32(vbicq_u32(t0[0], t1[0]), t2[0]), vandq_u32(vbicq_u32(t0[1], t1[1]), t2[1])];
		if !(any(&t0)) { break; }
		let t3 = b4_o4_p(l, lid0, t0, arg4_x3.wrapping_add((0u64).wrapping_mul(4u64) as usize));
		let t4: [uint32x4_t; 2];
		if ((t3) < (x4)) {
			t4 = b2_o4s_p(l, lid0, t0, arg4_x3.wrapping_add((0u64).wrapping_mul(4u64) as usize), 1u32);
		} else {
			t4 = [vdupq_n_u32(x4); 2];
		}
		x5 = t4;
		let t5 = [vdupq_n_u32(x4); 2];
		let t6: [uint32x4_t; 2] = [vcgeq_u32(x5[0], t5[0]), vcgeq_u32(x5[1], t5[1])];
		let t7: [uint32x4_t; 2] = [vandq_u32(t0[0], t6[0]), vandq_u32(t0[1], t6[1])];
		if any(&t7) {
			t1 = [vorrq_u32(t1[0], t7[0]), vorrq_u32(t1[1], t7[1])];
		}
		let t8: [uint32x4_t; 2] = [vbicq_u32(vandq_u32(t0[0], live[0]), t1[0]), vbicq_u32(vandq_u32(t0[1], live[1]), t1[1])];
		if any(&t8) {
			let t9 = [vdupq_n_u32(256u32); 2];
			let t10: [uint32x4_t; 2] = [vmulq_u32(x5[0], t9[0]), vmulq_u32(x5[1], t9[1])];
			let t11: [uint32x4_t; 2] = [vaddq_u32(t10[0], t9[0]), vaddq_u32(t10[1], t9[1])];
			let t12 = [vdupq_n_u32(x1); 2];
			let t13: [uint32x4_t; 2] = [vcltq_u32(t11[0], t12[0]), vcltq_u32(t11[1], t12[1])];
			let mut t14 = [vdupq_n_u32(0); 2];
			let t15: [uint32x4_t; 2] = [vandq_u32(t8[0], t13[0]), vandq_u32(t8[1], t13[1])];
			let t16: [uint32x4_t; 2] = [vbicq_u32(t8[0], t13[0]), vbicq_u32(t8[1], t13[1])];
			{
				let t17: [uint32x4_t; 2] = [vmulq_u32(x5[0], t9[0]), vmulq_u32(x5[1], t9[1])];
				let t18: [uint32x4_t; 2] = [vaddq_u32(t17[0], t9[0]), vaddq_u32(t17[1], t9[1])];
				t14 = [vbslq_u32(t15[0], t18[0], t14[0]), vbslq_u32(t15[1], t18[1], t14[1])];
			}
			{
				let t19 = [vdupq_n_u32(x1); 2];
				t14 = [vbslq_u32(t16[0], t19[0], t14[0]), vbslq_u32(t16[1], t19[1], t14[1])];
			}
			x6 = t14;
			x7 = [vmulq_u32(x5[0], t9[0]), vmulq_u32(x5[1], t9[1])];
			let mut t20 = t8;
			loop {
				// Lanes part: each its own rounds.
				let t21: [uint32x4_t; 2] = [vcltq_u32(x7[0], x6[0]), vcltq_u32(x7[1], x6[1])];
				t20 = [vandq_u32(t20[0], t21[0]), vandq_u32(t20[1], t21[1])];
				if !(any(&t20)) { break; }
				let t22 = [vdupq_n_u32(x2); 2];
				let mut t23w = 0u32;
				let t23 = core::hint::black_box(&raw mut t23w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t20[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<0>(x7[0]) as usize), t23).write(vgetq_lane_u32::<0>(t22[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t20[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<1>(x7[0]) as usize), t23).write(vgetq_lane_u32::<1>(t22[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t20[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<2>(x7[0]) as usize), t23).write(vgetq_lane_u32::<2>(t22[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t20[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<3>(x7[0]) as usize), t23).write(vgetq_lane_u32::<3>(t22[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t20[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<0>(x7[1]) as usize), t23).write(vgetq_lane_u32::<0>(t22[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t20[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<1>(x7[1]) as usize), t23).write(vgetq_lane_u32::<1>(t22[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t20[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<2>(x7[1]) as usize), t23).write(vgetq_lane_u32::<2>(t22[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t20[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<3>(x7[1]) as usize), t23).write(vgetq_lane_u32::<3>(t22[1]));
				let t24: [uint32x4_t; 2] = [vandq_u32(t20[0], live[0]), vandq_u32(t20[1], live[1])];
				let t25 = x7;
				x7 = [vsubq_u32(x7[0], t24[0]), vsubq_u32(x7[1], t24[1])];
			}
			b5__p(l, lid0, t8);
			let t26 = b2_o4s_p(l, lid0, t8, arg4_x3.wrapping_add((32u64).wrapping_mul(4u64) as usize), 1u32);
		}
		let t27: [uint32x4_t; 2] = [vbicq_u32(vandq_u32(t0[0], live[0]), t1[0]), vbicq_u32(vandq_u32(t0[1], live[1]), t1[1])];
	}
	if any(&live) {
		x8 = 0u32;
		let mut t28 = live;
		loop {
			// Lanes part: each its own rounds.
			let t29 = [vdupq_n_u32(if ((x8) < (65536u32)) { u32::MAX } else { 0 }); 2];
			t28 = [vandq_u32(t28[0], t29[0]), vandq_u32(t28[1], t29[1])];
			if !(any(&t28)) { break; }
			let t30 = b4_o4_p(l, lid0, t28, arg4_x3.wrapping_add((32u64).wrapping_mul(4u64) as usize));
			if ((t30) >= (x4)) {
				let t31 = [vdupq_n_u32(if ((1i32) != 0) { u32::MAX } else { 0 }); 2];
				res = [vbslq_u32(t28[0], t31[0], res[0]), vbslq_u32(t28[1], t31[1], res[1])];
				live = [vbicq_u32(live[0], t28[0]), vbicq_u32(live[1], t28[1])];
			}
			let t32: [uint32x4_t; 2] = [vandq_u32(t28[0], live[0]), vandq_u32(t28[1], live[1])];
			let t33 = x8;
			x8 = (x8).wrapping_add(1u32);
			t28 = [vandq_u32(t28[0], live[0]), vandq_u32(t28[1], live[1])];
		}
		if any(&live) {
			let t34 = [vdupq_n_u32(if ((0i32) != 0) { u32::MAX } else { 0 }); 2];
			res = [vbslq_u32(live[0], t34[0], res[0]), vbslq_u32(live[1], t34[1], res[1])];
			live = [vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])];
		}
	}
	res
}

/// `ukl_atomic_add`.
#[inline(always)]
unsafe fn b2_o4s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg4_x0: *const u8, x1: u32) -> [uint32x4_t; 2] {
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..2 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); }
	let mut t1 = [0u32; 8];
	let mut t2 = 0u32;
	for j in 0..8 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: [uint32x4_t; 2] = [vld1q_u32(t1.as_ptr().add(0)), vld1q_u32(t1.as_ptr().add(4))];
	let t4 = AtomicU32::from_ptr(arg4_x0 as *mut u32).fetch_add((x1).wrapping_mul(t2), Relaxed);
	res = [vmlaq_u32(vdupq_n_u32(t4), t3[0], vdupq_n_u32(x1)), vmlaq_u32(vdupq_n_u32(t4), t3[1], vdupq_n_u32(x1))];
	return res;
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3sllig_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: [uint32x4_t; 2], x6: [uint32x4_t; 2], x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x11: u32 = 0;
	let [mut x9, mut x12, mut x13] = [[Z; 2]; 3];
	let [mut x10, mut x14] = [[Z; 4]; 2];
	let mut live = k;
	let t0: [uint32x4_t; 2] = [vmvnq_u32(x5[0]), vmvnq_u32(x5[1])];
	let t1: [uint32x4_t; 2] = [vandq_u32(live[0], t0[0]), vandq_u32(live[1], t0[1])];
	if any(&t1) {
		let t2: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
		let t3 = [vdupq_n_u32(x4); 2];
		let t4: [uint32x4_t; 2] = [vcltq_u32(t2[0], t3[0]), vcltq_u32(t2[1], t3[1])];
		let t5: [uint32x4_t; 2] = [vandq_u32(t1[0], t4[0]), vandq_u32(t1[1], t4[1])];
		if any(&t5) {
			let t6 = b7_r0r1g_p(l, lid0, t5, arg0, arg1);
			b6_ag4r2l_p(l, lid0, t5, arg2, t6);
		}
		live = [vbicq_u32(live[0], t1[0]), vbicq_u32(live[1], t1[1])];
	}
	if any(&live) {
		x9 = [vdupq_n_u32(4294967295u32); 2];
		let t7: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
		let t8 = [vdupq_n_u32(x4); 2];
		let t9: [uint32x4_t; 2] = [vcltq_u32(t7[0], t8[0]), vcltq_u32(t7[1], t8[1])];
		let t10: [uint32x4_t; 2] = [vandq_u32(live[0], t9[0]), vandq_u32(live[1], t9[1])];
		if any(&t10) {
			x10 = b8_r0r1g_p(l, lid0, t10, arg0, arg1);
			let t11: u64 = (1u64).wrapping_shl((32u64) as u32);
			let t12 = [vdupq_n_u32((t11) as u32); 2];
			let t13 = [vdupq_n_u32(((t11) >> 32) as u32); 2];
			let t14: [uint32x4_t; 4] = [vandq_u32(x10[0], t12[0]), vandq_u32(x10[1], t12[1]), vandq_u32(x10[2], t13[0]), vandq_u32(x10[3], t13[1])];
			let t15 = [vdupq_n_u32(0u32); 2];
			let t16: [uint32x4_t; 2] = [veq64q_u32(t14[0], t14[2], t15[0], vdupq_n_u32(0)), veq64q_u32(t14[1], t14[3], t15[1], vdupq_n_u32(0))];
			let t17: [uint32x4_t; 2] = [vmvnq_u32(t16[0]), vmvnq_u32(t16[1])];
			let mut t18 = [vdupq_n_u32(0); 2];
			let t19: [uint32x4_t; 2] = [vandq_u32(t10[0], t17[0]), vandq_u32(t10[1], t17[1])];
			let t20: [uint32x4_t; 2] = [vbicq_u32(t10[0], t17[0]), vbicq_u32(t10[1], t17[1])];
			{
				let t21: [uint32x4_t; 2] = [x10[0], x10[1]];
				let t22 = [vdupq_n_u32(2147483648u32); 2];
				let t23: [uint32x4_t; 2] = [vorrq_u32(t22[0], t21[0]), vorrq_u32(t22[1], t21[1])];
				t18 = [vbslq_u32(t19[0], t23[0], t18[0]), vbslq_u32(t19[1], t23[1], t18[1])];
			}
			{
				let t24: [uint32x4_t; 2] = [x10[0], x10[1]];
				t18 = [vbslq_u32(t20[0], t24[0], t18[0]), vbslq_u32(t20[1], t24[1], t18[1])];
			}
			x9 = [vbslq_u32(t10[0], t18[0], x9[0]), vbslq_u32(t10[1], t18[1], x9[1])];
			b6_ag4r2l_p(l, lid0, t10, arg2, x9);
		}
		b9_r3gi_p(l, lid0, live, arg3, x7);
		let t25 = [vdupq_n_u32(x4); 2];
		let t26: [uint32x4_t; 2] = [vcgeq_u32(t7[0], t25[0]), vcgeq_u32(t7[1], t25[1])];
		let t27: [uint32x4_t; 2] = [vandq_u32(live[0], t26[0]), vandq_u32(live[1], t26[1])];
		{
			live = [vbicq_u32(live[0], t27[0]), vbicq_u32(live[1], t27[1])];
		}
		if any(&live) {
			x11 = 0u32;
			let mut t28 = live;
			loop {
				// Lanes part: each its own rounds.
				let t29 = [vdupq_n_u32(2147483648u32); 2];
				let t30: [uint32x4_t; 2] = [vandq_u32(x9[0], t29[0]), vandq_u32(x9[1], t29[1])];
				let t31 = [vdupq_n_u32(0u32); 2];
				let t32: [uint32x4_t; 2] = [vcneq_u32(t30[0], t31[0]), vcneq_u32(t30[1], t31[1])];
				let t33 = [vdupq_n_u32(4294967294u32); 2];
				let t34: [uint32x4_t; 2] = [vcltq_u32(x9[0], t33[0]), vcltq_u32(x9[1], t33[1])];
				let t35: [uint32x4_t; 2] = [vandq_u32(t32[0], t34[0]), vandq_u32(t32[1], t34[1])];
				let t36: [uint32x4_t; 2] = [vandq_u32(vdupq_n_u32(if ((x11) < (7u32)) { u32::MAX } else { 0 }), t35[0]), vandq_u32(vdupq_n_u32(if ((x11) < (7u32)) { u32::MAX } else { 0 }), t35[1])];
				t28 = [vandq_u32(t28[0], t36[0]), vandq_u32(t28[1], t36[1])];
				if !(any(&t28)) { break; }
				let t37 = [vdupq_n_u32(2147483647u32); 2];
				x12 = [vandq_u32(x9[0], t37[0]), vandq_u32(x9[1], t37[1])];
				x13 = t33;
				let t38 = b10_r3ll_p(l, lid0, t28, arg3, x12, x6);
				let t39: [uint32x4_t; 2] = [vandq_u32(t28[0], t38[0]), vandq_u32(t28[1], t38[1])];
				if any(&t39) {
					let t40 = b11_al4r2_p(l, lid0, t39, arg2, x12);
					x13 = [vbslq_u32(t39[0], t40[0], x13[0]), vbslq_u32(t39[1], t40[1], x13[1])];
				}
				let t41: [uint32x4_t; 2] = [vceqq_u32(x13[0], t33[0]), vceqq_u32(x13[1], t33[1])];
				let t42: [uint32x4_t; 2] = [vandq_u32(t28[0], t41[0]), vandq_u32(t28[1], t41[1])];
				if any(&t42) {
					x14 = b8_r0r1l_p(l, lid0, t42, arg0, arg1, x12);
					let t43: u64 = (1u64).wrapping_shl((32u64) as u32);
					let t44 = [vdupq_n_u32((t43) as u32); 2];
					let t45 = [vdupq_n_u32(((t43) >> 32) as u32); 2];
					let t46: [uint32x4_t; 4] = [vandq_u32(x14[0], t44[0]), vandq_u32(x14[1], t44[1]), vandq_u32(x14[2], t45[0]), vandq_u32(x14[3], t45[1])];
					let t47: [uint32x4_t; 2] = [veq64q_u32(t46[0], t46[2], t31[0], vdupq_n_u32(0)), veq64q_u32(t46[1], t46[3], t31[1], vdupq_n_u32(0))];
					let t48: [uint32x4_t; 2] = [vmvnq_u32(t47[0]), vmvnq_u32(t47[1])];
					let mut t49 = [vdupq_n_u32(0); 2];
					let t50: [uint32x4_t; 2] = [vandq_u32(t42[0], t48[0]), vandq_u32(t42[1], t48[1])];
					let t51: [uint32x4_t; 2] = [vbicq_u32(t42[0], t48[0]), vbicq_u32(t42[1], t48[1])];
					{
						let t52: [uint32x4_t; 2] = [x14[0], x14[1]];
						let t53: [uint32x4_t; 2] = [vorrq_u32(t29[0], t52[0]), vorrq_u32(t29[1], t52[1])];
						t49 = [vbslq_u32(t50[0], t53[0], t49[0]), vbslq_u32(t50[1], t53[1], t49[1])];
					}
					{
						let t54: [uint32x4_t; 2] = [x14[0], x14[1]];
						t49 = [vbslq_u32(t51[0], t54[0], t49[0]), vbslq_u32(t51[1], t54[1], t49[1])];
					}
					x13 = [vbslq_u32(t42[0], t49[0], x13[0]), vbslq_u32(t42[1], t49[1], x13[1])];
				}
				x9 = [vbslq_u32(t28[0], x13[0], x9[0]), vbslq_u32(t28[1], x13[1], x9[1])];
				let t55: [uint32x4_t; 2] = [vandq_u32(t28[0], live[0]), vandq_u32(t28[1], live[1])];
				let t56 = x11;
				x11 = (x11).wrapping_add(1u32);
			}
			let t57 = [vdupq_n_u32(2147483648u32); 2];
			let t58: [uint32x4_t; 2] = [vandq_u32(x9[0], t57[0]), vandq_u32(x9[1], t57[1])];
			let t59 = [vdupq_n_u32(0u32); 2];
			let t60: [uint32x4_t; 2] = [vcneq_u32(t58[0], t59[0]), vcneq_u32(t58[1], t59[1])];
			let t61 = [vdupq_n_u32(4294967294u32); 2];
			let t62: [uint32x4_t; 2] = [vcltq_u32(x9[0], t61[0]), vcltq_u32(x9[1], t61[1])];
			let t63: [uint32x4_t; 2] = [vandq_u32(t60[0], t62[0]), vandq_u32(t60[1], t62[1])];
			let t64: [uint32x4_t; 2] = [vandq_u32(live[0], t63[0]), vandq_u32(live[1], t63[1])];
			if any(&t64) {
				let t65 = [vdupq_n_u32(2147483647u32); 2];
				let t66: [uint32x4_t; 2] = [vandq_u32(x9[0], t65[0]), vandq_u32(x9[1], t65[1])];
				let t67 = b7_r0r1l_p(l, lid0, t64, arg0, arg1, t66);
				x9 = [vbslq_u32(t64[0], t67[0], x9[0]), vbslq_u32(t64[1], t67[1], x9[1])];
			}
			b6_ag4r2l_p(l, lid0, live, arg2, x9);
		}
	}
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3sllig_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: [uint32x4_t; 2], x6: [uint32x4_t; 2], x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x11: u32 = 0;
	let [mut x9, mut x12, mut x13] = [[Z; 2]; 3];
	let [mut x10, mut x14] = [[Z; 4]; 2];
	let mut live = [vdupq_n_u32(u32::MAX); 2];
	let t0: [uint32x4_t; 2] = [vmvnq_u32(x5[0]), vmvnq_u32(x5[1])];
	if any(&t0) {
		let t1: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
		let t2 = [vdupq_n_u32(x4); 2];
		let t3: [uint32x4_t; 2] = [vcltq_u32(t1[0], t2[0]), vcltq_u32(t1[1], t2[1])];
		let t4: [uint32x4_t; 2] = [vandq_u32(t0[0], t3[0]), vandq_u32(t0[1], t3[1])];
		if any(&t4) {
			let t5 = b7_r0r1g_p(l, lid0, t4, arg0, arg1);
			b6_ag4r2l_p(l, lid0, t4, arg2, t5);
		}
		live = [vbicq_u32(live[0], t0[0]), vbicq_u32(live[1], t0[1])];
	}
	if any(&live) {
		x9 = [vdupq_n_u32(4294967295u32); 2];
		let t6: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
		let t7 = [vdupq_n_u32(x4); 2];
		let t8: [uint32x4_t; 2] = [vcltq_u32(t6[0], t7[0]), vcltq_u32(t6[1], t7[1])];
		let t9: [uint32x4_t; 2] = [vandq_u32(live[0], t8[0]), vandq_u32(live[1], t8[1])];
		if any(&t9) {
			x10 = b8_r0r1g_p(l, lid0, t9, arg0, arg1);
			let t10: u64 = (1u64).wrapping_shl((32u64) as u32);
			let t11 = [vdupq_n_u32((t10) as u32); 2];
			let t12 = [vdupq_n_u32(((t10) >> 32) as u32); 2];
			let t13: [uint32x4_t; 4] = [vandq_u32(x10[0], t11[0]), vandq_u32(x10[1], t11[1]), vandq_u32(x10[2], t12[0]), vandq_u32(x10[3], t12[1])];
			let t14 = [vdupq_n_u32(0u32); 2];
			let t15: [uint32x4_t; 2] = [veq64q_u32(t13[0], t13[2], t14[0], vdupq_n_u32(0)), veq64q_u32(t13[1], t13[3], t14[1], vdupq_n_u32(0))];
			let t16: [uint32x4_t; 2] = [vmvnq_u32(t15[0]), vmvnq_u32(t15[1])];
			let mut t17 = [vdupq_n_u32(0); 2];
			let t18: [uint32x4_t; 2] = [vandq_u32(t9[0], t16[0]), vandq_u32(t9[1], t16[1])];
			let t19: [uint32x4_t; 2] = [vbicq_u32(t9[0], t16[0]), vbicq_u32(t9[1], t16[1])];
			{
				let t20: [uint32x4_t; 2] = [x10[0], x10[1]];
				let t21 = [vdupq_n_u32(2147483648u32); 2];
				let t22: [uint32x4_t; 2] = [vorrq_u32(t21[0], t20[0]), vorrq_u32(t21[1], t20[1])];
				t17 = [vbslq_u32(t18[0], t22[0], t17[0]), vbslq_u32(t18[1], t22[1], t17[1])];
			}
			{
				let t23: [uint32x4_t; 2] = [x10[0], x10[1]];
				t17 = [vbslq_u32(t19[0], t23[0], t17[0]), vbslq_u32(t19[1], t23[1], t17[1])];
			}
			x9 = [vbslq_u32(t9[0], t17[0], x9[0]), vbslq_u32(t9[1], t17[1], x9[1])];
			b6_ag4r2l_p(l, lid0, t9, arg2, x9);
		}
		b9_r3gi_p(l, lid0, live, arg3, x7);
		let t24 = [vdupq_n_u32(x4); 2];
		let t25: [uint32x4_t; 2] = [vcgeq_u32(t6[0], t24[0]), vcgeq_u32(t6[1], t24[1])];
		let t26: [uint32x4_t; 2] = [vandq_u32(live[0], t25[0]), vandq_u32(live[1], t25[1])];
		{
			live = [vbicq_u32(live[0], t26[0]), vbicq_u32(live[1], t26[1])];
		}
		if any(&live) {
			x11 = 0u32;
			let mut t27 = live;
			loop {
				// Lanes part: each its own rounds.
				let t28 = [vdupq_n_u32(2147483648u32); 2];
				let t29: [uint32x4_t; 2] = [vandq_u32(x9[0], t28[0]), vandq_u32(x9[1], t28[1])];
				let t30 = [vdupq_n_u32(0u32); 2];
				let t31: [uint32x4_t; 2] = [vcneq_u32(t29[0], t30[0]), vcneq_u32(t29[1], t30[1])];
				let t32 = [vdupq_n_u32(4294967294u32); 2];
				let t33: [uint32x4_t; 2] = [vcltq_u32(x9[0], t32[0]), vcltq_u32(x9[1], t32[1])];
				let t34: [uint32x4_t; 2] = [vandq_u32(t31[0], t33[0]), vandq_u32(t31[1], t33[1])];
				let t35: [uint32x4_t; 2] = [vandq_u32(vdupq_n_u32(if ((x11) < (7u32)) { u32::MAX } else { 0 }), t34[0]), vandq_u32(vdupq_n_u32(if ((x11) < (7u32)) { u32::MAX } else { 0 }), t34[1])];
				t27 = [vandq_u32(t27[0], t35[0]), vandq_u32(t27[1], t35[1])];
				if !(any(&t27)) { break; }
				let t36 = [vdupq_n_u32(2147483647u32); 2];
				x12 = [vandq_u32(x9[0], t36[0]), vandq_u32(x9[1], t36[1])];
				x13 = t32;
				let t37 = b10_r3ll_p(l, lid0, t27, arg3, x12, x6);
				let t38: [uint32x4_t; 2] = [vandq_u32(t27[0], t37[0]), vandq_u32(t27[1], t37[1])];
				if any(&t38) {
					let t39 = b11_al4r2_p(l, lid0, t38, arg2, x12);
					x13 = [vbslq_u32(t38[0], t39[0], x13[0]), vbslq_u32(t38[1], t39[1], x13[1])];
				}
				let t40: [uint32x4_t; 2] = [vceqq_u32(x13[0], t32[0]), vceqq_u32(x13[1], t32[1])];
				let t41: [uint32x4_t; 2] = [vandq_u32(t27[0], t40[0]), vandq_u32(t27[1], t40[1])];
				if any(&t41) {
					x14 = b8_r0r1l_p(l, lid0, t41, arg0, arg1, x12);
					let t42: u64 = (1u64).wrapping_shl((32u64) as u32);
					let t43 = [vdupq_n_u32((t42) as u32); 2];
					let t44 = [vdupq_n_u32(((t42) >> 32) as u32); 2];
					let t45: [uint32x4_t; 4] = [vandq_u32(x14[0], t43[0]), vandq_u32(x14[1], t43[1]), vandq_u32(x14[2], t44[0]), vandq_u32(x14[3], t44[1])];
					let t46: [uint32x4_t; 2] = [veq64q_u32(t45[0], t45[2], t30[0], vdupq_n_u32(0)), veq64q_u32(t45[1], t45[3], t30[1], vdupq_n_u32(0))];
					let t47: [uint32x4_t; 2] = [vmvnq_u32(t46[0]), vmvnq_u32(t46[1])];
					let mut t48 = [vdupq_n_u32(0); 2];
					let t49: [uint32x4_t; 2] = [vandq_u32(t41[0], t47[0]), vandq_u32(t41[1], t47[1])];
					let t50: [uint32x4_t; 2] = [vbicq_u32(t41[0], t47[0]), vbicq_u32(t41[1], t47[1])];
					{
						let t51: [uint32x4_t; 2] = [x14[0], x14[1]];
						let t52: [uint32x4_t; 2] = [vorrq_u32(t28[0], t51[0]), vorrq_u32(t28[1], t51[1])];
						t48 = [vbslq_u32(t49[0], t52[0], t48[0]), vbslq_u32(t49[1], t52[1], t48[1])];
					}
					{
						let t53: [uint32x4_t; 2] = [x14[0], x14[1]];
						t48 = [vbslq_u32(t50[0], t53[0], t48[0]), vbslq_u32(t50[1], t53[1], t48[1])];
					}
					x13 = [vbslq_u32(t41[0], t48[0], x13[0]), vbslq_u32(t41[1], t48[1], x13[1])];
				}
				x9 = [vbslq_u32(t27[0], x13[0], x9[0]), vbslq_u32(t27[1], x13[1], x9[1])];
				let t54: [uint32x4_t; 2] = [vandq_u32(t27[0], live[0]), vandq_u32(t27[1], live[1])];
				let t55 = x11;
				x11 = (x11).wrapping_add(1u32);
			}
			let t56 = [vdupq_n_u32(2147483648u32); 2];
			let t57: [uint32x4_t; 2] = [vandq_u32(x9[0], t56[0]), vandq_u32(x9[1], t56[1])];
			let t58 = [vdupq_n_u32(0u32); 2];
			let t59: [uint32x4_t; 2] = [vcneq_u32(t57[0], t58[0]), vcneq_u32(t57[1], t58[1])];
			let t60 = [vdupq_n_u32(4294967294u32); 2];
			let t61: [uint32x4_t; 2] = [vcltq_u32(x9[0], t60[0]), vcltq_u32(x9[1], t60[1])];
			let t62: [uint32x4_t; 2] = [vandq_u32(t59[0], t61[0]), vandq_u32(t59[1], t61[1])];
			let t63: [uint32x4_t; 2] = [vandq_u32(live[0], t62[0]), vandq_u32(live[1], t62[1])];
			if any(&t63) {
				let t64 = [vdupq_n_u32(2147483647u32); 2];
				let t65: [uint32x4_t; 2] = [vandq_u32(x9[0], t64[0]), vandq_u32(x9[1], t64[1])];
				let t66 = b7_r0r1l_p(l, lid0, t63, arg0, arg1, t65);
				x9 = [vbslq_u32(t63[0], t66[0], x9[0]), vbslq_u32(t63[1], t66[1], x9[1])];
			}
			b6_ag4r2l_p(l, lid0, live, arg2, x9);
		}
	}
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3slllg_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: [uint32x4_t; 2], x6: [uint32x4_t; 2], x7: [uint32x4_t; 2]) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x11: u32 = 0;
	let [mut x9, mut x12, mut x13] = [[Z; 2]; 3];
	let [mut x10, mut x14] = [[Z; 4]; 2];
	let mut live = k;
	let t0: [uint32x4_t; 2] = [vmvnq_u32(x5[0]), vmvnq_u32(x5[1])];
	let t1: [uint32x4_t; 2] = [vandq_u32(live[0], t0[0]), vandq_u32(live[1], t0[1])];
	if any(&t1) {
		let t2: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
		let t3 = [vdupq_n_u32(x4); 2];
		let t4: [uint32x4_t; 2] = [vcltq_u32(t2[0], t3[0]), vcltq_u32(t2[1], t3[1])];
		let t5: [uint32x4_t; 2] = [vandq_u32(t1[0], t4[0]), vandq_u32(t1[1], t4[1])];
		if any(&t5) {
			let t6 = b7_r0r1g_p(l, lid0, t5, arg0, arg1);
			b6_ag4r2l_p(l, lid0, t5, arg2, t6);
		}
		live = [vbicq_u32(live[0], t1[0]), vbicq_u32(live[1], t1[1])];
	}
	if any(&live) {
		x9 = [vdupq_n_u32(4294967295u32); 2];
		let t7: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
		let t8 = [vdupq_n_u32(x4); 2];
		let t9: [uint32x4_t; 2] = [vcltq_u32(t7[0], t8[0]), vcltq_u32(t7[1], t8[1])];
		let t10: [uint32x4_t; 2] = [vandq_u32(live[0], t9[0]), vandq_u32(live[1], t9[1])];
		if any(&t10) {
			x10 = b8_r0r1g_p(l, lid0, t10, arg0, arg1);
			let t11: u64 = (1u64).wrapping_shl((32u64) as u32);
			let t12 = [vdupq_n_u32((t11) as u32); 2];
			let t13 = [vdupq_n_u32(((t11) >> 32) as u32); 2];
			let t14: [uint32x4_t; 4] = [vandq_u32(x10[0], t12[0]), vandq_u32(x10[1], t12[1]), vandq_u32(x10[2], t13[0]), vandq_u32(x10[3], t13[1])];
			let t15 = [vdupq_n_u32(0u32); 2];
			let t16: [uint32x4_t; 2] = [veq64q_u32(t14[0], t14[2], t15[0], vdupq_n_u32(0)), veq64q_u32(t14[1], t14[3], t15[1], vdupq_n_u32(0))];
			let t17: [uint32x4_t; 2] = [vmvnq_u32(t16[0]), vmvnq_u32(t16[1])];
			let mut t18 = [vdupq_n_u32(0); 2];
			let t19: [uint32x4_t; 2] = [vandq_u32(t10[0], t17[0]), vandq_u32(t10[1], t17[1])];
			let t20: [uint32x4_t; 2] = [vbicq_u32(t10[0], t17[0]), vbicq_u32(t10[1], t17[1])];
			{
				let t21: [uint32x4_t; 2] = [x10[0], x10[1]];
				let t22 = [vdupq_n_u32(2147483648u32); 2];
				let t23: [uint32x4_t; 2] = [vorrq_u32(t22[0], t21[0]), vorrq_u32(t22[1], t21[1])];
				t18 = [vbslq_u32(t19[0], t23[0], t18[0]), vbslq_u32(t19[1], t23[1], t18[1])];
			}
			{
				let t24: [uint32x4_t; 2] = [x10[0], x10[1]];
				t18 = [vbslq_u32(t20[0], t24[0], t18[0]), vbslq_u32(t20[1], t24[1], t18[1])];
			}
			x9 = [vbslq_u32(t10[0], t18[0], x9[0]), vbslq_u32(t10[1], t18[1], x9[1])];
			b6_ag4r2l_p(l, lid0, t10, arg2, x9);
		}
		b9_r3gl_p(l, lid0, live, arg3, x7);
		let t25 = [vdupq_n_u32(x4); 2];
		let t26: [uint32x4_t; 2] = [vcgeq_u32(t7[0], t25[0]), vcgeq_u32(t7[1], t25[1])];
		let t27: [uint32x4_t; 2] = [vandq_u32(live[0], t26[0]), vandq_u32(live[1], t26[1])];
		{
			live = [vbicq_u32(live[0], t27[0]), vbicq_u32(live[1], t27[1])];
		}
		if any(&live) {
			x11 = 0u32;
			let mut t28 = live;
			loop {
				// Lanes part: each its own rounds.
				let t29 = [vdupq_n_u32(2147483648u32); 2];
				let t30: [uint32x4_t; 2] = [vandq_u32(x9[0], t29[0]), vandq_u32(x9[1], t29[1])];
				let t31 = [vdupq_n_u32(0u32); 2];
				let t32: [uint32x4_t; 2] = [vcneq_u32(t30[0], t31[0]), vcneq_u32(t30[1], t31[1])];
				let t33 = [vdupq_n_u32(4294967294u32); 2];
				let t34: [uint32x4_t; 2] = [vcltq_u32(x9[0], t33[0]), vcltq_u32(x9[1], t33[1])];
				let t35: [uint32x4_t; 2] = [vandq_u32(t32[0], t34[0]), vandq_u32(t32[1], t34[1])];
				let t36: [uint32x4_t; 2] = [vandq_u32(vdupq_n_u32(if ((x11) < (7u32)) { u32::MAX } else { 0 }), t35[0]), vandq_u32(vdupq_n_u32(if ((x11) < (7u32)) { u32::MAX } else { 0 }), t35[1])];
				t28 = [vandq_u32(t28[0], t36[0]), vandq_u32(t28[1], t36[1])];
				if !(any(&t28)) { break; }
				let t37 = [vdupq_n_u32(2147483647u32); 2];
				x12 = [vandq_u32(x9[0], t37[0]), vandq_u32(x9[1], t37[1])];
				x13 = t33;
				let t38 = b10_r3ll_p(l, lid0, t28, arg3, x12, x6);
				let t39: [uint32x4_t; 2] = [vandq_u32(t28[0], t38[0]), vandq_u32(t28[1], t38[1])];
				if any(&t39) {
					let t40 = b11_al4r2_p(l, lid0, t39, arg2, x12);
					x13 = [vbslq_u32(t39[0], t40[0], x13[0]), vbslq_u32(t39[1], t40[1], x13[1])];
				}
				let t41: [uint32x4_t; 2] = [vceqq_u32(x13[0], t33[0]), vceqq_u32(x13[1], t33[1])];
				let t42: [uint32x4_t; 2] = [vandq_u32(t28[0], t41[0]), vandq_u32(t28[1], t41[1])];
				if any(&t42) {
					x14 = b8_r0r1l_p(l, lid0, t42, arg0, arg1, x12);
					let t43: u64 = (1u64).wrapping_shl((32u64) as u32);
					let t44 = [vdupq_n_u32((t43) as u32); 2];
					let t45 = [vdupq_n_u32(((t43) >> 32) as u32); 2];
					let t46: [uint32x4_t; 4] = [vandq_u32(x14[0], t44[0]), vandq_u32(x14[1], t44[1]), vandq_u32(x14[2], t45[0]), vandq_u32(x14[3], t45[1])];
					let t47: [uint32x4_t; 2] = [veq64q_u32(t46[0], t46[2], t31[0], vdupq_n_u32(0)), veq64q_u32(t46[1], t46[3], t31[1], vdupq_n_u32(0))];
					let t48: [uint32x4_t; 2] = [vmvnq_u32(t47[0]), vmvnq_u32(t47[1])];
					let mut t49 = [vdupq_n_u32(0); 2];
					let t50: [uint32x4_t; 2] = [vandq_u32(t42[0], t48[0]), vandq_u32(t42[1], t48[1])];
					let t51: [uint32x4_t; 2] = [vbicq_u32(t42[0], t48[0]), vbicq_u32(t42[1], t48[1])];
					{
						let t52: [uint32x4_t; 2] = [x14[0], x14[1]];
						let t53: [uint32x4_t; 2] = [vorrq_u32(t29[0], t52[0]), vorrq_u32(t29[1], t52[1])];
						t49 = [vbslq_u32(t50[0], t53[0], t49[0]), vbslq_u32(t50[1], t53[1], t49[1])];
					}
					{
						let t54: [uint32x4_t; 2] = [x14[0], x14[1]];
						t49 = [vbslq_u32(t51[0], t54[0], t49[0]), vbslq_u32(t51[1], t54[1], t49[1])];
					}
					x13 = [vbslq_u32(t42[0], t49[0], x13[0]), vbslq_u32(t42[1], t49[1], x13[1])];
				}
				x9 = [vbslq_u32(t28[0], x13[0], x9[0]), vbslq_u32(t28[1], x13[1], x9[1])];
				let t55: [uint32x4_t; 2] = [vandq_u32(t28[0], live[0]), vandq_u32(t28[1], live[1])];
				let t56 = x11;
				x11 = (x11).wrapping_add(1u32);
			}
			let t57 = [vdupq_n_u32(2147483648u32); 2];
			let t58: [uint32x4_t; 2] = [vandq_u32(x9[0], t57[0]), vandq_u32(x9[1], t57[1])];
			let t59 = [vdupq_n_u32(0u32); 2];
			let t60: [uint32x4_t; 2] = [vcneq_u32(t58[0], t59[0]), vcneq_u32(t58[1], t59[1])];
			let t61 = [vdupq_n_u32(4294967294u32); 2];
			let t62: [uint32x4_t; 2] = [vcltq_u32(x9[0], t61[0]), vcltq_u32(x9[1], t61[1])];
			let t63: [uint32x4_t; 2] = [vandq_u32(t60[0], t62[0]), vandq_u32(t60[1], t62[1])];
			let t64: [uint32x4_t; 2] = [vandq_u32(live[0], t63[0]), vandq_u32(live[1], t63[1])];
			if any(&t64) {
				let t65 = [vdupq_n_u32(2147483647u32); 2];
				let t66: [uint32x4_t; 2] = [vandq_u32(x9[0], t65[0]), vandq_u32(x9[1], t65[1])];
				let t67 = b7_r0r1l_p(l, lid0, t64, arg0, arg1, t66);
				x9 = [vbslq_u32(t64[0], t67[0], x9[0]), vbslq_u32(t64[1], t67[1], x9[1])];
			}
			b6_ag4r2l_p(l, lid0, live, arg2, x9);
		}
	}
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3slllg_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: [uint32x4_t; 2], x6: [uint32x4_t; 2], x7: [uint32x4_t; 2]) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x11: u32 = 0;
	let [mut x9, mut x12, mut x13] = [[Z; 2]; 3];
	let [mut x10, mut x14] = [[Z; 4]; 2];
	let mut live = [vdupq_n_u32(u32::MAX); 2];
	let t0: [uint32x4_t; 2] = [vmvnq_u32(x5[0]), vmvnq_u32(x5[1])];
	if any(&t0) {
		let t1: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
		let t2 = [vdupq_n_u32(x4); 2];
		let t3: [uint32x4_t; 2] = [vcltq_u32(t1[0], t2[0]), vcltq_u32(t1[1], t2[1])];
		let t4: [uint32x4_t; 2] = [vandq_u32(t0[0], t3[0]), vandq_u32(t0[1], t3[1])];
		if any(&t4) {
			let t5 = b7_r0r1g_p(l, lid0, t4, arg0, arg1);
			b6_ag4r2l_p(l, lid0, t4, arg2, t5);
		}
		live = [vbicq_u32(live[0], t0[0]), vbicq_u32(live[1], t0[1])];
	}
	if any(&live) {
		x9 = [vdupq_n_u32(4294967295u32); 2];
		let t6: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
		let t7 = [vdupq_n_u32(x4); 2];
		let t8: [uint32x4_t; 2] = [vcltq_u32(t6[0], t7[0]), vcltq_u32(t6[1], t7[1])];
		let t9: [uint32x4_t; 2] = [vandq_u32(live[0], t8[0]), vandq_u32(live[1], t8[1])];
		if any(&t9) {
			x10 = b8_r0r1g_p(l, lid0, t9, arg0, arg1);
			let t10: u64 = (1u64).wrapping_shl((32u64) as u32);
			let t11 = [vdupq_n_u32((t10) as u32); 2];
			let t12 = [vdupq_n_u32(((t10) >> 32) as u32); 2];
			let t13: [uint32x4_t; 4] = [vandq_u32(x10[0], t11[0]), vandq_u32(x10[1], t11[1]), vandq_u32(x10[2], t12[0]), vandq_u32(x10[3], t12[1])];
			let t14 = [vdupq_n_u32(0u32); 2];
			let t15: [uint32x4_t; 2] = [veq64q_u32(t13[0], t13[2], t14[0], vdupq_n_u32(0)), veq64q_u32(t13[1], t13[3], t14[1], vdupq_n_u32(0))];
			let t16: [uint32x4_t; 2] = [vmvnq_u32(t15[0]), vmvnq_u32(t15[1])];
			let mut t17 = [vdupq_n_u32(0); 2];
			let t18: [uint32x4_t; 2] = [vandq_u32(t9[0], t16[0]), vandq_u32(t9[1], t16[1])];
			let t19: [uint32x4_t; 2] = [vbicq_u32(t9[0], t16[0]), vbicq_u32(t9[1], t16[1])];
			{
				let t20: [uint32x4_t; 2] = [x10[0], x10[1]];
				let t21 = [vdupq_n_u32(2147483648u32); 2];
				let t22: [uint32x4_t; 2] = [vorrq_u32(t21[0], t20[0]), vorrq_u32(t21[1], t20[1])];
				t17 = [vbslq_u32(t18[0], t22[0], t17[0]), vbslq_u32(t18[1], t22[1], t17[1])];
			}
			{
				let t23: [uint32x4_t; 2] = [x10[0], x10[1]];
				t17 = [vbslq_u32(t19[0], t23[0], t17[0]), vbslq_u32(t19[1], t23[1], t17[1])];
			}
			x9 = [vbslq_u32(t9[0], t17[0], x9[0]), vbslq_u32(t9[1], t17[1], x9[1])];
			b6_ag4r2l_p(l, lid0, t9, arg2, x9);
		}
		b9_r3gl_p(l, lid0, live, arg3, x7);
		let t24 = [vdupq_n_u32(x4); 2];
		let t25: [uint32x4_t; 2] = [vcgeq_u32(t6[0], t24[0]), vcgeq_u32(t6[1], t24[1])];
		let t26: [uint32x4_t; 2] = [vandq_u32(live[0], t25[0]), vandq_u32(live[1], t25[1])];
		{
			live = [vbicq_u32(live[0], t26[0]), vbicq_u32(live[1], t26[1])];
		}
		if any(&live) {
			x11 = 0u32;
			let mut t27 = live;
			loop {
				// Lanes part: each its own rounds.
				let t28 = [vdupq_n_u32(2147483648u32); 2];
				let t29: [uint32x4_t; 2] = [vandq_u32(x9[0], t28[0]), vandq_u32(x9[1], t28[1])];
				let t30 = [vdupq_n_u32(0u32); 2];
				let t31: [uint32x4_t; 2] = [vcneq_u32(t29[0], t30[0]), vcneq_u32(t29[1], t30[1])];
				let t32 = [vdupq_n_u32(4294967294u32); 2];
				let t33: [uint32x4_t; 2] = [vcltq_u32(x9[0], t32[0]), vcltq_u32(x9[1], t32[1])];
				let t34: [uint32x4_t; 2] = [vandq_u32(t31[0], t33[0]), vandq_u32(t31[1], t33[1])];
				let t35: [uint32x4_t; 2] = [vandq_u32(vdupq_n_u32(if ((x11) < (7u32)) { u32::MAX } else { 0 }), t34[0]), vandq_u32(vdupq_n_u32(if ((x11) < (7u32)) { u32::MAX } else { 0 }), t34[1])];
				t27 = [vandq_u32(t27[0], t35[0]), vandq_u32(t27[1], t35[1])];
				if !(any(&t27)) { break; }
				let t36 = [vdupq_n_u32(2147483647u32); 2];
				x12 = [vandq_u32(x9[0], t36[0]), vandq_u32(x9[1], t36[1])];
				x13 = t32;
				let t37 = b10_r3ll_p(l, lid0, t27, arg3, x12, x6);
				let t38: [uint32x4_t; 2] = [vandq_u32(t27[0], t37[0]), vandq_u32(t27[1], t37[1])];
				if any(&t38) {
					let t39 = b11_al4r2_p(l, lid0, t38, arg2, x12);
					x13 = [vbslq_u32(t38[0], t39[0], x13[0]), vbslq_u32(t38[1], t39[1], x13[1])];
				}
				let t40: [uint32x4_t; 2] = [vceqq_u32(x13[0], t32[0]), vceqq_u32(x13[1], t32[1])];
				let t41: [uint32x4_t; 2] = [vandq_u32(t27[0], t40[0]), vandq_u32(t27[1], t40[1])];
				if any(&t41) {
					x14 = b8_r0r1l_p(l, lid0, t41, arg0, arg1, x12);
					let t42: u64 = (1u64).wrapping_shl((32u64) as u32);
					let t43 = [vdupq_n_u32((t42) as u32); 2];
					let t44 = [vdupq_n_u32(((t42) >> 32) as u32); 2];
					let t45: [uint32x4_t; 4] = [vandq_u32(x14[0], t43[0]), vandq_u32(x14[1], t43[1]), vandq_u32(x14[2], t44[0]), vandq_u32(x14[3], t44[1])];
					let t46: [uint32x4_t; 2] = [veq64q_u32(t45[0], t45[2], t30[0], vdupq_n_u32(0)), veq64q_u32(t45[1], t45[3], t30[1], vdupq_n_u32(0))];
					let t47: [uint32x4_t; 2] = [vmvnq_u32(t46[0]), vmvnq_u32(t46[1])];
					let mut t48 = [vdupq_n_u32(0); 2];
					let t49: [uint32x4_t; 2] = [vandq_u32(t41[0], t47[0]), vandq_u32(t41[1], t47[1])];
					let t50: [uint32x4_t; 2] = [vbicq_u32(t41[0], t47[0]), vbicq_u32(t41[1], t47[1])];
					{
						let t51: [uint32x4_t; 2] = [x14[0], x14[1]];
						let t52: [uint32x4_t; 2] = [vorrq_u32(t28[0], t51[0]), vorrq_u32(t28[1], t51[1])];
						t48 = [vbslq_u32(t49[0], t52[0], t48[0]), vbslq_u32(t49[1], t52[1], t48[1])];
					}
					{
						let t53: [uint32x4_t; 2] = [x14[0], x14[1]];
						t48 = [vbslq_u32(t50[0], t53[0], t48[0]), vbslq_u32(t50[1], t53[1], t48[1])];
					}
					x13 = [vbslq_u32(t41[0], t48[0], x13[0]), vbslq_u32(t41[1], t48[1], x13[1])];
				}
				x9 = [vbslq_u32(t27[0], x13[0], x9[0]), vbslq_u32(t27[1], x13[1], x9[1])];
				let t54: [uint32x4_t; 2] = [vandq_u32(t27[0], live[0]), vandq_u32(t27[1], live[1])];
				let t55 = x11;
				x11 = (x11).wrapping_add(1u32);
			}
			let t56 = [vdupq_n_u32(2147483648u32); 2];
			let t57: [uint32x4_t; 2] = [vandq_u32(x9[0], t56[0]), vandq_u32(x9[1], t56[1])];
			let t58 = [vdupq_n_u32(0u32); 2];
			let t59: [uint32x4_t; 2] = [vcneq_u32(t57[0], t58[0]), vcneq_u32(t57[1], t58[1])];
			let t60 = [vdupq_n_u32(4294967294u32); 2];
			let t61: [uint32x4_t; 2] = [vcltq_u32(x9[0], t60[0]), vcltq_u32(x9[1], t60[1])];
			let t62: [uint32x4_t; 2] = [vandq_u32(t59[0], t61[0]), vandq_u32(t59[1], t61[1])];
			let t63: [uint32x4_t; 2] = [vandq_u32(live[0], t62[0]), vandq_u32(live[1], t62[1])];
			if any(&t63) {
				let t64 = [vdupq_n_u32(2147483647u32); 2];
				let t65: [uint32x4_t; 2] = [vandq_u32(x9[0], t64[0]), vandq_u32(x9[1], t64[1])];
				let t66 = b7_r0r1l_p(l, lid0, t63, arg0, arg1, t65);
				x9 = [vbslq_u32(t63[0], t66[0], x9[0]), vbslq_u32(t63[1], t66[1], x9[1])];
			}
			b6_ag4r2l_p(l, lid0, live, arg2, x9);
		}
	}
}

/// `ukl_atomic_load`.
#[inline(always)]
unsafe fn b4_o4_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg4_x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (arg4_x0 as *const u32).read_unaligned();
	return res;
}

/// `ukl_fence_device`.
#[inline(always)]
unsafe fn b5__p(l: &Launch, lid0: u32, k: [uint32x4_t; 2]) {
	let mut live = k;
	core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
}

/// `ukl_atomic_store`.
#[inline(always)]
unsafe fn b6_ag4r2l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg2: *const u8, x1: [uint32x4_t; 2]) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = (arg2 as *mut u32).add((gid0) as usize);
	if all(&live) {
		vst1q_u32(t0.add(0), x1[0]);
		vst1q_u32(t0.add(4), x1[1]);
	} else {
		let mut t1w = 0u32;
		let t1 = core::hint::black_box(&raw mut t1w);
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t0.add(0), t1).write(vgetq_lane_u32::<0>(x1[0]));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t0.add(1), t1).write(vgetq_lane_u32::<1>(x1[0]));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t0.add(2), t1).write(vgetq_lane_u32::<2>(x1[0]));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t0.add(3), t1).write(vgetq_lane_u32::<3>(x1[0]));
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t0.add(4), t1).write(vgetq_lane_u32::<0>(x1[1]));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t0.add(5), t1).write(vgetq_lane_u32::<1>(x1[1]));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t0.add(6), t1).write(vgetq_lane_u32::<2>(x1[1]));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t0.add(7), t1).write(vgetq_lane_u32::<3>(x1[1]));
	}
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b7_r0r1g_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8) -> [uint32x4_t; 2] {
	let mut x3 = [Z; 4];
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	x3 = b8_r0r1g_p(l, lid0, live, arg0, arg1);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1: u64 = (1u64).wrapping_shl((32u64) as u32);
		let t2 = [vdupq_n_u32((t1) as u32); 2];
		let t3 = [vdupq_n_u32(((t1) >> 32) as u32); 2];
		let t4: [uint32x4_t; 4] = [vandq_u32(x3[0], t2[0]), vandq_u32(x3[1], t2[1]), vandq_u32(x3[2], t3[0]), vandq_u32(x3[3], t3[1])];
		let t5 = [vdupq_n_u32(0u32); 2];
		let t6: [uint32x4_t; 2] = [veq64q_u32(t4[0], t4[2], t5[0], vdupq_n_u32(0)), veq64q_u32(t4[1], t4[3], t5[1], vdupq_n_u32(0))];
		let t7: [uint32x4_t; 2] = [vmvnq_u32(t6[0]), vmvnq_u32(t6[1])];
		t0 = [vandq_u32(t0[0], t7[0]), vandq_u32(t0[1], t7[1])];
		if !(any(&t0)) { break; }
		let t8: [uint32x4_t; 2] = [x3[0], x3[1]];
		let t9 = b8_r0r1l_p(l, lid0, t0, arg0, arg1, t8);
		x3 = [vbslq_u32(t0[0], t9[0], x3[0]), vbslq_u32(t0[1], t9[1], x3[1]), vbslq_u32(t0[0], t9[2], x3[2]), vbslq_u32(t0[1], t9[3], x3[3])];
	}
	res = [x3[0], x3[1]];
	return res;
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b7_r0r1l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, x2: [uint32x4_t; 2]) -> [uint32x4_t; 2] {
	let mut x3 = [Z; 4];
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	x3 = b8_r0r1l_p(l, lid0, live, arg0, arg1, x2);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1: u64 = (1u64).wrapping_shl((32u64) as u32);
		let t2 = [vdupq_n_u32((t1) as u32); 2];
		let t3 = [vdupq_n_u32(((t1) >> 32) as u32); 2];
		let t4: [uint32x4_t; 4] = [vandq_u32(x3[0], t2[0]), vandq_u32(x3[1], t2[1]), vandq_u32(x3[2], t3[0]), vandq_u32(x3[3], t3[1])];
		let t5 = [vdupq_n_u32(0u32); 2];
		let t6: [uint32x4_t; 2] = [veq64q_u32(t4[0], t4[2], t5[0], vdupq_n_u32(0)), veq64q_u32(t4[1], t4[3], t5[1], vdupq_n_u32(0))];
		let t7: [uint32x4_t; 2] = [vmvnq_u32(t6[0]), vmvnq_u32(t6[1])];
		t0 = [vandq_u32(t0[0], t7[0]), vandq_u32(t0[1], t7[1])];
		if !(any(&t0)) { break; }
		let t8: [uint32x4_t; 2] = [x3[0], x3[1]];
		let t9 = b8_r0r1l_p(l, lid0, t0, arg0, arg1, t8);
		x3 = [vbslq_u32(t0[0], t9[0], x3[0]), vbslq_u32(t0[1], t9[1], x3[1]), vbslq_u32(t0[0], t9[2], x3[2]), vbslq_u32(t0[1], t9[3], x3[3])];
	}
	res = [x3[0], x3[1]];
	return res;
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b8_r0r1g_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8) -> [uint32x4_t; 4] {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x3: u32 = 0;
	let [mut x5, mut x6] = [[Z; 2]; 2];
	let mut x4 = [Z; 4];
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	let t0: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
	let t1 = [vdupq_n_u32(0u32); 2];
	let t2: [uint32x4_t; 2] = [vceqq_u32(t0[0], t1[0]), vceqq_u32(t0[1], t1[1])];
	let t3: [uint32x4_t; 2] = [vandq_u32(live[0], t2[0]), vandq_u32(live[1], t2[1])];
	{
		let t4 = [vdupq_n_u32(4294967295u32); 2];
		let t5: [uint32x4_t; 4] = [t4[0], t4[1], vdupq_n_u32(0), vdupq_n_u32(0)];
		res = [vbslq_u32(t3[0], t5[0], res[0]), vbslq_u32(t3[1], t5[1], res[1]), vbslq_u32(t3[0], t5[2], res[2]), vbslq_u32(t3[1], t5[3], res[3])];
		live = [vbicq_u32(live[0], t3[0]), vbicq_u32(live[1], t3[1])];
	}
	if any(&live) {
		x3 = gid0.wrapping_sub(1u32);
		x4 = b12_r0r1i_p(l, lid0, live, arg0, arg1, x3);
		let t6 = [vdupq_n_u32(1u32); 2];
		let t7: [uint32x4_t; 2] = [vandq_u32(x4[0], t6[0]), vandq_u32(x4[1], t6[1])];
		let t8: [uint32x4_t; 2] = [vceqq_u32(t7[0], t1[0]), vceqq_u32(t7[1], t1[1])];
		let t9: [uint32x4_t; 2] = [vandq_u32(live[0], t8[0]), vandq_u32(live[1], t8[1])];
		{
			let t10: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[1].as_ptr()))];
			let t11: [uint32x4_t; 4] = [t10[0], t10[1], vdupq_n_u32(0), vdupq_n_u32(0)];
			res = [vbslq_u32(t9[0], t11[0], res[0]), vbslq_u32(t9[1], t11[1], res[1]), vbslq_u32(t9[0], t11[2], res[2]), vbslq_u32(t9[1], t11[3], res[3])];
			live = [vbicq_u32(live[0], t9[0]), vbicq_u32(live[1], t9[1])];
		}
		if any(&live) {
			let t12: [uint32x4_t; 4] = [vorrq_u32(vshrq_n_u32::<2>(x4[0]), vshlq_n_u32::<30>(x4[2])), vorrq_u32(vshrq_n_u32::<2>(x4[1]), vshlq_n_u32::<30>(x4[3])), vshrq_n_u32::<2>(x4[2]), vshrq_n_u32::<2>(x4[3])];
			x5 = [t12[0], t12[1]];
			let t13: [uint32x4_t; 2] = [vsubq_u32(x5[0], t6[0]), vsubq_u32(x5[1], t6[1])];
			let t14: [uint32x4_t; 2] = [vcgeq_u32(t13[0], t0[0]), vcgeq_u32(t13[1], t0[1])];
			let t15: [uint32x4_t; 2] = [vandq_u32(live[0], t14[0]), vandq_u32(live[1], t14[1])];
			{
				let t16 = [vdupq_n_u32(4294967295u32); 2];
				let t17: [uint32x4_t; 4] = [t16[0], t16[1], vdupq_n_u32(0), vdupq_n_u32(0)];
				res = [vbslq_u32(t15[0], t17[0], res[0]), vbslq_u32(t15[1], t17[1], res[1]), vbslq_u32(t15[0], t17[2], res[2]), vbslq_u32(t15[1], t17[3], res[3])];
				live = [vbicq_u32(live[0], t15[0]), vbicq_u32(live[1], t15[1])];
			}
			if any(&live) {
				x6 = [vsubq_u32(t0[0], x5[0]), vsubq_u32(t0[1], x5[1])];
				let t18 = [vdupq_n_u32(2u32); 2];
				let t19: [uint32x4_t; 2] = [vandq_u32(x4[0], t18[0]), vandq_u32(x4[1], t18[1])];
				let t20: [uint32x4_t; 2] = [vceqq_u32(t19[0], t1[0]), vceqq_u32(t19[1], t1[1])];
				let t21: [uint32x4_t; 2] = [vmvnq_u32(t20[0]), vmvnq_u32(t20[1])];
				let t22: [uint32x4_t; 2] = [vandq_u32(live[0], t21[0]), vandq_u32(live[1], t21[1])];
				{
					let t23: [uint32x4_t; 4] = [x6[0], x6[1], vdupq_n_u32(0), vdupq_n_u32(0)];
					res = [vbslq_u32(t22[0], t23[0], res[0]), vbslq_u32(t22[1], t23[1], res[1]), vbslq_u32(t22[0], t23[2], res[2]), vbslq_u32(t22[1], t23[3], res[3])];
					live = [vbicq_u32(live[0], t22[0]), vbicq_u32(live[1], t22[1])];
				}
				if any(&live) {
					let t24: [uint32x4_t; 2] = [vceqq_u32(x6[0], t1[0]), vceqq_u32(x6[1], t1[1])];
					let t25: [uint32x4_t; 2] = [vandq_u32(live[0], t24[0]), vandq_u32(live[1], t24[1])];
					{
						let t26 = [vdupq_n_u32(4294967295u32); 2];
						let t27: [uint32x4_t; 4] = [t26[0], t26[1], vdupq_n_u32(0), vdupq_n_u32(0)];
						res = [vbslq_u32(t25[0], t27[0], res[0]), vbslq_u32(t25[1], t27[1], res[1]), vbslq_u32(t25[0], t27[2], res[2]), vbslq_u32(t25[1], t27[3], res[3])];
						live = [vbicq_u32(live[0], t25[0]), vbicq_u32(live[1], t25[1])];
					}
					if any(&live) {
						let t28: u64 = (1u64).wrapping_shl((32u64) as u32);
						let t29 = [vdupq_n_u32((t28) as u32); 2];
						let t30 = [vdupq_n_u32(((t28) >> 32) as u32); 2];
						let t31: [uint32x4_t; 4] = [vorrq_u32(t29[0], x6[0]), vorrq_u32(t29[1], x6[1]), t30[0], t30[1]];
						res = [vbslq_u32(live[0], t31[0], res[0]), vbslq_u32(live[1], t31[1], res[1]), vbslq_u32(live[0], t31[2], res[2]), vbslq_u32(live[1], t31[3], res[3])];
						live = [vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])];
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b8_r0r1l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, x2: [uint32x4_t; 2]) -> [uint32x4_t; 4] {
	let [mut x3, mut x5, mut x6] = [[Z; 2]; 3];
	let mut x4 = [Z; 4];
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	let t0 = [vdupq_n_u32(0u32); 2];
	let t1: [uint32x4_t; 2] = [vceqq_u32(x2[0], t0[0]), vceqq_u32(x2[1], t0[1])];
	let t2: [uint32x4_t; 2] = [vandq_u32(live[0], t1[0]), vandq_u32(live[1], t1[1])];
	{
		let t3 = [vdupq_n_u32(4294967295u32); 2];
		let t4: [uint32x4_t; 4] = [t3[0], t3[1], vdupq_n_u32(0), vdupq_n_u32(0)];
		res = [vbslq_u32(t2[0], t4[0], res[0]), vbslq_u32(t2[1], t4[1], res[1]), vbslq_u32(t2[0], t4[2], res[2]), vbslq_u32(t2[1], t4[3], res[3])];
		live = [vbicq_u32(live[0], t2[0]), vbicq_u32(live[1], t2[1])];
	}
	if any(&live) {
		let t5 = [vdupq_n_u32(1u32); 2];
		x3 = [vsubq_u32(x2[0], t5[0]), vsubq_u32(x2[1], t5[1])];
		x4 = b12_r0r1l_p(l, lid0, live, arg0, arg1, x3);
		let t6: [uint32x4_t; 2] = [vandq_u32(x4[0], t5[0]), vandq_u32(x4[1], t5[1])];
		let t7: [uint32x4_t; 2] = [vceqq_u32(t6[0], t0[0]), vceqq_u32(t6[1], t0[1])];
		let t8: [uint32x4_t; 2] = [vandq_u32(live[0], t7[0]), vandq_u32(live[1], t7[1])];
		{
			let t9: [uint32x4_t; 4] = [x3[0], x3[1], vdupq_n_u32(0), vdupq_n_u32(0)];
			res = [vbslq_u32(t8[0], t9[0], res[0]), vbslq_u32(t8[1], t9[1], res[1]), vbslq_u32(t8[0], t9[2], res[2]), vbslq_u32(t8[1], t9[3], res[3])];
			live = [vbicq_u32(live[0], t8[0]), vbicq_u32(live[1], t8[1])];
		}
		if any(&live) {
			let t10: [uint32x4_t; 4] = [vorrq_u32(vshrq_n_u32::<2>(x4[0]), vshlq_n_u32::<30>(x4[2])), vorrq_u32(vshrq_n_u32::<2>(x4[1]), vshlq_n_u32::<30>(x4[3])), vshrq_n_u32::<2>(x4[2]), vshrq_n_u32::<2>(x4[3])];
			x5 = [t10[0], t10[1]];
			let t11: [uint32x4_t; 2] = [vsubq_u32(x5[0], t5[0]), vsubq_u32(x5[1], t5[1])];
			let t12: [uint32x4_t; 2] = [vcgeq_u32(t11[0], x2[0]), vcgeq_u32(t11[1], x2[1])];
			let t13: [uint32x4_t; 2] = [vandq_u32(live[0], t12[0]), vandq_u32(live[1], t12[1])];
			{
				let t14 = [vdupq_n_u32(4294967295u32); 2];
				let t15: [uint32x4_t; 4] = [t14[0], t14[1], vdupq_n_u32(0), vdupq_n_u32(0)];
				res = [vbslq_u32(t13[0], t15[0], res[0]), vbslq_u32(t13[1], t15[1], res[1]), vbslq_u32(t13[0], t15[2], res[2]), vbslq_u32(t13[1], t15[3], res[3])];
				live = [vbicq_u32(live[0], t13[0]), vbicq_u32(live[1], t13[1])];
			}
			if any(&live) {
				x6 = [vsubq_u32(x2[0], x5[0]), vsubq_u32(x2[1], x5[1])];
				let t16 = [vdupq_n_u32(2u32); 2];
				let t17: [uint32x4_t; 2] = [vandq_u32(x4[0], t16[0]), vandq_u32(x4[1], t16[1])];
				let t18: [uint32x4_t; 2] = [vceqq_u32(t17[0], t0[0]), vceqq_u32(t17[1], t0[1])];
				let t19: [uint32x4_t; 2] = [vmvnq_u32(t18[0]), vmvnq_u32(t18[1])];
				let t20: [uint32x4_t; 2] = [vandq_u32(live[0], t19[0]), vandq_u32(live[1], t19[1])];
				{
					let t21: [uint32x4_t; 4] = [x6[0], x6[1], vdupq_n_u32(0), vdupq_n_u32(0)];
					res = [vbslq_u32(t20[0], t21[0], res[0]), vbslq_u32(t20[1], t21[1], res[1]), vbslq_u32(t20[0], t21[2], res[2]), vbslq_u32(t20[1], t21[3], res[3])];
					live = [vbicq_u32(live[0], t20[0]), vbicq_u32(live[1], t20[1])];
				}
				if any(&live) {
					let t22: [uint32x4_t; 2] = [vceqq_u32(x6[0], t0[0]), vceqq_u32(x6[1], t0[1])];
					let t23: [uint32x4_t; 2] = [vandq_u32(live[0], t22[0]), vandq_u32(live[1], t22[1])];
					{
						let t24 = [vdupq_n_u32(4294967295u32); 2];
						let t25: [uint32x4_t; 4] = [t24[0], t24[1], vdupq_n_u32(0), vdupq_n_u32(0)];
						res = [vbslq_u32(t23[0], t25[0], res[0]), vbslq_u32(t23[1], t25[1], res[1]), vbslq_u32(t23[0], t25[2], res[2]), vbslq_u32(t23[1], t25[3], res[3])];
						live = [vbicq_u32(live[0], t23[0]), vbicq_u32(live[1], t23[1])];
					}
					if any(&live) {
						let t26: u64 = (1u64).wrapping_shl((32u64) as u32);
						let t27 = [vdupq_n_u32((t26) as u32); 2];
						let t28 = [vdupq_n_u32(((t26) >> 32) as u32); 2];
						let t29: [uint32x4_t; 4] = [vorrq_u32(t27[0], x6[0]), vorrq_u32(t27[1], x6[1]), t28[0], t28[1]];
						res = [vbslq_u32(live[0], t29[0], res[0]), vbslq_u32(live[1], t29[1], res[1]), vbslq_u32(live[0], t29[2], res[2]), vbslq_u32(live[1], t29[3], res[3])];
						live = [vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])];
					}
				}
			}
		}
	}
	res
}

/// `ukl_sg_publish`.
#[inline(always)]
unsafe fn b9_r3gi_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg3: *const u8, x2: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = k;
	let t0: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x2), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x2), vld1q_u32(LANE[1].as_ptr()))];
	let t1 = [vdupq_n_u32(31u32); 2];
	let t2: [uint32x4_t; 2] = [vceqq_u32(t0[0], t1[0]), vceqq_u32(t0[1], t1[1])];
	let t3: [uint32x4_t; 2] = [vandq_u32(live[0], t2[0]), vandq_u32(live[1], t2[1])];
	{
		let t4: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
		let t5: [uint32x4_t; 2] = [vshlq_u32(t4[0], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))), vshlq_u32(t4[1], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32)))];
		let t6: [uint32x4_t; 2] = [vshlq_u32(t4[0], vnegq_s32(vdupq_n_s32(((5u32) & 31) as i32))), vshlq_u32(t4[1], vnegq_s32(vdupq_n_s32(((5u32) & 31) as i32)))];
		let t7: [uint32x4_t; 2] = [vandq_u32(t6[0], t1[0]), vandq_u32(t6[1], t1[1])];
		let t8 = [vdupq_n_u32(1u32); 2];
		let t9: [uint32x4_t; 2] = [vshlq_u32(t8[0], vreinterpretq_s32_u32(vandq_u32(t7[0], vdupq_n_u32(31)))), vshlq_u32(t8[1], vreinterpretq_s32_u32(vandq_u32(t7[1], vdupq_n_u32(31))))];
		let t10 = b13_al4r3l_p(l, lid0, t3, arg3, t5, t9);
	}
}

/// `ukl_sg_publish`.
#[inline(always)]
unsafe fn b9_r3gl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg3: *const u8, x2: [uint32x4_t; 2]) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = k;
	let t0 = [vdupq_n_u32(31u32); 2];
	let t1: [uint32x4_t; 2] = [vceqq_u32(x2[0], t0[0]), vceqq_u32(x2[1], t0[1])];
	let t2: [uint32x4_t; 2] = [vandq_u32(live[0], t1[0]), vandq_u32(live[1], t1[1])];
	{
		let t3: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
		let t4: [uint32x4_t; 2] = [vshlq_u32(t3[0], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))), vshlq_u32(t3[1], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32)))];
		let t5: [uint32x4_t; 2] = [vshlq_u32(t3[0], vnegq_s32(vdupq_n_s32(((5u32) & 31) as i32))), vshlq_u32(t3[1], vnegq_s32(vdupq_n_s32(((5u32) & 31) as i32)))];
		let t6: [uint32x4_t; 2] = [vandq_u32(t5[0], t0[0]), vandq_u32(t5[1], t0[1])];
		let t7 = [vdupq_n_u32(1u32); 2];
		let t8: [uint32x4_t; 2] = [vshlq_u32(t7[0], vreinterpretq_s32_u32(vandq_u32(t6[0], vdupq_n_u32(31)))), vshlq_u32(t7[1], vreinterpretq_s32_u32(vandq_u32(t6[1], vdupq_n_u32(31))))];
		let t9 = b13_al4r3l_p(l, lid0, t2, arg3, t4, t8);
	}
}

/// `ukl_sg_published`.
#[inline(always)]
unsafe fn b10_r3ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg3: *const u8, x1: [uint32x4_t; 2], x2: [uint32x4_t; 2]) -> [uint32x4_t; 2] {
	let mut x3 = [Z; 2];
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	let t0: [uint32x4_t; 2] = [vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))), vshlq_u32(x1[1], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32)))];
	x3 = b11_al4r3_p(l, lid0, live, arg3, t0);
	let t1: [uint32x4_t; 2] = [vcgeq_u32(x1[0], x2[0]), vcgeq_u32(x1[1], x2[1])];
	let t2: [uint32x4_t; 2] = [vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32(((5u32) & 31) as i32))), vshlq_u32(x1[1], vnegq_s32(vdupq_n_s32(((5u32) & 31) as i32)))];
	let t3 = [vdupq_n_u32(31u32); 2];
	let t4: [uint32x4_t; 2] = [vandq_u32(t2[0], t3[0]), vandq_u32(t2[1], t3[1])];
	let t5: [uint32x4_t; 2] = [vshlq_u32(x3[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t4[0], vdupq_n_u32(31))))), vshlq_u32(x3[1], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t4[1], vdupq_n_u32(31)))))];
	let t6 = [vdupq_n_u32(1u32); 2];
	let t7: [uint32x4_t; 2] = [vandq_u32(t5[0], t6[0]), vandq_u32(t5[1], t6[1])];
	let t8 = [vdupq_n_u32(0u32); 2];
	let t9: [uint32x4_t; 2] = [vcneq_u32(t7[0], t8[0]), vcneq_u32(t7[1], t8[1])];
	res = [vorrq_u32(t1[0], t9[0]), vorrq_u32(t1[1], t9[1])];
	return res;
}

/// `ukl_atomic_load`.
#[inline(always)]
unsafe fn b11_al4r2_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg2: *const u8, x0i: [uint32x4_t; 2]) -> [uint32x4_t; 2] {
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	if !any(&live) { return res; }
	let t0 = vdupq_n_u32(maxv_on(&live, &x0i));
	let t1: [uint32x4_t; 2] = [vbslq_u32(live[0], x0i[0], t0), vbslq_u32(live[1], x0i[1], t0)];
	let t2 = arg2 as *const u32;
	let mut t3 = [vdupq_n_u32(0); 2];
	t3[0] = vld1q_lane_u32::<0>(t2.add(vgetq_lane_u32::<0>(t1[0]) as usize), t3[0]);
	t3[0] = vld1q_lane_u32::<1>(t2.add(vgetq_lane_u32::<1>(t1[0]) as usize), t3[0]);
	t3[0] = vld1q_lane_u32::<2>(t2.add(vgetq_lane_u32::<2>(t1[0]) as usize), t3[0]);
	t3[0] = vld1q_lane_u32::<3>(t2.add(vgetq_lane_u32::<3>(t1[0]) as usize), t3[0]);
	t3[1] = vld1q_lane_u32::<0>(t2.add(vgetq_lane_u32::<0>(t1[1]) as usize), t3[1]);
	t3[1] = vld1q_lane_u32::<1>(t2.add(vgetq_lane_u32::<1>(t1[1]) as usize), t3[1]);
	t3[1] = vld1q_lane_u32::<2>(t2.add(vgetq_lane_u32::<2>(t1[1]) as usize), t3[1]);
	t3[1] = vld1q_lane_u32::<3>(t2.add(vgetq_lane_u32::<3>(t1[1]) as usize), t3[1]);
	res = t3;
	return res;
}

/// `ukl_atomic_load`.
#[inline(always)]
unsafe fn b11_al4r3_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg3: *const u8, x0i: [uint32x4_t; 2]) -> [uint32x4_t; 2] {
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	if !any(&live) { return res; }
	let t0 = vdupq_n_u32(maxv_on(&live, &x0i));
	let t1: [uint32x4_t; 2] = [vbslq_u32(live[0], x0i[0], t0), vbslq_u32(live[1], x0i[1], t0)];
	let t2 = arg3 as *const u32;
	let mut t3 = [vdupq_n_u32(0); 2];
	t3[0] = vld1q_lane_u32::<0>(t2.add(vgetq_lane_u32::<0>(t1[0]) as usize), t3[0]);
	t3[0] = vld1q_lane_u32::<1>(t2.add(vgetq_lane_u32::<1>(t1[0]) as usize), t3[0]);
	t3[0] = vld1q_lane_u32::<2>(t2.add(vgetq_lane_u32::<2>(t1[0]) as usize), t3[0]);
	t3[0] = vld1q_lane_u32::<3>(t2.add(vgetq_lane_u32::<3>(t1[0]) as usize), t3[0]);
	t3[1] = vld1q_lane_u32::<0>(t2.add(vgetq_lane_u32::<0>(t1[1]) as usize), t3[1]);
	t3[1] = vld1q_lane_u32::<1>(t2.add(vgetq_lane_u32::<1>(t1[1]) as usize), t3[1]);
	t3[1] = vld1q_lane_u32::<2>(t2.add(vgetq_lane_u32::<2>(t1[1]) as usize), t3[1]);
	t3[1] = vld1q_lane_u32::<3>(t2.add(vgetq_lane_u32::<3>(t1[1]) as usize), t3[1]);
	res = t3;
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b12_r0r1i_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, x2: u32) -> [uint32x4_t; 4] {
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	let t0: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x2), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x2), vld1q_u32(LANE[1].as_ptr()))];
	res = b14_r0r1sl_p(l, lid0, live, arg0, arg1, 0u32, t0);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b12_r0r1l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, x2: [uint32x4_t; 2]) -> [uint32x4_t; 4] {
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	res = b14_r0r1sl_p(l, lid0, live, arg0, arg1, 0u32, x2);
	return res;
}

/// `ukl_atomic_or`.
#[inline(always)]
unsafe fn b13_al4r3l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg3: *const u8, x0i: [uint32x4_t; 2], x1: [uint32x4_t; 2]) -> [uint32x4_t; 2] {
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	if !any(&live) { return res; }
	let (mut t0, mut t1, mut t2, mut t3) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	for r in 0..2 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); vst1q_u32(t1.as_mut_ptr().add(4 * r), x0i[r]); vst1q_u32(t2.as_mut_ptr().add(4 * r), x1[r]); }
	for j in 0..8 { if t0[j] != 0 { t3[j] = AtomicU32::from_ptr((arg3 as *mut u8).add(t1[j] as usize * 4) as *mut u32).fetch_or(t2[j], Relaxed); } }
	res = [vld1q_u32(t3.as_ptr().add(0)), vld1q_u32(t3.as_ptr().add(4))];
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b14_r0r1sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, x2: u32, x3: [uint32x4_t; 2]) -> [uint32x4_t; 4] {
	let mut x4: u32 = 0;
	let mut x6: u64 = 0;
	let mut x5 = [Z; 2];
	let mut x7 = [Z; 4];
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	x4 = b15_r0r1s_p(l, lid0, live, arg0, arg1, x2);
	let t0: [uint32x4_t; 2] = [vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))), vshlq_u32(x3[1], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32)))];
	x5 = b16_r0r1sl_p(l, lid0, live, arg0, arg1, (1u32).wrapping_add(x2), t0);
	x6 = b17_s_p(l, lid0, live, x4);
	let t1 = [vdupq_n_u32(1023u32); 2];
	let t2: [uint32x4_t; 2] = [vandq_u32(x3[0], t1[0]), vandq_u32(x3[1], t1[1])];
	let t3 = [vdupq_n_u32(x4); 2];
	let t4: [uint32x4_t; 2] = [vmulq_u32(t2[0], t3[0]), vmulq_u32(t2[1], t3[1])];
	let t5 = b18_r0r1lls_p(l, lid0, live, arg0, arg1, x5, t4, 8u32);
	let t6: u64 = x6;
	let t7 = [vdupq_n_u32((t6) as u32); 2];
	let t8 = [vdupq_n_u32(((t6) >> 32) as u32); 2];
	x7 = [vandq_u32(t5[0], t7[0]), vandq_u32(t5[1], t7[1]), vandq_u32(t5[2], t8[0]), vandq_u32(t5[3], t8[1])];
	let t9: u64 = x6;
	let t10 = [vdupq_n_u32((t9) as u32); 2];
	let t11 = [vdupq_n_u32(((t9) >> 32) as u32); 2];
	let t12: [uint32x4_t; 2] = [veq64q_u32(x7[0], x7[2], t10[0], t11[0]), veq64q_u32(x7[1], x7[3], t10[1], t11[1])];
	let mut t13 = [vdupq_n_u32(0); 4];
	let t14: [uint32x4_t; 2] = [vandq_u32(live[0], t12[0]), vandq_u32(live[1], t12[1])];
	let t15: [uint32x4_t; 2] = [vbicq_u32(live[0], t12[0]), vbicq_u32(live[1], t12[1])];
	if any(&t14) {
		let t16: [uint32x4_t; 4];
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let t18 = words2(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = [vdupq_n_u32(t18[j]); 2];
				let t22 = b19_r0r1sl_p(l, lid0, [vdupq_n_u32(u32::MAX); 2], arg0, arg1, (x2).wrapping_add(1u32), t21);
				t19[j] = vgetq_lane_u32::<0>(t22[0]);
				t19[8 + j] = vgetq_lane_u32::<0>(t22[2]);
			}
			t16 = regs4(t19);
		} else {
			t16 = b19_r0r1sl_p(l, lid0, t14, arg0, arg1, (x2).wrapping_add(1u32), x3);
		}
		t13 = [vbslq_u32(t14[0], t16[0], t13[0]), vbslq_u32(t14[1], t16[1], t13[1]), vbslq_u32(t14[0], t16[2], t13[2]), vbslq_u32(t14[1], t16[3], t13[3])];
	}
	{
		t13 = [vbslq_u32(t15[0], x7[0], t13[0]), vbslq_u32(t15[1], x7[1], t13[1]), vbslq_u32(t15[0], x7[2], t13[2]), vbslq_u32(t15[1], x7[3], t13[3])];
	}
	res = t13;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b15_r0r1s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = b20_r0r1s_p(l, lid0, live, arg0, arg1, 16u32);
	res = (((t0).wrapping_shr(((4u32).wrapping_mul(x2)) as u32)) & (15u32));
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b16_r0r1sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, x2: u32, x3: [uint32x4_t; 2]) -> [uint32x4_t; 2] {
	let [mut x4, mut x5] = [[Z; 2]; 2];
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	let t0 = b20_r0r1s_p(l, lid0, live, arg0, arg1, 40u32);
	let t1 = [vdupq_n_u32(t0); 2];
	let t2: [uint32x4_t; 2] = [vmulq_u32(x3[0], t1[0]), vmulq_u32(x3[1], t1[1])];
	let t3 = b21_r0r1s_p(l, lid0, live, arg0, arg1, 0u32);
	let t4 = [vdupq_n_u32(t3); 2];
	x4 = [vaddq_u32(t2[0], t4[0]), vaddq_u32(t2[1], t4[1])];
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t5 = b20_r0r1s_p(l, lid0, live, arg0, arg1, 4u32);
	let t6: [uint32x4_t; 2] = [vshlq_u32(x3[0], vdupq_n_s32(((10u32) & 31) as i32)), vshlq_u32(x3[1], vdupq_n_s32(((10u32) & 31) as i32))];
	let t7 = [vdupq_n_u32(t5); 2];
	let t8: [uint32x4_t; 2] = [vsubq_u32(t7[0], t6[0]), vsubq_u32(t7[1], t6[1])];
	x5 = b22_ls_p(l, lid0, live, t8, 1024u32);
	let t9 = b21_r0r1s_p(l, lid0, live, arg0, arg1, x2);
	let t10 = [vdupq_n_u32(t9); 2];
	let t11: [uint32x4_t; 2] = [vmulq_u32(x5[0], t10[0]), vmulq_u32(x5[1], t10[1])];
	res = [vaddq_u32(x4[0], t11[0]), vaddq_u32(x4[1], t11[1])];
	return res;
}

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b17_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (8u32)) {
		t0 = !(0u64);
	} else {
		t0 = ((1u64).wrapping_shl(((((x0).wrapping_mul(8u32)) as u64)) as u32)).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b18_r0r1lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, x2: [uint32x4_t; 2], x3: [uint32x4_t; 2], x4: u32) -> [uint32x4_t; 4] {
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	res = b23_r0lls_p(l, lid0, live, arg0, x2, x3, x4);
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b19_r0r1sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, x2: u32, x3: [uint32x4_t; 2]) -> [uint32x4_t; 4] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let mut x16: u64 = 0;
	let mut x24: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x25, mut x26] = [[Z; 2]; 14];
	let [mut x17, mut x20, mut x21, mut x22] = [[Z; 4]; 4];
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	x4 = b20_r0r1s_p(l, lid0, live, arg0, arg1, (44u32).wrapping_add((4u32).wrapping_mul(x2)));
	x5 = b20_r0r1s_p(l, lid0, live, arg0, arg1, (60u32).wrapping_add((4u32).wrapping_mul(x2)));
	x6 = [vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))), vshlq_u32(x3[1], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32)))];
	let t0 = [vdupq_n_u32(4u32); 2];
	let t1: [uint32x4_t; 2] = [vmulq_u32(x6[0], t0[0]), vmulq_u32(x6[1], t0[1])];
	let t2 = b24_r0r1sls_p(l, lid0, live, arg0, arg1, x5, t1, 4u32);
	x7 = [t2[0], t2[1]];
	let t3: [uint32x4_t; 2] = [vmulq_u32(x6[0], t0[0]), vmulq_u32(x6[1], t0[1])];
	let t4: [uint32x4_t; 2] = [vaddq_u32(t3[0], t0[0]), vaddq_u32(t3[1], t0[1])];
	let t5 = b24_r0r1sls_p(l, lid0, live, arg0, arg1, x5, t4, 4u32);
	x8 = [t5[0], t5[1]];
	let t6 = b20_r0r1s_p(l, lid0, live, arg0, arg1, 4u32);
	x9 = ((t6).wrapping_add(255u32)).wrapping_shr((8u32) as u32);
	let t7: [uint32x4_t; 2] = [vmulq_u32(x6[0], t0[0]), vmulq_u32(x6[1], t0[1])];
	let t8 = [vdupq_n_u32(x9); 2];
	let t9: [uint32x4_t; 2] = [vsubq_u32(t8[0], t7[0]), vsubq_u32(t8[1], t7[1])];
	x10 = b25_sl_p(l, lid0, live, 4u32, t9);
	let t10: [uint32x4_t; 2] = [vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))), vshlq_u32(x3[1], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32)))];
	let t11 = [vdupq_n_u32(3u32); 2];
	x11 = [vandq_u32(t10[0], t11[0]), vandq_u32(t10[1], t11[1])];
	let t12 = [vdupq_n_u32(0u32); 2];
	let t13: [uint32x4_t; 2] = [vceqq_u32(x11[0], t12[0]), vceqq_u32(x11[1], t12[1])];
	let mut t14 = [vdupq_n_u32(0); 2];
	let t15: [uint32x4_t; 2] = [vandq_u32(live[0], t13[0]), vandq_u32(live[1], t13[1])];
	let t16: [uint32x4_t; 2] = [vbicq_u32(live[0], t13[0]), vbicq_u32(live[1], t13[1])];
	{
		t14 = [vbslq_u32(t15[0], t12[0], t14[0]), vbslq_u32(t15[1], t12[1], t14[1])];
	}
	if any(&t16) {
		let t17 = [vdupq_n_u32(1u32); 2];
		let t18: [uint32x4_t; 2] = [vsubq_u32(x11[0], t17[0]), vsubq_u32(x11[1], t17[1])];
		let t19 = [vdupq_n_u32(2u32); 2];
		let t20: [uint32x4_t; 2] = [vmulq_u32(t19[0], t18[0]), vmulq_u32(t19[1], t18[1])];
		let t21: [uint32x4_t; 2] = [vaddq_u32(x7[0], t20[0]), vaddq_u32(x7[1], t20[1])];
		let t22 = b26_ll_p(l, lid0, t16, t21, x8);
		let t23 = b24_r0r1sls_p(l, lid0, t16, arg0, arg1, x4, t22, 2u32);
		let t24: [uint32x4_t; 2] = [t23[0], t23[1]];
		t14 = [vbslq_u32(t16[0], t24[0], t14[0]), vbslq_u32(t16[1], t24[1], t14[1])];
	}
	x12 = t14;
	let t25 = [vdupq_n_u32(2u32); 2];
	let t26: [uint32x4_t; 2] = [vmulq_u32(t25[0], x11[0]), vmulq_u32(t25[1], x11[1])];
	let t27: [uint32x4_t; 2] = [vaddq_u32(x7[0], t26[0]), vaddq_u32(x7[1], t26[1])];
	let t28 = b26_ll_p(l, lid0, live, t27, x8);
	let t29 = b24_r0r1sls_p(l, lid0, live, arg0, arg1, x4, t28, 2u32);
	x13 = [t29[0], t29[1]];
	let t30: [uint32x4_t; 2] = [vmulq_u32(t25[0], x10[0]), vmulq_u32(t25[1], x10[1])];
	x14 = [vaddq_u32(x7[0], t30[0]), vaddq_u32(x7[1], t30[1])];
	let t31 = [vdupq_n_u32(255u32); 2];
	x15 = [vandq_u32(x3[0], t31[0]), vandq_u32(x3[1], t31[1])];
	x16 = 9259542123273814144u64;
	let t32 = [vdupq_n_u32(16843009u32); 2];
	let t33: [uint32x4_t; 2] = [vmulhiq_u32(x15[0], t32[0]), vmulhiq_u32(x15[1], t32[1])];
	x17 = [vmulq_u32(x15[0], t32[0]), vmulq_u32(x15[1], t32[1]), vmlaq_u32(t33[0], x15[0], t32[0]), vmlaq_u32(t33[1], x15[1], t32[1])];
	x18 = x12;
	x19 = x12;
	let mut t34 = live;
	loop {
		// Lanes part: each its own rounds.
		let t35: [uint32x4_t; 2] = [vcltq_u32(x19[0], x13[0]), vcltq_u32(x19[1], x13[1])];
		t34 = [vandq_u32(t34[0], t35[0]), vandq_u32(t34[1], t35[1])];
		if !(any(&t34)) { break; }
		let t36: [uint32x4_t; 2] = [vaddq_u32(x14[0], x19[0]), vaddq_u32(x14[1], x19[1])];
		let t37 = b26_ll_p(l, lid0, t34, t36, x8);
		x20 = b24_r0r1sls_p(l, lid0, t34, arg0, arg1, x4, t37, 8u32);
		let t38: u64 = x16;
		let t39 = [vdupq_n_u32((t38) as u32); 2];
		let t40 = [vdupq_n_u32(((t38) >> 32) as u32); 2];
		let t41: [uint32x4_t; 4] = [vorrq_u32(x20[0], t39[0]), vorrq_u32(x20[1], t39[1]), vorrq_u32(x20[2], t40[0]), vorrq_u32(x20[3], t40[1])];
		let t42: u64 = !(x16);
		let t43 = [vdupq_n_u32((t42) as u32); 2];
		let t44 = [vdupq_n_u32(((t42) >> 32) as u32); 2];
		let t45: [uint32x4_t; 4] = [vandq_u32(x17[0], t43[0]), vandq_u32(x17[1], t43[1]), vandq_u32(x17[2], t44[0]), vandq_u32(x17[3], t44[1])];
		let t46: [uint32x4_t; 2] = [vcltq_u32(t41[0], t45[0]), vcltq_u32(t41[1], t45[1])];
		x21 = [vsubq_u32(t41[0], t45[0]), vsubq_u32(t41[1], t45[1]), vsbcq_u32(t41[2], t45[2], t46[0]), vsbcq_u32(t41[3], t45[3], t46[1])];
		let t47: [uint32x4_t; 4] = core::array::from_fn(|r| vmvnq_u32(x20[r]));
		let t48: [uint32x4_t; 4] = [vandq_u32(t47[0], x17[0]), vandq_u32(t47[1], x17[1]), vandq_u32(t47[2], x17[2]), vandq_u32(t47[3], x17[3])];
		let t49: [uint32x4_t; 4] = [veorq_u32(x20[0], x17[0]), veorq_u32(x20[1], x17[1]), veorq_u32(x20[2], x17[2]), veorq_u32(x20[3], x17[3])];
		let t50: [uint32x4_t; 4] = core::array::from_fn(|r| vmvnq_u32(t49[r]));
		let t51: [uint32x4_t; 4] = core::array::from_fn(|r| vmvnq_u32(x21[r]));
		let t52: [uint32x4_t; 4] = [vandq_u32(t50[0], t51[0]), vandq_u32(t50[1], t51[1]), vandq_u32(t50[2], t51[2]), vandq_u32(t50[3], t51[3])];
		let t53: [uint32x4_t; 4] = [vorrq_u32(t48[0], t52[0]), vorrq_u32(t48[1], t52[1]), vorrq_u32(t48[2], t52[2]), vorrq_u32(t48[3], t52[3])];
		let t54: u64 = x16;
		let t55 = [vdupq_n_u32((t54) as u32); 2];
		let t56 = [vdupq_n_u32(((t54) >> 32) as u32); 2];
		x22 = [vandq_u32(t55[0], t53[0]), vandq_u32(t55[1], t53[1]), vandq_u32(t56[0], t53[2]), vandq_u32(t56[1], t53[3])];
		x23 = [vsubq_u32(x13[0], x19[0]), vsubq_u32(x13[1], x19[1])];
		let t57 = [vdupq_n_u32(8u32); 2];
		let t58: [uint32x4_t; 2] = [vcgeq_u32(x23[0], t57[0]), vcgeq_u32(x23[1], t57[1])];
		let mut t59 = [vdupq_n_u32(0); 4];
		let t60: [uint32x4_t; 2] = [vandq_u32(t34[0], t58[0]), vandq_u32(t34[1], t58[1])];
		let t61: [uint32x4_t; 2] = [vbicq_u32(t34[0], t58[0]), vbicq_u32(t34[1], t58[1])];
		{
			t59 = [vbslq_u32(t60[0], x22[0], t59[0]), vbslq_u32(t60[1], x22[1], t59[1]), vbslq_u32(t60[0], x22[2], t59[2]), vbslq_u32(t60[1], x22[3], t59[3])];
		}
		{
			let t62: [uint32x4_t; 2] = [vmulq_u32(t57[0], x23[0]), vmulq_u32(t57[1], x23[1])];
			let t63 = [vdupq_n_u32(1u32); 2];
			let t64: [uint32x4_t; 2] = [t62[0], t62[1]];
			let t65: [uint32x4_t; 2] = [vandq_u32(t64[0], vdupq_n_u32(63)), vandq_u32(t64[1], vdupq_n_u32(63))];
			let t66: [uint32x4_t; 4] = [vshlq_u32(t63[0], vreinterpretq_s32_u32(t65[0])), vshlq_u32(t63[1], vreinterpretq_s32_u32(t65[1])), vshlq_u32(t63[0], vsubq_s32(vreinterpretq_s32_u32(t65[0]), vdupq_n_s32(32))), vshlq_u32(t63[1], vsubq_s32(vreinterpretq_s32_u32(t65[1]), vdupq_n_s32(32)))];
			let t67: [uint32x4_t; 2] = [vcltq_u32(t66[0], t63[0]), vcltq_u32(t66[1], t63[1])];
			let t68: [uint32x4_t; 4] = [vsubq_u32(t66[0], t63[0]), vsubq_u32(t66[1], t63[1]), vsbcq_u32(t66[2], vdupq_n_u32(0), t67[0]), vsbcq_u32(t66[3], vdupq_n_u32(0), t67[1])];
			let t69: [uint32x4_t; 4] = [vandq_u32(x22[0], t68[0]), vandq_u32(x22[1], t68[1]), vandq_u32(x22[2], t68[2]), vandq_u32(x22[3], t68[3])];
			t59 = [vbslq_u32(t61[0], t69[0], t59[0]), vbslq_u32(t61[1], t69[1], t59[1]), vbslq_u32(t61[0], t69[2], t59[2]), vbslq_u32(t61[1], t69[3], t59[3])];
		}
		let t70 = b27_l_p(l, lid0, t34, t59);
		let t71: [uint32x4_t; 2] = [vaddq_u32(x18[0], t70[0]), vaddq_u32(x18[1], t70[1])];
		x18 = [vbslq_u32(t34[0], t71[0], x18[0]), vbslq_u32(t34[1], t71[1], x18[1])];
		let t72: [uint32x4_t; 2] = [vandq_u32(t34[0], live[0]), vandq_u32(t34[1], live[1])];
		x19 = [vaddq_u32(x19[0], t57[0]), vaddq_u32(x19[1], t57[1])];
	}
	x12 = x18;
	let t73 = b20_r0r1s_p(l, lid0, live, arg0, arg1, 16u32);
	x24 = (((t73).wrapping_shr((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) as u32)) & (15u32));
	let t74 = [vdupq_n_u32(1u32); 2];
	let t75: [uint32x4_t; 2] = [vsubq_u32(x10[0], t74[0]), vsubq_u32(x10[1], t74[1])];
	let t76: [uint32x4_t; 2] = [vmulq_u32(t25[0], t75[0]), vmulq_u32(t25[1], t75[1])];
	let t77: [uint32x4_t; 2] = [vaddq_u32(x7[0], t76[0]), vaddq_u32(x7[1], t76[1])];
	let t78 = b26_ll_p(l, lid0, live, t77, x8);
	let t79 = b24_r0r1sls_p(l, lid0, live, arg0, arg1, x4, t78, 2u32);
	x25 = [t79[0], t79[1]];
	let t80: [uint32x4_t; 2] = [vaddq_u32(x14[0], x25[0]), vaddq_u32(x14[1], x25[1])];
	let t81 = [vdupq_n_u32(x24); 2];
	let t82: [uint32x4_t; 2] = [vmulq_u32(x12[0], t81[0]), vmulq_u32(x12[1], t81[1])];
	let t83: [uint32x4_t; 2] = [vaddq_u32(t80[0], t82[0]), vaddq_u32(t80[1], t82[1])];
	x26 = b26_ll_p(l, lid0, live, t83, x8);
	let t84 = b24_r0r1sls_p(l, lid0, live, arg0, arg1, x4, x26, 8u32);
	let t85 = b17_s_p(l, lid0, live, x24);
	let t86: u64 = t85;
	let t87 = [vdupq_n_u32((t86) as u32); 2];
	let t88 = [vdupq_n_u32(((t86) >> 32) as u32); 2];
	res = [vandq_u32(t84[0], t87[0]), vandq_u32(t84[1], t87[1]), vandq_u32(t84[2], t88[0]), vandq_u32(t84[3], t88[1])];
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b20_r0r1s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (arg1.wrapping_add(((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b21_r0r1s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = b20_r0r1s_p(l, lid0, live, arg0, arg1, (20u32).wrapping_add((4u32).wrapping_mul(x2)));
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b22_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: [uint32x4_t; 2], x1: u32) -> [uint32x4_t; 2] {
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	let t0 = [vdupq_n_u32(x1); 2];
	let t1: [uint32x4_t; 2] = [vcltq_u32(x0[0], t0[0]), vcltq_u32(x0[1], t0[1])];
	let mut t2 = [vdupq_n_u32(0); 2];
	let t3: [uint32x4_t; 2] = [vandq_u32(live[0], t1[0]), vandq_u32(live[1], t1[1])];
	let t4: [uint32x4_t; 2] = [vbicq_u32(live[0], t1[0]), vbicq_u32(live[1], t1[1])];
	{
		t2 = [vbslq_u32(t3[0], x0[0], t2[0]), vbslq_u32(t3[1], x0[1], t2[1])];
	}
	{
		let t5 = [vdupq_n_u32(x1); 2];
		t2 = [vbslq_u32(t4[0], t5[0], t2[0]), vbslq_u32(t4[1], t5[1], t2[1])];
	}
	res = t2;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b23_r0lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, x1: [uint32x4_t; 2], x2: [uint32x4_t; 2], x3: u32) -> [uint32x4_t; 4] {
	let mut x4 = [Z; 4];
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	let t0: [uint32x4_t; 2] = [vaddq_u32(x1[0], x2[0]), vaddq_u32(x1[1], x2[1])];
	let t1: [uint32x4_t; 2] = [vcltq_u32(t0[0], x1[0]), vcltq_u32(t0[1], x1[1])];
	let t2: [uint32x4_t; 4] = [t0[0], t0[1], vshrq_n_u32::<31>(t1[0]), vshrq_n_u32::<31>(t1[1])];
	x4 = b28_r0ls_p(l, lid0, live, arg0, t2, x3);
	let t3: [uint32x4_t; 4];
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = b29_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
		let t5: u64 = t4;
		let t6 = [vdupq_n_u32((t5) as u32); 2];
		let t7 = [vdupq_n_u32(((t5) >> 32) as u32); 2];
		t3 = [vandq_u32(x4[0], t6[0]), vandq_u32(x4[1], t6[1]), vandq_u32(x4[2], t7[0]), vandq_u32(x4[3], t7[1])];
	}
	res = t3;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b24_r0r1sls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, arg1: *const u8, x2: u32, x3: [uint32x4_t; 2], x4: u32) -> [uint32x4_t; 4] {
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	res = b30_r0sls_p(l, lid0, live, arg0, x2, x3, x4);
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b25_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: u32, x1: [uint32x4_t; 2]) -> [uint32x4_t; 2] {
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	let t0 = [vdupq_n_u32(x0); 2];
	let t1: [uint32x4_t; 2] = [vcltq_u32(t0[0], x1[0]), vcltq_u32(t0[1], x1[1])];
	let mut t2 = [vdupq_n_u32(0); 2];
	let t3: [uint32x4_t; 2] = [vandq_u32(live[0], t1[0]), vandq_u32(live[1], t1[1])];
	let t4: [uint32x4_t; 2] = [vbicq_u32(live[0], t1[0]), vbicq_u32(live[1], t1[1])];
	{
		let t5 = [vdupq_n_u32(x0); 2];
		t2 = [vbslq_u32(t3[0], t5[0], t2[0]), vbslq_u32(t3[1], t5[1], t2[1])];
	}
	{
		t2 = [vbslq_u32(t4[0], x1[0], t2[0]), vbslq_u32(t4[1], x1[1], t2[1])];
	}
	res = t2;
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b26_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: [uint32x4_t; 2], x1: [uint32x4_t; 2]) -> [uint32x4_t; 2] {
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	let t0: [uint32x4_t; 2] = [vcltq_u32(x0[0], x1[0]), vcltq_u32(x0[1], x1[1])];
	let mut t1 = [vdupq_n_u32(0); 2];
	let t2: [uint32x4_t; 2] = [vandq_u32(live[0], t0[0]), vandq_u32(live[1], t0[1])];
	let t3: [uint32x4_t; 2] = [vbicq_u32(live[0], t0[0]), vbicq_u32(live[1], t0[1])];
	{
		t1 = [vbslq_u32(t2[0], x0[0], t1[0]), vbslq_u32(t2[1], x0[1], t1[1])];
	}
	{
		t1 = [vbslq_u32(t3[0], x1[0], t1[0]), vbslq_u32(t3[1], x1[1], t1[1])];
	}
	res = t1;
	return res;
}

/// `ukl_popcount64`.
#[inline(always)]
unsafe fn b27_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: [uint32x4_t; 4]) -> [uint32x4_t; 2] {
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 2];
	res = [vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[0])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[2]))))), vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[1])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[3])))))];
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b28_r0ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, x1: [uint32x4_t; 4], x2: u32) -> [uint32x4_t; 4] {
	let mut x4 = [Z; 2];
	let [mut x3, mut x5] = [[Z; 4]; 2];
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0: [uint32x4_t; 4] = [live[0], live[1], live[0], live[1]];
		let t1: [uint32x4_t; 4] = [vandq_u32(x1[0], t0[0]), vandq_u32(x1[1], t0[1]), vandq_u32(x1[2], t0[2]), vandq_u32(x1[3], t0[3])];
		let t2: u64 = ((arg0) as usize as u64);
		let t3 = [vdupq_n_u32((t2) as u32); 2];
		let t4 = [vdupq_n_u32(((t2) >> 32) as u32); 2];
		let t5: [uint32x4_t; 2] = [vaddq_u32(t3[0], t1[0]), vaddq_u32(t3[1], t1[1])];
		let t6: [uint32x4_t; 2] = [vcltq_u32(t5[0], t3[0]), vcltq_u32(t5[1], t3[1])];
		let t7: [uint32x4_t; 4] = [t5[0], t5[1], vadcq_u32(t4[0], t1[2], t6[0]), vadcq_u32(t4[1], t1[3], t6[1])];
		let t8 = words2([t7[0], t7[1]]);
		let t9 = words2([t7[2], t7[3]]);
		let t10 = bits(&live);
		let t11 = t10.trailing_zeros() as usize % 8;
		let t12: [usize; 8] = [{ let j = if t10 >> 0 & 1 != 0 { 0 } else { t11 }; ((t9[j] as u64) << 32 | t8[j] as u64) as usize }, { let j = if t10 >> 1 & 1 != 0 { 1 } else { t11 }; ((t9[j] as u64) << 32 | t8[j] as u64) as usize }, { let j = if t10 >> 2 & 1 != 0 { 2 } else { t11 }; ((t9[j] as u64) << 32 | t8[j] as u64) as usize }, { let j = if t10 >> 3 & 1 != 0 { 3 } else { t11 }; ((t9[j] as u64) << 32 | t8[j] as u64) as usize }, { let j = if t10 >> 4 & 1 != 0 { 4 } else { t11 }; ((t9[j] as u64) << 32 | t8[j] as u64) as usize }, { let j = if t10 >> 5 & 1 != 0 { 5 } else { t11 }; ((t9[j] as u64) << 32 | t8[j] as u64) as usize }, { let j = if t10 >> 6 & 1 != 0 { 6 } else { t11 }; ((t9[j] as u64) << 32 | t8[j] as u64) as usize }, { let j = if t10 >> 7 & 1 != 0 { 7 } else { t11 }; ((t9[j] as u64) << 32 | t8[j] as u64) as usize }];
		let mut t13 = [vdupq_n_u32(0); 4];
		{ let v = (t12[0] as *const u64).read_unaligned(); t13[0] = vsetq_lane_u32::<0>(v as u32, t13[0]); t13[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t13[2]); }
		{ let v = (t12[1] as *const u64).read_unaligned(); t13[0] = vsetq_lane_u32::<1>(v as u32, t13[0]); t13[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t13[2]); }
		{ let v = (t12[2] as *const u64).read_unaligned(); t13[0] = vsetq_lane_u32::<2>(v as u32, t13[0]); t13[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t13[2]); }
		{ let v = (t12[3] as *const u64).read_unaligned(); t13[0] = vsetq_lane_u32::<3>(v as u32, t13[0]); t13[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t13[2]); }
		{ let v = (t12[4] as *const u64).read_unaligned(); t13[1] = vsetq_lane_u32::<0>(v as u32, t13[1]); t13[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t13[3]); }
		{ let v = (t12[5] as *const u64).read_unaligned(); t13[1] = vsetq_lane_u32::<1>(v as u32, t13[1]); t13[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t13[3]); }
		{ let v = (t12[6] as *const u64).read_unaligned(); t13[1] = vsetq_lane_u32::<2>(v as u32, t13[1]); t13[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t13[3]); }
		{ let v = (t12[7] as *const u64).read_unaligned(); t13[1] = vsetq_lane_u32::<3>(v as u32, t13[1]); t13[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t13[3]); }
		res = t13;
		return res;
	}
	if ((x2) == (4u32)) {
		let t14: [uint32x4_t; 4] = [live[0], live[1], live[0], live[1]];
		let t15: [uint32x4_t; 4] = [vandq_u32(x1[0], t14[0]), vandq_u32(x1[1], t14[1]), vandq_u32(x1[2], t14[2]), vandq_u32(x1[3], t14[3])];
		let t16: u64 = ((arg0) as usize as u64);
		let t17 = [vdupq_n_u32((t16) as u32); 2];
		let t18 = [vdupq_n_u32(((t16) >> 32) as u32); 2];
		let t19: [uint32x4_t; 2] = [vaddq_u32(t17[0], t15[0]), vaddq_u32(t17[1], t15[1])];
		let t20: [uint32x4_t; 2] = [vcltq_u32(t19[0], t17[0]), vcltq_u32(t19[1], t17[1])];
		let t21: [uint32x4_t; 4] = [t19[0], t19[1], vadcq_u32(t18[0], t15[2], t20[0]), vadcq_u32(t18[1], t15[3], t20[1])];
		let t22 = words2([t21[0], t21[1]]);
		let t23 = words2([t21[2], t21[3]]);
		let t24 = bits(&live);
		let t25 = t24.trailing_zeros() as usize % 8;
		let t26: [usize; 8] = [{ let j = if t24 >> 0 & 1 != 0 { 0 } else { t25 }; ((t23[j] as u64) << 32 | t22[j] as u64) as usize }, { let j = if t24 >> 1 & 1 != 0 { 1 } else { t25 }; ((t23[j] as u64) << 32 | t22[j] as u64) as usize }, { let j = if t24 >> 2 & 1 != 0 { 2 } else { t25 }; ((t23[j] as u64) << 32 | t22[j] as u64) as usize }, { let j = if t24 >> 3 & 1 != 0 { 3 } else { t25 }; ((t23[j] as u64) << 32 | t22[j] as u64) as usize }, { let j = if t24 >> 4 & 1 != 0 { 4 } else { t25 }; ((t23[j] as u64) << 32 | t22[j] as u64) as usize }, { let j = if t24 >> 5 & 1 != 0 { 5 } else { t25 }; ((t23[j] as u64) << 32 | t22[j] as u64) as usize }, { let j = if t24 >> 6 & 1 != 0 { 6 } else { t25 }; ((t23[j] as u64) << 32 | t22[j] as u64) as usize }, { let j = if t24 >> 7 & 1 != 0 { 7 } else { t25 }; ((t23[j] as u64) << 32 | t22[j] as u64) as usize }];
		let mut t27 = [vdupq_n_u32(0); 2];
		t27[0] = vsetq_lane_u32::<0>((t26[0] as *const u32).read_unaligned() as u32, t27[0]);
		t27[0] = vsetq_lane_u32::<1>((t26[1] as *const u32).read_unaligned() as u32, t27[0]);
		t27[0] = vsetq_lane_u32::<2>((t26[2] as *const u32).read_unaligned() as u32, t27[0]);
		t27[0] = vsetq_lane_u32::<3>((t26[3] as *const u32).read_unaligned() as u32, t27[0]);
		t27[1] = vsetq_lane_u32::<0>((t26[4] as *const u32).read_unaligned() as u32, t27[1]);
		t27[1] = vsetq_lane_u32::<1>((t26[5] as *const u32).read_unaligned() as u32, t27[1]);
		t27[1] = vsetq_lane_u32::<2>((t26[6] as *const u32).read_unaligned() as u32, t27[1]);
		t27[1] = vsetq_lane_u32::<3>((t26[7] as *const u32).read_unaligned() as u32, t27[1]);
		res = [t27[0], t27[1], vdupq_n_u32(0), vdupq_n_u32(0)];
		return res;
	}
	if ((x2) == (2u32)) {
		let t28: [uint32x4_t; 4] = [live[0], live[1], live[0], live[1]];
		let t29: [uint32x4_t; 4] = [vandq_u32(x1[0], t28[0]), vandq_u32(x1[1], t28[1]), vandq_u32(x1[2], t28[2]), vandq_u32(x1[3], t28[3])];
		let t30: u64 = ((arg0) as usize as u64);
		let t31 = [vdupq_n_u32((t30) as u32); 2];
		let t32 = [vdupq_n_u32(((t30) >> 32) as u32); 2];
		let t33: [uint32x4_t; 2] = [vaddq_u32(t31[0], t29[0]), vaddq_u32(t31[1], t29[1])];
		let t34: [uint32x4_t; 2] = [vcltq_u32(t33[0], t31[0]), vcltq_u32(t33[1], t31[1])];
		let t35: [uint32x4_t; 4] = [t33[0], t33[1], vadcq_u32(t32[0], t29[2], t34[0]), vadcq_u32(t32[1], t29[3], t34[1])];
		let t36 = words2([t35[0], t35[1]]);
		let t37 = words2([t35[2], t35[3]]);
		let t38 = bits(&live);
		let t39 = t38.trailing_zeros() as usize % 8;
		let t40: [usize; 8] = [{ let j = if t38 >> 0 & 1 != 0 { 0 } else { t39 }; ((t37[j] as u64) << 32 | t36[j] as u64) as usize }, { let j = if t38 >> 1 & 1 != 0 { 1 } else { t39 }; ((t37[j] as u64) << 32 | t36[j] as u64) as usize }, { let j = if t38 >> 2 & 1 != 0 { 2 } else { t39 }; ((t37[j] as u64) << 32 | t36[j] as u64) as usize }, { let j = if t38 >> 3 & 1 != 0 { 3 } else { t39 }; ((t37[j] as u64) << 32 | t36[j] as u64) as usize }, { let j = if t38 >> 4 & 1 != 0 { 4 } else { t39 }; ((t37[j] as u64) << 32 | t36[j] as u64) as usize }, { let j = if t38 >> 5 & 1 != 0 { 5 } else { t39 }; ((t37[j] as u64) << 32 | t36[j] as u64) as usize }, { let j = if t38 >> 6 & 1 != 0 { 6 } else { t39 }; ((t37[j] as u64) << 32 | t36[j] as u64) as usize }, { let j = if t38 >> 7 & 1 != 0 { 7 } else { t39 }; ((t37[j] as u64) << 32 | t36[j] as u64) as usize }];
		let mut t41 = [vdupq_n_u32(0); 2];
		t41[0] = vsetq_lane_u32::<0>((t40[0] as *const u16).read_unaligned() as u32, t41[0]);
		t41[0] = vsetq_lane_u32::<1>((t40[1] as *const u16).read_unaligned() as u32, t41[0]);
		t41[0] = vsetq_lane_u32::<2>((t40[2] as *const u16).read_unaligned() as u32, t41[0]);
		t41[0] = vsetq_lane_u32::<3>((t40[3] as *const u16).read_unaligned() as u32, t41[0]);
		t41[1] = vsetq_lane_u32::<0>((t40[4] as *const u16).read_unaligned() as u32, t41[1]);
		t41[1] = vsetq_lane_u32::<1>((t40[5] as *const u16).read_unaligned() as u32, t41[1]);
		t41[1] = vsetq_lane_u32::<2>((t40[6] as *const u16).read_unaligned() as u32, t41[1]);
		t41[1] = vsetq_lane_u32::<3>((t40[7] as *const u16).read_unaligned() as u32, t41[1]);
		res = [t41[0], t41[1], vdupq_n_u32(0), vdupq_n_u32(0)];
		return res;
	}
	if ((x2) == (1u32)) {
		let t42: [uint32x4_t; 4] = [live[0], live[1], live[0], live[1]];
		let t43: [uint32x4_t; 4] = [vandq_u32(x1[0], t42[0]), vandq_u32(x1[1], t42[1]), vandq_u32(x1[2], t42[2]), vandq_u32(x1[3], t42[3])];
		let t44: u64 = ((arg0) as usize as u64);
		let t45 = [vdupq_n_u32((t44) as u32); 2];
		let t46 = [vdupq_n_u32(((t44) >> 32) as u32); 2];
		let t47: [uint32x4_t; 2] = [vaddq_u32(t45[0], t43[0]), vaddq_u32(t45[1], t43[1])];
		let t48: [uint32x4_t; 2] = [vcltq_u32(t47[0], t45[0]), vcltq_u32(t47[1], t45[1])];
		let t49: [uint32x4_t; 4] = [t47[0], t47[1], vadcq_u32(t46[0], t43[2], t48[0]), vadcq_u32(t46[1], t43[3], t48[1])];
		let t50 = words2([t49[0], t49[1]]);
		let t51 = words2([t49[2], t49[3]]);
		let t52 = bits(&live);
		let t53 = t52.trailing_zeros() as usize % 8;
		let t54: [usize; 8] = [{ let j = if t52 >> 0 & 1 != 0 { 0 } else { t53 }; ((t51[j] as u64) << 32 | t50[j] as u64) as usize }, { let j = if t52 >> 1 & 1 != 0 { 1 } else { t53 }; ((t51[j] as u64) << 32 | t50[j] as u64) as usize }, { let j = if t52 >> 2 & 1 != 0 { 2 } else { t53 }; ((t51[j] as u64) << 32 | t50[j] as u64) as usize }, { let j = if t52 >> 3 & 1 != 0 { 3 } else { t53 }; ((t51[j] as u64) << 32 | t50[j] as u64) as usize }, { let j = if t52 >> 4 & 1 != 0 { 4 } else { t53 }; ((t51[j] as u64) << 32 | t50[j] as u64) as usize }, { let j = if t52 >> 5 & 1 != 0 { 5 } else { t53 }; ((t51[j] as u64) << 32 | t50[j] as u64) as usize }, { let j = if t52 >> 6 & 1 != 0 { 6 } else { t53 }; ((t51[j] as u64) << 32 | t50[j] as u64) as usize }, { let j = if t52 >> 7 & 1 != 0 { 7 } else { t53 }; ((t51[j] as u64) << 32 | t50[j] as u64) as usize }];
		let mut t55 = [vdupq_n_u32(0); 2];
		t55[0] = vsetq_lane_u32::<0>((t54[0] as *const u8).read_unaligned() as u32, t55[0]);
		t55[0] = vsetq_lane_u32::<1>((t54[1] as *const u8).read_unaligned() as u32, t55[0]);
		t55[0] = vsetq_lane_u32::<2>((t54[2] as *const u8).read_unaligned() as u32, t55[0]);
		t55[0] = vsetq_lane_u32::<3>((t54[3] as *const u8).read_unaligned() as u32, t55[0]);
		t55[1] = vsetq_lane_u32::<0>((t54[4] as *const u8).read_unaligned() as u32, t55[1]);
		t55[1] = vsetq_lane_u32::<1>((t54[5] as *const u8).read_unaligned() as u32, t55[1]);
		t55[1] = vsetq_lane_u32::<2>((t54[6] as *const u8).read_unaligned() as u32, t55[1]);
		t55[1] = vsetq_lane_u32::<3>((t54[7] as *const u8).read_unaligned() as u32, t55[1]);
		res = [t55[0], t55[1], vdupq_n_u32(0), vdupq_n_u32(0)];
		return res;
	}
	let t56: [uint32x4_t; 4] = [live[0], live[1], live[0], live[1]];
	let t57: [uint32x4_t; 4] = [vandq_u32(x1[0], t56[0]), vandq_u32(x1[1], t56[1]), vandq_u32(x1[2], t56[2]), vandq_u32(x1[3], t56[3])];
	let t58: u64 = ((arg0) as usize as u64);
	let t59 = [vdupq_n_u32((t58) as u32); 2];
	let t60 = [vdupq_n_u32(((t58) >> 32) as u32); 2];
	let t61: [uint32x4_t; 2] = [vaddq_u32(t59[0], t57[0]), vaddq_u32(t59[1], t57[1])];
	let t62: [uint32x4_t; 2] = [vcltq_u32(t61[0], t59[0]), vcltq_u32(t61[1], t59[1])];
	let t63: [uint32x4_t; 4] = [t61[0], t61[1], vadcq_u32(t60[0], t57[2], t62[0]), vadcq_u32(t60[1], t57[3], t62[1])];
	let t64: u64 = ((arg0) as usize as u64);
	let t65 = [vdupq_n_u32((t64) as u32); 2];
	let t66 = [vdupq_n_u32(((t64) >> 32) as u32); 2];
	let t67: [uint32x4_t; 2] = [vaddq_u32(t65[0], x1[0]), vaddq_u32(t65[1], x1[1])];
	let t68: [uint32x4_t; 2] = [vcltq_u32(t67[0], t65[0]), vcltq_u32(t67[1], t65[1])];
	let t69: [uint32x4_t; 4] = [t67[0], t67[1], vadcq_u32(t66[0], x1[2], t68[0]), vadcq_u32(t66[1], x1[3], t68[1])];
	let t70 = [vdupq_n_u32(7u32); 2];
	let t71: [uint32x4_t; 2] = [vandq_u32(t69[0], t70[0]), vandq_u32(t69[1], t70[1])];
	let t72: [uint32x4_t; 2] = [vcltq_u32(t63[0], t71[0]), vcltq_u32(t63[1], t71[1])];
	x3 = [vsubq_u32(t63[0], t71[0]), vsubq_u32(t63[1], t71[1]), vsbcq_u32(t63[2], vdupq_n_u32(0), t72[0]), vsbcq_u32(t63[3], vdupq_n_u32(0), t72[1])];
	let t73 = words2([x3[0], x3[1]]);
	let t74 = words2([x3[2], x3[3]]);
	let t75 = bits(&live);
	let t76 = t75.trailing_zeros() as usize % 8;
	let t77: [usize; 8] = [{ let j = if t75 >> 0 & 1 != 0 { 0 } else { t76 }; ((t74[j] as u64) << 32 | t73[j] as u64) as usize }, { let j = if t75 >> 1 & 1 != 0 { 1 } else { t76 }; ((t74[j] as u64) << 32 | t73[j] as u64) as usize }, { let j = if t75 >> 2 & 1 != 0 { 2 } else { t76 }; ((t74[j] as u64) << 32 | t73[j] as u64) as usize }, { let j = if t75 >> 3 & 1 != 0 { 3 } else { t76 }; ((t74[j] as u64) << 32 | t73[j] as u64) as usize }, { let j = if t75 >> 4 & 1 != 0 { 4 } else { t76 }; ((t74[j] as u64) << 32 | t73[j] as u64) as usize }, { let j = if t75 >> 5 & 1 != 0 { 5 } else { t76 }; ((t74[j] as u64) << 32 | t73[j] as u64) as usize }, { let j = if t75 >> 6 & 1 != 0 { 6 } else { t76 }; ((t74[j] as u64) << 32 | t73[j] as u64) as usize }, { let j = if t75 >> 7 & 1 != 0 { 7 } else { t76 }; ((t74[j] as u64) << 32 | t73[j] as u64) as usize }];
	let t78: u64 = ((arg0) as usize as u64);
	let t79 = [vdupq_n_u32((t78) as u32); 2];
	let t80 = [vdupq_n_u32(((t78) >> 32) as u32); 2];
	let t81: [uint32x4_t; 2] = [vaddq_u32(t79[0], x1[0]), vaddq_u32(t79[1], x1[1])];
	let t82: [uint32x4_t; 2] = [vcltq_u32(t81[0], t79[0]), vcltq_u32(t81[1], t79[1])];
	let t83: [uint32x4_t; 4] = [t81[0], t81[1], vadcq_u32(t80[0], x1[2], t82[0]), vadcq_u32(t80[1], x1[3], t82[1])];
	let t84: [uint32x4_t; 2] = [vandq_u32(t83[0], t70[0]), vandq_u32(t83[1], t70[1])];
	let t85 = [vdupq_n_u32(8u32); 2];
	x4 = [vmulq_u32(t84[0], t85[0]), vmulq_u32(t84[1], t85[1])];
	let mut t86 = [vdupq_n_u32(0); 4];
	{ let v = (t77[0] as *const u64).read_unaligned(); t86[0] = vsetq_lane_u32::<0>(v as u32, t86[0]); t86[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t86[2]); }
	{ let v = (t77[1] as *const u64).read_unaligned(); t86[0] = vsetq_lane_u32::<1>(v as u32, t86[0]); t86[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t86[2]); }
	{ let v = (t77[2] as *const u64).read_unaligned(); t86[0] = vsetq_lane_u32::<2>(v as u32, t86[0]); t86[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t86[2]); }
	{ let v = (t77[3] as *const u64).read_unaligned(); t86[0] = vsetq_lane_u32::<3>(v as u32, t86[0]); t86[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t86[2]); }
	{ let v = (t77[4] as *const u64).read_unaligned(); t86[1] = vsetq_lane_u32::<0>(v as u32, t86[1]); t86[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t86[3]); }
	{ let v = (t77[5] as *const u64).read_unaligned(); t86[1] = vsetq_lane_u32::<1>(v as u32, t86[1]); t86[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t86[3]); }
	{ let v = (t77[6] as *const u64).read_unaligned(); t86[1] = vsetq_lane_u32::<2>(v as u32, t86[1]); t86[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t86[3]); }
	{ let v = (t77[7] as *const u64).read_unaligned(); t86[1] = vsetq_lane_u32::<3>(v as u32, t86[1]); t86[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t86[3]); }
	let t87: [uint32x4_t; 2] = [x4[0], x4[1]];
	let t88: [uint32x4_t; 2] = [vandq_u32(t87[0], vdupq_n_u32(63)), vandq_u32(t87[1], vdupq_n_u32(63))];
	x5 = [vorrq_u32(vshlq_u32(t86[0], vnegq_s32(vreinterpretq_s32_u32(t88[0]))), vshlq_u32(t86[2], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t88[0])))), vorrq_u32(vshlq_u32(t86[1], vnegq_s32(vreinterpretq_s32_u32(t88[1]))), vshlq_u32(t86[3], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t88[1])))), vshlq_u32(t86[2], vnegq_s32(vreinterpretq_s32_u32(t88[0]))), vshlq_u32(t86[3], vnegq_s32(vreinterpretq_s32_u32(t88[1])))];
	let t89 = [vdupq_n_u32(0u32); 2];
	let t90: [uint32x4_t; 2] = [vcneq_u32(x4[0], t89[0]), vcneq_u32(x4[1], t89[1])];
	let t91 = [vdupq_n_u32((x2).wrapping_mul(8u32)); 2];
	let t92: [uint32x4_t; 2] = [vaddq_u32(x4[0], t91[0]), vaddq_u32(x4[1], t91[1])];
	let t93 = [vdupq_n_u32(64u32); 2];
	let t94: [uint32x4_t; 2] = [vcgtq_u32(t92[0], t93[0]), vcgtq_u32(t92[1], t93[1])];
	let t95: [uint32x4_t; 2] = [vandq_u32(t90[0], t94[0]), vandq_u32(t90[1], t94[1])];
	let mut t96 = [vdupq_n_u32(0); 4];
	let t97: [uint32x4_t; 2] = [vandq_u32(live[0], t95[0]), vandq_u32(live[1], t95[1])];
	let t98: [uint32x4_t; 2] = [vbicq_u32(live[0], t95[0]), vbicq_u32(live[1], t95[1])];
	{
		let t99: u64 = (1u64).wrapping_mul(8u64);
		let t100 = [vdupq_n_u32((t99) as u32); 2];
		let t101 = [vdupq_n_u32(((t99) >> 32) as u32); 2];
		let t102: [uint32x4_t; 2] = [vaddq_u32(x3[0], t100[0]), vaddq_u32(x3[1], t100[1])];
		let t103: [uint32x4_t; 2] = [vcltq_u32(t102[0], x3[0]), vcltq_u32(t102[1], x3[1])];
		let t104: [uint32x4_t; 4] = [t102[0], t102[1], vadcq_u32(x3[2], t101[0], t103[0]), vadcq_u32(x3[3], t101[1], t103[1])];
		let t105: [usize; 8] = core::array::from_fn(|j| t77[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let mut t106 = [vdupq_n_u32(0); 4];
		{ let v = (t105[0] as *const u64).read_unaligned(); t106[0] = vsetq_lane_u32::<0>(v as u32, t106[0]); t106[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t106[2]); }
		{ let v = (t105[1] as *const u64).read_unaligned(); t106[0] = vsetq_lane_u32::<1>(v as u32, t106[0]); t106[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t106[2]); }
		{ let v = (t105[2] as *const u64).read_unaligned(); t106[0] = vsetq_lane_u32::<2>(v as u32, t106[0]); t106[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t106[2]); }
		{ let v = (t105[3] as *const u64).read_unaligned(); t106[0] = vsetq_lane_u32::<3>(v as u32, t106[0]); t106[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t106[2]); }
		{ let v = (t105[4] as *const u64).read_unaligned(); t106[1] = vsetq_lane_u32::<0>(v as u32, t106[1]); t106[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t106[3]); }
		{ let v = (t105[5] as *const u64).read_unaligned(); t106[1] = vsetq_lane_u32::<1>(v as u32, t106[1]); t106[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t106[3]); }
		{ let v = (t105[6] as *const u64).read_unaligned(); t106[1] = vsetq_lane_u32::<2>(v as u32, t106[1]); t106[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t106[3]); }
		{ let v = (t105[7] as *const u64).read_unaligned(); t106[1] = vsetq_lane_u32::<3>(v as u32, t106[1]); t106[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t106[3]); }
		let t107: [uint32x4_t; 2] = [vsubq_u32(t93[0], x4[0]), vsubq_u32(t93[1], x4[1])];
		let t108: [uint32x4_t; 2] = [t107[0], t107[1]];
		let t109: [uint32x4_t; 2] = [vandq_u32(t108[0], vdupq_n_u32(63)), vandq_u32(t108[1], vdupq_n_u32(63))];
		let t110: [uint32x4_t; 4] = [vshlq_u32(t106[0], vreinterpretq_s32_u32(t109[0])), vshlq_u32(t106[1], vreinterpretq_s32_u32(t109[1])), vorrq_u32(vshlq_u32(t106[2], vreinterpretq_s32_u32(t109[0])), vshlq_u32(t106[0], vsubq_s32(vreinterpretq_s32_u32(t109[0]), vdupq_n_s32(32)))), vorrq_u32(vshlq_u32(t106[3], vreinterpretq_s32_u32(t109[1])), vshlq_u32(t106[1], vsubq_s32(vreinterpretq_s32_u32(t109[1]), vdupq_n_s32(32))))];
		let t111: [uint32x4_t; 4] = [vorrq_u32(x5[0], t110[0]), vorrq_u32(x5[1], t110[1]), vorrq_u32(x5[2], t110[2]), vorrq_u32(x5[3], t110[3])];
		t96 = [vbslq_u32(t97[0], t111[0], t96[0]), vbslq_u32(t97[1], t111[1], t96[1]), vbslq_u32(t97[0], t111[2], t96[2]), vbslq_u32(t97[1], t111[3], t96[3])];
	}
	{
		t96 = [vbslq_u32(t98[0], x5[0], t96[0]), vbslq_u32(t98[1], x5[1], t96[1]), vbslq_u32(t98[0], x5[2], t96[2]), vbslq_u32(t98[1], x5[3], t96[3])];
	}
	res = t96;
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b28_r0al1s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, x1b: *const u8, x1i: [uint32x4_t; 2], x2: u32) -> [uint32x4_t; 4] {
	let mut x4 = [Z; 2];
	let [mut x3, mut x5] = [[Z; 4]; 2];
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = vdupq_n_u32(maxv_on(&live, &x1i));
		let t1: [uint32x4_t; 2] = [vbslq_u32(live[0], x1i[0], t0), vbslq_u32(live[1], x1i[1], t0)];
		let mut t2 = [vdupq_n_u32(0); 4];
		let t3 = minv(&t1);
		if t3 == maxv(&t1) {
			let t4 = (((arg0).wrapping_add((x1b) as usize) as *const u8).add(t3 as usize * 1) as *const u64).read_unaligned();
			t2 = [vdupq_n_u32(t4 as u32), vdupq_n_u32(t4 as u32), vdupq_n_u32((t4 >> 32) as u32), vdupq_n_u32((t4 >> 32) as u32)];
		} else {
			{ let v = (((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<0>(t1[0]) as usize * 1) as *const u64).read_unaligned(); t2[0] = vsetq_lane_u32::<0>(v as u32, t2[0]); t2[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t2[2]); }
			{ let v = (((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<1>(t1[0]) as usize * 1) as *const u64).read_unaligned(); t2[0] = vsetq_lane_u32::<1>(v as u32, t2[0]); t2[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t2[2]); }
			{ let v = (((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<2>(t1[0]) as usize * 1) as *const u64).read_unaligned(); t2[0] = vsetq_lane_u32::<2>(v as u32, t2[0]); t2[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t2[2]); }
			{ let v = (((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<3>(t1[0]) as usize * 1) as *const u64).read_unaligned(); t2[0] = vsetq_lane_u32::<3>(v as u32, t2[0]); t2[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t2[2]); }
			{ let v = (((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<0>(t1[1]) as usize * 1) as *const u64).read_unaligned(); t2[1] = vsetq_lane_u32::<0>(v as u32, t2[1]); t2[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t2[3]); }
			{ let v = (((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<1>(t1[1]) as usize * 1) as *const u64).read_unaligned(); t2[1] = vsetq_lane_u32::<1>(v as u32, t2[1]); t2[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t2[3]); }
			{ let v = (((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<2>(t1[1]) as usize * 1) as *const u64).read_unaligned(); t2[1] = vsetq_lane_u32::<2>(v as u32, t2[1]); t2[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t2[3]); }
			{ let v = (((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<3>(t1[1]) as usize * 1) as *const u64).read_unaligned(); t2[1] = vsetq_lane_u32::<3>(v as u32, t2[1]); t2[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t2[3]); }
		}
		res = t2;
		return res;
	}
	if ((x2) == (4u32)) {
		let t5 = vdupq_n_u32(maxv_on(&live, &x1i));
		let t6: [uint32x4_t; 2] = [vbslq_u32(live[0], x1i[0], t5), vbslq_u32(live[1], x1i[1], t5)];
		let mut t7 = [vdupq_n_u32(0); 2];
		let t8 = minv(&t6);
		if t8 == maxv(&t6) {
			t7 = [vdupq_n_u32(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(t8 as usize * 1) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t7[0] = vsetq_lane_u32::<0>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<0>(t6[0]) as usize * 1) as *const u32).read_unaligned() as u32), t7[0]);
			t7[0] = vsetq_lane_u32::<1>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<1>(t6[0]) as usize * 1) as *const u32).read_unaligned() as u32), t7[0]);
			t7[0] = vsetq_lane_u32::<2>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<2>(t6[0]) as usize * 1) as *const u32).read_unaligned() as u32), t7[0]);
			t7[0] = vsetq_lane_u32::<3>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<3>(t6[0]) as usize * 1) as *const u32).read_unaligned() as u32), t7[0]);
			t7[1] = vsetq_lane_u32::<0>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<0>(t6[1]) as usize * 1) as *const u32).read_unaligned() as u32), t7[1]);
			t7[1] = vsetq_lane_u32::<1>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<1>(t6[1]) as usize * 1) as *const u32).read_unaligned() as u32), t7[1]);
			t7[1] = vsetq_lane_u32::<2>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<2>(t6[1]) as usize * 1) as *const u32).read_unaligned() as u32), t7[1]);
			t7[1] = vsetq_lane_u32::<3>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<3>(t6[1]) as usize * 1) as *const u32).read_unaligned() as u32), t7[1]);
		}
		res = [t7[0], t7[1], vdupq_n_u32(0), vdupq_n_u32(0)];
		return res;
	}
	if ((x2) == (2u32)) {
		let t9 = vdupq_n_u32(maxv_on(&live, &x1i));
		let t10: [uint32x4_t; 2] = [vbslq_u32(live[0], x1i[0], t9), vbslq_u32(live[1], x1i[1], t9)];
		let mut t11 = [vdupq_n_u32(0); 2];
		let t12 = minv(&t10);
		if t12 == maxv(&t10) {
			t11 = [vdupq_n_u32(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(t12 as usize * 1) as *const u16).read_unaligned() as u32)); 2];
		} else {
			t11[0] = vsetq_lane_u32::<0>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<0>(t10[0]) as usize * 1) as *const u16).read_unaligned() as u32), t11[0]);
			t11[0] = vsetq_lane_u32::<1>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<1>(t10[0]) as usize * 1) as *const u16).read_unaligned() as u32), t11[0]);
			t11[0] = vsetq_lane_u32::<2>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<2>(t10[0]) as usize * 1) as *const u16).read_unaligned() as u32), t11[0]);
			t11[0] = vsetq_lane_u32::<3>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<3>(t10[0]) as usize * 1) as *const u16).read_unaligned() as u32), t11[0]);
			t11[1] = vsetq_lane_u32::<0>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<0>(t10[1]) as usize * 1) as *const u16).read_unaligned() as u32), t11[1]);
			t11[1] = vsetq_lane_u32::<1>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<1>(t10[1]) as usize * 1) as *const u16).read_unaligned() as u32), t11[1]);
			t11[1] = vsetq_lane_u32::<2>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<2>(t10[1]) as usize * 1) as *const u16).read_unaligned() as u32), t11[1]);
			t11[1] = vsetq_lane_u32::<3>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<3>(t10[1]) as usize * 1) as *const u16).read_unaligned() as u32), t11[1]);
		}
		res = [t11[0], t11[1], vdupq_n_u32(0), vdupq_n_u32(0)];
		return res;
	}
	if ((x2) == (1u32)) {
		let t13 = vdupq_n_u32(maxv_on(&live, &x1i));
		let t14: [uint32x4_t; 2] = [vbslq_u32(live[0], x1i[0], t13), vbslq_u32(live[1], x1i[1], t13)];
		let mut t15 = [vdupq_n_u32(0); 2];
		let t16 = minv(&t14);
		if t16 == maxv(&t14) {
			t15 = [vdupq_n_u32(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(t16 as usize * 1) as *const u8).read_unaligned() as u32)); 2];
		} else {
			t15[0] = vsetq_lane_u32::<0>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<0>(t14[0]) as usize * 1) as *const u8).read_unaligned() as u32), t15[0]);
			t15[0] = vsetq_lane_u32::<1>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<1>(t14[0]) as usize * 1) as *const u8).read_unaligned() as u32), t15[0]);
			t15[0] = vsetq_lane_u32::<2>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<2>(t14[0]) as usize * 1) as *const u8).read_unaligned() as u32), t15[0]);
			t15[0] = vsetq_lane_u32::<3>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<3>(t14[0]) as usize * 1) as *const u8).read_unaligned() as u32), t15[0]);
			t15[1] = vsetq_lane_u32::<0>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<0>(t14[1]) as usize * 1) as *const u8).read_unaligned() as u32), t15[1]);
			t15[1] = vsetq_lane_u32::<1>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<1>(t14[1]) as usize * 1) as *const u8).read_unaligned() as u32), t15[1]);
			t15[1] = vsetq_lane_u32::<2>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<2>(t14[1]) as usize * 1) as *const u8).read_unaligned() as u32), t15[1]);
			t15[1] = vsetq_lane_u32::<3>(((((arg0).wrapping_add((x1b) as usize) as *const u8).add(vgetq_lane_u32::<3>(t14[1]) as usize * 1) as *const u8).read_unaligned() as u32), t15[1]);
		}
		res = [t15[0], t15[1], vdupq_n_u32(0), vdupq_n_u32(0)];
		return res;
	}
	let t17: [uint32x4_t; 2] = [x1i[0], x1i[1]];
	let t18: u64 = (((x1b).wrapping_add((((arg0) as usize as u64)) as usize)) as usize as u64);
	let t19 = [vdupq_n_u32((t18) as u32); 2];
	let t20 = [vdupq_n_u32(((t18) >> 32) as u32); 2];
	let t21: [uint32x4_t; 2] = [vaddq_u32(t19[0], t17[0]), vaddq_u32(t19[1], t17[1])];
	let t22: [uint32x4_t; 2] = [vcltq_u32(t21[0], t19[0]), vcltq_u32(t21[1], t19[1])];
	let t23: [uint32x4_t; 4] = [t21[0], t21[1], vadcq_u32(t20[0], vdupq_n_u32(0), t22[0]), vadcq_u32(t20[1], vdupq_n_u32(0), t22[1])];
	let t24 = [vdupq_n_u32(7u32); 2];
	let t25: [uint32x4_t; 2] = [vandq_u32(t23[0], t24[0]), vandq_u32(t23[1], t24[1])];
	let t26: [uint32x4_t; 2] = [x1i[0], x1i[1]];
	let t27: u64 = (((arg0).wrapping_add((x1b) as usize)) as usize as u64);
	let t28 = [vdupq_n_u32((t27) as u32); 2];
	let t29 = [vdupq_n_u32(((t27) >> 32) as u32); 2];
	let t30: [uint32x4_t; 2] = [vaddq_u32(t28[0], t26[0]), vaddq_u32(t28[1], t26[1])];
	let t31: [uint32x4_t; 2] = [vcltq_u32(t30[0], t28[0]), vcltq_u32(t30[1], t28[1])];
	let t32: [uint32x4_t; 4] = [t30[0], t30[1], vadcq_u32(t29[0], vdupq_n_u32(0), t31[0]), vadcq_u32(t29[1], vdupq_n_u32(0), t31[1])];
	let t33: [uint32x4_t; 2] = [vcltq_u32(t32[0], t25[0]), vcltq_u32(t32[1], t25[1])];
	x3 = [vsubq_u32(t32[0], t25[0]), vsubq_u32(t32[1], t25[1]), vsbcq_u32(t32[2], vdupq_n_u32(0), t33[0]), vsbcq_u32(t32[3], vdupq_n_u32(0), t33[1])];
	let t34 = words2([x3[0], x3[1]]);
	let t35 = words2([x3[2], x3[3]]);
	let t36 = bits(&live);
	let t37 = t36.trailing_zeros() as usize % 8;
	let t38: [usize; 8] = [{ let j = if t36 >> 0 & 1 != 0 { 0 } else { t37 }; ((t35[j] as u64) << 32 | t34[j] as u64) as usize }, { let j = if t36 >> 1 & 1 != 0 { 1 } else { t37 }; ((t35[j] as u64) << 32 | t34[j] as u64) as usize }, { let j = if t36 >> 2 & 1 != 0 { 2 } else { t37 }; ((t35[j] as u64) << 32 | t34[j] as u64) as usize }, { let j = if t36 >> 3 & 1 != 0 { 3 } else { t37 }; ((t35[j] as u64) << 32 | t34[j] as u64) as usize }, { let j = if t36 >> 4 & 1 != 0 { 4 } else { t37 }; ((t35[j] as u64) << 32 | t34[j] as u64) as usize }, { let j = if t36 >> 5 & 1 != 0 { 5 } else { t37 }; ((t35[j] as u64) << 32 | t34[j] as u64) as usize }, { let j = if t36 >> 6 & 1 != 0 { 6 } else { t37 }; ((t35[j] as u64) << 32 | t34[j] as u64) as usize }, { let j = if t36 >> 7 & 1 != 0 { 7 } else { t37 }; ((t35[j] as u64) << 32 | t34[j] as u64) as usize }];
	let t39: [uint32x4_t; 2] = [x1i[0], x1i[1]];
	let t40: u64 = (((x1b).wrapping_add((((arg0) as usize as u64)) as usize)) as usize as u64);
	let t41 = [vdupq_n_u32((t40) as u32); 2];
	let t42 = [vdupq_n_u32(((t40) >> 32) as u32); 2];
	let t43: [uint32x4_t; 2] = [vaddq_u32(t41[0], t39[0]), vaddq_u32(t41[1], t39[1])];
	let t44: [uint32x4_t; 2] = [vcltq_u32(t43[0], t41[0]), vcltq_u32(t43[1], t41[1])];
	let t45: [uint32x4_t; 4] = [t43[0], t43[1], vadcq_u32(t42[0], vdupq_n_u32(0), t44[0]), vadcq_u32(t42[1], vdupq_n_u32(0), t44[1])];
	let t46: [uint32x4_t; 2] = [vandq_u32(t45[0], t24[0]), vandq_u32(t45[1], t24[1])];
	let t47 = [vdupq_n_u32(8u32); 2];
	x4 = [vmulq_u32(t46[0], t47[0]), vmulq_u32(t46[1], t47[1])];
	let mut t48 = [vdupq_n_u32(0); 4];
	{ let v = (t38[0] as *const u64).read_unaligned(); t48[0] = vsetq_lane_u32::<0>(v as u32, t48[0]); t48[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t48[2]); }
	{ let v = (t38[1] as *const u64).read_unaligned(); t48[0] = vsetq_lane_u32::<1>(v as u32, t48[0]); t48[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t48[2]); }
	{ let v = (t38[2] as *const u64).read_unaligned(); t48[0] = vsetq_lane_u32::<2>(v as u32, t48[0]); t48[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t48[2]); }
	{ let v = (t38[3] as *const u64).read_unaligned(); t48[0] = vsetq_lane_u32::<3>(v as u32, t48[0]); t48[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t48[2]); }
	{ let v = (t38[4] as *const u64).read_unaligned(); t48[1] = vsetq_lane_u32::<0>(v as u32, t48[1]); t48[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t48[3]); }
	{ let v = (t38[5] as *const u64).read_unaligned(); t48[1] = vsetq_lane_u32::<1>(v as u32, t48[1]); t48[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t48[3]); }
	{ let v = (t38[6] as *const u64).read_unaligned(); t48[1] = vsetq_lane_u32::<2>(v as u32, t48[1]); t48[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t48[3]); }
	{ let v = (t38[7] as *const u64).read_unaligned(); t48[1] = vsetq_lane_u32::<3>(v as u32, t48[1]); t48[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t48[3]); }
	let t49: [uint32x4_t; 2] = [x4[0], x4[1]];
	let t50: [uint32x4_t; 2] = [vandq_u32(t49[0], vdupq_n_u32(63)), vandq_u32(t49[1], vdupq_n_u32(63))];
	x5 = [vorrq_u32(vshlq_u32(t48[0], vnegq_s32(vreinterpretq_s32_u32(t50[0]))), vshlq_u32(t48[2], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t50[0])))), vorrq_u32(vshlq_u32(t48[1], vnegq_s32(vreinterpretq_s32_u32(t50[1]))), vshlq_u32(t48[3], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t50[1])))), vshlq_u32(t48[2], vnegq_s32(vreinterpretq_s32_u32(t50[0]))), vshlq_u32(t48[3], vnegq_s32(vreinterpretq_s32_u32(t50[1])))];
	let t51 = [vdupq_n_u32(0u32); 2];
	let t52: [uint32x4_t; 2] = [vcneq_u32(x4[0], t51[0]), vcneq_u32(x4[1], t51[1])];
	let t53 = [vdupq_n_u32((x2).wrapping_mul(8u32)); 2];
	let t54: [uint32x4_t; 2] = [vaddq_u32(x4[0], t53[0]), vaddq_u32(x4[1], t53[1])];
	let t55 = [vdupq_n_u32(64u32); 2];
	let t56: [uint32x4_t; 2] = [vcgtq_u32(t54[0], t55[0]), vcgtq_u32(t54[1], t55[1])];
	let t57: [uint32x4_t; 2] = [vandq_u32(t52[0], t56[0]), vandq_u32(t52[1], t56[1])];
	let mut t58 = [vdupq_n_u32(0); 4];
	let t59: [uint32x4_t; 2] = [vandq_u32(live[0], t57[0]), vandq_u32(live[1], t57[1])];
	let t60: [uint32x4_t; 2] = [vbicq_u32(live[0], t57[0]), vbicq_u32(live[1], t57[1])];
	{
		let t61: u64 = (1u64).wrapping_mul(8u64);
		let t62 = [vdupq_n_u32((t61) as u32); 2];
		let t63 = [vdupq_n_u32(((t61) >> 32) as u32); 2];
		let t64: [uint32x4_t; 2] = [vaddq_u32(x3[0], t62[0]), vaddq_u32(x3[1], t62[1])];
		let t65: [uint32x4_t; 2] = [vcltq_u32(t64[0], x3[0]), vcltq_u32(t64[1], x3[1])];
		let t66: [uint32x4_t; 4] = [t64[0], t64[1], vadcq_u32(x3[2], t63[0], t65[0]), vadcq_u32(x3[3], t63[1], t65[1])];
		let t67: [usize; 8] = core::array::from_fn(|j| t38[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let mut t68 = [vdupq_n_u32(0); 4];
		{ let v = (t67[0] as *const u64).read_unaligned(); t68[0] = vsetq_lane_u32::<0>(v as u32, t68[0]); t68[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t68[2]); }
		{ let v = (t67[1] as *const u64).read_unaligned(); t68[0] = vsetq_lane_u32::<1>(v as u32, t68[0]); t68[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t68[2]); }
		{ let v = (t67[2] as *const u64).read_unaligned(); t68[0] = vsetq_lane_u32::<2>(v as u32, t68[0]); t68[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t68[2]); }
		{ let v = (t67[3] as *const u64).read_unaligned(); t68[0] = vsetq_lane_u32::<3>(v as u32, t68[0]); t68[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t68[2]); }
		{ let v = (t67[4] as *const u64).read_unaligned(); t68[1] = vsetq_lane_u32::<0>(v as u32, t68[1]); t68[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t68[3]); }
		{ let v = (t67[5] as *const u64).read_unaligned(); t68[1] = vsetq_lane_u32::<1>(v as u32, t68[1]); t68[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t68[3]); }
		{ let v = (t67[6] as *const u64).read_unaligned(); t68[1] = vsetq_lane_u32::<2>(v as u32, t68[1]); t68[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t68[3]); }
		{ let v = (t67[7] as *const u64).read_unaligned(); t68[1] = vsetq_lane_u32::<3>(v as u32, t68[1]); t68[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t68[3]); }
		let t69: [uint32x4_t; 2] = [vsubq_u32(t55[0], x4[0]), vsubq_u32(t55[1], x4[1])];
		let t70: [uint32x4_t; 2] = [t69[0], t69[1]];
		let t71: [uint32x4_t; 2] = [vandq_u32(t70[0], vdupq_n_u32(63)), vandq_u32(t70[1], vdupq_n_u32(63))];
		let t72: [uint32x4_t; 4] = [vshlq_u32(t68[0], vreinterpretq_s32_u32(t71[0])), vshlq_u32(t68[1], vreinterpretq_s32_u32(t71[1])), vorrq_u32(vshlq_u32(t68[2], vreinterpretq_s32_u32(t71[0])), vshlq_u32(t68[0], vsubq_s32(vreinterpretq_s32_u32(t71[0]), vdupq_n_s32(32)))), vorrq_u32(vshlq_u32(t68[3], vreinterpretq_s32_u32(t71[1])), vshlq_u32(t68[1], vsubq_s32(vreinterpretq_s32_u32(t71[1]), vdupq_n_s32(32))))];
		let t73: [uint32x4_t; 4] = [vorrq_u32(x5[0], t72[0]), vorrq_u32(x5[1], t72[1]), vorrq_u32(x5[2], t72[2]), vorrq_u32(x5[3], t72[3])];
		t58 = [vbslq_u32(t59[0], t73[0], t58[0]), vbslq_u32(t59[1], t73[1], t58[1]), vbslq_u32(t59[0], t73[2], t58[2]), vbslq_u32(t59[1], t73[3], t58[3])];
	}
	{
		t58 = [vbslq_u32(t60[0], x5[0], t58[0]), vbslq_u32(t60[1], x5[1], t58[1]), vbslq_u32(t60[0], x5[2], t58[2]), vbslq_u32(t60[1], x5[3], t58[3])];
	}
	res = t58;
	return res;
}

/// `ukl_mask64`.
#[inline(always)]
unsafe fn b29_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: u32) -> u64 {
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

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b30_r0sls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg0: *const u8, x1: u32, x2: [uint32x4_t; 2], x3: u32) -> [uint32x4_t; 4] {
	let mut x4 = [Z; 4];
	let mut live = k;
	let mut res = [vdupq_n_u32(0); 4];
	x4 = b28_r0al1s_p(l, lid0, live, arg0, ((((x1) as u64)) as usize as *const u8), x2, x3);
	let t0: [uint32x4_t; 4];
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = b29_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
		let t2: u64 = t1;
		let t3 = [vdupq_n_u32((t2) as u32); 2];
		let t4 = [vdupq_n_u32(((t2) >> 32) as u32); 2];
		t0 = [vandq_u32(x4[0], t3[0]), vandq_u32(x4[1], t3[1]), vandq_u32(x4[2], t4[0]), vandq_u32(x4[3], t4[1])];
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
pub unsafe fn parent_back_w8(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let arg3: *const u8 = (*argv.add(3) as *const *const u8).read_unaligned();
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let x5: *const u8 = *argv.add(5);
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t1013: bool = !(arg6).is_null();
	if t1013 {
		let mut t1014: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t1014 {
			t1014 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t1015: bool = t1014;
		if !t1015 {
			t1015 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t1013 = t1015;
	}
	if t1013 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 8 <= n {
		let mut live = [vdupq_n_u32(u32::MAX); 2];
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			if (lid0 & 31u32) <= 24u32 { b0_r0r1r2r3r4sgu5_f(l, lid0, arg0, arg1, arg2, arg3, arg4, x5, lid0) } else { b0_r0r1r2r3r4sgi_f(l, lid0, arg0, arg1, arg2, arg3, arg4, x5, lid0) };
		}
		lid0 += 8;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t1016: [uint32x4_t; 2] = [vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[0].as_ptr())), vdupq_n_u32(n)), vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[1].as_ptr())), vdupq_n_u32(n))];
		let mut live = t1016;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			if (lid0 & 31u32) <= 24u32 { b0_r0r1r2r3r4sgu5_p(l, lid0, live, arg0, arg1, arg2, arg3, arg4, x5, lid0) } else { b0_r0r1r2r3r4sgi_p(l, lid0, live, arg0, arg1, arg2, arg3, arg4, x5, lid0) };
		}
	}
}
