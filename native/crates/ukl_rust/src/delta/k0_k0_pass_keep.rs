//! `k0_pass_keep` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `k0_pass_keep_inner`.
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
	let mut x10 = [Z; 16];
	let mut x11 = [Z; 16];
	let mut x12 = [Z; 16];
	let mut x13: u32 = 0;
	let mut x14 = [Z; 8];
	let mut x15: u32 = 0;
	let mut x16 = [Z; 16];
	let mut x17 = [Z; 8];
	let mut x18 = [Z; 8];
	let mut x19 = [Z; 8];
	let mut x20: u32 = 0;
	let mut x21 = [Z; 8];
	let mut x22 = [Z; 8];
	let mut x23: u32 = 0;
	let mut x24 = [Z; 8];
	let mut x25 = [Z; 8];
	let mut x26 = [Z; 8];
	let mut x27 = [Z; 8];
	let mut x28 = [Z; 8];
	let mut x29 = [Z; 8];
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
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
			let t72: u64 = (2u64).wrapping_mul(4u64);
			let t73 = splat((t72) as u32);
			let t74 = splat(((t72) >> 32) as u32);
			let t75 = add_r(lo(arg1_w), t73);
			let t76 = clt_r(t75, lo(arg1_w));
			let t77 = adc_r(hi(arg1_w), t74, t76);
			let t78 = cat_w(lo(t75), t77);
			let t79: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(((2u64).wrapping_mul(4u64)) as u64 as usize));
			let mut t80 = [Z; 8];
			t80 = ldj_u32(|j| (t79[j] as *const u8) as *const u8);
			let t81 = b3_r0l_p(l, lid0, live, arg0, t80);
			x10 = t81;
			let t82: [uint32x4_t; 8] = lo(x10);
			let t83: [uint32x4_t; 8] = hi(x10);
			let t84 = addrs(t82, t83, live);
			let t85: u64 = 320u64;
			let t86 = splat((t85) as u32);
			let t87 = add_r(lo(x10), t86);
			let t88 = clt_r(t87, lo(x10));
			let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t88[r]));
			let t90 = cat_w(lo(t87), t89);
			let t91: [usize; 32] = core::array::from_fn(|j| t84[j].wrapping_add((320u64) as u64 as usize));
			let mut t92 = [Z; 16];
			t92 = ldj_u64(|j| (t91[j] as *const u8) as *const u8);
			let t93: u64 = 18446744073709551615u64;
			let t94 = splat((t93) as u32);
			let t95 = splat(((t93) >> 32) as u32);
			let t96 = eq64_r(lo(t92), hi(t92), t94, t95);
			let t97 = mvn_r(t96);
			let t98 = and_r(live, t97);
			{
				live = bic_r(live, t98);
			}
			if any(&live) {
				let t99: u64 = (12u64).wrapping_mul(4u64);
				let t100 = splat((t99) as u32);
				let t101 = splat(((t99) >> 32) as u32);
				let t102 = add_r(lo(arg1_w), t100);
				let t103 = clt_r(t102, lo(arg1_w));
				let t104 = adc_r(hi(arg1_w), t101, t103);
				let t105 = cat_w(lo(t102), t104);
				let t106: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(((12u64).wrapping_mul(4u64)) as u64 as usize));
				let mut t107 = [Z; 8];
				t107 = ldj_u32(|j| (t106[j] as *const u8) as *const u8);
				let t108 = b3_r0l_p(l, lid0, live, arg0, t107);
				x11 = t108;
				let t109: [uint32x4_t; 8] = lo(x11);
				let t110: [uint32x4_t; 8] = hi(x11);
				let t111 = addrs(t109, t110, live);
				let t112: u64 = (3u64).wrapping_mul(4u64);
				let t113 = splat((t112) as u32);
				let t114 = splat(((t112) >> 32) as u32);
				let t115 = add_r(lo(arg1_w), t113);
				let t116 = clt_r(t115, lo(arg1_w));
				let t117 = adc_r(hi(arg1_w), t114, t116);
				let t118 = cat_w(lo(t115), t117);
				let t119: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(((3u64).wrapping_mul(4u64)) as u64 as usize));
				let mut t120 = [Z; 8];
				t120 = ldj_u32(|j| (t119[j] as *const u8) as *const u8);
				let t121 = b3_r0l_p(l, lid0, live, arg0, t120);
				x12 = t121;
				let t122: [uint32x4_t; 8] = lo(x12);
				let t123: [uint32x4_t; 8] = hi(x12);
				let t124 = addrs(t122, t123, live);
				x13 = 0u32;
				let mut t125 = live;
				loop {
					// Lanes part: each its own rounds.
					let t126 = b4_l_p(l, lid0, t125, x12);
					let t127 = splat(x13);
					let t128 = clt_r(t127, t126);
					t125 = and_r(t125, t128);
					if !(any(&t125)) { break; }
					let mut t129 = [Z; 8];
					let t130 = b6_ls_p(l, lid0, t125, x12, x13);
					let t131: [uint32x4_t; 8] = lo(t130);
					let t132 = b5_ll_p(l, lid0, t125, x11, t131);
					x14 = t132;
					let t133 = ceq_r(x14, t8);
					let t134 = and_r(t125, t133);
					if any(&t134) {
						t129 = orr_r(t129, t134);
					}
					let t135: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t125[r], live[r]), t129[r]));
					if any(&t135) {
						let t136 = add_r(lo(x11), x14);
						let t137 = clt_r(t136, lo(x11));
						let t138: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t137[r]));
						let t139 = cat_w(lo(t136), t138);
						let t140 = words16(t139);
						let t141 = words8(t135);
						for j in 0..32 { if t141[j] != 0 { ((((t140[32 + j] as u64) << 32 | t140[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(4294967295u32); } }
						let t142: u64 = 376u64;
						let t143 = splat((t142) as u32);
						let t144 = add_r(lo(x11), t143);
						let t145 = clt_r(t144, lo(x11));
						let t146: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t145[r]));
						let t147 = cat_w(lo(t144), t146);
						let t148: [usize; 32] = core::array::from_fn(|j| t111[j].wrapping_add((376u64) as u64 as usize));
						let mut t149 = [Z; 16];
						t149 = ldj_u64(|j| (t148[j] as *const u8) as *const u8);
						let t150: [uint32x4_t; 8] = lo(t149);
						let t151 = splat(8u32);
						let t152 = add_r(x14, t151);
						let t153 = add_r(lo(x11), t152);
						let t154 = clt_r(t153, lo(x11));
						let t155: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t154[r]));
						let t156 = cat_w(lo(t153), t155);
						let t157 = words16(t156);
						let t158 = words8(t150);
						let t159 = words8(t135);
						for j in 0..32 { if t159[j] != 0 { ((((t157[32 + j] as u64) << 32 | t157[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t158[j]); } }
						let t160: u64 = 376u64;
						let t161 = splat((t160) as u32);
						let t162 = add_r(lo(x11), t161);
						let t163 = clt_r(t162, lo(x11));
						let t164: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t163[r]));
						let t165 = cat_w(lo(t162), t164);
						let t166: [usize; 32] = core::array::from_fn(|j| t111[j].wrapping_add((376u64) as u64 as usize));
						let t167 = words16(t165);
						let t168 = words8(x14);
						let t169 = words8(t135);
						for j in 0..32 { if t169[j] != 0 { ((((t167[32 + j] as u64) << 32 | t167[j] as u64) as usize as *const u8) as *mut u64).write_unaligned((((t168[j]) as usize).wrapping_mul(1) as u64)); } }
					}
					let t170 = and_r(t125, live);
					let t171 = x13;
					x13 = (x13).wrapping_add(1u32);
				}
				if any(&live) {
					x15 = 0u32;
					let mut t172 = live;
					loop {
						// Lanes part: each its own rounds.
						let t173 = splat(if ((x15) < (8u32)) { u32::MAX } else { 0 });
						t172 = and_r(t172, t173);
						if !(any(&t172)) { break; }
						let t174: u64 = (((352u32).wrapping_add((4u32).wrapping_mul(x15))) as u64);
						let t175 = splat((t174) as u32);
						let t176 = splat(((t174) >> 32) as u32);
						let t177 = add_r(lo(x10), t175);
						let t178 = clt_r(t177, lo(x10));
						let t179 = adc_r(hi(x10), t176, t178);
						let t180 = cat_w(lo(t177), t179);
						let t181: [usize; 32] = core::array::from_fn(|j| t84[j].wrapping_add(((((352u32).wrapping_add((4u32).wrapping_mul(x15))) as u64)) as u64 as usize));
						let mut t182 = [Z; 8];
						t182 = ldj_u32(|j| (t181[j] as *const u8) as *const u8);
						let t183 = ceq_r(t182, t8);
						let t184 = and_r(t172, t183);
						{
							live = bic_r(live, t184);
						}
						let t185 = and_r(t172, live);
						let t186 = x15;
						x15 = (x15).wrapping_add(1u32);
						t172 = and_r(t172, live);
					}
					if any(&live) {
						let t187 = b7_r0l_p(l, lid0, live, arg0, arg2_w);
						x16 = t187;
						let t188: [uint32x4_t; 8] = lo(x16);
						let t189: [uint32x4_t; 8] = hi(x16);
						let t190 = addrs(t188, t189, live);
						let t191 = b8_l_p(l, lid0, live, x16);
						x17 = t191;
						let t192 = b9_ll_p(l, lid0, live, x10, x17);
						x18 = t192;
						x19 = t4;
						x20 = 0u32;
						let mut t193 = live;
						loop {
							// Lanes part: each its own rounds.
							let t194 = splat(x20);
							let t195 = clt_r(t194, x17);
							t193 = and_r(t193, t195);
							if !(any(&t193)) { break; }
							let t196: u64 = (((400u32).wrapping_add((4u32).wrapping_mul(x20))) as u64);
							let t197 = splat((t196) as u32);
							let t198 = splat(((t196) >> 32) as u32);
							let t199 = add_r(lo(x10), t197);
							let t200 = clt_r(t199, lo(x10));
							let t201 = adc_r(hi(x10), t198, t200);
							let t202 = cat_w(lo(t199), t201);
							let t203: [usize; 32] = core::array::from_fn(|j| t84[j].wrapping_add(((((400u32).wrapping_add((4u32).wrapping_mul(x20))) as u64)) as u64 as usize));
							let mut t204 = [Z; 8];
							t204 = ldj_u32(|j| (t203[j] as *const u8) as *const u8);
							x21 = t204;
							let t205 = b10_ls_p(l, lid0, t193, x16, x20);
							let t206: [uint32x4_t; 8] = lo(t205);
							x22 = t206;
							x23 = 64u32;
							let t207 = b5_ll_p(l, lid0, t193, x11, x22);
							x24 = t207;
							let t208: u64 = 376u64;
							let t209 = splat((t208) as u32);
							let t210 = add_r(lo(x11), t209);
							let t211 = clt_r(t210, lo(x11));
							let t212: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t211[r]));
							let t213 = cat_w(lo(t210), t212);
							let t214: [usize; 32] = core::array::from_fn(|j| t111[j].wrapping_add((376u64) as u64 as usize));
							let mut t215 = [Z; 16];
							t215 = ldj_u64(|j| (t214[j] as *const u8) as *const u8);
							let t216: [uint32x4_t; 8] = lo(t215);
							x25 = t216;
							let t217 = cne_r(x24, t8);
							let t218 = splat(24u32);
							let t219 = add_r(x24, t218);
							let t220 = add_r(lo(x11), t219);
							let t221 = clt_r(t220, lo(x11));
							let t222: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t221[r]));
							let t223 = cat_w(lo(t220), t222);
							let t224: [uint32x4_t; 8] = lo(t223);
							let t225: [uint32x4_t; 8] = hi(t223);
							let t226 = addrs(t224, t225, t193);
							let mut t227 = [Z; 8];
							t227 = ldj_u32(|j| (t226[j] as *const u8) as *const u8);
							let t228 = splat(8u32);
							let t229 = cne_r(t227, t228);
							let t230 = and_r(t217, t229);
							let t231 = and_r(t193, t230);
							{
								x24 = bsl_r(t231, t8, x24);
							}
							let t232 = ceq_r(x24, t8);
							let t233 = cne_r(x25, t4);
							let t234 = and_r(t232, t233);
							let t235 = add_r(x25, t218);
							let t236 = add_r(lo(x11), t235);
							let t237 = clt_r(t236, lo(x11));
							let t238: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t237[r]));
							let t239 = cat_w(lo(t236), t238);
							let t240: [uint32x4_t; 8] = lo(t239);
							let t241: [uint32x4_t; 8] = hi(t239);
							let t242 = addrs(t240, t241, t193);
							let mut t243 = [Z; 8];
							t243 = ldj_u32(|j| (t242[j] as *const u8) as *const u8);
							let t244 = ceq_r(t243, t228);
							let t245 = and_r(t234, t244);
							let mut t246 = [Z; 8];
							let t247 = and_r(t193, t245);
							let t248 = bic_r(t193, t245);
							{
								t246 = bsl_r(t247, x25, t246);
							}
							{
								t246 = bsl_r(t248, t8, t246);
							}
							x26 = t246;
							let t249 = cne_r(x24, t8);
							let mut t250 = [Z; 8];
							let t251 = and_r(t193, t249);
							let t252 = bic_r(t193, t249);
							{
								t250 = bsl_r(t251, t4, t250);
							}
							if any(&t252) {
								let t253 = b11_l_p(l, lid0, t252, x11);
								let t254 = cne_r(x26, t8);
								let mut t255 = [Z; 8];
								let t256 = and_r(t252, t254);
								let t257 = bic_r(t252, t254);
								{
									t255 = bsl_r(t256, t4, t255);
								}
								{
									let t258 = splat(x23);
									t255 = bsl_r(t257, t258, t255);
								}
								let t259 = add_r(t253, t255);
								t250 = bsl_r(t252, t259, t250);
							}
							x27 = t250;
							let t260 = cgt_r(x27, t4);
							let t261 = and_r(t193, t260);
							let mut t262: [uint32x4_t; 8] = t260;
							if any(&t261) {
								let t263: u64 = 352u64;
								let t264 = splat((t263) as u32);
								let t265 = add_r(lo(x11), t264);
								let t266 = clt_r(t265, lo(x11));
								let t267: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t266[r]));
								let t268 = cat_w(lo(t265), t267);
								let t269: [usize; 32] = core::array::from_fn(|j| t111[j].wrapping_add((352u64) as u64 as usize));
								let mut t270 = [Z; 16];
								t270 = ldj_u64(|j| (t269[j] as *const u8) as *const u8);
								let t271: [uint32x4_t; 8] = lo(t270);
								let t272 = splat(384u32);
								let t273 = add_r(t272, t271);
								let t274 = add_r(t273, x27);
								let t275 = b12_lsal1_p(l, lid0, t261, arg5_w, 12u32, core::ptr::null::<u8>(), t274);
								let t276 = mvn_r(t275);
								t262 = bsl_r(t261, t276, t262);
							}
							let t277 = and_r(t193, t262);
							{
								live = bic_r(live, t277);
							}
							let t278 = and_r(t193, live);
							if any(&t278) {
								let t279 = ceq_r(x24, t8);
								let t280 = and_r(t278, t279);
								{
									b13_l_p(l, lid0, t280, x11);
								}
								let t281 = cne_r(x26, t8);
								let t282 = and_r(t278, t281);
								{
									let t283 = add_r(x26, t228);
									let t284 = add_r(lo(x11), t283);
									let t285 = clt_r(t284, lo(x11));
									let t286: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t285[r]));
									let t287 = cat_w(lo(t284), t286);
									let t288: [uint32x4_t; 8] = lo(t287);
									let t289: [uint32x4_t; 8] = hi(t287);
									let t290 = addrs(t288, t289, t282);
									let mut t291 = [Z; 8];
									t291 = ldj_u32(|j| (t290[j] as *const u8) as *const u8);
									let t292: u64 = 376u64;
									let t293 = splat((t292) as u32);
									let t294 = add_r(lo(x11), t293);
									let t295 = clt_r(t294, lo(x11));
									let t296: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t295[r]));
									let t297 = cat_w(lo(t294), t296);
									let t298: [usize; 32] = core::array::from_fn(|j| t111[j].wrapping_add((376u64) as u64 as usize));
									let t299 = words16(t297);
									let t300 = words8(t291);
									let t301 = words8(t282);
									for j in 0..32 { if t301[j] != 0 { ((((t299[32 + j] as u64) << 32 | t299[j] as u64) as usize as *const u8) as *mut u64).write_unaligned((((t300[j]) as usize).wrapping_mul(1) as u64)); } }
								}
								let t302 = ceq_r(x24, t8);
								let t303 = ceq_r(x26, t8);
								let t304 = and_r(t302, t303);
								x28 = t304;
								let t305 = cne_r(x24, t8);
								let mut t306 = [Z; 8];
								let t307 = and_r(t278, t305);
								let t308 = bic_r(t278, t305);
								{
									t306 = bsl_r(t307, x24, t306);
								}
								{
									let t309 = cne_r(x26, t8);
									let mut t310 = [Z; 8];
									let t311 = and_r(t308, t309);
									let t312 = bic_r(t308, t309);
									{
										t310 = bsl_r(t311, x26, t310);
									}
									{
										let t313: u64 = 352u64;
										let t314 = splat((t313) as u32);
										let t315 = add_r(lo(x11), t314);
										let t316 = clt_r(t315, lo(x11));
										let t317: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t316[r]));
										let t318 = cat_w(lo(t315), t317);
										let t319: [usize; 32] = core::array::from_fn(|j| t111[j].wrapping_add((352u64) as u64 as usize));
										let mut t320 = [Z; 16];
										t320 = ldj_u64(|j| (t319[j] as *const u8) as *const u8);
										let t321: [uint32x4_t; 8] = lo(t320);
										let t322 = splat(384u32);
										let t323 = add_r(t322, t321);
										t310 = bsl_r(t312, t323, t310);
									}
									t306 = bsl_r(t308, t310, t306);
								}
								x29 = t306;
								let t324 = splat(4u32);
								let t325 = add_r(x29, t324);
								let t326 = add_r(lo(x11), t325);
								let t327 = clt_r(t326, lo(x11));
								let t328: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t327[r]));
								let t329 = cat_w(lo(t326), t328);
								let t330 = words16(t329);
								let t331 = words8(t278);
								for j in 0..32 { if t331[j] != 0 { ((((t330[32 + j] as u64) << 32 | t330[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(0u32); } }
								x30 = 0u32;
								loop {
									// Rounds of one condition: every lane goes on.
									if !(((x30) < (4u32))) { break; }
									let t332 = add_r(lo(x11), x29);
									let t333 = clt_r(t332, lo(x11));
									let t334: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t333[r]));
									let t335 = cat_w(lo(t332), t334);
									let t336: u64 = 8u64;
									let t337 = splat((t336) as u32);
									let t338 = add_r(lo(t335), t337);
									let t339 = clt_r(t338, lo(t335));
									let t340: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t335[(r + 8)], Z, t339[r]));
									let t341 = cat_w(lo(t338), t340);
									let t342: u64 = (((2u32).wrapping_mul(x30)) as u64);
									let t343 = splat((t342) as u32);
									let t344 = splat(((t342) >> 32) as u32);
									let t345 = add_r(lo(t341), t343);
									let t346 = clt_r(t345, lo(t341));
									let t347 = adc_r(hi(t341), t344, t346);
									let t348 = cat_w(lo(t345), t347);
									let t349 = words16(t348);
									let t350 = words8(t278);
									for j in 0..32 { if t350[j] != 0 { ((((t349[32 + j] as u64) << 32 | t349[j] as u64) as usize as *const u8) as *mut u16).write_unaligned(0u16); } }
									let t351 = x30;
									x30 = (x30).wrapping_add(1u32);
								}
								let t352 = add_r(x29, t218);
								let t353 = add_r(lo(x11), t352);
								let t354 = clt_r(t353, lo(x11));
								let t355: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t354[r]));
								let t356 = cat_w(lo(t353), t355);
								let t357 = words16(t356);
								let t358 = words8(t278);
								for j in 0..32 { if t358[j] != 0 { ((((t357[32 + j] as u64) << 32 | t357[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(8u32); } }
								let t359 = splat(28u32);
								let t360 = add_r(x29, t359);
								let t361 = add_r(lo(x11), t360);
								let t362 = clt_r(t361, lo(x11));
								let t363: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t362[r]));
								let t364 = cat_w(lo(t361), t363);
								let t365 = words16(t364);
								let t366 = words8(t278);
								for j in 0..32 { if t366[j] != 0 { ((((t365[32 + j] as u64) << 32 | t365[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(0u32); } }
								x31 = 0u32;
								loop {
									// Rounds of one condition: every lane goes on.
									if !(((x31) < (8u32))) { break; }
									let t367 = add_r(x19, x21);
									let t368 = b14_lllls_p(l, lid0, t278, x10, x17, x18, t367, x31);
									let t369 = b14_lllls_p(l, lid0, t278, x10, x17, x18, x19, x31);
									let t370 = sub_r(t368, t369);
									let t371 = add_r(x29, t55);
									let t372 = splat((4u32).wrapping_mul(x31));
									let t373 = add_r(t371, t372);
									let t374 = add_r(lo(x11), t373);
									let t375 = clt_r(t374, lo(x11));
									let t376: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t375[r]));
									let t377 = cat_w(lo(t374), t376);
									let t378 = words16(t377);
									let t379 = words8(t370);
									let t380 = words8(t278);
									for j in 0..32 { if t380[j] != 0 { ((((t378[32 + j] as u64) << 32 | t378[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t379[j]); } }
									let t381 = x31;
									x31 = (x31).wrapping_add(1u32);
								}
								let t382 = add_r(lo(x11), x29);
								let t383 = clt_r(t382, lo(x11));
								let t384: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t383[r]));
								let t385 = cat_w(lo(t382), t384);
								let t386 = words16(t385);
								let t387 = words8(x22);
								let t388 = words8(t278);
								for j in 0..32 { if t388[j] != 0 { ((((t386[32 + j] as u64) << 32 | t386[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t387[j]); } }
								let t389 = and_r(t278, x28);
								{
									let t390 = splat(x23);
									let t391 = add_r(x29, t390);
									let t392 = splat(384u32);
									let t393 = sub_r(t391, t392);
									let t394: u64 = 352u64;
									let t395 = splat((t394) as u32);
									let t396 = add_r(lo(x11), t395);
									let t397 = clt_r(t396, lo(x11));
									let t398: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t397[r]));
									let t399 = cat_w(lo(t396), t398);
									let t400: [usize; 32] = core::array::from_fn(|j| t111[j].wrapping_add((352u64) as u64 as usize));
									let t401 = words16(t399);
									let t402 = words8(t393);
									let t403 = words8(t389);
									for j in 0..32 { if t403[j] != 0 { ((((t401[32 + j] as u64) << 32 | t401[j] as u64) as usize as *const u8) as *mut u64).write_unaligned((((t402[j]) as usize).wrapping_mul(1) as u64)); } }
								}
								let t404 = ceq_r(x24, t8);
								let t405 = and_r(t278, t404);
								{
									b15_ll_p(l, lid0, t405, x11, x29);
								}
								let t406 = add_r(x19, x21);
								x19 = t406;
							}
							let t407 = and_r(t193, live);
							let t408 = x20;
							x20 = (x20).wrapping_add(1u32);
							t193 = and_r(t193, live);
						}
					}
				}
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
	let t0 = b16_ls_f(l, lid0, x0, x1);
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

/// `blk`.
#[inline(always)]
unsafe fn b3_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b17_r0l_p(l, lid0, live, arg0, x1);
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

/// `parts_len`.
#[inline(always)]
unsafe fn b4_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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

/// `cache_sizes`.
#[inline(always)]
unsafe fn b5_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2 = [[0u8; 16]; 32];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
	let t1 = [Z; 8];
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 16));
	let t4 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t4[j] as usize * 16));
	let t5 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t5[j] as usize * 16));
	let t6 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t6[j] as usize * 16));
	let t7 = b18_llsai16_p(l, lid0, live, x0, x1, 0u32, (x2.as_mut_ptr() as *const u8), 0u32);
	res = t7;
	return res;
}

