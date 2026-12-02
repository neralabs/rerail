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
	let mut x9: bool = false;
	let mut live = k;
	x8 = x7 & 31u32;
	x9 = b1_r3sso4_p(l, lid0, live, arg3, a0.wrapping_add(1023u32).checked_div(1024u32).unwrap_or(0).wrapping_add(1u32), 0u32, arg4.wrapping_add(32u64.wrapping_mul(4u64) as usize));
	if !(x9) {
		let t0 = b2_o4s_p(l, lid0, live, arg4.wrapping_add(96u64.wrapping_mul(4u64) as usize), 1u32);
	}
	let t1: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
	let t2: R<2> = R([vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[1].as_ptr()))]);
	let t3: R<2> = R([vsubq_u32(t1[0], t2[0]), vsubq_u32(t1[1], t2[1])]);
	b3_r0r1r2r3sslig_p(l, lid0, live, arg0, arg1, arg2, arg3, a0, x9, t3, x8);
}

/// `parent_back_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2r3r4sgu3_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, arg4: *const u8, x5: *const u8, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x5 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: bool = false;
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	x8 = x7 & 31u32;
	x9 = b1_r3sso4_f(l, lid0, arg3, a0.wrapping_add(1023u32).checked_div(1024u32).unwrap_or(0).wrapping_add(1u32), 0u32, arg4.wrapping_add(32u64.wrapping_mul(4u64) as usize));
	if !(x9) {
		let t0 = b2_o4s_f(l, lid0, arg4.wrapping_add(96u64.wrapping_mul(4u64) as usize), 1u32);
	}
	let t1: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
	let t2: R<2> = R([vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x7), vld1q_u32(LANE[1].as_ptr()))]);
	let t3: R<2> = R([vsubq_u32(t1[0], t2[0]), vsubq_u32(t1[1], t2[1])]);
	b3_r0r1r2r3sslig_f(l, lid0, arg0, arg1, arg2, arg3, a0, x9, t3, x8);
}

