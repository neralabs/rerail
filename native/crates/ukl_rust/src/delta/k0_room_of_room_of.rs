//! `room_of_room_of` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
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

/// `room_of_room_of_inner`.
#[inline]
unsafe fn b0_r0r1r2sr4r5r8o8sis_f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x19: [[uint32x4_t; 16]; 8] = [[Z; 16]; 8];
	let mut x11 = [Z; 8];
	let mut x12: u32 = 0;
	let mut x13 = [Z; 8];
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x20 = [Z; 16];
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27 = [Z; 16];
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
	let t27 = b4_r0s_f(l, lid0, arg0, (arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = t27;
	let t28 = b4_r0s_f(l, lid0, arg0, (arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = t28;
	let t29 = b4_r0s_f(l, lid0, arg0, (arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = t29;
	let t30 = b4_r0s_f(l, lid0, arg0, (arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = t30;
	let t31 = splat64(0u64);
	x20 = t31;
	x21 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x21) < (8u32))) { break; }
		let t32 = ((((x21) as u64)).wrapping_mul(8u64)) as usize / 8;
		x19[t32] = t31;
		let t33 = x21;
		x21 = (x21).wrapping_add(1u32);
	}
	let t34 = b5_s_f(l, lid0, x16);
	x22 = t34;
	let t35 = b6_s_f(l, lid0, x17);
	x23 = t35;
	x24 = x9;
	loop {
		// Full rounds: every lane goes on.
		let t36 = iota(x24);
		let t37 = splat(x22);
		let t38 = clt_r(t36, t37);
		if !all(&t38) { break; }
		let t39 = b8_si_f(l, lid0, x16, x24);
		let t40: [uint32x4_t; 8] = lo(t39);
		b7_slq8x8_f(l, lid0, x15, t40, &mut x19);
		x24 = x24.wrapping_add(x10);
	}
	let mut t41 = live;
	loop {
		// Lanes part: each its own rounds.
		let t42 = iota(x24);
		let t43 = splat(x22);
		let t44 = clt_r(t42, t43);
		t41 = and_r(t41, t44);
		if !(any(&t41)) { break; }
		let t45 = b8_si_p(l, lid0, t41, x16, x24);
		let t46: [uint32x4_t; 8] = lo(t45);
		b7_slq8x8_p(l, lid0, t41, x15, t46, &mut x19);
		let t47 = and_r(t41, live);
		x24 = x24.wrapping_add(x10);
	}
	x25 = x9;
	loop {
		// Full rounds: every lane goes on.
		let t48 = iota(x25);
		let t49 = splat(x23);
		let t50 = clt_r(t48, t49);
		if !all(&t50) { break; }
		let t51 = b9_r0si_f(l, lid0, arg0, x17, x25);
		let t52 = add_r(lo(x20), t51);
		let t53 = clt_r(t52, lo(x20));
		let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x20[(r + 8)], Z, t53[r]));
		let t55 = cat_w(lo(t52), t54);
		x20 = t55;
		x25 = x25.wrapping_add(x10);
	}
	let mut t56 = live;
	loop {
		// Lanes part: each its own rounds.
		let t57 = iota(x25);
		let t58 = splat(x23);
		let t59 = clt_r(t57, t58);
		t56 = and_r(t56, t59);
		if !(any(&t56)) { break; }
		let t60 = b9_r0si_p(l, lid0, t56, arg0, x17, x25);
		let t61 = add_r(lo(x20), t60);
		let t62 = clt_r(t61, lo(x20));
		let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(x20[(r + 8)], Z, t62[r]));
		let t64 = cat_w(lo(t61), t63);
		x20 = bsl_w(t56, t64, x20);
		let t65 = and_r(t56, live);
		x25 = x25.wrapping_add(x10);
	}
	let t66 = b10_slisr8_f(l, lid0, 0u32, x20, x9, x10, arg8);
	x20 = t66;
	x26 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x26) < (8u32))) { break; }
		let t67 = ((((x26) as u64)).wrapping_mul(8u64)) as usize / 8;
		let t68 = b10_slisr8_f(l, lid0, 0u32, x19[t67], x9, x10, arg8);
		x27 = t68;
		if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		} else if false {
			let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x27[r], x20[r]));
			let t70 = clt_r(t69, lo(x27));
			let t71 = adc_r(hi(x27), hi(x20), t70);
			let t72 = cat_w(lo(t69), t71);
			let t73 = words16(t72);
			{ let j = 31; (x18.wrapping_add((((320u32).wrapping_add((8u32).wrapping_mul(x26))) as u64) as usize) as *mut u64).write_unaligned(((t73[32 + j] as u64) << 32 | t73[j] as u64)); }
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t74 = iota(x9);
			let t75 = ceq_r(t74, t0);
			let t76 = and_r(live, t75);
			{
				let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x27[r], x20[r]));
				let t78 = clt_r(t77, lo(x27));
				let t79 = adc_r(hi(x27), hi(x20), t78);
				let t80 = cat_w(lo(t77), t79);
				let t81 = words16(t80);
				let t82 = bits(&t76);
				if t82 != 0 { let j = 31 - t82.leading_zeros() as usize; (x18.wrapping_add((((320u32).wrapping_add((8u32).wrapping_mul(x26))) as u64) as usize) as *mut u64).write_unaligned(((t81[32 + j] as u64) << 32 | t81[j] as u64)); }
			}
		}
		let t83 = x26;
		x26 = (x26).wrapping_add(1u32);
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
	let t0 = b11_r5s_f(l, lid0, arg5, x1);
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
unsafe fn b4_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	let t0 = b12_r0s_f(l, lid0, arg0, x1);
	res = (t0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	return res;
}

