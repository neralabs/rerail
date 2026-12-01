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
#[inline]
unsafe fn stj_u8(k: [uint32x4_t; 8], v: [uint32x4_t; 8], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words8(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u8).write_unaligned(x[j] as u8);
	}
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
#[inline]
unsafe fn ldj_u16(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 8] {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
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
#[inline]
unsafe fn ldj_u32(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 8] {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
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
#[inline]
unsafe fn stj_u64(k: [uint32x4_t; 8], v: [uint32x4_t; 16], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words16(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u64).write_unaligned((x[32 + j] as u64) << 32 | x[j] as u64);
	}
}
#[inline]
unsafe fn stjf_u64(v: [uint32x4_t; 16], mut at: impl FnMut(usize) -> *mut u8) {
	let x = words16(v);
	for j in 0..32 {
		(at(j) as *mut u64).write_unaligned((x[32 + j] as u64) << 32 | x[j] as u64);
	}
}
/// Where a load reads when no lane of its mask runs (a block entered under a uniform branch none of its lanes
/// takes): zeros, as a store's lanes that are off write to a sink. Its loads' constant offsets lie inside it.
static NO_LANE: [u8; 4096] = [0; 4096];
/// Each lane's address of its halves `lo` and `hi`; a lane mask `k` has off, the first on's (none on: `NO_LANE`).
#[inline(always)]
unsafe fn addrs(lo: [uint32x4_t; 8], hi: [uint32x4_t; 8], k: [uint32x4_t; 8]) -> [usize; 32] {
	let (l, h, b) = (words8(lo), words8(hi), bits(&k));
	if b == 0 {
		return [NO_LANE.as_ptr() as usize; 32];
	}
	let f = b.trailing_zeros() as usize % 32;
	core::array::from_fn(|j| {
		let j = if b >> j & 1 != 0 { j } else { f };
		((h[j] as u64) << 32 | l[j] as u64) as usize
	})
}
#[inline(always)]
unsafe fn bsl_w(k: [uint32x4_t; 8], a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| vbslq_u32(k[r % 8], a[r], b[r]))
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
	let mut x8 = [Z; 8];
	let mut x9: bool = false;
	let mut live = k;
	let t0 = iota(x7);
	let t1 = splat(31u32);
	let t2 = and_r(t0, t1);
	x8 = t2;
	let t3 = b1_r3sso4_p(l, lid0, live, arg3, (((a0).wrapping_add(1023u32)).checked_div(1024u32).unwrap_or(0)).wrapping_add(1u32), 0u32, arg4.wrapping_add((32u64).wrapping_mul(4u64) as usize));
	x9 = t3;
	if !(x9) {
		let t4 = b2_o4s_p(l, lid0, live, arg4.wrapping_add((96u64).wrapping_mul(4u64) as usize), 1u32);
	}
	let t5 = iota(gid0);
	let t6 = sub_r(t5, t0);
	b3_r0r1r2r3ssllg_p(l, lid0, live, arg0, arg1, arg2, arg3, a0, x9, t6, x8);
}

/// `parent_back_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgi_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
	let mut x8 = [Z; 8];
	let mut x9: bool = false;
	let mut live = splat(u32::MAX);
	let t0 = iota(x7);
	let t1 = splat(31u32);
	let t2 = and_r(t0, t1);
	x8 = t2;
	let t3 = b1_r3sso4_f(l, lid0, arg3, (((a0).wrapping_add(1023u32)).checked_div(1024u32).unwrap_or(0)).wrapping_add(1u32), 0u32, arg4.wrapping_add((32u64).wrapping_mul(4u64) as usize));
	x9 = t3;
	if !(x9) {
		let t4 = b2_o4s_f(l, lid0, arg4.wrapping_add((96u64).wrapping_mul(4u64) as usize), 1u32);
	}
	let t5 = iota(gid0);
	let t6 = sub_r(t5, t0);
	b3_r0r1r2r3ssllg_f(l, lid0, arg0, arg1, arg2, arg3, a0, x9, t6, x8);
}

/// `parent_back_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgu5_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: bool = false;
	let mut live = k;
	x8 = (x7 & 31u32);
	let t0 = b1_r3sso4_p(l, lid0, live, arg3, (((a0).wrapping_add(1023u32)).checked_div(1024u32).unwrap_or(0)).wrapping_add(1u32), 0u32, arg4.wrapping_add((32u64).wrapping_mul(4u64) as usize));
	x9 = t0;
	if !(x9) {
		let t1 = b2_o4s_p(l, lid0, live, arg4.wrapping_add((96u64).wrapping_mul(4u64) as usize), 1u32);
	}
	let t2 = iota(gid0);
	let t3 = iota(x7);
	let t4 = sub_r(t2, t3);
	b3_r0r1r2r3sslig_p(l, lid0, live, arg0, arg1, arg2, arg3, a0, x9, t4, x8);
}

/// `parent_back_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgu5_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: bool = false;
	let mut live = splat(u32::MAX);
	x8 = (x7 & 31u32);
	let t0 = b1_r3sso4_f(l, lid0, arg3, (((a0).wrapping_add(1023u32)).checked_div(1024u32).unwrap_or(0)).wrapping_add(1u32), 0u32, arg4.wrapping_add((32u64).wrapping_mul(4u64) as usize));
	x9 = t0;
	if !(x9) {
		let t1 = b2_o4s_f(l, lid0, arg4.wrapping_add((96u64).wrapping_mul(4u64) as usize), 1u32);
	}
	let t2 = iota(gid0);
	let t3 = iota(x7);
	let t4 = sub_r(t2, t3);
	b3_r0r1r2r3sslig_f(l, lid0, arg0, arg1, arg2, arg3, a0, x9, t4, x8);
}

/// `ukl_sg_fill`.
#[inline(always)]
unsafe fn b1_r3sso4_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg3: *const u8, x1: u32, x2: u32, arg4_x3: *const u8) -> bool {
	let mut x4: u32 = 0;
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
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
			let t5 = b2_o4s_p(l, lid0, t0, arg4_x3.wrapping_add((0u64).wrapping_mul(4u64) as usize), 1u32);
			t4 = t5;
		} else {
			let t6 = splat(x4);
			t4 = t6;
		}
		x5 = t4;
		let t7 = splat(x4);
		let t8 = cge_r(x5, t7);
		let t9 = and_r(t0, t8);
		if any(&t9) {
			t1 = orr_r(t1, t9);
		}
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r]));
		if any(&t10) {
			let t11 = splat(256u32);
			let t12 = mul_r(x5, t11);
			let t13 = add_r(t12, t11);
			let t14 = splat(x1);
			let t15 = clt_r(t13, t14);
			let mut t16 = [Z; 8];
			let t17 = and_r(t10, t15);
			let t18 = bic_r(t10, t15);
			{
				let t19 = mul_r(x5, t11);
				let t20 = add_r(t19, t11);
				t16 = bsl_r(t17, t20, t16);
			}
			{
				let t21 = splat(x1);
				t16 = bsl_r(t18, t21, t16);
			}
			x6 = t16;
			let t22 = mul_r(x5, t11);
			x7 = t22;
			let mut t23 = t10;
			loop {
				// Lanes part: each its own rounds.
				let t24 = clt_r(x7, x6);
				t23 = and_r(t23, t24);
				if !(any(&t23)) { break; }
				let t25 = splat(x2);
				let t26 = words8(x7);
				stj_u32(t23, t25, |j| (arg3 as *mut u32).add(t26[j] as usize) as *mut u8);
				let t27 = and_r(t23, live);
				let t28 = x7;
				x7 = sub_r(x7, t27);
			}
			b5__p(l, lid0, t10);
			let t29 = b2_o4s_p(l, lid0, t10, arg4_x3.wrapping_add((32u64).wrapping_mul(4u64) as usize), 1u32);
		}
		let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r]));
	}
	if any(&live) {
		x8 = 0u32;
		let mut t31 = live;
		loop {
			// Lanes part: each its own rounds.
			let t32 = splat(if ((x8) < (65536u32)) { u32::MAX } else { 0 });
			t31 = and_r(t31, t32);
			if !(any(&t31)) { break; }
			let t33 = b4_o4_p(l, lid0, t31, arg4_x3.wrapping_add((32u64).wrapping_mul(4u64) as usize));
			if ((t33) >= (x4)) {
				res = ((1i32) != 0);
				live = bic_r(live, t31);
			}
			let t34 = and_r(t31, live);
			let t35 = x8;
			x8 = (x8).wrapping_add(1u32);
			t31 = and_r(t31, live);
		}
		if any(&live) {
			res = ((0i32) != 0);
			live = bic_r(live, live);
		}
	}
	res
}

