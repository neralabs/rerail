//! `consolidate_passes_again` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `consolidate_passes_again_inner`.
#[inline]
unsafe fn b0_r0r1r2sr4r5g_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
				let t4: u32;
				if x10 {
					t4 = 1u32;
				} else {
					t4 = 0u32;
				}
				(x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t4);
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t5: u32;
				if x10 {
					let t6 = b4_r0o1o2so4o5_f(l, lid0, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
					t5 = t6;
				} else {
					t5 = 0u32;
				}
				b2_sss_f(l, lid0, x8, x3, t5);
			}
			let t7 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		let mut t8 = live;
		loop {
			// Lanes part: each its own rounds.
			let t9 = splat(if ((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) { u32::MAX } else { 0 });
			t8 = and_r(t8, t9);
			if !(any(&t8)) { break; }
			let mut t10 = [Z; 8];
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t11: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32));
			if !t11 {
				let t12 = b1_s_p(l, lid0, t8, x9);
				t11 = t12;
			}
			if t11 {
				b2_sss_p(l, lid0, t8, x8, x3, 0u32);
				t10 = orr_r(t10, t8);
			}
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t8[r], live[r]), t10[r]));
			if any(&t13) {
				let t14 = b3_r0o1o2so4o5_p(l, lid0, t8, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
				x10 = t14;
				let t15: u32;
				if x10 {
					t15 = 1u32;
				} else {
					t15 = 0u32;
				}
				if any(&t8) { (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t15); }
				if x10 {
					if any(&t8) { (x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32)); }
				}
				let t16: u32;
				if x10 {
					let t17 = b4_r0o1o2so4o5_p(l, lid0, t8, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
					t16 = t17;
				} else {
					t16 = 0u32;
				}
				b2_sss_p(l, lid0, t8, x8, x3, t16);
			}
			let t18 = and_r(t8, live);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		b5_r5s_f(l, lid0, arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			let mut t24 = live;
			loop {
				// Lanes part: each its own rounds.
				let t25 = splat(if ((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) { u32::MAX } else { 0 });
				t24 = and_r(t24, t25);
				if !(any(&t24)) { break; }
				let mut t26 = [Z; 8];
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t27: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32));
				if !t27 {
					let t28 = b1_s_p(l, lid0, t24, x9);
					t27 = t28;
				}
				if t27 {
					b2_sss_p(l, lid0, t24, x8, x3, 0u32);
					t26 = orr_r(t26, t24);
				}
				let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t24[r], live[r]), t26[r]));
				if any(&t29) {
					let t30 = b3_r0o1o2so4o5_p(l, lid0, t24, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
					x10 = t30;
					let t31: u32;
					if x10 {
						t31 = 1u32;
					} else {
						t31 = 0u32;
					}
					if any(&t24) { (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t31); }
					if x10 {
						if any(&t24) { (x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32)); }
					}
					let t32: u32;
					if x10 {
						let t33 = b4_r0o1o2so4o5_p(l, lid0, t24, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
						t32 = t33;
					} else {
						t32 = 0u32;
					}
					b2_sss_p(l, lid0, t24, x8, x3, t32);
				}
				let t34 = and_r(t24, live);
				let t35 = x7;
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

/// `consolidate_passes_more`.
#[inline(always)]
unsafe fn b3_r0o1o2so4o5_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1_x1: *const u8, arg2_x2: *const u8, x3: *const u8, arg4_x4: *const u8, arg5_x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = b6_r0o1o2s_p(l, lid0, live, arg0, arg1_x1, arg2_x2, ((1i32) != 0));
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = b8_r0s_p(l, lid0, live, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = b7_ss_p(l, lid0, live, t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	let t3 = b8_r0s_p(l, lid0, live, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = t3;
	let t4 = b9_sss_p(l, lid0, live, x7_0, 12u32, x6_36);
	res = t4;
	return res;
}

/// `consolidate_passes_more`.
#[inline(always)]
unsafe fn b3_r0o1o2so4o5_f(l: &Launch, lid0: u32, arg0: *const u8, arg1_x1: *const u8, arg2_x2: *const u8, x3: *const u8, arg4_x4: *const u8, arg5_x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = b6_r0o1o2s_f(l, lid0, arg0, arg1_x1, arg2_x2, ((1i32) != 0));
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = b8_r0s_f(l, lid0, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = b7_ss_f(l, lid0, t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	let t3 = b8_r0s_f(l, lid0, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = t3;
	let t4 = b9_sss_f(l, lid0, x7_0, 12u32, x6_36);
	res = t4;
	return res;
}

/// `consolidate_passes_items_n`.
#[inline(always)]
unsafe fn b4_r0o1o2so4o5_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1_x1: *const u8, arg2_x2: *const u8, x3: *const u8, arg4_x4: *const u8, arg5_x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = b6_r0o1o2s_p(l, lid0, live, arg0, arg1_x1, arg2_x2, ((1i32) != 0));
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = b8_r0s_p(l, lid0, live, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = b7_ss_p(l, lid0, live, t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	let t3 = b8_r0s_p(l, lid0, live, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = t3;
	let t4 = b10_sss_p(l, lid0, live, x7_0, 12u32, x6_36);
	res = t4;
	return res;
}

/// `consolidate_passes_items_n`.
#[inline(always)]
unsafe fn b4_r0o1o2so4o5_f(l: &Launch, lid0: u32, arg0: *const u8, arg1_x1: *const u8, arg2_x2: *const u8, x3: *const u8, arg4_x4: *const u8, arg5_x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b6_r0o1o2s_f(l, lid0, arg0, arg1_x1, arg2_x2, ((1i32) != 0));
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = b8_r0s_f(l, lid0, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = b7_ss_f(l, lid0, t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	let t3 = b8_r0s_f(l, lid0, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = t3;
	let t4 = b10_sss_f(l, lid0, x7_0, 12u32, x6_36);
	res = t4;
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
	let t0 = b11_r5s_p(l, lid0, live, arg5, x1);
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
	let t0 = b11_r5s_f(l, lid0, arg5, x1);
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
		let t1 = b12_s_p(l, lid0, live, x4_8);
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
		let t4 = b13_r0s_p(l, lid0, live, arg0, x6);
		let t5 = b14_s_p(l, lid0, live, t4.as_ptr());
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
		let t1 = b12_s_f(l, lid0, x4_8);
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
		let t4 = b13_r0s_f(l, lid0, arg0, x6);
		let t5 = b14_s_f(l, lid0, t4.as_ptr());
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
	let t0 = b15_s_p(l, lid0, live, 552u32);
	x2_0 = x0.wrapping_add(((t0) as u64) as usize);
	x2_8 = x1;
	x2_12 = (((x1).wrapping_add(64u32)).wrapping_sub(1u32)).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	let t1 = b15_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t1;
	x2_20 = x3;
	let t2 = b15_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t2;
	x2_24 = x3;
	let t3 = b15_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t3;
	x2_28 = x3;
	let t4 = b15_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul((x2_12).wrapping_add(1u32))));
	x3 = t4;
	x2_32 = x3;
	let t5 = b15_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul((x2_12).wrapping_add(1u32))));
	x3 = t5;
	x2_36 = x3;
	let t6 = b15_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t6;
	x2_40 = x3;
	let t7 = b15_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t7;
	x2_44 = x3;
	let t8 = b15_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t8;
	x2_48 = x3;
	let t9 = b15_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul((x1).wrapping_add(1u32))));
	x3 = t9;
	x2_52 = x3;
	let t10 = b15_s_p(l, lid0, live, (x3).wrapping_add((4u32).wrapping_mul(x1)));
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
	let t0 = b15_s_f(l, lid0, 552u32);
	x2_0 = x0.wrapping_add(((t0) as u64) as usize);
	x2_8 = x1;
	x2_12 = (((x1).wrapping_add(64u32)).wrapping_sub(1u32)).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	let t1 = b15_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t1;
	x2_20 = x3;
	let t2 = b15_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t2;
	x2_24 = x3;
	let t3 = b15_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t3;
	x2_28 = x3;
	let t4 = b15_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul((x2_12).wrapping_add(1u32))));
	x3 = t4;
	x2_32 = x3;
	let t5 = b15_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul((x2_12).wrapping_add(1u32))));
	x3 = t5;
	x2_36 = x3;
	let t6 = b15_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t6;
	x2_40 = x3;
	let t7 = b15_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t7;
	x2_44 = x3;
	let t8 = b15_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
	x3 = t8;
	x2_48 = x3;
	let t9 = b15_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul((x1).wrapping_add(1u32))));
	x3 = t9;
	x2_52 = x3;
	let t10 = b15_s_f(l, lid0, (x3).wrapping_add((4u32).wrapping_mul(x1)));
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
	let t0 = b16_r0s_p(l, lid0, live, arg0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b8_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	let t0 = b16_r0s_f(l, lid0, arg0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `delta_sort_again`.
#[inline(always)]
unsafe fn b9_sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: u32) -> bool {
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
unsafe fn b9_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> bool {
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

/// `delta_sort_items`.
#[inline(always)]
unsafe fn b10_sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: u32) -> u32 {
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
unsafe fn b10_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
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

/// `delta_wide`.
#[inline(always)]
unsafe fn b11_r5s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: *const u8) -> *const u8 {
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
unsafe fn b11_r5s_f(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add(((((a0).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize).wrapping_add(((((a1).wrapping_mul(36u32)) as u64)).wrapping_mul(4u64) as usize);
	return res;
}

/// `runs_len`.
#[inline(always)]
unsafe fn b12_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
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
unsafe fn b12_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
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
unsafe fn b13_r0s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> [u8; 64] {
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
	let t1 = b17_s_p(l, lid0, live, x3_0);
	x3_32 = t1;
	let t2 = b18_s_p(l, lid0, live, x3_0);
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
	let t4 = b19_r0_p(l, lid0, live, arg0);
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
unsafe fn b13_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> [u8; 64] {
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
	let t1 = b17_s_f(l, lid0, x3_0);
	x3_32 = t1;
	let t2 = b18_s_f(l, lid0, x3_0);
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
	let t4 = b19_r0_f(l, lid0, arg0);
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
unsafe fn b14_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = b18_s_p(l, lid0, live, a0);
	let t1 = b17_s_p(l, lid0, live, a0);
	res = (t0).wrapping_sub(t1);
	return res;
}

/// `layer_kills_n`.
#[inline(always)]
unsafe fn b14_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b18_s_f(l, lid0, a0);
	let t1 = b17_s_f(l, lid0, a0);
	res = (t0).wrapping_sub(t1);
	return res;
}

/// `r64`.
#[inline(always)]
unsafe fn b15_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (((x0).wrapping_add(63u32)) & (!(63u32)));
	return res;
}

/// `r64`.
#[inline(always)]
unsafe fn b15_s_f(l: &Launch, lid0: u32, x0: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (((x0).wrapping_add(63u32)) & (!(63u32)));
	return res;
}

/// `desc_row`.
#[inline(always)]
unsafe fn b16_r0s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> *const u8 {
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
unsafe fn b16_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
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

/// `rel_start`.
#[inline(always)]
unsafe fn b17_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_start`.
#[inline(always)]
unsafe fn b17_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_end`.
#[inline(always)]
unsafe fn b18_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = b17_s_p(l, lid0, live, x0);
	let t1 = b20_ss_p(l, lid0, live, x0, 0u64);
	res = (t0).wrapping_add(t1);
	return res;
}

/// `rel_end`.
#[inline(always)]
unsafe fn b18_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b17_s_f(l, lid0, x0);
	let t1 = b20_ss_f(l, lid0, x0, 0u64);
	res = (t0).wrapping_add(t1);
	return res;
}

/// `delta_work`.
#[inline(always)]
unsafe fn b19_r0_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8) -> *const u8 {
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
unsafe fn b19_r0_f(l: &Launch, lid0: u32, arg0: *const u8) -> *const u8 {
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
unsafe fn b20_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64) -> u32 {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b21_ss_p(l, lid0, live, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}

/// `clif_rel_len`.
#[inline(always)]
unsafe fn b20_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64) -> u32 {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b21_ss_f(l, lid0, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}

/// `clif_rows_len`.
#[inline(always)]
unsafe fn b21_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64) -> u32 {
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
unsafe fn b21_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64) -> u32 {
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
pub unsafe fn consolidate_passes_again_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "consolidate_passes_again: a group of one SIMD group (32 threads)");
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let x3: *const u8 = *argv.add(3);
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t143: bool = !(arg6).is_null();
	if t143 {
		let mut t144: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t144 {
			t144 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t145: bool = t144;
		if !t145 {
			t145 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t143 = t145;
	}
	if t143 {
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
