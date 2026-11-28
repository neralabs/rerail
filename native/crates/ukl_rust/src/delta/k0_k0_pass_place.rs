//! `k0_pass_place` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `k0_pass_place_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2sr4r5g_f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 200]; 32];
	let mut x18 = [[0u8; 136]; 32];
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
	let mut x11 = [Z; 8];
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 8];
	let mut x14 = [Z; 16];
	let mut x15 = [Z; 16];
	let mut x16 = [Z; 16];
	let mut x17 = [Z; 8];
	let mut x19: u32 = 0;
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
			x12 = t8;
			let t72 = (x10.as_mut_ptr() as *const u8);
			let t73 = b3_r0lllai200p7_p(l, lid0, live, arg0, arg1_w, arg2_w, x9, t72, 0u32, &mut x11);
			x13 = t73;
			let t74: u64 = (2u64).wrapping_mul(4u64);
			let t75 = splat((t74) as u32);
			let t76 = splat(((t74) >> 32) as u32);
			let t77 = add_r(lo(arg1_w), t75);
			let t78 = clt_r(t77, lo(arg1_w));
			let t79 = adc_r(hi(arg1_w), t76, t78);
			let t80 = cat_w(lo(t77), t79);
			let t81: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(((2u64).wrapping_mul(4u64)) as u64 as usize));
			let mut t82 = [Z; 8];
			t82 = ldj_u32(|j| (t81[j] as *const u8) as *const u8);
			let t83 = b4_r0l_p(l, lid0, live, arg0, t82);
			x14 = t83;
			let t84: [uint32x4_t; 8] = lo(x14);
			let t85: [uint32x4_t; 8] = hi(x14);
			let t86 = addrs(t84, t85, live);
			let t87 = b5_r0l_p(l, lid0, live, arg0, arg2_w);
			x15 = t87;
			let t88: [uint32x4_t; 8] = lo(x15);
			let t89: [uint32x4_t; 8] = hi(x15);
			let t90 = addrs(t88, t89, live);
			let t91: u64 = (13u64).wrapping_mul(4u64);
			let t92 = splat((t91) as u32);
			let t93 = splat(((t91) >> 32) as u32);
			let t94 = add_r(lo(arg1_w), t92);
			let t95 = clt_r(t94, lo(arg1_w));
			let t96 = adc_r(hi(arg1_w), t93, t95);
			let t97 = cat_w(lo(t94), t96);
			let t98: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(((13u64).wrapping_mul(4u64)) as u64 as usize));
			let mut t99 = [Z; 8];
			t99 = ldj_u32(|j| (t98[j] as *const u8) as *const u8);
			let t100 = b4_r0l_p(l, lid0, live, arg0, t99);
			x16 = t100;
			let t101: [uint32x4_t; 8] = lo(x16);
			let t102: [uint32x4_t; 8] = hi(x16);
			let t103 = addrs(t101, t102, live);
			let t104 = b6_l_p(l, lid0, live, x15);
			x17 = t104;
			let t105 = words8(live);
			for j in 0..32 { if t105[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
			let t106 = words8(live);
			for j in 0..32 { if t106[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t107 = iota(0u32);
			let t108 = words8(t107);
			stj_u32(live, t4, |j| ((x18.as_mut_ptr() as *const u8) as *mut u8).add(t108[j] as usize * 136));
			let t109 = words8(live);
			for j in 0..32 { if t109[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t110 = words8(t107);
			stj_u32(live, t4, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t110[j] as usize * 136));
			let t111 = words8(live);
			for j in 0..32 { if t111[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
			let t112 = splat64(0u64);
			let t113 = words8(t107);
			stj_u64(live, t112, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t113[j] as usize * 136));
			let t114 = splat(if ((1i32) != 0) { 1 } else { 0 });
			let t115 = words8(t107);
			stj_u8(live, t114, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t115[j] as usize * 136));
			let t116: u64 = 8u64;
			let t117 = splat((t116) as u32);
			let t118 = add_r(lo(arg2_w), t117);
			let t119 = clt_r(t118, lo(arg2_w));
			let t120: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(arg2_w[(r + 8)], Z, t119[r]));
			let t121 = cat_w(lo(t118), t120);
			let t122: [usize; 32] = core::array::from_fn(|j| t30[j].wrapping_add((8u64) as u64 as usize));
			let mut t123 = [Z; 16];
			t123 = ldj_u64(|j| (t122[j] as *const u8) as *const u8);
			let t124: [uint32x4_t; 8] = lo(t123);
			let t125 = words8(t107);
			stj_u32(live, t124, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t125[j] as usize * 136));
			x19 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x19) < (8u32))) { break; }
				let t126 = b7_l_p(l, lid0, live, x17);
				let t127 = splat(8u32);
				let t128 = mul_r(t127, x9);
				let t129 = splat(x19);
				let t130 = add_r(t128, t129);
				let t131 = splat(4u32);
				let t132 = mul_r(t131, t130);
				let t133 = add_r(t126, t132);
				let t134 = add_r(lo(x14), t133);
				let t135 = clt_r(t134, lo(x14));
				let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x14[(r + 8)], Z, t135[r]));
				let t137 = cat_w(lo(t134), t136);
				let t138: [uint32x4_t; 8] = lo(t137);
				let t139: [uint32x4_t; 8] = hi(t137);
				let t140 = addrs(t138, t139, live);
				let mut t141 = [Z; 8];
				t141 = ldj_u32(|j| (t140[j] as *const u8) as *const u8);
				let t142 = words8(t107);
				stj_u32(live, t141, |j| ((((x18.as_mut_ptr() as *const u8)).wrapping_add((32u64) as usize)).wrapping_add(((((x19) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t142[j] as usize * 136));
				let t143: u64 = ((((4u32).wrapping_add(x19)) as u64)).wrapping_mul(4u64);
				let t144 = splat((t143) as u32);
				let t145 = splat(((t143) >> 32) as u32);
				let t146 = add_r(lo(arg1_w), t144);
				let t147 = clt_r(t146, lo(arg1_w));
				let t148 = adc_r(hi(arg1_w), t145, t147);
				let t149 = cat_w(lo(t146), t148);
				let t150: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((((((4u32).wrapping_add(x19)) as u64)).wrapping_mul(4u64)) as u64 as usize));
				let mut t151 = [Z; 8];
				t151 = ldj_u32(|j| (t150[j] as *const u8) as *const u8);
				let t152 = b4_r0l_p(l, lid0, live, arg0, t151);
				let t153 = words8(t107);
				stj_u64(live, t152, |j| ((((x18.as_mut_ptr() as *const u8)).wrapping_add((64u64) as usize)).wrapping_add(((((x19) as u64)).wrapping_mul(8u64)) as usize) as *mut u8).add(t153[j] as usize * 136));
				let t154 = x19;
				x19 = (x19).wrapping_add(1u32);
			}
			let t155 = (x10.as_mut_ptr() as *const u8);
			let t156 = (x18.as_mut_ptr() as *const u8);
			let t157 = b8_ai200ai136lp7_p(l, lid0, live, t155, 0u32, t156, 0u32, x13, &mut x12);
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

/// `k0_item`.
#[inline]
unsafe fn b3_r0lllai200p7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4b: *const u8, x4i: u32, x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 16];
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u64 = (2u64).wrapping_mul(4u64);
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
	let t11 = b4_r0l_p(l, lid0, live, arg0, t10);
	x6 = t11;
	let t12: [uint32x4_t; 8] = lo(x6);
	let t13: [uint32x4_t; 8] = hi(x6);
	let t14 = addrs(t12, t13, live);
	let t15 = b5_r0l_p(l, lid0, live, arg0, x2);
	x7 = t15;
	let t16: [uint32x4_t; 8] = lo(x7);
	let t17: [uint32x4_t; 8] = hi(x7);
	let t18 = addrs(t16, t17, live);
	let t19: u64 = (13u64).wrapping_mul(4u64);
	let t20 = splat((t19) as u32);
	let t21 = splat(((t19) >> 32) as u32);
	let t22 = add_r(lo(x1), t20);
	let t23 = clt_r(t22, lo(x1));
	let t24 = adc_r(hi(x1), t21, t23);
	let t25 = cat_w(lo(t22), t24);
	let t26: [uint32x4_t; 8] = lo(t25);
	let t27: [uint32x4_t; 8] = hi(t25);
	let t28 = addrs(t26, t27, live);
	let mut t29 = [Z; 8];
	t29 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t30 = b4_r0l_p(l, lid0, live, arg0, t29);
	x8 = t30;
	let t31: [uint32x4_t; 8] = lo(x8);
	let t32: [uint32x4_t; 8] = hi(x8);
	let t33 = addrs(t31, t32, live);
	let t34 = b6_l_p(l, lid0, live, x7);
	x9 = t34;
	let t35 = b7_l_p(l, lid0, live, x9);
	let t36 = b10_ll_p(l, lid0, live, x6, x9);
	let t37 = splat(32u32);
	let t38 = mul_r(t37, t36);
	let t39 = add_r(t35, t38);
	let t40 = splat(2u32);
	let t41 = mul_r(t40, x3);
	let t42 = [Z; 8];
	let t43 = add_r(t41, t42);
	let t44 = splat(4u32);
	let t45 = mul_r(t44, t43);
	let t46 = add_r(t39, t45);
	let t47 = add_r(lo(x6), t46);
	let t48 = clt_r(t47, lo(x6));
	let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x6[(r + 8)], Z, t48[r]));
	let t50 = cat_w(lo(t47), t49);
	let t51: [uint32x4_t; 8] = lo(t50);
	let t52: [uint32x4_t; 8] = hi(t50);
	let t53 = addrs(t51, t52, live);
	let mut t54 = [Z; 8];
	t54 = ldj_u32(|j| (t53[j] as *const u8) as *const u8);
	(*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t54, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t55 = b11_r0lll_p(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t56 = words8(live);
	for j in 0..32 { if t56[j] != 0 { core::ptr::copy(((t55.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((((x4i).wrapping_add(j as u32)) as usize).wrapping_mul(200)) as *mut u8, 168); } }
	let t57 = b12_ll_p(l, lid0, live, x7, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t58 = iota(x4i);
	let t59 = words8(t58);
	stj_u64(live, t57, |j| ((x4b).wrapping_add((168u64) as usize) as *mut u8).add(t59[j] as usize * 200));
	let t60: u64 = 384u64;
	let t61 = splat((t60) as u32);
	let t62 = add_r(lo(x6), t61);
	let t63 = clt_r(t62, lo(x6));
	let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x6[(r + 8)], Z, t63[r]));
	let t65 = cat_w(lo(t62), t64);
	let t66: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add((384u64) as u64 as usize));
	let mut t67 = [Z; 8];
	t67 = ldj_u32(|j| (t66[j] as *const u8) as *const u8);
	let t68 = cat_w(lo(t67), [Z; 8]);
	let t69 = words8(t58);
	stj_u64(live, t68, |j| ((x4b).wrapping_add((176u64) as usize) as *mut u8).add(t69[j] as usize * 200));
	let t70: u64 = 388u64;
	let t71 = splat((t70) as u32);
	let t72 = add_r(lo(x6), t71);
	let t73 = clt_r(t72, lo(x6));
	let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x6[(r + 8)], Z, t73[r]));
	let t75 = cat_w(lo(t72), t74);
	let t76: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add((388u64) as u64 as usize));
	let mut t77 = [Z; 8];
	t77 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
	let t78 = cat_w(lo(t77), [Z; 8]);
	let t79 = words8(t58);
	stj_u64(live, t78, |j| ((x4b).wrapping_add((184u64) as usize) as *mut u8).add(t79[j] as usize * 200));
	let t80: u64 = 392u64;
	let t81 = splat((t80) as u32);
	let t82 = add_r(lo(x6), t81);
	let t83 = clt_r(t82, lo(x6));
	let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x6[(r + 8)], Z, t83[r]));
	let t85 = cat_w(lo(t82), t84);
	let t86: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add((392u64) as u64 as usize));
	let mut t87 = [Z; 8];
	t87 = ldj_u32(|j| (t86[j] as *const u8) as *const u8);
	let t88 = cat_w(lo(t87), [Z; 8]);
	let t89 = words8(t58);
	stj_u64(live, t88, |j| ((x4b).wrapping_add((192u64) as usize) as *mut u8).add(t89[j] as usize * 200));
	let t90 = b7_l_p(l, lid0, live, x9);
	let t91 = b10_ll_p(l, lid0, live, x6, x9);
	let t92 = mul_r(t37, t91);
	let t93 = add_r(t90, t92);
	let t94 = mul_r(t40, x3);
	let t95 = splat(1u32);
	let t96 = add_r(t94, t95);
	let t97 = mul_r(t44, t96);
	let t98 = add_r(t93, t97);
	let t99 = add_r(lo(x6), t98);
	let t100 = clt_r(t99, lo(x6));
	let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x6[(r + 8)], Z, t100[r]));
	let t102 = cat_w(lo(t99), t101);
	let t103: [uint32x4_t; 8] = lo(t102);
	let t104: [uint32x4_t; 8] = hi(t102);
	let t105 = addrs(t103, t104, live);
	let mut t106 = [Z; 8];
	t106 = ldj_u32(|j| (t105[j] as *const u8) as *const u8);
	res = t106;
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b4_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b13_r0l_p(l, lid0, live, arg0, x1);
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

/// `k0_docs`.
#[inline(always)]
unsafe fn b5_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1: [uint32x4_t; 8] = hi(x1);
	let t2 = addrs(t0, t1, live);
	let mut t3 = [Z; 16];
	t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = b4_r0l_p(l, lid0, live, arg0, t4);
	res = t5;
	return res;
}

/// `docs_len`.
#[inline(always)]
unsafe fn b6_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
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
	let mut t9 = [Z; 16];
	t9 = ldj_u64(|j| (t8[j] as *const u8) as *const u8);
	let t10: [uint32x4_t; 8] = lo(t9);
	res = t10;
	return res;
}