/// `ukl_sg_fill`.
#[inline(always)]
unsafe fn b1_r3sso4_f(l: &Launch, lid0: u32, arg3: *const u8, x1: u32, x2: u32, arg4_x3: *const u8) -> bool {
	let mut x4: u32 = 0;
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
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
			let t5 = b2_o4s_p(l, lid0, t0, arg4_x3.wrapping_add((0u64).wrapping_mul(4u64) as usize), 1u32);
			t4 = t5;
		} else {
			let t6 = splat(x4);
			t4 = t6;
		}
		x5 = t4;
		let t7 = splat(x4);
		let t8 = cge_r(x5, t7);
		let t9 = and_r(t0, t8);
		if any(&t9) {
			t1 = orr_r(t1, t9);
		}
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r]));
		if any(&t10) {
			let t11 = splat(256u32);
			let t12 = mul_r(x5, t11);
			let t13 = add_r(t12, t11);
			let t14 = splat(x1);
			let t15 = clt_r(t13, t14);
			let mut t16 = [Z; 8];
			let t17 = and_r(t10, t15);
			let t18 = bic_r(t10, t15);
			{
				let t19 = mul_r(x5, t11);
				let t20 = add_r(t19, t11);
				t16 = bsl_r(t17, t20, t16);
			}
			{
				let t21 = splat(x1);
				t16 = bsl_r(t18, t21, t16);
			}
			x6 = t16;
			let t22 = mul_r(x5, t11);
			x7 = t22;
			let mut t23 = t10;
			loop {
				// Lanes part: each its own rounds.
				let t24 = clt_r(x7, x6);
				t23 = and_r(t23, t24);
				if !(any(&t23)) { break; }
				let t25 = splat(x2);
				let t26 = words8(x7);
				stj_u32(t23, t25, |j| (arg3 as *mut u32).add(t26[j] as usize) as *mut u8);
				let t27 = and_r(t23, live);
				let t28 = x7;
				x7 = sub_r(x7, t27);
			}
			b5__p(l, lid0, t10);
			let t29 = b2_o4s_p(l, lid0, t10, arg4_x3.wrapping_add((32u64).wrapping_mul(4u64) as usize), 1u32);
		}
		let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r]));
	}
	if any(&live) {
		x8 = 0u32;
		let mut t31 = live;
		loop {
			// Lanes part: each its own rounds.
			let t32 = splat(if ((x8) < (65536u32)) { u32::MAX } else { 0 });
			t31 = and_r(t31, t32);
			if !(any(&t31)) { break; }
			let t33 = b4_o4_p(l, lid0, t31, arg4_x3.wrapping_add((32u64).wrapping_mul(4u64) as usize));
			if ((t33) >= (x4)) {
				res = ((1i32) != 0);
				live = bic_r(live, t31);
			}
			let t34 = and_r(t31, live);
			let t35 = x8;
			x8 = (x8).wrapping_add(1u32);
			t31 = and_r(t31, live);
		}
		if any(&live) {
			res = ((0i32) != 0);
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
	let mut t0 = [0u32; 32];
	for r in 0..8 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); }
	let mut t1 = [0u32; 32];
	let mut t2 = 0u32;
	for j in 0..32 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: [uint32x4_t; 8] = [vld1q_u32(t1.as_ptr().add(0)), vld1q_u32(t1.as_ptr().add(4)), vld1q_u32(t1.as_ptr().add(8)), vld1q_u32(t1.as_ptr().add(12)), vld1q_u32(t1.as_ptr().add(16)), vld1q_u32(t1.as_ptr().add(20)), vld1q_u32(t1.as_ptr().add(24)), vld1q_u32(t1.as_ptr().add(28))];
	let t4 = AtomicU32::from_ptr(arg4_x0 as *mut u32).fetch_add((x1).wrapping_mul(t2), Relaxed);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(t4), t3[r], vdupq_n_u32(x1)));
	res = t5;
	return res;
}

