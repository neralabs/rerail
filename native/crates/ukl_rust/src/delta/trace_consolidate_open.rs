//! `consolidate_open` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `consolidate_open_inner`.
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
	b7_sisr8_f(l, lid0, t29.as_ptr(), x9, x10, arg8);
	let t31 = iota(x9);
	let t32 = cne_r(t31, t0);
	let t33 = mvn_r(t32);
	let mut t34: [uint32x4_t; 8] = t32;
	if any(&t33) {
		let t35 = b8_s_p(l, lid0, t33, t29.as_ptr());
		let t36 = splat(if t35 { u32::MAX } else { 0 });
		t34 = bsl_r(t33, t36, t34);
	}
	{
		live = bic_r(live, t34);
	}
	if any(&live) {
		let t37 = b6_r0s_p(l, lid0, live, arg0, (arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t38 = b10_s_p(l, lid0, live, t27.as_ptr());
		let t39 = iota(0u32);
		let t40 = ix_on(live, t39);
		let t41 = ld_u32((t38.as_ptr() as *const u8) as *const u8, t40, 184);
		let t42 = b11_s_p(l, lid0, live, t29.as_ptr());
		let t43 = splat(t42);
		let t44 = mul_r(t41, t43);
		let t45 = b9_ssl_p(l, lid0, live, t37, (t27.as_ptr().wrapping_add(36u64 as usize) as *const u32).read_unaligned(), t44);
		b12_sssai40sr5_p(l, lid0, live, t27.as_ptr(), t29.as_ptr(), x17, (t45.as_ptr() as *const u8), 0u32, 3u32, arg5);
		let t46 = b2_r5_p(l, lid0, live, arg5);
		if !(t46) {
			let t47 = b14_ss_p(l, lid0, live, t27.as_ptr(), x17);
			b13_sai200r5_p(l, lid0, live, x17, (t47.as_ptr() as *const u8), 0u32, arg5);
		}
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
	let t0 = b15_r5s_f(l, lid0, arg5, x1);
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
unsafe fn b6_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = b20_ss_p(l, lid0, live, x0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b6_r0s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = b20_r0s_p(l, lid0, live, arg0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b6_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	let t0 = b20_r0s_f(l, lid0, arg0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `phase_scan`.
#[inline(always)]
unsafe fn b7_sisr8_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, arg8: *const u8) {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = splat(u32::MAX);
	let t0 = b21_sssisr8_f(l, lid0, (x0 as *const *const u8).read_unaligned(), (x0.wrapping_add(28u64 as usize) as *const u32).read_unaligned(), (x0.wrapping_add(12u64 as usize) as *const u32).read_unaligned(), x1, x2, arg8);
	x4 = t0;
	let t1 = b21_sssisr8_f(l, lid0, (x0 as *const *const u8).read_unaligned(), (x0.wrapping_add(32u64 as usize) as *const u32).read_unaligned(), (x0.wrapping_add(12u64 as usize) as *const u32).read_unaligned(), x1, x2, arg8);
	x5 = t1;
	if false {
		((x0 as *const *const u8).read_unaligned().wrapping_add(((((x0.wrapping_add(28u64 as usize) as *const u32).read_unaligned()).wrapping_add((4u32).wrapping_mul((x0.wrapping_add(12u64 as usize) as *const u32).read_unaligned()))) as u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(x4[7]));
		((x0 as *const *const u8).read_unaligned().wrapping_add(((((x0.wrapping_add(32u64 as usize) as *const u32).read_unaligned()).wrapping_add((4u32).wrapping_mul((x0.wrapping_add(12u64 as usize) as *const u32).read_unaligned()))) as u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(x5[7]));
		((x0 as *const *const u8).read_unaligned().wrapping_add(0u64 as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(x4[7]));
		((x0 as *const *const u8).read_unaligned().wrapping_add(4u64 as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(x5[7]));
		let t2 = splat(4u32);
		let t3 = mul_r(t2, x4);
		let t4 = splat((x0.wrapping_add(48u64 as usize) as *const u32).read_unaligned());
		let t5 = add_r(t4, t3);
		let t6 = words8(t5);
		stjf_u32(x5, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t6[j] as usize * 1));
	} else if (((x1) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x1) as u64) || ((0u32) as u64) > ((x1) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t7 = iota(x1);
		let t8 = [Z; 8];
		let t9 = cne_r(t7, t8);
		let t10 = and_r(live, t9);
		{
			live = bic_r(live, t10);
		}
		if any(&live) {
			let t11 = bits(&live);
			if t11 != 0 {
			    let j = 31 - t11.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(((((x0.wrapping_add(28u64 as usize) as *const u32).read_unaligned()).wrapping_add((4u32).wrapping_mul((x0.wrapping_add(12u64 as usize) as *const u32).read_unaligned()))) as u64) as usize) as *mut u32).write_unaligned(words8(x4)[j]);
			}
			let t12 = bits(&live);
			if t12 != 0 {
			    let j = 31 - t12.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(((((x0.wrapping_add(32u64 as usize) as *const u32).read_unaligned()).wrapping_add((4u32).wrapping_mul((x0.wrapping_add(12u64 as usize) as *const u32).read_unaligned()))) as u64) as usize) as *mut u32).write_unaligned(words8(x5)[j]);
			}
			let t13 = bits(&live);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(0u64 as usize) as *mut u32).write_unaligned(words8(x4)[j]);
			}
			let t14 = bits(&live);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(4u64 as usize) as *mut u32).write_unaligned(words8(x5)[j]);
			}
			let t15 = splat(4u32);
			let t16 = mul_r(t15, x4);
			let t17 = splat((x0.wrapping_add(48u64 as usize) as *const u32).read_unaligned());
			let t18 = add_r(t17, t16);
			let t19 = words8(t18);
			stj_u32(live, x5, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t19[j] as usize * 1));
		}
	}
}

/// `refused`.
#[inline(always)]
unsafe fn b8_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (((a0.wrapping_add(8u64 as usize) as *const u32).read_unaligned()) != (0u32));
	return res;
}

/// `sw_of`.
#[inline(always)]
unsafe fn b9_ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: [uint32x4_t; 8]) -> [[u8; 40]; 32] {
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
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x3_0 = x0;
	let t0 = b19_s_p(l, lid0, live, 320u32);
	let t1 = splat((t0).wrapping_add(4194304u32));
	x4 = t1;
	x5 = (((x1).wrapping_add(64u32)).wrapping_sub(1u32)).checked_div(64u32).unwrap_or(0);
	x3_8 = x4;
	let t2 = splat((8u32).wrapping_mul(x1));
	let t3 = add_r(x4, t2);
	let t4 = b19_l_p(l, lid0, live, t3);
	x4 = t4;
	x3_12 = x4;
	let t5 = splat((8u32).wrapping_mul((x5).wrapping_add(1u32)));
	let t6 = add_r(x4, t5);
	let t7 = b19_l_p(l, lid0, live, t6);
	x4 = t7;
	x3_16 = x4;
	let t8 = b22_s_p(l, lid0, live, x1);
	let t9 = splat((16u32).wrapping_mul(t8));
	let t10 = add_r(x4, t9);
	let t11 = b19_l_p(l, lid0, live, t10);
	x4 = t11;
	x3_20 = x4;
	let t12 = splat(8u32);
	let t13 = mul_r(t12, x2);
	let t14 = add_r(x4, t13);
	let t15 = b19_l_p(l, lid0, live, t14);
	x4 = t15;
	x3_24 = x4;
	let t16 = splat(4u32);
	let t17 = mul_r(t16, x2);
	let t18 = add_r(x4, t17);
	let t19 = b19_l_p(l, lid0, live, t18);
	x4 = t19;
	x3_28 = x4;
	let t20 = mul_r(t16, x2);
	let t21 = add_r(x4, t20);
	let t22 = b19_l_p(l, lid0, live, t21);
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
unsafe fn b10_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> [[u8; 184]; 32] {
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
	let t3 = b23_s_p(l, lid0, live, x0);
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
		let t24 = b24_ssl_p(l, lid0, live, a0, x4, t23);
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

/// `n_add`.
#[inline(always)]
unsafe fn b11_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `phase_open`.
#[inline]
unsafe fn b12_sssai40sr5_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: *const u8, x2: *const u8, x3b: *const u8, x3i: u32, x4: u32, arg5: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32u64 as usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x10: [[uint32x4_t; 8]; 16] = [[Z; 8]; 16];
	let mut x12 = [[0u8; 24]; 32];
	let mut x13 = [[0u8; 8]; 32];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x14 = [Z; 8];
	let mut x15 = [Z; 8];
	let mut x16 = [Z; 8];
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x17_36: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = b23_s_p(l, lid0, live, x0);
	x6 = t0;
	let t1 = b25_s_p(l, lid0, live, x1);
	x7 = t1;
	let t2 = b11_s_p(l, lid0, live, x1);
	x8 = t2;
	x9 = (x7).wrapping_sub(x8);
	x11 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x11) < (x6))) { break; }
		let t3: u32;
		if (((((a0.wrapping_add((((32u32).wrapping_add(x11)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
			t3 = 8u32;
		} else {
			t3 = 65540u32;
		}
		let t4 = ((((x11) as u64)).wrapping_mul(4u64)) as usize / 4;
		let t5 = splat(t3);
		x10[t4] = bsl_r(live, t5, x10[t4]);
		let t6 = x11;
		x11 = (x11).wrapping_add(1u32);
	}
	let t7 = words8(live);
	for j in 0..32 { if t7[j] != 0 { core::ptr::write_bytes(((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
	let t8 = splat(65540u32);
	let t9 = iota(0u32);
	let t10 = words8(t9);
	stj_u32(live, t8, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 24));
	let t11 = splat(8u32);
	let t12 = words8(t9);
	stj_u32(live, t11, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t12[j] as usize * 24));
	let t13 = splat(4u32);
	let t14 = words8(t9);
	stj_u32(live, t13, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t14[j] as usize * 24));
	let t15 = words8(t9);
	stj_u32(live, t13, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t15[j] as usize * 24));
	let t16 = words8(t9);
	stj_u32(live, t13, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t16[j] as usize * 24));
	let t17 = words8(t9);
	stj_u32(live, t13, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t17[j] as usize * 24));
	let t18 = words8(live);
	for j in 0..32 { if t18[j] != 0 { core::ptr::write_bytes(((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *mut u8, 0, 8); } }
	let t19 = words8(t9);
	stj_u32(live, t8, |j| ((x13.as_mut_ptr() as *const u8) as *mut u8).add(t19[j] as usize * 8));
	let t20 = words8(t9);
	stj_u32(live, t13, |j| ((x13.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t20[j] as usize * 8));
	let t21 = (((a0.wrapping_add(48u64 as usize) as *const u8).read_unaligned()) as u32);
	let t22 = b26_sr5sq16x4sss_p(l, lid0, live, x2, arg5, 1u32, &mut x10, x6, t21, x8);
	x14 = t22;
	let t23 = b26_sr5sai24sss_p(l, lid0, live, x2, arg5, 1u32, (x12.as_mut_ptr() as *const u8), 0u32, 6u32, 0u32, x7);
	x15 = t23;
	let t24 = b26_sr5sai8sss_p(l, lid0, live, x2, arg5, 1u32, (x13.as_mut_ptr() as *const u8), 0u32, 2u32, 0u32, x9);
	x16 = t24;
	let t25 = splat(4294967295u32);
	let t26 = ceq_r(x14, t25);
	let t27 = ceq_r(x15, t25);
	let t28 = orr_r(t26, t27);
	let t29 = ceq_r(x16, t25);
	let t30 = orr_r(t28, t29);
	let t31 = and_r(live, t30);
	{
		live = bic_r(live, t31);
	}
	if any(&live) {
		if ((a1) != (4294967295u32)) {
			let t32 = b17_ss_p(l, lid0, live, a2, a1);
			x17_36 = (t32.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
			let t33 = b6_ss_p(l, lid0, live, a2, a1);
			b27_slsss_p(l, lid0, live, x2, x14, a1, (((t33.wrapping_add(336u64 as usize) as *const u64).read_unaligned()) as u32), x17_36);
		}
		let t34 = b10_s_p(l, lid0, live, x0);
		let t35 = ix_on(live, t9);
		let t36 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t35, 184);
		let t37 = b28_sr5slls_p(l, lid0, live, x2, arg5, 1u32, x14, t36, ((1i32) != 0));
		let t38 = mvn_r(t37);
		let t39 = bic_r(live, t38);
		let mut t40: [uint32x4_t; 8] = t38;
		if any(&t39) {
			let t41 = b28_sr5slss_p(l, lid0, t39, x2, arg5, 1u32, x15, 0u32, ((0i32) != 0));
			let t42 = mvn_r(t41);
			t40 = bsl_r(t39, t42, t40);
		}
		let t43 = bic_r(live, t40);
		let mut t44: [uint32x4_t; 8] = t40;
		if any(&t43) {
			let t45 = b28_sr5slss_p(l, lid0, t43, x2, arg5, 1u32, x16, 0u32, ((0i32) != 0));
			let t46 = mvn_r(t45);
			t44 = bsl_r(t43, t46, t44);
		}
		let t47 = and_r(live, t44);
		{
			live = bic_r(live, t47);
		}
		if any(&live) {
			let t48 = b29_sr5sls_p(l, lid0, live, x2, arg5, 1u32, x14, x8);
			let t49 = mvn_r(t48);
			let t50 = bic_r(live, t49);
			let mut t51: [uint32x4_t; 8] = t49;
			if any(&t50) {
				let t52 = b29_sr5sls_p(l, lid0, t50, x2, arg5, 1u32, x16, x9);
				let t53 = mvn_r(t52);
				t51 = bsl_r(t50, t53, t51);
			}
			let t54 = and_r(live, t51);
			{
				live = bic_r(live, t54);
			}
			if any(&live) {
				(x2.wrapping_add(320u64 as usize) as *mut u64).write_unaligned(232u64);
				(x2.wrapping_add(328u64 as usize) as *mut u32).write_unaligned(811155788u32);
				(x2.wrapping_add(332u64 as usize) as *mut u32).write_unaligned(1u32);
				let t55 = words8(x14);
				let t56 = bits(&live);
				if t56 != 0 { let j = 31 - t56.leading_zeros() as usize; (x2.wrapping_add(336u64 as usize) as *mut u64).write_unaligned((((t55[j]) as usize).wrapping_mul(1) as u64)); }
				let t57 = words8(x15);
				let t58 = bits(&live);
				if t58 != 0 { let j = 31 - t58.leading_zeros() as usize; (x2.wrapping_add(344u64 as usize) as *mut u64).write_unaligned((((t57[j]) as usize).wrapping_mul(1) as u64)); }
				let t59 = words8(x16);
				let t60 = bits(&live);
				if t60 != 0 { let j = 31 - t60.leading_zeros() as usize; (x2.wrapping_add(352u64 as usize) as *mut u64).write_unaligned((((t59[j]) as usize).wrapping_mul(1) as u64)); }
				x18 = 360u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x18) < (424u32))) { break; }
					(x2.wrapping_add(((x18) as u64) as usize) as *mut u32).write_unaligned(0u32);
					x18 = (x18).wrapping_add(4u32);
				}
				x19 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x19) < (128u32))) { break; }
					(x2.wrapping_add((((424u32).wrapping_add(x19)) as u64) as usize) as *mut u32).write_unaligned((a0.wrapping_add(((x19) as u64) as usize) as *const u32).read_unaligned());
					x19 = (x19).wrapping_add(4u32);
				}
				let t61 = iota(x3i);
				let t62 = ix_on(live, t61);
				let t63 = ld_u32((x3b).wrapping_add((32u64) as usize) as *const u8, t62, 40);
				let t64 = b30_r5sal1_p(l, lid0, live, arg5, x4, core::ptr::null::<u8>(), t63);
			}
		}
	}
}

