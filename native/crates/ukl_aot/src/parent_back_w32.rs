//! `parent_back` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `parent_back_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgi_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
	let [mut x8, mut x9] = [[Z; 8]; 2];
	let mut live = k;
	let t0 = iota(x7);
	let t1 = splat(31u32);
	x8 = and_r(t0, t1);
	x9 = b1_r3sso4_p(l, lid0, live, arg3, (((a0).wrapping_add(1023u32)).checked_div(1024u32).unwrap_or(0)).wrapping_add(1u32), 0u32, arg4.wrapping_add((32u64).wrapping_mul(4u64) as usize));
	let t2 = mvn_r(x9);
	let t3 = and_r(live, t2);
	{
		let t4 = b2_o4s_p(l, lid0, t3, arg4.wrapping_add((96u64).wrapping_mul(4u64) as usize), 1u32);
	}
	let t5 = iota(gid0);
	let t6 = sub_r(t5, t0);
	b3_r0r1r2r3slllg_p(l, lid0, live, arg0, arg1, arg2, arg3, a0, x9, t6, x8);
}

/// `parent_back_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgi_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
	let [mut x8, mut x9] = [[Z; 8]; 2];
	let mut live = splat(u32::MAX);
	let t0 = iota(x7);
	let t1 = splat(31u32);
	x8 = and_r(t0, t1);
	x9 = b1_r3sso4_f(l, lid0, arg3, (((a0).wrapping_add(1023u32)).checked_div(1024u32).unwrap_or(0)).wrapping_add(1u32), 0u32, arg4.wrapping_add((32u64).wrapping_mul(4u64) as usize));
	let t2 = mvn_r(x9);
	{
		let t3 = b2_o4s_p(l, lid0, t2, arg4.wrapping_add((96u64).wrapping_mul(4u64) as usize), 1u32);
	}
	let t4 = iota(gid0);
	let t5 = sub_r(t4, t0);
	b3_r0r1r2r3slllg_f(l, lid0, arg0, arg1, arg2, arg3, a0, x9, t5, x8);
}

/// `parent_back_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgu5_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9 = [Z; 8];
	let mut live = k;
	x8 = (x7 & 31u32);
	x9 = b1_r3sso4_p(l, lid0, live, arg3, (((a0).wrapping_add(1023u32)).checked_div(1024u32).unwrap_or(0)).wrapping_add(1u32), 0u32, arg4.wrapping_add((32u64).wrapping_mul(4u64) as usize));
	let t0 = mvn_r(x9);
	let t1 = and_r(live, t0);
	{
		let t2 = b2_o4s_p(l, lid0, t1, arg4.wrapping_add((96u64).wrapping_mul(4u64) as usize), 1u32);
	}
	let t3 = iota(gid0);
	let t4 = iota(x7);
	let t5 = sub_r(t3, t4);
	b3_r0r1r2r3sllig_p(l, lid0, live, arg0, arg1, arg2, arg3, a0, x9, t5, x8);
}

/// `parent_back_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgu5_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9 = [Z; 8];
	let mut live = splat(u32::MAX);
	x8 = (x7 & 31u32);
	x9 = b1_r3sso4_f(l, lid0, arg3, (((a0).wrapping_add(1023u32)).checked_div(1024u32).unwrap_or(0)).wrapping_add(1u32), 0u32, arg4.wrapping_add((32u64).wrapping_mul(4u64) as usize));
	let t0 = mvn_r(x9);
	{
		let t1 = b2_o4s_p(l, lid0, t0, arg4.wrapping_add((96u64).wrapping_mul(4u64) as usize), 1u32);
	}
	let t2 = iota(gid0);
	let t3 = iota(x7);
	let t4 = sub_r(t2, t3);
	b3_r0r1r2r3sllig_f(l, lid0, arg0, arg1, arg2, arg3, a0, x9, t4, x8);
}

