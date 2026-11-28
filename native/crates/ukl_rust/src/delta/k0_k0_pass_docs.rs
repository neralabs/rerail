//! `k0_pass_docs` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `k0_pass_docs_inner`.
#[inline]
unsafe fn b0_r0r1r2sr4r5r8o8sis_f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [Z; 8];
	let mut x12: u32 = 0;
	let mut x13 = [Z; 8];
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22 = [Z; 8];
	let mut x23: u32 = 0;
	let mut x24 = [Z; 8];
	let mut x25 = [Z; 8];
	let mut x26: u32 = 0;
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
	let t27 = b4_r0s_f(l, lid0, arg0, (arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = t27;
	let t28 = b5_r0r2_f(l, lid0, arg0, arg2);
	x16 = t28;
	let t29 = b4_r0s_f(l, lid0, arg0, (arg1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = t29;
	let t30 = b6_s_f(l, lid0, x16);
	x18 = t30;
	let t31 = b8_s_f(l, lid0, x18);
	let t32 = b7_r5ss_f(l, lid0, arg5, 2u32, ((t31) as u64));
	if !(t32) {
		return;
	}
	let t33 = ceq_r(x13, t0);
	let t34 = iota(x9);
	let t35 = ceq_r(t34, t0);
	let t36 = and_r(t33, t35);
	if any(&t36) {
		let t37 = b4_r0s_p(l, lid0, t36, arg0, (arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t38 = b9_s_p(l, lid0, t36, t37);
		x20 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x20) < (3u32))) { break; }
			let t39 = b11_s_p(l, lid0, t36, x17);
			let t40 = b10_ss_p(l, lid0, t36, x17, ((t39).wrapping_sub(3u32)).wrapping_add(x20));
			let t41 = b13_s_p(l, lid0, t36, t40.as_ptr());
			let t42 = b12_ssl_p(l, lid0, t36, t38.as_ptr(), t40.as_ptr(), t41);
			x22 = bsl_r(t36, t42, x22);
			let t43 = splat(4294967295u32);
			let t44 = ceq_r(x22, t43);
			let mut t45 = [Z; 8];
			let t46 = and_r(t36, t44);
			let t47 = bic_r(t36, t44);
			{
				t45 = bsl_r(t46, t0, t45);
			}
			{
				t45 = bsl_r(t47, x22, t45);
			}
			let t48 = bits(&t36);
			if t48 != 0 {
			    let j = 31 - t48.leading_zeros() as usize;
			    (x15.wrapping_add((((384u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *mut u32).write_unaligned(words8(t45)[j]);
			}
			let t49 = x20;
			x20 = (x20).wrapping_add(1u32);
		}
	}
	let t50 = b14_r0ssl_f(l, lid0, arg0, x16, x17, x13);
	x24 = t0;
	let t51 = b15_r0sl_f(l, lid0, arg0, x16, x13);
	x25 = t51;
	x26 = x9;
	let mut t52 = live;
	loop {
		// Lanes part: each its own rounds.
		let t53 = iota(x26);
		let t54 = clt_r(t53, x25);
		t52 = and_r(t52, t54);
		if !(any(&t52)) { break; }
		let t55 = if (x26 & 1023u32) <= 992u32 { b16_ai168u10_p(l, lid0, t52, (t50.as_ptr() as *const u8), 0u32, x26) } else { b16_ai168i_p(l, lid0, t52, (t50.as_ptr() as *const u8), 0u32, x26) };
		let mut t56 = [Z; 8];
		let t57 = and_r(t52, t55);
		let t58 = bic_r(t52, t55);
		{
			let t59 = splat(1u32);
			t56 = bsl_r(t57, t59, t56);
		}
		{
			t56 = bsl_r(t58, t0, t56);
		}
		let t60 = add_r(x24, t56);
		x24 = bsl_r(t52, t60, x24);
		let t61 = and_r(t52, live);
		x26 = x26.wrapping_add(x10);
	}
	let t62 = b17_lisr8_f(l, lid0, x24, x9, x10, arg8);
	let t63 = splat(t62);
	x24 = t63;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t64 = splat(4u32);
		let t65 = mul_r(t64, x13);
		let t66 = splat(400u32);
		let t67 = add_r(t66, t65);
		let t68 = words8(t67);
		stjf_u32(x24, |j| (x15 as *mut u8).add(t68[j] as usize * 1));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t69 = ceq_r(t34, t0);
		let t70 = and_r(live, t69);
		{
			let t71 = splat(4u32);
			let t72 = mul_r(t71, x13);
			let t73 = splat(400u32);
			let t74 = add_r(t73, t72);
			let t75 = words8(t74);
			stj_u32(t70, x24, |j| (x15 as *mut u8).add(t75[j] as usize * 1));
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
	let t0 = b18_r5s_f(l, lid0, arg5, x1);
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

/// `blk`.
#[inline(always)]
unsafe fn b4_r0s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = b19_r0s_p(l, lid0, live, arg0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b4_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	let t0 = b19_r0s_f(l, lid0, arg0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b4_r0l_f(l: &Launch, lid0: u32, arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = b19_r0l_f(l, lid0, arg0, x1);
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

/// `k0_docs`.
#[inline(always)]
unsafe fn b5_r0r2_f(l: &Launch, lid0: u32, arg0: *const u8, arg2: *const u8) -> *const u8 {
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	let t0 = b4_r0s_f(l, lid0, arg0, (((arg2 as *const u64).read_unaligned()) as u32));
	res = t0;
	return res;
}

/// `docs_len`.
#[inline(always)]
unsafe fn b6_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (((x0.wrapping_add(328u64 as usize) as *const u64).read_unaligned()) as u32);
	return res;
}

/// `reach`.
#[inline(always)]
unsafe fn b7_r5ss_f(l: &Launch, lid0: u32, arg5: *const u8, x1: u32, x2: u64) -> bool {
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	if ((x2) <= ((((arg5.wrapping_add((((x1) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64))) {
		res = ((1i32) != 0);
		return res;
	}
	let t0: u32;
	if ((x2) > (4294967295u64)) {
		t0 = 4294967295u32;
	} else {
		t0 = ((x2) as u32);
	}
	let t1 = b20_o5s_f(l, lid0, arg5.wrapping_add(((((30u32).wrapping_add(x1)) as u64)).wrapping_mul(4u64) as usize), t0);
	(arg5.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = ((0i32) != 0);
	return res;
}

/// `k0_places`.
#[inline(always)]
unsafe fn b8_s_f(l: &Launch, lid0: u32, x0: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (400u32).wrapping_add((4u32).wrapping_mul((x0).wrapping_add(1u32)));
	return res;
}

/// `atoms_of`.
#[inline(always)]
unsafe fn b9_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> [u8; 16] {
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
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

/// `rr_lang_name`.
#[inline(always)]
unsafe fn b10_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> [u8; 24] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: u32 = 0;
	let mut x6_12: u32 = 0;
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let mut live = k;
	let mut res: [u8; 24] = [0u8; 24];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328u64 as usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332u64 as usize) as *const u32).read_unaligned();
	x4 = (336u32).wrapping_add((4u32).wrapping_mul(x2));
	x5 = (x4).wrapping_add((4u32).wrapping_mul(x3));
	x6_0 = (0usize as *const u8);
	x6_8 = 0u32;
	x6_12 = 0u32;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t0: u32;
	if ((x1) > (0u32)) {
		t0 = (x0.wrapping_add((((x4).wrapping_add((4u32).wrapping_mul((x1).wrapping_sub(1u32)))) as u64) as usize) as *const u32).read_unaligned();
	} else {
		t0 = 0u32;
	}
	x6_8 = (x5).wrapping_add(t0);
	x6_12 = (x5).wrapping_add((x0.wrapping_add((((x4).wrapping_add((4u32).wrapping_mul(x1))) as u64) as usize) as *const u32).read_unaligned());
	x6_16 = ((0i32) != 0);
	let mut t1 = [0u8; 24];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x6_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x6_12);
	(t1.as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16);
	(t1.as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17);
	(t1.as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20);
	res = (t1.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `rr_lang_names`.
#[inline(always)]
unsafe fn b11_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(332u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `atoms_find`.
#[inline]
unsafe fn b12_ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: *const u8, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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
	let t0 = b21_ss_p(l, lid0, live, x0, 0u32);
	x3 = t0;
	let t1 = b21_ss_p(l, lid0, live, x0, 32u32);
	x4 = (x3).wrapping_add(t1);
	let t2 = b21_ss_p(l, lid0, live, x0, 48u32);
	x5 = t2;
	let t3 = b22_sss_p(l, lid0, live, x0, 80u32, 8u32);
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
				let t82 = b23_sls_p(l, lid0, t73, x0, t81, x1);
				t74 = bsl_r(t73, t82, t74);
			}
			let t83 = and_r(t74, t16);
			if any(&t83) {
				res = bsl_r(t16, x10, res);
				live = bic_r(live, t16);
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
unsafe fn b13_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> [uint32x4_t; 16] {
    let a0: u32 = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	let mut x1 = [Z; 16];
	let mut x2 = [Z; 16];
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(2611923443488327891u64);
	x1 = t0;
	let t1 = splat64(0u64);
	x2 = t1;
	let t2 = splat(a0);
	x3 = t2;
	x6 = 0u32;
	let mut t3 = live;
	loop {
		// Lanes part: each its own rounds.
		let t4 = b24_sp7p7_p(l, lid0, t3, x0, &mut x3, &mut x4);
		x5 = t4;
		let t5 = [Z; 8];
		let t6 = cne_r(t4, t5);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = and_r(t6, t8);
		t3 = and_r(t3, t9);
		if !(any(&t3)) { break; }
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t10 = splat(x7);
			let t11 = clt_r(t10, x5);
			let t12 = and_r(t11, t3);
			if !(any(&t12)) { break; }
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x7)) & 31) as i32))));
			let t14 = splat(255u32);
			let t15 = and_r(t13, t14);
			let t16 = vdupq_n_s32((((((((8u32).wrapping_mul((x6).checked_rem(8u32).unwrap_or(0))) as u64)) as u32)) & 63) as i32);
			let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t15[r], t16));
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t15[r], vsubq_s32(t16, vdupq_n_s32(32))));
			let t19 = cat_w(t17, t18);
			let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x2[r], t19[r]));
			let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x2[(r + 8)], t19[(r + 8)]));
			let t22 = cat_w(t20, t21);
			x2 = bsl_w(t3, t22, x2);
			if (((x6).checked_rem(8u32).unwrap_or(0)) == (7u32)) {
				let t23 = b25_ll_p(l, lid0, t3, x1, x2);
				x1 = bsl_w(t3, t23, x1);
				x2 = bsl_w(t3, t1, x2);
			}
			let t24 = x7;
			x7 = (x7).wrapping_add(1u32);
			let t25 = x6;
			x6 = (x6).wrapping_add(1u32);
		}
	}
	if (((x6).checked_rem(8u32).unwrap_or(0)) != (0u32)) {
		let t26 = b25_ll_p(l, lid0, live, x1, x2);
		x1 = t26;
	}
	let t27 = b25_ls_p(l, lid0, live, x1, ((x6) as u64));
	res = t27;
	return res;
}

