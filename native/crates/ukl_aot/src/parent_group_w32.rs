//! `parent_group` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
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

/// `parent_group_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2sr6gi_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg6: *const u8, x6: u32, phase: u32, st: *mut u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3 as *const u32).read_unaligned();
	let mut x10: u32 = 0;
	let [mut x7, mut x8] = [Z8; 2];
	let mut x9 = Z16;
	let mut live = k;
	if phase > 0 {
		live = (st as *const R<8>).read_unaligned();
		if !any(&live) { return; }
	}
	if phase == 0 {
		'phase: {
			let t0 = iota(gid0);
			let t1 = iota(x6);
			x7 = t0 - t1;
			x8 = splat(4294967295u32);
			let t2 = splat(a0);
			let t3 = clt_r(t0, t2);
			let t4 = live & t3;
			if any(&t4) {
				x9 = b1_r0r1sg_p(l, lid0, t4, arg0, arg1, arg0);
				let t5 = x9 & splat64(1u64.wrapping_shl(32u64 as u32));
				let t6 = ne64(t5, splat64(0u64));
				let mut t7 = Z8;
				let t8 = t4 & t6;
				let t9 = t4 & !t6;
				{
					let t10: R<8> = lo(x9);
					let t11 = splat(2147483648u32);
					let t12 = t11 | t10;
					t7 = bsl_r(t8, t12, t7);
				}
				{
					let t13: R<8> = lo(x9);
					t7 = bsl_r(t9, t13, t7);
				}
				x8 = bsl_r(t4, t7, x8);
			}
			let t14 = (arg6 as *mut u32).add(x6 as usize);
			if all(&live) {
				vst1q_u32(t14.add(0), x8[0]);
				vst1q_u32(t14.add(4), x8[1]);
				vst1q_u32(t14.add(8), x8[2]);
				vst1q_u32(t14.add(12), x8[3]);
				vst1q_u32(t14.add(16), x8[4]);
				vst1q_u32(t14.add(20), x8[5]);
				vst1q_u32(t14.add(24), x8[6]);
				vst1q_u32(t14.add(28), x8[7]);
			} else {
				stj_u32(live, x8, |j| t14.add(j) as *mut u8);
			}
		}
		(st as *mut R<8>).write_unaligned(live);
		(st.add(256) as *mut R<8>).write_unaligned(x7);
		(st.add(512) as *mut R<8>).write_unaligned(x8);
		(st.add(1024) as *mut u32).write_unaligned(x10);
	}
	if phase == 1 {
		x7 = (st.add(256) as *const R<8>).read_unaligned();
		x8 = (st.add(512) as *const R<8>).read_unaligned();
		x10 = (st.add(1024) as *const u32).read_unaligned();
		'phase: {
			let t15 = iota(gid0);
			let t16 = splat(a0);
			let t17 = cge_r(t15, t16);
			let t18 = live & t17;
			{
				live = live & !t18;
			}
			if any(&live) {
				x10 = 0u32;
				let mut t19 = live;
				loop {
					let t20 = bits(&t19);
					if t20.count_ones() <= 2 {
						let mut t21 = t20;
						while t21 != 0 {
							let j = t21.trailing_zeros() as usize;
							t21 &= t21 - 1;
							let t22 = words8(x7);
							let mut x7_j: u32 = t22[j];
							let t23 = words8(x8);
							let mut x8_j: u32 = t23[j];
							let mut x10_j: u32 = x10;
							loop {
								let mut t24: bool = x10_j < 7u32;
								if t24 {
									t24 = x8_j != 4294967295u32;
								}
								let mut t25: bool = t24;
								if t25 {
									t25 = (x8_j & 2147483648u32) != 0u32;
								}
								let mut t26: bool = t25;
								if t26 {
									t26 = (x8_j & 2147483647u32) >= x7_j;
								}
								if !t26 { break; }
								x8_j = (arg6.wrapping_add(((x8_j & 2147483647u32).wrapping_sub(x7_j) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t27 = x10_j;
								x10_j = x10_j.wrapping_add(1u32);
							}
							let mut t28 = words8(x8);
							t28[j] = x8_j as u32;
							x8 = regs8(t28);
						}
						break;
					}
					// Lanes part: each its own rounds.
					let t29 = splat(4294967295u32);
					let t30 = cne_r(x8, t29);
					let t31: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x10 < 7u32 { u32::MAX } else { 0 }), t30[r])));
					let t32 = splat(2147483648u32);
					let t33 = x8 & t32;
					let t34 = Z8;
					let t35 = cne_r(t33, t34);
					let t36 = t31 & t35;
					let t37 = splat(2147483647u32);
					let t38 = x8 & t37;
					let t39 = cge_r(t38, x7);
					let t40 = t36 & t39;
					t19 = t19 & t40;
					if !any(&t19) { break; }
					let t41 = x8 & t37;
					let t42 = t41 - x7;
					let t43 = ix_on(t19, t42);
					let t44 = arg6 as *const u32;
					let mut t45 = Z8;
					let t46 = words8(t43);
					t45 = ldj_u32(|j| t44.add(t46[j] as usize) as *const u8);
					x8 = bsl_r(t19, t45, x8);
					let t47 = t19 & live;
					let t48 = x10;
					x10 = x10.wrapping_add(1u32);
				}
				let t49 = splat(4294967295u32);
				let t50 = cne_r(x8, t49);
				let t51 = splat(2147483648u32);
				let t52 = x8 & t51;
				let t53 = Z8;
				let t54 = cne_r(t52, t53);
				let t55 = t50 & t54;
				let t56 = live & t55;
				if any(&t56) {
					let t57 = splat(2147483647u32);
					let t58 = x8 & t57;
					let t59 = b3_r0r1sl_p(l, lid0, t56, arg0, arg1, arg0, t58);
					x8 = bsl_r(t56, t59, x8);
				}
				let t60 = (arg2 as *mut u32).add(gid0 as usize);
				if all(&live) {
					vst1q_u32(t60.add(0), x8[0]);
					vst1q_u32(t60.add(4), x8[1]);
					vst1q_u32(t60.add(8), x8[2]);
					vst1q_u32(t60.add(12), x8[3]);
					vst1q_u32(t60.add(16), x8[4]);
					vst1q_u32(t60.add(20), x8[5]);
					vst1q_u32(t60.add(24), x8[6]);
					vst1q_u32(t60.add(28), x8[7]);
				} else {
					stj_u32(live, x8, |j| t60.add(j) as *mut u8);
				}
			}
		}
	}
}