/// `ukl_sg_fill`.
#[inline(always)]
unsafe fn b1_r3sso4_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg3: *const u8, x1: u32, x2: u32, arg4_x3: *const u8) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = (((x1).wrapping_add(256u32)).wrapping_sub(1u32)).checked_div(256u32).unwrap_or(0);
	let mut t0 = live;
	let mut t1 = [Z; 8];
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(if true { u32::MAX } else { 0 });
		t0 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t0[r], t1[r]), t2[r]));
		if !(any(&t0)) { break; }
		let t3 = b4_o4_p(l, lid0, t0, arg4_x3.wrapping_add((0u64).wrapping_mul(4u64) as usize));
		let t4: [uint32x4_t; 8];
		if ((t3) < (x4)) {
			t4 = b2_o4s_p(l, lid0, t0, arg4_x3.wrapping_add((0u64).wrapping_mul(4u64) as usize), 1u32);
		} else {
			t4 = splat(x4);
		}
		x5 = t4;
		let t5 = splat(x4);
		let t6 = cge_r(x5, t5);
		let t7 = and_r(t0, t6);
		if any(&t7) {
			t1 = orr_r(t1, t7);
		}
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r]));
		if any(&t8) {
			let t9 = splat(256u32);
			let t10 = mul_r(x5, t9);
			let t11 = add_r(t10, t9);
			let t12 = splat(x1);
			let t13 = clt_r(t11, t12);
			let mut t14 = [Z; 8];
			let t15 = and_r(t8, t13);
			let t16 = bic_r(t8, t13);
			{
				let t17 = mul_r(x5, t9);
				let t18 = add_r(t17, t9);
				t14 = bsl_r(t15, t18, t14);
			}
			{
				let t19 = splat(x1);
				t14 = bsl_r(t16, t19, t14);
			}
			x6 = t14;
			x7 = mul_r(x5, t9);
			let mut t20 = t8;
			loop {
				// Lanes part: each its own rounds.
				let t21 = clt_r(x7, x6);
				t20 = and_r(t20, t21);
				if !(any(&t20)) { break; }
				let t22 = splat(x2);
				let t23 = words8(x7);
				stj_u32(t20, t22, |j| (arg3 as *mut u32).add(t23[j] as usize) as *mut u8);
				let t24 = and_r(t20, live);
				let t25 = x7;
				x7 = sub_r(x7, t24);
			}
			b5__p(l, lid0, t8);
			let t26 = b2_o4s_p(l, lid0, t8, arg4_x3.wrapping_add((32u64).wrapping_mul(4u64) as usize), 1u32);
		}
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r]));
	}
	if any(&live) {
		x8 = 0u32;
		let mut t28 = live;
		loop {
			// Lanes part: each its own rounds.
			let t29 = splat(if ((x8) < (65536u32)) { u32::MAX } else { 0 });
			t28 = and_r(t28, t29);
			if !(any(&t28)) { break; }
			let t30 = b4_o4_p(l, lid0, t28, arg4_x3.wrapping_add((32u64).wrapping_mul(4u64) as usize));
			if ((t30) >= (x4)) {
				let t31 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t28, t31, res);
				live = bic_r(live, t28);
			}
			let t32 = and_r(t28, live);
			let t33 = x8;
			x8 = (x8).wrapping_add(1u32);
			t28 = and_r(t28, live);
		}
		if any(&live) {
			let t34 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t34, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `ukl_sg_fill`.
#[inline(always)]
unsafe fn b1_r3sso4_f(l: &Launch, lid0: u32, arg3: *const u8, x1: u32, x2: u32, arg4_x3: *const u8) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7] = [[Z; 8]; 3];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	x4 = (((x1).wrapping_add(256u32)).wrapping_sub(1u32)).checked_div(256u32).unwrap_or(0);
	let mut t0 = live;
	let mut t1 = [Z; 8];
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(if true { u32::MAX } else { 0 });
		t0 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t0[r], t1[r]), t2[r]));
		if !(any(&t0)) { break; }
		let t3 = b4_o4_p(l, lid0, t0, arg4_x3.wrapping_add((0u64).wrapping_mul(4u64) as usize));
		let t4: [uint32x4_t; 8];
		if ((t3) < (x4)) {
			t4 = b2_o4s_p(l, lid0, t0, arg4_x3.wrapping_add((0u64).wrapping_mul(4u64) as usize), 1u32);
		} else {
			t4 = splat(x4);
		}
		x5 = t4;
		let t5 = splat(x4);
		let t6 = cge_r(x5, t5);
		let t7 = and_r(t0, t6);
		if any(&t7) {
			t1 = orr_r(t1, t7);
		}
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r]));
		if any(&t8) {
			let t9 = splat(256u32);
			let t10 = mul_r(x5, t9);
			let t11 = add_r(t10, t9);
			let t12 = splat(x1);
			let t13 = clt_r(t11, t12);
			let mut t14 = [Z; 8];
			let t15 = and_r(t8, t13);
			let t16 = bic_r(t8, t13);
			{
				let t17 = mul_r(x5, t9);
				let t18 = add_r(t17, t9);
				t14 = bsl_r(t15, t18, t14);
			}
			{
				let t19 = splat(x1);
				t14 = bsl_r(t16, t19, t14);
			}
			x6 = t14;
			x7 = mul_r(x5, t9);
			let mut t20 = t8;
			loop {
				// Lanes part: each its own rounds.
				let t21 = clt_r(x7, x6);
				t20 = and_r(t20, t21);
				if !(any(&t20)) { break; }
				let t22 = splat(x2);
				let t23 = words8(x7);
				stj_u32(t20, t22, |j| (arg3 as *mut u32).add(t23[j] as usize) as *mut u8);
				let t24 = and_r(t20, live);
				let t25 = x7;
				x7 = sub_r(x7, t24);
			}
			b5__p(l, lid0, t8);
			let t26 = b2_o4s_p(l, lid0, t8, arg4_x3.wrapping_add((32u64).wrapping_mul(4u64) as usize), 1u32);
		}
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r]));
	}
	if any(&live) {
		x8 = 0u32;
		let mut t28 = live;
		loop {
			// Lanes part: each its own rounds.
			let t29 = splat(if ((x8) < (65536u32)) { u32::MAX } else { 0 });
			t28 = and_r(t28, t29);
			if !(any(&t28)) { break; }
			let t30 = b4_o4_p(l, lid0, t28, arg4_x3.wrapping_add((32u64).wrapping_mul(4u64) as usize));
			if ((t30) >= (x4)) {
				let t31 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t28, t31, res);
				live = bic_r(live, t28);
			}
			let t32 = and_r(t28, live);
			let t33 = x8;
			x8 = (x8).wrapping_add(1u32);
			t28 = and_r(t28, live);
		}
		if any(&live) {
			let t34 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t34, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `ukl_atomic_add`.
#[inline(always)]
unsafe fn b2_o4s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg4_x0: *const u8, x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = [0u32; 32];
	for r in 0..8 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); }
	let mut t1 = [0u32; 32];
	let mut t2 = 0u32;
	for j in 0..32 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: [uint32x4_t; 8] = [vld1q_u32(t1.as_ptr().add(0)), vld1q_u32(t1.as_ptr().add(4)), vld1q_u32(t1.as_ptr().add(8)), vld1q_u32(t1.as_ptr().add(12)), vld1q_u32(t1.as_ptr().add(16)), vld1q_u32(t1.as_ptr().add(20)), vld1q_u32(t1.as_ptr().add(24)), vld1q_u32(t1.as_ptr().add(28))];
	let t4 = AtomicU32::from_ptr(arg4_x0 as *mut u32).fetch_add((x1).wrapping_mul(t2), Relaxed);
	res = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(t4), t3[r], vdupq_n_u32(x1)));
	return res;
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3sllig_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x11: u32 = 0;
	let [mut x9, mut x12, mut x13] = [[Z; 8]; 3];
	let [mut x10, mut x14] = [[Z; 16]; 2];
	let mut live = k;
	let t0 = mvn_r(x5);
	let t1 = and_r(live, t0);
	if any(&t1) {
		let t2 = iota(gid0);
		let t3 = splat(x4);
		let t4 = clt_r(t2, t3);
		let t5 = and_r(t1, t4);
		if any(&t5) {
			let t6 = b7_r0r1g_p(l, lid0, t5, arg0, arg1);
			b6_ag4r2l_p(l, lid0, t5, arg2, t6);
		}
		live = bic_r(live, t1);
	}
	if any(&live) {
		x9 = splat(4294967295u32);
		let t7 = iota(gid0);
		let t8 = splat(x4);
		let t9 = clt_r(t7, t8);
		let t10 = and_r(live, t9);
		if any(&t10) {
			x10 = b8_r0r1g_p(l, lid0, t10, arg0, arg1);
			let t11 = and_r(x10, splat64((1u64).wrapping_shl((32u64) as u32)));
			let t12 = ne64(t11, splat64(0u64));
			let mut t13 = [Z; 8];
			let t14 = and_r(t10, t12);
			let t15 = bic_r(t10, t12);
			{
				let t16: [uint32x4_t; 8] = lo(x10);
				let t17 = splat(2147483648u32);
				let t18 = orr_r(t17, t16);
				t13 = bsl_r(t14, t18, t13);
			}
			{
				let t19: [uint32x4_t; 8] = lo(x10);
				t13 = bsl_r(t15, t19, t13);
			}
			x9 = bsl_r(t10, t13, x9);
			b6_ag4r2l_p(l, lid0, t10, arg2, x9);
		}
		b9_r3gi_p(l, lid0, live, arg3, x7);
		let t20 = splat(x4);
		let t21 = cge_r(t7, t20);
		let t22 = and_r(live, t21);
		{
			live = bic_r(live, t22);
		}
		if any(&live) {
			x11 = 0u32;
			let mut t23 = live;
			loop {
				// Lanes part: each its own rounds.
				let t24 = splat(2147483648u32);
				let t25 = and_r(x9, t24);
				let t26 = [Z; 8];
				let t27 = cne_r(t25, t26);
				let t28 = splat(4294967294u32);
				let t29 = clt_r(x9, t28);
				let t30 = and_r(t27, t29);
				let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x11) < (7u32)) { u32::MAX } else { 0 }), t30[r]));
				t23 = and_r(t23, t31);
				if !(any(&t23)) { break; }
				let t32 = splat(2147483647u32);
				x12 = and_r(x9, t32);
				x13 = t28;
				let t33 = b10_r3ll_p(l, lid0, t23, arg3, x12, x6);
				let t34 = and_r(t23, t33);
				if any(&t34) {
					let t35 = b11_al4r2_p(l, lid0, t34, arg2, x12);
					x13 = bsl_r(t34, t35, x13);
				}
				let t36 = ceq_r(x13, t28);
				let t37 = and_r(t23, t36);
				if any(&t37) {
					x14 = b8_r0r1l_p(l, lid0, t37, arg0, arg1, x12);
					let t38 = and_r(x14, splat64((1u64).wrapping_shl((32u64) as u32)));
					let t39 = ne64(t38, splat64(0u64));
					let mut t40 = [Z; 8];
					let t41 = and_r(t37, t39);
					let t42 = bic_r(t37, t39);
					{
						let t43: [uint32x4_t; 8] = lo(x14);
						let t44 = orr_r(t24, t43);
						t40 = bsl_r(t41, t44, t40);
					}
					{
						let t45: [uint32x4_t; 8] = lo(x14);
						t40 = bsl_r(t42, t45, t40);
					}
					x13 = bsl_r(t37, t40, x13);
				}
				x9 = bsl_r(t23, x13, x9);
				let t46 = and_r(t23, live);
				let t47 = x11;
				x11 = (x11).wrapping_add(1u32);
			}
			let t48 = splat(2147483648u32);
			let t49 = and_r(x9, t48);
			let t50 = [Z; 8];
			let t51 = cne_r(t49, t50);
			let t52 = splat(4294967294u32);
			let t53 = clt_r(x9, t52);
			let t54 = and_r(t51, t53);
			let t55 = and_r(live, t54);
			if any(&t55) {
				let t56 = splat(2147483647u32);
				let t57 = and_r(x9, t56);
				let t58 = b7_r0r1l_p(l, lid0, t55, arg0, arg1, t57);
				x9 = bsl_r(t55, t58, x9);
			}
			b6_ag4r2l_p(l, lid0, live, arg2, x9);
		}
	}
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3sllig_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x11: u32 = 0;
	let [mut x9, mut x12, mut x13] = [[Z; 8]; 3];
	let [mut x10, mut x14] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = mvn_r(x5);
	if any(&t0) {
		let t1 = iota(gid0);
		let t2 = splat(x4);
		let t3 = clt_r(t1, t2);
		let t4 = and_r(t0, t3);
		if any(&t4) {
			let t5 = b7_r0r1g_p(l, lid0, t4, arg0, arg1);
			b6_ag4r2l_p(l, lid0, t4, arg2, t5);
		}
		live = bic_r(live, t0);
	}
	if any(&live) {
		x9 = splat(4294967295u32);
		let t6 = iota(gid0);
		let t7 = splat(x4);
		let t8 = clt_r(t6, t7);
		let t9 = and_r(live, t8);
		if any(&t9) {
			x10 = b8_r0r1g_p(l, lid0, t9, arg0, arg1);
			let t10 = and_r(x10, splat64((1u64).wrapping_shl((32u64) as u32)));
			let t11 = ne64(t10, splat64(0u64));
			let mut t12 = [Z; 8];
			let t13 = and_r(t9, t11);
			let t14 = bic_r(t9, t11);
			{
				let t15: [uint32x4_t; 8] = lo(x10);
				let t16 = splat(2147483648u32);
				let t17 = orr_r(t16, t15);
				t12 = bsl_r(t13, t17, t12);
			}
			{
				let t18: [uint32x4_t; 8] = lo(x10);
				t12 = bsl_r(t14, t18, t12);
			}
			x9 = bsl_r(t9, t12, x9);
			b6_ag4r2l_p(l, lid0, t9, arg2, x9);
		}
		b9_r3gi_p(l, lid0, live, arg3, x7);
		let t19 = splat(x4);
		let t20 = cge_r(t6, t19);
		let t21 = and_r(live, t20);
		{
			live = bic_r(live, t21);
		}
		if any(&live) {
			x11 = 0u32;
			let mut t22 = live;
			loop {
				// Lanes part: each its own rounds.
				let t23 = splat(2147483648u32);
				let t24 = and_r(x9, t23);
				let t25 = [Z; 8];
				let t26 = cne_r(t24, t25);
				let t27 = splat(4294967294u32);
				let t28 = clt_r(x9, t27);
				let t29 = and_r(t26, t28);
				let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x11) < (7u32)) { u32::MAX } else { 0 }), t29[r]));
				t22 = and_r(t22, t30);
				if !(any(&t22)) { break; }
				let t31 = splat(2147483647u32);
				x12 = and_r(x9, t31);
				x13 = t27;
				let t32 = b10_r3ll_p(l, lid0, t22, arg3, x12, x6);
				let t33 = and_r(t22, t32);
				if any(&t33) {
					let t34 = b11_al4r2_p(l, lid0, t33, arg2, x12);
					x13 = bsl_r(t33, t34, x13);
				}
				let t35 = ceq_r(x13, t27);
				let t36 = and_r(t22, t35);
				if any(&t36) {
					x14 = b8_r0r1l_p(l, lid0, t36, arg0, arg1, x12);
					let t37 = and_r(x14, splat64((1u64).wrapping_shl((32u64) as u32)));
					let t38 = ne64(t37, splat64(0u64));
					let mut t39 = [Z; 8];
					let t40 = and_r(t36, t38);
					let t41 = bic_r(t36, t38);
					{
						let t42: [uint32x4_t; 8] = lo(x14);
						let t43 = orr_r(t23, t42);
						t39 = bsl_r(t40, t43, t39);
					}
					{
						let t44: [uint32x4_t; 8] = lo(x14);
						t39 = bsl_r(t41, t44, t39);
					}
					x13 = bsl_r(t36, t39, x13);
				}
				x9 = bsl_r(t22, x13, x9);
				let t45 = and_r(t22, live);
				let t46 = x11;
				x11 = (x11).wrapping_add(1u32);
			}
			let t47 = splat(2147483648u32);
			let t48 = and_r(x9, t47);
			let t49 = [Z; 8];
			let t50 = cne_r(t48, t49);
			let t51 = splat(4294967294u32);
			let t52 = clt_r(x9, t51);
			let t53 = and_r(t50, t52);
			let t54 = and_r(live, t53);
			if any(&t54) {
				let t55 = splat(2147483647u32);
				let t56 = and_r(x9, t55);
				let t57 = b7_r0r1l_p(l, lid0, t54, arg0, arg1, t56);
				x9 = bsl_r(t54, t57, x9);
			}
			b6_ag4r2l_p(l, lid0, live, arg2, x9);
		}
	}
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3slllg_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x11: u32 = 0;
	let [mut x9, mut x12, mut x13] = [[Z; 8]; 3];
	let [mut x10, mut x14] = [[Z; 16]; 2];
	let mut live = k;
	let t0 = mvn_r(x5);
	let t1 = and_r(live, t0);
	if any(&t1) {
		let t2 = iota(gid0);
		let t3 = splat(x4);
		let t4 = clt_r(t2, t3);
		let t5 = and_r(t1, t4);
		if any(&t5) {
			let t6 = b7_r0r1g_p(l, lid0, t5, arg0, arg1);
			b6_ag4r2l_p(l, lid0, t5, arg2, t6);
		}
		live = bic_r(live, t1);
	}
	if any(&live) {
		x9 = splat(4294967295u32);
		let t7 = iota(gid0);
		let t8 = splat(x4);
		let t9 = clt_r(t7, t8);
		let t10 = and_r(live, t9);
		if any(&t10) {
			x10 = b8_r0r1g_p(l, lid0, t10, arg0, arg1);
			let t11 = and_r(x10, splat64((1u64).wrapping_shl((32u64) as u32)));
			let t12 = ne64(t11, splat64(0u64));
			let mut t13 = [Z; 8];
			let t14 = and_r(t10, t12);
			let t15 = bic_r(t10, t12);
			{
				let t16: [uint32x4_t; 8] = lo(x10);
				let t17 = splat(2147483648u32);
				let t18 = orr_r(t17, t16);
				t13 = bsl_r(t14, t18, t13);
			}
			{
				let t19: [uint32x4_t; 8] = lo(x10);
				t13 = bsl_r(t15, t19, t13);
			}
			x9 = bsl_r(t10, t13, x9);
			b6_ag4r2l_p(l, lid0, t10, arg2, x9);
		}
		b9_r3gl_p(l, lid0, live, arg3, x7);
		let t20 = splat(x4);
		let t21 = cge_r(t7, t20);
		let t22 = and_r(live, t21);
		{
			live = bic_r(live, t22);
		}
		if any(&live) {
			x11 = 0u32;
			let mut t23 = live;
			loop {
				// Lanes part: each its own rounds.
				let t24 = splat(2147483648u32);
				let t25 = and_r(x9, t24);
				let t26 = [Z; 8];
				let t27 = cne_r(t25, t26);
				let t28 = splat(4294967294u32);
				let t29 = clt_r(x9, t28);
				let t30 = and_r(t27, t29);
				let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x11) < (7u32)) { u32::MAX } else { 0 }), t30[r]));
				t23 = and_r(t23, t31);
				if !(any(&t23)) { break; }
				let t32 = splat(2147483647u32);
				x12 = and_r(x9, t32);
				x13 = t28;
				let t33 = b10_r3ll_p(l, lid0, t23, arg3, x12, x6);
				let t34 = and_r(t23, t33);
				if any(&t34) {
					let t35 = b11_al4r2_p(l, lid0, t34, arg2, x12);
					x13 = bsl_r(t34, t35, x13);
				}
				let t36 = ceq_r(x13, t28);
				let t37 = and_r(t23, t36);
				if any(&t37) {
					x14 = b8_r0r1l_p(l, lid0, t37, arg0, arg1, x12);
					let t38 = and_r(x14, splat64((1u64).wrapping_shl((32u64) as u32)));
					let t39 = ne64(t38, splat64(0u64));
					let mut t40 = [Z; 8];
					let t41 = and_r(t37, t39);
					let t42 = bic_r(t37, t39);
					{
						let t43: [uint32x4_t; 8] = lo(x14);
						let t44 = orr_r(t24, t43);
						t40 = bsl_r(t41, t44, t40);
					}
					{
						let t45: [uint32x4_t; 8] = lo(x14);
						t40 = bsl_r(t42, t45, t40);
					}
					x13 = bsl_r(t37, t40, x13);
				}
				x9 = bsl_r(t23, x13, x9);
				let t46 = and_r(t23, live);
				let t47 = x11;
				x11 = (x11).wrapping_add(1u32);
			}
			let t48 = splat(2147483648u32);
			let t49 = and_r(x9, t48);
			let t50 = [Z; 8];
			let t51 = cne_r(t49, t50);
			let t52 = splat(4294967294u32);
			let t53 = clt_r(x9, t52);
			let t54 = and_r(t51, t53);
			let t55 = and_r(live, t54);
			if any(&t55) {
				let t56 = splat(2147483647u32);
				let t57 = and_r(x9, t56);
				let t58 = b7_r0r1l_p(l, lid0, t55, arg0, arg1, t57);
				x9 = bsl_r(t55, t58, x9);
			}
			b6_ag4r2l_p(l, lid0, live, arg2, x9);
		}
	}
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3slllg_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x11: u32 = 0;
	let [mut x9, mut x12, mut x13] = [[Z; 8]; 3];
	let [mut x10, mut x14] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = mvn_r(x5);
	if any(&t0) {
		let t1 = iota(gid0);
		let t2 = splat(x4);
		let t3 = clt_r(t1, t2);
		let t4 = and_r(t0, t3);
		if any(&t4) {
			let t5 = b7_r0r1g_p(l, lid0, t4, arg0, arg1);
			b6_ag4r2l_p(l, lid0, t4, arg2, t5);
		}
		live = bic_r(live, t0);
	}
	if any(&live) {
		x9 = splat(4294967295u32);
		let t6 = iota(gid0);
		let t7 = splat(x4);
		let t8 = clt_r(t6, t7);
		let t9 = and_r(live, t8);
		if any(&t9) {
			x10 = b8_r0r1g_p(l, lid0, t9, arg0, arg1);
			let t10 = and_r(x10, splat64((1u64).wrapping_shl((32u64) as u32)));
			let t11 = ne64(t10, splat64(0u64));
			let mut t12 = [Z; 8];
			let t13 = and_r(t9, t11);
			let t14 = bic_r(t9, t11);
			{
				let t15: [uint32x4_t; 8] = lo(x10);
				let t16 = splat(2147483648u32);
				let t17 = orr_r(t16, t15);
				t12 = bsl_r(t13, t17, t12);
			}
			{
				let t18: [uint32x4_t; 8] = lo(x10);
				t12 = bsl_r(t14, t18, t12);
			}
			x9 = bsl_r(t9, t12, x9);
			b6_ag4r2l_p(l, lid0, t9, arg2, x9);
		}
		b9_r3gl_p(l, lid0, live, arg3, x7);
		let t19 = splat(x4);
		let t20 = cge_r(t6, t19);
		let t21 = and_r(live, t20);
		{
			live = bic_r(live, t21);
		}
		if any(&live) {
			x11 = 0u32;
			let mut t22 = live;
			loop {
				// Lanes part: each its own rounds.
				let t23 = splat(2147483648u32);
				let t24 = and_r(x9, t23);
				let t25 = [Z; 8];
				let t26 = cne_r(t24, t25);
				let t27 = splat(4294967294u32);
				let t28 = clt_r(x9, t27);
				let t29 = and_r(t26, t28);
				let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x11) < (7u32)) { u32::MAX } else { 0 }), t29[r]));
				t22 = and_r(t22, t30);
				if !(any(&t22)) { break; }
				let t31 = splat(2147483647u32);
				x12 = and_r(x9, t31);
				x13 = t27;
				let t32 = b10_r3ll_p(l, lid0, t22, arg3, x12, x6);
				let t33 = and_r(t22, t32);
				if any(&t33) {
					let t34 = b11_al4r2_p(l, lid0, t33, arg2, x12);
					x13 = bsl_r(t33, t34, x13);
				}
				let t35 = ceq_r(x13, t27);
				let t36 = and_r(t22, t35);
				if any(&t36) {
					x14 = b8_r0r1l_p(l, lid0, t36, arg0, arg1, x12);
					let t37 = and_r(x14, splat64((1u64).wrapping_shl((32u64) as u32)));
					let t38 = ne64(t37, splat64(0u64));
					let mut t39 = [Z; 8];
					let t40 = and_r(t36, t38);
					let t41 = bic_r(t36, t38);
					{
						let t42: [uint32x4_t; 8] = lo(x14);
						let t43 = orr_r(t23, t42);
						t39 = bsl_r(t40, t43, t39);
					}
					{
						let t44: [uint32x4_t; 8] = lo(x14);
						t39 = bsl_r(t41, t44, t39);
					}
					x13 = bsl_r(t36, t39, x13);
				}
				x9 = bsl_r(t22, x13, x9);
				let t45 = and_r(t22, live);
				let t46 = x11;
				x11 = (x11).wrapping_add(1u32);
			}
			let t47 = splat(2147483648u32);
			let t48 = and_r(x9, t47);
			let t49 = [Z; 8];
			let t50 = cne_r(t48, t49);
			let t51 = splat(4294967294u32);
			let t52 = clt_r(x9, t51);
			let t53 = and_r(t50, t52);
			let t54 = and_r(live, t53);
			if any(&t54) {
				let t55 = splat(2147483647u32);
				let t56 = and_r(x9, t55);
				let t57 = b7_r0r1l_p(l, lid0, t54, arg0, arg1, t56);
				x9 = bsl_r(t54, t57, x9);
			}
			b6_ag4r2l_p(l, lid0, live, arg2, x9);
		}
	}
}