/// `parts_get`.
#[inline(always)]
unsafe fn b6_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0: u64 = (((336u32).wrapping_add((8u32).wrapping_mul(x1))) as u64);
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
	res = t10;
	return res;
}

/// `k0_docs`.
#[inline(always)]
unsafe fn b7_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1: [uint32x4_t; 8] = hi(x1);
	let t2 = addrs(t0, t1, live);
	let mut t3 = [Z; 16];
	t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = b3_r0l_p(l, lid0, live, arg0, t4);
	res = t5;
	return res;
}

/// `docs_len`.
#[inline(always)]
unsafe fn b8_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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

/// `k0_total`.
#[inline(always)]
unsafe fn b9_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

/// `docs_module`.
#[inline(always)]
unsafe fn b10_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0: u64 = (((352u32).wrapping_add((8u32).wrapping_mul(((8u32).wrapping_mul(x1)).wrapping_add(0u32)))) as u64);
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
	res = t10;
	return res;
}

/// `cache_index_room`.
#[inline(always)]
unsafe fn b11_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b19_l_p(l, lid0, live, x0);
	let t1 = splat(2u32);
	let t2 = mul_r(t1, t0);
	x1 = t2;
	let t3 = b20_l_p(l, lid0, live, x0);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		let t7 = splat(16u32);
		let t8 = cgt_r(x1, t7);
		let mut t9 = [Z; 8];
		let t10 = and_r(t5, t8);
		let t11 = bic_r(t5, t8);
		{
			t9 = bsl_r(t10, x1, t9);
		}
		{
			t9 = bsl_r(t11, t7, t9);
		}
		let t12 = splat(4u32);
		let t13 = mul_r(t12, t9);
		let t14 = splat(32u32);
		let t15 = add_r(t14, t13);
		t4 = bsl_r(t5, t15, t4);
	}
	{
		let t16 = [Z; 8];
		t4 = bsl_r(t6, t16, t4);
	}
	res = t4;
	return res;
}

