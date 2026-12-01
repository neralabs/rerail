//! `parent_back` at 8 lanes (2 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Lane `j`'s index in its register's `j`: `[0, 1, 2, 3]`, then `[4, 5, 6, 7]`, ...: a chunk's lanes.
const LANE: [[u32; 4]; 2] = [[0, 1, 2, 3], [4, 5, 6, 7]];

/// Registers: a value's lanes, `2` of them each lane's 32 bits, `4` each lane's 64 (its low halves, then its high).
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
impl core::ops::Add for R<2> {
	type Output = R<2>;
	#[inline(always)]
	fn add(self, b: R<2>) -> R<2> {
		unsafe { add_r(self, b) }
	}
}
impl core::ops::Sub for R<2> {
	type Output = R<2>;
	#[inline(always)]
	fn sub(self, b: R<2>) -> R<2> {
		unsafe { sub_r(self, b) }
	}
}
impl core::ops::Mul for R<2> {
	type Output = R<2>;
	#[inline(always)]
	fn mul(self, b: R<2>) -> R<2> {
		unsafe { mul_r(self, b) }
	}
}
impl core::ops::Add for R<4> {
	type Output = R<4>;
	#[inline(always)]
	fn add(self, b: R<4>) -> R<4> {
		unsafe { add64(self, b) }
	}
}
impl core::ops::Sub for R<4> {
	type Output = R<4>;
	#[inline(always)]
	fn sub(self, b: R<4>) -> R<4> {
		unsafe { sub64(self, b) }
	}
}
impl core::ops::Mul for R<4> {
	type Output = R<4>;
	#[inline(always)]
	fn mul(self, b: R<4>) -> R<4> {
		unsafe { mul64(self, b) }
	}
}
const Z2: R<2> = R([Z; 2]);
const Z4: R<4> = R([Z; 4]);

/// Whether a lane of mask `k` is on: a comparison of its bits, which the compiler folds where it knows `k`.
#[inline(always)]
unsafe fn any(k: &R<2>) -> bool {
    let mut x = k[0];
    for r in 1..2 {
        x = vorrq_u32(x, k[r]);
    }
    core::mem::transmute::<uint32x4_t, u128>(x) != 0
}

/// Whether every lane of mask `k` is on, the same way.
#[inline(always)]
unsafe fn all(k: &R<2>) -> bool {
    let mut x = k[0];
    for r in 1..2 {
        x = vandq_u32(x, k[r]);
    }
    core::mem::transmute::<uint32x4_t, u128>(x) == u128::MAX
}

/// Mask `k`'s lanes as bits, lane `j` bit `j`.
#[inline(always)]
unsafe fn bits(k: &R<2>) -> u32 {
    let w = vld1q_u32([1u32, 2, 4, 8].as_ptr());
    let mut b = 0u32;
    for r in 0..2 {
        b |= vaddvq_u32(vandq_u32(k[r], w)) << (4 * r);
    }
    b
}

/// The largest and the least of the lanes of `a`; the largest of those mask `k` has on (0 for one off).
#[inline(always)]
unsafe fn maxv(a: &R<2>) -> u32 {
    let mut m = a[0];
    for r in 1..2 {
        m = vmaxq_u32(m, a[r]);
    }
    vmaxvq_u32(m)
}
#[inline(always)]
unsafe fn minv(a: &R<2>) -> u32 {
    let mut m = a[0];
    for r in 1..2 {
        m = vminq_u32(m, a[r]);
    }
    vminvq_u32(m)
}
#[inline(always)]
unsafe fn maxv_on(k: &R<2>, a: &R<2>) -> u32 {
    let mut m = vandq_u32(k[0], a[0]);
    for r in 1..2 {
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
unsafe fn splat(x: u32) -> R<2> {
	R([vdupq_n_u32(x); 2])
}
/// A 64-bit value in every lane: its halves.
#[inline(always)]
unsafe fn splat64(v: u64) -> R<4> {
	R(core::array::from_fn(|r| vdupq_n_u32(if r < 2 { v as u32 } else { (v >> 32) as u32 })))
}
/// Lanes `f + j`.
#[inline(always)]
unsafe fn iota(f: u32) -> R<2> {
	R(core::array::from_fn(|r| vaddq_u32(vdupq_n_u32(f), vld1q_u32(LANE[r].as_ptr()))))
}
/// An array's first registers, and those from its 2th (a 64-bit value's halves).
#[inline(always)]
unsafe fn lo<const N: usize, const M: usize>(a: R<M>) -> R<N> {
	R(core::array::from_fn(|r| a[r]))
}
#[inline(always)]
unsafe fn hi<const N: usize, const M: usize>(a: R<M>) -> R<N> {
	R(core::array::from_fn(|r| a[r + 2]))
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
unsafe fn ix_on(k: R<2>, a: R<2>) -> R<2> {
	let s = vdupq_n_u32(maxv_on(&k, &a));
	R(core::array::from_fn(|r| vbslq_u32(k[r], a[r], s)))
}
#[inline]
unsafe fn ld_u8(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return R([vdupq_n_u32((b.add(u as usize * s) as *const u8).read_unaligned() as u32); 2]);
	}
	let a = words2(ix);
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (b.add(a[j] as usize * s) as *const u8).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline]
unsafe fn ld_i8(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return R([vdupq_n_u32((b.add(u as usize * s) as *const i8).read_unaligned() as i32 as u32); 2]);
	}
	let a = words2(ix);
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (b.add(a[j] as usize * s) as *const i8).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs2(g)
}
#[inline]
unsafe fn ld_u16(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return R([vdupq_n_u32((b.add(u as usize * s) as *const u16).read_unaligned() as u32); 2]);
	}
	let a = words2(ix);
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (b.add(a[j] as usize * s) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline]
unsafe fn ld_i16(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return R([vdupq_n_u32((b.add(u as usize * s) as *const i16).read_unaligned() as i32 as u32); 2]);
	}
	let a = words2(ix);
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (b.add(a[j] as usize * s) as *const i16).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs2(g)
}
#[inline]
unsafe fn ld_u32(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return R([vdupq_n_u32((b.add(u as usize * s) as *const u32).read_unaligned() as u32); 2]);
	}
	let a = words2(ix);
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (b.add(a[j] as usize * s) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline]
unsafe fn ld_u64(b: *const u8, ix: R<2>, s: usize) -> R<4> {
	let u = minv(&ix);
	if u == maxv(&ix) {
		let v = (b.add(u as usize * s) as *const u64).read_unaligned();
		return R(core::array::from_fn(|r| vdupq_n_u32(if r < 2 { v as u32 } else { (v >> 32) as u32 })));
	}
	let a = words2(ix);
	let mut g = [0u32; 16];
	for j in 0..8 {
		let v = (b.add(a[j] as usize * s) as *const u64).read_unaligned();
		g[j] = v as u32;
		g[8 + j] = (v >> 32) as u32;
	}
	regs4(g)
}
#[inline]
unsafe fn ldj_u8(mut at: impl FnMut(usize) -> *const u8) -> R<2> {
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (at(j) as *const u8).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline(always)]
unsafe fn lda_u8(a: R<4>, k: R<2>) -> R<2> {
	let at = addrs_w(a, k);
	ldj_u8(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u8(k: R<2>, v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words2(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..8 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u8).write_unaligned(x[j] as u8);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on `stj_u8`, or in all.
#[inline(always)]
unsafe fn sta_u8(a: R<4>, k: R<2>, v: R<2>) {
	let at = addrs_w(a, k);
	stj_u8(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u8(a: R<4>, v: R<2>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 2]));
	stjf_u8(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u8(v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words2(v);
	for j in 0..8 {
		(at(j) as *mut u8).write_unaligned(x[j] as u8);
	}
}
#[inline]
unsafe fn ldj_i8(mut at: impl FnMut(usize) -> *const u8) -> R<2> {
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (at(j) as *const i8).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs2(g)
}
#[inline(always)]
unsafe fn lda_i8(a: R<4>, k: R<2>) -> R<2> {
	let at = addrs_w(a, k);
	ldj_i8(|j| at[j] as *const u8)
}
#[inline]
unsafe fn ldj_u16(mut at: impl FnMut(usize) -> *const u8) -> R<2> {
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (at(j) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline(always)]
unsafe fn lda_u16(a: R<4>, k: R<2>) -> R<2> {
	let at = addrs_w(a, k);
	ldj_u16(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u16(k: R<2>, v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words2(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..8 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u16).write_unaligned(x[j] as u16);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on `stj_u16`, or in all.
#[inline(always)]
unsafe fn sta_u16(a: R<4>, k: R<2>, v: R<2>) {
	let at = addrs_w(a, k);
	stj_u16(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u16(a: R<4>, v: R<2>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 2]));
	stjf_u16(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u16(v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words2(v);
	for j in 0..8 {
		(at(j) as *mut u16).write_unaligned(x[j] as u16);
	}
}
#[inline]
unsafe fn ldj_i16(mut at: impl FnMut(usize) -> *const u8) -> R<2> {
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (at(j) as *const i16).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs2(g)
}
#[inline(always)]
unsafe fn lda_i16(a: R<4>, k: R<2>) -> R<2> {
	let at = addrs_w(a, k);
	ldj_i16(|j| at[j] as *const u8)
}
#[inline]
unsafe fn ldj_u32(mut at: impl FnMut(usize) -> *const u8) -> R<2> {
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (at(j) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline(always)]
unsafe fn lda_u32(a: R<4>, k: R<2>) -> R<2> {
	let at = addrs_w(a, k);
	ldj_u32(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u32(k: R<2>, v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words2(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..8 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u32).write_unaligned(x[j] as u32);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on `stj_u32`, or in all.
#[inline(always)]
unsafe fn sta_u32(a: R<4>, k: R<2>, v: R<2>) {
	let at = addrs_w(a, k);
	stj_u32(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u32(a: R<4>, v: R<2>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 2]));
	stjf_u32(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u32(v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words2(v);
	for j in 0..8 {
		(at(j) as *mut u32).write_unaligned(x[j] as u32);
	}
}
#[inline]
unsafe fn ldj_u64(mut at: impl FnMut(usize) -> *const u8) -> R<4> {
	let mut g = [0u32; 16];
	for j in 0..8 {
		let v = (at(j) as *const u64).read_unaligned();
		g[j] = v as u32;
		g[8 + j] = (v >> 32) as u32;
	}
	regs4(g)
}
#[inline(always)]
unsafe fn lda_u64(a: R<4>, k: R<2>) -> R<4> {
	let at = addrs_w(a, k);
	ldj_u64(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u64(k: R<2>, v: R<4>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words4(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..8 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u64).write_unaligned((x[8 + j] as u64) << 32 | x[j] as u64);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on `stj_u64`, or in all.
#[inline(always)]
unsafe fn sta_u64(a: R<4>, k: R<2>, v: R<4>) {
	let at = addrs_w(a, k);
	stj_u64(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u64(a: R<4>, v: R<4>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 2]));
	stjf_u64(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u64(v: R<4>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words4(v);
	for j in 0..8 {
		(at(j) as *mut u64).write_unaligned((x[8 + j] as u64) << 32 | x[j] as u64);
	}
}
/// Where a load reads when no lane of its mask runs (a block entered under a uniform branch none of its lanes
/// takes): zeros, as a store's lanes that are off write to a sink. Its loads' constant offsets lie inside it.
pub(super) static NO_LANE: [u8; 4096] = [0; 4096];
/// Each lane's address of its halves `lo` and `hi`; a lane mask `k` has off, the first on's (none on: `NO_LANE`).
#[inline(always)]
unsafe fn addrs(lo: R<2>, hi: R<2>, k: R<2>) -> [usize; 8] {
	let (l, h, b) = (words2(lo), words2(hi), bits(&k));
	if b == 0 {
		return [NO_LANE.as_ptr() as usize; 8];
	}
	let f = b.trailing_zeros() as usize % 8;
	let mut a = [0usize; 8];
	for j in 0..8 {
		let i = if b >> j & 1 != 0 { j } else { f };
		a[j] = ((h[i] as u64) << 32 | l[i] as u64) as usize;
	}
	a
}
/// Each lane's address of its 64-bit value `a`'s halves `addrs`.
#[inline(always)]
unsafe fn addrs_w(a: R<4>, k: R<2>) -> [usize; 8] {
	addrs(lo(a), hi(a), k)
}
#[inline(always)]
unsafe fn bsl_w(k: R<2>, a: R<4>, b: R<4>) -> R<4> {
	R(core::array::from_fn(|r| vbslq_u32(k[r % 2], a[r], b[r])))
}
/// Each lane's 64-bit values' sum, difference, order and equality, of their halves.
#[inline(always)]
unsafe fn add64(a: R<4>, b: R<4>) -> R<4> {
	R(core::array::from_fn(|r| if r < 2 { vaddq_u32(a[r], b[r]) } else { vadcq_u32(a[r], b[r], vcltq_u32(vaddq_u32(a[r - 2], b[r - 2]), a[r - 2])) }))
}
#[inline(always)]
unsafe fn sub64(a: R<4>, b: R<4>) -> R<4> {
	R(core::array::from_fn(|r| if r < 2 { vsubq_u32(a[r], b[r]) } else { vsbcq_u32(a[r], b[r], vcltq_u32(a[r - 2], b[r - 2])) }))
}
#[inline(always)]
unsafe fn mul64(a: R<4>, b: R<4>) -> R<4> {
	R(core::array::from_fn(|r| if r < 2 { vmulq_u32(a[r], b[r]) } else { vmlaq_u32(vmlaq_u32(vmulhiq_u32(a[r - 2], b[r - 2]), a[r - 2], b[r]), b[r - 2], a[r]) }))
}
#[inline(always)]
unsafe fn shl64(a: R<4>, c: u32) -> R<4> {
	let (c, d) = (vdupq_n_s32((c & 63) as i32), vdupq_n_s32((c & 63) as i32 - 32));
	R(core::array::from_fn(|r| if r < 2 { vshlq_u32(a[r], c) } else { vorrq_u32(vshlq_u32(a[r], c), vshlq_u32(a[r - 2], d)) }))
}
#[inline(always)]
unsafe fn shr64(a: R<4>, c: u32) -> R<4> {
	let (n, u) = (vdupq_n_s32(-((c & 63) as i32)), vdupq_n_s32(32 - (c & 63) as i32));
	R(core::array::from_fn(|r| if r < 2 { vorrq_u32(vshlq_u32(a[r], n), vshlq_u32(a[r + 2], u)) } else { vshlq_u32(a[r], n) }))
}
#[inline(always)]
unsafe fn sar64(a: R<4>, c: u32) -> R<4> {
	let c = c & 63;
	let sr = |x: uint32x4_t, k: i32| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vdupq_n_s32(-k)));
	if c >= 32 {
		return R(core::array::from_fn(|r| if r < 2 { sr(a[r + 2], c as i32 - 32) } else { sr(a[r], 31) }));
	}
	R(core::array::from_fn(|r| if r < 2 { vorrq_u32(vshlq_u32(a[r], vdupq_n_s32(-(c as i32))), vshlq_u32(a[r + 2], vdupq_n_s32(32 - c as i32))) } else { sr(a[r], c as i32) }))
}
#[inline(always)]
unsafe fn shlv64(a: R<4>, c: R<2>) -> R<4> {
	R(core::array::from_fn(|r| {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 2], vdupq_n_u32(63)));
		if r < 2 { vshlq_u32(a[r], c) } else { vorrq_u32(vshlq_u32(a[r], c), vshlq_u32(a[r - 2], vsubq_s32(c, vdupq_n_s32(32)))) }
	}))
}
#[inline(always)]
unsafe fn shrv64(a: R<4>, c: R<2>) -> R<4> {
	R(core::array::from_fn(|r| {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 2], vdupq_n_u32(63)));
		if r < 2 { vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + 2], vsubq_s32(vdupq_n_s32(32), c))) } else { vshlq_u32(a[r], vnegq_s32(c)) }
	}))
}
#[inline(always)]
unsafe fn sarv64(a: R<4>, c: R<2>) -> R<4> {
	let sr = |x: uint32x4_t, k: int32x4_t| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vnegq_s32(k)));
	R(core::array::from_fn(|r| {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 2], vdupq_n_u32(63)));
		if r < 2 {
			let big = vcgeq_s32(c, vdupq_n_s32(32));
			vbslq_u32(big, sr(a[r + 2], vsubq_s32(c, vdupq_n_s32(32))), vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + 2], vsubq_s32(vdupq_n_s32(32), c))))
		} else {
			sr(a[r], c)
		}
	}))
}
/// Each lane's signed 32-bit value as 64 bits.
#[inline(always)]
unsafe fn sx64(a: R<2>) -> R<4> {
	R(core::array::from_fn(|r| if r < 2 { a[r] } else { vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(a[r - 2]))) }))
}
#[inline(always)]
unsafe fn lt64(a: R<4>, b: R<4>) -> R<2> {
	R(core::array::from_fn(|r| vlt64q_u32(a[r], a[r + 2], b[r], b[r + 2])))
}
#[inline(always)]
unsafe fn lt64s(a: R<4>, b: R<4>) -> R<2> {
	R(core::array::from_fn(|r| vlt64sq_u32(a[r], a[r + 2], b[r], b[r + 2])))
}
#[inline(always)]
unsafe fn ge64(a: R<4>, b: R<4>) -> R<2> {
	R(core::array::from_fn(|r| vmvnq_u32(vlt64q_u32(a[r], a[r + 2], b[r], b[r + 2]))))
}
#[inline(always)]
unsafe fn ge64s(a: R<4>, b: R<4>) -> R<2> {
	R(core::array::from_fn(|r| vmvnq_u32(vlt64sq_u32(a[r], a[r + 2], b[r], b[r + 2]))))
}
#[inline(always)]
unsafe fn eq64(a: R<4>, b: R<4>) -> R<2> {
	R(core::array::from_fn(|r| veq64q_u32(a[r], a[r + 2], b[r], b[r + 2])))
}
#[inline(always)]
unsafe fn ne64(a: R<4>, b: R<4>) -> R<2> {
	R(core::array::from_fn(|r| vmvnq_u32(veq64q_u32(a[r], a[r + 2], b[r], b[r + 2]))))
}
#[inline(always)]
unsafe fn cat_w(a: R<2>, b: R<2>) -> R<4> {
	R(core::array::from_fn(|r| if r < 2 { a[r] } else { b[r - 2] }))
}
/// Registers' lanes as words, and words as registers' lanes.
#[inline(always)]
unsafe fn words2(a: R<2>) -> [u32; 8] {
    core::mem::transmute::<R<2>, [u32; 8]>(a)
}
#[inline(always)]
unsafe fn regs2(a: [u32; 8]) -> R<2> {
    core::mem::transmute::<[u32; 8], R<2>>(a)
}
#[inline(always)]
unsafe fn words4(a: R<4>) -> [u32; 16] {
    core::mem::transmute::<R<4>, [u32; 16]>(a)
}
#[inline(always)]
unsafe fn regs4(a: [u32; 16]) -> R<4> {
    core::mem::transmute::<[u32; 16], R<4>>(a)
}

