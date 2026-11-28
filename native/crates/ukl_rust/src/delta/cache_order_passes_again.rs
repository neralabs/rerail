//! `order_passes_again` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `order_passes_again_inner`.
#[inline]
unsafe fn b0_r0r1r2sr4r5g_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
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
				let mut t4 = [Z; 8];
				let t5 = mvn_r(x10);
				{
					let t6 = splat(1u32);
					t4 = bsl_r(x10, t6, t4);
				}
				{
					let t7 = [Z; 8];
					t4 = bsl_r(t5, t7, t4);
				}
				(x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t4[7]));
				if any(&x10) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t8 = [Z; 8];
				let t9 = mvn_r(x10);
				if any(&x10) {
					let t10: [uint32x4_t; 8];
					let t11 = bits(&x10);
					if t11.count_ones() <= 2 {
						let mut t12 = [0u32; 32];
						let mut t13 = t11;
						while t13 != 0 {
							let j = t13.trailing_zeros() as usize;
							t13 &= t13 - 1;
							let t14 = b4_r0o1o2so4o5_f(l, lid0, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
							t12[j] = vgetq_lane_u32::<0>(t14[0]);
						}
						t10 = regs8(t12);
					} else {
						let t15 = b4_r0o1o2so4o5_p(l, lid0, x10, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
						t10 = t15;
					}
					t8 = bsl_r(x10, t10, t8);
				}
				{
					let t16 = [Z; 8];
					t8 = bsl_r(t9, t16, t8);
				}
				b2_ssl_f(l, lid0, x8, x3, t8);
			}
			let t17 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		let mut t18 = live;
		loop {
			// Lanes part: each its own rounds.
			let t19 = splat(if ((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) { u32::MAX } else { 0 });
			t18 = and_r(t18, t19);
			if !(any(&t18)) { break; }
			let mut t20 = [Z; 8];
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t21: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32));
			if !t21 {
				let t22 = b1_s_p(l, lid0, t18, x9);
				t21 = t22;
			}
			if t21 {
				b2_sss_p(l, lid0, t18, x8, x3, 0u32);
				t20 = orr_r(t20, t18);
			}
			let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t18[r], live[r]), t20[r]));
			if any(&t23) {
				let t24 = b3_r0o1o2so4o5_p(l, lid0, t18, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
				x10 = t24;
				let mut t25 = [Z; 8];
				let t26 = and_r(t18, x10);
				let t27 = bic_r(t18, x10);
				{
					let t28 = splat(1u32);
					t25 = bsl_r(t26, t28, t25);
				}
				{
					let t29 = [Z; 8];
					t25 = bsl_r(t27, t29, t25);
				}
				let t30 = bits(&t18);
				if t30 != 0 {
				    let j = 31 - t30.leading_zeros() as usize;
				    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t25)[j]);
				}
				let t31 = and_r(x10, t18);
				if any(&t31) {
					if any(&t18) { (x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32)); }
				}
				let mut t32 = [Z; 8];
				let t33 = and_r(t18, x10);
				let t34 = bic_r(t18, x10);
				if any(&t33) {
					let t35: [uint32x4_t; 8];
					let t36 = bits(&t33);
					if t36.count_ones() <= 2 {
						let mut t37 = [0u32; 32];
						let mut t38 = t36;
						while t38 != 0 {
							let j = t38.trailing_zeros() as usize;
							t38 &= t38 - 1;
							let t39 = b4_r0o1o2so4o5_f(l, lid0, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
							t37[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t35 = regs8(t37);
					} else {
						let t40 = b4_r0o1o2so4o5_p(l, lid0, t33, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
						t35 = t40;
					}
					t32 = bsl_r(t33, t35, t32);
				}
				{
					let t41 = [Z; 8];
					t32 = bsl_r(t34, t41, t32);
				}
				b2_ssl_p(l, lid0, t18, x8, x3, t32);
			}
			let t42 = and_r(t18, live);
			let t43 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		b5_r5s_f(l, lid0, arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t44 = iota(gid0);
		let t45 = [Z; 8];
		let t46 = cne_r(t44, t45);
		let t47 = and_r(live, t46);
		{
			live = bic_r(live, t47);
		}
		if any(&live) {
			x7 = 0u32;
			let mut t48 = live;
			loop {
				// Lanes part: each its own rounds.
				let t49 = splat(if ((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) { u32::MAX } else { 0 });
				t48 = and_r(t48, t49);
				if !(any(&t48)) { break; }
				let mut t50 = [Z; 8];
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t51: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32));
				if !t51 {
					let t52 = b1_s_p(l, lid0, t48, x9);
					t51 = t52;
				}
				if t51 {
					b2_sss_p(l, lid0, t48, x8, x3, 0u32);
					t50 = orr_r(t50, t48);
				}
				let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t48[r], live[r]), t50[r]));
				if any(&t53) {
					let t54 = b3_r0o1o2so4o5_p(l, lid0, t48, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
					x10 = t54;
					let mut t55 = [Z; 8];
					let t56 = and_r(t48, x10);
					let t57 = bic_r(t48, x10);
					{
						let t58 = splat(1u32);
						t55 = bsl_r(t56, t58, t55);
					}
					{
						t55 = bsl_r(t57, t45, t55);
					}
					let t59 = bits(&t48);
					if t59 != 0 {
					    let j = 31 - t59.leading_zeros() as usize;
					    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t55)[j]);
					}
					let t60 = and_r(x10, t48);
					if any(&t60) {
						if any(&t48) { (x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32)); }
					}
					let mut t61 = [Z; 8];
					let t62 = and_r(t48, x10);
					let t63 = bic_r(t48, x10);
					if any(&t62) {
						let t64: [uint32x4_t; 8];
						let t65 = bits(&t62);
						if t65.count_ones() <= 2 {
							let mut t66 = [0u32; 32];
							let mut t67 = t65;
							while t67 != 0 {
								let j = t67.trailing_zeros() as usize;
								t67 &= t67 - 1;
								let t68 = b4_r0o1o2so4o5_f(l, lid0, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
								t66[j] = vgetq_lane_u32::<0>(t68[0]);
							}
							t64 = regs8(t66);
						} else {
							let t69 = b4_r0o1o2so4o5_p(l, lid0, t62, arg0, arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize), arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize), x3, arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize), arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize));
							t64 = t69;
						}
						t61 = bsl_r(t62, t64, t61);
					}
					{
						t61 = bsl_r(t63, t45, t61);
					}
					b2_ssl_p(l, lid0, t48, x8, x3, t61);
				}
				let t70 = and_r(t48, live);
				let t71 = x7;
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