/// `reach`.
#[inline(always)]
unsafe fn b12_lsal1_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2b: *const u8, x2i: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u64 = (((x1) as u64)).wrapping_mul(4u64);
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
	let t11: [uint32x4_t; 8] = lo(x2i);
	let t12: u64 = ((x2b) as usize as u64);
	let t13 = splat((t12) as u32);
	let t14 = splat(((t12) >> 32) as u32);
	let t15 = add_r(t13, t11);
	let t16 = clt_r(t15, t13);
	let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t14[r], Z, t16[r]));
	let t18 = cat_w(lo(t15), t17);
	let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t10[r], Z, t18[r], t18[(r + 8)]));
	let t20 = mvn_r(t19);
	let t21 = and_r(live, t20);
	{
		let t22 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t21, t22, res);
		live = bic_r(live, t21);
	}
	if any(&live) {
		let t23: u64 = ((((30u32).wrapping_add(x1)) as u64)).wrapping_mul(4u64);
		let t24 = splat((t23) as u32);
		let t25 = splat(((t23) >> 32) as u32);
		let t26 = add_r(lo(x0), t24);
		let t27 = clt_r(t26, lo(x0));
		let t28 = adc_r(hi(x0), t25, t27);
		let t29 = cat_w(lo(t26), t28);
		let t30: [uint32x4_t; 8] = lo(x2i);
		let t31: u64 = ((x2b) as usize as u64);
		let t32 = splat((t31) as u32);
		let t33 = splat(((t31) >> 32) as u32);
		let t34 = add_r(t32, t30);
		let t35 = clt_r(t34, t32);
		let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t33[r], Z, t35[r]));
		let t37 = cat_w(lo(t34), t36);
		let t38: u64 = 4294967295u64;
		let t39 = splat((t38) as u32);
		let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vlt64q_u32(t39[r], Z, t37[r], t37[(r + 8)]));
		let mut t41 = [Z; 8];
		let t42 = and_r(live, t40);
		let t43 = bic_r(live, t40);
		{
			let t44 = splat(4294967295u32);
			t41 = bsl_r(t42, t44, t41);
		}
		{
			let t45: [uint32x4_t; 8] = lo(x2i);
			let t46: u64 = ((x2b) as usize as u64);
			let t47 = splat((t46) as u32);
			let t48 = splat(((t46) >> 32) as u32);
			let t49 = add_r(t47, t45);
			let t50 = clt_r(t49, t47);
			let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t48[r], Z, t50[r]));
			let t52 = cat_w(lo(t49), t51);
			let t53: [uint32x4_t; 8] = lo(t52);
			t41 = bsl_r(t43, t53, t41);
		}
		let t54 = b21_ll_p(l, lid0, live, t29, t41);
		let t55: u64 = (91u64).wrapping_mul(4u64);
		let t56 = splat((t55) as u32);
		let t57 = splat(((t55) >> 32) as u32);
		let t58 = add_r(lo(x0), t56);
		let t59 = clt_r(t58, lo(x0));
		let t60 = adc_r(hi(x0), t57, t59);
		let t61 = cat_w(lo(t58), t60);
		let t62 = words16(t61);
		let t63 = words8(live);
		for j in 0..32 { if t63[j] != 0 { ((((t62[32 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(1u32); } }
		let t64 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t64, res);
		live = bic_r(live, live);
	}
	res
}

/// `cache_reindex`.
#[inline(always)]
unsafe fn b13_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1 = [Z; 8];
	let mut x2 = [Z; 8];
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = b20_l_p(l, lid0, live, x0);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	{
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t3 = b19_l_p(l, lid0, live, x0);
		let t4 = splat(2u32);
		let t5 = mul_r(t4, t3);
		x1 = t5;
		let t6: u64 = 352u64;
		let t7 = splat((t6) as u32);
		let t8 = add_r(lo(x0), t7);
		let t9 = clt_r(t8, lo(x0));
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t9[r]));
		let t11 = cat_w(lo(t8), t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		let t13: [uint32x4_t; 8] = hi(t11);
		let t14 = addrs(t12, t13, live);
		let mut t15 = [Z; 16];
		t15 = ldj_u64(|j| (t14[j] as *const u8) as *const u8);
		let t16: [uint32x4_t; 8] = lo(t15);
		let t17 = splat(384u32);
		let t18 = add_r(t17, t16);
		x2 = t18;
		let t19 = splat(16u32);
		let t20 = cgt_r(x1, t19);
		let mut t21 = [Z; 8];
		let t22 = and_r(live, t20);
		let t23 = bic_r(live, t20);
		{
			t21 = bsl_r(t22, x1, t21);
		}
		{
			t21 = bsl_r(t23, t19, t21);
		}
		x1 = t21;
		let t24 = add_r(lo(x0), x2);
		let t25 = clt_r(t24, lo(x0));
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t25[r]));
		let t27 = cat_w(lo(t24), t26);
		let t28 = words16(t27);
		let t29 = words8(live);
		for j in 0..32 { if t29[j] != 0 { ((((t28[32 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(0u32); } }
		let t30 = splat(4u32);
		let t31 = add_r(x2, t30);
		let t32 = add_r(lo(x0), t31);
		let t33 = clt_r(t32, lo(x0));
		let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t33[r]));
		let t35 = cat_w(lo(t32), t34);
		let t36 = words16(t35);
		let t37 = words8(live);
		for j in 0..32 { if t37[j] != 0 { ((((t36[32 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(5u32); } }
		x3 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x3) < (4u32))) { break; }
			let t38 = add_r(lo(x0), x2);
			let t39 = clt_r(t38, lo(x0));
			let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t39[r]));
			let t41 = cat_w(lo(t38), t40);
			let t42: u64 = 8u64;
			let t43 = splat((t42) as u32);
			let t44 = add_r(lo(t41), t43);
			let t45 = clt_r(t44, lo(t41));
			let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t41[(r + 8)], Z, t45[r]));
			let t47 = cat_w(lo(t44), t46);
			let t48: u64 = (((2u32).wrapping_mul(x3)) as u64);
			let t49 = splat((t48) as u32);
			let t50 = splat(((t48) >> 32) as u32);
			let t51 = add_r(lo(t47), t49);
			let t52 = clt_r(t51, lo(t47));
			let t53 = adc_r(hi(t47), t50, t52);
			let t54 = cat_w(lo(t51), t53);
			let t55 = words16(t54);
			let t56 = words8(live);
			for j in 0..32 { if t56[j] != 0 { ((((t55[32 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8) as *mut u16).write_unaligned(0u16); } }
			let t57 = x3;
			x3 = (x3).wrapping_add(1u32);
		}
		let t58 = splat(24u32);
		let t59 = add_r(x2, t58);
		let t60 = add_r(lo(x0), t59);
		let t61 = clt_r(t60, lo(x0));
		let t62: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t61[r]));
		let t63 = cat_w(lo(t60), t62);
		let t64 = words16(t63);
		let t65 = words8(x1);
		let t66 = words8(live);
		for j in 0..32 { if t66[j] != 0 { ((((t64[32 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t65[j]); } }
		let t67 = splat(28u32);
		let t68 = add_r(x2, t67);
		let t69 = add_r(lo(x0), t68);
		let t70 = clt_r(t69, lo(x0));
		let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t70[r]));
		let t72 = cat_w(lo(t69), t71);
		let t73 = words16(t72);
		let t74 = words8(live);
		for j in 0..32 { if t74[j] != 0 { ((((t73[32 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(0u32); } }
		x4 = 0u32;
		let mut t75 = live;
		loop {
			// Lanes part: each its own rounds.
			let t76 = splat(x4);
			let t77 = clt_r(t76, x1);
			t75 = and_r(t75, t77);
			if !(any(&t75)) { break; }
			let t78 = splat(32u32);
			let t79 = add_r(x2, t78);
			let t80 = splat((4u32).wrapping_mul(x4));
			let t81 = add_r(t79, t80);
			let t82 = add_r(lo(x0), t81);
			let t83 = clt_r(t82, lo(x0));
			let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t83[r]));
			let t85 = cat_w(lo(t82), t84);
			let t86 = words16(t85);
			let t87 = words8(t75);
			for j in 0..32 { if t87[j] != 0 { ((((t86[32 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(0u32); } }
			let t88 = and_r(t75, live);
			let t89 = x4;
			x4 = (x4).wrapping_add(1u32);
		}
		let t90 = splat(32u32);
		let t91 = add_r(x2, t90);
		let t92 = mul_r(t30, x1);
		let t93 = add_r(t91, t92);
		let t94 = sub_r(t93, t17);
		let t95: u64 = 352u64;
		let t96 = splat((t95) as u32);
		let t97 = add_r(lo(x0), t96);
		let t98 = clt_r(t97, lo(x0));
		let t99: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t98[r]));
		let t100 = cat_w(lo(t97), t99);
		let t101 = words16(t100);
		let t102 = words8(t94);
		let t103 = words8(live);
		for j in 0..32 { if t103[j] != 0 { ((((t101[32 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8) as *mut u64).write_unaligned((((t102[j]) as usize).wrapping_mul(1) as u64)); } }
		let t104: u64 = 360u64;
		let t105 = splat((t104) as u32);
		let t106 = add_r(lo(x0), t105);
		let t107 = clt_r(t106, lo(x0));
		let t108: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t107[r]));
		let t109 = cat_w(lo(t106), t108);
		let t110 = words16(t109);
		let t111 = words8(x2);
		let t112 = words8(live);
		for j in 0..32 { if t112[j] != 0 { ((((t110[32 + j] as u64) << 32 | t110[j] as u64) as usize as *const u8) as *mut u64).write_unaligned((((t111[j]) as usize).wrapping_mul(1) as u64)); } }
		let t113: u64 = 368u64;
		let t114 = splat((t113) as u32);
		let t115 = add_r(lo(x0), t114);
		let t116 = clt_r(t115, lo(x0));
		let t117: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t116[r]));
		let t118 = cat_w(lo(t115), t117);
		let t119 = words16(t118);
		let t120 = words8(live);
		for j in 0..32 { if t120[j] != 0 { ((((t119[32 + j] as u64) << 32 | t119[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
		x5 = t17;
		let mut t121 = live;
		loop {
			// Lanes part: each its own rounds.
			let t122 = clt_r(x5, x2);
			t121 = and_r(t121, t122);
			if !(any(&t121)) { break; }
			let t123 = add_r(x5, t30);
			let t124 = add_r(lo(x0), t123);
			let t125 = clt_r(t124, lo(x0));
			let t126: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t125[r]));
			let t127 = cat_w(lo(t124), t126);
			let t128: [uint32x4_t; 8] = lo(t127);
			let t129: [uint32x4_t; 8] = hi(t127);
			let t130 = addrs(t128, t129, t121);
			let mut t131 = [Z; 8];
			t131 = ldj_u32(|j| (t130[j] as *const u8) as *const u8);
			let t132 = cle_r(t131, t30);
			let t133 = add_r(lo(x0), x5);
			let t134 = clt_r(t133, lo(x0));
			let t135: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t134[r]));
			let t136 = cat_w(lo(t133), t135);
			let t137: [uint32x4_t; 8] = lo(t136);
			let t138: [uint32x4_t; 8] = hi(t136);
			let t139 = addrs(t137, t138, t121);
			let mut t140 = [Z; 8];
			t140 = ldj_u32(|j| (t139[j] as *const u8) as *const u8);
			let t141 = splat(4294967295u32);
			let t142 = cne_r(t140, t141);
			let t143 = and_r(t132, t142);
			let t144 = and_r(t121, t143);
			{
				b15_ll_p(l, lid0, t144, x0, x5);
			}
			let t145 = and_r(t121, live);
			let t146 = b22_ll_p(l, lid0, t145, x0, x5);
			x5 = t146;
		}
	}
}

/// `k0_start`.
#[inline(always)]
unsafe fn b14_lllls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ceq_r(x3, x2);
	let mut t1 = [Z; 8];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		let t4: u64 = (((352u32).wrapping_add((4u32).wrapping_mul(x4))) as u64);
		let t5 = splat((t4) as u32);
		let t6 = splat(((t4) >> 32) as u32);
		let t7 = add_r(lo(x0), t5);
		let t8 = clt_r(t7, lo(x0));
		let t9 = adc_r(hi(x0), t6, t8);
		let t10 = cat_w(lo(t7), t9);
		let t11: [uint32x4_t; 8] = lo(t10);
		let t12: [uint32x4_t; 8] = hi(t10);
		let t13 = addrs(t11, t12, t2);
		let mut t14 = [Z; 8];
		t14 = ldj_u32(|j| (t13[j] as *const u8) as *const u8);
		t1 = bsl_r(t2, t14, t1);
	}
	if any(&t3) {
		let t15 = b23_l_p(l, lid0, t3, x1);
		let t16 = splat(8u32);
		let t17 = mul_r(t16, x3);
		let t18 = splat(x4);
		let t19 = add_r(t17, t18);
		let t20 = splat(4u32);
		let t21 = mul_r(t20, t19);
		let t22 = add_r(t15, t21);
		let t23 = add_r(lo(x0), t22);
		let t24 = clt_r(t23, lo(x0));
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t24[r]));
		let t26 = cat_w(lo(t23), t25);
		let t27: [uint32x4_t; 8] = lo(t26);
		let t28: [uint32x4_t; 8] = hi(t26);
		let t29 = addrs(t27, t28, t3);
		let mut t30 = [Z; 8];
		t30 = ldj_u32(|j| (t29[j] as *const u8) as *const u8);
		t1 = bsl_r(t3, t30, t1);
	}
	res = t1;
	return res;
}

/// `cache_index_one`.
#[inline(always)]
unsafe fn b15_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut x5: [[uint32x4_t; 8]; 4] = [[Z; 8]; 4];
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x6: u32 = 0;
	let mut x7 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = b19_l_p(l, lid0, live, x0);
	x2 = t0;
	let t1 = b24_l_p(l, lid0, live, x0);
	x3 = t1;
	let t2 = splat(4u32);
	let t3 = add_r(x1, t2);
	let t4 = add_r(lo(x0), t3);
	let t5 = clt_r(t4, lo(x0));
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t5[r]));
	let t7 = cat_w(lo(t4), t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9: [uint32x4_t; 8] = hi(t7);
	let t10 = addrs(t8, t9, live);
	let mut t11 = [Z; 8];
	t11 = ldj_u32(|j| (t10[j] as *const u8) as *const u8);
	x4 = t11;
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (4u32))) { break; }
		let t12 = b25_lls_p(l, lid0, live, x0, x1, x6);
		let t13 = ((((x6) as u64)).wrapping_mul(4u64)) as usize / 4;
		x5[t13] = bsl_r(live, t12, x5[t13]);
		let t14 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t15 = add_r(lo(x0), x1);
	let t16 = clt_r(t15, lo(x0));
	let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t16[r]));
	let t18 = cat_w(lo(t15), t17);
	let t19: [uint32x4_t; 8] = lo(t18);
	let t20: [uint32x4_t; 8] = hi(t18);
	let t21 = addrs(t19, t20, live);
	let mut t22 = [Z; 8];
	t22 = ldj_u32(|j| (t21[j] as *const u8) as *const u8);
	let t23 = b26_llq4x4_p(l, lid0, live, t22, x4, &mut x5);
	let t24 = splat(1u32);
	let t25 = sub_r(x2, t24);
	let t26 = and_r(t23, t25);
	x7 = t26;
	let mut t27 = live;
	loop {
		let t28 = bits(&t27);
		if t28.count_ones() <= 2 {
			let mut t29 = t28;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = words16(x0);
				let mut x0_j: *const u8 = (((t30[32 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
				let t31 = words8(x2);
				let mut x2_j: u32 = t31[j];
				let t32 = words8(x3);
				let mut x3_j: u32 = t32[j];
				let t33 = words8(x7);
				let mut x7_j: u32 = t33[j];
				loop {
					if !((((x0_j.wrapping_add((((x3_j).wrapping_add((4u32).wrapping_mul(x7_j))) as u64) as usize) as *const u32).read_unaligned()) != (0u32))) { break; }
					x7_j = (((x7_j).wrapping_add(1u32)) & ((x2_j).wrapping_sub(1u32)));
				}
				let mut t34 = words8(x7);
				t34[j] = x7_j as u32;
				x7 = regs8(t34);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t35 = mul_r(t2, x7);
		let t36 = add_r(x3, t35);
		let t37 = add_r(lo(x0), t36);
		let t38 = clt_r(t37, lo(x0));
		let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t38[r]));
		let t40 = cat_w(lo(t37), t39);
		let t41: [uint32x4_t; 8] = lo(t40);
		let t42: [uint32x4_t; 8] = hi(t40);
		let t43 = addrs(t41, t42, t27);
		let mut t44 = [Z; 8];
		t44 = ldj_u32(|j| (t43[j] as *const u8) as *const u8);
		let t45 = [Z; 8];
		let t46 = cne_r(t44, t45);
		t27 = and_r(t27, t46);
		if !(any(&t27)) { break; }
		let t47 = add_r(x7, t24);
		let t48 = sub_r(x2, t24);
		let t49 = and_r(t47, t48);
		x7 = bsl_r(t27, t49, x7);
	}
	let t50 = mul_r(t2, x7);
	let t51 = add_r(x3, t50);
	let t52 = add_r(lo(x0), t51);
	let t53 = clt_r(t52, lo(x0));
	let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t53[r]));
	let t55 = cat_w(lo(t52), t54);
	let t56 = words16(t55);
	let t57 = words8(x1);
	let t58 = words8(live);
	for j in 0..32 { if t58[j] != 0 { ((((t56[32 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8) as *mut u32).write_unaligned(t57[j]); } }
	let t59: u64 = 368u64;
	let t60 = splat((t59) as u32);
	let t61 = add_r(lo(x0), t60);
	let t62 = clt_r(t61, lo(x0));
	let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t62[r]));
	let t64 = cat_w(lo(t61), t63);
	let t65: [uint32x4_t; 8] = lo(t64);
	let t66: [uint32x4_t; 8] = hi(t64);
	let t67 = addrs(t65, t66, live);
	let mut t68 = [Z; 16];
	t68 = ldj_u64(|j| (t67[j] as *const u8) as *const u8);
	let t69: u64 = 1u64;
	let t70 = splat((t69) as u32);
	let t71 = add_r(lo(t68), t70);
	let t72 = clt_r(t71, lo(t68));
	let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t68[(r + 8)], Z, t72[r]));
	let t74 = cat_w(lo(t71), t73);
	let t75: u64 = 368u64;
	let t76 = splat((t75) as u32);
	let t77 = add_r(lo(x0), t76);
	let t78 = clt_r(t77, lo(x0));
	let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t78[r]));
	let t80 = cat_w(lo(t77), t79);
	let t81 = words16(t80);
	let t82 = words16(t74);
	let t83 = words8(live);
	for j in 0..32 { if t83[j] != 0 { ((((t81[32 + j] as u64) << 32 | t81[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(((t82[32 + j] as u64) << 32 | t82[j] as u64)); } }
}

/// `delta_wide`.
#[inline(always)]
unsafe fn b16_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: *const u8) -> [uint32x4_t; 16] {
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

/// `desc_row`.
#[inline(always)]
unsafe fn b17_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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

/// `cache_find`.
#[inline(always)]
unsafe fn b18_llsai16_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32, x3b: *const u8, x3i: u32) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b19_l_p(l, lid0, live, x0);
	x4 = t0;
	let t1 = [Z; 8];
	let t2 = ceq_r(x4, t1);
	let t3 = and_r(live, t2);
	{
		let t4 = splat(4294967295u32);
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = b24_l_p(l, lid0, live, x0);
		x5 = t5;
		let t6 = b27_lsai16_p(l, lid0, live, x1, x2, x3b, x3i);
		let t7 = splat(1u32);
		let t8 = sub_r(x4, t7);
		let t9 = and_r(t6, t8);
		x6 = t9;
		let mut t10 = live;
		loop {
			// Lanes part: each its own rounds.
			let t11 = splat(if true { u32::MAX } else { 0 });
			t10 = and_r(t10, t11);
			if !(any(&t10)) { break; }
			let t12 = splat(4u32);
			let t13 = mul_r(t12, x6);
			let t14 = add_r(x5, t13);
			let t15 = add_r(lo(x0), t14);
			let t16 = clt_r(t15, lo(x0));
			let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t16[r]));
			let t18 = cat_w(lo(t15), t17);
			let t19: [uint32x4_t; 8] = lo(t18);
			let t20: [uint32x4_t; 8] = hi(t18);
			let t21 = addrs(t19, t20, t10);
			let mut t22 = [Z; 8];
			t22 = ldj_u32(|j| (t21[j] as *const u8) as *const u8);
			x7 = t22;
			let t23 = ceq_r(x7, t1);
			let t24 = and_r(t10, t23);
			{
				let t25 = splat(4294967295u32);
				res = bsl_r(t24, t25, res);
				live = bic_r(live, t24);
			}
			let t26 = and_r(t10, live);
			if any(&t26) {
				let t27 = b28_lllsai16_p(l, lid0, t26, x0, x7, x1, x2, x3b, x3i);
				let t28 = and_r(t26, t27);
				{
					res = bsl_r(t28, x7, res);
					live = bic_r(live, t28);
				}
			}
			let t29 = and_r(t10, live);
			let t30 = add_r(x6, t7);
			let t31 = sub_r(x4, t7);
			let t32 = and_r(t30, t31);
			x6 = t32;
			t10 = and_r(t10, live);
		}
	}
	res
}