/// `parent_back_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgu3_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9 = Z2;
	let mut live = k;
	x8 = x7 & 31u32;
	x9 = b1_r3sso4_p(l, lid0, live, arg3, a0.wrapping_add(1023u32).checked_div(1024u32).unwrap_or(0).wrapping_add(1u32), 0u32, arg4.wrapping_add(32u64.wrapping_mul(4u64) as usize));
	let t0: R<2> = R([vmvnq_u32(x9[0]), vmvnq_u32(x9[1])]);
	let t1: R<2> = R([vandq_u32(live[0], t0[0]), vandq_u32(live[1], t0[1])]);
	{
		let t2 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(t1)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg4.wrapping_add(96u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32))));
	}
	let t3: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
	let t4: R<2> = R([vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[1].as_ptr()))]);
	let t5: R<2> = R([vsubq_u32(t3[0], t4[0]), vsubq_u32(t3[1], t4[1])]);
	b3_r0r1r2r3sllig_p(l, lid0, live, arg0, arg1, arg2, arg3, a0, x9, t5, x8);
}

/// `parent_back_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgu3_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9 = Z2;
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	x8 = x7 & 31u32;
	x9 = b1_r3sso4_f(l, lid0, arg3, a0.wrapping_add(1023u32).checked_div(1024u32).unwrap_or(0).wrapping_add(1u32), 0u32, arg4.wrapping_add(32u64.wrapping_mul(4u64) as usize));
	let t0: R<2> = R([vmvnq_u32(x9[0]), vmvnq_u32(x9[1])]);
	{
		let t1 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(t0)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg4.wrapping_add(96u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32))));
	}
	let t2: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
	let t3: R<2> = R([vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[1].as_ptr()))]);
	let t4: R<2> = R([vsubq_u32(t2[0], t3[0]), vsubq_u32(t2[1], t3[1])]);
	b3_r0r1r2r3sllig_f(l, lid0, arg0, arg1, arg2, arg3, a0, x9, t4, x8);
}

