//! `k0_pass_scan` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `k0_pass_scan_inner`.
#[inline]
unsafe fn b0_r0r1r2sr4r5r8o8sis_f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24: [[uint32x4_t; 16]; 25] = [[Z; 16]; 25];
	let mut x28 = [[0u8; 136]; 32];
	let mut x29: [[uint32x4_t; 8]; 8] = [[Z; 8]; 8];
	let mut x11 = [Z; 8];
	let mut x12: u32 = 0;
	let mut x13 = [Z; 8];
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20 = [Z; 16];
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23 = [Z; 16];
	let mut x25 = [Z; 8];
	let mut x26 = [Z; 8];
	let mut x27 = [Z; 8];
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34 = [Z; 8];
	let mut x36 = [Z; 8];
	let mut x37: u32 = 0;
	let mut x38 = [Z; 8];
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x35_0 = [Z; 8];
	let mut x35_4 = [Z; 8];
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
	let t31 = b7_ss_f(l, lid0, x15, x18);
	x19 = t31;
	let t32 = splat64(9223372036854775807u64);
	x20 = t32;
	x21 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x21) < (x19))) { break; }
		x22 = x9.wrapping_add(x21);
		let t33 = iota(x22);
		let t34 = splat(x19);
		let t35 = clt_r(t33, t34);
		let mut t36: [uint32x4_t; 8] = t35;
		if any(&t35) {
			let t37 = b8_s_p(l, lid0, t35, x18);
			let t38: [uint32x4_t; 8];
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x22.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(t37)) as u64) + 31 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t35) {
				let t39 = (x15 as *const u8).add(((x22.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(t37)) as usize) * 1);
				let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vld1q_u32((t39 as *const u32).add(4 * r)));
				t38 = t40;
			} else {
				let mut t41 = [Z; 8];
				if ((x22.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(t37)) as u64) + 31 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t35) {
					let t42 = (x15 as *const u8).add(((x22.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(t37)) as usize) * 1);
					let t43 = ((8u32.wrapping_mul(4u32)) as usize) * 1;
					t41 = ldj_u32(|j| t42.add(j * t43) as *const u8);
				} else {
					let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x22.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(t37)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
					let t45 = ix_on(t35, t44);
					let t46 = ld_u32(x15 as *const u8, t45, 1);
					t41 = t46;
				}
				t38 = t41;
			}
			let t47 = splat(4294967295u32);
			let t48 = ceq_r(t38, t47);
			t36 = bsl_r(t35, t48, t36);
		}
		let mut t49 = [Z; 16];
		let t50 = mvn_r(t36);
		{
			let t51 = cat_w(lo(t33), [Z; 8]);
			t49 = bsl_w(t36, t51, t49);
		}
		{
			let t52 = splat64(9223372036854775807u64);
			t49 = bsl_w(t50, t52, t49);
		}
		x23 = t49;
		let t53 = b9_slisr8_f(l, lid0, 1u32, x23, x9, x10, arg8);
		x23 = t53;
		let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(x23[r], x23[(r + 8)], x20[r], x20[(r + 8)]));
		let mut t55 = [Z; 16];
		let t56 = mvn_r(t54);
		{
			t55 = bsl_w(t54, x23, t55);
		}
		{
			t55 = bsl_w(t56, x20, t55);
		}
		x20 = t55;
		x21 = (x21).wrapping_add(x10);
	}
	let t57: u64 = 9223372036854775807u64;
	let t58 = splat((t57) as u32);
	let t59 = splat(((t57) >> 32) as u32);
	let t60 = eq64_r(lo(x20), hi(x20), t58, t59);
	let t61 = mvn_r(t60);
	if any(&t61) {
		let t62 = iota(x9);
		let t63 = cne_r(t62, t0);
		let t64 = and_r(t61, t63);
		{
			live = bic_r(live, t64);
		}
		let t65 = and_r(t61, live);
		if any(&t65) {
			let t66 = splat(4294967295u32);
			x26 = t66;
			let t67: [uint32x4_t; 8] = lo(x20);
			let t68 = b10_r0r1r2lq25x8p7_p(l, lid0, t65, arg0, arg1, arg2, t67, &mut x24, &mut x25);
			x27 = t68;
			let t69 = words8(t65);
			for j in 0..32 { if t69[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
			let t70 = words8(t65);
			for j in 0..32 { if t70[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t71 = iota(0u32);
			let t72 = words8(t71);
			stj_u32(t65, t0, |j| ((x28.as_mut_ptr() as *const u8) as *mut u8).add(t72[j] as usize * 136));
			let t73 = words8(t65);
			for j in 0..32 { if t73[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t74 = words8(t71);
			stj_u32(t65, t0, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t74[j] as usize * 136));
			let t75 = words8(t65);
			for j in 0..32 { if t75[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
			let t76 = splat64(0u64);
			let t77 = words8(t71);
			stj_u64(t65, t76, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t77[j] as usize * 136));
			let t78 = splat(if ((0i32) != 0) { 1 } else { 0 });
			let t79 = words8(t71);
			stj_u8(t65, t78, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t79[j] as usize * 136));
			let t80 = splat(((0i32) as u32));
			let t81 = words8(t71);
			stj_u32(t65, t80, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t81[j] as usize * 136));
			let t82 = (x28.as_mut_ptr() as *const u8);
			let t83 = b11_q25x8ai136lp7_p(l, lid0, t65, &mut x24, t82, 0u32, x27, &mut x26);
			let t84 = bits(&t65);
			if t84 != 0 {
			    let j = 31 - t84.leading_zeros() as usize;
			    (x15.wrapping_add(328u64 as usize) as *mut u32).write_unaligned(words8(t83)[j]);
			}
			let t85 = words8(x26);
			let t86 = bits(&t65);
			if t86 != 0 { let j = 31 - t86.leading_zeros() as usize; (x15.wrapping_add(320u64 as usize) as *mut u64).write_unaligned((((t85[j]) as usize).wrapping_mul(1) as u64)); }
			let t87 = bits(&t65);
			if t87 != 0 {
			    let j = 31 - t87.leading_zeros() as usize;
			    (x15.wrapping_add(332u64 as usize) as *mut u32).write_unaligned(words8(x25)[j]);
			}
			let t88 = words16(x24[21]);
			let t89 = bits(&t65);
			if t89 != 0 { let j = 31 - t89.leading_zeros() as usize; (x15.wrapping_add(344u64 as usize) as *mut i64).write_unaligned((((t88[32 + j] as u64) << 32 | t88[j] as u64) as i64)); }
			live = bic_r(live, t65);
		}
	}
	if any(&live) {
		x30 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x30) < (8u32))) { break; }
			let t90 = ((((x30) as u64)).wrapping_mul(4u64)) as usize / 4;
			x29[t90] = bsl_r(live, t0, x29[t90]);
			let t91 = x30;
			x30 = (x30).wrapping_add(1u32);
		}
		x31 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x31) < (x19))) { break; }
			x32 = x9.wrapping_add(x31);
			x33 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x33) < (8u32))) { break; }
				let t92 = iota(x32);
				let t93 = splat(x19);
				let t94 = clt_r(t92, t93);
				let mut t95 = [Z; 8];
				let t96 = and_r(live, t94);
				let t97 = bic_r(live, t94);
				if any(&t96) {
					let t98 = b8_s_p(l, lid0, t96, x18);
					let t99: [uint32x4_t; 8];
					if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32).wrapping_add(t98)) as u64) + 31 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t96) {
						let t100 = (x15 as *const u8).add(((x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32).wrapping_add(t98)) as usize) * 1);
						let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vld1q_u32((t100 as *const u32).add(4 * r)));
						t99 = t101;
					} else {
						let mut t102 = [Z; 8];
						if ((x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32).wrapping_add(t98)) as u64) + 31 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t96) {
							let t103 = (x15 as *const u8).add(((x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32).wrapping_add(t98)) as usize) * 1);
							let t104 = ((8u32.wrapping_mul(4u32)) as usize) * 1;
							t102 = ldj_u32(|j| t103.add(j * t104) as *const u8);
						} else {
							let t105: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32).wrapping_add(t98)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
							let t106 = ix_on(t96, t105);
							let t107 = ld_u32(x15 as *const u8, t106, 1);
							t102 = t107;
						}
						t99 = t102;
					}
					t95 = bsl_r(t96, t99, t95);
				}
				{
					t95 = bsl_r(t97, t0, t95);
				}
				x34 = t95;
				let t108 = b12_lisr8_p(l, lid0, live, x34, x9, x10, arg8);
				let t109 = iota(0u32);
				let t110 = ix_on(live, t109);
				let t111 = ld_u32((t108.as_ptr() as *const u8) as *const u8, t110, 8);
				x35_0 = t111;
				let t112 = ix_on(live, t109);
				let t113 = ld_u32((t108.as_ptr() as *const u8).wrapping_add(4) as *const u8, t112, 8);
				x35_4 = t113;
				let t114 = splat(x19);
				let t115 = clt_r(t92, t114);
				let t116 = and_r(live, t115);
				{
					let t117 = ((((x33) as u64)).wrapping_mul(4u64)) as usize / 4;
					let t118 = add_r(x29[t117], x35_0);
					let t119 = b8_s_p(l, lid0, t116, x18);
					let t120: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32).wrapping_add(t119)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
					let t121 = words8(t120);
					stj_u32(t116, t118, |j| (x15 as *mut u8).add(t121[j] as usize * 1));
				}
				let t122 = ((((x33) as u64)).wrapping_mul(4u64)) as usize / 4;
				let t123 = add_r(x29[t122], x35_4);
				x29[t122] = bsl_r(live, t123, x29[t122]);
				let t124 = x33;
				x33 = (x33).wrapping_add(1u32);
			}
			x31 = (x31).wrapping_add(x10);
		}
		let t125 = iota(x9);
		let t126 = ceq_r(t125, t0);
		let t127 = and_r(live, t126);
		{
			x36 = t0;
			x37 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x37) < (8u32))) { break; }
				let t128 = ((((x37) as u64)).wrapping_mul(4u64)) as usize / 4;
				let t129 = ceq_r(x29[t128], t0);
				let mut t130 = [Z; 8];
				let t131 = and_r(t127, t129);
				let t132 = bic_r(t127, t129);
				{
					t130 = bsl_r(t131, t0, t130);
				}
				if any(&t132) {
					let t133 = b4_r0s_p(l, lid0, t132, arg0, (arg1.wrapping_add(((((4u32).wrapping_add(x37)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t134 = ((((x37) as u64)).wrapping_mul(4u64)) as usize / 4;
					let t135 = b13_sl_p(l, lid0, t132, t133, x29[t134]);
					t130 = bsl_r(t132, t135, t130);
				}
				x38 = bsl_r(t127, t130, x38);
				let t136 = bits(&t127);
				if t136 != 0 {
				    let j = 31 - t136.leading_zeros() as usize;
				    (arg8_x7.wrapping_add((((x37) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x38)[j]);
				}
				let t137 = splat(4294967295u32);
				let t138 = ceq_r(x38, t137);
				let mut t139 = [Z; 8];
				let t140 = and_r(t127, t138);
				let t141 = bic_r(t127, t138);
				{
					t139 = bsl_r(t140, t137, t139);
				}
				{
					let t142 = ((((x37) as u64)).wrapping_mul(4u64)) as usize / 4;
					let t143 = add_r(x38, x29[t142]);
					t139 = bsl_r(t141, t143, t139);
				}
				let t144 = bits(&t127);
				if t144 != 0 {
				    let j = 31 - t144.leading_zeros() as usize;
				    (x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x37))) as u64) as usize) as *mut u32).write_unaligned(words8(t139)[j]);
				}
				let t145 = ceq_r(x38, t137);
				let mut t146 = [Z; 8];
				let t147 = and_r(t127, t145);
				let t148 = bic_r(t127, t145);
				{
					t146 = bsl_r(t147, t0, t146);
				}
				{
					let t149 = ((((x37) as u64)).wrapping_mul(4u64)) as usize / 4;
					t146 = bsl_r(t148, x29[t149], t146);
				}
				let t150 = add_r(x36, t146);
				x36 = t150;
				let t151 = x37;
				x37 = (x37).wrapping_add(1u32);
			}
			let t152 = words8(x36);
			let t153 = bits(&t127);
			if t153 != 0 { let j = 31 - t153.leading_zeros() as usize; (x15.wrapping_add(336u64 as usize) as *mut u64).write_unaligned((((t152[j]) as usize).wrapping_mul(1) as u64)); }
		}
		b3__p(l, lid0, live);
		x39 = x9;
		let mut t154 = live;
		loop {
			// Lanes part: each its own rounds.
			let t155 = iota(x39);
			let t156 = splat(x19);
			let t157 = clt_r(t155, t156);
			t154 = and_r(t154, t157);
			if !(any(&t154)) { break; }
			x40 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x40) < (8u32))) { break; }
				let t158: [uint32x4_t; 8];
				if (((arg8_x7.wrapping_add((((x40) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					let t159 = splat(4294967295u32);
					t158 = t159;
				} else {
					let t160 = b8_s_p(l, lid0, t154, x18);
					let t161: [uint32x4_t; 8];
					if (8u32.wrapping_mul(4u32)) == 4u32 && ((x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32).wrapping_add(t160)) as u64) + 31 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t154) {
						let t162 = (x15 as *const u8).add(((x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32).wrapping_add(t160)) as usize) * 1);
						let t163: [uint32x4_t; 8] = core::array::from_fn(|r| vld1q_u32((t162 as *const u32).add(4 * r)));
						t161 = t163;
					} else {
						let mut t164 = [Z; 8];
						if ((x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32).wrapping_add(t160)) as u64) + 31 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t154) {
							let t165 = (x15 as *const u8).add(((x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32).wrapping_add(t160)) as usize) * 1);
							let t166 = ((8u32.wrapping_mul(4u32)) as usize) * 1;
							t164 = ldj_u32(|j| t165.add(j * t166) as *const u8);
						} else {
							let t167: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32).wrapping_add(t160)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
							let t168 = ix_on(t154, t167);
							let t169 = ld_u32(x15 as *const u8, t168, 1);
							t164 = t169;
						}
						t161 = t164;
					}
					let t170 = splat((arg8_x7.wrapping_add((((x40) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t171 = add_r(t170, t161);
					t158 = t171;
				}
				let t172 = b8_s_p(l, lid0, t154, x18);
				let t173: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32).wrapping_add(t172)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
				let t174 = words8(t173);
				stj_u32(t154, t158, |j| (x15 as *mut u8).add(t174[j] as usize * 1));
				let t175 = x40;
				x40 = (x40).wrapping_add(1u32);
			}
			let t176 = and_r(t154, live);
			x39 = x39.wrapping_add(x10);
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
	let t0 = b14_r5s_f(l, lid0, arg5, x1);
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

/// `blk`.
#[inline(always)]
unsafe fn b4_r0s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = b15_r0s_p(l, lid0, live, arg0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b4_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	let t0 = b15_r0s_f(l, lid0, arg0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `k0_docs`.
#[inline(always)]
unsafe fn b5_r0r2_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg2: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = b4_r0s_p(l, lid0, live, arg0, (((arg2 as *const u64).read_unaligned()) as u32));
	res = t0;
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
unsafe fn b6_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (((x0.wrapping_add(328u64 as usize) as *const u64).read_unaligned()) as u32);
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

/// `k0_total`.
#[inline(always)]
unsafe fn b7_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((((400u32).wrapping_add((4u32).wrapping_mul(x1))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `k0_total`.
#[inline(always)]
unsafe fn b7_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add((((400u32).wrapping_add((4u32).wrapping_mul(x1))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `k0_places`.
#[inline(always)]
unsafe fn b8_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (400u32).wrapping_add((4u32).wrapping_mul((x0).wrapping_add(1u32)));
	return res;
}

/// `ukl_tg_reduce64`.
#[inline(always)]
unsafe fn b9_slisr8_f(l: &Launch, lid0: u32, x0: u32, mut x1: [uint32x4_t; 16], x2: u32, x3: u32, arg8: *const u8) -> [uint32x4_t; 16] {
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = iota(x2);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t0[r], vdupq_n_u32(31u32)));
	x5 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vdupq_n_s32(-5)));
	x6 = t2;
	x7 = (x3).checked_div(32u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x8) < (32u32))) { break; }
		let t3 = b17_ls_f(l, lid0, x1, x8);
		let t4 = b16_sll_f(l, lid0, x0, x1, t3);
		x1 = t4;
		x8 = (x8).wrapping_shl((1u32) as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	let t5 = [Z; 8];
	let t6 = ceq_r(x5, t5);
	{
		let t7: [uint32x4_t; 8] = lo(x1);
		let t8 = splat(2u32);
		let t9 = mul_r(t8, x6);
		let t10 = words8(t9);
		stj_u32(t6, t7, |j| (arg8 as *mut u32).add(t10[j] as usize) as *mut u8);
		let t11: [uint32x4_t; 8] = hi(x1);
		let t12 = mul_r(t8, x6);
		let t13 = splat(1u32);
		let t14 = add_r(t12, t13);
		let t15 = words8(t14);
		stj_u32(t6, t11, |j| (arg8 as *mut u32).add(t15[j] as usize) as *mut u8);
	}
	b3__f(l, lid0);
	x9 = ((((((arg8.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)));
	x10 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x10) < (x7))) { break; }
		let t16 = b18_sss_f(l, lid0, x0, x9, ((((((arg8.wrapping_add((((((2u32).wrapping_mul(x10)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8.wrapping_add(((((2u32).wrapping_mul(x10)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64))));
		x9 = t16;
		let t17 = x10;
		x10 = (x10).wrapping_add(1u32);
	}
	b3__f(l, lid0);
	let t18 = splat64(x9);
	res = t18;
	return res;
}

/// `k0_item`.
#[inline(always)]
unsafe fn b10_r0r1r2lq25x8p7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: [uint32x4_t; 8], x4: &mut [[uint32x4_t; 16]; 25], x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b4_r0s_p(l, lid0, live, arg0, (arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = t0;
	let t1 = b5_r0r2_p(l, lid0, live, arg0, arg2);
	x7 = t1;
	let t2 = b4_r0s_p(l, lid0, live, arg0, (arg1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = t2;
	let t3 = b6_s_p(l, lid0, live, x7);
	x9 = t3;
	let t4 = b8_s_p(l, lid0, live, x9);
	let t5 = b7_ss_p(l, lid0, live, x6, x9);
	let t6 = splat(2u32);
	let t7 = mul_r(t6, x3);
	let t8 = [Z; 8];
	let t9 = add_r(t7, t8);
	let t10 = splat(4u32);
	let t11 = mul_r(t10, t9);
	let t12 = splat((t4).wrapping_add((32u32).wrapping_mul(t5)));
	let t13 = add_r(t12, t11);
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x6 as *const u8, t14, 1);
	(*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t15, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t16 = b19_r0ssl_p(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t17 = iota(0u32);
	let t18 = ix_on(live, t17);
	let t19 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t18, 168);
	(*x4)[0] = bsl_w(live, t19, (*x4)[0]);
	let t20 = ix_on(live, t17);
	let t21 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(8) as *const u8, t20, 168);
	(*x4)[1] = bsl_w(live, t21, (*x4)[1]);
	let t22 = ix_on(live, t17);
	let t23 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t22, 168);
	(*x4)[2] = bsl_w(live, t23, (*x4)[2]);
	let t24 = ix_on(live, t17);
	let t25 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(24) as *const u8, t24, 168);
	(*x4)[3] = bsl_w(live, t25, (*x4)[3]);
	let t26 = ix_on(live, t17);
	let t27 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(32) as *const u8, t26, 168);
	(*x4)[4] = bsl_w(live, t27, (*x4)[4]);
	let t28 = ix_on(live, t17);
	let t29 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(40) as *const u8, t28, 168);
	(*x4)[5] = bsl_w(live, t29, (*x4)[5]);
	let t30 = ix_on(live, t17);
	let t31 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(48) as *const u8, t30, 168);
	(*x4)[6] = bsl_w(live, t31, (*x4)[6]);
	let t32 = ix_on(live, t17);
	let t33 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(56) as *const u8, t32, 168);
	(*x4)[7] = bsl_w(live, t33, (*x4)[7]);
	let t34 = ix_on(live, t17);
	let t35 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(64) as *const u8, t34, 168);
	(*x4)[8] = bsl_w(live, t35, (*x4)[8]);
	let t36 = ix_on(live, t17);
	let t37 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(72) as *const u8, t36, 168);
	(*x4)[9] = bsl_w(live, t37, (*x4)[9]);
	let t38 = ix_on(live, t17);
	let t39 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(80) as *const u8, t38, 168);
	(*x4)[10] = bsl_w(live, t39, (*x4)[10]);
	let t40 = ix_on(live, t17);
	let t41 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(88) as *const u8, t40, 168);
	(*x4)[11] = bsl_w(live, t41, (*x4)[11]);
	let t42 = ix_on(live, t17);
	let t43 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(96) as *const u8, t42, 168);
	(*x4)[12] = bsl_w(live, t43, (*x4)[12]);
	let t44 = ix_on(live, t17);
	let t45 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(104) as *const u8, t44, 168);
	(*x4)[13] = bsl_w(live, t45, (*x4)[13]);
	let t46 = ix_on(live, t17);
	let t47 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(112) as *const u8, t46, 168);
	(*x4)[14] = bsl_w(live, t47, (*x4)[14]);
	let t48 = ix_on(live, t17);
	let t49 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(120) as *const u8, t48, 168);
	(*x4)[15] = bsl_w(live, t49, (*x4)[15]);
	let t50 = ix_on(live, t17);
	let t51 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(128) as *const u8, t50, 168);
	(*x4)[16] = bsl_w(live, t51, (*x4)[16]);
	let t52 = ix_on(live, t17);
	let t53 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(136) as *const u8, t52, 168);
	(*x4)[17] = bsl_w(live, t53, (*x4)[17]);
	let t54 = ix_on(live, t17);
	let t55 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(144) as *const u8, t54, 168);
	(*x4)[18] = bsl_w(live, t55, (*x4)[18]);
	let t56 = ix_on(live, t17);
	let t57 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(152) as *const u8, t56, 168);
	(*x4)[19] = bsl_w(live, t57, (*x4)[19]);
	let t58 = ix_on(live, t17);
	let t59 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(160) as *const u8, t58, 168);
	(*x4)[20] = bsl_w(live, t59, (*x4)[20]);
	let t60 = b20_sl_p(l, lid0, live, x7, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	(*x4)[21] = bsl_w(live, t60, (*x4)[21]);
	let t61 = splat64((((((x6.wrapping_add(384u64 as usize) as *const u32).read_unaligned()) as i64)) as u64));
	(*x4)[22] = bsl_w(live, t61, (*x4)[22]);
	let t62 = splat64((((((x6.wrapping_add(388u64 as usize) as *const u32).read_unaligned()) as i64)) as u64));
	(*x4)[23] = bsl_w(live, t62, (*x4)[23]);
	let t63 = splat64((((((x6.wrapping_add(392u64 as usize) as *const u32).read_unaligned()) as i64)) as u64));
	(*x4)[24] = bsl_w(live, t63, (*x4)[24]);
	let t64 = b8_s_p(l, lid0, live, x9);
	let t65 = b7_ss_p(l, lid0, live, x6, x9);
	let t66 = mul_r(t6, x3);
	let t67 = splat(1u32);
	let t68 = add_r(t66, t67);
	let t69 = mul_r(t10, t68);
	let t70 = splat((t64).wrapping_add((32u32).wrapping_mul(t65)));
	let t71 = add_r(t70, t69);
	let t72 = ix_on(live, t71);
	let t73 = ld_u32(x6 as *const u8, t72, 1);
	res = t73;
	return res;
}