/// `delta_set_grid`.
#[inline(always)]
unsafe fn b2_ssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: *const u8, x2: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    (x0.wrapping_add(((((0u32).wrapping_add((x1 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x2)[j]);
	}
	let t1: u32;
	if (((x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (0u32)) {
		let t2 = (bits(&live).trailing_zeros() as usize).min(31);
		let t3 = words8(x2);
		let t4 = { let j = t2; t3[j] };
		t1 = t4;
	} else {
		let t5 = splat(32u32);
		let t6 = add_r(x2, t5);
		let t7 = splat(1u32);
		let t8 = sub_r(t6, t7);
		let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t8[r], vdupq_n_s32(-5)));
		let t10 = (bits(&live).trailing_zeros() as usize).min(31);
		let t11 = words8(t9);
		let t12 = { let j = t10; t11[j] };
		t1 = t12;
	}
	(x0.wrapping_add(((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `delta_set_grid`.
#[inline(always)]
unsafe fn b2_ssl_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: [uint32x4_t; 8]) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(((((0u32).wrapping_add((x1 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(x2[7]));
	let t0: u32;
	if (((x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (0u32)) {
		let t1 = words8(x2);
		let t2 = { let j = 0usize; t1[j] };
		t0 = t2;
	} else {
		let t3 = splat(32u32);
		let t4 = add_r(x2, t3);
		let t5 = splat(1u32);
		let t6 = sub_r(t4, t5);
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t6[r], vdupq_n_s32(-5)));
		let t8 = words8(t7);
		let t9 = { let j = 0usize; t8[j] };
		t0 = t9;
	}
	(x0.wrapping_add(((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `order_passes_more`.
#[inline(always)]
unsafe fn b3_r0o1o2so4o5_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1_x1: *const u8, arg2_x2: *const u8, x3: *const u8, arg4_x4: *const u8, arg5_x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_92 = [Z; 8];
	let mut x6_112 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b6_r0o1o2_p(l, lid0, live, arg0, arg1_x1, arg2_x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	let t3 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
	x6_92 = t3;
	let t4 = ix_on(live, t1);
	let t5 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t4, 128);
	x6_112 = t5;
	let t6 = b7_r0s_p(l, lid0, live, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = t6;
	let t7 = b8_sll_p(l, lid0, live, x7, x6_112, x6_92);
	res = t7;
	return res;
}

/// `order_passes_more`.
#[inline(always)]
unsafe fn b3_r0o1o2so4o5_f(l: &Launch, lid0: u32, arg0: *const u8, arg1_x1: *const u8, arg2_x2: *const u8, x3: *const u8, arg4_x4: *const u8, arg5_x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_92 = [Z; 8];
	let mut x6_112 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = b6_r0o1o2_f(l, lid0, arg0, arg1_x1, arg2_x2);
	let t1 = iota(0u32);
	let t2 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t1, 128);
	x6_92 = t2;
	let t3 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t1, 128);
	x6_112 = t3;
	let t4 = b7_r0s_f(l, lid0, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = t4;
	let t5 = b8_sll_f(l, lid0, x7, x6_112, x6_92);
	res = t5;
	return res;
}

/// `order_passes_items_n`.
#[inline(always)]
unsafe fn b4_r0o1o2so4o5_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1_x1: *const u8, arg2_x2: *const u8, x3: *const u8, arg4_x4: *const u8, arg5_x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_92 = [Z; 8];
	let mut x6_112 = [Z; 8];
	let mut x6_120 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b6_r0o1o2_p(l, lid0, live, arg0, arg1_x1, arg2_x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	let t3 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
	x6_92 = t3;
	let t4 = ix_on(live, t1);
	let t5 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t4, 128);
	x6_112 = t5;
	let t6 = ix_on(live, t1);
	let t7 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t6, 128);
	let t8 = tst_r(t7, t7);
	x6_120 = t8;
	let t9 = b7_r0s_p(l, lid0, live, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = t9;
	let mut t10 = [Z; 8];
	let t11 = and_r(live, x6_120);
	let t12 = bic_r(live, x6_120);
	{
		let t13 = [Z; 8];
		t10 = bsl_r(t11, t13, t10);
	}
	if any(&t12) {
		let t14: [uint32x4_t; 8];
		let t15 = bits(&t12);
		if t15.count_ones() <= 2 {
			let t16 = words8(x6_112);
			let t17 = words8(x6_92);
			let mut t18 = [0u32; 32];
			let mut t19 = t15;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = b9_sss_f(l, lid0, x7, t16[j], t17[j]);
				t18[j] = t20;
			}
			t14 = regs8(t18);
		} else {
			let t21 = b9_sll_p(l, lid0, t12, x7, x6_112, x6_92);
			t14 = t21;
		}
		t10 = bsl_r(t12, t14, t10);
	}
	res = t10;
	return res;
}

/// `order_passes_items_n`.
#[inline(always)]
unsafe fn b4_r0o1o2so4o5_f(l: &Launch, lid0: u32, arg0: *const u8, arg1_x1: *const u8, arg2_x2: *const u8, x3: *const u8, arg4_x4: *const u8, arg5_x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_92 = [Z; 8];
	let mut x6_112 = [Z; 8];
	let mut x6_120 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = b6_r0o1o2_f(l, lid0, arg0, arg1_x1, arg2_x2);
	let t1 = iota(0u32);
	let t2 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t1, 128);
	x6_92 = t2;
	let t3 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t1, 128);
	x6_112 = t3;
	let t4 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t1, 128);
	let t5 = tst_r(t4, t4);
	x6_120 = t5;
	let t6 = b7_r0s_f(l, lid0, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = t6;
	let mut t7 = [Z; 8];
	let t8 = mvn_r(x6_120);
	{
		let t9 = [Z; 8];
		t7 = bsl_r(x6_120, t9, t7);
	}
	if any(&t8) {
		let t10: [uint32x4_t; 8];
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = words8(x6_112);
			let t13 = words8(x6_92);
			let mut t14 = [0u32; 32];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = b9_sss_f(l, lid0, x7, t12[j], t13[j]);
				t14[j] = t16;
			}
			t10 = regs8(t14);
		} else {
			let t17 = b9_sll_p(l, lid0, t8, x7, x6_112, x6_92);
			t10 = t17;
		}
		t7 = bsl_r(t8, t10, t7);
	}
	res = t7;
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
	let t0 = b10_r5s_p(l, lid0, live, arg5, x1);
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
	let t0 = b10_r5s_f(l, lid0, arg5, x1);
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

/// `ord_of`.
#[inline(always)]
unsafe fn b6_r0o1o2_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1_x1: *const u8, arg2_x2: *const u8) -> [[u8; 128]; 32] {
	let mut x5 = [[0u8; 128]; 32];
	let mut x4: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 128]; 32] = [[0u8; 128]; 32];
	if !any(&live) { return res; }
	x3_0 = (arg2_x2 as *const u64).read_unaligned();
	x3_8 = (arg2_x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (arg2_x2.wrapping_add(12) as *const u32).read_unaligned();
	let t0 = b7_r0s_p(l, lid0, live, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4 = t0;
	let t1 = b11_r0s_p(l, lid0, live, arg0, (arg1_x1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = words8(live);
	for j in 0..32 { if t2[j] != 0 { core::ptr::copy(t1.as_ptr(), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *mut u8, 64); } }
	let t3 = splat(x3_8);
	let t4 = iota(0u32);
	let t5 = words8(t4);
	stj_u32(live, t3, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((80u64) as usize) as *mut u8).add(t5[j] as usize * 128));
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (4u32))) { break; }
		let t6: u32;
		if ((x6) < (x3_8)) {
			t6 = (((((x3_0).wrapping_shr(((((16u32).wrapping_mul(x6)) as u64)) as u32)) as u32)) & (65535u32));
		} else {
			t6 = 0u32;
		}
		let t7 = splat(t6);
		let t8 = words8(t4);
		stj_u32(live, t7, |j| ((((x5.as_mut_ptr() as *const u8)).wrapping_add((64u64) as usize)).wrapping_add(((((x6) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t8[j] as usize * 128));
		let t9 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t10 = splat(x3_12);
	let t11 = words8(t4);
	stj_u32(live, t10, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((88u64) as usize) as *mut u8).add(t11[j] as usize * 128));
	let t12 = b12_ssai128_p(l, lid0, live, x4, x3_12, (x5.as_mut_ptr() as *const u8), 0u32);
	let t13 = splat(4294967295u32);
	let t14 = cne_r(t12, t13);
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r]));
	let t16 = words8(t4);
	stj_u8(live, t15, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((120u64) as usize) as *mut u8).add(t16[j] as usize * 128));
	let t17 = ix_on(live, t4);
	let t18 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t17, 128);
	let t19 = ix_on(live, t4);
	let t20 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t19, 128);
	let t21 = sub_r(t18, t20);
	let t22 = words8(t4);
	stj_u32(live, t21, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *mut u8).add(t22[j] as usize * 128));
	let t23 = ix_on(live, t4);
	let t24 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t23, 128);
	let t25 = splat(64u32);
	let t26 = add_r(t24, t25);
	let t27 = splat(1u32);
	let t28 = sub_r(t26, t27);
	let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t28[r], vdupq_n_s32(-6)));
	let t30 = words8(t4);
	stj_u32(live, t29, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((96u64) as usize) as *mut u8).add(t30[j] as usize * 128));
	let t31 = splat((384u32).wrapping_add((((x4.wrapping_add(352u64 as usize) as *const u64).read_unaligned()) as u32)));
	let t32 = words8(t4);
	stj_u32(live, t31, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *mut u8).add(t32[j] as usize * 128));
	let t33 = ix_on(live, t4);
	let t34 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t33, 128);
	let t35 = splat(32u32);
	let t36 = add_r(t34, t35);
	let t37 = words8(t4);
	stj_u32(live, t36, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((104u64) as usize) as *mut u8).add(t37[j] as usize * 128));
	let t38 = ix_on(live, t4);
	let t39 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((104u64) as usize) as *const u8, t38, 128);
	let t40 = ix_on(live, t4);
	let t41 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t40, 128);
	let t42 = splat(4u32);
	let t43 = mul_r(t42, t41);
	let t44 = splat(7u32);
	let t45 = add_r(t43, t44);
	let t46 = splat(!(7u32));
	let t47 = and_r(t45, t46);
	let t48 = add_r(t39, t47);
	let t49 = words8(t4);
	stj_u32(live, t48, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((108u64) as usize) as *mut u8).add(t49[j] as usize * 128));
	let t50 = ix_on(live, t4);
	let t51 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((108u64) as usize) as *const u8, t50, 128);
	let t52 = ix_on(live, t4);
	let t53 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((96u64) as usize) as *const u8, t52, 128);
	let t54 = splat(8u32);
	let t55 = mul_r(t54, t53);
	let t56 = add_r(t51, t55);
	let t57 = words8(t4);
	stj_u32(live, t56, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((112u64) as usize) as *mut u8).add(t57[j] as usize * 128));
	let t58 = ix_on(live, t4);
	let t59 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((112u64) as usize) as *const u8, t58, 128);
	let t60 = splat(16u32);
	let t61 = add_r(t59, t60);
	let t62 = words8(t4);
	stj_u32(live, t61, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((116u64) as usize) as *mut u8).add(t62[j] as usize * 128));
	for j in 0..32 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `ord_of`.
