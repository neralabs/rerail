//! `wide_lanes` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Lane `j`'s index in its register's `j`: `[0, 1, 2, 3]`, then `[4, 5, 6, 7]`, ...: a chunk's lanes.
const LANE: [[u32; 4]; 8] = [[0, 1, 2, 3], [4, 5, 6, 7], [8, 9, 10, 11], [12, 13, 14, 15], [16, 17, 18, 19], [20, 21, 22, 23], [24, 25, 26, 27], [28, 29, 30, 31]];

/// Whether a lane of mask `k` is on: a comparison of its bits, which the compiler folds where it knows `k`.
#[inline(always)]
unsafe fn any(k: &[uint32x4_t; 8]) -> bool {
    let mut x = k[0];
    for r in 1..8 {
        x = vorrq_u32(x, k[r]);
    }
    core::mem::transmute::<uint32x4_t, u128>(x) != 0
}

/// Whether every lane of mask `k` is on, the same way.
#[inline(always)]
unsafe fn all(k: &[uint32x4_t; 8]) -> bool {
    let mut x = k[0];
    for r in 1..8 {
        x = vandq_u32(x, k[r]);
    }
    core::mem::transmute::<uint32x4_t, u128>(x) == u128::MAX
}

/// Mask `k`'s lanes as bits, lane `j` bit `j`.
#[inline(always)]
unsafe fn bits(k: &[uint32x4_t; 8]) -> u32 {
    let w = vld1q_u32([1u32, 2, 4, 8].as_ptr());
    let mut b = 0u32;
    for r in 0..8 {
        b |= vaddvq_u32(vandq_u32(k[r], w)) << (4 * r);
    }
    b
}

/// The largest and the least of the lanes of `a`; the largest of those mask `k` has on (0 for one off).
#[inline(always)]
unsafe fn maxv(a: &[uint32x4_t; 8]) -> u32 {
    let mut m = a[0];
    for r in 1..8 {
        m = vmaxq_u32(m, a[r]);
    }
    vmaxvq_u32(m)
}
#[inline(always)]
unsafe fn minv(a: &[uint32x4_t; 8]) -> u32 {
    let mut m = a[0];
    for r in 1..8 {
        m = vminq_u32(m, a[r]);
    }
    vminvq_u32(m)
}
#[inline(always)]
unsafe fn maxv_on(k: &[uint32x4_t; 8], a: &[uint32x4_t; 8]) -> u32 {
    let mut m = vandq_u32(k[0], a[0]);
    for r in 1..8 {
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
unsafe fn splat(x: u32) -> [uint32x4_t; 8] {
	[vdupq_n_u32(x); 8]
}
/// A 64-bit value in every lane: its halves.
#[inline(always)]
unsafe fn splat64(v: u64) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| vdupq_n_u32(if r < 8 { v as u32 } else { (v >> 32) as u32 }))
}
/// Lanes `f + j`.
#[inline(always)]
unsafe fn iota(f: u32) -> [uint32x4_t; 8] {
	core::array::from_fn(|r| vaddq_u32(vdupq_n_u32(f), vld1q_u32(LANE[r].as_ptr())))
}
/// An array's first registers, and those from its 8th (a 64-bit value's halves).
#[inline(always)]
unsafe fn lo<const N: usize, const M: usize>(a: [uint32x4_t; M]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| a[r])
}
#[inline(always)]
unsafe fn hi<const N: usize, const M: usize>(a: [uint32x4_t; M]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| a[r + 8])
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
unsafe fn ix_on(k: [uint32x4_t; 8], a: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let s = vdupq_n_u32(maxv_on(&k, &a));
	core::array::from_fn(|r| vbslq_u32(k[r], a[r], s))
}
#[inline]
unsafe fn ld_u8(b: *const u8, ix: [uint32x4_t; 8], s: usize) -> [uint32x4_t; 8] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return [vdupq_n_u32((b.add(u as usize * s) as *const u8).read_unaligned() as u32); 8];
	}
	let a = words8(ix);
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (b.add(a[j] as usize * s) as *const u8).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline]
unsafe fn ld_i8(b: *const u8, ix: [uint32x4_t; 8], s: usize) -> [uint32x4_t; 8] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return [vdupq_n_u32((b.add(u as usize * s) as *const i8).read_unaligned() as i32 as u32); 8];
	}
	let a = words8(ix);
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (b.add(a[j] as usize * s) as *const i8).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs8(g)
}
#[inline]
unsafe fn ld_u16(b: *const u8, ix: [uint32x4_t; 8], s: usize) -> [uint32x4_t; 8] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return [vdupq_n_u32((b.add(u as usize * s) as *const u16).read_unaligned() as u32); 8];
	}
	let a = words8(ix);
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (b.add(a[j] as usize * s) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline]
unsafe fn ld_i16(b: *const u8, ix: [uint32x4_t; 8], s: usize) -> [uint32x4_t; 8] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return [vdupq_n_u32((b.add(u as usize * s) as *const i16).read_unaligned() as i32 as u32); 8];
	}
	let a = words8(ix);
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (b.add(a[j] as usize * s) as *const i16).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs8(g)
}
#[inline]
unsafe fn ld_u32(b: *const u8, ix: [uint32x4_t; 8], s: usize) -> [uint32x4_t; 8] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return [vdupq_n_u32((b.add(u as usize * s) as *const u32).read_unaligned() as u32); 8];
	}
	let a = words8(ix);
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (b.add(a[j] as usize * s) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline]
unsafe fn ld_u64(b: *const u8, ix: [uint32x4_t; 8], s: usize) -> [uint32x4_t; 16] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		let v = (b.add(u as usize * s) as *const u64).read_unaligned();
		return core::array::from_fn(|r| vdupq_n_u32(if r < 8 { v as u32 } else { (v >> 32) as u32 }));
	}
	let a = words8(ix);
	let mut g = [0u32; 64];
	for j in 0..32 {
		let v = (b.add(a[j] as usize * s) as *const u64).read_unaligned();
		g[j] = v as u32;
		g[32 + j] = (v >> 32) as u32;
	}
	regs16(g)
}
#[inline]
unsafe fn ldj_u8(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 8] {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u8).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline(always)]
unsafe fn lda_u8(a: [uint32x4_t; 16], k: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let at = addrs_w(a, k);
	ldj_u8(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u8(k: [uint32x4_t; 8], v: [uint32x4_t; 8], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words8(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u8).write_unaligned(x[j] as u8);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on (`stj_u8`), or in all.
#[inline(always)]
unsafe fn sta_u8(a: [uint32x4_t; 16], k: [uint32x4_t; 8], v: [uint32x4_t; 8]) {
	let at = addrs_w(a, k);
	stj_u8(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u8(a: [uint32x4_t; 16], v: [uint32x4_t; 8]) {
	let at = addrs_w(a, [vdupq_n_u32(u32::MAX); 8]);
	stjf_u8(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u8(v: [uint32x4_t; 8], mut at: impl FnMut(usize) -> *mut u8) {
	let x = words8(v);
	for j in 0..32 {
		(at(j) as *mut u8).write_unaligned(x[j] as u8);
	}
}
#[inline]
unsafe fn ldj_i8(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 8] {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const i8).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs8(g)
}
#[inline(always)]
unsafe fn lda_i8(a: [uint32x4_t; 16], k: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let at = addrs_w(a, k);
	ldj_i8(|j| at[j] as *const u8)
}
#[inline]
unsafe fn ldj_u16(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 8] {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline(always)]
unsafe fn lda_u16(a: [uint32x4_t; 16], k: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let at = addrs_w(a, k);
	ldj_u16(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u16(k: [uint32x4_t; 8], v: [uint32x4_t; 8], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words8(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u16).write_unaligned(x[j] as u16);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on (`stj_u16`), or in all.
#[inline(always)]
unsafe fn sta_u16(a: [uint32x4_t; 16], k: [uint32x4_t; 8], v: [uint32x4_t; 8]) {
	let at = addrs_w(a, k);
	stj_u16(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u16(a: [uint32x4_t; 16], v: [uint32x4_t; 8]) {
	let at = addrs_w(a, [vdupq_n_u32(u32::MAX); 8]);
	stjf_u16(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u16(v: [uint32x4_t; 8], mut at: impl FnMut(usize) -> *mut u8) {
	let x = words8(v);
	for j in 0..32 {
		(at(j) as *mut u16).write_unaligned(x[j] as u16);
	}
}
#[inline]
unsafe fn ldj_i16(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 8] {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const i16).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs8(g)
}
#[inline(always)]
unsafe fn lda_i16(a: [uint32x4_t; 16], k: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let at = addrs_w(a, k);
	ldj_i16(|j| at[j] as *const u8)
}
#[inline]
unsafe fn ldj_u32(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 8] {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline(always)]
unsafe fn lda_u32(a: [uint32x4_t; 16], k: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let at = addrs_w(a, k);
	ldj_u32(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u32(k: [uint32x4_t; 8], v: [uint32x4_t; 8], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words8(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u32).write_unaligned(x[j] as u32);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on (`stj_u32`), or in all.
#[inline(always)]
unsafe fn sta_u32(a: [uint32x4_t; 16], k: [uint32x4_t; 8], v: [uint32x4_t; 8]) {
	let at = addrs_w(a, k);
	stj_u32(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u32(a: [uint32x4_t; 16], v: [uint32x4_t; 8]) {
	let at = addrs_w(a, [vdupq_n_u32(u32::MAX); 8]);
	stjf_u32(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u32(v: [uint32x4_t; 8], mut at: impl FnMut(usize) -> *mut u8) {
	let x = words8(v);
	for j in 0..32 {
		(at(j) as *mut u32).write_unaligned(x[j] as u32);
	}
}
#[inline]
unsafe fn ldj_u64(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 16] {
	let mut g = [0u32; 64];
	for j in 0..32 {
		let v = (at(j) as *const u64).read_unaligned();
		g[j] = v as u32;
		g[32 + j] = (v >> 32) as u32;
	}
	regs16(g)
}
#[inline(always)]
unsafe fn lda_u64(a: [uint32x4_t; 16], k: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let at = addrs_w(a, k);
	ldj_u64(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u64(k: [uint32x4_t; 8], v: [uint32x4_t; 16], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words16(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u64).write_unaligned((x[32 + j] as u64) << 32 | x[j] as u64);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on (`stj_u64`), or in all.
#[inline(always)]
unsafe fn sta_u64(a: [uint32x4_t; 16], k: [uint32x4_t; 8], v: [uint32x4_t; 16]) {
	let at = addrs_w(a, k);
	stj_u64(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u64(a: [uint32x4_t; 16], v: [uint32x4_t; 16]) {
	let at = addrs_w(a, [vdupq_n_u32(u32::MAX); 8]);
	stjf_u64(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u64(v: [uint32x4_t; 16], mut at: impl FnMut(usize) -> *mut u8) {
	let x = words16(v);
	for j in 0..32 {
		(at(j) as *mut u64).write_unaligned((x[32 + j] as u64) << 32 | x[j] as u64);
	}
}
/// Each lane's address of its halves `lo` and `hi`; a lane mask `k` has off, the first on's.
#[inline(always)]
unsafe fn addrs(lo: [uint32x4_t; 8], hi: [uint32x4_t; 8], k: [uint32x4_t; 8]) -> [usize; 32] {
	let (l, h, b) = (words8(lo), words8(hi), bits(&k));
	let f = b.trailing_zeros() as usize % 32;
	core::array::from_fn(|j| {
		let j = if b >> j & 1 != 0 { j } else { f };
		((h[j] as u64) << 32 | l[j] as u64) as usize
	})
}
/// Each lane's address of its 64-bit value `a`'s halves (`addrs`).
#[inline(always)]
unsafe fn addrs_w(a: [uint32x4_t; 16], k: [uint32x4_t; 8]) -> [usize; 32] {
	addrs(lo(a), hi(a), k)
}
#[inline(always)]
unsafe fn bsl_w(k: [uint32x4_t; 8], a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| vbslq_u32(k[r % 8], a[r], b[r]))
}
/// Each lane's 64-bit values' sum, difference, order and equality, of their halves.
#[inline(always)]
unsafe fn add64(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| if r < 8 { vaddq_u32(a[r], b[r]) } else { vadcq_u32(a[r], b[r], vcltq_u32(vaddq_u32(a[r - 8], b[r - 8]), a[r - 8])) })
}
#[inline(always)]
unsafe fn sub64(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| if r < 8 { vsubq_u32(a[r], b[r]) } else { vsbcq_u32(a[r], b[r], vcltq_u32(a[r - 8], b[r - 8])) })
}
#[inline(always)]
unsafe fn mul64(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| if r < 8 { vmulq_u32(a[r], b[r]) } else { vmlaq_u32(vmlaq_u32(vmulhiq_u32(a[r - 8], b[r - 8]), a[r - 8], b[r]), b[r - 8], a[r]) })
}
#[inline(always)]
unsafe fn shl64(a: [uint32x4_t; 16], c: u32) -> [uint32x4_t; 16] {
	let (c, d) = (vdupq_n_s32((c & 63) as i32), vdupq_n_s32((c & 63) as i32 - 32));
	core::array::from_fn(|r| if r < 8 { vshlq_u32(a[r], c) } else { vorrq_u32(vshlq_u32(a[r], c), vshlq_u32(a[r - 8], d)) })
}
#[inline(always)]
unsafe fn shr64(a: [uint32x4_t; 16], c: u32) -> [uint32x4_t; 16] {
	let (n, u) = (vdupq_n_s32(-((c & 63) as i32)), vdupq_n_s32(32 - (c & 63) as i32));
	core::array::from_fn(|r| if r < 8 { vorrq_u32(vshlq_u32(a[r], n), vshlq_u32(a[r + 8], u)) } else { vshlq_u32(a[r], n) })
}
#[inline(always)]
unsafe fn sar64(a: [uint32x4_t; 16], c: u32) -> [uint32x4_t; 16] {
	let c = c & 63;
	let sr = |x: uint32x4_t, k: i32| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vdupq_n_s32(-k)));
	if c >= 32 {
		return core::array::from_fn(|r| if r < 8 { sr(a[r + 8], c as i32 - 32) } else { sr(a[r], 31) });
	}
	core::array::from_fn(|r| if r < 8 { vorrq_u32(vshlq_u32(a[r], vdupq_n_s32(-(c as i32))), vshlq_u32(a[r + 8], vdupq_n_s32(32 - c as i32))) } else { sr(a[r], c as i32) })
}
#[inline(always)]
unsafe fn shlv64(a: [uint32x4_t; 16], c: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 8], vdupq_n_u32(63)));
		if r < 8 { vshlq_u32(a[r], c) } else { vorrq_u32(vshlq_u32(a[r], c), vshlq_u32(a[r - 8], vsubq_s32(c, vdupq_n_s32(32)))) }
	})
}
#[inline(always)]
unsafe fn shrv64(a: [uint32x4_t; 16], c: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 8], vdupq_n_u32(63)));
		if r < 8 { vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + 8], vsubq_s32(vdupq_n_s32(32), c))) } else { vshlq_u32(a[r], vnegq_s32(c)) }
	})
}
#[inline(always)]
unsafe fn sarv64(a: [uint32x4_t; 16], c: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let sr = |x: uint32x4_t, k: int32x4_t| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vnegq_s32(k)));
	core::array::from_fn(|r| {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 8], vdupq_n_u32(63)));
		if r < 8 {
			let big = vcgeq_s32(c, vdupq_n_s32(32));
			vbslq_u32(big, sr(a[r + 8], vsubq_s32(c, vdupq_n_s32(32))), vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + 8], vsubq_s32(vdupq_n_s32(32), c))))
		} else {
			sr(a[r], c)
		}
	})
}
/// Each lane's signed 32-bit value as 64 bits.
#[inline(always)]
unsafe fn sx64(a: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| if r < 8 { a[r] } else { vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(a[r - 8]))) })
}
#[inline(always)]
unsafe fn lt64(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	core::array::from_fn(|r| vlt64q_u32(a[r], a[r + 8], b[r], b[r + 8]))
}
#[inline(always)]
unsafe fn lt64s(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	core::array::from_fn(|r| vlt64sq_u32(a[r], a[r + 8], b[r], b[r + 8]))
}
#[inline(always)]
unsafe fn ge64(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	core::array::from_fn(|r| vmvnq_u32(vlt64q_u32(a[r], a[r + 8], b[r], b[r + 8])))
}
#[inline(always)]
unsafe fn ge64s(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	core::array::from_fn(|r| vmvnq_u32(vlt64sq_u32(a[r], a[r + 8], b[r], b[r + 8])))
}
#[inline(always)]
unsafe fn eq64(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	core::array::from_fn(|r| veq64q_u32(a[r], a[r + 8], b[r], b[r + 8]))
}
#[inline(always)]
unsafe fn ne64(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	core::array::from_fn(|r| vmvnq_u32(veq64q_u32(a[r], a[r + 8], b[r], b[r + 8])))
}
#[inline(always)]
unsafe fn cat_w(a: [uint32x4_t; 8], b: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| if r < 8 { a[r] } else { b[r - 8] })
}
/// Registers' lanes as words, and words as registers' lanes.
#[inline(always)]
unsafe fn words8(a: [uint32x4_t; 8]) -> [u32; 32] {
    core::mem::transmute::<[uint32x4_t; 8], [u32; 32]>(a)
}
#[inline(always)]
unsafe fn regs8(a: [u32; 32]) -> [uint32x4_t; 8] {
    core::mem::transmute::<[u32; 32], [uint32x4_t; 8]>(a)
}
#[inline(always)]
unsafe fn words16(a: [uint32x4_t; 16]) -> [u32; 64] {
    core::mem::transmute::<[uint32x4_t; 16], [u32; 64]>(a)
}
#[inline(always)]
unsafe fn regs16(a: [u32; 64]) -> [uint32x4_t; 16] {
    core::mem::transmute::<[u32; 64], [uint32x4_t; 16]>(a)
}