/// `k0_places`.
#[inline(always)]
unsafe fn b7_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(1u32);
	let t1 = add_r(x0, t0);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, t1);
	let t4 = splat(400u32);
	let t5 = add_r(t4, t3);
	res = t5;
	return res;
}

/// `k0_walk`.
#[inline]
unsafe fn b8_ai200ai136lp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x10 = [[0u8; 24]; 32];
	let mut x21 = [[0u8; 48]; 32];
	let mut x24 = [[0u8; 48]; 32];
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut x9 = [Z; 8];
	let mut x11 = [Z; 8];
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 8];
	let mut x14 = [Z; 16];
	let mut x15 = [Z; 8];
	let mut x16 = [Z; 8];
	let mut x17 = [Z; 8];
	let mut x18 = [Z; 8];
	let mut x19 = [Z; 8];
	let mut x20 = [Z; 8];
	let mut x22: u32 = 0;
	let mut x23 = [Z; 8];
	let mut x25 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4: u64 = ((x0b) as usize as u64);
	let t5 = splat((t4) as u32);
	let t6 = splat(((t4) >> 32) as u32);
	let t7 = add_r(t5, lo(t3));
	let t8 = clt_r(t7, t5);
	let t9 = adc_r(t6, hi(t3), t8);
	let t10 = cat_w(lo(t7), t9);
	let t11 = cat_w(lo(t10), hi(t10));
	x4 = t11;
	let t12: [uint32x4_t; 8] = lo(x4);
	let t13: [uint32x4_t; 8] = hi(x4);
	let t14 = addrs(t12, t13, live);
	let t15 = b14_ll_p(l, lid0, live, x4, x2);
	let t16 = splat(21u32);
	let t17 = cne_r(t15, t16);
	let t18 = and_r(live, t17);
	if any(&t18) {
		let mut t19 = t18;
		loop {
			(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t19, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t20 = splat(4u32);
			res = bsl_r(t19, t20, res);
			live = bic_r(live, t19);
			t19 = and_r(t19, live);
			if any(&t19) {
				let t21 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				t19 = and_r(t19, t21);
			}
			if !(any(&t19)) { break; }
		}
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		x5 = t22;
		let t23 = [Z; 8];
		x6 = t23;
		let t24 = b15_ll_p(l, lid0, live, x4, x2);
		x7 = t24;
		let mut t25 = live;
		loop {
			// Lanes part: each its own rounds.
			let t26 = cne_r(x7, t22);
			t25 = and_r(t25, t26);
			if !(any(&t25)) { break; }
			let t27 = b16_ll_p(l, lid0, t25, x4, x7);
			let t28 = splat(26u32);
			let t29 = ceq_r(t27, t28);
			let t30 = and_r(t25, t29);
			{
				let t31 = ceq_r(x6, t23);
				let mut t32 = [Z; 8];
				let t33 = and_r(t30, t31);
				let t34 = bic_r(t30, t31);
				{
					t32 = bsl_r(t33, x7, t32);
				}
				{
					t32 = bsl_r(t34, x5, t32);
				}
				x5 = bsl_r(t30, t32, x5);
				let t35 = x6;
				x6 = sub_r(x6, t30);
			}
			let t36 = and_r(t25, live);
			let t37 = b17_lll_p(l, lid0, t36, x4, x2, x7);
			x7 = t37;
		}
		let t38 = splat(1u32);
		let t39 = cne_r(x6, t38);
		let t40 = and_r(live, t39);
		if any(&t40) {
			let mut t41 = t40;
			loop {
				(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t41, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t42 = splat(5u32);
				res = bsl_r(t41, t42, res);
				live = bic_r(live, t41);
				t41 = and_r(t41, live);
				if any(&t41) {
					let t43 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					t41 = and_r(t41, t43);
				}
				if !(any(&t41)) { break; }
			}
		}
		if any(&live) {
			let t44 = b18_lls_p(l, lid0, live, x4, x5, 29u32);
			let t45 = cne_r(t44, t22);
			let t46 = and_r(live, t45);
			if any(&t46) {
				let mut t47 = t46;
				loop {
					(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t47, x5, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t48 = splat(6u32);
					res = bsl_r(t47, t48, res);
					live = bic_r(live, t47);
					t47 = and_r(t47, live);
					if any(&t47) {
						let t49 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						t47 = and_r(t47, t49);
					}
					if !(any(&t47)) { break; }
				}
			}
			if any(&live) {
				let t50 = b18_lls_p(l, lid0, live, x4, x2, 28u32);
				let t51 = cne_r(t50, t22);
				let t52 = and_r(live, t51);
				if any(&t52) {
					let mut t53 = t52;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t53, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t54 = splat(7u32);
						res = bsl_r(t53, t54, res);
						live = bic_r(live, t53);
						t53 = and_r(t53, live);
						if any(&t53) {
							let t55 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t53 = and_r(t53, t55);
						}
						if !(any(&t53)) { break; }
					}
				}
				if any(&live) {
					let mut t56 = live;
					loop {
						let t57 = b19_ai200lp8p7_p(l, lid0, t56, x0b, x0i, x5, &mut x8, &mut (*x3));
						x9 = t57;
						let t58 = cne_r(x9, t22);
						let t59 = and_r(t56, t58);
						{
							res = bsl_r(t59, x9, res);
							live = bic_r(live, t59);
						}
						t56 = and_r(t56, live);
						if any(&t56) {
							let t60 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t56 = and_r(t56, t60);
						}
						if !(any(&t56)) { break; }
					}
					if any(&live) {
						loop {
							let t61 = words8(live);
							for j in 0..32 { if t61[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t62 = ix_on(live, t0);
							let t63 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t62, 200);
							let t64 = iota(0u32);
							let t65 = words8(t64);
							stj_u64(live, t63, |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t65[j] as usize * 24));
							let t66 = cat_w(lo(x2), [Z; 8]);
							let t67 = words8(t64);
							stj_u64(live, t66, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t67[j] as usize * 24));
							let t68 = words8(t64);
							stj_u64(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t68[j] as usize * 24));
							b20_ai136sai24_p(l, lid0, live, x1b, x1i, 0u32, (x10.as_mut_ptr() as *const u8), 0u32);
							if !(((0i32) != 0)) { break; }
						}
						let t69 = b18_lls_p(l, lid0, live, x4, x5, 30u32);
						x11 = t69;
						let t70 = cne_r(x11, t22);
						let t71 = and_r(live, t70);
						if any(&t71) {
							let mut t72 = t71;
							loop {
								let t73 = ((-1i32) as i64);
								let t74 = b21_ai200ai136lslp7_p(l, lid0, t72, x0b, x0i, x1b, x1i, x2, t73, x11, &mut (*x3));
								x12 = t74;
								let t75 = cne_r(x12, t22);
								let t76 = and_r(t72, t75);
								{
									res = bsl_r(t76, x12, res);
									live = bic_r(live, t76);
								}
								t72 = and_r(t72, live);
								if any(&t72) {
									let t77 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
									t72 = and_r(t72, t77);
								}
								if !(any(&t72)) { break; }
							}
						}
						if any(&live) {
							let t78 = b18_lls_p(l, lid0, live, x4, x2, 27u32);
							x13 = t78;
							let t79 = ceq_r(x13, t22);
							let t80 = and_r(live, t79);
							{
								res = bsl_r(t80, t22, res);
								live = bic_r(live, t80);
							}
							if any(&live) {
								let t81 = b14_ll_p(l, lid0, live, x4, x13);
								let t82 = splat(23u32);
								let t83 = cne_r(t81, t82);
								let t84 = and_r(live, t83);
								if any(&t84) {
									let mut t85 = t84;
									loop {
										(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t85, x13, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
										let t86 = splat(8u32);
										res = bsl_r(t85, t86, res);
										live = bic_r(live, t85);
										t85 = and_r(t85, live);
										if any(&t85) {
											let t87 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
											t85 = and_r(t85, t87);
										}
										if !(any(&t85)) { break; }
									}
								}
								if any(&live) {
									let t88 = splat64(((0i64) as u64));
									x14 = t88;
									let t89 = b15_ll_p(l, lid0, live, x4, x13);
									x15 = t89;
									let mut t90 = live;
									loop {
										// Lanes part: each its own rounds.
										let t91 = cne_r(x15, t22);
										t90 = and_r(t90, t91);
										if !(any(&t90)) { break; }
										let mut t92 = [Z; 8];
										let t93 = b22_ll_p(l, lid0, t90, x4, x15);
										let t94 = mvn_r(t93);
										let t95 = and_r(t90, t94);
										if any(&t95) {
											t92 = orr_r(t92, t95);
										}
										let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t90[r], live[r]), t92[r]));
										if any(&t96) {
											let t97 = b14_ll_p(l, lid0, t96, x4, x15);
											x16 = t97;
											let t98 = splat(25u32);
											let t99 = ceq_r(x16, t98);
											let t100 = and_r(t96, t99);
											if any(&t100) {
												let mut t101 = t100;
												loop {
													let t102 = ix_on(t101, t0);
													let t103 = ld_u64((x0b).wrapping_add((176u64) as usize) as *const u8, t102, 200);
													let t104 = b23_ai200ai136llllp7_p(l, lid0, t101, x0b, x0i, x1b, x1i, x2, x14, t103, x15, &mut (*x3));
													x17 = t104;
													let t105 = cne_r(x17, t22);
													let t106 = and_r(t101, t105);
													{
														res = bsl_r(t106, x17, res);
														live = bic_r(live, t106);
													}
													t101 = and_r(t101, live);
													if any(&t101) {
														let t107 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
														t101 = and_r(t101, t107);
													}
													if !(any(&t101)) { break; }
												}
											}
											let t108 = bic_r(t96, t99);
											if any(&t108) {
												let t109 = splat(26u32);
												let t110 = ceq_r(x16, t109);
												let t111 = and_r(t108, t110);
												if any(&t111) {
													let t112 = b18_lls_p(l, lid0, t111, x4, x15, 33u32);
													x18 = t112;
													let t113 = ceq_r(x18, t22);
													let t114 = and_r(t111, t113);
													if any(&t114) {
														let mut t115 = t114;
														loop {
															(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t115, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t116 = splat(9u32);
															res = bsl_r(t115, t116, res);
															live = bic_r(live, t115);
															t115 = and_r(t115, live);
															if any(&t115) {
																let t117 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																t115 = and_r(t115, t117);
															}
															if !(any(&t115)) { break; }
														}
													}
													let t118: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t111[r], live[r]), t92[r]));
													if any(&t118) {
														let t119 = b14_ll_p(l, lid0, t118, x4, x18);
														let t120 = cne_r(t119, t98);
														let t121 = and_r(t118, t120);
														if any(&t121) {
															let mut t122 = t121;
															loop {
																(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t122, x18, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t123 = splat(10u32);
																res = bsl_r(t122, t123, res);
																live = bic_r(live, t122);
																t122 = and_r(t122, live);
																if any(&t122) {
																	let t124 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t122 = and_r(t122, t124);
																}
																if !(any(&t122)) { break; }
															}
														}
														let t125: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t118[r], live[r]), t92[r]));
														if any(&t125) {
															let mut t126 = t125;
															loop {
																let t127 = ix_on(t126, t0);
																let t128 = ld_u64((x0b).wrapping_add((184u64) as usize) as *const u8, t127, 200);
																let t129 = b23_ai200ai136llllp7_p(l, lid0, t126, x0b, x0i, x1b, x1i, x2, x14, t128, x18, &mut (*x3));
																x19 = t129;
																let t130 = cne_r(x19, t22);
																let t131 = and_r(t126, t130);
																{
																	res = bsl_r(t131, x19, res);
																	live = bic_r(live, t131);
																}
																t126 = and_r(t126, live);
																if any(&t126) {
																	let t132 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t126 = and_r(t126, t132);
																}
																if !(any(&t126)) { break; }
															}
														}
													}
												}
												let t133 = bic_r(t108, t110);
												if any(&t133) {
													let t134 = splat(27u32);
													let t135 = ceq_r(x16, t134);
													let t136 = and_r(t133, t135);
													if any(&t136) {
														let t137 = b18_lls_p(l, lid0, t136, x4, x15, 35u32);
														x20 = t137;
														let t138 = ceq_r(x20, t22);
														let t139 = and_r(t136, t138);
														if any(&t139) {
															let mut t140 = t139;
															loop {
																(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t140, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t141 = splat(11u32);
																res = bsl_r(t140, t141, res);
																live = bic_r(live, t140);
																t140 = and_r(t140, live);
																if any(&t140) {
																	let t142 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t140 = and_r(t140, t142);
																}
																if !(any(&t140)) { break; }
															}
														}
														let t143: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t136[r], live[r]), t92[r]));
														if any(&t143) {
															loop {
																let t144 = words8(t143);
																for j in 0..32 { if t144[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t145 = ix_on(t143, t0);
																let t146 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t145, 200);
																let t147 = iota(0u32);
																let t148 = words8(t147);
																stj_u64(t143, t146, |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t148[j] as usize * 48));
																let t149 = cat_w(lo(x2), [Z; 8]);
																let t150 = words8(t147);
																stj_u64(t143, t149, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t150[j] as usize * 48));
																let t151 = words8(t147);
																stj_u64(t143, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t151[j] as usize * 48));
																let t152 = splat64(((((-1i32) as i64)) as u64));
																let t153 = words8(t147);
																stj_u64(t143, t152, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t153[j] as usize * 48));
																let t154 = ix_on(t143, t0);
																let t155 = ld_u64((x0b).wrapping_add((192u64) as usize) as *const u8, t154, 200);
																let t156 = words8(t147);
																stj_u64(t143, t155, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t156[j] as usize * 48));
																let t157 = b24_ai200l_p(l, lid0, t143, x0b, x0i, x20);
																let t158 = words8(t147);
																stj_u64(t143, t157, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t158[j] as usize * 48));
																b20_ai136sai48_p(l, lid0, t143, x1b, x1i, 1u32, (x21.as_mut_ptr() as *const u8), 0u32);
																if !(((0i32) != 0)) { break; }
															}
															x22 = 0u32;
															let mut t159 = t143;
															loop {
																// Lanes part: each its own rounds.
																let t160 = splat(if ((x22) < (2u32)) { u32::MAX } else { 0 });
																t159 = and_r(t159, t160);
																if !(any(&t159)) { break; }
																let t161: u32;
																if ((x22) == (0u32)) {
																	t161 = 34u32;
																} else {
																	t161 = 36u32;
																}
																let t162 = b18_lls_p(l, lid0, t159, x4, x15, t161);
																x23 = t162;
																let t163 = ceq_r(x23, t22);
																let t164 = and_r(t159, t163);
																if any(&t164) {
																	let mut t165 = t164;
																	loop {
																		(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t165, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																		let t166 = splat(12u32);
																		res = bsl_r(t165, t166, res);
																		live = bic_r(live, t165);
																		t165 = and_r(t165, live);
																		if any(&t165) {
																			let t167 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																			t165 = and_r(t165, t167);
																		}
																		if !(any(&t165)) { break; }
																	}
																}
																let t168 = and_r(t159, live);
																if any(&t168) {
																	loop {
																		let t169 = words8(t168);
																		for j in 0..32 { if t169[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t170 = ix_on(t168, t0);
																		let t171 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t170, 200);
																		let t172 = iota(0u32);
																		let t173 = words8(t172);
																		stj_u64(t168, t171, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t173[j] as usize * 48));
																		let t174 = cat_w(lo(x2), [Z; 8]);
																		let t175 = words8(t172);
																		stj_u64(t168, t174, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t175[j] as usize * 48));
																		let t176 = words8(t172);
																		stj_u64(t168, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t176[j] as usize * 48));
																		let t177 = splat64(((((-1i32) as i64)) as u64));
																		let t178 = words8(t172);
																		stj_u64(t168, t177, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t178[j] as usize * 48));
																		let t179 = splat64(((((x22) as i64)) as u64));
																		let t180 = words8(t172);
																		stj_u64(t168, t179, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t180[j] as usize * 48));
																		let t181 = cat_w(lo(x23), [Z; 8]);
																		let t182 = words8(t172);
																		stj_u64(t168, t181, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t182[j] as usize * 48));
																		b20_ai136sai48_p(l, lid0, t168, x1b, x1i, 2u32, (x24.as_mut_ptr() as *const u8), 0u32);
																		if !(((0i32) != 0)) { break; }
																	}
																	let mut t183 = t168;
																	loop {
																		let t184 = b25_ai200ai136lp7_p(l, lid0, t183, x0b, x0i, x1b, x1i, x23, &mut (*x3));
																		x25 = t184;
																		let t185 = cne_r(x25, t22);
																		let t186 = and_r(t183, t185);
																		{
																			res = bsl_r(t186, x25, res);
																			live = bic_r(live, t186);
																		}
																		t183 = and_r(t183, live);
																		if any(&t183) {
																			let t187 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																			t183 = and_r(t183, t187);
																		}
																		if !(any(&t183)) { break; }
																	}
																}
																let t188 = and_r(t159, live);
																let t189 = x22;
																x22 = (x22).wrapping_add(1u32);
																t159 = and_r(t159, live);
															}
														}
													}
													let t190 = bic_r(t133, t135);
													if any(&t190) {
														let mut t191 = t190;
														loop {
															(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t191, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t192 = splat(13u32);
															res = bsl_r(t191, t192, res);
															live = bic_r(live, t191);
															t191 = and_r(t191, live);
															if any(&t191) {
																let t193 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																t191 = and_r(t191, t193);
															}
															if !(any(&t191)) { break; }
														}
													}
												}
											}
											let t194: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t96[r], live[r]), t92[r]));
											if any(&t194) {
												let t195: u64 = ((1i64) as u64);
												let t196 = splat((t195) as u32);
												let t197 = splat(((t195) >> 32) as u32);
												let t198 = add_r(lo(x14), t196);
												let t199 = clt_r(t198, lo(x14));
												let t200 = adc_r(hi(x14), t197, t199);
												let t201 = cat_w(lo(t198), t200);
												let t202 = x14;
												x14 = bsl_w(t194, t201, x14);
											}
										}
										let t203 = and_r(t90, live);
										let t204 = b17_lll_p(l, lid0, t203, x4, x13, x15);
										x15 = bsl_r(t203, t204, x15);
										t90 = and_r(t90, live);
									}
									if any(&live) {
										res = bsl_r(live, t22, res);
										live = bic_r(live, live);
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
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

/// `k0_total`.
#[inline(always)]
unsafe fn b10_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = mul_r(t0, x1);
	let t2 = splat(400u32);
	let t3 = add_r(t2, t1);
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

/// `k0_doc`.
#[inline(always)]
unsafe fn b11_r0lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) -> [[u8; 168]; 32] {
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x3);
	let t2 = splat(1u32);
	let t3 = add_r(t1, t2);
	let t4 = mul_r(t0, t3);
	let t5 = splat(352u32);
	let t6 = add_r(t5, t4);
	let t7 = add_r(lo(x1), t6);
	let t8 = clt_r(t7, lo(x1));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x1[(r + 8)], Z, t8[r]));
	let t10 = cat_w(lo(t7), t9);
	let t11: [uint32x4_t; 8] = lo(t10);
	let t12: [uint32x4_t; 8] = hi(t10);
	let t13 = addrs(t11, t12, live);
	let mut t14 = [Z; 16];
	t14 = ldj_u64(|j| (t13[j] as *const u8) as *const u8);
	let t15: [uint32x4_t; 8] = lo(t14);
	let t16 = b4_r0l_p(l, lid0, live, arg0, t15);
	let t17 = mul_r(t0, x3);
	let t18 = splat(4u32);
	let t19 = add_r(t17, t18);
	let t20 = mul_r(t0, t19);
	let t21 = add_r(t5, t20);
	let t22 = add_r(lo(x1), t21);
	let t23 = clt_r(t22, lo(x1));
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x1[(r + 8)], Z, t23[r]));
	let t25 = cat_w(lo(t22), t24);
	let t26: [uint32x4_t; 8] = lo(t25);
	let t27: [uint32x4_t; 8] = hi(t25);
	let t28 = addrs(t26, t27, live);
	let mut t29 = [Z; 16];
	t29 = ldj_u64(|j| (t28[j] as *const u8) as *const u8);
	let t30 = mul_r(t0, x3);
	let t31 = splat(2u32);
	let t32 = add_r(t30, t31);
	let t33 = mul_r(t0, t32);
	let t34 = add_r(t5, t33);
	let t35 = add_r(lo(x1), t34);
	let t36 = clt_r(t35, lo(x1));
	let t37: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x1[(r + 8)], Z, t36[r]));
	let t38 = cat_w(lo(t35), t37);
	let t39: [uint32x4_t; 8] = lo(t38);
	let t40: [uint32x4_t; 8] = hi(t38);
	let t41 = addrs(t39, t40, live);
	let mut t42 = [Z; 16];
	t42 = ldj_u64(|j| (t41[j] as *const u8) as *const u8);
	let t43: [uint32x4_t; 8] = lo(t42);
	let t44 = b4_r0l_p(l, lid0, live, arg0, t43);
	let t45 = mul_r(t0, x3);
	let t46 = splat(6u32);
	let t47 = add_r(t45, t46);
	let t48 = mul_r(t0, t47);
	let t49 = add_r(t5, t48);
	let t50 = add_r(lo(x1), t49);
	let t51 = clt_r(t50, lo(x1));
	let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x1[(r + 8)], Z, t51[r]));
	let t53 = cat_w(lo(t50), t52);
	let t54: [uint32x4_t; 8] = lo(t53);
	let t55: [uint32x4_t; 8] = hi(t53);
	let t56 = addrs(t54, t55, live);
	let mut t57 = [Z; 16];
	t57 = ldj_u64(|j| (t56[j] as *const u8) as *const u8);
	let t58 = mul_r(t0, x3);
	let t59 = splat(3u32);
	let t60 = add_r(t58, t59);
	let t61 = mul_r(t0, t60);
	let t62 = add_r(t5, t61);
	let t63 = add_r(lo(x1), t62);
	let t64 = clt_r(t63, lo(x1));
	let t65: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x1[(r + 8)], Z, t64[r]));
	let t66 = cat_w(lo(t63), t65);
	let t67: [uint32x4_t; 8] = lo(t66);
	let t68: [uint32x4_t; 8] = hi(t66);
	let t69 = addrs(t67, t68, live);
	let mut t70 = [Z; 16];
	t70 = ldj_u64(|j| (t69[j] as *const u8) as *const u8);
	let t71: [uint32x4_t; 8] = lo(t70);
	let t72 = b4_r0l_p(l, lid0, live, arg0, t71);
	let t73 = b26_llllll_p(l, lid0, live, t16, t29, t44, t57, t72, x2);
	for j in 0..32 { { res[j] = (((t73.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `docs_module`.
#[inline(always)]
unsafe fn b12_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x1);
	let t2 = [Z; 8];
	let t3 = add_r(t1, t2);
	let t4 = mul_r(t0, t3);
	let t5 = splat(352u32);
	let t6 = add_r(t5, t4);
	let t7 = add_r(lo(x0), t6);
	let t8 = clt_r(t7, lo(x0));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t8[r]));
	let t10 = cat_w(lo(t7), t9);
	let t11: [uint32x4_t; 8] = lo(t10);
	let t12: [uint32x4_t; 8] = hi(t10);
	let t13 = addrs(t11, t12, live);
	let mut t14 = [Z; 16];
	t14 = ldj_u64(|j| (t13[j] as *const u8) as *const u8);
	res = t14;
	return res;
}

/// `desc_row`.
#[inline(always)]
unsafe fn b13_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
unsafe fn b14_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b27_ll_p(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	let t2 = and_r(t0, t1);
	res = t2;
	return res;
}

/// `rr_kind`.
#[inline(always)]
unsafe fn b14_ai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b27_ai200l_p(l, lid0, live, x0b, x0i, x1);
	let t1 = splat(65535u32);
	let t2 = and_r(t0, t1);
	res = t2;
	return res;
}

