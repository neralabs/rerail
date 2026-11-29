//! `exits_lanes` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `exits_lanes_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgis_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32, x8: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
    let a1: u32 = (x5.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	let mut x15: u32 = 0;
	let [mut x9, mut x11, mut x12, mut x14, mut x16, mut x13_0, mut x13_4, mut x13_8, mut x13_12, mut x13_16] = [[Z; 8]; 10];
	let mut x10 = [Z; 16];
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
		let mut t4: [uint32x4_t; 8];
		if all(&live) {
			let t5 = (arg0 as *const u32).add((gid0) as usize);
			t4 = [vld1q_u32(t5.add(0)), vld1q_u32(t5.add(4)), vld1q_u32(t5.add(8)), vld1q_u32(t5.add(12)), vld1q_u32(t5.add(16)), vld1q_u32(t5.add(20)), vld1q_u32(t5.add(24)), vld1q_u32(t5.add(28))];
		} else {
			let t6 = ix_on(live, t0);
			let t7 = arg0 as *const u32;
			let mut t8 = [Z; 8];
			let t9 = words8(t6);
			t8 = ldj_u32(|j| t7.add(t9[j] as usize) as *const u8);
			t4 = t8;
		}
		x9 = t4;
		let t10 = b1_r1sl_p(l, lid0, live, arg1, a1, x9);
		if ((gid0.wrapping_mul(4u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t11 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32)) as usize);
			let t12 = (4u32) as usize;
			stj_u32(live, t10, |j| t11.add(j * t12) as *mut u8);
		} else {
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t14 = words8(t13);
			stj_u32(live, t10, |j| (arg4 as *mut u32).add(t14[j] as usize) as *mut u8);
		}
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x9[r], vdupq_n_u32(977)));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x9[r], vdupq_n_u32(977)));
		x10 = cat_w(lo(t15), lo(t16));
		x11 = b2_ssl_p(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u32, x10);
		x12 = b3_r3nl_p(l, lid0, live, arg3, gid0.wrapping_mul(16u32), 16u32, x10);
		let t17 = splat(100u32);
		let t18 = mul_r(x11, t17);
		let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32)));
		let t20 = sub_r(x12, t19);
		let t21 = add_r(t18, t20);
		if ((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t22 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as usize);
			let t23 = (4u32) as usize;
			stj_u32(live, t21, |j| t22.add(j * t23) as *mut u8);
		} else {
			let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t25 = words8(t24);
			stj_u32(live, t21, |j| (arg4 as *mut u32).add(t25[j] as usize) as *mut u8);
		}
		let t26 = b4_l_p(l, lid0, live, x9);
		let t27 = iota(0u32);
		let t28 = ix_on(live, t27);
		x13_0 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t28, 20);
		let t29 = ix_on(live, t27);
		x13_4 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(4) as *const u8, t29, 20);
		let t30 = ix_on(live, t27);
		x13_8 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(8) as *const u8, t30, 20);
		let t31 = ix_on(live, t27);
		x13_12 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(12) as *const u8, t31, 20);
		let t32 = ix_on(live, t27);
		x13_16 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(16) as *const u8, t32, 20);
		let t33 = sub_r(x13_4, x13_0);
		let t34 = splat(2u32);
		let t35 = mul_r(t34, t33);
		let t36 = add_r(x13_12, t35);
		let t37 = splat(16u32);
		let t38 = mul_r(t37, x13_8);
		let t39 = add_r(t36, t38);
		let t40 = splat(64u32);
		let t41 = mul_r(t40, x13_16);
		let t42 = add_r(t39, t41);
		if ((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t43 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as usize);
			let t44 = (4u32) as usize;
			stj_u32(live, t42, |j| t43.add(j * t44) as *mut u8);
		} else {
			let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t46 = words8(t45);
			stj_u32(live, t42, |j| (arg4 as *mut u32).add(t46[j] as usize) as *mut u8);
		}
		let t47 = iota(x7);
		x14 = sub_r(t0, t47);
		x15 = b5_ssil_p(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u32, x7, x9);
		let t48 = mul_r(t37, x14);
		let t49 = splat(10u32);
		let t50 = add_r(t48, t49);
		let t51 = b6_r3lil_p(l, lid0, live, arg3, t50, x7, x9);
		x15 = (x15).wrapping_add(t51);
		x16 = splat(((-2i32) as u32));
		let t52 = [Z; 8];
		let t53 = ceq_r(t47, t52);
		let t54 = and_r(live, t53);
		{
			let t55: *const u8 = arg2.wrapping_add((((((2u32).wrapping_mul(a1)).wrapping_mul(x8)) as u64)).wrapping_mul(4u64) as usize);
			let t56 = b7_sss_p(l, lid0, t54, t55, a1, (((5u32).wrapping_mul(x8)).wrapping_add(3u32)).checked_rem(a1).unwrap_or(0));
			x16 = bsl_r(t54, t56, x16);
		}
		let t57 = splat(x15);
		let t58 = add_r(x16, t57);
		if ((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t59 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as usize);
			let t60 = (4u32) as usize;
			stj_u32(live, t58, |j| t59.add(j * t60) as *mut u8);
		} else {
			let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t62 = words8(t61);
			stj_u32(live, t58, |j| (arg4 as *mut u32).add(t62[j] as usize) as *mut u8);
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
	let [mut x9, mut x11, mut x12, mut x14, mut x16, mut x13_0, mut x13_4, mut x13_8, mut x13_12, mut x13_16] = [[Z; 8]; 10];
	let mut x10 = [Z; 16];
	let mut live = splat(u32::MAX);
	if ((gid0) as u64 + 31) < ((a0) as u64) {
		let t0 = (arg0 as *const u32).add((gid0) as usize);
		x9 = [vld1q_u32(t0.add(0)), vld1q_u32(t0.add(4)), vld1q_u32(t0.add(8)), vld1q_u32(t0.add(12)), vld1q_u32(t0.add(16)), vld1q_u32(t0.add(20)), vld1q_u32(t0.add(24)), vld1q_u32(t0.add(28))];
		let t1 = b1_r1sl_f(l, lid0, arg1, a1, x9);
		if ((gid0.wrapping_mul(4u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t2 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32)) as usize);
			let t3 = (4u32) as usize;
			stjf_u32(t1, |j| t2.add(j * t3) as *mut u8);
		} else {
			let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t5 = words8(t4);
			stjf_u32(t1, |j| (arg4 as *mut u32).add(t5[j] as usize) as *mut u8);
		}
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x9[r], vdupq_n_u32(977)));
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x9[r], vdupq_n_u32(977)));
		x10 = cat_w(lo(t6), lo(t7));
		x11 = b2_ssl_f(l, lid0, ((0u64) as u64 as usize as *const u8), 0u32, x10);
		x12 = b3_r3nl_f(l, lid0, arg3, gid0.wrapping_mul(16u32), 16u32, x10);
		let t8 = splat(100u32);
		let t9 = mul_r(x11, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32)));
		let t11 = sub_r(x12, t10);
		let t12 = add_r(t9, t11);
		if ((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t13 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as usize);
			let t14 = (4u32) as usize;
			stjf_u32(t12, |j| t13.add(j * t14) as *mut u8);
		} else {
			let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t16 = words8(t15);
			stjf_u32(t12, |j| (arg4 as *mut u32).add(t16[j] as usize) as *mut u8);
		}
		let t17 = b4_l_f(l, lid0, x9);
		let t18 = iota(0u32);
		x13_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 20);
		x13_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t18, 20);
		x13_8 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(8) as *const u8, t18, 20);
		x13_12 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(12) as *const u8, t18, 20);
		x13_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t18, 20);
		let t19 = sub_r(x13_4, x13_0);
		let t20 = splat(2u32);
		let t21 = mul_r(t20, t19);
		let t22 = add_r(x13_12, t21);
		let t23 = splat(16u32);
		let t24 = mul_r(t23, x13_8);
		let t25 = add_r(t22, t24);
		let t26 = splat(64u32);
		let t27 = mul_r(t26, x13_16);
		let t28 = add_r(t25, t27);
		if ((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t29 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as usize);
			let t30 = (4u32) as usize;
			stjf_u32(t28, |j| t29.add(j * t30) as *mut u8);
		} else {
			let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t32 = words8(t31);
			stjf_u32(t28, |j| (arg4 as *mut u32).add(t32[j] as usize) as *mut u8);
		}
		let t33 = iota(gid0);
		let t34 = iota(x7);
		x14 = sub_r(t33, t34);
		x15 = b5_ssil_f(l, lid0, ((0u64) as u64 as usize as *const u8), 0u32, x7, x9);
		let t35 = mul_r(t23, x14);
		let t36 = splat(10u32);
		let t37 = add_r(t35, t36);
		let t38 = b6_r3lil_f(l, lid0, arg3, t37, x7, x9);
		x15 = (x15).wrapping_add(t38);
		x16 = splat(((-2i32) as u32));
		if (((x7) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x7) as u64) || ((0u32) as u64) > ((x7) as u64 + 31))) {
		} else if false {
			let t39: *const u8 = arg2.wrapping_add((((((2u32).wrapping_mul(a1)).wrapping_mul(x8)) as u64)).wrapping_mul(4u64) as usize);
			x16 = b7_sss_f(l, lid0, t39, a1, (((5u32).wrapping_mul(x8)).wrapping_add(3u32)).checked_rem(a1).unwrap_or(0));
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t40 = [Z; 8];
			let t41 = ceq_r(t34, t40);
			let t42 = and_r(live, t41);
			{
				let t43: *const u8 = arg2.wrapping_add((((((2u32).wrapping_mul(a1)).wrapping_mul(x8)) as u64)).wrapping_mul(4u64) as usize);
				let t44 = b7_sss_p(l, lid0, t42, t43, a1, (((5u32).wrapping_mul(x8)).wrapping_add(3u32)).checked_rem(a1).unwrap_or(0));
				x16 = bsl_r(t42, t44, x16);
			}
		}
		let t45 = splat(x15);
		let t46 = add_r(x16, t45);
		if ((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t47 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as usize);
			let t48 = (4u32) as usize;
			stjf_u32(t46, |j| t47.add(j * t48) as *mut u8);
		} else {
			let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t50 = words8(t49);
			stjf_u32(t46, |j| (arg4 as *mut u32).add(t50[j] as usize) as *mut u8);
		}
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && ((gid0) as u64) >= ((a0) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t51 = iota(gid0);
		let t52 = splat(a0);
		let t53 = cge_r(t51, t52);
		let t54 = and_r(live, t53);
		{
			live = bic_r(live, t54);
		}
		if any(&live) {
			let mut t55: [uint32x4_t; 8];
			if all(&live) {
				let t56 = (arg0 as *const u32).add((gid0) as usize);
				t55 = [vld1q_u32(t56.add(0)), vld1q_u32(t56.add(4)), vld1q_u32(t56.add(8)), vld1q_u32(t56.add(12)), vld1q_u32(t56.add(16)), vld1q_u32(t56.add(20)), vld1q_u32(t56.add(24)), vld1q_u32(t56.add(28))];
			} else {
				let t57 = ix_on(live, t51);
				let t58 = arg0 as *const u32;
				let mut t59 = [Z; 8];
				let t60 = words8(t57);
				t59 = ldj_u32(|j| t58.add(t60[j] as usize) as *const u8);
				t55 = t59;
			}
			x9 = t55;
			let t61 = b1_r1sl_p(l, lid0, live, arg1, a1, x9);
			if ((gid0.wrapping_mul(4u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
				let t62 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32)) as usize);
				let t63 = (4u32) as usize;
				stj_u32(live, t61, |j| t62.add(j * t63) as *mut u8);
			} else {
				let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
				let t65 = words8(t64);
				stj_u32(live, t61, |j| (arg4 as *mut u32).add(t65[j] as usize) as *mut u8);
			}
			let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x9[r], vdupq_n_u32(977)));
			let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x9[r], vdupq_n_u32(977)));
			x10 = cat_w(lo(t66), lo(t67));
			x11 = b2_ssl_p(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u32, x10);
			x12 = b3_r3nl_p(l, lid0, live, arg3, gid0.wrapping_mul(16u32), 16u32, x10);
			let t68 = splat(100u32);
			let t69 = mul_r(x11, t68);
			let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32)));
			let t71 = sub_r(x12, t70);
			let t72 = add_r(t69, t71);
			if ((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
				let t73 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as usize);
				let t74 = (4u32) as usize;
				stj_u32(live, t72, |j| t73.add(j * t74) as *mut u8);
			} else {
				let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
				let t76 = words8(t75);
				stj_u32(live, t72, |j| (arg4 as *mut u32).add(t76[j] as usize) as *mut u8);
			}
			let t77 = b4_l_p(l, lid0, live, x9);
			let t78 = iota(0u32);
			let t79 = ix_on(live, t78);
			x13_0 = ld_u32((t77.as_ptr() as *const u8) as *const u8, t79, 20);
			let t80 = ix_on(live, t78);
			x13_4 = ld_u32((t77.as_ptr() as *const u8).wrapping_add(4) as *const u8, t80, 20);
			let t81 = ix_on(live, t78);
			x13_8 = ld_u32((t77.as_ptr() as *const u8).wrapping_add(8) as *const u8, t81, 20);
			let t82 = ix_on(live, t78);
			x13_12 = ld_u32((t77.as_ptr() as *const u8).wrapping_add(12) as *const u8, t82, 20);
			let t83 = ix_on(live, t78);
			x13_16 = ld_u32((t77.as_ptr() as *const u8).wrapping_add(16) as *const u8, t83, 20);
			let t84 = sub_r(x13_4, x13_0);
			let t85 = splat(2u32);
			let t86 = mul_r(t85, t84);
			let t87 = add_r(x13_12, t86);
			let t88 = splat(16u32);
			let t89 = mul_r(t88, x13_8);
			let t90 = add_r(t87, t89);
			let t91 = splat(64u32);
			let t92 = mul_r(t91, x13_16);
			let t93 = add_r(t90, t92);
			if ((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
				let t94 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as usize);
				let t95 = (4u32) as usize;
				stj_u32(live, t93, |j| t94.add(j * t95) as *mut u8);
			} else {
				let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
				let t97 = words8(t96);
				stj_u32(live, t93, |j| (arg4 as *mut u32).add(t97[j] as usize) as *mut u8);
			}
			let t98 = iota(x7);
			x14 = sub_r(t51, t98);
			x15 = b5_ssil_p(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u32, x7, x9);
			let t99 = mul_r(t88, x14);
			let t100 = splat(10u32);
			let t101 = add_r(t99, t100);
			let t102 = b6_r3lil_p(l, lid0, live, arg3, t101, x7, x9);
			x15 = (x15).wrapping_add(t102);
			x16 = splat(((-2i32) as u32));
			let t103 = [Z; 8];
			let t104 = ceq_r(t98, t103);
			let t105 = and_r(live, t104);
			{
				let t106: *const u8 = arg2.wrapping_add((((((2u32).wrapping_mul(a1)).wrapping_mul(x8)) as u64)).wrapping_mul(4u64) as usize);
				let t107 = b7_sss_p(l, lid0, t105, t106, a1, (((5u32).wrapping_mul(x8)).wrapping_add(3u32)).checked_rem(a1).unwrap_or(0));
				x16 = bsl_r(t105, t107, x16);
			}
			let t108 = splat(x15);
			let t109 = add_r(x16, t108);
			if ((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
				let t110 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as usize);
				let t111 = (4u32) as usize;
				stj_u32(live, t109, |j| t110.add(j * t111) as *mut u8);
			} else {
				let t112: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
				let t113 = words8(t112);
				stj_u32(live, t109, |j| (arg4 as *mut u32).add(t113[j] as usize) as *mut u8);
			}
		}
	}
}

