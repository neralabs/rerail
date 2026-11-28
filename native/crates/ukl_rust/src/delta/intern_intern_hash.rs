//! `intern_hash` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `intern_hash_inner`.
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
	let mut x12: u32 = 0;
	let mut x13 = [Z; 8];
	let mut x14 = [Z; 8];
	let mut x15 = [Z; 16];
	let mut x16 = [Z; 16];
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
			let t72 = b3_r0ll_p(l, lid0, live, arg0, arg1_w, arg2_w);
			let t73: u64 = (2u64).wrapping_mul(4u64);
			let t74 = splat((t73) as u32);
			let t75 = splat(((t73) >> 32) as u32);
			let t76 = add_r(lo(arg1_w), t74);
			let t77 = clt_r(t76, lo(arg1_w));
			let t78 = adc_r(hi(arg1_w), t75, t77);
			let t79 = cat_w(lo(t76), t78);
			let t80: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(((2u64).wrapping_mul(4u64)) as u64 as usize));
			let mut t81 = [Z; 8];
			t81 = ldj_u32(|j| (t80[j] as *const u8) as *const u8);
			let t82 = b5_r0l_p(l, lid0, live, arg0, t81);
			let t83 = b4_l_p(l, lid0, live, t82);
			let t84 = b6_ai168l_p(l, lid0, live, (t72.as_ptr() as *const u8), 0u32, x9);
			x13 = t4;
			x14 = t4;
			let t85 = iota(0u32);
			let t86 = ix_on(live, t85);
			let t87 = ld_u8(((t84.as_ptr() as *const u8)).wrapping_add((48u64) as usize) as *const u8, t86, 56);
			let t88 = tst_r(t87, t87);
			let t89 = and_r(live, t88);
			if any(&t89) {
				let t90 = b8_ai56_p(l, lid0, t89, (t84.as_ptr() as *const u8), 0u32);
				let t91 = b7_ai16ai56l_p(l, lid0, t89, (t83.as_ptr() as *const u8), 0u32, (t84.as_ptr() as *const u8), 0u32, t90);
				x13 = bsl_r(t89, t91, x13);
				let t92 = ceq_r(x13, t8);
				let t93 = and_r(t89, t92);
				if any(&t93) {
					let t94 = ix_on(t93, t85);
					let t95 = ld_u8(((t84.as_ptr() as *const u8)).wrapping_add((49u64) as usize) as *const u8, t94, 56);
					let t96 = tst_r(t95, t95);
					let mut t97 = [Z; 8];
					let t98 = and_r(t93, t96);
					let t99 = bic_r(t93, t96);
					{
						t97 = bsl_r(t98, t8, t97);
					}
					{
						let t100 = splat(4294967294u32);
						t97 = bsl_r(t99, t100, t97);
					}
					x13 = bsl_r(t93, t97, x13);
				}
			}
			let t101 = ix_on(live, t85);
			let t102 = ld_u8(((t84.as_ptr() as *const u8)).wrapping_add((50u64) as usize) as *const u8, t101, 56);
			let t103 = tst_r(t102, t102);
			let t104 = and_r(live, t103);
			if any(&t104) {
				let t105 = b8_ai56_p(l, lid0, t104, ((t84.as_ptr() as *const u8)).wrapping_add((24u64) as usize), 0u32);
				let t106 = b7_ai16ai56l_p(l, lid0, t104, (t83.as_ptr() as *const u8), 0u32, ((t84.as_ptr() as *const u8)).wrapping_add((24u64) as usize), 0u32, t105);
				x14 = bsl_r(t104, t106, x14);
				let t107 = ceq_r(x14, t8);
				let t108 = and_r(t104, t107);
				{
					x14 = bsl_r(t108, t8, x14);
				}
			}
			let t109: u64 = (3u64).wrapping_mul(4u64);
			let t110 = splat((t109) as u32);
			let t111 = splat(((t109) >> 32) as u32);
			let t112 = add_r(lo(arg1_w), t110);
			let t113 = clt_r(t112, lo(arg1_w));
			let t114 = adc_r(hi(arg1_w), t111, t113);
			let t115 = cat_w(lo(t112), t114);
			let t116: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(((3u64).wrapping_mul(4u64)) as u64 as usize));
			let mut t117 = [Z; 8];
			t117 = ldj_u32(|j| (t116[j] as *const u8) as *const u8);
			let t118 = b5_r0l_p(l, lid0, live, arg0, t117);
			x15 = t118;
			let t119: [uint32x4_t; 8] = lo(x15);
			let t120: [uint32x4_t; 8] = hi(x15);
			let t121 = addrs(t119, t120, live);
			let t122 = b9_ai168l_p(l, lid0, live, (t72.as_ptr() as *const u8), 0u32, x9);
			x16 = t122;
			let t123: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x15[r], x16[r]));
			let t124 = clt_r(t123, lo(x15));
			let t125 = adc_r(hi(x15), hi(x16), t124);
			let t126 = cat_w(lo(t123), t125);
			let t127 = words16(t126);
			let t128 = words8(x13);
			let t129 = words8(live);
			for j in 0..32 { if t129[j] != 0 { ((((t127[32 + j] as u64) << 32 | t127[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t128[j]); } }
			let t130: u64 = 4u64;
			let t131 = splat((t130) as u32);
			let t132 = add_r(lo(x16), t131);
			let t133 = clt_r(t132, lo(x16));
			let t134: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x16[(r + 8)], Z, t133[r]));
			let t135 = cat_w(lo(t132), t134);
			let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x15[r], t135[r]));
			let t137 = clt_r(t136, lo(x15));
			let t138 = adc_r(hi(x15), hi(t135), t137);
			let t139 = cat_w(lo(t136), t138);
			let t140 = words16(t139);
			let t141 = words8(x14);
			let t142 = words8(live);
			for j in 0..32 { if t142[j] != 0 { ((((t140[32 + j] as u64) << 32 | t140[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t141[j]); } }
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
	let t0 = b10_ls_f(l, lid0, x0, x1);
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

/// `doc_of`.
#[inline(always)]
unsafe fn b3_r0ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [[u8; 168]; 32] {
	let mut x3_0 = [Z; 16];
	let mut x3_16 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x2);
	let t1: [uint32x4_t; 8] = hi(x2);
	let t2 = addrs(t0, t1, live);
	let mut t3 = [Z; 16];
	t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = t3;
	let t4: u64 = 16u64;
	let t5 = splat((t4) as u32);
	let t6 = add_r(lo(x2), t5);
	let t7 = clt_r(t6, lo(x2));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t7[r]));
	let t9 = cat_w(lo(t6), t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11: [uint32x4_t; 8] = hi(t9);
	let t12 = addrs(t10, t11, live);
	let mut t13 = [Z; 16];
	t13 = ldj_u64(|j| (t12[j] as *const u8) as *const u8);
	x3_16 = t13;
	let t14: u64 = (0u64).wrapping_mul(4u64);
	let t15 = splat((t14) as u32);
	let t16 = splat(((t14) >> 32) as u32);
	let t17 = add_r(lo(x1), t15);
	let t18 = clt_r(t17, lo(x1));
	let t19 = adc_r(hi(x1), t16, t18);
	let t20 = cat_w(lo(t17), t19);
	let t21: [uint32x4_t; 8] = lo(t20);
	let t22: [uint32x4_t; 8] = hi(t20);
	let t23 = addrs(t21, t22, live);
	let mut t24 = [Z; 8];
	t24 = ldj_u32(|j| (t23[j] as *const u8) as *const u8);
	let t25 = b5_r0l_p(l, lid0, live, arg0, t24);
	let t26: u64 = (1u64).wrapping_mul(4u64);
	let t27 = splat((t26) as u32);
	let t28 = splat(((t26) >> 32) as u32);
	let t29 = add_r(lo(x1), t27);
	let t30 = clt_r(t29, lo(x1));
	let t31 = adc_r(hi(x1), t28, t30);
	let t32 = cat_w(lo(t29), t31);
	let t33: [uint32x4_t; 8] = lo(t32);
	let t34: [uint32x4_t; 8] = hi(t32);
	let t35 = addrs(t33, t34, live);
	let mut t36 = [Z; 8];
	t36 = ldj_u32(|j| (t35[j] as *const u8) as *const u8);
	let t37 = b5_r0l_p(l, lid0, live, arg0, t36);
	let t38: u64 = (3u64).wrapping_mul(4u64);
	let t39 = splat((t38) as u32);
	let t40 = splat(((t38) >> 32) as u32);
	let t41 = add_r(lo(x1), t39);
	let t42 = clt_r(t41, lo(x1));
	let t43 = adc_r(hi(x1), t40, t42);
	let t44 = cat_w(lo(t41), t43);
	let t45: [uint32x4_t; 8] = lo(t44);
	let t46: [uint32x4_t; 8] = hi(t44);
	let t47 = addrs(t45, t46, live);
	let mut t48 = [Z; 8];
	t48 = ldj_u32(|j| (t47[j] as *const u8) as *const u8);
	let t49 = b5_r0l_p(l, lid0, live, arg0, t48);
	let t50: u64 = (4u64).wrapping_mul(4u64);
	let t51 = splat((t50) as u32);
	let t52 = splat(((t50) >> 32) as u32);
	let t53 = add_r(lo(x1), t51);
	let t54 = clt_r(t53, lo(x1));
	let t55 = adc_r(hi(x1), t52, t54);
	let t56 = cat_w(lo(t53), t55);
	let t57: [uint32x4_t; 8] = lo(t56);
	let t58: [uint32x4_t; 8] = hi(t56);
	let t59 = addrs(t57, t58, live);
	let mut t60 = [Z; 8];
	t60 = ldj_u32(|j| (t59[j] as *const u8) as *const u8);
	let t61 = b5_r0l_p(l, lid0, live, arg0, t60);
	let t62 = b11_llllll_p(l, lid0, live, t25, x3_0, t37, x3_16, t49, t61);
	for j in 0..32 { { res[j] = (((t62.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `atoms_of`.
#[inline(always)]
unsafe fn b4_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [[u8; 16]; 32] {
	let mut x1_0 = [Z; 16];
	let mut x1_8 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 16]; 32] = [[0u8; 16]; 32];
	if !any(&live) { return res; }
	let t0 = splat64((((0usize as *const u8)) as usize as u64));
	x1_0 = t0;
	let t1: [uint32x4_t; 8] = lo(x1_0);
	let t2: [uint32x4_t; 8] = hi(x1_0);
	let t3 = addrs(t1, t2, live);
	let t4 = splat64(0u64);
	x1_8 = t4;
	x1_0 = x0;
	let t5: [uint32x4_t; 8] = lo(x1_0);
	let t6: [uint32x4_t; 8] = hi(x1_0);
	let t7 = addrs(t5, t6, live);
	let t8: u64 = 40u64;
	let t9 = splat((t8) as u32);
	let t10 = add_r(lo(x0), t9);
	let t11 = clt_r(t10, lo(x0));
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t11[r]));
	let t13 = cat_w(lo(t10), t12);
	let t14: [uint32x4_t; 8] = lo(t13);
	let t15: [uint32x4_t; 8] = hi(t13);
	let t16 = addrs(t14, t15, live);
	let mut t17 = [Z; 16];
	t17 = ldj_u64(|j| (t16[j] as *const u8) as *const u8);
	x1_8 = t17;
	let mut t18 = [[0u8; 16]; 32];
	let t19 = words16(x1_0);
	let t20 = words16(x1_8);
	for j in 0..32 { (t18[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t19[32 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8)); (t18[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(((t20[32 + j] as u64) << 32 | t20[j] as u64)); }
	for j in 0..32 { { res[j] = (((t18.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b5_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b12_r0l_p(l, lid0, live, arg0, x1);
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

/// `names_of`.
#[inline(always)]
unsafe fn b6_ai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [[u8; 56]; 32] {
	let mut x3 = [[0u8; 56]; 32];
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res: [[u8; 56]; 32] = [[0u8; 56]; 32];
	if !any(&live) { return res; }
	let t0 = b13_ai168l_p(l, lid0, live, x0b, x0i, x1);
	x2 = t0;
	let t1 = b14_ai168l_p(l, lid0, live, x0b, x0i, x1);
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
			let t20 = b15_ai168l_p(l, lid0, t18, x0b, x0i, x1);
			t19 = bsl_r(t18, t20, t19);
		}
		t15 = bsl_r(t14, t19, t15);
	}
	let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t15[r]));
	let t22 = words8(t9);
	stj_u8(live, t21, |j| (((x3.as_mut_ptr() as *const u8)).wrapping_add((48u64) as usize) as *mut u8).add(t22[j] as usize * 56));
	let t23 = b16_ai168lai56_p(l, lid0, live, x0b, x0i, x1, ((x3.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize), 0u32);
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t23[r]));
	let t25 = words8(t9);
	stj_u8(live, t24, |j| (((x3.as_mut_ptr() as *const u8)).wrapping_add((50u64) as usize) as *mut u8).add(t25[j] as usize * 56));
	for j in 0..32 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `atoms_find`.
#[inline(always)]
unsafe fn b7_ai16ai56l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 16];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 16];
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 16];
	let mut x10 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b17_ai16s_p(l, lid0, live, x0b, x0i, 0u32);
	x3 = t0;
	let t1 = b17_ai16s_p(l, lid0, live, x0b, x0i, 32u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x3[r], t1[r]));
	let t3 = clt_r(t2, lo(x3));
	let t4 = adc_r(hi(x3), hi(t1), t3);
	let t5 = cat_w(lo(t2), t4);
	x4 = t5;
	let t6 = b17_ai16s_p(l, lid0, live, x0b, x0i, 48u32);
	x5 = t6;
	let t7 = b18_ai16ss_p(l, lid0, live, x0b, x0i, 80u32, 8u32);
	x6 = t7;
	let t8: u64 = 18446744069414584320u64;
	let t9 = splat((t8) as u32);
	let t10 = splat(((t8) >> 32) as u32);
	let t11 = and_r(lo(x2), t9);
	let t12 = and_r(hi(x2), t10);
	let t13 = cat_w(t11, t12);
	x7 = t13;
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x2[r], x5[r]));
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x2[(r + 8)], x5[(r + 8)]));
	let t16 = cat_w(t14, t15);
	x8 = t16;
	let mut t17 = live;
	loop {
		// Lanes part: each its own rounds.
		let t18 = splat(if true { u32::MAX } else { 0 });
		t17 = and_r(t17, t18);
		if !(any(&t17)) { break; }
		let t19 = iota(x0i);
		let t20 = ix_on(t17, t19);
		let t21 = ld_u64(x0b as *const u8, t20, 16);
		let t22: u64 = 8u64;
		let t23 = splat((t22) as u32);
		let t24 = mulhi_r(t23, lo(x8));
		let t25 = mul_r(t23, lo(x8));
		let t26 = mla_r(t24, t23, hi(x8));
		let t27 = cat_w(t25, t26);
		let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x6[r], t27[r]));
		let t29 = clt_r(t28, lo(x6));
		let t30 = adc_r(hi(x6), hi(t27), t29);
		let t31 = cat_w(lo(t28), t30);
		let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t21[r], t31[r]));
		let t33 = clt_r(t32, lo(t21));
		let t34 = adc_r(hi(t21), hi(t31), t33);
		let t35 = cat_w(lo(t32), t34);
		let t36: [uint32x4_t; 8] = lo(t35);
		let t37: [uint32x4_t; 8] = hi(t35);
		let t38 = addrs(t36, t37, t17);
		let mut t39 = [Z; 16];
		t39 = ldj_u64(|j| (t38[j] as *const u8) as *const u8);
		x9 = t39;
		let t40: u64 = 0u64;
		let t41 = splat((t40) as u32);
		let t42: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x9[r], x9[(r + 8)], t41[r], Z));
		let t43 = and_r(t17, t42);
		{
			let t44 = splat(4294967295u32);
			res = bsl_r(t43, t44, res);
			live = bic_r(live, t43);
		}
		let t45 = and_r(t17, live);
		if any(&t45) {
			let t46: [uint32x4_t; 8] = lo(x9);
			let t47 = splat(1u32);
			let t48 = sub_r(t46, t47);
			x10 = t48;
			let t49: u64 = 18446744069414584320u64;
			let t50 = splat((t49) as u32);
			let t51 = splat(((t49) >> 32) as u32);
			let t52 = and_r(lo(x9), t50);
			let t53 = and_r(hi(x9), t51);
			let t54 = cat_w(t52, t53);
			let t55: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t54[r], t54[(r + 8)], x7[r], x7[(r + 8)]));
			let t56: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x10[r], Z, x3[r], x3[(r + 8)]));
			let t57 = mvn_r(t56);
			let t58 = and_r(t55, t57);
			let t59: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x10[r], Z, x4[r], x4[(r + 8)]));
			let t60 = and_r(t58, t59);
			let t61 = and_r(t45, t60);
			let mut t62: [uint32x4_t; 8] = t60;
			if any(&t61) {
				let t63 = clt_r(x10, lo(x3));
				let t64 = sub_r(x10, lo(x3));
				let t65: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x3[(r + 8)], t63[r]));
				let t66 = cat_w(t64, t65);
				let t67 = b19_ai16lai56_p(l, lid0, t61, x0b, x0i, t66, x1b, x1i);
				t62 = bsl_r(t61, t67, t62);
			}
			let t68 = and_r(t45, t62);
			{
				res = bsl_r(t68, x10, res);
				live = bic_r(live, t68);
			}
		}
		let t69 = and_r(t17, live);
		let t70: u64 = 1u64;
		let t71 = splat((t70) as u32);
		let t72 = add_r(lo(x8), t71);
		let t73 = clt_r(t72, lo(x8));
		let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x8[(r + 8)], Z, t73[r]));
		let t75 = cat_w(lo(t72), t74);
		let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t75[r], x5[r]));
		let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t75[(r + 8)], x5[(r + 8)]));
		let t78 = cat_w(t76, t77);
		x8 = t78;
		t17 = and_r(t17, live);
	}
	res
}