/// `parts_len`.
#[inline(always)]
unsafe fn b5_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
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

/// `room_add`.
#[inline(always)]
unsafe fn b7_slq8x8_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: &mut [[uint32x4_t; 16]; 8]) {
	let mut x3 = [Z; 8];
	let mut x4: u32 = 0;
	let mut x5 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = b13_sl_p(l, lid0, live, x0, x1);
	x3 = t0;
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x3, t1);
	let t3 = and_r(live, t2);
	{
		live = bic_r(live, t3);
	}
	if any(&live) {
		x4 = 0u32;
		let t4 = splat(24u32);
		let t5 = add_r(x3, t4);
		let t6 = ix_on(live, t5);
		let t7 = ld_u32(x0 as *const u8, t6, 1);
		x5 = t7;
		let mut t8 = live;
		loop {
			// Lanes part: each its own rounds.
			let t9 = splat(x4);
			let t10 = clt_r(t9, x5);
			let t11 = splat(if ((x4) < (8u32)) { u32::MAX } else { 0 });
			let t12 = and_r(t10, t11);
			t8 = and_r(t8, t12);
			if !(any(&t8)) { break; }
			let t13 = ((((x4) as u64)).wrapping_mul(8u64)) as usize / 8;
			let t14 = splat(32u32);
			let t15 = add_r(x3, t14);
			let t16 = splat((4u32).wrapping_mul(x4));
			let t17 = add_r(t15, t16);
			let t18 = ix_on(t8, t17);
			let t19 = ld_u32(x0 as *const u8, t18, 1);
			let t20: [uint32x4_t; 8] = lo((*x2)[t13]);
			let t21: [uint32x4_t; 8] = hi((*x2)[t13]);
			let t22 = cat_w(t20, t21);
			let t23 = add_r(lo(t22), t19);
			let t24 = clt_r(t23, lo(t22));
			let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t22[(r + 8)], Z, t24[r]));
			let t26 = cat_w(lo(t23), t25);
			(*x2)[t13] = bsl_w(t8, t26, (*x2)[t13]);
			let t27 = and_r(t8, live);
			let t28 = x4;
			x4 = (x4).wrapping_add(1u32);
		}
	}
}