/// `k0_walk`.
#[inline]
unsafe fn b11_q25x8ai136lp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x10 = [[0u8; 24]; 32];
	let mut x21 = [[0u8; 48]; 32];
	let mut x24 = [[0u8; 48]; 32];
	let mut x4: *const u8 = core::ptr::null();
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
	let t0 = b21_q25x8l_p(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2 = cne_r(t0, t1);
	let t3 = and_r(live, t2);
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t4, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t5 = splat(4u32);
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
		let t7 = splat(4294967295u32);
		x5 = t7;
		let t8 = [Z; 8];
		x6 = t8;
		let t9 = b22_q25x8l_p(l, lid0, live, &mut (*x0), x2);
		x7 = t9;
		let mut t10 = live;
		loop {
			// Lanes part: each its own rounds.
			let t11 = cne_r(x7, t7);
			t10 = and_r(t10, t11);
			if !(any(&t10)) { break; }
			let t12 = b23_q25x8l_p(l, lid0, t10, &mut (*x0), x7);
			let t13 = splat(26u32);
			let t14 = ceq_r(t12, t13);
			let t15 = and_r(t10, t14);
			{
				let t16 = ceq_r(x6, t8);
				let mut t17 = [Z; 8];
				let t18 = and_r(t15, t16);
				let t19 = bic_r(t15, t16);
				{
					t17 = bsl_r(t18, x7, t17);
				}
				{
					t17 = bsl_r(t19, x5, t17);
				}
				x5 = bsl_r(t15, t17, x5);
				let t20 = x6;
				x6 = sub_r(x6, t15);
			}
			let t21 = and_r(t10, live);
			let t22 = b24_q25x8ll_p(l, lid0, t21, &mut (*x0), x2, x7);
			x7 = t22;
		}
		let t23 = splat(1u32);
		let t24 = cne_r(x6, t23);
		let t25 = and_r(live, t24);
		if any(&t25) {
			let mut t26 = t25;
			loop {
				(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t26, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t27 = splat(5u32);
				res = bsl_r(t26, t27, res);
				live = bic_r(live, t26);
				t26 = and_r(t26, live);
				if any(&t26) {
					let t28 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					t26 = and_r(t26, t28);
				}
				if !(any(&t26)) { break; }
			}
		}
		if any(&live) {
			let t29 = b25_q25x8ls_p(l, lid0, live, &mut (*x0), x5, 29u32);
			let t30 = cne_r(t29, t7);
			let t31 = and_r(live, t30);
			if any(&t31) {
				let mut t32 = t31;
				loop {
					(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t32, x5, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t33 = splat(6u32);
					res = bsl_r(t32, t33, res);
					live = bic_r(live, t32);
					t32 = and_r(t32, live);
					if any(&t32) {
						let t34 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						t32 = and_r(t32, t34);
					}
					if !(any(&t32)) { break; }
				}
			}
			if any(&live) {
				let t35 = b25_q25x8ls_p(l, lid0, live, &mut (*x0), x2, 28u32);
				let t36 = cne_r(t35, t7);
				let t37 = and_r(live, t36);
				if any(&t37) {
					let mut t38 = t37;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t38, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t39 = splat(7u32);
						res = bsl_r(t38, t39, res);
						live = bic_r(live, t38);
						t38 = and_r(t38, live);
						if any(&t38) {
							let t40 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t38 = and_r(t38, t40);
						}
						if !(any(&t38)) { break; }
					}
				}
				if any(&live) {
					let mut t41 = live;
					loop {
						let t42 = b26_q25x8lp8p7_p(l, lid0, t41, &mut (*x0), x5, &mut x8, &mut (*x3));
						x9 = t42;
						let t43 = cne_r(x9, t7);
						let t44 = and_r(t41, t43);
						{
							res = bsl_r(t44, x9, res);
							live = bic_r(live, t44);
						}
						t41 = and_r(t41, live);
						if any(&t41) {
							let t45 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t41 = and_r(t41, t45);
						}
						if !(any(&t41)) { break; }
					}
					if any(&live) {
						loop {
							let t46 = words8(live);
							for j in 0..32 { if t46[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t47 = iota(0u32);
							let t48 = words8(t47);
							stj_u64(live, (*x0)[21], |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t48[j] as usize * 24));
							let t49 = cat_w(lo(x2), [Z; 8]);
							let t50 = words8(t47);
							stj_u64(live, t49, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t50[j] as usize * 24));
							let t51 = words8(t47);
							stj_u64(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t51[j] as usize * 24));
							b27_ai136sai24_p(l, lid0, live, x1b, x1i, 0u32, (x10.as_mut_ptr() as *const u8), 0u32);
							if !(((0i32) != 0)) { break; }
						}
						let t52 = b25_q25x8ls_p(l, lid0, live, &mut (*x0), x5, 30u32);
						x11 = t52;
						let t53 = cne_r(x11, t7);
						let t54 = and_r(live, t53);
						if any(&t54) {
							let mut t55 = t54;
							loop {
								let t56 = ((-1i32) as i64);
								let t57 = b28_q25x8ai136lslp7_p(l, lid0, t55, &mut (*x0), x1b, x1i, x2, t56, x11, &mut (*x3));
								x12 = t57;
								let t58 = cne_r(x12, t7);
								let t59 = and_r(t55, t58);
								{
									res = bsl_r(t59, x12, res);
									live = bic_r(live, t59);
								}
								t55 = and_r(t55, live);
								if any(&t55) {
									let t60 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
									t55 = and_r(t55, t60);
								}
								if !(any(&t55)) { break; }
							}
						}
						if any(&live) {
							let t61 = b25_q25x8ls_p(l, lid0, live, &mut (*x0), x2, 27u32);
							x13 = t61;
							let t62 = ceq_r(x13, t7);
							let t63 = and_r(live, t62);
							{
								res = bsl_r(t63, t7, res);
								live = bic_r(live, t63);
							}
							if any(&live) {
								let t64 = b21_q25x8l_p(l, lid0, live, &mut (*x0), x13);
								let t65 = splat(23u32);
								let t66 = cne_r(t64, t65);
								let t67 = and_r(live, t66);
								if any(&t67) {
									let mut t68 = t67;
									loop {
										(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t68, x13, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
										let t69 = splat(8u32);
										res = bsl_r(t68, t69, res);
										live = bic_r(live, t68);
										t68 = and_r(t68, live);
										if any(&t68) {
											let t70 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
											t68 = and_r(t68, t70);
										}
										if !(any(&t68)) { break; }
									}
								}
								if any(&live) {
									let t71 = splat64(((0i64) as u64));
									x14 = t71;
									let t72 = b22_q25x8l_p(l, lid0, live, &mut (*x0), x13);
									x15 = t72;
									let mut t73 = live;
									loop {
										// Lanes part: each its own rounds.
										let t74 = cne_r(x15, t7);
										t73 = and_r(t73, t74);
										if !(any(&t73)) { break; }
										let mut t75 = [Z; 8];
										let t76 = b29_q25x8l_p(l, lid0, t73, &mut (*x0), x15);
										let t77 = mvn_r(t76);
										let t78 = and_r(t73, t77);
										if any(&t78) {
											t75 = orr_r(t75, t78);
										}
										let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t73[r], live[r]), t75[r]));
										if any(&t79) {
											let t80 = b21_q25x8l_p(l, lid0, t79, &mut (*x0), x15);
											x16 = t80;
											let t81 = splat(25u32);
											let t82 = ceq_r(x16, t81);
											let t83 = and_r(t79, t82);
											if any(&t83) {
												let mut t84 = t83;
												loop {
													let t85 = (*x0)[22];
													let t86 = b30_q25x8ai136llllp7_p(l, lid0, t84, &mut (*x0), x1b, x1i, x2, x14, t85, x15, &mut (*x3));
													x17 = t86;
													let t87 = cne_r(x17, t7);
													let t88 = and_r(t84, t87);
													{
														res = bsl_r(t88, x17, res);
														live = bic_r(live, t88);
													}
													t84 = and_r(t84, live);
													if any(&t84) {
														let t89 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
														t84 = and_r(t84, t89);
													}
													if !(any(&t84)) { break; }
												}
											}
											let t90 = bic_r(t79, t82);
											if any(&t90) {
												let t91 = splat(26u32);
												let t92 = ceq_r(x16, t91);
												let t93 = and_r(t90, t92);
												if any(&t93) {
													let t94 = b25_q25x8ls_p(l, lid0, t93, &mut (*x0), x15, 33u32);
													x18 = t94;
													let t95 = ceq_r(x18, t7);
													let t96 = and_r(t93, t95);
													if any(&t96) {
														let mut t97 = t96;
														loop {
															(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t97, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t98 = splat(9u32);
															res = bsl_r(t97, t98, res);
															live = bic_r(live, t97);
															t97 = and_r(t97, live);
															if any(&t97) {
																let t99 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																t97 = and_r(t97, t99);
															}
															if !(any(&t97)) { break; }
														}
													}
													let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t93[r], live[r]), t75[r]));
													if any(&t100) {
														let t101 = b21_q25x8l_p(l, lid0, t100, &mut (*x0), x18);
														let t102 = cne_r(t101, t81);
														let t103 = and_r(t100, t102);
														if any(&t103) {
															let mut t104 = t103;
															loop {
																(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t104, x18, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t105 = splat(10u32);
																res = bsl_r(t104, t105, res);
																live = bic_r(live, t104);
																t104 = and_r(t104, live);
																if any(&t104) {
																	let t106 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t104 = and_r(t104, t106);
																}
																if !(any(&t104)) { break; }
															}
														}
														let t107: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t100[r], live[r]), t75[r]));
														if any(&t107) {
															let mut t108 = t107;
															loop {
																let t109 = (*x0)[23];
																let t110 = b30_q25x8ai136llllp7_p(l, lid0, t108, &mut (*x0), x1b, x1i, x2, x14, t109, x18, &mut (*x3));
																x19 = t110;
																let t111 = cne_r(x19, t7);
																let t112 = and_r(t108, t111);
																{
																	res = bsl_r(t112, x19, res);
																	live = bic_r(live, t112);
																}
																t108 = and_r(t108, live);
																if any(&t108) {
																	let t113 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t108 = and_r(t108, t113);
																}
																if !(any(&t108)) { break; }
															}
														}
													}
												}
												let t114 = bic_r(t90, t92);
												if any(&t114) {
													let t115 = splat(27u32);
													let t116 = ceq_r(x16, t115);
													let t117 = and_r(t114, t116);
													if any(&t117) {
														let t118 = b25_q25x8ls_p(l, lid0, t117, &mut (*x0), x15, 35u32);
														x20 = t118;
														let t119 = ceq_r(x20, t7);
														let t120 = and_r(t117, t119);
														if any(&t120) {
															let mut t121 = t120;
															loop {
																(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t121, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t122 = splat(11u32);
																res = bsl_r(t121, t122, res);
																live = bic_r(live, t121);
																t121 = and_r(t121, live);
																if any(&t121) {
																	let t123 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t121 = and_r(t121, t123);
																}
																if !(any(&t121)) { break; }
															}
														}
														let t124: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t117[r], live[r]), t75[r]));
														if any(&t124) {
															loop {
																let t125 = words8(t124);
																for j in 0..32 { if t125[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t126 = iota(0u32);
																let t127 = words8(t126);
																stj_u64(t124, (*x0)[21], |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t127[j] as usize * 48));
																let t128 = cat_w(lo(x2), [Z; 8]);
																let t129 = words8(t126);
																stj_u64(t124, t128, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t129[j] as usize * 48));
																let t130 = words8(t126);
																stj_u64(t124, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t130[j] as usize * 48));
																let t131 = splat64(((((-1i32) as i64)) as u64));
																let t132 = words8(t126);
																stj_u64(t124, t131, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t132[j] as usize * 48));
																let t133 = words8(t126);
																stj_u64(t124, (*x0)[24], |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t133[j] as usize * 48));
																let t134 = b31_q25x8l_p(l, lid0, t124, &mut (*x0), x20);
																let t135 = words8(t126);
																stj_u64(t124, t134, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t135[j] as usize * 48));
																b27_ai136sai48_p(l, lid0, t124, x1b, x1i, 1u32, (x21.as_mut_ptr() as *const u8), 0u32);
																if !(((0i32) != 0)) { break; }
															}
															x22 = 0u32;
															let mut t136 = t124;
															loop {
																// Lanes part: each its own rounds.
																let t137 = splat(if ((x22) < (2u32)) { u32::MAX } else { 0 });
																t136 = and_r(t136, t137);
																if !(any(&t136)) { break; }
																let t138: u32;
																if ((x22) == (0u32)) {
																	t138 = 34u32;
																} else {
																	t138 = 36u32;
																}
																let t139 = b25_q25x8ls_p(l, lid0, t136, &mut (*x0), x15, t138);
																x23 = t139;
																let t140 = ceq_r(x23, t7);
																let t141 = and_r(t136, t140);
																if any(&t141) {
																	let mut t142 = t141;
																	loop {
																		(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t142, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																		let t143 = splat(12u32);
																		res = bsl_r(t142, t143, res);
																		live = bic_r(live, t142);
																		t142 = and_r(t142, live);
																		if any(&t142) {
																			let t144 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																			t142 = and_r(t142, t144);
																		}
																		if !(any(&t142)) { break; }
																	}
																}
																let t145 = and_r(t136, live);
																if any(&t145) {
																	loop {
																		let t146 = words8(t145);
																		for j in 0..32 { if t146[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t147 = iota(0u32);
																		let t148 = words8(t147);
																		stj_u64(t145, (*x0)[21], |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t148[j] as usize * 48));
																		let t149 = cat_w(lo(x2), [Z; 8]);
																		let t150 = words8(t147);
																		stj_u64(t145, t149, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t150[j] as usize * 48));
																		let t151 = words8(t147);
																		stj_u64(t145, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t151[j] as usize * 48));
																		let t152 = splat64(((((-1i32) as i64)) as u64));
																		let t153 = words8(t147);
																		stj_u64(t145, t152, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t153[j] as usize * 48));
																		let t154 = splat64(((((x22) as i64)) as u64));
																		let t155 = words8(t147);
																		stj_u64(t145, t154, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t155[j] as usize * 48));
																		let t156 = cat_w(lo(x23), [Z; 8]);
																		let t157 = words8(t147);
																		stj_u64(t145, t156, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t157[j] as usize * 48));
																		b27_ai136sai48_p(l, lid0, t145, x1b, x1i, 2u32, (x24.as_mut_ptr() as *const u8), 0u32);
																		if !(((0i32) != 0)) { break; }
																	}
																	let mut t158 = t145;
																	loop {
																		let t159 = b32_q25x8ai136lp7_p(l, lid0, t158, &mut (*x0), x1b, x1i, x23, &mut (*x3));
																		x25 = t159;
																		let t160 = cne_r(x25, t7);
																		let t161 = and_r(t158, t160);
																		{
																			res = bsl_r(t161, x25, res);
																			live = bic_r(live, t161);
																		}
																		t158 = and_r(t158, live);
																		if any(&t158) {
																			let t162 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																			t158 = and_r(t158, t162);
																		}
																		if !(any(&t158)) { break; }
																	}
																}
																let t163 = and_r(t136, live);
																let t164 = x22;
																x22 = (x22).wrapping_add(1u32);
																t136 = and_r(t136, live);
															}
														}
													}
													let t165 = bic_r(t114, t116);
													if any(&t165) {
														let mut t166 = t165;
														loop {
															(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t166, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t167 = splat(13u32);
															res = bsl_r(t166, t167, res);
															live = bic_r(live, t166);
															t166 = and_r(t166, live);
															if any(&t166) {
																let t168 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																t166 = and_r(t166, t168);
															}
															if !(any(&t166)) { break; }
														}
													}
												}
											}
											let t169: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t79[r], live[r]), t75[r]));
											if any(&t169) {
												let t170: u64 = ((1i64) as u64);
												let t171 = splat((t170) as u32);
												let t172 = splat(((t170) >> 32) as u32);
												let t173 = add_r(lo(x14), t171);
												let t174 = clt_r(t173, lo(x14));
												let t175 = adc_r(hi(x14), t172, t174);
												let t176 = cat_w(lo(t173), t175);
												let t177 = x14;
												x14 = bsl_w(t169, t176, x14);
											}
										}
										let t178 = and_r(t73, live);
										let t179 = b24_q25x8ll_p(l, lid0, t178, &mut (*x0), x13, x15);
										x15 = bsl_r(t178, t179, x15);
										t73 = and_r(t73, live);
									}
									if any(&live) {
										res = bsl_r(live, t7, res);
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

/// `ukl_tg_exclusive_sum`.
#[inline(always)]
unsafe fn b12_lisr8_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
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
		let t4 = b33_llp7_p(l, lid0, live, x0, x4, &mut x8);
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
	let t9 = b34_ll_p(l, lid0, live, x0, x4);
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
		let t24 = b34_ll_p(l, lid0, live, x11, x4);
		x12 = t24;
		let t25 = sub_r(x12, x11);
		let t26 = b36_ll_p(l, lid0, live, t25, x5);
		let t27 = add_r(t26, x10);
		let t28 = sub_r(t27, x0);
		x7_0 = t28;
		let t29 = b37_ls_p(l, lid0, live, x12, 31u32);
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

/// `runs_claim`.
#[inline(always)]
unsafe fn b13_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(332u64 as usize) as *const u32).read_unaligned();
	let t0 = b38_sl_p(l, lid0, live, x0.wrapping_add(336u64 as usize), x1);
	x3 = t0;
	let t1 = add_r(x3, x1);
	let t2 = splat(x2);
	let t3 = cgt_r(t1, t2);
	let t4 = and_r(live, t3);
	if any(&t4) {
		let t5 = add_r(x3, x1);
		let t6 = splat(x2);
		let t7 = cgt_r(x3, t6);
		let mut t8 = [Z; 8];
		let t9 = and_r(t4, t7);
		let t10 = bic_r(t4, t7);
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			let t11 = splat(x2);
			t8 = bsl_r(t10, t11, t8);
		}
		let t12 = sub_r(t5, t8);
		let t13 = b39_sl_p(l, lid0, t4, x0.wrapping_add(340u64 as usize), t12);
		let t14 = splat(4294967295u32);
		res = bsl_r(t4, t14, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = bic_r(live, live);
	}
	res
}