/// `atom_hash`.
#[inline(always)]
unsafe fn b8_ai56_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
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
	let t4 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 56);
	x3 = t4;
	let t5 = [Z; 8];
	x6 = t5;
	let mut t6 = live;
	loop {
		// Lanes part: each its own rounds.
		let t7 = b20_ai56p7p7_p(l, lid0, t6, x0b, x0i, &mut x3, &mut x4);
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
				let t33 = b21_ll_p(l, lid0, t32, x1, x2);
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
		let t40 = b21_ll_p(l, lid0, t39, x1, x2);
		x1 = bsl_w(t39, t40, x1);
	}
	let t41 = b21_lal1_p(l, lid0, live, x1, core::ptr::null::<u8>(), x6);
	res = t41;
	return res;
}

/// `rr_sym_at`.
#[inline(always)]
unsafe fn b9_ai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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

/// `delta_wide`.
#[inline(always)]
unsafe fn b10_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: *const u8) -> [uint32x4_t; 16] {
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

/// `rr_of`.
#[inline(always)]
unsafe fn b11_llllll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 16]) -> [[u8; 168]; 32] {
	let mut x6 = [[0u8; 168]; 32];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x1[r]));
	let t1 = clt_r(t0, lo(x0));
	let t2 = adc_r(hi(x0), hi(x1), t1);
	let t3 = cat_w(lo(t0), t2);
	let t4 = iota(0u32);
	let t5 = words8(t4);
	stj_u64(live, t3, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t5[j] as usize * 168));
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x2[r], x3[r]));
	let t7 = clt_r(t6, lo(x2));
	let t8 = adc_r(hi(x2), hi(x3), t7);
	let t9 = cat_w(lo(t6), t8);
	let t10 = words8(t4);
	stj_u64(live, t9, |j| (((x6.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *mut u8).add(t10[j] as usize * 168));
	let t11 = words8(t4);
	stj_u64(live, x4, |j| (((x6.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *mut u8).add(t11[j] as usize * 168));
	let t12 = words8(t4);
	stj_u64(live, x5, |j| (((x6.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize) as *mut u8).add(t12[j] as usize * 168));
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (34u32))) { break; }
		let t13: u64 = (((352u32).wrapping_add((4u32).wrapping_mul(x7))) as u64);
		let t14 = splat((t13) as u32);
		let t15 = splat(((t13) >> 32) as u32);
		let t16 = add_r(lo(x4), t14);
		let t17 = clt_r(t16, lo(x4));
		let t18 = adc_r(hi(x4), t15, t17);
		let t19 = cat_w(lo(t16), t18);
		let t20: [uint32x4_t; 8] = lo(t19);
		let t21: [uint32x4_t; 8] = hi(t19);
		let t22 = addrs(t20, t21, live);
		let mut t23 = [Z; 8];
		t23 = ldj_u32(|j| (t22[j] as *const u8) as *const u8);
		let t24 = words8(t4);
		stj_u32(live, t23, |j| ((((x6.as_mut_ptr() as *const u8)).wrapping_add((32u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t24[j] as usize * 168));
		let t25 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	for j in 0..32 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `desc_row`.
#[inline(always)]
unsafe fn b12_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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

/// `rr_kind`.
#[inline(always)]
unsafe fn b13_ai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b22_ai168l_p(l, lid0, live, x0b, x0i, x1);
	let t1 = splat(65535u32);
	let t2 = and_r(t0, t1);
	res = t2;
	return res;
}

/// `rr_text`.
#[inline]
unsafe fn b14_ai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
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
	let t13 = b23_lai168l_p(l, lid0, live, t12, (x0b).wrapping_add((32u64) as usize), x0i, x1);
	x2_8 = t13;
	let t14 = ix_on(live, t5);
	let t15 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t14, 168);
	let t16 = b24_lai168l_p(l, lid0, live, t15, (x0b).wrapping_add((32u64) as usize), x0i, x1);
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
unsafe fn b15_ai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b25_ai168l_p(l, lid0, live, x0b, x0i, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = iota(x0i);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t5, 168);
		let t7 = b26_lai168l_p(l, lid0, t2, t6, (x0b).wrapping_add((32u64) as usize), x0i, x1);
		let t8 = splat(4294967295u32);
		let t9 = ceq_r(t7, t8);
		t3 = bsl_r(t2, t9, t3);
	}
	res = t3;
	return res;
}

/// `rr_string`.
#[inline]
unsafe fn b16_ai168lai56_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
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
	let t0 = b14_ai168l_p(l, lid0, live, x0b, x0i, x1);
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
	let t11 = b13_ai168l_p(l, lid0, live, x0b, x0i, x1);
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
		let t69 = b27_ai24_p(l, lid0, live, (t65.as_ptr() as *const u8), 0u32);
		res = bsl_r(live, t69, res);
		live = bic_r(live, live);
	}
	res
}