/// `room_add`.
#[inline(always)]
unsafe fn b7_slq8x8_f(l: &Launch, lid0: u32, x0: *const u8, x1: [uint32x4_t; 8], x2: &mut [[uint32x4_t; 16]; 8]) {
	let mut x3 = [Z; 8];
	let mut x4: u32 = 0;
	let mut x5 = [Z; 8];
	let mut live = splat(u32::MAX);
	let t0 = b13_sl_f(l, lid0, x0, x1);
	x3 = t0;
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x3, t1);
	{
		live = bic_r(live, t2);
	}
	if any(&live) {
		x4 = 0u32;
		let t3 = splat(24u32);
		let t4 = add_r(x3, t3);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(x0 as *const u8, t5, 1);
		x5 = t6;
		let mut t7 = live;
		loop {
			// Lanes part: each its own rounds.
			let t8 = splat(x4);
			let t9 = clt_r(t8, x5);
			let t10 = splat(if ((x4) < (8u32)) { u32::MAX } else { 0 });
			let t11 = and_r(t9, t10);
			t7 = and_r(t7, t11);
			if !(any(&t7)) { break; }
			let t12 = ((((x4) as u64)).wrapping_mul(8u64)) as usize / 8;
			let t13 = splat(32u32);
			let t14 = add_r(x3, t13);
			let t15 = splat((4u32).wrapping_mul(x4));
			let t16 = add_r(t14, t15);
			let t17 = ix_on(t7, t16);
			let t18 = ld_u32(x0 as *const u8, t17, 1);
			let t19: [uint32x4_t; 8] = lo((*x2)[t12]);
			let t20: [uint32x4_t; 8] = hi((*x2)[t12]);
			let t21 = cat_w(t19, t20);
			let t22 = add_r(lo(t21), t18);
			let t23 = clt_r(t22, lo(t21));
			let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t21[(r + 8)], Z, t23[r]));
			let t25 = cat_w(lo(t22), t24);
			(*x2)[t12] = bsl_w(t7, t25, (*x2)[t12]);
			let t26 = and_r(t7, live);
			let t27 = x4;
			x4 = (x4).wrapping_add(1u32);
		}
	}
}

/// `parts_get`.
#[inline(always)]
unsafe fn b8_si_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 16];
	if (8u32) == 8u32 && ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 31 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add(((x1.wrapping_mul(8u32).wrapping_add(336u32)) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		let t3 = vld2q_u32((t1 as *const u32).add(8));
		let t4 = vld2q_u32((t1 as *const u32).add(16));
		let t5 = vld2q_u32((t1 as *const u32).add(24));
		let t6 = vld2q_u32((t1 as *const u32).add(32));
		let t7 = vld2q_u32((t1 as *const u32).add(40));
		let t8 = vld2q_u32((t1 as *const u32).add(48));
		let t9 = vld2q_u32((t1 as *const u32).add(56));
		let t10: [uint32x4_t; 16] = [t2.0, t3.0, t4.0, t5.0, t6.0, t7.0, t8.0, t9.0, t2.1, t3.1, t4.1, t5.1, t6.1, t7.1, t8.1, t9.1];
		t0 = t10;
	} else {
		let mut t11 = [Z; 16];
		if ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 31 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x0 as *const u8).add(((x1.wrapping_mul(8u32).wrapping_add(336u32)) as usize) * 1);
			let t13 = ((8u32) as usize) * 1;
			t11 = ldj_u64(|j| t12.add(j * t13) as *const u8);
		} else {
			let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32)));
			let t15 = ix_on(live, t14);
			let t16 = ld_u64(x0 as *const u8, t15, 1);
			t11 = t16;
		}
		t0 = t11;
	}
	res = t0;
	return res;
}