/// `ukl_atomic_add`.
#[inline(always)]
unsafe fn b2_o4s_f(l: &Launch, lid0: u32, arg4_x0: *const u8, x1: u32) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vld1q_u32(LANE[r].as_ptr()));
	let t1 = AtomicU32::from_ptr(arg4_x0 as *mut u32).fetch_add((x1).wrapping_mul(32u32), Relaxed);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(t1), t0[r], vdupq_n_u32(x1)));
	res = t2;
	return res;
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3sslig_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: bool, x6: [uint32x4_t; 8], x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 16];
	let mut x11: u32 = 0;
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 8];
	let mut x14 = [Z; 16];
	let mut live = k;
	if !(x5) {
		let t0 = iota(gid0);
		let t1 = splat(x4);
		let t2 = clt_r(t0, t1);
		let t3 = and_r(live, t2);
		if any(&t3) {
			let t4 = b7_r0r1sg_p(l, lid0, t3, arg0, arg1, arg0);
			b6_ag4r2l_p(l, lid0, t3, arg2, t4);
		}
		return;
	}
	if any(&live) {
		let t5 = splat(4294967295u32);
		x9 = t5;
		let t6 = iota(gid0);
		let t7 = splat(x4);
		let t8 = clt_r(t6, t7);
		let t9 = and_r(live, t8);
		if any(&t9) {
			let t10 = b8_r0r1sg_p(l, lid0, t9, arg0, arg1, arg0);
			x10 = t10;
			let t11: u64 = (1u64).wrapping_shl((32u64) as u32);
			let t12 = splat((t11) as u32);
			let t13 = splat(((t11) >> 32) as u32);
			let t14 = and_r(lo(x10), t12);
			let t15 = and_r(hi(x10), t13);
			let t16 = cat_w(t14, t15);
			let t17: u64 = 0u64;
			let t18 = splat((t17) as u32);
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t16[r], t16[(r + 8)], t18[r], Z));
			let t20 = mvn_r(t19);
			let mut t21 = [Z; 8];
			let t22 = and_r(t9, t20);
			let t23 = bic_r(t9, t20);
			{
				let t24: [uint32x4_t; 8] = lo(x10);
				let t25 = splat(2147483648u32);
				let t26 = orr_r(t25, t24);
				t21 = bsl_r(t22, t26, t21);
			}
			{
				let t27: [uint32x4_t; 8] = lo(x10);
				t21 = bsl_r(t23, t27, t21);
			}
			x9 = bsl_r(t9, t21, x9);
			b6_ag4r2l_p(l, lid0, t9, arg2, x9);
		}
		b9_r3gi_p(l, lid0, live, arg3, x7);
		let t28 = splat(x4);
		let t29 = cge_r(t6, t28);
		let t30 = and_r(live, t29);
		{
			live = bic_r(live, t30);
		}
		if any(&live) {
			x11 = 0u32;
			let mut t31 = live;
			loop {
				// Lanes part: each its own rounds.
				let t32 = splat(2147483648u32);
				let t33 = and_r(x9, t32);
				let t34 = [Z; 8];
				let t35 = cne_r(t33, t34);
				let t36 = splat(4294967294u32);
				let t37 = clt_r(x9, t36);
				let t38 = and_r(t35, t37);
				let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x11) < (7u32)) { u32::MAX } else { 0 }), t38[r]));
				t31 = and_r(t31, t39);
				if !(any(&t31)) { break; }
				let t40 = splat(2147483647u32);
				let t41 = and_r(x9, t40);
				x12 = t41;
				x13 = t36;
				let t42 = b10_r3ll_p(l, lid0, t31, arg3, x12, x6);
				let t43 = and_r(t31, t42);
				if any(&t43) {
					let t44 = b11_al4r2_p(l, lid0, t43, arg2, x12);
					x13 = bsl_r(t43, t44, x13);
				}
				let t45 = ceq_r(x13, t36);
				let t46 = and_r(t31, t45);
				if any(&t46) {
					let t47 = b8_r0r1sl_p(l, lid0, t46, arg0, arg1, arg0, x12);
					x14 = t47;
					let t48: u64 = (1u64).wrapping_shl((32u64) as u32);
					let t49 = splat((t48) as u32);
					let t50 = splat(((t48) >> 32) as u32);
					let t51 = and_r(lo(x14), t49);
					let t52 = and_r(hi(x14), t50);
					let t53 = cat_w(t51, t52);
					let t54: u64 = 0u64;
					let t55 = splat((t54) as u32);
					let t56: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t53[r], t53[(r + 8)], t55[r], Z));
					let t57 = mvn_r(t56);
					let mut t58 = [Z; 8];
					let t59 = and_r(t46, t57);
					let t60 = bic_r(t46, t57);
					{
						let t61: [uint32x4_t; 8] = lo(x14);
						let t62 = orr_r(t32, t61);
						t58 = bsl_r(t59, t62, t58);
					}
					{
						let t63: [uint32x4_t; 8] = lo(x14);
						t58 = bsl_r(t60, t63, t58);
					}
					x13 = bsl_r(t46, t58, x13);
				}
				x9 = bsl_r(t31, x13, x9);
				let t64 = and_r(t31, live);
				let t65 = x11;
				x11 = (x11).wrapping_add(1u32);
			}
			let t66 = splat(2147483648u32);
			let t67 = and_r(x9, t66);
			let t68 = [Z; 8];
			let t69 = cne_r(t67, t68);
			let t70 = splat(4294967294u32);
			let t71 = clt_r(x9, t70);
			let t72 = and_r(t69, t71);
			let t73 = and_r(live, t72);
			if any(&t73) {
				let t74 = splat(2147483647u32);
				let t75 = and_r(x9, t74);
				let t76 = b7_r0r1sl_p(l, lid0, t73, arg0, arg1, arg0, t75);
				x9 = bsl_r(t73, t76, x9);
			}
			b6_ag4r2l_p(l, lid0, live, arg2, x9);
		}
	}
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3sslig_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: bool, x6: [uint32x4_t; 8], x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 16];
	let mut x11: u32 = 0;
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 8];
	let mut x14 = [Z; 16];
	let mut live = splat(u32::MAX);
	if !(x5) {
		if (((gid0) as u64 + 31) <= u32::MAX as u64 && ((gid0) as u64) >= ((x4) as u64)) {
		} else if ((gid0) as u64 + 31) < ((x4) as u64) {
			let t0 = b7_r0r1sg_f(l, lid0, arg0, arg1, arg0);
			b6_ag4r2l_f(l, lid0, arg2, t0);
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t1 = iota(gid0);
			let t2 = splat(x4);
			let t3 = clt_r(t1, t2);
			let t4 = and_r(live, t3);
			if any(&t4) {
				let t5 = b7_r0r1sg_p(l, lid0, t4, arg0, arg1, arg0);
				b6_ag4r2l_p(l, lid0, t4, arg2, t5);
			}
		}
		return;
	}
	if any(&live) {
		let t6 = splat(4294967295u32);
		x9 = t6;
		let t7 = iota(gid0);
		let t8 = splat(x4);
		let t9 = clt_r(t7, t8);
		let t10 = and_r(live, t9);
		if any(&t10) {
			let t11 = b8_r0r1sg_p(l, lid0, t10, arg0, arg1, arg0);
			x10 = t11;
			let t12: u64 = (1u64).wrapping_shl((32u64) as u32);
			let t13 = splat((t12) as u32);
			let t14 = splat(((t12) >> 32) as u32);
			let t15 = and_r(lo(x10), t13);
			let t16 = and_r(hi(x10), t14);
			let t17 = cat_w(t15, t16);
			let t18: u64 = 0u64;
			let t19 = splat((t18) as u32);
			let t20: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t17[r], t17[(r + 8)], t19[r], Z));
			let t21 = mvn_r(t20);
			let mut t22 = [Z; 8];
			let t23 = and_r(t10, t21);
			let t24 = bic_r(t10, t21);
			{
				let t25: [uint32x4_t; 8] = lo(x10);
				let t26 = splat(2147483648u32);
				let t27 = orr_r(t26, t25);
				t22 = bsl_r(t23, t27, t22);
			}
			{
				let t28: [uint32x4_t; 8] = lo(x10);
				t22 = bsl_r(t24, t28, t22);
			}
			x9 = bsl_r(t10, t22, x9);
			b6_ag4r2l_p(l, lid0, t10, arg2, x9);
		}
		b9_r3gi_p(l, lid0, live, arg3, x7);
		let t29 = splat(x4);
		let t30 = cge_r(t7, t29);
		let t31 = and_r(live, t30);
		{
			live = bic_r(live, t31);
		}
		if any(&live) {
			x11 = 0u32;
			let mut t32 = live;
			loop {
				// Lanes part: each its own rounds.
				let t33 = splat(2147483648u32);
				let t34 = and_r(x9, t33);
				let t35 = [Z; 8];
				let t36 = cne_r(t34, t35);
				let t37 = splat(4294967294u32);
				let t38 = clt_r(x9, t37);
				let t39 = and_r(t36, t38);
				let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x11) < (7u32)) { u32::MAX } else { 0 }), t39[r]));
				t32 = and_r(t32, t40);
				if !(any(&t32)) { break; }
				let t41 = splat(2147483647u32);
				let t42 = and_r(x9, t41);
				x12 = t42;
				x13 = t37;
				let t43 = b10_r3ll_p(l, lid0, t32, arg3, x12, x6);
				let t44 = and_r(t32, t43);
				if any(&t44) {
					let t45 = b11_al4r2_p(l, lid0, t44, arg2, x12);
					x13 = bsl_r(t44, t45, x13);
				}
				let t46 = ceq_r(x13, t37);
				let t47 = and_r(t32, t46);
				if any(&t47) {
					let t48 = b8_r0r1sl_p(l, lid0, t47, arg0, arg1, arg0, x12);
					x14 = t48;
					let t49: u64 = (1u64).wrapping_shl((32u64) as u32);
					let t50 = splat((t49) as u32);
					let t51 = splat(((t49) >> 32) as u32);
					let t52 = and_r(lo(x14), t50);
					let t53 = and_r(hi(x14), t51);
					let t54 = cat_w(t52, t53);
					let t55: u64 = 0u64;
					let t56 = splat((t55) as u32);
					let t57: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t54[r], t54[(r + 8)], t56[r], Z));
					let t58 = mvn_r(t57);
					let mut t59 = [Z; 8];
					let t60 = and_r(t47, t58);
					let t61 = bic_r(t47, t58);
					{
						let t62: [uint32x4_t; 8] = lo(x14);
						let t63 = orr_r(t33, t62);
						t59 = bsl_r(t60, t63, t59);
					}
					{
						let t64: [uint32x4_t; 8] = lo(x14);
						t59 = bsl_r(t61, t64, t59);
					}
					x13 = bsl_r(t47, t59, x13);
				}
				x9 = bsl_r(t32, x13, x9);
				let t65 = and_r(t32, live);
				let t66 = x11;
				x11 = (x11).wrapping_add(1u32);
			}
			let t67 = splat(2147483648u32);
			let t68 = and_r(x9, t67);
			let t69 = [Z; 8];
			let t70 = cne_r(t68, t69);
			let t71 = splat(4294967294u32);
			let t72 = clt_r(x9, t71);
			let t73 = and_r(t70, t72);
			let t74 = and_r(live, t73);
			if any(&t74) {
				let t75 = splat(2147483647u32);
				let t76 = and_r(x9, t75);
				let t77 = b7_r0r1sl_p(l, lid0, t74, arg0, arg1, arg0, t76);
				x9 = bsl_r(t74, t77, x9);
			}
			b6_ag4r2l_p(l, lid0, live, arg2, x9);
		}
	}
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3ssllg_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: bool, x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 16];
	let mut x11: u32 = 0;
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 8];
	let mut x14 = [Z; 16];
	let mut live = k;
	if !(x5) {
		let t0 = iota(gid0);
		let t1 = splat(x4);
		let t2 = clt_r(t0, t1);
		let t3 = and_r(live, t2);
		if any(&t3) {
			let t4 = b7_r0r1sg_p(l, lid0, t3, arg0, arg1, arg0);
			b6_ag4r2l_p(l, lid0, t3, arg2, t4);
		}
		return;
	}
	if any(&live) {
		let t5 = splat(4294967295u32);
		x9 = t5;
		let t6 = iota(gid0);
		let t7 = splat(x4);
		let t8 = clt_r(t6, t7);
		let t9 = and_r(live, t8);
		if any(&t9) {
			let t10 = b8_r0r1sg_p(l, lid0, t9, arg0, arg1, arg0);
			x10 = t10;
			let t11: u64 = (1u64).wrapping_shl((32u64) as u32);
			let t12 = splat((t11) as u32);
			let t13 = splat(((t11) >> 32) as u32);
			let t14 = and_r(lo(x10), t12);
			let t15 = and_r(hi(x10), t13);
			let t16 = cat_w(t14, t15);
			let t17: u64 = 0u64;
			let t18 = splat((t17) as u32);
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t16[r], t16[(r + 8)], t18[r], Z));
			let t20 = mvn_r(t19);
			let mut t21 = [Z; 8];
			let t22 = and_r(t9, t20);
			let t23 = bic_r(t9, t20);
			{
				let t24: [uint32x4_t; 8] = lo(x10);
				let t25 = splat(2147483648u32);
				let t26 = orr_r(t25, t24);
				t21 = bsl_r(t22, t26, t21);
			}
			{
				let t27: [uint32x4_t; 8] = lo(x10);
				t21 = bsl_r(t23, t27, t21);
			}
			x9 = bsl_r(t9, t21, x9);
			b6_ag4r2l_p(l, lid0, t9, arg2, x9);
		}
		b9_r3gl_p(l, lid0, live, arg3, x7);
		let t28 = splat(x4);
		let t29 = cge_r(t6, t28);
		let t30 = and_r(live, t29);
		{
			live = bic_r(live, t30);
		}
		if any(&live) {
			x11 = 0u32;
			let mut t31 = live;
			loop {
				// Lanes part: each its own rounds.
				let t32 = splat(2147483648u32);
				let t33 = and_r(x9, t32);
				let t34 = [Z; 8];
				let t35 = cne_r(t33, t34);
				let t36 = splat(4294967294u32);
				let t37 = clt_r(x9, t36);
				let t38 = and_r(t35, t37);
				let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x11) < (7u32)) { u32::MAX } else { 0 }), t38[r]));
				t31 = and_r(t31, t39);
				if !(any(&t31)) { break; }
				let t40 = splat(2147483647u32);
				let t41 = and_r(x9, t40);
				x12 = t41;
				x13 = t36;
				let t42 = b10_r3ll_p(l, lid0, t31, arg3, x12, x6);
				let t43 = and_r(t31, t42);
				if any(&t43) {
					let t44 = b11_al4r2_p(l, lid0, t43, arg2, x12);
					x13 = bsl_r(t43, t44, x13);
				}
				let t45 = ceq_r(x13, t36);
				let t46 = and_r(t31, t45);
				if any(&t46) {
					let t47 = b8_r0r1sl_p(l, lid0, t46, arg0, arg1, arg0, x12);
					x14 = t47;
					let t48: u64 = (1u64).wrapping_shl((32u64) as u32);
					let t49 = splat((t48) as u32);
					let t50 = splat(((t48) >> 32) as u32);
					let t51 = and_r(lo(x14), t49);
					let t52 = and_r(hi(x14), t50);
					let t53 = cat_w(t51, t52);
					let t54: u64 = 0u64;
					let t55 = splat((t54) as u32);
					let t56: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t53[r], t53[(r + 8)], t55[r], Z));
					let t57 = mvn_r(t56);
					let mut t58 = [Z; 8];
					let t59 = and_r(t46, t57);
					let t60 = bic_r(t46, t57);
					{
						let t61: [uint32x4_t; 8] = lo(x14);
						let t62 = orr_r(t32, t61);
						t58 = bsl_r(t59, t62, t58);
					}
					{
						let t63: [uint32x4_t; 8] = lo(x14);
						t58 = bsl_r(t60, t63, t58);
					}
					x13 = bsl_r(t46, t58, x13);
				}
				x9 = bsl_r(t31, x13, x9);
				let t64 = and_r(t31, live);
				let t65 = x11;
				x11 = (x11).wrapping_add(1u32);
			}
			let t66 = splat(2147483648u32);
			let t67 = and_r(x9, t66);
			let t68 = [Z; 8];
			let t69 = cne_r(t67, t68);
			let t70 = splat(4294967294u32);
			let t71 = clt_r(x9, t70);
			let t72 = and_r(t69, t71);
			let t73 = and_r(live, t72);
			if any(&t73) {
				let t74 = splat(2147483647u32);
				let t75 = and_r(x9, t74);
				let t76 = b7_r0r1sl_p(l, lid0, t73, arg0, arg1, arg0, t75);
				x9 = bsl_r(t73, t76, x9);
			}
			b6_ag4r2l_p(l, lid0, live, arg2, x9);
		}
	}
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3ssllg_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: bool, x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 16];
	let mut x11: u32 = 0;
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 8];
	let mut x14 = [Z; 16];
	let mut live = splat(u32::MAX);
	if !(x5) {
		if (((gid0) as u64 + 31) <= u32::MAX as u64 && ((gid0) as u64) >= ((x4) as u64)) {
		} else if ((gid0) as u64 + 31) < ((x4) as u64) {
			let t0 = b7_r0r1sg_f(l, lid0, arg0, arg1, arg0);
			b6_ag4r2l_f(l, lid0, arg2, t0);
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t1 = iota(gid0);
			let t2 = splat(x4);
			let t3 = clt_r(t1, t2);
			let t4 = and_r(live, t3);
			if any(&t4) {
				let t5 = b7_r0r1sg_p(l, lid0, t4, arg0, arg1, arg0);
				b6_ag4r2l_p(l, lid0, t4, arg2, t5);
			}
		}
		return;
	}
	if any(&live) {
		let t6 = splat(4294967295u32);
		x9 = t6;
		let t7 = iota(gid0);
		let t8 = splat(x4);
		let t9 = clt_r(t7, t8);
		let t10 = and_r(live, t9);
		if any(&t10) {
			let t11 = b8_r0r1sg_p(l, lid0, t10, arg0, arg1, arg0);
			x10 = t11;
			let t12: u64 = (1u64).wrapping_shl((32u64) as u32);
			let t13 = splat((t12) as u32);
			let t14 = splat(((t12) >> 32) as u32);
			let t15 = and_r(lo(x10), t13);
			let t16 = and_r(hi(x10), t14);
			let t17 = cat_w(t15, t16);
			let t18: u64 = 0u64;
			let t19 = splat((t18) as u32);
			let t20: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t17[r], t17[(r + 8)], t19[r], Z));
			let t21 = mvn_r(t20);
			let mut t22 = [Z; 8];
			let t23 = and_r(t10, t21);
			let t24 = bic_r(t10, t21);
			{
				let t25: [uint32x4_t; 8] = lo(x10);
				let t26 = splat(2147483648u32);
				let t27 = orr_r(t26, t25);
				t22 = bsl_r(t23, t27, t22);
			}
			{
				let t28: [uint32x4_t; 8] = lo(x10);
				t22 = bsl_r(t24, t28, t22);
			}
			x9 = bsl_r(t10, t22, x9);
			b6_ag4r2l_p(l, lid0, t10, arg2, x9);
		}
		b9_r3gl_p(l, lid0, live, arg3, x7);
		let t29 = splat(x4);
		let t30 = cge_r(t7, t29);
		let t31 = and_r(live, t30);
		{
			live = bic_r(live, t31);
		}
		if any(&live) {
			x11 = 0u32;
			let mut t32 = live;
			loop {
				// Lanes part: each its own rounds.
				let t33 = splat(2147483648u32);
				let t34 = and_r(x9, t33);
				let t35 = [Z; 8];
				let t36 = cne_r(t34, t35);
				let t37 = splat(4294967294u32);
				let t38 = clt_r(x9, t37);
				let t39 = and_r(t36, t38);
				let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x11) < (7u32)) { u32::MAX } else { 0 }), t39[r]));
				t32 = and_r(t32, t40);
				if !(any(&t32)) { break; }
				let t41 = splat(2147483647u32);
				let t42 = and_r(x9, t41);
				x12 = t42;
				x13 = t37;
				let t43 = b10_r3ll_p(l, lid0, t32, arg3, x12, x6);
				let t44 = and_r(t32, t43);
				if any(&t44) {
					let t45 = b11_al4r2_p(l, lid0, t44, arg2, x12);
					x13 = bsl_r(t44, t45, x13);
				}
				let t46 = ceq_r(x13, t37);
				let t47 = and_r(t32, t46);
				if any(&t47) {
					let t48 = b8_r0r1sl_p(l, lid0, t47, arg0, arg1, arg0, x12);
					x14 = t48;
					let t49: u64 = (1u64).wrapping_shl((32u64) as u32);
					let t50 = splat((t49) as u32);
					let t51 = splat(((t49) >> 32) as u32);
					let t52 = and_r(lo(x14), t50);
					let t53 = and_r(hi(x14), t51);
					let t54 = cat_w(t52, t53);
					let t55: u64 = 0u64;
					let t56 = splat((t55) as u32);
					let t57: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t54[r], t54[(r + 8)], t56[r], Z));
					let t58 = mvn_r(t57);
					let mut t59 = [Z; 8];
					let t60 = and_r(t47, t58);
					let t61 = bic_r(t47, t58);
					{
						let t62: [uint32x4_t; 8] = lo(x14);
						let t63 = orr_r(t33, t62);
						t59 = bsl_r(t60, t63, t59);
					}
					{
						let t64: [uint32x4_t; 8] = lo(x14);
						t59 = bsl_r(t61, t64, t59);
					}
					x13 = bsl_r(t47, t59, x13);
				}
				x9 = bsl_r(t32, x13, x9);
				let t65 = and_r(t32, live);
				let t66 = x11;
				x11 = (x11).wrapping_add(1u32);
			}
			let t67 = splat(2147483648u32);
			let t68 = and_r(x9, t67);
			let t69 = [Z; 8];
			let t70 = cne_r(t68, t69);
			let t71 = splat(4294967294u32);
			let t72 = clt_r(x9, t71);
			let t73 = and_r(t70, t72);
			let t74 = and_r(live, t73);
			if any(&t74) {
				let t75 = splat(2147483647u32);
				let t76 = and_r(x9, t75);
				let t77 = b7_r0r1sl_p(l, lid0, t74, arg0, arg1, arg0, t76);
				x9 = bsl_r(t74, t77, x9);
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

/// `ukl_atomic_store`.
#[inline(always)]
unsafe fn b6_ag4r2l_f(l: &Launch, lid0: u32, arg2: *const u8, x1: [uint32x4_t; 8]) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = splat(u32::MAX);
	let t0 = (arg2 as *mut u32).add((gid0) as usize);
	vst1q_u32(t0.add(0), x1[0]);
	vst1q_u32(t0.add(4), x1[1]);
	vst1q_u32(t0.add(8), x1[2]);
	vst1q_u32(t0.add(12), x1[3]);
	vst1q_u32(t0.add(16), x1[4]);
	vst1q_u32(t0.add(20), x1[5]);
	vst1q_u32(t0.add(24), x1[6]);
	vst1q_u32(t0.add(28), x1[7]);
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b7_r0r1sg_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: *const u8) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b8_r0r1sg_p(l, lid0, live, arg0, arg1, x2);
	x4 = t0;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2: u64 = (1u64).wrapping_shl((32u64) as u32);
		let t3 = splat((t2) as u32);
		let t4 = splat(((t2) >> 32) as u32);
		let t5 = and_r(lo(x4), t3);
		let t6 = and_r(hi(x4), t4);
		let t7 = cat_w(t5, t6);
		let t8: u64 = 0u64;
		let t9 = splat((t8) as u32);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t7[r], t7[(r + 8)], t9[r], Z));
		let t11 = mvn_r(t10);
		t1 = and_r(t1, t11);
		if !(any(&t1)) { break; }
		let t12: [uint32x4_t; 8] = lo(x4);
		let t13 = b8_r0r1sl_p(l, lid0, t1, arg0, arg1, x2, t12);
		x4 = bsl_w(t1, t13, x4);
	}
	let t14: [uint32x4_t; 8] = lo(x4);
	res = t14;
	return res;
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b7_r0r1sg_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = b8_r0r1sg_f(l, lid0, arg0, arg1, x2);
	x4 = t0;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2: u64 = (1u64).wrapping_shl((32u64) as u32);
		let t3 = splat((t2) as u32);
		let t4 = splat(((t2) >> 32) as u32);
		let t5 = and_r(lo(x4), t3);
		let t6 = and_r(hi(x4), t4);
		let t7 = cat_w(t5, t6);
		let t8: u64 = 0u64;
		let t9 = splat((t8) as u32);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t7[r], t7[(r + 8)], t9[r], Z));
		let t11 = mvn_r(t10);
		t1 = and_r(t1, t11);
		if !(any(&t1)) { break; }
		let t12: [uint32x4_t; 8] = lo(x4);
		let t13 = b8_r0r1sl_p(l, lid0, t1, arg0, arg1, x2, t12);
		x4 = bsl_w(t1, t13, x4);
	}
	let t14: [uint32x4_t; 8] = lo(x4);
	res = t14;
	return res;
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b7_r0r1sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: *const u8, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b8_r0r1sl_p(l, lid0, live, arg0, arg1, x2, x3);
	x4 = t0;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2: u64 = (1u64).wrapping_shl((32u64) as u32);
		let t3 = splat((t2) as u32);
		let t4 = splat(((t2) >> 32) as u32);
		let t5 = and_r(lo(x4), t3);
		let t6 = and_r(hi(x4), t4);
		let t7 = cat_w(t5, t6);
		let t8: u64 = 0u64;
		let t9 = splat((t8) as u32);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t7[r], t7[(r + 8)], t9[r], Z));
		let t11 = mvn_r(t10);
		t1 = and_r(t1, t11);
		if !(any(&t1)) { break; }
		let t12: [uint32x4_t; 8] = lo(x4);
		let t13 = b8_r0r1sl_p(l, lid0, t1, arg0, arg1, x2, t12);
		x4 = bsl_w(t1, t13, x4);
	}
	let t14: [uint32x4_t; 8] = lo(x4);
	res = t14;
	return res;
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b8_r0r1sg_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: *const u8) -> [uint32x4_t; 16] {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: u32 = 0;
	let mut x5 = [Z; 16];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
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
		x4 = gid0.wrapping_sub(1u32);
		let t5 = b12_r0r1si_p(l, lid0, live, arg0, arg1, x2, x4);
		x5 = t5;
		let t6: u64 = 1u64;
		let t7 = splat((t6) as u32);
		let t8 = and_r(lo(x5), t7);
		let t9: u64 = 0u64;
		let t10 = splat((t9) as u32);
		let t11 = ceq_r(t8, t10);
		let t12 = and_r(live, t11);
		{
			let t13 = iota(x4);
			let t14 = cat_w(lo(t13), [Z; 8]);
			res = bsl_w(t12, t14, res);
			live = bic_r(live, t12);
		}
		if any(&live) {
			let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<2>(x5[r]), vshlq_n_u32::<30>(x5[(r + 8)])));
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<2>(x5[(r + 8)]));
			let t17 = cat_w(t15, t16);
			let t18: [uint32x4_t; 8] = lo(t17);
			x6 = t18;
			let t19 = splat(1u32);
			let t20 = sub_r(x6, t19);
			let t21 = cge_r(t20, t0);
			let t22 = and_r(live, t21);
			{
				let t23 = splat64(4294967295u64);
				res = bsl_w(t22, t23, res);
				live = bic_r(live, t22);
			}
			if any(&live) {
				let t24 = sub_r(t0, x6);
				x7 = t24;
				let t25: u64 = 2u64;
				let t26 = splat((t25) as u32);
				let t27 = and_r(lo(x5), t26);
				let t28: u64 = 0u64;
				let t29 = splat((t28) as u32);
				let t30 = ceq_r(t27, t29);
				let t31 = mvn_r(t30);
				let t32 = and_r(live, t31);
				{
					let t33 = cat_w(lo(x7), [Z; 8]);
					res = bsl_w(t32, t33, res);
					live = bic_r(live, t32);
				}
				if any(&live) {
					let t34 = ceq_r(x7, t1);
					let t35 = and_r(live, t34);
					{
						let t36 = splat64(4294967295u64);
						res = bsl_w(t35, t36, res);
						live = bic_r(live, t35);
					}
					if any(&live) {
						let t37: u64 = (1u64).wrapping_shl((32u64) as u32);
						let t38 = splat((t37) as u32);
						let t39 = splat(((t37) >> 32) as u32);
						let t40 = orr_r(t38, x7);
						let t41 = cat_w(t40, lo(t39));
						res = bsl_w(live, t41, res);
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
unsafe fn b8_r0r1sg_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8) -> [uint32x4_t; 16] {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: u32 = 0;
	let mut x5 = [Z; 16];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		x4 = gid0.wrapping_sub(1u32);
		let t0 = b12_r0r1si_f(l, lid0, arg0, arg1, x2, x4);
		x5 = t0;
		let t1: u64 = 1u64;
		let t2 = splat((t1) as u32);
		let t3 = and_r(lo(x5), t2);
		let t4: u64 = 0u64;
		let t5 = splat((t4) as u32);
		let t6 = ceq_r(t3, t5);
		{
			let t7 = iota(x4);
			let t8 = cat_w(lo(t7), [Z; 8]);
			res = bsl_w(t6, t8, res);
			live = bic_r(live, t6);
		}
		if any(&live) {
			let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<2>(x5[r]), vshlq_n_u32::<30>(x5[(r + 8)])));
			let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<2>(x5[(r + 8)]));
			let t11 = cat_w(t9, t10);
			let t12: [uint32x4_t; 8] = lo(t11);
			x6 = t12;
			let t13 = splat(1u32);
			let t14 = sub_r(x6, t13);
			let t15 = iota(gid0);
			let t16 = cge_r(t14, t15);
			let t17 = and_r(live, t16);
			{
				let t18 = splat64(4294967295u64);
				res = bsl_w(t17, t18, res);
				live = bic_r(live, t17);
			}
			if any(&live) {
				let t19 = sub_r(t15, x6);
				x7 = t19;
				let t20: u64 = 2u64;
				let t21 = splat((t20) as u32);
				let t22 = and_r(lo(x5), t21);
				let t23: u64 = 0u64;
				let t24 = splat((t23) as u32);
				let t25 = ceq_r(t22, t24);
				let t26 = mvn_r(t25);
				let t27 = and_r(live, t26);
				{
					let t28 = cat_w(lo(x7), [Z; 8]);
					res = bsl_w(t27, t28, res);
					live = bic_r(live, t27);
				}
				if any(&live) {
					let t29 = [Z; 8];
					let t30 = ceq_r(x7, t29);
					let t31 = and_r(live, t30);
					{
						let t32 = splat64(4294967295u64);
						res = bsl_w(t31, t32, res);
						live = bic_r(live, t31);
					}
					if any(&live) {
						let t33: u64 = (1u64).wrapping_shl((32u64) as u32);
						let t34 = splat((t33) as u32);
						let t35 = splat(((t33) >> 32) as u32);
						let t36 = orr_r(t34, x7);
						let t37 = cat_w(t36, lo(t35));
						res = bsl_w(live, t37, res);
						live = bic_r(live, live);
					}
				}
			}
		}
	} else if false {
		let t38 = splat64(4294967295u64);
		res = t38;
		return res;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t39 = iota(gid0);
		let t40 = [Z; 8];
		let t41 = ceq_r(t39, t40);
		let t42 = and_r(live, t41);
		{
			let t43 = splat64(4294967295u64);
			res = bsl_w(t42, t43, res);
			live = bic_r(live, t42);
		}
		if any(&live) {
			x4 = gid0.wrapping_sub(1u32);
			let t44 = b12_r0r1si_p(l, lid0, live, arg0, arg1, x2, x4);
			x5 = t44;
			let t45: u64 = 1u64;
			let t46 = splat((t45) as u32);
			let t47 = and_r(lo(x5), t46);
			let t48: u64 = 0u64;
			let t49 = splat((t48) as u32);
			let t50 = ceq_r(t47, t49);
			let t51 = and_r(live, t50);
			{
				let t52 = iota(x4);
				let t53 = cat_w(lo(t52), [Z; 8]);
				res = bsl_w(t51, t53, res);
				live = bic_r(live, t51);
			}
			if any(&live) {
				let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<2>(x5[r]), vshlq_n_u32::<30>(x5[(r + 8)])));
				let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<2>(x5[(r + 8)]));
				let t56 = cat_w(t54, t55);
				let t57: [uint32x4_t; 8] = lo(t56);
				x6 = t57;
				let t58 = splat(1u32);
				let t59 = sub_r(x6, t58);
				let t60 = cge_r(t59, t39);
				let t61 = and_r(live, t60);
				{
					let t62 = splat64(4294967295u64);
					res = bsl_w(t61, t62, res);
					live = bic_r(live, t61);
				}
				if any(&live) {
					let t63 = sub_r(t39, x6);
					x7 = t63;
					let t64: u64 = 2u64;
					let t65 = splat((t64) as u32);
					let t66 = and_r(lo(x5), t65);
					let t67: u64 = 0u64;
					let t68 = splat((t67) as u32);
					let t69 = ceq_r(t66, t68);
					let t70 = mvn_r(t69);
					let t71 = and_r(live, t70);
					{
						let t72 = cat_w(lo(x7), [Z; 8]);
						res = bsl_w(t71, t72, res);
						live = bic_r(live, t71);
					}
					if any(&live) {
						let t73 = ceq_r(x7, t40);
						let t74 = and_r(live, t73);
						{
							let t75 = splat64(4294967295u64);
							res = bsl_w(t74, t75, res);
							live = bic_r(live, t74);
						}
						if any(&live) {
							let t76: u64 = (1u64).wrapping_shl((32u64) as u32);
							let t77 = splat((t76) as u32);
							let t78 = splat(((t76) >> 32) as u32);
							let t79 = orr_r(t77, x7);
							let t80 = cat_w(t79, lo(t78));
							res = bsl_w(live, t80, res);
							live = bic_r(live, live);
						}
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b8_r0r1sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: *const u8, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = [Z; 8];
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = splat(1u32);
		let t5 = sub_r(x3, t4);
		x4 = t5;
		let t6 = b12_r0r1sl_p(l, lid0, live, arg0, arg1, x2, x4);
		x5 = t6;
		let t7: u64 = 1u64;
		let t8 = splat((t7) as u32);
		let t9 = and_r(lo(x5), t8);
		let t10: u64 = 0u64;
		let t11 = splat((t10) as u32);
		let t12 = ceq_r(t9, t11);
		let t13 = and_r(live, t12);
		{
			let t14 = cat_w(lo(x4), [Z; 8]);
			res = bsl_w(t13, t14, res);
			live = bic_r(live, t13);
		}
		if any(&live) {
			let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<2>(x5[r]), vshlq_n_u32::<30>(x5[(r + 8)])));
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<2>(x5[(r + 8)]));
			let t17 = cat_w(t15, t16);
			let t18: [uint32x4_t; 8] = lo(t17);
			x6 = t18;
			let t19 = sub_r(x6, t4);
			let t20 = cge_r(t19, x3);
			let t21 = and_r(live, t20);
			{
				let t22 = splat64(4294967295u64);
				res = bsl_w(t21, t22, res);
				live = bic_r(live, t21);
			}
			if any(&live) {
				let t23 = sub_r(x3, x6);
				x7 = t23;
				let t24: u64 = 2u64;
				let t25 = splat((t24) as u32);
				let t26 = and_r(lo(x5), t25);
				let t27: u64 = 0u64;
				let t28 = splat((t27) as u32);
				let t29 = ceq_r(t26, t28);
				let t30 = mvn_r(t29);
				let t31 = and_r(live, t30);
				{
					let t32 = cat_w(lo(x7), [Z; 8]);
					res = bsl_w(t31, t32, res);
					live = bic_r(live, t31);
				}
				if any(&live) {
					let t33 = ceq_r(x7, t0);
					let t34 = and_r(live, t33);
					{
						let t35 = splat64(4294967295u64);
						res = bsl_w(t34, t35, res);
						live = bic_r(live, t34);
					}
					if any(&live) {
						let t36: u64 = (1u64).wrapping_shl((32u64) as u32);
						let t37 = splat((t36) as u32);
						let t38 = splat(((t36) >> 32) as u32);
						let t39 = orr_r(t37, x7);
						let t40 = cat_w(t39, lo(t38));
						res = bsl_w(live, t40, res);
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
	let t1 = b11_al4r3_p(l, lid0, live, arg3, t0);
	x3 = t1;
	let t2 = cge_r(x1, x2);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32(((5u32) & 31) as i32))));
	let t4 = splat(31u32);
	let t5 = and_r(t3, t4);
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t5[r], vdupq_n_u32(31))))));
	let t7 = splat(1u32);
	let t8 = and_r(t6, t7);
	let t9 = [Z; 8];
	let t10 = cne_r(t8, t9);
	let t11 = orr_r(t2, t10);
	res = t11;
	return res;
}

