//! `order_seal` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `order_seal_inner`.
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
	let mut x11 = [Z; 16];
	let mut x10_100 = [Z; 8];
	let mut x10_112 = [Z; 8];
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
			let t73 = iota(0u32);
			let t74 = ix_on(live, t73);
			let t75 = ld_u32((t72.as_ptr() as *const u8).wrapping_add(100) as *const u8, t74, 128);
			x10_100 = t75;
			let t76 = ix_on(live, t73);
			let t77 = ld_u32((t72.as_ptr() as *const u8).wrapping_add(112) as *const u8, t76, 128);
			x10_112 = t77;
			let t78: u64 = (1u64).wrapping_mul(4u64);
			let t79 = splat((t78) as u32);
			let t80 = splat(((t78) >> 32) as u32);
			let t81 = add_r(lo(arg1_w), t79);
			let t82 = clt_r(t81, lo(arg1_w));
			let t83 = adc_r(hi(arg1_w), t80, t82);
			let t84 = cat_w(lo(t81), t83);
			let t85: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let mut t86 = [Z; 8];
			t86 = ldj_u32(|j| (t85[j] as *const u8) as *const u8);
			let t87 = b4_r0l_p(l, lid0, live, arg0, t86);
			x11 = t87;
			let t88: [uint32x4_t; 8] = lo(x11);
			let t89: [uint32x4_t; 8] = hi(x11);
			let t90 = addrs(t88, t89, live);
			let t91 = splat(384u32);
			let t92 = sub_r(x10_112, t91);
			let t93: u64 = 352u64;
			let t94 = splat((t93) as u32);
			let t95 = add_r(lo(x11), t94);
			let t96 = clt_r(t95, lo(x11));
			let t97: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x11[(r + 8)], Z, t96[r]));
			let t98 = cat_w(lo(t95), t97);
			let t99: [usize; 32] = core::array::from_fn(|j| t90[j].wrapping_add((352u64) as u64 as usize));
			let t100 = words16(t98);
			let t101 = words8(t92);
			let t102 = words8(live);
			for j in 0..32 { if t102[j] != 0 { ((((t100[32 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8) as *mut u64).write_unaligned((((t101[j]) as usize).wrapping_mul(1) as u64)); } }
			b5_ll_p(l, lid0, live, x11, x10_100);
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
	let t0 = b6_ls_f(l, lid0, x0, x1);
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

/// `ord_of`.
#[inline(always)]
unsafe fn b3_r0ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [[u8; 128]; 32] {
	let mut x5 = [[0u8; 128]; 32];
	let mut x4 = [Z; 16];
	let mut x6: u32 = 0;
	let mut x3_0 = [Z; 16];
	let mut x3_8 = [Z; 8];
	let mut x3_12 = [Z; 8];
	let mut live = k;
	let mut res: [[u8; 128]; 32] = [[0u8; 128]; 32];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x2);
	let t1: [uint32x4_t; 8] = hi(x2);
	let t2 = addrs(t0, t1, live);
	let mut t3 = [Z; 16];
	t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = t3;
	let t4: u64 = 8u64;
	let t5 = splat((t4) as u32);
	let t6 = add_r(lo(x2), t5);
	let t7 = clt_r(t6, lo(x2));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t7[r]));
	let t9 = cat_w(lo(t6), t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11: [uint32x4_t; 8] = hi(t9);
	let t12 = addrs(t10, t11, live);
	let mut t13 = [Z; 8];
	t13 = ldj_u32(|j| (t12[j] as *const u8) as *const u8);
	x3_8 = t13;
	let t14: u64 = 12u64;
	let t15 = splat((t14) as u32);
	let t16 = add_r(lo(x2), t15);
	let t17 = clt_r(t16, lo(x2));
	let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x2[(r + 8)], Z, t17[r]));
	let t19 = cat_w(lo(t16), t18);
	let t20: [uint32x4_t; 8] = lo(t19);
	let t21: [uint32x4_t; 8] = hi(t19);
	let t22 = addrs(t20, t21, live);
	let mut t23 = [Z; 8];
	t23 = ldj_u32(|j| (t22[j] as *const u8) as *const u8);
	x3_12 = t23;
	let t24: u64 = (1u64).wrapping_mul(4u64);
	let t25 = splat((t24) as u32);
	let t26 = splat(((t24) >> 32) as u32);
	let t27 = add_r(lo(x1), t25);
	let t28 = clt_r(t27, lo(x1));
	let t29 = adc_r(hi(x1), t26, t28);
	let t30 = cat_w(lo(t27), t29);
	let t31: [uint32x4_t; 8] = lo(t30);
	let t32: [uint32x4_t; 8] = hi(t30);
	let t33 = addrs(t31, t32, live);
	let mut t34 = [Z; 8];
	t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
	let t35 = b4_r0l_p(l, lid0, live, arg0, t34);
	x4 = t35;
	let t36: [uint32x4_t; 8] = lo(x4);
	let t37: [uint32x4_t; 8] = hi(x4);
	let t38 = addrs(t36, t37, live);
	let t39: u64 = (0u64).wrapping_mul(4u64);
	let t40 = splat((t39) as u32);
	let t41 = splat(((t39) >> 32) as u32);
	let t42 = add_r(lo(x1), t40);
	let t43 = clt_r(t42, lo(x1));
	let t44 = adc_r(hi(x1), t41, t43);
	let t45 = cat_w(lo(t42), t44);
	let t46: [uint32x4_t; 8] = lo(t45);
	let t47: [uint32x4_t; 8] = hi(t45);
	let t48 = addrs(t46, t47, live);
	let mut t49 = [Z; 8];
	t49 = ldj_u32(|j| (t48[j] as *const u8) as *const u8);
	let t50 = b7_r0l_p(l, lid0, live, arg0, t49);
	let t51 = words8(live);
	for j in 0..32 { if t51[j] != 0 { core::ptr::copy(((t50.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *mut u8, 64); } }
	let t52 = iota(0u32);
	let t53 = words8(t52);
	stj_u32(live, x3_8, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((80u64) as usize) as *mut u8).add(t53[j] as usize * 128));
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (4u32))) { break; }
		let t54 = splat(x6);
		let t55 = clt_r(t54, x3_8);
		let mut t56 = [Z; 8];
		let t57 = and_r(live, t55);
		let t58 = bic_r(live, t55);
		{
			let t59 = vdupq_n_s32((((((((16u32).wrapping_mul(x6)) as u64)) as u32)) & 63) as i32);
			let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(x3_0[r], vnegq_s32(t59)), vshlq_u32(x3_0[(r + 8)], vsubq_s32(vdupq_n_s32(32), t59))));
			let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3_0[(r + 8)], vnegq_s32(t59)));
			let t62 = cat_w(t60, t61);
			let t63: [uint32x4_t; 8] = lo(t62);
			let t64 = splat(65535u32);
			let t65 = and_r(t63, t64);
			t56 = bsl_r(t57, t65, t56);
		}
		{
			let t66 = [Z; 8];
			t56 = bsl_r(t58, t66, t56);
		}
		let t67 = words8(t52);
		stj_u32(live, t56, |j| ((((x5.as_mut_ptr() as *const u8)).wrapping_add((64u64) as usize)).wrapping_add(((((x6) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t67[j] as usize * 128));
		let t68 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t69 = words8(t52);
	stj_u32(live, x3_12, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((88u64) as usize) as *mut u8).add(t69[j] as usize * 128));
	let t70 = b8_llai128_p(l, lid0, live, x4, x3_12, (x5.as_mut_ptr() as *const u8), 0u32);
	let t71 = splat(4294967295u32);
	let t72 = cne_r(t70, t71);
	let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t72[r]));
	let t74 = words8(t52);
	stj_u8(live, t73, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((120u64) as usize) as *mut u8).add(t74[j] as usize * 128));
	let t75 = ix_on(live, t52);
	let t76 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t75, 128);
	let t77 = ix_on(live, t52);
	let t78 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t77, 128);
	let t79 = sub_r(t76, t78);
	let t80 = words8(t52);
	stj_u32(live, t79, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *mut u8).add(t80[j] as usize * 128));
	let t81 = ix_on(live, t52);
	let t82 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t81, 128);
	let t83 = splat(64u32);
	let t84 = add_r(t82, t83);
	let t85 = splat(1u32);
	let t86 = sub_r(t84, t85);
	let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t86[r], vdupq_n_s32(-6)));
	let t88 = words8(t52);
	stj_u32(live, t87, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((96u64) as usize) as *mut u8).add(t88[j] as usize * 128));
	let t89: u64 = 352u64;
	let t90 = splat((t89) as u32);
	let t91 = add_r(lo(x4), t90);
	let t92 = clt_r(t91, lo(x4));
	let t93: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x4[(r + 8)], Z, t92[r]));
	let t94 = cat_w(lo(t91), t93);
	let t95: [usize; 32] = core::array::from_fn(|j| t38[j].wrapping_add((352u64) as u64 as usize));
	let mut t96 = [Z; 16];
	t96 = ldj_u64(|j| (t95[j] as *const u8) as *const u8);
	let t97: [uint32x4_t; 8] = lo(t96);
	let t98 = splat(384u32);
	let t99 = add_r(t98, t97);
	let t100 = words8(t52);
	stj_u32(live, t99, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *mut u8).add(t100[j] as usize * 128));
	let t101 = ix_on(live, t52);
	let t102 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t101, 128);
	let t103 = splat(32u32);
	let t104 = add_r(t102, t103);
	let t105 = words8(t52);
	stj_u32(live, t104, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((104u64) as usize) as *mut u8).add(t105[j] as usize * 128));
	let t106 = ix_on(live, t52);
	let t107 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((104u64) as usize) as *const u8, t106, 128);
	let t108 = ix_on(live, t52);
	let t109 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t108, 128);
	let t110 = splat(4u32);
	let t111 = mul_r(t110, t109);
	let t112 = splat(7u32);
	let t113 = add_r(t111, t112);
	let t114 = splat(!(7u32));
	let t115 = and_r(t113, t114);
	let t116 = add_r(t107, t115);
	let t117 = words8(t52);
	stj_u32(live, t116, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((108u64) as usize) as *mut u8).add(t117[j] as usize * 128));
	let t118 = ix_on(live, t52);
	let t119 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((108u64) as usize) as *const u8, t118, 128);
	let t120 = ix_on(live, t52);
	let t121 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((96u64) as usize) as *const u8, t120, 128);
	let t122 = splat(8u32);
	let t123 = mul_r(t122, t121);
	let t124 = add_r(t119, t123);
	let t125 = words8(t52);
	stj_u32(live, t124, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((112u64) as usize) as *mut u8).add(t125[j] as usize * 128));
	let t126 = ix_on(live, t52);
	let t127 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((112u64) as usize) as *const u8, t126, 128);
	let t128 = splat(16u32);
	let t129 = add_r(t127, t128);
	let t130 = words8(t52);
	stj_u32(live, t129, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((116u64) as usize) as *mut u8).add(t130[j] as usize * 128));
	for j in 0..32 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b4_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b9_r0l_p(l, lid0, live, arg0, x1);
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

