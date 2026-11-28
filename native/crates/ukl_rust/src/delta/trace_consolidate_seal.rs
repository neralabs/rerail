//! `consolidate_seal` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `consolidate_seal_inner`.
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
			let t100 = b6_ai64_p(l, lid0, live, (t86.as_ptr() as *const u8), 0u32);
			let t101 = mvn_r(t100);
			let t102 = and_r(live, t101);
			if any(&t102) {
				b7_ai40l_p(l, lid0, t102, (t72.as_ptr() as *const u8), 0u32, x12);
			}
			let t103: u64 = (2u64).wrapping_mul(4u64);
			let t104 = splat((t103) as u32);
			let t105 = splat(((t103) >> 32) as u32);
			let t106 = add_r(lo(arg1_w), t104);
			let t107 = clt_r(t106, lo(arg1_w));
			let t108 = adc_r(hi(arg1_w), t105, t107);
			let t109 = cat_w(lo(t106), t108);
			let t110: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(((2u64).wrapping_mul(4u64)) as u64 as usize));
			let mut t111 = [Z; 8];
			t111 = ldj_u32(|j| (t110[j] as *const u8) as *const u8);
			let t112 = b5_r0l_p(l, lid0, live, arg0, t111);
			b8_ai40ai64ll_p(l, lid0, live, (t72.as_ptr() as *const u8), 0u32, (t86.as_ptr() as *const u8), 0u32, x12, t112);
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
	let t0 = b9_ls_f(l, lid0, x0, x1);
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
		let t29 = b10_l_p(l, lid0, live, x4_8);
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
		let t81 = b11_r0l_p(l, lid0, t78, arg0, x6);
		let t82 = iota(0u32);
		let t83 = ix_on(t78, t82);
		let t84 = ld_u32(((t81.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t83, 64);
		let t85 = ix_on(t78, t82);
		let t86 = ld_u32(((t81.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t85, 64);
		let t87 = sub_r(t84, t86);
		let t88 = b12_ai64_p(l, lid0, t78, (t81.as_ptr() as *const u8), 0u32);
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
	let t0 = b13_s_p(l, lid0, live, 552u32);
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
	let t19 = b14_l_p(l, lid0, live, t18);
	x3 = t19;
	x2_20 = x3;
	let t20 = mul_r(t16, x1);
	let t21 = add_r(x3, t20);
	let t22 = b14_l_p(l, lid0, live, t21);
	x3 = t22;
	x2_24 = x3;
	let t23 = mul_r(t16, x1);
	let t24 = add_r(x3, t23);
	let t25 = b14_l_p(l, lid0, live, t24);
	x3 = t25;
	x2_28 = x3;
	let t26 = add_r(x2_12, t13);
	let t27 = mul_r(t16, t26);
	let t28 = add_r(x3, t27);
	let t29 = b14_l_p(l, lid0, live, t28);
	x3 = t29;
	x2_32 = x3;
	let t30 = add_r(x2_12, t13);
	let t31 = mul_r(t16, t30);
	let t32 = add_r(x3, t31);
	let t33 = b14_l_p(l, lid0, live, t32);
	x3 = t33;
	x2_36 = x3;
	let t34 = mul_r(t16, x1);
	let t35 = add_r(x3, t34);
	let t36 = b14_l_p(l, lid0, live, t35);
	x3 = t36;
	x2_40 = x3;
	let t37 = mul_r(t16, x1);
	let t38 = add_r(x3, t37);
	let t39 = b14_l_p(l, lid0, live, t38);
	x3 = t39;
	x2_44 = x3;
	let t40 = mul_r(t16, x1);
	let t41 = add_r(x3, t40);
	let t42 = b14_l_p(l, lid0, live, t41);
	x3 = t42;
	x2_48 = x3;
	let t43 = add_r(x1, t13);
	let t44 = mul_r(t16, t43);
	let t45 = add_r(x3, t44);
	let t46 = b14_l_p(l, lid0, live, t45);
	x3 = t46;
	x2_52 = x3;
	let t47 = mul_r(t16, x1);
	let t48 = add_r(x3, t47);
	let t49 = b14_l_p(l, lid0, live, t48);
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
	let t0 = b15_r0l_p(l, lid0, live, arg0, x1);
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

/// `refused`.
#[inline(always)]
unsafe fn b6_ai64_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3: u64 = 8u64;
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
	let t13 = [Z; 8];
	let t14 = cne_r(t12, t13);
	res = t14;
	return res;
}

/// `phase_freeze`.
#[inline(always)]
unsafe fn b7_ai40l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = b17_l_p(l, lid0, live, x1);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t2, 40);
	let t4: u64 = 48u64;
	let t5 = splat((t4) as u32);
	let t6 = add_r(lo(t3), t5);
	let t7 = clt_r(t6, lo(t3));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t3[(r + 8)], Z, t7[r]));
	let t9 = cat_w(lo(t6), t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11: [uint32x4_t; 8] = hi(t9);
	let t12 = addrs(t10, t11, live);
	let mut t13 = [Z; 8];
	t13 = ldj_u8(|j| (t12[j] as *const u8) as *const u8);
	let t14 = b18_ai40_p(l, lid0, live, x0b, x0i);
	let t15 = iota(0u32);
	let t16 = ix_on(live, t15);
	let t17 = ld_u32((t14.as_ptr() as *const u8) as *const u8, t16, 184);
	b16_llll_p(l, lid0, live, x1, t0, t13, t17);
	let t18 = b20_l_p(l, lid0, live, x1);
	b19_llss_p(l, lid0, live, x1, t18, 0u32, 0u32);
	let t19 = b21_l_p(l, lid0, live, x1);
	b19_llss_p(l, lid0, live, x1, t19, 0u32, 0u32);
}

