//! `consolidate_xpasses_again` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `consolidate_xpasses_again_inner`.
#[inline]
unsafe fn b0_r0r1r2sr4r5g_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Full rounds: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			't0: {
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t1: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32));
				if !t1 {
					let t2 = b1_s_f(l, lid0, x9);
					t1 = t2;
				}
				if t1 {
					b2_sss_f(l, lid0, x8, x3, 0u32);
					break 't0;
				}
				let t3 = b3_r0o1o2so4o5_f(l, lid0, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
				x10 = t3;
				let mut t4 = [Z; 8];
				let t5 = mvn_r(x10);
				{
					let t6 = splat(1u32);
					t4 = bsl_r(x10, t6, t4);
				}
				{
					let t7 = [Z; 8];
					t4 = bsl_r(t5, t7, t4);
				}
				(x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t4[7]));
				if any(&x10) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t8 = [Z; 8];
				let t9 = mvn_r(x10);
				if any(&x10) {
					let t10: [uint32x4_t; 8];
					let t11 = bits(&x10);
					if t11.count_ones() <= 2 {
						let mut t12 = [0u32; 32];
						let mut t13 = t11;
						while t13 != 0 {
							let j = t13.trailing_zeros() as usize;
							t13 &= t13 - 1;
							let t14 = b4_r0o1o2so4o5_f(l, lid0, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
							t12[j] = t14;
						}
						t10 = regs8(t12);
					} else {
						let t15 = b4_r0o1o2so4o5_p(l, lid0, x10, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
						let t16 = splat(t15);
						t10 = t16;
					}
					t8 = bsl_r(x10, t10, t8);
				}
				{
					let t17 = [Z; 8];
					t8 = bsl_r(t9, t17, t8);
				}
				b2_ssl_f(l, lid0, x8, x3, t8);
			}
			let t18 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		let mut t19 = live;
		loop {
			// Lanes part: each its own rounds.
			let t20 = splat(if ((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) { u32::MAX } else { 0 });
			t19 = and_r(t19, t20);
			if !(any(&t19)) { break; }
			let mut t21 = [Z; 8];
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t22: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32));
			if !t22 {
				let t23 = b1_s_p(l, lid0, t19, x9);
				t22 = t23;
			}
			if t22 {
				b2_sss_p(l, lid0, t19, x8, x3, 0u32);
				t21 = orr_r(t21, t19);
			}
			let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t19[r], live[r]), t21[r]));
			if any(&t24) {
				let t25 = b3_r0o1o2so4o5_p(l, lid0, t19, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
				x10 = t25;
				let mut t26 = [Z; 8];
				let t27 = and_r(t19, x10);
				let t28 = bic_r(t19, x10);
				{
					let t29 = splat(1u32);
					t26 = bsl_r(t27, t29, t26);
				}
				{
					let t30 = [Z; 8];
					t26 = bsl_r(t28, t30, t26);
				}
				let t31 = bits(&t19);
				if t31 != 0 {
				    let j = 31 - t31.leading_zeros() as usize;
				    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t26)[j]);
				}
				let t32 = and_r(x10, t19);
				if any(&t32) {
					if any(&t19) { (x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32)); }
				}
				let mut t33 = [Z; 8];
				let t34 = and_r(t19, x10);
				let t35 = bic_r(t19, x10);
				if any(&t34) {
					let t36: [uint32x4_t; 8];
					let t37 = bits(&t34);
					if t37.count_ones() <= 2 {
						let mut t38 = [0u32; 32];
						let mut t39 = t37;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							let t40 = b4_r0o1o2so4o5_f(l, lid0, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
							t38[j] = t40;
						}
						t36 = regs8(t38);
					} else {
						let t41 = b4_r0o1o2so4o5_p(l, lid0, t34, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
						let t42 = splat(t41);
						t36 = t42;
					}
					t33 = bsl_r(t34, t36, t33);
				}
				{
					let t43 = [Z; 8];
					t33 = bsl_r(t35, t43, t33);
				}
				b2_ssl_p(l, lid0, t19, x8, x3, t33);
			}
			let t44 = and_r(t19, live);
			let t45 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		b5_r5s_f(l, lid0, arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t46 = iota(gid0);
		let t47 = [Z; 8];
		let t48 = cne_r(t46, t47);
		let t49 = and_r(live, t48);
		{
			live = bic_r(live, t49);
		}
		if any(&live) {
			x7 = 0u32;
			let mut t50 = live;
			loop {
				// Lanes part: each its own rounds.
				let t51 = splat(if ((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) { u32::MAX } else { 0 });
				t50 = and_r(t50, t51);
				if !(any(&t50)) { break; }
				let mut t52 = [Z; 8];
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t53: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32));
				if !t53 {
					let t54 = b1_s_p(l, lid0, t50, x9);
					t53 = t54;
				}
				if t53 {
					b2_sss_p(l, lid0, t50, x8, x3, 0u32);
					t52 = orr_r(t52, t50);
				}
				let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t50[r], live[r]), t52[r]));
				if any(&t55) {
					let t56 = b3_r0o1o2so4o5_p(l, lid0, t50, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
					x10 = t56;
					let mut t57 = [Z; 8];
					let t58 = and_r(t50, x10);
					let t59 = bic_r(t50, x10);
					{
						let t60 = splat(1u32);
						t57 = bsl_r(t58, t60, t57);
					}
					{
						t57 = bsl_r(t59, t47, t57);
					}
					let t61 = bits(&t50);
					if t61 != 0 {
					    let j = 31 - t61.leading_zeros() as usize;
					    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t57)[j]);
					}
					let t62 = and_r(x10, t50);
					if any(&t62) {
						if any(&t50) { (x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32)); }
					}
					let mut t63 = [Z; 8];
					let t64 = and_r(t50, x10);
					let t65 = bic_r(t50, x10);
					if any(&t64) {
						let t66: [uint32x4_t; 8];
						let t67 = bits(&t64);
						if t67.count_ones() <= 2 {
							let mut t68 = [0u32; 32];
							let mut t69 = t67;
							while t69 != 0 {
								let j = t69.trailing_zeros() as usize;
								t69 &= t69 - 1;
								let t70 = b4_r0o1o2so4o5_f(l, lid0, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
								t68[j] = t70;
							}
							t66 = regs8(t68);
						} else {
							let t71 = b4_r0o1o2so4o5_p(l, lid0, t64, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
							let t72 = splat(t71);
							t66 = t72;
						}
						t63 = bsl_r(t64, t66, t63);
					}
					{
						t63 = bsl_r(t65, t47, t63);
					}
					b2_ssl_p(l, lid0, t50, x8, x3, t63);
				}
				let t73 = and_r(t50, live);
				let t74 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			b5_r5s_p(l, lid0, live, arg5, x3);
		}
	}
}