/// `find`.
#[inline(always)]
unsafe fn b1_r1sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg1: *const u8, x1: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if ((x3) < (x1)) { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = splat((arg1.wrapping_add((((x3) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t3 = ceq_r(t2, x2);
		let t4 = and_r(t0, t3);
		{
			let t5 = splat(x3);
			res = bsl_r(t4, t5, res);
			live = bic_r(live, t4);
		}
		let t6 = and_r(t0, live);
		let t7 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = bic_r(live, live);
	}
	res
}

/// `find`.
#[inline(always)]
unsafe fn b1_r1sl_f(l: &Launch, lid0: u32, arg1: *const u8, x1: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	x3 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if ((x3) < (x1)) { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = splat((arg1.wrapping_add((((x3) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t3 = ceq_r(t2, x2);
		let t4 = and_r(t0, t3);
		{
			let t5 = splat(x3);
			res = bsl_r(t4, t5, res);
			live = bic_r(live, t4);
		}
		let t6 = and_r(t0, live);
		let t7 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = bic_r(live, live);
	}
	res
}

/// `vput`.
#[inline(always)]
unsafe fn b2_ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, mut x1: u32, mut x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let t0 = splat(x1);
	let mut x1_w: [uint32x4_t; 8] = t0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = ge64(x2, splat64(128u64));
		t1 = and_r(t1, t2);
		if !(any(&t1)) { break; }
		if ((x0) != (((0u64) as u64 as usize as *const u8))) {
			let t3 = orr_r(x2, splat64(128u64));
			let t4: [uint32x4_t; 8] = lo(t3);
			let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t4[r], vdupq_n_u32(255)));
			let t6 = words8(x1_w);
			stj_u8(t1, t5, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		}
		let t7 = x1_w;
		x1_w = sub_r(x1_w, t1);
		let t8 = and_r(t1, live);
		let t9 = shr64(x2, ((7u64) as u32));
		x2 = bsl_w(t8, t9, x2);
	}
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t10: [uint32x4_t; 8] = lo(x2);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255)));
		let t12 = words8(x1_w);
		stj_u8(live, t11, |j| (x0 as *mut u8).add(t12[j] as usize * 1));
	}
	let t13 = splat(1u32);
	res = add_r(x1_w, t13);
	return res;
}

/// `vput`.
#[inline(always)]
unsafe fn b2_ssl_f(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, mut x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let t0 = splat(x1);
	let mut x1_w: [uint32x4_t; 8] = t0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = ge64(x2, splat64(128u64));
		t1 = and_r(t1, t2);
		if !(any(&t1)) { break; }
		if ((x0) != (((0u64) as u64 as usize as *const u8))) {
			let t3 = orr_r(x2, splat64(128u64));
			let t4: [uint32x4_t; 8] = lo(t3);
			let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t4[r], vdupq_n_u32(255)));
			let t6 = words8(x1_w);
			stj_u8(t1, t5, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		}
		let t7 = x1_w;
		x1_w = sub_r(x1_w, t1);
		let t8 = and_r(t1, live);
		let t9 = shr64(x2, ((7u64) as u32));
		x2 = bsl_w(t8, t9, x2);
	}
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t10: [uint32x4_t; 8] = lo(x2);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255)));
		let t12 = words8(x1_w);
		stjf_u8(t11, |j| (x0 as *mut u8).add(t12[j] as usize * 1));
	}
	let t13 = splat(1u32);
	res = add_r(x1_w, t13);
	return res;
}