/// `parts_get`.
#[inline(always)]
unsafe fn b8_si_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> [uint32x4_t; 16] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 16];
	if (8u32) == 8u32 && ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 31 * ((8u32) as u64) <= u32::MAX as u64 {
		let t1 = (x0 as *const u8).add(((x1.wrapping_mul(8u32).wrapping_add(336u32)) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		let t3 = vld2q_u32((t1 as *const u32).add(8));
		let t4 = vld2q_u32((t1 as *const u32).add(16));
		let t5 = vld2q_u32((t1 as *const u32).add(24));
		let t6 = vld2q_u32((t1 as *const u32).add(32));
		let t7 = vld2q_u32((t1 as *const u32).add(40));
		let t8 = vld2q_u32((t1 as *const u32).add(48));
		let t9 = vld2q_u32((t1 as *const u32).add(56));
		let t10: [uint32x4_t; 16] = [t2.0, t3.0, t4.0, t5.0, t6.0, t7.0, t8.0, t9.0, t2.1, t3.1, t4.1, t5.1, t6.1, t7.1, t8.1, t9.1];
		t0 = t10;
	} else {
		let mut t11 = [Z; 16];
		if ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 31 * ((8u32) as u64) <= u32::MAX as u64 {
			let t12 = (x0 as *const u8).add(((x1.wrapping_mul(8u32).wrapping_add(336u32)) as usize) * 1);
			let t13 = ((8u32) as usize) * 1;
			t11 = ldj_u64(|j| t12.add(j * t13) as *const u8);
		} else {
			let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32)));
			let t15 = ld_u64(x0 as *const u8, t14, 1);
			t11 = t15;
		}
		t0 = t11;
	}
	res = t0;
	return res;
}

/// `k0_nodes`.
#[inline(always)]
unsafe fn b9_r0si_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 16];
	if (8u32.wrapping_mul(8u32)) == 8u32 && ((x2.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(8u32).wrapping_add(352u32)) as u64) + 31 * ((8u32.wrapping_mul(8u32)) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add(((x2.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(8u32).wrapping_add(352u32)) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		let t3 = vld2q_u32((t1 as *const u32).add(8));
		let t4 = vld2q_u32((t1 as *const u32).add(16));
		let t5 = vld2q_u32((t1 as *const u32).add(24));
		let t6 = vld2q_u32((t1 as *const u32).add(32));
		let t7 = vld2q_u32((t1 as *const u32).add(40));
		let t8 = vld2q_u32((t1 as *const u32).add(48));
		let t9 = vld2q_u32((t1 as *const u32).add(56));
		let t10: [uint32x4_t; 16] = [t2.0, t3.0, t4.0, t5.0, t6.0, t7.0, t8.0, t9.0, t2.1, t3.1, t4.1, t5.1, t6.1, t7.1, t8.1, t9.1];
		t0 = t10;
	} else {
		let mut t11 = [Z; 16];
		if ((x2.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(8u32).wrapping_add(352u32)) as u64) + 31 * ((8u32.wrapping_mul(8u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x1 as *const u8).add(((x2.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(8u32).wrapping_add(352u32)) as usize) * 1);
			let t13 = ((8u32.wrapping_mul(8u32)) as usize) * 1;
			t11 = ldj_u64(|j| t12.add(j * t13) as *const u8);
		} else {
			let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(8u32).wrapping_add(352u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(8u32))));
			let t15 = ix_on(live, t14);
			let t16 = ld_u64(x1 as *const u8, t15, 1);
			t11 = t16;
		}
		t0 = t11;
	}
	let t17: [uint32x4_t; 8] = lo(t0);
	let t18 = b14_r0l_p(l, lid0, live, arg0, t17);
	let t19: u64 = 328u64;
	let t20 = splat((t19) as u32);
	let t21 = add_r(lo(t18), t20);
	let t22 = clt_r(t21, lo(t18));
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t18[(r + 8)], Z, t22[r]));
	let t24 = cat_w(lo(t21), t23);
	let t25: [uint32x4_t; 8] = lo(t24);
	let t26: [uint32x4_t; 8] = hi(t24);
	let t27 = addrs(t25, t26, live);
	let mut t28 = [Z; 16];
	t28 = ldj_u64(|j| (t27[j] as *const u8) as *const u8);
	let t29: [uint32x4_t; 8] = lo(t28);
	res = t29;
	return res;
}