/// `cache_index_one`.
#[inline(always)]
unsafe fn b5_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut x5: [[uint32x4_t; 8]; 4] = [[Z; 8]; 4];
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 8];
	let mut x6: u32 = 0;
	let mut x7 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = b10_l_p(l, lid0, live, x0);
	x2 = t0;
	let t1 = b11_l_p(l, lid0, live, x0);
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
		let t12 = b12_lls_p(l, lid0, live, x0, x1, x6);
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
	let t23 = b13_llq4x4_p(l, lid0, live, t22, x4, &mut x5);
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
unsafe fn b6_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: *const u8) -> [uint32x4_t; 16] {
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

/// `layer_of`.
#[inline(always)]
unsafe fn b7_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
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
	let t0 = b4_r0l_p(l, lid0, live, arg0, x1);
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
	let t49 = b14_l_p(l, lid0, live, x3_0);
	x3_32 = t49;
	let t50 = b15_l_p(l, lid0, live, x3_0);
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
	let t108 = b16_r0_p(l, lid0, live, arg0);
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

/// `cache_order`.
#[inline(always)]
unsafe fn b8_llai128_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x2b).wrapping_add((80u64) as usize) as *const u8, t1, 128);
	let t3 = b17_lllai128_p(l, lid0, live, x0, x1, t2, (x2b).wrapping_add((64u64) as usize), x2i);
	res = t3;
	return res;
}