#[inline(always)]
unsafe fn b6_r0o1o2_f(l: &Launch, lid0: u32, arg0: *const u8, arg1_x1: *const u8, arg2_x2: *const u8) -> [[u8; 128]; 32] {
	let mut x5 = [[0u8; 128]; 32];
	let mut x4: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 128]; 32] = [[0u8; 128]; 32];
	x3_0 = (arg2_x2 as *const u64).read_unaligned();
	x3_8 = (arg2_x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (arg2_x2.wrapping_add(12) as *const u32).read_unaligned();
	let t0 = b7_r0s_f(l, lid0, arg0, (arg1_x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4 = t0;
	let t1 = b11_r0s_f(l, lid0, arg0, (arg1_x1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	for j in 0..32 { { core::ptr::copy(t1.as_ptr(), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *mut u8, 64); } }
	let t2 = splat(x3_8);
	let t3 = iota(0u32);
	let t4 = words8(t3);
	stjf_u32(t2, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((80u64) as usize) as *mut u8).add(t4[j] as usize * 128));
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (4u32))) { break; }
		let t5: u32;
		if ((x6) < (x3_8)) {
			t5 = (((((x3_0).wrapping_shr(((((16u32).wrapping_mul(x6)) as u64)) as u32)) as u32)) & (65535u32));
		} else {
			t5 = 0u32;
		}
		let t6 = splat(t5);
		let t7 = words8(t3);
		stjf_u32(t6, |j| ((((x5.as_mut_ptr() as *const u8)).wrapping_add((64u64) as usize)).wrapping_add(((((x6) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t7[j] as usize * 128));
		let t8 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t9 = splat(x3_12);
	let t10 = words8(t3);
	stjf_u32(t9, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((88u64) as usize) as *mut u8).add(t10[j] as usize * 128));
	let t11 = b12_ssai128_f(l, lid0, x4, x3_12, (x5.as_mut_ptr() as *const u8), 0u32);
	let t12 = splat(4294967295u32);
	let t13 = cne_r(t11, t12);
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t13[r]));
	let t15 = words8(t3);
	stjf_u8(t14, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((120u64) as usize) as *mut u8).add(t15[j] as usize * 128));
	let t16 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t3, 128);
	let t17 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t3, 128);
	let t18 = sub_r(t16, t17);
	let t19 = words8(t3);
	stjf_u32(t18, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *mut u8).add(t19[j] as usize * 128));
	let t20 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t3, 128);
	let t21 = splat(64u32);
	let t22 = add_r(t20, t21);
	let t23 = splat(1u32);
	let t24 = sub_r(t22, t23);
	let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t24[r], vdupq_n_s32(-6)));
	let t26 = words8(t3);
	stjf_u32(t25, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((96u64) as usize) as *mut u8).add(t26[j] as usize * 128));
	let t27 = splat((384u32).wrapping_add((((x4.wrapping_add(352u64 as usize) as *const u64).read_unaligned()) as u32)));
	let t28 = words8(t3);
	stjf_u32(t27, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *mut u8).add(t28[j] as usize * 128));
	let t29 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t3, 128);
	let t30 = splat(32u32);
	let t31 = add_r(t29, t30);
	let t32 = words8(t3);
	stjf_u32(t31, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((104u64) as usize) as *mut u8).add(t32[j] as usize * 128));
	let t33 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((104u64) as usize) as *const u8, t3, 128);
	let t34 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t3, 128);
	let t35 = splat(4u32);
	let t36 = mul_r(t35, t34);
	let t37 = splat(7u32);
	let t38 = add_r(t36, t37);
	let t39 = splat(!(7u32));
	let t40 = and_r(t38, t39);
	let t41 = add_r(t33, t40);
	let t42 = words8(t3);
	stjf_u32(t41, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((108u64) as usize) as *mut u8).add(t42[j] as usize * 128));
	let t43 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((108u64) as usize) as *const u8, t3, 128);
	let t44 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((96u64) as usize) as *const u8, t3, 128);
	let t45 = splat(8u32);
	let t46 = mul_r(t45, t44);
	let t47 = add_r(t43, t46);
	let t48 = words8(t3);
	stjf_u32(t47, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((112u64) as usize) as *mut u8).add(t48[j] as usize * 128));
	let t49 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((112u64) as usize) as *const u8, t3, 128);
	let t50 = splat(16u32);
	let t51 = add_r(t49, t50);
	let t52 = words8(t3);
	stjf_u32(t51, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((116u64) as usize) as *mut u8).add(t52[j] as usize * 128));
	for j in 0..32 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b7_r0s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = b13_r0s_p(l, lid0, live, arg0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b7_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	let t0 = b13_r0s_f(l, lid0, arg0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `delta_sort_again`.
#[inline(always)]
unsafe fn b8_sll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	x3 = t1;
	let t2 = cge_r(x3, x2);
	let t3 = and_r(t2, live);
	if any(&t3) {
		let t4 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = t4;
		return res;
	}
	let t5 = splat(16u32);
	let t6 = mul_r(t5, x3);
	let t7 = words8(x1);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(4u32);
	let t9 = add_r(x1, t8);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x0 as *const u8, t10, 1);
	let t12 = splat(1u32);
	let t13 = eor_r(t11, t12);
	let t14 = words8(t9);
	stj_u32(live, t13, |j| (x0 as *mut u8).add(t14[j] as usize * 1));
	let t15 = mul_r(t5, x3);
	let t16 = clt_r(t15, x2);
	res = t16;
	return res;
}