/// `k0_doc`.
#[inline(always)]
unsafe fn b14_r0ssl_f(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: [uint32x4_t; 8]) -> [[u8; 168]; 32] {
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x3);
	let t2 = splat(1u32);
	let t3 = add_r(t1, t2);
	let t4 = mul_r(t0, t3);
	let t5 = splat(352u32);
	let t6 = add_r(t5, t4);
	let t7 = ld_u64(x1 as *const u8, t6, 1);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = b4_r0l_f(l, lid0, arg0, t8);
	let t10 = mul_r(t0, x3);
	let t11 = splat(4u32);
	let t12 = add_r(t10, t11);
	let t13 = mul_r(t0, t12);
	let t14 = add_r(t5, t13);
	let t15 = ld_u64(x1 as *const u8, t14, 1);
	let t16 = mul_r(t0, x3);
	let t17 = splat(2u32);
	let t18 = add_r(t16, t17);
	let t19 = mul_r(t0, t18);
	let t20 = add_r(t5, t19);
	let t21 = ld_u64(x1 as *const u8, t20, 1);
	let t22: [uint32x4_t; 8] = lo(t21);
	let t23 = b4_r0l_f(l, lid0, arg0, t22);
	let t24 = mul_r(t0, x3);
	let t25 = splat(6u32);
	let t26 = add_r(t24, t25);
	let t27 = mul_r(t0, t26);
	let t28 = add_r(t5, t27);
	let t29 = ld_u64(x1 as *const u8, t28, 1);
	let t30 = mul_r(t0, x3);
	let t31 = splat(3u32);
	let t32 = add_r(t30, t31);
	let t33 = mul_r(t0, t32);
	let t34 = add_r(t5, t33);
	let t35 = ld_u64(x1 as *const u8, t34, 1);
	let t36: [uint32x4_t; 8] = lo(t35);
	let t37 = b4_r0l_f(l, lid0, arg0, t36);
	let t38 = b26_llllls_f(l, lid0, t9, t15, t23, t29, t37, x2);
	for j in 0..32 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `k0_nodes`.
#[inline(always)]
unsafe fn b15_r0sl_f(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x2);
	let t2 = splat(3u32);
	let t3 = add_r(t1, t2);
	let t4 = mul_r(t0, t3);
	let t5 = splat(352u32);
	let t6 = add_r(t5, t4);
	let t7 = ld_u64(x1 as *const u8, t6, 1);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = b4_r0l_f(l, lid0, arg0, t8);
	let t10: u64 = 328u64;
	let t11 = splat((t10) as u32);
	let t12 = add_r(lo(t9), t11);
	let t13 = clt_r(t12, lo(t9));
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t9[(r + 8)], Z, t13[r]));
	let t15 = cat_w(lo(t12), t14);
	let t16: [uint32x4_t; 8] = lo(t15);
	let t17: [uint32x4_t; 8] = hi(t15);
	let t18 = addrs(t16, t17, splat(u32::MAX));
	let mut t19 = [Z; 16];
	t19 = ldj_u64(|j| (t18[j] as *const u8) as *const u8);
	let t20: [uint32x4_t; 8] = lo(t19);
	res = t20;
	return res;
}

/// `k0_is_statement`.
#[inline]
unsafe fn b16_ai168i_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = [Z; 8];
	let t2 = cne_r(t0, t1);
	let t3 = and_r(live, t2);
	let mut t4: [uint32x4_t; 8] = t2;
	if any(&t3) {
		let t5 = iota(x0i);
		let t6 = ix_on(t3, t5);
		let t7 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t6, 168);
		let t8 = b27_lai168i_p(l, lid0, t3, t7, (x0b).wrapping_add((32u64) as usize), x0i, x1);
		let t9 = ceq_r(t8, t1);
		t4 = bsl_r(t3, t9, t4);
	}
	let t10 = and_r(live, t4);
	let mut t11: [uint32x4_t; 8] = t4;
	if any(&t10) {
		let t12 = b28_ai168i_p(l, lid0, t10, x0b, x0i, x1);
		t11 = bsl_r(t10, t12, t11);
	}
	res = t11;
	return res;
}

/// `k0_is_statement`.
#[inline]
unsafe fn b16_ai168u10_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = [Z; 8];
	let t2 = cne_r(t0, t1);
	let t3 = and_r(live, t2);
	let mut t4: [uint32x4_t; 8] = t2;
	if any(&t3) {
		let t5 = iota(x0i);
		let t6 = ix_on(t3, t5);
		let t7 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t6, 168);
		let t8 = b27_lai168i_p(l, lid0, t3, t7, (x0b).wrapping_add((32u64) as usize), x0i, x1);
		let t9 = ceq_r(t8, t1);
		t4 = bsl_r(t3, t9, t4);
	}
	let t10 = and_r(live, t4);
	let mut t11: [uint32x4_t; 8] = t4;
	if any(&t10) {
		let t12 = b28_ai168u10_p(l, lid0, t10, x0b, x0i, x1);
		t11 = bsl_r(t10, t12, t11);
	}
	res = t11;
	return res;
}

