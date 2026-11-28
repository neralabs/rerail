//! `consolidate_sketch` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `consolidate_sketch_inner`.
#[inline(always)]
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
	b7_ssslisr8o8r5_f(l, lid0, t27.as_ptr(), x17, t31, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `delta_instance`.
#[inline(always)]
unsafe fn b1_r5ssp7_f(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32, x3: &mut [uint32x4_t; 8]) -> u32 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b8_r5s_f(l, lid0, arg5, x1);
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
		let t1 = b9_s_f(l, lid0, x4_8);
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
		let t4 = b10_r0s_f(l, lid0, arg0, x6);
		let t5 = b11_s_f(l, lid0, t4.as_ptr());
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
	let t0 = b12_s_f(l, lid0, 552u32);
	x2_0 = x0.wrapping_add(((t0) as u64) as usize);
	x2_8 = x1;
	x2_12 = (((x1).wrapping_add(64u32)).wrapping_sub(1u32)).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	let t1 = b12_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t1;
	x2_20 = x3;
	let t2 = b12_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t2;
	x2_24 = x3;
	let t3 = b12_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t3;
	x2_28 = x3;
	let t4 = b12_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul((x2_12).wrapping_add(1u32))));
	x3 = t4;
	x2_32 = x3;
	let t5 = b12_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul((x2_12).wrapping_add(1u32))));
	x3 = t5;
	x2_36 = x3;
	let t6 = b12_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t6;
	x2_40 = x3;
	let t7 = b12_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t7;
	x2_44 = x3;
	let t8 = b12_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t8;
	x2_48 = x3;
	let t9 = b12_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul((x1).wrapping_add(1u32))));
	x3 = t9;
	x2_52 = x3;
	let t10 = b12_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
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
unsafe fn b6_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = b13_ss_p(l, lid0, live, x0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b6_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	let t0 = b13_ss_f(l, lid0, x0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b6_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b13_sl_p(l, lid0, live, x0, x1);
	let t1: u64 = 16u64;
	let t2 = splat((t1) as u32);
	let t3 = add_r(lo(t0), t2);
	let t4 = clt_r(t3, lo(t0));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t0[(r + 8)], Z, t4[r]));
	let t6 = cat_w(lo(t3), t5);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8: [uint32x4_t; 8] = hi(t6);
	let t9 = addrs(t7, t8, live);
	let mut t10 = [Z; 16];
	t10 = ldj_u64(|j| (t9[j] as *const u8) as *const u8);
	res = t10;
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b6_sl_f(l: &Launch, lid0: u32, x0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = b13_sl_f(l, lid0, x0, x1);
	let t1: u64 = 16u64;
	let t2 = splat((t1) as u32);
	let t3 = add_r(lo(t0), t2);
	let t4 = clt_r(t3, lo(t0));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t0[(r + 8)], Z, t4[r]));
	let t6 = cat_w(lo(t3), t5);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8: [uint32x4_t; 8] = hi(t6);
	let t9 = addrs(t7, t8, splat(u32::MAX));
	let mut t10 = [Z; 16];
	t10 = ldj_u64(|j| (t9[j] as *const u8) as *const u8);
	res = t10;
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b6_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	let t0 = b13_r0s_f(l, lid0, arg0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `phase_sketch`.
#[inline]
unsafe fn b7_ssslisr8o8r5_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8, arg5: *const u8) {
    let a0: u32 = (x0.wrapping_add(32u64 as usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9 = [Z; 16];
	let mut x10: *const u8 = core::ptr::null();
	let mut x11 = [Z; 8];
	let mut x12 = [Z; 8];
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21 = [Z; 8];
	let mut x22: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = splat(84352u32);
	let t1 = mul_r(x3, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3: u64 = ((x2.wrapping_add(((((383u32) & (!(63u32)))) as u64) as usize)) as usize as u64);
	let t4 = splat((t3) as u32);
	let t5 = splat(((t3) >> 32) as u32);
	let t6 = add_r(t4, t2);
	let t7 = clt_r(t6, t4);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t5[r], Z, t7[r]));
	let t9 = cat_w(lo(t6), t8);
	let t10 = cat_w(lo(t9), hi(t9));
	x9 = t10;
	let t11: [uint32x4_t; 8] = lo(x9);
	let t12: [uint32x4_t; 8] = hi(x9);
	let t13 = addrs(t11, t12, splat(u32::MAX));
	x10 = ((0u64) as u64 as usize as *const u8);
	let t14 = splat(4294967295u32);
	x11 = t14;
	let t15 = [Z; 8];
	x12 = t15;
	if ((a0) != (4294967295u32)) {
		let t16 = b6_ss_f(l, lid0, a1, a0);
		x10 = t16;
		x13 = (((x10.wrapping_add(336u64 as usize) as *const u64).read_unaligned()) as u32);
		let t17 = b14_sss_f(l, lid0, x10, (x13).wrapping_add(216u32), 1u32);
		x14 = t17;
		let t18 = b15_ss_f(l, lid0, x10, (x13).wrapping_add(216u32));
		let t19 = splat(8u32);
		let t20 = mul_r(t19, x3);
		let t21 = splat(t18);
		let t22 = cgt_r(t21, t20);
		let mut t23: [uint32x4_t; 8] = t22;
		if any(&t22) {
			let t24 = mul_r(t19, x3);
			let t25 = splat(x14);
			let t26 = add_r(t25, t24);
			let t27 = b15_sl_p(l, lid0, t22, x10, t26);
			let t28 = cgt_r(t27, t15);
			t23 = bsl_r(t22, t28, t23);
		}
		if any(&t23) {
			let t29 = mul_r(t19, x3);
			let t30 = splat(x14);
			let t31 = add_r(t30, t29);
			let t32 = b14_sls_f(l, lid0, x10, t31, 1u32);
			x11 = t32;
			let t33 = mul_r(t19, x3);
			let t34 = splat(x14);
			let t35 = add_r(t34, t33);
			let t36 = b15_sl_f(l, lid0, x10, t35);
			let t37 = add_r(x11, t36);
			x12 = t37;
		}
	}
	let t38 = cne_r(x11, t14);
	if any(&t38) {
		b16_lsllis_f(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	b3__f(l, lid0);
	let t39 = b17_s_f(l, lid0, x1);
	x15 = t39;
	let t40 = b18_s_f(l, lid0, x1);
	x16 = t40;
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else if false {
		b19_l_f(l, lid0, x9);
		let t41 = cne_r(x11, t14);
		let mut t42: [uint32x4_t; 8] = t41;
		if any(&t41) {
			let t43 = b20_lsll_p(l, lid0, t41, x9, x10, x11, x12);
			let t44 = mvn_r(t43);
			t42 = bsl_r(t41, t44, t42);
		}
		if any(&t42) {
			b19_l_f(l, lid0, x9);
		}
		x17 = 0u32;
		let t45 = b21_ss_f(l, lid0, x1, x15);
		x18 = t45;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x17) < (x18))) { break; }
			let t46 = b23_sssl_f(l, lid0, x1, x15, x17, x3);
			b22_lls_p(l, lid0, splat(u32::MAX), x9, t46, 1u64);
			let t47 = x17;
			x17 = (x17).wrapping_add(1u32);
		}
		x19 = 0u32;
		let t48 = b21_ss_f(l, lid0, x1, x16);
		x20 = t48;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x19) < (x20))) { break; }
			let t49 = b23_ssss_f(l, lid0, x1, x16, x19, 1u32);
			let t50: [uint32x4_t; 8] = lo(t49);
			let t51 = b25_ssll_f(l, lid0, a1, a0, t50, x3);
			b24_lls_f(l, lid0, x9, t51, 1u64);
			let t52 = x19;
			x19 = (x19).wrapping_add(1u32);
		}
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t53 = iota(x4);
		let t54 = ceq_r(t53, t15);
		let t55 = and_r(live, t54);
		if any(&t55) {
			b19_l_p(l, lid0, t55, x9);
			let t56 = cne_r(x11, t14);
			let t57 = and_r(t55, t56);
			let mut t58: [uint32x4_t; 8] = t56;
			if any(&t57) {
				let t59 = b20_lsll_p(l, lid0, t57, x9, x10, x11, x12);
				let t60 = mvn_r(t59);
				t58 = bsl_r(t57, t60, t58);
			}
			let t61 = and_r(t58, t55);
			if any(&t61) {
				b19_l_p(l, lid0, t55, x9);
			}
			x17 = 0u32;
			let t62 = b21_ss_p(l, lid0, t55, x1, x15);
			x18 = t62;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x17) < (x18))) { break; }
				let t63 = b23_sssl_p(l, lid0, t55, x1, x15, x17, x3);
				b22_lls_p(l, lid0, t55, x9, t63, 1u64);
				let t64 = x17;
				x17 = (x17).wrapping_add(1u32);
			}
			x19 = 0u32;
			let t65 = b21_ss_p(l, lid0, t55, x1, x16);
			x20 = t65;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x19) < (x20))) { break; }
				let t66 = b23_ssss_p(l, lid0, t55, x1, x16, x19, 1u32);
				let t67: [uint32x4_t; 8] = lo(t66);
				let t68 = b25_ssll_p(l, lid0, t55, a1, a0, t67, x3);
				b24_lls_p(l, lid0, t55, x9, t68, 1u64);
				let t69 = x19;
				x19 = (x19).wrapping_add(1u32);
			}
		}
	}
	b3__f(l, lid0);
	let t70 = b26_lssisr8_f(l, lid0, x9, ((0u64) as u64 as usize as *const u8), 0u32, x4, x5, arg8);
	x21 = t70;
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else if false {
		let t71 = b27_r5sls_f(l, lid0, arg5, 1u32, x21, 8u32);
		(arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t71[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t72 = iota(x4);
		let t73 = ceq_r(t72, t15);
		let t74 = and_r(live, t73);
		{
			let t75 = b27_r5sls_p(l, lid0, t74, arg5, 1u32, x21, 8u32);
			let t76 = bits(&t74);
			if t76 != 0 {
			    let j = 31 - t76.leading_zeros() as usize;
			    (arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t75)[j]);
			}
		}
	}
	b3__f(l, lid0);
	x22 = (arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x22) == (4294967295u32)) {
		return;
	}
	let t77 = b26_lssisr8_f(l, lid0, x9, x1, x22, x4, x5, arg8);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else if false {
		let t78 = b14_sss_f(l, lid0, x1, (x15).wrapping_add(216u32), 1u32);
		let t79 = splat(8u32);
		let t80 = mul_r(t79, x3);
		let t81 = splat(t78);
		let t82 = add_r(t81, t80);
		b28_slsls_f(l, lid0, x1, t82, x22, x21, 1u32);
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t83 = iota(x4);
		let t84 = ceq_r(t83, t15);
		let t85 = and_r(live, t84);
		{
			let t86 = b14_sss_p(l, lid0, t85, x1, (x15).wrapping_add(216u32), 1u32);
			let t87 = splat(8u32);
			let t88 = mul_r(t87, x3);
			let t89 = splat(t86);
			let t90 = add_r(t89, t88);
			b28_slsls_p(l, lid0, t85, x1, t90, x22, x21, 1u32);
		}
	}
}

/// `delta_wide`.
#[inline(always)]
unsafe fn b8_r5s_f(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add(((((a0).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize).wrapping_add(((((a1).wrapping_mul(36u32)) as u64)).wrapping_mul(4u64) as usize);
	return res;
}

/// `runs_len`.
#[inline(always)]
unsafe fn b9_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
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
unsafe fn b10_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> [u8; 64] {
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
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = b6_ss_p(l, lid0, live, x0, x1);
	x2 = t0;
	x3_0 = x2.wrapping_add((x2.wrapping_add(336u64 as usize) as *const u64).read_unaligned() as usize);
	x3_8 = x2.wrapping_add((x2.wrapping_add(344u64 as usize) as *const u64).read_unaligned() as usize);
	x3_16 = x2.wrapping_add((x2.wrapping_add(352u64 as usize) as *const u64).read_unaligned() as usize);
	let t1 = b29_s_p(l, lid0, live, x3_0);
	x3_32 = t1;
	let t2 = b30_s_p(l, lid0, live, x3_0);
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
	let t4 = b31_s_p(l, lid0, live, x0);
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

/// `layer_of`.
#[inline(always)]
unsafe fn b10_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> [u8; 64] {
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
	let t0 = b6_ss_f(l, lid0, x0, x1);
	x2 = t0;
	x3_0 = x2.wrapping_add((x2.wrapping_add(336u64 as usize) as *const u64).read_unaligned() as usize);
	x3_8 = x2.wrapping_add((x2.wrapping_add(344u64 as usize) as *const u64).read_unaligned() as usize);
	x3_16 = x2.wrapping_add((x2.wrapping_add(352u64 as usize) as *const u64).read_unaligned() as usize);
	let t1 = b29_s_f(l, lid0, x3_0);
	x3_32 = t1;
	let t2 = b30_s_f(l, lid0, x3_0);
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
	let t4 = b31_s_f(l, lid0, x0);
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

/// `layer_of`.
#[inline(always)]
unsafe fn b10_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x2 = [Z; 16];
	let mut x3_0 = [Z; 16];
	let mut x3_8 = [Z; 16];
	let mut x3_16 = [Z; 16];
	let mut x3_24 = [Z; 16];
	let mut x3_32 = [Z; 8];
	let mut x3_36 = [Z; 8];
	let mut x3_40 = [Z; 8];
	let mut x3_44 = [Z; 8];
	let mut x3_48 = [Z; 8];
	let mut x3_52: u32 = 0;
	let mut x3_56: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	let t0 = b6_sl_p(l, lid0, live, x0, x1);
	x2 = t0;
	let t1: [uint32x4_t; 8] = lo(x2);
	let t2: [uint32x4_t; 8] = hi(x2);
	let t3 = addrs(t1, t2, live);
	let t4: u64 = 336u64;
	let t5 = splat((t4) as u32);
	let t6 = add_r(lo(x2), t5);
	let t7 = clt_r(t6, lo(x2));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t7[r]));
	let t9 = cat_w(lo(t6), t8);
	let t10: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((336u64) as u64 as usize));
	let mut t11 = [Z; 16];
	t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x2[r], t11[r]));
	let t13 = clt_r(t12, lo(x2));
	let t14 = adc_r(hi(x2), hi(t11), t13);
	let t15 = cat_w(lo(t12), t14);
	x3_0 = t15;
	let t16: [uint32x4_t; 8] = lo(x3_0);
	let t17: [uint32x4_t; 8] = hi(x3_0);
	let t18 = addrs(t16, t17, live);
	let t19: u64 = 344u64;
	let t20 = splat((t19) as u32);
	let t21 = add_r(lo(x2), t20);
	let t22 = clt_r(t21, lo(x2));
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t22[r]));
	let t24 = cat_w(lo(t21), t23);
	let t25: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((344u64) as u64 as usize));
	let mut t26 = [Z; 16];
	t26 = ldj_u64(|j| (t25[j] as *const u8) as *const u8);
	let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x2[r], t26[r]));
	let t28 = clt_r(t27, lo(x2));
	let t29 = adc_r(hi(x2), hi(t26), t28);
	let t30 = cat_w(lo(t27), t29);
	x3_8 = t30;
	let t31: [uint32x4_t; 8] = lo(x3_8);
	let t32: [uint32x4_t; 8] = hi(x3_8);
	let t33 = addrs(t31, t32, live);
	let t34: u64 = 352u64;
	let t35 = splat((t34) as u32);
	let t36 = add_r(lo(x2), t35);
	let t37 = clt_r(t36, lo(x2));
	let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t37[r]));
	let t39 = cat_w(lo(t36), t38);
	let t40: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((352u64) as u64 as usize));
	let mut t41 = [Z; 16];
	t41 = ldj_u64(|j| (t40[j] as *const u8) as *const u8);
	let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x2[r], t41[r]));
	let t43 = clt_r(t42, lo(x2));
	let t44 = adc_r(hi(x2), hi(t41), t43);
	let t45 = cat_w(lo(t42), t44);
	x3_16 = t45;
	let t46: [uint32x4_t; 8] = lo(x3_16);
	let t47: [uint32x4_t; 8] = hi(x3_16);
	let t48 = addrs(t46, t47, live);
	let t49 = b29_l_p(l, lid0, live, x3_0);
	x3_32 = t49;
	let t50 = b30_l_p(l, lid0, live, x3_0);
	x3_36 = t50;
	let t51: u64 = 4u64;
	let t52 = splat((t51) as u32);
	let t53 = add_r(lo(x3_0), t52);
	let t54 = clt_r(t53, lo(x3_0));
	let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3_0[(r + 8)], Z, t54[r]));
	let t56 = cat_w(lo(t53), t55);
	let t57: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((4u64) as u64 as usize));
	let mut t58 = [Z; 8];
	t58 = ldj_u32(|j| (t57[j] as *const u8) as *const u8);
	let t59 = splat(64u32);
	let t60 = and_r(t58, t59);
	let t61 = [Z; 8];
	let t62 = cne_r(t60, t61);
	let mut t63 = [Z; 8];
	let t64 = and_r(live, t62);
	let t65 = bic_r(live, t62);
	{
		let t66: u64 = 208u64;
		let t67 = splat((t66) as u32);
		let t68 = add_r(lo(x3_0), t67);
		let t69 = clt_r(t68, lo(x3_0));
		let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3_0[(r + 8)], Z, t69[r]));
		let t71 = cat_w(lo(t68), t70);
		let t72: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((208u64) as u64 as usize));
		let mut t73 = [Z; 8];
		t73 = ldj_u32(|j| (t72[j] as *const u8) as *const u8);
		t63 = bsl_r(t64, t73, t63);
	}
	{
		let t74 = splat(4294967295u32);
		t63 = bsl_r(t65, t74, t63);
	}
	x3_40 = t63;
	let t75: u64 = 424u64;
	let t76 = splat((t75) as u32);
	let t77 = add_r(lo(x2), t76);
	let t78 = clt_r(t77, lo(x2));
	let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t78[r]));
	let t80 = cat_w(lo(t77), t79);
	let t81: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((424u64) as u64 as usize));
	let mut t82 = [Z; 8];
	t82 = ldj_u32(|j| (t81[j] as *const u8) as *const u8);
	x3_44 = t82;
	let t83: u64 = 428u64;
	let t84 = splat((t83) as u32);
	let t85 = add_r(lo(x2), t84);
	let t86 = clt_r(t85, lo(x2));
	let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t86[r]));
	let t88 = cat_w(lo(t85), t87);
	let t89: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((428u64) as u64 as usize));
	let mut t90 = [Z; 8];
	t90 = ldj_u32(|j| (t89[j] as *const u8) as *const u8);
	x3_48 = t90;
	let t91: u64 = 424u64;
	let t92 = splat((t91) as u32);
	let t93 = add_r(lo(x2), t92);
	let t94 = clt_r(t93, lo(x2));
	let t95: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t94[r]));
	let t96 = cat_w(lo(t93), t95);
	let t97: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((424u64) as u64 as usize));
	let t98: u64 = 48u64;
	let t99 = splat((t98) as u32);
	let t100 = add_r(lo(t96), t99);
	let t101 = clt_r(t100, lo(t96));
	let t102: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t96[(r + 8)], Z, t101[r]));
	let t103 = cat_w(lo(t100), t102);
	let t104: [usize; 32] = core::array::from_fn(|j| t97[j].wrapping_add((48u64) as u64 as usize));
	x3_24 = t103;
	let t105: [uint32x4_t; 8] = lo(x3_24);
	let t106: [uint32x4_t; 8] = hi(x3_24);
	let t107 = addrs(t105, t106, live);
	let t108 = b31_s_p(l, lid0, live, x0);
	x3_56 = t108;
	let mut t109 = [[0u8; 64]; 32];
	let t110 = words16(x3_0);
	let t111 = words16(x3_8);
	let t112 = words16(x3_16);
	let t113 = words16(x3_24);
	let t114 = words8(x3_32);
	let t115 = words8(x3_36);
	let t116 = words8(x3_40);
	let t117 = words8(x3_44);
	let t118 = words8(x3_48);
	for j in 0..32 { (t109[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t110[32 + j] as u64) << 32 | t110[j] as u64) as usize as *const u8)); (t109[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t111[32 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8)); (t109[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t112[32 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8)); (t109[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned((((t113[32 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8)); (t109[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t114[j]); (t109[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t115[j]); (t109[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t116[j]); (t109[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t117[j]); (t109[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t118[j]); (t109[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t109[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned(x3_56); }
	for j in 0..32 { { res[j] = (((t109.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `layer_of`.
#[inline(always)]
unsafe fn b10_sl_f(l: &Launch, lid0: u32, x0: *const u8, x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x2 = [Z; 16];
	let mut x3_0 = [Z; 16];
	let mut x3_8 = [Z; 16];
	let mut x3_16 = [Z; 16];
	let mut x3_24 = [Z; 16];
	let mut x3_32 = [Z; 8];
	let mut x3_36 = [Z; 8];
	let mut x3_40 = [Z; 8];
	let mut x3_44 = [Z; 8];
	let mut x3_48 = [Z; 8];
	let mut x3_52: u32 = 0;
	let mut x3_56: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	let t0 = b6_sl_f(l, lid0, x0, x1);
	x2 = t0;
	let t1: [uint32x4_t; 8] = lo(x2);
	let t2: [uint32x4_t; 8] = hi(x2);
	let t3 = addrs(t1, t2, splat(u32::MAX));
	let t4: u64 = 336u64;
	let t5 = splat((t4) as u32);
	let t6 = add_r(lo(x2), t5);
	let t7 = clt_r(t6, lo(x2));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t7[r]));
	let t9 = cat_w(lo(t6), t8);
	let t10: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((336u64) as u64 as usize));
	let mut t11 = [Z; 16];
	t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x2[r], t11[r]));
	let t13 = clt_r(t12, lo(x2));
	let t14 = adc_r(hi(x2), hi(t11), t13);
	let t15 = cat_w(lo(t12), t14);
	x3_0 = t15;
	let t16: [uint32x4_t; 8] = lo(x3_0);
	let t17: [uint32x4_t; 8] = hi(x3_0);
	let t18 = addrs(t16, t17, splat(u32::MAX));
	let t19: u64 = 344u64;
	let t20 = splat((t19) as u32);
	let t21 = add_r(lo(x2), t20);
	let t22 = clt_r(t21, lo(x2));
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t22[r]));
	let t24 = cat_w(lo(t21), t23);
	let t25: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((344u64) as u64 as usize));
	let mut t26 = [Z; 16];
	t26 = ldj_u64(|j| (t25[j] as *const u8) as *const u8);
	let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x2[r], t26[r]));
	let t28 = clt_r(t27, lo(x2));
	let t29 = adc_r(hi(x2), hi(t26), t28);
	let t30 = cat_w(lo(t27), t29);
	x3_8 = t30;
	let t31: [uint32x4_t; 8] = lo(x3_8);
	let t32: [uint32x4_t; 8] = hi(x3_8);
	let t33 = addrs(t31, t32, splat(u32::MAX));
	let t34: u64 = 352u64;
	let t35 = splat((t34) as u32);
	let t36 = add_r(lo(x2), t35);
	let t37 = clt_r(t36, lo(x2));
	let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t37[r]));
	let t39 = cat_w(lo(t36), t38);
	let t40: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((352u64) as u64 as usize));
	let mut t41 = [Z; 16];
	t41 = ldj_u64(|j| (t40[j] as *const u8) as *const u8);
	let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x2[r], t41[r]));
	let t43 = clt_r(t42, lo(x2));
	let t44 = adc_r(hi(x2), hi(t41), t43);
	let t45 = cat_w(lo(t42), t44);
	x3_16 = t45;
	let t46: [uint32x4_t; 8] = lo(x3_16);
	let t47: [uint32x4_t; 8] = hi(x3_16);
	let t48 = addrs(t46, t47, splat(u32::MAX));
	let t49 = b29_l_f(l, lid0, x3_0);
	x3_32 = t49;
	let t50 = b30_l_f(l, lid0, x3_0);
	x3_36 = t50;
	let t51: u64 = 4u64;
	let t52 = splat((t51) as u32);
	let t53 = add_r(lo(x3_0), t52);
	let t54 = clt_r(t53, lo(x3_0));
	let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3_0[(r + 8)], Z, t54[r]));
	let t56 = cat_w(lo(t53), t55);
	let t57: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((4u64) as u64 as usize));
	let mut t58 = [Z; 8];
	t58 = ldj_u32(|j| (t57[j] as *const u8) as *const u8);
	let t59 = splat(64u32);
	let t60 = and_r(t58, t59);
	let t61 = [Z; 8];
	let t62 = cne_r(t60, t61);
	let mut t63 = [Z; 8];
	let t64 = mvn_r(t62);
	{
		let t65: u64 = 208u64;
		let t66 = splat((t65) as u32);
		let t67 = add_r(lo(x3_0), t66);
		let t68 = clt_r(t67, lo(x3_0));
		let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3_0[(r + 8)], Z, t68[r]));
		let t70 = cat_w(lo(t67), t69);
		let t71: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((208u64) as u64 as usize));
		let mut t72 = [Z; 8];
		t72 = ldj_u32(|j| (t71[j] as *const u8) as *const u8);
		t63 = bsl_r(t62, t72, t63);
	}
	{
		let t73 = splat(4294967295u32);
		t63 = bsl_r(t64, t73, t63);
	}
	x3_40 = t63;
	let t74: u64 = 424u64;
	let t75 = splat((t74) as u32);
	let t76 = add_r(lo(x2), t75);
	let t77 = clt_r(t76, lo(x2));
	let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t77[r]));
	let t79 = cat_w(lo(t76), t78);
	let t80: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((424u64) as u64 as usize));
	let mut t81 = [Z; 8];
	t81 = ldj_u32(|j| (t80[j] as *const u8) as *const u8);
	x3_44 = t81;
	let t82: u64 = 428u64;
	let t83 = splat((t82) as u32);
	let t84 = add_r(lo(x2), t83);
	let t85 = clt_r(t84, lo(x2));
	let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t85[r]));
	let t87 = cat_w(lo(t84), t86);
	let t88: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((428u64) as u64 as usize));
	let mut t89 = [Z; 8];
	t89 = ldj_u32(|j| (t88[j] as *const u8) as *const u8);
	x3_48 = t89;
	let t90: u64 = 424u64;
	let t91 = splat((t90) as u32);
	let t92 = add_r(lo(x2), t91);
	let t93 = clt_r(t92, lo(x2));
	let t94: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t93[r]));
	let t95 = cat_w(lo(t92), t94);
	let t96: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((424u64) as u64 as usize));
	let t97: u64 = 48u64;
	let t98 = splat((t97) as u32);
	let t99 = add_r(lo(t95), t98);
	let t100 = clt_r(t99, lo(t95));
	let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t95[(r + 8)], Z, t100[r]));
	let t102 = cat_w(lo(t99), t101);
	let t103: [usize; 32] = core::array::from_fn(|j| t96[j].wrapping_add((48u64) as u64 as usize));
	x3_24 = t102;
	let t104: [uint32x4_t; 8] = lo(x3_24);
	let t105: [uint32x4_t; 8] = hi(x3_24);
	let t106 = addrs(t104, t105, splat(u32::MAX));
	let t107 = b31_s_f(l, lid0, x0);
	x3_56 = t107;
	let mut t108 = [[0u8; 64]; 32];
	let t109 = words16(x3_0);
	let t110 = words16(x3_8);
	let t111 = words16(x3_16);
	let t112 = words16(x3_24);
	let t113 = words8(x3_32);
	let t114 = words8(x3_36);
	let t115 = words8(x3_40);
	let t116 = words8(x3_44);
	let t117 = words8(x3_48);
	for j in 0..32 { (t108[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t109[32 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8)); (t108[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t110[32 + j] as u64) << 32 | t110[j] as u64) as usize as *const u8)); (t108[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t111[32 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8)); (t108[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned((((t112[32 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8)); (t108[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t113[j]); (t108[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t114[j]); (t108[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t115[j]); (t108[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t116[j]); (t108[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t117[j]); (t108[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t108[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned(x3_56); }
	for j in 0..32 { { res[j] = (((t108.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `layer_of`.
#[inline(always)]
unsafe fn b10_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> [u8; 64] {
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
	let t1 = b29_s_f(l, lid0, x3_0);
	x3_32 = t1;
	let t2 = b30_s_f(l, lid0, x3_0);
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
	let t4 = b31_r0_f(l, lid0, arg0);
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
unsafe fn b11_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b30_s_f(l, lid0, a0);
	let t1 = b29_s_f(l, lid0, a0);
	res = (t0).wrapping_sub(t1);
	return res;
}

/// `r64`.
#[inline(always)]
unsafe fn b12_s_f(l: &Launch, lid0: u32, x0: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (((x0).wrapping_add(63u32)) & (!(63u32)));
	return res;
}

/// `desc_row`.
#[inline(always)]
unsafe fn b13_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: u64 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x2 = (x0 as *const u64).read_unaligned();
	x3 = x0.wrapping_add(8u64 as usize);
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

/// `desc_row`.
#[inline(always)]
unsafe fn b13_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: u64 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	x2 = (x0 as *const u64).read_unaligned();
	x3 = x0.wrapping_add(8u64 as usize);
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

/// `desc_row`.
#[inline(always)]
unsafe fn b13_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x2: u64 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x2 = (x0 as *const u64).read_unaligned();
	x3 = x0.wrapping_add(8u64 as usize);
	x4 = 0u64;
	x5 = x2;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x4) < (x5))) { break; }
		x6 = ((x4).wrapping_add(x5)).checked_div(2u64).unwrap_or(0);
		let t0 = splat((x3.wrapping_add((x6).wrapping_mul(32u64) as usize) as *const u32).read_unaligned());
		let t1 = clt_r(t0, x1);
		let t2 = and_r(t1, live);
		if any(&t2) {
			x4 = (x6).wrapping_add(1u64);
		} else {
			x5 = x6;
		}
	}
	let mut t3 = splat(if ((x4) < (x2)) { u32::MAX } else { 0 });
	if (((x4) < (x2))) {
		let t4 = splat((x3.wrapping_add((x4).wrapping_mul(32u64) as usize) as *const u32).read_unaligned());
		let t5 = ceq_r(t4, x1);
		t3 = t5;
	}
	let mut t6 = [Z; 16];
	let t7 = and_r(live, t3);
	let t8 = bic_r(live, t3);
	{
		let t9 = splat64(((x3.wrapping_add((x4).wrapping_mul(32u64) as usize)) as usize as u64));
		t6 = bsl_w(t7, t9, t6);
	}
	{
		let t10 = splat64(0u64);
		t6 = bsl_w(t8, t10, t6);
	}
	res = t6;
	return res;
}

/// `desc_row`.
#[inline(always)]
unsafe fn b13_sl_f(l: &Launch, lid0: u32, x0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x2: u64 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	x2 = (x0 as *const u64).read_unaligned();
	x3 = x0.wrapping_add(8u64 as usize);
	x4 = 0u64;
	x5 = x2;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x4) < (x5))) { break; }
		x6 = ((x4).wrapping_add(x5)).checked_div(2u64).unwrap_or(0);
		let t0 = splat((x3.wrapping_add((x6).wrapping_mul(32u64) as usize) as *const u32).read_unaligned());
		let t1 = clt_r(t0, x1);
		if any(&t1) {
			x4 = (x6).wrapping_add(1u64);
		} else {
			x5 = x6;
		}
	}
	let mut t2 = splat(if ((x4) < (x2)) { u32::MAX } else { 0 });
	if (((x4) < (x2))) {
		let t3 = splat((x3.wrapping_add((x4).wrapping_mul(32u64) as usize) as *const u32).read_unaligned());
		let t4 = ceq_r(t3, x1);
		t2 = t4;
	}
	let mut t5 = [Z; 16];
	let t6 = mvn_r(t2);
	{
		let t7 = splat64(((x3.wrapping_add((x4).wrapping_mul(32u64) as usize)) as usize as u64));
		t5 = bsl_w(t2, t7, t5);
	}
	{
		let t8 = splat64(0u64);
		t5 = bsl_w(t6, t8, t5);
	}
	res = t5;
	return res;
}

/// `desc_row`.
#[inline(always)]
unsafe fn b13_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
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

/// `span_at`.
#[inline(always)]
unsafe fn b14_sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (((((((x1) & (!((x2).wrapping_sub(1u32))))) as i64)).wrapping_add(((((x0.wrapping_add(((x1) as u64) as usize) as *const i32).read_unaligned()) as i64)).wrapping_mul(((x2) as i64)))) as u32);
	return res;
}

/// `span_at`.
#[inline(always)]
unsafe fn b14_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (((((((x1) & (!((x2).wrapping_sub(1u32))))) as i64)).wrapping_add(((((x0.wrapping_add(((x1) as u64) as usize) as *const i32).read_unaligned()) as i64)).wrapping_mul(((x2) as i64)))) as u32);
	return res;
}

/// `span_at`.
#[inline(always)]
unsafe fn b14_sls_f(l: &Launch, lid0: u32, x0: *const u8, x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = splat(!((x2).wrapping_sub(1u32)));
	let t1 = and_r(x1, t0);
	let t2 = ld_u32(x0 as *const u8, x1, 1);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(t2[r]))));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5: u64 = ((((x2) as i64)) as u64);
	let t6 = splat((t5) as u32);
	let t7 = splat(((t5) >> 32) as u32);
	let t8 = mulhi_r(lo(t4), t6);
	let t9 = mul_r(lo(t4), t6);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t8[r], t4[r], t7[r]), t6[r], t4[(r + 8)]));
	let t11 = cat_w(t9, t10);
	let t12 = add_r(t1, lo(t11));
	let t13 = clt_r(t12, t1);
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(Z, t11[(r + 8)], t13[r]));
	let t15 = cat_w(lo(t12), t14);
	let t16: [uint32x4_t; 8] = lo(t15);
	res = t16;
	return res;
}

/// `span_len`.
#[inline(always)]
unsafe fn b15_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `span_len`.
#[inline(always)]
unsafe fn b15_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = add_r(x1, t0);
	let t2 = ix_on(live, t1);
	let t3 = ld_u32(x0 as *const u8, t2, 1);
	res = t3;
	return res;
}

/// `span_len`.
#[inline(always)]
unsafe fn b15_sl_f(l: &Launch, lid0: u32, x0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = splat(4u32);
	let t1 = add_r(x1, t0);
	let t2 = ld_u32(x0 as *const u8, t1, 1);
	res = t2;
	return res;
}

/// `sk_clear_form`.
#[inline(always)]
unsafe fn b16_lsllis_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: *const u8, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32, x5: u32) {
	let mut x6 = [Z; 8];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = sub_r(x3, x2);
	let t1 = splat(2u32);
	let t2 = cge_r(t0, t1);
	let mut t3 = [Z; 8];
	let t4 = mvn_r(t2);
	if any(&t2) {
		let t5 = splat(1u32);
		let t6 = add_r(x2, t5);
		let t7 = ix_on(t2, t6);
		let t8 = ld_u8(x1 as *const u8, t7, 1);
		t3 = bsl_r(t2, t8, t3);
	}
	{
		let t9 = splat(4294967295u32);
		t3 = bsl_r(t4, t9, t3);
	}
	x6 = t3;
	let t10 = splat(1u32);
	let t11 = ceq_r(x6, t10);
	if any(&t11) {
		x7 = x4;
		loop {
			// Full rounds: every lane goes on.
			let t12 = iota(x7);
			let t13 = splat(4096u32);
			let t14 = clt_r(t12, t13);
			if !all(&t14) { break; }
			let t15: u64 = 2384u64;
			let t16 = splat((t15) as u32);
			let t17 = add_r(lo(x0), t16);
			let t18 = clt_r(t17, lo(x0));
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t18[r]));
			let t20 = cat_w(lo(t17), t19);
			let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t12[r]));
			let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t12[r]));
			let t23 = cat_w(t21, t22);
			let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t20[r], t23[r]));
			let t25 = clt_r(t24, lo(t20));
			let t26 = adc_r(hi(t20), hi(t23), t25);
			let t27 = cat_w(lo(t24), t26);
			let t28 = words16(t27);
			for j in 0..32 { { ((((t28[32 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(0u32); } }
			x7 = x7.wrapping_add(x5);
		}
		let mut t29 = live;
		loop {
			// Lanes part: each its own rounds.
			let t30 = iota(x7);
			let t31 = splat(4096u32);
			let t32 = clt_r(t30, t31);
			t29 = and_r(t29, t32);
			if !(any(&t29)) { break; }
			let t33: u64 = 2384u64;
			let t34 = splat((t33) as u32);
			let t35 = add_r(lo(x0), t34);
			let t36 = clt_r(t35, lo(x0));
			let t37: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t36[r]));
			let t38 = cat_w(lo(t35), t37);
			let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t30[r]));
			let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t30[r]));
			let t41 = cat_w(t39, t40);
			let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t38[r], t41[r]));
			let t43 = clt_r(t42, lo(t38));
			let t44 = adc_r(hi(t38), hi(t41), t43);
			let t45 = cat_w(lo(t42), t44);
			let t46 = words16(t45);
			let t47 = words8(t29);
			for j in 0..32 { if t47[j] != 0 { ((((t46[32 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(0u32); } }
			let t48 = and_r(t29, live);
			x7 = x7.wrapping_add(x5);
		}
	}
	let t49 = splat(3u32);
	let t50 = ceq_r(x6, t49);
	if any(&t50) {
		x8 = x4;
		loop {
			// Full rounds: every lane goes on.
			let t51 = iota(x8);
			let t52 = splat(8192u32);
			let t53 = clt_r(t51, t52);
			if !all(&t53) { break; }
			let t54: u64 = 51536u64;
			let t55 = splat((t54) as u32);
			let t56 = add_r(lo(x0), t55);
			let t57 = clt_r(t56, lo(x0));
			let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t57[r]));
			let t59 = cat_w(lo(t56), t58);
			let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t51[r]));
			let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t51[r]));
			let t62 = cat_w(t60, t61);
			let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t59[r], t62[r]));
			let t64 = clt_r(t63, lo(t59));
			let t65 = adc_r(hi(t59), hi(t62), t64);
			let t66 = cat_w(lo(t63), t65);
			let t67 = words16(t66);
			for j in 0..32 { { ((((t67[32 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(0u32); } }
			x8 = x8.wrapping_add(x5);
		}
		let mut t68 = live;
		loop {
			// Lanes part: each its own rounds.
			let t69 = iota(x8);
			let t70 = splat(8192u32);
			let t71 = clt_r(t69, t70);
			t68 = and_r(t68, t71);
			if !(any(&t68)) { break; }
			let t72: u64 = 51536u64;
			let t73 = splat((t72) as u32);
			let t74 = add_r(lo(x0), t73);
			let t75 = clt_r(t74, lo(x0));
			let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t75[r]));
			let t77 = cat_w(lo(t74), t76);
			let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t69[r]));
			let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t69[r]));
			let t80 = cat_w(t78, t79);
			let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t77[r], t80[r]));
			let t82 = clt_r(t81, lo(t77));
			let t83 = adc_r(hi(t77), hi(t80), t82);
			let t84 = cat_w(lo(t81), t83);
			let t85 = words16(t84);
			let t86 = words8(t68);
			for j in 0..32 { if t86[j] != 0 { ((((t85[32 + j] as u64) << 32 | t85[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(0u32); } }
			let t87 = and_r(t68, live);
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `rows_rel`.
#[inline(always)]
unsafe fn b17_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (((x0.wrapping_add(336u64 as usize) as *const u64).read_unaligned()) as u32);
	return res;
}

/// `gone_rel`.
#[inline(always)]
unsafe fn b18_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (((x0.wrapping_add(352u64 as usize) as *const u64).read_unaligned()) as u32);
	return res;
}

/// `sk_clear`.
#[inline(always)]
unsafe fn b19_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = words16(x0);
	let t1 = words8(live);
	for j in 0..32 { if t1[j] != 0 { ((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
	let t2: u64 = 8u64;
	let t3 = splat((t2) as u32);
	let t4 = add_r(lo(x0), t3);
	let t5 = clt_r(t4, lo(x0));
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t5[r]));
	let t7 = cat_w(lo(t4), t6);
	let t8 = words16(t7);
	let t9 = words8(live);
	for j in 0..32 { if t9[j] != 0 { ((((t8[32 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
	let t10: u64 = 16u64;
	let t11 = splat((t10) as u32);
	let t12 = add_r(lo(x0), t11);
	let t13 = clt_r(t12, lo(x0));
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t13[r]));
	let t15 = cat_w(lo(t12), t14);
	let t16 = words16(t15);
	let t17 = words8(live);
	for j in 0..32 { if t17[j] != 0 { ((((t16[32 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
	x1 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x1) < (256u32))) { break; }
		let t18: u64 = 80u64;
		let t19 = splat((t18) as u32);
		let t20 = add_r(lo(x0), t19);
		let t21 = clt_r(t20, lo(x0));
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t21[r]));
		let t23 = cat_w(lo(t20), t22);
		let t24: u64 = ((x1) as u64);
		let t25 = splat((t24) as u32);
		let t26 = splat(((t24) >> 32) as u32);
		let t27 = add_r(lo(t23), t25);
		let t28 = clt_r(t27, lo(t23));
		let t29 = adc_r(hi(t23), t26, t28);
		let t30 = cat_w(lo(t27), t29);
		let t31 = words16(t30);
		let t32 = words8(live);
		for j in 0..32 { if t32[j] != 0 { ((((t31[32 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(0u8); } }
		let t33 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
	x2 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x2) < (256u32))) { break; }
		let t34: u64 = 336u64;
		let t35 = splat((t34) as u32);
		let t36 = add_r(lo(x0), t35);
		let t37 = clt_r(t36, lo(x0));
		let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t37[r]));
		let t39 = cat_w(lo(t36), t38);
		let t40: u64 = (((x2) as u64)).wrapping_mul(4u64);
		let t41 = splat((t40) as u32);
		let t42 = splat(((t40) >> 32) as u32);
		let t43 = add_r(lo(t39), t41);
		let t44 = clt_r(t43, lo(t39));
		let t45 = adc_r(hi(t39), t42, t44);
		let t46 = cat_w(lo(t43), t45);
		let t47 = words16(t46);
		let t48 = words8(live);
		for j in 0..32 { if t48[j] != 0 { ((((t47[32 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8) as *mut i32).write_unaligned(0i32); } }
		let t49 = x2;
		x2 = (x2).wrapping_add(1u32);
	}
}

/// `sk_clear`.
#[inline(always)]
unsafe fn b19_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = words16(x0);
	for j in 0..32 { { ((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
	let t1: u64 = 8u64;
	let t2 = splat((t1) as u32);
	let t3 = add_r(lo(x0), t2);
	let t4 = clt_r(t3, lo(x0));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t4[r]));
	let t6 = cat_w(lo(t3), t5);
	let t7 = words16(t6);
	for j in 0..32 { { ((((t7[32 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
	let t8: u64 = 16u64;
	let t9 = splat((t8) as u32);
	let t10 = add_r(lo(x0), t9);
	let t11 = clt_r(t10, lo(x0));
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t11[r]));
	let t13 = cat_w(lo(t10), t12);
	let t14 = words16(t13);
	for j in 0..32 { { ((((t14[32 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
	x1 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x1) < (256u32))) { break; }
		let t15: u64 = 80u64;
		let t16 = splat((t15) as u32);
		let t17 = add_r(lo(x0), t16);
		let t18 = clt_r(t17, lo(x0));
		let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t18[r]));
		let t20 = cat_w(lo(t17), t19);
		let t21: u64 = ((x1) as u64);
		let t22 = splat((t21) as u32);
		let t23 = splat(((t21) >> 32) as u32);
		let t24 = add_r(lo(t20), t22);
		let t25 = clt_r(t24, lo(t20));
		let t26 = adc_r(hi(t20), t23, t25);
		let t27 = cat_w(lo(t24), t26);
		let t28 = words16(t27);
		for j in 0..32 { { ((((t28[32 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(0u8); } }
		let t29 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
	x2 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x2) < (256u32))) { break; }
		let t30: u64 = 336u64;
		let t31 = splat((t30) as u32);
		let t32 = add_r(lo(x0), t31);
		let t33 = clt_r(t32, lo(x0));
		let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t33[r]));
		let t35 = cat_w(lo(t32), t34);
		let t36: u64 = (((x2) as u64)).wrapping_mul(4u64);
		let t37 = splat((t36) as u32);
		let t38 = splat(((t36) >> 32) as u32);
		let t39 = add_r(lo(t35), t37);
		let t40 = clt_r(t39, lo(t35));
		let t41 = adc_r(hi(t35), t38, t40);
		let t42 = cat_w(lo(t39), t41);
		let t43 = words16(t42);
		for j in 0..32 { { ((((t43[32 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8) as *mut i32).write_unaligned(0i32); } }
		let t44 = x2;
		x2 = (x2).wrapping_add(1u32);
	}
}

/// `sk_decode_cleared`.
#[inline(always)]
unsafe fn b20_lsll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: *const u8, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b32_lslls_p(l, lid0, live, x0, x1, x2, x3, ((1i32) != 0));
	x4 = t0;
	let t1 = mvn_r(x4);
	let t2 = and_r(t1, live);
	if any(&t2) {
		b19_l_p(l, lid0, live, x0);
	}
	res = x4;
	return res;
}

/// `rel_own_len`.
#[inline(always)]
unsafe fn b21_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((((x1).wrapping_add(40u32)).wrapping_add(0u32)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_own_len`.
#[inline(always)]
unsafe fn b21_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(((((x1).wrapping_add(40u32)).wrapping_add(0u32)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_add`.
#[inline]
unsafe fn b22_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) {
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 8];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = [Z; 8];
	let mut x8: u32 = 0;
	let mut x9 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	let t0 = b33_l_p(l, lid0, live, x1);
	x3 = t0;
	let t1 = b34_l_p(l, lid0, live, x3);
	x4 = t1;
	let t2 = b35_l_p(l, lid0, live, x3);
	x5 = t2;
	let t3: u64 = 80u64;
	let t4 = splat((t3) as u32);
	let t5 = add_r(lo(x0), t4);
	let t6 = clt_r(t5, lo(x0));
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t6[r]));
	let t8 = cat_w(lo(t5), t7);
	let t9 = add_r(lo(t8), x4);
	let t10 = clt_r(t9, lo(t8));
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t8[(r + 8)], Z, t10[r]));
	let t12 = cat_w(lo(t9), t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14: [uint32x4_t; 8] = hi(t12);
	let t15 = addrs(t13, t14, live);
	let mut t16 = [Z; 8];
	t16 = ldj_u8(|j| (t15[j] as *const u8) as *const u8);
	let t17 = splat(x5);
	let t18 = cgt_r(t17, t16);
	let t19 = and_r(t18, live);
	if any(&t19) {
		let t20: u64 = 80u64;
		let t21 = splat((t20) as u32);
		let t22 = add_r(lo(x0), t21);
		let t23 = clt_r(t22, lo(x0));
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t23[r]));
		let t25 = cat_w(lo(t22), t24);
		let t26 = add_r(lo(t25), x4);
		let t27 = clt_r(t26, lo(t25));
		let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t25[(r + 8)], Z, t27[r]));
		let t29 = cat_w(lo(t26), t28);
		let t30 = words16(t29);
		let t31 = words8(live);
		for j in 0..32 { if t31[j] != 0 { ((((t30[32 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(((x5) as u8)); } }
	}
	let t32: u64 = 8u64;
	let t33 = splat((t32) as u32);
	let t34 = add_r(lo(x0), t33);
	let t35 = clt_r(t34, lo(x0));
	let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t35[r]));
	let t37 = cat_w(lo(t34), t36);
	let t38: [uint32x4_t; 8] = lo(t37);
	let t39: [uint32x4_t; 8] = hi(t37);
	let t40 = addrs(t38, t39, live);
	let mut t41 = [Z; 16];
	t41 = ldj_u64(|j| (t40[j] as *const u8) as *const u8);
	let t42: u64 = 3u64;
	let t43 = splat((t42) as u32);
	let t44: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t41[r], t41[(r + 8)], t43[r], Z));
	let t45 = and_r(t44, live);
	if any(&t45) {
		let t46: u64 = 51536u64;
		let t47 = splat((t46) as u32);
		let t48 = add_r(lo(x0), t47);
		let t49 = clt_r(t48, lo(x0));
		let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t49[r]));
		let t51 = cat_w(lo(t48), t50);
		let t52 = b36_ls_p(l, lid0, live, x4, x5);
		let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t52[r]));
		let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t52[r]));
		let t55 = cat_w(t53, t54);
		let t56: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t51[r], t55[r]));
		let t57 = clt_r(t56, lo(t51));
		let t58 = adc_r(hi(t51), hi(t55), t57);
		let t59 = cat_w(lo(t56), t58);
		let t60: [uint32x4_t; 8] = lo(t59);
		let t61: [uint32x4_t; 8] = hi(t59);
		let t62 = addrs(t60, t61, live);
		let mut t63 = [Z; 8];
		t63 = ldj_u32(|j| (t62[j] as *const u8) as *const u8);
		let t64 = splat(((x2) as u32));
		let t65 = add_r(t63, t64);
		let t66 = words16(t59);
		let t67 = words8(t65);
		let t68 = words8(live);
		for j in 0..32 { if t68[j] != 0 { ((((t66[32 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t67[j]); } }
	}
	b37_lls_p(l, lid0, live, x0, x3, ((x2) as i64));
	let t69: [uint32x4_t; 8] = lo(x0);
	let t70: [uint32x4_t; 8] = hi(x0);
	let t71 = addrs(t69, t70, live);
	let mut t72 = [Z; 16];
	t72 = ldj_u64(|j| (t71[j] as *const u8) as *const u8);
	let t73: u64 = x2;
	let t74 = splat((t73) as u32);
	let t75 = splat(((t73) >> 32) as u32);
	let t76 = add_r(lo(t72), t74);
	let t77 = clt_r(t76, lo(t72));
	let t78 = adc_r(hi(t72), t75, t77);
	let t79 = cat_w(lo(t76), t78);
	let t80 = words16(x0);
	let t81 = words16(t79);
	let t82 = words8(live);
	for j in 0..32 { if t82[j] != 0 { ((((t80[32 + j] as u64) << 32 | t80[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t81[32 + j] as u64) << 32 | t81[j] as u64)); } }
	let t83: u64 = 8u64;
	let t84 = splat((t83) as u32);
	let t85 = add_r(lo(x0), t84);
	let t86 = clt_r(t85, lo(x0));
	let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t86[r]));
	let t88 = cat_w(lo(t85), t87);
	let t89: [usize; 32] = core::array::from_fn(|j| t71[j].wrapping_add((8u64) as u64 as usize));
	let mut t90 = [Z; 16];
	t90 = ldj_u64(|j| (t89[j] as *const u8) as *const u8);
	let t91: u64 = 2u64;
	let t92 = splat((t91) as u32);
	let t93: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t90[r], t90[(r + 8)], t92[r], Z));
	let t94 = and_r(t93, live);
	if any(&t94) {
		let t95 = b38_lls_p(l, lid0, live, x0, x1, x2);
		if t95 {
			return;
		}
		b39_l_p(l, lid0, live, x0);
		x6 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t96: u64 = 48u64;
			let t97 = splat((t96) as u32);
			let t98 = add_r(lo(x0), t97);
			let t99 = clt_r(t98, lo(x0));
			let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t99[r]));
			let t101 = cat_w(lo(t98), t100);
			let t102: [usize; 32] = core::array::from_fn(|j| t71[j].wrapping_add((48u64) as u64 as usize));
			let mut t103 = [Z; 16];
			t103 = ldj_u64(|j| (t102[j] as *const u8) as *const u8);
			let t104: u64 = ((x6) as u64);
			let t105 = splat((t104) as u32);
			let t106 = splat(((t104) >> 32) as u32);
			let t107 = lt64_r(t105, t106, lo(t103), hi(t103));
			let t108 = and_r(t107, live);
			if !(any(&t108)) { break; }
			let t109: u64 = 18768u64;
			let t110 = splat((t109) as u32);
			let t111 = add_r(lo(x0), t110);
			let t112 = clt_r(t111, lo(x0));
			let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t112[r]));
			let t114 = cat_w(lo(t111), t113);
			let t115: [usize; 32] = core::array::from_fn(|j| t71[j].wrapping_add((18768u64) as u64 as usize));
			let t116: u64 = (((x6) as u64)).wrapping_mul(16u64);
			let t117 = splat((t116) as u32);
			let t118 = splat(((t116) >> 32) as u32);
			let t119 = add_r(lo(t114), t117);
			let t120 = clt_r(t119, lo(t114));
			let t121 = adc_r(hi(t114), t118, t120);
			let t122 = cat_w(lo(t119), t121);
			let t123: [usize; 32] = core::array::from_fn(|j| t115[j].wrapping_add(((((x6) as u64)).wrapping_mul(16u64)) as u64 as usize));
			let t124: u64 = (0u64).wrapping_mul(8u64);
			let t125 = splat((t124) as u32);
			let t126 = splat(((t124) >> 32) as u32);
			let t127 = add_r(lo(t122), t125);
			let t128 = clt_r(t127, lo(t122));
			let t129 = adc_r(hi(t122), t126, t128);
			let t130 = cat_w(lo(t127), t129);
			let t131: [usize; 32] = core::array::from_fn(|j| t123[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
			let mut t132 = [Z; 16];
			t132 = ldj_u64(|j| (t131[j] as *const u8) as *const u8);
			let t133: u64 = ((-1i64) as u64);
			let t134 = splat((t133) as u32);
			let t135 = splat(((t133) >> 32) as u32);
			let t136 = eq64_r(lo(t132), hi(t132), t134, t135);
			let t137 = mvn_r(t136);
			let t138: u64 = 18768u64;
			let t139 = splat((t138) as u32);
			let t140 = add_r(lo(x0), t139);
			let t141 = clt_r(t140, lo(x0));
			let t142: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t141[r]));
			let t143 = cat_w(lo(t140), t142);
			let t144: [usize; 32] = core::array::from_fn(|j| t71[j].wrapping_add((18768u64) as u64 as usize));
			let t145: u64 = (((x6) as u64)).wrapping_mul(16u64);
			let t146 = splat((t145) as u32);
			let t147 = splat(((t145) >> 32) as u32);
			let t148 = add_r(lo(t143), t146);
			let t149 = clt_r(t148, lo(t143));
			let t150 = adc_r(hi(t143), t147, t149);
			let t151 = cat_w(lo(t148), t150);
			let t152: [usize; 32] = core::array::from_fn(|j| t144[j].wrapping_add(((((x6) as u64)).wrapping_mul(16u64)) as u64 as usize));
			let t153: u64 = (1u64).wrapping_mul(8u64);
			let t154 = splat((t153) as u32);
			let t155 = splat(((t153) >> 32) as u32);
			let t156 = add_r(lo(t151), t154);
			let t157 = clt_r(t156, lo(t151));
			let t158 = adc_r(hi(t151), t155, t157);
			let t159 = cat_w(lo(t156), t158);
			let t160: [usize; 32] = core::array::from_fn(|j| t152[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
			let mut t161 = [Z; 16];
			t161 = ldj_u64(|j| (t160[j] as *const u8) as *const u8);
			let t162: u64 = ((0i64) as u64);
			let t163 = splat((t162) as u32);
			let t164 = splat(((t162) >> 32) as u32);
			let t165 = lt64s_r(t163, t164, lo(t161), hi(t161));
			let t166 = and_r(t137, t165);
			let t167 = and_r(t166, live);
			if any(&t167) {
				let t168: u64 = 18768u64;
				let t169 = splat((t168) as u32);
				let t170 = add_r(lo(x0), t169);
				let t171 = clt_r(t170, lo(x0));
				let t172: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t171[r]));
				let t173 = cat_w(lo(t170), t172);
				let t174: [usize; 32] = core::array::from_fn(|j| t71[j].wrapping_add((18768u64) as u64 as usize));
				let t175: u64 = (((x6) as u64)).wrapping_mul(16u64);
				let t176 = splat((t175) as u32);
				let t177 = splat(((t175) >> 32) as u32);
				let t178 = add_r(lo(t173), t176);
				let t179 = clt_r(t178, lo(t173));
				let t180 = adc_r(hi(t173), t177, t179);
				let t181 = cat_w(lo(t178), t180);
				let t182: [usize; 32] = core::array::from_fn(|j| t174[j].wrapping_add(((((x6) as u64)).wrapping_mul(16u64)) as u64 as usize));
				let t183: u64 = (0u64).wrapping_mul(8u64);
				let t184 = splat((t183) as u32);
				let t185 = splat(((t183) >> 32) as u32);
				let t186 = add_r(lo(t181), t184);
				let t187 = clt_r(t186, lo(t181));
				let t188 = adc_r(hi(t181), t185, t187);
				let t189 = cat_w(lo(t186), t188);
				let t190: [usize; 32] = core::array::from_fn(|j| t182[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
				let mut t191 = [Z; 16];
				t191 = ldj_u64(|j| (t190[j] as *const u8) as *const u8);
				let t192: u64 = 18768u64;
				let t193 = splat((t192) as u32);
				let t194 = add_r(lo(x0), t193);
				let t195 = clt_r(t194, lo(x0));
				let t196: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t195[r]));
				let t197 = cat_w(lo(t194), t196);
				let t198: [usize; 32] = core::array::from_fn(|j| t71[j].wrapping_add((18768u64) as u64 as usize));
				let t199: u64 = (((x6) as u64)).wrapping_mul(16u64);
				let t200 = splat((t199) as u32);
				let t201 = splat(((t199) >> 32) as u32);
				let t202 = add_r(lo(t197), t200);
				let t203 = clt_r(t202, lo(t197));
				let t204 = adc_r(hi(t197), t201, t203);
				let t205 = cat_w(lo(t202), t204);
				let t206: [usize; 32] = core::array::from_fn(|j| t198[j].wrapping_add(((((x6) as u64)).wrapping_mul(16u64)) as u64 as usize));
				let t207: u64 = (1u64).wrapping_mul(8u64);
				let t208 = splat((t207) as u32);
				let t209 = splat(((t207) >> 32) as u32);
				let t210 = add_r(lo(t205), t208);
				let t211 = clt_r(t210, lo(t205));
				let t212 = adc_r(hi(t205), t209, t211);
				let t213 = cat_w(lo(t210), t212);
				let t214: [usize; 32] = core::array::from_fn(|j| t206[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
				let mut t215 = [Z; 16];
				t215 = ldj_u64(|j| (t214[j] as *const u8) as *const u8);
				b40_lll_p(l, lid0, live, x0, t191, t215);
			}
			let t216 = x6;
			x6 = (x6).wrapping_add(1u32);
		}
		b40_lls_p(l, lid0, live, x0, x1, x2);
		b41_l_p(l, lid0, live, x0);
	} else {
		let t217: u64 = 8u64;
		let t218 = splat((t217) as u32);
		let t219 = add_r(lo(x0), t218);
		let t220 = clt_r(t219, lo(x0));
		let t221: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t220[r]));
		let t222 = cat_w(lo(t219), t221);
		let t223: [usize; 32] = core::array::from_fn(|j| t71[j].wrapping_add((8u64) as u64 as usize));
		let mut t224 = [Z; 16];
		t224 = ldj_u64(|j| (t223[j] as *const u8) as *const u8);
		let t225: u64 = 1u64;
		let t226 = splat((t225) as u32);
		let t227: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t224[r], t224[(r + 8)], t226[r], Z));
		let t228 = and_r(t227, live);
		if any(&t228) {
			let t229 = b42_lls_p(l, lid0, live, x0, x1, x2);
			if t229 {
				return;
			}
			let t230 = b43_l_p(l, lid0, live, x1);
			let t231: u64 = 32u64;
			let t232 = splat((t231) as u32);
			let t233 = add_r(lo(x0), t232);
			let t234 = clt_r(t233, lo(x0));
			let t235: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t234[r]));
			let t236 = cat_w(lo(t233), t235);
			let t237: [usize; 32] = core::array::from_fn(|j| t71[j].wrapping_add((32u64) as u64 as usize));
			let mut t238 = [Z; 16];
			t238 = ldj_u64(|j| (t237[j] as *const u8) as *const u8);
			let t239: u64 = 1024u64;
			let t240 = splat((t239) as u32);
			let t241: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t238[r], t238[(r + 8)], t240[r], Z));
			let t242 = and_r(t230, t241);
			x7 = t242;
			let t243 = and_r(x7, live);
			if any(&t243) {
				b44_l_p(l, lid0, live, x0);
			} else {
				b39_l_p(l, lid0, live, x0);
			}
			x8 = 0u32;
			let mut t244 = live;
			loop {
				// Lanes part: each its own rounds.
				let t245 = splat(if ((x8) < (4096u32)) { u32::MAX } else { 0 });
				t244 = and_r(t244, t245);
				if !(any(&t244)) { break; }
				let mut t246 = [Z; 8];
				let t247: u64 = 2384u64;
				let t248 = splat((t247) as u32);
				let t249 = add_r(lo(x0), t248);
				let t250 = clt_r(t249, lo(x0));
				let t251: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t250[r]));
				let t252 = cat_w(lo(t249), t251);
				let t253: [usize; 32] = core::array::from_fn(|j| t71[j].wrapping_add((2384u64) as u64 as usize));
				let t254: u64 = (((x8) as u64)).wrapping_mul(4u64);
				let t255 = splat((t254) as u32);
				let t256 = splat(((t254) >> 32) as u32);
				let t257 = add_r(lo(t252), t255);
				let t258 = clt_r(t257, lo(t252));
				let t259 = adc_r(hi(t252), t256, t258);
				let t260 = cat_w(lo(t257), t259);
				let t261: [usize; 32] = core::array::from_fn(|j| t253[j].wrapping_add(((((x8) as u64)).wrapping_mul(4u64)) as u64 as usize));
				let mut t262 = [Z; 8];
				t262 = ldj_u32(|j| (t261[j] as *const u8) as *const u8);
				let t263 = cat_w(lo(t262), [Z; 8]);
				x9 = t263;
				let t264: u64 = 0u64;
				let t265 = splat((t264) as u32);
				let t266: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x9[r], x9[(r + 8)], t265[r], Z));
				let t267 = and_r(t266, t244);
				if any(&t267) {
					t246 = orr_r(t246, t244);
				}
				let t268: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t244[r], live[r]), t246[r]));
				if any(&t268) {
					let t269 = and_r(x7, t244);
					if any(&t269) {
						let t270: u64 = 24u64;
						let t271 = splat((t270) as u32);
						let t272 = add_r(lo(x0), t271);
						let t273 = clt_r(t272, lo(x0));
						let t274: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t273[r]));
						let t275 = cat_w(lo(t272), t274);
						let t276: [usize; 32] = core::array::from_fn(|j| t71[j].wrapping_add((24u64) as u64 as usize));
						let mut t277 = [Z; 16];
						t277 = ldj_u64(|j| (t276[j] as *const u8) as *const u8);
						let t278: u64 = ((((x8) as i64)) as u64);
						let t279 = splat((t278) as u32);
						let t280 = splat(((t278) >> 32) as u32);
						let t281 = add_r(lo(t277), t279);
						let t282 = clt_r(t281, lo(t277));
						let t283 = adc_r(hi(t277), t280, t282);
						let t284 = cat_w(lo(t281), t283);
						b45_lll_p(l, lid0, t244, x0, t284, x9);
					} else {
						let t285: u64 = 24u64;
						let t286 = splat((t285) as u32);
						let t287 = add_r(lo(x0), t286);
						let t288 = clt_r(t287, lo(x0));
						let t289: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t288[r]));
						let t290 = cat_w(lo(t287), t289);
						let t291: [usize; 32] = core::array::from_fn(|j| t71[j].wrapping_add((24u64) as u64 as usize));
						let mut t292 = [Z; 16];
						t292 = ldj_u64(|j| (t291[j] as *const u8) as *const u8);
						let t293: u64 = ((((x8) as i64)) as u64);
						let t294 = splat((t293) as u32);
						let t295 = splat(((t293) >> 32) as u32);
						let t296 = add_r(lo(t292), t294);
						let t297 = clt_r(t296, lo(t292));
						let t298 = adc_r(hi(t292), t295, t297);
						let t299 = cat_w(lo(t296), t298);
						b40_lll_p(l, lid0, t244, x0, t299, x9);
					}
				}
				let t300 = and_r(t244, live);
				let t301 = x8;
				x8 = (x8).wrapping_add(1u32);
			}
			let t302 = and_r(x7, live);
			if any(&t302) {
				let t303 = b38_lls_p(l, lid0, live, x0, x1, x2);
			} else {
				b40_lls_p(l, lid0, live, x0, x1, x2);
				b41_l_p(l, lid0, live, x0);
			}
		} else {
			let t304: u64 = 8u64;
			let t305 = splat((t304) as u32);
			let t306 = add_r(lo(x0), t305);
			let t307 = clt_r(t306, lo(x0));
			let t308: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t307[r]));
			let t309 = cat_w(lo(t306), t308);
			let t310: [usize; 32] = core::array::from_fn(|j| t71[j].wrapping_add((8u64) as u64 as usize));
			let mut t311 = [Z; 16];
			t311 = ldj_u64(|j| (t310[j] as *const u8) as *const u8);
			let t312: u64 = 0u64;
			let t313 = splat((t312) as u32);
			let t314: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t311[r], t311[(r + 8)], t313[r], Z));
			let t315 = and_r(t314, live);
			if any(&t315) {
				let t316 = b46_lls_p(l, lid0, live, x0, x1, ((x2) as i64));
				let t317 = mvn_r(t316);
				let t318 = and_r(t317, live);
				if any(&t318) {
					b47_lls_p(l, lid0, live, x0, x1, x2);
				}
			}
		}
	}
}

/// `rel_own`.
#[inline(always)]
unsafe fn b23_ssss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: u32, x3: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b48_ssss_p(l, lid0, live, x0, (((x1).wrapping_add(40u32)) as u64), x2, x3);
	res = t0;
	return res;
}

/// `rel_own`.
#[inline(always)]
unsafe fn b23_ssss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> [uint32x4_t; 16] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = b48_ssss_f(l, lid0, x0, (((x1).wrapping_add(40u32)) as u64), x2, x3);
	res = t0;
	return res;
}

/// `rel_own`.
#[inline(always)]
unsafe fn b23_sssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b48_sssl_p(l, lid0, live, x0, (((x1).wrapping_add(40u32)) as u64), x2, x3);
	res = t0;
	return res;
}

/// `rel_own`.
#[inline(always)]
unsafe fn b23_sssl_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = b48_sssl_f(l, lid0, x0, (((x1).wrapping_add(40u32)) as u64), x2, x3);
	res = t0;
	return res;
}

/// `sk_remove`.
#[inline]
unsafe fn b24_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: [uint32x4_t; 16] = t0;
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 8];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 8];
	let mut x10: u32 = 0;
	let mut x11 = [Z; 8];
	let mut x12: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t1: [uint32x4_t; 8] = lo(x0);
	let t2: [uint32x4_t; 8] = hi(x0);
	let t3 = addrs(t1, t2, live);
	let mut t4 = [Z; 16];
	t4 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x2_w[r], x2_w[(r + 8)], t4[r], t4[(r + 8)]));
	let mut t6 = [Z; 16];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	{
		t6 = bsl_w(t7, x2_w, t6);
	}
	{
		let mut t9 = [Z; 16];
		t9 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
		t6 = bsl_w(t8, t9, t6);
	}
	x2_w = t6;
	let t10: u64 = 0u64;
	let t11 = splat((t10) as u32);
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x2_w[r], x2_w[(r + 8)], t11[r], Z));
	let t13 = and_r(t12, live);
	if any(&t13) {
		return;
	}
	let t14 = b33_l_p(l, lid0, live, x1);
	x3 = t14;
	let t15 = b34_l_p(l, lid0, live, x3);
	x4 = t15;
	let t16 = b35_l_p(l, lid0, live, x3);
	x5 = t16;
	let t17: u64 = 0u64;
	let t18 = splat((t17) as u32);
	let t19 = clt_r(t18, lo(x2_w));
	let t20 = sub_r(t18, lo(x2_w));
	let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x2_w[(r + 8)], t19[r]));
	let t22 = cat_w(t20, t21);
	b37_lll_p(l, lid0, live, x0, x3, t22);
	let mut t23 = [Z; 16];
	t23 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t23[r], x2_w[r]));
	let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t23[r], x2_w[r]));
	let t26 = sbc_r(hi(t23), hi(x2_w), t24);
	let t27 = cat_w(t25, t26);
	let t28 = words16(x0);
	let t29 = words16(t27);
	let t30 = words8(live);
	for j in 0..32 { if t30[j] != 0 { ((((t28[32 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t29[32 + j] as u64) << 32 | t29[j] as u64)); } }
	let t31: u64 = 8u64;
	let t32 = splat((t31) as u32);
	let t33 = add_r(lo(x0), t32);
	let t34 = clt_r(t33, lo(x0));
	let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t34[r]));
	let t36 = cat_w(lo(t33), t35);
	let t37: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((8u64) as u64 as usize));
	let mut t38 = [Z; 16];
	t38 = ldj_u64(|j| (t37[j] as *const u8) as *const u8);
	let t39: u64 = 2u64;
	let t40 = splat((t39) as u32);
	let t41: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t38[r], t38[(r + 8)], t40[r], Z));
	let t42 = and_r(t41, live);
	if any(&t42) {
		b49_lll_p(l, lid0, live, x0, x1, x2_w);
	} else {
		let t43: u64 = 8u64;
		let t44 = splat((t43) as u32);
		let t45 = add_r(lo(x0), t44);
		let t46 = clt_r(t45, lo(x0));
		let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t46[r]));
		let t48 = cat_w(lo(t45), t47);
		let t49: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((8u64) as u64 as usize));
		let mut t50 = [Z; 16];
		t50 = ldj_u64(|j| (t49[j] as *const u8) as *const u8);
		let t51: u64 = 1u64;
		let t52 = splat((t51) as u32);
		let t53: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t50[r], t50[(r + 8)], t52[r], Z));
		let t54 = and_r(t53, live);
		if any(&t54) {
			b50_lll_p(l, lid0, live, x0, x1, x2_w);
		} else {
			let t55: u64 = 8u64;
			let t56 = splat((t55) as u32);
			let t57 = add_r(lo(x0), t56);
			let t58 = clt_r(t57, lo(x0));
			let t59: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t58[r]));
			let t60 = cat_w(lo(t57), t59);
			let t61: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((8u64) as u64 as usize));
			let mut t62 = [Z; 16];
			t62 = ldj_u64(|j| (t61[j] as *const u8) as *const u8);
			let t63: u64 = 0u64;
			let t64 = splat((t63) as u32);
			let t65: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t62[r], t62[(r + 8)], t64[r], Z));
			let t66 = and_r(t65, live);
			if any(&t66) {
				let t67 = b51_lll_p(l, lid0, live, x0, x1, x2_w);
				let t68: u64 = ((0i64) as u64);
				let t69 = splat((t68) as u32);
				let t70 = splat(((t68) >> 32) as u32);
				let t71 = eq64_r(lo(t67), hi(t67), t69, t70);
				let t72 = mvn_r(t71);
				let t73 = and_r(t72, live);
				if any(&t73) {
					return;
				}
				x6 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x6) < (256u32))) { break; }
					let t74: u64 = 80u64;
					let t75 = splat((t74) as u32);
					let t76 = add_r(lo(x0), t75);
					let t77 = clt_r(t76, lo(x0));
					let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t77[r]));
					let t79 = cat_w(lo(t76), t78);
					let t80: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((80u64) as u64 as usize));
					let t81: u64 = ((x6) as u64);
					let t82 = splat((t81) as u32);
					let t83 = splat(((t81) >> 32) as u32);
					let t84 = add_r(lo(t79), t82);
					let t85 = clt_r(t84, lo(t79));
					let t86 = adc_r(hi(t79), t83, t85);
					let t87 = cat_w(lo(t84), t86);
					let t88: [usize; 32] = core::array::from_fn(|j| t80[j].wrapping_add((((x6) as u64)) as u64 as usize));
					let t89 = words16(t87);
					let t90 = words8(live);
					for j in 0..32 { if t90[j] != 0 { ((((t89[32 + j] as u64) << 32 | t89[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(0u8); } }
					let t91 = x6;
					x6 = (x6).wrapping_add(1u32);
				}
				x7 = 0u32;
				let mut t92 = live;
				loop {
					// Lanes part: each its own rounds.
					let t93: u64 = 16u64;
					let t94 = splat((t93) as u32);
					let t95 = add_r(lo(x0), t94);
					let t96 = clt_r(t95, lo(x0));
					let t97: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t96[r]));
					let t98 = cat_w(lo(t95), t97);
					let t99: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((16u64) as u64 as usize));
					let mut t100 = [Z; 16];
					t100 = ldj_u64(|j| (t99[j] as *const u8) as *const u8);
					let t101: u64 = ((x7) as u64);
					let t102 = splat((t101) as u32);
					let t103 = splat(((t101) >> 32) as u32);
					let t104 = lt64_r(t102, t103, lo(t100), hi(t100));
					t92 = and_r(t92, t104);
					if !(any(&t92)) { break; }
					let mut t105 = [Z; 8];
					let t106: u64 = 1360u64;
					let t107 = splat((t106) as u32);
					let t108 = add_r(lo(x0), t107);
					let t109 = clt_r(t108, lo(x0));
					let t110: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t109[r]));
					let t111 = cat_w(lo(t108), t110);
					let t112: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((1360u64) as u64 as usize));
					let t113: u64 = (((x7) as u64)).wrapping_mul(16u64);
					let t114 = splat((t113) as u32);
					let t115 = splat(((t113) >> 32) as u32);
					let t116 = add_r(lo(t111), t114);
					let t117 = clt_r(t116, lo(t111));
					let t118 = adc_r(hi(t111), t115, t117);
					let t119 = cat_w(lo(t116), t118);
					let t120: [usize; 32] = core::array::from_fn(|j| t112[j].wrapping_add(((((x7) as u64)).wrapping_mul(16u64)) as u64 as usize));
					let t121: u64 = (1u64).wrapping_mul(8u64);
					let t122 = splat((t121) as u32);
					let t123 = splat(((t121) >> 32) as u32);
					let t124 = add_r(lo(t119), t122);
					let t125 = clt_r(t124, lo(t119));
					let t126 = adc_r(hi(t119), t123, t125);
					let t127 = cat_w(lo(t124), t126);
					let t128: [usize; 32] = core::array::from_fn(|j| t120[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
					let mut t129 = [Z; 16];
					t129 = ldj_u64(|j| (t128[j] as *const u8) as *const u8);
					let t130: u64 = ((0i64) as u64);
					let t131 = splat((t130) as u32);
					let t132 = splat(((t130) >> 32) as u32);
					let t133 = lt64s_r(t131, t132, lo(t129), hi(t129));
					let t134 = mvn_r(t133);
					let t135 = and_r(t134, t92);
					if any(&t135) {
						t105 = orr_r(t105, t92);
					}
					let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t92[r], live[r]), t105[r]));
					if any(&t136) {
						let t137: u64 = 1360u64;
						let t138 = splat((t137) as u32);
						let t139 = add_r(lo(x0), t138);
						let t140 = clt_r(t139, lo(x0));
						let t141: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t140[r]));
						let t142 = cat_w(lo(t139), t141);
						let t143: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((1360u64) as u64 as usize));
						let t144: u64 = (((x7) as u64)).wrapping_mul(16u64);
						let t145 = splat((t144) as u32);
						let t146 = splat(((t144) >> 32) as u32);
						let t147 = add_r(lo(t142), t145);
						let t148 = clt_r(t147, lo(t142));
						let t149 = adc_r(hi(t142), t146, t148);
						let t150 = cat_w(lo(t147), t149);
						let t151: [usize; 32] = core::array::from_fn(|j| t143[j].wrapping_add(((((x7) as u64)).wrapping_mul(16u64)) as u64 as usize));
						let t152: u64 = (0u64).wrapping_mul(8u64);
						let t153 = splat((t152) as u32);
						let t154 = splat(((t152) >> 32) as u32);
						let t155 = add_r(lo(t150), t153);
						let t156 = clt_r(t155, lo(t150));
						let t157 = adc_r(hi(t150), t154, t156);
						let t158 = cat_w(lo(t155), t157);
						let t159: [usize; 32] = core::array::from_fn(|j| t151[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
						let mut t160 = [Z; 16];
						t160 = ldj_u64(|j| (t159[j] as *const u8) as *const u8);
						let t161 = b33_l_p(l, lid0, t92, t160);
						x8 = t161;
						let t162 = b34_l_p(l, lid0, t92, x8);
						x9 = t162;
						let t163 = b35_l_p(l, lid0, t92, x8);
						x10 = t163;
						let t164: u64 = 80u64;
						let t165 = splat((t164) as u32);
						let t166 = add_r(lo(x0), t165);
						let t167 = clt_r(t166, lo(x0));
						let t168: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t167[r]));
						let t169 = cat_w(lo(t166), t168);
						let t170: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((80u64) as u64 as usize));
						let t171 = add_r(lo(t169), x9);
						let t172 = clt_r(t171, lo(t169));
						let t173: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t169[(r + 8)], Z, t172[r]));
						let t174 = cat_w(lo(t171), t173);
						let t175: [uint32x4_t; 8] = lo(t174);
						let t176: [uint32x4_t; 8] = hi(t174);
						let t177 = addrs(t175, t176, t92);
						let mut t178 = [Z; 8];
						t178 = ldj_u8(|j| (t177[j] as *const u8) as *const u8);
						let t179 = splat(x10);
						let t180 = cgt_r(t179, t178);
						let t181 = and_r(t180, t92);
						if any(&t181) {
							let t182: u64 = 80u64;
							let t183 = splat((t182) as u32);
							let t184 = add_r(lo(x0), t183);
							let t185 = clt_r(t184, lo(x0));
							let t186: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t185[r]));
							let t187 = cat_w(lo(t184), t186);
							let t188: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((80u64) as u64 as usize));
							let t189 = add_r(lo(t187), x9);
							let t190 = clt_r(t189, lo(t187));
							let t191: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t187[(r + 8)], Z, t190[r]));
							let t192 = cat_w(lo(t189), t191);
							let t193 = words16(t192);
							let t194 = words8(t92);
							for j in 0..32 { if t194[j] != 0 { ((((t193[32 + j] as u64) << 32 | t193[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(((x10) as u8)); } }
						}
					}
					let t195 = and_r(t92, live);
					let t196 = x7;
					x7 = (x7).wrapping_add(1u32);
				}
			} else {
				let t197 = b36_ls_p(l, lid0, live, x4, x5);
				x11 = t197;
				let t198: u64 = 51536u64;
				let t199 = splat((t198) as u32);
				let t200 = add_r(lo(x0), t199);
				let t201 = clt_r(t200, lo(x0));
				let t202: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t201[r]));
				let t203 = cat_w(lo(t200), t202);
				let t204: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((51536u64) as u64 as usize));
				let t205: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t206: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t207 = cat_w(t205, t206);
				let t208: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t203[r], t207[r]));
				let t209 = clt_r(t208, lo(t203));
				let t210 = adc_r(hi(t203), hi(t207), t209);
				let t211 = cat_w(lo(t208), t210);
				let t212: [uint32x4_t; 8] = lo(t211);
				let t213: [uint32x4_t; 8] = hi(t211);
				let t214 = addrs(t212, t213, live);
				let mut t215 = [Z; 8];
				t215 = ldj_u32(|j| (t214[j] as *const u8) as *const u8);
				let t216: [uint32x4_t; 8] = lo(x2_w);
				let t217 = cgt_r(t215, t216);
				let mut t218 = [Z; 8];
				let t219 = and_r(live, t217);
				let t220 = bic_r(live, t217);
				{
					let t221: u64 = 51536u64;
					let t222 = splat((t221) as u32);
					let t223 = add_r(lo(x0), t222);
					let t224 = clt_r(t223, lo(x0));
					let t225: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t224[r]));
					let t226 = cat_w(lo(t223), t225);
					let t227: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((51536u64) as u64 as usize));
					let t228: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
					let t229: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
					let t230 = cat_w(t228, t229);
					let t231: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t226[r], t230[r]));
					let t232 = clt_r(t231, lo(t226));
					let t233 = adc_r(hi(t226), hi(t230), t232);
					let t234 = cat_w(lo(t231), t233);
					let t235: [uint32x4_t; 8] = lo(t234);
					let t236: [uint32x4_t; 8] = hi(t234);
					let t237 = addrs(t235, t236, t219);
					let mut t238 = [Z; 8];
					t238 = ldj_u32(|j| (t237[j] as *const u8) as *const u8);
					let t239: [uint32x4_t; 8] = lo(x2_w);
					let t240 = sub_r(t238, t239);
					t218 = bsl_r(t219, t240, t218);
				}
				{
					let t241 = [Z; 8];
					t218 = bsl_r(t220, t241, t218);
				}
				let t242: u64 = 51536u64;
				let t243 = splat((t242) as u32);
				let t244 = add_r(lo(x0), t243);
				let t245 = clt_r(t244, lo(x0));
				let t246: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t245[r]));
				let t247 = cat_w(lo(t244), t246);
				let t248: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((51536u64) as u64 as usize));
				let t249: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t250: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t251 = cat_w(t249, t250);
				let t252: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t247[r], t251[r]));
				let t253 = clt_r(t252, lo(t247));
				let t254 = adc_r(hi(t247), hi(t251), t253);
				let t255 = cat_w(lo(t252), t254);
				let t256 = words16(t255);
				let t257 = words8(t218);
				let t258 = words8(live);
				for j in 0..32 { if t258[j] != 0 { ((((t256[32 + j] as u64) << 32 | t256[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t257[j]); } }
				let t259: u32;
				if ((x5) < (32u32)) {
					t259 = x5;
				} else {
					t259 = 32u32;
				}
				x12 = t259;
				let t260: u64 = 51536u64;
				let t261 = splat((t260) as u32);
				let t262 = add_r(lo(x0), t261);
				let t263 = clt_r(t262, lo(x0));
				let t264: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t263[r]));
				let t265 = cat_w(lo(t262), t264);
				let t266: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((51536u64) as u64 as usize));
				let t267: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t268: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t269 = cat_w(t267, t268);
				let t270: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t265[r], t269[r]));
				let t271 = clt_r(t270, lo(t265));
				let t272 = adc_r(hi(t265), hi(t269), t271);
				let t273 = cat_w(lo(t270), t272);
				let t274: [uint32x4_t; 8] = lo(t273);
				let t275: [uint32x4_t; 8] = hi(t273);
				let t276 = addrs(t274, t275, live);
				let mut t277 = [Z; 8];
				t277 = ldj_u32(|j| (t276[j] as *const u8) as *const u8);
				let t278 = [Z; 8];
				let t279 = ceq_r(t277, t278);
				let t280: u64 = 80u64;
				let t281 = splat((t280) as u32);
				let t282 = add_r(lo(x0), t281);
				let t283 = clt_r(t282, lo(x0));
				let t284: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t283[r]));
				let t285 = cat_w(lo(t282), t284);
				let t286: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((80u64) as u64 as usize));
				let t287 = add_r(lo(t285), x4);
				let t288 = clt_r(t287, lo(t285));
				let t289: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t285[(r + 8)], Z, t288[r]));
				let t290 = cat_w(lo(t287), t289);
				let t291: [uint32x4_t; 8] = lo(t290);
				let t292: [uint32x4_t; 8] = hi(t290);
				let t293 = addrs(t291, t292, live);
				let mut t294 = [Z; 8];
				t294 = ldj_u8(|j| (t293[j] as *const u8) as *const u8);
				let t295 = splat(x12);
				let t296 = cge_r(t295, t294);
				let t297 = and_r(t279, t296);
				let t298 = and_r(t297, live);
				if any(&t298) {
					let t299 = b52_ll_p(l, lid0, live, x0, x4);
					let t300: u64 = 80u64;
					let t301 = splat((t300) as u32);
					let t302 = add_r(lo(x0), t301);
					let t303 = clt_r(t302, lo(x0));
					let t304: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t303[r]));
					let t305 = cat_w(lo(t302), t304);
					let t306: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((80u64) as u64 as usize));
					let t307 = add_r(lo(t305), x4);
					let t308 = clt_r(t307, lo(t305));
					let t309: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t305[(r + 8)], Z, t308[r]));
					let t310 = cat_w(lo(t307), t309);
					let t311 = words16(t310);
					let t312 = words8(t299);
					let t313 = words8(live);
					for j in 0..32 { if t313[j] != 0 { ((((t311[32 + j] as u64) << 32 | t311[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(((t312[j]) as u8)); } }
				}
			}
		}
	}
}

/// `sk_remove`.
#[inline]
unsafe fn b24_lls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: [uint32x4_t; 16] = t0;
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 8];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 8];
	let mut x10: u32 = 0;
	let mut x11 = [Z; 8];
	let mut x12: u32 = 0;
	let mut live = splat(u32::MAX);
	let t1: [uint32x4_t; 8] = lo(x0);
	let t2: [uint32x4_t; 8] = hi(x0);
	let t3 = addrs(t1, t2, splat(u32::MAX));
	let mut t4 = [Z; 16];
	t4 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x2_w[r], x2_w[(r + 8)], t4[r], t4[(r + 8)]));
	let mut t6 = [Z; 16];
	let t7 = mvn_r(t5);
	{
		t6 = bsl_w(t5, x2_w, t6);
	}
	{
		let mut t8 = [Z; 16];
		t8 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
		t6 = bsl_w(t7, t8, t6);
	}
	x2_w = t6;
	let t9: u64 = 0u64;
	let t10 = splat((t9) as u32);
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x2_w[r], x2_w[(r + 8)], t10[r], Z));
	if any(&t11) {
		return;
	}
	let t12 = b33_l_f(l, lid0, x1);
	x3 = t12;
	let t13 = b34_l_f(l, lid0, x3);
	x4 = t13;
	let t14 = b35_l_f(l, lid0, x3);
	x5 = t14;
	let t15: u64 = 0u64;
	let t16 = splat((t15) as u32);
	let t17 = clt_r(t16, lo(x2_w));
	let t18 = sub_r(t16, lo(x2_w));
	let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x2_w[(r + 8)], t17[r]));
	let t20 = cat_w(t18, t19);
	b37_lll_f(l, lid0, x0, x3, t20);
	let mut t21 = [Z; 16];
	t21 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
	let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t21[r], x2_w[r]));
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t21[r], x2_w[r]));
	let t24 = sbc_r(hi(t21), hi(x2_w), t22);
	let t25 = cat_w(t23, t24);
	let t26 = words16(x0);
	let t27 = words16(t25);
	for j in 0..32 { { ((((t26[32 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t27[32 + j] as u64) << 32 | t27[j] as u64)); } }
	let t28: u64 = 8u64;
	let t29 = splat((t28) as u32);
	let t30 = add_r(lo(x0), t29);
	let t31 = clt_r(t30, lo(x0));
	let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t31[r]));
	let t33 = cat_w(lo(t30), t32);
	let t34: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((8u64) as u64 as usize));
	let mut t35 = [Z; 16];
	t35 = ldj_u64(|j| (t34[j] as *const u8) as *const u8);
	let t36: u64 = 2u64;
	let t37 = splat((t36) as u32);
	let t38: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t35[r], t35[(r + 8)], t37[r], Z));
	if any(&t38) {
		b49_lll_f(l, lid0, x0, x1, x2_w);
	} else {
		let t39: u64 = 8u64;
		let t40 = splat((t39) as u32);
		let t41 = add_r(lo(x0), t40);
		let t42 = clt_r(t41, lo(x0));
		let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t42[r]));
		let t44 = cat_w(lo(t41), t43);
		let t45: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((8u64) as u64 as usize));
		let mut t46 = [Z; 16];
		t46 = ldj_u64(|j| (t45[j] as *const u8) as *const u8);
		let t47: u64 = 1u64;
		let t48 = splat((t47) as u32);
		let t49: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t46[r], t46[(r + 8)], t48[r], Z));
		if any(&t49) {
			b50_lll_f(l, lid0, x0, x1, x2_w);
		} else {
			let t50: u64 = 8u64;
			let t51 = splat((t50) as u32);
			let t52 = add_r(lo(x0), t51);
			let t53 = clt_r(t52, lo(x0));
			let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t53[r]));
			let t55 = cat_w(lo(t52), t54);
			let t56: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((8u64) as u64 as usize));
			let mut t57 = [Z; 16];
			t57 = ldj_u64(|j| (t56[j] as *const u8) as *const u8);
			let t58: u64 = 0u64;
			let t59 = splat((t58) as u32);
			let t60: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t57[r], t57[(r + 8)], t59[r], Z));
			if any(&t60) {
				let t61 = b51_lll_f(l, lid0, x0, x1, x2_w);
				let t62: u64 = ((0i64) as u64);
				let t63 = splat((t62) as u32);
				let t64 = splat(((t62) >> 32) as u32);
				let t65 = eq64_r(lo(t61), hi(t61), t63, t64);
				let t66 = mvn_r(t65);
				if any(&t66) {
					return;
				}
				x6 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x6) < (256u32))) { break; }
					let t67: u64 = 80u64;
					let t68 = splat((t67) as u32);
					let t69 = add_r(lo(x0), t68);
					let t70 = clt_r(t69, lo(x0));
					let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t70[r]));
					let t72 = cat_w(lo(t69), t71);
					let t73: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((80u64) as u64 as usize));
					let t74: u64 = ((x6) as u64);
					let t75 = splat((t74) as u32);
					let t76 = splat(((t74) >> 32) as u32);
					let t77 = add_r(lo(t72), t75);
					let t78 = clt_r(t77, lo(t72));
					let t79 = adc_r(hi(t72), t76, t78);
					let t80 = cat_w(lo(t77), t79);
					let t81: [usize; 32] = core::array::from_fn(|j| t73[j].wrapping_add((((x6) as u64)) as u64 as usize));
					let t82 = words16(t80);
					for j in 0..32 { { ((((t82[32 + j] as u64) << 32 | t82[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(0u8); } }
					let t83 = x6;
					x6 = (x6).wrapping_add(1u32);
				}
				x7 = 0u32;
				let mut t84 = live;
				loop {
					// Lanes part: each its own rounds.
					let t85: u64 = 16u64;
					let t86 = splat((t85) as u32);
					let t87 = add_r(lo(x0), t86);
					let t88 = clt_r(t87, lo(x0));
					let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t88[r]));
					let t90 = cat_w(lo(t87), t89);
					let t91: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((16u64) as u64 as usize));
					let mut t92 = [Z; 16];
					t92 = ldj_u64(|j| (t91[j] as *const u8) as *const u8);
					let t93: u64 = ((x7) as u64);
					let t94 = splat((t93) as u32);
					let t95 = splat(((t93) >> 32) as u32);
					let t96 = lt64_r(t94, t95, lo(t92), hi(t92));
					t84 = and_r(t84, t96);
					if !(any(&t84)) { break; }
					let mut t97 = [Z; 8];
					let t98: u64 = 1360u64;
					let t99 = splat((t98) as u32);
					let t100 = add_r(lo(x0), t99);
					let t101 = clt_r(t100, lo(x0));
					let t102: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t101[r]));
					let t103 = cat_w(lo(t100), t102);
					let t104: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((1360u64) as u64 as usize));
					let t105: u64 = (((x7) as u64)).wrapping_mul(16u64);
					let t106 = splat((t105) as u32);
					let t107 = splat(((t105) >> 32) as u32);
					let t108 = add_r(lo(t103), t106);
					let t109 = clt_r(t108, lo(t103));
					let t110 = adc_r(hi(t103), t107, t109);
					let t111 = cat_w(lo(t108), t110);
					let t112: [usize; 32] = core::array::from_fn(|j| t104[j].wrapping_add(((((x7) as u64)).wrapping_mul(16u64)) as u64 as usize));
					let t113: u64 = (1u64).wrapping_mul(8u64);
					let t114 = splat((t113) as u32);
					let t115 = splat(((t113) >> 32) as u32);
					let t116 = add_r(lo(t111), t114);
					let t117 = clt_r(t116, lo(t111));
					let t118 = adc_r(hi(t111), t115, t117);
					let t119 = cat_w(lo(t116), t118);
					let t120: [usize; 32] = core::array::from_fn(|j| t112[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
					let mut t121 = [Z; 16];
					t121 = ldj_u64(|j| (t120[j] as *const u8) as *const u8);
					let t122: u64 = ((0i64) as u64);
					let t123 = splat((t122) as u32);
					let t124 = splat(((t122) >> 32) as u32);
					let t125 = lt64s_r(t123, t124, lo(t121), hi(t121));
					let t126 = mvn_r(t125);
					let t127 = and_r(t126, t84);
					if any(&t127) {
						t97 = orr_r(t97, t84);
					}
					let t128: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t84[r], live[r]), t97[r]));
					if any(&t128) {
						let t129: u64 = 1360u64;
						let t130 = splat((t129) as u32);
						let t131 = add_r(lo(x0), t130);
						let t132 = clt_r(t131, lo(x0));
						let t133: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t132[r]));
						let t134 = cat_w(lo(t131), t133);
						let t135: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((1360u64) as u64 as usize));
						let t136: u64 = (((x7) as u64)).wrapping_mul(16u64);
						let t137 = splat((t136) as u32);
						let t138 = splat(((t136) >> 32) as u32);
						let t139 = add_r(lo(t134), t137);
						let t140 = clt_r(t139, lo(t134));
						let t141 = adc_r(hi(t134), t138, t140);
						let t142 = cat_w(lo(t139), t141);
						let t143: [usize; 32] = core::array::from_fn(|j| t135[j].wrapping_add(((((x7) as u64)).wrapping_mul(16u64)) as u64 as usize));
						let t144: u64 = (0u64).wrapping_mul(8u64);
						let t145 = splat((t144) as u32);
						let t146 = splat(((t144) >> 32) as u32);
						let t147 = add_r(lo(t142), t145);
						let t148 = clt_r(t147, lo(t142));
						let t149 = adc_r(hi(t142), t146, t148);
						let t150 = cat_w(lo(t147), t149);
						let t151: [usize; 32] = core::array::from_fn(|j| t143[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
						let mut t152 = [Z; 16];
						t152 = ldj_u64(|j| (t151[j] as *const u8) as *const u8);
						let t153 = b33_l_p(l, lid0, t84, t152);
						x8 = t153;
						let t154 = b34_l_p(l, lid0, t84, x8);
						x9 = t154;
						let t155 = b35_l_p(l, lid0, t84, x8);
						x10 = t155;
						let t156: u64 = 80u64;
						let t157 = splat((t156) as u32);
						let t158 = add_r(lo(x0), t157);
						let t159 = clt_r(t158, lo(x0));
						let t160: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t159[r]));
						let t161 = cat_w(lo(t158), t160);
						let t162: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((80u64) as u64 as usize));
						let t163 = add_r(lo(t161), x9);
						let t164 = clt_r(t163, lo(t161));
						let t165: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t161[(r + 8)], Z, t164[r]));
						let t166 = cat_w(lo(t163), t165);
						let t167: [uint32x4_t; 8] = lo(t166);
						let t168: [uint32x4_t; 8] = hi(t166);
						let t169 = addrs(t167, t168, t84);
						let mut t170 = [Z; 8];
						t170 = ldj_u8(|j| (t169[j] as *const u8) as *const u8);
						let t171 = splat(x10);
						let t172 = cgt_r(t171, t170);
						let t173 = and_r(t172, t84);
						if any(&t173) {
							let t174: u64 = 80u64;
							let t175 = splat((t174) as u32);
							let t176 = add_r(lo(x0), t175);
							let t177 = clt_r(t176, lo(x0));
							let t178: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t177[r]));
							let t179 = cat_w(lo(t176), t178);
							let t180: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((80u64) as u64 as usize));
							let t181 = add_r(lo(t179), x9);
							let t182 = clt_r(t181, lo(t179));
							let t183: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t179[(r + 8)], Z, t182[r]));
							let t184 = cat_w(lo(t181), t183);
							let t185 = words16(t184);
							let t186 = words8(t84);
							for j in 0..32 { if t186[j] != 0 { ((((t185[32 + j] as u64) << 32 | t185[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(((x10) as u8)); } }
						}
					}
					let t187 = and_r(t84, live);
					let t188 = x7;
					x7 = (x7).wrapping_add(1u32);
				}
			} else {
				let t189 = b36_ls_f(l, lid0, x4, x5);
				x11 = t189;
				let t190: u64 = 51536u64;
				let t191 = splat((t190) as u32);
				let t192 = add_r(lo(x0), t191);
				let t193 = clt_r(t192, lo(x0));
				let t194: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t193[r]));
				let t195 = cat_w(lo(t192), t194);
				let t196: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((51536u64) as u64 as usize));
				let t197: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t198: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t199 = cat_w(t197, t198);
				let t200: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t195[r], t199[r]));
				let t201 = clt_r(t200, lo(t195));
				let t202 = adc_r(hi(t195), hi(t199), t201);
				let t203 = cat_w(lo(t200), t202);
				let t204: [uint32x4_t; 8] = lo(t203);
				let t205: [uint32x4_t; 8] = hi(t203);
				let t206 = addrs(t204, t205, splat(u32::MAX));
				let mut t207 = [Z; 8];
				t207 = ldj_u32(|j| (t206[j] as *const u8) as *const u8);
				let t208: [uint32x4_t; 8] = lo(x2_w);
				let t209 = cgt_r(t207, t208);
				let mut t210 = [Z; 8];
				let t211 = mvn_r(t209);
				{
					let t212: u64 = 51536u64;
					let t213 = splat((t212) as u32);
					let t214 = add_r(lo(x0), t213);
					let t215 = clt_r(t214, lo(x0));
					let t216: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t215[r]));
					let t217 = cat_w(lo(t214), t216);
					let t218: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((51536u64) as u64 as usize));
					let t219: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
					let t220: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
					let t221 = cat_w(t219, t220);
					let t222: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t217[r], t221[r]));
					let t223 = clt_r(t222, lo(t217));
					let t224 = adc_r(hi(t217), hi(t221), t223);
					let t225 = cat_w(lo(t222), t224);
					let t226: [uint32x4_t; 8] = lo(t225);
					let t227: [uint32x4_t; 8] = hi(t225);
					let t228 = addrs(t226, t227, t209);
					let mut t229 = [Z; 8];
					t229 = ldj_u32(|j| (t228[j] as *const u8) as *const u8);
					let t230: [uint32x4_t; 8] = lo(x2_w);
					let t231 = sub_r(t229, t230);
					t210 = bsl_r(t209, t231, t210);
				}
				{
					let t232 = [Z; 8];
					t210 = bsl_r(t211, t232, t210);
				}
				let t233: u64 = 51536u64;
				let t234 = splat((t233) as u32);
				let t235 = add_r(lo(x0), t234);
				let t236 = clt_r(t235, lo(x0));
				let t237: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t236[r]));
				let t238 = cat_w(lo(t235), t237);
				let t239: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((51536u64) as u64 as usize));
				let t240: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t241: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t242 = cat_w(t240, t241);
				let t243: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t238[r], t242[r]));
				let t244 = clt_r(t243, lo(t238));
				let t245 = adc_r(hi(t238), hi(t242), t244);
				let t246 = cat_w(lo(t243), t245);
				let t247 = words16(t246);
				let t248 = words8(t210);
				for j in 0..32 { { ((((t247[32 + j] as u64) << 32 | t247[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t248[j]); } }
				let t249: u32;
				if ((x5) < (32u32)) {
					t249 = x5;
				} else {
					t249 = 32u32;
				}
				x12 = t249;
				let t250: u64 = 51536u64;
				let t251 = splat((t250) as u32);
				let t252 = add_r(lo(x0), t251);
				let t253 = clt_r(t252, lo(x0));
				let t254: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t253[r]));
				let t255 = cat_w(lo(t252), t254);
				let t256: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((51536u64) as u64 as usize));
				let t257: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t258: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t259 = cat_w(t257, t258);
				let t260: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t255[r], t259[r]));
				let t261 = clt_r(t260, lo(t255));
				let t262 = adc_r(hi(t255), hi(t259), t261);
				let t263 = cat_w(lo(t260), t262);
				let t264: [uint32x4_t; 8] = lo(t263);
				let t265: [uint32x4_t; 8] = hi(t263);
				let t266 = addrs(t264, t265, splat(u32::MAX));
				let mut t267 = [Z; 8];
				t267 = ldj_u32(|j| (t266[j] as *const u8) as *const u8);
				let t268 = [Z; 8];
				let t269 = ceq_r(t267, t268);
				let t270: u64 = 80u64;
				let t271 = splat((t270) as u32);
				let t272 = add_r(lo(x0), t271);
				let t273 = clt_r(t272, lo(x0));
				let t274: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t273[r]));
				let t275 = cat_w(lo(t272), t274);
				let t276: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((80u64) as u64 as usize));
				let t277 = add_r(lo(t275), x4);
				let t278 = clt_r(t277, lo(t275));
				let t279: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t275[(r + 8)], Z, t278[r]));
				let t280 = cat_w(lo(t277), t279);
				let t281: [uint32x4_t; 8] = lo(t280);
				let t282: [uint32x4_t; 8] = hi(t280);
				let t283 = addrs(t281, t282, splat(u32::MAX));
				let mut t284 = [Z; 8];
				t284 = ldj_u8(|j| (t283[j] as *const u8) as *const u8);
				let t285 = splat(x12);
				let t286 = cge_r(t285, t284);
				let t287 = and_r(t269, t286);
				if any(&t287) {
					let t288 = b52_ll_f(l, lid0, x0, x4);
					let t289: u64 = 80u64;
					let t290 = splat((t289) as u32);
					let t291 = add_r(lo(x0), t290);
					let t292 = clt_r(t291, lo(x0));
					let t293: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t292[r]));
					let t294 = cat_w(lo(t291), t293);
					let t295: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((80u64) as u64 as usize));
					let t296 = add_r(lo(t294), x4);
					let t297 = clt_r(t296, lo(t294));
					let t298: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t294[(r + 8)], Z, t297[r]));
					let t299 = cat_w(lo(t296), t298);
					let t300 = words16(t299);
					let t301 = words8(t288);
					for j in 0..32 { { ((((t300[32 + j] as u64) << 32 | t300[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(((t301[j]) as u8)); } }
				}
			}
		}
	}
}

/// `state_get`.
#[inline(always)]
unsafe fn b25_ssll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b54_ssl_p(l, lid0, live, x0, x1, x2);
	let t1 = b10_sl_p(l, lid0, live, x0, t0);
	let t2 = b53_ai64ll_p(l, lid0, live, (t1.as_ptr() as *const u8), 0u32, x2, x3);
	res = t2;
	return res;
}

/// `state_get`.
#[inline(always)]
unsafe fn b25_ssll_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = b54_ssl_f(l, lid0, x0, x1, x2);
	let t1 = b10_sl_f(l, lid0, x0, t0);
	let t2 = b53_ai64ll_f(l, lid0, (t1.as_ptr() as *const u8), 0u32, x2, x3);
	res = t2;
	return res;
}

/// `sk_group_emit`.
#[inline]
unsafe fn b26_lssisr8_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: *const u8, x2: u32, x3: u32, x4: u32, arg8: *const u8) -> [uint32x4_t; 8] {
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11 = [Z; 16];
	let mut x13 = [Z; 8];
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16 = [Z; 8];
	let mut x17: u32 = 0;
	let mut x18 = [Z; 8];
	let mut x19 = [Z; 8];
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23 = [Z; 8];
	let mut x25 = [Z; 8];
	let mut x26 = [Z; 16];
	let mut x27 = [Z; 8];
	let mut x28 = [Z; 8];
	let mut x29: u32 = 0;
	let mut x30 = [Z; 8];
	let mut x12_0 = [Z; 8];
	let mut x24_0 = [Z; 8];
	let mut x12_4 = [Z; 8];
	let mut x24_4 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0: u64 = 8u64;
	let t1 = splat((t0) as u32);
	let t2 = add_r(lo(x0), t1);
	let t3 = clt_r(t2, lo(x0));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t3[r]));
	let t5 = cat_w(lo(t2), t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7: [uint32x4_t; 8] = hi(t5);
	let t8 = addrs(t6, t7, splat(u32::MAX));
	let mut t9 = [Z; 16];
	t9 = ldj_u64(|j| (t8[j] as *const u8) as *const u8);
	let t10: [uint32x4_t; 8] = lo(t9);
	x6 = t10;
	let t11: [uint32x4_t; 8] = lo(x0);
	let t12: [uint32x4_t; 8] = hi(x0);
	let t13 = addrs(t11, t12, splat(u32::MAX));
	let mut t14 = [Z; 16];
	t14 = ldj_u64(|j| (t13[j] as *const u8) as *const u8);
	let t15 = b55_l_f(l, lid0, t14);
	let t16 = splat((2u32).wrapping_add(t15));
	x7 = t16;
	let t17 = iota(x3);
	let t18 = [Z; 8];
	let t19 = ceq_r(t17, t18);
	let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x1) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t19[r]));
	{
		if any(&t20) { (x1.wrapping_add(((x2) as u64) as usize) as *mut u8).write_unaligned(1u8); }
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(255)));
		let t22 = words8(t21);
		let t23 = bits(&t20);
		if t23 != 0 { let j = 31 - t23.leading_zeros() as usize; (x1.wrapping_add((((x2).wrapping_add(1u32)) as u64) as usize) as *mut u8).write_unaligned(((t22[j]) as u8)); }
		let mut t24 = [Z; 16];
		t24 = ldj_u64(|j| (t13[j] as *const u8) as *const u8);
		let t25 = b56_ssl_p(l, lid0, t20, x1, (x2).wrapping_add(2u32), t24);
	}
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		x8 = x3;
		loop {
			// Full rounds: every lane goes on.
			let t26 = iota(x8);
			let t27 = splat(256u32);
			let t28 = clt_r(t26, t27);
			if !all(&t28) { break; }
			let t29: u64 = 80u64;
			let t30 = splat((t29) as u32);
			let t31 = add_r(lo(x0), t30);
			let t32 = clt_r(t31, lo(x0));
			let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t32[r]));
			let t34 = cat_w(lo(t31), t33);
			let t35: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((80u64) as u64 as usize));
			let t36 = add_r(lo(t34), t26);
			let t37 = clt_r(t36, lo(t34));
			let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t34[(r + 8)], Z, t37[r]));
			let t39 = cat_w(lo(t36), t38);
			let t40: [uint32x4_t; 8] = lo(t39);
			let t41: [uint32x4_t; 8] = hi(t39);
			let t42 = addrs(t40, t41, splat(u32::MAX));
			let mut t43 = [Z; 8];
			t43 = ldj_u8(|j| (t42[j] as *const u8) as *const u8);
			let t44 = splat(x2);
			let t45 = add_r(t44, x7);
			let t46 = add_r(t45, t26);
			let t47 = words8(t46);
			stjf_u8(t43, |j| (x1 as *mut u8).add(t47[j] as usize * 1));
			x8 = x8.wrapping_add(x4);
		}
		let mut t48 = live;
		loop {
			// Lanes part: each its own rounds.
			let t49 = iota(x8);
			let t50 = splat(256u32);
			let t51 = clt_r(t49, t50);
			t48 = and_r(t48, t51);
			if !(any(&t48)) { break; }
			let t52: u64 = 80u64;
			let t53 = splat((t52) as u32);
			let t54 = add_r(lo(x0), t53);
			let t55 = clt_r(t54, lo(x0));
			let t56: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t55[r]));
			let t57 = cat_w(lo(t54), t56);
			let t58: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((80u64) as u64 as usize));
			let t59 = add_r(lo(t57), t49);
			let t60 = clt_r(t59, lo(t57));
			let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t57[(r + 8)], Z, t60[r]));
			let t62 = cat_w(lo(t59), t61);
			let t63: [uint32x4_t; 8] = lo(t62);
			let t64: [uint32x4_t; 8] = hi(t62);
			let t65 = addrs(t63, t64, t48);
			let mut t66 = [Z; 8];
			t66 = ldj_u8(|j| (t65[j] as *const u8) as *const u8);
			let t67 = splat(x2);
			let t68 = add_r(t67, x7);
			let t69 = add_r(t68, t49);
			let t70 = words8(t69);
			stj_u8(t48, t66, |j| (x1 as *mut u8).add(t70[j] as usize * 1));
			let t71 = and_r(t48, live);
			x8 = x8.wrapping_add(x4);
		}
	}
	let t72 = splat(256u32);
	let t73 = add_r(x7, t72);
	x7 = t73;
	x9 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x9) < (256u32))) { break; }
		x10 = x3.wrapping_add(x9);
		let t74 = iota(x10);
		let t75 = clt_r(t74, t72);
		let mut t76 = [Z; 16];
		let t77 = mvn_r(t75);
		if any(&t75) {
			let t78: u64 = 336u64;
			let t79 = splat((t78) as u32);
			let t80 = add_r(lo(x0), t79);
			let t81 = clt_r(t80, lo(x0));
			let t82: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t81[r]));
			let t83 = cat_w(lo(t80), t82);
			let t84: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((336u64) as u64 as usize));
			let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t74[r]));
			let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t74[r]));
			let t87 = cat_w(t85, t86);
			let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t83[r], t87[r]));
			let t89 = clt_r(t88, lo(t83));
			let t90 = adc_r(hi(t83), hi(t87), t89);
			let t91 = cat_w(lo(t88), t90);
			let t92: [uint32x4_t; 8] = lo(t91);
			let t93: [uint32x4_t; 8] = hi(t91);
			let t94 = addrs(t92, t93, t75);
			let mut t95 = [Z; 8];
			t95 = ldj_u32(|j| (t94[j] as *const u8) as *const u8);
			let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(t95[r]))));
			let t97 = cat_w(lo(t95), lo(t96));
			let t98: [uint32x4_t; 16];
			let t99 = bits(&t75);
			if t99.count_ones() <= 2 {
				let t100 = words16(t97);
				let mut t101 = [0u32; 64];
				let mut t102 = t99;
				while t102 != 0 {
					let j = t102.trailing_zeros() as usize;
					t102 &= t102 - 1;
					let t103 = b57_s_f(l, lid0, (((t100[32 + j] as u64) << 32 | t100[j] as u64) as i64));
					let t104: u64 = t103;
					t101[j] = t104 as u32;
					t101[32 + j] = (t104 >> 32) as u32;
				}
				t98 = regs16(t101);
			} else {
				let t105 = b57_l_p(l, lid0, t75, t97);
				t98 = t105;
			}
			t76 = bsl_w(t75, t98, t76);
		}
		{
			let t106 = splat64(0u64);
			t76 = bsl_w(t77, t106, t76);
		}
		x11 = t76;
		let t107 = clt_r(t74, t72);
		let mut t108 = [Z; 8];
		let t109 = mvn_r(t107);
		if any(&t107) {
			let t110: [uint32x4_t; 8];
			let t111 = bits(&t107);
			if t111.count_ones() <= 2 {
				let t112 = words16(x11);
				let mut t113 = [0u32; 32];
				let mut t114 = t111;
				while t114 != 0 {
					let j = t114.trailing_zeros() as usize;
					t114 &= t114 - 1;
					let t115 = b55_s_f(l, lid0, ((t112[32 + j] as u64) << 32 | t112[j] as u64));
					t113[j] = t115;
				}
				t110 = regs8(t113);
			} else {
				let t116 = b59_l_p(l, lid0, t107, x11);
				t110 = t116;
			}
			t108 = bsl_r(t107, t110, t108);
		}
		{
			t108 = bsl_r(t109, t18, t108);
		}
		let t117 = b58_lisr8_f(l, lid0, t108, x3, x4, arg8);
		let t118 = iota(0u32);
		let t119 = ld_u32((t117.as_ptr() as *const u8) as *const u8, t118, 8);
		x12_0 = t119;
		let t120 = ld_u32((t117.as_ptr() as *const u8).wrapping_add(4) as *const u8, t118, 8);
		x12_4 = t120;
		let t121 = clt_r(t74, t72);
		let t122: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x1) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t121[r]));
		{
			let t123 = splat(x2);
			let t124 = add_r(t123, x7);
			let t125 = add_r(t124, x12_0);
			let t126 = b60_sll_p(l, lid0, t122, x1, t125, x11);
		}
		let t127 = add_r(x7, x12_4);
		x7 = t127;
		x9 = (x9).wrapping_add(x4);
	}
	let t128 = ceq_r(x6, t18);
	if any(&t128) {
		let t129: u64 = 16u64;
		let t130 = splat((t129) as u32);
		let t131 = add_r(lo(x0), t130);
		let t132 = clt_r(t131, lo(x0));
		let t133: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t132[r]));
		let t134 = cat_w(lo(t131), t133);
		let t135: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((16u64) as u64 as usize));
		let mut t136 = [Z; 16];
		t136 = ldj_u64(|j| (t135[j] as *const u8) as *const u8);
		let t137: [uint32x4_t; 8] = lo(t136);
		x13 = t137;
		let t138 = b55_al1_f(l, lid0, core::ptr::null::<u8>(), x13);
		x14 = t138;
		x15 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t139 = splat(x15);
			let t140 = clt_r(t139, x13);
			if !(any(&t140)) { break; }
			let t141: u64 = 1360u64;
			let t142 = splat((t141) as u32);
			let t143 = add_r(lo(x0), t142);
			let t144 = clt_r(t143, lo(x0));
			let t145: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t144[r]));
			let t146 = cat_w(lo(t143), t145);
			let t147: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((1360u64) as u64 as usize));
			let t148: u64 = (((x15) as u64)).wrapping_mul(16u64);
			let t149 = splat((t148) as u32);
			let t150 = splat(((t148) >> 32) as u32);
			let t151 = add_r(lo(t146), t149);
			let t152 = clt_r(t151, lo(t146));
			let t153 = adc_r(hi(t146), t150, t152);
			let t154 = cat_w(lo(t151), t153);
			let t155: [usize; 32] = core::array::from_fn(|j| t147[j].wrapping_add(((((x15) as u64)).wrapping_mul(16u64)) as u64 as usize));
			let t156: u64 = (0u64).wrapping_mul(8u64);
			let t157 = splat((t156) as u32);
			let t158 = splat(((t156) >> 32) as u32);
			let t159 = add_r(lo(t154), t157);
			let t160 = clt_r(t159, lo(t154));
			let t161 = adc_r(hi(t154), t158, t160);
			let t162 = cat_w(lo(t159), t161);
			let t163: [usize; 32] = core::array::from_fn(|j| t155[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
			let mut t164 = [Z; 16];
			t164 = ldj_u64(|j| (t163[j] as *const u8) as *const u8);
			let t165 = b61_l_f(l, lid0, t164);
			let t166 = b55_l_f(l, lid0, t165);
			let t167: u64 = 1360u64;
			let t168 = splat((t167) as u32);
			let t169 = add_r(lo(x0), t168);
			let t170 = clt_r(t169, lo(x0));
			let t171: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t170[r]));
			let t172 = cat_w(lo(t169), t171);
			let t173: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((1360u64) as u64 as usize));
			let t174: u64 = (((x15) as u64)).wrapping_mul(16u64);
			let t175 = splat((t174) as u32);
			let t176 = splat(((t174) >> 32) as u32);
			let t177 = add_r(lo(t172), t175);
			let t178 = clt_r(t177, lo(t172));
			let t179 = adc_r(hi(t172), t176, t178);
			let t180 = cat_w(lo(t177), t179);
			let t181: [usize; 32] = core::array::from_fn(|j| t173[j].wrapping_add(((((x15) as u64)).wrapping_mul(16u64)) as u64 as usize));
			let t182: u64 = (1u64).wrapping_mul(8u64);
			let t183 = splat((t182) as u32);
			let t184 = splat(((t182) >> 32) as u32);
			let t185 = add_r(lo(t180), t183);
			let t186 = clt_r(t185, lo(t180));
			let t187 = adc_r(hi(t180), t184, t186);
			let t188 = cat_w(lo(t185), t187);
			let t189: [usize; 32] = core::array::from_fn(|j| t181[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
			let mut t190 = [Z; 16];
			t190 = ldj_u64(|j| (t189[j] as *const u8) as *const u8);
			let t191 = b55_l_f(l, lid0, t190);
			x14 = (x14).wrapping_add((t166).wrapping_add(t191));
			let t192 = x15;
			x15 = (x15).wrapping_add(1u32);
		}
		let t193 = ceq_r(t17, t18);
		let t194: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x1) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t193[r]));
		{
			let t195 = splat(x2);
			let t196 = add_r(t195, x7);
			let t197 = b62_slal1_p(l, lid0, t194, x1, t196, core::ptr::null::<u8>(), x13);
			x16 = t197;
			x17 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				let t198 = splat(x17);
				let t199 = clt_r(t198, x13);
				let t200 = and_r(t199, t194);
				if !(any(&t200)) { break; }
				let t201: u64 = 1360u64;
				let t202 = splat((t201) as u32);
				let t203 = add_r(lo(x0), t202);
				let t204 = clt_r(t203, lo(x0));
				let t205: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t204[r]));
				let t206 = cat_w(lo(t203), t205);
				let t207: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((1360u64) as u64 as usize));
				let t208: u64 = (((x17) as u64)).wrapping_mul(16u64);
				let t209 = splat((t208) as u32);
				let t210 = splat(((t208) >> 32) as u32);
				let t211 = add_r(lo(t206), t209);
				let t212 = clt_r(t211, lo(t206));
				let t213 = adc_r(hi(t206), t210, t212);
				let t214 = cat_w(lo(t211), t213);
				let t215: [usize; 32] = core::array::from_fn(|j| t207[j].wrapping_add(((((x17) as u64)).wrapping_mul(16u64)) as u64 as usize));
				let t216: u64 = (0u64).wrapping_mul(8u64);
				let t217 = splat((t216) as u32);
				let t218 = splat(((t216) >> 32) as u32);
				let t219 = add_r(lo(t214), t217);
				let t220 = clt_r(t219, lo(t214));
				let t221 = adc_r(hi(t214), t218, t220);
				let t222 = cat_w(lo(t219), t221);
				let t223: [usize; 32] = core::array::from_fn(|j| t215[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
				let mut t224 = [Z; 16];
				t224 = ldj_u64(|j| (t223[j] as *const u8) as *const u8);
				let t225 = b57_l_p(l, lid0, t194, t224);
				let t226 = b62_sll_p(l, lid0, t194, x1, x16, t225);
				let t227: u64 = 1360u64;
				let t228 = splat((t227) as u32);
				let t229 = add_r(lo(x0), t228);
				let t230 = clt_r(t229, lo(x0));
				let t231: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t230[r]));
				let t232 = cat_w(lo(t229), t231);
				let t233: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((1360u64) as u64 as usize));
				let t234: u64 = (((x17) as u64)).wrapping_mul(16u64);
				let t235 = splat((t234) as u32);
				let t236 = splat(((t234) >> 32) as u32);
				let t237 = add_r(lo(t232), t235);
				let t238 = clt_r(t237, lo(t232));
				let t239 = adc_r(hi(t232), t236, t238);
				let t240 = cat_w(lo(t237), t239);
				let t241: [usize; 32] = core::array::from_fn(|j| t233[j].wrapping_add(((((x17) as u64)).wrapping_mul(16u64)) as u64 as usize));
				let t242: u64 = (1u64).wrapping_mul(8u64);
				let t243 = splat((t242) as u32);
				let t244 = splat(((t242) >> 32) as u32);
				let t245 = add_r(lo(t240), t243);
				let t246 = clt_r(t245, lo(t240));
				let t247 = adc_r(hi(t240), t244, t246);
				let t248 = cat_w(lo(t245), t247);
				let t249: [usize; 32] = core::array::from_fn(|j| t241[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
				let mut t250 = [Z; 16];
				t250 = ldj_u64(|j| (t249[j] as *const u8) as *const u8);
				let t251 = b62_sll_p(l, lid0, t194, x1, t226, t250);
				x16 = t251;
				let t252 = x17;
				x17 = (x17).wrapping_add(1u32);
			}
		}
		let t253 = splat(x14);
		let t254 = add_r(x7, t253);
		res = t254;
		return res;
	}
	let t255 = splat(2u32);
	let t256 = ceq_r(x6, t255);
	if any(&t256) {
		let t257: u64 = 48u64;
		let t258 = splat((t257) as u32);
		let t259 = add_r(lo(x0), t258);
		let t260 = clt_r(t259, lo(x0));
		let t261: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t260[r]));
		let t262 = cat_w(lo(t259), t261);
		let t263: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((48u64) as u64 as usize));
		let mut t264 = [Z; 16];
		t264 = ldj_u64(|j| (t263[j] as *const u8) as *const u8);
		let t265: [uint32x4_t; 8] = lo(t264);
		x18 = t265;
		x19 = t18;
		x20 = x3;
		let mut t266 = live;
		loop {
			let t267 = bits(&t266);
			if t267.count_ones() <= 2 {
				let mut t268 = t267;
				while t268 != 0 {
					let j = t268.trailing_zeros() as usize;
					t268 &= t268 - 1;
					let t269 = words16(x0);
					let mut x0_j: *const u8 = (((t269[32 + j] as u64) << 32 | t269[j] as u64) as usize as *const u8);
					let t270 = words8(x18);
					let mut x18_j: u32 = t270[j];
					let t271 = words8(x19);
					let mut x19_j: u32 = t271[j];
					let mut x20_j: u32 = (x20).wrapping_add(j as u32);
					loop {
						if !(((x20_j) < (x18_j))) { break; }
						let mut t272: bool = (((x0_j.wrapping_add(18768u64 as usize).wrapping_add((((x20_j) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) != (-1i64));
						if t272 {
							t272 = (((x0_j.wrapping_add(18768u64 as usize).wrapping_add((((x20_j) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64));
						}
						let t273: u32;
						if t272 {
							t273 = 1u32;
						} else {
							t273 = 0u32;
						}
						x19_j = (x19_j).wrapping_add(t273);
						x20_j = (x20_j).wrapping_add(x4);
					}
					let mut t274 = words8(x19);
					t274[j] = x19_j as u32;
					x19 = regs8(t274);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t275 = iota(x20);
			let t276 = clt_r(t275, x18);
			t266 = and_r(t266, t276);
			if !(any(&t266)) { break; }
			let t277: u64 = 18768u64;
			let t278 = splat((t277) as u32);
			let t279 = add_r(lo(x0), t278);
			let t280 = clt_r(t279, lo(x0));
			let t281: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t280[r]));
			let t282 = cat_w(lo(t279), t281);
			let t283: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((18768u64) as u64 as usize));
			let t284: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t275[r]));
			let t285: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t275[r]));
			let t286 = cat_w(t284, t285);
			let t287: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t282[r], t286[r]));
			let t288 = clt_r(t287, lo(t282));
			let t289 = adc_r(hi(t282), hi(t286), t288);
			let t290 = cat_w(lo(t287), t289);
			let t291: u64 = (0u64).wrapping_mul(8u64);
			let t292 = splat((t291) as u32);
			let t293 = splat(((t291) >> 32) as u32);
			let t294 = add_r(lo(t290), t292);
			let t295 = clt_r(t294, lo(t290));
			let t296 = adc_r(hi(t290), t293, t295);
			let t297 = cat_w(lo(t294), t296);
			let t298: [uint32x4_t; 8] = lo(t297);
			let t299: [uint32x4_t; 8] = hi(t297);
			let t300 = addrs(t298, t299, t266);
			let mut t301 = [Z; 16];
			t301 = ldj_u64(|j| (t300[j] as *const u8) as *const u8);
			let t302: u64 = ((-1i64) as u64);
			let t303 = splat((t302) as u32);
			let t304 = splat(((t302) >> 32) as u32);
			let t305 = eq64_r(lo(t301), hi(t301), t303, t304);
			let t306 = mvn_r(t305);
			let t307: u64 = 18768u64;
			let t308 = splat((t307) as u32);
			let t309 = add_r(lo(x0), t308);
			let t310 = clt_r(t309, lo(x0));
			let t311: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t310[r]));
			let t312 = cat_w(lo(t309), t311);
			let t313: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((18768u64) as u64 as usize));
			let t314: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t275[r]));
			let t315: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t275[r]));
			let t316 = cat_w(t314, t315);
			let t317: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t312[r], t316[r]));
			let t318 = clt_r(t317, lo(t312));
			let t319 = adc_r(hi(t312), hi(t316), t318);
			let t320 = cat_w(lo(t317), t319);
			let t321: u64 = (1u64).wrapping_mul(8u64);
			let t322 = splat((t321) as u32);
			let t323 = splat(((t321) >> 32) as u32);
			let t324 = add_r(lo(t320), t322);
			let t325 = clt_r(t324, lo(t320));
			let t326 = adc_r(hi(t320), t323, t325);
			let t327 = cat_w(lo(t324), t326);
			let t328: [uint32x4_t; 8] = lo(t327);
			let t329: [uint32x4_t; 8] = hi(t327);
			let t330 = addrs(t328, t329, t266);
			let mut t331 = [Z; 16];
			t331 = ldj_u64(|j| (t330[j] as *const u8) as *const u8);
			let t332: u64 = ((0i64) as u64);
			let t333 = splat((t332) as u32);
			let t334 = splat(((t332) >> 32) as u32);
			let t335 = lt64s_r(t333, t334, lo(t331), hi(t331));
			let t336 = and_r(t306, t335);
			let mut t337 = [Z; 8];
			let t338 = and_r(t266, t336);
			let t339 = bic_r(t266, t336);
			{
				let t340 = splat(1u32);
				t337 = bsl_r(t338, t340, t337);
			}
			{
				t337 = bsl_r(t339, t18, t337);
			}
			let t341 = add_r(x19, t337);
			x19 = bsl_r(t266, t341, x19);
			let t342 = and_r(t266, live);
			x20 = x20.wrapping_add(x4);
		}
		let t343 = b63_lisr8_f(l, lid0, x19, x3, x4, arg8);
		let t344 = splat(t343);
		x19 = t344;
		let t345 = ceq_r(t17, t18);
		let t346: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x1) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t345[r]));
		{
			let t347 = splat(x2);
			let t348 = add_r(t347, x7);
			let t349 = b60_slal1_p(l, lid0, t346, x1, t348, core::ptr::null::<u8>(), x19);
		}
		let t350 = b65_al1_f(l, lid0, core::ptr::null::<u8>(), x19);
		let t351 = add_r(x7, t350);
		x7 = t351;
		x21 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t352 = splat(x21);
			let t353 = clt_r(t352, x18);
			if !(any(&t353)) { break; }
			x22 = x3.wrapping_add(x21);
			let t354 = iota(x22);
			let t355 = clt_r(t354, x18);
			let t356: u64 = 18768u64;
			let t357 = splat((t356) as u32);
			let t358 = add_r(lo(x0), t357);
			let t359 = clt_r(t358, lo(x0));
			let t360: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t359[r]));
			let t361 = cat_w(lo(t358), t360);
			let t362: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((18768u64) as u64 as usize));
			let t363: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t354[r]));
			let t364: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t354[r]));
			let t365 = cat_w(t363, t364);
			let t366: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t361[r], t365[r]));
			let t367 = clt_r(t366, lo(t361));
			let t368 = adc_r(hi(t361), hi(t365), t367);
			let t369 = cat_w(lo(t366), t368);
			let t370: u64 = (0u64).wrapping_mul(8u64);
			let t371 = splat((t370) as u32);
			let t372 = splat(((t370) >> 32) as u32);
			let t373 = add_r(lo(t369), t371);
			let t374 = clt_r(t373, lo(t369));
			let t375 = adc_r(hi(t369), t372, t374);
			let t376 = cat_w(lo(t373), t375);
			let t377: [uint32x4_t; 8] = lo(t376);
			let t378: [uint32x4_t; 8] = hi(t376);
			let t379 = addrs(t377, t378, splat(u32::MAX));
			let mut t380 = [Z; 16];
			t380 = ldj_u64(|j| (t379[j] as *const u8) as *const u8);
			let t381: u64 = ((-1i64) as u64);
			let t382 = splat((t381) as u32);
			let t383 = splat(((t381) >> 32) as u32);
			let t384 = eq64_r(lo(t380), hi(t380), t382, t383);
			let t385 = mvn_r(t384);
			let t386 = and_r(t355, t385);
			let t387: u64 = 18768u64;
			let t388 = splat((t387) as u32);
			let t389 = add_r(lo(x0), t388);
			let t390 = clt_r(t389, lo(x0));
			let t391: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t390[r]));
			let t392 = cat_w(lo(t389), t391);
			let t393: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((18768u64) as u64 as usize));
			let t394: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t354[r]));
			let t395: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t354[r]));
			let t396 = cat_w(t394, t395);
			let t397: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t392[r], t396[r]));
			let t398 = clt_r(t397, lo(t392));
			let t399 = adc_r(hi(t392), hi(t396), t398);
			let t400 = cat_w(lo(t397), t399);
			let t401: u64 = (1u64).wrapping_mul(8u64);
			let t402 = splat((t401) as u32);
			let t403 = splat(((t401) >> 32) as u32);
			let t404 = add_r(lo(t400), t402);
			let t405 = clt_r(t404, lo(t400));
			let t406 = adc_r(hi(t400), t403, t405);
			let t407 = cat_w(lo(t404), t406);
			let t408: [uint32x4_t; 8] = lo(t407);
			let t409: [uint32x4_t; 8] = hi(t407);
			let t410 = addrs(t408, t409, splat(u32::MAX));
			let mut t411 = [Z; 16];
			t411 = ldj_u64(|j| (t410[j] as *const u8) as *const u8);
			let t412: u64 = ((0i64) as u64);
			let t413 = splat((t412) as u32);
			let t414 = splat(((t412) >> 32) as u32);
			let t415 = lt64s_r(t413, t414, lo(t411), hi(t411));
			let t416 = and_r(t386, t415);
			x23 = t416;
			let mut t417 = [Z; 8];
			let t418 = mvn_r(x23);
			if any(&x23) {
				let t419: u64 = 18768u64;
				let t420 = splat((t419) as u32);
				let t421 = add_r(lo(x0), t420);
				let t422 = clt_r(t421, lo(x0));
				let t423: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t422[r]));
				let t424 = cat_w(lo(t421), t423);
				let t425: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((18768u64) as u64 as usize));
				let t426: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t354[r]));
				let t427: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t354[r]));
				let t428 = cat_w(t426, t427);
				let t429: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t424[r], t428[r]));
				let t430 = clt_r(t429, lo(t424));
				let t431 = adc_r(hi(t424), hi(t428), t430);
				let t432 = cat_w(lo(t429), t431);
				let t433: u64 = (0u64).wrapping_mul(8u64);
				let t434 = splat((t433) as u32);
				let t435 = splat(((t433) >> 32) as u32);
				let t436 = add_r(lo(t432), t434);
				let t437 = clt_r(t436, lo(t432));
				let t438 = adc_r(hi(t432), t435, t437);
				let t439 = cat_w(lo(t436), t438);
				let t440: [uint32x4_t; 8] = lo(t439);
				let t441: [uint32x4_t; 8] = hi(t439);
				let t442 = addrs(t440, t441, x23);
				let mut t443 = [Z; 16];
				t443 = ldj_u64(|j| (t442[j] as *const u8) as *const u8);
				let t444 = b59_l_p(l, lid0, x23, t443);
				let t445: u64 = 18768u64;
				let t446 = splat((t445) as u32);
				let t447 = add_r(lo(x0), t446);
				let t448 = clt_r(t447, lo(x0));
				let t449: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t448[r]));
				let t450 = cat_w(lo(t447), t449);
				let t451: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((18768u64) as u64 as usize));
				let t452: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t354[r]));
				let t453: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t354[r]));
				let t454 = cat_w(t452, t453);
				let t455: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t450[r], t454[r]));
				let t456 = clt_r(t455, lo(t450));
				let t457 = adc_r(hi(t450), hi(t454), t456);
				let t458 = cat_w(lo(t455), t457);
				let t459: u64 = (1u64).wrapping_mul(8u64);
				let t460 = splat((t459) as u32);
				let t461 = splat(((t459) >> 32) as u32);
				let t462 = add_r(lo(t458), t460);
				let t463 = clt_r(t462, lo(t458));
				let t464 = adc_r(hi(t458), t461, t463);
				let t465 = cat_w(lo(t462), t464);
				let t466: [uint32x4_t; 8] = lo(t465);
				let t467: [uint32x4_t; 8] = hi(t465);
				let t468 = addrs(t466, t467, x23);
				let mut t469 = [Z; 16];
				t469 = ldj_u64(|j| (t468[j] as *const u8) as *const u8);
				let t470 = b59_l_p(l, lid0, x23, t469);
				let t471 = add_r(t444, t470);
				t417 = bsl_r(x23, t471, t417);
			}
			{
				t417 = bsl_r(t418, t18, t417);
			}
			let t472 = b58_lisr8_f(l, lid0, t417, x3, x4, arg8);
			let t473 = iota(0u32);
			let t474 = ld_u32((t472.as_ptr() as *const u8) as *const u8, t473, 8);
			x24_0 = t474;
			let t475 = ld_u32((t472.as_ptr() as *const u8).wrapping_add(4) as *const u8, t473, 8);
			x24_4 = t475;
			let t476: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x1) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), x23[r]));
			{
				let t477 = splat(x2);
				let t478 = add_r(t477, x7);
				let t479 = add_r(t478, x24_0);
				let t480: u64 = 18768u64;
				let t481 = splat((t480) as u32);
				let t482 = add_r(lo(x0), t481);
				let t483 = clt_r(t482, lo(x0));
				let t484: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t483[r]));
				let t485 = cat_w(lo(t482), t484);
				let t486: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((18768u64) as u64 as usize));
				let t487: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t354[r]));
				let t488: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t354[r]));
				let t489 = cat_w(t487, t488);
				let t490: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t485[r], t489[r]));
				let t491 = clt_r(t490, lo(t485));
				let t492 = adc_r(hi(t485), hi(t489), t491);
				let t493 = cat_w(lo(t490), t492);
				let t494: u64 = (0u64).wrapping_mul(8u64);
				let t495 = splat((t494) as u32);
				let t496 = splat(((t494) >> 32) as u32);
				let t497 = add_r(lo(t493), t495);
				let t498 = clt_r(t497, lo(t493));
				let t499 = adc_r(hi(t493), t496, t498);
				let t500 = cat_w(lo(t497), t499);
				let t501: [uint32x4_t; 8] = lo(t500);
				let t502: [uint32x4_t; 8] = hi(t500);
				let t503 = addrs(t501, t502, t476);
				let mut t504 = [Z; 16];
				t504 = ldj_u64(|j| (t503[j] as *const u8) as *const u8);
				let t505 = b60_sll_p(l, lid0, t476, x1, t479, t504);
				let t506: u64 = 18768u64;
				let t507 = splat((t506) as u32);
				let t508 = add_r(lo(x0), t507);
				let t509 = clt_r(t508, lo(x0));
				let t510: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t509[r]));
				let t511 = cat_w(lo(t508), t510);
				let t512: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((18768u64) as u64 as usize));
				let t513: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t354[r]));
				let t514: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t354[r]));
				let t515 = cat_w(t513, t514);
				let t516: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t511[r], t515[r]));
				let t517 = clt_r(t516, lo(t511));
				let t518 = adc_r(hi(t511), hi(t515), t517);
				let t519 = cat_w(lo(t516), t518);
				let t520: u64 = (1u64).wrapping_mul(8u64);
				let t521 = splat((t520) as u32);
				let t522 = splat(((t520) >> 32) as u32);
				let t523 = add_r(lo(t519), t521);
				let t524 = clt_r(t523, lo(t519));
				let t525 = adc_r(hi(t519), t522, t524);
				let t526 = cat_w(lo(t523), t525);
				let t527: [uint32x4_t; 8] = lo(t526);
				let t528: [uint32x4_t; 8] = hi(t526);
				let t529 = addrs(t527, t528, t476);
				let mut t530 = [Z; 16];
				t530 = ldj_u64(|j| (t529[j] as *const u8) as *const u8);
				let t531 = b60_sll_p(l, lid0, t476, x1, t505, t530);
			}
			let t532 = add_r(x7, x24_4);
			x7 = t532;
			x21 = (x21).wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	let t533 = splat(1u32);
	let t534 = ceq_r(x6, t533);
	x25 = t534;
	let mut t535 = [Z; 16];
	let t536 = mvn_r(x25);
	{
		let t537: u64 = 2384u64;
		let t538 = splat((t537) as u32);
		let t539 = add_r(lo(x0), t538);
		let t540 = clt_r(t539, lo(x0));
		let t541: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t540[r]));
		let t542 = cat_w(lo(t539), t541);
		let t543: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((2384u64) as u64 as usize));
		t535 = bsl_w(x25, t542, t535);
	}
	{
		let t544: u64 = 51536u64;
		let t545 = splat((t544) as u32);
		let t546 = add_r(lo(x0), t545);
		let t547 = clt_r(t546, lo(x0));
		let t548: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t547[r]));
		let t549 = cat_w(lo(t546), t548);
		let t550: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((51536u64) as u64 as usize));
		t535 = bsl_w(t536, t549, t535);
	}
	x26 = t535;
	let t551: [uint32x4_t; 8] = lo(x26);
	let t552: [uint32x4_t; 8] = hi(x26);
	let t553 = addrs(t551, t552, splat(u32::MAX));
	let mut t554 = [Z; 8];
	let t555 = mvn_r(x25);
	{
		let t556 = splat(4096u32);
		t554 = bsl_r(x25, t556, t554);
	}
	{
		let t557 = splat(8192u32);
		t554 = bsl_r(t555, t557, t554);
	}
	x27 = t554;
	x28 = t18;
	x29 = x3;
	let mut t558 = live;
	loop {
		let t559 = bits(&t558);
		if t559.count_ones() <= 2 {
			let mut t560 = t559;
			while t560 != 0 {
				let j = t560.trailing_zeros() as usize;
				t560 &= t560 - 1;
				let t561 = words16(x26);
				let mut x26_j: *const u8 = (((t561[32 + j] as u64) << 32 | t561[j] as u64) as usize as *const u8);
				let t562 = words8(x27);
				let mut x27_j: u32 = t562[j];
				let t563 = words8(x28);
				let mut x28_j: u32 = t563[j];
				let mut x29_j: u32 = (x29).wrapping_add(j as u32);
				loop {
					if !(((x29_j) < (x27_j))) { break; }
					let t564: u32;
					if (((x26_j.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t564 = 1u32;
					} else {
						t564 = 0u32;
					}
					x28_j = (x28_j).wrapping_add(t564);
					x29_j = (x29_j).wrapping_add(x4);
				}
				let mut t565 = words8(x28);
				t565[j] = x28_j as u32;
				x28 = regs8(t565);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t566 = iota(x29);
		let t567 = clt_r(t566, x27);
		t558 = and_r(t558, t567);
		if !(any(&t558)) { break; }
		let t568: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t566[r]));
		let t569: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t566[r]));
		let t570 = cat_w(t568, t569);
		let t571: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x26[r], t570[r]));
		let t572 = clt_r(t571, lo(x26));
		let t573 = adc_r(hi(x26), hi(t570), t572);
		let t574 = cat_w(lo(t571), t573);
		let t575: [uint32x4_t; 8] = lo(t574);
		let t576: [uint32x4_t; 8] = hi(t574);
		let t577 = addrs(t575, t576, t558);
		let mut t578 = [Z; 8];
		t578 = ldj_u32(|j| (t577[j] as *const u8) as *const u8);
		let t579 = cne_r(t578, t18);
		let mut t580 = [Z; 8];
		let t581 = and_r(t558, t579);
		let t582 = bic_r(t558, t579);
		{
			t580 = bsl_r(t581, t533, t580);
		}
		{
			t580 = bsl_r(t582, t18, t580);
		}
		let t583 = add_r(x28, t580);
		x28 = bsl_r(t558, t583, x28);
		let t584 = and_r(t558, live);
		x29 = x29.wrapping_add(x4);
	}
	let t585 = b63_lisr8_f(l, lid0, x28, x3, x4, arg8);
	let t586 = splat(t585);
	x28 = t586;
	let t587 = ceq_r(t17, t18);
	let t588: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x1) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t587[r]));
	{
		let t589 = splat(x2);
		let t590 = add_r(t589, x7);
		let t591 = b60_slal1_p(l, lid0, t588, x1, t590, core::ptr::null::<u8>(), x28);
		x30 = t591;
		let t592 = and_r(x25, t588);
		if any(&t592) {
			let t593: u64 = 24u64;
			let t594 = splat((t593) as u32);
			let t595 = add_r(lo(x0), t594);
			let t596 = clt_r(t595, lo(x0));
			let t597: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t596[r]));
			let t598 = cat_w(lo(t595), t597);
			let t599: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((24u64) as u64 as usize));
			let mut t600 = [Z; 16];
			t600 = ldj_u64(|j| (t599[j] as *const u8) as *const u8);
			let t601 = b57_l_p(l, lid0, t588, t600);
			let t602 = b62_sll_p(l, lid0, t588, x1, x30, t601);
		}
	}
	let t603 = b65_al1_f(l, lid0, core::ptr::null::<u8>(), x28);
	let mut t604 = [Z; 8];
	let t605 = mvn_r(x25);
	if any(&x25) {
		let t606: u64 = 24u64;
		let t607 = splat((t606) as u32);
		let t608 = add_r(lo(x0), t607);
		let t609 = clt_r(t608, lo(x0));
		let t610: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t609[r]));
		let t611 = cat_w(lo(t608), t610);
		let t612: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((24u64) as u64 as usize));
		let mut t613 = [Z; 16];
		t613 = ldj_u64(|j| (t612[j] as *const u8) as *const u8);
		let t614 = b57_l_p(l, lid0, x25, t613);
		let t615: [uint32x4_t; 8];
		let t616 = bits(&x25);
		if t616.count_ones() <= 2 {
			let t617 = words16(t614);
			let mut t618 = [0u32; 32];
			let mut t619 = t616;
			while t619 != 0 {
				let j = t619.trailing_zeros() as usize;
				t619 &= t619 - 1;
				let t620 = b55_s_f(l, lid0, ((t617[32 + j] as u64) << 32 | t617[j] as u64));
				t618[j] = t620;
			}
			t615 = regs8(t618);
		} else {
			let t621 = b55_l_p(l, lid0, x25, t614);
			let t622 = splat(t621);
			t615 = t622;
		}
		t604 = bsl_r(x25, t615, t604);
	}
	{
		t604 = bsl_r(t605, t18, t604);
	}
	let t623 = add_r(t603, t604);
	let t624 = add_r(x7, t623);
	x7 = t624;
	let t625 = b66_llsslisr8_f(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg8);
	res = t625;
	return res;
}

/// `claim`.
#[inline(always)]
unsafe fn b27_r5sls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 8] {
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
		let t9 = add_r(x6, x2);
		let t10 = clt_r(t9, x6);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t10[r]));
		let t12 = cat_w(lo(t9), t11);
		let t13 = b67_r5sl_p(l, lid0, t1, arg5, x1, t12);
		let t14 = mvn_r(t13);
		let t15 = and_r(t1, t14);
		{
			let t16 = splat(4294967295u32);
			res = bsl_r(t15, t16, res);
			live = bic_r(live, t15);
		}
		let t17 = and_r(t1, live);
		if any(&t17) {
			let t18 = add_r(x6, x2);
			let t19 = b68_sll_p(l, lid0, t17, x4, x5, t18);
			x7 = t19;
			let t20 = ceq_r(x7, x5);
			let t21 = and_r(t17, t20);
			{
				res = bsl_r(t21, x6, res);
				live = bic_r(live, t21);
			}
			let t22 = and_r(t17, live);
			if any(&t22) {
				x5 = x7;
			}
		}
		let t23 = and_r(t1, live);
		t1 = and_r(t1, live);
	}
	res
}

/// `claim`.
#[inline(always)]
unsafe fn b27_r5sls_f(l: &Launch, lid0: u32, arg5: *const u8, x1: u32, x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 8] {
	let mut x4: *const u8 = core::ptr::null();
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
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
		let t9 = add_r(x6, x2);
		let t10 = clt_r(t9, x6);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t10[r]));
		let t12 = cat_w(lo(t9), t11);
		let t13 = b67_r5sl_p(l, lid0, t1, arg5, x1, t12);
		let t14 = mvn_r(t13);
		let t15 = and_r(t1, t14);
		{
			let t16 = splat(4294967295u32);
			res = bsl_r(t15, t16, res);
			live = bic_r(live, t15);
		}
		let t17 = and_r(t1, live);
		if any(&t17) {
			let t18 = add_r(x6, x2);
			let t19 = b68_sll_p(l, lid0, t17, x4, x5, t18);
			x7 = t19;
			let t20 = ceq_r(x7, x5);
			let t21 = and_r(t17, t20);
			{
				res = bsl_r(t21, x6, res);
				live = bic_r(live, t21);
			}
			let t22 = and_r(t17, live);
			if any(&t22) {
				x5 = x7;
			}
		}
		let t23 = and_r(t1, live);
		t1 = and_r(t1, live);
	}
	res
}

/// `span_set`.
#[inline(always)]
unsafe fn b28_slsls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8], x4: u32) {
	let mut x5 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!((x4).wrapping_sub(1u32)));
	let t1 = and_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	x5 = t2;
	let t3 = [Z; 8];
	let t4 = ceq_r(x3, t3);
	let mut t5 = [Z; 8];
	let t6 = and_r(live, t4);
	let t7 = bic_r(live, t4);
	{
		let t8 = splat(((0i32) as u32));
		t5 = bsl_r(t6, t8, t5);
	}
	{
		let t9: u64 = ((((x2) as i64)) as u64);
		let t10 = splat((t9) as u32);
		let t11 = splat(((t9) >> 32) as u32);
		let t12 = clt_r(t10, lo(x5));
		let t13 = sub_r(t10, lo(x5));
		let t14 = sbc_r(t11, hi(x5), t12);
		let t15 = cat_w(t13, t14);
		let t16: u64 = ((((x4) as i64)) as u64);
		let t17 = splat((t16) as u32);
		let t18 = splat(((t16) >> 32) as u32);
		let (mut t19xl, mut t19xh, mut t19yl, mut t19yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t19xl.as_mut_ptr().add(0), t15[0]); vst1q_u32(t19xh.as_mut_ptr().add(0), t15[8]); vst1q_u32(t19yl.as_mut_ptr().add(0), t17[0]); vst1q_u32(t19yh.as_mut_ptr().add(0), t18[0]);
		vst1q_u32(t19xl.as_mut_ptr().add(4), t15[1]); vst1q_u32(t19xh.as_mut_ptr().add(4), t15[9]); vst1q_u32(t19yl.as_mut_ptr().add(4), t17[1]); vst1q_u32(t19yh.as_mut_ptr().add(4), t18[1]);
		vst1q_u32(t19xl.as_mut_ptr().add(8), t15[2]); vst1q_u32(t19xh.as_mut_ptr().add(8), t15[10]); vst1q_u32(t19yl.as_mut_ptr().add(8), t17[2]); vst1q_u32(t19yh.as_mut_ptr().add(8), t18[2]);
		vst1q_u32(t19xl.as_mut_ptr().add(12), t15[3]); vst1q_u32(t19xh.as_mut_ptr().add(12), t15[11]); vst1q_u32(t19yl.as_mut_ptr().add(12), t17[3]); vst1q_u32(t19yh.as_mut_ptr().add(12), t18[3]);
		vst1q_u32(t19xl.as_mut_ptr().add(16), t15[4]); vst1q_u32(t19xh.as_mut_ptr().add(16), t15[12]); vst1q_u32(t19yl.as_mut_ptr().add(16), t17[4]); vst1q_u32(t19yh.as_mut_ptr().add(16), t18[4]);
		vst1q_u32(t19xl.as_mut_ptr().add(20), t15[5]); vst1q_u32(t19xh.as_mut_ptr().add(20), t15[13]); vst1q_u32(t19yl.as_mut_ptr().add(20), t17[5]); vst1q_u32(t19yh.as_mut_ptr().add(20), t18[5]);
		vst1q_u32(t19xl.as_mut_ptr().add(24), t15[6]); vst1q_u32(t19xh.as_mut_ptr().add(24), t15[14]); vst1q_u32(t19yl.as_mut_ptr().add(24), t17[6]); vst1q_u32(t19yh.as_mut_ptr().add(24), t18[6]);
		vst1q_u32(t19xl.as_mut_ptr().add(28), t15[7]); vst1q_u32(t19xh.as_mut_ptr().add(28), t15[15]); vst1q_u32(t19yl.as_mut_ptr().add(28), t17[7]); vst1q_u32(t19yh.as_mut_ptr().add(28), t18[7]);
		for j in 0..32 { let q = (((t19xh[j] as u64) << 32 | t19xl[j] as u64) as i64).checked_div(((t19yh[j] as u64) << 32 | t19yl[j] as u64) as i64).unwrap_or(0) as u64; t19xl[j] = q as u32; t19xh[j] = (q >> 32) as u32; }
		let t20: [uint32x4_t; 8] = [vld1q_u32(t19xl.as_ptr().add(0)), vld1q_u32(t19xl.as_ptr().add(4)), vld1q_u32(t19xl.as_ptr().add(8)), vld1q_u32(t19xl.as_ptr().add(12)), vld1q_u32(t19xl.as_ptr().add(16)), vld1q_u32(t19xl.as_ptr().add(20)), vld1q_u32(t19xl.as_ptr().add(24)), vld1q_u32(t19xl.as_ptr().add(28))];
		let t21: [uint32x4_t; 8] = [vld1q_u32(t19xh.as_ptr().add(0)), vld1q_u32(t19xh.as_ptr().add(4)), vld1q_u32(t19xh.as_ptr().add(8)), vld1q_u32(t19xh.as_ptr().add(12)), vld1q_u32(t19xh.as_ptr().add(16)), vld1q_u32(t19xh.as_ptr().add(20)), vld1q_u32(t19xh.as_ptr().add(24)), vld1q_u32(t19xh.as_ptr().add(28))];
		let t22 = cat_w(t20, t21);
		let t23: [uint32x4_t; 8] = lo(t22);
		t5 = bsl_r(t7, t23, t5);
	}
	let t24 = words8(x1);
	stj_u32(live, t5, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(4u32);
	let t26 = add_r(x1, t25);
	let t27 = words8(t26);
	stj_u32(live, x3, |j| (x0 as *mut u8).add(t27[j] as usize * 1));
}

/// `span_set`.
#[inline(always)]
unsafe fn b28_slsls_f(l: &Launch, lid0: u32, x0: *const u8, x1: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8], x4: u32) {
	let mut x5 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = splat(!((x4).wrapping_sub(1u32)));
	let t1 = and_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	x5 = t2;
	let t3 = [Z; 8];
	let t4 = ceq_r(x3, t3);
	let mut t5 = [Z; 8];
	let t6 = mvn_r(t4);
	{
		let t7 = splat(((0i32) as u32));
		t5 = bsl_r(t4, t7, t5);
	}
	{
		let t8: u64 = ((((x2) as i64)) as u64);
		let t9 = splat((t8) as u32);
		let t10 = splat(((t8) >> 32) as u32);
		let t11 = clt_r(t9, lo(x5));
		let t12 = sub_r(t9, lo(x5));
		let t13 = sbc_r(t10, hi(x5), t11);
		let t14 = cat_w(t12, t13);
		let t15: u64 = ((((x4) as i64)) as u64);
		let t16 = splat((t15) as u32);
		let t17 = splat(((t15) >> 32) as u32);
		let (mut t18xl, mut t18xh, mut t18yl, mut t18yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t18xl.as_mut_ptr().add(0), t14[0]); vst1q_u32(t18xh.as_mut_ptr().add(0), t14[8]); vst1q_u32(t18yl.as_mut_ptr().add(0), t16[0]); vst1q_u32(t18yh.as_mut_ptr().add(0), t17[0]);
		vst1q_u32(t18xl.as_mut_ptr().add(4), t14[1]); vst1q_u32(t18xh.as_mut_ptr().add(4), t14[9]); vst1q_u32(t18yl.as_mut_ptr().add(4), t16[1]); vst1q_u32(t18yh.as_mut_ptr().add(4), t17[1]);
		vst1q_u32(t18xl.as_mut_ptr().add(8), t14[2]); vst1q_u32(t18xh.as_mut_ptr().add(8), t14[10]); vst1q_u32(t18yl.as_mut_ptr().add(8), t16[2]); vst1q_u32(t18yh.as_mut_ptr().add(8), t17[2]);
		vst1q_u32(t18xl.as_mut_ptr().add(12), t14[3]); vst1q_u32(t18xh.as_mut_ptr().add(12), t14[11]); vst1q_u32(t18yl.as_mut_ptr().add(12), t16[3]); vst1q_u32(t18yh.as_mut_ptr().add(12), t17[3]);
		vst1q_u32(t18xl.as_mut_ptr().add(16), t14[4]); vst1q_u32(t18xh.as_mut_ptr().add(16), t14[12]); vst1q_u32(t18yl.as_mut_ptr().add(16), t16[4]); vst1q_u32(t18yh.as_mut_ptr().add(16), t17[4]);
		vst1q_u32(t18xl.as_mut_ptr().add(20), t14[5]); vst1q_u32(t18xh.as_mut_ptr().add(20), t14[13]); vst1q_u32(t18yl.as_mut_ptr().add(20), t16[5]); vst1q_u32(t18yh.as_mut_ptr().add(20), t17[5]);
		vst1q_u32(t18xl.as_mut_ptr().add(24), t14[6]); vst1q_u32(t18xh.as_mut_ptr().add(24), t14[14]); vst1q_u32(t18yl.as_mut_ptr().add(24), t16[6]); vst1q_u32(t18yh.as_mut_ptr().add(24), t17[6]);
		vst1q_u32(t18xl.as_mut_ptr().add(28), t14[7]); vst1q_u32(t18xh.as_mut_ptr().add(28), t14[15]); vst1q_u32(t18yl.as_mut_ptr().add(28), t16[7]); vst1q_u32(t18yh.as_mut_ptr().add(28), t17[7]);
		for j in 0..32 { let q = (((t18xh[j] as u64) << 32 | t18xl[j] as u64) as i64).checked_div(((t18yh[j] as u64) << 32 | t18yl[j] as u64) as i64).unwrap_or(0) as u64; t18xl[j] = q as u32; t18xh[j] = (q >> 32) as u32; }
		let t19: [uint32x4_t; 8] = [vld1q_u32(t18xl.as_ptr().add(0)), vld1q_u32(t18xl.as_ptr().add(4)), vld1q_u32(t18xl.as_ptr().add(8)), vld1q_u32(t18xl.as_ptr().add(12)), vld1q_u32(t18xl.as_ptr().add(16)), vld1q_u32(t18xl.as_ptr().add(20)), vld1q_u32(t18xl.as_ptr().add(24)), vld1q_u32(t18xl.as_ptr().add(28))];
		let t20: [uint32x4_t; 8] = [vld1q_u32(t18xh.as_ptr().add(0)), vld1q_u32(t18xh.as_ptr().add(4)), vld1q_u32(t18xh.as_ptr().add(8)), vld1q_u32(t18xh.as_ptr().add(12)), vld1q_u32(t18xh.as_ptr().add(16)), vld1q_u32(t18xh.as_ptr().add(20)), vld1q_u32(t18xh.as_ptr().add(24)), vld1q_u32(t18xh.as_ptr().add(28))];
		let t21 = cat_w(t19, t20);
		let t22: [uint32x4_t; 8] = lo(t21);
		t5 = bsl_r(t6, t22, t5);
	}
	let t23 = words8(x1);
	stjf_u32(t5, |j| (x0 as *mut u8).add(t23[j] as usize * 1));
	let t24 = splat(4u32);
	let t25 = add_r(x1, t24);
	let t26 = words8(t25);
	stjf_u32(x3, |j| (x0 as *mut u8).add(t26[j] as usize * 1));
}

/// `rel_start`.
#[inline(always)]
unsafe fn b29_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_start`.
#[inline(always)]
unsafe fn b29_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_start`.
#[inline(always)]
unsafe fn b29_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u64 = 8u64;
	let t1 = splat((t0) as u32);
	let t2 = add_r(lo(x0), t1);
	let t3 = clt_r(t2, lo(x0));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t3[r]));
	let t5 = cat_w(lo(t2), t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7: [uint32x4_t; 8] = hi(t5);
	let t8 = addrs(t6, t7, live);
	let mut t9 = [Z; 8];
	t9 = ldj_u32(|j| (t8[j] as *const u8) as *const u8);
	res = t9;
	return res;
}

/// `rel_start`.
#[inline(always)]
unsafe fn b29_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0: u64 = 8u64;
	let t1 = splat((t0) as u32);
	let t2 = add_r(lo(x0), t1);
	let t3 = clt_r(t2, lo(x0));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t3[r]));
	let t5 = cat_w(lo(t2), t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7: [uint32x4_t; 8] = hi(t5);
	let t8 = addrs(t6, t7, splat(u32::MAX));
	let mut t9 = [Z; 8];
	t9 = ldj_u32(|j| (t8[j] as *const u8) as *const u8);
	res = t9;
	return res;
}

/// `rel_end`.
#[inline(always)]
unsafe fn b30_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = b29_s_p(l, lid0, live, x0);
	let t1 = b69_ss_p(l, lid0, live, x0, 0u64);
	res = (t0).wrapping_add(t1);
	return res;
}

/// `rel_end`.
#[inline(always)]
unsafe fn b30_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b29_s_f(l, lid0, x0);
	let t1 = b69_ss_f(l, lid0, x0, 0u64);
	res = (t0).wrapping_add(t1);
	return res;
}

/// `rel_end`.
#[inline(always)]
unsafe fn b30_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b29_l_p(l, lid0, live, x0);
	let t1 = b69_ls_p(l, lid0, live, x0, 0u64);
	let t2 = add_r(t0, t1);
	res = t2;
	return res;
}

/// `rel_end`.
#[inline(always)]
unsafe fn b30_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = b29_l_f(l, lid0, x0);
	let t1 = b69_ls_f(l, lid0, x0, 0u64);
	let t2 = add_r(t0, t1);
	res = t2;
	return res;
}

/// `delta_work`.
#[inline(always)]
unsafe fn b31_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> *const u8 {
	let mut x1: u64 = 0;
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x1 = (x0 as *const u64).read_unaligned();
	x2 = x0.wrapping_add(8u64 as usize).wrapping_add(((x1).wrapping_sub(1u64)).wrapping_mul(32u64) as usize);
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

/// `delta_work`.
#[inline(always)]
unsafe fn b31_s_f(l: &Launch, lid0: u32, x0: *const u8) -> *const u8 {
	let mut x1: u64 = 0;
	let mut x2: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	x1 = (x0 as *const u64).read_unaligned();
	x2 = x0.wrapping_add(8u64 as usize).wrapping_add(((x1).wrapping_sub(1u64)).wrapping_mul(32u64) as usize);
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

/// `delta_work`.
#[inline(always)]
unsafe fn b31_r0_f(l: &Launch, lid0: u32, arg0: *const u8) -> *const u8 {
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

/// `sk_decode_in`.
#[inline]
unsafe fn b32_lslls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: *const u8, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: bool) -> [uint32x4_t; 8] {
	let mut x5 = [[0u8; 24]; 32];
	let mut x16 = [[0u8; 24]; 32];
	let mut x6 = [Z; 8];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9 = [Z; 16];
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12 = [Z; 16];
	let mut x13: u64 = 0;
	let mut x14 = [Z; 16];
	let mut x15 = [Z; 16];
	let mut x17: u64 = 0;
	let mut x18 = [Z; 16];
	let mut x19: u64 = 0;
	let mut x20 = [Z; 16];
	let mut x21 = [Z; 16];
	let mut x22: u64 = 0;
	let mut x23 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
	let t1 = splat64(((x1) as usize as u64));
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u64(live, t1, |j| ((x5.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 24));
	let t4 = words8(t2);
	stj_u32(live, x2, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t4[j] as usize * 24));
	let t5 = words8(t2);
	stj_u32(live, x3, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t5[j] as usize * 24));
	let t6 = splat(if ((1i32) != 0) { 1 } else { 0 });
	let t7 = words8(t2);
	stj_u8(live, t6, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t7[j] as usize * 24));
	let t8 = b70_ai24_p(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
	let t9 = splat(1u32);
	let t10 = cne_r(t8, t9);
	let t11 = and_r(t10, live);
	if any(&t11) {
		let t12 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = t12;
		return res;
	}
	let t13 = b70_ai24_p(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
	x6 = t13;
	b19_l_p(l, lid0, live, x0);
	let t14 = b71_ai24_p(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
	let t15 = words16(x0);
	let t16 = words16(t14);
	let t17 = words8(live);
	for j in 0..32 { if t17[j] != 0 { ((((t15[32 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t16[32 + j] as u64) << 32 | t16[j] as u64)); } }
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (256u32))) { break; }
		let t18 = b70_ai24_p(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
		let t19: u64 = 80u64;
		let t20 = splat((t19) as u32);
		let t21 = add_r(lo(x0), t20);
		let t22 = clt_r(t21, lo(x0));
		let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t22[r]));
		let t24 = cat_w(lo(t21), t23);
		let t25: u64 = ((x7) as u64);
		let t26 = splat((t25) as u32);
		let t27 = splat(((t25) >> 32) as u32);
		let t28 = add_r(lo(t24), t26);
		let t29 = clt_r(t28, lo(t24));
		let t30 = adc_r(hi(t24), t27, t29);
		let t31 = cat_w(lo(t28), t30);
		let t32 = words16(t31);
		let t33 = words8(t18);
		let t34 = words8(live);
		for j in 0..32 { if t34[j] != 0 { ((((t32[32 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(((t33[j]) as u8)); } }
		let t35 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x8) < (256u32))) { break; }
		let t36 = b71_ai24_p(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
		let t37 = b72_l_p(l, lid0, live, t36);
		let t38: [uint32x4_t; 8] = lo(t37);
		let t39: u64 = 336u64;
		let t40 = splat((t39) as u32);
		let t41 = add_r(lo(x0), t40);
		let t42 = clt_r(t41, lo(x0));
		let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t42[r]));
		let t44 = cat_w(lo(t41), t43);
		let t45: u64 = (((x8) as u64)).wrapping_mul(4u64);
		let t46 = splat((t45) as u32);
		let t47 = splat(((t45) >> 32) as u32);
		let t48 = add_r(lo(t44), t46);
		let t49 = clt_r(t48, lo(t44));
		let t50 = adc_r(hi(t44), t47, t49);
		let t51 = cat_w(lo(t48), t50);
		let t52 = words16(t51);
		let t53 = words8(t38);
		let t54 = words8(live);
		for j in 0..32 { if t54[j] != 0 { ((((t52[32 + j] as u64) << 32 | t52[j] as u64) as usize as *const u8) as *mut i32).write_unaligned((t53[j] as i32)); } }
		let t55 = x8;
		x8 = (x8).wrapping_add(1u32);
	}
	let t56 = b71_ai24_p(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
	x9 = t56;
	let t57 = ix_on(live, t2);
	let t58 = ld_u8(((x5.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t57, 24);
	let t59: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t58[r]));
	let t60 = and_r(t59, live);
	if any(&t60) {
		let t61 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = t61;
		return res;
	}
	let t62 = [Z; 8];
	let t63 = ceq_r(x6, t62);
	let t64 = and_r(t63, live);
	if any(&t64) {
		let t65: u64 = 64u64;
		let t66 = splat((t65) as u32);
		let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t66[r], Z, x9[r], x9[(r + 8)]));
		let t68 = and_r(t67, live);
		if any(&t68) {
			let t69 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = t69;
			return res;
		}
		x10 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t70: u64 = ((x10) as u64);
			let t71 = splat((t70) as u32);
			let t72 = splat(((t70) >> 32) as u32);
			let t73 = lt64_r(t71, t72, lo(x9), hi(x9));
			let t74 = and_r(t73, live);
			if !(any(&t74)) { break; }
			let t75 = b71_ai24_p(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
			let t76 = b72_l_p(l, lid0, live, t75);
			let t77: u64 = 1360u64;
			let t78 = splat((t77) as u32);
			let t79 = add_r(lo(x0), t78);
			let t80 = clt_r(t79, lo(x0));
			let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t80[r]));
			let t82 = cat_w(lo(t79), t81);
			let t83: u64 = (((x10) as u64)).wrapping_mul(16u64);
			let t84 = splat((t83) as u32);
			let t85 = splat(((t83) >> 32) as u32);
			let t86 = add_r(lo(t82), t84);
			let t87 = clt_r(t86, lo(t82));
			let t88 = adc_r(hi(t82), t85, t87);
			let t89 = cat_w(lo(t86), t88);
			let t90: u64 = (0u64).wrapping_mul(8u64);
			let t91 = splat((t90) as u32);
			let t92 = splat(((t90) >> 32) as u32);
			let t93 = add_r(lo(t89), t91);
			let t94 = clt_r(t93, lo(t89));
			let t95 = adc_r(hi(t89), t92, t94);
			let t96 = cat_w(lo(t93), t95);
			let t97 = words16(t96);
			let t98 = words16(t76);
			let t99 = words8(live);
			for j in 0..32 { if t99[j] != 0 { ((((t97[32 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t98[32 + j] as u64) << 32 | t98[j] as u64) as i64)); } }
			let t100 = b71_ai24_p(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
			let t101: u64 = 1360u64;
			let t102 = splat((t101) as u32);
			let t103 = add_r(lo(x0), t102);
			let t104 = clt_r(t103, lo(x0));
			let t105: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t104[r]));
			let t106 = cat_w(lo(t103), t105);
			let t107: u64 = (((x10) as u64)).wrapping_mul(16u64);
			let t108 = splat((t107) as u32);
			let t109 = splat(((t107) >> 32) as u32);
			let t110 = add_r(lo(t106), t108);
			let t111 = clt_r(t110, lo(t106));
			let t112 = adc_r(hi(t106), t109, t111);
			let t113 = cat_w(lo(t110), t112);
			let t114: u64 = (1u64).wrapping_mul(8u64);
			let t115 = splat((t114) as u32);
			let t116 = splat(((t114) >> 32) as u32);
			let t117 = add_r(lo(t113), t115);
			let t118 = clt_r(t117, lo(t113));
			let t119 = adc_r(hi(t113), t116, t118);
			let t120 = cat_w(lo(t117), t119);
			let t121 = words16(t120);
			let t122 = words16(t100);
			let t123 = words8(live);
			for j in 0..32 { if t123[j] != 0 { ((((t121[32 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t122[32 + j] as u64) << 32 | t122[j] as u64) as i64)); } }
			let t124: u64 = 16u64;
			let t125 = splat((t124) as u32);
			let t126 = add_r(lo(x0), t125);
			let t127 = clt_r(t126, lo(x0));
			let t128: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t127[r]));
			let t129 = cat_w(lo(t126), t128);
			let t130 = words16(t129);
			let t131 = words8(live);
			for j in 0..32 { if t131[j] != 0 { ((((t130[32 + j] as u64) << 32 | t130[j] as u64) as usize as *const u8) as *mut u64).write_unaligned((((x10).wrapping_add(1u32)) as u64)); } }
			let t132 = x10;
			x10 = (x10).wrapping_add(1u32);
		}
	} else {
		let t133 = ceq_r(x6, t9);
		let t134 = and_r(t133, live);
		if any(&t134) {
			let t135 = b71_ai24_p(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
			let t136 = b72_l_p(l, lid0, live, t135);
			let t137: u64 = 24u64;
			let t138 = splat((t137) as u32);
			let t139 = add_r(lo(x0), t138);
			let t140 = clt_r(t139, lo(x0));
			let t141: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t140[r]));
			let t142 = cat_w(lo(t139), t141);
			let t143 = words16(t142);
			let t144 = words16(t136);
			let t145 = words8(live);
			for j in 0..32 { if t145[j] != 0 { ((((t143[32 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t144[32 + j] as u64) << 32 | t144[j] as u64) as i64)); } }
			if !(x4) {
				x11 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x11) < (4096u32))) { break; }
					let t146: u64 = 2384u64;
					let t147 = splat((t146) as u32);
					let t148 = add_r(lo(x0), t147);
					let t149 = clt_r(t148, lo(x0));
					let t150: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t149[r]));
					let t151 = cat_w(lo(t148), t150);
					let t152: u64 = (((x11) as u64)).wrapping_mul(4u64);
					let t153 = splat((t152) as u32);
					let t154 = splat(((t152) >> 32) as u32);
					let t155 = add_r(lo(t151), t153);
					let t156 = clt_r(t155, lo(t151));
					let t157 = adc_r(hi(t151), t154, t156);
					let t158 = cat_w(lo(t155), t157);
					let t159 = words16(t158);
					let t160 = words8(live);
					for j in 0..32 { if t160[j] != 0 { ((((t159[32 + j] as u64) << 32 | t159[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(0u32); } }
					let t161 = x11;
					x11 = (x11).wrapping_add(1u32);
				}
			}
			let t162: u64 = 40u64;
			let t163 = splat((t162) as u32);
			let t164 = add_r(lo(x0), t163);
			let t165 = clt_r(t164, lo(x0));
			let t166: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t165[r]));
			let t167 = cat_w(lo(t164), t166);
			let t168 = words16(t167);
			let t169 = words8(live);
			for j in 0..32 { if t169[j] != 0 { ((((t168[32 + j] as u64) << 32 | t168[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
			let t170: u64 = 32u64;
			let t171 = splat((t170) as u32);
			let t172 = add_r(lo(x0), t171);
			let t173 = clt_r(t172, lo(x0));
			let t174: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t173[r]));
			let t175 = cat_w(lo(t172), t174);
			let t176 = words16(t175);
			let t177 = words8(live);
			for j in 0..32 { if t177[j] != 0 { ((((t176[32 + j] as u64) << 32 | t176[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
			let t178 = splat64(0u64);
			x12 = t178;
			x13 = 0u64;
			let mut t179 = live;
			loop {
				// Lanes part: each its own rounds.
				let t180: u64 = x13;
				let t181 = splat((t180) as u32);
				let t182 = splat(((t180) >> 32) as u32);
				let t183 = lt64_r(t181, t182, lo(x9), hi(x9));
				t179 = and_r(t179, t183);
				if !(any(&t179)) { break; }
				let t184 = b71_ai24_p(l, lid0, t179, (x5.as_mut_ptr() as *const u8), 0u32);
				x14 = t184;
				let t185: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x12[r], x14[r]));
				let t186 = clt_r(t185, lo(x12));
				let t187 = adc_r(hi(x12), hi(x14), t186);
				let t188 = cat_w(lo(t185), t187);
				x12 = t188;
				let t189: u64 = 0u64;
				let t190 = splat((t189) as u32);
				let t191: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x14[r], x14[(r + 8)], t190[r], Z));
				let t192: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x13) > (0u64)) { u32::MAX } else { 0 }), t191[r]));
				let t193: u64 = 4096u64;
				let t194 = splat((t193) as u32);
				let t195: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x12[r], x12[(r + 8)], t194[r], Z));
				let t196 = mvn_r(t195);
				let t197 = orr_r(t192, t196);
				let t198 = and_r(t197, t179);
				if any(&t198) {
					let t199 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					res = bsl_r(t179, t199, res);
					live = bic_r(live, t179);
				}
				let t200 = and_r(t179, live);
				if any(&t200) {
					let t201 = b71_ai24_p(l, lid0, t179, (x5.as_mut_ptr() as *const u8), 0u32);
					x15 = t201;
					let t202: [uint32x4_t; 8] = lo(x15);
					let t203: u64 = 2384u64;
					let t204 = splat((t203) as u32);
					let t205 = add_r(lo(x0), t204);
					let t206 = clt_r(t205, lo(x0));
					let t207: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t206[r]));
					let t208 = cat_w(lo(t205), t207);
					let t209: u64 = 4u64;
					let t210 = splat((t209) as u32);
					let t211 = mulhi_r(lo(x12), t210);
					let t212 = mul_r(lo(x12), t210);
					let t213 = mla_r(t211, t210, hi(x12));
					let t214 = cat_w(t212, t213);
					let t215: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t208[r], t214[r]));
					let t216 = clt_r(t215, lo(t208));
					let t217 = adc_r(hi(t208), hi(t214), t216);
					let t218 = cat_w(lo(t215), t217);
					let t219 = words16(t218);
					let t220 = words8(t202);
					let t221 = words8(t179);
					for j in 0..32 { if t221[j] != 0 { ((((t219[32 + j] as u64) << 32 | t219[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t220[j]); } }
					let t222: u64 = 32u64;
					let t223 = splat((t222) as u32);
					let t224 = add_r(lo(x0), t223);
					let t225 = clt_r(t224, lo(x0));
					let t226: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t225[r]));
					let t227 = cat_w(lo(t224), t226);
					let t228: [uint32x4_t; 8] = lo(t227);
					let t229: [uint32x4_t; 8] = hi(t227);
					let t230 = addrs(t228, t229, t179);
					let mut t231 = [Z; 16];
					t231 = ldj_u64(|j| (t230[j] as *const u8) as *const u8);
					let t232 = t231;
					let t233: u64 = 1u64;
					let t234 = splat((t233) as u32);
					let t235 = add_r(lo(t231), t234);
					let t236 = clt_r(t235, lo(t231));
					let t237: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t231[(r + 8)], Z, t236[r]));
					let t238 = cat_w(lo(t235), t237);
					let t239 = words16(t227);
					let t240 = words16(t238);
					let t241 = words8(t179);
					for j in 0..32 { if t241[j] != 0 { ((((t239[32 + j] as u64) << 32 | t239[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t240[32 + j] as u64) << 32 | t240[j] as u64)); } }
					let t242: u64 = 40u64;
					let t243 = splat((t242) as u32);
					let t244 = add_r(lo(x0), t243);
					let t245 = clt_r(t244, lo(x0));
					let t246: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t245[r]));
					let t247 = cat_w(lo(t244), t246);
					let t248: [uint32x4_t; 8] = lo(t247);
					let t249: [uint32x4_t; 8] = hi(t247);
					let t250 = addrs(t248, t249, t179);
					let mut t251 = [Z; 16];
					t251 = ldj_u64(|j| (t250[j] as *const u8) as *const u8);
					let t252: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x15[r], x15[r]));
					let t253: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x15[r], x15[r]));
					let t254: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t252[r], x15[r], x15[(r + 8)]), x15[r], x15[(r + 8)]));
					let t255 = cat_w(t253, t254);
					let t256: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t251[r], t255[r]));
					let t257 = clt_r(t256, lo(t251));
					let t258 = adc_r(hi(t251), hi(t255), t257);
					let t259 = cat_w(lo(t256), t258);
					let t260 = words16(t247);
					let t261 = words16(t259);
					let t262 = words8(t179);
					for j in 0..32 { if t262[j] != 0 { ((((t260[32 + j] as u64) << 32 | t260[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t261[32 + j] as u64) << 32 | t261[j] as u64)); } }
				}
				let t263 = and_r(t179, live);
				let t264 = x13;
				x13 = (x13).wrapping_add(1u64);
				t179 = and_r(t179, live);
			}
			if any(&live) {
				let t265: u64 = 8u64;
				let t266 = splat((t265) as u32);
				let t267 = add_r(lo(x0), t266);
				let t268 = clt_r(t267, lo(x0));
				let t269: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t268[r]));
				let t270 = cat_w(lo(t267), t269);
				let t271 = words16(t270);
				let t272 = words8(live);
				for j in 0..32 { if t272[j] != 0 { ((((t271[32 + j] as u64) << 32 | t271[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(1u64); } }
				let t273: u64 = 16u64;
				let t274 = splat((t273) as u32);
				let t275 = add_r(lo(x0), t274);
				let t276 = clt_r(t275, lo(x0));
				let t277: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t276[r]));
				let t278 = cat_w(lo(t275), t277);
				let t279 = words16(t278);
				let t280 = words8(live);
				for j in 0..32 { if t280[j] != 0 { ((((t279[32 + j] as u64) << 32 | t279[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(18446744073709551615u64); } }
			}
		} else {
			let t281 = splat(2u32);
			let t282 = ceq_r(x6, t281);
			let t283 = and_r(t282, live);
			if any(&t283) {
				let t284 = words8(live);
				for j in 0..32 { if t284[j] != 0 { core::ptr::copy(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 24); } }
				x17 = 0u64;
				let mut t285 = live;
				loop {
					// Lanes part: each its own rounds.
					let t286: u64 = x17;
					let t287 = splat((t286) as u32);
					let t288 = splat(((t286) >> 32) as u32);
					let t289 = lt64_r(t287, t288, lo(x9), hi(x9));
					t285 = and_r(t285, t289);
					if !(any(&t285)) { break; }
					let t290 = b71_ai24_p(l, lid0, t285, (x5.as_mut_ptr() as *const u8), 0u32);
					x18 = t290;
					let t291 = b71_ai24_p(l, lid0, t285, (x5.as_mut_ptr() as *const u8), 0u32);
					let t292 = b43_l_p(l, lid0, t285, x18);
					let t293 = mvn_r(t292);
					let t294 = and_r(t293, t285);
					if any(&t294) {
						let t295 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						res = bsl_r(t285, t295, res);
						live = bic_r(live, t285);
					}
					let t296 = and_r(t285, live);
					let t297 = x17;
					x17 = (x17).wrapping_add(1u64);
					t285 = and_r(t285, live);
				}
				if any(&live) {
					let t298: u64 = 1024u64;
					let t299 = splat((t298) as u32);
					let t300: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t299[r], Z, x9[r], x9[(r + 8)]));
					let t301 = ix_on(live, t2);
					let t302 = ld_u8(((x5.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t301, 24);
					let t303: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t302[r]));
					let t304 = orr_r(t300, t303);
					let t305 = and_r(t304, live);
					if any(&t305) {
						let t306 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						res = bsl_r(live, t306, res);
						return res;
					}
					b44_l_p(l, lid0, live, x0);
					x19 = 0u64;
					loop {
						// Rounds of one condition: every lane goes on.
						let t307: u64 = x19;
						let t308 = splat((t307) as u32);
						let t309 = splat(((t307) >> 32) as u32);
						let t310 = lt64_r(t308, t309, lo(x9), hi(x9));
						let t311 = and_r(t310, live);
						if !(any(&t311)) { break; }
						let t312 = b71_ai24_p(l, lid0, live, (x16.as_mut_ptr() as *const u8), 0u32);
						x20 = t312;
						let t313 = b71_ai24_p(l, lid0, live, (x16.as_mut_ptr() as *const u8), 0u32);
						b45_lll_p(l, lid0, live, x0, x20, t313);
						let t314 = x19;
						x19 = (x19).wrapping_add(1u64);
					}
				}
			} else {
				let t315 = splat(3u32);
				let t316 = ceq_r(x6, t315);
				let t317 = and_r(t316, live);
				if any(&t317) {
					if !(x4) {
						b39_l_p(l, lid0, live, x0);
					}
					let t318 = splat64(0u64);
					x21 = t318;
					x22 = 0u64;
					let mut t319 = live;
					loop {
						// Lanes part: each its own rounds.
						let t320: u64 = x22;
						let t321 = splat((t320) as u32);
						let t322 = splat(((t320) >> 32) as u32);
						let t323 = lt64_r(t321, t322, lo(x9), hi(x9));
						t319 = and_r(t319, t323);
						if !(any(&t319)) { break; }
						let t324 = b71_ai24_p(l, lid0, t319, (x5.as_mut_ptr() as *const u8), 0u32);
						x23 = t324;
						let t325: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x21[r], x23[r]));
						let t326 = clt_r(t325, lo(x21));
						let t327 = adc_r(hi(x21), hi(x23), t326);
						let t328 = cat_w(lo(t325), t327);
						x21 = t328;
						let t329: u64 = 0u64;
						let t330 = splat((t329) as u32);
						let t331: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x23[r], x23[(r + 8)], t330[r], Z));
						let t332: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x22) > (0u64)) { u32::MAX } else { 0 }), t331[r]));
						let t333: u64 = 8192u64;
						let t334 = splat((t333) as u32);
						let t335: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x21[r], x21[(r + 8)], t334[r], Z));
						let t336 = mvn_r(t335);
						let t337 = orr_r(t332, t336);
						let t338 = and_r(t337, t319);
						if any(&t338) {
							let t339 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							res = bsl_r(t319, t339, res);
							live = bic_r(live, t319);
						}
						let t340 = and_r(t319, live);
						if any(&t340) {
							let t341 = b71_ai24_p(l, lid0, t319, (x5.as_mut_ptr() as *const u8), 0u32);
							let t342: [uint32x4_t; 8] = lo(t341);
							let t343: u64 = 51536u64;
							let t344 = splat((t343) as u32);
							let t345 = add_r(lo(x0), t344);
							let t346 = clt_r(t345, lo(x0));
							let t347: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t346[r]));
							let t348 = cat_w(lo(t345), t347);
							let t349: u64 = 4u64;
							let t350 = splat((t349) as u32);
							let t351 = mulhi_r(lo(x21), t350);
							let t352 = mul_r(lo(x21), t350);
							let t353 = mla_r(t351, t350, hi(x21));
							let t354 = cat_w(t352, t353);
							let t355: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t348[r], t354[r]));
							let t356 = clt_r(t355, lo(t348));
							let t357 = adc_r(hi(t348), hi(t354), t356);
							let t358 = cat_w(lo(t355), t357);
							let t359 = words16(t358);
							let t360 = words8(t342);
							let t361 = words8(t319);
							for j in 0..32 { if t361[j] != 0 { ((((t359[32 + j] as u64) << 32 | t359[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t360[j]); } }
						}
						let t362 = and_r(t319, live);
						let t363 = x22;
						x22 = (x22).wrapping_add(1u64);
						t319 = and_r(t319, live);
					}
					if any(&live) {
						let t364: u64 = 8u64;
						let t365 = splat((t364) as u32);
						let t366 = add_r(lo(x0), t365);
						let t367 = clt_r(t366, lo(x0));
						let t368: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t367[r]));
						let t369 = cat_w(lo(t366), t368);
						let t370 = words16(t369);
						let t371 = words8(live);
						for j in 0..32 { if t371[j] != 0 { ((((t370[32 + j] as u64) << 32 | t370[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(3u64); } }
						let t372: u64 = 16u64;
						let t373 = splat((t372) as u32);
						let t374 = add_r(lo(x0), t373);
						let t375 = clt_r(t374, lo(x0));
						let t376: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t375[r]));
						let t377 = cat_w(lo(t374), t376);
						let t378 = words16(t377);
						let t379 = words8(live);
						for j in 0..32 { if t379[j] != 0 { ((((t378[32 + j] as u64) << 32 | t378[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(18446744073709551615u64); } }
					}
				} else {
					let t380 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					res = bsl_r(live, t380, res);
					return res;
				}
			}
		}
	}
	if any(&live) {
		let t381 = ix_on(live, t2);
		let t382 = ld_u8(((x5.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t381, 24);
		let t383 = ix_on(live, t2);
		let t384 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t383, 24);
		let t385 = ceq_r(t384, x3);
		let t386 = tst_r(t382, t382);
		let t387 = and_r(t386, t385);
		res = bsl_r(live, t387, res);
		return res;
	}
	res
}

/// `sk_hash`.
#[inline(always)]
unsafe fn b33_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b73_ssl_p(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u64, x0);
	res = t0;
	return res;
}

/// `sk_hash`.
#[inline(always)]
unsafe fn b33_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = b73_ssl_f(l, lid0, ((0u64) as u64 as usize as *const u8), 0u64, x0);
	res = t0;
	return res;
}

/// `sk_reg`.
#[inline(always)]
unsafe fn b34_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<24>(x0[(r + 8)]));
	res = t0;
	return res;
}

/// `sk_reg`.
#[inline(always)]
unsafe fn b34_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<24>(x0[(r + 8)]));
	res = t0;
	return res;
}

/// `sk_rho`.
#[inline(always)]
unsafe fn b35_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> u32 {
	let mut x1 = [Z; 16];
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<8>(x0[r]));
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<8>(x0[(r + 8)]), vshrq_n_u32::<24>(x0[r])));
	let t2 = cat_w(t0, t1);
	let t3: u64 = 128u64;
	let t4 = splat((t3) as u32);
	let t5 = orr_r(lo(t2), t4);
	let t6 = cat_w(t5, hi(t2));
	x1 = t6;
	x2 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t7: u64 = 9223372036854775808u64;
		let t8 = splat((t7) as u32);
		let t9 = splat(((t7) >> 32) as u32);
		let t10 = and_r(lo(x1), t8);
		let t11 = and_r(hi(x1), t9);
		let t12 = cat_w(t10, t11);
		let t13: u64 = 0u64;
		let t14 = splat((t13) as u32);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t12[r], t12[(r + 8)], t14[r], Z));
		let t16 = and_r(t15, live);
		if !(any(&t16)) { break; }
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x1[r]));
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x1[(r + 8)]), vshrq_n_u32::<31>(x1[r])));
		let t19 = cat_w(t17, t18);
		x1 = t19;
		let t20 = x2;
		x2 = (x2).wrapping_add(1u32);
	}
	res = (x2).wrapping_add(1u32);
	return res;
}

/// `sk_rho`.
#[inline(always)]
unsafe fn b35_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16]) -> u32 {
	let mut x1 = [Z; 16];
	let mut x2: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<8>(x0[r]));
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<8>(x0[(r + 8)]), vshrq_n_u32::<24>(x0[r])));
	let t2 = cat_w(t0, t1);
	let t3: u64 = 128u64;
	let t4 = splat((t3) as u32);
	let t5 = orr_r(lo(t2), t4);
	let t6 = cat_w(t5, hi(t2));
	x1 = t6;
	x2 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t7: u64 = 9223372036854775808u64;
		let t8 = splat((t7) as u32);
		let t9 = splat(((t7) >> 32) as u32);
		let t10 = and_r(lo(x1), t8);
		let t11 = and_r(hi(x1), t9);
		let t12 = cat_w(t10, t11);
		let t13: u64 = 0u64;
		let t14 = splat((t13) as u32);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t12[r], t12[(r + 8)], t14[r], Z));
		if !(any(&t15)) { break; }
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x1[r]));
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x1[(r + 8)]), vshrq_n_u32::<31>(x1[r])));
		let t18 = cat_w(t16, t17);
		x1 = t18;
		let t19 = x2;
		x2 = (x2).wrapping_add(1u32);
	}
	res = (x2).wrapping_add(1u32);
	return res;
}

/// `sk_cell`.
#[inline(always)]
unsafe fn b36_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(32u32);
	let t1 = mul_r(x0, t0);
	let t2: u32;
	if ((x1) < (32u32)) {
		t2 = x1;
	} else {
		t2 = 32u32;
	}
	let t3 = splat(t2);
	let t4 = add_r(t1, t3);
	let t5 = splat(1u32);
	let t6 = sub_r(t4, t5);
	res = t6;
	return res;
}

/// `sk_cell`.
#[inline(always)]
unsafe fn b36_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = splat(32u32);
	let t1 = mul_r(x0, t0);
	let t2: u32;
	if ((x1) < (32u32)) {
		t2 = x1;
	} else {
		t2 = 32u32;
	}
	let t3 = splat(t2);
	let t4 = add_r(t1, t3);
	let t5 = splat(1u32);
	let t6 = sub_r(t4, t5);
	res = t6;
	return res;
}

/// `sk_count`.
#[inline(always)]
unsafe fn b37_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: i64) {
	let mut x3 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = b74_l_p(l, lid0, live, x1);
	x3 = t0;
	let t1: u64 = 336u64;
	let t2 = splat((t1) as u32);
	let t3 = add_r(lo(x0), t2);
	let t4 = clt_r(t3, lo(x0));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t4[r]));
	let t6 = cat_w(lo(t3), t5);
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t9 = cat_w(t7, t8);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t6[r], t9[r]));
	let t11 = clt_r(t10, lo(t6));
	let t12 = adc_r(hi(t6), hi(t9), t11);
	let t13 = cat_w(lo(t10), t12);
	let t14: [uint32x4_t; 8] = lo(t13);
	let t15: [uint32x4_t; 8] = hi(t13);
	let t16 = addrs(t14, t15, live);
	let mut t17 = [Z; 8];
	t17 = ldj_u32(|j| (t16[j] as *const u8) as *const u8);
	let t18 = b75_l_p(l, lid0, live, x1);
	let t19 = splat(((x2) as u32));
	let t20 = mul_r(t18, t19);
	let t21 = add_r(t17, t20);
	let t22: u64 = 336u64;
	let t23 = splat((t22) as u32);
	let t24 = add_r(lo(x0), t23);
	let t25 = clt_r(t24, lo(x0));
	let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t25[r]));
	let t27 = cat_w(lo(t24), t26);
	let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t30 = cat_w(t28, t29);
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t27[r], t30[r]));
	let t32 = clt_r(t31, lo(t27));
	let t33 = adc_r(hi(t27), hi(t30), t32);
	let t34 = cat_w(lo(t31), t33);
	let t35 = words16(t34);
	let t36 = words8(t21);
	let t37 = words8(live);
	for j in 0..32 { if t37[j] != 0 { ((((t35[32 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8) as *mut i32).write_unaligned((t36[j] as i32)); } }
}

/// `sk_count`.
#[inline(always)]
unsafe fn b37_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = b74_l_p(l, lid0, live, x1);
	x3 = t0;
	let t1: u64 = 336u64;
	let t2 = splat((t1) as u32);
	let t3 = add_r(lo(x0), t2);
	let t4 = clt_r(t3, lo(x0));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t4[r]));
	let t6 = cat_w(lo(t3), t5);
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t9 = cat_w(t7, t8);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t6[r], t9[r]));
	let t11 = clt_r(t10, lo(t6));
	let t12 = adc_r(hi(t6), hi(t9), t11);
	let t13 = cat_w(lo(t10), t12);
	let t14: [uint32x4_t; 8] = lo(t13);
	let t15: [uint32x4_t; 8] = hi(t13);
	let t16 = addrs(t14, t15, live);
	let mut t17 = [Z; 8];
	t17 = ldj_u32(|j| (t16[j] as *const u8) as *const u8);
	let t18 = b75_l_p(l, lid0, live, x1);
	let t19: [uint32x4_t; 8] = lo(x2);
	let t20 = mul_r(t18, t19);
	let t21 = add_r(t17, t20);
	let t22: u64 = 336u64;
	let t23 = splat((t22) as u32);
	let t24 = add_r(lo(x0), t23);
	let t25 = clt_r(t24, lo(x0));
	let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t25[r]));
	let t27 = cat_w(lo(t24), t26);
	let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t30 = cat_w(t28, t29);
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t27[r], t30[r]));
	let t32 = clt_r(t31, lo(t27));
	let t33 = adc_r(hi(t27), hi(t30), t32);
	let t34 = cat_w(lo(t31), t33);
	let t35 = words16(t34);
	let t36 = words8(t21);
	let t37 = words8(live);
	for j in 0..32 { if t37[j] != 0 { ((((t35[32 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8) as *mut i32).write_unaligned((t36[j] as i32)); } }
}

/// `sk_count`.
#[inline(always)]
unsafe fn b37_lll_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let t0 = b74_l_f(l, lid0, x1);
	x3 = t0;
	let t1: u64 = 336u64;
	let t2 = splat((t1) as u32);
	let t3 = add_r(lo(x0), t2);
	let t4 = clt_r(t3, lo(x0));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t4[r]));
	let t6 = cat_w(lo(t3), t5);
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t9 = cat_w(t7, t8);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t6[r], t9[r]));
	let t11 = clt_r(t10, lo(t6));
	let t12 = adc_r(hi(t6), hi(t9), t11);
	let t13 = cat_w(lo(t10), t12);
	let t14: [uint32x4_t; 8] = lo(t13);
	let t15: [uint32x4_t; 8] = hi(t13);
	let t16 = addrs(t14, t15, splat(u32::MAX));
	let mut t17 = [Z; 8];
	t17 = ldj_u32(|j| (t16[j] as *const u8) as *const u8);
	let t18 = b75_l_f(l, lid0, x1);
	let t19: [uint32x4_t; 8] = lo(x2);
	let t20 = mul_r(t18, t19);
	let t21 = add_r(t17, t20);
	let t22: u64 = 336u64;
	let t23 = splat((t22) as u32);
	let t24 = add_r(lo(x0), t23);
	let t25 = clt_r(t24, lo(x0));
	let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t25[r]));
	let t27 = cat_w(lo(t24), t26);
	let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t30 = cat_w(t28, t29);
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t27[r], t30[r]));
	let t32 = clt_r(t31, lo(t27));
	let t33 = adc_r(hi(t27), hi(t30), t32);
	let t34 = cat_w(lo(t31), t33);
	let t35 = words16(t34);
	let t36 = words8(t21);
	for j in 0..32 { { ((((t35[32 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8) as *mut i32).write_unaligned((t36[j] as i32)); } }
}

/// `sk_label_add`.
#[inline(always)]
unsafe fn b38_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) -> bool {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = b43_l_p(l, lid0, live, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		res = ((0i32) != 0);
		return res;
	}
	let t3: u64 = 56u64;
	let t4 = splat((t3) as u32);
	let t5 = add_r(lo(x0), t4);
	let t6 = clt_r(t5, lo(x0));
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t6[r]));
	let t8 = cat_w(lo(t5), t7);
	let t9: [uint32x4_t; 8] = lo(t8);
	let t10: [uint32x4_t; 8] = hi(t8);
	let t11 = addrs(t9, t10, live);
	let mut t12 = [Z; 16];
	t12 = ldj_u64(|j| (t11[j] as *const u8) as *const u8);
	let t13: u64 = 1024u64;
	let t14 = splat((t13) as u32);
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t12[r], t12[(r + 8)], t14[r], Z));
	let t16 = mvn_r(t15);
	let t17 = and_r(live, t16);
	let mut t18: [uint32x4_t; 8] = t16;
	if any(&t17) {
		let t19: u64 = 18768u64;
		let t20 = splat((t19) as u32);
		let t21 = add_r(lo(x0), t20);
		let t22 = clt_r(t21, lo(x0));
		let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t22[r]));
		let t24 = cat_w(lo(t21), t23);
		let t25 = b76_ll_p(l, lid0, t17, x0, x1);
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t25[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t25[r]));
		let t28 = cat_w(t26, t27);
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t24[r], t28[r]));
		let t30 = clt_r(t29, lo(t24));
		let t31 = adc_r(hi(t24), hi(t28), t30);
		let t32 = cat_w(lo(t29), t31);
		let t33: u64 = (0u64).wrapping_mul(8u64);
		let t34 = splat((t33) as u32);
		let t35 = splat(((t33) >> 32) as u32);
		let t36 = add_r(lo(t32), t34);
		let t37 = clt_r(t36, lo(t32));
		let t38 = adc_r(hi(t32), t35, t37);
		let t39 = cat_w(lo(t36), t38);
		let t40: [uint32x4_t; 8] = lo(t39);
		let t41: [uint32x4_t; 8] = hi(t39);
		let t42 = addrs(t40, t41, t17);
		let mut t43 = [Z; 16];
		t43 = ldj_u64(|j| (t42[j] as *const u8) as *const u8);
		let t44: u64 = ((-1i64) as u64);
		let t45 = splat((t44) as u32);
		let t46 = splat(((t44) >> 32) as u32);
		let t47 = eq64_r(lo(t43), hi(t43), t45, t46);
		t18 = bsl_r(t17, t47, t18);
	}
	let t48 = and_r(t18, live);
	if any(&t48) {
		res = ((0i32) != 0);
		return res;
	}
	b77_l_p(l, lid0, live, x0);
	let t49 = b76_ll_p(l, lid0, live, x0, x1);
	x3 = t49;
	let t50: u64 = 18768u64;
	let t51 = splat((t50) as u32);
	let t52 = add_r(lo(x0), t51);
	let t53 = clt_r(t52, lo(x0));
	let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t53[r]));
	let t55 = cat_w(lo(t52), t54);
	let t56: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t58 = cat_w(t56, t57);
	let t59: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t55[r], t58[r]));
	let t60 = clt_r(t59, lo(t55));
	let t61 = adc_r(hi(t55), hi(t58), t60);
	let t62 = cat_w(lo(t59), t61);
	let t63: u64 = (0u64).wrapping_mul(8u64);
	let t64 = splat((t63) as u32);
	let t65 = splat(((t63) >> 32) as u32);
	let t66 = add_r(lo(t62), t64);
	let t67 = clt_r(t66, lo(t62));
	let t68 = adc_r(hi(t62), t65, t67);
	let t69 = cat_w(lo(t66), t68);
	let t70: [uint32x4_t; 8] = lo(t69);
	let t71: [uint32x4_t; 8] = hi(t69);
	let t72 = addrs(t70, t71, live);
	let mut t73 = [Z; 16];
	t73 = ldj_u64(|j| (t72[j] as *const u8) as *const u8);
	let t74: u64 = ((-1i64) as u64);
	let t75 = splat((t74) as u32);
	let t76 = splat(((t74) >> 32) as u32);
	let t77 = eq64_r(lo(t73), hi(t73), t75, t76);
	let t78 = and_r(t77, live);
	if any(&t78) {
		let t79: u64 = 18768u64;
		let t80 = splat((t79) as u32);
		let t81 = add_r(lo(x0), t80);
		let t82 = clt_r(t81, lo(x0));
		let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t82[r]));
		let t84 = cat_w(lo(t81), t83);
		let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t87 = cat_w(t85, t86);
		let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t84[r], t87[r]));
		let t89 = clt_r(t88, lo(t84));
		let t90 = adc_r(hi(t84), hi(t87), t89);
		let t91 = cat_w(lo(t88), t90);
		let t92: u64 = (0u64).wrapping_mul(8u64);
		let t93 = splat((t92) as u32);
		let t94 = splat(((t92) >> 32) as u32);
		let t95 = add_r(lo(t91), t93);
		let t96 = clt_r(t95, lo(t91));
		let t97 = adc_r(hi(t91), t94, t96);
		let t98 = cat_w(lo(t95), t97);
		let t99 = words16(t98);
		let t100 = words16(x1);
		let t101 = words8(live);
		for j in 0..32 { if t101[j] != 0 { ((((t99[32 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t100[32 + j] as u64) << 32 | t100[j] as u64) as i64)); } }
		let t102: u64 = 18768u64;
		let t103 = splat((t102) as u32);
		let t104 = add_r(lo(x0), t103);
		let t105 = clt_r(t104, lo(x0));
		let t106: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t105[r]));
		let t107 = cat_w(lo(t104), t106);
		let t108: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t109: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t110 = cat_w(t108, t109);
		let t111: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t107[r], t110[r]));
		let t112 = clt_r(t111, lo(t107));
		let t113 = adc_r(hi(t107), hi(t110), t112);
		let t114 = cat_w(lo(t111), t113);
		let t115: u64 = (1u64).wrapping_mul(8u64);
		let t116 = splat((t115) as u32);
		let t117 = splat(((t115) >> 32) as u32);
		let t118 = add_r(lo(t114), t116);
		let t119 = clt_r(t118, lo(t114));
		let t120 = adc_r(hi(t114), t117, t119);
		let t121 = cat_w(lo(t118), t120);
		let t122 = words16(t121);
		let t123 = words8(live);
		for j in 0..32 { if t123[j] != 0 { ((((t122[32 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8) as *mut i64).write_unaligned(0i64); } }
		let t124: u64 = 56u64;
		let t125 = splat((t124) as u32);
		let t126 = add_r(lo(x0), t125);
		let t127 = clt_r(t126, lo(x0));
		let t128: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t127[r]));
		let t129 = cat_w(lo(t126), t128);
		let t130: [uint32x4_t; 8] = lo(t129);
		let t131: [uint32x4_t; 8] = hi(t129);
		let t132 = addrs(t130, t131, live);
		let mut t133 = [Z; 16];
		t133 = ldj_u64(|j| (t132[j] as *const u8) as *const u8);
		let t134 = t133;
		let t135: u64 = 1u64;
		let t136 = splat((t135) as u32);
		let t137 = add_r(lo(t133), t136);
		let t138 = clt_r(t137, lo(t133));
		let t139: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t133[(r + 8)], Z, t138[r]));
		let t140 = cat_w(lo(t137), t139);
		let t141 = words16(t129);
		let t142 = words16(t140);
		let t143 = words8(live);
		for j in 0..32 { if t143[j] != 0 { ((((t141[32 + j] as u64) << 32 | t141[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t142[32 + j] as u64) << 32 | t142[j] as u64)); } }
	} else {
		let t144: u64 = 18768u64;
		let t145 = splat((t144) as u32);
		let t146 = add_r(lo(x0), t145);
		let t147 = clt_r(t146, lo(x0));
		let t148: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t147[r]));
		let t149 = cat_w(lo(t146), t148);
		let t150: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t151: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t152 = cat_w(t150, t151);
		let t153: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t149[r], t152[r]));
		let t154 = clt_r(t153, lo(t149));
		let t155 = adc_r(hi(t149), hi(t152), t154);
		let t156 = cat_w(lo(t153), t155);
		let t157: u64 = (1u64).wrapping_mul(8u64);
		let t158 = splat((t157) as u32);
		let t159 = splat(((t157) >> 32) as u32);
		let t160 = add_r(lo(t156), t158);
		let t161 = clt_r(t160, lo(t156));
		let t162 = adc_r(hi(t156), t159, t161);
		let t163 = cat_w(lo(t160), t162);
		let t164: [uint32x4_t; 8] = lo(t163);
		let t165: [uint32x4_t; 8] = hi(t163);
		let t166 = addrs(t164, t165, live);
		let mut t167 = [Z; 16];
		t167 = ldj_u64(|j| (t166[j] as *const u8) as *const u8);
		let t168: u64 = ((0i64) as u64);
		let t169 = splat((t168) as u32);
		let t170 = splat(((t168) >> 32) as u32);
		let t171 = eq64_r(lo(t167), hi(t167), t169, t170);
		let t172 = and_r(t171, live);
		if any(&t172) {
			let t173: u64 = 72u64;
			let t174 = splat((t173) as u32);
			let t175 = add_r(lo(x0), t174);
			let t176 = clt_r(t175, lo(x0));
			let t177: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t176[r]));
			let t178 = cat_w(lo(t175), t177);
			let t179: [uint32x4_t; 8] = lo(t178);
			let t180: [uint32x4_t; 8] = hi(t178);
			let t181 = addrs(t179, t180, live);
			let mut t182 = [Z; 16];
			t182 = ldj_u64(|j| (t181[j] as *const u8) as *const u8);
			let t183 = t182;
			let t184: u64 = 1u64;
			let t185 = splat((t184) as u32);
			let t186 = clt_r(lo(t182), t185);
			let t187 = sub_r(lo(t182), t185);
			let t188: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t182[(r + 8)], Z, t186[r]));
			let t189 = cat_w(t187, t188);
			let t190 = words16(t178);
			let t191 = words16(t189);
			let t192 = words8(live);
			for j in 0..32 { if t192[j] != 0 { ((((t190[32 + j] as u64) << 32 | t190[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t191[32 + j] as u64) << 32 | t191[j] as u64)); } }
		}
	}
	let t193: u64 = 18768u64;
	let t194 = splat((t193) as u32);
	let t195 = add_r(lo(x0), t194);
	let t196 = clt_r(t195, lo(x0));
	let t197: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t196[r]));
	let t198 = cat_w(lo(t195), t197);
	let t199: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t200: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t201 = cat_w(t199, t200);
	let t202: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t198[r], t201[r]));
	let t203 = clt_r(t202, lo(t198));
	let t204 = adc_r(hi(t198), hi(t201), t203);
	let t205 = cat_w(lo(t202), t204);
	let t206: u64 = (1u64).wrapping_mul(8u64);
	let t207 = splat((t206) as u32);
	let t208 = splat(((t206) >> 32) as u32);
	let t209 = add_r(lo(t205), t207);
	let t210 = clt_r(t209, lo(t205));
	let t211 = adc_r(hi(t205), t208, t210);
	let t212 = cat_w(lo(t209), t211);
	let t213: [uint32x4_t; 8] = lo(t212);
	let t214: [uint32x4_t; 8] = hi(t212);
	let t215 = addrs(t213, t214, live);
	let mut t216 = [Z; 16];
	t216 = ldj_u64(|j| (t215[j] as *const u8) as *const u8);
	x4 = t216;
	let t217: u64 = 64u64;
	let t218 = splat((t217) as u32);
	let t219 = add_r(lo(x0), t218);
	let t220 = clt_r(t219, lo(x0));
	let t221: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t220[r]));
	let t222 = cat_w(lo(t219), t221);
	let t223: [uint32x4_t; 8] = lo(t222);
	let t224: [uint32x4_t; 8] = hi(t222);
	let t225 = addrs(t223, t224, live);
	let mut t226 = [Z; 16];
	t226 = ldj_u64(|j| (t225[j] as *const u8) as *const u8);
	let t227: u64 = 2u64;
	let t228 = splat((t227) as u32);
	let t229 = mulhi_r(t228, lo(x4));
	let t230 = mul_r(t228, lo(x4));
	let t231 = mla_r(t229, t228, hi(x4));
	let t232 = cat_w(t230, t231);
	let t233: u64 = x2;
	let t234 = splat((t233) as u32);
	let t235 = splat(((t233) >> 32) as u32);
	let t236 = mulhi_r(lo(t232), t234);
	let t237 = mul_r(lo(t232), t234);
	let t238: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t236[r], t232[r], t235[r]), t234[r], t232[(r + 8)]));
	let t239 = cat_w(t237, t238);
	let t240: u64 = (x2).wrapping_mul(x2);
	let t241 = splat((t240) as u32);
	let t242 = splat(((t240) >> 32) as u32);
	let t243 = add_r(lo(t239), t241);
	let t244 = clt_r(t243, lo(t239));
	let t245 = adc_r(hi(t239), t242, t244);
	let t246 = cat_w(lo(t243), t245);
	let t247: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t226[r], t246[r]));
	let t248 = clt_r(t247, lo(t226));
	let t249 = adc_r(hi(t226), hi(t246), t248);
	let t250 = cat_w(lo(t247), t249);
	let t251 = words16(t222);
	let t252 = words16(t250);
	let t253 = words8(live);
	for j in 0..32 { if t253[j] != 0 { ((((t251[32 + j] as u64) << 32 | t251[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t252[32 + j] as u64) << 32 | t252[j] as u64)); } }
	let t254: u64 = 18768u64;
	let t255 = splat((t254) as u32);
	let t256 = add_r(lo(x0), t255);
	let t257 = clt_r(t256, lo(x0));
	let t258: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t257[r]));
	let t259 = cat_w(lo(t256), t258);
	let t260: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t261: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t262 = cat_w(t260, t261);
	let t263: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t259[r], t262[r]));
	let t264 = clt_r(t263, lo(t259));
	let t265 = adc_r(hi(t259), hi(t262), t264);
	let t266 = cat_w(lo(t263), t265);
	let t267: u64 = (1u64).wrapping_mul(8u64);
	let t268 = splat((t267) as u32);
	let t269 = splat(((t267) >> 32) as u32);
	let t270 = add_r(lo(t266), t268);
	let t271 = clt_r(t270, lo(t266));
	let t272 = adc_r(hi(t266), t269, t271);
	let t273 = cat_w(lo(t270), t272);
	let t274: [uint32x4_t; 8] = lo(t273);
	let t275: [uint32x4_t; 8] = hi(t273);
	let t276 = addrs(t274, t275, live);
	let mut t277 = [Z; 16];
	t277 = ldj_u64(|j| (t276[j] as *const u8) as *const u8);
	let t278: u64 = ((((x2) as i64)) as u64);
	let t279 = splat((t278) as u32);
	let t280 = splat(((t278) >> 32) as u32);
	let t281 = add_r(lo(t277), t279);
	let t282 = clt_r(t281, lo(t277));
	let t283 = adc_r(hi(t277), t280, t282);
	let t284 = cat_w(lo(t281), t283);
	let t285 = words16(t273);
	let t286 = words16(t284);
	let t287 = words8(live);
	for j in 0..32 { if t287[j] != 0 { ((((t285[32 + j] as u64) << 32 | t285[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t286[32 + j] as u64) << 32 | t286[j] as u64) as i64)); } }
	res = ((1i32) != 0);
	return res;
}

/// `sk_ranks_begin`.
#[inline(always)]
unsafe fn b39_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x1) < (8192u32))) { break; }
		let t0: u64 = 51536u64;
		let t1 = splat((t0) as u32);
		let t2 = add_r(lo(x0), t1);
		let t3 = clt_r(t2, lo(x0));
		let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t3[r]));
		let t5 = cat_w(lo(t2), t4);
		let t6: u64 = (((x1) as u64)).wrapping_mul(4u64);
		let t7 = splat((t6) as u32);
		let t8 = splat(((t6) >> 32) as u32);
		let t9 = add_r(lo(t5), t7);
		let t10 = clt_r(t9, lo(t5));
		let t11 = adc_r(hi(t5), t8, t10);
		let t12 = cat_w(lo(t9), t11);
		let t13 = words16(t12);
		let t14 = words8(live);
		for j in 0..32 { if t14[j] != 0 { ((((t13[32 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(0u32); } }
		let t15 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
}

/// `sk_rank_put`.
#[inline(always)]
unsafe fn b40_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) {
	let mut x3 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = b33_l_p(l, lid0, live, x1);
	x3 = t0;
	let t1: u64 = 51536u64;
	let t2 = splat((t1) as u32);
	let t3 = add_r(lo(x0), t2);
	let t4 = clt_r(t3, lo(x0));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t4[r]));
	let t6 = cat_w(lo(t3), t5);
	let t7 = b34_l_p(l, lid0, live, x3);
	let t8 = b35_l_p(l, lid0, live, x3);
	let t9 = b36_ls_p(l, lid0, live, t7, t8);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t9[r]));
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t9[r]));
	let t12 = cat_w(t10, t11);
	let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t6[r], t12[r]));
	let t14 = clt_r(t13, lo(t6));
	let t15 = adc_r(hi(t6), hi(t12), t14);
	let t16 = cat_w(lo(t13), t15);
	let t17: [uint32x4_t; 8] = lo(t16);
	let t18: [uint32x4_t; 8] = hi(t16);
	let t19 = addrs(t17, t18, live);
	let mut t20 = [Z; 8];
	t20 = ldj_u32(|j| (t19[j] as *const u8) as *const u8);
	let t21 = splat(((x2) as u32));
	let t22 = add_r(t20, t21);
	let t23 = words16(t16);
	let t24 = words8(t22);
	let t25 = words8(live);
	for j in 0..32 { if t25[j] != 0 { ((((t23[32 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t24[j]); } }
}

/// `sk_rank_put`.
#[inline(always)]
unsafe fn b40_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = b33_l_p(l, lid0, live, x1);
	x3 = t0;
	let t1: u64 = 51536u64;
	let t2 = splat((t1) as u32);
	let t3 = add_r(lo(x0), t2);
	let t4 = clt_r(t3, lo(x0));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t4[r]));
	let t6 = cat_w(lo(t3), t5);
	let t7 = b34_l_p(l, lid0, live, x3);
	let t8 = b35_l_p(l, lid0, live, x3);
	let t9 = b36_ls_p(l, lid0, live, t7, t8);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t9[r]));
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t9[r]));
	let t12 = cat_w(t10, t11);
	let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t6[r], t12[r]));
	let t14 = clt_r(t13, lo(t6));
	let t15 = adc_r(hi(t6), hi(t12), t14);
	let t16 = cat_w(lo(t13), t15);
	let t17: [uint32x4_t; 8] = lo(t16);
	let t18: [uint32x4_t; 8] = hi(t16);
	let t19 = addrs(t17, t18, live);
	let mut t20 = [Z; 8];
	t20 = ldj_u32(|j| (t19[j] as *const u8) as *const u8);
	let t21: [uint32x4_t; 8] = lo(x2);
	let t22 = add_r(t20, t21);
	let t23 = words16(t16);
	let t24 = words8(t22);
	let t25 = words8(live);
	for j in 0..32 { if t25[j] != 0 { ((((t23[32 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t24[j]); } }
}

/// `sk_ranks_made`.
#[inline(always)]
unsafe fn b41_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x1) < (256u32))) { break; }
		let t0 = b52_ls_p(l, lid0, live, x0, x1);
		let t1: u64 = 80u64;
		let t2 = splat((t1) as u32);
		let t3 = add_r(lo(x0), t2);
		let t4 = clt_r(t3, lo(x0));
		let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t4[r]));
		let t6 = cat_w(lo(t3), t5);
		let t7: u64 = ((x1) as u64);
		let t8 = splat((t7) as u32);
		let t9 = splat(((t7) >> 32) as u32);
		let t10 = add_r(lo(t6), t8);
		let t11 = clt_r(t10, lo(t6));
		let t12 = adc_r(hi(t6), t9, t11);
		let t13 = cat_w(lo(t10), t12);
		let t14 = words16(t13);
		let t15 = words8(t0);
		let t16 = words8(live);
		for j in 0..32 { if t16[j] != 0 { ((((t14[32 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(((t15[j]) as u8)); } }
		let t17 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
	let t18: u64 = 8u64;
	let t19 = splat((t18) as u32);
	let t20 = add_r(lo(x0), t19);
	let t21 = clt_r(t20, lo(x0));
	let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t21[r]));
	let t23 = cat_w(lo(t20), t22);
	let t24 = words16(t23);
	let t25 = words8(live);
	for j in 0..32 { if t25[j] != 0 { ((((t24[32 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(3u64); } }
	let t26: u64 = 16u64;
	let t27 = splat((t26) as u32);
	let t28 = add_r(lo(x0), t27);
	let t29 = clt_r(t28, lo(x0));
	let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t29[r]));
	let t31 = cat_w(lo(t28), t30);
	let t32 = words16(t31);
	let t33 = words8(live);
	for j in 0..32 { if t33[j] != 0 { ((((t32[32 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(18446744073709551615u64); } }
}

/// `sk_page_add`.
#[inline(always)]
unsafe fn b42_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) -> bool {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = b78_ll_p(l, lid0, live, x0, x1);
	x3 = t0;
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x3, t1);
	let t3 = and_r(t2, live);
	if any(&t3) {
		res = ((0i32) != 0);
		return res;
	}
	let t4: u64 = 2384u64;
	let t5 = splat((t4) as u32);
	let t6 = add_r(lo(x0), t5);
	let t7 = clt_r(t6, lo(x0));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t7[r]));
	let t9 = cat_w(lo(t6), t8);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t12 = cat_w(t10, t11);
	let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t9[r], t12[r]));
	let t14 = clt_r(t13, lo(t9));
	let t15 = adc_r(hi(t9), hi(t12), t14);
	let t16 = cat_w(lo(t13), t15);
	let t17: [uint32x4_t; 8] = lo(t16);
	let t18: [uint32x4_t; 8] = hi(t16);
	let t19 = addrs(t17, t18, live);
	let mut t20 = [Z; 8];
	t20 = ldj_u32(|j| (t19[j] as *const u8) as *const u8);
	let t21 = cat_w(lo(t20), [Z; 8]);
	x4 = t21;
	let t22: u64 = 0u64;
	let t23 = splat((t22) as u32);
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x4[r], x4[(r + 8)], t23[r], Z));
	let t25 = and_r(t24, live);
	if any(&t25) {
		let t26: u64 = 32u64;
		let t27 = splat((t26) as u32);
		let t28 = add_r(lo(x0), t27);
		let t29 = clt_r(t28, lo(x0));
		let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t29[r]));
		let t31 = cat_w(lo(t28), t30);
		let t32: [uint32x4_t; 8] = lo(t31);
		let t33: [uint32x4_t; 8] = hi(t31);
		let t34 = addrs(t32, t33, live);
		let mut t35 = [Z; 16];
		t35 = ldj_u64(|j| (t34[j] as *const u8) as *const u8);
		let t36 = t35;
		let t37: u64 = 1u64;
		let t38 = splat((t37) as u32);
		let t39 = add_r(lo(t35), t38);
		let t40 = clt_r(t39, lo(t35));
		let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t35[(r + 8)], Z, t40[r]));
		let t42 = cat_w(lo(t39), t41);
		let t43 = words16(t31);
		let t44 = words16(t42);
		let t45 = words8(live);
		for j in 0..32 { if t45[j] != 0 { ((((t43[32 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t44[32 + j] as u64) << 32 | t44[j] as u64)); } }
	}
	let t46: u64 = 40u64;
	let t47 = splat((t46) as u32);
	let t48 = add_r(lo(x0), t47);
	let t49 = clt_r(t48, lo(x0));
	let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t49[r]));
	let t51 = cat_w(lo(t48), t50);
	let t52: [uint32x4_t; 8] = lo(t51);
	let t53: [uint32x4_t; 8] = hi(t51);
	let t54 = addrs(t52, t53, live);
	let mut t55 = [Z; 16];
	t55 = ldj_u64(|j| (t54[j] as *const u8) as *const u8);
	let t56: u64 = 2u64;
	let t57 = splat((t56) as u32);
	let t58 = mulhi_r(t57, lo(x4));
	let t59 = mul_r(t57, lo(x4));
	let t60 = mla_r(t58, t57, hi(x4));
	let t61 = cat_w(t59, t60);
	let t62: u64 = x2;
	let t63 = splat((t62) as u32);
	let t64 = splat(((t62) >> 32) as u32);
	let t65 = mulhi_r(lo(t61), t63);
	let t66 = mul_r(lo(t61), t63);
	let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t65[r], t61[r], t64[r]), t63[r], t61[(r + 8)]));
	let t68 = cat_w(t66, t67);
	let t69: u64 = (x2).wrapping_mul(x2);
	let t70 = splat((t69) as u32);
	let t71 = splat(((t69) >> 32) as u32);
	let t72 = add_r(lo(t68), t70);
	let t73 = clt_r(t72, lo(t68));
	let t74 = adc_r(hi(t68), t71, t73);
	let t75 = cat_w(lo(t72), t74);
	let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t55[r], t75[r]));
	let t77 = clt_r(t76, lo(t55));
	let t78 = adc_r(hi(t55), hi(t75), t77);
	let t79 = cat_w(lo(t76), t78);
	let t80 = words16(t51);
	let t81 = words16(t79);
	let t82 = words8(live);
	for j in 0..32 { if t82[j] != 0 { ((((t80[32 + j] as u64) << 32 | t80[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t81[32 + j] as u64) << 32 | t81[j] as u64)); } }
	let t83: u64 = 2384u64;
	let t84 = splat((t83) as u32);
	let t85 = add_r(lo(x0), t84);
	let t86 = clt_r(t85, lo(x0));
	let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t86[r]));
	let t88 = cat_w(lo(t85), t87);
	let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t91 = cat_w(t89, t90);
	let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t88[r], t91[r]));
	let t93 = clt_r(t92, lo(t88));
	let t94 = adc_r(hi(t88), hi(t91), t93);
	let t95 = cat_w(lo(t92), t94);
	let t96: [uint32x4_t; 8] = lo(t95);
	let t97: [uint32x4_t; 8] = hi(t95);
	let t98 = addrs(t96, t97, live);
	let mut t99 = [Z; 8];
	t99 = ldj_u32(|j| (t98[j] as *const u8) as *const u8);
	let t100 = splat(((x2) as u32));
	let t101 = add_r(t99, t100);
	let t102 = words16(t95);
	let t103 = words8(t101);
	let t104 = words8(live);
	for j in 0..32 { if t104[j] != 0 { ((((t102[32 + j] as u64) << 32 | t102[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t103[j]); } }
	res = ((1i32) != 0);
	return res;
}

/// `sk_labelled`.
#[inline(always)]
unsafe fn b43_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0: u64 = ((0i64) as u64);
	let t1 = splat((t0) as u32);
	let t2 = splat(((t0) >> 32) as u32);
	let t3 = lt64s_r(lo(x0), hi(x0), t1, t2);
	let t4 = mvn_r(t3);
	let t5: u64 = 4294967296u64;
	let t6 = splat((t5) as u32);
	let t7 = splat(((t5) >> 32) as u32);
	let t8 = lt64_r(lo(x0), hi(x0), t6, t7);
	let t9 = and_r(t4, t8);
	res = t9;
	return res;
}

/// `sk_labelled`.
#[inline(always)]
unsafe fn b43_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0: u64 = ((0i64) as u64);
	let t1 = splat((t0) as u32);
	let t2 = splat(((t0) >> 32) as u32);
	let t3 = lt64s_r(lo(x0), hi(x0), t1, t2);
	let t4 = mvn_r(t3);
	let t5: u64 = 4294967296u64;
	let t6 = splat((t5) as u32);
	let t7 = splat(((t5) >> 32) as u32);
	let t8 = lt64_r(lo(x0), hi(x0), t6, t7);
	let t9 = and_r(t4, t8);
	res = t9;
	return res;
}

/// `sk_labels_begin`.
#[inline(always)]
unsafe fn b44_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u64 = 48u64;
	let t1 = splat((t0) as u32);
	let t2 = add_r(lo(x0), t1);
	let t3 = clt_r(t2, lo(x0));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t3[r]));
	let t5 = cat_w(lo(t2), t4);
	let t6 = words16(t5);
	let t7 = words8(live);
	for j in 0..32 { if t7[j] != 0 { ((((t6[32 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(128u64); } }
	x1 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x1) < (128u32))) { break; }
		let t8: u64 = 18768u64;
		let t9 = splat((t8) as u32);
		let t10 = add_r(lo(x0), t9);
		let t11 = clt_r(t10, lo(x0));
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t11[r]));
		let t13 = cat_w(lo(t10), t12);
		let t14: u64 = (((x1) as u64)).wrapping_mul(16u64);
		let t15 = splat((t14) as u32);
		let t16 = splat(((t14) >> 32) as u32);
		let t17 = add_r(lo(t13), t15);
		let t18 = clt_r(t17, lo(t13));
		let t19 = adc_r(hi(t13), t16, t18);
		let t20 = cat_w(lo(t17), t19);
		let t21: u64 = (0u64).wrapping_mul(8u64);
		let t22 = splat((t21) as u32);
		let t23 = splat(((t21) >> 32) as u32);
		let t24 = add_r(lo(t20), t22);
		let t25 = clt_r(t24, lo(t20));
		let t26 = adc_r(hi(t20), t23, t25);
		let t27 = cat_w(lo(t24), t26);
		let t28 = words16(t27);
		let t29 = words8(live);
		for j in 0..32 { if t29[j] != 0 { ((((t28[32 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8) as *mut i64).write_unaligned(-1i64); } }
		let t30: u64 = 18768u64;
		let t31 = splat((t30) as u32);
		let t32 = add_r(lo(x0), t31);
		let t33 = clt_r(t32, lo(x0));
		let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t33[r]));
		let t35 = cat_w(lo(t32), t34);
		let t36: u64 = (((x1) as u64)).wrapping_mul(16u64);
		let t37 = splat((t36) as u32);
		let t38 = splat(((t36) >> 32) as u32);
		let t39 = add_r(lo(t35), t37);
		let t40 = clt_r(t39, lo(t35));
		let t41 = adc_r(hi(t35), t38, t40);
		let t42 = cat_w(lo(t39), t41);
		let t43: u64 = (1u64).wrapping_mul(8u64);
		let t44 = splat((t43) as u32);
		let t45 = splat(((t43) >> 32) as u32);
		let t46 = add_r(lo(t42), t44);
		let t47 = clt_r(t46, lo(t42));
		let t48 = adc_r(hi(t42), t45, t47);
		let t49 = cat_w(lo(t46), t48);
		let t50 = words16(t49);
		let t51 = words8(live);
		for j in 0..32 { if t51[j] != 0 { ((((t50[32 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8) as *mut i64).write_unaligned(0i64); } }
		let t52 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
	let t53: u64 = 72u64;
	let t54 = splat((t53) as u32);
	let t55 = add_r(lo(x0), t54);
	let t56 = clt_r(t55, lo(x0));
	let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t56[r]));
	let t58 = cat_w(lo(t55), t57);
	let t59 = words16(t58);
	let t60 = words8(live);
	for j in 0..32 { if t60[j] != 0 { ((((t59[32 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
	let t61: u64 = 64u64;
	let t62 = splat((t61) as u32);
	let t63 = add_r(lo(x0), t62);
	let t64 = clt_r(t63, lo(x0));
	let t65: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t64[r]));
	let t66 = cat_w(lo(t63), t65);
	let t67 = words16(t66);
	let t68 = words8(live);
	for j in 0..32 { if t68[j] != 0 { ((((t67[32 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
	let t69: u64 = 56u64;
	let t70 = splat((t69) as u32);
	let t71 = add_r(lo(x0), t70);
	let t72 = clt_r(t71, lo(x0));
	let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t72[r]));
	let t74 = cat_w(lo(t71), t73);
	let t75 = words16(t74);
	let t76 = words8(live);
	for j in 0..32 { if t76[j] != 0 { ((((t75[32 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
	let t77: u64 = 8u64;
	let t78 = splat((t77) as u32);
	let t79 = add_r(lo(x0), t78);
	let t80 = clt_r(t79, lo(x0));
	let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t80[r]));
	let t82 = cat_w(lo(t79), t81);
	let t83 = words16(t82);
	let t84 = words8(live);
	for j in 0..32 { if t84[j] != 0 { ((((t83[32 + j] as u64) << 32 | t83[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(2u64); } }
	let t85: u64 = 16u64;
	let t86 = splat((t85) as u32);
	let t87 = add_r(lo(x0), t86);
	let t88 = clt_r(t87, lo(x0));
	let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t88[r]));
	let t90 = cat_w(lo(t87), t89);
	let t91 = words16(t90);
	let t92 = words8(live);
	for j in 0..32 { if t92[j] != 0 { ((((t91[32 + j] as u64) << 32 | t91[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(18446744073709551615u64); } }
}

/// `sk_label_put`.
#[inline(always)]
unsafe fn b45_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0: u64 = 0u64;
	let t1 = splat((t0) as u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x2[r], x2[(r + 8)], t1[r], Z));
	let t3 = and_r(t2, live);
	if any(&t3) {
		return;
	}
	b77_l_p(l, lid0, live, x0);
	let t4 = b76_ll_p(l, lid0, live, x0, x1);
	x3 = t4;
	let t5: u64 = 18768u64;
	let t6 = splat((t5) as u32);
	let t7 = add_r(lo(x0), t6);
	let t8 = clt_r(t7, lo(x0));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t8[r]));
	let t10 = cat_w(lo(t7), t9);
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t13 = cat_w(t11, t12);
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t10[r], t13[r]));
	let t15 = clt_r(t14, lo(t10));
	let t16 = adc_r(hi(t10), hi(t13), t15);
	let t17 = cat_w(lo(t14), t16);
	let t18: u64 = (0u64).wrapping_mul(8u64);
	let t19 = splat((t18) as u32);
	let t20 = splat(((t18) >> 32) as u32);
	let t21 = add_r(lo(t17), t19);
	let t22 = clt_r(t21, lo(t17));
	let t23 = adc_r(hi(t17), t20, t22);
	let t24 = cat_w(lo(t21), t23);
	let t25: [uint32x4_t; 8] = lo(t24);
	let t26: [uint32x4_t; 8] = hi(t24);
	let t27 = addrs(t25, t26, live);
	let mut t28 = [Z; 16];
	t28 = ldj_u64(|j| (t27[j] as *const u8) as *const u8);
	let t29: u64 = ((-1i64) as u64);
	let t30 = splat((t29) as u32);
	let t31 = splat(((t29) >> 32) as u32);
	let t32 = eq64_r(lo(t28), hi(t28), t30, t31);
	let t33 = and_r(t32, live);
	if any(&t33) {
		let t34: u64 = 56u64;
		let t35 = splat((t34) as u32);
		let t36 = add_r(lo(x0), t35);
		let t37 = clt_r(t36, lo(x0));
		let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t37[r]));
		let t39 = cat_w(lo(t36), t38);
		let t40: [uint32x4_t; 8] = lo(t39);
		let t41: [uint32x4_t; 8] = hi(t39);
		let t42 = addrs(t40, t41, live);
		let mut t43 = [Z; 16];
		t43 = ldj_u64(|j| (t42[j] as *const u8) as *const u8);
		let t44 = t43;
		let t45: u64 = 1u64;
		let t46 = splat((t45) as u32);
		let t47 = add_r(lo(t43), t46);
		let t48 = clt_r(t47, lo(t43));
		let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t43[(r + 8)], Z, t48[r]));
		let t50 = cat_w(lo(t47), t49);
		let t51 = words16(t39);
		let t52 = words16(t50);
		let t53 = words8(live);
		for j in 0..32 { if t53[j] != 0 { ((((t51[32 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t52[32 + j] as u64) << 32 | t52[j] as u64)); } }
	}
	let t54: u64 = 18768u64;
	let t55 = splat((t54) as u32);
	let t56 = add_r(lo(x0), t55);
	let t57 = clt_r(t56, lo(x0));
	let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t57[r]));
	let t59 = cat_w(lo(t56), t58);
	let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t62 = cat_w(t60, t61);
	let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t59[r], t62[r]));
	let t64 = clt_r(t63, lo(t59));
	let t65 = adc_r(hi(t59), hi(t62), t64);
	let t66 = cat_w(lo(t63), t65);
	let t67: u64 = (0u64).wrapping_mul(8u64);
	let t68 = splat((t67) as u32);
	let t69 = splat(((t67) >> 32) as u32);
	let t70 = add_r(lo(t66), t68);
	let t71 = clt_r(t70, lo(t66));
	let t72 = adc_r(hi(t66), t69, t71);
	let t73 = cat_w(lo(t70), t72);
	let t74 = words16(t73);
	let t75 = words16(x1);
	let t76 = words8(live);
	for j in 0..32 { if t76[j] != 0 { ((((t74[32 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t75[32 + j] as u64) << 32 | t75[j] as u64) as i64)); } }
	let t77: u64 = 18768u64;
	let t78 = splat((t77) as u32);
	let t79 = add_r(lo(x0), t78);
	let t80 = clt_r(t79, lo(x0));
	let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t80[r]));
	let t82 = cat_w(lo(t79), t81);
	let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t85 = cat_w(t83, t84);
	let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t82[r], t85[r]));
	let t87 = clt_r(t86, lo(t82));
	let t88 = adc_r(hi(t82), hi(t85), t87);
	let t89 = cat_w(lo(t86), t88);
	let t90: u64 = (1u64).wrapping_mul(8u64);
	let t91 = splat((t90) as u32);
	let t92 = splat(((t90) >> 32) as u32);
	let t93 = add_r(lo(t89), t91);
	let t94 = clt_r(t93, lo(t89));
	let t95 = adc_r(hi(t89), t92, t94);
	let t96 = cat_w(lo(t93), t95);
	let t97 = words16(t96);
	let t98 = words16(x2);
	let t99 = words8(live);
	for j in 0..32 { if t99[j] != 0 { ((((t97[32 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t98[32 + j] as u64) << 32 | t98[j] as u64) as i64)); } }
	let t100: u64 = 64u64;
	let t101 = splat((t100) as u32);
	let t102 = add_r(lo(x0), t101);
	let t103 = clt_r(t102, lo(x0));
	let t104: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t103[r]));
	let t105 = cat_w(lo(t102), t104);
	let t106: [uint32x4_t; 8] = lo(t105);
	let t107: [uint32x4_t; 8] = hi(t105);
	let t108 = addrs(t106, t107, live);
	let mut t109 = [Z; 16];
	t109 = ldj_u64(|j| (t108[j] as *const u8) as *const u8);
	let t110: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x2[r], x2[r]));
	let t111: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x2[r], x2[r]));
	let t112: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t110[r], x2[r], x2[(r + 8)]), x2[r], x2[(r + 8)]));
	let t113 = cat_w(t111, t112);
	let t114: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t109[r], t113[r]));
	let t115 = clt_r(t114, lo(t109));
	let t116 = adc_r(hi(t109), hi(t113), t115);
	let t117 = cat_w(lo(t114), t116);
	let t118 = words16(t105);
	let t119 = words16(t117);
	let t120 = words8(live);
	for j in 0..32 { if t120[j] != 0 { ((((t118[32 + j] as u64) << 32 | t118[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t119[32 + j] as u64) << 32 | t119[j] as u64)); } }
}

/// `sk_few_add`.
#[inline(always)]
unsafe fn b46_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: i64) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1: u64 = 16u64;
		let t2 = splat((t1) as u32);
		let t3 = add_r(lo(x0), t2);
		let t4 = clt_r(t3, lo(x0));
		let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t4[r]));
		let t6 = cat_w(lo(t3), t5);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8: [uint32x4_t; 8] = hi(t6);
		let t9 = addrs(t7, t8, t0);
		let mut t10 = [Z; 16];
		t10 = ldj_u64(|j| (t9[j] as *const u8) as *const u8);
		let t11: u64 = ((x3) as u64);
		let t12 = splat((t11) as u32);
		let t13 = splat(((t11) >> 32) as u32);
		let t14 = lt64_r(t12, t13, lo(t10), hi(t10));
		t0 = and_r(t0, t14);
		if !(any(&t0)) { break; }
		let t15: u64 = 1360u64;
		let t16 = splat((t15) as u32);
		let t17 = add_r(lo(x0), t16);
		let t18 = clt_r(t17, lo(x0));
		let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t18[r]));
		let t20 = cat_w(lo(t17), t19);
		let t21: u64 = (((x3) as u64)).wrapping_mul(16u64);
		let t22 = splat((t21) as u32);
		let t23 = splat(((t21) >> 32) as u32);
		let t24 = add_r(lo(t20), t22);
		let t25 = clt_r(t24, lo(t20));
		let t26 = adc_r(hi(t20), t23, t25);
		let t27 = cat_w(lo(t24), t26);
		let t28: u64 = (0u64).wrapping_mul(8u64);
		let t29 = splat((t28) as u32);
		let t30 = splat(((t28) >> 32) as u32);
		let t31 = add_r(lo(t27), t29);
		let t32 = clt_r(t31, lo(t27));
		let t33 = adc_r(hi(t27), t30, t32);
		let t34 = cat_w(lo(t31), t33);
		let t35: [uint32x4_t; 8] = lo(t34);
		let t36: [uint32x4_t; 8] = hi(t34);
		let t37 = addrs(t35, t36, t0);
		let mut t38 = [Z; 16];
		t38 = ldj_u64(|j| (t37[j] as *const u8) as *const u8);
		let t39: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t38[r], t38[(r + 8)], x1[r], x1[(r + 8)]));
		let t40 = and_r(t39, t0);
		if any(&t40) {
			let t41: u64 = 1360u64;
			let t42 = splat((t41) as u32);
			let t43 = add_r(lo(x0), t42);
			let t44 = clt_r(t43, lo(x0));
			let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t44[r]));
			let t46 = cat_w(lo(t43), t45);
			let t47: u64 = (((x3) as u64)).wrapping_mul(16u64);
			let t48 = splat((t47) as u32);
			let t49 = splat(((t47) >> 32) as u32);
			let t50 = add_r(lo(t46), t48);
			let t51 = clt_r(t50, lo(t46));
			let t52 = adc_r(hi(t46), t49, t51);
			let t53 = cat_w(lo(t50), t52);
			let t54: u64 = (1u64).wrapping_mul(8u64);
			let t55 = splat((t54) as u32);
			let t56 = splat(((t54) >> 32) as u32);
			let t57 = add_r(lo(t53), t55);
			let t58 = clt_r(t57, lo(t53));
			let t59 = adc_r(hi(t53), t56, t58);
			let t60 = cat_w(lo(t57), t59);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62: [uint32x4_t; 8] = hi(t60);
			let t63 = addrs(t61, t62, t0);
			let mut t64 = [Z; 16];
			t64 = ldj_u64(|j| (t63[j] as *const u8) as *const u8);
			let t65: u64 = ((x2) as u64);
			let t66 = splat((t65) as u32);
			let t67 = splat(((t65) >> 32) as u32);
			let t68 = add_r(lo(t64), t66);
			let t69 = clt_r(t68, lo(t64));
			let t70 = adc_r(hi(t64), t67, t69);
			let t71 = cat_w(lo(t68), t70);
			let t72 = words16(t60);
			let t73 = words16(t71);
			let t74 = words8(t0);
			for j in 0..32 { if t74[j] != 0 { ((((t72[32 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t73[32 + j] as u64) << 32 | t73[j] as u64) as i64)); } }
			let t75 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t0, t75, res);
			live = bic_r(live, t0);
		}
		let t76 = and_r(t0, live);
		let t77 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t78: u64 = 16u64;
		let t79 = splat((t78) as u32);
		let t80 = add_r(lo(x0), t79);
		let t81 = clt_r(t80, lo(x0));
		let t82: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t81[r]));
		let t83 = cat_w(lo(t80), t82);
		let t84: [uint32x4_t; 8] = lo(t83);
		let t85: [uint32x4_t; 8] = hi(t83);
		let t86 = addrs(t84, t85, live);
		let mut t87 = [Z; 16];
		t87 = ldj_u64(|j| (t86[j] as *const u8) as *const u8);
		let t88: u64 = 64u64;
		let t89 = splat((t88) as u32);
		let t90: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t87[r], t87[(r + 8)], t89[r], Z));
		let t91 = and_r(t90, live);
		if any(&t91) {
			let t92 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t92, res);
			return res;
		}
		let t93: u64 = 1360u64;
		let t94 = splat((t93) as u32);
		let t95 = add_r(lo(x0), t94);
		let t96 = clt_r(t95, lo(x0));
		let t97: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t96[r]));
		let t98 = cat_w(lo(t95), t97);
		let t99: u64 = 16u64;
		let t100 = splat((t99) as u32);
		let t101 = add_r(lo(x0), t100);
		let t102 = clt_r(t101, lo(x0));
		let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t102[r]));
		let t104 = cat_w(lo(t101), t103);
		let t105: [uint32x4_t; 8] = lo(t104);
		let t106: [uint32x4_t; 8] = hi(t104);
		let t107 = addrs(t105, t106, live);
		let mut t108 = [Z; 16];
		t108 = ldj_u64(|j| (t107[j] as *const u8) as *const u8);
		let t109: u64 = 16u64;
		let t110 = splat((t109) as u32);
		let t111 = mulhi_r(lo(t108), t110);
		let t112 = mul_r(lo(t108), t110);
		let t113 = mla_r(t111, t110, hi(t108));
		let t114 = cat_w(t112, t113);
		let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t98[r], t114[r]));
		let t116 = clt_r(t115, lo(t98));
		let t117 = adc_r(hi(t98), hi(t114), t116);
		let t118 = cat_w(lo(t115), t117);
		let t119: u64 = (0u64).wrapping_mul(8u64);
		let t120 = splat((t119) as u32);
		let t121 = splat(((t119) >> 32) as u32);
		let t122 = add_r(lo(t118), t120);
		let t123 = clt_r(t122, lo(t118));
		let t124 = adc_r(hi(t118), t121, t123);
		let t125 = cat_w(lo(t122), t124);
		let t126 = words16(t125);
		let t127 = words16(x1);
		let t128 = words8(live);
		for j in 0..32 { if t128[j] != 0 { ((((t126[32 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t127[32 + j] as u64) << 32 | t127[j] as u64) as i64)); } }
		let t129: u64 = 1360u64;
		let t130 = splat((t129) as u32);
		let t131 = add_r(lo(x0), t130);
		let t132 = clt_r(t131, lo(x0));
		let t133: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t132[r]));
		let t134 = cat_w(lo(t131), t133);
		let t135: u64 = 16u64;
		let t136 = splat((t135) as u32);
		let t137 = add_r(lo(x0), t136);
		let t138 = clt_r(t137, lo(x0));
		let t139: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t138[r]));
		let t140 = cat_w(lo(t137), t139);
		let t141: [uint32x4_t; 8] = lo(t140);
		let t142: [uint32x4_t; 8] = hi(t140);
		let t143 = addrs(t141, t142, live);
		let mut t144 = [Z; 16];
		t144 = ldj_u64(|j| (t143[j] as *const u8) as *const u8);
		let t145: u64 = 16u64;
		let t146 = splat((t145) as u32);
		let t147 = mulhi_r(lo(t144), t146);
		let t148 = mul_r(lo(t144), t146);
		let t149 = mla_r(t147, t146, hi(t144));
		let t150 = cat_w(t148, t149);
		let t151: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t134[r], t150[r]));
		let t152 = clt_r(t151, lo(t134));
		let t153 = adc_r(hi(t134), hi(t150), t152);
		let t154 = cat_w(lo(t151), t153);
		let t155: u64 = (1u64).wrapping_mul(8u64);
		let t156 = splat((t155) as u32);
		let t157 = splat(((t155) >> 32) as u32);
		let t158 = add_r(lo(t154), t156);
		let t159 = clt_r(t158, lo(t154));
		let t160 = adc_r(hi(t154), t157, t159);
		let t161 = cat_w(lo(t158), t160);
		let t162 = words16(t161);
		let t163 = words8(live);
		for j in 0..32 { if t163[j] != 0 { ((((t162[32 + j] as u64) << 32 | t162[j] as u64) as usize as *const u8) as *mut i64).write_unaligned(x2); } }
		let t164: u64 = 16u64;
		let t165 = splat((t164) as u32);
		let t166 = add_r(lo(x0), t165);
		let t167 = clt_r(t166, lo(x0));
		let t168: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t167[r]));
		let t169 = cat_w(lo(t166), t168);
		let t170: [uint32x4_t; 8] = lo(t169);
		let t171: [uint32x4_t; 8] = hi(t169);
		let t172 = addrs(t170, t171, live);
		let mut t173 = [Z; 16];
		t173 = ldj_u64(|j| (t172[j] as *const u8) as *const u8);
		let t174 = t173;
		let t175: u64 = 1u64;
		let t176 = splat((t175) as u32);
		let t177 = add_r(lo(t173), t176);
		let t178 = clt_r(t177, lo(t173));
		let t179: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t173[(r + 8)], Z, t178[r]));
		let t180 = cat_w(lo(t177), t179);
		let t181 = words16(t169);
		let t182 = words16(t180);
		let t183 = words8(live);
		for j in 0..32 { if t183[j] != 0 { ((((t181[32 + j] as u64) << 32 | t181[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t182[32 + j] as u64) << 32 | t182[j] as u64)); } }
		let t184 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t184, res);
		return res;
	}
	res
}

/// `sk_end_few`.
#[inline]
unsafe fn b47_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) {
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u64 = ((!((4096i64).wrapping_sub(1i64))) as u64);
	let t1 = splat((t0) as u32);
	let t2 = splat(((t0) >> 32) as u32);
	let t3 = and_r(lo(x1), t1);
	let t4 = and_r(hi(x1), t2);
	let t5 = cat_w(t3, t4);
	x3 = t5;
	let t6: u64 = 16u64;
	let t7 = splat((t6) as u32);
	let t8 = add_r(lo(x0), t7);
	let t9 = clt_r(t8, lo(x0));
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t9[r]));
	let t11 = cat_w(lo(t8), t10);
	let t12: [uint32x4_t; 8] = lo(t11);
	let t13: [uint32x4_t; 8] = hi(t11);
	let t14 = addrs(t12, t13, live);
	let mut t15 = [Z; 16];
	t15 = ldj_u64(|j| (t14[j] as *const u8) as *const u8);
	let t16: [uint32x4_t; 8] = lo(t15);
	x4 = t16;
	let t17 = b43_l_p(l, lid0, live, x1);
	x5 = t17;
	let t18 = b43_l_p(l, lid0, live, x1);
	x6 = t18;
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t19 = splat(x7);
		let t20 = clt_r(t19, x4);
		let t21 = and_r(t20, live);
		if !(any(&t21)) { break; }
		let t22: u64 = 1360u64;
		let t23 = splat((t22) as u32);
		let t24 = add_r(lo(x0), t23);
		let t25 = clt_r(t24, lo(x0));
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t25[r]));
		let t27 = cat_w(lo(t24), t26);
		let t28: u64 = (((x7) as u64)).wrapping_mul(16u64);
		let t29 = splat((t28) as u32);
		let t30 = splat(((t28) >> 32) as u32);
		let t31 = add_r(lo(t27), t29);
		let t32 = clt_r(t31, lo(t27));
		let t33 = adc_r(hi(t27), t30, t32);
		let t34 = cat_w(lo(t31), t33);
		let t35: u64 = (0u64).wrapping_mul(8u64);
		let t36 = splat((t35) as u32);
		let t37 = splat(((t35) >> 32) as u32);
		let t38 = add_r(lo(t34), t36);
		let t39 = clt_r(t38, lo(t34));
		let t40 = adc_r(hi(t34), t37, t39);
		let t41 = cat_w(lo(t38), t40);
		let t42: [uint32x4_t; 8] = lo(t41);
		let t43: [uint32x4_t; 8] = hi(t41);
		let t44 = addrs(t42, t43, live);
		let mut t45 = [Z; 16];
		t45 = ldj_u64(|j| (t44[j] as *const u8) as *const u8);
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64sq_u32(t45[r], t45[(r + 8)], x3[r], x3[(r + 8)]));
		let t47 = mvn_r(t46);
		let t48 = and_r(x5, t47);
		let t49: u64 = 1360u64;
		let t50 = splat((t49) as u32);
		let t51 = add_r(lo(x0), t50);
		let t52 = clt_r(t51, lo(x0));
		let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t52[r]));
		let t54 = cat_w(lo(t51), t53);
		let t55: u64 = (((x7) as u64)).wrapping_mul(16u64);
		let t56 = splat((t55) as u32);
		let t57 = splat(((t55) >> 32) as u32);
		let t58 = add_r(lo(t54), t56);
		let t59 = clt_r(t58, lo(t54));
		let t60 = adc_r(hi(t54), t57, t59);
		let t61 = cat_w(lo(t58), t60);
		let t62: u64 = (0u64).wrapping_mul(8u64);
		let t63 = splat((t62) as u32);
		let t64 = splat(((t62) >> 32) as u32);
		let t65 = add_r(lo(t61), t63);
		let t66 = clt_r(t65, lo(t61));
		let t67 = adc_r(hi(t61), t64, t66);
		let t68 = cat_w(lo(t65), t67);
		let t69: [uint32x4_t; 8] = lo(t68);
		let t70: [uint32x4_t; 8] = hi(t68);
		let t71 = addrs(t69, t70, live);
		let mut t72 = [Z; 16];
		t72 = ldj_u64(|j| (t71[j] as *const u8) as *const u8);
		let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t72[r], x3[r]));
		let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t72[r], x3[r]));
		let t75 = sbc_r(hi(t72), hi(x3), t73);
		let t76 = cat_w(t74, t75);
		let t77: u64 = ((4096i64) as u64);
		let t78 = splat((t77) as u32);
		let t79 = splat(((t77) >> 32) as u32);
		let t80 = lt64s_r(lo(t76), hi(t76), t78, t79);
		let t81 = and_r(t48, t80);
		x5 = t81;
		let t82 = and_r(live, x6);
		let mut t83: [uint32x4_t; 8] = x6;
		if any(&t82) {
			let t84: u64 = 1360u64;
			let t85 = splat((t84) as u32);
			let t86 = add_r(lo(x0), t85);
			let t87 = clt_r(t86, lo(x0));
			let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t87[r]));
			let t89 = cat_w(lo(t86), t88);
			let t90: u64 = (((x7) as u64)).wrapping_mul(16u64);
			let t91 = splat((t90) as u32);
			let t92 = splat(((t90) >> 32) as u32);
			let t93 = add_r(lo(t89), t91);
			let t94 = clt_r(t93, lo(t89));
			let t95 = adc_r(hi(t89), t92, t94);
			let t96 = cat_w(lo(t93), t95);
			let t97: u64 = (0u64).wrapping_mul(8u64);
			let t98 = splat((t97) as u32);
			let t99 = splat(((t97) >> 32) as u32);
			let t100 = add_r(lo(t96), t98);
			let t101 = clt_r(t100, lo(t96));
			let t102 = adc_r(hi(t96), t99, t101);
			let t103 = cat_w(lo(t100), t102);
			let t104: [uint32x4_t; 8] = lo(t103);
			let t105: [uint32x4_t; 8] = hi(t103);
			let t106 = addrs(t104, t105, t82);
			let mut t107 = [Z; 16];
			t107 = ldj_u64(|j| (t106[j] as *const u8) as *const u8);
			let t108 = b43_l_p(l, lid0, t82, t107);
			t83 = bsl_r(t82, t108, t83);
		}
		x6 = t83;
		let t109 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	let t110 = and_r(x5, live);
	if any(&t110) {
		x8 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x8) < (4096u32))) { break; }
			let t111: u64 = 2384u64;
			let t112 = splat((t111) as u32);
			let t113 = add_r(lo(x0), t112);
			let t114 = clt_r(t113, lo(x0));
			let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t114[r]));
			let t116 = cat_w(lo(t113), t115);
			let t117: u64 = (((x8) as u64)).wrapping_mul(4u64);
			let t118 = splat((t117) as u32);
			let t119 = splat(((t117) >> 32) as u32);
			let t120 = add_r(lo(t116), t118);
			let t121 = clt_r(t120, lo(t116));
			let t122 = adc_r(hi(t116), t119, t121);
			let t123 = cat_w(lo(t120), t122);
			let t124 = words16(t123);
			let t125 = words8(live);
			for j in 0..32 { if t125[j] != 0 { ((((t124[32 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(0u32); } }
			let t126 = x8;
			x8 = (x8).wrapping_add(1u32);
		}
		let t127: u64 = 24u64;
		let t128 = splat((t127) as u32);
		let t129 = add_r(lo(x0), t128);
		let t130 = clt_r(t129, lo(x0));
		let t131: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t130[r]));
		let t132 = cat_w(lo(t129), t131);
		let t133 = words16(t132);
		let t134 = words16(x3);
		let t135 = words8(live);
		for j in 0..32 { if t135[j] != 0 { ((((t133[32 + j] as u64) << 32 | t133[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t134[32 + j] as u64) << 32 | t134[j] as u64) as i64)); } }
		let t136: u64 = 32u64;
		let t137 = splat((t136) as u32);
		let t138 = add_r(lo(x0), t137);
		let t139 = clt_r(t138, lo(x0));
		let t140: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t139[r]));
		let t141 = cat_w(lo(t138), t140);
		let t142 = words16(t141);
		let t143 = words8(live);
		for j in 0..32 { if t143[j] != 0 { ((((t142[32 + j] as u64) << 32 | t142[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
		let t144: u64 = 40u64;
		let t145 = splat((t144) as u32);
		let t146 = add_r(lo(x0), t145);
		let t147 = clt_r(t146, lo(x0));
		let t148: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t147[r]));
		let t149 = cat_w(lo(t146), t148);
		let t150 = words16(t149);
		let t151 = words8(live);
		for j in 0..32 { if t151[j] != 0 { ((((t150[32 + j] as u64) << 32 | t150[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
		x9 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t152 = splat(x9);
			let t153 = clt_r(t152, x4);
			let t154 = and_r(t153, live);
			if !(any(&t154)) { break; }
			let t155: u64 = 32u64;
			let t156 = splat((t155) as u32);
			let t157 = add_r(lo(x0), t156);
			let t158 = clt_r(t157, lo(x0));
			let t159: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t158[r]));
			let t160 = cat_w(lo(t157), t159);
			let t161: [uint32x4_t; 8] = lo(t160);
			let t162: [uint32x4_t; 8] = hi(t160);
			let t163 = addrs(t161, t162, live);
			let mut t164 = [Z; 16];
			t164 = ldj_u64(|j| (t163[j] as *const u8) as *const u8);
			let t165: u64 = 1360u64;
			let t166 = splat((t165) as u32);
			let t167 = add_r(lo(x0), t166);
			let t168 = clt_r(t167, lo(x0));
			let t169: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t168[r]));
			let t170 = cat_w(lo(t167), t169);
			let t171: u64 = (((x9) as u64)).wrapping_mul(16u64);
			let t172 = splat((t171) as u32);
			let t173 = splat(((t171) >> 32) as u32);
			let t174 = add_r(lo(t170), t172);
			let t175 = clt_r(t174, lo(t170));
			let t176 = adc_r(hi(t170), t173, t175);
			let t177 = cat_w(lo(t174), t176);
			let t178: u64 = (1u64).wrapping_mul(8u64);
			let t179 = splat((t178) as u32);
			let t180 = splat(((t178) >> 32) as u32);
			let t181 = add_r(lo(t177), t179);
			let t182 = clt_r(t181, lo(t177));
			let t183 = adc_r(hi(t177), t180, t182);
			let t184 = cat_w(lo(t181), t183);
			let t185: [uint32x4_t; 8] = lo(t184);
			let t186: [uint32x4_t; 8] = hi(t184);
			let t187 = addrs(t185, t186, live);
			let mut t188 = [Z; 16];
			t188 = ldj_u64(|j| (t187[j] as *const u8) as *const u8);
			let t189: u64 = ((0i64) as u64);
			let t190 = splat((t189) as u32);
			let t191 = splat(((t189) >> 32) as u32);
			let t192 = lt64s_r(t190, t191, lo(t188), hi(t188));
			let mut t193 = [Z; 8];
			let t194 = and_r(live, t192);
			let t195 = bic_r(live, t192);
			{
				let t196 = splat(1u32);
				t193 = bsl_r(t194, t196, t193);
			}
			{
				let t197 = [Z; 8];
				t193 = bsl_r(t195, t197, t193);
			}
			let t198 = add_r(lo(t164), t193);
			let t199 = clt_r(t198, lo(t164));
			let t200: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t164[(r + 8)], Z, t199[r]));
			let t201 = cat_w(lo(t198), t200);
			let t202 = words16(t160);
			let t203 = words16(t201);
			let t204 = words8(live);
			for j in 0..32 { if t204[j] != 0 { ((((t202[32 + j] as u64) << 32 | t202[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t203[32 + j] as u64) << 32 | t203[j] as u64)); } }
			let t205: u64 = 1360u64;
			let t206 = splat((t205) as u32);
			let t207 = add_r(lo(x0), t206);
			let t208 = clt_r(t207, lo(x0));
			let t209: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t208[r]));
			let t210 = cat_w(lo(t207), t209);
			let t211: u64 = (((x9) as u64)).wrapping_mul(16u64);
			let t212 = splat((t211) as u32);
			let t213 = splat(((t211) >> 32) as u32);
			let t214 = add_r(lo(t210), t212);
			let t215 = clt_r(t214, lo(t210));
			let t216 = adc_r(hi(t210), t213, t215);
			let t217 = cat_w(lo(t214), t216);
			let t218: u64 = (1u64).wrapping_mul(8u64);
			let t219 = splat((t218) as u32);
			let t220 = splat(((t218) >> 32) as u32);
			let t221 = add_r(lo(t217), t219);
			let t222 = clt_r(t221, lo(t217));
			let t223 = adc_r(hi(t217), t220, t222);
			let t224 = cat_w(lo(t221), t223);
			let t225: [uint32x4_t; 8] = lo(t224);
			let t226: [uint32x4_t; 8] = hi(t224);
			let t227 = addrs(t225, t226, live);
			let mut t228 = [Z; 16];
			t228 = ldj_u64(|j| (t227[j] as *const u8) as *const u8);
			let t229: [uint32x4_t; 8] = lo(t228);
			let t230: u64 = 2384u64;
			let t231 = splat((t230) as u32);
			let t232 = add_r(lo(x0), t231);
			let t233 = clt_r(t232, lo(x0));
			let t234: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t233[r]));
			let t235 = cat_w(lo(t232), t234);
			let t236: u64 = 1360u64;
			let t237 = splat((t236) as u32);
			let t238 = add_r(lo(x0), t237);
			let t239 = clt_r(t238, lo(x0));
			let t240: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t239[r]));
			let t241 = cat_w(lo(t238), t240);
			let t242: u64 = (((x9) as u64)).wrapping_mul(16u64);
			let t243 = splat((t242) as u32);
			let t244 = splat(((t242) >> 32) as u32);
			let t245 = add_r(lo(t241), t243);
			let t246 = clt_r(t245, lo(t241));
			let t247 = adc_r(hi(t241), t244, t246);
			let t248 = cat_w(lo(t245), t247);
			let t249: u64 = (0u64).wrapping_mul(8u64);
			let t250 = splat((t249) as u32);
			let t251 = splat(((t249) >> 32) as u32);
			let t252 = add_r(lo(t248), t250);
			let t253 = clt_r(t252, lo(t248));
			let t254 = adc_r(hi(t248), t251, t253);
			let t255 = cat_w(lo(t252), t254);
			let t256: [uint32x4_t; 8] = lo(t255);
			let t257: [uint32x4_t; 8] = hi(t255);
			let t258 = addrs(t256, t257, live);
			let mut t259 = [Z; 16];
			t259 = ldj_u64(|j| (t258[j] as *const u8) as *const u8);
			let t260: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t259[r], x3[r]));
			let t261: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t259[r], x3[r]));
			let t262 = sbc_r(hi(t259), hi(x3), t260);
			let t263 = cat_w(t261, t262);
			let t264: [uint32x4_t; 8] = lo(t263);
			let t265: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t264[r]));
			let t266: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t264[r]));
			let t267 = cat_w(t265, t266);
			let t268: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t235[r], t267[r]));
			let t269 = clt_r(t268, lo(t235));
			let t270 = adc_r(hi(t235), hi(t267), t269);
			let t271 = cat_w(lo(t268), t270);
			let t272 = words16(t271);
			let t273 = words8(t229);
			let t274 = words8(live);
			for j in 0..32 { if t274[j] != 0 { ((((t272[32 + j] as u64) << 32 | t272[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t273[j]); } }
			let t275: u64 = 40u64;
			let t276 = splat((t275) as u32);
			let t277 = add_r(lo(x0), t276);
			let t278 = clt_r(t277, lo(x0));
			let t279: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t278[r]));
			let t280 = cat_w(lo(t277), t279);
			let t281: [uint32x4_t; 8] = lo(t280);
			let t282: [uint32x4_t; 8] = hi(t280);
			let t283 = addrs(t281, t282, live);
			let mut t284 = [Z; 16];
			t284 = ldj_u64(|j| (t283[j] as *const u8) as *const u8);
			let t285: u64 = 1360u64;
			let t286 = splat((t285) as u32);
			let t287 = add_r(lo(x0), t286);
			let t288 = clt_r(t287, lo(x0));
			let t289: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t288[r]));
			let t290 = cat_w(lo(t287), t289);
			let t291: u64 = (((x9) as u64)).wrapping_mul(16u64);
			let t292 = splat((t291) as u32);
			let t293 = splat(((t291) >> 32) as u32);
			let t294 = add_r(lo(t290), t292);
			let t295 = clt_r(t294, lo(t290));
			let t296 = adc_r(hi(t290), t293, t295);
			let t297 = cat_w(lo(t294), t296);
			let t298: u64 = (1u64).wrapping_mul(8u64);
			let t299 = splat((t298) as u32);
			let t300 = splat(((t298) >> 32) as u32);
			let t301 = add_r(lo(t297), t299);
			let t302 = clt_r(t301, lo(t297));
			let t303 = adc_r(hi(t297), t300, t302);
			let t304 = cat_w(lo(t301), t303);
			let t305: [uint32x4_t; 8] = lo(t304);
			let t306: [uint32x4_t; 8] = hi(t304);
			let t307 = addrs(t305, t306, live);
			let mut t308 = [Z; 16];
			t308 = ldj_u64(|j| (t307[j] as *const u8) as *const u8);
			let t309: u64 = 1360u64;
			let t310 = splat((t309) as u32);
			let t311 = add_r(lo(x0), t310);
			let t312 = clt_r(t311, lo(x0));
			let t313: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t312[r]));
			let t314 = cat_w(lo(t311), t313);
			let t315: u64 = (((x9) as u64)).wrapping_mul(16u64);
			let t316 = splat((t315) as u32);
			let t317 = splat(((t315) >> 32) as u32);
			let t318 = add_r(lo(t314), t316);
			let t319 = clt_r(t318, lo(t314));
			let t320 = adc_r(hi(t314), t317, t319);
			let t321 = cat_w(lo(t318), t320);
			let t322: u64 = (1u64).wrapping_mul(8u64);
			let t323 = splat((t322) as u32);
			let t324 = splat(((t322) >> 32) as u32);
			let t325 = add_r(lo(t321), t323);
			let t326 = clt_r(t325, lo(t321));
			let t327 = adc_r(hi(t321), t324, t326);
			let t328 = cat_w(lo(t325), t327);
			let t329: [uint32x4_t; 8] = lo(t328);
			let t330: [uint32x4_t; 8] = hi(t328);
			let t331 = addrs(t329, t330, live);
			let mut t332 = [Z; 16];
			t332 = ldj_u64(|j| (t331[j] as *const u8) as *const u8);
			let t333: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t308[r], t332[r]));
			let t334: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t308[r], t332[r]));
			let t335: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t333[r], t308[r], t332[(r + 8)]), t332[r], t308[(r + 8)]));
			let t336 = cat_w(t334, t335);
			let t337: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t284[r], t336[r]));
			let t338 = clt_r(t337, lo(t284));
			let t339 = adc_r(hi(t284), hi(t336), t338);
			let t340 = cat_w(lo(t337), t339);
			let t341 = words16(t280);
			let t342 = words16(t340);
			let t343 = words8(live);
			for j in 0..32 { if t343[j] != 0 { ((((t341[32 + j] as u64) << 32 | t341[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t342[32 + j] as u64) << 32 | t342[j] as u64)); } }
			let t344 = x9;
			x9 = (x9).wrapping_add(1u32);
		}
		let t345 = b42_lls_p(l, lid0, live, x0, x1, x2);
		let t346: u64 = 8u64;
		let t347 = splat((t346) as u32);
		let t348 = add_r(lo(x0), t347);
		let t349 = clt_r(t348, lo(x0));
		let t350: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t349[r]));
		let t351 = cat_w(lo(t348), t350);
		let t352 = words16(t351);
		let t353 = words8(live);
		for j in 0..32 { if t353[j] != 0 { ((((t352[32 + j] as u64) << 32 | t352[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(1u64); } }
		let t354: u64 = 16u64;
		let t355 = splat((t354) as u32);
		let t356 = add_r(lo(x0), t355);
		let t357 = clt_r(t356, lo(x0));
		let t358: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t357[r]));
		let t359 = cat_w(lo(t356), t358);
		let t360 = words16(t359);
		let t361 = words8(live);
		for j in 0..32 { if t361[j] != 0 { ((((t360[32 + j] as u64) << 32 | t360[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(18446744073709551615u64); } }
	} else {
		let t362 = and_r(x6, live);
		if any(&t362) {
			b44_l_p(l, lid0, live, x0);
			x10 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				let t363 = splat(x10);
				let t364 = clt_r(t363, x4);
				let t365 = and_r(t364, live);
				if !(any(&t365)) { break; }
				let t366: u64 = 1360u64;
				let t367 = splat((t366) as u32);
				let t368 = add_r(lo(x0), t367);
				let t369 = clt_r(t368, lo(x0));
				let t370: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t369[r]));
				let t371 = cat_w(lo(t368), t370);
				let t372: u64 = (((x10) as u64)).wrapping_mul(16u64);
				let t373 = splat((t372) as u32);
				let t374 = splat(((t372) >> 32) as u32);
				let t375 = add_r(lo(t371), t373);
				let t376 = clt_r(t375, lo(t371));
				let t377 = adc_r(hi(t371), t374, t376);
				let t378 = cat_w(lo(t375), t377);
				let t379: u64 = (0u64).wrapping_mul(8u64);
				let t380 = splat((t379) as u32);
				let t381 = splat(((t379) >> 32) as u32);
				let t382 = add_r(lo(t378), t380);
				let t383 = clt_r(t382, lo(t378));
				let t384 = adc_r(hi(t378), t381, t383);
				let t385 = cat_w(lo(t382), t384);
				let t386: [uint32x4_t; 8] = lo(t385);
				let t387: [uint32x4_t; 8] = hi(t385);
				let t388 = addrs(t386, t387, live);
				let mut t389 = [Z; 16];
				t389 = ldj_u64(|j| (t388[j] as *const u8) as *const u8);
				let t390: u64 = 1360u64;
				let t391 = splat((t390) as u32);
				let t392 = add_r(lo(x0), t391);
				let t393 = clt_r(t392, lo(x0));
				let t394: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t393[r]));
				let t395 = cat_w(lo(t392), t394);
				let t396: u64 = (((x10) as u64)).wrapping_mul(16u64);
				let t397 = splat((t396) as u32);
				let t398 = splat(((t396) >> 32) as u32);
				let t399 = add_r(lo(t395), t397);
				let t400 = clt_r(t399, lo(t395));
				let t401 = adc_r(hi(t395), t398, t400);
				let t402 = cat_w(lo(t399), t401);
				let t403: u64 = (1u64).wrapping_mul(8u64);
				let t404 = splat((t403) as u32);
				let t405 = splat(((t403) >> 32) as u32);
				let t406 = add_r(lo(t402), t404);
				let t407 = clt_r(t406, lo(t402));
				let t408 = adc_r(hi(t402), t405, t407);
				let t409 = cat_w(lo(t406), t408);
				let t410: [uint32x4_t; 8] = lo(t409);
				let t411: [uint32x4_t; 8] = hi(t409);
				let t412 = addrs(t410, t411, live);
				let mut t413 = [Z; 16];
				t413 = ldj_u64(|j| (t412[j] as *const u8) as *const u8);
				b45_lll_p(l, lid0, live, x0, t389, t413);
				let t414 = x10;
				x10 = (x10).wrapping_add(1u32);
			}
			let t415 = b38_lls_p(l, lid0, live, x0, x1, x2);
		} else {
			b39_l_p(l, lid0, live, x0);
			x11 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				let t416 = splat(x11);
				let t417 = clt_r(t416, x4);
				let t418 = and_r(t417, live);
				if !(any(&t418)) { break; }
				let t419: u64 = 1360u64;
				let t420 = splat((t419) as u32);
				let t421 = add_r(lo(x0), t420);
				let t422 = clt_r(t421, lo(x0));
				let t423: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t422[r]));
				let t424 = cat_w(lo(t421), t423);
				let t425: u64 = (((x11) as u64)).wrapping_mul(16u64);
				let t426 = splat((t425) as u32);
				let t427 = splat(((t425) >> 32) as u32);
				let t428 = add_r(lo(t424), t426);
				let t429 = clt_r(t428, lo(t424));
				let t430 = adc_r(hi(t424), t427, t429);
				let t431 = cat_w(lo(t428), t430);
				let t432: u64 = (0u64).wrapping_mul(8u64);
				let t433 = splat((t432) as u32);
				let t434 = splat(((t432) >> 32) as u32);
				let t435 = add_r(lo(t431), t433);
				let t436 = clt_r(t435, lo(t431));
				let t437 = adc_r(hi(t431), t434, t436);
				let t438 = cat_w(lo(t435), t437);
				let t439: [uint32x4_t; 8] = lo(t438);
				let t440: [uint32x4_t; 8] = hi(t438);
				let t441 = addrs(t439, t440, live);
				let mut t442 = [Z; 16];
				t442 = ldj_u64(|j| (t441[j] as *const u8) as *const u8);
				let t443: u64 = 1360u64;
				let t444 = splat((t443) as u32);
				let t445 = add_r(lo(x0), t444);
				let t446 = clt_r(t445, lo(x0));
				let t447: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t446[r]));
				let t448 = cat_w(lo(t445), t447);
				let t449: u64 = (((x11) as u64)).wrapping_mul(16u64);
				let t450 = splat((t449) as u32);
				let t451 = splat(((t449) >> 32) as u32);
				let t452 = add_r(lo(t448), t450);
				let t453 = clt_r(t452, lo(t448));
				let t454 = adc_r(hi(t448), t451, t453);
				let t455 = cat_w(lo(t452), t454);
				let t456: u64 = (1u64).wrapping_mul(8u64);
				let t457 = splat((t456) as u32);
				let t458 = splat(((t456) >> 32) as u32);
				let t459 = add_r(lo(t455), t457);
				let t460 = clt_r(t459, lo(t455));
				let t461 = adc_r(hi(t455), t458, t460);
				let t462 = cat_w(lo(t459), t461);
				let t463: [uint32x4_t; 8] = lo(t462);
				let t464: [uint32x4_t; 8] = hi(t462);
				let t465 = addrs(t463, t464, live);
				let mut t466 = [Z; 16];
				t466 = ldj_u64(|j| (t465[j] as *const u8) as *const u8);
				b40_lll_p(l, lid0, live, x0, t442, t466);
				let t467 = x11;
				x11 = (x11).wrapping_add(1u32);
			}
			b40_lls_p(l, lid0, live, x0, x1, x2);
			b41_l_p(l, lid0, live, x0);
		}
	}
}

/// `clif_rows_get`.
#[inline(always)]
unsafe fn b48_ssss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64, x2: u32, x3: u32) -> [uint32x4_t; 16] {
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = 0u64;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4).wrapping_add(8u64) as usize) as *const u32).read_unaligned();
	let t0 = b79_sss_p(l, lid0, live, x0, x4, x6);
	x8 = t0;
	let t1 = splat64(((x0) as usize as u64));
	let t2 = splat64(x8);
	let t3 = splat(x7);
	let t4 = splat(x5);
	let t5 = b80_llll_p(l, lid0, live, t1, t2, t3, t4);
	x9 = t5;
	res = x9;
	return res;
}

/// `clif_rows_get`.
#[inline(always)]
unsafe fn b48_ssss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64, x2: u32, x3: u32) -> [uint32x4_t; 16] {
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	x4 = 0u64;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4).wrapping_add(8u64) as usize) as *const u32).read_unaligned();
	let t0 = b79_sss_f(l, lid0, x0, x4, x6);
	x8 = t0;
	let t1 = splat64(((x0) as usize as u64));
	let t2 = splat64(x8);
	let t3 = splat(x7);
	let t4 = splat(x5);
	let t5 = b80_llll_p(l, lid0, splat(u32::MAX), t1, t2, t3, t4);
	x9 = t5;
	res = x9;
	return res;
}

/// `clif_rows_get`.
#[inline(always)]
unsafe fn b48_sssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = 0u64;
	x5 = 0u32;
	let t0 = [Z; 8];
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4).wrapping_add(8u64) as usize) as *const u32).read_unaligned();
	let t1 = b79_ssl_p(l, lid0, live, x0, x4, x6);
	x8 = t1;
	let t2 = splat64(((x0) as usize as u64));
	let t3 = splat(x7);
	let t4 = splat(x5);
	let t5 = b80_llll_p(l, lid0, live, t2, x8, t3, t4);
	x9 = t5;
	res = x9;
	return res;
}

/// `clif_rows_get`.
#[inline(always)]
unsafe fn b48_sssl_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	x4 = 0u64;
	x5 = 0u32;
	let t0 = [Z; 8];
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4).wrapping_add(8u64) as usize) as *const u32).read_unaligned();
	let t1 = b79_ssl_f(l, lid0, x0, x4, x6);
	x8 = t1;
	let t2 = splat64(((x0) as usize as u64));
	let t3 = splat(x7);
	let t4 = splat(x5);
	let t5 = b80_llll_p(l, lid0, splat(u32::MAX), t2, x8, t3, t4);
	x9 = t5;
	res = x9;
	return res;
}

/// `clif_rows_get`.
#[inline(always)]
unsafe fn b48_lsll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4: u64 = 0;
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = 0u64;
	let t0 = [Z; 8];
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1: u64 = (x4).wrapping_add(8u64);
	let t2 = splat((t1) as u32);
	let t3 = splat(((t1) >> 32) as u32);
	let t4 = add_r(lo(x0), t2);
	let t5 = clt_r(t4, lo(x0));
	let t6 = adc_r(hi(x0), t3, t5);
	let t7 = cat_w(lo(t4), t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9: [uint32x4_t; 8] = hi(t7);
	let t10 = addrs(t8, t9, live);
	let mut t11 = [Z; 8];
	t11 = ldj_u32(|j| (t10[j] as *const u8) as *const u8);
	x7 = t11;
	let t12 = b79_lsl_p(l, lid0, live, x0, x4, x6);
	x8 = t12;
	let t13 = b80_llll_p(l, lid0, live, x0, x8, x7, x5);
	x9 = t13;
	res = x9;
	return res;
}

/// `clif_rows_get`.
#[inline(always)]
unsafe fn b48_llll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t2: u64 = 8u64;
	let t3 = splat((t2) as u32);
	let t4 = add_r(lo(x4), t3);
	let t5 = clt_r(t4, lo(x4));
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t5[r]));
	let t7 = cat_w(lo(t4), t6);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t7[r]));
	let t9 = clt_r(t8, lo(x0));
	let t10 = adc_r(hi(x0), hi(t7), t9);
	let t11 = cat_w(lo(t8), t10);
	let t12: [uint32x4_t; 8] = lo(t11);
	let t13: [uint32x4_t; 8] = hi(t11);
	let t14 = addrs(t12, t13, live);
	let mut t15 = [Z; 8];
	t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	x7 = t15;
	let t16 = b79_lll_p(l, lid0, live, x0, x4, x6);
	x8 = t16;
	let t17 = b80_llll_p(l, lid0, live, x0, x8, x7, x5);
	x9 = t17;
	res = x9;
	return res;
}

/// `sk_label_remove`.
#[inline(always)]
unsafe fn b49_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = b43_l_p(l, lid0, live, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		return;
	}
	let t3 = b76_ll_p(l, lid0, live, x0, x1);
	x3 = t3;
	let t4: u64 = 18768u64;
	let t5 = splat((t4) as u32);
	let t6 = add_r(lo(x0), t5);
	let t7 = clt_r(t6, lo(x0));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t7[r]));
	let t9 = cat_w(lo(t6), t8);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t12 = cat_w(t10, t11);
	let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t9[r], t12[r]));
	let t14 = clt_r(t13, lo(t9));
	let t15 = adc_r(hi(t9), hi(t12), t14);
	let t16 = cat_w(lo(t13), t15);
	let t17: u64 = (1u64).wrapping_mul(8u64);
	let t18 = splat((t17) as u32);
	let t19 = splat(((t17) >> 32) as u32);
	let t20 = add_r(lo(t16), t18);
	let t21 = clt_r(t20, lo(t16));
	let t22 = adc_r(hi(t16), t19, t21);
	let t23 = cat_w(lo(t20), t22);
	let t24: [uint32x4_t; 8] = lo(t23);
	let t25: [uint32x4_t; 8] = hi(t23);
	let t26 = addrs(t24, t25, live);
	let mut t27 = [Z; 16];
	t27 = ldj_u64(|j| (t26[j] as *const u8) as *const u8);
	x4 = t27;
	let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x2[r], x2[(r + 8)], x4[r], x4[(r + 8)]));
	let mut t29 = [Z; 16];
	let t30 = and_r(live, t28);
	let t31 = bic_r(live, t28);
	{
		t29 = bsl_w(t30, x2, t29);
	}
	{
		t29 = bsl_w(t31, x4, t29);
	}
	x2 = t29;
	let t32: u64 = 18768u64;
	let t33 = splat((t32) as u32);
	let t34 = add_r(lo(x0), t33);
	let t35 = clt_r(t34, lo(x0));
	let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t35[r]));
	let t37 = cat_w(lo(t34), t36);
	let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t40 = cat_w(t38, t39);
	let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t37[r], t40[r]));
	let t42 = clt_r(t41, lo(t37));
	let t43 = adc_r(hi(t37), hi(t40), t42);
	let t44 = cat_w(lo(t41), t43);
	let t45: u64 = (0u64).wrapping_mul(8u64);
	let t46 = splat((t45) as u32);
	let t47 = splat(((t45) >> 32) as u32);
	let t48 = add_r(lo(t44), t46);
	let t49 = clt_r(t48, lo(t44));
	let t50 = adc_r(hi(t44), t47, t49);
	let t51 = cat_w(lo(t48), t50);
	let t52: [uint32x4_t; 8] = lo(t51);
	let t53: [uint32x4_t; 8] = hi(t51);
	let t54 = addrs(t52, t53, live);
	let mut t55 = [Z; 16];
	t55 = ldj_u64(|j| (t54[j] as *const u8) as *const u8);
	let t56: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t55[r], t55[(r + 8)], x1[r], x1[(r + 8)]));
	let t57 = mvn_r(t56);
	let t58: u64 = 0u64;
	let t59 = splat((t58) as u32);
	let t60: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x2[r], x2[(r + 8)], t59[r], Z));
	let t61 = orr_r(t57, t60);
	let t62 = and_r(t61, live);
	if any(&t62) {
		return;
	}
	let t63: u64 = 64u64;
	let t64 = splat((t63) as u32);
	let t65 = add_r(lo(x0), t64);
	let t66 = clt_r(t65, lo(x0));
	let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t66[r]));
	let t68 = cat_w(lo(t65), t67);
	let t69: [uint32x4_t; 8] = lo(t68);
	let t70: [uint32x4_t; 8] = hi(t68);
	let t71 = addrs(t69, t70, live);
	let mut t72 = [Z; 16];
	t72 = ldj_u64(|j| (t71[j] as *const u8) as *const u8);
	let t73: u64 = 2u64;
	let t74 = splat((t73) as u32);
	let t75 = mulhi_r(t74, lo(x4));
	let t76 = mul_r(t74, lo(x4));
	let t77 = mla_r(t75, t74, hi(x4));
	let t78 = cat_w(t76, t77);
	let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t78[r], x2[r]));
	let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t78[r], x2[r]));
	let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t79[r], t78[r], x2[(r + 8)]), x2[r], t78[(r + 8)]));
	let t82 = cat_w(t80, t81);
	let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x2[r], x2[r]));
	let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x2[r], x2[r]));
	let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t83[r], x2[r], x2[(r + 8)]), x2[r], x2[(r + 8)]));
	let t86 = cat_w(t84, t85);
	let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t82[r], t86[r]));
	let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t82[r], t86[r]));
	let t89 = sbc_r(hi(t82), hi(t86), t87);
	let t90 = cat_w(t88, t89);
	let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t72[r], t90[r]));
	let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t72[r], t90[r]));
	let t93 = sbc_r(hi(t72), hi(t90), t91);
	let t94 = cat_w(t92, t93);
	let t95 = words16(t68);
	let t96 = words16(t94);
	let t97 = words8(live);
	for j in 0..32 { if t97[j] != 0 { ((((t95[32 + j] as u64) << 32 | t95[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t96[32 + j] as u64) << 32 | t96[j] as u64)); } }
	let t98: u64 = 18768u64;
	let t99 = splat((t98) as u32);
	let t100 = add_r(lo(x0), t99);
	let t101 = clt_r(t100, lo(x0));
	let t102: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t101[r]));
	let t103 = cat_w(lo(t100), t102);
	let t104: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t105: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t106 = cat_w(t104, t105);
	let t107: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t103[r], t106[r]));
	let t108 = clt_r(t107, lo(t103));
	let t109 = adc_r(hi(t103), hi(t106), t108);
	let t110 = cat_w(lo(t107), t109);
	let t111: u64 = (1u64).wrapping_mul(8u64);
	let t112 = splat((t111) as u32);
	let t113 = splat(((t111) >> 32) as u32);
	let t114 = add_r(lo(t110), t112);
	let t115 = clt_r(t114, lo(t110));
	let t116 = adc_r(hi(t110), t113, t115);
	let t117 = cat_w(lo(t114), t116);
	let t118: [uint32x4_t; 8] = lo(t117);
	let t119: [uint32x4_t; 8] = hi(t117);
	let t120 = addrs(t118, t119, live);
	let mut t121 = [Z; 16];
	t121 = ldj_u64(|j| (t120[j] as *const u8) as *const u8);
	let t122: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t121[r], x2[r]));
	let t123: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t121[r], x2[r]));
	let t124 = sbc_r(hi(t121), hi(x2), t122);
	let t125 = cat_w(t123, t124);
	let t126 = words16(t117);
	let t127 = words16(t125);
	let t128 = words8(live);
	for j in 0..32 { if t128[j] != 0 { ((((t126[32 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t127[32 + j] as u64) << 32 | t127[j] as u64) as i64)); } }
	let t129: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x4[r], x4[(r + 8)], x2[r], x2[(r + 8)]));
	let t130 = and_r(t129, live);
	if any(&t130) {
		let t131: u64 = 72u64;
		let t132 = splat((t131) as u32);
		let t133 = add_r(lo(x0), t132);
		let t134 = clt_r(t133, lo(x0));
		let t135: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t134[r]));
		let t136 = cat_w(lo(t133), t135);
		let t137: [uint32x4_t; 8] = lo(t136);
		let t138: [uint32x4_t; 8] = hi(t136);
		let t139 = addrs(t137, t138, live);
		let mut t140 = [Z; 16];
		t140 = ldj_u64(|j| (t139[j] as *const u8) as *const u8);
		let t141 = t140;
		let t142: u64 = 1u64;
		let t143 = splat((t142) as u32);
		let t144 = add_r(lo(t140), t143);
		let t145 = clt_r(t144, lo(t140));
		let t146: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t140[(r + 8)], Z, t145[r]));
		let t147 = cat_w(lo(t144), t146);
		let t148 = words16(t136);
		let t149 = words16(t147);
		let t150 = words8(live);
		for j in 0..32 { if t150[j] != 0 { ((((t148[32 + j] as u64) << 32 | t148[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t149[32 + j] as u64) << 32 | t149[j] as u64)); } }
	}
}

/// `sk_label_remove`.
#[inline(always)]
unsafe fn b49_lll_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = b43_l_f(l, lid0, x1);
	let t1 = mvn_r(t0);
	if any(&t1) {
		return;
	}
	let t2 = b76_ll_f(l, lid0, x0, x1);
	x3 = t2;
	let t3: u64 = 18768u64;
	let t4 = splat((t3) as u32);
	let t5 = add_r(lo(x0), t4);
	let t6 = clt_r(t5, lo(x0));
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t6[r]));
	let t8 = cat_w(lo(t5), t7);
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t11 = cat_w(t9, t10);
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t8[r], t11[r]));
	let t13 = clt_r(t12, lo(t8));
	let t14 = adc_r(hi(t8), hi(t11), t13);
	let t15 = cat_w(lo(t12), t14);
	let t16: u64 = (1u64).wrapping_mul(8u64);
	let t17 = splat((t16) as u32);
	let t18 = splat(((t16) >> 32) as u32);
	let t19 = add_r(lo(t15), t17);
	let t20 = clt_r(t19, lo(t15));
	let t21 = adc_r(hi(t15), t18, t20);
	let t22 = cat_w(lo(t19), t21);
	let t23: [uint32x4_t; 8] = lo(t22);
	let t24: [uint32x4_t; 8] = hi(t22);
	let t25 = addrs(t23, t24, splat(u32::MAX));
	let mut t26 = [Z; 16];
	t26 = ldj_u64(|j| (t25[j] as *const u8) as *const u8);
	x4 = t26;
	let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x2[r], x2[(r + 8)], x4[r], x4[(r + 8)]));
	let mut t28 = [Z; 16];
	let t29 = mvn_r(t27);
	{
		t28 = bsl_w(t27, x2, t28);
	}
	{
		t28 = bsl_w(t29, x4, t28);
	}
	x2 = t28;
	let t30: u64 = 18768u64;
	let t31 = splat((t30) as u32);
	let t32 = add_r(lo(x0), t31);
	let t33 = clt_r(t32, lo(x0));
	let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t33[r]));
	let t35 = cat_w(lo(t32), t34);
	let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t37: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t38 = cat_w(t36, t37);
	let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t35[r], t38[r]));
	let t40 = clt_r(t39, lo(t35));
	let t41 = adc_r(hi(t35), hi(t38), t40);
	let t42 = cat_w(lo(t39), t41);
	let t43: u64 = (0u64).wrapping_mul(8u64);
	let t44 = splat((t43) as u32);
	let t45 = splat(((t43) >> 32) as u32);
	let t46 = add_r(lo(t42), t44);
	let t47 = clt_r(t46, lo(t42));
	let t48 = adc_r(hi(t42), t45, t47);
	let t49 = cat_w(lo(t46), t48);
	let t50: [uint32x4_t; 8] = lo(t49);
	let t51: [uint32x4_t; 8] = hi(t49);
	let t52 = addrs(t50, t51, splat(u32::MAX));
	let mut t53 = [Z; 16];
	t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
	let t54: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t53[r], t53[(r + 8)], x1[r], x1[(r + 8)]));
	let t55 = mvn_r(t54);
	let t56: u64 = 0u64;
	let t57 = splat((t56) as u32);
	let t58: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x2[r], x2[(r + 8)], t57[r], Z));
	let t59 = orr_r(t55, t58);
	if any(&t59) {
		return;
	}
	let t60: u64 = 64u64;
	let t61 = splat((t60) as u32);
	let t62 = add_r(lo(x0), t61);
	let t63 = clt_r(t62, lo(x0));
	let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t63[r]));
	let t65 = cat_w(lo(t62), t64);
	let t66: [uint32x4_t; 8] = lo(t65);
	let t67: [uint32x4_t; 8] = hi(t65);
	let t68 = addrs(t66, t67, splat(u32::MAX));
	let mut t69 = [Z; 16];
	t69 = ldj_u64(|j| (t68[j] as *const u8) as *const u8);
	let t70: u64 = 2u64;
	let t71 = splat((t70) as u32);
	let t72 = mulhi_r(t71, lo(x4));
	let t73 = mul_r(t71, lo(x4));
	let t74 = mla_r(t72, t71, hi(x4));
	let t75 = cat_w(t73, t74);
	let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t75[r], x2[r]));
	let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t75[r], x2[r]));
	let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t76[r], t75[r], x2[(r + 8)]), x2[r], t75[(r + 8)]));
	let t79 = cat_w(t77, t78);
	let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x2[r], x2[r]));
	let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x2[r], x2[r]));
	let t82: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t80[r], x2[r], x2[(r + 8)]), x2[r], x2[(r + 8)]));
	let t83 = cat_w(t81, t82);
	let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t79[r], t83[r]));
	let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t79[r], t83[r]));
	let t86 = sbc_r(hi(t79), hi(t83), t84);
	let t87 = cat_w(t85, t86);
	let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t69[r], t87[r]));
	let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t69[r], t87[r]));
	let t90 = sbc_r(hi(t69), hi(t87), t88);
	let t91 = cat_w(t89, t90);
	let t92 = words16(t65);
	let t93 = words16(t91);
	for j in 0..32 { { ((((t92[32 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t93[32 + j] as u64) << 32 | t93[j] as u64)); } }
	let t94: u64 = 18768u64;
	let t95 = splat((t94) as u32);
	let t96 = add_r(lo(x0), t95);
	let t97 = clt_r(t96, lo(x0));
	let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t97[r]));
	let t99 = cat_w(lo(t96), t98);
	let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t102 = cat_w(t100, t101);
	let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t99[r], t102[r]));
	let t104 = clt_r(t103, lo(t99));
	let t105 = adc_r(hi(t99), hi(t102), t104);
	let t106 = cat_w(lo(t103), t105);
	let t107: u64 = (1u64).wrapping_mul(8u64);
	let t108 = splat((t107) as u32);
	let t109 = splat(((t107) >> 32) as u32);
	let t110 = add_r(lo(t106), t108);
	let t111 = clt_r(t110, lo(t106));
	let t112 = adc_r(hi(t106), t109, t111);
	let t113 = cat_w(lo(t110), t112);
	let t114: [uint32x4_t; 8] = lo(t113);
	let t115: [uint32x4_t; 8] = hi(t113);
	let t116 = addrs(t114, t115, splat(u32::MAX));
	let mut t117 = [Z; 16];
	t117 = ldj_u64(|j| (t116[j] as *const u8) as *const u8);
	let t118: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t117[r], x2[r]));
	let t119: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t117[r], x2[r]));
	let t120 = sbc_r(hi(t117), hi(x2), t118);
	let t121 = cat_w(t119, t120);
	let t122 = words16(t113);
	let t123 = words16(t121);
	for j in 0..32 { { ((((t122[32 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t123[32 + j] as u64) << 32 | t123[j] as u64) as i64)); } }
	let t124: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x4[r], x4[(r + 8)], x2[r], x2[(r + 8)]));
	if any(&t124) {
		let t125: u64 = 72u64;
		let t126 = splat((t125) as u32);
		let t127 = add_r(lo(x0), t126);
		let t128 = clt_r(t127, lo(x0));
		let t129: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t128[r]));
		let t130 = cat_w(lo(t127), t129);
		let t131: [uint32x4_t; 8] = lo(t130);
		let t132: [uint32x4_t; 8] = hi(t130);
		let t133 = addrs(t131, t132, splat(u32::MAX));
		let mut t134 = [Z; 16];
		t134 = ldj_u64(|j| (t133[j] as *const u8) as *const u8);
		let t135 = t134;
		let t136: u64 = 1u64;
		let t137 = splat((t136) as u32);
		let t138 = add_r(lo(t134), t137);
		let t139 = clt_r(t138, lo(t134));
		let t140: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t134[(r + 8)], Z, t139[r]));
		let t141 = cat_w(lo(t138), t140);
		let t142 = words16(t130);
		let t143 = words16(t141);
		for j in 0..32 { { ((((t142[32 + j] as u64) << 32 | t142[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t143[32 + j] as u64) << 32 | t143[j] as u64)); } }
	}
}

/// `sk_page_remove`.
#[inline(always)]
unsafe fn b50_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = b78_ll_p(l, lid0, live, x0, x1);
	x3 = t0;
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x3, t1);
	let t3 = and_r(t2, live);
	if any(&t3) {
		return;
	}
	let t4: u64 = 2384u64;
	let t5 = splat((t4) as u32);
	let t6 = add_r(lo(x0), t5);
	let t7 = clt_r(t6, lo(x0));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t7[r]));
	let t9 = cat_w(lo(t6), t8);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t12 = cat_w(t10, t11);
	let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t9[r], t12[r]));
	let t14 = clt_r(t13, lo(t9));
	let t15 = adc_r(hi(t9), hi(t12), t14);
	let t16 = cat_w(lo(t13), t15);
	let t17: [uint32x4_t; 8] = lo(t16);
	let t18: [uint32x4_t; 8] = hi(t16);
	let t19 = addrs(t17, t18, live);
	let mut t20 = [Z; 8];
	t20 = ldj_u32(|j| (t19[j] as *const u8) as *const u8);
	let t21 = cat_w(lo(t20), [Z; 8]);
	x4 = t21;
	let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x2[r], x2[(r + 8)], x4[r], x4[(r + 8)]));
	let mut t23 = [Z; 16];
	let t24 = and_r(live, t22);
	let t25 = bic_r(live, t22);
	{
		t23 = bsl_w(t24, x2, t23);
	}
	{
		t23 = bsl_w(t25, x4, t23);
	}
	x2 = t23;
	let t26: u64 = 0u64;
	let t27 = splat((t26) as u32);
	let t28: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x2[r], x2[(r + 8)], t27[r], Z));
	let t29 = and_r(t28, live);
	if any(&t29) {
		return;
	}
	let t30: u64 = 40u64;
	let t31 = splat((t30) as u32);
	let t32 = add_r(lo(x0), t31);
	let t33 = clt_r(t32, lo(x0));
	let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t33[r]));
	let t35 = cat_w(lo(t32), t34);
	let t36: [uint32x4_t; 8] = lo(t35);
	let t37: [uint32x4_t; 8] = hi(t35);
	let t38 = addrs(t36, t37, live);
	let mut t39 = [Z; 16];
	t39 = ldj_u64(|j| (t38[j] as *const u8) as *const u8);
	let t40: u64 = 2u64;
	let t41 = splat((t40) as u32);
	let t42 = mulhi_r(t41, lo(x4));
	let t43 = mul_r(t41, lo(x4));
	let t44 = mla_r(t42, t41, hi(x4));
	let t45 = cat_w(t43, t44);
	let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t45[r], x2[r]));
	let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t45[r], x2[r]));
	let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t46[r], t45[r], x2[(r + 8)]), x2[r], t45[(r + 8)]));
	let t49 = cat_w(t47, t48);
	let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x2[r], x2[r]));
	let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x2[r], x2[r]));
	let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t50[r], x2[r], x2[(r + 8)]), x2[r], x2[(r + 8)]));
	let t53 = cat_w(t51, t52);
	let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t49[r], t53[r]));
	let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t49[r], t53[r]));
	let t56 = sbc_r(hi(t49), hi(t53), t54);
	let t57 = cat_w(t55, t56);
	let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t39[r], t57[r]));
	let t59: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t39[r], t57[r]));
	let t60 = sbc_r(hi(t39), hi(t57), t58);
	let t61 = cat_w(t59, t60);
	let t62 = words16(t35);
	let t63 = words16(t61);
	let t64 = words8(live);
	for j in 0..32 { if t64[j] != 0 { ((((t62[32 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t63[32 + j] as u64) << 32 | t63[j] as u64)); } }
	let t65: u64 = 2384u64;
	let t66 = splat((t65) as u32);
	let t67 = add_r(lo(x0), t66);
	let t68 = clt_r(t67, lo(x0));
	let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t68[r]));
	let t70 = cat_w(lo(t67), t69);
	let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t73 = cat_w(t71, t72);
	let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t70[r], t73[r]));
	let t75 = clt_r(t74, lo(t70));
	let t76 = adc_r(hi(t70), hi(t73), t75);
	let t77 = cat_w(lo(t74), t76);
	let t78: [uint32x4_t; 8] = lo(t77);
	let t79: [uint32x4_t; 8] = hi(t77);
	let t80 = addrs(t78, t79, live);
	let mut t81 = [Z; 8];
	t81 = ldj_u32(|j| (t80[j] as *const u8) as *const u8);
	let t82: [uint32x4_t; 8] = lo(x2);
	let t83 = sub_r(t81, t82);
	let t84 = words16(t77);
	let t85 = words8(t83);
	let t86 = words8(live);
	for j in 0..32 { if t86[j] != 0 { ((((t84[32 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t85[j]); } }
	let t87: u64 = 2384u64;
	let t88 = splat((t87) as u32);
	let t89 = add_r(lo(x0), t88);
	let t90 = clt_r(t89, lo(x0));
	let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t90[r]));
	let t92 = cat_w(lo(t89), t91);
	let t93: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t94: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t95 = cat_w(t93, t94);
	let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t92[r], t95[r]));
	let t97 = clt_r(t96, lo(t92));
	let t98 = adc_r(hi(t92), hi(t95), t97);
	let t99 = cat_w(lo(t96), t98);
	let t100: [uint32x4_t; 8] = lo(t99);
	let t101: [uint32x4_t; 8] = hi(t99);
	let t102 = addrs(t100, t101, live);
	let mut t103 = [Z; 8];
	t103 = ldj_u32(|j| (t102[j] as *const u8) as *const u8);
	let t104 = [Z; 8];
	let t105 = ceq_r(t103, t104);
	let t106 = and_r(t105, live);
	if any(&t106) {
		let t107: u64 = 32u64;
		let t108 = splat((t107) as u32);
		let t109 = add_r(lo(x0), t108);
		let t110 = clt_r(t109, lo(x0));
		let t111: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t110[r]));
		let t112 = cat_w(lo(t109), t111);
		let t113: [uint32x4_t; 8] = lo(t112);
		let t114: [uint32x4_t; 8] = hi(t112);
		let t115 = addrs(t113, t114, live);
		let mut t116 = [Z; 16];
		t116 = ldj_u64(|j| (t115[j] as *const u8) as *const u8);
		let t117 = t116;
		let t118: u64 = 1u64;
		let t119 = splat((t118) as u32);
		let t120 = clt_r(lo(t116), t119);
		let t121 = sub_r(lo(t116), t119);
		let t122: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t116[(r + 8)], Z, t120[r]));
		let t123 = cat_w(t121, t122);
		let t124 = words16(t112);
		let t125 = words16(t123);
		let t126 = words8(live);
		for j in 0..32 { if t126[j] != 0 { ((((t124[32 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t125[32 + j] as u64) << 32 | t125[j] as u64)); } }
	}
}

/// `sk_page_remove`.
#[inline(always)]
unsafe fn b50_lll_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = b78_ll_f(l, lid0, x0, x1);
	x3 = t0;
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x3, t1);
	if any(&t2) {
		return;
	}
	let t3: u64 = 2384u64;
	let t4 = splat((t3) as u32);
	let t5 = add_r(lo(x0), t4);
	let t6 = clt_r(t5, lo(x0));
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t6[r]));
	let t8 = cat_w(lo(t5), t7);
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t11 = cat_w(t9, t10);
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t8[r], t11[r]));
	let t13 = clt_r(t12, lo(t8));
	let t14 = adc_r(hi(t8), hi(t11), t13);
	let t15 = cat_w(lo(t12), t14);
	let t16: [uint32x4_t; 8] = lo(t15);
	let t17: [uint32x4_t; 8] = hi(t15);
	let t18 = addrs(t16, t17, splat(u32::MAX));
	let mut t19 = [Z; 8];
	t19 = ldj_u32(|j| (t18[j] as *const u8) as *const u8);
	let t20 = cat_w(lo(t19), [Z; 8]);
	x4 = t20;
	let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x2[r], x2[(r + 8)], x4[r], x4[(r + 8)]));
	let mut t22 = [Z; 16];
	let t23 = mvn_r(t21);
	{
		t22 = bsl_w(t21, x2, t22);
	}
	{
		t22 = bsl_w(t23, x4, t22);
	}
	x2 = t22;
	let t24: u64 = 0u64;
	let t25 = splat((t24) as u32);
	let t26: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x2[r], x2[(r + 8)], t25[r], Z));
	if any(&t26) {
		return;
	}
	let t27: u64 = 40u64;
	let t28 = splat((t27) as u32);
	let t29 = add_r(lo(x0), t28);
	let t30 = clt_r(t29, lo(x0));
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t30[r]));
	let t32 = cat_w(lo(t29), t31);
	let t33: [uint32x4_t; 8] = lo(t32);
	let t34: [uint32x4_t; 8] = hi(t32);
	let t35 = addrs(t33, t34, splat(u32::MAX));
	let mut t36 = [Z; 16];
	t36 = ldj_u64(|j| (t35[j] as *const u8) as *const u8);
	let t37: u64 = 2u64;
	let t38 = splat((t37) as u32);
	let t39 = mulhi_r(t38, lo(x4));
	let t40 = mul_r(t38, lo(x4));
	let t41 = mla_r(t39, t38, hi(x4));
	let t42 = cat_w(t40, t41);
	let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t42[r], x2[r]));
	let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t42[r], x2[r]));
	let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t43[r], t42[r], x2[(r + 8)]), x2[r], t42[(r + 8)]));
	let t46 = cat_w(t44, t45);
	let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x2[r], x2[r]));
	let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x2[r], x2[r]));
	let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t47[r], x2[r], x2[(r + 8)]), x2[r], x2[(r + 8)]));
	let t50 = cat_w(t48, t49);
	let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t46[r], t50[r]));
	let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t46[r], t50[r]));
	let t53 = sbc_r(hi(t46), hi(t50), t51);
	let t54 = cat_w(t52, t53);
	let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t36[r], t54[r]));
	let t56: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t36[r], t54[r]));
	let t57 = sbc_r(hi(t36), hi(t54), t55);
	let t58 = cat_w(t56, t57);
	let t59 = words16(t32);
	let t60 = words16(t58);
	for j in 0..32 { { ((((t59[32 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t60[32 + j] as u64) << 32 | t60[j] as u64)); } }
	let t61: u64 = 2384u64;
	let t62 = splat((t61) as u32);
	let t63 = add_r(lo(x0), t62);
	let t64 = clt_r(t63, lo(x0));
	let t65: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t64[r]));
	let t66 = cat_w(lo(t63), t65);
	let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t69 = cat_w(t67, t68);
	let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t66[r], t69[r]));
	let t71 = clt_r(t70, lo(t66));
	let t72 = adc_r(hi(t66), hi(t69), t71);
	let t73 = cat_w(lo(t70), t72);
	let t74: [uint32x4_t; 8] = lo(t73);
	let t75: [uint32x4_t; 8] = hi(t73);
	let t76 = addrs(t74, t75, splat(u32::MAX));
	let mut t77 = [Z; 8];
	t77 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
	let t78: [uint32x4_t; 8] = lo(x2);
	let t79 = sub_r(t77, t78);
	let t80 = words16(t73);
	let t81 = words8(t79);
	for j in 0..32 { { ((((t80[32 + j] as u64) << 32 | t80[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t81[j]); } }
	let t82: u64 = 2384u64;
	let t83 = splat((t82) as u32);
	let t84 = add_r(lo(x0), t83);
	let t85 = clt_r(t84, lo(x0));
	let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t85[r]));
	let t87 = cat_w(lo(t84), t86);
	let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t90 = cat_w(t88, t89);
	let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t87[r], t90[r]));
	let t92 = clt_r(t91, lo(t87));
	let t93 = adc_r(hi(t87), hi(t90), t92);
	let t94 = cat_w(lo(t91), t93);
	let t95: [uint32x4_t; 8] = lo(t94);
	let t96: [uint32x4_t; 8] = hi(t94);
	let t97 = addrs(t95, t96, splat(u32::MAX));
	let mut t98 = [Z; 8];
	t98 = ldj_u32(|j| (t97[j] as *const u8) as *const u8);
	let t99 = [Z; 8];
	let t100 = ceq_r(t98, t99);
	if any(&t100) {
		let t101: u64 = 32u64;
		let t102 = splat((t101) as u32);
		let t103 = add_r(lo(x0), t102);
		let t104 = clt_r(t103, lo(x0));
		let t105: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t104[r]));
		let t106 = cat_w(lo(t103), t105);
		let t107: [uint32x4_t; 8] = lo(t106);
		let t108: [uint32x4_t; 8] = hi(t106);
		let t109 = addrs(t107, t108, splat(u32::MAX));
		let mut t110 = [Z; 16];
		t110 = ldj_u64(|j| (t109[j] as *const u8) as *const u8);
		let t111 = t110;
		let t112: u64 = 1u64;
		let t113 = splat((t112) as u32);
		let t114 = clt_r(lo(t110), t113);
		let t115 = sub_r(lo(t110), t113);
		let t116: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t110[(r + 8)], Z, t114[r]));
		let t117 = cat_w(t115, t116);
		let t118 = words16(t106);
		let t119 = words16(t117);
		for j in 0..32 { { ((((t118[32 + j] as u64) << 32 | t118[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t119[32 + j] as u64) << 32 | t119[j] as u64)); } }
	}
}

/// `sk_few_remove`.
#[inline(always)]
unsafe fn b51_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1: u64 = 16u64;
		let t2 = splat((t1) as u32);
		let t3 = add_r(lo(x0), t2);
		let t4 = clt_r(t3, lo(x0));
		let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t4[r]));
		let t6 = cat_w(lo(t3), t5);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8: [uint32x4_t; 8] = hi(t6);
		let t9 = addrs(t7, t8, t0);
		let mut t10 = [Z; 16];
		t10 = ldj_u64(|j| (t9[j] as *const u8) as *const u8);
		let t11: u64 = ((x3) as u64);
		let t12 = splat((t11) as u32);
		let t13 = splat(((t11) >> 32) as u32);
		let t14 = lt64_r(t12, t13, lo(t10), hi(t10));
		t0 = and_r(t0, t14);
		if !(any(&t0)) { break; }
		let mut t15 = [Z; 8];
		let t16: u64 = 1360u64;
		let t17 = splat((t16) as u32);
		let t18 = add_r(lo(x0), t17);
		let t19 = clt_r(t18, lo(x0));
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t19[r]));
		let t21 = cat_w(lo(t18), t20);
		let t22: u64 = (((x3) as u64)).wrapping_mul(16u64);
		let t23 = splat((t22) as u32);
		let t24 = splat(((t22) >> 32) as u32);
		let t25 = add_r(lo(t21), t23);
		let t26 = clt_r(t25, lo(t21));
		let t27 = adc_r(hi(t21), t24, t26);
		let t28 = cat_w(lo(t25), t27);
		let t29: u64 = (0u64).wrapping_mul(8u64);
		let t30 = splat((t29) as u32);
		let t31 = splat(((t29) >> 32) as u32);
		let t32 = add_r(lo(t28), t30);
		let t33 = clt_r(t32, lo(t28));
		let t34 = adc_r(hi(t28), t31, t33);
		let t35 = cat_w(lo(t32), t34);
		let t36: [uint32x4_t; 8] = lo(t35);
		let t37: [uint32x4_t; 8] = hi(t35);
		let t38 = addrs(t36, t37, t0);
		let mut t39 = [Z; 16];
		t39 = ldj_u64(|j| (t38[j] as *const u8) as *const u8);
		let t40: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t39[r], t39[(r + 8)], x1[r], x1[(r + 8)]));
		let t41 = mvn_r(t40);
		let t42 = and_r(t41, t0);
		if any(&t42) {
			t15 = orr_r(t15, t0);
		}
		let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t15[r]));
		if any(&t43) {
			let t44: u64 = 1360u64;
			let t45 = splat((t44) as u32);
			let t46 = add_r(lo(x0), t45);
			let t47 = clt_r(t46, lo(x0));
			let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t47[r]));
			let t49 = cat_w(lo(t46), t48);
			let t50: u64 = (((x3) as u64)).wrapping_mul(16u64);
			let t51 = splat((t50) as u32);
			let t52 = splat(((t50) >> 32) as u32);
			let t53 = add_r(lo(t49), t51);
			let t54 = clt_r(t53, lo(t49));
			let t55 = adc_r(hi(t49), t52, t54);
			let t56 = cat_w(lo(t53), t55);
			let t57: u64 = (1u64).wrapping_mul(8u64);
			let t58 = splat((t57) as u32);
			let t59 = splat(((t57) >> 32) as u32);
			let t60 = add_r(lo(t56), t58);
			let t61 = clt_r(t60, lo(t56));
			let t62 = adc_r(hi(t56), t59, t61);
			let t63 = cat_w(lo(t60), t62);
			let t64: [uint32x4_t; 8] = lo(t63);
			let t65: [uint32x4_t; 8] = hi(t63);
			let t66 = addrs(t64, t65, t0);
			let mut t67 = [Z; 16];
			t67 = ldj_u64(|j| (t66[j] as *const u8) as *const u8);
			let t68: u64 = ((0i64) as u64);
			let t69 = splat((t68) as u32);
			let t70 = splat(((t68) >> 32) as u32);
			let t71 = lt64s_r(t69, t70, lo(t67), hi(t67));
			let t72 = mvn_r(t71);
			let t73 = and_r(t72, t0);
			if any(&t73) {
				let t74 = splat64(((((-1i32) as i64)) as u64));
				res = bsl_w(t0, t74, res);
				live = bic_r(live, t0);
			}
			let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t15[r]));
			if any(&t75) {
				let t76: u64 = 1360u64;
				let t77 = splat((t76) as u32);
				let t78 = add_r(lo(x0), t77);
				let t79 = clt_r(t78, lo(x0));
				let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t79[r]));
				let t81 = cat_w(lo(t78), t80);
				let t82: u64 = (((x3) as u64)).wrapping_mul(16u64);
				let t83 = splat((t82) as u32);
				let t84 = splat(((t82) >> 32) as u32);
				let t85 = add_r(lo(t81), t83);
				let t86 = clt_r(t85, lo(t81));
				let t87 = adc_r(hi(t81), t84, t86);
				let t88 = cat_w(lo(t85), t87);
				let t89: u64 = (1u64).wrapping_mul(8u64);
				let t90 = splat((t89) as u32);
				let t91 = splat(((t89) >> 32) as u32);
				let t92 = add_r(lo(t88), t90);
				let t93 = clt_r(t92, lo(t88));
				let t94 = adc_r(hi(t88), t91, t93);
				let t95 = cat_w(lo(t92), t94);
				let t96: [uint32x4_t; 8] = lo(t95);
				let t97: [uint32x4_t; 8] = hi(t95);
				let t98 = addrs(t96, t97, t0);
				let mut t99 = [Z; 16];
				t99 = ldj_u64(|j| (t98[j] as *const u8) as *const u8);
				let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t99[r], x2[r]));
				let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t99[r], x2[r]));
				let t102 = sbc_r(hi(t99), hi(x2), t100);
				let t103 = cat_w(t101, t102);
				let t104: u64 = ((0i64) as u64);
				let t105 = splat((t104) as u32);
				let t106 = splat(((t104) >> 32) as u32);
				let t107 = lt64s_r(t105, t106, lo(t103), hi(t103));
				let mut t108 = [Z; 16];
				let t109 = and_r(t0, t107);
				let t110 = bic_r(t0, t107);
				{
					let t111: u64 = 1360u64;
					let t112 = splat((t111) as u32);
					let t113 = add_r(lo(x0), t112);
					let t114 = clt_r(t113, lo(x0));
					let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t114[r]));
					let t116 = cat_w(lo(t113), t115);
					let t117: u64 = (((x3) as u64)).wrapping_mul(16u64);
					let t118 = splat((t117) as u32);
					let t119 = splat(((t117) >> 32) as u32);
					let t120 = add_r(lo(t116), t118);
					let t121 = clt_r(t120, lo(t116));
					let t122 = adc_r(hi(t116), t119, t121);
					let t123 = cat_w(lo(t120), t122);
					let t124: u64 = (1u64).wrapping_mul(8u64);
					let t125 = splat((t124) as u32);
					let t126 = splat(((t124) >> 32) as u32);
					let t127 = add_r(lo(t123), t125);
					let t128 = clt_r(t127, lo(t123));
					let t129 = adc_r(hi(t123), t126, t128);
					let t130 = cat_w(lo(t127), t129);
					let t131: [uint32x4_t; 8] = lo(t130);
					let t132: [uint32x4_t; 8] = hi(t130);
					let t133 = addrs(t131, t132, t109);
					let mut t134 = [Z; 16];
					t134 = ldj_u64(|j| (t133[j] as *const u8) as *const u8);
					let t135: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t134[r], x2[r]));
					let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t134[r], x2[r]));
					let t137 = sbc_r(hi(t134), hi(x2), t135);
					let t138 = cat_w(t136, t137);
					t108 = bsl_w(t109, t138, t108);
				}
				{
					let t139 = splat64(((0i64) as u64));
					t108 = bsl_w(t110, t139, t108);
				}
				let t140: u64 = 1360u64;
				let t141 = splat((t140) as u32);
				let t142 = add_r(lo(x0), t141);
				let t143 = clt_r(t142, lo(x0));
				let t144: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t143[r]));
				let t145 = cat_w(lo(t142), t144);
				let t146: u64 = (((x3) as u64)).wrapping_mul(16u64);
				let t147 = splat((t146) as u32);
				let t148 = splat(((t146) >> 32) as u32);
				let t149 = add_r(lo(t145), t147);
				let t150 = clt_r(t149, lo(t145));
				let t151 = adc_r(hi(t145), t148, t150);
				let t152 = cat_w(lo(t149), t151);
				let t153: u64 = (1u64).wrapping_mul(8u64);
				let t154 = splat((t153) as u32);
				let t155 = splat(((t153) >> 32) as u32);
				let t156 = add_r(lo(t152), t154);
				let t157 = clt_r(t156, lo(t152));
				let t158 = adc_r(hi(t152), t155, t157);
				let t159 = cat_w(lo(t156), t158);
				let t160 = words16(t159);
				let t161 = words16(t108);
				let t162 = words8(t0);
				for j in 0..32 { if t162[j] != 0 { ((((t160[32 + j] as u64) << 32 | t160[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t161[32 + j] as u64) << 32 | t161[j] as u64) as i64)); } }
				let t163: u64 = 1360u64;
				let t164 = splat((t163) as u32);
				let t165 = add_r(lo(x0), t164);
				let t166 = clt_r(t165, lo(x0));
				let t167: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t166[r]));
				let t168 = cat_w(lo(t165), t167);
				let t169: u64 = (((x3) as u64)).wrapping_mul(16u64);
				let t170 = splat((t169) as u32);
				let t171 = splat(((t169) >> 32) as u32);
				let t172 = add_r(lo(t168), t170);
				let t173 = clt_r(t172, lo(t168));
				let t174 = adc_r(hi(t168), t171, t173);
				let t175 = cat_w(lo(t172), t174);
				let t176: u64 = (1u64).wrapping_mul(8u64);
				let t177 = splat((t176) as u32);
				let t178 = splat(((t176) >> 32) as u32);
				let t179 = add_r(lo(t175), t177);
				let t180 = clt_r(t179, lo(t175));
				let t181 = adc_r(hi(t175), t178, t180);
				let t182 = cat_w(lo(t179), t181);
				let t183: [uint32x4_t; 8] = lo(t182);
				let t184: [uint32x4_t; 8] = hi(t182);
				let t185 = addrs(t183, t184, t0);
				let mut t186 = [Z; 16];
				t186 = ldj_u64(|j| (t185[j] as *const u8) as *const u8);
				res = bsl_w(t0, t186, res);
				live = bic_r(live, t0);
			}
		}
		let t187 = and_r(t0, live);
		let t188 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t189 = splat64(((((-1i32) as i64)) as u64));
		res = bsl_w(live, t189, res);
		return res;
	}
	res
}

/// `sk_few_remove`.
#[inline(always)]
unsafe fn b51_lll_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	x3 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1: u64 = 16u64;
		let t2 = splat((t1) as u32);
		let t3 = add_r(lo(x0), t2);
		let t4 = clt_r(t3, lo(x0));
		let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t4[r]));
		let t6 = cat_w(lo(t3), t5);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8: [uint32x4_t; 8] = hi(t6);
		let t9 = addrs(t7, t8, t0);
		let mut t10 = [Z; 16];
		t10 = ldj_u64(|j| (t9[j] as *const u8) as *const u8);
		let t11: u64 = ((x3) as u64);
		let t12 = splat((t11) as u32);
		let t13 = splat(((t11) >> 32) as u32);
		let t14 = lt64_r(t12, t13, lo(t10), hi(t10));
		t0 = and_r(t0, t14);
		if !(any(&t0)) { break; }
		let mut t15 = [Z; 8];
		let t16: u64 = 1360u64;
		let t17 = splat((t16) as u32);
		let t18 = add_r(lo(x0), t17);
		let t19 = clt_r(t18, lo(x0));
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t19[r]));
		let t21 = cat_w(lo(t18), t20);
		let t22: u64 = (((x3) as u64)).wrapping_mul(16u64);
		let t23 = splat((t22) as u32);
		let t24 = splat(((t22) >> 32) as u32);
		let t25 = add_r(lo(t21), t23);
		let t26 = clt_r(t25, lo(t21));
		let t27 = adc_r(hi(t21), t24, t26);
		let t28 = cat_w(lo(t25), t27);
		let t29: u64 = (0u64).wrapping_mul(8u64);
		let t30 = splat((t29) as u32);
		let t31 = splat(((t29) >> 32) as u32);
		let t32 = add_r(lo(t28), t30);
		let t33 = clt_r(t32, lo(t28));
		let t34 = adc_r(hi(t28), t31, t33);
		let t35 = cat_w(lo(t32), t34);
		let t36: [uint32x4_t; 8] = lo(t35);
		let t37: [uint32x4_t; 8] = hi(t35);
		let t38 = addrs(t36, t37, t0);
		let mut t39 = [Z; 16];
		t39 = ldj_u64(|j| (t38[j] as *const u8) as *const u8);
		let t40: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t39[r], t39[(r + 8)], x1[r], x1[(r + 8)]));
		let t41 = mvn_r(t40);
		let t42 = and_r(t41, t0);
		if any(&t42) {
			t15 = orr_r(t15, t0);
		}
		let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t15[r]));
		if any(&t43) {
			let t44: u64 = 1360u64;
			let t45 = splat((t44) as u32);
			let t46 = add_r(lo(x0), t45);
			let t47 = clt_r(t46, lo(x0));
			let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t47[r]));
			let t49 = cat_w(lo(t46), t48);
			let t50: u64 = (((x3) as u64)).wrapping_mul(16u64);
			let t51 = splat((t50) as u32);
			let t52 = splat(((t50) >> 32) as u32);
			let t53 = add_r(lo(t49), t51);
			let t54 = clt_r(t53, lo(t49));
			let t55 = adc_r(hi(t49), t52, t54);
			let t56 = cat_w(lo(t53), t55);
			let t57: u64 = (1u64).wrapping_mul(8u64);
			let t58 = splat((t57) as u32);
			let t59 = splat(((t57) >> 32) as u32);
			let t60 = add_r(lo(t56), t58);
			let t61 = clt_r(t60, lo(t56));
			let t62 = adc_r(hi(t56), t59, t61);
			let t63 = cat_w(lo(t60), t62);
			let t64: [uint32x4_t; 8] = lo(t63);
			let t65: [uint32x4_t; 8] = hi(t63);
			let t66 = addrs(t64, t65, t0);
			let mut t67 = [Z; 16];
			t67 = ldj_u64(|j| (t66[j] as *const u8) as *const u8);
			let t68: u64 = ((0i64) as u64);
			let t69 = splat((t68) as u32);
			let t70 = splat(((t68) >> 32) as u32);
			let t71 = lt64s_r(t69, t70, lo(t67), hi(t67));
			let t72 = mvn_r(t71);
			let t73 = and_r(t72, t0);
			if any(&t73) {
				let t74 = splat64(((((-1i32) as i64)) as u64));
				res = bsl_w(t0, t74, res);
				live = bic_r(live, t0);
			}
			let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t15[r]));
			if any(&t75) {
				let t76: u64 = 1360u64;
				let t77 = splat((t76) as u32);
				let t78 = add_r(lo(x0), t77);
				let t79 = clt_r(t78, lo(x0));
				let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t79[r]));
				let t81 = cat_w(lo(t78), t80);
				let t82: u64 = (((x3) as u64)).wrapping_mul(16u64);
				let t83 = splat((t82) as u32);
				let t84 = splat(((t82) >> 32) as u32);
				let t85 = add_r(lo(t81), t83);
				let t86 = clt_r(t85, lo(t81));
				let t87 = adc_r(hi(t81), t84, t86);
				let t88 = cat_w(lo(t85), t87);
				let t89: u64 = (1u64).wrapping_mul(8u64);
				let t90 = splat((t89) as u32);
				let t91 = splat(((t89) >> 32) as u32);
				let t92 = add_r(lo(t88), t90);
				let t93 = clt_r(t92, lo(t88));
				let t94 = adc_r(hi(t88), t91, t93);
				let t95 = cat_w(lo(t92), t94);
				let t96: [uint32x4_t; 8] = lo(t95);
				let t97: [uint32x4_t; 8] = hi(t95);
				let t98 = addrs(t96, t97, t0);
				let mut t99 = [Z; 16];
				t99 = ldj_u64(|j| (t98[j] as *const u8) as *const u8);
				let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t99[r], x2[r]));
				let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t99[r], x2[r]));
				let t102 = sbc_r(hi(t99), hi(x2), t100);
				let t103 = cat_w(t101, t102);
				let t104: u64 = ((0i64) as u64);
				let t105 = splat((t104) as u32);
				let t106 = splat(((t104) >> 32) as u32);
				let t107 = lt64s_r(t105, t106, lo(t103), hi(t103));
				let mut t108 = [Z; 16];
				let t109 = and_r(t0, t107);
				let t110 = bic_r(t0, t107);
				{
					let t111: u64 = 1360u64;
					let t112 = splat((t111) as u32);
					let t113 = add_r(lo(x0), t112);
					let t114 = clt_r(t113, lo(x0));
					let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t114[r]));
					let t116 = cat_w(lo(t113), t115);
					let t117: u64 = (((x3) as u64)).wrapping_mul(16u64);
					let t118 = splat((t117) as u32);
					let t119 = splat(((t117) >> 32) as u32);
					let t120 = add_r(lo(t116), t118);
					let t121 = clt_r(t120, lo(t116));
					let t122 = adc_r(hi(t116), t119, t121);
					let t123 = cat_w(lo(t120), t122);
					let t124: u64 = (1u64).wrapping_mul(8u64);
					let t125 = splat((t124) as u32);
					let t126 = splat(((t124) >> 32) as u32);
					let t127 = add_r(lo(t123), t125);
					let t128 = clt_r(t127, lo(t123));
					let t129 = adc_r(hi(t123), t126, t128);
					let t130 = cat_w(lo(t127), t129);
					let t131: [uint32x4_t; 8] = lo(t130);
					let t132: [uint32x4_t; 8] = hi(t130);
					let t133 = addrs(t131, t132, t109);
					let mut t134 = [Z; 16];
					t134 = ldj_u64(|j| (t133[j] as *const u8) as *const u8);
					let t135: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t134[r], x2[r]));
					let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t134[r], x2[r]));
					let t137 = sbc_r(hi(t134), hi(x2), t135);
					let t138 = cat_w(t136, t137);
					t108 = bsl_w(t109, t138, t108);
				}
				{
					let t139 = splat64(((0i64) as u64));
					t108 = bsl_w(t110, t139, t108);
				}
				let t140: u64 = 1360u64;
				let t141 = splat((t140) as u32);
				let t142 = add_r(lo(x0), t141);
				let t143 = clt_r(t142, lo(x0));
				let t144: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t143[r]));
				let t145 = cat_w(lo(t142), t144);
				let t146: u64 = (((x3) as u64)).wrapping_mul(16u64);
				let t147 = splat((t146) as u32);
				let t148 = splat(((t146) >> 32) as u32);
				let t149 = add_r(lo(t145), t147);
				let t150 = clt_r(t149, lo(t145));
				let t151 = adc_r(hi(t145), t148, t150);
				let t152 = cat_w(lo(t149), t151);
				let t153: u64 = (1u64).wrapping_mul(8u64);
				let t154 = splat((t153) as u32);
				let t155 = splat(((t153) >> 32) as u32);
				let t156 = add_r(lo(t152), t154);
				let t157 = clt_r(t156, lo(t152));
				let t158 = adc_r(hi(t152), t155, t157);
				let t159 = cat_w(lo(t156), t158);
				let t160 = words16(t159);
				let t161 = words16(t108);
				let t162 = words8(t0);
				for j in 0..32 { if t162[j] != 0 { ((((t160[32 + j] as u64) << 32 | t160[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t161[32 + j] as u64) << 32 | t161[j] as u64) as i64)); } }
				let t163: u64 = 1360u64;
				let t164 = splat((t163) as u32);
				let t165 = add_r(lo(x0), t164);
				let t166 = clt_r(t165, lo(x0));
				let t167: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t166[r]));
				let t168 = cat_w(lo(t165), t167);
				let t169: u64 = (((x3) as u64)).wrapping_mul(16u64);
				let t170 = splat((t169) as u32);
				let t171 = splat(((t169) >> 32) as u32);
				let t172 = add_r(lo(t168), t170);
				let t173 = clt_r(t172, lo(t168));
				let t174 = adc_r(hi(t168), t171, t173);
				let t175 = cat_w(lo(t172), t174);
				let t176: u64 = (1u64).wrapping_mul(8u64);
				let t177 = splat((t176) as u32);
				let t178 = splat(((t176) >> 32) as u32);
				let t179 = add_r(lo(t175), t177);
				let t180 = clt_r(t179, lo(t175));
				let t181 = adc_r(hi(t175), t178, t180);
				let t182 = cat_w(lo(t179), t181);
				let t183: [uint32x4_t; 8] = lo(t182);
				let t184: [uint32x4_t; 8] = hi(t182);
				let t185 = addrs(t183, t184, t0);
				let mut t186 = [Z; 16];
				t186 = ldj_u64(|j| (t185[j] as *const u8) as *const u8);
				res = bsl_w(t0, t186, res);
				live = bic_r(live, t0);
			}
		}
		let t187 = and_r(t0, live);
		let t188 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t189 = splat64(((((-1i32) as i64)) as u64));
		res = bsl_w(live, t189, res);
		return res;
	}
	res
}

/// `sk_register`.
#[inline(always)]
unsafe fn b52_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 32u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if ((x2) > (0u32)) { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2: u64 = 51536u64;
		let t3 = splat((t2) as u32);
		let t4 = add_r(lo(x0), t3);
		let t5 = clt_r(t4, lo(x0));
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t5[r]));
		let t7 = cat_w(lo(t4), t6);
		let t8: u64 = ((((((x1).wrapping_mul(32u32)).wrapping_add(x2)).wrapping_sub(1u32)) as u64)).wrapping_mul(4u64);
		let t9 = splat((t8) as u32);
		let t10 = splat(((t8) >> 32) as u32);
		let t11 = add_r(lo(t7), t9);
		let t12 = clt_r(t11, lo(t7));
		let t13 = adc_r(hi(t7), t10, t12);
		let t14 = cat_w(lo(t11), t13);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16: [uint32x4_t; 8] = hi(t14);
		let t17 = addrs(t15, t16, t0);
		let mut t18 = [Z; 8];
		t18 = ldj_u32(|j| (t17[j] as *const u8) as *const u8);
		let t19 = [Z; 8];
		let t20 = cgt_r(t18, t19);
		let t21 = and_r(t20, t0);
		if any(&t21) {
			let t22 = splat(((((x2) as u8)) as u32));
			res = bsl_r(t0, t22, res);
			live = bic_r(live, t0);
		}
		let t23 = and_r(t0, live);
		let t24 = x2;
		x2 = (x2).wrapping_sub(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t25 = splat(((0u8) as u32));
		res = bsl_r(live, t25, res);
		return res;
	}
	res
}

/// `sk_register`.
#[inline(always)]
unsafe fn b52_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 32u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if ((x2) > (0u32)) { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2: u64 = 51536u64;
		let t3 = splat((t2) as u32);
		let t4 = add_r(lo(x0), t3);
		let t5 = clt_r(t4, lo(x0));
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t5[r]));
		let t7 = cat_w(lo(t4), t6);
		let t8 = splat(32u32);
		let t9 = mul_r(x1, t8);
		let t10 = splat(x2);
		let t11 = add_r(t9, t10);
		let t12 = splat(1u32);
		let t13 = sub_r(t11, t12);
		let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t13[r]));
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t13[r]));
		let t16 = cat_w(t14, t15);
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t7[r], t16[r]));
		let t18 = clt_r(t17, lo(t7));
		let t19 = adc_r(hi(t7), hi(t16), t18);
		let t20 = cat_w(lo(t17), t19);
		let t21: [uint32x4_t; 8] = lo(t20);
		let t22: [uint32x4_t; 8] = hi(t20);
		let t23 = addrs(t21, t22, t0);
		let mut t24 = [Z; 8];
		t24 = ldj_u32(|j| (t23[j] as *const u8) as *const u8);
		let t25 = [Z; 8];
		let t26 = cgt_r(t24, t25);
		let t27 = and_r(t26, t0);
		if any(&t27) {
			let t28 = splat(((((x2) as u8)) as u32));
			res = bsl_r(t0, t28, res);
			live = bic_r(live, t0);
		}
		let t29 = and_r(t0, live);
		let t30 = x2;
		x2 = (x2).wrapping_sub(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t31 = splat(((0u8) as u32));
		res = bsl_r(live, t31, res);
		return res;
	}
	res
}

/// `sk_register`.
#[inline(always)]
unsafe fn b52_ll_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	x2 = 32u32;
	loop {
		// Full rounds: every lane goes on.
		if !(((x2) > (0u32))) { break; }
		let t0: u64 = 51536u64;
		let t1 = splat((t0) as u32);
		let t2 = add_r(lo(x0), t1);
		let t3 = clt_r(t2, lo(x0));
		let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t3[r]));
		let t5 = cat_w(lo(t2), t4);
		let t6 = splat(32u32);
		let t7 = mul_r(x1, t6);
		let t8 = splat(x2);
		let t9 = add_r(t7, t8);
		let t10 = splat(1u32);
		let t11 = sub_r(t9, t10);
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t11[r]));
		let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t11[r]));
		let t14 = cat_w(t12, t13);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t5[r], t14[r]));
		let t16 = clt_r(t15, lo(t5));
		let t17 = adc_r(hi(t5), hi(t14), t16);
		let t18 = cat_w(lo(t15), t17);
		let t19: [uint32x4_t; 8] = lo(t18);
		let t20: [uint32x4_t; 8] = hi(t18);
		let t21 = addrs(t19, t20, splat(u32::MAX));
		let mut t22 = [Z; 8];
		t22 = ldj_u32(|j| (t21[j] as *const u8) as *const u8);
		let t23 = [Z; 8];
		let t24 = cgt_r(t22, t23);
		if any(&t24) {
			let t25 = splat(((((x2) as u8)) as u32));
			res = t25;
			return res;
		}
		let t26 = x2;
		x2 = (x2).wrapping_sub(1u32);
	}
	let mut t27 = live;
	loop {
		// Lanes part: each its own rounds.
		let t28 = splat(if ((x2) > (0u32)) { u32::MAX } else { 0 });
		t27 = and_r(t27, t28);
		if !(any(&t27)) { break; }
		let t29: u64 = 51536u64;
		let t30 = splat((t29) as u32);
		let t31 = add_r(lo(x0), t30);
		let t32 = clt_r(t31, lo(x0));
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t32[r]));
		let t34 = cat_w(lo(t31), t33);
		let t35 = splat(32u32);
		let t36 = mul_r(x1, t35);
		let t37 = splat(x2);
		let t38 = add_r(t36, t37);
		let t39 = splat(1u32);
		let t40 = sub_r(t38, t39);
		let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t40[r]));
		let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t40[r]));
		let t43 = cat_w(t41, t42);
		let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t34[r], t43[r]));
		let t45 = clt_r(t44, lo(t34));
		let t46 = adc_r(hi(t34), hi(t43), t45);
		let t47 = cat_w(lo(t44), t46);
		let t48: [uint32x4_t; 8] = lo(t47);
		let t49: [uint32x4_t; 8] = hi(t47);
		let t50 = addrs(t48, t49, t27);
		let mut t51 = [Z; 8];
		t51 = ldj_u32(|j| (t50[j] as *const u8) as *const u8);
		let t52 = [Z; 8];
		let t53 = cgt_r(t51, t52);
		let t54 = and_r(t53, t27);
		if any(&t54) {
			let t55 = splat(((((x2) as u8)) as u32));
			res = bsl_r(t27, t55, res);
			live = bic_r(live, t27);
		}
		let t56 = and_r(t27, live);
		let t57 = x2;
		x2 = (x2).wrapping_sub(1u32);
		t27 = and_r(t27, live);
	}
	if any(&live) {
		let t58 = splat(((0u8) as u32));
		res = bsl_r(live, t58, res);
		return res;
	}
	res
}

/// `layer_get`.
#[inline(always)]
unsafe fn b53_ai64ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 64);
	b81_ls_p(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	let t5 = b82_lll_p(l, lid0, live, t4, x1, x2);
	res = t5;
	return res;
}

/// `layer_get`.
#[inline(always)]
unsafe fn b53_ai64ll_f(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = iota(x0i);
	let t1 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t0, 64);
	b81_ls_f(l, lid0, t1, 1u32);
	let t2 = ld_u64(x0b as *const u8, t0, 64);
	let t3 = b82_lll_f(l, lid0, t2, x1, x2);
	res = t3;
	return res;
}

/// `state_owner`.
#[inline(always)]
unsafe fn b54_ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if ((x3) != (4294967295u32)) { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = b10_ss_p(l, lid0, t0, x0, x3);
		x4_32 = (t2.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
		x4_36 = (t2.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
		x4_40 = (t2.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
		let t3 = splat(x4_32);
		let t4 = cge_r(x2, t3);
		let t5 = and_r(t4, t0);
		if any(&t5) {
			let t6 = splat(x4_36);
			let t7 = clt_r(x2, t6);
			let mut t8 = [Z; 8];
			let t9 = and_r(t0, t7);
			let t10 = bic_r(t0, t7);
			{
				let t11 = splat(x3);
				t8 = bsl_r(t9, t11, t8);
			}
			{
				let t12 = splat(4294967295u32);
				t8 = bsl_r(t10, t12, t8);
			}
			res = bsl_r(t0, t8, res);
			live = bic_r(live, t0);
		}
		let t13 = and_r(t0, live);
		if any(&t13) {
			x3 = x4_40;
		}
		let t14 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t15 = splat(4294967295u32);
		res = bsl_r(live, t15, res);
		return res;
	}
	res
}

/// `state_owner`.
#[inline(always)]
unsafe fn b54_ssl_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	x3 = x1;
	loop {
		// Full rounds: every lane goes on.
		if !(((x3) != (4294967295u32))) { break; }
		let t0 = b10_ss_f(l, lid0, x0, x3);
		x4_32 = (t0.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
		x4_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
		x4_40 = (t0.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
		let t1 = splat(x4_32);
		let t2 = cge_r(x2, t1);
		if any(&t2) {
			let t3 = splat(x4_36);
			let t4 = clt_r(x2, t3);
			let mut t5 = [Z; 8];
			let t6 = mvn_r(t4);
			{
				let t7 = splat(x3);
				t5 = bsl_r(t4, t7, t5);
			}
			{
				let t8 = splat(4294967295u32);
				t5 = bsl_r(t6, t8, t5);
			}
			res = t5;
			return res;
		}
		x3 = x4_40;
	}
	let mut t9 = live;
	loop {
		// Lanes part: each its own rounds.
		let t10 = splat(if ((x3) != (4294967295u32)) { u32::MAX } else { 0 });
		t9 = and_r(t9, t10);
		if !(any(&t9)) { break; }
		let t11 = b10_ss_p(l, lid0, t9, x0, x3);
		x4_32 = (t11.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
		x4_36 = (t11.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
		x4_40 = (t11.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
		let t12 = splat(x4_32);
		let t13 = cge_r(x2, t12);
		let t14 = and_r(t13, t9);
		if any(&t14) {
			let t15 = splat(x4_36);
			let t16 = clt_r(x2, t15);
			let mut t17 = [Z; 8];
			let t18 = and_r(t9, t16);
			let t19 = bic_r(t9, t16);
			{
				let t20 = splat(x3);
				t17 = bsl_r(t18, t20, t17);
			}
			{
				let t21 = splat(4294967295u32);
				t17 = bsl_r(t19, t21, t17);
			}
			res = bsl_r(t9, t17, res);
			live = bic_r(live, t9);
		}
		let t22 = and_r(t9, live);
		if any(&t22) {
			x3 = x4_40;
		}
		let t23 = and_r(t9, live);
		t9 = and_r(t9, live);
	}
	if any(&live) {
		let t24 = splat(4294967295u32);
		res = bsl_r(live, t24, res);
		return res;
	}
	res
}

/// `sk_vlen`.
#[inline(always)]
unsafe fn b55_s_f(l: &Launch, lid0: u32, mut x0: u64) -> u32 {
	let mut x1: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x1 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x0) >= (128u64))) { break; }
		let t0 = x1;
		x1 = (x1).wrapping_add(1u32);
		x0 = (x0).wrapping_shr((7u64) as u32);
	}
	res = x1;
	return res;
}

/// `sk_vlen`.
#[inline(always)]
unsafe fn b55_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16]) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0: u64 = 128u64;
		let t1 = splat((t0) as u32);
		let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x0[r], x0[(r + 8)], t1[r], Z));
		let t3 = mvn_r(t2);
		let t4 = and_r(t3, live);
		if !(any(&t4)) { break; }
		let t5 = x1;
		x1 = (x1).wrapping_add(1u32);
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x0[r]), vshlq_n_u32::<25>(x0[(r + 8)])));
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x0[(r + 8)]));
		let t8 = cat_w(t6, t7);
		x0 = t8;
	}
	res = x1;
	return res;
}

/// `sk_vlen`.
#[inline(always)]
unsafe fn b55_l_f(l: &Launch, lid0: u32, mut x0: [uint32x4_t; 16]) -> u32 {
	let mut x1: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x1 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0: u64 = 128u64;
		let t1 = splat((t0) as u32);
		let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x0[r], x0[(r + 8)], t1[r], Z));
		let t3 = mvn_r(t2);
		if !(any(&t3)) { break; }
		let t4 = x1;
		x1 = (x1).wrapping_add(1u32);
		let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x0[r]), vshlq_n_u32::<25>(x0[(r + 8)])));
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x0[(r + 8)]));
		let t7 = cat_w(t5, t6);
		x0 = t7;
	}
	res = x1;
	return res;
}

/// `sk_vlen`.
#[inline(always)]
unsafe fn b55_al1_f(l: &Launch, lid0: u32, x0b: *const u8, x0i: [uint32x4_t; 8]) -> u32 {
	let t0: [uint32x4_t; 8] = lo(x0i);
	let t1: u64 = ((x0b) as usize as u64);
	let t2 = splat((t1) as u32);
	let t3 = splat(((t1) >> 32) as u32);
	let t4 = add_r(t2, t0);
	let t5 = clt_r(t4, t2);
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t3[r], Z, t5[r]));
	let t7 = cat_w(lo(t4), t6);
	let t8 = cat_w(lo(t7), hi(t7));
	let mut x0_w: [uint32x4_t; 16] = t8;
	let mut x1: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x1 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t9: u64 = 128u64;
		let t10 = splat((t9) as u32);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x0_w[r], x0_w[(r + 8)], t10[r], Z));
		let t12 = mvn_r(t11);
		if !(any(&t12)) { break; }
		let t13 = x1;
		x1 = (x1).wrapping_add(1u32);
		let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x0_w[r]), vshlq_n_u32::<25>(x0_w[(r + 8)])));
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x0_w[(r + 8)]));
		let t16 = cat_w(t14, t15);
		x0_w = t16;
	}
	res = x1;
	return res;
}

/// `sk_vput`.
#[inline(always)]
unsafe fn b56_ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, mut x1: u32, mut x2: [uint32x4_t; 16]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	loop {
		// Rounds of one condition: every lane goes on.
		let t0: u64 = 128u64;
		let t1 = splat((t0) as u32);
		let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x2[r], x2[(r + 8)], t1[r], Z));
		let t3 = mvn_r(t2);
		let t4 = and_r(t3, live);
		if !(any(&t4)) { break; }
		let t5: u64 = 128u64;
		let t6 = splat((t5) as u32);
		let t7 = orr_r(lo(x2), t6);
		let t8 = cat_w(t7, hi(x2));
		let t9: [uint32x4_t; 8] = lo(t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t9[r], vdupq_n_u32(255)));
		let t11 = x1;
		x1 = (x1).wrapping_add(1u32);
		let t12 = words8(t10);
		let t13 = bits(&live);
		if t13 != 0 { let j = 31 - t13.leading_zeros() as usize; (x0.wrapping_add(((t11) as u64) as usize) as *mut u8).write_unaligned(((t12[j]) as u8)); }
		let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x2[r]), vshlq_n_u32::<25>(x2[(r + 8)])));
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x2[(r + 8)]));
		let t16 = cat_w(t14, t15);
		x2 = t16;
	}
	let t17: [uint32x4_t; 8] = lo(x2);
	let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t17[r], vdupq_n_u32(255)));
	let t19 = x1;
	x1 = (x1).wrapping_add(1u32);
	let t20 = words8(t18);
	let t21 = bits(&live);
	if t21 != 0 { let j = 31 - t21.leading_zeros() as usize; (x0.wrapping_add(((t19) as u64) as usize) as *mut u8).write_unaligned(((t20[j]) as u8)); }
	res = x1;
	return res;
}

/// `sk_zigzag`.
#[inline(always)]
unsafe fn b57_s_f(l: &Launch, lid0: u32, x0: i64) -> u64 {
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	res = (((((x0).wrapping_shl((1i64) as u32)) ^ ((x0).wrapping_shr((63i64) as u32)))) as u64);
	return res;
}

/// `sk_zigzag`.
#[inline(always)]
unsafe fn b57_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = vdupq_n_s32(((((1i64) as u32)) & 63) as i32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], t0));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x0[(r + 8)], t0), vshlq_u32(x0[r], vsubq_s32(t0, vdupq_n_s32(32)))));
	let t3 = cat_w(t1, t2);
	let t4 = vdupq_n_s32(((((63i64) as u32)) & 63) as i32);
	let t5: [uint32x4_t; 8] = [vcgeq_s32(t4, vdupq_n_s32(32)), vcgeq_s32(t4, vdupq_n_s32(32)), vcgeq_s32(t4, vdupq_n_s32(32)), vcgeq_s32(t4, vdupq_n_s32(32)), vcgeq_s32(t4, vdupq_n_s32(32)), vcgeq_s32(t4, vdupq_n_s32(32)), vcgeq_s32(t4, vdupq_n_s32(32)), vcgeq_s32(t4, vdupq_n_s32(32))];
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(t5[r], vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x0[(r + 8)]), vsubq_s32(vdupq_n_s32(32), t4))), vorrq_u32(vshlq_u32(x0[r], vnegq_s32(t4)), vshlq_u32(x0[(r + 8)], vsubq_s32(vdupq_n_s32(32), t4)))));
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x0[(r + 8)]), vnegq_s32(t4))));
	let t8 = cat_w(t6, t7);
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(t3[r], t8[r]));
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(t3[(r + 8)], t8[(r + 8)]));
	let t11 = cat_w(t9, t10);
	res = t11;
	return res;
}

/// `ukl_tg_exclusive_sum`.
#[inline(always)]
unsafe fn b58_lisr8_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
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
		let t4 = b83_llp7_f(l, lid0, x0, x4, &mut x8);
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
	let t9 = b84_ll_f(l, lid0, x0, x4);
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
		let t22 = b84_ll_f(l, lid0, x11, x4);
		x12 = t22;
		let t23 = sub_r(x12, x11);
		let t24 = b86_ll_f(l, lid0, t23, x5);
		let t25 = add_r(t24, x10);
		let t26 = sub_r(t25, x0);
		x7_0 = t26;
		let t27 = b87_ls_f(l, lid0, x12, 31u32);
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


/// `sk_vlen`.
#[inline(always)]
unsafe fn b59_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(1u32);
	x1 = t0;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words16(x0);
				let mut x0_j: u64 = ((t4[32 + j] as u64) << 32 | t4[j] as u64);
				let t5 = words8(x1);
				let mut x1_j: u32 = t5[j];
				loop {
					if !(((x0_j) >= (128u64))) { break; }
					let t6 = x1_j;
					x1_j = (x1_j).wrapping_add(1u32);
					x0_j = (x0_j).wrapping_shr((7u64) as u32);
				}
				let mut t7 = words16(x0);
				t7[j] = x0_j as u32;
				t7[32 + j] = (x0_j as u64 >> 32) as u32;
				x0 = regs16(t7);
				let mut t8 = words8(x1);
				t8[j] = x1_j as u32;
				x1 = regs8(t8);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t9: u64 = 128u64;
		let t10 = splat((t9) as u32);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x0[r], x0[(r + 8)], t10[r], Z));
		let t12 = mvn_r(t11);
		t1 = and_r(t1, t12);
		if !(any(&t1)) { break; }
		let t13 = x1;
		x1 = sub_r(x1, t1);
		let t14 = and_r(t1, live);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x0[r]), vshlq_n_u32::<25>(x0[(r + 8)])));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x0[(r + 8)]));
		let t17 = cat_w(t15, t16);
		x0 = t17;
	}
	res = x1;
	return res;
}

/// `sk_vlen`.
#[inline(always)]
unsafe fn b59_al1_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let t0: [uint32x4_t; 8] = lo(x0i);
	let t1: u64 = ((x0b) as usize as u64);
	let t2 = splat((t1) as u32);
	let t3 = splat(((t1) >> 32) as u32);
	let t4 = add_r(t2, t0);
	let t5 = clt_r(t4, t2);
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t3[r], Z, t5[r]));
	let t7 = cat_w(lo(t4), t6);
	let t8 = cat_w(lo(t7), hi(t7));
	let mut x0_w: [uint32x4_t; 16] = t8;
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	let t9 = splat(1u32);
	x1 = t9;
	let mut t10 = live;
	loop {
		let t11 = bits(&t10);
		if t11.count_ones() <= 2 {
			let mut t12 = t11;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = words16(x0_w);
				let mut x0_w_j: u64 = ((t13[32 + j] as u64) << 32 | t13[j] as u64);
				let t14 = words8(x1);
				let mut x1_j: u32 = t14[j];
				loop {
					if !(((x0_w_j) >= (128u64))) { break; }
					let t15 = x1_j;
					x1_j = (x1_j).wrapping_add(1u32);
					x0_w_j = (x0_w_j).wrapping_shr((7u64) as u32);
				}
				let mut t16 = words16(x0_w);
				t16[j] = x0_w_j as u32;
				t16[32 + j] = (x0_w_j as u64 >> 32) as u32;
				x0_w = regs16(t16);
				let mut t17 = words8(x1);
				t17[j] = x1_j as u32;
				x1 = regs8(t17);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t18: u64 = 128u64;
		let t19 = splat((t18) as u32);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x0_w[r], x0_w[(r + 8)], t19[r], Z));
		let t21 = mvn_r(t20);
		t10 = and_r(t10, t21);
		if !(any(&t10)) { break; }
		let t22 = x1;
		x1 = sub_r(x1, t10);
		let t23 = and_r(t10, live);
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x0_w[r]), vshlq_n_u32::<25>(x0_w[(r + 8)])));
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x0_w[(r + 8)]));
		let t26 = cat_w(t24, t25);
		x0_w = t26;
	}
	res = x1;
	return res;
}

/// `sk_vput`.
#[inline(always)]
unsafe fn b60_sll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, mut x1: [uint32x4_t; 8], mut x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1: u64 = 128u64;
		let t2 = splat((t1) as u32);
		let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x2[r], x2[(r + 8)], t2[r], Z));
		let t4 = mvn_r(t3);
		t0 = and_r(t0, t4);
		if !(any(&t0)) { break; }
		let t5: u64 = 128u64;
		let t6 = splat((t5) as u32);
		let t7 = orr_r(lo(x2), t6);
		let t8 = cat_w(t7, hi(x2));
		let t9: [uint32x4_t; 8] = lo(t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t9[r], vdupq_n_u32(255)));
		let t11 = x1;
		x1 = sub_r(x1, t0);
		let t12 = words8(t11);
		stj_u8(t0, t10, |j| (x0 as *mut u8).add(t12[j] as usize * 1));
		let t13 = and_r(t0, live);
		let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x2[r]), vshlq_n_u32::<25>(x2[(r + 8)])));
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x2[(r + 8)]));
		let t16 = cat_w(t14, t15);
		x2 = bsl_w(t13, t16, x2);
	}
	let t17: [uint32x4_t; 8] = lo(x2);
	let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t17[r], vdupq_n_u32(255)));
	let t19 = splat(1u32);
	let t20 = add_r(x1, t19);
	let t21 = x1;
	x1 = t20;
	let t22 = words8(t21);
	stj_u8(live, t18, |j| (x0 as *mut u8).add(t22[j] as usize * 1));
	res = x1;
	return res;
}

/// `sk_vput`.
#[inline(always)]
unsafe fn b60_slal1_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, mut x1: [uint32x4_t; 8], x2b: *const u8, x2i: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let t0: [uint32x4_t; 8] = lo(x2i);
	let t1: u64 = ((x2b) as usize as u64);
	let t2 = splat((t1) as u32);
	let t3 = splat(((t1) >> 32) as u32);
	let t4 = add_r(t2, t0);
	let t5 = clt_r(t4, t2);
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t3[r], Z, t5[r]));
	let t7 = cat_w(lo(t4), t6);
	let t8 = cat_w(lo(t7), hi(t7));
	let mut x2_w: [uint32x4_t; 16] = t8;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t9 = live;
	loop {
		// Lanes part: each its own rounds.
		let t10: u64 = 128u64;
		let t11 = splat((t10) as u32);
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x2_w[r], x2_w[(r + 8)], t11[r], Z));
		let t13 = mvn_r(t12);
		t9 = and_r(t9, t13);
		if !(any(&t9)) { break; }
		let t14: u64 = 128u64;
		let t15 = splat((t14) as u32);
		let t16 = orr_r(lo(x2_w), t15);
		let t17 = cat_w(t16, hi(x2_w));
		let t18: [uint32x4_t; 8] = lo(t17);
		let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t18[r], vdupq_n_u32(255)));
		let t20 = x1;
		x1 = sub_r(x1, t9);
		let t21 = words8(t20);
		stj_u8(t9, t19, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22 = and_r(t9, live);
		let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x2_w[r]), vshlq_n_u32::<25>(x2_w[(r + 8)])));
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x2_w[(r + 8)]));
		let t25 = cat_w(t23, t24);
		x2_w = bsl_w(t22, t25, x2_w);
	}
	let t26: [uint32x4_t; 8] = lo(x2_w);
	let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t26[r], vdupq_n_u32(255)));
	let t28 = splat(1u32);
	let t29 = add_r(x1, t28);
	let t30 = x1;
	x1 = t29;
	let t31 = words8(t30);
	stj_u8(live, t27, |j| (x0 as *mut u8).add(t31[j] as usize * 1));
	res = x1;
	return res;
}


/// `sk_zigzag`.
#[inline(always)]
unsafe fn b61_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = vdupq_n_s32(((((1i64) as u32)) & 63) as i32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], t0));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x0[(r + 8)], t0), vshlq_u32(x0[r], vsubq_s32(t0, vdupq_n_s32(32)))));
	let t3 = cat_w(t1, t2);
	let t4 = vdupq_n_s32(((((63i64) as u32)) & 63) as i32);
	let t5: [uint32x4_t; 8] = [vcgeq_s32(t4, vdupq_n_s32(32)), vcgeq_s32(t4, vdupq_n_s32(32)), vcgeq_s32(t4, vdupq_n_s32(32)), vcgeq_s32(t4, vdupq_n_s32(32)), vcgeq_s32(t4, vdupq_n_s32(32)), vcgeq_s32(t4, vdupq_n_s32(32)), vcgeq_s32(t4, vdupq_n_s32(32)), vcgeq_s32(t4, vdupq_n_s32(32))];
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(t5[r], vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x0[(r + 8)]), vsubq_s32(vdupq_n_s32(32), t4))), vorrq_u32(vshlq_u32(x0[r], vnegq_s32(t4)), vshlq_u32(x0[(r + 8)], vsubq_s32(vdupq_n_s32(32), t4)))));
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x0[(r + 8)]), vnegq_s32(t4))));
	let t8 = cat_w(t6, t7);
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(t3[r], t8[r]));
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(t3[(r + 8)], t8[(r + 8)]));
	let t11 = cat_w(t9, t10);
	res = t11;
	return res;
}

/// `sk_vput`.
#[inline(always)]
unsafe fn b62_sll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, mut x1: [uint32x4_t; 8], mut x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	loop {
		// Rounds of one condition: every lane goes on.
		let t0: u64 = 128u64;
		let t1 = splat((t0) as u32);
		let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x2[r], x2[(r + 8)], t1[r], Z));
		let t3 = mvn_r(t2);
		let t4 = and_r(t3, live);
		if !(any(&t4)) { break; }
		let t5: u64 = 128u64;
		let t6 = splat((t5) as u32);
		let t7 = orr_r(lo(x2), t6);
		let t8 = cat_w(t7, hi(x2));
		let t9: [uint32x4_t; 8] = lo(t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t9[r], vdupq_n_u32(255)));
		let t11 = splat(1u32);
		let t12 = add_r(x1, t11);
		let t13 = x1;
		x1 = t12;
		let t14 = words8(t13);
		stj_u8(live, t10, |j| (x0 as *mut u8).add(t14[j] as usize * 1));
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x2[r]), vshlq_n_u32::<25>(x2[(r + 8)])));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x2[(r + 8)]));
		let t17 = cat_w(t15, t16);
		x2 = t17;
	}
	let t18: [uint32x4_t; 8] = lo(x2);
	let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t18[r], vdupq_n_u32(255)));
	let t20 = splat(1u32);
	let t21 = add_r(x1, t20);
	let t22 = x1;
	x1 = t21;
	let t23 = words8(t22);
	stj_u8(live, t19, |j| (x0 as *mut u8).add(t23[j] as usize * 1));
	res = x1;
	return res;
}

/// `sk_vput`.
#[inline(always)]
unsafe fn b62_slal1_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, mut x1: [uint32x4_t; 8], x2b: *const u8, x2i: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let t0: [uint32x4_t; 8] = lo(x2i);
	let t1: u64 = ((x2b) as usize as u64);
	let t2 = splat((t1) as u32);
	let t3 = splat(((t1) >> 32) as u32);
	let t4 = add_r(t2, t0);
	let t5 = clt_r(t4, t2);
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t3[r], Z, t5[r]));
	let t7 = cat_w(lo(t4), t6);
	let t8 = cat_w(lo(t7), hi(t7));
	let mut x2_w: [uint32x4_t; 16] = t8;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	loop {
		// Rounds of one condition: every lane goes on.
		let t9: u64 = 128u64;
		let t10 = splat((t9) as u32);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x2_w[r], x2_w[(r + 8)], t10[r], Z));
		let t12 = mvn_r(t11);
		let t13 = and_r(t12, live);
		if !(any(&t13)) { break; }
		let t14: u64 = 128u64;
		let t15 = splat((t14) as u32);
		let t16 = orr_r(lo(x2_w), t15);
		let t17 = cat_w(t16, hi(x2_w));
		let t18: [uint32x4_t; 8] = lo(t17);
		let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t18[r], vdupq_n_u32(255)));
		let t20 = splat(1u32);
		let t21 = add_r(x1, t20);
		let t22 = x1;
		x1 = t21;
		let t23 = words8(t22);
		stj_u8(live, t19, |j| (x0 as *mut u8).add(t23[j] as usize * 1));
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x2_w[r]), vshlq_n_u32::<25>(x2_w[(r + 8)])));
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x2_w[(r + 8)]));
		let t26 = cat_w(t24, t25);
		x2_w = t26;
	}
	let t27: [uint32x4_t; 8] = lo(x2_w);
	let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t27[r], vdupq_n_u32(255)));
	let t29 = splat(1u32);
	let t30 = add_r(x1, t29);
	let t31 = x1;
	x1 = t30;
	let t32 = words8(t31);
	stj_u8(live, t28, |j| (x0 as *mut u8).add(t32[j] as usize * 1));
	res = x1;
	return res;
}

/// `ukl_tg_sum`.
#[inline(always)]
unsafe fn b63_lisr8_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = iota(x1);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t0[r], vdupq_n_u32(31u32)));
	x4 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vdupq_n_s32(-5)));
	x5 = t2;
	x6 = (x2).checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		let t3 = b88_l_f(l, lid0, x0);
		res = t3;
		return res;
	}
	let t4 = b88_l_f(l, lid0, x0);
	x7 = t4;
	let t5 = [Z; 8];
	let t6 = ceq_r(x4, t5);
	{
		let t7 = splat(x7);
		let t8 = words8(x5);
		stj_u32(t6, t7, |j| (arg8 as *mut u32).add(t8[j] as usize) as *mut u8);
	}
	b3__f(l, lid0);
	x8 = t5;
	x9 = x4;
	let mut t9 = live;
	loop {
		let t10 = bits(&t9);
		if t10.count_ones() <= 2 {
			let mut t11 = t10;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = words8(x8);
				let mut x8_j: u32 = t12[j];
				let t13 = words8(x9);
				let mut x9_j: u32 = t13[j];
				loop {
					if !(((x9_j) < (x6))) { break; }
					x8_j = (x8_j).wrapping_add((arg8.wrapping_add((((x9_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = (x9_j).wrapping_add(32u32);
				}
				let mut t14 = words8(x8);
				t14[j] = x8_j as u32;
				x8 = regs8(t14);
				let mut t15 = words8(x9);
				t15[j] = x9_j as u32;
				x9 = regs8(t15);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t16 = splat(x6);
		let t17 = clt_r(x9, t16);
		t9 = and_r(t9, t17);
		if !(any(&t9)) { break; }
		let t18 = ix_on(t9, x9);
		let t19 = arg8 as *const u32;
		let mut t20 = [Z; 8];
		let t21 = words8(t18);
		t20 = ldj_u32(|j| t19.add(t21[j] as usize) as *const u8);
		let t22 = add_r(x8, t20);
		x8 = bsl_r(t9, t22, x8);
		let t23 = and_r(t9, live);
		let t24 = splat(32u32);
		let t25 = add_r(x9, t24);
		x9 = t25;
	}
	let t26 = b88_l_f(l, lid0, x8);
	x10 = t26;
	b3__f(l, lid0);
	res = x10;
	return res;
}


/// `sk_vlen`.
#[inline(always)]
unsafe fn b65_al1_f(l: &Launch, lid0: u32, x0b: *const u8, x0i: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let t0: [uint32x4_t; 8] = lo(x0i);
	let t1: u64 = ((x0b) as usize as u64);
	let t2 = splat((t1) as u32);
	let t3 = splat(((t1) >> 32) as u32);
	let t4 = add_r(t2, t0);
	let t5 = clt_r(t4, t2);
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t3[r], Z, t5[r]));
	let t7 = cat_w(lo(t4), t6);
	let t8 = cat_w(lo(t7), hi(t7));
	let mut x0_w: [uint32x4_t; 16] = t8;
	let mut x1 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t9 = splat(1u32);
	x1 = t9;
	let mut t10 = live;
	loop {
		let t11 = bits(&t10);
		if t11.count_ones() <= 2 {
			let mut t12 = t11;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = words16(x0_w);
				let mut x0_w_j: u64 = ((t13[32 + j] as u64) << 32 | t13[j] as u64);
				let t14 = words8(x1);
				let mut x1_j: u32 = t14[j];
				loop {
					if !(((x0_w_j) >= (128u64))) { break; }
					let t15 = x1_j;
					x1_j = (x1_j).wrapping_add(1u32);
					x0_w_j = (x0_w_j).wrapping_shr((7u64) as u32);
				}
				let mut t16 = words16(x0_w);
				t16[j] = x0_w_j as u32;
				t16[32 + j] = (x0_w_j as u64 >> 32) as u32;
				x0_w = regs16(t16);
				let mut t17 = words8(x1);
				t17[j] = x1_j as u32;
				x1 = regs8(t17);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t18: u64 = 128u64;
		let t19 = splat((t18) as u32);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x0_w[r], x0_w[(r + 8)], t19[r], Z));
		let t21 = mvn_r(t20);
		t10 = and_r(t10, t21);
		if !(any(&t10)) { break; }
		let t22 = x1;
		x1 = sub_r(x1, t10);
		let t23 = and_r(t10, live);
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x0_w[r]), vshlq_n_u32::<25>(x0_w[(r + 8)])));
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x0_w[(r + 8)]));
		let t26 = cat_w(t24, t25);
		x0_w = t26;
	}
	res = x1;
	return res;
}

/// `sk_group_steps`.
#[inline(always)]
unsafe fn b66_llsslisr8_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: *const u8, x3: u32, mut x4: [uint32x4_t; 8], x5: u32, x6: u32, arg8: *const u8) -> [uint32x4_t; 8] {
	let mut x8 = [Z; 8];
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11 = [Z; 8];
	let mut x13 = [Z; 8];
	let mut x12_0 = [Z; 8];
	let mut x14_0 = [Z; 8];
	let mut x12_4 = [Z; 8];
	let mut x14_4 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = [Z; 8];
	x8 = t0;
	x9 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t1 = splat(x9);
		let t2 = clt_r(t1, x1);
		if !(any(&t2)) { break; }
		x10 = x5.wrapping_add(x9);
		let t3 = iota(x10);
		let t4 = clt_r(t3, x1);
		let mut t5 = [Z; 8];
		let t6 = mvn_r(t4);
		{
			let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t3[r]));
			let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t3[r]));
			let t9 = cat_w(t7, t8);
			let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t9[r]));
			let t11 = clt_r(t10, lo(x0));
			let t12 = adc_r(hi(x0), hi(t9), t11);
			let t13 = cat_w(lo(t10), t12);
			let t14: [uint32x4_t; 8] = lo(t13);
			let t15: [uint32x4_t; 8] = hi(t13);
			let t16 = addrs(t14, t15, t4);
			let mut t17 = [Z; 8];
			t17 = ldj_u32(|j| (t16[j] as *const u8) as *const u8);
			t5 = bsl_r(t4, t17, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x11 = t5;
		let t18 = cne_r(x11, t0);
		let mut t19 = [Z; 8];
		let t20 = mvn_r(t18);
		{
			let t21 = iota(x10.wrapping_add(1u32));
			t19 = bsl_r(t18, t21, t19);
		}
		{
			t19 = bsl_r(t20, t0, t19);
		}
		let t22 = b90_lisr8_f(l, lid0, t19, x5, x6, arg8);
		let t23 = iota(0u32);
		let t24 = ld_u32((t22.as_ptr() as *const u8) as *const u8, t23, 8);
		x12_0 = t24;
		let t25 = ld_u32((t22.as_ptr() as *const u8).wrapping_add(4) as *const u8, t23, 8);
		x12_4 = t25;
		let t26 = cne_r(x12_0, t0);
		let mut t27 = [Z; 8];
		let t28 = mvn_r(t26);
		{
			let t29 = splat(1u32);
			let t30 = sub_r(x12_0, t29);
			t27 = bsl_r(t26, t30, t27);
		}
		{
			t27 = bsl_r(t28, x8, t27);
		}
		x13 = t27;
		let t31 = cne_r(x11, t0);
		let mut t32 = [Z; 8];
		let t33 = mvn_r(t31);
		if any(&t31) {
			let t34 = sub_r(t3, x13);
			let t35 = b59_al1_p(l, lid0, t31, core::ptr::null::<u8>(), t34);
			let t36 = b59_al1_p(l, lid0, t31, core::ptr::null::<u8>(), x11);
			let t37 = add_r(t35, t36);
			t32 = bsl_r(t31, t37, t32);
		}
		{
			t32 = bsl_r(t33, t0, t32);
		}
		let t38 = b58_lisr8_f(l, lid0, t32, x5, x6, arg8);
		let t39 = ld_u32((t38.as_ptr() as *const u8) as *const u8, t23, 8);
		x14_0 = t39;
		let t40 = ld_u32((t38.as_ptr() as *const u8).wrapping_add(4) as *const u8, t23, 8);
		x14_4 = t40;
		let t41 = cne_r(x11, t0);
		let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x2) != (((0u64) as u64 as usize as *const u8))) { u32::MAX } else { 0 }), t41[r]));
		{
			let t43 = splat(x3);
			let t44 = add_r(t43, x4);
			let t45 = add_r(t44, x14_0);
			let t46 = sub_r(t3, x13);
			let t47 = b60_slal1_p(l, lid0, t42, x2, t45, core::ptr::null::<u8>(), t46);
			let t48 = b60_slal1_p(l, lid0, t42, x2, t47, core::ptr::null::<u8>(), x11);
		}
		let t49 = add_r(x4, x14_4);
		x4 = t49;
		let t50 = cne_r(x12_4, t0);
		if any(&t50) {
			let t51 = splat(1u32);
			let t52 = sub_r(x12_4, t51);
			x8 = t52;
		}
		x9 = (x9).wrapping_add(x6);
	}
	res = x4;
	return res;
}

/// `reach`.
#[inline(always)]
unsafe fn b67_r5sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u64 = (((arg5.wrapping_add((((x1) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64);
	let t1 = splat((t0) as u32);
	let t2 = splat(((t0) >> 32) as u32);
	let t3 = lt64_r(t1, t2, lo(x2), hi(x2));
	let t4 = mvn_r(t3);
	let t5 = and_r(live, t4);
	{
		let t6 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t5, t6, res);
		live = bic_r(live, t5);
	}
	if any(&live) {
		let t7: u64 = 4294967295u64;
		let t8 = splat((t7) as u32);
		let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t8[r], Z, x2[r], x2[(r + 8)]));
		let mut t10 = [Z; 8];
		let t11 = and_r(live, t9);
		let t12 = bic_r(live, t9);
		{
			let t13 = splat(4294967295u32);
			t10 = bsl_r(t11, t13, t10);
		}
		{
			let t14: [uint32x4_t; 8] = lo(x2);
			t10 = bsl_r(t12, t14, t10);
		}
		let t15 = b91_o5l_p(l, lid0, live, arg5.wrapping_add(((((30u32).wrapping_add(x1)) as u64)).wrapping_mul(4u64) as usize), t10);
		if any(&live) { (arg5.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32); }
		let t16 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t16, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_atomic_cas`.
#[inline(always)]
unsafe fn b68_sll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

/// `clif_rel_len`.
#[inline(always)]
unsafe fn b69_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64) -> u32 {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b92_ss_p(l, lid0, live, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}

/// `clif_rel_len`.
#[inline(always)]
unsafe fn b69_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64) -> u32 {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b92_ss_f(l, lid0, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}

/// `clif_rel_len`.
#[inline(always)]
unsafe fn b69_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b92_ls_p(l, lid0, live, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}

/// `clif_rel_len`.
#[inline(always)]
unsafe fn b69_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b92_ls_f(l, lid0, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}

/// `sk_byte`.
#[inline(always)]
unsafe fn b70_ai24_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 24);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t3, 24);
	let t5 = cge_r(t2, t4);
	let t6 = and_r(t5, live);
	if any(&t6) {
		let t7 = splat(if ((0i32) != 0) { 1 } else { 0 });
		let t8 = words8(t0);
		stj_u8(live, t7, |j| ((x0b).wrapping_add((16u64) as usize) as *mut u8).add(t8[j] as usize * 24));
		let t9 = splat(((0u8) as u32));
		res = t9;
		return res;
	}
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 24);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t12, 24);
	let t14 = t13;
	let t15 = splat(1u32);
	let t16 = add_r(t13, t15);
	let t17 = words8(t0);
	stj_u32(live, t16, |j| ((x0b).wrapping_add((8u64) as usize) as *mut u8).add(t17[j] as usize * 24));
	let t18 = add_r(lo(t11), t14);
	let t19 = clt_r(t18, lo(t11));
	let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t11[(r + 8)], Z, t19[r]));
	let t21 = cat_w(lo(t18), t20);
	let t22: [uint32x4_t; 8] = lo(t21);
	let t23: [uint32x4_t; 8] = hi(t21);
	let t24 = addrs(t22, t23, live);
	let mut t25 = [Z; 8];
	t25 = ldj_u8(|j| (t24[j] as *const u8) as *const u8);
	res = t25;
	return res;
}

/// `sk_varint`.
#[inline(always)]
unsafe fn b71_ai24_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
	let mut x1 = [Z; 16];
	let mut x2: u32 = 0;
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x1 = t0;
	x2 = 0u32;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(if ((x2) < (64u32)) { u32::MAX } else { 0 });
		t1 = and_r(t1, t2);
		if !(any(&t1)) { break; }
		let t3 = b70_ai24_p(l, lid0, t1, x0b, x0i);
		x3 = t3;
		let t4 = splat(127u32);
		let t5 = and_r(x3, t4);
		let t6 = vdupq_n_s32(((((((x2) as u64)) as u32)) & 63) as i32);
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t5[r], t6));
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t5[r], vsubq_s32(t6, vdupq_n_s32(32))));
		let t9 = cat_w(t7, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x1[r], t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x1[(r + 8)], t9[(r + 8)]));
		let t12 = cat_w(t10, t11);
		x1 = t12;
		let t13 = splat(128u32);
		let t14 = and_r(x3, t13);
		let t15 = [Z; 8];
		let t16 = ceq_r(t14, t15);
		let t17 = and_r(t16, t1);
		if any(&t17) {
			res = bsl_w(t1, x1, res);
			live = bic_r(live, t1);
		}
		let t18 = and_r(t1, live);
		x2 = (x2).wrapping_add(7u32);
		t1 = and_r(t1, live);
	}
	if any(&live) {
		let t19 = splat(if ((0i32) != 0) { 1 } else { 0 });
		let t20 = iota(x0i);
		let t21 = words8(t20);
		stj_u8(live, t19, |j| ((x0b).wrapping_add((16u64) as usize) as *mut u8).add(t21[j] as usize * 24));
		res = bsl_w(live, t0, res);
		return res;
	}
	res
}

/// `sk_unzigzag`.
#[inline(always)]
unsafe fn b72_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<1>(x0[r]), vshlq_n_u32::<31>(x0[(r + 8)])));
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<1>(x0[(r + 8)]));
	let t2 = cat_w(t0, t1);
	let t3: u64 = 1u64;
	let t4 = splat((t3) as u32);
	let t5 = and_r(lo(x0), t4);
	let t6: u64 = 0u64;
	let t7 = splat((t6) as u32);
	let t8 = clt_r(t7, t5);
	let t9 = sub_r(t7, t5);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, Z, t8[r]));
	let t11 = cat_w(t9, t10);
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(t2[r], t11[r]));
	let t13: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(t2[(r + 8)], t11[(r + 8)]));
	let t14 = cat_w(t12, t13);
	res = t14;
	return res;
}

/// `clif_bloom_hash`.
#[inline(always)]
unsafe fn b73_ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64, x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3: u64 = 0;
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 8];
	let mut x11 = [Z; 8];
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 8];
	let mut x14 = [Z; 8];
	let mut x15 = [Z; 8];
	let mut x16 = [Z; 8];
	let mut x17 = [Z; 8];
	let mut x18 = [Z; 8];
	let mut x19 = [Z; 8];
	let mut x20 = [Z; 8];
	let mut x21 = [Z; 16];
	let mut x22 = [Z; 16];
	let mut x23 = [Z; 16];
	let mut x24 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	x3 = 0u64;
	let t0 = splat64(0u64);
	x4 = t0;
	x3 = x1;
	x4 = x2;
	let t1: [uint32x4_t; 8] = lo(x4);
	x5 = t1;
	let t2: [uint32x4_t; 8] = hi(x4);
	let t3 = cat_w(lo(t2), [Z; 8]);
	x6 = t3;
	let t4: [uint32x4_t; 8] = lo(x6);
	x7 = t4;
	let t5 = splat(((18446744072069020081u64) as u32));
	let t6 = mul_r(x7, t5);
	x8 = t6;
	let t7 = eor_r(x5, x8);
	x9 = t7;
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x9[r], vnegq_s32(vdupq_n_s32(((16u32) & 31) as i32))));
	x10 = t8;
	let t9 = eor_r(x9, x10);
	x11 = t9;
	let t10 = splat(((18446744071661406827u64) as u32));
	let t11 = mul_r(x11, t10);
	x12 = t11;
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x12[r], vnegq_s32(vdupq_n_s32(((13u32) & 31) as i32))));
	x13 = t12;
	let t13 = eor_r(x12, x13);
	x14 = t13;
	let t14 = splat(((18446744072681074229u64) as u32));
	let t15 = mul_r(x14, t14);
	x15 = t15;
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x15[r], vnegq_s32(vdupq_n_s32(((16u32) & 31) as i32))));
	x16 = t16;
	let t17 = eor_r(x15, x16);
	x17 = t17;
	let t18 = splat(668265263u32);
	let t19 = mul_r(x17, t18);
	x18 = t19;
	let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x18[r], vnegq_s32(vdupq_n_s32(((15u32) & 31) as i32))));
	x19 = t20;
	let t21 = eor_r(x18, x19);
	x20 = t21;
	let t22 = cat_w(lo(x17), [Z; 8]);
	x21 = t22;
	let t23 = cat_w(lo(x20), [Z; 8]);
	x22 = t23;
	let t24 = cat_w([Z; 8], lo(x22));
	x23 = t24;
	let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x23[r], x21[r]));
	let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x23[(r + 8)], x21[(r + 8)]));
	let t27 = cat_w(t25, t26);
	x24 = t27;
	res = x24;
	return res;
}

/// `clif_bloom_hash`.
#[inline(always)]
unsafe fn b73_ssl_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64, x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3: u64 = 0;
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 8];
	let mut x11 = [Z; 8];
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 8];
	let mut x14 = [Z; 8];
	let mut x15 = [Z; 8];
	let mut x16 = [Z; 8];
	let mut x17 = [Z; 8];
	let mut x18 = [Z; 8];
	let mut x19 = [Z; 8];
	let mut x20 = [Z; 8];
	let mut x21 = [Z; 16];
	let mut x22 = [Z; 16];
	let mut x23 = [Z; 16];
	let mut x24 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	x3 = 0u64;
	let t0 = splat64(0u64);
	x4 = t0;
	x3 = x1;
	x4 = x2;
	let t1: [uint32x4_t; 8] = lo(x4);
	x5 = t1;
	let t2: [uint32x4_t; 8] = hi(x4);
	let t3 = cat_w(lo(t2), [Z; 8]);
	x6 = t3;
	let t4: [uint32x4_t; 8] = lo(x6);
	x7 = t4;
	let t5 = splat(((18446744072069020081u64) as u32));
	let t6 = mul_r(x7, t5);
	x8 = t6;
	let t7 = eor_r(x5, x8);
	x9 = t7;
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x9[r], vnegq_s32(vdupq_n_s32(((16u32) & 31) as i32))));
	x10 = t8;
	let t9 = eor_r(x9, x10);
	x11 = t9;
	let t10 = splat(((18446744071661406827u64) as u32));
	let t11 = mul_r(x11, t10);
	x12 = t11;
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x12[r], vnegq_s32(vdupq_n_s32(((13u32) & 31) as i32))));
	x13 = t12;
	let t13 = eor_r(x12, x13);
	x14 = t13;
	let t14 = splat(((18446744072681074229u64) as u32));
	let t15 = mul_r(x14, t14);
	x15 = t15;
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x15[r], vnegq_s32(vdupq_n_s32(((16u32) & 31) as i32))));
	x16 = t16;
	let t17 = eor_r(x15, x16);
	x17 = t17;
	let t18 = splat(668265263u32);
	let t19 = mul_r(x17, t18);
	x18 = t19;
	let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x18[r], vnegq_s32(vdupq_n_s32(((15u32) & 31) as i32))));
	x19 = t20;
	let t21 = eor_r(x18, x19);
	x20 = t21;
	let t22 = cat_w(lo(x17), [Z; 8]);
	x21 = t22;
	let t23 = cat_w(lo(x20), [Z; 8]);
	x22 = t23;
	let t24 = cat_w([Z; 8], lo(x22));
	x23 = t24;
	let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x23[r], x21[r]));
	let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x23[(r + 8)], x21[(r + 8)]));
	let t27 = cat_w(t25, t26);
	x24 = t27;
	res = x24;
	return res;
}

/// `sk_bucket`.
#[inline(always)]
unsafe fn b74_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<8>(x0[r]), vshlq_n_u32::<24>(x0[(r + 8)])));
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<8>(x0[(r + 8)]));
	let t2 = cat_w(t0, t1);
	let t3: u64 = 255u64;
	let t4 = splat((t3) as u32);
	let t5 = and_r(lo(t2), t4);
	res = t5;
	return res;
}

/// `sk_bucket`.
#[inline(always)]
unsafe fn b74_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<8>(x0[r]), vshlq_n_u32::<24>(x0[(r + 8)])));
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<8>(x0[(r + 8)]));
	let t2 = cat_w(t0, t1);
	let t3: u64 = 255u64;
	let t4 = splat((t3) as u32);
	let t5 = and_r(lo(t2), t4);
	res = t5;
	return res;
}

/// `sk_sign`.
#[inline(always)]
unsafe fn b75_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0: u64 = 1u64;
	let t1 = splat((t0) as u32);
	let t2 = and_r(lo(x0), t1);
	let t3: u64 = 0u64;
	let t4 = splat((t3) as u32);
	let t5 = ceq_r(t2, t4);
	let mut t6 = [Z; 8];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	{
		let t9 = splat(((1i32) as u32));
		t6 = bsl_r(t7, t9, t6);
	}
	{
		let t10 = splat(((-1i32) as u32));
		t6 = bsl_r(t8, t10, t6);
	}
	res = t6;
	return res;
}

/// `sk_sign`.
#[inline(always)]
unsafe fn b75_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0: u64 = 1u64;
	let t1 = splat((t0) as u32);
	let t2 = and_r(lo(x0), t1);
	let t3: u64 = 0u64;
	let t4 = splat((t3) as u32);
	let t5 = ceq_r(t2, t4);
	let mut t6 = [Z; 8];
	let t7 = mvn_r(t5);
	{
		let t8 = splat(((1i32) as u32));
		t6 = bsl_r(t5, t8, t6);
	}
	{
		let t9 = splat(((-1i32) as u32));
		t6 = bsl_r(t7, t9, t6);
	}
	res = t6;
	return res;
}

/// `sk_label_slot`.
#[inline(always)]
unsafe fn b76_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u64 = 48u64;
	let t1 = splat((t0) as u32);
	let t2 = add_r(lo(x0), t1);
	let t3 = clt_r(t2, lo(x0));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t3[r]));
	let t5 = cat_w(lo(t2), t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7: [uint32x4_t; 8] = hi(t5);
	let t8 = addrs(t6, t7, live);
	let mut t9 = [Z; 16];
	t9 = ldj_u64(|j| (t8[j] as *const u8) as *const u8);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = splat(1u32);
	let t12 = sub_r(t10, t11);
	x2 = t12;
	let t13 = b33_l_p(l, lid0, live, x1);
	let t14: [uint32x4_t; 8] = lo(t13);
	let t15 = and_r(t14, x2);
	x3 = t15;
	loop {
		// Rounds of one condition: every lane goes on.
		let t16: u64 = 18768u64;
		let t17 = splat((t16) as u32);
		let t18 = add_r(lo(x0), t17);
		let t19 = clt_r(t18, lo(x0));
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t19[r]));
		let t21 = cat_w(lo(t18), t20);
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t24 = cat_w(t22, t23);
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t21[r], t24[r]));
		let t26 = clt_r(t25, lo(t21));
		let t27 = adc_r(hi(t21), hi(t24), t26);
		let t28 = cat_w(lo(t25), t27);
		let t29: u64 = (0u64).wrapping_mul(8u64);
		let t30 = splat((t29) as u32);
		let t31 = splat(((t29) >> 32) as u32);
		let t32 = add_r(lo(t28), t30);
		let t33 = clt_r(t32, lo(t28));
		let t34 = adc_r(hi(t28), t31, t33);
		let t35 = cat_w(lo(t32), t34);
		let t36: [uint32x4_t; 8] = lo(t35);
		let t37: [uint32x4_t; 8] = hi(t35);
		let t38 = addrs(t36, t37, live);
		let mut t39 = [Z; 16];
		t39 = ldj_u64(|j| (t38[j] as *const u8) as *const u8);
		let t40: u64 = ((-1i64) as u64);
		let t41 = splat((t40) as u32);
		let t42 = splat(((t40) >> 32) as u32);
		let t43 = eq64_r(lo(t39), hi(t39), t41, t42);
		let t44 = mvn_r(t43);
		let t45: u64 = 18768u64;
		let t46 = splat((t45) as u32);
		let t47 = add_r(lo(x0), t46);
		let t48 = clt_r(t47, lo(x0));
		let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t48[r]));
		let t50 = cat_w(lo(t47), t49);
		let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t53 = cat_w(t51, t52);
		let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t50[r], t53[r]));
		let t55 = clt_r(t54, lo(t50));
		let t56 = adc_r(hi(t50), hi(t53), t55);
		let t57 = cat_w(lo(t54), t56);
		let t58: u64 = (0u64).wrapping_mul(8u64);
		let t59 = splat((t58) as u32);
		let t60 = splat(((t58) >> 32) as u32);
		let t61 = add_r(lo(t57), t59);
		let t62 = clt_r(t61, lo(t57));
		let t63 = adc_r(hi(t57), t60, t62);
		let t64 = cat_w(lo(t61), t63);
		let t65: [uint32x4_t; 8] = lo(t64);
		let t66: [uint32x4_t; 8] = hi(t64);
		let t67 = addrs(t65, t66, live);
		let mut t68 = [Z; 16];
		t68 = ldj_u64(|j| (t67[j] as *const u8) as *const u8);
		let t69: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t68[r], t68[(r + 8)], x1[r], x1[(r + 8)]));
		let t70 = mvn_r(t69);
		let t71 = and_r(t44, t70);
		let t72 = and_r(t71, live);
		if !(any(&t72)) { break; }
		let t73 = add_r(x3, t11);
		let t74 = and_r(t73, x2);
		x3 = t74;
	}
	res = x3;
	return res;
}

/// `sk_label_slot`.
#[inline(always)]
unsafe fn b76_ll_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0: u64 = 48u64;
	let t1 = splat((t0) as u32);
	let t2 = add_r(lo(x0), t1);
	let t3 = clt_r(t2, lo(x0));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t3[r]));
	let t5 = cat_w(lo(t2), t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7: [uint32x4_t; 8] = hi(t5);
	let t8 = addrs(t6, t7, splat(u32::MAX));
	let mut t9 = [Z; 16];
	t9 = ldj_u64(|j| (t8[j] as *const u8) as *const u8);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = splat(1u32);
	let t12 = sub_r(t10, t11);
	x2 = t12;
	let t13 = b33_l_f(l, lid0, x1);
	let t14: [uint32x4_t; 8] = lo(t13);
	let t15 = and_r(t14, x2);
	x3 = t15;
	loop {
		// Rounds of one condition: every lane goes on.
		let t16: u64 = 18768u64;
		let t17 = splat((t16) as u32);
		let t18 = add_r(lo(x0), t17);
		let t19 = clt_r(t18, lo(x0));
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t19[r]));
		let t21 = cat_w(lo(t18), t20);
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t24 = cat_w(t22, t23);
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t21[r], t24[r]));
		let t26 = clt_r(t25, lo(t21));
		let t27 = adc_r(hi(t21), hi(t24), t26);
		let t28 = cat_w(lo(t25), t27);
		let t29: u64 = (0u64).wrapping_mul(8u64);
		let t30 = splat((t29) as u32);
		let t31 = splat(((t29) >> 32) as u32);
		let t32 = add_r(lo(t28), t30);
		let t33 = clt_r(t32, lo(t28));
		let t34 = adc_r(hi(t28), t31, t33);
		let t35 = cat_w(lo(t32), t34);
		let t36: [uint32x4_t; 8] = lo(t35);
		let t37: [uint32x4_t; 8] = hi(t35);
		let t38 = addrs(t36, t37, splat(u32::MAX));
		let mut t39 = [Z; 16];
		t39 = ldj_u64(|j| (t38[j] as *const u8) as *const u8);
		let t40: u64 = ((-1i64) as u64);
		let t41 = splat((t40) as u32);
		let t42 = splat(((t40) >> 32) as u32);
		let t43 = eq64_r(lo(t39), hi(t39), t41, t42);
		let t44 = mvn_r(t43);
		let t45: u64 = 18768u64;
		let t46 = splat((t45) as u32);
		let t47 = add_r(lo(x0), t46);
		let t48 = clt_r(t47, lo(x0));
		let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t48[r]));
		let t50 = cat_w(lo(t47), t49);
		let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t53 = cat_w(t51, t52);
		let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t50[r], t53[r]));
		let t55 = clt_r(t54, lo(t50));
		let t56 = adc_r(hi(t50), hi(t53), t55);
		let t57 = cat_w(lo(t54), t56);
		let t58: u64 = (0u64).wrapping_mul(8u64);
		let t59 = splat((t58) as u32);
		let t60 = splat(((t58) >> 32) as u32);
		let t61 = add_r(lo(t57), t59);
		let t62 = clt_r(t61, lo(t57));
		let t63 = adc_r(hi(t57), t60, t62);
		let t64 = cat_w(lo(t61), t63);
		let t65: [uint32x4_t; 8] = lo(t64);
		let t66: [uint32x4_t; 8] = hi(t64);
		let t67 = addrs(t65, t66, splat(u32::MAX));
		let mut t68 = [Z; 16];
		t68 = ldj_u64(|j| (t67[j] as *const u8) as *const u8);
		let t69: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t68[r], t68[(r + 8)], x1[r], x1[(r + 8)]));
		let t70 = mvn_r(t69);
		let t71 = and_r(t44, t70);
		if !(any(&t71)) { break; }
		let t72 = add_r(x3, t11);
		let t73 = and_r(t72, x2);
		x3 = t73;
	}
	res = x3;
	return res;
}

/// `sk_label_grow`.
#[inline(always)]
unsafe fn b77_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1 = [Z; 8];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4 = [Z; 16];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = [Z; 16];
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0: u64 = 48u64;
	let t1 = splat((t0) as u32);
	let t2 = add_r(lo(x0), t1);
	let t3 = clt_r(t2, lo(x0));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t3[r]));
	let t5 = cat_w(lo(t2), t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7: [uint32x4_t; 8] = hi(t5);
	let t8 = addrs(t6, t7, live);
	let mut t9 = [Z; 16];
	t9 = ldj_u64(|j| (t8[j] as *const u8) as *const u8);
	let t10: [uint32x4_t; 8] = lo(t9);
	x1 = t10;
	let t11: u64 = 56u64;
	let t12 = splat((t11) as u32);
	let t13 = add_r(lo(x0), t12);
	let t14 = clt_r(t13, lo(x0));
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t14[r]));
	let t16 = cat_w(lo(t13), t15);
	let t17: [uint32x4_t; 8] = lo(t16);
	let t18: [uint32x4_t; 8] = hi(t16);
	let t19 = addrs(t17, t18, live);
	let mut t20 = [Z; 16];
	t20 = ldj_u64(|j| (t19[j] as *const u8) as *const u8);
	let t21: [uint32x4_t; 8] = lo(t20);
	let t22 = splat(1u32);
	let t23 = add_r(t21, t22);
	let t24 = splat(2u32);
	let t25 = mul_r(t24, t23);
	let t26 = cle_r(t25, x1);
	let t27 = splat(2048u32);
	let t28 = cge_r(x1, t27);
	let t29 = orr_r(t26, t28);
	let t30 = and_r(t29, live);
	if any(&t30) {
		return;
	}
	x2 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t31 = splat(x2);
		let t32 = clt_r(t31, x1);
		let t33 = and_r(t32, live);
		if !(any(&t33)) { break; }
		x3 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x3) < (2u32))) { break; }
			let t34: u64 = 18768u64;
			let t35 = splat((t34) as u32);
			let t36 = add_r(lo(x0), t35);
			let t37 = clt_r(t36, lo(x0));
			let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t37[r]));
			let t39 = cat_w(lo(t36), t38);
			let t40: u64 = (((x2) as u64)).wrapping_mul(16u64);
			let t41 = splat((t40) as u32);
			let t42 = splat(((t40) >> 32) as u32);
			let t43 = add_r(lo(t39), t41);
			let t44 = clt_r(t43, lo(t39));
			let t45 = adc_r(hi(t39), t42, t44);
			let t46 = cat_w(lo(t43), t45);
			let t47: u64 = (((x3) as u64)).wrapping_mul(8u64);
			let t48 = splat((t47) as u32);
			let t49 = splat(((t47) >> 32) as u32);
			let t50 = add_r(lo(t46), t48);
			let t51 = clt_r(t50, lo(t46));
			let t52 = adc_r(hi(t46), t49, t51);
			let t53 = cat_w(lo(t50), t52);
			let t54: [uint32x4_t; 8] = lo(t53);
			let t55: [uint32x4_t; 8] = hi(t53);
			let t56 = addrs(t54, t55, live);
			let mut t57 = [Z; 16];
			t57 = ldj_u64(|j| (t56[j] as *const u8) as *const u8);
			x4 = t57;
			let t58: [uint32x4_t; 8] = lo(x4);
			let t59: u64 = 51536u64;
			let t60 = splat((t59) as u32);
			let t61 = add_r(lo(x0), t60);
			let t62 = clt_r(t61, lo(x0));
			let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t62[r]));
			let t64 = cat_w(lo(t61), t63);
			let t65: u64 = (((((4u32).wrapping_mul(x2)).wrapping_add((2u32).wrapping_mul(x3))) as u64)).wrapping_mul(4u64);
			let t66 = splat((t65) as u32);
			let t67 = splat(((t65) >> 32) as u32);
			let t68 = add_r(lo(t64), t66);
			let t69 = clt_r(t68, lo(t64));
			let t70 = adc_r(hi(t64), t67, t69);
			let t71 = cat_w(lo(t68), t70);
			let t72 = words16(t71);
			let t73 = words8(t58);
			let t74 = words8(live);
			for j in 0..32 { if t74[j] != 0 { ((((t72[32 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t73[j]); } }
			let t75: [uint32x4_t; 8] = hi(x4);
			let t76: u64 = 51536u64;
			let t77 = splat((t76) as u32);
			let t78 = add_r(lo(x0), t77);
			let t79 = clt_r(t78, lo(x0));
			let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t79[r]));
			let t81 = cat_w(lo(t78), t80);
			let t82: u64 = ((((((4u32).wrapping_mul(x2)).wrapping_add((2u32).wrapping_mul(x3))).wrapping_add(1u32)) as u64)).wrapping_mul(4u64);
			let t83 = splat((t82) as u32);
			let t84 = splat(((t82) >> 32) as u32);
			let t85 = add_r(lo(t81), t83);
			let t86 = clt_r(t85, lo(t81));
			let t87 = adc_r(hi(t81), t84, t86);
			let t88 = cat_w(lo(t85), t87);
			let t89 = words16(t88);
			let t90 = words8(t75);
			let t91 = words8(live);
			for j in 0..32 { if t91[j] != 0 { ((((t89[32 + j] as u64) << 32 | t89[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t90[j]); } }
			let t92 = x3;
			x3 = (x3).wrapping_add(1u32);
		}
		let t93 = x2;
		x2 = (x2).wrapping_add(1u32);
	}
	let t94 = mul_r(t24, x1);
	let t95: u64 = 48u64;
	let t96 = splat((t95) as u32);
	let t97 = add_r(lo(x0), t96);
	let t98 = clt_r(t97, lo(x0));
	let t99: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t98[r]));
	let t100 = cat_w(lo(t97), t99);
	let t101 = words16(t100);
	let t102 = words8(t94);
	let t103 = words8(live);
	for j in 0..32 { if t103[j] != 0 { ((((t101[32 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8) as *mut u64).write_unaligned((((t102[j]) as usize).wrapping_mul(1) as u64)); } }
	x5 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t104 = mul_r(t24, x1);
		let t105 = splat(x5);
		let t106 = clt_r(t105, t104);
		let t107 = and_r(t106, live);
		if !(any(&t107)) { break; }
		let t108: u64 = 18768u64;
		let t109 = splat((t108) as u32);
		let t110 = add_r(lo(x0), t109);
		let t111 = clt_r(t110, lo(x0));
		let t112: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t111[r]));
		let t113 = cat_w(lo(t110), t112);
		let t114: u64 = (((x5) as u64)).wrapping_mul(16u64);
		let t115 = splat((t114) as u32);
		let t116 = splat(((t114) >> 32) as u32);
		let t117 = add_r(lo(t113), t115);
		let t118 = clt_r(t117, lo(t113));
		let t119 = adc_r(hi(t113), t116, t118);
		let t120 = cat_w(lo(t117), t119);
		let t121: u64 = (0u64).wrapping_mul(8u64);
		let t122 = splat((t121) as u32);
		let t123 = splat(((t121) >> 32) as u32);
		let t124 = add_r(lo(t120), t122);
		let t125 = clt_r(t124, lo(t120));
		let t126 = adc_r(hi(t120), t123, t125);
		let t127 = cat_w(lo(t124), t126);
		let t128 = words16(t127);
		let t129 = words8(live);
		for j in 0..32 { if t129[j] != 0 { ((((t128[32 + j] as u64) << 32 | t128[j] as u64) as usize as *const u8) as *mut i64).write_unaligned(-1i64); } }
		let t130: u64 = 18768u64;
		let t131 = splat((t130) as u32);
		let t132 = add_r(lo(x0), t131);
		let t133 = clt_r(t132, lo(x0));
		let t134: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t133[r]));
		let t135 = cat_w(lo(t132), t134);
		let t136: u64 = (((x5) as u64)).wrapping_mul(16u64);
		let t137 = splat((t136) as u32);
		let t138 = splat(((t136) >> 32) as u32);
		let t139 = add_r(lo(t135), t137);
		let t140 = clt_r(t139, lo(t135));
		let t141 = adc_r(hi(t135), t138, t140);
		let t142 = cat_w(lo(t139), t141);
		let t143: u64 = (1u64).wrapping_mul(8u64);
		let t144 = splat((t143) as u32);
		let t145 = splat(((t143) >> 32) as u32);
		let t146 = add_r(lo(t142), t144);
		let t147 = clt_r(t146, lo(t142));
		let t148 = adc_r(hi(t142), t145, t147);
		let t149 = cat_w(lo(t146), t148);
		let t150 = words16(t149);
		let t151 = words8(live);
		for j in 0..32 { if t151[j] != 0 { ((((t150[32 + j] as u64) << 32 | t150[j] as u64) as usize as *const u8) as *mut i64).write_unaligned(0i64); } }
		let t152 = x5;
		x5 = (x5).wrapping_add(1u32);
	}
	let t153: u64 = 56u64;
	let t154 = splat((t153) as u32);
	let t155 = add_r(lo(x0), t154);
	let t156 = clt_r(t155, lo(x0));
	let t157: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t156[r]));
	let t158 = cat_w(lo(t155), t157);
	let t159 = words16(t158);
	let t160 = words8(live);
	for j in 0..32 { if t160[j] != 0 { ((((t159[32 + j] as u64) << 32 | t159[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
	x6 = 0u32;
	let mut t161 = live;
	loop {
		// Lanes part: each its own rounds.
		let t162 = splat(x6);
		let t163 = clt_r(t162, x1);
		t161 = and_r(t161, t163);
		if !(any(&t161)) { break; }
		let mut t164 = [Z; 8];
		let t165: u64 = 51536u64;
		let t166 = splat((t165) as u32);
		let t167 = add_r(lo(x0), t166);
		let t168 = clt_r(t167, lo(x0));
		let t169: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t168[r]));
		let t170 = cat_w(lo(t167), t169);
		let t171: u64 = ((((4u32).wrapping_mul(x6)) as u64)).wrapping_mul(4u64);
		let t172 = splat((t171) as u32);
		let t173 = splat(((t171) >> 32) as u32);
		let t174 = add_r(lo(t170), t172);
		let t175 = clt_r(t174, lo(t170));
		let t176 = adc_r(hi(t170), t173, t175);
		let t177 = cat_w(lo(t174), t176);
		let t178: [uint32x4_t; 8] = lo(t177);
		let t179: [uint32x4_t; 8] = hi(t177);
		let t180 = addrs(t178, t179, t161);
		let mut t181 = [Z; 8];
		t181 = ldj_u32(|j| (t180[j] as *const u8) as *const u8);
		let t182: u64 = 51536u64;
		let t183 = splat((t182) as u32);
		let t184 = add_r(lo(x0), t183);
		let t185 = clt_r(t184, lo(x0));
		let t186: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t185[r]));
		let t187 = cat_w(lo(t184), t186);
		let t188: u64 = (((((4u32).wrapping_mul(x6)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64);
		let t189 = splat((t188) as u32);
		let t190 = splat(((t188) >> 32) as u32);
		let t191 = add_r(lo(t187), t189);
		let t192 = clt_r(t191, lo(t187));
		let t193 = adc_r(hi(t187), t190, t192);
		let t194 = cat_w(lo(t191), t193);
		let t195: [uint32x4_t; 8] = lo(t194);
		let t196: [uint32x4_t; 8] = hi(t194);
		let t197 = addrs(t195, t196, t161);
		let mut t198 = [Z; 8];
		t198 = ldj_u32(|j| (t197[j] as *const u8) as *const u8);
		let t199 = cat_w([Z; 8], lo(t198));
		let t200 = orr_r(t181, lo(t199));
		let t201 = cat_w(t200, hi(t199));
		x7 = t201;
		let t202: u64 = 51536u64;
		let t203 = splat((t202) as u32);
		let t204 = add_r(lo(x0), t203);
		let t205 = clt_r(t204, lo(x0));
		let t206: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t205[r]));
		let t207 = cat_w(lo(t204), t206);
		let t208: u64 = (((((4u32).wrapping_mul(x6)).wrapping_add(2u32)) as u64)).wrapping_mul(4u64);
		let t209 = splat((t208) as u32);
		let t210 = splat(((t208) >> 32) as u32);
		let t211 = add_r(lo(t207), t209);
		let t212 = clt_r(t211, lo(t207));
		let t213 = adc_r(hi(t207), t210, t212);
		let t214 = cat_w(lo(t211), t213);
		let t215: [uint32x4_t; 8] = lo(t214);
		let t216: [uint32x4_t; 8] = hi(t214);
		let t217 = addrs(t215, t216, t161);
		let mut t218 = [Z; 8];
		t218 = ldj_u32(|j| (t217[j] as *const u8) as *const u8);
		let t219: u64 = 51536u64;
		let t220 = splat((t219) as u32);
		let t221 = add_r(lo(x0), t220);
		let t222 = clt_r(t221, lo(x0));
		let t223: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t222[r]));
		let t224 = cat_w(lo(t221), t223);
		let t225: u64 = (((((4u32).wrapping_mul(x6)).wrapping_add(3u32)) as u64)).wrapping_mul(4u64);
		let t226 = splat((t225) as u32);
		let t227 = splat(((t225) >> 32) as u32);
		let t228 = add_r(lo(t224), t226);
		let t229 = clt_r(t228, lo(t224));
		let t230 = adc_r(hi(t224), t227, t229);
		let t231 = cat_w(lo(t228), t230);
		let t232: [uint32x4_t; 8] = lo(t231);
		let t233: [uint32x4_t; 8] = hi(t231);
		let t234 = addrs(t232, t233, t161);
		let mut t235 = [Z; 8];
		t235 = ldj_u32(|j| (t234[j] as *const u8) as *const u8);
		let t236 = cat_w([Z; 8], lo(t235));
		let t237 = orr_r(t218, lo(t236));
		let t238 = cat_w(t237, hi(t236));
		x8 = t238;
		let t239: u64 = ((-1i64) as u64);
		let t240 = splat((t239) as u32);
		let t241 = splat(((t239) >> 32) as u32);
		let t242 = eq64_r(lo(x7), hi(x7), t240, t241);
		let t243 = and_r(t242, t161);
		if any(&t243) {
			t164 = orr_r(t164, t161);
		}
		let t244: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t161[r], live[r]), t164[r]));
		if any(&t244) {
			let t245 = b76_ll_p(l, lid0, t161, x0, x7);
			x9 = t245;
			let t246: u64 = 18768u64;
			let t247 = splat((t246) as u32);
			let t248 = add_r(lo(x0), t247);
			let t249 = clt_r(t248, lo(x0));
			let t250: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t249[r]));
			let t251 = cat_w(lo(t248), t250);
			let t252: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x9[r]));
			let t253: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x9[r]));
			let t254 = cat_w(t252, t253);
			let t255: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t251[r], t254[r]));
			let t256 = clt_r(t255, lo(t251));
			let t257 = adc_r(hi(t251), hi(t254), t256);
			let t258 = cat_w(lo(t255), t257);
			let t259: u64 = (0u64).wrapping_mul(8u64);
			let t260 = splat((t259) as u32);
			let t261 = splat(((t259) >> 32) as u32);
			let t262 = add_r(lo(t258), t260);
			let t263 = clt_r(t262, lo(t258));
			let t264 = adc_r(hi(t258), t261, t263);
			let t265 = cat_w(lo(t262), t264);
			let t266 = words16(t265);
			let t267 = words16(x7);
			let t268 = words8(t161);
			for j in 0..32 { if t268[j] != 0 { ((((t266[32 + j] as u64) << 32 | t266[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t267[32 + j] as u64) << 32 | t267[j] as u64) as i64)); } }
			let t269: u64 = 18768u64;
			let t270 = splat((t269) as u32);
			let t271 = add_r(lo(x0), t270);
			let t272 = clt_r(t271, lo(x0));
			let t273: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t272[r]));
			let t274 = cat_w(lo(t271), t273);
			let t275: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x9[r]));
			let t276: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x9[r]));
			let t277 = cat_w(t275, t276);
			let t278: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t274[r], t277[r]));
			let t279 = clt_r(t278, lo(t274));
			let t280 = adc_r(hi(t274), hi(t277), t279);
			let t281 = cat_w(lo(t278), t280);
			let t282: u64 = (1u64).wrapping_mul(8u64);
			let t283 = splat((t282) as u32);
			let t284 = splat(((t282) >> 32) as u32);
			let t285 = add_r(lo(t281), t283);
			let t286 = clt_r(t285, lo(t281));
			let t287 = adc_r(hi(t281), t284, t286);
			let t288 = cat_w(lo(t285), t287);
			let t289 = words16(t288);
			let t290 = words16(x8);
			let t291 = words8(t161);
			for j in 0..32 { if t291[j] != 0 { ((((t289[32 + j] as u64) << 32 | t289[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t290[32 + j] as u64) << 32 | t290[j] as u64) as i64)); } }
			let t292: u64 = 56u64;
			let t293 = splat((t292) as u32);
			let t294 = add_r(lo(x0), t293);
			let t295 = clt_r(t294, lo(x0));
			let t296: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t295[r]));
			let t297 = cat_w(lo(t294), t296);
			let t298: [uint32x4_t; 8] = lo(t297);
			let t299: [uint32x4_t; 8] = hi(t297);
			let t300 = addrs(t298, t299, t161);
			let mut t301 = [Z; 16];
			t301 = ldj_u64(|j| (t300[j] as *const u8) as *const u8);
			let t302 = t301;
			let t303: u64 = 1u64;
			let t304 = splat((t303) as u32);
			let t305 = add_r(lo(t301), t304);
			let t306 = clt_r(t305, lo(t301));
			let t307: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t301[(r + 8)], Z, t306[r]));
			let t308 = cat_w(lo(t305), t307);
			let t309 = words16(t297);
			let t310 = words16(t308);
			let t311 = words8(t161);
			for j in 0..32 { if t311[j] != 0 { ((((t309[32 + j] as u64) << 32 | t309[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t310[32 + j] as u64) << 32 | t310[j] as u64)); } }
		}
		let t312 = and_r(t161, live);
		let t313 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
}

/// `sk_page_at`.
#[inline(always)]
unsafe fn b78_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u64 = 24u64;
	let t1 = splat((t0) as u32);
	let t2 = add_r(lo(x0), t1);
	let t3 = clt_r(t2, lo(x0));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t3[r]));
	let t5 = cat_w(lo(t2), t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7: [uint32x4_t; 8] = hi(t5);
	let t8 = addrs(t6, t7, live);
	let mut t9 = [Z; 16];
	t9 = ldj_u64(|j| (t8[j] as *const u8) as *const u8);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(x1[r], t9[r]));
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(x1[r], t9[r]));
	let t12 = sbc_r(hi(x1), hi(t9), t10);
	let t13 = cat_w(t11, t12);
	x2 = t13;
	let t14: u64 = 24u64;
	let t15 = splat((t14) as u32);
	let t16 = add_r(lo(x0), t15);
	let t17 = clt_r(t16, lo(x0));
	let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t17[r]));
	let t19 = cat_w(lo(t16), t18);
	let t20: [uint32x4_t; 8] = lo(t19);
	let t21: [uint32x4_t; 8] = hi(t19);
	let t22 = addrs(t20, t21, live);
	let mut t23 = [Z; 16];
	t23 = ldj_u64(|j| (t22[j] as *const u8) as *const u8);
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64sq_u32(x1[r], x1[(r + 8)], t23[r], t23[(r + 8)]));
	let t25 = mvn_r(t24);
	let t26: u64 = ((0i64) as u64);
	let t27 = splat((t26) as u32);
	let t28 = splat(((t26) >> 32) as u32);
	let t29 = lt64s_r(lo(x2), hi(x2), t27, t28);
	let t30 = mvn_r(t29);
	let t31 = and_r(t25, t30);
	let t32: u64 = ((4096i64) as u64);
	let t33 = splat((t32) as u32);
	let t34 = splat(((t32) >> 32) as u32);
	let t35 = lt64s_r(lo(x2), hi(x2), t33, t34);
	let t36 = and_r(t31, t35);
	let mut t37 = [Z; 8];
	let t38 = and_r(live, t36);
	let t39 = bic_r(live, t36);
	{
		let t40: [uint32x4_t; 8] = lo(x2);
		t37 = bsl_r(t38, t40, t37);
	}
	{
		let t41 = splat(4294967295u32);
		t37 = bsl_r(t39, t41, t37);
	}
	res = t37;
	return res;
}

/// `sk_page_at`.
#[inline(always)]
unsafe fn b78_ll_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0: u64 = 24u64;
	let t1 = splat((t0) as u32);
	let t2 = add_r(lo(x0), t1);
	let t3 = clt_r(t2, lo(x0));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t3[r]));
	let t5 = cat_w(lo(t2), t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7: [uint32x4_t; 8] = hi(t5);
	let t8 = addrs(t6, t7, splat(u32::MAX));
	let mut t9 = [Z; 16];
	t9 = ldj_u64(|j| (t8[j] as *const u8) as *const u8);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(x1[r], t9[r]));
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(x1[r], t9[r]));
	let t12 = sbc_r(hi(x1), hi(t9), t10);
	let t13 = cat_w(t11, t12);
	x2 = t13;
	let t14: u64 = 24u64;
	let t15 = splat((t14) as u32);
	let t16 = add_r(lo(x0), t15);
	let t17 = clt_r(t16, lo(x0));
	let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t17[r]));
	let t19 = cat_w(lo(t16), t18);
	let t20: [uint32x4_t; 8] = lo(t19);
	let t21: [uint32x4_t; 8] = hi(t19);
	let t22 = addrs(t20, t21, splat(u32::MAX));
	let mut t23 = [Z; 16];
	t23 = ldj_u64(|j| (t22[j] as *const u8) as *const u8);
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64sq_u32(x1[r], x1[(r + 8)], t23[r], t23[(r + 8)]));
	let t25 = mvn_r(t24);
	let t26: u64 = ((0i64) as u64);
	let t27 = splat((t26) as u32);
	let t28 = splat(((t26) >> 32) as u32);
	let t29 = lt64s_r(lo(x2), hi(x2), t27, t28);
	let t30 = mvn_r(t29);
	let t31 = and_r(t25, t30);
	let t32: u64 = ((4096i64) as u64);
	let t33 = splat((t32) as u32);
	let t34 = splat(((t32) >> 32) as u32);
	let t35 = lt64s_r(lo(x2), hi(x2), t33, t34);
	let t36 = and_r(t31, t35);
	let mut t37 = [Z; 8];
	let t38 = mvn_r(t36);
	{
		let t39: [uint32x4_t; 8] = lo(x2);
		t37 = bsl_r(t36, t39, t37);
	}
	{
		let t40 = splat(4294967295u32);
		t37 = bsl_r(t38, t40, t37);
	}
	res = t37;
	return res;
}

/// `clif_rows_col`.
#[inline(always)]
unsafe fn b79_sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64, x2: u32) -> u64 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = 0u64;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	x5 = (x0.wrapping_add((x3).wrapping_add(24u64) as usize) as *const u32).read_unaligned();
	x6 = ((((((x5) as i32)) as i64)) as u64);
	x7 = (x3).wrapping_add(24u64);
	x8 = ((x7) & (18446744073709551608u64));
	x9 = (x6).wrapping_mul(8u64);
	x10 = (x8).wrapping_add(x9);
	x11 = ((x4) as u64);
	x12 = (x11).wrapping_mul(776u64);
	x13 = (x10).wrapping_add(x12);
	res = x13;
	return res;
}

/// `clif_rows_col`.
#[inline(always)]
unsafe fn b79_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64, x2: u32) -> u64 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x3 = 0u64;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	x5 = (x0.wrapping_add((x3).wrapping_add(24u64) as usize) as *const u32).read_unaligned();
	x6 = ((((((x5) as i32)) as i64)) as u64);
	x7 = (x3).wrapping_add(24u64);
	x8 = ((x7) & (18446744073709551608u64));
	x9 = (x6).wrapping_mul(8u64);
	x10 = (x8).wrapping_add(x9);
	x11 = ((x4) as u64);
	x12 = (x11).wrapping_mul(776u64);
	x13 = (x10).wrapping_add(x12);
	res = x13;
	return res;
}

/// `clif_rows_col`.
#[inline(always)]
unsafe fn b79_ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3: u64 = 0;
	let mut x4 = [Z; 8];
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11 = [Z; 16];
	let mut x12 = [Z; 16];
	let mut x13 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = 0u64;
	let t0 = [Z; 8];
	x4 = t0;
	x3 = x1;
	x4 = x2;
	x5 = (x0.wrapping_add((x3).wrapping_add(24u64) as usize) as *const u32).read_unaligned();
	x6 = ((((((x5) as i32)) as i64)) as u64);
	x7 = (x3).wrapping_add(24u64);
	x8 = ((x7) & (18446744073709551608u64));
	x9 = (x6).wrapping_mul(8u64);
	x10 = (x8).wrapping_add(x9);
	let t1 = cat_w(lo(x4), [Z; 8]);
	x11 = t1;
	let t2: u64 = 776u64;
	let t3 = splat((t2) as u32);
	let t4 = mulhi_r(lo(x11), t3);
	let t5 = mul_r(lo(x11), t3);
	let t6 = mla_r(t4, t3, hi(x11));
	let t7 = cat_w(t5, t6);
	x12 = t7;
	let t8: u64 = x10;
	let t9 = splat((t8) as u32);
	let t10 = splat(((t8) >> 32) as u32);
	let t11 = add_r(t9, lo(x12));
	let t12 = clt_r(t11, t9);
	let t13 = adc_r(t10, hi(x12), t12);
	let t14 = cat_w(lo(t11), t13);
	x13 = t14;
	res = x13;
	return res;
}

/// `clif_rows_col`.
#[inline(always)]
unsafe fn b79_ssl_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3: u64 = 0;
	let mut x4 = [Z; 8];
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11 = [Z; 16];
	let mut x12 = [Z; 16];
	let mut x13 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	x3 = 0u64;
	let t0 = [Z; 8];
	x4 = t0;
	x3 = x1;
	x4 = x2;
	x5 = (x0.wrapping_add((x3).wrapping_add(24u64) as usize) as *const u32).read_unaligned();
	x6 = ((((((x5) as i32)) as i64)) as u64);
	x7 = (x3).wrapping_add(24u64);
	x8 = ((x7) & (18446744073709551608u64));
	x9 = (x6).wrapping_mul(8u64);
	x10 = (x8).wrapping_add(x9);
	let t1 = cat_w(lo(x4), [Z; 8]);
	x11 = t1;
	let t2: u64 = 776u64;
	let t3 = splat((t2) as u32);
	let t4 = mulhi_r(lo(x11), t3);
	let t5 = mul_r(lo(x11), t3);
	let t6 = mla_r(t4, t3, hi(x11));
	let t7 = cat_w(t5, t6);
	x12 = t7;
	let t8: u64 = x10;
	let t9 = splat((t8) as u32);
	let t10 = splat(((t8) >> 32) as u32);
	let t11 = add_r(t9, lo(x12));
	let t12 = clt_r(t11, t9);
	let t13 = adc_r(t10, hi(x12), t12);
	let t14 = cat_w(lo(t11), t13);
	x13 = t14;
	res = x13;
	return res;
}

/// `clif_rows_col`.
#[inline(always)]
unsafe fn b79_lsl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3: u64 = 0;
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 16];
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9 = [Z; 16];
	let mut x10 = [Z; 16];
	let mut x11 = [Z; 16];
	let mut x12 = [Z; 16];
	let mut x13 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = 0u64;
	let t0 = [Z; 8];
	x4 = t0;
	x3 = x1;
	x4 = x2;
	let t1: u64 = (x3).wrapping_add(24u64);
	let t2 = splat((t1) as u32);
	let t3 = splat(((t1) >> 32) as u32);
	let t4 = add_r(lo(x0), t2);
	let t5 = clt_r(t4, lo(x0));
	let t6 = adc_r(hi(x0), t3, t5);
	let t7 = cat_w(lo(t4), t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9: [uint32x4_t; 8] = hi(t7);
	let t10 = addrs(t8, t9, live);
	let mut t11 = [Z; 8];
	t11 = ldj_u32(|j| (t10[j] as *const u8) as *const u8);
	x5 = t11;
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x5[r]))));
	let t13 = cat_w(lo(x5), lo(t12));
	x6 = t13;
	x7 = (x3).wrapping_add(24u64);
	x8 = ((x7) & (18446744073709551608u64));
	let t14: u64 = 8u64;
	let t15 = splat((t14) as u32);
	let t16 = mulhi_r(lo(x6), t15);
	let t17 = mul_r(lo(x6), t15);
	let t18 = mla_r(t16, t15, hi(x6));
	let t19 = cat_w(t17, t18);
	x9 = t19;
	let t20: u64 = x8;
	let t21 = splat((t20) as u32);
	let t22 = splat(((t20) >> 32) as u32);
	let t23 = add_r(t21, lo(x9));
	let t24 = clt_r(t23, t21);
	let t25 = adc_r(t22, hi(x9), t24);
	let t26 = cat_w(lo(t23), t25);
	x10 = t26;
	let t27 = cat_w(lo(x4), [Z; 8]);
	x11 = t27;
	let t28: u64 = 776u64;
	let t29 = splat((t28) as u32);
	let t30 = mulhi_r(lo(x11), t29);
	let t31 = mul_r(lo(x11), t29);
	let t32 = mla_r(t30, t29, hi(x11));
	let t33 = cat_w(t31, t32);
	x12 = t33;
	let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x10[r], x12[r]));
	let t35 = clt_r(t34, lo(x10));
	let t36 = adc_r(hi(x10), hi(x12), t35);
	let t37 = cat_w(lo(t34), t36);
	x13 = t37;
	res = x13;
	return res;
}

/// `clif_rows_col`.
#[inline(always)]
unsafe fn b79_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t7[r]));
	let t9 = clt_r(t8, lo(x0));
	let t10 = adc_r(hi(x0), hi(t7), t9);
	let t11 = cat_w(lo(t8), t10);
	let t12: [uint32x4_t; 8] = lo(t11);
	let t13: [uint32x4_t; 8] = hi(t11);
	let t14 = addrs(t12, t13, live);
	let mut t15 = [Z; 8];
	t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	x5 = t15;
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x5[r]))));
	let t17 = cat_w(lo(x5), lo(t16));
	x6 = t17;
	let t18: u64 = 24u64;
	let t19 = splat((t18) as u32);
	let t20 = add_r(lo(x3), t19);
	let t21 = clt_r(t20, lo(x3));
	let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t21[r]));
	let t23 = cat_w(lo(t20), t22);
	x7 = t23;
	let t24: u64 = 18446744073709551608u64;
	let t25 = splat((t24) as u32);
	let t26 = splat(((t24) >> 32) as u32);
	let t27 = and_r(lo(x7), t25);
	let t28 = and_r(hi(x7), t26);
	let t29 = cat_w(t27, t28);
	x8 = t29;
	let t30: u64 = 8u64;
	let t31 = splat((t30) as u32);
	let t32 = mulhi_r(lo(x6), t31);
	let t33 = mul_r(lo(x6), t31);
	let t34 = mla_r(t32, t31, hi(x6));
	let t35 = cat_w(t33, t34);
	x9 = t35;
	let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x9[r]));
	let t37 = clt_r(t36, lo(x8));
	let t38 = adc_r(hi(x8), hi(x9), t37);
	let t39 = cat_w(lo(t36), t38);
	x10 = t39;
	let t40 = cat_w(lo(x4), [Z; 8]);
	x11 = t40;
	let t41: u64 = 776u64;
	let t42 = splat((t41) as u32);
	let t43 = mulhi_r(lo(x11), t42);
	let t44 = mul_r(lo(x11), t42);
	let t45 = mla_r(t43, t42, hi(x11));
	let t46 = cat_w(t44, t45);
	x12 = t46;
	let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x10[r], x12[r]));
	let t48 = clt_r(t47, lo(x10));
	let t49 = adc_r(hi(x10), hi(x12), t48);
	let t50 = cat_w(lo(t47), t49);
	x13 = t50;
	res = x13;
	return res;
}

/// `clif_col_get`.
#[inline]
unsafe fn b80_llll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t18 = b93_l_p(l, lid0, live, x24);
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
	let t112: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t111[r]));
	let t113 = clt_r(t112, lo(x0));
	let t114 = adc_r(hi(x0), hi(t111), t113);
	let t115 = cat_w(lo(t112), t114);
	let t116: [uint32x4_t; 8] = lo(t115);
	let t117: [uint32x4_t; 8] = hi(t115);
	let t118 = addrs(t116, t117, live);
	let mut t119 = [Z; 16];
	t119 = ldj_u64(|j| (t118[j] as *const u8) as *const u8);
	x8 = t119;
	let t120: u64 = 1u64;
	let t121 = splat((t120) as u32);
	let t122 = and_r(lo(x8), t121);
	let t123 = cat_w(lo(t122), [Z; 8]);
	x41 = t123;
	let t124: u64 = 0u64;
	let t125 = splat((t124) as u32);
	let t126: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x41[r], x41[(r + 8)], t125[r], Z));
	let t127 = mvn_r(t126);
	let t128: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t127[r]));
	x42 = t128;
	let t129 = splat(((0i32) as u32));
	let t130 = cne_r(x42, t129);
	let t131 = and_r(t130, live);
	if any(&t131) {
		let t132: u64 = 18446744073709551614u64;
		let t133 = splat((t132) as u32);
		let t134 = splat(((t132) >> 32) as u32);
		let t135 = and_r(lo(x8), t133);
		let t136 = and_r(hi(x8), t134);
		let t137 = cat_w(t135, t136);
		x43 = t137;
		let t138: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x4[r], x43[r]));
		let t139 = clt_r(t138, lo(x4));
		let t140 = adc_r(hi(x4), hi(x43), t139);
		let t141 = cat_w(lo(t138), t140);
		x44 = t141;
		let t142: [uint32x4_t; 8] = lo(x7);
		x45 = t142;
		let t143 = b94_lll_p(l, lid0, live, x0, x44, x45);
		x46 = t143;
		x47 = x46;
		x9 = x47;
	} else {
		let t144: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x4[r]));
		let t145 = clt_r(t144, lo(x0));
		let t146 = adc_r(hi(x0), hi(x4), t145);
		let t147 = cat_w(lo(t144), t146);
		let t148: [uint32x4_t; 8] = lo(t147);
		let t149: [uint32x4_t; 8] = hi(t147);
		let t150 = addrs(t148, t149, live);
		let mut t151 = [Z; 8];
		t151 = ldj_u32(|j| (t150[j] as *const u8) as *const u8);
		x48 = t151;
		let t152 = b95_llll_p(l, lid0, live, x0, x4, x5, x6);
		x10 = t152;
		let t153 = splat(4u32);
		let t154 = ceq_r(x48, t153);
		let t155: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t154[r]));
		x49 = t155;
		let t156 = cne_r(x49, t129);
		let t157 = and_r(t156, live);
		if any(&t157) {
			let t158: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x10[r]));
			let t159 = clt_r(t158, lo(x0));
			let t160 = adc_r(hi(x0), hi(x10), t159);
			let t161 = cat_w(lo(t158), t160);
			let t162: [uint32x4_t; 8] = lo(t161);
			let t163: [uint32x4_t; 8] = hi(t161);
			let t164 = addrs(t162, t163, live);
			let mut t165 = [Z; 8];
			t165 = ldj_u32(|j| (t164[j] as *const u8) as *const u8);
			x12 = t165;
			let t166 = cat_w(lo(x12), [Z; 8]);
			x13 = t166;
			let t167: u64 = 4u64;
			let t168 = splat((t167) as u32);
			let t169 = add_r(lo(x4), t168);
			let t170 = clt_r(t169, lo(x4));
			let t171: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t170[r]));
			let t172 = cat_w(lo(t169), t171);
			let t173: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t172[r]));
			let t174 = clt_r(t173, lo(x0));
			let t175 = adc_r(hi(x0), hi(t172), t174);
			let t176 = cat_w(lo(t173), t175);
			let t177: [uint32x4_t; 8] = lo(t176);
			let t178: [uint32x4_t; 8] = hi(t176);
			let t179 = addrs(t177, t178, live);
			let mut t180 = [Z; 8];
			t180 = ldj_u32(|j| (t179[j] as *const u8) as *const u8);
			x14 = t180;
			let t181 = ceq_r(x14, t1);
			let t182: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t181[r]));
			x50 = t182;
			let t183 = cne_r(x50, t129);
			let t184 = and_r(t183, live);
			if any(&t184) {
				x51 = x13;
				x15 = x51;
			} else {
				let t185 = splat(((18446744071562067968u64) as u32));
				let t186 = ceq_r(x14, t185);
				let t187: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t186[r]));
				x52 = t187;
				let t188 = cne_r(x52, t129);
				let t189 = and_r(t188, live);
				if any(&t189) {
					let t190: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x12[r]))));
					let t191 = cat_w(lo(x12), lo(t190));
					x53 = t191;
					x54 = x53;
					x16 = x54;
				} else {
					let t192: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x14[r]))));
					let t193 = cat_w(lo(x14), lo(t192));
					x55 = t193;
					let t194: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x55[r]));
					let t195: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x55[(r + 8)]), vshrq_n_u32::<29>(x55[r])));
					let t196 = cat_w(t194, t195);
					x56 = t196;
					let t197: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x4[r], x56[r]));
					let t198 = clt_r(t197, lo(x4));
					let t199 = adc_r(hi(x4), hi(x56), t198);
					let t200 = cat_w(lo(t197), t199);
					x17 = t200;
					let t201: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x17[r]));
					let t202 = clt_r(t201, lo(x0));
					let t203 = adc_r(hi(x0), hi(x17), t202);
					let t204 = cat_w(lo(t201), t203);
					let t205: [uint32x4_t; 8] = lo(t204);
					let t206: [uint32x4_t; 8] = hi(t204);
					let t207 = addrs(t205, t206, live);
					let mut t208 = [Z; 8];
					t208 = ldj_u32(|j| (t207[j] as *const u8) as *const u8);
					x57 = t208;
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					let t209 = splat(x59);
					x18 = t209;
					x19 = x60;
					let mut t210 = live;
					let mut t211 = [Z; 8];
					loop {
						// Lanes part: each its own rounds.
						let t212 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
						t210 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t210[r], t211[r]), t212[r]));
						if !(any(&t210)) { break; }
						let mut t213 = [Z; 8];
						let t214 = clt_r(x18, x19);
						let t215: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t214[r]));
						x61 = t215;
						let t216 = cne_r(x61, t129);
						let t217 = and_r(t216, t210);
						if any(&t217) {
							let t218 = sub_r(x19, x18);
							x62 = bsl_r(t210, t218, x62);
							let t219: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32(((1u32) & 31) as i32))));
							x63 = bsl_r(t210, t219, x63);
							let t220 = add_r(x18, x63);
							x64 = bsl_r(t210, t220, x64);
							let t221 = cat_w(lo(x64), [Z; 8]);
							x65 = bsl_w(t210, t221, x65);
							let t222: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x65[r]));
							let t223: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x65[(r + 8)]), vshrq_n_u32::<29>(x65[r])));
							let t224 = cat_w(t222, t223);
							x66 = bsl_w(t210, t224, x66);
							let t225: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x17[r], x66[r]));
							let t226 = clt_r(t225, lo(x17));
							let t227 = adc_r(hi(x17), hi(x66), t226);
							let t228 = cat_w(lo(t225), t227);
							x67 = bsl_w(t210, t228, x67);
							let t229: u64 = 8u64;
							let t230 = splat((t229) as u32);
							let t231 = add_r(lo(x67), t230);
							let t232 = clt_r(t231, lo(x67));
							let t233: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x67[(r + 8)], Z, t232[r]));
							let t234 = cat_w(lo(t231), t233);
							let t235: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t234[r]));
							let t236 = clt_r(t235, lo(x0));
							let t237 = adc_r(hi(x0), hi(t234), t236);
							let t238 = cat_w(lo(t235), t237);
							let t239: [uint32x4_t; 8] = lo(t238);
							let t240: [uint32x4_t; 8] = hi(t238);
							let t241 = addrs(t239, t240, t210);
							let mut t242 = [Z; 8];
							t242 = ldj_u32(|j| (t241[j] as *const u8) as *const u8);
							x68 = bsl_r(t210, t242, x68);
							let t243 = cle_r(x68, x6);
							let t244: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t243[r]));
							x69 = bsl_r(t210, t244, x69);
							let t245 = splat(1u32);
							let t246 = add_r(x64, t245);
							x70 = bsl_r(t210, t246, x70);
							let t247 = cne_r(x69, t129);
							let mut t248 = [Z; 8];
							let t249 = and_r(t210, t247);
							let t250 = bic_r(t210, t247);
							{
								t248 = bsl_r(t249, x70, t248);
							}
							{
								t248 = bsl_r(t250, x18, t248);
							}
							x71 = bsl_r(t210, t248, x71);
							let t251 = cne_r(x69, t129);
							let mut t252 = [Z; 8];
							let t253 = and_r(t210, t251);
							let t254 = bic_r(t210, t251);
							{
								t252 = bsl_r(t253, x19, t252);
							}
							{
								t252 = bsl_r(t254, x64, t252);
							}
							x72 = bsl_r(t210, t252, x72);
							x73 = bsl_r(t210, x71, x73);
							x74 = bsl_r(t210, x72, x74);
							x18 = bsl_r(t210, x73, x18);
							x19 = bsl_r(t210, x74, x19);
							t213 = orr_r(t213, t210);
						} else {
							x75 = bsl_r(t210, x18, x75);
							x20 = bsl_r(t210, x75, x20);
							t211 = orr_r(t211, t210);
						}
					}
					let t255 = cat_w(lo(x20), [Z; 8]);
					x76 = t255;
					let t256: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x76[r]));
					let t257: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x76[(r + 8)]), vshrq_n_u32::<29>(x76[r])));
					let t258 = cat_w(t256, t257);
					x77 = t258;
					let t259: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x17[r], x77[r]));
					let t260 = clt_r(t259, lo(x17));
					let t261 = adc_r(hi(x17), hi(x77), t260);
					let t262 = cat_w(lo(t259), t261);
					x78 = t262;
					let t263: u64 = 4u64;
					let t264 = splat((t263) as u32);
					let t265 = add_r(lo(x78), t264);
					let t266 = clt_r(t265, lo(x78));
					let t267: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x78[(r + 8)], Z, t266[r]));
					let t268 = cat_w(lo(t265), t267);
					let t269: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t268[r]));
					let t270 = clt_r(t269, lo(x0));
					let t271 = adc_r(hi(x0), hi(t268), t270);
					let t272 = cat_w(lo(t269), t271);
					let t273: [uint32x4_t; 8] = lo(t272);
					let t274: [uint32x4_t; 8] = hi(t272);
					let t275 = addrs(t273, t274, live);
					let mut t276 = [Z; 8];
					t276 = ldj_u32(|j| (t275[j] as *const u8) as *const u8);
					x79 = t276;
					let t277 = cat_w(lo(x79), [Z; 8]);
					x80 = t277;
					let t278 = cat_w([Z; 8], lo(x80));
					x81 = t278;
					let t279: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x81[r], x13[r]));
					let t280: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x81[(r + 8)], x13[(r + 8)]));
					let t281 = cat_w(t279, t280);
					x82 = t281;
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			let t282: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x10[r]));
			let t283 = clt_r(t282, lo(x0));
			let t284 = adc_r(hi(x0), hi(x10), t283);
			let t285 = cat_w(lo(t282), t284);
			let t286: [uint32x4_t; 8] = lo(t285);
			let t287: [uint32x4_t; 8] = hi(t285);
			let t288 = addrs(t286, t287, live);
			let mut t289 = [Z; 16];
			t289 = ldj_u64(|j| (t288[j] as *const u8) as *const u8);
			x86 = t289;
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = x88;
	}
	res = x9;
	return res;
}

/// `delta_touch`.
#[inline(always)]
unsafe fn b81_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: u64 = 0u64;
	let t1 = splat((t0) as u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x0[r], x0[(r + 8)], t1[r], Z));
	let t3 = mvn_r(t2);
	let t4 = and_r(t3, live);
	if any(&t4) {
		let t5 = b96_ls_p(l, lid0, live, x0, x1);
	}
}

/// `delta_touch`.
#[inline(always)]
unsafe fn b81_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32) {
	let mut live = splat(u32::MAX);
	let t0: u64 = 0u64;
	let t1 = splat((t0) as u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x0[r], x0[(r + 8)], t1[r], Z));
	let t3 = mvn_r(t2);
	if any(&t3) {
		let t4 = b96_ls_f(l, lid0, x0, x1);
	}
}

/// `rel_get`.
#[inline(always)]
unsafe fn b82_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b97_lslls_p(l, lid0, live, x0, 0u64, x1, x2, 0u64);
	res = t0;
	return res;
}

/// `rel_get`.
#[inline(always)]
unsafe fn b82_lll_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = b97_lslls_p(l, lid0, splat(u32::MAX), x0, 0u64, x1, x2, 0u64);
	res = t0;
	return res;
}

/// `ukl_sg_inclusive_sum_total`.
#[inline(always)]
unsafe fn b83_llp7_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = b84_ll_f(l, lid0, x0, x1);
	x3 = t0;
	let t1 = b87_ls_f(l, lid0, x3, 31u32);
	(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = t1;
	res = x3;
	return res;
}

/// `ukl_sg_inclusive_sum`.
#[inline(always)]
unsafe fn b84_ll_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = b99_ll_f(l, lid0, x0, x1);
	res = t0;
	return res;
}


/// `ukl_sg_shuffle`.
#[inline(always)]
unsafe fn b86_ll_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
unsafe fn b87_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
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

/// `ukl_sg_sum`.
#[inline(always)]
unsafe fn b88_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8]) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b101_l_f(l, lid0, x0);
	res = t0;
	return res;
}


/// `ukl_tg_exclusive_max`.
#[inline(always)]
unsafe fn b90_lisr8_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6: u32 = 0;
	let mut x7 = [Z; 8];
	let mut x8: u32 = 0;
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 8];
	let mut x11 = [Z; 8];
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15_0 = [Z; 8];
	let mut x15_4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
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
		let t3 = b103_ls_f(l, lid0, x7, x8);
		x9 = t3;
		let t4 = splat(x8);
		let t5 = cge_r(x4, t4);
		let t6 = cgt_r(x9, x7);
		let t7 = and_r(t5, t6);
		{
			x7 = bsl_r(t7, x9, x7);
		}
		x8 = (x8).wrapping_shl((1u32) as u32);
	}
	let t8 = b103_ls_f(l, lid0, x7, 1u32);
	x10 = t8;
	let t9 = [Z; 8];
	let t10 = ceq_r(x4, t9);
	{
		x10 = bsl_r(t10, t9, x10);
	}
	let t11 = splat(31u32);
	let t12 = ceq_r(x4, t11);
	{
		let t13 = words8(x5);
		stj_u32(t12, x7, |j| (arg8 as *mut u32).add(t13[j] as usize) as *mut u8);
	}
	b3__f(l, lid0);
	x11 = t9;
	x12 = 0u32;
	x13 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x13) < (x6))) { break; }
		x14 = (arg8.wrapping_add((((x13) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t14 = splat(x13);
		let t15 = clt_r(t14, x5);
		let t16 = splat(x14);
		let t17 = cgt_r(t16, x11);
		let t18 = and_r(t15, t17);
		{
			let t19 = splat(x14);
			x11 = bsl_r(t18, t19, x11);
		}
		if ((x14) > (x12)) {
			x12 = x14;
		}
		let t20 = x13;
		x13 = (x13).wrapping_add(1u32);
	}
	b3__f(l, lid0);
	let t21 = cgt_r(x11, x10);
	let mut t22 = [Z; 8];
	let t23 = mvn_r(t21);
	{
		t22 = bsl_r(t21, x11, t22);
	}
	{
		t22 = bsl_r(t23, x10, t22);
	}
	x15_0 = t22;
	x15_4 = x12;
	let mut t24 = [[0u8; 8]; 32];
	let t25 = words8(x15_0);
	for j in 0..32 { (t24[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t25[j]); (t24[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4); }
	for j in 0..32 { { res[j] = (((t24.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `ukl_atomic_max`.
#[inline(always)]
unsafe fn b91_o5l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5_x0: *const u8, x1: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(live[r], x1[r], Z));
	let t1 = vmaxvq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(t0[0], t0[1]), t0[2]), t0[3]), t0[4]), t0[5]), t0[6]), t0[7]));
	if t1 != 0 { AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(t1, Relaxed); }
	return res;
}

/// `clif_rows_len`.
#[inline(always)]
unsafe fn b92_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64) -> u32 {
	let mut x2: u64 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	x3 = (x0.wrapping_add(x2 as usize) as *const u32).read_unaligned();
	res = x3;
	return res;
}

/// `clif_rows_len`.
#[inline(always)]
unsafe fn b92_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64) -> u32 {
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

/// `clif_rows_len`.
#[inline(always)]
unsafe fn b92_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	let t0: u64 = x2;
	let t1 = splat((t0) as u32);
	let t2 = splat(((t0) >> 32) as u32);
	let t3 = add_r(lo(x0), t1);
	let t4 = clt_r(t3, lo(x0));
	let t5 = adc_r(hi(x0), t2, t4);
	let t6 = cat_w(lo(t3), t5);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8: [uint32x4_t; 8] = hi(t6);
	let t9 = addrs(t7, t8, live);
	let mut t10 = [Z; 8];
	t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
	x3 = t10;
	res = x3;
	return res;
}

/// `clif_rows_len`.
#[inline(always)]
unsafe fn b92_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	x2 = 0u64;
	x2 = x1;
	let t0: u64 = x2;
	let t1 = splat((t0) as u32);
	let t2 = splat(((t0) >> 32) as u32);
	let t3 = add_r(lo(x0), t1);
	let t4 = clt_r(t3, lo(x0));
	let t5 = adc_r(hi(x0), t2, t4);
	let t6 = cat_w(lo(t3), t5);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8: [uint32x4_t; 8] = hi(t6);
	let t9 = addrs(t7, t8, splat(u32::MAX));
	let mut t10 = [Z; 8];
	t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
	x3 = t10;
	res = x3;
	return res;
}

/// `ukl_clz64`.
#[inline(always)]
unsafe fn b93_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqzq_u32(x0[(r + 8)]), vaddq_u32(vclzq_u32(x0[r]), vdupq_n_u32(32)), vclzq_u32(x0[(r + 8)])));
	res = t0;
	return res;
}

/// `clif_col_sealed`.
#[inline]
unsafe fn b94_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x3[r]));
	let t4 = clt_r(t3, lo(x0));
	let t5 = adc_r(hi(x0), hi(x3), t4);
	let t6 = cat_w(lo(t3), t5);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8: [uint32x4_t; 8] = hi(t6);
	let t9 = addrs(t7, t8, live);
	let mut t10 = [Z; 8];
	t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
	x6 = t10;
	let t11: u64 = 4u64;
	let t12 = splat((t11) as u32);
	let t13 = add_r(lo(x3), t12);
	let t14 = clt_r(t13, lo(x3));
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t14[r]));
	let t16 = cat_w(lo(t13), t15);
	let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t16[r]));
	let t18 = clt_r(t17, lo(x0));
	let t19 = adc_r(hi(x0), hi(t16), t18);
	let t20 = cat_w(lo(t17), t19);
	let t21: [uint32x4_t; 8] = lo(t20);
	let t22: [uint32x4_t; 8] = hi(t20);
	let t23 = addrs(t21, t22, live);
	let mut t24 = [Z; 8];
	t24 = ldj_u32(|j| (t23[j] as *const u8) as *const u8);
	x27 = t24;
	let t25 = cat_w(lo(x27), [Z; 8]);
	x7 = t25;
	let t26: u64 = 24u64;
	let t27 = splat((t26) as u32);
	let t28 = add_r(lo(x3), t27);
	let t29 = clt_r(t28, lo(x3));
	let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t29[r]));
	let t31 = cat_w(lo(t28), t30);
	let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t31[r]));
	let t33 = clt_r(t32, lo(x0));
	let t34 = adc_r(hi(x0), hi(t31), t33);
	let t35 = cat_w(lo(t32), t34);
	let t36: [uint32x4_t; 8] = lo(t35);
	let t37: [uint32x4_t; 8] = hi(t35);
	let t38 = addrs(t36, t37, live);
	let mut t39 = [Z; 16];
	t39 = ldj_u64(|j| (t38[j] as *const u8) as *const u8);
	x8 = t39;
	x28 = 1u64;
	let t40: [uint32x4_t; 8] = lo(x7);
	let t41 = splat(63u32);
	let t42 = and_r(t40, t41);
	let t43: u64 = x28;
	let t44 = splat((t43) as u32);
	let t45 = splat(((t43) >> 32) as u32);
	let t46: [uint32x4_t; 8] = lo(t42);
	let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t46[r], vdupq_n_u32(63)));
	let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t44[r], vreinterpretq_s32_u32(t47[r])));
	let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t45[r], vreinterpretq_s32_u32(t47[r])), vshlq_u32(t44[r], vsubq_s32(vreinterpretq_s32_u32(t47[r]), vdupq_n_s32(32)))));
	let t50 = cat_w(t48, t49);
	x29 = t50;
	let t51: u64 = 18446744073709551615u64;
	let t52 = splat((t51) as u32);
	let t53 = splat(((t51) >> 32) as u32);
	let t54 = add_r(lo(x29), t52);
	let t55 = clt_r(t54, lo(x29));
	let t56 = adc_r(hi(x29), t53, t55);
	let t57 = cat_w(lo(t54), t56);
	x30 = t57;
	let t58: u64 = 64u64;
	let t59 = splat((t58) as u32);
	let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x7[r], x7[(r + 8)], t59[r], Z));
	let t61 = mvn_r(t60);
	let t62: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t61[r]));
	x31 = t62;
	x32 = 18446744073709551615u64;
	let t63 = splat(((0i32) as u32));
	let t64 = cne_r(x31, t63);
	let mut t65 = [Z; 16];
	let t66 = and_r(live, t64);
	let t67 = bic_r(live, t64);
	{
		let t68 = splat64(x32);
		t65 = bsl_w(t66, t68, t65);
	}
	{
		t65 = bsl_w(t67, x30, t65);
	}
	x9 = t65;
	let t69 = ceq_r(x6, t1);
	let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t69[r]));
	x33 = t70;
	let t71 = cne_r(x33, t63);
	let t72 = and_r(t71, live);
	if any(&t72) {
		x34 = x8;
		x10 = x34;
	} else {
		let t73: u64 = 48u64;
		let t74 = splat((t73) as u32);
		let t75 = add_r(lo(x3), t74);
		let t76 = clt_r(t75, lo(x3));
		let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t76[r]));
		let t78 = cat_w(lo(t75), t77);
		let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t78[r]));
		let t80 = clt_r(t79, lo(x0));
		let t81 = adc_r(hi(x0), hi(t78), t80);
		let t82 = cat_w(lo(t79), t81);
		let t83: [uint32x4_t; 8] = lo(t82);
		let t84: [uint32x4_t; 8] = hi(t82);
		let t85 = addrs(t83, t84, live);
		let mut t86 = [Z; 8];
		t86 = ldj_u32(|j| (t85[j] as *const u8) as *const u8);
		x35 = t86;
		let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x35[r]))));
		let t88 = cat_w(lo(x35), lo(t87));
		x36 = t88;
		let t89: u64 = 48u64;
		let t90 = splat((t89) as u32);
		let t91 = add_r(lo(x3), t90);
		let t92 = clt_r(t91, lo(x3));
		let t93: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t92[r]));
		let t94 = cat_w(lo(t91), t93);
		x37 = t94;
		let t95: u64 = 18446744073709551608u64;
		let t96 = splat((t95) as u32);
		let t97 = splat(((t95) >> 32) as u32);
		let t98 = and_r(lo(x37), t96);
		let t99 = and_r(hi(x37), t97);
		let t100 = cat_w(t98, t99);
		x38 = t100;
		let t101: u64 = 8u64;
		let t102 = splat((t101) as u32);
		let t103 = mulhi_r(lo(x36), t102);
		let t104 = mul_r(lo(x36), t102);
		let t105 = mla_r(t103, t102, hi(x36));
		let t106 = cat_w(t104, t105);
		x39 = t106;
		let t107: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x38[r], x39[r]));
		let t108 = clt_r(t107, lo(x38));
		let t109 = adc_r(hi(x38), hi(x39), t108);
		let t110 = cat_w(lo(t107), t109);
		x11 = t110;
		let t111 = splat(1u32);
		let t112 = ceq_r(x6, t111);
		let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t112[r]));
		x40 = t113;
		let t114 = cne_r(x40, t63);
		let t115 = and_r(t114, live);
		if any(&t115) {
			let t116: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x5[r], x7[r]));
			let t117: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x5[r], x7[r]));
			let t118: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t116[r], x5[r], x7[(r + 8)]), x7[r], x5[(r + 8)]));
			let t119 = cat_w(t117, t118);
			x41 = t119;
			let t120: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x41[r]), vshlq_n_u32::<26>(x41[(r + 8)])));
			let t121: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x41[(r + 8)]));
			let t122 = cat_w(t120, t121);
			x42 = t122;
			let t123: u64 = 63u64;
			let t124 = splat((t123) as u32);
			let t125 = and_r(lo(x41), t124);
			let t126 = cat_w(lo(t125), [Z; 8]);
			x43 = t126;
			let t127: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x42[r]));
			let t128: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x42[(r + 8)]), vshrq_n_u32::<29>(x42[r])));
			let t129 = cat_w(t127, t128);
			x44 = t129;
			let t130: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x11[r], x44[r]));
			let t131 = clt_r(t130, lo(x11));
			let t132 = adc_r(hi(x11), hi(x44), t131);
			let t133 = cat_w(lo(t130), t132);
			x45 = t133;
			let t134: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x45[r]));
			let t135 = clt_r(t134, lo(x0));
			let t136 = adc_r(hi(x0), hi(x45), t135);
			let t137 = cat_w(lo(t134), t136);
			let t138: [uint32x4_t; 8] = lo(t137);
			let t139: [uint32x4_t; 8] = hi(t137);
			let t140 = addrs(t138, t139, live);
			let mut t141 = [Z; 16];
			t141 = ldj_u64(|j| (t140[j] as *const u8) as *const u8);
			x46 = t141;
			let t142: u64 = 8u64;
			let t143 = splat((t142) as u32);
			let t144 = add_r(lo(x45), t143);
			let t145 = clt_r(t144, lo(x45));
			let t146: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x45[(r + 8)], Z, t145[r]));
			let t147 = cat_w(lo(t144), t146);
			let t148: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t147[r]));
			let t149 = clt_r(t148, lo(x0));
			let t150 = adc_r(hi(x0), hi(t147), t149);
			let t151 = cat_w(lo(t148), t150);
			let t152: [uint32x4_t; 8] = lo(t151);
			let t153: [uint32x4_t; 8] = hi(t151);
			let t154 = addrs(t152, t153, live);
			let mut t155 = [Z; 16];
			t155 = ldj_u64(|j| (t154[j] as *const u8) as *const u8);
			x47 = t155;
			let t156: [uint32x4_t; 8] = lo(x43);
			let t157 = and_r(t156, t41);
			let t158: [uint32x4_t; 8] = lo(t157);
			let t159: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t158[r], vdupq_n_u32(63)));
			let t160: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x46[r], vnegq_s32(vreinterpretq_s32_u32(t159[r]))), vshlq_u32(x46[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t159[r])))));
			let t161: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x46[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t159[r]))));
			let t162 = cat_w(t160, t161);
			x48 = t162;
			let t163: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x47[r]));
			let t164: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x47[(r + 8)]), vshrq_n_u32::<31>(x47[r])));
			let t165 = cat_w(t163, t164);
			x49 = t165;
			let t166: u64 = 63u64;
			let t167 = splat((t166) as u32);
			let t168 = clt_r(t167, lo(x43));
			let t169 = sub_r(t167, lo(x43));
			let t170: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x43[(r + 8)], t168[r]));
			let t171 = cat_w(t169, t170);
			x50 = t171;
			let t172: [uint32x4_t; 8] = lo(x50);
			let t173 = and_r(t172, t41);
			let t174: [uint32x4_t; 8] = lo(t173);
			let t175: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t174[r], vdupq_n_u32(63)));
			let t176: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x49[r], vreinterpretq_s32_u32(t175[r])));
			let t177: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x49[(r + 8)], vreinterpretq_s32_u32(t175[r])), vshlq_u32(x49[r], vsubq_s32(vreinterpretq_s32_u32(t175[r]), vdupq_n_s32(32)))));
			let t178 = cat_w(t176, t177);
			x51 = t178;
			let t179: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x48[r], x51[r]));
			let t180: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x48[(r + 8)], x51[(r + 8)]));
			let t181 = cat_w(t179, t180);
			x52 = t181;
			let t182: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x52[r], x9[r]));
			let t183: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x52[(r + 8)], x9[(r + 8)]));
			let t184 = cat_w(t182, t183);
			x53 = t184;
			let t185: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x53[r]));
			let t186 = clt_r(t185, lo(x8));
			let t187 = adc_r(hi(x8), hi(x53), t186);
			let t188 = cat_w(lo(t185), t187);
			x54 = t188;
			x55 = x54;
			x12 = x55;
		} else {
			let t189 = splat(3u32);
			let t190 = ceq_r(x6, t189);
			let t191: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t190[r]));
			x56 = t191;
			let t192 = cne_r(x56, t63);
			let t193 = and_r(t192, live);
			if any(&t193) {
				let t194: u64 = 32u64;
				let t195 = splat((t194) as u32);
				let t196 = add_r(lo(x3), t195);
				let t197 = clt_r(t196, lo(x3));
				let t198: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t197[r]));
				let t199 = cat_w(lo(t196), t198);
				let t200: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t199[r]));
				let t201 = clt_r(t200, lo(x0));
				let t202 = adc_r(hi(x0), hi(t199), t201);
				let t203 = cat_w(lo(t200), t202);
				let t204: [uint32x4_t; 8] = lo(t203);
				let t205: [uint32x4_t; 8] = hi(t203);
				let t206 = addrs(t204, t205, live);
				let mut t207 = [Z; 16];
				t207 = ldj_u64(|j| (t206[j] as *const u8) as *const u8);
				x57 = t207;
				let t208: u64 = 40u64;
				let t209 = splat((t208) as u32);
				let t210 = add_r(lo(x3), t209);
				let t211 = clt_r(t210, lo(x3));
				let t212: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t211[r]));
				let t213 = cat_w(lo(t210), t212);
				let t214: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t213[r]));
				let t215 = clt_r(t214, lo(x0));
				let t216 = adc_r(hi(x0), hi(t213), t215);
				let t217 = cat_w(lo(t214), t216);
				let t218: [uint32x4_t; 8] = lo(t217);
				let t219: [uint32x4_t; 8] = hi(t217);
				let t220 = addrs(t218, t219, live);
				let mut t221 = [Z; 16];
				t221 = ldj_u64(|j| (t220[j] as *const u8) as *const u8);
				x14 = t221;
				let t222 = vdupq_n_s32(((((16i64) as u32)) & 63) as i32);
				let t223: [uint32x4_t; 8] = [vcgeq_s32(t222, vdupq_n_s32(32)), vcgeq_s32(t222, vdupq_n_s32(32)), vcgeq_s32(t222, vdupq_n_s32(32)), vcgeq_s32(t222, vdupq_n_s32(32)), vcgeq_s32(t222, vdupq_n_s32(32)), vcgeq_s32(t222, vdupq_n_s32(32)), vcgeq_s32(t222, vdupq_n_s32(32)), vcgeq_s32(t222, vdupq_n_s32(32))];
				let t224: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(t223[r], vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x57[(r + 8)]), vsubq_s32(vdupq_n_s32(32), t222))), vorrq_u32(vshlq_u32(x57[r], vnegq_s32(t222)), vshlq_u32(x57[(r + 8)], vsubq_s32(vdupq_n_s32(32), t222)))));
				let t225: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x57[(r + 8)]), vnegq_s32(t222))));
				let t226 = cat_w(t224, t225);
				x58 = t226;
				let t227: u64 = 65535u64;
				let t228 = splat((t227) as u32);
				let t229 = and_r(lo(x57), t228);
				let t230 = cat_w(lo(t229), [Z; 8]);
				x59 = t230;
				let t231: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x5[r], x58[r]));
				let t232: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x5[r], x58[r]));
				let t233: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t231[r], x5[r], x58[(r + 8)]), x58[r], x5[(r + 8)]));
				let t234 = cat_w(t232, t233);
				x60 = t234;
				let t235: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x5[r], x59[r]));
				let t236: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x5[r], x59[r]));
				let t237: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t235[r], x5[r], x59[(r + 8)]), x59[r], x5[(r + 8)]));
				let t238 = cat_w(t236, t237);
				x61 = t238;
				let t239: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<16>(x61[r]), vshlq_n_u32::<16>(x61[(r + 8)])));
				let t240: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<16>(x61[(r + 8)]));
				let t241 = cat_w(t239, t240);
				x62 = t241;
				let t242: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x60[r], x62[r]));
				let t243 = clt_r(t242, lo(x60));
				let t244 = adc_r(hi(x60), hi(x62), t243);
				let t245 = cat_w(lo(t242), t244);
				x15 = t245;
				let t246: u64 = 0u64;
				let t247 = splat((t246) as u32);
				let t248: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x7[r], x7[(r + 8)], t247[r], Z));
				let t249: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t248[r]));
				x63 = t249;
				let t250: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x5[r], x7[r]));
				let t251: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x5[r], x7[r]));
				let t252: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t250[r], x5[r], x7[(r + 8)]), x7[r], x5[(r + 8)]));
				let t253 = cat_w(t251, t252);
				x16 = t253;
				let t254 = cne_r(x63, t63);
				let t255 = and_r(t254, live);
				if any(&t255) {
					x64 = 0u64;
					x65 = x64;
					let t256 = splat64(x65);
					x17 = t256;
				} else {
					let t257: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x16[r]), vshlq_n_u32::<26>(x16[(r + 8)])));
					let t258: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x16[(r + 8)]));
					let t259 = cat_w(t257, t258);
					x66 = t259;
					let t260: u64 = 63u64;
					let t261 = splat((t260) as u32);
					let t262 = and_r(lo(x16), t261);
					let t263 = cat_w(lo(t262), [Z; 8]);
					x67 = t263;
					let t264: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x66[r]));
					let t265: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x66[(r + 8)]), vshrq_n_u32::<29>(x66[r])));
					let t266 = cat_w(t264, t265);
					x68 = t266;
					let t267: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x11[r], x68[r]));
					let t268 = clt_r(t267, lo(x11));
					let t269 = adc_r(hi(x11), hi(x68), t268);
					let t270 = cat_w(lo(t267), t269);
					x69 = t270;
					let t271: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x69[r]));
					let t272 = clt_r(t271, lo(x0));
					let t273 = adc_r(hi(x0), hi(x69), t272);
					let t274 = cat_w(lo(t271), t273);
					let t275: [uint32x4_t; 8] = lo(t274);
					let t276: [uint32x4_t; 8] = hi(t274);
					let t277 = addrs(t275, t276, live);
					let mut t278 = [Z; 16];
					t278 = ldj_u64(|j| (t277[j] as *const u8) as *const u8);
					x70 = t278;
					let t279: u64 = 8u64;
					let t280 = splat((t279) as u32);
					let t281 = add_r(lo(x69), t280);
					let t282 = clt_r(t281, lo(x69));
					let t283: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x69[(r + 8)], Z, t282[r]));
					let t284 = cat_w(lo(t281), t283);
					let t285: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t284[r]));
					let t286 = clt_r(t285, lo(x0));
					let t287 = adc_r(hi(x0), hi(t284), t286);
					let t288 = cat_w(lo(t285), t287);
					let t289: [uint32x4_t; 8] = lo(t288);
					let t290: [uint32x4_t; 8] = hi(t288);
					let t291 = addrs(t289, t290, live);
					let mut t292 = [Z; 16];
					t292 = ldj_u64(|j| (t291[j] as *const u8) as *const u8);
					x71 = t292;
					let t293: [uint32x4_t; 8] = lo(x67);
					let t294 = and_r(t293, t41);
					let t295: [uint32x4_t; 8] = lo(t294);
					let t296: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t295[r], vdupq_n_u32(63)));
					let t297: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x70[r], vnegq_s32(vreinterpretq_s32_u32(t296[r]))), vshlq_u32(x70[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t296[r])))));
					let t298: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x70[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t296[r]))));
					let t299 = cat_w(t297, t298);
					x72 = t299;
					let t300: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x71[r]));
					let t301: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x71[(r + 8)]), vshrq_n_u32::<31>(x71[r])));
					let t302 = cat_w(t300, t301);
					x73 = t302;
					let t303: u64 = 63u64;
					let t304 = splat((t303) as u32);
					let t305 = clt_r(t304, lo(x67));
					let t306 = sub_r(t304, lo(x67));
					let t307: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x67[(r + 8)], t305[r]));
					let t308 = cat_w(t306, t307);
					x74 = t308;
					let t309: [uint32x4_t; 8] = lo(x74);
					let t310 = and_r(t309, t41);
					let t311: [uint32x4_t; 8] = lo(t310);
					let t312: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t311[r], vdupq_n_u32(63)));
					let t313: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x73[r], vreinterpretq_s32_u32(t312[r])));
					let t314: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x73[(r + 8)], vreinterpretq_s32_u32(t312[r])), vshlq_u32(x73[r], vsubq_s32(vreinterpretq_s32_u32(t312[r]), vdupq_n_s32(32)))));
					let t315 = cat_w(t313, t314);
					x75 = t315;
					let t316: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x72[r], x75[r]));
					let t317: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x72[(r + 8)], x75[(r + 8)]));
					let t318 = cat_w(t316, t317);
					x76 = t318;
					let t319: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x76[r], x9[r]));
					let t320: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x76[(r + 8)], x9[(r + 8)]));
					let t321 = cat_w(t319, t320);
					x77 = t321;
					x78 = x77;
					x17 = x78;
				}
				let t322: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x15[r]));
				let t323 = clt_r(t322, lo(x8));
				let t324 = adc_r(hi(x8), hi(x15), t323);
				let t325 = cat_w(lo(t322), t324);
				x79 = t325;
				let t326: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x79[r], x14[r]));
				let t327 = clt_r(t326, lo(x79));
				let t328 = adc_r(hi(x79), hi(x14), t327);
				let t329 = cat_w(lo(t326), t328);
				x80 = t329;
				let t330: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x80[r], x17[r]));
				let t331 = clt_r(t330, lo(x80));
				let t332 = adc_r(hi(x80), hi(x17), t331);
				let t333 = cat_w(lo(t330), t332);
				x81 = t333;
				x82 = x81;
				x13 = x82;
			} else {
				let t334 = splat(2u32);
				let t335 = ceq_r(x6, t334);
				let t336: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t335[r]));
				x83 = t336;
				let t337 = cne_r(x83, t63);
				let t338 = and_r(t337, live);
				if any(&t338) {
					let t339: u64 = 12u64;
					let t340 = splat((t339) as u32);
					let t341 = add_r(lo(x3), t340);
					let t342 = clt_r(t341, lo(x3));
					let t343: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t342[r]));
					let t344 = cat_w(lo(t341), t343);
					let t345: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t344[r]));
					let t346 = clt_r(t345, lo(x0));
					let t347 = adc_r(hi(x0), hi(t344), t346);
					let t348 = cat_w(lo(t345), t347);
					let t349: [uint32x4_t; 8] = lo(t348);
					let t350: [uint32x4_t; 8] = hi(t348);
					let t351 = addrs(t349, t350, live);
					let mut t352 = [Z; 8];
					t352 = ldj_u32(|j| (t351[j] as *const u8) as *const u8);
					x84 = t352;
					let t353 = cat_w(lo(x84), [Z; 8]);
					x19 = t353;
					x85 = 1u64;
					let t354: [uint32x4_t; 8] = lo(x19);
					let t355 = and_r(t354, t41);
					let t356: u64 = x85;
					let t357 = splat((t356) as u32);
					let t358 = splat(((t356) >> 32) as u32);
					let t359: [uint32x4_t; 8] = lo(t355);
					let t360: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t359[r], vdupq_n_u32(63)));
					let t361: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t357[r], vreinterpretq_s32_u32(t360[r])));
					let t362: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t358[r], vreinterpretq_s32_u32(t360[r])), vshlq_u32(t357[r], vsubq_s32(vreinterpretq_s32_u32(t360[r]), vdupq_n_s32(32)))));
					let t363 = cat_w(t361, t362);
					x86 = t363;
					let t364: u64 = 18446744073709551615u64;
					let t365 = splat((t364) as u32);
					let t366 = splat(((t364) >> 32) as u32);
					let t367 = add_r(lo(x86), t365);
					let t368 = clt_r(t367, lo(x86));
					let t369 = adc_r(hi(x86), t366, t368);
					let t370 = cat_w(lo(t367), t369);
					x87 = t370;
					let t371: u64 = 64u64;
					let t372 = splat((t371) as u32);
					let t373: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x19[r], x19[(r + 8)], t372[r], Z));
					let t374 = mvn_r(t373);
					let t375: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t374[r]));
					x88 = t375;
					x89 = 18446744073709551615u64;
					let t376 = cne_r(x88, t63);
					let mut t377 = [Z; 16];
					let t378 = and_r(live, t376);
					let t379 = bic_r(live, t376);
					{
						let t380 = splat64(x89);
						t377 = bsl_w(t378, t380, t377);
					}
					{
						t377 = bsl_w(t379, x87, t377);
					}
					x20 = t377;
					let t381: u64 = 16u64;
					let t382 = splat((t381) as u32);
					let t383 = add_r(lo(x3), t382);
					let t384 = clt_r(t383, lo(x3));
					let t385: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t384[r]));
					let t386 = cat_w(lo(t383), t385);
					let t387: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t386[r]));
					let t388 = clt_r(t387, lo(x0));
					let t389 = adc_r(hi(x0), hi(t386), t388);
					let t390 = cat_w(lo(t387), t389);
					let t391: [uint32x4_t; 8] = lo(t390);
					let t392: [uint32x4_t; 8] = hi(t390);
					let t393 = addrs(t391, t392, live);
					let mut t394 = [Z; 8];
					t394 = ldj_u32(|j| (t393[j] as *const u8) as *const u8);
					x90 = t394;
					let t395 = cat_w(lo(x90), [Z; 8]);
					x91 = t395;
					let t396: u64 = 56u64;
					let t397 = splat((t396) as u32);
					let t398 = add_r(lo(x3), t397);
					let t399 = clt_r(t398, lo(x3));
					let t400: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t399[r]));
					let t401 = cat_w(lo(t398), t400);
					let t402: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t401[r]));
					let t403 = clt_r(t402, lo(x0));
					let t404 = adc_r(hi(x0), hi(t401), t403);
					let t405 = cat_w(lo(t402), t404);
					let t406: [uint32x4_t; 8] = lo(t405);
					let t407: [uint32x4_t; 8] = hi(t405);
					let t408 = addrs(t406, t407, live);
					let mut t409 = [Z; 8];
					t409 = ldj_u32(|j| (t408[j] as *const u8) as *const u8);
					x92 = t409;
					let t410: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x92[r]))));
					let t411 = cat_w(lo(x92), lo(t410));
					x93 = t411;
					let t412: u64 = 56u64;
					let t413 = splat((t412) as u32);
					let t414 = add_r(lo(x3), t413);
					let t415 = clt_r(t414, lo(x3));
					let t416: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t415[r]));
					let t417 = cat_w(lo(t414), t416);
					x94 = t417;
					let t418: u64 = 18446744073709551608u64;
					let t419 = splat((t418) as u32);
					let t420 = splat(((t418) >> 32) as u32);
					let t421 = and_r(lo(x94), t419);
					let t422 = and_r(hi(x94), t420);
					let t423 = cat_w(t421, t422);
					x95 = t423;
					let t424: u64 = 8u64;
					let t425 = splat((t424) as u32);
					let t426 = mulhi_r(lo(x93), t425);
					let t427 = mul_r(lo(x93), t425);
					let t428 = mla_r(t426, t425, hi(x93));
					let t429 = cat_w(t427, t428);
					x96 = t429;
					let t430: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x95[r], x96[r]));
					let t431 = clt_r(t430, lo(x95));
					let t432 = adc_r(hi(x95), hi(x96), t431);
					let t433 = cat_w(lo(t430), t432);
					x21 = t433;
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					let t434 = splat64(x98);
					x22 = t434;
					x23 = x99;
					let mut t435 = live;
					let mut t436 = [Z; 8];
					loop {
						// Lanes part: each its own rounds.
						let t437 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
						t435 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t435[r], t436[r]), t437[r]));
						if !(any(&t435)) { break; }
						let mut t438 = [Z; 8];
						let t439: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(x23[r], x22[r]));
						let t440: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(x23[r], x22[r]));
						let t441 = sbc_r(hi(x23), hi(x22), t439);
						let t442 = cat_w(t440, t441);
						x25 = bsl_w(t435, t442, x25);
						let t443: u64 = 1u64;
						let t444 = splat((t443) as u32);
						let t445: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t444[r], Z, x25[r], x25[(r + 8)]));
						let t446: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t445[r]));
						x100 = t446;
						let t447 = cne_r(x100, t63);
						let t448 = and_r(t447, t435);
						if any(&t448) {
							let t449: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<1>(x25[r]), vshlq_n_u32::<31>(x25[(r + 8)])));
							let t450: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<1>(x25[(r + 8)]));
							let t451 = cat_w(t449, t450);
							x101 = bsl_w(t435, t451, x101);
							let t452: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x22[r], x101[r]));
							let t453 = clt_r(t452, lo(x22));
							let t454 = adc_r(hi(x22), hi(x101), t453);
							let t455 = cat_w(lo(t452), t454);
							x102 = bsl_w(t435, t455, x102);
							let t456: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x102[r], x19[r]));
							let t457: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x102[r], x19[r]));
							let t458: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t456[r], x102[r], x19[(r + 8)]), x19[r], x102[(r + 8)]));
							let t459 = cat_w(t457, t458);
							x103 = bsl_w(t435, t459, x103);
							let t460: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x103[r]), vshlq_n_u32::<26>(x103[(r + 8)])));
							let t461: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x103[(r + 8)]));
							let t462 = cat_w(t460, t461);
							x104 = bsl_w(t435, t462, x104);
							let t463: u64 = 63u64;
							let t464 = splat((t463) as u32);
							let t465 = and_r(lo(x103), t464);
							let t466 = cat_w(lo(t465), [Z; 8]);
							x105 = bsl_w(t435, t466, x105);
							let t467: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x104[r]));
							let t468: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x104[(r + 8)]), vshrq_n_u32::<29>(x104[r])));
							let t469 = cat_w(t467, t468);
							x106 = bsl_w(t435, t469, x106);
							let t470: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x21[r], x106[r]));
							let t471 = clt_r(t470, lo(x21));
							let t472 = adc_r(hi(x21), hi(x106), t471);
							let t473 = cat_w(lo(t470), t472);
							x107 = bsl_w(t435, t473, x107);
							let t474: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x107[r]));
							let t475 = clt_r(t474, lo(x0));
							let t476 = adc_r(hi(x0), hi(x107), t475);
							let t477 = cat_w(lo(t474), t476);
							let t478: [uint32x4_t; 8] = lo(t477);
							let t479: [uint32x4_t; 8] = hi(t477);
							let t480 = addrs(t478, t479, t435);
							let mut t481 = [Z; 16];
							t481 = ldj_u64(|j| (t480[j] as *const u8) as *const u8);
							x108 = bsl_w(t435, t481, x108);
							let t482: u64 = 8u64;
							let t483 = splat((t482) as u32);
							let t484 = add_r(lo(x107), t483);
							let t485 = clt_r(t484, lo(x107));
							let t486: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x107[(r + 8)], Z, t485[r]));
							let t487 = cat_w(lo(t484), t486);
							let t488: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t487[r]));
							let t489 = clt_r(t488, lo(x0));
							let t490 = adc_r(hi(x0), hi(t487), t489);
							let t491 = cat_w(lo(t488), t490);
							let t492: [uint32x4_t; 8] = lo(t491);
							let t493: [uint32x4_t; 8] = hi(t491);
							let t494 = addrs(t492, t493, t435);
							let mut t495 = [Z; 16];
							t495 = ldj_u64(|j| (t494[j] as *const u8) as *const u8);
							x109 = bsl_w(t435, t495, x109);
							let t496: [uint32x4_t; 8] = lo(x105);
							let t497 = and_r(t496, t41);
							let t498: [uint32x4_t; 8] = lo(t497);
							let t499: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t498[r], vdupq_n_u32(63)));
							let t500: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x108[r], vnegq_s32(vreinterpretq_s32_u32(t499[r]))), vshlq_u32(x108[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t499[r])))));
							let t501: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x108[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t499[r]))));
							let t502 = cat_w(t500, t501);
							x110 = bsl_w(t435, t502, x110);
							let t503: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x109[r]));
							let t504: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x109[(r + 8)]), vshrq_n_u32::<31>(x109[r])));
							let t505 = cat_w(t503, t504);
							x111 = bsl_w(t435, t505, x111);
							let t506: u64 = 63u64;
							let t507 = splat((t506) as u32);
							let t508 = clt_r(t507, lo(x105));
							let t509 = sub_r(t507, lo(x105));
							let t510: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x105[(r + 8)], t508[r]));
							let t511 = cat_w(t509, t510);
							x112 = bsl_w(t435, t511, x112);
							let t512: [uint32x4_t; 8] = lo(x112);
							let t513 = and_r(t512, t41);
							let t514: [uint32x4_t; 8] = lo(t513);
							let t515: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t514[r], vdupq_n_u32(63)));
							let t516: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x111[r], vreinterpretq_s32_u32(t515[r])));
							let t517: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x111[(r + 8)], vreinterpretq_s32_u32(t515[r])), vshlq_u32(x111[r], vsubq_s32(vreinterpretq_s32_u32(t515[r]), vdupq_n_s32(32)))));
							let t518 = cat_w(t516, t517);
							x113 = bsl_w(t435, t518, x113);
							let t519: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x110[r], x113[r]));
							let t520: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x110[(r + 8)], x113[(r + 8)]));
							let t521 = cat_w(t519, t520);
							x114 = bsl_w(t435, t521, x114);
							let t522: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x114[r], x20[r]));
							let t523: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x114[(r + 8)], x20[(r + 8)]));
							let t524 = cat_w(t522, t523);
							x115 = bsl_w(t435, t524, x115);
							let t525: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x5[r], x5[(r + 8)], x115[r], x115[(r + 8)]));
							let t526 = mvn_r(t525);
							let t527: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t526[r]));
							x116 = bsl_r(t435, t527, x116);
							let t528 = cne_r(x116, t63);
							let mut t529 = [Z; 16];
							let t530 = and_r(t435, t528);
							let t531 = bic_r(t435, t528);
							{
								t529 = bsl_w(t530, x102, t529);
							}
							{
								t529 = bsl_w(t531, x22, t529);
							}
							x117 = bsl_w(t435, t529, x117);
							let t532 = cne_r(x116, t63);
							let mut t533 = [Z; 16];
							let t534 = and_r(t435, t532);
							let t535 = bic_r(t435, t532);
							{
								t533 = bsl_w(t534, x23, t533);
							}
							{
								t533 = bsl_w(t535, x102, t533);
							}
							x118 = bsl_w(t435, t533, x118);
							x119 = bsl_w(t435, x117, x119);
							x120 = bsl_w(t435, x118, x120);
							x22 = bsl_w(t435, x119, x22);
							x23 = bsl_w(t435, x120, x23);
							t438 = orr_r(t438, t435);
						} else {
							x121 = bsl_w(t435, x22, x121);
							x24 = bsl_w(t435, x121, x24);
							t436 = orr_r(t436, t435);
						}
					}
					let t536: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x24[r], x7[r]));
					let t537: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x24[r], x7[r]));
					let t538: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t536[r], x24[r], x7[(r + 8)]), x7[r], x24[(r + 8)]));
					let t539 = cat_w(t537, t538);
					x122 = t539;
					let t540: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x122[r]), vshlq_n_u32::<26>(x122[(r + 8)])));
					let t541: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x122[(r + 8)]));
					let t542 = cat_w(t540, t541);
					x123 = t542;
					let t543: u64 = 63u64;
					let t544 = splat((t543) as u32);
					let t545 = and_r(lo(x122), t544);
					let t546 = cat_w(lo(t545), [Z; 8]);
					x124 = t546;
					let t547: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x123[r]));
					let t548: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x123[(r + 8)]), vshrq_n_u32::<29>(x123[r])));
					let t549 = cat_w(t547, t548);
					x125 = t549;
					let t550: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x11[r], x125[r]));
					let t551 = clt_r(t550, lo(x11));
					let t552 = adc_r(hi(x11), hi(x125), t551);
					let t553 = cat_w(lo(t550), t552);
					x126 = t553;
					let t554: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x126[r]));
					let t555 = clt_r(t554, lo(x0));
					let t556 = adc_r(hi(x0), hi(x126), t555);
					let t557 = cat_w(lo(t554), t556);
					let t558: [uint32x4_t; 8] = lo(t557);
					let t559: [uint32x4_t; 8] = hi(t557);
					let t560 = addrs(t558, t559, live);
					let mut t561 = [Z; 16];
					t561 = ldj_u64(|j| (t560[j] as *const u8) as *const u8);
					x127 = t561;
					let t562: u64 = 8u64;
					let t563 = splat((t562) as u32);
					let t564 = add_r(lo(x126), t563);
					let t565 = clt_r(t564, lo(x126));
					let t566: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x126[(r + 8)], Z, t565[r]));
					let t567 = cat_w(lo(t564), t566);
					let t568: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t567[r]));
					let t569 = clt_r(t568, lo(x0));
					let t570 = adc_r(hi(x0), hi(t567), t569);
					let t571 = cat_w(lo(t568), t570);
					let t572: [uint32x4_t; 8] = lo(t571);
					let t573: [uint32x4_t; 8] = hi(t571);
					let t574 = addrs(t572, t573, live);
					let mut t575 = [Z; 16];
					t575 = ldj_u64(|j| (t574[j] as *const u8) as *const u8);
					x128 = t575;
					let t576: [uint32x4_t; 8] = lo(x124);
					let t577 = and_r(t576, t41);
					let t578: [uint32x4_t; 8] = lo(t577);
					let t579: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t578[r], vdupq_n_u32(63)));
					let t580: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x127[r], vnegq_s32(vreinterpretq_s32_u32(t579[r]))), vshlq_u32(x127[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t579[r])))));
					let t581: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x127[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t579[r]))));
					let t582 = cat_w(t580, t581);
					x129 = t582;
					let t583: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x128[r]));
					let t584: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x128[(r + 8)]), vshrq_n_u32::<31>(x128[r])));
					let t585 = cat_w(t583, t584);
					x130 = t585;
					let t586: u64 = 63u64;
					let t587 = splat((t586) as u32);
					let t588 = clt_r(t587, lo(x124));
					let t589 = sub_r(t587, lo(x124));
					let t590: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x124[(r + 8)], t588[r]));
					let t591 = cat_w(t589, t590);
					x131 = t591;
					let t592: [uint32x4_t; 8] = lo(x131);
					let t593 = and_r(t592, t41);
					let t594: [uint32x4_t; 8] = lo(t593);
					let t595: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t594[r], vdupq_n_u32(63)));
					let t596: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x130[r], vreinterpretq_s32_u32(t595[r])));
					let t597: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x130[(r + 8)], vreinterpretq_s32_u32(t595[r])), vshlq_u32(x130[r], vsubq_s32(vreinterpretq_s32_u32(t595[r]), vdupq_n_s32(32)))));
					let t598 = cat_w(t596, t597);
					x132 = t598;
					let t599: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x129[r], x132[r]));
					let t600: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x129[(r + 8)], x132[(r + 8)]));
					let t601 = cat_w(t599, t600);
					x133 = t601;
					let t602: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x133[r], x9[r]));
					let t603: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x133[(r + 8)], x9[(r + 8)]));
					let t604 = cat_w(t602, t603);
					x134 = t604;
					let t605: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x134[r]));
					let t606 = clt_r(t605, lo(x8));
					let t607 = adc_r(hi(x8), hi(x134), t606);
					let t608 = cat_w(lo(t605), t607);
					x135 = t608;
					x136 = x135;
					x18 = x136;
				} else {
					let t609 = splat(5u32);
					let t610 = ceq_r(x6, t609);
					let t611: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t610[r]));
					x137 = t611;
					let t612 = cne_r(x137, t63);
					let t613 = and_r(t612, live);
					if any(&t613) {
						let t614: u64 = 12u64;
						let t615 = splat((t614) as u32);
						let t616 = add_r(lo(x3), t615);
						let t617 = clt_r(t616, lo(x3));
						let t618: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t617[r]));
						let t619 = cat_w(lo(t616), t618);
						let t620: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t619[r]));
						let t621 = clt_r(t620, lo(x0));
						let t622 = adc_r(hi(x0), hi(t619), t621);
						let t623 = cat_w(lo(t620), t622);
						let t624: [uint32x4_t; 8] = lo(t623);
						let t625: [uint32x4_t; 8] = hi(t623);
						let t626 = addrs(t624, t625, live);
						let mut t627 = [Z; 8];
						t627 = ldj_u32(|j| (t626[j] as *const u8) as *const u8);
						x138 = t627;
						let t628 = cat_w(lo(x138), [Z; 8]);
						x139 = t628;
						x140 = 1u64;
						let t629: [uint32x4_t; 8] = lo(x139);
						let t630 = and_r(t629, t41);
						let t631: u64 = x140;
						let t632 = splat((t631) as u32);
						let t633 = splat(((t631) >> 32) as u32);
						let t634: [uint32x4_t; 8] = lo(t630);
						let t635: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t634[r], vdupq_n_u32(63)));
						let t636: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t632[r], vreinterpretq_s32_u32(t635[r])));
						let t637: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t633[r], vreinterpretq_s32_u32(t635[r])), vshlq_u32(t632[r], vsubq_s32(vreinterpretq_s32_u32(t635[r]), vdupq_n_s32(32)))));
						let t638 = cat_w(t636, t637);
						x141 = t638;
						let t639: u64 = 18446744073709551615u64;
						let t640 = splat((t639) as u32);
						let t641 = splat(((t639) >> 32) as u32);
						let t642 = add_r(lo(x141), t640);
						let t643 = clt_r(t642, lo(x141));
						let t644 = adc_r(hi(x141), t641, t643);
						let t645 = cat_w(lo(t642), t644);
						x142 = t645;
						let t646: u64 = 64u64;
						let t647 = splat((t646) as u32);
						let t648: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x139[r], x139[(r + 8)], t647[r], Z));
						let t649 = mvn_r(t648);
						let t650: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t649[r]));
						x143 = t650;
						x144 = 18446744073709551615u64;
						let t651 = cne_r(x143, t63);
						let mut t652 = [Z; 16];
						let t653 = and_r(live, t651);
						let t654 = bic_r(live, t651);
						{
							let t655 = splat64(x144);
							t652 = bsl_w(t653, t655, t652);
						}
						{
							t652 = bsl_w(t654, x142, t652);
						}
						x145 = t652;
						let t656: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x5[r], x139[r]));
						let t657: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x5[r], x139[r]));
						let t658: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t656[r], x5[r], x139[(r + 8)]), x139[r], x5[(r + 8)]));
						let t659 = cat_w(t657, t658);
						x146 = t659;
						let t660: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x146[r]), vshlq_n_u32::<26>(x146[(r + 8)])));
						let t661: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x146[(r + 8)]));
						let t662 = cat_w(t660, t661);
						x147 = t662;
						let t663: u64 = 63u64;
						let t664 = splat((t663) as u32);
						let t665 = and_r(lo(x146), t664);
						let t666 = cat_w(lo(t665), [Z; 8]);
						x148 = t666;
						let t667: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x147[r]));
						let t668: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x147[(r + 8)]), vshrq_n_u32::<29>(x147[r])));
						let t669 = cat_w(t667, t668);
						x149 = t669;
						let t670: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x11[r], x149[r]));
						let t671 = clt_r(t670, lo(x11));
						let t672 = adc_r(hi(x11), hi(x149), t671);
						let t673 = cat_w(lo(t670), t672);
						x150 = t673;
						let t674: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x150[r]));
						let t675 = clt_r(t674, lo(x0));
						let t676 = adc_r(hi(x0), hi(x150), t675);
						let t677 = cat_w(lo(t674), t676);
						let t678: [uint32x4_t; 8] = lo(t677);
						let t679: [uint32x4_t; 8] = hi(t677);
						let t680 = addrs(t678, t679, live);
						let mut t681 = [Z; 16];
						t681 = ldj_u64(|j| (t680[j] as *const u8) as *const u8);
						x151 = t681;
						let t682: u64 = 8u64;
						let t683 = splat((t682) as u32);
						let t684 = add_r(lo(x150), t683);
						let t685 = clt_r(t684, lo(x150));
						let t686: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x150[(r + 8)], Z, t685[r]));
						let t687 = cat_w(lo(t684), t686);
						let t688: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t687[r]));
						let t689 = clt_r(t688, lo(x0));
						let t690 = adc_r(hi(x0), hi(t687), t689);
						let t691 = cat_w(lo(t688), t690);
						let t692: [uint32x4_t; 8] = lo(t691);
						let t693: [uint32x4_t; 8] = hi(t691);
						let t694 = addrs(t692, t693, live);
						let mut t695 = [Z; 16];
						t695 = ldj_u64(|j| (t694[j] as *const u8) as *const u8);
						x152 = t695;
						let t696: [uint32x4_t; 8] = lo(x148);
						let t697 = and_r(t696, t41);
						let t698: [uint32x4_t; 8] = lo(t697);
						let t699: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t698[r], vdupq_n_u32(63)));
						let t700: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x151[r], vnegq_s32(vreinterpretq_s32_u32(t699[r]))), vshlq_u32(x151[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t699[r])))));
						let t701: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x151[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t699[r]))));
						let t702 = cat_w(t700, t701);
						x153 = t702;
						let t703: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x152[r]));
						let t704: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x152[(r + 8)]), vshrq_n_u32::<31>(x152[r])));
						let t705 = cat_w(t703, t704);
						x154 = t705;
						let t706: u64 = 63u64;
						let t707 = splat((t706) as u32);
						let t708 = clt_r(t707, lo(x148));
						let t709 = sub_r(t707, lo(x148));
						let t710: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x148[(r + 8)], t708[r]));
						let t711 = cat_w(t709, t710);
						x155 = t711;
						let t712: [uint32x4_t; 8] = lo(x155);
						let t713 = and_r(t712, t41);
						let t714: [uint32x4_t; 8] = lo(t713);
						let t715: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t714[r], vdupq_n_u32(63)));
						let t716: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x154[r], vreinterpretq_s32_u32(t715[r])));
						let t717: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x154[(r + 8)], vreinterpretq_s32_u32(t715[r])), vshlq_u32(x154[r], vsubq_s32(vreinterpretq_s32_u32(t715[r]), vdupq_n_s32(32)))));
						let t718 = cat_w(t716, t717);
						x156 = t718;
						let t719: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x153[r], x156[r]));
						let t720: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x153[(r + 8)], x156[(r + 8)]));
						let t721 = cat_w(t719, t720);
						x157 = t721;
						let t722: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x157[r], x145[r]));
						let t723: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x157[(r + 8)], x145[(r + 8)]));
						let t724 = cat_w(t722, t723);
						x158 = t724;
						let t725: u64 = 56u64;
						let t726 = splat((t725) as u32);
						let t727 = add_r(lo(x3), t726);
						let t728 = clt_r(t727, lo(x3));
						let t729: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t728[r]));
						let t730 = cat_w(lo(t727), t729);
						let t731: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t730[r]));
						let t732 = clt_r(t731, lo(x0));
						let t733 = adc_r(hi(x0), hi(t730), t732);
						let t734 = cat_w(lo(t731), t733);
						let t735: [uint32x4_t; 8] = lo(t734);
						let t736: [uint32x4_t; 8] = hi(t734);
						let t737 = addrs(t735, t736, live);
						let mut t738 = [Z; 8];
						t738 = ldj_u32(|j| (t737[j] as *const u8) as *const u8);
						x159 = t738;
						let t739: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x159[r]))));
						let t740 = cat_w(lo(x159), lo(t739));
						x160 = t740;
						let t741: u64 = 56u64;
						let t742 = splat((t741) as u32);
						let t743 = add_r(lo(x3), t742);
						let t744 = clt_r(t743, lo(x3));
						let t745: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t744[r]));
						let t746 = cat_w(lo(t743), t745);
						x161 = t746;
						let t747: u64 = 18446744073709551608u64;
						let t748 = splat((t747) as u32);
						let t749 = splat(((t747) >> 32) as u32);
						let t750 = and_r(lo(x161), t748);
						let t751 = and_r(hi(x161), t749);
						let t752 = cat_w(t750, t751);
						x162 = t752;
						let t753: u64 = 8u64;
						let t754 = splat((t753) as u32);
						let t755 = mulhi_r(lo(x160), t754);
						let t756 = mul_r(lo(x160), t754);
						let t757 = mla_r(t755, t754, hi(x160));
						let t758 = cat_w(t756, t757);
						x163 = t758;
						let t759: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x162[r], x163[r]));
						let t760 = clt_r(t759, lo(x162));
						let t761 = adc_r(hi(x162), hi(x163), t760);
						let t762 = cat_w(lo(t759), t761);
						x164 = t762;
						let t763: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x158[r], x7[r]));
						let t764: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x158[r], x7[r]));
						let t765: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t763[r], x158[r], x7[(r + 8)]), x7[r], x158[(r + 8)]));
						let t766 = cat_w(t764, t765);
						x165 = t766;
						let t767: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x165[r]), vshlq_n_u32::<26>(x165[(r + 8)])));
						let t768: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x165[(r + 8)]));
						let t769 = cat_w(t767, t768);
						x166 = t769;
						let t770: u64 = 63u64;
						let t771 = splat((t770) as u32);
						let t772 = and_r(lo(x165), t771);
						let t773 = cat_w(lo(t772), [Z; 8]);
						x167 = t773;
						let t774: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x166[r]));
						let t775: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x166[(r + 8)]), vshrq_n_u32::<29>(x166[r])));
						let t776 = cat_w(t774, t775);
						x168 = t776;
						let t777: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x164[r], x168[r]));
						let t778 = clt_r(t777, lo(x164));
						let t779 = adc_r(hi(x164), hi(x168), t778);
						let t780 = cat_w(lo(t777), t779);
						x169 = t780;
						let t781: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x169[r]));
						let t782 = clt_r(t781, lo(x0));
						let t783 = adc_r(hi(x0), hi(x169), t782);
						let t784 = cat_w(lo(t781), t783);
						let t785: [uint32x4_t; 8] = lo(t784);
						let t786: [uint32x4_t; 8] = hi(t784);
						let t787 = addrs(t785, t786, live);
						let mut t788 = [Z; 16];
						t788 = ldj_u64(|j| (t787[j] as *const u8) as *const u8);
						x170 = t788;
						let t789: u64 = 8u64;
						let t790 = splat((t789) as u32);
						let t791 = add_r(lo(x169), t790);
						let t792 = clt_r(t791, lo(x169));
						let t793: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x169[(r + 8)], Z, t792[r]));
						let t794 = cat_w(lo(t791), t793);
						let t795: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t794[r]));
						let t796 = clt_r(t795, lo(x0));
						let t797 = adc_r(hi(x0), hi(t794), t796);
						let t798 = cat_w(lo(t795), t797);
						let t799: [uint32x4_t; 8] = lo(t798);
						let t800: [uint32x4_t; 8] = hi(t798);
						let t801 = addrs(t799, t800, live);
						let mut t802 = [Z; 16];
						t802 = ldj_u64(|j| (t801[j] as *const u8) as *const u8);
						x171 = t802;
						let t803: [uint32x4_t; 8] = lo(x167);
						let t804 = and_r(t803, t41);
						let t805: [uint32x4_t; 8] = lo(t804);
						let t806: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t805[r], vdupq_n_u32(63)));
						let t807: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x170[r], vnegq_s32(vreinterpretq_s32_u32(t806[r]))), vshlq_u32(x170[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t806[r])))));
						let t808: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x170[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t806[r]))));
						let t809 = cat_w(t807, t808);
						x172 = t809;
						let t810: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x171[r]));
						let t811: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x171[(r + 8)]), vshrq_n_u32::<31>(x171[r])));
						let t812 = cat_w(t810, t811);
						x173 = t812;
						let t813: u64 = 63u64;
						let t814 = splat((t813) as u32);
						let t815 = clt_r(t814, lo(x167));
						let t816 = sub_r(t814, lo(x167));
						let t817: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x167[(r + 8)], t815[r]));
						let t818 = cat_w(t816, t817);
						x174 = t818;
						let t819: [uint32x4_t; 8] = lo(x174);
						let t820 = and_r(t819, t41);
						let t821: [uint32x4_t; 8] = lo(t820);
						let t822: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t821[r], vdupq_n_u32(63)));
						let t823: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x173[r], vreinterpretq_s32_u32(t822[r])));
						let t824: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x173[(r + 8)], vreinterpretq_s32_u32(t822[r])), vshlq_u32(x173[r], vsubq_s32(vreinterpretq_s32_u32(t822[r]), vdupq_n_s32(32)))));
						let t825 = cat_w(t823, t824);
						x175 = t825;
						let t826: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x172[r], x175[r]));
						let t827: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x172[(r + 8)], x175[(r + 8)]));
						let t828 = cat_w(t826, t827);
						x176 = t828;
						let t829: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x176[r], x9[r]));
						let t830: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x176[(r + 8)], x9[(r + 8)]));
						let t831 = cat_w(t829, t830);
						x177 = t831;
						let t832: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x177[r]));
						let t833 = clt_r(t832, lo(x8));
						let t834 = adc_r(hi(x8), hi(x177), t833);
						let t835 = cat_w(lo(t832), t834);
						x178 = t835;
						x179 = x178;
						x26 = x179;
					} else {
						let t836: u64 = 12u64;
						let t837 = splat((t836) as u32);
						let t838 = add_r(lo(x3), t837);
						let t839 = clt_r(t838, lo(x3));
						let t840: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t839[r]));
						let t841 = cat_w(lo(t838), t840);
						let t842: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t841[r]));
						let t843 = clt_r(t842, lo(x0));
						let t844 = adc_r(hi(x0), hi(t841), t843);
						let t845 = cat_w(lo(t842), t844);
						let t846: [uint32x4_t; 8] = lo(t845);
						let t847: [uint32x4_t; 8] = hi(t845);
						let t848 = addrs(t846, t847, live);
						let mut t849 = [Z; 8];
						t849 = ldj_u32(|j| (t848[j] as *const u8) as *const u8);
						x180 = t849;
						let t850 = cat_w(lo(x180), [Z; 8]);
						x181 = t850;
						x182 = 1u64;
						let t851: [uint32x4_t; 8] = lo(x181);
						let t852 = and_r(t851, t41);
						let t853: u64 = x182;
						let t854 = splat((t853) as u32);
						let t855 = splat(((t853) >> 32) as u32);
						let t856: [uint32x4_t; 8] = lo(t852);
						let t857: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t856[r], vdupq_n_u32(63)));
						let t858: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t854[r], vreinterpretq_s32_u32(t857[r])));
						let t859: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t855[r], vreinterpretq_s32_u32(t857[r])), vshlq_u32(t854[r], vsubq_s32(vreinterpretq_s32_u32(t857[r]), vdupq_n_s32(32)))));
						let t860 = cat_w(t858, t859);
						x183 = t860;
						let t861: u64 = 18446744073709551615u64;
						let t862 = splat((t861) as u32);
						let t863 = splat(((t861) >> 32) as u32);
						let t864 = add_r(lo(x183), t862);
						let t865 = clt_r(t864, lo(x183));
						let t866 = adc_r(hi(x183), t863, t865);
						let t867 = cat_w(lo(t864), t866);
						x184 = t867;
						let t868: u64 = 64u64;
						let t869 = splat((t868) as u32);
						let t870: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x181[r], x181[(r + 8)], t869[r], Z));
						let t871 = mvn_r(t870);
						let t872: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t871[r]));
						x185 = t872;
						x186 = 18446744073709551615u64;
						let t873 = cne_r(x185, t63);
						let mut t874 = [Z; 16];
						let t875 = and_r(live, t873);
						let t876 = bic_r(live, t873);
						{
							let t877 = splat64(x186);
							t874 = bsl_w(t875, t877, t874);
						}
						{
							t874 = bsl_w(t876, x184, t874);
						}
						x187 = t874;
						let t878: u64 = 16u64;
						let t879 = splat((t878) as u32);
						let t880 = add_r(lo(x3), t879);
						let t881 = clt_r(t880, lo(x3));
						let t882: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t881[r]));
						let t883 = cat_w(lo(t880), t882);
						let t884: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t883[r]));
						let t885 = clt_r(t884, lo(x0));
						let t886 = adc_r(hi(x0), hi(t883), t885);
						let t887 = cat_w(lo(t884), t886);
						let t888: [uint32x4_t; 8] = lo(t887);
						let t889: [uint32x4_t; 8] = hi(t887);
						let t890 = addrs(t888, t889, live);
						let mut t891 = [Z; 8];
						t891 = ldj_u32(|j| (t890[j] as *const u8) as *const u8);
						x188 = t891;
						let t892 = cat_w(lo(x188), [Z; 8]);
						x189 = t892;
						let t893: u64 = 56u64;
						let t894 = splat((t893) as u32);
						let t895 = add_r(lo(x3), t894);
						let t896 = clt_r(t895, lo(x3));
						let t897: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t896[r]));
						let t898 = cat_w(lo(t895), t897);
						let t899: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t898[r]));
						let t900 = clt_r(t899, lo(x0));
						let t901 = adc_r(hi(x0), hi(t898), t900);
						let t902 = cat_w(lo(t899), t901);
						let t903: [uint32x4_t; 8] = lo(t902);
						let t904: [uint32x4_t; 8] = hi(t902);
						let t905 = addrs(t903, t904, live);
						let mut t906 = [Z; 8];
						t906 = ldj_u32(|j| (t905[j] as *const u8) as *const u8);
						x190 = t906;
						let t907: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x190[r]))));
						let t908 = cat_w(lo(x190), lo(t907));
						x191 = t908;
						let t909: u64 = 56u64;
						let t910 = splat((t909) as u32);
						let t911 = add_r(lo(x3), t910);
						let t912 = clt_r(t911, lo(x3));
						let t913: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t912[r]));
						let t914 = cat_w(lo(t911), t913);
						x192 = t914;
						let t915: u64 = 18446744073709551608u64;
						let t916 = splat((t915) as u32);
						let t917 = splat(((t915) >> 32) as u32);
						let t918 = and_r(lo(x192), t916);
						let t919 = and_r(hi(x192), t917);
						let t920 = cat_w(t918, t919);
						x193 = t920;
						let t921: u64 = 8u64;
						let t922 = splat((t921) as u32);
						let t923 = mulhi_r(lo(x191), t922);
						let t924 = mul_r(lo(x191), t922);
						let t925 = mla_r(t923, t922, hi(x191));
						let t926 = cat_w(t924, t925);
						x194 = t926;
						let t927: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x193[r], x194[r]));
						let t928 = clt_r(t927, lo(x193));
						let t929 = adc_r(hi(x193), hi(x194), t928);
						let t930 = cat_w(lo(t927), t929);
						x195 = t930;
						let t931: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x189[r], x7[r]));
						let t932: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x189[r], x7[r]));
						let t933: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t931[r], x189[r], x7[(r + 8)]), x7[r], x189[(r + 8)]));
						let t934 = cat_w(t932, t933);
						x196 = t934;
						let t935: u64 = 63u64;
						let t936 = splat((t935) as u32);
						let t937 = add_r(lo(x196), t936);
						let t938 = clt_r(t937, lo(x196));
						let t939: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x196[(r + 8)], Z, t938[r]));
						let t940 = cat_w(lo(t937), t939);
						x197 = t940;
						let t941: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x197[r]), vshlq_n_u32::<26>(x197[(r + 8)])));
						let t942: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x197[(r + 8)]));
						let t943 = cat_w(t941, t942);
						x198 = t943;
						let t944: u64 = 1u64;
						let t945 = splat((t944) as u32);
						let t946 = add_r(lo(x198), t945);
						let t947 = clt_r(t946, lo(x198));
						let t948: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x198[(r + 8)], Z, t947[r]));
						let t949 = cat_w(lo(t946), t948);
						x199 = t949;
						let t950: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<6>(x199[r]));
						let t951: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<6>(x199[(r + 8)]), vshrq_n_u32::<26>(x199[r])));
						let t952 = cat_w(t950, t951);
						x200 = t952;
						let t953: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x5[r]), vshlq_n_u32::<25>(x5[(r + 8)])));
						let t954: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x5[(r + 8)]));
						let t955 = cat_w(t953, t954);
						x201 = t955;
						let t956: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x201[r], x7[r]));
						let t957: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x201[r], x7[r]));
						let t958: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t956[r], x201[r], x7[(r + 8)]), x7[r], x201[(r + 8)]));
						let t959 = cat_w(t957, t958);
						x202 = t959;
						let t960: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x202[r]), vshlq_n_u32::<26>(x202[(r + 8)])));
						let t961: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x202[(r + 8)]));
						let t962 = cat_w(t960, t961);
						x203 = t962;
						let t963: u64 = 63u64;
						let t964 = splat((t963) as u32);
						let t965 = and_r(lo(x202), t964);
						let t966 = cat_w(lo(t965), [Z; 8]);
						x204 = t966;
						let t967: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x203[r]));
						let t968: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x203[(r + 8)]), vshrq_n_u32::<29>(x203[r])));
						let t969 = cat_w(t967, t968);
						x205 = t969;
						let t970: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x195[r], x205[r]));
						let t971 = clt_r(t970, lo(x195));
						let t972 = adc_r(hi(x195), hi(x205), t971);
						let t973 = cat_w(lo(t970), t972);
						x206 = t973;
						let t974: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x206[r]));
						let t975 = clt_r(t974, lo(x0));
						let t976 = adc_r(hi(x0), hi(x206), t975);
						let t977 = cat_w(lo(t974), t976);
						let t978: [uint32x4_t; 8] = lo(t977);
						let t979: [uint32x4_t; 8] = hi(t977);
						let t980 = addrs(t978, t979, live);
						let mut t981 = [Z; 16];
						t981 = ldj_u64(|j| (t980[j] as *const u8) as *const u8);
						x207 = t981;
						let t982: u64 = 8u64;
						let t983 = splat((t982) as u32);
						let t984 = add_r(lo(x206), t983);
						let t985 = clt_r(t984, lo(x206));
						let t986: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x206[(r + 8)], Z, t985[r]));
						let t987 = cat_w(lo(t984), t986);
						let t988: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t987[r]));
						let t989 = clt_r(t988, lo(x0));
						let t990 = adc_r(hi(x0), hi(t987), t989);
						let t991 = cat_w(lo(t988), t990);
						let t992: [uint32x4_t; 8] = lo(t991);
						let t993: [uint32x4_t; 8] = hi(t991);
						let t994 = addrs(t992, t993, live);
						let mut t995 = [Z; 16];
						t995 = ldj_u64(|j| (t994[j] as *const u8) as *const u8);
						x208 = t995;
						let t996: [uint32x4_t; 8] = lo(x204);
						let t997 = and_r(t996, t41);
						let t998: [uint32x4_t; 8] = lo(t997);
						let t999: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t998[r], vdupq_n_u32(63)));
						let t1000: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x207[r], vnegq_s32(vreinterpretq_s32_u32(t999[r]))), vshlq_u32(x207[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t999[r])))));
						let t1001: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x207[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t999[r]))));
						let t1002 = cat_w(t1000, t1001);
						x209 = t1002;
						let t1003: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x208[r]));
						let t1004: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x208[(r + 8)]), vshrq_n_u32::<31>(x208[r])));
						let t1005 = cat_w(t1003, t1004);
						x210 = t1005;
						let t1006: u64 = 63u64;
						let t1007 = splat((t1006) as u32);
						let t1008 = clt_r(t1007, lo(x204));
						let t1009 = sub_r(t1007, lo(x204));
						let t1010: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x204[(r + 8)], t1008[r]));
						let t1011 = cat_w(t1009, t1010);
						x211 = t1011;
						let t1012: [uint32x4_t; 8] = lo(x211);
						let t1013 = and_r(t1012, t41);
						let t1014: [uint32x4_t; 8] = lo(t1013);
						let t1015: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1014[r], vdupq_n_u32(63)));
						let t1016: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x210[r], vreinterpretq_s32_u32(t1015[r])));
						let t1017: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x210[(r + 8)], vreinterpretq_s32_u32(t1015[r])), vshlq_u32(x210[r], vsubq_s32(vreinterpretq_s32_u32(t1015[r]), vdupq_n_s32(32)))));
						let t1018 = cat_w(t1016, t1017);
						x212 = t1018;
						let t1019: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x209[r], x212[r]));
						let t1020: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x209[(r + 8)], x212[(r + 8)]));
						let t1021 = cat_w(t1019, t1020);
						x213 = t1021;
						let t1022: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x213[r], x9[r]));
						let t1023: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x213[(r + 8)], x9[(r + 8)]));
						let t1024 = cat_w(t1022, t1023);
						x214 = t1024;
						let t1025: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x201[r], x181[r]));
						let t1026: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x201[r], x181[r]));
						let t1027: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t1025[r], x201[r], x181[(r + 8)]), x181[r], x201[(r + 8)]));
						let t1028 = cat_w(t1026, t1027);
						x215 = t1028;
						let t1029: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x200[r], x215[r]));
						let t1030 = clt_r(t1029, lo(x200));
						let t1031 = adc_r(hi(x200), hi(x215), t1030);
						let t1032 = cat_w(lo(t1029), t1031);
						x216 = t1032;
						let t1033: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x216[r]), vshlq_n_u32::<26>(x216[(r + 8)])));
						let t1034: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x216[(r + 8)]));
						let t1035 = cat_w(t1033, t1034);
						x217 = t1035;
						let t1036: u64 = 63u64;
						let t1037 = splat((t1036) as u32);
						let t1038 = and_r(lo(x216), t1037);
						let t1039 = cat_w(lo(t1038), [Z; 8]);
						x218 = t1039;
						let t1040: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x217[r]));
						let t1041: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x217[(r + 8)]), vshrq_n_u32::<29>(x217[r])));
						let t1042 = cat_w(t1040, t1041);
						x219 = t1042;
						let t1043: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x195[r], x219[r]));
						let t1044 = clt_r(t1043, lo(x195));
						let t1045 = adc_r(hi(x195), hi(x219), t1044);
						let t1046 = cat_w(lo(t1043), t1045);
						x220 = t1046;
						let t1047: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x220[r]));
						let t1048 = clt_r(t1047, lo(x0));
						let t1049 = adc_r(hi(x0), hi(x220), t1048);
						let t1050 = cat_w(lo(t1047), t1049);
						let t1051: [uint32x4_t; 8] = lo(t1050);
						let t1052: [uint32x4_t; 8] = hi(t1050);
						let t1053 = addrs(t1051, t1052, live);
						let mut t1054 = [Z; 16];
						t1054 = ldj_u64(|j| (t1053[j] as *const u8) as *const u8);
						x221 = t1054;
						let t1055: u64 = 8u64;
						let t1056 = splat((t1055) as u32);
						let t1057 = add_r(lo(x220), t1056);
						let t1058 = clt_r(t1057, lo(x220));
						let t1059: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x220[(r + 8)], Z, t1058[r]));
						let t1060 = cat_w(lo(t1057), t1059);
						let t1061: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t1060[r]));
						let t1062 = clt_r(t1061, lo(x0));
						let t1063 = adc_r(hi(x0), hi(t1060), t1062);
						let t1064 = cat_w(lo(t1061), t1063);
						let t1065: [uint32x4_t; 8] = lo(t1064);
						let t1066: [uint32x4_t; 8] = hi(t1064);
						let t1067 = addrs(t1065, t1066, live);
						let mut t1068 = [Z; 16];
						t1068 = ldj_u64(|j| (t1067[j] as *const u8) as *const u8);
						x222 = t1068;
						let t1069: [uint32x4_t; 8] = lo(x218);
						let t1070 = and_r(t1069, t41);
						let t1071: [uint32x4_t; 8] = lo(t1070);
						let t1072: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1071[r], vdupq_n_u32(63)));
						let t1073: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x221[r], vnegq_s32(vreinterpretq_s32_u32(t1072[r]))), vshlq_u32(x221[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t1072[r])))));
						let t1074: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x221[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t1072[r]))));
						let t1075 = cat_w(t1073, t1074);
						x223 = t1075;
						let t1076: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x222[r]));
						let t1077: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x222[(r + 8)]), vshrq_n_u32::<31>(x222[r])));
						let t1078 = cat_w(t1076, t1077);
						x224 = t1078;
						let t1079: u64 = 63u64;
						let t1080 = splat((t1079) as u32);
						let t1081 = clt_r(t1080, lo(x218));
						let t1082 = sub_r(t1080, lo(x218));
						let t1083: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x218[(r + 8)], t1081[r]));
						let t1084 = cat_w(t1082, t1083);
						x225 = t1084;
						let t1085: [uint32x4_t; 8] = lo(x225);
						let t1086 = and_r(t1085, t41);
						let t1087: [uint32x4_t; 8] = lo(t1086);
						let t1088: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1087[r], vdupq_n_u32(63)));
						let t1089: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x224[r], vreinterpretq_s32_u32(t1088[r])));
						let t1090: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x224[(r + 8)], vreinterpretq_s32_u32(t1088[r])), vshlq_u32(x224[r], vsubq_s32(vreinterpretq_s32_u32(t1088[r]), vdupq_n_s32(32)))));
						let t1091 = cat_w(t1089, t1090);
						x226 = t1091;
						let t1092: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x223[r], x226[r]));
						let t1093: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x223[(r + 8)], x226[(r + 8)]));
						let t1094 = cat_w(t1092, t1093);
						x227 = t1094;
						let t1095: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x227[r], x187[r]));
						let t1096: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x227[(r + 8)], x187[(r + 8)]));
						let t1097 = cat_w(t1095, t1096);
						x228 = t1097;
						let t1098: u64 = 127u64;
						let t1099 = splat((t1098) as u32);
						let t1100 = and_r(lo(x228), t1099);
						let t1101 = cat_w(lo(t1100), [Z; 8]);
						x229 = t1101;
						let t1102: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x228[r]), vshlq_n_u32::<25>(x228[(r + 8)])));
						let t1103: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x228[(r + 8)]));
						let t1104 = cat_w(t1102, t1103);
						x230 = t1104;
						let t1105: u64 = 127u64;
						let t1106 = splat((t1105) as u32);
						let t1107 = and_r(lo(x5), t1106);
						let t1108 = cat_w(lo(t1107), [Z; 8]);
						x231 = t1108;
						let t1109: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x231[r], x229[r]));
						let t1110: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x231[r], x229[r]));
						let t1111: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t1109[r], x231[r], x229[(r + 8)]), x229[r], x231[(r + 8)]));
						let t1112 = cat_w(t1110, t1111);
						x232 = t1112;
						let t1113: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x230[r], x232[r]));
						let t1114 = clt_r(t1113, lo(x230));
						let t1115 = adc_r(hi(x230), hi(x232), t1114);
						let t1116 = cat_w(lo(t1113), t1115);
						x233 = t1116;
						x234 = 1u64;
						let t1117: [uint32x4_t; 8] = lo(x229);
						let t1118 = and_r(t1117, t41);
						let t1119: u64 = x234;
						let t1120 = splat((t1119) as u32);
						let t1121 = splat(((t1119) >> 32) as u32);
						let t1122: [uint32x4_t; 8] = lo(t1118);
						let t1123: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1122[r], vdupq_n_u32(63)));
						let t1124: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t1120[r], vreinterpretq_s32_u32(t1123[r])));
						let t1125: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t1121[r], vreinterpretq_s32_u32(t1123[r])), vshlq_u32(t1120[r], vsubq_s32(vreinterpretq_s32_u32(t1123[r]), vdupq_n_s32(32)))));
						let t1126 = cat_w(t1124, t1125);
						x235 = t1126;
						let t1127: u64 = 18446744073709551615u64;
						let t1128 = splat((t1127) as u32);
						let t1129 = splat(((t1127) >> 32) as u32);
						let t1130 = add_r(lo(x235), t1128);
						let t1131 = clt_r(t1130, lo(x235));
						let t1132 = adc_r(hi(x235), t1129, t1131);
						let t1133 = cat_w(lo(t1130), t1132);
						x236 = t1133;
						let t1134: u64 = 64u64;
						let t1135 = splat((t1134) as u32);
						let t1136: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x229[r], x229[(r + 8)], t1135[r], Z));
						let t1137 = mvn_r(t1136);
						let t1138: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t1137[r]));
						x237 = t1138;
						x238 = 18446744073709551615u64;
						let t1139 = cne_r(x237, t63);
						let mut t1140 = [Z; 16];
						let t1141 = and_r(live, t1139);
						let t1142 = bic_r(live, t1139);
						{
							let t1143 = splat64(x238);
							t1140 = bsl_w(t1141, t1143, t1140);
						}
						{
							t1140 = bsl_w(t1142, x236, t1140);
						}
						x239 = t1140;
						let t1144: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x233[r]), vshlq_n_u32::<26>(x233[(r + 8)])));
						let t1145: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x233[(r + 8)]));
						let t1146 = cat_w(t1144, t1145);
						x240 = t1146;
						let t1147: u64 = 63u64;
						let t1148 = splat((t1147) as u32);
						let t1149 = and_r(lo(x233), t1148);
						let t1150 = cat_w(lo(t1149), [Z; 8]);
						x241 = t1150;
						let t1151: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x240[r]));
						let t1152: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x240[(r + 8)]), vshrq_n_u32::<29>(x240[r])));
						let t1153 = cat_w(t1151, t1152);
						x242 = t1153;
						let t1154: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x11[r], x242[r]));
						let t1155 = clt_r(t1154, lo(x11));
						let t1156 = adc_r(hi(x11), hi(x242), t1155);
						let t1157 = cat_w(lo(t1154), t1156);
						x243 = t1157;
						let t1158: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x243[r]));
						let t1159 = clt_r(t1158, lo(x0));
						let t1160 = adc_r(hi(x0), hi(x243), t1159);
						let t1161 = cat_w(lo(t1158), t1160);
						let t1162: [uint32x4_t; 8] = lo(t1161);
						let t1163: [uint32x4_t; 8] = hi(t1161);
						let t1164 = addrs(t1162, t1163, live);
						let mut t1165 = [Z; 16];
						t1165 = ldj_u64(|j| (t1164[j] as *const u8) as *const u8);
						x244 = t1165;
						let t1166: u64 = 8u64;
						let t1167 = splat((t1166) as u32);
						let t1168 = add_r(lo(x243), t1167);
						let t1169 = clt_r(t1168, lo(x243));
						let t1170: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x243[(r + 8)], Z, t1169[r]));
						let t1171 = cat_w(lo(t1168), t1170);
						let t1172: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t1171[r]));
						let t1173 = clt_r(t1172, lo(x0));
						let t1174 = adc_r(hi(x0), hi(t1171), t1173);
						let t1175 = cat_w(lo(t1172), t1174);
						let t1176: [uint32x4_t; 8] = lo(t1175);
						let t1177: [uint32x4_t; 8] = hi(t1175);
						let t1178 = addrs(t1176, t1177, live);
						let mut t1179 = [Z; 16];
						t1179 = ldj_u64(|j| (t1178[j] as *const u8) as *const u8);
						x245 = t1179;
						let t1180: [uint32x4_t; 8] = lo(x241);
						let t1181 = and_r(t1180, t41);
						let t1182: [uint32x4_t; 8] = lo(t1181);
						let t1183: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1182[r], vdupq_n_u32(63)));
						let t1184: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x244[r], vnegq_s32(vreinterpretq_s32_u32(t1183[r]))), vshlq_u32(x244[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t1183[r])))));
						let t1185: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x244[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t1183[r]))));
						let t1186 = cat_w(t1184, t1185);
						x246 = t1186;
						let t1187: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x245[r]));
						let t1188: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x245[(r + 8)]), vshrq_n_u32::<31>(x245[r])));
						let t1189 = cat_w(t1187, t1188);
						x247 = t1189;
						let t1190: u64 = 63u64;
						let t1191 = splat((t1190) as u32);
						let t1192 = clt_r(t1191, lo(x241));
						let t1193 = sub_r(t1191, lo(x241));
						let t1194: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x241[(r + 8)], t1192[r]));
						let t1195 = cat_w(t1193, t1194);
						x248 = t1195;
						let t1196: [uint32x4_t; 8] = lo(x248);
						let t1197 = and_r(t1196, t41);
						let t1198: [uint32x4_t; 8] = lo(t1197);
						let t1199: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1198[r], vdupq_n_u32(63)));
						let t1200: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x247[r], vreinterpretq_s32_u32(t1199[r])));
						let t1201: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x247[(r + 8)], vreinterpretq_s32_u32(t1199[r])), vshlq_u32(x247[r], vsubq_s32(vreinterpretq_s32_u32(t1199[r]), vdupq_n_s32(32)))));
						let t1202 = cat_w(t1200, t1201);
						x249 = t1202;
						let t1203: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x246[r], x249[r]));
						let t1204: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x246[(r + 8)], x249[(r + 8)]));
						let t1205 = cat_w(t1203, t1204);
						x250 = t1205;
						let t1206: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x250[r], x239[r]));
						let t1207: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x250[(r + 8)], x239[(r + 8)]));
						let t1208 = cat_w(t1206, t1207);
						x251 = t1208;
						let t1209: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x214[r]));
						let t1210 = clt_r(t1209, lo(x8));
						let t1211 = adc_r(hi(x8), hi(x214), t1210);
						let t1212 = cat_w(lo(t1209), t1211);
						x252 = t1212;
						let t1213: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x252[r], x251[r]));
						let t1214 = clt_r(t1213, lo(x252));
						let t1215 = adc_r(hi(x252), hi(x251), t1214);
						let t1216 = cat_w(lo(t1213), t1215);
						x253 = t1216;
						x254 = x253;
						x26 = x254;
					}
					x255 = x26;
					x18 = x255;
				}
				x256 = x18;
				x13 = x256;
			}
			x257 = x13;
			x12 = x257;
		}
		x258 = x12;
		x10 = x258;
	}
	res = x10;
	return res;
}

/// `clif_col_at`.
#[inline(always)]
unsafe fn b95_llll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x4[r]));
	let t3 = clt_r(t2, lo(x0));
	let t4 = adc_r(hi(x0), hi(x4), t3);
	let t5 = cat_w(lo(t2), t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7: [uint32x4_t; 8] = hi(t5);
	let t8 = addrs(t6, t7, live);
	let mut t9 = [Z; 8];
	t9 = ldj_u32(|j| (t8[j] as *const u8) as *const u8);
	x7 = t9;
	let t10 = cat_w(lo(x5), [Z; 8]);
	x8 = t10;
	let t11 = cat_w(lo(x6), [Z; 8]);
	x9 = t11;
	let t12: [uint32x4_t; 8] = lo(x8);
	let t13 = splat(63u32);
	let t14 = and_r(t12, t13);
	let t15: [uint32x4_t; 8] = lo(t14);
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t15[r], vdupq_n_u32(63)));
	let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x9[r], vnegq_s32(vreinterpretq_s32_u32(t16[r]))), vshlq_u32(x9[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t16[r])))));
	let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x9[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t16[r]))));
	let t19 = cat_w(t17, t18);
	x10 = t19;
	let t20: u64 = 1u64;
	let t21 = splat((t20) as u32);
	let t22 = add_r(lo(x10), t21);
	let t23 = clt_r(t22, lo(x10));
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t23[r]));
	let t25 = cat_w(lo(t22), t24);
	x11 = t25;
	let t26 = b93_l_p(l, lid0, live, x11);
	let t27 = cat_w(lo(t26), [Z; 8]);
	x12 = t27;
	let t28: u64 = 63u64;
	let t29 = splat((t28) as u32);
	let t30 = clt_r(t29, lo(x12));
	let t31 = sub_r(t29, lo(x12));
	let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x12[(r + 8)], t30[r]));
	let t33 = cat_w(t31, t32);
	x13 = t33;
	x14 = 1u64;
	let t34: [uint32x4_t; 8] = lo(x13);
	let t35 = and_r(t34, t13);
	let t36: u64 = x14;
	let t37 = splat((t36) as u32);
	let t38 = splat(((t36) >> 32) as u32);
	let t39: [uint32x4_t; 8] = lo(t35);
	let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t39[r], vdupq_n_u32(63)));
	let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t37[r], vreinterpretq_s32_u32(t40[r])));
	let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t38[r], vreinterpretq_s32_u32(t40[r])), vshlq_u32(t37[r], vsubq_s32(vreinterpretq_s32_u32(t40[r]), vdupq_n_s32(32)))));
	let t43 = cat_w(t41, t42);
	x15 = t43;
	let t44: u64 = 18446744073709551615u64;
	let t45 = splat((t44) as u32);
	let t46 = splat(((t44) >> 32) as u32);
	let t47 = add_r(lo(x15), t45);
	let t48 = clt_r(t47, lo(x15));
	let t49 = adc_r(hi(x15), t46, t48);
	let t50 = cat_w(lo(t47), t49);
	x16 = t50;
	let t51: [uint32x4_t; 8] = lo(x8);
	let t52 = and_r(t51, t13);
	let t53: [uint32x4_t; 8] = lo(t52);
	let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t53[r], vdupq_n_u32(63)));
	let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x16[r], vreinterpretq_s32_u32(t54[r])));
	let t56: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x16[(r + 8)], vreinterpretq_s32_u32(t54[r])), vshlq_u32(x16[r], vsubq_s32(vreinterpretq_s32_u32(t54[r]), vdupq_n_s32(32)))));
	let t57 = cat_w(t55, t56);
	x17 = t57;
	let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(x9[r], x17[r]));
	let t59: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(x9[r], x17[r]));
	let t60 = sbc_r(hi(x9), hi(x17), t58);
	let t61 = cat_w(t59, t60);
	x18 = t61;
	let t62: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x13[r]));
	let t63 = clt_r(t62, lo(x8));
	let t64 = adc_r(hi(x8), hi(x13), t63);
	let t65 = cat_w(lo(t62), t64);
	x19 = t65;
	let t66: u64 = 18446744073709551614u64;
	let t67 = splat((t66) as u32);
	let t68 = splat(((t66) >> 32) as u32);
	let t69 = add_r(lo(x19), t67);
	let t70 = clt_r(t69, lo(x19));
	let t71 = adc_r(hi(x19), t68, t70);
	let t72 = cat_w(lo(t69), t71);
	x20 = t72;
	let t73: [uint32x4_t; 8] = lo(x20);
	let t74 = and_r(t73, t13);
	let t75: [uint32x4_t; 8] = lo(t74);
	let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t75[r], vdupq_n_u32(63)));
	let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x18[r], vnegq_s32(vreinterpretq_s32_u32(t76[r]))), vshlq_u32(x18[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t76[r])))));
	let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x18[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t76[r]))));
	let t79 = cat_w(t77, t78);
	x21 = t79;
	let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x13[r]));
	let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<2>(x13[(r + 8)]), vshrq_n_u32::<30>(x13[r])));
	let t82 = cat_w(t80, t81);
	x22 = t82;
	let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x22[r], x21[r]));
	let t84 = clt_r(t83, lo(x22));
	let t85 = adc_r(hi(x22), hi(x21), t84);
	let t86 = cat_w(lo(t83), t85);
	x23 = t86;
	let t87: [uint32x4_t; 8] = lo(x20);
	let t88 = and_r(t87, t13);
	let t89: u64 = x14;
	let t90 = splat((t89) as u32);
	let t91 = splat(((t89) >> 32) as u32);
	let t92: [uint32x4_t; 8] = lo(t88);
	let t93: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t92[r], vdupq_n_u32(63)));
	let t94: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t90[r], vreinterpretq_s32_u32(t93[r])));
	let t95: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t91[r], vreinterpretq_s32_u32(t93[r])), vshlq_u32(t90[r], vsubq_s32(vreinterpretq_s32_u32(t93[r]), vdupq_n_s32(32)))));
	let t96 = cat_w(t94, t95);
	x24 = t96;
	let t97: u64 = 18446744073709551615u64;
	let t98 = splat((t97) as u32);
	let t99 = splat(((t97) >> 32) as u32);
	let t100 = add_r(lo(x24), t98);
	let t101 = clt_r(t100, lo(x24));
	let t102 = adc_r(hi(x24), t99, t101);
	let t103 = cat_w(lo(t100), t102);
	x25 = t103;
	let t104: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x18[r], x25[r]));
	let t105: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x18[(r + 8)], x25[(r + 8)]));
	let t106 = cat_w(t104, t105);
	x26 = t106;
	let t107: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x23[r]));
	let t108: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x23[(r + 8)]), vshrq_n_u32::<29>(x23[r])));
	let t109 = cat_w(t107, t108);
	x27 = t109;
	let t110: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x4[r], x27[r]));
	let t111 = clt_r(t110, lo(x4));
	let t112 = adc_r(hi(x4), hi(x27), t111);
	let t113 = cat_w(lo(t110), t112);
	x28 = t113;
	let t114: u64 = 8u64;
	let t115 = splat((t114) as u32);
	let t116 = add_r(lo(x28), t115);
	let t117 = clt_r(t116, lo(x28));
	let t118: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x28[(r + 8)], Z, t117[r]));
	let t119 = cat_w(lo(t116), t118);
	let t120: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t119[r]));
	let t121 = clt_r(t120, lo(x0));
	let t122 = adc_r(hi(x0), hi(t119), t121);
	let t123 = cat_w(lo(t120), t122);
	let t124: [uint32x4_t; 8] = lo(t123);
	let t125: [uint32x4_t; 8] = hi(t123);
	let t126 = addrs(t124, t125, live);
	let mut t127 = [Z; 16];
	t127 = ldj_u64(|j| (t126[j] as *const u8) as *const u8);
	x29 = t127;
	let t128: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x4[r], x29[r]));
	let t129 = clt_r(t128, lo(x4));
	let t130 = adc_r(hi(x4), hi(x29), t129);
	let t131 = cat_w(lo(t128), t130);
	x30 = t131;
	let t132 = cat_w(lo(x7), [Z; 8]);
	x31 = t132;
	let t133: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x26[r], x31[r]));
	let t134: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x26[r], x31[r]));
	let t135: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t133[r], x26[r], x31[(r + 8)]), x31[r], x26[(r + 8)]));
	let t136 = cat_w(t134, t135);
	x32 = t136;
	let t137: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x30[r], x32[r]));
	let t138 = clt_r(t137, lo(x30));
	let t139 = adc_r(hi(x30), hi(x32), t138);
	let t140 = cat_w(lo(t137), t139);
	x33 = t140;
	res = x33;
	return res;
}

/// `ukl_atomic_add`.
#[inline(always)]
unsafe fn b96_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let mut t1 = [0u32; 32];
	let t2 = words8(live);
	for j in 0..32 { if t2[j] != 0 { t1[j] = AtomicU32::from_ptr(((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32)).fetch_add((x1 as u32), Relaxed) as u32; } }
	return res;
}

/// `ukl_atomic_add`.
#[inline(always)]
unsafe fn b96_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = words16(x0);
	let mut t1 = [0u32; 32];
	for j in 0..32 { { t1[j] = AtomicU32::from_ptr(((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32)).fetch_add((x1 as u32), Relaxed) as u32; } }
	return res;
}

/// `clif_rel_get`.
#[inline(always)]
unsafe fn b97_lslls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u64) -> [uint32x4_t; 16] {
	let mut x5: u64 = 0;
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8: u64 = 0;
	let mut x9 = [Z; 16];
	let mut x10 = [Z; 16];
	let mut x11 = [Z; 16];
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 16];
	let mut x14 = [Z; 16];
	let mut x15 = [Z; 8];
	let mut x16: u64 = 0;
	let mut x17 = [Z; 8];
	let mut x18 = [Z; 8];
	let mut x19 = [Z; 8];
	let mut x20 = [Z; 8];
	let mut x21 = [Z; 8];
	let mut x22 = [Z; 8];
	let mut x23 = [Z; 16];
	let mut x24 = [Z; 16];
	let mut x25 = [Z; 16];
	let mut x26 = [Z; 8];
	let mut x27 = [Z; 8];
	let mut x28 = [Z; 8];
	let mut x29 = [Z; 8];
	let mut x30 = [Z; 16];
	let mut x31 = [Z; 16];
	let mut x32 = [Z; 16];
	let mut x33 = [Z; 16];
	let mut x34 = [Z; 8];
	let mut x35 = [Z; 8];
	let mut x36 = [Z; 16];
	let mut x37 = [Z; 16];
	let mut x38 = [Z; 16];
	let mut x39 = [Z; 8];
	let mut x40 = [Z; 8];
	let mut x41: u64 = 0;
	let mut x42 = [Z; 16];
	let mut x43 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x5 = 0u64;
	let t0 = [Z; 8];
	x6 = t0;
	x7 = t0;
	x8 = 0u64;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t1;
	x11 = t1;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4;
	let t2: u64 = (x5).wrapping_add(144u64);
	let t3 = splat((t2) as u32);
	let t4 = splat(((t2) >> 32) as u32);
	let t5 = add_r(lo(x0), t3);
	let t6 = clt_r(t5, lo(x0));
	let t7 = adc_r(hi(x0), t4, t6);
	let t8 = cat_w(lo(t5), t7);
	let t9: [uint32x4_t; 8] = lo(t8);
	let t10: [uint32x4_t; 8] = hi(t8);
	let t11 = addrs(t9, t10, live);
	let mut t12 = [Z; 16];
	t12 = ldj_u64(|j| (t11[j] as *const u8) as *const u8);
	x14 = t12;
	let t13: u64 = 0u64;
	let t14 = splat((t13) as u32);
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x14[r], x14[(r + 8)], t14[r], Z));
	let t16 = mvn_r(t15);
	let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t16[r]));
	x15 = t17;
	let t18 = splat(((0i32) as u32));
	let t19 = cne_r(x15, t18);
	let t20 = and_r(t19, live);
	if any(&t20) {
		x16 = x5;
		let t21 = splat64(x16);
		x10 = t21;
		let mut t22 = live;
		let mut t23 = [Z; 8];
		loop {
			// Lanes part: each its own rounds.
			let t24 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			t22 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t22[r], t23[r]), t24[r]));
			if !(any(&t22)) { break; }
			let mut t25 = [Z; 8];
			let t26: u64 = 8u64;
			let t27 = splat((t26) as u32);
			let t28 = add_r(lo(x10), t27);
			let t29 = clt_r(t28, lo(x10));
			let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t29[r]));
			let t31 = cat_w(lo(t28), t30);
			let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t31[r]));
			let t33 = clt_r(t32, lo(x0));
			let t34 = adc_r(hi(x0), hi(t31), t33);
			let t35 = cat_w(lo(t32), t34);
			let t36: [uint32x4_t; 8] = lo(t35);
			let t37: [uint32x4_t; 8] = hi(t35);
			let t38 = addrs(t36, t37, t22);
			let mut t39 = [Z; 8];
			t39 = ldj_u32(|j| (t38[j] as *const u8) as *const u8);
			x17 = t39;
			let t40: u64 = 144u64;
			let t41 = splat((t40) as u32);
			let t42 = add_r(lo(x10), t41);
			let t43 = clt_r(t42, lo(x10));
			let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t43[r]));
			let t45 = cat_w(lo(t42), t44);
			let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t45[r]));
			let t47 = clt_r(t46, lo(x0));
			let t48 = adc_r(hi(x0), hi(t45), t47);
			let t49 = cat_w(lo(t46), t48);
			let t50: [uint32x4_t; 8] = lo(t49);
			let t51: [uint32x4_t; 8] = hi(t49);
			let t52 = addrs(t50, t51, t22);
			let mut t53 = [Z; 16];
			t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
			x13 = bsl_w(t22, t53, x13);
			let t54 = clt_r(x6, x17);
			let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t54[r]));
			x18 = t55;
			let t56: u64 = 0u64;
			let t57 = splat((t56) as u32);
			let t58: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x13[r], x13[(r + 8)], t57[r], Z));
			let t59 = mvn_r(t58);
			let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t59[r]));
			x19 = t60;
			let t61 = and_r(x18, x19);
			let t62: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t61[r], vdupq_n_u32(255)));
			x20 = t62;
			let t63 = cne_r(x20, t18);
			let t64 = and_r(t63, t22);
			if any(&t64) {
				let t65: u64 = 4u64;
				let t66 = splat((t65) as u32);
				let t67 = add_r(lo(x10), t66);
				let t68 = clt_r(t67, lo(x10));
				let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t68[r]));
				let t70 = cat_w(lo(t67), t69);
				let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t70[r]));
				let t72 = clt_r(t71, lo(x0));
				let t73 = adc_r(hi(x0), hi(t70), t72);
				let t74 = cat_w(lo(t71), t73);
				let t75: [uint32x4_t; 8] = lo(t74);
				let t76: [uint32x4_t; 8] = hi(t74);
				let t77 = addrs(t75, t76, t22);
				let mut t78 = [Z; 8];
				t78 = ldj_u32(|j| (t77[j] as *const u8) as *const u8);
				x21 = bsl_r(t22, t78, x21);
				let t79 = splat(64u32);
				let t80 = and_r(x21, t79);
				x22 = bsl_r(t22, t80, x22);
				let t81 = cne_r(x22, t0);
				let mut t82 = [Z; 16];
				let t83 = and_r(t22, t81);
				let t84 = bic_r(t22, t81);
				{
					let t85 = splat64(x8);
					t82 = bsl_w(t83, t85, t82);
				}
				{
					t82 = bsl_w(t84, x10, t82);
				}
				x23 = bsl_w(t22, t82, x23);
				let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x23[r], x13[r]));
				let t87 = clt_r(t86, lo(x23));
				let t88 = adc_r(hi(x23), hi(x13), t87);
				let t89 = cat_w(lo(t86), t88);
				x24 = bsl_w(t22, t89, x24);
				let t90: u64 = 152u64;
				let t91 = splat((t90) as u32);
				let t92 = add_r(lo(x10), t91);
				let t93 = clt_r(t92, lo(x10));
				let t94: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t93[r]));
				let t95 = cat_w(lo(t92), t94);
				let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t95[r]));
				let t97 = clt_r(t96, lo(x0));
				let t98 = adc_r(hi(x0), hi(t95), t97);
				let t99 = cat_w(lo(t96), t98);
				let t100: [uint32x4_t; 8] = lo(t99);
				let t101: [uint32x4_t; 8] = hi(t99);
				let t102 = addrs(t100, t101, t22);
				let mut t103 = [Z; 16];
				t103 = ldj_u64(|j| (t102[j] as *const u8) as *const u8);
				x25 = bsl_w(t22, t103, x25);
				let t104: u64 = 160u64;
				let t105 = splat((t104) as u32);
				let t106 = add_r(lo(x10), t105);
				let t107 = clt_r(t106, lo(x10));
				let t108: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t107[r]));
				let t109 = cat_w(lo(t106), t108);
				let t110: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t109[r]));
				let t111 = clt_r(t110, lo(x0));
				let t112 = adc_r(hi(x0), hi(t109), t111);
				let t113 = cat_w(lo(t110), t112);
				let t114: [uint32x4_t; 8] = lo(t113);
				let t115: [uint32x4_t; 8] = hi(t113);
				let t116 = addrs(t114, t115, t22);
				let mut t117 = [Z; 8];
				t117 = ldj_u32(|j| (t116[j] as *const u8) as *const u8);
				x26 = bsl_r(t22, t117, x26);
				let t118: u64 = 0u64;
				let t119 = splat((t118) as u32);
				let t120: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x25[r], x25[(r + 8)], t119[r], Z));
				let t121 = mvn_r(t120);
				let t122: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t121[r]));
				x27 = bsl_r(t22, t122, x27);
				let t123 = clt_r(x6, x26);
				let t124: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t123[r]));
				x28 = bsl_r(t22, t124, x28);
				let t125 = and_r(x27, x28);
				let t126: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t125[r], vdupq_n_u32(255)));
				x29 = bsl_r(t22, t126, x29);
				let t127: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x10[r], x25[r]));
				let t128 = clt_r(t127, lo(x10));
				let t129 = adc_r(hi(x10), hi(x25), t128);
				let t130 = cat_w(lo(t127), t129);
				x30 = bsl_w(t22, t130, x30);
				let t131 = cne_r(x29, t18);
				let mut t132 = [Z; 16];
				let t133 = and_r(t22, t131);
				let t134 = bic_r(t22, t131);
				{
					t132 = bsl_w(t133, x30, t132);
				}
				{
					t132 = bsl_w(t134, x24, t132);
				}
				x31 = bsl_w(t22, t132, x31);
				x32 = bsl_w(t22, x31, x32);
				x10 = bsl_w(t22, x32, x10);
				t25 = orr_r(t25, t22);
			} else {
				x33 = bsl_w(t22, x10, x33);
				x34 = bsl_r(t22, x17, x34);
				x11 = bsl_w(t22, x33, x11);
				x12 = bsl_r(t22, x34, x12);
				t23 = orr_r(t23, t22);
			}
		}
		let t135 = sub_r(x6, x12);
		x35 = t135;
		let t136: u64 = 40u64;
		let t137 = splat((t136) as u32);
		let t138 = add_r(lo(x11), t137);
		let t139 = clt_r(t138, lo(x11));
		let t140: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t139[r]));
		let t141 = cat_w(lo(t138), t140);
		x36 = t141;
		let t142 = b48_llll_p(l, lid0, live, x0, x36, x35, x7);
		x37 = t142;
		x38 = x37;
		x9 = x38;
	} else {
		let t143: u64 = (x5).wrapping_add(8u64);
		let t144 = splat((t143) as u32);
		let t145 = splat(((t143) >> 32) as u32);
		let t146 = add_r(lo(x0), t144);
		let t147 = clt_r(t146, lo(x0));
		let t148 = adc_r(hi(x0), t145, t147);
		let t149 = cat_w(lo(t146), t148);
		let t150: [uint32x4_t; 8] = lo(t149);
		let t151: [uint32x4_t; 8] = hi(t149);
		let t152 = addrs(t150, t151, live);
		let mut t153 = [Z; 8];
		t153 = ldj_u32(|j| (t152[j] as *const u8) as *const u8);
		x39 = t153;
		let t154 = sub_r(x6, x39);
		x40 = t154;
		x41 = (x5).wrapping_add(40u64);
		let t155 = b48_lsll_p(l, lid0, live, x0, x41, x40, x7);
		x42 = t155;
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}


/// `ukl_sg_inclusive_sum_ref`.
#[inline(always)]
unsafe fn b99_ll_f(l: &Launch, lid0: u32, mut x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	x2 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x2) < (32u32))) { break; }
		let t0 = b103_ls_f(l, lid0, x0, x2);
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


/// `ukl_sg_sum_native`.
#[inline(always)]
unsafe fn b101_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8]) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = words8(x0);
	let mut t1: u32 = 0;
	for j in 0..32 { if (4294967295u32 >> j) & 1 != 0 { let (r, x) = (t1, t0[j] as u32); t1 = r.wrapping_add(x); } }
	res = (t1 as u32);
	return res;
}


/// `ukl_sg_shuffle_up`.
#[inline(always)]
unsafe fn b103_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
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


/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn consolidate_sketch_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "consolidate_sketch: a group of one SIMD group (32 threads)");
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
	let mut t8798: bool = !(arg6).is_null();
	if t8798 {
		let mut t8799: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t8799 {
			t8799 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t8800: bool = t8799;
		if !t8800 {
			t8800 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t8798 = t8800;
	}
	if t8798 {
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
