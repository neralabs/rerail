//! `consolidate_pscan` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `consolidate_pscan_inner`.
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
	b10_ssisr8r5_f(l, lid0, t29.as_ptr(), x17, x9, x10, arg8, arg5);
	b11_sai40iso8_f(l, lid0, t29.as_ptr(), (t38.as_ptr() as *const u8), 0u32, x9, x10, arg8_x7);
}

/// `delta_instance`.
#[inline(always)]
unsafe fn b1_r5ssp7_f(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32, x3: &mut [uint32x4_t; 8]) -> u32 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b12_r5s_f(l, lid0, arg5, x1);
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
		let t1 = b13_s_f(l, lid0, x4_8);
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
		let t4 = b14_r0s_f(l, lid0, arg0, x6);
		let t5 = b15_s_f(l, lid0, t4.as_ptr());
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
	let t0 = b16_s_f(l, lid0, 552u32);
	x2_0 = x0.wrapping_add(((t0) as u64) as usize);
	x2_8 = x1;
	x2_12 = (((x1).wrapping_add(64u32)).wrapping_sub(1u32)).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	let t1 = b16_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t1;
	x2_20 = x3;
	let t2 = b16_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t2;
	x2_24 = x3;
	let t3 = b16_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t3;
	x2_28 = x3;
	let t4 = b16_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul((x2_12).wrapping_add(1u32))));
	x3 = t4;
	x2_32 = x3;
	let t5 = b16_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul((x2_12).wrapping_add(1u32))));
	x3 = t5;
	x2_36 = x3;
	let t6 = b16_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t6;
	x2_40 = x3;
	let t7 = b16_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t7;
	x2_44 = x3;
	let t8 = b16_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t8;
	x2_48 = x3;
	let t9 = b16_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul((x1).wrapping_add(1u32))));
	x3 = t9;
	x2_52 = x3;
	let t10 = b16_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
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
	let t0 = b17_r0s_f(l, lid0, arg0, x1);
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
	let t0 = b16_s_f(l, lid0, 320u32);
	let t1 = splat((t0).wrapping_add(4194304u32));
	x4 = t1;
	x5 = (((x1).wrapping_add(64u32)).wrapping_sub(1u32)).checked_div(64u32).unwrap_or(0);
	x3_8 = x4;
	let t2 = splat((8u32).wrapping_mul(x1));
	let t3 = add_r(x4, t2);
	let t4 = b16_l_f(l, lid0, t3);
	x4 = t4;
	x3_12 = x4;
	let t5 = splat((8u32).wrapping_mul((x5).wrapping_add(1u32)));
	let t6 = add_r(x4, t5);
	let t7 = b16_l_f(l, lid0, t6);
	x4 = t7;
	x3_16 = x4;
	let t8 = b18_s_f(l, lid0, x1);
	let t9 = splat((16u32).wrapping_mul(t8));
	let t10 = add_r(x4, t9);
	let t11 = b16_l_f(l, lid0, t10);
	x4 = t11;
	x3_20 = x4;
	let t12 = splat(8u32);
	let t13 = mul_r(t12, x2);
	let t14 = add_r(x4, t13);
	let t15 = b16_l_f(l, lid0, t14);
	x4 = t15;
	x3_24 = x4;
	let t16 = splat(4u32);
	let t17 = mul_r(t16, x2);
	let t18 = add_r(x4, t17);
	let t19 = b16_l_f(l, lid0, t18);
	x4 = t19;
	x3_28 = x4;
	let t20 = mul_r(t16, x2);
	let t21 = add_r(x4, t20);
	let t22 = b16_l_f(l, lid0, t21);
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
	let t3 = b19_s_f(l, lid0, x0);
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