/// `ukl_atomic_load`.
#[inline(always)]
unsafe fn b4_o4_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg4_x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (arg4_x0 as *const u32).read_unaligned();
	return res;
}

/// `ukl_fence_device`.
#[inline(always)]
unsafe fn b5__p(l: &Launch, lid0: u32, k: [uint32x4_t; 8]) {
	let mut live = k;
	core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
}

/// `ukl_atomic_store`.
#[inline(always)]
unsafe fn b6_ag4r2l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg2: *const u8, x1: [uint32x4_t; 8]) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = (arg2 as *mut u32).add((gid0) as usize);
	if all(&live) {
		vst1q_u32(t0.add(0), x1[0]);
		vst1q_u32(t0.add(4), x1[1]);
		vst1q_u32(t0.add(8), x1[2]);
		vst1q_u32(t0.add(12), x1[3]);
		vst1q_u32(t0.add(16), x1[4]);
		vst1q_u32(t0.add(20), x1[5]);
		vst1q_u32(t0.add(24), x1[6]);
		vst1q_u32(t0.add(28), x1[7]);
	} else {
		stj_u32(live, x1, |j| t0.add(j) as *mut u8);
	}
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b7_r0r1g_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = b8_r0r1g_p(l, lid0, live, arg0, arg1);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = and_r(x3, splat64((1u64).wrapping_shl((32u64) as u32)));
		let t2 = ne64(t1, splat64(0u64));
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3: [uint32x4_t; 8] = lo(x3);
		let t4 = b8_r0r1l_p(l, lid0, t0, arg0, arg1, t3);
		x3 = bsl_w(t0, t4, x3);
	}
	res = lo(x3);
	return res;
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b7_r0r1l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = b8_r0r1l_p(l, lid0, live, arg0, arg1, x2);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = and_r(x3, splat64((1u64).wrapping_shl((32u64) as u32)));
		let t2 = ne64(t1, splat64(0u64));
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3: [uint32x4_t; 8] = lo(x3);
		let t4 = b8_r0r1l_p(l, lid0, t0, arg0, arg1, t3);
		x3 = bsl_w(t0, t4, x3);
	}
	res = lo(x3);
	return res;
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b8_r0r1g_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8) -> [uint32x4_t; 16] {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x3: u32 = 0;
	let [mut x5, mut x6] = [[Z; 8]; 2];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = iota(gid0);
	let t1 = [Z; 8];
	let t2 = ceq_r(t0, t1);
	let t3 = and_r(live, t2);
	{
		let t4 = splat64(4294967295u64);
		res = bsl_w(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		x3 = gid0.wrapping_sub(1u32);
		x4 = b12_r0r1i_p(l, lid0, live, arg0, arg1, x3);
		let t5 = splat(1u32);
		let t6 = and_r(lo(x4), t5);
		let t7 = eq64(cat_w(t6, [Z; 8]), splat64(0u64));
		let t8 = and_r(live, t7);
		{
			let t9 = iota(x3);
			let t10 = cat_w(lo(t9), [Z; 8]);
			res = bsl_w(t8, t10, res);
			live = bic_r(live, t8);
		}
		if any(&live) {
			let t11 = shr64(x4, ((2u64) as u32));
			x5 = lo(t11);
			let t12 = sub_r(x5, t5);
			let t13 = cge_r(t12, t0);
			let t14 = and_r(live, t13);
			{
				let t15 = splat64(4294967295u64);
				res = bsl_w(t14, t15, res);
				live = bic_r(live, t14);
			}
			if any(&live) {
				x6 = sub_r(t0, x5);
				let t16 = splat(2u32);
				let t17 = and_r(lo(x4), t16);
				let t18 = ne64(cat_w(t17, [Z; 8]), splat64(0u64));
				let t19 = and_r(live, t18);
				{
					let t20 = cat_w(lo(x6), [Z; 8]);
					res = bsl_w(t19, t20, res);
					live = bic_r(live, t19);
				}
				if any(&live) {
					let t21 = ceq_r(x6, t1);
					let t22 = and_r(live, t21);
					{
						let t23 = splat64(4294967295u64);
						res = bsl_w(t22, t23, res);
						live = bic_r(live, t22);
					}
					if any(&live) {
						let t24: u64 = (1u64).wrapping_shl((32u64) as u32);
						let t25 = splat((t24) as u32);
						let t26 = splat(((t24) >> 32) as u32);
						let t27 = orr_r(t25, x6);
						let t28 = cat_w(t27, lo(t26));
						res = bsl_w(live, t28, res);
						live = bic_r(live, live);
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b8_r0r1l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x3, mut x5, mut x6] = [[Z; 8]; 3];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = [Z; 8];
	let t1 = ceq_r(x2, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = splat(1u32);
		x3 = sub_r(x2, t4);
		x4 = b12_r0r1l_p(l, lid0, live, arg0, arg1, x3);
		let t5 = and_r(lo(x4), t4);
		let t6 = eq64(cat_w(t5, [Z; 8]), splat64(0u64));
		let t7 = and_r(live, t6);
		{
			let t8 = cat_w(lo(x3), [Z; 8]);
			res = bsl_w(t7, t8, res);
			live = bic_r(live, t7);
		}
		if any(&live) {
			let t9 = shr64(x4, ((2u64) as u32));
			x5 = lo(t9);
			let t10 = sub_r(x5, t4);
			let t11 = cge_r(t10, x2);
			let t12 = and_r(live, t11);
			{
				let t13 = splat64(4294967295u64);
				res = bsl_w(t12, t13, res);
				live = bic_r(live, t12);
			}
			if any(&live) {
				x6 = sub_r(x2, x5);
				let t14 = splat(2u32);
				let t15 = and_r(lo(x4), t14);
				let t16 = ne64(cat_w(t15, [Z; 8]), splat64(0u64));
				let t17 = and_r(live, t16);
				{
					let t18 = cat_w(lo(x6), [Z; 8]);
					res = bsl_w(t17, t18, res);
					live = bic_r(live, t17);
				}
				if any(&live) {
					let t19 = ceq_r(x6, t0);
					let t20 = and_r(live, t19);
					{
						let t21 = splat64(4294967295u64);
						res = bsl_w(t20, t21, res);
						live = bic_r(live, t20);
					}
					if any(&live) {
						let t22: u64 = (1u64).wrapping_shl((32u64) as u32);
						let t23 = splat((t22) as u32);
						let t24 = splat(((t22) >> 32) as u32);
						let t25 = orr_r(t23, x6);
						let t26 = cat_w(t25, lo(t24));
						res = bsl_w(live, t26, res);
						live = bic_r(live, live);
					}
				}
			}
		}
	}
	res
}

/// `ukl_sg_publish`.
#[inline(always)]
unsafe fn b9_r3gi_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg3: *const u8, x2: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = k;
	let t0 = iota(x2);
	let t1 = splat(31u32);
	let t2 = ceq_r(t0, t1);
	let t3 = and_r(live, t2);
	{
		let t4 = iota(gid0);
		let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vnegq_s32(vdupq_n_s32(((5u32) & 31) as i32))));
		let t7 = and_r(t6, t1);
		let t8 = splat(1u32);
		let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t8[r], vreinterpretq_s32_u32(vandq_u32(t7[r], vdupq_n_u32(31)))));
		let t10 = b13_al4r3l_p(l, lid0, t3, arg3, t5, t9);
	}
}