/// `wide_lanes_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3sg_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x4 as *const u32).read_unaligned();
    let a1: u64 = (x4.wrapping_add(8u64 as usize) as *const u64).read_unaligned();
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x8, mut x9] = [[Z; 8]; 2];
	let [mut x6, mut x7, mut x11, mut x12] = [[Z; 16]; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(gid0);
	let t1 = splat(a0);
	let t2 = cge_r(t0, t1);
	let t3 = and_r(live, t2);
	{
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t4 = (arg0 as *const u8).add(((gid0) as usize) * 8);
		let mut t5: [uint32x4_t; 16];
		if all(&live) {
			let t6 = vld2q_u32((t4 as *const u32).add(0));
			let t7 = vld2q_u32((t4 as *const u32).add(8));
			let t8 = vld2q_u32((t4 as *const u32).add(16));
			let t9 = vld2q_u32((t4 as *const u32).add(24));
			let t10 = vld2q_u32((t4 as *const u32).add(32));
			let t11 = vld2q_u32((t4 as *const u32).add(40));
			let t12 = vld2q_u32((t4 as *const u32).add(48));
			let t13 = vld2q_u32((t4 as *const u32).add(56));
			t5 = [t6.0, t7.0, t8.0, t9.0, t10.0, t11.0, t12.0, t13.0, t6.1, t7.1, t8.1, t9.1, t10.1, t11.1, t12.1, t13.1];
		} else {
			let t14 = ix_on(live, t0);
			t5 = ld_u64(arg0 as *const u8, t14, 8);
		}
		x6 = t5;
		let t15 = (arg1 as *const u8).add(((gid0) as usize) * 8);
		let mut t16: [uint32x4_t; 16];
		if all(&live) {
			let t17 = vld2q_u32((t15 as *const u32).add(0));
			let t18 = vld2q_u32((t15 as *const u32).add(8));
			let t19 = vld2q_u32((t15 as *const u32).add(16));
			let t20 = vld2q_u32((t15 as *const u32).add(24));
			let t21 = vld2q_u32((t15 as *const u32).add(32));
			let t22 = vld2q_u32((t15 as *const u32).add(40));
			let t23 = vld2q_u32((t15 as *const u32).add(48));
			let t24 = vld2q_u32((t15 as *const u32).add(56));
			t16 = [t17.0, t18.0, t19.0, t20.0, t21.0, t22.0, t23.0, t24.0, t17.1, t18.1, t19.1, t20.1, t21.1, t22.1, t23.1, t24.1];
		} else {
			let t25 = ix_on(live, t0);
			t16 = ld_u64(arg1 as *const u8, t25, 8);
		}
		x7 = t16;
		let mut t26: [uint32x4_t; 8];
		if all(&live) {
			let t27 = (arg2 as *const u32).add((gid0) as usize);
			t26 = [vld1q_u32(t27.add(0)), vld1q_u32(t27.add(4)), vld1q_u32(t27.add(8)), vld1q_u32(t27.add(12)), vld1q_u32(t27.add(16)), vld1q_u32(t27.add(20)), vld1q_u32(t27.add(24)), vld1q_u32(t27.add(28))];
		} else {
			let t28 = ix_on(live, t0);
			let t29 = arg2 as *const u32;
			let mut t30 = [Z; 8];
			let t31 = words8(t28);
			t30 = ldj_u32(|j| t29.add(t31[j] as usize) as *const u8);
			t26 = t30;
		}
		x8 = t26;
		let t32 = splat(63u32);
		x9 = and_r(x8, t32);
		x10 = a0;
		let t33 = add64(x6, x7);
		let t34 = (arg3 as *const u8).add(((gid0.wrapping_add((0u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t34 as *mut u32).add(0), uint32x4x2_t(t33[0], t33[8]));
			vst2q_u32((t34 as *mut u32).add(8), uint32x4x2_t(t33[1], t33[9]));
			vst2q_u32((t34 as *mut u32).add(16), uint32x4x2_t(t33[2], t33[10]));
			vst2q_u32((t34 as *mut u32).add(24), uint32x4x2_t(t33[3], t33[11]));
			vst2q_u32((t34 as *mut u32).add(32), uint32x4x2_t(t33[4], t33[12]));
			vst2q_u32((t34 as *mut u32).add(40), uint32x4x2_t(t33[5], t33[13]));
			vst2q_u32((t34 as *mut u32).add(48), uint32x4x2_t(t33[6], t33[14]));
			vst2q_u32((t34 as *mut u32).add(56), uint32x4x2_t(t33[7], t33[15]));
		} else {
			stj_u64(live, t33, |j| (t34 as *mut u64).add(j) as *mut u8);
		}
		let t35 = sub64(x6, x7);
		let t36 = (arg3 as *const u8).add(((gid0.wrapping_add((1u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t36 as *mut u32).add(0), uint32x4x2_t(t35[0], t35[8]));
			vst2q_u32((t36 as *mut u32).add(8), uint32x4x2_t(t35[1], t35[9]));
			vst2q_u32((t36 as *mut u32).add(16), uint32x4x2_t(t35[2], t35[10]));
			vst2q_u32((t36 as *mut u32).add(24), uint32x4x2_t(t35[3], t35[11]));
			vst2q_u32((t36 as *mut u32).add(32), uint32x4x2_t(t35[4], t35[12]));
			vst2q_u32((t36 as *mut u32).add(40), uint32x4x2_t(t35[5], t35[13]));
			vst2q_u32((t36 as *mut u32).add(48), uint32x4x2_t(t35[6], t35[14]));
			vst2q_u32((t36 as *mut u32).add(56), uint32x4x2_t(t35[7], t35[15]));
		} else {
			stj_u64(live, t35, |j| (t36 as *mut u64).add(j) as *mut u8);
		}
		let t37: [uint32x4_t; 8] = lo(x9);
		let t38 = shlv64(x6, t37);
		let t39 = (arg3 as *const u8).add(((gid0.wrapping_add((2u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t39 as *mut u32).add(0), uint32x4x2_t(t38[0], t38[8]));
			vst2q_u32((t39 as *mut u32).add(8), uint32x4x2_t(t38[1], t38[9]));
			vst2q_u32((t39 as *mut u32).add(16), uint32x4x2_t(t38[2], t38[10]));
			vst2q_u32((t39 as *mut u32).add(24), uint32x4x2_t(t38[3], t38[11]));
			vst2q_u32((t39 as *mut u32).add(32), uint32x4x2_t(t38[4], t38[12]));
			vst2q_u32((t39 as *mut u32).add(40), uint32x4x2_t(t38[5], t38[13]));
			vst2q_u32((t39 as *mut u32).add(48), uint32x4x2_t(t38[6], t38[14]));
			vst2q_u32((t39 as *mut u32).add(56), uint32x4x2_t(t38[7], t38[15]));
		} else {
			stj_u64(live, t38, |j| (t39 as *mut u64).add(j) as *mut u8);
		}
		let t40: [uint32x4_t; 8] = lo(x9);
		let t41 = shrv64(x6, t40);
		let t42 = (arg3 as *const u8).add(((gid0.wrapping_add((3u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t42 as *mut u32).add(0), uint32x4x2_t(t41[0], t41[8]));
			vst2q_u32((t42 as *mut u32).add(8), uint32x4x2_t(t41[1], t41[9]));
			vst2q_u32((t42 as *mut u32).add(16), uint32x4x2_t(t41[2], t41[10]));
			vst2q_u32((t42 as *mut u32).add(24), uint32x4x2_t(t41[3], t41[11]));
			vst2q_u32((t42 as *mut u32).add(32), uint32x4x2_t(t41[4], t41[12]));
			vst2q_u32((t42 as *mut u32).add(40), uint32x4x2_t(t41[5], t41[13]));
			vst2q_u32((t42 as *mut u32).add(48), uint32x4x2_t(t41[6], t41[14]));
			vst2q_u32((t42 as *mut u32).add(56), uint32x4x2_t(t41[7], t41[15]));
		} else {
			stj_u64(live, t41, |j| (t42 as *mut u64).add(j) as *mut u8);
		}
		let t43: [uint32x4_t; 8] = lo(x9);
		let t44 = sarv64(x6, t43);
		let t45 = (arg3 as *const u8).add(((gid0.wrapping_add((4u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t45 as *mut u32).add(0), uint32x4x2_t(t44[0], t44[8]));
			vst2q_u32((t45 as *mut u32).add(8), uint32x4x2_t(t44[1], t44[9]));
			vst2q_u32((t45 as *mut u32).add(16), uint32x4x2_t(t44[2], t44[10]));
			vst2q_u32((t45 as *mut u32).add(24), uint32x4x2_t(t44[3], t44[11]));
			vst2q_u32((t45 as *mut u32).add(32), uint32x4x2_t(t44[4], t44[12]));
			vst2q_u32((t45 as *mut u32).add(40), uint32x4x2_t(t44[5], t44[13]));
			vst2q_u32((t45 as *mut u32).add(48), uint32x4x2_t(t44[6], t44[14]));
			vst2q_u32((t45 as *mut u32).add(56), uint32x4x2_t(t44[7], t44[15]));
		} else {
			stj_u64(live, t44, |j| (t45 as *mut u64).add(j) as *mut u8);
		}
		let t46 = shl64(x6, ((13u64) as u32));
		let t47 = shr64(x7, ((51u64) as u32));
		let t48 = orr_r(t46, t47);
		let t49 = (arg3 as *const u8).add(((gid0.wrapping_add((5u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t49 as *mut u32).add(0), uint32x4x2_t(t48[0], t48[8]));
			vst2q_u32((t49 as *mut u32).add(8), uint32x4x2_t(t48[1], t48[9]));
			vst2q_u32((t49 as *mut u32).add(16), uint32x4x2_t(t48[2], t48[10]));
			vst2q_u32((t49 as *mut u32).add(24), uint32x4x2_t(t48[3], t48[11]));
			vst2q_u32((t49 as *mut u32).add(32), uint32x4x2_t(t48[4], t48[12]));
			vst2q_u32((t49 as *mut u32).add(40), uint32x4x2_t(t48[5], t48[13]));
			vst2q_u32((t49 as *mut u32).add(48), uint32x4x2_t(t48[6], t48[14]));
			vst2q_u32((t49 as *mut u32).add(56), uint32x4x2_t(t48[7], t48[15]));
		} else {
			stj_u64(live, t48, |j| (t49 as *mut u64).add(j) as *mut u8);
		}
		let t50 = shl64(x6, ((40u64) as u32));
		let t51 = (arg3 as *const u8).add(((gid0.wrapping_add((6u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t51 as *mut u32).add(0), uint32x4x2_t(t50[0], t50[8]));
			vst2q_u32((t51 as *mut u32).add(8), uint32x4x2_t(t50[1], t50[9]));
			vst2q_u32((t51 as *mut u32).add(16), uint32x4x2_t(t50[2], t50[10]));
			vst2q_u32((t51 as *mut u32).add(24), uint32x4x2_t(t50[3], t50[11]));
			vst2q_u32((t51 as *mut u32).add(32), uint32x4x2_t(t50[4], t50[12]));
			vst2q_u32((t51 as *mut u32).add(40), uint32x4x2_t(t50[5], t50[13]));
			vst2q_u32((t51 as *mut u32).add(48), uint32x4x2_t(t50[6], t50[14]));
			vst2q_u32((t51 as *mut u32).add(56), uint32x4x2_t(t50[7], t50[15]));
		} else {
			stj_u64(live, t50, |j| (t51 as *mut u64).add(j) as *mut u8);
		}
		let t52 = shr64(x6, ((35u64) as u32));
		let t53 = (arg3 as *const u8).add(((gid0.wrapping_add((7u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t53 as *mut u32).add(0), uint32x4x2_t(t52[0], t52[8]));
			vst2q_u32((t53 as *mut u32).add(8), uint32x4x2_t(t52[1], t52[9]));
			vst2q_u32((t53 as *mut u32).add(16), uint32x4x2_t(t52[2], t52[10]));
			vst2q_u32((t53 as *mut u32).add(24), uint32x4x2_t(t52[3], t52[11]));
			vst2q_u32((t53 as *mut u32).add(32), uint32x4x2_t(t52[4], t52[12]));
			vst2q_u32((t53 as *mut u32).add(40), uint32x4x2_t(t52[5], t52[13]));
			vst2q_u32((t53 as *mut u32).add(48), uint32x4x2_t(t52[6], t52[14]));
			vst2q_u32((t53 as *mut u32).add(56), uint32x4x2_t(t52[7], t52[15]));
		} else {
			stj_u64(live, t52, |j| (t53 as *mut u64).add(j) as *mut u8);
		}
		let t54 = sar64(x6, ((40i64) as u32));
		let t55 = (arg3 as *const u8).add(((gid0.wrapping_add((8u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t55 as *mut u32).add(0), uint32x4x2_t(t54[0], t54[8]));
			vst2q_u32((t55 as *mut u32).add(8), uint32x4x2_t(t54[1], t54[9]));
			vst2q_u32((t55 as *mut u32).add(16), uint32x4x2_t(t54[2], t54[10]));
			vst2q_u32((t55 as *mut u32).add(24), uint32x4x2_t(t54[3], t54[11]));
			vst2q_u32((t55 as *mut u32).add(32), uint32x4x2_t(t54[4], t54[12]));
			vst2q_u32((t55 as *mut u32).add(40), uint32x4x2_t(t54[5], t54[13]));
			vst2q_u32((t55 as *mut u32).add(48), uint32x4x2_t(t54[6], t54[14]));
			vst2q_u32((t55 as *mut u32).add(56), uint32x4x2_t(t54[7], t54[15]));
		} else {
			stj_u64(live, t54, |j| (t55 as *mut u64).add(j) as *mut u8);
		}
		let t56 = mul64(x6, x7);
		let t57 = (arg3 as *const u8).add(((gid0.wrapping_add((9u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t57 as *mut u32).add(0), uint32x4x2_t(t56[0], t56[8]));
			vst2q_u32((t57 as *mut u32).add(8), uint32x4x2_t(t56[1], t56[9]));
			vst2q_u32((t57 as *mut u32).add(16), uint32x4x2_t(t56[2], t56[10]));
			vst2q_u32((t57 as *mut u32).add(24), uint32x4x2_t(t56[3], t56[11]));
			vst2q_u32((t57 as *mut u32).add(32), uint32x4x2_t(t56[4], t56[12]));
			vst2q_u32((t57 as *mut u32).add(40), uint32x4x2_t(t56[5], t56[13]));
			vst2q_u32((t57 as *mut u32).add(48), uint32x4x2_t(t56[6], t56[14]));
			vst2q_u32((t57 as *mut u32).add(56), uint32x4x2_t(t56[7], t56[15]));
		} else {
			stj_u64(live, t56, |j| (t57 as *mut u64).add(j) as *mut u8);
		}
		let t58 = ne64(x7, splat64(0u64));
		let mut t59 = [Z; 16];
		let t60 = and_r(live, t58);
		let t61 = bic_r(live, t58);
		{
			let (mut t62xl, mut t62xh, mut t62yl, mut t62yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
			vst1q_u32(t62xl.as_mut_ptr().add(0), x6[0]); vst1q_u32(t62xh.as_mut_ptr().add(0), x6[8]); vst1q_u32(t62yl.as_mut_ptr().add(0), x7[0]); vst1q_u32(t62yh.as_mut_ptr().add(0), x7[8]);
			vst1q_u32(t62xl.as_mut_ptr().add(4), x6[1]); vst1q_u32(t62xh.as_mut_ptr().add(4), x6[9]); vst1q_u32(t62yl.as_mut_ptr().add(4), x7[1]); vst1q_u32(t62yh.as_mut_ptr().add(4), x7[9]);
			vst1q_u32(t62xl.as_mut_ptr().add(8), x6[2]); vst1q_u32(t62xh.as_mut_ptr().add(8), x6[10]); vst1q_u32(t62yl.as_mut_ptr().add(8), x7[2]); vst1q_u32(t62yh.as_mut_ptr().add(8), x7[10]);
			vst1q_u32(t62xl.as_mut_ptr().add(12), x6[3]); vst1q_u32(t62xh.as_mut_ptr().add(12), x6[11]); vst1q_u32(t62yl.as_mut_ptr().add(12), x7[3]); vst1q_u32(t62yh.as_mut_ptr().add(12), x7[11]);
			vst1q_u32(t62xl.as_mut_ptr().add(16), x6[4]); vst1q_u32(t62xh.as_mut_ptr().add(16), x6[12]); vst1q_u32(t62yl.as_mut_ptr().add(16), x7[4]); vst1q_u32(t62yh.as_mut_ptr().add(16), x7[12]);
			vst1q_u32(t62xl.as_mut_ptr().add(20), x6[5]); vst1q_u32(t62xh.as_mut_ptr().add(20), x6[13]); vst1q_u32(t62yl.as_mut_ptr().add(20), x7[5]); vst1q_u32(t62yh.as_mut_ptr().add(20), x7[13]);
			vst1q_u32(t62xl.as_mut_ptr().add(24), x6[6]); vst1q_u32(t62xh.as_mut_ptr().add(24), x6[14]); vst1q_u32(t62yl.as_mut_ptr().add(24), x7[6]); vst1q_u32(t62yh.as_mut_ptr().add(24), x7[14]);
			vst1q_u32(t62xl.as_mut_ptr().add(28), x6[7]); vst1q_u32(t62xh.as_mut_ptr().add(28), x6[15]); vst1q_u32(t62yl.as_mut_ptr().add(28), x7[7]); vst1q_u32(t62yh.as_mut_ptr().add(28), x7[15]);
			for j in 0..32 { let q = (((t62xh[j] as u64) << 32 | t62xl[j] as u64) as u64).checked_div(((t62yh[j] as u64) << 32 | t62yl[j] as u64) as u64).unwrap_or(0) as u64; t62xl[j] = q as u32; t62xh[j] = (q >> 32) as u32; }
			let t63: [uint32x4_t; 8] = [vld1q_u32(t62xl.as_ptr().add(0)), vld1q_u32(t62xl.as_ptr().add(4)), vld1q_u32(t62xl.as_ptr().add(8)), vld1q_u32(t62xl.as_ptr().add(12)), vld1q_u32(t62xl.as_ptr().add(16)), vld1q_u32(t62xl.as_ptr().add(20)), vld1q_u32(t62xl.as_ptr().add(24)), vld1q_u32(t62xl.as_ptr().add(28))];
			let t64: [uint32x4_t; 8] = [vld1q_u32(t62xh.as_ptr().add(0)), vld1q_u32(t62xh.as_ptr().add(4)), vld1q_u32(t62xh.as_ptr().add(8)), vld1q_u32(t62xh.as_ptr().add(12)), vld1q_u32(t62xh.as_ptr().add(16)), vld1q_u32(t62xh.as_ptr().add(20)), vld1q_u32(t62xh.as_ptr().add(24)), vld1q_u32(t62xh.as_ptr().add(28))];
			let t65 = cat_w(t63, t64);
			t59 = bsl_w(t60, t65, t59);
		}
		{
			let t66 = splat64(7u64);
			t59 = bsl_w(t61, t66, t59);
		}
		let t67 = (arg3 as *const u8).add(((gid0.wrapping_add((10u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t67 as *mut u32).add(0), uint32x4x2_t(t59[0], t59[8]));
			vst2q_u32((t67 as *mut u32).add(8), uint32x4x2_t(t59[1], t59[9]));
			vst2q_u32((t67 as *mut u32).add(16), uint32x4x2_t(t59[2], t59[10]));
			vst2q_u32((t67 as *mut u32).add(24), uint32x4x2_t(t59[3], t59[11]));
			vst2q_u32((t67 as *mut u32).add(32), uint32x4x2_t(t59[4], t59[12]));
			vst2q_u32((t67 as *mut u32).add(40), uint32x4x2_t(t59[5], t59[13]));
			vst2q_u32((t67 as *mut u32).add(48), uint32x4x2_t(t59[6], t59[14]));
			vst2q_u32((t67 as *mut u32).add(56), uint32x4x2_t(t59[7], t59[15]));
		} else {
			stj_u64(live, t59, |j| (t67 as *mut u64).add(j) as *mut u8);
		}
		let t68 = lt64(x6, x7);
		let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t68[r]));
		let t70 = ge64(x7, x6);
		let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t70[r]));
		let t72 = shl64(cat_w(t71, [Z; 8]), ((1u64) as u32));
		let t73 = orr_r(cat_w(t69, [Z; 8]), t72);
		let t74 = eq64(x6, x7);
		let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t74[r]));
		let t76 = shl64(cat_w(t75, [Z; 8]), ((2u64) as u32));
		let t77 = orr_r(t73, t76);
		let t78 = ne64(x6, x7);
		let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t78[r]));
		let t6 = shl64(cat_w(t79, [Z; 8]), ((3u64) as u32));
		let t7 = orr_r(t77, t6);
		let t8 = lt64s(x6, x7);
		let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t8[r]));
		let t10 = shl64(cat_w(t9, [Z; 8]), ((4u64) as u32));
		let t11 = orr_r(t7, t10);
		let t12 = ge64s(x6, x7);
		let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t12[r]));
		let t80 = shl64(cat_w(t13, [Z; 8]), ((5u64) as u32));
		let t81 = orr_r(t11, t80);
		let t82 = lt64(x7, x6);
		let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t82[r]));
		let t84 = shl64(cat_w(t83, [Z; 8]), ((6u64) as u32));
		let t85 = orr_r(t81, t84);
		let t86 = (arg3 as *const u8).add(((gid0.wrapping_add((11u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t86 as *mut u32).add(0), uint32x4x2_t(t85[0], t85[8]));
			vst2q_u32((t86 as *mut u32).add(8), uint32x4x2_t(t85[1], t85[9]));
			vst2q_u32((t86 as *mut u32).add(16), uint32x4x2_t(t85[2], t85[10]));
			vst2q_u32((t86 as *mut u32).add(24), uint32x4x2_t(t85[3], t85[11]));
			vst2q_u32((t86 as *mut u32).add(32), uint32x4x2_t(t85[4], t85[12]));
			vst2q_u32((t86 as *mut u32).add(40), uint32x4x2_t(t85[5], t85[13]));
			vst2q_u32((t86 as *mut u32).add(48), uint32x4x2_t(t85[6], t85[14]));
			vst2q_u32((t86 as *mut u32).add(56), uint32x4x2_t(t85[7], t85[15]));
		} else {
			stj_u64(live, t85, |j| (t86 as *mut u64).add(j) as *mut u8);
		}
		let t87: [uint32x4_t; 8] = lo(x8);
		let t88 = add64(cat_w(t87, [Z; 8]), x6);
		let t89 = (arg3 as *const u8).add(((gid0.wrapping_add((12u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t89 as *mut u32).add(0), uint32x4x2_t(t88[0], t88[8]));
			vst2q_u32((t89 as *mut u32).add(8), uint32x4x2_t(t88[1], t88[9]));
			vst2q_u32((t89 as *mut u32).add(16), uint32x4x2_t(t88[2], t88[10]));
			vst2q_u32((t89 as *mut u32).add(24), uint32x4x2_t(t88[3], t88[11]));
			vst2q_u32((t89 as *mut u32).add(32), uint32x4x2_t(t88[4], t88[12]));
			vst2q_u32((t89 as *mut u32).add(40), uint32x4x2_t(t88[5], t88[13]));
			vst2q_u32((t89 as *mut u32).add(48), uint32x4x2_t(t88[6], t88[14]));
			vst2q_u32((t89 as *mut u32).add(56), uint32x4x2_t(t88[7], t88[15]));
		} else {
			stj_u64(live, t88, |j| (t89 as *mut u64).add(j) as *mut u8);
		}
		let t90 = sx64(x8);
		let t91 = (arg3 as *const u8).add(((gid0.wrapping_add((13u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t91 as *mut u32).add(0), uint32x4x2_t(t90[0], t90[8]));
			vst2q_u32((t91 as *mut u32).add(8), uint32x4x2_t(t90[1], t90[9]));
			vst2q_u32((t91 as *mut u32).add(16), uint32x4x2_t(t90[2], t90[10]));
			vst2q_u32((t91 as *mut u32).add(24), uint32x4x2_t(t90[3], t90[11]));
			vst2q_u32((t91 as *mut u32).add(32), uint32x4x2_t(t90[4], t90[12]));
			vst2q_u32((t91 as *mut u32).add(40), uint32x4x2_t(t90[5], t90[13]));
			vst2q_u32((t91 as *mut u32).add(48), uint32x4x2_t(t90[6], t90[14]));
			vst2q_u32((t91 as *mut u32).add(56), uint32x4x2_t(t90[7], t90[15]));
		} else {
			stj_u64(live, t90, |j| (t91 as *mut u64).add(j) as *mut u8);
		}
		let t92 = shr64(x6, ((3u64) as u32));
		let t93: [uint32x4_t; 8] = lo(t92);
		let t94 = cat_w(lo(t93), [Z; 8]);
		let t95 = (arg3 as *const u8).add(((gid0.wrapping_add((14u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t95 as *mut u32).add(0), uint32x4x2_t(t94[0], t94[8]));
			vst2q_u32((t95 as *mut u32).add(8), uint32x4x2_t(t94[1], t94[9]));
			vst2q_u32((t95 as *mut u32).add(16), uint32x4x2_t(t94[2], t94[10]));
			vst2q_u32((t95 as *mut u32).add(24), uint32x4x2_t(t94[3], t94[11]));
			vst2q_u32((t95 as *mut u32).add(32), uint32x4x2_t(t94[4], t94[12]));
			vst2q_u32((t95 as *mut u32).add(40), uint32x4x2_t(t94[5], t94[13]));
			vst2q_u32((t95 as *mut u32).add(48), uint32x4x2_t(t94[6], t94[14]));
			vst2q_u32((t95 as *mut u32).add(56), uint32x4x2_t(t94[7], t94[15]));
		} else {
			stj_u64(live, t94, |j| (t95 as *mut u64).add(j) as *mut u8);
		}
		let t96 = splat(1u32);
		let t97 = and_r(lo(x6), t96);
		let t98 = tst_r(t97, t97);
		let t99 = and_r(live, t98);
		{
			let t100 = eor_r(x6, x7);
			x11 = bsl_w(t99, t100, x11);
		}
		let t101 = bic_r(live, t98);
		{
			let t102: [uint32x4_t; 8] = lo(x8);
			let t103 = add64(x6, cat_w(t102, [Z; 8]));
			x11 = bsl_w(t101, t103, x11);
		}
		let t104 = (arg3 as *const u8).add(((gid0.wrapping_add((15u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t104 as *mut u32).add(0), uint32x4x2_t(x11[0], x11[8]));
			vst2q_u32((t104 as *mut u32).add(8), uint32x4x2_t(x11[1], x11[9]));
			vst2q_u32((t104 as *mut u32).add(16), uint32x4x2_t(x11[2], x11[10]));
			vst2q_u32((t104 as *mut u32).add(24), uint32x4x2_t(x11[3], x11[11]));
			vst2q_u32((t104 as *mut u32).add(32), uint32x4x2_t(x11[4], x11[12]));
			vst2q_u32((t104 as *mut u32).add(40), uint32x4x2_t(x11[5], x11[13]));
			vst2q_u32((t104 as *mut u32).add(48), uint32x4x2_t(x11[6], x11[14]));
			vst2q_u32((t104 as *mut u32).add(56), uint32x4x2_t(x11[7], x11[15]));
		} else {
			stj_u64(live, x11, |j| (t104 as *mut u64).add(j) as *mut u8);
		}
		let t105 = b1_l_p(l, lid0, live, x6);
		let t106 = b2_l_p(l, lid0, live, x7);
		let t107: [uint32x4_t; 8] = lo(t106);
		let t108 = shl64(cat_w(t107, [Z; 8]), ((8u64) as u32));
		let t109: [uint32x4_t; 8] = lo(t105);
		let t110 = add64(cat_w(t109, [Z; 8]), t108);
		let t111 = (arg3 as *const u8).add(((gid0.wrapping_add((16u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t111 as *mut u32).add(0), uint32x4x2_t(t110[0], t110[8]));
			vst2q_u32((t111 as *mut u32).add(8), uint32x4x2_t(t110[1], t110[9]));
			vst2q_u32((t111 as *mut u32).add(16), uint32x4x2_t(t110[2], t110[10]));
			vst2q_u32((t111 as *mut u32).add(24), uint32x4x2_t(t110[3], t110[11]));
			vst2q_u32((t111 as *mut u32).add(32), uint32x4x2_t(t110[4], t110[12]));
			vst2q_u32((t111 as *mut u32).add(40), uint32x4x2_t(t110[5], t110[13]));
			vst2q_u32((t111 as *mut u32).add(48), uint32x4x2_t(t110[6], t110[14]));
			vst2q_u32((t111 as *mut u32).add(56), uint32x4x2_t(t110[7], t110[15]));
		} else {
			stj_u64(live, t110, |j| (t111 as *mut u64).add(j) as *mut u8);
		}
		let t112 = splat(x10);
		let mut t113x = [0u32; 32];
		let mut t113y = [0u32; 32];
		for r in 0..8 { vst1q_u32(t113x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t113y.as_mut_ptr().add(4 * r), t112[r]); }
		for j in 0..32 { t113x[j] = (t113x[j] as u32).checked_rem(t113y[j] as u32).unwrap_or(0) as u32; }
		let t114: [uint32x4_t; 8] = [vld1q_u32(t113x.as_ptr().add(0)), vld1q_u32(t113x.as_ptr().add(4)), vld1q_u32(t113x.as_ptr().add(8)), vld1q_u32(t113x.as_ptr().add(12)), vld1q_u32(t113x.as_ptr().add(16)), vld1q_u32(t113x.as_ptr().add(20)), vld1q_u32(t113x.as_ptr().add(24)), vld1q_u32(t113x.as_ptr().add(28))];
		let t115 = ix_on(live, t114);
		let t116 = ld_u64(arg0 as *const u8, t115, 8);
		let t117 = (arg3 as *const u8).add(((gid0.wrapping_add((17u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t117 as *mut u32).add(0), uint32x4x2_t(t116[0], t116[8]));
			vst2q_u32((t117 as *mut u32).add(8), uint32x4x2_t(t116[1], t116[9]));
			vst2q_u32((t117 as *mut u32).add(16), uint32x4x2_t(t116[2], t116[10]));
			vst2q_u32((t117 as *mut u32).add(24), uint32x4x2_t(t116[3], t116[11]));
			vst2q_u32((t117 as *mut u32).add(32), uint32x4x2_t(t116[4], t116[12]));
			vst2q_u32((t117 as *mut u32).add(40), uint32x4x2_t(t116[5], t116[13]));
			vst2q_u32((t117 as *mut u32).add(48), uint32x4x2_t(t116[6], t116[14]));
			vst2q_u32((t117 as *mut u32).add(56), uint32x4x2_t(t116[7], t116[15]));
		} else {
			stj_u64(live, t116, |j| (t117 as *mut u64).add(j) as *mut u8);
		}
		let t118 = b3_ll_p(l, lid0, live, x6, x8);
		let t119 = (arg3 as *const u8).add(((gid0.wrapping_add((18u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t119 as *mut u32).add(0), uint32x4x2_t(t118[0], t118[8]));
			vst2q_u32((t119 as *mut u32).add(8), uint32x4x2_t(t118[1], t118[9]));
			vst2q_u32((t119 as *mut u32).add(16), uint32x4x2_t(t118[2], t118[10]));
			vst2q_u32((t119 as *mut u32).add(24), uint32x4x2_t(t118[3], t118[11]));
			vst2q_u32((t119 as *mut u32).add(32), uint32x4x2_t(t118[4], t118[12]));
			vst2q_u32((t119 as *mut u32).add(40), uint32x4x2_t(t118[5], t118[13]));
			vst2q_u32((t119 as *mut u32).add(48), uint32x4x2_t(t118[6], t118[14]));
			vst2q_u32((t119 as *mut u32).add(56), uint32x4x2_t(t118[7], t118[15]));
		} else {
			stj_u64(live, t118, |j| (t119 as *mut u64).add(j) as *mut u8);
		}
		x12 = x6;
		x13 = 0u32;
		let mut t19 = live;
		loop {
			let t21 = bits(&t19);
			if t21.count_ones() <= 2 {
				let mut t22 = t21;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = words16(x7);
					let mut x7_j: u64 = ((t23[32 + j] as u64) << 32 | t23[j] as u64);
					let t24 = words8(x8);
					let mut x8_j: u32 = t24[j];
					let t120 = words16(x12);
					let mut x12_j: u64 = ((t120[32 + j] as u64) << 32 | t120[j] as u64);
					let mut x13_j: u32 = x13;
					loop {
						if !(((x13_j) < (((x8_j) & (7u32))))) { break; }
						x12_j = ((x12_j).wrapping_mul(3u64)).wrapping_add(x7_j);
						let t121 = x13_j;
						x13_j = (x13_j).wrapping_add(1u32);
					}
					let mut t122 = words16(x12);
					t122[j] = x12_j as u32;
					t122[32 + j] = (x12_j as u64 >> 32) as u32;
					x12 = regs16(t122);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t123 = splat(7u32);
			let t124 = and_r(x8, t123);
			let t125 = splat(x13);
			let t126 = clt_r(t125, t124);
			t19 = and_r(t19, t126);
			if !(any(&t19)) { break; }
			let t127 = mul64(x12, splat64(3u64));
			let t128 = add64(t127, x7);
			x12 = bsl_w(t19, t128, x12);
			let t129 = and_r(t19, live);
			let t130 = x13;
			x13 = (x13).wrapping_add(1u32);
		}
		let t131 = (arg3 as *const u8).add(((gid0.wrapping_add((19u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t131 as *mut u32).add(0), uint32x4x2_t(x12[0], x12[8]));
			vst2q_u32((t131 as *mut u32).add(8), uint32x4x2_t(x12[1], x12[9]));
			vst2q_u32((t131 as *mut u32).add(16), uint32x4x2_t(x12[2], x12[10]));
			vst2q_u32((t131 as *mut u32).add(24), uint32x4x2_t(x12[3], x12[11]));
			vst2q_u32((t131 as *mut u32).add(32), uint32x4x2_t(x12[4], x12[12]));
			vst2q_u32((t131 as *mut u32).add(40), uint32x4x2_t(x12[5], x12[13]));
			vst2q_u32((t131 as *mut u32).add(48), uint32x4x2_t(x12[6], x12[14]));
			vst2q_u32((t131 as *mut u32).add(56), uint32x4x2_t(x12[7], x12[15]));
		} else {
			stj_u64(live, x12, |j| (t131 as *mut u64).add(j) as *mut u8);
		}
		let t132 = add64(x6, splat64(a1));
		let t133 = add64(t132, splat64((a1).wrapping_shl((3u64) as u32)));
		let t134 = (arg3 as *const u8).add(((gid0.wrapping_add((20u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t134 as *mut u32).add(0), uint32x4x2_t(t133[0], t133[8]));
			vst2q_u32((t134 as *mut u32).add(8), uint32x4x2_t(t133[1], t133[9]));
			vst2q_u32((t134 as *mut u32).add(16), uint32x4x2_t(t133[2], t133[10]));
			vst2q_u32((t134 as *mut u32).add(24), uint32x4x2_t(t133[3], t133[11]));
			vst2q_u32((t134 as *mut u32).add(32), uint32x4x2_t(t133[4], t133[12]));
			vst2q_u32((t134 as *mut u32).add(40), uint32x4x2_t(t133[5], t133[13]));
			vst2q_u32((t134 as *mut u32).add(48), uint32x4x2_t(t133[6], t133[14]));
			vst2q_u32((t134 as *mut u32).add(56), uint32x4x2_t(t133[7], t133[15]));
		} else {
			stj_u64(live, t133, |j| (t134 as *mut u64).add(j) as *mut u8);
		}
		let t135 = splat(4294967295u32);
		let t136 = and_r(lo(x6), t135);
		let t137 = and_r(lo(x7), t135);
		let t138 = eq64(cat_w(t136, [Z; 8]), cat_w(t137, [Z; 8]));
		let mut t139 = [Z; 8];
		let t140 = and_r(live, t138);
		let t141 = bic_r(live, t138);
		{
			t139 = bsl_r(t140, t96, t139);
		}
		{
			let t142 = splat(2u32);
			t139 = bsl_r(t141, t142, t139);
		}
		let t143 = cat_w(lo(t139), [Z; 8]);
		let t144 = (arg3 as *const u8).add(((gid0.wrapping_add((21u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t144 as *mut u32).add(0), uint32x4x2_t(t143[0], t143[8]));
			vst2q_u32((t144 as *mut u32).add(8), uint32x4x2_t(t143[1], t143[9]));
			vst2q_u32((t144 as *mut u32).add(16), uint32x4x2_t(t143[2], t143[10]));
			vst2q_u32((t144 as *mut u32).add(24), uint32x4x2_t(t143[3], t143[11]));
			vst2q_u32((t144 as *mut u32).add(32), uint32x4x2_t(t143[4], t143[12]));
			vst2q_u32((t144 as *mut u32).add(40), uint32x4x2_t(t143[5], t143[13]));
			vst2q_u32((t144 as *mut u32).add(48), uint32x4x2_t(t143[6], t143[14]));
			vst2q_u32((t144 as *mut u32).add(56), uint32x4x2_t(t143[7], t143[15]));
		} else {
			stj_u64(live, t143, |j| (t144 as *mut u64).add(j) as *mut u8);
		}
		let t145: [uint32x4_t; 8] = core::array::from_fn(|r| vtstq_u32(vorrq_u32(x6[r], x6[(r + 8)]), vorrq_u32(x6[r], x6[(r + 8)])));
		let mut t146 = [Z; 8];
		let t147 = and_r(live, t145);
		let t148 = bic_r(live, t145);
		{
			let t149 = splat(5u32);
			t146 = bsl_r(t147, t149, t146);
		}
		{
			let t150 = splat(6u32);
			t146 = bsl_r(t148, t150, t146);
		}
		let t151 = cat_w(lo(t146), [Z; 8]);
		let t152 = (arg3 as *const u8).add(((gid0.wrapping_add((22u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t152 as *mut u32).add(0), uint32x4x2_t(t151[0], t151[8]));
			vst2q_u32((t152 as *mut u32).add(8), uint32x4x2_t(t151[1], t151[9]));
			vst2q_u32((t152 as *mut u32).add(16), uint32x4x2_t(t151[2], t151[10]));
			vst2q_u32((t152 as *mut u32).add(24), uint32x4x2_t(t151[3], t151[11]));
			vst2q_u32((t152 as *mut u32).add(32), uint32x4x2_t(t151[4], t151[12]));
			vst2q_u32((t152 as *mut u32).add(40), uint32x4x2_t(t151[5], t151[13]));
			vst2q_u32((t152 as *mut u32).add(48), uint32x4x2_t(t151[6], t151[14]));
			vst2q_u32((t152 as *mut u32).add(56), uint32x4x2_t(t151[7], t151[15]));
		} else {
			stj_u64(live, t151, |j| (t152 as *mut u64).add(j) as *mut u8);
		}
		let t153 = b4_ll_p(l, lid0, live, x6, x7);
		let t154 = (arg3 as *const u8).add(((gid0.wrapping_add((23u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t154 as *mut u32).add(0), uint32x4x2_t(t153[0], t153[8]));
			vst2q_u32((t154 as *mut u32).add(8), uint32x4x2_t(t153[1], t153[9]));
			vst2q_u32((t154 as *mut u32).add(16), uint32x4x2_t(t153[2], t153[10]));
			vst2q_u32((t154 as *mut u32).add(24), uint32x4x2_t(t153[3], t153[11]));
			vst2q_u32((t154 as *mut u32).add(32), uint32x4x2_t(t153[4], t153[12]));
			vst2q_u32((t154 as *mut u32).add(40), uint32x4x2_t(t153[5], t153[13]));
			vst2q_u32((t154 as *mut u32).add(48), uint32x4x2_t(t153[6], t153[14]));
			vst2q_u32((t154 as *mut u32).add(56), uint32x4x2_t(t153[7], t153[15]));
		} else {
			stj_u64(live, t153, |j| (t154 as *mut u64).add(j) as *mut u8);
		}
		let t155: u32;
		if ((((a1) & (1u64))) != (0u64)) {
			t155 = 8u32;
		} else {
			t155 = 4u32;
		}
		x14 = t155;
		let t156 = b5_r0ns_p(l, lid0, live, arg0, gid0.wrapping_mul(x14), x14, 8u32);
		let t157 = (arg3 as *const u8).add(((gid0.wrapping_add((24u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t157 as *mut u32).add(0), uint32x4x2_t(t156[0], t156[8]));
			vst2q_u32((t157 as *mut u32).add(8), uint32x4x2_t(t156[1], t156[9]));
			vst2q_u32((t157 as *mut u32).add(16), uint32x4x2_t(t156[2], t156[10]));
			vst2q_u32((t157 as *mut u32).add(24), uint32x4x2_t(t156[3], t156[11]));
			vst2q_u32((t157 as *mut u32).add(32), uint32x4x2_t(t156[4], t156[12]));
			vst2q_u32((t157 as *mut u32).add(40), uint32x4x2_t(t156[5], t156[13]));
			vst2q_u32((t157 as *mut u32).add(48), uint32x4x2_t(t156[6], t156[14]));
			vst2q_u32((t157 as *mut u32).add(56), uint32x4x2_t(t156[7], t156[15]));
		} else {
			stj_u64(live, t156, |j| (t157 as *mut u64).add(j) as *mut u8);
		}
		let t158 = if (gid0.wrapping_add(3u32) & 255u32) <= 224u32 { b6_u8_p(l, lid0, live, gid0.wrapping_add(3u32)) } else { b6_i_p(l, lid0, live, gid0.wrapping_add(3u32)) };
		let t159 = (arg3 as *const u8).add(((gid0.wrapping_add((25u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t159 as *mut u32).add(0), uint32x4x2_t(t158[0], t158[8]));
			vst2q_u32((t159 as *mut u32).add(8), uint32x4x2_t(t158[1], t158[9]));
			vst2q_u32((t159 as *mut u32).add(16), uint32x4x2_t(t158[2], t158[10]));
			vst2q_u32((t159 as *mut u32).add(24), uint32x4x2_t(t158[3], t158[11]));
			vst2q_u32((t159 as *mut u32).add(32), uint32x4x2_t(t158[4], t158[12]));
			vst2q_u32((t159 as *mut u32).add(40), uint32x4x2_t(t158[5], t158[13]));
			vst2q_u32((t159 as *mut u32).add(48), uint32x4x2_t(t158[6], t158[14]));
			vst2q_u32((t159 as *mut u32).add(56), uint32x4x2_t(t158[7], t158[15]));
		} else {
			stj_u64(live, t158, |j| (t159 as *mut u64).add(j) as *mut u8);
		}
		let t160 = splat(3u32);
		let t161 = and_r(lo(x6), t160);
		let t162 = eq64(cat_w(t161, [Z; 8]), splat64(0u64));
		let mut t163 = [Z; 16];
		let t164 = and_r(live, t162);
		let t165 = bic_r(live, t162);
		if any(&t164) {
			let t166: [uint32x4_t; 16];
			let t167 = bits(&t164);
			if t167.count_ones() <= 2 {
				let t168 = words16(x7);
				let t169 = words8(x8);
				let mut t170 = [0u32; 64];
				let mut t171 = t167;
				while t171 != 0 {
					let j = t171.trailing_zeros() as usize;
					t171 &= t171 - 1;
					let t172 = b7_ss_f(l, lid0, ((t168[32 + j] as u64) << 32 | t168[j] as u64), t169[j]);
					let t173: u64 = t172;
					t170[j] = t173 as u32;
					t170[32 + j] = (t173 >> 32) as u32;
				}
				t166 = regs16(t170);
			} else {
				t166 = b7_ll_p(l, lid0, t164, x7, x8);
			}
			t163 = bsl_w(t164, t166, t163);
		}
		{
			t163 = bsl_w(t165, x6, t163);
		}
		let t174 = (arg3 as *const u8).add(((gid0.wrapping_add((26u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t174 as *mut u32).add(0), uint32x4x2_t(t163[0], t163[8]));
			vst2q_u32((t174 as *mut u32).add(8), uint32x4x2_t(t163[1], t163[9]));
			vst2q_u32((t174 as *mut u32).add(16), uint32x4x2_t(t163[2], t163[10]));
			vst2q_u32((t174 as *mut u32).add(24), uint32x4x2_t(t163[3], t163[11]));
			vst2q_u32((t174 as *mut u32).add(32), uint32x4x2_t(t163[4], t163[12]));
			vst2q_u32((t174 as *mut u32).add(40), uint32x4x2_t(t163[5], t163[13]));
			vst2q_u32((t174 as *mut u32).add(48), uint32x4x2_t(t163[6], t163[14]));
			vst2q_u32((t174 as *mut u32).add(56), uint32x4x2_t(t163[7], t163[15]));
		} else {
			stj_u64(live, t163, |j| (t174 as *mut u64).add(j) as *mut u8);
		}
		x15 = (((((a1) & (7u64))) as u32)).wrapping_add(1u32);
		let t175 = b5_r0ns_p(l, lid0, live, arg0, gid0.wrapping_mul(x15), x15, x15);
		let t176 = b8_s_p(l, lid0, live, (8u32).wrapping_mul(x15));
		let t177 = and_r(t175, splat64(t176));
		let t178 = (arg3 as *const u8).add(((gid0.wrapping_add((27u32).wrapping_mul(x10))) as usize) * 8);
		if all(&live) {
			vst2q_u32((t178 as *mut u32).add(0), uint32x4x2_t(t177[0], t177[8]));
			vst2q_u32((t178 as *mut u32).add(8), uint32x4x2_t(t177[1], t177[9]));
			vst2q_u32((t178 as *mut u32).add(16), uint32x4x2_t(t177[2], t177[10]));
			vst2q_u32((t178 as *mut u32).add(24), uint32x4x2_t(t177[3], t177[11]));
			vst2q_u32((t178 as *mut u32).add(32), uint32x4x2_t(t177[4], t177[12]));
			vst2q_u32((t178 as *mut u32).add(40), uint32x4x2_t(t177[5], t177[13]));
			vst2q_u32((t178 as *mut u32).add(48), uint32x4x2_t(t177[6], t177[14]));
			vst2q_u32((t178 as *mut u32).add(56), uint32x4x2_t(t177[7], t177[15]));
		} else {
			stj_u64(live, t177, |j| (t178 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `ukl_popcount64`.
#[inline(always)]
unsafe fn b1_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[(r + 8)]))))));
	return res;
}

/// `ukl_clz64`.
#[inline(always)]
unsafe fn b2_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = core::array::from_fn(|r| vbslq_u32(vceqzq_u32(x0[(r + 8)]), vaddq_u32(vclzq_u32(x0[r]), vdupq_n_u32(32)), vclzq_u32(x0[(r + 8)])));
	return res;
}

/// `wide_step`.
#[inline(always)]
unsafe fn b3_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(1u32);
	let t1 = and_r(lo(x0), t0);
	let t2 = eq64(cat_w(t1, [Z; 8]), splat64(0u64));
	let t3 = and_r(live, t2);
	{
		let t4 = cat_w(lo(x1), [Z; 8]);
		res = bsl_w(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = shr64(x0, ((2u64) as u32));
		x2 = lo(t5);
		let t6 = sub_r(x2, t0);
		let t7 = cge_r(t6, x1);
		let t8 = and_r(live, t7);
		{
			let t9 = splat64(4294967295u64);
			res = bsl_w(t8, t9, res);
			live = bic_r(live, t8);
		}
		if any(&live) {
			let t10 = splat(2u32);
			let t11 = and_r(lo(x0), t10);
			let t12 = ne64(cat_w(t11, [Z; 8]), splat64(0u64));
			let t13 = and_r(live, t12);
			{
				let t14 = sub_r(x1, x2);
				let t15 = cat_w(lo(t14), [Z; 8]);
				res = bsl_w(t13, t15, res);
				live = bic_r(live, t13);
			}
			if any(&live) {
				let t16 = sub_r(x1, x2);
				let t17: u64 = (1u64).wrapping_shl((32u64) as u32);
				let t18 = splat((t17) as u32);
				let t19 = splat(((t17) >> 32) as u32);
				let t20 = orr_r(t18, t16);
				let t21 = cat_w(t20, lo(t19));
				res = bsl_w(live, t21, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `ukl_umulhi64`.
#[inline(always)]
unsafe fn b4_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let (mut t0l, mut t0h) = ([0u32; 32], [0u32; 32]);
	{ let v = (((((vgetq_lane_u32::<0>(x0[8]) as u64) << 32 | vgetq_lane_u32::<0>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<0>(x1[8]) as u64) << 32 | vgetq_lane_u32::<0>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[0] = v as u32; t0h[0] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<1>(x0[8]) as u64) << 32 | vgetq_lane_u32::<1>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<1>(x1[8]) as u64) << 32 | vgetq_lane_u32::<1>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[1] = v as u32; t0h[1] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<2>(x0[8]) as u64) << 32 | vgetq_lane_u32::<2>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<2>(x1[8]) as u64) << 32 | vgetq_lane_u32::<2>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[2] = v as u32; t0h[2] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<3>(x0[8]) as u64) << 32 | vgetq_lane_u32::<3>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<3>(x1[8]) as u64) << 32 | vgetq_lane_u32::<3>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[3] = v as u32; t0h[3] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<0>(x0[9]) as u64) << 32 | vgetq_lane_u32::<0>(x0[1]) as u64) as u64) as u128 * (((vgetq_lane_u32::<0>(x1[9]) as u64) << 32 | vgetq_lane_u32::<0>(x1[1]) as u64) as u64) as u128) >> 64) as u64; t0l[4] = v as u32; t0h[4] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<1>(x0[9]) as u64) << 32 | vgetq_lane_u32::<1>(x0[1]) as u64) as u64) as u128 * (((vgetq_lane_u32::<1>(x1[9]) as u64) << 32 | vgetq_lane_u32::<1>(x1[1]) as u64) as u64) as u128) >> 64) as u64; t0l[5] = v as u32; t0h[5] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<2>(x0[9]) as u64) << 32 | vgetq_lane_u32::<2>(x0[1]) as u64) as u64) as u128 * (((vgetq_lane_u32::<2>(x1[9]) as u64) << 32 | vgetq_lane_u32::<2>(x1[1]) as u64) as u64) as u128) >> 64) as u64; t0l[6] = v as u32; t0h[6] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<3>(x0[9]) as u64) << 32 | vgetq_lane_u32::<3>(x0[1]) as u64) as u64) as u128 * (((vgetq_lane_u32::<3>(x1[9]) as u64) << 32 | vgetq_lane_u32::<3>(x1[1]) as u64) as u64) as u128) >> 64) as u64; t0l[7] = v as u32; t0h[7] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<0>(x0[10]) as u64) << 32 | vgetq_lane_u32::<0>(x0[2]) as u64) as u64) as u128 * (((vgetq_lane_u32::<0>(x1[10]) as u64) << 32 | vgetq_lane_u32::<0>(x1[2]) as u64) as u64) as u128) >> 64) as u64; t0l[8] = v as u32; t0h[8] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<1>(x0[10]) as u64) << 32 | vgetq_lane_u32::<1>(x0[2]) as u64) as u64) as u128 * (((vgetq_lane_u32::<1>(x1[10]) as u64) << 32 | vgetq_lane_u32::<1>(x1[2]) as u64) as u64) as u128) >> 64) as u64; t0l[9] = v as u32; t0h[9] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<2>(x0[10]) as u64) << 32 | vgetq_lane_u32::<2>(x0[2]) as u64) as u64) as u128 * (((vgetq_lane_u32::<2>(x1[10]) as u64) << 32 | vgetq_lane_u32::<2>(x1[2]) as u64) as u64) as u128) >> 64) as u64; t0l[10] = v as u32; t0h[10] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<3>(x0[10]) as u64) << 32 | vgetq_lane_u32::<3>(x0[2]) as u64) as u64) as u128 * (((vgetq_lane_u32::<3>(x1[10]) as u64) << 32 | vgetq_lane_u32::<3>(x1[2]) as u64) as u64) as u128) >> 64) as u64; t0l[11] = v as u32; t0h[11] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<0>(x0[11]) as u64) << 32 | vgetq_lane_u32::<0>(x0[3]) as u64) as u64) as u128 * (((vgetq_lane_u32::<0>(x1[11]) as u64) << 32 | vgetq_lane_u32::<0>(x1[3]) as u64) as u64) as u128) >> 64) as u64; t0l[12] = v as u32; t0h[12] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<1>(x0[11]) as u64) << 32 | vgetq_lane_u32::<1>(x0[3]) as u64) as u64) as u128 * (((vgetq_lane_u32::<1>(x1[11]) as u64) << 32 | vgetq_lane_u32::<1>(x1[3]) as u64) as u64) as u128) >> 64) as u64; t0l[13] = v as u32; t0h[13] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<2>(x0[11]) as u64) << 32 | vgetq_lane_u32::<2>(x0[3]) as u64) as u64) as u128 * (((vgetq_lane_u32::<2>(x1[11]) as u64) << 32 | vgetq_lane_u32::<2>(x1[3]) as u64) as u64) as u128) >> 64) as u64; t0l[14] = v as u32; t0h[14] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<3>(x0[11]) as u64) << 32 | vgetq_lane_u32::<3>(x0[3]) as u64) as u64) as u128 * (((vgetq_lane_u32::<3>(x1[11]) as u64) << 32 | vgetq_lane_u32::<3>(x1[3]) as u64) as u64) as u128) >> 64) as u64; t0l[15] = v as u32; t0h[15] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<0>(x0[12]) as u64) << 32 | vgetq_lane_u32::<0>(x0[4]) as u64) as u64) as u128 * (((vgetq_lane_u32::<0>(x1[12]) as u64) << 32 | vgetq_lane_u32::<0>(x1[4]) as u64) as u64) as u128) >> 64) as u64; t0l[16] = v as u32; t0h[16] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<1>(x0[12]) as u64) << 32 | vgetq_lane_u32::<1>(x0[4]) as u64) as u64) as u128 * (((vgetq_lane_u32::<1>(x1[12]) as u64) << 32 | vgetq_lane_u32::<1>(x1[4]) as u64) as u64) as u128) >> 64) as u64; t0l[17] = v as u32; t0h[17] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<2>(x0[12]) as u64) << 32 | vgetq_lane_u32::<2>(x0[4]) as u64) as u64) as u128 * (((vgetq_lane_u32::<2>(x1[12]) as u64) << 32 | vgetq_lane_u32::<2>(x1[4]) as u64) as u64) as u128) >> 64) as u64; t0l[18] = v as u32; t0h[18] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<3>(x0[12]) as u64) << 32 | vgetq_lane_u32::<3>(x0[4]) as u64) as u64) as u128 * (((vgetq_lane_u32::<3>(x1[12]) as u64) << 32 | vgetq_lane_u32::<3>(x1[4]) as u64) as u64) as u128) >> 64) as u64; t0l[19] = v as u32; t0h[19] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<0>(x0[13]) as u64) << 32 | vgetq_lane_u32::<0>(x0[5]) as u64) as u64) as u128 * (((vgetq_lane_u32::<0>(x1[13]) as u64) << 32 | vgetq_lane_u32::<0>(x1[5]) as u64) as u64) as u128) >> 64) as u64; t0l[20] = v as u32; t0h[20] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<1>(x0[13]) as u64) << 32 | vgetq_lane_u32::<1>(x0[5]) as u64) as u64) as u128 * (((vgetq_lane_u32::<1>(x1[13]) as u64) << 32 | vgetq_lane_u32::<1>(x1[5]) as u64) as u64) as u128) >> 64) as u64; t0l[21] = v as u32; t0h[21] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<2>(x0[13]) as u64) << 32 | vgetq_lane_u32::<2>(x0[5]) as u64) as u64) as u128 * (((vgetq_lane_u32::<2>(x1[13]) as u64) << 32 | vgetq_lane_u32::<2>(x1[5]) as u64) as u64) as u128) >> 64) as u64; t0l[22] = v as u32; t0h[22] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<3>(x0[13]) as u64) << 32 | vgetq_lane_u32::<3>(x0[5]) as u64) as u64) as u128 * (((vgetq_lane_u32::<3>(x1[13]) as u64) << 32 | vgetq_lane_u32::<3>(x1[5]) as u64) as u64) as u128) >> 64) as u64; t0l[23] = v as u32; t0h[23] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<0>(x0[14]) as u64) << 32 | vgetq_lane_u32::<0>(x0[6]) as u64) as u64) as u128 * (((vgetq_lane_u32::<0>(x1[14]) as u64) << 32 | vgetq_lane_u32::<0>(x1[6]) as u64) as u64) as u128) >> 64) as u64; t0l[24] = v as u32; t0h[24] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<1>(x0[14]) as u64) << 32 | vgetq_lane_u32::<1>(x0[6]) as u64) as u64) as u128 * (((vgetq_lane_u32::<1>(x1[14]) as u64) << 32 | vgetq_lane_u32::<1>(x1[6]) as u64) as u64) as u128) >> 64) as u64; t0l[25] = v as u32; t0h[25] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<2>(x0[14]) as u64) << 32 | vgetq_lane_u32::<2>(x0[6]) as u64) as u64) as u128 * (((vgetq_lane_u32::<2>(x1[14]) as u64) << 32 | vgetq_lane_u32::<2>(x1[6]) as u64) as u64) as u128) >> 64) as u64; t0l[26] = v as u32; t0h[26] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<3>(x0[14]) as u64) << 32 | vgetq_lane_u32::<3>(x0[6]) as u64) as u64) as u128 * (((vgetq_lane_u32::<3>(x1[14]) as u64) << 32 | vgetq_lane_u32::<3>(x1[6]) as u64) as u64) as u128) >> 64) as u64; t0l[27] = v as u32; t0h[27] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<0>(x0[15]) as u64) << 32 | vgetq_lane_u32::<0>(x0[7]) as u64) as u64) as u128 * (((vgetq_lane_u32::<0>(x1[15]) as u64) << 32 | vgetq_lane_u32::<0>(x1[7]) as u64) as u64) as u128) >> 64) as u64; t0l[28] = v as u32; t0h[28] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<1>(x0[15]) as u64) << 32 | vgetq_lane_u32::<1>(x0[7]) as u64) as u64) as u128 * (((vgetq_lane_u32::<1>(x1[15]) as u64) << 32 | vgetq_lane_u32::<1>(x1[7]) as u64) as u64) as u128) >> 64) as u64; t0l[29] = v as u32; t0h[29] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<2>(x0[15]) as u64) << 32 | vgetq_lane_u32::<2>(x0[7]) as u64) as u64) as u128 * (((vgetq_lane_u32::<2>(x1[15]) as u64) << 32 | vgetq_lane_u32::<2>(x1[7]) as u64) as u64) as u128) >> 64) as u64; t0l[30] = v as u32; t0h[30] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<3>(x0[15]) as u64) << 32 | vgetq_lane_u32::<3>(x0[7]) as u64) as u64) as u128 * (((vgetq_lane_u32::<3>(x1[15]) as u64) << 32 | vgetq_lane_u32::<3>(x1[7]) as u64) as u64) as u128) >> 64) as u64; t0l[31] = v as u32; t0h[31] = (v >> 32) as u32; }
	let t1: [uint32x4_t; 8] = [vld1q_u32(t0l.as_ptr().add(0)), vld1q_u32(t0l.as_ptr().add(4)), vld1q_u32(t0l.as_ptr().add(8)), vld1q_u32(t0l.as_ptr().add(12)), vld1q_u32(t0l.as_ptr().add(16)), vld1q_u32(t0l.as_ptr().add(20)), vld1q_u32(t0l.as_ptr().add(24)), vld1q_u32(t0l.as_ptr().add(28))];
	let t2: [uint32x4_t; 8] = [vld1q_u32(t0h.as_ptr().add(0)), vld1q_u32(t0h.as_ptr().add(4)), vld1q_u32(t0h.as_ptr().add(8)), vld1q_u32(t0h.as_ptr().add(12)), vld1q_u32(t0h.as_ptr().add(16)), vld1q_u32(t0h.as_ptr().add(20)), vld1q_u32(t0h.as_ptr().add(24)), vld1q_u32(t0h.as_ptr().add(28))];
	res = cat_w(t1, t2);
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b5_r0ns_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1f: u32, x1s: u32, x2: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0: [uint32x4_t; 16];
		if (x1s) == 8u32 && ((x1f) as u64) + 31 * ((x1s) as u64) <= u32::MAX as u64 && all(&live) {
			let t1 = (arg0 as *const u8).add(((x1f) as usize) * 1);
			let t2 = vld2q_u32((t1 as *const u32).add(0));
			let t3 = vld2q_u32((t1 as *const u32).add(8));
			let t4 = vld2q_u32((t1 as *const u32).add(16));
			let t5 = vld2q_u32((t1 as *const u32).add(24));
			let t6 = vld2q_u32((t1 as *const u32).add(32));
			let t7 = vld2q_u32((t1 as *const u32).add(40));
			let t8 = vld2q_u32((t1 as *const u32).add(48));
			let t9 = vld2q_u32((t1 as *const u32).add(56));
			t0 = [t2.0, t3.0, t4.0, t5.0, t6.0, t7.0, t8.0, t9.0, t2.1, t3.1, t4.1, t5.1, t6.1, t7.1, t8.1, t9.1];
		} else {
			let mut t10 = [Z; 16];
			if ((x1f) as u64) + 31 * ((x1s) as u64) <= u32::MAX as u64 && all(&live) {
				let t11 = (arg0 as *const u8).add(((x1f) as usize) * 1);
				let t12 = ((x1s) as usize) * 1;
				t10 = ldj_u64(|j| t11.add(j * t12) as *const u8);
			} else {
				let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s)));
				let t14 = ix_on(live, t13);
				t10 = ld_u64(arg0 as *const u8, t14, 1);
			}
			t0 = t10;
		}
		res = t0;
		return res;
	}
	if ((x2) == (4u32)) {
		let t15: [uint32x4_t; 8];
		if (x1s) == 4u32 && ((x1f) as u64) + 31 * ((x1s) as u64) <= u32::MAX as u64 && all(&live) {
			let t16 = (arg0 as *const u8).add(((x1f) as usize) * 1);
			t15 = core::array::from_fn(|r| vld1q_u32((t16 as *const u32).add(4 * r)));
		} else {
			let mut t17 = [Z; 8];
			if ((x1f) as u64) + 31 * ((x1s) as u64) <= u32::MAX as u64 && all(&live) {
				let t18 = (arg0 as *const u8).add(((x1f) as usize) * 1);
				let t19 = ((x1s) as usize) * 1;
				t17 = ldj_u32(|j| t18.add(j * t19) as *const u8);
			} else {
				let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s)));
				let t21 = ix_on(live, t20);
				t17 = ld_u32(arg0 as *const u8, t21, 1);
			}
			t15 = t17;
		}
		res = cat_w(lo(t15), [Z; 8]);
		return res;
	}
	if ((x2) == (2u32)) {
		let t22: [uint32x4_t; 8];
		if (x1s) == 2u32 && ((x1f) as u64) + 31 * ((x1s) as u64) <= u32::MAX as u64 && all(&live) {
			let t23 = (arg0 as *const u8).add(((x1f) as usize) * 1);
			t22 = core::array::from_fn(|r| vmovl_u16(vld1_u16((t23 as *const u16).add(4 * r))));
		} else {
			let mut t24 = [Z; 8];
			if ((x1f) as u64) + 31 * ((x1s) as u64) <= u32::MAX as u64 && all(&live) {
				let t25 = (arg0 as *const u8).add(((x1f) as usize) * 1);
				let t26 = ((x1s) as usize) * 1;
				t24 = ldj_u16(|j| t25.add(j * t26) as *const u8);
			} else {
				let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s)));
				let t28 = ix_on(live, t27);
				t24 = ld_u16(arg0 as *const u8, t28, 1);
			}
			t22 = t24;
		}
		res = cat_w(lo(t22), [Z; 8]);
		return res;
	}
	if ((x2) == (1u32)) {
		let t29: [uint32x4_t; 8];
		if (x1s) == 1u32 && ((x1f) as u64) + 31 * ((x1s) as u64) <= u32::MAX as u64 && all(&live) {
			let t30 = (arg0 as *const u8).add(((x1f) as usize) * 1);
			let t31 = vmovl_u8(vld1_u8(t30.add(0)));
			let t32 = vmovl_u8(vld1_u8(t30.add(8)));
			let t33 = vmovl_u8(vld1_u8(t30.add(16)));
			let t34 = vmovl_u8(vld1_u8(t30.add(24)));
			t29 = [vmovl_u16(vget_low_u16(t31)), vmovl_u16(vget_high_u16(t31)), vmovl_u16(vget_low_u16(t32)), vmovl_u16(vget_high_u16(t32)), vmovl_u16(vget_low_u16(t33)), vmovl_u16(vget_high_u16(t33)), vmovl_u16(vget_low_u16(t34)), vmovl_u16(vget_high_u16(t34))];
		} else {
			let mut t35 = [Z; 8];
			if ((x1f) as u64) + 31 * ((x1s) as u64) <= u32::MAX as u64 && all(&live) {
				let t36 = (arg0 as *const u8).add(((x1f) as usize) * 1);
				let t37 = ((x1s) as usize) * 1;
				t35 = ldj_u8(|j| t36.add(j * t37) as *const u8);
			} else {
				let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s)));
				let t39 = ix_on(live, t38);
				t35 = ld_u8(arg0 as *const u8, t39, 1);
			}
			t29 = t35;
		}
		res = cat_w(lo(t29), [Z; 8]);
		return res;
	}
	let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s)));
	let t41: [uint32x4_t; 8] = lo(t40);
	let t42 = add64(splat64(((((((arg0) as usize as u64)) as usize as *const u8)) as usize as u64)), cat_w(t41, [Z; 8]));
	let t43 = splat(7u32);
	let t44 = and_r(lo(t42), t43);
	let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s)));
	let t46: [uint32x4_t; 8] = lo(t45);
	let t47 = add64(splat64(((arg0) as usize as u64)), cat_w(t46, [Z; 8]));
	let t48 = cat_w(lo(t47), hi(t47));
	let t49: [uint32x4_t; 8] = lo(t44);
	x3 = sub64(t48, cat_w(t49, [Z; 8]));
	let t50 = addrs_w(x3, live);
	let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s)));
	let t52: [uint32x4_t; 8] = lo(t51);
	let t53 = add64(splat64(((((((arg0) as usize as u64)) as usize as *const u8)) as usize as u64)), cat_w(t52, [Z; 8]));
	let t54 = and_r(lo(t53), t43);
	let t55 = splat(8u32);
	x4 = mul_r(t54, t55);
	let t56 = ldj_u64(|j| (t50[j] as *const u8) as *const u8);
	let t57: [uint32x4_t; 8] = lo(x4);
	x5 = shrv64(t56, t57);
	let t58 = [Z; 8];
	let t59 = cne_r(x4, t58);
	let t60 = splat((x2).wrapping_mul(8u32));
	let t61 = add_r(x4, t60);
	let t62 = splat(64u32);
	let t63 = cgt_r(t61, t62);
	let t64 = and_r(t59, t63);
	let mut t65 = [Z; 16];
	let t66 = and_r(live, t64);
	let t67 = bic_r(live, t64);
	{
		let t68 = add64(x3, splat64((1u64).wrapping_mul(8u64)));
		let t69: [usize; 32] = core::array::from_fn(|j| t50[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let t70 = ldj_u64(|j| (t69[j] as *const u8) as *const u8);
		let t71 = sub_r(t62, x4);
		let t72: [uint32x4_t; 8] = lo(t71);
		let t73 = shlv64(t70, t72);
		let t74 = orr_r(x5, t73);
		t65 = bsl_w(t66, t74, t65);
	}
	{
		t65 = bsl_w(t67, x5, t65);
	}
	res = t65;
	return res;
}

/// `wide_part`.
#[inline(always)]
unsafe fn b6_i_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = iota(x0);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t2 = splat(255u32);
	let t3 = and_r(t0, t2);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(1000)));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(1000)));
	let t6 = cat_w(lo(t4), lo(t5));
	let t7: [uint32x4_t; 8] = lo(t3);
	res = add64(t6, cat_w(t7, [Z; 8]));
	return res;
}