/// `phase_ixopen`.
#[inline(always)]
unsafe fn b13_sai200r5_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1b: *const u8, x1i: u32, arg5: *const u8) {
	let mut x3: u32 = 0;
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6: u32 = 0;
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b as *const u8, t2, 200);
		let t4 = splat(x3);
		let t5 = clt_r(t4, t3);
		t0 = and_r(t0, t5);
		if !(any(&t0)) { break; }
		let mut t6 = [Z; 8];
		let t7 = b31_sai200s_p(l, lid0, t0, x0, x1b, x1i, x3);
		x4 = t7;
		let t8 = ix_on(t0, t1);
		let t9 = ld_u32(((x1b).wrapping_add((4u64) as usize)).wrapping_add(((((x3) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t8, 200);
		x5 = t9;
		let t10 = [Z; 8];
		let t11 = add_r(x4, t10);
		let t12 = words8(t11);
		stj_u32(t0, x5, |j| (x0 as *mut u8).add(t12[j] as usize * 1));
		x6 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t13 = splat(x6);
			let t14 = clt_r(t13, x5);
			let t15 = and_r(t14, t0);
			if !(any(&t15)) { break; }
			let t16 = ix_on(t0, t1);
			let t17 = ld_u32((((x1b).wrapping_add((24u64) as usize)).wrapping_add(((((x3) as u64)).wrapping_mul(32u64)) as usize)).wrapping_add(((((x6) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t16, 200);
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t17[r], vdupq_n_u32(65535)));
			let t19 = words8(x4);
			stj_u16(t0, t18, |j| (((x0).wrapping_add((8u64) as usize)).wrapping_add(((((2u32).wrapping_mul(x6)) as u64)) as usize) as *mut u8).add(t19[j] as usize * 1));
			let t20 = x6;
			x6 = (x6).wrapping_add(1u32);
		}
		let t21 = splat(1u32);
		let t22 = ceq_r(x5, t21);
		let t23 = ix_on(t0, t1);
		let t24 = ld_u32((x1b).wrapping_add((184u64) as usize) as *const u8, t23, 200);
		let t25 = splat(32u32);
		let t26 = add_r(t24, t25);
		let t27 = ix_on(t0, t26);
		let t28 = ld_u32(x0 as *const u8, t27, 1);
		let t29 = ceq_r(t28, t21);
		let t30 = and_r(t22, t29);
		let t31 = ix_on(t0, t1);
		let t32 = ld_u32((x1b).wrapping_add((184u64) as usize) as *const u8, t31, 200);
		let t33 = ix_on(t0, t32);
		let t34 = ld_u16((x0).wrapping_add((16u64) as usize) as *const u8, t33, 1);
		let t35 = ix_on(t0, t1);
		let t36 = ld_u32((((x1b).wrapping_add((24u64) as usize)).wrapping_add(((((x3) as u64)).wrapping_mul(32u64)) as usize)).wrapping_add(((0u64).wrapping_mul(4u64)) as usize) as *const u8, t35, 200);
		let t37 = ceq_r(t34, t36);
		let t38 = and_r(t30, t37);
		let t39 = and_r(t38, t0);
		if any(&t39) {
			let t40 = splat(4u32);
			let t41 = add_r(x4, t40);
			let t42 = words8(t41);
			stj_u32(t0, t21, |j| (x0 as *mut u8).add(t42[j] as usize * 1));
			t6 = orr_r(t6, t0);
		}
		let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r]));
		if any(&t43) {
			let t44 = ix_on(t0, t1);
			let t45 = ld_u32((x1b).wrapping_add((196u64) as usize) as *const u8, t44, 200);
			let t46 = add_r(t45, t21);
			let t47 = splat(4u32);
			let t48 = mul_r(t47, t46);
			let t49 = b32_r5sls_p(l, lid0, t0, arg5, 1u32, t48, 8u32);
			x7 = t49;
			let t50 = ix_on(t0, t1);
			let t51 = ld_u32((x1b).wrapping_add((188u64) as usize) as *const u8, t50, 200);
			let t52 = cgt_r(t51, t21);
			let mut t53 = [Z; 8];
			let t54 = and_r(t0, t52);
			let t55 = bic_r(t0, t52);
			if any(&t54) {
				let t56 = ix_on(t54, t1);
				let t57 = ld_u32((x1b).wrapping_add((188u64) as usize) as *const u8, t56, 200);
				t53 = bsl_r(t54, t57, t53);
			}
			{
				t53 = bsl_r(t55, t21, t53);
			}
			let t58 = splat(8u32);
			let t59 = mul_r(t58, t53);
			let t60 = b32_r5sls_p(l, lid0, t0, arg5, 1u32, t59, 8u32);
			x8 = t60;
			let t61 = splat(4294967295u32);
			let t62 = ceq_r(x7, t61);
			let t63 = ceq_r(x8, t61);
			let t64 = orr_r(t62, t63);
			let t65 = and_r(t0, t64);
			{
				live = bic_r(live, t65);
			}
			let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r]));
			if any(&t66) {
				let t67 = ix_on(t66, t1);
				let t68 = ld_u32((x1b).wrapping_add((196u64) as usize) as *const u8, t67, 200);
				let t69 = sub_r(t68, t21);
				let t70 = splat(24u32);
				let t71 = add_r(x4, t70);
				let t72 = cat_w(lo(t69), [Z; 8]);
				let t73 = words8(t71);
				stj_u64(t66, t72, |j| (x0 as *mut u8).add(t73[j] as usize * 1));
				let t74 = add_r(x4, t25);
				let t75 = ix_on(t66, t1);
				let t76 = ld_u32((x1b).wrapping_add((196u64) as usize) as *const u8, t75, 200);
				let t77 = add_r(t76, t21);
				b33_sllls_p(l, lid0, t66, x0, t74, x7, t77, 4u32);
				let t78 = splat(40u32);
				let t79 = add_r(x4, t78);
				let t80 = ix_on(t66, t1);
				let t81 = ld_u32((x1b).wrapping_add((188u64) as usize) as *const u8, t80, 200);
				b33_sllls_p(l, lid0, t66, x0, t79, x8, t81, 4u32);
				let t82 = splat(48u32);
				let t83 = add_r(x4, t82);
				let t84 = ix_on(t66, t1);
				let t85 = ld_u32((x1b).wrapping_add((188u64) as usize) as *const u8, t84, 200);
				let t86 = mul_r(t47, t85);
				let t87 = add_r(x8, t86);
				let t88 = ix_on(t66, t1);
				let t89 = ld_u32((x1b).wrapping_add((188u64) as usize) as *const u8, t88, 200);
				b33_sllls_p(l, lid0, t66, x0, t83, t87, t89, 4u32);
			}
		}
		let t90 = and_r(t0, live);
		let t91 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
}