/// `phase_seal`.
#[inline]
unsafe fn b8_ai40ai64ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16]) {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3: u64 = 8u64;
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
	x4 = t12;
	let t13 = [Z; 8];
	x5 = t13;
	x6 = t13;
	let t14 = ceq_r(x4, t13);
	let t15 = and_r(live, t14);
	if any(&t15) {
		let t16 = b17_l_p(l, lid0, t15, x2);
		let t17 = b22_ll_p(l, lid0, t15, x2, t16);
		x5 = bsl_r(t15, t17, x5);
		let t18 = b21_l_p(l, lid0, t15, x2);
		let t19 = b22_ll_p(l, lid0, t15, x2, t18);
		x6 = bsl_r(t15, t19, x6);
		let t20: u64 = 360u64;
		let t21 = splat((t20) as u32);
		let t22 = add_r(lo(x2), t21);
		let t23 = clt_r(t22, lo(x2));
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t23[r]));
		let t25 = cat_w(lo(t22), t24);
		let t26 = words16(t25);
		let t27 = words8(x5);
		let t28 = words8(t15);
		for j in 0..32 { if t28[j] != 0 { ((((t26[32 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t27[j]); } }
		let t29: u64 = 364u64;
		let t30 = splat((t29) as u32);
		let t31 = add_r(lo(x2), t30);
		let t32 = clt_r(t31, lo(x2));
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t32[r]));
		let t34 = cat_w(lo(t31), t33);
		let t35 = words16(t34);
		let t36 = words8(x6);
		let t37 = words8(t15);
		for j in 0..32 { if t37[j] != 0 { ((((t35[32 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t36[j]); } }
		let t38 = b20_l_p(l, lid0, t15, x2);
		let t39 = b22_ll_p(l, lid0, t15, x2, t38);
		let t40: u64 = 368u64;
		let t41 = splat((t40) as u32);
		let t42 = add_r(lo(x2), t41);
		let t43 = clt_r(t42, lo(x2));
		let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t43[r]));
		let t45 = cat_w(lo(t42), t44);
		let t46 = words16(t45);
		let t47 = words8(t39);
		let t48 = words8(t15);
		for j in 0..32 { if t48[j] != 0 { ((((t46[32 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t47[j]); } }
		let t49 = ix_on(t15, t0);
		let t50 = ld_u64(x1b as *const u8, t49, 64);
		let t51: u64 = 40u64;
		let t52 = splat((t51) as u32);
		let t53 = add_r(lo(t50), t52);
		let t54 = clt_r(t53, lo(t50));
		let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t50[(r + 8)], Z, t54[r]));
		let t56 = cat_w(lo(t53), t55);
		let t57: [uint32x4_t; 8] = lo(t56);
		let t58: [uint32x4_t; 8] = hi(t56);
		let t59 = addrs(t57, t58, t15);
		let mut t60 = [Z; 16];
		t60 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
		let t61: u64 = 376u64;
		let t62 = splat((t61) as u32);
		let t63 = add_r(lo(x2), t62);
		let t64 = clt_r(t63, lo(x2));
		let t65: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t64[r]));
		let t66 = cat_w(lo(t63), t65);
		let t67 = words16(t66);
		let t68 = words16(t60);
		let t69 = words8(t15);
		for j in 0..32 { if t69[j] != 0 { ((((t67[32 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t68[32 + j] as u64) << 32 | t68[j] as u64)); } }
		let t70: u64 = 332u64;
		let t71 = splat((t70) as u32);
		let t72 = add_r(lo(x2), t71);
		let t73 = clt_r(t72, lo(x2));
		let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t73[r]));
		let t75 = cat_w(lo(t72), t74);
		let t76 = words16(t75);
		let t77 = words8(t15);
		for j in 0..32 { if t77[j] != 0 { ((((t76[32 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(2u32); } }
	}
	let t78: u64 = 0u64;
	let t79 = splat((t78) as u32);
	let t80: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x3[r], x3[(r + 8)], t79[r], Z));
	let t81 = and_r(live, t80);
	{
		live = bic_r(live, t81);
	}
	if any(&live) {
		let t82: u64 = 320u64;
		let t83 = splat((t82) as u32);
		let t84 = add_r(lo(x3), t83);
		let t85 = clt_r(t84, lo(x3));
		let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t85[r]));
		let t87 = cat_w(lo(t84), t86);
		let t88 = words16(t87);
		let t89 = words8(live);
		for j in 0..32 { if t89[j] != 0 { ((((t88[32 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(48u64); } }
		let t90: u64 = 328u64;
		let t91 = splat((t90) as u32);
		let t92 = add_r(lo(x3), t91);
		let t93 = clt_r(t92, lo(x3));
		let t94: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t93[r]));
		let t95 = cat_w(lo(t92), t94);
		let t96 = words16(t95);
		let t97 = words8(x4);
		let t98 = words8(live);
		for j in 0..32 { if t98[j] != 0 { ((((t96[32 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8) as *mut u64).write_unaligned((((t97[j]) as usize).wrapping_mul(1) as u64)); } }
		let t99 = b23_ai64_p(l, lid0, live, x1b, x1i);
		let t100: u64 = 336u64;
		let t101 = splat((t100) as u32);
		let t102 = add_r(lo(x3), t101);
		let t103 = clt_r(t102, lo(x3));
		let t104: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t103[r]));
		let t105 = cat_w(lo(t102), t104);
		let t106 = words16(t105);
		let t107 = words8(t99);
		let t108 = words8(live);
		for j in 0..32 { if t108[j] != 0 { ((((t106[32 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8) as *mut u64).write_unaligned((((t107[j]) as usize).wrapping_mul(1) as u64)); } }
		let t109: u64 = 344u64;
		let t110 = splat((t109) as u32);
		let t111 = add_r(lo(x3), t110);
		let t112 = clt_r(t111, lo(x3));
		let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t112[r]));
		let t114 = cat_w(lo(t111), t113);
		let t115 = words16(t114);
		let t116 = words8(x5);
		let t117 = words8(live);
		for j in 0..32 { if t117[j] != 0 { ((((t115[32 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8) as *mut u64).write_unaligned((((t116[j]) as usize).wrapping_mul(1) as u64)); } }
		let t118: u64 = 352u64;
		let t119 = splat((t118) as u32);
		let t120 = add_r(lo(x3), t119);
		let t121 = clt_r(t120, lo(x3));
		let t122: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t121[r]));
		let t123 = cat_w(lo(t120), t122);
		let t124 = words16(t123);
		let t125 = words8(x6);
		let t126 = words8(live);
		for j in 0..32 { if t126[j] != 0 { ((((t124[32 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8) as *mut u64).write_unaligned((((t125[j]) as usize).wrapping_mul(1) as u64)); } }
		let t127 = ceq_r(x4, t13);
		let mut t128 = [Z; 16];
		let t129 = and_r(live, t127);
		let t130 = bic_r(live, t127);
		if any(&t129) {
			let t131 = iota(x0i);
			let t132 = ix_on(t129, t131);
			let t133 = ld_u64(x0b as *const u8, t132, 40);
			let t134 = ix_on(t129, t131);
			let t135 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t134, 40);
			let t136 = add_r(x5, x6);
			let t137 = clt_r(t136, x5);
			let t138: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t137[r]));
			let t139 = cat_w(lo(t136), t138);
			let t140: [uint32x4_t; 16];
			let t141 = bits(&t129);
			if t141.count_ones() <= 2 {
				let t142 = words16(t133);
				let t143 = words8(t135);
				let t144 = words16(t139);
				let mut t145 = [0u32; 64];
				let mut t146 = t141;
				while t146 != 0 {
					let j = t146.trailing_zeros() as usize;
					t146 &= t146 - 1;
					let t147 = b24_sss_f(l, lid0, (((t142[32 + j] as u64) << 32 | t142[j] as u64) as usize as *const u8), t143[j], ((t144[32 + j] as u64) << 32 | t144[j] as u64));
					t145[j] = vgetq_lane_u32::<0>(t147[0]);
					t145[32 + j] = vgetq_lane_u32::<0>(t147[8]);
				}
				t140 = regs16(t145);
			} else {
				let t148 = b24_lll_p(l, lid0, t129, t133, t135, t139);
				t140 = t148;
			}
			t128 = bsl_w(t129, t140, t128);
		}
		{
			let t149 = splat64(0u64);
			t128 = bsl_w(t130, t149, t128);
		}
		let t150: u64 = 360u64;
		let t151 = splat((t150) as u32);
		let t152 = add_r(lo(x3), t151);
		let t153 = clt_r(t152, lo(x3));
		let t154: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3[(r + 8)], Z, t153[r]));
		let t155 = cat_w(lo(t152), t154);
		let t156 = words16(t155);
		let t157 = words16(t128);
		let t158 = words8(live);
		for j in 0..32 { if t158[j] != 0 { ((((t156[32 + j] as u64) << 32 | t156[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t157[32 + j] as u64) << 32 | t157[j] as u64)); } }
	}
}

/// `delta_wide`.
#[inline(always)]
unsafe fn b9_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: *const u8) -> [uint32x4_t; 16] {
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
unsafe fn b10_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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
unsafe fn b11_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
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
	let t49 = b25_l_p(l, lid0, live, x3_0);
	x3_32 = t49;
	let t50 = b26_l_p(l, lid0, live, x3_0);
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
	let t108 = b27_r0_p(l, lid0, live, arg0);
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
unsafe fn b12_ai64_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 64);
	let t3 = b26_l_p(l, lid0, live, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t4, 64);
	let t6 = b25_l_p(l, lid0, live, t5);
	let t7 = sub_r(t3, t6);
	res = t7;
	return res;
}

/// `r64`.
#[inline(always)]
unsafe fn b13_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (((x0).wrapping_add(63u32)) & (!(63u32)));
	return res;
}

/// `r64`.
#[inline(always)]
unsafe fn b14_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
unsafe fn b15_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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

/// `rel_seal`.
#[inline(always)]
unsafe fn b16_llll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x2, t0);
	let mut t2 = [Z; 8];
	let t3 = and_r(live, t1);
	let t4 = bic_r(live, t1);
	{
		let t5 = [Z; 8];
		t2 = bsl_r(t3, t5, t2);
	}
	{
		t2 = bsl_r(t4, x2, t2);
	}
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t2[r], vdupq_n_u32(65535)));
	let t7 = add_r(lo(x0), x1);
	let t8 = clt_r(t7, lo(x0));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t8[r]));
	let t10 = cat_w(lo(t7), t9);
	let t11: u64 = 16u64;
	let t12 = splat((t11) as u32);
	let t13 = add_r(lo(t10), t12);
	let t14 = clt_r(t13, lo(t10));
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t10[(r + 8)], Z, t14[r]));
	let t16 = cat_w(lo(t13), t15);
	let t17 = words16(t16);
	let t18 = words8(t6);
	let t19 = words8(live);
	for j in 0..32 { if t19[j] != 0 { ((((t17[32 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8) as *mut u16).write_unaligned(((t18[j]) as u16)); } }
	let t20 = ceq_r(x2, t0);
	let mut t21 = [Z; 8];
	let t22 = and_r(live, t20);
	let t23 = bic_r(live, t20);
	{
		let t24 = [Z; 8];
		t21 = bsl_r(t22, t24, t21);
	}
	{
		let t25 = splat(1u32);
		t21 = bsl_r(t23, t25, t21);
	}
	let t26 = splat(32u32);
	let t27 = add_r(x1, t26);
	let t28 = add_r(lo(x0), t27);
	let t29 = clt_r(t28, lo(x0));
	let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t29[r]));
	let t31 = cat_w(lo(t28), t30);
	let t32 = words16(t31);
	let t33 = words8(t21);
	let t34 = words8(live);
	for j in 0..32 { if t34[j] != 0 { ((((t32[32 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t33[j]); } }
	let t35 = splat(36u32);
	let t36 = add_r(x1, t35);
	let t37 = add_r(lo(x0), t36);
	let t38 = clt_r(t37, lo(x0));
	let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t38[r]));
	let t40 = cat_w(lo(t37), t39);
	let t41 = words16(t40);
	let t42 = words8(x3);
	let t43 = words8(live);
	for j in 0..32 { if t43[j] != 0 { ((((t41[32 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t42[j]); } }
	let t44 = b22_ll_p(l, lid0, live, x0, x1);
	let t45 = splat(12u32);
	let t46 = add_r(x1, t45);
	let t47 = add_r(lo(x0), t46);
	let t48 = clt_r(t47, lo(x0));
	let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t48[r]));
	let t50 = cat_w(lo(t47), t49);
	let t51 = words16(t50);
	let t52 = words8(t44);
	let t53 = words8(live);
	for j in 0..32 { if t53[j] != 0 { ((((t51[32 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t52[j]); } }
	let t54 = splat(4u32);
	let t55 = add_r(x1, t54);
	let t56 = add_r(lo(x0), t55);
	let t57 = clt_r(t56, lo(x0));
	let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t57[r]));
	let t59 = cat_w(lo(t56), t58);
	let t60: [uint32x4_t; 8] = lo(t59);
	let t61: [uint32x4_t; 8] = hi(t59);
	let t62 = addrs(t60, t61, live);
	let mut t63 = [Z; 8];
	t63 = ldj_u32(|j| (t62[j] as *const u8) as *const u8);
	let t64 = splat(1u32);
	let t65 = orr_r(t63, t64);
	let t66 = words16(t59);
	let t67 = words8(t65);
	let t68 = words8(live);
	for j in 0..32 { if t68[j] != 0 { ((((t66[32 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t67[j]); } }
}

/// `rows_rel`.
#[inline(always)]
unsafe fn b17_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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

/// `keys_of`.
#[inline(always)]
unsafe fn b18_ai40_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 184]; 32] {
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
	let t3 = b28_ai40_p(l, lid0, live, x0b, x0i);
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
		let t42 = b29_lsl_p(l, lid0, t5, t22, x4, t41);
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

/// `rel_seal`.
#[inline(always)]
unsafe fn b19_llss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32, x3: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if ((x2) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		t0 = x2;
	}
	let t1 = add_r(lo(x0), x1);
	let t2 = clt_r(t1, lo(x0));
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t2[r]));
	let t4 = cat_w(lo(t1), t3);
	let t5: u64 = 16u64;
	let t6 = splat((t5) as u32);
	let t7 = add_r(lo(t4), t6);
	let t8 = clt_r(t7, lo(t4));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t4[(r + 8)], Z, t8[r]));
	let t10 = cat_w(lo(t7), t9);
	let t11 = words16(t10);
	let t12 = words8(live);
	for j in 0..32 { if t12[j] != 0 { ((((t11[32 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8) as *mut u16).write_unaligned(((t0) as u16)); } }
	let t13: u32;
	if ((x2) == (4294967295u32)) {
		t13 = 0u32;
	} else {
		t13 = 1u32;
	}
	let t14 = splat(32u32);
	let t15 = add_r(x1, t14);
	let t16 = add_r(lo(x0), t15);
	let t17 = clt_r(t16, lo(x0));
	let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t17[r]));
	let t19 = cat_w(lo(t16), t18);
	let t20 = words16(t19);
	let t21 = words8(live);
	for j in 0..32 { if t21[j] != 0 { ((((t20[32 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t13); } }
	let t22 = splat(36u32);
	let t23 = add_r(x1, t22);
	let t24 = add_r(lo(x0), t23);
	let t25 = clt_r(t24, lo(x0));
	let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t25[r]));
	let t27 = cat_w(lo(t24), t26);
	let t28 = words16(t27);
	let t29 = words8(live);
	for j in 0..32 { if t29[j] != 0 { ((((t28[32 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(x3); } }
	let t30 = b22_ll_p(l, lid0, live, x0, x1);
	let t31 = splat(12u32);
	let t32 = add_r(x1, t31);
	let t33 = add_r(lo(x0), t32);
	let t34 = clt_r(t33, lo(x0));
	let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t34[r]));
	let t36 = cat_w(lo(t33), t35);
	let t37 = words16(t36);
	let t38 = words8(t30);
	let t39 = words8(live);
	for j in 0..32 { if t39[j] != 0 { ((((t37[32 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t38[j]); } }
	let t40 = splat(4u32);
	let t41 = add_r(x1, t40);
	let t42 = add_r(lo(x0), t41);
	let t43 = clt_r(t42, lo(x0));
	let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t43[r]));
	let t45 = cat_w(lo(t42), t44);
	let t46: [uint32x4_t; 8] = lo(t45);
	let t47: [uint32x4_t; 8] = hi(t45);
	let t48 = addrs(t46, t47, live);
	let mut t49 = [Z; 8];
	t49 = ldj_u32(|j| (t48[j] as *const u8) as *const u8);
	let t50 = splat(1u32);
	let t51 = orr_r(t49, t50);
	let t52 = words16(t45);
	let t53 = words8(t51);
	let t54 = words8(live);
	for j in 0..32 { if t54[j] != 0 { ((((t52[32 + j] as u64) << 32 | t52[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t53[j]); } }
}

/// `parts_rel`.
#[inline(always)]
unsafe fn b20_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u64 = 344u64;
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

/// `gone_rel`.
#[inline(always)]
unsafe fn b21_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u64 = 352u64;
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
unsafe fn b22_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

/// `n_out`.
#[inline(always)]
unsafe fn b23_ai64_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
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

/// `due_to_merge`.
#[inline(always)]
unsafe fn b24_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u64) -> [uint32x4_t; 16] {
	let mut x3: u64 = 0;
	let mut x4 = [Z; 16];
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	x3 = x2;
	let t0 = splat64(1u64);
	x4 = t0;
	x5 = x1;
	let mut t1 = live;
	let mut t2 = [Z; 8];
	loop {
		// Lanes part: each its own rounds.
		let t3 = splat(if ((x5) != (4294967295u32)) { u32::MAX } else { 0 });
		t1 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t1[r], t2[r]), t3[r]));
		if !(any(&t1)) { break; }
		let t4 = b30_ss_p(l, lid0, t1, x0, x5);
		x6 = t4;
		x7 = ((((x6.wrapping_add(360u64 as usize) as *const u32).read_unaligned()) as u64)).wrapping_add((((x6.wrapping_add(364u64 as usize) as *const u32).read_unaligned()) as u64));
		if (((2u64).wrapping_mul(x3)) <= (x7)) {
			t2 = orr_r(t2, t1);
		}
		let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t1[r], live[r]), t2[r]));
		if any(&t5) {
			x3 = (x3).wrapping_add(x7);
			let t6: u64 = 1u64;
			let t7 = splat((t6) as u32);
			let t8 = add_r(lo(x4), t7);
			let t9 = clt_r(t8, lo(x4));
			let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t9[r]));
			let t11 = cat_w(lo(t8), t10);
			let t12 = x4;
			x4 = bsl_w(t5, t11, x4);
			let t13 = b31_ss_p(l, lid0, t5, x0, x5);
			x5 = (t13.as_ptr().wrapping_add(40u64 as usize) as *const u32).read_unaligned();
		}
		let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t1[r], live[r]), t2[r]));
	}
	if any(&live) {
		res = bsl_w(live, x4, res);
		live = bic_r(live, live);
	}
	res
}

/// `due_to_merge`.
#[inline(always)]
unsafe fn b24_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = x2;
	let t0 = splat64(1u64);
	x4 = t0;
	x5 = x1;
	let mut t1 = live;
	let mut t2 = [Z; 8];
	loop {
		// Lanes part: each its own rounds.
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x5, t3);
		t1 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t1[r], t2[r]), t4[r]));
		if !(any(&t1)) { break; }
		let t5 = b30_ll_p(l, lid0, t1, x0, x5);
		x6 = t5;
		let t6: [uint32x4_t; 8] = lo(x6);
		let t7: [uint32x4_t; 8] = hi(x6);
		let t8 = addrs(t6, t7, t1);
		let t9: u64 = 360u64;
		let t10 = splat((t9) as u32);
		let t11 = add_r(lo(x6), t10);
		let t12 = clt_r(t11, lo(x6));
		let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x6[(r + 8)], Z, t12[r]));
		let t14 = cat_w(lo(t11), t13);
		let t15: [usize; 32] = core::array::from_fn(|j| t8[j].wrapping_add((360u64) as u64 as usize));
		let mut t16 = [Z; 8];
		t16 = ldj_u32(|j| (t15[j] as *const u8) as *const u8);
		let t17: u64 = 364u64;
		let t18 = splat((t17) as u32);
		let t19 = add_r(lo(x6), t18);
		let t20 = clt_r(t19, lo(x6));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x6[(r + 8)], Z, t20[r]));
		let t22 = cat_w(lo(t19), t21);
		let t23: [usize; 32] = core::array::from_fn(|j| t8[j].wrapping_add((364u64) as u64 as usize));
		let mut t24 = [Z; 8];
		t24 = ldj_u32(|j| (t23[j] as *const u8) as *const u8);
		let t25 = add_r(t16, t24);
		let t26 = clt_r(t25, t16);
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t26[r]));
		let t28 = cat_w(lo(t25), t27);
		x7 = t28;
		let t29: u64 = 2u64;
		let t30 = splat((t29) as u32);
		let t31 = mulhi_r(t30, lo(x3));
		let t32 = mul_r(t30, lo(x3));
		let t33 = mla_r(t31, t30, hi(x3));
		let t34 = cat_w(t32, t33);
		let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x7[r], x7[(r + 8)], t34[r], t34[(r + 8)]));
		let t36 = mvn_r(t35);
		let t37 = and_r(t1, t36);
		if any(&t37) {
			t2 = orr_r(t2, t37);
		}
		let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t1[r], live[r]), t2[r]));
		if any(&t38) {
			let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x3[r], x7[r]));
			let t40 = clt_r(t39, lo(x3));
			let t41 = adc_r(hi(x3), hi(x7), t40);
			let t42 = cat_w(lo(t39), t41);
			x3 = t42;
			let t43: u64 = 1u64;
			let t44 = splat((t43) as u32);
			let t45 = add_r(lo(x4), t44);
			let t46 = clt_r(t45, lo(x4));
			let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t46[r]));
			let t48 = cat_w(lo(t45), t47);
			let t49 = x4;
			x4 = bsl_w(t38, t48, x4);
			let t50 = b31_ll_p(l, lid0, t38, x0, x5);
			let t51 = iota(0u32);
			let t52 = ix_on(t38, t51);
			let t53 = ld_u32(((t50.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t52, 64);
			x5 = t53;
		}
		let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t1[r], live[r]), t2[r]));
	}
	if any(&live) {
		res = bsl_w(live, x4, res);
		live = bic_r(live, live);
	}
	res
}