/// `desc_row`.
#[inline(always)]
unsafe fn b9_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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

/// `cache_slots`.
#[inline(always)]
unsafe fn b10_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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

/// `cache_slots_at`.
#[inline(always)]
unsafe fn b11_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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
unsafe fn b12_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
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
unsafe fn b13_llai128_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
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
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words8(x1);
				let mut x1_j: u32 = t4[j];
				let t5 = words16(x3);
				let mut x3_j: u64 = ((t5[32 + j] as u64) << 32 | t5[j] as u64);
				let mut x4_j: u32 = x4;
				loop {
					if !(((x4_j) < (x1_j))) { break; }
					x3_j = ((x3_j) | ((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(128)).wrapping_add((((x4_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl(((((16u32).wrapping_mul(x4_j)) as u64)) as u32)));
					let t6 = x4_j;
					x4_j = (x4_j).wrapping_add(1u32);
				}
				let mut t7 = words16(x3);
				t7[j] = x3_j as u32;
				t7[32 + j] = (x3_j as u64 >> 32) as u32;
				x3 = regs16(t7);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t8 = splat(x4);
		let t9 = clt_r(t8, x1);
		t1 = and_r(t1, t9);
		if !(any(&t1)) { break; }
		let t10 = iota(x2i);
		let t11 = ix_on(t1, t10);
		let t12 = ld_u32((x2b).wrapping_add(((((x4) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t11, 128);
		let t13 = vdupq_n_s32((((((((16u32).wrapping_mul(x4)) as u64)) as u32)) & 63) as i32);
		let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t12[r], t13));
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t12[r], vsubq_s32(t13, vdupq_n_s32(32))));
		let t16 = cat_w(t14, t15);
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x3[r], t16[r]));
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x3[(r + 8)], t16[(r + 8)]));
		let t19 = cat_w(t17, t18);
		x3 = bsl_w(t1, t19, x3);
		let t20 = and_r(t1, live);
		let t21 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<8>(x1[r]));
	let t23 = cat_w([Z; 8], t22);
	let t24 = eor_r(x0, lo(t23));
	let t25 = cat_w(t24, hi(t23));
	let t26: u64 = 11400714819323198485u64;
	let t27 = splat((t26) as u32);
	let t28 = splat(((t26) >> 32) as u32);
	let t29 = mulhi_r(lo(t25), t27);
	let t30 = mul_r(lo(t25), t27);
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t29[r], t25[r], t28[r]), t27[r], t25[(r + 8)]));
	let t32 = cat_w(t30, t31);
	x5 = t32;
	let t33: u64 = 14029467366897019727u64;
	let t34 = splat((t33) as u32);
	let t35 = splat(((t33) >> 32) as u32);
	let t36 = mulhi_r(lo(x3), t34);
	let t37 = mul_r(lo(x3), t34);
	let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t36[r], x3[r], t35[r]), t34[r], x3[(r + 8)]));
	let t39 = cat_w(t37, t38);
	let t40: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[r], t39[r]));
	let t41: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[(r + 8)], t39[(r + 8)]));
	let t42 = cat_w(t40, t41);
	x5 = t42;
	let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<29>(x5[r]), vshlq_n_u32::<3>(x5[(r + 8)])));
	let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x5[(r + 8)]));
	let t45 = cat_w(t43, t44);
	let t46: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[r], t45[r]));
	let t47: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[(r + 8)], t45[(r + 8)]));
	let t48 = cat_w(t46, t47);
	x5 = t48;
	let t49: [uint32x4_t; 8] = hi(x5);
	res = t49;
	return res;
}

