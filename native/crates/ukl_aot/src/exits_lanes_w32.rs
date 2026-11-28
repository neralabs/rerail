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

/// `exits_lanes_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgis_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32, x8: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
    let a1: u32 = (x5.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 16];
	let mut x11 = [Z; 8];
	let mut x12 = [Z; 8];
	let mut x14 = [Z; 8];
	let mut x15: u32 = 0;
	let mut x16 = [Z; 8];
	let mut x13_0 = [Z; 8];
	let mut x13_4 = [Z; 8];
	let mut x13_8 = [Z; 8];
	let mut x13_12 = [Z; 8];
	let mut x13_16 = [Z; 8];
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
		let t17 = cat_w(lo(t15), lo(t16));
		x10 = t17;
		let t18 = b2_ssl_p(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u32, x10);
		x11 = t18;
		let t19 = b3_r3nl_p(l, lid0, live, arg3, gid0.wrapping_mul(16u32), 16u32, x10);
		x12 = t19;
		let t20 = splat(100u32);
		let t21 = mul_r(x11, t20);
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32)));
		let t23 = sub_r(x12, t22);
		let t24 = add_r(t21, t23);
		if ((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t25 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as usize);
			let t26 = (4u32) as usize;
			stj_u32(live, t24, |j| t25.add(j * t26) as *mut u8);
		} else {
			let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t28 = words8(t27);
			stj_u32(live, t24, |j| (arg4 as *mut u32).add(t28[j] as usize) as *mut u8);
		}
		let t29 = b4_l_p(l, lid0, live, x9);
		let t30 = iota(0u32);
		let t31 = ix_on(live, t30);
		let t32 = ld_u32((t29.as_ptr() as *const u8) as *const u8, t31, 20);
		x13_0 = t32;
		let t33 = ix_on(live, t30);
		let t34 = ld_u32((t29.as_ptr() as *const u8).wrapping_add(4) as *const u8, t33, 20);
		x13_4 = t34;
		let t35 = ix_on(live, t30);
		let t36 = ld_u32((t29.as_ptr() as *const u8).wrapping_add(8) as *const u8, t35, 20);
		x13_8 = t36;
		let t37 = ix_on(live, t30);
		let t38 = ld_u32((t29.as_ptr() as *const u8).wrapping_add(12) as *const u8, t37, 20);
		x13_12 = t38;
		let t39 = ix_on(live, t30);
		let t40 = ld_u32((t29.as_ptr() as *const u8).wrapping_add(16) as *const u8, t39, 20);
		x13_16 = t40;
		let t41 = sub_r(x13_4, x13_0);
		let t42 = splat(2u32);
		let t43 = mul_r(t42, t41);
		let t44 = add_r(x13_12, t43);
		let t45 = splat(16u32);
		let t46 = mul_r(t45, x13_8);
		let t47 = add_r(t44, t46);
		let t48 = splat(64u32);
		let t49 = mul_r(t48, x13_16);
		let t50 = add_r(t47, t49);
		if ((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t51 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as usize);
			let t52 = (4u32) as usize;
			stj_u32(live, t50, |j| t51.add(j * t52) as *mut u8);
		} else {
			let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t54 = words8(t53);
			stj_u32(live, t50, |j| (arg4 as *mut u32).add(t54[j] as usize) as *mut u8);
		}
		let t55 = iota(x7);
		let t56 = sub_r(t0, t55);
		x14 = t56;
		let t57 = b5_ssil_p(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u32, x7, x9);
		x15 = t57;
		let t58 = mul_r(t45, x14);
		let t59 = splat(10u32);
		let t60 = add_r(t58, t59);
		let t61 = b6_r3lil_p(l, lid0, live, arg3, t60, x7, x9);
		x15 = (x15).wrapping_add(t61);
		let t62 = splat(((-2i32) as u32));
		x16 = t62;
		let t63 = [Z; 8];
		let t64 = ceq_r(t55, t63);
		let t65 = and_r(live, t64);
		{
			let t66 = b7_o2ss_p(l, lid0, t65, arg2.wrapping_add((((((2u32).wrapping_mul(a1)).wrapping_mul(x8)) as u64)).wrapping_mul(4u64) as usize), a1, (((5u32).wrapping_mul(x8)).wrapping_add(3u32)).checked_rem(a1).unwrap_or(0));
			x16 = bsl_r(t65, t66, x16);
		}
		let t67 = splat(x15);
		let t68 = add_r(x16, t67);
		if ((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t69 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as usize);
			let t70 = (4u32) as usize;
			stj_u32(live, t68, |j| t69.add(j * t70) as *mut u8);
		} else {
			let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t72 = words8(t71);
			stj_u32(live, t68, |j| (arg4 as *mut u32).add(t72[j] as usize) as *mut u8);
		}
	}
}