/// `vput`.
#[inline(always)]
unsafe fn b3_r3nl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg3: *const u8, x1f: u32, x1s: u32, mut x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s)));
	let mut x1_w: [uint32x4_t; 8] = t0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = ge64(x2, splat64(128u64));
		t1 = and_r(t1, t2);
		if !(any(&t1)) { break; }
		if ((arg3) != (((0u64) as u64 as usize as *const u8))) {
			let t3 = orr_r(x2, splat64(128u64));
			let t4: [uint32x4_t; 8] = lo(t3);
			let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t4[r], vdupq_n_u32(255)));
			let t6 = words8(x1_w);
			stj_u8(t1, t5, |j| (arg3 as *mut u8).add(t6[j] as usize * 1));
		}
		let t7 = x1_w;
		x1_w = sub_r(x1_w, t1);
		let t8 = and_r(t1, live);
		let t9 = shr64(x2, ((7u64) as u32));
		x2 = bsl_w(t8, t9, x2);
	}
	if ((arg3) != (((0u64) as u64 as usize as *const u8))) {
		let t10: [uint32x4_t; 8] = lo(x2);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255)));
		let t12 = words8(x1_w);
		stj_u8(live, t11, |j| (arg3 as *mut u8).add(t12[j] as usize * 1));
	}
	let t13 = splat(1u32);
	res = add_r(x1_w, t13);
	return res;
}