/// `ukl_sg_fill`.
#[inline(always)]
unsafe fn b1_r3sso4_p(l: &Launch, lid0: u32, k: R<2>, arg3: *const u8, x1: u32, x2: u32, arg4_x3: *const u8) -> R<2> {
	let mut x4: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = x1.wrapping_add(256u32).wrapping_sub(1u32).checked_div(256u32).unwrap_or(0);
	let mut t0 = live;
	let mut t1 = Z2;
	loop {
		// Lanes part: each its own rounds.
		let t2 = R([vdupq_n_u32(if true { u32::MAX } else { 0 }); 2]);
		t0 = R([vandq_u32(vbicq_u32(t0[0], t1[0]), t2[0]), vandq_u32(vbicq_u32(t0[1], t1[1]), t2[1])]);
		if !any(&t0) { break; }
		let t3 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(t0)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg4_x3.wrapping_add(0u64.wrapping_mul(4u64) as usize) as usize))));
		let t4 = R([vdupq_n_u32(x4); 2]);
		let t5: R<2> = R([vcltq_u32(t3[0], t4[0]), vcltq_u32(t3[1], t4[1])]);
		let mut t6 = Z2;
		let t7: R<2> = R([vandq_u32(t0[0], t5[0]), vandq_u32(t0[1], t5[1])]);
		let t8: R<2> = R([vbicq_u32(t0[0], t5[0]), vbicq_u32(t0[1], t5[1])]);
		if any(&t7) {
			let t9 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(t7)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg4_x3.wrapping_add(0u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32))));
			t6 = R([vbslq_u32(t7[0], t9[0], t6[0]), vbslq_u32(t7[1], t9[1], t6[1])]);
		}
		{
			let t10 = R([vdupq_n_u32(x4); 2]);
			t6 = R([vbslq_u32(t8[0], t10[0], t6[0]), vbslq_u32(t8[1], t10[1], t6[1])]);
		}
		x5 = t6;
		let t11 = R([vdupq_n_u32(x4); 2]);
		let t12: R<2> = R([vcgeq_u32(x5[0], t11[0]), vcgeq_u32(x5[1], t11[1])]);
		let t13: R<2> = R([vandq_u32(t0[0], t12[0]), vandq_u32(t0[1], t12[1])]);
		if any(&t13) {
			t1 = R([vorrq_u32(t1[0], t13[0]), vorrq_u32(t1[1], t13[1])]);
		}
		let t14: R<2> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0]), vbicq_u32(vandq_u32(t0[1], live[1]), t1[1])]);
		if any(&t14) {
			let t15 = R([vdupq_n_u32(256u32); 2]);
			let t16: R<2> = R([vmulq_u32(x5[0], t15[0]), vmulq_u32(x5[1], t15[1])]);
			let t17: R<2> = R([vaddq_u32(t16[0], t15[0]), vaddq_u32(t16[1], t15[1])]);
			let t18 = R([vdupq_n_u32(x1); 2]);
			let t19: R<2> = R([vcltq_u32(t17[0], t18[0]), vcltq_u32(t17[1], t18[1])]);
			let mut t20 = Z2;
			let t21: R<2> = R([vandq_u32(t14[0], t19[0]), vandq_u32(t14[1], t19[1])]);
			let t22: R<2> = R([vbicq_u32(t14[0], t19[0]), vbicq_u32(t14[1], t19[1])]);
			{
				let t23: R<2> = R([vmulq_u32(x5[0], t15[0]), vmulq_u32(x5[1], t15[1])]);
				let t24: R<2> = R([vaddq_u32(t23[0], t15[0]), vaddq_u32(t23[1], t15[1])]);
				t20 = R([vbslq_u32(t21[0], t24[0], t20[0]), vbslq_u32(t21[1], t24[1], t20[1])]);
			}
			{
				let t25 = R([vdupq_n_u32(x1); 2]);
				t20 = R([vbslq_u32(t22[0], t25[0], t20[0]), vbslq_u32(t22[1], t25[1], t20[1])]);
			}
			x6 = t20;
			x7 = R([vmulq_u32(x5[0], t15[0]), vmulq_u32(x5[1], t15[1])]);
			let mut t26 = t14;
			loop {
				// Lanes part: each its own rounds.
				let t27: R<2> = R([vcltq_u32(x7[0], x6[0]), vcltq_u32(x7[1], x6[1])]);
				t26 = R([vandq_u32(t26[0], t27[0]), vandq_u32(t26[1], t27[1])]);
				if !any(&t26) { break; }
				let t28 = R([vdupq_n_u32(x2); 2]);
				let mut t29w = 0u32;
				let t29 = core::hint::black_box(&raw mut t29w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t26[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<0>(x7[0]) as usize), t29).write(vgetq_lane_u32::<0>(t28[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t26[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<1>(x7[0]) as usize), t29).write(vgetq_lane_u32::<1>(t28[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t26[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<2>(x7[0]) as usize), t29).write(vgetq_lane_u32::<2>(t28[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t26[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<3>(x7[0]) as usize), t29).write(vgetq_lane_u32::<3>(t28[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t26[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<0>(x7[1]) as usize), t29).write(vgetq_lane_u32::<0>(t28[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t26[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<1>(x7[1]) as usize), t29).write(vgetq_lane_u32::<1>(t28[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t26[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<2>(x7[1]) as usize), t29).write(vgetq_lane_u32::<2>(t28[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t26[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<3>(x7[1]) as usize), t29).write(vgetq_lane_u32::<3>(t28[1]));
				let t30: R<2> = R([vandq_u32(t26[0], live[0]), vandq_u32(t26[1], live[1])]);
				let t31 = x7;
				x7 = R([vsubq_u32(x7[0], t30[0]), vsubq_u32(x7[1], t30[1])]);
			}
			::rerail_ukl_lanes::lib_ukl::ukl_fence_device(::rerail_ukl_lanes::of_mask::<8>(words2(t14)));
			let t32 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(t14)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg4_x3.wrapping_add(32u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32))));
		}
		let t33: R<2> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0]), vbicq_u32(vandq_u32(t0[1], live[1]), t1[1])]);
	}
	x8 = 0u32;
	let mut t34 = live;
	loop {
		// Lanes part: each its own rounds.
		let t35 = R([vdupq_n_u32(if x8 < 65536u32 { u32::MAX } else { 0 }); 2]);
		t34 = R([vandq_u32(t34[0], t35[0]), vandq_u32(t34[1], t35[1])]);
		if !any(&t34) { break; }
		let t36 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(t34)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg4_x3.wrapping_add(32u64.wrapping_mul(4u64) as usize) as usize))));
		let t37 = R([vdupq_n_u32(x4); 2]);
		let t38: R<2> = R([vcgeq_u32(t36[0], t37[0]), vcgeq_u32(t36[1], t37[1])]);
		let t39: R<2> = R([vandq_u32(t34[0], t38[0]), vandq_u32(t34[1], t38[1])]);
		{
			let t40 = R([vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }); 2]);
			res = R([vbslq_u32(t39[0], t40[0], res[0]), vbslq_u32(t39[1], t40[1], res[1])]);
			live = R([vbicq_u32(live[0], t39[0]), vbicq_u32(live[1], t39[1])]);
		}
		let t41: R<2> = R([vandq_u32(t34[0], live[0]), vandq_u32(t34[1], live[1])]);
		let t42 = x8;
		x8 = x8.wrapping_add(1u32);
		t34 = R([vandq_u32(t34[0], live[0]), vandq_u32(t34[1], live[1])]);
	}
	if any(&live) {
		let t43 = R([vdupq_n_u32(if 0i32 != 0 { u32::MAX } else { 0 }); 2]);
		res = R([vbslq_u32(live[0], t43[0], res[0]), vbslq_u32(live[1], t43[1], res[1])]);
		live = R([vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])]);
	}
	res
}

