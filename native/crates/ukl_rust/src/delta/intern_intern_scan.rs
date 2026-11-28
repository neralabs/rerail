//! `intern_scan` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `intern_scan_inner`.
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
	let mut x18 = [Z; 8];
	let mut x19: u32 = 0;
	let mut x20 = [Z; 8];
	let mut x21 = [Z; 8];
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u64 = 0;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x30 = [Z; 16];
	let mut x31 = [Z; 8];
	let mut x32 = [Z; 8];
	let mut x33 = [Z; 8];
	let mut x34: u32 = 0;
	let mut x35 = [Z; 8];
	let mut x36 = [Z; 8];
	let mut x39: u64 = 0;
	let mut x40: u64 = 0;
	let mut x41: u64 = 0;
	let mut x42 = [Z; 8];
	let mut x43 = [Z; 8];
	let mut x44 = [Z; 16];
	let mut x45 = [Z; 8];
	let mut x46 = [Z; 8];
	let mut x47 = [Z; 8];
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let mut x51: u64 = 0;
	let mut x52: u64 = 0;
	let mut x53: u64 = 0;
	let mut x54: u64 = 0;
	let mut x55 = [Z; 16];
	let mut x56 = [Z; 8];
	let mut x57 = [Z; 8];
	let mut x29_0 = [Z; 8];
	let mut x37_0 = [Z; 8];
	let mut x38_0 = [Z; 8];
	let mut x29_4 = [Z; 8];
	let mut x29_8 = [Z; 8];
	let mut x29_12 = [Z; 8];
	let mut x29_16 = [Z; 8];
	let mut x29_20 = [Z; 8];
	let mut x29_24 = [Z; 8];
	let mut x29_25 = [Z; 8];
	let mut x29_26 = [Z; 8];
	let mut x29_28 = [Z; 8];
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
	let t27 = b4_r0r1r2_f(l, lid0, arg0, arg1, arg2);
	let t28 = b6_r0s_f(l, lid0, arg0, (arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t29 = b5_s_f(l, lid0, t28);
	let t30 = b6_r0s_f(l, lid0, arg0, (arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = t30;
	let t31 = iota(0u32);
	let t32 = ld_u64(((t27.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t31, 168);
	let t33 = b7_l_f(l, lid0, t32);
	x18 = t33;
	let t34 = ld_u64(((t27.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t31, 168);
	let t35 = splat(1u32);
	let t36 = sub_r(x18, t35);
	let t37 = b8_ll_f(l, lid0, t34, t36);
	let t38 = b10_ai24_f(l, lid0, (t37.as_ptr() as *const u8), 0u32);
	let t39 = b9_sai24l_f(l, lid0, t29.as_ptr(), (t37.as_ptr() as *const u8), 0u32, t38);
	let t40 = splat(4294967295u32);
	let t41 = ceq_r(t39, t40);
	let mut t42 = [Z; 8];
	let t43 = mvn_r(t41);
	{
		t42 = bsl_r(t41, x18, t42);
	}
	{
		t42 = bsl_r(t43, t0, t42);
	}
	x20 = t42;
	let t44 = splat(2u32);
	let t45 = add_r(x20, t44);
	let t46 = b11_s_f(l, lid0, x17);
	let t47 = splat((2u32).wrapping_mul(t46));
	let t48 = add_r(t45, t47);
	x21 = t48;
	let t49 = b12_ss_f(l, lid0, t29.as_ptr(), 0u32);
	x22 = t49;
	let t50 = b12_ss_f(l, lid0, t29.as_ptr(), 16u32);
	x23 = t50;
	let t51 = b12_ss_f(l, lid0, t29.as_ptr(), 24u32);
	x24 = t51;
	let t52 = b12_ss_f(l, lid0, t29.as_ptr(), 48u32);
	x25 = (((t52).wrapping_add(1u64)).checked_div(4u64).unwrap_or(0)).wrapping_mul(3u64);
	x26 = arg8_x7.wrapping_add(((((2u32).wrapping_mul(x10)) as u64)).wrapping_mul(4u64) as usize);
	x27 = 0u32;
	let mut t53 = live;
	loop {
		// Lanes part: each its own rounds.
		let t54 = splat(x27);
		let t55 = clt_r(t54, x21);
		t53 = and_r(t53, t55);
		if !(any(&t53)) { break; }
		x28 = x9.wrapping_add(x27);
		let t56 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		x29_24 = t56;
		let t57 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		x29_25 = t57;
		x29_28 = t40;
		let t58 = iota(x28);
		let t59 = clt_r(t58, x21);
		let t60 = and_r(t53, t59);
		if any(&t60) {
			let t61 = b13_ai168sli_p(l, lid0, t60, (t27.as_ptr() as *const u8), 0u32, x17, x20, x28);
			let t62 = ix_on(t60, t31);
			let t63 = ld_u32((t61.as_ptr() as *const u8) as *const u8, t62, 32);
			x29_0 = bsl_r(t60, t63, x29_0);
			let t64 = ix_on(t60, t31);
			let t65 = ld_u32((t61.as_ptr() as *const u8).wrapping_add(4) as *const u8, t64, 32);
			x29_4 = bsl_r(t60, t65, x29_4);
			let t66 = ix_on(t60, t31);
			let t67 = ld_u32((t61.as_ptr() as *const u8).wrapping_add(8) as *const u8, t66, 32);
			x29_8 = bsl_r(t60, t67, x29_8);
			let t68 = ix_on(t60, t31);
			let t69 = ld_u32((t61.as_ptr() as *const u8).wrapping_add(12) as *const u8, t68, 32);
			x29_12 = bsl_r(t60, t69, x29_12);
			let t70 = ix_on(t60, t31);
			let t71 = ld_u32((t61.as_ptr() as *const u8).wrapping_add(16) as *const u8, t70, 32);
			x29_16 = bsl_r(t60, t71, x29_16);
			let t72 = ix_on(t60, t31);
			let t73 = ld_u32((t61.as_ptr() as *const u8).wrapping_add(20) as *const u8, t72, 32);
			x29_20 = bsl_r(t60, t73, x29_20);
			let t74 = ix_on(t60, t31);
			let t75 = ld_u8((t61.as_ptr() as *const u8).wrapping_add(24) as *const u8, t74, 32);
			let t76 = tst_r(t75, t75);
			x29_24 = bsl_r(t60, t76, x29_24);
			let t77 = ix_on(t60, t31);
			let t78 = ld_u8((t61.as_ptr() as *const u8).wrapping_add(25) as *const u8, t77, 32);
			let t79 = tst_r(t78, t78);
			x29_25 = bsl_r(t60, t79, x29_25);
			let t80 = ix_on(t60, t31);
			let t81 = ld_u16((t61.as_ptr() as *const u8).wrapping_add(26) as *const u8, t80, 32);
			x29_26 = bsl_r(t60, t81, x29_26);
			let t82 = ix_on(t60, t31);
			let t83 = ld_u32((t61.as_ptr() as *const u8).wrapping_add(28) as *const u8, t82, 32);
			x29_28 = bsl_r(t60, t83, x29_28);
		}
		let mut t84 = [Z; 16];
		let t85 = and_r(t53, x29_24);
		let t86 = bic_r(t53, x29_24);
		if any(&t85) {
			let mut t87 = [[0u8; 32]; 32];
			let t88 = words8(x29_0);
			let t89 = words8(x29_4);
			let t90 = words8(x29_8);
			let t91 = words8(x29_12);
			let t92 = words8(x29_16);
			let t93 = words8(x29_20);
			let t94 = words8(x29_24);
			let t95 = words8(x29_25);
			let t96 = words8(x29_26);
			let t97 = words8(x29_28);
			for j in 0..32 { (t87[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t88[j]); (t87[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t89[j]); (t87[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t90[j]); (t87[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t91[j]); (t87[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t92[j]); (t87[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t93[j]); (t87[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t94[j] != 0)); (t87[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t95[j] != 0)); (t87[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t96[j]) as u16)); (t87[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t97[j]); }
			let t98: [uint32x4_t; 16];
			let t99 = bits(&t85);
			if t99.count_ones() <= 2 {
				let mut t100 = [0u32; 64];
				let mut t101 = t99;
				while t101 != 0 {
					let j = t101.trailing_zeros() as usize;
					t101 &= t101 - 1;
					let t102 = b14_s_f(l, lid0, ((t87.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)));
					t100[j] = vgetq_lane_u32::<0>(t102[0]);
					t100[32 + j] = vgetq_lane_u32::<0>(t102[8]);
				}
				t98 = regs16(t100);
			} else {
				let t103 = b14_ai32_p(l, lid0, t85, (t87.as_ptr() as *const u8), 0u32);
				t98 = t103;
			}
			t84 = bsl_w(t85, t98, t84);
		}
		{
			let t104 = splat64(0u64);
			t84 = bsl_w(t86, t104, t84);
		}
		x30 = t84;
		let mut t105 = [Z; 8];
		let t106 = and_r(t53, x29_24);
		let t107 = bic_r(t53, x29_24);
		if any(&t106) {
			let mut t108 = [[0u8; 32]; 32];
			let t109 = words8(x29_0);
			let t110 = words8(x29_4);
			let t111 = words8(x29_8);
			let t112 = words8(x29_12);
			let t113 = words8(x29_16);
			let t114 = words8(x29_20);
			let t115 = words8(x29_24);
			let t116 = words8(x29_25);
			let t117 = words8(x29_26);
			let t118 = words8(x29_28);
			for j in 0..32 { (t108[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t109[j]); (t108[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t110[j]); (t108[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t111[j]); (t108[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t112[j]); (t108[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t113[j]); (t108[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t114[j]); (t108[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t115[j] != 0)); (t108[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t116[j] != 0)); (t108[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t117[j]) as u16)); (t108[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t118[j]); }
			let t119: [uint32x4_t; 8];
			let t120 = bits(&t106);
			if t120.count_ones() <= 2 {
				let t121 = words16(x30);
				let mut t122 = [0u32; 32];
				let mut t123 = t120;
				while t123 != 0 {
					let j = t123.trailing_zeros() as usize;
					t123 &= t123 - 1;
					let t124 = b15_sss_f(l, lid0, t29.as_ptr(), ((t108.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)), ((t121[32 + j] as u64) << 32 | t121[j] as u64));
					t122[j] = vgetq_lane_u32::<0>(t124[0]);
				}
				t119 = regs8(t122);
			} else {
				let t125 = b15_sai32l_p(l, lid0, t106, t29.as_ptr(), (t108.as_ptr() as *const u8), 0u32, x30);
				t119 = t125;
			}
			t105 = bsl_r(t106, t119, t105);
		}
		{
			t105 = bsl_r(t107, t40, t105);
		}
		x31 = t105;
		let t126 = and_r(x29_24, x29_25);
		let t127 = ceq_r(x31, t40);
		let t128 = and_r(t126, t127);
		x32 = t128;
		let mut t129 = [Z; 8];
		let t130 = and_r(t53, x32);
		let t131 = bic_r(t53, x32);
		{
			t129 = bsl_r(t130, t58, t129);
		}
		{
			t129 = bsl_r(t131, t40, t129);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 31 * ((2u32) as u64) <= u32::MAX as u64 {
			let t132 = (arg8_x7 as *mut u32).add((x9.wrapping_mul(2u32)) as usize);
			let t133 = (2u32) as usize;
			stj_u32(t53, t129, |j| t132.add(j * t133) as *mut u8);
		} else {
			let t134: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32)));
			let t135 = words8(t134);
			stj_u32(t53, t129, |j| (arg8_x7 as *mut u32).add(t135[j] as usize) as *mut u8);
		}
		let t136: [uint32x4_t; 8] = lo(x30);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 31 * ((2u32) as u64) <= u32::MAX as u64 {
			let t137 = (arg8_x7 as *mut u32).add((x9.wrapping_mul(2u32).wrapping_add(1u32)) as usize);
			let t138 = (2u32) as usize;
			stj_u32(t53, t136, |j| t137.add(j * t138) as *mut u8);
		} else {
			let t139: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32)));
			let t140 = words8(t139);
			stj_u32(t53, t136, |j| (arg8_x7 as *mut u32).add(t140[j] as usize) as *mut u8);
		}
		b3__p(l, lid0, t53);
		x33 = t40;
		x34 = 0u32;
		let mut t141 = t53;
		loop {
			// Lanes part: each its own rounds.
			let t142 = iota(x9);
			let t143 = splat(x34);
			let t144 = cgt_r(t142, t143);
			let t145 = and_r(x32, t144);
			let t146 = ceq_r(x33, t40);
			let t147 = and_r(t145, t146);
			t141 = and_r(t141, t147);
			if !(any(&t141)) { break; }
			let mut t148 = splat(if (((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x34)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32)) { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x34)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t149: [uint32x4_t; 8] = lo(x30);
				let t150 = splat((arg8_x7.wrapping_add((((((2u32).wrapping_mul(x34)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t151 = ceq_r(t150, t149);
				t148 = t151;
			}
			let t152 = and_r(t141, t148);
			let mut t153: [uint32x4_t; 8] = t148;
			if any(&t152) {
				let t154 = b17_ai168sls_p(l, lid0, t152, (t27.as_ptr() as *const u8), 0u32, x17, x20, (arg8_x7.wrapping_add(((((2u32).wrapping_mul(x34)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let mut t155 = [[0u8; 32]; 32];
				let t156 = words8(x29_0);
				let t157 = words8(x29_4);
				let t158 = words8(x29_8);
				let t159 = words8(x29_12);
				let t160 = words8(x29_16);
				let t161 = words8(x29_20);
				let t162 = words8(x29_24);
				let t163 = words8(x29_25);
				let t164 = words8(x29_26);
				let t165 = words8(x29_28);
				for j in 0..32 { (t155[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t156[j]); (t155[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t157[j]); (t155[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t158[j]); (t155[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t159[j]); (t155[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t160[j]); (t155[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t161[j]); (t155[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t162[j] != 0)); (t155[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t163[j] != 0)); (t155[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t164[j]) as u16)); (t155[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t165[j]); }
				let t166 = b16_ai32ai32_p(l, lid0, t152, (t154.as_ptr() as *const u8), 0u32, (t155.as_ptr() as *const u8), 0u32);
				t153 = bsl_r(t152, t166, t153);
			}
			let t167 = and_r(t141, t153);
			{
				let t168 = splat(x34);
				x33 = bsl_r(t167, t168, x33);
			}
			let t169 = and_r(t141, live);
			let t170 = x34;
			x34 = (x34).wrapping_add(1u32);
		}
		let t171 = ceq_r(x33, t40);
		let t172 = and_r(x32, t171);
		x35 = t172;
		let mut t173 = [Z; 8];
		let t174 = and_r(t53, x35);
		let t175 = bic_r(t53, x35);
		if any(&t174) {
			let mut t176 = [[0u8; 32]; 32];
			let t177 = words8(x29_0);
			let t178 = words8(x29_4);
			let t179 = words8(x29_8);
			let t180 = words8(x29_12);
			let t181 = words8(x29_16);
			let t182 = words8(x29_20);
			let t183 = words8(x29_24);
			let t184 = words8(x29_25);
			let t185 = words8(x29_26);
			let t186 = words8(x29_28);
			for j in 0..32 { (t176[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t177[j]); (t176[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t178[j]); (t176[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t179[j]); (t176[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t180[j]); (t176[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t181[j]); (t176[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t182[j]); (t176[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t183[j] != 0)); (t176[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t184[j] != 0)); (t176[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t185[j]) as u16)); (t176[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t186[j]); }
			let t187: [uint32x4_t; 8];
			let t188 = bits(&t174);
			if t188.count_ones() <= 2 {
				let mut t189 = [0u32; 32];
				let mut t190 = t188;
				while t190 != 0 {
					let j = t190.trailing_zeros() as usize;
					t190 &= t190 - 1;
					let t191 = b18_s_f(l, lid0, ((t176.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)));
					t189[j] = vgetq_lane_u32::<0>(t191[0]);
				}
				t187 = regs8(t189);
			} else {
				let t192 = b18_ai32_p(l, lid0, t174, (t176.as_ptr() as *const u8), 0u32);
				t187 = t192;
			}
			t173 = bsl_r(t174, t187, t173);
		}
		{
			t173 = bsl_r(t175, t0, t173);
		}
		x36 = t173;
		let mut t193 = [Z; 8];
		let t194 = and_r(t53, x35);
		let t195 = bic_r(t53, x35);
		{
			t193 = bsl_r(t194, t35, t193);
		}
		{
			t193 = bsl_r(t195, t0, t193);
		}
		let t196 = b19_lisr8_p(l, lid0, t53, t193, x9, x10, arg8);
		let t197 = ix_on(t53, t31);
		let t198 = ld_u32((t196.as_ptr() as *const u8) as *const u8, t197, 8);
		x37_0 = t198;
		let t199 = b19_lisr8_p(l, lid0, t53, x36, x9, x10, arg8);
		let t200 = ix_on(t53, t31);
		let t201 = ld_u32((t199.as_ptr() as *const u8) as *const u8, t200, 8);
		x38_0 = t201;
		let t202 = b12_ss_p(l, lid0, t53, t29.as_ptr(), 32u32);
		x39 = t202;
		let t203 = b12_ss_p(l, lid0, t53, t29.as_ptr(), 40u32);
		x40 = t203;
		let t204 = b12_ss_p(l, lid0, t53, t29.as_ptr(), 56u32);
		x41 = t204;
		let t205: [uint32x4_t; 8] = lo(x37_0);
		let t206: u64 = ((((x39) as usize as *const u8)) as usize as u64);
		let t207 = splat((t206) as u32);
		let t208 = splat(((t206) >> 32) as u32);
		let t209 = add_r(t207, t205);
		let t210 = clt_r(t209, t207);
		let t211: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t208[r], Z, t210[r]));
		let t212 = cat_w(lo(t209), t211);
		let t213: u64 = x23;
		let t214 = splat((t213) as u32);
		let t215 = splat(((t213) >> 32) as u32);
		let t216 = lt64_r(lo(t212), hi(t212), t214, t215);
		let t217 = and_r(x35, t216);
		let t218: [uint32x4_t; 8] = lo(x38_0);
		let t219: u64 = ((((x40) as usize as *const u8)) as usize as u64);
		let t220 = splat((t219) as u32);
		let t221 = splat(((t219) >> 32) as u32);
		let t222 = add_r(t220, t218);
		let t223 = clt_r(t222, t220);
		let t224: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t221[r], Z, t223[r]));
		let t225 = cat_w(lo(t222), t224);
		let t226 = add_r(lo(t225), x36);
		let t227 = clt_r(t226, lo(t225));
		let t228: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t225[(r + 8)], Z, t227[r]));
		let t229 = cat_w(lo(t226), t228);
		let t230: u64 = x24;
		let t231 = splat((t230) as u32);
		let t232 = splat(((t230) >> 32) as u32);
		let t233 = lt64_r(t231, t232, lo(t229), hi(t229));
		let t234 = mvn_r(t233);
		let t235 = and_r(t217, t234);
		let t236: [uint32x4_t; 8] = lo(x37_0);
		let t237: u64 = ((((x41) as usize as *const u8)) as usize as u64);
		let t238 = splat((t237) as u32);
		let t239 = splat(((t237) >> 32) as u32);
		let t240 = add_r(t238, t236);
		let t241 = clt_r(t240, t238);
		let t242: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t239[r], Z, t241[r]));
		let t243 = cat_w(lo(t240), t242);
		let t244: u64 = x25;
		let t245 = splat((t244) as u32);
		let t246 = splat(((t244) >> 32) as u32);
		let t247 = lt64_r(lo(t243), hi(t243), t245, t246);
		let t248 = and_r(t235, t247);
		x42 = t248;
		x43 = t40;
		let t249 = and_r(t53, x42);
		if any(&t249) {
			let t250 = b20_sss_p(l, lid0, t249, t29.as_ptr(), 88u32, 1u32);
			let t251: [uint32x4_t; 8] = lo(x38_0);
			let t252: u64 = (((((t250).wrapping_add(x40)) as usize as *const u8)) as usize as u64);
			let t253 = splat((t252) as u32);
			let t254 = splat(((t252) >> 32) as u32);
			let t255 = add_r(t253, t251);
			let t256 = clt_r(t255, t253);
			let t257: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t254[r], Z, t256[r]));
			let t258 = cat_w(lo(t255), t257);
			let t259 = cat_w(lo(t258), hi(t258));
			x44 = t259;
			x45 = x29_8;
			let mut t260 = t249;
			loop {
				// Lanes part: each its own rounds.
				let mut t261 = [[0u8; 32]; 32];
				let t262 = words8(x29_0);
				let t263 = words8(x29_4);
				let t264 = words8(x29_8);
				let t265 = words8(x29_12);
				let t266 = words8(x29_16);
				let t267 = words8(x29_20);
				let t268 = words8(x29_24);
				let t269 = words8(x29_25);
				let t270 = words8(x29_26);
				let t271 = words8(x29_28);
				for j in 0..32 { (t261[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t262[j]); (t261[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t263[j]); (t261[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t264[j]); (t261[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t265[j]); (t261[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t266[j]); (t261[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t267[j]); (t261[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t268[j] != 0)); (t261[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t269[j] != 0)); (t261[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t270[j]) as u16)); (t261[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t271[j]); }
				let t272 = (t261.as_ptr() as *const u8);
				let t273 = b21_ai32p7p7_p(l, lid0, t260, t272, 0u32, &mut x45, &mut x46);
				x47 = bsl_r(t260, t273, x47);
				let t274 = cne_r(t273, t0);
				let t275 = cne_r(x47, t40);
				let t276 = and_r(t274, t275);
				t260 = and_r(t260, t276);
				if !(any(&t260)) { break; }
				x48 = 0u32;
				let mut t277 = t260;
				loop {
					// Lanes part: each its own rounds.
					let t278 = splat(x48);
					let t279 = clt_r(t278, x47);
					t277 = and_r(t277, t279);
					if !(any(&t277)) { break; }
					let t280: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x46[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x48)) & 31) as i32))));
					let t281: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t280[r], vdupq_n_u32(255)));
					let t282: u64 = 1u64;
					let t283 = splat((t282) as u32);
					let t284 = add_r(lo(x44), t283);
					let t285 = clt_r(t284, lo(x44));
					let t286: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x44[(r + 8)], Z, t285[r]));
					let t287 = cat_w(lo(t284), t286);
					let t288 = x44;
					x44 = bsl_w(t277, t287, x44);
					let t289 = cat_w(t277, t277);
					let t290: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t288[r], t289[r]));
					let t291: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t288[(r + 8)], t289[(r + 8)]));
					let t292 = cat_w(t290, t291);
					let t293: u64 = (((t29.as_ptr() as *const *const u8).read_unaligned()) as usize as u64);
					let t294 = splat((t293) as u32);
					let t295 = splat(((t293) >> 32) as u32);
					let t296 = add_r(t294, lo(t292));
					let t297 = clt_r(t296, t294);
					let t298 = adc_r(t295, hi(t292), t297);
					let t299 = cat_w(lo(t296), t298);
					let t300 = words16(t299);
					let t301 = words8(t281);
					let t302 = words8(t277);
					for j in 0..32 { if t302[j] != 0 { ((((t300[32 + j] as u64) << 32 | t300[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(((t301[j]) as u8)); } }
					let t303 = and_r(t277, live);
					let t304 = x48;
					x48 = (x48).wrapping_add(1u32);
				}
			}
			let t305: [uint32x4_t; 8] = lo(x38_0);
			let t306: u64 = ((((x40) as usize as *const u8)) as usize as u64);
			let t307 = splat((t306) as u32);
			let t308 = splat(((t306) >> 32) as u32);
			let t309 = add_r(t307, t305);
			let t310 = clt_r(t309, t307);
			let t311: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t308[r], Z, t310[r]));
			let t312 = cat_w(lo(t309), t311);
			let t313 = add_r(lo(t312), x36);
			let t314 = clt_r(t313, lo(t312));
			let t315: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t312[(r + 8)], Z, t314[r]));
			let t316 = cat_w(lo(t313), t315);
			let t317 = b20_sss_p(l, lid0, t249, t29.as_ptr(), 64u32, 8u32);
			let t318: u64 = 8u64;
			let t319 = splat((t318) as u32);
			let t320: [uint32x4_t; 8] = lo(x37_0);
			let t321: u64 = ((((x39) as usize as *const u8)) as usize as u64);
			let t322 = splat((t321) as u32);
			let t323 = splat(((t321) >> 32) as u32);
			let t324 = add_r(t322, t320);
			let t325 = clt_r(t324, t322);
			let t326: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t323[r], Z, t325[r]));
			let t327 = cat_w(lo(t324), t326);
			let t328 = mulhi_r(t319, lo(t327));
			let t329 = mul_r(t319, lo(t327));
			let t330 = mla_r(t328, t319, hi(t327));
			let t331 = cat_w(t329, t330);
			let t332: u64 = t317;
			let t333 = splat((t332) as u32);
			let t334 = splat(((t332) >> 32) as u32);
			let t335 = add_r(t333, lo(t331));
			let t336 = clt_r(t335, t333);
			let t337 = adc_r(t334, hi(t331), t336);
			let t338 = cat_w(lo(t335), t337);
			let t339 = cat_w(t249, t249);
			let t340: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t338[r], t339[r]));
			let t341: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t338[(r + 8)], t339[(r + 8)]));
			let t342 = cat_w(t340, t341);
			let t343: u64 = (((t29.as_ptr() as *const *const u8).read_unaligned()) as usize as u64);
			let t344 = splat((t343) as u32);
			let t345 = splat(((t343) >> 32) as u32);
			let t346 = add_r(t344, lo(t342));
			let t347 = clt_r(t346, t344);
			let t348 = adc_r(t345, hi(t342), t347);
			let t349 = cat_w(lo(t346), t348);
			let t350 = words16(t349);
			let t351 = words16(t316);
			let t352 = words8(t249);
			for j in 0..32 { if t352[j] != 0 { ((((t350[32 + j] as u64) << 32 | t350[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t351[32 + j] as u64) << 32 | t351[j] as u64)); } }
			let t353 = b20_sss_p(l, lid0, t249, t29.as_ptr(), 72u32, 8u32);
			let t354: u64 = 8u64;
			let t355 = splat((t354) as u32);
			let t356: [uint32x4_t; 8] = lo(x37_0);
			let t357: u64 = ((((x39) as usize as *const u8)) as usize as u64);
			let t358 = splat((t357) as u32);
			let t359 = splat(((t357) >> 32) as u32);
			let t360 = add_r(t358, t356);
			let t361 = clt_r(t360, t358);
			let t362: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t359[r], Z, t361[r]));
			let t363 = cat_w(lo(t360), t362);
			let t364 = mulhi_r(t355, lo(t363));
			let t365 = mul_r(t355, lo(t363));
			let t366 = mla_r(t364, t355, hi(t363));
			let t367 = cat_w(t365, t366);
			let t368: u64 = t353;
			let t369 = splat((t368) as u32);
			let t370 = splat(((t368) >> 32) as u32);
			let t371 = add_r(t369, lo(t367));
			let t372 = clt_r(t371, t369);
			let t373 = adc_r(t370, hi(t367), t372);
			let t374 = cat_w(lo(t371), t373);
			let t375 = cat_w(t249, t249);
			let t376: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t374[r], t375[r]));
			let t377: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t374[(r + 8)], t375[(r + 8)]));
			let t378 = cat_w(t376, t377);
			let t379: u64 = (((t29.as_ptr() as *const *const u8).read_unaligned()) as usize as u64);
			let t380 = splat((t379) as u32);
			let t381 = splat(((t379) >> 32) as u32);
			let t382 = add_r(t380, lo(t378));
			let t383 = clt_r(t382, t380);
			let t384 = adc_r(t381, hi(t378), t383);
			let t385 = cat_w(lo(t382), t384);
			let t386 = words16(t385);
			let t387 = words16(x30);
			let t388 = words8(t249);
			for j in 0..32 { if t388[j] != 0 { ((((t386[32 + j] as u64) << 32 | t386[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t387[32 + j] as u64) << 32 | t387[j] as u64)); } }
			let t389: [uint32x4_t; 8] = lo(x37_0);
			let t390: u64 = (((((x22).wrapping_add(x39)) as usize as *const u8)) as usize as u64);
			let t391 = splat((t390) as u32);
			let t392 = splat(((t390) >> 32) as u32);
			let t393 = add_r(t391, t389);
			let t394 = clt_r(t393, t391);
			let t395: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t392[r], Z, t394[r]));
			let t396 = cat_w(lo(t393), t395);
			let t397: [uint32x4_t; 8] = lo(t396);
			x43 = bsl_r(t249, t397, x43);
		}
		let t398 = (x26 as *mut u32).add((x9) as usize);
		if all(&t53) {
			vst1q_u32(t398.add(0), x43[0]);
			vst1q_u32(t398.add(4), x43[1]);
			vst1q_u32(t398.add(8), x43[2]);
			vst1q_u32(t398.add(12), x43[3]);
			vst1q_u32(t398.add(16), x43[4]);
			vst1q_u32(t398.add(20), x43[5]);
			vst1q_u32(t398.add(24), x43[6]);
			vst1q_u32(t398.add(28), x43[7]);
		} else {
			stj_u32(t53, x43, |j| t398.add(j) as *mut u8);
		}
		let mut t399 = [Z; 8];
		let t400 = and_r(t53, x42);
		let t401 = bic_r(t53, x42);
		{
			t399 = bsl_r(t400, t35, t399);
		}
		{
			t399 = bsl_r(t401, t0, t399);
		}
		let t402 = b22_lisr8_p(l, lid0, t53, t399, x9, x10, arg8);
		x49 = t402;
		let mut t403 = [Z; 8];
		let t404 = and_r(t53, x42);
		let t405 = bic_r(t53, x42);
		{
			t403 = bsl_r(t404, x36, t403);
		}
		{
			t403 = bsl_r(t405, t0, t403);
		}
		let t406 = b22_lisr8_p(l, lid0, t53, t403, x9, x10, arg8);
		x50 = t406;
		b23__p(l, lid0, t53);
		let t407 = iota(x9);
		let t408 = ceq_r(t407, t0);
		let t409 = splat(if ((x49) > (0u32)) { u32::MAX } else { 0 });
		let t410 = and_r(t408, t409);
		let t411 = and_r(t53, t410);
		{
			let t412 = b20_sss_p(l, lid0, t411, t29.as_ptr(), 80u32, 8u32);
			x51 = t412;
			let t413 = b12_ss_p(l, lid0, t411, t29.as_ptr(), 48u32);
			x52 = t413;
			x53 = x39;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x53) < ((x39).wrapping_add(((x49) as u64))))) { break; }
				let t414 = b20_sss_p(l, lid0, t411, t29.as_ptr(), 72u32, 8u32);
				x54 = ((t29.as_ptr() as *const *const u8).read_unaligned().wrapping_add((t414).wrapping_add((8u64).wrapping_mul(x53)) as usize) as *const u64).read_unaligned();
				let t415 = splat64(((x54) & (x52)));
				x55 = bsl_w(t411, t415, x55);
				loop {
					// Rounds of one condition: every lane goes on.
					let t416: u64 = 8u64;
					let t417 = splat((t416) as u32);
					let t418 = mulhi_r(t417, lo(x55));
					let t419 = mul_r(t417, lo(x55));
					let t420 = mla_r(t418, t417, hi(x55));
					let t421 = cat_w(t419, t420);
					let t422: u64 = x51;
					let t423 = splat((t422) as u32);
					let t424 = splat(((t422) >> 32) as u32);
					let t425 = add_r(t423, lo(t421));
					let t426 = clt_r(t425, t423);
					let t427 = adc_r(t424, hi(t421), t426);
					let t428 = cat_w(lo(t425), t427);
					let t429 = cat_w(t411, t411);
					let t430: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t428[r], t429[r]));
					let t431: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t428[(r + 8)], t429[(r + 8)]));
					let t432 = cat_w(t430, t431);
					let t433: u64 = (((t29.as_ptr() as *const *const u8).read_unaligned()) as usize as u64);
					let t434 = splat((t433) as u32);
					let t435 = splat(((t433) >> 32) as u32);
					let t436 = add_r(t434, lo(t432));
					let t437 = clt_r(t436, t434);
					let t438 = adc_r(t435, hi(t432), t437);
					let t439 = cat_w(lo(t436), t438);
					let t440: [uint32x4_t; 8] = lo(t439);
					let t441: [uint32x4_t; 8] = hi(t439);
					let t442 = addrs(t440, t441, t411);
					let mut t443 = [Z; 16];
					t443 = ldj_u64(|j| (t442[j] as *const u8) as *const u8);
					let t444: u64 = 0u64;
					let t445 = splat((t444) as u32);
					let t446: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t443[r], t443[(r + 8)], t445[r], Z));
					let t447 = mvn_r(t446);
					let t448 = and_r(t447, t411);
					if !(any(&t448)) { break; }
					let t449: u64 = 1u64;
					let t450 = splat((t449) as u32);
					let t451 = add_r(lo(x55), t450);
					let t452 = clt_r(t451, lo(x55));
					let t453: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x55[(r + 8)], Z, t452[r]));
					let t454 = cat_w(lo(t451), t453);
					let t455: u64 = x52;
					let t456 = splat((t455) as u32);
					let t457 = splat(((t455) >> 32) as u32);
					let t458 = and_r(lo(t454), t456);
					let t459 = and_r(hi(t454), t457);
					let t460 = cat_w(t458, t459);
					x55 = bsl_w(t411, t460, x55);
				}
				let t461: u64 = 8u64;
				let t462 = splat((t461) as u32);
				let t463 = mulhi_r(t462, lo(x55));
				let t464 = mul_r(t462, lo(x55));
				let t465 = mla_r(t463, t462, hi(x55));
				let t466 = cat_w(t464, t465);
				let t467: u64 = x51;
				let t468 = splat((t467) as u32);
				let t469 = splat(((t467) >> 32) as u32);
				let t470 = add_r(t468, lo(t466));
				let t471 = clt_r(t470, t468);
				let t472 = adc_r(t469, hi(t466), t471);
				let t473 = cat_w(lo(t470), t472);
				let t474 = cat_w(t411, t411);
				let t475: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t473[r], t474[r]));
				let t476: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t473[(r + 8)], t474[(r + 8)]));
				let t477 = cat_w(t475, t476);
				let t478: u64 = (((t29.as_ptr() as *const *const u8).read_unaligned()) as usize as u64);
				let t479 = splat((t478) as u32);
				let t480 = splat(((t478) >> 32) as u32);
				let t481 = add_r(t479, lo(t477));
				let t482 = clt_r(t481, t479);
				let t483 = adc_r(t480, hi(t477), t482);
				let t484 = cat_w(lo(t481), t483);
				let t485 = words16(t484);
				let t486 = words8(t411);
				for j in 0..32 { if t486[j] != 0 { ((((t485[32 + j] as u64) << 32 | t485[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((((x54) & (18446744069414584320u64))) | (((x22).wrapping_add(x53)).wrapping_add(1u64)))); } }
				let t487 = x53;
				x53 = (x53).wrapping_add(1u64);
			}
			if any(&t411) { ((t29.as_ptr() as *const *const u8).read_unaligned().wrapping_add(((t29.as_ptr().wrapping_add(8u64 as usize) as *const u64).read_unaligned()).wrapping_add(56u64) as usize) as *mut u64).write_unaligned((x41).wrapping_add(((x49) as u64))); }
			if any(&t411) { ((t29.as_ptr() as *const *const u8).read_unaligned().wrapping_add(((t29.as_ptr().wrapping_add(8u64 as usize) as *const u64).read_unaligned()).wrapping_add(40u64) as usize) as *mut u64).write_unaligned((x40).wrapping_add(((x50) as u64))); }
			if any(&t411) { ((t29.as_ptr() as *const *const u8).read_unaligned().wrapping_add(((t29.as_ptr().wrapping_add(8u64 as usize) as *const u64).read_unaligned()).wrapping_add(32u64) as usize) as *mut u64).write_unaligned((x39).wrapping_add(((x49) as u64))); }
		}
		b23__p(l, lid0, t53);
		let t488 = cne_r(x29_28, t40);
		let t489 = and_r(x29_24, t488);
		let t490 = and_r(t53, t489);
		if any(&t490) {
			x56 = x31;
			let t491 = mvn_r(x29_25);
			let t492 = ceq_r(x31, t40);
			let t493 = and_r(t491, t492);
			let t494 = and_r(t490, t493);
			if any(&t494) {
				let mut t495 = [[0u8; 32]; 32];
				let t496 = words8(x29_0);
				let t497 = words8(x29_4);
				let t498 = words8(x29_8);
				let t499 = words8(x29_12);
				let t500 = words8(x29_16);
				let t501 = words8(x29_20);
				let t502 = words8(x29_24);
				let t503 = words8(x29_25);
				let t504 = words8(x29_26);
				let t505 = words8(x29_28);
				for j in 0..32 { (t495[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t496[j]); (t495[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t497[j]); (t495[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t498[j]); (t495[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t499[j]); (t495[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t500[j]); (t495[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t501[j]); (t495[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t502[j] != 0)); (t495[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t503[j] != 0)); (t495[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t504[j]) as u16)); (t495[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t505[j]); }
				let t506 = b15_sai32l_p(l, lid0, t494, t29.as_ptr(), (t495.as_ptr() as *const u8), 0u32, x30);
				x57 = t506;
				let t507 = cne_r(x57, t40);
				let t508: [uint32x4_t; 8] = lo(x37_0);
				let t509: u64 = (((((x22).wrapping_add(x39)) as usize as *const u8)) as usize as u64);
				let t510 = splat((t509) as u32);
				let t511 = splat(((t509) >> 32) as u32);
				let t512 = add_r(t510, t508);
				let t513 = clt_r(t512, t510);
				let t514: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t511[r], Z, t513[r]));
				let t515 = cat_w(lo(t512), t514);
				let t516: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x57[r], Z, t515[r], t515[(r + 8)]));
				let t517 = and_r(t507, t516);
				let mut t518 = [Z; 8];
				let t519 = and_r(t494, t517);
				let t520 = bic_r(t494, t517);
				{
					t518 = bsl_r(t519, x57, t518);
				}
				{
					t518 = bsl_r(t520, t0, t518);
				}
				x56 = bsl_r(t494, t518, x56);
			}
			let t521 = bic_r(t490, t493);
			if any(&t521) {
				let t522 = and_r(t521, x35);
				{
					x56 = bsl_r(t522, x43, x56);
				}
				let t523 = bic_r(t521, x35);
				if any(&t523) {
					let t524 = and_r(t523, x32);
					if any(&t524) {
						let t525 = ix_on(t524, x33);
						let t526 = x26 as *const u32;
						let mut t527 = [Z; 8];
						let t528 = words8(t525);
						t527 = ldj_u32(|j| t526.add(t528[j] as usize) as *const u8);
						x56 = bsl_r(t524, t527, x56);
					}
				}
			}
			let t529 = words8(x29_28);
			stj_u32(t490, x56, |j| (x17 as *mut u8).add(t529[j] as usize * 1));
		}
		b3__p(l, lid0, t53);
		let t530 = and_r(t53, live);
		x27 = (x27).wrapping_add(x10);
	}
}

/// `delta_instance`.
#[inline(always)]
unsafe fn b1_r5ssp7_f(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32, x3: &mut [uint32x4_t; 8]) -> u32 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b24_r5s_f(l, lid0, arg5, x1);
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
unsafe fn b3__p(l: &Launch, lid0: u32, k: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `ukl_tg_barrier`.
#[inline(always)]
unsafe fn b3__f(l: &Launch, lid0: u32) {
	let mut live = splat(u32::MAX);
}

/// `doc_of`.
#[inline(always)]
unsafe fn b4_r0r1r2_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [[u8; 168]; 32] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = b6_r0s_f(l, lid0, arg0, (arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = b6_r0s_f(l, lid0, arg0, (arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = b6_r0s_f(l, lid0, arg0, (arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = b6_r0s_f(l, lid0, arg0, (arg1.wrapping_add((4u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = b25_ssssss_f(l, lid0, t0, x3_0, t1, x3_16, t2, t3);
	for j in 0..32 { { res[j] = (((t4.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `atoms_of`.
#[inline(always)]
unsafe fn b5_s_f(l: &Launch, lid0: u32, x0: *const u8) -> [u8; 16] {
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [u8; 16] = [0u8; 16];
	x1_0 = (0usize as *const u8);
	x1_8 = 0u64;
	x1_0 = x0;
	x1_8 = (x0.wrapping_add(40u64 as usize) as *const u64).read_unaligned();
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u64).write_unaligned(x1_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b6_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	let t0 = b26_r0s_f(l, lid0, arg0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `rr_lang_names`.
#[inline(always)]
unsafe fn b7_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0: u64 = 332u64;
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

/// `rr_lang_name`.
#[inline(always)]
unsafe fn b8_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6_0 = [Z; 16];
	let mut x6_8 = [Z; 8];
	let mut x6_12 = [Z; 8];
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	let t0: u64 = 328u64;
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
	x2 = t9;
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
	x3 = t19;
	let t20 = splat(4u32);
	let t21 = mul_r(t20, x2);
	let t22 = splat(336u32);
	let t23 = add_r(t22, t21);
	x4 = t23;
	let t24 = mul_r(t20, x3);
	let t25 = add_r(x4, t24);
	x5 = t25;
	let t26 = splat64((((0usize as *const u8)) as usize as u64));
	x6_0 = t26;
	let t27: [uint32x4_t; 8] = lo(x6_0);
	let t28: [uint32x4_t; 8] = hi(x6_0);
	let t29 = addrs(t27, t28, live);
	let t30 = [Z; 8];
	x6_8 = t30;
	x6_12 = t30;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t31: [uint32x4_t; 8] = lo(x6_0);
	let t32: [uint32x4_t; 8] = hi(x6_0);
	let t33 = addrs(t31, t32, live);
	let t34 = cgt_r(x1, t30);
	let mut t35 = [Z; 8];
	let t36 = and_r(live, t34);
	let t37 = bic_r(live, t34);
	{
		let t38 = splat(1u32);
		let t39 = sub_r(x1, t38);
		let t40 = mul_r(t20, t39);
		let t41 = add_r(x4, t40);
		let t42 = add_r(lo(x0), t41);
		let t43 = clt_r(t42, lo(x0));
		let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t43[r]));
		let t45 = cat_w(lo(t42), t44);
		let t46: [uint32x4_t; 8] = lo(t45);
		let t47: [uint32x4_t; 8] = hi(t45);
		let t48 = addrs(t46, t47, t36);
		let mut t49 = [Z; 8];
		t49 = ldj_u32(|j| (t48[j] as *const u8) as *const u8);
		t35 = bsl_r(t36, t49, t35);
	}
	{
		t35 = bsl_r(t37, t30, t35);
	}
	let t50 = add_r(x5, t35);
	x6_8 = t50;
	let t51 = mul_r(t20, x1);
	let t52 = add_r(x4, t51);
	let t53 = add_r(lo(x0), t52);
	let t54 = clt_r(t53, lo(x0));
	let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t54[r]));
	let t56 = cat_w(lo(t53), t55);
	let t57: [uint32x4_t; 8] = lo(t56);
	let t58: [uint32x4_t; 8] = hi(t56);
	let t59 = addrs(t57, t58, live);
	let mut t60 = [Z; 8];
	t60 = ldj_u32(|j| (t59[j] as *const u8) as *const u8);
	let t61 = add_r(x5, t60);
	x6_12 = t61;
	x6_16 = ((0i32) != 0);
	let mut t62 = [[0u8; 24]; 32];
	let t63 = words16(x6_0);
	let t64 = words8(x6_8);
	let t65 = words8(x6_12);
	for j in 0..32 { (t62[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t63[32 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8)); (t62[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t64[j]); (t62[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t65[j]); (t62[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t62[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t62[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t62[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..32 { { res[j] = (((t62.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `rr_lang_name`.
#[inline(always)]
unsafe fn b8_ll_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6_0 = [Z; 16];
	let mut x6_8 = [Z; 8];
	let mut x6_12 = [Z; 8];
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	let t0: u64 = 328u64;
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
	x2 = t9;
	let t10: u64 = 332u64;
	let t11 = splat((t10) as u32);
	let t12 = add_r(lo(x0), t11);
	let t13 = clt_r(t12, lo(x0));
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t13[r]));
	let t15 = cat_w(lo(t12), t14);
	let t16: [uint32x4_t; 8] = lo(t15);
	let t17: [uint32x4_t; 8] = hi(t15);
	let t18 = addrs(t16, t17, splat(u32::MAX));
	let mut t19 = [Z; 8];
	t19 = ldj_u32(|j| (t18[j] as *const u8) as *const u8);
	x3 = t19;
	let t20 = splat(4u32);
	let t21 = mul_r(t20, x2);
	let t22 = splat(336u32);
	let t23 = add_r(t22, t21);
	x4 = t23;
	let t24 = mul_r(t20, x3);
	let t25 = add_r(x4, t24);
	x5 = t25;
	let t26 = splat64((((0usize as *const u8)) as usize as u64));
	x6_0 = t26;
	let t27: [uint32x4_t; 8] = lo(x6_0);
	let t28: [uint32x4_t; 8] = hi(x6_0);
	let t29 = addrs(t27, t28, splat(u32::MAX));
	let t30 = [Z; 8];
	x6_8 = t30;
	x6_12 = t30;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t31: [uint32x4_t; 8] = lo(x6_0);
	let t32: [uint32x4_t; 8] = hi(x6_0);
	let t33 = addrs(t31, t32, splat(u32::MAX));
	let t34 = cgt_r(x1, t30);
	let mut t35 = [Z; 8];
	let t36 = mvn_r(t34);
	{
		let t37 = splat(1u32);
		let t38 = sub_r(x1, t37);
		let t39 = mul_r(t20, t38);
		let t40 = add_r(x4, t39);
		let t41 = add_r(lo(x0), t40);
		let t42 = clt_r(t41, lo(x0));
		let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t42[r]));
		let t44 = cat_w(lo(t41), t43);
		let t45: [uint32x4_t; 8] = lo(t44);
		let t46: [uint32x4_t; 8] = hi(t44);
		let t47 = addrs(t45, t46, t34);
		let mut t48 = [Z; 8];
		t48 = ldj_u32(|j| (t47[j] as *const u8) as *const u8);
		t35 = bsl_r(t34, t48, t35);
	}
	{
		t35 = bsl_r(t36, t30, t35);
	}
	let t49 = add_r(x5, t35);
	x6_8 = t49;
	let t50 = mul_r(t20, x1);
	let t51 = add_r(x4, t50);
	let t52 = add_r(lo(x0), t51);
	let t53 = clt_r(t52, lo(x0));
	let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t53[r]));
	let t55 = cat_w(lo(t52), t54);
	let t56: [uint32x4_t; 8] = lo(t55);
	let t57: [uint32x4_t; 8] = hi(t55);
	let t58 = addrs(t56, t57, splat(u32::MAX));
	let mut t59 = [Z; 8];
	t59 = ldj_u32(|j| (t58[j] as *const u8) as *const u8);
	let t60 = add_r(x5, t59);
	x6_12 = t60;
	x6_16 = ((0i32) != 0);
	let mut t61 = [[0u8; 24]; 32];
	let t62 = words16(x6_0);
	let t63 = words8(x6_8);
	let t64 = words8(x6_12);
	for j in 0..32 { (t61[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t62[32 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8)); (t61[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t63[j]); (t61[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t64[j]); (t61[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t61[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t61[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t61[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..32 { { res[j] = (((t61.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `atoms_find`.
#[inline(always)]
unsafe fn b9_sai24l_f(l: &Launch, lid0: u32, x0: *const u8, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x7 = [Z; 16];
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 16];
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = b12_ss_f(l, lid0, x0, 0u32);
	x3 = t0;
	let t1 = b12_ss_f(l, lid0, x0, 32u32);
	x4 = (x3).wrapping_add(t1);
	let t2 = b12_ss_f(l, lid0, x0, 48u32);
	x5 = t2;
	let t3 = b20_sss_f(l, lid0, x0, 80u32, 8u32);
	x6 = t3;
	let t4: u64 = 18446744069414584320u64;
	let t5 = splat((t4) as u32);
	let t6 = splat(((t4) >> 32) as u32);
	let t7 = and_r(lo(x2), t5);
	let t8 = and_r(hi(x2), t6);
	let t9 = cat_w(t7, t8);
	x7 = t9;
	let t10: u64 = x5;
	let t11 = splat((t10) as u32);
	let t12 = splat(((t10) >> 32) as u32);
	let t13 = and_r(lo(x2), t11);
	let t14 = and_r(hi(x2), t12);
	let t15 = cat_w(t13, t14);
	x8 = t15;
	let mut t16 = live;
	loop {
		// Lanes part: each its own rounds.
		let t17 = splat(if true { u32::MAX } else { 0 });
		t16 = and_r(t16, t17);
		if !(any(&t16)) { break; }
		let t18: u64 = 8u64;
		let t19 = splat((t18) as u32);
		let t20 = mulhi_r(t19, lo(x8));
		let t21 = mul_r(t19, lo(x8));
		let t22 = mla_r(t20, t19, hi(x8));
		let t23 = cat_w(t21, t22);
		let t24: u64 = x6;
		let t25 = splat((t24) as u32);
		let t26 = splat(((t24) >> 32) as u32);
		let t27 = add_r(t25, lo(t23));
		let t28 = clt_r(t27, t25);
		let t29 = adc_r(t26, hi(t23), t28);
		let t30 = cat_w(lo(t27), t29);
		let t31 = cat_w(t16, t16);
		let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t30[r], t31[r]));
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t30[(r + 8)], t31[(r + 8)]));
		let t34 = cat_w(t32, t33);
		let t35: u64 = ((a0) as usize as u64);
		let t36 = splat((t35) as u32);
		let t37 = splat(((t35) >> 32) as u32);
		let t38 = add_r(t36, lo(t34));
		let t39 = clt_r(t38, t36);
		let t40 = adc_r(t37, hi(t34), t39);
		let t41 = cat_w(lo(t38), t40);
		let t42: [uint32x4_t; 8] = lo(t41);
		let t43: [uint32x4_t; 8] = hi(t41);
		let t44 = addrs(t42, t43, t16);
		let mut t45 = [Z; 16];
		t45 = ldj_u64(|j| (t44[j] as *const u8) as *const u8);
		x9 = t45;
		let t46: u64 = 0u64;
		let t47 = splat((t46) as u32);
		let t48: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x9[r], x9[(r + 8)], t47[r], Z));
		let t49 = and_r(t48, t16);
		if any(&t49) {
			let t50 = splat(4294967295u32);
			res = bsl_r(t16, t50, res);
			live = bic_r(live, t16);
		}
		let t51 = and_r(t16, live);
		if any(&t51) {
			let t52: [uint32x4_t; 8] = lo(x9);
			let t53 = splat(1u32);
			let t54 = sub_r(t52, t53);
			x10 = t54;
			let t55: u64 = 18446744069414584320u64;
			let t56 = splat((t55) as u32);
			let t57 = splat(((t55) >> 32) as u32);
			let t58 = and_r(lo(x9), t56);
			let t59 = and_r(hi(x9), t57);
			let t60 = cat_w(t58, t59);
			let t61: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t60[r], t60[(r + 8)], x7[r], x7[(r + 8)]));
			let t62: u64 = x3;
			let t63 = splat((t62) as u32);
			let t64 = splat(((t62) >> 32) as u32);
			let t65: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x10[r], Z, t63[r], t64[r]));
			let t66 = mvn_r(t65);
			let t67 = and_r(t61, t66);
			let t68: u64 = x4;
			let t69 = splat((t68) as u32);
			let t70 = splat(((t68) >> 32) as u32);
			let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x10[r], Z, t69[r], t70[r]));
			let t72 = and_r(t67, t71);
			let t73 = and_r(t16, t72);
			let mut t74: [uint32x4_t; 8] = t72;
			if any(&t73) {
				let t75: u64 = x3;
				let t76 = splat((t75) as u32);
				let t77 = splat(((t75) >> 32) as u32);
				let t78 = clt_r(x10, t76);
				let t79 = sub_r(x10, t76);
				let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, t77[r], t78[r]));
				let t81 = cat_w(t79, t80);
				let t82 = b27_slai24_p(l, lid0, t73, x0, t81, x1b, x1i);
				t74 = bsl_r(t73, t82, t74);
			}
			let t83 = and_r(t16, t74);
			{
				res = bsl_r(t83, x10, res);
				live = bic_r(live, t83);
			}
		}
		let t84 = and_r(t16, live);
		let t85: u64 = 1u64;
		let t86 = splat((t85) as u32);
		let t87 = add_r(lo(x8), t86);
		let t88 = clt_r(t87, lo(x8));
		let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x8[(r + 8)], Z, t88[r]));
		let t90 = cat_w(lo(t87), t89);
		let t91: u64 = x5;
		let t92 = splat((t91) as u32);
		let t93 = splat(((t91) >> 32) as u32);
		let t94 = and_r(lo(t90), t92);
		let t95 = and_r(hi(t90), t93);
		let t96 = cat_w(t94, t95);
		x8 = t96;
		t16 = and_r(t16, live);
	}
	res
}

/// `atom_hash`.
#[inline(always)]
unsafe fn b10_ai24_f(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
	let mut x1 = [Z; 16];
	let mut x2 = [Z; 16];
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = splat64(2611923443488327891u64);
	x1 = t0;
	let t1 = splat64(0u64);
	x2 = t1;
	let t2 = iota(x0i);
	let t3 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t2, 24);
	x3 = t3;
	x6 = 0u32;
	let mut t4 = live;
	loop {
		// Lanes part: each its own rounds.
		let t5 = b28_ai24p7p7_p(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = [Z; 8];
		let t7 = cne_r(t5, t6);
		let t8 = splat(4294967295u32);
		let t9 = cne_r(x5, t8);
		let t10 = and_r(t7, t9);
		t4 = and_r(t4, t10);
		if !(any(&t4)) { break; }
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			let t13 = and_r(t12, t4);
			if !(any(&t13)) { break; }
			let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x7)) & 31) as i32))));
			let t15 = splat(255u32);
			let t16 = and_r(t14, t15);
			let t17 = vdupq_n_s32((((((((8u32).wrapping_mul((x6).checked_rem(8u32).unwrap_or(0))) as u64)) as u32)) & 63) as i32);
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t16[r], t17));
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t16[r], vsubq_s32(t17, vdupq_n_s32(32))));
			let t20 = cat_w(t18, t19);
			let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x2[r], t20[r]));
			let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x2[(r + 8)], t20[(r + 8)]));
			let t23 = cat_w(t21, t22);
			x2 = bsl_w(t4, t23, x2);
			if (((x6).checked_rem(8u32).unwrap_or(0)) == (7u32)) {
				let t24 = b29_ll_p(l, lid0, t4, x1, x2);
				x1 = bsl_w(t4, t24, x1);
				x2 = bsl_w(t4, t1, x2);
			}
			let t25 = x7;
			x7 = (x7).wrapping_add(1u32);
			let t26 = x6;
			x6 = (x6).wrapping_add(1u32);
		}
	}
	if (((x6).checked_rem(8u32).unwrap_or(0)) != (0u32)) {
		let t27 = b29_ll_f(l, lid0, x1, x2);
		x1 = t27;
	}
	let t28 = b29_ls_f(l, lid0, x1, ((x6) as u64));
	res = t28;
	return res;
}

/// `syms_n`.
#[inline(always)]
unsafe fn b11_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (((x0.wrapping_add(328u64 as usize) as *const u64).read_unaligned()) as u32);
	return res;
}

/// `atoms_word`.
#[inline(always)]
unsafe fn b12_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> u64 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u64 = (x0.wrapping_add(8u64 as usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((a1).wrapping_add(((x1) as u64)) as usize) as *const u64).read_unaligned();
	return res;
}

/// `atoms_word`.
#[inline(always)]
unsafe fn b12_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u64 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u64 = (x0.wrapping_add(8u64 as usize) as *const u64).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	res = (a0.wrapping_add((a1).wrapping_add(((x1) as u64)) as usize) as *const u64).read_unaligned();
	return res;
}

/// `scan_item`.
#[inline]
unsafe fn b13_ai168sli_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: *const u8, x2: [uint32x4_t; 8], x3: u32) -> [[u8; 32]; 32] {
	let mut x11 = [[0u8; 56]; 32];
	let t0 = iota(x3);
	let mut x3_w: [uint32x4_t; 8] = t0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 8];
	let mut x4_0 = [Z; 8];
	let mut x4_4 = [Z; 8];
	let mut x4_8 = [Z; 8];
	let mut x4_12 = [Z; 8];
	let mut x4_16 = [Z; 8];
	let mut x4_20 = [Z; 8];
	let mut x4_24 = [Z; 8];
	let mut x4_25 = [Z; 8];
	let mut x4_26: u16 = 0;
	let mut x4_28 = [Z; 8];
	let mut live = k;
	let mut res: [[u8; 32]; 32] = [[0u8; 32]; 32];
	if !any(&live) { return res; }
	let t1 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
	x4_24 = t1;
	let t2 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
	x4_25 = t2;
	let t3 = splat(4294967295u32);
	x4_28 = t3;
	let t4 = clt_r(x3_w, x2);
	let t5 = and_r(live, t4);
	if any(&t5) {
		let t6 = iota(x0i);
		let t7 = ix_on(t5, t6);
		let t8 = ld_u64((x0b).wrapping_add((24u64) as usize) as *const u8, t7, 168);
		let t9 = b8_ll_p(l, lid0, t5, t8, x3_w);
		let t10 = iota(0u32);
		let t11 = ix_on(t5, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8) as *const u8, t11, 24);
		x4_0 = bsl_r(t5, t12, x4_0);
		let t13 = ix_on(t5, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(4) as *const u8, t13, 24);
		x4_4 = bsl_r(t5, t14, x4_4);
		let t15 = ix_on(t5, t10);
		let t16 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(8) as *const u8, t15, 24);
		x4_8 = bsl_r(t5, t16, x4_8);
		let t17 = ix_on(t5, t10);
		let t18 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(12) as *const u8, t17, 24);
		x4_12 = bsl_r(t5, t18, x4_12);
		let t19 = ix_on(t5, t10);
		let t20 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 24);
		x4_16 = bsl_r(t5, t20, x4_16);
		let t21 = ix_on(t5, t10);
		let t22 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(20) as *const u8, t21, 24);
		x4_20 = bsl_r(t5, t22, x4_20);
		let mut t23 = [[0u8; 32]; 32];
		let t24 = words8(x4_0);
		let t25 = words8(x4_4);
		let t26 = words8(x4_8);
		let t27 = words8(x4_12);
		let t28 = words8(x4_16);
		let t29 = words8(x4_20);
		let t30 = words8(x4_24);
		let t31 = words8(x4_25);
		let t32 = words8(x4_28);
		for j in 0..32 { (t23[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t24[j]); (t23[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t25[j]); (t23[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t26[j]); (t23[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t27[j]); (t23[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t28[j]); (t23[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t29[j]); (t23[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t30[j] != 0)); (t23[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t31[j] != 0)); (t23[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t23[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t32[j]); }
		let t33 = words8(t5);
		for j in 0..32 { if t33[j] != 0 { res[j] = (((t23.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = bic_r(live, t5);
	}
	if any(&live) {
		let t34 = sub_r(x3_w, x2);
		x3_w = t34;
		x5 = (x1.wrapping_add(344u64 as usize) as *const u32).read_unaligned();
		x6 = (x1.wrapping_add(348u64 as usize) as *const u32).read_unaligned();
		let t35 = [Z; 8];
		let t36 = ceq_r(x3_w, t35);
		let t37 = and_r(live, t36);
		if any(&t37) {
			let t38 = b31_sss_p(l, lid0, t37, x1, 488u32, (488u32).wrapping_add(x5));
			let t39 = splat((t38.as_ptr() as *const u32).read_unaligned());
			x4_0 = bsl_r(t37, t39, x4_0);
			let t40 = splat((t38.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
			x4_4 = bsl_r(t37, t40, x4_4);
			let t41 = splat((t38.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
			x4_8 = bsl_r(t37, t41, x4_8);
			let t42 = splat((t38.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
			x4_12 = bsl_r(t37, t42, x4_12);
			let t43 = splat((t38.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
			x4_16 = bsl_r(t37, t43, x4_16);
			let t44 = splat((t38.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
			x4_20 = bsl_r(t37, t44, x4_20);
			let t45 = splat(336u32);
			x4_28 = bsl_r(t37, t45, x4_28);
			let mut t46 = [[0u8; 32]; 32];
			let t47 = words8(x4_0);
			let t48 = words8(x4_4);
			let t49 = words8(x4_8);
			let t50 = words8(x4_12);
			let t51 = words8(x4_16);
			let t52 = words8(x4_20);
			let t53 = words8(x4_24);
			let t54 = words8(x4_25);
			let t55 = words8(x4_28);
			for j in 0..32 { (t46[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t47[j]); (t46[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t48[j]); (t46[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t49[j]); (t46[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t50[j]); (t46[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t51[j]); (t46[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t52[j]); (t46[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t53[j] != 0)); (t46[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t54[j] != 0)); (t46[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t46[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t55[j]); }
			let t56 = words8(t37);
			for j in 0..32 { if t56[j] != 0 { res[j] = (((t46.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = bic_r(live, t37);
		}
		if any(&live) {
			let t57 = splat(1u32);
			let t58 = ceq_r(x3_w, t57);
			let t59 = and_r(live, t58);
			if any(&t59) {
				let t60 = b31_sss_p(l, lid0, t59, x1, (488u32).wrapping_add(x5), ((488u32).wrapping_add(x5)).wrapping_add(x6));
				let t61 = splat((t60.as_ptr() as *const u32).read_unaligned());
				x4_0 = bsl_r(t59, t61, x4_0);
				let t62 = splat((t60.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
				x4_4 = bsl_r(t59, t62, x4_4);
				let t63 = splat((t60.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
				x4_8 = bsl_r(t59, t63, x4_8);
				let t64 = splat((t60.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
				x4_12 = bsl_r(t59, t64, x4_12);
				let t65 = splat((t60.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
				x4_16 = bsl_r(t59, t65, x4_16);
				let t66 = splat((t60.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
				x4_20 = bsl_r(t59, t66, x4_20);
				let t67 = splat(340u32);
				x4_28 = bsl_r(t59, t67, x4_28);
				let mut t68 = [[0u8; 32]; 32];
				let t69 = words8(x4_0);
				let t70 = words8(x4_4);
				let t71 = words8(x4_8);
				let t72 = words8(x4_12);
				let t73 = words8(x4_16);
				let t74 = words8(x4_20);
				let t75 = words8(x4_24);
				let t76 = words8(x4_25);
				let t77 = words8(x4_28);
				for j in 0..32 { (t68[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t69[j]); (t68[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t70[j]); (t68[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t71[j]); (t68[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t72[j]); (t68[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t73[j]); (t68[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t74[j]); (t68[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t75[j] != 0)); (t68[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t76[j] != 0)); (t68[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t68[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t77[j]); }
				let t78 = words8(t59);
				for j in 0..32 { if t78[j] != 0 { res[j] = (((t68.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = bic_r(live, t59);
			}
			if any(&live) {
				let t79 = splat(2u32);
				let t80 = sub_r(x3_w, t79);
				let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t80[r], vdupq_n_s32(-1)));
				x7 = t81;
				let t82 = b32_ai168l_p(l, lid0, live, x0b, x0i, x7);
				let t83: [uint32x4_t; 8] = lo(t82);
				x8 = t83;
				let t84 = sub_r(x3_w, t79);
				let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t84[r], vdupq_n_u32(1u32)));
				let t86 = splat(4u32);
				let t87 = mul_r(t86, t85);
				let t88 = add_r(x8, t87);
				let t89 = ix_on(live, t88);
				let t90 = ld_u32(x1 as *const u8, t89, 1);
				x9 = t90;
				let t91 = sub_r(x3_w, t79);
				let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t91[r], vdupq_n_u32(1u32)));
				let t93 = ceq_r(t92, t57);
				x10 = t93;
				let mut t94 = [Z; 8];
				let t95 = and_r(live, x10);
				let t96 = bic_r(live, x10);
				{
					t94 = bsl_r(t95, t86, t94);
				}
				{
					t94 = bsl_r(t96, t35, t94);
				}
				let t97 = add_r(x8, t94);
				x4_28 = t97;
				let mut t98 = [Z; 8];
				let t99 = and_r(live, x10);
				let t100 = bic_r(live, x10);
				{
					let t101 = ceq_r(x9, t3);
					let t102: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t101[r]));
					t98 = bsl_r(t99, t102, t98);
				}
				{
					let t103 = ceq_r(x9, t3);
					let t104 = splat(4294967294u32);
					let t105 = ceq_r(x9, t104);
					let t106 = orr_r(t103, t105);
					let t107: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t106[r]));
					t98 = bsl_r(t100, t107, t98);
				}
				let t108 = tst_r(t98, t98);
				x4_24 = t108;
				let t109 = mvn_r(x4_24);
				let t110 = and_r(live, t109);
				if any(&t110) {
					let t111 = b31_sss_p(l, lid0, t110, x1, 0u32, 0u32);
					let t112 = splat((t111.as_ptr() as *const u32).read_unaligned());
					x4_0 = bsl_r(t110, t112, x4_0);
					let t113 = splat((t111.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
					x4_4 = bsl_r(t110, t113, x4_4);
					let t114 = splat((t111.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
					x4_8 = bsl_r(t110, t114, x4_8);
					let t115 = splat((t111.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
					x4_12 = bsl_r(t110, t115, x4_12);
					let t116 = splat((t111.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
					x4_16 = bsl_r(t110, t116, x4_16);
					let t117 = splat((t111.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
					x4_20 = bsl_r(t110, t117, x4_20);
					let mut t118 = [[0u8; 32]; 32];
					let t119 = words8(x4_0);
					let t120 = words8(x4_4);
					let t121 = words8(x4_8);
					let t122 = words8(x4_12);
					let t123 = words8(x4_16);
					let t124 = words8(x4_20);
					let t125 = words8(x4_24);
					let t126 = words8(x4_25);
					let t127 = words8(x4_28);
					for j in 0..32 { (t118[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t119[j]); (t118[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t120[j]); (t118[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t121[j]); (t118[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t122[j]); (t118[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t123[j]); (t118[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t124[j]); (t118[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t125[j] != 0)); (t118[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t126[j] != 0)); (t118[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t118[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t127[j]); }
					let t128 = words8(t110);
					for j in 0..32 { if t128[j] != 0 { res[j] = (((t118.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = bic_r(live, t110);
				}
				if any(&live) {
					let t129 = b33_ai168l_p(l, lid0, live, x0b, x0i, x7);
					let t130 = words8(live);
					for j in 0..32 { if t130[j] != 0 { core::ptr::copy(((t129.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t131 = [Z; 8];
					let t132 = and_r(live, x10);
					let t133 = bic_r(live, x10);
					if any(&t132) {
						let t134 = iota(0u32);
						let t135 = ix_on(t132, t134);
						let t136 = ld_u8(((x11.as_mut_ptr() as *const u8)).wrapping_add((50u64) as usize) as *const u8, t135, 56);
						t131 = bsl_r(t132, t136, t131);
					}
					if any(&t133) {
						let t137 = iota(0u32);
						let t138 = ix_on(t133, t137);
						let t139 = ld_u8(((x11.as_mut_ptr() as *const u8)).wrapping_add((48u64) as usize) as *const u8, t138, 56);
						t131 = bsl_r(t133, t139, t131);
					}
					let t140 = tst_r(t131, t131);
					x4_24 = t140;
					let t141 = ceq_r(x9, t3);
					let t142 = orr_r(x10, t141);
					x4_25 = t142;
					let mut t143 = [Z; 16];
					let t144 = and_r(live, x10);
					let t145 = bic_r(live, x10);
					{
						let t146 = iota(0u32);
						let t147: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t146[r], vdupq_n_u32(56)));
						let t148: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t146[r], vdupq_n_u32(56)));
						let t149 = cat_w(lo(t147), lo(t148));
						let t150: u64 = ((((x11.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64);
						let t151 = splat((t150) as u32);
						let t152 = splat(((t150) >> 32) as u32);
						let t153 = add_r(t151, lo(t149));
						let t154 = clt_r(t153, t151);
						let t155 = adc_r(t152, hi(t149), t154);
						let t156 = cat_w(lo(t153), t155);
						let t157 = cat_w(lo(t156), hi(t156));
						t143 = bsl_w(t144, t157, t143);
					}
					{
						let t158 = iota(0u32);
						let t159: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t158[r], vdupq_n_u32(56)));
						let t160: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t158[r], vdupq_n_u32(56)));
						let t161 = cat_w(lo(t159), lo(t160));
						let t162: u64 = (((x11.as_mut_ptr() as *const u8)) as usize as u64);
						let t163 = splat((t162) as u32);
						let t164 = splat(((t162) >> 32) as u32);
						let t165 = add_r(t163, lo(t161));
						let t166 = clt_r(t165, t163);
						let t167 = adc_r(t164, hi(t161), t166);
						let t168 = cat_w(lo(t165), t167);
						let t169 = cat_w(lo(t168), hi(t168));
						t143 = bsl_w(t145, t169, t143);
					}
					let t170: [uint32x4_t; 8] = lo(t143);
					let t171: [uint32x4_t; 8] = hi(t143);
					let t172 = addrs(t170, t171, live);
					let mut t173 = [Z; 8];
					t173 = ldj_u32(|j| (t172[j] as *const u8) as *const u8);
					x4_0 = t173;
					let t174: u64 = 4u64;
					let t175 = splat((t174) as u32);
					let t176 = add_r(lo(t143), t175);
					let t177 = clt_r(t176, lo(t143));
					let t178: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t143[(r + 8)], Z, t177[r]));
					let t179 = cat_w(lo(t176), t178);
					let t180: [uint32x4_t; 8] = lo(t179);
					let t181: [uint32x4_t; 8] = hi(t179);
					let t182 = addrs(t180, t181, live);
					let mut t183 = [Z; 8];
					t183 = ldj_u32(|j| (t182[j] as *const u8) as *const u8);
					x4_4 = t183;
					let t184: u64 = 8u64;
					let t185 = splat((t184) as u32);
					let t186 = add_r(lo(t143), t185);
					let t187 = clt_r(t186, lo(t143));
					let t188: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t143[(r + 8)], Z, t187[r]));
					let t189 = cat_w(lo(t186), t188);
					let t190: [uint32x4_t; 8] = lo(t189);
					let t191: [uint32x4_t; 8] = hi(t189);
					let t192 = addrs(t190, t191, live);
					let mut t193 = [Z; 8];
					t193 = ldj_u32(|j| (t192[j] as *const u8) as *const u8);
					x4_8 = t193;
					let t194: u64 = 12u64;
					let t195 = splat((t194) as u32);
					let t196 = add_r(lo(t143), t195);
					let t197 = clt_r(t196, lo(t143));
					let t198: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t143[(r + 8)], Z, t197[r]));
					let t199 = cat_w(lo(t196), t198);
					let t200: [uint32x4_t; 8] = lo(t199);
					let t201: [uint32x4_t; 8] = hi(t199);
					let t202 = addrs(t200, t201, live);
					let mut t203 = [Z; 8];
					t203 = ldj_u32(|j| (t202[j] as *const u8) as *const u8);
					x4_12 = t203;
					let t204: u64 = 16u64;
					let t205 = splat((t204) as u32);
					let t206 = add_r(lo(t143), t205);
					let t207 = clt_r(t206, lo(t143));
					let t208: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t143[(r + 8)], Z, t207[r]));
					let t209 = cat_w(lo(t206), t208);
					let t210: [uint32x4_t; 8] = lo(t209);
					let t211: [uint32x4_t; 8] = hi(t209);
					let t212 = addrs(t210, t211, live);
					let mut t213 = [Z; 8];
					t213 = ldj_u32(|j| (t212[j] as *const u8) as *const u8);
					x4_16 = t213;
					let t214: u64 = 20u64;
					let t215 = splat((t214) as u32);
					let t216 = add_r(lo(t143), t215);
					let t217 = clt_r(t216, lo(t143));
					let t218: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t143[(r + 8)], Z, t217[r]));
					let t219 = cat_w(lo(t216), t218);
					let t220: [uint32x4_t; 8] = lo(t219);
					let t221: [uint32x4_t; 8] = hi(t219);
					let t222 = addrs(t220, t221, live);
					let mut t223 = [Z; 8];
					t223 = ldj_u32(|j| (t222[j] as *const u8) as *const u8);
					x4_20 = t223;
					let mut t224 = [[0u8; 32]; 32];
					let t225 = words8(x4_0);
					let t226 = words8(x4_4);
					let t227 = words8(x4_8);
					let t228 = words8(x4_12);
					let t229 = words8(x4_16);
					let t230 = words8(x4_20);
					let t231 = words8(x4_24);
					let t232 = words8(x4_25);
					let t233 = words8(x4_28);
					for j in 0..32 { (t224[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t225[j]); (t224[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t226[j]); (t224[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t227[j]); (t224[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t228[j]); (t224[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t229[j]); (t224[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t230[j]); (t224[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t231[j] != 0)); (t224[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t232[j] != 0)); (t224[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t224[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t233[j]); }
					let t234 = words8(live);
					for j in 0..32 { if t234[j] != 0 { res[j] = (((t224.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = bic_r(live, live);
				}
			}
		}
	}
	res
}

/// `atom_hash`.
#[inline(always)]
unsafe fn b14_s_f(l: &Launch, lid0: u32, x0: *const u8) -> [uint32x4_t; 16] {
    let a0: u32 = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	let mut x1 = [Z; 16];
	let mut x2 = [Z; 16];
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = splat64(2611923443488327891u64);
	x1 = t0;
	let t1 = splat64(0u64);
	x2 = t1;
	let t2 = splat(a0);
	x3 = t2;
	let t3 = [Z; 8];
	x6 = t3;
	let mut t4 = live;
	loop {
		// Lanes part: each its own rounds.
		let t5 = b21_sp7p7_p(l, lid0, t4, x0, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = and_r(t6, t8);
		t4 = and_r(t4, t9);
		if !(any(&t4)) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			// Lanes part: each its own rounds.
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = and_r(t10, t12);
			if !(any(&t10)) { break; }
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x7)) & 31) as i32))));
			let t14 = splat(255u32);
			let t15 = and_r(t13, t14);
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t17 = splat(8u32);
			let t18 = mul_r(t17, t16);
			let t19: [uint32x4_t; 8] = lo(t18);
			let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t19[r], vdupq_n_u32(63)));
			let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t15[r], vreinterpretq_s32_u32(t20[r])));
			let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t15[r], vsubq_s32(vreinterpretq_s32_u32(t20[r]), vdupq_n_s32(32))));
			let t23 = cat_w(t21, t22);
			let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x2[r], t23[r]));
			let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x2[(r + 8)], t23[(r + 8)]));
			let t26 = cat_w(t24, t25);
			x2 = bsl_w(t10, t26, x2);
			let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t28 = splat(7u32);
			let t29 = ceq_r(t27, t28);
			let t30 = and_r(t10, t29);
			{
				let t31 = b29_ll_p(l, lid0, t30, x1, x2);
				x1 = bsl_w(t30, t31, x1);
				x2 = bsl_w(t30, t1, x2);
			}
			let t32 = and_r(t10, live);
			let t33 = x7;
			x7 = (x7).wrapping_add(1u32);
			let t34 = x6;
			x6 = sub_r(x6, t32);
		}
	}
	let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
	let t36 = cne_r(t35, t3);
	{
		let t37 = b29_ll_p(l, lid0, t36, x1, x2);
		x1 = bsl_w(t36, t37, x1);
	}
	let t38 = b34_lal1_f(l, lid0, x1, core::ptr::null::<u8>(), x6);
	res = t38;
	return res;
}

/// `atom_hash`.
#[inline(always)]
unsafe fn b14_ai32_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
	let mut x1 = [Z; 16];
	let mut x2 = [Z; 16];
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(2611923443488327891u64);
	x1 = t0;
	let t1 = splat64(0u64);
	x2 = t1;
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 32);
	x3 = t4;
	let t5 = [Z; 8];
	x6 = t5;
	let mut t6 = live;
	loop {
		// Lanes part: each its own rounds.
		let t7 = b21_ai32p7p7_p(l, lid0, t6, x0b, x0i, &mut x3, &mut x4);
		x5 = t7;
		let t8 = cne_r(t7, t5);
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x5, t9);
		let t11 = and_r(t8, t10);
		t6 = and_r(t6, t11);
		if !(any(&t6)) { break; }
		x7 = 0u32;
		let mut t12 = t6;
		loop {
			// Lanes part: each its own rounds.
			let t13 = splat(x7);
			let t14 = clt_r(t13, x5);
			t12 = and_r(t12, t14);
			if !(any(&t12)) { break; }
			let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x7)) & 31) as i32))));
			let t16 = splat(255u32);
			let t17 = and_r(t15, t16);
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t19 = splat(8u32);
			let t20 = mul_r(t19, t18);
			let t21: [uint32x4_t; 8] = lo(t20);
			let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t21[r], vdupq_n_u32(63)));
			let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t17[r], vreinterpretq_s32_u32(t22[r])));
			let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t17[r], vsubq_s32(vreinterpretq_s32_u32(t22[r]), vdupq_n_s32(32))));
			let t25 = cat_w(t23, t24);
			let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x2[r], t25[r]));
			let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x2[(r + 8)], t25[(r + 8)]));
			let t28 = cat_w(t26, t27);
			x2 = bsl_w(t12, t28, x2);
			let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t30 = splat(7u32);
			let t31 = ceq_r(t29, t30);
			let t32 = and_r(t12, t31);
			{
				let t33 = b29_ll_p(l, lid0, t32, x1, x2);
				x1 = bsl_w(t32, t33, x1);
				x2 = bsl_w(t32, t1, x2);
			}
			let t34 = and_r(t12, live);
			let t35 = x7;
			x7 = (x7).wrapping_add(1u32);
			let t36 = x6;
			x6 = sub_r(x6, t34);
		}
	}
	let t37: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
	let t38 = cne_r(t37, t5);
	let t39 = and_r(live, t38);
	{
		let t40 = b29_ll_p(l, lid0, t39, x1, x2);
		x1 = bsl_w(t39, t40, x1);
	}
	let t41 = b34_lal1_p(l, lid0, live, x1, core::ptr::null::<u8>(), x6);
	res = t41;
	return res;
}

/// `atoms_find`.
#[inline(always)]
unsafe fn b15_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u64) -> [uint32x4_t; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = b12_ss_f(l, lid0, x0, 0u32);
	x3 = t0;
	let t1 = b12_ss_f(l, lid0, x0, 32u32);
	x4 = (x3).wrapping_add(t1);
	let t2 = b12_ss_f(l, lid0, x0, 48u32);
	x5 = t2;
	let t3 = b20_sss_f(l, lid0, x0, 80u32, 8u32);
	x6 = t3;
	x7 = ((x2) & (18446744069414584320u64));
	x8 = ((x2) & (x5));
	let mut t4 = live;
	loop {
		// Lanes part: each its own rounds.
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = and_r(t4, t5);
		if !(any(&t4)) { break; }
		x9 = (a0.wrapping_add((x6).wrapping_add((8u64).wrapping_mul(x8)) as usize) as *const u64).read_unaligned();
		if ((x9) == (0u64)) {
			let t6 = splat(4294967295u32);
			res = bsl_r(t4, t6, res);
			live = bic_r(live, t4);
		}
		let t7 = and_r(t4, live);
		if any(&t7) {
			x10 = (((x9) as u32)).wrapping_sub(1u32);
			let mut t8: bool = ((((x9) & (18446744069414584320u64))) == (x7));
			if t8 {
				t8 = ((((x10) as u64)) >= (x3));
			}
			let mut t9: bool = t8;
			if t9 {
				t9 = ((((x10) as u64)) < (x4));
			}
			let mut t10 = splat(if t9 { u32::MAX } else { 0 });
			if (t9) {
				let t11 = b35_sss_p(l, lid0, t7, x0, (((x10) as u64)).wrapping_sub(x3), x1);
				t10 = t11;
			}
			let t12 = and_r(t7, t10);
			{
				let t13 = splat(x10);
				res = bsl_r(t12, t13, res);
				live = bic_r(live, t12);
			}
		}
		let t14 = and_r(t4, live);
		x8 = (((x8).wrapping_add(1u64)) & (x5));
		t4 = and_r(t4, live);
	}
	res
}

/// `atoms_find`.
#[inline(always)]
unsafe fn b15_sai32l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x7 = [Z; 16];
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 16];
	let mut x10 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b12_ss_p(l, lid0, live, x0, 0u32);
	x3 = t0;
	let t1 = b12_ss_p(l, lid0, live, x0, 32u32);
	x4 = (x3).wrapping_add(t1);
	let t2 = b12_ss_p(l, lid0, live, x0, 48u32);
	x5 = t2;
	let t3 = b20_sss_p(l, lid0, live, x0, 80u32, 8u32);
	x6 = t3;
	let t4: u64 = 18446744069414584320u64;
	let t5 = splat((t4) as u32);
	let t6 = splat(((t4) >> 32) as u32);
	let t7 = and_r(lo(x2), t5);
	let t8 = and_r(hi(x2), t6);
	let t9 = cat_w(t7, t8);
	x7 = t9;
	let t10: u64 = x5;
	let t11 = splat((t10) as u32);
	let t12 = splat(((t10) >> 32) as u32);
	let t13 = and_r(lo(x2), t11);
	let t14 = and_r(hi(x2), t12);
	let t15 = cat_w(t13, t14);
	x8 = t15;
	let mut t16 = live;
	loop {
		// Lanes part: each its own rounds.
		let t17 = splat(if true { u32::MAX } else { 0 });
		t16 = and_r(t16, t17);
		if !(any(&t16)) { break; }
		let t18: u64 = 8u64;
		let t19 = splat((t18) as u32);
		let t20 = mulhi_r(t19, lo(x8));
		let t21 = mul_r(t19, lo(x8));
		let t22 = mla_r(t20, t19, hi(x8));
		let t23 = cat_w(t21, t22);
		let t24: u64 = x6;
		let t25 = splat((t24) as u32);
		let t26 = splat(((t24) >> 32) as u32);
		let t27 = add_r(t25, lo(t23));
		let t28 = clt_r(t27, t25);
		let t29 = adc_r(t26, hi(t23), t28);
		let t30 = cat_w(lo(t27), t29);
		let t31 = cat_w(t16, t16);
		let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t30[r], t31[r]));
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t30[(r + 8)], t31[(r + 8)]));
		let t34 = cat_w(t32, t33);
		let t35: u64 = ((a0) as usize as u64);
		let t36 = splat((t35) as u32);
		let t37 = splat(((t35) >> 32) as u32);
		let t38 = add_r(t36, lo(t34));
		let t39 = clt_r(t38, t36);
		let t40 = adc_r(t37, hi(t34), t39);
		let t41 = cat_w(lo(t38), t40);
		let t42: [uint32x4_t; 8] = lo(t41);
		let t43: [uint32x4_t; 8] = hi(t41);
		let t44 = addrs(t42, t43, t16);
		let mut t45 = [Z; 16];
		t45 = ldj_u64(|j| (t44[j] as *const u8) as *const u8);
		x9 = t45;
		let t46: u64 = 0u64;
		let t47 = splat((t46) as u32);
		let t48: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x9[r], x9[(r + 8)], t47[r], Z));
		let t49 = and_r(t16, t48);
		{
			let t50 = splat(4294967295u32);
			res = bsl_r(t49, t50, res);
			live = bic_r(live, t49);
		}
		let t51 = and_r(t16, live);
		if any(&t51) {
			let t52: [uint32x4_t; 8] = lo(x9);
			let t53 = splat(1u32);
			let t54 = sub_r(t52, t53);
			x10 = t54;
			let t55: u64 = 18446744069414584320u64;
			let t56 = splat((t55) as u32);
			let t57 = splat(((t55) >> 32) as u32);
			let t58 = and_r(lo(x9), t56);
			let t59 = and_r(hi(x9), t57);
			let t60 = cat_w(t58, t59);
			let t61: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t60[r], t60[(r + 8)], x7[r], x7[(r + 8)]));
			let t62: u64 = x3;
			let t63 = splat((t62) as u32);
			let t64 = splat(((t62) >> 32) as u32);
			let t65: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x10[r], Z, t63[r], t64[r]));
			let t66 = mvn_r(t65);
			let t67 = and_r(t61, t66);
			let t68: u64 = x4;
			let t69 = splat((t68) as u32);
			let t70 = splat(((t68) >> 32) as u32);
			let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x10[r], Z, t69[r], t70[r]));
			let t72 = and_r(t67, t71);
			let t73 = and_r(t51, t72);
			let mut t74: [uint32x4_t; 8] = t72;
			if any(&t73) {
				let t75: u64 = x3;
				let t76 = splat((t75) as u32);
				let t77 = splat(((t75) >> 32) as u32);
				let t78 = clt_r(x10, t76);
				let t79 = sub_r(x10, t76);
				let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, t77[r], t78[r]));
				let t81 = cat_w(t79, t80);
				let t82 = b35_slai32_p(l, lid0, t73, x0, t81, x1b, x1i);
				t74 = bsl_r(t73, t82, t74);
			}
			let t83 = and_r(t51, t74);
			{
				res = bsl_r(t83, x10, res);
				live = bic_r(live, t83);
			}
		}
		let t84 = and_r(t16, live);
		let t85: u64 = 1u64;
		let t86 = splat((t85) as u32);
		let t87 = add_r(lo(x8), t86);
		let t88 = clt_r(t87, lo(x8));
		let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x8[(r + 8)], Z, t88[r]));
		let t90 = cat_w(lo(t87), t89);
		let t91: u64 = x5;
		let t92 = splat((t91) as u32);
		let t93 = splat(((t91) >> 32) as u32);
		let t94 = and_r(lo(t90), t92);
		let t95 = and_r(hi(t90), t93);
		let t96 = cat_w(t94, t95);
		x8 = t96;
		t16 = and_r(t16, live);
	}
	res
}

/// `text_same`.
#[inline(always)]
unsafe fn b16_ai32ai32_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b36_ai32_p(l, lid0, live, x0b, x0i);
	let t1 = b36_ai32_p(l, lid0, live, x1b, x1i);
	let mut t2 = live;
	loop {
		// Lanes part: each its own rounds.
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = and_r(t2, t3);
		if !(any(&t2)) { break; }
		let t4 = b37_ai40_p(l, lid0, t2, (t0.as_ptr() as *const u8), 0u32);
		x4 = t4;
		let t5 = b37_ai40_p(l, lid0, t2, (t1.as_ptr() as *const u8), 0u32);
		x5 = t5;
		let t6 = cne_r(x4, x5);
		let t7 = and_r(t2, t6);
		{
			let t8 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t7, t8, res);
			live = bic_r(live, t7);
		}
		let t9 = and_r(t2, live);
		if any(&t9) {
			let t10 = splat(((0i32) as u32));
			let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t10[r])));
			let t12 = and_r(t9, t11);
			{
				let t13 = splat(((-1i32) as u32));
				let t14 = ceq_r(x4, t13);
				res = bsl_r(t12, t14, res);
				live = bic_r(live, t12);
			}
		}
		let t15 = and_r(t2, live);
		t2 = and_r(t2, live);
	}
	res
}

/// `scan_item`.
#[inline]
unsafe fn b17_ai168sls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: *const u8, x2: [uint32x4_t; 8], mut x3: u32) -> [[u8; 32]; 32] {
	let mut x11 = [[0u8; 56]; 32];
	let t0 = splat(x3);
	let mut x3_w: [uint32x4_t; 8] = t0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 8];
	let mut x4_0 = [Z; 8];
	let mut x4_4 = [Z; 8];
	let mut x4_8 = [Z; 8];
	let mut x4_12 = [Z; 8];
	let mut x4_16 = [Z; 8];
	let mut x4_20 = [Z; 8];
	let mut x4_24 = [Z; 8];
	let mut x4_25 = [Z; 8];
	let mut x4_26: u16 = 0;
	let mut x4_28 = [Z; 8];
	let mut live = k;
	let mut res: [[u8; 32]; 32] = [[0u8; 32]; 32];
	if !any(&live) { return res; }
	let t1 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
	x4_24 = t1;
	let t2 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
	x4_25 = t2;
	let t3 = splat(4294967295u32);
	x4_28 = t3;
	let t4 = clt_r(x3_w, x2);
	let t5 = and_r(live, t4);
	if any(&t5) {
		let t6 = iota(x0i);
		let t7 = ix_on(t5, t6);
		let t8 = ld_u64((x0b).wrapping_add((24u64) as usize) as *const u8, t7, 168);
		let t9 = b8_ll_p(l, lid0, t5, t8, x3_w);
		let t10 = iota(0u32);
		let t11 = ix_on(t5, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8) as *const u8, t11, 24);
		x4_0 = bsl_r(t5, t12, x4_0);
		let t13 = ix_on(t5, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(4) as *const u8, t13, 24);
		x4_4 = bsl_r(t5, t14, x4_4);
		let t15 = ix_on(t5, t10);
		let t16 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(8) as *const u8, t15, 24);
		x4_8 = bsl_r(t5, t16, x4_8);
		let t17 = ix_on(t5, t10);
		let t18 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(12) as *const u8, t17, 24);
		x4_12 = bsl_r(t5, t18, x4_12);
		let t19 = ix_on(t5, t10);
		let t20 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 24);
		x4_16 = bsl_r(t5, t20, x4_16);
		let t21 = ix_on(t5, t10);
		let t22 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(20) as *const u8, t21, 24);
		x4_20 = bsl_r(t5, t22, x4_20);
		let mut t23 = [[0u8; 32]; 32];
		let t24 = words8(x4_0);
		let t25 = words8(x4_4);
		let t26 = words8(x4_8);
		let t27 = words8(x4_12);
		let t28 = words8(x4_16);
		let t29 = words8(x4_20);
		let t30 = words8(x4_24);
		let t31 = words8(x4_25);
		let t32 = words8(x4_28);
		for j in 0..32 { (t23[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t24[j]); (t23[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t25[j]); (t23[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t26[j]); (t23[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t27[j]); (t23[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t28[j]); (t23[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t29[j]); (t23[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t30[j] != 0)); (t23[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t31[j] != 0)); (t23[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t23[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t32[j]); }
		let t33 = words8(t5);
		for j in 0..32 { if t33[j] != 0 { res[j] = (((t23.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = bic_r(live, t5);
	}
	if any(&live) {
		let t34 = sub_r(x3_w, x2);
		x3_w = t34;
		x5 = (x1.wrapping_add(344u64 as usize) as *const u32).read_unaligned();
		x6 = (x1.wrapping_add(348u64 as usize) as *const u32).read_unaligned();
		let t35 = [Z; 8];
		let t36 = ceq_r(x3_w, t35);
		let t37 = and_r(live, t36);
		if any(&t37) {
			let t38 = b31_sss_p(l, lid0, t37, x1, 488u32, (488u32).wrapping_add(x5));
			let t39 = splat((t38.as_ptr() as *const u32).read_unaligned());
			x4_0 = bsl_r(t37, t39, x4_0);
			let t40 = splat((t38.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
			x4_4 = bsl_r(t37, t40, x4_4);
			let t41 = splat((t38.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
			x4_8 = bsl_r(t37, t41, x4_8);
			let t42 = splat((t38.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
			x4_12 = bsl_r(t37, t42, x4_12);
			let t43 = splat((t38.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
			x4_16 = bsl_r(t37, t43, x4_16);
			let t44 = splat((t38.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
			x4_20 = bsl_r(t37, t44, x4_20);
			let t45 = splat(336u32);
			x4_28 = bsl_r(t37, t45, x4_28);
			let mut t46 = [[0u8; 32]; 32];
			let t47 = words8(x4_0);
			let t48 = words8(x4_4);
			let t49 = words8(x4_8);
			let t50 = words8(x4_12);
			let t51 = words8(x4_16);
			let t52 = words8(x4_20);
			let t53 = words8(x4_24);
			let t54 = words8(x4_25);
			let t55 = words8(x4_28);
			for j in 0..32 { (t46[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t47[j]); (t46[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t48[j]); (t46[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t49[j]); (t46[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t50[j]); (t46[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t51[j]); (t46[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t52[j]); (t46[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t53[j] != 0)); (t46[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t54[j] != 0)); (t46[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t46[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t55[j]); }
			let t56 = words8(t37);
			for j in 0..32 { if t56[j] != 0 { res[j] = (((t46.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = bic_r(live, t37);
		}
		if any(&live) {
			let t57 = splat(1u32);
			let t58 = ceq_r(x3_w, t57);
			let t59 = and_r(live, t58);
			if any(&t59) {
				let t60 = b31_sss_p(l, lid0, t59, x1, (488u32).wrapping_add(x5), ((488u32).wrapping_add(x5)).wrapping_add(x6));
				let t61 = splat((t60.as_ptr() as *const u32).read_unaligned());
				x4_0 = bsl_r(t59, t61, x4_0);
				let t62 = splat((t60.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
				x4_4 = bsl_r(t59, t62, x4_4);
				let t63 = splat((t60.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
				x4_8 = bsl_r(t59, t63, x4_8);
				let t64 = splat((t60.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
				x4_12 = bsl_r(t59, t64, x4_12);
				let t65 = splat((t60.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
				x4_16 = bsl_r(t59, t65, x4_16);
				let t66 = splat((t60.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
				x4_20 = bsl_r(t59, t66, x4_20);
				let t67 = splat(340u32);
				x4_28 = bsl_r(t59, t67, x4_28);
				let mut t68 = [[0u8; 32]; 32];
				let t69 = words8(x4_0);
				let t70 = words8(x4_4);
				let t71 = words8(x4_8);
				let t72 = words8(x4_12);
				let t73 = words8(x4_16);
				let t74 = words8(x4_20);
				let t75 = words8(x4_24);
				let t76 = words8(x4_25);
				let t77 = words8(x4_28);
				for j in 0..32 { (t68[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t69[j]); (t68[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t70[j]); (t68[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t71[j]); (t68[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t72[j]); (t68[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t73[j]); (t68[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t74[j]); (t68[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t75[j] != 0)); (t68[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t76[j] != 0)); (t68[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t68[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t77[j]); }
				let t78 = words8(t59);
				for j in 0..32 { if t78[j] != 0 { res[j] = (((t68.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = bic_r(live, t59);
			}
			if any(&live) {
				let t79 = splat(2u32);
				let t80 = sub_r(x3_w, t79);
				let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t80[r], vdupq_n_s32(-1)));
				x7 = t81;
				let t82 = b32_ai168l_p(l, lid0, live, x0b, x0i, x7);
				let t83: [uint32x4_t; 8] = lo(t82);
				x8 = t83;
				let t84 = sub_r(x3_w, t79);
				let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t84[r], vdupq_n_u32(1u32)));
				let t86 = splat(4u32);
				let t87 = mul_r(t86, t85);
				let t88 = add_r(x8, t87);
				let t89 = ix_on(live, t88);
				let t90 = ld_u32(x1 as *const u8, t89, 1);
				x9 = t90;
				let t91 = sub_r(x3_w, t79);
				let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t91[r], vdupq_n_u32(1u32)));
				let t93 = ceq_r(t92, t57);
				x10 = t93;
				let mut t94 = [Z; 8];
				let t95 = and_r(live, x10);
				let t96 = bic_r(live, x10);
				{
					t94 = bsl_r(t95, t86, t94);
				}
				{
					t94 = bsl_r(t96, t35, t94);
				}
				let t97 = add_r(x8, t94);
				x4_28 = t97;
				let mut t98 = [Z; 8];
				let t99 = and_r(live, x10);
				let t100 = bic_r(live, x10);
				{
					let t101 = ceq_r(x9, t3);
					let t102: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t101[r]));
					t98 = bsl_r(t99, t102, t98);
				}
				{
					let t103 = ceq_r(x9, t3);
					let t104 = splat(4294967294u32);
					let t105 = ceq_r(x9, t104);
					let t106 = orr_r(t103, t105);
					let t107: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t106[r]));
					t98 = bsl_r(t100, t107, t98);
				}
				let t108 = tst_r(t98, t98);
				x4_24 = t108;
				let t109 = mvn_r(x4_24);
				let t110 = and_r(live, t109);
				if any(&t110) {
					let t111 = b31_sss_p(l, lid0, t110, x1, 0u32, 0u32);
					let t112 = splat((t111.as_ptr() as *const u32).read_unaligned());
					x4_0 = bsl_r(t110, t112, x4_0);
					let t113 = splat((t111.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
					x4_4 = bsl_r(t110, t113, x4_4);
					let t114 = splat((t111.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
					x4_8 = bsl_r(t110, t114, x4_8);
					let t115 = splat((t111.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
					x4_12 = bsl_r(t110, t115, x4_12);
					let t116 = splat((t111.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
					x4_16 = bsl_r(t110, t116, x4_16);
					let t117 = splat((t111.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
					x4_20 = bsl_r(t110, t117, x4_20);
					let mut t118 = [[0u8; 32]; 32];
					let t119 = words8(x4_0);
					let t120 = words8(x4_4);
					let t121 = words8(x4_8);
					let t122 = words8(x4_12);
					let t123 = words8(x4_16);
					let t124 = words8(x4_20);
					let t125 = words8(x4_24);
					let t126 = words8(x4_25);
					let t127 = words8(x4_28);
					for j in 0..32 { (t118[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t119[j]); (t118[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t120[j]); (t118[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t121[j]); (t118[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t122[j]); (t118[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t123[j]); (t118[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t124[j]); (t118[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t125[j] != 0)); (t118[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t126[j] != 0)); (t118[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t118[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t127[j]); }
					let t128 = words8(t110);
					for j in 0..32 { if t128[j] != 0 { res[j] = (((t118.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = bic_r(live, t110);
				}
				if any(&live) {
					let t129 = b33_ai168l_p(l, lid0, live, x0b, x0i, x7);
					let t130 = words8(live);
					for j in 0..32 { if t130[j] != 0 { core::ptr::copy(((t129.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t131 = [Z; 8];
					let t132 = and_r(live, x10);
					let t133 = bic_r(live, x10);
					if any(&t132) {
						let t134 = iota(0u32);
						let t135 = ix_on(t132, t134);
						let t136 = ld_u8(((x11.as_mut_ptr() as *const u8)).wrapping_add((50u64) as usize) as *const u8, t135, 56);
						t131 = bsl_r(t132, t136, t131);
					}
					if any(&t133) {
						let t137 = iota(0u32);
						let t138 = ix_on(t133, t137);
						let t139 = ld_u8(((x11.as_mut_ptr() as *const u8)).wrapping_add((48u64) as usize) as *const u8, t138, 56);
						t131 = bsl_r(t133, t139, t131);
					}
					let t140 = tst_r(t131, t131);
					x4_24 = t140;
					let t141 = ceq_r(x9, t3);
					let t142 = orr_r(x10, t141);
					x4_25 = t142;
					let mut t143 = [Z; 16];
					let t144 = and_r(live, x10);
					let t145 = bic_r(live, x10);
					{
						let t146 = iota(0u32);
						let t147: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t146[r], vdupq_n_u32(56)));
						let t148: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t146[r], vdupq_n_u32(56)));
						let t149 = cat_w(lo(t147), lo(t148));
						let t150: u64 = ((((x11.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64);
						let t151 = splat((t150) as u32);
						let t152 = splat(((t150) >> 32) as u32);
						let t153 = add_r(t151, lo(t149));
						let t154 = clt_r(t153, t151);
						let t155 = adc_r(t152, hi(t149), t154);
						let t156 = cat_w(lo(t153), t155);
						let t157 = cat_w(lo(t156), hi(t156));
						t143 = bsl_w(t144, t157, t143);
					}
					{
						let t158 = iota(0u32);
						let t159: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t158[r], vdupq_n_u32(56)));
						let t160: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t158[r], vdupq_n_u32(56)));
						let t161 = cat_w(lo(t159), lo(t160));
						let t162: u64 = (((x11.as_mut_ptr() as *const u8)) as usize as u64);
						let t163 = splat((t162) as u32);
						let t164 = splat(((t162) >> 32) as u32);
						let t165 = add_r(t163, lo(t161));
						let t166 = clt_r(t165, t163);
						let t167 = adc_r(t164, hi(t161), t166);
						let t168 = cat_w(lo(t165), t167);
						let t169 = cat_w(lo(t168), hi(t168));
						t143 = bsl_w(t145, t169, t143);
					}
					let t170: [uint32x4_t; 8] = lo(t143);
					let t171: [uint32x4_t; 8] = hi(t143);
					let t172 = addrs(t170, t171, live);
					let mut t173 = [Z; 8];
					t173 = ldj_u32(|j| (t172[j] as *const u8) as *const u8);
					x4_0 = t173;
					let t174: u64 = 4u64;
					let t175 = splat((t174) as u32);
					let t176 = add_r(lo(t143), t175);
					let t177 = clt_r(t176, lo(t143));
					let t178: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t143[(r + 8)], Z, t177[r]));
					let t179 = cat_w(lo(t176), t178);
					let t180: [uint32x4_t; 8] = lo(t179);
					let t181: [uint32x4_t; 8] = hi(t179);
					let t182 = addrs(t180, t181, live);
					let mut t183 = [Z; 8];
					t183 = ldj_u32(|j| (t182[j] as *const u8) as *const u8);
					x4_4 = t183;
					let t184: u64 = 8u64;
					let t185 = splat((t184) as u32);
					let t186 = add_r(lo(t143), t185);
					let t187 = clt_r(t186, lo(t143));
					let t188: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t143[(r + 8)], Z, t187[r]));
					let t189 = cat_w(lo(t186), t188);
					let t190: [uint32x4_t; 8] = lo(t189);
					let t191: [uint32x4_t; 8] = hi(t189);
					let t192 = addrs(t190, t191, live);
					let mut t193 = [Z; 8];
					t193 = ldj_u32(|j| (t192[j] as *const u8) as *const u8);
					x4_8 = t193;
					let t194: u64 = 12u64;
					let t195 = splat((t194) as u32);
					let t196 = add_r(lo(t143), t195);
					let t197 = clt_r(t196, lo(t143));
					let t198: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t143[(r + 8)], Z, t197[r]));
					let t199 = cat_w(lo(t196), t198);
					let t200: [uint32x4_t; 8] = lo(t199);
					let t201: [uint32x4_t; 8] = hi(t199);
					let t202 = addrs(t200, t201, live);
					let mut t203 = [Z; 8];
					t203 = ldj_u32(|j| (t202[j] as *const u8) as *const u8);
					x4_12 = t203;
					let t204: u64 = 16u64;
					let t205 = splat((t204) as u32);
					let t206 = add_r(lo(t143), t205);
					let t207 = clt_r(t206, lo(t143));
					let t208: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t143[(r + 8)], Z, t207[r]));
					let t209 = cat_w(lo(t206), t208);
					let t210: [uint32x4_t; 8] = lo(t209);
					let t211: [uint32x4_t; 8] = hi(t209);
					let t212 = addrs(t210, t211, live);
					let mut t213 = [Z; 8];
					t213 = ldj_u32(|j| (t212[j] as *const u8) as *const u8);
					x4_16 = t213;
					let t214: u64 = 20u64;
					let t215 = splat((t214) as u32);
					let t216 = add_r(lo(t143), t215);
					let t217 = clt_r(t216, lo(t143));
					let t218: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t143[(r + 8)], Z, t217[r]));
					let t219 = cat_w(lo(t216), t218);
					let t220: [uint32x4_t; 8] = lo(t219);
					let t221: [uint32x4_t; 8] = hi(t219);
					let t222 = addrs(t220, t221, live);
					let mut t223 = [Z; 8];
					t223 = ldj_u32(|j| (t222[j] as *const u8) as *const u8);
					x4_20 = t223;
					let mut t224 = [[0u8; 32]; 32];
					let t225 = words8(x4_0);
					let t226 = words8(x4_4);
					let t227 = words8(x4_8);
					let t228 = words8(x4_12);
					let t229 = words8(x4_16);
					let t230 = words8(x4_20);
					let t231 = words8(x4_24);
					let t232 = words8(x4_25);
					let t233 = words8(x4_28);
					for j in 0..32 { (t224[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t225[j]); (t224[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t226[j]); (t224[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t227[j]); (t224[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t228[j]); (t224[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t229[j]); (t224[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t230[j]); (t224[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t231[j] != 0)); (t224[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t232[j] != 0)); (t224[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t224[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t233[j]); }
					let t234 = words8(live);
					for j in 0..32 { if t234[j] != 0 { res[j] = (((t224.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = bic_r(live, live);
				}
			}
		}
	}
	res
}

/// `text_len`.
#[inline(always)]
unsafe fn b18_s_f(l: &Launch, lid0: u32, x0: *const u8) -> [uint32x4_t; 8] {
    let a0: u32 = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	let mut x1 = [Z; 8];
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = splat(a0);
	x1 = t0;
	let t1 = [Z; 8];
	x4 = t1;
	let mut t2 = live;
	loop {
		// Lanes part: each its own rounds.
		let t3 = b21_sp7p7_p(l, lid0, t2, x0, &mut x1, &mut x2);
		x3 = t3;
		let t4 = cne_r(t3, t1);
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x3, t5);
		let t7 = and_r(t4, t6);
		t2 = and_r(t2, t7);
		if !(any(&t2)) { break; }
		let t8 = add_r(x4, x3);
		x4 = bsl_r(t2, t8, x4);
	}
	res = x4;
	return res;
}

/// `text_len`.
#[inline(always)]
unsafe fn b18_ai32_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 32);
	x1 = t2;
	let t3 = [Z; 8];
	x4 = t3;
	let mut t4 = live;
	loop {
		// Lanes part: each its own rounds.
		let t5 = b21_ai32p7p7_p(l, lid0, t4, x0b, x0i, &mut x1, &mut x2);
		x3 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x3, t7);
		let t9 = and_r(t6, t8);
		t4 = and_r(t4, t9);
		if !(any(&t4)) { break; }
		let t10 = add_r(x4, x3);
		x4 = bsl_r(t4, t10, x4);
	}
	res = x4;
	return res;
}

/// `ukl_tg_exclusive_sum`.
#[inline(always)]
unsafe fn b19_lisr8_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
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
	let mut live = k;
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t0[r], vdupq_n_u32(31u32)));
	x4 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vdupq_n_s32(-5)));
	x5 = t2;
	x6 = (x2).checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		let t3 = [Z; 8];
		x8 = t3;
		let t4 = b38_llp7_p(l, lid0, live, x0, x4, &mut x8);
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
	let t9 = b39_ll_p(l, lid0, live, x0, x4);
	x10 = t9;
	let t10 = splat(31u32);
	let t11 = ceq_r(x4, t10);
	let t12 = and_r(live, t11);
	{
		let t13 = words8(x5);
		stj_u32(t12, x10, |j| (arg8 as *mut u32).add(t13[j] as usize) as *mut u8);
	}
	b3__p(l, lid0, live);
	if ((x6) <= (32u32)) {
		let t14 = splat(x6);
		let t15 = clt_r(x4, t14);
		let mut t16 = [Z; 8];
		let t17 = and_r(live, t15);
		let t18 = bic_r(live, t15);
		if any(&t17) {
			let t19 = ix_on(t17, x4);
			let t20 = arg8 as *const u32;
			let mut t21 = [Z; 8];
			let t22 = words8(t19);
			t21 = ldj_u32(|j| t20.add(t22[j] as usize) as *const u8);
			t16 = bsl_r(t17, t21, t16);
		}
		{
			let t23 = [Z; 8];
			t16 = bsl_r(t18, t23, t16);
		}
		x11 = t16;
		let t24 = b39_ll_p(l, lid0, live, x11, x4);
		x12 = t24;
		let t25 = sub_r(x12, x11);
		let t26 = b41_ll_p(l, lid0, live, t25, x5);
		let t27 = add_r(t26, x10);
		let t28 = sub_r(t27, x0);
		x7_0 = t28;
		let t29 = b42_ls_p(l, lid0, live, x12, 31u32);
		x7_4 = t29;
	} else {
		let t30 = [Z; 8];
		let t31 = ceq_r(t0, t30);
		let t32 = and_r(live, t31);
		{
			x13 = 0u32;
			x14 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x14) < (x6))) { break; }
				x15 = (arg8.wrapping_add((((x14) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				if any(&t32) { (arg8.wrapping_add((((x14) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
				x13 = (x13).wrapping_add(x15);
				let t33 = x14;
				x14 = (x14).wrapping_add(1u32);
			}
			if any(&t32) { (arg8.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
		}
		b3__p(l, lid0, live);
		let t34 = ix_on(live, x5);
		let t35 = arg8 as *const u32;
		let mut t36 = [Z; 8];
		let t37 = words8(t34);
		t36 = ldj_u32(|j| t35.add(t37[j] as usize) as *const u8);
		let t38 = add_r(t36, x10);
		let t39 = sub_r(t38, x0);
		x7_0 = t39;
		let t40 = splat((arg8.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x7_4 = t40;
	}
	b3__p(l, lid0, live);
	let mut t41 = [[0u8; 8]; 32];
	let t42 = words8(x7_0);
	let t43 = words8(x7_4);
	for j in 0..32 { (t41[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t42[j]); (t41[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t43[j]); }
	for j in 0..32 { { res[j] = (((t41.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `atoms_span`.
#[inline(always)]
unsafe fn b20_sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: u32) -> u64 {
    let a0: u64 = (x0.wrapping_add(8u64 as usize) as *const u64).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = (a0).wrapping_add(((x1) as u64));
	res = (((x3) & (!((((x2).wrapping_sub(1u32)) as u64))))).wrapping_add(((((((a1.wrapping_add(x3 as usize) as *const i32).read_unaligned()) as i64)).wrapping_mul(((x2) as i64))) as u64));
	return res;
}

/// `atoms_span`.
#[inline(always)]
unsafe fn b20_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u64 {
    let a0: u64 = (x0.wrapping_add(8u64 as usize) as *const u64).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x3 = (a0).wrapping_add(((x1) as u64));
	res = (((x3) & (!((((x2).wrapping_sub(1u32)) as u64))))).wrapping_add(((((((a1.wrapping_add(x3 as usize) as *const i32).read_unaligned()) as i64)).wrapping_mul(((x2) as i64))) as u64));
	return res;
}

/// `text_next`.
#[inline(always)]
unsafe fn b21_sp7p7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: u32 = (x0.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16u64 as usize) as *const bool).read_unaligned();
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t0);
	let t2 = and_r(live, t1);
	{
		let t3 = [Z; 8];
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t5 = splat(1u32);
		let t6 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t6, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t7 = ix_on(live, t4);
		let t8 = ld_u8(a1 as *const u8, t7, 1);
		x3 = t8;
		let t9 = splat(92u32);
		let t10 = cne_r(x3, t9);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if !(a2) { u32::MAX } else { 0 }), t10[r]));
		let t12 = and_r(live, t11);
		if any(&t12) {
			let t13 = splat(128u32);
			let t14 = clt_r(x3, t13);
			let mut t15 = [Z; 8];
			let t16 = and_r(t12, t14);
			let t17 = bic_r(t12, t14);
			{
				t15 = bsl_r(t16, t5, t15);
			}
			{
				let t18 = splat(224u32);
				let t19 = clt_r(x3, t18);
				let mut t20 = [Z; 8];
				let t21 = and_r(t17, t19);
				let t22 = bic_r(t17, t19);
				{
					let t23 = splat(2u32);
					t20 = bsl_r(t21, t23, t20);
				}
				{
					let t24 = splat(240u32);
					let t25 = clt_r(x3, t24);
					let mut t26 = [Z; 8];
					let t27 = and_r(t22, t25);
					let t28 = bic_r(t22, t25);
					{
						let t29 = splat(3u32);
						t26 = bsl_r(t27, t29, t26);
					}
					{
						let t30 = splat(4u32);
						t26 = bsl_r(t28, t30, t26);
					}
					t20 = bsl_r(t22, t26, t20);
				}
				t15 = bsl_r(t17, t20, t15);
			}
			x4 = t15;
			(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t12, x3, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			x5 = 1u32;
			let mut t31 = t12;
			loop {
				// Lanes part: each its own rounds.
				let t32 = splat(x5);
				let t33 = clt_r(t32, x4);
				let t34 = clt_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t0);
				let t35 = and_r(t33, t34);
				t31 = and_r(t31, t35);
				if !(any(&t31)) { break; }
				let t36 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t37 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t31, t37, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t38 = ix_on(t31, t36);
				let t39 = ld_u8(a1 as *const u8, t38, 1);
				let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32((((8u32).wrapping_mul(x5)) & 31) as i32)));
				let t41 = orr_r((*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0], t40);
				(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t31, t41, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t42 = and_r(t31, live);
				let t43 = x5;
				x5 = (x5).wrapping_add(1u32);
			}
			res = bsl_r(t12, x4, res);
			live = bic_r(live, t12);
		}
		if any(&live) {
			let t44 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t0);
			let t45 = and_r(live, t44);
			if any(&t45) {
				let t46 = b43_sp7_p(l, lid0, t45, 92u32, &mut (*x2));
				let t47 = splat(t46);
				res = bsl_r(t45, t47, res);
				live = bic_r(live, t45);
			}
			if any(&live) {
				let t48 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t49 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t49, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t50 = ix_on(live, t48);
				let t51 = ld_u8(a1 as *const u8, t50, 1);
				x6 = t51;
				let t52 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
				let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t52[r]));
				let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t53[r]));
				let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t54[r]));
				let t56: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t55[r]));
				let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t56[r]));
				let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t57[r]));
				let t59 = t58;
				't60: {
					let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t59[r], Z)));
					if any(&t61) {
						let t62 = b43_sp7_p(l, lid0, t61, 34u32, &mut (*x2));
						let t63 = splat(t62);
						res = bsl_r(t61, t63, res);
						live = bic_r(live, t61);
					}
					let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t59[r], vdupq_n_u32(1))));
					if any(&t64) {
						let t65 = b43_sp7_p(l, lid0, t64, 92u32, &mut (*x2));
						let t66 = splat(t65);
						res = bsl_r(t64, t66, res);
						live = bic_r(live, t64);
					}
					let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t59[r], vdupq_n_u32(2))));
					if any(&t67) {
						let t68 = b43_sp7_p(l, lid0, t67, 10u32, &mut (*x2));
						let t69 = splat(t68);
						res = bsl_r(t67, t69, res);
						live = bic_r(live, t67);
					}
					let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t59[r], vdupq_n_u32(3))));
					if any(&t70) {
						let t71 = b43_sp7_p(l, lid0, t70, 9u32, &mut (*x2));
						let t72 = splat(t71);
						res = bsl_r(t70, t72, res);
						live = bic_r(live, t70);
					}
					let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t59[r], vdupq_n_u32(4))));
					if any(&t73) {
						let t74 = b43_sp7_p(l, lid0, t73, 13u32, &mut (*x2));
						let t75 = splat(t74);
						res = bsl_r(t73, t75, res);
						live = bic_r(live, t73);
					}
					let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t59[r], vdupq_n_u32(5))));
					if any(&t76) {
						let t77 = b44_sp7_p(l, lid0, t76, x0, &mut (*x1));
						x7 = bsl_r(t76, t77, x7);
						let t78 = splat(4294967295u32);
						let t79 = ceq_r(x7, t78);
						let mut t80 = [Z; 8];
						let t81 = and_r(t76, t79);
						let t82 = bic_r(t76, t79);
						{
							t80 = bsl_r(t81, t78, t80);
						}
						if any(&t82) {
							let t83 = b45_lp7_p(l, lid0, t82, x7, &mut (*x2));
							t80 = bsl_r(t82, t83, t80);
						}
						res = bsl_r(t76, t80, res);
						live = bic_r(live, t76);
					}
					let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t59[r], vdupq_n_u32(6))));
					if any(&t84) {
						let t85 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
						let t86 = sub_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
						(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t84, t86, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t87 = b43_sp7_p(l, lid0, t84, 92u32, &mut (*x2));
						let t88 = splat(t87);
						res = bsl_r(t84, t88, res);
						live = bic_r(live, t84);
					}
				}
			}
		}
	}
	res
}

/// `text_next`.
#[inline(always)]
unsafe fn b21_ai24p7p7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 24);
	let t3 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t2);
	let t4 = and_r(live, t3);
	{
		let t5 = [Z; 8];
		res = bsl_r(t4, t5, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t9 = splat(1u32);
		let t10 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t11 = add_r(lo(t7), t8);
		let t12 = clt_r(t11, lo(t7));
		let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t7[(r + 8)], Z, t12[r]));
		let t14 = cat_w(lo(t11), t13);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16: [uint32x4_t; 8] = hi(t14);
		let t17 = addrs(t15, t16, live);
		let mut t18 = [Z; 8];
		t18 = ldj_u8(|j| (t17[j] as *const u8) as *const u8);
		x3 = t18;
		let t19 = ix_on(live, t0);
		let t20 = ld_u8((x0b).wrapping_add((16u64) as usize) as *const u8, t19, 24);
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t20[r]));
		let t22 = splat(92u32);
		let t23 = cne_r(x3, t22);
		let t24 = orr_r(t21, t23);
		let t25 = and_r(live, t24);
		if any(&t25) {
			let t26 = splat(128u32);
			let t27 = clt_r(x3, t26);
			let mut t28 = [Z; 8];
			let t29 = and_r(t25, t27);
			let t30 = bic_r(t25, t27);
			{
				t28 = bsl_r(t29, t9, t28);
			}
			{
				let t31 = splat(224u32);
				let t32 = clt_r(x3, t31);
				let mut t33 = [Z; 8];
				let t34 = and_r(t30, t32);
				let t35 = bic_r(t30, t32);
				{
					let t36 = splat(2u32);
					t33 = bsl_r(t34, t36, t33);
				}
				{
					let t37 = splat(240u32);
					let t38 = clt_r(x3, t37);
					let mut t39 = [Z; 8];
					let t40 = and_r(t35, t38);
					let t41 = bic_r(t35, t38);
					{
						let t42 = splat(3u32);
						t39 = bsl_r(t40, t42, t39);
					}
					{
						let t43 = splat(4u32);
						t39 = bsl_r(t41, t43, t39);
					}
					t33 = bsl_r(t35, t39, t33);
				}
				t28 = bsl_r(t30, t33, t28);
			}
			x4 = t28;
			(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t25, x3, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			x5 = 1u32;
			let mut t44 = t25;
			loop {
				// Lanes part: each its own rounds.
				let t45 = splat(x5);
				let t46 = clt_r(t45, x4);
				let t47 = ix_on(t44, t0);
				let t48 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t47, 24);
				let t49 = clt_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t48);
				let t50 = and_r(t46, t49);
				t44 = and_r(t44, t50);
				if !(any(&t44)) { break; }
				let t51 = ix_on(t44, t0);
				let t52 = ld_u64(x0b as *const u8, t51, 24);
				let t53 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t54 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t44, t54, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t55 = add_r(lo(t52), t53);
				let t56 = clt_r(t55, lo(t52));
				let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t52[(r + 8)], Z, t56[r]));
				let t58 = cat_w(lo(t55), t57);
				let t59: [uint32x4_t; 8] = lo(t58);
				let t60: [uint32x4_t; 8] = hi(t58);
				let t61 = addrs(t59, t60, t44);
				let mut t62 = [Z; 8];
				t62 = ldj_u8(|j| (t61[j] as *const u8) as *const u8);
				let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t62[r], vdupq_n_s32((((8u32).wrapping_mul(x5)) & 31) as i32)));
				let t64 = orr_r((*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0], t63);
				(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t44, t64, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t65 = and_r(t44, live);
				let t66 = x5;
				x5 = (x5).wrapping_add(1u32);
			}
			res = bsl_r(t25, x4, res);
			live = bic_r(live, t25);
		}
		if any(&live) {
			let t67 = ix_on(live, t0);
			let t68 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t67, 24);
			let t69 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t68);
			let t70 = and_r(live, t69);
			if any(&t70) {
				let t71 = b43_sp7_p(l, lid0, t70, 92u32, &mut (*x2));
				let t72 = splat(t71);
				res = bsl_r(t70, t72, res);
				live = bic_r(live, t70);
			}
			if any(&live) {
				let t73 = ix_on(live, t0);
				let t74 = ld_u64(x0b as *const u8, t73, 24);
				let t75 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t76 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t76, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t77 = add_r(lo(t74), t75);
				let t78 = clt_r(t77, lo(t74));
				let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t74[(r + 8)], Z, t78[r]));
				let t80 = cat_w(lo(t77), t79);
				let t81: [uint32x4_t; 8] = lo(t80);
				let t82: [uint32x4_t; 8] = hi(t80);
				let t83 = addrs(t81, t82, live);
				let mut t84 = [Z; 8];
				t84 = ldj_u8(|j| (t83[j] as *const u8) as *const u8);
				x6 = t84;
				let t85 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
				let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t85[r]));
				let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t86[r]));
				let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t87[r]));
				let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t88[r]));
				let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t89[r]));
				let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t90[r]));
				let t92 = t91;
				't93: {
					let t94: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], Z)));
					if any(&t94) {
						let t95 = b43_sp7_p(l, lid0, t94, 34u32, &mut (*x2));
						let t96 = splat(t95);
						res = bsl_r(t94, t96, res);
						live = bic_r(live, t94);
					}
					let t97: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(1))));
					if any(&t97) {
						let t98 = b43_sp7_p(l, lid0, t97, 92u32, &mut (*x2));
						let t99 = splat(t98);
						res = bsl_r(t97, t99, res);
						live = bic_r(live, t97);
					}
					let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(2))));
					if any(&t100) {
						let t101 = b43_sp7_p(l, lid0, t100, 10u32, &mut (*x2));
						let t102 = splat(t101);
						res = bsl_r(t100, t102, res);
						live = bic_r(live, t100);
					}
					let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(3))));
					if any(&t103) {
						let t104 = b43_sp7_p(l, lid0, t103, 9u32, &mut (*x2));
						let t105 = splat(t104);
						res = bsl_r(t103, t105, res);
						live = bic_r(live, t103);
					}
					let t106: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(4))));
					if any(&t106) {
						let t107 = b43_sp7_p(l, lid0, t106, 13u32, &mut (*x2));
						let t108 = splat(t107);
						res = bsl_r(t106, t108, res);
						live = bic_r(live, t106);
					}
					let t109: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(5))));
					if any(&t109) {
						let t110 = b44_ai24p7_p(l, lid0, t109, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t109, t110, x7);
						let t111 = splat(4294967295u32);
						let t112 = ceq_r(x7, t111);
						let mut t113 = [Z; 8];
						let t114 = and_r(t109, t112);
						let t115 = bic_r(t109, t112);
						{
							t113 = bsl_r(t114, t111, t113);
						}
						if any(&t115) {
							let t116 = b45_lp7_p(l, lid0, t115, x7, &mut (*x2));
							t113 = bsl_r(t115, t116, t113);
						}
						res = bsl_r(t109, t113, res);
						live = bic_r(live, t109);
					}
					let t117: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(6))));
					if any(&t117) {
						let t118 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
						let t119 = sub_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
						(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t117, t119, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t120 = b43_sp7_p(l, lid0, t117, 92u32, &mut (*x2));
						let t121 = splat(t120);
						res = bsl_r(t117, t121, res);
						live = bic_r(live, t117);
					}
				}
			}
		}
	}
	res
}

/// `text_next`.
#[inline(always)]
unsafe fn b21_ai32p7p7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 32);
	let t3 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t2);
	let t4 = and_r(live, t3);
	{
		let t5 = [Z; 8];
		res = bsl_r(t4, t5, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t9 = splat(1u32);
		let t10 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t11 = add_r(lo(t7), t8);
		let t12 = clt_r(t11, lo(t7));
		let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t7[(r + 8)], Z, t12[r]));
		let t14 = cat_w(lo(t11), t13);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16: [uint32x4_t; 8] = hi(t14);
		let t17 = addrs(t15, t16, live);
		let mut t18 = [Z; 8];
		t18 = ldj_u8(|j| (t17[j] as *const u8) as *const u8);
		x3 = t18;
		let t19 = ix_on(live, t0);
		let t20 = ld_u8((x0b).wrapping_add((16u64) as usize) as *const u8, t19, 32);
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t20[r]));
		let t22 = splat(92u32);
		let t23 = cne_r(x3, t22);
		let t24 = orr_r(t21, t23);
		let t25 = and_r(live, t24);
		if any(&t25) {
			let t26 = splat(128u32);
			let t27 = clt_r(x3, t26);
			let mut t28 = [Z; 8];
			let t29 = and_r(t25, t27);
			let t30 = bic_r(t25, t27);
			{
				t28 = bsl_r(t29, t9, t28);
			}
			{
				let t31 = splat(224u32);
				let t32 = clt_r(x3, t31);
				let mut t33 = [Z; 8];
				let t34 = and_r(t30, t32);
				let t35 = bic_r(t30, t32);
				{
					let t36 = splat(2u32);
					t33 = bsl_r(t34, t36, t33);
				}
				{
					let t37 = splat(240u32);
					let t38 = clt_r(x3, t37);
					let mut t39 = [Z; 8];
					let t40 = and_r(t35, t38);
					let t41 = bic_r(t35, t38);
					{
						let t42 = splat(3u32);
						t39 = bsl_r(t40, t42, t39);
					}
					{
						let t43 = splat(4u32);
						t39 = bsl_r(t41, t43, t39);
					}
					t33 = bsl_r(t35, t39, t33);
				}
				t28 = bsl_r(t30, t33, t28);
			}
			x4 = t28;
			(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t25, x3, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			x5 = 1u32;
			let mut t44 = t25;
			loop {
				// Lanes part: each its own rounds.
				let t45 = splat(x5);
				let t46 = clt_r(t45, x4);
				let t47 = ix_on(t44, t0);
				let t48 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t47, 32);
				let t49 = clt_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t48);
				let t50 = and_r(t46, t49);
				t44 = and_r(t44, t50);
				if !(any(&t44)) { break; }
				let t51 = ix_on(t44, t0);
				let t52 = ld_u64(x0b as *const u8, t51, 32);
				let t53 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t54 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t44, t54, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t55 = add_r(lo(t52), t53);
				let t56 = clt_r(t55, lo(t52));
				let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t52[(r + 8)], Z, t56[r]));
				let t58 = cat_w(lo(t55), t57);
				let t59: [uint32x4_t; 8] = lo(t58);
				let t60: [uint32x4_t; 8] = hi(t58);
				let t61 = addrs(t59, t60, t44);
				let mut t62 = [Z; 8];
				t62 = ldj_u8(|j| (t61[j] as *const u8) as *const u8);
				let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t62[r], vdupq_n_s32((((8u32).wrapping_mul(x5)) & 31) as i32)));
				let t64 = orr_r((*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0], t63);
				(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t44, t64, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t65 = and_r(t44, live);
				let t66 = x5;
				x5 = (x5).wrapping_add(1u32);
			}
			res = bsl_r(t25, x4, res);
			live = bic_r(live, t25);
		}
		if any(&live) {
			let t67 = ix_on(live, t0);
			let t68 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t67, 32);
			let t69 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t68);
			let t70 = and_r(live, t69);
			if any(&t70) {
				let t71 = b43_sp7_p(l, lid0, t70, 92u32, &mut (*x2));
				let t72 = splat(t71);
				res = bsl_r(t70, t72, res);
				live = bic_r(live, t70);
			}
			if any(&live) {
				let t73 = ix_on(live, t0);
				let t74 = ld_u64(x0b as *const u8, t73, 32);
				let t75 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t76 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t76, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t77 = add_r(lo(t74), t75);
				let t78 = clt_r(t77, lo(t74));
				let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t74[(r + 8)], Z, t78[r]));
				let t80 = cat_w(lo(t77), t79);
				let t81: [uint32x4_t; 8] = lo(t80);
				let t82: [uint32x4_t; 8] = hi(t80);
				let t83 = addrs(t81, t82, live);
				let mut t84 = [Z; 8];
				t84 = ldj_u8(|j| (t83[j] as *const u8) as *const u8);
				x6 = t84;
				let t85 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
				let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t85[r]));
				let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t86[r]));
				let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t87[r]));
				let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t88[r]));
				let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t89[r]));
				let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t90[r]));
				let t92 = t91;
				't93: {
					let t94: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], Z)));
					if any(&t94) {
						let t95 = b43_sp7_p(l, lid0, t94, 34u32, &mut (*x2));
						let t96 = splat(t95);
						res = bsl_r(t94, t96, res);
						live = bic_r(live, t94);
					}
					let t97: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(1))));
					if any(&t97) {
						let t98 = b43_sp7_p(l, lid0, t97, 92u32, &mut (*x2));
						let t99 = splat(t98);
						res = bsl_r(t97, t99, res);
						live = bic_r(live, t97);
					}
					let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(2))));
					if any(&t100) {
						let t101 = b43_sp7_p(l, lid0, t100, 10u32, &mut (*x2));
						let t102 = splat(t101);
						res = bsl_r(t100, t102, res);
						live = bic_r(live, t100);
					}
					let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(3))));
					if any(&t103) {
						let t104 = b43_sp7_p(l, lid0, t103, 9u32, &mut (*x2));
						let t105 = splat(t104);
						res = bsl_r(t103, t105, res);
						live = bic_r(live, t103);
					}
					let t106: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(4))));
					if any(&t106) {
						let t107 = b43_sp7_p(l, lid0, t106, 13u32, &mut (*x2));
						let t108 = splat(t107);
						res = bsl_r(t106, t108, res);
						live = bic_r(live, t106);
					}
					let t109: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(5))));
					if any(&t109) {
						let t110 = b44_ai32p7_p(l, lid0, t109, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t109, t110, x7);
						let t111 = splat(4294967295u32);
						let t112 = ceq_r(x7, t111);
						let mut t113 = [Z; 8];
						let t114 = and_r(t109, t112);
						let t115 = bic_r(t109, t112);
						{
							t113 = bsl_r(t114, t111, t113);
						}
						if any(&t115) {
							let t116 = b45_lp7_p(l, lid0, t115, x7, &mut (*x2));
							t113 = bsl_r(t115, t116, t113);
						}
						res = bsl_r(t109, t113, res);
						live = bic_r(live, t109);
					}
					let t117: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(6))));
					if any(&t117) {
						let t118 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
						let t119 = sub_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
						(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t117, t119, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t120 = b43_sp7_p(l, lid0, t117, 92u32, &mut (*x2));
						let t121 = splat(t120);
						res = bsl_r(t117, t121, res);
						live = bic_r(live, t117);
					}
				}
			}
		}
	}
	res
}

/// `text_next`.
#[inline(always)]
unsafe fn b21_ai40ai40ai40_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 40);
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t4, 40);
	let t6 = cge_r(t2, t5);
	let t7 = and_r(live, t6);
	{
		let t8 = [Z; 8];
		res = bsl_r(t7, t8, res);
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t9 = ix_on(live, t3);
		let t10 = ld_u64(x0b as *const u8, t9, 40);
		let t11 = ix_on(live, t0);
		let t12 = ld_u32(x1b as *const u8, t11, 40);
		let t13 = t12;
		let t14 = splat(1u32);
		let t15 = add_r(t12, t14);
		let t16 = words8(t0);
		stj_u32(live, t15, |j| (x1b as *mut u8).add(t16[j] as usize * 40));
		let t17 = add_r(lo(t10), t13);
		let t18 = clt_r(t17, lo(t10));
		let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t10[(r + 8)], Z, t18[r]));
		let t20 = cat_w(lo(t17), t19);
		let t21: [uint32x4_t; 8] = lo(t20);
		let t22: [uint32x4_t; 8] = hi(t20);
		let t23 = addrs(t21, t22, live);
		let mut t24 = [Z; 8];
		t24 = ldj_u8(|j| (t23[j] as *const u8) as *const u8);
		x3 = t24;
		let t25 = ix_on(live, t3);
		let t26 = ld_u8((x0b).wrapping_add((16u64) as usize) as *const u8, t25, 40);
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t26[r]));
		let t28 = splat(92u32);
		let t29 = cne_r(x3, t28);
		let t30 = orr_r(t27, t29);
		let t31 = and_r(live, t30);
		if any(&t31) {
			let t32 = splat(128u32);
			let t33 = clt_r(x3, t32);
			let mut t34 = [Z; 8];
			let t35 = and_r(t31, t33);
			let t36 = bic_r(t31, t33);
			{
				t34 = bsl_r(t35, t14, t34);
			}
			{
				let t37 = splat(224u32);
				let t38 = clt_r(x3, t37);
				let mut t39 = [Z; 8];
				let t40 = and_r(t36, t38);
				let t41 = bic_r(t36, t38);
				{
					let t42 = splat(2u32);
					t39 = bsl_r(t40, t42, t39);
				}
				{
					let t43 = splat(240u32);
					let t44 = clt_r(x3, t43);
					let mut t45 = [Z; 8];
					let t46 = and_r(t41, t44);
					let t47 = bic_r(t41, t44);
					{
						let t48 = splat(3u32);
						t45 = bsl_r(t46, t48, t45);
					}
					{
						let t49 = splat(4u32);
						t45 = bsl_r(t47, t49, t45);
					}
					t39 = bsl_r(t41, t45, t39);
				}
				t34 = bsl_r(t36, t39, t34);
			}
			x4 = t34;
			let t50 = iota(x2i);
			let t51 = words8(t50);
			stj_u32(t31, x3, |j| (x2b as *mut u8).add(t51[j] as usize * 40));
			x5 = 1u32;
			let mut t52 = t31;
			loop {
				// Lanes part: each its own rounds.
				let t53 = splat(x5);
				let t54 = clt_r(t53, x4);
				let t55 = ix_on(t52, t0);
				let t56 = ld_u32(x1b as *const u8, t55, 40);
				let t57 = ix_on(t52, t3);
				let t58 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t57, 40);
				let t59 = clt_r(t56, t58);
				let t60 = and_r(t54, t59);
				t52 = and_r(t52, t60);
				if !(any(&t52)) { break; }
				let t61 = ix_on(t52, t50);
				let t62 = ld_u32(x2b as *const u8, t61, 40);
				let t63 = ix_on(t52, t3);
				let t64 = ld_u64(x0b as *const u8, t63, 40);
				let t65 = ix_on(t52, t0);
				let t66 = ld_u32(x1b as *const u8, t65, 40);
				let t67 = t66;
				let t68 = add_r(t66, t14);
				let t69 = words8(t0);
				stj_u32(t52, t68, |j| (x1b as *mut u8).add(t69[j] as usize * 40));
				let t70 = add_r(lo(t64), t67);
				let t71 = clt_r(t70, lo(t64));
				let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t64[(r + 8)], Z, t71[r]));
				let t73 = cat_w(lo(t70), t72);
				let t74: [uint32x4_t; 8] = lo(t73);
				let t75: [uint32x4_t; 8] = hi(t73);
				let t76 = addrs(t74, t75, t52);
				let mut t77 = [Z; 8];
				t77 = ldj_u8(|j| (t76[j] as *const u8) as *const u8);
				let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t77[r], vdupq_n_s32((((8u32).wrapping_mul(x5)) & 31) as i32)));
				let t79 = orr_r(t62, t78);
				let t80 = words8(t50);
				stj_u32(t52, t79, |j| (x2b as *mut u8).add(t80[j] as usize * 40));
				let t81 = and_r(t52, live);
				let t82 = x5;
				x5 = (x5).wrapping_add(1u32);
			}
			res = bsl_r(t31, x4, res);
			live = bic_r(live, t31);
		}
		if any(&live) {
			let t83 = ix_on(live, t0);
			let t84 = ld_u32(x1b as *const u8, t83, 40);
			let t85 = ix_on(live, t3);
			let t86 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t85, 40);
			let t87 = cge_r(t84, t86);
			let t88 = and_r(live, t87);
			if any(&t88) {
				let t89 = b43_sai40_p(l, lid0, t88, 92u32, x2b, x2i);
				let t90 = splat(t89);
				res = bsl_r(t88, t90, res);
				live = bic_r(live, t88);
			}
			if any(&live) {
				let t91 = ix_on(live, t3);
				let t92 = ld_u64(x0b as *const u8, t91, 40);
				let t93 = ix_on(live, t0);
				let t94 = ld_u32(x1b as *const u8, t93, 40);
				let t95 = t94;
				let t96 = add_r(t94, t14);
				let t97 = words8(t0);
				stj_u32(live, t96, |j| (x1b as *mut u8).add(t97[j] as usize * 40));
				let t98 = add_r(lo(t92), t95);
				let t99 = clt_r(t98, lo(t92));
				let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t92[(r + 8)], Z, t99[r]));
				let t101 = cat_w(lo(t98), t100);
				let t102: [uint32x4_t; 8] = lo(t101);
				let t103: [uint32x4_t; 8] = hi(t101);
				let t104 = addrs(t102, t103, live);
				let mut t105 = [Z; 8];
				t105 = ldj_u8(|j| (t104[j] as *const u8) as *const u8);
				x6 = t105;
				let t106 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
				let t107: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t106[r]));
				let t108: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t107[r]));
				let t109: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t108[r]));
				let t110: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t109[r]));
				let t111: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t110[r]));
				let t112: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t111[r]));
				let t113 = t112;
				't114: {
					let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t113[r], Z)));
					if any(&t115) {
						let t116 = b43_sai40_p(l, lid0, t115, 34u32, x2b, x2i);
						let t117 = splat(t116);
						res = bsl_r(t115, t117, res);
						live = bic_r(live, t115);
					}
					let t118: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t113[r], vdupq_n_u32(1))));
					if any(&t118) {
						let t119 = b43_sai40_p(l, lid0, t118, 92u32, x2b, x2i);
						let t120 = splat(t119);
						res = bsl_r(t118, t120, res);
						live = bic_r(live, t118);
					}
					let t121: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t113[r], vdupq_n_u32(2))));
					if any(&t121) {
						let t122 = b43_sai40_p(l, lid0, t121, 10u32, x2b, x2i);
						let t123 = splat(t122);
						res = bsl_r(t121, t123, res);
						live = bic_r(live, t121);
					}
					let t124: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t113[r], vdupq_n_u32(3))));
					if any(&t124) {
						let t125 = b43_sai40_p(l, lid0, t124, 9u32, x2b, x2i);
						let t126 = splat(t125);
						res = bsl_r(t124, t126, res);
						live = bic_r(live, t124);
					}
					let t127: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t113[r], vdupq_n_u32(4))));
					if any(&t127) {
						let t128 = b43_sai40_p(l, lid0, t127, 13u32, x2b, x2i);
						let t129 = splat(t128);
						res = bsl_r(t127, t129, res);
						live = bic_r(live, t127);
					}
					let t130: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t113[r], vdupq_n_u32(5))));
					if any(&t130) {
						let t131 = b44_ai40ai40_p(l, lid0, t130, x0b, x0i, x1b, x1i);
						x7 = bsl_r(t130, t131, x7);
						let t132 = splat(4294967295u32);
						let t133 = ceq_r(x7, t132);
						let mut t134 = [Z; 8];
						let t135 = and_r(t130, t133);
						let t136 = bic_r(t130, t133);
						{
							t134 = bsl_r(t135, t132, t134);
						}
						if any(&t136) {
							let t137: [uint32x4_t; 8];
							let t138 = bits(&t136);
							if t138.count_ones() <= 2 {
								let t139 = words8(x7);
								let mut t140 = [0u32; 32];
								let mut t141 = t138;
								while t141 != 0 {
									let j = t141.trailing_zeros() as usize;
									t141 &= t141 - 1;
									let t142 = b45_ss_f(l, lid0, t139[j], (x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(40)));
									t140[j] = vgetq_lane_u32::<0>(t142[0]);
								}
								t137 = regs8(t140);
							} else {
								let t143 = b45_lai40_p(l, lid0, t136, x7, x2b, x2i);
								t137 = t143;
							}
							t134 = bsl_r(t136, t137, t134);
						}
						res = bsl_r(t130, t134, res);
						live = bic_r(live, t130);
					}
					let t144: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t113[r], vdupq_n_u32(6))));
					if any(&t144) {
						let t145 = ix_on(t144, t0);
						let t146 = ld_u32(x1b as *const u8, t145, 40);
						let t147 = t146;
						let t148 = sub_r(t146, t14);
						let t149 = words8(t0);
						stj_u32(t144, t148, |j| (x1b as *mut u8).add(t149[j] as usize * 40));
						let t150 = b43_sai40_p(l, lid0, t144, 92u32, x2b, x2i);
						let t151 = splat(t150);
						res = bsl_r(t144, t151, res);
						live = bic_r(live, t144);
					}
				}
			}
		}
	}
	res
}

/// `ukl_tg_sum`.
#[inline(always)]
unsafe fn b22_lisr8_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut x10: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t0[r], vdupq_n_u32(31u32)));
	x4 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vdupq_n_s32(-5)));
	x5 = t2;
	x6 = (x2).checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		let t3 = b46_l_p(l, lid0, live, x0);
		res = t3;
		return res;
	}
	let t4 = b46_l_p(l, lid0, live, x0);
	x7 = t4;
	let t5 = [Z; 8];
	let t6 = ceq_r(x4, t5);
	let t7 = and_r(live, t6);
	{
		let t8 = splat(x7);
		let t9 = words8(x5);
		stj_u32(t7, t8, |j| (arg8 as *mut u32).add(t9[j] as usize) as *mut u8);
	}
	b3__p(l, lid0, live);
	x8 = t5;
	x9 = x4;
	let mut t10 = live;
	loop {
		let t11 = bits(&t10);
		if t11.count_ones() <= 2 {
			let mut t12 = t11;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = words8(x8);
				let mut x8_j: u32 = t13[j];
				let t14 = words8(x9);
				let mut x9_j: u32 = t14[j];
				loop {
					if !(((x9_j) < (x6))) { break; }
					x8_j = (x8_j).wrapping_add((arg8.wrapping_add((((x9_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = (x9_j).wrapping_add(32u32);
				}
				let mut t15 = words8(x8);
				t15[j] = x8_j as u32;
				x8 = regs8(t15);
				let mut t16 = words8(x9);
				t16[j] = x9_j as u32;
				x9 = regs8(t16);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t17 = splat(x6);
		let t18 = clt_r(x9, t17);
		t10 = and_r(t10, t18);
		if !(any(&t10)) { break; }
		let t19 = ix_on(t10, x9);
		let t20 = arg8 as *const u32;
		let mut t21 = [Z; 8];
		let t22 = words8(t19);
		t21 = ldj_u32(|j| t20.add(t22[j] as usize) as *const u8);
		let t23 = add_r(x8, t21);
		x8 = bsl_r(t10, t23, x8);
		let t24 = and_r(t10, live);
		let t25 = splat(32u32);
		let t26 = add_r(x9, t25);
		x9 = t26;
	}
	let t27 = b46_l_p(l, lid0, live, x8);
	x10 = t27;
	b3__p(l, lid0, live);
	res = x10;
	return res;
}

/// `ukl_tg_barrier_device`.
#[inline(always)]
unsafe fn b23__p(l: &Launch, lid0: u32, k: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `delta_wide`.
#[inline(always)]
unsafe fn b24_r5s_f(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add(((((a0).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize).wrapping_add(((((a1).wrapping_mul(36u32)) as u64)).wrapping_mul(4u64) as usize);
	return res;
}

/// `rr_of`.
#[inline(always)]
unsafe fn b25_ssssss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64, x2: *const u8, x3: u64, x4: *const u8, x5: *const u8) -> [[u8; 168]; 32] {
	let mut x6 = [[0u8; 168]; 32];
	let mut x7: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	let t0 = splat64(((x0.wrapping_add(x1 as usize)) as usize as u64));
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stjf_u64(t0, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 168));
	let t3 = splat64(((x2.wrapping_add(x3 as usize)) as usize as u64));
	let t4 = words8(t1);
	stjf_u64(t3, |j| (((x6.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *mut u8).add(t4[j] as usize * 168));
	let t5 = splat64(((x4) as usize as u64));
	let t6 = words8(t1);
	stjf_u64(t5, |j| (((x6.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *mut u8).add(t6[j] as usize * 168));
	let t7 = splat64(((x5) as usize as u64));
	let t8 = words8(t1);
	stjf_u64(t7, |j| (((x6.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize) as *mut u8).add(t8[j] as usize * 168));
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (34u32))) { break; }
		let t9 = splat((x4.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x7))) as u64) as usize) as *const u32).read_unaligned());
		let t10 = words8(t1);
		stjf_u32(t9, |j| ((((x6.as_mut_ptr() as *const u8)).wrapping_add((32u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t10[j] as usize * 168));
		let t11 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	for j in 0..32 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `desc_row`.
#[inline(always)]
unsafe fn b26_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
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

/// `atom_is`.
#[inline]
unsafe fn b27_slai24_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 16];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b20_sss_p(l, lid0, live, x0, 88u32, 1u32);
	x3 = t0;
	let t1: u64 = 0u64;
	let t2 = splat((t1) as u32);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x1[r], x1[(r + 8)], t2[r], Z));
	let mut t4 = [Z; 16];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		let t7 = splat64(0u64);
		t4 = bsl_w(t5, t7, t4);
	}
	if any(&t6) {
		let t8: u64 = 1u64;
		let t9 = splat((t8) as u32);
		let t10 = clt_r(lo(x1), t9);
		let t11 = sub_r(lo(x1), t9);
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(x1[(r + 8)], Z, t10[r]));
		let t13 = cat_w(t11, t12);
		let t14: [uint32x4_t; 16];
		let t15 = bits(&t6);
		if t15.count_ones() <= 2 {
			let t16 = words16(t13);
			let mut t17 = [0u32; 64];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = b48_ss_f(l, lid0, x0, ((t16[32 + j] as u64) << 32 | t16[j] as u64));
				let t20: u64 = t19;
				t17[j] = t20 as u32;
				t17[32 + j] = (t20 >> 32) as u32;
			}
			t14 = regs16(t17);
		} else {
			let t21 = b48_sl_p(l, lid0, t6, x0, t13);
			t14 = t21;
		}
		t4 = bsl_w(t6, t14, t4);
	}
	x4 = t4;
	let t22 = b48_sl_p(l, lid0, live, x0, x1);
	x5 = t22;
	let t23 = iota(x2i);
	let t24 = ix_on(live, t23);
	let t25 = ld_u32((x2b).wrapping_add((8u64) as usize) as *const u8, t24, 24);
	x6 = t25;
	let mut t26 = live;
	loop {
		// Lanes part: each its own rounds.
		let t27 = b28_ai24p7p7_p(l, lid0, t26, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t26, t27, x8);
		let t28 = [Z; 8];
		let t29 = cne_r(t27, t28);
		let t30 = splat(4294967295u32);
		let t31 = cne_r(x8, t30);
		let t32 = and_r(t29, t31);
		t26 = and_r(t26, t32);
		if !(any(&t26)) { break; }
		x9 = 0u32;
		let mut t33 = t26;
		loop {
			// Lanes part: each its own rounds.
			let t34 = splat(x9);
			let t35 = clt_r(t34, x8);
			t33 = and_r(t33, t35);
			if !(any(&t33)) { break; }
			let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x4[r], x4[(r + 8)], x5[r], x5[(r + 8)]));
			let t37 = mvn_r(t36);
			let t38: u64 = x3;
			let t39 = splat((t38) as u32);
			let t40 = splat(((t38) >> 32) as u32);
			let t41 = add_r(t39, lo(x4));
			let t42 = clt_r(t41, t39);
			let t43 = adc_r(t40, hi(x4), t42);
			let t44 = cat_w(lo(t41), t43);
			let t45 = cat_w(t33, t33);
			let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t44[r], t45[r]));
			let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t44[(r + 8)], t45[(r + 8)]));
			let t48 = cat_w(t46, t47);
			let t49: u64 = ((a0) as usize as u64);
			let t50 = splat((t49) as u32);
			let t51 = splat(((t49) >> 32) as u32);
			let t52 = add_r(t50, lo(t48));
			let t53 = clt_r(t52, t50);
			let t54 = adc_r(t51, hi(t48), t53);
			let t55 = cat_w(lo(t52), t54);
			let t56: [uint32x4_t; 8] = lo(t55);
			let t57: [uint32x4_t; 8] = hi(t55);
			let t58 = addrs(t56, t57, t33);
			let mut t59 = [Z; 8];
			t59 = ldj_u8(|j| (t58[j] as *const u8) as *const u8);
			let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x9)) & 31) as i32))));
			let t61 = splat(255u32);
			let t62 = and_r(t60, t61);
			let t63 = cne_r(t59, t62);
			let t64 = orr_r(t37, t63);
			let t65 = and_r(t33, t64);
			{
				let t66 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t65, t66, res);
				live = bic_r(live, t65);
			}
			let t67 = and_r(t33, live);
			let t68 = x9;
			x9 = (x9).wrapping_add(1u32);
			let t69: u64 = 1u64;
			let t70 = splat((t69) as u32);
			let t71 = add_r(lo(x4), t70);
			let t72 = clt_r(t71, lo(x4));
			let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t72[r]));
			let t74 = cat_w(lo(t71), t73);
			let t75 = x4;
			x4 = bsl_w(t67, t74, x4);
			t33 = and_r(t33, live);
		}
		t26 = and_r(t26, live);
	}
	if any(&live) {
		let t76 = [Z; 8];
		let t77 = ceq_r(x8, t76);
		let t78: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x4[r], x4[(r + 8)], x5[r], x5[(r + 8)]));
		let t79 = and_r(t77, t78);
		res = bsl_r(live, t79, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_next`.
#[inline(always)]
unsafe fn b28_ai24p7p7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 24);
	let t3 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t2);
	let t4 = and_r(t3, live);
	if any(&t4) {
		let t5 = [Z; 8];
		res = t5;
		return res;
	}
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b as *const u8, t6, 24);
	let t8 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t9 = splat(1u32);
	let t10 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
	(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t11 = add_r(lo(t7), t8);
	let t12 = clt_r(t11, lo(t7));
	let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t7[(r + 8)], Z, t12[r]));
	let t14 = cat_w(lo(t11), t13);
	let t15: [uint32x4_t; 8] = lo(t14);
	let t16: [uint32x4_t; 8] = hi(t14);
	let t17 = addrs(t15, t16, live);
	let mut t18 = [Z; 8];
	t18 = ldj_u8(|j| (t17[j] as *const u8) as *const u8);
	x3 = t18;
	let t19 = ix_on(live, t0);
	let t20 = ld_u8((x0b).wrapping_add((16u64) as usize) as *const u8, t19, 24);
	let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t20[r]));
	let t22 = splat(92u32);
	let t23 = cne_r(x3, t22);
	let t24 = orr_r(t21, t23);
	let t25 = and_r(t24, live);
	if any(&t25) {
		let t26 = splat(128u32);
		let t27 = clt_r(x3, t26);
		let mut t28 = [Z; 8];
		let t29 = and_r(live, t27);
		let t30 = bic_r(live, t27);
		{
			t28 = bsl_r(t29, t9, t28);
		}
		{
			let t31 = splat(224u32);
			let t32 = clt_r(x3, t31);
			let mut t33 = [Z; 8];
			let t34 = and_r(t30, t32);
			let t35 = bic_r(t30, t32);
			{
				let t36 = splat(2u32);
				t33 = bsl_r(t34, t36, t33);
			}
			{
				let t37 = splat(240u32);
				let t38 = clt_r(x3, t37);
				let mut t39 = [Z; 8];
				let t40 = and_r(t35, t38);
				let t41 = bic_r(t35, t38);
				{
					let t42 = splat(3u32);
					t39 = bsl_r(t40, t42, t39);
				}
				{
					let t43 = splat(4u32);
					t39 = bsl_r(t41, t43, t39);
				}
				t33 = bsl_r(t35, t39, t33);
			}
			t28 = bsl_r(t30, t33, t28);
		}
		x4 = t28;
		(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x3, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		x5 = 1u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t44 = splat(x5);
			let t45 = clt_r(t44, x4);
			let t46 = ix_on(live, t0);
			let t47 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t46, 24);
			let t48 = clt_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t47);
			let t49 = and_r(t45, t48);
			let t50 = and_r(t49, live);
			if !(any(&t50)) { break; }
			let t51 = ix_on(live, t0);
			let t52 = ld_u64(x0b as *const u8, t51, 24);
			let t53 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
			let t54 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
			(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t54, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t55 = add_r(lo(t52), t53);
			let t56 = clt_r(t55, lo(t52));
			let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t52[(r + 8)], Z, t56[r]));
			let t58 = cat_w(lo(t55), t57);
			let t59: [uint32x4_t; 8] = lo(t58);
			let t60: [uint32x4_t; 8] = hi(t58);
			let t61 = addrs(t59, t60, live);
			let mut t62 = [Z; 8];
			t62 = ldj_u8(|j| (t61[j] as *const u8) as *const u8);
			let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t62[r], vdupq_n_s32((((8u32).wrapping_mul(x5)) & 31) as i32)));
			let t64 = orr_r((*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0], t63);
			(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t65 = x5;
			x5 = (x5).wrapping_add(1u32);
		}
		res = x4;
		return res;
	}
	let t66 = ix_on(live, t0);
	let t67 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t66, 24);
	let t68 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t67);
	let t69 = and_r(t68, live);
	if any(&t69) {
		let t70 = b43_sp7_p(l, lid0, live, 92u32, &mut (*x2));
		let t71 = splat(t70);
		res = t71;
		return res;
	}
	let t72 = ix_on(live, t0);
	let t73 = ld_u64(x0b as *const u8, t72, 24);
	let t74 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t75 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
	(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t75, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t76 = add_r(lo(t73), t74);
	let t77 = clt_r(t76, lo(t73));
	let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t73[(r + 8)], Z, t77[r]));
	let t79 = cat_w(lo(t76), t78);
	let t80: [uint32x4_t; 8] = lo(t79);
	let t81: [uint32x4_t; 8] = hi(t79);
	let t82 = addrs(t80, t81, live);
	let mut t83 = [Z; 8];
	t83 = ldj_u8(|j| (t82[j] as *const u8) as *const u8);
	x6 = t83;
	let t84 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
	let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t84[r]));
	let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t85[r]));
	let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t86[r]));
	let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t87[r]));
	let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t88[r]));
	let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t89[r]));
	let t91 = t90;
	't92: {
		let t93: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t91[r], Z)));
		if any(&t93) {
			let t94 = b43_sp7_p(l, lid0, t93, 34u32, &mut (*x2));
			let t95 = splat(t94);
			res = bsl_r(t93, t95, res);
			live = bic_r(live, t93);
		}
		let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t91[r], vdupq_n_u32(1))));
		if any(&t96) {
			let t97 = b43_sp7_p(l, lid0, t96, 92u32, &mut (*x2));
			let t98 = splat(t97);
			res = bsl_r(t96, t98, res);
			live = bic_r(live, t96);
		}
		let t99: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t91[r], vdupq_n_u32(2))));
		if any(&t99) {
			let t100 = b43_sp7_p(l, lid0, t99, 10u32, &mut (*x2));
			let t101 = splat(t100);
			res = bsl_r(t99, t101, res);
			live = bic_r(live, t99);
		}
		let t102: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t91[r], vdupq_n_u32(3))));
		if any(&t102) {
			let t103 = b43_sp7_p(l, lid0, t102, 9u32, &mut (*x2));
			let t104 = splat(t103);
			res = bsl_r(t102, t104, res);
			live = bic_r(live, t102);
		}
		let t105: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t91[r], vdupq_n_u32(4))));
		if any(&t105) {
			let t106 = b43_sp7_p(l, lid0, t105, 13u32, &mut (*x2));
			let t107 = splat(t106);
			res = bsl_r(t105, t107, res);
			live = bic_r(live, t105);
		}
		let t108: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t91[r], vdupq_n_u32(5))));
		if any(&t108) {
			let t109 = b49_ai24p7_p(l, lid0, t108, x0b, x0i, &mut (*x1));
			x7 = bsl_r(t108, t109, x7);
			let t110 = splat(4294967295u32);
			let t111 = ceq_r(x7, t110);
			let mut t112 = [Z; 8];
			let t113 = and_r(t108, t111);
			let t114 = bic_r(t108, t111);
			{
				t112 = bsl_r(t113, t110, t112);
			}
			if any(&t114) {
				let t115 = b43_lp7_p(l, lid0, t114, x7, &mut (*x2));
				let t116 = splat(t115);
				t112 = bsl_r(t114, t116, t112);
			}
			res = bsl_r(t108, t112, res);
			live = bic_r(live, t108);
		}
		let t117: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t91[r], vdupq_n_u32(6))));
		if any(&t117) {
			let t118 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
			let t119 = sub_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
			(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t117, t119, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t120 = b43_sp7_p(l, lid0, t117, 92u32, &mut (*x2));
			let t121 = splat(t120);
			res = bsl_r(t117, t121, res);
			live = bic_r(live, t117);
		}
	}
	res
}

/// `atom_mix`.
#[inline(always)]
unsafe fn b29_ls_f(l: &Launch, lid0: u32, mut x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 16] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: u64 = x1;
	let t1 = splat((t0) as u32);
	let t2 = splat(((t0) >> 32) as u32);
	let t3 = eor_r(lo(x0), t1);
	let t4 = eor_r(hi(x0), t2);
	let t5 = cat_w(t3, t4);
	let t6: u64 = 11400714819323198485u64;
	let t7 = splat((t6) as u32);
	let t8 = splat(((t6) >> 32) as u32);
	let t9 = mulhi_r(lo(t5), t7);
	let t10 = mul_r(lo(t5), t7);
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t9[r], t5[r], t8[r]), t7[r], t5[(r + 8)]));
	let t12 = cat_w(t10, t11);
	x0 = t12;
	let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<29>(x0[r]), vshlq_n_u32::<3>(x0[(r + 8)])));
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x0[(r + 8)]));
	let t15 = cat_w(t13, t14);
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[r], t15[r]));
	let t17: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[(r + 8)], t15[(r + 8)]));
	let t18 = cat_w(t16, t17);
	res = t18;
	return res;
}

/// `atom_mix`.
#[inline(always)]
unsafe fn b29_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[r], x1[r]));
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[(r + 8)], x1[(r + 8)]));
	let t2 = cat_w(t0, t1);
	let t3: u64 = 11400714819323198485u64;
	let t4 = splat((t3) as u32);
	let t5 = splat(((t3) >> 32) as u32);
	let t6 = mulhi_r(lo(t2), t4);
	let t7 = mul_r(lo(t2), t4);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t6[r], t2[r], t5[r]), t4[r], t2[(r + 8)]));
	let t9 = cat_w(t7, t8);
	x0 = t9;
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<29>(x0[r]), vshlq_n_u32::<3>(x0[(r + 8)])));
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x0[(r + 8)]));
	let t12 = cat_w(t10, t11);
	let t13: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[r], t12[r]));
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[(r + 8)], t12[(r + 8)]));
	let t15 = cat_w(t13, t14);
	res = t15;
	return res;
}

/// `atom_mix`.
#[inline(always)]
unsafe fn b29_ll_f(l: &Launch, lid0: u32, mut x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[r], x1[r]));
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[(r + 8)], x1[(r + 8)]));
	let t2 = cat_w(t0, t1);
	let t3: u64 = 11400714819323198485u64;
	let t4 = splat((t3) as u32);
	let t5 = splat(((t3) >> 32) as u32);
	let t6 = mulhi_r(lo(t2), t4);
	let t7 = mul_r(lo(t2), t4);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t6[r], t2[r], t5[r]), t4[r], t2[(r + 8)]));
	let t9 = cat_w(t7, t8);
	x0 = t9;
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<29>(x0[r]), vshlq_n_u32::<3>(x0[(r + 8)])));
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x0[(r + 8)]));
	let t12 = cat_w(t10, t11);
	let t13: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[r], t12[r]));
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[(r + 8)], t12[(r + 8)]));
	let t15 = cat_w(t13, t14);
	res = t15;
	return res;
}


/// `text_in`.
#[inline(always)]
unsafe fn b31_sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: u32) -> [u8; 24] {
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let mut live = k;
	let mut res: [u8; 24] = [0u8; 24];
	x3_0 = (0usize as *const u8);
	x3_8 = 0u32;
	x3_12 = 0u32;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = ((0i32) != 0);
	let mut t0 = [0u8; 24];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x3_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x3_12);
	(t0.as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16);
	(t0.as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17);
	(t0.as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20);
	res = (t0.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `rr_sym_at`.
#[inline(always)]
unsafe fn b32_ai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 168);
	let t3: u64 = 344u64;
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
	let t13 = ix_on(live, t0);
	let t14 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t13, 168);
	let t15: u64 = 348u64;
	let t16 = splat((t15) as u32);
	let t17 = add_r(lo(t14), t16);
	let t18 = clt_r(t17, lo(t14));
	let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t14[(r + 8)], Z, t18[r]));
	let t20 = cat_w(lo(t17), t19);
	let t21: [uint32x4_t; 8] = lo(t20);
	let t22: [uint32x4_t; 8] = hi(t20);
	let t23 = addrs(t21, t22, live);
	let mut t24 = [Z; 8];
	t24 = ldj_u32(|j| (t23[j] as *const u8) as *const u8);
	let t25 = add_r(t12, t24);
	let t26 = splat(7u32);
	let t27 = add_r(t25, t26);
	let t28 = splat(!(7u32));
	let t29 = and_r(t27, t28);
	let t30 = splat(488u32);
	let t31 = add_r(t30, t29);
	let t32 = splat(8u32);
	let t33 = mul_r(t32, x1);
	let t34 = add_r(t31, t33);
	let t35 = cat_w(lo(t34), [Z; 8]);
	res = t35;
	return res;
}

/// `names_of`.
#[inline(always)]
unsafe fn b33_ai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [[u8; 56]; 32] {
	let mut x3 = [[0u8; 56]; 32];
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res: [[u8; 56]; 32] = [[0u8; 56]; 32];
	if !any(&live) { return res; }
	let t0 = b50_ai168l_p(l, lid0, live, x0b, x0i, x1);
	x2 = t0;
	let t1 = b51_ai168l_p(l, lid0, live, x0b, x0i, x1);
	let t2 = words8(live);
	for j in 0..32 { if t2[j] != 0 { core::ptr::copy(((t1.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t3 = splat(41u32);
	let t4 = ceq_r(x2, t3);
	let t5 = splat(42u32);
	let t6 = ceq_r(x2, t5);
	let t7 = orr_r(t4, t6);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t7[r]));
	let t9 = iota(0u32);
	let t10 = words8(t9);
	stj_u8(live, t8, |j| (((x3.as_mut_ptr() as *const u8)).wrapping_add((49u64) as usize) as *mut u8).add(t10[j] as usize * 56));
	let t11 = ix_on(live, t9);
	let t12 = ld_u8(((x3.as_mut_ptr() as *const u8)).wrapping_add((49u64) as usize) as *const u8, t11, 56);
	let t13 = tst_r(t12, t12);
	let t14 = bic_r(live, t13);
	let mut t15: [uint32x4_t; 8] = t13;
	if any(&t14) {
		let t16 = splat(51u32);
		let t17 = cge_r(x2, t16);
		let t18 = and_r(t14, t17);
		let mut t19: [uint32x4_t; 8] = t17;
		if any(&t18) {
			let t20 = b52_ai168l_p(l, lid0, t18, x0b, x0i, x1);
			t19 = bsl_r(t18, t20, t19);
		}
		t15 = bsl_r(t14, t19, t15);
	}
	let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t15[r]));
	let t22 = words8(t9);
	stj_u8(live, t21, |j| (((x3.as_mut_ptr() as *const u8)).wrapping_add((48u64) as usize) as *mut u8).add(t22[j] as usize * 56));
	let t23 = b53_ai168lai56_p(l, lid0, live, x0b, x0i, x1, ((x3.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize), 0u32);
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t23[r]));
	let t25 = words8(t9);
	stj_u8(live, t24, |j| (((x3.as_mut_ptr() as *const u8)).wrapping_add((50u64) as usize) as *mut u8).add(t25[j] as usize * 56));
	for j in 0..32 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}


/// `atom_mix`.
#[inline(always)]
unsafe fn b34_lal1_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x1i);
	let t1: u64 = ((x1b) as usize as u64);
	let t2 = splat((t1) as u32);
	let t3 = splat(((t1) >> 32) as u32);
	let t4 = add_r(t2, t0);
	let t5 = clt_r(t4, t2);
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t3[r], Z, t5[r]));
	let t7 = cat_w(lo(t4), t6);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[r], t7[r]));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[(r + 8)], t7[(r + 8)]));
	let t10 = cat_w(t8, t9);
	let t11: u64 = 11400714819323198485u64;
	let t12 = splat((t11) as u32);
	let t13 = splat(((t11) >> 32) as u32);
	let t14 = mulhi_r(lo(t10), t12);
	let t15 = mul_r(lo(t10), t12);
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t14[r], t10[r], t13[r]), t12[r], t10[(r + 8)]));
	let t17 = cat_w(t15, t16);
	x0 = t17;
	let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<29>(x0[r]), vshlq_n_u32::<3>(x0[(r + 8)])));
	let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x0[(r + 8)]));
	let t20 = cat_w(t18, t19);
	let t21: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[r], t20[r]));
	let t22: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[(r + 8)], t20[(r + 8)]));
	let t23 = cat_w(t21, t22);
	res = t23;
	return res;
}

/// `atom_mix`.
#[inline(always)]
unsafe fn b34_lal1_f(l: &Launch, lid0: u32, mut x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x1i);
	let t1: u64 = ((x1b) as usize as u64);
	let t2 = splat((t1) as u32);
	let t3 = splat(((t1) >> 32) as u32);
	let t4 = add_r(t2, t0);
	let t5 = clt_r(t4, t2);
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t3[r], Z, t5[r]));
	let t7 = cat_w(lo(t4), t6);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[r], t7[r]));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[(r + 8)], t7[(r + 8)]));
	let t10 = cat_w(t8, t9);
	let t11: u64 = 11400714819323198485u64;
	let t12 = splat((t11) as u32);
	let t13 = splat(((t11) >> 32) as u32);
	let t14 = mulhi_r(lo(t10), t12);
	let t15 = mul_r(lo(t10), t12);
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t14[r], t10[r], t13[r]), t12[r], t10[(r + 8)]));
	let t17 = cat_w(t15, t16);
	x0 = t17;
	let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<29>(x0[r]), vshlq_n_u32::<3>(x0[(r + 8)])));
	let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x0[(r + 8)]));
	let t20 = cat_w(t18, t19);
	let t21: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[r], t20[r]));
	let t22: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x0[(r + 8)], t20[(r + 8)]));
	let t23 = cat_w(t21, t22);
	res = t23;
	return res;
}

/// `atom_is`.
#[inline(always)]
unsafe fn b35_sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64, x2: *const u8) -> [uint32x4_t; 8] {
    let a0: u32 = (x2.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x4 = [Z; 16];
	let mut x5: u64 = 0;
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b20_sss_p(l, lid0, live, x0, 88u32, 1u32);
	x3 = t0;
	let t1: u64;
	if ((x1) == (0u64)) {
		t1 = 0u64;
	} else {
		let t2 = b48_ss_p(l, lid0, live, x0, (x1).wrapping_sub(1u64));
		t1 = t2;
	}
	let t3 = splat64(t1);
	x4 = t3;
	let t4 = b48_ss_p(l, lid0, live, x0, x1);
	x5 = t4;
	let t5 = splat(a0);
	x6 = t5;
	let mut t6 = live;
	loop {
		// Lanes part: each its own rounds.
		let t7 = b21_sp7p7_p(l, lid0, t6, x2, &mut x6, &mut x7);
		x8 = bsl_r(t6, t7, x8);
		let t8 = [Z; 8];
		let t9 = cne_r(t7, t8);
		let t10 = splat(4294967295u32);
		let t11 = cne_r(x8, t10);
		let t12 = and_r(t9, t11);
		t6 = and_r(t6, t12);
		if !(any(&t6)) { break; }
		x9 = 0u32;
		let mut t13 = t6;
		loop {
			// Lanes part: each its own rounds.
			let t14 = splat(x9);
			let t15 = clt_r(t14, x8);
			t13 = and_r(t13, t15);
			if !(any(&t13)) { break; }
			let t16: u64 = x5;
			let t17 = splat((t16) as u32);
			let t18 = splat(((t16) >> 32) as u32);
			let t19 = lt64_r(lo(x4), hi(x4), t17, t18);
			let t20 = mvn_r(t19);
			let t21: u64 = x3;
			let t22 = splat((t21) as u32);
			let t23 = splat(((t21) >> 32) as u32);
			let t24 = add_r(t22, lo(x4));
			let t25 = clt_r(t24, t22);
			let t26 = adc_r(t23, hi(x4), t25);
			let t27 = cat_w(lo(t24), t26);
			let t28 = cat_w(t13, t13);
			let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t27[r], t28[r]));
			let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t27[(r + 8)], t28[(r + 8)]));
			let t31 = cat_w(t29, t30);
			let t32: u64 = ((a1) as usize as u64);
			let t33 = splat((t32) as u32);
			let t34 = splat(((t32) >> 32) as u32);
			let t35 = add_r(t33, lo(t31));
			let t36 = clt_r(t35, t33);
			let t37 = adc_r(t34, hi(t31), t36);
			let t38 = cat_w(lo(t35), t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40: [uint32x4_t; 8] = hi(t38);
			let t41 = addrs(t39, t40, t13);
			let mut t42 = [Z; 8];
			t42 = ldj_u8(|j| (t41[j] as *const u8) as *const u8);
			let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x9)) & 31) as i32))));
			let t44 = splat(255u32);
			let t45 = and_r(t43, t44);
			let t46 = cne_r(t42, t45);
			let t47 = orr_r(t20, t46);
			let t48 = and_r(t13, t47);
			{
				let t49 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t48, t49, res);
				live = bic_r(live, t48);
			}
			let t50 = and_r(t13, live);
			let t51 = x9;
			x9 = (x9).wrapping_add(1u32);
			let t52: u64 = 1u64;
			let t53 = splat((t52) as u32);
			let t54 = add_r(lo(x4), t53);
			let t55 = clt_r(t54, lo(x4));
			let t56: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t55[r]));
			let t57 = cat_w(lo(t54), t56);
			let t58 = x4;
			x4 = bsl_w(t50, t57, x4);
			t13 = and_r(t13, live);
		}
		t6 = and_r(t6, live);
	}
	if any(&live) {
		let t59 = [Z; 8];
		let t60 = ceq_r(x8, t59);
		let t61: u64 = x5;
		let t62 = splat((t61) as u32);
		let t63 = splat(((t61) >> 32) as u32);
		let t64 = eq64_r(lo(x4), hi(x4), t62, t63);
		let t65 = and_r(t60, t64);
		res = bsl_r(live, t65, res);
		live = bic_r(live, live);
	}
	res
}

/// `atom_is`.
#[inline]
unsafe fn b35_slai32_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 16];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b20_sss_p(l, lid0, live, x0, 88u32, 1u32);
	x3 = t0;
	let t1: u64 = 0u64;
	let t2 = splat((t1) as u32);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x1[r], x1[(r + 8)], t2[r], Z));
	let mut t4 = [Z; 16];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		let t7 = splat64(0u64);
		t4 = bsl_w(t5, t7, t4);
	}
	if any(&t6) {
		let t8: u64 = 1u64;
		let t9 = splat((t8) as u32);
		let t10 = clt_r(lo(x1), t9);
		let t11 = sub_r(lo(x1), t9);
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(x1[(r + 8)], Z, t10[r]));
		let t13 = cat_w(t11, t12);
		let t14: [uint32x4_t; 16];
		let t15 = bits(&t6);
		if t15.count_ones() <= 2 {
			let t16 = words16(t13);
			let mut t17 = [0u32; 64];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = b48_ss_f(l, lid0, x0, ((t16[32 + j] as u64) << 32 | t16[j] as u64));
				let t20: u64 = t19;
				t17[j] = t20 as u32;
				t17[32 + j] = (t20 >> 32) as u32;
			}
			t14 = regs16(t17);
		} else {
			let t21 = b48_sl_p(l, lid0, t6, x0, t13);
			t14 = t21;
		}
		t4 = bsl_w(t6, t14, t4);
	}
	x4 = t4;
	let t22 = b48_sl_p(l, lid0, live, x0, x1);
	x5 = t22;
	let t23 = iota(x2i);
	let t24 = ix_on(live, t23);
	let t25 = ld_u32((x2b).wrapping_add((8u64) as usize) as *const u8, t24, 32);
	x6 = t25;
	let mut t26 = live;
	loop {
		// Lanes part: each its own rounds.
		let t27 = b21_ai32p7p7_p(l, lid0, t26, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t26, t27, x8);
		let t28 = [Z; 8];
		let t29 = cne_r(t27, t28);
		let t30 = splat(4294967295u32);
		let t31 = cne_r(x8, t30);
		let t32 = and_r(t29, t31);
		t26 = and_r(t26, t32);
		if !(any(&t26)) { break; }
		x9 = 0u32;
		let mut t33 = t26;
		loop {
			// Lanes part: each its own rounds.
			let t34 = splat(x9);
			let t35 = clt_r(t34, x8);
			t33 = and_r(t33, t35);
			if !(any(&t33)) { break; }
			let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x4[r], x4[(r + 8)], x5[r], x5[(r + 8)]));
			let t37 = mvn_r(t36);
			let t38: u64 = x3;
			let t39 = splat((t38) as u32);
			let t40 = splat(((t38) >> 32) as u32);
			let t41 = add_r(t39, lo(x4));
			let t42 = clt_r(t41, t39);
			let t43 = adc_r(t40, hi(x4), t42);
			let t44 = cat_w(lo(t41), t43);
			let t45 = cat_w(t33, t33);
			let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t44[r], t45[r]));
			let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t44[(r + 8)], t45[(r + 8)]));
			let t48 = cat_w(t46, t47);
			let t49: u64 = ((a0) as usize as u64);
			let t50 = splat((t49) as u32);
			let t51 = splat(((t49) >> 32) as u32);
			let t52 = add_r(t50, lo(t48));
			let t53 = clt_r(t52, t50);
			let t54 = adc_r(t51, hi(t48), t53);
			let t55 = cat_w(lo(t52), t54);
			let t56: [uint32x4_t; 8] = lo(t55);
			let t57: [uint32x4_t; 8] = hi(t55);
			let t58 = addrs(t56, t57, t33);
			let mut t59 = [Z; 8];
			t59 = ldj_u8(|j| (t58[j] as *const u8) as *const u8);
			let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x9)) & 31) as i32))));
			let t61 = splat(255u32);
			let t62 = and_r(t60, t61);
			let t63 = cne_r(t59, t62);
			let t64 = orr_r(t37, t63);
			let t65 = and_r(t33, t64);
			{
				let t66 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t65, t66, res);
				live = bic_r(live, t65);
			}
			let t67 = and_r(t33, live);
			let t68 = x9;
			x9 = (x9).wrapping_add(1u32);
			let t69: u64 = 1u64;
			let t70 = splat((t69) as u32);
			let t71 = add_r(lo(x4), t70);
			let t72 = clt_r(t71, lo(x4));
			let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t72[r]));
			let t74 = cat_w(lo(t71), t73);
			let t75 = x4;
			x4 = bsl_w(t67, t74, x4);
			t33 = and_r(t33, live);
		}
		t26 = and_r(t26, live);
	}
	if any(&live) {
		let t76 = [Z; 8];
		let t77 = ceq_r(x8, t76);
		let t78: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x4[r], x4[(r + 8)], x5[r], x5[(r + 8)]));
		let t79 = and_r(t77, t78);
		res = bsl_r(live, t79, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_it`.
#[inline(always)]
unsafe fn b36_ai32_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 40]; 32] {
	let mut x1_0 = [Z; 8];
	let mut x1_4 = [Z; 8];
	let mut x1_8 = [Z; 8];
	let mut x1_12 = [Z; 8];
	let mut x1_16 = [Z; 8];
	let mut x1_20 = [Z; 8];
	let mut x1_24 = [Z; 8];
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b as *const u8, t1, 32);
	x1_0 = t2;
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(4) as *const u8, t3, 32);
	x1_4 = t4;
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(8) as *const u8, t5, 32);
	x1_8 = t6;
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x0b.wrapping_add(12) as *const u8, t7, 32);
	x1_12 = t8;
	let t9 = ix_on(live, t0);
	let t10 = ld_u32(x0b.wrapping_add(16) as *const u8, t9, 32);
	x1_16 = t10;
	let t11 = ix_on(live, t0);
	let t12 = ld_u32(x0b.wrapping_add(20) as *const u8, t11, 32);
	x1_20 = t12;
	let t13 = ix_on(live, t0);
	let t14 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t13, 32);
	x1_24 = t14;
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t15 = [[0u8; 40]; 32];
	let t16 = words8(x1_0);
	let t17 = words8(x1_4);
	let t18 = words8(x1_8);
	let t19 = words8(x1_12);
	let t20 = words8(x1_16);
	let t21 = words8(x1_20);
	let t22 = words8(x1_24);
	for j in 0..32 { (t15[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t16[j]); (t15[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t17[j]); (t15[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t18[j]); (t15[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t19[j]); (t15[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t20[j]); (t15[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t21[j]); (t15[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t22[j]); (t15[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t15[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t15[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..32 { { res[j] = (((t15.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `text_byte`.
#[inline]
unsafe fn b37_ai40_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((36u64) as usize) as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t3, 40);
	let t5 = ceq_r(t2, t4);
	let t6 = and_r(live, t5);
	if any(&t6) {
		let t7 = b21_ai40ai40ai40_p(l, lid0, t6, x0b, x0i, (x0b).wrapping_add((24u64) as usize), x0i, (x0b).wrapping_add((28u64) as usize), x0i);
		let t8 = words8(t0);
		stj_u32(t6, t7, |j| ((x0b).wrapping_add((32u64) as usize) as *mut u8).add(t8[j] as usize * 40));
		let t9 = [Z; 8];
		let t10 = words8(t0);
		stj_u32(t6, t9, |j| ((x0b).wrapping_add((36u64) as usize) as *mut u8).add(t10[j] as usize * 40));
		let t11 = ix_on(t6, t0);
		let t12 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t11, 40);
		let t13 = ceq_r(t12, t9);
		let t14 = and_r(t6, t13);
		{
			let t15 = splat(((-1i32) as u32));
			res = bsl_r(t14, t15, res);
			live = bic_r(live, t14);
		}
		let t16 = and_r(t6, live);
		if any(&t16) {
			let t17 = ix_on(t16, t0);
			let t18 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t17, 40);
			let t19 = splat(4294967295u32);
			let t20 = ceq_r(t18, t19);
			let t21 = and_r(t16, t20);
			{
				let t22 = splat(((-2i32) as u32));
				res = bsl_r(t21, t22, res);
				live = bic_r(live, t21);
			}
		}
	}
	if any(&live) {
		let t23 = ix_on(live, t0);
		let t24 = ld_u32((x0b).wrapping_add((28u64) as usize) as *const u8, t23, 40);
		let t25 = ix_on(live, t0);
		let t26 = ld_u32((x0b).wrapping_add((36u64) as usize) as *const u8, t25, 40);
		let t27 = t26;
		let t28 = splat(1u32);
		let t29 = add_r(t26, t28);
		let t30 = words8(t0);
		stj_u32(live, t29, |j| ((x0b).wrapping_add((36u64) as usize) as *mut u8).add(t30[j] as usize * 40));
		let t31 = splat(8u32);
		let t32 = mul_r(t31, t27);
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t24[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t32[r], vdupq_n_u32(31))))));
		let t34 = splat(255u32);
		let t35 = and_r(t33, t34);
		res = bsl_r(live, t35, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_sg_inclusive_sum_total`.
#[inline(always)]
unsafe fn b38_llp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b39_ll_p(l, lid0, live, x0, x1);
	x3 = t0;
	let t1 = b42_ls_p(l, lid0, live, x3, 31u32);
	(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	res = x3;
	return res;
}

/// `ukl_sg_inclusive_sum`.
#[inline(always)]
unsafe fn b39_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b55_ll_p(l, lid0, live, x0, x1);
	res = t0;
	return res;
}


/// `ukl_sg_shuffle`.
#[inline(always)]
unsafe fn b41_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(31u32);
	let t1 = and_r(x1, t0);
	let t2 = bits(&live);
	let t3 = words8(x0);
	let t4 = words8(t1);
	let mut t5 = [0u32; 32];
	for j in 0..32 { let v: u32 = match Some(t4[j] as usize & 31) { Some(s) if (t2 >> s) & 1 != 0 => t3[s], Some(_) if !false => 0, _ => 0 }; t5[j] = v; }
	let t6 = regs8(t5);
	res = t6;
	return res;
}

/// `ukl_sg_shuffle`.
#[inline(always)]
unsafe fn b42_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words8(x0);
	let t2 = splat(((x1) & (31u32)));
	let t3 = words8(t2);
	let mut t4 = [0u32; 32];
	for j in 0..32 { let v: u32 = match Some(t3[j] as usize & 31) { Some(s) if (t0 >> s) & 1 != 0 => t1[s], Some(_) if !false => 0, _ => 0 }; t4[j] = v; }
	let t5 = regs8(t4);
	res = t5;
	return res;
}

/// `text_utf8`.
#[inline(always)]
unsafe fn b43_sai40_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32, x1b: *const u8, x1i: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x0) < (128u32)) {
		let t0 = splat(x0);
		let t1 = iota(x1i);
		let t2 = words8(t1);
		stj_u32(live, t0, |j| (x1b as *mut u8).add(t2[j] as usize * 40));
		res = 1u32;
		return res;
	}
	if ((x0) < (2048u32)) {
		let t3 = splat(((((192u32) | ((x0).wrapping_shr((6u32) as u32)))) | ((((128u32) | (((x0) & (63u32))))).wrapping_shl((8u32) as u32))));
		let t4 = iota(x1i);
		let t5 = words8(t4);
		stj_u32(live, t3, |j| (x1b as *mut u8).add(t5[j] as usize * 40));
		res = 2u32;
		return res;
	}
	if ((x0) < (65536u32)) {
		let t6 = splat(((((((224u32) | ((x0).wrapping_shr((12u32) as u32)))) | ((((128u32) | ((((x0).wrapping_shr((6u32) as u32)) & (63u32))))).wrapping_shl((8u32) as u32)))) | ((((128u32) | (((x0) & (63u32))))).wrapping_shl((16u32) as u32))));
		let t7 = iota(x1i);
		let t8 = words8(t7);
		stj_u32(live, t6, |j| (x1b as *mut u8).add(t8[j] as usize * 40));
		res = 3u32;
		return res;
	}
	let t9 = splat(((((((((240u32) | ((x0).wrapping_shr((18u32) as u32)))) | ((((128u32) | ((((x0).wrapping_shr((12u32) as u32)) & (63u32))))).wrapping_shl((8u32) as u32)))) | ((((128u32) | ((((x0).wrapping_shr((6u32) as u32)) & (63u32))))).wrapping_shl((16u32) as u32)))) | ((((128u32) | (((x0) & (63u32))))).wrapping_shl((24u32) as u32))));
	let t10 = iota(x1i);
	let t11 = words8(t10);
	stj_u32(live, t9, |j| (x1b as *mut u8).add(t11[j] as usize * 40));
	res = 4u32;
	return res;
}

/// `text_utf8`.
#[inline(always)]
unsafe fn b43_sp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32, x1: &mut [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x0) < (128u32)) {
		let t0 = splat(x0);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t0, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		res = 1u32;
		return res;
	}
	if ((x0) < (2048u32)) {
		let t1 = splat(((((192u32) | ((x0).wrapping_shr((6u32) as u32)))) | ((((128u32) | (((x0) & (63u32))))).wrapping_shl((8u32) as u32))));
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		res = 2u32;
		return res;
	}
	if ((x0) < (65536u32)) {
		let t2 = splat(((((((224u32) | ((x0).wrapping_shr((12u32) as u32)))) | ((((128u32) | ((((x0).wrapping_shr((6u32) as u32)) & (63u32))))).wrapping_shl((8u32) as u32)))) | ((((128u32) | (((x0) & (63u32))))).wrapping_shl((16u32) as u32))));
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t2, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		res = 3u32;
		return res;
	}
	let t3 = splat(((((((((240u32) | ((x0).wrapping_shr((18u32) as u32)))) | ((((128u32) | ((((x0).wrapping_shr((12u32) as u32)) & (63u32))))).wrapping_shl((8u32) as u32)))) | ((((128u32) | ((((x0).wrapping_shr((6u32) as u32)) & (63u32))))).wrapping_shl((16u32) as u32)))) | ((((128u32) | (((x0) & (63u32))))).wrapping_shl((24u32) as u32))));
	(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t3, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	res = 4u32;
	return res;
}

/// `text_utf8`.
#[inline(always)]
unsafe fn b43_lp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: &mut [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x0, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		res = 1u32;
		return res;
	}
	let t3 = splat(2048u32);
	let t4 = clt_r(x0, t3);
	let t5 = and_r(t4, live);
	if any(&t5) {
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
		let t7 = splat(192u32);
		let t8 = orr_r(t7, t6);
		let t9 = splat(63u32);
		let t10 = and_r(x0, t9);
		let t11 = orr_r(t0, t10);
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t11[r], vdupq_n_s32(((8u32) & 31) as i32)));
		let t13 = orr_r(t8, t12);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t13, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		res = 2u32;
		return res;
	}
	let t14 = splat(65536u32);
	let t15 = clt_r(x0, t14);
	let t16 = and_r(t15, live);
	if any(&t16) {
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
		let t18 = splat(224u32);
		let t19 = orr_r(t18, t17);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
		let t21 = splat(63u32);
		let t22 = and_r(t20, t21);
		let t23 = orr_r(t0, t22);
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t23[r], vdupq_n_s32(((8u32) & 31) as i32)));
		let t25 = orr_r(t19, t24);
		let t26 = and_r(x0, t21);
		let t27 = orr_r(t0, t26);
		let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t27[r], vdupq_n_s32(((16u32) & 31) as i32)));
		let t29 = orr_r(t25, t28);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t29, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		res = 3u32;
		return res;
	}
	let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((18u32) & 31) as i32))));
	let t31 = splat(240u32);
	let t32 = orr_r(t31, t30);
	let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
	let t34 = splat(63u32);
	let t35 = and_r(t33, t34);
	let t36 = orr_r(t0, t35);
	let t37: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t36[r], vdupq_n_s32(((8u32) & 31) as i32)));
	let t38 = orr_r(t32, t37);
	let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
	let t40 = and_r(t39, t34);
	let t41 = orr_r(t0, t40);
	let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t41[r], vdupq_n_s32(((16u32) & 31) as i32)));
	let t43 = orr_r(t38, t42);
	let t44 = and_r(x0, t34);
	let t45 = orr_r(t0, t44);
	let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t45[r], vdupq_n_s32(((24u32) & 31) as i32)));
	let t47 = orr_r(t43, t46);
	(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t47, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	res = 4u32;
	return res;
}

/// `text_unicode`.
#[inline(always)]
unsafe fn b44_sp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: u32 = (x0.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = splat(a0);
	let t1 = clt_r(x2, t0);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(((123i32) as u32));
	let t5 = ceq_r(t3, t4);
	let t6 = and_r(t1, t5);
	let t7 = and_r(live, t6);
	if any(&t7) {
		let t8 = splat(1u32);
		let t9 = add_r(x2, t8);
		x3 = bsl_r(t7, t9, x3);
		x4 = bsl_r(t7, x3, x4);
		let mut t10 = t7;
		loop {
			let t11 = bits(&t10);
			if t11.count_ones() <= 2 {
				let mut t12 = t11;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = words8(x4);
					let mut x4_j: u32 = t13[j];
					loop {
						let mut t14: bool = ((x4_j) < (a0));
						if t14 {
							t14 = (((((a1.wrapping_add(((x4_j) as u64) as usize) as *const u8).read_unaligned()) as i32)) != (125i32));
						}
						if !(t14) { break; }
						let t15 = x4_j;
						x4_j = (x4_j).wrapping_add(1u32);
					}
					let mut t16 = words8(x4);
					t16[j] = x4_j as u32;
					x4 = regs8(t16);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t17 = clt_r(x4, t0);
			let t18 = ix_on(t10, x4);
			let t19 = ld_u8(a1 as *const u8, t18, 1);
			let t20 = splat(((125i32) as u32));
			let t21 = cne_r(t19, t20);
			let t22 = and_r(t17, t21);
			t10 = and_r(t10, t22);
			if !(any(&t10)) { break; }
			let t23 = and_r(t10, live);
			let t24 = x4;
			x4 = sub_r(x4, t23);
		}
		let t25 = clt_r(x4, t0);
		let mut t26 = [Z; 8];
		let t27 = and_r(t7, t25);
		let t28 = bic_r(t7, t25);
		{
			let t29 = add_r(x4, t8);
			t26 = bsl_r(t27, t29, t26);
		}
		{
			t26 = bsl_r(t28, x4, t26);
		}
		x5 = bsl_r(t7, t26, x5);
	}
	let t30 = bic_r(live, t6);
	if any(&t30) {
		x3 = bsl_r(t30, x2, x3);
		let t31 = b57_slss_p(l, lid0, t30, a1, x2, a0, 4u32);
		x5 = bsl_r(t30, t31, x5);
		x4 = bsl_r(t30, t31, x4);
		let t32 = splat(4294967295u32);
		let t33 = ceq_r(x4, t32);
		let t34 = and_r(t30, t33);
		{
			res = bsl_r(t34, t32, res);
			live = bic_r(live, t34);
		}
	}
	if any(&live) {
		let t35 = b58_sll_p(l, lid0, live, a1, x3, x4);
		x6 = t35;
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t36 = splat(4294967295u32);
		let t37 = ceq_r(x6, t36);
		let t38 = and_r(live, t37);
		{
			res = bsl_r(t38, t36, res);
			live = bic_r(live, t38);
		}
		if any(&live) {
			let t39 = splat(55296u32);
			let t40 = cge_r(x6, t39);
			let t41 = splat(56320u32);
			let t42 = clt_r(x6, t41);
			let t43 = and_r(t40, t42);
			let t44 = splat(1u32);
			let t45 = add_r(x5, t44);
			let t46 = clt_r(t45, t0);
			let t47 = and_r(t43, t46);
			let t48 = ix_on(live, x5);
			let t49 = ld_u8(a1 as *const u8, t48, 1);
			let t50 = splat(((92i32) as u32));
			let t51 = ceq_r(t49, t50);
			let t52 = and_r(t47, t51);
			let t53 = add_r(x5, t44);
			let t54 = ix_on(live, t53);
			let t55 = ld_u8(a1 as *const u8, t54, 1);
			let t56 = splat(((117i32) as u32));
			let t57 = ceq_r(t55, t56);
			let t58 = and_r(t52, t57);
			let t59 = and_r(live, t58);
			if any(&t59) {
				let t60 = splat(2u32);
				let t61 = add_r(x5, t60);
				let t62 = b57_slss_p(l, lid0, t59, a1, t61, a0, 4u32);
				x7 = t62;
				let t63 = ceq_r(x7, t36);
				let mut t64 = [Z; 8];
				let t65 = and_r(t59, t63);
				let t66 = bic_r(t59, t63);
				{
					t64 = bsl_r(t65, t36, t64);
				}
				if any(&t66) {
					let t67 = add_r(x5, t60);
					let t68: [uint32x4_t; 8];
					let t69 = bits(&t66);
					if t69.count_ones() <= 2 {
						let t70 = words8(t67);
						let t71 = words8(x7);
						let mut t72 = [0u32; 32];
						let mut t73 = t69;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = b58_sss_f(l, lid0, a1, t70[j], t71[j]);
							t72[j] = vgetq_lane_u32::<0>(t74[0]);
						}
						t68 = regs8(t72);
					} else {
						let t75 = b58_sll_p(l, lid0, t66, a1, t67, x7);
						t68 = t75;
					}
					t64 = bsl_r(t66, t68, t64);
				}
				x8 = t64;
				let t76 = cge_r(x8, t41);
				let t77 = splat(57344u32);
				let t78 = clt_r(x8, t77);
				let t79 = and_r(t76, t78);
				let t80 = and_r(t59, t79);
				if any(&t80) {
					(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t80, x7, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t81 = sub_r(x6, t39);
					let t82: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t81[r], vdupq_n_s32(((10u32) & 31) as i32)));
					let t83 = splat(65536u32);
					let t84 = add_r(t83, t82);
					let t85 = sub_r(x8, t41);
					let t86 = add_r(t84, t85);
					res = bsl_r(t80, t86, res);
					live = bic_r(live, t80);
				}
			}
			if any(&live) {
				let t87 = b59_l_p(l, lid0, live, x6);
				let mut t88 = [Z; 8];
				let t89 = and_r(live, t87);
				let t90 = bic_r(live, t87);
				{
					t88 = bsl_r(t89, x6, t88);
				}
				{
					t88 = bsl_r(t90, t36, t88);
				}
				res = bsl_r(live, t88, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `text_unicode`.
#[inline(always)]
unsafe fn b44_ai24p7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 24);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 24);
	let t6 = add_r(lo(t5), x2);
	let t7 = clt_r(t6, lo(t5));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t5[(r + 8)], Z, t7[r]));
	let t9 = cat_w(lo(t6), t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11: [uint32x4_t; 8] = hi(t9);
	let t12 = addrs(t10, t11, live);
	let mut t13 = [Z; 8];
	t13 = ldj_u8(|j| (t12[j] as *const u8) as *const u8);
	let t14 = splat(((123i32) as u32));
	let t15 = ceq_r(t13, t14);
	let t16 = and_r(t3, t15);
	let t17 = and_r(live, t16);
	if any(&t17) {
		let t18 = splat(1u32);
		let t19 = add_r(x2, t18);
		x3 = bsl_r(t17, t19, x3);
		x4 = bsl_r(t17, x3, x4);
		let mut t20 = t17;
		loop {
			let t21 = bits(&t20);
			if t21.count_ones() <= 2 {
				let mut t22 = t21;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = words8(x4);
					let mut x4_j: u32 = t23[j];
					loop {
						let mut t24: bool = ((x4_j) < ((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(24))) as usize as u64)) as u64)).wrapping_add(12u64) as *const u32).read_unaligned()));
						if t24 {
							t24 = (((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(24))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((x4_j) as u64) as usize) as *const u8).read_unaligned()) as i32)) != (125i32));
						}
						if !(t24) { break; }
						let t25 = x4_j;
						x4_j = (x4_j).wrapping_add(1u32);
					}
					let mut t26 = words8(x4);
					t26[j] = x4_j as u32;
					x4 = regs8(t26);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t27 = ix_on(t20, t0);
			let t28 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t27, 24);
			let t29 = clt_r(x4, t28);
			let t30 = ix_on(t20, t0);
			let t31 = ld_u64(x0b as *const u8, t30, 24);
			let t32 = add_r(lo(t31), x4);
			let t33 = clt_r(t32, lo(t31));
			let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t31[(r + 8)], Z, t33[r]));
			let t35 = cat_w(lo(t32), t34);
			let t36: [uint32x4_t; 8] = lo(t35);
			let t37: [uint32x4_t; 8] = hi(t35);
			let t38 = addrs(t36, t37, t20);
			let mut t39 = [Z; 8];
			t39 = ldj_u8(|j| (t38[j] as *const u8) as *const u8);
			let t40 = splat(((125i32) as u32));
			let t41 = cne_r(t39, t40);
			let t42 = and_r(t29, t41);
			t20 = and_r(t20, t42);
			if !(any(&t20)) { break; }
			let t43 = and_r(t20, live);
			let t44 = x4;
			x4 = sub_r(x4, t43);
		}
		let t45 = ix_on(t17, t0);
		let t46 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t45, 24);
		let t47 = clt_r(x4, t46);
		let mut t48 = [Z; 8];
		let t49 = and_r(t17, t47);
		let t50 = bic_r(t17, t47);
		{
			let t51 = add_r(x4, t18);
			t48 = bsl_r(t49, t51, t48);
		}
		{
			t48 = bsl_r(t50, x4, t48);
		}
		x5 = bsl_r(t17, t48, x5);
	}
	let t52 = bic_r(live, t16);
	if any(&t52) {
		x3 = bsl_r(t52, x2, x3);
		let t53 = ix_on(t52, t0);
		let t54 = ld_u64(x0b as *const u8, t53, 24);
		let t55 = ix_on(t52, t0);
		let t56 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t55, 24);
		let t57 = b57_llls_p(l, lid0, t52, t54, x2, t56, 4u32);
		x5 = bsl_r(t52, t57, x5);
		x4 = bsl_r(t52, t57, x4);
		let t58 = splat(4294967295u32);
		let t59 = ceq_r(x4, t58);
		let t60 = and_r(t52, t59);
		{
			res = bsl_r(t60, t58, res);
			live = bic_r(live, t60);
		}
	}
	if any(&live) {
		let t61 = ix_on(live, t0);
		let t62 = ld_u64(x0b as *const u8, t61, 24);
		let t63 = b58_lll_p(l, lid0, live, t62, x3, x4);
		x6 = t63;
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t64 = splat(4294967295u32);
		let t65 = ceq_r(x6, t64);
		let t66 = and_r(live, t65);
		{
			res = bsl_r(t66, t64, res);
			live = bic_r(live, t66);
		}
		if any(&live) {
			let t67 = splat(55296u32);
			let t68 = cge_r(x6, t67);
			let t69 = splat(56320u32);
			let t70 = clt_r(x6, t69);
			let t71 = and_r(t68, t70);
			let t72 = splat(1u32);
			let t73 = add_r(x5, t72);
			let t74 = ix_on(live, t0);
			let t75 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t74, 24);
			let t76 = clt_r(t73, t75);
			let t77 = and_r(t71, t76);
			let t78 = ix_on(live, t0);
			let t79 = ld_u64(x0b as *const u8, t78, 24);
			let t80 = add_r(lo(t79), x5);
			let t81 = clt_r(t80, lo(t79));
			let t82: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t79[(r + 8)], Z, t81[r]));
			let t83 = cat_w(lo(t80), t82);
			let t84: [uint32x4_t; 8] = lo(t83);
			let t85: [uint32x4_t; 8] = hi(t83);
			let t86 = addrs(t84, t85, live);
			let mut t87 = [Z; 8];
			t87 = ldj_u8(|j| (t86[j] as *const u8) as *const u8);
			let t88 = splat(((92i32) as u32));
			let t89 = ceq_r(t87, t88);
			let t90 = and_r(t77, t89);
			let t91 = ix_on(live, t0);
			let t92 = ld_u64(x0b as *const u8, t91, 24);
			let t93 = add_r(x5, t72);
			let t94 = add_r(lo(t92), t93);
			let t95 = clt_r(t94, lo(t92));
			let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t92[(r + 8)], Z, t95[r]));
			let t97 = cat_w(lo(t94), t96);
			let t98: [uint32x4_t; 8] = lo(t97);
			let t99: [uint32x4_t; 8] = hi(t97);
			let t100 = addrs(t98, t99, live);
			let mut t101 = [Z; 8];
			t101 = ldj_u8(|j| (t100[j] as *const u8) as *const u8);
			let t102 = splat(((117i32) as u32));
			let t103 = ceq_r(t101, t102);
			let t104 = and_r(t90, t103);
			let t105 = and_r(live, t104);
			if any(&t105) {
				let t106 = ix_on(t105, t0);
				let t107 = ld_u64(x0b as *const u8, t106, 24);
				let t108 = splat(2u32);
				let t109 = add_r(x5, t108);
				let t110 = ix_on(t105, t0);
				let t111 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t110, 24);
				let t112 = b57_llls_p(l, lid0, t105, t107, t109, t111, 4u32);
				x7 = t112;
				let t113 = ceq_r(x7, t64);
				let mut t114 = [Z; 8];
				let t115 = and_r(t105, t113);
				let t116 = bic_r(t105, t113);
				{
					t114 = bsl_r(t115, t64, t114);
				}
				if any(&t116) {
					let t117 = ix_on(t116, t0);
					let t118 = ld_u64(x0b as *const u8, t117, 24);
					let t119 = add_r(x5, t108);
					let t120: [uint32x4_t; 8];
					let t121 = bits(&t116);
					if t121.count_ones() <= 2 {
						let t122 = words16(t118);
						let t123 = words8(t119);
						let t124 = words8(x7);
						let mut t125 = [0u32; 32];
						let mut t126 = t121;
						while t126 != 0 {
							let j = t126.trailing_zeros() as usize;
							t126 &= t126 - 1;
							let t127 = b58_sss_f(l, lid0, (((t122[32 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8), t123[j], t124[j]);
							t125[j] = vgetq_lane_u32::<0>(t127[0]);
						}
						t120 = regs8(t125);
					} else {
						let t128 = b58_lll_p(l, lid0, t116, t118, t119, x7);
						t120 = t128;
					}
					t114 = bsl_r(t116, t120, t114);
				}
				x8 = t114;
				let t129 = cge_r(x8, t69);
				let t130 = splat(57344u32);
				let t131 = clt_r(x8, t130);
				let t132 = and_r(t129, t131);
				let t133 = and_r(t105, t132);
				if any(&t133) {
					(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t133, x7, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t134 = sub_r(x6, t67);
					let t135: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t134[r], vdupq_n_s32(((10u32) & 31) as i32)));
					let t136 = splat(65536u32);
					let t137 = add_r(t136, t135);
					let t138 = sub_r(x8, t69);
					let t139 = add_r(t137, t138);
					res = bsl_r(t133, t139, res);
					live = bic_r(live, t133);
				}
			}
			if any(&live) {
				let t140 = b59_l_p(l, lid0, live, x6);
				let mut t141 = [Z; 8];
				let t142 = and_r(live, t140);
				let t143 = bic_r(live, t140);
				{
					t141 = bsl_r(t142, x6, t141);
				}
				{
					t141 = bsl_r(t143, t64, t141);
				}
				res = bsl_r(live, t141, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `text_unicode`.
#[inline(always)]
unsafe fn b44_ai32p7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 32);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 32);
	let t6 = add_r(lo(t5), x2);
	let t7 = clt_r(t6, lo(t5));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t5[(r + 8)], Z, t7[r]));
	let t9 = cat_w(lo(t6), t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11: [uint32x4_t; 8] = hi(t9);
	let t12 = addrs(t10, t11, live);
	let mut t13 = [Z; 8];
	t13 = ldj_u8(|j| (t12[j] as *const u8) as *const u8);
	let t14 = splat(((123i32) as u32));
	let t15 = ceq_r(t13, t14);
	let t16 = and_r(t3, t15);
	let t17 = and_r(live, t16);
	if any(&t17) {
		let t18 = splat(1u32);
		let t19 = add_r(x2, t18);
		x3 = bsl_r(t17, t19, x3);
		x4 = bsl_r(t17, x3, x4);
		let mut t20 = t17;
		loop {
			let t21 = bits(&t20);
			if t21.count_ones() <= 2 {
				let mut t22 = t21;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = words8(x4);
					let mut x4_j: u32 = t23[j];
					loop {
						let mut t24: bool = ((x4_j) < ((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(12u64) as *const u32).read_unaligned()));
						if t24 {
							t24 = (((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((x4_j) as u64) as usize) as *const u8).read_unaligned()) as i32)) != (125i32));
						}
						if !(t24) { break; }
						let t25 = x4_j;
						x4_j = (x4_j).wrapping_add(1u32);
					}
					let mut t26 = words8(x4);
					t26[j] = x4_j as u32;
					x4 = regs8(t26);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t27 = ix_on(t20, t0);
			let t28 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t27, 32);
			let t29 = clt_r(x4, t28);
			let t30 = ix_on(t20, t0);
			let t31 = ld_u64(x0b as *const u8, t30, 32);
			let t32 = add_r(lo(t31), x4);
			let t33 = clt_r(t32, lo(t31));
			let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t31[(r + 8)], Z, t33[r]));
			let t35 = cat_w(lo(t32), t34);
			let t36: [uint32x4_t; 8] = lo(t35);
			let t37: [uint32x4_t; 8] = hi(t35);
			let t38 = addrs(t36, t37, t20);
			let mut t39 = [Z; 8];
			t39 = ldj_u8(|j| (t38[j] as *const u8) as *const u8);
			let t40 = splat(((125i32) as u32));
			let t41 = cne_r(t39, t40);
			let t42 = and_r(t29, t41);
			t20 = and_r(t20, t42);
			if !(any(&t20)) { break; }
			let t43 = and_r(t20, live);
			let t44 = x4;
			x4 = sub_r(x4, t43);
		}
		let t45 = ix_on(t17, t0);
		let t46 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t45, 32);
		let t47 = clt_r(x4, t46);
		let mut t48 = [Z; 8];
		let t49 = and_r(t17, t47);
		let t50 = bic_r(t17, t47);
		{
			let t51 = add_r(x4, t18);
			t48 = bsl_r(t49, t51, t48);
		}
		{
			t48 = bsl_r(t50, x4, t48);
		}
		x5 = bsl_r(t17, t48, x5);
	}
	let t52 = bic_r(live, t16);
	if any(&t52) {
		x3 = bsl_r(t52, x2, x3);
		let t53 = ix_on(t52, t0);
		let t54 = ld_u64(x0b as *const u8, t53, 32);
		let t55 = ix_on(t52, t0);
		let t56 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t55, 32);
		let t57 = b57_llls_p(l, lid0, t52, t54, x2, t56, 4u32);
		x5 = bsl_r(t52, t57, x5);
		x4 = bsl_r(t52, t57, x4);
		let t58 = splat(4294967295u32);
		let t59 = ceq_r(x4, t58);
		let t60 = and_r(t52, t59);
		{
			res = bsl_r(t60, t58, res);
			live = bic_r(live, t60);
		}
	}
	if any(&live) {
		let t61 = ix_on(live, t0);
		let t62 = ld_u64(x0b as *const u8, t61, 32);
		let t63 = b58_lll_p(l, lid0, live, t62, x3, x4);
		x6 = t63;
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t64 = splat(4294967295u32);
		let t65 = ceq_r(x6, t64);
		let t66 = and_r(live, t65);
		{
			res = bsl_r(t66, t64, res);
			live = bic_r(live, t66);
		}
		if any(&live) {
			let t67 = splat(55296u32);
			let t68 = cge_r(x6, t67);
			let t69 = splat(56320u32);
			let t70 = clt_r(x6, t69);
			let t71 = and_r(t68, t70);
			let t72 = splat(1u32);
			let t73 = add_r(x5, t72);
			let t74 = ix_on(live, t0);
			let t75 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t74, 32);
			let t76 = clt_r(t73, t75);
			let t77 = and_r(t71, t76);
			let t78 = ix_on(live, t0);
			let t79 = ld_u64(x0b as *const u8, t78, 32);
			let t80 = add_r(lo(t79), x5);
			let t81 = clt_r(t80, lo(t79));
			let t82: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t79[(r + 8)], Z, t81[r]));
			let t83 = cat_w(lo(t80), t82);
			let t84: [uint32x4_t; 8] = lo(t83);
			let t85: [uint32x4_t; 8] = hi(t83);
			let t86 = addrs(t84, t85, live);
			let mut t87 = [Z; 8];
			t87 = ldj_u8(|j| (t86[j] as *const u8) as *const u8);
			let t88 = splat(((92i32) as u32));
			let t89 = ceq_r(t87, t88);
			let t90 = and_r(t77, t89);
			let t91 = ix_on(live, t0);
			let t92 = ld_u64(x0b as *const u8, t91, 32);
			let t93 = add_r(x5, t72);
			let t94 = add_r(lo(t92), t93);
			let t95 = clt_r(t94, lo(t92));
			let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t92[(r + 8)], Z, t95[r]));
			let t97 = cat_w(lo(t94), t96);
			let t98: [uint32x4_t; 8] = lo(t97);
			let t99: [uint32x4_t; 8] = hi(t97);
			let t100 = addrs(t98, t99, live);
			let mut t101 = [Z; 8];
			t101 = ldj_u8(|j| (t100[j] as *const u8) as *const u8);
			let t102 = splat(((117i32) as u32));
			let t103 = ceq_r(t101, t102);
			let t104 = and_r(t90, t103);
			let t105 = and_r(live, t104);
			if any(&t105) {
				let t106 = ix_on(t105, t0);
				let t107 = ld_u64(x0b as *const u8, t106, 32);
				let t108 = splat(2u32);
				let t109 = add_r(x5, t108);
				let t110 = ix_on(t105, t0);
				let t111 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t110, 32);
				let t112 = b57_llls_p(l, lid0, t105, t107, t109, t111, 4u32);
				x7 = t112;
				let t113 = ceq_r(x7, t64);
				let mut t114 = [Z; 8];
				let t115 = and_r(t105, t113);
				let t116 = bic_r(t105, t113);
				{
					t114 = bsl_r(t115, t64, t114);
				}
				if any(&t116) {
					let t117 = ix_on(t116, t0);
					let t118 = ld_u64(x0b as *const u8, t117, 32);
					let t119 = add_r(x5, t108);
					let t120: [uint32x4_t; 8];
					let t121 = bits(&t116);
					if t121.count_ones() <= 2 {
						let t122 = words16(t118);
						let t123 = words8(t119);
						let t124 = words8(x7);
						let mut t125 = [0u32; 32];
						let mut t126 = t121;
						while t126 != 0 {
							let j = t126.trailing_zeros() as usize;
							t126 &= t126 - 1;
							let t127 = b58_sss_f(l, lid0, (((t122[32 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8), t123[j], t124[j]);
							t125[j] = vgetq_lane_u32::<0>(t127[0]);
						}
						t120 = regs8(t125);
					} else {
						let t128 = b58_lll_p(l, lid0, t116, t118, t119, x7);
						t120 = t128;
					}
					t114 = bsl_r(t116, t120, t114);
				}
				x8 = t114;
				let t129 = cge_r(x8, t69);
				let t130 = splat(57344u32);
				let t131 = clt_r(x8, t130);
				let t132 = and_r(t129, t131);
				let t133 = and_r(t105, t132);
				if any(&t133) {
					(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t133, x7, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t134 = sub_r(x6, t67);
					let t135: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t134[r], vdupq_n_s32(((10u32) & 31) as i32)));
					let t136 = splat(65536u32);
					let t137 = add_r(t136, t135);
					let t138 = sub_r(x8, t69);
					let t139 = add_r(t137, t138);
					res = bsl_r(t133, t139, res);
					live = bic_r(live, t133);
				}
			}
			if any(&live) {
				let t140 = b59_l_p(l, lid0, live, x6);
				let mut t141 = [Z; 8];
				let t142 = and_r(live, t140);
				let t143 = bic_r(live, t140);
				{
					t141 = bsl_r(t142, x6, t141);
				}
				{
					t141 = bsl_r(t143, t64, t141);
				}
				res = bsl_r(live, t141, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `text_unicode`.
#[inline(always)]
unsafe fn b44_ai40ai40_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 40);
	x2 = t2;
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t4, 40);
	let t6 = clt_r(x2, t5);
	let t7 = ix_on(live, t3);
	let t8 = ld_u64(x0b as *const u8, t7, 40);
	let t9 = add_r(lo(t8), x2);
	let t10 = clt_r(t9, lo(t8));
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t8[(r + 8)], Z, t10[r]));
	let t12 = cat_w(lo(t9), t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14: [uint32x4_t; 8] = hi(t12);
	let t15 = addrs(t13, t14, live);
	let mut t16 = [Z; 8];
	t16 = ldj_u8(|j| (t15[j] as *const u8) as *const u8);
	let t17 = splat(((123i32) as u32));
	let t18 = ceq_r(t16, t17);
	let t19 = and_r(t6, t18);
	let t20 = and_r(live, t19);
	if any(&t20) {
		let t21 = splat(1u32);
		let t22 = add_r(x2, t21);
		x3 = bsl_r(t20, t22, x3);
		x4 = bsl_r(t20, x3, x4);
		let mut t23 = t20;
		loop {
			let t24 = bits(&t23);
			if t24.count_ones() <= 2 {
				let mut t25 = t24;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = words8(x4);
					let mut x4_j: u32 = t26[j];
					loop {
						let mut t27: bool = ((x4_j) < ((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64)) as u64)).wrapping_add(12u64) as *const u32).read_unaligned()));
						if t27 {
							t27 = (((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((x4_j) as u64) as usize) as *const u8).read_unaligned()) as i32)) != (125i32));
						}
						if !(t27) { break; }
						let t28 = x4_j;
						x4_j = (x4_j).wrapping_add(1u32);
					}
					let mut t29 = words8(x4);
					t29[j] = x4_j as u32;
					x4 = regs8(t29);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t30 = ix_on(t23, t3);
			let t31 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t30, 40);
			let t32 = clt_r(x4, t31);
			let t33 = ix_on(t23, t3);
			let t34 = ld_u64(x0b as *const u8, t33, 40);
			let t35 = add_r(lo(t34), x4);
			let t36 = clt_r(t35, lo(t34));
			let t37: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t34[(r + 8)], Z, t36[r]));
			let t38 = cat_w(lo(t35), t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40: [uint32x4_t; 8] = hi(t38);
			let t41 = addrs(t39, t40, t23);
			let mut t42 = [Z; 8];
			t42 = ldj_u8(|j| (t41[j] as *const u8) as *const u8);
			let t43 = splat(((125i32) as u32));
			let t44 = cne_r(t42, t43);
			let t45 = and_r(t32, t44);
			t23 = and_r(t23, t45);
			if !(any(&t23)) { break; }
			let t46 = and_r(t23, live);
			let t47 = x4;
			x4 = sub_r(x4, t46);
		}
		let t48 = ix_on(t20, t3);
		let t49 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t48, 40);
		let t50 = clt_r(x4, t49);
		let mut t51 = [Z; 8];
		let t52 = and_r(t20, t50);
		let t53 = bic_r(t20, t50);
		{
			let t54 = add_r(x4, t21);
			t51 = bsl_r(t52, t54, t51);
		}
		{
			t51 = bsl_r(t53, x4, t51);
		}
		x5 = bsl_r(t20, t51, x5);
	}
	let t55 = bic_r(live, t19);
	if any(&t55) {
		x3 = bsl_r(t55, x2, x3);
		let t56 = ix_on(t55, t3);
		let t57 = ld_u64(x0b as *const u8, t56, 40);
		let t58 = ix_on(t55, t3);
		let t59 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t58, 40);
		let t60 = b57_llls_p(l, lid0, t55, t57, x2, t59, 4u32);
		x5 = bsl_r(t55, t60, x5);
		x4 = bsl_r(t55, t60, x4);
		let t61 = splat(4294967295u32);
		let t62 = ceq_r(x4, t61);
		let t63 = and_r(t55, t62);
		{
			res = bsl_r(t63, t61, res);
			live = bic_r(live, t63);
		}
	}
	if any(&live) {
		let t64 = ix_on(live, t3);
		let t65 = ld_u64(x0b as *const u8, t64, 40);
		let t66 = b58_lll_p(l, lid0, live, t65, x3, x4);
		x6 = t66;
		let t67 = words8(t0);
		stj_u32(live, x5, |j| (x1b as *mut u8).add(t67[j] as usize * 40));
		let t68 = splat(4294967295u32);
		let t69 = ceq_r(x6, t68);
		let t70 = and_r(live, t69);
		{
			res = bsl_r(t70, t68, res);
			live = bic_r(live, t70);
		}
		if any(&live) {
			let t71 = splat(55296u32);
			let t72 = cge_r(x6, t71);
			let t73 = splat(56320u32);
			let t74 = clt_r(x6, t73);
			let t75 = and_r(t72, t74);
			let t76 = splat(1u32);
			let t77 = add_r(x5, t76);
			let t78 = ix_on(live, t3);
			let t79 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t78, 40);
			let t80 = clt_r(t77, t79);
			let t81 = and_r(t75, t80);
			let t82 = ix_on(live, t3);
			let t83 = ld_u64(x0b as *const u8, t82, 40);
			let t84 = add_r(lo(t83), x5);
			let t85 = clt_r(t84, lo(t83));
			let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t83[(r + 8)], Z, t85[r]));
			let t87 = cat_w(lo(t84), t86);
			let t88: [uint32x4_t; 8] = lo(t87);
			let t89: [uint32x4_t; 8] = hi(t87);
			let t90 = addrs(t88, t89, live);
			let mut t91 = [Z; 8];
			t91 = ldj_u8(|j| (t90[j] as *const u8) as *const u8);
			let t92 = splat(((92i32) as u32));
			let t93 = ceq_r(t91, t92);
			let t94 = and_r(t81, t93);
			let t95 = ix_on(live, t3);
			let t96 = ld_u64(x0b as *const u8, t95, 40);
			let t97 = add_r(x5, t76);
			let t98 = add_r(lo(t96), t97);
			let t99 = clt_r(t98, lo(t96));
			let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t96[(r + 8)], Z, t99[r]));
			let t101 = cat_w(lo(t98), t100);
			let t102: [uint32x4_t; 8] = lo(t101);
			let t103: [uint32x4_t; 8] = hi(t101);
			let t104 = addrs(t102, t103, live);
			let mut t105 = [Z; 8];
			t105 = ldj_u8(|j| (t104[j] as *const u8) as *const u8);
			let t106 = splat(((117i32) as u32));
			let t107 = ceq_r(t105, t106);
			let t108 = and_r(t94, t107);
			let t109 = and_r(live, t108);
			if any(&t109) {
				let t110 = ix_on(t109, t3);
				let t111 = ld_u64(x0b as *const u8, t110, 40);
				let t112 = splat(2u32);
				let t113 = add_r(x5, t112);
				let t114 = ix_on(t109, t3);
				let t115 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t114, 40);
				let t116 = b57_llls_p(l, lid0, t109, t111, t113, t115, 4u32);
				x7 = t116;
				let t117 = ceq_r(x7, t68);
				let mut t118 = [Z; 8];
				let t119 = and_r(t109, t117);
				let t120 = bic_r(t109, t117);
				{
					t118 = bsl_r(t119, t68, t118);
				}
				if any(&t120) {
					let t121 = ix_on(t120, t3);
					let t122 = ld_u64(x0b as *const u8, t121, 40);
					let t123 = add_r(x5, t112);
					let t124: [uint32x4_t; 8];
					let t125 = bits(&t120);
					if t125.count_ones() <= 2 {
						let t126 = words16(t122);
						let t127 = words8(t123);
						let t128 = words8(x7);
						let mut t129 = [0u32; 32];
						let mut t130 = t125;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = b58_sss_f(l, lid0, (((t126[32 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8), t127[j], t128[j]);
							t129[j] = vgetq_lane_u32::<0>(t131[0]);
						}
						t124 = regs8(t129);
					} else {
						let t132 = b58_lll_p(l, lid0, t120, t122, t123, x7);
						t124 = t132;
					}
					t118 = bsl_r(t120, t124, t118);
				}
				x8 = t118;
				let t133 = cge_r(x8, t73);
				let t134 = splat(57344u32);
				let t135 = clt_r(x8, t134);
				let t136 = and_r(t133, t135);
				let t137 = and_r(t109, t136);
				if any(&t137) {
					let t138 = words8(t0);
					stj_u32(t137, x7, |j| (x1b as *mut u8).add(t138[j] as usize * 40));
					let t139 = sub_r(x6, t71);
					let t140: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t139[r], vdupq_n_s32(((10u32) & 31) as i32)));
					let t141 = splat(65536u32);
					let t142 = add_r(t141, t140);
					let t143 = sub_r(x8, t73);
					let t144 = add_r(t142, t143);
					res = bsl_r(t137, t144, res);
					live = bic_r(live, t137);
				}
			}
			if any(&live) {
				let t145 = b59_l_p(l, lid0, live, x6);
				let mut t146 = [Z; 8];
				let t147 = and_r(live, t145);
				let t148 = bic_r(live, t145);
				{
					t146 = bsl_r(t147, x6, t146);
				}
				{
					t146 = bsl_r(t148, t68, t146);
				}
				res = bsl_r(live, t146, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `text_utf8`.
#[inline(always)]
unsafe fn b45_ss_f(l: &Launch, lid0: u32, x0: u32, x1: *const u8) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	if ((x0) < (128u32)) {
		(x1 as *mut u32).write_unaligned(x0);
		let t0 = splat(1u32);
		res = t0;
		return res;
	}
	if any(&live) {
		if ((x0) < (2048u32)) {
			if any(&live) { (x1 as *mut u32).write_unaligned(((((192u32) | ((x0).wrapping_shr((6u32) as u32)))) | ((((128u32) | (((x0) & (63u32))))).wrapping_shl((8u32) as u32)))); }
			let t1 = splat(2u32);
			res = bsl_r(live, t1, res);
			live = bic_r(live, live);
		}
		if any(&live) {
			if ((x0) < (65536u32)) {
				if any(&live) { (x1 as *mut u32).write_unaligned(((((((224u32) | ((x0).wrapping_shr((12u32) as u32)))) | ((((128u32) | ((((x0).wrapping_shr((6u32) as u32)) & (63u32))))).wrapping_shl((8u32) as u32)))) | ((((128u32) | (((x0) & (63u32))))).wrapping_shl((16u32) as u32)))); }
				let t2 = splat(3u32);
				res = bsl_r(live, t2, res);
				live = bic_r(live, live);
			}
			if any(&live) {
				if any(&live) { (x1 as *mut u32).write_unaligned(((((((((240u32) | ((x0).wrapping_shr((18u32) as u32)))) | ((((128u32) | ((((x0).wrapping_shr((12u32) as u32)) & (63u32))))).wrapping_shl((8u32) as u32)))) | ((((128u32) | ((((x0).wrapping_shr((6u32) as u32)) & (63u32))))).wrapping_shl((16u32) as u32)))) | ((((128u32) | (((x0) & (63u32))))).wrapping_shl((24u32) as u32)))); }
				let t3 = splat(4u32);
				res = bsl_r(live, t3, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `text_utf8`.
#[inline(always)]
unsafe fn b45_lai40_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1b: *const u8, x1i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		let t3 = iota(x1i);
		let t4 = words8(t3);
		stj_u32(t2, x0, |j| (x1b as *mut u8).add(t4[j] as usize * 40));
		let t5 = splat(1u32);
		res = bsl_r(t2, t5, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t6 = splat(2048u32);
		let t7 = clt_r(x0, t6);
		let t8 = and_r(live, t7);
		if any(&t8) {
			let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
			let t10 = splat(192u32);
			let t11 = orr_r(t10, t9);
			let t12 = splat(63u32);
			let t13 = and_r(x0, t12);
			let t14 = orr_r(t0, t13);
			let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t14[r], vdupq_n_s32(((8u32) & 31) as i32)));
			let t16 = orr_r(t11, t15);
			let t17 = iota(x1i);
			let t18 = words8(t17);
			stj_u32(t8, t16, |j| (x1b as *mut u8).add(t18[j] as usize * 40));
			let t19 = splat(2u32);
			res = bsl_r(t8, t19, res);
			live = bic_r(live, t8);
		}
		if any(&live) {
			let t20 = splat(65536u32);
			let t21 = clt_r(x0, t20);
			let t22 = and_r(live, t21);
			if any(&t22) {
				let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
				let t24 = splat(224u32);
				let t25 = orr_r(t24, t23);
				let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
				let t27 = splat(63u32);
				let t28 = and_r(t26, t27);
				let t29 = orr_r(t0, t28);
				let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(((8u32) & 31) as i32)));
				let t31 = orr_r(t25, t30);
				let t32 = and_r(x0, t27);
				let t33 = orr_r(t0, t32);
				let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t33[r], vdupq_n_s32(((16u32) & 31) as i32)));
				let t35 = orr_r(t31, t34);
				let t36 = iota(x1i);
				let t37 = words8(t36);
				stj_u32(t22, t35, |j| (x1b as *mut u8).add(t37[j] as usize * 40));
				let t38 = splat(3u32);
				res = bsl_r(t22, t38, res);
				live = bic_r(live, t22);
			}
			if any(&live) {
				let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((18u32) & 31) as i32))));
				let t40 = splat(240u32);
				let t41 = orr_r(t40, t39);
				let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
				let t43 = splat(63u32);
				let t44 = and_r(t42, t43);
				let t45 = orr_r(t0, t44);
				let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t45[r], vdupq_n_s32(((8u32) & 31) as i32)));
				let t47 = orr_r(t41, t46);
				let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
				let t49 = and_r(t48, t43);
				let t50 = orr_r(t0, t49);
				let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t50[r], vdupq_n_s32(((16u32) & 31) as i32)));
				let t52 = orr_r(t47, t51);
				let t53 = and_r(x0, t43);
				let t54 = orr_r(t0, t53);
				let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t54[r], vdupq_n_s32(((24u32) & 31) as i32)));
				let t56 = orr_r(t52, t55);
				let t57 = iota(x1i);
				let t58 = words8(t57);
				stj_u32(live, t56, |j| (x1b as *mut u8).add(t58[j] as usize * 40));
				let t59 = splat(4u32);
				res = bsl_r(live, t59, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `text_utf8`.
#[inline(always)]
unsafe fn b45_lp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t2, x0, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5 = clt_r(x0, t4);
		let t6 = and_r(live, t5);
		if any(&t6) {
			let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
			let t8 = splat(192u32);
			let t9 = orr_r(t8, t7);
			let t10 = splat(63u32);
			let t11 = and_r(x0, t10);
			let t12 = orr_r(t0, t11);
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32(((8u32) & 31) as i32)));
			let t14 = orr_r(t9, t13);
			(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t6, t14, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t15 = splat(2u32);
			res = bsl_r(t6, t15, res);
			live = bic_r(live, t6);
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17 = clt_r(x0, t16);
			let t18 = and_r(live, t17);
			if any(&t18) {
				let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
				let t20 = splat(224u32);
				let t21 = orr_r(t20, t19);
				let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
				let t23 = splat(63u32);
				let t24 = and_r(t22, t23);
				let t25 = orr_r(t0, t24);
				let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32(((8u32) & 31) as i32)));
				let t27 = orr_r(t21, t26);
				let t28 = and_r(x0, t23);
				let t29 = orr_r(t0, t28);
				let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(((16u32) & 31) as i32)));
				let t31 = orr_r(t27, t30);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t18, t31, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t32 = splat(3u32);
				res = bsl_r(t18, t32, res);
				live = bic_r(live, t18);
			}
			if any(&live) {
				let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((18u32) & 31) as i32))));
				let t34 = splat(240u32);
				let t35 = orr_r(t34, t33);
				let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
				let t37 = splat(63u32);
				let t38 = and_r(t36, t37);
				let t39 = orr_r(t0, t38);
				let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32(((8u32) & 31) as i32)));
				let t41 = orr_r(t35, t40);
				let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
				let t43 = and_r(t42, t37);
				let t44 = orr_r(t0, t43);
				let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32(((16u32) & 31) as i32)));
				let t46 = orr_r(t41, t45);
				let t47 = and_r(x0, t37);
				let t48 = orr_r(t0, t47);
				let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32(((24u32) & 31) as i32)));
				let t50 = orr_r(t46, t49);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t50, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `ukl_sg_sum`.
#[inline(always)]
unsafe fn b46_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = b60_l_p(l, lid0, live, x0);
	res = t0;
	return res;
}


/// `atoms_end`.
#[inline(always)]
unsafe fn b48_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64) -> u64 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0 = b20_sss_p(l, lid0, live, x0, 64u32, 8u32);
	res = (a0.wrapping_add((t0).wrapping_add((8u64).wrapping_mul(x1)) as usize) as *const u64).read_unaligned();
	return res;
}

/// `atoms_end`.
#[inline(always)]
unsafe fn b48_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64) -> u64 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	let t0 = b20_sss_f(l, lid0, x0, 64u32, 8u32);
	res = (a0.wrapping_add((t0).wrapping_add((8u64).wrapping_mul(x1)) as usize) as *const u64).read_unaligned();
	return res;
}

/// `atoms_end`.
#[inline(always)]
unsafe fn b48_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b20_sss_p(l, lid0, live, x0, 64u32, 8u32);
	let t1: u64 = 8u64;
	let t2 = splat((t1) as u32);
	let t3 = mulhi_r(t2, lo(x1));
	let t4 = mul_r(t2, lo(x1));
	let t5 = mla_r(t3, t2, hi(x1));
	let t6 = cat_w(t4, t5);
	let t7: u64 = t0;
	let t8 = splat((t7) as u32);
	let t9 = splat(((t7) >> 32) as u32);
	let t10 = add_r(t8, lo(t6));
	let t11 = clt_r(t10, t8);
	let t12 = adc_r(t9, hi(t6), t11);
	let t13 = cat_w(lo(t10), t12);
	let t14 = cat_w(live, live);
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t13[r], t14[r]));
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t13[(r + 8)], t14[(r + 8)]));
	let t17 = cat_w(t15, t16);
	let t18: u64 = ((a0) as usize as u64);
	let t19 = splat((t18) as u32);
	let t20 = splat(((t18) >> 32) as u32);
	let t21 = add_r(t19, lo(t17));
	let t22 = clt_r(t21, t19);
	let t23 = adc_r(t20, hi(t17), t22);
	let t24 = cat_w(lo(t21), t23);
	let t25: [uint32x4_t; 8] = lo(t24);
	let t26: [uint32x4_t; 8] = hi(t24);
	let t27 = addrs(t25, t26, live);
	let mut t28 = [Z; 16];
	t28 = ldj_u64(|j| (t27[j] as *const u8) as *const u8);
	res = t28;
	return res;
}

/// `text_unicode`.
#[inline(always)]
unsafe fn b49_ai24p7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 24);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 24);
	let t6 = add_r(lo(t5), x2);
	let t7 = clt_r(t6, lo(t5));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t5[(r + 8)], Z, t7[r]));
	let t9 = cat_w(lo(t6), t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11: [uint32x4_t; 8] = hi(t9);
	let t12 = addrs(t10, t11, live);
	let mut t13 = [Z; 8];
	t13 = ldj_u8(|j| (t12[j] as *const u8) as *const u8);
	let t14 = splat(((123i32) as u32));
	let t15 = ceq_r(t13, t14);
	let t16 = and_r(t3, t15);
	let t17 = and_r(t16, live);
	if any(&t17) {
		let t18 = splat(1u32);
		let t19 = add_r(x2, t18);
		x3 = t19;
		x4 = x3;
		loop {
			// Rounds of one condition: every lane goes on.
			let t20 = ix_on(live, t0);
			let t21 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t20, 24);
			let t22 = clt_r(x4, t21);
			let t23 = ix_on(live, t0);
			let t24 = ld_u64(x0b as *const u8, t23, 24);
			let t25 = add_r(lo(t24), x4);
			let t26 = clt_r(t25, lo(t24));
			let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t24[(r + 8)], Z, t26[r]));
			let t28 = cat_w(lo(t25), t27);
			let t29: [uint32x4_t; 8] = lo(t28);
			let t30: [uint32x4_t; 8] = hi(t28);
			let t31 = addrs(t29, t30, live);
			let mut t32 = [Z; 8];
			t32 = ldj_u8(|j| (t31[j] as *const u8) as *const u8);
			let t33 = splat(((125i32) as u32));
			let t34 = cne_r(t32, t33);
			let t35 = and_r(t22, t34);
			let t36 = and_r(t35, live);
			if !(any(&t36)) { break; }
			let t37 = add_r(x4, t18);
			let t38 = x4;
			x4 = t37;
		}
		let t39 = ix_on(live, t0);
		let t40 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t39, 24);
		let t41 = clt_r(x4, t40);
		let mut t42 = [Z; 8];
		let t43 = and_r(live, t41);
		let t44 = bic_r(live, t41);
		{
			let t45 = add_r(x4, t18);
			t42 = bsl_r(t43, t45, t42);
		}
		{
			t42 = bsl_r(t44, x4, t42);
		}
		x5 = t42;
	} else {
		x3 = x2;
		let t46 = ix_on(live, t0);
		let t47 = ld_u64(x0b as *const u8, t46, 24);
		let t48 = ix_on(live, t0);
		let t49 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t48, 24);
		let t50 = b62_llls_p(l, lid0, live, t47, x2, t49, 4u32);
		x5 = t50;
		x4 = t50;
		let t51 = splat(4294967295u32);
		let t52 = ceq_r(x4, t51);
		let t53 = and_r(t52, live);
		if any(&t53) {
			res = t51;
			return res;
		}
	}
	let t54 = ix_on(live, t0);
	let t55 = ld_u64(x0b as *const u8, t54, 24);
	let t56 = b63_lll_p(l, lid0, live, t55, x3, x4);
	x6 = t56;
	(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t57 = splat(4294967295u32);
	let t58 = ceq_r(x6, t57);
	let t59 = and_r(t58, live);
	if any(&t59) {
		res = t57;
		return res;
	}
	let t60 = splat(55296u32);
	let t61 = cge_r(x6, t60);
	let t62 = splat(56320u32);
	let t63 = clt_r(x6, t62);
	let t64 = and_r(t61, t63);
	let t65 = splat(1u32);
	let t66 = add_r(x5, t65);
	let t67 = ix_on(live, t0);
	let t68 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t67, 24);
	let t69 = clt_r(t66, t68);
	let t70 = and_r(t64, t69);
	let t71 = ix_on(live, t0);
	let t72 = ld_u64(x0b as *const u8, t71, 24);
	let t73 = add_r(lo(t72), x5);
	let t74 = clt_r(t73, lo(t72));
	let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t72[(r + 8)], Z, t74[r]));
	let t76 = cat_w(lo(t73), t75);
	let t77: [uint32x4_t; 8] = lo(t76);
	let t78: [uint32x4_t; 8] = hi(t76);
	let t79 = addrs(t77, t78, live);
	let mut t80 = [Z; 8];
	t80 = ldj_u8(|j| (t79[j] as *const u8) as *const u8);
	let t81 = splat(((92i32) as u32));
	let t82 = ceq_r(t80, t81);
	let t83 = and_r(t70, t82);
	let t84 = ix_on(live, t0);
	let t85 = ld_u64(x0b as *const u8, t84, 24);
	let t86 = add_r(x5, t65);
	let t87 = add_r(lo(t85), t86);
	let t88 = clt_r(t87, lo(t85));
	let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t85[(r + 8)], Z, t88[r]));
	let t90 = cat_w(lo(t87), t89);
	let t91: [uint32x4_t; 8] = lo(t90);
	let t92: [uint32x4_t; 8] = hi(t90);
	let t93 = addrs(t91, t92, live);
	let mut t94 = [Z; 8];
	t94 = ldj_u8(|j| (t93[j] as *const u8) as *const u8);
	let t95 = splat(((117i32) as u32));
	let t96 = ceq_r(t94, t95);
	let t97 = and_r(t83, t96);
	let t98 = and_r(t97, live);
	if any(&t98) {
		let t99 = ix_on(live, t0);
		let t100 = ld_u64(x0b as *const u8, t99, 24);
		let t101 = splat(2u32);
		let t102 = add_r(x5, t101);
		let t103 = ix_on(live, t0);
		let t104 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t103, 24);
		let t105 = b62_llls_p(l, lid0, live, t100, t102, t104, 4u32);
		x7 = t105;
		let t106 = ceq_r(x7, t57);
		let mut t107 = [Z; 8];
		let t108 = and_r(live, t106);
		let t109 = bic_r(live, t106);
		{
			t107 = bsl_r(t108, t57, t107);
		}
		if any(&t109) {
			let t110 = ix_on(t109, t0);
			let t111 = ld_u64(x0b as *const u8, t110, 24);
			let t112 = add_r(x5, t101);
			let t113: [uint32x4_t; 8];
			let t114 = bits(&t109);
			if t114.count_ones() <= 2 {
				let t115 = words16(t111);
				let t116 = words8(t112);
				let t117 = words8(x7);
				let mut t118 = [0u32; 32];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = b63_sss_f(l, lid0, (((t115[32 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8), t116[j], t117[j]);
					t118[j] = vgetq_lane_u32::<0>(t120[0]);
				}
				t113 = regs8(t118);
			} else {
				let t121 = b63_lll_p(l, lid0, t109, t111, t112, x7);
				t113 = t121;
			}
			t107 = bsl_r(t109, t113, t107);
		}
		x8 = t107;
		let t122 = cge_r(x8, t62);
		let t123 = splat(57344u32);
		let t124 = clt_r(x8, t123);
		let t125 = and_r(t122, t124);
		let t126 = and_r(t125, live);
		if any(&t126) {
			(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x7, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t127 = sub_r(x6, t60);
			let t128: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t127[r], vdupq_n_s32(((10u32) & 31) as i32)));
			let t129 = splat(65536u32);
			let t130 = add_r(t129, t128);
			let t131 = sub_r(x8, t62);
			let t132 = add_r(t130, t131);
			res = t132;
			return res;
		}
	}
	let t133 = b59_l_p(l, lid0, live, x6);
	let mut t134 = [Z; 8];
	let t135 = and_r(live, t133);
	let t136 = bic_r(live, t133);
	{
		t134 = bsl_r(t135, x6, t134);
	}
	{
		t134 = bsl_r(t136, t57, t134);
	}
	res = t134;
	return res;
}

/// `rr_kind`.
#[inline(always)]
unsafe fn b50_ai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b65_ai168l_p(l, lid0, live, x0b, x0i, x1);
	let t1 = splat(65535u32);
	let t2 = and_r(t0, t1);
	res = t2;
	return res;
}

/// `rr_text`.
#[inline]
unsafe fn b51_ai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x2_0 = [Z; 16];
	let mut x2_8 = [Z; 8];
	let mut x2_12 = [Z; 8];
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	let t0 = splat64((((0usize as *const u8)) as usize as u64));
	x2_0 = t0;
	let t1: [uint32x4_t; 8] = lo(x2_0);
	let t2: [uint32x4_t; 8] = hi(x2_0);
	let t3 = addrs(t1, t2, live);
	let t4 = [Z; 8];
	x2_8 = t4;
	x2_12 = t4;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t5 = iota(x0i);
	let t6 = ix_on(live, t5);
	let t7 = ld_u64(x0b as *const u8, t6, 168);
	x2_0 = t7;
	let t8: [uint32x4_t; 8] = lo(x2_0);
	let t9: [uint32x4_t; 8] = hi(x2_0);
	let t10 = addrs(t8, t9, live);
	let t11 = ix_on(live, t5);
	let t12 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t11, 168);
	let t13 = b66_lai168l_p(l, lid0, live, t12, (x0b).wrapping_add((32u64) as usize), x0i, x1);
	x2_8 = t13;
	let t14 = ix_on(live, t5);
	let t15 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t14, 168);
	let t16 = b67_lai168l_p(l, lid0, live, t15, (x0b).wrapping_add((32u64) as usize), x0i, x1);
	x2_12 = t16;
	x2_16 = ((0i32) != 0);
	let mut t17 = [[0u8; 24]; 32];
	let t18 = words16(x2_0);
	let t19 = words8(x2_8);
	let t20 = words8(x2_12);
	for j in 0..32 { (t17[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t18[32 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8)); (t17[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t19[j]); (t17[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t20[j]); (t17[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t17[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t17[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t17[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `rr_leaf`.
#[inline(always)]
unsafe fn b52_ai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b68_ai168l_p(l, lid0, live, x0b, x0i, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = iota(x0i);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t5, 168);
		let t7 = b69_lai168l_p(l, lid0, t2, t6, (x0b).wrapping_add((32u64) as usize), x0i, x1);
		let t8 = splat(4294967295u32);
		let t9 = ceq_r(t7, t8);
		t3 = bsl_r(t2, t9, t3);
	}
	res = t3;
	return res;
}

/// `rr_string`.
#[inline]
unsafe fn b53_ai168lai56_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x3_0 = [Z; 16];
	let mut x4_0 = [Z; 16];
	let mut x3_8 = [Z; 8];
	let mut x4_8 = [Z; 8];
	let mut x3_12 = [Z; 8];
	let mut x4_12 = [Z; 8];
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b51_ai168l_p(l, lid0, live, x0b, x0i, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	x3_0 = t3;
	let t4: [uint32x4_t; 8] = lo(x3_0);
	let t5: [uint32x4_t; 8] = hi(x3_0);
	let t6 = addrs(t4, t5, live);
	let t7 = ix_on(live, t1);
	let t8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t7, 24);
	x3_8 = t8;
	let t9 = ix_on(live, t1);
	let t10 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t9, 24);
	x3_12 = t10;
	let t11 = b50_ai168l_p(l, lid0, live, x0b, x0i, x1);
	let t12 = splat(46u32);
	let t13 = cne_r(t11, t12);
	let t14 = sub_r(x3_12, x3_8);
	let t15 = splat(2u32);
	let t16 = clt_r(t14, t15);
	let t17 = orr_r(t13, t16);
	let t18 = add_r(lo(x3_0), x3_8);
	let t19 = clt_r(t18, lo(x3_0));
	let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3_0[(r + 8)], Z, t19[r]));
	let t21 = cat_w(lo(t18), t20);
	let t22: [uint32x4_t; 8] = lo(t21);
	let t23: [uint32x4_t; 8] = hi(t21);
	let t24 = addrs(t22, t23, live);
	let mut t25 = [Z; 8];
	t25 = ldj_u8(|j| (t24[j] as *const u8) as *const u8);
	let t26 = splat(((34i32) as u32));
	let t27 = cne_r(t25, t26);
	let t28 = orr_r(t17, t27);
	let t29 = splat(1u32);
	let t30 = sub_r(x3_12, t29);
	let t31 = add_r(lo(x3_0), t30);
	let t32 = clt_r(t31, lo(x3_0));
	let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3_0[(r + 8)], Z, t32[r]));
	let t34 = cat_w(lo(t31), t33);
	let t35: [uint32x4_t; 8] = lo(t34);
	let t36: [uint32x4_t; 8] = hi(t34);
	let t37 = addrs(t35, t36, live);
	let mut t38 = [Z; 8];
	t38 = ldj_u8(|j| (t37[j] as *const u8) as *const u8);
	let t39 = cne_r(t38, t26);
	let t40 = orr_r(t28, t39);
	let t41 = and_r(live, t40);
	{
		let t42 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t41, t42, res);
		live = bic_r(live, t41);
	}
	if any(&live) {
		let t43 = splat64((((0usize as *const u8)) as usize as u64));
		x4_0 = t43;
		let t44: [uint32x4_t; 8] = lo(x4_0);
		let t45: [uint32x4_t; 8] = hi(x4_0);
		let t46 = addrs(t44, t45, live);
		let t47 = [Z; 8];
		x4_8 = t47;
		x4_12 = t47;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t48: [uint32x4_t; 8] = lo(x4_0);
		let t49: [uint32x4_t; 8] = hi(x4_0);
		let t50 = addrs(t48, t49, live);
		let t51 = add_r(x3_8, t29);
		x4_8 = t51;
		let t52 = sub_r(x3_12, t29);
		x4_12 = t52;
		x4_16 = ((1i32) != 0);
		let t53 = iota(x2i);
		let t54 = words8(t53);
		stj_u64(live, x4_0, |j| (x2b as *mut u8).add(t54[j] as usize * 56));
		let t55 = words8(t53);
		stj_u32(live, x4_8, |j| (x2b.wrapping_add(8) as *mut u8).add(t55[j] as usize * 56));
		let t56 = words8(t53);
		stj_u32(live, x4_12, |j| (x2b.wrapping_add(12) as *mut u8).add(t56[j] as usize * 56));
		let t57 = splat(if x4_16 { 1 } else { 0 });
		let t58 = words8(t53);
		stj_u8(live, t57, |j| (x2b.wrapping_add(16) as *mut u8).add(t58[j] as usize * 56));
		let t59 = splat(((x4_17) as u32));
		let t60 = words8(t53);
		stj_u8(live, t59, |j| (x2b.wrapping_add(17) as *mut u8).add(t60[j] as usize * 56));
		let t61 = splat(((x4_18) as u32));
		let t62 = words8(t53);
		stj_u16(live, t61, |j| (x2b.wrapping_add(18) as *mut u8).add(t62[j] as usize * 56));
		let t63 = splat(x4_20);
		let t64 = words8(t53);
		stj_u32(live, t63, |j| (x2b.wrapping_add(20) as *mut u8).add(t64[j] as usize * 56));
		let mut t65 = [[0u8; 24]; 32];
		let t66 = words16(x4_0);
		let t67 = words8(x4_8);
		let t68 = words8(x4_12);
		for j in 0..32 { (t65[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t66[32 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8)); (t65[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t67[j]); (t65[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t68[j]); (t65[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t65[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t65[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t65[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t69 = b70_ai24_p(l, lid0, live, (t65.as_ptr() as *const u8), 0u32);
		res = bsl_r(live, t69, res);
		live = bic_r(live, live);
	}
	res
}


/// `ukl_sg_inclusive_sum_ref`.
#[inline(always)]
unsafe fn b55_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x2) < (32u32))) { break; }
		let t0 = b71_ls_p(l, lid0, live, x0, x2);
		x3 = t0;
		let t1 = splat(x2);
		let t2 = cge_r(x1, t1);
		let t3 = and_r(live, t2);
		{
			let t4 = add_r(x0, x3);
			x0 = bsl_r(t3, t4, x0);
		}
		x2 = (x2).wrapping_shl((1u32) as u32);
	}
	res = x0;
	return res;
}


/// `text_ascii`.
#[inline(always)]
unsafe fn b57_slss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: u32, x3: u32) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = add_r(x1, t0);
	let t2 = b73_ls_p(l, lid0, live, t1, x2);
	x4 = t2;
	x5 = x1;
	let mut t3 = live;
	loop {
		// Lanes part: each its own rounds.
		let t4 = clt_r(x5, x4);
		t3 = and_r(t3, t4);
		if !(any(&t3)) { break; }
		let t5 = ix_on(t3, x5);
		let t6 = ld_u8(x0 as *const u8, t5, 1);
		let t7 = splat(128u32);
		let t8 = cge_r(t6, t7);
		let t9 = and_r(t3, t8);
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
		}
		let t11 = and_r(t3, live);
		let t12 = splat(1u32);
		let t13 = add_r(x5, t12);
		let t14 = x5;
		x5 = t13;
		t3 = and_r(t3, live);
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_ascii`.
#[inline(always)]
unsafe fn b57_llls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = add_r(x1, t0);
	let t2 = b73_ll_p(l, lid0, live, t1, x2);
	x4 = t2;
	x5 = x1;
	let mut t3 = live;
	loop {
		// Lanes part: each its own rounds.
		let t4 = clt_r(x5, x4);
		t3 = and_r(t3, t4);
		if !(any(&t3)) { break; }
		let t5 = add_r(lo(x0), x5);
		let t6 = clt_r(t5, lo(x0));
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t6[r]));
		let t8 = cat_w(lo(t5), t7);
		let t9: [uint32x4_t; 8] = lo(t8);
		let t10: [uint32x4_t; 8] = hi(t8);
		let t11 = addrs(t9, t10, t3);
		let mut t12 = [Z; 8];
		t12 = ldj_u8(|j| (t11[j] as *const u8) as *const u8);
		let t13 = splat(128u32);
		let t14 = cge_r(t12, t13);
		let t15 = and_r(t3, t14);
		{
			let t16 = splat(4294967295u32);
			res = bsl_r(t15, t16, res);
			live = bic_r(live, t15);
		}
		let t17 = and_r(t3, live);
		let t18 = splat(1u32);
		let t19 = add_r(x5, t18);
		let t20 = x5;
		x5 = t19;
		t3 = and_r(t3, live);
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_hex`.
#[inline(always)]
unsafe fn b58_sss_f(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let mut t0: bool = ((x1) < (x2));
	if t0 {
		t0 = (((((x0.wrapping_add(((x1) as u64) as usize) as *const u8).read_unaligned()) as i32)) == (43i32));
	}
	if t0 {
		let t1 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
	if ((x1) == (x2)) {
		let t2 = splat(4294967295u32);
		res = t2;
		return res;
	}
	if any(&live) {
		let t3 = splat64(0u64);
		x3 = t3;
		let mut t4 = live;
		loop {
			// Lanes part: each its own rounds.
			let t5 = splat(if ((x1) < (x2)) { u32::MAX } else { 0 });
			t4 = and_r(t4, t5);
			if !(any(&t4)) { break; }
			x4 = (((x0.wrapping_add(((x1) as u64) as usize) as *const u8).read_unaligned()) as u32);
			let t6: u32;
			if (((x4).wrapping_sub(48u32)) < (10u32)) {
				t6 = (x4).wrapping_sub(48u32);
			} else {
				let t7: u32;
				if (((((x4) | (32u32))).wrapping_sub(97u32)) < (6u32)) {
					t7 = ((((x4) | (32u32))).wrapping_sub(97u32)).wrapping_add(10u32);
				} else {
					t7 = 16u32;
				}
				t6 = t7;
			}
			x5 = t6;
			if ((x5) == (16u32)) {
				let t8 = splat(4294967295u32);
				res = bsl_r(t4, t8, res);
				live = bic_r(live, t4);
			}
			let t9 = and_r(t4, live);
			if any(&t9) {
				let t10: u64 = 16u64;
				let t11 = splat((t10) as u32);
				let t12 = mulhi_r(lo(x3), t11);
				let t13 = mul_r(lo(x3), t11);
				let t14 = mla_r(t12, t11, hi(x3));
				let t15 = cat_w(t13, t14);
				let t16: u64 = ((x5) as u64);
				let t17 = splat((t16) as u32);
				let t18 = splat(((t16) >> 32) as u32);
				let t19 = add_r(lo(t15), t17);
				let t20 = clt_r(t19, lo(t15));
				let t21 = adc_r(hi(t15), t18, t20);
				let t22 = cat_w(lo(t19), t21);
				x3 = bsl_w(t9, t22, x3);
				let t23: u64 = 4294967295u64;
				let t24 = splat((t23) as u32);
				let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t24[r], Z, x3[r], x3[(r + 8)]));
				let t26 = and_r(t9, t25);
				{
					let t27 = splat(4294967295u32);
					res = bsl_r(t26, t27, res);
					live = bic_r(live, t26);
				}
			}
			let t28 = and_r(t4, live);
			let t29 = x1;
			x1 = (x1).wrapping_add(1u32);
			t4 = and_r(t4, live);
		}
		if any(&live) {
			let t30: [uint32x4_t; 8] = lo(x3);
			res = bsl_r(live, t30, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `text_hex`.
#[inline(always)]
unsafe fn b58_sll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, mut x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1 = ix_on(live, x1);
	let t2 = ld_u8(x0 as *const u8, t1, 1);
	let t3 = splat(((43i32) as u32));
	let t4 = ceq_r(t2, t3);
	let t5 = and_r(t0, t4);
	let t6 = and_r(live, t5);
	{
		let t7 = x1;
		x1 = sub_r(x1, t6);
	}
	let t8 = ceq_r(x1, x2);
	let t9 = and_r(live, t8);
	{
		let t10 = splat(4294967295u32);
		res = bsl_r(t9, t10, res);
		live = bic_r(live, t9);
	}
	if any(&live) {
		let t11 = splat64(0u64);
		x3 = t11;
		let mut t12 = live;
		loop {
			// Lanes part: each its own rounds.
			let t13 = clt_r(x1, x2);
			t12 = and_r(t12, t13);
			if !(any(&t12)) { break; }
			let t14 = ix_on(t12, x1);
			let t15 = ld_u8(x0 as *const u8, t14, 1);
			x4 = t15;
			let t16 = splat(48u32);
			let t17 = sub_r(x4, t16);
			let t18 = splat(10u32);
			let t19 = clt_r(t17, t18);
			let mut t20 = [Z; 8];
			let t21 = and_r(t12, t19);
			let t22 = bic_r(t12, t19);
			{
				let t23 = sub_r(x4, t16);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(32u32);
				let t25 = orr_r(x4, t24);
				let t26 = splat(97u32);
				let t27 = sub_r(t25, t26);
				let t28 = splat(6u32);
				let t29 = clt_r(t27, t28);
				let mut t30 = [Z; 8];
				let t31 = and_r(t22, t29);
				let t32 = bic_r(t22, t29);
				{
					let t33 = orr_r(x4, t24);
					let t34 = sub_r(t33, t26);
					let t35 = add_r(t34, t18);
					t30 = bsl_r(t31, t35, t30);
				}
				{
					let t36 = splat(16u32);
					t30 = bsl_r(t32, t36, t30);
				}
				t20 = bsl_r(t22, t30, t20);
			}
			x5 = t20;
			let t37 = splat(16u32);
			let t38 = ceq_r(x5, t37);
			let t39 = and_r(t12, t38);
			{
				let t40 = splat(4294967295u32);
				res = bsl_r(t39, t40, res);
				live = bic_r(live, t39);
			}
			let t41 = and_r(t12, live);
			if any(&t41) {
				let t42: u64 = 16u64;
				let t43 = splat((t42) as u32);
				let t44 = mulhi_r(lo(x3), t43);
				let t45 = mul_r(lo(x3), t43);
				let t46 = mla_r(t44, t43, hi(x3));
				let t47 = cat_w(t45, t46);
				let t48 = add_r(lo(t47), x5);
				let t49 = clt_r(t48, lo(t47));
				let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t47[(r + 8)], Z, t49[r]));
				let t51 = cat_w(lo(t48), t50);
				x3 = bsl_w(t41, t51, x3);
				let t52: u64 = 4294967295u64;
				let t53 = splat((t52) as u32);
				let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t53[r], Z, x3[r], x3[(r + 8)]));
				let t55 = and_r(t41, t54);
				{
					let t56 = splat(4294967295u32);
					res = bsl_r(t55, t56, res);
					live = bic_r(live, t55);
				}
			}
			let t57 = and_r(t12, live);
			let t58 = splat(1u32);
			let t59 = add_r(x1, t58);
			let t60 = x1;
			x1 = t59;
			t12 = and_r(t12, live);
		}
		if any(&live) {
			let t61: [uint32x4_t; 8] = lo(x3);
			res = bsl_r(live, t61, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `text_hex`.
#[inline(always)]
unsafe fn b58_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], mut x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1 = add_r(lo(x0), x1);
	let t2 = clt_r(t1, lo(x0));
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t2[r]));
	let t4 = cat_w(lo(t1), t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	let t6: [uint32x4_t; 8] = hi(t4);
	let t7 = addrs(t5, t6, live);
	let mut t8 = [Z; 8];
	t8 = ldj_u8(|j| (t7[j] as *const u8) as *const u8);
	let t9 = splat(((43i32) as u32));
	let t10 = ceq_r(t8, t9);
	let t11 = and_r(t0, t10);
	let t12 = and_r(live, t11);
	{
		let t13 = x1;
		x1 = sub_r(x1, t12);
	}
	let t14 = ceq_r(x1, x2);
	let t15 = and_r(live, t14);
	{
		let t16 = splat(4294967295u32);
		res = bsl_r(t15, t16, res);
		live = bic_r(live, t15);
	}
	if any(&live) {
		let t17 = splat64(0u64);
		x3 = t17;
		let mut t18 = live;
		loop {
			// Lanes part: each its own rounds.
			let t19 = clt_r(x1, x2);
			t18 = and_r(t18, t19);
			if !(any(&t18)) { break; }
			let t20 = add_r(lo(x0), x1);
			let t21 = clt_r(t20, lo(x0));
			let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t21[r]));
			let t23 = cat_w(lo(t20), t22);
			let t24: [uint32x4_t; 8] = lo(t23);
			let t25: [uint32x4_t; 8] = hi(t23);
			let t26 = addrs(t24, t25, t18);
			let mut t27 = [Z; 8];
			t27 = ldj_u8(|j| (t26[j] as *const u8) as *const u8);
			x4 = t27;
			let t28 = splat(48u32);
			let t29 = sub_r(x4, t28);
			let t30 = splat(10u32);
			let t31 = clt_r(t29, t30);
			let mut t32 = [Z; 8];
			let t33 = and_r(t18, t31);
			let t34 = bic_r(t18, t31);
			{
				let t35 = sub_r(x4, t28);
				t32 = bsl_r(t33, t35, t32);
			}
			{
				let t36 = splat(32u32);
				let t37 = orr_r(x4, t36);
				let t38 = splat(97u32);
				let t39 = sub_r(t37, t38);
				let t40 = splat(6u32);
				let t41 = clt_r(t39, t40);
				let mut t42 = [Z; 8];
				let t43 = and_r(t34, t41);
				let t44 = bic_r(t34, t41);
				{
					let t45 = orr_r(x4, t36);
					let t46 = sub_r(t45, t38);
					let t47 = add_r(t46, t30);
					t42 = bsl_r(t43, t47, t42);
				}
				{
					let t48 = splat(16u32);
					t42 = bsl_r(t44, t48, t42);
				}
				t32 = bsl_r(t34, t42, t32);
			}
			x5 = t32;
			let t49 = splat(16u32);
			let t50 = ceq_r(x5, t49);
			let t51 = and_r(t18, t50);
			{
				let t52 = splat(4294967295u32);
				res = bsl_r(t51, t52, res);
				live = bic_r(live, t51);
			}
			let t53 = and_r(t18, live);
			if any(&t53) {
				let t54: u64 = 16u64;
				let t55 = splat((t54) as u32);
				let t56 = mulhi_r(lo(x3), t55);
				let t57 = mul_r(lo(x3), t55);
				let t58 = mla_r(t56, t55, hi(x3));
				let t59 = cat_w(t57, t58);
				let t60 = add_r(lo(t59), x5);
				let t61 = clt_r(t60, lo(t59));
				let t62: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t59[(r + 8)], Z, t61[r]));
				let t63 = cat_w(lo(t60), t62);
				x3 = bsl_w(t53, t63, x3);
				let t64: u64 = 4294967295u64;
				let t65 = splat((t64) as u32);
				let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t65[r], Z, x3[r], x3[(r + 8)]));
				let t67 = and_r(t53, t66);
				{
					let t68 = splat(4294967295u32);
					res = bsl_r(t67, t68, res);
					live = bic_r(live, t67);
				}
			}
			let t69 = and_r(t18, live);
			let t70 = splat(1u32);
			let t71 = add_r(x1, t70);
			let t72 = x1;
			x1 = t71;
			t18 = and_r(t18, live);
		}
		if any(&live) {
			let t73: [uint32x4_t; 8] = lo(x3);
			res = bsl_r(live, t73, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `text_char`.
#[inline(always)]
unsafe fn b59_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(55296u32);
	let t1 = clt_r(x0, t0);
	let t2 = splat(57344u32);
	let t3 = cge_r(x0, t2);
	let t4 = splat(1114111u32);
	let t5 = cle_r(x0, t4);
	let t6 = and_r(t3, t5);
	let t7 = orr_r(t1, t6);
	res = t7;
	return res;
}

/// `ukl_sg_sum_native`.
#[inline(always)]
unsafe fn b60_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words8(x0);
	let mut t2: u32 = 0;
	for j in 0..32 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.wrapping_add(x); } }
	res = (t2 as u32);
	return res;
}


/// `text_ascii`.
#[inline(always)]
unsafe fn b62_llls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = add_r(x1, t0);
	let t2 = b73_ll_p(l, lid0, live, t1, x2);
	x4 = t2;
	x5 = x1;
	let mut t3 = live;
	loop {
		// Lanes part: each its own rounds.
		let t4 = clt_r(x5, x4);
		t3 = and_r(t3, t4);
		if !(any(&t3)) { break; }
		let t5 = add_r(lo(x0), x5);
		let t6 = clt_r(t5, lo(x0));
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t6[r]));
		let t8 = cat_w(lo(t5), t7);
		let t9: [uint32x4_t; 8] = lo(t8);
		let t10: [uint32x4_t; 8] = hi(t8);
		let t11 = addrs(t9, t10, t3);
		let mut t12 = [Z; 8];
		t12 = ldj_u8(|j| (t11[j] as *const u8) as *const u8);
		let t13 = splat(128u32);
		let t14 = cge_r(t12, t13);
		let t15 = and_r(t14, t3);
		if any(&t15) {
			let t16 = splat(4294967295u32);
			res = bsl_r(t3, t16, res);
			live = bic_r(live, t3);
		}
		let t17 = and_r(t3, live);
		let t18 = splat(1u32);
		let t19 = add_r(x5, t18);
		let t20 = x5;
		x5 = t19;
		t3 = and_r(t3, live);
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		return res;
	}
	res
}

/// `text_hex`.
#[inline(always)]
unsafe fn b63_sss_f(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let mut t0: bool = ((x1) < (x2));
	if t0 {
		t0 = (((((x0.wrapping_add(((x1) as u64) as usize) as *const u8).read_unaligned()) as i32)) == (43i32));
	}
	if t0 {
		let t1 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
	if ((x1) == (x2)) {
		let t2 = splat(4294967295u32);
		res = t2;
		return res;
	}
	x3 = 0u64;
	loop {
		// Full rounds: every lane goes on.
		if !(((x1) < (x2))) { break; }
		x4 = (((x0.wrapping_add(((x1) as u64) as usize) as *const u8).read_unaligned()) as u32);
		let t3: u32;
		if (((x4).wrapping_sub(48u32)) < (10u32)) {
			t3 = (x4).wrapping_sub(48u32);
		} else {
			let t4: u32;
			if (((((x4) | (32u32))).wrapping_sub(97u32)) < (6u32)) {
				t4 = ((((x4) | (32u32))).wrapping_sub(97u32)).wrapping_add(10u32);
			} else {
				t4 = 16u32;
			}
			t3 = t4;
		}
		x5 = t3;
		if ((x5) == (16u32)) {
			let t5 = splat(4294967295u32);
			res = t5;
			return res;
		}
		x3 = ((x3).wrapping_mul(16u64)).wrapping_add(((x5) as u64));
		if ((x3) > (4294967295u64)) {
			let t6 = splat(4294967295u32);
			res = t6;
			return res;
		}
		let t7 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
	let mut t8 = live;
	loop {
		// Lanes part: each its own rounds.
		let t9 = splat(if ((x1) < (x2)) { u32::MAX } else { 0 });
		t8 = and_r(t8, t9);
		if !(any(&t8)) { break; }
		x4 = (((x0.wrapping_add(((x1) as u64) as usize) as *const u8).read_unaligned()) as u32);
		let t10: u32;
		if (((x4).wrapping_sub(48u32)) < (10u32)) {
			t10 = (x4).wrapping_sub(48u32);
		} else {
			let t11: u32;
			if (((((x4) | (32u32))).wrapping_sub(97u32)) < (6u32)) {
				t11 = ((((x4) | (32u32))).wrapping_sub(97u32)).wrapping_add(10u32);
			} else {
				t11 = 16u32;
			}
			t10 = t11;
		}
		x5 = t10;
		if ((x5) == (16u32)) {
			let t12 = splat(4294967295u32);
			res = bsl_r(t8, t12, res);
			live = bic_r(live, t8);
		}
		let t13 = and_r(t8, live);
		if any(&t13) {
			x3 = ((x3).wrapping_mul(16u64)).wrapping_add(((x5) as u64));
			if ((x3) > (4294967295u64)) {
				let t14 = splat(4294967295u32);
				res = bsl_r(t8, t14, res);
				live = bic_r(live, t8);
			}
		}
		let t15 = and_r(t8, live);
		let t16 = x1;
		x1 = (x1).wrapping_add(1u32);
		t8 = and_r(t8, live);
	}
	if any(&live) {
		let t17 = splat(((x3) as u32));
		res = bsl_r(live, t17, res);
		return res;
	}
	res
}

/// `text_hex`.
#[inline(always)]
unsafe fn b63_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], mut x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1 = add_r(lo(x0), x1);
	let t2 = clt_r(t1, lo(x0));
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t2[r]));
	let t4 = cat_w(lo(t1), t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	let t6: [uint32x4_t; 8] = hi(t4);
	let t7 = addrs(t5, t6, live);
	let mut t8 = [Z; 8];
	t8 = ldj_u8(|j| (t7[j] as *const u8) as *const u8);
	let t9 = splat(((43i32) as u32));
	let t10 = ceq_r(t8, t9);
	let t11 = and_r(t0, t10);
	let t12 = and_r(t11, live);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = add_r(x1, t13);
		let t15 = x1;
		x1 = t14;
	}
	let t16 = ceq_r(x1, x2);
	let t17 = and_r(t16, live);
	if any(&t17) {
		let t18 = splat(4294967295u32);
		res = t18;
		return res;
	}
	let t19 = splat64(0u64);
	x3 = t19;
	let mut t20 = live;
	loop {
		// Lanes part: each its own rounds.
		let t21 = clt_r(x1, x2);
		t20 = and_r(t20, t21);
		if !(any(&t20)) { break; }
		let t22 = add_r(lo(x0), x1);
		let t23 = clt_r(t22, lo(x0));
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t23[r]));
		let t25 = cat_w(lo(t22), t24);
		let t26: [uint32x4_t; 8] = lo(t25);
		let t27: [uint32x4_t; 8] = hi(t25);
		let t28 = addrs(t26, t27, t20);
		let mut t29 = [Z; 8];
		t29 = ldj_u8(|j| (t28[j] as *const u8) as *const u8);
		x4 = t29;
		let t30 = splat(48u32);
		let t31 = sub_r(x4, t30);
		let t32 = splat(10u32);
		let t33 = clt_r(t31, t32);
		let mut t34 = [Z; 8];
		let t35 = and_r(t20, t33);
		let t36 = bic_r(t20, t33);
		{
			let t37 = sub_r(x4, t30);
			t34 = bsl_r(t35, t37, t34);
		}
		{
			let t38 = splat(32u32);
			let t39 = orr_r(x4, t38);
			let t40 = splat(97u32);
			let t41 = sub_r(t39, t40);
			let t42 = splat(6u32);
			let t43 = clt_r(t41, t42);
			let mut t44 = [Z; 8];
			let t45 = and_r(t36, t43);
			let t46 = bic_r(t36, t43);
			{
				let t47 = orr_r(x4, t38);
				let t48 = sub_r(t47, t40);
				let t49 = add_r(t48, t32);
				t44 = bsl_r(t45, t49, t44);
			}
			{
				let t50 = splat(16u32);
				t44 = bsl_r(t46, t50, t44);
			}
			t34 = bsl_r(t36, t44, t34);
		}
		x5 = t34;
		let t51 = splat(16u32);
		let t52 = ceq_r(x5, t51);
		let t53 = and_r(t52, t20);
		if any(&t53) {
			let t54 = splat(4294967295u32);
			res = bsl_r(t20, t54, res);
			live = bic_r(live, t20);
		}
		let t55 = and_r(t20, live);
		if any(&t55) {
			let t56: u64 = 16u64;
			let t57 = splat((t56) as u32);
			let t58 = mulhi_r(lo(x3), t57);
			let t59 = mul_r(lo(x3), t57);
			let t60 = mla_r(t58, t57, hi(x3));
			let t61 = cat_w(t59, t60);
			let t62 = add_r(lo(t61), x5);
			let t63 = clt_r(t62, lo(t61));
			let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t61[(r + 8)], Z, t63[r]));
			let t65 = cat_w(lo(t62), t64);
			x3 = bsl_w(t20, t65, x3);
			let t66: u64 = 4294967295u64;
			let t67 = splat((t66) as u32);
			let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t67[r], Z, x3[r], x3[(r + 8)]));
			let t69 = and_r(t68, t20);
			if any(&t69) {
				let t70 = splat(4294967295u32);
				res = bsl_r(t20, t70, res);
				live = bic_r(live, t20);
			}
		}
		let t71 = and_r(t20, live);
		let t72 = splat(1u32);
		let t73 = add_r(x1, t72);
		let t74 = x1;
		x1 = t73;
		t20 = and_r(t20, live);
	}
	if any(&live) {
		let t75: [uint32x4_t; 8] = lo(x3);
		res = bsl_r(live, t75, res);
		return res;
	}
	res
}


/// `rr_entry`.
#[inline(always)]
unsafe fn b65_ai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((24u64) as usize) as *const u8, t1, 168);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 168);
	let t5 = b75_lai168l_p(l, lid0, live, t4, (x0b).wrapping_add((32u64) as usize), x0i, x1);
	let t6 = splat(4u32);
	let t7 = mul_r(t6, t5);
	let t8 = splat(336u32);
	let t9 = add_r(t8, t7);
	let t10 = add_r(lo(t2), t9);
	let t11 = clt_r(t10, lo(t2));
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t2[(r + 8)], Z, t11[r]));
	let t13 = cat_w(lo(t10), t12);
	let t14: [uint32x4_t; 8] = lo(t13);
	let t15: [uint32x4_t; 8] = hi(t13);
	let t16 = addrs(t14, t15, live);
	let mut t17 = [Z; 8];
	t17 = ldj_u32(|j| (t16[j] as *const u8) as *const u8);
	res = t17;
	return res;
}

/// `clif_f16_start`.
#[inline(always)]
unsafe fn b66_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b77_lai168l_p(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = iota(x1i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u32((x1b).wrapping_add((((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t2, 168);
	let t4 = b73_ll_p(l, lid0, live, t0, t3);
	res = t4;
	return res;
}

/// `clif_f16_end`.
#[inline(always)]
unsafe fn b67_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b66_lai168l_p(l, lid0, live, x0, x1b, x1i, x2);
	x3 = t0;
	let t1 = b79_lai168l_p(l, lid0, live, x0, x1b, x1i, x2);
	let t2 = b78_ll_p(l, lid0, live, t1, x3);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32((x1b).wrapping_add((((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t4, 168);
	let t6 = b73_ll_p(l, lid0, live, t2, t5);
	res = t6;
	return res;
}

/// `rr_extra`.
#[inline(always)]
unsafe fn b68_ai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b65_ai168l_p(l, lid0, live, x0b, x0i, x1);
	let t1 = splat(2147483648u32);
	let t2 = and_r(t0, t1);
	let t3 = [Z; 8];
	let t4 = cne_r(t2, t3);
	res = t4;
	return res;
}

/// `clif_f16_first_child`.
#[inline(always)]
unsafe fn b69_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b80_lai168l_p(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = add_r(x2, t1);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `text_ok`.
#[inline(always)]
unsafe fn b70_ai24_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 24);
	x1 = t2;
	let mut t3 = live;
	loop {
		// Lanes part: each its own rounds.
		let t4 = b21_ai24p7p7_p(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5 = [Z; 8];
		let t6 = cne_r(t4, t5);
		t3 = and_r(t3, t6);
		if !(any(&t3)) { break; }
		let t7 = splat(4294967295u32);
		let t8 = ceq_r(x3, t7);
		let t9 = and_r(t3, t8);
		{
			let t10 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
		}
		t3 = and_r(t3, live);
	}
	if any(&live) {
		let t11 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t11, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_sg_shuffle_up`.
#[inline(always)]
unsafe fn b71_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words8(x0);
	let t2 = splat(x1);
	let t3 = words8(t2);
	let mut t4 = [0u32; 32];
	for j in 0..32 { let v: u32 = match (j as usize).checked_sub(t3[j] as usize) { Some(s) if (t0 >> s) & 1 != 0 => t1[s], Some(_) if !true => 0, _ => t1[j] }; t4[j] = v; }
	let t5 = regs8(t4);
	x2 = t5;
	let t6 = iota(lid0);
	let t7 = splat(x1);
	let t8 = cge_r(t6, t7);
	let mut t9 = [Z; 8];
	let t10 = and_r(live, t8);
	let t11 = bic_r(live, t8);
	{
		t9 = bsl_r(t10, x2, t9);
	}
	{
		t9 = bsl_r(t11, x0, t9);
	}
	res = t9;
	return res;
}


/// `ukl_min`.
#[inline(always)]
unsafe fn b73_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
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

/// `ukl_min`.
#[inline(always)]
unsafe fn b73_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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


/// `clif_f16_number`.
#[inline(always)]
unsafe fn b75_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t1 = b82_lai168sl_p(l, lid0, live, x0, x1b, x1i, 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = and_r(x2, t2);
	let t4 = b81_lai168lls_p(l, lid0, live, x0, x1b, x1i, t1, t3, 1u32);
	let t5: [uint32x4_t; 8] = lo(t4);
	x3 = t5;
	let t6 = b83_lai168s_p(l, lid0, live, x0, x1b, x1i, 76u32);
	x4 = t6;
	let t7 = clt_r(x3, x4);
	let t8 = and_r(live, t7);
	{
		res = bsl_r(t8, x3, res);
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t9 = b84_lai168sl_p(l, lid0, live, x0, x1b, x1i, 0u32, x2);
		let t10: [uint32x4_t; 8] = lo(t9);
		x5 = t10;
		let t11 = sub_r(x3, x4);
		let t12 = b83_lai168s_p(l, lid0, live, x0, x1b, x1i, 80u32);
		let t13 = mul_r(t11, t12);
		let t14 = add_r(x4, t13);
		let t15 = add_r(t14, x5);
		res = bsl_r(live, t15, res);
		live = bic_r(live, live);
	}
	res
}



/// `clif_f16_start_stated`.
#[inline(always)]
unsafe fn b77_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 16];
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 16];
	let mut x10 = [Z; 16];
	let mut x11 = [Z; 16];
	let mut x12 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((3u32) & 31) as i32))));
	x3 = t0;
	let t1 = b85_lai168l_p(l, lid0, live, x0, x1b, x1i, x3);
	x4 = t1;
	let t2 = splat(8u32);
	let t3 = mul_r(x3, t2);
	x5 = t3;
	let t4 = sub_r(x2, x5);
	x6 = t4;
	let t5 = [Z; 8];
	let t6 = ceq_r(x6, t5);
	let t7 = and_r(live, t6);
	{
		let t8: [uint32x4_t; 8] = lo(x4);
		res = bsl_r(t7, t8, res);
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t9 = b86_lai168s_p(l, lid0, live, x0, x1b, x1i, 1u32);
		let t10 = splat(1u32);
		let t11 = ceq_r(t9, t10);
		let t12 = and_r(t11, live);
		if any(&t12) {
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
			let t14 = b82_lai168sl_p(l, lid0, live, x0, x1b, x1i, 2u32, t13);
			let t15 = splat(1023u32);
			let t16 = and_r(x5, t15);
			let t17 = b81_lai168lls_p(l, lid0, live, x0, x1b, x1i, t14, t16, 8u32);
			x7 = t17;
			let t18 = splat(7u32);
			let t19 = sub_r(t18, x6);
			let t20 = mul_r(t19, t2);
			let t21: u64 = !(0u64);
			let t22 = splat((t21) as u32);
			let t23 = splat(((t21) >> 32) as u32);
			let t24: [uint32x4_t; 8] = lo(t20);
			let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t24[r], vdupq_n_u32(63)));
			let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t22[r], vnegq_s32(vreinterpretq_s32_u32(t25[r]))), vshlq_u32(t23[r], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t25[r])))));
			let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t23[r], vnegq_s32(vreinterpretq_s32_u32(t25[r]))));
			let t28 = cat_w(t26, t27);
			let t29: u64 = !(255u64);
			let t30 = splat((t29) as u32);
			let t31 = splat(((t29) >> 32) as u32);
			let t32 = and_r(lo(t28), t30);
			let t33 = and_r(hi(t28), t31);
			let t34 = cat_w(t32, t33);
			x8 = t34;
			let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x7[r], x8[r]));
			let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x7[(r + 8)], x8[(r + 8)]));
			let t37 = cat_w(t35, t36);
			x7 = t37;
			let t38: [uint32x4_t; 16] = core::array::from_fn(|r| vmvnq_u32(x7[r]));
			x9 = t38;
			let t39: u64 = 9187201950435737471u64;
			let t40 = splat((t39) as u32);
			let t41 = splat(((t39) >> 32) as u32);
			let t42 = and_r(lo(x9), t40);
			let t43 = and_r(hi(x9), t41);
			let t44 = cat_w(t42, t43);
			let t45: u64 = 9187201950435737471u64;
			let t46 = splat((t45) as u32);
			let t47 = splat(((t45) >> 32) as u32);
			let t48 = add_r(lo(t44), t46);
			let t49 = clt_r(t48, lo(t44));
			let t50 = adc_r(hi(t44), t47, t49);
			let t51 = cat_w(lo(t48), t50);
			let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(t51[r], x9[r]));
			let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(t51[(r + 8)], x9[(r + 8)]));
			let t54 = cat_w(t52, t53);
			let t55 = mvn_r(t54);
			let t56: u64 = 9259542123273814144u64;
			let t57 = splat((t56) as u32);
			let t58 = splat(((t56) >> 32) as u32);
			let t59 = and_r(lo(t55), t57);
			let t60 = and_r(hi(t55), t58);
			let t61 = cat_w(t59, t60);
			x10 = t61;
			let t62: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x10[r], x8[r]));
			let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x10[(r + 8)], x8[(r + 8)]));
			let t64 = cat_w(t62, t63);
			let t65: u64 = 0u64;
			let t66 = splat((t65) as u32);
			let t67: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t64[r], t64[(r + 8)], t66[r], Z));
			let t68 = and_r(live, t67);
			if any(&t68) {
				let t69: u64 = 71777214294589695u64;
				let t70 = splat((t69) as u32);
				let t71 = splat(((t69) >> 32) as u32);
				let t72 = and_r(lo(x7), t70);
				let t73 = and_r(hi(x7), t71);
				let t74 = cat_w(t72, t73);
				let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<8>(x7[r]), vshlq_n_u32::<24>(x7[(r + 8)])));
				let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<8>(x7[(r + 8)]));
				let t77 = cat_w(t75, t76);
				let t78: u64 = 71777214294589695u64;
				let t79 = splat((t78) as u32);
				let t80 = splat(((t78) >> 32) as u32);
				let t81 = and_r(lo(t77), t79);
				let t82 = and_r(hi(t77), t80);
				let t83 = cat_w(t81, t82);
				let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t74[r], t83[r]));
				let t85 = clt_r(t84, lo(t74));
				let t86 = adc_r(hi(t74), hi(t83), t85);
				let t87 = cat_w(lo(t84), t86);
				x7 = bsl_w(t68, t87, x7);
				let t88: u64 = 281470681808895u64;
				let t89 = splat((t88) as u32);
				let t90 = splat(((t88) >> 32) as u32);
				let t91 = and_r(lo(x7), t89);
				let t92 = and_r(hi(x7), t90);
				let t93 = cat_w(t91, t92);
				let t94: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<16>(x7[r]), vshlq_n_u32::<16>(x7[(r + 8)])));
				let t95: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<16>(x7[(r + 8)]));
				let t96 = cat_w(t94, t95);
				let t97: u64 = 281470681808895u64;
				let t98 = splat((t97) as u32);
				let t99 = splat(((t97) >> 32) as u32);
				let t100 = and_r(lo(t96), t98);
				let t101 = and_r(hi(t96), t99);
				let t102 = cat_w(t100, t101);
				let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t93[r], t102[r]));
				let t104 = clt_r(t103, lo(t93));
				let t105 = adc_r(hi(t93), hi(t102), t104);
				let t106 = cat_w(lo(t103), t105);
				x7 = bsl_w(t68, t106, x7);
				let t107: u64 = 4294967295u64;
				let t108 = splat((t107) as u32);
				let t109 = and_r(lo(x7), t108);
				let t110: [uint32x4_t; 8] = hi(x7);
				let t111 = add_r(t109, t110);
				let t112 = clt_r(t111, t109);
				let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t112[r]));
				let t114 = cat_w(lo(t111), t113);
				x7 = bsl_w(t68, t114, x7);
				let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x4[r], x7[r]));
				let t116 = clt_r(t115, lo(x4));
				let t117 = adc_r(hi(x4), hi(x7), t116);
				let t118 = cat_w(lo(t115), t117);
				let t119: [uint32x4_t; 8] = lo(t118);
				res = bsl_r(t68, t119, res);
				live = bic_r(live, t68);
			}
		}
		if any(&live) {
			x11 = x4;
			let t120 = add_r(x5, t10);
			x12 = t120;
			let mut t121 = live;
			loop {
				// Lanes part: each its own rounds.
				let t122 = cle_r(x12, x2);
				t121 = and_r(t121, t122);
				if !(any(&t121)) { break; }
				let t123 = b87_lai168sl_p(l, lid0, t121, x0, x1b, x1i, 1u32, x12);
				let t124: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x11[r], t123[r]));
				let t125 = clt_r(t124, lo(x11));
				let t126 = adc_r(hi(x11), hi(t123), t125);
				let t127 = cat_w(lo(t124), t126);
				x11 = bsl_w(t121, t127, x11);
				let t128 = and_r(t121, live);
				let t129 = add_r(x12, t10);
				let t130 = x12;
				x12 = t129;
			}
			let t131: [uint32x4_t; 8] = lo(x11);
			res = bsl_r(live, t131, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `ukl_max`.
#[inline(always)]
unsafe fn b78_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = clt_r(x0, x1);
	let mut t1 = [Z; 8];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		t1 = bsl_r(t2, x1, t1);
	}
	{
		t1 = bsl_r(t3, x0, t1);
	}
	res = t1;
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
unsafe fn b79_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b77_lai168l_p(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = b88_lai168l_p(l, lid0, live, x0, x1b, x1i, x2);
	let t2 = add_r(t0, t1);
	res = t2;
	return res;
}

/// `clif_f16_size`.
#[inline(always)]
unsafe fn b80_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b89_lai168l_p(l, lid0, live, x0, x1b, x1i, x2);
	x3 = t0;
	let t1: u64 = 1u64;
	let t2 = splat((t1) as u32);
	let t3 = and_r(lo(x3), t2);
	let t4: u64 = 0u64;
	let t5 = splat((t4) as u32);
	let t6 = ceq_r(t3, t5);
	let t7 = mvn_r(t6);
	let mut t8 = [Z; 8];
	let t9 = and_r(live, t7);
	let t10 = bic_r(live, t7);
	{
		let t11 = splat(1u32);
		t8 = bsl_r(t9, t11, t8);
	}
	if any(&t10) {
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<1>(x3[r]), vshlq_n_u32::<31>(x3[(r + 8)])));
		let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<1>(x3[(r + 8)]));
		let t14 = cat_w(t12, t13);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16: [uint32x4_t; 8];
		let t17 = bits(&t10);
		if t17.count_ones() <= 2 {
			let t18 = words8(t15);
			let mut t19 = [0u32; 32];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = b90_ss_f(l, lid0, t18[j], 1u32);
				t19[j] = t21;
			}
			t16 = regs8(t19);
		} else {
			let t22 = b90_ls_p(l, lid0, t10, t15, 1u32);
			t16 = t22;
		}
		t8 = bsl_r(t10, t16, t8);
	}
	res = t8;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b81_lai168lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b91_llls_p(l, lid0, live, x0, x2, x3, x4);
	res = t0;
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b82_lai168sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b83_lai168s_p(l, lid0, live, x0, x1b, x1i, 40u32);
	let t1 = mul_r(x3, t0);
	let t2 = b92_lai168s_p(l, lid0, live, x0, x1b, x1i, 0u32);
	let t3 = add_r(t1, t2);
	x4 = t3;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t4 = b83_lai168s_p(l, lid0, live, x0, x1b, x1i, 4u32);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(((10u32) & 31) as i32)));
	let t6 = sub_r(t4, t5);
	let t7 = b73_ls_p(l, lid0, live, t6, 1024u32);
	x5 = t7;
	let t8 = b92_lai168s_p(l, lid0, live, x0, x1b, x1i, x2);
	let t9 = mul_r(x5, t8);
	let t10 = add_r(x4, t9);
	res = t10;
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b83_lss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x1.wrapping_add(((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b83_lai168s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x1b).wrapping_add((((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t1, 168);
	res = t2;
	return res;
}

/// `clif_f16_side`.
#[inline]
unsafe fn b84_lssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: *const u8, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut x9: u32 = 0;
	let mut x10 = [Z; 8];
	let mut x11 = [Z; 8];
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 8];
	let mut x14 = [Z; 8];
	let mut x15 = [Z; 8];
	let mut x16: u64 = 0;
	let mut x17 = [Z; 16];
	let mut x18 = [Z; 8];
	let mut x19 = [Z; 8];
	let mut x20 = [Z; 16];
	let mut x21 = [Z; 16];
	let mut x22 = [Z; 16];
	let mut x23 = [Z; 8];
	let mut x24: u32 = 0;
	let mut x25 = [Z; 8];
	let mut x26 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b83_lss_p(l, lid0, live, x0, x1, (44u32).wrapping_add((4u32).wrapping_mul(x2)));
	x4 = t0;
	let t1 = b83_lss_p(l, lid0, live, x0, x1, (60u32).wrapping_add((4u32).wrapping_mul(x2)));
	x5 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x6 = t2;
	let t3 = splat(4u32);
	let t4 = mul_r(x6, t3);
	let t5 = b93_lssls_p(l, lid0, live, x0, x1, x5, t4, 4u32);
	let t6: [uint32x4_t; 8] = lo(t5);
	x7 = t6;
	let t7 = mul_r(x6, t3);
	let t8 = add_r(t7, t3);
	let t9 = b93_lssls_p(l, lid0, live, x0, x1, x5, t8, 4u32);
	let t10: [uint32x4_t; 8] = lo(t9);
	x8 = t10;
	let t11 = b83_lss_p(l, lid0, live, x0, x1, 4u32);
	x9 = ((t11).wrapping_add(255u32)).wrapping_shr((8u32) as u32);
	let t12 = mul_r(x6, t3);
	let t13 = splat(x9);
	let t14 = sub_r(t13, t12);
	let t15 = b94_sl_p(l, lid0, live, 4u32, t14);
	x10 = t15;
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t17 = splat(3u32);
	let t18 = and_r(t16, t17);
	x11 = t18;
	let t19 = [Z; 8];
	let t20 = ceq_r(x11, t19);
	let mut t21 = [Z; 8];
	let t22 = and_r(live, t20);
	let t23 = bic_r(live, t20);
	{
		t21 = bsl_r(t22, t19, t21);
	}
	if any(&t23) {
		let t24 = splat(1u32);
		let t25 = sub_r(x11, t24);
		let t26 = splat(2u32);
		let t27 = mul_r(t26, t25);
		let t28 = add_r(x7, t27);
		let t29 = b73_ll_p(l, lid0, t23, t28, x8);
		let t30 = b93_lssls_p(l, lid0, t23, x0, x1, x4, t29, 2u32);
		let t31: [uint32x4_t; 8] = lo(t30);
		t21 = bsl_r(t23, t31, t21);
	}
	x12 = t21;
	let t32 = splat(2u32);
	let t33 = mul_r(t32, x11);
	let t34 = add_r(x7, t33);
	let t35 = b73_ll_p(l, lid0, live, t34, x8);
	let t36 = b93_lssls_p(l, lid0, live, x0, x1, x4, t35, 2u32);
	let t37: [uint32x4_t; 8] = lo(t36);
	x13 = t37;
	let t38 = mul_r(t32, x10);
	let t39 = add_r(x7, t38);
	x14 = t39;
	let t40 = splat(255u32);
	let t41 = and_r(x3, t40);
	x15 = t41;
	x16 = 9259542123273814144u64;
	let t42: u64 = 72340172838076673u64;
	let t43 = splat((t42) as u32);
	let t44 = splat(((t42) >> 32) as u32);
	let t45 = mulhi_r(x15, t43);
	let t46 = mul_r(x15, t43);
	let t47 = mla_r(t45, x15, t44);
	let t48 = cat_w(t46, t47);
	x17 = t48;
	x18 = x12;
	x19 = x12;
	let mut t49 = live;
	loop {
		// Lanes part: each its own rounds.
		let t50 = clt_r(x19, x13);
		t49 = and_r(t49, t50);
		if !(any(&t49)) { break; }
		let t51 = add_r(x14, x19);
		let t52 = b73_ll_p(l, lid0, t49, t51, x8);
		let t53 = b93_lssls_p(l, lid0, t49, x0, x1, x4, t52, 8u32);
		x20 = t53;
		let t54: u64 = x16;
		let t55 = splat((t54) as u32);
		let t56 = splat(((t54) >> 32) as u32);
		let t57 = orr_r(lo(x20), t55);
		let t58 = orr_r(hi(x20), t56);
		let t59 = cat_w(t57, t58);
		let t60: u64 = !(x16);
		let t61 = splat((t60) as u32);
		let t62 = splat(((t60) >> 32) as u32);
		let t63 = and_r(lo(x17), t61);
		let t64 = and_r(hi(x17), t62);
		let t65 = cat_w(t63, t64);
		let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t59[r], t65[r]));
		let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t59[r], t65[r]));
		let t68 = sbc_r(hi(t59), hi(t65), t66);
		let t69 = cat_w(t67, t68);
		x21 = t69;
		let t70: [uint32x4_t; 16] = core::array::from_fn(|r| vmvnq_u32(x20[r]));
		let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t70[r], x17[r]));
		let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t70[(r + 8)], x17[(r + 8)]));
		let t73 = cat_w(t71, t72);
		let t74: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x20[r], x17[r]));
		let t75: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x20[(r + 8)], x17[(r + 8)]));
		let t76 = cat_w(t74, t75);
		let t77 = mvn_r(t76);
		let t78 = mvn_r(x21);
		let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t77[r], t78[r]));
		let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t77[(r + 8)], t78[(r + 8)]));
		let t81 = cat_w(t79, t80);
		let t82: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(t73[r], t81[r]));
		let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(t73[(r + 8)], t81[(r + 8)]));
		let t84 = cat_w(t82, t83);
		let t85: u64 = x16;
		let t86 = splat((t85) as u32);
		let t87 = splat(((t85) >> 32) as u32);
		let t88 = and_r(t86, lo(t84));
		let t89 = and_r(t87, hi(t84));
		let t90 = cat_w(t88, t89);
		x22 = t90;
		let t91 = sub_r(x13, x19);
		x23 = t91;
		let t92 = splat(8u32);
		let t93 = cge_r(x23, t92);
		let mut t94 = [Z; 16];
		let t95 = and_r(t49, t93);
		let t96 = bic_r(t49, t93);
		{
			t94 = bsl_w(t95, x22, t94);
		}
		{
			let t97 = mul_r(t92, x23);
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
			let t111: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x22[r], t110[r]));
			let t112: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x22[(r + 8)], t110[(r + 8)]));
			let t113 = cat_w(t111, t112);
			t94 = bsl_w(t96, t113, t94);
		}
		let t114 = b95_l_p(l, lid0, t49, t94);
		let t115 = add_r(x18, t114);
		x18 = bsl_r(t49, t115, x18);
		let t116 = and_r(t49, live);
		let t117 = add_r(x19, t92);
		x19 = t117;
	}
	x12 = x18;
	let t118 = b83_lss_p(l, lid0, live, x0, x1, 16u32);
	x24 = (((t118).wrapping_shr((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) as u32)) & (15u32));
	let t119 = splat(1u32);
	let t120 = sub_r(x10, t119);
	let t121 = mul_r(t32, t120);
	let t122 = add_r(x7, t121);
	let t123 = b73_ll_p(l, lid0, live, t122, x8);
	let t124 = b93_lssls_p(l, lid0, live, x0, x1, x4, t123, 2u32);
	let t125: [uint32x4_t; 8] = lo(t124);
	x25 = t125;
	let t126 = add_r(x14, x25);
	let t127 = splat(x24);
	let t128 = mul_r(x12, t127);
	let t129 = add_r(t126, t128);
	let t130 = b73_ll_p(l, lid0, live, t129, x8);
	x26 = t130;
	let t131 = b93_lssls_p(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t132 = b96_s_p(l, lid0, live, x24);
	let t133: u64 = t132;
	let t134 = splat((t133) as u32);
	let t135 = splat(((t133) >> 32) as u32);
	let t136 = and_r(lo(t131), t134);
	let t137 = and_r(hi(t131), t135);
	let t138 = cat_w(t136, t137);
	res = t138;
	return res;
}

/// `clif_f16_side`.
#[inline]
unsafe fn b84_lai168sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 8];
	let mut x11 = [Z; 8];
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 8];
	let mut x14 = [Z; 8];
	let mut x15 = [Z; 8];
	let mut x16: u64 = 0;
	let mut x17 = [Z; 16];
	let mut x18 = [Z; 8];
	let mut x19 = [Z; 8];
	let mut x20 = [Z; 16];
	let mut x21 = [Z; 16];
	let mut x22 = [Z; 16];
	let mut x23 = [Z; 8];
	let mut x24 = [Z; 8];
	let mut x25 = [Z; 8];
	let mut x26 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b83_lai168s_p(l, lid0, live, x0, x1b, x1i, (44u32).wrapping_add((4u32).wrapping_mul(x2)));
	x4 = t0;
	let t1 = b83_lai168s_p(l, lid0, live, x0, x1b, x1i, (60u32).wrapping_add((4u32).wrapping_mul(x2)));
	x5 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x6 = t2;
	let t3 = splat(4u32);
	let t4 = mul_r(x6, t3);
	let t5 = b81_lai168lls_p(l, lid0, live, x0, x1b, x1i, x5, t4, 4u32);
	let t6: [uint32x4_t; 8] = lo(t5);
	x7 = t6;
	let t7 = mul_r(x6, t3);
	let t8 = add_r(t7, t3);
	let t9 = b81_lai168lls_p(l, lid0, live, x0, x1b, x1i, x5, t8, 4u32);
	let t10: [uint32x4_t; 8] = lo(t9);
	x8 = t10;
	let t11 = b83_lai168s_p(l, lid0, live, x0, x1b, x1i, 4u32);
	let t12 = splat(255u32);
	let t13 = add_r(t11, t12);
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t13[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	x9 = t14;
	let t15 = mul_r(x6, t3);
	let t16 = sub_r(x9, t15);
	let t17 = b94_sl_p(l, lid0, live, 4u32, t16);
	x10 = t17;
	let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t19 = splat(3u32);
	let t20 = and_r(t18, t19);
	x11 = t20;
	let t21 = [Z; 8];
	let t22 = ceq_r(x11, t21);
	let mut t23 = [Z; 8];
	let t24 = and_r(live, t22);
	let t25 = bic_r(live, t22);
	{
		t23 = bsl_r(t24, t21, t23);
	}
	if any(&t25) {
		let t26 = splat(1u32);
		let t27 = sub_r(x11, t26);
		let t28 = splat(2u32);
		let t29 = mul_r(t28, t27);
		let t30 = add_r(x7, t29);
		let t31 = b73_ll_p(l, lid0, t25, t30, x8);
		let t32 = b81_lai168lls_p(l, lid0, t25, x0, x1b, x1i, x4, t31, 2u32);
		let t33: [uint32x4_t; 8] = lo(t32);
		t23 = bsl_r(t25, t33, t23);
	}
	x12 = t23;
	let t34 = splat(2u32);
	let t35 = mul_r(t34, x11);
	let t36 = add_r(x7, t35);
	let t37 = b73_ll_p(l, lid0, live, t36, x8);
	let t38 = b81_lai168lls_p(l, lid0, live, x0, x1b, x1i, x4, t37, 2u32);
	let t39: [uint32x4_t; 8] = lo(t38);
	x13 = t39;
	let t40 = mul_r(t34, x10);
	let t41 = add_r(x7, t40);
	x14 = t41;
	let t42 = and_r(x3, t12);
	x15 = t42;
	x16 = 9259542123273814144u64;
	let t43: u64 = 72340172838076673u64;
	let t44 = splat((t43) as u32);
	let t45 = splat(((t43) >> 32) as u32);
	let t46 = mulhi_r(x15, t44);
	let t47 = mul_r(x15, t44);
	let t48 = mla_r(t46, x15, t45);
	let t49 = cat_w(t47, t48);
	x17 = t49;
	x18 = x12;
	x19 = x12;
	let mut t50 = live;
	loop {
		// Lanes part: each its own rounds.
		let t51 = clt_r(x19, x13);
		t50 = and_r(t50, t51);
		if !(any(&t50)) { break; }
		let t52 = add_r(x14, x19);
		let t53 = b73_ll_p(l, lid0, t50, t52, x8);
		let t54 = b81_lai168lls_p(l, lid0, t50, x0, x1b, x1i, x4, t53, 8u32);
		x20 = t54;
		let t55: u64 = x16;
		let t56 = splat((t55) as u32);
		let t57 = splat(((t55) >> 32) as u32);
		let t58 = orr_r(lo(x20), t56);
		let t59 = orr_r(hi(x20), t57);
		let t60 = cat_w(t58, t59);
		let t61: u64 = !(x16);
		let t62 = splat((t61) as u32);
		let t63 = splat(((t61) >> 32) as u32);
		let t64 = and_r(lo(x17), t62);
		let t65 = and_r(hi(x17), t63);
		let t66 = cat_w(t64, t65);
		let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t60[r], t66[r]));
		let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t60[r], t66[r]));
		let t69 = sbc_r(hi(t60), hi(t66), t67);
		let t70 = cat_w(t68, t69);
		x21 = t70;
		let t71: [uint32x4_t; 16] = core::array::from_fn(|r| vmvnq_u32(x20[r]));
		let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t71[r], x17[r]));
		let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t71[(r + 8)], x17[(r + 8)]));
		let t74 = cat_w(t72, t73);
		let t75: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x20[r], x17[r]));
		let t76: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x20[(r + 8)], x17[(r + 8)]));
		let t77 = cat_w(t75, t76);
		let t78 = mvn_r(t77);
		let t79 = mvn_r(x21);
		let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t78[r], t79[r]));
		let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t78[(r + 8)], t79[(r + 8)]));
		let t82 = cat_w(t80, t81);
		let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(t74[r], t82[r]));
		let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(t74[(r + 8)], t82[(r + 8)]));
		let t85 = cat_w(t83, t84);
		let t86: u64 = x16;
		let t87 = splat((t86) as u32);
		let t88 = splat(((t86) >> 32) as u32);
		let t89 = and_r(t87, lo(t85));
		let t90 = and_r(t88, hi(t85));
		let t91 = cat_w(t89, t90);
		x22 = t91;
		let t92 = sub_r(x13, x19);
		x23 = t92;
		let t93 = splat(8u32);
		let t94 = cge_r(x23, t93);
		let mut t95 = [Z; 16];
		let t96 = and_r(t50, t94);
		let t97 = bic_r(t50, t94);
		{
			t95 = bsl_w(t96, x22, t95);
		}
		{
			let t98 = mul_r(t93, x23);
			let t99: u64 = 1u64;
			let t100 = splat((t99) as u32);
			let t101: [uint32x4_t; 8] = lo(t98);
			let t102: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t101[r], vdupq_n_u32(63)));
			let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t100[r], vreinterpretq_s32_u32(t102[r])));
			let t104: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t100[r], vsubq_s32(vreinterpretq_s32_u32(t102[r]), vdupq_n_s32(32))));
			let t105 = cat_w(t103, t104);
			let t106: u64 = 1u64;
			let t107 = splat((t106) as u32);
			let t108 = clt_r(lo(t105), t107);
			let t109 = sub_r(lo(t105), t107);
			let t110: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t105[(r + 8)], Z, t108[r]));
			let t111 = cat_w(t109, t110);
			let t112: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x22[r], t111[r]));
			let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x22[(r + 8)], t111[(r + 8)]));
			let t114 = cat_w(t112, t113);
			t95 = bsl_w(t97, t114, t95);
		}
		let t115 = b95_l_p(l, lid0, t50, t95);
		let t116 = add_r(x18, t115);
		x18 = bsl_r(t50, t116, x18);
		let t117 = and_r(t50, live);
		let t118 = add_r(x19, t93);
		x19 = t118;
	}
	x12 = x18;
	let t119 = b83_lai168s_p(l, lid0, live, x0, x1b, x1i, 16u32);
	let t120: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t119[r], vnegq_s32(vdupq_n_s32(((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) & 31) as i32))));
	let t121 = splat(15u32);
	let t122 = and_r(t120, t121);
	x24 = t122;
	let t123 = splat(1u32);
	let t124 = sub_r(x10, t123);
	let t125 = mul_r(t34, t124);
	let t126 = add_r(x7, t125);
	let t127 = b73_ll_p(l, lid0, live, t126, x8);
	let t128 = b81_lai168lls_p(l, lid0, live, x0, x1b, x1i, x4, t127, 2u32);
	let t129: [uint32x4_t; 8] = lo(t128);
	x25 = t129;
	let t130 = add_r(x14, x25);
	let t131 = mul_r(x12, x24);
	let t132 = add_r(t130, t131);
	let t133 = b73_ll_p(l, lid0, live, t132, x8);
	x26 = t133;
	let t134 = b81_lai168lls_p(l, lid0, live, x0, x1b, x1i, x4, x26, 8u32);
	let t135 = b96_l_p(l, lid0, live, x24);
	let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t134[r], t135[r]));
	let t137: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t134[(r + 8)], t135[(r + 8)]));
	let t138 = cat_w(t136, t137);
	res = t138;
	return res;
}

/// `clif_f16_checkpoint`.
#[inline(always)]
unsafe fn b85_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b86_lai168s_p(l, lid0, live, x0, x1b, x1i, 3u32);
	x3 = t0;
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((7u32) & 31) as i32))));
	let t2 = b82_lai168sl_p(l, lid0, live, x0, x1b, x1i, 4u32, t1);
	x4 = t2;
	let t3 = splat(((1024u32).checked_div(8u32).unwrap_or(0)).wrapping_sub(1u32));
	let t4 = and_r(x2, t3);
	let t5 = mul_r(t4, x3);
	let t6 = b81_lai168lls_p(l, lid0, live, x0, x1b, x1i, x4, t5, 8u32);
	let t7 = b96_l_p(l, lid0, live, x3);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t6[r], t7[r]));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t6[(r + 8)], t7[(r + 8)]));
	let t10 = cat_w(t8, t9);
	res = t10;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b86_lai168s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b83_lai168s_p(l, lid0, live, x0, x1b, x1i, 16u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((((4u32).wrapping_mul(x2)) & 31) as i32))));
	let t2 = splat(15u32);
	let t3 = and_r(t1, t2);
	res = t3;
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b87_lai168sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b86_lai168s_p(l, lid0, live, x0, x1b, x1i, x2);
	x4 = t0;
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t2 = b82_lai168sl_p(l, lid0, live, x0, x1b, x1i, (1u32).wrapping_add(x2), t1);
	x5 = t2;
	let t3 = b96_l_p(l, lid0, live, x4);
	x6 = t3;
	let t4 = splat(1023u32);
	let t5 = and_r(x3, t4);
	let t6 = mul_r(t5, x4);
	let t7 = b81_lai168lls_p(l, lid0, live, x0, x1b, x1i, x5, t6, 8u32);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t7[r], x6[r]));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t7[(r + 8)], x6[(r + 8)]));
	let t10 = cat_w(t8, t9);
	x7 = t10;
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x7[r], x7[(r + 8)], x6[r], x6[(r + 8)]));
	let mut t12 = [Z; 16];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	if any(&t13) {
		let t15: [uint32x4_t; 16];
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let t17 = words16(x0);
			let t18 = words8(x3);
			let mut t19 = [0u32; 64];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = splat64((((((t17[32 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8)) as usize as u64));
				let t22 = splat(t18[j]);
				let t23 = b84_lssl_p(l, lid0, splat(u32::MAX), t21, (x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(168)), (x2).wrapping_add(1u32), t22);
				t19[j] = vgetq_lane_u32::<0>(t23[0]);
				t19[32 + j] = vgetq_lane_u32::<0>(t23[8]);
			}
			t15 = regs16(t19);
		} else {
			let t24 = b84_lai168sl_p(l, lid0, t13, x0, x1b, x1i, (x2).wrapping_add(1u32), x3);
			t15 = t24;
		}
		t12 = bsl_w(t13, t15, t12);
	}
	{
		t12 = bsl_w(t14, x7, t12);
	}
	res = t12;
	return res;
}

/// `clif_f16_length`.
#[inline(always)]
unsafe fn b88_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b87_lai168sl_p(l, lid0, live, x0, x1b, x1i, 2u32, x2);
	let t1: [uint32x4_t; 8] = lo(t0);
	res = t1;
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b89_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b87_lai168sl_p(l, lid0, live, x0, x1b, x1i, 0u32, x2);
	res = t0;
	return res;
}

/// `ukl_max`.
#[inline(always)]
unsafe fn b90_ss_f(l: &Launch, lid0: u32, x0: u32, x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x1;
	} else {
		t0 = x0;
	}
	res = t0;
	return res;
}

/// `ukl_max`.
#[inline(always)]
unsafe fn b90_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(x1);
	let t1 = clt_r(x0, t0);
	let mut t2 = [Z; 8];
	let t3 = and_r(live, t1);
	let t4 = bic_r(live, t1);
	{
		let t5 = splat(x1);
		t2 = bsl_r(t3, t5, t2);
	}
	{
		t2 = bsl_r(t4, x0, t2);
	}
	res = t2;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b91_llls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add_r(x1, x2);
	let t1 = clt_r(t0, x1);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t1[r]));
	let t3 = cat_w(lo(t0), t2);
	let t4 = b97_lls_p(l, lid0, live, x0, t3, x3);
	x4 = t4;
	let t5: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t5 = x4;
	} else {
		let t6 = b98_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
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

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b92_lai168s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b83_lai168s_p(l, lid0, live, x0, x1b, x1i, (20u32).wrapping_add((4u32).wrapping_mul(x2)));
	res = t0;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b93_lssls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b99_lsls_p(l, lid0, live, x0, x2, x3, x4);
	res = t0;
	return res;
}


/// `ukl_min`.
#[inline(always)]
unsafe fn b94_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

/// `ukl_popcount64`.
#[inline(always)]
unsafe fn b95_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[(r + 8)]))))));
	res = t0;
	return res;
}

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b96_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u64 {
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

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b96_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(8u32);
	let t1 = cge_r(x0, t0);
	let mut t2 = [Z; 16];
	let t3 = and_r(live, t1);
	let t4 = bic_r(live, t1);
	{
		let t5 = splat64(!(0u64));
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = mul_r(x0, t0);
		let t7: u64 = 1u64;
		let t8 = splat((t7) as u32);
		let t9: [uint32x4_t; 8] = lo(t6);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t9[r], vdupq_n_u32(63)));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t8[r], vreinterpretq_s32_u32(t10[r])));
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t8[r], vsubq_s32(vreinterpretq_s32_u32(t10[r]), vdupq_n_s32(32))));
		let t13 = cat_w(t11, t12);
		let t14: u64 = 1u64;
		let t15 = splat((t14) as u32);
		let t16 = clt_r(lo(t13), t15);
		let t17 = sub_r(lo(t13), t15);
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t13[(r + 8)], Z, t16[r]));
		let t19 = cat_w(t17, t18);
		t2 = bsl_w(t4, t19, t2);
	}
	res = t2;
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b97_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x1[r]));
		let t1 = clt_r(t0, lo(x0));
		let t2 = adc_r(hi(x0), hi(x1), t1);
		let t3 = cat_w(lo(t0), t2);
		let t4: [uint32x4_t; 8] = lo(t3);
		let t5: [uint32x4_t; 8] = hi(t3);
		let t6 = addrs(t4, t5, live);
		let mut t7 = [Z; 16];
		t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
		res = t7;
		return res;
	}
	if ((x2) == (4u32)) {
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x1[r]));
		let t9 = clt_r(t8, lo(x0));
		let t10 = adc_r(hi(x0), hi(x1), t9);
		let t11 = cat_w(lo(t8), t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		let t13: [uint32x4_t; 8] = hi(t11);
		let t14 = addrs(t12, t13, live);
		let mut t15 = [Z; 8];
		t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
		let t16 = cat_w(lo(t15), [Z; 8]);
		res = t16;
		return res;
	}
	if ((x2) == (2u32)) {
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x1[r]));
		let t18 = clt_r(t17, lo(x0));
		let t19 = adc_r(hi(x0), hi(x1), t18);
		let t20 = cat_w(lo(t17), t19);
		let t21: [uint32x4_t; 8] = lo(t20);
		let t22: [uint32x4_t; 8] = hi(t20);
		let t23 = addrs(t21, t22, live);
		let mut t24 = [Z; 8];
		t24 = ldj_u16(|j| (t23[j] as *const u8) as *const u8);
		let t25 = cat_w(lo(t24), [Z; 8]);
		res = t25;
		return res;
	}
	if ((x2) == (1u32)) {
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x1[r]));
		let t27 = clt_r(t26, lo(x0));
		let t28 = adc_r(hi(x0), hi(x1), t27);
		let t29 = cat_w(lo(t26), t28);
		let t30: [uint32x4_t; 8] = lo(t29);
		let t31: [uint32x4_t; 8] = hi(t29);
		let t32 = addrs(t30, t31, live);
		let mut t33 = [Z; 8];
		t33 = ldj_u8(|j| (t32[j] as *const u8) as *const u8);
		let t34 = cat_w(lo(t33), [Z; 8]);
		res = t34;
		return res;
	}
	let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x1[r]));
	let t36 = clt_r(t35, lo(x0));
	let t37 = adc_r(hi(x0), hi(x1), t36);
	let t38 = cat_w(lo(t35), t37);
	let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x1[r]));
	let t40 = clt_r(t39, lo(x0));
	let t41 = adc_r(hi(x0), hi(x1), t40);
	let t42 = cat_w(lo(t39), t41);
	let t43: u64 = 7u64;
	let t44 = splat((t43) as u32);
	let t45 = and_r(lo(t42), t44);
	let t46 = clt_r(lo(t38), t45);
	let t47 = sub_r(lo(t38), t45);
	let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t38[(r + 8)], Z, t46[r]));
	let t49 = cat_w(t47, t48);
	x3 = t49;
	let t50: [uint32x4_t; 8] = lo(x3);
	let t51: [uint32x4_t; 8] = hi(x3);
	let t52 = addrs(t50, t51, live);
	let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x1[r]));
	let t54 = clt_r(t53, lo(x0));
	let t55 = adc_r(hi(x0), hi(x1), t54);
	let t56 = cat_w(lo(t53), t55);
	let t57: u64 = 7u64;
	let t58 = splat((t57) as u32);
	let t59 = and_r(lo(t56), t58);
	let t60 = splat(8u32);
	let t61 = mul_r(t59, t60);
	x4 = t61;
	let mut t62 = [Z; 16];
	t62 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
	let t63: [uint32x4_t; 8] = lo(x4);
	let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t63[r], vdupq_n_u32(63)));
	let t65: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t62[r], vnegq_s32(vreinterpretq_s32_u32(t64[r]))), vshlq_u32(t62[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t64[r])))));
	let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t62[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t64[r]))));
	let t67 = cat_w(t65, t66);
	x5 = t67;
	let t68 = [Z; 8];
	let t69 = cne_r(x4, t68);
	let t70 = splat((x2).wrapping_mul(8u32));
	let t71 = add_r(x4, t70);
	let t72 = splat(64u32);
	let t73 = cgt_r(t71, t72);
	let t74 = and_r(t69, t73);
	let mut t75 = [Z; 16];
	let t76 = and_r(live, t74);
	let t77 = bic_r(live, t74);
	{
		let t78: u64 = (1u64).wrapping_mul(8u64);
		let t79 = splat((t78) as u32);
		let t80 = splat(((t78) >> 32) as u32);
		let t81 = add_r(lo(x3), t79);
		let t82 = clt_r(t81, lo(x3));
		let t83 = adc_r(hi(x3), t80, t82);
		let t84 = cat_w(lo(t81), t83);
		let t85: [usize; 32] = core::array::from_fn(|j| t52[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let mut t86 = [Z; 16];
		t86 = ldj_u64(|j| (t85[j] as *const u8) as *const u8);
		let t87 = sub_r(t72, x4);
		let t88: [uint32x4_t; 8] = lo(t87);
		let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t88[r], vdupq_n_u32(63)));
		let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t86[r], vreinterpretq_s32_u32(t89[r])));
		let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t86[(r + 8)], vreinterpretq_s32_u32(t89[r])), vshlq_u32(t86[r], vsubq_s32(vreinterpretq_s32_u32(t89[r]), vdupq_n_s32(32)))));
		let t92 = cat_w(t90, t91);
		let t93: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x5[r], t92[r]));
		let t94: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x5[(r + 8)], t92[(r + 8)]));
		let t95 = cat_w(t93, t94);
		t75 = bsl_w(t76, t95, t75);
	}
	{
		t75 = bsl_w(t77, x5, t75);
	}
	res = t75;
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b97_lal1s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0: [uint32x4_t; 8] = lo(x1i);
		let t1: u64 = ((x1b) as usize as u64);
		let t2 = splat((t1) as u32);
		let t3 = splat(((t1) >> 32) as u32);
		let t4 = add_r(t2, t0);
		let t5 = clt_r(t4, t2);
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t3[r], Z, t5[r]));
		let t7 = cat_w(lo(t4), t6);
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t7[r]));
		let t9 = clt_r(t8, lo(x0));
		let t10 = adc_r(hi(x0), hi(t7), t9);
		let t11 = cat_w(lo(t8), t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		let t13: [uint32x4_t; 8] = hi(t11);
		let t14 = addrs(t12, t13, live);
		let mut t15 = [Z; 16];
		t15 = ldj_u64(|j| (t14[j] as *const u8) as *const u8);
		res = t15;
		return res;
	}
	if ((x2) == (4u32)) {
		let t16: [uint32x4_t; 8] = lo(x1i);
		let t17: u64 = ((x1b) as usize as u64);
		let t18 = splat((t17) as u32);
		let t19 = splat(((t17) >> 32) as u32);
		let t20 = add_r(t18, t16);
		let t21 = clt_r(t20, t18);
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t19[r], Z, t21[r]));
		let t23 = cat_w(lo(t20), t22);
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t23[r]));
		let t25 = clt_r(t24, lo(x0));
		let t26 = adc_r(hi(x0), hi(t23), t25);
		let t27 = cat_w(lo(t24), t26);
		let t28: [uint32x4_t; 8] = lo(t27);
		let t29: [uint32x4_t; 8] = hi(t27);
		let t30 = addrs(t28, t29, live);
		let mut t31 = [Z; 8];
		t31 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
		let t32 = cat_w(lo(t31), [Z; 8]);
		res = t32;
		return res;
	}
	if ((x2) == (2u32)) {
		let t33: [uint32x4_t; 8] = lo(x1i);
		let t34: u64 = ((x1b) as usize as u64);
		let t35 = splat((t34) as u32);
		let t36 = splat(((t34) >> 32) as u32);
		let t37 = add_r(t35, t33);
		let t38 = clt_r(t37, t35);
		let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t36[r], Z, t38[r]));
		let t40 = cat_w(lo(t37), t39);
		let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t40[r]));
		let t42 = clt_r(t41, lo(x0));
		let t43 = adc_r(hi(x0), hi(t40), t42);
		let t44 = cat_w(lo(t41), t43);
		let t45: [uint32x4_t; 8] = lo(t44);
		let t46: [uint32x4_t; 8] = hi(t44);
		let t47 = addrs(t45, t46, live);
		let mut t48 = [Z; 8];
		t48 = ldj_u16(|j| (t47[j] as *const u8) as *const u8);
		let t49 = cat_w(lo(t48), [Z; 8]);
		res = t49;
		return res;
	}
	if ((x2) == (1u32)) {
		let t50: [uint32x4_t; 8] = lo(x1i);
		let t51: u64 = ((x1b) as usize as u64);
		let t52 = splat((t51) as u32);
		let t53 = splat(((t51) >> 32) as u32);
		let t54 = add_r(t52, t50);
		let t55 = clt_r(t54, t52);
		let t56: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t53[r], Z, t55[r]));
		let t57 = cat_w(lo(t54), t56);
		let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t57[r]));
		let t59 = clt_r(t58, lo(x0));
		let t60 = adc_r(hi(x0), hi(t57), t59);
		let t61 = cat_w(lo(t58), t60);
		let t62: [uint32x4_t; 8] = lo(t61);
		let t63: [uint32x4_t; 8] = hi(t61);
		let t64 = addrs(t62, t63, live);
		let mut t65 = [Z; 8];
		t65 = ldj_u8(|j| (t64[j] as *const u8) as *const u8);
		let t66 = cat_w(lo(t65), [Z; 8]);
		res = t66;
		return res;
	}
	let t67: [uint32x4_t; 8] = lo(x1i);
	let t68: u64 = ((x1b) as usize as u64);
	let t69 = splat((t68) as u32);
	let t70 = splat(((t68) >> 32) as u32);
	let t71 = add_r(t69, t67);
	let t72 = clt_r(t71, t69);
	let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t70[r], Z, t72[r]));
	let t74 = cat_w(lo(t71), t73);
	let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t74[r]));
	let t76 = clt_r(t75, lo(x0));
	let t77 = adc_r(hi(x0), hi(t74), t76);
	let t78 = cat_w(lo(t75), t77);
	let t79: [uint32x4_t; 8] = lo(x1i);
	let t80: u64 = ((x1b) as usize as u64);
	let t81 = splat((t80) as u32);
	let t82 = splat(((t80) >> 32) as u32);
	let t83 = add_r(t81, t79);
	let t84 = clt_r(t83, t81);
	let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t82[r], Z, t84[r]));
	let t86 = cat_w(lo(t83), t85);
	let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t86[r]));
	let t88 = clt_r(t87, lo(x0));
	let t89 = adc_r(hi(x0), hi(t86), t88);
	let t90 = cat_w(lo(t87), t89);
	let t91: u64 = 7u64;
	let t92 = splat((t91) as u32);
	let t93 = and_r(lo(t90), t92);
	let t94 = clt_r(lo(t78), t93);
	let t95 = sub_r(lo(t78), t93);
	let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t78[(r + 8)], Z, t94[r]));
	let t97 = cat_w(t95, t96);
	x3 = t97;
	let t98: [uint32x4_t; 8] = lo(x3);
	let t99: [uint32x4_t; 8] = hi(x3);
	let t100 = addrs(t98, t99, live);
	let t101: [uint32x4_t; 8] = lo(x1i);
	let t102: u64 = ((x1b) as usize as u64);
	let t103 = splat((t102) as u32);
	let t104 = splat(((t102) >> 32) as u32);
	let t105 = add_r(t103, t101);
	let t106 = clt_r(t105, t103);
	let t107: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t104[r], Z, t106[r]));
	let t108 = cat_w(lo(t105), t107);
	let t109: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t108[r]));
	let t110 = clt_r(t109, lo(x0));
	let t111 = adc_r(hi(x0), hi(t108), t110);
	let t112 = cat_w(lo(t109), t111);
	let t113: u64 = 7u64;
	let t114 = splat((t113) as u32);
	let t115 = and_r(lo(t112), t114);
	let t116 = splat(8u32);
	let t117 = mul_r(t115, t116);
	x4 = t117;
	let mut t118 = [Z; 16];
	t118 = ldj_u64(|j| (t100[j] as *const u8) as *const u8);
	let t119: [uint32x4_t; 8] = lo(x4);
	let t120: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t119[r], vdupq_n_u32(63)));
	let t121: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t118[r], vnegq_s32(vreinterpretq_s32_u32(t120[r]))), vshlq_u32(t118[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t120[r])))));
	let t122: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t118[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t120[r]))));
	let t123 = cat_w(t121, t122);
	x5 = t123;
	let t124 = [Z; 8];
	let t125 = cne_r(x4, t124);
	let t126 = splat((x2).wrapping_mul(8u32));
	let t127 = add_r(x4, t126);
	let t128 = splat(64u32);
	let t129 = cgt_r(t127, t128);
	let t130 = and_r(t125, t129);
	let mut t131 = [Z; 16];
	let t132 = and_r(live, t130);
	let t133 = bic_r(live, t130);
	{
		let t134: u64 = (1u64).wrapping_mul(8u64);
		let t135 = splat((t134) as u32);
		let t136 = splat(((t134) >> 32) as u32);
		let t137 = add_r(lo(x3), t135);
		let t138 = clt_r(t137, lo(x3));
		let t139 = adc_r(hi(x3), t136, t138);
		let t140 = cat_w(lo(t137), t139);
		let t141: [usize; 32] = core::array::from_fn(|j| t100[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let mut t142 = [Z; 16];
		t142 = ldj_u64(|j| (t141[j] as *const u8) as *const u8);
		let t143 = sub_r(t128, x4);
		let t144: [uint32x4_t; 8] = lo(t143);
		let t145: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t144[r], vdupq_n_u32(63)));
		let t146: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t142[r], vreinterpretq_s32_u32(t145[r])));
		let t147: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t142[(r + 8)], vreinterpretq_s32_u32(t145[r])), vshlq_u32(t142[r], vsubq_s32(vreinterpretq_s32_u32(t145[r]), vdupq_n_s32(32)))));
		let t148 = cat_w(t146, t147);
		let t149: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x5[r], t148[r]));
		let t150: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x5[(r + 8)], t148[(r + 8)]));
		let t151 = cat_w(t149, t150);
		t131 = bsl_w(t132, t151, t131);
	}
	{
		t131 = bsl_w(t133, x5, t131);
	}
	res = t131;
	return res;
}

/// `ukl_mask64`.
#[inline(always)]
unsafe fn b98_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u64 {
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
unsafe fn b99_lsls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b97_lal1s_p(l, lid0, live, x0, ((((x1) as u64)) as usize as *const u8), x2, x3);
	x4 = t0;
	let t1: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t1 = x4;
	} else {
		let t2 = b98_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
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
pub unsafe fn intern_scan_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "intern_scan: a group of one SIMD group (32 threads)");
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
	let mut t5211: bool = !(arg6).is_null();
	if t5211 {
		let mut t5212: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t5212 {
			t5212 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t5213: bool = t5212;
		if !t5213 {
			t5213 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t5211 = t5213;
	}
	if t5211 {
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
