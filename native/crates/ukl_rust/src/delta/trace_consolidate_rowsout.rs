//! `consolidate_rowsout` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `consolidate_rowsout_inner`.
#[inline]
unsafe fn b0_r0r1r2sr4r5g_f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12 = [Z; 16];
	let mut x13: u32 = 0;
	let mut live = splat(u32::MAX);
	let t4 = [Z; 8];
	x7 = t4;
	let t5 = iota(gid0);
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t5[r], vdupq_n_s32(-5)));
	let t7 = b1_lslp7_f(l, lid0, arg5_w, x3, t6, &mut x7);
	x8 = t7;
	let t8 = splat(4294967295u32);
	let t9 = ceq_r(x8, t8);
	{
		live = bic_r(live, t9);
	}
	if any(&live) {
		let t10 = splat(a0);
		let t11 = mul_r(x8, t10);
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t11[r]));
		let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t11[r]));
		let t14 = cat_w(t12, t13);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(arg1_w[r], t14[r]));
		let t16 = clt_r(t15, lo(arg1_w));
		let t17 = adc_r(hi(arg1_w), hi(t14), t16);
		let t18 = cat_w(lo(t15), t17);
		arg1_w = t18;
		let t19: [uint32x4_t; 8] = lo(arg1_w);
		let t20: [uint32x4_t; 8] = hi(arg1_w);
		let t21 = addrs(t19, t20, live);
		let t22 = splat(a1);
		let t23 = mul_r(x8, t22);
		let t24 = add_r(lo(arg2_w), t23);
		let t25 = clt_r(t24, lo(arg2_w));
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(arg2_w[(r + 8)], Z, t25[r]));
		let t27 = cat_w(lo(t24), t26);
		arg2_w = t27;
		let t28: [uint32x4_t; 8] = lo(arg2_w);
		let t29: [uint32x4_t; 8] = hi(arg2_w);
		let t30 = addrs(t28, t29, live);
		let t31 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t32 = mul_r(x8, t31);
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t32[r]));
		let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t32[r]));
		let t35 = cat_w(t33, t34);
		let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(arg4_w[r], t35[r]));
		let t37 = clt_r(t36, lo(arg4_w));
		let t38 = adc_r(hi(arg4_w), hi(t35), t37);
		let t39 = cat_w(lo(t36), t38);
		arg4_w = t39;
		let t40: [uint32x4_t; 8] = lo(arg4_w);
		let t41: [uint32x4_t; 8] = hi(arg4_w);
		let t42 = addrs(t40, t41, live);
		let t43 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t44 = mul_r(x8, t43);
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t44[r]));
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t44[r]));
		let t47 = cat_w(t45, t46);
		let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(arg5_w[r], t47[r]));
		let t49 = clt_r(t48, lo(arg5_w));
		let t50 = adc_r(hi(arg5_w), hi(t47), t49);
		let t51 = cat_w(lo(t48), t50);
		arg5_w = t51;
		let t52: [uint32x4_t; 8] = lo(arg5_w);
		let t53: [uint32x4_t; 8] = hi(arg5_w);
		let t54 = addrs(t52, t53, live);
		let t55 = splat(32u32);
		let t56 = mul_r(x7, t55);
		let t57 = sub_r(t5, t56);
		x9 = t57;
		let t58: u64 = ((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64);
		let t59 = splat((t58) as u32);
		let t60 = splat(((t58) >> 32) as u32);
		let t61 = add_r(lo(arg4_w), t59);
		let t62 = clt_r(t61, lo(arg4_w));
		let t63 = adc_r(hi(arg4_w), t60, t62);
		let t64 = cat_w(lo(t61), t63);
		let t65: [usize; 32] = core::array::from_fn(|j| t42[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let mut t66 = [Z; 8];
		t66 = ldj_u32(|j| (t65[j] as *const u8) as *const u8);
		let t67 = cge_r(x9, t66);
		let t68 = bic_r(live, t67);
		let mut t69: [uint32x4_t; 8] = t67;
		if any(&t68) {
			let t70 = b2_l_p(l, lid0, t68, arg5_w);
			t69 = bsl_r(t68, t70, t69);
		}
		let t71 = and_r(live, t69);
		{
			live = bic_r(live, t71);
		}
		if any(&live) {
			let t72 = b3_r0lls_p(l, lid0, live, arg0, arg1_w, arg2_w, ((1i32) != 0));
			let t73: u64 = (1u64).wrapping_mul(4u64);
			let t74 = splat((t73) as u32);
			let t75 = splat(((t73) >> 32) as u32);
			let t76 = add_r(lo(arg1_w), t74);
			let t77 = clt_r(t76, lo(arg1_w));
			let t78 = adc_r(hi(arg1_w), t75, t77);
			let t79 = cat_w(lo(t76), t78);
			let t80: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let mut t81 = [Z; 8];
			t81 = ldj_u32(|j| (t80[j] as *const u8) as *const u8);
			let t82 = b5_r0l_p(l, lid0, live, arg0, t81);
			let t83 = iota(0u32);
			let t84 = ix_on(live, t83);
			let t85 = ld_u32(((t72.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t84, 40);
			let t86 = b4_ll_p(l, lid0, live, t82, t85);
			let t87: u64 = (1u64).wrapping_mul(4u64);
			let t88 = splat((t87) as u32);
			let t89 = splat(((t87) >> 32) as u32);
			let t90 = add_r(lo(arg1_w), t88);
			let t91 = clt_r(t90, lo(arg1_w));
			let t92 = adc_r(hi(arg1_w), t89, t91);
			let t93 = cat_w(lo(t90), t92);
			let t94: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let mut t95 = [Z; 8];
			t95 = ldj_u32(|j| (t94[j] as *const u8) as *const u8);
			let t96 = b5_r0l_p(l, lid0, live, arg0, t95);
			x12 = t96;
			let t97: [uint32x4_t; 8] = lo(x12);
			let t98: [uint32x4_t; 8] = hi(x12);
			let t99 = addrs(t97, t98, live);
			let t100: u64 = (3u64).wrapping_mul(4u64);
			let t101 = splat((t100) as u32);
			let t102 = splat(((t100) >> 32) as u32);
			let t103 = add_r(lo(arg1_w), t101);
			let t104 = clt_r(t103, lo(arg1_w));
			let t105 = adc_r(hi(arg1_w), t102, t104);
			let t106 = cat_w(lo(t103), t105);
			let t107: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(((3u64).wrapping_mul(4u64)) as u64 as usize));
			let mut t108 = [Z; 8];
			t108 = ldj_u32(|j| (t107[j] as *const u8) as *const u8);
			let t109 = b5_r0l_p(l, lid0, live, arg0, t108);
			let t110 = ix_on(live, t83);
			let t111 = ld_u32(((t72.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t110, 40);
			let t112 = b7_ai40_p(l, lid0, live, (t72.as_ptr() as *const u8), 0u32);
			let t113 = ix_on(live, t83);
			let t114 = ld_u32((t112.as_ptr() as *const u8) as *const u8, t113, 184);
			let t115 = b8_ai64_p(l, lid0, live, (t86.as_ptr() as *const u8), 0u32);
			let t116 = mul_r(t114, t115);
			let t117 = b6_lll_p(l, lid0, live, t109, t111, t116);
			let t118 = b9_ai64_p(l, lid0, live, (t86.as_ptr() as *const u8), 0u32);
			let t119 = clt_r(x9, t118);
			let t120 = and_r(live, t119);
			if any(&t120) {
				b10_ai40ai64l_p(l, lid0, t120, (t72.as_ptr() as *const u8), 0u32, (t86.as_ptr() as *const u8), 0u32, x9);
				b11_ai40ai64l_p(l, lid0, t120, (t72.as_ptr() as *const u8), 0u32, (t86.as_ptr() as *const u8), 0u32, x9);
			}
			let t121 = b7_ai40_p(l, lid0, live, (t72.as_ptr() as *const u8), 0u32);
			let t122 = ix_on(live, t83);
			let t123 = ld_u32((t121.as_ptr() as *const u8) as *const u8, t122, 184);
			let t124 = b8_ai64_p(l, lid0, live, (t86.as_ptr() as *const u8), 0u32);
			let t125 = mul_r(t123, t124);
			let t126 = clt_r(x9, t125);
			let t127 = and_r(live, t126);
			if any(&t127) {
				let t128 = b13_ai40l_p(l, lid0, t127, (t72.as_ptr() as *const u8), 0u32, x12);
				b12_lai40ai200l_p(l, lid0, t127, x12, (t117.as_ptr() as *const u8), 0u32, (t128.as_ptr() as *const u8), 0u32, x9);
			}
		}
	}
}

/// `delta_instance`.
#[inline(always)]
unsafe fn b1_lslp7_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: *const u8, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = b14_ls_f(l, lid0, x0, x1);
	let t1: u64 = (3u64).wrapping_mul(4u64);
	let t2 = splat((t1) as u32);
	let t3 = splat(((t1) >> 32) as u32);
	let t4 = add_r(lo(t0), t2);
	let t5 = clt_r(t4, lo(t0));
	let t6 = adc_r(hi(t0), t3, t5);
	let t7 = cat_w(lo(t4), t6);
	x4 = t7;
	let t8: [uint32x4_t; 8] = lo(x4);
	let t9: [uint32x4_t; 8] = hi(x4);
	let t10 = addrs(t8, t9, splat(u32::MAX));
	let t11: u64 = (((a0) as u64)).wrapping_mul(4u64);
	let t12 = splat((t11) as u32);
	let t13 = splat(((t11) >> 32) as u32);
	let t14 = add_r(lo(x4), t12);
	let t15 = clt_r(t14, lo(x4));
	let t16 = adc_r(hi(x4), t13, t15);
	let t17 = cat_w(lo(t14), t16);
	let t18: [usize; 32] = core::array::from_fn(|j| t10[j].wrapping_add(((((a0) as u64)).wrapping_mul(4u64)) as u64 as usize));
	let mut t19 = [Z; 8];
	t19 = ldj_u32(|j| (t18[j] as *const u8) as *const u8);
	let t20 = cge_r(x2, t19);
	{
		let t21 = splat(4294967295u32);
		res = bsl_r(t20, t21, res);
		live = bic_r(live, t20);
	}
	if any(&live) {
		let t22 = [Z; 8];
		x5 = t22;
		let mut t23 = live;
		loop {
			let t24 = bits(&t23);
			if t24.count_ones() <= 2 {
				let mut t25 = t24;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = words8(x2);
					let mut x2_j: u32 = t26[j];
					let t27 = words16(x4);
					let mut x4_j: *const u8 = (((t27[32 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8);
					let t28 = words8(x5);
					let mut x5_j: u32 = t28[j];
					loop {
						if !((((x4_j.wrapping_add(((((x5_j).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) <= (x2_j))) { break; }
						let t29 = x5_j;
						x5_j = (x5_j).wrapping_add(1u32);
					}
					let mut t30 = words8(x5);
					t30[j] = x5_j as u32;
					x5 = regs8(t30);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t31 = splat(1u32);
			let t32 = add_r(x5, t31);
			let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t32[r]));
			let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t32[r]));
			let t35 = cat_w(t33, t34);
			let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x4[r], t35[r]));
			let t37 = clt_r(t36, lo(x4));
			let t38 = adc_r(hi(x4), hi(t35), t37);
			let t39 = cat_w(lo(t36), t38);
			let t40: [uint32x4_t; 8] = lo(t39);
			let t41: [uint32x4_t; 8] = hi(t39);
			let t42 = addrs(t40, t41, t23);
			let mut t43 = [Z; 8];
			t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t44 = cle_r(t43, x2);
			t23 = and_r(t23, t44);
			if !(any(&t23)) { break; }
			let t45 = x5;
			x5 = sub_r(x5, t23);
		}
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r]));
		let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r]));
		let t48 = cat_w(t46, t47);
		let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x4[r], t48[r]));
		let t50 = clt_r(t49, lo(x4));
		let t51 = adc_r(hi(x4), hi(t48), t50);
		let t52 = cat_w(lo(t49), t51);
		let t53: [uint32x4_t; 8] = lo(t52);
		let t54: [uint32x4_t; 8] = hi(t52);
		let t55 = addrs(t53, t54, live);
		let mut t56 = [Z; 8];
		t56 = ldj_u32(|j| (t55[j] as *const u8) as *const u8);
		(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t56, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		res = bsl_r(live, x5, res);
		live = bic_r(live, live);
	}
	res
}

/// `delta_stopped`.
#[inline(always)]
unsafe fn b2_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u64 = (90u64).wrapping_mul(4u64);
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
	let t11 = [Z; 8];
	let t12 = cne_r(t10, t11);
	let t13: u64 = (91u64).wrapping_mul(4u64);
	let t14 = splat((t13) as u32);
	let t15 = splat(((t13) >> 32) as u32);
	let t16 = add_r(lo(x0), t14);
	let t17 = clt_r(t16, lo(x0));
	let t18 = adc_r(hi(x0), t15, t17);
	let t19 = cat_w(lo(t16), t18);
	let t20: [uint32x4_t; 8] = lo(t19);
	let t21: [uint32x4_t; 8] = hi(t19);
	let t22 = addrs(t20, t21, live);
	let mut t23 = [Z; 8];
	t23 = ldj_u32(|j| (t22[j] as *const u8) as *const u8);
	let t24 = cne_r(t23, t11);
	let t25 = orr_r(t12, t24);
	res = t25;
	return res;
}

