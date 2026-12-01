//! `mix_lanes` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Lane `j`'s index in its register's `j`: `[0, 1, 2, 3]`, then `[4, 5, 6, 7]`, ...: a chunk's lanes.
const LANE: [[u32; 4]; 8] = [[0, 1, 2, 3], [4, 5, 6, 7], [8, 9, 10, 11], [12, 13, 14, 15], [16, 17, 18, 19], [20, 21, 22, 23], [24, 25, 26, 27], [28, 29, 30, 31]];

/// Registers: a value's lanes, `8` of them each lane's 32 bits, `16` each lane's 64 (its low halves, then its high).
/// `&`, `|`, `^` and `!` are each register's; `+`, `-` and `*` each lane's.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub(super) struct R<const K: usize>(pub(super) [uint32x4_t; K]);
impl<const K: usize> core::ops::Deref for R<K> {
	type Target = [uint32x4_t; K];
	#[inline(always)]
	fn deref(&self) -> &[uint32x4_t; K] {
		&self.0
	}
}
impl<const K: usize> core::ops::DerefMut for R<K> {
	#[inline(always)]
	fn deref_mut(&mut self) -> &mut [uint32x4_t; K] {
		&mut self.0
	}
}
impl<const K: usize> core::ops::Not for R<K> {
	type Output = R<K>;
	#[inline(always)]
	fn not(self) -> R<K> {
		unsafe { R(core::array::from_fn(|r| vmvnq_u32(self.0[r]))) }
	}
}
impl<const K: usize> core::ops::BitAnd for R<K> {
	type Output = R<K>;
	#[inline(always)]
	fn bitand(self, b: R<K>) -> R<K> {
		unsafe { R(core::array::from_fn(|r| vandq_u32(self.0[r], b.0[r]))) }
	}
}
impl<const K: usize> core::ops::BitOr for R<K> {
	type Output = R<K>;
	#[inline(always)]
	fn bitor(self, b: R<K>) -> R<K> {
		unsafe { R(core::array::from_fn(|r| vorrq_u32(self.0[r], b.0[r]))) }
	}
}
impl<const K: usize> core::ops::BitXor for R<K> {
	type Output = R<K>;
	#[inline(always)]
	fn bitxor(self, b: R<K>) -> R<K> {
		unsafe { R(core::array::from_fn(|r| veorq_u32(self.0[r], b.0[r]))) }
	}
}
impl core::ops::Add for R<8> {
	type Output = R<8>;
	#[inline(always)]
	fn add(self, b: R<8>) -> R<8> {
		unsafe { add_r(self, b) }
	}
}
impl core::ops::Sub for R<8> {
	type Output = R<8>;
	#[inline(always)]
	fn sub(self, b: R<8>) -> R<8> {
		unsafe { sub_r(self, b) }
	}
}
impl core::ops::Mul for R<8> {
	type Output = R<8>;
	#[inline(always)]
	fn mul(self, b: R<8>) -> R<8> {
		unsafe { mul_r(self, b) }
	}
}
impl core::ops::Add for R<16> {
	type Output = R<16>;
	#[inline(always)]
	fn add(self, b: R<16>) -> R<16> {
		unsafe { add64(self, b) }
	}
}
impl core::ops::Sub for R<16> {
	type Output = R<16>;
	#[inline(always)]
	fn sub(self, b: R<16>) -> R<16> {
		unsafe { sub64(self, b) }
	}
}
impl core::ops::Mul for R<16> {
	type Output = R<16>;
	#[inline(always)]
	fn mul(self, b: R<16>) -> R<16> {
		unsafe { mul64(self, b) }
	}
}
const Z8: R<8> = R([Z; 8]);
const Z16: R<16> = R([Z; 16]);

/// Whether a lane of mask `k` is on: a comparison of its bits, which the compiler folds where it knows `k`.
#[inline(always)]
unsafe fn any(k: &R<8>) -> bool {
    let mut x = k[0];
    for r in 1..8 {
        x = vorrq_u32(x, k[r]);
    }
    core::mem::transmute::<uint32x4_t, u128>(x) != 0
}

/// Whether every lane of mask `k` is on, the same way.
#[inline(always)]
unsafe fn all(k: &R<8>) -> bool {
    let mut x = k[0];
    for r in 1..8 {
        x = vandq_u32(x, k[r]);
    }
    core::mem::transmute::<uint32x4_t, u128>(x) == u128::MAX
}

/// Mask `k`'s lanes as bits, lane `j` bit `j`.
#[inline(always)]
unsafe fn bits(k: &R<8>) -> u32 {
    let w = vld1q_u32([1u32, 2, 4, 8].as_ptr());
    let mut b = 0u32;
    for r in 0..8 {
        b |= vaddvq_u32(vandq_u32(k[r], w)) << (4 * r);
    }
    b
}