/// `cache_slots`.
#[inline(always)]
unsafe fn b19_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u64 = 360u64;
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
	x1 = t10;
	let t11 = [Z; 8];
	let t12 = ceq_r(x1, t11);
	let mut t13 = [Z; 8];
	let t14 = and_r(live, t12);
	let t15 = bic_r(live, t12);
	{
		t13 = bsl_r(t14, t11, t13);
	}
	{
		let t16 = splat(24u32);
		let t17 = add_r(x1, t16);
		let t18 = add_r(lo(x0), t17);
		let t19 = clt_r(t18, lo(x0));
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t19[r]));
		let t21 = cat_w(lo(t18), t20);
		let t22: [uint32x4_t; 8] = lo(t21);
		let t23: [uint32x4_t; 8] = hi(t21);
		let t24 = addrs(t22, t23, t15);
		let mut t25 = [Z; 8];
		t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		t13 = bsl_r(t15, t25, t13);
	}
	res = t13;
	return res;
}

/// `cache_grows`.
#[inline(always)]
unsafe fn b20_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u64 = 368u64;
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
	let t11 = splat(1u32);
	let t12 = add_r(t10, t11);
	let t13 = splat(2u32);
	let t14 = mul_r(t13, t12);
	let t15 = b19_l_p(l, lid0, live, x0);
	let t16 = cgt_r(t14, t15);
	res = t16;
	return res;
}

