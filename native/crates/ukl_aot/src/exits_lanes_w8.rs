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
#[inline]
unsafe fn stj_u8(k: [uint32x4_t; 2], v: [uint32x4_t; 2], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words2(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..8 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u8).write_unaligned(x[j] as u8);
	}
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
#[inline]
unsafe fn ldj_u16(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 2] {
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (at(j) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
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
#[inline]
unsafe fn ldj_u32(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 2] {
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (at(j) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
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
#[inline]
unsafe fn stj_u64(k: [uint32x4_t; 2], v: [uint32x4_t; 4], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words4(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..8 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u64).write_unaligned((x[8 + j] as u64) << 32 | x[j] as u64);
	}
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
#[inline(always)]
unsafe fn bsl_w(k: [uint32x4_t; 2], a: [uint32x4_t; 4], b: [uint32x4_t; 4]) -> [uint32x4_t; 4] {
	core::array::from_fn(|r| vbslq_u32(k[r % 2], a[r], b[r]))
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
	let mut x9 = [vdupq_n_u32(0); 2];
	let mut x10 = [vdupq_n_u32(0); 4];
	let mut x11 = [vdupq_n_u32(0); 2];
	let mut x12 = [vdupq_n_u32(0); 2];
	let mut x14 = [vdupq_n_u32(0); 2];
	let mut x15: u32 = 0;
	let mut x16 = [vdupq_n_u32(0); 2];
	let mut x13_0 = [vdupq_n_u32(0); 2];
	let mut x13_4 = [vdupq_n_u32(0); 2];
	let mut x13_8 = [vdupq_n_u32(0); 2];
	let mut x13_12 = [vdupq_n_u32(0); 2];
	let mut x13_16 = [vdupq_n_u32(0); 2];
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
		let t18: [uint32x4_t; 4] = [t16[0], t16[1], t17[0], t17[1]];
		x10 = t18;
		let t19 = b2_ssl_p(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u32, x10);
		x11 = t19;
		let t20 = b3_r3nl_p(l, lid0, live, arg3, gid0.wrapping_mul(16u32), 16u32, x10);
		x12 = t20;
		let t21 = [vdupq_n_u32(100u32); 2];
		let t22: [uint32x4_t; 2] = [vmulq_u32(x11[0], t21[0]), vmulq_u32(x11[1], t21[1])];
		let t23: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(16u32))];
		let t24: [uint32x4_t; 2] = [vsubq_u32(x12[0], t23[0]), vsubq_u32(x12[1], t23[1])];
		let t25: [uint32x4_t; 2] = [vaddq_u32(t22[0], t24[0]), vaddq_u32(t22[1], t24[1])];
		if ((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
			let t26 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as usize);
			let t27 = (4u32) as usize;
			let mut t28w = 0u32;
			let t28 = core::hint::black_box(&raw mut t28w);
			vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t26.add(0 * t27), t28), t25[0]);
			vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t26.add(1 * t27), t28), t25[0]);
			vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t26.add(2 * t27), t28), t25[0]);
			vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t26.add(3 * t27), t28), t25[0]);
			vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t26.add(4 * t27), t28), t25[1]);
			vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t26.add(5 * t27), t28), t25[1]);
			vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t26.add(6 * t27), t28), t25[1]);
			vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t26.add(7 * t27), t28), t25[1]);
		} else {
			let t29: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
			let mut t30w = 0u32;
			let t30 = core::hint::black_box(&raw mut t30w);
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t29[0]) as usize), t30).write(vgetq_lane_u32::<0>(t25[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t29[0]) as usize), t30).write(vgetq_lane_u32::<1>(t25[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t29[0]) as usize), t30).write(vgetq_lane_u32::<2>(t25[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t29[0]) as usize), t30).write(vgetq_lane_u32::<3>(t25[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t29[1]) as usize), t30).write(vgetq_lane_u32::<0>(t25[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t29[1]) as usize), t30).write(vgetq_lane_u32::<1>(t25[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t29[1]) as usize), t30).write(vgetq_lane_u32::<2>(t25[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t29[1]) as usize), t30).write(vgetq_lane_u32::<3>(t25[1]));
		}
		let t31 = b4_l_p(l, lid0, live, x9);
		let t32: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[1].as_ptr()))];
		let t33 = vdupq_n_u32(maxv_on(&live, &t32));
		let t34: [uint32x4_t; 2] = [vbslq_u32(live[0], t32[0], t33), vbslq_u32(live[1], t32[1], t33)];
		let mut t35 = [vdupq_n_u32(0); 2];
		let t36 = minv(&t34);
		if t36 == maxv(&t34) {
			t35 = [vdupq_n_u32(((((t31.as_ptr() as *const u8) as *const u8).add(t36 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t35[0] = vsetq_lane_u32::<0>(((((t31.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t34[0]) as usize * 20) as *const u32).read_unaligned() as u32), t35[0]);
			t35[0] = vsetq_lane_u32::<1>(((((t31.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t34[0]) as usize * 20) as *const u32).read_unaligned() as u32), t35[0]);
			t35[0] = vsetq_lane_u32::<2>(((((t31.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t34[0]) as usize * 20) as *const u32).read_unaligned() as u32), t35[0]);
			t35[0] = vsetq_lane_u32::<3>(((((t31.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t34[0]) as usize * 20) as *const u32).read_unaligned() as u32), t35[0]);
			t35[1] = vsetq_lane_u32::<0>(((((t31.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t34[1]) as usize * 20) as *const u32).read_unaligned() as u32), t35[1]);
			t35[1] = vsetq_lane_u32::<1>(((((t31.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t34[1]) as usize * 20) as *const u32).read_unaligned() as u32), t35[1]);
			t35[1] = vsetq_lane_u32::<2>(((((t31.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t34[1]) as usize * 20) as *const u32).read_unaligned() as u32), t35[1]);
			t35[1] = vsetq_lane_u32::<3>(((((t31.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t34[1]) as usize * 20) as *const u32).read_unaligned() as u32), t35[1]);
		}
		x13_0 = t35;
		let t37 = vdupq_n_u32(maxv_on(&live, &t32));
		let t38: [uint32x4_t; 2] = [vbslq_u32(live[0], t32[0], t37), vbslq_u32(live[1], t32[1], t37)];
		let mut t39 = [vdupq_n_u32(0); 2];
		let t40 = minv(&t38);
		if t40 == maxv(&t38) {
			t39 = [vdupq_n_u32(((((t31.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(t40 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t39[0] = vsetq_lane_u32::<0>(((((t31.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t38[0]) as usize * 20) as *const u32).read_unaligned() as u32), t39[0]);
			t39[0] = vsetq_lane_u32::<1>(((((t31.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t38[0]) as usize * 20) as *const u32).read_unaligned() as u32), t39[0]);
			t39[0] = vsetq_lane_u32::<2>(((((t31.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t38[0]) as usize * 20) as *const u32).read_unaligned() as u32), t39[0]);
			t39[0] = vsetq_lane_u32::<3>(((((t31.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t38[0]) as usize * 20) as *const u32).read_unaligned() as u32), t39[0]);
			t39[1] = vsetq_lane_u32::<0>(((((t31.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t38[1]) as usize * 20) as *const u32).read_unaligned() as u32), t39[1]);
			t39[1] = vsetq_lane_u32::<1>(((((t31.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t38[1]) as usize * 20) as *const u32).read_unaligned() as u32), t39[1]);
			t39[1] = vsetq_lane_u32::<2>(((((t31.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t38[1]) as usize * 20) as *const u32).read_unaligned() as u32), t39[1]);
			t39[1] = vsetq_lane_u32::<3>(((((t31.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t38[1]) as usize * 20) as *const u32).read_unaligned() as u32), t39[1]);
		}
		x13_4 = t39;
		let t41 = vdupq_n_u32(maxv_on(&live, &t32));
		let t42: [uint32x4_t; 2] = [vbslq_u32(live[0], t32[0], t41), vbslq_u32(live[1], t32[1], t41)];
		let mut t43 = [vdupq_n_u32(0); 2];
		let t44 = minv(&t42);
		if t44 == maxv(&t42) {
			t43 = [vdupq_n_u32(((((t31.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(t44 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t43[0] = vsetq_lane_u32::<0>(((((t31.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t42[0]) as usize * 20) as *const u32).read_unaligned() as u32), t43[0]);
			t43[0] = vsetq_lane_u32::<1>(((((t31.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t42[0]) as usize * 20) as *const u32).read_unaligned() as u32), t43[0]);
			t43[0] = vsetq_lane_u32::<2>(((((t31.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t42[0]) as usize * 20) as *const u32).read_unaligned() as u32), t43[0]);
			t43[0] = vsetq_lane_u32::<3>(((((t31.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t42[0]) as usize * 20) as *const u32).read_unaligned() as u32), t43[0]);
			t43[1] = vsetq_lane_u32::<0>(((((t31.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t42[1]) as usize * 20) as *const u32).read_unaligned() as u32), t43[1]);
			t43[1] = vsetq_lane_u32::<1>(((((t31.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t42[1]) as usize * 20) as *const u32).read_unaligned() as u32), t43[1]);
			t43[1] = vsetq_lane_u32::<2>(((((t31.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t42[1]) as usize * 20) as *const u32).read_unaligned() as u32), t43[1]);
			t43[1] = vsetq_lane_u32::<3>(((((t31.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t42[1]) as usize * 20) as *const u32).read_unaligned() as u32), t43[1]);
		}
		x13_8 = t43;
		let t45 = vdupq_n_u32(maxv_on(&live, &t32));
		let t46: [uint32x4_t; 2] = [vbslq_u32(live[0], t32[0], t45), vbslq_u32(live[1], t32[1], t45)];
		let mut t47 = [vdupq_n_u32(0); 2];
		let t48 = minv(&t46);
		if t48 == maxv(&t46) {
			t47 = [vdupq_n_u32(((((t31.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(t48 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t47[0] = vsetq_lane_u32::<0>(((((t31.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<0>(t46[0]) as usize * 20) as *const u32).read_unaligned() as u32), t47[0]);
			t47[0] = vsetq_lane_u32::<1>(((((t31.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<1>(t46[0]) as usize * 20) as *const u32).read_unaligned() as u32), t47[0]);
			t47[0] = vsetq_lane_u32::<2>(((((t31.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<2>(t46[0]) as usize * 20) as *const u32).read_unaligned() as u32), t47[0]);
			t47[0] = vsetq_lane_u32::<3>(((((t31.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<3>(t46[0]) as usize * 20) as *const u32).read_unaligned() as u32), t47[0]);
			t47[1] = vsetq_lane_u32::<0>(((((t31.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<0>(t46[1]) as usize * 20) as *const u32).read_unaligned() as u32), t47[1]);
			t47[1] = vsetq_lane_u32::<1>(((((t31.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<1>(t46[1]) as usize * 20) as *const u32).read_unaligned() as u32), t47[1]);
			t47[1] = vsetq_lane_u32::<2>(((((t31.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<2>(t46[1]) as usize * 20) as *const u32).read_unaligned() as u32), t47[1]);
			t47[1] = vsetq_lane_u32::<3>(((((t31.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<3>(t46[1]) as usize * 20) as *const u32).read_unaligned() as u32), t47[1]);
		}
		x13_12 = t47;
		let t49 = vdupq_n_u32(maxv_on(&live, &t32));
		let t50: [uint32x4_t; 2] = [vbslq_u32(live[0], t32[0], t49), vbslq_u32(live[1], t32[1], t49)];
		let mut t51 = [vdupq_n_u32(0); 2];
		let t52 = minv(&t50);
		if t52 == maxv(&t50) {
			t51 = [vdupq_n_u32(((((t31.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(t52 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t51[0] = vsetq_lane_u32::<0>(((((t31.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<0>(t50[0]) as usize * 20) as *const u32).read_unaligned() as u32), t51[0]);
			t51[0] = vsetq_lane_u32::<1>(((((t31.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<1>(t50[0]) as usize * 20) as *const u32).read_unaligned() as u32), t51[0]);
			t51[0] = vsetq_lane_u32::<2>(((((t31.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<2>(t50[0]) as usize * 20) as *const u32).read_unaligned() as u32), t51[0]);
			t51[0] = vsetq_lane_u32::<3>(((((t31.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<3>(t50[0]) as usize * 20) as *const u32).read_unaligned() as u32), t51[0]);
			t51[1] = vsetq_lane_u32::<0>(((((t31.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<0>(t50[1]) as usize * 20) as *const u32).read_unaligned() as u32), t51[1]);
			t51[1] = vsetq_lane_u32::<1>(((((t31.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<1>(t50[1]) as usize * 20) as *const u32).read_unaligned() as u32), t51[1]);
			t51[1] = vsetq_lane_u32::<2>(((((t31.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<2>(t50[1]) as usize * 20) as *const u32).read_unaligned() as u32), t51[1]);
			t51[1] = vsetq_lane_u32::<3>(((((t31.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<3>(t50[1]) as usize * 20) as *const u32).read_unaligned() as u32), t51[1]);
		}
		x13_16 = t51;
		let t53: [uint32x4_t; 2] = [vsubq_u32(x13_4[0], x13_0[0]), vsubq_u32(x13_4[1], x13_0[1])];
		let t54 = [vdupq_n_u32(2u32); 2];
		let t55: [uint32x4_t; 2] = [vmulq_u32(t54[0], t53[0]), vmulq_u32(t54[1], t53[1])];
		let t56: [uint32x4_t; 2] = [vaddq_u32(x13_12[0], t55[0]), vaddq_u32(x13_12[1], t55[1])];
		let t57 = [vdupq_n_u32(16u32); 2];
		let t58: [uint32x4_t; 2] = [vmulq_u32(t57[0], x13_8[0]), vmulq_u32(t57[1], x13_8[1])];
		let t59: [uint32x4_t; 2] = [vaddq_u32(t56[0], t58[0]), vaddq_u32(t56[1], t58[1])];
		let t60 = [vdupq_n_u32(64u32); 2];
		let t61: [uint32x4_t; 2] = [vmulq_u32(t60[0], x13_16[0]), vmulq_u32(t60[1], x13_16[1])];
		let t62: [uint32x4_t; 2] = [vaddq_u32(t59[0], t61[0]), vaddq_u32(t59[1], t61[1])];
		if ((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
			let t63 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as usize);
			let t64 = (4u32) as usize;
			let mut t65w = 0u32;
			let t65 = core::hint::black_box(&raw mut t65w);
			vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t63.add(0 * t64), t65), t62[0]);
			vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t63.add(1 * t64), t65), t62[0]);
			vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t63.add(2 * t64), t65), t62[0]);
			vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t63.add(3 * t64), t65), t62[0]);
			vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t63.add(4 * t64), t65), t62[1]);
			vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t63.add(5 * t64), t65), t62[1]);
			vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t63.add(6 * t64), t65), t62[1]);
			vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t63.add(7 * t64), t65), t62[1]);
		} else {
			let t66: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
			let mut t67w = 0u32;
			let t67 = core::hint::black_box(&raw mut t67w);
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t66[0]) as usize), t67).write(vgetq_lane_u32::<0>(t62[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t66[0]) as usize), t67).write(vgetq_lane_u32::<1>(t62[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t66[0]) as usize), t67).write(vgetq_lane_u32::<2>(t62[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t66[0]) as usize), t67).write(vgetq_lane_u32::<3>(t62[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t66[1]) as usize), t67).write(vgetq_lane_u32::<0>(t62[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t66[1]) as usize), t67).write(vgetq_lane_u32::<1>(t62[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t66[1]) as usize), t67).write(vgetq_lane_u32::<2>(t62[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t66[1]) as usize), t67).write(vgetq_lane_u32::<3>(t62[1]));
		}
		let t68: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[1].as_ptr()))];
		let t69: [uint32x4_t; 2] = [vsubq_u32(t0[0], t68[0]), vsubq_u32(t0[1], t68[1])];
		x14 = t69;
		let t70 = b5_ssil_p(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u32, x7, x9);
		x15 = t70;
		let t71: [uint32x4_t; 2] = [vmulq_u32(t57[0], x14[0]), vmulq_u32(t57[1], x14[1])];
		let t72 = [vdupq_n_u32(10u32); 2];
		let t73: [uint32x4_t; 2] = [vaddq_u32(t71[0], t72[0]), vaddq_u32(t71[1], t72[1])];
		let t74 = b6_r3lil_p(l, lid0, live, arg3, t73, x7, x9);
		x15 = (x15).wrapping_add(t74);
		let t75 = [vdupq_n_u32(((-2i32) as u32)); 2];
		x16 = t75;
		let t76 = [vdupq_n_u32(0u32); 2];
		let t77: [uint32x4_t; 2] = [vceqq_u32(t68[0], t76[0]), vceqq_u32(t68[1], t76[1])];
		let t78: [uint32x4_t; 2] = [vandq_u32(live[0], t77[0]), vandq_u32(live[1], t77[1])];
		{
			let t79 = b7_o2ss_p(l, lid0, t78, arg2.wrapping_add((((((2u32).wrapping_mul(a1)).wrapping_mul(x8)) as u64)).wrapping_mul(4u64) as usize), a1, (((5u32).wrapping_mul(x8)).wrapping_add(3u32)).checked_rem(a1).unwrap_or(0));
			x16 = [vbslq_u32(t78[0], t79[0], x16[0]), vbslq_u32(t78[1], t79[1], x16[1])];
		}
		let t80 = [vdupq_n_u32(x15); 2];
		let t81: [uint32x4_t; 2] = [vaddq_u32(x16[0], t80[0]), vaddq_u32(x16[1], t80[1])];
		if ((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
			let t82 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as usize);
			let t83 = (4u32) as usize;
			let mut t84w = 0u32;
			let t84 = core::hint::black_box(&raw mut t84w);
			vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t82.add(0 * t83), t84), t81[0]);
			vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t82.add(1 * t83), t84), t81[0]);
			vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t82.add(2 * t83), t84), t81[0]);
			vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t82.add(3 * t83), t84), t81[0]);
			vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t82.add(4 * t83), t84), t81[1]);
			vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t82.add(5 * t83), t84), t81[1]);
			vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t82.add(6 * t83), t84), t81[1]);
			vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t82.add(7 * t83), t84), t81[1]);
		} else {
			let t85: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
			let mut t86w = 0u32;
			let t86 = core::hint::black_box(&raw mut t86w);
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t85[0]) as usize), t86).write(vgetq_lane_u32::<0>(t81[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t85[0]) as usize), t86).write(vgetq_lane_u32::<1>(t81[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t85[0]) as usize), t86).write(vgetq_lane_u32::<2>(t81[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t85[0]) as usize), t86).write(vgetq_lane_u32::<3>(t81[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t85[1]) as usize), t86).write(vgetq_lane_u32::<0>(t81[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t85[1]) as usize), t86).write(vgetq_lane_u32::<1>(t81[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t85[1]) as usize), t86).write(vgetq_lane_u32::<2>(t81[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t85[1]) as usize), t86).write(vgetq_lane_u32::<3>(t81[1]));
		}
	}
}

/// `exits_lanes_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgis_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32, x8: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
    let a1: u32 = (x5.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	let mut x9 = [vdupq_n_u32(0); 2];
	let mut x10 = [vdupq_n_u32(0); 4];
	let mut x11 = [vdupq_n_u32(0); 2];
	let mut x12 = [vdupq_n_u32(0); 2];
	let mut x14 = [vdupq_n_u32(0); 2];
	let mut x15: u32 = 0;
	let mut x16 = [vdupq_n_u32(0); 2];
	let mut x13_0 = [vdupq_n_u32(0); 2];
	let mut x13_4 = [vdupq_n_u32(0); 2];
	let mut x13_8 = [vdupq_n_u32(0); 2];
	let mut x13_12 = [vdupq_n_u32(0); 2];
	let mut x13_16 = [vdupq_n_u32(0); 2];
	let mut live = [vdupq_n_u32(u32::MAX); 2];
	if ((gid0) as u64 + 7) < ((a0) as u64) {
		let t0 = (arg0 as *const u32).add((gid0) as usize);
		let t1: [uint32x4_t; 2] = [vld1q_u32(t0.add(0)), vld1q_u32(t0.add(4))];
		x9 = t1;
		let t2 = b1_r1sl_f(l, lid0, arg1, a1, x9);
		if ((gid0.wrapping_mul(4u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
			let t3 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32)) as usize);
			let t4 = (4u32) as usize;
			vst1q_lane_u32::<0>(t3.add(0 * t4), t2[0]);
			vst1q_lane_u32::<1>(t3.add(1 * t4), t2[0]);
			vst1q_lane_u32::<2>(t3.add(2 * t4), t2[0]);
			vst1q_lane_u32::<3>(t3.add(3 * t4), t2[0]);
			vst1q_lane_u32::<0>(t3.add(4 * t4), t2[1]);
			vst1q_lane_u32::<1>(t3.add(5 * t4), t2[1]);
			vst1q_lane_u32::<2>(t3.add(6 * t4), t2[1]);
			vst1q_lane_u32::<3>(t3.add(7 * t4), t2[1]);
		} else {
			let t5: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
			(arg4 as *mut u32).add(vgetq_lane_u32::<0>(t5[0]) as usize).write(vgetq_lane_u32::<0>(t2[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<1>(t5[0]) as usize).write(vgetq_lane_u32::<1>(t2[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<2>(t5[0]) as usize).write(vgetq_lane_u32::<2>(t2[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<3>(t5[0]) as usize).write(vgetq_lane_u32::<3>(t2[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<0>(t5[1]) as usize).write(vgetq_lane_u32::<0>(t2[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<1>(t5[1]) as usize).write(vgetq_lane_u32::<1>(t2[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<2>(t5[1]) as usize).write(vgetq_lane_u32::<2>(t2[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<3>(t5[1]) as usize).write(vgetq_lane_u32::<3>(t2[1]));
		}
		let t6: [uint32x4_t; 2] = [vmulq_u32(x9[0], vdupq_n_u32(977)), vmulq_u32(x9[1], vdupq_n_u32(977))];
		let t7: [uint32x4_t; 2] = [vmulhiq_u32(x9[0], vdupq_n_u32(977)), vmulhiq_u32(x9[1], vdupq_n_u32(977))];
		let t8: [uint32x4_t; 4] = [t6[0], t6[1], t7[0], t7[1]];
		x10 = t8;
		let t9 = b2_ssl_f(l, lid0, ((0u64) as u64 as usize as *const u8), 0u32, x10);
		x11 = t9;
		let t10 = b3_r3nl_f(l, lid0, arg3, gid0.wrapping_mul(16u32), 16u32, x10);
		x12 = t10;
		let t11 = [vdupq_n_u32(100u32); 2];
		let t12: [uint32x4_t; 2] = [vmulq_u32(x11[0], t11[0]), vmulq_u32(x11[1], t11[1])];
		let t13: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(16u32))];
		let t14: [uint32x4_t; 2] = [vsubq_u32(x12[0], t13[0]), vsubq_u32(x12[1], t13[1])];
		let t15: [uint32x4_t; 2] = [vaddq_u32(t12[0], t14[0]), vaddq_u32(t12[1], t14[1])];
		if ((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
			let t16 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as usize);
			let t17 = (4u32) as usize;
			vst1q_lane_u32::<0>(t16.add(0 * t17), t15[0]);
			vst1q_lane_u32::<1>(t16.add(1 * t17), t15[0]);
			vst1q_lane_u32::<2>(t16.add(2 * t17), t15[0]);
			vst1q_lane_u32::<3>(t16.add(3 * t17), t15[0]);
			vst1q_lane_u32::<0>(t16.add(4 * t17), t15[1]);
			vst1q_lane_u32::<1>(t16.add(5 * t17), t15[1]);
			vst1q_lane_u32::<2>(t16.add(6 * t17), t15[1]);
			vst1q_lane_u32::<3>(t16.add(7 * t17), t15[1]);
		} else {
			let t18: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
			(arg4 as *mut u32).add(vgetq_lane_u32::<0>(t18[0]) as usize).write(vgetq_lane_u32::<0>(t15[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<1>(t18[0]) as usize).write(vgetq_lane_u32::<1>(t15[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<2>(t18[0]) as usize).write(vgetq_lane_u32::<2>(t15[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<3>(t18[0]) as usize).write(vgetq_lane_u32::<3>(t15[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<0>(t18[1]) as usize).write(vgetq_lane_u32::<0>(t15[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<1>(t18[1]) as usize).write(vgetq_lane_u32::<1>(t15[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<2>(t18[1]) as usize).write(vgetq_lane_u32::<2>(t15[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<3>(t18[1]) as usize).write(vgetq_lane_u32::<3>(t15[1]));
		}
		let t19 = b4_l_f(l, lid0, x9);
		let t20: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[1].as_ptr()))];
		let mut t21 = [vdupq_n_u32(0); 2];
		let t22 = minv(&t20);
		if t22 == maxv(&t20) {
			t21 = [vdupq_n_u32(((((t19.as_ptr() as *const u8) as *const u8).add(t22 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t21[0] = vsetq_lane_u32::<0>(((((t19.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t21[0]);
			t21[0] = vsetq_lane_u32::<1>(((((t19.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t21[0]);
			t21[0] = vsetq_lane_u32::<2>(((((t19.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t21[0]);
			t21[0] = vsetq_lane_u32::<3>(((((t19.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t21[0]);
			t21[1] = vsetq_lane_u32::<0>(((((t19.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t21[1]);
			t21[1] = vsetq_lane_u32::<1>(((((t19.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t21[1]);
			t21[1] = vsetq_lane_u32::<2>(((((t19.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t21[1]);
			t21[1] = vsetq_lane_u32::<3>(((((t19.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t21[1]);
		}
		x13_0 = t21;
		let mut t23 = [vdupq_n_u32(0); 2];
		let t24 = minv(&t20);
		if t24 == maxv(&t20) {
			t23 = [vdupq_n_u32(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(t24 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t23[0] = vsetq_lane_u32::<0>(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t23[0]);
			t23[0] = vsetq_lane_u32::<1>(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t23[0]);
			t23[0] = vsetq_lane_u32::<2>(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t23[0]);
			t23[0] = vsetq_lane_u32::<3>(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t23[0]);
			t23[1] = vsetq_lane_u32::<0>(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t23[1]);
			t23[1] = vsetq_lane_u32::<1>(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t23[1]);
			t23[1] = vsetq_lane_u32::<2>(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t23[1]);
			t23[1] = vsetq_lane_u32::<3>(((((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t23[1]);
		}
		x13_4 = t23;
		let mut t25 = [vdupq_n_u32(0); 2];
		let t26 = minv(&t20);
		if t26 == maxv(&t20) {
			t25 = [vdupq_n_u32(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(t26 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t25[0] = vsetq_lane_u32::<0>(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t25[0]);
			t25[0] = vsetq_lane_u32::<1>(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t25[0]);
			t25[0] = vsetq_lane_u32::<2>(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t25[0]);
			t25[0] = vsetq_lane_u32::<3>(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t25[0]);
			t25[1] = vsetq_lane_u32::<0>(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t25[1]);
			t25[1] = vsetq_lane_u32::<1>(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t25[1]);
			t25[1] = vsetq_lane_u32::<2>(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t25[1]);
			t25[1] = vsetq_lane_u32::<3>(((((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t25[1]);
		}
		x13_8 = t25;
		let mut t27 = [vdupq_n_u32(0); 2];
		let t28 = minv(&t20);
		if t28 == maxv(&t20) {
			t27 = [vdupq_n_u32(((((t19.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(t28 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t27[0] = vsetq_lane_u32::<0>(((((t19.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<0>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t27[0]);
			t27[0] = vsetq_lane_u32::<1>(((((t19.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<1>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t27[0]);
			t27[0] = vsetq_lane_u32::<2>(((((t19.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<2>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t27[0]);
			t27[0] = vsetq_lane_u32::<3>(((((t19.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<3>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t27[0]);
			t27[1] = vsetq_lane_u32::<0>(((((t19.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<0>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t27[1]);
			t27[1] = vsetq_lane_u32::<1>(((((t19.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<1>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t27[1]);
			t27[1] = vsetq_lane_u32::<2>(((((t19.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<2>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t27[1]);
			t27[1] = vsetq_lane_u32::<3>(((((t19.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<3>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t27[1]);
		}
		x13_12 = t27;
		let mut t29 = [vdupq_n_u32(0); 2];
		let t30 = minv(&t20);
		if t30 == maxv(&t20) {
			t29 = [vdupq_n_u32(((((t19.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(t30 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t29[0] = vsetq_lane_u32::<0>(((((t19.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<0>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t29[0]);
			t29[0] = vsetq_lane_u32::<1>(((((t19.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<1>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t29[0]);
			t29[0] = vsetq_lane_u32::<2>(((((t19.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<2>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t29[0]);
			t29[0] = vsetq_lane_u32::<3>(((((t19.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<3>(t20[0]) as usize * 20) as *const u32).read_unaligned() as u32), t29[0]);
			t29[1] = vsetq_lane_u32::<0>(((((t19.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<0>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t29[1]);
			t29[1] = vsetq_lane_u32::<1>(((((t19.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<1>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t29[1]);
			t29[1] = vsetq_lane_u32::<2>(((((t19.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<2>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t29[1]);
			t29[1] = vsetq_lane_u32::<3>(((((t19.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<3>(t20[1]) as usize * 20) as *const u32).read_unaligned() as u32), t29[1]);
		}
		x13_16 = t29;
		let t31: [uint32x4_t; 2] = [vsubq_u32(x13_4[0], x13_0[0]), vsubq_u32(x13_4[1], x13_0[1])];
		let t32 = [vdupq_n_u32(2u32); 2];
		let t33: [uint32x4_t; 2] = [vmulq_u32(t32[0], t31[0]), vmulq_u32(t32[1], t31[1])];
		let t34: [uint32x4_t; 2] = [vaddq_u32(x13_12[0], t33[0]), vaddq_u32(x13_12[1], t33[1])];
		let t35 = [vdupq_n_u32(16u32); 2];
		let t36: [uint32x4_t; 2] = [vmulq_u32(t35[0], x13_8[0]), vmulq_u32(t35[1], x13_8[1])];
		let t37: [uint32x4_t; 2] = [vaddq_u32(t34[0], t36[0]), vaddq_u32(t34[1], t36[1])];
		let t38 = [vdupq_n_u32(64u32); 2];
		let t39: [uint32x4_t; 2] = [vmulq_u32(t38[0], x13_16[0]), vmulq_u32(t38[1], x13_16[1])];
		let t40: [uint32x4_t; 2] = [vaddq_u32(t37[0], t39[0]), vaddq_u32(t37[1], t39[1])];
		if ((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
			let t41 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as usize);
			let t42 = (4u32) as usize;
			vst1q_lane_u32::<0>(t41.add(0 * t42), t40[0]);
			vst1q_lane_u32::<1>(t41.add(1 * t42), t40[0]);
			vst1q_lane_u32::<2>(t41.add(2 * t42), t40[0]);
			vst1q_lane_u32::<3>(t41.add(3 * t42), t40[0]);
			vst1q_lane_u32::<0>(t41.add(4 * t42), t40[1]);
			vst1q_lane_u32::<1>(t41.add(5 * t42), t40[1]);
			vst1q_lane_u32::<2>(t41.add(6 * t42), t40[1]);
			vst1q_lane_u32::<3>(t41.add(7 * t42), t40[1]);
		} else {
			let t43: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
			(arg4 as *mut u32).add(vgetq_lane_u32::<0>(t43[0]) as usize).write(vgetq_lane_u32::<0>(t40[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<1>(t43[0]) as usize).write(vgetq_lane_u32::<1>(t40[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<2>(t43[0]) as usize).write(vgetq_lane_u32::<2>(t40[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<3>(t43[0]) as usize).write(vgetq_lane_u32::<3>(t40[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<0>(t43[1]) as usize).write(vgetq_lane_u32::<0>(t40[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<1>(t43[1]) as usize).write(vgetq_lane_u32::<1>(t40[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<2>(t43[1]) as usize).write(vgetq_lane_u32::<2>(t40[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<3>(t43[1]) as usize).write(vgetq_lane_u32::<3>(t40[1]));
		}
		let t44: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
		let t45: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[1].as_ptr()))];
		let t46: [uint32x4_t; 2] = [vsubq_u32(t44[0], t45[0]), vsubq_u32(t44[1], t45[1])];
		x14 = t46;
		let t47 = b5_ssil_f(l, lid0, ((0u64) as u64 as usize as *const u8), 0u32, x7, x9);
		x15 = t47;
		let t48: [uint32x4_t; 2] = [vmulq_u32(t35[0], x14[0]), vmulq_u32(t35[1], x14[1])];
		let t49 = [vdupq_n_u32(10u32); 2];
		let t50: [uint32x4_t; 2] = [vaddq_u32(t48[0], t49[0]), vaddq_u32(t48[1], t49[1])];
		let t51 = b6_r3lil_f(l, lid0, arg3, t50, x7, x9);
		x15 = (x15).wrapping_add(t51);
		let t52 = [vdupq_n_u32(((-2i32) as u32)); 2];
		x16 = t52;
		if (((x7) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x7) as u64) || ((0u32) as u64) > ((x7) as u64 + 7))) {
		} else if false {
			let t53 = b7_o2ss_f(l, lid0, arg2.wrapping_add((((((2u32).wrapping_mul(a1)).wrapping_mul(x8)) as u64)).wrapping_mul(4u64) as usize), a1, (((5u32).wrapping_mul(x8)).wrapping_add(3u32)).checked_rem(a1).unwrap_or(0));
			x16 = t53;
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t54 = [vdupq_n_u32(0u32); 2];
			let t55: [uint32x4_t; 2] = [vceqq_u32(t45[0], t54[0]), vceqq_u32(t45[1], t54[1])];
			let t56: [uint32x4_t; 2] = [vandq_u32(live[0], t55[0]), vandq_u32(live[1], t55[1])];
			{
				let t57 = b7_o2ss_p(l, lid0, t56, arg2.wrapping_add((((((2u32).wrapping_mul(a1)).wrapping_mul(x8)) as u64)).wrapping_mul(4u64) as usize), a1, (((5u32).wrapping_mul(x8)).wrapping_add(3u32)).checked_rem(a1).unwrap_or(0));
				x16 = [vbslq_u32(t56[0], t57[0], x16[0]), vbslq_u32(t56[1], t57[1], x16[1])];
			}
		}
		let t58 = [vdupq_n_u32(x15); 2];
		let t59: [uint32x4_t; 2] = [vaddq_u32(x16[0], t58[0]), vaddq_u32(x16[1], t58[1])];
		if ((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
			let t60 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as usize);
			let t61 = (4u32) as usize;
			vst1q_lane_u32::<0>(t60.add(0 * t61), t59[0]);
			vst1q_lane_u32::<1>(t60.add(1 * t61), t59[0]);
			vst1q_lane_u32::<2>(t60.add(2 * t61), t59[0]);
			vst1q_lane_u32::<3>(t60.add(3 * t61), t59[0]);
			vst1q_lane_u32::<0>(t60.add(4 * t61), t59[1]);
			vst1q_lane_u32::<1>(t60.add(5 * t61), t59[1]);
			vst1q_lane_u32::<2>(t60.add(6 * t61), t59[1]);
			vst1q_lane_u32::<3>(t60.add(7 * t61), t59[1]);
		} else {
			let t62: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
			(arg4 as *mut u32).add(vgetq_lane_u32::<0>(t62[0]) as usize).write(vgetq_lane_u32::<0>(t59[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<1>(t62[0]) as usize).write(vgetq_lane_u32::<1>(t59[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<2>(t62[0]) as usize).write(vgetq_lane_u32::<2>(t59[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<3>(t62[0]) as usize).write(vgetq_lane_u32::<3>(t59[0]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<0>(t62[1]) as usize).write(vgetq_lane_u32::<0>(t59[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<1>(t62[1]) as usize).write(vgetq_lane_u32::<1>(t59[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<2>(t62[1]) as usize).write(vgetq_lane_u32::<2>(t59[1]));
			(arg4 as *mut u32).add(vgetq_lane_u32::<3>(t62[1]) as usize).write(vgetq_lane_u32::<3>(t59[1]));
		}
	} else if (((gid0) as u64 + 7) <= u32::MAX as u64 && ((gid0) as u64) >= ((a0) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t63: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))];
		let t64 = [vdupq_n_u32(a0); 2];
		let t65: [uint32x4_t; 2] = [vcgeq_u32(t63[0], t64[0]), vcgeq_u32(t63[1], t64[1])];
		let t66: [uint32x4_t; 2] = [vandq_u32(live[0], t65[0]), vandq_u32(live[1], t65[1])];
		{
			live = [vbicq_u32(live[0], t66[0]), vbicq_u32(live[1], t66[1])];
		}
		if any(&live) {
			let mut t67: [uint32x4_t; 2];
			if all(&live) {
				let t68 = (arg0 as *const u32).add((gid0) as usize);
				t67 = [vld1q_u32(t68.add(0)), vld1q_u32(t68.add(4))];
			} else {
				let t69 = vdupq_n_u32(maxv_on(&live, &t63));
				let t70: [uint32x4_t; 2] = [vbslq_u32(live[0], t63[0], t69), vbslq_u32(live[1], t63[1], t69)];
				let t71 = arg0 as *const u32;
				let mut t72 = [vdupq_n_u32(0); 2];
				t72[0] = vld1q_lane_u32::<0>(t71.add(vgetq_lane_u32::<0>(t70[0]) as usize), t72[0]);
				t72[0] = vld1q_lane_u32::<1>(t71.add(vgetq_lane_u32::<1>(t70[0]) as usize), t72[0]);
				t72[0] = vld1q_lane_u32::<2>(t71.add(vgetq_lane_u32::<2>(t70[0]) as usize), t72[0]);
				t72[0] = vld1q_lane_u32::<3>(t71.add(vgetq_lane_u32::<3>(t70[0]) as usize), t72[0]);
				t72[1] = vld1q_lane_u32::<0>(t71.add(vgetq_lane_u32::<0>(t70[1]) as usize), t72[1]);
				t72[1] = vld1q_lane_u32::<1>(t71.add(vgetq_lane_u32::<1>(t70[1]) as usize), t72[1]);
				t72[1] = vld1q_lane_u32::<2>(t71.add(vgetq_lane_u32::<2>(t70[1]) as usize), t72[1]);
				t72[1] = vld1q_lane_u32::<3>(t71.add(vgetq_lane_u32::<3>(t70[1]) as usize), t72[1]);
				t67 = t72;
			}
			x9 = t67;
			let t73 = b1_r1sl_p(l, lid0, live, arg1, a1, x9);
			if ((gid0.wrapping_mul(4u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
				let t74 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32)) as usize);
				let t75 = (4u32) as usize;
				let mut t76w = 0u32;
				let t76 = core::hint::black_box(&raw mut t76w);
				vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t74.add(0 * t75), t76), t73[0]);
				vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t74.add(1 * t75), t76), t73[0]);
				vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t74.add(2 * t75), t76), t73[0]);
				vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t74.add(3 * t75), t76), t73[0]);
				vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t74.add(4 * t75), t76), t73[1]);
				vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t74.add(5 * t75), t76), t73[1]);
				vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t74.add(6 * t75), t76), t73[1]);
				vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t74.add(7 * t75), t76), t73[1]);
			} else {
				let t77: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
				let mut t78w = 0u32;
				let t78 = core::hint::black_box(&raw mut t78w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t77[0]) as usize), t78).write(vgetq_lane_u32::<0>(t73[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t77[0]) as usize), t78).write(vgetq_lane_u32::<1>(t73[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t77[0]) as usize), t78).write(vgetq_lane_u32::<2>(t73[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t77[0]) as usize), t78).write(vgetq_lane_u32::<3>(t73[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t77[1]) as usize), t78).write(vgetq_lane_u32::<0>(t73[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t77[1]) as usize), t78).write(vgetq_lane_u32::<1>(t73[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t77[1]) as usize), t78).write(vgetq_lane_u32::<2>(t73[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t77[1]) as usize), t78).write(vgetq_lane_u32::<3>(t73[1]));
			}
			let t79: [uint32x4_t; 2] = [vmulq_u32(x9[0], vdupq_n_u32(977)), vmulq_u32(x9[1], vdupq_n_u32(977))];
			let t80: [uint32x4_t; 2] = [vmulhiq_u32(x9[0], vdupq_n_u32(977)), vmulhiq_u32(x9[1], vdupq_n_u32(977))];
			let t81: [uint32x4_t; 4] = [t79[0], t79[1], t80[0], t80[1]];
			x10 = t81;
			let t82 = b2_ssl_p(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u32, x10);
			x11 = t82;
			let t83 = b3_r3nl_p(l, lid0, live, arg3, gid0.wrapping_mul(16u32), 16u32, x10);
			x12 = t83;
			let t84 = [vdupq_n_u32(100u32); 2];
			let t85: [uint32x4_t; 2] = [vmulq_u32(x11[0], t84[0]), vmulq_u32(x11[1], t84[1])];
			let t86: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(16u32))];
			let t87: [uint32x4_t; 2] = [vsubq_u32(x12[0], t86[0]), vsubq_u32(x12[1], t86[1])];
			let t88: [uint32x4_t; 2] = [vaddq_u32(t85[0], t87[0]), vaddq_u32(t85[1], t87[1])];
			if ((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
				let t89 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as usize);
				let t90 = (4u32) as usize;
				let mut t91w = 0u32;
				let t91 = core::hint::black_box(&raw mut t91w);
				vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t89.add(0 * t90), t91), t88[0]);
				vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t89.add(1 * t90), t91), t88[0]);
				vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t89.add(2 * t90), t91), t88[0]);
				vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t89.add(3 * t90), t91), t88[0]);
				vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t89.add(4 * t90), t91), t88[1]);
				vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t89.add(5 * t90), t91), t88[1]);
				vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t89.add(6 * t90), t91), t88[1]);
				vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t89.add(7 * t90), t91), t88[1]);
			} else {
				let t92: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
				let mut t93w = 0u32;
				let t93 = core::hint::black_box(&raw mut t93w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t92[0]) as usize), t93).write(vgetq_lane_u32::<0>(t88[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t92[0]) as usize), t93).write(vgetq_lane_u32::<1>(t88[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t92[0]) as usize), t93).write(vgetq_lane_u32::<2>(t88[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t92[0]) as usize), t93).write(vgetq_lane_u32::<3>(t88[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t92[1]) as usize), t93).write(vgetq_lane_u32::<0>(t88[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t92[1]) as usize), t93).write(vgetq_lane_u32::<1>(t88[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t92[1]) as usize), t93).write(vgetq_lane_u32::<2>(t88[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t92[1]) as usize), t93).write(vgetq_lane_u32::<3>(t88[1]));
			}
			let t94 = b4_l_p(l, lid0, live, x9);
			let t95: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[1].as_ptr()))];
			let t96 = vdupq_n_u32(maxv_on(&live, &t95));
			let t97: [uint32x4_t; 2] = [vbslq_u32(live[0], t95[0], t96), vbslq_u32(live[1], t95[1], t96)];
			let mut t98 = [vdupq_n_u32(0); 2];
			let t99 = minv(&t97);
			if t99 == maxv(&t97) {
				t98 = [vdupq_n_u32(((((t94.as_ptr() as *const u8) as *const u8).add(t99 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
			} else {
				t98[0] = vsetq_lane_u32::<0>(((((t94.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t97[0]) as usize * 20) as *const u32).read_unaligned() as u32), t98[0]);
				t98[0] = vsetq_lane_u32::<1>(((((t94.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t97[0]) as usize * 20) as *const u32).read_unaligned() as u32), t98[0]);
				t98[0] = vsetq_lane_u32::<2>(((((t94.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t97[0]) as usize * 20) as *const u32).read_unaligned() as u32), t98[0]);
				t98[0] = vsetq_lane_u32::<3>(((((t94.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t97[0]) as usize * 20) as *const u32).read_unaligned() as u32), t98[0]);
				t98[1] = vsetq_lane_u32::<0>(((((t94.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t97[1]) as usize * 20) as *const u32).read_unaligned() as u32), t98[1]);
				t98[1] = vsetq_lane_u32::<1>(((((t94.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t97[1]) as usize * 20) as *const u32).read_unaligned() as u32), t98[1]);
				t98[1] = vsetq_lane_u32::<2>(((((t94.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t97[1]) as usize * 20) as *const u32).read_unaligned() as u32), t98[1]);
				t98[1] = vsetq_lane_u32::<3>(((((t94.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t97[1]) as usize * 20) as *const u32).read_unaligned() as u32), t98[1]);
			}
			x13_0 = t98;
			let t100 = vdupq_n_u32(maxv_on(&live, &t95));
			let t101: [uint32x4_t; 2] = [vbslq_u32(live[0], t95[0], t100), vbslq_u32(live[1], t95[1], t100)];
			let mut t102 = [vdupq_n_u32(0); 2];
			let t103 = minv(&t101);
			if t103 == maxv(&t101) {
				t102 = [vdupq_n_u32(((((t94.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(t103 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
			} else {
				t102[0] = vsetq_lane_u32::<0>(((((t94.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t101[0]) as usize * 20) as *const u32).read_unaligned() as u32), t102[0]);
				t102[0] = vsetq_lane_u32::<1>(((((t94.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t101[0]) as usize * 20) as *const u32).read_unaligned() as u32), t102[0]);
				t102[0] = vsetq_lane_u32::<2>(((((t94.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t101[0]) as usize * 20) as *const u32).read_unaligned() as u32), t102[0]);
				t102[0] = vsetq_lane_u32::<3>(((((t94.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t101[0]) as usize * 20) as *const u32).read_unaligned() as u32), t102[0]);
				t102[1] = vsetq_lane_u32::<0>(((((t94.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t101[1]) as usize * 20) as *const u32).read_unaligned() as u32), t102[1]);
				t102[1] = vsetq_lane_u32::<1>(((((t94.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t101[1]) as usize * 20) as *const u32).read_unaligned() as u32), t102[1]);
				t102[1] = vsetq_lane_u32::<2>(((((t94.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t101[1]) as usize * 20) as *const u32).read_unaligned() as u32), t102[1]);
				t102[1] = vsetq_lane_u32::<3>(((((t94.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t101[1]) as usize * 20) as *const u32).read_unaligned() as u32), t102[1]);
			}
			x13_4 = t102;
			let t104 = vdupq_n_u32(maxv_on(&live, &t95));
			let t105: [uint32x4_t; 2] = [vbslq_u32(live[0], t95[0], t104), vbslq_u32(live[1], t95[1], t104)];
			let mut t106 = [vdupq_n_u32(0); 2];
			let t107 = minv(&t105);
			if t107 == maxv(&t105) {
				t106 = [vdupq_n_u32(((((t94.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(t107 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
			} else {
				t106[0] = vsetq_lane_u32::<0>(((((t94.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t105[0]) as usize * 20) as *const u32).read_unaligned() as u32), t106[0]);
				t106[0] = vsetq_lane_u32::<1>(((((t94.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t105[0]) as usize * 20) as *const u32).read_unaligned() as u32), t106[0]);
				t106[0] = vsetq_lane_u32::<2>(((((t94.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t105[0]) as usize * 20) as *const u32).read_unaligned() as u32), t106[0]);
				t106[0] = vsetq_lane_u32::<3>(((((t94.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t105[0]) as usize * 20) as *const u32).read_unaligned() as u32), t106[0]);
				t106[1] = vsetq_lane_u32::<0>(((((t94.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t105[1]) as usize * 20) as *const u32).read_unaligned() as u32), t106[1]);
				t106[1] = vsetq_lane_u32::<1>(((((t94.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t105[1]) as usize * 20) as *const u32).read_unaligned() as u32), t106[1]);
				t106[1] = vsetq_lane_u32::<2>(((((t94.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t105[1]) as usize * 20) as *const u32).read_unaligned() as u32), t106[1]);
				t106[1] = vsetq_lane_u32::<3>(((((t94.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t105[1]) as usize * 20) as *const u32).read_unaligned() as u32), t106[1]);
			}
			x13_8 = t106;
			let t108 = vdupq_n_u32(maxv_on(&live, &t95));
			let t109: [uint32x4_t; 2] = [vbslq_u32(live[0], t95[0], t108), vbslq_u32(live[1], t95[1], t108)];
			let mut t110 = [vdupq_n_u32(0); 2];
			let t111 = minv(&t109);
			if t111 == maxv(&t109) {
				t110 = [vdupq_n_u32(((((t94.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(t111 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
			} else {
				t110[0] = vsetq_lane_u32::<0>(((((t94.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<0>(t109[0]) as usize * 20) as *const u32).read_unaligned() as u32), t110[0]);
				t110[0] = vsetq_lane_u32::<1>(((((t94.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<1>(t109[0]) as usize * 20) as *const u32).read_unaligned() as u32), t110[0]);
				t110[0] = vsetq_lane_u32::<2>(((((t94.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<2>(t109[0]) as usize * 20) as *const u32).read_unaligned() as u32), t110[0]);
				t110[0] = vsetq_lane_u32::<3>(((((t94.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<3>(t109[0]) as usize * 20) as *const u32).read_unaligned() as u32), t110[0]);
				t110[1] = vsetq_lane_u32::<0>(((((t94.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<0>(t109[1]) as usize * 20) as *const u32).read_unaligned() as u32), t110[1]);
				t110[1] = vsetq_lane_u32::<1>(((((t94.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<1>(t109[1]) as usize * 20) as *const u32).read_unaligned() as u32), t110[1]);
				t110[1] = vsetq_lane_u32::<2>(((((t94.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<2>(t109[1]) as usize * 20) as *const u32).read_unaligned() as u32), t110[1]);
				t110[1] = vsetq_lane_u32::<3>(((((t94.as_ptr() as *const u8).wrapping_add(12) as *const u8).add(vgetq_lane_u32::<3>(t109[1]) as usize * 20) as *const u32).read_unaligned() as u32), t110[1]);
			}
			x13_12 = t110;
			let t112 = vdupq_n_u32(maxv_on(&live, &t95));
			let t113: [uint32x4_t; 2] = [vbslq_u32(live[0], t95[0], t112), vbslq_u32(live[1], t95[1], t112)];
			let mut t114 = [vdupq_n_u32(0); 2];
			let t115 = minv(&t113);
			if t115 == maxv(&t113) {
				t114 = [vdupq_n_u32(((((t94.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(t115 as usize * 20) as *const u32).read_unaligned() as u32)); 2];
			} else {
				t114[0] = vsetq_lane_u32::<0>(((((t94.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<0>(t113[0]) as usize * 20) as *const u32).read_unaligned() as u32), t114[0]);
				t114[0] = vsetq_lane_u32::<1>(((((t94.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<1>(t113[0]) as usize * 20) as *const u32).read_unaligned() as u32), t114[0]);
				t114[0] = vsetq_lane_u32::<2>(((((t94.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<2>(t113[0]) as usize * 20) as *const u32).read_unaligned() as u32), t114[0]);
				t114[0] = vsetq_lane_u32::<3>(((((t94.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<3>(t113[0]) as usize * 20) as *const u32).read_unaligned() as u32), t114[0]);
				t114[1] = vsetq_lane_u32::<0>(((((t94.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<0>(t113[1]) as usize * 20) as *const u32).read_unaligned() as u32), t114[1]);
				t114[1] = vsetq_lane_u32::<1>(((((t94.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<1>(t113[1]) as usize * 20) as *const u32).read_unaligned() as u32), t114[1]);
				t114[1] = vsetq_lane_u32::<2>(((((t94.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<2>(t113[1]) as usize * 20) as *const u32).read_unaligned() as u32), t114[1]);
				t114[1] = vsetq_lane_u32::<3>(((((t94.as_ptr() as *const u8).wrapping_add(16) as *const u8).add(vgetq_lane_u32::<3>(t113[1]) as usize * 20) as *const u32).read_unaligned() as u32), t114[1]);
			}
			x13_16 = t114;
			let t116: [uint32x4_t; 2] = [vsubq_u32(x13_4[0], x13_0[0]), vsubq_u32(x13_4[1], x13_0[1])];
			let t117 = [vdupq_n_u32(2u32); 2];
			let t118: [uint32x4_t; 2] = [vmulq_u32(t117[0], t116[0]), vmulq_u32(t117[1], t116[1])];
			let t119: [uint32x4_t; 2] = [vaddq_u32(x13_12[0], t118[0]), vaddq_u32(x13_12[1], t118[1])];
			let t120 = [vdupq_n_u32(16u32); 2];
			let t121: [uint32x4_t; 2] = [vmulq_u32(t120[0], x13_8[0]), vmulq_u32(t120[1], x13_8[1])];
			let t122: [uint32x4_t; 2] = [vaddq_u32(t119[0], t121[0]), vaddq_u32(t119[1], t121[1])];
			let t123 = [vdupq_n_u32(64u32); 2];
			let t124: [uint32x4_t; 2] = [vmulq_u32(t123[0], x13_16[0]), vmulq_u32(t123[1], x13_16[1])];
			let t125: [uint32x4_t; 2] = [vaddq_u32(t122[0], t124[0]), vaddq_u32(t122[1], t124[1])];
			if ((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
				let t126 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as usize);
				let t127 = (4u32) as usize;
				let mut t128w = 0u32;
				let t128 = core::hint::black_box(&raw mut t128w);
				vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t126.add(0 * t127), t128), t125[0]);
				vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t126.add(1 * t127), t128), t125[0]);
				vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t126.add(2 * t127), t128), t125[0]);
				vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t126.add(3 * t127), t128), t125[0]);
				vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t126.add(4 * t127), t128), t125[1]);
				vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t126.add(5 * t127), t128), t125[1]);
				vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t126.add(6 * t127), t128), t125[1]);
				vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t126.add(7 * t127), t128), t125[1]);
			} else {
				let t129: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
				let mut t130w = 0u32;
				let t130 = core::hint::black_box(&raw mut t130w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t129[0]) as usize), t130).write(vgetq_lane_u32::<0>(t125[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t129[0]) as usize), t130).write(vgetq_lane_u32::<1>(t125[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t129[0]) as usize), t130).write(vgetq_lane_u32::<2>(t125[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t129[0]) as usize), t130).write(vgetq_lane_u32::<3>(t125[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t129[1]) as usize), t130).write(vgetq_lane_u32::<0>(t125[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t129[1]) as usize), t130).write(vgetq_lane_u32::<1>(t125[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t129[1]) as usize), t130).write(vgetq_lane_u32::<2>(t125[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t129[1]) as usize), t130).write(vgetq_lane_u32::<3>(t125[1]));
			}
			let t131: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[1].as_ptr()))];
			let t132: [uint32x4_t; 2] = [vsubq_u32(t63[0], t131[0]), vsubq_u32(t63[1], t131[1])];
			x14 = t132;
			let t133 = b5_ssil_p(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u32, x7, x9);
			x15 = t133;
			let t134: [uint32x4_t; 2] = [vmulq_u32(t120[0], x14[0]), vmulq_u32(t120[1], x14[1])];
			let t135 = [vdupq_n_u32(10u32); 2];
			let t136: [uint32x4_t; 2] = [vaddq_u32(t134[0], t135[0]), vaddq_u32(t134[1], t135[1])];
			let t137 = b6_r3lil_p(l, lid0, live, arg3, t136, x7, x9);
			x15 = (x15).wrapping_add(t137);
			let t138 = [vdupq_n_u32(((-2i32) as u32)); 2];
			x16 = t138;
			let t139 = [vdupq_n_u32(0u32); 2];
			let t140: [uint32x4_t; 2] = [vceqq_u32(t131[0], t139[0]), vceqq_u32(t131[1], t139[1])];
			let t141: [uint32x4_t; 2] = [vandq_u32(live[0], t140[0]), vandq_u32(live[1], t140[1])];
			{
				let t142 = b7_o2ss_p(l, lid0, t141, arg2.wrapping_add((((((2u32).wrapping_mul(a1)).wrapping_mul(x8)) as u64)).wrapping_mul(4u64) as usize), a1, (((5u32).wrapping_mul(x8)).wrapping_add(3u32)).checked_rem(a1).unwrap_or(0));
				x16 = [vbslq_u32(t141[0], t142[0], x16[0]), vbslq_u32(t141[1], t142[1], x16[1])];
			}
			let t143 = [vdupq_n_u32(x15); 2];
			let t144: [uint32x4_t; 2] = [vaddq_u32(x16[0], t143[0]), vaddq_u32(x16[1], t143[1])];
			if ((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
				let t145 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as usize);
				let t146 = (4u32) as usize;
				let mut t147w = 0u32;
				let t147 = core::hint::black_box(&raw mut t147w);
				vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t145.add(0 * t146), t147), t144[0]);
				vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t145.add(1 * t146), t147), t144[0]);
				vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t145.add(2 * t146), t147), t144[0]);
				vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t145.add(3 * t146), t147), t144[0]);
				vst1q_lane_u32::<0>(core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t145.add(4 * t146), t147), t144[1]);
				vst1q_lane_u32::<1>(core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t145.add(5 * t146), t147), t144[1]);
				vst1q_lane_u32::<2>(core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t145.add(6 * t146), t147), t144[1]);
				vst1q_lane_u32::<3>(core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t145.add(7 * t146), t147), t144[1]);
			} else {
				let t148: [uint32x4_t; 2] = [vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32)), vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[1].as_ptr()), vdupq_n_u32(4u32))];
				let mut t149w = 0u32;
				let t149 = core::hint::black_box(&raw mut t149w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t148[0]) as usize), t149).write(vgetq_lane_u32::<0>(t144[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t148[0]) as usize), t149).write(vgetq_lane_u32::<1>(t144[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t148[0]) as usize), t149).write(vgetq_lane_u32::<2>(t144[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t148[0]) as usize), t149).write(vgetq_lane_u32::<3>(t144[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<0>(t148[1]) as usize), t149).write(vgetq_lane_u32::<0>(t144[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<1>(t148[1]) as usize), t149).write(vgetq_lane_u32::<1>(t144[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<2>(t148[1]) as usize), t149).write(vgetq_lane_u32::<2>(t144[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (arg4 as *mut u32).add(vgetq_lane_u32::<3>(t148[1]) as usize), t149).write(vgetq_lane_u32::<3>(t144[1]));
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
		let t2: u64 = 128u64;
		let t3 = [vdupq_n_u32((t2) as u32); 2];
		let t4: [uint32x4_t; 2] = [vlt64q_u32(x2[0], x2[2], t3[0], vdupq_n_u32(0)), vlt64q_u32(x2[1], x2[3], t3[1], vdupq_n_u32(0))];
		let t5: [uint32x4_t; 2] = [vmvnq_u32(t4[0]), vmvnq_u32(t4[1])];
		t1 = [vandq_u32(t1[0], t5[0]), vandq_u32(t1[1], t5[1])];
		if !(any(&t1)) { break; }
		if ((x0) != (((0u64) as u64 as usize as *const u8))) {
			let t6: u64 = 128u64;
			let t7 = [vdupq_n_u32((t6) as u32); 2];
			let t8: [uint32x4_t; 4] = [vorrq_u32(x2[0], t7[0]), vorrq_u32(x2[1], t7[1]), x2[2], x2[3]];
			let t9: [uint32x4_t; 2] = [t8[0], t8[1]];
			let t10: [uint32x4_t; 2] = [vandq_u32(t9[0], vdupq_n_u32(255)), vandq_u32(t9[1], vdupq_n_u32(255))];
			let mut t11w = 0u64;
			let t11 = core::hint::black_box(&raw mut t11w) as *mut u8;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(t1[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[0]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<0>(t10[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(t1[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[0]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<1>(t10[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(t1[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[0]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<2>(t10[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(t1[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[0]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<3>(t10[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(t1[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[1]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<0>(t10[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(t1[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[1]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<1>(t10[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(t1[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[1]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<2>(t10[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(t1[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[1]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<3>(t10[1]) as u8));
		}
		let t12 = x1_w;
		x1_w = [vsubq_u32(x1_w[0], t1[0]), vsubq_u32(x1_w[1], t1[1])];
		let t13: [uint32x4_t; 2] = [vandq_u32(t1[0], live[0]), vandq_u32(t1[1], live[1])];
		let t14: [uint32x4_t; 4] = [vorrq_u32(vshrq_n_u32::<7>(x2[0]), vshlq_n_u32::<25>(x2[2])), vorrq_u32(vshrq_n_u32::<7>(x2[1]), vshlq_n_u32::<25>(x2[3])), vshrq_n_u32::<7>(x2[2]), vshrq_n_u32::<7>(x2[3])];
		x2 = [vbslq_u32(t13[0], t14[0], x2[0]), vbslq_u32(t13[1], t14[1], x2[1]), vbslq_u32(t13[0], t14[2], x2[2]), vbslq_u32(t13[1], t14[3], x2[3])];
	}
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t15: [uint32x4_t; 2] = [x2[0], x2[1]];
		let t16: [uint32x4_t; 2] = [vandq_u32(t15[0], vdupq_n_u32(255)), vandq_u32(t15[1], vdupq_n_u32(255))];
		let mut t17w = 0u64;
		let t17 = core::hint::black_box(&raw mut t17w) as *mut u8;
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[0]) as usize * 1) as *mut u8), t17).write_unaligned((vgetq_lane_u32::<0>(t16[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[0]) as usize * 1) as *mut u8), t17).write_unaligned((vgetq_lane_u32::<1>(t16[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[0]) as usize * 1) as *mut u8), t17).write_unaligned((vgetq_lane_u32::<2>(t16[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[0]) as usize * 1) as *mut u8), t17).write_unaligned((vgetq_lane_u32::<3>(t16[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[1]) as usize * 1) as *mut u8), t17).write_unaligned((vgetq_lane_u32::<0>(t16[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[1]) as usize * 1) as *mut u8), t17).write_unaligned((vgetq_lane_u32::<1>(t16[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[1]) as usize * 1) as *mut u8), t17).write_unaligned((vgetq_lane_u32::<2>(t16[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[1]) as usize * 1) as *mut u8), t17).write_unaligned((vgetq_lane_u32::<3>(t16[1]) as u8));
	}
	let t18 = [vdupq_n_u32(1u32); 2];
	let t19: [uint32x4_t; 2] = [vaddq_u32(x1_w[0], t18[0]), vaddq_u32(x1_w[1], t18[1])];
	res = t19;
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
		let t2: u64 = 128u64;
		let t3 = [vdupq_n_u32((t2) as u32); 2];
		let t4: [uint32x4_t; 2] = [vlt64q_u32(x2[0], x2[2], t3[0], vdupq_n_u32(0)), vlt64q_u32(x2[1], x2[3], t3[1], vdupq_n_u32(0))];
		let t5: [uint32x4_t; 2] = [vmvnq_u32(t4[0]), vmvnq_u32(t4[1])];
		t1 = [vandq_u32(t1[0], t5[0]), vandq_u32(t1[1], t5[1])];
		if !(any(&t1)) { break; }
		if ((x0) != (((0u64) as u64 as usize as *const u8))) {
			let t6: u64 = 128u64;
			let t7 = [vdupq_n_u32((t6) as u32); 2];
			let t8: [uint32x4_t; 4] = [vorrq_u32(x2[0], t7[0]), vorrq_u32(x2[1], t7[1]), x2[2], x2[3]];
			let t9: [uint32x4_t; 2] = [t8[0], t8[1]];
			let t10: [uint32x4_t; 2] = [vandq_u32(t9[0], vdupq_n_u32(255)), vandq_u32(t9[1], vdupq_n_u32(255))];
			let mut t11w = 0u64;
			let t11 = core::hint::black_box(&raw mut t11w) as *mut u8;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(t1[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[0]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<0>(t10[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(t1[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[0]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<1>(t10[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(t1[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[0]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<2>(t10[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(t1[0]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[0]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<3>(t10[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(t1[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[1]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<0>(t10[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(t1[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[1]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<1>(t10[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(t1[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[1]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<2>(t10[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(t1[1]) != 0, ((x0 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[1]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<3>(t10[1]) as u8));
		}
		let t12 = x1_w;
		x1_w = [vsubq_u32(x1_w[0], t1[0]), vsubq_u32(x1_w[1], t1[1])];
		let t13: [uint32x4_t; 2] = [vandq_u32(t1[0], live[0]), vandq_u32(t1[1], live[1])];
		let t14: [uint32x4_t; 4] = [vorrq_u32(vshrq_n_u32::<7>(x2[0]), vshlq_n_u32::<25>(x2[2])), vorrq_u32(vshrq_n_u32::<7>(x2[1]), vshlq_n_u32::<25>(x2[3])), vshrq_n_u32::<7>(x2[2]), vshrq_n_u32::<7>(x2[3])];
		x2 = [vbslq_u32(t13[0], t14[0], x2[0]), vbslq_u32(t13[1], t14[1], x2[1]), vbslq_u32(t13[0], t14[2], x2[2]), vbslq_u32(t13[1], t14[3], x2[3])];
	}
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t15: [uint32x4_t; 2] = [x2[0], x2[1]];
		let t16: [uint32x4_t; 2] = [vandq_u32(t15[0], vdupq_n_u32(255)), vandq_u32(t15[1], vdupq_n_u32(255))];
		let mut t17w = 0u64;
		let t17 = core::hint::black_box(&raw mut t17w) as *mut u8;
		((x0 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[0]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<0>(t16[0]) as u8));
		((x0 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[0]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<1>(t16[0]) as u8));
		((x0 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[0]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<2>(t16[0]) as u8));
		((x0 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[0]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<3>(t16[0]) as u8));
		((x0 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[1]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<0>(t16[1]) as u8));
		((x0 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[1]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<1>(t16[1]) as u8));
		((x0 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[1]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<2>(t16[1]) as u8));
		((x0 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[1]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<3>(t16[1]) as u8));
	}
	let t18 = [vdupq_n_u32(1u32); 2];
	let t19: [uint32x4_t; 2] = [vaddq_u32(x1_w[0], t18[0]), vaddq_u32(x1_w[1], t18[1])];
	res = t19;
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
		let t2: u64 = 128u64;
		let t3 = [vdupq_n_u32((t2) as u32); 2];
		let t4: [uint32x4_t; 2] = [vlt64q_u32(x2[0], x2[2], t3[0], vdupq_n_u32(0)), vlt64q_u32(x2[1], x2[3], t3[1], vdupq_n_u32(0))];
		let t5: [uint32x4_t; 2] = [vmvnq_u32(t4[0]), vmvnq_u32(t4[1])];
		t1 = [vandq_u32(t1[0], t5[0]), vandq_u32(t1[1], t5[1])];
		if !(any(&t1)) { break; }
		if ((arg3) != (((0u64) as u64 as usize as *const u8))) {
			let t6: u64 = 128u64;
			let t7 = [vdupq_n_u32((t6) as u32); 2];
			let t8: [uint32x4_t; 4] = [vorrq_u32(x2[0], t7[0]), vorrq_u32(x2[1], t7[1]), x2[2], x2[3]];
			let t9: [uint32x4_t; 2] = [t8[0], t8[1]];
			let t10: [uint32x4_t; 2] = [vandq_u32(t9[0], vdupq_n_u32(255)), vandq_u32(t9[1], vdupq_n_u32(255))];
			let mut t11w = 0u64;
			let t11 = core::hint::black_box(&raw mut t11w) as *mut u8;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(t1[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[0]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<0>(t10[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(t1[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[0]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<1>(t10[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(t1[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[0]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<2>(t10[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(t1[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[0]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<3>(t10[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(t1[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[1]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<0>(t10[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(t1[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[1]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<1>(t10[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(t1[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[1]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<2>(t10[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(t1[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[1]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<3>(t10[1]) as u8));
		}
		let t12 = x1_w;
		x1_w = [vsubq_u32(x1_w[0], t1[0]), vsubq_u32(x1_w[1], t1[1])];
		let t13: [uint32x4_t; 2] = [vandq_u32(t1[0], live[0]), vandq_u32(t1[1], live[1])];
		let t14: [uint32x4_t; 4] = [vorrq_u32(vshrq_n_u32::<7>(x2[0]), vshlq_n_u32::<25>(x2[2])), vorrq_u32(vshrq_n_u32::<7>(x2[1]), vshlq_n_u32::<25>(x2[3])), vshrq_n_u32::<7>(x2[2]), vshrq_n_u32::<7>(x2[3])];
		x2 = [vbslq_u32(t13[0], t14[0], x2[0]), vbslq_u32(t13[1], t14[1], x2[1]), vbslq_u32(t13[0], t14[2], x2[2]), vbslq_u32(t13[1], t14[3], x2[3])];
	}
	if ((arg3) != (((0u64) as u64 as usize as *const u8))) {
		let t15: [uint32x4_t; 2] = [x2[0], x2[1]];
		let t16: [uint32x4_t; 2] = [vandq_u32(t15[0], vdupq_n_u32(255)), vandq_u32(t15[1], vdupq_n_u32(255))];
		let mut t17w = 0u64;
		let t17 = core::hint::black_box(&raw mut t17w) as *mut u8;
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[0]) as usize * 1) as *mut u8), t17).write_unaligned((vgetq_lane_u32::<0>(t16[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[0]) as usize * 1) as *mut u8), t17).write_unaligned((vgetq_lane_u32::<1>(t16[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[0]) as usize * 1) as *mut u8), t17).write_unaligned((vgetq_lane_u32::<2>(t16[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[0]) as usize * 1) as *mut u8), t17).write_unaligned((vgetq_lane_u32::<3>(t16[0]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[1]) as usize * 1) as *mut u8), t17).write_unaligned((vgetq_lane_u32::<0>(t16[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[1]) as usize * 1) as *mut u8), t17).write_unaligned((vgetq_lane_u32::<1>(t16[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[1]) as usize * 1) as *mut u8), t17).write_unaligned((vgetq_lane_u32::<2>(t16[1]) as u8));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[1]) as usize * 1) as *mut u8), t17).write_unaligned((vgetq_lane_u32::<3>(t16[1]) as u8));
	}
	let t18 = [vdupq_n_u32(1u32); 2];
	let t19: [uint32x4_t; 2] = [vaddq_u32(x1_w[0], t18[0]), vaddq_u32(x1_w[1], t18[1])];
	res = t19;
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
		let t2: u64 = 128u64;
		let t3 = [vdupq_n_u32((t2) as u32); 2];
		let t4: [uint32x4_t; 2] = [vlt64q_u32(x2[0], x2[2], t3[0], vdupq_n_u32(0)), vlt64q_u32(x2[1], x2[3], t3[1], vdupq_n_u32(0))];
		let t5: [uint32x4_t; 2] = [vmvnq_u32(t4[0]), vmvnq_u32(t4[1])];
		t1 = [vandq_u32(t1[0], t5[0]), vandq_u32(t1[1], t5[1])];
		if !(any(&t1)) { break; }
		if ((arg3) != (((0u64) as u64 as usize as *const u8))) {
			let t6: u64 = 128u64;
			let t7 = [vdupq_n_u32((t6) as u32); 2];
			let t8: [uint32x4_t; 4] = [vorrq_u32(x2[0], t7[0]), vorrq_u32(x2[1], t7[1]), x2[2], x2[3]];
			let t9: [uint32x4_t; 2] = [t8[0], t8[1]];
			let t10: [uint32x4_t; 2] = [vandq_u32(t9[0], vdupq_n_u32(255)), vandq_u32(t9[1], vdupq_n_u32(255))];
			let mut t11w = 0u64;
			let t11 = core::hint::black_box(&raw mut t11w) as *mut u8;
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(t1[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[0]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<0>(t10[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(t1[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[0]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<1>(t10[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(t1[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[0]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<2>(t10[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(t1[0]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[0]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<3>(t10[0]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(t1[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[1]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<0>(t10[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(t1[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[1]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<1>(t10[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(t1[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[1]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<2>(t10[1]) as u8));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(t1[1]) != 0, ((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[1]) as usize * 1) as *mut u8), t11).write_unaligned((vgetq_lane_u32::<3>(t10[1]) as u8));
		}
		let t12 = x1_w;
		x1_w = [vsubq_u32(x1_w[0], t1[0]), vsubq_u32(x1_w[1], t1[1])];
		let t13: [uint32x4_t; 2] = [vandq_u32(t1[0], live[0]), vandq_u32(t1[1], live[1])];
		let t14: [uint32x4_t; 4] = [vorrq_u32(vshrq_n_u32::<7>(x2[0]), vshlq_n_u32::<25>(x2[2])), vorrq_u32(vshrq_n_u32::<7>(x2[1]), vshlq_n_u32::<25>(x2[3])), vshrq_n_u32::<7>(x2[2]), vshrq_n_u32::<7>(x2[3])];
		x2 = [vbslq_u32(t13[0], t14[0], x2[0]), vbslq_u32(t13[1], t14[1], x2[1]), vbslq_u32(t13[0], t14[2], x2[2]), vbslq_u32(t13[1], t14[3], x2[3])];
	}
	if ((arg3) != (((0u64) as u64 as usize as *const u8))) {
		let t15: [uint32x4_t; 2] = [x2[0], x2[1]];
		let t16: [uint32x4_t; 2] = [vandq_u32(t15[0], vdupq_n_u32(255)), vandq_u32(t15[1], vdupq_n_u32(255))];
		let mut t17w = 0u64;
		let t17 = core::hint::black_box(&raw mut t17w) as *mut u8;
		((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[0]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<0>(t16[0]) as u8));
		((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[0]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<1>(t16[0]) as u8));
		((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[0]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<2>(t16[0]) as u8));
		((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[0]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<3>(t16[0]) as u8));
		((arg3 as *mut u8).add(vgetq_lane_u32::<0>(x1_w[1]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<0>(t16[1]) as u8));
		((arg3 as *mut u8).add(vgetq_lane_u32::<1>(x1_w[1]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<1>(t16[1]) as u8));
		((arg3 as *mut u8).add(vgetq_lane_u32::<2>(x1_w[1]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<2>(t16[1]) as u8));
		((arg3 as *mut u8).add(vgetq_lane_u32::<3>(x1_w[1]) as usize * 1) as *mut u8).write_unaligned((vgetq_lane_u32::<3>(t16[1]) as u8));
	}
	let t18 = [vdupq_n_u32(1u32); 2];
	let t19: [uint32x4_t; 2] = [vaddq_u32(x1_w[0], t18[0]), vaddq_u32(x1_w[1], t18[1])];
	res = t19;
	return res;
}

/// `item`.
#[inline(always)]
unsafe fn b4_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], x0: [uint32x4_t; 2]) -> [[u8; 20]; 8] {
	let mut x1_0 = [vdupq_n_u32(0); 2];
	let mut x1_4 = [vdupq_n_u32(0); 2];
	let mut x1_8 = [vdupq_n_u32(0); 2];
	let mut x1_12 = [vdupq_n_u32(0); 2];
	let mut x1_16 = [vdupq_n_u32(0); 2];
	let mut live = k;
	let mut res: [[u8; 20]; 8] = [[0u8; 20]; 8];
	if !any(&live) { return res; }
	let t0 = [vdupq_n_u32(1u32); 2];
	x1_12 = t0;
	x1_16 = x0;
	let t1 = [vdupq_n_u32(3u32); 2];
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), x0[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_rem(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: [uint32x4_t; 2] = [vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))];
	let t4 = [vdupq_n_u32(0u32); 2];
	let t5: [uint32x4_t; 2] = [vceqq_u32(t3[0], t4[0]), vceqq_u32(t3[1], t4[1])];
	let t6: [uint32x4_t; 2] = [vandq_u32(live[0], t5[0]), vandq_u32(live[1], t5[1])];
	if any(&t6) {
		x1_12 = [vbslq_u32(t6[0], t4[0], x1_12[0]), vbslq_u32(t6[1], t4[1], x1_12[1])];
		let t7 = b8_ss_p(l, lid0, t6, 0u32, 0u32);
		let t8 = [vdupq_n_u32((t7.as_ptr() as *const u32).read_unaligned()); 2];
		x1_0 = [vbslq_u32(t6[0], t8[0], x1_0[0]), vbslq_u32(t6[1], t8[1], x1_0[1])];
		let t9 = [vdupq_n_u32((t7.as_ptr().wrapping_add(4) as *const u32).read_unaligned()); 2];
		x1_4 = [vbslq_u32(t6[0], t9[0], x1_4[0]), vbslq_u32(t6[1], t9[1], x1_4[1])];
		let t10 = [vdupq_n_u32((t7.as_ptr().wrapping_add(8) as *const u32).read_unaligned()); 2];
		x1_8 = [vbslq_u32(t6[0], t10[0], x1_8[0]), vbslq_u32(t6[1], t10[1], x1_8[1])];
		let mut t11 = [[0u8; 20]; 8];
		let t12 = words2(x1_0);
		let t13 = words2(x1_4);
		let t14 = words2(x1_8);
		let t15 = words2(x1_12);
		let t16 = words2(x1_16);
		for j in 0..8 { (t11[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t12[j]); (t11[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t13[j]); (t11[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t14[j]); (t11[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t15[j]); (t11[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t16[j]); }
		let t17 = words2(t6);
		for j in 0..8 { if t17[j] != 0 { res[j] = (((t11.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(20)) as *const [u8; 20]).read_unaligned(); } }
		live = [vbicq_u32(live[0], t6[0]), vbicq_u32(live[1], t6[1])];
	}
	if any(&live) {
		let t18 = [vdupq_n_u32(5u32); 2];
		let t19: [uint32x4_t; 2] = [vaddq_u32(x0[0], t18[0]), vaddq_u32(x0[1], t18[1])];
		let t20 = b9_ll_p(l, lid0, live, x0, t19);
		let t21: [uint32x4_t; 2] = [vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(0u32), vld1q_u32(LANE[1].as_ptr()))];
		let t22 = vdupq_n_u32(maxv_on(&live, &t21));
		let t23: [uint32x4_t; 2] = [vbslq_u32(live[0], t21[0], t22), vbslq_u32(live[1], t21[1], t22)];
		let mut t24 = [vdupq_n_u32(0); 2];
		let t25 = minv(&t23);
		if t25 == maxv(&t23) {
			t24 = [vdupq_n_u32(((((t20.as_ptr() as *const u8) as *const u8).add(t25 as usize * 12) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t24[0] = vsetq_lane_u32::<0>(((((t20.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t23[0]) as usize * 12) as *const u32).read_unaligned() as u32), t24[0]);
			t24[0] = vsetq_lane_u32::<1>(((((t20.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t23[0]) as usize * 12) as *const u32).read_unaligned() as u32), t24[0]);
			t24[0] = vsetq_lane_u32::<2>(((((t20.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t23[0]) as usize * 12) as *const u32).read_unaligned() as u32), t24[0]);
			t24[0] = vsetq_lane_u32::<3>(((((t20.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t23[0]) as usize * 12) as *const u32).read_unaligned() as u32), t24[0]);
			t24[1] = vsetq_lane_u32::<0>(((((t20.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<0>(t23[1]) as usize * 12) as *const u32).read_unaligned() as u32), t24[1]);
			t24[1] = vsetq_lane_u32::<1>(((((t20.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<1>(t23[1]) as usize * 12) as *const u32).read_unaligned() as u32), t24[1]);
			t24[1] = vsetq_lane_u32::<2>(((((t20.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<2>(t23[1]) as usize * 12) as *const u32).read_unaligned() as u32), t24[1]);
			t24[1] = vsetq_lane_u32::<3>(((((t20.as_ptr() as *const u8) as *const u8).add(vgetq_lane_u32::<3>(t23[1]) as usize * 12) as *const u32).read_unaligned() as u32), t24[1]);
		}
		x1_0 = t24;
		let t26 = vdupq_n_u32(maxv_on(&live, &t21));
		let t27: [uint32x4_t; 2] = [vbslq_u32(live[0], t21[0], t26), vbslq_u32(live[1], t21[1], t26)];
		let mut t28 = [vdupq_n_u32(0); 2];
		let t29 = minv(&t27);
		if t29 == maxv(&t27) {
			t28 = [vdupq_n_u32(((((t20.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(t29 as usize * 12) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t28[0] = vsetq_lane_u32::<0>(((((t20.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t27[0]) as usize * 12) as *const u32).read_unaligned() as u32), t28[0]);
			t28[0] = vsetq_lane_u32::<1>(((((t20.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t27[0]) as usize * 12) as *const u32).read_unaligned() as u32), t28[0]);
			t28[0] = vsetq_lane_u32::<2>(((((t20.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t27[0]) as usize * 12) as *const u32).read_unaligned() as u32), t28[0]);
			t28[0] = vsetq_lane_u32::<3>(((((t20.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t27[0]) as usize * 12) as *const u32).read_unaligned() as u32), t28[0]);
			t28[1] = vsetq_lane_u32::<0>(((((t20.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<0>(t27[1]) as usize * 12) as *const u32).read_unaligned() as u32), t28[1]);
			t28[1] = vsetq_lane_u32::<1>(((((t20.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<1>(t27[1]) as usize * 12) as *const u32).read_unaligned() as u32), t28[1]);
			t28[1] = vsetq_lane_u32::<2>(((((t20.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<2>(t27[1]) as usize * 12) as *const u32).read_unaligned() as u32), t28[1]);
			t28[1] = vsetq_lane_u32::<3>(((((t20.as_ptr() as *const u8).wrapping_add(4) as *const u8).add(vgetq_lane_u32::<3>(t27[1]) as usize * 12) as *const u32).read_unaligned() as u32), t28[1]);
		}
		x1_4 = t28;
		let t30 = vdupq_n_u32(maxv_on(&live, &t21));
		let t31: [uint32x4_t; 2] = [vbslq_u32(live[0], t21[0], t30), vbslq_u32(live[1], t21[1], t30)];
		let mut t32 = [vdupq_n_u32(0); 2];
		let t33 = minv(&t31);
		if t33 == maxv(&t31) {
			t32 = [vdupq_n_u32(((((t20.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(t33 as usize * 12) as *const u32).read_unaligned() as u32)); 2];
		} else {
			t32[0] = vsetq_lane_u32::<0>(((((t20.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t31[0]) as usize * 12) as *const u32).read_unaligned() as u32), t32[0]);
			t32[0] = vsetq_lane_u32::<1>(((((t20.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t31[0]) as usize * 12) as *const u32).read_unaligned() as u32), t32[0]);
			t32[0] = vsetq_lane_u32::<2>(((((t20.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t31[0]) as usize * 12) as *const u32).read_unaligned() as u32), t32[0]);
			t32[0] = vsetq_lane_u32::<3>(((((t20.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t31[0]) as usize * 12) as *const u32).read_unaligned() as u32), t32[0]);
			t32[1] = vsetq_lane_u32::<0>(((((t20.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<0>(t31[1]) as usize * 12) as *const u32).read_unaligned() as u32), t32[1]);
			t32[1] = vsetq_lane_u32::<1>(((((t20.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<1>(t31[1]) as usize * 12) as *const u32).read_unaligned() as u32), t32[1]);
			t32[1] = vsetq_lane_u32::<2>(((((t20.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<2>(t31[1]) as usize * 12) as *const u32).read_unaligned() as u32), t32[1]);
			t32[1] = vsetq_lane_u32::<3>(((((t20.as_ptr() as *const u8).wrapping_add(8) as *const u8).add(vgetq_lane_u32::<3>(t31[1]) as usize * 12) as *const u32).read_unaligned() as u32), t32[1]);
		}
		x1_8 = t32;
		let mut t34 = [[0u8; 20]; 8];
		let t35 = words2(x1_0);
		let t36 = words2(x1_4);
		let t37 = words2(x1_8);
		let t38 = words2(x1_12);
		let t39 = words2(x1_16);
		for j in 0..8 { (t34[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t35[j]); (t34[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t36[j]); (t34[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t37[j]); (t34[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t38[j]); (t34[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t39[j]); }
		let t40 = words2(live);
		for j in 0..8 { if t40[j] != 0 { res[j] = (((t34.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(20)) as *const [u8; 20]).read_unaligned(); } }
		live = [vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])];
	}
	res
}

/// `item`.
#[inline(always)]
unsafe fn b4_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 2]) -> [[u8; 20]; 8] {
	let mut x1_0 = [vdupq_n_u32(0); 2];
	let mut x1_4 = [vdupq_n_u32(0); 2];
	let mut x1_8 = [vdupq_n_u32(0); 2];
	let mut x1_12 = [vdupq_n_u32(0); 2];
	let mut x1_16 = [vdupq_n_u32(0); 2];
	let mut live = [vdupq_n_u32(u32::MAX); 2];
	let mut res: [[u8; 20]; 8] = [[0u8; 20]; 8];
	let t0 = [vdupq_n_u32(1u32); 2];
	x1_12 = t0;
	x1_16 = x0;
	let t1 = [vdupq_n_u32(3u32); 2];
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), x0[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_rem(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: [uint32x4_t; 2] = [vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))];
	let t4 = [vdupq_n_u32(0u32); 2];
	let t5: [uint32x4_t; 2] = [vceqq_u32(t3[0], t4[0]), vceqq_u32(t3[1], t4[1])];
	if any(&t5) {
		x1_12 = [vbslq_u32(t5[0], t4[0], x1_12[0]), vbslq_u32(t5[1], t4[1], x1_12[1])];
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
unsafe fn b7_o2ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 2], arg2_x0: *const u8, x1: u32, x2: u32) -> [uint32x4_t; 2] {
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
		if (((arg2_x0.wrapping_add(((((2u32).wrapping_mul(x3)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (x2)) {
			t2 = [vorrq_u32(t2[0], t0[0]), vorrq_u32(t2[1], t0[1])];
		}
		let t3: [uint32x4_t; 2] = [vbicq_u32(vandq_u32(t0[0], live[0]), t2[0]), vbicq_u32(vandq_u32(t0[1], live[1]), t2[1])];
		if any(&t3) {
			if (((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
				let t4 = [vdupq_n_u32(((-1i32) as u32)); 2];
				res = [vbslq_u32(t0[0], t4[0], res[0]), vbslq_u32(t0[1], t4[1], res[1])];
				live = [vbicq_u32(live[0], t0[0]), vbicq_u32(live[1], t0[1])];
			}
			let t5: [uint32x4_t; 2] = [vbicq_u32(vandq_u32(t0[0], live[0]), t2[0]), vbicq_u32(vandq_u32(t0[1], live[1]), t2[1])];
			if any(&t5) {
				if any(&t0) { (arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_sub(1u32)); }
				let t6 = [vdupq_n_u32((((((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as i32)) as u32)); 2];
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
unsafe fn b7_o2ss_f(l: &Launch, lid0: u32, arg2_x0: *const u8, x1: u32, x2: u32) -> [uint32x4_t; 2] {
	let mut x3: u32 = 0;
	let mut live = [vdupq_n_u32(u32::MAX); 2];
	let mut res = [vdupq_n_u32(0); 2];
	x3 = 0u32;
	loop {
		// Full rounds: every lane goes on.
		if !(((x3) < (x1))) { break; }
		't0: {
			if (((arg2_x0.wrapping_add(((((2u32).wrapping_mul(x3)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (x2)) {
				break 't0;
			}
			if (((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
				let t1 = [vdupq_n_u32(((-1i32) as u32)); 2];
				res = t1;
				return res;
			}
			(arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_sub(1u32));
			let t2 = [vdupq_n_u32((((((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as i32)) as u32)); 2];
			res = t2;
			return res;
		}
		let t3 = x3;
		x3 = (x3).wrapping_add(1u32);
	}
	let mut t4 = live;
	loop {
		// Lanes part: each its own rounds.
		let t5 = [vdupq_n_u32(if ((x3) < (x1)) { u32::MAX } else { 0 }); 2];
		t4 = [vandq_u32(t4[0], t5[0]), vandq_u32(t4[1], t5[1])];
		if !(any(&t4)) { break; }
		let mut t6 = [vdupq_n_u32(0); 2];
		if (((arg2_x0.wrapping_add(((((2u32).wrapping_mul(x3)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (x2)) {
			t6 = [vorrq_u32(t6[0], t4[0]), vorrq_u32(t6[1], t4[1])];
		}
		let t7: [uint32x4_t; 2] = [vbicq_u32(vandq_u32(t4[0], live[0]), t6[0]), vbicq_u32(vandq_u32(t4[1], live[1]), t6[1])];
		if any(&t7) {
			if (((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
				let t8 = [vdupq_n_u32(((-1i32) as u32)); 2];
				res = [vbslq_u32(t4[0], t8[0], res[0]), vbslq_u32(t4[1], t8[1], res[1])];
				live = [vbicq_u32(live[0], t4[0]), vbicq_u32(live[1], t4[1])];
			}
			let t9: [uint32x4_t; 2] = [vbicq_u32(vandq_u32(t4[0], live[0]), t6[0]), vbicq_u32(vandq_u32(t4[1], live[1]), t6[1])];
			if any(&t9) {
				if any(&t4) { (arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_sub(1u32)); }
				let t10 = [vdupq_n_u32((((((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as i32)) as u32)); 2];
				res = [vbslq_u32(t4[0], t10[0], res[0]), vbslq_u32(t4[1], t10[1], res[1])];
				live = [vbicq_u32(live[0], t4[0]), vbicq_u32(live[1], t4[1])];
			}
		}
		let t11: [uint32x4_t; 2] = [vandq_u32(t4[0], live[0]), vandq_u32(t4[1], live[1])];
		let t12 = x3;
		x3 = (x3).wrapping_add(1u32);
		t4 = [vandq_u32(t4[0], live[0]), vandq_u32(t4[1], live[1])];
	}
	if any(&live) {
		let t13 = [vdupq_n_u32(((-1i32) as u32)); 2];
		res = [vbslq_u32(live[0], t13[0], res[0]), vbslq_u32(live[1], t13[1], res[1])];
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
	let mut x2_0 = [vdupq_n_u32(0); 2];
	let mut x2_4 = [vdupq_n_u32(0); 2];
	let mut x2_8: u32 = 0;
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
	let mut t523: bool = !(arg6).is_null();
	if t523 {
		let mut t524: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t524 {
			t524 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t525: bool = t524;
		if !t525 {
			t525 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t523 = t525;
	}
	if t523 {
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
		let t526: [uint32x4_t; 2] = [vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[0].as_ptr())), vdupq_n_u32(n)), vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[1].as_ptr())), vdupq_n_u32(n))];
		let mut live = t526;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2r3r4sgis_p(l, lid0, live, arg0, arg1, arg2, arg3, arg4, x5, lid0, l.group[0]);
		}
	}
}