/// `rr_first`.
#[inline(always)]
unsafe fn b15_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let mut t9 = [Z; 16];
	t9 = ldj_u64(|j| (t8[j] as *const u8) as *const u8);
	let t10: u64 = 32u64;
	let t11 = splat((t10) as u32);
	let t12 = add_r(lo(x0), t11);
	let t13 = clt_r(t12, lo(x0));
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t13[r]));
	let t15 = cat_w(lo(t12), t14);
	let t16 = b28_lll_p(l, lid0, live, t9, t15, x1);
	res = t16;
	return res;
}

/// `rr_first`.
#[inline(always)]
unsafe fn b15_ai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 200);
	let t3 = b28_lai200l_p(l, lid0, live, t2, (x0b).wrapping_add((32u64) as usize), x0i, x1);
	res = t3;
	return res;
}

/// `rr_field`.
#[inline(always)]
unsafe fn b16_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b27_ll_p(l, lid0, live, x0, x1);
	let t1 = splat(!(2147483648u32));
	let t2 = and_r(t0, t1);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32(((16u32) & 31) as i32))));
	res = t3;
	return res;
}

/// `rr_field`.
#[inline(always)]
unsafe fn b16_ai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b27_ai200l_p(l, lid0, live, x0b, x0i, x1);
	let t1 = splat(!(2147483648u32));
	let t2 = and_r(t0, t1);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32(((16u32) & 31) as i32))));
	res = t3;
	return res;
}

/// `rr_next`.
#[inline(always)]
unsafe fn b17_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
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
	let mut t9 = [Z; 16];
	t9 = ldj_u64(|j| (t8[j] as *const u8) as *const u8);
	let t10: u64 = 32u64;
	let t11 = splat((t10) as u32);
	let t12 = add_r(lo(x0), t11);
	let t13 = clt_r(t12, lo(x0));
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t13[r]));
	let t15 = cat_w(lo(t12), t14);
	let t16 = b29_lll_p(l, lid0, live, t9, t15, x2);
	x3 = t16;
	let t17: u64 = 8u64;
	let t18 = splat((t17) as u32);
	let t19 = add_r(lo(x0), t18);
	let t20 = clt_r(t19, lo(x0));
	let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t20[r]));
	let t22 = cat_w(lo(t19), t21);
	let t23: [uint32x4_t; 8] = lo(t22);
	let t24: [uint32x4_t; 8] = hi(t22);
	let t25 = addrs(t23, t24, live);
	let mut t26 = [Z; 16];
	t26 = ldj_u64(|j| (t25[j] as *const u8) as *const u8);
	let t27: u64 = 32u64;
	let t28 = splat((t27) as u32);
	let t29 = add_r(lo(x0), t28);
	let t30 = clt_r(t29, lo(x0));
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t30[r]));
	let t32 = cat_w(lo(t29), t31);
	let t33 = b29_lll_p(l, lid0, live, t26, t32, x1);
	let t34 = clt_r(x3, t33);
	let mut t35 = [Z; 8];
	let t36 = and_r(live, t34);
	let t37 = bic_r(live, t34);
	{
		t35 = bsl_r(t36, x3, t35);
	}
	{
		let t38 = splat(4294967295u32);
		t35 = bsl_r(t37, t38, t35);
	}
	res = t35;
	return res;
}