/// `ukl_sg_fill`.
#[inline(always)]
unsafe fn b1_r3sso4_f(l: &Launch, lid0: u32, arg3: *const u8, x1: u32, x2: u32, arg4_x3: *const u8) -> R<2> {
	let mut x4: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res = Z2;
	x4 = x1.wrapping_add(256u32).wrapping_sub(1u32).checked_div(256u32).unwrap_or(0);
	let mut t0 = live;
	let mut t1 = Z2;
	loop {
		// Lanes part: each its own rounds.
		let t2 = R([vdupq_n_u32(if true { u32::MAX } else { 0 }); 2]);
		t0 = R([vandq_u32(vbicq_u32(t0[0], t1[0]), t2[0]), vandq_u32(vbicq_u32(t0[1], t1[1]), t2[1])]);
		if !any(&t0) { break; }
		let t3 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(t0)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg4_x3.wrapping_add(0u64.wrapping_mul(4u64) as usize) as usize))));
		let t4 = R([vdupq_n_u32(x4); 2]);
		let t5: R<2> = R([vcltq_u32(t3[0], t4[0]), vcltq_u32(t3[1], t4[1])]);
		let mut t6 = Z2;
		let t7: R<2> = R([vandq_u32(t0[0], t5[0]), vandq_u32(t0[1], t5[1])]);
		let t8: R<2> = R([vbicq_u32(t0[0], t5[0]), vbicq_u32(t0[1], t5[1])]);
		if any(&t7) {
			let t9 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(t7)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg4_x3.wrapping_add(0u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32))));
			t6 = R([vbslq_u32(t7[0], t9[0], t6[0]), vbslq_u32(t7[1], t9[1], t6[1])]);
		}
		{
			let t10 = R([vdupq_n_u32(x4); 2]);
			t6 = R([vbslq_u32(t8[0], t10[0], t6[0]), vbslq_u32(t8[1], t10[1], t6[1])]);
		}
		x5 = t6;
		let t11 = R([vdupq_n_u32(x4); 2]);
		let t12: R<2> = R([vcgeq_u32(x5[0], t11[0]), vcgeq_u32(x5[1], t11[1])]);
		let t13: R<2> = R([vandq_u32(t0[0], t12[0]), vandq_u32(t0[1], t12[1])]);
		if any(&t13) {
			t1 = R([vorrq_u32(t1[0], t13[0]), vorrq_u32(t1[1], t13[1])]);
		}
		let t14: R<2> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0]), vbicq_u32(vandq_u32(t0[1], live[1]), t1[1])]);
		if any(&t14) {
			let t15 = R([vdupq_n_u32(256u32); 2]);
			let t16: R<2> = R([vmulq_u32(x5[0], t15[0]), vmulq_u32(x5[1], t15[1])]);
			let t17: R<2> = R([vaddq_u32(t16[0], t15[0]), vaddq_u32(t16[1], t15[1])]);
			let t18 = R([vdupq_n_u32(x1); 2]);
			let t19: R<2> = R([vcltq_u32(t17[0], t18[0]), vcltq_u32(t17[1], t18[1])]);
			let mut t20 = Z2;
			let t21: R<2> = R([vandq_u32(t14[0], t19[0]), vandq_u32(t14[1], t19[1])]);
			let t22: R<2> = R([vbicq_u32(t14[0], t19[0]), vbicq_u32(t14[1], t19[1])]);
			{
				let t23: R<2> = R([vmulq_u32(x5[0], t15[0]), vmulq_u32(x5[1], t15[1])]);
				let t24: R<2> = R([vaddq_u32(t23[0], t15[0]), vaddq_u32(t23[1], t15[1])]);
				t20 = R([vbslq_u32(t21[0], t24[0], t20[0]), vbslq_u32(t21[1], t24[1], t20[1])]);
			}
			{
				let t25 = R([vdupq_n_u32(x1); 2]);
				t20 = R([vbslq_u32(t22[0], t25[0], t20[0]), vbslq_u32(t22[1], t25[1], t20[1])]);
			}
			x6 = t20;
			x7 = R([vmulq_u32(x5[0], t15[0]), vmulq_u32(x5[1], t15[1])]);
			let mut t26 = t14;
			loop {
				// Lanes part: each its own rounds.
				let t27: R<2> = R([vcltq_u32(x7[0], x6[0]), vcltq_u32(x7[1], x6[1])]);
				t26 = R([vandq_u32(t26[0], t27[0]), vandq_u32(t26[1], t27[1])]);
				if !any(&t26) { break; }
				let t28 = R([vdupq_n_u32(x2); 2]);
				let mut t29w = 0u32;
				let t29 = core::hint::black_box(&raw mut t29w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t26[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<0>(x7[0]) as usize), t29).write(vgetq_lane_u32::<0>(t28[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t26[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<1>(x7[0]) as usize), t29).write(vgetq_lane_u32::<1>(t28[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t26[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<2>(x7[0]) as usize), t29).write(vgetq_lane_u32::<2>(t28[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t26[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<3>(x7[0]) as usize), t29).write(vgetq_lane_u32::<3>(t28[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t26[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<0>(x7[1]) as usize), t29).write(vgetq_lane_u32::<0>(t28[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t26[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<1>(x7[1]) as usize), t29).write(vgetq_lane_u32::<1>(t28[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t26[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<2>(x7[1]) as usize), t29).write(vgetq_lane_u32::<2>(t28[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t26[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<3>(x7[1]) as usize), t29).write(vgetq_lane_u32::<3>(t28[1]));
				let t30: R<2> = R([vandq_u32(t26[0], live[0]), vandq_u32(t26[1], live[1])]);
				let t31 = x7;
				x7 = R([vsubq_u32(x7[0], t30[0]), vsubq_u32(x7[1], t30[1])]);
			}
			::rerail_ukl_lanes::lib_ukl::ukl_fence_device(::rerail_ukl_lanes::of_mask::<8>(words2(t14)));
			let t32 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(t14)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg4_x3.wrapping_add(32u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32))));
		}
		let t33: R<2> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0]), vbicq_u32(vandq_u32(t0[1], live[1]), t1[1])]);
	}
	x8 = 0u32;
	let mut t34 = live;
	loop {
		// Lanes part: each its own rounds.
		let t35 = R([vdupq_n_u32(if x8 < 65536u32 { u32::MAX } else { 0 }); 2]);
		t34 = R([vandq_u32(t34[0], t35[0]), vandq_u32(t34[1], t35[1])]);
		if !any(&t34) { break; }
		let t36 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(t34)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg4_x3.wrapping_add(32u64.wrapping_mul(4u64) as usize) as usize))));
		let t37 = R([vdupq_n_u32(x4); 2]);
		let t38: R<2> = R([vcgeq_u32(t36[0], t37[0]), vcgeq_u32(t36[1], t37[1])]);
		let t39: R<2> = R([vandq_u32(t34[0], t38[0]), vandq_u32(t34[1], t38[1])]);
		{
			let t40 = R([vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }); 2]);
			res = R([vbslq_u32(t39[0], t40[0], res[0]), vbslq_u32(t39[1], t40[1], res[1])]);
			live = R([vbicq_u32(live[0], t39[0]), vbicq_u32(live[1], t39[1])]);
		}
		let t41: R<2> = R([vandq_u32(t34[0], live[0]), vandq_u32(t34[1], live[1])]);
		let t42 = x8;
		x8 = x8.wrapping_add(1u32);
		t34 = R([vandq_u32(t34[0], live[0]), vandq_u32(t34[1], live[1])]);
	}
	if any(&live) {
		let t43 = R([vdupq_n_u32(if 0i32 != 0 { u32::MAX } else { 0 }); 2]);
		res = R([vbslq_u32(live[0], t43[0], res[0]), vbslq_u32(live[1], t43[1], res[1])]);
		live = R([vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])]);
	}
	res
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3sllig_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: R<2>, x6: R<2>, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x11: u32 = 0;
	let [mut x9, mut x12, mut x13] = [Z2; 3];
	let [mut x10, mut x14] = [Z4; 2];
	let mut live = k;
	let t0: R<2> = R([vmvnq_u32(x5[0]), vmvnq_u32(x5[1])]);
	let t1: R<2> = R([vandq_u32(live[0], t0[0]), vandq_u32(live[1], t0[1])]);
	if any(&t1) {
		let t2: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t3 = R([vdupq_n_u32(x4); 2]);
		let t4: R<2> = R([vcltq_u32(t2[0], t3[0]), vcltq_u32(t2[1], t3[1])]);
		let t5: R<2> = R([vandq_u32(t1[0], t4[0]), vandq_u32(t1[1], t4[1])]);
		{
			let t6 = b7_r0r1sg_p(l, lid0, t5, arg0, arg1, arg0);
			b6_ag4r2l_p(l, lid0, t5, arg2, t6);
		}
		live = R([vbicq_u32(live[0], t1[0]), vbicq_u32(live[1], t1[1])]);
	}
	if any(&live) {
		x9 = R([vdupq_n_u32(4294967295u32); 2]);
		let t7: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t8 = R([vdupq_n_u32(x4); 2]);
		let t9: R<2> = R([vcltq_u32(t7[0], t8[0]), vcltq_u32(t7[1], t8[1])]);
		let t10: R<2> = R([vandq_u32(live[0], t9[0]), vandq_u32(live[1], t9[1])]);
		{
			x10 = b8_r0r1sg_p(l, lid0, t10, arg0, arg1, arg0);
			let t11: u64 = 1u64.wrapping_shl(32u64 as u32);
			let t12 = R([vdupq_n_u32(t11 as u32); 2]);
			let t13 = R([vdupq_n_u32((t11 >> 32) as u32); 2]);
			let t14: R<4> = R([vandq_u32(x10[0], t12[0]), vandq_u32(x10[1], t12[1]), vandq_u32(x10[2], t13[0]), vandq_u32(x10[3], t13[1])]);
			let t15 = Z2;
			let t16: R<2> = R([veq64q_u32(t14[0], t14[2], t15[0], vdupq_n_u32(0)), veq64q_u32(t14[1], t14[3], t15[1], vdupq_n_u32(0))]);
			let t17: R<2> = R([vmvnq_u32(t16[0]), vmvnq_u32(t16[1])]);
			let mut t18 = Z2;
			let t19: R<2> = R([vandq_u32(t10[0], t17[0]), vandq_u32(t10[1], t17[1])]);
			let t20: R<2> = R([vbicq_u32(t10[0], t17[0]), vbicq_u32(t10[1], t17[1])]);
			{
				let t21: R<2> = R([x10[0], x10[1]]);
				let t22 = R([vdupq_n_u32(2147483648u32); 2]);
				let t23: R<2> = R([vorrq_u32(t22[0], t21[0]), vorrq_u32(t22[1], t21[1])]);
				t18 = R([vbslq_u32(t19[0], t23[0], t18[0]), vbslq_u32(t19[1], t23[1], t18[1])]);
			}
			{
				let t24: R<2> = R([x10[0], x10[1]]);
				t18 = R([vbslq_u32(t20[0], t24[0], t18[0]), vbslq_u32(t20[1], t24[1], t18[1])]);
			}
			x9 = R([vbslq_u32(t10[0], t18[0], x9[0]), vbslq_u32(t10[1], t18[1], x9[1])]);
			b6_ag4r2l_p(l, lid0, t10, arg2, x9);
		}
		b9_r3gi_p(l, lid0, live, arg3, x7);
		let t25 = R([vdupq_n_u32(x4); 2]);
		let t26: R<2> = R([vcgeq_u32(t7[0], t25[0]), vcgeq_u32(t7[1], t25[1])]);
		let t27: R<2> = R([vandq_u32(live[0], t26[0]), vandq_u32(live[1], t26[1])]);
		{
			live = R([vbicq_u32(live[0], t27[0]), vbicq_u32(live[1], t27[1])]);
		}
		if any(&live) {
			x11 = 0u32;
			let mut t28 = live;
			loop {
				// Lanes part: each its own rounds.
				let t29 = R([vdupq_n_u32(2147483648u32); 2]);
				let t30: R<2> = R([vandq_u32(x9[0], t29[0]), vandq_u32(x9[1], t29[1])]);
				let t31 = Z2;
				let t32: R<2> = R([vcneq_u32(t30[0], t31[0]), vcneq_u32(t30[1], t31[1])]);
				let t33 = R([vdupq_n_u32(4294967294u32); 2]);
				let t34: R<2> = R([vcltq_u32(x9[0], t33[0]), vcltq_u32(x9[1], t33[1])]);
				let t35: R<2> = R([vandq_u32(t32[0], t34[0]), vandq_u32(t32[1], t34[1])]);
				let t36: R<2> = R([vandq_u32(vdupq_n_u32(if x11 < 7u32 { u32::MAX } else { 0 }), t35[0]), vandq_u32(vdupq_n_u32(if x11 < 7u32 { u32::MAX } else { 0 }), t35[1])]);
				t28 = R([vandq_u32(t28[0], t36[0]), vandq_u32(t28[1], t36[1])]);
				if !any(&t28) { break; }
				let t37 = R([vdupq_n_u32(2147483647u32); 2]);
				x12 = R([vandq_u32(x9[0], t37[0]), vandq_u32(x9[1], t37[1])]);
				x13 = t33;
				let t38 = regs2(::rerail_ukl_lanes::mask_words(::rerail_ukl_lanes::lib_ukl::ukl_sg_published(::rerail_ukl_lanes::of_mask::<8>(words2(t28)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg3 as usize), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x12)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x6)))));
				let t39: R<2> = R([vandq_u32(t28[0], t38[0]), vandq_u32(t28[1], t38[1])]);
				if any(&t39) {
					let t40 = b11_al4r2_p(l, lid0, t39, arg2, x12);
					x13 = R([vbslq_u32(t39[0], t40[0], x13[0]), vbslq_u32(t39[1], t40[1], x13[1])]);
				}
				let t41: R<2> = R([vceqq_u32(x13[0], t33[0]), vceqq_u32(x13[1], t33[1])]);
				let t42: R<2> = R([vandq_u32(t28[0], t41[0]), vandq_u32(t28[1], t41[1])]);
				{
					x14 = b8_r0r1sl_p(l, lid0, t42, arg0, arg1, arg0, x12);
					let t43: u64 = 1u64.wrapping_shl(32u64 as u32);
					let t44 = R([vdupq_n_u32(t43 as u32); 2]);
					let t45 = R([vdupq_n_u32((t43 >> 32) as u32); 2]);
					let t46: R<4> = R([vandq_u32(x14[0], t44[0]), vandq_u32(x14[1], t44[1]), vandq_u32(x14[2], t45[0]), vandq_u32(x14[3], t45[1])]);
					let t47: R<2> = R([veq64q_u32(t46[0], t46[2], t31[0], vdupq_n_u32(0)), veq64q_u32(t46[1], t46[3], t31[1], vdupq_n_u32(0))]);
					let t48: R<2> = R([vmvnq_u32(t47[0]), vmvnq_u32(t47[1])]);
					let mut t49 = Z2;
					let t50: R<2> = R([vandq_u32(t42[0], t48[0]), vandq_u32(t42[1], t48[1])]);
					let t51: R<2> = R([vbicq_u32(t42[0], t48[0]), vbicq_u32(t42[1], t48[1])]);
					{
						let t52: R<2> = R([x14[0], x14[1]]);
						let t53: R<2> = R([vorrq_u32(t29[0], t52[0]), vorrq_u32(t29[1], t52[1])]);
						t49 = R([vbslq_u32(t50[0], t53[0], t49[0]), vbslq_u32(t50[1], t53[1], t49[1])]);
					}
					{
						let t54: R<2> = R([x14[0], x14[1]]);
						t49 = R([vbslq_u32(t51[0], t54[0], t49[0]), vbslq_u32(t51[1], t54[1], t49[1])]);
					}
					x13 = R([vbslq_u32(t42[0], t49[0], x13[0]), vbslq_u32(t42[1], t49[1], x13[1])]);
				}
				x9 = R([vbslq_u32(t28[0], x13[0], x9[0]), vbslq_u32(t28[1], x13[1], x9[1])]);
				let t55: R<2> = R([vandq_u32(t28[0], live[0]), vandq_u32(t28[1], live[1])]);
				let t56 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t57 = R([vdupq_n_u32(2147483648u32); 2]);
			let t58: R<2> = R([vandq_u32(x9[0], t57[0]), vandq_u32(x9[1], t57[1])]);
			let t59 = Z2;
			let t60: R<2> = R([vcneq_u32(t58[0], t59[0]), vcneq_u32(t58[1], t59[1])]);
			let t61 = R([vdupq_n_u32(4294967294u32); 2]);
			let t62: R<2> = R([vcltq_u32(x9[0], t61[0]), vcltq_u32(x9[1], t61[1])]);
			let t63: R<2> = R([vandq_u32(t60[0], t62[0]), vandq_u32(t60[1], t62[1])]);
			let t64: R<2> = R([vandq_u32(live[0], t63[0]), vandq_u32(live[1], t63[1])]);
			{
				let t65 = R([vdupq_n_u32(2147483647u32); 2]);
				let t66: R<2> = R([vandq_u32(x9[0], t65[0]), vandq_u32(x9[1], t65[1])]);
				let t67 = b7_r0r1sl_p(l, lid0, t64, arg0, arg1, arg0, t66);
				x9 = R([vbslq_u32(t64[0], t67[0], x9[0]), vbslq_u32(t64[1], t67[1], x9[1])]);
			}
			b6_ag4r2l_p(l, lid0, live, arg2, x9);
		}
	}
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3sllig_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: R<2>, x6: R<2>, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x11: u32 = 0;
	let [mut x9, mut x12, mut x13] = [Z2; 3];
	let [mut x10, mut x14] = [Z4; 2];
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let t0: R<2> = R([vmvnq_u32(x5[0]), vmvnq_u32(x5[1])]);
	if any(&t0) {
		let t1: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t2 = R([vdupq_n_u32(x4); 2]);
		let t3: R<2> = R([vcltq_u32(t1[0], t2[0]), vcltq_u32(t1[1], t2[1])]);
		let t4: R<2> = R([vandq_u32(t0[0], t3[0]), vandq_u32(t0[1], t3[1])]);
		{
			let t5 = b7_r0r1sg_p(l, lid0, t4, arg0, arg1, arg0);
			b6_ag4r2l_p(l, lid0, t4, arg2, t5);
		}
		live = R([vbicq_u32(live[0], t0[0]), vbicq_u32(live[1], t0[1])]);
	}
	if any(&live) {
		x9 = R([vdupq_n_u32(4294967295u32); 2]);
		let t6: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t7 = R([vdupq_n_u32(x4); 2]);
		let t8: R<2> = R([vcltq_u32(t6[0], t7[0]), vcltq_u32(t6[1], t7[1])]);
		let t9: R<2> = R([vandq_u32(live[0], t8[0]), vandq_u32(live[1], t8[1])]);
		{
			x10 = b8_r0r1sg_p(l, lid0, t9, arg0, arg1, arg0);
			let t10: u64 = 1u64.wrapping_shl(32u64 as u32);
			let t11 = R([vdupq_n_u32(t10 as u32); 2]);
			let t12 = R([vdupq_n_u32((t10 >> 32) as u32); 2]);
			let t13: R<4> = R([vandq_u32(x10[0], t11[0]), vandq_u32(x10[1], t11[1]), vandq_u32(x10[2], t12[0]), vandq_u32(x10[3], t12[1])]);
			let t14 = Z2;
			let t15: R<2> = R([veq64q_u32(t13[0], t13[2], t14[0], vdupq_n_u32(0)), veq64q_u32(t13[1], t13[3], t14[1], vdupq_n_u32(0))]);
			let t16: R<2> = R([vmvnq_u32(t15[0]), vmvnq_u32(t15[1])]);
			let mut t17 = Z2;
			let t18: R<2> = R([vandq_u32(t9[0], t16[0]), vandq_u32(t9[1], t16[1])]);
			let t19: R<2> = R([vbicq_u32(t9[0], t16[0]), vbicq_u32(t9[1], t16[1])]);
			{
				let t20: R<2> = R([x10[0], x10[1]]);
				let t21 = R([vdupq_n_u32(2147483648u32); 2]);
				let t22: R<2> = R([vorrq_u32(t21[0], t20[0]), vorrq_u32(t21[1], t20[1])]);
				t17 = R([vbslq_u32(t18[0], t22[0], t17[0]), vbslq_u32(t18[1], t22[1], t17[1])]);
			}
			{
				let t23: R<2> = R([x10[0], x10[1]]);
				t17 = R([vbslq_u32(t19[0], t23[0], t17[0]), vbslq_u32(t19[1], t23[1], t17[1])]);
			}
			x9 = R([vbslq_u32(t9[0], t17[0], x9[0]), vbslq_u32(t9[1], t17[1], x9[1])]);
			b6_ag4r2l_p(l, lid0, t9, arg2, x9);
		}
		b9_r3gi_p(l, lid0, live, arg3, x7);
		let t24 = R([vdupq_n_u32(x4); 2]);
		let t25: R<2> = R([vcgeq_u32(t6[0], t24[0]), vcgeq_u32(t6[1], t24[1])]);
		let t26: R<2> = R([vandq_u32(live[0], t25[0]), vandq_u32(live[1], t25[1])]);
		{
			live = R([vbicq_u32(live[0], t26[0]), vbicq_u32(live[1], t26[1])]);
		}
		if any(&live) {
			x11 = 0u32;
			let mut t27 = live;
			loop {
				// Lanes part: each its own rounds.
				let t28 = R([vdupq_n_u32(2147483648u32); 2]);
				let t29: R<2> = R([vandq_u32(x9[0], t28[0]), vandq_u32(x9[1], t28[1])]);
				let t30 = Z2;
				let t31: R<2> = R([vcneq_u32(t29[0], t30[0]), vcneq_u32(t29[1], t30[1])]);
				let t32 = R([vdupq_n_u32(4294967294u32); 2]);
				let t33: R<2> = R([vcltq_u32(x9[0], t32[0]), vcltq_u32(x9[1], t32[1])]);
				let t34: R<2> = R([vandq_u32(t31[0], t33[0]), vandq_u32(t31[1], t33[1])]);
				let t35: R<2> = R([vandq_u32(vdupq_n_u32(if x11 < 7u32 { u32::MAX } else { 0 }), t34[0]), vandq_u32(vdupq_n_u32(if x11 < 7u32 { u32::MAX } else { 0 }), t34[1])]);
				t27 = R([vandq_u32(t27[0], t35[0]), vandq_u32(t27[1], t35[1])]);
				if !any(&t27) { break; }
				let t36 = R([vdupq_n_u32(2147483647u32); 2]);
				x12 = R([vandq_u32(x9[0], t36[0]), vandq_u32(x9[1], t36[1])]);
				x13 = t32;
				let t37 = regs2(::rerail_ukl_lanes::mask_words(::rerail_ukl_lanes::lib_ukl::ukl_sg_published(::rerail_ukl_lanes::of_mask::<8>(words2(t27)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg3 as usize), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x12)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x6)))));
				let t38: R<2> = R([vandq_u32(t27[0], t37[0]), vandq_u32(t27[1], t37[1])]);
				if any(&t38) {
					let t39 = b11_al4r2_p(l, lid0, t38, arg2, x12);
					x13 = R([vbslq_u32(t38[0], t39[0], x13[0]), vbslq_u32(t38[1], t39[1], x13[1])]);
				}
				let t40: R<2> = R([vceqq_u32(x13[0], t32[0]), vceqq_u32(x13[1], t32[1])]);
				let t41: R<2> = R([vandq_u32(t27[0], t40[0]), vandq_u32(t27[1], t40[1])]);
				{
					x14 = b8_r0r1sl_p(l, lid0, t41, arg0, arg1, arg0, x12);
					let t42: u64 = 1u64.wrapping_shl(32u64 as u32);
					let t43 = R([vdupq_n_u32(t42 as u32); 2]);
					let t44 = R([vdupq_n_u32((t42 >> 32) as u32); 2]);
					let t45: R<4> = R([vandq_u32(x14[0], t43[0]), vandq_u32(x14[1], t43[1]), vandq_u32(x14[2], t44[0]), vandq_u32(x14[3], t44[1])]);
					let t46: R<2> = R([veq64q_u32(t45[0], t45[2], t30[0], vdupq_n_u32(0)), veq64q_u32(t45[1], t45[3], t30[1], vdupq_n_u32(0))]);
					let t47: R<2> = R([vmvnq_u32(t46[0]), vmvnq_u32(t46[1])]);
					let mut t48 = Z2;
					let t49: R<2> = R([vandq_u32(t41[0], t47[0]), vandq_u32(t41[1], t47[1])]);
					let t50: R<2> = R([vbicq_u32(t41[0], t47[0]), vbicq_u32(t41[1], t47[1])]);
					{
						let t51: R<2> = R([x14[0], x14[1]]);
						let t52: R<2> = R([vorrq_u32(t28[0], t51[0]), vorrq_u32(t28[1], t51[1])]);
						t48 = R([vbslq_u32(t49[0], t52[0], t48[0]), vbslq_u32(t49[1], t52[1], t48[1])]);
					}
					{
						let t53: R<2> = R([x14[0], x14[1]]);
						t48 = R([vbslq_u32(t50[0], t53[0], t48[0]), vbslq_u32(t50[1], t53[1], t48[1])]);
					}
					x13 = R([vbslq_u32(t41[0], t48[0], x13[0]), vbslq_u32(t41[1], t48[1], x13[1])]);
				}
				x9 = R([vbslq_u32(t27[0], x13[0], x9[0]), vbslq_u32(t27[1], x13[1], x9[1])]);
				let t54: R<2> = R([vandq_u32(t27[0], live[0]), vandq_u32(t27[1], live[1])]);
				let t55 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t56 = R([vdupq_n_u32(2147483648u32); 2]);
			let t57: R<2> = R([vandq_u32(x9[0], t56[0]), vandq_u32(x9[1], t56[1])]);
			let t58 = Z2;
			let t59: R<2> = R([vcneq_u32(t57[0], t58[0]), vcneq_u32(t57[1], t58[1])]);
			let t60 = R([vdupq_n_u32(4294967294u32); 2]);
			let t61: R<2> = R([vcltq_u32(x9[0], t60[0]), vcltq_u32(x9[1], t60[1])]);
			let t62: R<2> = R([vandq_u32(t59[0], t61[0]), vandq_u32(t59[1], t61[1])]);
			let t63: R<2> = R([vandq_u32(live[0], t62[0]), vandq_u32(live[1], t62[1])]);
			{
				let t64 = R([vdupq_n_u32(2147483647u32); 2]);
				let t65: R<2> = R([vandq_u32(x9[0], t64[0]), vandq_u32(x9[1], t64[1])]);
				let t66 = b7_r0r1sl_p(l, lid0, t63, arg0, arg1, arg0, t65);
				x9 = R([vbslq_u32(t63[0], t66[0], x9[0]), vbslq_u32(t63[1], t66[1], x9[1])]);
			}
			b6_ag4r2l_p(l, lid0, live, arg2, x9);
		}
	}
}