/// `phase_pscan`.
#[inline(always)]
unsafe fn b10_ssisr8r5_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, arg8: *const u8, arg5: *const u8) {
	let mut x6: u32 = 0;
	let mut x7 = [Z; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10 = [Z; 8];
	let mut x11_0 = [Z; 8];
	let mut x11_4 = [Z; 8];
	let mut live = splat(u32::MAX);
	let t0 = b21_s_f(l, lid0, x0);
	x6 = t0;
	let t1 = [Z; 8];
	x7 = t1;
	x8 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x8) < (x6))) { break; }
		x9 = x2.wrapping_add(x8);
		let t2 = iota(x9);
		let t3 = splat(x6);
		let t4 = clt_r(t2, t3);
		let mut t5 = [Z; 8];
		let t6 = mvn_r(t4);
		if any(&t4) {
			let t7: [uint32x4_t; 8];
			if (4u32) == 4u32 && ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52u64 as usize) as *const u32).read_unaligned())) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 && all(&t4) {
				let t8 = ((x0 as *const *const u8).read_unaligned() as *const u8).add(((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52u64 as usize) as *const u32).read_unaligned())) as usize) * 1);
				let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vld1q_u32((t8 as *const u32).add(4 * r)));
				t7 = t9;
			} else {
				let mut t10 = [Z; 8];
				if ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52u64 as usize) as *const u32).read_unaligned())) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 && all(&t4) {
					let t11 = ((x0 as *const *const u8).read_unaligned() as *const u8).add(((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52u64 as usize) as *const u32).read_unaligned())) as usize) * 1);
					let t12 = ((4u32) as usize) * 1;
					t10 = ldj_u32(|j| t11.add(j * t12) as *const u8);
				} else {
					let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52u64 as usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
					let t14 = ix_on(t4, t13);
					let t15 = ld_u32((x0 as *const *const u8).read_unaligned() as *const u8, t14, 1);
					t10 = t15;
				}
				t7 = t10;
			}
			t5 = bsl_r(t4, t7, t5);
		}
		{
			t5 = bsl_r(t6, t1, t5);
		}
		x10 = t5;
		let t16 = b22_lisr8_f(l, lid0, x10, x2, x3, arg8);
		let t17 = iota(0u32);
		let t18 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x11_0 = t18;
		let t19 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		x11_4 = t19;
		if (((x9) as u64 + 31) <= u32::MAX as u64 && ((x9) as u64) >= ((x6) as u64)) {
		} else if ((x9) as u64 + 31) < ((x6) as u64) {
			let t20 = cne_r(x10, t1);
			{
				let t21 = add_r(x7, x11_0);
				let t22 = splat(4u32);
				let t23 = mul_r(t22, t21);
				let t24 = splat((x0.wrapping_add(56u64 as usize) as *const u32).read_unaligned());
				let t25 = add_r(t24, t23);
				let t26 = words8(t25);
				stj_u32(t20, t2, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t26[j] as usize * 1));
			}
			let t27 = add_r(x7, x11_0);
			let t28 = add_r(t27, x10);
			let t29 = splat(1u32);
			let t30 = sub_r(t28, t29);
			let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24u64 as usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t32 = words8(t31);
			stjf_u32(t30, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t32[j] as usize * 1));
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t33 = splat(x6);
			let t34 = clt_r(t2, t33);
			let t35 = and_r(live, t34);
			{
				let t36 = cne_r(x10, t1);
				let t37 = and_r(t35, t36);
				{
					let t38 = add_r(x7, x11_0);
					let t39 = splat(4u32);
					let t40 = mul_r(t39, t38);
					let t41 = splat((x0.wrapping_add(56u64 as usize) as *const u32).read_unaligned());
					let t42 = add_r(t41, t40);
					let t43 = words8(t42);
					stj_u32(t37, t2, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t43[j] as usize * 1));
				}
				let t44 = add_r(x7, x11_0);
				let t45 = add_r(t44, x10);
				let t46 = splat(1u32);
				let t47 = sub_r(t45, t46);
				let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24u64 as usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
				let t49 = words8(t48);
				stj_u32(t35, t47, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t49[j] as usize * 1));
			}
		}
		let t50 = add_r(x7, x11_4);
		x7 = t50;
		x8 = (x8).wrapping_add(x3);
	}
	if false {
		let t51 = splat(4u32);
		let t52 = mul_r(t51, x7);
		let t53 = splat((x0.wrapping_add(56u64 as usize) as *const u32).read_unaligned());
		let t54 = add_r(t53, t52);
		let t55 = splat(x6);
		let t56 = words8(t54);
		stjf_u32(t55, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t56[j] as usize * 1));
		((x0 as *const *const u8).read_unaligned().wrapping_add(20u64 as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(x7[7]));
		let t57 = b24_s_f(l, lid0, x1);
		let t58 = b23_sr5ssl_f(l, lid0, x1, arg5, 1u32, t57, x7);
	} else if (((x2) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t59 = iota(x2);
		let t60 = cne_r(t59, t1);
		let t61 = and_r(live, t60);
		{
			live = bic_r(live, t61);
		}
		if any(&live) {
			let t62 = splat(4u32);
			let t63 = mul_r(t62, x7);
			let t64 = splat((x0.wrapping_add(56u64 as usize) as *const u32).read_unaligned());
			let t65 = add_r(t64, t63);
			let t66 = splat(x6);
			let t67 = words8(t65);
			stj_u32(live, t66, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t67[j] as usize * 1));
			let t68 = bits(&live);
			if t68 != 0 {
			    let j = 31 - t68.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(20u64 as usize) as *mut u32).write_unaligned(words8(x7)[j]);
			}
			let t69 = b24_s_p(l, lid0, live, x1);
			let t70 = b23_sr5ssl_p(l, lid0, live, x1, arg5, 1u32, t69, x7);
		}
	}
}