/// `ukl_atomic_max`.
#[inline(always)]
unsafe fn b21_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let mut t2 = [0u32; 32];
	let t3 = words8(live);
	for j in 0..32 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr(((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32)).fetch_max((t1[j] as u32), Relaxed) as u32; } }
	return res;
}

/// `cache_next`.
#[inline(always)]
unsafe fn b22_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1 = add_r(x1, t0);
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
	let t10 = splat(28u32);
	let t11 = add_r(x1, t10);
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
	let t20 = splat(32u32);
	let t21 = add_r(x1, t20);
	let t22 = splat(4u32);
	let t23 = mul_r(t22, x2);
	let t24 = splat(7u32);
	let t25 = add_r(t23, t24);
	let t26 = splat(!(7u32));
	let t27 = and_r(t25, t26);
	let t28 = add_r(t21, t27);
	let t29 = splat(8u32);
	let t30 = mul_r(t29, x3);
	let t31 = add_r(t28, t30);
	res = t31;
	return res;
}

/// `k0_places`.
#[inline(always)]
unsafe fn b23_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

/// `cache_slots_at`.
#[inline(always)]
unsafe fn b24_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u64 = 360u64;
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
	let t11 = splat(32u32);
	let t12 = add_r(t10, t11);
	res = t12;
	return res;
}