/// `parent_group_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2sr6gi_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg6: *const u8, x6: u32, phase: u32, st: *mut u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3 as *const u32).read_unaligned();
	let mut x10: u32 = 0;
	let [mut x7, mut x8] = [Z8; 2];
	let mut x9 = Z16;
	let mut live = splat(u32::MAX);
	if phase > 0 {
		live = (st as *const R<8>).read_unaligned();
		if !any(&live) { return; }
	}
	if phase == 0 {
		'phase: {
			let t0 = iota(gid0);
			let t1 = iota(x6);
			x7 = t0 - t1;
			x8 = splat(4294967295u32);
			if (((gid0) as u64 + 31) <= u32::MAX as u64 && ((gid0) as u64) >= ((a0) as u64)) {
			} else if ((gid0) as u64 + 31) < ((a0) as u64) {
				x9 = b1_r0r1sg_f(l, lid0, arg0, arg1, arg0);
				let t2 = x9 & splat64(1u64.wrapping_shl(32u64 as u32));
				let t3 = ne64(t2, splat64(0u64));
				let mut t4 = Z8;
				let t5 = !t3;
				{
					let t6: R<8> = lo(x9);
					let t7 = splat(2147483648u32);
					let t8 = t7 | t6;
					t4 = bsl_r(t3, t8, t4);
				}
				{
					let t9: R<8> = lo(x9);
					t4 = bsl_r(t5, t9, t4);
				}
				x8 = t4;
			} else {
				// Lanes part: the chunk's lanes on both sides of the bound.
				let t10 = splat(a0);
				let t11 = clt_r(t0, t10);
				let t12 = live & t11;
				if any(&t12) {
					x9 = b1_r0r1sg_p(l, lid0, t12, arg0, arg1, arg0);
					let t13 = x9 & splat64(1u64.wrapping_shl(32u64 as u32));
					let t14 = ne64(t13, splat64(0u64));
					let mut t15 = Z8;
					let t16 = t12 & t14;
					let t17 = t12 & !t14;
					{
						let t18: R<8> = lo(x9);
						let t19 = splat(2147483648u32);
						let t20 = t19 | t18;
						t15 = bsl_r(t16, t20, t15);
					}
					{
						let t21: R<8> = lo(x9);
						t15 = bsl_r(t17, t21, t15);
					}
					x8 = bsl_r(t12, t15, x8);
				}
			}
			let t22 = (arg6 as *mut u32).add(x6 as usize);
			vst1q_u32(t22.add(0), x8[0]);
			vst1q_u32(t22.add(4), x8[1]);
			vst1q_u32(t22.add(8), x8[2]);
			vst1q_u32(t22.add(12), x8[3]);
			vst1q_u32(t22.add(16), x8[4]);
			vst1q_u32(t22.add(20), x8[5]);
			vst1q_u32(t22.add(24), x8[6]);
			vst1q_u32(t22.add(28), x8[7]);
		}
		(st as *mut R<8>).write_unaligned(live);
		(st.add(256) as *mut R<8>).write_unaligned(x7);
		(st.add(512) as *mut R<8>).write_unaligned(x8);
		(st.add(1024) as *mut u32).write_unaligned(x10);
	}
	if phase == 1 {
		x7 = (st.add(256) as *const R<8>).read_unaligned();
		x8 = (st.add(512) as *const R<8>).read_unaligned();
		x10 = (st.add(1024) as *const u32).read_unaligned();
		'phase: {
			let t23 = iota(gid0);
			let t24 = splat(a0);
			let t25 = cge_r(t23, t24);
			let t26 = live & t25;
			{
				live = live & !t26;
			}
			if any(&live) {
				x10 = 0u32;
				let mut t27 = live;
				loop {
					let t28 = bits(&t27);
					if t28.count_ones() <= 2 {
						let mut t29 = t28;
						while t29 != 0 {
							let j = t29.trailing_zeros() as usize;
							t29 &= t29 - 1;
							let t30 = words8(x7);
							let mut x7_j: u32 = t30[j];
							let t31 = words8(x8);
							let mut x8_j: u32 = t31[j];
							let mut x10_j: u32 = x10;
							loop {
								let mut t32: bool = x10_j < 7u32;
								if t32 {
									t32 = x8_j != 4294967295u32;
								}
								let mut t33: bool = t32;
								if t33 {
									t33 = (x8_j & 2147483648u32) != 0u32;
								}
								let mut t34: bool = t33;
								if t34 {
									t34 = (x8_j & 2147483647u32) >= x7_j;
								}
								if !t34 { break; }
								x8_j = (arg6.wrapping_add(((x8_j & 2147483647u32).wrapping_sub(x7_j) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t35 = x10_j;
								x10_j = x10_j.wrapping_add(1u32);
							}
							let mut t36 = words8(x8);
							t36[j] = x8_j as u32;
							x8 = regs8(t36);
						}
						break;
					}
					// Lanes part: each its own rounds.
					let t37 = splat(4294967295u32);
					let t38 = cne_r(x8, t37);
					let t39: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x10 < 7u32 { u32::MAX } else { 0 }), t38[r])));
					let t40 = splat(2147483648u32);
					let t41 = x8 & t40;
					let t42 = Z8;
					let t43 = cne_r(t41, t42);
					let t44 = t39 & t43;
					let t45 = splat(2147483647u32);
					let t46 = x8 & t45;
					let t47 = cge_r(t46, x7);
					let t48 = t44 & t47;
					t27 = t27 & t48;
					if !any(&t27) { break; }
					let t49 = x8 & t45;
					let t50 = t49 - x7;
					let t51 = ix_on(t27, t50);
					let t52 = arg6 as *const u32;
					let mut t53 = Z8;
					let t54 = words8(t51);
					t53 = ldj_u32(|j| t52.add(t54[j] as usize) as *const u8);
					x8 = bsl_r(t27, t53, x8);
					let t55 = t27 & live;
					let t56 = x10;
					x10 = x10.wrapping_add(1u32);
				}
				let t57 = splat(4294967295u32);
				let t58 = cne_r(x8, t57);
				let t59 = splat(2147483648u32);
				let t60 = x8 & t59;
				let t61 = Z8;
				let t62 = cne_r(t60, t61);
				let t63 = t58 & t62;
				let t64 = live & t63;
				if any(&t64) {
					let t65 = splat(2147483647u32);
					let t66 = x8 & t65;
					let t67 = b3_r0r1sl_p(l, lid0, t64, arg0, arg1, arg0, t66);
					x8 = bsl_r(t64, t67, x8);
				}
				let t68 = (arg2 as *mut u32).add(gid0 as usize);
				if all(&live) {
					vst1q_u32(t68.add(0), x8[0]);
					vst1q_u32(t68.add(4), x8[1]);
					vst1q_u32(t68.add(8), x8[2]);
					vst1q_u32(t68.add(12), x8[3]);
					vst1q_u32(t68.add(16), x8[4]);
					vst1q_u32(t68.add(20), x8[5]);
					vst1q_u32(t68.add(24), x8[6]);
					vst1q_u32(t68.add(28), x8[7]);
				} else {
					stj_u32(live, x8, |j| t68.add(j) as *mut u8);
				}
			}
		}
	}
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b1_r0r1sg_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8) -> R<16> {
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
		x5 = if (x4 & 1023u32) <= 992u32 { b4_r0r1si_p(l, lid0, live, arg0, arg1, x2, x4) } else { b4_r0r1si_p(l, lid0, live, arg0, arg1, x2, x4) };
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
unsafe fn b1_r0r1sg_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8) -> R<16> {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: u32 = 0;
	let [mut x6, mut x7] = [Z8; 2];
	let mut x5 = Z16;
	let mut live = splat(u32::MAX);
	let mut res = Z16;
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		x4 = gid0.wrapping_sub(1u32);
		x5 = if (x4 & 1023u32) <= 992u32 { b4_r0r1si_f(l, lid0, arg0, arg1, x2, x4) } else { b4_r0r1si_f(l, lid0, arg0, arg1, x2, x4) };
		let t0 = splat(1u32);
		let t1 = lo(x5) & t0;
		let t2 = eq64(cat_w(t1, Z8), splat64(0u64));
		{
			let t3 = iota(x4);
			let t4 = cat_w(lo(t3), Z8);
			res = bsl_w(t2, t4, res);
			live = live & !t2;
		}
		if any(&live) {
			let t5 = shr64(x5, 2u64 as u32);
			x6 = lo(t5);
			let t6 = x6 - t0;
			let t7 = iota(gid0);
			let t8 = cge_r(t6, t7);
			let t9 = live & t8;
			{
				let t10 = splat64(4294967295u64);
				res = bsl_w(t9, t10, res);
				live = live & !t9;
			}
			if any(&live) {
				x7 = t7 - x6;
				let t11 = splat(2u32);
				let t12 = lo(x5) & t11;
				let t13 = ne64(cat_w(t12, Z8), splat64(0u64));
				let t14 = live & t13;
				{
					let t15 = cat_w(lo(x7), Z8);
					res = bsl_w(t14, t15, res);
					live = live & !t14;
				}
				if any(&live) {
					let t16 = Z8;
					let t17 = ceq_r(x7, t16);
					let t18 = live & t17;
					{
						let t19 = splat64(4294967295u64);
						res = bsl_w(t18, t19, res);
						live = live & !t18;
					}
					if any(&live) {
						let t20: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t21 = splat(t20 as u32);
						let t22 = splat((t20 >> 32) as u32);
						let t23 = t21 | x7;
						let t24 = cat_w(t23, lo(t22));
						res = bsl_w(live, t24, res);
						live = live & !live;
					}
				}
			}
		}
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t25 = iota(gid0);
		let t26 = Z8;
		let t27 = ceq_r(t25, t26);
		let t28 = live & t27;
		{
			let t29 = splat64(4294967295u64);
			res = bsl_w(t28, t29, res);
			live = live & !t28;
		}
		if any(&live) {
			x4 = gid0.wrapping_sub(1u32);
			x5 = if (x4 & 1023u32) <= 992u32 { b4_r0r1si_p(l, lid0, live, arg0, arg1, x2, x4) } else { b4_r0r1si_p(l, lid0, live, arg0, arg1, x2, x4) };
			let t30 = splat(1u32);
			let t31 = lo(x5) & t30;
			let t32 = eq64(cat_w(t31, Z8), splat64(0u64));
			let t33 = live & t32;
			{
				let t34 = iota(x4);
				let t35 = cat_w(lo(t34), Z8);
				res = bsl_w(t33, t35, res);
				live = live & !t33;
			}
			if any(&live) {
				let t36 = shr64(x5, 2u64 as u32);
				x6 = lo(t36);
				let t37 = x6 - t30;
				let t38 = cge_r(t37, t25);
				let t39 = live & t38;
				{
					let t40 = splat64(4294967295u64);
					res = bsl_w(t39, t40, res);
					live = live & !t39;
				}
				if any(&live) {
					x7 = t25 - x6;
					let t41 = splat(2u32);
					let t42 = lo(x5) & t41;
					let t43 = ne64(cat_w(t42, Z8), splat64(0u64));
					let t44 = live & t43;
					{
						let t45 = cat_w(lo(x7), Z8);
						res = bsl_w(t44, t45, res);
						live = live & !t44;
					}
					if any(&live) {
						let t46 = ceq_r(x7, t26);
						let t47 = live & t46;
						{
							let t48 = splat64(4294967295u64);
							res = bsl_w(t47, t48, res);
							live = live & !t47;
						}
						if any(&live) {
							let t49: u64 = 1u64.wrapping_shl(32u64 as u32);
							let t50 = splat(t49 as u32);
							let t51 = splat((t49 >> 32) as u32);
							let t52 = t50 | x7;
							let t53 = cat_w(t52, lo(t51));
							res = bsl_w(live, t53, res);
							live = live & !live;
						}
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b1_r0r1sl_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: R<8>) -> R<16> {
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
		x5 = b4_r0r1sl_p(l, lid0, live, arg0, arg1, x2, x4);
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

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b3_r0r1sl_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: R<8>) -> R<8> {
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z8;
	x4 = b1_r0r1sl_p(l, lid0, live, arg0, arg1, x2, x3);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = x4 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<8> = lo(x4);
		let t4 = b1_r0r1sl_p(l, lid0, t0, arg0, arg1, x2, t3);
		x4 = bsl_w(t0, t4, x4);
	}
	res = lo(x4);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b4_r0r1si_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = iota(x3);
	res = b5_r0r1ssl_p(l, lid0, live, arg0, arg1, x2, 0u32, t0);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b4_r0r1si_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> R<16> {
	let mut live = splat(u32::MAX);
	let mut res = Z16;
	let t0 = iota(x3);
	res = b5_r0r1ssl_p(l, lid0, splat(u32::MAX), arg0, arg1, x2, 0u32, t0);
	return res;
}



/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b4_r0r1sl_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b5_r0r1ssl_p(l, lid0, live, arg0, arg1, x2, 0u32, x3);
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b5_r0r1ssl_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: R<8>) -> R<16> {
	let mut x5: u32 = 0;
	let mut x7: u64 = 0;
	let mut x6 = Z8;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z16;
	x5 = b6_r0r1ss_p(l, lid0, live, arg0, arg1, x2, x3);
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	x6 = b7_r0r1ssl_p(l, lid0, live, arg0, arg1, x2, 1u32.wrapping_add(x3), t0);
	x7 = b8_s_p(l, lid0, live, x5);
	let t1 = splat(1023u32);
	let t2 = x4 & t1;
	let t3 = splat(x5);
	let t4 = t2 * t3;
	let t5 = b9_r0r1slls_p(l, lid0, live, arg0, arg1, x2, x6, t4, 8u32);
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
				let t15 = b10_r0r1sss_f(l, lid0, arg0, arg1, x2, x3.wrapping_add(1u32), t12[j]);
				let t16: u64 = t15;
				t13[j] = t16 as u32;
				t13[32 + j] = (t16 >> 32) as u32;
			}
			t10 = regs16(t13);
		} else {
			t10 = b10_r0r1ssl_p(l, lid0, t8, arg0, arg1, x2, x3.wrapping_add(1u32), x4);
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
unsafe fn b6_r0r1ss_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = b11_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x3) as u32) & 15u32;
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b7_r0r1ssl_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: R<8>) -> R<8> {
	let [mut x5, mut x6] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	let t0 = b11_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 40u32);
	let t1 = splat(t0);
	let t2 = x4 * t1;
	let t3 = b12_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 0u32);
	let t4 = splat(t3);
	x5 = t2 + t4;
	if ((x3) == (0u32)) {
		res = x5;
		return res;
	}
	let t5 = b11_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 4u32);
	let t6: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t7 = splat(t5);
	let t8 = t7 - t6;
	x6 = b13_ls_p(l, lid0, live, t8, 1024u32);
	let t9 = b12_r0r1ss_p(l, lid0, live, arg0, arg1, x2, x3);
	let t10 = splat(t9);
	let t11 = x6 * t10;
	res = x5 + t11;
	return res;
}

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b8_s_p(l: &Launch, lid0: u32, k: R<8>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (8u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0.wrapping_mul(8u32) as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b8_s_f(l: &Launch, lid0: u32, x0: u32) -> u64 {
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (8u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0.wrapping_mul(8u32) as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b9_r0r1slls_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: R<8>, x4: R<8>, x5: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b14_r0lls_p(l, lid0, live, arg0, x3, x4, x5);
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b10_r0r1sss_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: u32) -> u64 {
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
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x5 = b11_r0r1ss_f(l, lid0, arg0, arg1, x2, 44u32.wrapping_add(4u32.wrapping_mul(x3)));
	x6 = b11_r0r1ss_f(l, lid0, arg0, arg1, x2, 60u32.wrapping_add(4u32.wrapping_mul(x3)));
	x7 = x4.wrapping_shr(10u32 as u32);
	let t0 = b15_r0r1ssss_f(l, lid0, arg0, arg1, x2, x6, x7.wrapping_mul(4u32), 4u32);
	x8 = t0 as u32;
	let t1 = b15_r0r1ssss_f(l, lid0, arg0, arg1, x2, x6, x7.wrapping_mul(4u32).wrapping_add(4u32), 4u32);
	x9 = t1 as u32;
	let t2 = b11_r0r1ss_f(l, lid0, arg0, arg1, x2, 4u32);
	x10 = t2.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	x11 = b16_ss_f(l, lid0, 4u32, x10.wrapping_sub(x7.wrapping_mul(4u32)));
	x12 = x4.wrapping_shr(8u32 as u32) & 3u32;
	let t3: u32;
	if ((x12) == (0u32)) {
		t3 = 0u32;
	} else {
		let t4 = b16_ss_f(l, lid0, x8.wrapping_add(2u32.wrapping_mul(x12.wrapping_sub(1u32))), x9);
		let t5 = b15_r0r1ssss_f(l, lid0, arg0, arg1, x2, x5, t4, 2u32);
		t3 = t5 as u32;
	}
	x13 = t3;
	let t6 = b16_ss_f(l, lid0, x8.wrapping_add(2u32.wrapping_mul(x12)), x9);
	let t7 = b15_r0r1ssss_f(l, lid0, arg0, arg1, x2, x5, t6, 2u32);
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
		let t8 = b16_ss_f(l, lid0, x15.wrapping_add(x20), x9);
		x21 = b15_r0r1ssss_f(l, lid0, arg0, arg1, x2, x5, t8, 8u32);
		x22 = (x21 | x17).wrapping_sub(x18 & (!x17));
		x23 = x17 & (((!x21) & x18) | ((!(x21 ^ x18)) & (!x22)));
		x24 = x14.wrapping_sub(x20);
		let t9: u64;
		if ((x24) >= (8u32)) {
			t9 = x23;
		} else {
			t9 = x23 & 1u64.wrapping_shl((8u32.wrapping_mul(x24) as u64) as u32).wrapping_sub(1u64);
		}
		let t10 = b18_s_f(l, lid0, t9);
		x19 = x19.wrapping_add(t10);
		x20 = x20.wrapping_add(8u32);
	}
	x13 = x19;
	let t11 = b11_r0r1ss_f(l, lid0, arg0, arg1, x2, 16u32);
	x25 = t11.wrapping_shr((4u32.wrapping_mul(x3).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t12 = b16_ss_f(l, lid0, x8.wrapping_add(2u32.wrapping_mul(x11.wrapping_sub(1u32))), x9);
	let t13 = b15_r0r1ssss_f(l, lid0, arg0, arg1, x2, x5, t12, 2u32);
	x26 = t13 as u32;
	x27 = b16_ss_f(l, lid0, x15.wrapping_add(x26).wrapping_add(x13.wrapping_mul(x25)), x9);
	let t14 = b15_r0r1ssss_f(l, lid0, arg0, arg1, x2, x5, x27, 8u32);
	let t15 = b8_s_f(l, lid0, x25);
	res = t14 & t15;
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b10_r0r1ssl_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: R<8>) -> R<16> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: u64 = 0;
	let mut x25: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x19, mut x20, mut x24, mut x26, mut x27] = [Z8; 14];
	let [mut x18, mut x21, mut x22, mut x23] = [Z16; 4];
	let mut live = k;
	let mut res = Z16;
	x5 = b11_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 44u32.wrapping_add(4u32.wrapping_mul(x3)));
	x6 = b11_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 60u32.wrapping_add(4u32.wrapping_mul(x3)));
	x7 = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t0 = splat(4u32);
	let t1 = x7 * t0;
	let t2 = b15_r0r1ssls_p(l, lid0, live, arg0, arg1, x2, x6, t1, 4u32);
	x8 = lo(t2);
	let t3 = x7 * t0;
	let t4 = t3 + t0;
	let t5 = b15_r0r1ssls_p(l, lid0, live, arg0, arg1, x2, x6, t4, 4u32);
	x9 = lo(t5);
	let t6 = b11_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 4u32);
	x10 = t6.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	let t7 = x7 * t0;
	let t8 = splat(x10);
	let t9 = t8 - t7;
	x11 = b16_sl_p(l, lid0, live, 4u32, t9);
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
		let t22 = b17_ll_p(l, lid0, t16, t21, x9);
		let t23 = b15_r0r1ssls_p(l, lid0, t16, arg0, arg1, x2, x5, t22, 2u32);
		let t24: R<8> = lo(t23);
		t14 = bsl_r(t16, t24, t14);
	}
	x13 = t14;
	let t25 = splat(2u32);
	let t26 = t25 * x12;
	let t27 = x8 + t26;
	let t28 = b17_ll_p(l, lid0, live, t27, x9);
	let t29 = b15_r0r1ssls_p(l, lid0, live, arg0, arg1, x2, x5, t28, 2u32);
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
		let t36 = b17_ll_p(l, lid0, t33, t35, x9);
		x21 = b15_r0r1ssls_p(l, lid0, t33, arg0, arg1, x2, x5, t36, 8u32);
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
		let t56 = b18_l_p(l, lid0, t33, t48);
		let t57 = x19 + t56;
		x19 = bsl_r(t33, t57, x19);
		let t58 = t33 & live;
		x20 = x20 + t46;
	}
	x13 = x19;
	let t59 = b11_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 16u32);
	x25 = t59.wrapping_shr((4u32.wrapping_mul(x3).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t60 = splat(1u32);
	let t61 = x11 - t60;
	let t62 = t25 * t61;
	let t63 = x8 + t62;
	let t64 = b17_ll_p(l, lid0, live, t63, x9);
	let t65 = b15_r0r1ssls_p(l, lid0, live, arg0, arg1, x2, x5, t64, 2u32);
	x26 = lo(t65);
	let t66 = x15 + x26;
	let t67 = splat(x25);
	let t68 = x13 * t67;
	let t69 = t66 + t68;
	x27 = b17_ll_p(l, lid0, live, t69, x9);
	let t70 = b15_r0r1ssls_p(l, lid0, live, arg0, arg1, x2, x5, x27, 8u32);
	let t71 = b8_s_p(l, lid0, live, x25);
	res = t70 & splat64(t71);
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b11_r0r1ss_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (arg1.wrapping_add((x3.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b11_r0r1ss_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (arg1.wrapping_add((x3.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b12_r0r1ss_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = b11_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 20u32.wrapping_add(4u32.wrapping_mul(x3)));
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b13_ls_p(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = splat(x1);
	let t1 = clt_r(x0, t0);
	let mut t2 = Z8;
	let t3 = live & t1;
	let t4 = live & !t1;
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

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b14_r0lls_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: R<8>, x2: R<8>, x3: u32) -> R<16> {
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z16;
	let t0: R<8> = lo(x1);
	let t1: R<8> = lo(x2);
	let t2 = cat_w(t0, Z8) + cat_w(t1, Z8);
	x4 = b19_r0ls_p(l, lid0, live, arg0, t2, x3);
	let t3: R<16>;
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = b20_s_p(l, lid0, live, 8u32.wrapping_mul(x3));
		t3 = x4 & splat64(t4);
	}
	res = t3;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b15_r0r1ssss_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> u64 {
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	res = b21_r0sss_f(l, lid0, arg0, x3, x4, x5);
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b15_r0r1ssls_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: R<8>, x5: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b21_r0sls_p(l, lid0, live, arg0, x3, x4, x5);
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b16_ss_f(l: &Launch, lid0: u32, x0: u32, x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b16_sl_p(l: &Launch, lid0: u32, k: R<8>, x0: u32, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = splat(x0);
	let t1 = clt_r(t0, x1);
	let mut t2 = Z8;
	let t3 = live & t1;
	let t4 = live & !t1;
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
unsafe fn b17_ll_p(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z8;
	let t2 = live & t0;
	let t3 = live & !t0;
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
unsafe fn b18_s_f(l: &Launch, lid0: u32, x0: u64) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = ((x0 as u64).count_ones() as u64) as u32;
	return res;
}

/// `ukl_popcount64`.
#[inline(always)]
unsafe fn b18_l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = R(core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r + 8])))))));
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b19_r0ss_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u64, x2: u32) -> u64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	if ((x2) == (8u32)) {
		res = (arg0.wrapping_add(x1 as usize) as *const u64).read_unaligned();
		return res;
	}
	if ((x2) == (4u32)) {
		res = (arg0.wrapping_add(x1 as usize) as *const u32).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (2u32)) {
		res = (arg0.wrapping_add(x1 as usize) as *const u16).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (1u32)) {
		res = (arg0.wrapping_add(x1 as usize) as *const u8).read_unaligned() as u64;
		return res;
	}
	x3 = (arg0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((arg0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x4 = (((arg0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x5 = (x3 as *const u64).read_unaligned().wrapping_shr((x4 as u64) as u32);
	let mut t0: bool = x4 != 0u32;
	if t0 {
		t0 = x4.wrapping_add(x2.wrapping_mul(8u32)) > 64u32;
	}
	let t1: u64;
	if t0 {
		t1 = x5 | (x3.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned().wrapping_shl((64u32.wrapping_sub(x4) as u64) as u32);
	} else {
		t1 = x5;
	}
	res = t1;
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b19_r0ls_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: R<16>, x2: u32) -> R<16> {
	let mut x4 = Z8;
	let [mut x3, mut x5] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = cat_w(live, live);
		let t1 = x1 & t0;
		let t2 = splat64(arg0 as usize as u64) + t1;
		res = lda_u64(t2, live);
		return res;
	}
	if ((x2) == (4u32)) {
		let t3 = cat_w(live, live);
		let t4 = x1 & t3;
		let t5 = splat64(arg0 as usize as u64) + t4;
		let t6 = lda_u32(t5, live);
		res = cat_w(lo(t6), Z8);
		return res;
	}
	if ((x2) == (2u32)) {
		let t7 = cat_w(live, live);
		let t8 = x1 & t7;
		let t9 = splat64(arg0 as usize as u64) + t8;
		let t10 = lda_u16(t9, live);
		res = cat_w(lo(t10), Z8);
		return res;
	}
	if ((x2) == (1u32)) {
		let t11 = cat_w(live, live);
		let t12 = x1 & t11;
		let t13 = splat64(arg0 as usize as u64) + t12;
		let t14 = lda_u8(t13, live);
		res = cat_w(lo(t14), Z8);
		return res;
	}
	let t15 = cat_w(live, live);
	let t16 = x1 & t15;
	let t17 = splat64(arg0 as usize as u64) + t16;
	let t18 = splat64(arg0 as usize as u64) + x1;
	let t19 = splat(7u32);
	let t20 = lo(t18) & t19;
	let t21: R<8> = lo(t20);
	x3 = t17 - cat_w(t21, Z8);
	let t22 = addrs_w(x3, live);
	let t23 = splat64(arg0 as usize as u64) + x1;
	let t24 = lo(t23) & t19;
	let t25 = splat(8u32);
	x4 = t24 * t25;
	let t26 = ldj_u64(|j| (t22[j] as *const u8) as *const u8);
	let t27: R<8> = lo(x4);
	x5 = shrv64(t26, t27);
	let t28 = Z8;
	let t29 = cne_r(x4, t28);
	let t30 = splat(x2.wrapping_mul(8u32));
	let t31 = x4 + t30;
	let t32 = splat(64u32);
	let t33 = cgt_r(t31, t32);
	let t34 = t29 & t33;
	let mut t35 = Z16;
	let t36 = live & t34;
	let t37 = live & !t34;
	{
		let t38 = x3 + splat64(1u64.wrapping_mul(8u64));
		let t39: [usize; 32] = core::array::from_fn(|j| t22[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t40 = ldj_u64(|j| (t39[j] as *const u8) as *const u8);
		let t41 = t32 - x4;
		let t42: R<8> = lo(t41);
		let t43 = shlv64(t40, t42);
		let t44 = x5 | t43;
		t35 = bsl_w(t36, t44, t35);
	}
	{
		t35 = bsl_w(t37, x5, t35);
	}
	res = t35;
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b19_r0al1s_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1b: *const u8, x1i: R<8>, x2: u32) -> R<16> {
	let mut x4 = Z8;
	let [mut x3, mut x5] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = ix_on(live, x1i);
		res = ld_u64(arg0.wrapping_add(x1b as usize) as *const u8, t0, 1);
		return res;
	}
	if ((x2) == (4u32)) {
		let t1 = ix_on(live, x1i);
		let t2 = ld_u32(arg0.wrapping_add(x1b as usize) as *const u8, t1, 1);
		res = cat_w(lo(t2), Z8);
		return res;
	}
	if ((x2) == (2u32)) {
		let t3 = ix_on(live, x1i);
		let t4 = ld_u16(arg0.wrapping_add(x1b as usize) as *const u8, t3, 1);
		res = cat_w(lo(t4), Z8);
		return res;
	}
	if ((x2) == (1u32)) {
		let t5 = ix_on(live, x1i);
		let t6 = ld_u8(arg0.wrapping_add(x1b as usize) as *const u8, t5, 1);
		res = cat_w(lo(t6), Z8);
		return res;
	}
	let t7: R<8> = lo(x1i);
	let t8 = splat64(x1b.wrapping_add((arg0 as usize as u64) as usize) as usize as u64) + cat_w(t7, Z8);
	let t9 = splat(7u32);
	let t10 = lo(t8) & t9;
	let t11: R<8> = lo(x1i);
	let t12 = splat64(arg0.wrapping_add(x1b as usize) as usize as u64) + cat_w(t11, Z8);
	let t13 = cat_w(lo(t12), hi(t12));
	let t14: R<8> = lo(t10);
	x3 = t13 - cat_w(t14, Z8);
	let t15 = addrs_w(x3, live);
	let t16: R<8> = lo(x1i);
	let t17 = splat64(x1b.wrapping_add((arg0 as usize as u64) as usize) as usize as u64) + cat_w(t16, Z8);
	let t18 = lo(t17) & t9;
	let t19 = splat(8u32);
	x4 = t18 * t19;
	let t20 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
	let t21: R<8> = lo(x4);
	x5 = shrv64(t20, t21);
	let t22 = Z8;
	let t23 = cne_r(x4, t22);
	let t24 = splat(x2.wrapping_mul(8u32));
	let t25 = x4 + t24;
	let t26 = splat(64u32);
	let t27 = cgt_r(t25, t26);
	let t28 = t23 & t27;
	let mut t29 = Z16;
	let t30 = live & t28;
	let t31 = live & !t28;
	{
		let t32 = x3 + splat64(1u64.wrapping_mul(8u64));
		let t33: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t34 = ldj_u64(|j| (t33[j] as *const u8) as *const u8);
		let t35 = t26 - x4;
		let t36: R<8> = lo(t35);
		let t37 = shlv64(t34, t36);
		let t38 = x5 | t37;
		t29 = bsl_w(t30, t38, t29);
	}
	{
		t29 = bsl_w(t31, x5, t29);
	}
	res = t29;
	return res;
}

/// `ukl_mask64`.
#[inline(always)]
unsafe fn b20_s_p(l: &Launch, lid0: u32, k: R<8>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (64u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `ukl_mask64`.
#[inline(always)]
unsafe fn b20_s_f(l: &Launch, lid0: u32, x0: u32) -> u64 {
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (64u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b21_r0sss_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32, x2: u32, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x4 = b19_r0ss_f(l, lid0, arg0, (x1 as u64).wrapping_add(x2 as u64), x3);
	let t0: u64;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = b20_s_f(l, lid0, 8u32.wrapping_mul(x3));
		t0 = x4 & t1;
	}
	res = t0;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b21_r0sls_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: u32, x2: R<8>, x3: u32) -> R<16> {
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z16;
	x4 = b19_r0al1s_p(l, lid0, live, arg0, (x1 as u64) as usize as *const u8, x2, x3);
	let t0: R<16>;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = b20_s_p(l, lid0, live, 8u32.wrapping_mul(x3));
		t0 = x4 & splat64(t1);
	}
	res = t0;
	return res;
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn parent_group_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let x3: *const u8 = *argv.add(3);
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let x5: u32 = (*argv.add(5) as *const u32).read_unaligned();
	let mut tg = [0u64; 128];
	let arg6: *const u8 = tg.as_mut_ptr() as *const u8;
	let mut t611: bool = !arg4.is_null();
	if t611 {
		let mut t612: bool = l.group[0] >= (arg4.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t612 {
			t612 = l.group[1] >= (arg4.wrapping_add((x5.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t613: bool = t612;
		if !t613 {
			t613 = l.group[2] >= (arg4.wrapping_add((x5.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t611 = t613;
	}
	if t611 {
		return;
	}
	// Phases: each chunk's, then the next phase's (its barriers).
	let mut state: Vec<u8> = Vec::with_capacity(n.div_ceil(32) as usize * 1280);
	let st: *mut u8 = state.as_mut_ptr();
	{
		let phase = 0u32;
		let mut lid0 = 0u32;
		while lid0 + 32 <= n {
			let mut live = splat(u32::MAX);
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1r2sr6gi_f(l, lid0, arg0, arg1, arg2, x3, arg6, lid0, phase, st.add((lid0 / 32) as usize * 1280));
			}
			lid0 += 32;
		}
		if lid0 < n {
			// Lanes part: the group's last threads, those under `n`.
			let t614: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
			let mut live = t614;
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1r2sr6gi_p(l, lid0, live, arg0, arg1, arg2, x3, arg6, lid0, phase, st.add((lid0 / 32) as usize * 1280));
			}
		}
	}
	{
		let phase = 1u32;
		let mut lid0 = 0u32;
		while lid0 + 32 <= n {
			let mut live = splat(u32::MAX);
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1r2sr6gi_f(l, lid0, arg0, arg1, arg2, x3, arg6, lid0, phase, st.add((lid0 / 32) as usize * 1280));
			}
			lid0 += 32;
		}
		if lid0 < n {
			// Lanes part: the group's last threads, those under `n`.
			let t615: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
			let mut live = t615;
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1r2sr6gi_p(l, lid0, live, arg0, arg1, arg2, x3, arg6, lid0, phase, st.add((lid0 / 32) as usize * 1280));
			}
		}
	}
}
