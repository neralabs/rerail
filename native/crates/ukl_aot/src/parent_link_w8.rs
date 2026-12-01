//! `parent_link` at 8 lanes (2 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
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

/// `parent_link_inner`.
#[inline(always)]
unsafe fn b0_r0r1sg_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, x2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x5: u32 = 0;
	let [mut x4, mut x6] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
	let t1 = R([vdupq_n_u32((x2 as *const u32).read_unaligned()); 2]);
	let t2: R<2> = R([vcgeq_u32(t0[0], t1[0]), vcgeq_u32(t0[1], t1[1])]);
	let t3: R<2> = R([vandq_u32(live[0], t2[0]), vandq_u32(live[1], t2[1])]);
	{
		live = R([vbicq_u32(live[0], t3[0]), vbicq_u32(live[1], t3[1])]);
	}
	if any(&live) {
		let mut t4: R<2>;
		if all(&live) {
			let t5 = (arg0 as *const u32).add(gid0 as usize);
			t4 = R([vld1q_u32(t5.add(0)), vld1q_u32(t5.add(4))]);
		} else {
			let t6 = vdupq_n_u32(maxv_on(&live, &t0));
			let t7: R<2> = R([vbslq_u32(live[0], t0[0], t6), vbslq_u32(live[1], t0[1], t6)]);
			let t8 = arg0 as *const u32;
			let mut t9 = Z2;
			t9[0] = vld1q_lane_u32::<0>(t8.add(vgetq_lane_u32::<0>(t7[0]) as usize), t9[0]);
			t9[0] = vld1q_lane_u32::<1>(t8.add(vgetq_lane_u32::<1>(t7[0]) as usize), t9[0]);
			t9[0] = vld1q_lane_u32::<2>(t8.add(vgetq_lane_u32::<2>(t7[0]) as usize), t9[0]);
			t9[0] = vld1q_lane_u32::<3>(t8.add(vgetq_lane_u32::<3>(t7[0]) as usize), t9[0]);
			t9[1] = vld1q_lane_u32::<0>(t8.add(vgetq_lane_u32::<0>(t7[1]) as usize), t9[1]);
			t9[1] = vld1q_lane_u32::<1>(t8.add(vgetq_lane_u32::<1>(t7[1]) as usize), t9[1]);
			t9[1] = vld1q_lane_u32::<2>(t8.add(vgetq_lane_u32::<2>(t7[1]) as usize), t9[1]);
			t9[1] = vld1q_lane_u32::<3>(t8.add(vgetq_lane_u32::<3>(t7[1]) as usize), t9[1]);
			t4 = t9;
		}
		x4 = t4;
		x5 = 0u32;
		let mut t10 = live;
		loop {
			// Lanes part: each its own rounds.
			let t11 = R([vdupq_n_u32(4294967295u32); 2]);
			let t12: R<2> = R([vcneq_u32(x4[0], t11[0]), vcneq_u32(x4[1], t11[1])]);
			let t13: R<2> = R([vandq_u32(vdupq_n_u32(if x5 < 7u32 { u32::MAX } else { 0 }), t12[0]), vandq_u32(vdupq_n_u32(if x5 < 7u32 { u32::MAX } else { 0 }), t12[1])]);
			let t14 = R([vdupq_n_u32(2147483648u32); 2]);
			let t15: R<2> = R([vandq_u32(x4[0], t14[0]), vandq_u32(x4[1], t14[1])]);
			let t16 = Z2;
			let t17: R<2> = R([vcneq_u32(t15[0], t16[0]), vcneq_u32(t15[1], t16[1])]);
			let t18: R<2> = R([vandq_u32(t13[0], t17[0]), vandq_u32(t13[1], t17[1])]);
			t10 = R([vandq_u32(t10[0], t18[0]), vandq_u32(t10[1], t18[1])]);
			if !any(&t10) { break; }
			let t19 = bits(&t10);
			if t19.count_ones() <= 2 {
				let mut t20 = t19;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = words2(x4);
					let mut x4_j: u32 = t21[j];
					let mut x5_j: u32 = x5;
					loop {
						let mut t22: bool = x5_j < 7u32;
						if t22 {
							t22 = x4_j != 4294967295u32;
						}
						let mut t23: bool = t22;
						if t23 {
							t23 = (x4_j & 2147483648u32) != 0u32;
						}
						if !t23 { break; }
						x4_j = (arg0.wrapping_add(((x4_j & 2147483647u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						let t24 = x5_j;
						x5_j = x5_j.wrapping_add(1u32);
					}
					let mut t25 = words2(x4);
					t25[j] = x4_j as u32;
					x4 = regs2(t25);
				}
				break;
			}
			let t26 = R([vdupq_n_u32(2147483647u32); 2]);
			let t27: R<2> = R([vandq_u32(x4[0], t26[0]), vandq_u32(x4[1], t26[1])]);
			let t28 = vdupq_n_u32(maxv_on(&t10, &t27));
			let t29: R<2> = R([vbslq_u32(t10[0], t27[0], t28), vbslq_u32(t10[1], t27[1], t28)]);
			let t30 = arg0 as *const u32;
			let mut t31 = Z2;
			t31[0] = vld1q_lane_u32::<0>(t30.add(vgetq_lane_u32::<0>(t29[0]) as usize), t31[0]);
			t31[0] = vld1q_lane_u32::<1>(t30.add(vgetq_lane_u32::<1>(t29[0]) as usize), t31[0]);
			t31[0] = vld1q_lane_u32::<2>(t30.add(vgetq_lane_u32::<2>(t29[0]) as usize), t31[0]);
			t31[0] = vld1q_lane_u32::<3>(t30.add(vgetq_lane_u32::<3>(t29[0]) as usize), t31[0]);
			t31[1] = vld1q_lane_u32::<0>(t30.add(vgetq_lane_u32::<0>(t29[1]) as usize), t31[1]);
			t31[1] = vld1q_lane_u32::<1>(t30.add(vgetq_lane_u32::<1>(t29[1]) as usize), t31[1]);
			t31[1] = vld1q_lane_u32::<2>(t30.add(vgetq_lane_u32::<2>(t29[1]) as usize), t31[1]);
			t31[1] = vld1q_lane_u32::<3>(t30.add(vgetq_lane_u32::<3>(t29[1]) as usize), t31[1]);
			x4 = R([vbslq_u32(t10[0], t31[0], x4[0]), vbslq_u32(t10[1], t31[1], x4[1])]);
			let t32: R<2> = R([vandq_u32(t10[0], live[0]), vandq_u32(t10[1], live[1])]);
			let t33 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		let t34 = R([vdupq_n_u32(4294967295u32); 2]);
		let t35: R<2> = R([vcneq_u32(x4[0], t34[0]), vcneq_u32(x4[1], t34[1])]);
		let t36 = R([vdupq_n_u32(2147483648u32); 2]);
		let t37: R<2> = R([vandq_u32(x4[0], t36[0]), vandq_u32(x4[1], t36[1])]);
		let t38 = Z2;
		let t39: R<2> = R([vcneq_u32(t37[0], t38[0]), vcneq_u32(t37[1], t38[1])]);
		x6 = R([vandq_u32(t35[0], t39[0]), vandq_u32(t35[1], t39[1])]);
		let mut t40 = Z2;
		let t41: R<2> = R([vandq_u32(live[0], x6[0]), vandq_u32(live[1], x6[1])]);
		let t42: R<2> = R([vbicq_u32(live[0], x6[0]), vbicq_u32(live[1], x6[1])]);
		{
			t40 = R([vbslq_u32(t41[0], t34[0], t40[0]), vbslq_u32(t41[1], t34[1], t40[1])]);
		}
		{
			t40 = R([vbslq_u32(t42[0], x4[0], t40[0]), vbslq_u32(t42[1], x4[1], t40[1])]);
		}
		let t43 = (arg1 as *mut u32).add(gid0 as usize);
		if all(&live) {
			vst1q_u32(t43.add(0), t40[0]);
			vst1q_u32(t43.add(4), t40[1]);
		} else {
			let mut t44w = 0u32;
			let t44 = core::hint::black_box(&raw mut t44w);
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t43.add(0), t44).write(vgetq_lane_u32::<0>(t40[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t43.add(1), t44).write(vgetq_lane_u32::<1>(t40[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t43.add(2), t44).write(vgetq_lane_u32::<2>(t40[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t43.add(3), t44).write(vgetq_lane_u32::<3>(t40[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t43.add(4), t44).write(vgetq_lane_u32::<0>(t40[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t43.add(5), t44).write(vgetq_lane_u32::<1>(t40[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t43.add(6), t44).write(vgetq_lane_u32::<2>(t40[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t43.add(7), t44).write(vgetq_lane_u32::<3>(t40[1]));
		}
		let t45: R<2> = R([vandq_u32(live[0], x6[0]), vandq_u32(live[1], x6[1])]);
		{
			let t46: R<2> = R([vaddq_u32(vdupq_n_u32(gid0.wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0.wrapping_add(1u32)), vld1q_u32(LANE[1].as_ptr()))]);
			let t47 = bits(&t45);
			if t47 != 0 {
			    let j = 31 - t47.leading_zeros() as usize;
			    (arg1.wrapping_add(((x2 as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t46)[j]);
			}
		}
	}
}

/// `parent_link_inner`.
#[inline(always)]
unsafe fn b0_r0r1sg_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x5: u32 = 0;
	let [mut x4, mut x6] = [Z2; 2];
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	if ((gid0) as u64 + 7) < (((x2 as *const u32).read_unaligned()) as u64) {
		let t0 = (arg0 as *const u32).add(gid0 as usize);
		x4 = R([vld1q_u32(t0.add(0)), vld1q_u32(t0.add(4))]);
		x5 = 0u32;
		let mut t1 = live;
		loop {
			// Lanes part: each its own rounds.
			let t2 = R([vdupq_n_u32(4294967295u32); 2]);
			let t3: R<2> = R([vcneq_u32(x4[0], t2[0]), vcneq_u32(x4[1], t2[1])]);
			let t4: R<2> = R([vandq_u32(vdupq_n_u32(if x5 < 7u32 { u32::MAX } else { 0 }), t3[0]), vandq_u32(vdupq_n_u32(if x5 < 7u32 { u32::MAX } else { 0 }), t3[1])]);
			let t5 = R([vdupq_n_u32(2147483648u32); 2]);
			let t6: R<2> = R([vandq_u32(x4[0], t5[0]), vandq_u32(x4[1], t5[1])]);
			let t7 = Z2;
			let t8: R<2> = R([vcneq_u32(t6[0], t7[0]), vcneq_u32(t6[1], t7[1])]);
			let t9: R<2> = R([vandq_u32(t4[0], t8[0]), vandq_u32(t4[1], t8[1])]);
			t1 = R([vandq_u32(t1[0], t9[0]), vandq_u32(t1[1], t9[1])]);
			if !any(&t1) { break; }
			let t10 = bits(&t1);
			if t10.count_ones() <= 2 {
				let mut t11 = t10;
				while t11 != 0 {
					let j = t11.trailing_zeros() as usize;
					t11 &= t11 - 1;
					let t12 = words2(x4);
					let mut x4_j: u32 = t12[j];
					let mut x5_j: u32 = x5;
					loop {
						let mut t13: bool = x5_j < 7u32;
						if t13 {
							t13 = x4_j != 4294967295u32;
						}
						let mut t14: bool = t13;
						if t14 {
							t14 = (x4_j & 2147483648u32) != 0u32;
						}
						if !t14 { break; }
						x4_j = (arg0.wrapping_add(((x4_j & 2147483647u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						let t15 = x5_j;
						x5_j = x5_j.wrapping_add(1u32);
					}
					let mut t16 = words2(x4);
					t16[j] = x4_j as u32;
					x4 = regs2(t16);
				}
				break;
			}
			let t17 = R([vdupq_n_u32(2147483647u32); 2]);
			let t18: R<2> = R([vandq_u32(x4[0], t17[0]), vandq_u32(x4[1], t17[1])]);
			let t19: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
			let t20: R<2> = R([vbslq_u32(t1[0], t18[0], t19[0]), vbslq_u32(t1[1], t18[1], t19[1])]);
			let t21 = arg0 as *const u32;
			let mut t22 = Z2;
			t22[0] = vld1q_lane_u32::<0>(t21.add(vgetq_lane_u32::<0>(t20[0]) as usize), t22[0]);
			t22[0] = vld1q_lane_u32::<1>(t21.add(vgetq_lane_u32::<1>(t20[0]) as usize), t22[0]);
			t22[0] = vld1q_lane_u32::<2>(t21.add(vgetq_lane_u32::<2>(t20[0]) as usize), t22[0]);
			t22[0] = vld1q_lane_u32::<3>(t21.add(vgetq_lane_u32::<3>(t20[0]) as usize), t22[0]);
			t22[1] = vld1q_lane_u32::<0>(t21.add(vgetq_lane_u32::<0>(t20[1]) as usize), t22[1]);
			t22[1] = vld1q_lane_u32::<1>(t21.add(vgetq_lane_u32::<1>(t20[1]) as usize), t22[1]);
			t22[1] = vld1q_lane_u32::<2>(t21.add(vgetq_lane_u32::<2>(t20[1]) as usize), t22[1]);
			t22[1] = vld1q_lane_u32::<3>(t21.add(vgetq_lane_u32::<3>(t20[1]) as usize), t22[1]);
			x4 = R([vbslq_u32(t1[0], t22[0], x4[0]), vbslq_u32(t1[1], t22[1], x4[1])]);
			let t23: R<2> = R([vandq_u32(t1[0], live[0]), vandq_u32(t1[1], live[1])]);
			let t24 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		let t25 = R([vdupq_n_u32(4294967295u32); 2]);
		let t26: R<2> = R([vcneq_u32(x4[0], t25[0]), vcneq_u32(x4[1], t25[1])]);
		let t27 = R([vdupq_n_u32(2147483648u32); 2]);
		let t28: R<2> = R([vandq_u32(x4[0], t27[0]), vandq_u32(x4[1], t27[1])]);
		let t29 = Z2;
		let t30: R<2> = R([vcneq_u32(t28[0], t29[0]), vcneq_u32(t28[1], t29[1])]);
		x6 = R([vandq_u32(t26[0], t30[0]), vandq_u32(t26[1], t30[1])]);
		let mut t31 = Z2;
		let t32: R<2> = R([vmvnq_u32(x6[0]), vmvnq_u32(x6[1])]);
		{
			t31 = R([vbslq_u32(x6[0], t25[0], t31[0]), vbslq_u32(x6[1], t25[1], t31[1])]);
		}
		{
			t31 = R([vbslq_u32(t32[0], x4[0], t31[0]), vbslq_u32(t32[1], x4[1], t31[1])]);
		}
		let t33 = (arg1 as *mut u32).add(gid0 as usize);
		vst1q_u32(t33.add(0), t31[0]);
		vst1q_u32(t33.add(4), t31[1]);
		{
			let t34: R<2> = R([vaddq_u32(vdupq_n_u32(gid0.wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0.wrapping_add(1u32)), vld1q_u32(LANE[1].as_ptr()))]);
			let t35 = bits(&x6);
			if t35 != 0 {
			    let j = 31 - t35.leading_zeros() as usize;
			    (arg1.wrapping_add(((x2 as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t34)[j]);
			}
		}
	} else if (((gid0) as u64 + 7) <= u32::MAX as u64 && ((gid0) as u64) >= (((x2 as *const u32).read_unaligned()) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t36: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t37 = R([vdupq_n_u32((x2 as *const u32).read_unaligned()); 2]);
		let t38: R<2> = R([vcgeq_u32(t36[0], t37[0]), vcgeq_u32(t36[1], t37[1])]);
		let t39: R<2> = R([vandq_u32(live[0], t38[0]), vandq_u32(live[1], t38[1])]);
		{
			live = R([vbicq_u32(live[0], t39[0]), vbicq_u32(live[1], t39[1])]);
		}
		if any(&live) {
			let mut t40: R<2>;
			if all(&live) {
				let t41 = (arg0 as *const u32).add(gid0 as usize);
				t40 = R([vld1q_u32(t41.add(0)), vld1q_u32(t41.add(4))]);
			} else {
				let t42 = vdupq_n_u32(maxv_on(&live, &t36));
				let t43: R<2> = R([vbslq_u32(live[0], t36[0], t42), vbslq_u32(live[1], t36[1], t42)]);
				let t44 = arg0 as *const u32;
				let mut t45 = Z2;
				t45[0] = vld1q_lane_u32::<0>(t44.add(vgetq_lane_u32::<0>(t43[0]) as usize), t45[0]);
				t45[0] = vld1q_lane_u32::<1>(t44.add(vgetq_lane_u32::<1>(t43[0]) as usize), t45[0]);
				t45[0] = vld1q_lane_u32::<2>(t44.add(vgetq_lane_u32::<2>(t43[0]) as usize), t45[0]);
				t45[0] = vld1q_lane_u32::<3>(t44.add(vgetq_lane_u32::<3>(t43[0]) as usize), t45[0]);
				t45[1] = vld1q_lane_u32::<0>(t44.add(vgetq_lane_u32::<0>(t43[1]) as usize), t45[1]);
				t45[1] = vld1q_lane_u32::<1>(t44.add(vgetq_lane_u32::<1>(t43[1]) as usize), t45[1]);
				t45[1] = vld1q_lane_u32::<2>(t44.add(vgetq_lane_u32::<2>(t43[1]) as usize), t45[1]);
				t45[1] = vld1q_lane_u32::<3>(t44.add(vgetq_lane_u32::<3>(t43[1]) as usize), t45[1]);
				t40 = t45;
			}
			x4 = t40;
			x5 = 0u32;
			let mut t46 = live;
			loop {
				// Lanes part: each its own rounds.
				let t47 = R([vdupq_n_u32(4294967295u32); 2]);
				let t48: R<2> = R([vcneq_u32(x4[0], t47[0]), vcneq_u32(x4[1], t47[1])]);
				let t49: R<2> = R([vandq_u32(vdupq_n_u32(if x5 < 7u32 { u32::MAX } else { 0 }), t48[0]), vandq_u32(vdupq_n_u32(if x5 < 7u32 { u32::MAX } else { 0 }), t48[1])]);
				let t50 = R([vdupq_n_u32(2147483648u32); 2]);
				let t51: R<2> = R([vandq_u32(x4[0], t50[0]), vandq_u32(x4[1], t50[1])]);
				let t52 = Z2;
				let t53: R<2> = R([vcneq_u32(t51[0], t52[0]), vcneq_u32(t51[1], t52[1])]);
				let t54: R<2> = R([vandq_u32(t49[0], t53[0]), vandq_u32(t49[1], t53[1])]);
				t46 = R([vandq_u32(t46[0], t54[0]), vandq_u32(t46[1], t54[1])]);
				if !any(&t46) { break; }
				let t55 = bits(&t46);
				if t55.count_ones() <= 2 {
					let mut t56 = t55;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = words2(x4);
						let mut x4_j: u32 = t57[j];
						let mut x5_j: u32 = x5;
						loop {
							let mut t58: bool = x5_j < 7u32;
							if t58 {
								t58 = x4_j != 4294967295u32;
							}
							let mut t59: bool = t58;
							if t59 {
								t59 = (x4_j & 2147483648u32) != 0u32;
							}
							if !t59 { break; }
							x4_j = (arg0.wrapping_add(((x4_j & 2147483647u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t60 = x5_j;
							x5_j = x5_j.wrapping_add(1u32);
						}
						let mut t61 = words2(x4);
						t61[j] = x4_j as u32;
						x4 = regs2(t61);
					}
					break;
				}
				let t62 = R([vdupq_n_u32(2147483647u32); 2]);
				let t63: R<2> = R([vandq_u32(x4[0], t62[0]), vandq_u32(x4[1], t62[1])]);
				let t64 = vdupq_n_u32(maxv_on(&t46, &t63));
				let t65: R<2> = R([vbslq_u32(t46[0], t63[0], t64), vbslq_u32(t46[1], t63[1], t64)]);
				let t66 = arg0 as *const u32;
				let mut t67 = Z2;
				t67[0] = vld1q_lane_u32::<0>(t66.add(vgetq_lane_u32::<0>(t65[0]) as usize), t67[0]);
				t67[0] = vld1q_lane_u32::<1>(t66.add(vgetq_lane_u32::<1>(t65[0]) as usize), t67[0]);
				t67[0] = vld1q_lane_u32::<2>(t66.add(vgetq_lane_u32::<2>(t65[0]) as usize), t67[0]);
				t67[0] = vld1q_lane_u32::<3>(t66.add(vgetq_lane_u32::<3>(t65[0]) as usize), t67[0]);
				t67[1] = vld1q_lane_u32::<0>(t66.add(vgetq_lane_u32::<0>(t65[1]) as usize), t67[1]);
				t67[1] = vld1q_lane_u32::<1>(t66.add(vgetq_lane_u32::<1>(t65[1]) as usize), t67[1]);
				t67[1] = vld1q_lane_u32::<2>(t66.add(vgetq_lane_u32::<2>(t65[1]) as usize), t67[1]);
				t67[1] = vld1q_lane_u32::<3>(t66.add(vgetq_lane_u32::<3>(t65[1]) as usize), t67[1]);
				x4 = R([vbslq_u32(t46[0], t67[0], x4[0]), vbslq_u32(t46[1], t67[1], x4[1])]);
				let t68: R<2> = R([vandq_u32(t46[0], live[0]), vandq_u32(t46[1], live[1])]);
				let t69 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			let t70 = R([vdupq_n_u32(4294967295u32); 2]);
			let t71: R<2> = R([vcneq_u32(x4[0], t70[0]), vcneq_u32(x4[1], t70[1])]);
			let t72 = R([vdupq_n_u32(2147483648u32); 2]);
			let t73: R<2> = R([vandq_u32(x4[0], t72[0]), vandq_u32(x4[1], t72[1])]);
			let t74 = Z2;
			let t75: R<2> = R([vcneq_u32(t73[0], t74[0]), vcneq_u32(t73[1], t74[1])]);
			x6 = R([vandq_u32(t71[0], t75[0]), vandq_u32(t71[1], t75[1])]);
			let mut t76 = Z2;
			let t77: R<2> = R([vandq_u32(live[0], x6[0]), vandq_u32(live[1], x6[1])]);
			let t78: R<2> = R([vbicq_u32(live[0], x6[0]), vbicq_u32(live[1], x6[1])]);
			{
				t76 = R([vbslq_u32(t77[0], t70[0], t76[0]), vbslq_u32(t77[1], t70[1], t76[1])]);
			}
			{
				t76 = R([vbslq_u32(t78[0], x4[0], t76[0]), vbslq_u32(t78[1], x4[1], t76[1])]);
			}
			let t79 = (arg1 as *mut u32).add(gid0 as usize);
			if all(&live) {
				vst1q_u32(t79.add(0), t76[0]);
				vst1q_u32(t79.add(4), t76[1]);
			} else {
				let mut t80w = 0u32;
				let t80 = core::hint::black_box(&raw mut t80w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t79.add(0), t80).write(vgetq_lane_u32::<0>(t76[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t79.add(1), t80).write(vgetq_lane_u32::<1>(t76[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t79.add(2), t80).write(vgetq_lane_u32::<2>(t76[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t79.add(3), t80).write(vgetq_lane_u32::<3>(t76[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t79.add(4), t80).write(vgetq_lane_u32::<0>(t76[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t79.add(5), t80).write(vgetq_lane_u32::<1>(t76[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t79.add(6), t80).write(vgetq_lane_u32::<2>(t76[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t79.add(7), t80).write(vgetq_lane_u32::<3>(t76[1]));
			}
			let t81: R<2> = R([vandq_u32(live[0], x6[0]), vandq_u32(live[1], x6[1])]);
			{
				let t82: R<2> = R([vaddq_u32(vdupq_n_u32(gid0.wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0.wrapping_add(1u32)), vld1q_u32(LANE[1].as_ptr()))]);
				let t83 = bits(&t81);
				if t83 != 0 {
				    let j = 31 - t83.leading_zeros() as usize;
				    (arg1.wrapping_add(((x2 as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t82)[j]);
				}
			}
		}
	}
}

/// The group `l.group`'s threads, 8 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn parent_link_w8(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let x2: *const u8 = *argv.add(2);
	let arg3: *const u8 = (*argv.add(3) as *const *const u8).read_unaligned();
	let x4: u32 = (*argv.add(4) as *const u32).read_unaligned();
	let mut t182: bool = !arg3.is_null();
	if t182 {
		let mut t183: bool = l.group[0] >= (arg3.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t183 {
			t183 = l.group[1] >= (arg3.wrapping_add((x4.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t184: bool = t183;
		if !t184 {
			t184 = l.group[2] >= (arg3.wrapping_add((x4.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t182 = t184;
	}
	if t182 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 8 <= n {
		let mut live = R([vdupq_n_u32(u32::MAX); 2]);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1sg_f(l, lid0, arg0, arg1, x2);
		}
		lid0 += 8;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t185: R<2> = R([vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[0].as_ptr())), vdupq_n_u32(n)), vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[1].as_ptr())), vdupq_n_u32(n))]);
		let mut live = t185;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1sg_p(l, lid0, live, arg0, arg1, x2);
		}
	}
}