/// `delta_sort_again`.
#[inline(always)]
unsafe fn b8_sll_f(l: &Launch, lid0: u32, x0: *const u8, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = ld_u32(x0 as *const u8, x1, 1);
	x3 = t0;
	let t1 = cge_r(x3, x2);
	if any(&t1) {
		let t2 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = t2;
		return res;
	}
	let t3 = splat(16u32);
	let t4 = mul_r(t3, x3);
	let t5 = words8(x1);
	stjf_u32(t4, |j| (x0 as *mut u8).add(t5[j] as usize * 1));
	let t6 = splat(4u32);
	let t7 = add_r(x1, t6);
	let t8 = ld_u32(x0 as *const u8, t7, 1);
	let t9 = splat(1u32);
	let t10 = eor_r(t8, t9);
	let t11 = words8(t7);
	stjf_u32(t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = mul_r(t3, x3);
	let t13 = clt_r(t12, x2);
	res = t13;
	return res;
}

/// `delta_sort_items`.
#[inline(always)]
unsafe fn b9_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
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

/// `delta_sort_items`.
#[inline(always)]
unsafe fn b9_sll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = clt_r(t1, x2);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		t3 = bsl_r(t4, x2, t3);
	}
	{
		let t6 = [Z; 8];
		t3 = bsl_r(t5, t6, t3);
	}
	res = t3;
	return res;
}

