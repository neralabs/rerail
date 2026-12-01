//! `parent_back` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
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

/// `parent_back_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgu5_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9 = Z8;
	let mut live = k;
	x8 = x7 & 31u32;
	x9 = b1_r3sso4_p(l, lid0, live, arg3, a0.wrapping_add(1023u32).checked_div(1024u32).unwrap_or(0).wrapping_add(1u32), 0u32, arg4.wrapping_add(32u64.wrapping_mul(4u64) as usize));
	let t0 = !x9;
	let t1 = live & t0;
	{
		let t2 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<32>(words8(t1)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg4.wrapping_add(96u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(1u32))));
	}
	let t3 = iota(gid0);
	let t4 = iota(x7);
	let t5 = t3 - t4;
	b3_r0r1r2r3sllig_p(l, lid0, live, arg0, arg1, arg2, arg3, a0, x9, t5, x8);
}

/// `parent_back_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgu5_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9 = Z8;
	let mut live = splat(u32::MAX);
	x8 = x7 & 31u32;
	x9 = b1_r3sso4_f(l, lid0, arg3, a0.wrapping_add(1023u32).checked_div(1024u32).unwrap_or(0).wrapping_add(1u32), 0u32, arg4.wrapping_add(32u64.wrapping_mul(4u64) as usize));
	let t0 = !x9;
	{
		let t1 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<32>(words8(t0)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg4.wrapping_add(96u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(1u32))));
	}
	let t2 = iota(gid0);
	let t3 = iota(x7);
	let t4 = t2 - t3;
	b3_r0r1r2r3sllig_f(l, lid0, arg0, arg1, arg2, arg3, a0, x9, t4, x8);
}

/// `ukl_sg_fill`.
#[inline(always)]
unsafe fn b1_r3sso4_p(l: &Launch, lid0: u32, k: R<8>, arg3: *const u8, x1: u32, x2: u32, arg4_x3: *const u8) -> R<8> {
	let mut x4: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7] = [Z8; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x4 = x1.wrapping_add(256u32).wrapping_sub(1u32).checked_div(256u32).unwrap_or(0);
	let mut t0 = live;
	let mut t1 = Z8;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(if true { u32::MAX } else { 0 });
		t0 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t0[r], t1[r]), t2[r])));
		if !any(&t0) { break; }
		let t3 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<32>(words8(t0)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg4_x3.wrapping_add(0u64.wrapping_mul(4u64) as usize) as usize))));
		let t4 = splat(x4);
		let t5 = clt_r(t3, t4);
		let mut t6 = Z8;
		let t7 = t0 & t5;
		let t8 = t0 & !t5;
		if any(&t7) {
			let t9 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<32>(words8(t7)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg4_x3.wrapping_add(0u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(1u32))));
			t6 = bsl_r(t7, t9, t6);
		}
		{
			let t10 = splat(x4);
			t6 = bsl_r(t8, t10, t6);
		}
		x5 = t6;
		let t11 = splat(x4);
		let t12 = cge_r(x5, t11);
		let t13 = t0 & t12;
		if any(&t13) {
			t1 = t1 | t13;
		}
		let t14: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
		if any(&t14) {
			let t15 = splat(256u32);
			let t16 = x5 * t15;
			let t17 = t16 + t15;
			let t18 = splat(x1);
			let t19 = clt_r(t17, t18);
			let mut t20 = Z8;
			let t21 = t14 & t19;
			let t22 = t14 & !t19;
			{
				let t23 = x5 * t15;
				let t24 = t23 + t15;
				t20 = bsl_r(t21, t24, t20);
			}
			{
				let t25 = splat(x1);
				t20 = bsl_r(t22, t25, t20);
			}
			x6 = t20;
			x7 = x5 * t15;
			let mut t26 = t14;
			loop {
				// Lanes part: each its own rounds.
				let t27 = clt_r(x7, x6);
				t26 = t26 & t27;
				if !any(&t26) { break; }
				let t28 = splat(x2);
				let t29 = words8(x7);
				stj_u32(t26, t28, |j| (arg3 as *mut u32).add(t29[j] as usize) as *mut u8);
				let t30 = t26 & live;
				let t31 = x7;
				x7 = x7 - t30;
			}
			::rerail_ukl_lanes::lib_ukl::ukl_fence_device(::rerail_ukl_lanes::of_mask::<32>(words8(t14)));
			let t32 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<32>(words8(t14)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg4_x3.wrapping_add(32u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(1u32))));
		}
		let t33: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
	}
	x8 = 0u32;
	let mut t34 = live;
	loop {
		// Lanes part: each its own rounds.
		let t35 = splat(if x8 < 65536u32 { u32::MAX } else { 0 });
		t34 = t34 & t35;
		if !any(&t34) { break; }
		let t36 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<32>(words8(t34)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg4_x3.wrapping_add(32u64.wrapping_mul(4u64) as usize) as usize))));
		let t37 = splat(x4);
		let t38 = cge_r(t36, t37);
		let t39 = t34 & t38;
		{
			let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t39, t40, res);
			live = live & !t39;
		}
		let t41 = t34 & live;
		let t42 = x8;
		x8 = x8.wrapping_add(1u32);
		t34 = t34 & live;
	}
	if any(&live) {
		let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t43, res);
		live = live & !live;
	}
	res
}