/// `rr_next`.
#[inline(always)]
unsafe fn b17_ai200ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 200);
	let t3 = b29_lai200l_p(l, lid0, live, t2, (x0b).wrapping_add((32u64) as usize), x0i, x2);
	x3 = t3;
	let t4 = ix_on(live, t0);
	let t5 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t4, 200);
	let t6 = b29_lai200l_p(l, lid0, live, t5, (x0b).wrapping_add((32u64) as usize), x0i, x1);
	let t7 = clt_r(x3, t6);
	let mut t8 = [Z; 8];
	let t9 = and_r(live, t7);
	let t10 = bic_r(live, t7);
	{
		t8 = bsl_r(t9, x3, t8);
	}
	{
		let t11 = splat(4294967295u32);
		t8 = bsl_r(t10, t11, t8);
	}
	res = t8;
	return res;
}

/// `rr_child`.
#[inline]
unsafe fn b18_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b15_ll_p(l, lid0, live, x0, x1);
	x3 = t0;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x3, t2);
		t1 = and_r(t1, t3);
		if !(any(&t1)) { break; }
		let t4 = b16_ll_p(l, lid0, t1, x0, x3);
		let t5 = splat(x2);
		let t6 = ceq_r(t4, t5);
		let t7 = and_r(t1, t6);
		{
			res = bsl_r(t7, x3, res);
			live = bic_r(live, t7);
		}
		let t8 = and_r(t1, live);
		let t9 = b17_lll_p(l, lid0, t8, x0, x1, x3);
		x3 = t9;
		t1 = and_r(t1, live);
	}
	if any(&live) {
		let t10 = splat(4294967295u32);
		res = bsl_r(live, t10, res);
		live = bic_r(live, live);
	}
	res
}

/// `rr_child`.
#[inline]
unsafe fn b18_ai200ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b15_ai200l_p(l, lid0, live, x0b, x0i, x1);
	x3 = t0;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x3, t2);
		t1 = and_r(t1, t3);
		if !(any(&t1)) { break; }
		let t4 = b16_ai200l_p(l, lid0, t1, x0b, x0i, x3);
		let t5 = splat(x2);
		let t6 = ceq_r(t4, t5);
		let t7 = and_r(t1, t6);
		{
			res = bsl_r(t7, x3, res);
			live = bic_r(live, t7);
		}
		let t8 = and_r(t1, live);
		let t9 = b17_ai200ll_p(l, lid0, t8, x0b, x0i, x1, x3);
		x3 = t9;
		t1 = and_r(t1, live);
	}
	if any(&live) {
		let t10 = splat(4294967295u32);
		res = bsl_r(live, t10, res);
		live = bic_r(live, live);
	}
	res
}

/// `k0_relation`.
#[inline(always)]
unsafe fn b19_ai200lp8p7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b18_ai200ls_p(l, lid0, live, x0b, x0i, x1, 7u32);
	x4 = t0;
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x4, t1);
	let t3 = and_r(live, t2);
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t4, x1, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t5 = splat(3u32);
			res = bsl_r(t4, t5, res);
			live = bic_r(live, t4);
			t4 = and_r(t4, live);
			if any(&t4) {
				let t6 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				t4 = and_r(t4, t6);
			}
			if !(any(&t4)) { break; }
		}
	}
	if any(&live) {
		let t7 = b24_ai200l_p(l, lid0, live, x0b, x0i, x4);
		(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t7, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0]);
		res = bsl_r(live, t1, res);
		live = bic_r(live, live);
	}
	res
}