/// `delta_stopped`.
#[inline(always)]
unsafe fn b1_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (((x0.wrapping_add((90u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	if !t0 {
		t0 = (((x0.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	}
	res = t0;
	return res;
}

/// `delta_stopped`.
#[inline(always)]
unsafe fn b1_s_f(l: &Launch, lid0: u32, x0: *const u8) -> bool {
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let mut t0: bool = (((x0.wrapping_add((90u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	if !t0 {
		t0 = (((x0.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	}
	res = t0;
	return res;
}

/// `delta_set_grid`.
#[inline(always)]
unsafe fn b2_sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: *const u8, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(((((0u32).wrapping_add((x1 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	let t0: u32;
	if (((x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = (((x2).wrapping_add(32u32)).wrapping_sub(1u32)).checked_div(32u32).unwrap_or(0);
	}
	(x0.wrapping_add(((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `delta_set_grid`.
#[inline(always)]
unsafe fn b2_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(((((0u32).wrapping_add((x1 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	let t0: u32;
	if (((x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = (((x2).wrapping_add(32u32)).wrapping_sub(1u32)).checked_div(32u32).unwrap_or(0);
	}
	(x0.wrapping_add(((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `delta_set_grid`.
#[inline(always)]
unsafe fn b2_ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: *const u8, x2: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    (x0.wrapping_add(((((0u32).wrapping_add((x1 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x2)[j]);
	}
	let t1: u32;
	if (((x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (0u32)) {
		let t2 = (bits(&live).trailing_zeros() as usize).min(31);
		let t3 = words8(x2);
		let t4 = { let j = t2; t3[j] };
		t1 = t4;
	} else {
		let t5 = splat(32u32);
		let t6 = add_r(x2, t5);
		let t7 = splat(1u32);
		let t8 = sub_r(t6, t7);
		let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t8[r], vdupq_n_s32(-5)));
		let t10 = (bits(&live).trailing_zeros() as usize).min(31);
		let t11 = words8(t9);
		let t12 = { let j = t10; t11[j] };
		t1 = t12;
	}
	(x0.wrapping_add(((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `delta_set_grid`.
#[inline(always)]
unsafe fn b2_ssl_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: [uint32x4_t; 8]) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(((((0u32).wrapping_add((x1 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(x2[7]));
	let t0: u32;
	if (((x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (0u32)) {
		let t1 = words8(x2);
		let t2 = { let j = 0usize; t1[j] };
		t0 = t2;
	} else {
		let t3 = splat(32u32);
		let t4 = add_r(x2, t3);
		let t5 = splat(1u32);
		let t6 = sub_r(t4, t5);
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t6[r], vdupq_n_s32(-5)));
		let t8 = words8(t7);
		let t9 = { let j = 0usize; t8[j] };
		t0 = t9;
	}
	(x0.wrapping_add(((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `consolidate_xpasses_more`.
#[inline(always)]
unsafe fn b3_r0o1o2so4o5_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1_x1: *const u8, arg2_x2: *const u8, x3: *const u8, arg4_x4: *const u8, arg5_x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b6_r0o1o2s_p(l, lid0, live, arg0, arg1_x1, arg2_x2, ((1i32) != 0));
	let t1 = b8_r0s_p(l, lid0, live, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = b7_ss_p(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36u64 as usize) as *const u32).read_unaligned());
	let t3 = b8_r0s_p(l, lid0, live, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = t3;
	let t4 = b9_s_p(l, lid0, live, t2.as_ptr());
	if t4 {
		let t5 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = t5;
		return res;
	}
	let t6 = b11_s_p(l, lid0, live, t2.as_ptr());
	let t7 = b10_sss_p(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t6);
	x9 = t7;
	let t8 = b12_s_p(l, lid0, live, t0.as_ptr());
	let t9 = iota(0u32);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32((t8.as_ptr() as *const u8) as *const u8, t10, 184);
	let t12 = b13_s_p(l, lid0, live, t2.as_ptr());
	let t13 = splat(t12);
	let t14 = mul_r(t11, t13);
	let t15 = b10_ssl_p(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t14);
	x10 = t15;
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x9 { u32::MAX } else { 0 }), x10[r]));
	res = t16;
	return res;
}

/// `consolidate_xpasses_more`.
#[inline(always)]
unsafe fn b3_r0o1o2so4o5_f(l: &Launch, lid0: u32, arg0: *const u8, arg1_x1: *const u8, arg2_x2: *const u8, x3: *const u8, arg4_x4: *const u8, arg5_x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = b6_r0o1o2s_f(l, lid0, arg0, arg1_x1, arg2_x2, ((1i32) != 0));
	let t1 = b8_r0s_f(l, lid0, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = b7_ss_f(l, lid0, t1, (t0.as_ptr().wrapping_add(36u64 as usize) as *const u32).read_unaligned());
	let t3 = b8_r0s_f(l, lid0, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = t3;
	let t4 = b9_s_f(l, lid0, t2.as_ptr());
	if t4 {
		let t5 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = t5;
		return res;
	}
	let t6 = b11_s_f(l, lid0, t2.as_ptr());
	let t7 = b10_sss_f(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t6);
	x9 = t7;
	let t8 = b12_s_f(l, lid0, t0.as_ptr());
	let t9 = iota(0u32);
	let t10 = ld_u32((t8.as_ptr() as *const u8) as *const u8, t9, 184);
	let t11 = b13_s_f(l, lid0, t2.as_ptr());
	let t12 = splat(t11);
	let t13 = mul_r(t10, t12);
	let t14 = b10_ssl_f(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t13);
	x10 = t14;
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x9 { u32::MAX } else { 0 }), x10[r]));
	res = t15;
	return res;
}

/// `consolidate_xpasses_items_n`.
#[inline(always)]
unsafe fn b4_r0o1o2so4o5_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1_x1: *const u8, arg2_x2: *const u8, x3: *const u8, arg4_x4: *const u8, arg5_x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = b6_r0o1o2s_p(l, lid0, live, arg0, arg1_x1, arg2_x2, ((1i32) != 0));
	let t1 = b8_r0s_p(l, lid0, live, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = b7_ss_p(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36u64 as usize) as *const u32).read_unaligned());
	let t3 = b8_r0s_p(l, lid0, live, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = t3;
	let t4 = b9_s_p(l, lid0, live, t2.as_ptr());
	let t5: u32;
	if t4 {
		t5 = 0u32;
	} else {
		let t6 = b11_s_p(l, lid0, live, t2.as_ptr());
		let t7 = b14_sss_p(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t6);
		let t8 = b12_s_p(l, lid0, live, t0.as_ptr());
		let t9 = iota(0u32);
		let t10 = ix_on(live, t9);
		let t11 = ld_u32((t8.as_ptr() as *const u8) as *const u8, t10, 184);
		let t12 = b13_s_p(l, lid0, live, t2.as_ptr());
		let t13 = splat(t12);
		let t14 = mul_r(t11, t13);
		let t15 = b14_ssl_p(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t14);
		let t16 = splat(t7);
		let t17 = add_r(t16, t15);
		let t18 = (bits(&live).trailing_zeros() as usize).min(31);
		let t19 = words8(t17);
		let t20 = { let j = t18; t19[j] };
		t5 = t20;
	}
	res = t5;
	return res;
}

/// `consolidate_xpasses_items_n`.
#[inline(always)]
unsafe fn b4_r0o1o2so4o5_f(l: &Launch, lid0: u32, arg0: *const u8, arg1_x1: *const u8, arg2_x2: *const u8, x3: *const u8, arg4_x4: *const u8, arg5_x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b6_r0o1o2s_f(l, lid0, arg0, arg1_x1, arg2_x2, ((1i32) != 0));
	let t1 = b8_r0s_f(l, lid0, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = b7_ss_f(l, lid0, t1, (t0.as_ptr().wrapping_add(36u64 as usize) as *const u32).read_unaligned());
	let t3 = b8_r0s_f(l, lid0, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = t3;
	let t4 = b9_s_f(l, lid0, t2.as_ptr());
	let t5: u32;
	if t4 {
		t5 = 0u32;
	} else {
		let t6 = b11_s_f(l, lid0, t2.as_ptr());
		let t7 = b14_sss_f(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t6);
		let t8 = b12_s_f(l, lid0, t0.as_ptr());
		let t9 = iota(0u32);
		let t10 = ld_u32((t8.as_ptr() as *const u8) as *const u8, t9, 184);
		let t11 = b13_s_f(l, lid0, t2.as_ptr());
		let t12 = splat(t11);
		let t13 = mul_r(t10, t12);
		let t14 = b14_ssl_f(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t13);
		let t15 = splat(t7);
		let t16 = add_r(t15, t14);
		let t17 = words8(t16);
		let t18 = { let j = 0usize; t17[j] };
		t5 = t18;
	}
	res = t5;
	return res;
}

/// `delta_wide_grid`.
#[inline(always)]
unsafe fn b5_r5s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = b15_r5s_p(l, lid0, live, arg5, x1);
	x2 = t0;
	x3 = 0u32;
	x4 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x4) < ((x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
		(x2.wrapping_add(((((3u32).wrapping_add(x4)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = (x3).wrapping_add((arg5.wrapping_add((((((((x4).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))).wrapping_add(((107u32) & (!(15u32))))).wrapping_add(64u32)).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t1 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	(x2.wrapping_add(((((3u32).wrapping_add((x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `delta_wide_grid`.
#[inline(always)]
unsafe fn b5_r5s_f(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = b15_r5s_f(l, lid0, arg5, x1);
	x2 = t0;
	x3 = 0u32;
	x4 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x4) < ((x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
		(x2.wrapping_add(((((3u32).wrapping_add(x4)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = (x3).wrapping_add((arg5.wrapping_add((((((((x4).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))).wrapping_add(((107u32) & (!(15u32))))).wrapping_add(64u32)).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t1 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	(x2.wrapping_add(((((3u32).wrapping_add((x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `src_of`.
#[inline(always)]
unsafe fn b6_r0o1o2s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1_x1: *const u8, arg2_x2: *const u8, x3: bool) -> [u8; 40] {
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
	let mut live = k;
	let mut res: [u8; 40] = [0u8; 40];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = b8_r0s_p(l, lid0, live, arg0, (arg1_x1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_8 = t0;
		x4_16 = x4_8.wrapping_add(344u64 as usize);
		x4_32 = (arg2_x2 as *const u32).read_unaligned();
		let t1 = b16_s_p(l, lid0, live, x4_8);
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
	x5_0 = (arg2_x2 as *const u32).read_unaligned();
	x5_4 = (arg2_x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (arg2_x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = ((0u64) as u64 as usize as *const u8);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t3 = b8_r0s_p(l, lid0, live, arg0, x5_0);
	x4_16 = t3.wrapping_add(424u64 as usize);
	x4_36 = 0u32;
	x6 = x5_0;
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (x5_4))) { break; }
		let t4 = b17_r0s_p(l, lid0, live, arg0, x6);
		let t5 = b18_s_p(l, lid0, live, t4.as_ptr());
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

/// `src_of`.
#[inline(always)]
unsafe fn b6_r0o1o2s_f(l: &Launch, lid0: u32, arg0: *const u8, arg1_x1: *const u8, arg2_x2: *const u8, x3: bool) -> [u8; 40] {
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
		let t0 = b8_r0s_f(l, lid0, arg0, (arg1_x1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_8 = t0;
		x4_16 = x4_8.wrapping_add(344u64 as usize);
		x4_32 = (arg2_x2 as *const u32).read_unaligned();
		let t1 = b16_s_f(l, lid0, x4_8);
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
	x5_0 = (arg2_x2 as *const u32).read_unaligned();
	x5_4 = (arg2_x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (arg2_x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = ((0u64) as u64 as usize as *const u8);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t3 = b8_r0s_f(l, lid0, arg0, x5_0);
	x4_16 = t3.wrapping_add(424u64 as usize);
	x4_36 = 0u32;
	x6 = x5_0;
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (x5_4))) { break; }
		let t4 = b17_r0s_f(l, lid0, arg0, x6);
		let t5 = b18_s_f(l, lid0, t4.as_ptr());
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
unsafe fn b7_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> [u8; 64] {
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
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = b19_s_p(l, lid0, live, 552u32);
	x2_0 = x0.wrapping_add(((t0) as u64) as usize);
	x2_8 = x1;
	x2_12 = (((x1).wrapping_add(64u32)).wrapping_sub(1u32)).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	let t1 = b19_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t1;
	x2_20 = x3;
	let t2 = b19_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t2;
	x2_24 = x3;
	let t3 = b19_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t3;
	x2_28 = x3;
	let t4 = b19_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul((x2_12).wrapping_add(1u32))));
	x3 = t4;
	x2_32 = x3;
	let t5 = b19_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul((x2_12).wrapping_add(1u32))));
	x3 = t5;
	x2_36 = x3;
	let t6 = b19_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t6;
	x2_40 = x3;
	let t7 = b19_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t7;
	x2_44 = x3;
	let t8 = b19_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t8;
	x2_48 = x3;
	let t9 = b19_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul((x1).wrapping_add(1u32))));
	x3 = t9;
	x2_52 = x3;
	let t10 = b19_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul(x1)));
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

/// `work_of`.
#[inline(always)]
unsafe fn b7_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> [u8; 64] {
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
	let t0 = b19_s_f(l, lid0, 552u32);
	x2_0 = x0.wrapping_add(((t0) as u64) as usize);
	x2_8 = x1;
	x2_12 = (((x1).wrapping_add(64u32)).wrapping_sub(1u32)).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	let t1 = b19_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t1;
	x2_20 = x3;
	let t2 = b19_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t2;
	x2_24 = x3;
	let t3 = b19_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t3;
	x2_28 = x3;
	let t4 = b19_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul((x2_12).wrapping_add(1u32))));
	x3 = t4;
	x2_32 = x3;
	let t5 = b19_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul((x2_12).wrapping_add(1u32))));
	x3 = t5;
	x2_36 = x3;
	let t6 = b19_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t6;
	x2_40 = x3;
	let t7 = b19_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t7;
	x2_44 = x3;
	let t8 = b19_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t8;
	x2_48 = x3;
	let t9 = b19_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul((x1).wrapping_add(1u32))));
	x3 = t9;
	x2_52 = x3;
	let t10 = b19_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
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
unsafe fn b8_r0s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = b20_r0s_p(l, lid0, live, arg0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b8_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	let t0 = b20_r0s_f(l, lid0, arg0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `refused`.
#[inline(always)]
unsafe fn b9_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (((a0.wrapping_add(8u64 as usize) as *const u32).read_unaligned()) != (0u32));
	return res;
}

/// `refused`.
#[inline(always)]
unsafe fn b9_s_f(l: &Launch, lid0: u32, x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	res = (((a0.wrapping_add(8u64 as usize) as *const u32).read_unaligned()) != (0u32));
	return res;
}

/// `delta_sort_again`.
#[inline(always)]
unsafe fn b10_sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = (x0.wrapping_add(((x1) as u64) as usize) as *const u32).read_unaligned();
	if ((x3) >= (x2)) {
		res = ((0i32) != 0);
		return res;
	}
	(x0.wrapping_add(((x1) as u64) as usize) as *mut u32).write_unaligned((16u32).wrapping_mul(x3));
	(x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *mut u32).write_unaligned((((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) ^ (1u32)));
	res = (((16u32).wrapping_mul(x3)) < (x2));
	return res;
}

/// `delta_sort_again`.
#[inline(always)]
unsafe fn b10_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x3 = (x0.wrapping_add(((x1) as u64) as usize) as *const u32).read_unaligned();
	if ((x3) >= (x2)) {
		res = ((0i32) != 0);
		return res;
	}
	(x0.wrapping_add(((x1) as u64) as usize) as *mut u32).write_unaligned((16u32).wrapping_mul(x3));
	(x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *mut u32).write_unaligned((((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) ^ (1u32)));
	res = (((16u32).wrapping_mul(x3)) < (x2));
	return res;
}

/// `delta_sort_again`.
#[inline(always)]
unsafe fn b10_ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = (x0.wrapping_add(((x1) as u64) as usize) as *const u32).read_unaligned();
	let t0 = splat(x3);
	let t1 = cge_r(t0, x2);
	let t2 = and_r(t1, live);
	if any(&t2) {
		let t3 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = t3;
		return res;
	}
	(x0.wrapping_add(((x1) as u64) as usize) as *mut u32).write_unaligned((16u32).wrapping_mul(x3));
	(x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *mut u32).write_unaligned((((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) ^ (1u32)));
	let t4 = splat((16u32).wrapping_mul(x3));
	let t5 = clt_r(t4, x2);
	res = t5;
	return res;
}

/// `delta_sort_again`.
#[inline(always)]
unsafe fn b10_ssl_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	x3 = (x0.wrapping_add(((x1) as u64) as usize) as *const u32).read_unaligned();
	let t0 = splat(x3);
	let t1 = cge_r(t0, x2);
	if any(&t1) {
		let t2 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = t2;
		return res;
	}
	(x0.wrapping_add(((x1) as u64) as usize) as *mut u32).write_unaligned((16u32).wrapping_mul(x3));
	(x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *mut u32).write_unaligned((((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) ^ (1u32)));
	let t3 = splat((16u32).wrapping_mul(x3));
	let t4 = clt_r(t3, x2);
	res = t4;
	return res;
}

/// `n_out`.
#[inline(always)]
unsafe fn b11_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `n_out`.
#[inline(always)]
unsafe fn b11_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (a0.wrapping_add(0u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `keys_of`.
#[inline(always)]
unsafe fn b12_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> [[u8; 184]; 32] {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut x1 = [[0u8; 184]; 32];
	let mut x2: u32 = 0;
	let mut x3 = [Z; 8];
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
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
	let t3 = b21_s_p(l, lid0, live, x0);
	x2 = t3;
	let t4 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
	x3 = t4;
	x4 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x4) < ((a0.wrapping_add(24u64 as usize) as *const u32).read_unaligned()))) { break; }
		let t5 = ix_on(live, t1);
		let t6 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t5, 184);
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t9 = cat_w(lo(t7), lo(t8));
		let t10: u64 = ((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64);
		let t11 = splat((t10) as u32);
		let t12 = splat(((t10) >> 32) as u32);
		let t13 = add_r(t11, lo(t9));
		let t14 = clt_r(t13, t11);
		let t15 = adc_r(t12, hi(t9), t14);
		let t16 = cat_w(lo(t13), t15);
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t6[r]));
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t6[r]));
		let t19 = cat_w(t17, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t16[r], t19[r]));
		let t21 = clt_r(t20, lo(t16));
		let t22 = adc_r(hi(t16), hi(t19), t21);
		let t23 = cat_w(lo(t20), t22);
		let t24 = b22_ssl_p(l, lid0, live, a0, x4, t23);
		x5 = t24;
		let t25 = splat(if ((x5) == (x2)) { u32::MAX } else { 0 });
		x6 = t25;
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x7) < (x5)) { u32::MAX } else { 0 }), x6[r]));
			let t27 = and_r(t26, live);
			if !(any(&t27)) { break; }
			let t28 = ix_on(live, t1);
			let t29 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t28, 184);
			let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t32 = cat_w(lo(t30), lo(t31));
			let t33: u64 = ((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64);
			let t34 = splat((t33) as u32);
			let t35 = splat(((t33) >> 32) as u32);
			let t36 = add_r(t34, lo(t32));
			let t37 = clt_r(t36, t34);
			let t38 = adc_r(t35, hi(t32), t37);
			let t39 = cat_w(lo(t36), t38);
			let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t29[r]));
			let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t29[r]));
			let t42 = cat_w(t40, t41);
			let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t39[r], t42[r]));
			let t44 = clt_r(t43, lo(t39));
			let t45 = adc_r(hi(t39), hi(t42), t44);
			let t46 = cat_w(lo(t43), t45);
			let t47: u64 = (((x7) as u64)).wrapping_mul(4u64);
			let t48 = splat((t47) as u32);
			let t49 = splat(((t47) >> 32) as u32);
			let t50 = add_r(lo(t46), t48);
			let t51 = clt_r(t50, lo(t46));
			let t52 = adc_r(hi(t46), t49, t51);
			let t53 = cat_w(lo(t50), t52);
			let t54: [uint32x4_t; 8] = lo(t53);
			let t55: [uint32x4_t; 8] = hi(t53);
			let t56 = addrs(t54, t55, live);
			let mut t57 = [Z; 8];
			t57 = ldj_u32(|j| (t56[j] as *const u8) as *const u8);
			let t58 = splat(x7);
			let t59 = ceq_r(t57, t58);
			x6 = t59;
			let t60 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		let t61 = orr_r(x3, x6);
		x3 = t61;
		let t62 = ix_on(live, t1);
		let t63 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t62, 184);
		let t64 = t63;
		let t65 = splat(1u32);
		let t66 = add_r(t63, t65);
		let t67 = words8(t1);
		stj_u32(live, t66, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t67[j] as usize * 184));
		let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t70 = cat_w(lo(t68), lo(t69));
		let t71: u64 = ((((x1.as_mut_ptr() as *const u8)).wrapping_add((4u64) as usize)) as usize as u64);
		let t72 = splat((t71) as u32);
		let t73 = splat(((t71) >> 32) as u32);
		let t74 = add_r(t72, lo(t70));
		let t75 = clt_r(t74, t72);
		let t76 = adc_r(t73, hi(t70), t75);
		let t77 = cat_w(lo(t74), t76);
		let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t64[r]));
		let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t64[r]));
		let t80 = cat_w(t78, t79);
		let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t77[r], t80[r]));
		let t82 = clt_r(t81, lo(t77));
		let t83 = adc_r(hi(t77), hi(t80), t82);
		let t84 = cat_w(lo(t81), t83);
		let t85 = words16(t84);
		let t86 = words8(live);
		for j in 0..32 { if t86[j] != 0 { ((((t85[32 + j] as u64) << 32 | t85[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(x5); } }
		let t87 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t88 = mvn_r(x3);
	let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x2) <= (8u32)) { u32::MAX } else { 0 }), t88[r]));
	let t90 = and_r(t89, live);
	if any(&t90) {
		x8 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x8) < (x2))) { break; }
			let t91 = ix_on(live, t1);
			let t92 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t91, 184);
			let t93: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t94: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t95 = cat_w(lo(t93), lo(t94));
			let t96: u64 = ((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64);
			let t97 = splat((t96) as u32);
			let t98 = splat(((t96) >> 32) as u32);
			let t99 = add_r(t97, lo(t95));
			let t100 = clt_r(t99, t97);
			let t101 = adc_r(t98, hi(t95), t100);
			let t102 = cat_w(lo(t99), t101);
			let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t92[r]));
			let t104: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t92[r]));
			let t105 = cat_w(t103, t104);
			let t106: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t102[r], t105[r]));
			let t107 = clt_r(t106, lo(t102));
			let t108 = adc_r(hi(t102), hi(t105), t107);
			let t109 = cat_w(lo(t106), t108);
			let t110: u64 = (((x8) as u64)).wrapping_mul(4u64);
			let t111 = splat((t110) as u32);
			let t112 = splat(((t110) >> 32) as u32);
			let t113 = add_r(lo(t109), t111);
			let t114 = clt_r(t113, lo(t109));
			let t115 = adc_r(hi(t109), t112, t114);
			let t116 = cat_w(lo(t113), t115);
			let t117 = words16(t116);
			let t118 = words8(live);
			for j in 0..32 { if t118[j] != 0 { ((((t117[32 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(x8); } }
			let t119 = x8;
			x8 = (x8).wrapping_add(1u32);
		}
		let t120 = ix_on(live, t1);
		let t121 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t120, 184);
		let t122 = t121;
		let t123 = splat(1u32);
		let t124 = add_r(t121, t123);
		let t125 = words8(t1);
		stj_u32(live, t124, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t125[j] as usize * 184));
		let t126: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t127: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t128 = cat_w(lo(t126), lo(t127));
		let t129: u64 = ((((x1.as_mut_ptr() as *const u8)).wrapping_add((4u64) as usize)) as usize as u64);
		let t130 = splat((t129) as u32);
		let t131 = splat(((t129) >> 32) as u32);
		let t132 = add_r(t130, lo(t128));
		let t133 = clt_r(t132, t130);
		let t134 = adc_r(t131, hi(t128), t133);
		let t135 = cat_w(lo(t132), t134);
		let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t122[r]));
		let t137: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t122[r]));
		let t138 = cat_w(t136, t137);
		let t139: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t135[r], t138[r]));
		let t140 = clt_r(t139, lo(t135));
		let t141 = adc_r(hi(t135), hi(t138), t140);
		let t142 = cat_w(lo(t139), t141);
		let t143 = words16(t142);
		let t144 = words8(live);
		for j in 0..32 { if t144[j] != 0 { ((((t143[32 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(x2); } }
	}
	for j in 0..32 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `keys_of`.
#[inline(always)]
unsafe fn b12_s_f(l: &Launch, lid0: u32, x0: *const u8) -> [[u8; 184]; 32] {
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
	let t3 = b21_s_f(l, lid0, x0);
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
		let t23 = b22_ssl_f(l, lid0, a0, x4, t22);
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
unsafe fn b13_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `n_add`.
#[inline(always)]
unsafe fn b13_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (a0.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_sort_items`.
#[inline(always)]
unsafe fn b14_sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add(((x1) as u64) as usize) as *const u32).read_unaligned()) < (x2)) {
		t0 = x2;
	} else {
		t0 = 0u32;
	}
	res = t0;
	return res;
}

/// `delta_sort_items`.
#[inline(always)]
unsafe fn b14_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32;
	if (((x0.wrapping_add(((x1) as u64) as usize) as *const u32).read_unaligned()) < (x2)) {
		t0 = x2;
	} else {
		t0 = 0u32;
	}
	res = t0;
	return res;
}

/// `delta_sort_items`.
#[inline(always)]
unsafe fn b14_ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat((x0.wrapping_add(((x1) as u64) as usize) as *const u32).read_unaligned());
	let t1 = clt_r(t0, x2);
	let mut t2 = [Z; 8];
	let t3 = and_r(live, t1);
	let t4 = bic_r(live, t1);
	{
		t2 = bsl_r(t3, x2, t2);
	}
	{
		let t5 = [Z; 8];
		t2 = bsl_r(t4, t5, t2);
	}
	res = t2;
	return res;
}

/// `delta_sort_items`.
#[inline(always)]
unsafe fn b14_ssl_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = splat((x0.wrapping_add(((x1) as u64) as usize) as *const u32).read_unaligned());
	let t1 = clt_r(t0, x2);
	let mut t2 = [Z; 8];
	let t3 = mvn_r(t1);
	{
		t2 = bsl_r(t1, x2, t2);
	}
	{
		let t4 = [Z; 8];
		t2 = bsl_r(t3, t4, t2);
	}
	res = t2;
	return res;
}

/// `delta_wide`.
#[inline(always)]
unsafe fn b15_r5s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = arg5.wrapping_add(((((a0).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize).wrapping_add(((((a1).wrapping_mul(36u32)) as u64)).wrapping_mul(4u64) as usize);
	return res;
}

/// `delta_wide`.
#[inline(always)]
unsafe fn b15_r5s_f(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add(((((a0).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize).wrapping_add(((((a1).wrapping_mul(36u32)) as u64)).wrapping_mul(4u64) as usize);
	return res;
}

/// `runs_len`.
#[inline(always)]
unsafe fn b16_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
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

/// `runs_len`.
#[inline(always)]
unsafe fn b16_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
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
unsafe fn b17_r0s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> [u8; 64] {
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
	let t0 = b8_r0s_p(l, lid0, live, arg0, x1);
	x2 = t0;
	x3_0 = x2.wrapping_add((x2.wrapping_add(336u64 as usize) as *const u64).read_unaligned() as usize);
	x3_8 = x2.wrapping_add((x2.wrapping_add(344u64 as usize) as *const u64).read_unaligned() as usize);
	x3_16 = x2.wrapping_add((x2.wrapping_add(352u64 as usize) as *const u64).read_unaligned() as usize);
	let t1 = b23_s_p(l, lid0, live, x3_0);
	x3_32 = t1;
	let t2 = b24_s_p(l, lid0, live, x3_0);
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
	let t4 = b25_r0_p(l, lid0, live, arg0);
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
unsafe fn b17_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> [u8; 64] {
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
	let t0 = b8_r0s_f(l, lid0, arg0, x1);
	x2 = t0;
	x3_0 = x2.wrapping_add((x2.wrapping_add(336u64 as usize) as *const u64).read_unaligned() as usize);
	x3_8 = x2.wrapping_add((x2.wrapping_add(344u64 as usize) as *const u64).read_unaligned() as usize);
	x3_16 = x2.wrapping_add((x2.wrapping_add(352u64 as usize) as *const u64).read_unaligned() as usize);
	let t1 = b23_s_f(l, lid0, x3_0);
	x3_32 = t1;
	let t2 = b24_s_f(l, lid0, x3_0);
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
	let t4 = b25_r0_f(l, lid0, arg0);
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
unsafe fn b18_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = b24_s_p(l, lid0, live, a0);
	let t1 = b23_s_p(l, lid0, live, a0);
	res = (t0).wrapping_sub(t1);
	return res;
}

/// `layer_kills_n`.
#[inline(always)]
unsafe fn b18_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b24_s_f(l, lid0, a0);
	let t1 = b23_s_f(l, lid0, a0);
	res = (t0).wrapping_sub(t1);
	return res;
}

/// `r64`.
#[inline(always)]
unsafe fn b19_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (((x0).wrapping_add(63u32)) & (!(63u32)));
	return res;
}

/// `r64`.
#[inline(always)]
unsafe fn b19_s_f(l: &Launch, lid0: u32, x0: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (((x0).wrapping_add(63u32)) & (!(63u32)));
	return res;
}

/// `desc_row`.
#[inline(always)]
unsafe fn b20_r0s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> *const u8 {
	let mut x2: u64 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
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

/// `desc_row`.
#[inline(always)]
unsafe fn b20_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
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

/// `src_arity`.
#[inline(always)]
unsafe fn b21_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `src_arity`.
#[inline(always)]
unsafe fn b21_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (a0.wrapping_add(0u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `shape_ix_key`.
#[inline(always)]
unsafe fn b22_ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: [uint32x4_t; 16]) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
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
		let t8 = words8(live);
		for j in 0..32 { if t8[j] != 0 { ((((t7[32 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8) as *mut u32).write_unaligned((((x0.wrapping_add(((((x3).wrapping_add(8u32)).wrapping_add(x5)) as u64) as usize) as *const u8).read_unaligned()) as u32)); } }
		let t9 = x5;
		x5 = (x5).wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `shape_ix_key`.
#[inline(always)]
unsafe fn b22_ssl_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: [uint32x4_t; 16]) -> u32 {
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

/// `rel_start`.
#[inline(always)]
unsafe fn b23_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_start`.
#[inline(always)]
unsafe fn b23_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_end`.
#[inline(always)]
unsafe fn b24_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = b23_s_p(l, lid0, live, x0);
	let t1 = b26_ss_p(l, lid0, live, x0, 0u64);
	res = (t0).wrapping_add(t1);
	return res;
}

/// `rel_end`.
#[inline(always)]
unsafe fn b24_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b23_s_f(l, lid0, x0);
	let t1 = b26_ss_f(l, lid0, x0, 0u64);
	res = (t0).wrapping_add(t1);
	return res;
}

/// `delta_work`.
#[inline(always)]
unsafe fn b25_r0_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8) -> *const u8 {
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

/// `delta_work`.
#[inline(always)]
unsafe fn b25_r0_f(l: &Launch, lid0: u32, arg0: *const u8) -> *const u8 {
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

/// `clif_rel_len`.
#[inline(always)]
unsafe fn b26_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64) -> u32 {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b27_ss_p(l, lid0, live, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}

/// `clif_rel_len`.
#[inline(always)]
unsafe fn b26_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64) -> u32 {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b27_ss_f(l, lid0, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}

/// `clif_rows_len`.
#[inline(always)]
unsafe fn b27_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64) -> u32 {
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
unsafe fn b27_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64) -> u32 {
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

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn consolidate_xpasses_again_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "consolidate_xpasses_again: a group of one SIMD group (32 threads)");
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let x3: *const u8 = *argv.add(3);
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t585: bool = !(arg6).is_null();
	if t585 {
		let mut t586: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t586 {
			t586 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t587: bool = t586;
		if !t587 {
			t587 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t585 = t587;
	}
	if t585 {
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