/// `delta_wide`.
#[inline(always)]
unsafe fn b10_r5s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: *const u8) -> *const u8 {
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
unsafe fn b10_r5s_f(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add(((((a0).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize).wrapping_add(((((a1).wrapping_mul(36u32)) as u64)).wrapping_mul(4u64) as usize);
	return res;
}

/// `layer_of`.
#[inline(always)]
unsafe fn b11_r0s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> [u8; 64] {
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
	let t0 = b7_r0s_p(l, lid0, live, arg0, x1);
	x2 = t0;
	x3_0 = x2.wrapping_add((x2.wrapping_add(336u64 as usize) as *const u64).read_unaligned() as usize);
	x3_8 = x2.wrapping_add((x2.wrapping_add(344u64 as usize) as *const u64).read_unaligned() as usize);
	x3_16 = x2.wrapping_add((x2.wrapping_add(352u64 as usize) as *const u64).read_unaligned() as usize);
	let t1 = b14_s_p(l, lid0, live, x3_0);
	x3_32 = t1;
	let t2 = b15_s_p(l, lid0, live, x3_0);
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
	let t4 = b16_r0_p(l, lid0, live, arg0);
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
unsafe fn b11_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> [u8; 64] {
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
	let t0 = b7_r0s_f(l, lid0, arg0, x1);
	x2 = t0;
	x3_0 = x2.wrapping_add((x2.wrapping_add(336u64 as usize) as *const u64).read_unaligned() as usize);
	x3_8 = x2.wrapping_add((x2.wrapping_add(344u64 as usize) as *const u64).read_unaligned() as usize);
	x3_16 = x2.wrapping_add((x2.wrapping_add(352u64 as usize) as *const u64).read_unaligned() as usize);
	let t1 = b14_s_f(l, lid0, x3_0);
	x3_32 = t1;
	let t2 = b15_s_f(l, lid0, x3_0);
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
	let t4 = b16_r0_f(l, lid0, arg0);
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

/// `cache_order`.
#[inline(always)]
unsafe fn b12_ssai128_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x2b).wrapping_add((80u64) as usize) as *const u8, t1, 128);
	let t3 = b17_sslai128_p(l, lid0, live, x0, x1, t2, (x2b).wrapping_add((64u64) as usize), x2i);
	res = t3;
	return res;
}

/// `cache_order`.
#[inline(always)]
unsafe fn b12_ssai128_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = iota(x2i);
	let t1 = ld_u32((x2b).wrapping_add((80u64) as usize) as *const u8, t0, 128);
	let t2 = b17_sslai128_f(l, lid0, x0, x1, t1, (x2b).wrapping_add((64u64) as usize), x2i);
	res = t2;
	return res;
}

/// `desc_row`.
#[inline(always)]
unsafe fn b13_r0s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> *const u8 {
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
unsafe fn b13_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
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
unsafe fn b14_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_start`.
#[inline(always)]
unsafe fn b14_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_end`.
#[inline(always)]
unsafe fn b15_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = b14_s_p(l, lid0, live, x0);
	let t1 = b18_ss_p(l, lid0, live, x0, 0u64);
	res = (t0).wrapping_add(t1);
	return res;
}

/// `rel_end`.
#[inline(always)]
unsafe fn b15_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = b14_s_f(l, lid0, x0);
	let t1 = b18_ss_f(l, lid0, x0, 0u64);
	res = (t0).wrapping_add(t1);
	return res;
}

/// `delta_work`.
#[inline(always)]
unsafe fn b16_r0_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8) -> *const u8 {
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
unsafe fn b16_r0_f(l: &Launch, lid0: u32, arg0: *const u8) -> *const u8 {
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

/// `cache_find`.
#[inline(always)]
unsafe fn b17_sslai128_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: [uint32x4_t; 8], x3b: *const u8, x3i: u32) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b19_s_p(l, lid0, live, x0);
	x4 = t0;
	if ((x4) == (0u32)) {
		let t1 = splat(4294967295u32);
		res = t1;
		return res;
	}
	let t2 = b20_s_p(l, lid0, live, x0);
	x5 = t2;
	let t3 = b21_slai128_p(l, lid0, live, x1, x2, x3b, x3i);
	let t4 = splat((x4).wrapping_sub(1u32));
	let t5 = and_r(t3, t4);
	x6 = t5;
	let mut t6 = live;
	loop {
		// Lanes part: each its own rounds.
		let t7 = splat(if true { u32::MAX } else { 0 });
		t6 = and_r(t6, t7);
		if !(any(&t6)) { break; }
		let t8 = splat(4u32);
		let t9 = mul_r(t8, x6);
		let t10 = splat(x5);
		let t11 = add_r(t10, t9);
		let t12 = ix_on(t6, t11);
		let t13 = ld_u32(x0 as *const u8, t12, 1);
		x7 = t13;
		let t14 = [Z; 8];
		let t15 = ceq_r(x7, t14);
		let t16 = and_r(t15, t6);
		if any(&t16) {
			let t17 = splat(4294967295u32);
			res = bsl_r(t6, t17, res);
			live = bic_r(live, t6);
		}
		let t18 = and_r(t6, live);
		if any(&t18) {
			let t19 = b22_slslai128_p(l, lid0, t6, x0, x7, x1, x2, x3b, x3i);
			let t20 = and_r(t19, t6);
			if any(&t20) {
				res = bsl_r(t6, x7, res);
				live = bic_r(live, t6);
			}
		}
		let t21 = and_r(t6, live);
		let t22 = splat(1u32);
		let t23 = add_r(x6, t22);
		let t24 = splat((x4).wrapping_sub(1u32));
		let t25 = and_r(t23, t24);
		x6 = t25;
		t6 = and_r(t6, live);
	}
	res
}