/// `k0_nodes`.
#[inline(always)]
unsafe fn b9_r0si_f(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: u32) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 16];
	if (8u32.wrapping_mul(8u32)) == 8u32 && ((x2.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(8u32).wrapping_add(352u32)) as u64) + 31 * ((8u32.wrapping_mul(8u32)) as u64) <= u32::MAX as u64 {
		let t1 = (x1 as *const u8).add(((x2.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(8u32).wrapping_add(352u32)) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		let t3 = vld2q_u32((t1 as *const u32).add(8));
		let t4 = vld2q_u32((t1 as *const u32).add(16));
		let t5 = vld2q_u32((t1 as *const u32).add(24));
		let t6 = vld2q_u32((t1 as *const u32).add(32));
		let t7 = vld2q_u32((t1 as *const u32).add(40));
		let t8 = vld2q_u32((t1 as *const u32).add(48));
		let t9 = vld2q_u32((t1 as *const u32).add(56));
		let t10: [uint32x4_t; 16] = [t2.0, t3.0, t4.0, t5.0, t6.0, t7.0, t8.0, t9.0, t2.1, t3.1, t4.1, t5.1, t6.1, t7.1, t8.1, t9.1];
		t0 = t10;
	} else {
		let mut t11 = [Z; 16];
		if ((x2.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(8u32).wrapping_add(352u32)) as u64) + 31 * ((8u32.wrapping_mul(8u32)) as u64) <= u32::MAX as u64 {
			let t12 = (x1 as *const u8).add(((x2.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(8u32).wrapping_add(352u32)) as usize) * 1);
			let t13 = ((8u32.wrapping_mul(8u32)) as usize) * 1;
			t11 = ldj_u64(|j| t12.add(j * t13) as *const u8);
		} else {
			let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(8u32).wrapping_add(352u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(8u32))));
			let t15 = ld_u64(x1 as *const u8, t14, 1);
			t11 = t15;
		}
		t0 = t11;
	}
	let t16: [uint32x4_t; 8] = lo(t0);
	let t17 = b14_r0l_f(l, lid0, arg0, t16);
	let t18: u64 = 328u64;
	let t19 = splat((t18) as u32);
	let t20 = add_r(lo(t17), t19);
	let t21 = clt_r(t20, lo(t17));
	let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t17[(r + 8)], Z, t21[r]));
	let t23 = cat_w(lo(t20), t22);
	let t24: [uint32x4_t; 8] = lo(t23);
	let t25: [uint32x4_t; 8] = hi(t23);
	let t26 = addrs(t24, t25, splat(u32::MAX));
	let mut t27 = [Z; 16];
	t27 = ldj_u64(|j| (t26[j] as *const u8) as *const u8);
	let t28: [uint32x4_t; 8] = lo(t27);
	res = t28;
	return res;
}