/// `wide_part`.
#[inline(always)]
unsafe fn b6_u8_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = iota((x0 & 255u32));
	let t1: [uint32x4_t; 8] = lo(t0);
	let t2 = add64(splat64(((((((((x0 >> 8)) as u64)).wrapping_mul(1000u64)) as usize as *const u8)) as usize as u64)), cat_w(t1, [Z; 8]));
	res = cat_w(lo(t2), hi(t2));
	return res;
}

/// `wide_rare`.
#[inline(always)]
unsafe fn b7_ss_f(l: &Launch, lid0: u32, x0: u64, x1: u32) -> u64 {
	let mut x2: u64 = 0;
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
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
unsafe fn b7_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3: u32 = 0;
	let mut x2 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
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
				let t3 = words8(x1);
				let mut x1_j: u32 = t3[j];
				let t4 = words16(x2);
				let mut x2_j: u64 = ((t4[32 + j] as u64) << 32 | t4[j] as u64);
				let mut x3_j: u32 = x3;
				loop {
					if !(((x3_j) < (((x1_j) & (15u32))))) { break; }
					x2_j = ((x2_j).wrapping_mul(31u64)).wrapping_add(((x3_j) as u64));
					x3_j = (x3_j).wrapping_add(2u32);
				}
				let mut t5 = words16(x2);
				t5[j] = x2_j as u32;
				t5[32 + j] = (x2_j as u64 >> 32) as u32;
				x2 = regs16(t5);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t6 = splat(15u32);
		let t7 = and_r(x1, t6);
		let t8 = splat(x3);
		let t9 = clt_r(t8, t7);
		t0 = and_r(t0, t9);
		if !(any(&t0)) { break; }
		let t10 = mul64(x2, splat64(31u64));
		let t11 = add64(t10, splat64(((x3) as u64)));
		x2 = bsl_w(t0, t11, x2);
		let t12 = and_r(t0, live);
		x3 = (x3).wrapping_add(2u32);
	}
	res = x2;
	return res;
}

/// `ukl_mask64`.
#[inline(always)]
unsafe fn b8_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u64 {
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

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn wide_lanes_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let arg3: *const u8 = (*argv.add(3) as *const *const u8).read_unaligned();
	let x4: *const u8 = *argv.add(4);
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let x6: u32 = (*argv.add(6) as *const u32).read_unaligned();
	let mut t332: bool = !(arg5).is_null();
	if t332 {
		let mut t333: bool = ((l.group[0]) >= ((arg5.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t333 {
			t333 = ((l.group[1]) >= ((arg5.wrapping_add(((((x6).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t334: bool = t333;
		if !t334 {
			t334 = ((l.group[2]) >= ((arg5.wrapping_add(((((x6).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t332 = t334;
	}
	if t332 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 32 <= n {
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2r3sg_p(l, lid0, splat(u32::MAX), arg0, arg1, arg2, arg3, x4);
		}
		lid0 += 32;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t335: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
		let mut live = t335;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2r3sg_p(l, lid0, live, arg0, arg1, arg2, arg3, x4);
		}
	}
}