/// `ix_of`.
#[inline(always)]
unsafe fn b14_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: *const u8) -> [[u8; 200]; 32] {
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
	let mut x2_184: u32 = 0;
	let mut x2_188: u32 = 0;
	let mut x2_192: u32 = 0;
	let mut x2_196: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 200]; 32] = [[0u8; 200]; 32];
	if !any(&live) { return res; }
	let t0 = b10_s_p(l, lid0, live, x0);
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
	let t94 = b34_s_p(l, lid0, live, x1);
	x2_184 = t94;
	let t95 = b35_ss_p(l, lid0, live, x1, x2_184);
	x2_188 = t95;
	x2_192 = (x1.wrapping_add((((x2_184).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned();
	x2_196 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x2_196) < (x2_188))) { break; }
		x2_196 = (x2_196).wrapping_mul(2u32);
	}
	let mut t96 = [[0u8; 200]; 32];
	let t97 = words8(x2_0);
	let t98 = words8(x2_4);
	let t99 = words8(x2_8);
	let t100 = words8(x2_12);
	let t101 = words8(x2_16);
	let t102 = words8(x2_20);
	let t103 = words8(x2_24);
	let t104 = words8(x2_28);
	let t105 = words8(x2_32);
	let t106 = words8(x2_36);
	let t107 = words8(x2_40);
	let t108 = words8(x2_44);
	let t109 = words8(x2_48);
	let t110 = words8(x2_52);
	let t111 = words8(x2_56);
	let t112 = words8(x2_60);
	let t113 = words8(x2_64);
	let t114 = words8(x2_68);
	let t115 = words8(x2_72);
	let t116 = words8(x2_76);
	let t117 = words8(x2_80);
	let t118 = words8(x2_84);
	let t119 = words8(x2_88);
	let t120 = words8(x2_92);
	let t121 = words8(x2_96);
	let t122 = words8(x2_100);
	let t123 = words8(x2_104);
	let t124 = words8(x2_108);
	let t125 = words8(x2_112);
	let t126 = words8(x2_116);
	let t127 = words8(x2_120);
	let t128 = words8(x2_124);
	let t129 = words8(x2_128);
	let t130 = words8(x2_132);
	let t131 = words8(x2_136);
	let t132 = words8(x2_140);
	let t133 = words8(x2_144);
	let t134 = words8(x2_148);
	let t135 = words8(x2_152);
	let t136 = words8(x2_156);
	let t137 = words8(x2_160);
	let t138 = words8(x2_164);
	let t139 = words8(x2_168);
	let t140 = words8(x2_172);
	let t141 = words8(x2_176);
	let t142 = words8(x2_180);
	for j in 0..32 { (t96[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t97[j]); (t96[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t98[j]); (t96[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t99[j]); (t96[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t100[j]); (t96[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t101[j]); (t96[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t102[j]); (t96[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t103[j]); (t96[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t104[j]); (t96[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t105[j]); (t96[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t106[j]); (t96[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t107[j]); (t96[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t108[j]); (t96[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t109[j]); (t96[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t110[j]); (t96[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t111[j]); (t96[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t112[j]); (t96[j].as_mut_ptr().add(64) as *mut u32).write_unaligned(t113[j]); (t96[j].as_mut_ptr().add(68) as *mut u32).write_unaligned(t114[j]); (t96[j].as_mut_ptr().add(72) as *mut u32).write_unaligned(t115[j]); (t96[j].as_mut_ptr().add(76) as *mut u32).write_unaligned(t116[j]); (t96[j].as_mut_ptr().add(80) as *mut u32).write_unaligned(t117[j]); (t96[j].as_mut_ptr().add(84) as *mut u32).write_unaligned(t118[j]); (t96[j].as_mut_ptr().add(88) as *mut u32).write_unaligned(t119[j]); (t96[j].as_mut_ptr().add(92) as *mut u32).write_unaligned(t120[j]); (t96[j].as_mut_ptr().add(96) as *mut u32).write_unaligned(t121[j]); (t96[j].as_mut_ptr().add(100) as *mut u32).write_unaligned(t122[j]); (t96[j].as_mut_ptr().add(104) as *mut u32).write_unaligned(t123[j]); (t96[j].as_mut_ptr().add(108) as *mut u32).write_unaligned(t124[j]); (t96[j].as_mut_ptr().add(112) as *mut u32).write_unaligned(t125[j]); (t96[j].as_mut_ptr().add(116) as *mut u32).write_unaligned(t126[j]); (t96[j].as_mut_ptr().add(120) as *mut u32).write_unaligned(t127[j]); (t96[j].as_mut_ptr().add(124) as *mut u32).write_unaligned(t128[j]); (t96[j].as_mut_ptr().add(128) as *mut u32).write_unaligned(t129[j]); (t96[j].as_mut_ptr().add(132) as *mut u32).write_unaligned(t130[j]); (t96[j].as_mut_ptr().add(136) as *mut u32).write_unaligned(t131[j]); (t96[j].as_mut_ptr().add(140) as *mut u32).write_unaligned(t132[j]); (t96[j].as_mut_ptr().add(144) as *mut u32).write_unaligned(t133[j]); (t96[j].as_mut_ptr().add(148) as *mut u32).write_unaligned(t134[j]); (t96[j].as_mut_ptr().add(152) as *mut u32).write_unaligned(t135[j]); (t96[j].as_mut_ptr().add(156) as *mut u32).write_unaligned(t136[j]); (t96[j].as_mut_ptr().add(160) as *mut u32).write_unaligned(t137[j]); (t96[j].as_mut_ptr().add(164) as *mut u32).write_unaligned(t138[j]); (t96[j].as_mut_ptr().add(168) as *mut u32).write_unaligned(t139[j]); (t96[j].as_mut_ptr().add(172) as *mut u32).write_unaligned(t140[j]); (t96[j].as_mut_ptr().add(176) as *mut u32).write_unaligned(t141[j]); (t96[j].as_mut_ptr().add(180) as *mut u32).write_unaligned(t142[j]); (t96[j].as_mut_ptr().add(184) as *mut u32).write_unaligned(x2_184); (t96[j].as_mut_ptr().add(188) as *mut u32).write_unaligned(x2_188); (t96[j].as_mut_ptr().add(192) as *mut u32).write_unaligned(x2_192); (t96[j].as_mut_ptr().add(196) as *mut u32).write_unaligned(x2_196); }
	for j in 0..32 { { res[j] = (((t96.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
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
unsafe fn b17_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> [u8; 64] {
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
	let t1 = b36_s_p(l, lid0, live, x3_0);
	x3_32 = t1;
	let t2 = b37_s_p(l, lid0, live, x3_0);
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
	let t4 = b38_s_p(l, lid0, live, x0);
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
	let t0 = b6_r0s_f(l, lid0, arg0, x1);
	x2 = t0;
	x3_0 = x2.wrapping_add((x2.wrapping_add(336u64 as usize) as *const u64).read_unaligned() as usize);
	x3_8 = x2.wrapping_add((x2.wrapping_add(344u64 as usize) as *const u64).read_unaligned() as usize);
	x3_16 = x2.wrapping_add((x2.wrapping_add(352u64 as usize) as *const u64).read_unaligned() as usize);
	let t1 = b36_s_f(l, lid0, x3_0);
	x3_32 = t1;
	let t2 = b37_s_f(l, lid0, x3_0);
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
	let t4 = b38_r0_f(l, lid0, arg0);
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
unsafe fn b18_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b37_s_f(l, lid0, a0);
	let t1 = b36_s_f(l, lid0, a0);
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
unsafe fn b20_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> *const u8 {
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

/// `delta_group_scan`.
#[inline(always)]
unsafe fn b21_sssisr8_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, arg8: *const u8) -> [uint32x4_t; 8] {
	let mut x6 = [Z; 8];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9 = [Z; 8];
	let mut x10_0 = [Z; 8];
	let mut x10_4 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = [Z; 8];
	x6 = t0;
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (x2))) { break; }
		x8 = x3.wrapping_add(x7);
		let t1 = iota(x8);
		let t2 = splat(x2);
		let t3 = clt_r(t1, t2);
		let mut t4 = [Z; 8];
		let t5 = mvn_r(t3);
		if any(&t3) {
			let t6: [uint32x4_t; 8];
			if (4u32) == 4u32 && ((x8.wrapping_mul(4u32).wrapping_add(x1)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
				let t7 = (x0 as *const u8).add(((x8.wrapping_mul(4u32).wrapping_add(x1)) as usize) * 1);
				let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vld1q_u32((t7 as *const u32).add(4 * r)));
				t6 = t8;
			} else {
				let mut t9 = [Z; 8];
				if ((x8.wrapping_mul(4u32).wrapping_add(x1)) as u64) + 31 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
					let t10 = (x0 as *const u8).add(((x8.wrapping_mul(4u32).wrapping_add(x1)) as usize) * 1);
					let t11 = ((4u32) as usize) * 1;
					t9 = ldj_u32(|j| t10.add(j * t11) as *const u8);
				} else {
					let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
					let t13 = ix_on(t3, t12);
					let t14 = ld_u32(x0 as *const u8, t13, 1);
					t9 = t14;
				}
				t6 = t9;
			}
			t4 = bsl_r(t3, t6, t4);
		}
		{
			t4 = bsl_r(t5, t0, t4);
		}
		x9 = t4;
		let t15 = b39_lisr8_f(l, lid0, x9, x3, x4, arg8);
		let t16 = iota(0u32);
		let t17 = ld_u32((t15.as_ptr() as *const u8) as *const u8, t16, 8);
		x10_0 = t17;
		let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		x10_4 = t18;
		if (((x8) as u64 + 31) <= u32::MAX as u64 && ((x8) as u64) >= ((x2) as u64)) {
		} else if ((x8) as u64 + 31) < ((x2) as u64) {
			let t19 = add_r(x6, x10_0);
			let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t21 = words8(t20);
			stjf_u32(t19, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t22 = splat(x2);
			let t23 = clt_r(t1, t22);
			let t24 = and_r(live, t23);
			{
				let t25 = add_r(x6, x10_0);
				let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
				let t27 = words8(t26);
				stj_u32(t24, t25, |j| (x0 as *mut u8).add(t27[j] as usize * 1));
			}
		}
		let t28 = add_r(x6, x10_4);
		x6 = t28;
		x7 = (x7).wrapping_add(x4);
	}
	res = x6;
	return res;
}

/// `stat_max`.
#[inline(always)]
unsafe fn b22_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (24u32).wrapping_mul(((x0).checked_div(1024u32).unwrap_or(0)).wrapping_add(1u32));
	return res;
}

/// `src_arity`.
#[inline(always)]
unsafe fn b23_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `shape_ix_key`.
#[inline(always)]
unsafe fn b24_ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: [uint32x4_t; 16]) -> u32 {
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

/// `n_out`.
#[inline(always)]
unsafe fn b25_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_create`.
#[inline(always)]
unsafe fn b26_sr5sai8sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: u32, x5: u32, x6: u32) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x8 = [Z; 8];
	let mut x9: u32 = 0;
	let mut x10 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x7 = (256u32).wrapping_add(((x4).wrapping_add(1u32)).wrapping_mul(776u32));
	let t0 = b32_r5sss_p(l, lid0, live, arg5, x2, x7, 64u32);
	x8 = t0;
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x8, t1);
	let t3 = and_r(live, t2);
	{
		res = bsl_r(t3, t1, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x9) < (x7))) { break; }
			let t4 = splat(x9);
			let t5 = add_r(x8, t4);
			let t6 = splat64(0u64);
			let t7 = words8(t5);
			stj_u64(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
			x9 = (x9).wrapping_add(8u32);
		}
		let t8 = [Z; 8];
		let t9 = add_r(x8, t8);
		let t10 = splat(x4);
		let t11 = words8(t9);
		stj_u32(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
		let t12 = splat(208u32);
		let t13 = add_r(x8, t12);
		let t14 = words8(t13);
		stj_u32(live, t1, |j| (x0 as *mut u8).add(t14[j] as usize * 1));
		let t15: u32;
		if ((x5) == (4294967295u32)) {
			t15 = 0u32;
		} else {
			t15 = x5;
		}
		let t16 = splat(((((t15) as u16)) as u32));
		let t17 = words8(x8);
		stj_u16(live, t16, |j| ((x0).wrapping_add((16u64) as usize) as *mut u8).add(t17[j] as usize * 1));
		let t18: u32;
		if ((x5) == (4294967295u32)) {
			t18 = 0u32;
		} else {
			t18 = 1u32;
		}
		let t19 = splat(32u32);
		let t20 = add_r(x8, t19);
		let t21 = splat(t18);
		let t22 = words8(t20);
		stj_u32(live, t21, |j| (x0 as *mut u8).add(t22[j] as usize * 1));
		let t23 = splat(40u32);
		let t24 = add_r(x8, t23);
		let t25 = splat(256u32);
		let t26 = add_r(x8, t25);
		let t27 = b41_s_p(l, lid0, live, x6);
		b40_sllai8ss_p(l, lid0, live, x0, t24, t26, x3b, x3i, x4, t27);
		x10 = t8;
		let t28 = splat(4u32);
		x10 = t28;
		let t29 = splat(72u32);
		let t30 = add_r(x8, t29);
		let t31 = add_r(x8, t25);
		let t32 = splat((x4).wrapping_mul(776u32));
		let t33 = add_r(t31, t32);
		b40_sllp7ss_p(l, lid0, live, x0, t30, t33, &mut x10, 1u32, 6u32);
		res = bsl_r(live, x8, res);
		live = bic_r(live, live);
	}
	res
}

/// `rel_create`.
#[inline(always)]
unsafe fn b26_sr5sai24sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: u32, x5: u32, x6: u32) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x8 = [Z; 8];
	let mut x9: u32 = 0;
	let mut x10 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x7 = (256u32).wrapping_add(((x4).wrapping_add(1u32)).wrapping_mul(776u32));
	let t0 = b32_r5sss_p(l, lid0, live, arg5, x2, x7, 64u32);
	x8 = t0;
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x8, t1);
	let t3 = and_r(live, t2);
	{
		res = bsl_r(t3, t1, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x9) < (x7))) { break; }
			let t4 = splat(x9);
			let t5 = add_r(x8, t4);
			let t6 = splat64(0u64);
			let t7 = words8(t5);
			stj_u64(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
			x9 = (x9).wrapping_add(8u32);
		}
		let t8 = [Z; 8];
		let t9 = add_r(x8, t8);
		let t10 = splat(x4);
		let t11 = words8(t9);
		stj_u32(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
		let t12 = splat(208u32);
		let t13 = add_r(x8, t12);
		let t14 = words8(t13);
		stj_u32(live, t1, |j| (x0 as *mut u8).add(t14[j] as usize * 1));
		let t15: u32;
		if ((x5) == (4294967295u32)) {
			t15 = 0u32;
		} else {
			t15 = x5;
		}
		let t16 = splat(((((t15) as u16)) as u32));
		let t17 = words8(x8);
		stj_u16(live, t16, |j| ((x0).wrapping_add((16u64) as usize) as *mut u8).add(t17[j] as usize * 1));
		let t18: u32;
		if ((x5) == (4294967295u32)) {
			t18 = 0u32;
		} else {
			t18 = 1u32;
		}
		let t19 = splat(32u32);
		let t20 = add_r(x8, t19);
		let t21 = splat(t18);
		let t22 = words8(t20);
		stj_u32(live, t21, |j| (x0 as *mut u8).add(t22[j] as usize * 1));
		let t23 = splat(40u32);
		let t24 = add_r(x8, t23);
		let t25 = splat(256u32);
		let t26 = add_r(x8, t25);
		let t27 = b41_s_p(l, lid0, live, x6);
		b40_sllai24ss_p(l, lid0, live, x0, t24, t26, x3b, x3i, x4, t27);
		x10 = t8;
		let t28 = splat(4u32);
		x10 = t28;
		let t29 = splat(72u32);
		let t30 = add_r(x8, t29);
		let t31 = add_r(x8, t25);
		let t32 = splat((x4).wrapping_mul(776u32));
		let t33 = add_r(t31, t32);
		b40_sllp7ss_p(l, lid0, live, x0, t30, t33, &mut x10, 1u32, 6u32);
		res = bsl_r(live, x8, res);
		live = bic_r(live, live);
	}
	res
}

/// `rel_create`.
#[inline(always)]
unsafe fn b26_sr5sq16x4sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, arg5: *const u8, x2: u32, x3: &mut [[uint32x4_t; 8]; 16], x4: u32, x5: u32, x6: u32) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x8 = [Z; 8];
	let mut x9: u32 = 0;
	let mut x10 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x7 = (256u32).wrapping_add(((x4).wrapping_add(1u32)).wrapping_mul(776u32));
	let t0 = b32_r5sss_p(l, lid0, live, arg5, x2, x7, 64u32);
	x8 = t0;
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x8, t1);
	let t3 = and_r(live, t2);
	{
		res = bsl_r(t3, t1, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x9) < (x7))) { break; }
			let t4 = splat(x9);
			let t5 = add_r(x8, t4);
			let t6 = splat64(0u64);
			let t7 = words8(t5);
			stj_u64(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
			x9 = (x9).wrapping_add(8u32);
		}
		let t8 = [Z; 8];
		let t9 = add_r(x8, t8);
		let t10 = splat(x4);
		let t11 = words8(t9);
		stj_u32(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
		let t12 = splat(208u32);
		let t13 = add_r(x8, t12);
		let t14 = words8(t13);
		stj_u32(live, t1, |j| (x0 as *mut u8).add(t14[j] as usize * 1));
		let t15: u32;
		if ((x5) == (4294967295u32)) {
			t15 = 0u32;
		} else {
			t15 = x5;
		}
		let t16 = splat(((((t15) as u16)) as u32));
		let t17 = words8(x8);
		stj_u16(live, t16, |j| ((x0).wrapping_add((16u64) as usize) as *mut u8).add(t17[j] as usize * 1));
		let t18: u32;
		if ((x5) == (4294967295u32)) {
			t18 = 0u32;
		} else {
			t18 = 1u32;
		}
		let t19 = splat(32u32);
		let t20 = add_r(x8, t19);
		let t21 = splat(t18);
		let t22 = words8(t20);
		stj_u32(live, t21, |j| (x0 as *mut u8).add(t22[j] as usize * 1));
		let t23 = splat(40u32);
		let t24 = add_r(x8, t23);
		let t25 = splat(256u32);
		let t26 = add_r(x8, t25);
		let t27 = b41_s_p(l, lid0, live, x6);
		b40_sllq16x4ss_p(l, lid0, live, x0, t24, t26, &mut (*x3), x4, t27);
		x10 = t8;
		let t28 = splat(4u32);
		x10 = t28;
		let t29 = splat(72u32);
		let t30 = add_r(x8, t29);
		let t31 = add_r(x8, t25);
		let t32 = splat((x4).wrapping_mul(776u32));
		let t33 = add_r(t31, t32);
		b40_sllp7ss_p(l, lid0, live, x0, t30, t33, &mut x10, 1u32, 6u32);
		res = bsl_r(live, x8, res);
		live = bic_r(live, live);
	}
	res
}

/// `rel_continue_far`.
#[inline(always)]
unsafe fn b27_slsss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: u32, x3: u32, x4: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = add_r(x1, t0);
	let t2 = splat(x4);
	let t3 = words8(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(208u32);
	let t5 = add_r(x1, t4);
	let t6 = splat(x2);
	let t7 = words8(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(144u32);
	let t9 = add_r(x1, t8);
	let t10 = splat64(((((x3) as i64)) as u64));
	let t11 = words8(t9);
	stj_u64(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(4u32);
	let t13 = add_r(x1, t12);
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = splat(82u32);
	let t17 = orr_r(t15, t16);
	let t18 = words8(t13);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
}

/// `rel_open`.
#[inline(always)]
unsafe fn b28_sr5slss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, arg5: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: u32, x5: bool) -> [uint32x4_t; 8] {
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8: u32 = 0;
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 8];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13 = [Z; 8];
	let mut x14: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = add_r(x3, t0);
	let t2 = ix_on(live, t1);
	let t3 = ld_u32(x0 as *const u8, t2, 1);
	x6 = t3;
	let t4 = splat(1u32);
	let t5 = cgt_r(x6, t4);
	let mut t6 = [Z; 8];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	{
		t6 = bsl_r(t7, x6, t6);
	}
	{
		t6 = bsl_r(t8, t4, t6);
	}
	x7 = t6;
	let t9: u32;
	if ((x4) > (16u32)) {
		t9 = x4;
	} else {
		t9 = 16u32;
	}
	x8 = t9;
	let t10 = splat(16u32);
	let t11 = mul_r(t10, x7);
	let t12 = b32_r5sls_p(l, lid0, live, arg5, x2, t11, 8u32);
	x9 = t12;
	let t13 = b32_r5sss_p(l, lid0, live, arg5, x2, (120u32).wrapping_mul(x8), 8u32);
	x10 = t13;
	let t14 = splat(4294967295u32);
	let t15 = ceq_r(x9, t14);
	let t16 = ceq_r(x10, t14);
	let t17 = orr_r(t15, t16);
	let t18 = and_r(live, t17);
	{
		let t19 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t18, t19, res);
		live = bic_r(live, t18);
	}
	if any(&live) {
		x11 = 0u32;
		let mut t20 = live;
		loop {
			// Lanes part: each its own rounds.
			let t21 = splat(x11);
			let t22 = clt_r(t21, x6);
			t20 = and_r(t20, t22);
			if !(any(&t20)) { break; }
			let t23 = splat((16u32).wrapping_mul(x11));
			let t24 = add_r(x9, t23);
			let t25 = splat64(((9223372036854775807i64) as u64));
			let t26 = words8(t24);
			stj_u64(t20, t25, |j| (x0 as *mut u8).add(t26[j] as usize * 1));
			let t27 = splat((16u32).wrapping_mul(x11));
			let t28 = add_r(x9, t27);
			let t29 = splat(8u32);
			let t30 = add_r(t28, t29);
			let t31 = splat64((((-9223372036854775807i64).wrapping_sub(1i64)) as u64));
			let t32 = words8(t30);
			stj_u64(t20, t31, |j| (x0 as *mut u8).add(t32[j] as usize * 1));
			let t33 = and_r(t20, live);
			let t34 = x11;
			x11 = (x11).wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x12) < ((120u32).wrapping_mul(x8)))) { break; }
			let t35 = splat(x12);
			let t36 = add_r(x10, t35);
			let t37 = splat64(0u64);
			let t38 = words8(t36);
			stj_u64(live, t37, |j| (x0 as *mut u8).add(t38[j] as usize * 1));
			x12 = (x12).wrapping_add(8u32);
		}
		let t39 = splat(120u32);
		let t40 = add_r(x3, t39);
		b33_sllls_p(l, lid0, live, x0, t40, x9, x6, 8u32);
		let t41 = splat(112u32);
		let t42 = add_r(x3, t41);
		b44_sllss_p(l, lid0, live, x0, t42, x10, x8, 8u32);
		if x5 {
			let t43 = splat(8u32);
			let t44 = mul_r(t43, x7);
			let t45 = b32_r5sls_p(l, lid0, live, arg5, x2, t44, 8u32);
			x13 = t45;
			let t46 = ceq_r(x13, t14);
			let t47 = and_r(live, t46);
			{
				let t48 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t47, t48, res);
				live = bic_r(live, t47);
			}
			if any(&live) {
				x14 = 0u32;
				let mut t49 = live;
				loop {
					// Lanes part: each its own rounds.
					let t50 = splat(x14);
					let t51 = clt_r(t50, x7);
					t49 = and_r(t49, t51);
					if !(any(&t49)) { break; }
					let t52 = splat((8u32).wrapping_mul(x14));
					let t53 = add_r(x13, t52);
					let t54 = splat64(0u64);
					let t55 = words8(t53);
					stj_u64(t49, t54, |j| (x0 as *mut u8).add(t55[j] as usize * 1));
					let t56 = and_r(t49, live);
					let t57 = x14;
					x14 = (x14).wrapping_add(1u32);
				}
				let t58 = splat(216u32);
				let t59 = add_r(x3, t58);
				let t60 = mul_r(t43, x6);
				b33_sllls_p(l, lid0, live, x0, t59, x13, t60, 1u32);
			}
		}
		if any(&live) {
			let t61 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t61, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `rel_open`.
#[inline(always)]
unsafe fn b28_sr5slls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, arg5: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: bool) -> [uint32x4_t; 8] {
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 8];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13 = [Z; 8];
	let mut x14: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = add_r(x3, t0);
	let t2 = ix_on(live, t1);
	let t3 = ld_u32(x0 as *const u8, t2, 1);
	x6 = t3;
	let t4 = splat(1u32);
	let t5 = cgt_r(x6, t4);
	let mut t6 = [Z; 8];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	{
		t6 = bsl_r(t7, x6, t6);
	}
	{
		t6 = bsl_r(t8, t4, t6);
	}
	x7 = t6;
	let t9 = splat(16u32);
	let t10 = cgt_r(x4, t9);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		t11 = bsl_r(t12, x4, t11);
	}
	{
		t11 = bsl_r(t13, t9, t11);
	}
	x8 = t11;
	let t14 = mul_r(t9, x7);
	let t15 = b32_r5sls_p(l, lid0, live, arg5, x2, t14, 8u32);
	x9 = t15;
	let t16 = splat(120u32);
	let t17 = mul_r(t16, x8);
	let t18 = b32_r5sls_p(l, lid0, live, arg5, x2, t17, 8u32);
	x10 = t18;
	let t19 = splat(4294967295u32);
	let t20 = ceq_r(x9, t19);
	let t21 = ceq_r(x10, t19);
	let t22 = orr_r(t20, t21);
	let t23 = and_r(live, t22);
	{
		let t24 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t23, t24, res);
		live = bic_r(live, t23);
	}
	if any(&live) {
		x11 = 0u32;
		let mut t25 = live;
		loop {
			// Lanes part: each its own rounds.
			let t26 = splat(x11);
			let t27 = clt_r(t26, x6);
			t25 = and_r(t25, t27);
			if !(any(&t25)) { break; }
			let t28 = splat((16u32).wrapping_mul(x11));
			let t29 = add_r(x9, t28);
			let t30 = splat64(((9223372036854775807i64) as u64));
			let t31 = words8(t29);
			stj_u64(t25, t30, |j| (x0 as *mut u8).add(t31[j] as usize * 1));
			let t32 = splat((16u32).wrapping_mul(x11));
			let t33 = add_r(x9, t32);
			let t34 = splat(8u32);
			let t35 = add_r(t33, t34);
			let t36 = splat64((((-9223372036854775807i64).wrapping_sub(1i64)) as u64));
			let t37 = words8(t35);
			stj_u64(t25, t36, |j| (x0 as *mut u8).add(t37[j] as usize * 1));
			let t38 = and_r(t25, live);
			let t39 = x11;
			x11 = (x11).wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t40 = mul_r(t16, x8);
			let t41 = splat(x12);
			let t42 = clt_r(t41, t40);
			let t43 = and_r(t42, live);
			if !(any(&t43)) { break; }
			let t44 = splat(x12);
			let t45 = add_r(x10, t44);
			let t46 = splat64(0u64);
			let t47 = words8(t45);
			stj_u64(live, t46, |j| (x0 as *mut u8).add(t47[j] as usize * 1));
			x12 = (x12).wrapping_add(8u32);
		}
		let t48 = add_r(x3, t16);
		b33_sllls_p(l, lid0, live, x0, t48, x9, x6, 8u32);
		let t49 = splat(112u32);
		let t50 = add_r(x3, t49);
		b33_sllls_p(l, lid0, live, x0, t50, x10, x8, 8u32);
		if x5 {
			let t51 = splat(8u32);
			let t52 = mul_r(t51, x7);
			let t53 = b32_r5sls_p(l, lid0, live, arg5, x2, t52, 8u32);
			x13 = t53;
			let t54 = ceq_r(x13, t19);
			let t55 = and_r(live, t54);
			{
				let t56 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t55, t56, res);
				live = bic_r(live, t55);
			}
			if any(&live) {
				x14 = 0u32;
				let mut t57 = live;
				loop {
					// Lanes part: each its own rounds.
					let t58 = splat(x14);
					let t59 = clt_r(t58, x7);
					t57 = and_r(t57, t59);
					if !(any(&t57)) { break; }
					let t60 = splat((8u32).wrapping_mul(x14));
					let t61 = add_r(x13, t60);
					let t62 = splat64(0u64);
					let t63 = words8(t61);
					stj_u64(t57, t62, |j| (x0 as *mut u8).add(t63[j] as usize * 1));
					let t64 = and_r(t57, live);
					let t65 = x14;
					x14 = (x14).wrapping_add(1u32);
				}
				let t66 = splat(216u32);
				let t67 = add_r(x3, t66);
				let t68 = mul_r(t51, x6);
				b33_sllls_p(l, lid0, live, x0, t67, x13, t68, 1u32);
			}
		}
		if any(&live) {
			let t69 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t69, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `rel_claim_rows`.
#[inline(always)]
unsafe fn b29_sr5sls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, arg5: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 8] {
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 8];
	let mut x11: u32 = 0;
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 8];
	let mut x14 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = add_r(x3, t0);
	x5 = t1;
	let t2 = splat(8u32);
	let t3 = add_r(x5, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0 as *const u8, t4, 1);
	x6 = t5;
	let t6 = splat(20u32);
	let t7 = add_r(x5, t6);
	let t8 = ix_on(live, t7);
	let t9 = ld_u32(x0 as *const u8, t8, 1);
	x7 = t9;
	let t10 = splat(24u32);
	let t11 = add_r(x5, t10);
	let t12 = b45_sls_p(l, lid0, live, x0, t11, 8u32);
	x8 = t12;
	let t13 = splat(12u32);
	let t14 = add_r(x5, t13);
	let t15 = ix_on(live, t14);
	let t16 = ld_u32(x0 as *const u8, t15, 1);
	x9 = t16;
	let mut t17 = live;
	loop {
		// Lanes part: each its own rounds.
		let t18 = b46_ll_p(l, lid0, t17, x9, x6);
		let t19: u64 = ((x4) as u64);
		let t20 = splat((t19) as u32);
		let t21 = splat(((t19) >> 32) as u32);
		let t22 = lt64_r(lo(t18), hi(t18), t20, t21);
		t17 = and_r(t17, t22);
		if !(any(&t17)) { break; }
		let t23 = b47_ll_p(l, lid0, t17, x9, x6);
		let t24: [uint32x4_t; 8] = lo(t23);
		x10 = t24;
		x11 = 0u32;
		let mut t25 = t17;
		loop {
			// Lanes part: each its own rounds.
			let t26 = splat(x11);
			let t27 = clt_r(t26, x7);
			t25 = and_r(t25, t27);
			if !(any(&t25)) { break; }
			let t28 = splat((x11).wrapping_mul(776u32));
			let t29 = add_r(x8, t28);
			x12 = t29;
			let t30 = [Z; 8];
			let t31 = add_r(x12, t30);
			let t32 = ix_on(t25, t31);
			let t33 = ld_u32(x0 as *const u8, t32, 1);
			let t34 = mul_r(x10, t33);
			x13 = t34;
			let t35 = splat(16384u32);
			let t36 = cge_r(x13, t35);
			let mut t37 = [Z; 8];
			let t38 = and_r(t25, t36);
			let t39 = bic_r(t25, t36);
			{
				t37 = bsl_r(t38, t35, t37);
			}
			{
				let t40 = splat(64u32);
				t37 = bsl_r(t39, t40, t37);
			}
			let t41 = b48_r5sll_p(l, lid0, t25, arg5, x2, x13, t37);
			x14 = t41;
			let t42 = splat(4294967295u32);
			let t43 = ceq_r(x14, t42);
			let t44 = and_r(t25, t43);
			{
				let t45 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t44, t45, res);
				live = bic_r(live, t44);
			}
			let t46 = and_r(t25, live);
			if any(&t46) {
				let t47 = clt_r(x14, x12);
				let t48 = sub_r(x14, x12);
				let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, Z, t47[r]));
				let t50 = cat_w(t48, t49);
				let t51 = add_r(x12, t2);
				let t52 = mul_r(t2, x9);
				let t53 = add_r(t51, t52);
				let t54 = words8(t53);
				stj_u64(t46, t50, |j| (x0 as *mut u8).add(t54[j] as usize * 1));
			}
			let t55 = and_r(t25, live);
			let t56 = x11;
			x11 = (x11).wrapping_add(1u32);
			t25 = and_r(t25, live);
		}
		let t57 = and_r(t17, live);
		if any(&t57) {
			let t58 = splat(1u32);
			let t59 = add_r(x9, t58);
			let t60 = add_r(x5, t13);
			let t61 = words8(t60);
			stj_u32(t57, t59, |j| (x0 as *mut u8).add(t61[j] as usize * 1));
			let t62 = add_r(x9, t58);
			let t63 = b46_ll_p(l, lid0, t57, t62, x6);
			let t64: [uint32x4_t; 8] = lo(t63);
			let t65 = splat(4u32);
			let t66 = add_r(x5, t65);
			let t67 = words8(t66);
			stj_u32(t57, t64, |j| (x0 as *mut u8).add(t67[j] as usize * 1));
		}
		let t68 = and_r(t17, live);
		let t69 = splat(1u32);
		let t70 = add_r(x9, t69);
		let t71 = x9;
		x9 = t70;
		t17 = and_r(t17, live);
	}
	if any(&live) {
		let t72 = [Z; 8];
		let t73 = add_r(x5, t72);
		let t74 = ix_on(live, t73);
		let t75 = ld_u32(x0 as *const u8, t74, 1);
		let t76 = splat(x4);
		let t77 = add_r(t75, t76);
		let t78 = words8(t73);
		stj_u32(live, t77, |j| (x0 as *mut u8).add(t78[j] as usize * 1));
		let t79 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t79, res);
		live = bic_r(live, live);
	}
	res
}

/// `reach`.
#[inline(always)]
unsafe fn b30_r5sal1_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2b: *const u8, x2i: [uint32x4_t; 8]) -> bool {
	let mut live = k;
	let mut res: bool = false;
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
	let t13 = and_r(t12, live);
	if any(&t13) {
		res = ((1i32) != 0);
		return res;
	}
	let t14: [uint32x4_t; 8] = lo(x2i);
	let t15: u64 = ((x2b) as usize as u64);
	let t16 = splat((t15) as u32);
	let t17 = splat(((t15) >> 32) as u32);
	let t18 = add_r(t16, t14);
	let t19 = clt_r(t18, t16);
	let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t17[r], Z, t19[r]));
	let t21 = cat_w(lo(t18), t20);
	let t22: u64 = 4294967295u64;
	let t23 = splat((t22) as u32);
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t23[r], Z, t21[r], t21[(r + 8)]));
	let mut t25 = [Z; 8];
	let t26 = and_r(live, t24);
	let t27 = bic_r(live, t24);
	{
		let t28 = splat(4294967295u32);
		t25 = bsl_r(t26, t28, t25);
	}
	{
		let t29: [uint32x4_t; 8] = lo(x2i);
		let t30: u64 = ((x2b) as usize as u64);
		let t31 = splat((t30) as u32);
		let t32 = splat(((t30) >> 32) as u32);
		let t33 = add_r(t31, t29);
		let t34 = clt_r(t33, t31);
		let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t32[r], Z, t34[r]));
		let t36 = cat_w(lo(t33), t35);
		let t37: [uint32x4_t; 8] = lo(t36);
		t25 = bsl_r(t27, t37, t25);
	}
	let t38 = b49_o5l_p(l, lid0, live, arg5.wrapping_add(((((30u32).wrapping_add(x1)) as u64)).wrapping_mul(4u64) as usize), t25);
	(arg5.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = ((0i32) != 0);
	return res;
}

/// `ix_entry`.
#[inline(always)]
unsafe fn b31_sai200s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x1b).wrapping_add((184u64) as usize) as *const u8, t1, 200);
	let t3 = splat(112u32);
	let t4 = add_r(t2, t3);
	let t5 = b45_sls_p(l, lid0, live, x0, t4, 8u32);
	let t6 = splat((x2).wrapping_mul(120u32));
	let t7 = add_r(t5, t6);
	res = t7;
	return res;
}

/// `claim`.
#[inline(always)]
unsafe fn b32_r5sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2: u32, x3: u32) -> [uint32x4_t; 8] {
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
		let t9 = b51_r5sal1_p(l, lid0, t1, arg5, x1, ((((x2) as u64)) as usize as *const u8), x6);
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
			let t16 = b52_sll_p(l, lid0, t13, x4, x5, t15);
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

/// `claim`.
#[inline(always)]
unsafe fn b32_r5sls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 8] {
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
		let t13 = b51_r5sl_p(l, lid0, t1, arg5, x1, t12);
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
			let t19 = b52_sll_p(l, lid0, t17, x4, x5, t18);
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
unsafe fn b33_sllls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) {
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
		let t9 = clt_r(x2, lo(x5));
		let t10 = sub_r(x2, lo(x5));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x5[(r + 8)], t9[r]));
		let t12 = cat_w(t10, t11);
		let t13: u64 = ((((x4) as i64)) as u64);
		let t14 = splat((t13) as u32);
		let t15 = splat(((t13) >> 32) as u32);
		let (mut t16xl, mut t16xh, mut t16yl, mut t16yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t16xl.as_mut_ptr().add(0), t12[0]); vst1q_u32(t16xh.as_mut_ptr().add(0), t12[8]); vst1q_u32(t16yl.as_mut_ptr().add(0), t14[0]); vst1q_u32(t16yh.as_mut_ptr().add(0), t15[0]);
		vst1q_u32(t16xl.as_mut_ptr().add(4), t12[1]); vst1q_u32(t16xh.as_mut_ptr().add(4), t12[9]); vst1q_u32(t16yl.as_mut_ptr().add(4), t14[1]); vst1q_u32(t16yh.as_mut_ptr().add(4), t15[1]);
		vst1q_u32(t16xl.as_mut_ptr().add(8), t12[2]); vst1q_u32(t16xh.as_mut_ptr().add(8), t12[10]); vst1q_u32(t16yl.as_mut_ptr().add(8), t14[2]); vst1q_u32(t16yh.as_mut_ptr().add(8), t15[2]);
		vst1q_u32(t16xl.as_mut_ptr().add(12), t12[3]); vst1q_u32(t16xh.as_mut_ptr().add(12), t12[11]); vst1q_u32(t16yl.as_mut_ptr().add(12), t14[3]); vst1q_u32(t16yh.as_mut_ptr().add(12), t15[3]);
		vst1q_u32(t16xl.as_mut_ptr().add(16), t12[4]); vst1q_u32(t16xh.as_mut_ptr().add(16), t12[12]); vst1q_u32(t16yl.as_mut_ptr().add(16), t14[4]); vst1q_u32(t16yh.as_mut_ptr().add(16), t15[4]);
		vst1q_u32(t16xl.as_mut_ptr().add(20), t12[5]); vst1q_u32(t16xh.as_mut_ptr().add(20), t12[13]); vst1q_u32(t16yl.as_mut_ptr().add(20), t14[5]); vst1q_u32(t16yh.as_mut_ptr().add(20), t15[5]);
		vst1q_u32(t16xl.as_mut_ptr().add(24), t12[6]); vst1q_u32(t16xh.as_mut_ptr().add(24), t12[14]); vst1q_u32(t16yl.as_mut_ptr().add(24), t14[6]); vst1q_u32(t16yh.as_mut_ptr().add(24), t15[6]);
		vst1q_u32(t16xl.as_mut_ptr().add(28), t12[7]); vst1q_u32(t16xh.as_mut_ptr().add(28), t12[15]); vst1q_u32(t16yl.as_mut_ptr().add(28), t14[7]); vst1q_u32(t16yh.as_mut_ptr().add(28), t15[7]);
		for j in 0..32 { let q = (((t16xh[j] as u64) << 32 | t16xl[j] as u64) as i64).checked_div(((t16yh[j] as u64) << 32 | t16yl[j] as u64) as i64).unwrap_or(0) as u64; t16xl[j] = q as u32; t16xh[j] = (q >> 32) as u32; }
		let t17: [uint32x4_t; 8] = [vld1q_u32(t16xl.as_ptr().add(0)), vld1q_u32(t16xl.as_ptr().add(4)), vld1q_u32(t16xl.as_ptr().add(8)), vld1q_u32(t16xl.as_ptr().add(12)), vld1q_u32(t16xl.as_ptr().add(16)), vld1q_u32(t16xl.as_ptr().add(20)), vld1q_u32(t16xl.as_ptr().add(24)), vld1q_u32(t16xl.as_ptr().add(28))];
		let t18: [uint32x4_t; 8] = [vld1q_u32(t16xh.as_ptr().add(0)), vld1q_u32(t16xh.as_ptr().add(4)), vld1q_u32(t16xh.as_ptr().add(8)), vld1q_u32(t16xh.as_ptr().add(12)), vld1q_u32(t16xh.as_ptr().add(16)), vld1q_u32(t16xh.as_ptr().add(20)), vld1q_u32(t16xh.as_ptr().add(24)), vld1q_u32(t16xh.as_ptr().add(28))];
		let t19 = cat_w(t17, t18);
		let t20: [uint32x4_t; 8] = lo(t19);
		t5 = bsl_r(t7, t20, t5);
	}
	let t21 = words8(x1);
	stj_u32(live, t5, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
	let t22 = splat(4u32);
	let t23 = add_r(x1, t22);
	let t24 = words8(t23);
	stj_u32(live, x3, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
}

/// `rows_rel`.
#[inline(always)]
unsafe fn b34_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (((x0.wrapping_add(336u64 as usize) as *const u64).read_unaligned()) as u32);
	return res;
}

/// `rel_own_len`.
#[inline(always)]
unsafe fn b35_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((((x1).wrapping_add(40u32)).wrapping_add(0u32)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_start`.
#[inline(always)]
unsafe fn b36_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_start`.
#[inline(always)]
unsafe fn b36_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_end`.
#[inline(always)]
unsafe fn b37_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = b36_s_p(l, lid0, live, x0);
	let t1 = b53_ss_p(l, lid0, live, x0, 0u64);
	res = (t0).wrapping_add(t1);
	return res;
}

/// `rel_end`.
#[inline(always)]
unsafe fn b37_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b36_s_f(l, lid0, x0);
	let t1 = b53_ss_f(l, lid0, x0, 0u64);
	res = (t0).wrapping_add(t1);
	return res;
}

/// `delta_work`.
#[inline(always)]
unsafe fn b38_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> *const u8 {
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
unsafe fn b38_r0_f(l: &Launch, lid0: u32, arg0: *const u8) -> *const u8 {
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

/// `ukl_tg_exclusive_sum`.
#[inline(always)]
unsafe fn b39_lisr8_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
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
		let t4 = b54_llp7_f(l, lid0, x0, x4, &mut x8);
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
	let t9 = b55_ll_f(l, lid0, x0, x4);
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
		let t22 = b55_ll_f(l, lid0, x11, x4);
		x12 = t22;
		let t23 = sub_r(x12, x11);
		let t24 = b57_ll_f(l, lid0, t23, x5);
		let t25 = add_r(t24, x10);
		let t26 = sub_r(t25, x0);
		x7_0 = t26;
		let t27 = b58_ls_f(l, lid0, x12, 31u32);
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

/// `rows_init`.
#[inline(always)]
unsafe fn b40_sllai8ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3b: *const u8, x3i: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (x4))) { break; }
		let t0 = iota(x3i);
		let t1 = ix_on(live, t0);
		let t2 = ld_u32((x3b).wrapping_add(((((x6) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t1, 8);
		let t3 = splat(255u32);
		let t4 = and_r(t2, t3);
		let t5 = splat((x6).wrapping_mul(776u32));
		let t6 = add_r(x2, t5);
		let t7 = [Z; 8];
		let t8 = add_r(t6, t7);
		let t9 = words8(t8);
		stj_u32(live, t4, |j| (x0 as *mut u8).add(t9[j] as usize * 1));
		let t10 = ix_on(live, t0);
		let t11 = ld_u32((x3b).wrapping_add(((((x6) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t10, 8);
		let t12 = splat(65540u32);
		let t13 = ceq_r(t11, t12);
		let mut t14 = [Z; 8];
		let t15 = and_r(live, t13);
		let t16 = bic_r(live, t13);
		{
			let t17 = splat(((-2147483648i32) as u32));
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = splat(((0i32) as u32));
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = splat((x6).wrapping_mul(776u32));
		let t20 = add_r(x2, t19);
		let t21 = splat(4u32);
		let t22 = add_r(t20, t21);
		let t23 = words8(t22);
		stj_u32(live, t14, |j| (x0 as *mut u8).add(t23[j] as usize * 1));
		let t24 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t25 = splat(8u32);
	let t26 = add_r(x1, t25);
	let t27 = splat(x5);
	let t28 = words8(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(20u32);
	let t30 = add_r(x1, t29);
	let t31 = splat(x4);
	let t32 = words8(t30);
	stj_u32(live, t31, |j| (x0 as *mut u8).add(t32[j] as usize * 1));
	let t33 = splat(24u32);
	let t34 = add_r(x1, t33);
	b44_sllss_p(l, lid0, live, x0, t34, x2, x4, 8u32);
}

/// `rows_init`.
#[inline(always)]
unsafe fn b40_sllai24ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3b: *const u8, x3i: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (x4))) { break; }
		let t0 = iota(x3i);
		let t1 = ix_on(live, t0);
		let t2 = ld_u32((x3b).wrapping_add(((((x6) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t1, 24);
		let t3 = splat(255u32);
		let t4 = and_r(t2, t3);
		let t5 = splat((x6).wrapping_mul(776u32));
		let t6 = add_r(x2, t5);
		let t7 = [Z; 8];
		let t8 = add_r(t6, t7);
		let t9 = words8(t8);
		stj_u32(live, t4, |j| (x0 as *mut u8).add(t9[j] as usize * 1));
		let t10 = ix_on(live, t0);
		let t11 = ld_u32((x3b).wrapping_add(((((x6) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t10, 24);
		let t12 = splat(65540u32);
		let t13 = ceq_r(t11, t12);
		let mut t14 = [Z; 8];
		let t15 = and_r(live, t13);
		let t16 = bic_r(live, t13);
		{
			let t17 = splat(((-2147483648i32) as u32));
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = splat(((0i32) as u32));
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = splat((x6).wrapping_mul(776u32));
		let t20 = add_r(x2, t19);
		let t21 = splat(4u32);
		let t22 = add_r(t20, t21);
		let t23 = words8(t22);
		stj_u32(live, t14, |j| (x0 as *mut u8).add(t23[j] as usize * 1));
		let t24 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t25 = splat(8u32);
	let t26 = add_r(x1, t25);
	let t27 = splat(x5);
	let t28 = words8(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(20u32);
	let t30 = add_r(x1, t29);
	let t31 = splat(x4);
	let t32 = words8(t30);
	stj_u32(live, t31, |j| (x0 as *mut u8).add(t32[j] as usize * 1));
	let t33 = splat(24u32);
	let t34 = add_r(x1, t33);
	b44_sllss_p(l, lid0, live, x0, t34, x2, x4, 8u32);
}

/// `rows_init`.
#[inline(always)]
unsafe fn b40_sllp7ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8], x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (x4))) { break; }
		let t0 = ((((x6) as u64)).wrapping_mul(4u64)) as usize / 4;
		let t1 = splat(255u32);
		let t2 = and_r((*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[t0], t1);
		let t3 = splat((x6).wrapping_mul(776u32));
		let t4 = add_r(x2, t3);
		let t5 = [Z; 8];
		let t6 = add_r(t4, t5);
		let t7 = words8(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = ((((x6) as u64)).wrapping_mul(4u64)) as usize / 4;
		let t9 = splat(65540u32);
		let t10 = ceq_r((*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[t8], t9);
		let mut t11 = [Z; 8];
		let t12 = and_r(live, t10);
		let t13 = bic_r(live, t10);
		{
			let t14 = splat(((-2147483648i32) as u32));
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t15 = splat(((0i32) as u32));
			t11 = bsl_r(t13, t15, t11);
		}
		let t16 = splat((x6).wrapping_mul(776u32));
		let t17 = add_r(x2, t16);
		let t18 = splat(4u32);
		let t19 = add_r(t17, t18);
		let t20 = words8(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23 = add_r(x1, t22);
	let t24 = splat(x5);
	let t25 = words8(t23);
	stj_u32(live, t24, |j| (x0 as *mut u8).add(t25[j] as usize * 1));
	let t26 = splat(20u32);
	let t27 = add_r(x1, t26);
	let t28 = splat(x4);
	let t29 = words8(t27);
	stj_u32(live, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
	let t30 = splat(24u32);
	let t31 = add_r(x1, t30);
	b44_sllss_p(l, lid0, live, x0, t31, x2, x4, 8u32);
}

/// `rows_init`.
#[inline(always)]
unsafe fn b40_sllq16x4ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: &mut [[uint32x4_t; 8]; 16], x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (x4))) { break; }
		let t0 = ((((x6) as u64)).wrapping_mul(4u64)) as usize / 4;
		let t1 = splat(255u32);
		let t2 = and_r((*x3)[t0], t1);
		let t3 = splat((x6).wrapping_mul(776u32));
		let t4 = add_r(x2, t3);
		let t5 = [Z; 8];
		let t6 = add_r(t4, t5);
		let t7 = words8(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = ((((x6) as u64)).wrapping_mul(4u64)) as usize / 4;
		let t9 = splat(65540u32);
		let t10 = ceq_r((*x3)[t8], t9);
		let mut t11 = [Z; 8];
		let t12 = and_r(live, t10);
		let t13 = bic_r(live, t10);
		{
			let t14 = splat(((-2147483648i32) as u32));
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t15 = splat(((0i32) as u32));
			t11 = bsl_r(t13, t15, t11);
		}
		let t16 = splat((x6).wrapping_mul(776u32));
		let t17 = add_r(x2, t16);
		let t18 = splat(4u32);
		let t19 = add_r(t17, t18);
		let t20 = words8(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23 = add_r(x1, t22);
	let t24 = splat(x5);
	let t25 = words8(t23);
	stj_u32(live, t24, |j| (x0 as *mut u8).add(t25[j] as usize * 1));
	let t26 = splat(20u32);
	let t27 = add_r(x1, t26);
	let t28 = splat(x4);
	let t29 = words8(t27);
	stj_u32(live, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
	let t30 = splat(24u32);
	let t31 = add_r(x1, t30);
	b44_sllss_p(l, lid0, live, x0, t31, x2, x4, 8u32);
}

/// `one_chunk`.
#[inline(always)]
unsafe fn b41_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0: u32;
		if ((x0) > (1u32)) {
			t0 = x0;
		} else {
			t0 = 1u32;
		}
		if !((((1u32).wrapping_shl((x1) as u32)) < (t0))) { break; }
		let t1 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
	let t2: u32;
	if (((x1).wrapping_add(2u32)) > (4u32)) {
		t2 = (x1).wrapping_add(2u32);
	} else {
		t2 = 4u32;
	}
	res = t2;
	return res;
}



/// `span_set`.
#[inline(always)]
unsafe fn b44_sllss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32, x4: u32) {
	let mut x5 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!((x4).wrapping_sub(1u32)));
	let t1 = and_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	x5 = t2;
	let t3: [uint32x4_t; 8];
	if ((x3) == (0u32)) {
		let t4 = splat(((0i32) as u32));
		t3 = t4;
	} else {
		let t5 = clt_r(x2, lo(x5));
		let t6 = sub_r(x2, lo(x5));
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x5[(r + 8)], t5[r]));
		let t8 = cat_w(t6, t7);
		let t9: u64 = ((((x4) as i64)) as u64);
		let t10 = splat((t9) as u32);
		let t11 = splat(((t9) >> 32) as u32);
		let (mut t12xl, mut t12xh, mut t12yl, mut t12yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t12xl.as_mut_ptr().add(0), t8[0]); vst1q_u32(t12xh.as_mut_ptr().add(0), t8[8]); vst1q_u32(t12yl.as_mut_ptr().add(0), t10[0]); vst1q_u32(t12yh.as_mut_ptr().add(0), t11[0]);
		vst1q_u32(t12xl.as_mut_ptr().add(4), t8[1]); vst1q_u32(t12xh.as_mut_ptr().add(4), t8[9]); vst1q_u32(t12yl.as_mut_ptr().add(4), t10[1]); vst1q_u32(t12yh.as_mut_ptr().add(4), t11[1]);
		vst1q_u32(t12xl.as_mut_ptr().add(8), t8[2]); vst1q_u32(t12xh.as_mut_ptr().add(8), t8[10]); vst1q_u32(t12yl.as_mut_ptr().add(8), t10[2]); vst1q_u32(t12yh.as_mut_ptr().add(8), t11[2]);
		vst1q_u32(t12xl.as_mut_ptr().add(12), t8[3]); vst1q_u32(t12xh.as_mut_ptr().add(12), t8[11]); vst1q_u32(t12yl.as_mut_ptr().add(12), t10[3]); vst1q_u32(t12yh.as_mut_ptr().add(12), t11[3]);
		vst1q_u32(t12xl.as_mut_ptr().add(16), t8[4]); vst1q_u32(t12xh.as_mut_ptr().add(16), t8[12]); vst1q_u32(t12yl.as_mut_ptr().add(16), t10[4]); vst1q_u32(t12yh.as_mut_ptr().add(16), t11[4]);
		vst1q_u32(t12xl.as_mut_ptr().add(20), t8[5]); vst1q_u32(t12xh.as_mut_ptr().add(20), t8[13]); vst1q_u32(t12yl.as_mut_ptr().add(20), t10[5]); vst1q_u32(t12yh.as_mut_ptr().add(20), t11[5]);
		vst1q_u32(t12xl.as_mut_ptr().add(24), t8[6]); vst1q_u32(t12xh.as_mut_ptr().add(24), t8[14]); vst1q_u32(t12yl.as_mut_ptr().add(24), t10[6]); vst1q_u32(t12yh.as_mut_ptr().add(24), t11[6]);
		vst1q_u32(t12xl.as_mut_ptr().add(28), t8[7]); vst1q_u32(t12xh.as_mut_ptr().add(28), t8[15]); vst1q_u32(t12yl.as_mut_ptr().add(28), t10[7]); vst1q_u32(t12yh.as_mut_ptr().add(28), t11[7]);
		for j in 0..32 { let q = (((t12xh[j] as u64) << 32 | t12xl[j] as u64) as i64).checked_div(((t12yh[j] as u64) << 32 | t12yl[j] as u64) as i64).unwrap_or(0) as u64; t12xl[j] = q as u32; t12xh[j] = (q >> 32) as u32; }
		let t13: [uint32x4_t; 8] = [vld1q_u32(t12xl.as_ptr().add(0)), vld1q_u32(t12xl.as_ptr().add(4)), vld1q_u32(t12xl.as_ptr().add(8)), vld1q_u32(t12xl.as_ptr().add(12)), vld1q_u32(t12xl.as_ptr().add(16)), vld1q_u32(t12xl.as_ptr().add(20)), vld1q_u32(t12xl.as_ptr().add(24)), vld1q_u32(t12xl.as_ptr().add(28))];
		let t14: [uint32x4_t; 8] = [vld1q_u32(t12xh.as_ptr().add(0)), vld1q_u32(t12xh.as_ptr().add(4)), vld1q_u32(t12xh.as_ptr().add(8)), vld1q_u32(t12xh.as_ptr().add(12)), vld1q_u32(t12xh.as_ptr().add(16)), vld1q_u32(t12xh.as_ptr().add(20)), vld1q_u32(t12xh.as_ptr().add(24)), vld1q_u32(t12xh.as_ptr().add(28))];
		let t15 = cat_w(t13, t14);
		let t16: [uint32x4_t; 8] = lo(t15);
		t3 = t16;
	}
	let t17 = words8(x1);
	stj_u32(live, t3, |j| (x0 as *mut u8).add(t17[j] as usize * 1));
	let t18 = splat(4u32);
	let t19 = add_r(x1, t18);
	let t20 = splat(x3);
	let t21 = words8(t19);
	stj_u32(live, t20, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
}


/// `span_at`.
#[inline(always)]
unsafe fn b45_sls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(!((x2).wrapping_sub(1u32)));
	let t1 = and_r(x1, t0);
	let t2 = ix_on(live, x1);
	let t3 = ld_u32(x0 as *const u8, t2, 1);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(t3[r]))));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6: u64 = ((((x2) as i64)) as u64);
	let t7 = splat((t6) as u32);
	let t8 = splat(((t6) >> 32) as u32);
	let t9 = mulhi_r(lo(t5), t7);
	let t10 = mul_r(lo(t5), t7);
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t9[r], t5[r], t8[r]), t7[r], t5[(r + 8)]));
	let t12 = cat_w(t10, t11);
	let t13 = add_r(t1, lo(t12));
	let t14 = clt_r(t13, t1);
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(Z, t12[(r + 8)], t14[r]));
	let t16 = cat_w(lo(t13), t15);
	let t17: [uint32x4_t; 8] = lo(t16);
	res = t17;
	return res;
}

/// `chunks_hold`.
#[inline(always)]
unsafe fn b46_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2)));
	x2 = t0;
	let t1: u64 = 1u64;
	let t2 = splat((t1) as u32);
	let t3: [uint32x4_t; 8] = lo(x2);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(63)));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t2[r], vreinterpretq_s32_u32(t4[r])));
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t2[r], vsubq_s32(vreinterpretq_s32_u32(t4[r]), vdupq_n_s32(32))));
	let t7 = cat_w(t5, t6);
	let t8: u64 = 1u64;
	let t9 = splat((t8) as u32);
	let t10 = clt_r(lo(t7), t9);
	let t11 = sub_r(lo(t7), t9);
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t7[(r + 8)], Z, t10[r]));
	let t13 = cat_w(t11, t12);
	let t14: [uint32x4_t; 8] = lo(x1);
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t14[r], vdupq_n_u32(63)));
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t13[r], vreinterpretq_s32_u32(t15[r])));
	let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t13[(r + 8)], vreinterpretq_s32_u32(t15[r])), vshlq_u32(t13[r], vsubq_s32(vreinterpretq_s32_u32(t15[r]), vdupq_n_s32(32)))));
	let t18 = cat_w(t16, t17);
	let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x0[r], vdupq_n_u32(3u32)));
	let t20 = b47_ll_p(l, lid0, live, x0, x1);
	let t21 = mulhi_r(t19, lo(t20));
	let t22 = mul_r(t19, lo(t20));
	let t23 = mla_r(t21, t19, hi(t20));
	let t24 = cat_w(t22, t23);
	let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t18[r], t24[r]));
	let t26 = clt_r(t25, lo(t18));
	let t27 = adc_r(hi(t18), hi(t24), t26);
	let t28 = cat_w(lo(t25), t27);
	res = t28;
	return res;
}