/// `ukl_tg_reduce64`.
#[inline(always)]
unsafe fn b10_slisr8_f(l: &Launch, lid0: u32, x0: u32, mut x1: [uint32x4_t; 16], x2: u32, x3: u32, arg8: *const u8) -> [uint32x4_t; 16] {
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
		let t3 = b16_ls_f(l, lid0, x1, x8);
		let t4 = b15_sll_f(l, lid0, x0, x1, t3);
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
		let t16 = b17_sss_f(l, lid0, x0, x9, ((((((arg8.wrapping_add((((((2u32).wrapping_mul(x10)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8.wrapping_add(((((2u32).wrapping_mul(x10)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64))));
		x9 = t16;
		let t17 = x10;
		x10 = (x10).wrapping_add(1u32);
	}
	b3__f(l, lid0);
	let t18 = splat64(x9);
	res = t18;
	return res;
}

/// `delta_wide`.
#[inline(always)]
unsafe fn b11_r5s_f(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add(((((a0).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize).wrapping_add(((((a1).wrapping_mul(36u32)) as u64)).wrapping_mul(4u64) as usize);
	return res;
}

/// `desc_row`.
#[inline(always)]
unsafe fn b12_r0s_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32) -> *const u8 {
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

/// `cache_sizes`.
#[inline(always)]
unsafe fn b13_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t7 = b18_slsai16_p(l, lid0, live, x0, x1, 0u32, (x2.as_mut_ptr() as *const u8), 0u32);
	res = t7;
	return res;
}

/// `cache_sizes`.
#[inline(always)]
unsafe fn b13_sl_f(l: &Launch, lid0: u32, x0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2 = [[0u8; 16]; 32];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	for j in 0..32 { { core::ptr::write_bytes(((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
	let t0 = [Z; 8];
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stjf_u32(t0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 16));
	let t3 = words8(t1);
	stjf_u32(t0, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t3[j] as usize * 16));
	let t4 = words8(t1);
	stjf_u32(t0, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t4[j] as usize * 16));
	let t5 = words8(t1);
	stjf_u32(t0, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t5[j] as usize * 16));
	let t6 = b18_slsai16_f(l, lid0, x0, x1, 0u32, (x2.as_mut_ptr() as *const u8), 0u32);
	res = t6;
	return res;
}

/// `blk`.
#[inline(always)]
unsafe fn b14_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = b19_r0l_p(l, lid0, live, arg0, x1);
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

/// `blk`.
#[inline(always)]
unsafe fn b14_r0l_f(l: &Launch, lid0: u32, arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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

/// `ukl_reduce64`.
#[inline(always)]
unsafe fn b15_sll_f(l: &Launch, lid0: u32, x0: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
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
unsafe fn b16_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 16] {
	let mut x2 = [Z; 8];
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x0);
	let t1 = b20_ls_f(l, lid0, t0, x1);
	x2 = t1;
	let t2: [uint32x4_t; 8] = hi(x0);
	let t3 = b20_ls_f(l, lid0, t2, x1);
	x3 = t3;
	let t4 = cat_w([Z; 8], lo(x3));
	let t5 = orr_r(lo(t4), x2);
	let t6 = cat_w(t5, hi(t4));
	res = t6;
	return res;
}

/// `ukl_reduce64`.
#[inline(always)]
unsafe fn b17_sss_f(l: &Launch, lid0: u32, x0: u32, x1: u64, x2: u64) -> u64 {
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

/// `cache_find`.
#[inline(always)]
unsafe fn b18_slsai16_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: u32, x3b: *const u8, x3i: u32) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = b21_s_p(l, lid0, live, x0);
	x4 = t0;
	if ((x4) == (0u32)) {
		let t1 = splat(4294967295u32);
		res = t1;
		return res;
	}
	let t2 = b22_s_p(l, lid0, live, x0);
	x5 = t2;
	let t3 = b23_lsai16_p(l, lid0, live, x1, x2, x3b, x3i);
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
		let t16 = and_r(t6, t15);
		{
			let t17 = splat(4294967295u32);
			res = bsl_r(t16, t17, res);
			live = bic_r(live, t16);
		}
		let t18 = and_r(t6, live);
		if any(&t18) {
			let t19 = b24_sllsai16_p(l, lid0, t18, x0, x7, x1, x2, x3b, x3i);
			let t20 = and_r(t18, t19);
			{
				res = bsl_r(t20, x7, res);
				live = bic_r(live, t20);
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
unsafe fn b18_slsai16_f(l: &Launch, lid0: u32, x0: *const u8, x1: [uint32x4_t; 8], x2: u32, x3b: *const u8, x3i: u32) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = b21_s_f(l, lid0, x0);
	x4 = t0;
	if ((x4) == (0u32)) {
		let t1 = splat(4294967295u32);
		res = t1;
		return res;
	}
	let t2 = b22_s_f(l, lid0, x0);
	x5 = t2;
	let t3 = b23_lsai16_f(l, lid0, x1, x2, x3b, x3i);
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
		let t16 = and_r(t6, t15);
		{
			let t17 = splat(4294967295u32);
			res = bsl_r(t16, t17, res);
			live = bic_r(live, t16);
		}
		let t18 = and_r(t6, live);
		if any(&t18) {
			let t19 = b24_sllsai16_p(l, lid0, t18, x0, x7, x1, x2, x3b, x3i);
			let t20 = and_r(t18, t19);
			{
				res = bsl_r(t20, x7, res);
				live = bic_r(live, t20);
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

/// `desc_row`.
#[inline(always)]
unsafe fn b19_r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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

/// `desc_row`.
#[inline(always)]
unsafe fn b19_r0l_f(l: &Launch, lid0: u32, arg0: *const u8, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x2: u64 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 16];
	let mut x6 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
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
	let t63: u64 = ((x3) as usize as u64);
	let t64 = splat((t63) as u32);
	let t65 = splat(((t63) >> 32) as u32);
	let t66 = add_r(t64, lo(t62));
	let t67 = clt_r(t66, t64);
	let t68 = adc_r(t65, hi(t62), t67);
	let t69 = cat_w(lo(t66), t68);
	let t70: [uint32x4_t; 8] = lo(t69);
	let t71: [uint32x4_t; 8] = hi(t69);
	let t72 = addrs(t70, t71, splat(u32::MAX));
	let mut t73 = [Z; 8];
	t73 = ldj_u32(|j| (t72[j] as *const u8) as *const u8);
	let t74 = ceq_r(t73, x1);
	let t75 = and_r(t56, t74);
	let mut t76 = [Z; 16];
	let t77 = mvn_r(t75);
	{
		let t78: u64 = 32u64;
		let t79 = splat((t78) as u32);
		let t80 = mulhi_r(lo(x4), t79);
		let t81 = mul_r(lo(x4), t79);
		let t82 = mla_r(t80, t79, hi(x4));
		let t83 = cat_w(t81, t82);
		let t84 = cat_w(t75, t75);
		let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t83[r], t84[r]));
		let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t83[(r + 8)], t84[(r + 8)]));
		let t87 = cat_w(t85, t86);
		let t88: u64 = ((x3) as usize as u64);
		let t89 = splat((t88) as u32);
		let t90 = splat(((t88) >> 32) as u32);
		let t91 = add_r(t89, lo(t87));
		let t92 = clt_r(t91, t89);
		let t93 = adc_r(t90, hi(t87), t92);
		let t94 = cat_w(lo(t91), t93);
		t76 = bsl_w(t75, t94, t76);
	}
	{
		t76 = bsl_w(t77, t0, t76);
	}
	res = t76;
	return res;
}

/// `ukl_sg_shuffle_xor`.
#[inline(always)]
unsafe fn b20_ls_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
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

/// `cache_slots`.
#[inline(always)]
unsafe fn b21_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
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
unsafe fn b21_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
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
unsafe fn b22_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((((x0.wrapping_add(360u64 as usize) as *const u64).read_unaligned()) as u32)).wrapping_add(32u32);
	return res;
}

/// `cache_slots_at`.
#[inline(always)]
unsafe fn b22_s_f(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = ((((x0.wrapping_add(360u64 as usize) as *const u64).read_unaligned()) as u32)).wrapping_add(32u32);
	return res;
}

/// `cache_hash`.
#[inline(always)]
unsafe fn b23_lsai16_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32, x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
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

/// `cache_hash`.
#[inline(always)]
unsafe fn b23_lsai16_f(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32, x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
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
		if !(((x4) < (x1))) { break; }
		let t1 = iota(x2i);
		let t2 = ld_u32((x2b).wrapping_add(((((x4) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t1, 16);
		let t3 = vdupq_n_s32((((((((16u32).wrapping_mul(x4)) as u64)) as u32)) & 63) as i32);
		let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t2[r], t3));
		let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t2[r], vsubq_s32(t3, vdupq_n_s32(32))));
		let t6 = cat_w(t4, t5);
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x3[r], t6[r]));
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x3[(r + 8)], t6[(r + 8)]));
		let t9 = cat_w(t7, t8);
		x3 = t9;
		let t10 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t11: u64 = (((x1) as u64)).wrapping_shl((40u64) as u32);
	let t12 = splat((t11) as u32);
	let t13 = splat(((t11) >> 32) as u32);
	let t14 = eor_r(x0, t12);
	let t15 = cat_w(t14, lo(t13));
	let t16: u64 = 11400714819323198485u64;
	let t17 = splat((t16) as u32);
	let t18 = splat(((t16) >> 32) as u32);
	let t19 = mulhi_r(lo(t15), t17);
	let t20 = mul_r(lo(t15), t17);
	let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t19[r], t15[r], t18[r]), t17[r], t15[(r + 8)]));
	let t22 = cat_w(t20, t21);
	x5 = t22;
	let t23: u64 = 14029467366897019727u64;
	let t24 = splat((t23) as u32);
	let t25 = splat(((t23) >> 32) as u32);
	let t26 = mulhi_r(lo(x3), t24);
	let t27 = mul_r(lo(x3), t24);
	let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vmlaq_u32(t26[r], x3[r], t25[r]), t24[r], x3[(r + 8)]));
	let t29 = cat_w(t27, t28);
	let t30: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[r], t29[r]));
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[(r + 8)], t29[(r + 8)]));
	let t32 = cat_w(t30, t31);
	x5 = t32;
	let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<29>(x5[r]), vshlq_n_u32::<3>(x5[(r + 8)])));
	let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x5[(r + 8)]));
	let t35 = cat_w(t33, t34);
	let t36: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[r], t35[r]));
	let t37: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x5[(r + 8)], t35[(r + 8)]));
	let t38 = cat_w(t36, t37);
	x5 = t38;
	let t39: [uint32x4_t; 8] = hi(x5);
	res = t39;
	return res;
}