/// `delta_wide`.
#[inline(always)]
unsafe fn b14_r5s_f(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add(((((a0).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize).wrapping_add(((((a1).wrapping_mul(36u32)) as u64)).wrapping_mul(4u64) as usize);
	return res;
}

/// `desc_row`.
#[inline(always)]
unsafe fn b15_r0s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> *const u8 {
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
unsafe fn b15_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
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

/// `ukl_reduce64`.
#[inline(always)]
unsafe fn b16_sll_f(l: &Launch, lid0: u32, x0: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	if ((x0) == (0u32)) {
		let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x1[r], x2[r]));
		let t1 = clt_r(t0, lo(x1));
		let t2 = adc_r(hi(x1), hi(x2), t1);
		let t3 = cat_w(lo(t0), t2);
		res = t3;
		return res;
	}
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64sq_u32(x1[r], x1[(r + 8)], x2[r], x2[(r + 8)]));
	x3 = t4;
	let t5: [uint32x4_t; 16];
	if ((x0) == (1u32)) {
		let mut t6 = [Z; 16];
		let t7 = mvn_r(x3);
		{
			t6 = bsl_w(x3, x1, t6);
		}
		{
			t6 = bsl_w(t7, x2, t6);
		}
		t5 = t6;
	} else {
		let mut t8 = [Z; 16];
		let t9 = mvn_r(x3);
		{
			t8 = bsl_w(x3, x2, t8);
		}
		{
			t8 = bsl_w(t9, x1, t8);
		}
		t5 = t8;
	}
	res = t5;
	return res;
}

/// `ukl_sg_shuffle_xor_u64`.
#[inline(always)]
unsafe fn b17_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 16] {
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x0);
	let t1 = b40_ls_f(l, lid0, t0, x1);
	x2 = t1;
	let t2: [uint32x4_t; 8] = hi(x0);
	let t3 = b40_ls_f(l, lid0, t2, x1);
	x3 = t3;
	let t4 = cat_w([Z; 8], lo(x3));
	let t5 = orr_r(lo(t4), x2);
	let t6 = cat_w(t5, hi(t4));
	res = t6;
	return res;
}