/// `phase_dscan`.
#[inline(always)]
unsafe fn b11_sai40iso8_f(l: &Launch, lid0: u32, x0: *const u8, x1b: *const u8, x1i: u32, x2: u32, x3: u32, arg8_x4: *const u8) {
	let mut x5: u32 = 0;
	let mut x6 = [Z; 16];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9 = [Z; 16];
	let mut x10_0 = [Z; 16];
	let mut x10_8 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = b21_s_f(l, lid0, x0);
	x5 = (((t0).wrapping_add(64u32)).wrapping_sub(1u32)).checked_div(64u32).unwrap_or(0);
	let t1 = splat64(0u64);
	x6 = t1;
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (x5))) { break; }
		x8 = x2.wrapping_add(x7);
		let t2 = iota(x8);
		let t3 = splat(x5);
		let t4 = clt_r(t2, t3);
		let mut t5 = [Z; 16];
		let t6 = mvn_r(t4);
		if any(&t4) {
			let t7 = iota(x1i);
			let t8 = ix_on(t4, t7);
			let t9 = ld_u64(x1b as *const u8, t8, 40);
			let t10 = ix_on(t4, t7);
			let t11 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t10, 40);
			let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32)));
			let t13 = add_r(t11, t12);
			let t14 = add_r(lo(t9), t13);
			let t15 = clt_r(t14, lo(t9));
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t9[(r + 8)], Z, t15[r]));
			let t17 = cat_w(lo(t14), t16);
			let t18: [uint32x4_t; 8] = lo(t17);
			let t19: [uint32x4_t; 8] = hi(t17);
			let t20 = addrs(t18, t19, t4);
			let mut t21 = [Z; 16];
			t21 = ldj_u64(|j| (t20[j] as *const u8) as *const u8);
			t5 = bsl_w(t4, t21, t5);
		}
		{
			t5 = bsl_w(t6, t1, t5);
		}
		x9 = t5;
		let t22 = b25_liso8_f(l, lid0, x9, x2, x3, arg8_x4);
		let t23 = iota(0u32);
		let t24 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t23, 16);
		x10_0 = t24;
		let t25 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(8) as *const u8, t23, 16);
		x10_8 = t25;
		if (((x8) as u64 + 31) <= u32::MAX as u64 && ((x8) as u64) >= ((x5) as u64)) {
		} else if ((x8) as u64 + 31) < ((x5) as u64) {
			let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x6[r], x10_0[r]));
			let t27 = clt_r(t26, lo(x6));
			let t28 = adc_r(hi(x6), hi(x10_0), t27);
			let t29 = cat_w(lo(t26), t28);
			let t30 = iota(x1i);
			let t31 = ld_u64(x1b as *const u8, t30, 40);
			let t32 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t30, 40);
			let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32)));
			let t34 = add_r(t32, t33);
			let t35 = add_r(lo(t31), t34);
			let t36 = clt_r(t35, lo(t31));
			let t37: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t31[(r + 8)], Z, t36[r]));
			let t38 = cat_w(lo(t35), t37);
			let t39 = words16(t38);
			let t40 = words16(t29);
			for j in 0..32 { { ((((t39[32 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t40[32 + j] as u64) << 32 | t40[j] as u64)); } }
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t41 = splat(x5);
			let t42 = clt_r(t2, t41);
			let t43 = and_r(live, t42);
			if any(&t43) {
				let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x6[r], x10_0[r]));
				let t45 = clt_r(t44, lo(x6));
				let t46 = adc_r(hi(x6), hi(x10_0), t45);
				let t47 = cat_w(lo(t44), t46);
				let t48 = iota(x1i);
				let t49 = ix_on(t43, t48);
				let t50 = ld_u64(x1b as *const u8, t49, 40);
				let t51 = ix_on(t43, t48);
				let t52 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t51, 40);
				let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32)));
				let t54 = add_r(t52, t53);
				let t55 = add_r(lo(t50), t54);
				let t56 = clt_r(t55, lo(t50));
				let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t50[(r + 8)], Z, t56[r]));
				let t58 = cat_w(lo(t55), t57);
				let t59 = words16(t58);
				let t60 = words16(t47);
				let t61 = words8(t43);
				for j in 0..32 { if t61[j] != 0 { ((((t59[32 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t60[32 + j] as u64) << 32 | t60[j] as u64)); } }
			}
		}
		let t62: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x6[r], x10_8[r]));
		let t63 = clt_r(t62, lo(x6));
		let t64 = adc_r(hi(x6), hi(x10_8), t63);
		let t65 = cat_w(lo(t62), t64);
		x6 = t65;
		x7 = (x7).wrapping_add(x3);
	}
	if false {
		let t66 = iota(x1i);
		let t67 = ld_u64(x1b as *const u8, t66, 40);
		let t68 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t66, 40);
		let t69 = splat((8u32).wrapping_mul(x5));
		let t70 = add_r(t68, t69);
		let t71 = add_r(lo(t67), t70);
		let t72 = clt_r(t71, lo(t67));
		let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t67[(r + 8)], Z, t72[r]));
		let t74 = cat_w(lo(t71), t73);
		let t75 = words16(t74);
		let t76 = words16(x6);
		for j in 0..32 { { ((((t75[32 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t76[32 + j] as u64) << 32 | t76[j] as u64)); } }
		let t77 = words16(x6);
		{ let j = 31; ((x0 as *const *const u8).read_unaligned().wrapping_add(40u64 as usize) as *mut u64).write_unaligned(((t77[32 + j] as u64) << 32 | t77[j] as u64)); }
	} else if (((x2) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t78 = iota(x2);
		let t79 = [Z; 8];
		let t80 = cne_r(t78, t79);
		let t81 = and_r(live, t80);
		{
			live = bic_r(live, t81);
		}
		if any(&live) {
			let t82 = iota(x1i);
			let t83 = ix_on(live, t82);
			let t84 = ld_u64(x1b as *const u8, t83, 40);
			let t85 = ix_on(live, t82);
			let t86 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t85, 40);
			let t87 = splat((8u32).wrapping_mul(x5));
			let t88 = add_r(t86, t87);
			let t89 = add_r(lo(t84), t88);
			let t90 = clt_r(t89, lo(t84));
			let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t84[(r + 8)], Z, t90[r]));
			let t92 = cat_w(lo(t89), t91);
			let t93 = words16(t92);
			let t94 = words16(x6);
			let t95 = words8(live);
			for j in 0..32 { if t95[j] != 0 { ((((t93[32 + j] as u64) << 32 | t93[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t94[32 + j] as u64) << 32 | t94[j] as u64)); } }
			let t96 = words16(x6);
			let t97 = bits(&live);
			if t97 != 0 { let j = 31 - t97.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add(40u64 as usize) as *mut u64).write_unaligned(((t96[32 + j] as u64) << 32 | t96[j] as u64)); }
		}
	}
}