/// `atoms_word`.
#[inline(always)]
unsafe fn b17_ai16s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 16);
	let t5: u64 = ((x1) as u64);
	let t6 = splat((t5) as u32);
	let t7 = splat(((t5) >> 32) as u32);
	let t8 = add_r(lo(t4), t6);
	let t9 = clt_r(t8, lo(t4));
	let t10 = adc_r(hi(t4), t7, t9);
	let t11 = cat_w(lo(t8), t10);
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t2[r], t11[r]));
	let t13 = clt_r(t12, lo(t2));
	let t14 = adc_r(hi(t2), hi(t11), t13);
	let t15 = cat_w(lo(t12), t14);
	let t16: [uint32x4_t; 8] = lo(t15);
	let t17: [uint32x4_t; 8] = hi(t15);
	let t18 = addrs(t16, t17, live);
	let mut t19 = [Z; 16];
	t19 = ldj_u64(|j| (t18[j] as *const u8) as *const u8);
	res = t19;
	return res;
}

/// `atoms_span`.
#[inline(always)]
unsafe fn b18_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u64 {
    let a0: u64 = (x0.wrapping_add(8u64 as usize) as *const u64).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x3 = (a0).wrapping_add(((x1) as u64));
	res = (((x3) & (!((((x2).wrapping_sub(1u32)) as u64))))).wrapping_add(((((((a1.wrapping_add(x3 as usize) as *const i32).read_unaligned()) as i64)).wrapping_mul(((x2) as i64))) as u64));
	return res;
}