/// `cache_find`.
#[inline(always)]
unsafe fn b17_sslai128_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: [uint32x4_t; 8], x3b: *const u8, x3i: u32) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = b19_s_f(l, lid0, x0);
	x4 = t0;
	if ((x4) == (0u32)) {
		let t1 = splat(4294967295u32);
		res = t1;
		return res;
	}
	let t2 = b20_s_f(l, lid0, x0);
	x5 = t2;
	let t3 = b21_slai128_f(l, lid0, x1, x2, x3b, x3i);
	let t4 = splat((x4).wrapping_sub(1u32));
	let t5 = and_r(t3, t4);
	x6 = t5;
	loop {
		// Full rounds: every lane goes on.
		if !(true) { break; }
		let t6 = splat(4u32);
		let t7 = mul_r(t6, x6);
		let t8 = splat(x5);
		let t9 = add_r(t8, t7);
		let t10 = ld_u32(x0 as *const u8, t9, 1);
		x7 = t10;
		let t11 = [Z; 8];
		let t12 = ceq_r(x7, t11);
		if any(&t12) {
			let t13 = splat(4294967295u32);
			res = t13;
			return res;
		}
		let t14 = b22_slslai128_f(l, lid0, x0, x7, x1, x2, x3b, x3i);
		if any(&t14) {
			res = x7;
			return res;
		}
		let t15 = splat(1u32);
		let t16 = add_r(x6, t15);
		let t17 = splat((x4).wrapping_sub(1u32));
		let t18 = and_r(t16, t17);
		x6 = t18;
	}
	let mut t19 = live;
	loop {
		// Lanes part: each its own rounds.
		let t20 = splat(if true { u32::MAX } else { 0 });
		t19 = and_r(t19, t20);
		if !(any(&t19)) { break; }
		let t21 = splat(4u32);
		let t22 = mul_r(t21, x6);
		let t23 = splat(x5);
		let t24 = add_r(t23, t22);
		let t25 = ix_on(t19, t24);
		let t26 = ld_u32(x0 as *const u8, t25, 1);
		x7 = t26;
		let t27 = [Z; 8];
		let t28 = ceq_r(x7, t27);
		let t29 = and_r(t28, t19);
		if any(&t29) {
			let t30 = splat(4294967295u32);
			res = bsl_r(t19, t30, res);
			live = bic_r(live, t19);
		}
		let t31 = and_r(t19, live);
		if any(&t31) {
			let t32 = b22_slslai128_p(l, lid0, t19, x0, x7, x1, x2, x3b, x3i);
			let t33 = and_r(t32, t19);
			if any(&t33) {
				res = bsl_r(t19, x7, res);
				live = bic_r(live, t19);
			}
		}
		let t34 = and_r(t19, live);
		let t35 = splat(1u32);
		let t36 = add_r(x6, t35);
		let t37 = splat((x4).wrapping_sub(1u32));
		let t38 = and_r(t36, t37);
		x6 = t38;
		t19 = and_r(t19, live);
	}
	res
}