/// `vput`.
#[inline(always)]
unsafe fn b3_r3nl_f(l: &Launch, lid0: u32, arg3: *const u8, x1f: u32, x1s: u32, mut x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s)));
	let mut x1_w: [uint32x4_t; 8] = t0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = ge64(x2, splat64(128u64));
		t1 = and_r(t1, t2);
		if !(any(&t1)) { break; }
		if ((arg3) != (((0u64) as u64 as usize as *const u8))) {
			let t3 = orr_r(x2, splat64(128u64));
			let t4: [uint32x4_t; 8] = lo(t3);
			let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t4[r], vdupq_n_u32(255)));
			let t6 = words8(x1_w);
			stj_u8(t1, t5, |j| (arg3 as *mut u8).add(t6[j] as usize * 1));
		}
		let t7 = x1_w;
		x1_w = sub_r(x1_w, t1);
		let t8 = and_r(t1, live);
		let t9 = shr64(x2, ((7u64) as u32));
		x2 = bsl_w(t8, t9, x2);
	}
	if ((arg3) != (((0u64) as u64 as usize as *const u8))) {
		let t10: [uint32x4_t; 8] = lo(x2);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255)));
		let t12 = words8(x1_w);
		stjf_u8(t11, |j| (arg3 as *mut u8).add(t12[j] as usize * 1));
	}
	let t13 = splat(1u32);
	res = add_r(x1_w, t13);
	return res;
}