/// `src_of`.
#[inline(always)]
unsafe fn b3_r0lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: bool) -> [[u8; 40]; 32] {
	let mut x6 = [Z; 8];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0 = [Z; 8];
	let mut x5_4 = [Z; 8];
	let mut x4_8 = [Z; 16];
	let mut x5_8 = [Z; 8];
	let mut x4_16 = [Z; 16];
	let mut x4_24 = [Z; 8];
	let mut x4_28 = [Z; 8];
	let mut x4_32 = [Z; 8];
	let mut x4_36 = [Z; 8];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0: u64 = (0u64).wrapping_mul(4u64);
		let t1 = splat((t0) as u32);
		let t2 = splat(((t0) >> 32) as u32);
		let t3 = add_r(lo(x1), t1);
		let t4 = clt_r(t3, lo(x1));
		let t5 = adc_r(hi(x1), t2, t4);
		let t6 = cat_w(lo(t3), t5);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8: [uint32x4_t; 8] = hi(t6);
		let t9 = addrs(t7, t8, live);
		let mut t10 = [Z; 8];
		t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11 = b5_r0l_p(l, lid0, live, arg0, t10);
		x4_8 = t11;
		let t12: [uint32x4_t; 8] = lo(x4_8);
		let t13: [uint32x4_t; 8] = hi(x4_8);
		let t14 = addrs(t12, t13, live);
		let t15: u64 = 344u64;
		let t16 = splat((t15) as u32);
		let t17 = add_r(lo(x4_8), t16);
		let t18 = clt_r(t17, lo(x4_8));
		let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4_8[(r + 8)], Z, t18[r]));
		let t20 = cat_w(lo(t17), t19);
		let t21: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add((344u64) as u64 as usize));
		x4_16 = t20;
		let t22: [uint32x4_t; 8] = lo(x4_16);
		let t23: [uint32x4_t; 8] = hi(x4_16);
		let t24 = addrs(t22, t23, live);
		let t25: [uint32x4_t; 8] = lo(x2);
		let t26: [uint32x4_t; 8] = hi(x2);
		let t27 = addrs(t25, t26, live);
		let mut t28 = [Z; 8];
		t28 = ldj_u32(|j| (t27[j] as *const u8) as *const u8);
		x4_32 = t28;
		let t29 = b15_l_p(l, lid0, live, x4_8);
		x4_36 = t29;
		let t30 = splat(4294967295u32);
		x4_24 = t30;
		let t31 = [Z; 8];
		x4_28 = t31;
		let mut t32 = [[0u8; 40]; 32];
		let t33 = words16(x4_8);
		let t34 = words16(x4_16);
		let t35 = words8(x4_24);
		let t36 = words8(x4_28);
		let t37 = words8(x4_32);
		let t38 = words8(x4_36);
		for j in 0..32 { (t32[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t32[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t33[32 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8)); (t32[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t34[32 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8)); (t32[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t35[j]); (t32[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t36[j]); (t32[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t37[j]); (t32[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t38[j]); }
		for j in 0..32 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
		return res;
	}
	let t39: [uint32x4_t; 8] = lo(x2);
	let t40: [uint32x4_t; 8] = hi(x2);
	let t41 = addrs(t39, t40, live);
	let mut t42 = [Z; 8];
	t42 = ldj_u32(|j| (t41[j] as *const u8) as *const u8);
	x5_0 = t42;
	let t43: u64 = 4u64;
	let t44 = splat((t43) as u32);
	let t45 = add_r(lo(x2), t44);
	let t46 = clt_r(t45, lo(x2));
	let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t46[r]));
	let t48 = cat_w(lo(t45), t47);
	let t49: [uint32x4_t; 8] = lo(t48);
	let t50: [uint32x4_t; 8] = hi(t48);
	let t51 = addrs(t49, t50, live);
	let mut t52 = [Z; 8];
	t52 = ldj_u32(|j| (t51[j] as *const u8) as *const u8);
	x5_4 = t52;
	let t53: u64 = 8u64;
	let t54 = splat((t53) as u32);
	let t55 = add_r(lo(x2), t54);
	let t56 = clt_r(t55, lo(x2));
	let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t56[r]));
	let t58 = cat_w(lo(t55), t57);
	let t59: [uint32x4_t; 8] = lo(t58);
	let t60: [uint32x4_t; 8] = hi(t58);
	let t61 = addrs(t59, t60, live);
	let mut t62 = [Z; 8];
	t62 = ldj_u32(|j| (t61[j] as *const u8) as *const u8);
	x5_8 = t62;
	let t63 = splat64(0u64);
	x4_8 = t63;
	let t64: [uint32x4_t; 8] = lo(x4_8);
	let t65: [uint32x4_t; 8] = hi(x4_8);
	let t66 = addrs(t64, t65, live);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t67 = b5_r0l_p(l, lid0, live, arg0, x5_0);
	let t68: u64 = 424u64;
	let t69 = splat((t68) as u32);
	let t70 = add_r(lo(t67), t69);
	let t71 = clt_r(t70, lo(t67));
	let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t67[(r + 8)], Z, t71[r]));
	let t73 = cat_w(lo(t70), t72);
	x4_16 = t73;
	let t74: [uint32x4_t; 8] = lo(x4_16);
	let t75: [uint32x4_t; 8] = hi(x4_16);
	let t76 = addrs(t74, t75, live);
	let t77 = [Z; 8];
	x4_36 = t77;
	x6 = x5_0;
	x7 = 0u32;
	let mut t78 = live;
	loop {
		// Lanes part: each its own rounds.
		let t79 = splat(x7);
		let t80 = clt_r(t79, x5_4);
		t78 = and_r(t78, t80);
		if !(any(&t78)) { break; }
		let t81 = b16_r0l_p(l, lid0, t78, arg0, x6);
		let t82 = iota(0u32);
		let t83 = ix_on(t78, t82);
		let t84 = ld_u32(((t81.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t83, 64);
		let t85 = ix_on(t78, t82);
		let t86 = ld_u32(((t81.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t85, 64);
		let t87 = sub_r(t84, t86);
		let t88 = b17_ai64_p(l, lid0, t78, (t81.as_ptr() as *const u8), 0u32);
		let t89 = add_r(t87, t88);
		let t90 = add_r(x4_36, t89);
		x4_36 = bsl_r(t78, t90, x4_36);
		let t91 = ix_on(t78, t82);
		let t92 = ld_u32(((t81.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t91, 64);
		x6 = t92;
		let t93 = and_r(t78, live);
		let t94 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	let mut t95 = [[0u8; 40]; 32];
	let t96 = words16(x4_8);
	let t97 = words16(x4_16);
	let t98 = words8(x4_24);
	let t99 = words8(x4_28);
	let t100 = words8(x4_32);
	let t101 = words8(x4_36);
	for j in 0..32 { (t95[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t95[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t96[32 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8)); (t95[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t97[32 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8)); (t95[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t98[j]); (t95[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t99[j]); (t95[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t100[j]); (t95[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t101[j]); }
	for j in 0..32 { { res[j] = (((t95.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `work_of`.
#[inline(always)]
unsafe fn b4_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x3 = [Z; 8];
	let mut x2_0 = [Z; 16];
	let mut x2_8 = [Z; 8];
	let mut x2_12 = [Z; 8];
	let mut x2_16 = [Z; 8];
	let mut x2_20 = [Z; 8];
	let mut x2_24 = [Z; 8];
	let mut x2_28 = [Z; 8];
	let mut x2_32 = [Z; 8];
	let mut x2_36 = [Z; 8];
	let mut x2_40 = [Z; 8];
	let mut x2_44 = [Z; 8];
	let mut x2_48 = [Z; 8];
	let mut x2_52 = [Z; 8];
	let mut x2_56 = [Z; 8];
	let mut x2_60: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	let t0 = b18_s_p(l, lid0, live, 552u32);
	let t1: u64 = ((t0) as u64);
	let t2 = splat((t1) as u32);
	let t3 = splat(((t1) >> 32) as u32);
	let t4 = add_r(lo(x0), t2);
	let t5 = clt_r(t4, lo(x0));
	let t6 = adc_r(hi(x0), t3, t5);
	let t7 = cat_w(lo(t4), t6);
	x2_0 = t7;
	let t8: [uint32x4_t; 8] = lo(x2_0);
	let t9: [uint32x4_t; 8] = hi(x2_0);
	let t10 = addrs(t8, t9, live);
	x2_8 = x1;
	let t11 = splat(64u32);
	let t12 = add_r(x1, t11);
	let t13 = splat(1u32);
	let t14 = sub_r(t12, t13);
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t14[r], vdupq_n_s32(-6)));
	x2_12 = t15;
	x3 = t11;
	x2_16 = x3;
	let t16 = splat(4u32);
	let t17 = mul_r(t16, x1);
	let t18 = add_r(x3, t17);
	let t19 = b19_l_p(l, lid0, live, t18);
	x3 = t19;
	x2_20 = x3;
	let t20 = mul_r(t16, x1);
	let t21 = add_r(x3, t20);
	let t22 = b19_l_p(l, lid0, live, t21);
	x3 = t22;
	x2_24 = x3;
	let t23 = mul_r(t16, x1);
	let t24 = add_r(x3, t23);
	let t25 = b19_l_p(l, lid0, live, t24);
	x3 = t25;
	x2_28 = x3;
	let t26 = add_r(x2_12, t13);
	let t27 = mul_r(t16, t26);
	let t28 = add_r(x3, t27);
	let t29 = b19_l_p(l, lid0, live, t28);
	x3 = t29;
	x2_32 = x3;
	let t30 = add_r(x2_12, t13);
	let t31 = mul_r(t16, t30);
	let t32 = add_r(x3, t31);
	let t33 = b19_l_p(l, lid0, live, t32);
	x3 = t33;
	x2_36 = x3;
	let t34 = mul_r(t16, x1);
	let t35 = add_r(x3, t34);
	let t36 = b19_l_p(l, lid0, live, t35);
	x3 = t36;
	x2_40 = x3;
	let t37 = mul_r(t16, x1);
	let t38 = add_r(x3, t37);
	let t39 = b19_l_p(l, lid0, live, t38);
	x3 = t39;
	x2_44 = x3;
	let t40 = mul_r(t16, x1);
	let t41 = add_r(x3, t40);
	let t42 = b19_l_p(l, lid0, live, t41);
	x3 = t42;
	x2_48 = x3;
	let t43 = add_r(x1, t13);
	let t44 = mul_r(t16, t43);
	let t45 = add_r(x3, t44);
	let t46 = b19_l_p(l, lid0, live, t45);
	x3 = t46;
	x2_52 = x3;
	let t47 = mul_r(t16, x1);
	let t48 = add_r(x3, t47);
	let t49 = b19_l_p(l, lid0, live, t48);
	x3 = t49;
	x2_56 = x3;
	let mut t50 = [[0u8; 64]; 32];
	let t51 = words16(x2_0);
	let t52 = words8(x2_8);
	let t53 = words8(x2_12);
	let t54 = words8(x2_16);
	let t55 = words8(x2_20);
	let t56 = words8(x2_24);
	let t57 = words8(x2_28);
	let t58 = words8(x2_32);
	let t59 = words8(x2_36);
	let t60 = words8(x2_40);
	let t61 = words8(x2_44);
	let t62 = words8(x2_48);
	let t63 = words8(x2_52);
	let t64 = words8(x2_56);
	for j in 0..32 { (t50[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t51[32 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8)); (t50[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t52[j]); (t50[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t53[j]); (t50[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t54[j]); (t50[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t55[j]); (t50[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t56[j]); (t50[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t57[j]); (t50[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t58[j]); (t50[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t59[j]); (t50[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t60[j]); (t50[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t61[j]); (t50[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t62[j]); (t50[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t63[j]); (t50[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t64[j]); (t50[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60); }
	for j in 0..32 { { res[j] = (((t50.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b5_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b20_r0l_p(l, lid0, live, arg0, x1);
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

/// `sw_of`.
#[inline(always)]
unsafe fn b6_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [[u8; 40]; 32] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x3_0 = [Z; 16];
	let mut x3_8 = [Z; 8];
	let mut x3_12 = [Z; 8];
	let mut x3_16 = [Z; 8];
	let mut x3_20 = [Z; 8];
	let mut x3_24 = [Z; 8];
	let mut x3_28 = [Z; 8];
	let mut x3_32 = [Z; 8];
	let mut x3_36: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x3_0 = x0;
	let t0: [uint32x4_t; 8] = lo(x3_0);
	let t1: [uint32x4_t; 8] = hi(x3_0);
	let t2 = addrs(t0, t1, live);
	let t3 = b18_s_p(l, lid0, live, 320u32);
	let t4 = splat((t3).wrapping_add(4194304u32));
	x4 = t4;
	let t5 = splat(64u32);
	let t6 = add_r(x1, t5);
	let t7 = splat(1u32);
	let t8 = sub_r(t6, t7);
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t8[r], vdupq_n_s32(-6)));
	x5 = t9;
	x3_8 = x4;
	let t10 = splat(8u32);
	let t11 = mul_r(t10, x1);
	let t12 = add_r(x4, t11);
	let t13 = b19_l_p(l, lid0, live, t12);
	x4 = t13;
	x3_12 = x4;
	let t14 = add_r(x5, t7);
	let t15 = mul_r(t10, t14);
	let t16 = add_r(x4, t15);
	let t17 = b19_l_p(l, lid0, live, t16);
	x4 = t17;
	x3_16 = x4;
	let t18 = b21_l_p(l, lid0, live, x1);
	let t19 = splat(16u32);
	let t20 = mul_r(t19, t18);
	let t21 = add_r(x4, t20);
	let t22 = b19_l_p(l, lid0, live, t21);
	x4 = t22;
	x3_20 = x4;
	let t23 = mul_r(t10, x2);
	let t24 = add_r(x4, t23);
	let t25 = b19_l_p(l, lid0, live, t24);
	x4 = t25;
	x3_24 = x4;
	let t26 = splat(4u32);
	let t27 = mul_r(t26, x2);
	let t28 = add_r(x4, t27);
	let t29 = b19_l_p(l, lid0, live, t28);
	x4 = t29;
	x3_28 = x4;
	let t30 = mul_r(t26, x2);
	let t31 = add_r(x4, t30);
	let t32 = b19_l_p(l, lid0, live, t31);
	x4 = t32;
	x3_32 = x4;
	let mut t33 = [[0u8; 40]; 32];
	let t34 = words16(x3_0);
	let t35 = words8(x3_8);
	let t36 = words8(x3_12);
	let t37 = words8(x3_16);
	let t38 = words8(x3_20);
	let t39 = words8(x3_24);
	let t40 = words8(x3_28);
	let t41 = words8(x3_32);
	for j in 0..32 { (t33[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t34[32 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8)); (t33[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t35[j]); (t33[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t36[j]); (t33[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t37[j]); (t33[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t38[j]); (t33[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t39[j]); (t33[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t40[j]); (t33[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t41[j]); (t33[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x3_36); }
	for j in 0..32 { { res[j] = (((t33.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `keys_of`.
#[inline(always)]
unsafe fn b7_ai40_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 184]; 32] {
	let mut x1 = [[0u8; 184]; 32];
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut x4: u32 = 0;
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 184]; 32] = [[0u8; 184]; 32];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 184));
	let t3 = b22_ai40_p(l, lid0, live, x0b, x0i);
	x2 = t3;
	let t4 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
	x3 = t4;
	x4 = 0u32;
	let mut t5 = live;
	loop {
		// Lanes part: each its own rounds.
		let t6 = iota(x0i);
		let t7 = ix_on(t5, t6);
		let t8 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t7, 40);
		let t9: u64 = 24u64;
		let t10 = splat((t9) as u32);
		let t11 = add_r(lo(t8), t10);
		let t12 = clt_r(t11, lo(t8));
		let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t8[(r + 8)], Z, t12[r]));
		let t14 = cat_w(lo(t11), t13);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16: [uint32x4_t; 8] = hi(t14);
		let t17 = addrs(t15, t16, t5);
		let mut t18 = [Z; 8];
		t18 = ldj_u32(|j| (t17[j] as *const u8) as *const u8);
		let t19 = splat(x4);
		let t20 = clt_r(t19, t18);
		t5 = and_r(t5, t20);
		if !(any(&t5)) { break; }
		let t21 = ix_on(t5, t6);
		let t22 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t21, 40);
		let t23 = ix_on(t5, t1);
		let t24 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t23, 184);
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t27 = cat_w(lo(t25), lo(t26));
		let t28: u64 = ((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64);
		let t29 = splat((t28) as u32);
		let t30 = splat(((t28) >> 32) as u32);
		let t31 = add_r(t29, lo(t27));
		let t32 = clt_r(t31, t29);
		let t33 = adc_r(t30, hi(t27), t32);
		let t34 = cat_w(lo(t31), t33);
		let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t24[r]));
		let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t24[r]));
		let t37 = cat_w(t35, t36);
		let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t34[r], t37[r]));
		let t39 = clt_r(t38, lo(t34));
		let t40 = adc_r(hi(t34), hi(t37), t39);
		let t41 = cat_w(lo(t38), t40);
		let t42 = b23_lsl_p(l, lid0, t5, t22, x4, t41);
		x5 = t42;
		let t43 = ceq_r(x5, x2);
		x6 = t43;
		x7 = 0u32;
		let mut t44 = t5;
		loop {
			// Lanes part: each its own rounds.
			let t45 = splat(x7);
			let t46 = clt_r(t45, x5);
			let t47 = and_r(t46, x6);
			t44 = and_r(t44, t47);
			if !(any(&t44)) { break; }
			let t48 = ix_on(t44, t1);
			let t49 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t48, 184);
			let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t52 = cat_w(lo(t50), lo(t51));
			let t53: u64 = ((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64);
			let t54 = splat((t53) as u32);
			let t55 = splat(((t53) >> 32) as u32);
			let t56 = add_r(t54, lo(t52));
			let t57 = clt_r(t56, t54);
			let t58 = adc_r(t55, hi(t52), t57);
			let t59 = cat_w(lo(t56), t58);
			let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t49[r]));
			let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t49[r]));
			let t62 = cat_w(t60, t61);
			let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t59[r], t62[r]));
			let t64 = clt_r(t63, lo(t59));
			let t65 = adc_r(hi(t59), hi(t62), t64);
			let t66 = cat_w(lo(t63), t65);
			let t67: u64 = (((x7) as u64)).wrapping_mul(4u64);
			let t68 = splat((t67) as u32);
			let t69 = splat(((t67) >> 32) as u32);
			let t70 = add_r(lo(t66), t68);
			let t71 = clt_r(t70, lo(t66));
			let t72 = adc_r(hi(t66), t69, t71);
			let t73 = cat_w(lo(t70), t72);
			let t74: [uint32x4_t; 8] = lo(t73);
			let t75: [uint32x4_t; 8] = hi(t73);
			let t76 = addrs(t74, t75, t44);
			let mut t77 = [Z; 8];
			t77 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
			let t78 = splat(x7);
			let t79 = ceq_r(t77, t78);
			x6 = bsl_r(t44, t79, x6);
			let t80 = and_r(t44, live);
			let t81 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		let t82 = orr_r(x3, x6);
		x3 = bsl_r(t5, t82, x3);
		let t83 = ix_on(t5, t1);
		let t84 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t83, 184);
		let t85 = t84;
		let t86 = splat(1u32);
		let t87 = add_r(t84, t86);
		let t88 = words8(t1);
		stj_u32(t5, t87, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t88[j] as usize * 184));
		let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t91 = cat_w(lo(t89), lo(t90));
		let t92: u64 = ((((x1.as_mut_ptr() as *const u8)).wrapping_add((4u64) as usize)) as usize as u64);
		let t93 = splat((t92) as u32);
		let t94 = splat(((t92) >> 32) as u32);
		let t95 = add_r(t93, lo(t91));
		let t96 = clt_r(t95, t93);
		let t97 = adc_r(t94, hi(t91), t96);
		let t98 = cat_w(lo(t95), t97);
		let t99: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t85[r]));
		let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t85[r]));
		let t101 = cat_w(t99, t100);
		let t102: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t98[r], t101[r]));
		let t103 = clt_r(t102, lo(t98));
		let t104 = adc_r(hi(t98), hi(t101), t103);
		let t105 = cat_w(lo(t102), t104);
		let t106 = words16(t105);
		let t107 = words8(x5);
		let t108 = words8(t5);
		for j in 0..32 { if t108[j] != 0 { ((((t106[32 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t107[j]); } }
		let t109 = and_r(t5, live);
		let t110 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t111 = splat(8u32);
	let t112 = cle_r(x2, t111);
	let t113 = mvn_r(x3);
	let t114 = and_r(t112, t113);
	let t115 = and_r(live, t114);
	if any(&t115) {
		x8 = 0u32;
		let mut t116 = t115;
		loop {
			// Lanes part: each its own rounds.
			let t117 = splat(x8);
			let t118 = clt_r(t117, x2);
			t116 = and_r(t116, t118);
			if !(any(&t116)) { break; }
			let t119 = ix_on(t116, t1);
			let t120 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t119, 184);
			let t121: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t122: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t123 = cat_w(lo(t121), lo(t122));
			let t124: u64 = ((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64);
			let t125 = splat((t124) as u32);
			let t126 = splat(((t124) >> 32) as u32);
			let t127 = add_r(t125, lo(t123));
			let t128 = clt_r(t127, t125);
			let t129 = adc_r(t126, hi(t123), t128);
			let t130 = cat_w(lo(t127), t129);
			let t131: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t120[r]));
			let t132: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t120[r]));
			let t133 = cat_w(t131, t132);
			let t134: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t130[r], t133[r]));
			let t135 = clt_r(t134, lo(t130));
			let t136 = adc_r(hi(t130), hi(t133), t135);
			let t137 = cat_w(lo(t134), t136);
			let t138: u64 = (((x8) as u64)).wrapping_mul(4u64);
			let t139 = splat((t138) as u32);
			let t140 = splat(((t138) >> 32) as u32);
			let t141 = add_r(lo(t137), t139);
			let t142 = clt_r(t141, lo(t137));
			let t143 = adc_r(hi(t137), t140, t142);
			let t144 = cat_w(lo(t141), t143);
			let t145 = words16(t144);
			let t146 = words8(t116);
			for j in 0..32 { if t146[j] != 0 { ((((t145[32 + j] as u64) << 32 | t145[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(x8); } }
			let t147 = and_r(t116, live);
			let t148 = x8;
			x8 = (x8).wrapping_add(1u32);
		}
		let t149 = ix_on(t115, t1);
		let t150 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t149, 184);
		let t151 = t150;
		let t152 = splat(1u32);
		let t153 = add_r(t150, t152);
		let t154 = words8(t1);
		stj_u32(t115, t153, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t154[j] as usize * 184));
		let t155: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t156: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t157 = cat_w(lo(t155), lo(t156));
		let t158: u64 = ((((x1.as_mut_ptr() as *const u8)).wrapping_add((4u64) as usize)) as usize as u64);
		let t159 = splat((t158) as u32);
		let t160 = splat(((t158) >> 32) as u32);
		let t161 = add_r(t159, lo(t157));
		let t162 = clt_r(t161, t159);
		let t163 = adc_r(t160, hi(t157), t162);
		let t164 = cat_w(lo(t161), t163);
		let t165: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t151[r]));
		let t166: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t151[r]));
		let t167 = cat_w(t165, t166);
		let t168: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t164[r], t167[r]));
		let t169 = clt_r(t168, lo(t164));
		let t170 = adc_r(hi(t164), hi(t167), t169);
		let t171 = cat_w(lo(t168), t170);
		let t172 = words16(t171);
		let t173 = words8(x2);
		let t174 = words8(t115);
		for j in 0..32 { if t174[j] != 0 { ((((t172[32 + j] as u64) << 32 | t172[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t173[j]); } }
	}
	for j in 0..32 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `n_add`.
#[inline(always)]
unsafe fn b8_ai64_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3: u64 = 4u64;
	let t4 = splat((t3) as u32);
	let t5 = add_r(lo(t2), t4);
	let t6 = clt_r(t5, lo(t2));
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t2[(r + 8)], Z, t6[r]));
	let t8 = cat_w(lo(t5), t7);
	let t9: [uint32x4_t; 8] = lo(t8);
	let t10: [uint32x4_t; 8] = hi(t8);
	let t11 = addrs(t9, t10, live);
	let mut t12 = [Z; 8];
	t12 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
	res = t12;
	return res;
}

/// `n_out`.
#[inline(always)]
unsafe fn b9_ai64_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3: u64 = 0u64;
	let t4 = splat((t3) as u32);
	let t5 = add_r(lo(t2), t4);
	let t6 = clt_r(t5, lo(t2));
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t2[(r + 8)], Z, t6[r]));
	let t8 = cat_w(lo(t5), t7);
	let t9: [uint32x4_t; 8] = lo(t8);
	let t10: [uint32x4_t; 8] = hi(t8);
	let t11 = addrs(t9, t10, live);
	let mut t12 = [Z; 8];
	t12 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
	res = t12;
	return res;
}

/// `phase_kill`.
#[inline(always)]
unsafe fn b10_ai40ai64l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x2);
	let t7 = add_r(t4, t6);
	let t8 = add_r(lo(t2), t7);
	let t9 = clt_r(t8, lo(t2));
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t2[(r + 8)], Z, t9[r]));
	let t11 = cat_w(lo(t8), t10);
	let t12: [uint32x4_t; 8] = lo(t11);
	let t13: [uint32x4_t; 8] = hi(t11);
	let t14 = addrs(t12, t13, live);
	let mut t15 = [Z; 8];
	t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	x3 = t15;
	let t16 = iota(x0i);
	let t17 = ix_on(live, t16);
	let t18 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t17, 40);
	let t19 = b24_ai40ll_p(l, lid0, live, x0b, x0i, t18, x3);
	x4 = t19;
	let t20 = ix_on(live, t0);
	let t21 = ld_u64(x1b as *const u8, t20, 64);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32((x1b).wrapping_add((40u64) as usize) as *const u8, t22, 64);
	let t24 = mul_r(t5, x2);
	let t25 = add_r(t23, t24);
	let t26 = add_r(lo(t21), t25);
	let t27 = clt_r(t26, lo(t21));
	let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t21[(r + 8)], Z, t27[r]));
	let t29 = cat_w(lo(t26), t28);
	let t30: [uint32x4_t; 8] = lo(t29);
	let t31: [uint32x4_t; 8] = hi(t29);
	let t32 = addrs(t30, t31, live);
	let mut t33 = [Z; 8];
	t33 = ldj_u32(|j| (t32[j] as *const u8) as *const u8);
	let t34 = splat(1u32);
	let t35 = cne_r(t33, t34);
	x5 = t35;
	let t36 = splat(4294967295u32);
	let t37 = ceq_r(x4, t36);
	let t38 = and_r(x5, t37);
	let t39 = and_r(live, t38);
	if any(&t39) {
		b25_ai64s_p(l, lid0, t39, x1b, x1i, 2u32);
	}
	let t40 = mvn_r(x5);
	let t41 = cne_r(x4, t36);
	let t42 = and_r(t40, t41);
	let t43 = and_r(live, t42);
	if any(&t43) {
		b25_ai64s_p(l, lid0, t43, x1b, x1i, 3u32);
	}
	let mut t44 = [Z; 8];
	let t45 = and_r(live, x5);
	let t46 = bic_r(live, x5);
	{
		t44 = bsl_r(t45, x4, t44);
	}
	{
		t44 = bsl_r(t46, t36, t44);
	}
	let t47 = ix_on(live, t0);
	let t48 = ld_u64(x1b as *const u8, t47, 64);
	let t49 = ix_on(live, t0);
	let t50 = ld_u32((x1b).wrapping_add((44u64) as usize) as *const u8, t49, 64);
	let t51 = mul_r(t5, x2);
	let t52 = add_r(t50, t51);
	let t53 = add_r(lo(t48), t52);
	let t54 = clt_r(t53, lo(t48));
	let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t48[(r + 8)], Z, t54[r]));
	let t56 = cat_w(lo(t53), t55);
	let t57 = words16(t56);
	let t58 = words8(t44);
	let t59 = words8(live);
	for j in 0..32 { if t59[j] != 0 { ((((t57[32 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t58[j]); } }
}

/// `phase_pstarts`.
#[inline]
unsafe fn b11_ai40ai64l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = [Z; 8];
	let t1 = ceq_r(x2, t0);
	let t2 = bic_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = b26_ai40ai64l_p(l, lid0, t2, x0b, x0i, x1b, x1i, x2);
		let t5 = splat(1u32);
		let t6 = sub_r(x2, t5);
		let t7 = b26_ai40ai64l_p(l, lid0, t2, x0b, x0i, x1b, x1i, t6);
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t4[r], t4[(r + 8)], t7[r], t7[(r + 8)]));
		let t9 = mvn_r(t8);
		t3 = bsl_r(t2, t9, t3);
	}
	let mut t10 = [Z; 8];
	let t11 = and_r(live, t3);
	let t12 = bic_r(live, t3);
	{
		let t13 = splat(1u32);
		t10 = bsl_r(t11, t13, t10);
	}
	{
		t10 = bsl_r(t12, t0, t10);
	}
	let t14 = iota(x1i);
	let t15 = ix_on(live, t14);
	let t16 = ld_u64(x1b as *const u8, t15, 64);
	let t17 = ix_on(live, t14);
	let t18 = ld_u32((x1b).wrapping_add((52u64) as usize) as *const u8, t17, 64);
	let t19 = splat(4u32);
	let t20 = mul_r(t19, x2);
	let t21 = add_r(t18, t20);
	let t22 = add_r(lo(t16), t21);
	let t23 = clt_r(t22, lo(t16));
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t16[(r + 8)], Z, t23[r]));
	let t25 = cat_w(lo(t22), t24);
	let t26 = words16(t25);
	let t27 = words8(t10);
	let t28 = words8(live);
	for j in 0..32 { if t28[j] != 0 { ((((t26[32 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t27[j]); } }
}

/// `phase_ixhash`.
#[inline(always)]
unsafe fn b12_lai40ai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8]) {
	let mut x4 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: [uint32x4_t; 8] = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	x4 = t4;
	let t5 = b27_lai200l_p(l, lid0, live, x0, x2b, x2i, x4);
	let mut t6 = [Z; 16];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	{
		let t9 = splat64(0u64);
		t6 = bsl_w(t7, t9, t6);
	}
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u32((x2b).wrapping_add((184u64) as usize) as *const u8, t10, 200);
		let t12 = ix_on(t8, t0);
		let t13 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t12, 200);
		let mut t14x = [0u32; 32];
		let mut t14y = [0u32; 32];
		for r in 0..8 { vst1q_u32(t14x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t14y.as_mut_ptr().add(4 * r), t13[r]); }
		for j in 0..32 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
		let t15: [uint32x4_t; 8] = [vld1q_u32(t14x.as_ptr().add(0)), vld1q_u32(t14x.as_ptr().add(4)), vld1q_u32(t14x.as_ptr().add(8)), vld1q_u32(t14x.as_ptr().add(12)), vld1q_u32(t14x.as_ptr().add(16)), vld1q_u32(t14x.as_ptr().add(20)), vld1q_u32(t14x.as_ptr().add(24)), vld1q_u32(t14x.as_ptr().add(28))];
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t18 = cat_w(lo(t16), lo(t17));
		let t19: u64 = (((x2b).wrapping_add((24u64) as usize)) as usize as u64);
		let t20 = splat((t19) as u32);
		let t21 = splat(((t19) >> 32) as u32);
		let t22 = add_r(t20, lo(t18));
		let t23 = clt_r(t22, t20);
		let t24 = adc_r(t21, hi(t18), t23);
		let t25 = cat_w(lo(t22), t24);
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r]));
		let t28 = cat_w(t26, t27);
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t25[r], t28[r]));
		let t30 = clt_r(t29, lo(t25));
		let t31 = adc_r(hi(t25), hi(t28), t30);
		let t32 = cat_w(lo(t29), t31);
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t35 = cat_w(lo(t33), lo(t34));
		let t36: u64 = (((x2b).wrapping_add((4u64) as usize)) as usize as u64);
		let t37 = splat((t36) as u32);
		let t38 = splat(((t36) >> 32) as u32);
		let t39 = add_r(t37, lo(t35));
		let t40 = clt_r(t39, t37);
		let t41 = adc_r(t38, hi(t35), t40);
		let t42 = cat_w(lo(t39), t41);
		let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t45 = cat_w(t43, t44);
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t42[r], t45[r]));
		let t47 = clt_r(t46, lo(t42));
		let t48 = adc_r(hi(t42), hi(t45), t47);
		let t49 = cat_w(lo(t46), t48);
		let t50: [uint32x4_t; 8] = lo(t49);
		let t51: [uint32x4_t; 8] = hi(t49);
		let t52 = addrs(t50, t51, t8);
		let mut t53 = [Z; 8];
		t53 = ldj_u32(|j| (t52[j] as *const u8) as *const u8);
		let t54: [uint32x4_t; 16];
		let t55 = bits(&t8);
		if t55.count_ones() <= 2 {
			let t56 = words16(x0);
			let t57 = words8(t11);
			let t58 = words8(t15);
			let t59 = words16(t32);
			let t60 = words8(t53);
			let mut t61 = [0u32; 64];
			let mut t62 = t55;
			while t62 != 0 {
				let j = t62.trailing_zeros() as usize;
				t62 &= t62 - 1;
				let t63 = b28_sssss_f(l, lid0, (((t56[32 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8), t57[j], t58[j], ((((t59[32 + j] as u64) << 32 | t59[j] as u64)) as u64 as usize as *const u8), t60[j]);
				t61[j] = vgetq_lane_u32::<0>(t63[0]);
				t61[32 + j] = vgetq_lane_u32::<0>(t63[8]);
			}
			t54 = regs16(t61);
		} else {
			let t64 = b28_lllll_p(l, lid0, t8, x0, t11, t15, t32, t53);
			t54 = t64;
		}
		t6 = bsl_w(t8, t54, t6);
	}
	let t65 = iota(x1i);
	let t66 = ix_on(live, t65);
	let t67 = ld_u64(x1b as *const u8, t66, 40);
	let t68 = ix_on(live, t65);
	let t69 = ld_u32((x1b).wrapping_add((20u64) as usize) as *const u8, t68, 40);
	let t70 = splat(8u32);
	let t71 = mul_r(t70, x3);
	let t72 = add_r(t69, t71);
	let t73 = add_r(lo(t67), t72);
	let t74 = clt_r(t73, lo(t67));
	let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t67[(r + 8)], Z, t74[r]));
	let t76 = cat_w(lo(t73), t75);
	let t77 = words16(t76);
	let t78 = words16(t6);
	let t79 = words8(live);
	for j in 0..32 { if t79[j] != 0 { ((((t77[32 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t78[32 + j] as u64) << 32 | t78[j] as u64)); } }
}

/// `ix_of`.
#[inline(always)]
unsafe fn b13_ai40l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [[u8; 200]; 32] {
	let mut x2_0 = [Z; 8];
	let mut x2_4 = [Z; 8];
	let mut x2_8 = [Z; 8];
	let mut x2_12 = [Z; 8];
	let mut x2_16 = [Z; 8];
	let mut x2_20 = [Z; 8];
	let mut x2_24 = [Z; 8];
	let mut x2_28 = [Z; 8];
	let mut x2_32 = [Z; 8];
	let mut x2_36 = [Z; 8];
	let mut x2_40 = [Z; 8];
	let mut x2_44 = [Z; 8];
	let mut x2_48 = [Z; 8];
	let mut x2_52 = [Z; 8];
	let mut x2_56 = [Z; 8];
	let mut x2_60 = [Z; 8];
	let mut x2_64 = [Z; 8];
	let mut x2_68 = [Z; 8];
	let mut x2_72 = [Z; 8];
	let mut x2_76 = [Z; 8];
	let mut x2_80 = [Z; 8];
	let mut x2_84 = [Z; 8];
	let mut x2_88 = [Z; 8];
	let mut x2_92 = [Z; 8];
	let mut x2_96 = [Z; 8];
	let mut x2_100 = [Z; 8];
	let mut x2_104 = [Z; 8];
	let mut x2_108 = [Z; 8];
	let mut x2_112 = [Z; 8];
	let mut x2_116 = [Z; 8];
	let mut x2_120 = [Z; 8];
	let mut x2_124 = [Z; 8];
	let mut x2_128 = [Z; 8];
	let mut x2_132 = [Z; 8];
	let mut x2_136 = [Z; 8];
	let mut x2_140 = [Z; 8];
	let mut x2_144 = [Z; 8];
	let mut x2_148 = [Z; 8];
	let mut x2_152 = [Z; 8];
	let mut x2_156 = [Z; 8];
	let mut x2_160 = [Z; 8];
	let mut x2_164 = [Z; 8];
	let mut x2_168 = [Z; 8];
	let mut x2_172 = [Z; 8];
	let mut x2_176 = [Z; 8];
	let mut x2_180 = [Z; 8];
	let mut x2_184 = [Z; 8];
	let mut x2_188 = [Z; 8];
	let mut x2_192 = [Z; 8];
	let mut x2_196 = [Z; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 32] = [[0u8; 200]; 32];
	if !any(&live) { return res; }
	let t0 = b7_ai40_p(l, lid0, live, x0b, x0i);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	let t3 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 184);
	x2_0 = t3;
	let t4 = ix_on(live, t1);
	let t5 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t4, 184);
	x2_4 = t5;
	let t6 = ix_on(live, t1);
	let t7 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t6, 184);
	x2_8 = t7;
	let t8 = ix_on(live, t1);
	let t9 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t8, 184);
	x2_12 = t9;
	let t10 = ix_on(live, t1);
	let t11 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(16) as *const u8, t10, 184);
	x2_16 = t11;
	let t12 = ix_on(live, t1);
	let t13 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(20) as *const u8, t12, 184);
	x2_20 = t13;
	let t14 = ix_on(live, t1);
	let t15 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(24) as *const u8, t14, 184);
	x2_24 = t15;
	let t16 = ix_on(live, t1);
	let t17 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(28) as *const u8, t16, 184);
	x2_28 = t17;
	let t18 = ix_on(live, t1);
	let t19 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(32) as *const u8, t18, 184);
	x2_32 = t19;
	let t20 = ix_on(live, t1);
	let t21 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t20, 184);
	x2_36 = t21;
	let t22 = ix_on(live, t1);
	let t23 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(40) as *const u8, t22, 184);
	x2_40 = t23;
	let t24 = ix_on(live, t1);
	let t25 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(44) as *const u8, t24, 184);
	x2_44 = t25;
	let t26 = ix_on(live, t1);
	let t27 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(48) as *const u8, t26, 184);
	x2_48 = t27;
	let t28 = ix_on(live, t1);
	let t29 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(52) as *const u8, t28, 184);
	x2_52 = t29;
	let t30 = ix_on(live, t1);
	let t31 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(56) as *const u8, t30, 184);
	x2_56 = t31;
	let t32 = ix_on(live, t1);
	let t33 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(60) as *const u8, t32, 184);
	x2_60 = t33;
	let t34 = ix_on(live, t1);
	let t35 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(64) as *const u8, t34, 184);
	x2_64 = t35;
	let t36 = ix_on(live, t1);
	let t37 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(68) as *const u8, t36, 184);
	x2_68 = t37;
	let t38 = ix_on(live, t1);
	let t39 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(72) as *const u8, t38, 184);
	x2_72 = t39;
	let t40 = ix_on(live, t1);
	let t41 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(76) as *const u8, t40, 184);
	x2_76 = t41;
	let t42 = ix_on(live, t1);
	let t43 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(80) as *const u8, t42, 184);
	x2_80 = t43;
	let t44 = ix_on(live, t1);
	let t45 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(84) as *const u8, t44, 184);
	x2_84 = t45;
	let t46 = ix_on(live, t1);
	let t47 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(88) as *const u8, t46, 184);
	x2_88 = t47;
	let t48 = ix_on(live, t1);
	let t49 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t48, 184);
	x2_92 = t49;
	let t50 = ix_on(live, t1);
	let t51 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(96) as *const u8, t50, 184);
	x2_96 = t51;
	let t52 = ix_on(live, t1);
	let t53 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(100) as *const u8, t52, 184);
	x2_100 = t53;
	let t54 = ix_on(live, t1);
	let t55 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(104) as *const u8, t54, 184);
	x2_104 = t55;
	let t56 = ix_on(live, t1);
	let t57 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(108) as *const u8, t56, 184);
	x2_108 = t57;
	let t58 = ix_on(live, t1);
	let t59 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t58, 184);
	x2_112 = t59;
	let t60 = ix_on(live, t1);
	let t61 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(116) as *const u8, t60, 184);
	x2_116 = t61;
	let t62 = ix_on(live, t1);
	let t63 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t62, 184);
	x2_120 = t63;
	let t64 = ix_on(live, t1);
	let t65 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(124) as *const u8, t64, 184);
	x2_124 = t65;
	let t66 = ix_on(live, t1);
	let t67 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(128) as *const u8, t66, 184);
	x2_128 = t67;
	let t68 = ix_on(live, t1);
	let t69 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(132) as *const u8, t68, 184);
	x2_132 = t69;
	let t70 = ix_on(live, t1);
	let t71 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(136) as *const u8, t70, 184);
	x2_136 = t71;
	let t72 = ix_on(live, t1);
	let t73 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(140) as *const u8, t72, 184);
	x2_140 = t73;
	let t74 = ix_on(live, t1);
	let t75 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(144) as *const u8, t74, 184);
	x2_144 = t75;
	let t76 = ix_on(live, t1);
	let t77 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(148) as *const u8, t76, 184);
	x2_148 = t77;
	let t78 = ix_on(live, t1);
	let t79 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(152) as *const u8, t78, 184);
	x2_152 = t79;
	let t80 = ix_on(live, t1);
	let t81 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(156) as *const u8, t80, 184);
	x2_156 = t81;
	let t82 = ix_on(live, t1);
	let t83 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(160) as *const u8, t82, 184);
	x2_160 = t83;
	let t84 = ix_on(live, t1);
	let t85 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(164) as *const u8, t84, 184);
	x2_164 = t85;
	let t86 = ix_on(live, t1);
	let t87 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(168) as *const u8, t86, 184);
	x2_168 = t87;
	let t88 = ix_on(live, t1);
	let t89 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(172) as *const u8, t88, 184);
	x2_172 = t89;
	let t90 = ix_on(live, t1);
	let t91 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(176) as *const u8, t90, 184);
	x2_176 = t91;
	let t92 = ix_on(live, t1);
	let t93 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(180) as *const u8, t92, 184);
	x2_180 = t93;
	let t94 = b29_l_p(l, lid0, live, x1);
	x2_184 = t94;
	let t95 = b30_ll_p(l, lid0, live, x1, x2_184);
	x2_188 = t95;
	let t96 = splat(8u32);
	let t97 = add_r(x2_184, t96);
	let t98 = add_r(lo(x1), t97);
	let t99 = clt_r(t98, lo(x1));
	let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x1[(r + 8)], Z, t99[r]));
	let t101 = cat_w(lo(t98), t100);
	let t102: [uint32x4_t; 8] = lo(t101);
	let t103: [uint32x4_t; 8] = hi(t101);
	let t104 = addrs(t102, t103, live);
	let mut t105 = [Z; 8];
	t105 = ldj_u32(|j| (t104[j] as *const u8) as *const u8);
	x2_192 = t105;
	let t106 = splat(1u32);
	x2_196 = t106;
	let mut t107 = live;
	loop {
		// Lanes part: each its own rounds.
		let t108 = clt_r(x2_196, x2_188);
		t107 = and_r(t107, t108);
		if !(any(&t107)) { break; }
		let t109 = splat(2u32);
		let t110 = mul_r(x2_196, t109);
		x2_196 = bsl_r(t107, t110, x2_196);
	}
	let mut t111 = [[0u8; 200]; 32];
	let t112 = words8(x2_0);
	let t113 = words8(x2_4);
	let t114 = words8(x2_8);
	let t115 = words8(x2_12);
	let t116 = words8(x2_16);
	let t117 = words8(x2_20);
	let t118 = words8(x2_24);
	let t119 = words8(x2_28);
	let t120 = words8(x2_32);
	let t121 = words8(x2_36);
	let t122 = words8(x2_40);
	let t123 = words8(x2_44);
	let t124 = words8(x2_48);
	let t125 = words8(x2_52);
	let t126 = words8(x2_56);
	let t127 = words8(x2_60);
	let t128 = words8(x2_64);
	let t129 = words8(x2_68);
	let t130 = words8(x2_72);
	let t131 = words8(x2_76);
	let t132 = words8(x2_80);
	let t133 = words8(x2_84);
	let t134 = words8(x2_88);
	let t135 = words8(x2_92);
	let t136 = words8(x2_96);
	let t137 = words8(x2_100);
	let t138 = words8(x2_104);
	let t139 = words8(x2_108);
	let t140 = words8(x2_112);
	let t141 = words8(x2_116);
	let t142 = words8(x2_120);
	let t143 = words8(x2_124);
	let t144 = words8(x2_128);
	let t145 = words8(x2_132);
	let t146 = words8(x2_136);
	let t147 = words8(x2_140);
	let t148 = words8(x2_144);
	let t149 = words8(x2_148);
	let t150 = words8(x2_152);
	let t151 = words8(x2_156);
	let t152 = words8(x2_160);
	let t153 = words8(x2_164);
	let t154 = words8(x2_168);
	let t155 = words8(x2_172);
	let t156 = words8(x2_176);
	let t157 = words8(x2_180);
	let t158 = words8(x2_184);
	let t159 = words8(x2_188);
	let t160 = words8(x2_192);
	let t161 = words8(x2_196);
	for j in 0..32 { (t111[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t112[j]); (t111[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t113[j]); (t111[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t114[j]); (t111[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t115[j]); (t111[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t116[j]); (t111[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t117[j]); (t111[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t118[j]); (t111[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t119[j]); (t111[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t120[j]); (t111[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t121[j]); (t111[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t122[j]); (t111[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t123[j]); (t111[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t124[j]); (t111[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t125[j]); (t111[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t126[j]); (t111[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t127[j]); (t111[j].as_mut_ptr().add(64) as *mut u32).write_unaligned(t128[j]); (t111[j].as_mut_ptr().add(68) as *mut u32).write_unaligned(t129[j]); (t111[j].as_mut_ptr().add(72) as *mut u32).write_unaligned(t130[j]); (t111[j].as_mut_ptr().add(76) as *mut u32).write_unaligned(t131[j]); (t111[j].as_mut_ptr().add(80) as *mut u32).write_unaligned(t132[j]); (t111[j].as_mut_ptr().add(84) as *mut u32).write_unaligned(t133[j]); (t111[j].as_mut_ptr().add(88) as *mut u32).write_unaligned(t134[j]); (t111[j].as_mut_ptr().add(92) as *mut u32).write_unaligned(t135[j]); (t111[j].as_mut_ptr().add(96) as *mut u32).write_unaligned(t136[j]); (t111[j].as_mut_ptr().add(100) as *mut u32).write_unaligned(t137[j]); (t111[j].as_mut_ptr().add(104) as *mut u32).write_unaligned(t138[j]); (t111[j].as_mut_ptr().add(108) as *mut u32).write_unaligned(t139[j]); (t111[j].as_mut_ptr().add(112) as *mut u32).write_unaligned(t140[j]); (t111[j].as_mut_ptr().add(116) as *mut u32).write_unaligned(t141[j]); (t111[j].as_mut_ptr().add(120) as *mut u32).write_unaligned(t142[j]); (t111[j].as_mut_ptr().add(124) as *mut u32).write_unaligned(t143[j]); (t111[j].as_mut_ptr().add(128) as *mut u32).write_unaligned(t144[j]); (t111[j].as_mut_ptr().add(132) as *mut u32).write_unaligned(t145[j]); (t111[j].as_mut_ptr().add(136) as *mut u32).write_unaligned(t146[j]); (t111[j].as_mut_ptr().add(140) as *mut u32).write_unaligned(t147[j]); (t111[j].as_mut_ptr().add(144) as *mut u32).write_unaligned(t148[j]); (t111[j].as_mut_ptr().add(148) as *mut u32).write_unaligned(t149[j]); (t111[j].as_mut_ptr().add(152) as *mut u32).write_unaligned(t150[j]); (t111[j].as_mut_ptr().add(156) as *mut u32).write_unaligned(t151[j]); (t111[j].as_mut_ptr().add(160) as *mut u32).write_unaligned(t152[j]); (t111[j].as_mut_ptr().add(164) as *mut u32).write_unaligned(t153[j]); (t111[j].as_mut_ptr().add(168) as *mut u32).write_unaligned(t154[j]); (t111[j].as_mut_ptr().add(172) as *mut u32).write_unaligned(t155[j]); (t111[j].as_mut_ptr().add(176) as *mut u32).write_unaligned(t156[j]); (t111[j].as_mut_ptr().add(180) as *mut u32).write_unaligned(t157[j]); (t111[j].as_mut_ptr().add(184) as *mut u32).write_unaligned(t158[j]); (t111[j].as_mut_ptr().add(188) as *mut u32).write_unaligned(t159[j]); (t111[j].as_mut_ptr().add(192) as *mut u32).write_unaligned(t160[j]); (t111[j].as_mut_ptr().add(196) as *mut u32).write_unaligned(t161[j]); }
	for j in 0..32 { { res[j] = (((t111.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `delta_wide`.
#[inline(always)]
unsafe fn b14_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: *const u8) -> [uint32x4_t; 16] {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: u64 = ((((a0).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
	let t1 = splat((t0) as u32);
	let t2 = splat(((t0) >> 32) as u32);
	let t3 = add_r(lo(x0), t1);
	let t4 = clt_r(t3, lo(x0));
	let t5 = adc_r(hi(x0), t2, t4);
	let t6 = cat_w(lo(t3), t5);
	let t7: u64 = ((((a1).wrapping_mul(36u32)) as u64)).wrapping_mul(4u64);
	let t8 = splat((t7) as u32);
	let t9 = splat(((t7) >> 32) as u32);
	let t10 = add_r(lo(t6), t8);
	let t11 = clt_r(t10, lo(t6));
	let t12 = adc_r(hi(t6), t9, t11);
	let t13 = cat_w(lo(t10), t12);
	res = t13;
	return res;
}

/// `runs_len`.
#[inline(always)]
unsafe fn b15_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u64 = 336u64;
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
	x1 = t9;
	let t10: u64 = 332u64;
	let t11 = splat((t10) as u32);
	let t12 = add_r(lo(x0), t11);
	let t13 = clt_r(t12, lo(x0));
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t13[r]));
	let t15 = cat_w(lo(t12), t14);
	let t16: [uint32x4_t; 8] = lo(t15);
	let t17: [uint32x4_t; 8] = hi(t15);
	let t18 = addrs(t16, t17, live);
	let mut t19 = [Z; 8];
	t19 = ldj_u32(|j| (t18[j] as *const u8) as *const u8);
	x2 = t19;
	let t20 = clt_r(x1, x2);
	let mut t21 = [Z; 8];
	let t22 = and_r(live, t20);
	let t23 = bic_r(live, t20);
	{
		t21 = bsl_r(t22, x1, t21);
	}
	{
		t21 = bsl_r(t23, x2, t21);
	}
	res = t21;
	return res;
}

/// `layer_of`.
#[inline(always)]
unsafe fn b16_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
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
	let t0 = b5_r0l_p(l, lid0, live, arg0, x1);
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
	let t49 = b31_l_p(l, lid0, live, x3_0);
	x3_32 = t49;
	let t50 = b32_l_p(l, lid0, live, x3_0);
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
	let t108 = b33_r0_p(l, lid0, live, arg0);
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

/// `layer_kills_n`.
#[inline(always)]
unsafe fn b17_ai64_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 64);
	let t3 = b32_l_p(l, lid0, live, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t4, 64);
	let t6 = b31_l_p(l, lid0, live, t5);
	let t7 = sub_r(t3, t6);
	res = t7;
	return res;
}

/// `r64`.
#[inline(always)]
unsafe fn b18_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (((x0).wrapping_add(63u32)) & (!(63u32)));
	return res;
}

/// `r64`.
#[inline(always)]
unsafe fn b19_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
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
unsafe fn b20_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x2: u64 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 16];
	let mut x6 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x2 = (arg0 as *const u64).read_unaligned();
	x3 = arg0.wrapping_add(8u64 as usize);
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = splat64(x2);
	x5 = t1;
	let mut t2 = live;
	loop {
		let t3 = bits(&t2);
		if t3.count_ones() <= 2 {
			let mut t4 = t3;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = words8(x1);
				let mut x1_j: u32 = t5[j];
				let t6 = words16(x4);
				let mut x4_j: u64 = ((t6[32 + j] as u64) << 32 | t6[j] as u64);
				let t7 = words16(x5);
				let mut x5_j: u64 = ((t7[32 + j] as u64) << 32 | t7[j] as u64);
				let t8 = words16(x6);
				let mut x6_j: u64 = ((t8[32 + j] as u64) << 32 | t8[j] as u64);
				loop {
					if !(((x4_j) < (x5_j))) { break; }
					x6_j = ((x4_j).wrapping_add(x5_j)).checked_div(2u64).unwrap_or(0);
					if (((x3.wrapping_add((x6_j).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1_j)) {
						x4_j = (x6_j).wrapping_add(1u64);
					} else {
						x5_j = x6_j;
					}
				}
				let mut t9 = words16(x4);
				t9[j] = x4_j as u32;
				t9[32 + j] = (x4_j as u64 >> 32) as u32;
				x4 = regs16(t9);
				let mut t10 = words16(x5);
				t10[j] = x5_j as u32;
				t10[32 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs16(t10);
				let mut t11 = words16(x6);
				t11[j] = x6_j as u32;
				t11[32 + j] = (x6_j as u64 >> 32) as u32;
				x6 = regs16(t11);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x4[r], x4[(r + 8)], x5[r], x5[(r + 8)]));
		t2 = and_r(t2, t12);
		if !(any(&t2)) { break; }
		let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x4[r], x5[r]));
		let t14 = clt_r(t13, lo(x4));
		let t15 = adc_r(hi(x4), hi(x5), t14);
		let t16 = cat_w(lo(t13), t15);
		let t17: u64 = 2u64;
		let t18 = splat((t17) as u32);
		let (mut t19xl, mut t19xh, mut t19yl, mut t19yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t19xl.as_mut_ptr().add(0), t16[0]); vst1q_u32(t19xh.as_mut_ptr().add(0), t16[8]); vst1q_u32(t19yl.as_mut_ptr().add(0), t18[0]); vst1q_u32(t19yh.as_mut_ptr().add(0), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(4), t16[1]); vst1q_u32(t19xh.as_mut_ptr().add(4), t16[9]); vst1q_u32(t19yl.as_mut_ptr().add(4), t18[1]); vst1q_u32(t19yh.as_mut_ptr().add(4), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(8), t16[2]); vst1q_u32(t19xh.as_mut_ptr().add(8), t16[10]); vst1q_u32(t19yl.as_mut_ptr().add(8), t18[2]); vst1q_u32(t19yh.as_mut_ptr().add(8), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(12), t16[3]); vst1q_u32(t19xh.as_mut_ptr().add(12), t16[11]); vst1q_u32(t19yl.as_mut_ptr().add(12), t18[3]); vst1q_u32(t19yh.as_mut_ptr().add(12), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(16), t16[4]); vst1q_u32(t19xh.as_mut_ptr().add(16), t16[12]); vst1q_u32(t19yl.as_mut_ptr().add(16), t18[4]); vst1q_u32(t19yh.as_mut_ptr().add(16), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(20), t16[5]); vst1q_u32(t19xh.as_mut_ptr().add(20), t16[13]); vst1q_u32(t19yl.as_mut_ptr().add(20), t18[5]); vst1q_u32(t19yh.as_mut_ptr().add(20), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(24), t16[6]); vst1q_u32(t19xh.as_mut_ptr().add(24), t16[14]); vst1q_u32(t19yl.as_mut_ptr().add(24), t18[6]); vst1q_u32(t19yh.as_mut_ptr().add(24), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(28), t16[7]); vst1q_u32(t19xh.as_mut_ptr().add(28), t16[15]); vst1q_u32(t19yl.as_mut_ptr().add(28), t18[7]); vst1q_u32(t19yh.as_mut_ptr().add(28), Z);
		for j in 0..32 { let q = (((t19xh[j] as u64) << 32 | t19xl[j] as u64) as u64).checked_div(((t19yh[j] as u64) << 32 | t19yl[j] as u64) as u64).unwrap_or(0) as u64; t19xl[j] = q as u32; t19xh[j] = (q >> 32) as u32; }
		let t20: [uint32x4_t; 8] = [vld1q_u32(t19xl.as_ptr().add(0)), vld1q_u32(t19xl.as_ptr().add(4)), vld1q_u32(t19xl.as_ptr().add(8)), vld1q_u32(t19xl.as_ptr().add(12)), vld1q_u32(t19xl.as_ptr().add(16)), vld1q_u32(t19xl.as_ptr().add(20)), vld1q_u32(t19xl.as_ptr().add(24)), vld1q_u32(t19xl.as_ptr().add(28))];
		let t21: [uint32x4_t; 8] = [vld1q_u32(t19xh.as_ptr().add(0)), vld1q_u32(t19xh.as_ptr().add(4)), vld1q_u32(t19xh.as_ptr().add(8)), vld1q_u32(t19xh.as_ptr().add(12)), vld1q_u32(t19xh.as_ptr().add(16)), vld1q_u32(t19xh.as_ptr().add(20)), vld1q_u32(t19xh.as_ptr().add(24)), vld1q_u32(t19xh.as_ptr().add(28))];
		let t22 = cat_w(t20, t21);
		x6 = t22;
		let t23: u64 = 32u64;
		let t24 = splat((t23) as u32);
		let t25 = mulhi_r(lo(x6), t24);
		let t26 = mul_r(lo(x6), t24);
		let t27 = mla_r(t25, t24, hi(x6));
		let t28 = cat_w(t26, t27);
		let t29 = cat_w(t2, t2);
		let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t28[r], t29[r]));
		let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t28[(r + 8)], t29[(r + 8)]));
		let t32 = cat_w(t30, t31);
		let t33: u64 = ((x3) as usize as u64);
		let t34 = splat((t33) as u32);
		let t35 = splat(((t33) >> 32) as u32);
		let t36 = add_r(t34, lo(t32));
		let t37 = clt_r(t36, t34);
		let t38 = adc_r(t35, hi(t32), t37);
		let t39 = cat_w(lo(t36), t38);
		let t40: [uint32x4_t; 8] = lo(t39);
		let t41: [uint32x4_t; 8] = hi(t39);
		let t42 = addrs(t40, t41, t2);
		let mut t43 = [Z; 8];
		t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
		let t44 = clt_r(t43, x1);
		let t45 = and_r(t2, t44);
		{
			let t46: u64 = 1u64;
			let t47 = splat((t46) as u32);
			let t48 = add_r(lo(x6), t47);
			let t49 = clt_r(t48, lo(x6));
			let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x6[(r + 8)], Z, t49[r]));
			let t51 = cat_w(lo(t48), t50);
			x4 = bsl_w(t45, t51, x4);
		}
		let t52 = bic_r(t2, t44);
		{
			x5 = bsl_w(t52, x6, x5);
		}
	}
	let t53: u64 = x2;
	let t54 = splat((t53) as u32);
	let t55 = splat(((t53) >> 32) as u32);
	let t56 = lt64_r(lo(x4), hi(x4), t54, t55);
	let t57: u64 = 32u64;
	let t58 = splat((t57) as u32);
	let t59 = mulhi_r(lo(x4), t58);
	let t60 = mul_r(lo(x4), t58);
	let t61 = mla_r(t59, t58, hi(x4));
	let t62 = cat_w(t60, t61);
	let t63 = cat_w(live, live);
	let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t62[r], t63[r]));
	let t65: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t62[(r + 8)], t63[(r + 8)]));
	let t66 = cat_w(t64, t65);
	let t67: u64 = ((x3) as usize as u64);
	let t68 = splat((t67) as u32);
	let t69 = splat(((t67) >> 32) as u32);
	let t70 = add_r(t68, lo(t66));
	let t71 = clt_r(t70, t68);
	let t72 = adc_r(t69, hi(t66), t71);
	let t73 = cat_w(lo(t70), t72);
	let t74: [uint32x4_t; 8] = lo(t73);
	let t75: [uint32x4_t; 8] = hi(t73);
	let t76 = addrs(t74, t75, live);
	let mut t77 = [Z; 8];
	t77 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
	let t78 = ceq_r(t77, x1);
	let t79 = and_r(t56, t78);
	let mut t80 = [Z; 16];
	let t81 = and_r(live, t79);
	let t82 = bic_r(live, t79);
	{
		let t83: u64 = 32u64;
		let t84 = splat((t83) as u32);
		let t85 = mulhi_r(lo(x4), t84);
		let t86 = mul_r(lo(x4), t84);
		let t87 = mla_r(t85, t84, hi(x4));
		let t88 = cat_w(t86, t87);
		let t89 = cat_w(t81, t81);
		let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t88[r], t89[r]));
		let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t88[(r + 8)], t89[(r + 8)]));
		let t92 = cat_w(t90, t91);
		let t93: u64 = ((x3) as usize as u64);
		let t94 = splat((t93) as u32);
		let t95 = splat(((t93) >> 32) as u32);
		let t96 = add_r(t94, lo(t92));
		let t97 = clt_r(t96, t94);
		let t98 = adc_r(t95, hi(t92), t97);
		let t99 = cat_w(lo(t96), t98);
		t80 = bsl_w(t81, t99, t80);
	}
	{
		t80 = bsl_w(t82, t0, t80);
	}
	res = t80;
	return res;
}

/// `stat_max`.
#[inline(always)]
unsafe fn b21_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-10)));
	let t1 = splat(1u32);
	let t2 = add_r(t0, t1);
	let t3 = splat(24u32);
	let t4 = mul_r(t3, t2);
	res = t4;
	return res;
}