/// `ukl_reduce64`.
#[inline(always)]
unsafe fn b18_sss_f(l: &Launch, lid0: u32, x0: u32, x1: u64, x2: u64) -> u64 {
	let mut x3: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	if ((x0) == (0u32)) {
		res = (x1).wrapping_add(x2);
		return res;
	}
	x3 = ((((x1) as i64)) < (((x2) as i64)));
	let t0: u64;
	if ((x0) == (1u32)) {
		let t1: u64;
		if x3 {
			t1 = x1;
		} else {
			t1 = x2;
		}
		t0 = t1;
	} else {
		let t2: u64;
		if x3 {
			t2 = x2;
		} else {
			t2 = x1;
		}
		t0 = t2;
	}
	res = t0;
	return res;
}

/// `k0_doc`.
#[inline(always)]
unsafe fn b19_r0ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: [uint32x4_t; 8]) -> [[u8; 168]; 32] {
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
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x1 as *const u8, t7, 1);
	let t9: [uint32x4_t; 8] = lo(t8);
	let t10 = b42_r0l_p(l, lid0, live, arg0, t9);
	let t11 = mul_r(t0, x3);
	let t12 = splat(4u32);
	let t13 = add_r(t11, t12);
	let t14 = mul_r(t0, t13);
	let t15 = add_r(t5, t14);
	let t16 = ix_on(live, t15);
	let t17 = ld_u64(x1 as *const u8, t16, 1);
	let t18 = mul_r(t0, x3);
	let t19 = splat(2u32);
	let t20 = add_r(t18, t19);
	let t21 = mul_r(t0, t20);
	let t22 = add_r(t5, t21);
	let t23 = ix_on(live, t22);
	let t24 = ld_u64(x1 as *const u8, t23, 1);
	let t25: [uint32x4_t; 8] = lo(t24);
	let t26 = b42_r0l_p(l, lid0, live, arg0, t25);
	let t27 = mul_r(t0, x3);
	let t28 = splat(6u32);
	let t29 = add_r(t27, t28);
	let t30 = mul_r(t0, t29);
	let t31 = add_r(t5, t30);
	let t32 = ix_on(live, t31);
	let t33 = ld_u64(x1 as *const u8, t32, 1);
	let t34 = mul_r(t0, x3);
	let t35 = splat(3u32);
	let t36 = add_r(t34, t35);
	let t37 = mul_r(t0, t36);
	let t38 = add_r(t5, t37);
	let t39 = ix_on(live, t38);
	let t40 = ld_u64(x1 as *const u8, t39, 1);
	let t41: [uint32x4_t; 8] = lo(t40);
	let t42 = b42_r0l_p(l, lid0, live, arg0, t41);
	let t43 = b41_llllls_p(l, lid0, live, t10, t17, t26, t33, t42, x2);
	for j in 0..32 { { res[j] = (((t43.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `docs_module`.
#[inline(always)]
unsafe fn b20_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x0 as *const u8, t7, 1);
	res = t8;
	return res;
}

/// `rr_kind`.
#[inline(always)]
unsafe fn b21_q25x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b43_q25x8l_p(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(65535u32);
	let t2 = and_r(t0, t1);
	res = t2;
	return res;
}

/// `rr_first`.
#[inline(always)]
unsafe fn b22_q25x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = b44_lq21x8l_p(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	res = t1;
	return res;
}

/// `rr_field`.
#[inline(always)]
unsafe fn b23_q25x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b43_q25x8l_p(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(!(2147483648u32));
	let t2 = and_r(t0, t1);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32(((16u32) & 31) as i32))));
	res = t3;
	return res;
}

