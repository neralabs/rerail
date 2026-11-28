//! `cache_open_open` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `cache_open_open_inner`.
#[inline(always)]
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
	let mut x12 = [Z; 8];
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
			let t72: u64 = (0u64).wrapping_mul(4u64);
			let t73 = splat((t72) as u32);
			let t74 = splat(((t72) >> 32) as u32);
			let t75 = add_r(lo(arg1_w), t73);
			let t76 = clt_r(t75, lo(arg1_w));
			let t77 = adc_r(hi(arg1_w), t74, t76);
			let t78 = cat_w(lo(t75), t77);
			let t79: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(((0u64).wrapping_mul(4u64)) as u64 as usize));
			let mut t80 = [Z; 8];
			t80 = ldj_u32(|j| (t79[j] as *const u8) as *const u8);
			let t81 = b3_r0l_p(l, lid0, live, arg0, t80);
			x10 = t81;
			let t82: [uint32x4_t; 8] = lo(x10);
			let t83: [uint32x4_t; 8] = hi(x10);
			let t84 = addrs(t82, t83, live);
			let mut t85 = [Z; 16];
			t85 = ldj_u64(|j| (t30[j] as *const u8) as *const u8);
			x11 = t85;
			let t86: u64 = 336u64;
			let t87 = splat((t86) as u32);
			let t88 = add_r(lo(x10), t87);
			let t89 = clt_r(t88, lo(x10));
			let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t89[r]));
			let t91 = cat_w(lo(t88), t90);
			let t92: [usize; 32] = core::array::from_fn(|j| t84[j].wrapping_add((336u64) as u64 as usize));
			let mut t93 = [Z; 16];
			t93 = ldj_u64(|j| (t92[j] as *const u8) as *const u8);
			let t94: u64 = 0u64;
			let t95 = splat((t94) as u32);
			let t96: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t93[r], t93[(r + 8)], t95[r], Z));
			let t97: u64 = 328u64;
			let t98 = splat((t97) as u32);
			let t99 = add_r(lo(x10), t98);
			let t100 = clt_r(t99, lo(x10));
			let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t100[r]));
			let t102 = cat_w(lo(t99), t101);
			let t103: [usize; 32] = core::array::from_fn(|j| t84[j].wrapping_add((328u64) as u64 as usize));
			let mut t104 = [Z; 16];
			t104 = ldj_u64(|j| (t103[j] as *const u8) as *const u8);
			let t105: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t104[r], t104[(r + 8)], x11[r], x11[(r + 8)]));
			let t106 = and_r(t96, t105);
			x12 = t106;
			let t107: u64 = 320u64;
			let t108 = splat((t107) as u32);
			let t109 = add_r(lo(x10), t108);
			let t110 = clt_r(t109, lo(x10));
			let t111: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t110[r]));
			let t112 = cat_w(lo(t109), t111);
			let t113: [usize; 32] = core::array::from_fn(|j| t84[j].wrapping_add((320u64) as u64 as usize));
			let t114 = words16(t112);
			let t115 = words8(live);
			for j in 0..32 { if t115[j] != 0 { ((((t114[32 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(64u64); } }
			let mut t116 = [Z; 8];
			let t117 = and_r(live, x12);
			let t118 = bic_r(live, x12);
			{
				let t119 = splat(1u32);
				t116 = bsl_r(t117, t119, t116);
			}
			{
				t116 = bsl_r(t118, t4, t116);
			}
			let t120: u64 = 344u64;
			let t121 = splat((t120) as u32);
			let t122 = add_r(lo(x10), t121);
			let t123 = clt_r(t122, lo(x10));
			let t124: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t123[r]));
			let t125 = cat_w(lo(t122), t124);
			let t126: [usize; 32] = core::array::from_fn(|j| t84[j].wrapping_add((344u64) as u64 as usize));
			let t127 = words16(t125);
			let t128 = words8(t116);
			let t129 = words8(live);
			for j in 0..32 { if t129[j] != 0 { ((((t127[32 + j] as u64) << 32 | t127[j] as u64) as usize as *const u8) as *mut u64).write_unaligned((((t128[j]) as usize).wrapping_mul(1) as u64)); } }
			let t130 = mvn_r(x12);
			let t131 = and_r(live, t130);
			{
				let t132: u64 = 352u64;
				let t133 = splat((t132) as u32);
				let t134 = add_r(lo(x10), t133);
				let t135 = clt_r(t134, lo(x10));
				let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t135[r]));
				let t137 = cat_w(lo(t134), t136);
				let t138: [usize; 32] = core::array::from_fn(|j| t84[j].wrapping_add((352u64) as u64 as usize));
				let t139 = words16(t137);
				let t140 = words8(t131);
				for j in 0..32 { if t140[j] != 0 { ((((t139[32 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
				let t141: u64 = 360u64;
				let t142 = splat((t141) as u32);
				let t143 = add_r(lo(x10), t142);
				let t144 = clt_r(t143, lo(x10));
				let t145: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t144[r]));
				let t146 = cat_w(lo(t143), t145);
				let t147: [usize; 32] = core::array::from_fn(|j| t84[j].wrapping_add((360u64) as u64 as usize));
				let t148 = words16(t146);
				let t149 = words8(t131);
				for j in 0..32 { if t149[j] != 0 { ((((t148[32 + j] as u64) << 32 | t148[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
				let t150: u64 = 368u64;
				let t151 = splat((t150) as u32);
				let t152 = add_r(lo(x10), t151);
				let t153 = clt_r(t152, lo(x10));
				let t154: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t153[r]));
				let t155 = cat_w(lo(t152), t154);
				let t156: [usize; 32] = core::array::from_fn(|j| t84[j].wrapping_add((368u64) as u64 as usize));
				let t157 = words16(t155);
				let t158 = words8(t131);
				for j in 0..32 { if t158[j] != 0 { ((((t157[32 + j] as u64) << 32 | t157[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
				let t159: u64 = 376u64;
				let t160 = splat((t159) as u32);
				let t161 = add_r(lo(x10), t160);
				let t162 = clt_r(t161, lo(x10));
				let t163: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t162[r]));
				let t164 = cat_w(lo(t161), t163);
				let t165: [usize; 32] = core::array::from_fn(|j| t84[j].wrapping_add((376u64) as u64 as usize));
				let t166 = words16(t164);
				let t167 = words8(t131);
				for j in 0..32 { if t167[j] != 0 { ((((t166[32 + j] as u64) << 32 | t166[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
				let t168: u64 = 328u64;
				let t169 = splat((t168) as u32);
				let t170 = add_r(lo(x10), t169);
				let t171 = clt_r(t170, lo(x10));
				let t172: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t171[r]));
				let t173 = cat_w(lo(t170), t172);
				let t174: [usize; 32] = core::array::from_fn(|j| t84[j].wrapping_add((328u64) as u64 as usize));
				let t175 = words16(t173);
				let t176 = words8(t131);
				for j in 0..32 { if t176[j] != 0 { ((((t175[32 + j] as u64) << 32 | t175[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(0u64); } }
			}
			let t177: u64 = 336u64;
			let t178 = splat((t177) as u32);
			let t179 = add_r(lo(x10), t178);
			let t180 = clt_r(t179, lo(x10));
			let t181: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x10[(r + 8)], Z, t180[r]));
			let t182 = cat_w(lo(t179), t181);
			let t183: [usize; 32] = core::array::from_fn(|j| t84[j].wrapping_add((336u64) as u64 as usize));
			let t184 = words16(t182);
			let t185 = words8(live);
			for j in 0..32 { if t185[j] != 0 { ((((t184[32 + j] as u64) << 32 | t184[j] as u64) as usize as *const u8) as *mut u64).write_unaligned(1u64); } }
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
	let t0 = b4_ls_f(l, lid0, x0, x1);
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
	let t0 = b5_r0l_p(l, lid0, live, arg0, x1);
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

/// `delta_wide`.
#[inline(always)]
unsafe fn b4_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: *const u8) -> [uint32x4_t; 16] {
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
unsafe fn b5_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn cache_open_open_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "cache_open_open: a group of one SIMD group (32 threads)");
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let x3: *const u8 = *argv.add(3);
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t414: bool = !(arg6).is_null();
	if t414 {
		let mut t415: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t415 {
			t415 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t416: bool = t415;
		if !t416 {
			t416 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t414 = t416;
	}
	if t414 {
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