/// `src_arity`.
#[inline(always)]
unsafe fn b22_ai40_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 40);
	let t3: u64 = 0u64;
	let t4 = splat((t3) as u32);
	let t5 = add_r(lo(t2), t4);
	let t6 = clt_r(t5, lo(t2));
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t2[(r + 8)], Z, t6[r]));
	let t8 = cat_w(lo(t5), t7);
	let t9: [uint32x4_t; 8] = lo(t8);
	let t10: [uint32x4_t; 8] = hi(t8);
	let t11 = addrs(t9, t10, live);
	let mut t12 = [Z; 8];
	t12 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
	res = t12;
	return res;
}

/// `shape_ix_key`.
#[inline(always)]
unsafe fn b23_lsl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut x4 = [Z; 8];
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = (64u32).wrapping_add((x1).wrapping_mul(16u32));
	let t0: u64 = (((x3).wrapping_add(4u32)) as u64);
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
	x4 = t10;
	x5 = 0u32;
	let mut t11 = live;
	loop {
		// Lanes part: each its own rounds.
		let t12 = splat(x5);
		let t13 = clt_r(t12, x4);
		t11 = and_r(t11, t13);
		if !(any(&t11)) { break; }
		let t14: u64 = ((((x3).wrapping_add(8u32)).wrapping_add(x5)) as u64);
		let t15 = splat((t14) as u32);
		let t16 = splat(((t14) >> 32) as u32);
		let t17 = add_r(lo(x0), t15);
		let t18 = clt_r(t17, lo(x0));
		let t19 = adc_r(hi(x0), t16, t18);
		let t20 = cat_w(lo(t17), t19);
		let t21: [uint32x4_t; 8] = lo(t20);
		let t22: [uint32x4_t; 8] = hi(t20);
		let t23 = addrs(t21, t22, t11);
		let mut t24 = [Z; 8];
		t24 = ldj_u8(|j| (t23[j] as *const u8) as *const u8);
		let t25: u64 = (((x5) as u64)).wrapping_mul(4u64);
		let t26 = splat((t25) as u32);
		let t27 = splat(((t25) >> 32) as u32);
		let t28 = add_r(lo(x2), t26);
		let t29 = clt_r(t28, lo(x2));
		let t30 = adc_r(hi(x2), t27, t29);
		let t31 = cat_w(lo(t28), t30);
		let t32 = words16(t31);
		let t33 = words8(t24);
		let t34 = words8(t11);
		for j in 0..32 { if t34[j] != 0 { ((((t32[32 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t33[j]); } }
		let t35 = and_r(t11, live);
		let t36 = x5;
		x5 = (x5).wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `live_row`.
#[inline(always)]
unsafe fn b24_ai40ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut x4: u32 = 0;
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 40);
		let t6 = b34_ll_p(l, lid0, t0, t5, x3);
		let t7 = b35_ai40ai64l_p(l, lid0, t0, x0b, x0i, (t6.as_ptr() as *const u8), 0u32, x2);
		x5 = t7;
		let t8 = cne_r(x5, t1);
		let t9 = and_r(t0, t8);
		let mut t10: [uint32x4_t; 8] = t8;
		if any(&t9) {
			let t11 = ix_on(t9, t3);
			let t12 = ld_u64(x0b as *const u8, t11, 40);
			let t13 = b36_lll_p(l, lid0, t9, t12, x1, x5);
			t10 = bsl_r(t9, t13, t10);
		}
		let t14 = and_r(t0, t10);
		{
			res = bsl_r(t14, x5, res);
			live = bic_r(live, t14);
		}
		let t15 = and_r(t0, live);
		if any(&t15) {
			let t16 = iota(0u32);
			let t17 = ix_on(t15, t16);
			let t18 = ld_u32(((t6.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t17, 64);
			x3 = t18;
		}
		let t19 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t20 = splat(4294967295u32);
		res = bsl_r(live, t20, res);
		live = bic_r(live, live);
	}
	res
}

/// `refuse`.
#[inline(always)]
unsafe fn b25_ai64s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3: u64 = 8u64;
	let t4 = splat((t3) as u32);
	let t5 = add_r(lo(t2), t4);
	let t6 = clt_r(t5, lo(t2));
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t2[(r + 8)], Z, t6[r]));
	let t8 = cat_w(lo(t5), t7);
	let t9 = b37_lss_p(l, lid0, live, t8, 0u32, x1);
}

/// `part_of`.
#[inline(always)]
unsafe fn b26_ai40ai64l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 40);
	let t3: u64 = 4u64;
	let t4 = splat((t3) as u32);
	let t5 = add_r(lo(t2), t4);
	let t6 = clt_r(t5, lo(t2));
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t2[(r + 8)], Z, t6[r]));
	let t8 = cat_w(lo(t5), t7);
	let t9: [uint32x4_t; 8] = lo(t8);
	let t10: [uint32x4_t; 8] = hi(t8);
	let t11 = addrs(t9, t10, live);
	let mut t12 = [Z; 8];
	t12 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
	x3 = t12;
	let t13 = splat(4294967295u32);
	let t14 = ceq_r(x3, t13);
	let mut t15 = [Z; 16];
	let t16 = and_r(live, t14);
	let t17 = bic_r(live, t14);
	{
		let t18 = splat64(((0i64) as u64));
		t15 = bsl_w(t16, t18, t15);
	}
	if any(&t17) {
		let t19 = iota(x1i);
		let t20 = ix_on(t17, t19);
		let t21 = ld_u64(x1b as *const u8, t20, 64);
		let t22 = ix_on(t17, t19);
		let t23 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t22, 64);
		let t24 = splat(4u32);
		let t25 = mul_r(t24, x2);
		let t26 = add_r(t23, t25);
		let t27 = add_r(lo(t21), t26);
		let t28 = clt_r(t27, lo(t21));
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t21[(r + 8)], Z, t28[r]));
		let t30 = cat_w(lo(t27), t29);
		let t31: [uint32x4_t; 8] = lo(t30);
		let t32: [uint32x4_t; 8] = hi(t30);
		let t33 = addrs(t31, t32, t17);
		let mut t34 = [Z; 8];
		t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
		let t35 = b38_ai40ll_p(l, lid0, t17, x0b, x0i, t34, x3);
		t15 = bsl_w(t17, t35, t15);
	}
	res = t15;
	return res;
}

/// `ix_ordered`.
#[inline(always)]
unsafe fn b27_lai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b39_lai200l_p(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(4u32);
	let t2 = add_r(t0, t1);
	let t3 = add_r(lo(x0), t2);
	let t4 = clt_r(t3, lo(x0));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t4[r]));
	let t6 = cat_w(lo(t3), t5);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8: [uint32x4_t; 8] = hi(t6);
	let t9 = addrs(t7, t8, live);
	let mut t10 = [Z; 8];
	t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
	let t11 = [Z; 8];
	let t12 = cne_r(t10, t11);
	res = t12;
	return res;
}

/// `own_hash`.
#[inline(always)]
unsafe fn b28_sssss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32) -> [uint32x4_t; 16] {
	let mut x5 = [Z; 16];
	let mut x6: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = splat64(2611923443488327891u64);
	x5 = t0;
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (x4))) { break; }
		let t1 = b41_ssss_f(l, lid0, x0, x1, x2, (x3.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t2 = b40_ssll_f(l, lid0, x0, 0u64, x5, t1);
		x5 = t2;
		let t3 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `own_hash`.
#[inline(always)]
unsafe fn b28_lllll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x5 = [Z; 16];
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(2611923443488327891u64);
	x5 = t0;
	x6 = 0u32;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(x6);
		let t3 = clt_r(t2, x4);
		t1 = and_r(t1, t3);
		if !(any(&t1)) { break; }
		let t4: u64 = (((x6) as u64)).wrapping_mul(4u64);
		let t5 = splat((t4) as u32);
		let t6 = splat(((t4) >> 32) as u32);
		let t7 = add_r(lo(x3), t5);
		let t8 = clt_r(t7, lo(x3));
		let t9 = adc_r(hi(x3), t6, t8);
		let t10 = cat_w(lo(t7), t9);
		let t11: [uint32x4_t; 8] = lo(t10);
		let t12: [uint32x4_t; 8] = hi(t10);
		let t13 = addrs(t11, t12, t1);
		let mut t14 = [Z; 8];
		t14 = ldj_u32(|j| (t13[j] as *const u8) as *const u8);
		let t15 = b41_llll_p(l, lid0, t1, x0, x1, x2, t14);
		let t16 = b40_lsll_p(l, lid0, t1, x0, 0u64, x5, t15);
		x5 = bsl_w(t1, t16, x5);
		let t17 = and_r(t1, live);
		let t18 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `rows_rel`.
#[inline(always)]
unsafe fn b29_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u64 = 336u64;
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
	res = t10;
	return res;
}

/// `rel_own_len`.
#[inline(always)]
unsafe fn b30_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = [Z; 8];
	let t3 = add_r(t1, t2);
	let t4 = add_r(lo(x0), t3);
	let t5 = clt_r(t4, lo(x0));
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t5[r]));
	let t7 = cat_w(lo(t4), t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9: [uint32x4_t; 8] = hi(t7);
	let t10 = addrs(t8, t9, live);
	let mut t11 = [Z; 8];
	t11 = ldj_u32(|j| (t10[j] as *const u8) as *const u8);
	res = t11;
	return res;
}

/// `rel_start`.
#[inline(always)]
unsafe fn b31_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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

/// `rel_end`.
#[inline(always)]
unsafe fn b32_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b31_l_p(l, lid0, live, x0);
	let t1 = b42_ls_p(l, lid0, live, x0, 0u64);
	let t2 = add_r(t0, t1);
	res = t2;
	return res;
}

/// `delta_work`.
#[inline(always)]
unsafe fn b33_r0_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8) -> *const u8 {
	let mut x1: u64 = 0;
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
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

/// `layer_of`.
#[inline(always)]
unsafe fn b34_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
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
	let mut x3_56 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	let t0 = b43_ll_p(l, lid0, live, x0, x1);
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
	let t49 = b31_l_p(l, lid0, live, x3_0);
	x3_32 = t49;
	let t50 = b32_l_p(l, lid0, live, x3_0);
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
	let t108 = b44_l_p(l, lid0, live, x0);
	x3_56 = t108;
	let t109: [uint32x4_t; 8] = lo(x3_56);
	let t110: [uint32x4_t; 8] = hi(x3_56);
	let t111 = addrs(t109, t110, live);
	let mut t112 = [[0u8; 64]; 32];
	let t113 = words16(x3_0);
	let t114 = words16(x3_8);
	let t115 = words16(x3_16);
	let t116 = words16(x3_24);
	let t117 = words8(x3_32);
	let t118 = words8(x3_36);
	let t119 = words8(x3_40);
	let t120 = words8(x3_44);
	let t121 = words8(x3_48);
	let t122 = words16(x3_56);
	for j in 0..32 { (t112[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t113[32 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8)); (t112[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t114[32 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8)); (t112[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t115[32 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8)); (t112[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned((((t116[32 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8)); (t112[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t117[j]); (t112[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t118[j]); (t112[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t119[j]); (t112[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t120[j]); (t112[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t121[j]); (t112[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t112[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned((((t122[32 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8)); }
	for j in 0..32 { { res[j] = (((t112.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `own_row`.
#[inline]
unsafe fn b35_ai40ai64l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 16];
	let mut x8 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 8];
	let mut x11 = [Z; 16];
	let mut x12: u32 = 0;
	let mut x13 = [Z; 16];
	let mut x14: u32 = 0;
	let mut x15 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x1b).wrapping_add((32u64) as usize) as *const u8, t3, 64);
	let t5 = ceq_r(t2, t4);
	let t6 = and_r(live, t5);
	{
		let t7 = splat(4294967295u32);
		res = bsl_r(t6, t7, res);
		live = bic_r(live, t6);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x1b as *const u8, t8, 64);
		let t10: u64 = 36u64;
		let t11 = splat((t10) as u32);
		let t12 = add_r(lo(t9), t11);
		let t13 = clt_r(t12, lo(t9));
		let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t9[(r + 8)], Z, t13[r]));
		let t15 = cat_w(lo(t12), t14);
		let t16: [uint32x4_t; 8] = lo(t15);
		let t17: [uint32x4_t; 8] = hi(t15);
		let t18 = addrs(t16, t17, live);
		let mut t19 = [Z; 8];
		t19 = ldj_u32(|j| (t18[j] as *const u8) as *const u8);
		let t20 = [Z; 8];
		let t21 = ceq_r(t19, t20);
		let t22 = and_r(live, t21);
		if any(&t22) {
			let t23 = ix_on(t22, t0);
			let t24 = ld_u32((x1b).wrapping_add((32u64) as usize) as *const u8, t23, 64);
			x3 = t24;
			let mut t25 = t22;
			loop {
				// Lanes part: each its own rounds.
				let t26 = ix_on(t25, t0);
				let t27 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t26, 64);
				let t28 = clt_r(x3, t27);
				t25 = and_r(t25, t28);
				if !(any(&t25)) { break; }
				let t29 = b45_ai40ai64ll_p(l, lid0, t25, x0b, x0i, x1b, x1i, x3, x2);
				let t30 = and_r(t25, t29);
				{
					res = bsl_r(t30, x3, res);
					live = bic_r(live, t30);
				}
				let t31 = and_r(t25, live);
				let t32 = splat(1u32);
				let t33 = add_r(x3, t32);
				let t34 = x3;
				x3 = t33;
				t25 = and_r(t25, live);
			}
			let t35 = and_r(t22, live);
			if any(&t35) {
				let t36 = splat(4294967295u32);
				res = bsl_r(t35, t36, res);
				live = bic_r(live, t35);
			}
		}
		if any(&live) {
			let t37 = ix_on(live, t0);
			let t38 = ld_u64(x1b as *const u8, t37, 64);
			let t39 = ix_on(live, t0);
			let t40 = ld_u64(x1b as *const u8, t39, 64);
			let t41 = b46_lss_p(l, lid0, live, t40, 112u32, 8u32);
			let t42 = add_r(lo(t38), t41);
			let t43 = clt_r(t42, lo(t38));
			let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t38[(r + 8)], Z, t43[r]));
			let t45 = cat_w(lo(t42), t44);
			x4 = t45;
			let t46: [uint32x4_t; 8] = lo(x4);
			let t47: [uint32x4_t; 8] = hi(x4);
			let t48 = addrs(t46, t47, live);
			let t49: u64 = 0u64;
			let t50 = splat((t49) as u32);
			let t51 = add_r(lo(x4), t50);
			let t52 = clt_r(t51, lo(x4));
			let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t52[r]));
			let t54 = cat_w(lo(t51), t53);
			let t55: [usize; 32] = core::array::from_fn(|j| t48[j].wrapping_add((0u64) as u64 as usize));
			let mut t56 = [Z; 8];
			t56 = ldj_u32(|j| (t55[j] as *const u8) as *const u8);
			x5 = t56;
			let t57: u64 = 4u64;
			let t58 = splat((t57) as u32);
			let t59 = add_r(lo(x4), t58);
			let t60 = clt_r(t59, lo(x4));
			let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t60[r]));
			let t62 = cat_w(lo(t59), t61);
			let t63: [usize; 32] = core::array::from_fn(|j| t48[j].wrapping_add((4u64) as u64 as usize));
			let mut t64 = [Z; 8];
			t64 = ldj_u32(|j| (t63[j] as *const u8) as *const u8);
			let t65 = cne_r(t64, t20);
			let t66 = and_r(live, t65);
			if any(&t66) {
				let t67: u64 = 8u64;
				let t68 = splat((t67) as u32);
				let t69 = add_r(lo(x4), t68);
				let t70 = clt_r(t69, lo(x4));
				let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t70[r]));
				let t72 = cat_w(lo(t69), t71);
				let t73: [usize; 32] = core::array::from_fn(|j| t48[j].wrapping_add((8u64) as u64 as usize));
				let mut t74 = [Z; 8];
				t74 = ldj_u16(|j| (t73[j] as *const u8) as *const u8);
				x6 = t74;
				let t75 = b38_ai40ll_p(l, lid0, t66, x0b, x0i, x2, x6);
				x7 = t75;
				let t76 = ix_on(t66, t0);
				let t77 = ld_u32((x1b).wrapping_add((32u64) as usize) as *const u8, t76, 64);
				x8 = t77;
				let t78 = ix_on(t66, t0);
				let t79 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t78, 64);
				x9 = t79;
				let mut t80 = t66;
				loop {
					// Lanes part: each its own rounds.
					let t81 = clt_r(x8, x9);
					t80 = and_r(t80, t81);
					if !(any(&t80)) { break; }
					let t82 = add_r(x8, x9);
					let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t82[r], vdupq_n_s32(-1)));
					x10 = t83;
					let t84 = b47_ai64ll_p(l, lid0, t80, x1b, x1i, x10, x6);
					let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64sq_u32(t84[r], t84[(r + 8)], x7[r], x7[(r + 8)]));
					let t86 = and_r(t80, t85);
					{
						let t87 = splat(1u32);
						let t88 = add_r(x10, t87);
						x8 = bsl_r(t86, t88, x8);
					}
					let t89 = bic_r(t80, t85);
					{
						x9 = bsl_r(t89, x10, x9);
					}
				}
				let mut t90 = t66;
				loop {
					// Lanes part: each its own rounds.
					let t91 = ix_on(t90, t0);
					let t92 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t91, 64);
					let t93 = clt_r(x8, t92);
					let t94 = and_r(t90, t93);
					let mut t95: [uint32x4_t; 8] = t93;
					if any(&t94) {
						let t96 = b47_ai64ll_p(l, lid0, t94, x1b, x1i, x8, x6);
						let t97: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t96[r], t96[(r + 8)], x7[r], x7[(r + 8)]));
						t95 = bsl_r(t94, t97, t95);
					}
					t90 = and_r(t90, t95);
					if !(any(&t90)) { break; }
					let t98 = b45_ai40ai64ll_p(l, lid0, t90, x0b, x0i, x1b, x1i, x8, x2);
					let t99 = and_r(t90, t98);
					{
						res = bsl_r(t99, x8, res);
						live = bic_r(live, t99);
					}
					let t100 = and_r(t90, live);
					let t101 = splat(1u32);
					let t102 = add_r(x8, t101);
					let t103 = x8;
					x8 = t102;
					t90 = and_r(t90, live);
				}
				let t104 = and_r(t66, live);
				if any(&t104) {
					let t105 = splat(4294967295u32);
					res = bsl_r(t104, t105, res);
					live = bic_r(live, t104);
				}
			}
			if any(&live) {
				let t106 = splat64(2611923443488327891u64);
				x11 = t106;
				x12 = 0u32;
				let mut t107 = live;
				loop {
					// Lanes part: each its own rounds.
					let t108 = splat(x12);
					let t109 = clt_r(t108, x5);
					t107 = and_r(t107, t109);
					if !(any(&t107)) { break; }
					let t110 = ix_on(t107, t0);
					let t111 = ld_u64(x1b as *const u8, t110, 64);
					let t112: u64 = 8u64;
					let t113 = splat((t112) as u32);
					let t114 = add_r(lo(x4), t113);
					let t115 = clt_r(t114, lo(x4));
					let t116: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t115[r]));
					let t117 = cat_w(lo(t114), t116);
					let t118: [usize; 32] = core::array::from_fn(|j| t48[j].wrapping_add((8u64) as u64 as usize));
					let t119: u64 = (((2u32).wrapping_mul(x12)) as u64);
					let t120 = splat((t119) as u32);
					let t121 = splat(((t119) >> 32) as u32);
					let t122 = add_r(lo(t117), t120);
					let t123 = clt_r(t122, lo(t117));
					let t124 = adc_r(hi(t117), t121, t123);
					let t125 = cat_w(lo(t122), t124);
					let t126: [usize; 32] = core::array::from_fn(|j| t118[j].wrapping_add(((((2u32).wrapping_mul(x12)) as u64)) as u64 as usize));
					let mut t127 = [Z; 8];
					t127 = ldj_u16(|j| (t126[j] as *const u8) as *const u8);
					let t128 = b38_ai40ll_p(l, lid0, t107, x0b, x0i, x2, t127);
					let t129 = b40_lsll_p(l, lid0, t107, t111, 0u64, x11, t128);
					x11 = bsl_w(t107, t129, x11);
					let t130 = and_r(t107, live);
					let t131 = x12;
					x12 = (x12).wrapping_add(1u32);
				}
				let t132 = ix_on(live, t0);
				let t133 = ld_u64(x1b as *const u8, t132, 64);
				let t134 = b48_lssl_p(l, lid0, live, t133, 0u64, 0u32, x11);
				x13 = t134;
				x14 = 0u32;
				let mut t135 = live;
				loop {
					// Lanes part: each its own rounds.
					let t136: [uint32x4_t; 8] = lo(x13);
					let t137 = splat(x14);
					let t138 = clt_r(t137, t136);
					t135 = and_r(t135, t138);
					if !(any(&t135)) { break; }
					let t139 = ix_on(t135, t0);
					let t140 = ld_u64(x1b as *const u8, t139, 64);
					let t141: [uint32x4_t; 8] = hi(x13);
					let t142 = splat(x14);
					let t143 = add_r(t141, t142);
					let t144 = b49_lssl_p(l, lid0, t135, t140, 0u64, 0u32, t143);
					x15 = t144;
					let t145 = b45_ai40ai64ll_p(l, lid0, t135, x0b, x0i, x1b, x1i, x15, x2);
					let t146 = and_r(t135, t145);
					{
						res = bsl_r(t146, x15, res);
						live = bic_r(live, t146);
					}
					let t147 = and_r(t135, live);
					let t148 = x14;
					x14 = (x14).wrapping_add(1u32);
					t135 = and_r(t135, live);
				}
				if any(&live) {
					let t149 = splat(4294967295u32);
					res = bsl_r(live, t149, res);
					live = bic_r(live, live);
				}
			}
		}
	}
	res
}