/// `k0_put`.
#[inline(always)]
unsafe fn b20_ai136sai16_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2b: *const u8, x2i: u32) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8((x0b).wrapping_add((128u64) as usize) as *const u8, t1, 136);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t3, 136);
	let t5 = splat(4294967295u32);
	let t6 = cne_r(t4, t5);
	let t7 = tst_r(t2, t2);
	let t8 = and_r(t7, t6);
	let t9 = and_r(live, t8);
	if any(&t9) {
		x3 = 0u32;
		let mut t10 = t9;
		loop {
			// Lanes part: each its own rounds.
			let t11 = b30_s_p(l, lid0, t10, x1);
			let t12 = splat(x3);
			let t13 = clt_r(t12, t11);
			t10 = and_r(t10, t13);
			if !(any(&t10)) { break; }
			let t14 = ix_on(t10, t0);
			let t15 = ld_u64(((x0b).wrapping_add((64u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t14, 136);
			let t16 = ix_on(t10, t0);
			let t17 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t16, 136);
			let t18 = iota(x2i);
			let t19 = ix_on(t10, t18);
			let t20 = ld_u64((x2b).wrapping_add(((((x3) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t19, 16);
			b31_llsl_p(l, lid0, t10, t15, t17, x3, t20);
			let t21 = and_r(t10, live);
			let t22 = x3;
			x3 = (x3).wrapping_add(1u32);
		}
		let t23 = ix_on(t9, t0);
		let t24 = ld_u64(((x0b).wrapping_add((64u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t23, 136);
		let t25 = ix_on(t9, t0);
		let t26 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t25, 136);
		let t27 = ix_on(t9, t0);
		let t28 = ld_u32((x0b).wrapping_add((132u64) as usize) as *const u8, t27, 136);
		b32_lll_p(l, lid0, t9, t24, t26, t28);
		let t29 = ix_on(t9, t0);
		let t30 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t29, 136);
		let t31 = t30;
		let t32 = splat(1u32);
		let t33 = add_r(t30, t32);
		let t34 = words8(t0);
		stj_u32(t9, t33, |j| (((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t34[j] as usize * 136));
	}
	let t35 = ix_on(live, t0);
	let t36 = ld_u32((x0b).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t35, 136);
	let t37 = t36;
	let t38 = splat(1u32);
	let t39 = add_r(t36, t38);
	let t40 = words8(t0);
	stj_u32(live, t39, |j| ((x0b).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t40[j] as usize * 136));
}

/// `k0_put`.
#[inline(always)]
unsafe fn b20_ai136sai24_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2b: *const u8, x2i: u32) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8((x0b).wrapping_add((128u64) as usize) as *const u8, t1, 136);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t3, 136);
	let t5 = splat(4294967295u32);
	let t6 = cne_r(t4, t5);
	let t7 = tst_r(t2, t2);
	let t8 = and_r(t7, t6);
	let t9 = and_r(live, t8);
	if any(&t9) {
		x3 = 0u32;
		let mut t10 = t9;
		loop {
			// Lanes part: each its own rounds.
			let t11 = b30_s_p(l, lid0, t10, x1);
			let t12 = splat(x3);
			let t13 = clt_r(t12, t11);
			t10 = and_r(t10, t13);
			if !(any(&t10)) { break; }
			let t14 = ix_on(t10, t0);
			let t15 = ld_u64(((x0b).wrapping_add((64u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t14, 136);
			let t16 = ix_on(t10, t0);
			let t17 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t16, 136);
			let t18 = iota(x2i);
			let t19 = ix_on(t10, t18);
			let t20 = ld_u64((x2b).wrapping_add(((((x3) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t19, 24);
			b31_llsl_p(l, lid0, t10, t15, t17, x3, t20);
			let t21 = and_r(t10, live);
			let t22 = x3;
			x3 = (x3).wrapping_add(1u32);
		}
		let t23 = ix_on(t9, t0);
		let t24 = ld_u64(((x0b).wrapping_add((64u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t23, 136);
		let t25 = ix_on(t9, t0);
		let t26 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t25, 136);
		let t27 = ix_on(t9, t0);
		let t28 = ld_u32((x0b).wrapping_add((132u64) as usize) as *const u8, t27, 136);
		b32_lll_p(l, lid0, t9, t24, t26, t28);
		let t29 = ix_on(t9, t0);
		let t30 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t29, 136);
		let t31 = t30;
		let t32 = splat(1u32);
		let t33 = add_r(t30, t32);
		let t34 = words8(t0);
		stj_u32(t9, t33, |j| (((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t34[j] as usize * 136));
	}
	let t35 = ix_on(live, t0);
	let t36 = ld_u32((x0b).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t35, 136);
	let t37 = t36;
	let t38 = splat(1u32);
	let t39 = add_r(t36, t38);
	let t40 = words8(t0);
	stj_u32(live, t39, |j| ((x0b).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t40[j] as usize * 136));
}

/// `k0_put`.
#[inline(always)]
unsafe fn b20_ai136sai48_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2b: *const u8, x2i: u32) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8((x0b).wrapping_add((128u64) as usize) as *const u8, t1, 136);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t3, 136);
	let t5 = splat(4294967295u32);
	let t6 = cne_r(t4, t5);
	let t7 = tst_r(t2, t2);
	let t8 = and_r(t7, t6);
	let t9 = and_r(live, t8);
	if any(&t9) {
		x3 = 0u32;
		let mut t10 = t9;
		loop {
			// Lanes part: each its own rounds.
			let t11 = b30_s_p(l, lid0, t10, x1);
			let t12 = splat(x3);
			let t13 = clt_r(t12, t11);
			t10 = and_r(t10, t13);
			if !(any(&t10)) { break; }
			let t14 = ix_on(t10, t0);
			let t15 = ld_u64(((x0b).wrapping_add((64u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t14, 136);
			let t16 = ix_on(t10, t0);
			let t17 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t16, 136);
			let t18 = iota(x2i);
			let t19 = ix_on(t10, t18);
			let t20 = ld_u64((x2b).wrapping_add(((((x3) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t19, 48);
			b31_llsl_p(l, lid0, t10, t15, t17, x3, t20);
			let t21 = and_r(t10, live);
			let t22 = x3;
			x3 = (x3).wrapping_add(1u32);
		}
		let t23 = ix_on(t9, t0);
		let t24 = ld_u64(((x0b).wrapping_add((64u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t23, 136);
		let t25 = ix_on(t9, t0);
		let t26 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t25, 136);
		let t27 = ix_on(t9, t0);
		let t28 = ld_u32((x0b).wrapping_add((132u64) as usize) as *const u8, t27, 136);
		b32_lll_p(l, lid0, t9, t24, t26, t28);
		let t29 = ix_on(t9, t0);
		let t30 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t29, 136);
		let t31 = t30;
		let t32 = splat(1u32);
		let t33 = add_r(t30, t32);
		let t34 = words8(t0);
		stj_u32(t9, t33, |j| (((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t34[j] as usize * 136));
	}
	let t35 = ix_on(live, t0);
	let t36 = ld_u32((x0b).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t35, 136);
	let t37 = t36;
	let t38 = splat(1u32);
	let t39 = add_r(t36, t38);
	let t40 = words8(t0);
	stj_u32(live, t39, |j| ((x0b).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t40[j] as usize * 136));
}

/// `k0_args`.
#[inline]
unsafe fn b21_ai200ai136lslp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: i64, x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x8 = [[0u8; 48]; 32];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((0i64) as u64));
	x6 = t0;
	let t1 = b15_ai200l_p(l, lid0, live, x0b, x0i, x4);
	x7 = t1;
	let mut t2 = live;
	loop {
		// Lanes part: each its own rounds.
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x7, t3);
		t2 = and_r(t2, t4);
		if !(any(&t2)) { break; }
		let mut t5 = [Z; 8];
		let t6 = b22_ai200l_p(l, lid0, t2, x0b, x0i, x7);
		let t7 = mvn_r(t6);
		let t8 = and_r(t2, t7);
		if any(&t8) {
			t5 = orr_r(t5, t8);
		}
		let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t5[r]));
		if any(&t9) {
			loop {
				let t10 = words8(t9);
				for j in 0..32 { if t10[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
				let t11 = iota(x0i);
				let t12 = ix_on(t9, t11);
				let t13 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t12, 200);
				let t14 = iota(0u32);
				let t15 = words8(t14);
				stj_u64(t9, t13, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t15[j] as usize * 48));
				let t16 = cat_w(lo(x2), [Z; 8]);
				let t17 = words8(t14);
				stj_u64(t9, t16, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t17[j] as usize * 48));
				let t18 = splat64(((x3) as u64));
				let t19 = words8(t14);
				stj_u64(t9, t18, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t19[j] as usize * 48));
				let t20 = splat64(((((-1i32) as i64)) as u64));
				let t21 = words8(t14);
				stj_u64(t9, t20, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t21[j] as usize * 48));
				let t22: u64 = ((1i64) as u64);
				let t23 = splat((t22) as u32);
				let t24 = splat(((t22) >> 32) as u32);
				let t25 = add_r(lo(x6), t23);
				let t26 = clt_r(t25, lo(x6));
				let t27 = adc_r(hi(x6), t24, t26);
				let t28 = cat_w(lo(t25), t27);
				let t29 = x6;
				x6 = bsl_w(t9, t28, x6);
				let t30 = words8(t14);
				stj_u64(t9, t29, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t30[j] as usize * 48));
				let t31 = cat_w(lo(x7), [Z; 8]);
				let t32 = words8(t14);
				stj_u64(t9, t31, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t32[j] as usize * 48));
				b20_ai136sai48_p(l, lid0, t9, x1b, x1i, 2u32, (x8.as_mut_ptr() as *const u8), 0u32);
				if !(((0i32) != 0)) { break; }
			}
			let mut t33 = t9;
			loop {
				let t34 = b25_ai200ai136lp7_p(l, lid0, t33, x0b, x0i, x1b, x1i, x7, &mut (*x5));
				x9 = t34;
				let t35 = cne_r(x9, t3);
				let t36 = and_r(t33, t35);
				{
					res = bsl_r(t36, x9, res);
					live = bic_r(live, t36);
				}
				t33 = and_r(t33, live);
				if any(&t33) {
					let t37 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					t33 = and_r(t33, t37);
				}
				if !(any(&t33)) { break; }
			}
		}
		let t38 = and_r(t2, live);
		let t39 = b17_ai200ll_p(l, lid0, t38, x0b, x0i, x4, x7);
		x7 = bsl_r(t38, t39, x7);
		t2 = and_r(t2, live);
	}
	if any(&live) {
		let t40 = splat(4294967295u32);
		res = bsl_r(live, t40, res);
		live = bic_r(live, live);
	}
	res
}

/// `rr_counted`.
#[inline(always)]
unsafe fn b22_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b33_ll_p(l, lid0, live, x0, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = b14_ll_p(l, lid0, t2, x0, x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `rr_counted`.
#[inline(always)]
unsafe fn b22_ai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b33_ai200l_p(l, lid0, live, x0b, x0i, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = b14_ai200l_p(l, lid0, t2, x0b, x0i, x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `k0_atom`.
#[inline(always)]
unsafe fn b23_ai200ai136llllp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [[0u8; 48]; 32];
	let mut x7 = [Z; 16];
	let mut x8 = [Z; 8];
	let mut x10 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = b19_ai200lp8p7_p(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
		x8 = t1;
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x8, t2);
		let t4 = and_r(t0, t3);
		{
			res = bsl_r(t4, x8, res);
			live = bic_r(live, t4);
		}
		t0 = and_r(t0, live);
		if any(&t0) {
			let t5 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			t0 = and_r(t0, t5);
		}
		if !(any(&t0)) { break; }
	}
	if any(&live) {
		loop {
			let t6 = words8(live);
			for j in 0..32 { if t6[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
			let t7 = iota(x0i);
			let t8 = ix_on(live, t7);
			let t9 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t8, 200);
			let t10 = iota(0u32);
			let t11 = words8(t10);
			stj_u64(live, t9, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t11[j] as usize * 48));
			let t12 = cat_w(lo(x2), [Z; 8]);
			let t13 = words8(t10);
			stj_u64(live, t12, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t13[j] as usize * 48));
			let t14 = words8(t10);
			stj_u64(live, x3, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t14[j] as usize * 48));
			let t15 = splat64(((((-1i32) as i64)) as u64));
			let t16 = words8(t10);
			stj_u64(live, t15, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t16[j] as usize * 48));
			let t17 = words8(t10);
			stj_u64(live, x4, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t17[j] as usize * 48));
			let t18 = words8(t10);
			stj_u64(live, x7, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t18[j] as usize * 48));
			b20_ai136sai48_p(l, lid0, live, x1b, x1i, 1u32, (x9.as_mut_ptr() as *const u8), 0u32);
			if !(((0i32) != 0)) { break; }
		}
		let t19 = b18_ai200ls_p(l, lid0, live, x0b, x0i, x5, 30u32);
		x10 = t19;
		let t20 = splat(4294967295u32);
		let t21 = ceq_r(x10, t20);
		let mut t22 = [Z; 8];
		let t23 = and_r(live, t21);
		let t24 = bic_r(live, t21);
		{
			t22 = bsl_r(t23, t20, t22);
		}
		if any(&t24) {
			let t25 = b34_ai200ai136lllp7_p(l, lid0, t24, x0b, x0i, x1b, x1i, x2, x3, x10, &mut (*x6));
			t22 = bsl_r(t24, t25, t22);
		}
		res = bsl_r(live, t22, res);
		live = bic_r(live, live);
	}
	res
}

/// `k0_text`.
#[inline(always)]
unsafe fn b24_ai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b35_ai200l_p(l, lid0, live, x0b, x0i, x1);
	let t1 = cat_w(lo(t0), [Z; 8]);
	res = t1;
	return res;
}

/// `k0_term`.
#[inline]
unsafe fn b25_ai200ai136lp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6 = [[0u8; 24]; 32];
	let mut x7 = [[0u8; 24]; 32];
	let mut x8 = [[0u8; 24]; 32];
	let mut x9 = [[0u8; 16]; 32];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b14_ai200l_p(l, lid0, live, x0b, x0i, x2);
	x4 = t0;
	let t1 = splat(42u32);
	let t2 = ceq_r(x4, t1);
	let t3 = and_r(live, t2);
	if any(&t3) {
		loop {
			let t4 = words8(t3);
			for j in 0..32 { if t4[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
			let t5 = iota(x0i);
			let t6 = ix_on(t3, t5);
			let t7 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t6, 200);
			let t8 = iota(0u32);
			let t9 = words8(t8);
			stj_u64(t3, t7, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t9[j] as usize * 24));
			let t10 = cat_w(lo(x2), [Z; 8]);
			let t11 = words8(t8);
			stj_u64(t3, t10, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t11[j] as usize * 24));
			let t12 = b24_ai200l_p(l, lid0, t3, x0b, x0i, x2);
			let t13 = words8(t8);
			stj_u64(t3, t12, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t13[j] as usize * 24));
			b20_ai136sai24_p(l, lid0, t3, x1b, x1i, 3u32, (x6.as_mut_ptr() as *const u8), 0u32);
			if !(((0i32) != 0)) { break; }
		}
	}
	let t14 = bic_r(live, t2);
	if any(&t14) {
		let t15 = splat(46u32);
		let t16 = ceq_r(x4, t15);
		let t17 = and_r(t14, t16);
		if any(&t17) {
			let t18 = b36_ai200l_p(l, lid0, t17, x0b, x0i, x2);
			let t19 = [Z; 8];
			let t20 = ceq_r(t18, t19);
			let t21 = and_r(t17, t20);
			if any(&t21) {
				let mut t22 = t21;
				loop {
					(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t22, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					res = bsl_r(t22, t19, res);
					live = bic_r(live, t22);
					t22 = and_r(t22, live);
					if any(&t22) {
						let t23 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						t22 = and_r(t22, t23);
					}
					if !(any(&t22)) { break; }
				}
			}
			let t24 = and_r(t17, live);
			if any(&t24) {
				loop {
					let t25 = words8(t24);
					for j in 0..32 { if t25[j] != 0 { core::ptr::write_bytes(((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
					let t26 = iota(x0i);
					let t27 = ix_on(t24, t26);
					let t28 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t27, 200);
					let t29 = iota(0u32);
					let t30 = words8(t29);
					stj_u64(t24, t28, |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t30[j] as usize * 24));
					let t31 = cat_w(lo(x2), [Z; 8]);
					let t32 = words8(t29);
					stj_u64(t24, t31, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t32[j] as usize * 24));
					let t33 = b36_ai200l_p(l, lid0, t24, x0b, x0i, x2);
					let t34 = cat_w(lo(t33), [Z; 8]);
					let t35 = words8(t29);
					stj_u64(t24, t34, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t35[j] as usize * 24));
					b20_ai136sai24_p(l, lid0, t24, x1b, x1i, 4u32, (x7.as_mut_ptr() as *const u8), 0u32);
					if !(((0i32) != 0)) { break; }
				}
			}
		}
		let t36 = bic_r(t14, t16);
		if any(&t36) {
			let t37 = splat(44u32);
			let t38 = ceq_r(x4, t37);
			let t39 = and_r(t36, t38);
			if any(&t39) {
				let t40 = b37_ai200lp8_p(l, lid0, t39, x0b, x0i, x2, &mut x5);
				let t41 = mvn_r(t40);
				let t42 = and_r(t39, t41);
				if any(&t42) {
					let mut t43 = t42;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t43, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t44 = splat(1u32);
						res = bsl_r(t43, t44, res);
						live = bic_r(live, t43);
						t43 = and_r(t43, live);
						if any(&t43) {
							let t45 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t43 = and_r(t43, t45);
						}
						if !(any(&t43)) { break; }
					}
				}
				let t46 = and_r(t39, live);
				if any(&t46) {
					loop {
						let t47 = words8(t46);
						for j in 0..32 { if t47[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
						let t48 = iota(x0i);
						let t49 = ix_on(t46, t48);
						let t50 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t49, 200);
						let t51 = iota(0u32);
						let t52 = words8(t51);
						stj_u64(t46, t50, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t52[j] as usize * 24));
						let t53 = cat_w(lo(x2), [Z; 8]);
						let t54 = words8(t51);
						stj_u64(t46, t53, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t54[j] as usize * 24));
						let t55 = words8(t51);
						stj_u64(t46, x5, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t55[j] as usize * 24));
						b20_ai136sai24_p(l, lid0, t46, x1b, x1i, 5u32, (x8.as_mut_ptr() as *const u8), 0u32);
						if !(((0i32) != 0)) { break; }
					}
				}
			}
			let t56 = bic_r(t36, t38);
			if any(&t56) {
				let t57 = splat(43u32);
				let t58 = ceq_r(x4, t57);
				let t59 = and_r(t56, t58);
				if any(&t59) {
					loop {
						let t60 = words8(t59);
						for j in 0..32 { if t60[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
						let t61 = iota(x0i);
						let t62 = ix_on(t59, t61);
						let t63 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t62, 200);
						let t64 = iota(0u32);
						let t65 = words8(t64);
						stj_u64(t59, t63, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t65[j] as usize * 16));
						let t66 = cat_w(lo(x2), [Z; 8]);
						let t67 = words8(t64);
						stj_u64(t59, t66, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t67[j] as usize * 16));
						b20_ai136sai16_p(l, lid0, t59, x1b, x1i, 6u32, (x9.as_mut_ptr() as *const u8), 0u32);
						if !(((0i32) != 0)) { break; }
					}
				}
				let t68 = bic_r(t56, t58);
				if any(&t68) {
					let mut t69 = t68;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t69, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t70 = splat(2u32);
						res = bsl_r(t69, t70, res);
						live = bic_r(live, t69);
						t69 = and_r(t69, live);
						if any(&t69) {
							let t71 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t69 = and_r(t69, t71);
						}
						if !(any(&t69)) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t72 = splat(4294967295u32);
		res = bsl_r(live, t72, res);
		live = bic_r(live, live);
	}
	res
}

/// `rr_of`.
#[inline(always)]
unsafe fn b26_llllll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 16]) -> [[u8; 168]; 32] {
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

/// `rr_entry`.
#[inline(always)]
unsafe fn b27_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t10: u64 = 8u64;
	let t11 = splat((t10) as u32);
	let t12 = add_r(lo(x0), t11);
	let t13 = clt_r(t12, lo(x0));
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t13[r]));
	let t15 = cat_w(lo(t12), t14);
	let t16: [uint32x4_t; 8] = lo(t15);
	let t17: [uint32x4_t; 8] = hi(t15);
	let t18 = addrs(t16, t17, live);
	let mut t19 = [Z; 16];
	t19 = ldj_u64(|j| (t18[j] as *const u8) as *const u8);
	let t20: u64 = 32u64;
	let t21 = splat((t20) as u32);
	let t22 = add_r(lo(x0), t21);
	let t23 = clt_r(t22, lo(x0));
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t23[r]));
	let t25 = cat_w(lo(t22), t24);
	let t26 = b38_lll_p(l, lid0, live, t19, t25, x1);
	let t27 = splat(4u32);
	let t28 = mul_r(t27, t26);
	let t29 = splat(336u32);
	let t30 = add_r(t29, t28);
	let t31 = add_r(lo(t9), t30);
	let t32 = clt_r(t31, lo(t9));
	let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t9[(r + 8)], Z, t32[r]));
	let t34 = cat_w(lo(t31), t33);
	let t35: [uint32x4_t; 8] = lo(t34);
	let t36: [uint32x4_t; 8] = hi(t34);
	let t37 = addrs(t35, t36, live);
	let mut t38 = [Z; 8];
	t38 = ldj_u32(|j| (t37[j] as *const u8) as *const u8);
	res = t38;
	return res;
}

/// `rr_entry`.
#[inline(always)]
unsafe fn b27_ai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((24u64) as usize) as *const u8, t1, 200);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 200);
	let t5 = b38_lai200l_p(l, lid0, live, t4, (x0b).wrapping_add((32u64) as usize), x0i, x1);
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

/// `clif_f16_first_child`.
#[inline(always)]
unsafe fn b28_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b39_lll_p(l, lid0, live, x0, x1, x2);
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

/// `clif_f16_first_child`.
#[inline(always)]
unsafe fn b28_lai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b39_lai200l_p(l, lid0, live, x0, x1b, x1i, x2);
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

/// `clif_f16_end_of`.
#[inline(always)]
unsafe fn b29_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b39_lll_p(l, lid0, live, x0, x1, x2);
	let t1 = b40_llll_p(l, lid0, live, x0, x1, x2, t0);
	res = t1;
	return res;
}

/// `clif_f16_end_of`.
#[inline(always)]
unsafe fn b29_lai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b39_lai200l_p(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = b40_lai200ll_p(l, lid0, live, x0, x1b, x1i, x2, t0);
	res = t1;
	return res;
}

