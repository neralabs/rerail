//! `consolidate_stats` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-delta-device the_cpu_programs_rust` writes it again.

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

/// `consolidate_stats_inner`.
#[inline]
unsafe fn b0_r0r1r2sr4r5r8o8sis_f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [Z; 8];
	let mut x12: u32 = 0;
	let mut x13 = [Z; 8];
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	let t1 = b1_r5ssp7_f(l, lid0, arg5, x3, x8, &mut x11);
	x12 = t1;
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t2 = splat(x8);
	let t3 = sub_r(t2, x11);
	x13 = t3;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t5 = cge_r(x13, t4);
		let t6 = mvn_r(t5);
		let mut t7: [uint32x4_t; 8] = t5;
		if any(&t6) {
			let t8 = b2_r5_p(l, lid0, t6, arg5);
			let t9 = splat(if t8 { u32::MAX } else { 0 });
			t7 = bsl_r(t6, t9, t7);
		}
		let mut t10 = [Z; 8];
		let t11 = mvn_r(t7);
		{
			let t12 = splat(1u32);
			t10 = bsl_r(t7, t12, t10);
		}
		{
			t10 = bsl_r(t11, t0, t10);
		}
		(arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t10[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t13 = iota(x9);
		let t14 = ceq_r(t13, t0);
		let t15 = and_r(live, t14);
		{
			let t16 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = cge_r(x13, t16);
			let t18 = bic_r(t15, t17);
			let mut t19: [uint32x4_t; 8] = t17;
			if any(&t18) {
				let t20 = b2_r5_p(l, lid0, t18, arg5);
				let t21 = splat(if t20 { u32::MAX } else { 0 });
				t19 = bsl_r(t18, t21, t19);
			}
			let mut t22 = [Z; 8];
			let t23 = and_r(t15, t19);
			let t24 = bic_r(t15, t19);
			{
				let t25 = splat(1u32);
				t22 = bsl_r(t23, t25, t22);
			}
			{
				t22 = bsl_r(t24, t0, t22);
			}
			let t26 = bits(&t15);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t22)[j]);
			}
		}
	}
	b3__f(l, lid0);
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	b3__f(l, lid0);
	if x14 {
		return;
	}
	let t27 = b4_r0r1r2s_f(l, lid0, arg0, arg1, arg2, ((1i32) != 0));
	let t28 = b6_r0s_f(l, lid0, arg0, (arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t29 = b5_ss_f(l, lid0, t28, (t27.as_ptr().wrapping_add(36u64 as usize) as *const u32).read_unaligned());
	let t30 = b6_r0s_f(l, lid0, arg0, (arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = t30;
	let t31 = b6_r0s_f(l, lid0, arg0, (arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = b8_s_f(l, lid0, t27.as_ptr());
	let t33 = iota(0u32);
	let t34 = ld_u32((t32.as_ptr() as *const u8) as *const u8, t33, 184);
	let t35 = b9_s_f(l, lid0, t29.as_ptr());
	let t36 = splat(t35);
	let t37 = mul_r(t34, t36);
	let t38 = b7_ssl_f(l, lid0, t31, (t27.as_ptr().wrapping_add(36u64 as usize) as *const u32).read_unaligned(), t37);
	let t39 = b12_s_f(l, lid0, t27.as_ptr());
	let t40 = b11_ss_f(l, lid0, x17, t39);
	b10_sai40ai36liso8_f(l, lid0, x17, (t38.as_ptr() as *const u8), 0u32, (t40.as_ptr() as *const u8), 0u32, x13, x9, x10, arg8_x7);
}

/// `delta_instance`.
#[inline(always)]
unsafe fn b1_r5ssp7_f(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32, x3: &mut [uint32x4_t; 8]) -> u32 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b13_r5s_f(l, lid0, arg5, x1);
	x4 = t0.wrapping_add((3u64).wrapping_mul(4u64) as usize);
	if ((x2) >= ((x4.wrapping_add((((a0) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
		res = 4294967295u32;
		return res;
	}
	x5 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !((((x4.wrapping_add(((((x5).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) <= (x2))) { break; }
		let t1 = x5;
		x5 = (x5).wrapping_add(1u32);
	}
	let t2 = splat((x4.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = t2;
	res = x5;
	return res;
}

/// `delta_stopped`.
#[inline(always)]
unsafe fn b2_r5_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (((arg5.wrapping_add((90u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	if !t0 {
		t0 = (((arg5.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	}
	res = t0;
	return res;
}

/// `ukl_tg_barrier`.
#[inline(always)]
unsafe fn b3__f(l: &Launch, lid0: u32) {
	let mut live = splat(u32::MAX);
}

/// `src_of`.
#[inline(always)]
unsafe fn b4_r0r1r2s_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: bool) -> [u8; 40] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x4_8: *const u8 = core::ptr::null();
	let mut x5_8: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [u8; 40] = [0u8; 40];
	x4_0 = arg0;
	if x3 {
		let t0 = b6_r0s_f(l, lid0, arg0, (arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_8 = t0;
		x4_16 = x4_8.wrapping_add(344u64 as usize);
		x4_32 = (arg2 as *const u32).read_unaligned();
		let t1 = b14_s_f(l, lid0, x4_8);
		x4_36 = t1;
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t2 = [0u8; 40];
		(t2.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0);
		(t2.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8);
		(t2.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
		(t2.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
		(t2.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
		(t2.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
		(t2.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
		res = (t2.as_ptr() as *const [u8; 40]).read_unaligned();
		return res;
	}
	x5_0 = (arg2 as *const u32).read_unaligned();
	x5_4 = (arg2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = ((0u64) as u64 as usize as *const u8);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t3 = b6_r0s_f(l, lid0, arg0, x5_0);
	x4_16 = t3.wrapping_add(424u64 as usize);
	x4_36 = 0u32;
	x6 = x5_0;
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (x5_4))) { break; }
		let t4 = b15_r0s_f(l, lid0, arg0, x6);
		let t5 = b16_s_f(l, lid0, t4.as_ptr());
		x4_36 = (x4_36).wrapping_add((((t4.as_ptr().wrapping_add(36u64 as usize) as *const u32).read_unaligned()).wrapping_sub((t4.as_ptr().wrapping_add(32u64 as usize) as *const u32).read_unaligned())).wrapping_add(t5));
		x6 = (t4.as_ptr().wrapping_add(40u64 as usize) as *const u32).read_unaligned();
		let t6 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	let mut t7 = [0u8; 40];
	(t7.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0);
	(t7.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8);
	(t7.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
	(t7.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
	(t7.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
	(t7.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
	(t7.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
	res = (t7.as_ptr() as *const [u8; 40]).read_unaligned();
	return res;
}

/// `work_of`.
#[inline(always)]
unsafe fn b5_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x3: u32 = 0;
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let mut x2_48: u32 = 0;
	let mut x2_52: u32 = 0;
	let mut x2_56: u32 = 0;
	let mut x2_60: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [u8; 64] = [0u8; 64];
	let t0 = b17_s_f(l, lid0, 552u32);
	x2_0 = x0.wrapping_add(((t0) as u64) as usize);
	x2_8 = x1;
	x2_12 = (((x1).wrapping_add(64u32)).wrapping_sub(1u32)).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	let t1 = b17_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t1;
	x2_20 = x3;
	let t2 = b17_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t2;
	x2_24 = x3;
	let t3 = b17_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t3;
	x2_28 = x3;
	let t4 = b17_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul((x2_12).wrapping_add(1u32))));
	x3 = t4;
	x2_32 = x3;
	let t5 = b17_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul((x2_12).wrapping_add(1u32))));
	x3 = t5;
	x2_36 = x3;
	let t6 = b17_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t6;
	x2_40 = x3;
	let t7 = b17_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t7;
	x2_44 = x3;
	let t8 = b17_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t8;
	x2_48 = x3;
	let t9 = b17_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul((x1).wrapping_add(1u32))));
	x3 = t9;
	x2_52 = x3;
	let t10 = b17_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t10;
	x2_56 = x3;
	let mut t11 = [0u8; 64];
	(t11.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t11.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t11.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t11.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t11.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t11.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t11.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t11.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t11.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t11.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t11.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	(t11.as_mut_ptr().add(48) as *mut u32).write_unaligned(x2_48);
	(t11.as_mut_ptr().add(52) as *mut u32).write_unaligned(x2_52);
	(t11.as_mut_ptr().add(56) as *mut u32).write_unaligned(x2_56);
	(t11.as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60);
	res = (t11.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b6_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	let t0 = b18_r0s_f(l, lid0, arg0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `sw_of`.
#[inline(always)]
unsafe fn b7_ssl_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: [uint32x4_t; 8]) -> [[u8; 40]; 32] {
	let mut x4 = [Z; 8];
	let mut x5: u32 = 0;
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_8 = [Z; 8];
	let mut x3_12 = [Z; 8];
	let mut x3_16 = [Z; 8];
	let mut x3_20 = [Z; 8];
	let mut x3_24 = [Z; 8];
	let mut x3_28 = [Z; 8];
	let mut x3_32 = [Z; 8];
	let mut x3_36: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	x3_0 = x0;
	let t0 = b17_s_f(l, lid0, 320u32);
	let t1 = splat((t0).wrapping_add(4194304u32));
	x4 = t1;
	x5 = (((x1).wrapping_add(64u32)).wrapping_sub(1u32)).checked_div(64u32).unwrap_or(0);
	x3_8 = x4;
	let t2 = splat((8u32).wrapping_mul(x1));
	let t3 = add_r(x4, t2);
	let t4 = b17_l_f(l, lid0, t3);
	x4 = t4;
	x3_12 = x4;
	let t5 = splat((8u32).wrapping_mul((x5).wrapping_add(1u32)));
	let t6 = add_r(x4, t5);
	let t7 = b17_l_f(l, lid0, t6);
	x4 = t7;
	x3_16 = x4;
	let t8 = b19_s_f(l, lid0, x1);
	let t9 = splat((16u32).wrapping_mul(t8));
	let t10 = add_r(x4, t9);
	let t11 = b17_l_f(l, lid0, t10);
	x4 = t11;
	x3_20 = x4;
	let t12 = splat(8u32);
	let t13 = mul_r(t12, x2);
	let t14 = add_r(x4, t13);
	let t15 = b17_l_f(l, lid0, t14);
	x4 = t15;
	x3_24 = x4;
	let t16 = splat(4u32);
	let t17 = mul_r(t16, x2);
	let t18 = add_r(x4, t17);
	let t19 = b17_l_f(l, lid0, t18);
	x4 = t19;
	x3_28 = x4;
	let t20 = mul_r(t16, x2);
	let t21 = add_r(x4, t20);
	let t22 = b17_l_f(l, lid0, t21);
	x4 = t22;
	x3_32 = x4;
	let mut t23 = [[0u8; 40]; 32];
	let t24 = words8(x3_8);
	let t25 = words8(x3_12);
	let t26 = words8(x3_16);
	let t27 = words8(x3_20);
	let t28 = words8(x3_24);
	let t29 = words8(x3_28);
	let t30 = words8(x3_32);
	for j in 0..32 { (t23[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0); (t23[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t24[j]); (t23[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t25[j]); (t23[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t26[j]); (t23[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t27[j]); (t23[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t28[j]); (t23[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t29[j]); (t23[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t30[j]); (t23[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x3_36); }
	for j in 0..32 { { res[j] = (((t23.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `keys_of`.
#[inline(always)]
unsafe fn b8_s_f(l: &Launch, lid0: u32, x0: *const u8) -> [[u8; 184]; 32] {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut x1 = [[0u8; 184]; 32];
	let mut x2: u32 = 0;
	let mut x3 = [Z; 8];
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 184]; 32] = [[0u8; 184]; 32];
	let t0 = [Z; 8];
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stjf_u32(t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 184));
	let t3 = b12_s_f(l, lid0, x0);
	x2 = t3;
	let t4 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
	x3 = t4;
	x4 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x4) < ((a0.wrapping_add(24u64 as usize) as *const u32).read_unaligned()))) { break; }
		let t5 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t1, 184);
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t8 = cat_w(lo(t6), lo(t7));
		let t9: u64 = ((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64);
		let t10 = splat((t9) as u32);
		let t11 = splat(((t9) >> 32) as u32);
		let t12 = add_r(t10, lo(t8));
		let t13 = clt_r(t12, t10);
		let t14 = adc_r(t11, hi(t8), t13);
		let t15 = cat_w(lo(t12), t14);
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t5[r]));
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t5[r]));
		let t18 = cat_w(t16, t17);
		let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t15[r], t18[r]));
		let t20 = clt_r(t19, lo(t15));
		let t21 = adc_r(hi(t15), hi(t18), t20);
		let t22 = cat_w(lo(t19), t21);
		let t23 = b20_ssl_f(l, lid0, a0, x4, t22);
		x5 = t23;
		let t24 = splat(if ((x5) == (x2)) { u32::MAX } else { 0 });
		x6 = t24;
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x7) < (x5)) { u32::MAX } else { 0 }), x6[r]));
			if !(any(&t25)) { break; }
			let t26 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t1, 184);
			let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t29 = cat_w(lo(t27), lo(t28));
			let t30: u64 = ((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64);
			let t31 = splat((t30) as u32);
			let t32 = splat(((t30) >> 32) as u32);
			let t33 = add_r(t31, lo(t29));
			let t34 = clt_r(t33, t31);
			let t35 = adc_r(t32, hi(t29), t34);
			let t36 = cat_w(lo(t33), t35);
			let t37: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t26[r]));
			let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t26[r]));
			let t39 = cat_w(t37, t38);
			let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t36[r], t39[r]));
			let t41 = clt_r(t40, lo(t36));
			let t42 = adc_r(hi(t36), hi(t39), t41);
			let t43 = cat_w(lo(t40), t42);
			let t44: u64 = (((x7) as u64)).wrapping_mul(4u64);
			let t45 = splat((t44) as u32);
			let t46 = splat(((t44) >> 32) as u32);
			let t47 = add_r(lo(t43), t45);
			let t48 = clt_r(t47, lo(t43));
			let t49 = adc_r(hi(t43), t46, t48);
			let t50 = cat_w(lo(t47), t49);
			let t51: [uint32x4_t; 8] = lo(t50);
			let t52: [uint32x4_t; 8] = hi(t50);
			let t53 = addrs(t51, t52, splat(u32::MAX));
			let mut t54 = [Z; 8];
			t54 = ldj_u32(|j| (t53[j] as *const u8) as *const u8);
			let t55 = splat(x7);
			let t56 = ceq_r(t54, t55);
			x6 = t56;
			let t57 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		let t58 = orr_r(x3, x6);
		x3 = t58;
		let t59 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t1, 184);
		let t60 = t59;
		let t61 = splat(1u32);
		let t62 = add_r(t59, t61);
		let t63 = words8(t1);
		stjf_u32(t62, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t63[j] as usize * 184));
		let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t65: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t66 = cat_w(lo(t64), lo(t65));
		let t67: u64 = ((((x1.as_mut_ptr() as *const u8)).wrapping_add((4u64) as usize)) as usize as u64);
		let t68 = splat((t67) as u32);
		let t69 = splat(((t67) >> 32) as u32);
		let t70 = add_r(t68, lo(t66));
		let t71 = clt_r(t70, t68);
		let t72 = adc_r(t69, hi(t66), t71);
		let t73 = cat_w(lo(t70), t72);
		let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t60[r]));
		let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t60[r]));
		let t76 = cat_w(t74, t75);
		let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t73[r], t76[r]));
		let t78 = clt_r(t77, lo(t73));
		let t79 = adc_r(hi(t73), hi(t76), t78);
		let t80 = cat_w(lo(t77), t79);
		let t81 = words16(t80);
		for j in 0..32 { { ((((t81[32 + j] as u64) << 32 | t81[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(x5); } }
		let t82 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t83 = mvn_r(x3);
	let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x2) <= (8u32)) { u32::MAX } else { 0 }), t83[r]));
	if any(&t84) {
		x8 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x8) < (x2))) { break; }
			let t85 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t1, 184);
			let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t88 = cat_w(lo(t86), lo(t87));
			let t89: u64 = ((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64);
			let t90 = splat((t89) as u32);
			let t91 = splat(((t89) >> 32) as u32);
			let t92 = add_r(t90, lo(t88));
			let t93 = clt_r(t92, t90);
			let t94 = adc_r(t91, hi(t88), t93);
			let t95 = cat_w(lo(t92), t94);
			let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t85[r]));
			let t97: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t85[r]));
			let t98 = cat_w(t96, t97);
			let t99: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t95[r], t98[r]));
			let t100 = clt_r(t99, lo(t95));
			let t101 = adc_r(hi(t95), hi(t98), t100);
			let t102 = cat_w(lo(t99), t101);
			let t103: u64 = (((x8) as u64)).wrapping_mul(4u64);
			let t104 = splat((t103) as u32);
			let t105 = splat(((t103) >> 32) as u32);
			let t106 = add_r(lo(t102), t104);
			let t107 = clt_r(t106, lo(t102));
			let t108 = adc_r(hi(t102), t105, t107);
			let t109 = cat_w(lo(t106), t108);
			let t110 = words16(t109);
			for j in 0..32 { { ((((t110[32 + j] as u64) << 32 | t110[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(x8); } }
			let t111 = x8;
			x8 = (x8).wrapping_add(1u32);
		}
		let t112 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t1, 184);
		let t113 = t112;
		let t114 = splat(1u32);
		let t115 = add_r(t112, t114);
		let t116 = words8(t1);
		stjf_u32(t115, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t116[j] as usize * 184));
		let t117: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t118: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t119 = cat_w(lo(t117), lo(t118));
		let t120: u64 = ((((x1.as_mut_ptr() as *const u8)).wrapping_add((4u64) as usize)) as usize as u64);
		let t121 = splat((t120) as u32);
		let t122 = splat(((t120) >> 32) as u32);
		let t123 = add_r(t121, lo(t119));
		let t124 = clt_r(t123, t121);
		let t125 = adc_r(t122, hi(t119), t124);
		let t126 = cat_w(lo(t123), t125);
		let t127: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t113[r]));
		let t128: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t113[r]));
		let t129 = cat_w(t127, t128);
		let t130: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t126[r], t129[r]));
		let t131 = clt_r(t130, lo(t126));
		let t132 = adc_r(hi(t126), hi(t129), t131);
		let t133 = cat_w(lo(t130), t132);
		let t134 = words16(t133);
		for j in 0..32 { { ((((t134[32 + j] as u64) << 32 | t134[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(x2); } }
	}
	for j in 0..32 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `n_add`.
#[inline(always)]
unsafe fn b9_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (a0.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `phase_stats`.
#[inline(always)]
unsafe fn b10_sai40ai36liso8_f(l: &Launch, lid0: u32, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x7: u32 = 0;
	let mut x8 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 8];
	let mut x11 = [Z; 8];
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 16];
	let mut x14 = [Z; 16];
	let mut x15 = [Z; 8];
	let mut x16 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = 0u32;
	x8 = x3;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = iota(x2i);
		let t1 = ld_u32(((x2b).wrapping_add((12u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t0, 36);
		let t2 = ld_u32(((x2b).wrapping_add((24u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t0, 36);
		let t3 = mul_r(t1, t2);
		let t4 = cge_r(x8, t3);
		if !(any(&t4)) { break; }
		let t5 = ld_u32(((x2b).wrapping_add((12u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t0, 36);
		let t6 = ld_u32(((x2b).wrapping_add((24u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t0, 36);
		let t7 = mul_r(t5, t6);
		let t8 = sub_r(x8, t7);
		x8 = t8;
		let t9 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	let t10 = iota(x2i);
	let t11 = ld_u32(((x2b).wrapping_add((24u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t10, 36);
	let mut t12x = [0u32; 32];
	let mut t12y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t12x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t12y.as_mut_ptr().add(4 * r), t11[r]); }
	for j in 0..32 { t12x[j] = (t12x[j] as u32).checked_div(t12y[j] as u32).unwrap_or(0) as u32; }
	let t13: [uint32x4_t; 8] = [vld1q_u32(t12x.as_ptr().add(0)), vld1q_u32(t12x.as_ptr().add(4)), vld1q_u32(t12x.as_ptr().add(8)), vld1q_u32(t12x.as_ptr().add(12)), vld1q_u32(t12x.as_ptr().add(16)), vld1q_u32(t12x.as_ptr().add(20)), vld1q_u32(t12x.as_ptr().add(24)), vld1q_u32(t12x.as_ptr().add(28))];
	x9 = t13;
	let t14 = ld_u32(((x2b).wrapping_add((24u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t10, 36);
	let mut t15x = [0u32; 32];
	let mut t15y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t15x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t15y.as_mut_ptr().add(4 * r), t14[r]); }
	for j in 0..32 { t15x[j] = (t15x[j] as u32).checked_rem(t15y[j] as u32).unwrap_or(0) as u32; }
	let t16: [uint32x4_t; 8] = [vld1q_u32(t15x.as_ptr().add(0)), vld1q_u32(t15x.as_ptr().add(4)), vld1q_u32(t15x.as_ptr().add(8)), vld1q_u32(t15x.as_ptr().add(12)), vld1q_u32(t15x.as_ptr().add(16)), vld1q_u32(t15x.as_ptr().add(20)), vld1q_u32(t15x.as_ptr().add(24)), vld1q_u32(t15x.as_ptr().add(28))];
	x10 = t16;
	let t17 = ld_u32((x2b).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t10, 36);
	let t18 = b21_sl_f(l, lid0, x0, t17);
	x11 = t18;
	let t19 = splat(1u32);
	let t20 = add_r(x10, t19);
	let t21 = splat(1024u32);
	let t22 = mul_r(t20, t21);
	let t23 = clt_r(t22, x11);
	let mut t24 = [Z; 8];
	let t25 = mvn_r(t23);
	{
		let t26 = add_r(x10, t19);
		let t27 = mul_r(t26, t21);
		t24 = bsl_r(t23, t27, t24);
	}
	{
		t24 = bsl_r(t25, x11, t24);
	}
	x12 = t24;
	let t28 = splat64(((9223372036854775807i64) as u64));
	x13 = t28;
	let t29 = splat64((((-9223372036854775807i64).wrapping_sub(1i64)) as u64));
	x14 = t29;
	let t30 = mul_r(x10, t21);
	let t31 = iota(x4);
	let t32 = add_r(t30, t31);
	x15 = t32;
	let mut t33 = live;
	loop {
		// Lanes part: each its own rounds.
		let t34 = clt_r(x15, x12);
		t33 = and_r(t33, t34);
		if !(any(&t33)) { break; }
		let t35 = ix_on(t33, t10);
		let t36 = ld_u32((x2b).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t35, 36);
		let t37 = b22_slll_p(l, lid0, t33, x0, t36, x15, x9);
		x16 = t37;
		let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64sq_u32(x16[r], x16[(r + 8)], x13[r], x13[(r + 8)]));
		let mut t39 = [Z; 16];
		let t40 = and_r(t33, t38);
		let t41 = bic_r(t33, t38);
		{
			t39 = bsl_w(t40, x16, t39);
		}
		{
			t39 = bsl_w(t41, x13, t39);
		}
		x13 = bsl_w(t33, t39, x13);
		let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64sq_u32(x14[r], x14[(r + 8)], x16[r], x16[(r + 8)]));
		let mut t43 = [Z; 16];
		let t44 = and_r(t33, t42);
		let t45 = bic_r(t33, t42);
		{
			t43 = bsl_w(t44, x16, t43);
		}
		{
			t43 = bsl_w(t45, x14, t43);
		}
		x14 = bsl_w(t33, t43, x14);
		let t46 = and_r(t33, live);
		let t47 = splat(x5);
		let t48 = add_r(x15, t47);
		x15 = t48;
	}
	let t49 = b23_sliso8_f(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x13 = t49;
	let t50 = b23_sliso8_f(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	x14 = t50;
	if false {
		let t51 = iota(x1i);
		let t52 = ld_u64(x1b as *const u8, t51, 40);
		let t53 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t51, 40);
		let t54 = splat(16u32);
		let t55 = mul_r(t54, x3);
		let t56 = add_r(t53, t55);
		let t57 = add_r(lo(t52), t56);
		let t58 = clt_r(t57, lo(t52));
		let t59: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t52[(r + 8)], Z, t58[r]));
		let t60 = cat_w(lo(t57), t59);
		let t61 = words16(t60);
		let t62 = words16(x13);
		for j in 0..32 { { ((((t61[32 + j] as u64) << 32 | t61[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t62[32 + j] as u64) << 32 | t62[j] as u64) as i64)); } }
		let t63 = ld_u64(x1b as *const u8, t51, 40);
		let t64 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t51, 40);
		let t65 = mul_r(t54, x3);
		let t66 = add_r(t64, t65);
		let t67 = splat(8u32);
		let t68 = add_r(t66, t67);
		let t69 = add_r(lo(t63), t68);
		let t70 = clt_r(t69, lo(t63));
		let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t63[(r + 8)], Z, t70[r]));
		let t72 = cat_w(lo(t69), t71);
		let t73 = words16(t72);
		let t74 = words16(x14);
		for j in 0..32 { { ((((t73[32 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t74[32 + j] as u64) << 32 | t74[j] as u64) as i64)); } }
	} else if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t75 = [Z; 8];
		let t76 = cne_r(t31, t75);
		let t77 = and_r(live, t76);
		{
			live = bic_r(live, t77);
		}
		if any(&live) {
			let t78 = iota(x1i);
			let t79 = ix_on(live, t78);
			let t80 = ld_u64(x1b as *const u8, t79, 40);
			let t81 = ix_on(live, t78);
			let t82 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t81, 40);
			let t83 = splat(16u32);
			let t84 = mul_r(t83, x3);
			let t85 = add_r(t82, t84);
			let t86 = add_r(lo(t80), t85);
			let t87 = clt_r(t86, lo(t80));
			let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t80[(r + 8)], Z, t87[r]));
			let t89 = cat_w(lo(t86), t88);
			let t90 = words16(t89);
			let t91 = words16(x13);
			let t92 = words8(live);
			for j in 0..32 { if t92[j] != 0 { ((((t90[32 + j] as u64) << 32 | t90[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t91[32 + j] as u64) << 32 | t91[j] as u64) as i64)); } }
			let t93 = ix_on(live, t78);
			let t94 = ld_u64(x1b as *const u8, t93, 40);
			let t95 = ix_on(live, t78);
			let t96 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t95, 40);
			let t97 = mul_r(t83, x3);
			let t98 = add_r(t96, t97);
			let t99 = splat(8u32);
			let t100 = add_r(t98, t99);
			let t101 = add_r(lo(t94), t100);
			let t102 = clt_r(t101, lo(t94));
			let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t94[(r + 8)], Z, t102[r]));
			let t104 = cat_w(lo(t101), t103);
			let t105 = words16(t104);
			let t106 = words16(x14);
			let t107 = words8(live);
			for j in 0..32 { if t107[j] != 0 { ((((t105[32 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t106[32 + j] as u64) << 32 | t106[j] as u64) as i64)); } }
		}
	}
}

/// `stats_of`.
#[inline(always)]
unsafe fn b11_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> [[u8; 36]; 32] {
	let mut x2 = [[0u8; 36]; 32];
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 36]; 32] = [[0u8; 36]; 32];
	let t0 = b24_s_f(l, lid0, x0);
	let t1 = splat(t0);
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stjf_u32(t1, |j| (((x2.as_mut_ptr() as *const u8)).wrapping_add(((0u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t3[j] as usize * 36));
	let t4 = b25_s_f(l, lid0, x0);
	let t5 = splat(t4);
	let t6 = words8(t2);
	stjf_u32(t5, |j| (((x2.as_mut_ptr() as *const u8)).wrapping_add(((1u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t6[j] as usize * 36));
	let t7 = b26_s_f(l, lid0, x0);
	let t8 = splat(t7);
	let t9 = words8(t2);
	stjf_u32(t8, |j| (((x2.as_mut_ptr() as *const u8)).wrapping_add(((2u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t9[j] as usize * 36));
	let t10 = splat(x1);
	let t11 = words8(t2);
	stjf_u32(t10, |j| ((((x2.as_mut_ptr() as *const u8)).wrapping_add((12u64) as usize)).wrapping_add(((0u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t11[j] as usize * 36));
	let t12 = splat(6u32);
	let t13 = words8(t2);
	stjf_u32(t12, |j| ((((x2.as_mut_ptr() as *const u8)).wrapping_add((12u64) as usize)).wrapping_add(((1u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t13[j] as usize * 36));
	let t14 = splat(2u32);
	let t15 = words8(t2);
	stjf_u32(t14, |j| ((((x2.as_mut_ptr() as *const u8)).wrapping_add((12u64) as usize)).wrapping_add(((2u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t15[j] as usize * 36));
	x3 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x3) < (3u32))) { break; }
		let t16 = ld_u32(((x2.as_mut_ptr() as *const u8)).wrapping_add(((((x3) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t2, 36);
		let t17 = b21_sl_f(l, lid0, x0, t16);
		let t18 = splat(1024u32);
		let t19 = add_r(t17, t18);
		let t20 = splat(1u32);
		let t21 = sub_r(t19, t20);
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t21[r], vdupq_n_s32(-10)));
		let t23 = words8(t2);
		stjf_u32(t22, |j| ((((x2.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)).wrapping_add(((((x3) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t23[j] as usize * 36));
		let t24 = x3;
		x3 = (x3).wrapping_add(1u32);
	}
	for j in 0..32 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(36)) as *const [u8; 36]).read_unaligned(); } }
	return res;
}

/// `src_arity`.
#[inline(always)]
unsafe fn b12_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (a0.wrapping_add(0u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_wide`.
#[inline(always)]
unsafe fn b13_r5s_f(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add(((((a0).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize).wrapping_add(((((a1).wrapping_mul(36u32)) as u64)).wrapping_mul(4u64) as usize);
	return res;
}

/// `runs_len`.
#[inline(always)]
unsafe fn b14_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x1 = (x0.wrapping_add(336u64 as usize) as *const u32).read_unaligned();
	x2 = (x0.wrapping_add(332u64 as usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) < (x2)) {
		t0 = x1;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `layer_of`.
#[inline(always)]
unsafe fn b15_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> [u8; 64] {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_8: *const u8 = core::ptr::null();
	let mut x3_16: *const u8 = core::ptr::null();
	let mut x3_24: *const u8 = core::ptr::null();
	let mut x3_32: u32 = 0;
	let mut x3_36: u32 = 0;
	let mut x3_40: u32 = 0;
	let mut x3_44: u32 = 0;
	let mut x3_48: u32 = 0;
	let mut x3_52: u32 = 0;
	let mut x3_56: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let mut res: [u8; 64] = [0u8; 64];
	let t0 = b6_r0s_f(l, lid0, arg0, x1);
	x2 = t0;
	x3_0 = x2.wrapping_add((x2.wrapping_add(336u64 as usize) as *const u64).read_unaligned() as usize);
	x3_8 = x2.wrapping_add((x2.wrapping_add(344u64 as usize) as *const u64).read_unaligned() as usize);
	x3_16 = x2.wrapping_add((x2.wrapping_add(352u64 as usize) as *const u64).read_unaligned() as usize);
	let t1 = b27_s_f(l, lid0, x3_0);
	x3_32 = t1;
	let t2 = b28_s_f(l, lid0, x3_0);
	x3_36 = t2;
	let t3: u32;
	if (((((x3_0.wrapping_add(4u64 as usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t3 = (x3_0.wrapping_add(208u64 as usize) as *const u32).read_unaligned();
	} else {
		t3 = 4294967295u32;
	}
	x3_40 = t3;
	x3_44 = (x2.wrapping_add(424u64 as usize) as *const u32).read_unaligned();
	x3_48 = (x2.wrapping_add(428u64 as usize) as *const u32).read_unaligned();
	x3_24 = x2.wrapping_add(424u64 as usize).wrapping_add(48u64 as usize);
	let t4 = b29_r0_f(l, lid0, arg0);
	x3_56 = t4;
	let mut t5 = [0u8; 64];
	(t5.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0);
	(t5.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x3_8);
	(t5.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x3_16);
	(t5.as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x3_24);
	(t5.as_mut_ptr().add(32) as *mut u32).write_unaligned(x3_32);
	(t5.as_mut_ptr().add(36) as *mut u32).write_unaligned(x3_36);
	(t5.as_mut_ptr().add(40) as *mut u32).write_unaligned(x3_40);
	(t5.as_mut_ptr().add(44) as *mut u32).write_unaligned(x3_44);
	(t5.as_mut_ptr().add(48) as *mut u32).write_unaligned(x3_48);
	(t5.as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52);
	(t5.as_mut_ptr().add(56) as *mut *const u8).write_unaligned(x3_56);
	res = (t5.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `layer_kills_n`.
#[inline(always)]
unsafe fn b16_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b28_s_f(l, lid0, a0);
	let t1 = b27_s_f(l, lid0, a0);
	res = (t0).wrapping_sub(t1);
	return res;
}

/// `r64`.
#[inline(always)]
unsafe fn b17_s_f(l: &Launch, lid0: u32, x0: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (((x0).wrapping_add(63u32)) & (!(63u32)));
	return res;
}

/// `r64`.
#[inline(always)]
unsafe fn b17_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = splat(63u32);
	let t1 = add_r(x0, t0);
	let t2 = splat(!(63u32));
	let t3 = and_r(t1, t2);
	res = t3;
	return res;
}

/// `desc_row`.
#[inline(always)]
unsafe fn b18_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
	let mut x2: u64 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	x2 = (arg0 as *const u64).read_unaligned();
	x3 = arg0.wrapping_add(8u64 as usize);
	x4 = 0u64;
	x5 = x2;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x4) < (x5))) { break; }
		x6 = ((x4).wrapping_add(x5)).checked_div(2u64).unwrap_or(0);
		if (((x3.wrapping_add((x6).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1)) {
			x4 = (x6).wrapping_add(1u64);
		} else {
			x5 = x6;
		}
	}
	let mut t0: bool = ((x4) < (x2));
	if t0 {
		t0 = (((x3.wrapping_add((x4).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) == (x1));
	}
	let t1: *const u8;
	if t0 {
		t1 = x3.wrapping_add((x4).wrapping_mul(32u64) as usize);
	} else {
		t1 = ((0u64) as u64 as usize as *const u8);
	}
	res = t1;
	return res;
}

/// `stat_max`.
#[inline(always)]
unsafe fn b19_s_f(l: &Launch, lid0: u32, x0: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (24u32).wrapping_mul(((x0).checked_div(1024u32).unwrap_or(0)).wrapping_add(1u32));
	return res;
}

/// `shape_ix_key`.
#[inline(always)]
unsafe fn b20_ssl_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: [uint32x4_t; 16]) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = (64u32).wrapping_add((x1).wrapping_mul(16u32));
	x4 = (x0.wrapping_add((((x3).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned();
	x5 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x5) < (x4))) { break; }
		let t0: u64 = (((x5) as u64)).wrapping_mul(4u64);
		let t1 = splat((t0) as u32);
		let t2 = splat(((t0) >> 32) as u32);
		let t3 = add_r(lo(x2), t1);
		let t4 = clt_r(t3, lo(x2));
		let t5 = adc_r(hi(x2), t2, t4);
		let t6 = cat_w(lo(t3), t5);
		let t7 = words16(t6);
		for j in 0..32 { { ((((t7[32 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8) as *mut u32).write_unaligned((((x0.wrapping_add(((((x3).wrapping_add(8u32)).wrapping_add(x5)) as u64) as usize) as *const u8).read_unaligned()) as u32)); } }
		let t8 = x5;
		x5 = (x5).wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `rel_own_len`.
#[inline(always)]
unsafe fn b21_sl_f(l: &Launch, lid0: u32, x0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = [Z; 8];
	let t3 = add_r(t1, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	res = t4;
	return res;
}

/// `rel_own`.
#[inline(always)]
unsafe fn b22_slll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = b30_sal1ll_p(l, lid0, live, x0, core::ptr::null::<u8>(), t1, x2, x3);
	res = t2;
	return res;
}

/// `ukl_tg_reduce64`.
#[inline(always)]
unsafe fn b23_sliso8_f(l: &Launch, lid0: u32, x0: u32, mut x1: [uint32x4_t; 16], x2: u32, x3: u32, arg8_x4: *const u8) -> [uint32x4_t; 16] {
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = iota(x2);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t0[r], vdupq_n_u32(31u32)));
	x5 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vdupq_n_s32(-5)));
	x6 = t2;
	x7 = (x3).checked_div(32u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x8) < (32u32))) { break; }
		let t3 = b32_ls_f(l, lid0, x1, x8);
		let t4 = b31_sll_f(l, lid0, x0, x1, t3);
		x1 = t4;
		x8 = (x8).wrapping_shl((1u32) as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	let t5 = [Z; 8];
	let t6 = ceq_r(x5, t5);
	{
		let t7: [uint32x4_t; 8] = lo(x1);
		let t8 = splat(2u32);
		let t9 = mul_r(t8, x6);
		let t10 = words8(t9);
		stj_u32(t6, t7, |j| (arg8_x4 as *mut u32).add(t10[j] as usize) as *mut u8);
		let t11: [uint32x4_t; 8] = hi(x1);
		let t12 = mul_r(t8, x6);
		let t13 = splat(1u32);
		let t14 = add_r(t12, t13);
		let t15 = words8(t14);
		stj_u32(t6, t11, |j| (arg8_x4 as *mut u32).add(t15[j] as usize) as *mut u8);
	}
	b3__f(l, lid0);
	x9 = ((((((arg8_x4.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8_x4.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)));
	x10 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x10) < (x7))) { break; }
		let t16 = b33_sss_f(l, lid0, x0, x9, ((((((arg8_x4.wrapping_add((((((2u32).wrapping_mul(x10)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8_x4.wrapping_add(((((2u32).wrapping_mul(x10)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64))));
		x9 = t16;
		let t17 = x10;
		x10 = (x10).wrapping_add(1u32);
	}
	b3__f(l, lid0);
	let t18 = splat64(x9);
	res = t18;
	return res;
}

/// `rows_rel`.
#[inline(always)]
unsafe fn b24_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (((x0.wrapping_add(336u64 as usize) as *const u64).read_unaligned()) as u32);
	return res;
}

/// `parts_rel`.
#[inline(always)]
unsafe fn b25_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (((x0.wrapping_add(344u64 as usize) as *const u64).read_unaligned()) as u32);
	return res;
}

/// `gone_rel`.
#[inline(always)]
unsafe fn b26_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (((x0.wrapping_add(352u64 as usize) as *const u64).read_unaligned()) as u32);
	return res;
}

/// `rel_start`.
#[inline(always)]
unsafe fn b27_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_end`.
#[inline(always)]
unsafe fn b28_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b27_s_f(l, lid0, x0);
	let t1 = b34_ss_f(l, lid0, x0, 0u64);
	res = (t0).wrapping_add(t1);
	return res;
}

/// `delta_work`.
#[inline(always)]
unsafe fn b29_r0_f(l: &Launch, lid0: u32, arg0: *const u8) -> *const u8 {
	let mut x1: u64 = 0;
	let mut x2: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	x1 = (arg0 as *const u64).read_unaligned();
	x2 = arg0.wrapping_add(8u64 as usize).wrapping_add(((x1).wrapping_sub(1u64)).wrapping_mul(32u64) as usize);
	let mut t0: bool = ((x1) != (0u64));
	if t0 {
		t0 = (((x2 as *const u32).read_unaligned()) == (4294967295u32));
	}
	let t1: *const u8;
	if t0 {
		t1 = (x2.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned().wrapping_add(320u64 as usize);
	} else {
		t1 = ((0u64) as u64 as usize as *const u8);
	}
	res = t1;
	return res;
}

/// `clif_rows_get`.
#[inline(always)]
unsafe fn b30_sal1ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1b: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = [Z; 8];
	x5 = t1;
	x6 = t1;
	let t2: [uint32x4_t; 8] = lo(x1i);
	let t3: u64 = ((x1b) as usize as u64);
	let t4 = splat((t3) as u32);
	let t5 = splat(((t3) >> 32) as u32);
	let t6 = add_r(t4, t2);
	let t7 = clt_r(t6, t4);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t5[r], Z, t7[r]));
	let t9 = cat_w(lo(t6), t8);
	let t10 = cat_w(lo(t9), hi(t9));
	x4 = t10;
	x5 = x2;
	x6 = x3;
	let t11: u64 = 8u64;
	let t12 = splat((t11) as u32);
	let t13 = add_r(lo(x4), t12);
	let t14 = clt_r(t13, lo(x4));
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t14[r]));
	let t16 = cat_w(lo(t13), t15);
	let t17 = cat_w(live, live);
	let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t16[r], t17[r]));
	let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t16[(r + 8)], t17[(r + 8)]));
	let t20 = cat_w(t18, t19);
	let t21: u64 = ((x0) as usize as u64);
	let t22 = splat((t21) as u32);
	let t23 = splat(((t21) >> 32) as u32);
	let t24 = add_r(t22, lo(t20));
	let t25 = clt_r(t24, t22);
	let t26 = adc_r(t23, hi(t20), t25);
	let t27 = cat_w(lo(t24), t26);
	let t28: [uint32x4_t; 8] = lo(t27);
	let t29: [uint32x4_t; 8] = hi(t27);
	let t30 = addrs(t28, t29, live);
	let mut t31 = [Z; 8];
	t31 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
	x7 = t31;
	let t32 = b35_sll_p(l, lid0, live, x0, x4, x6);
	x8 = t32;
	let t33 = b36_slll_p(l, lid0, live, x0, x8, x7, x5);
	x9 = t33;
	res = x9;
	return res;
}

/// `ukl_reduce64`.
#[inline(always)]
unsafe fn b31_sll_f(l: &Launch, lid0: u32, x0: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	if ((x0) == (0u32)) {
		let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x1[r], x2[r]));
		let t1 = clt_r(t0, lo(x1));
		let t2 = adc_r(hi(x1), hi(x2), t1);
		let t3 = cat_w(lo(t0), t2);
		res = t3;
		return res;
	}
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64sq_u32(x1[r], x1[(r + 8)], x2[r], x2[(r + 8)]));
	x3 = t4;
	let t5: [uint32x4_t; 16];
	if ((x0) == (1u32)) {
		let mut t6 = [Z; 16];
		let t7 = mvn_r(x3);
		{
			t6 = bsl_w(x3, x1, t6);
		}
		{
			t6 = bsl_w(t7, x2, t6);
		}
		t5 = t6;
	} else {
		let mut t8 = [Z; 16];
		let t9 = mvn_r(x3);
		{
			t8 = bsl_w(x3, x2, t8);
		}
		{
			t8 = bsl_w(t9, x1, t8);
		}
		t5 = t8;
	}
	res = t5;
	return res;
}

/// `ukl_sg_shuffle_xor_u64`.
#[inline(always)]
unsafe fn b32_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 16] {
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x0);
	let t1 = b37_ls_f(l, lid0, t0, x1);
	x2 = t1;
	let t2: [uint32x4_t; 8] = hi(x0);
	let t3 = b37_ls_f(l, lid0, t2, x1);
	x3 = t3;
	let t4 = cat_w([Z; 8], lo(x3));
	let t5 = orr_r(lo(t4), x2);
	let t6 = cat_w(t5, hi(t4));
	res = t6;
	return res;
}

/// `ukl_reduce64`.
#[inline(always)]
unsafe fn b33_sss_f(l: &Launch, lid0: u32, x0: u32, x1: u64, x2: u64) -> u64 {
	let mut x3: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	if ((x0) == (0u32)) {
		res = (x1).wrapping_add(x2);
		return res;
	}
	x3 = ((((x1) as i64)) < (((x2) as i64)));
	let t0: u64;
	if ((x0) == (1u32)) {
		let t1: u64;
		if x3 {
			t1 = x1;
		} else {
			t1 = x2;
		}
		t0 = t1;
	} else {
		let t2: u64;
		if x3 {
			t2 = x2;
		} else {
			t2 = x1;
		}
		t0 = t2;
	}
	res = t0;
	return res;
}

/// `clif_rel_len`.
#[inline(always)]
unsafe fn b34_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64) -> u32 {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b38_ss_f(l, lid0, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}

/// `clif_rows_col`.
#[inline(always)]
unsafe fn b35_sll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 16];
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 16];
	let mut x10 = [Z; 16];
	let mut x11 = [Z; 16];
	let mut x12 = [Z; 16];
	let mut x13 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x3 = t0;
	let t1 = [Z; 8];
	x4 = t1;
	x3 = x1;
	x4 = x2;
	let t2: u64 = 24u64;
	let t3 = splat((t2) as u32);
	let t4 = add_r(lo(x3), t3);
	let t5 = clt_r(t4, lo(x3));
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t5[r]));
	let t7 = cat_w(lo(t4), t6);
	let t8 = cat_w(live, live);
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t7[r], t8[r]));
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t7[(r + 8)], t8[(r + 8)]));
	let t11 = cat_w(t9, t10);
	let t12: u64 = ((x0) as usize as u64);
	let t13 = splat((t12) as u32);
	let t14 = splat(((t12) >> 32) as u32);
	let t15 = add_r(t13, lo(t11));
	let t16 = clt_r(t15, t13);
	let t17 = adc_r(t14, hi(t11), t16);
	let t18 = cat_w(lo(t15), t17);
	let t19: [uint32x4_t; 8] = lo(t18);
	let t20: [uint32x4_t; 8] = hi(t18);
	let t21 = addrs(t19, t20, live);
	let mut t22 = [Z; 8];
	t22 = ldj_u32(|j| (t21[j] as *const u8) as *const u8);
	x5 = t22;
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x5[r]))));
	let t24 = cat_w(lo(x5), lo(t23));
	x6 = t24;
	let t25: u64 = 24u64;
	let t26 = splat((t25) as u32);
	let t27 = add_r(lo(x3), t26);
	let t28 = clt_r(t27, lo(x3));
	let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t28[r]));
	let t30 = cat_w(lo(t27), t29);
	x7 = t30;
	let t31: u64 = 18446744073709551608u64;
	let t32 = splat((t31) as u32);
	let t33 = splat(((t31) >> 32) as u32);
	let t34 = and_r(lo(x7), t32);
	let t35 = and_r(hi(x7), t33);
	let t36 = cat_w(t34, t35);
	x8 = t36;
	let t37: u64 = 8u64;
	let t38 = splat((t37) as u32);
	let t39 = mulhi_r(lo(x6), t38);
	let t40 = mul_r(lo(x6), t38);
	let t41 = mla_r(t39, t38, hi(x6));
	let t42 = cat_w(t40, t41);
	x9 = t42;
	let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x9[r]));
	let t44 = clt_r(t43, lo(x8));
	let t45 = adc_r(hi(x8), hi(x9), t44);
	let t46 = cat_w(lo(t43), t45);
	x10 = t46;
	let t47 = cat_w(lo(x4), [Z; 8]);
	x11 = t47;
	let t48: u64 = 776u64;
	let t49 = splat((t48) as u32);
	let t50 = mulhi_r(lo(x11), t49);
	let t51 = mul_r(lo(x11), t49);
	let t52 = mla_r(t50, t49, hi(x11));
	let t53 = cat_w(t51, t52);
	x12 = t53;
	let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x10[r], x12[r]));
	let t55 = clt_r(t54, lo(x10));
	let t56 = adc_r(hi(x10), hi(x12), t55);
	let t57 = cat_w(lo(t54), t56);
	x13 = t57;
	res = x13;
	return res;
}