/// `ukl_sg_publish`.
#[inline(always)]
unsafe fn b9_r3gl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg3: *const u8, x2: [uint32x4_t; 8]) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = k;
	let t0 = splat(31u32);
	let t1 = ceq_r(x2, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = iota(gid0);
		let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
		let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t3[r], vnegq_s32(vdupq_n_s32(((5u32) & 31) as i32))));
		let t6 = and_r(t5, t0);
		let t7 = splat(1u32);
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t7[r], vreinterpretq_s32_u32(vandq_u32(t6[r], vdupq_n_u32(31)))));
		let t9 = b13_al4r3l_p(l, lid0, t2, arg3, t4, t8);
	}
}

/// `ukl_sg_published`.
#[inline(always)]
unsafe fn b10_r3ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg3: *const u8, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x3 = b11_al4r3_p(l, lid0, live, arg3, t0);
	let t1 = cge_r(x1, x2);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32(((5u32) & 31) as i32))));
	let t3 = splat(31u32);
	let t4 = and_r(t2, t3);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t4[r], vdupq_n_u32(31))))));
	let t6 = splat(1u32);
	let t7 = and_r(t5, t6);
	let t8 = [Z; 8];
	let t9 = cne_r(t7, t8);
	res = orr_r(t1, t9);
	return res;
}