/// `state_live`.
#[inline]
unsafe fn b36_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 8];
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b50_lll_p(l, lid0, live, x0, x1, x2);
	x3 = t0;
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x3, t1);
	let t3 = and_r(live, t2);
	{
		let t4 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = b34_ll_p(l, lid0, live, x0, x3);
		let t6 = b51_ai64l_p(l, lid0, live, (t5.as_ptr() as *const u8), 0u32, x2);
		x4 = t6;
		x5 = x1;
		let mut t7 = live;
		loop {
			// Lanes part: each its own rounds.
			let t8 = cne_r(x5, x3);
			t7 = and_r(t7, t8);
			if !(any(&t7)) { break; }
			let t9 = b34_ll_p(l, lid0, t7, x0, x5);
			let t10 = b52_ai64ll_p(l, lid0, t7, (t9.as_ptr() as *const u8), 0u32, x4, x2);
			let t11 = and_r(t7, t10);
			{
				let t12 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t11, t12, res);
				live = bic_r(live, t11);
			}
			let t13 = and_r(t7, live);
			if any(&t13) {
				let t14 = iota(0u32);
				let t15 = ix_on(t13, t14);
				let t16 = ld_u32(((t9.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t15, 64);
				x5 = t16;
			}
			let t17 = and_r(t7, live);
			t7 = and_r(t7, live);
		}
		if any(&live) {
			let t18 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t18, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `ukl_atomic_cas`.
#[inline(always)]
unsafe fn b37_lss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let mut t1 = [0u32; 32];
	let t2 = words8(live);
	for j in 0..32 { if t2[j] != 0 { t1[j] = AtomicU32::from_ptr(((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32)).compare_exchange((x1 as u32), (x2 as u32), Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `src_get`.
#[inline(always)]
unsafe fn b38_ai40ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 40);
	let t3: u64 = 0u64;
	let t4 = splat((t3) as u32);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t2[r], t2[(r + 8)], t4[r], Z));
	let t6 = mvn_r(t5);
	let t7 = and_r(live, t6);
	if any(&t7) {
		let t8 = ix_on(t7, t0);
		let t9 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t8, 40);
		let t10 = b53_lll_p(l, lid0, t7, t9, x1, x2);
		res = bsl_w(t7, t10, res);
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t11 = b54_ai40lp7p1_p(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t12 = [Z; 16];
		let t13 = and_r(live, x4);
		let t14 = bic_r(live, x4);
		if any(&t13) {
			let t15 = ix_on(t13, t0);
			let t16 = ld_u64(x0b as *const u8, t15, 40);
			let t17 = ix_on(t13, t0);
			let t18 = ld_u32((x0b).wrapping_add((24u64) as usize) as *const u8, t17, 40);
			let t19 = b55_llll_p(l, lid0, t13, t16, t18, x3, x2);
			t12 = bsl_w(t13, t19, t12);
		}
		if any(&t14) {
			let t20 = b47_ai64ll_p(l, lid0, t14, (t11.as_ptr() as *const u8), 0u32, x3, x2);
			t12 = bsl_w(t14, t20, t12);
		}
		res = bsl_w(live, t12, res);
		live = bic_r(live, live);
	}
	res
}

/// `ix_entry`.
#[inline(always)]
unsafe fn b39_lai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x1b).wrapping_add((184u64) as usize) as *const u8, t1, 200);
	let t3 = splat(112u32);
	let t4 = add_r(t2, t3);
	let t5 = b56_lls_p(l, lid0, live, x0, t4, 8u32);
	let t6 = splat(120u32);
	let t7 = mul_r(x2, t6);
	let t8 = add_r(t5, t7);
	res = t8;
	return res;
}

/// `clif_rel_key_mix`.
#[inline(always)]
unsafe fn b40_ssll_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x4: u64 = 0;
	let mut x5 = [Z; 16];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 16];
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 16];
	let mut x10 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	x4 = 0u64;
	let t0 = splat64(0u64);
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[r], x6[r]));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[(r + 8)], x6[(r + 8)]));
	let t3 = cat_w(t1, t2);
	x7 = t3;
	let t4: u64 = 11400714819323198485u64;
	let t5 = splat((t4) as u32);
	let t6 = splat(((t4) >> 32) as u32);
	let t7 = mulhi_r(lo(x7), t5);
	let t8 = mul_r(lo(x7), t5);
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t7[r], x7[r], t6[r]), t5[r], x7[(r + 8)]));
	let t10 = cat_w(t8, t9);
	x8 = t10;
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<29>(x8[r]), vshlq_n_u32::<3>(x8[(r + 8)])));
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x8[(r + 8)]));
	let t13 = cat_w(t11, t12);
	x9 = t13;
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x8[r], x9[r]));
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x8[(r + 8)], x9[(r + 8)]));
	let t16 = cat_w(t14, t15);
	x10 = t16;
	res = x10;
	return res;
}

/// `clif_rel_key_mix`.
#[inline(always)]
unsafe fn b40_lsll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x4: u64 = 0;
	let mut x5 = [Z; 16];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 16];
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 16];
	let mut x10 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = 0u64;
	let t0 = splat64(0u64);
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[r], x6[r]));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[(r + 8)], x6[(r + 8)]));
	let t3 = cat_w(t1, t2);
	x7 = t3;
	let t4: u64 = 11400714819323198485u64;
	let t5 = splat((t4) as u32);
	let t6 = splat(((t4) >> 32) as u32);
	let t7 = mulhi_r(lo(x7), t5);
	let t8 = mul_r(lo(x7), t5);
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t7[r], x7[r], t6[r]), t5[r], x7[(r + 8)]));
	let t10 = cat_w(t8, t9);
	x8 = t10;
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<29>(x8[r]), vshlq_n_u32::<3>(x8[(r + 8)])));
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x8[(r + 8)]));
	let t13 = cat_w(t11, t12);
	x9 = t13;
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x8[r], x9[r]));
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x8[(r + 8)], x9[(r + 8)]));
	let t16 = cat_w(t14, t15);
	x10 = t16;
	res = x10;
	return res;
}

/// `rel_own`.
#[inline(always)]
unsafe fn b41_ssss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> [uint32x4_t; 16] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = b57_ssss_f(l, lid0, x0, (((x1).wrapping_add(40u32)) as u64), x2, x3);
	res = t0;
	return res;
}

/// `rel_own`.
#[inline(always)]
unsafe fn b41_llll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = b57_lal1ll_p(l, lid0, live, x0, core::ptr::null::<u8>(), t1, x2, x3);
	res = t2;
	return res;
}

/// `clif_rel_len`.
#[inline(always)]
unsafe fn b42_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b58_ls_p(l, lid0, live, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b43_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b59_ll_p(l, lid0, live, x0, x1);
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

/// `delta_work`.
#[inline(always)]
unsafe fn b44_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x1 = [Z; 16];
	let mut x2 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x0);
	let t1: [uint32x4_t; 8] = hi(x0);
	let t2 = addrs(t0, t1, live);
	let mut t3 = [Z; 16];
	t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x1 = t3;
	let t4: u64 = 8u64;
	let t5 = splat((t4) as u32);
	let t6 = add_r(lo(x0), t5);
	let t7 = clt_r(t6, lo(x0));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t7[r]));
	let t9 = cat_w(lo(t6), t8);
	let t10: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((8u64) as u64 as usize));
	let t11: u64 = 1u64;
	let t12 = splat((t11) as u32);
	let t13 = clt_r(lo(x1), t12);
	let t14 = sub_r(lo(x1), t12);
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(x1[(r + 8)], Z, t13[r]));
	let t16 = cat_w(t14, t15);
	let t17: u64 = 32u64;
	let t18 = splat((t17) as u32);
	let t19 = mulhi_r(lo(t16), t18);
	let t20 = mul_r(lo(t16), t18);
	let t21 = mla_r(t19, t18, hi(t16));
	let t22 = cat_w(t20, t21);
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t9[r], t22[r]));
	let t24 = clt_r(t23, lo(t9));
	let t25 = adc_r(hi(t9), hi(t22), t24);
	let t26 = cat_w(lo(t23), t25);
	x2 = t26;
	let t27: [uint32x4_t; 8] = lo(x2);
	let t28: [uint32x4_t; 8] = hi(x2);
	let t29 = addrs(t27, t28, live);
	let t30: u64 = 0u64;
	let t31 = splat((t30) as u32);
	let t32: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x1[r], x1[(r + 8)], t31[r], Z));
	let t33 = mvn_r(t32);
	let mut t34 = [Z; 8];
	t34 = ldj_u32(|j| (t29[j] as *const u8) as *const u8);
	let t35 = splat(4294967295u32);
	let t36 = ceq_r(t34, t35);
	let t37 = and_r(t33, t36);
	let mut t38 = [Z; 16];
	let t39 = and_r(live, t37);
	let t40 = bic_r(live, t37);
	{
		let t41: u64 = 16u64;
		let t42 = splat((t41) as u32);
		let t43 = add_r(lo(x2), t42);
		let t44 = clt_r(t43, lo(x2));
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t44[r]));
		let t46 = cat_w(lo(t43), t45);
		let t47: [usize; 32] = core::array::from_fn(|j| t29[j].wrapping_add((16u64) as u64 as usize));
		let mut t48 = [Z; 16];
		t48 = ldj_u64(|j| (t47[j] as *const u8) as *const u8);
		let t49: u64 = 320u64;
		let t50 = splat((t49) as u32);
		let t51 = add_r(lo(t48), t50);
		let t52 = clt_r(t51, lo(t48));
		let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t48[(r + 8)], Z, t52[r]));
		let t54 = cat_w(lo(t51), t53);
		t38 = bsl_w(t39, t54, t38);
	}
	{
		let t55 = splat64(0u64);
		t38 = bsl_w(t40, t55, t38);
	}
	res = t38;
	return res;
}

/// `row_is`.
#[inline(always)]
unsafe fn b45_ai40ai64ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = 0u32;
	let t0 = b22_ai40_p(l, lid0, live, x0b, x0i);
	x5 = t0;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(x4);
		let t3 = clt_r(t2, x5);
		t1 = and_r(t1, t3);
		if !(any(&t1)) { break; }
		let t4 = b60_ai64ls_p(l, lid0, t1, x1b, x1i, x2, x4);
		let t5 = b61_ai40ls_p(l, lid0, t1, x0b, x0i, x3, x4);
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t4[r], t4[(r + 8)], t5[r], t5[(r + 8)]));
		let t7 = mvn_r(t6);
		let t8 = and_r(t1, t7);
		{
			let t9 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = bic_r(live, t8);
		}
		let t10 = and_r(t1, live);
		let t11 = x4;
		x4 = (x4).wrapping_add(1u32);
		t1 = and_r(t1, live);
	}
	if any(&live) {
		let t12 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t12, res);
		live = bic_r(live, live);
	}
	res
}

/// `span_at`.
#[inline(always)]
unsafe fn b46_lss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u64 = ((x1) as u64);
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
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(t10[r]))));
	let t12 = cat_w(lo(t10), lo(t11));
	let t13: u64 = ((((x2) as i64)) as u64);
	let t14 = splat((t13) as u32);
	let t15 = splat(((t13) >> 32) as u32);
	let t16 = mulhi_r(lo(t12), t14);
	let t17 = mul_r(lo(t12), t14);
	let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t16[r], t12[r], t15[r]), t14[r], t12[(r + 8)]));
	let t19 = cat_w(t17, t18);
	let t20: u64 = ((((((x1) & (!((x2).wrapping_sub(1u32))))) as i64)) as u64);
	let t21 = splat((t20) as u32);
	let t22 = splat(((t20) >> 32) as u32);
	let t23 = add_r(t21, lo(t19));
	let t24 = clt_r(t23, t21);
	let t25 = adc_r(t22, hi(t19), t24);
	let t26 = cat_w(lo(t23), t25);
	let t27: [uint32x4_t; 8] = lo(t26);
	res = t27;
	return res;
}

/// `layer_get`.
#[inline(always)]
unsafe fn b47_ai64ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 64);
	b62_ls_p(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	let t5 = b63_lll_p(l, lid0, live, t4, x1, x2);
	res = t5;
	return res;
}

/// `clif_rel_group`.
#[inline(always)]
unsafe fn b48_lssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: u32, x3: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 16];
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 16];
	let mut x11: u64 = 0;
	let mut x12: u64 = 0;
	let mut x13 = [Z; 16];
	let mut x14 = [Z; 16];
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17 = [Z; 8];
	let mut x18 = [Z; 16];
	let mut x19 = [Z; 8];
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let mut x22 = [Z; 16];
	let mut x23 = [Z; 16];
	let mut x24 = [Z; 8];
	let mut x25 = [Z; 16];
	let mut x26 = [Z; 16];
	let mut x27 = [Z; 16];
	let mut x28 = [Z; 16];
	let mut x29 = [Z; 16];
	let mut x30 = [Z; 16];
	let mut x31 = [Z; 16];
	let mut x32 = [Z; 8];
	let mut x33 = [Z; 8];
	let mut x34 = [Z; 8];
	let mut x35 = [Z; 16];
	let mut x36 = [Z; 16];
	let mut x37 = [Z; 16];
	let mut x38 = [Z; 16];
	let mut x39 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = 0u64;
	x5 = 0u32;
	let t0 = splat64(0u64);
	x6 = t0;
	x7 = t0;
	x8 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1: u64 = (x4).wrapping_add(112u64);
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
	x9 = t11;
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x9[r]))));
	let t13 = cat_w(lo(x9), lo(t12));
	x10 = t13;
	x11 = (x4).wrapping_add(112u64);
	x12 = ((x11) & (18446744073709551608u64));
	let t14: u64 = 8u64;
	let t15 = splat((t14) as u32);
	let t16 = mulhi_r(lo(x10), t15);
	let t17 = mul_r(lo(x10), t15);
	let t18 = mla_r(t16, t15, hi(x10));
	let t19 = cat_w(t17, t18);
	x13 = t19;
	let t20: u64 = x12;
	let t21 = splat((t20) as u32);
	let t22 = splat(((t20) >> 32) as u32);
	let t23 = add_r(t21, lo(x13));
	let t24 = clt_r(t23, t21);
	let t25 = adc_r(t22, hi(x13), t24);
	let t26 = cat_w(lo(t23), t25);
	x14 = t26;
	x15 = ((x5) as u64);
	x16 = (x15).wrapping_mul(120u64);
	let t27: u64 = x16;
	let t28 = splat((t27) as u32);
	let t29 = splat(((t27) >> 32) as u32);
	let t30 = add_r(lo(x14), t28);
	let t31 = clt_r(t30, lo(x14));
	let t32 = adc_r(hi(x14), t29, t31);
	let t33 = cat_w(lo(t30), t32);
	x7 = t33;
	let t34: u64 = 36u64;
	let t35 = splat((t34) as u32);
	let t36 = add_r(lo(x7), t35);
	let t37 = clt_r(t36, lo(x7));
	let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x7[(r + 8)], Z, t37[r]));
	let t39 = cat_w(lo(t36), t38);
	let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t39[r]));
	let t41 = clt_r(t40, lo(x0));
	let t42 = adc_r(hi(x0), hi(t39), t41);
	let t43 = cat_w(lo(t40), t42);
	let t44: [uint32x4_t; 8] = lo(t43);
	let t45: [uint32x4_t; 8] = hi(t43);
	let t46 = addrs(t44, t45, live);
	let mut t47 = [Z; 8];
	t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
	x17 = t47;
	let t48 = cat_w(lo(x17), [Z; 8]);
	x18 = t48;
	let t49: u64 = 0u64;
	let t50 = splat((t49) as u32);
	let t51: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x18[r], x18[(r + 8)], t50[r], Z));
	let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t51[r]));
	x19 = t52;
	let t53 = splat(((0i32) as u32));
	let t54 = cne_r(x19, t53);
	let t55 = and_r(live, t54);
	{
		x20 = 0u64;
		x21 = x20;
		let t56 = splat64(x21);
		x8 = bsl_w(t55, t56, x8);
	}
	let t57 = bic_r(live, t54);
	{
		let t58: u64 = 24u64;
		let t59 = splat((t58) as u32);
		let t60 = add_r(lo(x7), t59);
		let t61 = clt_r(t60, lo(x7));
		let t62: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x7[(r + 8)], Z, t61[r]));
		let t63 = cat_w(lo(t60), t62);
		let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t63[r]));
		let t65 = clt_r(t64, lo(x0));
		let t66 = adc_r(hi(x0), hi(t63), t65);
		let t67 = cat_w(lo(t64), t66);
		let t68: [uint32x4_t; 8] = lo(t67);
		let t69: [uint32x4_t; 8] = hi(t67);
		let t70 = addrs(t68, t69, t57);
		let mut t71 = [Z; 16];
		t71 = ldj_u64(|j| (t70[j] as *const u8) as *const u8);
		x22 = t71;
		let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], x22[r]));
		let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[(r + 8)], x22[(r + 8)]));
		let t74 = cat_w(t72, t73);
		x23 = t74;
		let t75: u64 = 32u64;
		let t76 = splat((t75) as u32);
		let t77 = add_r(lo(x7), t76);
		let t78 = clt_r(t77, lo(x7));
		let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x7[(r + 8)], Z, t78[r]));
		let t80 = cat_w(lo(t77), t79);
		let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t80[r]));
		let t82 = clt_r(t81, lo(x0));
		let t83 = adc_r(hi(x0), hi(t80), t82);
		let t84 = cat_w(lo(t81), t83);
		let t85: [uint32x4_t; 8] = lo(t84);
		let t86: [uint32x4_t; 8] = hi(t84);
		let t87 = addrs(t85, t86, t57);
		let mut t88 = [Z; 8];
		t88 = ldj_u32(|j| (t87[j] as *const u8) as *const u8);
		x24 = t88;
		let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x24[r]))));
		let t90 = cat_w(lo(x24), lo(t89));
		x25 = t90;
		let t91: u64 = 32u64;
		let t92 = splat((t91) as u32);
		let t93 = add_r(lo(x7), t92);
		let t94 = clt_r(t93, lo(x7));
		let t95: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x7[(r + 8)], Z, t94[r]));
		let t96 = cat_w(lo(t93), t95);
		x26 = t96;
		let t97: u64 = 18446744073709551612u64;
		let t98 = splat((t97) as u32);
		let t99 = splat(((t97) >> 32) as u32);
		let t100 = and_r(lo(x26), t98);
		let t101 = and_r(hi(x26), t99);
		let t102 = cat_w(t100, t101);
		x27 = t102;
		let t103: u64 = 4u64;
		let t104 = splat((t103) as u32);
		let t105 = mulhi_r(lo(x25), t104);
		let t106 = mul_r(lo(x25), t104);
		let t107 = mla_r(t105, t104, hi(x25));
		let t108 = cat_w(t106, t107);
		x28 = t108;
		let t109: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x27[r], x28[r]));
		let t110 = clt_r(t109, lo(x27));
		let t111 = adc_r(hi(x27), hi(x28), t110);
		let t112 = cat_w(lo(t109), t111);
		x29 = t112;
		let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x23[r]));
		let t114: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<2>(x23[(r + 8)]), vshrq_n_u32::<30>(x23[r])));
		let t115 = cat_w(t113, t114);
		x30 = t115;
		let t116: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x29[r], x30[r]));
		let t117 = clt_r(t116, lo(x29));
		let t118 = adc_r(hi(x29), hi(x30), t117);
		let t119 = cat_w(lo(t116), t118);
		x31 = t119;
		let t120: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x31[r]));
		let t121 = clt_r(t120, lo(x0));
		let t122 = adc_r(hi(x0), hi(x31), t121);
		let t123 = cat_w(lo(t120), t122);
		let t124: [uint32x4_t; 8] = lo(t123);
		let t125: [uint32x4_t; 8] = hi(t123);
		let t126 = addrs(t124, t125, t57);
		let mut t127 = [Z; 8];
		t127 = ldj_u32(|j| (t126[j] as *const u8) as *const u8);
		x32 = t127;
		let t128: u64 = 4u64;
		let t129 = splat((t128) as u32);
		let t130 = add_r(lo(x31), t129);
		let t131 = clt_r(t130, lo(x31));
		let t132: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x31[(r + 8)], Z, t131[r]));
		let t133 = cat_w(lo(t130), t132);
		let t134: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t133[r]));
		let t135 = clt_r(t134, lo(x0));
		let t136 = adc_r(hi(x0), hi(t133), t135);
		let t137 = cat_w(lo(t134), t136);
		let t138: [uint32x4_t; 8] = lo(t137);
		let t139: [uint32x4_t; 8] = hi(t137);
		let t140 = addrs(t138, t139, t57);
		let mut t141 = [Z; 8];
		t141 = ldj_u32(|j| (t140[j] as *const u8) as *const u8);
		x33 = t141;
		let t142 = sub_r(x33, x32);
		x34 = t142;
		let t143 = cat_w(lo(x32), [Z; 8]);
		x35 = t143;
		let t144 = cat_w([Z; 8], lo(x35));
		x36 = t144;
		let t145 = cat_w(lo(x34), [Z; 8]);
		x37 = t145;
		let t146: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x36[r], x37[r]));
		let t147: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x36[(r + 8)], x37[(r + 8)]));
		let t148 = cat_w(t146, t147);
		x38 = t148;
		x39 = x38;
		x8 = bsl_w(t57, x39, x8);
	}
	res = x8;
	return res;
}

/// `clif_rel_group_row`.
#[inline(always)]
unsafe fn b49_lssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11 = [Z; 16];
	let mut x12 = [Z; 16];
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15 = [Z; 16];
	let mut x16 = [Z; 8];
	let mut x17 = [Z; 16];
	let mut x18 = [Z; 16];
	let mut x19 = [Z; 16];
	let mut x20 = [Z; 16];
	let mut x21 = [Z; 16];
	let mut x22 = [Z; 16];
	let mut x23 = [Z; 16];
	let mut x24 = [Z; 16];
	let mut x25 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = 0u64;
	x5 = 0u32;
	let t0 = [Z; 8];
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1: u64 = (x4).wrapping_add(112u64);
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
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x7[r]))));
	let t13 = cat_w(lo(x7), lo(t12));
	x8 = t13;
	x9 = (x4).wrapping_add(112u64);
	x10 = ((x9) & (18446744073709551608u64));
	let t14: u64 = 8u64;
	let t15 = splat((t14) as u32);
	let t16 = mulhi_r(lo(x8), t15);
	let t17 = mul_r(lo(x8), t15);
	let t18 = mla_r(t16, t15, hi(x8));
	let t19 = cat_w(t17, t18);
	x11 = t19;
	let t20: u64 = x10;
	let t21 = splat((t20) as u32);
	let t22 = splat(((t20) >> 32) as u32);
	let t23 = add_r(t21, lo(x11));
	let t24 = clt_r(t23, t21);
	let t25 = adc_r(t22, hi(x11), t24);
	let t26 = cat_w(lo(t23), t25);
	x12 = t26;
	x13 = ((x5) as u64);
	x14 = (x13).wrapping_mul(120u64);
	let t27: u64 = x14;
	let t28 = splat((t27) as u32);
	let t29 = splat(((t27) >> 32) as u32);
	let t30 = add_r(lo(x12), t28);
	let t31 = clt_r(t30, lo(x12));
	let t32 = adc_r(hi(x12), t29, t31);
	let t33 = cat_w(lo(t30), t32);
	x15 = t33;
	let t34: u64 = 40u64;
	let t35 = splat((t34) as u32);
	let t36 = add_r(lo(x15), t35);
	let t37 = clt_r(t36, lo(x15));
	let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x15[(r + 8)], Z, t37[r]));
	let t39 = cat_w(lo(t36), t38);
	let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t39[r]));
	let t41 = clt_r(t40, lo(x0));
	let t42 = adc_r(hi(x0), hi(t39), t41);
	let t43 = cat_w(lo(t40), t42);
	let t44: [uint32x4_t; 8] = lo(t43);
	let t45: [uint32x4_t; 8] = hi(t43);
	let t46 = addrs(t44, t45, live);
	let mut t47 = [Z; 8];
	t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
	x16 = t47;
	let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x16[r]))));
	let t49 = cat_w(lo(x16), lo(t48));
	x17 = t49;
	let t50: u64 = 40u64;
	let t51 = splat((t50) as u32);
	let t52 = add_r(lo(x15), t51);
	let t53 = clt_r(t52, lo(x15));
	let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x15[(r + 8)], Z, t53[r]));
	let t55 = cat_w(lo(t52), t54);
	x18 = t55;
	let t56: u64 = 18446744073709551612u64;
	let t57 = splat((t56) as u32);
	let t58 = splat(((t56) >> 32) as u32);
	let t59 = and_r(lo(x18), t57);
	let t60 = and_r(hi(x18), t58);
	let t61 = cat_w(t59, t60);
	x19 = t61;
	let t62: u64 = 4u64;
	let t63 = splat((t62) as u32);
	let t64 = mulhi_r(lo(x17), t63);
	let t65 = mul_r(lo(x17), t63);
	let t66 = mla_r(t64, t63, hi(x17));
	let t67 = cat_w(t65, t66);
	x20 = t67;
	let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x19[r], x20[r]));
	let t69 = clt_r(t68, lo(x19));
	let t70 = adc_r(hi(x19), hi(x20), t69);
	let t71 = cat_w(lo(t68), t70);
	x21 = t71;
	let t72 = cat_w(lo(x6), [Z; 8]);
	x22 = t72;
	let t73: u64 = 4u64;
	let t74 = splat((t73) as u32);
	let t75 = mulhi_r(lo(x22), t74);
	let t76 = mul_r(lo(x22), t74);
	let t77 = mla_r(t75, t74, hi(x22));
	let t78 = cat_w(t76, t77);
	x23 = t78;
	let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x21[r], x23[r]));
	let t80 = clt_r(t79, lo(x21));
	let t81 = adc_r(hi(x21), hi(x23), t80);
	let t82 = cat_w(lo(t79), t81);
	x24 = t82;
	let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x24[r]));
	let t84 = clt_r(t83, lo(x0));
	let t85 = adc_r(hi(x0), hi(x24), t84);
	let t86 = cat_w(lo(t83), t85);
	let t87: [uint32x4_t; 8] = lo(t86);
	let t88: [uint32x4_t; 8] = hi(t86);
	let t89 = addrs(t87, t88, live);
	let mut t90 = [Z; 8];
	t90 = ldj_u32(|j| (t89[j] as *const u8) as *const u8);
	x25 = t90;
	res = x25;
	return res;
}

/// `state_owner`.
#[inline(always)]
unsafe fn b50_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut x4_32 = [Z; 8];
	let mut x4_36 = [Z; 8];
	let mut x4_40 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = b34_ll_p(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		let t6 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		x4_32 = t6;
		let t7 = ix_on(t0, t4);
		let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t7, 64);
		x4_36 = t8;
		let t9 = ix_on(t0, t4);
		let t10 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t9, 64);
		x4_40 = t10;
		let t11 = cge_r(x2, x4_32);
		let t12 = and_r(t0, t11);
		{
			let t13 = clt_r(x2, x4_36);
			let mut t14 = [Z; 8];
			let t15 = and_r(t12, t13);
			let t16 = bic_r(t12, t13);
			{
				t14 = bsl_r(t15, x3, t14);
			}
			{
				t14 = bsl_r(t16, t1, t14);
			}
			res = bsl_r(t12, t14, res);
			live = bic_r(live, t12);
		}
		let t17 = and_r(t0, live);
		if any(&t17) {
			x3 = x4_40;
		}
		let t18 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t19 = splat(4294967295u32);
		res = bsl_r(live, t19, res);
		live = bic_r(live, live);
	}
	res
}