/// `ukl_atomic_store`.
#[inline(always)]
unsafe fn b6_ag4r2l_p(l: &Launch, lid0: u32, k: R<2>, arg2: *const u8, x1: R<2>) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = (arg2 as *mut u32).add(gid0 as usize);
	if all(&live) {
		vst1q_u32(t0.add(0), x1[0]);
		vst1q_u32(t0.add(4), x1[1]);
	} else {
		let mut t1w = 0u32;
		let t1 = core::hint::black_box(&raw mut t1w);
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t0.add(0), t1).write(vgetq_lane_u32::<0>(x1[0]));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t0.add(1), t1).write(vgetq_lane_u32::<1>(x1[0]));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t0.add(2), t1).write(vgetq_lane_u32::<2>(x1[0]));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t0.add(3), t1).write(vgetq_lane_u32::<3>(x1[0]));
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t0.add(4), t1).write(vgetq_lane_u32::<0>(x1[1]));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t0.add(5), t1).write(vgetq_lane_u32::<1>(x1[1]));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t0.add(6), t1).write(vgetq_lane_u32::<2>(x1[1]));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t0.add(7), t1).write(vgetq_lane_u32::<3>(x1[1]));
	}
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b7_r0r1sg_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, x2: *const u8) -> R<2> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	x4 = b8_r0r1sg_p(l, lid0, live, arg0, arg1, x2);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1: u64 = 1u64.wrapping_shl(32u64 as u32);
		let t2 = R([vdupq_n_u32(t1 as u32); 2]);
		let t3 = R([vdupq_n_u32((t1 >> 32) as u32); 2]);
		let t4: R<4> = R([vandq_u32(x4[0], t2[0]), vandq_u32(x4[1], t2[1]), vandq_u32(x4[2], t3[0]), vandq_u32(x4[3], t3[1])]);
		let t5 = Z2;
		let t6: R<2> = R([veq64q_u32(t4[0], t4[2], t5[0], vdupq_n_u32(0)), veq64q_u32(t4[1], t4[3], t5[1], vdupq_n_u32(0))]);
		let t7: R<2> = R([vmvnq_u32(t6[0]), vmvnq_u32(t6[1])]);
		t0 = R([vandq_u32(t0[0], t7[0]), vandq_u32(t0[1], t7[1])]);
		if !any(&t0) { break; }
		let t8: R<2> = R([x4[0], x4[1]]);
		let t9 = b8_r0r1sl_p(l, lid0, t0, arg0, arg1, x2, t8);
		x4 = R([vbslq_u32(t0[0], t9[0], x4[0]), vbslq_u32(t0[1], t9[1], x4[1]), vbslq_u32(t0[0], t9[2], x4[2]), vbslq_u32(t0[1], t9[3], x4[3])]);
	}
	res = R([x4[0], x4[1]]);
	return res;
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b7_r0r1sl_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: R<2>) -> R<2> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	x4 = b8_r0r1sl_p(l, lid0, live, arg0, arg1, x2, x3);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1: u64 = 1u64.wrapping_shl(32u64 as u32);
		let t2 = R([vdupq_n_u32(t1 as u32); 2]);
		let t3 = R([vdupq_n_u32((t1 >> 32) as u32); 2]);
		let t4: R<4> = R([vandq_u32(x4[0], t2[0]), vandq_u32(x4[1], t2[1]), vandq_u32(x4[2], t3[0]), vandq_u32(x4[3], t3[1])]);
		let t5 = Z2;
		let t6: R<2> = R([veq64q_u32(t4[0], t4[2], t5[0], vdupq_n_u32(0)), veq64q_u32(t4[1], t4[3], t5[1], vdupq_n_u32(0))]);
		let t7: R<2> = R([vmvnq_u32(t6[0]), vmvnq_u32(t6[1])]);
		t0 = R([vandq_u32(t0[0], t7[0]), vandq_u32(t0[1], t7[1])]);
		if !any(&t0) { break; }
		let t8: R<2> = R([x4[0], x4[1]]);
		let t9 = b8_r0r1sl_p(l, lid0, t0, arg0, arg1, x2, t8);
		x4 = R([vbslq_u32(t0[0], t9[0], x4[0]), vbslq_u32(t0[1], t9[1], x4[1]), vbslq_u32(t0[0], t9[2], x4[2]), vbslq_u32(t0[1], t9[3], x4[3])]);
	}
	res = R([x4[0], x4[1]]);
	return res;
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b8_r0r1sg_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, x2: *const u8) -> R<4> {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
	let t1 = Z2;
	let t2: R<2> = R([vceqq_u32(t0[0], t1[0]), vceqq_u32(t0[1], t1[1])]);
	let t3: R<2> = R([vandq_u32(live[0], t2[0]), vandq_u32(live[1], t2[1])]);
	{
		let t4 = R([vdupq_n_u32(4294967295u32); 2]);
		let t5: R<4> = R([t4[0], t4[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
		res = R([vbslq_u32(t3[0], t5[0], res[0]), vbslq_u32(t3[1], t5[1], res[1]), vbslq_u32(t3[0], t5[2], res[2]), vbslq_u32(t3[1], t5[3], res[3])]);
		live = R([vbicq_u32(live[0], t3[0]), vbicq_u32(live[1], t3[1])]);
	}
	if any(&live) {
		x4 = gid0.wrapping_sub(1u32);
		x5 = if (x4 & 1023u32) <= 1016u32 { b12_r0r1si_p(l, lid0, live, arg0, arg1, x2, x4) } else { b12_r0r1si_p(l, lid0, live, arg0, arg1, x2, x4) };
		let t6 = R([vdupq_n_u32(1u32); 2]);
		let t7: R<2> = R([vandq_u32(x5[0], t6[0]), vandq_u32(x5[1], t6[1])]);
		let t8: R<2> = R([vceqq_u32(t7[0], t1[0]), vceqq_u32(t7[1], t1[1])]);
		let t9: R<2> = R([vandq_u32(live[0], t8[0]), vandq_u32(live[1], t8[1])]);
		{
			let t10: R<2> = R([vaddq_u32(vdupq_n_u32(x4), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x4), vld1q_u32(LANE[1].as_ptr()))]);
			let t11: R<4> = R([t10[0], t10[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
			res = R([vbslq_u32(t9[0], t11[0], res[0]), vbslq_u32(t9[1], t11[1], res[1]), vbslq_u32(t9[0], t11[2], res[2]), vbslq_u32(t9[1], t11[3], res[3])]);
			live = R([vbicq_u32(live[0], t9[0]), vbicq_u32(live[1], t9[1])]);
		}
		if any(&live) {
			let t12: R<4> = R([vorrq_u32(vshrq_n_u32::<2>(x5[0]), vshlq_n_u32::<30>(x5[2])), vorrq_u32(vshrq_n_u32::<2>(x5[1]), vshlq_n_u32::<30>(x5[3])), vshrq_n_u32::<2>(x5[2]), vshrq_n_u32::<2>(x5[3])]);
			x6 = R([t12[0], t12[1]]);
			let t13: R<2> = R([vsubq_u32(x6[0], t6[0]), vsubq_u32(x6[1], t6[1])]);
			let t14: R<2> = R([vcgeq_u32(t13[0], t0[0]), vcgeq_u32(t13[1], t0[1])]);
			let t15: R<2> = R([vandq_u32(live[0], t14[0]), vandq_u32(live[1], t14[1])]);
			{
				let t16 = R([vdupq_n_u32(4294967295u32); 2]);
				let t17: R<4> = R([t16[0], t16[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
				res = R([vbslq_u32(t15[0], t17[0], res[0]), vbslq_u32(t15[1], t17[1], res[1]), vbslq_u32(t15[0], t17[2], res[2]), vbslq_u32(t15[1], t17[3], res[3])]);
				live = R([vbicq_u32(live[0], t15[0]), vbicq_u32(live[1], t15[1])]);
			}
			if any(&live) {
				x7 = R([vsubq_u32(t0[0], x6[0]), vsubq_u32(t0[1], x6[1])]);
				let t18 = R([vdupq_n_u32(2u32); 2]);
				let t19: R<2> = R([vandq_u32(x5[0], t18[0]), vandq_u32(x5[1], t18[1])]);
				let t20: R<2> = R([vceqq_u32(t19[0], t1[0]), vceqq_u32(t19[1], t1[1])]);
				let t21: R<2> = R([vmvnq_u32(t20[0]), vmvnq_u32(t20[1])]);
				let t22: R<2> = R([vandq_u32(live[0], t21[0]), vandq_u32(live[1], t21[1])]);
				{
					let t23: R<4> = R([x7[0], x7[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
					res = R([vbslq_u32(t22[0], t23[0], res[0]), vbslq_u32(t22[1], t23[1], res[1]), vbslq_u32(t22[0], t23[2], res[2]), vbslq_u32(t22[1], t23[3], res[3])]);
					live = R([vbicq_u32(live[0], t22[0]), vbicq_u32(live[1], t22[1])]);
				}
				if any(&live) {
					let t24: R<2> = R([vceqq_u32(x7[0], t1[0]), vceqq_u32(x7[1], t1[1])]);
					let t25: R<2> = R([vandq_u32(live[0], t24[0]), vandq_u32(live[1], t24[1])]);
					{
						let t26 = R([vdupq_n_u32(4294967295u32); 2]);
						let t27: R<4> = R([t26[0], t26[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
						res = R([vbslq_u32(t25[0], t27[0], res[0]), vbslq_u32(t25[1], t27[1], res[1]), vbslq_u32(t25[0], t27[2], res[2]), vbslq_u32(t25[1], t27[3], res[3])]);
						live = R([vbicq_u32(live[0], t25[0]), vbicq_u32(live[1], t25[1])]);
					}
					if any(&live) {
						let t28: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t29 = R([vdupq_n_u32(t28 as u32); 2]);
						let t30 = R([vdupq_n_u32((t28 >> 32) as u32); 2]);
						let t31: R<4> = R([vorrq_u32(t29[0], x7[0]), vorrq_u32(t29[1], x7[1]), t30[0], t30[1]]);
						res = R([vbslq_u32(live[0], t31[0], res[0]), vbslq_u32(live[1], t31[1], res[1]), vbslq_u32(live[0], t31[2], res[2]), vbslq_u32(live[1], t31[3], res[3])]);
						live = R([vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])]);
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b8_r0r1sl_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: R<2>) -> R<4> {
	let [mut x4, mut x6, mut x7] = [Z2; 3];
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0 = Z2;
	let t1: R<2> = R([vceqq_u32(x3[0], t0[0]), vceqq_u32(x3[1], t0[1])]);
	let t2: R<2> = R([vandq_u32(live[0], t1[0]), vandq_u32(live[1], t1[1])]);
	{
		let t3 = R([vdupq_n_u32(4294967295u32); 2]);
		let t4: R<4> = R([t3[0], t3[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
		res = R([vbslq_u32(t2[0], t4[0], res[0]), vbslq_u32(t2[1], t4[1], res[1]), vbslq_u32(t2[0], t4[2], res[2]), vbslq_u32(t2[1], t4[3], res[3])]);
		live = R([vbicq_u32(live[0], t2[0]), vbicq_u32(live[1], t2[1])]);
	}
	if any(&live) {
		let t5 = R([vdupq_n_u32(1u32); 2]);
		x4 = R([vsubq_u32(x3[0], t5[0]), vsubq_u32(x3[1], t5[1])]);
		x5 = b12_r0r1sl_p(l, lid0, live, arg0, arg1, x2, x4);
		let t6: R<2> = R([vandq_u32(x5[0], t5[0]), vandq_u32(x5[1], t5[1])]);
		let t7: R<2> = R([vceqq_u32(t6[0], t0[0]), vceqq_u32(t6[1], t0[1])]);
		let t8: R<2> = R([vandq_u32(live[0], t7[0]), vandq_u32(live[1], t7[1])]);
		{
			let t9: R<4> = R([x4[0], x4[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
			res = R([vbslq_u32(t8[0], t9[0], res[0]), vbslq_u32(t8[1], t9[1], res[1]), vbslq_u32(t8[0], t9[2], res[2]), vbslq_u32(t8[1], t9[3], res[3])]);
			live = R([vbicq_u32(live[0], t8[0]), vbicq_u32(live[1], t8[1])]);
		}
		if any(&live) {
			let t10: R<4> = R([vorrq_u32(vshrq_n_u32::<2>(x5[0]), vshlq_n_u32::<30>(x5[2])), vorrq_u32(vshrq_n_u32::<2>(x5[1]), vshlq_n_u32::<30>(x5[3])), vshrq_n_u32::<2>(x5[2]), vshrq_n_u32::<2>(x5[3])]);
			x6 = R([t10[0], t10[1]]);
			let t11: R<2> = R([vsubq_u32(x6[0], t5[0]), vsubq_u32(x6[1], t5[1])]);
			let t12: R<2> = R([vcgeq_u32(t11[0], x3[0]), vcgeq_u32(t11[1], x3[1])]);
			let t13: R<2> = R([vandq_u32(live[0], t12[0]), vandq_u32(live[1], t12[1])]);
			{
				let t14 = R([vdupq_n_u32(4294967295u32); 2]);
				let t15: R<4> = R([t14[0], t14[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
				res = R([vbslq_u32(t13[0], t15[0], res[0]), vbslq_u32(t13[1], t15[1], res[1]), vbslq_u32(t13[0], t15[2], res[2]), vbslq_u32(t13[1], t15[3], res[3])]);
				live = R([vbicq_u32(live[0], t13[0]), vbicq_u32(live[1], t13[1])]);
			}
			if any(&live) {
				x7 = R([vsubq_u32(x3[0], x6[0]), vsubq_u32(x3[1], x6[1])]);
				let t16 = R([vdupq_n_u32(2u32); 2]);
				let t17: R<2> = R([vandq_u32(x5[0], t16[0]), vandq_u32(x5[1], t16[1])]);
				let t18: R<2> = R([vceqq_u32(t17[0], t0[0]), vceqq_u32(t17[1], t0[1])]);
				let t19: R<2> = R([vmvnq_u32(t18[0]), vmvnq_u32(t18[1])]);
				let t20: R<2> = R([vandq_u32(live[0], t19[0]), vandq_u32(live[1], t19[1])]);
				{
					let t21: R<4> = R([x7[0], x7[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
					res = R([vbslq_u32(t20[0], t21[0], res[0]), vbslq_u32(t20[1], t21[1], res[1]), vbslq_u32(t20[0], t21[2], res[2]), vbslq_u32(t20[1], t21[3], res[3])]);
					live = R([vbicq_u32(live[0], t20[0]), vbicq_u32(live[1], t20[1])]);
				}
				if any(&live) {
					let t22: R<2> = R([vceqq_u32(x7[0], t0[0]), vceqq_u32(x7[1], t0[1])]);
					let t23: R<2> = R([vandq_u32(live[0], t22[0]), vandq_u32(live[1], t22[1])]);
					{
						let t24 = R([vdupq_n_u32(4294967295u32); 2]);
						let t25: R<4> = R([t24[0], t24[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
						res = R([vbslq_u32(t23[0], t25[0], res[0]), vbslq_u32(t23[1], t25[1], res[1]), vbslq_u32(t23[0], t25[2], res[2]), vbslq_u32(t23[1], t25[3], res[3])]);
						live = R([vbicq_u32(live[0], t23[0]), vbicq_u32(live[1], t23[1])]);
					}
					if any(&live) {
						let t26: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t27 = R([vdupq_n_u32(t26 as u32); 2]);
						let t28 = R([vdupq_n_u32((t26 >> 32) as u32); 2]);
						let t29: R<4> = R([vorrq_u32(t27[0], x7[0]), vorrq_u32(t27[1], x7[1]), t28[0], t28[1]]);
						res = R([vbslq_u32(live[0], t29[0], res[0]), vbslq_u32(live[1], t29[1], res[1]), vbslq_u32(live[0], t29[2], res[2]), vbslq_u32(live[1], t29[3], res[3])]);
						live = R([vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])]);
					}
				}
			}
		}
	}
	res
}

/// `ukl_sg_publish`.
#[inline(always)]
unsafe fn b9_r3gi_p(l: &Launch, lid0: u32, k: R<2>, arg3: *const u8, x2: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = k;
	let t0: R<2> = R([vaddq_u32(vdupq_n_u32(x2), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x2), vld1q_u32(LANE[1].as_ptr()))]);
	let t1 = R([vdupq_n_u32(31u32); 2]);
	let t2: R<2> = R([vceqq_u32(t0[0], t1[0]), vceqq_u32(t0[1], t1[1])]);
	let t3: R<2> = R([vandq_u32(live[0], t2[0]), vandq_u32(live[1], t2[1])]);
	{
		let t4: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t5: R<2> = R([vshlq_u32(t4[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))), vshlq_u32(t4[1], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
		let t6: R<2> = R([vshlq_u32(t4[0], vnegq_s32(vdupq_n_s32((5u32 & 31) as i32))), vshlq_u32(t4[1], vnegq_s32(vdupq_n_s32((5u32 & 31) as i32)))]);
		let t7: R<2> = R([vandq_u32(t6[0], t1[0]), vandq_u32(t6[1], t1[1])]);
		let t8 = R([vdupq_n_u32(1u32); 2]);
		let t9: R<2> = R([vshlq_u32(t8[0], vreinterpretq_s32_u32(vandq_u32(t7[0], vdupq_n_u32(31)))), vshlq_u32(t8[1], vreinterpretq_s32_u32(vandq_u32(t7[1], vdupq_n_u32(31))))]);
		let t10 = b13_al4r3l_p(l, lid0, t3, arg3, t5, t9);
	}
}

/// `ukl_atomic_load`.
#[inline(always)]
unsafe fn b11_al4r2_p(l: &Launch, lid0: u32, k: R<2>, arg2: *const u8, x0i: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = vdupq_n_u32(maxv_on(&live, &x0i));
	let t1: R<2> = R([vbslq_u32(live[0], x0i[0], t0), vbslq_u32(live[1], x0i[1], t0)]);
	let t2 = arg2 as *const u32;
	let mut t3 = Z2;
	t3[0] = vld1q_lane_u32::<0>(t2.add(vgetq_lane_u32::<0>(t1[0]) as usize), t3[0]);
	t3[0] = vld1q_lane_u32::<1>(t2.add(vgetq_lane_u32::<1>(t1[0]) as usize), t3[0]);
	t3[0] = vld1q_lane_u32::<2>(t2.add(vgetq_lane_u32::<2>(t1[0]) as usize), t3[0]);
	t3[0] = vld1q_lane_u32::<3>(t2.add(vgetq_lane_u32::<3>(t1[0]) as usize), t3[0]);
	t3[1] = vld1q_lane_u32::<0>(t2.add(vgetq_lane_u32::<0>(t1[1]) as usize), t3[1]);
	t3[1] = vld1q_lane_u32::<1>(t2.add(vgetq_lane_u32::<1>(t1[1]) as usize), t3[1]);
	t3[1] = vld1q_lane_u32::<2>(t2.add(vgetq_lane_u32::<2>(t1[1]) as usize), t3[1]);
	t3[1] = vld1q_lane_u32::<3>(t2.add(vgetq_lane_u32::<3>(t1[1]) as usize), t3[1]);
	res = t3;
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b12_r0r1si_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = R([vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[1].as_ptr()))]);
	res = b14_r0r1ssl_p(l, lid0, live, arg0, arg1, x2, 0u32, t0);
	return res;
}


/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b12_r0r1sl_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = b14_r0r1ssl_p(l, lid0, live, arg0, arg1, x2, 0u32, x3);
	return res;
}

/// `ukl_atomic_or`.
#[inline(always)]
unsafe fn b13_al4r3l_p(l: &Launch, lid0: u32, k: R<2>, arg3: *const u8, x0i: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let (mut t0, mut t1, mut t2, mut t3) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	for r in 0..2 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); vst1q_u32(t1.as_mut_ptr().add(4 * r), x0i[r]); vst1q_u32(t2.as_mut_ptr().add(4 * r), x1[r]); }
	for j in 0..8 { if t0[j] != 0 { t3[j] = AtomicU32::from_ptr((arg3 as *mut u8).add(t1[j] as usize * 4) as *mut u32).fetch_or(t2[j], Relaxed); } }
	res = R([vld1q_u32(t3.as_ptr().add(0)), vld1q_u32(t3.as_ptr().add(4))]);
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b14_r0r1ssl_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let mut x7: u64 = 0;
	let mut x6 = Z2;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z4;
	x5 = b15_r0r1ss_p(l, lid0, live, arg0, arg1, x2, x3);
	let t0: R<2> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))), vshlq_u32(x4[1], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	x6 = b16_r0r1ssl_p(l, lid0, live, arg0, arg1, x2, 1u32.wrapping_add(x3), t0);
	x7 = ::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x5)).0;
	let t1 = R([vdupq_n_u32(1023u32); 2]);
	let t2: R<2> = R([vandq_u32(x4[0], t1[0]), vandq_u32(x4[1], t1[1])]);
	let t3 = R([vdupq_n_u32(x5); 2]);
	let t4: R<2> = R([vmulq_u32(t2[0], t3[0]), vmulq_u32(t2[1], t3[1])]);
	let t5 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x6)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t4)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(8u32))));
	let t6: u64 = x7;
	let t7 = R([vdupq_n_u32(t6 as u32); 2]);
	let t8 = R([vdupq_n_u32((t6 >> 32) as u32); 2]);
	x8 = R([vandq_u32(t5[0], t7[0]), vandq_u32(t5[1], t7[1]), vandq_u32(t5[2], t8[0]), vandq_u32(t5[3], t8[1])]);
	let t9: u64 = x7;
	let t10 = R([vdupq_n_u32(t9 as u32); 2]);
	let t11 = R([vdupq_n_u32((t9 >> 32) as u32); 2]);
	let t12: R<2> = R([veq64q_u32(x8[0], x8[2], t10[0], t11[0]), veq64q_u32(x8[1], x8[3], t10[1], t11[1])]);
	let mut t13 = Z4;
	let t14: R<2> = R([vandq_u32(live[0], t12[0]), vandq_u32(live[1], t12[1])]);
	let t15: R<2> = R([vbicq_u32(live[0], t12[0]), vbicq_u32(live[1], t12[1])]);
	if any(&t14) {
		let t16: R<4>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let t18 = words2(x4);
			let mut t19 = [0u32; 16];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = b19_r0r1sss_p(l, lid0, R([vdupq_n_u32(u32::MAX); 2]), arg0, arg1, x2, x3.wrapping_add(1u32), t18[j]);
				let t22: u64 = t21;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t16 = regs4(t19);
		} else {
			t16 = b19_r0r1ssl_p(l, lid0, t14, arg0, arg1, x2, x3.wrapping_add(1u32), x4);
		}
		t13 = R([vbslq_u32(t14[0], t16[0], t13[0]), vbslq_u32(t14[1], t16[1], t13[1]), vbslq_u32(t14[0], t16[2], t13[2]), vbslq_u32(t14[1], t16[3], t13[3])]);
	}
	{
		t13 = R([vbslq_u32(t15[0], x8[0], t13[0]), vbslq_u32(t15[1], x8[1], t13[1]), vbslq_u32(t15[0], x8[2], t13[2]), vbslq_u32(t15[1], x8[3], t13[3])]);
	}
	res = t13;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b15_r0r1ss_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x3) as u32) & 15u32;
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b16_r0r1ssl_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: R<2>) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 40u32);
	let t1 = R([vdupq_n_u32(t0); 2]);
	let t2: R<2> = R([vmulq_u32(x4[0], t1[0]), vmulq_u32(x4[1], t1[1])]);
	let t3 = b21_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 0u32);
	let t4 = R([vdupq_n_u32(t3); 2]);
	x5 = R([vaddq_u32(t2[0], t4[0]), vaddq_u32(t2[1], t4[1])]);
	if ((x3) == (0u32)) {
		res = x5;
		return res;
	}
	let t5 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 4u32);
	let t6: R<2> = R([vshlq_u32(x4[0], vdupq_n_s32((10u32 & 31) as i32)), vshlq_u32(x4[1], vdupq_n_s32((10u32 & 31) as i32))]);
	let t7 = R([vdupq_n_u32(t5); 2]);
	let t8: R<2> = R([vsubq_u32(t7[0], t6[0]), vsubq_u32(t7[1], t6[1])]);
	x6 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t8)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1024u32))));
	let t9 = b21_r0r1ss_p(l, lid0, live, arg0, arg1, x2, x3);
	let t10 = R([vdupq_n_u32(t9); 2]);
	let t11: R<2> = R([vmulq_u32(x6[0], t10[0]), vmulq_u32(x6[1], t10[1])]);
	res = R([vaddq_u32(x5[0], t11[0]), vaddq_u32(x5[1], t11[1])]);
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b19_r0r1sss_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: u32) -> u64 {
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
	let t0 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x7.wrapping_mul(4u32)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32)).0;
	x8 = t0 as u32;
	let t1 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x7.wrapping_mul(4u32).wrapping_add(4u32)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32)).0;
	x9 = t1 as u32;
	let t2 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 4u32);
	x10 = t2.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	x11 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x10.wrapping_sub(x7.wrapping_mul(4u32)))).0;
	x12 = x4.wrapping_shr(8u32 as u32) & 3u32;
	let t3: u32;
	if ((x12) == (0u32)) {
		t3 = 0u32;
	} else {
		let t4 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x8.wrapping_add(2u32.wrapping_mul(x12.wrapping_sub(1u32)))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x9)).0;
		let t5 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(t4), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(2u32)).0;
		t3 = t5 as u32;
	}
	x13 = t3;
	let t6 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x8.wrapping_add(2u32.wrapping_mul(x12))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x9)).0;
	let t7 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(t6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(2u32)).0;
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
		let t8 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x15.wrapping_add(x20)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x9)).0;
		x21 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(t8), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(8u32)).0;
		x22 = (x21 | x17).wrapping_sub(x18 & (!x17));
		x23 = x17 & (((!x21) & x18) | ((!(x21 ^ x18)) & (!x22)));
		x24 = x14.wrapping_sub(x20);
		let t9: u64;
		if ((x24) >= (8u32)) {
			t9 = x23;
		} else {
			t9 = x23 & 1u64.wrapping_shl((8u32.wrapping_mul(x24) as u64) as u32).wrapping_sub(1u64);
		}
		let t10 = ::rerail_ukl_lanes::lib_ukl::ukl_popcount64(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(t9)).0;
		x19 = x19.wrapping_add(t10);
		x20 = x20.wrapping_add(8u32);
	}
	x13 = x19;
	let t11 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 16u32);
	x25 = t11.wrapping_shr((4u32.wrapping_mul(x3).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t12 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x8.wrapping_add(2u32.wrapping_mul(x11.wrapping_sub(1u32)))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x9)).0;
	let t13 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(t12), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(2u32)).0;
	x26 = t13 as u32;
	x27 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x15.wrapping_add(x26).wrapping_add(x13.wrapping_mul(x25))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x9)).0;
	let t14 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x27), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(8u32)).0;
	let t15 = ::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x25)).0;
	res = t14 & t15;
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b19_r0r1ssl_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: u64 = 0;
	let mut x25: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x19, mut x20, mut x24, mut x26, mut x27] = [Z2; 14];
	let [mut x18, mut x21, mut x22, mut x23] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	x5 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 44u32.wrapping_add(4u32.wrapping_mul(x3)));
	x6 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 60u32.wrapping_add(4u32.wrapping_mul(x3)));
	x7 = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))), vshlq_u32(x4[1], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t0 = R([vdupq_n_u32(4u32); 2]);
	let t1: R<2> = R([vmulq_u32(x7[0], t0[0]), vmulq_u32(x7[1], t0[1])]);
	let t2 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x6), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t1)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x8 = R([t2[0], t2[1]]);
	let t3: R<2> = R([vmulq_u32(x7[0], t0[0]), vmulq_u32(x7[1], t0[1])]);
	let t4: R<2> = R([vaddq_u32(t3[0], t0[0]), vaddq_u32(t3[1], t0[1])]);
	let t5 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x6), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t4)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x9 = R([t5[0], t5[1]]);
	let t6 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 4u32);
	x10 = t6.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	let t7: R<2> = R([vmulq_u32(x7[0], t0[0]), vmulq_u32(x7[1], t0[1])]);
	let t8 = R([vdupq_n_u32(x10); 2]);
	let t9: R<2> = R([vsubq_u32(t8[0], t7[0]), vsubq_u32(t8[1], t7[1])]);
	x11 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t9)))));
	let t10: R<2> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32))), vshlq_u32(x4[1], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t11 = R([vdupq_n_u32(3u32); 2]);
	x12 = R([vandq_u32(t10[0], t11[0]), vandq_u32(t10[1], t11[1])]);
	let t12 = Z2;
	let t13: R<2> = R([vceqq_u32(x12[0], t12[0]), vceqq_u32(x12[1], t12[1])]);
	let mut t14 = Z2;
	let t15: R<2> = R([vandq_u32(live[0], t13[0]), vandq_u32(live[1], t13[1])]);
	let t16: R<2> = R([vbicq_u32(live[0], t13[0]), vbicq_u32(live[1], t13[1])]);
	{
		t14 = R([vbslq_u32(t15[0], t12[0], t14[0]), vbslq_u32(t15[1], t12[1], t14[1])]);
	}
	if any(&t16) {
		let t17 = R([vdupq_n_u32(1u32); 2]);
		let t18: R<2> = R([vsubq_u32(x12[0], t17[0]), vsubq_u32(x12[1], t17[1])]);
		let t19 = R([vdupq_n_u32(2u32); 2]);
		let t20: R<2> = R([vmulq_u32(t19[0], t18[0]), vmulq_u32(t19[1], t18[1])]);
		let t21: R<2> = R([vaddq_u32(x8[0], t20[0]), vaddq_u32(x8[1], t20[1])]);
		let t22 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(t16)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t21)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x9)))));
		let t23 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(t16)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x5), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t22)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(2u32))));
		let t24: R<2> = R([t23[0], t23[1]]);
		t14 = R([vbslq_u32(t16[0], t24[0], t14[0]), vbslq_u32(t16[1], t24[1], t14[1])]);
	}
	x13 = t14;
	let t25 = R([vdupq_n_u32(2u32); 2]);
	let t26: R<2> = R([vmulq_u32(t25[0], x12[0]), vmulq_u32(t25[1], x12[1])]);
	let t27: R<2> = R([vaddq_u32(x8[0], t26[0]), vaddq_u32(x8[1], t26[1])]);
	let t28 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t27)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x9)))));
	let t29 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x5), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t28)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(2u32))));
	x14 = R([t29[0], t29[1]]);
	let t30: R<2> = R([vmulq_u32(t25[0], x11[0]), vmulq_u32(t25[1], x11[1])]);
	x15 = R([vaddq_u32(x8[0], t30[0]), vaddq_u32(x8[1], t30[1])]);
	let t31 = R([vdupq_n_u32(255u32); 2]);
	x16 = R([vandq_u32(x4[0], t31[0]), vandq_u32(x4[1], t31[1])]);
	x17 = 9259542123273814144u64;
	let t32 = R([vdupq_n_u32(16843009u32); 2]);
	let t33: R<2> = R([vmulhiq_u32(x16[0], t32[0]), vmulhiq_u32(x16[1], t32[1])]);
	x18 = R([vmulq_u32(x16[0], t32[0]), vmulq_u32(x16[1], t32[1]), vmlaq_u32(t33[0], x16[0], t32[0]), vmlaq_u32(t33[1], x16[1], t32[1])]);
	x19 = x13;
	x20 = x13;
	let mut t34 = live;
	loop {
		// Lanes part: each its own rounds.
		let t35: R<2> = R([vcltq_u32(x20[0], x14[0]), vcltq_u32(x20[1], x14[1])]);
		t34 = R([vandq_u32(t34[0], t35[0]), vandq_u32(t34[1], t35[1])]);
		if !any(&t34) { break; }
		let t36: R<2> = R([vaddq_u32(x15[0], x20[0]), vaddq_u32(x15[1], x20[1])]);
		let t37 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(t34)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t36)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x9)))));
		x21 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(t34)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x5), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t37)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(8u32))));
		let t38: u64 = x17;
		let t39 = R([vdupq_n_u32(t38 as u32); 2]);
		let t40 = R([vdupq_n_u32((t38 >> 32) as u32); 2]);
		let t41: R<4> = R([vorrq_u32(x21[0], t39[0]), vorrq_u32(x21[1], t39[1]), vorrq_u32(x21[2], t40[0]), vorrq_u32(x21[3], t40[1])]);
		let t42: u64 = !x17;
		let t43 = R([vdupq_n_u32(t42 as u32); 2]);
		let t44 = R([vdupq_n_u32((t42 >> 32) as u32); 2]);
		let t45: R<4> = R([vandq_u32(x18[0], t43[0]), vandq_u32(x18[1], t43[1]), vandq_u32(x18[2], t44[0]), vandq_u32(x18[3], t44[1])]);
		let t46: R<2> = R([vcltq_u32(t41[0], t45[0]), vcltq_u32(t41[1], t45[1])]);
		x22 = R([vsubq_u32(t41[0], t45[0]), vsubq_u32(t41[1], t45[1]), vsbcq_u32(t41[2], t45[2], t46[0]), vsbcq_u32(t41[3], t45[3], t46[1])]);
		let t47: R<4> = R(core::array::from_fn(|r| vmvnq_u32(x21[r])));
		let t48: R<4> = R([vandq_u32(t47[0], x18[0]), vandq_u32(t47[1], x18[1]), vandq_u32(t47[2], x18[2]), vandq_u32(t47[3], x18[3])]);
		let t49: R<4> = R([veorq_u32(x21[0], x18[0]), veorq_u32(x21[1], x18[1]), veorq_u32(x21[2], x18[2]), veorq_u32(x21[3], x18[3])]);
		let t50: R<4> = R(core::array::from_fn(|r| vmvnq_u32(t49[r])));
		let t51: R<4> = R(core::array::from_fn(|r| vmvnq_u32(x22[r])));
		let t52: R<4> = R([vandq_u32(t50[0], t51[0]), vandq_u32(t50[1], t51[1]), vandq_u32(t50[2], t51[2]), vandq_u32(t50[3], t51[3])]);
		let t53: R<4> = R([vorrq_u32(t48[0], t52[0]), vorrq_u32(t48[1], t52[1]), vorrq_u32(t48[2], t52[2]), vorrq_u32(t48[3], t52[3])]);
		let t54: u64 = x17;
		let t55 = R([vdupq_n_u32(t54 as u32); 2]);
		let t56 = R([vdupq_n_u32((t54 >> 32) as u32); 2]);
		x23 = R([vandq_u32(t55[0], t53[0]), vandq_u32(t55[1], t53[1]), vandq_u32(t56[0], t53[2]), vandq_u32(t56[1], t53[3])]);
		x24 = R([vsubq_u32(x14[0], x20[0]), vsubq_u32(x14[1], x20[1])]);
		let t57 = R([vdupq_n_u32(8u32); 2]);
		let t58: R<2> = R([vcgeq_u32(x24[0], t57[0]), vcgeq_u32(x24[1], t57[1])]);
		let mut t59 = Z4;
		let t60: R<2> = R([vandq_u32(t34[0], t58[0]), vandq_u32(t34[1], t58[1])]);
		let t61: R<2> = R([vbicq_u32(t34[0], t58[0]), vbicq_u32(t34[1], t58[1])]);
		{
			t59 = R([vbslq_u32(t60[0], x23[0], t59[0]), vbslq_u32(t60[1], x23[1], t59[1]), vbslq_u32(t60[0], x23[2], t59[2]), vbslq_u32(t60[1], x23[3], t59[3])]);
		}
		{
			let t62: R<2> = R([vmulq_u32(t57[0], x24[0]), vmulq_u32(t57[1], x24[1])]);
			let t63 = R([vdupq_n_u32(1u32); 2]);
			let t64: R<2> = R([t62[0], t62[1]]);
			let t65: R<2> = R([vandq_u32(t64[0], vdupq_n_u32(63)), vandq_u32(t64[1], vdupq_n_u32(63))]);
			let t66: R<4> = R([vshlq_u32(t63[0], vreinterpretq_s32_u32(t65[0])), vshlq_u32(t63[1], vreinterpretq_s32_u32(t65[1])), vshlq_u32(t63[0], vsubq_s32(vreinterpretq_s32_u32(t65[0]), vdupq_n_s32(32))), vshlq_u32(t63[1], vsubq_s32(vreinterpretq_s32_u32(t65[1]), vdupq_n_s32(32)))]);
			let t67: R<2> = R([vcltq_u32(t66[0], t63[0]), vcltq_u32(t66[1], t63[1])]);
			let t68: R<4> = R([vsubq_u32(t66[0], t63[0]), vsubq_u32(t66[1], t63[1]), vsbcq_u32(t66[2], vdupq_n_u32(0), t67[0]), vsbcq_u32(t66[3], vdupq_n_u32(0), t67[1])]);
			let t69: R<4> = R([vandq_u32(x23[0], t68[0]), vandq_u32(x23[1], t68[1]), vandq_u32(x23[2], t68[2]), vandq_u32(x23[3], t68[3])]);
			t59 = R([vbslq_u32(t61[0], t69[0], t59[0]), vbslq_u32(t61[1], t69[1], t59[1]), vbslq_u32(t61[0], t69[2], t59[2]), vbslq_u32(t61[1], t69[3], t59[3])]);
		}
		let t70 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_popcount64(::rerail_ukl_lanes::of_mask::<8>(words2(t34)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t59)))));
		let t71: R<2> = R([vaddq_u32(x19[0], t70[0]), vaddq_u32(x19[1], t70[1])]);
		x19 = R([vbslq_u32(t34[0], t71[0], x19[0]), vbslq_u32(t34[1], t71[1], x19[1])]);
		let t72: R<2> = R([vandq_u32(t34[0], live[0]), vandq_u32(t34[1], live[1])]);
		x20 = R([vaddq_u32(x20[0], t57[0]), vaddq_u32(x20[1], t57[1])]);
	}
	x13 = x19;
	let t73 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 16u32);
	x25 = t73.wrapping_shr((4u32.wrapping_mul(x3).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t74 = R([vdupq_n_u32(1u32); 2]);
	let t75: R<2> = R([vsubq_u32(x11[0], t74[0]), vsubq_u32(x11[1], t74[1])]);
	let t76: R<2> = R([vmulq_u32(t25[0], t75[0]), vmulq_u32(t25[1], t75[1])]);
	let t77: R<2> = R([vaddq_u32(x8[0], t76[0]), vaddq_u32(x8[1], t76[1])]);
	let t78 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t77)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x9)))));
	let t79 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x5), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t78)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(2u32))));
	x26 = R([t79[0], t79[1]]);
	let t80: R<2> = R([vaddq_u32(x15[0], x26[0]), vaddq_u32(x15[1], x26[1])]);
	let t81 = R([vdupq_n_u32(x25); 2]);
	let t82: R<2> = R([vmulq_u32(x13[0], t81[0]), vmulq_u32(x13[1], t81[1])]);
	let t83: R<2> = R([vaddq_u32(t80[0], t82[0]), vaddq_u32(t80[1], t82[1])]);
	x27 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t83)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x9)))));
	let t84 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x5), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x27)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(8u32))));
	let t85 = ::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x25)).0;
	let t86: u64 = t85;
	let t87 = R([vdupq_n_u32(t86 as u32); 2]);
	let t88 = R([vdupq_n_u32((t86 >> 32) as u32); 2]);
	res = R([vandq_u32(t84[0], t87[0]), vandq_u32(t84[1], t87[1]), vandq_u32(t84[2], t88[0]), vandq_u32(t84[3], t88[1])]);
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b20_r0r1ss_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (arg1.wrapping_add((x3.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b21_r0r1ss_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 20u32.wrapping_add(4u32.wrapping_mul(x3)));
	return res;
}

/// The group `l.group`'s threads, 8 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn parent_back_w8(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let arg3: *const u8 = (*argv.add(3) as *const *const u8).read_unaligned();
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let x5: *const u8 = *argv.add(5);
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t681: bool = !arg6.is_null();
	if t681 {
		let mut t682: bool = l.group[0] >= (arg6.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t682 {
			t682 = l.group[1] >= (arg6.wrapping_add((x7.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t683: bool = t682;
		if !t683 {
			t683 = l.group[2] >= (arg6.wrapping_add((x7.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t681 = t683;
	}
	if t681 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 8 <= n {
		let mut live = R([vdupq_n_u32(u32::MAX); 2]);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2r3r4sgu3_f(l, lid0, arg0, arg1, arg2, arg3, arg4, x5, lid0);
		}
		lid0 += 8;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t684: R<2> = R([vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[0].as_ptr())), vdupq_n_u32(n)), vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[1].as_ptr())), vdupq_n_u32(n))]);
		let mut live = t684;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2r3r4sgu3_p(l, lid0, live, arg0, arg1, arg2, arg3, arg4, x5, lid0);
		}
	}
}