/// `ukl_atomic_load`.
#[inline(always)]
unsafe fn b11_al4r2_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg2: *const u8, x0i: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = arg2 as *const u32;
	let mut t2 = [Z; 8];
	let t3 = words8(t0);
	t2 = ldj_u32(|j| t1.add(t3[j] as usize) as *const u8);
	res = t2;
	return res;
}

/// `ukl_atomic_load`.
#[inline(always)]
unsafe fn b11_al4r3_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg3: *const u8, x0i: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = arg3 as *const u32;
	let mut t2 = [Z; 8];
	let t3 = words8(t0);
	t2 = ldj_u32(|j| t1.add(t3[j] as usize) as *const u8);
	res = t2;
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b12_r0r1i_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = iota(x2);
	res = b14_r0r1sl_p(l, lid0, live, arg0, arg1, 0u32, t0);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b12_r0r1l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = b14_r0r1sl_p(l, lid0, live, arg0, arg1, 0u32, x2);
	return res;
}

/// `ukl_atomic_or`.
#[inline(always)]
unsafe fn b13_al4r3l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg3: *const u8, x0i: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let (mut t0, mut t1, mut t2, mut t3) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
	for r in 0..8 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); vst1q_u32(t1.as_mut_ptr().add(4 * r), x0i[r]); vst1q_u32(t2.as_mut_ptr().add(4 * r), x1[r]); }
	for j in 0..32 { if t0[j] != 0 { t3[j] = AtomicU32::from_ptr((arg3 as *mut u8).add(t1[j] as usize * 4) as *mut u32).fetch_or(t2[j], Relaxed); } }
	res = [vld1q_u32(t3.as_ptr().add(0)), vld1q_u32(t3.as_ptr().add(4)), vld1q_u32(t3.as_ptr().add(8)), vld1q_u32(t3.as_ptr().add(12)), vld1q_u32(t3.as_ptr().add(16)), vld1q_u32(t3.as_ptr().add(20)), vld1q_u32(t3.as_ptr().add(24)), vld1q_u32(t3.as_ptr().add(28))];
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b14_r0r1sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4: u32 = 0;
	let mut x6: u64 = 0;
	let mut x5 = [Z; 8];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = b15_r0r1s_p(l, lid0, live, arg0, arg1, x2);
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x5 = b16_r0r1sl_p(l, lid0, live, arg0, arg1, (1u32).wrapping_add(x2), t0);
	x6 = b17_s_p(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = and_r(x3, t1);
	let t3 = splat(x4);
	let t4 = mul_r(t2, t3);
	let t5 = b18_r0r1lls_p(l, lid0, live, arg0, arg1, x5, t4, 8u32);
	x7 = and_r(t5, splat64(x6));
	let t6 = eq64(x7, splat64(x6));
	let mut t7 = [Z; 16];
	let t8 = and_r(live, t6);
	let t9 = bic_r(live, t6);
	if any(&t8) {
		let t10: [uint32x4_t; 16];
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = words8(x3);
			let mut t13 = [0u32; 64];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = splat(t12[j]);
				let t16 = b19_r0r1sl_p(l, lid0, splat(u32::MAX), arg0, arg1, (x2).wrapping_add(1u32), t15);
				t13[j] = vgetq_lane_u32::<0>(t16[0]);
				t13[32 + j] = vgetq_lane_u32::<0>(t16[8]);
			}
			t10 = regs16(t13);
		} else {
			t10 = b19_r0r1sl_p(l, lid0, t8, arg0, arg1, (x2).wrapping_add(1u32), x3);
		}
		t7 = bsl_w(t8, t10, t7);
	}
	{
		t7 = bsl_w(t9, x7, t7);
	}
	res = t7;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b15_r0r1s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = b20_r0r1s_p(l, lid0, live, arg0, arg1, 16u32);
	res = (((t0).wrapping_shr(((4u32).wrapping_mul(x2)) as u32)) & (15u32));
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b16_r0r1sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b20_r0r1s_p(l, lid0, live, arg0, arg1, 40u32);
	let t1 = splat(t0);
	let t2 = mul_r(x3, t1);
	let t3 = b21_r0r1s_p(l, lid0, live, arg0, arg1, 0u32);
	let t4 = splat(t3);
	x4 = add_r(t2, t4);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t5 = b20_r0r1s_p(l, lid0, live, arg0, arg1, 4u32);
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(((10u32) & 31) as i32)));
	let t7 = splat(t5);
	let t8 = sub_r(t7, t6);
	x5 = b22_ls_p(l, lid0, live, t8, 1024u32);
	let t9 = b21_r0r1s_p(l, lid0, live, arg0, arg1, x2);
	let t10 = splat(t9);
	let t11 = mul_r(x5, t10);
	res = add_r(x4, t11);
	return res;
}

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b17_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u64 {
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
unsafe fn b18_r0r1lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = b23_r0lls_p(l, lid0, live, arg0, x2, x3, x4);
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b19_r0r1sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let mut x16: u64 = 0;
	let mut x24: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x25, mut x26] = [[Z; 8]; 14];
	let [mut x17, mut x20, mut x21, mut x22] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = b20_r0r1s_p(l, lid0, live, arg0, arg1, (44u32).wrapping_add((4u32).wrapping_mul(x2)));
	x5 = b20_r0r1s_p(l, lid0, live, arg0, arg1, (60u32).wrapping_add((4u32).wrapping_mul(x2)));
	x6 = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t0 = splat(4u32);
	let t1 = mul_r(x6, t0);
	let t2 = b24_r0r1sls_p(l, lid0, live, arg0, arg1, x5, t1, 4u32);
	x7 = lo(t2);
	let t3 = mul_r(x6, t0);
	let t4 = add_r(t3, t0);
	let t5 = b24_r0r1sls_p(l, lid0, live, arg0, arg1, x5, t4, 4u32);
	x8 = lo(t5);
	let t6 = b20_r0r1s_p(l, lid0, live, arg0, arg1, 4u32);
	x9 = ((t6).wrapping_add(255u32)).wrapping_shr((8u32) as u32);
	let t7 = mul_r(x6, t0);
	let t8 = splat(x9);
	let t9 = sub_r(t8, t7);
	x10 = b25_sl_p(l, lid0, live, 4u32, t9);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t11 = splat(3u32);
	x11 = and_r(t10, t11);
	let t12 = [Z; 8];
	let t13 = ceq_r(x11, t12);
	let mut t14 = [Z; 8];
	let t15 = and_r(live, t13);
	let t16 = bic_r(live, t13);
	{
		t14 = bsl_r(t15, t12, t14);
	}
	if any(&t16) {
		let t17 = splat(1u32);
		let t18 = sub_r(x11, t17);
		let t19 = splat(2u32);
		let t20 = mul_r(t19, t18);
		let t21 = add_r(x7, t20);
		let t22 = b26_ll_p(l, lid0, t16, t21, x8);
		let t23 = b24_r0r1sls_p(l, lid0, t16, arg0, arg1, x4, t22, 2u32);
		let t24: [uint32x4_t; 8] = lo(t23);
		t14 = bsl_r(t16, t24, t14);
	}
	x12 = t14;
	let t25 = splat(2u32);
	let t26 = mul_r(t25, x11);
	let t27 = add_r(x7, t26);
	let t28 = b26_ll_p(l, lid0, live, t27, x8);
	let t29 = b24_r0r1sls_p(l, lid0, live, arg0, arg1, x4, t28, 2u32);
	x13 = lo(t29);
	let t30 = mul_r(t25, x10);
	x14 = add_r(x7, t30);
	let t31 = splat(255u32);
	x15 = and_r(x3, t31);
	x16 = 9259542123273814144u64;
	let t32: [uint32x4_t; 8] = lo(x15);
	x17 = mul64(cat_w(t32, [Z; 8]), splat64(72340172838076673u64));
	x18 = x12;
	x19 = x12;
	let mut t33 = live;
	loop {
		// Lanes part: each its own rounds.
		let t34 = clt_r(x19, x13);
		t33 = and_r(t33, t34);
		if !(any(&t33)) { break; }
		let t35 = add_r(x14, x19);
		let t36 = b26_ll_p(l, lid0, t33, t35, x8);
		x20 = b24_r0r1sls_p(l, lid0, t33, arg0, arg1, x4, t36, 8u32);
		let t37 = orr_r(x20, splat64(x16));
		let t38 = and_r(x17, splat64(!(x16)));
		x21 = sub64(t37, t38);
		let t39: [uint32x4_t; 16] = core::array::from_fn(|r| vmvnq_u32(x20[r]));
		let t40 = and_r(t39, x17);
		let t41 = eor_r(x20, x17);
		let t42 = mvn_r(t41);
		let t43 = mvn_r(x21);
		let t44 = and_r(t42, t43);
		let t45 = orr_r(t40, t44);
		x22 = and_r(splat64(x16), t45);
		x23 = sub_r(x13, x19);
		let t46 = splat(8u32);
		let t47 = cge_r(x23, t46);
		let mut t48 = [Z; 16];
		let t49 = and_r(t33, t47);
		let t50 = bic_r(t33, t47);
		{
			t48 = bsl_w(t49, x22, t48);
		}
		{
			let t51 = mul_r(t46, x23);
			let t52: [uint32x4_t; 8] = lo(t51);
			let t53 = shlv64(splat64(1u64), t52);
			let t54 = sub64(t53, splat64(1u64));
			let t55 = and_r(x22, t54);
			t48 = bsl_w(t50, t55, t48);
		}
		let t56 = b27_l_p(l, lid0, t33, t48);
		let t57 = add_r(x18, t56);
		x18 = bsl_r(t33, t57, x18);
		let t58 = and_r(t33, live);
		x19 = add_r(x19, t46);
	}
	x12 = x18;
	let t59 = b20_r0r1s_p(l, lid0, live, arg0, arg1, 16u32);
	x24 = (((t59).wrapping_shr((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) as u32)) & (15u32));
	let t60 = splat(1u32);
	let t61 = sub_r(x10, t60);
	let t62 = mul_r(t25, t61);
	let t63 = add_r(x7, t62);
	let t64 = b26_ll_p(l, lid0, live, t63, x8);
	let t65 = b24_r0r1sls_p(l, lid0, live, arg0, arg1, x4, t64, 2u32);
	x25 = lo(t65);
	let t66 = add_r(x14, x25);
	let t67 = splat(x24);
	let t68 = mul_r(x12, t67);
	let t69 = add_r(t66, t68);
	x26 = b26_ll_p(l, lid0, live, t69, x8);
	let t70 = b24_r0r1sls_p(l, lid0, live, arg0, arg1, x4, x26, 8u32);
	let t71 = b17_s_p(l, lid0, live, x24);
	res = and_r(t70, splat64(t71));
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b20_r0r1s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (arg1.wrapping_add(((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b21_r0r1s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = b20_r0r1s_p(l, lid0, live, arg0, arg1, (20u32).wrapping_add((4u32).wrapping_mul(x2)));
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b22_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(x1);
	let t1 = clt_r(x0, t0);
	let mut t2 = [Z; 8];
	let t3 = and_r(live, t1);
	let t4 = bic_r(live, t1);
	{
		t2 = bsl_r(t3, x0, t2);
	}
	{
		let t5 = splat(x1);
		t2 = bsl_r(t4, t5, t2);
	}
	res = t2;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b23_r0lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1: [uint32x4_t; 8] = lo(x2);
	let t2 = add64(cat_w(t0, [Z; 8]), cat_w(t1, [Z; 8]));
	x4 = b28_r0ls_p(l, lid0, live, arg0, t2, x3);
	let t3: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = b29_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
		t3 = and_r(x4, splat64(t4));
	}
	res = t3;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b24_r0r1sls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = b30_r0sls_p(l, lid0, live, arg0, x2, x3, x4);
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b25_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(x0);
	let t1 = clt_r(t0, x1);
	let mut t2 = [Z; 8];
	let t3 = and_r(live, t1);
	let t4 = bic_r(live, t1);
	{
		let t5 = splat(x0);
		t2 = bsl_r(t3, t5, t2);
	}
	{
		t2 = bsl_r(t4, x1, t2);
	}
	res = t2;
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b26_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = clt_r(x0, x1);
	let mut t1 = [Z; 8];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `ukl_popcount64`.
#[inline(always)]
unsafe fn b27_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[(r + 8)]))))));
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b28_r0ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = cat_w(live, live);
		let t1 = and_r(x1, t0);
		let t2 = add64(splat64(((arg0) as usize as u64)), t1);
		res = lda_u64(t2, live);
		return res;
	}
	if ((x2) == (4u32)) {
		let t3 = cat_w(live, live);
		let t4 = and_r(x1, t3);
		let t5 = add64(splat64(((arg0) as usize as u64)), t4);
		let t6 = lda_u32(t5, live);
		res = cat_w(lo(t6), [Z; 8]);
		return res;
	}
	if ((x2) == (2u32)) {
		let t7 = cat_w(live, live);
		let t8 = and_r(x1, t7);
		let t9 = add64(splat64(((arg0) as usize as u64)), t8);
		let t10 = lda_u16(t9, live);
		res = cat_w(lo(t10), [Z; 8]);
		return res;
	}
	if ((x2) == (1u32)) {
		let t11 = cat_w(live, live);
		let t12 = and_r(x1, t11);
		let t13 = add64(splat64(((arg0) as usize as u64)), t12);
		let t14 = lda_u8(t13, live);
		res = cat_w(lo(t14), [Z; 8]);
		return res;
	}
	let t15 = cat_w(live, live);
	let t16 = and_r(x1, t15);
	let t17 = add64(splat64(((arg0) as usize as u64)), t16);
	let t18 = add64(splat64(((arg0) as usize as u64)), x1);
	let t19 = splat(7u32);
	let t20 = and_r(lo(t18), t19);
	let t21: [uint32x4_t; 8] = lo(t20);
	x3 = sub64(t17, cat_w(t21, [Z; 8]));
	let t22 = addrs_w(x3, live);
	let t23 = add64(splat64(((arg0) as usize as u64)), x1);
	let t24 = and_r(lo(t23), t19);
	let t25 = splat(8u32);
	x4 = mul_r(t24, t25);
	let t26 = ldj_u64(|j| (t22[j] as *const u8) as *const u8);
	let t27: [uint32x4_t; 8] = lo(x4);
	x5 = shrv64(t26, t27);
	let t28 = [Z; 8];
	let t29 = cne_r(x4, t28);
	let t30 = splat((x2).wrapping_mul(8u32));
	let t31 = add_r(x4, t30);
	let t32 = splat(64u32);
	let t33 = cgt_r(t31, t32);
	let t34 = and_r(t29, t33);
	let mut t35 = [Z; 16];
	let t36 = and_r(live, t34);
	let t37 = bic_r(live, t34);
	{
		let t38 = add64(x3, splat64((1u64).wrapping_mul(8u64)));
		let t39: [usize; 32] = core::array::from_fn(|j| t22[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let t40 = ldj_u64(|j| (t39[j] as *const u8) as *const u8);
		let t41 = sub_r(t32, x4);
		let t42: [uint32x4_t; 8] = lo(t41);
		let t43 = shlv64(t40, t42);
		let t44 = orr_r(x5, t43);
		t35 = bsl_w(t36, t44, t35);
	}
	{
		t35 = bsl_w(t37, x5, t35);
	}
	res = t35;
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b28_r0al1s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1b: *const u8, x1i: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = ix_on(live, x1i);
		res = ld_u64((arg0).wrapping_add((x1b) as usize) as *const u8, t0, 1);
		return res;
	}
	if ((x2) == (4u32)) {
		let t1 = ix_on(live, x1i);
		let t2 = ld_u32((arg0).wrapping_add((x1b) as usize) as *const u8, t1, 1);
		res = cat_w(lo(t2), [Z; 8]);
		return res;
	}
	if ((x2) == (2u32)) {
		let t3 = ix_on(live, x1i);
		let t4 = ld_u16((arg0).wrapping_add((x1b) as usize) as *const u8, t3, 1);
		res = cat_w(lo(t4), [Z; 8]);
		return res;
	}
	if ((x2) == (1u32)) {
		let t5 = ix_on(live, x1i);
		let t6 = ld_u8((arg0).wrapping_add((x1b) as usize) as *const u8, t5, 1);
		res = cat_w(lo(t6), [Z; 8]);
		return res;
	}
	let t7: [uint32x4_t; 8] = lo(x1i);
	let t8 = add64(splat64((((x1b).wrapping_add((((arg0) as usize as u64)) as usize)) as usize as u64)), cat_w(t7, [Z; 8]));
	let t9 = splat(7u32);
	let t10 = and_r(lo(t8), t9);
	let t11: [uint32x4_t; 8] = lo(x1i);
	let t12 = add64(splat64((((arg0).wrapping_add((x1b) as usize)) as usize as u64)), cat_w(t11, [Z; 8]));
	let t13 = cat_w(lo(t12), hi(t12));
	let t14: [uint32x4_t; 8] = lo(t10);
	x3 = sub64(t13, cat_w(t14, [Z; 8]));
	let t15 = addrs_w(x3, live);
	let t16: [uint32x4_t; 8] = lo(x1i);
	let t17 = add64(splat64((((x1b).wrapping_add((((arg0) as usize as u64)) as usize)) as usize as u64)), cat_w(t16, [Z; 8]));
	let t18 = and_r(lo(t17), t9);
	let t19 = splat(8u32);
	x4 = mul_r(t18, t19);
	let t20 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
	let t21: [uint32x4_t; 8] = lo(x4);
	x5 = shrv64(t20, t21);
	let t22 = [Z; 8];
	let t23 = cne_r(x4, t22);
	let t24 = splat((x2).wrapping_mul(8u32));
	let t25 = add_r(x4, t24);
	let t26 = splat(64u32);
	let t27 = cgt_r(t25, t26);
	let t28 = and_r(t23, t27);
	let mut t29 = [Z; 16];
	let t30 = and_r(live, t28);
	let t31 = bic_r(live, t28);
	{
		let t32 = add64(x3, splat64((1u64).wrapping_mul(8u64)));
		let t33: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let t34 = ldj_u64(|j| (t33[j] as *const u8) as *const u8);
		let t35 = sub_r(t26, x4);
		let t36: [uint32x4_t; 8] = lo(t35);
		let t37 = shlv64(t34, t36);
		let t38 = orr_r(x5, t37);
		t29 = bsl_w(t30, t38, t29);
	}
	{
		t29 = bsl_w(t31, x5, t29);
	}
	res = t29;
	return res;
}