/// `exits_lanes_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgis_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32, x8: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
    let a1: u32 = (x5.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 16];
	let mut x11 = [Z; 8];
	let mut x12 = [Z; 8];
	let mut x14 = [Z; 8];
	let mut x15: u32 = 0;
	let mut x16 = [Z; 8];
	let mut x13_0 = [Z; 8];
	let mut x13_4 = [Z; 8];
	let mut x13_8 = [Z; 8];
	let mut x13_12 = [Z; 8];
	let mut x13_16 = [Z; 8];
	let mut live = splat(u32::MAX);
	if ((gid0) as u64 + 31) < ((a0) as u64) {
		let t0 = (arg0 as *const u32).add((gid0) as usize);
		let t1: [uint32x4_t; 8] = [vld1q_u32(t0.add(0)), vld1q_u32(t0.add(4)), vld1q_u32(t0.add(8)), vld1q_u32(t0.add(12)), vld1q_u32(t0.add(16)), vld1q_u32(t0.add(20)), vld1q_u32(t0.add(24)), vld1q_u32(t0.add(28))];
		x9 = t1;
		let t2 = b1_r1sl_f(l, lid0, arg1, a1, x9);
		if ((gid0.wrapping_mul(4u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t3 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32)) as usize);
			let t4 = (4u32) as usize;
			stjf_u32(t2, |j| t3.add(j * t4) as *mut u8);
		} else {
			let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t6 = words8(t5);
			stjf_u32(t2, |j| (arg4 as *mut u32).add(t6[j] as usize) as *mut u8);
		}
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x9[r], vdupq_n_u32(977)));
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x9[r], vdupq_n_u32(977)));
		let t9 = cat_w(lo(t7), lo(t8));
		x10 = t9;
		let t10 = b2_ssl_f(l, lid0, ((0u64) as u64 as usize as *const u8), 0u32, x10);
		x11 = t10;
		let t11 = b3_r3nl_f(l, lid0, arg3, gid0.wrapping_mul(16u32), 16u32, x10);
		x12 = t11;
		let t12 = splat(100u32);
		let t13 = mul_r(x11, t12);
		let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32)));
		let t15 = sub_r(x12, t14);
		let t16 = add_r(t13, t15);
		if ((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t17 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as usize);
			let t18 = (4u32) as usize;
			stjf_u32(t16, |j| t17.add(j * t18) as *mut u8);
		} else {
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t20 = words8(t19);
			stjf_u32(t16, |j| (arg4 as *mut u32).add(t20[j] as usize) as *mut u8);
		}
		let t21 = b4_l_f(l, lid0, x9);
		let t22 = iota(0u32);
		let t23 = ld_u32((t21.as_ptr() as *const u8) as *const u8, t22, 20);
		x13_0 = t23;
		let t24 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(4) as *const u8, t22, 20);
		x13_4 = t24;
		let t25 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(8) as *const u8, t22, 20);
		x13_8 = t25;
		let t26 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(12) as *const u8, t22, 20);
		x13_12 = t26;
		let t27 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(16) as *const u8, t22, 20);
		x13_16 = t27;
		let t28 = sub_r(x13_4, x13_0);
		let t29 = splat(2u32);
		let t30 = mul_r(t29, t28);
		let t31 = add_r(x13_12, t30);
		let t32 = splat(16u32);
		let t33 = mul_r(t32, x13_8);
		let t34 = add_r(t31, t33);
		let t35 = splat(64u32);
		let t36 = mul_r(t35, x13_16);
		let t37 = add_r(t34, t36);
		if ((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t38 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as usize);
			let t39 = (4u32) as usize;
			stjf_u32(t37, |j| t38.add(j * t39) as *mut u8);
		} else {
			let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t41 = words8(t40);
			stjf_u32(t37, |j| (arg4 as *mut u32).add(t41[j] as usize) as *mut u8);
		}
		let t42 = iota(gid0);
		let t43 = iota(x7);
		let t44 = sub_r(t42, t43);
		x14 = t44;
		let t45 = b5_ssil_f(l, lid0, ((0u64) as u64 as usize as *const u8), 0u32, x7, x9);
		x15 = t45;
		let t46 = mul_r(t32, x14);
		let t47 = splat(10u32);
		let t48 = add_r(t46, t47);
		let t49 = b6_r3lil_f(l, lid0, arg3, t48, x7, x9);
		x15 = (x15).wrapping_add(t49);
		let t50 = splat(((-2i32) as u32));
		x16 = t50;
		if (((x7) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x7) as u64) || ((0u32) as u64) > ((x7) as u64 + 31))) {
		} else if false {
			let t51 = b7_o2ss_f(l, lid0, arg2.wrapping_add((((((2u32).wrapping_mul(a1)).wrapping_mul(x8)) as u64)).wrapping_mul(4u64) as usize), a1, (((5u32).wrapping_mul(x8)).wrapping_add(3u32)).checked_rem(a1).unwrap_or(0));
			x16 = t51;
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t52 = [Z; 8];
			let t53 = ceq_r(t43, t52);
			let t54 = and_r(live, t53);
			{
				let t55 = b7_o2ss_p(l, lid0, t54, arg2.wrapping_add((((((2u32).wrapping_mul(a1)).wrapping_mul(x8)) as u64)).wrapping_mul(4u64) as usize), a1, (((5u32).wrapping_mul(x8)).wrapping_add(3u32)).checked_rem(a1).unwrap_or(0));
				x16 = bsl_r(t54, t55, x16);
			}
		}
		let t56 = splat(x15);
		let t57 = add_r(x16, t56);
		if ((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
			let t58 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as usize);
			let t59 = (4u32) as usize;
			stjf_u32(t57, |j| t58.add(j * t59) as *mut u8);
		} else {
			let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t61 = words8(t60);
			stjf_u32(t57, |j| (arg4 as *mut u32).add(t61[j] as usize) as *mut u8);
		}
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && ((gid0) as u64) >= ((a0) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t62 = iota(gid0);
		let t63 = splat(a0);
		let t64 = cge_r(t62, t63);
		let t65 = and_r(live, t64);
		{
			live = bic_r(live, t65);
		}
		if any(&live) {
			let mut t66: [uint32x4_t; 8];
			if all(&live) {
				let t67 = (arg0 as *const u32).add((gid0) as usize);
				t66 = [vld1q_u32(t67.add(0)), vld1q_u32(t67.add(4)), vld1q_u32(t67.add(8)), vld1q_u32(t67.add(12)), vld1q_u32(t67.add(16)), vld1q_u32(t67.add(20)), vld1q_u32(t67.add(24)), vld1q_u32(t67.add(28))];
			} else {
				let t68 = ix_on(live, t62);
				let t69 = arg0 as *const u32;
				let mut t70 = [Z; 8];
				let t71 = words8(t68);
				t70 = ldj_u32(|j| t69.add(t71[j] as usize) as *const u8);
				t66 = t70;
			}
			x9 = t66;
			let t72 = b1_r1sl_p(l, lid0, live, arg1, a1, x9);
			if ((gid0.wrapping_mul(4u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
				let t73 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32)) as usize);
				let t74 = (4u32) as usize;
				stj_u32(live, t72, |j| t73.add(j * t74) as *mut u8);
			} else {
				let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
				let t76 = words8(t75);
				stj_u32(live, t72, |j| (arg4 as *mut u32).add(t76[j] as usize) as *mut u8);
			}
			let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x9[r], vdupq_n_u32(977)));
			let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x9[r], vdupq_n_u32(977)));
			let t79 = cat_w(lo(t77), lo(t78));
			x10 = t79;
			let t80 = b2_ssl_p(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u32, x10);
			x11 = t80;
			let t81 = b3_r3nl_p(l, lid0, live, arg3, gid0.wrapping_mul(16u32), 16u32, x10);
			x12 = t81;
			let t82 = splat(100u32);
			let t83 = mul_r(x11, t82);
			let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(16u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32)));
			let t85 = sub_r(x12, t84);
			let t86 = add_r(t83, t85);
			if ((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
				let t87 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(1u32)) as usize);
				let t88 = (4u32) as usize;
				stj_u32(live, t86, |j| t87.add(j * t88) as *mut u8);
			} else {
				let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
				let t90 = words8(t89);
				stj_u32(live, t86, |j| (arg4 as *mut u32).add(t90[j] as usize) as *mut u8);
			}
			let t91 = b4_l_p(l, lid0, live, x9);
			let t92 = iota(0u32);
			let t93 = ix_on(live, t92);
			let t94 = ld_u32((t91.as_ptr() as *const u8) as *const u8, t93, 20);
			x13_0 = t94;
			let t95 = ix_on(live, t92);
			let t96 = ld_u32((t91.as_ptr() as *const u8).wrapping_add(4) as *const u8, t95, 20);
			x13_4 = t96;
			let t97 = ix_on(live, t92);
			let t98 = ld_u32((t91.as_ptr() as *const u8).wrapping_add(8) as *const u8, t97, 20);
			x13_8 = t98;
			let t99 = ix_on(live, t92);
			let t100 = ld_u32((t91.as_ptr() as *const u8).wrapping_add(12) as *const u8, t99, 20);
			x13_12 = t100;
			let t101 = ix_on(live, t92);
			let t102 = ld_u32((t91.as_ptr() as *const u8).wrapping_add(16) as *const u8, t101, 20);
			x13_16 = t102;
			let t103 = sub_r(x13_4, x13_0);
			let t104 = splat(2u32);
			let t105 = mul_r(t104, t103);
			let t106 = add_r(x13_12, t105);
			let t107 = splat(16u32);
			let t108 = mul_r(t107, x13_8);
			let t109 = add_r(t106, t108);
			let t110 = splat(64u32);
			let t111 = mul_r(t110, x13_16);
			let t112 = add_r(t109, t111);
			if ((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
				let t113 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(2u32)) as usize);
				let t114 = (4u32) as usize;
				stj_u32(live, t112, |j| t113.add(j * t114) as *mut u8);
			} else {
				let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
				let t116 = words8(t115);
				stj_u32(live, t112, |j| (arg4 as *mut u32).add(t116[j] as usize) as *mut u8);
			}
			let t117 = iota(x7);
			let t118 = sub_r(t62, t117);
			x14 = t118;
			let t119 = b5_ssil_p(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u32, x7, x9);
			x15 = t119;
			let t120 = mul_r(t107, x14);
			let t121 = splat(10u32);
			let t122 = add_r(t120, t121);
			let t123 = b6_r3lil_p(l, lid0, live, arg3, t122, x7, x9);
			x15 = (x15).wrapping_add(t123);
			let t124 = splat(((-2i32) as u32));
			x16 = t124;
			let t125 = [Z; 8];
			let t126 = ceq_r(t117, t125);
			let t127 = and_r(live, t126);
			{
				let t128 = b7_o2ss_p(l, lid0, t127, arg2.wrapping_add((((((2u32).wrapping_mul(a1)).wrapping_mul(x8)) as u64)).wrapping_mul(4u64) as usize), a1, (((5u32).wrapping_mul(x8)).wrapping_add(3u32)).checked_rem(a1).unwrap_or(0));
				x16 = bsl_r(t127, t128, x16);
			}
			let t129 = splat(x15);
			let t130 = add_r(x16, t129);
			if ((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 {
				let t131 = (arg4 as *mut u32).add((gid0.wrapping_mul(4u32).wrapping_add(3u32)) as usize);
				let t132 = (4u32) as usize;
				stj_u32(live, t130, |j| t131.add(j * t132) as *mut u8);
			} else {
				let t133: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(gid0.wrapping_mul(4u32).wrapping_add(3u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
				let t134 = words8(t133);
				stj_u32(live, t130, |j| (arg4 as *mut u32).add(t134[j] as usize) as *mut u8);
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
		let t2: u64 = 128u64;
		let t3 = splat((t2) as u32);
		let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x2[r], x2[(r + 8)], t3[r], Z));
		let t5 = mvn_r(t4);
		t1 = and_r(t1, t5);
		if !(any(&t1)) { break; }
		if ((x0) != (((0u64) as u64 as usize as *const u8))) {
			let t6: u64 = 128u64;
			let t7 = splat((t6) as u32);
			let t8 = orr_r(lo(x2), t7);
			let t9 = cat_w(t8, hi(x2));
			let t10: [uint32x4_t; 8] = lo(t9);
			let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255)));
			let t12 = words8(x1_w);
			stj_u8(t1, t11, |j| (x0 as *mut u8).add(t12[j] as usize * 1));
		}
		let t13 = x1_w;
		x1_w = sub_r(x1_w, t1);
		let t14 = and_r(t1, live);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x2[r]), vshlq_n_u32::<25>(x2[(r + 8)])));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x2[(r + 8)]));
		let t17 = cat_w(t15, t16);
		x2 = bsl_w(t14, t17, x2);
	}
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t18: [uint32x4_t; 8] = lo(x2);
		let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t18[r], vdupq_n_u32(255)));
		let t20 = words8(x1_w);
		stj_u8(live, t19, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
	}
	let t21 = splat(1u32);
	let t22 = add_r(x1_w, t21);
	res = t22;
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
		let t2: u64 = 128u64;
		let t3 = splat((t2) as u32);
		let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x2[r], x2[(r + 8)], t3[r], Z));
		let t5 = mvn_r(t4);
		t1 = and_r(t1, t5);
		if !(any(&t1)) { break; }
		if ((x0) != (((0u64) as u64 as usize as *const u8))) {
			let t6: u64 = 128u64;
			let t7 = splat((t6) as u32);
			let t8 = orr_r(lo(x2), t7);
			let t9 = cat_w(t8, hi(x2));
			let t10: [uint32x4_t; 8] = lo(t9);
			let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255)));
			let t12 = words8(x1_w);
			stj_u8(t1, t11, |j| (x0 as *mut u8).add(t12[j] as usize * 1));
		}
		let t13 = x1_w;
		x1_w = sub_r(x1_w, t1);
		let t14 = and_r(t1, live);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x2[r]), vshlq_n_u32::<25>(x2[(r + 8)])));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x2[(r + 8)]));
		let t17 = cat_w(t15, t16);
		x2 = bsl_w(t14, t17, x2);
	}
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t18: [uint32x4_t; 8] = lo(x2);
		let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t18[r], vdupq_n_u32(255)));
		let t20 = words8(x1_w);
		stjf_u8(t19, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
	}
	let t21 = splat(1u32);
	let t22 = add_r(x1_w, t21);
	res = t22;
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
		let t2: u64 = 128u64;
		let t3 = splat((t2) as u32);
		let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x2[r], x2[(r + 8)], t3[r], Z));
		let t5 = mvn_r(t4);
		t1 = and_r(t1, t5);
		if !(any(&t1)) { break; }
		if ((arg3) != (((0u64) as u64 as usize as *const u8))) {
			let t6: u64 = 128u64;
			let t7 = splat((t6) as u32);
			let t8 = orr_r(lo(x2), t7);
			let t9 = cat_w(t8, hi(x2));
			let t10: [uint32x4_t; 8] = lo(t9);
			let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255)));
			let t12 = words8(x1_w);
			stj_u8(t1, t11, |j| (arg3 as *mut u8).add(t12[j] as usize * 1));
		}
		let t13 = x1_w;
		x1_w = sub_r(x1_w, t1);
		let t14 = and_r(t1, live);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x2[r]), vshlq_n_u32::<25>(x2[(r + 8)])));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x2[(r + 8)]));
		let t17 = cat_w(t15, t16);
		x2 = bsl_w(t14, t17, x2);
	}
	if ((arg3) != (((0u64) as u64 as usize as *const u8))) {
		let t18: [uint32x4_t; 8] = lo(x2);
		let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t18[r], vdupq_n_u32(255)));
		let t20 = words8(x1_w);
		stj_u8(live, t19, |j| (arg3 as *mut u8).add(t20[j] as usize * 1));
	}
	let t21 = splat(1u32);
	let t22 = add_r(x1_w, t21);
	res = t22;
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
		let t2: u64 = 128u64;
		let t3 = splat((t2) as u32);
		let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x2[r], x2[(r + 8)], t3[r], Z));
		let t5 = mvn_r(t4);
		t1 = and_r(t1, t5);
		if !(any(&t1)) { break; }
		if ((arg3) != (((0u64) as u64 as usize as *const u8))) {
			let t6: u64 = 128u64;
			let t7 = splat((t6) as u32);
			let t8 = orr_r(lo(x2), t7);
			let t9 = cat_w(t8, hi(x2));
			let t10: [uint32x4_t; 8] = lo(t9);
			let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255)));
			let t12 = words8(x1_w);
			stj_u8(t1, t11, |j| (arg3 as *mut u8).add(t12[j] as usize * 1));
		}
		let t13 = x1_w;
		x1_w = sub_r(x1_w, t1);
		let t14 = and_r(t1, live);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x2[r]), vshlq_n_u32::<25>(x2[(r + 8)])));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x2[(r + 8)]));
		let t17 = cat_w(t15, t16);
		x2 = bsl_w(t14, t17, x2);
	}
	if ((arg3) != (((0u64) as u64 as usize as *const u8))) {
		let t18: [uint32x4_t; 8] = lo(x2);
		let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t18[r], vdupq_n_u32(255)));
		let t20 = words8(x1_w);
		stjf_u8(t19, |j| (arg3 as *mut u8).add(t20[j] as usize * 1));
	}
	let t21 = splat(1u32);
	let t22 = add_r(x1_w, t21);
	res = t22;
	return res;
}