/// `ukl_atomic_load`.
#[inline(always)]
unsafe fn b11_al4r2_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg2: *const u8, x0i: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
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
unsafe fn b12_r0r1si_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = iota(x3);
	let t1 = b14_r0r1ssl_p(l, lid0, live, arg0, arg1, x2, 0u32, t0);
	res = t1;
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b12_r0r1si_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> [uint32x4_t; 16] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = iota(x3);
	let t1 = b14_r0r1ssl_p(l, lid0, splat(u32::MAX), arg0, arg1, x2, 0u32, t0);
	res = t1;
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b12_r0r1sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: *const u8, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = b14_r0r1ssl_p(l, lid0, live, arg0, arg1, x2, 0u32, x3);
	res = t0;
	return res;
}

/// `ukl_atomic_or`.
#[inline(always)]
unsafe fn b13_al4r3l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg3: *const u8, x0i: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let (mut t0, mut t1, mut t2, mut t3) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
	for r in 0..8 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); vst1q_u32(t1.as_mut_ptr().add(4 * r), x0i[r]); vst1q_u32(t2.as_mut_ptr().add(4 * r), x1[r]); }
	for j in 0..32 { if t0[j] != 0 { t3[j] = AtomicU32::from_ptr((arg3 as *mut u8).add(t1[j] as usize * 4) as *mut u32).fetch_or(t2[j], Relaxed); } }
	let t4: [uint32x4_t; 8] = [vld1q_u32(t3.as_ptr().add(0)), vld1q_u32(t3.as_ptr().add(4)), vld1q_u32(t3.as_ptr().add(8)), vld1q_u32(t3.as_ptr().add(12)), vld1q_u32(t3.as_ptr().add(16)), vld1q_u32(t3.as_ptr().add(20)), vld1q_u32(t3.as_ptr().add(24)), vld1q_u32(t3.as_ptr().add(28))];
	res = t4;
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b14_r0r1ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x5: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x7: u64 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = b15_r0r1ss_p(l, lid0, live, arg0, arg1, x2, x3);
	x5 = t0;
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t2 = b16_r0r1ssl_p(l, lid0, live, arg0, arg1, x2, (1u32).wrapping_add(x3), t1);
	x6 = t2;
	let t3 = b17_s_p(l, lid0, live, x5);
	x7 = t3;
	let t4 = splat(1023u32);
	let t5 = and_r(x4, t4);
	let t6 = splat(x5);
	let t7 = mul_r(t5, t6);
	let t8 = b18_r0r1slls_p(l, lid0, live, arg0, arg1, x2, x6, t7, 8u32);
	let t9: u64 = x7;
	let t10 = splat((t9) as u32);
	let t11 = splat(((t9) >> 32) as u32);
	let t12 = and_r(lo(t8), t10);
	let t13 = and_r(hi(t8), t11);
	let t14 = cat_w(t12, t13);
	x8 = t14;
	let t15: u64 = x7;
	let t16 = splat((t15) as u32);
	let t17 = splat(((t15) >> 32) as u32);
	let t18 = eq64_r(lo(x8), hi(x8), t16, t17);
	let mut t19 = [Z; 16];
	let t20 = and_r(live, t18);
	let t21 = bic_r(live, t18);
	if any(&t20) {
		let t22: [uint32x4_t; 16];
		let t23 = bits(&t20);
		if t23.count_ones() <= 2 {
			let t24 = words8(x4);
			let mut t25 = [0u32; 64];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = splat(t24[j]);
				let t28 = b19_r0r1ssl_p(l, lid0, splat(u32::MAX), arg0, arg1, x2, (x3).wrapping_add(1u32), t27);
				t25[j] = vgetq_lane_u32::<0>(t28[0]);
				t25[32 + j] = vgetq_lane_u32::<0>(t28[8]);
			}
			t22 = regs16(t25);
		} else {
			let t29 = b19_r0r1ssl_p(l, lid0, t20, arg0, arg1, x2, (x3).wrapping_add(1u32), x4);
			t22 = t29;
		}
		t19 = bsl_w(t20, t22, t19);
	}
	{
		t19 = bsl_w(t21, x8, t19);
	}
	res = t19;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b15_r0r1ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 16u32);
	res = (((t0).wrapping_shr(((4u32).wrapping_mul(x3)) as u32)) & (15u32));
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b16_r0r1ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 40u32);
	let t1 = splat(t0);
	let t2 = mul_r(x4, t1);
	let t3 = b21_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 0u32);
	let t4 = splat(t3);
	let t5 = add_r(t2, t4);
	x5 = t5;
	if ((x3) == (0u32)) {
		res = x5;
		return res;
	}
	let t6 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 4u32);
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vdupq_n_s32(((10u32) & 31) as i32)));
	let t8 = splat(t6);
	let t9 = sub_r(t8, t7);
	let t10 = b22_ls_p(l, lid0, live, t9, 1024u32);
	x6 = t10;
	let t11 = b21_r0r1ss_p(l, lid0, live, arg0, arg1, x2, x3);
	let t12 = splat(t11);
	let t13 = mul_r(x6, t12);
	let t14 = add_r(x5, t13);
	res = t14;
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
unsafe fn b18_r0r1slls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: *const u8, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = b23_r0lls_p(l, lid0, live, arg0, x3, x4, x5);
	res = t0;
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b19_r0r1ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut x10: u32 = 0;
	let mut x11 = [Z; 8];
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 8];
	let mut x14 = [Z; 8];
	let mut x15 = [Z; 8];
	let mut x16 = [Z; 8];
	let mut x17: u64 = 0;
	let mut x18 = [Z; 16];
	let mut x19 = [Z; 8];
	let mut x20 = [Z; 8];
	let mut x21 = [Z; 16];
	let mut x22 = [Z; 16];
	let mut x23 = [Z; 16];
	let mut x24 = [Z; 8];
	let mut x25: u32 = 0;
	let mut x26 = [Z; 8];
	let mut x27 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, (44u32).wrapping_add((4u32).wrapping_mul(x3)));
	x5 = t0;
	let t1 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, (60u32).wrapping_add((4u32).wrapping_mul(x3)));
	x6 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x7 = t2;
	let t3 = splat(4u32);
	let t4 = mul_r(x7, t3);
	let t5 = b24_r0r1ssls_p(l, lid0, live, arg0, arg1, x2, x6, t4, 4u32);
	let t6: [uint32x4_t; 8] = lo(t5);
	x8 = t6;
	let t7 = mul_r(x7, t3);
	let t8 = add_r(t7, t3);
	let t9 = b24_r0r1ssls_p(l, lid0, live, arg0, arg1, x2, x6, t8, 4u32);
	let t10: [uint32x4_t; 8] = lo(t9);
	x9 = t10;
	let t11 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 4u32);
	x10 = ((t11).wrapping_add(255u32)).wrapping_shr((8u32) as u32);
	let t12 = mul_r(x7, t3);
	let t13 = splat(x10);
	let t14 = sub_r(t13, t12);
	let t15 = b25_sl_p(l, lid0, live, 4u32, t14);
	x11 = t15;
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t17 = splat(3u32);
	let t18 = and_r(t16, t17);
	x12 = t18;
	let t19 = [Z; 8];
	let t20 = ceq_r(x12, t19);
	let mut t21 = [Z; 8];
	let t22 = and_r(live, t20);
	let t23 = bic_r(live, t20);
	{
		t21 = bsl_r(t22, t19, t21);
	}
	if any(&t23) {
		let t24 = splat(1u32);
		let t25 = sub_r(x12, t24);
		let t26 = splat(2u32);
		let t27 = mul_r(t26, t25);
		let t28 = add_r(x8, t27);
		let t29 = b26_ll_p(l, lid0, t23, t28, x9);
		let t30 = b24_r0r1ssls_p(l, lid0, t23, arg0, arg1, x2, x5, t29, 2u32);
		let t31: [uint32x4_t; 8] = lo(t30);
		t21 = bsl_r(t23, t31, t21);
	}
	x13 = t21;
	let t32 = splat(2u32);
	let t33 = mul_r(t32, x12);
	let t34 = add_r(x8, t33);
	let t35 = b26_ll_p(l, lid0, live, t34, x9);
	let t36 = b24_r0r1ssls_p(l, lid0, live, arg0, arg1, x2, x5, t35, 2u32);
	let t37: [uint32x4_t; 8] = lo(t36);
	x14 = t37;
	let t38 = mul_r(t32, x11);
	let t39 = add_r(x8, t38);
	x15 = t39;
	let t40 = splat(255u32);
	let t41 = and_r(x4, t40);
	x16 = t41;
	x17 = 9259542123273814144u64;
	let t42: u64 = 72340172838076673u64;
	let t43 = splat((t42) as u32);
	let t44 = splat(((t42) >> 32) as u32);
	let t45 = mulhi_r(x16, t43);
	let t46 = mul_r(x16, t43);
	let t47 = mla_r(t45, x16, t44);
	let t48 = cat_w(t46, t47);
	x18 = t48;
	x19 = x13;
	x20 = x13;
	let mut t49 = live;
	loop {
		// Lanes part: each its own rounds.
		let t50 = clt_r(x20, x14);
		t49 = and_r(t49, t50);
		if !(any(&t49)) { break; }
		let t51 = add_r(x15, x20);
		let t52 = b26_ll_p(l, lid0, t49, t51, x9);
		let t53 = b24_r0r1ssls_p(l, lid0, t49, arg0, arg1, x2, x5, t52, 8u32);
		x21 = t53;
		let t54: u64 = x17;
		let t55 = splat((t54) as u32);
		let t56 = splat(((t54) >> 32) as u32);
		let t57 = orr_r(lo(x21), t55);
		let t58 = orr_r(hi(x21), t56);
		let t59 = cat_w(t57, t58);
		let t60: u64 = !(x17);
		let t61 = splat((t60) as u32);
		let t62 = splat(((t60) >> 32) as u32);
		let t63 = and_r(lo(x18), t61);
		let t64 = and_r(hi(x18), t62);
		let t65 = cat_w(t63, t64);
		let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t59[r], t65[r]));
		let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t59[r], t65[r]));
		let t68 = sbc_r(hi(t59), hi(t65), t66);
		let t69 = cat_w(t67, t68);
		x22 = t69;
		let t70: [uint32x4_t; 16] = core::array::from_fn(|r| vmvnq_u32(x21[r]));
		let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t70[r], x18[r]));
		let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t70[(r + 8)], x18[(r + 8)]));
		let t73 = cat_w(t71, t72);
		let t74: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x21[r], x18[r]));
		let t75: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x21[(r + 8)], x18[(r + 8)]));
		let t76 = cat_w(t74, t75);
		let t77 = mvn_r(t76);
		let t78 = mvn_r(x22);
		let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t77[r], t78[r]));
		let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t77[(r + 8)], t78[(r + 8)]));
		let t81 = cat_w(t79, t80);
		let t82: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(t73[r], t81[r]));
		let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(t73[(r + 8)], t81[(r + 8)]));
		let t84 = cat_w(t82, t83);
		let t85: u64 = x17;
		let t86 = splat((t85) as u32);
		let t87 = splat(((t85) >> 32) as u32);
		let t88 = and_r(t86, lo(t84));
		let t89 = and_r(t87, hi(t84));
		let t90 = cat_w(t88, t89);
		x23 = t90;
		let t91 = sub_r(x14, x20);
		x24 = t91;
		let t92 = splat(8u32);
		let t93 = cge_r(x24, t92);
		let mut t94 = [Z; 16];
		let t95 = and_r(t49, t93);
		let t96 = bic_r(t49, t93);
		{
			t94 = bsl_w(t95, x23, t94);
		}
		{
			let t97 = mul_r(t92, x24);
			let t98: u64 = 1u64;
			let t99 = splat((t98) as u32);
			let t100: [uint32x4_t; 8] = lo(t97);
			let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t100[r], vdupq_n_u32(63)));
			let t102: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t99[r], vreinterpretq_s32_u32(t101[r])));
			let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t99[r], vsubq_s32(vreinterpretq_s32_u32(t101[r]), vdupq_n_s32(32))));
			let t104 = cat_w(t102, t103);
			let t105: u64 = 1u64;
			let t106 = splat((t105) as u32);
			let t107 = clt_r(lo(t104), t106);
			let t108 = sub_r(lo(t104), t106);
			let t109: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t104[(r + 8)], Z, t107[r]));
			let t110 = cat_w(t108, t109);
			let t111: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x23[r], t110[r]));
			let t112: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x23[(r + 8)], t110[(r + 8)]));
			let t113 = cat_w(t111, t112);
			t94 = bsl_w(t96, t113, t94);
		}
		let t114 = b27_l_p(l, lid0, t49, t94);
		let t115 = add_r(x19, t114);
		x19 = bsl_r(t49, t115, x19);
		let t116 = and_r(t49, live);
		let t117 = add_r(x20, t92);
		x20 = t117;
	}
	x13 = x19;
	let t118 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 16u32);
	x25 = (((t118).wrapping_shr((((((4u32).wrapping_mul(x3)).wrapping_add(16u32)) & (31u32))) as u32)) & (15u32));
	let t119 = splat(1u32);
	let t120 = sub_r(x11, t119);
	let t121 = mul_r(t32, t120);
	let t122 = add_r(x8, t121);
	let t123 = b26_ll_p(l, lid0, live, t122, x9);
	let t124 = b24_r0r1ssls_p(l, lid0, live, arg0, arg1, x2, x5, t123, 2u32);
	let t125: [uint32x4_t; 8] = lo(t124);
	x26 = t125;
	let t126 = add_r(x15, x26);
	let t127 = splat(x25);
	let t128 = mul_r(x13, t127);
	let t129 = add_r(t126, t128);
	let t130 = b26_ll_p(l, lid0, live, t129, x9);
	x27 = t130;
	let t131 = b24_r0r1ssls_p(l, lid0, live, arg0, arg1, x2, x5, x27, 8u32);
	let t132 = b17_s_p(l, lid0, live, x25);
	let t133: u64 = t132;
	let t134 = splat((t133) as u32);
	let t135 = splat(((t133) >> 32) as u32);
	let t136 = and_r(lo(t131), t134);
	let t137 = and_r(hi(t131), t135);
	let t138 = cat_w(t136, t137);
	res = t138;
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b20_r0r1ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (arg1.wrapping_add(((((x3).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b21_r0r1ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, (20u32).wrapping_add((4u32).wrapping_mul(x3)));
	res = t0;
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
	let t0 = add_r(x1, x2);
	let t1 = clt_r(t0, x1);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t1[r]));
	let t3 = cat_w(lo(t0), t2);
	let t4 = b28_r0ls_p(l, lid0, live, arg0, t3, x3);
	x4 = t4;
	let t5: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t5 = x4;
	} else {
		let t6 = b29_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
		let t7: u64 = t6;
		let t8 = splat((t7) as u32);
		let t9 = splat(((t7) >> 32) as u32);
		let t10 = and_r(lo(x4), t8);
		let t11 = and_r(hi(x4), t9);
		let t12 = cat_w(t10, t11);
		t5 = t12;
	}
	res = t5;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b24_r0r1ssls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: [uint32x4_t; 8], x5: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = b30_r0sls_p(l, lid0, live, arg0, x3, x4, x5);
	res = t0;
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
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[(r + 8)]))))));
	res = t0;
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b28_r0ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if ((x2) == (8u32)) {
		let t0 = cat_w(live, live);
		let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x1[r], t0[r]));
		let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x1[(r + 8)], t0[(r + 8)]));
		let t3 = cat_w(t1, t2);
		let t4: u64 = ((arg0) as usize as u64);
		let t5 = splat((t4) as u32);
		let t6 = splat(((t4) >> 32) as u32);
		let t7 = add_r(t5, lo(t3));
		let t8 = clt_r(t7, t5);
		let t9 = adc_r(t6, hi(t3), t8);
		let t10 = cat_w(lo(t7), t9);
		let t11: [uint32x4_t; 8] = lo(t10);
		let t12: [uint32x4_t; 8] = hi(t10);
		let t13 = addrs(t11, t12, live);
		let mut t14 = [Z; 16];
		t14 = ldj_u64(|j| (t13[j] as *const u8) as *const u8);
		res = t14;
		return res;
	}
	if ((x2) == (4u32)) {
		let t15 = cat_w(live, live);
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x1[r], t15[r]));
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x1[(r + 8)], t15[(r + 8)]));
		let t18 = cat_w(t16, t17);
		let t19: u64 = ((arg0) as usize as u64);
		let t20 = splat((t19) as u32);
		let t21 = splat(((t19) >> 32) as u32);
		let t22 = add_r(t20, lo(t18));
		let t23 = clt_r(t22, t20);
		let t24 = adc_r(t21, hi(t18), t23);
		let t25 = cat_w(lo(t22), t24);
		let t26: [uint32x4_t; 8] = lo(t25);
		let t27: [uint32x4_t; 8] = hi(t25);
		let t28 = addrs(t26, t27, live);
		let mut t29 = [Z; 8];
		t29 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
		let t30 = cat_w(lo(t29), [Z; 8]);
		res = t30;
		return res;
	}
	if ((x2) == (2u32)) {
		let t31 = cat_w(live, live);
		let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x1[r], t31[r]));
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x1[(r + 8)], t31[(r + 8)]));
		let t34 = cat_w(t32, t33);
		let t35: u64 = ((arg0) as usize as u64);
		let t36 = splat((t35) as u32);
		let t37 = splat(((t35) >> 32) as u32);
		let t38 = add_r(t36, lo(t34));
		let t39 = clt_r(t38, t36);
		let t40 = adc_r(t37, hi(t34), t39);
		let t41 = cat_w(lo(t38), t40);
		let t42: [uint32x4_t; 8] = lo(t41);
		let t43: [uint32x4_t; 8] = hi(t41);
		let t44 = addrs(t42, t43, live);
		let mut t45 = [Z; 8];
		t45 = ldj_u16(|j| (t44[j] as *const u8) as *const u8);
		let t46 = cat_w(lo(t45), [Z; 8]);
		res = t46;
		return res;
	}
	if ((x2) == (1u32)) {
		let t47 = cat_w(live, live);
		let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x1[r], t47[r]));
		let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x1[(r + 8)], t47[(r + 8)]));
		let t50 = cat_w(t48, t49);
		let t51: u64 = ((arg0) as usize as u64);
		let t52 = splat((t51) as u32);
		let t53 = splat(((t51) >> 32) as u32);
		let t54 = add_r(t52, lo(t50));
		let t55 = clt_r(t54, t52);
		let t56 = adc_r(t53, hi(t50), t55);
		let t57 = cat_w(lo(t54), t56);
		let t58: [uint32x4_t; 8] = lo(t57);
		let t59: [uint32x4_t; 8] = hi(t57);
		let t60 = addrs(t58, t59, live);
		let mut t61 = [Z; 8];
		t61 = ldj_u8(|j| (t60[j] as *const u8) as *const u8);
		let t62 = cat_w(lo(t61), [Z; 8]);
		res = t62;
		return res;
	}
	let t63 = cat_w(live, live);
	let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x1[r], t63[r]));
	let t65: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x1[(r + 8)], t63[(r + 8)]));
	let t66 = cat_w(t64, t65);
	let t67: u64 = ((arg0) as usize as u64);
	let t68 = splat((t67) as u32);
	let t69 = splat(((t67) >> 32) as u32);
	let t70 = add_r(t68, lo(t66));
	let t71 = clt_r(t70, t68);
	let t72 = adc_r(t69, hi(t66), t71);
	let t73 = cat_w(lo(t70), t72);
	let t74: u64 = ((arg0) as usize as u64);
	let t75 = splat((t74) as u32);
	let t76 = splat(((t74) >> 32) as u32);
	let t77 = add_r(t75, lo(x1));
	let t78 = clt_r(t77, t75);
	let t79 = adc_r(t76, hi(x1), t78);
	let t80 = cat_w(lo(t77), t79);
	let t81: u64 = 7u64;
	let t82 = splat((t81) as u32);
	let t83 = and_r(lo(t80), t82);
	let t84 = clt_r(lo(t73), t83);
	let t85 = sub_r(lo(t73), t83);
	let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t73[(r + 8)], Z, t84[r]));
	let t87 = cat_w(t85, t86);
	x3 = t87;
	let t88: [uint32x4_t; 8] = lo(x3);
	let t89: [uint32x4_t; 8] = hi(x3);
	let t90 = addrs(t88, t89, live);
	let t91: u64 = ((arg0) as usize as u64);
	let t92 = splat((t91) as u32);
	let t93 = splat(((t91) >> 32) as u32);
	let t94 = add_r(t92, lo(x1));
	let t95 = clt_r(t94, t92);
	let t96 = adc_r(t93, hi(x1), t95);
	let t97 = cat_w(lo(t94), t96);
	let t98: u64 = 7u64;
	let t99 = splat((t98) as u32);
	let t100 = and_r(lo(t97), t99);
	let t101 = splat(8u32);
	let t102 = mul_r(t100, t101);
	x4 = t102;
	let mut t103 = [Z; 16];
	t103 = ldj_u64(|j| (t90[j] as *const u8) as *const u8);
	let t104: [uint32x4_t; 8] = lo(x4);
	let t105: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t104[r], vdupq_n_u32(63)));
	let t106: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t103[r], vnegq_s32(vreinterpretq_s32_u32(t105[r]))), vshlq_u32(t103[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t105[r])))));
	let t107: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t103[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t105[r]))));
	let t108 = cat_w(t106, t107);
	x5 = t108;
	let t109 = [Z; 8];
	let t110 = cne_r(x4, t109);
	let t111 = splat((x2).wrapping_mul(8u32));
	let t112 = add_r(x4, t111);
	let t113 = splat(64u32);
	let t114 = cgt_r(t112, t113);
	let t115 = and_r(t110, t114);
	let mut t116 = [Z; 16];
	let t117 = and_r(live, t115);
	let t118 = bic_r(live, t115);
	{
		let t119: u64 = (1u64).wrapping_mul(8u64);
		let t120 = splat((t119) as u32);
		let t121 = splat(((t119) >> 32) as u32);
		let t122 = add_r(lo(x3), t120);
		let t123 = clt_r(t122, lo(x3));
		let t124 = adc_r(hi(x3), t121, t123);
		let t125 = cat_w(lo(t122), t124);
		let t126: [usize; 32] = core::array::from_fn(|j| t90[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let mut t127 = [Z; 16];
		t127 = ldj_u64(|j| (t126[j] as *const u8) as *const u8);
		let t128 = sub_r(t113, x4);
		let t129: [uint32x4_t; 8] = lo(t128);
		let t130: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t129[r], vdupq_n_u32(63)));
		let t131: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t127[r], vreinterpretq_s32_u32(t130[r])));
		let t132: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t127[(r + 8)], vreinterpretq_s32_u32(t130[r])), vshlq_u32(t127[r], vsubq_s32(vreinterpretq_s32_u32(t130[r]), vdupq_n_s32(32)))));
		let t133 = cat_w(t131, t132);
		let t134: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x5[r], t133[r]));
		let t135: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x5[(r + 8)], t133[(r + 8)]));
		let t136 = cat_w(t134, t135);
		t116 = bsl_w(t117, t136, t116);
	}
	{
		t116 = bsl_w(t118, x5, t116);
	}
	res = t116;
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b28_r0al1s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1b: *const u8, x1i: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if ((x2) == (8u32)) {
		let t0 = ix_on(live, x1i);
		let t1 = ld_u64((arg0).wrapping_add((x1b) as usize) as *const u8, t0, 1);
		res = t1;
		return res;
	}
	if ((x2) == (4u32)) {
		let t2 = ix_on(live, x1i);
		let t3 = ld_u32((arg0).wrapping_add((x1b) as usize) as *const u8, t2, 1);
		let t4 = cat_w(lo(t3), [Z; 8]);
		res = t4;
		return res;
	}
	if ((x2) == (2u32)) {
		let t5 = ix_on(live, x1i);
		let t6 = ld_u16((arg0).wrapping_add((x1b) as usize) as *const u8, t5, 1);
		let t7 = cat_w(lo(t6), [Z; 8]);
		res = t7;
		return res;
	}
	if ((x2) == (1u32)) {
		let t8 = ix_on(live, x1i);
		let t9 = ld_u8((arg0).wrapping_add((x1b) as usize) as *const u8, t8, 1);
		let t10 = cat_w(lo(t9), [Z; 8]);
		res = t10;
		return res;
	}
	let t11: [uint32x4_t; 8] = lo(x1i);
	let t12: u64 = (((x1b).wrapping_add((((arg0) as usize as u64)) as usize)) as usize as u64);
	let t13 = splat((t12) as u32);
	let t14 = splat(((t12) >> 32) as u32);
	let t15 = add_r(t13, t11);
	let t16 = clt_r(t15, t13);
	let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t14[r], Z, t16[r]));
	let t18 = cat_w(lo(t15), t17);
	let t19: u64 = 7u64;
	let t20 = splat((t19) as u32);
	let t21 = and_r(lo(t18), t20);
	let t22: [uint32x4_t; 8] = lo(x1i);
	let t23: u64 = (((arg0).wrapping_add((x1b) as usize)) as usize as u64);
	let t24 = splat((t23) as u32);
	let t25 = splat(((t23) >> 32) as u32);
	let t26 = add_r(t24, t22);
	let t27 = clt_r(t26, t24);
	let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t25[r], Z, t27[r]));
	let t29 = cat_w(lo(t26), t28);
	let t30 = clt_r(lo(t29), t21);
	let t31 = sub_r(lo(t29), t21);
	let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t29[(r + 8)], Z, t30[r]));
	let t33 = cat_w(t31, t32);
	x3 = t33;
	let t34: [uint32x4_t; 8] = lo(x3);
	let t35: [uint32x4_t; 8] = hi(x3);
	let t36 = addrs(t34, t35, live);
	let t37: [uint32x4_t; 8] = lo(x1i);
	let t38: u64 = (((x1b).wrapping_add((((arg0) as usize as u64)) as usize)) as usize as u64);
	let t39 = splat((t38) as u32);
	let t40 = splat(((t38) >> 32) as u32);
	let t41 = add_r(t39, t37);
	let t42 = clt_r(t41, t39);
	let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t40[r], Z, t42[r]));
	let t44 = cat_w(lo(t41), t43);
	let t45: u64 = 7u64;
	let t46 = splat((t45) as u32);
	let t47 = and_r(lo(t44), t46);
	let t48 = splat(8u32);
	let t49 = mul_r(t47, t48);
	x4 = t49;
	let mut t50 = [Z; 16];
	t50 = ldj_u64(|j| (t36[j] as *const u8) as *const u8);
	let t51: [uint32x4_t; 8] = lo(x4);
	let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t51[r], vdupq_n_u32(63)));
	let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t50[r], vnegq_s32(vreinterpretq_s32_u32(t52[r]))), vshlq_u32(t50[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t52[r])))));
	let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t50[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t52[r]))));
	let t55 = cat_w(t53, t54);
	x5 = t55;
	let t56 = [Z; 8];
	let t57 = cne_r(x4, t56);
	let t58 = splat((x2).wrapping_mul(8u32));
	let t59 = add_r(x4, t58);
	let t60 = splat(64u32);
	let t61 = cgt_r(t59, t60);
	let t62 = and_r(t57, t61);
	let mut t63 = [Z; 16];
	let t64 = and_r(live, t62);
	let t65 = bic_r(live, t62);
	{
		let t66: u64 = (1u64).wrapping_mul(8u64);
		let t67 = splat((t66) as u32);
		let t68 = splat(((t66) >> 32) as u32);
		let t69 = add_r(lo(x3), t67);
		let t70 = clt_r(t69, lo(x3));
		let t71 = adc_r(hi(x3), t68, t70);
		let t72 = cat_w(lo(t69), t71);
		let t73: [usize; 32] = core::array::from_fn(|j| t36[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let mut t74 = [Z; 16];
		t74 = ldj_u64(|j| (t73[j] as *const u8) as *const u8);
		let t75 = sub_r(t60, x4);
		let t76: [uint32x4_t; 8] = lo(t75);
		let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t76[r], vdupq_n_u32(63)));
		let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t74[r], vreinterpretq_s32_u32(t77[r])));
		let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t74[(r + 8)], vreinterpretq_s32_u32(t77[r])), vshlq_u32(t74[r], vsubq_s32(vreinterpretq_s32_u32(t77[r]), vdupq_n_s32(32)))));
		let t80 = cat_w(t78, t79);
		let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x5[r], t80[r]));
		let t82: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x5[(r + 8)], t80[(r + 8)]));
		let t83 = cat_w(t81, t82);
		t63 = bsl_w(t64, t83, t63);
	}
	{
		t63 = bsl_w(t65, x5, t63);
	}
	res = t63;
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
	let t0 = b28_r0al1s_p(l, lid0, live, arg0, ((((x1) as u64)) as usize as *const u8), x2, x3);
	x4 = t0;
	let t1: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t1 = x4;
	} else {
		let t2 = b29_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
		let t3: u64 = t2;
		let t4 = splat((t3) as u32);
		let t5 = splat(((t3) >> 32) as u32);
		let t6 = and_r(lo(x4), t4);
		let t7 = and_r(hi(x4), t5);
		let t8 = cat_w(t6, t7);
		t1 = t8;
	}
	res = t1;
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
	let mut t1237: bool = !(arg6).is_null();
	if t1237 {
		let mut t1238: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t1238 {
			t1238 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t1239: bool = t1238;
		if !t1239 {
			t1239 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t1237 = t1239;
	}
	if t1237 {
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
		let t1240: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
		let mut live = t1240;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			if (lid0 & 31u32) <= 0u32 { b0_r0r1r2r3r4sgu5_p(l, lid0, live, arg0, arg1, arg2, arg3, arg4, x5, lid0) } else { b0_r0r1r2r3r4sgi_p(l, lid0, live, arg0, arg1, arg2, arg3, arg4, x5, lid0) };
		}
	}
}