/// `ukl_tg_sum`.
#[inline(always)]
unsafe fn b17_lisr8_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> u32 {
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
		let t3 = b29_l_f(l, lid0, x0);
		res = t3;
		return res;
	}
	let t4 = b29_l_f(l, lid0, x0);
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
	let t26 = b29_l_f(l, lid0, x8);
	x10 = t26;
	b3__f(l, lid0);
	res = x10;
	return res;
}

/// `delta_wide`.
#[inline(always)]
unsafe fn b18_r5s_f(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add(((((a0).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize).wrapping_add(((((a1).wrapping_mul(36u32)) as u64)).wrapping_mul(4u64) as usize);
	return res;
}

/// `desc_row`.
#[inline(always)]
unsafe fn b19_r0s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> *const u8 {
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
unsafe fn b19_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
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

/// `desc_row`.
#[inline(always)]
unsafe fn b19_r0l_f(l: &Launch, lid0: u32, arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x2: u64 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	x2 = (arg0 as *const u64).read_unaligned();
	x3 = arg0.wrapping_add(8u64 as usize);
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

/// `ukl_atomic_max`.
#[inline(always)]
unsafe fn b20_o5s_f(l: &Launch, lid0: u32, arg5_x0: *const u8, x1: u32) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let mut t0 = [0u32; 32];
	for r in 0..8 { vst1q_u32(t0.as_mut_ptr().add(4 * r), vdupq_n_u32(u32::MAX)); }
	let mut t1 = [0u32; 32];
	for j in 0..32 { if t0[j] != 0 { t1[j] = AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(x1, Relaxed); } }
	let t2: [uint32x4_t; 8] = [vld1q_u32(t1.as_ptr().add(0)), vld1q_u32(t1.as_ptr().add(4)), vld1q_u32(t1.as_ptr().add(8)), vld1q_u32(t1.as_ptr().add(12)), vld1q_u32(t1.as_ptr().add(16)), vld1q_u32(t1.as_ptr().add(20)), vld1q_u32(t1.as_ptr().add(24)), vld1q_u32(t1.as_ptr().add(28))];
	res = t2;
	return res;
}

/// `atoms_word`.
#[inline(always)]
unsafe fn b21_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> u64 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u64 = (x0.wrapping_add(8u64 as usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((a1).wrapping_add(((x1) as u64)) as usize) as *const u64).read_unaligned();
	return res;
}

/// `atoms_span`.
#[inline(always)]
unsafe fn b22_sss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: u32) -> u64 {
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
unsafe fn b22_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u64 {
    let a0: u64 = (x0.wrapping_add(8u64 as usize) as *const u64).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x3 = (a0).wrapping_add(((x1) as u64));
	res = (((x3) & (!((((x2).wrapping_sub(1u32)) as u64))))).wrapping_add(((((((a1.wrapping_add(x3 as usize) as *const i32).read_unaligned()) as i64)).wrapping_mul(((x2) as i64))) as u64));
	return res;
}

/// `atom_is`.
#[inline(always)]
unsafe fn b23_sls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16], x2: *const u8) -> [uint32x4_t; 8] {
    let a0: u32 = (x2.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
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
	let t0 = b22_sss_p(l, lid0, live, x0, 88u32, 1u32);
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
				let t19 = b31_ss_f(l, lid0, x0, ((t16[32 + j] as u64) << 32 | t16[j] as u64));
				let t20: u64 = t19;
				t17[j] = t20 as u32;
				t17[32 + j] = (t20 >> 32) as u32;
			}
			t14 = regs16(t17);
		} else {
			let t21 = b31_sl_p(l, lid0, t6, x0, t13);
			t14 = t21;
		}
		t4 = bsl_w(t6, t14, t4);
	}
	x4 = t4;
	let t22 = b31_sl_p(l, lid0, live, x0, x1);
	x5 = t22;
	let t23 = splat(a0);
	x6 = t23;
	let mut t24 = live;
	loop {
		// Lanes part: each its own rounds.
		let t25 = b24_sp7p7_p(l, lid0, t24, x2, &mut x6, &mut x7);
		x8 = bsl_r(t24, t25, x8);
		let t26 = [Z; 8];
		let t27 = cne_r(t25, t26);
		let t28 = splat(4294967295u32);
		let t29 = cne_r(x8, t28);
		let t30 = and_r(t27, t29);
		t24 = and_r(t24, t30);
		if !(any(&t24)) { break; }
		x9 = 0u32;
		let mut t31 = t24;
		loop {
			// Lanes part: each its own rounds.
			let t32 = splat(x9);
			let t33 = clt_r(t32, x8);
			t31 = and_r(t31, t33);
			if !(any(&t31)) { break; }
			let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x4[r], x4[(r + 8)], x5[r], x5[(r + 8)]));
			let t35 = mvn_r(t34);
			let t36: u64 = x3;
			let t37 = splat((t36) as u32);
			let t38 = splat(((t36) >> 32) as u32);
			let t39 = add_r(t37, lo(x4));
			let t40 = clt_r(t39, t37);
			let t41 = adc_r(t38, hi(x4), t40);
			let t42 = cat_w(lo(t39), t41);
			let t43 = cat_w(t31, t31);
			let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t42[r], t43[r]));
			let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t42[(r + 8)], t43[(r + 8)]));
			let t46 = cat_w(t44, t45);
			let t47: u64 = ((a1) as usize as u64);
			let t48 = splat((t47) as u32);
			let t49 = splat(((t47) >> 32) as u32);
			let t50 = add_r(t48, lo(t46));
			let t51 = clt_r(t50, t48);
			let t52 = adc_r(t49, hi(t46), t51);
			let t53 = cat_w(lo(t50), t52);
			let t54: [uint32x4_t; 8] = lo(t53);
			let t55: [uint32x4_t; 8] = hi(t53);
			let t56 = addrs(t54, t55, t31);
			let mut t57 = [Z; 8];
			t57 = ldj_u8(|j| (t56[j] as *const u8) as *const u8);
			let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x9)) & 31) as i32))));
			let t59 = splat(255u32);
			let t60 = and_r(t58, t59);
			let t61 = cne_r(t57, t60);
			let t62 = orr_r(t35, t61);
			let t63 = and_r(t62, t31);
			if any(&t63) {
				let t64 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t31, t64, res);
				live = bic_r(live, t31);
			}
			let t65 = and_r(t31, live);
			let t66 = x9;
			x9 = (x9).wrapping_add(1u32);
			let t67: u64 = 1u64;
			let t68 = splat((t67) as u32);
			let t69 = add_r(lo(x4), t68);
			let t70 = clt_r(t69, lo(x4));
			let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t70[r]));
			let t72 = cat_w(lo(t69), t71);
			let t73 = x4;
			x4 = bsl_w(t65, t72, x4);
			t31 = and_r(t31, live);
		}
		t24 = and_r(t24, live);
	}
	if any(&live) {
		let t74 = [Z; 8];
		let t75 = ceq_r(x8, t74);
		let t76: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x4[r], x4[(r + 8)], x5[r], x5[(r + 8)]));
		let t77 = and_r(t75, t76);
		res = bsl_r(live, t77, res);
		return res;
	}
	res
}