/// `k_arity`.
#[inline(always)]
unsafe fn b30_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> [uint32x4_t; 8] {
	let mut x1 = [[0u8; 32]; 32];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
	let t1 = splat(3u32);
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 32));
	let t4 = splat(6u32);
	let t5 = words8(t2);
	stj_u32(live, t4, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t5[j] as usize * 32));
	let t6 = words8(t2);
	stj_u32(live, t4, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t6[j] as usize * 32));
	let t7 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t7[j] as usize * 32));
	let t8 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t8[j] as usize * 32));
	let t9 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t9[j] as usize * 32));
	let t10 = splat(2u32);
	let t11 = words8(t2);
	stj_u32(live, t10, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t11[j] as usize * 32));
	let t12 = words8(t2);
	stj_u32(live, t10, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t12[j] as usize * 32));
	let t13 = ix_on(live, t2);
	let t14 = ld_u32(((x1.as_mut_ptr() as *const u8)).wrapping_add(((((x0) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t13, 32);
	res = t14;
	return res;
}

/// `runs_set`.
#[inline(always)]
unsafe fn b31_llsl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 16]) {
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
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
	x4 = t10;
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
	let t24 = and_r(live, t23);
	{
		let t25 = splat(8u32);
		let t26 = mul_r(t25, x1);
		let t27 = add_r(lo(x4), t26);
		let t28 = clt_r(t27, lo(x4));
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t28[r]));
		let t30 = cat_w(lo(t27), t29);
		let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t30[r]));
		let t32 = clt_r(t31, lo(x0));
		let t33 = adc_r(hi(x0), hi(t30), t32);
		let t34 = cat_w(lo(t31), t33);
		let t35 = words16(t34);
		let t36 = words16(x3);
		let t37 = words8(t24);
		for j in 0..32 { if t37[j] != 0 { ((((t35[32 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8) as *mut i64).write_unaligned((((t36[32 + j] as u64) << 32 | t36[j] as u64) as i64)); } }
	}
	let t38 = bic_r(live, t23);
	{
		let t39: [uint32x4_t; 8] = lo(x3);
		let t40 = splat(4u32);
		let t41 = mul_r(t40, x1);
		let t42 = add_r(lo(x4), t41);
		let t43 = clt_r(t42, lo(x4));
		let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t43[r]));
		let t45 = cat_w(lo(t42), t44);
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t45[r]));
		let t47 = clt_r(t46, lo(x0));
		let t48 = adc_r(hi(x0), hi(t45), t47);
		let t49 = cat_w(lo(t46), t48);
		let t50 = words16(t49);
		let t51 = words8(t39);
		let t52 = words8(t38);
		for j in 0..32 { if t52[j] != 0 { ((((t50[32 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8) as *mut i32).write_unaligned((t51[j] as i32)); } }
	}
}

/// `runs_diff`.
#[inline(always)]
unsafe fn b32_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: u64 = 600u64;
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
	let t10 = splat(4u32);
	let t11 = mul_r(t10, x1);
	let t12 = add_r(lo(t9), t11);
	let t13 = clt_r(t12, lo(t9));
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t9[(r + 8)], Z, t13[r]));
	let t15 = cat_w(lo(t12), t14);
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t15[r]));
	let t17 = clt_r(t16, lo(x0));
	let t18 = adc_r(hi(x0), hi(t15), t17);
	let t19 = cat_w(lo(t16), t18);
	let t20 = words16(t19);
	let t21 = words8(x2);
	let t22 = words8(live);
	for j in 0..32 { if t22[j] != 0 { ((((t20[32 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8) as *mut i32).write_unaligned((t21[j] as i32)); } }
}

/// `rr_extra`.
#[inline(always)]
unsafe fn b33_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b27_ll_p(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = and_r(t0, t1);
	let t3 = [Z; 8];
	let t4 = cne_r(t2, t3);
	res = t4;
	return res;
}

/// `rr_extra`.
#[inline(always)]
unsafe fn b33_ai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b27_ai200l_p(l, lid0, live, x0b, x0i, x1);
	let t1 = splat(2147483648u32);
	let t2 = and_r(t0, t1);
	let t3 = [Z; 8];
	let t4 = cne_r(t2, t3);
	res = t4;
	return res;
}

/// `k0_args`.
#[inline]
unsafe fn b34_ai200ai136lllp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x8 = [[0u8; 48]; 32];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((0i64) as u64));
	x6 = t0;
	let t1 = b15_ai200l_p(l, lid0, live, x0b, x0i, x4);
	x7 = t1;
	let mut t2 = live;
	loop {
		// Lanes part: each its own rounds.
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x7, t3);
		t2 = and_r(t2, t4);
		if !(any(&t2)) { break; }
		let mut t5 = [Z; 8];
		let t6 = b22_ai200l_p(l, lid0, t2, x0b, x0i, x7);
		let t7 = mvn_r(t6);
		let t8 = and_r(t2, t7);
		if any(&t8) {
			t5 = orr_r(t5, t8);
		}
		let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t5[r]));
		if any(&t9) {
			loop {
				let t10 = words8(t9);
				for j in 0..32 { if t10[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
				let t11 = iota(x0i);
				let t12 = ix_on(t9, t11);
				let t13 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t12, 200);
				let t14 = iota(0u32);
				let t15 = words8(t14);
				stj_u64(t9, t13, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t15[j] as usize * 48));
				let t16 = cat_w(lo(x2), [Z; 8]);
				let t17 = words8(t14);
				stj_u64(t9, t16, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t17[j] as usize * 48));
				let t18 = words8(t14);
				stj_u64(t9, x3, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t18[j] as usize * 48));
				let t19 = splat64(((((-1i32) as i64)) as u64));
				let t20 = words8(t14);
				stj_u64(t9, t19, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t20[j] as usize * 48));
				let t21: u64 = ((1i64) as u64);
				let t22 = splat((t21) as u32);
				let t23 = splat(((t21) >> 32) as u32);
				let t24 = add_r(lo(x6), t22);
				let t25 = clt_r(t24, lo(x6));
				let t26 = adc_r(hi(x6), t23, t25);
				let t27 = cat_w(lo(t24), t26);
				let t28 = x6;
				x6 = bsl_w(t9, t27, x6);
				let t29 = words8(t14);
				stj_u64(t9, t28, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t29[j] as usize * 48));
				let t30 = cat_w(lo(x7), [Z; 8]);
				let t31 = words8(t14);
				stj_u64(t9, t30, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t31[j] as usize * 48));
				b20_ai136sai48_p(l, lid0, t9, x1b, x1i, 2u32, (x8.as_mut_ptr() as *const u8), 0u32);
				if !(((0i32) != 0)) { break; }
			}
			let mut t32 = t9;
			loop {
				let t33 = b25_ai200ai136lp7_p(l, lid0, t32, x0b, x0i, x1b, x1i, x7, &mut (*x5));
				x9 = t33;
				let t34 = cne_r(x9, t3);
				let t35 = and_r(t32, t34);
				{
					res = bsl_r(t35, x9, res);
					live = bic_r(live, t35);
				}
				t32 = and_r(t32, live);
				if any(&t32) {
					let t36 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					t32 = and_r(t32, t36);
				}
				if !(any(&t32)) { break; }
			}
		}
		let t37 = and_r(t2, live);
		let t38 = b17_ai200ll_p(l, lid0, t37, x0b, x0i, x4, x7);
		x7 = bsl_r(t37, t38, x7);
		t2 = and_r(t2, live);
	}
	if any(&live) {
		let t39 = splat(4294967295u32);
		res = bsl_r(live, t39, res);
		live = bic_r(live, live);
	}
	res
}

/// `rr_sym_text`.
#[inline(always)]
unsafe fn b35_ai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 200);
	let t3 = b41_ai200l_p(l, lid0, live, x0b, x0i, x1);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t2[r], t3[r]));
	let t5 = clt_r(t4, lo(t2));
	let t6 = adc_r(hi(t2), hi(t3), t5);
	let t7 = cat_w(lo(t4), t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9: [uint32x4_t; 8] = hi(t7);
	let t10 = addrs(t8, t9, live);
	let mut t11 = [Z; 8];
	t11 = ldj_u32(|j| (t10[j] as *const u8) as *const u8);
	res = t11;
	return res;
}

/// `rr_sym_value`.
#[inline(always)]
unsafe fn b36_ai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 200);
	let t3 = b41_ai200l_p(l, lid0, live, x0b, x0i, x1);
	let t4: u64 = 4u64;
	let t5 = splat((t4) as u32);
	let t6 = add_r(lo(t3), t5);
	let t7 = clt_r(t6, lo(t3));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t3[(r + 8)], Z, t7[r]));
	let t9 = cat_w(lo(t6), t8);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t2[r], t9[r]));
	let t11 = clt_r(t10, lo(t2));
	let t12 = adc_r(hi(t2), hi(t9), t11);
	let t13 = cat_w(lo(t10), t12);
	let t14: [uint32x4_t; 8] = lo(t13);
	let t15: [uint32x4_t; 8] = hi(t13);
	let t16 = addrs(t14, t15, live);
	let mut t17 = [Z; 8];
	t17 = ldj_u32(|j| (t16[j] as *const u8) as *const u8);
	res = t17;
	return res;
}