/// `cache_col`.
#[inline(always)]
unsafe fn b25_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add_r(lo(x0), x1);
	let t1 = clt_r(t0, lo(x0));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t1[r]));
	let t3 = cat_w(lo(t0), t2);
	let t4: u64 = 8u64;
	let t5 = splat((t4) as u32);
	let t6 = add_r(lo(t3), t5);
	let t7 = clt_r(t6, lo(t3));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t3[(r + 8)], Z, t7[r]));
	let t9 = cat_w(lo(t6), t8);
	let t10: u64 = (((2u32).wrapping_mul(x2)) as u64);
	let t11 = splat((t10) as u32);
	let t12 = splat(((t10) >> 32) as u32);
	let t13 = add_r(lo(t9), t11);
	let t14 = clt_r(t13, lo(t9));
	let t15 = adc_r(hi(t9), t12, t14);
	let t16 = cat_w(lo(t13), t15);
	let t17: [uint32x4_t; 8] = lo(t16);
	let t18: [uint32x4_t; 8] = hi(t16);
	let t19 = addrs(t17, t18, live);
	let mut t20 = [Z; 8];
	t20 = ldj_u16(|j| (t19[j] as *const u8) as *const u8);
	res = t20;
	return res;
}

/// `cache_hash`.
#[inline(always)]
unsafe fn b26_llq4x4_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: &mut [[uint32x4_t; 8]; 4]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut x4: u32 = 0;
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x3 = t0;
	x4 = 0u32;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(x4);
		let t3 = clt_r(t2, x1);
		t1 = and_r(t1, t3);
		if !(any(&t1)) { break; }
		let t4 = ((((x4) as u64)).wrapping_mul(4u64)) as usize / 4;
		let t5: [uint32x4_t; 8] = lo((*x2)[t4]);
		let t6 = vdupq_n_s32((((((((16u32).wrapping_mul(x4)) as u64)) as u32)) & 63) as i32);
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t5[r], t6));
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t5[r], vsubq_s32(t6, vdupq_n_s32(32))));
		let t9 = cat_w(t7, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x3[r], t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x3[(r + 8)], t9[(r + 8)]));
		let t12 = cat_w(t10, t11);
		x3 = bsl_w(t1, t12, x3);
		let t13 = and_r(t1, live);
		let t14 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<8>(x1[r]));
	let t16 = cat_w([Z; 8], t15);
	let t17 = eor_r(x0, lo(t16));
	let t18 = cat_w(t17, hi(t16));
	let t19: u64 = 11400714819323198485u64;
	let t20 = splat((t19) as u32);
	let t21 = splat(((t19) >> 32) as u32);
	let t22 = mulhi_r(lo(t18), t20);
	let t23 = mul_r(lo(t18), t20);
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t22[r], t18[r], t21[r]), t20[r], t18[(r + 8)]));
	let t25 = cat_w(t23, t24);
	x5 = t25;
	let t26: u64 = 14029467366897019727u64;
	let t27 = splat((t26) as u32);
	let t28 = splat(((t26) >> 32) as u32);
	let t29 = mulhi_r(lo(x3), t27);
	let t30 = mul_r(lo(x3), t27);
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t29[r], x3[r], t28[r]), t27[r], x3[(r + 8)]));
	let t32 = cat_w(t30, t31);
	let t33: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[r], t32[r]));
	let t34: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[(r + 8)], t32[(r + 8)]));
	let t35 = cat_w(t33, t34);
	x5 = t35;
	let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<29>(x5[r]), vshlq_n_u32::<3>(x5[(r + 8)])));
	let t37: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x5[(r + 8)]));
	let t38 = cat_w(t36, t37);
	let t39: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[r], t38[r]));
	let t40: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[(r + 8)], t38[(r + 8)]));
	let t41 = cat_w(t39, t40);
	x5 = t41;
	let t42: [uint32x4_t; 8] = hi(x5);
	res = t42;
	return res;
}