/// `text_next`.
#[inline(always)]
unsafe fn b24_sp7p7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t2 = and_r(t1, live);
	if any(&t2) {
		let t3 = [Z; 8];
		res = t3;
		return res;
	}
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
	let t12 = and_r(t11, live);
	if any(&t12) {
		let t13 = splat(128u32);
		let t14 = clt_r(x3, t13);
		let mut t15 = [Z; 8];
		let t16 = and_r(live, t14);
		let t17 = bic_r(live, t14);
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
		(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x3, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		x5 = 1u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t31 = splat(x5);
			let t32 = clt_r(t31, x4);
			let t33 = clt_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t0);
			let t34 = and_r(t32, t33);
			let t35 = and_r(t34, live);
			if !(any(&t35)) { break; }
			let t36 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
			let t37 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
			(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t37, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t38 = ix_on(live, t36);
			let t39 = ld_u8(a1 as *const u8, t38, 1);
			let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32((((8u32).wrapping_mul(x5)) & 31) as i32)));
			let t41 = orr_r((*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0], t40);
			(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t41, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t42 = x5;
			x5 = (x5).wrapping_add(1u32);
		}
		res = x4;
		return res;
	}
	let t43 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t0);
	let t44 = and_r(t43, live);
	if any(&t44) {
		let t45 = b32_sp7_p(l, lid0, live, 92u32, &mut (*x2));
		let t46 = splat(t45);
		res = t46;
		return res;
	}
	let t47 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t48 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
	(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t48, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t49 = ix_on(live, t47);
	let t50 = ld_u8(a1 as *const u8, t49, 1);
	x6 = t50;
	let t51 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
	let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t51[r]));
	let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t52[r]));
	let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t53[r]));
	let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t54[r]));
	let t56: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t55[r]));
	let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t56[r]));
	let t58 = t57;
	't59: {
		let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t58[r], Z)));
		if any(&t60) {
			let t61 = b32_sp7_p(l, lid0, t60, 34u32, &mut (*x2));
			let t62 = splat(t61);
			res = bsl_r(t60, t62, res);
			live = bic_r(live, t60);
		}
		let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t58[r], vdupq_n_u32(1))));
		if any(&t63) {
			let t64 = b32_sp7_p(l, lid0, t63, 92u32, &mut (*x2));
			let t65 = splat(t64);
			res = bsl_r(t63, t65, res);
			live = bic_r(live, t63);
		}
		let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t58[r], vdupq_n_u32(2))));
		if any(&t66) {
			let t67 = b32_sp7_p(l, lid0, t66, 10u32, &mut (*x2));
			let t68 = splat(t67);
			res = bsl_r(t66, t68, res);
			live = bic_r(live, t66);
		}
		let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t58[r], vdupq_n_u32(3))));
		if any(&t69) {
			let t70 = b32_sp7_p(l, lid0, t69, 9u32, &mut (*x2));
			let t71 = splat(t70);
			res = bsl_r(t69, t71, res);
			live = bic_r(live, t69);
		}
		let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t58[r], vdupq_n_u32(4))));
		if any(&t72) {
			let t73 = b32_sp7_p(l, lid0, t72, 13u32, &mut (*x2));
			let t74 = splat(t73);
			res = bsl_r(t72, t74, res);
			live = bic_r(live, t72);
		}
		let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t58[r], vdupq_n_u32(5))));
		if any(&t75) {
			let t76 = b33_sp7_p(l, lid0, t75, x0, &mut (*x1));
			x7 = bsl_r(t75, t76, x7);
			let t77 = splat(4294967295u32);
			let t78 = ceq_r(x7, t77);
			let mut t79 = [Z; 8];
			let t80 = and_r(t75, t78);
			let t81 = bic_r(t75, t78);
			{
				t79 = bsl_r(t80, t77, t79);
			}
			if any(&t81) {
				let t82 = b32_lp7_p(l, lid0, t81, x7, &mut (*x2));
				let t83 = splat(t82);
				t79 = bsl_r(t81, t83, t79);
			}
			res = bsl_r(t75, t79, res);
			live = bic_r(live, t75);
		}
		let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t58[r], vdupq_n_u32(6))));
		if any(&t84) {
			let t85 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
			let t86 = sub_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
			(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t84, t86, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t87 = b32_sp7_p(l, lid0, t84, 92u32, &mut (*x2));
			let t88 = splat(t87);
			res = bsl_r(t84, t88, res);
			live = bic_r(live, t84);
		}
	}
	res
}