/// `cache_hash`.
#[inline(always)]
unsafe fn b13_llq4x4_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: &mut [[uint32x4_t; 8]; 4]) -> [uint32x4_t; 8] {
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

/// `rel_start`.
#[inline(always)]
unsafe fn b14_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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
unsafe fn b15_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b14_l_p(l, lid0, live, x0);
	let t1 = b18_ls_p(l, lid0, live, x0, 0u64);
	let t2 = add_r(t0, t1);
	res = t2;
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

/// `cache_find`.
#[inline(always)]
unsafe fn b17_lllai128_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3b: *const u8, x3i: u32) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b10_l_p(l, lid0, live, x0);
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
		let t5 = b11_l_p(l, lid0, live, x0);
		x5 = t5;
		let t6 = b13_llai128_p(l, lid0, live, x1, x2, x3b, x3i);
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
				let t27 = b19_llllai128_p(l, lid0, t26, x0, x7, x1, x2, x3b, x3i);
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

/// `clif_rel_len`.
#[inline(always)]
unsafe fn b18_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	let t0 = b20_ls_p(l, lid0, live, x0, x3);
	x4 = t0;
	res = x4;
	return res;
}

/// `cache_is_key`.
#[inline(always)]
unsafe fn b19_llllai128_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4b: *const u8, x4i: u32) -> [uint32x4_t; 8] {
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
	let t19 = cne_r(t18, x3);
	let t20 = orr_r(t8, t19);
	let t21 = and_r(live, t20);
	{
		let t22 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t21, t22, res);
		live = bic_r(live, t21);
	}
	if any(&live) {
		x5 = 0u32;
		let mut t23 = live;
		loop {
			// Lanes part: each its own rounds.
			let t24 = splat(x5);
			let t25 = clt_r(t24, x3);
			t23 = and_r(t23, t25);
			if !(any(&t23)) { break; }
			let t26 = b12_lls_p(l, lid0, t23, x0, x1, x5);
			let t27 = iota(x4i);
			let t28 = ix_on(t23, t27);
			let t29 = ld_u32((x4b).wrapping_add(((((x5) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t28, 128);
			let t30 = cne_r(t26, t29);
			let t31 = and_r(t23, t30);
			{
				let t32 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t31, t32, res);
				live = bic_r(live, t31);
			}
			let t33 = and_r(t23, live);
			let t34 = x5;
			x5 = (x5).wrapping_add(1u32);
			t23 = and_r(t23, live);
		}
		if any(&live) {
			let t35 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t35, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `clif_rows_len`.
#[inline(always)]
unsafe fn b20_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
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
pub unsafe fn order_seal_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "order_seal: a group of one SIMD group (32 threads)");
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let x3: *const u8 = *argv.add(3);
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t947: bool = !(arg6).is_null();
	if t947 {
		let mut t948: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t948 {
			t948 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t949: bool = t948;
		if !t949 {
			t949 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t947 = t949;
	}
	if t947 {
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