/// `layer_part_of`.
#[inline(always)]
unsafe fn b51_ai64l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t1, 64);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = [Z; 16];
	let t6 = and_r(live, t4);
	let t7 = bic_r(live, t4);
	{
		let t8 = splat64(((0i64) as u64));
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t9, 64);
		let t11 = b47_ai64ll_p(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `layer_kills`.
#[inline]
unsafe fn b52_ai64ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b64_ai64l_p(l, lid0, live, x0b, x0i, x1);
	x3 = t0;
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x3, t1);
	let t3 = and_r(live, t2);
	{
		let t4 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = iota(x0i);
		let t6 = ix_on(live, t5);
		let t7 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t6, 64);
		let t8 = b31_l_p(l, lid0, live, t7);
		let t9 = ix_on(live, t5);
		let t10 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t9, 64);
		let t11 = b65_lls_p(l, lid0, live, t10, x3, 5u32);
		let t12: [uint32x4_t; 8] = lo(t11);
		let t13 = add_r(t8, t12);
		x4 = t13;
		let t14 = ix_on(live, t5);
		let t15 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t14, 64);
		let t16 = b65_lls_p(l, lid0, live, t15, x3, 3u32);
		let t17: [uint32x4_t; 8] = lo(t16);
		x5 = t17;
		x6 = x4;
		let t18 = add_r(x4, x5);
		x7 = t18;
		let mut t19 = live;
		loop {
			// Lanes part: each its own rounds.
			let t20 = clt_r(x6, x7);
			t19 = and_r(t19, t20);
			if !(any(&t19)) { break; }
			let t21 = add_r(x6, x7);
			let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t21[r], vdupq_n_s32(-1)));
			x8 = t22;
			let t23 = ix_on(t19, t5);
			let t24 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t23, 64);
			b62_ls_p(l, lid0, t19, t24, 1u32);
			let t25 = ix_on(t19, t5);
			let t26 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t25, 64);
			let t27 = b65_lls_p(l, lid0, t19, t26, x8, 1u32);
			let t28: [uint32x4_t; 8] = lo(t27);
			let t29 = clt_r(t28, x2);
			let t30 = and_r(t19, t29);
			{
				let t31 = splat(1u32);
				let t32 = add_r(x8, t31);
				x6 = bsl_r(t30, t32, x6);
			}
			let t33 = bic_r(t19, t29);
			{
				x7 = bsl_r(t33, x8, x7);
			}
		}
		let t34 = add_r(x4, x5);
		let t35 = clt_r(x6, t34);
		let t36 = and_r(live, t35);
		let mut t37: [uint32x4_t; 8] = t35;
		if any(&t36) {
			let t38 = ix_on(t36, t5);
			let t39 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t38, 64);
			let t40 = b65_lls_p(l, lid0, t36, t39, x6, 1u32);
			let t41: [uint32x4_t; 8] = lo(t40);
			let t42 = ceq_r(t41, x2);
			t37 = bsl_r(t36, t42, t37);
		}
		res = bsl_r(live, t37, res);
		live = bic_r(live, live);
	}
	res
}

/// `runs_get`.
#[inline(always)]
unsafe fn b53_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x2);
	let t2 = splat(472u32);
	let t3 = add_r(t2, t1);
	let t4 = add_r(lo(x0), t3);
	let t5 = clt_r(t4, lo(x0));
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t5[r]));
	let t7 = cat_w(lo(t4), t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9: [uint32x4_t; 8] = hi(t7);
	let t10 = addrs(t8, t9, live);
	let mut t11 = [Z; 16];
	t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x3 = t11;
	let t12 = splat(376u32);
	let t13 = add_r(t12, x2);
	let t14 = add_r(lo(x0), t13);
	let t15 = clt_r(t14, lo(x0));
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t15[r]));
	let t17 = cat_w(lo(t14), t16);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19: [uint32x4_t; 8] = hi(t17);
	let t20 = addrs(t18, t19, live);
	let mut t21 = [Z; 8];
	t21 = ldj_u8(|j| (t20[j] as *const u8) as *const u8);
	let t22 = [Z; 8];
	let t23 = cne_r(t21, t22);
	let mut t24 = [Z; 16];
	let t25 = and_r(live, t23);
	let t26 = bic_r(live, t23);
	{
		let t27 = mul_r(t0, x1);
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
		let t38 = addrs(t36, t37, t25);
		let mut t39 = [Z; 16];
		t39 = ldj_u64(|j| (t38[j] as *const u8) as *const u8);
		t24 = bsl_w(t25, t39, t24);
	}
	{
		let t40 = splat(4u32);
		let t41 = mul_r(t40, x1);
		let t42 = add_r(lo(x3), t41);
		let t43 = clt_r(t42, lo(x3));
		let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t43[r]));
		let t45 = cat_w(lo(t42), t44);
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t45[r]));
		let t47 = clt_r(t46, lo(x0));
		let t48 = adc_r(hi(x0), hi(t45), t47);
		let t49 = cat_w(lo(t46), t48);
		let t50: [uint32x4_t; 8] = lo(t49);
		let t51: [uint32x4_t; 8] = hi(t49);
		let t52 = addrs(t50, t51, t26);
		let mut t53 = [Z; 8];
		t53 = ldj_u32(|j| (t52[j] as *const u8) as *const u8);
		let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(t53[r]))));
		let t55 = cat_w(lo(t53), lo(t54));
		t24 = bsl_w(t26, t55, t24);
	}
	res = t24;
	return res;
}

/// `src_item`.
#[inline]
unsafe fn b54_ai40lp7p1_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, mut x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x5: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x4_0 = [Z; 8];
	let mut x4_4 = [Z; 8];
	let mut x4_8 = [Z; 8];
	let mut x4_12 = [Z; 8];
	let mut x4_16 = [Z; 16];
	let mut x4_24 = [Z; 8];
	let mut x4_28 = [Z; 8];
	let mut x4_32 = [Z; 8];
	let mut x4_36 = [Z; 8];
	let mut x4_40 = [Z; 8];
	let mut x4_44 = [Z; 8];
	let mut x4_48 = [Z; 8];
	let mut x4_52 = [Z; 8];
	let mut x4_56 = [Z; 8];
	let mut x4_60 = [Z; 8];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x0b).wrapping_add((24u64) as usize) as *const u8, t3, 40);
	let t5 = b34_ll_p(l, lid0, live, t2, t4);
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 64);
	x4_0 = t8;
	let t9 = ix_on(live, t6);
	let t10 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t9, 64);
	x4_4 = t10;
	let t11 = ix_on(live, t6);
	let t12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t11, 64);
	x4_8 = t12;
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t13, 64);
	x4_12 = t14;
	let t15 = ix_on(live, t6);
	let t16 = ld_u64((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t15, 64);
	x4_16 = t16;
	let t17: [uint32x4_t; 8] = lo(x4_16);
	let t18: [uint32x4_t; 8] = hi(x4_16);
	let t19 = addrs(t17, t18, live);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(24) as *const u8, t20, 64);
	x4_24 = t21;
	let t22 = ix_on(live, t6);
	let t23 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(28) as *const u8, t22, 64);
	x4_28 = t23;
	let t24 = ix_on(live, t6);
	let t25 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(32) as *const u8, t24, 64);
	x4_32 = t25;
	let t26 = ix_on(live, t6);
	let t27 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(36) as *const u8, t26, 64);
	x4_36 = t27;
	let t28 = ix_on(live, t6);
	let t29 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(40) as *const u8, t28, 64);
	x4_40 = t29;
	let t30 = ix_on(live, t6);
	let t31 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(44) as *const u8, t30, 64);
	x4_44 = t31;
	let t32 = ix_on(live, t6);
	let t33 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(48) as *const u8, t32, 64);
	x4_48 = t33;
	let t34 = ix_on(live, t6);
	let t35 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(52) as *const u8, t34, 64);
	x4_52 = t35;
	let t36 = ix_on(live, t6);
	let t37 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(56) as *const u8, t36, 64);
	x4_56 = t37;
	let t38 = ix_on(live, t6);
	let t39 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(60) as *const u8, t38, 64);
	x4_60 = t39;
	x5 = 0u32;
	let mut t40 = live;
	loop {
		// Lanes part: each its own rounds.
		let t41 = splat(if true { u32::MAX } else { 0 });
		t40 = and_r(t40, t41);
		if !(any(&t40)) { break; }
		let t42 = sub_r(x4_36, x4_32);
		x6 = t42;
		let mut t43 = [[0u8; 64]; 32];
		let t44 = words8(x4_0);
		let t45 = words8(x4_4);
		let t46 = words8(x4_8);
		let t47 = words8(x4_12);
		let t48 = words16(x4_16);
		let t49 = words8(x4_24);
		let t50 = words8(x4_28);
		let t51 = words8(x4_32);
		let t52 = words8(x4_36);
		let t53 = words8(x4_40);
		let t54 = words8(x4_44);
		let t55 = words8(x4_48);
		let t56 = words8(x4_52);
		let t57 = words8(x4_56);
		let t58 = words8(x4_60);
		for j in 0..32 { (t43[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t44[j]); (t43[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t45[j]); (t43[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t46[j]); (t43[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t47[j]); (t43[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t48[32 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8)); (t43[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t49[j]); (t43[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t50[j]); (t43[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t51[j]); (t43[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t52[j]); (t43[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t53[j]); (t43[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t54[j]); (t43[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t55[j]); (t43[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t56[j]); (t43[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t57[j]); (t43[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t58[j]); }
		let t59 = b17_ai64_p(l, lid0, t40, (t43.as_ptr() as *const u8), 0u32);
		x7 = t59;
		let t60 = add_r(x6, x7);
		let t61 = clt_r(x1, t60);
		let t62 = ix_on(t40, t0);
		let t63 = ld_u32((x0b).wrapping_add((28u64) as usize) as *const u8, t62, 40);
		let t64 = splat((x5).wrapping_add(1u32));
		let t65 = ceq_r(t64, t63);
		let t66 = orr_r(t61, t65);
		let t67 = and_r(t40, t66);
		if any(&t67) {
			let t68 = cge_r(x1, x6);
			(*x3) = bsl_r(t67, t68, (*x3));
			let mut t69 = [Z; 8];
			let t70 = and_r(t67, (*x3));
			let t71 = bic_r(t67, (*x3));
			if any(&t70) {
				let t72 = b31_l_p(l, lid0, t70, x4_16);
				let t73 = add_r(t72, x1);
				let t74 = sub_r(t73, x6);
				let t75 = b65_lls_p(l, lid0, t70, x4_16, t74, 1u32);
				let t76: [uint32x4_t; 8] = lo(t75);
				t69 = bsl_r(t70, t76, t69);
			}
			{
				let t77 = add_r(x4_32, x1);
				t69 = bsl_r(t71, t77, t69);
			}
			(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t67, t69, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let mut t78 = [[0u8; 64]; 32];
			let t79 = words8(x4_0);
			let t80 = words8(x4_4);
			let t81 = words8(x4_8);
			let t82 = words8(x4_12);
			let t83 = words16(x4_16);
			let t84 = words8(x4_24);
			let t85 = words8(x4_28);
			let t86 = words8(x4_32);
			let t87 = words8(x4_36);
			let t88 = words8(x4_40);
			let t89 = words8(x4_44);
			let t90 = words8(x4_48);
			let t91 = words8(x4_52);
			let t92 = words8(x4_56);
			let t93 = words8(x4_60);
			for j in 0..32 { (t78[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t79[j]); (t78[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t80[j]); (t78[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t81[j]); (t78[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t82[j]); (t78[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t83[32 + j] as u64) << 32 | t83[j] as u64) as usize as *const u8)); (t78[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t84[j]); (t78[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t85[j]); (t78[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t86[j]); (t78[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t87[j]); (t78[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t88[j]); (t78[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t89[j]); (t78[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t90[j]); (t78[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t91[j]); (t78[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t92[j]); (t78[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t93[j]); }
			let t94 = words8(t67);
			for j in 0..32 { if t94[j] != 0 { res[j] = (((t78.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
			live = bic_r(live, t67);
		}
		let t95 = and_r(t40, live);
		if any(&t95) {
			let t96 = add_r(x6, x7);
			let t97 = sub_r(x1, t96);
			x1 = t97;
			let t98 = ix_on(t95, t0);
			let t99 = ld_u64(x0b as *const u8, t98, 40);
			let t100 = b34_ll_p(l, lid0, t95, t99, x4_40);
			let t101 = ix_on(t95, t6);
			let t102 = ld_u32((t100.as_ptr() as *const u8) as *const u8, t101, 64);
			x4_0 = t102;
			let t103 = ix_on(t95, t6);
			let t104 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(4) as *const u8, t103, 64);
			x4_4 = t104;
			let t105 = ix_on(t95, t6);
			let t106 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(8) as *const u8, t105, 64);
			x4_8 = t106;
			let t107 = ix_on(t95, t6);
			let t108 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(12) as *const u8, t107, 64);
			x4_12 = t108;
			let t109 = ix_on(t95, t6);
			let t110 = ld_u64((t100.as_ptr() as *const u8).wrapping_add(16) as *const u8, t109, 64);
			x4_16 = t110;
			let t111: [uint32x4_t; 8] = lo(x4_16);
			let t112: [uint32x4_t; 8] = hi(x4_16);
			let t113 = addrs(t111, t112, t95);
			let t114 = ix_on(t95, t6);
			let t115 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(24) as *const u8, t114, 64);
			x4_24 = t115;
			let t116 = ix_on(t95, t6);
			let t117 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(28) as *const u8, t116, 64);
			x4_28 = t117;
			let t118 = ix_on(t95, t6);
			let t119 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(32) as *const u8, t118, 64);
			x4_32 = t119;
			let t120 = ix_on(t95, t6);
			let t121 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(36) as *const u8, t120, 64);
			x4_36 = t121;
			let t122 = ix_on(t95, t6);
			let t123 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(40) as *const u8, t122, 64);
			x4_40 = t123;
			let t124 = ix_on(t95, t6);
			let t125 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(44) as *const u8, t124, 64);
			x4_44 = t125;
			let t126 = ix_on(t95, t6);
			let t127 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(48) as *const u8, t126, 64);
			x4_48 = t127;
			let t128 = ix_on(t95, t6);
			let t129 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(52) as *const u8, t128, 64);
			x4_52 = t129;
			let t130 = ix_on(t95, t6);
			let t131 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(56) as *const u8, t130, 64);
			x4_56 = t131;
			let t132 = ix_on(t95, t6);
			let t133 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(60) as *const u8, t132, 64);
			x4_60 = t133;
		}
		let t134 = and_r(t40, live);
		let t135 = x5;
		x5 = (x5).wrapping_add(1u32);
		t40 = and_r(t40, live);
	}
	res
}

/// `state_get`.
#[inline]
unsafe fn b55_llll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b50_lll_p(l, lid0, live, x0, x1, x2);
	let t1 = b34_ll_p(l, lid0, live, x0, t0);
	let t2 = b47_ai64ll_p(l, lid0, live, (t1.as_ptr() as *const u8), 0u32, x2, x3);
	res = t2;
	return res;
}

/// `span_at`.
#[inline(always)]
unsafe fn b56_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(!((x2).wrapping_sub(1u32)));
	let t1 = and_r(x1, t0);
	let t2 = add_r(lo(x0), x1);
	let t3 = clt_r(t2, lo(x0));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t3[r]));
	let t5 = cat_w(lo(t2), t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7: [uint32x4_t; 8] = hi(t5);
	let t8 = addrs(t6, t7, live);
	let mut t9 = [Z; 8];
	t9 = ldj_u32(|j| (t8[j] as *const u8) as *const u8);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(t9[r]))));
	let t11 = cat_w(lo(t9), lo(t10));
	let t12: u64 = ((((x2) as i64)) as u64);
	let t13 = splat((t12) as u32);
	let t14 = splat(((t12) >> 32) as u32);
	let t15 = mulhi_r(lo(t11), t13);
	let t16 = mul_r(lo(t11), t13);
	let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t15[r], t11[r], t14[r]), t13[r], t11[(r + 8)]));
	let t18 = cat_w(t16, t17);
	let t19 = add_r(t1, lo(t18));
	let t20 = clt_r(t19, t1);
	let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(Z, t18[(r + 8)], t20[r]));
	let t22 = cat_w(lo(t19), t21);
	let t23: [uint32x4_t; 8] = lo(t22);
	res = t23;
	return res;
}

/// `clif_rows_get`.
#[inline(always)]
unsafe fn b57_ssss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64, x2: u32, x3: u32) -> [uint32x4_t; 16] {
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
	let t0 = b66_sss_f(l, lid0, x0, x4, x6);
	x8 = t0;
	let t1 = splat64(((x0) as usize as u64));
	let t2 = splat64(x8);
	let t3 = splat(x7);
	let t4 = splat(x5);
	let t5 = b67_llll_p(l, lid0, splat(u32::MAX), t1, t2, t3, t4);
	x9 = t5;
	res = x9;
	return res;
}

/// `clif_rows_get`.
#[inline(always)]
unsafe fn b57_llll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t16 = b66_lll_p(l, lid0, live, x0, x4, x6);
	x8 = t16;
	let t17 = b67_llll_p(l, lid0, live, x0, x8, x7, x5);
	x9 = t17;
	res = x9;
	return res;
}

/// `clif_rows_get`.
#[inline(always)]
unsafe fn b57_lal1ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t16[r]));
	let t18 = clt_r(t17, lo(x0));
	let t19 = adc_r(hi(x0), hi(t16), t18);
	let t20 = cat_w(lo(t17), t19);
	let t21: [uint32x4_t; 8] = lo(t20);
	let t22: [uint32x4_t; 8] = hi(t20);
	let t23 = addrs(t21, t22, live);
	let mut t24 = [Z; 8];
	t24 = ldj_u32(|j| (t23[j] as *const u8) as *const u8);
	x7 = t24;
	let t25 = b66_lll_p(l, lid0, live, x0, x4, x6);
	x8 = t25;
	let t26 = b67_llll_p(l, lid0, live, x0, x8, x7, x5);
	x9 = t26;
	res = x9;
	return res;
}

/// `clif_rows_len`.
#[inline(always)]
unsafe fn b58_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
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

/// `desc_row`.
#[inline(always)]
unsafe fn b59_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x2 = [Z; 16];
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 16];
	let mut x6 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x0);
	let t1: [uint32x4_t; 8] = hi(x0);
	let t2 = addrs(t0, t1, live);
	let mut t3 = [Z; 16];
	t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x2 = t3;
	let t4: u64 = 8u64;
	let t5 = splat((t4) as u32);
	let t6 = add_r(lo(x0), t5);
	let t7 = clt_r(t6, lo(x0));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t7[r]));
	let t9 = cat_w(lo(t6), t8);
	let t10: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((8u64) as u64 as usize));
	x3 = t9;
	let t11: [uint32x4_t; 8] = lo(x3);
	let t12: [uint32x4_t; 8] = hi(x3);
	let t13 = addrs(t11, t12, live);
	let t14 = splat64(0u64);
	x4 = t14;
	x5 = x2;
	let mut t15 = live;
	loop {
		let t16 = bits(&t15);
		if t16.count_ones() <= 2 {
			let mut t17 = t16;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = words8(x1);
				let mut x1_j: u32 = t18[j];
				let t19 = words16(x3);
				let mut x3_j: *const u8 = (((t19[32 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8);
				let t20 = words16(x4);
				let mut x4_j: u64 = ((t20[32 + j] as u64) << 32 | t20[j] as u64);
				let t21 = words16(x5);
				let mut x5_j: u64 = ((t21[32 + j] as u64) << 32 | t21[j] as u64);
				let t22 = words16(x6);
				let mut x6_j: u64 = ((t22[32 + j] as u64) << 32 | t22[j] as u64);
				loop {
					if !(((x4_j) < (x5_j))) { break; }
					x6_j = ((x4_j).wrapping_add(x5_j)).checked_div(2u64).unwrap_or(0);
					if (((x3_j.wrapping_add((x6_j).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1_j)) {
						x4_j = (x6_j).wrapping_add(1u64);
					} else {
						x5_j = x6_j;
					}
				}
				let mut t23 = words16(x4);
				t23[j] = x4_j as u32;
				t23[32 + j] = (x4_j as u64 >> 32) as u32;
				x4 = regs16(t23);
				let mut t24 = words16(x5);
				t24[j] = x5_j as u32;
				t24[32 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs16(t24);
				let mut t25 = words16(x6);
				t25[j] = x6_j as u32;
				t25[32 + j] = (x6_j as u64 >> 32) as u32;
				x6 = regs16(t25);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x4[r], x4[(r + 8)], x5[r], x5[(r + 8)]));
		t15 = and_r(t15, t26);
		if !(any(&t15)) { break; }
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x4[r], x5[r]));
		let t28 = clt_r(t27, lo(x4));
		let t29 = adc_r(hi(x4), hi(x5), t28);
		let t30 = cat_w(lo(t27), t29);
		let t31: u64 = 2u64;
		let t32 = splat((t31) as u32);
		let (mut t33xl, mut t33xh, mut t33yl, mut t33yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t33xl.as_mut_ptr().add(0), t30[0]); vst1q_u32(t33xh.as_mut_ptr().add(0), t30[8]); vst1q_u32(t33yl.as_mut_ptr().add(0), t32[0]); vst1q_u32(t33yh.as_mut_ptr().add(0), Z);
		vst1q_u32(t33xl.as_mut_ptr().add(4), t30[1]); vst1q_u32(t33xh.as_mut_ptr().add(4), t30[9]); vst1q_u32(t33yl.as_mut_ptr().add(4), t32[1]); vst1q_u32(t33yh.as_mut_ptr().add(4), Z);
		vst1q_u32(t33xl.as_mut_ptr().add(8), t30[2]); vst1q_u32(t33xh.as_mut_ptr().add(8), t30[10]); vst1q_u32(t33yl.as_mut_ptr().add(8), t32[2]); vst1q_u32(t33yh.as_mut_ptr().add(8), Z);
		vst1q_u32(t33xl.as_mut_ptr().add(12), t30[3]); vst1q_u32(t33xh.as_mut_ptr().add(12), t30[11]); vst1q_u32(t33yl.as_mut_ptr().add(12), t32[3]); vst1q_u32(t33yh.as_mut_ptr().add(12), Z);
		vst1q_u32(t33xl.as_mut_ptr().add(16), t30[4]); vst1q_u32(t33xh.as_mut_ptr().add(16), t30[12]); vst1q_u32(t33yl.as_mut_ptr().add(16), t32[4]); vst1q_u32(t33yh.as_mut_ptr().add(16), Z);
		vst1q_u32(t33xl.as_mut_ptr().add(20), t30[5]); vst1q_u32(t33xh.as_mut_ptr().add(20), t30[13]); vst1q_u32(t33yl.as_mut_ptr().add(20), t32[5]); vst1q_u32(t33yh.as_mut_ptr().add(20), Z);
		vst1q_u32(t33xl.as_mut_ptr().add(24), t30[6]); vst1q_u32(t33xh.as_mut_ptr().add(24), t30[14]); vst1q_u32(t33yl.as_mut_ptr().add(24), t32[6]); vst1q_u32(t33yh.as_mut_ptr().add(24), Z);
		vst1q_u32(t33xl.as_mut_ptr().add(28), t30[7]); vst1q_u32(t33xh.as_mut_ptr().add(28), t30[15]); vst1q_u32(t33yl.as_mut_ptr().add(28), t32[7]); vst1q_u32(t33yh.as_mut_ptr().add(28), Z);
		for j in 0..32 { let q = (((t33xh[j] as u64) << 32 | t33xl[j] as u64) as u64).checked_div(((t33yh[j] as u64) << 32 | t33yl[j] as u64) as u64).unwrap_or(0) as u64; t33xl[j] = q as u32; t33xh[j] = (q >> 32) as u32; }
		let t34: [uint32x4_t; 8] = [vld1q_u32(t33xl.as_ptr().add(0)), vld1q_u32(t33xl.as_ptr().add(4)), vld1q_u32(t33xl.as_ptr().add(8)), vld1q_u32(t33xl.as_ptr().add(12)), vld1q_u32(t33xl.as_ptr().add(16)), vld1q_u32(t33xl.as_ptr().add(20)), vld1q_u32(t33xl.as_ptr().add(24)), vld1q_u32(t33xl.as_ptr().add(28))];
		let t35: [uint32x4_t; 8] = [vld1q_u32(t33xh.as_ptr().add(0)), vld1q_u32(t33xh.as_ptr().add(4)), vld1q_u32(t33xh.as_ptr().add(8)), vld1q_u32(t33xh.as_ptr().add(12)), vld1q_u32(t33xh.as_ptr().add(16)), vld1q_u32(t33xh.as_ptr().add(20)), vld1q_u32(t33xh.as_ptr().add(24)), vld1q_u32(t33xh.as_ptr().add(28))];
		let t36 = cat_w(t34, t35);
		x6 = t36;
		let t37: u64 = 32u64;
		let t38 = splat((t37) as u32);
		let t39 = mulhi_r(lo(x6), t38);
		let t40 = mul_r(lo(x6), t38);
		let t41 = mla_r(t39, t38, hi(x6));
		let t42 = cat_w(t40, t41);
		let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x3[r], t42[r]));
		let t44 = clt_r(t43, lo(x3));
		let t45 = adc_r(hi(x3), hi(t42), t44);
		let t46 = cat_w(lo(t43), t45);
		let t47: [uint32x4_t; 8] = lo(t46);
		let t48: [uint32x4_t; 8] = hi(t46);
		let t49 = addrs(t47, t48, t15);
		let mut t50 = [Z; 8];
		t50 = ldj_u32(|j| (t49[j] as *const u8) as *const u8);
		let t51 = clt_r(t50, x1);
		let t52 = and_r(t15, t51);
		{
			let t53: u64 = 1u64;
			let t54 = splat((t53) as u32);
			let t55 = add_r(lo(x6), t54);
			let t56 = clt_r(t55, lo(x6));
			let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x6[(r + 8)], Z, t56[r]));
			let t58 = cat_w(lo(t55), t57);
			x4 = bsl_w(t52, t58, x4);
		}
		let t59 = bic_r(t15, t51);
		{
			x5 = bsl_w(t59, x6, x5);
		}
	}
	let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x4[r], x4[(r + 8)], x2[r], x2[(r + 8)]));
	let t61: u64 = 32u64;
	let t62 = splat((t61) as u32);
	let t63 = mulhi_r(lo(x4), t62);
	let t64 = mul_r(lo(x4), t62);
	let t65 = mla_r(t63, t62, hi(x4));
	let t66 = cat_w(t64, t65);
	let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x3[r], t66[r]));
	let t68 = clt_r(t67, lo(x3));
	let t69 = adc_r(hi(x3), hi(t66), t68);
	let t70 = cat_w(lo(t67), t69);
	let t71: [uint32x4_t; 8] = lo(t70);
	let t72: [uint32x4_t; 8] = hi(t70);
	let t73 = addrs(t71, t72, live);
	let mut t74 = [Z; 8];
	t74 = ldj_u32(|j| (t73[j] as *const u8) as *const u8);
	let t75 = ceq_r(t74, x1);
	let t76 = and_r(t60, t75);
	let mut t77 = [Z; 16];
	let t78 = and_r(live, t76);
	let t79 = bic_r(live, t76);
	{
		let t80: u64 = 32u64;
		let t81 = splat((t80) as u32);
		let t82 = mulhi_r(lo(x4), t81);
		let t83 = mul_r(lo(x4), t81);
		let t84 = mla_r(t82, t81, hi(x4));
		let t85 = cat_w(t83, t84);
		let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x3[r], t85[r]));
		let t87 = clt_r(t86, lo(x3));
		let t88 = adc_r(hi(x3), hi(t85), t87);
		let t89 = cat_w(lo(t86), t88);
		t77 = bsl_w(t78, t89, t77);
	}
	{
		t77 = bsl_w(t79, t14, t77);
	}
	res = t77;
	return res;
}

/// `layer_get`.
#[inline(always)]
unsafe fn b60_ai64ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 64);
	b62_ls_p(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	let t5 = b65_lls_p(l, lid0, live, t4, x1, x2);
	res = t5;
	return res;
}

/// `src_get`.
#[inline(always)]
unsafe fn b61_ai40ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 40);
	let t3: u64 = 0u64;
	let t4 = splat((t3) as u32);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t2[r], t2[(r + 8)], t4[r], Z));
	let t6 = mvn_r(t5);
	let t7 = and_r(live, t6);
	if any(&t7) {
		let t8 = ix_on(t7, t0);
		let t9 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t8, 40);
		let t10 = b68_lls_p(l, lid0, t7, t9, x1, x2);
		res = bsl_w(t7, t10, res);
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t11 = b54_ai40lp7p1_p(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t12 = [Z; 16];
		let t13 = and_r(live, x4);
		let t14 = bic_r(live, x4);
		if any(&t13) {
			let t15 = ix_on(t13, t0);
			let t16 = ld_u64(x0b as *const u8, t15, 40);
			let t17 = ix_on(t13, t0);
			let t18 = ld_u32((x0b).wrapping_add((24u64) as usize) as *const u8, t17, 40);
			let t19 = b69_llls_p(l, lid0, t13, t16, t18, x3, x2);
			t12 = bsl_w(t13, t19, t12);
		}
		if any(&t14) {
			let t20 = b60_ai64ls_p(l, lid0, t14, (t11.as_ptr() as *const u8), 0u32, x3, x2);
			t12 = bsl_w(t14, t20, t12);
		}
		res = bsl_w(live, t12, res);
		live = bic_r(live, live);
	}
	res
}

/// `delta_touch`.
#[inline(always)]
unsafe fn b62_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: u64 = 0u64;
	let t1 = splat((t0) as u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x0[r], x0[(r + 8)], t1[r], Z));
	let t3 = mvn_r(t2);
	let t4 = and_r(live, t3);
	{
		let t5 = b70_ls_p(l, lid0, t4, x0, x1);
	}
}

/// `rel_get`.
#[inline(always)]
unsafe fn b63_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b71_lslls_p(l, lid0, live, x0, 0u64, x1, x2, 0u64);
	res = t0;
	return res;
}

/// `layer_part`.
#[inline(always)]
unsafe fn b64_ai64l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 64);
	let t3 = b31_l_p(l, lid0, live, t2);
	x2 = t3;
	let t4 = ix_on(live, t0);
	let t5 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t4, 64);
	let t6 = b32_l_p(l, lid0, live, t5);
	x3 = t6;
	x4 = x3;
	let mut t7 = live;
	loop {
		// Lanes part: each its own rounds.
		let t8 = clt_r(x2, x3);
		t7 = and_r(t7, t8);
		if !(any(&t7)) { break; }
		let t9 = add_r(x2, x3);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t9[r], vdupq_n_s32(-1)));
		x5 = t10;
		let t11 = ix_on(t7, t0);
		let t12 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t11, 64);
		let t13 = b65_lls_p(l, lid0, t7, t12, x5, 0u32);
		let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64sq_u32(t13[r], t13[(r + 8)], x1[r], x1[(r + 8)]));
		let t15 = and_r(t7, t14);
		{
			let t16 = splat(1u32);
			let t17 = add_r(x5, t16);
			x2 = bsl_r(t15, t17, x2);
		}
		let t18 = bic_r(t7, t14);
		{
			x3 = bsl_r(t18, x5, x3);
		}
	}
	let t19 = clt_r(x2, x4);
	let t20 = and_r(live, t19);
	let mut t21: [uint32x4_t; 8] = t19;
	if any(&t20) {
		let t22 = ix_on(t20, t0);
		let t23 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t22, 64);
		let t24 = b65_lls_p(l, lid0, t20, t23, x2, 0u32);
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t24[r], t24[(r + 8)], x1[r], x1[(r + 8)]));
		t21 = bsl_r(t20, t25, t21);
	}
	let mut t26 = [Z; 8];
	let t27 = and_r(live, t21);
	let t28 = bic_r(live, t21);
	{
		t26 = bsl_r(t27, x2, t26);
	}
	{
		let t29 = splat(4294967295u32);
		t26 = bsl_r(t28, t29, t26);
	}
	res = t26;
	return res;
}

/// `rel_get`.
#[inline(always)]
unsafe fn b65_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat(x2);
	let t1 = b71_lslls_p(l, lid0, live, x0, 0u64, x1, t0, 0u64);
	res = t1;
	return res;
}