/// `atom_mix`.
#[inline(always)]
unsafe fn b25_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 16] {
	let mut live = k;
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
unsafe fn b25_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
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

/// `rr_of`.
#[inline(always)]
unsafe fn b26_llllls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: *const u8) -> [[u8; 168]; 32] {
	let mut x6 = [[0u8; 168]; 32];
	let mut x7: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x1[r]));
	let t1 = clt_r(t0, lo(x0));
	let t2 = adc_r(hi(x0), hi(x1), t1);
	let t3 = cat_w(lo(t0), t2);
	let t4 = iota(0u32);
	let t5 = words8(t4);
	stjf_u64(t3, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t5[j] as usize * 168));
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x2[r], x3[r]));
	let t7 = clt_r(t6, lo(x2));
	let t8 = adc_r(hi(x2), hi(x3), t7);
	let t9 = cat_w(lo(t6), t8);
	let t10 = words8(t4);
	stjf_u64(t9, |j| (((x6.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *mut u8).add(t10[j] as usize * 168));
	let t11 = words8(t4);
	stjf_u64(x4, |j| (((x6.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *mut u8).add(t11[j] as usize * 168));
	let t12 = splat64(((x5) as usize as u64));
	let t13 = words8(t4);
	stjf_u64(t12, |j| (((x6.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize) as *mut u8).add(t13[j] as usize * 168));
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (34u32))) { break; }
		let t14: u64 = (((352u32).wrapping_add((4u32).wrapping_mul(x7))) as u64);
		let t15 = splat((t14) as u32);
		let t16 = splat(((t14) >> 32) as u32);
		let t17 = add_r(lo(x4), t15);
		let t18 = clt_r(t17, lo(x4));
		let t19 = adc_r(hi(x4), t16, t18);
		let t20 = cat_w(lo(t17), t19);
		let t21: [uint32x4_t; 8] = lo(t20);
		let t22: [uint32x4_t; 8] = hi(t20);
		let t23 = addrs(t21, t22, splat(u32::MAX));
		let mut t24 = [Z; 8];
		t24 = ldj_u32(|j| (t23[j] as *const u8) as *const u8);
		let t25 = words8(t4);
		stjf_u32(t24, |j| ((((x6.as_mut_ptr() as *const u8)).wrapping_add((32u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t25[j] as usize * 168));
		let t26 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	for j in 0..32 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b27_lai168i_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b34_lai168i_p(l, lid0, live, x0, x1b, x1i, x2);
	x3 = t0;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2: u64 = (1u64).wrapping_shl((32u64) as u32);
		let t3 = splat((t2) as u32);
		let t4 = splat(((t2) >> 32) as u32);
		let t5 = and_r(lo(x3), t3);
		let t6 = and_r(hi(x3), t4);
		let t7 = cat_w(t5, t6);
		let t8: u64 = 0u64;
		let t9 = splat((t8) as u32);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t7[r], t7[(r + 8)], t9[r], Z));
		let t11 = mvn_r(t10);
		t1 = and_r(t1, t11);
		if !(any(&t1)) { break; }
		let t12: [uint32x4_t; 8] = lo(x3);
		let t13 = b35_lai168l_p(l, lid0, t1, x0, x1b, x1i, t12);
		x3 = bsl_w(t1, t13, x3);
	}
	let t14: [uint32x4_t; 8] = lo(x3);
	res = t14;
	return res;
}

/// `rr_counted`.
#[inline(always)]
unsafe fn b28_ai168i_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b36_ai168i_p(l, lid0, live, x0b, x0i, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = b37_ai168i_p(l, lid0, t2, x0b, x0i, x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `rr_counted`.
#[inline(always)]
unsafe fn b28_ai168u10_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b36_ai168u10_p(l, lid0, live, x0b, x0i, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = b37_ai168u10_p(l, lid0, t2, x0b, x0i, x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `ukl_sg_sum`.
#[inline(always)]
unsafe fn b29_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8]) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b38_l_f(l, lid0, x0);
	res = t0;
	return res;
}


/// `atoms_end`.
#[inline(always)]
unsafe fn b31_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64) -> u64 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	let t0 = b22_sss_f(l, lid0, x0, 64u32, 8u32);
	res = (a0.wrapping_add((t0).wrapping_add((8u64).wrapping_mul(x1)) as usize) as *const u64).read_unaligned();
	return res;
}

/// `atoms_end`.
#[inline(always)]
unsafe fn b31_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b22_sss_p(l, lid0, live, x0, 64u32, 8u32);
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

/// `text_utf8`.
#[inline(always)]
unsafe fn b32_sp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32, x1: &mut [uint32x4_t; 8]) -> u32 {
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
unsafe fn b32_lp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: &mut [uint32x4_t; 8]) -> u32 {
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
unsafe fn b33_sp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t7 = and_r(t6, live);
	if any(&t7) {
		let t8 = splat(1u32);
		let t9 = add_r(x2, t8);
		x3 = t9;
		x4 = x3;
		loop {
			// Rounds of one condition: every lane goes on.
			let t10 = clt_r(x4, t0);
			let t11 = ix_on(live, x4);
			let t12 = ld_u8(a1 as *const u8, t11, 1);
			let t13 = splat(((125i32) as u32));
			let t14 = cne_r(t12, t13);
			let t15 = and_r(t10, t14);
			let t16 = and_r(t15, live);
			if !(any(&t16)) { break; }
			let t17 = add_r(x4, t8);
			let t18 = x4;
			x4 = t17;
		}
		let t19 = clt_r(x4, t0);
		let mut t20 = [Z; 8];
		let t21 = and_r(live, t19);
		let t22 = bic_r(live, t19);
		{
			let t23 = add_r(x4, t8);
			t20 = bsl_r(t21, t23, t20);
		}
		{
			t20 = bsl_r(t22, x4, t20);
		}
		x5 = t20;
	} else {
		x3 = x2;
		let t24 = b40_slss_p(l, lid0, live, a1, x2, a0, 4u32);
		x5 = t24;
		x4 = t24;
		let t25 = splat(4294967295u32);
		let t26 = ceq_r(x4, t25);
		let t27 = and_r(t26, live);
		if any(&t27) {
			res = t25;
			return res;
		}
	}
	let t28 = b41_sll_p(l, lid0, live, a1, x3, x4);
	x6 = t28;
	(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t29 = splat(4294967295u32);
	let t30 = ceq_r(x6, t29);
	let t31 = and_r(t30, live);
	if any(&t31) {
		res = t29;
		return res;
	}
	let t32 = splat(55296u32);
	let t33 = cge_r(x6, t32);
	let t34 = splat(56320u32);
	let t35 = clt_r(x6, t34);
	let t36 = and_r(t33, t35);
	let t37 = splat(1u32);
	let t38 = add_r(x5, t37);
	let t39 = clt_r(t38, t0);
	let t40 = and_r(t36, t39);
	let t41 = ix_on(live, x5);
	let t42 = ld_u8(a1 as *const u8, t41, 1);
	let t43 = splat(((92i32) as u32));
	let t44 = ceq_r(t42, t43);
	let t45 = and_r(t40, t44);
	let t46 = add_r(x5, t37);
	let t47 = ix_on(live, t46);
	let t48 = ld_u8(a1 as *const u8, t47, 1);
	let t49 = splat(((117i32) as u32));
	let t50 = ceq_r(t48, t49);
	let t51 = and_r(t45, t50);
	let t52 = and_r(t51, live);
	if any(&t52) {
		let t53 = splat(2u32);
		let t54 = add_r(x5, t53);
		let t55 = b40_slss_p(l, lid0, live, a1, t54, a0, 4u32);
		x7 = t55;
		let t56 = ceq_r(x7, t29);
		let mut t57 = [Z; 8];
		let t58 = and_r(live, t56);
		let t59 = bic_r(live, t56);
		{
			t57 = bsl_r(t58, t29, t57);
		}
		if any(&t59) {
			let t60 = add_r(x5, t53);
			let t61: [uint32x4_t; 8];
			let t62 = bits(&t59);
			if t62.count_ones() <= 2 {
				let t63 = words8(t60);
				let t64 = words8(x7);
				let mut t65 = [0u32; 32];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = b41_sss_f(l, lid0, a1, t63[j], t64[j]);
					t65[j] = vgetq_lane_u32::<0>(t67[0]);
				}
				t61 = regs8(t65);
			} else {
				let t68 = b41_sll_p(l, lid0, t59, a1, t60, x7);
				t61 = t68;
			}
			t57 = bsl_r(t59, t61, t57);
		}
		x8 = t57;
		let t69 = cge_r(x8, t34);
		let t70 = splat(57344u32);
		let t71 = clt_r(x8, t70);
		let t72 = and_r(t69, t71);
		let t73 = and_r(t72, live);
		if any(&t73) {
			(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x7, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t74 = sub_r(x6, t32);
			let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t74[r], vdupq_n_s32(((10u32) & 31) as i32)));
			let t76 = splat(65536u32);
			let t77 = add_r(t76, t75);
			let t78 = sub_r(x8, t34);
			let t79 = add_r(t77, t78);
			res = t79;
			return res;
		}
	}
	let t80 = b42_l_p(l, lid0, live, x6);
	let mut t81 = [Z; 8];
	let t82 = and_r(live, t80);
	let t83 = bic_r(live, t80);
	{
		t81 = bsl_r(t82, x6, t81);
	}
	{
		t81 = bsl_r(t83, t29, t81);
	}
	res = t81;
	return res;
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b34_lai168i_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 16] {
	let mut x3: u32 = 0;
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x2);
	let t1 = [Z; 8];
	let t2 = ceq_r(t0, t1);
	let t3 = and_r(live, t2);
	{
		let t4 = splat64(4294967295u64);
		res = bsl_w(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		x3 = x2.wrapping_sub(1u32);
		let t5 = b43_lai168i_p(l, lid0, live, x0, x1b, x1i, x3);
		x4 = t5;
		let t6: u64 = 1u64;
		let t7 = splat((t6) as u32);
		let t8 = and_r(lo(x4), t7);
		let t9: u64 = 0u64;
		let t10 = splat((t9) as u32);
		let t11 = ceq_r(t8, t10);
		let t12 = and_r(live, t11);
		{
			let t13 = iota(x3);
			let t14 = cat_w(lo(t13), [Z; 8]);
			res = bsl_w(t12, t14, res);
			live = bic_r(live, t12);
		}
		if any(&live) {
			let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<2>(x4[r]), vshlq_n_u32::<30>(x4[(r + 8)])));
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<2>(x4[(r + 8)]));
			let t17 = cat_w(t15, t16);
			let t18: [uint32x4_t; 8] = lo(t17);
			x5 = t18;
			let t19 = splat(1u32);
			let t20 = sub_r(x5, t19);
			let t21 = cge_r(t20, t0);
			let t22 = and_r(live, t21);
			{
				let t23 = splat64(4294967295u64);
				res = bsl_w(t22, t23, res);
				live = bic_r(live, t22);
			}
			if any(&live) {
				let t24 = sub_r(t0, x5);
				x6 = t24;
				let t25: u64 = 2u64;
				let t26 = splat((t25) as u32);
				let t27 = and_r(lo(x4), t26);
				let t28: u64 = 0u64;
				let t29 = splat((t28) as u32);
				let t30 = ceq_r(t27, t29);
				let t31 = mvn_r(t30);
				let t32 = and_r(live, t31);
				{
					let t33 = cat_w(lo(x6), [Z; 8]);
					res = bsl_w(t32, t33, res);
					live = bic_r(live, t32);
				}
				if any(&live) {
					let t34 = ceq_r(x6, t1);
					let t35 = and_r(live, t34);
					{
						let t36 = splat64(4294967295u64);
						res = bsl_w(t35, t36, res);
						live = bic_r(live, t35);
					}
					if any(&live) {
						let t37: u64 = (1u64).wrapping_shl((32u64) as u32);
						let t38 = splat((t37) as u32);
						let t39 = splat(((t37) >> 32) as u32);
						let t40 = orr_r(t38, x6);
						let t41 = cat_w(t40, lo(t39));
						res = bsl_w(live, t41, res);
						live = bic_r(live, live);
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b35_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = ceq_r(x2, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = splat(1u32);
		let t5 = sub_r(x2, t4);
		x3 = t5;
		let t6 = b43_lai168l_p(l, lid0, live, x0, x1b, x1i, x3);
		x4 = t6;
		let t7: u64 = 1u64;
		let t8 = splat((t7) as u32);
		let t9 = and_r(lo(x4), t8);
		let t10: u64 = 0u64;
		let t11 = splat((t10) as u32);
		let t12 = ceq_r(t9, t11);
		let t13 = and_r(live, t12);
		{
			let t14 = cat_w(lo(x3), [Z; 8]);
			res = bsl_w(t13, t14, res);
			live = bic_r(live, t13);
		}
		if any(&live) {
			let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<2>(x4[r]), vshlq_n_u32::<30>(x4[(r + 8)])));
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<2>(x4[(r + 8)]));
			let t17 = cat_w(t15, t16);
			let t18: [uint32x4_t; 8] = lo(t17);
			x5 = t18;
			let t19 = sub_r(x5, t4);
			let t20 = cge_r(t19, x2);
			let t21 = and_r(live, t20);
			{
				let t22 = splat64(4294967295u64);
				res = bsl_w(t21, t22, res);
				live = bic_r(live, t21);
			}
			if any(&live) {
				let t23 = sub_r(x2, x5);
				x6 = t23;
				let t24: u64 = 2u64;
				let t25 = splat((t24) as u32);
				let t26 = and_r(lo(x4), t25);
				let t27: u64 = 0u64;
				let t28 = splat((t27) as u32);
				let t29 = ceq_r(t26, t28);
				let t30 = mvn_r(t29);
				let t31 = and_r(live, t30);
				{
					let t32 = cat_w(lo(x6), [Z; 8]);
					res = bsl_w(t31, t32, res);
					live = bic_r(live, t31);
				}
				if any(&live) {
					let t33 = ceq_r(x6, t0);
					let t34 = and_r(live, t33);
					{
						let t35 = splat64(4294967295u64);
						res = bsl_w(t34, t35, res);
						live = bic_r(live, t34);
					}
					if any(&live) {
						let t36: u64 = (1u64).wrapping_shl((32u64) as u32);
						let t37 = splat((t36) as u32);
						let t38 = splat(((t36) >> 32) as u32);
						let t39 = orr_r(t37, x6);
						let t40 = cat_w(t39, lo(t38));
						res = bsl_w(live, t40, res);
						live = bic_r(live, live);
					}
				}
			}
		}
	}
	res
}