/// `rel_start`.
#[inline(always)]
unsafe fn b25_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_start`.
#[inline(always)]
unsafe fn b25_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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
unsafe fn b26_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = b25_s_p(l, lid0, live, x0);
	let t1 = b32_ss_p(l, lid0, live, x0, 0u64);
	res = (t0).wrapping_add(t1);
	return res;
}

/// `rel_end`.
#[inline(always)]
unsafe fn b26_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b25_l_p(l, lid0, live, x0);
	let t1 = b32_ls_p(l, lid0, live, x0, 0u64);
	let t2 = add_r(t0, t1);
	res = t2;
	return res;
}

/// `delta_work`.
#[inline(always)]
unsafe fn b27_r0_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8) -> *const u8 {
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

/// `src_arity`.
#[inline(always)]
unsafe fn b28_ai40_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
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
unsafe fn b29_lsl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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

/// `blk`.
#[inline(always)]
unsafe fn b30_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = b33_ss_p(l, lid0, live, x0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b30_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b33_ll_p(l, lid0, live, x0, x1);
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

/// `layer_of`.
#[inline(always)]
unsafe fn b31_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> [u8; 64] {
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
	let t0 = b30_ss_p(l, lid0, live, x0, x1);
	x2 = t0;
	x3_0 = x2.wrapping_add((x2.wrapping_add(336u64 as usize) as *const u64).read_unaligned() as usize);
	x3_8 = x2.wrapping_add((x2.wrapping_add(344u64 as usize) as *const u64).read_unaligned() as usize);
	x3_16 = x2.wrapping_add((x2.wrapping_add(352u64 as usize) as *const u64).read_unaligned() as usize);
	let t1 = b25_s_p(l, lid0, live, x3_0);
	x3_32 = t1;
	let t2 = b26_s_p(l, lid0, live, x3_0);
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
	let t4 = b34_s_p(l, lid0, live, x0);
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
unsafe fn b31_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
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
	let t0 = b30_ll_p(l, lid0, live, x0, x1);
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
	let t49 = b25_l_p(l, lid0, live, x3_0);
	x3_32 = t49;
	let t50 = b26_l_p(l, lid0, live, x3_0);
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
	let t108 = b34_l_p(l, lid0, live, x0);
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

/// `clif_rel_len`.
#[inline(always)]
unsafe fn b32_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64) -> u32 {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b35_ss_p(l, lid0, live, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}

/// `clif_rel_len`.
#[inline(always)]
unsafe fn b32_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b35_ls_p(l, lid0, live, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}

/// `desc_row`.
#[inline(always)]
unsafe fn b33_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> *const u8 {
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
unsafe fn b33_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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

/// `delta_work`.
#[inline(always)]
unsafe fn b34_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> *const u8 {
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
unsafe fn b34_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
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

/// `clif_rows_len`.
#[inline(always)]
unsafe fn b35_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64) -> u32 {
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
unsafe fn b35_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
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

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn consolidate_seal_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "consolidate_seal: a group of one SIMD group (32 threads)");
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let x3: *const u8 = *argv.add(3);
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t1732: bool = !(arg6).is_null();
	if t1732 {
		let mut t1733: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t1733 {
			t1733 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t1734: bool = t1733;
		if !t1734 {
			t1734 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t1732 = t1734;
	}
	if t1732 {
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