/// `atoms_span`.
#[inline(always)]
unsafe fn b18_ai16ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2: u32) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 16);
	let t3: u64 = ((x1) as u64);
	let t4 = splat((t3) as u32);
	let t5 = splat(((t3) >> 32) as u32);
	let t6 = add_r(lo(t2), t4);
	let t7 = clt_r(t6, lo(t2));
	let t8 = adc_r(hi(t2), t5, t7);
	let t9 = cat_w(lo(t6), t8);
	x3 = t9;
	let t10: u64 = !((((x2).wrapping_sub(1u32)) as u64));
	let t11 = splat((t10) as u32);
	let t12 = splat(((t10) >> 32) as u32);
	let t13 = and_r(lo(x3), t11);
	let t14 = and_r(hi(x3), t12);
	let t15 = cat_w(t13, t14);
	let t16 = ix_on(live, t0);
	let t17 = ld_u64(x0b as *const u8, t16, 16);
	let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t17[r], x3[r]));
	let t19 = clt_r(t18, lo(t17));
	let t20 = adc_r(hi(t17), hi(x3), t19);
	let t21 = cat_w(lo(t18), t20);
	let t22: [uint32x4_t; 8] = lo(t21);
	let t23: [uint32x4_t; 8] = hi(t21);
	let t24 = addrs(t22, t23, live);
	let mut t25 = [Z; 8];
	t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
	let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(t25[r]))));
	let t27 = cat_w(lo(t25), lo(t26));
	let t28: u64 = ((((x2) as i64)) as u64);
	let t29 = splat((t28) as u32);
	let t30 = splat(((t28) >> 32) as u32);
	let t31 = mulhi_r(lo(t27), t29);
	let t32 = mul_r(lo(t27), t29);
	let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t31[r], t27[r], t30[r]), t29[r], t27[(r + 8)]));
	let t34 = cat_w(t32, t33);
	let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t15[r], t34[r]));
	let t36 = clt_r(t35, lo(t15));
	let t37 = adc_r(hi(t15), hi(t34), t36);
	let t38 = cat_w(lo(t35), t37);
	res = t38;
	return res;
}