/// `clif_rel_len`.
#[inline(always)]
unsafe fn b18_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64) -> u32 {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b23_ss_p(l, lid0, live, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}

/// `clif_rel_len`.
#[inline(always)]
unsafe fn b18_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64) -> u32 {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b23_ss_f(l, lid0, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}

/// `cache_slots`.
#[inline(always)]
unsafe fn b19_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (((x0.wrapping_add(360u64 as usize) as *const u64).read_unaligned()) as u32);
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = (x0.wrapping_add((((x1).wrapping_add(24u32)) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `cache_slots`.
#[inline(always)]
unsafe fn b19_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x1 = (((x0.wrapping_add(360u64 as usize) as *const u64).read_unaligned()) as u32);
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = (x0.wrapping_add((((x1).wrapping_add(24u32)) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `cache_slots_at`.
#[inline(always)]
unsafe fn b20_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((((x0.wrapping_add(360u64 as usize) as *const u64).read_unaligned()) as u32)).wrapping_add(32u32);
	return res;
}

/// `cache_slots_at`.
#[inline(always)]
unsafe fn b20_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = ((((x0.wrapping_add(360u64 as usize) as *const u64).read_unaligned()) as u32)).wrapping_add(32u32);
	return res;
}

/// `cache_hash`.
#[inline(always)]
unsafe fn b21_slai128_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32, x1: [uint32x4_t; 8], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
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
		let t1 = splat(x4);
		let t2 = clt_r(t1, x1);
		let t3 = and_r(t2, live);
		if !(any(&t3)) { break; }
		let t4 = iota(x2i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32((x2b).wrapping_add(((((x4) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t5, 128);
		let t7 = vdupq_n_s32((((((((16u32).wrapping_mul(x4)) as u64)) as u32)) & 63) as i32);
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t6[r], t7));
		let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t6[r], vsubq_s32(t7, vdupq_n_s32(32))));
		let t10 = cat_w(t8, t9);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x3[r], t10[r]));
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x3[(r + 8)], t10[(r + 8)]));
		let t13 = cat_w(t11, t12);
		x3 = t13;
		let t14 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<8>(x1[r]));
	let t16 = cat_w([Z; 8], t15);
	let t17: u64 = ((x0) as u64);
	let t18 = splat((t17) as u32);
	let t19 = splat(((t17) >> 32) as u32);
	let t20 = eor_r(t18, lo(t16));
	let t21 = eor_r(t19, hi(t16));
	let t22 = cat_w(t20, t21);
	let t23: u64 = 11400714819323198485u64;
	let t24 = splat((t23) as u32);
	let t25 = splat(((t23) >> 32) as u32);
	let t26 = mulhi_r(lo(t22), t24);
	let t27 = mul_r(lo(t22), t24);
	let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t26[r], t22[r], t25[r]), t24[r], t22[(r + 8)]));
	let t29 = cat_w(t27, t28);
	x5 = t29;
	let t30: u64 = 14029467366897019727u64;
	let t31 = splat((t30) as u32);
	let t32 = splat(((t30) >> 32) as u32);
	let t33 = mulhi_r(lo(x3), t31);
	let t34 = mul_r(lo(x3), t31);
	let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t33[r], x3[r], t32[r]), t31[r], x3[(r + 8)]));
	let t36 = cat_w(t34, t35);
	let t37: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[r], t36[r]));
	let t38: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[(r + 8)], t36[(r + 8)]));
	let t39 = cat_w(t37, t38);
	x5 = t39;
	let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<29>(x5[r]), vshlq_n_u32::<3>(x5[(r + 8)])));
	let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x5[(r + 8)]));
	let t42 = cat_w(t40, t41);
	let t43: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[r], t42[r]));
	let t44: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[(r + 8)], t42[(r + 8)]));
	let t45 = cat_w(t43, t44);
	x5 = t45;
	let t46: [uint32x4_t; 8] = hi(x5);
	res = t46;
	return res;
}