/// `clif_rows_col`.
#[inline(always)]
unsafe fn b66_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64, x2: u32) -> u64 {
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
unsafe fn b66_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
unsafe fn b67_llll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t18 = b72_l_p(l, lid0, live, x24);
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
	let t131 = and_r(live, t130);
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
		let t143 = b73_lll_p(l, lid0, t131, x0, x44, x45);
		x46 = t143;
		x47 = x46;
		x9 = bsl_w(t131, x47, x9);
	}
	let t144 = bic_r(live, t130);
	if any(&t144) {
		let t145: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x4[r]));
		let t146 = clt_r(t145, lo(x0));
		let t147 = adc_r(hi(x0), hi(x4), t146);
		let t148 = cat_w(lo(t145), t147);
		let t149: [uint32x4_t; 8] = lo(t148);
		let t150: [uint32x4_t; 8] = hi(t148);
		let t151 = addrs(t149, t150, t144);
		let mut t152 = [Z; 8];
		t152 = ldj_u32(|j| (t151[j] as *const u8) as *const u8);
		x48 = t152;
		let t153 = b74_llll_p(l, lid0, t144, x0, x4, x5, x6);
		x10 = bsl_w(t144, t153, x10);
		let t154 = splat(4u32);
		let t155 = ceq_r(x48, t154);
		let t156: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t155[r]));
		x49 = t156;
		let t157 = cne_r(x49, t129);
		let t158 = and_r(t144, t157);
		if any(&t158) {
			let t159: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x10[r]));
			let t160 = clt_r(t159, lo(x0));
			let t161 = adc_r(hi(x0), hi(x10), t160);
			let t162 = cat_w(lo(t159), t161);
			let t163: [uint32x4_t; 8] = lo(t162);
			let t164: [uint32x4_t; 8] = hi(t162);
			let t165 = addrs(t163, t164, t158);
			let mut t166 = [Z; 8];
			t166 = ldj_u32(|j| (t165[j] as *const u8) as *const u8);
			x12 = bsl_r(t158, t166, x12);
			let t167 = cat_w(lo(x12), [Z; 8]);
			x13 = bsl_w(t158, t167, x13);
			let t168: u64 = 4u64;
			let t169 = splat((t168) as u32);
			let t170 = add_r(lo(x4), t169);
			let t171 = clt_r(t170, lo(x4));
			let t172: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t171[r]));
			let t173 = cat_w(lo(t170), t172);
			let t174: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t173[r]));
			let t175 = clt_r(t174, lo(x0));
			let t176 = adc_r(hi(x0), hi(t173), t175);
			let t177 = cat_w(lo(t174), t176);
			let t178: [uint32x4_t; 8] = lo(t177);
			let t179: [uint32x4_t; 8] = hi(t177);
			let t180 = addrs(t178, t179, t158);
			let mut t181 = [Z; 8];
			t181 = ldj_u32(|j| (t180[j] as *const u8) as *const u8);
			x14 = bsl_r(t158, t181, x14);
			let t182 = ceq_r(x14, t1);
			let t183: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t182[r]));
			x50 = t183;
			let t184 = cne_r(x50, t129);
			let t185 = and_r(t158, t184);
			if any(&t185) {
				x51 = x13;
				x15 = bsl_w(t185, x51, x15);
			}
			let t186 = bic_r(t158, t184);
			if any(&t186) {
				let t187 = splat(((18446744071562067968u64) as u32));
				let t188 = ceq_r(x14, t187);
				let t189: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t188[r]));
				x52 = t189;
				let t190 = cne_r(x52, t129);
				let t191 = and_r(t186, t190);
				if any(&t191) {
					let t192: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x12[r]))));
					let t193 = cat_w(lo(x12), lo(t192));
					x53 = t193;
					x54 = x53;
					x16 = bsl_w(t191, x54, x16);
				}
				let t194 = bic_r(t186, t190);
				if any(&t194) {
					let t195: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x14[r]))));
					let t196 = cat_w(lo(x14), lo(t195));
					x55 = t196;
					let t197: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x55[r]));
					let t198: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x55[(r + 8)]), vshrq_n_u32::<29>(x55[r])));
					let t199 = cat_w(t197, t198);
					x56 = t199;
					let t200: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x4[r], x56[r]));
					let t201 = clt_r(t200, lo(x4));
					let t202 = adc_r(hi(x4), hi(x56), t201);
					let t203 = cat_w(lo(t200), t202);
					x17 = bsl_w(t194, t203, x17);
					let t204: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x17[r]));
					let t205 = clt_r(t204, lo(x0));
					let t206 = adc_r(hi(x0), hi(x17), t205);
					let t207 = cat_w(lo(t204), t206);
					let t208: [uint32x4_t; 8] = lo(t207);
					let t209: [uint32x4_t; 8] = hi(t207);
					let t210 = addrs(t208, t209, t194);
					let mut t211 = [Z; 8];
					t211 = ldj_u32(|j| (t210[j] as *const u8) as *const u8);
					x57 = t211;
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					let t212 = splat(x59);
					x18 = bsl_r(t194, t212, x18);
					x19 = bsl_r(t194, x60, x19);
					let mut t213 = t194;
					let mut t214 = [Z; 8];
					loop {
						// Lanes part: each its own rounds.
						let t215 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
						t213 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t213[r], t214[r]), t215[r]));
						if !(any(&t213)) { break; }
						let mut t216 = [Z; 8];
						let t217 = clt_r(x18, x19);
						let t218: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t217[r]));
						x61 = t218;
						let t219 = cne_r(x61, t129);
						let t220 = and_r(t213, t219);
						if any(&t220) {
							let t221 = sub_r(x19, x18);
							x62 = t221;
							let t222: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32(((1u32) & 31) as i32))));
							x63 = t222;
							let t223 = add_r(x18, x63);
							x64 = t223;
							let t224 = cat_w(lo(x64), [Z; 8]);
							x65 = t224;
							let t225: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x65[r]));
							let t226: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x65[(r + 8)]), vshrq_n_u32::<29>(x65[r])));
							let t227 = cat_w(t225, t226);
							x66 = t227;
							let t228: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x17[r], x66[r]));
							let t229 = clt_r(t228, lo(x17));
							let t230 = adc_r(hi(x17), hi(x66), t229);
							let t231 = cat_w(lo(t228), t230);
							x67 = t231;
							let t232: u64 = 8u64;
							let t233 = splat((t232) as u32);
							let t234 = add_r(lo(x67), t233);
							let t235 = clt_r(t234, lo(x67));
							let t236: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x67[(r + 8)], Z, t235[r]));
							let t237 = cat_w(lo(t234), t236);
							let t238: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t237[r]));
							let t239 = clt_r(t238, lo(x0));
							let t240 = adc_r(hi(x0), hi(t237), t239);
							let t241 = cat_w(lo(t238), t240);
							let t242: [uint32x4_t; 8] = lo(t241);
							let t243: [uint32x4_t; 8] = hi(t241);
							let t244 = addrs(t242, t243, t220);
							let mut t245 = [Z; 8];
							t245 = ldj_u32(|j| (t244[j] as *const u8) as *const u8);
							x68 = t245;
							let t246 = cle_r(x68, x6);
							let t247: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t246[r]));
							x69 = t247;
							let t248 = splat(1u32);
							let t249 = add_r(x64, t248);
							x70 = t249;
							let t250 = cne_r(x69, t129);
							let mut t251 = [Z; 8];
							let t252 = and_r(t220, t250);
							let t253 = bic_r(t220, t250);
							{
								t251 = bsl_r(t252, x70, t251);
							}
							{
								t251 = bsl_r(t253, x18, t251);
							}
							x71 = t251;
							let t254 = cne_r(x69, t129);
							let mut t255 = [Z; 8];
							let t256 = and_r(t220, t254);
							let t257 = bic_r(t220, t254);
							{
								t255 = bsl_r(t256, x19, t255);
							}
							{
								t255 = bsl_r(t257, x64, t255);
							}
							x72 = t255;
							x73 = x71;
							x74 = x72;
							x18 = bsl_r(t220, x73, x18);
							x19 = bsl_r(t220, x74, x19);
							t216 = orr_r(t216, t220);
						}
						let t258 = bic_r(t213, t219);
						if any(&t258) {
							x75 = x18;
							x20 = bsl_r(t258, x75, x20);
							t214 = orr_r(t214, t258);
						}
					}
					let t259 = and_r(t194, live);
					if any(&t259) {
						let t260 = cat_w(lo(x20), [Z; 8]);
						x76 = t260;
						let t261: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x76[r]));
						let t262: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x76[(r + 8)]), vshrq_n_u32::<29>(x76[r])));
						let t263 = cat_w(t261, t262);
						x77 = t263;
						let t264: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x17[r], x77[r]));
						let t265 = clt_r(t264, lo(x17));
						let t266 = adc_r(hi(x17), hi(x77), t265);
						let t267 = cat_w(lo(t264), t266);
						x78 = t267;
						let t268: u64 = 4u64;
						let t269 = splat((t268) as u32);
						let t270 = add_r(lo(x78), t269);
						let t271 = clt_r(t270, lo(x78));
						let t272: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x78[(r + 8)], Z, t271[r]));
						let t273 = cat_w(lo(t270), t272);
						let t274: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t273[r]));
						let t275 = clt_r(t274, lo(x0));
						let t276 = adc_r(hi(x0), hi(t273), t275);
						let t277 = cat_w(lo(t274), t276);
						let t278: [uint32x4_t; 8] = lo(t277);
						let t279: [uint32x4_t; 8] = hi(t277);
						let t280 = addrs(t278, t279, t259);
						let mut t281 = [Z; 8];
						t281 = ldj_u32(|j| (t280[j] as *const u8) as *const u8);
						x79 = t281;
						let t282 = cat_w(lo(x79), [Z; 8]);
						x80 = t282;
						let t283 = cat_w([Z; 8], lo(x80));
						x81 = t283;
						let t284: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x81[r], x13[r]));
						let t285: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x81[(r + 8)], x13[(r + 8)]));
						let t286 = cat_w(t284, t285);
						x82 = t286;
						x83 = x82;
						x16 = bsl_w(t259, x83, x16);
					}
				}
				let t287 = and_r(t186, live);
				if any(&t287) {
					x84 = x16;
					x15 = bsl_w(t287, x84, x15);
				}
			}
			let t288 = and_r(t158, live);
			if any(&t288) {
				x85 = x15;
				x11 = bsl_w(t288, x85, x11);
			}
		}
		let t289 = bic_r(t144, t157);
		if any(&t289) {
			let t290: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x10[r]));
			let t291 = clt_r(t290, lo(x0));
			let t292 = adc_r(hi(x0), hi(x10), t291);
			let t293 = cat_w(lo(t290), t292);
			let t294: [uint32x4_t; 8] = lo(t293);
			let t295: [uint32x4_t; 8] = hi(t293);
			let t296 = addrs(t294, t295, t289);
			let mut t297 = [Z; 16];
			t297 = ldj_u64(|j| (t296[j] as *const u8) as *const u8);
			x86 = t297;
			x87 = x86;
			x11 = bsl_w(t289, x87, x11);
		}
		let t298 = and_r(t144, live);
		if any(&t298) {
			x88 = x11;
			x9 = bsl_w(t298, x88, x9);
		}
	}
	if any(&live) {
		res = bsl_w(live, x9, res);
		live = bic_r(live, live);
	}
	res
}

/// `runs_get`.
#[inline(always)]
unsafe fn b68_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0: u64 = (((472u32).wrapping_add((8u32).wrapping_mul(x2))) as u64);
	let t1 = splat((t0) as u32);
	let t2 = splat(((t0) >> 32) as u32);
	let t3 = add_r(lo(x0), t1);
	let t4 = clt_r(t3, lo(x0));
	let t5 = adc_r(hi(x0), t2, t4);
	let t6 = cat_w(lo(t3), t5);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8: [uint32x4_t; 8] = hi(t6);
	let t9 = addrs(t7, t8, live);
	let mut t10 = [Z; 16];
	t10 = ldj_u64(|j| (t9[j] as *const u8) as *const u8);
	x3 = t10;
	let t11: u64 = (((376u32).wrapping_add(x2)) as u64);
	let t12 = splat((t11) as u32);
	let t13 = splat(((t11) >> 32) as u32);
	let t14 = add_r(lo(x0), t12);
	let t15 = clt_r(t14, lo(x0));
	let t16 = adc_r(hi(x0), t13, t15);
	let t17 = cat_w(lo(t14), t16);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19: [uint32x4_t; 8] = hi(t17);
	let t20 = addrs(t18, t19, live);
	let mut t21 = [Z; 8];
	t21 = ldj_u8(|j| (t20[j] as *const u8) as *const u8);
	let t22 = [Z; 8];
	let t23 = cne_r(t21, t22);
	let mut t24 = [Z; 16];
	let t25 = and_r(live, t23);
	let t26 = bic_r(live, t23);
	{
		let t27 = splat(8u32);
		let t28 = mul_r(t27, x1);
		let t29 = add_r(lo(x3), t28);
		let t30 = clt_r(t29, lo(x3));
		let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t30[r]));
		let t32 = cat_w(lo(t29), t31);
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t32[r]));
		let t34 = clt_r(t33, lo(x0));
		let t35 = adc_r(hi(x0), hi(t32), t34);
		let t36 = cat_w(lo(t33), t35);
		let t37: [uint32x4_t; 8] = lo(t36);
		let t38: [uint32x4_t; 8] = hi(t36);
		let t39 = addrs(t37, t38, t25);
		let mut t40 = [Z; 16];
		t40 = ldj_u64(|j| (t39[j] as *const u8) as *const u8);
		t24 = bsl_w(t25, t40, t24);
	}
	{
		let t41 = splat(4u32);
		let t42 = mul_r(t41, x1);
		let t43 = add_r(lo(x3), t42);
		let t44 = clt_r(t43, lo(x3));
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t44[r]));
		let t46 = cat_w(lo(t43), t45);
		let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t46[r]));
		let t48 = clt_r(t47, lo(x0));
		let t49 = adc_r(hi(x0), hi(t46), t48);
		let t50 = cat_w(lo(t47), t49);
		let t51: [uint32x4_t; 8] = lo(t50);
		let t52: [uint32x4_t; 8] = hi(t50);
		let t53 = addrs(t51, t52, t26);
		let mut t54 = [Z; 8];
		t54 = ldj_u32(|j| (t53[j] as *const u8) as *const u8);
		let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(t54[r]))));
		let t56 = cat_w(lo(t54), lo(t55));
		t24 = bsl_w(t26, t56, t24);
	}
	res = t24;
	return res;
}

/// `state_get`.
#[inline]
unsafe fn b69_llls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b50_lll_p(l, lid0, live, x0, x1, x2);
	let t1 = b34_ll_p(l, lid0, live, x0, t0);
	let t2 = b60_ai64ls_p(l, lid0, live, (t1.as_ptr() as *const u8), 0u32, x2, x3);
	res = t2;
	return res;
}

/// `ukl_atomic_add`.
#[inline(always)]
unsafe fn b70_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let mut t1 = [0u32; 32];
	let t2 = words8(live);
	for j in 0..32 { if t2[j] != 0 { t1[j] = AtomicU32::from_ptr(((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32)).fetch_add((x1 as u32), Relaxed) as u32; } }
	return res;
}