/// `cache_hash`.
#[inline(always)]
unsafe fn b27_lsai16_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32, x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut x4: u32 = 0;
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x3 = t0;
	x4 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x4) < (x1))) { break; }
		let t1 = iota(x2i);
		let t2 = ix_on(live, t1);
		let t3 = ld_u32((x2b).wrapping_add(((((x4) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t2, 16);
		let t4 = vdupq_n_s32((((((((16u32).wrapping_mul(x4)) as u64)) as u32)) & 63) as i32);
		let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t3[r], t4));
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t3[r], vsubq_s32(t4, vdupq_n_s32(32))));
		let t7 = cat_w(t5, t6);
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x3[r], t7[r]));
		let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x3[(r + 8)], t7[(r + 8)]));
		let t10 = cat_w(t8, t9);
		x3 = t10;
		let t11 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t12: u64 = (((x1) as u64)).wrapping_shl((40u64) as u32);
	let t13 = splat((t12) as u32);
	let t14 = splat(((t12) >> 32) as u32);
	let t15 = eor_r(x0, t13);
	let t16 = cat_w(t15, lo(t14));
	let t17: u64 = 11400714819323198485u64;
	let t18 = splat((t17) as u32);
	let t19 = splat(((t17) >> 32) as u32);
	let t20 = mulhi_r(lo(t16), t18);
	let t21 = mul_r(lo(t16), t18);
	let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t20[r], t16[r], t19[r]), t18[r], t16[(r + 8)]));
	let t23 = cat_w(t21, t22);
	x5 = t23;
	let t24: u64 = 14029467366897019727u64;
	let t25 = splat((t24) as u32);
	let t26 = splat(((t24) >> 32) as u32);
	let t27 = mulhi_r(lo(x3), t25);
	let t28 = mul_r(lo(x3), t25);
	let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t27[r], x3[r], t26[r]), t25[r], x3[(r + 8)]));
	let t30 = cat_w(t28, t29);
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[r], t30[r]));
	let t32: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[(r + 8)], t30[(r + 8)]));
	let t33 = cat_w(t31, t32);
	x5 = t33;
	let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<29>(x5[r]), vshlq_n_u32::<3>(x5[(r + 8)])));
	let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x5[(r + 8)]));
	let t36 = cat_w(t34, t35);
	let t37: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[r], t36[r]));
	let t38: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[(r + 8)], t36[(r + 8)]));
	let t39 = cat_w(t37, t38);
	x5 = t39;
	let t40: [uint32x4_t; 8] = hi(x5);
	res = t40;
	return res;
}