/// `rr_extra`.
#[inline(always)]
unsafe fn b36_ai168i_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b44_ai168i_p(l, lid0, live, x0b, x0i, x1);
	let t1 = splat(2147483648u32);
	let t2 = and_r(t0, t1);
	let t3 = [Z; 8];
	let t4 = cne_r(t2, t3);
	res = t4;
	return res;
}

/// `rr_extra`.
#[inline(always)]
unsafe fn b36_ai168u10_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b44_ai168u10_p(l, lid0, live, x0b, x0i, x1);
	let t1 = splat(2147483648u32);
	let t2 = and_r(t0, t1);
	let t3 = [Z; 8];
	let t4 = cne_r(t2, t3);
	res = t4;
	return res;
}

/// `rr_kind`.
#[inline(always)]
unsafe fn b37_ai168i_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b44_ai168i_p(l, lid0, live, x0b, x0i, x1);
	let t1 = splat(65535u32);
	let t2 = and_r(t0, t1);
	res = t2;
	return res;
}

/// `rr_kind`.
#[inline(always)]
unsafe fn b37_ai168u10_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b44_ai168u10_p(l, lid0, live, x0b, x0i, x1);
	let t1 = splat(65535u32);
	let t2 = and_r(t0, t1);
	res = t2;
	return res;
}

/// `ukl_sg_sum_native`.
#[inline(always)]
unsafe fn b38_l_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8]) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = words8(x0);
	let mut t1: u32 = 0;
	for j in 0..32 { if (4294967295u32 >> j) & 1 != 0 { let (r, x) = (t1, t0[j] as u32); t1 = r.wrapping_add(x); } }
	res = (t1 as u32);
	return res;
}


/// `text_ascii`.
#[inline(always)]
unsafe fn b40_slss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: u32, x3: u32) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = add_r(x1, t0);
	let t2 = b45_ls_p(l, lid0, live, t1, x2);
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
		let t9 = and_r(t8, t3);
		if any(&t9) {
			let t10 = splat(4294967295u32);
			res = bsl_r(t3, t10, res);
			live = bic_r(live, t3);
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
		return res;
	}
	res
}

/// `text_hex`.
#[inline(always)]
unsafe fn b41_sss_f(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, x2: u32) -> [uint32x4_t; 8] {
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
unsafe fn b41_sll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, mut x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t6 = and_r(t5, live);
	if any(&t6) {
		let t7 = splat(1u32);
		let t8 = add_r(x1, t7);
		let t9 = x1;
		x1 = t8;
	}
	let t10 = ceq_r(x1, x2);
	let t11 = and_r(t10, live);
	if any(&t11) {
		let t12 = splat(4294967295u32);
		res = t12;
		return res;
	}
	let t13 = splat64(0u64);
	x3 = t13;
	let mut t14 = live;
	loop {
		// Lanes part: each its own rounds.
		let t15 = clt_r(x1, x2);
		t14 = and_r(t14, t15);
		if !(any(&t14)) { break; }
		let t16 = ix_on(t14, x1);
		let t17 = ld_u8(x0 as *const u8, t16, 1);
		x4 = t17;
		let t18 = splat(48u32);
		let t19 = sub_r(x4, t18);
		let t20 = splat(10u32);
		let t21 = clt_r(t19, t20);
		let mut t22 = [Z; 8];
		let t23 = and_r(t14, t21);
		let t24 = bic_r(t14, t21);
		{
			let t25 = sub_r(x4, t18);
			t22 = bsl_r(t23, t25, t22);
		}
		{
			let t26 = splat(32u32);
			let t27 = orr_r(x4, t26);
			let t28 = splat(97u32);
			let t29 = sub_r(t27, t28);
			let t30 = splat(6u32);
			let t31 = clt_r(t29, t30);
			let mut t32 = [Z; 8];
			let t33 = and_r(t24, t31);
			let t34 = bic_r(t24, t31);
			{
				let t35 = orr_r(x4, t26);
				let t36 = sub_r(t35, t28);
				let t37 = add_r(t36, t20);
				t32 = bsl_r(t33, t37, t32);
			}
			{
				let t38 = splat(16u32);
				t32 = bsl_r(t34, t38, t32);
			}
			t22 = bsl_r(t24, t32, t22);
		}
		x5 = t22;
		let t39 = splat(16u32);
		let t40 = ceq_r(x5, t39);
		let t41 = and_r(t40, t14);
		if any(&t41) {
			let t42 = splat(4294967295u32);
			res = bsl_r(t14, t42, res);
			live = bic_r(live, t14);
		}
		let t43 = and_r(t14, live);
		if any(&t43) {
			let t44: u64 = 16u64;
			let t45 = splat((t44) as u32);
			let t46 = mulhi_r(lo(x3), t45);
			let t47 = mul_r(lo(x3), t45);
			let t48 = mla_r(t46, t45, hi(x3));
			let t49 = cat_w(t47, t48);
			let t50 = add_r(lo(t49), x5);
			let t51 = clt_r(t50, lo(t49));
			let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t49[(r + 8)], Z, t51[r]));
			let t53 = cat_w(lo(t50), t52);
			x3 = bsl_w(t14, t53, x3);
			let t54: u64 = 4294967295u64;
			let t55 = splat((t54) as u32);
			let t56: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t55[r], Z, x3[r], x3[(r + 8)]));
			let t57 = and_r(t56, t14);
			if any(&t57) {
				let t58 = splat(4294967295u32);
				res = bsl_r(t14, t58, res);
				live = bic_r(live, t14);
			}
		}
		let t59 = and_r(t14, live);
		let t60 = splat(1u32);
		let t61 = add_r(x1, t60);
		let t62 = x1;
		x1 = t61;
		t14 = and_r(t14, live);
	}
	if any(&live) {
		let t63: [uint32x4_t; 8] = lo(x3);
		res = bsl_r(live, t63, res);
		return res;
	}
	res
}

/// `text_char`.
#[inline(always)]
unsafe fn b42_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b43_lai168i_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x2);
	let t1 = b46_lai168sl_p(l, lid0, live, x0, x1b, x1i, 0u32, t0);
	res = t1;
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b43_lai168l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b46_lai168sl_p(l, lid0, live, x0, x1b, x1i, 0u32, x2);
	res = t0;
	return res;
}

/// `rr_entry`.
#[inline(always)]
unsafe fn b44_ai168i_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((24u64) as usize) as *const u8, t1, 168);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 168);
	let t5 = b47_lai168i_p(l, lid0, live, t4, (x0b).wrapping_add((32u64) as usize), x0i, x1);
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