/// `clif_col_get`.
#[inline]
unsafe fn b36_slll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 16];
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 16];
	let mut x10 = [Z; 16];
	let mut x11 = [Z; 16];
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 16];
	let mut x14 = [Z; 8];
	let mut x15 = [Z; 16];
	let mut x16 = [Z; 16];
	let mut x17 = [Z; 16];
	let mut x18 = [Z; 8];
	let mut x19 = [Z; 8];
	let mut x20 = [Z; 8];
	let mut x21 = [Z; 16];
	let mut x22 = [Z; 16];
	let mut x23 = [Z; 16];
	let mut x24 = [Z; 16];
	let mut x25 = [Z; 16];
	let mut x26 = [Z; 16];
	let mut x27: u64 = 0;
	let mut x28 = [Z; 16];
	let mut x29 = [Z; 16];
	let mut x30 = [Z; 16];
	let mut x31 = [Z; 16];
	let mut x32 = [Z; 16];
	let mut x33 = [Z; 16];
	let mut x34 = [Z; 16];
	let mut x35 = [Z; 16];
	let mut x36 = [Z; 16];
	let mut x37 = [Z; 16];
	let mut x38 = [Z; 16];
	let mut x39 = [Z; 16];
	let mut x40 = [Z; 16];
	let mut x41 = [Z; 16];
	let mut x42 = [Z; 8];
	let mut x43 = [Z; 16];
	let mut x44 = [Z; 16];
	let mut x45 = [Z; 8];
	let mut x46 = [Z; 16];
	let mut x47 = [Z; 16];
	let mut x48 = [Z; 8];
	let mut x49 = [Z; 8];
	let mut x50 = [Z; 8];
	let mut x51 = [Z; 16];
	let mut x52 = [Z; 8];
	let mut x53 = [Z; 16];
	let mut x54 = [Z; 16];
	let mut x55 = [Z; 16];
	let mut x56 = [Z; 16];
	let mut x57 = [Z; 8];
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60 = [Z; 8];
	let mut x61 = [Z; 8];
	let mut x62 = [Z; 8];
	let mut x63 = [Z; 8];
	let mut x64 = [Z; 8];
	let mut x65 = [Z; 16];
	let mut x66 = [Z; 16];
	let mut x67 = [Z; 16];
	let mut x68 = [Z; 8];
	let mut x69 = [Z; 8];
	let mut x70 = [Z; 8];
	let mut x71 = [Z; 8];
	let mut x72 = [Z; 8];
	let mut x73 = [Z; 8];
	let mut x74 = [Z; 8];
	let mut x75 = [Z; 8];
	let mut x76 = [Z; 16];
	let mut x77 = [Z; 16];
	let mut x78 = [Z; 16];
	let mut x79 = [Z; 8];
	let mut x80 = [Z; 16];
	let mut x81 = [Z; 16];
	let mut x82 = [Z; 16];
	let mut x83 = [Z; 16];
	let mut x84 = [Z; 16];
	let mut x85 = [Z; 16];
	let mut x86 = [Z; 16];
	let mut x87 = [Z; 16];
	let mut x88 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = [Z; 8];
	x5 = t1;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t1;
	x13 = t0;
	x14 = t1;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t1;
	x19 = t1;
	x20 = t1;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t2 = cat_w(lo(x5), [Z; 8]);
	x21 = t2;
	let t3 = cat_w(lo(x6), [Z; 8]);
	x22 = t3;
	let t4: [uint32x4_t; 8] = lo(x21);
	let t5 = splat(63u32);
	let t6 = and_r(t4, t5);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t7[r], vdupq_n_u32(63)));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x22[r], vnegq_s32(vreinterpretq_s32_u32(t8[r]))), vshlq_u32(x22[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t8[r])))));
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x22[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t8[r]))));
	let t11 = cat_w(t9, t10);
	x23 = t11;
	let t12: u64 = 1u64;
	let t13 = splat((t12) as u32);
	let t14 = add_r(lo(x23), t13);
	let t15 = clt_r(t14, lo(x23));
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x23[(r + 8)], Z, t15[r]));
	let t17 = cat_w(lo(t14), t16);
	x24 = t17;
	let t18 = b39_l_p(l, lid0, live, x24);
	let t19 = cat_w(lo(t18), [Z; 8]);
	x25 = t19;
	let t20: u64 = 63u64;
	let t21 = splat((t20) as u32);
	let t22 = clt_r(t21, lo(x25));
	let t23 = sub_r(t21, lo(x25));
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x25[(r + 8)], t22[r]));
	let t25 = cat_w(t23, t24);
	x26 = t25;
	x27 = 1u64;
	let t26: [uint32x4_t; 8] = lo(x26);
	let t27 = and_r(t26, t5);
	let t28: u64 = x27;
	let t29 = splat((t28) as u32);
	let t30 = splat(((t28) >> 32) as u32);
	let t31: [uint32x4_t; 8] = lo(t27);
	let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t31[r], vdupq_n_u32(63)));
	let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t29[r], vreinterpretq_s32_u32(t32[r])));
	let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t30[r], vreinterpretq_s32_u32(t32[r])), vshlq_u32(t29[r], vsubq_s32(vreinterpretq_s32_u32(t32[r]), vdupq_n_s32(32)))));
	let t35 = cat_w(t33, t34);
	x28 = t35;
	let t36: u64 = 18446744073709551615u64;
	let t37 = splat((t36) as u32);
	let t38 = splat(((t36) >> 32) as u32);
	let t39 = add_r(lo(x28), t37);
	let t40 = clt_r(t39, lo(x28));
	let t41 = adc_r(hi(x28), t38, t40);
	let t42 = cat_w(lo(t39), t41);
	x29 = t42;
	let t43: [uint32x4_t; 8] = lo(x21);
	let t44 = and_r(t43, t5);
	let t45: [uint32x4_t; 8] = lo(t44);
	let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t45[r], vdupq_n_u32(63)));
	let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x29[r], vreinterpretq_s32_u32(t46[r])));
	let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x29[(r + 8)], vreinterpretq_s32_u32(t46[r])), vshlq_u32(x29[r], vsubq_s32(vreinterpretq_s32_u32(t46[r]), vdupq_n_s32(32)))));
	let t49 = cat_w(t47, t48);
	x30 = t49;
	let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(x22[r], x30[r]));
	let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(x22[r], x30[r]));
	let t52 = sbc_r(hi(x22), hi(x30), t50);
	let t53 = cat_w(t51, t52);
	x31 = t53;
	let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x21[r], x26[r]));
	let t55 = clt_r(t54, lo(x21));
	let t56 = adc_r(hi(x21), hi(x26), t55);
	let t57 = cat_w(lo(t54), t56);
	x32 = t57;
	let t58: u64 = 18446744073709551614u64;
	let t59 = splat((t58) as u32);
	let t60 = splat(((t58) >> 32) as u32);
	let t61 = add_r(lo(x32), t59);
	let t62 = clt_r(t61, lo(x32));
	let t63 = adc_r(hi(x32), t60, t62);
	let t64 = cat_w(lo(t61), t63);
	x33 = t64;
	let t65: [uint32x4_t; 8] = lo(x33);
	let t66 = and_r(t65, t5);
	let t67: [uint32x4_t; 8] = lo(t66);
	let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t67[r], vdupq_n_u32(63)));
	let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x31[r], vnegq_s32(vreinterpretq_s32_u32(t68[r]))), vshlq_u32(x31[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t68[r])))));
	let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x31[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t68[r]))));
	let t71 = cat_w(t69, t70);
	x34 = t71;
	let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x26[r]));
	let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<2>(x26[(r + 8)]), vshrq_n_u32::<30>(x26[r])));
	let t74 = cat_w(t72, t73);
	x35 = t74;
	let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x35[r], x34[r]));
	let t76 = clt_r(t75, lo(x35));
	let t77 = adc_r(hi(x35), hi(x34), t76);
	let t78 = cat_w(lo(t75), t77);
	x36 = t78;
	let t79: [uint32x4_t; 8] = lo(x33);
	let t80 = and_r(t79, t5);
	let t81: u64 = x27;
	let t82 = splat((t81) as u32);
	let t83 = splat(((t81) >> 32) as u32);
	let t84: [uint32x4_t; 8] = lo(t80);
	let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t84[r], vdupq_n_u32(63)));
	let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t82[r], vreinterpretq_s32_u32(t85[r])));
	let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t83[r], vreinterpretq_s32_u32(t85[r])), vshlq_u32(t82[r], vsubq_s32(vreinterpretq_s32_u32(t85[r]), vdupq_n_s32(32)))));
	let t88 = cat_w(t86, t87);
	x37 = t88;
	let t89: u64 = 18446744073709551615u64;
	let t90 = splat((t89) as u32);
	let t91 = splat(((t89) >> 32) as u32);
	let t92 = add_r(lo(x37), t90);
	let t93 = clt_r(t92, lo(x37));
	let t94 = adc_r(hi(x37), t91, t93);
	let t95 = cat_w(lo(t92), t94);
	x38 = t95;
	let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x31[r], x38[r]));
	let t97: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x31[(r + 8)], x38[(r + 8)]));
	let t98 = cat_w(t96, t97);
	x7 = t98;
	let t99: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x36[r]));
	let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x36[(r + 8)]), vshrq_n_u32::<29>(x36[r])));
	let t101 = cat_w(t99, t100);
	x39 = t101;
	let t102: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x4[r], x39[r]));
	let t103 = clt_r(t102, lo(x4));
	let t104 = adc_r(hi(x4), hi(x39), t103);
	let t105 = cat_w(lo(t102), t104);
	x40 = t105;
	let t106: u64 = 8u64;
	let t107 = splat((t106) as u32);
	let t108 = add_r(lo(x40), t107);
	let t109 = clt_r(t108, lo(x40));
	let t110: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x40[(r + 8)], Z, t109[r]));
	let t111 = cat_w(lo(t108), t110);
	let t112 = cat_w(live, live);
	let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t111[r], t112[r]));
	let t114: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t111[(r + 8)], t112[(r + 8)]));
	let t115 = cat_w(t113, t114);
	let t116: u64 = ((x0) as usize as u64);
	let t117 = splat((t116) as u32);
	let t118 = splat(((t116) >> 32) as u32);
	let t119 = add_r(t117, lo(t115));
	let t120 = clt_r(t119, t117);
	let t121 = adc_r(t118, hi(t115), t120);
	let t122 = cat_w(lo(t119), t121);
	let t123: [uint32x4_t; 8] = lo(t122);
	let t124: [uint32x4_t; 8] = hi(t122);
	let t125 = addrs(t123, t124, live);
	let mut t126 = [Z; 16];
	t126 = ldj_u64(|j| (t125[j] as *const u8) as *const u8);
	x8 = t126;
	let t127: u64 = 1u64;
	let t128 = splat((t127) as u32);
	let t129 = and_r(lo(x8), t128);
	let t130 = cat_w(lo(t129), [Z; 8]);
	x41 = t130;
	let t131: u64 = 0u64;
	let t132 = splat((t131) as u32);
	let t133: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x41[r], x41[(r + 8)], t132[r], Z));
	let t134 = mvn_r(t133);
	let t135: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t134[r]));
	x42 = t135;
	let t136 = splat(((0i32) as u32));
	let t137 = cne_r(x42, t136);
	let t138 = and_r(live, t137);
	if any(&t138) {
		let t139: u64 = 18446744073709551614u64;
		let t140 = splat((t139) as u32);
		let t141 = splat(((t139) >> 32) as u32);
		let t142 = and_r(lo(x8), t140);
		let t143 = and_r(hi(x8), t141);
		let t144 = cat_w(t142, t143);
		x43 = t144;
		let t145: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x4[r], x43[r]));
		let t146 = clt_r(t145, lo(x4));
		let t147 = adc_r(hi(x4), hi(x43), t146);
		let t148 = cat_w(lo(t145), t147);
		x44 = t148;
		let t149: [uint32x4_t; 8] = lo(x7);
		x45 = t149;
		let t150 = b40_sll_p(l, lid0, t138, x0, x44, x45);
		x46 = t150;
		x47 = x46;
		x9 = bsl_w(t138, x47, x9);
	}
	let t151 = bic_r(live, t137);
	if any(&t151) {
		let t152 = cat_w(t151, t151);
		let t153: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x4[r], t152[r]));
		let t154: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x4[(r + 8)], t152[(r + 8)]));
		let t155 = cat_w(t153, t154);
		let t156: u64 = ((x0) as usize as u64);
		let t157 = splat((t156) as u32);
		let t158 = splat(((t156) >> 32) as u32);
		let t159 = add_r(t157, lo(t155));
		let t160 = clt_r(t159, t157);
		let t161 = adc_r(t158, hi(t155), t160);
		let t162 = cat_w(lo(t159), t161);
		let t163: [uint32x4_t; 8] = lo(t162);
		let t164: [uint32x4_t; 8] = hi(t162);
		let t165 = addrs(t163, t164, t151);
		let mut t166 = [Z; 8];
		t166 = ldj_u32(|j| (t165[j] as *const u8) as *const u8);
		x48 = t166;
		let t167 = b41_slll_p(l, lid0, t151, x0, x4, x5, x6);
		x10 = bsl_w(t151, t167, x10);
		let t168 = splat(4u32);
		let t169 = ceq_r(x48, t168);
		let t170: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t169[r]));
		x49 = t170;
		let t171 = cne_r(x49, t136);
		let t172 = and_r(t171, t151);
		if any(&t172) {
			let t173 = cat_w(t151, t151);
			let t174: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x10[r], t173[r]));
			let t175: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x10[(r + 8)], t173[(r + 8)]));
			let t176 = cat_w(t174, t175);
			let t177: u64 = ((x0) as usize as u64);
			let t178 = splat((t177) as u32);
			let t179 = splat(((t177) >> 32) as u32);
			let t180 = add_r(t178, lo(t176));
			let t181 = clt_r(t180, t178);
			let t182 = adc_r(t179, hi(t176), t181);
			let t183 = cat_w(lo(t180), t182);
			let t184: [uint32x4_t; 8] = lo(t183);
			let t185: [uint32x4_t; 8] = hi(t183);
			let t186 = addrs(t184, t185, t151);
			let mut t187 = [Z; 8];
			t187 = ldj_u32(|j| (t186[j] as *const u8) as *const u8);
			x12 = bsl_r(t151, t187, x12);
			let t188 = cat_w(lo(x12), [Z; 8]);
			x13 = bsl_w(t151, t188, x13);
			let t189: u64 = 4u64;
			let t190 = splat((t189) as u32);
			let t191 = add_r(lo(x4), t190);
			let t192 = clt_r(t191, lo(x4));
			let t193: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t192[r]));
			let t194 = cat_w(lo(t191), t193);
			let t195 = cat_w(t151, t151);
			let t196: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t194[r], t195[r]));
			let t197: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t194[(r + 8)], t195[(r + 8)]));
			let t198 = cat_w(t196, t197);
			let t199: u64 = ((x0) as usize as u64);
			let t200 = splat((t199) as u32);
			let t201 = splat(((t199) >> 32) as u32);
			let t202 = add_r(t200, lo(t198));
			let t203 = clt_r(t202, t200);
			let t204 = adc_r(t201, hi(t198), t203);
			let t205 = cat_w(lo(t202), t204);
			let t206: [uint32x4_t; 8] = lo(t205);
			let t207: [uint32x4_t; 8] = hi(t205);
			let t208 = addrs(t206, t207, t151);
			let mut t209 = [Z; 8];
			t209 = ldj_u32(|j| (t208[j] as *const u8) as *const u8);
			x14 = bsl_r(t151, t209, x14);
			let t210 = ceq_r(x14, t1);
			let t211: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t210[r]));
			x50 = bsl_r(t151, t211, x50);
			let t212 = cne_r(x50, t136);
			let t213 = and_r(t212, t151);
			if any(&t213) {
				x51 = bsl_w(t151, x13, x51);
				x15 = bsl_w(t151, x51, x15);
			} else {
				let t214 = splat(((18446744071562067968u64) as u32));
				let t215 = ceq_r(x14, t214);
				let t216: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t215[r]));
				x52 = bsl_r(t151, t216, x52);
				let t217 = cne_r(x52, t136);
				let t218 = and_r(t217, t151);
				if any(&t218) {
					let t219: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x12[r]))));
					let t220 = cat_w(lo(x12), lo(t219));
					x53 = bsl_w(t151, t220, x53);
					x54 = bsl_w(t151, x53, x54);
					x16 = bsl_w(t151, x54, x16);
				} else {
					let t221: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x14[r]))));
					let t222 = cat_w(lo(x14), lo(t221));
					x55 = bsl_w(t151, t222, x55);
					let t223: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x55[r]));
					let t224: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x55[(r + 8)]), vshrq_n_u32::<29>(x55[r])));
					let t225 = cat_w(t223, t224);
					x56 = bsl_w(t151, t225, x56);
					let t226: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x4[r], x56[r]));
					let t227 = clt_r(t226, lo(x4));
					let t228 = adc_r(hi(x4), hi(x56), t227);
					let t229 = cat_w(lo(t226), t228);
					x17 = bsl_w(t151, t229, x17);
					let t230 = cat_w(t151, t151);
					let t231: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x17[r], t230[r]));
					let t232: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x17[(r + 8)], t230[(r + 8)]));
					let t233 = cat_w(t231, t232);
					let t234: u64 = ((x0) as usize as u64);
					let t235 = splat((t234) as u32);
					let t236 = splat(((t234) >> 32) as u32);
					let t237 = add_r(t235, lo(t233));
					let t238 = clt_r(t237, t235);
					let t239 = adc_r(t236, hi(t233), t238);
					let t240 = cat_w(lo(t237), t239);
					let t241: [uint32x4_t; 8] = lo(t240);
					let t242: [uint32x4_t; 8] = hi(t240);
					let t243 = addrs(t241, t242, t151);
					let mut t244 = [Z; 8];
					t244 = ldj_u32(|j| (t243[j] as *const u8) as *const u8);
					x57 = bsl_r(t151, t244, x57);
					x58 = 0u32;
					x59 = x58;
					x60 = bsl_r(t151, x57, x60);
					let t245 = splat(x59);
					x18 = bsl_r(t151, t245, x18);
					x19 = bsl_r(t151, x60, x19);
					let mut t246 = t151;
					let mut t247 = [Z; 8];
					loop {
						// Lanes part: each its own rounds.
						let t248 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
						t246 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t246[r], t247[r]), t248[r]));
						if !(any(&t246)) { break; }
						let mut t249 = [Z; 8];
						let t250 = clt_r(x18, x19);
						let t251: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t250[r]));
						x61 = t251;
						let t252 = cne_r(x61, t136);
						let t253 = and_r(t246, t252);
						if any(&t253) {
							let t254 = sub_r(x19, x18);
							x62 = t254;
							let t255: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32(((1u32) & 31) as i32))));
							x63 = t255;
							let t256 = add_r(x18, x63);
							x64 = t256;
							let t257 = cat_w(lo(x64), [Z; 8]);
							x65 = t257;
							let t258: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x65[r]));
							let t259: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x65[(r + 8)]), vshrq_n_u32::<29>(x65[r])));
							let t260 = cat_w(t258, t259);
							x66 = t260;
							let t261: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x17[r], x66[r]));
							let t262 = clt_r(t261, lo(x17));
							let t263 = adc_r(hi(x17), hi(x66), t262);
							let t264 = cat_w(lo(t261), t263);
							x67 = t264;
							let t265: u64 = 8u64;
							let t266 = splat((t265) as u32);
							let t267 = add_r(lo(x67), t266);
							let t268 = clt_r(t267, lo(x67));
							let t269: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x67[(r + 8)], Z, t268[r]));
							let t270 = cat_w(lo(t267), t269);
							let t271 = cat_w(t253, t253);
							let t272: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t270[r], t271[r]));
							let t273: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t270[(r + 8)], t271[(r + 8)]));
							let t274 = cat_w(t272, t273);
							let t275: u64 = ((x0) as usize as u64);
							let t276 = splat((t275) as u32);
							let t277 = splat(((t275) >> 32) as u32);
							let t278 = add_r(t276, lo(t274));
							let t279 = clt_r(t278, t276);
							let t280 = adc_r(t277, hi(t274), t279);
							let t281 = cat_w(lo(t278), t280);
							let t282: [uint32x4_t; 8] = lo(t281);
							let t283: [uint32x4_t; 8] = hi(t281);
							let t284 = addrs(t282, t283, t253);
							let mut t285 = [Z; 8];
							t285 = ldj_u32(|j| (t284[j] as *const u8) as *const u8);
							x68 = t285;
							let t286 = cle_r(x68, x6);
							let t287: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t286[r]));
							x69 = t287;
							let t288 = splat(1u32);
							let t289 = add_r(x64, t288);
							x70 = t289;
							let t290 = cne_r(x69, t136);
							let mut t291 = [Z; 8];
							let t292 = and_r(t253, t290);
							let t293 = bic_r(t253, t290);
							{
								t291 = bsl_r(t292, x70, t291);
							}
							{
								t291 = bsl_r(t293, x18, t291);
							}
							x71 = t291;
							let t294 = cne_r(x69, t136);
							let mut t295 = [Z; 8];
							let t296 = and_r(t253, t294);
							let t297 = bic_r(t253, t294);
							{
								t295 = bsl_r(t296, x19, t295);
							}
							{
								t295 = bsl_r(t297, x64, t295);
							}
							x72 = t295;
							x73 = x71;
							x74 = x72;
							x18 = bsl_r(t253, x73, x18);
							x19 = bsl_r(t253, x74, x19);
							t249 = orr_r(t249, t253);
						}
						let t298 = bic_r(t246, t252);
						if any(&t298) {
							x75 = x18;
							x20 = bsl_r(t298, x75, x20);
							t247 = orr_r(t247, t298);
						}
					}
					let t299 = and_r(t151, live);
					if any(&t299) {
						let t300 = cat_w(lo(x20), [Z; 8]);
						x76 = bsl_w(t299, t300, x76);
						let t301: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x76[r]));
						let t302: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x76[(r + 8)]), vshrq_n_u32::<29>(x76[r])));
						let t303 = cat_w(t301, t302);
						x77 = bsl_w(t299, t303, x77);
						let t304: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x17[r], x77[r]));
						let t305 = clt_r(t304, lo(x17));
						let t306 = adc_r(hi(x17), hi(x77), t305);
						let t307 = cat_w(lo(t304), t306);
						x78 = bsl_w(t299, t307, x78);
						let t308: u64 = 4u64;
						let t309 = splat((t308) as u32);
						let t310 = add_r(lo(x78), t309);
						let t311 = clt_r(t310, lo(x78));
						let t312: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x78[(r + 8)], Z, t311[r]));
						let t313 = cat_w(lo(t310), t312);
						let t314 = cat_w(t299, t299);
						let t315: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t313[r], t314[r]));
						let t316: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t313[(r + 8)], t314[(r + 8)]));
						let t317 = cat_w(t315, t316);
						let t318: u64 = ((x0) as usize as u64);
						let t319 = splat((t318) as u32);
						let t320 = splat(((t318) >> 32) as u32);
						let t321 = add_r(t319, lo(t317));
						let t322 = clt_r(t321, t319);
						let t323 = adc_r(t320, hi(t317), t322);
						let t324 = cat_w(lo(t321), t323);
						let t325: [uint32x4_t; 8] = lo(t324);
						let t326: [uint32x4_t; 8] = hi(t324);
						let t327 = addrs(t325, t326, t299);
						let mut t328 = [Z; 8];
						t328 = ldj_u32(|j| (t327[j] as *const u8) as *const u8);
						x79 = bsl_r(t299, t328, x79);
						let t329 = cat_w(lo(x79), [Z; 8]);
						x80 = bsl_w(t299, t329, x80);
						let t330 = cat_w([Z; 8], lo(x80));
						x81 = bsl_w(t299, t330, x81);
						let t331: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x81[r], x13[r]));
						let t332: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x81[(r + 8)], x13[(r + 8)]));
						let t333 = cat_w(t331, t332);
						x82 = bsl_w(t299, t333, x82);
						x83 = bsl_w(t299, x82, x83);
						x16 = bsl_w(t299, x83, x16);
					}
				}
				let t334 = and_r(t151, live);
				if any(&t334) {
					x84 = bsl_w(t334, x16, x84);
					x15 = bsl_w(t334, x84, x15);
				}
			}
			let t335 = and_r(t151, live);
			if any(&t335) {
				x85 = bsl_w(t335, x15, x85);
				x11 = bsl_w(t335, x85, x11);
			}
		} else {
			let t336 = cat_w(t151, t151);
			let t337: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x10[r], t336[r]));
			let t338: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x10[(r + 8)], t336[(r + 8)]));
			let t339 = cat_w(t337, t338);
			let t340: u64 = ((x0) as usize as u64);
			let t341 = splat((t340) as u32);
			let t342 = splat(((t340) >> 32) as u32);
			let t343 = add_r(t341, lo(t339));
			let t344 = clt_r(t343, t341);
			let t345 = adc_r(t342, hi(t339), t344);
			let t346 = cat_w(lo(t343), t345);
			let t347: [uint32x4_t; 8] = lo(t346);
			let t348: [uint32x4_t; 8] = hi(t346);
			let t349 = addrs(t347, t348, t151);
			let mut t350 = [Z; 16];
			t350 = ldj_u64(|j| (t349[j] as *const u8) as *const u8);
			x86 = bsl_w(t151, t350, x86);
			x87 = bsl_w(t151, x86, x87);
			x11 = bsl_w(t151, x87, x11);
		}
		let t351 = and_r(t151, live);
		if any(&t351) {
			x88 = x11;
			x9 = bsl_w(t351, x88, x9);
		}
	}
	if any(&live) {
		res = bsl_w(live, x9, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_sg_shuffle_xor`.
#[inline(always)]
unsafe fn b37_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = words8(x0);
	let t1 = splat(((x1) & (31u32)));
	let t2 = words8(t1);
	let mut t3 = [0u32; 32];
	for j in 0..32 { let v: u32 = match Some((j ^ t2[j] as usize) & 31) { Some(s) if (4294967295u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	let t4 = regs8(t3);
	res = t4;
	return res;
}

/// `clif_rows_len`.
#[inline(always)]
unsafe fn b38_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64) -> u32 {
	let mut x2: u64 = 0;
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = 0u64;
	x2 = x1;
	x3 = (x0.wrapping_add(x2 as usize) as *const u32).read_unaligned();
	res = x3;
	return res;
}

/// `ukl_clz64`.
#[inline(always)]
unsafe fn b39_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqzq_u32(x0[(r + 8)]), vaddq_u32(vclzq_u32(x0[r]), vdupq_n_u32(32)), vclzq_u32(x0[(r + 8)])));
	res = t0;
	return res;
}

/// `clif_col_sealed`.
#[inline]
unsafe fn b40_sll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 16];
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 16];
	let mut x10 = [Z; 16];
	let mut x11 = [Z; 16];
	let mut x12 = [Z; 16];
	let mut x13 = [Z; 16];
	let mut x14 = [Z; 16];
	let mut x15 = [Z; 16];
	let mut x16 = [Z; 16];
	let mut x17 = [Z; 16];
	let mut x18 = [Z; 16];
	let mut x19 = [Z; 16];
	let mut x20 = [Z; 16];
	let mut x21 = [Z; 16];
	let mut x22 = [Z; 16];
	let mut x23 = [Z; 16];
	let mut x24 = [Z; 16];
	let mut x25 = [Z; 16];
	let mut x26 = [Z; 16];
	let mut x27 = [Z; 8];
	let mut x28: u64 = 0;
	let mut x29 = [Z; 16];
	let mut x30 = [Z; 16];
	let mut x31 = [Z; 8];
	let mut x32: u64 = 0;
	let mut x33 = [Z; 8];
	let mut x34 = [Z; 16];
	let mut x35 = [Z; 8];
	let mut x36 = [Z; 16];
	let mut x37 = [Z; 16];
	let mut x38 = [Z; 16];
	let mut x39 = [Z; 16];
	let mut x40 = [Z; 8];
	let mut x41 = [Z; 16];
	let mut x42 = [Z; 16];
	let mut x43 = [Z; 16];
	let mut x44 = [Z; 16];
	let mut x45 = [Z; 16];
	let mut x46 = [Z; 16];
	let mut x47 = [Z; 16];
	let mut x48 = [Z; 16];
	let mut x49 = [Z; 16];
	let mut x50 = [Z; 16];
	let mut x51 = [Z; 16];
	let mut x52 = [Z; 16];
	let mut x53 = [Z; 16];
	let mut x54 = [Z; 16];
	let mut x55 = [Z; 16];
	let mut x56 = [Z; 8];
	let mut x57 = [Z; 16];
	let mut x58 = [Z; 16];
	let mut x59 = [Z; 16];
	let mut x60 = [Z; 16];
	let mut x61 = [Z; 16];
	let mut x62 = [Z; 16];
	let mut x63 = [Z; 8];
	let mut x64: u64 = 0;
	let mut x65: u64 = 0;
	let mut x66 = [Z; 16];
	let mut x67 = [Z; 16];
	let mut x68 = [Z; 16];
	let mut x69 = [Z; 16];
	let mut x70 = [Z; 16];
	let mut x71 = [Z; 16];
	let mut x72 = [Z; 16];
	let mut x73 = [Z; 16];
	let mut x74 = [Z; 16];
	let mut x75 = [Z; 16];
	let mut x76 = [Z; 16];
	let mut x77 = [Z; 16];
	let mut x78 = [Z; 16];
	let mut x79 = [Z; 16];
	let mut x80 = [Z; 16];
	let mut x81 = [Z; 16];
	let mut x82 = [Z; 16];
	let mut x83 = [Z; 8];
	let mut x84 = [Z; 8];
	let mut x85: u64 = 0;
	let mut x86 = [Z; 16];
	let mut x87 = [Z; 16];
	let mut x88 = [Z; 8];
	let mut x89: u64 = 0;
	let mut x90 = [Z; 8];
	let mut x91 = [Z; 16];
	let mut x92 = [Z; 8];
	let mut x93 = [Z; 16];
	let mut x94 = [Z; 16];
	let mut x95 = [Z; 16];
	let mut x96 = [Z; 16];
	let mut x97: u64 = 0;
	let mut x98: u64 = 0;
	let mut x99 = [Z; 16];
	let mut x100 = [Z; 8];
	let mut x101 = [Z; 16];
	let mut x102 = [Z; 16];
	let mut x103 = [Z; 16];
	let mut x104 = [Z; 16];
	let mut x105 = [Z; 16];
	let mut x106 = [Z; 16];
	let mut x107 = [Z; 16];
	let mut x108 = [Z; 16];
	let mut x109 = [Z; 16];
	let mut x110 = [Z; 16];
	let mut x111 = [Z; 16];
	let mut x112 = [Z; 16];
	let mut x113 = [Z; 16];
	let mut x114 = [Z; 16];
	let mut x115 = [Z; 16];
	let mut x116 = [Z; 8];
	let mut x117 = [Z; 16];
	let mut x118 = [Z; 16];
	let mut x119 = [Z; 16];
	let mut x120 = [Z; 16];
	let mut x121 = [Z; 16];
	let mut x122 = [Z; 16];
	let mut x123 = [Z; 16];
	let mut x124 = [Z; 16];
	let mut x125 = [Z; 16];
	let mut x126 = [Z; 16];
	let mut x127 = [Z; 16];
	let mut x128 = [Z; 16];
	let mut x129 = [Z; 16];
	let mut x130 = [Z; 16];
	let mut x131 = [Z; 16];
	let mut x132 = [Z; 16];
	let mut x133 = [Z; 16];
	let mut x134 = [Z; 16];
	let mut x135 = [Z; 16];
	let mut x136 = [Z; 16];
	let mut x137 = [Z; 8];
	let mut x138 = [Z; 8];
	let mut x139 = [Z; 16];
	let mut x140: u64 = 0;
	let mut x141 = [Z; 16];
	let mut x142 = [Z; 16];
	let mut x143 = [Z; 8];
	let mut x144: u64 = 0;
	let mut x145 = [Z; 16];
	let mut x146 = [Z; 16];
	let mut x147 = [Z; 16];
	let mut x148 = [Z; 16];
	let mut x149 = [Z; 16];
	let mut x150 = [Z; 16];
	let mut x151 = [Z; 16];
	let mut x152 = [Z; 16];
	let mut x153 = [Z; 16];
	let mut x154 = [Z; 16];
	let mut x155 = [Z; 16];
	let mut x156 = [Z; 16];
	let mut x157 = [Z; 16];
	let mut x158 = [Z; 16];
	let mut x159 = [Z; 8];
	let mut x160 = [Z; 16];
	let mut x161 = [Z; 16];
	let mut x162 = [Z; 16];
	let mut x163 = [Z; 16];
	let mut x164 = [Z; 16];
	let mut x165 = [Z; 16];
	let mut x166 = [Z; 16];
	let mut x167 = [Z; 16];
	let mut x168 = [Z; 16];
	let mut x169 = [Z; 16];
	let mut x170 = [Z; 16];
	let mut x171 = [Z; 16];
	let mut x172 = [Z; 16];
	let mut x173 = [Z; 16];
	let mut x174 = [Z; 16];
	let mut x175 = [Z; 16];
	let mut x176 = [Z; 16];
	let mut x177 = [Z; 16];
	let mut x178 = [Z; 16];
	let mut x179 = [Z; 16];
	let mut x180 = [Z; 8];
	let mut x181 = [Z; 16];
	let mut x182: u64 = 0;
	let mut x183 = [Z; 16];
	let mut x184 = [Z; 16];
	let mut x185 = [Z; 8];
	let mut x186: u64 = 0;
	let mut x187 = [Z; 16];
	let mut x188 = [Z; 8];
	let mut x189 = [Z; 16];
	let mut x190 = [Z; 8];
	let mut x191 = [Z; 16];
	let mut x192 = [Z; 16];
	let mut x193 = [Z; 16];
	let mut x194 = [Z; 16];
	let mut x195 = [Z; 16];
	let mut x196 = [Z; 16];
	let mut x197 = [Z; 16];
	let mut x198 = [Z; 16];
	let mut x199 = [Z; 16];
	let mut x200 = [Z; 16];
	let mut x201 = [Z; 16];
	let mut x202 = [Z; 16];
	let mut x203 = [Z; 16];
	let mut x204 = [Z; 16];
	let mut x205 = [Z; 16];
	let mut x206 = [Z; 16];
	let mut x207 = [Z; 16];
	let mut x208 = [Z; 16];
	let mut x209 = [Z; 16];
	let mut x210 = [Z; 16];
	let mut x211 = [Z; 16];
	let mut x212 = [Z; 16];
	let mut x213 = [Z; 16];
	let mut x214 = [Z; 16];
	let mut x215 = [Z; 16];
	let mut x216 = [Z; 16];
	let mut x217 = [Z; 16];
	let mut x218 = [Z; 16];
	let mut x219 = [Z; 16];
	let mut x220 = [Z; 16];
	let mut x221 = [Z; 16];
	let mut x222 = [Z; 16];
	let mut x223 = [Z; 16];
	let mut x224 = [Z; 16];
	let mut x225 = [Z; 16];
	let mut x226 = [Z; 16];
	let mut x227 = [Z; 16];
	let mut x228 = [Z; 16];
	let mut x229 = [Z; 16];
	let mut x230 = [Z; 16];
	let mut x231 = [Z; 16];
	let mut x232 = [Z; 16];
	let mut x233 = [Z; 16];
	let mut x234: u64 = 0;
	let mut x235 = [Z; 16];
	let mut x236 = [Z; 16];
	let mut x237 = [Z; 8];
	let mut x238: u64 = 0;
	let mut x239 = [Z; 16];
	let mut x240 = [Z; 16];
	let mut x241 = [Z; 16];
	let mut x242 = [Z; 16];
	let mut x243 = [Z; 16];
	let mut x244 = [Z; 16];
	let mut x245 = [Z; 16];
	let mut x246 = [Z; 16];
	let mut x247 = [Z; 16];
	let mut x248 = [Z; 16];
	let mut x249 = [Z; 16];
	let mut x250 = [Z; 16];
	let mut x251 = [Z; 16];
	let mut x252 = [Z; 16];
	let mut x253 = [Z; 16];
	let mut x254 = [Z; 16];
	let mut x255 = [Z; 16];
	let mut x256 = [Z; 16];
	let mut x257 = [Z; 16];
	let mut x258 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x3 = t0;
	let t1 = [Z; 8];
	x4 = t1;
	x5 = t0;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t0;
	x14 = t0;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t0;
	x19 = t0;
	x20 = t0;
	x21 = t0;
	x22 = t0;
	x23 = t0;
	x24 = t0;
	x25 = t0;
	x26 = t0;
	x3 = x1;
	x4 = x2;
	let t2 = cat_w(lo(x4), [Z; 8]);
	x5 = t2;
	let t3 = cat_w(live, live);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x3[r], t3[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x3[(r + 8)], t3[(r + 8)]));
	let t6 = cat_w(t4, t5);
	let t7: u64 = ((x0) as usize as u64);
	let t8 = splat((t7) as u32);
	let t9 = splat(((t7) >> 32) as u32);
	let t10 = add_r(t8, lo(t6));
	let t11 = clt_r(t10, t8);
	let t12 = adc_r(t9, hi(t6), t11);
	let t13 = cat_w(lo(t10), t12);
	let t14: [uint32x4_t; 8] = lo(t13);
	let t15: [uint32x4_t; 8] = hi(t13);
	let t16 = addrs(t14, t15, live);
	let mut t17 = [Z; 8];
	t17 = ldj_u32(|j| (t16[j] as *const u8) as *const u8);
	x6 = t17;
	let t18: u64 = 4u64;
	let t19 = splat((t18) as u32);
	let t20 = add_r(lo(x3), t19);
	let t21 = clt_r(t20, lo(x3));
	let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t21[r]));
	let t23 = cat_w(lo(t20), t22);
	let t24 = cat_w(live, live);
	let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t23[r], t24[r]));
	let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t23[(r + 8)], t24[(r + 8)]));
	let t27 = cat_w(t25, t26);
	let t28: u64 = ((x0) as usize as u64);
	let t29 = splat((t28) as u32);
	let t30 = splat(((t28) >> 32) as u32);
	let t31 = add_r(t29, lo(t27));
	let t32 = clt_r(t31, t29);
	let t33 = adc_r(t30, hi(t27), t32);
	let t34 = cat_w(lo(t31), t33);
	let t35: [uint32x4_t; 8] = lo(t34);
	let t36: [uint32x4_t; 8] = hi(t34);
	let t37 = addrs(t35, t36, live);
	let mut t38 = [Z; 8];
	t38 = ldj_u32(|j| (t37[j] as *const u8) as *const u8);
	x27 = t38;
	let t39 = cat_w(lo(x27), [Z; 8]);
	x7 = t39;
	let t40: u64 = 24u64;
	let t41 = splat((t40) as u32);
	let t42 = add_r(lo(x3), t41);
	let t43 = clt_r(t42, lo(x3));
	let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t43[r]));
	let t45 = cat_w(lo(t42), t44);
	let t46 = cat_w(live, live);
	let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t45[r], t46[r]));
	let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t45[(r + 8)], t46[(r + 8)]));
	let t49 = cat_w(t47, t48);
	let t50: u64 = ((x0) as usize as u64);
	let t51 = splat((t50) as u32);
	let t52 = splat(((t50) >> 32) as u32);
	let t53 = add_r(t51, lo(t49));
	let t54 = clt_r(t53, t51);
	let t55 = adc_r(t52, hi(t49), t54);
	let t56 = cat_w(lo(t53), t55);
	let t57: [uint32x4_t; 8] = lo(t56);
	let t58: [uint32x4_t; 8] = hi(t56);
	let t59 = addrs(t57, t58, live);
	let mut t60 = [Z; 16];
	t60 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
	x8 = t60;
	x28 = 1u64;
	let t61: [uint32x4_t; 8] = lo(x7);
	let t62 = splat(63u32);
	let t63 = and_r(t61, t62);
	let t64: u64 = x28;
	let t65 = splat((t64) as u32);
	let t66 = splat(((t64) >> 32) as u32);
	let t67: [uint32x4_t; 8] = lo(t63);
	let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t67[r], vdupq_n_u32(63)));
	let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t65[r], vreinterpretq_s32_u32(t68[r])));
	let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t66[r], vreinterpretq_s32_u32(t68[r])), vshlq_u32(t65[r], vsubq_s32(vreinterpretq_s32_u32(t68[r]), vdupq_n_s32(32)))));
	let t71 = cat_w(t69, t70);
	x29 = t71;
	let t72: u64 = 18446744073709551615u64;
	let t73 = splat((t72) as u32);
	let t74 = splat(((t72) >> 32) as u32);
	let t75 = add_r(lo(x29), t73);
	let t76 = clt_r(t75, lo(x29));
	let t77 = adc_r(hi(x29), t74, t76);
	let t78 = cat_w(lo(t75), t77);
	x30 = t78;
	let t79: u64 = 64u64;
	let t80 = splat((t79) as u32);
	let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x7[r], x7[(r + 8)], t80[r], Z));
	let t82 = mvn_r(t81);
	let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t82[r]));
	x31 = t83;
	x32 = 18446744073709551615u64;
	let t84 = splat(((0i32) as u32));
	let t85 = cne_r(x31, t84);
	let mut t86 = [Z; 16];
	let t87 = and_r(live, t85);
	let t88 = bic_r(live, t85);
	{
		let t89 = splat64(x32);
		t86 = bsl_w(t87, t89, t86);
	}
	{
		t86 = bsl_w(t88, x30, t86);
	}
	x9 = t86;
	let t90 = ceq_r(x6, t1);
	let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t90[r]));
	x33 = t91;
	let t92 = cne_r(x33, t84);
	let t93 = and_r(live, t92);
	if any(&t93) {
		x34 = x8;
		x10 = bsl_w(t93, x34, x10);
	}
	let t94 = bic_r(live, t92);
	if any(&t94) {
		let t95: u64 = 48u64;
		let t96 = splat((t95) as u32);
		let t97 = add_r(lo(x3), t96);
		let t98 = clt_r(t97, lo(x3));
		let t99: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t98[r]));
		let t100 = cat_w(lo(t97), t99);
		let t101 = cat_w(t94, t94);
		let t102: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t100[r], t101[r]));
		let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t100[(r + 8)], t101[(r + 8)]));
		let t104 = cat_w(t102, t103);
		let t105: u64 = ((x0) as usize as u64);
		let t106 = splat((t105) as u32);
		let t107 = splat(((t105) >> 32) as u32);
		let t108 = add_r(t106, lo(t104));
		let t109 = clt_r(t108, t106);
		let t110 = adc_r(t107, hi(t104), t109);
		let t111 = cat_w(lo(t108), t110);
		let t112: [uint32x4_t; 8] = lo(t111);
		let t113: [uint32x4_t; 8] = hi(t111);
		let t114 = addrs(t112, t113, t94);
		let mut t115 = [Z; 8];
		t115 = ldj_u32(|j| (t114[j] as *const u8) as *const u8);
		x35 = t115;
		let t116: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x35[r]))));
		let t117 = cat_w(lo(x35), lo(t116));
		x36 = t117;
		let t118: u64 = 48u64;
		let t119 = splat((t118) as u32);
		let t120 = add_r(lo(x3), t119);
		let t121 = clt_r(t120, lo(x3));
		let t122: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t121[r]));
		let t123 = cat_w(lo(t120), t122);
		x37 = t123;
		let t124: u64 = 18446744073709551608u64;
		let t125 = splat((t124) as u32);
		let t126 = splat(((t124) >> 32) as u32);
		let t127 = and_r(lo(x37), t125);
		let t128 = and_r(hi(x37), t126);
		let t129 = cat_w(t127, t128);
		x38 = t129;
		let t130: u64 = 8u64;
		let t131 = splat((t130) as u32);
		let t132 = mulhi_r(lo(x36), t131);
		let t133 = mul_r(lo(x36), t131);
		let t134 = mla_r(t132, t131, hi(x36));
		let t135 = cat_w(t133, t134);
		x39 = t135;
		let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x38[r], x39[r]));
		let t137 = clt_r(t136, lo(x38));
		let t138 = adc_r(hi(x38), hi(x39), t137);
		let t139 = cat_w(lo(t136), t138);
		x11 = bsl_w(t94, t139, x11);
		let t140 = splat(1u32);
		let t141 = ceq_r(x6, t140);
		let t142: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t141[r]));
		x40 = t142;
		let t143 = cne_r(x40, t84);
		let t144 = and_r(t94, t143);
		if any(&t144) {
			let t145: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x5[r], x7[r]));
			let t146: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x5[r], x7[r]));
			let t147: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t145[r], x5[r], x7[(r + 8)]), x7[r], x5[(r + 8)]));
			let t148 = cat_w(t146, t147);
			x41 = t148;
			let t149: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x41[r]), vshlq_n_u32::<26>(x41[(r + 8)])));
			let t150: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x41[(r + 8)]));
			let t151 = cat_w(t149, t150);
			x42 = t151;
			let t152: u64 = 63u64;
			let t153 = splat((t152) as u32);
			let t154 = and_r(lo(x41), t153);
			let t155 = cat_w(lo(t154), [Z; 8]);
			x43 = t155;
			let t156: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x42[r]));
			let t157: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x42[(r + 8)]), vshrq_n_u32::<29>(x42[r])));
			let t158 = cat_w(t156, t157);
			x44 = t158;
			let t159: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x11[r], x44[r]));
			let t160 = clt_r(t159, lo(x11));
			let t161 = adc_r(hi(x11), hi(x44), t160);
			let t162 = cat_w(lo(t159), t161);
			x45 = t162;
			let t163 = cat_w(t144, t144);
			let t164: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x45[r], t163[r]));
			let t165: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x45[(r + 8)], t163[(r + 8)]));
			let t166 = cat_w(t164, t165);
			let t167: u64 = ((x0) as usize as u64);
			let t168 = splat((t167) as u32);
			let t169 = splat(((t167) >> 32) as u32);
			let t170 = add_r(t168, lo(t166));
			let t171 = clt_r(t170, t168);
			let t172 = adc_r(t169, hi(t166), t171);
			let t173 = cat_w(lo(t170), t172);
			let t174: [uint32x4_t; 8] = lo(t173);
			let t175: [uint32x4_t; 8] = hi(t173);
			let t176 = addrs(t174, t175, t144);
			let mut t177 = [Z; 16];
			t177 = ldj_u64(|j| (t176[j] as *const u8) as *const u8);
			x46 = t177;
			let t178: u64 = 8u64;
			let t179 = splat((t178) as u32);
			let t180 = add_r(lo(x45), t179);
			let t181 = clt_r(t180, lo(x45));
			let t182: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x45[(r + 8)], Z, t181[r]));
			let t183 = cat_w(lo(t180), t182);
			let t184 = cat_w(t144, t144);
			let t185: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t183[r], t184[r]));
			let t186: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t183[(r + 8)], t184[(r + 8)]));
			let t187 = cat_w(t185, t186);
			let t188: u64 = ((x0) as usize as u64);
			let t189 = splat((t188) as u32);
			let t190 = splat(((t188) >> 32) as u32);
			let t191 = add_r(t189, lo(t187));
			let t192 = clt_r(t191, t189);
			let t193 = adc_r(t190, hi(t187), t192);
			let t194 = cat_w(lo(t191), t193);
			let t195: [uint32x4_t; 8] = lo(t194);
			let t196: [uint32x4_t; 8] = hi(t194);
			let t197 = addrs(t195, t196, t144);
			let mut t198 = [Z; 16];
			t198 = ldj_u64(|j| (t197[j] as *const u8) as *const u8);
			x47 = t198;
			let t199: [uint32x4_t; 8] = lo(x43);
			let t200 = and_r(t199, t62);
			let t201: [uint32x4_t; 8] = lo(t200);
			let t202: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t201[r], vdupq_n_u32(63)));
			let t203: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x46[r], vnegq_s32(vreinterpretq_s32_u32(t202[r]))), vshlq_u32(x46[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t202[r])))));
			let t204: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x46[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t202[r]))));
			let t205 = cat_w(t203, t204);
			x48 = t205;
			let t206: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x47[r]));
			let t207: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x47[(r + 8)]), vshrq_n_u32::<31>(x47[r])));
			let t208 = cat_w(t206, t207);
			x49 = t208;
			let t209: u64 = 63u64;
			let t210 = splat((t209) as u32);
			let t211 = clt_r(t210, lo(x43));
			let t212 = sub_r(t210, lo(x43));
			let t213: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x43[(r + 8)], t211[r]));
			let t214 = cat_w(t212, t213);
			x50 = t214;
			let t215: [uint32x4_t; 8] = lo(x50);
			let t216 = and_r(t215, t62);
			let t217: [uint32x4_t; 8] = lo(t216);
			let t218: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t217[r], vdupq_n_u32(63)));
			let t219: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x49[r], vreinterpretq_s32_u32(t218[r])));
			let t220: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x49[(r + 8)], vreinterpretq_s32_u32(t218[r])), vshlq_u32(x49[r], vsubq_s32(vreinterpretq_s32_u32(t218[r]), vdupq_n_s32(32)))));
			let t221 = cat_w(t219, t220);
			x51 = t221;
			let t222: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x48[r], x51[r]));
			let t223: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x48[(r + 8)], x51[(r + 8)]));
			let t224 = cat_w(t222, t223);
			x52 = t224;
			let t225: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x52[r], x9[r]));
			let t226: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x52[(r + 8)], x9[(r + 8)]));
			let t227 = cat_w(t225, t226);
			x53 = t227;
			let t228: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x53[r]));
			let t229 = clt_r(t228, lo(x8));
			let t230 = adc_r(hi(x8), hi(x53), t229);
			let t231 = cat_w(lo(t228), t230);
			x54 = t231;
			x55 = x54;
			x12 = bsl_w(t144, x55, x12);
		}
		let t232 = bic_r(t94, t143);
		if any(&t232) {
			let t233 = splat(3u32);
			let t234 = ceq_r(x6, t233);
			let t235: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t234[r]));
			x56 = t235;
			let t236 = cne_r(x56, t84);
			let t237 = and_r(t232, t236);
			if any(&t237) {
				let t238: u64 = 32u64;
				let t239 = splat((t238) as u32);
				let t240 = add_r(lo(x3), t239);
				let t241 = clt_r(t240, lo(x3));
				let t242: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t241[r]));
				let t243 = cat_w(lo(t240), t242);
				let t244 = cat_w(t237, t237);
				let t245: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t243[r], t244[r]));
				let t246: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t243[(r + 8)], t244[(r + 8)]));
				let t247 = cat_w(t245, t246);
				let t248: u64 = ((x0) as usize as u64);
				let t249 = splat((t248) as u32);
				let t250 = splat(((t248) >> 32) as u32);
				let t251 = add_r(t249, lo(t247));
				let t252 = clt_r(t251, t249);
				let t253 = adc_r(t250, hi(t247), t252);
				let t254 = cat_w(lo(t251), t253);
				let t255: [uint32x4_t; 8] = lo(t254);
				let t256: [uint32x4_t; 8] = hi(t254);
				let t257 = addrs(t255, t256, t237);
				let mut t258 = [Z; 16];
				t258 = ldj_u64(|j| (t257[j] as *const u8) as *const u8);
				x57 = t258;
				let t259: u64 = 40u64;
				let t260 = splat((t259) as u32);
				let t261 = add_r(lo(x3), t260);
				let t262 = clt_r(t261, lo(x3));
				let t263: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t262[r]));
				let t264 = cat_w(lo(t261), t263);
				let t265 = cat_w(t237, t237);
				let t266: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t264[r], t265[r]));
				let t267: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t264[(r + 8)], t265[(r + 8)]));
				let t268 = cat_w(t266, t267);
				let t269: u64 = ((x0) as usize as u64);
				let t270 = splat((t269) as u32);
				let t271 = splat(((t269) >> 32) as u32);
				let t272 = add_r(t270, lo(t268));
				let t273 = clt_r(t272, t270);
				let t274 = adc_r(t271, hi(t268), t273);
				let t275 = cat_w(lo(t272), t274);
				let t276: [uint32x4_t; 8] = lo(t275);
				let t277: [uint32x4_t; 8] = hi(t275);
				let t278 = addrs(t276, t277, t237);
				let mut t279 = [Z; 16];
				t279 = ldj_u64(|j| (t278[j] as *const u8) as *const u8);
				x14 = bsl_w(t237, t279, x14);
				let t280 = vdupq_n_s32(((((16i64) as u32)) & 63) as i32);
				let t281: [uint32x4_t; 8] = [vcgeq_s32(t280, vdupq_n_s32(32)), vcgeq_s32(t280, vdupq_n_s32(32)), vcgeq_s32(t280, vdupq_n_s32(32)), vcgeq_s32(t280, vdupq_n_s32(32)), vcgeq_s32(t280, vdupq_n_s32(32)), vcgeq_s32(t280, vdupq_n_s32(32)), vcgeq_s32(t280, vdupq_n_s32(32)), vcgeq_s32(t280, vdupq_n_s32(32))];
				let t282: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(t281[r], vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x57[(r + 8)]), vsubq_s32(vdupq_n_s32(32), t280))), vorrq_u32(vshlq_u32(x57[r], vnegq_s32(t280)), vshlq_u32(x57[(r + 8)], vsubq_s32(vdupq_n_s32(32), t280)))));
				let t283: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x57[(r + 8)]), vnegq_s32(t280))));
				let t284 = cat_w(t282, t283);
				x58 = t284;
				let t285: u64 = 65535u64;
				let t286 = splat((t285) as u32);
				let t287 = and_r(lo(x57), t286);
				let t288 = cat_w(lo(t287), [Z; 8]);
				x59 = t288;
				let t289: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x5[r], x58[r]));
				let t290: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x5[r], x58[r]));
				let t291: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t289[r], x5[r], x58[(r + 8)]), x58[r], x5[(r + 8)]));
				let t292 = cat_w(t290, t291);
				x60 = t292;
				let t293: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x5[r], x59[r]));
				let t294: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x5[r], x59[r]));
				let t295: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t293[r], x5[r], x59[(r + 8)]), x59[r], x5[(r + 8)]));
				let t296 = cat_w(t294, t295);
				x61 = t296;
				let t297: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<16>(x61[r]), vshlq_n_u32::<16>(x61[(r + 8)])));
				let t298: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<16>(x61[(r + 8)]));
				let t299 = cat_w(t297, t298);
				x62 = t299;
				let t300: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x60[r], x62[r]));
				let t301 = clt_r(t300, lo(x60));
				let t302 = adc_r(hi(x60), hi(x62), t301);
				let t303 = cat_w(lo(t300), t302);
				x15 = bsl_w(t237, t303, x15);
				let t304: u64 = 0u64;
				let t305 = splat((t304) as u32);
				let t306: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x7[r], x7[(r + 8)], t305[r], Z));
				let t307: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t306[r]));
				x63 = t307;
				let t308: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x5[r], x7[r]));
				let t309: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x5[r], x7[r]));
				let t310: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t308[r], x5[r], x7[(r + 8)]), x7[r], x5[(r + 8)]));
				let t311 = cat_w(t309, t310);
				x16 = bsl_w(t237, t311, x16);
				let t312 = cne_r(x63, t84);
				let t313 = and_r(t237, t312);
				{
					x64 = 0u64;
					x65 = x64;
					let t314 = splat64(x65);
					x17 = bsl_w(t313, t314, x17);
				}
				let t315 = bic_r(t237, t312);
				{
					let t316: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x16[r]), vshlq_n_u32::<26>(x16[(r + 8)])));
					let t317: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x16[(r + 8)]));
					let t318 = cat_w(t316, t317);
					x66 = t318;
					let t319: u64 = 63u64;
					let t320 = splat((t319) as u32);
					let t321 = and_r(lo(x16), t320);
					let t322 = cat_w(lo(t321), [Z; 8]);
					x67 = t322;
					let t323: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x66[r]));
					let t324: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x66[(r + 8)]), vshrq_n_u32::<29>(x66[r])));
					let t325 = cat_w(t323, t324);
					x68 = t325;
					let t326: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x11[r], x68[r]));
					let t327 = clt_r(t326, lo(x11));
					let t328 = adc_r(hi(x11), hi(x68), t327);
					let t329 = cat_w(lo(t326), t328);
					x69 = t329;
					let t330 = cat_w(t315, t315);
					let t331: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x69[r], t330[r]));
					let t332: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x69[(r + 8)], t330[(r + 8)]));
					let t333 = cat_w(t331, t332);
					let t334: u64 = ((x0) as usize as u64);
					let t335 = splat((t334) as u32);
					let t336 = splat(((t334) >> 32) as u32);
					let t337 = add_r(t335, lo(t333));
					let t338 = clt_r(t337, t335);
					let t339 = adc_r(t336, hi(t333), t338);
					let t340 = cat_w(lo(t337), t339);
					let t341: [uint32x4_t; 8] = lo(t340);
					let t342: [uint32x4_t; 8] = hi(t340);
					let t343 = addrs(t341, t342, t315);
					let mut t344 = [Z; 16];
					t344 = ldj_u64(|j| (t343[j] as *const u8) as *const u8);
					x70 = t344;
					let t345: u64 = 8u64;
					let t346 = splat((t345) as u32);
					let t347 = add_r(lo(x69), t346);
					let t348 = clt_r(t347, lo(x69));
					let t349: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x69[(r + 8)], Z, t348[r]));
					let t350 = cat_w(lo(t347), t349);
					let t351 = cat_w(t315, t315);
					let t352: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t350[r], t351[r]));
					let t353: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t350[(r + 8)], t351[(r + 8)]));
					let t354 = cat_w(t352, t353);
					let t355: u64 = ((x0) as usize as u64);
					let t356 = splat((t355) as u32);
					let t357 = splat(((t355) >> 32) as u32);
					let t358 = add_r(t356, lo(t354));
					let t359 = clt_r(t358, t356);
					let t360 = adc_r(t357, hi(t354), t359);
					let t361 = cat_w(lo(t358), t360);
					let t362: [uint32x4_t; 8] = lo(t361);
					let t363: [uint32x4_t; 8] = hi(t361);
					let t364 = addrs(t362, t363, t315);
					let mut t365 = [Z; 16];
					t365 = ldj_u64(|j| (t364[j] as *const u8) as *const u8);
					x71 = t365;
					let t366: [uint32x4_t; 8] = lo(x67);
					let t367 = and_r(t366, t62);
					let t368: [uint32x4_t; 8] = lo(t367);
					let t369: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t368[r], vdupq_n_u32(63)));
					let t370: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x70[r], vnegq_s32(vreinterpretq_s32_u32(t369[r]))), vshlq_u32(x70[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t369[r])))));
					let t371: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x70[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t369[r]))));
					let t372 = cat_w(t370, t371);
					x72 = t372;
					let t373: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x71[r]));
					let t374: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x71[(r + 8)]), vshrq_n_u32::<31>(x71[r])));
					let t375 = cat_w(t373, t374);
					x73 = t375;
					let t376: u64 = 63u64;
					let t377 = splat((t376) as u32);
					let t378 = clt_r(t377, lo(x67));
					let t379 = sub_r(t377, lo(x67));
					let t380: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x67[(r + 8)], t378[r]));
					let t381 = cat_w(t379, t380);
					x74 = t381;
					let t382: [uint32x4_t; 8] = lo(x74);
					let t383 = and_r(t382, t62);
					let t384: [uint32x4_t; 8] = lo(t383);
					let t385: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t384[r], vdupq_n_u32(63)));
					let t386: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x73[r], vreinterpretq_s32_u32(t385[r])));
					let t387: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x73[(r + 8)], vreinterpretq_s32_u32(t385[r])), vshlq_u32(x73[r], vsubq_s32(vreinterpretq_s32_u32(t385[r]), vdupq_n_s32(32)))));
					let t388 = cat_w(t386, t387);
					x75 = t388;
					let t389: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x72[r], x75[r]));
					let t390: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x72[(r + 8)], x75[(r + 8)]));
					let t391 = cat_w(t389, t390);
					x76 = t391;
					let t392: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x76[r], x9[r]));
					let t393: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x76[(r + 8)], x9[(r + 8)]));
					let t394 = cat_w(t392, t393);
					x77 = t394;
					x78 = x77;
					x17 = bsl_w(t315, x78, x17);
				}
				let t395: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x15[r]));
				let t396 = clt_r(t395, lo(x8));
				let t397 = adc_r(hi(x8), hi(x15), t396);
				let t398 = cat_w(lo(t395), t397);
				x79 = t398;
				let t399: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x79[r], x14[r]));
				let t400 = clt_r(t399, lo(x79));
				let t401 = adc_r(hi(x79), hi(x14), t400);
				let t402 = cat_w(lo(t399), t401);
				x80 = t402;
				let t403: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x80[r], x17[r]));
				let t404 = clt_r(t403, lo(x80));
				let t405 = adc_r(hi(x80), hi(x17), t404);
				let t406 = cat_w(lo(t403), t405);
				x81 = t406;
				x82 = x81;
				x13 = bsl_w(t237, x82, x13);
			}
			let t407 = bic_r(t232, t236);
			if any(&t407) {
				let t408 = splat(2u32);
				let t409 = ceq_r(x6, t408);
				let t410: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t409[r]));
				x83 = t410;
				let t411 = cne_r(x83, t84);
				let t412 = and_r(t407, t411);
				if any(&t412) {
					let t413: u64 = 12u64;
					let t414 = splat((t413) as u32);
					let t415 = add_r(lo(x3), t414);
					let t416 = clt_r(t415, lo(x3));
					let t417: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t416[r]));
					let t418 = cat_w(lo(t415), t417);
					let t419 = cat_w(t412, t412);
					let t420: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t418[r], t419[r]));
					let t421: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t418[(r + 8)], t419[(r + 8)]));
					let t422 = cat_w(t420, t421);
					let t423: u64 = ((x0) as usize as u64);
					let t424 = splat((t423) as u32);
					let t425 = splat(((t423) >> 32) as u32);
					let t426 = add_r(t424, lo(t422));
					let t427 = clt_r(t426, t424);
					let t428 = adc_r(t425, hi(t422), t427);
					let t429 = cat_w(lo(t426), t428);
					let t430: [uint32x4_t; 8] = lo(t429);
					let t431: [uint32x4_t; 8] = hi(t429);
					let t432 = addrs(t430, t431, t412);
					let mut t433 = [Z; 8];
					t433 = ldj_u32(|j| (t432[j] as *const u8) as *const u8);
					x84 = t433;
					let t434 = cat_w(lo(x84), [Z; 8]);
					x19 = bsl_w(t412, t434, x19);
					x85 = 1u64;
					let t435: [uint32x4_t; 8] = lo(x19);
					let t436 = and_r(t435, t62);
					let t437: u64 = x85;
					let t438 = splat((t437) as u32);
					let t439 = splat(((t437) >> 32) as u32);
					let t440: [uint32x4_t; 8] = lo(t436);
					let t441: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t440[r], vdupq_n_u32(63)));
					let t442: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t438[r], vreinterpretq_s32_u32(t441[r])));
					let t443: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t439[r], vreinterpretq_s32_u32(t441[r])), vshlq_u32(t438[r], vsubq_s32(vreinterpretq_s32_u32(t441[r]), vdupq_n_s32(32)))));
					let t444 = cat_w(t442, t443);
					x86 = t444;
					let t445: u64 = 18446744073709551615u64;
					let t446 = splat((t445) as u32);
					let t447 = splat(((t445) >> 32) as u32);
					let t448 = add_r(lo(x86), t446);
					let t449 = clt_r(t448, lo(x86));
					let t450 = adc_r(hi(x86), t447, t449);
					let t451 = cat_w(lo(t448), t450);
					x87 = t451;
					let t452: u64 = 64u64;
					let t453 = splat((t452) as u32);
					let t454: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x19[r], x19[(r + 8)], t453[r], Z));
					let t455 = mvn_r(t454);
					let t456: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t455[r]));
					x88 = t456;
					x89 = 18446744073709551615u64;
					let t457 = cne_r(x88, t84);
					let mut t458 = [Z; 16];
					let t459 = and_r(t412, t457);
					let t460 = bic_r(t412, t457);
					{
						let t461 = splat64(x89);
						t458 = bsl_w(t459, t461, t458);
					}
					{
						t458 = bsl_w(t460, x87, t458);
					}
					x20 = bsl_w(t412, t458, x20);
					let t462: u64 = 16u64;
					let t463 = splat((t462) as u32);
					let t464 = add_r(lo(x3), t463);
					let t465 = clt_r(t464, lo(x3));
					let t466: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t465[r]));
					let t467 = cat_w(lo(t464), t466);
					let t468 = cat_w(t412, t412);
					let t469: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t467[r], t468[r]));
					let t470: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t467[(r + 8)], t468[(r + 8)]));
					let t471 = cat_w(t469, t470);
					let t472: u64 = ((x0) as usize as u64);
					let t473 = splat((t472) as u32);
					let t474 = splat(((t472) >> 32) as u32);
					let t475 = add_r(t473, lo(t471));
					let t476 = clt_r(t475, t473);
					let t477 = adc_r(t474, hi(t471), t476);
					let t478 = cat_w(lo(t475), t477);
					let t479: [uint32x4_t; 8] = lo(t478);
					let t480: [uint32x4_t; 8] = hi(t478);
					let t481 = addrs(t479, t480, t412);
					let mut t482 = [Z; 8];
					t482 = ldj_u32(|j| (t481[j] as *const u8) as *const u8);
					x90 = t482;
					let t483 = cat_w(lo(x90), [Z; 8]);
					x91 = t483;
					let t484: u64 = 56u64;
					let t485 = splat((t484) as u32);
					let t486 = add_r(lo(x3), t485);
					let t487 = clt_r(t486, lo(x3));
					let t488: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t487[r]));
					let t489 = cat_w(lo(t486), t488);
					let t490 = cat_w(t412, t412);
					let t491: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t489[r], t490[r]));
					let t492: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t489[(r + 8)], t490[(r + 8)]));
					let t493 = cat_w(t491, t492);
					let t494: u64 = ((x0) as usize as u64);
					let t495 = splat((t494) as u32);
					let t496 = splat(((t494) >> 32) as u32);
					let t497 = add_r(t495, lo(t493));
					let t498 = clt_r(t497, t495);
					let t499 = adc_r(t496, hi(t493), t498);
					let t500 = cat_w(lo(t497), t499);
					let t501: [uint32x4_t; 8] = lo(t500);
					let t502: [uint32x4_t; 8] = hi(t500);
					let t503 = addrs(t501, t502, t412);
					let mut t504 = [Z; 8];
					t504 = ldj_u32(|j| (t503[j] as *const u8) as *const u8);
					x92 = t504;
					let t505: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x92[r]))));
					let t506 = cat_w(lo(x92), lo(t505));
					x93 = t506;
					let t507: u64 = 56u64;
					let t508 = splat((t507) as u32);
					let t509 = add_r(lo(x3), t508);
					let t510 = clt_r(t509, lo(x3));
					let t511: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t510[r]));
					let t512 = cat_w(lo(t509), t511);
					x94 = t512;
					let t513: u64 = 18446744073709551608u64;
					let t514 = splat((t513) as u32);
					let t515 = splat(((t513) >> 32) as u32);
					let t516 = and_r(lo(x94), t514);
					let t517 = and_r(hi(x94), t515);
					let t518 = cat_w(t516, t517);
					x95 = t518;
					let t519: u64 = 8u64;
					let t520 = splat((t519) as u32);
					let t521 = mulhi_r(lo(x93), t520);
					let t522 = mul_r(lo(x93), t520);
					let t523 = mla_r(t521, t520, hi(x93));
					let t524 = cat_w(t522, t523);
					x96 = t524;
					let t525: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x95[r], x96[r]));
					let t526 = clt_r(t525, lo(x95));
					let t527 = adc_r(hi(x95), hi(x96), t526);
					let t528 = cat_w(lo(t525), t527);
					x21 = bsl_w(t412, t528, x21);
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					let t529 = splat64(x98);
					x22 = bsl_w(t412, t529, x22);
					x23 = bsl_w(t412, x99, x23);
					let mut t530 = t412;
					let mut t531 = [Z; 8];
					loop {
						// Lanes part: each its own rounds.
						let t532 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
						t530 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t530[r], t531[r]), t532[r]));
						if !(any(&t530)) { break; }
						let mut t533 = [Z; 8];
						let t534: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(x23[r], x22[r]));
						let t535: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(x23[r], x22[r]));
						let t536 = sbc_r(hi(x23), hi(x22), t534);
						let t537 = cat_w(t535, t536);
						x25 = bsl_w(t530, t537, x25);
						let t538: u64 = 1u64;
						let t539 = splat((t538) as u32);
						let t540: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t539[r], Z, x25[r], x25[(r + 8)]));
						let t541: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t540[r]));
						x100 = t541;
						let t542 = cne_r(x100, t84);
						let t543 = and_r(t530, t542);
						if any(&t543) {
							let t544: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<1>(x25[r]), vshlq_n_u32::<31>(x25[(r + 8)])));
							let t545: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<1>(x25[(r + 8)]));
							let t546 = cat_w(t544, t545);
							x101 = t546;
							let t547: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x22[r], x101[r]));
							let t548 = clt_r(t547, lo(x22));
							let t549 = adc_r(hi(x22), hi(x101), t548);
							let t550 = cat_w(lo(t547), t549);
							x102 = t550;
							let t551: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x102[r], x19[r]));
							let t552: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x102[r], x19[r]));
							let t553: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t551[r], x102[r], x19[(r + 8)]), x19[r], x102[(r + 8)]));
							let t554 = cat_w(t552, t553);
							x103 = t554;
							let t555: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x103[r]), vshlq_n_u32::<26>(x103[(r + 8)])));
							let t556: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x103[(r + 8)]));
							let t557 = cat_w(t555, t556);
							x104 = t557;
							let t558: u64 = 63u64;
							let t559 = splat((t558) as u32);
							let t560 = and_r(lo(x103), t559);
							let t561 = cat_w(lo(t560), [Z; 8]);
							x105 = t561;
							let t562: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x104[r]));
							let t563: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x104[(r + 8)]), vshrq_n_u32::<29>(x104[r])));
							let t564 = cat_w(t562, t563);
							x106 = t564;
							let t565: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x21[r], x106[r]));
							let t566 = clt_r(t565, lo(x21));
							let t567 = adc_r(hi(x21), hi(x106), t566);
							let t568 = cat_w(lo(t565), t567);
							x107 = t568;
							let t569 = cat_w(t543, t543);
							let t570: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x107[r], t569[r]));
							let t571: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x107[(r + 8)], t569[(r + 8)]));
							let t572 = cat_w(t570, t571);
							let t573: u64 = ((x0) as usize as u64);
							let t574 = splat((t573) as u32);
							let t575 = splat(((t573) >> 32) as u32);
							let t576 = add_r(t574, lo(t572));
							let t577 = clt_r(t576, t574);
							let t578 = adc_r(t575, hi(t572), t577);
							let t579 = cat_w(lo(t576), t578);
							let t580: [uint32x4_t; 8] = lo(t579);
							let t581: [uint32x4_t; 8] = hi(t579);
							let t582 = addrs(t580, t581, t543);
							let mut t583 = [Z; 16];
							t583 = ldj_u64(|j| (t582[j] as *const u8) as *const u8);
							x108 = t583;
							let t584: u64 = 8u64;
							let t585 = splat((t584) as u32);
							let t586 = add_r(lo(x107), t585);
							let t587 = clt_r(t586, lo(x107));
							let t588: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x107[(r + 8)], Z, t587[r]));
							let t589 = cat_w(lo(t586), t588);
							let t590 = cat_w(t543, t543);
							let t591: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t589[r], t590[r]));
							let t592: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t589[(r + 8)], t590[(r + 8)]));
							let t593 = cat_w(t591, t592);
							let t594: u64 = ((x0) as usize as u64);
							let t595 = splat((t594) as u32);
							let t596 = splat(((t594) >> 32) as u32);
							let t597 = add_r(t595, lo(t593));
							let t598 = clt_r(t597, t595);
							let t599 = adc_r(t596, hi(t593), t598);
							let t600 = cat_w(lo(t597), t599);
							let t601: [uint32x4_t; 8] = lo(t600);
							let t602: [uint32x4_t; 8] = hi(t600);
							let t603 = addrs(t601, t602, t543);
							let mut t604 = [Z; 16];
							t604 = ldj_u64(|j| (t603[j] as *const u8) as *const u8);
							x109 = t604;
							let t605: [uint32x4_t; 8] = lo(x105);
							let t606 = and_r(t605, t62);
							let t607: [uint32x4_t; 8] = lo(t606);
							let t608: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t607[r], vdupq_n_u32(63)));
							let t609: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x108[r], vnegq_s32(vreinterpretq_s32_u32(t608[r]))), vshlq_u32(x108[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t608[r])))));
							let t610: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x108[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t608[r]))));
							let t611 = cat_w(t609, t610);
							x110 = t611;
							let t612: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x109[r]));
							let t613: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x109[(r + 8)]), vshrq_n_u32::<31>(x109[r])));
							let t614 = cat_w(t612, t613);
							x111 = t614;
							let t615: u64 = 63u64;
							let t616 = splat((t615) as u32);
							let t617 = clt_r(t616, lo(x105));
							let t618 = sub_r(t616, lo(x105));
							let t619: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x105[(r + 8)], t617[r]));
							let t620 = cat_w(t618, t619);
							x112 = t620;
							let t621: [uint32x4_t; 8] = lo(x112);
							let t622 = and_r(t621, t62);
							let t623: [uint32x4_t; 8] = lo(t622);
							let t624: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t623[r], vdupq_n_u32(63)));
							let t625: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x111[r], vreinterpretq_s32_u32(t624[r])));
							let t626: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x111[(r + 8)], vreinterpretq_s32_u32(t624[r])), vshlq_u32(x111[r], vsubq_s32(vreinterpretq_s32_u32(t624[r]), vdupq_n_s32(32)))));
							let t627 = cat_w(t625, t626);
							x113 = t627;
							let t628: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x110[r], x113[r]));
							let t629: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x110[(r + 8)], x113[(r + 8)]));
							let t630 = cat_w(t628, t629);
							x114 = t630;
							let t631: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x114[r], x20[r]));
							let t632: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x114[(r + 8)], x20[(r + 8)]));
							let t633 = cat_w(t631, t632);
							x115 = t633;
							let t634: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x5[r], x5[(r + 8)], x115[r], x115[(r + 8)]));
							let t635 = mvn_r(t634);
							let t636: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t635[r]));
							x116 = t636;
							let t637 = cne_r(x116, t84);
							let mut t638 = [Z; 16];
							let t639 = and_r(t543, t637);
							let t640 = bic_r(t543, t637);
							{
								t638 = bsl_w(t639, x102, t638);
							}
							{
								t638 = bsl_w(t640, x22, t638);
							}
							x117 = t638;
							let t641 = cne_r(x116, t84);
							let mut t642 = [Z; 16];
							let t643 = and_r(t543, t641);
							let t644 = bic_r(t543, t641);
							{
								t642 = bsl_w(t643, x23, t642);
							}
							{
								t642 = bsl_w(t644, x102, t642);
							}
							x118 = t642;
							x119 = x117;
							x120 = x118;
							x22 = bsl_w(t543, x119, x22);
							x23 = bsl_w(t543, x120, x23);
							t533 = orr_r(t533, t543);
						}
						let t645 = bic_r(t530, t542);
						if any(&t645) {
							x121 = x22;
							x24 = bsl_w(t645, x121, x24);
							t531 = orr_r(t531, t645);
						}
					}
					let t646 = and_r(t412, live);
					if any(&t646) {
						let t647: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x24[r], x7[r]));
						let t648: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x24[r], x7[r]));
						let t649: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t647[r], x24[r], x7[(r + 8)]), x7[r], x24[(r + 8)]));
						let t650 = cat_w(t648, t649);
						x122 = t650;
						let t651: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x122[r]), vshlq_n_u32::<26>(x122[(r + 8)])));
						let t652: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x122[(r + 8)]));
						let t653 = cat_w(t651, t652);
						x123 = t653;
						let t654: u64 = 63u64;
						let t655 = splat((t654) as u32);
						let t656 = and_r(lo(x122), t655);
						let t657 = cat_w(lo(t656), [Z; 8]);
						x124 = t657;
						let t658: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x123[r]));
						let t659: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x123[(r + 8)]), vshrq_n_u32::<29>(x123[r])));
						let t660 = cat_w(t658, t659);
						x125 = t660;
						let t661: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x11[r], x125[r]));
						let t662 = clt_r(t661, lo(x11));
						let t663 = adc_r(hi(x11), hi(x125), t662);
						let t664 = cat_w(lo(t661), t663);
						x126 = t664;
						let t665 = cat_w(t646, t646);
						let t666: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x126[r], t665[r]));
						let t667: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x126[(r + 8)], t665[(r + 8)]));
						let t668 = cat_w(t666, t667);
						let t669: u64 = ((x0) as usize as u64);
						let t670 = splat((t669) as u32);
						let t671 = splat(((t669) >> 32) as u32);
						let t672 = add_r(t670, lo(t668));
						let t673 = clt_r(t672, t670);
						let t674 = adc_r(t671, hi(t668), t673);
						let t675 = cat_w(lo(t672), t674);
						let t676: [uint32x4_t; 8] = lo(t675);
						let t677: [uint32x4_t; 8] = hi(t675);
						let t678 = addrs(t676, t677, t646);
						let mut t679 = [Z; 16];
						t679 = ldj_u64(|j| (t678[j] as *const u8) as *const u8);
						x127 = t679;
						let t680: u64 = 8u64;
						let t681 = splat((t680) as u32);
						let t682 = add_r(lo(x126), t681);
						let t683 = clt_r(t682, lo(x126));
						let t684: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x126[(r + 8)], Z, t683[r]));
						let t685 = cat_w(lo(t682), t684);
						let t686 = cat_w(t646, t646);
						let t687: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t685[r], t686[r]));
						let t688: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t685[(r + 8)], t686[(r + 8)]));
						let t689 = cat_w(t687, t688);
						let t690: u64 = ((x0) as usize as u64);
						let t691 = splat((t690) as u32);
						let t692 = splat(((t690) >> 32) as u32);
						let t693 = add_r(t691, lo(t689));
						let t694 = clt_r(t693, t691);
						let t695 = adc_r(t692, hi(t689), t694);
						let t696 = cat_w(lo(t693), t695);
						let t697: [uint32x4_t; 8] = lo(t696);
						let t698: [uint32x4_t; 8] = hi(t696);
						let t699 = addrs(t697, t698, t646);
						let mut t700 = [Z; 16];
						t700 = ldj_u64(|j| (t699[j] as *const u8) as *const u8);
						x128 = t700;
						let t701: [uint32x4_t; 8] = lo(x124);
						let t702 = and_r(t701, t62);
						let t703: [uint32x4_t; 8] = lo(t702);
						let t704: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t703[r], vdupq_n_u32(63)));
						let t705: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x127[r], vnegq_s32(vreinterpretq_s32_u32(t704[r]))), vshlq_u32(x127[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t704[r])))));
						let t706: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x127[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t704[r]))));
						let t707 = cat_w(t705, t706);
						x129 = t707;
						let t708: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x128[r]));
						let t709: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x128[(r + 8)]), vshrq_n_u32::<31>(x128[r])));
						let t710 = cat_w(t708, t709);
						x130 = t710;
						let t711: u64 = 63u64;
						let t712 = splat((t711) as u32);
						let t713 = clt_r(t712, lo(x124));
						let t714 = sub_r(t712, lo(x124));
						let t715: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x124[(r + 8)], t713[r]));
						let t716 = cat_w(t714, t715);
						x131 = t716;
						let t717: [uint32x4_t; 8] = lo(x131);
						let t718 = and_r(t717, t62);
						let t719: [uint32x4_t; 8] = lo(t718);
						let t720: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t719[r], vdupq_n_u32(63)));
						let t721: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x130[r], vreinterpretq_s32_u32(t720[r])));
						let t722: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x130[(r + 8)], vreinterpretq_s32_u32(t720[r])), vshlq_u32(x130[r], vsubq_s32(vreinterpretq_s32_u32(t720[r]), vdupq_n_s32(32)))));
						let t723 = cat_w(t721, t722);
						x132 = t723;
						let t724: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x129[r], x132[r]));
						let t725: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x129[(r + 8)], x132[(r + 8)]));
						let t726 = cat_w(t724, t725);
						x133 = t726;
						let t727: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x133[r], x9[r]));
						let t728: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x133[(r + 8)], x9[(r + 8)]));
						let t729 = cat_w(t727, t728);
						x134 = t729;
						let t730: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x134[r]));
						let t731 = clt_r(t730, lo(x8));
						let t732 = adc_r(hi(x8), hi(x134), t731);
						let t733 = cat_w(lo(t730), t732);
						x135 = t733;
						x136 = x135;
						x18 = bsl_w(t646, x136, x18);
					}
				}
				let t734 = bic_r(t407, t411);
				if any(&t734) {
					let t735 = splat(5u32);
					let t736 = ceq_r(x6, t735);
					let t737: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t736[r]));
					x137 = t737;
					let t738 = cne_r(x137, t84);
					let t739 = and_r(t734, t738);
					{
						let t740: u64 = 12u64;
						let t741 = splat((t740) as u32);
						let t742 = add_r(lo(x3), t741);
						let t743 = clt_r(t742, lo(x3));
						let t744: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t743[r]));
						let t745 = cat_w(lo(t742), t744);
						let t746 = cat_w(t739, t739);
						let t747: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t745[r], t746[r]));
						let t748: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t745[(r + 8)], t746[(r + 8)]));
						let t749 = cat_w(t747, t748);
						let t750: u64 = ((x0) as usize as u64);
						let t751 = splat((t750) as u32);
						let t752 = splat(((t750) >> 32) as u32);
						let t753 = add_r(t751, lo(t749));
						let t754 = clt_r(t753, t751);
						let t755 = adc_r(t752, hi(t749), t754);
						let t756 = cat_w(lo(t753), t755);
						let t757: [uint32x4_t; 8] = lo(t756);
						let t758: [uint32x4_t; 8] = hi(t756);
						let t759 = addrs(t757, t758, t739);
						let mut t760 = [Z; 8];
						t760 = ldj_u32(|j| (t759[j] as *const u8) as *const u8);
						x138 = t760;
						let t761 = cat_w(lo(x138), [Z; 8]);
						x139 = t761;
						x140 = 1u64;
						let t762: [uint32x4_t; 8] = lo(x139);
						let t763 = and_r(t762, t62);
						let t764: u64 = x140;
						let t765 = splat((t764) as u32);
						let t766 = splat(((t764) >> 32) as u32);
						let t767: [uint32x4_t; 8] = lo(t763);
						let t768: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t767[r], vdupq_n_u32(63)));
						let t769: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t765[r], vreinterpretq_s32_u32(t768[r])));
						let t770: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t766[r], vreinterpretq_s32_u32(t768[r])), vshlq_u32(t765[r], vsubq_s32(vreinterpretq_s32_u32(t768[r]), vdupq_n_s32(32)))));
						let t771 = cat_w(t769, t770);
						x141 = t771;
						let t772: u64 = 18446744073709551615u64;
						let t773 = splat((t772) as u32);
						let t774 = splat(((t772) >> 32) as u32);
						let t775 = add_r(lo(x141), t773);
						let t776 = clt_r(t775, lo(x141));
						let t777 = adc_r(hi(x141), t774, t776);
						let t778 = cat_w(lo(t775), t777);
						x142 = t778;
						let t779: u64 = 64u64;
						let t780 = splat((t779) as u32);
						let t781: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x139[r], x139[(r + 8)], t780[r], Z));
						let t782 = mvn_r(t781);
						let t783: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t782[r]));
						x143 = t783;
						x144 = 18446744073709551615u64;
						let t784 = cne_r(x143, t84);
						let mut t785 = [Z; 16];
						let t786 = and_r(t739, t784);
						let t787 = bic_r(t739, t784);
						{
							let t788 = splat64(x144);
							t785 = bsl_w(t786, t788, t785);
						}
						{
							t785 = bsl_w(t787, x142, t785);
						}
						x145 = t785;
						let t789: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x5[r], x139[r]));
						let t790: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x5[r], x139[r]));
						let t791: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t789[r], x5[r], x139[(r + 8)]), x139[r], x5[(r + 8)]));
						let t792 = cat_w(t790, t791);
						x146 = t792;
						let t793: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x146[r]), vshlq_n_u32::<26>(x146[(r + 8)])));
						let t794: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x146[(r + 8)]));
						let t795 = cat_w(t793, t794);
						x147 = t795;
						let t796: u64 = 63u64;
						let t797 = splat((t796) as u32);
						let t798 = and_r(lo(x146), t797);
						let t799 = cat_w(lo(t798), [Z; 8]);
						x148 = t799;
						let t800: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x147[r]));
						let t801: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x147[(r + 8)]), vshrq_n_u32::<29>(x147[r])));
						let t802 = cat_w(t800, t801);
						x149 = t802;
						let t803: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x11[r], x149[r]));
						let t804 = clt_r(t803, lo(x11));
						let t805 = adc_r(hi(x11), hi(x149), t804);
						let t806 = cat_w(lo(t803), t805);
						x150 = t806;
						let t807 = cat_w(t739, t739);
						let t808: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x150[r], t807[r]));
						let t809: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x150[(r + 8)], t807[(r + 8)]));
						let t810 = cat_w(t808, t809);
						let t811: u64 = ((x0) as usize as u64);
						let t812 = splat((t811) as u32);
						let t813 = splat(((t811) >> 32) as u32);
						let t814 = add_r(t812, lo(t810));
						let t815 = clt_r(t814, t812);
						let t816 = adc_r(t813, hi(t810), t815);
						let t817 = cat_w(lo(t814), t816);
						let t818: [uint32x4_t; 8] = lo(t817);
						let t819: [uint32x4_t; 8] = hi(t817);
						let t820 = addrs(t818, t819, t739);
						let mut t821 = [Z; 16];
						t821 = ldj_u64(|j| (t820[j] as *const u8) as *const u8);
						x151 = t821;
						let t822: u64 = 8u64;
						let t823 = splat((t822) as u32);
						let t824 = add_r(lo(x150), t823);
						let t825 = clt_r(t824, lo(x150));
						let t826: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x150[(r + 8)], Z, t825[r]));
						let t827 = cat_w(lo(t824), t826);
						let t828 = cat_w(t739, t739);
						let t829: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t827[r], t828[r]));
						let t830: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t827[(r + 8)], t828[(r + 8)]));
						let t831 = cat_w(t829, t830);
						let t832: u64 = ((x0) as usize as u64);
						let t833 = splat((t832) as u32);
						let t834 = splat(((t832) >> 32) as u32);
						let t835 = add_r(t833, lo(t831));
						let t836 = clt_r(t835, t833);
						let t837 = adc_r(t834, hi(t831), t836);
						let t838 = cat_w(lo(t835), t837);
						let t839: [uint32x4_t; 8] = lo(t838);
						let t840: [uint32x4_t; 8] = hi(t838);
						let t841 = addrs(t839, t840, t739);
						let mut t842 = [Z; 16];
						t842 = ldj_u64(|j| (t841[j] as *const u8) as *const u8);
						x152 = t842;
						let t843: [uint32x4_t; 8] = lo(x148);
						let t844 = and_r(t843, t62);
						let t845: [uint32x4_t; 8] = lo(t844);
						let t846: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t845[r], vdupq_n_u32(63)));
						let t847: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x151[r], vnegq_s32(vreinterpretq_s32_u32(t846[r]))), vshlq_u32(x151[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t846[r])))));
						let t848: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x151[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t846[r]))));
						let t849 = cat_w(t847, t848);
						x153 = t849;
						let t850: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x152[r]));
						let t851: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x152[(r + 8)]), vshrq_n_u32::<31>(x152[r])));
						let t852 = cat_w(t850, t851);
						x154 = t852;
						let t853: u64 = 63u64;
						let t854 = splat((t853) as u32);
						let t855 = clt_r(t854, lo(x148));
						let t856 = sub_r(t854, lo(x148));
						let t857: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x148[(r + 8)], t855[r]));
						let t858 = cat_w(t856, t857);
						x155 = t858;
						let t859: [uint32x4_t; 8] = lo(x155);
						let t860 = and_r(t859, t62);
						let t861: [uint32x4_t; 8] = lo(t860);
						let t862: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t861[r], vdupq_n_u32(63)));
						let t863: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x154[r], vreinterpretq_s32_u32(t862[r])));
						let t864: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x154[(r + 8)], vreinterpretq_s32_u32(t862[r])), vshlq_u32(x154[r], vsubq_s32(vreinterpretq_s32_u32(t862[r]), vdupq_n_s32(32)))));
						let t865 = cat_w(t863, t864);
						x156 = t865;
						let t866: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x153[r], x156[r]));
						let t867: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x153[(r + 8)], x156[(r + 8)]));
						let t868 = cat_w(t866, t867);
						x157 = t868;
						let t869: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x157[r], x145[r]));
						let t870: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x157[(r + 8)], x145[(r + 8)]));
						let t871 = cat_w(t869, t870);
						x158 = t871;
						let t872: u64 = 56u64;
						let t873 = splat((t872) as u32);
						let t874 = add_r(lo(x3), t873);
						let t875 = clt_r(t874, lo(x3));
						let t876: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t875[r]));
						let t877 = cat_w(lo(t874), t876);
						let t878 = cat_w(t739, t739);
						let t879: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t877[r], t878[r]));
						let t880: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t877[(r + 8)], t878[(r + 8)]));
						let t881 = cat_w(t879, t880);
						let t882: u64 = ((x0) as usize as u64);
						let t883 = splat((t882) as u32);
						let t884 = splat(((t882) >> 32) as u32);
						let t885 = add_r(t883, lo(t881));
						let t886 = clt_r(t885, t883);
						let t887 = adc_r(t884, hi(t881), t886);
						let t888 = cat_w(lo(t885), t887);
						let t889: [uint32x4_t; 8] = lo(t888);
						let t890: [uint32x4_t; 8] = hi(t888);
						let t891 = addrs(t889, t890, t739);
						let mut t892 = [Z; 8];
						t892 = ldj_u32(|j| (t891[j] as *const u8) as *const u8);
						x159 = t892;
						let t893: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x159[r]))));
						let t894 = cat_w(lo(x159), lo(t893));
						x160 = t894;
						let t895: u64 = 56u64;
						let t896 = splat((t895) as u32);
						let t897 = add_r(lo(x3), t896);
						let t898 = clt_r(t897, lo(x3));
						let t899: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t898[r]));
						let t900 = cat_w(lo(t897), t899);
						x161 = t900;
						let t901: u64 = 18446744073709551608u64;
						let t902 = splat((t901) as u32);
						let t903 = splat(((t901) >> 32) as u32);
						let t904 = and_r(lo(x161), t902);
						let t905 = and_r(hi(x161), t903);
						let t906 = cat_w(t904, t905);
						x162 = t906;
						let t907: u64 = 8u64;
						let t908 = splat((t907) as u32);
						let t909 = mulhi_r(lo(x160), t908);
						let t910 = mul_r(lo(x160), t908);
						let t911 = mla_r(t909, t908, hi(x160));
						let t912 = cat_w(t910, t911);
						x163 = t912;
						let t913: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x162[r], x163[r]));
						let t914 = clt_r(t913, lo(x162));
						let t915 = adc_r(hi(x162), hi(x163), t914);
						let t916 = cat_w(lo(t913), t915);
						x164 = t916;
						let t917: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x158[r], x7[r]));
						let t918: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x158[r], x7[r]));
						let t919: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t917[r], x158[r], x7[(r + 8)]), x7[r], x158[(r + 8)]));
						let t920 = cat_w(t918, t919);
						x165 = t920;
						let t921: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x165[r]), vshlq_n_u32::<26>(x165[(r + 8)])));
						let t922: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x165[(r + 8)]));
						let t923 = cat_w(t921, t922);
						x166 = t923;
						let t924: u64 = 63u64;
						let t925 = splat((t924) as u32);
						let t926 = and_r(lo(x165), t925);
						let t927 = cat_w(lo(t926), [Z; 8]);
						x167 = t927;
						let t928: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x166[r]));
						let t929: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x166[(r + 8)]), vshrq_n_u32::<29>(x166[r])));
						let t930 = cat_w(t928, t929);
						x168 = t930;
						let t931: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x164[r], x168[r]));
						let t932 = clt_r(t931, lo(x164));
						let t933 = adc_r(hi(x164), hi(x168), t932);
						let t934 = cat_w(lo(t931), t933);
						x169 = t934;
						let t935 = cat_w(t739, t739);
						let t936: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x169[r], t935[r]));
						let t937: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x169[(r + 8)], t935[(r + 8)]));
						let t938 = cat_w(t936, t937);
						let t939: u64 = ((x0) as usize as u64);
						let t940 = splat((t939) as u32);
						let t941 = splat(((t939) >> 32) as u32);
						let t942 = add_r(t940, lo(t938));
						let t943 = clt_r(t942, t940);
						let t944 = adc_r(t941, hi(t938), t943);
						let t945 = cat_w(lo(t942), t944);
						let t946: [uint32x4_t; 8] = lo(t945);
						let t947: [uint32x4_t; 8] = hi(t945);
						let t948 = addrs(t946, t947, t739);
						let mut t949 = [Z; 16];
						t949 = ldj_u64(|j| (t948[j] as *const u8) as *const u8);
						x170 = t949;
						let t950: u64 = 8u64;
						let t951 = splat((t950) as u32);
						let t952 = add_r(lo(x169), t951);
						let t953 = clt_r(t952, lo(x169));
						let t954: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x169[(r + 8)], Z, t953[r]));
						let t955 = cat_w(lo(t952), t954);
						let t956 = cat_w(t739, t739);
						let t957: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t955[r], t956[r]));
						let t958: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t955[(r + 8)], t956[(r + 8)]));
						let t959 = cat_w(t957, t958);
						let t960: u64 = ((x0) as usize as u64);
						let t961 = splat((t960) as u32);
						let t962 = splat(((t960) >> 32) as u32);
						let t963 = add_r(t961, lo(t959));
						let t964 = clt_r(t963, t961);
						let t965 = adc_r(t962, hi(t959), t964);
						let t966 = cat_w(lo(t963), t965);
						let t967: [uint32x4_t; 8] = lo(t966);
						let t968: [uint32x4_t; 8] = hi(t966);
						let t969 = addrs(t967, t968, t739);
						let mut t970 = [Z; 16];
						t970 = ldj_u64(|j| (t969[j] as *const u8) as *const u8);
						x171 = t970;
						let t971: [uint32x4_t; 8] = lo(x167);
						let t972 = and_r(t971, t62);
						let t973: [uint32x4_t; 8] = lo(t972);
						let t974: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t973[r], vdupq_n_u32(63)));
						let t975: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x170[r], vnegq_s32(vreinterpretq_s32_u32(t974[r]))), vshlq_u32(x170[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t974[r])))));
						let t976: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x170[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t974[r]))));
						let t977 = cat_w(t975, t976);
						x172 = t977;
						let t978: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x171[r]));
						let t979: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x171[(r + 8)]), vshrq_n_u32::<31>(x171[r])));
						let t980 = cat_w(t978, t979);
						x173 = t980;
						let t981: u64 = 63u64;
						let t982 = splat((t981) as u32);
						let t983 = clt_r(t982, lo(x167));
						let t984 = sub_r(t982, lo(x167));
						let t985: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x167[(r + 8)], t983[r]));
						let t986 = cat_w(t984, t985);
						x174 = t986;
						let t987: [uint32x4_t; 8] = lo(x174);
						let t988 = and_r(t987, t62);
						let t989: [uint32x4_t; 8] = lo(t988);
						let t990: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t989[r], vdupq_n_u32(63)));
						let t991: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x173[r], vreinterpretq_s32_u32(t990[r])));
						let t992: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x173[(r + 8)], vreinterpretq_s32_u32(t990[r])), vshlq_u32(x173[r], vsubq_s32(vreinterpretq_s32_u32(t990[r]), vdupq_n_s32(32)))));
						let t993 = cat_w(t991, t992);
						x175 = t993;
						let t994: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x172[r], x175[r]));
						let t995: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x172[(r + 8)], x175[(r + 8)]));
						let t996 = cat_w(t994, t995);
						x176 = t996;
						let t997: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x176[r], x9[r]));
						let t998: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x176[(r + 8)], x9[(r + 8)]));
						let t999 = cat_w(t997, t998);
						x177 = t999;
						let t1000: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x177[r]));
						let t1001 = clt_r(t1000, lo(x8));
						let t1002 = adc_r(hi(x8), hi(x177), t1001);
						let t1003 = cat_w(lo(t1000), t1002);
						x178 = t1003;
						x179 = x178;
						x26 = bsl_w(t739, x179, x26);
					}
					let t1004 = bic_r(t734, t738);
					{
						let t1005: u64 = 12u64;
						let t1006 = splat((t1005) as u32);
						let t1007 = add_r(lo(x3), t1006);
						let t1008 = clt_r(t1007, lo(x3));
						let t1009: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t1008[r]));
						let t1010 = cat_w(lo(t1007), t1009);
						let t1011 = cat_w(t1004, t1004);
						let t1012: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1010[r], t1011[r]));
						let t1013: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1010[(r + 8)], t1011[(r + 8)]));
						let t1014 = cat_w(t1012, t1013);
						let t1015: u64 = ((x0) as usize as u64);
						let t1016 = splat((t1015) as u32);
						let t1017 = splat(((t1015) >> 32) as u32);
						let t1018 = add_r(t1016, lo(t1014));
						let t1019 = clt_r(t1018, t1016);
						let t1020 = adc_r(t1017, hi(t1014), t1019);
						let t1021 = cat_w(lo(t1018), t1020);
						let t1022: [uint32x4_t; 8] = lo(t1021);
						let t1023: [uint32x4_t; 8] = hi(t1021);
						let t1024 = addrs(t1022, t1023, t1004);
						let mut t1025 = [Z; 8];
						t1025 = ldj_u32(|j| (t1024[j] as *const u8) as *const u8);
						x180 = t1025;
						let t1026 = cat_w(lo(x180), [Z; 8]);
						x181 = t1026;
						x182 = 1u64;
						let t1027: [uint32x4_t; 8] = lo(x181);
						let t1028 = and_r(t1027, t62);
						let t1029: u64 = x182;
						let t1030 = splat((t1029) as u32);
						let t1031 = splat(((t1029) >> 32) as u32);
						let t1032: [uint32x4_t; 8] = lo(t1028);
						let t1033: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1032[r], vdupq_n_u32(63)));
						let t1034: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t1030[r], vreinterpretq_s32_u32(t1033[r])));
						let t1035: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t1031[r], vreinterpretq_s32_u32(t1033[r])), vshlq_u32(t1030[r], vsubq_s32(vreinterpretq_s32_u32(t1033[r]), vdupq_n_s32(32)))));
						let t1036 = cat_w(t1034, t1035);
						x183 = t1036;
						let t1037: u64 = 18446744073709551615u64;
						let t1038 = splat((t1037) as u32);
						let t1039 = splat(((t1037) >> 32) as u32);
						let t1040 = add_r(lo(x183), t1038);
						let t1041 = clt_r(t1040, lo(x183));
						let t1042 = adc_r(hi(x183), t1039, t1041);
						let t1043 = cat_w(lo(t1040), t1042);
						x184 = t1043;
						let t1044: u64 = 64u64;
						let t1045 = splat((t1044) as u32);
						let t1046: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x181[r], x181[(r + 8)], t1045[r], Z));
						let t1047 = mvn_r(t1046);
						let t1048: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t1047[r]));
						x185 = t1048;
						x186 = 18446744073709551615u64;
						let t1049 = cne_r(x185, t84);
						let mut t1050 = [Z; 16];
						let t1051 = and_r(t1004, t1049);
						let t1052 = bic_r(t1004, t1049);
						{
							let t1053 = splat64(x186);
							t1050 = bsl_w(t1051, t1053, t1050);
						}
						{
							t1050 = bsl_w(t1052, x184, t1050);
						}
						x187 = t1050;
						let t1054: u64 = 16u64;
						let t1055 = splat((t1054) as u32);
						let t1056 = add_r(lo(x3), t1055);
						let t1057 = clt_r(t1056, lo(x3));
						let t1058: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t1057[r]));
						let t1059 = cat_w(lo(t1056), t1058);
						let t1060 = cat_w(t1004, t1004);
						let t1061: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1059[r], t1060[r]));
						let t1062: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1059[(r + 8)], t1060[(r + 8)]));
						let t1063 = cat_w(t1061, t1062);
						let t1064: u64 = ((x0) as usize as u64);
						let t1065 = splat((t1064) as u32);
						let t1066 = splat(((t1064) >> 32) as u32);
						let t1067 = add_r(t1065, lo(t1063));
						let t1068 = clt_r(t1067, t1065);
						let t1069 = adc_r(t1066, hi(t1063), t1068);
						let t1070 = cat_w(lo(t1067), t1069);
						let t1071: [uint32x4_t; 8] = lo(t1070);
						let t1072: [uint32x4_t; 8] = hi(t1070);
						let t1073 = addrs(t1071, t1072, t1004);
						let mut t1074 = [Z; 8];
						t1074 = ldj_u32(|j| (t1073[j] as *const u8) as *const u8);
						x188 = t1074;
						let t1075 = cat_w(lo(x188), [Z; 8]);
						x189 = t1075;
						let t1076: u64 = 56u64;
						let t1077 = splat((t1076) as u32);
						let t1078 = add_r(lo(x3), t1077);
						let t1079 = clt_r(t1078, lo(x3));
						let t1080: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t1079[r]));
						let t1081 = cat_w(lo(t1078), t1080);
						let t1082 = cat_w(t1004, t1004);
						let t1083: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1081[r], t1082[r]));
						let t1084: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1081[(r + 8)], t1082[(r + 8)]));
						let t1085 = cat_w(t1083, t1084);
						let t1086: u64 = ((x0) as usize as u64);
						let t1087 = splat((t1086) as u32);
						let t1088 = splat(((t1086) >> 32) as u32);
						let t1089 = add_r(t1087, lo(t1085));
						let t1090 = clt_r(t1089, t1087);
						let t1091 = adc_r(t1088, hi(t1085), t1090);
						let t1092 = cat_w(lo(t1089), t1091);
						let t1093: [uint32x4_t; 8] = lo(t1092);
						let t1094: [uint32x4_t; 8] = hi(t1092);
						let t1095 = addrs(t1093, t1094, t1004);
						let mut t1096 = [Z; 8];
						t1096 = ldj_u32(|j| (t1095[j] as *const u8) as *const u8);
						x190 = t1096;
						let t1097: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x190[r]))));
						let t1098 = cat_w(lo(x190), lo(t1097));
						x191 = t1098;
						let t1099: u64 = 56u64;
						let t1100 = splat((t1099) as u32);
						let t1101 = add_r(lo(x3), t1100);
						let t1102 = clt_r(t1101, lo(x3));
						let t1103: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t1102[r]));
						let t1104 = cat_w(lo(t1101), t1103);
						x192 = t1104;
						let t1105: u64 = 18446744073709551608u64;
						let t1106 = splat((t1105) as u32);
						let t1107 = splat(((t1105) >> 32) as u32);
						let t1108 = and_r(lo(x192), t1106);
						let t1109 = and_r(hi(x192), t1107);
						let t1110 = cat_w(t1108, t1109);
						x193 = t1110;
						let t1111: u64 = 8u64;
						let t1112 = splat((t1111) as u32);
						let t1113 = mulhi_r(lo(x191), t1112);
						let t1114 = mul_r(lo(x191), t1112);
						let t1115 = mla_r(t1113, t1112, hi(x191));
						let t1116 = cat_w(t1114, t1115);
						x194 = t1116;
						let t1117: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x193[r], x194[r]));
						let t1118 = clt_r(t1117, lo(x193));
						let t1119 = adc_r(hi(x193), hi(x194), t1118);
						let t1120 = cat_w(lo(t1117), t1119);
						x195 = t1120;
						let t1121: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x189[r], x7[r]));
						let t1122: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x189[r], x7[r]));
						let t1123: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t1121[r], x189[r], x7[(r + 8)]), x7[r], x189[(r + 8)]));
						let t1124 = cat_w(t1122, t1123);
						x196 = t1124;
						let t1125: u64 = 63u64;
						let t1126 = splat((t1125) as u32);
						let t1127 = add_r(lo(x196), t1126);
						let t1128 = clt_r(t1127, lo(x196));
						let t1129: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x196[(r + 8)], Z, t1128[r]));
						let t1130 = cat_w(lo(t1127), t1129);
						x197 = t1130;
						let t1131: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x197[r]), vshlq_n_u32::<26>(x197[(r + 8)])));
						let t1132: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x197[(r + 8)]));
						let t1133 = cat_w(t1131, t1132);
						x198 = t1133;
						let t1134: u64 = 1u64;
						let t1135 = splat((t1134) as u32);
						let t1136 = add_r(lo(x198), t1135);
						let t1137 = clt_r(t1136, lo(x198));
						let t1138: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x198[(r + 8)], Z, t1137[r]));
						let t1139 = cat_w(lo(t1136), t1138);
						x199 = t1139;
						let t1140: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<6>(x199[r]));
						let t1141: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<6>(x199[(r + 8)]), vshrq_n_u32::<26>(x199[r])));
						let t1142 = cat_w(t1140, t1141);
						x200 = t1142;
						let t1143: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x5[r]), vshlq_n_u32::<25>(x5[(r + 8)])));
						let t1144: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x5[(r + 8)]));
						let t1145 = cat_w(t1143, t1144);
						x201 = t1145;
						let t1146: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x201[r], x7[r]));
						let t1147: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x201[r], x7[r]));
						let t1148: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t1146[r], x201[r], x7[(r + 8)]), x7[r], x201[(r + 8)]));
						let t1149 = cat_w(t1147, t1148);
						x202 = t1149;
						let t1150: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x202[r]), vshlq_n_u32::<26>(x202[(r + 8)])));
						let t1151: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x202[(r + 8)]));
						let t1152 = cat_w(t1150, t1151);
						x203 = t1152;
						let t1153: u64 = 63u64;
						let t1154 = splat((t1153) as u32);
						let t1155 = and_r(lo(x202), t1154);
						let t1156 = cat_w(lo(t1155), [Z; 8]);
						x204 = t1156;
						let t1157: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x203[r]));
						let t1158: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x203[(r + 8)]), vshrq_n_u32::<29>(x203[r])));
						let t1159 = cat_w(t1157, t1158);
						x205 = t1159;
						let t1160: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x195[r], x205[r]));
						let t1161 = clt_r(t1160, lo(x195));
						let t1162 = adc_r(hi(x195), hi(x205), t1161);
						let t1163 = cat_w(lo(t1160), t1162);
						x206 = t1163;
						let t1164 = cat_w(t1004, t1004);
						let t1165: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x206[r], t1164[r]));
						let t1166: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x206[(r + 8)], t1164[(r + 8)]));
						let t1167 = cat_w(t1165, t1166);
						let t1168: u64 = ((x0) as usize as u64);
						let t1169 = splat((t1168) as u32);
						let t1170 = splat(((t1168) >> 32) as u32);
						let t1171 = add_r(t1169, lo(t1167));
						let t1172 = clt_r(t1171, t1169);
						let t1173 = adc_r(t1170, hi(t1167), t1172);
						let t1174 = cat_w(lo(t1171), t1173);
						let t1175: [uint32x4_t; 8] = lo(t1174);
						let t1176: [uint32x4_t; 8] = hi(t1174);
						let t1177 = addrs(t1175, t1176, t1004);
						let mut t1178 = [Z; 16];
						t1178 = ldj_u64(|j| (t1177[j] as *const u8) as *const u8);
						x207 = t1178;
						let t1179: u64 = 8u64;
						let t1180 = splat((t1179) as u32);
						let t1181 = add_r(lo(x206), t1180);
						let t1182 = clt_r(t1181, lo(x206));
						let t1183: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x206[(r + 8)], Z, t1182[r]));
						let t1184 = cat_w(lo(t1181), t1183);
						let t1185 = cat_w(t1004, t1004);
						let t1186: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1184[r], t1185[r]));
						let t1187: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1184[(r + 8)], t1185[(r + 8)]));
						let t1188 = cat_w(t1186, t1187);
						let t1189: u64 = ((x0) as usize as u64);
						let t1190 = splat((t1189) as u32);
						let t1191 = splat(((t1189) >> 32) as u32);
						let t1192 = add_r(t1190, lo(t1188));
						let t1193 = clt_r(t1192, t1190);
						let t1194 = adc_r(t1191, hi(t1188), t1193);
						let t1195 = cat_w(lo(t1192), t1194);
						let t1196: [uint32x4_t; 8] = lo(t1195);
						let t1197: [uint32x4_t; 8] = hi(t1195);
						let t1198 = addrs(t1196, t1197, t1004);
						let mut t1199 = [Z; 16];
						t1199 = ldj_u64(|j| (t1198[j] as *const u8) as *const u8);
						x208 = t1199;
						let t1200: [uint32x4_t; 8] = lo(x204);
						let t1201 = and_r(t1200, t62);
						let t1202: [uint32x4_t; 8] = lo(t1201);
						let t1203: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1202[r], vdupq_n_u32(63)));
						let t1204: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x207[r], vnegq_s32(vreinterpretq_s32_u32(t1203[r]))), vshlq_u32(x207[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t1203[r])))));
						let t1205: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x207[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t1203[r]))));
						let t1206 = cat_w(t1204, t1205);
						x209 = t1206;
						let t1207: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x208[r]));
						let t1208: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x208[(r + 8)]), vshrq_n_u32::<31>(x208[r])));
						let t1209 = cat_w(t1207, t1208);
						x210 = t1209;
						let t1210: u64 = 63u64;
						let t1211 = splat((t1210) as u32);
						let t1212 = clt_r(t1211, lo(x204));
						let t1213 = sub_r(t1211, lo(x204));
						let t1214: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x204[(r + 8)], t1212[r]));
						let t1215 = cat_w(t1213, t1214);
						x211 = t1215;
						let t1216: [uint32x4_t; 8] = lo(x211);
						let t1217 = and_r(t1216, t62);
						let t1218: [uint32x4_t; 8] = lo(t1217);
						let t1219: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1218[r], vdupq_n_u32(63)));
						let t1220: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x210[r], vreinterpretq_s32_u32(t1219[r])));
						let t1221: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x210[(r + 8)], vreinterpretq_s32_u32(t1219[r])), vshlq_u32(x210[r], vsubq_s32(vreinterpretq_s32_u32(t1219[r]), vdupq_n_s32(32)))));
						let t1222 = cat_w(t1220, t1221);
						x212 = t1222;
						let t1223: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x209[r], x212[r]));
						let t1224: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x209[(r + 8)], x212[(r + 8)]));
						let t1225 = cat_w(t1223, t1224);
						x213 = t1225;
						let t1226: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x213[r], x9[r]));
						let t1227: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x213[(r + 8)], x9[(r + 8)]));
						let t1228 = cat_w(t1226, t1227);
						x214 = t1228;
						let t1229: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x201[r], x181[r]));
						let t1230: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x201[r], x181[r]));
						let t1231: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t1229[r], x201[r], x181[(r + 8)]), x181[r], x201[(r + 8)]));
						let t1232 = cat_w(t1230, t1231);
						x215 = t1232;
						let t1233: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x200[r], x215[r]));
						let t1234 = clt_r(t1233, lo(x200));
						let t1235 = adc_r(hi(x200), hi(x215), t1234);
						let t1236 = cat_w(lo(t1233), t1235);
						x216 = t1236;
						let t1237: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x216[r]), vshlq_n_u32::<26>(x216[(r + 8)])));
						let t1238: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x216[(r + 8)]));
						let t1239 = cat_w(t1237, t1238);
						x217 = t1239;
						let t1240: u64 = 63u64;
						let t1241 = splat((t1240) as u32);
						let t1242 = and_r(lo(x216), t1241);
						let t1243 = cat_w(lo(t1242), [Z; 8]);
						x218 = t1243;
						let t1244: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x217[r]));
						let t1245: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x217[(r + 8)]), vshrq_n_u32::<29>(x217[r])));
						let t1246 = cat_w(t1244, t1245);
						x219 = t1246;
						let t1247: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x195[r], x219[r]));
						let t1248 = clt_r(t1247, lo(x195));
						let t1249 = adc_r(hi(x195), hi(x219), t1248);
						let t1250 = cat_w(lo(t1247), t1249);
						x220 = t1250;
						let t1251 = cat_w(t1004, t1004);
						let t1252: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x220[r], t1251[r]));
						let t1253: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x220[(r + 8)], t1251[(r + 8)]));
						let t1254 = cat_w(t1252, t1253);
						let t1255: u64 = ((x0) as usize as u64);
						let t1256 = splat((t1255) as u32);
						let t1257 = splat(((t1255) >> 32) as u32);
						let t1258 = add_r(t1256, lo(t1254));
						let t1259 = clt_r(t1258, t1256);
						let t1260 = adc_r(t1257, hi(t1254), t1259);
						let t1261 = cat_w(lo(t1258), t1260);
						let t1262: [uint32x4_t; 8] = lo(t1261);
						let t1263: [uint32x4_t; 8] = hi(t1261);
						let t1264 = addrs(t1262, t1263, t1004);
						let mut t1265 = [Z; 16];
						t1265 = ldj_u64(|j| (t1264[j] as *const u8) as *const u8);
						x221 = t1265;
						let t1266: u64 = 8u64;
						let t1267 = splat((t1266) as u32);
						let t1268 = add_r(lo(x220), t1267);
						let t1269 = clt_r(t1268, lo(x220));
						let t1270: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x220[(r + 8)], Z, t1269[r]));
						let t1271 = cat_w(lo(t1268), t1270);
						let t1272 = cat_w(t1004, t1004);
						let t1273: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1271[r], t1272[r]));
						let t1274: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1271[(r + 8)], t1272[(r + 8)]));
						let t1275 = cat_w(t1273, t1274);
						let t1276: u64 = ((x0) as usize as u64);
						let t1277 = splat((t1276) as u32);
						let t1278 = splat(((t1276) >> 32) as u32);
						let t1279 = add_r(t1277, lo(t1275));
						let t1280 = clt_r(t1279, t1277);
						let t1281 = adc_r(t1278, hi(t1275), t1280);
						let t1282 = cat_w(lo(t1279), t1281);
						let t1283: [uint32x4_t; 8] = lo(t1282);
						let t1284: [uint32x4_t; 8] = hi(t1282);
						let t1285 = addrs(t1283, t1284, t1004);
						let mut t1286 = [Z; 16];
						t1286 = ldj_u64(|j| (t1285[j] as *const u8) as *const u8);
						x222 = t1286;
						let t1287: [uint32x4_t; 8] = lo(x218);
						let t1288 = and_r(t1287, t62);
						let t1289: [uint32x4_t; 8] = lo(t1288);
						let t1290: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1289[r], vdupq_n_u32(63)));
						let t1291: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x221[r], vnegq_s32(vreinterpretq_s32_u32(t1290[r]))), vshlq_u32(x221[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t1290[r])))));
						let t1292: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x221[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t1290[r]))));
						let t1293 = cat_w(t1291, t1292);
						x223 = t1293;
						let t1294: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x222[r]));
						let t1295: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x222[(r + 8)]), vshrq_n_u32::<31>(x222[r])));
						let t1296 = cat_w(t1294, t1295);
						x224 = t1296;
						let t1297: u64 = 63u64;
						let t1298 = splat((t1297) as u32);
						let t1299 = clt_r(t1298, lo(x218));
						let t1300 = sub_r(t1298, lo(x218));
						let t1301: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x218[(r + 8)], t1299[r]));
						let t1302 = cat_w(t1300, t1301);
						x225 = t1302;
						let t1303: [uint32x4_t; 8] = lo(x225);
						let t1304 = and_r(t1303, t62);
						let t1305: [uint32x4_t; 8] = lo(t1304);
						let t1306: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1305[r], vdupq_n_u32(63)));
						let t1307: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x224[r], vreinterpretq_s32_u32(t1306[r])));
						let t1308: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x224[(r + 8)], vreinterpretq_s32_u32(t1306[r])), vshlq_u32(x224[r], vsubq_s32(vreinterpretq_s32_u32(t1306[r]), vdupq_n_s32(32)))));
						let t1309 = cat_w(t1307, t1308);
						x226 = t1309;
						let t1310: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x223[r], x226[r]));
						let t1311: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x223[(r + 8)], x226[(r + 8)]));
						let t1312 = cat_w(t1310, t1311);
						x227 = t1312;
						let t1313: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x227[r], x187[r]));
						let t1314: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x227[(r + 8)], x187[(r + 8)]));
						let t1315 = cat_w(t1313, t1314);
						x228 = t1315;
						let t1316: u64 = 127u64;
						let t1317 = splat((t1316) as u32);
						let t1318 = and_r(lo(x228), t1317);
						let t1319 = cat_w(lo(t1318), [Z; 8]);
						x229 = t1319;
						let t1320: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x228[r]), vshlq_n_u32::<25>(x228[(r + 8)])));
						let t1321: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x228[(r + 8)]));
						let t1322 = cat_w(t1320, t1321);
						x230 = t1322;
						let t1323: u64 = 127u64;
						let t1324 = splat((t1323) as u32);
						let t1325 = and_r(lo(x5), t1324);
						let t1326 = cat_w(lo(t1325), [Z; 8]);
						x231 = t1326;
						let t1327: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x231[r], x229[r]));
						let t1328: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x231[r], x229[r]));
						let t1329: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t1327[r], x231[r], x229[(r + 8)]), x229[r], x231[(r + 8)]));
						let t1330 = cat_w(t1328, t1329);
						x232 = t1330;
						let t1331: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x230[r], x232[r]));
						let t1332 = clt_r(t1331, lo(x230));
						let t1333 = adc_r(hi(x230), hi(x232), t1332);
						let t1334 = cat_w(lo(t1331), t1333);
						x233 = t1334;
						x234 = 1u64;
						let t1335: [uint32x4_t; 8] = lo(x229);
						let t1336 = and_r(t1335, t62);
						let t1337: u64 = x234;
						let t1338 = splat((t1337) as u32);
						let t1339 = splat(((t1337) >> 32) as u32);
						let t1340: [uint32x4_t; 8] = lo(t1336);
						let t1341: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1340[r], vdupq_n_u32(63)));
						let t1342: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t1338[r], vreinterpretq_s32_u32(t1341[r])));
						let t1343: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t1339[r], vreinterpretq_s32_u32(t1341[r])), vshlq_u32(t1338[r], vsubq_s32(vreinterpretq_s32_u32(t1341[r]), vdupq_n_s32(32)))));
						let t1344 = cat_w(t1342, t1343);
						x235 = t1344;
						let t1345: u64 = 18446744073709551615u64;
						let t1346 = splat((t1345) as u32);
						let t1347 = splat(((t1345) >> 32) as u32);
						let t1348 = add_r(lo(x235), t1346);
						let t1349 = clt_r(t1348, lo(x235));
						let t1350 = adc_r(hi(x235), t1347, t1349);
						let t1351 = cat_w(lo(t1348), t1350);
						x236 = t1351;
						let t1352: u64 = 64u64;
						let t1353 = splat((t1352) as u32);
						let t1354: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x229[r], x229[(r + 8)], t1353[r], Z));
						let t1355 = mvn_r(t1354);
						let t1356: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t1355[r]));
						x237 = t1356;
						x238 = 18446744073709551615u64;
						let t1357 = cne_r(x237, t84);
						let mut t1358 = [Z; 16];
						let t1359 = and_r(t1004, t1357);
						let t1360 = bic_r(t1004, t1357);
						{
							let t1361 = splat64(x238);
							t1358 = bsl_w(t1359, t1361, t1358);
						}
						{
							t1358 = bsl_w(t1360, x236, t1358);
						}
						x239 = t1358;
						let t1362: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x233[r]), vshlq_n_u32::<26>(x233[(r + 8)])));
						let t1363: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x233[(r + 8)]));
						let t1364 = cat_w(t1362, t1363);
						x240 = t1364;
						let t1365: u64 = 63u64;
						let t1366 = splat((t1365) as u32);
						let t1367 = and_r(lo(x233), t1366);
						let t1368 = cat_w(lo(t1367), [Z; 8]);
						x241 = t1368;
						let t1369: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x240[r]));
						let t1370: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x240[(r + 8)]), vshrq_n_u32::<29>(x240[r])));
						let t1371 = cat_w(t1369, t1370);
						x242 = t1371;
						let t1372: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x11[r], x242[r]));
						let t1373 = clt_r(t1372, lo(x11));
						let t1374 = adc_r(hi(x11), hi(x242), t1373);
						let t1375 = cat_w(lo(t1372), t1374);
						x243 = t1375;
						let t1376 = cat_w(t1004, t1004);
						let t1377: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x243[r], t1376[r]));
						let t1378: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x243[(r + 8)], t1376[(r + 8)]));
						let t1379 = cat_w(t1377, t1378);
						let t1380: u64 = ((x0) as usize as u64);
						let t1381 = splat((t1380) as u32);
						let t1382 = splat(((t1380) >> 32) as u32);
						let t1383 = add_r(t1381, lo(t1379));
						let t1384 = clt_r(t1383, t1381);
						let t1385 = adc_r(t1382, hi(t1379), t1384);
						let t1386 = cat_w(lo(t1383), t1385);
						let t1387: [uint32x4_t; 8] = lo(t1386);
						let t1388: [uint32x4_t; 8] = hi(t1386);
						let t1389 = addrs(t1387, t1388, t1004);
						let mut t1390 = [Z; 16];
						t1390 = ldj_u64(|j| (t1389[j] as *const u8) as *const u8);
						x244 = t1390;
						let t1391: u64 = 8u64;
						let t1392 = splat((t1391) as u32);
						let t1393 = add_r(lo(x243), t1392);
						let t1394 = clt_r(t1393, lo(x243));
						let t1395: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x243[(r + 8)], Z, t1394[r]));
						let t1396 = cat_w(lo(t1393), t1395);
						let t1397 = cat_w(t1004, t1004);
						let t1398: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1396[r], t1397[r]));
						let t1399: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1396[(r + 8)], t1397[(r + 8)]));
						let t1400 = cat_w(t1398, t1399);
						let t1401: u64 = ((x0) as usize as u64);
						let t1402 = splat((t1401) as u32);
						let t1403 = splat(((t1401) >> 32) as u32);
						let t1404 = add_r(t1402, lo(t1400));
						let t1405 = clt_r(t1404, t1402);
						let t1406 = adc_r(t1403, hi(t1400), t1405);
						let t1407 = cat_w(lo(t1404), t1406);
						let t1408: [uint32x4_t; 8] = lo(t1407);
						let t1409: [uint32x4_t; 8] = hi(t1407);
						let t1410 = addrs(t1408, t1409, t1004);
						let mut t1411 = [Z; 16];
						t1411 = ldj_u64(|j| (t1410[j] as *const u8) as *const u8);
						x245 = t1411;
						let t1412: [uint32x4_t; 8] = lo(x241);
						let t1413 = and_r(t1412, t62);
						let t1414: [uint32x4_t; 8] = lo(t1413);
						let t1415: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1414[r], vdupq_n_u32(63)));
						let t1416: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x244[r], vnegq_s32(vreinterpretq_s32_u32(t1415[r]))), vshlq_u32(x244[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t1415[r])))));
						let t1417: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x244[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t1415[r]))));
						let t1418 = cat_w(t1416, t1417);
						x246 = t1418;
						let t1419: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x245[r]));
						let t1420: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x245[(r + 8)]), vshrq_n_u32::<31>(x245[r])));
						let t1421 = cat_w(t1419, t1420);
						x247 = t1421;
						let t1422: u64 = 63u64;
						let t1423 = splat((t1422) as u32);
						let t1424 = clt_r(t1423, lo(x241));
						let t1425 = sub_r(t1423, lo(x241));
						let t1426: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x241[(r + 8)], t1424[r]));
						let t1427 = cat_w(t1425, t1426);
						x248 = t1427;
						let t1428: [uint32x4_t; 8] = lo(x248);
						let t1429 = and_r(t1428, t62);
						let t1430: [uint32x4_t; 8] = lo(t1429);
						let t1431: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1430[r], vdupq_n_u32(63)));
						let t1432: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x247[r], vreinterpretq_s32_u32(t1431[r])));
						let t1433: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x247[(r + 8)], vreinterpretq_s32_u32(t1431[r])), vshlq_u32(x247[r], vsubq_s32(vreinterpretq_s32_u32(t1431[r]), vdupq_n_s32(32)))));
						let t1434 = cat_w(t1432, t1433);
						x249 = t1434;
						let t1435: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x246[r], x249[r]));
						let t1436: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x246[(r + 8)], x249[(r + 8)]));
						let t1437 = cat_w(t1435, t1436);
						x250 = t1437;
						let t1438: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x250[r], x239[r]));
						let t1439: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x250[(r + 8)], x239[(r + 8)]));
						let t1440 = cat_w(t1438, t1439);
						x251 = t1440;
						let t1441: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x214[r]));
						let t1442 = clt_r(t1441, lo(x8));
						let t1443 = adc_r(hi(x8), hi(x214), t1442);
						let t1444 = cat_w(lo(t1441), t1443);
						x252 = t1444;
						let t1445: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x252[r], x251[r]));
						let t1446 = clt_r(t1445, lo(x252));
						let t1447 = adc_r(hi(x252), hi(x251), t1446);
						let t1448 = cat_w(lo(t1445), t1447);
						x253 = t1448;
						x254 = x253;
						x26 = bsl_w(t1004, x254, x26);
					}
					x255 = x26;
					x18 = bsl_w(t734, x255, x18);
				}
				let t1449 = and_r(t407, live);
				if any(&t1449) {
					x256 = x18;
					x13 = bsl_w(t1449, x256, x13);
				}
			}
			let t1450 = and_r(t232, live);
			if any(&t1450) {
				x257 = x13;
				x12 = bsl_w(t1450, x257, x12);
			}
		}
		let t1451 = and_r(t94, live);
		if any(&t1451) {
			x258 = x12;
			x10 = bsl_w(t1451, x258, x10);
		}
	}
	if any(&live) {
		res = bsl_w(live, x10, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_col_at`.
#[inline(always)]
unsafe fn b41_slll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 16];
	let mut x10 = [Z; 16];
	let mut x11 = [Z; 16];
	let mut x12 = [Z; 16];
	let mut x13 = [Z; 16];
	let mut x14: u64 = 0;
	let mut x15 = [Z; 16];
	let mut x16 = [Z; 16];
	let mut x17 = [Z; 16];
	let mut x18 = [Z; 16];
	let mut x19 = [Z; 16];
	let mut x20 = [Z; 16];
	let mut x21 = [Z; 16];
	let mut x22 = [Z; 16];
	let mut x23 = [Z; 16];
	let mut x24 = [Z; 16];
	let mut x25 = [Z; 16];
	let mut x26 = [Z; 16];
	let mut x27 = [Z; 16];
	let mut x28 = [Z; 16];
	let mut x29 = [Z; 16];
	let mut x30 = [Z; 16];
	let mut x31 = [Z; 16];
	let mut x32 = [Z; 16];
	let mut x33 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = [Z; 8];
	x5 = t1;
	x6 = t1;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t2 = cat_w(live, live);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x4[r], t2[r]));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x4[(r + 8)], t2[(r + 8)]));
	let t5 = cat_w(t3, t4);
	let t6: u64 = ((x0) as usize as u64);
	let t7 = splat((t6) as u32);
	let t8 = splat(((t6) >> 32) as u32);
	let t9 = add_r(t7, lo(t5));
	let t10 = clt_r(t9, t7);
	let t11 = adc_r(t8, hi(t5), t10);
	let t12 = cat_w(lo(t9), t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14: [uint32x4_t; 8] = hi(t12);
	let t15 = addrs(t13, t14, live);
	let mut t16 = [Z; 8];
	t16 = ldj_u32(|j| (t15[j] as *const u8) as *const u8);
	x7 = t16;
	let t17 = cat_w(lo(x5), [Z; 8]);
	x8 = t17;
	let t18 = cat_w(lo(x6), [Z; 8]);
	x9 = t18;
	let t19: [uint32x4_t; 8] = lo(x8);
	let t20 = splat(63u32);
	let t21 = and_r(t19, t20);
	let t22: [uint32x4_t; 8] = lo(t21);
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t22[r], vdupq_n_u32(63)));
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x9[r], vnegq_s32(vreinterpretq_s32_u32(t23[r]))), vshlq_u32(x9[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t23[r])))));
	let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x9[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t23[r]))));
	let t26 = cat_w(t24, t25);
	x10 = t26;
	let t27: u64 = 1u64;
	let t28 = splat((t27) as u32);
	let t29 = add_r(lo(x10), t28);
	let t30 = clt_r(t29, lo(x10));
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t30[r]));
	let t32 = cat_w(lo(t29), t31);
	x11 = t32;
	let t33 = b39_l_p(l, lid0, live, x11);
	let t34 = cat_w(lo(t33), [Z; 8]);
	x12 = t34;
	let t35: u64 = 63u64;
	let t36 = splat((t35) as u32);
	let t37 = clt_r(t36, lo(x12));
	let t38 = sub_r(t36, lo(x12));
	let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x12[(r + 8)], t37[r]));
	let t40 = cat_w(t38, t39);
	x13 = t40;
	x14 = 1u64;
	let t41: [uint32x4_t; 8] = lo(x13);
	let t42 = and_r(t41, t20);
	let t43: u64 = x14;
	let t44 = splat((t43) as u32);
	let t45 = splat(((t43) >> 32) as u32);
	let t46: [uint32x4_t; 8] = lo(t42);
	let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t46[r], vdupq_n_u32(63)));
	let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t44[r], vreinterpretq_s32_u32(t47[r])));
	let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t45[r], vreinterpretq_s32_u32(t47[r])), vshlq_u32(t44[r], vsubq_s32(vreinterpretq_s32_u32(t47[r]), vdupq_n_s32(32)))));
	let t50 = cat_w(t48, t49);
	x15 = t50;
	let t51: u64 = 18446744073709551615u64;
	let t52 = splat((t51) as u32);
	let t53 = splat(((t51) >> 32) as u32);
	let t54 = add_r(lo(x15), t52);
	let t55 = clt_r(t54, lo(x15));
	let t56 = adc_r(hi(x15), t53, t55);
	let t57 = cat_w(lo(t54), t56);
	x16 = t57;
	let t58: [uint32x4_t; 8] = lo(x8);
	let t59 = and_r(t58, t20);
	let t60: [uint32x4_t; 8] = lo(t59);
	let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t60[r], vdupq_n_u32(63)));
	let t62: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x16[r], vreinterpretq_s32_u32(t61[r])));
	let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x16[(r + 8)], vreinterpretq_s32_u32(t61[r])), vshlq_u32(x16[r], vsubq_s32(vreinterpretq_s32_u32(t61[r]), vdupq_n_s32(32)))));
	let t64 = cat_w(t62, t63);
	x17 = t64;
	let t65: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(x9[r], x17[r]));
	let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(x9[r], x17[r]));
	let t67 = sbc_r(hi(x9), hi(x17), t65);
	let t68 = cat_w(t66, t67);
	x18 = t68;
	let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x13[r]));
	let t70 = clt_r(t69, lo(x8));
	let t71 = adc_r(hi(x8), hi(x13), t70);
	let t72 = cat_w(lo(t69), t71);
	x19 = t72;
	let t73: u64 = 18446744073709551614u64;
	let t74 = splat((t73) as u32);
	let t75 = splat(((t73) >> 32) as u32);
	let t76 = add_r(lo(x19), t74);
	let t77 = clt_r(t76, lo(x19));
	let t78 = adc_r(hi(x19), t75, t77);
	let t79 = cat_w(lo(t76), t78);
	x20 = t79;
	let t80: [uint32x4_t; 8] = lo(x20);
	let t81 = and_r(t80, t20);
	let t82: [uint32x4_t; 8] = lo(t81);
	let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t82[r], vdupq_n_u32(63)));
	let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x18[r], vnegq_s32(vreinterpretq_s32_u32(t83[r]))), vshlq_u32(x18[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t83[r])))));
	let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x18[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t83[r]))));
	let t86 = cat_w(t84, t85);
	x21 = t86;
	let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x13[r]));
	let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<2>(x13[(r + 8)]), vshrq_n_u32::<30>(x13[r])));
	let t89 = cat_w(t87, t88);
	x22 = t89;
	let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x22[r], x21[r]));
	let t91 = clt_r(t90, lo(x22));
	let t92 = adc_r(hi(x22), hi(x21), t91);
	let t93 = cat_w(lo(t90), t92);
	x23 = t93;
	let t94: [uint32x4_t; 8] = lo(x20);
	let t95 = and_r(t94, t20);
	let t96: u64 = x14;
	let t97 = splat((t96) as u32);
	let t98 = splat(((t96) >> 32) as u32);
	let t99: [uint32x4_t; 8] = lo(t95);
	let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t99[r], vdupq_n_u32(63)));
	let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t97[r], vreinterpretq_s32_u32(t100[r])));
	let t102: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t98[r], vreinterpretq_s32_u32(t100[r])), vshlq_u32(t97[r], vsubq_s32(vreinterpretq_s32_u32(t100[r]), vdupq_n_s32(32)))));
	let t103 = cat_w(t101, t102);
	x24 = t103;
	let t104: u64 = 18446744073709551615u64;
	let t105 = splat((t104) as u32);
	let t106 = splat(((t104) >> 32) as u32);
	let t107 = add_r(lo(x24), t105);
	let t108 = clt_r(t107, lo(x24));
	let t109 = adc_r(hi(x24), t106, t108);
	let t110 = cat_w(lo(t107), t109);
	x25 = t110;
	let t111: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x18[r], x25[r]));
	let t112: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x18[(r + 8)], x25[(r + 8)]));
	let t113 = cat_w(t111, t112);
	x26 = t113;
	let t114: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x23[r]));
	let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x23[(r + 8)]), vshrq_n_u32::<29>(x23[r])));
	let t116 = cat_w(t114, t115);
	x27 = t116;
	let t117: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x4[r], x27[r]));
	let t118 = clt_r(t117, lo(x4));
	let t119 = adc_r(hi(x4), hi(x27), t118);
	let t120 = cat_w(lo(t117), t119);
	x28 = t120;
	let t121: u64 = 8u64;
	let t122 = splat((t121) as u32);
	let t123 = add_r(lo(x28), t122);
	let t124 = clt_r(t123, lo(x28));
	let t125: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x28[(r + 8)], Z, t124[r]));
	let t126 = cat_w(lo(t123), t125);
	let t127 = cat_w(live, live);
	let t128: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t126[r], t127[r]));
	let t129: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t126[(r + 8)], t127[(r + 8)]));
	let t130 = cat_w(t128, t129);
	let t131: u64 = ((x0) as usize as u64);
	let t132 = splat((t131) as u32);
	let t133 = splat(((t131) >> 32) as u32);
	let t134 = add_r(t132, lo(t130));
	let t135 = clt_r(t134, t132);
	let t136 = adc_r(t133, hi(t130), t135);
	let t137 = cat_w(lo(t134), t136);
	let t138: [uint32x4_t; 8] = lo(t137);
	let t139: [uint32x4_t; 8] = hi(t137);
	let t140 = addrs(t138, t139, live);
	let mut t141 = [Z; 16];
	t141 = ldj_u64(|j| (t140[j] as *const u8) as *const u8);
	x29 = t141;
	let t142: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x4[r], x29[r]));
	let t143 = clt_r(t142, lo(x4));
	let t144 = adc_r(hi(x4), hi(x29), t143);
	let t145 = cat_w(lo(t142), t144);
	x30 = t145;
	let t146 = cat_w(lo(x7), [Z; 8]);
	x31 = t146;
	let t147: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x26[r], x31[r]));
	let t148: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x26[r], x31[r]));
	let t149: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t147[r], x26[r], x31[(r + 8)]), x31[r], x26[(r + 8)]));
	let t150 = cat_w(t148, t149);
	x32 = t150;
	let t151: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x30[r], x32[r]));
	let t152 = clt_r(t151, lo(x30));
	let t153 = adc_r(hi(x30), hi(x32), t152);
	let t154 = cat_w(lo(t151), t153);
	x33 = t154;
	res = x33;
	return res;
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn consolidate_stats_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "consolidate_stats: a group of one SIMD group (32 threads)");
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let x3: *const u8 = *argv.add(3);
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut tg = [0u64; 530];
	let arg8: *const u8 = tg.as_mut_ptr() as *const u8;
	let mut t2505: bool = !(arg6).is_null();
	if t2505 {
		let mut t2506: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t2506 {
			t2506 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t2507: bool = t2506;
		if !t2507 {
			t2507 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t2505 = t2507;
	}
	if t2505 {
		return;
	}
	{
		let lid0 = 0u32;
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0];
		'chunk: {
			b0_r0r1r2sr4r5r8o8sis_f(l, lid0, arg0, arg1, arg2, x3, arg4, arg5, arg8, arg8.wrapping_add(144), l.group[0], lid0, l.block[0]);
		}
	}
}