/// `cache_is_key`.
#[inline(always)]
unsafe fn b28_lllsai16_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32, x4b: *const u8, x4i: u32) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add_r(lo(x0), x1);
	let t1 = clt_r(t0, lo(x0));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t1[r]));
	let t3 = cat_w(lo(t0), t2);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5: [uint32x4_t; 8] = hi(t3);
	let t6 = addrs(t4, t5, live);
	let mut t7 = [Z; 8];
	t7 = ldj_u32(|j| (t6[j] as *const u8) as *const u8);
	let t8 = cne_r(t7, x2);
	let t9 = splat(4u32);
	let t10 = add_r(x1, t9);
	let t11 = add_r(lo(x0), t10);
	let t12 = clt_r(t11, lo(x0));
	let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x0[(r + 8)], Z, t12[r]));
	let t14 = cat_w(lo(t11), t13);
	let t15: [uint32x4_t; 8] = lo(t14);
	let t16: [uint32x4_t; 8] = hi(t14);
	let t17 = addrs(t15, t16, live);
	let mut t18 = [Z; 8];
	t18 = ldj_u32(|j| (t17[j] as *const u8) as *const u8);
	let t19 = splat(x3);
	let t20 = cne_r(t18, t19);
	let t21 = orr_r(t8, t20);
	let t22 = and_r(live, t21);
	{
		let t23 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t22, t23, res);
		live = bic_r(live, t22);
	}
	if any(&live) {
		x5 = 0u32;
		let mut t24 = live;
		loop {
			// Lanes part: each its own rounds.
			let t25 = splat(if ((x5) < (x3)) { u32::MAX } else { 0 });
			t24 = and_r(t24, t25);
			if !(any(&t24)) { break; }
			let t26 = b25_lls_p(l, lid0, t24, x0, x1, x5);
			let t27 = iota(x4i);
			let t28 = ix_on(t24, t27);
			let t29 = ld_u32((x4b).wrapping_add(((((x5) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t28, 16);
			let t30 = cne_r(t26, t29);
			let t31 = and_r(t24, t30);
			{
				let t32 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t31, t32, res);
				live = bic_r(live, t31);
			}
			let t33 = and_r(t24, live);
			let t34 = x5;
			x5 = (x5).wrapping_add(1u32);
			t24 = and_r(t24, live);
		}
		if any(&live) {
			let t35 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t35, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn k0_pass_keep_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "k0_pass_keep: a group of one SIMD group (32 threads)");
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let x3: *const u8 = *argv.add(3);
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t1360: bool = !(arg6).is_null();
	if t1360 {
		let mut t1361: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t1361 {
			t1361 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t1362: bool = t1361;
		if !t1362 {
			t1362 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t1360 = t1362;
	}
	if t1360 {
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