/// `ukl_sg_fill`.
#[inline(always)]
unsafe fn b1_r3sso4_f(l: &Launch, lid0: u32, arg3: *const u8, x1: u32, x2: u32, arg4_x3: *const u8) -> R<8> {
	let mut x4: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7] = [Z8; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	x4 = x1.wrapping_add(256u32).wrapping_sub(1u32).checked_div(256u32).unwrap_or(0);
	let mut t0 = live;
	let mut t1 = Z8;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(if true { u32::MAX } else { 0 });
		t0 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t0[r], t1[r]), t2[r])));
		if !any(&t0) { break; }
		let t3 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<32>(words8(t0)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg4_x3.wrapping_add(0u64.wrapping_mul(4u64) as usize) as usize))));
		let t4 = splat(x4);
		let t5 = clt_r(t3, t4);
		let mut t6 = Z8;
		let t7 = t0 & t5;
		let t8 = t0 & !t5;
		if any(&t7) {
			let t9 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<32>(words8(t7)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg4_x3.wrapping_add(0u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(1u32))));
			t6 = bsl_r(t7, t9, t6);
		}
		{
			let t10 = splat(x4);
			t6 = bsl_r(t8, t10, t6);
		}
		x5 = t6;
		let t11 = splat(x4);
		let t12 = cge_r(x5, t11);
		let t13 = t0 & t12;
		if any(&t13) {
			t1 = t1 | t13;
		}
		let t14: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
		if any(&t14) {
			let t15 = splat(256u32);
			let t16 = x5 * t15;
			let t17 = t16 + t15;
			let t18 = splat(x1);
			let t19 = clt_r(t17, t18);
			let mut t20 = Z8;
			let t21 = t14 & t19;
			let t22 = t14 & !t19;
			{
				let t23 = x5 * t15;
				let t24 = t23 + t15;
				t20 = bsl_r(t21, t24, t20);
			}
			{
				let t25 = splat(x1);
				t20 = bsl_r(t22, t25, t20);
			}
			x6 = t20;
			x7 = x5 * t15;
			let mut t26 = t14;
			loop {
				// Lanes part: each its own rounds.
				let t27 = clt_r(x7, x6);
				t26 = t26 & t27;
				if !any(&t26) { break; }
				let t28 = splat(x2);
				let t29 = words8(x7);
				stj_u32(t26, t28, |j| (arg3 as *mut u32).add(t29[j] as usize) as *mut u8);
				let t30 = t26 & live;
				let t31 = x7;
				x7 = x7 - t30;
			}
			::rerail_ukl_lanes::lib_ukl::ukl_fence_device(::rerail_ukl_lanes::of_mask::<32>(words8(t14)));
			let t32 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<32>(words8(t14)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg4_x3.wrapping_add(32u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(1u32))));
		}
		let t33: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
	}
	x8 = 0u32;
	let mut t34 = live;
	loop {
		// Lanes part: each its own rounds.
		let t35 = splat(if x8 < 65536u32 { u32::MAX } else { 0 });
		t34 = t34 & t35;
		if !any(&t34) { break; }
		let t36 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<32>(words8(t34)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg4_x3.wrapping_add(32u64.wrapping_mul(4u64) as usize) as usize))));
		let t37 = splat(x4);
		let t38 = cge_r(t36, t37);
		let t39 = t34 & t38;
		{
			let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t39, t40, res);
			live = live & !t39;
		}
		let t41 = t34 & live;
		let t42 = x8;
		x8 = x8.wrapping_add(1u32);
		t34 = t34 & live;
	}
	if any(&live) {
		let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t43, res);
		live = live & !live;
	}
	res
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3sllig_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: R<8>, x6: R<8>, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x11: u32 = 0;
	let [mut x9, mut x12, mut x13] = [Z8; 3];
	let [mut x10, mut x14] = [Z16; 2];
	let mut live = k;
	let t0 = !x5;
	let t1 = live & t0;
	if any(&t1) {
		let t2 = iota(gid0);
		let t3 = splat(x4);
		let t4 = clt_r(t2, t3);
		let t5 = t1 & t4;
		{
			let t6 = b7_r0r1sg_p(l, lid0, t5, arg0, arg1, arg0);
			b6_ag4r2l_p(l, lid0, t5, arg2, t6);
		}
		live = live & !t1;
	}
	if any(&live) {
		x9 = splat(4294967295u32);
		let t7 = iota(gid0);
		let t8 = splat(x4);
		let t9 = clt_r(t7, t8);
		let t10 = live & t9;
		{
			x10 = b8_r0r1sg_p(l, lid0, t10, arg0, arg1, arg0);
			let t11 = x10 & splat64(1u64.wrapping_shl(32u64 as u32));
			let t12 = ne64(t11, splat64(0u64));
			let mut t13 = Z8;
			let t14 = t10 & t12;
			let t15 = t10 & !t12;
			{
				let t16: R<8> = lo(x10);
				let t17 = splat(2147483648u32);
				let t18 = t17 | t16;
				t13 = bsl_r(t14, t18, t13);
			}
			{
				let t19: R<8> = lo(x10);
				t13 = bsl_r(t15, t19, t13);
			}
			x9 = bsl_r(t10, t13, x9);
			b6_ag4r2l_p(l, lid0, t10, arg2, x9);
		}
		b9_r3gi_p(l, lid0, live, arg3, x7);
		let t20 = splat(x4);
		let t21 = cge_r(t7, t20);
		let t22 = live & t21;
		{
			live = live & !t22;
		}
		if any(&live) {
			x11 = 0u32;
			let mut t23 = live;
			loop {
				// Lanes part: each its own rounds.
				let t24 = splat(2147483648u32);
				let t25 = x9 & t24;
				let t26 = Z8;
				let t27 = cne_r(t25, t26);
				let t28 = splat(4294967294u32);
				let t29 = clt_r(x9, t28);
				let t30 = t27 & t29;
				let t31: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x11 < 7u32 { u32::MAX } else { 0 }), t30[r])));
				t23 = t23 & t31;
				if !any(&t23) { break; }
				let t32 = splat(2147483647u32);
				x12 = x9 & t32;
				x13 = t28;
				let t33 = regs8(::rerail_ukl_lanes::mask_words(::rerail_ukl_lanes::lib_ukl::ukl_sg_published(::rerail_ukl_lanes::of_mask::<32>(words8(t23)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg3 as usize), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x12)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x6)))));
				let t34 = t23 & t33;
				if any(&t34) {
					let t35 = b11_al4r2_p(l, lid0, t34, arg2, x12);
					x13 = bsl_r(t34, t35, x13);
				}
				let t36 = ceq_r(x13, t28);
				let t37 = t23 & t36;
				{
					x14 = b8_r0r1sl_p(l, lid0, t37, arg0, arg1, arg0, x12);
					let t38 = x14 & splat64(1u64.wrapping_shl(32u64 as u32));
					let t39 = ne64(t38, splat64(0u64));
					let mut t40 = Z8;
					let t41 = t37 & t39;
					let t42 = t37 & !t39;
					{
						let t43: R<8> = lo(x14);
						let t44 = t24 | t43;
						t40 = bsl_r(t41, t44, t40);
					}
					{
						let t45: R<8> = lo(x14);
						t40 = bsl_r(t42, t45, t40);
					}
					x13 = bsl_r(t37, t40, x13);
				}
				x9 = bsl_r(t23, x13, x9);
				let t46 = t23 & live;
				let t47 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t48 = splat(2147483648u32);
			let t49 = x9 & t48;
			let t50 = Z8;
			let t51 = cne_r(t49, t50);
			let t52 = splat(4294967294u32);
			let t53 = clt_r(x9, t52);
			let t54 = t51 & t53;
			let t55 = live & t54;
			{
				let t56 = splat(2147483647u32);
				let t57 = x9 & t56;
				let t58 = b7_r0r1sl_p(l, lid0, t55, arg0, arg1, arg0, t57);
				x9 = bsl_r(t55, t58, x9);
			}
			b6_ag4r2l_p(l, lid0, live, arg2, x9);
		}
	}
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3sllig_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: R<8>, x6: R<8>, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x11: u32 = 0;
	let [mut x9, mut x12, mut x13] = [Z8; 3];
	let [mut x10, mut x14] = [Z16; 2];
	let mut live = splat(u32::MAX);
	let t0 = !x5;
	if any(&t0) {
		let t1 = iota(gid0);
		let t2 = splat(x4);
		let t3 = clt_r(t1, t2);
		let t4 = t0 & t3;
		{
			let t5 = b7_r0r1sg_p(l, lid0, t4, arg0, arg1, arg0);
			b6_ag4r2l_p(l, lid0, t4, arg2, t5);
		}
		live = live & !t0;
	}
	if any(&live) {
		x9 = splat(4294967295u32);
		let t6 = iota(gid0);
		let t7 = splat(x4);
		let t8 = clt_r(t6, t7);
		let t9 = live & t8;
		{
			x10 = b8_r0r1sg_p(l, lid0, t9, arg0, arg1, arg0);
			let t10 = x10 & splat64(1u64.wrapping_shl(32u64 as u32));
			let t11 = ne64(t10, splat64(0u64));
			let mut t12 = Z8;
			let t13 = t9 & t11;
			let t14 = t9 & !t11;
			{
				let t15: R<8> = lo(x10);
				let t16 = splat(2147483648u32);
				let t17 = t16 | t15;
				t12 = bsl_r(t13, t17, t12);
			}
			{
				let t18: R<8> = lo(x10);
				t12 = bsl_r(t14, t18, t12);
			}
			x9 = bsl_r(t9, t12, x9);
			b6_ag4r2l_p(l, lid0, t9, arg2, x9);
		}
		b9_r3gi_p(l, lid0, live, arg3, x7);
		let t19 = splat(x4);
		let t20 = cge_r(t6, t19);
		let t21 = live & t20;
		{
			live = live & !t21;
		}
		if any(&live) {
			x11 = 0u32;
			let mut t22 = live;
			loop {
				// Lanes part: each its own rounds.
				let t23 = splat(2147483648u32);
				let t24 = x9 & t23;
				let t25 = Z8;
				let t26 = cne_r(t24, t25);
				let t27 = splat(4294967294u32);
				let t28 = clt_r(x9, t27);
				let t29 = t26 & t28;
				let t30: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x11 < 7u32 { u32::MAX } else { 0 }), t29[r])));
				t22 = t22 & t30;
				if !any(&t22) { break; }
				let t31 = splat(2147483647u32);
				x12 = x9 & t31;
				x13 = t27;
				let t32 = regs8(::rerail_ukl_lanes::mask_words(::rerail_ukl_lanes::lib_ukl::ukl_sg_published(::rerail_ukl_lanes::of_mask::<32>(words8(t22)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg3 as usize), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x12)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x6)))));
				let t33 = t22 & t32;
				if any(&t33) {
					let t34 = b11_al4r2_p(l, lid0, t33, arg2, x12);
					x13 = bsl_r(t33, t34, x13);
				}
				let t35 = ceq_r(x13, t27);
				let t36 = t22 & t35;
				{
					x14 = b8_r0r1sl_p(l, lid0, t36, arg0, arg1, arg0, x12);
					let t37 = x14 & splat64(1u64.wrapping_shl(32u64 as u32));
					let t38 = ne64(t37, splat64(0u64));
					let mut t39 = Z8;
					let t40 = t36 & t38;
					let t41 = t36 & !t38;
					{
						let t42: R<8> = lo(x14);
						let t43 = t23 | t42;
						t39 = bsl_r(t40, t43, t39);
					}
					{
						let t44: R<8> = lo(x14);
						t39 = bsl_r(t41, t44, t39);
					}
					x13 = bsl_r(t36, t39, x13);
				}
				x9 = bsl_r(t22, x13, x9);
				let t45 = t22 & live;
				let t46 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t47 = splat(2147483648u32);
			let t48 = x9 & t47;
			let t49 = Z8;
			let t50 = cne_r(t48, t49);
			let t51 = splat(4294967294u32);
			let t52 = clt_r(x9, t51);
			let t53 = t50 & t52;
			let t54 = live & t53;
			{
				let t55 = splat(2147483647u32);
				let t56 = x9 & t55;
				let t57 = b7_r0r1sl_p(l, lid0, t54, arg0, arg1, arg0, t56);
				x9 = bsl_r(t54, t57, x9);
			}
			b6_ag4r2l_p(l, lid0, live, arg2, x9);
		}
	}
}