/// `rr_number`.
#[inline(always)]
unsafe fn b37_ai200lp8_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 16];
	let mut x8 = [Z; 8];
	let mut x3_0 = [Z; 16];
	let mut x3_8 = [Z; 8];
	let mut x3_12 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b14_ai200l_p(l, lid0, live, x0b, x0i, x1);
	let t1 = splat(44u32);
	let t2 = cne_r(t0, t1);
	let t3 = and_r(live, t2);
	{
		let t4 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = b42_ai200l_p(l, lid0, live, x0b, x0i, x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		let t8 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		x3_0 = t8;
		let t9: [uint32x4_t; 8] = lo(x3_0);
		let t10: [uint32x4_t; 8] = hi(x3_0);
		let t11 = addrs(t9, t10, live);
		let t12 = ix_on(live, t6);
		let t13 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t12, 24);
		x3_8 = t13;
		let t14 = ix_on(live, t6);
		let t15 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t14, 24);
		x3_12 = t15;
		x4 = x3_8;
		let t16 = clt_r(x4, x3_12);
		let t17 = add_r(lo(x3_0), x4);
		let t18 = clt_r(t17, lo(x3_0));
		let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3_0[(r + 8)], Z, t18[r]));
		let t20 = cat_w(lo(t17), t19);
		let t21: [uint32x4_t; 8] = lo(t20);
		let t22: [uint32x4_t; 8] = hi(t20);
		let t23 = addrs(t21, t22, live);
		let mut t24 = [Z; 8];
		t24 = ldj_u8(|j| (t23[j] as *const u8) as *const u8);
		let t25 = splat(((45i32) as u32));
		let t26 = ceq_r(t24, t25);
		let t27 = and_r(t16, t26);
		x5 = t27;
		let t28 = clt_r(x4, x3_12);
		let t29 = add_r(lo(x3_0), x4);
		let t30 = clt_r(t29, lo(x3_0));
		let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3_0[(r + 8)], Z, t30[r]));
		let t32 = cat_w(lo(t29), t31);
		let t33: [uint32x4_t; 8] = lo(t32);
		let t34: [uint32x4_t; 8] = hi(t32);
		let t35 = addrs(t33, t34, live);
		let mut t36 = [Z; 8];
		t36 = ldj_u8(|j| (t35[j] as *const u8) as *const u8);
		let t37 = ceq_r(t36, t25);
		let t38 = add_r(lo(x3_0), x4);
		let t39 = clt_r(t38, lo(x3_0));
		let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3_0[(r + 8)], Z, t39[r]));
		let t41 = cat_w(lo(t38), t40);
		let t42: [uint32x4_t; 8] = lo(t41);
		let t43: [uint32x4_t; 8] = hi(t41);
		let t44 = addrs(t42, t43, live);
		let mut t45 = [Z; 8];
		t45 = ldj_u8(|j| (t44[j] as *const u8) as *const u8);
		let t46 = splat(((43i32) as u32));
		let t47 = ceq_r(t45, t46);
		let t48 = orr_r(t37, t47);
		let t49 = and_r(t28, t48);
		let t50 = and_r(live, t49);
		{
			let t51 = x4;
			x4 = sub_r(x4, t50);
		}
		let t52 = ceq_r(x4, x3_12);
		let t53 = and_r(live, t52);
		{
			let t54 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t53, t54, res);
			live = bic_r(live, t53);
		}
		if any(&live) {
			let t55 = splat64(0u64);
			x6 = t55;
			let mut t56 = [Z; 16];
			let t57 = and_r(live, x5);
			let t58 = bic_r(live, x5);
			{
				let t59 = splat64(9223372036854775808u64);
				t56 = bsl_w(t57, t59, t56);
			}
			{
				let t60 = splat64(9223372036854775807u64);
				t56 = bsl_w(t58, t60, t56);
			}
			x7 = t56;
			let mut t61 = live;
			loop {
				// Lanes part: each its own rounds.
				let t62 = clt_r(x4, x3_12);
				t61 = and_r(t61, t62);
				if !(any(&t61)) { break; }
				let t63 = add_r(lo(x3_0), x4);
				let t64 = clt_r(t63, lo(x3_0));
				let t65: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x3_0[(r + 8)], Z, t64[r]));
				let t66 = cat_w(lo(t63), t65);
				let t67: [uint32x4_t; 8] = lo(t66);
				let t68: [uint32x4_t; 8] = hi(t66);
				let t69 = addrs(t67, t68, t61);
				let mut t70 = [Z; 8];
				t70 = ldj_u8(|j| (t69[j] as *const u8) as *const u8);
				let t71 = splat(48u32);
				let t72 = sub_r(t70, t71);
				x8 = t72;
				let t73 = splat(9u32);
				let t74 = cgt_r(x8, t73);
				let t75 = clt_r(lo(x7), x8);
				let t76 = sub_r(lo(x7), x8);
				let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(x7[(r + 8)], Z, t75[r]));
				let t78 = cat_w(t76, t77);
				let t79: u64 = 10u64;
				let t80 = splat((t79) as u32);
				let (mut t81xl, mut t81xh, mut t81yl, mut t81yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
				vst1q_u32(t81xl.as_mut_ptr().add(0), t78[0]); vst1q_u32(t81xh.as_mut_ptr().add(0), t78[8]); vst1q_u32(t81yl.as_mut_ptr().add(0), t80[0]); vst1q_u32(t81yh.as_mut_ptr().add(0), Z);
				vst1q_u32(t81xl.as_mut_ptr().add(4), t78[1]); vst1q_u32(t81xh.as_mut_ptr().add(4), t78[9]); vst1q_u32(t81yl.as_mut_ptr().add(4), t80[1]); vst1q_u32(t81yh.as_mut_ptr().add(4), Z);
				vst1q_u32(t81xl.as_mut_ptr().add(8), t78[2]); vst1q_u32(t81xh.as_mut_ptr().add(8), t78[10]); vst1q_u32(t81yl.as_mut_ptr().add(8), t80[2]); vst1q_u32(t81yh.as_mut_ptr().add(8), Z);
				vst1q_u32(t81xl.as_mut_ptr().add(12), t78[3]); vst1q_u32(t81xh.as_mut_ptr().add(12), t78[11]); vst1q_u32(t81yl.as_mut_ptr().add(12), t80[3]); vst1q_u32(t81yh.as_mut_ptr().add(12), Z);
				vst1q_u32(t81xl.as_mut_ptr().add(16), t78[4]); vst1q_u32(t81xh.as_mut_ptr().add(16), t78[12]); vst1q_u32(t81yl.as_mut_ptr().add(16), t80[4]); vst1q_u32(t81yh.as_mut_ptr().add(16), Z);
				vst1q_u32(t81xl.as_mut_ptr().add(20), t78[5]); vst1q_u32(t81xh.as_mut_ptr().add(20), t78[13]); vst1q_u32(t81yl.as_mut_ptr().add(20), t80[5]); vst1q_u32(t81yh.as_mut_ptr().add(20), Z);
				vst1q_u32(t81xl.as_mut_ptr().add(24), t78[6]); vst1q_u32(t81xh.as_mut_ptr().add(24), t78[14]); vst1q_u32(t81yl.as_mut_ptr().add(24), t80[6]); vst1q_u32(t81yh.as_mut_ptr().add(24), Z);
				vst1q_u32(t81xl.as_mut_ptr().add(28), t78[7]); vst1q_u32(t81xh.as_mut_ptr().add(28), t78[15]); vst1q_u32(t81yl.as_mut_ptr().add(28), t80[7]); vst1q_u32(t81yh.as_mut_ptr().add(28), Z);
				for j in 0..32 { let q = (((t81xh[j] as u64) << 32 | t81xl[j] as u64) as u64).checked_div(((t81yh[j] as u64) << 32 | t81yl[j] as u64) as u64).unwrap_or(0) as u64; t81xl[j] = q as u32; t81xh[j] = (q >> 32) as u32; }
				let t82: [uint32x4_t; 8] = [vld1q_u32(t81xl.as_ptr().add(0)), vld1q_u32(t81xl.as_ptr().add(4)), vld1q_u32(t81xl.as_ptr().add(8)), vld1q_u32(t81xl.as_ptr().add(12)), vld1q_u32(t81xl.as_ptr().add(16)), vld1q_u32(t81xl.as_ptr().add(20)), vld1q_u32(t81xl.as_ptr().add(24)), vld1q_u32(t81xl.as_ptr().add(28))];
				let t83: [uint32x4_t; 8] = [vld1q_u32(t81xh.as_ptr().add(0)), vld1q_u32(t81xh.as_ptr().add(4)), vld1q_u32(t81xh.as_ptr().add(8)), vld1q_u32(t81xh.as_ptr().add(12)), vld1q_u32(t81xh.as_ptr().add(16)), vld1q_u32(t81xh.as_ptr().add(20)), vld1q_u32(t81xh.as_ptr().add(24)), vld1q_u32(t81xh.as_ptr().add(28))];
				let t84 = cat_w(t82, t83);
				let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t84[r], t84[(r + 8)], x6[r], x6[(r + 8)]));
				let t86 = orr_r(t74, t85);
				let t87 = and_r(t61, t86);
				{
					let t88 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					res = bsl_r(t87, t88, res);
					live = bic_r(live, t87);
				}
				let t89 = and_r(t61, live);
				if any(&t89) {
					let t90: u64 = 10u64;
					let t91 = splat((t90) as u32);
					let t92 = mulhi_r(lo(x6), t91);
					let t93 = mul_r(lo(x6), t91);
					let t94 = mla_r(t92, t91, hi(x6));
					let t95 = cat_w(t93, t94);
					let t96 = add_r(lo(t95), x8);
					let t97 = clt_r(t96, lo(t95));
					let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t95[(r + 8)], Z, t97[r]));
					let t99 = cat_w(lo(t96), t98);
					x6 = bsl_w(t89, t99, x6);
				}
				let t100 = and_r(t61, live);
				let t101 = splat(1u32);
				let t102 = add_r(x4, t101);
				let t103 = x4;
				x4 = t102;
				t61 = and_r(t61, live);
			}
			if any(&live) {
				let mut t104 = [Z; 16];
				let t105 = and_r(live, x5);
				let t106 = bic_r(live, x5);
				{
					let t107: u64 = 0u64;
					let t108 = splat((t107) as u32);
					let t109 = clt_r(t108, lo(x6));
					let t110 = sub_r(t108, lo(x6));
					let t111: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(Z, x6[(r + 8)], t109[r]));
					let t112 = cat_w(t110, t111);
					t104 = bsl_w(t105, t112, t104);
				}
				{
					t104 = bsl_w(t106, x6, t104);
				}
				(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t104, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0]);
				let t113 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(live, t113, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `clif_f16_number`.
#[inline(always)]
unsafe fn b38_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t1 = b44_llsl_p(l, lid0, live, x0, x1, 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = and_r(x2, t2);
	let t4 = b43_lllls_p(l, lid0, live, x0, x1, t1, t3, 1u32);
	let t5: [uint32x4_t; 8] = lo(t4);
	x3 = t5;
	let t6 = b45_lls_p(l, lid0, live, x0, x1, 76u32);
	x4 = t6;
	let t7 = clt_r(x3, x4);
	let t8 = and_r(live, t7);
	{
		res = bsl_r(t8, x3, res);
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t9 = b46_llsl_p(l, lid0, live, x0, x1, 0u32, x2);
		let t10: [uint32x4_t; 8] = lo(t9);
		x5 = t10;
		let t11 = sub_r(x3, x4);
		let t12 = b45_lls_p(l, lid0, live, x0, x1, 80u32);
		let t13 = mul_r(t11, t12);
		let t14 = add_r(x4, t13);
		let t15 = add_r(t14, x5);
		res = bsl_r(live, t15, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_f16_number`.
#[inline(always)]
unsafe fn b38_lai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t1 = b44_lai200sl_p(l, lid0, live, x0, x1b, x1i, 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = and_r(x2, t2);
	let t4 = b43_lai200lls_p(l, lid0, live, x0, x1b, x1i, t1, t3, 1u32);
	let t5: [uint32x4_t; 8] = lo(t4);
	x3 = t5;
	let t6 = b45_lai200s_p(l, lid0, live, x0, x1b, x1i, 76u32);
	x4 = t6;
	let t7 = clt_r(x3, x4);
	let t8 = and_r(live, t7);
	{
		res = bsl_r(t8, x3, res);
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t9 = b46_lai200sl_p(l, lid0, live, x0, x1b, x1i, 0u32, x2);
		let t10: [uint32x4_t; 8] = lo(t9);
		x5 = t10;
		let t11 = sub_r(x3, x4);
		let t12 = b45_lai200s_p(l, lid0, live, x0, x1b, x1i, 80u32);
		let t13 = mul_r(t11, t12);
		let t14 = add_r(x4, t13);
		let t15 = add_r(t14, x5);
		res = bsl_r(live, t15, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_f16_size`.
#[inline(always)]
unsafe fn b39_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b47_lll_p(l, lid0, live, x0, x1, x2);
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
				let t21 = b48_ss_f(l, lid0, t18[j], 1u32);
				t19[j] = t21;
			}
			t16 = regs8(t19);
		} else {
			let t22 = b48_ls_p(l, lid0, t10, t15, 1u32);
			t16 = t22;
		}
		t8 = bsl_r(t10, t16, t8);
	}
	res = t8;
	return res;
}

/// `clif_f16_size`.
#[inline(always)]
unsafe fn b39_lai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b47_lai200l_p(l, lid0, live, x0, x1b, x1i, x2);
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
				let t21 = b48_ss_f(l, lid0, t18[j], 1u32);
				t19[j] = t21;
			}
			t16 = regs8(t19);
		} else {
			let t22 = b48_ls_p(l, lid0, t10, t15, 1u32);
			t16 = t22;
		}
		t8 = bsl_r(t10, t16, t8);
	}
	res = t8;
	return res;
}

/// `clif_t_hop`.
#[inline(always)]
unsafe fn b40_llll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add_r(x2, x3);
	let t1 = splat(1u32);
	let t2 = add_r(x2, t1);
	let t3 = b49_ll_p(l, lid0, live, t0, t2);
	let t4: u64 = ((((4u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64);
	let t5 = splat((t4) as u32);
	let t6 = splat(((t4) >> 32) as u32);
	let t7 = add_r(lo(x1), t5);
	let t8 = clt_r(t7, lo(x1));
	let t9 = adc_r(hi(x1), t6, t8);
	let t10 = cat_w(lo(t7), t9);
	let t11: [uint32x4_t; 8] = lo(t10);
	let t12: [uint32x4_t; 8] = hi(t10);
	let t13 = addrs(t11, t12, live);
	let mut t14 = [Z; 8];
	t14 = ldj_u32(|j| (t13[j] as *const u8) as *const u8);
	let t15 = b50_ll_p(l, lid0, live, t3, t14);
	let t16 = add_r(x2, t1);
	let t17 = b49_ll_p(l, lid0, live, t15, t16);
	res = t17;
	return res;
}

/// `clif_t_hop`.
#[inline(always)]
unsafe fn b40_lai200ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add_r(x2, x3);
	let t1 = splat(1u32);
	let t2 = add_r(x2, t1);
	let t3 = b49_ll_p(l, lid0, live, t0, t2);
	let t4 = iota(x1i);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((x1b).wrapping_add((((((4u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t5, 200);
	let t7 = b50_ll_p(l, lid0, live, t3, t6);
	let t8 = add_r(x2, t1);
	let t9 = b49_ll_p(l, lid0, live, t7, t8);
	res = t9;
	return res;
}

/// `rr_sym_at`.
#[inline(always)]
unsafe fn b41_ai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 200);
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
	let t14 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t13, 200);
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

/// `rr_text`.
#[inline]
unsafe fn b42_ai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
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
	let t7 = ld_u64(x0b as *const u8, t6, 200);
	x2_0 = t7;
	let t8: [uint32x4_t; 8] = lo(x2_0);
	let t9: [uint32x4_t; 8] = hi(x2_0);
	let t10 = addrs(t8, t9, live);
	let t11 = ix_on(live, t5);
	let t12 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t11, 200);
	let t13 = b51_lai200l_p(l, lid0, live, t12, (x0b).wrapping_add((32u64) as usize), x0i, x1);
	x2_8 = t13;
	let t14 = ix_on(live, t5);
	let t15 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t14, 200);
	let t16 = b52_lai200l_p(l, lid0, live, t15, (x0b).wrapping_add((32u64) as usize), x0i, x1);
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

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b43_lllls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b53_llls_p(l, lid0, live, x0, x2, x3, x4);
	res = t0;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b43_lai200lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b53_llls_p(l, lid0, live, x0, x2, x3, x4);
	res = t0;
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b44_llsl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b45_lls_p(l, lid0, live, x0, x1, 40u32);
	let t1 = mul_r(x3, t0);
	let t2 = b54_lls_p(l, lid0, live, x0, x1, 0u32);
	let t3 = add_r(t1, t2);
	x4 = t3;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t4 = b45_lls_p(l, lid0, live, x0, x1, 4u32);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(((10u32) & 31) as i32)));
	let t6 = sub_r(t4, t5);
	let t7 = b55_ls_p(l, lid0, live, t6, 1024u32);
	x5 = t7;
	let t8 = b54_lls_p(l, lid0, live, x0, x1, x2);
	let t9 = mul_r(x5, t8);
	let t10 = add_r(x4, t9);
	res = t10;
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b44_lai200sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b45_lai200s_p(l, lid0, live, x0, x1b, x1i, 40u32);
	let t1 = mul_r(x3, t0);
	let t2 = b54_lai200s_p(l, lid0, live, x0, x1b, x1i, 0u32);
	let t3 = add_r(t1, t2);
	x4 = t3;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t4 = b45_lai200s_p(l, lid0, live, x0, x1b, x1i, 4u32);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(((10u32) & 31) as i32)));
	let t6 = sub_r(t4, t5);
	let t7 = b55_ls_p(l, lid0, live, t6, 1024u32);
	x5 = t7;
	let t8 = b54_lai200s_p(l, lid0, live, x0, x1b, x1i, x2);
	let t9 = mul_r(x5, t8);
	let t10 = add_r(x4, t9);
	res = t10;
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b45_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u64 = ((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64);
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
	res = t10;
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b45_lai200s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x1b).wrapping_add((((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t1, 200);
	res = t2;
	return res;
}

/// `clif_f16_side`.
#[inline]
unsafe fn b46_llsl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t0 = b45_lls_p(l, lid0, live, x0, x1, (44u32).wrapping_add((4u32).wrapping_mul(x2)));
	x4 = t0;
	let t1 = b45_lls_p(l, lid0, live, x0, x1, (60u32).wrapping_add((4u32).wrapping_mul(x2)));
	x5 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x6 = t2;
	let t3 = splat(4u32);
	let t4 = mul_r(x6, t3);
	let t5 = b43_lllls_p(l, lid0, live, x0, x1, x5, t4, 4u32);
	let t6: [uint32x4_t; 8] = lo(t5);
	x7 = t6;
	let t7 = mul_r(x6, t3);
	let t8 = add_r(t7, t3);
	let t9 = b43_lllls_p(l, lid0, live, x0, x1, x5, t8, 4u32);
	let t10: [uint32x4_t; 8] = lo(t9);
	x8 = t10;
	let t11 = b45_lls_p(l, lid0, live, x0, x1, 4u32);
	let t12 = splat(255u32);
	let t13 = add_r(t11, t12);
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t13[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	x9 = t14;
	let t15 = mul_r(x6, t3);
	let t16 = sub_r(x9, t15);
	let t17 = b56_sl_p(l, lid0, live, 4u32, t16);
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
		let t31 = b50_ll_p(l, lid0, t25, t30, x8);
		let t32 = b43_lllls_p(l, lid0, t25, x0, x1, x4, t31, 2u32);
		let t33: [uint32x4_t; 8] = lo(t32);
		t23 = bsl_r(t25, t33, t23);
	}
	x12 = t23;
	let t34 = splat(2u32);
	let t35 = mul_r(t34, x11);
	let t36 = add_r(x7, t35);
	let t37 = b50_ll_p(l, lid0, live, t36, x8);
	let t38 = b43_lllls_p(l, lid0, live, x0, x1, x4, t37, 2u32);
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
		let t53 = b50_ll_p(l, lid0, t50, t52, x8);
		let t54 = b43_lllls_p(l, lid0, t50, x0, x1, x4, t53, 8u32);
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
		let t115 = b57_l_p(l, lid0, t50, t95);
		let t116 = add_r(x18, t115);
		x18 = bsl_r(t50, t116, x18);
		let t117 = and_r(t50, live);
		let t118 = add_r(x19, t93);
		x19 = t118;
	}
	x12 = x18;
	let t119 = b45_lls_p(l, lid0, live, x0, x1, 16u32);
	let t120: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t119[r], vnegq_s32(vdupq_n_s32(((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) & 31) as i32))));
	let t121 = splat(15u32);
	let t122 = and_r(t120, t121);
	x24 = t122;
	let t123 = splat(1u32);
	let t124 = sub_r(x10, t123);
	let t125 = mul_r(t34, t124);
	let t126 = add_r(x7, t125);
	let t127 = b50_ll_p(l, lid0, live, t126, x8);
	let t128 = b43_lllls_p(l, lid0, live, x0, x1, x4, t127, 2u32);
	let t129: [uint32x4_t; 8] = lo(t128);
	x25 = t129;
	let t130 = add_r(x14, x25);
	let t131 = mul_r(x12, x24);
	let t132 = add_r(t130, t131);
	let t133 = b50_ll_p(l, lid0, live, t132, x8);
	x26 = t133;
	let t134 = b43_lllls_p(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t135 = b58_l_p(l, lid0, live, x24);
	let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t134[r], t135[r]));
	let t137: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t134[(r + 8)], t135[(r + 8)]));
	let t138 = cat_w(t136, t137);
	res = t138;
	return res;
}