/// The largest and the least of the lanes of `a`; the largest of those mask `k` has on (0 for one off).
#[inline(always)]
unsafe fn maxv(a: &R<8>) -> u32 {
    let mut m = a[0];
    for r in 1..8 {
        m = vmaxq_u32(m, a[r]);
    }
    vmaxvq_u32(m)
}
#[inline(always)]
unsafe fn minv(a: &R<8>) -> u32 {
    let mut m = a[0];
    for r in 1..8 {
        m = vminq_u32(m, a[r]);
    }
    vminvq_u32(m)
}
#[inline(always)]
unsafe fn maxv_on(k: &R<8>, a: &R<8>) -> u32 {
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
/// The zero register.
const Z: uint32x4_t = unsafe { core::mem::transmute::<[u32; 4], uint32x4_t>([0; 4]) };
/// A value in every lane.
#[inline(always)]
unsafe fn splat(x: u32) -> R<8> {
	R([vdupq_n_u32(x); 8])
}
/// A 64-bit value in every lane: its halves.
#[inline(always)]
unsafe fn splat64(v: u64) -> R<16> {
	R(core::array::from_fn(|r| vdupq_n_u32(if r < 8 { v as u32 } else { (v >> 32) as u32 })))
}
/// Lanes `f + j`.
#[inline(always)]
unsafe fn iota(f: u32) -> R<8> {
	R(core::array::from_fn(|r| vaddq_u32(vdupq_n_u32(f), vld1q_u32(LANE[r].as_ptr()))))
}
/// An array's first registers, and those from its 8th (a 64-bit value's halves).
#[inline(always)]
unsafe fn lo<const N: usize, const M: usize>(a: R<M>) -> R<N> {
	R(core::array::from_fn(|r| a[r]))
}
#[inline(always)]
unsafe fn hi<const N: usize, const M: usize>(a: R<M>) -> R<N> {
	R(core::array::from_fn(|r| a[r + 8]))
}
/// `vcneq_u32` over the registers.
#[inline(always)]
unsafe fn cne_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vcneq_u32(a0[r], a1[r])))
}
/// `vmulhiq_u32` over the registers.
#[inline(always)]
unsafe fn mulhi_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vmulhiq_u32(a0[r], a1[r])))
}
/// `vadcq_u32` over the registers.
#[inline(always)]
unsafe fn adc_r<const N: usize>(a0: R<N>, a1: R<N>, a2: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vadcq_u32(a0[r], a1[r], a2[r])))
}
/// `vsbcq_u32` over the registers.
#[inline(always)]
unsafe fn sbc_r<const N: usize>(a0: R<N>, a1: R<N>, a2: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vsbcq_u32(a0[r], a1[r], a2[r])))
}
/// `vlt64q_u32` over the registers.
#[inline(always)]
unsafe fn lt64_r<const N: usize>(a0: R<N>, a1: R<N>, a2: R<N>, a3: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vlt64q_u32(a0[r], a1[r], a2[r], a3[r])))
}
/// `vlt64sq_u32` over the registers.
#[inline(always)]
unsafe fn lt64s_r<const N: usize>(a0: R<N>, a1: R<N>, a2: R<N>, a3: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vlt64sq_u32(a0[r], a1[r], a2[r], a3[r])))
}
/// `veq64q_u32` over the registers.
#[inline(always)]
unsafe fn eq64_r<const N: usize>(a0: R<N>, a1: R<N>, a2: R<N>, a3: R<N>) -> R<N> {
	R(core::array::from_fn(|r| veq64q_u32(a0[r], a1[r], a2[r], a3[r])))
}
/// `vandq_u32` over the registers.
#[inline(always)]
unsafe fn and_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vandq_u32(a0[r], a1[r])))
}
/// `vorrq_u32` over the registers.
#[inline(always)]
unsafe fn orr_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vorrq_u32(a0[r], a1[r])))
}
/// `veorq_u32` over the registers.
#[inline(always)]
unsafe fn eor_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| veorq_u32(a0[r], a1[r])))
}
/// `vbicq_u32` over the registers.
#[inline(always)]
unsafe fn bic_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vbicq_u32(a0[r], a1[r])))
}
/// `vmvnq_u32` over the registers.
#[inline(always)]
unsafe fn mvn_r<const N: usize>(a0: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vmvnq_u32(a0[r])))
}
/// `vbslq_u32` over the registers.
#[inline(always)]
unsafe fn bsl_r<const N: usize>(a0: R<N>, a1: R<N>, a2: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vbslq_u32(a0[r], a1[r], a2[r])))
}
/// `vaddq_u32` over the registers.
#[inline(always)]
unsafe fn add_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vaddq_u32(a0[r], a1[r])))
}
/// `vsubq_u32` over the registers.
#[inline(always)]
unsafe fn sub_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vsubq_u32(a0[r], a1[r])))
}
/// `vmulq_u32` over the registers.
#[inline(always)]
unsafe fn mul_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vmulq_u32(a0[r], a1[r])))
}
/// `vmlaq_u32` over the registers.
#[inline(always)]
unsafe fn mla_r<const N: usize>(a0: R<N>, a1: R<N>, a2: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vmlaq_u32(a0[r], a1[r], a2[r])))
}
/// `vmaxq_u32` over the registers.
#[inline(always)]
unsafe fn max_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vmaxq_u32(a0[r], a1[r])))
}
/// `vminq_u32` over the registers.
#[inline(always)]
unsafe fn min_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vminq_u32(a0[r], a1[r])))
}
/// `vceqq_u32` over the registers.
#[inline(always)]
unsafe fn ceq_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vceqq_u32(a0[r], a1[r])))
}
/// `vcltq_u32` over the registers.
#[inline(always)]
unsafe fn clt_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vcltq_u32(a0[r], a1[r])))
}
/// `vcleq_u32` over the registers.
#[inline(always)]
unsafe fn cle_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vcleq_u32(a0[r], a1[r])))
}
/// `vcgtq_u32` over the registers.
#[inline(always)]
unsafe fn cgt_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vcgtq_u32(a0[r], a1[r])))
}
/// `vcgeq_u32` over the registers.
#[inline(always)]
unsafe fn cge_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vcgeq_u32(a0[r], a1[r])))
}
/// `vtstq_u32` over the registers.
#[inline(always)]
unsafe fn tst_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vtstq_u32(a0[r], a1[r])))
}
/// `vuzp1q_u32` over the registers.
#[inline(always)]
unsafe fn uzp1_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vuzp1q_u32(a0[r], a1[r])))
}
/// `vuzp2q_u32` over the registers.
#[inline(always)]
unsafe fn uzp2_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	R(core::array::from_fn(|r| vuzp2q_u32(a0[r], a1[r])))
}
/// The lanes' indexes `a` where mask `k` is on, else the largest of those (a lane that does not run loads where one that does
/// does).
#[inline(always)]
unsafe fn ix_on(k: R<8>, a: R<8>) -> R<8> {
	let s = vdupq_n_u32(maxv_on(&k, &a));
	R(core::array::from_fn(|r| vbslq_u32(k[r], a[r], s)))
}
#[inline]
unsafe fn ld_u8(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return R([vdupq_n_u32((b.add(u as usize * s) as *const u8).read_unaligned() as u32); 8]);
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
unsafe fn ld_i8(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return R([vdupq_n_u32((b.add(u as usize * s) as *const i8).read_unaligned() as i32 as u32); 8]);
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
unsafe fn ld_u16(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return R([vdupq_n_u32((b.add(u as usize * s) as *const u16).read_unaligned() as u32); 8]);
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
unsafe fn ld_i16(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return R([vdupq_n_u32((b.add(u as usize * s) as *const i16).read_unaligned() as i32 as u32); 8]);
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
unsafe fn ld_u32(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return R([vdupq_n_u32((b.add(u as usize * s) as *const u32).read_unaligned() as u32); 8]);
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
unsafe fn ld_u64(b: *const u8, ix: R<8>, s: usize) -> R<16> {
	let u = minv(&ix);
	if u == maxv(&ix) {
		let v = (b.add(u as usize * s) as *const u64).read_unaligned();
		return R(core::array::from_fn(|r| vdupq_n_u32(if r < 8 { v as u32 } else { (v >> 32) as u32 })));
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
unsafe fn ldj_u8(mut at: impl FnMut(usize) -> *const u8) -> R<8> {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u8).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline(always)]
unsafe fn lda_u8(a: R<16>, k: R<8>) -> R<8> {
	let at = addrs_w(a, k);
	ldj_u8(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u8(k: R<8>, v: R<8>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words8(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u8).write_unaligned(x[j] as u8);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on `stj_u8`, or in all.
#[inline(always)]
unsafe fn sta_u8(a: R<16>, k: R<8>, v: R<8>) {
	let at = addrs_w(a, k);
	stj_u8(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u8(a: R<16>, v: R<8>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 8]));
	stjf_u8(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u8(v: R<8>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words8(v);
	for j in 0..32 {
		(at(j) as *mut u8).write_unaligned(x[j] as u8);
	}
}
#[inline]
unsafe fn ldj_i8(mut at: impl FnMut(usize) -> *const u8) -> R<8> {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const i8).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs8(g)
}
#[inline(always)]
unsafe fn lda_i8(a: R<16>, k: R<8>) -> R<8> {
	let at = addrs_w(a, k);
	ldj_i8(|j| at[j] as *const u8)
}
#[inline]
unsafe fn ldj_u16(mut at: impl FnMut(usize) -> *const u8) -> R<8> {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline(always)]
unsafe fn lda_u16(a: R<16>, k: R<8>) -> R<8> {
	let at = addrs_w(a, k);
	ldj_u16(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u16(k: R<8>, v: R<8>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words8(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u16).write_unaligned(x[j] as u16);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on `stj_u16`, or in all.
#[inline(always)]
unsafe fn sta_u16(a: R<16>, k: R<8>, v: R<8>) {
	let at = addrs_w(a, k);
	stj_u16(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u16(a: R<16>, v: R<8>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 8]));
	stjf_u16(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u16(v: R<8>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words8(v);
	for j in 0..32 {
		(at(j) as *mut u16).write_unaligned(x[j] as u16);
	}
}
#[inline]
unsafe fn ldj_i16(mut at: impl FnMut(usize) -> *const u8) -> R<8> {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const i16).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs8(g)
}
#[inline(always)]
unsafe fn lda_i16(a: R<16>, k: R<8>) -> R<8> {
	let at = addrs_w(a, k);
	ldj_i16(|j| at[j] as *const u8)
}
#[inline]
unsafe fn ldj_u32(mut at: impl FnMut(usize) -> *const u8) -> R<8> {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline(always)]
unsafe fn lda_u32(a: R<16>, k: R<8>) -> R<8> {
	let at = addrs_w(a, k);
	ldj_u32(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u32(k: R<8>, v: R<8>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words8(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u32).write_unaligned(x[j] as u32);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on `stj_u32`, or in all.
#[inline(always)]
unsafe fn sta_u32(a: R<16>, k: R<8>, v: R<8>) {
	let at = addrs_w(a, k);
	stj_u32(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u32(a: R<16>, v: R<8>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 8]));
	stjf_u32(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u32(v: R<8>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words8(v);
	for j in 0..32 {
		(at(j) as *mut u32).write_unaligned(x[j] as u32);
	}
}
#[inline]
unsafe fn ldj_u64(mut at: impl FnMut(usize) -> *const u8) -> R<16> {
	let mut g = [0u32; 64];
	for j in 0..32 {
		let v = (at(j) as *const u64).read_unaligned();
		g[j] = v as u32;
		g[32 + j] = (v >> 32) as u32;
	}
	regs16(g)
}
#[inline(always)]
unsafe fn lda_u64(a: R<16>, k: R<8>) -> R<16> {
	let at = addrs_w(a, k);
	ldj_u64(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u64(k: R<8>, v: R<16>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words16(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u64).write_unaligned((x[32 + j] as u64) << 32 | x[j] as u64);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on `stj_u64`, or in all.
#[inline(always)]
unsafe fn sta_u64(a: R<16>, k: R<8>, v: R<16>) {
	let at = addrs_w(a, k);
	stj_u64(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u64(a: R<16>, v: R<16>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 8]));
	stjf_u64(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u64(v: R<16>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words16(v);
	for j in 0..32 {
		(at(j) as *mut u64).write_unaligned((x[32 + j] as u64) << 32 | x[j] as u64);
	}
}
/// Where a load reads when no lane of its mask runs (a block entered under a uniform branch none of its lanes
/// takes): zeros, as a store's lanes that are off write to a sink. Its loads' constant offsets lie inside it.
pub(super) static NO_LANE: [u8; 4096] = [0; 4096];
/// Each lane's address of its halves `lo` and `hi`; a lane mask `k` has off, the first on's (none on: `NO_LANE`).
#[inline(always)]
unsafe fn addrs(lo: R<8>, hi: R<8>, k: R<8>) -> [usize; 32] {
	let (l, h, b) = (words8(lo), words8(hi), bits(&k));
	if b == 0 {
		return [NO_LANE.as_ptr() as usize; 32];
	}
	let f = b.trailing_zeros() as usize % 32;
	let mut a = [0usize; 32];
	for j in 0..32 {
		let i = if b >> j & 1 != 0 { j } else { f };
		a[j] = ((h[i] as u64) << 32 | l[i] as u64) as usize;
	}
	a
}
/// Each lane's address of its 64-bit value `a`'s halves `addrs`.
#[inline(always)]
unsafe fn addrs_w(a: R<16>, k: R<8>) -> [usize; 32] {
	addrs(lo(a), hi(a), k)
}
#[inline(always)]
unsafe fn bsl_w(k: R<8>, a: R<16>, b: R<16>) -> R<16> {
	R(core::array::from_fn(|r| vbslq_u32(k[r % 8], a[r], b[r])))
}
/// Each lane's 64-bit values' sum, difference, order and equality, of their halves.
#[inline(always)]
unsafe fn add64(a: R<16>, b: R<16>) -> R<16> {
	R(core::array::from_fn(|r| if r < 8 { vaddq_u32(a[r], b[r]) } else { vadcq_u32(a[r], b[r], vcltq_u32(vaddq_u32(a[r - 8], b[r - 8]), a[r - 8])) }))
}
#[inline(always)]
unsafe fn sub64(a: R<16>, b: R<16>) -> R<16> {
	R(core::array::from_fn(|r| if r < 8 { vsubq_u32(a[r], b[r]) } else { vsbcq_u32(a[r], b[r], vcltq_u32(a[r - 8], b[r - 8])) }))
}
#[inline(always)]
unsafe fn mul64(a: R<16>, b: R<16>) -> R<16> {
	R(core::array::from_fn(|r| if r < 8 { vmulq_u32(a[r], b[r]) } else { vmlaq_u32(vmlaq_u32(vmulhiq_u32(a[r - 8], b[r - 8]), a[r - 8], b[r]), b[r - 8], a[r]) }))
}
#[inline(always)]
unsafe fn shl64(a: R<16>, c: u32) -> R<16> {
	let (c, d) = (vdupq_n_s32((c & 63) as i32), vdupq_n_s32((c & 63) as i32 - 32));
	R(core::array::from_fn(|r| if r < 8 { vshlq_u32(a[r], c) } else { vorrq_u32(vshlq_u32(a[r], c), vshlq_u32(a[r - 8], d)) }))
}
#[inline(always)]
unsafe fn shr64(a: R<16>, c: u32) -> R<16> {
	let (n, u) = (vdupq_n_s32(-((c & 63) as i32)), vdupq_n_s32(32 - (c & 63) as i32));
	R(core::array::from_fn(|r| if r < 8 { vorrq_u32(vshlq_u32(a[r], n), vshlq_u32(a[r + 8], u)) } else { vshlq_u32(a[r], n) }))
}
#[inline(always)]
unsafe fn sar64(a: R<16>, c: u32) -> R<16> {
	let c = c & 63;
	let sr = |x: uint32x4_t, k: i32| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vdupq_n_s32(-k)));
	if c >= 32 {
		return R(core::array::from_fn(|r| if r < 8 { sr(a[r + 8], c as i32 - 32) } else { sr(a[r], 31) }));
	}
	R(core::array::from_fn(|r| if r < 8 { vorrq_u32(vshlq_u32(a[r], vdupq_n_s32(-(c as i32))), vshlq_u32(a[r + 8], vdupq_n_s32(32 - c as i32))) } else { sr(a[r], c as i32) }))
}
#[inline(always)]
unsafe fn shlv64(a: R<16>, c: R<8>) -> R<16> {
	R(core::array::from_fn(|r| {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 8], vdupq_n_u32(63)));
		if r < 8 { vshlq_u32(a[r], c) } else { vorrq_u32(vshlq_u32(a[r], c), vshlq_u32(a[r - 8], vsubq_s32(c, vdupq_n_s32(32)))) }
	}))
}
#[inline(always)]
unsafe fn shrv64(a: R<16>, c: R<8>) -> R<16> {
	R(core::array::from_fn(|r| {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 8], vdupq_n_u32(63)));
		if r < 8 { vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + 8], vsubq_s32(vdupq_n_s32(32), c))) } else { vshlq_u32(a[r], vnegq_s32(c)) }
	}))
}
#[inline(always)]
unsafe fn sarv64(a: R<16>, c: R<8>) -> R<16> {
	let sr = |x: uint32x4_t, k: int32x4_t| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vnegq_s32(k)));
	R(core::array::from_fn(|r| {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 8], vdupq_n_u32(63)));
		if r < 8 {
			let big = vcgeq_s32(c, vdupq_n_s32(32));
			vbslq_u32(big, sr(a[r + 8], vsubq_s32(c, vdupq_n_s32(32))), vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + 8], vsubq_s32(vdupq_n_s32(32), c))))
		} else {
			sr(a[r], c)
		}
	}))
}
/// Each lane's signed 32-bit value as 64 bits.
#[inline(always)]
unsafe fn sx64(a: R<8>) -> R<16> {
	R(core::array::from_fn(|r| if r < 8 { a[r] } else { vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(a[r - 8]))) }))
}
#[inline(always)]
unsafe fn lt64(a: R<16>, b: R<16>) -> R<8> {
	R(core::array::from_fn(|r| vlt64q_u32(a[r], a[r + 8], b[r], b[r + 8])))
}
#[inline(always)]
unsafe fn lt64s(a: R<16>, b: R<16>) -> R<8> {
	R(core::array::from_fn(|r| vlt64sq_u32(a[r], a[r + 8], b[r], b[r + 8])))
}
#[inline(always)]
unsafe fn ge64(a: R<16>, b: R<16>) -> R<8> {
	R(core::array::from_fn(|r| vmvnq_u32(vlt64q_u32(a[r], a[r + 8], b[r], b[r + 8]))))
}
#[inline(always)]
unsafe fn ge64s(a: R<16>, b: R<16>) -> R<8> {
	R(core::array::from_fn(|r| vmvnq_u32(vlt64sq_u32(a[r], a[r + 8], b[r], b[r + 8]))))
}
#[inline(always)]
unsafe fn eq64(a: R<16>, b: R<16>) -> R<8> {
	R(core::array::from_fn(|r| veq64q_u32(a[r], a[r + 8], b[r], b[r + 8])))
}
#[inline(always)]
unsafe fn ne64(a: R<16>, b: R<16>) -> R<8> {
	R(core::array::from_fn(|r| vmvnq_u32(veq64q_u32(a[r], a[r + 8], b[r], b[r + 8]))))
}
#[inline(always)]
unsafe fn cat_w(a: R<8>, b: R<8>) -> R<16> {
	R(core::array::from_fn(|r| if r < 8 { a[r] } else { b[r - 8] }))
}
/// Registers' lanes as words, and words as registers' lanes.
#[inline(always)]
unsafe fn words8(a: R<8>) -> [u32; 32] {
    core::mem::transmute::<R<8>, [u32; 32]>(a)
}
#[inline(always)]
unsafe fn regs8(a: [u32; 32]) -> R<8> {
    core::mem::transmute::<[u32; 32], R<8>>(a)
}
#[inline(always)]
unsafe fn words16(a: R<16>) -> [u32; 64] {
    core::mem::transmute::<R<16>, [u32; 64]>(a)
}
#[inline(always)]
unsafe fn regs16(a: [u32; 64]) -> R<16> {
    core::mem::transmute::<[u32; 64], R<16>>(a)
}