/// `ukl_atomic_store`.
#[inline(always)]
unsafe fn b6_ag4r2l_p(l: &Launch, lid0: u32, k: R<8>, arg2: *const u8, x1: R<8>) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = (arg2 as *mut u32).add(gid0 as usize);
	if all(&live) {
		vst1q_u32(t0.add(0), x1[0]);
		vst1q_u32(t0.add(4), x1[1]);
		vst1q_u32(t0.add(8), x1[2]);
		vst1q_u32(t0.add(12), x1[3]);
		vst1q_u32(t0.add(16), x1[4]);
		vst1q_u32(t0.add(20), x1[5]);
		vst1q_u32(t0.add(24), x1[6]);
		vst1q_u32(t0.add(28), x1[7]);
	} else {
		stj_u32(live, x1, |j| t0.add(j) as *mut u8);
	}
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b7_r0r1sg_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8) -> R<8> {
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z8;
	x4 = b8_r0r1sg_p(l, lid0, live, arg0, arg1, x2);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = x4 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<8> = lo(x4);
		let t4 = b8_r0r1sl_p(l, lid0, t0, arg0, arg1, x2, t3);
		x4 = bsl_w(t0, t4, x4);
	}
	res = lo(x4);
	return res;
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b7_r0r1sl_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: R<8>) -> R<8> {
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z8;
	x4 = b8_r0r1sl_p(l, lid0, live, arg0, arg1, x2, x3);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = x4 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<8> = lo(x4);
		let t4 = b8_r0r1sl_p(l, lid0, t0, arg0, arg1, x2, t3);
		x4 = bsl_w(t0, t4, x4);
	}
	res = lo(x4);
	return res;
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b8_r0r1sg_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8) -> R<16> {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: u32 = 0;
	let [mut x6, mut x7] = [Z8; 2];
	let mut x5 = Z16;
	let mut live = k;
	let mut res = Z16;
	let t0 = iota(gid0);
	let t1 = Z8;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = splat64(4294967295u64);
		res = bsl_w(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		x4 = gid0.wrapping_sub(1u32);
		x5 = if (x4 & 1023u32) <= 992u32 { b12_r0r1si_p(l, lid0, live, arg0, arg1, x2, x4) } else { b12_r0r1si_p(l, lid0, live, arg0, arg1, x2, x4) };
		let t5 = splat(1u32);
		let t6 = lo(x5) & t5;
		let t7 = eq64(cat_w(t6, Z8), splat64(0u64));
		let t8 = live & t7;
		{
			let t9 = iota(x4);
			let t10 = cat_w(lo(t9), Z8);
			res = bsl_w(t8, t10, res);
			live = live & !t8;
		}
		if any(&live) {
			let t11 = shr64(x5, 2u64 as u32);
			x6 = lo(t11);
			let t12 = x6 - t5;
			let t13 = cge_r(t12, t0);
			let t14 = live & t13;
			{
				let t15 = splat64(4294967295u64);
				res = bsl_w(t14, t15, res);
				live = live & !t14;
			}
			if any(&live) {
				x7 = t0 - x6;
				let t16 = splat(2u32);
				let t17 = lo(x5) & t16;
				let t18 = ne64(cat_w(t17, Z8), splat64(0u64));
				let t19 = live & t18;
				{
					let t20 = cat_w(lo(x7), Z8);
					res = bsl_w(t19, t20, res);
					live = live & !t19;
				}
				if any(&live) {
					let t21 = ceq_r(x7, t1);
					let t22 = live & t21;
					{
						let t23 = splat64(4294967295u64);
						res = bsl_w(t22, t23, res);
						live = live & !t22;
					}
					if any(&live) {
						let t24: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t25 = splat(t24 as u32);
						let t26 = splat((t24 >> 32) as u32);
						let t27 = t25 | x7;
						let t28 = cat_w(t27, lo(t26));
						res = bsl_w(live, t28, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b8_r0r1sl_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: R<8>) -> R<16> {
	let [mut x4, mut x6, mut x7] = [Z8; 3];
	let mut x5 = Z16;
	let mut live = k;
	let mut res = Z16;
	let t0 = Z8;
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(1u32);
		x4 = x3 - t4;
		x5 = b12_r0r1sl_p(l, lid0, live, arg0, arg1, x2, x4);
		let t5 = lo(x5) & t4;
		let t6 = eq64(cat_w(t5, Z8), splat64(0u64));
		let t7 = live & t6;
		{
			let t8 = cat_w(lo(x4), Z8);
			res = bsl_w(t7, t8, res);
			live = live & !t7;
		}
		if any(&live) {
			let t9 = shr64(x5, 2u64 as u32);
			x6 = lo(t9);
			let t10 = x6 - t4;
			let t11 = cge_r(t10, x3);
			let t12 = live & t11;
			{
				let t13 = splat64(4294967295u64);
				res = bsl_w(t12, t13, res);
				live = live & !t12;
			}
			if any(&live) {
				x7 = x3 - x6;
				let t14 = splat(2u32);
				let t15 = lo(x5) & t14;
				let t16 = ne64(cat_w(t15, Z8), splat64(0u64));
				let t17 = live & t16;
				{
					let t18 = cat_w(lo(x7), Z8);
					res = bsl_w(t17, t18, res);
					live = live & !t17;
				}
				if any(&live) {
					let t19 = ceq_r(x7, t0);
					let t20 = live & t19;
					{
						let t21 = splat64(4294967295u64);
						res = bsl_w(t20, t21, res);
						live = live & !t20;
					}
					if any(&live) {
						let t22: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t23 = splat(t22 as u32);
						let t24 = splat((t22 >> 32) as u32);
						let t25 = t23 | x7;
						let t26 = cat_w(t25, lo(t24));
						res = bsl_w(live, t26, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `ukl_sg_publish`.
#[inline(always)]
unsafe fn b9_r3gi_p(l: &Launch, lid0: u32, k: R<8>, arg3: *const u8, x2: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = k;
	let t0 = iota(x2);
	let t1 = splat(31u32);
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = iota(gid0);
		let t5: R<8> = R(core::array::from_fn(|r| vshlq_u32(t4[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
		let t6: R<8> = R(core::array::from_fn(|r| vshlq_u32(t4[r], vnegq_s32(vdupq_n_s32((5u32 & 31) as i32)))));
		let t7 = t6 & t1;
		let t8 = splat(1u32);
		let t9: R<8> = R(core::array::from_fn(|r| vshlq_u32(t8[r], vreinterpretq_s32_u32(vandq_u32(t7[r], vdupq_n_u32(31))))));
		let t10 = b13_al4r3l_p(l, lid0, t3, arg3, t5, t9);
	}
}

/// `ukl_atomic_load`.
#[inline(always)]
unsafe fn b11_al4r2_p(l: &Launch, lid0: u32, k: R<8>, arg2: *const u8, x0i: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = arg2 as *const u32;
	let mut t2 = Z8;
	let t3 = words8(t0);
	t2 = ldj_u32(|j| t1.add(t3[j] as usize) as *const u8);
	res = t2;
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b12_r0r1si_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = iota(x3);
	res = b14_r0r1ssl_p(l, lid0, live, arg0, arg1, x2, 0u32, t0);
	return res;
}


/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b12_r0r1sl_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b14_r0r1ssl_p(l, lid0, live, arg0, arg1, x2, 0u32, x3);
	return res;
}

/// `ukl_atomic_or`.
#[inline(always)]
unsafe fn b13_al4r3l_p(l: &Launch, lid0: u32, k: R<8>, arg3: *const u8, x0i: R<8>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let (mut t0, mut t1, mut t2, mut t3) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
	for r in 0..8 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); vst1q_u32(t1.as_mut_ptr().add(4 * r), x0i[r]); vst1q_u32(t2.as_mut_ptr().add(4 * r), x1[r]); }
	for j in 0..32 { if t0[j] != 0 { t3[j] = AtomicU32::from_ptr((arg3 as *mut u8).add(t1[j] as usize * 4) as *mut u32).fetch_or(t2[j], Relaxed); } }
	res = R([vld1q_u32(t3.as_ptr().add(0)), vld1q_u32(t3.as_ptr().add(4)), vld1q_u32(t3.as_ptr().add(8)), vld1q_u32(t3.as_ptr().add(12)), vld1q_u32(t3.as_ptr().add(16)), vld1q_u32(t3.as_ptr().add(20)), vld1q_u32(t3.as_ptr().add(24)), vld1q_u32(t3.as_ptr().add(28))]);
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b14_r0r1ssl_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: R<8>) -> R<16> {
	let mut x5: u32 = 0;
	let mut x7: u64 = 0;
	let mut x6 = Z8;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z16;
	x5 = b15_r0r1ss_p(l, lid0, live, arg0, arg1, x2, x3);
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	x6 = b16_r0r1ssl_p(l, lid0, live, arg0, arg1, x2, 1u32.wrapping_add(x3), t0);
	x7 = ::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5)).0;
	let t1 = splat(1023u32);
	let t2 = x4 & t1;
	let t3 = splat(x5);
	let t4 = t2 * t3;
	let t5 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x6)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t4)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32))));
	x8 = t5 & splat64(x7);
	let t6 = eq64(x8, splat64(x7));
	let mut t7 = Z16;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any(&t8) {
		let t10: R<16>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = words8(x4);
			let mut t13 = [0u32; 64];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = b19_r0r1sss_p(l, lid0, splat(u32::MAX), arg0, arg1, x2, x3.wrapping_add(1u32), t12[j]);
				let t16: u64 = t15;
				t13[j] = t16 as u32;
				t13[32 + j] = (t16 >> 32) as u32;
			}
			t10 = regs16(t13);
		} else {
			t10 = b19_r0r1ssl_p(l, lid0, t8, arg0, arg1, x2, x3.wrapping_add(1u32), x4);
		}
		t7 = bsl_w(t8, t10, t7);
	}
	{
		t7 = bsl_w(t9, x8, t7);
	}
	res = t7;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b15_r0r1ss_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x3) as u32) & 15u32;
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b16_r0r1ssl_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: R<8>) -> R<8> {
	let [mut x5, mut x6] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	let t0 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 40u32);
	let t1 = splat(t0);
	let t2 = x4 * t1;
	let t3 = b21_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 0u32);
	let t4 = splat(t3);
	x5 = t2 + t4;
	if ((x3) == (0u32)) {
		res = x5;
		return res;
	}
	let t5 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 4u32);
	let t6: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t7 = splat(t5);
	let t8 = t7 - t6;
	x6 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t8)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(1024u32))));
	let t9 = b21_r0r1ss_p(l, lid0, live, arg0, arg1, x2, x3);
	let t10 = splat(t9);
	let t11 = x6 * t10;
	res = x5 + t11;
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b19_r0r1sss_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: u32) -> u64 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u64 = 0;
	let mut x18: u64 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x5 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 44u32.wrapping_add(4u32.wrapping_mul(x3)));
	x6 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 60u32.wrapping_add(4u32.wrapping_mul(x3)));
	x7 = x4.wrapping_shr(10u32 as u32);
	let t0 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x7.wrapping_mul(4u32)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32)).0;
	x8 = t0 as u32;
	let t1 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x7.wrapping_mul(4u32).wrapping_add(4u32)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32)).0;
	x9 = t1 as u32;
	let t2 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 4u32);
	x10 = t2.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	x11 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x10.wrapping_sub(x7.wrapping_mul(4u32)))).0;
	x12 = x4.wrapping_shr(8u32 as u32) & 3u32;
	let t3: u32;
	if ((x12) == (0u32)) {
		t3 = 0u32;
	} else {
		let t4 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x8.wrapping_add(2u32.wrapping_mul(x12.wrapping_sub(1u32)))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
		let t5 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(t4), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32)).0;
		t3 = t5 as u32;
	}
	x13 = t3;
	let t6 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x8.wrapping_add(2u32.wrapping_mul(x12))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
	let t7 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(t6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32)).0;
	x14 = t7 as u32;
	x15 = x8.wrapping_add(2u32.wrapping_mul(x11));
	x16 = x4 & 255u32;
	x17 = 9259542123273814144u64;
	x18 = (x16 as u64).wrapping_mul(72340172838076673u64);
	x19 = x13;
	x20 = x13;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(x20 < x14) { break; }
		let t8 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x15.wrapping_add(x20)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
		x21 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(t8), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32)).0;
		x22 = (x21 | x17).wrapping_sub(x18 & (!x17));
		x23 = x17 & (((!x21) & x18) | ((!(x21 ^ x18)) & (!x22)));
		x24 = x14.wrapping_sub(x20);
		let t9: u64;
		if ((x24) >= (8u32)) {
			t9 = x23;
		} else {
			t9 = x23 & 1u64.wrapping_shl((8u32.wrapping_mul(x24) as u64) as u32).wrapping_sub(1u64);
		}
		let t10 = ::rerail_ukl_lanes::lib_ukl::ukl_popcount64(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 32>(t9)).0;
		x19 = x19.wrapping_add(t10);
		x20 = x20.wrapping_add(8u32);
	}
	x13 = x19;
	let t11 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 16u32);
	x25 = t11.wrapping_shr((4u32.wrapping_mul(x3).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t12 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x8.wrapping_add(2u32.wrapping_mul(x11.wrapping_sub(1u32)))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
	let t13 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(t12), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32)).0;
	x26 = t13 as u32;
	x27 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x15.wrapping_add(x26).wrapping_add(x13.wrapping_mul(x25))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x9)).0;
	let t14 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x27), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32)).0;
	let t15 = ::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x25)).0;
	res = t14 & t15;
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b19_r0r1ssl_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: R<8>) -> R<16> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: u64 = 0;
	let mut x25: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x19, mut x20, mut x24, mut x26, mut x27] = [Z8; 14];
	let [mut x18, mut x21, mut x22, mut x23] = [Z16; 4];
	let mut live = k;
	let mut res = Z16;
	x5 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 44u32.wrapping_add(4u32.wrapping_mul(x3)));
	x6 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 60u32.wrapping_add(4u32.wrapping_mul(x3)));
	x7 = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t0 = splat(4u32);
	let t1 = x7 * t0;
	let t2 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x6), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t1)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32))));
	x8 = lo(t2);
	let t3 = x7 * t0;
	let t4 = t3 + t0;
	let t5 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x6), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t4)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32))));
	x9 = lo(t5);
	let t6 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 4u32);
	x10 = t6.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	let t7 = x7 * t0;
	let t8 = splat(x10);
	let t9 = t8 - t7;
	x11 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(4u32), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t9)))));
	let t10: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t11 = splat(3u32);
	x12 = t10 & t11;
	let t12 = Z8;
	let t13 = ceq_r(x12, t12);
	let mut t14 = Z8;
	let t15 = live & t13;
	let t16 = live & !t13;
	{
		t14 = bsl_r(t15, t12, t14);
	}
	if any(&t16) {
		let t17 = splat(1u32);
		let t18 = x12 - t17;
		let t19 = splat(2u32);
		let t20 = t19 * t18;
		let t21 = x8 + t20;
		let t22 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(t16)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t21)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x9)))));
		let t23 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(t16)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t22)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32))));
		let t24: R<8> = lo(t23);
		t14 = bsl_r(t16, t24, t14);
	}
	x13 = t14;
	let t25 = splat(2u32);
	let t26 = t25 * x12;
	let t27 = x8 + t26;
	let t28 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t27)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x9)))));
	let t29 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t28)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32))));
	x14 = lo(t29);
	let t30 = t25 * x11;
	x15 = x8 + t30;
	let t31 = splat(255u32);
	x16 = x4 & t31;
	x17 = 9259542123273814144u64;
	let t32: R<8> = lo(x16);
	x18 = cat_w(t32, Z8) * splat64(72340172838076673u64);
	x19 = x13;
	x20 = x13;
	let mut t33 = live;
	loop {
		// Lanes part: each its own rounds.
		let t34 = clt_r(x20, x14);
		t33 = t33 & t34;
		if !any(&t33) { break; }
		let t35 = x15 + x20;
		let t36 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(t33)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t35)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x9)))));
		x21 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(t33)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t36)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32))));
		let t37 = x21 | splat64(x17);
		let t38 = x18 & splat64(!x17);
		x22 = t37 - t38;
		let t39: R<16> = R(core::array::from_fn(|r| vmvnq_u32(x21[r])));
		let t40 = t39 & x18;
		let t41 = x21 ^ x18;
		let t42 = !t41;
		let t43 = !x22;
		let t44 = t42 & t43;
		let t45 = t40 | t44;
		x23 = splat64(x17) & t45;
		x24 = x14 - x20;
		let t46 = splat(8u32);
		let t47 = cge_r(x24, t46);
		let mut t48 = Z16;
		let t49 = t33 & t47;
		let t50 = t33 & !t47;
		{
			t48 = bsl_w(t49, x23, t48);
		}
		{
			let t51 = t46 * x24;
			let t52: R<8> = lo(t51);
			let t53 = shlv64(splat64(1u64), t52);
			let t54 = t53 - splat64(1u64);
			let t55 = x23 & t54;
			t48 = bsl_w(t50, t55, t48);
		}
		let t56 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_popcount64(::rerail_ukl_lanes::of_mask::<32>(words8(t33)), ::rerail_ukl_lanes::of64::<u64, 32>(core::mem::transmute::<R<16>, [[u32; 32]; 2]>(t48)))));
		let t57 = x19 + t56;
		x19 = bsl_r(t33, t57, x19);
		let t58 = t33 & live;
		x20 = x20 + t46;
	}
	x13 = x19;
	let t59 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 16u32);
	x25 = t59.wrapping_shr((4u32.wrapping_mul(x3).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t60 = splat(1u32);
	let t61 = x11 - t60;
	let t62 = t25 * t61;
	let t63 = x8 + t62;
	let t64 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t63)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x9)))));
	let t65 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t64)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(2u32))));
	x26 = lo(t65);
	let t66 = x15 + x26;
	let t67 = splat(x25);
	let t68 = x13 * t67;
	let t69 = t66 + t68;
	x27 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 32>(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(t69)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x9)))));
	let t70 = core::mem::transmute::<[[u32; 32]; 2], R<16>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x5), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x27)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(8u32))));
	let t71 = ::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 32>(x25)).0;
	res = t70 & splat64(t71);
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b20_r0r1ss_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (arg1.wrapping_add((x3.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b21_r0r1ss_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 20u32.wrapping_add(4u32.wrapping_mul(x3)));
	return res;
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn parent_back_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let arg3: *const u8 = (*argv.add(3) as *const *const u8).read_unaligned();
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let x5: *const u8 = *argv.add(5);
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t613: bool = !arg6.is_null();
	if t613 {
		let mut t614: bool = l.group[0] >= (arg6.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t614 {
			t614 = l.group[1] >= (arg6.wrapping_add((x7.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t615: bool = t614;
		if !t615 {
			t615 = l.group[2] >= (arg6.wrapping_add((x7.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t613 = t615;
	}
	if t613 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 32 <= n {
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2r3r4sgu5_f(l, lid0, arg0, arg1, arg2, arg3, arg4, x5, lid0);
		}
		lid0 += 32;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t616: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
		let mut live = t616;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2r3r4sgu5_p(l, lid0, live, arg0, arg1, arg2, arg3, arg4, x5, lid0);
		}
	}
}