/// `item`.
#[inline(always)]
unsafe fn b4_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [[u8; 20]; 32] {
	let mut x1_0 = [Z; 8];
	let mut x1_4 = [Z; 8];
	let mut x1_8 = [Z; 8];
	let mut x1_12 = [Z; 8];
	let mut x1_16 = [Z; 8];
	let mut live = k;
	let mut res: [[u8; 20]; 32] = [[0u8; 20]; 32];
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	x1_12 = t0;
	x1_16 = x0;
	let t1 = splat(3u32);
	let mut t2x = [0u32; 32];
	let mut t2y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), x0[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..32 { t2x[j] = (t2x[j] as u32).checked_rem(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: [uint32x4_t; 8] = [vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4)), vld1q_u32(t2x.as_ptr().add(8)), vld1q_u32(t2x.as_ptr().add(12)), vld1q_u32(t2x.as_ptr().add(16)), vld1q_u32(t2x.as_ptr().add(20)), vld1q_u32(t2x.as_ptr().add(24)), vld1q_u32(t2x.as_ptr().add(28))];
	let t4 = [Z; 8];
	let t5 = ceq_r(t3, t4);
	let t6 = and_r(live, t5);
	if any(&t6) {
		x1_12 = bsl_r(t6, t4, x1_12);
		let t7 = b8_ss_p(l, lid0, t6, 0u32, 0u32);
		let t8 = splat((t7.as_ptr() as *const u32).read_unaligned());
		x1_0 = bsl_r(t6, t8, x1_0);
		let t9 = splat((t7.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
		x1_4 = bsl_r(t6, t9, x1_4);
		let t10 = splat((t7.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
		x1_8 = bsl_r(t6, t10, x1_8);
		let mut t11 = [[0u8; 20]; 32];
		let t12 = words8(x1_0);
		let t13 = words8(x1_4);
		let t14 = words8(x1_8);
		let t15 = words8(x1_12);
		let t16 = words8(x1_16);
		for j in 0..32 { (t11[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t12[j]); (t11[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t13[j]); (t11[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t14[j]); (t11[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t15[j]); (t11[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t16[j]); }
		let t17 = words8(t6);
		for j in 0..32 { if t17[j] != 0 { res[j] = (((t11.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(20)) as *const [u8; 20]).read_unaligned(); } }
		live = bic_r(live, t6);
	}
	if any(&live) {
		let t18 = splat(5u32);
		let t19 = add_r(x0, t18);
		let t20 = b9_ll_p(l, lid0, live, x0, t19);
		let t21 = iota(0u32);
		let t22 = ix_on(live, t21);
		let t23 = ld_u32((t20.as_ptr() as *const u8) as *const u8, t22, 12);
		x1_0 = t23;
		let t24 = ix_on(live, t21);
		let t25 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(4) as *const u8, t24, 12);
		x1_4 = t25;
		let t26 = ix_on(live, t21);
		let t27 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(8) as *const u8, t26, 12);
		x1_8 = t27;
		let mut t28 = [[0u8; 20]; 32];
		let t29 = words8(x1_0);
		let t30 = words8(x1_4);
		let t31 = words8(x1_8);
		let t32 = words8(x1_12);
		let t33 = words8(x1_16);
		for j in 0..32 { (t28[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t29[j]); (t28[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t30[j]); (t28[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t31[j]); (t28[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t32[j]); (t28[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t33[j]); }
		let t34 = words8(live);
		for j in 0..32 { if t34[j] != 0 { res[j] = (((t28.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(20)) as *const [u8; 20]).read_unaligned(); } }
		live = bic_r(live, live);
	}
	res
}

/// `item`.
#[inline(always)]
unsafe fn b4_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8]) -> [[u8; 20]; 32] {
	let mut x1_0 = [Z; 8];
	let mut x1_4 = [Z; 8];
	let mut x1_8 = [Z; 8];
	let mut x1_12 = [Z; 8];
	let mut x1_16 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 20]; 32] = [[0u8; 20]; 32];
	let t0 = splat(1u32);
	x1_12 = t0;
	x1_16 = x0;
	let t1 = splat(3u32);
	let mut t2x = [0u32; 32];
	let mut t2y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), x0[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..32 { t2x[j] = (t2x[j] as u32).checked_rem(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: [uint32x4_t; 8] = [vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4)), vld1q_u32(t2x.as_ptr().add(8)), vld1q_u32(t2x.as_ptr().add(12)), vld1q_u32(t2x.as_ptr().add(16)), vld1q_u32(t2x.as_ptr().add(20)), vld1q_u32(t2x.as_ptr().add(24)), vld1q_u32(t2x.as_ptr().add(28))];
	let t4 = [Z; 8];
	let t5 = ceq_r(t3, t4);
	if any(&t5) {
		x1_12 = bsl_r(t5, t4, x1_12);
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
		let t22 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t21, 12);
		x1_0 = t22;
		let t23 = ix_on(live, t20);
		let t24 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(4) as *const u8, t23, 12);
		x1_4 = t24;
		let t25 = ix_on(live, t20);
		let t26 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(8) as *const u8, t25, 12);
		x1_8 = t26;
		let mut t27 = [[0u8; 20]; 32];
		let t28 = words8(x1_0);
		let t29 = words8(x1_4);
		let t30 = words8(x1_8);
		let t31 = words8(x1_12);
		let t32 = words8(x1_16);
		for j in 0..32 { (t27[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t28[j]); (t27[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t29[j]); (t27[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t30[j]); (t27[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t31[j]); (t27[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t32[j]); }
		let t33 = words8(live);
		for j in 0..32 { if t33[j] != 0 { res[j] = (((t27.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(20)) as *const [u8; 20]).read_unaligned(); } }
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
unsafe fn b7_o2ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg2_x0: *const u8, x1: u32, x2: u32) -> [uint32x4_t; 8] {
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
		if (((arg2_x0.wrapping_add(((((2u32).wrapping_mul(x3)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (x2)) {
			t2 = orr_r(t2, t0);
		}
		let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r]));
		if any(&t3) {
			if (((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
				let t4 = splat(((-1i32) as u32));
				res = bsl_r(t0, t4, res);
				live = bic_r(live, t0);
			}
			let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r]));
			if any(&t5) {
				if any(&t0) { (arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_sub(1u32)); }
				let t6 = splat((((((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as i32)) as u32));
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
unsafe fn b7_o2ss_f(l: &Launch, lid0: u32, arg2_x0: *const u8, x1: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	x3 = 0u32;
	loop {
		// Full rounds: every lane goes on.
		if !(((x3) < (x1))) { break; }
		't0: {
			if (((arg2_x0.wrapping_add(((((2u32).wrapping_mul(x3)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (x2)) {
				break 't0;
			}
			if (((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
				let t1 = splat(((-1i32) as u32));
				res = t1;
				return res;
			}
			(arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_sub(1u32));
			let t2 = splat((((((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as i32)) as u32));
			res = t2;
			return res;
		}
		let t3 = x3;
		x3 = (x3).wrapping_add(1u32);
	}
	let mut t4 = live;
	loop {
		// Lanes part: each its own rounds.
		let t5 = splat(if ((x3) < (x1)) { u32::MAX } else { 0 });
		t4 = and_r(t4, t5);
		if !(any(&t4)) { break; }
		let mut t6 = [Z; 8];
		if (((arg2_x0.wrapping_add(((((2u32).wrapping_mul(x3)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (x2)) {
			t6 = orr_r(t6, t4);
		}
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t4[r], live[r]), t6[r]));
		if any(&t7) {
			if (((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
				let t8 = splat(((-1i32) as u32));
				res = bsl_r(t4, t8, res);
				live = bic_r(live, t4);
			}
			let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t4[r], live[r]), t6[r]));
			if any(&t9) {
				if any(&t4) { (arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_sub(1u32)); }
				let t10 = splat((((((arg2_x0.wrapping_add((((((2u32).wrapping_mul(x3)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as i32)) as u32));
				res = bsl_r(t4, t10, res);
				live = bic_r(live, t4);
			}
		}
		let t11 = and_r(t4, live);
		let t12 = x3;
		x3 = (x3).wrapping_add(1u32);
		t4 = and_r(t4, live);
	}
	if any(&live) {
		let t13 = splat(((-1i32) as u32));
		res = bsl_r(live, t13, res);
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
	let mut x2_0 = [Z; 8];
	let mut x2_4 = [Z; 8];
	let mut x2_8: u32 = 0;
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
	let mut t502: bool = !(arg6).is_null();
	if t502 {
		let mut t503: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t503 {
			t503 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t504: bool = t503;
		if !t504 {
			t504 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t502 = t504;
	}
	if t502 {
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
		let t505: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
		let mut live = t505;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2r3r4sgis_p(l, lid0, live, arg0, arg1, arg2, arg3, arg4, x5, lid0, l.group[0]);
		}
	}
}