/// `cache_is_key`.
#[inline(always)]
unsafe fn b24_sllsai16_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32, x4b: *const u8, x4i: u32) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = cne_r(t1, x2);
	let t3 = splat(4u32);
	let t4 = add_r(x1, t3);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(x0 as *const u8, t5, 1);
	let t7 = splat(x3);
	let t8 = cne_r(t6, t7);
	let t9 = orr_r(t2, t8);
	let t10 = and_r(live, t9);
	{
		let t11 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t10, t11, res);
		live = bic_r(live, t10);
	}
	if any(&live) {
		x5 = 0u32;
		let mut t12 = live;
		loop {
			// Lanes part: each its own rounds.
			let t13 = splat(if ((x5) < (x3)) { u32::MAX } else { 0 });
			t12 = and_r(t12, t13);
			if !(any(&t12)) { break; }
			let t14 = b25_sls_p(l, lid0, t12, x0, x1, x5);
			let t15 = iota(x4i);
			let t16 = ix_on(t12, t15);
			let t17 = ld_u32((x4b).wrapping_add(((((x5) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t16, 16);
			let t18 = cne_r(t14, t17);
			let t19 = and_r(t12, t18);
			{
				let t20 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t19, t20, res);
				live = bic_r(live, t19);
			}
			let t21 = and_r(t12, live);
			let t22 = x5;
			x5 = (x5).wrapping_add(1u32);
			t12 = and_r(t12, live);
		}
		if any(&live) {
			let t23 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t23, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `cache_col`.
#[inline(always)]
unsafe fn b25_sls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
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
pub unsafe fn room_of_room_of_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32, "room_of_room_of: a group of one SIMD group (32 threads)");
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
	let mut t675: bool = !(arg6).is_null();
	if t675 {
		let mut t676: bool = ((l.group[0]) >= ((arg6.wrapping_add((((x7) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t676 {
			t676 = ((l.group[1]) >= ((arg6.wrapping_add(((((x7).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t677: bool = t676;
		if !t677 {
			t677 = ((l.group[2]) >= ((arg6.wrapping_add(((((x7).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t675 = t677;
	}
	if t675 {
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