/// `clif_rel_get`.
#[inline(always)]
unsafe fn b71_lslls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u64) -> [uint32x4_t; 16] {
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
	let t20 = and_r(live, t19);
	if any(&t20) {
		x16 = x5;
		let t21 = splat64(x16);
		x10 = bsl_w(t20, t21, x10);
		let mut t22 = t20;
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
			let t64 = and_r(t22, t63);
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
				let t77 = addrs(t75, t76, t64);
				let mut t78 = [Z; 8];
				t78 = ldj_u32(|j| (t77[j] as *const u8) as *const u8);
				x21 = t78;
				let t79 = splat(64u32);
				let t80 = and_r(x21, t79);
				x22 = t80;
				let t81 = cne_r(x22, t0);
				let mut t82 = [Z; 16];
				let t83 = and_r(t64, t81);
				let t84 = bic_r(t64, t81);
				{
					let t85 = splat64(x8);
					t82 = bsl_w(t83, t85, t82);
				}
				{
					t82 = bsl_w(t84, x10, t82);
				}
				x23 = t82;
				let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x23[r], x13[r]));
				let t87 = clt_r(t86, lo(x23));
				let t88 = adc_r(hi(x23), hi(x13), t87);
				let t89 = cat_w(lo(t86), t88);
				x24 = t89;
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
				let t102 = addrs(t100, t101, t64);
				let mut t103 = [Z; 16];
				t103 = ldj_u64(|j| (t102[j] as *const u8) as *const u8);
				x25 = t103;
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
				let t116 = addrs(t114, t115, t64);
				let mut t117 = [Z; 8];
				t117 = ldj_u32(|j| (t116[j] as *const u8) as *const u8);
				x26 = t117;
				let t118: u64 = 0u64;
				let t119 = splat((t118) as u32);
				let t120: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x25[r], x25[(r + 8)], t119[r], Z));
				let t121 = mvn_r(t120);
				let t122: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t121[r]));
				x27 = t122;
				let t123 = clt_r(x6, x26);
				let t124: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t123[r]));
				x28 = t124;
				let t125 = and_r(x27, x28);
				let t126: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t125[r], vdupq_n_u32(255)));
				x29 = t126;
				let t127: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x10[r], x25[r]));
				let t128 = clt_r(t127, lo(x10));
				let t129 = adc_r(hi(x10), hi(x25), t128);
				let t130 = cat_w(lo(t127), t129);
				x30 = t130;
				let t131 = cne_r(x29, t18);
				let mut t132 = [Z; 16];
				let t133 = and_r(t64, t131);
				let t134 = bic_r(t64, t131);
				{
					t132 = bsl_w(t133, x30, t132);
				}
				{
					t132 = bsl_w(t134, x24, t132);
				}
				x31 = t132;
				x32 = x31;
				x10 = bsl_w(t64, x32, x10);
				t25 = orr_r(t25, t64);
			}
			let t135 = bic_r(t22, t63);
			if any(&t135) {
				x33 = x10;
				x34 = x17;
				x11 = bsl_w(t135, x33, x11);
				x12 = bsl_r(t135, x34, x12);
				t23 = orr_r(t23, t135);
			}
		}
		let t136 = and_r(t20, live);
		if any(&t136) {
			let t137 = sub_r(x6, x12);
			x35 = t137;
			let t138: u64 = 40u64;
			let t139 = splat((t138) as u32);
			let t140 = add_r(lo(x11), t139);
			let t141 = clt_r(t140, lo(x11));
			let t142: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t141[r]));
			let t143 = cat_w(lo(t140), t142);
			x36 = t143;
			let t144 = b57_llll_p(l, lid0, t136, x0, x36, x35, x7);
			x37 = t144;
			x38 = x37;
			x9 = bsl_w(t136, x38, x9);
		}
	}
	let t145 = bic_r(live, t19);
	if any(&t145) {
		let t146: u64 = (x5).wrapping_add(8u64);
		let t147 = splat((t146) as u32);
		let t148 = splat(((t146) >> 32) as u32);
		let t149 = add_r(lo(x0), t147);
		let t150 = clt_r(t149, lo(x0));
		let t151 = adc_r(hi(x0), t148, t150);
		let t152 = cat_w(lo(t149), t151);
		let t153: [uint32x4_t; 8] = lo(t152);
		let t154: [uint32x4_t; 8] = hi(t152);
		let t155 = addrs(t153, t154, t145);
		let mut t156 = [Z; 8];
		t156 = ldj_u32(|j| (t155[j] as *const u8) as *const u8);
		x39 = t156;
		let t157 = sub_r(x6, x39);
		x40 = t157;
		x41 = (x5).wrapping_add(40u64);
		let t158 = b75_lsll_p(l, lid0, t145, x0, x41, x40, x7);
		x42 = t158;
		x43 = x42;
		x9 = bsl_w(t145, x43, x9);
	}
	if any(&live) {
		res = bsl_w(live, x9, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_clz64`.
#[inline(always)]
unsafe fn b72_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqzq_u32(x0[(r + 8)]), vaddq_u32(vclzq_u32(x0[r]), vdupq_n_u32(32)), vclzq_u32(x0[(r + 8)])));
	res = t0;
	return res;
}

/// `clif_col_sealed`.
#[inline]
unsafe fn b73_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t72 = and_r(live, t71);
	if any(&t72) {
		x34 = x8;
		x10 = bsl_w(t72, x34, x10);
	}
	let t73 = bic_r(live, t71);
	if any(&t73) {
		let t74: u64 = 48u64;
		let t75 = splat((t74) as u32);
		let t76 = add_r(lo(x3), t75);
		let t77 = clt_r(t76, lo(x3));
		let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t77[r]));
		let t79 = cat_w(lo(t76), t78);
		let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t79[r]));
		let t81 = clt_r(t80, lo(x0));
		let t82 = adc_r(hi(x0), hi(t79), t81);
		let t83 = cat_w(lo(t80), t82);
		let t84: [uint32x4_t; 8] = lo(t83);
		let t85: [uint32x4_t; 8] = hi(t83);
		let t86 = addrs(t84, t85, t73);
		let mut t87 = [Z; 8];
		t87 = ldj_u32(|j| (t86[j] as *const u8) as *const u8);
		x35 = t87;
		let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x35[r]))));
		let t89 = cat_w(lo(x35), lo(t88));
		x36 = t89;
		let t90: u64 = 48u64;
		let t91 = splat((t90) as u32);
		let t92 = add_r(lo(x3), t91);
		let t93 = clt_r(t92, lo(x3));
		let t94: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t93[r]));
		let t95 = cat_w(lo(t92), t94);
		x37 = t95;
		let t96: u64 = 18446744073709551608u64;
		let t97 = splat((t96) as u32);
		let t98 = splat(((t96) >> 32) as u32);
		let t99 = and_r(lo(x37), t97);
		let t100 = and_r(hi(x37), t98);
		let t101 = cat_w(t99, t100);
		x38 = t101;
		let t102: u64 = 8u64;
		let t103 = splat((t102) as u32);
		let t104 = mulhi_r(lo(x36), t103);
		let t105 = mul_r(lo(x36), t103);
		let t106 = mla_r(t104, t103, hi(x36));
		let t107 = cat_w(t105, t106);
		x39 = t107;
		let t108: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x38[r], x39[r]));
		let t109 = clt_r(t108, lo(x38));
		let t110 = adc_r(hi(x38), hi(x39), t109);
		let t111 = cat_w(lo(t108), t110);
		x11 = bsl_w(t73, t111, x11);
		let t112 = splat(1u32);
		let t113 = ceq_r(x6, t112);
		let t114: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t113[r]));
		x40 = t114;
		let t115 = cne_r(x40, t63);
		let t116 = and_r(t73, t115);
		if any(&t116) {
			let t117: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x5[r], x7[r]));
			let t118: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x5[r], x7[r]));
			let t119: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t117[r], x5[r], x7[(r + 8)]), x7[r], x5[(r + 8)]));
			let t120 = cat_w(t118, t119);
			x41 = t120;
			let t121: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x41[r]), vshlq_n_u32::<26>(x41[(r + 8)])));
			let t122: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x41[(r + 8)]));
			let t123 = cat_w(t121, t122);
			x42 = t123;
			let t124: u64 = 63u64;
			let t125 = splat((t124) as u32);
			let t126 = and_r(lo(x41), t125);
			let t127 = cat_w(lo(t126), [Z; 8]);
			x43 = t127;
			let t128: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x42[r]));
			let t129: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x42[(r + 8)]), vshrq_n_u32::<29>(x42[r])));
			let t130 = cat_w(t128, t129);
			x44 = t130;
			let t131: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x11[r], x44[r]));
			let t132 = clt_r(t131, lo(x11));
			let t133 = adc_r(hi(x11), hi(x44), t132);
			let t134 = cat_w(lo(t131), t133);
			x45 = t134;
			let t135: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x45[r]));
			let t136 = clt_r(t135, lo(x0));
			let t137 = adc_r(hi(x0), hi(x45), t136);
			let t138 = cat_w(lo(t135), t137);
			let t139: [uint32x4_t; 8] = lo(t138);
			let t140: [uint32x4_t; 8] = hi(t138);
			let t141 = addrs(t139, t140, t116);
			let mut t142 = [Z; 16];
			t142 = ldj_u64(|j| (t141[j] as *const u8) as *const u8);
			x46 = t142;
			let t143: u64 = 8u64;
			let t144 = splat((t143) as u32);
			let t145 = add_r(lo(x45), t144);
			let t146 = clt_r(t145, lo(x45));
			let t147: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x45[(r + 8)], Z, t146[r]));
			let t148 = cat_w(lo(t145), t147);
			let t149: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t148[r]));
			let t150 = clt_r(t149, lo(x0));
			let t151 = adc_r(hi(x0), hi(t148), t150);
			let t152 = cat_w(lo(t149), t151);
			let t153: [uint32x4_t; 8] = lo(t152);
			let t154: [uint32x4_t; 8] = hi(t152);
			let t155 = addrs(t153, t154, t116);
			let mut t156 = [Z; 16];
			t156 = ldj_u64(|j| (t155[j] as *const u8) as *const u8);
			x47 = t156;
			let t157: [uint32x4_t; 8] = lo(x43);
			let t158 = and_r(t157, t41);
			let t159: [uint32x4_t; 8] = lo(t158);
			let t160: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t159[r], vdupq_n_u32(63)));
			let t161: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x46[r], vnegq_s32(vreinterpretq_s32_u32(t160[r]))), vshlq_u32(x46[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t160[r])))));
			let t162: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x46[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t160[r]))));
			let t163 = cat_w(t161, t162);
			x48 = t163;
			let t164: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x47[r]));
			let t165: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x47[(r + 8)]), vshrq_n_u32::<31>(x47[r])));
			let t166 = cat_w(t164, t165);
			x49 = t166;
			let t167: u64 = 63u64;
			let t168 = splat((t167) as u32);
			let t169 = clt_r(t168, lo(x43));
			let t170 = sub_r(t168, lo(x43));
			let t171: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x43[(r + 8)], t169[r]));
			let t172 = cat_w(t170, t171);
			x50 = t172;
			let t173: [uint32x4_t; 8] = lo(x50);
			let t174 = and_r(t173, t41);
			let t175: [uint32x4_t; 8] = lo(t174);
			let t176: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t175[r], vdupq_n_u32(63)));
			let t177: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x49[r], vreinterpretq_s32_u32(t176[r])));
			let t178: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x49[(r + 8)], vreinterpretq_s32_u32(t176[r])), vshlq_u32(x49[r], vsubq_s32(vreinterpretq_s32_u32(t176[r]), vdupq_n_s32(32)))));
			let t179 = cat_w(t177, t178);
			x51 = t179;
			let t180: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x48[r], x51[r]));
			let t181: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x48[(r + 8)], x51[(r + 8)]));
			let t182 = cat_w(t180, t181);
			x52 = t182;
			let t183: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x52[r], x9[r]));
			let t184: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x52[(r + 8)], x9[(r + 8)]));
			let t185 = cat_w(t183, t184);
			x53 = t185;
			let t186: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x53[r]));
			let t187 = clt_r(t186, lo(x8));
			let t188 = adc_r(hi(x8), hi(x53), t187);
			let t189 = cat_w(lo(t186), t188);
			x54 = t189;
			x55 = x54;
			x12 = bsl_w(t116, x55, x12);
		}
		let t190 = bic_r(t73, t115);
		if any(&t190) {
			let t191 = splat(3u32);
			let t192 = ceq_r(x6, t191);
			let t193: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t192[r]));
			x56 = t193;
			let t194 = cne_r(x56, t63);
			let t195 = and_r(t190, t194);
			if any(&t195) {
				let t196: u64 = 32u64;
				let t197 = splat((t196) as u32);
				let t198 = add_r(lo(x3), t197);
				let t199 = clt_r(t198, lo(x3));
				let t200: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t199[r]));
				let t201 = cat_w(lo(t198), t200);
				let t202: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t201[r]));
				let t203 = clt_r(t202, lo(x0));
				let t204 = adc_r(hi(x0), hi(t201), t203);
				let t205 = cat_w(lo(t202), t204);
				let t206: [uint32x4_t; 8] = lo(t205);
				let t207: [uint32x4_t; 8] = hi(t205);
				let t208 = addrs(t206, t207, t195);
				let mut t209 = [Z; 16];
				t209 = ldj_u64(|j| (t208[j] as *const u8) as *const u8);
				x57 = t209;
				let t210: u64 = 40u64;
				let t211 = splat((t210) as u32);
				let t212 = add_r(lo(x3), t211);
				let t213 = clt_r(t212, lo(x3));
				let t214: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t213[r]));
				let t215 = cat_w(lo(t212), t214);
				let t216: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t215[r]));
				let t217 = clt_r(t216, lo(x0));
				let t218 = adc_r(hi(x0), hi(t215), t217);
				let t219 = cat_w(lo(t216), t218);
				let t220: [uint32x4_t; 8] = lo(t219);
				let t221: [uint32x4_t; 8] = hi(t219);
				let t222 = addrs(t220, t221, t195);
				let mut t223 = [Z; 16];
				t223 = ldj_u64(|j| (t222[j] as *const u8) as *const u8);
				x14 = bsl_w(t195, t223, x14);
				let t224 = vdupq_n_s32(((((16i64) as u32)) & 63) as i32);
				let t225: [uint32x4_t; 8] = [vcgeq_s32(t224, vdupq_n_s32(32)), vcgeq_s32(t224, vdupq_n_s32(32)), vcgeq_s32(t224, vdupq_n_s32(32)), vcgeq_s32(t224, vdupq_n_s32(32)), vcgeq_s32(t224, vdupq_n_s32(32)), vcgeq_s32(t224, vdupq_n_s32(32)), vcgeq_s32(t224, vdupq_n_s32(32)), vcgeq_s32(t224, vdupq_n_s32(32))];
				let t226: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(t225[r], vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x57[(r + 8)]), vsubq_s32(vdupq_n_s32(32), t224))), vorrq_u32(vshlq_u32(x57[r], vnegq_s32(t224)), vshlq_u32(x57[(r + 8)], vsubq_s32(vdupq_n_s32(32), t224)))));
				let t227: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x57[(r + 8)]), vnegq_s32(t224))));
				let t228 = cat_w(t226, t227);
				x58 = t228;
				let t229: u64 = 65535u64;
				let t230 = splat((t229) as u32);
				let t231 = and_r(lo(x57), t230);
				let t232 = cat_w(lo(t231), [Z; 8]);
				x59 = t232;
				let t233: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x5[r], x58[r]));
				let t234: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x5[r], x58[r]));
				let t235: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t233[r], x5[r], x58[(r + 8)]), x58[r], x5[(r + 8)]));
				let t236 = cat_w(t234, t235);
				x60 = t236;
				let t237: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x5[r], x59[r]));
				let t238: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x5[r], x59[r]));
				let t239: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t237[r], x5[r], x59[(r + 8)]), x59[r], x5[(r + 8)]));
				let t240 = cat_w(t238, t239);
				x61 = t240;
				let t241: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<16>(x61[r]), vshlq_n_u32::<16>(x61[(r + 8)])));
				let t242: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<16>(x61[(r + 8)]));
				let t243 = cat_w(t241, t242);
				x62 = t243;
				let t244: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x60[r], x62[r]));
				let t245 = clt_r(t244, lo(x60));
				let t246 = adc_r(hi(x60), hi(x62), t245);
				let t247 = cat_w(lo(t244), t246);
				x15 = bsl_w(t195, t247, x15);
				let t248: u64 = 0u64;
				let t249 = splat((t248) as u32);
				let t250: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x7[r], x7[(r + 8)], t249[r], Z));
				let t251: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t250[r]));
				x63 = t251;
				let t252: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x5[r], x7[r]));
				let t253: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x5[r], x7[r]));
				let t254: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t252[r], x5[r], x7[(r + 8)]), x7[r], x5[(r + 8)]));
				let t255 = cat_w(t253, t254);
				x16 = bsl_w(t195, t255, x16);
				let t256 = cne_r(x63, t63);
				let t257 = and_r(t195, t256);
				{
					x64 = 0u64;
					x65 = x64;
					let t258 = splat64(x65);
					x17 = bsl_w(t257, t258, x17);
				}
				let t259 = bic_r(t195, t256);
				{
					let t260: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x16[r]), vshlq_n_u32::<26>(x16[(r + 8)])));
					let t261: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x16[(r + 8)]));
					let t262 = cat_w(t260, t261);
					x66 = t262;
					let t263: u64 = 63u64;
					let t264 = splat((t263) as u32);
					let t265 = and_r(lo(x16), t264);
					let t266 = cat_w(lo(t265), [Z; 8]);
					x67 = t266;
					let t267: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x66[r]));
					let t268: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x66[(r + 8)]), vshrq_n_u32::<29>(x66[r])));
					let t269 = cat_w(t267, t268);
					x68 = t269;
					let t270: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x11[r], x68[r]));
					let t271 = clt_r(t270, lo(x11));
					let t272 = adc_r(hi(x11), hi(x68), t271);
					let t273 = cat_w(lo(t270), t272);
					x69 = t273;
					let t274: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x69[r]));
					let t275 = clt_r(t274, lo(x0));
					let t276 = adc_r(hi(x0), hi(x69), t275);
					let t277 = cat_w(lo(t274), t276);
					let t278: [uint32x4_t; 8] = lo(t277);
					let t279: [uint32x4_t; 8] = hi(t277);
					let t280 = addrs(t278, t279, t259);
					let mut t281 = [Z; 16];
					t281 = ldj_u64(|j| (t280[j] as *const u8) as *const u8);
					x70 = t281;
					let t282: u64 = 8u64;
					let t283 = splat((t282) as u32);
					let t284 = add_r(lo(x69), t283);
					let t285 = clt_r(t284, lo(x69));
					let t286: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x69[(r + 8)], Z, t285[r]));
					let t287 = cat_w(lo(t284), t286);
					let t288: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t287[r]));
					let t289 = clt_r(t288, lo(x0));
					let t290 = adc_r(hi(x0), hi(t287), t289);
					let t291 = cat_w(lo(t288), t290);
					let t292: [uint32x4_t; 8] = lo(t291);
					let t293: [uint32x4_t; 8] = hi(t291);
					let t294 = addrs(t292, t293, t259);
					let mut t295 = [Z; 16];
					t295 = ldj_u64(|j| (t294[j] as *const u8) as *const u8);
					x71 = t295;
					let t296: [uint32x4_t; 8] = lo(x67);
					let t297 = and_r(t296, t41);
					let t298: [uint32x4_t; 8] = lo(t297);
					let t299: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t298[r], vdupq_n_u32(63)));
					let t300: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x70[r], vnegq_s32(vreinterpretq_s32_u32(t299[r]))), vshlq_u32(x70[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t299[r])))));
					let t301: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x70[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t299[r]))));
					let t302 = cat_w(t300, t301);
					x72 = t302;
					let t303: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x71[r]));
					let t304: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x71[(r + 8)]), vshrq_n_u32::<31>(x71[r])));
					let t305 = cat_w(t303, t304);
					x73 = t305;
					let t306: u64 = 63u64;
					let t307 = splat((t306) as u32);
					let t308 = clt_r(t307, lo(x67));
					let t309 = sub_r(t307, lo(x67));
					let t310: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x67[(r + 8)], t308[r]));
					let t311 = cat_w(t309, t310);
					x74 = t311;
					let t312: [uint32x4_t; 8] = lo(x74);
					let t313 = and_r(t312, t41);
					let t314: [uint32x4_t; 8] = lo(t313);
					let t315: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t314[r], vdupq_n_u32(63)));
					let t316: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x73[r], vreinterpretq_s32_u32(t315[r])));
					let t317: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x73[(r + 8)], vreinterpretq_s32_u32(t315[r])), vshlq_u32(x73[r], vsubq_s32(vreinterpretq_s32_u32(t315[r]), vdupq_n_s32(32)))));
					let t318 = cat_w(t316, t317);
					x75 = t318;
					let t319: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x72[r], x75[r]));
					let t320: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x72[(r + 8)], x75[(r + 8)]));
					let t321 = cat_w(t319, t320);
					x76 = t321;
					let t322: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x76[r], x9[r]));
					let t323: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x76[(r + 8)], x9[(r + 8)]));
					let t324 = cat_w(t322, t323);
					x77 = t324;
					x78 = x77;
					x17 = bsl_w(t259, x78, x17);
				}
				let t325: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x15[r]));
				let t326 = clt_r(t325, lo(x8));
				let t327 = adc_r(hi(x8), hi(x15), t326);
				let t328 = cat_w(lo(t325), t327);
				x79 = t328;
				let t329: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x79[r], x14[r]));
				let t330 = clt_r(t329, lo(x79));
				let t331 = adc_r(hi(x79), hi(x14), t330);
				let t332 = cat_w(lo(t329), t331);
				x80 = t332;
				let t333: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x80[r], x17[r]));
				let t334 = clt_r(t333, lo(x80));
				let t335 = adc_r(hi(x80), hi(x17), t334);
				let t336 = cat_w(lo(t333), t335);
				x81 = t336;
				x82 = x81;
				x13 = bsl_w(t195, x82, x13);
			}
			let t337 = bic_r(t190, t194);
			if any(&t337) {
				let t338 = splat(2u32);
				let t339 = ceq_r(x6, t338);
				let t340: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t339[r]));
				x83 = t340;
				let t341 = cne_r(x83, t63);
				let t342 = and_r(t337, t341);
				if any(&t342) {
					let t343: u64 = 12u64;
					let t344 = splat((t343) as u32);
					let t345 = add_r(lo(x3), t344);
					let t346 = clt_r(t345, lo(x3));
					let t347: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t346[r]));
					let t348 = cat_w(lo(t345), t347);
					let t349: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t348[r]));
					let t350 = clt_r(t349, lo(x0));
					let t351 = adc_r(hi(x0), hi(t348), t350);
					let t352 = cat_w(lo(t349), t351);
					let t353: [uint32x4_t; 8] = lo(t352);
					let t354: [uint32x4_t; 8] = hi(t352);
					let t355 = addrs(t353, t354, t342);
					let mut t356 = [Z; 8];
					t356 = ldj_u32(|j| (t355[j] as *const u8) as *const u8);
					x84 = t356;
					let t357 = cat_w(lo(x84), [Z; 8]);
					x19 = bsl_w(t342, t357, x19);
					x85 = 1u64;
					let t358: [uint32x4_t; 8] = lo(x19);
					let t359 = and_r(t358, t41);
					let t360: u64 = x85;
					let t361 = splat((t360) as u32);
					let t362 = splat(((t360) >> 32) as u32);
					let t363: [uint32x4_t; 8] = lo(t359);
					let t364: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t363[r], vdupq_n_u32(63)));
					let t365: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t361[r], vreinterpretq_s32_u32(t364[r])));
					let t366: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t362[r], vreinterpretq_s32_u32(t364[r])), vshlq_u32(t361[r], vsubq_s32(vreinterpretq_s32_u32(t364[r]), vdupq_n_s32(32)))));
					let t367 = cat_w(t365, t366);
					x86 = t367;
					let t368: u64 = 18446744073709551615u64;
					let t369 = splat((t368) as u32);
					let t370 = splat(((t368) >> 32) as u32);
					let t371 = add_r(lo(x86), t369);
					let t372 = clt_r(t371, lo(x86));
					let t373 = adc_r(hi(x86), t370, t372);
					let t374 = cat_w(lo(t371), t373);
					x87 = t374;
					let t375: u64 = 64u64;
					let t376 = splat((t375) as u32);
					let t377: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x19[r], x19[(r + 8)], t376[r], Z));
					let t378 = mvn_r(t377);
					let t379: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t378[r]));
					x88 = t379;
					x89 = 18446744073709551615u64;
					let t380 = cne_r(x88, t63);
					let mut t381 = [Z; 16];
					let t382 = and_r(t342, t380);
					let t383 = bic_r(t342, t380);
					{
						let t384 = splat64(x89);
						t381 = bsl_w(t382, t384, t381);
					}
					{
						t381 = bsl_w(t383, x87, t381);
					}
					x20 = bsl_w(t342, t381, x20);
					let t385: u64 = 16u64;
					let t386 = splat((t385) as u32);
					let t387 = add_r(lo(x3), t386);
					let t388 = clt_r(t387, lo(x3));
					let t389: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t388[r]));
					let t390 = cat_w(lo(t387), t389);
					let t391: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t390[r]));
					let t392 = clt_r(t391, lo(x0));
					let t393 = adc_r(hi(x0), hi(t390), t392);
					let t394 = cat_w(lo(t391), t393);
					let t395: [uint32x4_t; 8] = lo(t394);
					let t396: [uint32x4_t; 8] = hi(t394);
					let t397 = addrs(t395, t396, t342);
					let mut t398 = [Z; 8];
					t398 = ldj_u32(|j| (t397[j] as *const u8) as *const u8);
					x90 = t398;
					let t399 = cat_w(lo(x90), [Z; 8]);
					x91 = t399;
					let t400: u64 = 56u64;
					let t401 = splat((t400) as u32);
					let t402 = add_r(lo(x3), t401);
					let t403 = clt_r(t402, lo(x3));
					let t404: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t403[r]));
					let t405 = cat_w(lo(t402), t404);
					let t406: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t405[r]));
					let t407 = clt_r(t406, lo(x0));
					let t408 = adc_r(hi(x0), hi(t405), t407);
					let t409 = cat_w(lo(t406), t408);
					let t410: [uint32x4_t; 8] = lo(t409);
					let t411: [uint32x4_t; 8] = hi(t409);
					let t412 = addrs(t410, t411, t342);
					let mut t413 = [Z; 8];
					t413 = ldj_u32(|j| (t412[j] as *const u8) as *const u8);
					x92 = t413;
					let t414: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x92[r]))));
					let t415 = cat_w(lo(x92), lo(t414));
					x93 = t415;
					let t416: u64 = 56u64;
					let t417 = splat((t416) as u32);
					let t418 = add_r(lo(x3), t417);
					let t419 = clt_r(t418, lo(x3));
					let t420: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t419[r]));
					let t421 = cat_w(lo(t418), t420);
					x94 = t421;
					let t422: u64 = 18446744073709551608u64;
					let t423 = splat((t422) as u32);
					let t424 = splat(((t422) >> 32) as u32);
					let t425 = and_r(lo(x94), t423);
					let t426 = and_r(hi(x94), t424);
					let t427 = cat_w(t425, t426);
					x95 = t427;
					let t428: u64 = 8u64;
					let t429 = splat((t428) as u32);
					let t430 = mulhi_r(lo(x93), t429);
					let t431 = mul_r(lo(x93), t429);
					let t432 = mla_r(t430, t429, hi(x93));
					let t433 = cat_w(t431, t432);
					x96 = t433;
					let t434: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x95[r], x96[r]));
					let t435 = clt_r(t434, lo(x95));
					let t436 = adc_r(hi(x95), hi(x96), t435);
					let t437 = cat_w(lo(t434), t436);
					x21 = bsl_w(t342, t437, x21);
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					let t438 = splat64(x98);
					x22 = bsl_w(t342, t438, x22);
					x23 = bsl_w(t342, x99, x23);
					let mut t439 = t342;
					let mut t440 = [Z; 8];
					loop {
						// Lanes part: each its own rounds.
						let t441 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
						t439 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t439[r], t440[r]), t441[r]));
						if !(any(&t439)) { break; }
						let mut t442 = [Z; 8];
						let t443: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(x23[r], x22[r]));
						let t444: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(x23[r], x22[r]));
						let t445 = sbc_r(hi(x23), hi(x22), t443);
						let t446 = cat_w(t444, t445);
						x25 = bsl_w(t439, t446, x25);
						let t447: u64 = 1u64;
						let t448 = splat((t447) as u32);
						let t449: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t448[r], Z, x25[r], x25[(r + 8)]));
						let t450: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t449[r]));
						x100 = t450;
						let t451 = cne_r(x100, t63);
						let t452 = and_r(t439, t451);
						if any(&t452) {
							let t453: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<1>(x25[r]), vshlq_n_u32::<31>(x25[(r + 8)])));
							let t454: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<1>(x25[(r + 8)]));
							let t455 = cat_w(t453, t454);
							x101 = t455;
							let t456: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x22[r], x101[r]));
							let t457 = clt_r(t456, lo(x22));
							let t458 = adc_r(hi(x22), hi(x101), t457);
							let t459 = cat_w(lo(t456), t458);
							x102 = t459;
							let t460: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x102[r], x19[r]));
							let t461: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x102[r], x19[r]));
							let t462: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t460[r], x102[r], x19[(r + 8)]), x19[r], x102[(r + 8)]));
							let t463 = cat_w(t461, t462);
							x103 = t463;
							let t464: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x103[r]), vshlq_n_u32::<26>(x103[(r + 8)])));
							let t465: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x103[(r + 8)]));
							let t466 = cat_w(t464, t465);
							x104 = t466;
							let t467: u64 = 63u64;
							let t468 = splat((t467) as u32);
							let t469 = and_r(lo(x103), t468);
							let t470 = cat_w(lo(t469), [Z; 8]);
							x105 = t470;
							let t471: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x104[r]));
							let t472: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x104[(r + 8)]), vshrq_n_u32::<29>(x104[r])));
							let t473 = cat_w(t471, t472);
							x106 = t473;
							let t474: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x21[r], x106[r]));
							let t475 = clt_r(t474, lo(x21));
							let t476 = adc_r(hi(x21), hi(x106), t475);
							let t477 = cat_w(lo(t474), t476);
							x107 = t477;
							let t478: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x107[r]));
							let t479 = clt_r(t478, lo(x0));
							let t480 = adc_r(hi(x0), hi(x107), t479);
							let t481 = cat_w(lo(t478), t480);
							let t482: [uint32x4_t; 8] = lo(t481);
							let t483: [uint32x4_t; 8] = hi(t481);
							let t484 = addrs(t482, t483, t452);
							let mut t485 = [Z; 16];
							t485 = ldj_u64(|j| (t484[j] as *const u8) as *const u8);
							x108 = t485;
							let t486: u64 = 8u64;
							let t487 = splat((t486) as u32);
							let t488 = add_r(lo(x107), t487);
							let t489 = clt_r(t488, lo(x107));
							let t490: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x107[(r + 8)], Z, t489[r]));
							let t491 = cat_w(lo(t488), t490);
							let t492: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t491[r]));
							let t493 = clt_r(t492, lo(x0));
							let t494 = adc_r(hi(x0), hi(t491), t493);
							let t495 = cat_w(lo(t492), t494);
							let t496: [uint32x4_t; 8] = lo(t495);
							let t497: [uint32x4_t; 8] = hi(t495);
							let t498 = addrs(t496, t497, t452);
							let mut t499 = [Z; 16];
							t499 = ldj_u64(|j| (t498[j] as *const u8) as *const u8);
							x109 = t499;
							let t500: [uint32x4_t; 8] = lo(x105);
							let t501 = and_r(t500, t41);
							let t502: [uint32x4_t; 8] = lo(t501);
							let t503: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t502[r], vdupq_n_u32(63)));
							let t504: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x108[r], vnegq_s32(vreinterpretq_s32_u32(t503[r]))), vshlq_u32(x108[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t503[r])))));
							let t505: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x108[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t503[r]))));
							let t506 = cat_w(t504, t505);
							x110 = t506;
							let t507: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x109[r]));
							let t508: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x109[(r + 8)]), vshrq_n_u32::<31>(x109[r])));
							let t509 = cat_w(t507, t508);
							x111 = t509;
							let t510: u64 = 63u64;
							let t511 = splat((t510) as u32);
							let t512 = clt_r(t511, lo(x105));
							let t513 = sub_r(t511, lo(x105));
							let t514: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x105[(r + 8)], t512[r]));
							let t515 = cat_w(t513, t514);
							x112 = t515;
							let t516: [uint32x4_t; 8] = lo(x112);
							let t517 = and_r(t516, t41);
							let t518: [uint32x4_t; 8] = lo(t517);
							let t519: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t518[r], vdupq_n_u32(63)));
							let t520: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x111[r], vreinterpretq_s32_u32(t519[r])));
							let t521: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x111[(r + 8)], vreinterpretq_s32_u32(t519[r])), vshlq_u32(x111[r], vsubq_s32(vreinterpretq_s32_u32(t519[r]), vdupq_n_s32(32)))));
							let t522 = cat_w(t520, t521);
							x113 = t522;
							let t523: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x110[r], x113[r]));
							let t524: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x110[(r + 8)], x113[(r + 8)]));
							let t525 = cat_w(t523, t524);
							x114 = t525;
							let t526: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x114[r], x20[r]));
							let t527: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x114[(r + 8)], x20[(r + 8)]));
							let t528 = cat_w(t526, t527);
							x115 = t528;
							let t529: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x5[r], x5[(r + 8)], x115[r], x115[(r + 8)]));
							let t530 = mvn_r(t529);
							let t531: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t530[r]));
							x116 = t531;
							let t532 = cne_r(x116, t63);
							let mut t533 = [Z; 16];
							let t534 = and_r(t452, t532);
							let t535 = bic_r(t452, t532);
							{
								t533 = bsl_w(t534, x102, t533);
							}
							{
								t533 = bsl_w(t535, x22, t533);
							}
							x117 = t533;
							let t536 = cne_r(x116, t63);
							let mut t537 = [Z; 16];
							let t538 = and_r(t452, t536);
							let t539 = bic_r(t452, t536);
							{
								t537 = bsl_w(t538, x23, t537);
							}
							{
								t537 = bsl_w(t539, x102, t537);
							}
							x118 = t537;
							x119 = x117;
							x120 = x118;
							x22 = bsl_w(t452, x119, x22);
							x23 = bsl_w(t452, x120, x23);
							t442 = orr_r(t442, t452);
						}
						let t540 = bic_r(t439, t451);
						if any(&t540) {
							x121 = x22;
							x24 = bsl_w(t540, x121, x24);
							t440 = orr_r(t440, t540);
						}
					}
					let t541 = and_r(t342, live);
					if any(&t541) {
						let t542: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x24[r], x7[r]));
						let t543: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x24[r], x7[r]));
						let t544: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t542[r], x24[r], x7[(r + 8)]), x7[r], x24[(r + 8)]));
						let t545 = cat_w(t543, t544);
						x122 = t545;
						let t546: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x122[r]), vshlq_n_u32::<26>(x122[(r + 8)])));
						let t547: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x122[(r + 8)]));
						let t548 = cat_w(t546, t547);
						x123 = t548;
						let t549: u64 = 63u64;
						let t550 = splat((t549) as u32);
						let t551 = and_r(lo(x122), t550);
						let t552 = cat_w(lo(t551), [Z; 8]);
						x124 = t552;
						let t553: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x123[r]));
						let t554: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x123[(r + 8)]), vshrq_n_u32::<29>(x123[r])));
						let t555 = cat_w(t553, t554);
						x125 = t555;
						let t556: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x11[r], x125[r]));
						let t557 = clt_r(t556, lo(x11));
						let t558 = adc_r(hi(x11), hi(x125), t557);
						let t559 = cat_w(lo(t556), t558);
						x126 = t559;
						let t560: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x126[r]));
						let t561 = clt_r(t560, lo(x0));
						let t562 = adc_r(hi(x0), hi(x126), t561);
						let t563 = cat_w(lo(t560), t562);
						let t564: [uint32x4_t; 8] = lo(t563);
						let t565: [uint32x4_t; 8] = hi(t563);
						let t566 = addrs(t564, t565, t541);
						let mut t567 = [Z; 16];
						t567 = ldj_u64(|j| (t566[j] as *const u8) as *const u8);
						x127 = t567;
						let t568: u64 = 8u64;
						let t569 = splat((t568) as u32);
						let t570 = add_r(lo(x126), t569);
						let t571 = clt_r(t570, lo(x126));
						let t572: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x126[(r + 8)], Z, t571[r]));
						let t573 = cat_w(lo(t570), t572);
						let t574: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t573[r]));
						let t575 = clt_r(t574, lo(x0));
						let t576 = adc_r(hi(x0), hi(t573), t575);
						let t577 = cat_w(lo(t574), t576);
						let t578: [uint32x4_t; 8] = lo(t577);
						let t579: [uint32x4_t; 8] = hi(t577);
						let t580 = addrs(t578, t579, t541);
						let mut t581 = [Z; 16];
						t581 = ldj_u64(|j| (t580[j] as *const u8) as *const u8);
						x128 = t581;
						let t582: [uint32x4_t; 8] = lo(x124);
						let t583 = and_r(t582, t41);
						let t584: [uint32x4_t; 8] = lo(t583);
						let t585: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t584[r], vdupq_n_u32(63)));
						let t586: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x127[r], vnegq_s32(vreinterpretq_s32_u32(t585[r]))), vshlq_u32(x127[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t585[r])))));
						let t587: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x127[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t585[r]))));
						let t588 = cat_w(t586, t587);
						x129 = t588;
						let t589: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x128[r]));
						let t590: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x128[(r + 8)]), vshrq_n_u32::<31>(x128[r])));
						let t591 = cat_w(t589, t590);
						x130 = t591;
						let t592: u64 = 63u64;
						let t593 = splat((t592) as u32);
						let t594 = clt_r(t593, lo(x124));
						let t595 = sub_r(t593, lo(x124));
						let t596: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x124[(r + 8)], t594[r]));
						let t597 = cat_w(t595, t596);
						x131 = t597;
						let t598: [uint32x4_t; 8] = lo(x131);
						let t599 = and_r(t598, t41);
						let t600: [uint32x4_t; 8] = lo(t599);
						let t601: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t600[r], vdupq_n_u32(63)));
						let t602: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x130[r], vreinterpretq_s32_u32(t601[r])));
						let t603: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x130[(r + 8)], vreinterpretq_s32_u32(t601[r])), vshlq_u32(x130[r], vsubq_s32(vreinterpretq_s32_u32(t601[r]), vdupq_n_s32(32)))));
						let t604 = cat_w(t602, t603);
						x132 = t604;
						let t605: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x129[r], x132[r]));
						let t606: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x129[(r + 8)], x132[(r + 8)]));
						let t607 = cat_w(t605, t606);
						x133 = t607;
						let t608: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x133[r], x9[r]));
						let t609: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x133[(r + 8)], x9[(r + 8)]));
						let t610 = cat_w(t608, t609);
						x134 = t610;
						let t611: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x134[r]));
						let t612 = clt_r(t611, lo(x8));
						let t613 = adc_r(hi(x8), hi(x134), t612);
						let t614 = cat_w(lo(t611), t613);
						x135 = t614;
						x136 = x135;
						x18 = bsl_w(t541, x136, x18);
					}
				}
				let t615 = bic_r(t337, t341);
				if any(&t615) {
					let t616 = splat(5u32);
					let t617 = ceq_r(x6, t616);
					let t618: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t617[r]));
					x137 = t618;
					let t619 = cne_r(x137, t63);
					let t620 = and_r(t615, t619);
					{
						let t621: u64 = 12u64;
						let t622 = splat((t621) as u32);
						let t623 = add_r(lo(x3), t622);
						let t624 = clt_r(t623, lo(x3));
						let t625: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t624[r]));
						let t626 = cat_w(lo(t623), t625);
						let t627: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t626[r]));
						let t628 = clt_r(t627, lo(x0));
						let t629 = adc_r(hi(x0), hi(t626), t628);
						let t630 = cat_w(lo(t627), t629);
						let t631: [uint32x4_t; 8] = lo(t630);
						let t632: [uint32x4_t; 8] = hi(t630);
						let t633 = addrs(t631, t632, t620);
						let mut t634 = [Z; 8];
						t634 = ldj_u32(|j| (t633[j] as *const u8) as *const u8);
						x138 = t634;
						let t635 = cat_w(lo(x138), [Z; 8]);
						x139 = t635;
						x140 = 1u64;
						let t636: [uint32x4_t; 8] = lo(x139);
						let t637 = and_r(t636, t41);
						let t638: u64 = x140;
						let t639 = splat((t638) as u32);
						let t640 = splat(((t638) >> 32) as u32);
						let t641: [uint32x4_t; 8] = lo(t637);
						let t642: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t641[r], vdupq_n_u32(63)));
						let t643: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t639[r], vreinterpretq_s32_u32(t642[r])));
						let t644: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t640[r], vreinterpretq_s32_u32(t642[r])), vshlq_u32(t639[r], vsubq_s32(vreinterpretq_s32_u32(t642[r]), vdupq_n_s32(32)))));
						let t645 = cat_w(t643, t644);
						x141 = t645;
						let t646: u64 = 18446744073709551615u64;
						let t647 = splat((t646) as u32);
						let t648 = splat(((t646) >> 32) as u32);
						let t649 = add_r(lo(x141), t647);
						let t650 = clt_r(t649, lo(x141));
						let t651 = adc_r(hi(x141), t648, t650);
						let t652 = cat_w(lo(t649), t651);
						x142 = t652;
						let t653: u64 = 64u64;
						let t654 = splat((t653) as u32);
						let t655: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x139[r], x139[(r + 8)], t654[r], Z));
						let t656 = mvn_r(t655);
						let t657: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t656[r]));
						x143 = t657;
						x144 = 18446744073709551615u64;
						let t658 = cne_r(x143, t63);
						let mut t659 = [Z; 16];
						let t660 = and_r(t620, t658);
						let t661 = bic_r(t620, t658);
						{
							let t662 = splat64(x144);
							t659 = bsl_w(t660, t662, t659);
						}
						{
							t659 = bsl_w(t661, x142, t659);
						}
						x145 = t659;
						let t663: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x5[r], x139[r]));
						let t664: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x5[r], x139[r]));
						let t665: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t663[r], x5[r], x139[(r + 8)]), x139[r], x5[(r + 8)]));
						let t666 = cat_w(t664, t665);
						x146 = t666;
						let t667: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x146[r]), vshlq_n_u32::<26>(x146[(r + 8)])));
						let t668: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x146[(r + 8)]));
						let t669 = cat_w(t667, t668);
						x147 = t669;
						let t670: u64 = 63u64;
						let t671 = splat((t670) as u32);
						let t672 = and_r(lo(x146), t671);
						let t673 = cat_w(lo(t672), [Z; 8]);
						x148 = t673;
						let t674: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x147[r]));
						let t675: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x147[(r + 8)]), vshrq_n_u32::<29>(x147[r])));
						let t676 = cat_w(t674, t675);
						x149 = t676;
						let t677: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x11[r], x149[r]));
						let t678 = clt_r(t677, lo(x11));
						let t679 = adc_r(hi(x11), hi(x149), t678);
						let t680 = cat_w(lo(t677), t679);
						x150 = t680;
						let t681: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x150[r]));
						let t682 = clt_r(t681, lo(x0));
						let t683 = adc_r(hi(x0), hi(x150), t682);
						let t684 = cat_w(lo(t681), t683);
						let t685: [uint32x4_t; 8] = lo(t684);
						let t686: [uint32x4_t; 8] = hi(t684);
						let t687 = addrs(t685, t686, t620);
						let mut t688 = [Z; 16];
						t688 = ldj_u64(|j| (t687[j] as *const u8) as *const u8);
						x151 = t688;
						let t689: u64 = 8u64;
						let t690 = splat((t689) as u32);
						let t691 = add_r(lo(x150), t690);
						let t692 = clt_r(t691, lo(x150));
						let t693: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x150[(r + 8)], Z, t692[r]));
						let t694 = cat_w(lo(t691), t693);
						let t695: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t694[r]));
						let t696 = clt_r(t695, lo(x0));
						let t697 = adc_r(hi(x0), hi(t694), t696);
						let t698 = cat_w(lo(t695), t697);
						let t699: [uint32x4_t; 8] = lo(t698);
						let t700: [uint32x4_t; 8] = hi(t698);
						let t701 = addrs(t699, t700, t620);
						let mut t702 = [Z; 16];
						t702 = ldj_u64(|j| (t701[j] as *const u8) as *const u8);
						x152 = t702;
						let t703: [uint32x4_t; 8] = lo(x148);
						let t704 = and_r(t703, t41);
						let t705: [uint32x4_t; 8] = lo(t704);
						let t706: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t705[r], vdupq_n_u32(63)));
						let t707: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x151[r], vnegq_s32(vreinterpretq_s32_u32(t706[r]))), vshlq_u32(x151[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t706[r])))));
						let t708: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x151[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t706[r]))));
						let t709 = cat_w(t707, t708);
						x153 = t709;
						let t710: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x152[r]));
						let t711: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x152[(r + 8)]), vshrq_n_u32::<31>(x152[r])));
						let t712 = cat_w(t710, t711);
						x154 = t712;
						let t713: u64 = 63u64;
						let t714 = splat((t713) as u32);
						let t715 = clt_r(t714, lo(x148));
						let t716 = sub_r(t714, lo(x148));
						let t717: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x148[(r + 8)], t715[r]));
						let t718 = cat_w(t716, t717);
						x155 = t718;
						let t719: [uint32x4_t; 8] = lo(x155);
						let t720 = and_r(t719, t41);
						let t721: [uint32x4_t; 8] = lo(t720);
						let t722: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t721[r], vdupq_n_u32(63)));
						let t723: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x154[r], vreinterpretq_s32_u32(t722[r])));
						let t724: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x154[(r + 8)], vreinterpretq_s32_u32(t722[r])), vshlq_u32(x154[r], vsubq_s32(vreinterpretq_s32_u32(t722[r]), vdupq_n_s32(32)))));
						let t725 = cat_w(t723, t724);
						x156 = t725;
						let t726: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x153[r], x156[r]));
						let t727: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x153[(r + 8)], x156[(r + 8)]));
						let t728 = cat_w(t726, t727);
						x157 = t728;
						let t729: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x157[r], x145[r]));
						let t730: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x157[(r + 8)], x145[(r + 8)]));
						let t731 = cat_w(t729, t730);
						x158 = t731;
						let t732: u64 = 56u64;
						let t733 = splat((t732) as u32);
						let t734 = add_r(lo(x3), t733);
						let t735 = clt_r(t734, lo(x3));
						let t736: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t735[r]));
						let t737 = cat_w(lo(t734), t736);
						let t738: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t737[r]));
						let t739 = clt_r(t738, lo(x0));
						let t740 = adc_r(hi(x0), hi(t737), t739);
						let t741 = cat_w(lo(t738), t740);
						let t742: [uint32x4_t; 8] = lo(t741);
						let t743: [uint32x4_t; 8] = hi(t741);
						let t744 = addrs(t742, t743, t620);
						let mut t745 = [Z; 8];
						t745 = ldj_u32(|j| (t744[j] as *const u8) as *const u8);
						x159 = t745;
						let t746: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x159[r]))));
						let t747 = cat_w(lo(x159), lo(t746));
						x160 = t747;
						let t748: u64 = 56u64;
						let t749 = splat((t748) as u32);
						let t750 = add_r(lo(x3), t749);
						let t751 = clt_r(t750, lo(x3));
						let t752: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t751[r]));
						let t753 = cat_w(lo(t750), t752);
						x161 = t753;
						let t754: u64 = 18446744073709551608u64;
						let t755 = splat((t754) as u32);
						let t756 = splat(((t754) >> 32) as u32);
						let t757 = and_r(lo(x161), t755);
						let t758 = and_r(hi(x161), t756);
						let t759 = cat_w(t757, t758);
						x162 = t759;
						let t760: u64 = 8u64;
						let t761 = splat((t760) as u32);
						let t762 = mulhi_r(lo(x160), t761);
						let t763 = mul_r(lo(x160), t761);
						let t764 = mla_r(t762, t761, hi(x160));
						let t765 = cat_w(t763, t764);
						x163 = t765;
						let t766: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x162[r], x163[r]));
						let t767 = clt_r(t766, lo(x162));
						let t768 = adc_r(hi(x162), hi(x163), t767);
						let t769 = cat_w(lo(t766), t768);
						x164 = t769;
						let t770: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x158[r], x7[r]));
						let t771: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x158[r], x7[r]));
						let t772: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t770[r], x158[r], x7[(r + 8)]), x7[r], x158[(r + 8)]));
						let t773 = cat_w(t771, t772);
						x165 = t773;
						let t774: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x165[r]), vshlq_n_u32::<26>(x165[(r + 8)])));
						let t775: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x165[(r + 8)]));
						let t776 = cat_w(t774, t775);
						x166 = t776;
						let t777: u64 = 63u64;
						let t778 = splat((t777) as u32);
						let t779 = and_r(lo(x165), t778);
						let t780 = cat_w(lo(t779), [Z; 8]);
						x167 = t780;
						let t781: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x166[r]));
						let t782: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x166[(r + 8)]), vshrq_n_u32::<29>(x166[r])));
						let t783 = cat_w(t781, t782);
						x168 = t783;
						let t784: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x164[r], x168[r]));
						let t785 = clt_r(t784, lo(x164));
						let t786 = adc_r(hi(x164), hi(x168), t785);
						let t787 = cat_w(lo(t784), t786);
						x169 = t787;
						let t788: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x169[r]));
						let t789 = clt_r(t788, lo(x0));
						let t790 = adc_r(hi(x0), hi(x169), t789);
						let t791 = cat_w(lo(t788), t790);
						let t792: [uint32x4_t; 8] = lo(t791);
						let t793: [uint32x4_t; 8] = hi(t791);
						let t794 = addrs(t792, t793, t620);
						let mut t795 = [Z; 16];
						t795 = ldj_u64(|j| (t794[j] as *const u8) as *const u8);
						x170 = t795;
						let t796: u64 = 8u64;
						let t797 = splat((t796) as u32);
						let t798 = add_r(lo(x169), t797);
						let t799 = clt_r(t798, lo(x169));
						let t800: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x169[(r + 8)], Z, t799[r]));
						let t801 = cat_w(lo(t798), t800);
						let t802: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t801[r]));
						let t803 = clt_r(t802, lo(x0));
						let t804 = adc_r(hi(x0), hi(t801), t803);
						let t805 = cat_w(lo(t802), t804);
						let t806: [uint32x4_t; 8] = lo(t805);
						let t807: [uint32x4_t; 8] = hi(t805);
						let t808 = addrs(t806, t807, t620);
						let mut t809 = [Z; 16];
						t809 = ldj_u64(|j| (t808[j] as *const u8) as *const u8);
						x171 = t809;
						let t810: [uint32x4_t; 8] = lo(x167);
						let t811 = and_r(t810, t41);
						let t812: [uint32x4_t; 8] = lo(t811);
						let t813: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t812[r], vdupq_n_u32(63)));
						let t814: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x170[r], vnegq_s32(vreinterpretq_s32_u32(t813[r]))), vshlq_u32(x170[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t813[r])))));
						let t815: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x170[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t813[r]))));
						let t816 = cat_w(t814, t815);
						x172 = t816;
						let t817: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x171[r]));
						let t818: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x171[(r + 8)]), vshrq_n_u32::<31>(x171[r])));
						let t819 = cat_w(t817, t818);
						x173 = t819;
						let t820: u64 = 63u64;
						let t821 = splat((t820) as u32);
						let t822 = clt_r(t821, lo(x167));
						let t823 = sub_r(t821, lo(x167));
						let t824: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x167[(r + 8)], t822[r]));
						let t825 = cat_w(t823, t824);
						x174 = t825;
						let t826: [uint32x4_t; 8] = lo(x174);
						let t827 = and_r(t826, t41);
						let t828: [uint32x4_t; 8] = lo(t827);
						let t829: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t828[r], vdupq_n_u32(63)));
						let t830: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x173[r], vreinterpretq_s32_u32(t829[r])));
						let t831: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x173[(r + 8)], vreinterpretq_s32_u32(t829[r])), vshlq_u32(x173[r], vsubq_s32(vreinterpretq_s32_u32(t829[r]), vdupq_n_s32(32)))));
						let t832 = cat_w(t830, t831);
						x175 = t832;
						let t833: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x172[r], x175[r]));
						let t834: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x172[(r + 8)], x175[(r + 8)]));
						let t835 = cat_w(t833, t834);
						x176 = t835;
						let t836: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x176[r], x9[r]));
						let t837: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x176[(r + 8)], x9[(r + 8)]));
						let t838 = cat_w(t836, t837);
						x177 = t838;
						let t839: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x177[r]));
						let t840 = clt_r(t839, lo(x8));
						let t841 = adc_r(hi(x8), hi(x177), t840);
						let t842 = cat_w(lo(t839), t841);
						x178 = t842;
						x179 = x178;
						x26 = bsl_w(t620, x179, x26);
					}
					let t843 = bic_r(t615, t619);
					{
						let t844: u64 = 12u64;
						let t845 = splat((t844) as u32);
						let t846 = add_r(lo(x3), t845);
						let t847 = clt_r(t846, lo(x3));
						let t848: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t847[r]));
						let t849 = cat_w(lo(t846), t848);
						let t850: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t849[r]));
						let t851 = clt_r(t850, lo(x0));
						let t852 = adc_r(hi(x0), hi(t849), t851);
						let t853 = cat_w(lo(t850), t852);
						let t854: [uint32x4_t; 8] = lo(t853);
						let t855: [uint32x4_t; 8] = hi(t853);
						let t856 = addrs(t854, t855, t843);
						let mut t857 = [Z; 8];
						t857 = ldj_u32(|j| (t856[j] as *const u8) as *const u8);
						x180 = t857;
						let t858 = cat_w(lo(x180), [Z; 8]);
						x181 = t858;
						x182 = 1u64;
						let t859: [uint32x4_t; 8] = lo(x181);
						let t860 = and_r(t859, t41);
						let t861: u64 = x182;
						let t862 = splat((t861) as u32);
						let t863 = splat(((t861) >> 32) as u32);
						let t864: [uint32x4_t; 8] = lo(t860);
						let t865: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t864[r], vdupq_n_u32(63)));
						let t866: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t862[r], vreinterpretq_s32_u32(t865[r])));
						let t867: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t863[r], vreinterpretq_s32_u32(t865[r])), vshlq_u32(t862[r], vsubq_s32(vreinterpretq_s32_u32(t865[r]), vdupq_n_s32(32)))));
						let t868 = cat_w(t866, t867);
						x183 = t868;
						let t869: u64 = 18446744073709551615u64;
						let t870 = splat((t869) as u32);
						let t871 = splat(((t869) >> 32) as u32);
						let t872 = add_r(lo(x183), t870);
						let t873 = clt_r(t872, lo(x183));
						let t874 = adc_r(hi(x183), t871, t873);
						let t875 = cat_w(lo(t872), t874);
						x184 = t875;
						let t876: u64 = 64u64;
						let t877 = splat((t876) as u32);
						let t878: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x181[r], x181[(r + 8)], t877[r], Z));
						let t879 = mvn_r(t878);
						let t880: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t879[r]));
						x185 = t880;
						x186 = 18446744073709551615u64;
						let t881 = cne_r(x185, t63);
						let mut t882 = [Z; 16];
						let t883 = and_r(t843, t881);
						let t884 = bic_r(t843, t881);
						{
							let t885 = splat64(x186);
							t882 = bsl_w(t883, t885, t882);
						}
						{
							t882 = bsl_w(t884, x184, t882);
						}
						x187 = t882;
						let t886: u64 = 16u64;
						let t887 = splat((t886) as u32);
						let t888 = add_r(lo(x3), t887);
						let t889 = clt_r(t888, lo(x3));
						let t890: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t889[r]));
						let t891 = cat_w(lo(t888), t890);
						let t892: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t891[r]));
						let t893 = clt_r(t892, lo(x0));
						let t894 = adc_r(hi(x0), hi(t891), t893);
						let t895 = cat_w(lo(t892), t894);
						let t896: [uint32x4_t; 8] = lo(t895);
						let t897: [uint32x4_t; 8] = hi(t895);
						let t898 = addrs(t896, t897, t843);
						let mut t899 = [Z; 8];
						t899 = ldj_u32(|j| (t898[j] as *const u8) as *const u8);
						x188 = t899;
						let t900 = cat_w(lo(x188), [Z; 8]);
						x189 = t900;
						let t901: u64 = 56u64;
						let t902 = splat((t901) as u32);
						let t903 = add_r(lo(x3), t902);
						let t904 = clt_r(t903, lo(x3));
						let t905: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t904[r]));
						let t906 = cat_w(lo(t903), t905);
						let t907: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t906[r]));
						let t908 = clt_r(t907, lo(x0));
						let t909 = adc_r(hi(x0), hi(t906), t908);
						let t910 = cat_w(lo(t907), t909);
						let t911: [uint32x4_t; 8] = lo(t910);
						let t912: [uint32x4_t; 8] = hi(t910);
						let t913 = addrs(t911, t912, t843);
						let mut t914 = [Z; 8];
						t914 = ldj_u32(|j| (t913[j] as *const u8) as *const u8);
						x190 = t914;
						let t915: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(x190[r]))));
						let t916 = cat_w(lo(x190), lo(t915));
						x191 = t916;
						let t917: u64 = 56u64;
						let t918 = splat((t917) as u32);
						let t919 = add_r(lo(x3), t918);
						let t920 = clt_r(t919, lo(x3));
						let t921: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t920[r]));
						let t922 = cat_w(lo(t919), t921);
						x192 = t922;
						let t923: u64 = 18446744073709551608u64;
						let t924 = splat((t923) as u32);
						let t925 = splat(((t923) >> 32) as u32);
						let t926 = and_r(lo(x192), t924);
						let t927 = and_r(hi(x192), t925);
						let t928 = cat_w(t926, t927);
						x193 = t928;
						let t929: u64 = 8u64;
						let t930 = splat((t929) as u32);
						let t931 = mulhi_r(lo(x191), t930);
						let t932 = mul_r(lo(x191), t930);
						let t933 = mla_r(t931, t930, hi(x191));
						let t934 = cat_w(t932, t933);
						x194 = t934;
						let t935: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x193[r], x194[r]));
						let t936 = clt_r(t935, lo(x193));
						let t937 = adc_r(hi(x193), hi(x194), t936);
						let t938 = cat_w(lo(t935), t937);
						x195 = t938;
						let t939: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x189[r], x7[r]));
						let t940: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x189[r], x7[r]));
						let t941: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t939[r], x189[r], x7[(r + 8)]), x7[r], x189[(r + 8)]));
						let t942 = cat_w(t940, t941);
						x196 = t942;
						let t943: u64 = 63u64;
						let t944 = splat((t943) as u32);
						let t945 = add_r(lo(x196), t944);
						let t946 = clt_r(t945, lo(x196));
						let t947: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x196[(r + 8)], Z, t946[r]));
						let t948 = cat_w(lo(t945), t947);
						x197 = t948;
						let t949: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x197[r]), vshlq_n_u32::<26>(x197[(r + 8)])));
						let t950: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x197[(r + 8)]));
						let t951 = cat_w(t949, t950);
						x198 = t951;
						let t952: u64 = 1u64;
						let t953 = splat((t952) as u32);
						let t954 = add_r(lo(x198), t953);
						let t955 = clt_r(t954, lo(x198));
						let t956: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x198[(r + 8)], Z, t955[r]));
						let t957 = cat_w(lo(t954), t956);
						x199 = t957;
						let t958: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<6>(x199[r]));
						let t959: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<6>(x199[(r + 8)]), vshrq_n_u32::<26>(x199[r])));
						let t960 = cat_w(t958, t959);
						x200 = t960;
						let t961: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x5[r]), vshlq_n_u32::<25>(x5[(r + 8)])));
						let t962: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x5[(r + 8)]));
						let t963 = cat_w(t961, t962);
						x201 = t963;
						let t964: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x201[r], x7[r]));
						let t965: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x201[r], x7[r]));
						let t966: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t964[r], x201[r], x7[(r + 8)]), x7[r], x201[(r + 8)]));
						let t967 = cat_w(t965, t966);
						x202 = t967;
						let t968: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x202[r]), vshlq_n_u32::<26>(x202[(r + 8)])));
						let t969: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x202[(r + 8)]));
						let t970 = cat_w(t968, t969);
						x203 = t970;
						let t971: u64 = 63u64;
						let t972 = splat((t971) as u32);
						let t973 = and_r(lo(x202), t972);
						let t974 = cat_w(lo(t973), [Z; 8]);
						x204 = t974;
						let t975: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x203[r]));
						let t976: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x203[(r + 8)]), vshrq_n_u32::<29>(x203[r])));
						let t977 = cat_w(t975, t976);
						x205 = t977;
						let t978: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x195[r], x205[r]));
						let t979 = clt_r(t978, lo(x195));
						let t980 = adc_r(hi(x195), hi(x205), t979);
						let t981 = cat_w(lo(t978), t980);
						x206 = t981;
						let t982: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x206[r]));
						let t983 = clt_r(t982, lo(x0));
						let t984 = adc_r(hi(x0), hi(x206), t983);
						let t985 = cat_w(lo(t982), t984);
						let t986: [uint32x4_t; 8] = lo(t985);
						let t987: [uint32x4_t; 8] = hi(t985);
						let t988 = addrs(t986, t987, t843);
						let mut t989 = [Z; 16];
						t989 = ldj_u64(|j| (t988[j] as *const u8) as *const u8);
						x207 = t989;
						let t990: u64 = 8u64;
						let t991 = splat((t990) as u32);
						let t992 = add_r(lo(x206), t991);
						let t993 = clt_r(t992, lo(x206));
						let t994: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x206[(r + 8)], Z, t993[r]));
						let t995 = cat_w(lo(t992), t994);
						let t996: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t995[r]));
						let t997 = clt_r(t996, lo(x0));
						let t998 = adc_r(hi(x0), hi(t995), t997);
						let t999 = cat_w(lo(t996), t998);
						let t1000: [uint32x4_t; 8] = lo(t999);
						let t1001: [uint32x4_t; 8] = hi(t999);
						let t1002 = addrs(t1000, t1001, t843);
						let mut t1003 = [Z; 16];
						t1003 = ldj_u64(|j| (t1002[j] as *const u8) as *const u8);
						x208 = t1003;
						let t1004: [uint32x4_t; 8] = lo(x204);
						let t1005 = and_r(t1004, t41);
						let t1006: [uint32x4_t; 8] = lo(t1005);
						let t1007: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1006[r], vdupq_n_u32(63)));
						let t1008: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x207[r], vnegq_s32(vreinterpretq_s32_u32(t1007[r]))), vshlq_u32(x207[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t1007[r])))));
						let t1009: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x207[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t1007[r]))));
						let t1010 = cat_w(t1008, t1009);
						x209 = t1010;
						let t1011: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x208[r]));
						let t1012: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x208[(r + 8)]), vshrq_n_u32::<31>(x208[r])));
						let t1013 = cat_w(t1011, t1012);
						x210 = t1013;
						let t1014: u64 = 63u64;
						let t1015 = splat((t1014) as u32);
						let t1016 = clt_r(t1015, lo(x204));
						let t1017 = sub_r(t1015, lo(x204));
						let t1018: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x204[(r + 8)], t1016[r]));
						let t1019 = cat_w(t1017, t1018);
						x211 = t1019;
						let t1020: [uint32x4_t; 8] = lo(x211);
						let t1021 = and_r(t1020, t41);
						let t1022: [uint32x4_t; 8] = lo(t1021);
						let t1023: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1022[r], vdupq_n_u32(63)));
						let t1024: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x210[r], vreinterpretq_s32_u32(t1023[r])));
						let t1025: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x210[(r + 8)], vreinterpretq_s32_u32(t1023[r])), vshlq_u32(x210[r], vsubq_s32(vreinterpretq_s32_u32(t1023[r]), vdupq_n_s32(32)))));
						let t1026 = cat_w(t1024, t1025);
						x212 = t1026;
						let t1027: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x209[r], x212[r]));
						let t1028: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x209[(r + 8)], x212[(r + 8)]));
						let t1029 = cat_w(t1027, t1028);
						x213 = t1029;
						let t1030: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x213[r], x9[r]));
						let t1031: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x213[(r + 8)], x9[(r + 8)]));
						let t1032 = cat_w(t1030, t1031);
						x214 = t1032;
						let t1033: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x201[r], x181[r]));
						let t1034: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x201[r], x181[r]));
						let t1035: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t1033[r], x201[r], x181[(r + 8)]), x181[r], x201[(r + 8)]));
						let t1036 = cat_w(t1034, t1035);
						x215 = t1036;
						let t1037: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x200[r], x215[r]));
						let t1038 = clt_r(t1037, lo(x200));
						let t1039 = adc_r(hi(x200), hi(x215), t1038);
						let t1040 = cat_w(lo(t1037), t1039);
						x216 = t1040;
						let t1041: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x216[r]), vshlq_n_u32::<26>(x216[(r + 8)])));
						let t1042: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x216[(r + 8)]));
						let t1043 = cat_w(t1041, t1042);
						x217 = t1043;
						let t1044: u64 = 63u64;
						let t1045 = splat((t1044) as u32);
						let t1046 = and_r(lo(x216), t1045);
						let t1047 = cat_w(lo(t1046), [Z; 8]);
						x218 = t1047;
						let t1048: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x217[r]));
						let t1049: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x217[(r + 8)]), vshrq_n_u32::<29>(x217[r])));
						let t1050 = cat_w(t1048, t1049);
						x219 = t1050;
						let t1051: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x195[r], x219[r]));
						let t1052 = clt_r(t1051, lo(x195));
						let t1053 = adc_r(hi(x195), hi(x219), t1052);
						let t1054 = cat_w(lo(t1051), t1053);
						x220 = t1054;
						let t1055: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x220[r]));
						let t1056 = clt_r(t1055, lo(x0));
						let t1057 = adc_r(hi(x0), hi(x220), t1056);
						let t1058 = cat_w(lo(t1055), t1057);
						let t1059: [uint32x4_t; 8] = lo(t1058);
						let t1060: [uint32x4_t; 8] = hi(t1058);
						let t1061 = addrs(t1059, t1060, t843);
						let mut t1062 = [Z; 16];
						t1062 = ldj_u64(|j| (t1061[j] as *const u8) as *const u8);
						x221 = t1062;
						let t1063: u64 = 8u64;
						let t1064 = splat((t1063) as u32);
						let t1065 = add_r(lo(x220), t1064);
						let t1066 = clt_r(t1065, lo(x220));
						let t1067: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x220[(r + 8)], Z, t1066[r]));
						let t1068 = cat_w(lo(t1065), t1067);
						let t1069: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t1068[r]));
						let t1070 = clt_r(t1069, lo(x0));
						let t1071 = adc_r(hi(x0), hi(t1068), t1070);
						let t1072 = cat_w(lo(t1069), t1071);
						let t1073: [uint32x4_t; 8] = lo(t1072);
						let t1074: [uint32x4_t; 8] = hi(t1072);
						let t1075 = addrs(t1073, t1074, t843);
						let mut t1076 = [Z; 16];
						t1076 = ldj_u64(|j| (t1075[j] as *const u8) as *const u8);
						x222 = t1076;
						let t1077: [uint32x4_t; 8] = lo(x218);
						let t1078 = and_r(t1077, t41);
						let t1079: [uint32x4_t; 8] = lo(t1078);
						let t1080: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1079[r], vdupq_n_u32(63)));
						let t1081: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x221[r], vnegq_s32(vreinterpretq_s32_u32(t1080[r]))), vshlq_u32(x221[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t1080[r])))));
						let t1082: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x221[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t1080[r]))));
						let t1083 = cat_w(t1081, t1082);
						x223 = t1083;
						let t1084: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x222[r]));
						let t1085: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x222[(r + 8)]), vshrq_n_u32::<31>(x222[r])));
						let t1086 = cat_w(t1084, t1085);
						x224 = t1086;
						let t1087: u64 = 63u64;
						let t1088 = splat((t1087) as u32);
						let t1089 = clt_r(t1088, lo(x218));
						let t1090 = sub_r(t1088, lo(x218));
						let t1091: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x218[(r + 8)], t1089[r]));
						let t1092 = cat_w(t1090, t1091);
						x225 = t1092;
						let t1093: [uint32x4_t; 8] = lo(x225);
						let t1094 = and_r(t1093, t41);
						let t1095: [uint32x4_t; 8] = lo(t1094);
						let t1096: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1095[r], vdupq_n_u32(63)));
						let t1097: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x224[r], vreinterpretq_s32_u32(t1096[r])));
						let t1098: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x224[(r + 8)], vreinterpretq_s32_u32(t1096[r])), vshlq_u32(x224[r], vsubq_s32(vreinterpretq_s32_u32(t1096[r]), vdupq_n_s32(32)))));
						let t1099 = cat_w(t1097, t1098);
						x226 = t1099;
						let t1100: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x223[r], x226[r]));
						let t1101: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x223[(r + 8)], x226[(r + 8)]));
						let t1102 = cat_w(t1100, t1101);
						x227 = t1102;
						let t1103: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x227[r], x187[r]));
						let t1104: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x227[(r + 8)], x187[(r + 8)]));
						let t1105 = cat_w(t1103, t1104);
						x228 = t1105;
						let t1106: u64 = 127u64;
						let t1107 = splat((t1106) as u32);
						let t1108 = and_r(lo(x228), t1107);
						let t1109 = cat_w(lo(t1108), [Z; 8]);
						x229 = t1109;
						let t1110: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<7>(x228[r]), vshlq_n_u32::<25>(x228[(r + 8)])));
						let t1111: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<7>(x228[(r + 8)]));
						let t1112 = cat_w(t1110, t1111);
						x230 = t1112;
						let t1113: u64 = 127u64;
						let t1114 = splat((t1113) as u32);
						let t1115 = and_r(lo(x5), t1114);
						let t1116 = cat_w(lo(t1115), [Z; 8]);
						x231 = t1116;
						let t1117: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(x231[r], x229[r]));
						let t1118: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(x231[r], x229[r]));
						let t1119: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t1117[r], x231[r], x229[(r + 8)]), x229[r], x231[(r + 8)]));
						let t1120 = cat_w(t1118, t1119);
						x232 = t1120;
						let t1121: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x230[r], x232[r]));
						let t1122 = clt_r(t1121, lo(x230));
						let t1123 = adc_r(hi(x230), hi(x232), t1122);
						let t1124 = cat_w(lo(t1121), t1123);
						x233 = t1124;
						x234 = 1u64;
						let t1125: [uint32x4_t; 8] = lo(x229);
						let t1126 = and_r(t1125, t41);
						let t1127: u64 = x234;
						let t1128 = splat((t1127) as u32);
						let t1129 = splat(((t1127) >> 32) as u32);
						let t1130: [uint32x4_t; 8] = lo(t1126);
						let t1131: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1130[r], vdupq_n_u32(63)));
						let t1132: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t1128[r], vreinterpretq_s32_u32(t1131[r])));
						let t1133: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t1129[r], vreinterpretq_s32_u32(t1131[r])), vshlq_u32(t1128[r], vsubq_s32(vreinterpretq_s32_u32(t1131[r]), vdupq_n_s32(32)))));
						let t1134 = cat_w(t1132, t1133);
						x235 = t1134;
						let t1135: u64 = 18446744073709551615u64;
						let t1136 = splat((t1135) as u32);
						let t1137 = splat(((t1135) >> 32) as u32);
						let t1138 = add_r(lo(x235), t1136);
						let t1139 = clt_r(t1138, lo(x235));
						let t1140 = adc_r(hi(x235), t1137, t1139);
						let t1141 = cat_w(lo(t1138), t1140);
						x236 = t1141;
						let t1142: u64 = 64u64;
						let t1143 = splat((t1142) as u32);
						let t1144: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x229[r], x229[(r + 8)], t1143[r], Z));
						let t1145 = mvn_r(t1144);
						let t1146: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t1145[r]));
						x237 = t1146;
						x238 = 18446744073709551615u64;
						let t1147 = cne_r(x237, t63);
						let mut t1148 = [Z; 16];
						let t1149 = and_r(t843, t1147);
						let t1150 = bic_r(t843, t1147);
						{
							let t1151 = splat64(x238);
							t1148 = bsl_w(t1149, t1151, t1148);
						}
						{
							t1148 = bsl_w(t1150, x236, t1148);
						}
						x239 = t1148;
						let t1152: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<6>(x233[r]), vshlq_n_u32::<26>(x233[(r + 8)])));
						let t1153: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<6>(x233[(r + 8)]));
						let t1154 = cat_w(t1152, t1153);
						x240 = t1154;
						let t1155: u64 = 63u64;
						let t1156 = splat((t1155) as u32);
						let t1157 = and_r(lo(x233), t1156);
						let t1158 = cat_w(lo(t1157), [Z; 8]);
						x241 = t1158;
						let t1159: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x240[r]));
						let t1160: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<3>(x240[(r + 8)]), vshrq_n_u32::<29>(x240[r])));
						let t1161 = cat_w(t1159, t1160);
						x242 = t1161;
						let t1162: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x11[r], x242[r]));
						let t1163 = clt_r(t1162, lo(x11));
						let t1164 = adc_r(hi(x11), hi(x242), t1163);
						let t1165 = cat_w(lo(t1162), t1164);
						x243 = t1165;
						let t1166: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x243[r]));
						let t1167 = clt_r(t1166, lo(x0));
						let t1168 = adc_r(hi(x0), hi(x243), t1167);
						let t1169 = cat_w(lo(t1166), t1168);
						let t1170: [uint32x4_t; 8] = lo(t1169);
						let t1171: [uint32x4_t; 8] = hi(t1169);
						let t1172 = addrs(t1170, t1171, t843);
						let mut t1173 = [Z; 16];
						t1173 = ldj_u64(|j| (t1172[j] as *const u8) as *const u8);
						x244 = t1173;
						let t1174: u64 = 8u64;
						let t1175 = splat((t1174) as u32);
						let t1176 = add_r(lo(x243), t1175);
						let t1177 = clt_r(t1176, lo(x243));
						let t1178: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x243[(r + 8)], Z, t1177[r]));
						let t1179 = cat_w(lo(t1176), t1178);
						let t1180: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t1179[r]));
						let t1181 = clt_r(t1180, lo(x0));
						let t1182 = adc_r(hi(x0), hi(t1179), t1181);
						let t1183 = cat_w(lo(t1180), t1182);
						let t1184: [uint32x4_t; 8] = lo(t1183);
						let t1185: [uint32x4_t; 8] = hi(t1183);
						let t1186 = addrs(t1184, t1185, t843);
						let mut t1187 = [Z; 16];
						t1187 = ldj_u64(|j| (t1186[j] as *const u8) as *const u8);
						x245 = t1187;
						let t1188: [uint32x4_t; 8] = lo(x241);
						let t1189 = and_r(t1188, t41);
						let t1190: [uint32x4_t; 8] = lo(t1189);
						let t1191: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1190[r], vdupq_n_u32(63)));
						let t1192: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x244[r], vnegq_s32(vreinterpretq_s32_u32(t1191[r]))), vshlq_u32(x244[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t1191[r])))));
						let t1193: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x244[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t1191[r]))));
						let t1194 = cat_w(t1192, t1193);
						x246 = t1194;
						let t1195: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<1>(x245[r]));
						let t1196: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_n_u32::<1>(x245[(r + 8)]), vshrq_n_u32::<31>(x245[r])));
						let t1197 = cat_w(t1195, t1196);
						x247 = t1197;
						let t1198: u64 = 63u64;
						let t1199 = splat((t1198) as u32);
						let t1200 = clt_r(t1199, lo(x241));
						let t1201 = sub_r(t1199, lo(x241));
						let t1202: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x241[(r + 8)], t1200[r]));
						let t1203 = cat_w(t1201, t1202);
						x248 = t1203;
						let t1204: [uint32x4_t; 8] = lo(x248);
						let t1205 = and_r(t1204, t41);
						let t1206: [uint32x4_t; 8] = lo(t1205);
						let t1207: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t1206[r], vdupq_n_u32(63)));
						let t1208: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x247[r], vreinterpretq_s32_u32(t1207[r])));
						let t1209: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x247[(r + 8)], vreinterpretq_s32_u32(t1207[r])), vshlq_u32(x247[r], vsubq_s32(vreinterpretq_s32_u32(t1207[r]), vdupq_n_s32(32)))));
						let t1210 = cat_w(t1208, t1209);
						x249 = t1210;
						let t1211: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x246[r], x249[r]));
						let t1212: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x246[(r + 8)], x249[(r + 8)]));
						let t1213 = cat_w(t1211, t1212);
						x250 = t1213;
						let t1214: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x250[r], x239[r]));
						let t1215: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x250[(r + 8)], x239[(r + 8)]));
						let t1216 = cat_w(t1214, t1215);
						x251 = t1216;
						let t1217: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x8[r], x214[r]));
						let t1218 = clt_r(t1217, lo(x8));
						let t1219 = adc_r(hi(x8), hi(x214), t1218);
						let t1220 = cat_w(lo(t1217), t1219);
						x252 = t1220;
						let t1221: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x252[r], x251[r]));
						let t1222 = clt_r(t1221, lo(x252));
						let t1223 = adc_r(hi(x252), hi(x251), t1222);
						let t1224 = cat_w(lo(t1221), t1223);
						x253 = t1224;
						x254 = x253;
						x26 = bsl_w(t843, x254, x26);
					}
					x255 = x26;
					x18 = bsl_w(t615, x255, x18);
				}
				let t1225 = and_r(t337, live);
				if any(&t1225) {
					x256 = x18;
					x13 = bsl_w(t1225, x256, x13);
				}
			}
			let t1226 = and_r(t190, live);
			if any(&t1226) {
				x257 = x13;
				x12 = bsl_w(t1226, x257, x12);
			}
		}
		let t1227 = and_r(t73, live);
		if any(&t1227) {
			x258 = x12;
			x10 = bsl_w(t1227, x258, x10);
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
unsafe fn b74_llll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t26 = b72_l_p(l, lid0, live, x11);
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

/// `clif_rows_get`.
#[inline(always)]
unsafe fn b75_lsll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t12 = b76_lsl_p(l, lid0, live, x0, x4, x6);
	x8 = t12;
	let t13 = b67_llll_p(l, lid0, live, x0, x8, x7, x5);
	x9 = t13;
	res = x9;
	return res;
}

/// `clif_rows_col`.
#[inline(always)]
unsafe fn b76_lsl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn consolidate_rowsout_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "consolidate_rowsout: a group of one SIMD group (32 threads)");
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let x3: *const u8 = *argv.add(3);
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t4784: bool = !(arg6).is_null();
	if t4784 {
		let mut t4785: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t4785 {
			t4785 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t4786: bool = t4785;
		if !t4786 {
			t4786 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t4784 = t4786;
	}
	if t4784 {
		return;
	}
	{
		let lid0 = 0u32;
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0];
		'chunk: {
			b0_r0r1r2sr4r5g_f(l, lid0, arg0, arg1, arg2, x3, arg4, arg5);
		}
	}
}