/// `ukl_mask64`.
#[inline(always)]
unsafe fn b29_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u64 {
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
unsafe fn b30_r0sls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = b28_r0al1s_p(l, lid0, live, arg0, ((((x1) as u64)) as usize as *const u8), x2, x3);
	let t0: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = b29_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
		t0 = and_r(x4, splat64(t1));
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
pub unsafe fn parent_back_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let arg3: *const u8 = (*argv.add(3) as *const *const u8).read_unaligned();
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let x5: *const u8 = *argv.add(5);
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t825: bool = !(arg6).is_null();
	if t825 {
		let mut t826: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t826 {
			t826 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t827: bool = t826;
		if !t827 {
			t827 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t825 = t827;
	}
	if t825 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 32 <= n {
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			if (lid0 & 31u32) <= 0u32 { b0_r0r1r2r3r4sgu5_f(l, lid0, arg0, arg1, arg2, arg3, arg4, x5, lid0) } else { b0_r0r1r2r3r4sgi_f(l, lid0, arg0, arg1, arg2, arg3, arg4, x5, lid0) };
		}
		lid0 += 32;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t828: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
		let mut live = t828;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			if (lid0 & 31u32) <= 0u32 { b0_r0r1r2r3r4sgu5_p(l, lid0, live, arg0, arg1, arg2, arg3, arg4, x5, lid0) } else { b0_r0r1r2r3r4sgi_p(l, lid0, live, arg0, arg1, arg2, arg3, arg4, x5, lid0) };
		}
	}
}