/// `chunk_rows`.
#[inline(always)]
unsafe fn b47_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2)));
	let t1 = add_r(x1, t0);
	let t2 = splat(2u32);
	let t3 = sub_r(t1, t2);
	let t4: u64 = 1u64;
	let t5 = splat((t4) as u32);
	let t6: [uint32x4_t; 8] = lo(t3);
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t6[r], vdupq_n_u32(63)));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t5[r], vreinterpretq_s32_u32(t7[r])));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t5[r], vsubq_s32(vreinterpretq_s32_u32(t7[r]), vdupq_n_s32(32))));
	let t10 = cat_w(t8, t9);
	res = t10;
	return res;
}

/// `claim`.
#[inline(always)]
unsafe fn b48_r5sll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		let t3 = add_r(x5, x3);
		let t4 = splat(1u32);
		let t5 = sub_r(t3, t4);
		let t6 = sub_r(x3, t4);
		let t7 = mvn_r(t6);
		let t8 = and_r(t5, t7);
		x6 = t8;
		let t9 = add_r(x6, x2);
		let t10 = clt_r(t9, x6);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t10[r]));
		let t12 = cat_w(lo(t9), t11);
		let t13 = b51_r5sl_p(l, lid0, t1, arg5, x1, t12);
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
			let t19 = b52_sll_p(l, lid0, t17, x4, x5, t18);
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