/// `rr_entry`.
#[inline(always)]
unsafe fn b44_ai168u10_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((24u64) as usize) as *const u8, t1, 168);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 168);
	let t5 = b47_lai168u10_p(l, lid0, live, t4, (x0b).wrapping_add((32u64) as usize), x0i, x1);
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

/// `ukl_min`.
#[inline(always)]
unsafe fn b45_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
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

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b46_lai168sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b48_lai168s_p(l, lid0, live, x0, x1b, x1i, x2);
	x4 = t0;
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t2 = b49_lai168sl_p(l, lid0, live, x0, x1b, x1i, (1u32).wrapping_add(x2), t1);
	x5 = t2;
	let t3 = b50_l_p(l, lid0, live, x4);
	x6 = t3;
	let t4 = splat(1023u32);
	let t5 = and_r(x3, t4);
	let t6 = mul_r(t5, x4);
	let t7 = b51_lai168lls_p(l, lid0, live, x0, x1b, x1i, x5, t6, 8u32);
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
				let t23 = b52_lssl_p(l, lid0, splat(u32::MAX), t21, (x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(168)), (x2).wrapping_add(1u32), t22);
				t19[j] = vgetq_lane_u32::<0>(t23[0]);
				t19[32 + j] = vgetq_lane_u32::<0>(t23[8]);
			}
			t15 = regs16(t19);
		} else {
			let t24 = b52_lai168sl_p(l, lid0, t13, x0, x1b, x1i, (x2).wrapping_add(1u32), x3);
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

/// `clif_f16_number`.
#[inline(always)]
unsafe fn b47_lai168i_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x2);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t2 = b49_lai168sl_p(l, lid0, live, x0, x1b, x1i, 0u32, t1);
	let t3 = splat(1023u32);
	let t4 = and_r(t0, t3);
	let t5 = b51_lai168lls_p(l, lid0, live, x0, x1b, x1i, t2, t4, 1u32);
	let t6: [uint32x4_t; 8] = lo(t5);
	x3 = t6;
	let t7 = b55_lai168s_p(l, lid0, live, x0, x1b, x1i, 76u32);
	x4 = t7;
	let t8 = clt_r(x3, x4);
	let t9 = and_r(live, t8);
	{
		res = bsl_r(t9, x3, res);
		live = bic_r(live, t9);
	}
	if any(&live) {
		let t10 = b52_lai168sl_p(l, lid0, live, x0, x1b, x1i, 0u32, t0);
		let t11: [uint32x4_t; 8] = lo(t10);
		x5 = t11;
		let t12 = sub_r(x3, x4);
		let t13 = b55_lai168s_p(l, lid0, live, x0, x1b, x1i, 80u32);
		let t14 = mul_r(t12, t13);
		let t15 = add_r(x4, t14);
		let t16 = add_r(t15, x5);
		res = bsl_r(live, t16, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_f16_number`.
#[inline(always)]
unsafe fn b47_lai168u10_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b54_lai168ss_p(l, lid0, live, x0, x1b, x1i, 0u32, (x2 >> 10));
	let t1 = b53_lai168lis_p(l, lid0, live, x0, x1b, x1i, t0, (x2 & 1023u32), 1u32);
	let t2: [uint32x4_t; 8] = lo(t1);
	x3 = t2;
	let t3 = b55_lai168s_p(l, lid0, live, x0, x1b, x1i, 76u32);
	x4 = t3;
	let t4 = clt_r(x3, x4);
	let t5 = and_r(live, t4);
	{
		res = bsl_r(t5, x3, res);
		live = bic_r(live, t5);
	}
	if any(&live) {
		let t6 = iota(x2);
		let t7 = b52_lai168sl_p(l, lid0, live, x0, x1b, x1i, 0u32, t6);
		let t8: [uint32x4_t; 8] = lo(t7);
		x5 = t8;
		let t9 = sub_r(x3, x4);
		let t10 = b55_lai168s_p(l, lid0, live, x0, x1b, x1i, 80u32);
		let t11 = mul_r(t9, t10);
		let t12 = add_r(x4, t11);
		let t13 = add_r(t12, x5);
		res = bsl_r(live, t13, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b48_lai168s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b55_lai168s_p(l, lid0, live, x0, x1b, x1i, 16u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((((4u32).wrapping_mul(x2)) & 31) as i32))));
	let t2 = splat(15u32);
	let t3 = and_r(t1, t2);
	res = t3;
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b49_lai168sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b55_lai168s_p(l, lid0, live, x0, x1b, x1i, 40u32);
	let t1 = mul_r(x3, t0);
	let t2 = b56_lai168s_p(l, lid0, live, x0, x1b, x1i, 0u32);
	let t3 = add_r(t1, t2);
	x4 = t3;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t4 = b55_lai168s_p(l, lid0, live, x0, x1b, x1i, 4u32);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(((10u32) & 31) as i32)));
	let t6 = sub_r(t4, t5);
	let t7 = b45_ls_p(l, lid0, live, t6, 1024u32);
	x5 = t7;
	let t8 = b56_lai168s_p(l, lid0, live, x0, x1b, x1i, x2);
	let t9 = mul_r(x5, t8);
	let t10 = add_r(x4, t9);
	res = t10;
	return res;
}

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b50_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u64 {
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
unsafe fn b50_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b51_lai168lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b58_llls_p(l, lid0, live, x0, x2, x3, x4);
	res = t0;
	return res;
}

/// `clif_f16_side`.
#[inline]
unsafe fn b52_lssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: *const u8, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t0 = b55_lss_p(l, lid0, live, x0, x1, (44u32).wrapping_add((4u32).wrapping_mul(x2)));
	x4 = t0;
	let t1 = b55_lss_p(l, lid0, live, x0, x1, (60u32).wrapping_add((4u32).wrapping_mul(x2)));
	x5 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x6 = t2;
	let t3 = splat(4u32);
	let t4 = mul_r(x6, t3);
	let t5 = b59_lssls_p(l, lid0, live, x0, x1, x5, t4, 4u32);
	let t6: [uint32x4_t; 8] = lo(t5);
	x7 = t6;
	let t7 = mul_r(x6, t3);
	let t8 = add_r(t7, t3);
	let t9 = b59_lssls_p(l, lid0, live, x0, x1, x5, t8, 4u32);
	let t10: [uint32x4_t; 8] = lo(t9);
	x8 = t10;
	let t11 = b55_lss_p(l, lid0, live, x0, x1, 4u32);
	x9 = ((t11).wrapping_add(255u32)).wrapping_shr((8u32) as u32);
	let t12 = mul_r(x6, t3);
	let t13 = splat(x9);
	let t14 = sub_r(t13, t12);
	let t15 = b60_sl_p(l, lid0, live, 4u32, t14);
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
		let t29 = b61_ll_p(l, lid0, t23, t28, x8);
		let t30 = b59_lssls_p(l, lid0, t23, x0, x1, x4, t29, 2u32);
		let t31: [uint32x4_t; 8] = lo(t30);
		t21 = bsl_r(t23, t31, t21);
	}
	x12 = t21;
	let t32 = splat(2u32);
	let t33 = mul_r(t32, x11);
	let t34 = add_r(x7, t33);
	let t35 = b61_ll_p(l, lid0, live, t34, x8);
	let t36 = b59_lssls_p(l, lid0, live, x0, x1, x4, t35, 2u32);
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
		let t52 = b61_ll_p(l, lid0, t49, t51, x8);
		let t53 = b59_lssls_p(l, lid0, t49, x0, x1, x4, t52, 8u32);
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
		let t114 = b62_l_p(l, lid0, t49, t94);
		let t115 = add_r(x18, t114);
		x18 = bsl_r(t49, t115, x18);
		let t116 = and_r(t49, live);
		let t117 = add_r(x19, t92);
		x19 = t117;
	}
	x12 = x18;
	let t118 = b55_lss_p(l, lid0, live, x0, x1, 16u32);
	x24 = (((t118).wrapping_shr((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) as u32)) & (15u32));
	let t119 = splat(1u32);
	let t120 = sub_r(x10, t119);
	let t121 = mul_r(t32, t120);
	let t122 = add_r(x7, t121);
	let t123 = b61_ll_p(l, lid0, live, t122, x8);
	let t124 = b59_lssls_p(l, lid0, live, x0, x1, x4, t123, 2u32);
	let t125: [uint32x4_t; 8] = lo(t124);
	x25 = t125;
	let t126 = add_r(x14, x25);
	let t127 = splat(x24);
	let t128 = mul_r(x12, t127);
	let t129 = add_r(t126, t128);
	let t130 = b61_ll_p(l, lid0, live, t129, x8);
	x26 = t130;
	let t131 = b59_lssls_p(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t132 = b50_s_p(l, lid0, live, x24);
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
unsafe fn b52_lai168sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t0 = b55_lai168s_p(l, lid0, live, x0, x1b, x1i, (44u32).wrapping_add((4u32).wrapping_mul(x2)));
	x4 = t0;
	let t1 = b55_lai168s_p(l, lid0, live, x0, x1b, x1i, (60u32).wrapping_add((4u32).wrapping_mul(x2)));
	x5 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x6 = t2;
	let t3 = splat(4u32);
	let t4 = mul_r(x6, t3);
	let t5 = b51_lai168lls_p(l, lid0, live, x0, x1b, x1i, x5, t4, 4u32);
	let t6: [uint32x4_t; 8] = lo(t5);
	x7 = t6;
	let t7 = mul_r(x6, t3);
	let t8 = add_r(t7, t3);
	let t9 = b51_lai168lls_p(l, lid0, live, x0, x1b, x1i, x5, t8, 4u32);
	let t10: [uint32x4_t; 8] = lo(t9);
	x8 = t10;
	let t11 = b55_lai168s_p(l, lid0, live, x0, x1b, x1i, 4u32);
	let t12 = splat(255u32);
	let t13 = add_r(t11, t12);
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t13[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	x9 = t14;
	let t15 = mul_r(x6, t3);
	let t16 = sub_r(x9, t15);
	let t17 = b60_sl_p(l, lid0, live, 4u32, t16);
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
		let t31 = b61_ll_p(l, lid0, t25, t30, x8);
		let t32 = b51_lai168lls_p(l, lid0, t25, x0, x1b, x1i, x4, t31, 2u32);
		let t33: [uint32x4_t; 8] = lo(t32);
		t23 = bsl_r(t25, t33, t23);
	}
	x12 = t23;
	let t34 = splat(2u32);
	let t35 = mul_r(t34, x11);
	let t36 = add_r(x7, t35);
	let t37 = b61_ll_p(l, lid0, live, t36, x8);
	let t38 = b51_lai168lls_p(l, lid0, live, x0, x1b, x1i, x4, t37, 2u32);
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
		let t53 = b61_ll_p(l, lid0, t50, t52, x8);
		let t54 = b51_lai168lls_p(l, lid0, t50, x0, x1b, x1i, x4, t53, 8u32);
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
		let t115 = b62_l_p(l, lid0, t50, t95);
		let t116 = add_r(x18, t115);
		x18 = bsl_r(t50, t116, x18);
		let t117 = and_r(t50, live);
		let t118 = add_r(x19, t93);
		x19 = t118;
	}
	x12 = x18;
	let t119 = b55_lai168s_p(l, lid0, live, x0, x1b, x1i, 16u32);
	let t120: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t119[r], vnegq_s32(vdupq_n_s32(((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) & 31) as i32))));
	let t121 = splat(15u32);
	let t122 = and_r(t120, t121);
	x24 = t122;
	let t123 = splat(1u32);
	let t124 = sub_r(x10, t123);
	let t125 = mul_r(t34, t124);
	let t126 = add_r(x7, t125);
	let t127 = b61_ll_p(l, lid0, live, t126, x8);
	let t128 = b51_lai168lls_p(l, lid0, live, x0, x1b, x1i, x4, t127, 2u32);
	let t129: [uint32x4_t; 8] = lo(t128);
	x25 = t129;
	let t130 = add_r(x14, x25);
	let t131 = mul_r(x12, x24);
	let t132 = add_r(t130, t131);
	let t133 = b61_ll_p(l, lid0, live, t132, x8);
	x26 = t133;
	let t134 = b51_lai168lls_p(l, lid0, live, x0, x1b, x1i, x4, x26, 8u32);
	let t135 = b50_l_p(l, lid0, live, x24);
	let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t134[r], t135[r]));
	let t137: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t134[(r + 8)], t135[(r + 8)]));
	let t138 = cat_w(t136, t137);
	res = t138;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b53_lai168lis_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: u32, x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b63_llis_p(l, lid0, live, x0, x2, x3, x4);
	res = t0;
	return res;
}


/// `clif_f16_column`.
#[inline(always)]
unsafe fn b54_lai168ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32, x3: u32) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b55_lai168s_p(l, lid0, live, x0, x1b, x1i, 40u32);
	let t1 = splat(x3);
	let t2 = mul_r(t1, t0);
	let t3 = b56_lai168s_p(l, lid0, live, x0, x1b, x1i, 0u32);
	let t4 = add_r(t2, t3);
	x4 = t4;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t5 = b55_lai168s_p(l, lid0, live, x0, x1b, x1i, 4u32);
	let t6 = splat((x3).wrapping_shl((10u32) as u32));
	let t7 = sub_r(t5, t6);
	let t8 = b45_ls_p(l, lid0, live, t7, 1024u32);
	x5 = t8;
	let t9 = b56_lai168s_p(l, lid0, live, x0, x1b, x1i, x2);
	let t10 = mul_r(x5, t9);
	let t11 = add_r(x4, t10);
	res = t11;
	return res;
}


/// `clif_f16_view`.
#[inline(always)]
unsafe fn b55_lss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x1.wrapping_add(((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b55_lai168s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x1b).wrapping_add((((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t1, 168);
	res = t2;
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b56_lai168s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b55_lai168s_p(l, lid0, live, x0, x1b, x1i, (20u32).wrapping_add((4u32).wrapping_mul(x2)));
	res = t0;
	return res;
}


/// `clif_t_ld`.
#[inline(always)]
unsafe fn b58_llls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add_r(x1, x2);
	let t1 = clt_r(t0, x1);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t1[r]));
	let t3 = cat_w(lo(t0), t2);
	let t4 = b65_lls_p(l, lid0, live, x0, t3, x3);
	x4 = t4;
	let t5: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t5 = x4;
	} else {
		let t6 = b66_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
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

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b59_lssls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b67_lsls_p(l, lid0, live, x0, x2, x3, x4);
	res = t0;
	return res;
}


/// `ukl_min`.
#[inline(always)]
unsafe fn b60_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

/// `ukl_min`.
#[inline(always)]
unsafe fn b61_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

/// `ukl_popcount64`.
#[inline(always)]
unsafe fn b62_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[(r + 8)]))))));
	res = t0;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b63_llis_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32, x3: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x2);
	let t1 = add_r(x1, t0);
	let t2 = clt_r(t1, x1);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t2[r]));
	let t4 = cat_w(lo(t1), t3);
	let t5 = b65_lls_p(l, lid0, live, x0, t4, x3);
	x4 = t5;
	let t6: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t6 = x4;
	} else {
		let t7 = b66_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
		let t8: u64 = t7;
		let t9 = splat((t8) as u32);
		let t10 = splat(((t8) >> 32) as u32);
		let t11 = and_r(lo(x4), t9);
		let t12 = and_r(hi(x4), t10);
		let t13 = cat_w(t11, t12);
		t6 = t13;
	}
	res = t6;
	return res;
}



/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b65_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 16] {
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
unsafe fn b65_lal1s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 16] {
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
unsafe fn b66_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u64 {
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
unsafe fn b67_lsls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b65_lal1s_p(l, lid0, live, x0, ((((x1) as u64)) as usize as *const u8), x2, x3);
	x4 = t0;
	let t1: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t1 = x4;
	} else {
		let t2 = b66_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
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
pub unsafe fn k0_pass_docs_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "k0_pass_docs: a group of one SIMD group (32 threads)");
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
	let mut t1814: bool = !(arg6).is_null();
	if t1814 {
		let mut t1815: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t1815 {
			t1815 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t1816: bool = t1815;
		if !t1816 {
			t1816 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t1814 = t1816;
	}
	if t1814 {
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