/// `item`.
#[inline(always)]
unsafe fn b4_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [[u8; 20]; 32] {
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16] = [[Z; 8]; 5];
	let mut live = k;
	let mut res: [[u8; 20]; 32] = [[0u8; 20]; 32];
	if !any(&live) { return res; }
	x1_12 = splat(1u32);
	x1_16 = x0;
	let t0 = splat(3u32);
	let mut t1x = [0u32; 32];
	let mut t1y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x0[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), t0[r]); }
	for j in 0..32 { t1x[j] = (t1x[j] as u32).checked_rem(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: [uint32x4_t; 8] = [vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4)), vld1q_u32(t1x.as_ptr().add(8)), vld1q_u32(t1x.as_ptr().add(12)), vld1q_u32(t1x.as_ptr().add(16)), vld1q_u32(t1x.as_ptr().add(20)), vld1q_u32(t1x.as_ptr().add(24)), vld1q_u32(t1x.as_ptr().add(28))];
	let t3 = [Z; 8];
	let t4 = ceq_r(t2, t3);
	let t5 = and_r(live, t4);
	if any(&t5) {
		x1_12 = bsl_r(t5, t3, x1_12);
		let t6 = b8_ss_p(l, lid0, t5, 0u32, 0u32);
		let t7 = splat((t6.as_ptr() as *const u32).read_unaligned());
		x1_0 = bsl_r(t5, t7, x1_0);
		let t8 = splat((t6.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
		x1_4 = bsl_r(t5, t8, x1_4);
		let t9 = splat((t6.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
		x1_8 = bsl_r(t5, t9, x1_8);
		let mut t10 = [[0u8; 20]; 32];
		let t11 = words8(x1_0);
		let t12 = words8(x1_4);
		let t13 = words8(x1_8);
		let t14 = words8(x1_12);
		let t15 = words8(x1_16);
		for j in 0..32 { (t10[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t11[j]); (t10[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t12[j]); (t10[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t13[j]); (t10[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t14[j]); (t10[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t15[j]); }
		let t16 = words8(t5);
		for j in 0..32 { if t16[j] != 0 { res[j] = (((t10.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(20)) as *const [u8; 20]).read_unaligned(); } }
		live = bic_r(live, t5);
	}
	if any(&live) {
		let t17 = splat(5u32);
		let t18 = add_r(x0, t17);
		let t19 = b9_ll_p(l, lid0, live, x0, t18);
		let t20 = iota(0u32);
		let t21 = ix_on(live, t20);
		x1_0 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t21, 12);
		let t22 = ix_on(live, t20);
		x1_4 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8, t22, 12);
		let t23 = ix_on(live, t20);
		x1_8 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8, t23, 12);
		let mut t24 = [[0u8; 20]; 32];
		let t25 = words8(x1_0);
		let t26 = words8(x1_4);
		let t27 = words8(x1_8);
		let t28 = words8(x1_12);
		let t29 = words8(x1_16);
		for j in 0..32 { (t24[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t25[j]); (t24[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t26[j]); (t24[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t27[j]); (t24[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t28[j]); (t24[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t29[j]); }
		let t30 = words8(live);
		for j in 0..32 { if t30[j] != 0 { res[j] = (((t24.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(20)) as *const [u8; 20]).read_unaligned(); } }
		live = bic_r(live, live);
	}
	res
}

/// `item`.
#[inline(always)]
unsafe fn b4_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8]) -> [[u8; 20]; 32] {
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16] = [[Z; 8]; 5];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 20]; 32] = [[0u8; 20]; 32];
	x1_12 = splat(1u32);
	x1_16 = x0;
	let t0 = splat(3u32);
	let mut t1x = [0u32; 32];
	let mut t1y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x0[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), t0[r]); }
	for j in 0..32 { t1x[j] = (t1x[j] as u32).checked_rem(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: [uint32x4_t; 8] = [vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4)), vld1q_u32(t1x.as_ptr().add(8)), vld1q_u32(t1x.as_ptr().add(12)), vld1q_u32(t1x.as_ptr().add(16)), vld1q_u32(t1x.as_ptr().add(20)), vld1q_u32(t1x.as_ptr().add(24)), vld1q_u32(t1x.as_ptr().add(28))];
	let t3 = [Z; 8];
	let t4 = ceq_r(t2, t3);
	if any(&t4) {
		x1_12 = bsl_r(t4, t3, x1_12);
		let t5 = b8_ss_p(l, lid0, t4, 0u32, 0u32);
		let t6 = splat((t5.as_ptr() as *const u32).read_unaligned());
		x1_0 = bsl_r(t4, t6, x1_0);
		let t7 = splat((t5.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
		x1_4 = bsl_r(t4, t7, x1_4);
		let t8 = splat((t5.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
		x1_8 = bsl_r(t4, t8, x1_8);
		let mut t9 = [[0u8; 20]; 32];
		let t10 = words8(x1_0);
		let t11 = words8(x1_4);
		let t12 = words8(x1_8);
		let t13 = words8(x1_12);
		let t14 = words8(x1_16);
		for j in 0..32 { (t9[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t10[j]); (t9[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t11[j]); (t9[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t12[j]); (t9[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t13[j]); (t9[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t14[j]); }
		let t15 = words8(t4);
		for j in 0..32 { if t15[j] != 0 { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(20)) as *const [u8; 20]).read_unaligned(); } }
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t16 = splat(5u32);
		let t17 = add_r(x0, t16);
		let t18 = b9_ll_p(l, lid0, live, x0, t17);
		let t19 = iota(0u32);
		let t20 = ix_on(live, t19);
		x1_0 = ld_u32((t18.as_ptr() as *const u8) as *const u8, t20, 12);
		let t21 = ix_on(live, t19);
		x1_4 = ld_u32((t18.as_ptr() as *const u8).wrapping_add(4) as *const u8, t21, 12);
		let t22 = ix_on(live, t19);
		x1_8 = ld_u32((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8, t22, 12);
		let mut t23 = [[0u8; 20]; 32];
		let t24 = words8(x1_0);
		let t25 = words8(x1_4);
		let t26 = words8(x1_8);
		let t27 = words8(x1_12);
		let t28 = words8(x1_16);
		for j in 0..32 { (t23[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t24[j]); (t23[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t25[j]); (t23[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t26[j]); (t23[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t27[j]); (t23[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t28[j]); }
		let t29 = words8(live);
		for j in 0..32 { if t29[j] != 0 { res[j] = (((t23.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(20)) as *const [u8; 20]).read_unaligned(); } }
		live = bic_r(live, live);
	}
	res
}

/// `emit`.
#[inline(always)]
unsafe fn b5_ssil_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: u32, x3: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iota(x2);
	let t1 = [Z; 8];
	let t2 = ceq_r(t0, t1);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x0) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t2[r]));
	let t4 = and_r(live, t3);
	{
		if any(&t4) { (x0.wrapping_add(((x1) as u64) as usize) as *mut u8).write_unaligned(7u8); }
		let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(255)));
		let t6 = words8(t5);
		let t7 = bits(&t4);
		if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; (x0.wrapping_add((((x1).wrapping_add(1u32)) as u64) as usize) as *mut u8).write_unaligned(((t6[j]) as u8)); }
	}
	res = 2u32;
	return res;
}

/// `emit`.
#[inline(always)]
unsafe fn b5_ssil_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: [uint32x4_t; 8]) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = iota(x2);
	let t1 = [Z; 8];
	let t2 = ceq_r(t0, t1);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x0) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t2[r]));
	{
		if any(&t3) { (x0.wrapping_add(((x1) as u64) as usize) as *mut u8).write_unaligned(7u8); }
		let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(255)));
		let t5 = words8(t4);
		let t6 = bits(&t3);
		if t6 != 0 { let j = 31 - t6.leading_zeros() as usize; (x0.wrapping_add((((x1).wrapping_add(1u32)) as u64) as usize) as *mut u8).write_unaligned(((t5[j]) as u8)); }
	}
	res = 2u32;
	return res;
}

/// `emit`.
#[inline(always)]
unsafe fn b6_r3lil_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg3: *const u8, x1: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iota(x2);
	let t1 = [Z; 8];
	let t2 = ceq_r(t0, t1);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((arg3) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t2[r]));
	let t4 = and_r(live, t3);
	{
		let t5 = splat(((7u8) as u32));
		let t6 = words8(x1);
		stj_u8(t4, t5, |j| (arg3 as *mut u8).add(t6[j] as usize * 1));
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(255)));
		let t8 = splat(1u32);
		let t9 = add_r(x1, t8);
		let t10 = words8(t9);
		stj_u8(t4, t7, |j| (arg3 as *mut u8).add(t10[j] as usize * 1));
	}
	res = 2u32;
	return res;
}

/// `emit`.
#[inline(always)]
unsafe fn b6_r3lil_f(l: &Launch, lid0: u32, arg3: *const u8, x1: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8]) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = iota(x2);
	let t1 = [Z; 8];
	let t2 = ceq_r(t0, t1);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((arg3) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t2[r]));
	{
		let t4 = splat(((7u8) as u32));
		let t5 = words8(x1);
		stj_u8(t3, t4, |j| (arg3 as *mut u8).add(t5[j] as usize * 1));
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(255)));
		let t7 = splat(1u32);
		let t8 = add_r(x1, t7);
		let t9 = words8(t8);
		stj_u8(t3, t6, |j| (arg3 as *mut u8).add(t9[j] as usize * 1));
	}
	res = 2u32;
	return res;
}