/// `ukl_atomic_max`.
#[inline(always)]
unsafe fn b49_o5l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5_x0: *const u8, x1: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(live[r], x1[r], Z));
	let t1 = vmaxvq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(t0[0], t0[1]), t0[2]), t0[3]), t0[4]), t0[5]), t0[6]), t0[7]));
	if t1 != 0 { AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(t1, Relaxed); }
	return res;
}


/// `reach`.
#[inline(always)]
unsafe fn b51_r5sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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
		let t15 = b49_o5l_p(l, lid0, live, arg5.wrapping_add(((((30u32).wrapping_add(x1)) as u64)).wrapping_mul(4u64) as usize), t10);
		if any(&live) { (arg5.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32); }
		let t16 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t16, res);
		live = bic_r(live, live);
	}
	res
}

/// `reach`.
#[inline(always)]
unsafe fn b51_r5sal1_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2b: *const u8, x2i: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		let t39 = b49_o5l_p(l, lid0, live, arg5.wrapping_add(((((30u32).wrapping_add(x1)) as u64)).wrapping_mul(4u64) as usize), t26);
		if any(&live) { (arg5.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32); }
		let t40 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t40, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_atomic_cas`.
#[inline(always)]
unsafe fn b52_sll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
unsafe fn b53_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64) -> u32 {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b60_ss_p(l, lid0, live, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}

/// `clif_rel_len`.
#[inline(always)]
unsafe fn b53_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64) -> u32 {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b60_ss_f(l, lid0, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}

/// `ukl_sg_inclusive_sum_total`.
#[inline(always)]
unsafe fn b54_llp7_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = b55_ll_f(l, lid0, x0, x1);
	x3 = t0;
	let t1 = b58_ls_f(l, lid0, x3, 31u32);
	(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = t1;
	res = x3;
	return res;
}

/// `ukl_sg_inclusive_sum`.
#[inline(always)]
unsafe fn b55_ll_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = b62_ll_f(l, lid0, x0, x1);
	res = t0;
	return res;
}


/// `ukl_sg_shuffle`.
#[inline(always)]
unsafe fn b57_ll_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
unsafe fn b58_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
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


/// `clif_rows_len`.
#[inline(always)]
unsafe fn b60_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64) -> u32 {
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
unsafe fn b60_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64) -> u32 {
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


/// `ukl_sg_inclusive_sum_ref`.
#[inline(always)]
unsafe fn b62_ll_f(l: &Launch, lid0: u32, mut x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	x2 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x2) < (32u32))) { break; }
		let t0 = b64_ls_f(l, lid0, x0, x2);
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


/// `ukl_sg_shuffle_up`.
#[inline(always)]
unsafe fn b64_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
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
pub unsafe fn consolidate_open_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "consolidate_open: a group of one SIMD group (32 threads)");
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
	let mut t1617: bool = !(arg6).is_null();
	if t1617 {
		let mut t1618: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t1618 {
			t1618 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t1619: bool = t1618;
		if !t1619 {
			t1619 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t1617 = t1619;
	}
	if t1617 {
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