/// `delta_wide`.
#[inline(always)]
unsafe fn b12_r5s_f(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add(((((a0).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize).wrapping_add(((((a1).wrapping_mul(36u32)) as u64)).wrapping_mul(4u64) as usize);
	return res;
}

/// `runs_len`.
#[inline(always)]
unsafe fn b13_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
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
unsafe fn b14_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> [u8; 64] {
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
	let t1 = b26_s_f(l, lid0, x3_0);
	x3_32 = t1;
	let t2 = b27_s_f(l, lid0, x3_0);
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
	let t4 = b28_r0_f(l, lid0, arg0);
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
unsafe fn b15_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b27_s_f(l, lid0, a0);
	let t1 = b26_s_f(l, lid0, a0);
	res = (t0).wrapping_sub(t1);
	return res;
}

/// `r64`.
#[inline(always)]
unsafe fn b16_s_f(l: &Launch, lid0: u32, x0: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (((x0).wrapping_add(63u32)) & (!(63u32)));
	return res;
}

/// `r64`.
#[inline(always)]
unsafe fn b16_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
unsafe fn b17_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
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
unsafe fn b18_s_f(l: &Launch, lid0: u32, x0: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (24u32).wrapping_mul(((x0).checked_div(1024u32).unwrap_or(0)).wrapping_add(1u32));
	return res;
}

/// `src_arity`.
#[inline(always)]
unsafe fn b19_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (a0.wrapping_add(0u64 as usize) as *const u32).read_unaligned();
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

/// `n_out`.
#[inline(always)]
unsafe fn b21_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (a0.wrapping_add(0u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `ukl_tg_exclusive_sum`.
#[inline(always)]
unsafe fn b22_lisr8_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6: u32 = 0;
	let mut x8 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 8];
	let mut x11 = [Z; 8];
	let mut x12 = [Z; 8];
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x7_0 = [Z; 8];
	let mut x7_4 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
	let t0 = iota(x1);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t0[r], vdupq_n_u32(31u32)));
	x4 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vdupq_n_s32(-5)));
	x5 = t2;
	x6 = (x2).checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		let t3 = [Z; 8];
		x8 = t3;
		let t4 = b29_llp7_f(l, lid0, x0, x4, &mut x8);
		x9 = t4;
		let t5 = sub_r(x9, x0);
		x7_0 = t5;
		x7_4 = x8;
		let mut t6 = [[0u8; 8]; 32];
		let t7 = words8(x7_0);
		let t8 = words8(x7_4);
		for j in 0..32 { (t6[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t7[j]); (t6[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t8[j]); }
		for j in 0..32 { { res[j] = (((t6.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	let t9 = b30_ll_f(l, lid0, x0, x4);
	x10 = t9;
	let t10 = splat(31u32);
	let t11 = ceq_r(x4, t10);
	{
		let t12 = words8(x5);
		stj_u32(t11, x10, |j| (arg8 as *mut u32).add(t12[j] as usize) as *mut u8);
	}
	b3__f(l, lid0);
	if ((x6) <= (32u32)) {
		let t13 = splat(x6);
		let t14 = clt_r(x4, t13);
		let mut t15 = [Z; 8];
		let t16 = mvn_r(t14);
		if any(&t14) {
			let t17 = ix_on(t14, x4);
			let t18 = arg8 as *const u32;
			let mut t19 = [Z; 8];
			let t20 = words8(t17);
			t19 = ldj_u32(|j| t18.add(t20[j] as usize) as *const u8);
			t15 = bsl_r(t14, t19, t15);
		}
		{
			let t21 = [Z; 8];
			t15 = bsl_r(t16, t21, t15);
		}
		x11 = t15;
		let t22 = b30_ll_f(l, lid0, x11, x4);
		x12 = t22;
		let t23 = sub_r(x12, x11);
		let t24 = b32_ll_f(l, lid0, t23, x5);
		let t25 = add_r(t24, x10);
		let t26 = sub_r(t25, x0);
		x7_0 = t26;
		let t27 = b33_ls_f(l, lid0, x12, 31u32);
		x7_4 = t27;
	} else {
		if (((x1) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x1) as u64) || ((0u32) as u64) > ((x1) as u64 + 31))) {
		} else if false {
			x13 = 0u32;
			x14 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x14) < (x6))) { break; }
				x15 = (arg8.wrapping_add((((x14) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				(arg8.wrapping_add((((x14) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13);
				x13 = (x13).wrapping_add(x15);
				let t28 = x14;
				x14 = (x14).wrapping_add(1u32);
			}
			(arg8.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13);
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t29 = [Z; 8];
			let t30 = ceq_r(t0, t29);
			let t31 = and_r(live, t30);
			{
				x13 = 0u32;
				x14 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x14) < (x6))) { break; }
					x15 = (arg8.wrapping_add((((x14) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if any(&t31) { (arg8.wrapping_add((((x14) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
					x13 = (x13).wrapping_add(x15);
					let t32 = x14;
					x14 = (x14).wrapping_add(1u32);
				}
				if any(&t31) { (arg8.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
			}
		}
		b3__f(l, lid0);
		let t33 = arg8 as *const u32;
		let mut t34 = [Z; 8];
		let t35 = words8(x5);
		t34 = ldj_u32(|j| t33.add(t35[j] as usize) as *const u8);
		let t36 = add_r(t34, x10);
		let t37 = sub_r(t36, x0);
		x7_0 = t37;
		let t38 = splat((arg8.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x7_4 = t38;
	}
	b3__f(l, lid0);
	let mut t39 = [[0u8; 8]; 32];
	let t40 = words8(x7_0);
	let t41 = words8(x7_4);
	for j in 0..32 { (t39[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t40[j]); (t39[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t41[j]); }
	for j in 0..32 { { res[j] = (((t39.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `rel_claim_rows`.
#[inline(always)]
unsafe fn b23_sr5ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, arg5: *const u8, x2: u32, x3: u32, x4: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x5 = (x3).wrapping_add(40u32);
	x6 = (x0.wrapping_add((((x5).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned();
	x7 = (x0.wrapping_add((((x5).wrapping_add(20u32)) as u64) as usize) as *const u32).read_unaligned();
	let t0 = b34_sss_p(l, lid0, live, x0, (x5).wrapping_add(24u32), 8u32);
	x8 = t0;
	x9 = (x0.wrapping_add((((x5).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned();
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = b35_ss_p(l, lid0, t1, x9, x6);
		let t3: u64 = t2;
		let t4 = splat((t3) as u32);
		let t5 = splat(((t3) >> 32) as u32);
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t4[r], t5[r], x4[r], Z));
		t1 = and_r(t1, t6);
		if !(any(&t1)) { break; }
		let t7 = b36_ss_p(l, lid0, t1, x9, x6);
		x10 = ((t7) as u32);
		x11 = 0u32;
		let mut t8 = t1;
		loop {
			// Lanes part: each its own rounds.
			let t9 = splat(if ((x11) < (x7)) { u32::MAX } else { 0 });
			t8 = and_r(t8, t9);
			if !(any(&t8)) { break; }
			x12 = (x8).wrapping_add((x11).wrapping_mul(776u32));
			x13 = (x10).wrapping_mul((x0.wrapping_add((((x12).wrapping_add(0u32)) as u64) as usize) as *const u32).read_unaligned());
			let t10: u32;
			if ((x13) >= (16384u32)) {
				t10 = 16384u32;
			} else {
				t10 = 64u32;
			}
			let t11 = b37_r5sss_p(l, lid0, t8, arg5, x2, x13, t10);
			x14 = t11;
			let t12 = splat(4294967295u32);
			let t13 = ceq_r(x14, t12);
			let t14 = and_r(t8, t13);
			{
				let t15 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t14, t15, res);
				live = bic_r(live, t14);
			}
			let t16 = and_r(t8, live);
			if any(&t16) {
				let t17: u64 = ((((x12) as i64)) as u64);
				let t18 = splat((t17) as u32);
				let t19 = splat(((t17) >> 32) as u32);
				let t20 = clt_r(x14, t18);
				let t21 = sub_r(x14, t18);
				let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, t19[r], t20[r]));
				let t23 = cat_w(t21, t22);
				let t24 = words16(t23);
				let t25 = bits(&t16);
				if t25 != 0 { let j = 31 - t25.leading_zeros() as usize; (x0.wrapping_add(((((x12).wrapping_add(8u32)).wrapping_add((8u32).wrapping_mul(x9))) as u64) as usize) as *mut i64).write_unaligned((((t24[32 + j] as u64) << 32 | t24[j] as u64) as i64)); }
			}
			let t26 = and_r(t8, live);
			let t27 = x11;
			x11 = (x11).wrapping_add(1u32);
			t8 = and_r(t8, live);
		}
		let t28 = and_r(t1, live);
		if any(&t28) {
			if any(&t28) { (x0.wrapping_add((((x5).wrapping_add(12u32)) as u64) as usize) as *mut u32).write_unaligned((x9).wrapping_add(1u32)); }
			let t29 = b35_ss_p(l, lid0, t28, (x9).wrapping_add(1u32), x6);
			if any(&t28) { (x0.wrapping_add((((x5).wrapping_add(4u32)) as u64) as usize) as *mut u32).write_unaligned(((t29) as u32)); }
		}
		let t30 = and_r(t1, live);
		let t31 = x9;
		x9 = (x9).wrapping_add(1u32);
		t1 = and_r(t1, live);
	}
	if any(&live) {
		let t32 = splat((x0.wrapping_add((((x5).wrapping_add(0u32)) as u64) as usize) as *const u32).read_unaligned());
		let t33 = add_r(t32, x4);
		let t34 = bits(&live);
		if t34 != 0 {
		    let j = 31 - t34.leading_zeros() as usize;
		    (x0.wrapping_add((((x5).wrapping_add(0u32)) as u64) as usize) as *mut u32).write_unaligned(words8(t33)[j]);
		}
		let t35 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t35, res);
		live = bic_r(live, live);
	}
	res
}

/// `rel_claim_rows`.
#[inline(always)]
unsafe fn b23_sr5ssl_f(l: &Launch, lid0: u32, x0: *const u8, arg5: *const u8, x2: u32, x3: u32, x4: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	x5 = (x3).wrapping_add(40u32);
	x6 = (x0.wrapping_add((((x5).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned();
	x7 = (x0.wrapping_add((((x5).wrapping_add(20u32)) as u64) as usize) as *const u32).read_unaligned();
	let t0 = b34_sss_f(l, lid0, x0, (x5).wrapping_add(24u32), 8u32);
	x8 = t0;
	x9 = (x0.wrapping_add((((x5).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned();
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = b35_ss_p(l, lid0, t1, x9, x6);
		let t3: u64 = t2;
		let t4 = splat((t3) as u32);
		let t5 = splat(((t3) >> 32) as u32);
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t4[r], t5[r], x4[r], Z));
		t1 = and_r(t1, t6);
		if !(any(&t1)) { break; }
		let t7 = b36_ss_p(l, lid0, t1, x9, x6);
		x10 = ((t7) as u32);
		x11 = 0u32;
		let mut t8 = t1;
		loop {
			// Lanes part: each its own rounds.
			let t9 = splat(if ((x11) < (x7)) { u32::MAX } else { 0 });
			t8 = and_r(t8, t9);
			if !(any(&t8)) { break; }
			x12 = (x8).wrapping_add((x11).wrapping_mul(776u32));
			x13 = (x10).wrapping_mul((x0.wrapping_add((((x12).wrapping_add(0u32)) as u64) as usize) as *const u32).read_unaligned());
			let t10: u32;
			if ((x13) >= (16384u32)) {
				t10 = 16384u32;
			} else {
				t10 = 64u32;
			}
			let t11 = b37_r5sss_p(l, lid0, t8, arg5, x2, x13, t10);
			x14 = t11;
			let t12 = splat(4294967295u32);
			let t13 = ceq_r(x14, t12);
			let t14 = and_r(t8, t13);
			{
				let t15 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t14, t15, res);
				live = bic_r(live, t14);
			}
			let t16 = and_r(t8, live);
			if any(&t16) {
				let t17: u64 = ((((x12) as i64)) as u64);
				let t18 = splat((t17) as u32);
				let t19 = splat(((t17) >> 32) as u32);
				let t20 = clt_r(x14, t18);
				let t21 = sub_r(x14, t18);
				let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, t19[r], t20[r]));
				let t23 = cat_w(t21, t22);
				let t24 = words16(t23);
				let t25 = bits(&t16);
				if t25 != 0 { let j = 31 - t25.leading_zeros() as usize; (x0.wrapping_add(((((x12).wrapping_add(8u32)).wrapping_add((8u32).wrapping_mul(x9))) as u64) as usize) as *mut i64).write_unaligned((((t24[32 + j] as u64) << 32 | t24[j] as u64) as i64)); }
			}
			let t26 = and_r(t8, live);
			let t27 = x11;
			x11 = (x11).wrapping_add(1u32);
			t8 = and_r(t8, live);
		}
		let t28 = and_r(t1, live);
		if any(&t28) {
			if any(&t28) { (x0.wrapping_add((((x5).wrapping_add(12u32)) as u64) as usize) as *mut u32).write_unaligned((x9).wrapping_add(1u32)); }
			let t29 = b35_ss_p(l, lid0, t28, (x9).wrapping_add(1u32), x6);
			if any(&t28) { (x0.wrapping_add((((x5).wrapping_add(4u32)) as u64) as usize) as *mut u32).write_unaligned(((t29) as u32)); }
		}
		let t30 = and_r(t1, live);
		let t31 = x9;
		x9 = (x9).wrapping_add(1u32);
		t1 = and_r(t1, live);
	}
	if any(&live) {
		let t32 = splat((x0.wrapping_add((((x5).wrapping_add(0u32)) as u64) as usize) as *const u32).read_unaligned());
		let t33 = add_r(t32, x4);
		let t34 = bits(&live);
		if t34 != 0 {
		    let j = 31 - t34.leading_zeros() as usize;
		    (x0.wrapping_add((((x5).wrapping_add(0u32)) as u64) as usize) as *mut u32).write_unaligned(words8(t33)[j]);
		}
		let t35 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t35, res);
		live = bic_r(live, live);
	}
	res
}

/// `parts_rel`.
#[inline(always)]
unsafe fn b24_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (((x0.wrapping_add(344u64 as usize) as *const u64).read_unaligned()) as u32);
	return res;
}

/// `parts_rel`.
#[inline(always)]
unsafe fn b24_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (((x0.wrapping_add(344u64 as usize) as *const u64).read_unaligned()) as u32);
	return res;
}

/// `ukl_tg_exclusive_sum_u64`.
#[inline(always)]
unsafe fn b25_liso8_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32, x2: u32, arg8_x3: *const u8) -> [[u8; 16]; 32] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6: u32 = 0;
	let mut x7 = [Z; 16];
	let mut x8: u32 = 0;
	let mut x9 = [Z; 16];
	let mut x10 = [Z; 16];
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_0 = [Z; 16];
	let mut x14_8: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 32] = [[0u8; 16]; 32];
	let t0 = iota(x1);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t0[r], vdupq_n_u32(31u32)));
	x4 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vdupq_n_s32(-5)));
	x5 = t2;
	x6 = (x2).checked_div(32u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x8) < (32u32))) { break; }
		let t3 = b38_ls_f(l, lid0, x7, x8);
		x9 = t3;
		let t4 = splat(x8);
		let t5 = cge_r(x4, t4);
		{
			let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x7[r], x9[r]));
			let t7 = clt_r(t6, lo(x7));
			let t8 = adc_r(hi(x7), hi(x9), t7);
			let t9 = cat_w(lo(t6), t8);
			x7 = bsl_w(t5, t9, x7);
		}
		x8 = (x8).wrapping_shl((1u32) as u32);
	}
	let t10 = splat(31u32);
	let t11 = ceq_r(x4, t10);
	{
		let t12: [uint32x4_t; 8] = lo(x7);
		let t13 = splat(2u32);
		let t14 = mul_r(t13, x5);
		let t15 = words8(t14);
		stj_u32(t11, t12, |j| (arg8_x3 as *mut u32).add(t15[j] as usize) as *mut u8);
		let t16: [uint32x4_t; 8] = hi(x7);
		let t17 = mul_r(t13, x5);
		let t18 = splat(1u32);
		let t19 = add_r(t17, t18);
		let t20 = words8(t19);
		stj_u32(t11, t16, |j| (arg8_x3 as *mut u32).add(t20[j] as usize) as *mut u8);
	}
	b3__f(l, lid0);
	let t21 = splat64(0u64);
	x10 = t21;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x12) < (x6))) { break; }
		x13 = ((((((arg8_x3.wrapping_add((((((2u32).wrapping_mul(x12)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8_x3.wrapping_add(((((2u32).wrapping_mul(x12)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)));
		let t22 = splat(x12);
		let t23 = clt_r(t22, x5);
		let mut t24 = [Z; 16];
		let t25 = mvn_r(t23);
		{
			let t26 = splat64(x13);
			t24 = bsl_w(t23, t26, t24);
		}
		{
			t24 = bsl_w(t25, t21, t24);
		}
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x10[r], t24[r]));
		let t28 = clt_r(t27, lo(x10));
		let t29 = adc_r(hi(x10), hi(t24), t28);
		let t30 = cat_w(lo(t27), t29);
		x10 = t30;
		x11 = (x11).wrapping_add(x13);
		let t31 = x12;
		x12 = (x12).wrapping_add(1u32);
	}
	b3__f(l, lid0);
	let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x10[r], x7[r]));
	let t33 = clt_r(t32, lo(x10));
	let t34 = adc_r(hi(x10), hi(x7), t33);
	let t35 = cat_w(lo(t32), t34);
	let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t35[r], x0[r]));
	let t37: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t35[r], x0[r]));
	let t38 = sbc_r(hi(t35), hi(x0), t36);
	let t39 = cat_w(t37, t38);
	x14_0 = t39;
	x14_8 = x11;
	let mut t40 = [[0u8; 16]; 32];
	let t41 = words16(x14_0);
	for j in 0..32 { (t40[j].as_mut_ptr().add(0) as *mut u64).write_unaligned(((t41[32 + j] as u64) << 32 | t41[j] as u64)); (t40[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..32 { { res[j] = (((t40.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `rel_start`.
#[inline(always)]
unsafe fn b26_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_end`.
#[inline(always)]
unsafe fn b27_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b26_s_f(l, lid0, x0);
	let t1 = b39_ss_f(l, lid0, x0, 0u64);
	res = (t0).wrapping_add(t1);
	return res;
}

/// `delta_work`.
#[inline(always)]
unsafe fn b28_r0_f(l: &Launch, lid0: u32, arg0: *const u8) -> *const u8 {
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

/// `ukl_sg_inclusive_sum_total`.
#[inline(always)]
unsafe fn b29_llp7_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = b30_ll_f(l, lid0, x0, x1);
	x3 = t0;
	let t1 = b33_ls_f(l, lid0, x3, 31u32);
	(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = t1;
	res = x3;
	return res;
}

/// `ukl_sg_inclusive_sum`.
#[inline(always)]
unsafe fn b30_ll_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = b41_ll_f(l, lid0, x0, x1);
	res = t0;
	return res;
}


/// `ukl_sg_shuffle`.
#[inline(always)]
unsafe fn b32_ll_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = splat(31u32);
	let t1 = and_r(x1, t0);
	let t2 = words8(x0);
	let t3 = words8(t1);
	let mut t4 = [0u32; 32];
	for j in 0..32 { let v: u32 = match Some(t3[j] as usize & 31) { Some(s) if (4294967295u32 >> s) & 1 != 0 => t2[s], Some(_) if !false => 0, _ => 0 }; t4[j] = v; }
	let t5 = regs8(t4);
	res = t5;
	return res;
}

/// `ukl_sg_shuffle`.
#[inline(always)]
unsafe fn b33_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = words8(x0);
	let t1 = splat(((x1) & (31u32)));
	let t2 = words8(t1);
	let mut t3 = [0u32; 32];
	for j in 0..32 { let v: u32 = match Some(t2[j] as usize & 31) { Some(s) if (4294967295u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	let t4 = regs8(t3);
	res = t4;
	return res;
}

/// `span_at`.
#[inline(always)]
unsafe fn b34_sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (((((((x1) & (!((x2).wrapping_sub(1u32))))) as i64)).wrapping_add(((((x0.wrapping_add(((x1) as u64) as usize) as *const i32).read_unaligned()) as i64)).wrapping_mul(((x2) as i64)))) as u32);
	return res;
}

/// `span_at`.
#[inline(always)]
unsafe fn b34_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (((((((x1) & (!((x2).wrapping_sub(1u32))))) as i64)).wrapping_add(((((x0.wrapping_add(((x1) as u64) as usize) as *const i32).read_unaligned()) as i64)).wrapping_mul(((x2) as i64)))) as u32);
	return res;
}

/// `chunks_hold`.
#[inline(always)]
unsafe fn b35_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32, x1: u32) -> u64 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x2 = (x0).checked_div(4u32).unwrap_or(0);
	let t0 = b36_ss_p(l, lid0, live, x0, x1);
	res = ((((1u64).wrapping_shl((((x2) as u64)) as u32)).wrapping_sub(1u64)).wrapping_shl((((x1) as u64)) as u32)).wrapping_add(((((x0).checked_rem(4u32).unwrap_or(0)) as u64)).wrapping_mul(t0));
	return res;
}

/// `chunk_rows`.
#[inline(always)]
unsafe fn b36_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = (1u64).wrapping_shl((((((x1).wrapping_add((x0).checked_div(4u32).unwrap_or(0))).wrapping_sub(2u32)) as u64)) as u32);
	return res;
}

/// `claim`.
#[inline(always)]
unsafe fn b37_r5sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2: u32, x3: u32) -> [uint32x4_t; 8] {
	let mut x4: *const u8 = core::ptr::null();
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add(((((60u32).wrapping_add(x1)) as u64)).wrapping_mul(4u64) as usize);
	let t0 = splat((x4 as *const u32).read_unaligned());
	x5 = t0;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = and_r(t1, t2);
		if !(any(&t1)) { break; }
		let t3 = splat(x3);
		let t4 = add_r(x5, t3);
		let t5 = splat(1u32);
		let t6 = sub_r(t4, t5);
		let t7 = splat(!((x3).wrapping_sub(1u32)));
		let t8 = and_r(t6, t7);
		x6 = t8;
		let t9 = b43_r5sal1_p(l, lid0, t1, arg5, x1, ((((x2) as u64)) as usize as *const u8), x6);
		let t10 = mvn_r(t9);
		let t11 = and_r(t1, t10);
		{
			let t12 = splat(4294967295u32);
			res = bsl_r(t11, t12, res);
			live = bic_r(live, t11);
		}
		let t13 = and_r(t1, live);
		if any(&t13) {
			let t14 = splat(x2);
			let t15 = add_r(x6, t14);
			let t16 = b44_sll_p(l, lid0, t13, x4, x5, t15);
			x7 = t16;
			let t17 = ceq_r(x7, x5);
			let t18 = and_r(t13, t17);
			{
				res = bsl_r(t18, x6, res);
				live = bic_r(live, t18);
			}
			let t19 = and_r(t13, live);
			if any(&t19) {
				x5 = x7;
			}
		}
		let t20 = and_r(t1, live);
		t1 = and_r(t1, live);
	}
	res
}

/// `ukl_sg_shuffle_up_u64`.
#[inline(always)]
unsafe fn b38_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 16] {
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x0);
	let t1 = b45_ls_f(l, lid0, t0, x1);
	x2 = t1;
	let t2: [uint32x4_t; 8] = hi(x0);
	let t3 = b45_ls_f(l, lid0, t2, x1);
	x3 = t3;
	let t4 = cat_w([Z; 8], lo(x3));
	let t5 = orr_r(lo(t4), x2);
	let t6 = cat_w(t5, hi(t4));
	res = t6;
	return res;
}

/// `clif_rel_len`.
#[inline(always)]
unsafe fn b39_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64) -> u32 {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b46_ss_f(l, lid0, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}


/// `ukl_sg_inclusive_sum_ref`.
#[inline(always)]
unsafe fn b41_ll_f(l: &Launch, lid0: u32, mut x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	x2 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x2) < (32u32))) { break; }
		let t0 = b45_ls_f(l, lid0, x0, x2);
		x3 = t0;
		let t1 = splat(x2);
		let t2 = cge_r(x1, t1);
		{
			let t3 = add_r(x0, x3);
			x0 = bsl_r(t2, t3, x0);
		}
		x2 = (x2).wrapping_shl((1u32) as u32);
	}
	res = x0;
	return res;
}


/// `reach`.
#[inline(always)]
unsafe fn b43_r5sal1_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2b: *const u8, x2i: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x2i);
	let t1: u64 = ((x2b) as usize as u64);
	let t2 = splat((t1) as u32);
	let t3 = splat(((t1) >> 32) as u32);
	let t4 = add_r(t2, t0);
	let t5 = clt_r(t4, t2);
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t3[r], Z, t5[r]));
	let t7 = cat_w(lo(t4), t6);
	let t8: u64 = (((arg5.wrapping_add((((x1) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64);
	let t9 = splat((t8) as u32);
	let t10 = splat(((t8) >> 32) as u32);
	let t11 = lt64_r(t9, t10, lo(t7), hi(t7));
	let t12 = mvn_r(t11);
	let t13 = and_r(live, t12);
	{
		let t14 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t13, t14, res);
		live = bic_r(live, t13);
	}
	if any(&live) {
		let t15: [uint32x4_t; 8] = lo(x2i);
		let t16: u64 = ((x2b) as usize as u64);
		let t17 = splat((t16) as u32);
		let t18 = splat(((t16) >> 32) as u32);
		let t19 = add_r(t17, t15);
		let t20 = clt_r(t19, t17);
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t18[r], Z, t20[r]));
		let t22 = cat_w(lo(t19), t21);
		let t23: u64 = 4294967295u64;
		let t24 = splat((t23) as u32);
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t24[r], Z, t22[r], t22[(r + 8)]));
		let mut t26 = [Z; 8];
		let t27 = and_r(live, t25);
		let t28 = bic_r(live, t25);
		{
			let t29 = splat(4294967295u32);
			t26 = bsl_r(t27, t29, t26);
		}
		{
			let t30: [uint32x4_t; 8] = lo(x2i);
			let t31: u64 = ((x2b) as usize as u64);
			let t32 = splat((t31) as u32);
			let t33 = splat(((t31) >> 32) as u32);
			let t34 = add_r(t32, t30);
			let t35 = clt_r(t34, t32);
			let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t33[r], Z, t35[r]));
			let t37 = cat_w(lo(t34), t36);
			let t38: [uint32x4_t; 8] = lo(t37);
			t26 = bsl_r(t28, t38, t26);
		}
		let t39 = b48_o5l_p(l, lid0, live, arg5.wrapping_add(((((30u32).wrapping_add(x1)) as u64)).wrapping_mul(4u64) as usize), t26);
		if any(&live) { (arg5.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32); }
		let t40 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t40, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_atomic_cas`.
#[inline(always)]
unsafe fn b44_sll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words8(x1);
	let t1 = words8(x2);
	let mut t2 = [0u32; 32];
	let t3 = words8(live);
	for j in 0..32 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((x0 as *mut u32)).compare_exchange((t0[j] as u32), (t1[j] as u32), Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	let t4: [uint32x4_t; 8] = [vld1q_u32(t2.as_ptr().add(0)), vld1q_u32(t2.as_ptr().add(4)), vld1q_u32(t2.as_ptr().add(8)), vld1q_u32(t2.as_ptr().add(12)), vld1q_u32(t2.as_ptr().add(16)), vld1q_u32(t2.as_ptr().add(20)), vld1q_u32(t2.as_ptr().add(24)), vld1q_u32(t2.as_ptr().add(28))];
	res = t4;
	return res;
}

/// `ukl_sg_shuffle_up`.
#[inline(always)]
unsafe fn b45_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = words8(x0);
	let t1 = splat(x1);
	let t2 = words8(t1);
	let mut t3 = [0u32; 32];
	for j in 0..32 { let v: u32 = match (j as usize).checked_sub(t2[j] as usize) { Some(s) if (4294967295u32 >> s) & 1 != 0 => t0[s], Some(_) if !true => 0, _ => t0[j] }; t3[j] = v; }
	let t4 = regs8(t3);
	x2 = t4;
	let t5 = iota(lid0);
	let t6 = splat(x1);
	let t7 = cge_r(t5, t6);
	let mut t8 = [Z; 8];
	let t9 = mvn_r(t7);
	{
		t8 = bsl_r(t7, x2, t8);
	}
	{
		t8 = bsl_r(t9, x0, t8);
	}
	res = t8;
	return res;
}

/// `clif_rows_len`.
#[inline(always)]
unsafe fn b46_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64) -> u32 {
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


/// `ukl_atomic_max`.
#[inline(always)]
unsafe fn b48_o5l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5_x0: *const u8, x1: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(live[r], x1[r], Z));
	let t1 = vmaxvq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(t0[0], t0[1]), t0[2]), t0[3]), t0[4]), t0[5]), t0[6]), t0[7]));
	if t1 != 0 { AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(t1, Relaxed); }
	return res;
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn consolidate_pscan_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "consolidate_pscan: a group of one SIMD group (32 threads)");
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
	let mut t722: bool = !(arg6).is_null();
	if t722 {
		let mut t723: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t723 {
			t723 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t724: bool = t723;
		if !t724 {
			t724 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t722 = t724;
	}
	if t722 {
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