/// `rr_next`.
#[inline(always)]
unsafe fn b24_q25x8ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = b45_lq21x8l_p(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x2);
	x3 = t1;
	let t2 = (*x0)[1];
	let t3 = b45_lq21x8l_p(l, lid0, live, t2, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	let t4 = clt_r(x3, t3);
	let mut t5 = [Z; 8];
	let t6 = and_r(live, t4);
	let t7 = bic_r(live, t4);
	{
		t5 = bsl_r(t6, x3, t5);
	}
	{
		let t8 = splat(4294967295u32);
		t5 = bsl_r(t7, t8, t5);
	}
	res = t5;
	return res;
}

/// `rr_child`.
#[inline]
unsafe fn b25_q25x8ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b22_q25x8l_p(l, lid0, live, &mut (*x0), x1);
	x3 = t0;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x3, t2);
		t1 = and_r(t1, t3);
		if !(any(&t1)) { break; }
		let t4 = b23_q25x8l_p(l, lid0, t1, &mut (*x0), x3);
		let t5 = splat(x2);
		let t6 = ceq_r(t4, t5);
		let t7 = and_r(t1, t6);
		{
			res = bsl_r(t7, x3, res);
			live = bic_r(live, t7);
		}
		let t8 = and_r(t1, live);
		let t9 = b24_q25x8ll_p(l, lid0, t8, &mut (*x0), x1, x3);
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
unsafe fn b26_q25x8lp8p7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b25_q25x8ls_p(l, lid0, live, &mut (*x0), x1, 7u32);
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
		let t7 = b31_q25x8l_p(l, lid0, live, &mut (*x0), x4);
		(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t7, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0]);
		res = bsl_r(live, t1, res);
		live = bic_r(live, live);
	}
	res
}

/// `k0_put`.
#[inline(always)]
unsafe fn b27_ai136sai16_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2b: *const u8, x2i: u32) {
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
			let t11 = b46_s_p(l, lid0, t10, x1);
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
			b47_llsl_p(l, lid0, t10, t15, t17, x3, t20);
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
		b48_lll_p(l, lid0, t9, t24, t26, t28);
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
unsafe fn b27_ai136sai24_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2b: *const u8, x2i: u32) {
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
			let t11 = b46_s_p(l, lid0, t10, x1);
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
			b47_llsl_p(l, lid0, t10, t15, t17, x3, t20);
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
		b48_lll_p(l, lid0, t9, t24, t26, t28);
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
unsafe fn b27_ai136sai48_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2b: *const u8, x2i: u32) {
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
			let t11 = b46_s_p(l, lid0, t10, x1);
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
			b47_llsl_p(l, lid0, t10, t15, t17, x3, t20);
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
		b48_lll_p(l, lid0, t9, t24, t26, t28);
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
unsafe fn b28_q25x8ai136lslp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: i64, x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x8 = [[0u8; 48]; 32];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((0i64) as u64));
	x6 = t0;
	let t1 = b22_q25x8l_p(l, lid0, live, &mut (*x0), x4);
	x7 = t1;
	let mut t2 = live;
	loop {
		// Lanes part: each its own rounds.
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x7, t3);
		t2 = and_r(t2, t4);
		if !(any(&t2)) { break; }
		let mut t5 = [Z; 8];
		let t6 = b29_q25x8l_p(l, lid0, t2, &mut (*x0), x7);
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
				let t11 = iota(0u32);
				let t12 = words8(t11);
				stj_u64(t9, (*x0)[21], |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t12[j] as usize * 48));
				let t13 = cat_w(lo(x2), [Z; 8]);
				let t14 = words8(t11);
				stj_u64(t9, t13, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t14[j] as usize * 48));
				let t15 = splat64(((x3) as u64));
				let t16 = words8(t11);
				stj_u64(t9, t15, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t16[j] as usize * 48));
				let t17 = splat64(((((-1i32) as i64)) as u64));
				let t18 = words8(t11);
				stj_u64(t9, t17, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t18[j] as usize * 48));
				let t19: u64 = ((1i64) as u64);
				let t20 = splat((t19) as u32);
				let t21 = splat(((t19) >> 32) as u32);
				let t22 = add_r(lo(x6), t20);
				let t23 = clt_r(t22, lo(x6));
				let t24 = adc_r(hi(x6), t21, t23);
				let t25 = cat_w(lo(t22), t24);
				let t26 = x6;
				x6 = bsl_w(t9, t25, x6);
				let t27 = words8(t11);
				stj_u64(t9, t26, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t27[j] as usize * 48));
				let t28 = cat_w(lo(x7), [Z; 8]);
				let t29 = words8(t11);
				stj_u64(t9, t28, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t29[j] as usize * 48));
				b27_ai136sai48_p(l, lid0, t9, x1b, x1i, 2u32, (x8.as_mut_ptr() as *const u8), 0u32);
				if !(((0i32) != 0)) { break; }
			}
			let mut t30 = t9;
			loop {
				let t31 = b32_q25x8ai136lp7_p(l, lid0, t30, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				x9 = t31;
				let t32 = cne_r(x9, t3);
				let t33 = and_r(t30, t32);
				{
					res = bsl_r(t33, x9, res);
					live = bic_r(live, t33);
				}
				t30 = and_r(t30, live);
				if any(&t30) {
					let t34 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					t30 = and_r(t30, t34);
				}
				if !(any(&t30)) { break; }
			}
		}
		let t35 = and_r(t2, live);
		let t36 = b24_q25x8ll_p(l, lid0, t35, &mut (*x0), x4, x7);
		x7 = bsl_r(t35, t36, x7);
		t2 = and_r(t2, live);
	}
	if any(&live) {
		let t37 = splat(4294967295u32);
		res = bsl_r(live, t37, res);
		live = bic_r(live, live);
	}
	res
}

/// `rr_counted`.
#[inline(always)]
unsafe fn b29_q25x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b49_q25x8l_p(l, lid0, live, &mut (*x0), x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = b21_q25x8l_p(l, lid0, t2, &mut (*x0), x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `k0_atom`.
#[inline(always)]
unsafe fn b30_q25x8ai136llllp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [[0u8; 48]; 32];
	let mut x7 = [Z; 16];
	let mut x8 = [Z; 8];
	let mut x10 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = b26_q25x8lp8p7_p(l, lid0, t0, &mut (*x0), x5, &mut x7, &mut (*x6));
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
			let t7 = iota(0u32);
			let t8 = words8(t7);
			stj_u64(live, (*x0)[21], |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 48));
			let t9 = cat_w(lo(x2), [Z; 8]);
			let t10 = words8(t7);
			stj_u64(live, t9, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t10[j] as usize * 48));
			let t11 = words8(t7);
			stj_u64(live, x3, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t11[j] as usize * 48));
			let t12 = splat64(((((-1i32) as i64)) as u64));
			let t13 = words8(t7);
			stj_u64(live, t12, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t13[j] as usize * 48));
			let t14 = words8(t7);
			stj_u64(live, x4, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t14[j] as usize * 48));
			let t15 = words8(t7);
			stj_u64(live, x7, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t15[j] as usize * 48));
			b27_ai136sai48_p(l, lid0, live, x1b, x1i, 1u32, (x9.as_mut_ptr() as *const u8), 0u32);
			if !(((0i32) != 0)) { break; }
		}
		let t16 = b25_q25x8ls_p(l, lid0, live, &mut (*x0), x5, 30u32);
		x10 = t16;
		let t17 = splat(4294967295u32);
		let t18 = ceq_r(x10, t17);
		let mut t19 = [Z; 8];
		let t20 = and_r(live, t18);
		let t21 = bic_r(live, t18);
		{
			t19 = bsl_r(t20, t17, t19);
		}
		if any(&t21) {
			let t22 = b50_q25x8ai136lllp7_p(l, lid0, t21, &mut (*x0), x1b, x1i, x2, x3, x10, &mut (*x6));
			t19 = bsl_r(t21, t22, t19);
		}
		res = bsl_r(live, t19, res);
		live = bic_r(live, live);
	}
	res
}

/// `k0_text`.
#[inline(always)]
unsafe fn b31_q25x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b51_q25x8l_p(l, lid0, live, &mut (*x0), x1);
	let t1 = cat_w(lo(t0), [Z; 8]);
	res = t1;
	return res;
}