/// `mix_lanes_inner`.
#[inline(always)]
unsafe fn b0_r0r1sg_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x2 as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x5, mut x6] = [Z8; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(gid0);
	let t1 = splat(a0);
	let t2 = cge_r(t0, t1);
	let t3 = live & t2;
	{
		live = live & !t3;
	}
	if any(&live) {
		let mut t4: R<8>;
		if all(&live) {
			let t5 = (arg0 as *const u32).add(gid0 as usize);
			t4 = R([vld1q_u32(t5.add(0)), vld1q_u32(t5.add(4)), vld1q_u32(t5.add(8)), vld1q_u32(t5.add(12)), vld1q_u32(t5.add(16)), vld1q_u32(t5.add(20)), vld1q_u32(t5.add(24)), vld1q_u32(t5.add(28))]);
		} else {
			let t6 = ix_on(live, t0);
			let t7 = arg0 as *const u32;
			let mut t8 = Z8;
			let t9 = words8(t6);
			t8 = ldj_u32(|j| t7.add(t9[j] as usize) as *const u8);
			t4 = t8;
		}
		x4 = t4;
		let t10 = splat(1u32);
		let t11 = x4 & t10;
		let t12 = tst_r(t11, t11);
		let t13 = live & t12;
		{
			let t14 = splat(3u32);
			let t15 = x4 * t14;
			let t16 = t15 + t10;
			x5 = bsl_r(t13, t16, x5);
		}
		let t17 = live & !t12;
		{
			let t18: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
			x5 = bsl_r(t17, t18, x5);
		}
		let t19 = splat(4026531840u32);
		let t20 = clt_r(x4, t19);
		let t21 = live & t20;
		{
			let t22 = x5 + x4;
			x5 = bsl_r(t21, t22, x5);
		}
		let t23 = Z8;
		let t24 = ceq_r(x4, t23);
		let t25 = live & t24;
		{
			let t26 = splat(57005u32);
			x5 = bsl_r(t25, t26, x5);
		}
		let t27 = live & !t24;
		{
			let t28 = splat(7u32);
			let t29 = x5 ^ t28;
			x5 = bsl_r(t27, t29, x5);
		}
		x6 = t23;
		x7 = 0u32;
		x8 = 0u32;
		let mut t30 = live;
		loop {
			// Lanes part: each its own rounds.
			let t31 = splat(15u32);
			let t32 = x4 & t31;
			let t33 = splat(x8);
			let t34 = clt_r(t33, t32);
			t30 = t30 & t34;
			if !any(&t30) { break; }
			let t35 = bits(&t30);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = words8(x4);
					let mut x4_j: u32 = t37[j];
					let t38 = words8(x5);
					let mut x5_j: u32 = t38[j];
					let t39 = words8(x6);
					let mut x6_j: u32 = t39[j];
					let mut x8_j: u32 = x8;
					loop {
						if !(x8_j < (x4_j & 15u32)) { break; }
						x6_j = x6_j.wrapping_add(x8_j.wrapping_mul(x5_j));
						let t40 = x8_j;
						x8_j = x8_j.wrapping_add(1u32);
					}
					let mut t41 = words8(x6);
					t41[j] = x6_j as u32;
					x6 = regs8(t41);
				}
				break;
			}
			let t42 = splat(x8);
			let t43 = t42 * x5;
			let t44 = x6 + t43;
			x6 = bsl_r(t30, t44, x6);
			let t45 = t30 & live;
			let t46 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		loop {
			// Rounds of one condition: every lane goes on.
			if !(x7 < a1) { break; }
			let t47 = splat(31u32);
			let t48 = x6 * t47;
			let t49 = splat(x7);
			x6 = t48 + t49;
			let t50 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t51 = x5 + x6;
		let t52 = (arg1 as *mut u32).add(gid0 as usize);
		if all(&live) {
			vst1q_u32(t52.add(0), t51[0]);
			vst1q_u32(t52.add(4), t51[1]);
			vst1q_u32(t52.add(8), t51[2]);
			vst1q_u32(t52.add(12), t51[3]);
			vst1q_u32(t52.add(16), t51[4]);
			vst1q_u32(t52.add(20), t51[5]);
			vst1q_u32(t52.add(24), t51[6]);
			vst1q_u32(t52.add(28), t51[7]);
		} else {
			stj_u32(live, t51, |j| t52.add(j) as *mut u8);
		}
	}
}