/// `cache_hash`.
#[inline(always)]
unsafe fn b21_slai128_f(l: &Launch, lid0: u32, x0: u32, x1: [uint32x4_t; 8], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut x4: u32 = 0;
	let mut x5 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = splat64(0u64);
	x3 = t0;
	x4 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t1 = splat(x4);
		let t2 = clt_r(t1, x1);
		if !(any(&t2)) { break; }
		let t3 = iota(x2i);
		let t4 = ld_u32((x2b).wrapping_add(((((x4) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t3, 128);
		let t5 = vdupq_n_s32((((((((16u32).wrapping_mul(x4)) as u64)) as u32)) & 63) as i32);
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], t5));
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vsubq_s32(t5, vdupq_n_s32(32))));
		let t8 = cat_w(t6, t7);
		let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x3[r], t8[r]));
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x3[(r + 8)], t8[(r + 8)]));
		let t11 = cat_w(t9, t10);
		x3 = t11;
		let t12 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<8>(x1[r]));
	let t14 = cat_w([Z; 8], t13);
	let t15: u64 = ((x0) as u64);
	let t16 = splat((t15) as u32);
	let t17 = splat(((t15) >> 32) as u32);
	let t18 = eor_r(t16, lo(t14));
	let t19 = eor_r(t17, hi(t14));
	let t20 = cat_w(t18, t19);
	let t21: u64 = 11400714819323198485u64;
	let t22 = splat((t21) as u32);
	let t23 = splat(((t21) >> 32) as u32);
	let t24 = mulhi_r(lo(t20), t22);
	let t25 = mul_r(lo(t20), t22);
	let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t24[r], t20[r], t23[r]), t22[r], t20[(r + 8)]));
	let t27 = cat_w(t25, t26);
	x5 = t27;
	let t28: u64 = 14029467366897019727u64;
	let t29 = splat((t28) as u32);
	let t30 = splat(((t28) >> 32) as u32);
	let t31 = mulhi_r(lo(x3), t29);
	let t32 = mul_r(lo(x3), t29);
	let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t31[r], x3[r], t30[r]), t29[r], x3[(r + 8)]));
	let t34 = cat_w(t32, t33);
	let t35: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[r], t34[r]));
	let t36: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[(r + 8)], t34[(r + 8)]));
	let t37 = cat_w(t35, t36);
	x5 = t37;
	let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<29>(x5[r]), vshlq_n_u32::<3>(x5[(r + 8)])));
	let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x5[(r + 8)]));
	let t40 = cat_w(t38, t39);
	let t41: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[r], t40[r]));
	let t42: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[(r + 8)], t40[(r + 8)]));
	let t43 = cat_w(t41, t42);
	x5 = t43;
	let t44: [uint32x4_t; 8] = hi(x5);
	res = t44;
	return res;
}

/// `cache_is_key`.
#[inline(always)]
unsafe fn b22_slslai128_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8], x4b: *const u8, x4i: u32) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = splat(x2);
	let t3 = cne_r(t1, t2);
	let t4 = splat(4u32);
	let t5 = add_r(x1, t4);
	let t6 = ix_on(live, t5);
	let t7 = ld_u32(x0 as *const u8, t6, 1);
	let t8 = cne_r(t7, x3);
	let t9 = orr_r(t3, t8);
	let t10 = and_r(t9, live);
	if any(&t10) {
		let t11 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = t11;
		return res;
	}
	x5 = 0u32;
	let mut t12 = live;
	loop {
		// Lanes part: each its own rounds.
		let t13 = splat(x5);
		let t14 = clt_r(t13, x3);
		t12 = and_r(t12, t14);
		if !(any(&t12)) { break; }
		let t15 = b24_sls_p(l, lid0, t12, x0, x1, x5);
		let t16 = iota(x4i);
		let t17 = ix_on(t12, t16);
		let t18 = ld_u32((x4b).wrapping_add(((((x5) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t17, 128);
		let t19 = cne_r(t15, t18);
		let t20 = and_r(t19, t12);
		if any(&t20) {
			let t21 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t12, t21, res);
			live = bic_r(live, t12);
		}
		let t22 = and_r(t12, live);
		let t23 = x5;
		x5 = (x5).wrapping_add(1u32);
		t12 = and_r(t12, live);
	}
	if any(&live) {
		let t24 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t24, res);
		return res;
	}
	res
}

/// `cache_is_key`.
#[inline(always)]
unsafe fn b22_slslai128_f(l: &Launch, lid0: u32, x0: *const u8, x1: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8], x4b: *const u8, x4i: u32) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = ld_u32(x0 as *const u8, x1, 1);
	let t1 = splat(x2);
	let t2 = cne_r(t0, t1);
	let t3 = splat(4u32);
	let t4 = add_r(x1, t3);
	let t5 = ld_u32(x0 as *const u8, t4, 1);
	let t6 = cne_r(t5, x3);
	let t7 = orr_r(t2, t6);
	if any(&t7) {
		let t8 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = t8;
		return res;
	}
	x5 = 0u32;
	let mut t9 = live;
	loop {
		// Lanes part: each its own rounds.
		let t10 = splat(x5);
		let t11 = clt_r(t10, x3);
		t9 = and_r(t9, t11);
		if !(any(&t9)) { break; }
		let t12 = b24_sls_p(l, lid0, t9, x0, x1, x5);
		let t13 = iota(x4i);
		let t14 = ix_on(t9, t13);
		let t15 = ld_u32((x4b).wrapping_add(((((x5) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t14, 128);
		let t16 = cne_r(t12, t15);
		let t17 = and_r(t16, t9);
		if any(&t17) {
			let t18 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t9, t18, res);
			live = bic_r(live, t9);
		}
		let t19 = and_r(t9, live);
		let t20 = x5;
		x5 = (x5).wrapping_add(1u32);
		t9 = and_r(t9, live);
	}
	if any(&live) {
		let t21 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t21, res);
		return res;
	}
	res
}

/// `clif_rows_len`.
#[inline(always)]
unsafe fn b23_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64) -> u32 {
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
unsafe fn b23_ss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64) -> u32 {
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

/// `cache_col`.
#[inline(always)]
unsafe fn b24_sls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u16(((x0).wrapping_add((8u64) as usize)).wrapping_add(((((2u32).wrapping_mul(x2)) as u64)) as usize) as *const u8, t0, 1);
	res = t1;
	return res;
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn order_passes_again_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "order_passes_again: a group of one SIMD group (32 threads)");
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let x3: *const u8 = *argv.add(3);
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t568: bool = !(arg6).is_null();
	if t568 {
		let mut t569: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t569 {
			t569 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t570: bool = t569;
		if !t570 {
			t570 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t568 = t570;
	}
	if t568 {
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