/// `clif_f16_side`.
#[inline]
unsafe fn b46_lai200sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t0 = b45_lai200s_p(l, lid0, live, x0, x1b, x1i, (44u32).wrapping_add((4u32).wrapping_mul(x2)));
	x4 = t0;
	let t1 = b45_lai200s_p(l, lid0, live, x0, x1b, x1i, (60u32).wrapping_add((4u32).wrapping_mul(x2)));
	x5 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x6 = t2;
	let t3 = splat(4u32);
	let t4 = mul_r(x6, t3);
	let t5 = b43_lai200lls_p(l, lid0, live, x0, x1b, x1i, x5, t4, 4u32);
	let t6: [uint32x4_t; 8] = lo(t5);
	x7 = t6;
	let t7 = mul_r(x6, t3);
	let t8 = add_r(t7, t3);
	let t9 = b43_lai200lls_p(l, lid0, live, x0, x1b, x1i, x5, t8, 4u32);
	let t10: [uint32x4_t; 8] = lo(t9);
	x8 = t10;
	let t11 = b45_lai200s_p(l, lid0, live, x0, x1b, x1i, 4u32);
	let t12 = splat(255u32);
	let t13 = add_r(t11, t12);
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t13[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	x9 = t14;
	let t15 = mul_r(x6, t3);
	let t16 = sub_r(x9, t15);
	let t17 = b56_sl_p(l, lid0, live, 4u32, t16);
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
		let t31 = b50_ll_p(l, lid0, t25, t30, x8);
		let t32 = b43_lai200lls_p(l, lid0, t25, x0, x1b, x1i, x4, t31, 2u32);
		let t33: [uint32x4_t; 8] = lo(t32);
		t23 = bsl_r(t25, t33, t23);
	}
	x12 = t23;
	let t34 = splat(2u32);
	let t35 = mul_r(t34, x11);
	let t36 = add_r(x7, t35);
	let t37 = b50_ll_p(l, lid0, live, t36, x8);
	let t38 = b43_lai200lls_p(l, lid0, live, x0, x1b, x1i, x4, t37, 2u32);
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
		let t53 = b50_ll_p(l, lid0, t50, t52, x8);
		let t54 = b43_lai200lls_p(l, lid0, t50, x0, x1b, x1i, x4, t53, 8u32);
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
		let t115 = b57_l_p(l, lid0, t50, t95);
		let t116 = add_r(x18, t115);
		x18 = bsl_r(t50, t116, x18);
		let t117 = and_r(t50, live);
		let t118 = add_r(x19, t93);
		x19 = t118;
	}
	x12 = x18;
	let t119 = b45_lai200s_p(l, lid0, live, x0, x1b, x1i, 16u32);
	let t120: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t119[r], vnegq_s32(vdupq_n_s32(((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) & 31) as i32))));
	let t121 = splat(15u32);
	let t122 = and_r(t120, t121);
	x24 = t122;
	let t123 = splat(1u32);
	let t124 = sub_r(x10, t123);
	let t125 = mul_r(t34, t124);
	let t126 = add_r(x7, t125);
	let t127 = b50_ll_p(l, lid0, live, t126, x8);
	let t128 = b43_lai200lls_p(l, lid0, live, x0, x1b, x1i, x4, t127, 2u32);
	let t129: [uint32x4_t; 8] = lo(t128);
	x25 = t129;
	let t130 = add_r(x14, x25);
	let t131 = mul_r(x12, x24);
	let t132 = add_r(t130, t131);
	let t133 = b50_ll_p(l, lid0, live, t132, x8);
	x26 = t133;
	let t134 = b43_lai200lls_p(l, lid0, live, x0, x1b, x1i, x4, x26, 8u32);
	let t135 = b58_l_p(l, lid0, live, x24);
	let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t134[r], t135[r]));
	let t137: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t134[(r + 8)], t135[(r + 8)]));
	let t138 = cat_w(t136, t137);
	res = t138;
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b47_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b59_llsl_p(l, lid0, live, x0, x1, 0u32, x2);
	res = t0;
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b47_lai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b59_lai200sl_p(l, lid0, live, x0, x1b, x1i, 0u32, x2);
	res = t0;
	return res;
}

/// `ukl_max`.
#[inline(always)]
unsafe fn b48_ss_f(l: &Launch, lid0: u32, x0: u32, x1: u32) -> u32 {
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
unsafe fn b48_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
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

/// `ukl_max`.
#[inline(always)]
unsafe fn b49_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

/// `ukl_min`.
#[inline(always)]
unsafe fn b50_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

/// `clif_f16_start`.
#[inline(always)]
unsafe fn b51_lai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b60_lai200l_p(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = iota(x1i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u32((x1b).wrapping_add((((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t2, 200);
	let t4 = b50_ll_p(l, lid0, live, t0, t3);
	res = t4;
	return res;
}

/// `clif_f16_end`.
#[inline(always)]
unsafe fn b52_lai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b51_lai200l_p(l, lid0, live, x0, x1b, x1i, x2);
	x3 = t0;
	let t1 = b61_lai200l_p(l, lid0, live, x0, x1b, x1i, x2);
	let t2 = b49_ll_p(l, lid0, live, t1, x3);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32((x1b).wrapping_add((((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t4, 200);
	let t6 = b50_ll_p(l, lid0, live, t2, t5);
	res = t6;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b53_llls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add_r(x1, x2);
	let t1 = clt_r(t0, x1);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t1[r]));
	let t3 = cat_w(lo(t0), t2);
	let t4 = b62_lls_p(l, lid0, live, x0, t3, x3);
	x4 = t4;
	let t5: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t5 = x4;
	} else {
		let t6 = b63_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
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
unsafe fn b54_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b45_lls_p(l, lid0, live, x0, x1, (20u32).wrapping_add((4u32).wrapping_mul(x2)));
	res = t0;
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b54_lai200s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b45_lai200s_p(l, lid0, live, x0, x1b, x1i, (20u32).wrapping_add((4u32).wrapping_mul(x2)));
	res = t0;
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b55_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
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
unsafe fn b56_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
unsafe fn b57_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[(r + 8)]))))));
	res = t0;
	return res;
}

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b58_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b59_llsl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b64_lls_p(l, lid0, live, x0, x1, x2);
	x4 = t0;
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t2 = b44_llsl_p(l, lid0, live, x0, x1, (1u32).wrapping_add(x2), t1);
	x5 = t2;
	let t3 = b58_l_p(l, lid0, live, x4);
	x6 = t3;
	let t4 = splat(1023u32);
	let t5 = and_r(x3, t4);
	let t6 = mul_r(t5, x4);
	let t7 = b43_lllls_p(l, lid0, live, x0, x1, x5, t6, 8u32);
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
			let t18 = words16(x1);
			let t19 = words8(x3);
			let mut t20 = [0u32; 64];
			let mut t21 = t16;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = splat64((((((t17[32 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8)) as usize as u64));
				let t23 = splat64((((((t18[32 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8)) as usize as u64));
				let t24 = splat(t19[j]);
				let t25 = b46_llsl_p(l, lid0, splat(u32::MAX), t22, t23, (x2).wrapping_add(1u32), t24);
				t20[j] = vgetq_lane_u32::<0>(t25[0]);
				t20[32 + j] = vgetq_lane_u32::<0>(t25[8]);
			}
			t15 = regs16(t20);
		} else {
			let t26 = b46_llsl_p(l, lid0, t13, x0, x1, (x2).wrapping_add(1u32), x3);
			t15 = t26;
		}
		t12 = bsl_w(t13, t15, t12);
	}
	{
		t12 = bsl_w(t14, x7, t12);
	}
	res = t12;
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b59_lai200sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b64_lai200s_p(l, lid0, live, x0, x1b, x1i, x2);
	x4 = t0;
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t2 = b44_lai200sl_p(l, lid0, live, x0, x1b, x1i, (1u32).wrapping_add(x2), t1);
	x5 = t2;
	let t3 = b58_l_p(l, lid0, live, x4);
	x6 = t3;
	let t4 = splat(1023u32);
	let t5 = and_r(x3, t4);
	let t6 = mul_r(t5, x4);
	let t7 = b43_lai200lls_p(l, lid0, live, x0, x1b, x1i, x5, t6, 8u32);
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
				let t22 = splat64((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(200))) as usize as u64));
				let t23 = splat(t18[j]);
				let t24 = b46_llsl_p(l, lid0, splat(u32::MAX), t21, t22, (x2).wrapping_add(1u32), t23);
				t19[j] = vgetq_lane_u32::<0>(t24[0]);
				t19[32 + j] = vgetq_lane_u32::<0>(t24[8]);
			}
			t15 = regs16(t19);
		} else {
			let t25 = b46_lai200sl_p(l, lid0, t13, x0, x1b, x1i, (x2).wrapping_add(1u32), x3);
			t15 = t25;
		}
		t12 = bsl_w(t13, t15, t12);
	}
	{
		t12 = bsl_w(t14, x7, t12);
	}
	res = t12;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(always)]
unsafe fn b60_lai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t1 = b65_lai200l_p(l, lid0, live, x0, x1b, x1i, x3);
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
		let t9 = b64_lai200s_p(l, lid0, live, x0, x1b, x1i, 1u32);
		let t10 = splat(1u32);
		let t11 = ceq_r(t9, t10);
		let t12 = and_r(live, t11);
		if any(&t12) {
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
			let t14 = b44_lai200sl_p(l, lid0, t12, x0, x1b, x1i, 2u32, t13);
			let t15 = splat(1023u32);
			let t16 = and_r(x5, t15);
			let t17 = b43_lai200lls_p(l, lid0, t12, x0, x1b, x1i, t14, t16, 8u32);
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
				let t123 = b59_lai200sl_p(l, lid0, t121, x0, x1b, x1i, 1u32, x12);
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

/// `clif_f16_end_stated`.
#[inline]
unsafe fn b61_lai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b60_lai200l_p(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = b66_lai200l_p(l, lid0, live, x0, x1b, x1i, x2);
	let t2 = add_r(t0, t1);
	res = t2;
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b62_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 16] {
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

/// `ukl_mask64`.
#[inline(always)]
unsafe fn b63_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u64 {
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

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b64_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b45_lls_p(l, lid0, live, x0, x1, 16u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((((4u32).wrapping_mul(x2)) & 31) as i32))));
	let t2 = splat(15u32);
	let t3 = and_r(t1, t2);
	res = t3;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b64_lai200s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b45_lai200s_p(l, lid0, live, x0, x1b, x1i, 16u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((((4u32).wrapping_mul(x2)) & 31) as i32))));
	let t2 = splat(15u32);
	let t3 = and_r(t1, t2);
	res = t3;
	return res;
}

/// `clif_f16_checkpoint`.
#[inline(always)]
unsafe fn b65_lai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b64_lai200s_p(l, lid0, live, x0, x1b, x1i, 3u32);
	x3 = t0;
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((7u32) & 31) as i32))));
	let t2 = b44_lai200sl_p(l, lid0, live, x0, x1b, x1i, 4u32, t1);
	x4 = t2;
	let t3 = splat(((1024u32).checked_div(8u32).unwrap_or(0)).wrapping_sub(1u32));
	let t4 = and_r(x2, t3);
	let t5 = mul_r(t4, x3);
	let t6 = b43_lai200lls_p(l, lid0, live, x0, x1b, x1i, x4, t5, 8u32);
	let t7 = b58_l_p(l, lid0, live, x3);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t6[r], t7[r]));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t6[(r + 8)], t7[(r + 8)]));
	let t10 = cat_w(t8, t9);
	res = t10;
	return res;
}

/// `clif_f16_length`.
#[inline(always)]
unsafe fn b66_lai200l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b59_lai200sl_p(l, lid0, live, x0, x1b, x1i, 2u32, x2);
	let t1: [uint32x4_t; 8] = lo(t0);
	res = t1;
	return res;
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn k0_pass_place_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "k0_pass_place: a group of one SIMD group (32 threads)");
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let x3: *const u8 = *argv.add(3);
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t2540: bool = !(arg6).is_null();
	if t2540 {
		let mut t2541: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t2541 {
			t2541 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t2542: bool = t2541;
		if !t2542 {
			t2542 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t2540 = t2542;
	}
	if t2540 {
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