/// `take`.
#[inline(always)]
unsafe fn b7_sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if ((x3) < (x1)) { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let mut t2 = [Z; 8];
		if (((x0.wrapping_add(((((2u32).wrapping_mul(x3)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (x2)) {
			t2 = orr_r(t2, t0);
		}
		let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r]));
		if any(&t3) {
			if (((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
				let t4 = splat(((-1i32) as u32));
				res = bsl_r(t0, t4, res);
				live = bic_r(live, t0);
			}
			let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r]));
			if any(&t5) {
				if any(&t0) { (x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_sub(1u32)); }
				let t6 = splat((((((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as i32)) as u32));
				res = bsl_r(t0, t6, res);
				live = bic_r(live, t0);
			}
		}
		let t7 = and_r(t0, live);
		let t8 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t9 = splat(((-1i32) as u32));
		res = bsl_r(live, t9, res);
		return res;
	}
	res
}

/// `take`.
#[inline(always)]
unsafe fn b7_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	x3 = 0u32;
	loop {
		// Full rounds: every lane goes on.
		if !(((x3) < (x1))) { break; }
		't0: {
			if (((x0.wrapping_add(((((2u32).wrapping_mul(x3)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (x2)) {
				break 't0;
			}
			if (((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
				res = splat(((-1i32) as u32));
				return res;
			}
			(x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_sub(1u32));
			res = splat((((((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as i32)) as u32));
			return res;
		}
		let t1 = x3;
		x3 = (x3).wrapping_add(1u32);
	}
	let mut t2 = live;
	loop {
		// Lanes part: each its own rounds.
		let t3 = splat(if ((x3) < (x1)) { u32::MAX } else { 0 });
		t2 = and_r(t2, t3);
		if !(any(&t2)) { break; }
		let mut t4 = [Z; 8];
		if (((x0.wrapping_add(((((2u32).wrapping_mul(x3)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (x2)) {
			t4 = orr_r(t4, t2);
		}
		let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t4[r]));
		if any(&t5) {
			if (((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
				let t6 = splat(((-1i32) as u32));
				res = bsl_r(t2, t6, res);
				live = bic_r(live, t2);
			}
			let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t4[r]));
			if any(&t7) {
				if any(&t2) { (x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_sub(1u32)); }
				let t8 = splat((((((x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as i32)) as u32));
				res = bsl_r(t2, t8, res);
				live = bic_r(live, t2);
			}
		}
		let t9 = and_r(t2, live);
		let t10 = x3;
		x3 = (x3).wrapping_add(1u32);
		t2 = and_r(t2, live);
	}
	if any(&live) {
		let t11 = splat(((-1i32) as u32));
		res = bsl_r(live, t11, res);
		return res;
	}
	res
}

/// `span`.
#[inline(always)]
unsafe fn b8_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32, x1: u32) -> [u8; 12] {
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
unsafe fn b9_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [[u8; 12]; 32] {
	let mut x2_8: u32 = 0;
	let [mut x2_0, mut x2_4] = [[Z; 8]; 2];
	let mut live = k;
	let mut res: [[u8; 12]; 32] = [[0u8; 12]; 32];
	if !any(&live) { return res; }
	x2_0 = x0;
	x2_4 = x1;
	x2_8 = 0u32;
	let mut t0 = [[0u8; 12]; 32];
	let t1 = words8(x2_0);
	let t2 = words8(x2_4);
	for j in 0..32 { (t0[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t1[j]); (t0[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t2[j]); (t0[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8); }
	for j in 0..32 { { res[j] = (((t0.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(12)) as *const [u8; 12]).read_unaligned(); } }
	return res;
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn exits_lanes_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let arg3: *const u8 = (*argv.add(3) as *const *const u8).read_unaligned();
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let x5: *const u8 = *argv.add(5);
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t456: bool = !(arg6).is_null();
	if t456 {
		let mut t457: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t457 {
			t457 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t458: bool = t457;
		if !t458 {
			t458 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t456 = t458;
	}
	if t456 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 32 <= n {
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2r3r4sgis_f(l, lid0, arg0, arg1, arg2, arg3, arg4, x5, lid0, l.group[0]);
		}
		lid0 += 32;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t459: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
		let mut live = t459;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2r3r4sgis_p(l, lid0, live, arg0, arg1, arg2, arg3, arg4, x5, lid0, l.group[0]);
		}
	}
}