/// `atom_is`.
#[inline]
unsafe fn b19_ai16lai56_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 16];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b18_ai16ss_p(l, lid0, live, x0b, x0i, 88u32, 1u32);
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
				let t19 = b28_ss_f(l, lid0, (x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(16)), ((t16[32 + j] as u64) << 32 | t16[j] as u64));
				let t20: u64 = t19;
				t17[j] = t20 as u32;
				t17[32 + j] = (t20 >> 32) as u32;
			}
			t14 = regs16(t17);
		} else {
			let t21 = b28_ai16l_p(l, lid0, t6, x0b, x0i, t13);
			t14 = t21;
		}
		t4 = bsl_w(t6, t14, t4);
	}
	x4 = t4;
	let t22 = b28_ai16l_p(l, lid0, live, x0b, x0i, x1);
	x5 = t22;
	let t23 = iota(x2i);
	let t24 = ix_on(live, t23);
	let t25 = ld_u32((x2b).wrapping_add((8u64) as usize) as *const u8, t24, 56);
	x6 = t25;
	let mut t26 = live;
	loop {
		// Lanes part: each its own rounds.
		let t27 = b20_ai56p7p7_p(l, lid0, t26, x2b, x2i, &mut x6, &mut x7);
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
			let t38 = iota(x0i);
			let t39 = ix_on(t33, t38);
			let t40 = ld_u64(x0b as *const u8, t39, 16);
			let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x3[r], x4[r]));
			let t42 = clt_r(t41, lo(x3));
			let t43 = adc_r(hi(x3), hi(x4), t42);
			let t44 = cat_w(lo(t41), t43);
			let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t40[r], t44[r]));
			let t46 = clt_r(t45, lo(t40));
			let t47 = adc_r(hi(t40), hi(t44), t46);
			let t48 = cat_w(lo(t45), t47);
			let t49: [uint32x4_t; 8] = lo(t48);
			let t50: [uint32x4_t; 8] = hi(t48);
			let t51 = addrs(t49, t50, t33);
			let mut t52 = [Z; 8];
			t52 = ldj_u8(|j| (t51[j] as *const u8) as *const u8);
			let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x9)) & 31) as i32))));
			let t54 = splat(255u32);
			let t55 = and_r(t53, t54);
			let t56 = cne_r(t52, t55);
			let t57 = orr_r(t37, t56);
			let t58 = and_r(t33, t57);
			{
				let t59 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t58, t59, res);
				live = bic_r(live, t58);
			}
			let t60 = and_r(t33, live);
			let t61 = x9;
			x9 = (x9).wrapping_add(1u32);
			let t62: u64 = 1u64;
			let t63 = splat((t62) as u32);
			let t64 = add_r(lo(x4), t63);
			let t65 = clt_r(t64, lo(x4));
			let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t65[r]));
			let t67 = cat_w(lo(t64), t66);
			let t68 = x4;
			x4 = bsl_w(t60, t67, x4);
			t33 = and_r(t33, live);
		}
		t26 = and_r(t26, live);
	}
	if any(&live) {
		let t69 = [Z; 8];
		let t70 = ceq_r(x8, t69);
		let t71: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x4[r], x4[(r + 8)], x5[r], x5[(r + 8)]));
		let t72 = and_r(t70, t71);
		res = bsl_r(live, t72, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_next`.
#[inline(always)]
unsafe fn b20_ai24p7p7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
				let t71 = b29_sp7_p(l, lid0, t70, 92u32, &mut (*x2));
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
						let t95 = b29_sp7_p(l, lid0, t94, 34u32, &mut (*x2));
						let t96 = splat(t95);
						res = bsl_r(t94, t96, res);
						live = bic_r(live, t94);
					}
					let t97: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(1))));
					if any(&t97) {
						let t98 = b29_sp7_p(l, lid0, t97, 92u32, &mut (*x2));
						let t99 = splat(t98);
						res = bsl_r(t97, t99, res);
						live = bic_r(live, t97);
					}
					let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(2))));
					if any(&t100) {
						let t101 = b29_sp7_p(l, lid0, t100, 10u32, &mut (*x2));
						let t102 = splat(t101);
						res = bsl_r(t100, t102, res);
						live = bic_r(live, t100);
					}
					let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(3))));
					if any(&t103) {
						let t104 = b29_sp7_p(l, lid0, t103, 9u32, &mut (*x2));
						let t105 = splat(t104);
						res = bsl_r(t103, t105, res);
						live = bic_r(live, t103);
					}
					let t106: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(4))));
					if any(&t106) {
						let t107 = b29_sp7_p(l, lid0, t106, 13u32, &mut (*x2));
						let t108 = splat(t107);
						res = bsl_r(t106, t108, res);
						live = bic_r(live, t106);
					}
					let t109: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(5))));
					if any(&t109) {
						let t110 = b30_ai24p7_p(l, lid0, t109, x0b, x0i, &mut (*x1));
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
							let t116 = b31_lp7_p(l, lid0, t115, x7, &mut (*x2));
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
						let t120 = b29_sp7_p(l, lid0, t117, 92u32, &mut (*x2));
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
unsafe fn b20_ai56p7p7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 56);
	let t3 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t2);
	let t4 = and_r(live, t3);
	{
		let t5 = [Z; 8];
		res = bsl_r(t4, t5, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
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
		let t20 = ld_u8((x0b).wrapping_add((16u64) as usize) as *const u8, t19, 56);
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
				let t48 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t47, 56);
				let t49 = clt_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t48);
				let t50 = and_r(t46, t49);
				t44 = and_r(t44, t50);
				if !(any(&t44)) { break; }
				let t51 = ix_on(t44, t0);
				let t52 = ld_u64(x0b as *const u8, t51, 56);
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
			let t68 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t67, 56);
			let t69 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t68);
			let t70 = and_r(live, t69);
			if any(&t70) {
				let t71 = b29_sp7_p(l, lid0, t70, 92u32, &mut (*x2));
				let t72 = splat(t71);
				res = bsl_r(t70, t72, res);
				live = bic_r(live, t70);
			}
			if any(&live) {
				let t73 = ix_on(live, t0);
				let t74 = ld_u64(x0b as *const u8, t73, 56);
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
						let t95 = b29_sp7_p(l, lid0, t94, 34u32, &mut (*x2));
						let t96 = splat(t95);
						res = bsl_r(t94, t96, res);
						live = bic_r(live, t94);
					}
					let t97: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(1))));
					if any(&t97) {
						let t98 = b29_sp7_p(l, lid0, t97, 92u32, &mut (*x2));
						let t99 = splat(t98);
						res = bsl_r(t97, t99, res);
						live = bic_r(live, t97);
					}
					let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(2))));
					if any(&t100) {
						let t101 = b29_sp7_p(l, lid0, t100, 10u32, &mut (*x2));
						let t102 = splat(t101);
						res = bsl_r(t100, t102, res);
						live = bic_r(live, t100);
					}
					let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(3))));
					if any(&t103) {
						let t104 = b29_sp7_p(l, lid0, t103, 9u32, &mut (*x2));
						let t105 = splat(t104);
						res = bsl_r(t103, t105, res);
						live = bic_r(live, t103);
					}
					let t106: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(4))));
					if any(&t106) {
						let t107 = b29_sp7_p(l, lid0, t106, 13u32, &mut (*x2));
						let t108 = splat(t107);
						res = bsl_r(t106, t108, res);
						live = bic_r(live, t106);
					}
					let t109: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t92[r], vdupq_n_u32(5))));
					if any(&t109) {
						let t110 = b30_ai56p7_p(l, lid0, t109, x0b, x0i, &mut (*x1));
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
							let t116 = b31_lp7_p(l, lid0, t115, x7, &mut (*x2));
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
						let t120 = b29_sp7_p(l, lid0, t117, 92u32, &mut (*x2));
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

/// `atom_mix`.
#[inline(always)]
unsafe fn b21_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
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
unsafe fn b21_lal1_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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

/// `rr_entry`.
#[inline(always)]
unsafe fn b22_ai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((24u64) as usize) as *const u8, t1, 168);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 168);
	let t5 = b32_lai168l_p(l, lid0, live, t4, (x0b).wrapping_add((32u64) as usize), x0i, x1);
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
unsafe fn b23_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b34_lai168l_p(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = iota(x1i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u32((x1b).wrapping_add((((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t2, 168);
	let t4 = b33_ll_p(l, lid0, live, t0, t3);
	res = t4;
	return res;
}

/// `clif_f16_end`.
#[inline(always)]
unsafe fn b24_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b23_lai168l_p(l, lid0, live, x0, x1b, x1i, x2);
	x3 = t0;
	let t1 = b36_lai168l_p(l, lid0, live, x0, x1b, x1i, x2);
	let t2 = b35_ll_p(l, lid0, live, t1, x3);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32((x1b).wrapping_add((((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t4, 168);
	let t6 = b33_ll_p(l, lid0, live, t2, t5);
	res = t6;
	return res;
}

/// `rr_extra`.
#[inline(always)]
unsafe fn b25_ai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b22_ai168l_p(l, lid0, live, x0b, x0i, x1);
	let t1 = splat(2147483648u32);
	let t2 = and_r(t0, t1);
	let t3 = [Z; 8];
	let t4 = cne_r(t2, t3);
	res = t4;
	return res;
}

/// `clif_f16_first_child`.
#[inline(always)]
unsafe fn b26_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b37_lai168l_p(l, lid0, live, x0, x1b, x1i, x2);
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
unsafe fn b27_ai24_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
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
		let t4 = b20_ai24p7p7_p(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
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

/// `atoms_end`.
#[inline(always)]
unsafe fn b28_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64) -> u64 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	let t0 = b18_sss_f(l, lid0, x0, 64u32, 8u32);
	res = (a0.wrapping_add((t0).wrapping_add((8u64).wrapping_mul(x1)) as usize) as *const u64).read_unaligned();
	return res;
}

/// `atoms_end`.
#[inline(always)]
unsafe fn b28_ai16l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = b18_ai16ss_p(l, lid0, live, x0b, x0i, 64u32, 8u32);
	let t4: u64 = 8u64;
	let t5 = splat((t4) as u32);
	let t6 = mulhi_r(t5, lo(x1));
	let t7 = mul_r(t5, lo(x1));
	let t8 = mla_r(t6, t5, hi(x1));
	let t9 = cat_w(t7, t8);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t3[r], t9[r]));
	let t11 = clt_r(t10, lo(t3));
	let t12 = adc_r(hi(t3), hi(t9), t11);
	let t13 = cat_w(lo(t10), t12);
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t2[r], t13[r]));
	let t15 = clt_r(t14, lo(t2));
	let t16 = adc_r(hi(t2), hi(t13), t15);
	let t17 = cat_w(lo(t14), t16);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19: [uint32x4_t; 8] = hi(t17);
	let t20 = addrs(t18, t19, live);
	let mut t21 = [Z; 16];
	t21 = ldj_u64(|j| (t20[j] as *const u8) as *const u8);
	res = t21;
	return res;
}

/// `text_utf8`.
#[inline(always)]
unsafe fn b29_sp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32, x1: &mut [uint32x4_t; 8]) -> u32 {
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

/// `text_unicode`.
#[inline(always)]
unsafe fn b30_ai24p7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		let t57 = b38_llls_p(l, lid0, t52, t54, x2, t56, 4u32);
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
		let t63 = b39_lll_p(l, lid0, live, t62, x3, x4);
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
				let t112 = b38_llls_p(l, lid0, t105, t107, t109, t111, 4u32);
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
							let t127 = b39_sss_f(l, lid0, (((t122[32 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8), t123[j], t124[j]);
							t125[j] = vgetq_lane_u32::<0>(t127[0]);
						}
						t120 = regs8(t125);
					} else {
						let t128 = b39_lll_p(l, lid0, t116, t118, t119, x7);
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
				let t140 = b40_l_p(l, lid0, live, x6);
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
unsafe fn b30_ai56p7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 56);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 56);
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
						let mut t24: bool = ((x4_j) < ((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(56))) as usize as u64)) as u64)).wrapping_add(12u64) as *const u32).read_unaligned()));
						if t24 {
							t24 = (((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(56))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((x4_j) as u64) as usize) as *const u8).read_unaligned()) as i32)) != (125i32));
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
			let t28 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t27, 56);
			let t29 = clt_r(x4, t28);
			let t30 = ix_on(t20, t0);
			let t31 = ld_u64(x0b as *const u8, t30, 56);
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
		let t46 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t45, 56);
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
		let t54 = ld_u64(x0b as *const u8, t53, 56);
		let t55 = ix_on(t52, t0);
		let t56 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t55, 56);
		let t57 = b38_llls_p(l, lid0, t52, t54, x2, t56, 4u32);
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
		let t62 = ld_u64(x0b as *const u8, t61, 56);
		let t63 = b39_lll_p(l, lid0, live, t62, x3, x4);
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
			let t75 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t74, 56);
			let t76 = clt_r(t73, t75);
			let t77 = and_r(t71, t76);
			let t78 = ix_on(live, t0);
			let t79 = ld_u64(x0b as *const u8, t78, 56);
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
			let t92 = ld_u64(x0b as *const u8, t91, 56);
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
				let t107 = ld_u64(x0b as *const u8, t106, 56);
				let t108 = splat(2u32);
				let t109 = add_r(x5, t108);
				let t110 = ix_on(t105, t0);
				let t111 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t110, 56);
				let t112 = b38_llls_p(l, lid0, t105, t107, t109, t111, 4u32);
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
					let t118 = ld_u64(x0b as *const u8, t117, 56);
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
							let t127 = b39_sss_f(l, lid0, (((t122[32 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8), t123[j], t124[j]);
							t125[j] = vgetq_lane_u32::<0>(t127[0]);
						}
						t120 = regs8(t125);
					} else {
						let t128 = b39_lll_p(l, lid0, t116, t118, t119, x7);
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
				let t140 = b40_l_p(l, lid0, live, x6);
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

/// `text_utf8`.
#[inline(always)]
unsafe fn b31_lp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

/// `clif_f16_number`.
#[inline(always)]
unsafe fn b32_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t1 = b42_lai168sl_p(l, lid0, live, x0, x1b, x1i, 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = and_r(x2, t2);
	let t4 = b41_lai168lls_p(l, lid0, live, x0, x1b, x1i, t1, t3, 1u32);
	let t5: [uint32x4_t; 8] = lo(t4);
	x3 = t5;
	let t6 = b43_lai168s_p(l, lid0, live, x0, x1b, x1i, 76u32);
	x4 = t6;
	let t7 = clt_r(x3, x4);
	let t8 = and_r(live, t7);
	{
		res = bsl_r(t8, x3, res);
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t9 = b44_lai168sl_p(l, lid0, live, x0, x1b, x1i, 0u32, x2);
		let t10: [uint32x4_t; 8] = lo(t9);
		x5 = t10;
		let t11 = sub_r(x3, x4);
		let t12 = b43_lai168s_p(l, lid0, live, x0, x1b, x1i, 80u32);
		let t13 = mul_r(t11, t12);
		let t14 = add_r(x4, t13);
		let t15 = add_r(t14, x5);
		res = bsl_r(live, t15, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b33_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

/// `clif_f16_start_stated`.
#[inline(always)]
unsafe fn b34_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t1 = b45_lai168l_p(l, lid0, live, x0, x1b, x1i, x3);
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
		let t9 = b46_lai168s_p(l, lid0, live, x0, x1b, x1i, 1u32);
		let t10 = splat(1u32);
		let t11 = ceq_r(t9, t10);
		let t12 = and_r(live, t11);
		if any(&t12) {
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
			let t14 = b42_lai168sl_p(l, lid0, t12, x0, x1b, x1i, 2u32, t13);
			let t15 = splat(1023u32);
			let t16 = and_r(x5, t15);
			let t17 = b41_lai168lls_p(l, lid0, t12, x0, x1b, x1i, t14, t16, 8u32);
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
			let t68 = and_r(t12, t67);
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
				let t123 = b47_lai168sl_p(l, lid0, t121, x0, x1b, x1i, 1u32, x12);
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
unsafe fn b35_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
unsafe fn b36_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b34_lai168l_p(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = b48_lai168l_p(l, lid0, live, x0, x1b, x1i, x2);
	let t2 = add_r(t0, t1);
	res = t2;
	return res;
}

/// `clif_f16_size`.
#[inline(always)]
unsafe fn b37_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b49_lai168l_p(l, lid0, live, x0, x1b, x1i, x2);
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
				let t21 = b50_ss_f(l, lid0, t18[j], 1u32);
				t19[j] = t21;
			}
			t16 = regs8(t19);
		} else {
			let t22 = b50_ls_p(l, lid0, t10, t15, 1u32);
			t16 = t22;
		}
		t8 = bsl_r(t10, t16, t8);
	}
	res = t8;
	return res;
}

/// `text_ascii`.
#[inline(always)]
unsafe fn b38_llls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = add_r(x1, t0);
	let t2 = b33_ll_p(l, lid0, live, t1, x2);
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
unsafe fn b39_sss_f(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, x2: u32) -> [uint32x4_t; 8] {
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
unsafe fn b39_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], mut x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
unsafe fn b40_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b41_lssls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b51_lsls_p(l, lid0, live, x0, x2, x3, x4);
	res = t0;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b41_lai168lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b51_llls_p(l, lid0, live, x0, x2, x3, x4);
	res = t0;
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b42_lai168sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b43_lai168s_p(l, lid0, live, x0, x1b, x1i, 40u32);
	let t1 = mul_r(x3, t0);
	let t2 = b52_lai168s_p(l, lid0, live, x0, x1b, x1i, 0u32);
	let t3 = add_r(t1, t2);
	x4 = t3;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t4 = b43_lai168s_p(l, lid0, live, x0, x1b, x1i, 4u32);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(((10u32) & 31) as i32)));
	let t6 = sub_r(t4, t5);
	let t7 = b53_ls_p(l, lid0, live, t6, 1024u32);
	x5 = t7;
	let t8 = b52_lai168s_p(l, lid0, live, x0, x1b, x1i, x2);
	let t9 = mul_r(x5, t8);
	let t10 = add_r(x4, t9);
	res = t10;
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b43_lss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x1.wrapping_add(((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b43_lai168s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 8] {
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
unsafe fn b44_lssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: *const u8, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t0 = b43_lss_p(l, lid0, live, x0, x1, (44u32).wrapping_add((4u32).wrapping_mul(x2)));
	x4 = t0;
	let t1 = b43_lss_p(l, lid0, live, x0, x1, (60u32).wrapping_add((4u32).wrapping_mul(x2)));
	x5 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x6 = t2;
	let t3 = splat(4u32);
	let t4 = mul_r(x6, t3);
	let t5 = b41_lssls_p(l, lid0, live, x0, x1, x5, t4, 4u32);
	let t6: [uint32x4_t; 8] = lo(t5);
	x7 = t6;
	let t7 = mul_r(x6, t3);
	let t8 = add_r(t7, t3);
	let t9 = b41_lssls_p(l, lid0, live, x0, x1, x5, t8, 4u32);
	let t10: [uint32x4_t; 8] = lo(t9);
	x8 = t10;
	let t11 = b43_lss_p(l, lid0, live, x0, x1, 4u32);
	x9 = ((t11).wrapping_add(255u32)).wrapping_shr((8u32) as u32);
	let t12 = mul_r(x6, t3);
	let t13 = splat(x9);
	let t14 = sub_r(t13, t12);
	let t15 = b54_sl_p(l, lid0, live, 4u32, t14);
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
		let t29 = b33_ll_p(l, lid0, t23, t28, x8);
		let t30 = b41_lssls_p(l, lid0, t23, x0, x1, x4, t29, 2u32);
		let t31: [uint32x4_t; 8] = lo(t30);
		t21 = bsl_r(t23, t31, t21);
	}
	x12 = t21;
	let t32 = splat(2u32);
	let t33 = mul_r(t32, x11);
	let t34 = add_r(x7, t33);
	let t35 = b33_ll_p(l, lid0, live, t34, x8);
	let t36 = b41_lssls_p(l, lid0, live, x0, x1, x4, t35, 2u32);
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
		let t52 = b33_ll_p(l, lid0, t49, t51, x8);
		let t53 = b41_lssls_p(l, lid0, t49, x0, x1, x4, t52, 8u32);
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
		let t114 = b55_l_p(l, lid0, t49, t94);
		let t115 = add_r(x18, t114);
		x18 = bsl_r(t49, t115, x18);
		let t116 = and_r(t49, live);
		let t117 = add_r(x19, t92);
		x19 = t117;
	}
	x12 = x18;
	let t118 = b43_lss_p(l, lid0, live, x0, x1, 16u32);
	x24 = (((t118).wrapping_shr((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) as u32)) & (15u32));
	let t119 = splat(1u32);
	let t120 = sub_r(x10, t119);
	let t121 = mul_r(t32, t120);
	let t122 = add_r(x7, t121);
	let t123 = b33_ll_p(l, lid0, live, t122, x8);
	let t124 = b41_lssls_p(l, lid0, live, x0, x1, x4, t123, 2u32);
	let t125: [uint32x4_t; 8] = lo(t124);
	x25 = t125;
	let t126 = add_r(x14, x25);
	let t127 = splat(x24);
	let t128 = mul_r(x12, t127);
	let t129 = add_r(t126, t128);
	let t130 = b33_ll_p(l, lid0, live, t129, x8);
	x26 = t130;
	let t131 = b41_lssls_p(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t132 = b56_s_p(l, lid0, live, x24);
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
unsafe fn b44_lai168sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t0 = b43_lai168s_p(l, lid0, live, x0, x1b, x1i, (44u32).wrapping_add((4u32).wrapping_mul(x2)));
	x4 = t0;
	let t1 = b43_lai168s_p(l, lid0, live, x0, x1b, x1i, (60u32).wrapping_add((4u32).wrapping_mul(x2)));
	x5 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x6 = t2;
	let t3 = splat(4u32);
	let t4 = mul_r(x6, t3);
	let t5 = b41_lai168lls_p(l, lid0, live, x0, x1b, x1i, x5, t4, 4u32);
	let t6: [uint32x4_t; 8] = lo(t5);
	x7 = t6;
	let t7 = mul_r(x6, t3);
	let t8 = add_r(t7, t3);
	let t9 = b41_lai168lls_p(l, lid0, live, x0, x1b, x1i, x5, t8, 4u32);
	let t10: [uint32x4_t; 8] = lo(t9);
	x8 = t10;
	let t11 = b43_lai168s_p(l, lid0, live, x0, x1b, x1i, 4u32);
	let t12 = splat(255u32);
	let t13 = add_r(t11, t12);
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t13[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	x9 = t14;
	let t15 = mul_r(x6, t3);
	let t16 = sub_r(x9, t15);
	let t17 = b54_sl_p(l, lid0, live, 4u32, t16);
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
		let t31 = b33_ll_p(l, lid0, t25, t30, x8);
		let t32 = b41_lai168lls_p(l, lid0, t25, x0, x1b, x1i, x4, t31, 2u32);
		let t33: [uint32x4_t; 8] = lo(t32);
		t23 = bsl_r(t25, t33, t23);
	}
	x12 = t23;
	let t34 = splat(2u32);
	let t35 = mul_r(t34, x11);
	let t36 = add_r(x7, t35);
	let t37 = b33_ll_p(l, lid0, live, t36, x8);
	let t38 = b41_lai168lls_p(l, lid0, live, x0, x1b, x1i, x4, t37, 2u32);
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
		let t53 = b33_ll_p(l, lid0, t50, t52, x8);
		let t54 = b41_lai168lls_p(l, lid0, t50, x0, x1b, x1i, x4, t53, 8u32);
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
		let t115 = b55_l_p(l, lid0, t50, t95);
		let t116 = add_r(x18, t115);
		x18 = bsl_r(t50, t116, x18);
		let t117 = and_r(t50, live);
		let t118 = add_r(x19, t93);
		x19 = t118;
	}
	x12 = x18;
	let t119 = b43_lai168s_p(l, lid0, live, x0, x1b, x1i, 16u32);
	let t120: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t119[r], vnegq_s32(vdupq_n_s32(((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) & 31) as i32))));
	let t121 = splat(15u32);
	let t122 = and_r(t120, t121);
	x24 = t122;
	let t123 = splat(1u32);
	let t124 = sub_r(x10, t123);
	let t125 = mul_r(t34, t124);
	let t126 = add_r(x7, t125);
	let t127 = b33_ll_p(l, lid0, live, t126, x8);
	let t128 = b41_lai168lls_p(l, lid0, live, x0, x1b, x1i, x4, t127, 2u32);
	let t129: [uint32x4_t; 8] = lo(t128);
	x25 = t129;
	let t130 = add_r(x14, x25);
	let t131 = mul_r(x12, x24);
	let t132 = add_r(t130, t131);
	let t133 = b33_ll_p(l, lid0, live, t132, x8);
	x26 = t133;
	let t134 = b41_lai168lls_p(l, lid0, live, x0, x1b, x1i, x4, x26, 8u32);
	let t135 = b56_l_p(l, lid0, live, x24);
	let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t134[r], t135[r]));
	let t137: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t134[(r + 8)], t135[(r + 8)]));
	let t138 = cat_w(t136, t137);
	res = t138;
	return res;
}

/// `clif_f16_checkpoint`.
#[inline(always)]
unsafe fn b45_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b46_lai168s_p(l, lid0, live, x0, x1b, x1i, 3u32);
	x3 = t0;
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((7u32) & 31) as i32))));
	let t2 = b42_lai168sl_p(l, lid0, live, x0, x1b, x1i, 4u32, t1);
	x4 = t2;
	let t3 = splat(((1024u32).checked_div(8u32).unwrap_or(0)).wrapping_sub(1u32));
	let t4 = and_r(x2, t3);
	let t5 = mul_r(t4, x3);
	let t6 = b41_lai168lls_p(l, lid0, live, x0, x1b, x1i, x4, t5, 8u32);
	let t7 = b56_l_p(l, lid0, live, x3);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t6[r], t7[r]));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t6[(r + 8)], t7[(r + 8)]));
	let t10 = cat_w(t8, t9);
	res = t10;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b46_lai168s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b43_lai168s_p(l, lid0, live, x0, x1b, x1i, 16u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((((4u32).wrapping_mul(x2)) & 31) as i32))));
	let t2 = splat(15u32);
	let t3 = and_r(t1, t2);
	res = t3;
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b47_lai168sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b46_lai168s_p(l, lid0, live, x0, x1b, x1i, x2);
	x4 = t0;
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t2 = b42_lai168sl_p(l, lid0, live, x0, x1b, x1i, (1u32).wrapping_add(x2), t1);
	x5 = t2;
	let t3 = b56_l_p(l, lid0, live, x4);
	x6 = t3;
	let t4 = splat(1023u32);
	let t5 = and_r(x3, t4);
	let t6 = mul_r(t5, x4);
	let t7 = b41_lai168lls_p(l, lid0, live, x0, x1b, x1i, x5, t6, 8u32);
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
				let t23 = b44_lssl_p(l, lid0, splat(u32::MAX), t21, (x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(168)), (x2).wrapping_add(1u32), t22);
				t19[j] = vgetq_lane_u32::<0>(t23[0]);
				t19[32 + j] = vgetq_lane_u32::<0>(t23[8]);
			}
			t15 = regs16(t19);
		} else {
			let t24 = b44_lai168sl_p(l, lid0, t13, x0, x1b, x1i, (x2).wrapping_add(1u32), x3);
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
unsafe fn b48_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b47_lai168sl_p(l, lid0, live, x0, x1b, x1i, 2u32, x2);
	let t1: [uint32x4_t; 8] = lo(t0);
	res = t1;
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b49_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b47_lai168sl_p(l, lid0, live, x0, x1b, x1i, 0u32, x2);
	res = t0;
	return res;
}

/// `ukl_max`.
#[inline(always)]
unsafe fn b50_ss_f(l: &Launch, lid0: u32, x0: u32, x1: u32) -> u32 {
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
unsafe fn b50_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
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
unsafe fn b51_lsls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b57_lal1s_p(l, lid0, live, x0, ((((x1) as u64)) as usize as *const u8), x2, x3);
	x4 = t0;
	let t1: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t1 = x4;
	} else {
		let t2 = b58_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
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

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b51_llls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add_r(x1, x2);
	let t1 = clt_r(t0, x1);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t1[r]));
	let t3 = cat_w(lo(t0), t2);
	let t4 = b57_lls_p(l, lid0, live, x0, t3, x3);
	x4 = t4;
	let t5: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t5 = x4;
	} else {
		let t6 = b58_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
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
unsafe fn b52_lai168s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b43_lai168s_p(l, lid0, live, x0, x1b, x1i, (20u32).wrapping_add((4u32).wrapping_mul(x2)));
	res = t0;
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b53_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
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
unsafe fn b54_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
unsafe fn b55_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[(r + 8)]))))));
	res = t0;
	return res;
}

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b56_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u64 {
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
unsafe fn b56_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
unsafe fn b57_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 16] {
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
unsafe fn b57_lal1s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 16] {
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
unsafe fn b58_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u64 {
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

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn intern_hash_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "intern_hash: a group of one SIMD group (32 threads)");
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let x3: *const u8 = *argv.add(3);
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t2653: bool = !(arg6).is_null();
	if t2653 {
		let mut t2654: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t2654 {
			t2654 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t2655: bool = t2654;
		if !t2655 {
			t2655 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t2653 = t2655;
	}
	if t2653 {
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