/// `k0_term`.
#[inline]
unsafe fn b32_q25x8ai136lp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6 = [[0u8; 24]; 32];
	let mut x7 = [[0u8; 24]; 32];
	let mut x8 = [[0u8; 24]; 32];
	let mut x9 = [[0u8; 16]; 32];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b21_q25x8l_p(l, lid0, live, &mut (*x0), x2);
	x4 = t0;
	let t1 = splat(42u32);
	let t2 = ceq_r(x4, t1);
	let t3 = and_r(live, t2);
	if any(&t3) {
		loop {
			let t4 = words8(t3);
			for j in 0..32 { if t4[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
			let t5 = iota(0u32);
			let t6 = words8(t5);
			stj_u64(t3, (*x0)[21], |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t6[j] as usize * 24));
			let t7 = cat_w(lo(x2), [Z; 8]);
			let t8 = words8(t5);
			stj_u64(t3, t7, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t8[j] as usize * 24));
			let t9 = b31_q25x8l_p(l, lid0, t3, &mut (*x0), x2);
			let t10 = words8(t5);
			stj_u64(t3, t9, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t10[j] as usize * 24));
			b27_ai136sai24_p(l, lid0, t3, x1b, x1i, 3u32, (x6.as_mut_ptr() as *const u8), 0u32);
			if !(((0i32) != 0)) { break; }
		}
	}
	let t11 = bic_r(live, t2);
	if any(&t11) {
		let t12 = splat(46u32);
		let t13 = ceq_r(x4, t12);
		let t14 = and_r(t11, t13);
		if any(&t14) {
			let t15 = b52_q25x8l_p(l, lid0, t14, &mut (*x0), x2);
			let t16 = [Z; 8];
			let t17 = ceq_r(t15, t16);
			let t18 = and_r(t14, t17);
			if any(&t18) {
				let mut t19 = t18;
				loop {
					(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t19, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					res = bsl_r(t19, t16, res);
					live = bic_r(live, t19);
					t19 = and_r(t19, live);
					if any(&t19) {
						let t20 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						t19 = and_r(t19, t20);
					}
					if !(any(&t19)) { break; }
				}
			}
			let t21 = and_r(t14, live);
			if any(&t21) {
				loop {
					let t22 = words8(t21);
					for j in 0..32 { if t22[j] != 0 { core::ptr::write_bytes(((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
					let t23 = iota(0u32);
					let t24 = words8(t23);
					stj_u64(t21, (*x0)[21], |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t24[j] as usize * 24));
					let t25 = cat_w(lo(x2), [Z; 8]);
					let t26 = words8(t23);
					stj_u64(t21, t25, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t26[j] as usize * 24));
					let t27 = b52_q25x8l_p(l, lid0, t21, &mut (*x0), x2);
					let t28 = cat_w(lo(t27), [Z; 8]);
					let t29 = words8(t23);
					stj_u64(t21, t28, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t29[j] as usize * 24));
					b27_ai136sai24_p(l, lid0, t21, x1b, x1i, 4u32, (x7.as_mut_ptr() as *const u8), 0u32);
					if !(((0i32) != 0)) { break; }
				}
			}
		}
		let t30 = bic_r(t11, t13);
		if any(&t30) {
			let t31 = splat(44u32);
			let t32 = ceq_r(x4, t31);
			let t33 = and_r(t30, t32);
			if any(&t33) {
				let t34 = b53_q25x8lp8_p(l, lid0, t33, &mut (*x0), x2, &mut x5);
				let t35 = mvn_r(t34);
				let t36 = and_r(t33, t35);
				if any(&t36) {
					let mut t37 = t36;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t37, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t38 = splat(1u32);
						res = bsl_r(t37, t38, res);
						live = bic_r(live, t37);
						t37 = and_r(t37, live);
						if any(&t37) {
							let t39 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t37 = and_r(t37, t39);
						}
						if !(any(&t37)) { break; }
					}
				}
				let t40 = and_r(t33, live);
				if any(&t40) {
					loop {
						let t41 = words8(t40);
						for j in 0..32 { if t41[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
						let t42 = iota(0u32);
						let t43 = words8(t42);
						stj_u64(t40, (*x0)[21], |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t43[j] as usize * 24));
						let t44 = cat_w(lo(x2), [Z; 8]);
						let t45 = words8(t42);
						stj_u64(t40, t44, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t45[j] as usize * 24));
						let t46 = words8(t42);
						stj_u64(t40, x5, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t46[j] as usize * 24));
						b27_ai136sai24_p(l, lid0, t40, x1b, x1i, 5u32, (x8.as_mut_ptr() as *const u8), 0u32);
						if !(((0i32) != 0)) { break; }
					}
				}
			}
			let t47 = bic_r(t30, t32);
			if any(&t47) {
				let t48 = splat(43u32);
				let t49 = ceq_r(x4, t48);
				let t50 = and_r(t47, t49);
				if any(&t50) {
					loop {
						let t51 = words8(t50);
						for j in 0..32 { if t51[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
						let t52 = iota(0u32);
						let t53 = words8(t52);
						stj_u64(t50, (*x0)[21], |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t53[j] as usize * 16));
						let t54 = cat_w(lo(x2), [Z; 8]);
						let t55 = words8(t52);
						stj_u64(t50, t54, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t55[j] as usize * 16));
						b27_ai136sai16_p(l, lid0, t50, x1b, x1i, 6u32, (x9.as_mut_ptr() as *const u8), 0u32);
						if !(((0i32) != 0)) { break; }
					}
				}
				let t56 = bic_r(t47, t49);
				if any(&t56) {
					let mut t57 = t56;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t57, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t58 = splat(2u32);
						res = bsl_r(t57, t58, res);
						live = bic_r(live, t57);
						t57 = and_r(t57, live);
						if any(&t57) {
							let t59 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t57 = and_r(t57, t59);
						}
						if !(any(&t57)) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t60 = splat(4294967295u32);
		res = bsl_r(live, t60, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_sg_inclusive_sum_total`.
#[inline(always)]
unsafe fn b33_llp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b34_ll_p(l, lid0, live, x0, x1);
	x3 = t0;
	let t1 = b37_ls_p(l, lid0, live, x3, 31u32);
	(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	res = x3;
	return res;
}

/// `ukl_sg_inclusive_sum`.
#[inline(always)]
unsafe fn b34_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b55_ll_p(l, lid0, live, x0, x1);
	res = t0;
	return res;
}


/// `ukl_sg_shuffle`.
#[inline(always)]
unsafe fn b36_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
unsafe fn b37_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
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

/// `ukl_atomic_add`.
#[inline(always)]
unsafe fn b38_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words8(x1);
	let mut t1 = [0u32; 32];
	let t2 = words8(live);
	for j in 0..32 { if t2[j] != 0 { t1[j] = AtomicU32::from_ptr((x0 as *mut u32)).fetch_add((t0[j] as u32), Relaxed) as u32; } }
	let t3: [uint32x4_t; 8] = [vld1q_u32(t1.as_ptr().add(0)), vld1q_u32(t1.as_ptr().add(4)), vld1q_u32(t1.as_ptr().add(8)), vld1q_u32(t1.as_ptr().add(12)), vld1q_u32(t1.as_ptr().add(16)), vld1q_u32(t1.as_ptr().add(20)), vld1q_u32(t1.as_ptr().add(24)), vld1q_u32(t1.as_ptr().add(28))];
	res = t3;
	return res;
}

/// `ukl_atomic_add`.
#[inline(always)]
unsafe fn b39_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(live[r], x1[r], Z));
	let t1 = vaddvq_u32(vaddq_u32(vaddq_u32(vaddq_u32(vaddq_u32(vaddq_u32(vaddq_u32(vaddq_u32(t0[0], t0[1]), t0[2]), t0[3]), t0[4]), t0[5]), t0[6]), t0[7]));
	if t1 != 0 { AtomicU32::from_ptr(x0 as *mut u32).fetch_add(t1, Relaxed); }
	return res;
}

/// `ukl_sg_shuffle_xor`.
#[inline(always)]
unsafe fn b40_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = words8(x0);
	let t1 = splat(((x1) & (31u32)));
	let t2 = words8(t1);
	let mut t3 = [0u32; 32];
	for j in 0..32 { let v: u32 = match Some((j ^ t2[j] as usize) & 31) { Some(s) if (4294967295u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	let t4 = regs8(t3);
	res = t4;
	return res;
}

/// `rr_of`.
#[inline(always)]
unsafe fn b41_llllls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: *const u8) -> [[u8; 168]; 32] {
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
	let t12 = splat64(((x5) as usize as u64));
	let t13 = words8(t4);
	stj_u64(live, t12, |j| (((x6.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize) as *mut u8).add(t13[j] as usize * 168));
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
		let t23 = addrs(t21, t22, live);
		let mut t24 = [Z; 8];
		t24 = ldj_u32(|j| (t23[j] as *const u8) as *const u8);
		let t25 = words8(t4);
		stj_u32(live, t24, |j| ((((x6.as_mut_ptr() as *const u8)).wrapping_add((32u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t25[j] as usize * 168));
		let t26 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	for j in 0..32 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b42_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b57_r0l_p(l, lid0, live, arg0, x1);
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

/// `rr_entry`.
#[inline(always)]
unsafe fn b43_q25x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = b58_lq21x8l_p(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, t1);
	let t4 = splat(336u32);
	let t5 = add_r(t4, t3);
	let t6: [uint32x4_t; 8] = lo((*x0)[3]);
	let t7: [uint32x4_t; 8] = hi((*x0)[3]);
	let t8 = cat_w(t6, t7);
	let t9 = add_r(lo(t8), t5);
	let t10 = clt_r(t9, lo(t8));
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t8[(r + 8)], Z, t10[r]));
	let t12 = cat_w(lo(t9), t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14: [uint32x4_t; 8] = hi(t12);
	let t15 = addrs(t13, t14, live);
	let mut t16 = [Z; 8];
	t16 = ldj_u32(|j| (t15[j] as *const u8) as *const u8);
	res = t16;
	return res;
}

/// `clif_f16_first_child`.
#[inline(always)]
unsafe fn b44_lq21x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b59_lq21x8l_p(l, lid0, live, x0, &mut (*x1), x2);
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
unsafe fn b45_lq21x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b59_lq21x8l_p(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = b60_lq21x8ll_p(l, lid0, live, x0, &mut (*x1), x2, t0);
	res = t1;
	return res;
}

/// `k_arity`.
#[inline(always)]
unsafe fn b46_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> [uint32x4_t; 8] {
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
unsafe fn b47_llsl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 16]) {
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
unsafe fn b48_lll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) {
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
unsafe fn b49_q25x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b43_q25x8l_p(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(2147483648u32);
	let t2 = and_r(t0, t1);
	let t3 = [Z; 8];
	let t4 = cne_r(t2, t3);
	res = t4;
	return res;
}

/// `k0_args`.
#[inline]
unsafe fn b50_q25x8ai136lllp7_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x8 = [[0u8; 48]; 32];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((0i64) as u64));
	x6 = t0;
	let t1 = b22_q25x8l_p(l, lid0, live, &mut (*x0), x4);
	x7 = t1;
	let mut t2 = live;
	loop {
		// Lanes part: each its own rounds.
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x7, t3);
		t2 = and_r(t2, t4);
		if !(any(&t2)) { break; }
		let mut t5 = [Z; 8];
		let t6 = b29_q25x8l_p(l, lid0, t2, &mut (*x0), x7);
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
				let t11 = iota(0u32);
				let t12 = words8(t11);
				stj_u64(t9, (*x0)[21], |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t12[j] as usize * 48));
				let t13 = cat_w(lo(x2), [Z; 8]);
				let t14 = words8(t11);
				stj_u64(t9, t13, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t14[j] as usize * 48));
				let t15 = words8(t11);
				stj_u64(t9, x3, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t15[j] as usize * 48));
				let t16 = splat64(((((-1i32) as i64)) as u64));
				let t17 = words8(t11);
				stj_u64(t9, t16, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t17[j] as usize * 48));
				let t18: u64 = ((1i64) as u64);
				let t19 = splat((t18) as u32);
				let t20 = splat(((t18) >> 32) as u32);
				let t21 = add_r(lo(x6), t19);
				let t22 = clt_r(t21, lo(x6));
				let t23 = adc_r(hi(x6), t20, t22);
				let t24 = cat_w(lo(t21), t23);
				let t25 = x6;
				x6 = bsl_w(t9, t24, x6);
				let t26 = words8(t11);
				stj_u64(t9, t25, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t26[j] as usize * 48));
				let t27 = cat_w(lo(x7), [Z; 8]);
				let t28 = words8(t11);
				stj_u64(t9, t27, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t28[j] as usize * 48));
				b27_ai136sai48_p(l, lid0, t9, x1b, x1i, 2u32, (x8.as_mut_ptr() as *const u8), 0u32);
				if !(((0i32) != 0)) { break; }
			}
			let mut t29 = t9;
			loop {
				let t30 = b32_q25x8ai136lp7_p(l, lid0, t29, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				x9 = t30;
				let t31 = cne_r(x9, t3);
				let t32 = and_r(t29, t31);
				{
					res = bsl_r(t32, x9, res);
					live = bic_r(live, t32);
				}
				t29 = and_r(t29, live);
				if any(&t29) {
					let t33 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					t29 = and_r(t29, t33);
				}
				if !(any(&t29)) { break; }
			}
		}
		let t34 = and_r(t2, live);
		let t35 = b24_q25x8ll_p(l, lid0, t34, &mut (*x0), x4, x7);
		x7 = bsl_r(t34, t35, x7);
		t2 = and_r(t2, live);
	}
	if any(&live) {
		let t36 = splat(4294967295u32);
		res = bsl_r(live, t36, res);
		live = bic_r(live, live);
	}
	res
}

/// `rr_sym_text`.
#[inline(always)]
unsafe fn b51_q25x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b61_q25x8l_p(l, lid0, live, &mut (*x0), x1);
	let t1: [uint32x4_t; 8] = lo((*x0)[2]);
	let t2: [uint32x4_t; 8] = hi((*x0)[2]);
	let t3 = cat_w(t1, t2);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t3[r], t0[r]));
	let t5 = clt_r(t4, lo(t3));
	let t6 = adc_r(hi(t3), hi(t0), t5);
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
unsafe fn b52_q25x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b61_q25x8l_p(l, lid0, live, &mut (*x0), x1);
	let t1: u64 = 4u64;
	let t2 = splat((t1) as u32);
	let t3 = add_r(lo(t0), t2);
	let t4 = clt_r(t3, lo(t0));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t0[(r + 8)], Z, t4[r]));
	let t6 = cat_w(lo(t3), t5);
	let t7: [uint32x4_t; 8] = lo((*x0)[2]);
	let t8: [uint32x4_t; 8] = hi((*x0)[2]);
	let t9 = cat_w(t7, t8);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(t9[r], t6[r]));
	let t11 = clt_r(t10, lo(t9));
	let t12 = adc_r(hi(t9), hi(t6), t11);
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
unsafe fn b53_q25x8lp8_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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
	let t0 = b21_q25x8l_p(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(44u32);
	let t2 = cne_r(t0, t1);
	let t3 = and_r(live, t2);
	{
		let t4 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = b62_q25x8l_p(l, lid0, live, &mut (*x0), x1);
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
		let t0 = b63_ls_p(l, lid0, live, x0, x2);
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


/// `desc_row`.
#[inline(always)]
unsafe fn b57_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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

/// `clif_f16_number`.
#[inline(always)]
unsafe fn b58_lq21x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t1 = b66_lq21x8sl_p(l, lid0, live, x0, &mut (*x1), 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = and_r(x2, t2);
	let t4 = b65_lq21x8lls_p(l, lid0, live, x0, &mut (*x1), t1, t3, 1u32);
	let t5: [uint32x4_t; 8] = lo(t4);
	x3 = t5;
	let t6 = b67_lq21x8s_p(l, lid0, live, x0, &mut (*x1), 76u32);
	x4 = t6;
	let t7 = clt_r(x3, x4);
	let t8 = and_r(live, t7);
	{
		res = bsl_r(t8, x3, res);
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t9 = b68_lq21x8sl_p(l, lid0, live, x0, &mut (*x1), 0u32, x2);
		let t10: [uint32x4_t; 8] = lo(t9);
		x5 = t10;
		let t11 = sub_r(x3, x4);
		let t12 = b67_lq21x8s_p(l, lid0, live, x0, &mut (*x1), 80u32);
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
unsafe fn b59_lq21x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b69_lq21x8l_p(l, lid0, live, x0, &mut (*x1), x2);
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
				let t21 = b70_ss_f(l, lid0, t18[j], 1u32);
				t19[j] = t21;
			}
			t16 = regs8(t19);
		} else {
			let t22 = b70_ls_p(l, lid0, t10, t15, 1u32);
			t16 = t22;
		}
		t8 = bsl_r(t10, t16, t8);
	}
	res = t8;
	return res;
}

/// `clif_t_hop`.
#[inline(always)]
unsafe fn b60_lq21x8ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add_r(x2, x3);
	let t1 = splat(1u32);
	let t2 = add_r(x2, t1);
	let t3 = b71_ll_p(l, lid0, live, t0, t2);
	let t4 = (((((4u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize;
	let t5 = b72_ll_p(l, lid0, live, t3, (*((*x1)[t4 / 8].as_mut_ptr().add((t4 % 8 / 4) * 8) as *mut [uint32x4_t; 8])));
	let t6 = add_r(x2, t1);
	let t7 = b71_ll_p(l, lid0, live, t5, t6);
	res = t7;
	return res;
}

/// `rr_sym_at`.
#[inline(always)]
unsafe fn b61_q25x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo((*x0)[2]);
	let t1: [uint32x4_t; 8] = hi((*x0)[2]);
	let t2 = cat_w(t0, t1);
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
	let t13: [uint32x4_t; 8] = lo((*x0)[2]);
	let t14: [uint32x4_t; 8] = hi((*x0)[2]);
	let t15 = cat_w(t13, t14);
	let t16: u64 = 348u64;
	let t17 = splat((t16) as u32);
	let t18 = add_r(lo(t15), t17);
	let t19 = clt_r(t18, lo(t15));
	let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t15[(r + 8)], Z, t19[r]));
	let t21 = cat_w(lo(t18), t20);
	let t22: [uint32x4_t; 8] = lo(t21);
	let t23: [uint32x4_t; 8] = hi(t21);
	let t24 = addrs(t22, t23, live);
	let mut t25 = [Z; 8];
	t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
	let t26 = add_r(t12, t25);
	let t27 = splat(7u32);
	let t28 = add_r(t26, t27);
	let t29 = splat(!(7u32));
	let t30 = and_r(t28, t29);
	let t31 = splat(488u32);
	let t32 = add_r(t31, t30);
	let t33 = splat(8u32);
	let t34 = mul_r(t33, x1);
	let t35 = add_r(t32, t34);
	let t36 = cat_w(lo(t35), [Z; 8]);
	res = t36;
	return res;
}

/// `rr_text`.
#[inline]
unsafe fn b62_q25x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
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
	x2_0 = (*x0)[0];
	let t5: [uint32x4_t; 8] = lo(x2_0);
	let t6: [uint32x4_t; 8] = hi(x2_0);
	let t7 = addrs(t5, t6, live);
	let t8 = (*x0)[1];
	let t9 = b73_lq21x8l_p(l, lid0, live, t8, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	x2_8 = t9;
	let t10 = (*x0)[1];
	let t11 = b74_lq21x8l_p(l, lid0, live, t10, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	x2_12 = t11;
	x2_16 = ((0i32) != 0);
	let mut t12 = [[0u8; 24]; 32];
	let t13 = words16(x2_0);
	let t14 = words8(x2_8);
	let t15 = words8(x2_12);
	for j in 0..32 { (t12[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t13[32 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8)); (t12[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t14[j]); (t12[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t15[j]); (t12[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t12[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t12[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t12[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t12.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `ukl_sg_shuffle_up`.
#[inline(always)]
unsafe fn b63_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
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


/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b65_lq21x8lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b75_llls_p(l, lid0, live, x0, x2, x3, x4);
	res = t0;
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b66_lq21x8sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b67_lq21x8s_p(l, lid0, live, x0, &mut (*x1), 40u32);
	let t1 = mul_r(x3, t0);
	let t2 = b76_lq21x8s_p(l, lid0, live, x0, &mut (*x1), 0u32);
	let t3 = add_r(t1, t2);
	x4 = t3;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t4 = b67_lq21x8s_p(l, lid0, live, x0, &mut (*x1), 4u32);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(((10u32) & 31) as i32)));
	let t6 = sub_r(t4, t5);
	let t7 = b77_ls_p(l, lid0, live, t6, 1024u32);
	x5 = t7;
	let t8 = b76_lq21x8s_p(l, lid0, live, x0, &mut (*x1), x2);
	let t9 = mul_r(x5, t8);
	let t10 = add_r(x4, t9);
	res = t10;
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b67_lq21x8s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize;
	res = (*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 8) as *mut [uint32x4_t; 8]));
	return res;
}

/// `clif_f16_side`.
#[inline]
unsafe fn b68_lq21x8sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t0 = (44u32).wrapping_add((4u32).wrapping_mul(x2));
	let t1 = b67_lq21x8s_p(l, lid0, live, x0, &mut (*x1), t0);
	x4 = t1;
	let t2 = (60u32).wrapping_add((4u32).wrapping_mul(x2));
	let t3 = b67_lq21x8s_p(l, lid0, live, x0, &mut (*x1), t2);
	x5 = t3;
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x6 = t4;
	let t5 = splat(4u32);
	let t6 = mul_r(x6, t5);
	let t7 = b65_lq21x8lls_p(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	let t8: [uint32x4_t; 8] = lo(t7);
	x7 = t8;
	let t9 = mul_r(x6, t5);
	let t10 = add_r(t9, t5);
	let t11 = b65_lq21x8lls_p(l, lid0, live, x0, &mut (*x1), x5, t10, 4u32);
	let t12: [uint32x4_t; 8] = lo(t11);
	x8 = t12;
	let t13 = b67_lq21x8s_p(l, lid0, live, x0, &mut (*x1), 4u32);
	let t14 = splat(255u32);
	let t15 = add_r(t13, t14);
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t15[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	x9 = t16;
	let t17 = mul_r(x6, t5);
	let t18 = sub_r(x9, t17);
	let t19 = b78_sl_p(l, lid0, live, 4u32, t18);
	x10 = t19;
	let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t21 = splat(3u32);
	let t22 = and_r(t20, t21);
	x11 = t22;
	let t23 = [Z; 8];
	let t24 = ceq_r(x11, t23);
	let mut t25 = [Z; 8];
	let t26 = and_r(live, t24);
	let t27 = bic_r(live, t24);
	{
		t25 = bsl_r(t26, t23, t25);
	}
	if any(&t27) {
		let t28 = splat(1u32);
		let t29 = sub_r(x11, t28);
		let t30 = splat(2u32);
		let t31 = mul_r(t30, t29);
		let t32 = add_r(x7, t31);
		let t33 = b72_ll_p(l, lid0, t27, t32, x8);
		let t34 = b65_lq21x8lls_p(l, lid0, t27, x0, &mut (*x1), x4, t33, 2u32);
		let t35: [uint32x4_t; 8] = lo(t34);
		t25 = bsl_r(t27, t35, t25);
	}
	x12 = t25;
	let t36 = splat(2u32);
	let t37 = mul_r(t36, x11);
	let t38 = add_r(x7, t37);
	let t39 = b72_ll_p(l, lid0, live, t38, x8);
	let t40 = b65_lq21x8lls_p(l, lid0, live, x0, &mut (*x1), x4, t39, 2u32);
	let t41: [uint32x4_t; 8] = lo(t40);
	x13 = t41;
	let t42 = mul_r(t36, x10);
	let t43 = add_r(x7, t42);
	x14 = t43;
	let t44 = and_r(x3, t14);
	x15 = t44;
	x16 = 9259542123273814144u64;
	let t45: u64 = 72340172838076673u64;
	let t46 = splat((t45) as u32);
	let t47 = splat(((t45) >> 32) as u32);
	let t48 = mulhi_r(x15, t46);
	let t49 = mul_r(x15, t46);
	let t50 = mla_r(t48, x15, t47);
	let t51 = cat_w(t49, t50);
	x17 = t51;
	x18 = x12;
	x19 = x12;
	let mut t52 = live;
	loop {
		// Lanes part: each its own rounds.
		let t53 = clt_r(x19, x13);
		t52 = and_r(t52, t53);
		if !(any(&t52)) { break; }
		let t54 = add_r(x14, x19);
		let t55 = b72_ll_p(l, lid0, t52, t54, x8);
		let t56 = b65_lq21x8lls_p(l, lid0, t52, x0, &mut (*x1), x4, t55, 8u32);
		x20 = t56;
		let t57: u64 = x16;
		let t58 = splat((t57) as u32);
		let t59 = splat(((t57) >> 32) as u32);
		let t60 = orr_r(lo(x20), t58);
		let t61 = orr_r(hi(x20), t59);
		let t62 = cat_w(t60, t61);
		let t63: u64 = !(x16);
		let t64 = splat((t63) as u32);
		let t65 = splat(((t63) >> 32) as u32);
		let t66 = and_r(lo(x17), t64);
		let t67 = and_r(hi(x17), t65);
		let t68 = cat_w(t66, t67);
		let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t62[r], t68[r]));
		let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t62[r], t68[r]));
		let t71 = sbc_r(hi(t62), hi(t68), t69);
		let t72 = cat_w(t70, t71);
		x21 = t72;
		let t73: [uint32x4_t; 16] = core::array::from_fn(|r| vmvnq_u32(x20[r]));
		let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t73[r], x17[r]));
		let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t73[(r + 8)], x17[(r + 8)]));
		let t76 = cat_w(t74, t75);
		let t77: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x20[r], x17[r]));
		let t78: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x20[(r + 8)], x17[(r + 8)]));
		let t79 = cat_w(t77, t78);
		let t80 = mvn_r(t79);
		let t81 = mvn_r(x21);
		let t82: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t80[r], t81[r]));
		let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t80[(r + 8)], t81[(r + 8)]));
		let t84 = cat_w(t82, t83);
		let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(t76[r], t84[r]));
		let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(t76[(r + 8)], t84[(r + 8)]));
		let t87 = cat_w(t85, t86);
		let t88: u64 = x16;
		let t89 = splat((t88) as u32);
		let t90 = splat(((t88) >> 32) as u32);
		let t91 = and_r(t89, lo(t87));
		let t92 = and_r(t90, hi(t87));
		let t93 = cat_w(t91, t92);
		x22 = t93;
		let t94 = sub_r(x13, x19);
		x23 = t94;
		let t95 = splat(8u32);
		let t96 = cge_r(x23, t95);
		let mut t97 = [Z; 16];
		let t98 = and_r(t52, t96);
		let t99 = bic_r(t52, t96);
		{
			t97 = bsl_w(t98, x22, t97);
		}
		{
			let t100 = mul_r(t95, x23);
			let t101: u64 = 1u64;
			let t102 = splat((t101) as u32);
			let t103: [uint32x4_t; 8] = lo(t100);
			let t104: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t103[r], vdupq_n_u32(63)));
			let t105: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t102[r], vreinterpretq_s32_u32(t104[r])));
			let t106: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t102[r], vsubq_s32(vreinterpretq_s32_u32(t104[r]), vdupq_n_s32(32))));
			let t107 = cat_w(t105, t106);
			let t108: u64 = 1u64;
			let t109 = splat((t108) as u32);
			let t110 = clt_r(lo(t107), t109);
			let t111 = sub_r(lo(t107), t109);
			let t112: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t107[(r + 8)], Z, t110[r]));
			let t113 = cat_w(t111, t112);
			let t114: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x22[r], t113[r]));
			let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x22[(r + 8)], t113[(r + 8)]));
			let t116 = cat_w(t114, t115);
			t97 = bsl_w(t99, t116, t97);
		}
		let t117 = b79_l_p(l, lid0, t52, t97);
		let t118 = add_r(x18, t117);
		x18 = bsl_r(t52, t118, x18);
		let t119 = and_r(t52, live);
		let t120 = add_r(x19, t95);
		x19 = t120;
	}
	x12 = x18;
	let t121 = b67_lq21x8s_p(l, lid0, live, x0, &mut (*x1), 16u32);
	let t122: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t121[r], vnegq_s32(vdupq_n_s32(((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) & 31) as i32))));
	let t123 = splat(15u32);
	let t124 = and_r(t122, t123);
	x24 = t124;
	let t125 = splat(1u32);
	let t126 = sub_r(x10, t125);
	let t127 = mul_r(t36, t126);
	let t128 = add_r(x7, t127);
	let t129 = b72_ll_p(l, lid0, live, t128, x8);
	let t130 = b65_lq21x8lls_p(l, lid0, live, x0, &mut (*x1), x4, t129, 2u32);
	let t131: [uint32x4_t; 8] = lo(t130);
	x25 = t131;
	let t132 = add_r(x14, x25);
	let t133 = mul_r(x12, x24);
	let t134 = add_r(t132, t133);
	let t135 = b72_ll_p(l, lid0, live, t134, x8);
	x26 = t135;
	let t136 = b65_lq21x8lls_p(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t137 = b80_l_p(l, lid0, live, x24);
	let t138: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t136[r], t137[r]));
	let t139: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t136[(r + 8)], t137[(r + 8)]));
	let t140 = cat_w(t138, t139);
	res = t140;
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b69_lq21x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b81_lq21x8sl_p(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	res = t0;
	return res;
}

/// `ukl_max`.
#[inline(always)]
unsafe fn b70_ss_f(l: &Launch, lid0: u32, x0: u32, x1: u32) -> u32 {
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
unsafe fn b70_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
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
unsafe fn b71_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
unsafe fn b72_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
unsafe fn b73_lq21x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b82_lq21x8l_p(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize;
	let t2 = b72_ll_p(l, lid0, live, t0, (*((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 8) as *mut [uint32x4_t; 8])));
	res = t2;
	return res;
}

/// `clif_f16_end`.
#[inline(always)]
unsafe fn b74_lq21x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b73_lq21x8l_p(l, lid0, live, x0, &mut (*x1), x2);
	x3 = t0;
	let t1 = b83_lq21x8l_p(l, lid0, live, x0, &mut (*x1), x2);
	let t2 = b71_ll_p(l, lid0, live, t1, x3);
	let t3 = (((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize;
	let t4 = b72_ll_p(l, lid0, live, t2, (*((*x1)[t3 / 8].as_mut_ptr().add((t3 % 8 / 4) * 8) as *mut [uint32x4_t; 8])));
	res = t4;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b75_llls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add_r(x1, x2);
	let t1 = clt_r(t0, x1);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t1[r]));
	let t3 = cat_w(lo(t0), t2);
	let t4 = b84_lls_p(l, lid0, live, x0, t3, x3);
	x4 = t4;
	let t5: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t5 = x4;
	} else {
		let t6 = b85_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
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
unsafe fn b76_lq21x8s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (20u32).wrapping_add((4u32).wrapping_mul(x2));
	let t1 = b67_lq21x8s_p(l, lid0, live, x0, &mut (*x1), t0);
	res = t1;
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b77_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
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
unsafe fn b78_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
unsafe fn b79_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[(r + 8)]))))));
	res = t0;
	return res;
}

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b80_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
unsafe fn b81_lq21x8sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b86_lq21x8s_p(l, lid0, live, x0, &mut (*x1), x2);
	x4 = t0;
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t2 = (1u32).wrapping_add(x2);
	let t3 = b66_lq21x8sl_p(l, lid0, live, x0, &mut (*x1), t2, t1);
	x5 = t3;
	let t4 = b80_l_p(l, lid0, live, x4);
	x6 = t4;
	let t5 = splat(1023u32);
	let t6 = and_r(x3, t5);
	let t7 = mul_r(t6, x4);
	let t8 = b65_lq21x8lls_p(l, lid0, live, x0, &mut (*x1), x5, t7, 8u32);
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t8[r], x6[r]));
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t8[(r + 8)], x6[(r + 8)]));
	let t11 = cat_w(t9, t10);
	x7 = t11;
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x7[r], x7[(r + 8)], x6[r], x6[(r + 8)]));
	let mut t13 = [Z; 16];
	let t14 = and_r(live, t12);
	let t15 = bic_r(live, t12);
	if any(&t14) {
		let t16 = (x2).wrapping_add(1u32);
		let t17 = b68_lq21x8sl_p(l, lid0, t14, x0, &mut (*x1), t16, x3);
		t13 = bsl_w(t14, t17, t13);
	}
	{
		t13 = bsl_w(t15, x7, t13);
	}
	res = t13;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(always)]
unsafe fn b82_lq21x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t1 = b87_lq21x8l_p(l, lid0, live, x0, &mut (*x1), x3);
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
		let t9 = b86_lq21x8s_p(l, lid0, live, x0, &mut (*x1), 1u32);
		let t10 = splat(1u32);
		let t11 = ceq_r(t9, t10);
		let t12 = and_r(live, t11);
		if any(&t12) {
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
			let t14 = b66_lq21x8sl_p(l, lid0, t12, x0, &mut (*x1), 2u32, t13);
			let t15 = splat(1023u32);
			let t16 = and_r(x5, t15);
			let t17 = b65_lq21x8lls_p(l, lid0, t12, x0, &mut (*x1), t14, t16, 8u32);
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
				let t123 = b81_lq21x8sl_p(l, lid0, t121, x0, &mut (*x1), 1u32, x12);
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
unsafe fn b83_lq21x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b82_lq21x8l_p(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = b88_lq21x8l_p(l, lid0, live, x0, &mut (*x1), x2);
	let t2 = add_r(t0, t1);
	res = t2;
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b84_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 16] {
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
unsafe fn b85_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u64 {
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
unsafe fn b86_lq21x8s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b67_lq21x8s_p(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((((4u32).wrapping_mul(x2)) & 31) as i32))));
	let t2 = splat(15u32);
	let t3 = and_r(t1, t2);
	res = t3;
	return res;
}

/// `clif_f16_checkpoint`.
#[inline(always)]
unsafe fn b87_lq21x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b86_lq21x8s_p(l, lid0, live, x0, &mut (*x1), 3u32);
	x3 = t0;
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((7u32) & 31) as i32))));
	let t2 = b66_lq21x8sl_p(l, lid0, live, x0, &mut (*x1), 4u32, t1);
	x4 = t2;
	let t3 = splat(((1024u32).checked_div(8u32).unwrap_or(0)).wrapping_sub(1u32));
	let t4 = and_r(x2, t3);
	let t5 = mul_r(t4, x3);
	let t6 = b65_lq21x8lls_p(l, lid0, live, x0, &mut (*x1), x4, t5, 8u32);
	let t7 = b80_l_p(l, lid0, live, x3);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t6[r], t7[r]));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t6[(r + 8)], t7[(r + 8)]));
	let t10 = cat_w(t8, t9);
	res = t10;
	return res;
}

/// `clif_f16_length`.
#[inline(always)]
unsafe fn b88_lq21x8l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b81_lq21x8sl_p(l, lid0, live, x0, &mut (*x1), 2u32, x2);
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
pub unsafe fn k0_pass_scan_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "k0_pass_scan: a group of one SIMD group (32 threads)");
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
	let mut t2062: bool = !(arg6).is_null();
	if t2062 {
		let mut t2063: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t2063 {
			t2063 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t2064: bool = t2063;
		if !t2064 {
			t2064 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t2062 = t2064;
	}
	if t2062 {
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