/// `mix_lanes_inner`.
#[inline(always)]
unsafe fn b0_r0r1sg_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x2 as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x5, mut x6] = [Z8; 3];
	let mut live = splat(u32::MAX);
	if ((gid0) as u64 + 31) < ((a0) as u64) {
		let t0 = (arg0 as *const u32).add(gid0 as usize);
		x4 = R([vld1q_u32(t0.add(0)), vld1q_u32(t0.add(4)), vld1q_u32(t0.add(8)), vld1q_u32(t0.add(12)), vld1q_u32(t0.add(16)), vld1q_u32(t0.add(20)), vld1q_u32(t0.add(24)), vld1q_u32(t0.add(28))]);
		let t1 = splat(1u32);
		let t2 = x4 & t1;
		let t3 = tst_r(t2, t2);
		{
			let t4 = splat(3u32);
			let t5 = x4 * t4;
			let t6 = t5 + t1;
			x5 = bsl_r(t3, t6, x5);
		}
		let t7 = !t3;
		{
			let t8: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
			x5 = bsl_r(t7, t8, x5);
		}
		let t9 = splat(4026531840u32);
		let t10 = clt_r(x4, t9);
		if all(&t10) {
			x5 = x5 + x4;
		} else {
			// Lanes part: the chunk's lanes go both ways.
			let t11 = live & t10;
			{
				let t12 = x5 + x4;
				x5 = bsl_r(t11, t12, x5);
			}
		}
		let t13 = Z8;
		let t14 = ceq_r(x4, t13);
		if !any(&t14) {
			let t15 = splat(7u32);
			x5 = x5 ^ t15;
		} else {
			// Lanes part: the chunk's lanes go both ways.
			let t16 = live & t14;
			{
				let t17 = splat(57005u32);
				x5 = bsl_r(t16, t17, x5);
			}
			let t18 = live & !t14;
			{
				let t19 = splat(7u32);
				let t20 = x5 ^ t19;
				x5 = bsl_r(t18, t20, x5);
			}
		}
		x6 = t13;
		x7 = 0u32;
		x8 = 0u32;
		loop {
			// Full rounds: every lane goes on.
			let t21 = splat(15u32);
			let t22 = x4 & t21;
			let t23 = splat(x8);
			let t24 = clt_r(t23, t22);
			if !all(&t24) { break; }
			let t25 = splat(x8);
			let t26 = t25 * x5;
			x6 = x6 + t26;
			let t27 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let mut t28 = live;
		loop {
			// Lanes part: each its own rounds.
			let t29 = splat(15u32);
			let t30 = x4 & t29;
			let t31 = splat(x8);
			let t32 = clt_r(t31, t30);
			t28 = t28 & t32;
			if !any(&t28) { break; }
			let t33 = bits(&t28);
			if t33.count_ones() <= 2 {
				let mut t34 = t33;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = words8(x4);
					let mut x4_j: u32 = t35[j];
					let t36 = words8(x5);
					let mut x5_j: u32 = t36[j];
					let t37 = words8(x6);
					let mut x6_j: u32 = t37[j];
					let mut x8_j: u32 = x8;
					loop {
						if !(x8_j < (x4_j & 15u32)) { break; }
						x6_j = x6_j.wrapping_add(x8_j.wrapping_mul(x5_j));
						let t38 = x8_j;
						x8_j = x8_j.wrapping_add(1u32);
					}
					let mut t39 = words8(x6);
					t39[j] = x6_j as u32;
					x6 = regs8(t39);
				}
				break;
			}
			let t40 = splat(x8);
			let t41 = t40 * x5;
			let t42 = x6 + t41;
			x6 = bsl_r(t28, t42, x6);
			let t43 = t28 & live;
			let t44 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		loop {
			// Rounds of one condition: every lane goes on.
			if !(x7 < a1) { break; }
			let t45 = splat(31u32);
			let t46 = x6 * t45;
			let t47 = splat(x7);
			x6 = t46 + t47;
			let t48 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t49 = x5 + x6;
		let t50 = (arg1 as *mut u32).add(gid0 as usize);
		vst1q_u32(t50.add(0), t49[0]);
		vst1q_u32(t50.add(4), t49[1]);
		vst1q_u32(t50.add(8), t49[2]);
		vst1q_u32(t50.add(12), t49[3]);
		vst1q_u32(t50.add(16), t49[4]);
		vst1q_u32(t50.add(20), t49[5]);
		vst1q_u32(t50.add(24), t49[6]);
		vst1q_u32(t50.add(28), t49[7]);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && ((gid0) as u64) >= ((a0) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t51 = iota(gid0);
		let t52 = splat(a0);
		let t53 = cge_r(t51, t52);
		let t54 = live & t53;
		{
			live = live & !t54;
		}
		if any(&live) {
			let mut t55: R<8>;
			if all(&live) {
				let t56 = (arg0 as *const u32).add(gid0 as usize);
				t55 = R([vld1q_u32(t56.add(0)), vld1q_u32(t56.add(4)), vld1q_u32(t56.add(8)), vld1q_u32(t56.add(12)), vld1q_u32(t56.add(16)), vld1q_u32(t56.add(20)), vld1q_u32(t56.add(24)), vld1q_u32(t56.add(28))]);
			} else {
				let t57 = ix_on(live, t51);
				let t58 = arg0 as *const u32;
				let mut t59 = Z8;
				let t60 = words8(t57);
				t59 = ldj_u32(|j| t58.add(t60[j] as usize) as *const u8);
				t55 = t59;
			}
			x4 = t55;
			let t61 = splat(1u32);
			let t62 = x4 & t61;
			let t63 = tst_r(t62, t62);
			let t64 = live & t63;
			{
				let t65 = splat(3u32);
				let t66 = x4 * t65;
				let t67 = t66 + t61;
				x5 = bsl_r(t64, t67, x5);
			}
			let t68 = live & !t63;
			{
				let t69: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
				x5 = bsl_r(t68, t69, x5);
			}
			let t70 = splat(4026531840u32);
			let t71 = clt_r(x4, t70);
			let t72 = live & t71;
			{
				let t73 = x5 + x4;
				x5 = bsl_r(t72, t73, x5);
			}
			let t74 = Z8;
			let t75 = ceq_r(x4, t74);
			let t76 = live & t75;
			{
				let t77 = splat(57005u32);
				x5 = bsl_r(t76, t77, x5);
			}
			let t78 = live & !t75;
			{
				let t79 = splat(7u32);
				let t80 = x5 ^ t79;
				x5 = bsl_r(t78, t80, x5);
			}
			x6 = t74;
			x7 = 0u32;
			x8 = 0u32;
			let mut t81 = live;
			loop {
				// Lanes part: each its own rounds.
				let t82 = splat(15u32);
				let t83 = x4 & t82;
				let t84 = splat(x8);
				let t85 = clt_r(t84, t83);
				t81 = t81 & t85;
				if !any(&t81) { break; }
				let t86 = bits(&t81);
				if t86.count_ones() <= 2 {
					let mut t87 = t86;
					while t87 != 0 {
						let j = t87.trailing_zeros() as usize;
						t87 &= t87 - 1;
						let t88 = words8(x4);
						let mut x4_j: u32 = t88[j];
						let t89 = words8(x5);
						let mut x5_j: u32 = t89[j];
						let t90 = words8(x6);
						let mut x6_j: u32 = t90[j];
						let mut x8_j: u32 = x8;
						loop {
							if !(x8_j < (x4_j & 15u32)) { break; }
							x6_j = x6_j.wrapping_add(x8_j.wrapping_mul(x5_j));
							let t91 = x8_j;
							x8_j = x8_j.wrapping_add(1u32);
						}
						let mut t92 = words8(x6);
						t92[j] = x6_j as u32;
						x6 = regs8(t92);
					}
					break;
				}
				let t93 = splat(x8);
				let t94 = t93 * x5;
				let t95 = x6 + t94;
				x6 = bsl_r(t81, t95, x6);
				let t96 = t81 & live;
				let t97 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			loop {
				// Rounds of one condition: every lane goes on.
				if !(x7 < a1) { break; }
				let t98 = splat(31u32);
				let t99 = x6 * t98;
				let t100 = splat(x7);
				x6 = t99 + t100;
				let t101 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t102 = x5 + x6;
			let t103 = (arg1 as *mut u32).add(gid0 as usize);
			if all(&live) {
				vst1q_u32(t103.add(0), t102[0]);
				vst1q_u32(t103.add(4), t102[1]);
				vst1q_u32(t103.add(8), t102[2]);
				vst1q_u32(t103.add(12), t102[3]);
				vst1q_u32(t103.add(16), t102[4]);
				vst1q_u32(t103.add(20), t102[5]);
				vst1q_u32(t103.add(24), t102[6]);
				vst1q_u32(t103.add(28), t102[7]);
			} else {
				stj_u32(live, t102, |j| t103.add(j) as *mut u8);
			}
		}
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn mix_lanes_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let x2: *const u8 = *argv.add(2);
	let arg3: *const u8 = (*argv.add(3) as *const *const u8).read_unaligned();
	let x4: u32 = (*argv.add(4) as *const u32).read_unaligned();
	let mut t183: bool = !arg3.is_null();
	if t183 {
		let mut t184: bool = l.group[0] >= (arg3.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t184 {
			t184 = l.group[1] >= (arg3.wrapping_add((x4.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t185: bool = t184;
		if !t185 {
			t185 = l.group[2] >= (arg3.wrapping_add((x4.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t183 = t185;
	}
	if t183 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 32 <= n {
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1sg_f(l, lid0, arg0, arg1, x2);
		}
		lid0 += 32;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t186: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
		let mut live = t186;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1sg_p(l, lid0, live, arg0, arg1, x2);
		}
	}
}