/// `ukl_sg_fill`.
#[inline(always)]
unsafe fn b1_r3sso4_p(l: &Launch, lid0: u32, k: R<2>, arg3: *const u8, x1: u32, x2: u32, arg4_x3: *const u8) -> bool {
	let mut x4: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = x1.wrapping_add(256u32).wrapping_sub(1u32).checked_div(256u32).unwrap_or(0);
	let mut t0 = live;
	let mut t1 = Z2;
	loop {
		// Lanes part: each its own rounds.
		let t2 = R([vdupq_n_u32(if true { u32::MAX } else { 0 }); 2]);
		t0 = R([vandq_u32(vbicq_u32(t0[0], t1[0]), t2[0]), vandq_u32(vbicq_u32(t0[1], t1[1]), t2[1])]);
		if !any(&t0) { break; }
		let t3 = b4_o4_p(l, lid0, t0, arg4_x3.wrapping_add(0u64.wrapping_mul(4u64) as usize));
		let t4: R<2>;
		if ((t3) < (x4)) {
			t4 = b2_o4s_p(l, lid0, t0, arg4_x3.wrapping_add(0u64.wrapping_mul(4u64) as usize), 1u32);
		} else {
			t4 = R([vdupq_n_u32(x4); 2]);
		}
		x5 = t4;
		let t5 = R([vdupq_n_u32(x4); 2]);
		let t6: R<2> = R([vcgeq_u32(x5[0], t5[0]), vcgeq_u32(x5[1], t5[1])]);
		let t7: R<2> = R([vandq_u32(t0[0], t6[0]), vandq_u32(t0[1], t6[1])]);
		if any(&t7) {
			t1 = R([vorrq_u32(t1[0], t7[0]), vorrq_u32(t1[1], t7[1])]);
		}
		let t8: R<2> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0]), vbicq_u32(vandq_u32(t0[1], live[1]), t1[1])]);
		if any(&t8) {
			let t9 = R([vdupq_n_u32(256u32); 2]);
			let t10: R<2> = R([vmulq_u32(x5[0], t9[0]), vmulq_u32(x5[1], t9[1])]);
			let t11: R<2> = R([vaddq_u32(t10[0], t9[0]), vaddq_u32(t10[1], t9[1])]);
			let t12 = R([vdupq_n_u32(x1); 2]);
			let t13: R<2> = R([vcltq_u32(t11[0], t12[0]), vcltq_u32(t11[1], t12[1])]);
			let mut t14 = Z2;
			let t15: R<2> = R([vandq_u32(t8[0], t13[0]), vandq_u32(t8[1], t13[1])]);
			let t16: R<2> = R([vbicq_u32(t8[0], t13[0]), vbicq_u32(t8[1], t13[1])]);
			{
				let t17: R<2> = R([vmulq_u32(x5[0], t9[0]), vmulq_u32(x5[1], t9[1])]);
				let t18: R<2> = R([vaddq_u32(t17[0], t9[0]), vaddq_u32(t17[1], t9[1])]);
				t14 = R([vbslq_u32(t15[0], t18[0], t14[0]), vbslq_u32(t15[1], t18[1], t14[1])]);
			}
			{
				let t19 = R([vdupq_n_u32(x1); 2]);
				t14 = R([vbslq_u32(t16[0], t19[0], t14[0]), vbslq_u32(t16[1], t19[1], t14[1])]);
			}
			x6 = t14;
			x7 = R([vmulq_u32(x5[0], t9[0]), vmulq_u32(x5[1], t9[1])]);
			let mut t20 = t8;
			loop {
				// Lanes part: each its own rounds.
				let t21: R<2> = R([vcltq_u32(x7[0], x6[0]), vcltq_u32(x7[1], x6[1])]);
				t20 = R([vandq_u32(t20[0], t21[0]), vandq_u32(t20[1], t21[1])]);
				if !any(&t20) { break; }
				let t22 = R([vdupq_n_u32(x2); 2]);
				let mut t23w = 0u32;
				let t23 = core::hint::black_box(&raw mut t23w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t20[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<0>(x7[0]) as usize), t23).write(vgetq_lane_u32::<0>(t22[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t20[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<1>(x7[0]) as usize), t23).write(vgetq_lane_u32::<1>(t22[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t20[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<2>(x7[0]) as usize), t23).write(vgetq_lane_u32::<2>(t22[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t20[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<3>(x7[0]) as usize), t23).write(vgetq_lane_u32::<3>(t22[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t20[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<0>(x7[1]) as usize), t23).write(vgetq_lane_u32::<0>(t22[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t20[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<1>(x7[1]) as usize), t23).write(vgetq_lane_u32::<1>(t22[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t20[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<2>(x7[1]) as usize), t23).write(vgetq_lane_u32::<2>(t22[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t20[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<3>(x7[1]) as usize), t23).write(vgetq_lane_u32::<3>(t22[1]));
				let t24: R<2> = R([vandq_u32(t20[0], live[0]), vandq_u32(t20[1], live[1])]);
				let t25 = x7;
				x7 = R([vsubq_u32(x7[0], t24[0]), vsubq_u32(x7[1], t24[1])]);
			}
			b5__p(l, lid0, t8);
			let t26 = b2_o4s_p(l, lid0, t8, arg4_x3.wrapping_add(32u64.wrapping_mul(4u64) as usize), 1u32);
		}
		let t27: R<2> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0]), vbicq_u32(vandq_u32(t0[1], live[1]), t1[1])]);
	}
	x8 = 0u32;
	't28: loop {
		if !(x8 < 65536u32) { break; }
		let t29 = b4_o4_p(l, lid0, live, arg4_x3.wrapping_add(32u64.wrapping_mul(4u64) as usize));
		if ((t29) >= (x4)) {
			res = 1i32 != 0;
			return res;
		}
		let t30 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `ukl_sg_fill`.
#[inline(always)]
unsafe fn b1_r3sso4_f(l: &Launch, lid0: u32, arg3: *const u8, x1: u32, x2: u32, arg4_x3: *const u8) -> bool {
	let mut x4: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res: bool = false;
	x4 = x1.wrapping_add(256u32).wrapping_sub(1u32).checked_div(256u32).unwrap_or(0);
	let mut t0 = live;
	let mut t1 = Z2;
	loop {
		// Lanes part: each its own rounds.
		let t2 = R([vdupq_n_u32(if true { u32::MAX } else { 0 }); 2]);
		t0 = R([vandq_u32(vbicq_u32(t0[0], t1[0]), t2[0]), vandq_u32(vbicq_u32(t0[1], t1[1]), t2[1])]);
		if !any(&t0) { break; }
		let t3 = b4_o4_p(l, lid0, t0, arg4_x3.wrapping_add(0u64.wrapping_mul(4u64) as usize));
		let t4: R<2>;
		if ((t3) < (x4)) {
			t4 = b2_o4s_p(l, lid0, t0, arg4_x3.wrapping_add(0u64.wrapping_mul(4u64) as usize), 1u32);
		} else {
			t4 = R([vdupq_n_u32(x4); 2]);
		}
		x5 = t4;
		let t5 = R([vdupq_n_u32(x4); 2]);
		let t6: R<2> = R([vcgeq_u32(x5[0], t5[0]), vcgeq_u32(x5[1], t5[1])]);
		let t7: R<2> = R([vandq_u32(t0[0], t6[0]), vandq_u32(t0[1], t6[1])]);
		if any(&t7) {
			t1 = R([vorrq_u32(t1[0], t7[0]), vorrq_u32(t1[1], t7[1])]);
		}
		let t8: R<2> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0]), vbicq_u32(vandq_u32(t0[1], live[1]), t1[1])]);
		if any(&t8) {
			let t9 = R([vdupq_n_u32(256u32); 2]);
			let t10: R<2> = R([vmulq_u32(x5[0], t9[0]), vmulq_u32(x5[1], t9[1])]);
			let t11: R<2> = R([vaddq_u32(t10[0], t9[0]), vaddq_u32(t10[1], t9[1])]);
			let t12 = R([vdupq_n_u32(x1); 2]);
			let t13: R<2> = R([vcltq_u32(t11[0], t12[0]), vcltq_u32(t11[1], t12[1])]);
			let mut t14 = Z2;
			let t15: R<2> = R([vandq_u32(t8[0], t13[0]), vandq_u32(t8[1], t13[1])]);
			let t16: R<2> = R([vbicq_u32(t8[0], t13[0]), vbicq_u32(t8[1], t13[1])]);
			{
				let t17: R<2> = R([vmulq_u32(x5[0], t9[0]), vmulq_u32(x5[1], t9[1])]);
				let t18: R<2> = R([vaddq_u32(t17[0], t9[0]), vaddq_u32(t17[1], t9[1])]);
				t14 = R([vbslq_u32(t15[0], t18[0], t14[0]), vbslq_u32(t15[1], t18[1], t14[1])]);
			}
			{
				let t19 = R([vdupq_n_u32(x1); 2]);
				t14 = R([vbslq_u32(t16[0], t19[0], t14[0]), vbslq_u32(t16[1], t19[1], t14[1])]);
			}
			x6 = t14;
			x7 = R([vmulq_u32(x5[0], t9[0]), vmulq_u32(x5[1], t9[1])]);
			let mut t20 = t8;
			loop {
				// Lanes part: each its own rounds.
				let t21: R<2> = R([vcltq_u32(x7[0], x6[0]), vcltq_u32(x7[1], x6[1])]);
				t20 = R([vandq_u32(t20[0], t21[0]), vandq_u32(t20[1], t21[1])]);
				if !any(&t20) { break; }
				let t22 = R([vdupq_n_u32(x2); 2]);
				let mut t23w = 0u32;
				let t23 = core::hint::black_box(&raw mut t23w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t20[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<0>(x7[0]) as usize), t23).write(vgetq_lane_u32::<0>(t22[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t20[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<1>(x7[0]) as usize), t23).write(vgetq_lane_u32::<1>(t22[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t20[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<2>(x7[0]) as usize), t23).write(vgetq_lane_u32::<2>(t22[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t20[0]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<3>(x7[0]) as usize), t23).write(vgetq_lane_u32::<3>(t22[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t20[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<0>(x7[1]) as usize), t23).write(vgetq_lane_u32::<0>(t22[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t20[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<1>(x7[1]) as usize), t23).write(vgetq_lane_u32::<1>(t22[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t20[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<2>(x7[1]) as usize), t23).write(vgetq_lane_u32::<2>(t22[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t20[1]) != 0, (arg3 as *mut u32).add(vgetq_lane_u32::<3>(x7[1]) as usize), t23).write(vgetq_lane_u32::<3>(t22[1]));
				let t24: R<2> = R([vandq_u32(t20[0], live[0]), vandq_u32(t20[1], live[1])]);
				let t25 = x7;
				x7 = R([vsubq_u32(x7[0], t24[0]), vsubq_u32(x7[1], t24[1])]);
			}
			b5__p(l, lid0, t8);
			let t26 = b2_o4s_p(l, lid0, t8, arg4_x3.wrapping_add(32u64.wrapping_mul(4u64) as usize), 1u32);
		}
		let t27: R<2> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0]), vbicq_u32(vandq_u32(t0[1], live[1]), t1[1])]);
	}
	x8 = 0u32;
	't28: loop {
		if !(x8 < 65536u32) { break; }
		let t29 = b4_o4_f(l, lid0, arg4_x3.wrapping_add(32u64.wrapping_mul(4u64) as usize));
		if ((t29) >= (x4)) {
			res = 1i32 != 0;
			return res;
		}
		let t30 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `ukl_atomic_add`.
#[inline(always)]
unsafe fn b2_o4s_p(l: &Launch, lid0: u32, k: R<2>, arg4_x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..2 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); }
	let mut t1 = [0u32; 8];
	let mut t2 = 0u32;
	for j in 0..8 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: R<2> = R([vld1q_u32(t1.as_ptr().add(0)), vld1q_u32(t1.as_ptr().add(4))]);
	let t4 = AtomicU32::from_ptr(arg4_x0 as *mut u32).fetch_add(x1.wrapping_mul(t2), Relaxed);
	res = R([vmlaq_u32(vdupq_n_u32(t4), t3[0], vdupq_n_u32(x1)), vmlaq_u32(vdupq_n_u32(t4), t3[1], vdupq_n_u32(x1))]);
	return res;
}

/// `ukl_atomic_add`.
#[inline(always)]
unsafe fn b2_o4s_f(l: &Launch, lid0: u32, arg4_x0: *const u8, x1: u32) -> R<2> {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res = Z2;
	let t0: R<2> = R([vld1q_u32(LANE[0].as_ptr()), vld1q_u32(LANE[1].as_ptr())]);
	let t1 = AtomicU32::from_ptr(arg4_x0 as *mut u32).fetch_add(x1.wrapping_mul(8u32), Relaxed);
	res = R([vmlaq_u32(vdupq_n_u32(t1), t0[0], vdupq_n_u32(x1)), vmlaq_u32(vdupq_n_u32(t1), t0[1], vdupq_n_u32(x1))]);
	return res;
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3sslig_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: bool, x6: R<2>, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x11: u32 = 0;
	let [mut x9, mut x12, mut x13] = [Z2; 3];
	let [mut x10, mut x14] = [Z4; 2];
	let mut live = k;
	if !(x5) {
		let t0: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t1 = R([vdupq_n_u32(x4); 2]);
		let t2: R<2> = R([vcltq_u32(t0[0], t1[0]), vcltq_u32(t0[1], t1[1])]);
		let t3: R<2> = R([vandq_u32(live[0], t2[0]), vandq_u32(live[1], t2[1])]);
		if any(&t3) {
			let t4 = b7_r0r1sg_p(l, lid0, t3, arg0, arg1, arg0);
			b6_ag4r2l_p(l, lid0, t3, arg2, t4);
		}
		return;
	}
	x9 = R([vdupq_n_u32(4294967295u32); 2]);
	let t5: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
	let t6 = R([vdupq_n_u32(x4); 2]);
	let t7: R<2> = R([vcltq_u32(t5[0], t6[0]), vcltq_u32(t5[1], t6[1])]);
	let t8: R<2> = R([vandq_u32(live[0], t7[0]), vandq_u32(live[1], t7[1])]);
	if any(&t8) {
		x10 = b8_r0r1sg_p(l, lid0, t8, arg0, arg1, arg0);
		let t9: u64 = 1u64.wrapping_shl(32u64 as u32);
		let t10 = R([vdupq_n_u32(t9 as u32); 2]);
		let t11 = R([vdupq_n_u32((t9 >> 32) as u32); 2]);
		let t12: R<4> = R([vandq_u32(x10[0], t10[0]), vandq_u32(x10[1], t10[1]), vandq_u32(x10[2], t11[0]), vandq_u32(x10[3], t11[1])]);
		let t13 = Z2;
		let t14: R<2> = R([veq64q_u32(t12[0], t12[2], t13[0], vdupq_n_u32(0)), veq64q_u32(t12[1], t12[3], t13[1], vdupq_n_u32(0))]);
		let t15: R<2> = R([vmvnq_u32(t14[0]), vmvnq_u32(t14[1])]);
		let mut t16 = Z2;
		let t17: R<2> = R([vandq_u32(t8[0], t15[0]), vandq_u32(t8[1], t15[1])]);
		let t18: R<2> = R([vbicq_u32(t8[0], t15[0]), vbicq_u32(t8[1], t15[1])]);
		{
			let t19: R<2> = R([x10[0], x10[1]]);
			let t20 = R([vdupq_n_u32(2147483648u32); 2]);
			let t21: R<2> = R([vorrq_u32(t20[0], t19[0]), vorrq_u32(t20[1], t19[1])]);
			t16 = R([vbslq_u32(t17[0], t21[0], t16[0]), vbslq_u32(t17[1], t21[1], t16[1])]);
		}
		{
			let t22: R<2> = R([x10[0], x10[1]]);
			t16 = R([vbslq_u32(t18[0], t22[0], t16[0]), vbslq_u32(t18[1], t22[1], t16[1])]);
		}
		x9 = R([vbslq_u32(t8[0], t16[0], x9[0]), vbslq_u32(t8[1], t16[1], x9[1])]);
		b6_ag4r2l_p(l, lid0, t8, arg2, x9);
	}
	b9_r3gi_p(l, lid0, live, arg3, x7);
	let t23 = R([vdupq_n_u32(x4); 2]);
	let t24: R<2> = R([vcgeq_u32(t5[0], t23[0]), vcgeq_u32(t5[1], t23[1])]);
	let t25: R<2> = R([vandq_u32(live[0], t24[0]), vandq_u32(live[1], t24[1])]);
	{
		live = R([vbicq_u32(live[0], t25[0]), vbicq_u32(live[1], t25[1])]);
	}
	if any(&live) {
		x11 = 0u32;
		let mut t26 = live;
		loop {
			// Lanes part: each its own rounds.
			let t27 = R([vdupq_n_u32(2147483648u32); 2]);
			let t28: R<2> = R([vandq_u32(x9[0], t27[0]), vandq_u32(x9[1], t27[1])]);
			let t29 = Z2;
			let t30: R<2> = R([vcneq_u32(t28[0], t29[0]), vcneq_u32(t28[1], t29[1])]);
			let t31 = R([vdupq_n_u32(4294967294u32); 2]);
			let t32: R<2> = R([vcltq_u32(x9[0], t31[0]), vcltq_u32(x9[1], t31[1])]);
			let t33: R<2> = R([vandq_u32(t30[0], t32[0]), vandq_u32(t30[1], t32[1])]);
			let t34: R<2> = R([vandq_u32(vdupq_n_u32(if x11 < 7u32 { u32::MAX } else { 0 }), t33[0]), vandq_u32(vdupq_n_u32(if x11 < 7u32 { u32::MAX } else { 0 }), t33[1])]);
			t26 = R([vandq_u32(t26[0], t34[0]), vandq_u32(t26[1], t34[1])]);
			if !any(&t26) { break; }
			let t35 = R([vdupq_n_u32(2147483647u32); 2]);
			x12 = R([vandq_u32(x9[0], t35[0]), vandq_u32(x9[1], t35[1])]);
			x13 = t31;
			let t36 = b10_r3ll_p(l, lid0, t26, arg3, x12, x6);
			let t37: R<2> = R([vandq_u32(t26[0], t36[0]), vandq_u32(t26[1], t36[1])]);
			if any(&t37) {
				let t38 = b11_al4r2_p(l, lid0, t37, arg2, x12);
				x13 = R([vbslq_u32(t37[0], t38[0], x13[0]), vbslq_u32(t37[1], t38[1], x13[1])]);
			}
			let t39: R<2> = R([vceqq_u32(x13[0], t31[0]), vceqq_u32(x13[1], t31[1])]);
			let t40: R<2> = R([vandq_u32(t26[0], t39[0]), vandq_u32(t26[1], t39[1])]);
			if any(&t40) {
				x14 = b8_r0r1sl_p(l, lid0, t40, arg0, arg1, arg0, x12);
				let t41: u64 = 1u64.wrapping_shl(32u64 as u32);
				let t42 = R([vdupq_n_u32(t41 as u32); 2]);
				let t43 = R([vdupq_n_u32((t41 >> 32) as u32); 2]);
				let t44: R<4> = R([vandq_u32(x14[0], t42[0]), vandq_u32(x14[1], t42[1]), vandq_u32(x14[2], t43[0]), vandq_u32(x14[3], t43[1])]);
				let t45: R<2> = R([veq64q_u32(t44[0], t44[2], t29[0], vdupq_n_u32(0)), veq64q_u32(t44[1], t44[3], t29[1], vdupq_n_u32(0))]);
				let t46: R<2> = R([vmvnq_u32(t45[0]), vmvnq_u32(t45[1])]);
				let mut t47 = Z2;
				let t48: R<2> = R([vandq_u32(t40[0], t46[0]), vandq_u32(t40[1], t46[1])]);
				let t49: R<2> = R([vbicq_u32(t40[0], t46[0]), vbicq_u32(t40[1], t46[1])]);
				{
					let t50: R<2> = R([x14[0], x14[1]]);
					let t51: R<2> = R([vorrq_u32(t27[0], t50[0]), vorrq_u32(t27[1], t50[1])]);
					t47 = R([vbslq_u32(t48[0], t51[0], t47[0]), vbslq_u32(t48[1], t51[1], t47[1])]);
				}
				{
					let t52: R<2> = R([x14[0], x14[1]]);
					t47 = R([vbslq_u32(t49[0], t52[0], t47[0]), vbslq_u32(t49[1], t52[1], t47[1])]);
				}
				x13 = R([vbslq_u32(t40[0], t47[0], x13[0]), vbslq_u32(t40[1], t47[1], x13[1])]);
			}
			x9 = R([vbslq_u32(t26[0], x13[0], x9[0]), vbslq_u32(t26[1], x13[1], x9[1])]);
			let t53: R<2> = R([vandq_u32(t26[0], live[0]), vandq_u32(t26[1], live[1])]);
			let t54 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		let t55 = R([vdupq_n_u32(2147483648u32); 2]);
		let t56: R<2> = R([vandq_u32(x9[0], t55[0]), vandq_u32(x9[1], t55[1])]);
		let t57 = Z2;
		let t58: R<2> = R([vcneq_u32(t56[0], t57[0]), vcneq_u32(t56[1], t57[1])]);
		let t59 = R([vdupq_n_u32(4294967294u32); 2]);
		let t60: R<2> = R([vcltq_u32(x9[0], t59[0]), vcltq_u32(x9[1], t59[1])]);
		let t61: R<2> = R([vandq_u32(t58[0], t60[0]), vandq_u32(t58[1], t60[1])]);
		let t62: R<2> = R([vandq_u32(live[0], t61[0]), vandq_u32(live[1], t61[1])]);
		if any(&t62) {
			let t63 = R([vdupq_n_u32(2147483647u32); 2]);
			let t64: R<2> = R([vandq_u32(x9[0], t63[0]), vandq_u32(x9[1], t63[1])]);
			let t65 = b7_r0r1sl_p(l, lid0, t62, arg0, arg1, arg0, t64);
			x9 = R([vbslq_u32(t62[0], t65[0], x9[0]), vbslq_u32(t62[1], t65[1], x9[1])]);
		}
		b6_ag4r2l_p(l, lid0, live, arg2, x9);
	}
}

/// `parent_back_node`.
#[inline(always)]
unsafe fn b3_r0r1r2r3sslig_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, arg3: *const u8, x4: u32, x5: bool, x6: R<2>, x7: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x11: u32 = 0;
	let [mut x9, mut x12, mut x13] = [Z2; 3];
	let [mut x10, mut x14] = [Z4; 2];
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	if !(x5) {
		if (((gid0) as u64 + 7) <= u32::MAX as u64 && ((gid0) as u64) >= ((x4) as u64)) {
		} else if ((gid0) as u64 + 7) < ((x4) as u64) {
			let t0 = b7_r0r1sg_f(l, lid0, arg0, arg1, arg0);
			b6_ag4r2l_f(l, lid0, arg2, t0);
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t1: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
			let t2 = R([vdupq_n_u32(x4); 2]);
			let t3: R<2> = R([vcltq_u32(t1[0], t2[0]), vcltq_u32(t1[1], t2[1])]);
			let t4: R<2> = R([vandq_u32(live[0], t3[0]), vandq_u32(live[1], t3[1])]);
			if any(&t4) {
				let t5 = b7_r0r1sg_p(l, lid0, t4, arg0, arg1, arg0);
				b6_ag4r2l_p(l, lid0, t4, arg2, t5);
			}
		}
		return;
	}
	x9 = R([vdupq_n_u32(4294967295u32); 2]);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && ((gid0) as u64) >= ((x4) as u64)) {
	} else if ((gid0) as u64 + 7) < ((x4) as u64) {
		x10 = b8_r0r1sg_f(l, lid0, arg0, arg1, arg0);
		let t6: u64 = 1u64.wrapping_shl(32u64 as u32);
		let t7 = R([vdupq_n_u32(t6 as u32); 2]);
		let t8 = R([vdupq_n_u32((t6 >> 32) as u32); 2]);
		let t9: R<4> = R([vandq_u32(x10[0], t7[0]), vandq_u32(x10[1], t7[1]), vandq_u32(x10[2], t8[0]), vandq_u32(x10[3], t8[1])]);
		let t10 = Z2;
		let t11: R<2> = R([veq64q_u32(t9[0], t9[2], t10[0], vdupq_n_u32(0)), veq64q_u32(t9[1], t9[3], t10[1], vdupq_n_u32(0))]);
		let t12: R<2> = R([vmvnq_u32(t11[0]), vmvnq_u32(t11[1])]);
		let mut t13 = Z2;
		let t14: R<2> = R([vmvnq_u32(t12[0]), vmvnq_u32(t12[1])]);
		{
			let t15: R<2> = R([x10[0], x10[1]]);
			let t16 = R([vdupq_n_u32(2147483648u32); 2]);
			let t17: R<2> = R([vorrq_u32(t16[0], t15[0]), vorrq_u32(t16[1], t15[1])]);
			t13 = R([vbslq_u32(t12[0], t17[0], t13[0]), vbslq_u32(t12[1], t17[1], t13[1])]);
		}
		{
			let t18: R<2> = R([x10[0], x10[1]]);
			t13 = R([vbslq_u32(t14[0], t18[0], t13[0]), vbslq_u32(t14[1], t18[1], t13[1])]);
		}
		x9 = t13;
		b6_ag4r2l_f(l, lid0, arg2, x9);
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t19: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t20 = R([vdupq_n_u32(x4); 2]);
		let t21: R<2> = R([vcltq_u32(t19[0], t20[0]), vcltq_u32(t19[1], t20[1])]);
		let t22: R<2> = R([vandq_u32(live[0], t21[0]), vandq_u32(live[1], t21[1])]);
		if any(&t22) {
			x10 = b8_r0r1sg_p(l, lid0, t22, arg0, arg1, arg0);
			let t23: u64 = 1u64.wrapping_shl(32u64 as u32);
			let t24 = R([vdupq_n_u32(t23 as u32); 2]);
			let t25 = R([vdupq_n_u32((t23 >> 32) as u32); 2]);
			let t26: R<4> = R([vandq_u32(x10[0], t24[0]), vandq_u32(x10[1], t24[1]), vandq_u32(x10[2], t25[0]), vandq_u32(x10[3], t25[1])]);
			let t27 = Z2;
			let t28: R<2> = R([veq64q_u32(t26[0], t26[2], t27[0], vdupq_n_u32(0)), veq64q_u32(t26[1], t26[3], t27[1], vdupq_n_u32(0))]);
			let t29: R<2> = R([vmvnq_u32(t28[0]), vmvnq_u32(t28[1])]);
			let mut t30 = Z2;
			let t31: R<2> = R([vandq_u32(t22[0], t29[0]), vandq_u32(t22[1], t29[1])]);
			let t32: R<2> = R([vbicq_u32(t22[0], t29[0]), vbicq_u32(t22[1], t29[1])]);
			{
				let t33: R<2> = R([x10[0], x10[1]]);
				let t34 = R([vdupq_n_u32(2147483648u32); 2]);
				let t35: R<2> = R([vorrq_u32(t34[0], t33[0]), vorrq_u32(t34[1], t33[1])]);
				t30 = R([vbslq_u32(t31[0], t35[0], t30[0]), vbslq_u32(t31[1], t35[1], t30[1])]);
			}
			{
				let t36: R<2> = R([x10[0], x10[1]]);
				t30 = R([vbslq_u32(t32[0], t36[0], t30[0]), vbslq_u32(t32[1], t36[1], t30[1])]);
			}
			x9 = R([vbslq_u32(t22[0], t30[0], x9[0]), vbslq_u32(t22[1], t30[1], x9[1])]);
			b6_ag4r2l_p(l, lid0, t22, arg2, x9);
		}
	}
	b9_r3gi_f(l, lid0, arg3, x7);
	if ((gid0) as u64 + 7) < ((x4) as u64) {
		x11 = 0u32;
		let mut t37 = live;
		loop {
			// Lanes part: each its own rounds.
			let t38 = R([vdupq_n_u32(2147483648u32); 2]);
			let t39: R<2> = R([vandq_u32(x9[0], t38[0]), vandq_u32(x9[1], t38[1])]);
			let t40 = Z2;
			let t41: R<2> = R([vcneq_u32(t39[0], t40[0]), vcneq_u32(t39[1], t40[1])]);
			let t42 = R([vdupq_n_u32(4294967294u32); 2]);
			let t43: R<2> = R([vcltq_u32(x9[0], t42[0]), vcltq_u32(x9[1], t42[1])]);
			let t44: R<2> = R([vandq_u32(t41[0], t43[0]), vandq_u32(t41[1], t43[1])]);
			let t45: R<2> = R([vandq_u32(vdupq_n_u32(if x11 < 7u32 { u32::MAX } else { 0 }), t44[0]), vandq_u32(vdupq_n_u32(if x11 < 7u32 { u32::MAX } else { 0 }), t44[1])]);
			t37 = R([vandq_u32(t37[0], t45[0]), vandq_u32(t37[1], t45[1])]);
			if !any(&t37) { break; }
			let t46 = R([vdupq_n_u32(2147483647u32); 2]);
			x12 = R([vandq_u32(x9[0], t46[0]), vandq_u32(x9[1], t46[1])]);
			x13 = t42;
			let t47 = b10_r3ll_p(l, lid0, t37, arg3, x12, x6);
			let t48: R<2> = R([vandq_u32(t37[0], t47[0]), vandq_u32(t37[1], t47[1])]);
			if any(&t48) {
				let t49 = b11_al4r2_p(l, lid0, t48, arg2, x12);
				x13 = R([vbslq_u32(t48[0], t49[0], x13[0]), vbslq_u32(t48[1], t49[1], x13[1])]);
			}
			let t50: R<2> = R([vceqq_u32(x13[0], t42[0]), vceqq_u32(x13[1], t42[1])]);
			let t51: R<2> = R([vandq_u32(t37[0], t50[0]), vandq_u32(t37[1], t50[1])]);
			if any(&t51) {
				x14 = b8_r0r1sl_p(l, lid0, t51, arg0, arg1, arg0, x12);
				let t52: u64 = 1u64.wrapping_shl(32u64 as u32);
				let t53 = R([vdupq_n_u32(t52 as u32); 2]);
				let t54 = R([vdupq_n_u32((t52 >> 32) as u32); 2]);
				let t55: R<4> = R([vandq_u32(x14[0], t53[0]), vandq_u32(x14[1], t53[1]), vandq_u32(x14[2], t54[0]), vandq_u32(x14[3], t54[1])]);
				let t56: R<2> = R([veq64q_u32(t55[0], t55[2], t40[0], vdupq_n_u32(0)), veq64q_u32(t55[1], t55[3], t40[1], vdupq_n_u32(0))]);
				let t57: R<2> = R([vmvnq_u32(t56[0]), vmvnq_u32(t56[1])]);
				let mut t58 = Z2;
				let t59: R<2> = R([vandq_u32(t51[0], t57[0]), vandq_u32(t51[1], t57[1])]);
				let t60: R<2> = R([vbicq_u32(t51[0], t57[0]), vbicq_u32(t51[1], t57[1])]);
				{
					let t61: R<2> = R([x14[0], x14[1]]);
					let t62: R<2> = R([vorrq_u32(t38[0], t61[0]), vorrq_u32(t38[1], t61[1])]);
					t58 = R([vbslq_u32(t59[0], t62[0], t58[0]), vbslq_u32(t59[1], t62[1], t58[1])]);
				}
				{
					let t63: R<2> = R([x14[0], x14[1]]);
					t58 = R([vbslq_u32(t60[0], t63[0], t58[0]), vbslq_u32(t60[1], t63[1], t58[1])]);
				}
				x13 = R([vbslq_u32(t51[0], t58[0], x13[0]), vbslq_u32(t51[1], t58[1], x13[1])]);
			}
			x9 = R([vbslq_u32(t37[0], x13[0], x9[0]), vbslq_u32(t37[1], x13[1], x9[1])]);
			let t64: R<2> = R([vandq_u32(t37[0], live[0]), vandq_u32(t37[1], live[1])]);
			let t65 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		let t66 = R([vdupq_n_u32(2147483648u32); 2]);
		let t67: R<2> = R([vandq_u32(x9[0], t66[0]), vandq_u32(x9[1], t66[1])]);
		let t68 = Z2;
		let t69: R<2> = R([vcneq_u32(t67[0], t68[0]), vcneq_u32(t67[1], t68[1])]);
		let t70 = R([vdupq_n_u32(4294967294u32); 2]);
		let t71: R<2> = R([vcltq_u32(x9[0], t70[0]), vcltq_u32(x9[1], t70[1])]);
		let t72: R<2> = R([vandq_u32(t69[0], t71[0]), vandq_u32(t69[1], t71[1])]);
		if any(&t72) {
			let t73 = R([vdupq_n_u32(2147483647u32); 2]);
			let t74: R<2> = R([vandq_u32(x9[0], t73[0]), vandq_u32(x9[1], t73[1])]);
			let t75 = b7_r0r1sl_p(l, lid0, t72, arg0, arg1, arg0, t74);
			x9 = R([vbslq_u32(t72[0], t75[0], x9[0]), vbslq_u32(t72[1], t75[1], x9[1])]);
		}
		b6_ag4r2l_f(l, lid0, arg2, x9);
	} else if (((gid0) as u64 + 7) <= u32::MAX as u64 && ((gid0) as u64) >= ((x4) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t76: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t77 = R([vdupq_n_u32(x4); 2]);
		let t78: R<2> = R([vcgeq_u32(t76[0], t77[0]), vcgeq_u32(t76[1], t77[1])]);
		let t79: R<2> = R([vandq_u32(live[0], t78[0]), vandq_u32(live[1], t78[1])]);
		{
			live = R([vbicq_u32(live[0], t79[0]), vbicq_u32(live[1], t79[1])]);
		}
		if any(&live) {
			x11 = 0u32;
			let mut t80 = live;
			loop {
				// Lanes part: each its own rounds.
				let t81 = R([vdupq_n_u32(2147483648u32); 2]);
				let t82: R<2> = R([vandq_u32(x9[0], t81[0]), vandq_u32(x9[1], t81[1])]);
				let t83 = Z2;
				let t84: R<2> = R([vcneq_u32(t82[0], t83[0]), vcneq_u32(t82[1], t83[1])]);
				let t85 = R([vdupq_n_u32(4294967294u32); 2]);
				let t86: R<2> = R([vcltq_u32(x9[0], t85[0]), vcltq_u32(x9[1], t85[1])]);
				let t87: R<2> = R([vandq_u32(t84[0], t86[0]), vandq_u32(t84[1], t86[1])]);
				let t88: R<2> = R([vandq_u32(vdupq_n_u32(if x11 < 7u32 { u32::MAX } else { 0 }), t87[0]), vandq_u32(vdupq_n_u32(if x11 < 7u32 { u32::MAX } else { 0 }), t87[1])]);
				t80 = R([vandq_u32(t80[0], t88[0]), vandq_u32(t80[1], t88[1])]);
				if !any(&t80) { break; }
				let t89 = R([vdupq_n_u32(2147483647u32); 2]);
				x12 = R([vandq_u32(x9[0], t89[0]), vandq_u32(x9[1], t89[1])]);
				x13 = t85;
				let t90 = b10_r3ll_p(l, lid0, t80, arg3, x12, x6);
				let t91: R<2> = R([vandq_u32(t80[0], t90[0]), vandq_u32(t80[1], t90[1])]);
				if any(&t91) {
					let t92 = b11_al4r2_p(l, lid0, t91, arg2, x12);
					x13 = R([vbslq_u32(t91[0], t92[0], x13[0]), vbslq_u32(t91[1], t92[1], x13[1])]);
				}
				let t93: R<2> = R([vceqq_u32(x13[0], t85[0]), vceqq_u32(x13[1], t85[1])]);
				let t94: R<2> = R([vandq_u32(t80[0], t93[0]), vandq_u32(t80[1], t93[1])]);
				if any(&t94) {
					x14 = b8_r0r1sl_p(l, lid0, t94, arg0, arg1, arg0, x12);
					let t95: u64 = 1u64.wrapping_shl(32u64 as u32);
					let t96 = R([vdupq_n_u32(t95 as u32); 2]);
					let t97 = R([vdupq_n_u32((t95 >> 32) as u32); 2]);
					let t98: R<4> = R([vandq_u32(x14[0], t96[0]), vandq_u32(x14[1], t96[1]), vandq_u32(x14[2], t97[0]), vandq_u32(x14[3], t97[1])]);
					let t99: R<2> = R([veq64q_u32(t98[0], t98[2], t83[0], vdupq_n_u32(0)), veq64q_u32(t98[1], t98[3], t83[1], vdupq_n_u32(0))]);
					let t100: R<2> = R([vmvnq_u32(t99[0]), vmvnq_u32(t99[1])]);
					let mut t101 = Z2;
					let t102: R<2> = R([vandq_u32(t94[0], t100[0]), vandq_u32(t94[1], t100[1])]);
					let t103: R<2> = R([vbicq_u32(t94[0], t100[0]), vbicq_u32(t94[1], t100[1])]);
					{
						let t104: R<2> = R([x14[0], x14[1]]);
						let t105: R<2> = R([vorrq_u32(t81[0], t104[0]), vorrq_u32(t81[1], t104[1])]);
						t101 = R([vbslq_u32(t102[0], t105[0], t101[0]), vbslq_u32(t102[1], t105[1], t101[1])]);
					}
					{
						let t106: R<2> = R([x14[0], x14[1]]);
						t101 = R([vbslq_u32(t103[0], t106[0], t101[0]), vbslq_u32(t103[1], t106[1], t101[1])]);
					}
					x13 = R([vbslq_u32(t94[0], t101[0], x13[0]), vbslq_u32(t94[1], t101[1], x13[1])]);
				}
				x9 = R([vbslq_u32(t80[0], x13[0], x9[0]), vbslq_u32(t80[1], x13[1], x9[1])]);
				let t107: R<2> = R([vandq_u32(t80[0], live[0]), vandq_u32(t80[1], live[1])]);
				let t108 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t109 = R([vdupq_n_u32(2147483648u32); 2]);
			let t110: R<2> = R([vandq_u32(x9[0], t109[0]), vandq_u32(x9[1], t109[1])]);
			let t111 = Z2;
			let t112: R<2> = R([vcneq_u32(t110[0], t111[0]), vcneq_u32(t110[1], t111[1])]);
			let t113 = R([vdupq_n_u32(4294967294u32); 2]);
			let t114: R<2> = R([vcltq_u32(x9[0], t113[0]), vcltq_u32(x9[1], t113[1])]);
			let t115: R<2> = R([vandq_u32(t112[0], t114[0]), vandq_u32(t112[1], t114[1])]);
			let t116: R<2> = R([vandq_u32(live[0], t115[0]), vandq_u32(live[1], t115[1])]);
			if any(&t116) {
				let t117 = R([vdupq_n_u32(2147483647u32); 2]);
				let t118: R<2> = R([vandq_u32(x9[0], t117[0]), vandq_u32(x9[1], t117[1])]);
				let t119 = b7_r0r1sl_p(l, lid0, t116, arg0, arg1, arg0, t118);
				x9 = R([vbslq_u32(t116[0], t119[0], x9[0]), vbslq_u32(t116[1], t119[1], x9[1])]);
			}
			b6_ag4r2l_p(l, lid0, live, arg2, x9);
		}
	}
}

/// `ukl_atomic_load`.
#[inline(always)]
unsafe fn b4_o4_p(l: &Launch, lid0: u32, k: R<2>, arg4_x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (arg4_x0 as *const u32).read_unaligned();
	return res;
}

/// `ukl_atomic_load`.
#[inline(always)]
unsafe fn b4_o4_f(l: &Launch, lid0: u32, arg4_x0: *const u8) -> u32 {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res: u32 = 0;
	res = (arg4_x0 as *const u32).read_unaligned();
	return res;
}

/// `ukl_fence_device`.
#[inline(always)]
unsafe fn b5__p(l: &Launch, lid0: u32, k: R<2>) {
	let mut live = k;
	core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
}

/// `ukl_fence_device`.
#[inline(always)]
unsafe fn b5__f(l: &Launch, lid0: u32) {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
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

/// `ukl_atomic_store`.
#[inline(always)]
unsafe fn b6_ag4r2l_f(l: &Launch, lid0: u32, arg2: *const u8, x1: R<2>) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let t0 = (arg2 as *mut u32).add(gid0 as usize);
	vst1q_u32(t0.add(0), x1[0]);
	vst1q_u32(t0.add(4), x1[1]);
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
unsafe fn b7_r0r1sg_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8) -> R<2> {
	let mut x4 = Z4;
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res = Z2;
	x4 = b8_r0r1sg_f(l, lid0, arg0, arg1, x2);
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
unsafe fn b8_r0r1sg_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8) -> R<4> {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut x5 = Z4;
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res = Z4;
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		x4 = gid0.wrapping_sub(1u32);
		x5 = if (x4 & 1023u32) <= 1016u32 { b12_r0r1si_f(l, lid0, arg0, arg1, x2, x4) } else { b12_r0r1si_f(l, lid0, arg0, arg1, x2, x4) };
		let t0 = R([vdupq_n_u32(1u32); 2]);
		let t1: R<2> = R([vandq_u32(x5[0], t0[0]), vandq_u32(x5[1], t0[1])]);
		let t2 = Z2;
		let t3: R<2> = R([vceqq_u32(t1[0], t2[0]), vceqq_u32(t1[1], t2[1])]);
		{
			let t4: R<2> = R([vaddq_u32(vdupq_n_u32(x4), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x4), vld1q_u32(LANE[1].as_ptr()))]);
			let t5: R<4> = R([t4[0], t4[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
			res = R([vbslq_u32(t3[0], t5[0], res[0]), vbslq_u32(t3[1], t5[1], res[1]), vbslq_u32(t3[0], t5[2], res[2]), vbslq_u32(t3[1], t5[3], res[3])]);
			live = R([vbicq_u32(live[0], t3[0]), vbicq_u32(live[1], t3[1])]);
		}
		if any(&live) {
			let t6: R<4> = R([vorrq_u32(vshrq_n_u32::<2>(x5[0]), vshlq_n_u32::<30>(x5[2])), vorrq_u32(vshrq_n_u32::<2>(x5[1]), vshlq_n_u32::<30>(x5[3])), vshrq_n_u32::<2>(x5[2]), vshrq_n_u32::<2>(x5[3])]);
			x6 = R([t6[0], t6[1]]);
			let t7: R<2> = R([vsubq_u32(x6[0], t0[0]), vsubq_u32(x6[1], t0[1])]);
			let t8: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
			let t9: R<2> = R([vcgeq_u32(t7[0], t8[0]), vcgeq_u32(t7[1], t8[1])]);
			let t10: R<2> = R([vandq_u32(live[0], t9[0]), vandq_u32(live[1], t9[1])]);
			{
				let t11 = R([vdupq_n_u32(4294967295u32); 2]);
				let t12: R<4> = R([t11[0], t11[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
				res = R([vbslq_u32(t10[0], t12[0], res[0]), vbslq_u32(t10[1], t12[1], res[1]), vbslq_u32(t10[0], t12[2], res[2]), vbslq_u32(t10[1], t12[3], res[3])]);
				live = R([vbicq_u32(live[0], t10[0]), vbicq_u32(live[1], t10[1])]);
			}
			if any(&live) {
				x7 = R([vsubq_u32(t8[0], x6[0]), vsubq_u32(t8[1], x6[1])]);
				let t13 = R([vdupq_n_u32(2u32); 2]);
				let t14: R<2> = R([vandq_u32(x5[0], t13[0]), vandq_u32(x5[1], t13[1])]);
				let t15: R<2> = R([vceqq_u32(t14[0], t2[0]), vceqq_u32(t14[1], t2[1])]);
				let t16: R<2> = R([vmvnq_u32(t15[0]), vmvnq_u32(t15[1])]);
				let t17: R<2> = R([vandq_u32(live[0], t16[0]), vandq_u32(live[1], t16[1])]);
				{
					let t18: R<4> = R([x7[0], x7[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
					res = R([vbslq_u32(t17[0], t18[0], res[0]), vbslq_u32(t17[1], t18[1], res[1]), vbslq_u32(t17[0], t18[2], res[2]), vbslq_u32(t17[1], t18[3], res[3])]);
					live = R([vbicq_u32(live[0], t17[0]), vbicq_u32(live[1], t17[1])]);
				}
				if any(&live) {
					let t19: R<2> = R([vceqq_u32(x7[0], t2[0]), vceqq_u32(x7[1], t2[1])]);
					let t20: R<2> = R([vandq_u32(live[0], t19[0]), vandq_u32(live[1], t19[1])]);
					{
						let t21 = R([vdupq_n_u32(4294967295u32); 2]);
						let t22: R<4> = R([t21[0], t21[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
						res = R([vbslq_u32(t20[0], t22[0], res[0]), vbslq_u32(t20[1], t22[1], res[1]), vbslq_u32(t20[0], t22[2], res[2]), vbslq_u32(t20[1], t22[3], res[3])]);
						live = R([vbicq_u32(live[0], t20[0]), vbicq_u32(live[1], t20[1])]);
					}
					if any(&live) {
						let t23: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t24 = R([vdupq_n_u32(t23 as u32); 2]);
						let t25 = R([vdupq_n_u32((t23 >> 32) as u32); 2]);
						let t26: R<4> = R([vorrq_u32(t24[0], x7[0]), vorrq_u32(t24[1], x7[1]), t25[0], t25[1]]);
						res = R([vbslq_u32(live[0], t26[0], res[0]), vbslq_u32(live[1], t26[1], res[1]), vbslq_u32(live[0], t26[2], res[2]), vbslq_u32(live[1], t26[3], res[3])]);
						live = R([vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])]);
					}
				}
			}
		}
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t27: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t28 = Z2;
		let t29: R<2> = R([vceqq_u32(t27[0], t28[0]), vceqq_u32(t27[1], t28[1])]);
		let t30: R<2> = R([vandq_u32(live[0], t29[0]), vandq_u32(live[1], t29[1])]);
		{
			let t31 = R([vdupq_n_u32(4294967295u32); 2]);
			let t32: R<4> = R([t31[0], t31[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
			res = R([vbslq_u32(t30[0], t32[0], res[0]), vbslq_u32(t30[1], t32[1], res[1]), vbslq_u32(t30[0], t32[2], res[2]), vbslq_u32(t30[1], t32[3], res[3])]);
			live = R([vbicq_u32(live[0], t30[0]), vbicq_u32(live[1], t30[1])]);
		}
		if any(&live) {
			x4 = gid0.wrapping_sub(1u32);
			x5 = if (x4 & 1023u32) <= 1016u32 { b12_r0r1si_p(l, lid0, live, arg0, arg1, x2, x4) } else { b12_r0r1si_p(l, lid0, live, arg0, arg1, x2, x4) };
			let t33 = R([vdupq_n_u32(1u32); 2]);
			let t34: R<2> = R([vandq_u32(x5[0], t33[0]), vandq_u32(x5[1], t33[1])]);
			let t35: R<2> = R([vceqq_u32(t34[0], t28[0]), vceqq_u32(t34[1], t28[1])]);
			let t36: R<2> = R([vandq_u32(live[0], t35[0]), vandq_u32(live[1], t35[1])]);
			{
				let t37: R<2> = R([vaddq_u32(vdupq_n_u32(x4), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x4), vld1q_u32(LANE[1].as_ptr()))]);
				let t38: R<4> = R([t37[0], t37[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
				res = R([vbslq_u32(t36[0], t38[0], res[0]), vbslq_u32(t36[1], t38[1], res[1]), vbslq_u32(t36[0], t38[2], res[2]), vbslq_u32(t36[1], t38[3], res[3])]);
				live = R([vbicq_u32(live[0], t36[0]), vbicq_u32(live[1], t36[1])]);
			}
			if any(&live) {
				let t39: R<4> = R([vorrq_u32(vshrq_n_u32::<2>(x5[0]), vshlq_n_u32::<30>(x5[2])), vorrq_u32(vshrq_n_u32::<2>(x5[1]), vshlq_n_u32::<30>(x5[3])), vshrq_n_u32::<2>(x5[2]), vshrq_n_u32::<2>(x5[3])]);
				x6 = R([t39[0], t39[1]]);
				let t40: R<2> = R([vsubq_u32(x6[0], t33[0]), vsubq_u32(x6[1], t33[1])]);
				let t41: R<2> = R([vcgeq_u32(t40[0], t27[0]), vcgeq_u32(t40[1], t27[1])]);
				let t42: R<2> = R([vandq_u32(live[0], t41[0]), vandq_u32(live[1], t41[1])]);
				{
					let t43 = R([vdupq_n_u32(4294967295u32); 2]);
					let t44: R<4> = R([t43[0], t43[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
					res = R([vbslq_u32(t42[0], t44[0], res[0]), vbslq_u32(t42[1], t44[1], res[1]), vbslq_u32(t42[0], t44[2], res[2]), vbslq_u32(t42[1], t44[3], res[3])]);
					live = R([vbicq_u32(live[0], t42[0]), vbicq_u32(live[1], t42[1])]);
				}
				if any(&live) {
					x7 = R([vsubq_u32(t27[0], x6[0]), vsubq_u32(t27[1], x6[1])]);
					let t45 = R([vdupq_n_u32(2u32); 2]);
					let t46: R<2> = R([vandq_u32(x5[0], t45[0]), vandq_u32(x5[1], t45[1])]);
					let t47: R<2> = R([vceqq_u32(t46[0], t28[0]), vceqq_u32(t46[1], t28[1])]);
					let t48: R<2> = R([vmvnq_u32(t47[0]), vmvnq_u32(t47[1])]);
					let t49: R<2> = R([vandq_u32(live[0], t48[0]), vandq_u32(live[1], t48[1])]);
					{
						let t50: R<4> = R([x7[0], x7[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
						res = R([vbslq_u32(t49[0], t50[0], res[0]), vbslq_u32(t49[1], t50[1], res[1]), vbslq_u32(t49[0], t50[2], res[2]), vbslq_u32(t49[1], t50[3], res[3])]);
						live = R([vbicq_u32(live[0], t49[0]), vbicq_u32(live[1], t49[1])]);
					}
					if any(&live) {
						let t51: R<2> = R([vceqq_u32(x7[0], t28[0]), vceqq_u32(x7[1], t28[1])]);
						let t52: R<2> = R([vandq_u32(live[0], t51[0]), vandq_u32(live[1], t51[1])]);
						{
							let t53 = R([vdupq_n_u32(4294967295u32); 2]);
							let t54: R<4> = R([t53[0], t53[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
							res = R([vbslq_u32(t52[0], t54[0], res[0]), vbslq_u32(t52[1], t54[1], res[1]), vbslq_u32(t52[0], t54[2], res[2]), vbslq_u32(t52[1], t54[3], res[3])]);
							live = R([vbicq_u32(live[0], t52[0]), vbicq_u32(live[1], t52[1])]);
						}
						if any(&live) {
							let t55: u64 = 1u64.wrapping_shl(32u64 as u32);
							let t56 = R([vdupq_n_u32(t55 as u32); 2]);
							let t57 = R([vdupq_n_u32((t55 >> 32) as u32); 2]);
							let t58: R<4> = R([vorrq_u32(t56[0], x7[0]), vorrq_u32(t56[1], x7[1]), t57[0], t57[1]]);
							res = R([vbslq_u32(live[0], t58[0], res[0]), vbslq_u32(live[1], t58[1], res[1]), vbslq_u32(live[0], t58[2], res[2]), vbslq_u32(live[1], t58[3], res[3])]);
							live = R([vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])]);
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

/// `ukl_sg_publish`.
#[inline(always)]
unsafe fn b9_r3gi_f(l: &Launch, lid0: u32, arg3: *const u8, x2: u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((31u32) as u64) < ((x2) as u64) || ((31u32) as u64) > ((x2) as u64 + 7))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
}

/// `ukl_sg_published`.
#[inline(always)]
unsafe fn b10_r3ll_p(l: &Launch, lid0: u32, k: R<2>, arg3: *const u8, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))), vshlq_u32(x1[1], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	x3 = b11_al4r3_p(l, lid0, live, arg3, t0);
	let t1: R<2> = R([vcgeq_u32(x1[0], x2[0]), vcgeq_u32(x1[1], x2[1])]);
	let t2: R<2> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((5u32 & 31) as i32))), vshlq_u32(x1[1], vnegq_s32(vdupq_n_s32((5u32 & 31) as i32)))]);
	let t3 = R([vdupq_n_u32(31u32); 2]);
	let t4: R<2> = R([vandq_u32(t2[0], t3[0]), vandq_u32(t2[1], t3[1])]);
	let t5: R<2> = R([vshlq_u32(x3[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t4[0], vdupq_n_u32(31))))), vshlq_u32(x3[1], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t4[1], vdupq_n_u32(31)))))]);
	let t6 = R([vdupq_n_u32(1u32); 2]);
	let t7: R<2> = R([vandq_u32(t5[0], t6[0]), vandq_u32(t5[1], t6[1])]);
	let t8 = Z2;
	let t9: R<2> = R([vcneq_u32(t7[0], t8[0]), vcneq_u32(t7[1], t8[1])]);
	res = R([vorrq_u32(t1[0], t9[0]), vorrq_u32(t1[1], t9[1])]);
	return res;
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

/// `ukl_atomic_load`.
#[inline(always)]
unsafe fn b11_al4r3_p(l: &Launch, lid0: u32, k: R<2>, arg3: *const u8, x0i: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = vdupq_n_u32(maxv_on(&live, &x0i));
	let t1: R<2> = R([vbslq_u32(live[0], x0i[0], t0), vbslq_u32(live[1], x0i[1], t0)]);
	let t2 = arg3 as *const u32;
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
unsafe fn b12_r0r1si_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> R<4> {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res = Z4;
	let t0: R<2> = R([vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[1].as_ptr()))]);
	res = b14_r0r1ssl_p(l, lid0, R([vdupq_n_u32(u32::MAX); 2]), arg0, arg1, x2, 0u32, t0);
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
	x7 = b17_s_p(l, lid0, live, x5);
	let t1 = R([vdupq_n_u32(1023u32); 2]);
	let t2: R<2> = R([vandq_u32(x4[0], t1[0]), vandq_u32(x4[1], t1[1])]);
	let t3 = R([vdupq_n_u32(x5); 2]);
	let t4: R<2> = R([vmulq_u32(t2[0], t3[0]), vmulq_u32(t2[1], t3[1])]);
	let t5 = b18_r0r1slls_p(l, lid0, live, arg0, arg1, x2, x6, t4, 8u32);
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
				let t21 = b19_r0r1sss_f(l, lid0, arg0, arg1, x2, x3.wrapping_add(1u32), t18[j]);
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
	x6 = b22_ls_p(l, lid0, live, t8, 1024u32);
	let t9 = b21_r0r1ss_p(l, lid0, live, arg0, arg1, x2, x3);
	let t10 = R([vdupq_n_u32(t9); 2]);
	let t11: R<2> = R([vmulq_u32(x6[0], t10[0]), vmulq_u32(x6[1], t10[1])]);
	res = R([vaddq_u32(x5[0], t11[0]), vaddq_u32(x5[1], t11[1])]);
	return res;
}

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b17_s_p(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u64 {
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
unsafe fn b17_s_f(l: &Launch, lid0: u32, x0: u32) -> u64 {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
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
unsafe fn b18_r0r1slls_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: R<2>, x4: R<2>, x5: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = b23_r0lls_p(l, lid0, live, arg0, x3, x4, x5);
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b19_r0r1sss_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: u32) -> u64 {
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
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res: u64 = 0;
	x5 = b20_r0r1ss_f(l, lid0, arg0, arg1, x2, 44u32.wrapping_add(4u32.wrapping_mul(x3)));
	x6 = b20_r0r1ss_f(l, lid0, arg0, arg1, x2, 60u32.wrapping_add(4u32.wrapping_mul(x3)));
	x7 = x4.wrapping_shr(10u32 as u32);
	let t0 = b24_r0r1ssss_f(l, lid0, arg0, arg1, x2, x6, x7.wrapping_mul(4u32), 4u32);
	x8 = t0 as u32;
	let t1 = b24_r0r1ssss_f(l, lid0, arg0, arg1, x2, x6, x7.wrapping_mul(4u32).wrapping_add(4u32), 4u32);
	x9 = t1 as u32;
	let t2 = b20_r0r1ss_f(l, lid0, arg0, arg1, x2, 4u32);
	x10 = t2.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	x11 = b25_ss_f(l, lid0, 4u32, x10.wrapping_sub(x7.wrapping_mul(4u32)));
	x12 = x4.wrapping_shr(8u32 as u32) & 3u32;
	let t3: u32;
	if ((x12) == (0u32)) {
		t3 = 0u32;
	} else {
		let t4 = b25_ss_f(l, lid0, x8.wrapping_add(2u32.wrapping_mul(x12.wrapping_sub(1u32))), x9);
		let t5 = b24_r0r1ssss_f(l, lid0, arg0, arg1, x2, x5, t4, 2u32);
		t3 = t5 as u32;
	}
	x13 = t3;
	let t6 = b25_ss_f(l, lid0, x8.wrapping_add(2u32.wrapping_mul(x12)), x9);
	let t7 = b24_r0r1ssss_f(l, lid0, arg0, arg1, x2, x5, t6, 2u32);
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
		let t8 = b25_ss_f(l, lid0, x15.wrapping_add(x20), x9);
		x21 = b24_r0r1ssss_f(l, lid0, arg0, arg1, x2, x5, t8, 8u32);
		x22 = (x21 | x17).wrapping_sub(x18 & (!x17));
		x23 = x17 & (((!x21) & x18) | ((!(x21 ^ x18)) & (!x22)));
		x24 = x14.wrapping_sub(x20);
		let t9: u64;
		if ((x24) >= (8u32)) {
			t9 = x23;
		} else {
			t9 = x23 & 1u64.wrapping_shl((8u32.wrapping_mul(x24) as u64) as u32).wrapping_sub(1u64);
		}
		let t10 = b27_s_f(l, lid0, t9);
		x19 = x19.wrapping_add(t10);
		x20 = x20.wrapping_add(8u32);
	}
	x13 = x19;
	let t11 = b20_r0r1ss_f(l, lid0, arg0, arg1, x2, 16u32);
	x25 = t11.wrapping_shr((4u32.wrapping_mul(x3).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t12 = b25_ss_f(l, lid0, x8.wrapping_add(2u32.wrapping_mul(x11.wrapping_sub(1u32))), x9);
	let t13 = b24_r0r1ssss_f(l, lid0, arg0, arg1, x2, x5, t12, 2u32);
	x26 = t13 as u32;
	x27 = b25_ss_f(l, lid0, x15.wrapping_add(x26).wrapping_add(x13.wrapping_mul(x25)), x9);
	let t14 = b24_r0r1ssss_f(l, lid0, arg0, arg1, x2, x5, x27, 8u32);
	let t15 = b17_s_f(l, lid0, x25);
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
	let t2 = b24_r0r1ssls_p(l, lid0, live, arg0, arg1, x2, x6, t1, 4u32);
	x8 = R([t2[0], t2[1]]);
	let t3: R<2> = R([vmulq_u32(x7[0], t0[0]), vmulq_u32(x7[1], t0[1])]);
	let t4: R<2> = R([vaddq_u32(t3[0], t0[0]), vaddq_u32(t3[1], t0[1])]);
	let t5 = b24_r0r1ssls_p(l, lid0, live, arg0, arg1, x2, x6, t4, 4u32);
	x9 = R([t5[0], t5[1]]);
	let t6 = b20_r0r1ss_p(l, lid0, live, arg0, arg1, x2, 4u32);
	x10 = t6.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	let t7: R<2> = R([vmulq_u32(x7[0], t0[0]), vmulq_u32(x7[1], t0[1])]);
	let t8 = R([vdupq_n_u32(x10); 2]);
	let t9: R<2> = R([vsubq_u32(t8[0], t7[0]), vsubq_u32(t8[1], t7[1])]);
	x11 = b25_sl_p(l, lid0, live, 4u32, t9);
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
		let t22 = b26_ll_p(l, lid0, t16, t21, x9);
		let t23 = b24_r0r1ssls_p(l, lid0, t16, arg0, arg1, x2, x5, t22, 2u32);
		let t24: R<2> = R([t23[0], t23[1]]);
		t14 = R([vbslq_u32(t16[0], t24[0], t14[0]), vbslq_u32(t16[1], t24[1], t14[1])]);
	}
	x13 = t14;
	let t25 = R([vdupq_n_u32(2u32); 2]);
	let t26: R<2> = R([vmulq_u32(t25[0], x12[0]), vmulq_u32(t25[1], x12[1])]);
	let t27: R<2> = R([vaddq_u32(x8[0], t26[0]), vaddq_u32(x8[1], t26[1])]);
	let t28 = b26_ll_p(l, lid0, live, t27, x9);
	let t29 = b24_r0r1ssls_p(l, lid0, live, arg0, arg1, x2, x5, t28, 2u32);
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
		let t37 = b26_ll_p(l, lid0, t34, t36, x9);
		x21 = b24_r0r1ssls_p(l, lid0, t34, arg0, arg1, x2, x5, t37, 8u32);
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
		let t70 = b27_l_p(l, lid0, t34, t59);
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
	let t78 = b26_ll_p(l, lid0, live, t77, x9);
	let t79 = b24_r0r1ssls_p(l, lid0, live, arg0, arg1, x2, x5, t78, 2u32);
	x26 = R([t79[0], t79[1]]);
	let t80: R<2> = R([vaddq_u32(x15[0], x26[0]), vaddq_u32(x15[1], x26[1])]);
	let t81 = R([vdupq_n_u32(x25); 2]);
	let t82: R<2> = R([vmulq_u32(x13[0], t81[0]), vmulq_u32(x13[1], t81[1])]);
	let t83: R<2> = R([vaddq_u32(t80[0], t82[0]), vaddq_u32(t80[1], t82[1])]);
	x27 = b26_ll_p(l, lid0, live, t83, x9);
	let t84 = b24_r0r1ssls_p(l, lid0, live, arg0, arg1, x2, x5, x27, 8u32);
	let t85 = b17_s_p(l, lid0, live, x25);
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

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b20_r0r1ss_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res: u32 = 0;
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

/// `ukl_min`.
#[inline(always)]
unsafe fn b22_ls_p(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = R([vdupq_n_u32(x1); 2]);
	let t1: R<2> = R([vcltq_u32(x0[0], t0[0]), vcltq_u32(x0[1], t0[1])]);
	let mut t2 = Z2;
	let t3: R<2> = R([vandq_u32(live[0], t1[0]), vandq_u32(live[1], t1[1])]);
	let t4: R<2> = R([vbicq_u32(live[0], t1[0]), vbicq_u32(live[1], t1[1])]);
	{
		t2 = R([vbslq_u32(t3[0], x0[0], t2[0]), vbslq_u32(t3[1], x0[1], t2[1])]);
	}
	{
		let t5 = R([vdupq_n_u32(x1); 2]);
		t2 = R([vbslq_u32(t4[0], t5[0], t2[0]), vbslq_u32(t4[1], t5[1], t2[1])]);
	}
	res = t2;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b23_r0lls_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: R<2>, x2: R<2>, x3: u32) -> R<4> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = R([vaddq_u32(x1[0], x2[0]), vaddq_u32(x1[1], x2[1])]);
	let t1: R<2> = R([vcltq_u32(t0[0], x1[0]), vcltq_u32(t0[1], x1[1])]);
	let t2: R<4> = R([t0[0], t0[1], vshrq_n_u32::<31>(t1[0]), vshrq_n_u32::<31>(t1[1])]);
	x4 = b28_r0ls_p(l, lid0, live, arg0, t2, x3);
	let t3: R<4>;
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = b29_s_p(l, lid0, live, 8u32.wrapping_mul(x3));
		let t5: u64 = t4;
		let t6 = R([vdupq_n_u32(t5 as u32); 2]);
		let t7 = R([vdupq_n_u32((t5 >> 32) as u32); 2]);
		t3 = R([vandq_u32(x4[0], t6[0]), vandq_u32(x4[1], t6[1]), vandq_u32(x4[2], t7[0]), vandq_u32(x4[3], t7[1])]);
	}
	res = t3;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b24_r0r1ssss_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> u64 {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res: u64 = 0;
	res = b30_r0sss_f(l, lid0, arg0, x3, x4, x5);
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b24_r0r1ssls_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, x2: *const u8, x3: u32, x4: R<2>, x5: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = b30_r0sls_p(l, lid0, live, arg0, x3, x4, x5);
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b25_ss_f(l: &Launch, lid0: u32, x0: u32, x1: u32) -> u32 {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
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
unsafe fn b25_sl_p(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = R([vdupq_n_u32(x0); 2]);
	let t1: R<2> = R([vcltq_u32(t0[0], x1[0]), vcltq_u32(t0[1], x1[1])]);
	let mut t2 = Z2;
	let t3: R<2> = R([vandq_u32(live[0], t1[0]), vandq_u32(live[1], t1[1])]);
	let t4: R<2> = R([vbicq_u32(live[0], t1[0]), vbicq_u32(live[1], t1[1])]);
	{
		let t5 = R([vdupq_n_u32(x0); 2]);
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0]), vbslq_u32(t3[1], t5[1], t2[1])]);
	}
	{
		t2 = R([vbslq_u32(t4[0], x1[0], t2[0]), vbslq_u32(t4[1], x1[1], t2[1])]);
	}
	res = t2;
	return res;
}


/// `ukl_min`.
#[inline(always)]
unsafe fn b26_ll_p(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R([vcltq_u32(x0[0], x1[0]), vcltq_u32(x0[1], x1[1])]);
	let mut t1 = Z2;
	let t2: R<2> = R([vandq_u32(live[0], t0[0]), vandq_u32(live[1], t0[1])]);
	let t3: R<2> = R([vbicq_u32(live[0], t0[0]), vbicq_u32(live[1], t0[1])]);
	{
		t1 = R([vbslq_u32(t2[0], x0[0], t1[0]), vbslq_u32(t2[1], x0[1], t1[1])]);
	}
	{
		t1 = R([vbslq_u32(t3[0], x1[0], t1[0]), vbslq_u32(t3[1], x1[1], t1[1])]);
	}
	res = t1;
	return res;
}

/// `ukl_popcount64`.
#[inline(always)]
unsafe fn b27_s_f(l: &Launch, lid0: u32, x0: u64) -> u32 {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res: u32 = 0;
	res = ((x0 as u64).count_ones() as u64) as u32;
	return res;
}

/// `ukl_popcount64`.
#[inline(always)]
unsafe fn b27_l_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = R([vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[0])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[2]))))), vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[1])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[3])))))]);
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b28_r0ss_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u64, x2: u32) -> u64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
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
unsafe fn b28_r0ls_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: R<4>, x2: u32) -> R<4> {
	let mut x4 = Z2;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0: R<4> = R([live[0], live[1], live[0], live[1]]);
		let t1: R<4> = R([vandq_u32(x1[0], t0[0]), vandq_u32(x1[1], t0[1]), vandq_u32(x1[2], t0[2]), vandq_u32(x1[3], t0[3])]);
		let t2: u64 = arg0 as usize as u64;
		let t3 = R([vdupq_n_u32(t2 as u32); 2]);
		let t4 = R([vdupq_n_u32((t2 >> 32) as u32); 2]);
		let t5: R<2> = R([vaddq_u32(t3[0], t1[0]), vaddq_u32(t3[1], t1[1])]);
		let t6: R<2> = R([vcltq_u32(t5[0], t3[0]), vcltq_u32(t5[1], t3[1])]);
		let t7: R<4> = R([t5[0], t5[1], vadcq_u32(t4[0], t1[2], t6[0]), vadcq_u32(t4[1], t1[3], t6[1])]);
		let t8 = words2(R([t7[0], t7[1]]));
		let t9 = words2(R([t7[2], t7[3]]));
		let t10 = bits(&live);
		let t11 = t10.trailing_zeros() as usize % 8;
		let t12: [usize; 8] = if t10 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t10 >> 0 & 1 != 0 { 0 } else { t11 }; ((t9[j] as u64) << 32 | t8[j] as u64) as usize }, { let j = if t10 >> 1 & 1 != 0 { 1 } else { t11 }; ((t9[j] as u64) << 32 | t8[j] as u64) as usize }, { let j = if t10 >> 2 & 1 != 0 { 2 } else { t11 }; ((t9[j] as u64) << 32 | t8[j] as u64) as usize }, { let j = if t10 >> 3 & 1 != 0 { 3 } else { t11 }; ((t9[j] as u64) << 32 | t8[j] as u64) as usize }, { let j = if t10 >> 4 & 1 != 0 { 4 } else { t11 }; ((t9[j] as u64) << 32 | t8[j] as u64) as usize }, { let j = if t10 >> 5 & 1 != 0 { 5 } else { t11 }; ((t9[j] as u64) << 32 | t8[j] as u64) as usize }, { let j = if t10 >> 6 & 1 != 0 { 6 } else { t11 }; ((t9[j] as u64) << 32 | t8[j] as u64) as usize }, { let j = if t10 >> 7 & 1 != 0 { 7 } else { t11 }; ((t9[j] as u64) << 32 | t8[j] as u64) as usize }] };
		let mut t13 = Z4;
		{ let v = (t12[0] as *const u64).read_unaligned(); t13[0] = vsetq_lane_u32::<0>(v as u32, t13[0]); t13[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t13[2]); }
		{ let v = (t12[1] as *const u64).read_unaligned(); t13[0] = vsetq_lane_u32::<1>(v as u32, t13[0]); t13[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t13[2]); }
		{ let v = (t12[2] as *const u64).read_unaligned(); t13[0] = vsetq_lane_u32::<2>(v as u32, t13[0]); t13[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t13[2]); }
		{ let v = (t12[3] as *const u64).read_unaligned(); t13[0] = vsetq_lane_u32::<3>(v as u32, t13[0]); t13[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t13[2]); }
		{ let v = (t12[4] as *const u64).read_unaligned(); t13[1] = vsetq_lane_u32::<0>(v as u32, t13[1]); t13[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t13[3]); }
		{ let v = (t12[5] as *const u64).read_unaligned(); t13[1] = vsetq_lane_u32::<1>(v as u32, t13[1]); t13[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t13[3]); }
		{ let v = (t12[6] as *const u64).read_unaligned(); t13[1] = vsetq_lane_u32::<2>(v as u32, t13[1]); t13[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t13[3]); }
		{ let v = (t12[7] as *const u64).read_unaligned(); t13[1] = vsetq_lane_u32::<3>(v as u32, t13[1]); t13[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t13[3]); }
		res = t13;
		return res;
	}
	if ((x2) == (4u32)) {
		let t14: R<4> = R([live[0], live[1], live[0], live[1]]);
		let t15: R<4> = R([vandq_u32(x1[0], t14[0]), vandq_u32(x1[1], t14[1]), vandq_u32(x1[2], t14[2]), vandq_u32(x1[3], t14[3])]);
		let t16: u64 = arg0 as usize as u64;
		let t17 = R([vdupq_n_u32(t16 as u32); 2]);
		let t18 = R([vdupq_n_u32((t16 >> 32) as u32); 2]);
		let t19: R<2> = R([vaddq_u32(t17[0], t15[0]), vaddq_u32(t17[1], t15[1])]);
		let t20: R<2> = R([vcltq_u32(t19[0], t17[0]), vcltq_u32(t19[1], t17[1])]);
		let t21: R<4> = R([t19[0], t19[1], vadcq_u32(t18[0], t15[2], t20[0]), vadcq_u32(t18[1], t15[3], t20[1])]);
		let t22 = words2(R([t21[0], t21[1]]));
		let t23 = words2(R([t21[2], t21[3]]));
		let t24 = bits(&live);
		let t25 = t24.trailing_zeros() as usize % 8;
		let t26: [usize; 8] = if t24 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t24 >> 0 & 1 != 0 { 0 } else { t25 }; ((t23[j] as u64) << 32 | t22[j] as u64) as usize }, { let j = if t24 >> 1 & 1 != 0 { 1 } else { t25 }; ((t23[j] as u64) << 32 | t22[j] as u64) as usize }, { let j = if t24 >> 2 & 1 != 0 { 2 } else { t25 }; ((t23[j] as u64) << 32 | t22[j] as u64) as usize }, { let j = if t24 >> 3 & 1 != 0 { 3 } else { t25 }; ((t23[j] as u64) << 32 | t22[j] as u64) as usize }, { let j = if t24 >> 4 & 1 != 0 { 4 } else { t25 }; ((t23[j] as u64) << 32 | t22[j] as u64) as usize }, { let j = if t24 >> 5 & 1 != 0 { 5 } else { t25 }; ((t23[j] as u64) << 32 | t22[j] as u64) as usize }, { let j = if t24 >> 6 & 1 != 0 { 6 } else { t25 }; ((t23[j] as u64) << 32 | t22[j] as u64) as usize }, { let j = if t24 >> 7 & 1 != 0 { 7 } else { t25 }; ((t23[j] as u64) << 32 | t22[j] as u64) as usize }] };
		let mut t27 = Z2;
		t27[0] = vsetq_lane_u32::<0>((t26[0] as *const u32).read_unaligned() as u32, t27[0]);
		t27[0] = vsetq_lane_u32::<1>((t26[1] as *const u32).read_unaligned() as u32, t27[0]);
		t27[0] = vsetq_lane_u32::<2>((t26[2] as *const u32).read_unaligned() as u32, t27[0]);
		t27[0] = vsetq_lane_u32::<3>((t26[3] as *const u32).read_unaligned() as u32, t27[0]);
		t27[1] = vsetq_lane_u32::<0>((t26[4] as *const u32).read_unaligned() as u32, t27[1]);
		t27[1] = vsetq_lane_u32::<1>((t26[5] as *const u32).read_unaligned() as u32, t27[1]);
		t27[1] = vsetq_lane_u32::<2>((t26[6] as *const u32).read_unaligned() as u32, t27[1]);
		t27[1] = vsetq_lane_u32::<3>((t26[7] as *const u32).read_unaligned() as u32, t27[1]);
		res = R([t27[0], t27[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
		return res;
	}
	if ((x2) == (2u32)) {
		let t28: R<4> = R([live[0], live[1], live[0], live[1]]);
		let t29: R<4> = R([vandq_u32(x1[0], t28[0]), vandq_u32(x1[1], t28[1]), vandq_u32(x1[2], t28[2]), vandq_u32(x1[3], t28[3])]);
		let t30: u64 = arg0 as usize as u64;
		let t31 = R([vdupq_n_u32(t30 as u32); 2]);
		let t32 = R([vdupq_n_u32((t30 >> 32) as u32); 2]);
		let t33: R<2> = R([vaddq_u32(t31[0], t29[0]), vaddq_u32(t31[1], t29[1])]);
		let t34: R<2> = R([vcltq_u32(t33[0], t31[0]), vcltq_u32(t33[1], t31[1])]);
		let t35: R<4> = R([t33[0], t33[1], vadcq_u32(t32[0], t29[2], t34[0]), vadcq_u32(t32[1], t29[3], t34[1])]);
		let t36 = words2(R([t35[0], t35[1]]));
		let t37 = words2(R([t35[2], t35[3]]));
		let t38 = bits(&live);
		let t39 = t38.trailing_zeros() as usize % 8;
		let t40: [usize; 8] = if t38 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t38 >> 0 & 1 != 0 { 0 } else { t39 }; ((t37[j] as u64) << 32 | t36[j] as u64) as usize }, { let j = if t38 >> 1 & 1 != 0 { 1 } else { t39 }; ((t37[j] as u64) << 32 | t36[j] as u64) as usize }, { let j = if t38 >> 2 & 1 != 0 { 2 } else { t39 }; ((t37[j] as u64) << 32 | t36[j] as u64) as usize }, { let j = if t38 >> 3 & 1 != 0 { 3 } else { t39 }; ((t37[j] as u64) << 32 | t36[j] as u64) as usize }, { let j = if t38 >> 4 & 1 != 0 { 4 } else { t39 }; ((t37[j] as u64) << 32 | t36[j] as u64) as usize }, { let j = if t38 >> 5 & 1 != 0 { 5 } else { t39 }; ((t37[j] as u64) << 32 | t36[j] as u64) as usize }, { let j = if t38 >> 6 & 1 != 0 { 6 } else { t39 }; ((t37[j] as u64) << 32 | t36[j] as u64) as usize }, { let j = if t38 >> 7 & 1 != 0 { 7 } else { t39 }; ((t37[j] as u64) << 32 | t36[j] as u64) as usize }] };
		let mut t41 = Z2;
		t41[0] = vsetq_lane_u32::<0>((t40[0] as *const u16).read_unaligned() as u32, t41[0]);
		t41[0] = vsetq_lane_u32::<1>((t40[1] as *const u16).read_unaligned() as u32, t41[0]);
		t41[0] = vsetq_lane_u32::<2>((t40[2] as *const u16).read_unaligned() as u32, t41[0]);
		t41[0] = vsetq_lane_u32::<3>((t40[3] as *const u16).read_unaligned() as u32, t41[0]);
		t41[1] = vsetq_lane_u32::<0>((t40[4] as *const u16).read_unaligned() as u32, t41[1]);
		t41[1] = vsetq_lane_u32::<1>((t40[5] as *const u16).read_unaligned() as u32, t41[1]);
		t41[1] = vsetq_lane_u32::<2>((t40[6] as *const u16).read_unaligned() as u32, t41[1]);
		t41[1] = vsetq_lane_u32::<3>((t40[7] as *const u16).read_unaligned() as u32, t41[1]);
		res = R([t41[0], t41[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
		return res;
	}
	if ((x2) == (1u32)) {
		let t42: R<4> = R([live[0], live[1], live[0], live[1]]);
		let t43: R<4> = R([vandq_u32(x1[0], t42[0]), vandq_u32(x1[1], t42[1]), vandq_u32(x1[2], t42[2]), vandq_u32(x1[3], t42[3])]);
		let t44: u64 = arg0 as usize as u64;
		let t45 = R([vdupq_n_u32(t44 as u32); 2]);
		let t46 = R([vdupq_n_u32((t44 >> 32) as u32); 2]);
		let t47: R<2> = R([vaddq_u32(t45[0], t43[0]), vaddq_u32(t45[1], t43[1])]);
		let t48: R<2> = R([vcltq_u32(t47[0], t45[0]), vcltq_u32(t47[1], t45[1])]);
		let t49: R<4> = R([t47[0], t47[1], vadcq_u32(t46[0], t43[2], t48[0]), vadcq_u32(t46[1], t43[3], t48[1])]);
		let t50 = words2(R([t49[0], t49[1]]));
		let t51 = words2(R([t49[2], t49[3]]));
		let t52 = bits(&live);
		let t53 = t52.trailing_zeros() as usize % 8;
		let t54: [usize; 8] = if t52 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t52 >> 0 & 1 != 0 { 0 } else { t53 }; ((t51[j] as u64) << 32 | t50[j] as u64) as usize }, { let j = if t52 >> 1 & 1 != 0 { 1 } else { t53 }; ((t51[j] as u64) << 32 | t50[j] as u64) as usize }, { let j = if t52 >> 2 & 1 != 0 { 2 } else { t53 }; ((t51[j] as u64) << 32 | t50[j] as u64) as usize }, { let j = if t52 >> 3 & 1 != 0 { 3 } else { t53 }; ((t51[j] as u64) << 32 | t50[j] as u64) as usize }, { let j = if t52 >> 4 & 1 != 0 { 4 } else { t53 }; ((t51[j] as u64) << 32 | t50[j] as u64) as usize }, { let j = if t52 >> 5 & 1 != 0 { 5 } else { t53 }; ((t51[j] as u64) << 32 | t50[j] as u64) as usize }, { let j = if t52 >> 6 & 1 != 0 { 6 } else { t53 }; ((t51[j] as u64) << 32 | t50[j] as u64) as usize }, { let j = if t52 >> 7 & 1 != 0 { 7 } else { t53 }; ((t51[j] as u64) << 32 | t50[j] as u64) as usize }] };
		let mut t55 = Z2;
		t55[0] = vsetq_lane_u32::<0>((t54[0] as *const u8).read_unaligned() as u32, t55[0]);
		t55[0] = vsetq_lane_u32::<1>((t54[1] as *const u8).read_unaligned() as u32, t55[0]);
		t55[0] = vsetq_lane_u32::<2>((t54[2] as *const u8).read_unaligned() as u32, t55[0]);
		t55[0] = vsetq_lane_u32::<3>((t54[3] as *const u8).read_unaligned() as u32, t55[0]);
		t55[1] = vsetq_lane_u32::<0>((t54[4] as *const u8).read_unaligned() as u32, t55[1]);
		t55[1] = vsetq_lane_u32::<1>((t54[5] as *const u8).read_unaligned() as u32, t55[1]);
		t55[1] = vsetq_lane_u32::<2>((t54[6] as *const u8).read_unaligned() as u32, t55[1]);
		t55[1] = vsetq_lane_u32::<3>((t54[7] as *const u8).read_unaligned() as u32, t55[1]);
		res = R([t55[0], t55[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
		return res;
	}
	let t56: R<4> = R([live[0], live[1], live[0], live[1]]);
	let t57: R<4> = R([vandq_u32(x1[0], t56[0]), vandq_u32(x1[1], t56[1]), vandq_u32(x1[2], t56[2]), vandq_u32(x1[3], t56[3])]);
	let t58: u64 = arg0 as usize as u64;
	let t59 = R([vdupq_n_u32(t58 as u32); 2]);
	let t60 = R([vdupq_n_u32((t58 >> 32) as u32); 2]);
	let t61: R<2> = R([vaddq_u32(t59[0], t57[0]), vaddq_u32(t59[1], t57[1])]);
	let t62: R<2> = R([vcltq_u32(t61[0], t59[0]), vcltq_u32(t61[1], t59[1])]);
	let t63: R<4> = R([t61[0], t61[1], vadcq_u32(t60[0], t57[2], t62[0]), vadcq_u32(t60[1], t57[3], t62[1])]);
	let t64: u64 = arg0 as usize as u64;
	let t65 = R([vdupq_n_u32(t64 as u32); 2]);
	let t66 = R([vdupq_n_u32((t64 >> 32) as u32); 2]);
	let t67: R<2> = R([vaddq_u32(t65[0], x1[0]), vaddq_u32(t65[1], x1[1])]);
	let t68: R<2> = R([vcltq_u32(t67[0], t65[0]), vcltq_u32(t67[1], t65[1])]);
	let t69: R<4> = R([t67[0], t67[1], vadcq_u32(t66[0], x1[2], t68[0]), vadcq_u32(t66[1], x1[3], t68[1])]);
	let t70 = R([vdupq_n_u32(7u32); 2]);
	let t71: R<2> = R([vandq_u32(t69[0], t70[0]), vandq_u32(t69[1], t70[1])]);
	let t72: R<2> = R([vcltq_u32(t63[0], t71[0]), vcltq_u32(t63[1], t71[1])]);
	x3 = R([vsubq_u32(t63[0], t71[0]), vsubq_u32(t63[1], t71[1]), vsbcq_u32(t63[2], vdupq_n_u32(0), t72[0]), vsbcq_u32(t63[3], vdupq_n_u32(0), t72[1])]);
	let t73 = words2(R([x3[0], x3[1]]));
	let t74 = words2(R([x3[2], x3[3]]));
	let t75 = bits(&live);
	let t76 = t75.trailing_zeros() as usize % 8;
	let t77: [usize; 8] = if t75 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t75 >> 0 & 1 != 0 { 0 } else { t76 }; ((t74[j] as u64) << 32 | t73[j] as u64) as usize }, { let j = if t75 >> 1 & 1 != 0 { 1 } else { t76 }; ((t74[j] as u64) << 32 | t73[j] as u64) as usize }, { let j = if t75 >> 2 & 1 != 0 { 2 } else { t76 }; ((t74[j] as u64) << 32 | t73[j] as u64) as usize }, { let j = if t75 >> 3 & 1 != 0 { 3 } else { t76 }; ((t74[j] as u64) << 32 | t73[j] as u64) as usize }, { let j = if t75 >> 4 & 1 != 0 { 4 } else { t76 }; ((t74[j] as u64) << 32 | t73[j] as u64) as usize }, { let j = if t75 >> 5 & 1 != 0 { 5 } else { t76 }; ((t74[j] as u64) << 32 | t73[j] as u64) as usize }, { let j = if t75 >> 6 & 1 != 0 { 6 } else { t76 }; ((t74[j] as u64) << 32 | t73[j] as u64) as usize }, { let j = if t75 >> 7 & 1 != 0 { 7 } else { t76 }; ((t74[j] as u64) << 32 | t73[j] as u64) as usize }] };
	let t78: u64 = arg0 as usize as u64;
	let t79 = R([vdupq_n_u32(t78 as u32); 2]);
	let t80 = R([vdupq_n_u32((t78 >> 32) as u32); 2]);
	let t81: R<2> = R([vaddq_u32(t79[0], x1[0]), vaddq_u32(t79[1], x1[1])]);
	let t82: R<2> = R([vcltq_u32(t81[0], t79[0]), vcltq_u32(t81[1], t79[1])]);
	let t83: R<4> = R([t81[0], t81[1], vadcq_u32(t80[0], x1[2], t82[0]), vadcq_u32(t80[1], x1[3], t82[1])]);
	let t84: R<2> = R([vandq_u32(t83[0], t70[0]), vandq_u32(t83[1], t70[1])]);
	let t85 = R([vdupq_n_u32(8u32); 2]);
	x4 = R([vmulq_u32(t84[0], t85[0]), vmulq_u32(t84[1], t85[1])]);
	let mut t86 = Z4;
	{ let v = (t77[0] as *const u64).read_unaligned(); t86[0] = vsetq_lane_u32::<0>(v as u32, t86[0]); t86[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t86[2]); }
	{ let v = (t77[1] as *const u64).read_unaligned(); t86[0] = vsetq_lane_u32::<1>(v as u32, t86[0]); t86[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t86[2]); }
	{ let v = (t77[2] as *const u64).read_unaligned(); t86[0] = vsetq_lane_u32::<2>(v as u32, t86[0]); t86[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t86[2]); }
	{ let v = (t77[3] as *const u64).read_unaligned(); t86[0] = vsetq_lane_u32::<3>(v as u32, t86[0]); t86[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t86[2]); }
	{ let v = (t77[4] as *const u64).read_unaligned(); t86[1] = vsetq_lane_u32::<0>(v as u32, t86[1]); t86[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t86[3]); }
	{ let v = (t77[5] as *const u64).read_unaligned(); t86[1] = vsetq_lane_u32::<1>(v as u32, t86[1]); t86[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t86[3]); }
	{ let v = (t77[6] as *const u64).read_unaligned(); t86[1] = vsetq_lane_u32::<2>(v as u32, t86[1]); t86[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t86[3]); }
	{ let v = (t77[7] as *const u64).read_unaligned(); t86[1] = vsetq_lane_u32::<3>(v as u32, t86[1]); t86[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t86[3]); }
	let t87: R<2> = R([x4[0], x4[1]]);
	let t88: R<2> = R([vandq_u32(t87[0], vdupq_n_u32(63)), vandq_u32(t87[1], vdupq_n_u32(63))]);
	x5 = R([vorrq_u32(vshlq_u32(t86[0], vnegq_s32(vreinterpretq_s32_u32(t88[0]))), vshlq_u32(t86[2], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t88[0])))), vorrq_u32(vshlq_u32(t86[1], vnegq_s32(vreinterpretq_s32_u32(t88[1]))), vshlq_u32(t86[3], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t88[1])))), vshlq_u32(t86[2], vnegq_s32(vreinterpretq_s32_u32(t88[0]))), vshlq_u32(t86[3], vnegq_s32(vreinterpretq_s32_u32(t88[1])))]);
	let t89 = Z2;
	let t90: R<2> = R([vcneq_u32(x4[0], t89[0]), vcneq_u32(x4[1], t89[1])]);
	let t91 = R([vdupq_n_u32(x2.wrapping_mul(8u32)); 2]);
	let t92: R<2> = R([vaddq_u32(x4[0], t91[0]), vaddq_u32(x4[1], t91[1])]);
	let t93 = R([vdupq_n_u32(64u32); 2]);
	let t94: R<2> = R([vcgtq_u32(t92[0], t93[0]), vcgtq_u32(t92[1], t93[1])]);
	let t95: R<2> = R([vandq_u32(t90[0], t94[0]), vandq_u32(t90[1], t94[1])]);
	let mut t96 = Z4;
	let t97: R<2> = R([vandq_u32(live[0], t95[0]), vandq_u32(live[1], t95[1])]);
	let t98: R<2> = R([vbicq_u32(live[0], t95[0]), vbicq_u32(live[1], t95[1])]);
	{
		let t99: u64 = 1u64.wrapping_mul(8u64);
		let t100 = R([vdupq_n_u32(t99 as u32); 2]);
		let t101 = R([vdupq_n_u32((t99 >> 32) as u32); 2]);
		let t102: R<2> = R([vaddq_u32(x3[0], t100[0]), vaddq_u32(x3[1], t100[1])]);
		let t103: R<2> = R([vcltq_u32(t102[0], x3[0]), vcltq_u32(t102[1], x3[1])]);
		let t104: R<4> = R([t102[0], t102[1], vadcq_u32(x3[2], t101[0], t103[0]), vadcq_u32(x3[3], t101[1], t103[1])]);
		let t105: [usize; 8] = core::array::from_fn(|j| t77[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let mut t106 = Z4;
		{ let v = (t105[0] as *const u64).read_unaligned(); t106[0] = vsetq_lane_u32::<0>(v as u32, t106[0]); t106[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t106[2]); }
		{ let v = (t105[1] as *const u64).read_unaligned(); t106[0] = vsetq_lane_u32::<1>(v as u32, t106[0]); t106[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t106[2]); }
		{ let v = (t105[2] as *const u64).read_unaligned(); t106[0] = vsetq_lane_u32::<2>(v as u32, t106[0]); t106[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t106[2]); }
		{ let v = (t105[3] as *const u64).read_unaligned(); t106[0] = vsetq_lane_u32::<3>(v as u32, t106[0]); t106[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t106[2]); }
		{ let v = (t105[4] as *const u64).read_unaligned(); t106[1] = vsetq_lane_u32::<0>(v as u32, t106[1]); t106[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t106[3]); }
		{ let v = (t105[5] as *const u64).read_unaligned(); t106[1] = vsetq_lane_u32::<1>(v as u32, t106[1]); t106[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t106[3]); }
		{ let v = (t105[6] as *const u64).read_unaligned(); t106[1] = vsetq_lane_u32::<2>(v as u32, t106[1]); t106[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t106[3]); }
		{ let v = (t105[7] as *const u64).read_unaligned(); t106[1] = vsetq_lane_u32::<3>(v as u32, t106[1]); t106[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t106[3]); }
		let t107: R<2> = R([vsubq_u32(t93[0], x4[0]), vsubq_u32(t93[1], x4[1])]);
		let t108: R<2> = R([t107[0], t107[1]]);
		let t109: R<2> = R([vandq_u32(t108[0], vdupq_n_u32(63)), vandq_u32(t108[1], vdupq_n_u32(63))]);
		let t110: R<4> = R([vshlq_u32(t106[0], vreinterpretq_s32_u32(t109[0])), vshlq_u32(t106[1], vreinterpretq_s32_u32(t109[1])), vorrq_u32(vshlq_u32(t106[2], vreinterpretq_s32_u32(t109[0])), vshlq_u32(t106[0], vsubq_s32(vreinterpretq_s32_u32(t109[0]), vdupq_n_s32(32)))), vorrq_u32(vshlq_u32(t106[3], vreinterpretq_s32_u32(t109[1])), vshlq_u32(t106[1], vsubq_s32(vreinterpretq_s32_u32(t109[1]), vdupq_n_s32(32))))]);
		let t111: R<4> = R([vorrq_u32(x5[0], t110[0]), vorrq_u32(x5[1], t110[1]), vorrq_u32(x5[2], t110[2]), vorrq_u32(x5[3], t110[3])]);
		t96 = R([vbslq_u32(t97[0], t111[0], t96[0]), vbslq_u32(t97[1], t111[1], t96[1]), vbslq_u32(t97[0], t111[2], t96[2]), vbslq_u32(t97[1], t111[3], t96[3])]);
	}
	{
		t96 = R([vbslq_u32(t98[0], x5[0], t96[0]), vbslq_u32(t98[1], x5[1], t96[1]), vbslq_u32(t98[0], x5[2], t96[2]), vbslq_u32(t98[1], x5[3], t96[3])]);
	}
	res = t96;
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b28_r0al1s_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1b: *const u8, x1i: R<2>, x2: u32) -> R<4> {
	let mut x4 = Z2;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = vdupq_n_u32(maxv_on(&live, &x1i));
		let t1: R<2> = R([vbslq_u32(live[0], x1i[0], t0), vbslq_u32(live[1], x1i[1], t0)]);
		let mut t2 = Z4;
		let t3 = minv(&t1);
		if t3 == maxv(&t1) {
			let t4 = ((arg0.wrapping_add(x1b as usize) as *const u8).add(t3 as usize * 1) as *const u64).read_unaligned();
			t2 = R([vdupq_n_u32(t4 as u32), vdupq_n_u32(t4 as u32), vdupq_n_u32((t4 >> 32) as u32), vdupq_n_u32((t4 >> 32) as u32)]);
		} else {
			{ let v = ((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<0>(t1[0]) as usize * 1) as *const u64).read_unaligned(); t2[0] = vsetq_lane_u32::<0>(v as u32, t2[0]); t2[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t2[2]); }
			{ let v = ((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<1>(t1[0]) as usize * 1) as *const u64).read_unaligned(); t2[0] = vsetq_lane_u32::<1>(v as u32, t2[0]); t2[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t2[2]); }
			{ let v = ((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<2>(t1[0]) as usize * 1) as *const u64).read_unaligned(); t2[0] = vsetq_lane_u32::<2>(v as u32, t2[0]); t2[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t2[2]); }
			{ let v = ((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<3>(t1[0]) as usize * 1) as *const u64).read_unaligned(); t2[0] = vsetq_lane_u32::<3>(v as u32, t2[0]); t2[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t2[2]); }
			{ let v = ((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<0>(t1[1]) as usize * 1) as *const u64).read_unaligned(); t2[1] = vsetq_lane_u32::<0>(v as u32, t2[1]); t2[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t2[3]); }
			{ let v = ((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<1>(t1[1]) as usize * 1) as *const u64).read_unaligned(); t2[1] = vsetq_lane_u32::<1>(v as u32, t2[1]); t2[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t2[3]); }
			{ let v = ((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<2>(t1[1]) as usize * 1) as *const u64).read_unaligned(); t2[1] = vsetq_lane_u32::<2>(v as u32, t2[1]); t2[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t2[3]); }
			{ let v = ((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<3>(t1[1]) as usize * 1) as *const u64).read_unaligned(); t2[1] = vsetq_lane_u32::<3>(v as u32, t2[1]); t2[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t2[3]); }
		}
		res = t2;
		return res;
	}
	if ((x2) == (4u32)) {
		let t5 = vdupq_n_u32(maxv_on(&live, &x1i));
		let t6: R<2> = R([vbslq_u32(live[0], x1i[0], t5), vbslq_u32(live[1], x1i[1], t5)]);
		let mut t7 = Z2;
		let t8 = minv(&t6);
		if t8 == maxv(&t6) {
			t7 = R([vdupq_n_u32(((arg0.wrapping_add(x1b as usize) as *const u8).add(t8 as usize * 1) as *const u32).read_unaligned() as u32); 2]);
		} else {
			t7[0] = vsetq_lane_u32::<0>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<0>(t6[0]) as usize * 1) as *const u32).read_unaligned() as u32, t7[0]);
			t7[0] = vsetq_lane_u32::<1>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<1>(t6[0]) as usize * 1) as *const u32).read_unaligned() as u32, t7[0]);
			t7[0] = vsetq_lane_u32::<2>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<2>(t6[0]) as usize * 1) as *const u32).read_unaligned() as u32, t7[0]);
			t7[0] = vsetq_lane_u32::<3>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<3>(t6[0]) as usize * 1) as *const u32).read_unaligned() as u32, t7[0]);
			t7[1] = vsetq_lane_u32::<0>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<0>(t6[1]) as usize * 1) as *const u32).read_unaligned() as u32, t7[1]);
			t7[1] = vsetq_lane_u32::<1>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<1>(t6[1]) as usize * 1) as *const u32).read_unaligned() as u32, t7[1]);
			t7[1] = vsetq_lane_u32::<2>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<2>(t6[1]) as usize * 1) as *const u32).read_unaligned() as u32, t7[1]);
			t7[1] = vsetq_lane_u32::<3>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<3>(t6[1]) as usize * 1) as *const u32).read_unaligned() as u32, t7[1]);
		}
		res = R([t7[0], t7[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
		return res;
	}
	if ((x2) == (2u32)) {
		let t9 = vdupq_n_u32(maxv_on(&live, &x1i));
		let t10: R<2> = R([vbslq_u32(live[0], x1i[0], t9), vbslq_u32(live[1], x1i[1], t9)]);
		let mut t11 = Z2;
		let t12 = minv(&t10);
		if t12 == maxv(&t10) {
			t11 = R([vdupq_n_u32(((arg0.wrapping_add(x1b as usize) as *const u8).add(t12 as usize * 1) as *const u16).read_unaligned() as u32); 2]);
		} else {
			t11[0] = vsetq_lane_u32::<0>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<0>(t10[0]) as usize * 1) as *const u16).read_unaligned() as u32, t11[0]);
			t11[0] = vsetq_lane_u32::<1>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<1>(t10[0]) as usize * 1) as *const u16).read_unaligned() as u32, t11[0]);
			t11[0] = vsetq_lane_u32::<2>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<2>(t10[0]) as usize * 1) as *const u16).read_unaligned() as u32, t11[0]);
			t11[0] = vsetq_lane_u32::<3>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<3>(t10[0]) as usize * 1) as *const u16).read_unaligned() as u32, t11[0]);
			t11[1] = vsetq_lane_u32::<0>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<0>(t10[1]) as usize * 1) as *const u16).read_unaligned() as u32, t11[1]);
			t11[1] = vsetq_lane_u32::<1>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<1>(t10[1]) as usize * 1) as *const u16).read_unaligned() as u32, t11[1]);
			t11[1] = vsetq_lane_u32::<2>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<2>(t10[1]) as usize * 1) as *const u16).read_unaligned() as u32, t11[1]);
			t11[1] = vsetq_lane_u32::<3>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<3>(t10[1]) as usize * 1) as *const u16).read_unaligned() as u32, t11[1]);
		}
		res = R([t11[0], t11[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
		return res;
	}
	if ((x2) == (1u32)) {
		let t13 = vdupq_n_u32(maxv_on(&live, &x1i));
		let t14: R<2> = R([vbslq_u32(live[0], x1i[0], t13), vbslq_u32(live[1], x1i[1], t13)]);
		let mut t15 = Z2;
		let t16 = minv(&t14);
		if t16 == maxv(&t14) {
			t15 = R([vdupq_n_u32(((arg0.wrapping_add(x1b as usize) as *const u8).add(t16 as usize * 1) as *const u8).read_unaligned() as u32); 2]);
		} else {
			t15[0] = vsetq_lane_u32::<0>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<0>(t14[0]) as usize * 1) as *const u8).read_unaligned() as u32, t15[0]);
			t15[0] = vsetq_lane_u32::<1>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<1>(t14[0]) as usize * 1) as *const u8).read_unaligned() as u32, t15[0]);
			t15[0] = vsetq_lane_u32::<2>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<2>(t14[0]) as usize * 1) as *const u8).read_unaligned() as u32, t15[0]);
			t15[0] = vsetq_lane_u32::<3>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<3>(t14[0]) as usize * 1) as *const u8).read_unaligned() as u32, t15[0]);
			t15[1] = vsetq_lane_u32::<0>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<0>(t14[1]) as usize * 1) as *const u8).read_unaligned() as u32, t15[1]);
			t15[1] = vsetq_lane_u32::<1>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<1>(t14[1]) as usize * 1) as *const u8).read_unaligned() as u32, t15[1]);
			t15[1] = vsetq_lane_u32::<2>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<2>(t14[1]) as usize * 1) as *const u8).read_unaligned() as u32, t15[1]);
			t15[1] = vsetq_lane_u32::<3>(((arg0.wrapping_add(x1b as usize) as *const u8).add(vgetq_lane_u32::<3>(t14[1]) as usize * 1) as *const u8).read_unaligned() as u32, t15[1]);
		}
		res = R([t15[0], t15[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
		return res;
	}
	let t17: R<2> = R([x1i[0], x1i[1]]);
	let t18: u64 = x1b.wrapping_add((arg0 as usize as u64) as usize) as usize as u64;
	let t19 = R([vdupq_n_u32(t18 as u32); 2]);
	let t20 = R([vdupq_n_u32((t18 >> 32) as u32); 2]);
	let t21: R<2> = R([vaddq_u32(t19[0], t17[0]), vaddq_u32(t19[1], t17[1])]);
	let t22: R<2> = R([vcltq_u32(t21[0], t19[0]), vcltq_u32(t21[1], t19[1])]);
	let t23: R<4> = R([t21[0], t21[1], vadcq_u32(t20[0], vdupq_n_u32(0), t22[0]), vadcq_u32(t20[1], vdupq_n_u32(0), t22[1])]);
	let t24 = R([vdupq_n_u32(7u32); 2]);
	let t25: R<2> = R([vandq_u32(t23[0], t24[0]), vandq_u32(t23[1], t24[1])]);
	let t26: R<2> = R([x1i[0], x1i[1]]);
	let t27: u64 = arg0.wrapping_add(x1b as usize) as usize as u64;
	let t28 = R([vdupq_n_u32(t27 as u32); 2]);
	let t29 = R([vdupq_n_u32((t27 >> 32) as u32); 2]);
	let t30: R<2> = R([vaddq_u32(t28[0], t26[0]), vaddq_u32(t28[1], t26[1])]);
	let t31: R<2> = R([vcltq_u32(t30[0], t28[0]), vcltq_u32(t30[1], t28[1])]);
	let t32: R<4> = R([t30[0], t30[1], vadcq_u32(t29[0], vdupq_n_u32(0), t31[0]), vadcq_u32(t29[1], vdupq_n_u32(0), t31[1])]);
	let t33: R<2> = R([vcltq_u32(t32[0], t25[0]), vcltq_u32(t32[1], t25[1])]);
	x3 = R([vsubq_u32(t32[0], t25[0]), vsubq_u32(t32[1], t25[1]), vsbcq_u32(t32[2], vdupq_n_u32(0), t33[0]), vsbcq_u32(t32[3], vdupq_n_u32(0), t33[1])]);
	let t34 = words2(R([x3[0], x3[1]]));
	let t35 = words2(R([x3[2], x3[3]]));
	let t36 = bits(&live);
	let t37 = t36.trailing_zeros() as usize % 8;
	let t38: [usize; 8] = if t36 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t36 >> 0 & 1 != 0 { 0 } else { t37 }; ((t35[j] as u64) << 32 | t34[j] as u64) as usize }, { let j = if t36 >> 1 & 1 != 0 { 1 } else { t37 }; ((t35[j] as u64) << 32 | t34[j] as u64) as usize }, { let j = if t36 >> 2 & 1 != 0 { 2 } else { t37 }; ((t35[j] as u64) << 32 | t34[j] as u64) as usize }, { let j = if t36 >> 3 & 1 != 0 { 3 } else { t37 }; ((t35[j] as u64) << 32 | t34[j] as u64) as usize }, { let j = if t36 >> 4 & 1 != 0 { 4 } else { t37 }; ((t35[j] as u64) << 32 | t34[j] as u64) as usize }, { let j = if t36 >> 5 & 1 != 0 { 5 } else { t37 }; ((t35[j] as u64) << 32 | t34[j] as u64) as usize }, { let j = if t36 >> 6 & 1 != 0 { 6 } else { t37 }; ((t35[j] as u64) << 32 | t34[j] as u64) as usize }, { let j = if t36 >> 7 & 1 != 0 { 7 } else { t37 }; ((t35[j] as u64) << 32 | t34[j] as u64) as usize }] };
	let t39: R<2> = R([x1i[0], x1i[1]]);
	let t40: u64 = x1b.wrapping_add((arg0 as usize as u64) as usize) as usize as u64;
	let t41 = R([vdupq_n_u32(t40 as u32); 2]);
	let t42 = R([vdupq_n_u32((t40 >> 32) as u32); 2]);
	let t43: R<2> = R([vaddq_u32(t41[0], t39[0]), vaddq_u32(t41[1], t39[1])]);
	let t44: R<2> = R([vcltq_u32(t43[0], t41[0]), vcltq_u32(t43[1], t41[1])]);
	let t45: R<4> = R([t43[0], t43[1], vadcq_u32(t42[0], vdupq_n_u32(0), t44[0]), vadcq_u32(t42[1], vdupq_n_u32(0), t44[1])]);
	let t46: R<2> = R([vandq_u32(t45[0], t24[0]), vandq_u32(t45[1], t24[1])]);
	let t47 = R([vdupq_n_u32(8u32); 2]);
	x4 = R([vmulq_u32(t46[0], t47[0]), vmulq_u32(t46[1], t47[1])]);
	let mut t48 = Z4;
	{ let v = (t38[0] as *const u64).read_unaligned(); t48[0] = vsetq_lane_u32::<0>(v as u32, t48[0]); t48[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t48[2]); }
	{ let v = (t38[1] as *const u64).read_unaligned(); t48[0] = vsetq_lane_u32::<1>(v as u32, t48[0]); t48[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t48[2]); }
	{ let v = (t38[2] as *const u64).read_unaligned(); t48[0] = vsetq_lane_u32::<2>(v as u32, t48[0]); t48[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t48[2]); }
	{ let v = (t38[3] as *const u64).read_unaligned(); t48[0] = vsetq_lane_u32::<3>(v as u32, t48[0]); t48[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t48[2]); }
	{ let v = (t38[4] as *const u64).read_unaligned(); t48[1] = vsetq_lane_u32::<0>(v as u32, t48[1]); t48[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t48[3]); }
	{ let v = (t38[5] as *const u64).read_unaligned(); t48[1] = vsetq_lane_u32::<1>(v as u32, t48[1]); t48[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t48[3]); }
	{ let v = (t38[6] as *const u64).read_unaligned(); t48[1] = vsetq_lane_u32::<2>(v as u32, t48[1]); t48[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t48[3]); }
	{ let v = (t38[7] as *const u64).read_unaligned(); t48[1] = vsetq_lane_u32::<3>(v as u32, t48[1]); t48[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t48[3]); }
	let t49: R<2> = R([x4[0], x4[1]]);
	let t50: R<2> = R([vandq_u32(t49[0], vdupq_n_u32(63)), vandq_u32(t49[1], vdupq_n_u32(63))]);
	x5 = R([vorrq_u32(vshlq_u32(t48[0], vnegq_s32(vreinterpretq_s32_u32(t50[0]))), vshlq_u32(t48[2], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t50[0])))), vorrq_u32(vshlq_u32(t48[1], vnegq_s32(vreinterpretq_s32_u32(t50[1]))), vshlq_u32(t48[3], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t50[1])))), vshlq_u32(t48[2], vnegq_s32(vreinterpretq_s32_u32(t50[0]))), vshlq_u32(t48[3], vnegq_s32(vreinterpretq_s32_u32(t50[1])))]);
	let t51 = Z2;
	let t52: R<2> = R([vcneq_u32(x4[0], t51[0]), vcneq_u32(x4[1], t51[1])]);
	let t53 = R([vdupq_n_u32(x2.wrapping_mul(8u32)); 2]);
	let t54: R<2> = R([vaddq_u32(x4[0], t53[0]), vaddq_u32(x4[1], t53[1])]);
	let t55 = R([vdupq_n_u32(64u32); 2]);
	let t56: R<2> = R([vcgtq_u32(t54[0], t55[0]), vcgtq_u32(t54[1], t55[1])]);
	let t57: R<2> = R([vandq_u32(t52[0], t56[0]), vandq_u32(t52[1], t56[1])]);
	let mut t58 = Z4;
	let t59: R<2> = R([vandq_u32(live[0], t57[0]), vandq_u32(live[1], t57[1])]);
	let t60: R<2> = R([vbicq_u32(live[0], t57[0]), vbicq_u32(live[1], t57[1])]);
	{
		let t61: u64 = 1u64.wrapping_mul(8u64);
		let t62 = R([vdupq_n_u32(t61 as u32); 2]);
		let t63 = R([vdupq_n_u32((t61 >> 32) as u32); 2]);
		let t64: R<2> = R([vaddq_u32(x3[0], t62[0]), vaddq_u32(x3[1], t62[1])]);
		let t65: R<2> = R([vcltq_u32(t64[0], x3[0]), vcltq_u32(t64[1], x3[1])]);
		let t66: R<4> = R([t64[0], t64[1], vadcq_u32(x3[2], t63[0], t65[0]), vadcq_u32(x3[3], t63[1], t65[1])]);
		let t67: [usize; 8] = core::array::from_fn(|j| t38[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let mut t68 = Z4;
		{ let v = (t67[0] as *const u64).read_unaligned(); t68[0] = vsetq_lane_u32::<0>(v as u32, t68[0]); t68[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t68[2]); }
		{ let v = (t67[1] as *const u64).read_unaligned(); t68[0] = vsetq_lane_u32::<1>(v as u32, t68[0]); t68[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t68[2]); }
		{ let v = (t67[2] as *const u64).read_unaligned(); t68[0] = vsetq_lane_u32::<2>(v as u32, t68[0]); t68[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t68[2]); }
		{ let v = (t67[3] as *const u64).read_unaligned(); t68[0] = vsetq_lane_u32::<3>(v as u32, t68[0]); t68[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t68[2]); }
		{ let v = (t67[4] as *const u64).read_unaligned(); t68[1] = vsetq_lane_u32::<0>(v as u32, t68[1]); t68[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t68[3]); }
		{ let v = (t67[5] as *const u64).read_unaligned(); t68[1] = vsetq_lane_u32::<1>(v as u32, t68[1]); t68[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t68[3]); }
		{ let v = (t67[6] as *const u64).read_unaligned(); t68[1] = vsetq_lane_u32::<2>(v as u32, t68[1]); t68[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t68[3]); }
		{ let v = (t67[7] as *const u64).read_unaligned(); t68[1] = vsetq_lane_u32::<3>(v as u32, t68[1]); t68[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t68[3]); }
		let t69: R<2> = R([vsubq_u32(t55[0], x4[0]), vsubq_u32(t55[1], x4[1])]);
		let t70: R<2> = R([t69[0], t69[1]]);
		let t71: R<2> = R([vandq_u32(t70[0], vdupq_n_u32(63)), vandq_u32(t70[1], vdupq_n_u32(63))]);
		let t72: R<4> = R([vshlq_u32(t68[0], vreinterpretq_s32_u32(t71[0])), vshlq_u32(t68[1], vreinterpretq_s32_u32(t71[1])), vorrq_u32(vshlq_u32(t68[2], vreinterpretq_s32_u32(t71[0])), vshlq_u32(t68[0], vsubq_s32(vreinterpretq_s32_u32(t71[0]), vdupq_n_s32(32)))), vorrq_u32(vshlq_u32(t68[3], vreinterpretq_s32_u32(t71[1])), vshlq_u32(t68[1], vsubq_s32(vreinterpretq_s32_u32(t71[1]), vdupq_n_s32(32))))]);
		let t73: R<4> = R([vorrq_u32(x5[0], t72[0]), vorrq_u32(x5[1], t72[1]), vorrq_u32(x5[2], t72[2]), vorrq_u32(x5[3], t72[3])]);
		t58 = R([vbslq_u32(t59[0], t73[0], t58[0]), vbslq_u32(t59[1], t73[1], t58[1]), vbslq_u32(t59[0], t73[2], t58[2]), vbslq_u32(t59[1], t73[3], t58[3])]);
	}
	{
		t58 = R([vbslq_u32(t60[0], x5[0], t58[0]), vbslq_u32(t60[1], x5[1], t58[1]), vbslq_u32(t60[0], x5[2], t58[2]), vbslq_u32(t60[1], x5[3], t58[3])]);
	}
	res = t58;
	return res;
}

/// `ukl_mask64`.
#[inline(always)]
unsafe fn b29_s_p(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u64 {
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
unsafe fn b29_s_f(l: &Launch, lid0: u32, x0: u32) -> u64 {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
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
unsafe fn b30_r0sss_f(l: &Launch, lid0: u32, arg0: *const u8, x1: u32, x2: u32, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res: u64 = 0;
	x4 = b28_r0ss_f(l, lid0, arg0, (x1 as u64).wrapping_add(x2 as u64), x3);
	let t0: u64;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = b29_s_f(l, lid0, 8u32.wrapping_mul(x3));
		t0 = x4 & t1;
	}
	res = t0;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b30_r0sls_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: R<2>, x3: u32) -> R<4> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	x4 = b28_r0al1s_p(l, lid0, live, arg0, (x1 as u64) as usize as *const u8, x2, x3);
	let t0: R<4>;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = b29_s_p(l, lid0, live, 8u32.wrapping_mul(x3));
		let t2: u64 = t1;
		let t3 = R([vdupq_n_u32(t2 as u32); 2]);
		let t4 = R([vdupq_n_u32((t2 >> 32) as u32); 2]);
		t0 = R([vandq_u32(x4[0], t3[0]), vandq_u32(x4[1], t3[1]), vandq_u32(x4[2], t4[0]), vandq_u32(x4[3], t4[1])]);
	}
	res = t0;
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
	let mut t1083: bool = !arg6.is_null();
	if t1083 {
		let mut t1084: bool = l.group[0] >= (arg6.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t1084 {
			t1084 = l.group[1] >= (arg6.wrapping_add((x7.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t1085: bool = t1084;
		if !t1085 {
			t1085 = l.group[2] >= (arg6.wrapping_add((x7.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t1083 = t1085;
	}
	if t1083 {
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
		let t1086: R<2> = R([vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[0].as_ptr())), vdupq_n_u32(n)), vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[1].as_ptr())), vdupq_n_u32(n))]);
		let mut live = t1086;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2r3r4sgu3_p(l, lid0, live, arg0, arg1, arg2, arg3, arg4, x5, lid0);
		}
	}
}
