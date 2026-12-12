//! The prelude of every kernel's Rust at 16 lanes on NEON (4 registers a value), written by rerail-ukl-vec's Rust
//! (`rs::prelude`): do not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _checked_in_one` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use core::arch::aarch64::*;

/// Lane `j`'s index in its register's `j`: `[0, 1, 2, 3]`, then `[4, 5, 6, 7]`, ...: a chunk's lanes.
pub const LANE: [[u32; 4]; 4] = [[0, 1, 2, 3], [4, 5, 6, 7], [8, 9, 10, 11], [12, 13, 14, 15]];

/// Registers: a value's lanes, `4` of them each lane's 32 bits, `8` each lane's 64 (its low halves, then its high).
/// `&`, `|`, `^` and `!` are each register's; `+`, `-` and `*` each lane's.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct R<const K: usize>(pub [uint32x4_t; K]);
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
		unsafe { let mut _o = R([Z; K]); let mut r = 0usize; while r < K { _o.0[r] = vmvnq_u32(self.0[r]); r += 1; } _o }
	}
}
impl<const K: usize> core::ops::BitAnd for R<K> {
	type Output = R<K>;
	#[inline(always)]
	fn bitand(self, b: R<K>) -> R<K> {
		unsafe { let mut _o = R([Z; K]); let mut r = 0usize; while r < K { _o.0[r] = vandq_u32(self.0[r], b.0[r]); r += 1; } _o }
	}
}
impl<const K: usize> core::ops::BitOr for R<K> {
	type Output = R<K>;
	#[inline(always)]
	fn bitor(self, b: R<K>) -> R<K> {
		unsafe { let mut _o = R([Z; K]); let mut r = 0usize; while r < K { _o.0[r] = vorrq_u32(self.0[r], b.0[r]); r += 1; } _o }
	}
}
impl<const K: usize> core::ops::BitXor for R<K> {
	type Output = R<K>;
	#[inline(always)]
	fn bitxor(self, b: R<K>) -> R<K> {
		unsafe { let mut _o = R([Z; K]); let mut r = 0usize; while r < K { _o.0[r] = veorq_u32(self.0[r], b.0[r]); r += 1; } _o }
	}
}
impl core::ops::Add for R<4> {
	type Output = R<4>;
	#[inline(always)]
	fn add(self, b: R<4>) -> R<4> {
		unsafe { add_r(self, b) }
	}
}
impl core::ops::Sub for R<4> {
	type Output = R<4>;
	#[inline(always)]
	fn sub(self, b: R<4>) -> R<4> {
		unsafe { sub_r(self, b) }
	}
}
impl core::ops::Mul for R<4> {
	type Output = R<4>;
	#[inline(always)]
	fn mul(self, b: R<4>) -> R<4> {
		unsafe { mul_r(self, b) }
	}
}
impl core::ops::Add for R<8> {
	type Output = R<8>;
	#[inline(always)]
	fn add(self, b: R<8>) -> R<8> {
		unsafe { add64(self, b) }
	}
}
impl core::ops::Sub for R<8> {
	type Output = R<8>;
	#[inline(always)]
	fn sub(self, b: R<8>) -> R<8> {
		unsafe { sub64(self, b) }
	}
}
impl core::ops::Mul for R<8> {
	type Output = R<8>;
	#[inline(always)]
	fn mul(self, b: R<8>) -> R<8> {
		unsafe { mul64(self, b) }
	}
}
pub const Z4: R<4> = R([Z; 4]);
pub const Z8: R<8> = R([Z; 8]);

/// Whether a lane of mask `k` is on: a comparison of its bits, which the compiler folds where it knows `k`.
#[inline(always)]
pub unsafe fn any(k: &R<4>) -> bool {
    let mut x = k[0];
    for r in 1..4 {
        x = vorrq_u32(x, k[r]);
    }
    core::mem::transmute::<uint32x4_t, u128>(x) != 0
}

/// Whether every lane of mask `k` is on, the same way.
#[inline(always)]
pub unsafe fn all(k: &R<4>) -> bool {
    let mut x = k[0];
    for r in 1..4 {
        x = vandq_u32(x, k[r]);
    }
    core::mem::transmute::<uint32x4_t, u128>(x) == u128::MAX
}

/// Mask `k`'s lanes as bits, lane `j` bit `j`.
#[inline(always)]
pub unsafe fn bits(k: &R<4>) -> u32 {
    let u0 = vuzp1q_u16(vreinterpretq_u16_u32(k[0]), vreinterpretq_u16_u32(k[1]));
let u1 = vuzp1q_u16(vreinterpretq_u16_u32(k[2]), vreinterpretq_u16_u32(k[3]));
let b0 = vuzp1q_u8(vreinterpretq_u8_u16(u0), vreinterpretq_u8_u16(u1));
let w = vld1q_u8([1u8, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128].as_ptr());
let m = vandq_u8(b0, w);
let p0 = vpaddq_u8(m, m);
let p1 = vpaddq_u8(p0, p0);
let p2 = vpaddq_u8(p1, p1);
vgetq_lane_u16(vreinterpretq_u16_u8(p2), 0) as u32
}

/// The largest and the least of the lanes of `a`; the largest of those mask `k` has on (0 for one off).
#[inline(always)]
pub unsafe fn maxv(a: &R<4>) -> u32 {
    let mut m = a[0];
    for r in 1..4 {
        m = vmaxq_u32(m, a[r]);
    }
    vmaxvq_u32(m)
}
#[inline(always)]
pub unsafe fn minv(a: &R<4>) -> u32 {
    let mut m = a[0];
    for r in 1..4 {
        m = vminq_u32(m, a[r]);
    }
    vminvq_u32(m)
}
#[inline(always)]
pub unsafe fn maxv_on(k: &R<4>, a: &R<4>) -> u32 {
    let mut m = vandq_u32(k[0], a[0]);
    for r in 1..4 {
        m = vmaxq_u32(m, vandq_u32(k[r], a[r]));
    }
    vmaxvq_u32(m)
}

/// Operations of one register NEON has as several: `!=`; a product's high half; a 64-bit value's high half of a sum
/// (less its low half's carry) and of a difference (plus its borrow); and the order and the equality of 64-bit values
/// of their halves (the high halves' order, signed or not, or where they are equal the low halves').
#[inline(always)]
pub unsafe fn vcneq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
	vmvnq_u32(vceqq_u32(a, b))
}
#[inline(always)]
pub unsafe fn vmulhiq_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
	vuzp2q_u32(vreinterpretq_u32_u64(vmull_u32(vget_low_u32(a), vget_low_u32(b))), vreinterpretq_u32_u64(vmull_high_u32(a, b)))
}
#[inline(always)]
pub unsafe fn vpopcntq_u32(a: uint32x4_t) -> uint32x4_t {
	vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(a))))
}
#[inline(always)]
pub unsafe fn vfaddq_f32_bits(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
	vreinterpretq_u32_f32(vaddq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b)))
}
#[inline(always)]
pub unsafe fn vfsubq_f32_bits(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
	vreinterpretq_u32_f32(vsubq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b)))
}
#[inline(always)]
pub unsafe fn vfmulq_f32_bits(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
	vreinterpretq_u32_f32(vmulq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b)))
}
#[inline(always)]
pub unsafe fn vfdivq_f32_bits(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
	vreinterpretq_u32_f32(vdivq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b)))
}
#[inline(always)]
pub unsafe fn vsqrtq_f32_bits(a: uint32x4_t) -> uint32x4_t {
	vreinterpretq_u32_f32(vsqrtq_f32(vreinterpretq_f32_u32(a)))
}
#[inline(always)]
pub unsafe fn vfmaq_f32_bits(a: uint32x4_t, b: uint32x4_t, c: uint32x4_t) -> uint32x4_t {
	vreinterpretq_u32_f32(vfmaq_f32(vreinterpretq_f32_u32(c), vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b)))
}
#[inline(always)]
pub unsafe fn vfminq_f32_bits(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
	vreinterpretq_u32_f32(vminnmq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b)))
}
#[inline(always)]
pub unsafe fn vfmaxq_f32_bits(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
	vreinterpretq_u32_f32(vmaxnmq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b)))
}
#[inline(always)]
pub unsafe fn vfcmpeqq_f32_bits(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
	vceqq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b))
}
#[inline(always)]
pub unsafe fn vfcmpneq_f32_bits(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
	vmvnq_u32(vceqq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b)))
}
#[inline(always)]
pub unsafe fn vfcmpltq_f32_bits(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
	vcltq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b))
}
#[inline(always)]
pub unsafe fn vfcmpleq_f32_bits(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
	vcleq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b))
}
#[inline(always)]
pub unsafe fn vfcmpgtq_f32_bits(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
	vcgtq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b))
}
#[inline(always)]
pub unsafe fn vfcmpgeq_f32_bits(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
	vcgeq_f32(vreinterpretq_f32_u32(a), vreinterpretq_f32_u32(b))
}
#[inline(always)]
pub unsafe fn vcvtq_f32_s32_bits(a: uint32x4_t) -> uint32x4_t {
	vreinterpretq_u32_f32(vcvtq_f32_s32(vreinterpretq_s32_u32(a)))
}
#[inline(always)]
pub unsafe fn vcvtq_f32_u32_bits(a: uint32x4_t) -> uint32x4_t {
	vreinterpretq_u32_f32(vcvtq_f32_u32(a))
}
#[inline(always)]
pub unsafe fn vcvtq_s32_f32_bits(a: uint32x4_t) -> uint32x4_t {
	vreinterpretq_u32_s32(vcvtq_s32_f32(vreinterpretq_f32_u32(a)))
}
#[inline(always)]
pub unsafe fn vcvtq_u32_f32_bits(a: uint32x4_t) -> uint32x4_t {
	vcvtq_u32_f32(vreinterpretq_f32_u32(a))
}
#[inline(always)]
pub unsafe fn vshuf_xor1_u32(a: uint32x4_t) -> uint32x4_t {
	vrev64q_u32(a)
}
#[inline(always)]
pub unsafe fn vshuf_xor2_u32(a: uint32x4_t) -> uint32x4_t {
	vextq_u32::<2>(a, a)
}
#[inline(always)]
pub unsafe fn vshuf_up1_u32(prev: uint32x4_t, cur: uint32x4_t) -> uint32x4_t {
	vextq_u32::<3>(prev, cur)
}
#[inline(always)]
pub unsafe fn vshuf_up1_first_u32(cur: uint32x4_t) -> uint32x4_t {
	vextq_u32::<3>(vdupq_laneq_u32::<0>(cur), cur)
}
#[inline(always)]
pub unsafe fn vshuf_up2_u32(prev: uint32x4_t, cur: uint32x4_t) -> uint32x4_t {
	vextq_u32::<2>(prev, cur)
}
#[inline(always)]
pub unsafe fn vshuf_up2_first_u32(cur: uint32x4_t) -> uint32x4_t {
	vcombine_u32(vget_low_u32(cur), vget_low_u32(cur))
}
#[inline(always)]
pub unsafe fn vadcq_u32(a: uint32x4_t, b: uint32x4_t, c: uint32x4_t) -> uint32x4_t {
	vsubq_u32(vaddq_u32(a, b), c)
}
#[inline(always)]
pub unsafe fn vsbcq_u32(a: uint32x4_t, b: uint32x4_t, c: uint32x4_t) -> uint32x4_t {
	vaddq_u32(vsubq_u32(a, b), c)
}
#[inline(always)]
pub unsafe fn vlt64q_u32(al: uint32x4_t, ah: uint32x4_t, bl: uint32x4_t, bh: uint32x4_t) -> uint32x4_t {
	vorrq_u32(vcltq_u32(ah, bh), vandq_u32(vceqq_u32(ah, bh), vcltq_u32(al, bl)))
}
#[inline(always)]
pub unsafe fn vlt64sq_u32(al: uint32x4_t, ah: uint32x4_t, bl: uint32x4_t, bh: uint32x4_t) -> uint32x4_t {
	vorrq_u32(vcltq_s32(vreinterpretq_s32_u32(ah), vreinterpretq_s32_u32(bh)), vandq_u32(vceqq_u32(ah, bh), vcltq_u32(al, bl)))
}
#[inline(always)]
pub unsafe fn veq64q_u32(al: uint32x4_t, ah: uint32x4_t, bl: uint32x4_t, bh: uint32x4_t) -> uint32x4_t {
	vandq_u32(vceqq_u32(al, bl), vceqq_u32(ah, bh))
}
/// The zero register.
pub const Z: uint32x4_t = unsafe { core::mem::transmute::<[u32; 4], uint32x4_t>([0; 4]) };
/// A value in every lane.
#[inline(always)]
pub unsafe fn splat(x: u32) -> R<4> {
	R([vdupq_n_u32(x); 4])
}
/// A 64-bit value in every lane: its halves.
#[inline(always)]
pub unsafe fn splat64(v: u64) -> R<8> {
	{ let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = vdupq_n_u32(if r < 4 { v as u32 } else { (v >> 32) as u32 }); r += 1; } _o }
}
/// Lanes `f + j`.
#[inline(always)]
pub unsafe fn iota(f: u32) -> R<4> {
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = vaddq_u32(vdupq_n_u32(f), vld1q_u32(LANE[r].as_ptr())); r += 1; } _o }
}
/// An array's first registers, and those from its 4th (a 64-bit value's halves).
#[inline(always)]
pub unsafe fn lo<const N: usize, const M: usize>(a: R<M>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = a[r]; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn hi<const N: usize, const M: usize>(a: R<M>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = a[r + 4]; r += 1; } _o }
}
/// `vcneq_u32` over the registers.
#[inline(always)]
pub unsafe fn cne_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vcneq_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `vmulhiq_u32` over the registers.
#[inline(always)]
pub unsafe fn mulhi_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vmulhiq_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `vadcq_u32` over the registers.
#[inline(always)]
pub unsafe fn adc_r<const N: usize>(a0: R<N>, a1: R<N>, a2: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vadcq_u32(a0[r], a1[r], a2[r]); r += 1; } _o }
}
/// `vsbcq_u32` over the registers.
#[inline(always)]
pub unsafe fn sbc_r<const N: usize>(a0: R<N>, a1: R<N>, a2: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vsbcq_u32(a0[r], a1[r], a2[r]); r += 1; } _o }
}
/// `vlt64q_u32` over the registers.
#[inline(always)]
pub unsafe fn lt64_r<const N: usize>(a0: R<N>, a1: R<N>, a2: R<N>, a3: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vlt64q_u32(a0[r], a1[r], a2[r], a3[r]); r += 1; } _o }
}
/// `vlt64sq_u32` over the registers.
#[inline(always)]
pub unsafe fn lt64s_r<const N: usize>(a0: R<N>, a1: R<N>, a2: R<N>, a3: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vlt64sq_u32(a0[r], a1[r], a2[r], a3[r]); r += 1; } _o }
}
/// `veq64q_u32` over the registers.
#[inline(always)]
pub unsafe fn eq64_r<const N: usize>(a0: R<N>, a1: R<N>, a2: R<N>, a3: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = veq64q_u32(a0[r], a1[r], a2[r], a3[r]); r += 1; } _o }
}
/// `vandq_u32` over the registers.
#[inline(always)]
pub unsafe fn and_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vandq_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `vorrq_u32` over the registers.
#[inline(always)]
pub unsafe fn orr_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vorrq_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `veorq_u32` over the registers.
#[inline(always)]
pub unsafe fn eor_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = veorq_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `vbicq_u32` over the registers.
#[inline(always)]
pub unsafe fn bic_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vbicq_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `vmvnq_u32` over the registers.
#[inline(always)]
pub unsafe fn mvn_r<const N: usize>(a0: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vmvnq_u32(a0[r]); r += 1; } _o }
}
/// `vbslq_u32` over the registers.
#[inline(always)]
pub unsafe fn bsl_r<const N: usize>(a0: R<N>, a1: R<N>, a2: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vbslq_u32(a0[r], a1[r], a2[r]); r += 1; } _o }
}
/// `vaddq_u32` over the registers.
#[inline(always)]
pub unsafe fn add_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vaddq_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `vsubq_u32` over the registers.
#[inline(always)]
pub unsafe fn sub_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vsubq_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `vmulq_u32` over the registers.
#[inline(always)]
pub unsafe fn mul_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vmulq_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `vmlaq_u32` over the registers.
#[inline(always)]
pub unsafe fn mla_r<const N: usize>(a0: R<N>, a1: R<N>, a2: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vmlaq_u32(a0[r], a1[r], a2[r]); r += 1; } _o }
}
/// `vmaxq_u32` over the registers.
#[inline(always)]
pub unsafe fn max_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vmaxq_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `vminq_u32` over the registers.
#[inline(always)]
pub unsafe fn min_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vminq_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `vceqq_u32` over the registers.
#[inline(always)]
pub unsafe fn ceq_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vceqq_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `vcltq_u32` over the registers.
#[inline(always)]
pub unsafe fn clt_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vcltq_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `vcleq_u32` over the registers.
#[inline(always)]
pub unsafe fn cle_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vcleq_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `vcgtq_u32` over the registers.
#[inline(always)]
pub unsafe fn cgt_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vcgtq_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `vcgeq_u32` over the registers.
#[inline(always)]
pub unsafe fn cge_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vcgeq_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `vtstq_u32` over the registers.
#[inline(always)]
pub unsafe fn tst_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vtstq_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `vuzp1q_u32` over the registers.
#[inline(always)]
pub unsafe fn uzp1_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vuzp1q_u32(a0[r], a1[r]); r += 1; } _o }
}
/// `vuzp2q_u32` over the registers.
#[inline(always)]
pub unsafe fn uzp2_r<const N: usize>(a0: R<N>, a1: R<N>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = vuzp2q_u32(a0[r], a1[r]); r += 1; } _o }
}
/// The lanes' indexes `a` where mask `k` is on, else the largest of those (a lane that does not run loads where one that does
/// does).
#[inline(always)]
pub unsafe fn ix_on(k: R<4>, a: R<4>) -> R<4> {
	let s = vdupq_n_u32(maxv_on(&k, &a));
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = vbslq_u32(k[r], a[r], s); r += 1; } _o }
}
#[inline]
pub unsafe fn ld_u8(b: *const u8, ix: R<4>, s: usize) -> R<4> {
	let a = words4(ix);
	let mut g = [0u32; 16];
	for j in 0..16 {
		let v = (b.add(a[j] as usize * s) as *const u8).read_unaligned();
		g[j] = v as u32;
	}
	regs4(g)
}
#[inline]
pub unsafe fn ld_i8(b: *const u8, ix: R<4>, s: usize) -> R<4> {
	let a = words4(ix);
	let mut g = [0u32; 16];
	for j in 0..16 {
		let v = (b.add(a[j] as usize * s) as *const i8).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs4(g)
}
#[inline]
pub unsafe fn ld_u16(b: *const u8, ix: R<4>, s: usize) -> R<4> {
	let a = words4(ix);
	let mut g = [0u32; 16];
	for j in 0..16 {
		let v = (b.add(a[j] as usize * s) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs4(g)
}
#[inline]
pub unsafe fn ld_i16(b: *const u8, ix: R<4>, s: usize) -> R<4> {
	let a = words4(ix);
	let mut g = [0u32; 16];
	for j in 0..16 {
		let v = (b.add(a[j] as usize * s) as *const i16).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs4(g)
}
#[inline]
pub unsafe fn ld_u32(b: *const u8, ix: R<4>, s: usize) -> R<4> {
	let a = words4(ix);
	let mut g = [0u32; 16];
	for j in 0..16 {
		let v = (b.add(a[j] as usize * s) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs4(g)
}
#[inline]
pub unsafe fn ld_u64(b: *const u8, ix: R<4>, s: usize) -> R<8> {
	let a = words4(ix);
	let mut g = [0u32; 32];
	for j in 0..16 {
		let v = (b.add(a[j] as usize * s) as *const u64).read_unaligned();
		g[j] = v as u32;
		g[16 + j] = (v >> 32) as u32;
	}
	regs8(g)
}
#[inline]
pub unsafe fn ldj_u8(mut at: impl FnMut(usize) -> *const u8) -> R<4> {
	let mut g = [0u32; 16];
	for j in 0..16 {
		let v = (at(j) as *const u8).read_unaligned();
		g[j] = v as u32;
	}
	regs4(g)
}
#[inline(always)]
pub unsafe fn lda_u8(a: R<8>, k: R<4>) -> R<4> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		if !any(&k) {
			return splat(0);
		}
		let v = (p0 as *const u8).read_unaligned();
		return splat(v as u32);
	}
	let at = addrs_w(a, k);
	ldj_u8(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn lda_u8_o(a: R<8>, k: R<4>) -> R<4> {
	lda_u8_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], k[0], k[1], k[2], k[3])
}
#[inline(never)]
unsafe extern "C" fn lda_u8_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t) -> R<4> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	let k = R([k0, k1, k2, k3]);
	lda_u8(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_u8(a: R<8>) -> R<4> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const u8).read_unaligned();
		return splat(v as u32);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 4]));
	ldj_u8(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_u8_o(a: R<8>) -> R<4> {
	ldaf_u8_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])
}
#[inline(never)]
unsafe extern "C" fn ldaf_u8_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t) -> R<4> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	ldaf_u8(a)
}
#[inline(always)]
pub unsafe fn ldg_u8(b: *const u8, ix: R<4>, s: usize) -> R<4> {
	ld_u8(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_u8_o(b: *const u8, ix: R<4>, s: usize) -> R<4> {
	ldg_u8_c(b, ix[0], ix[1], ix[2], ix[3], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_u8_c(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, s: usize) -> R<4> {
	let ix = R([ix0, ix1, ix2, ix3]);
	ldg_u8(b, ix, s)
}
#[inline]
pub unsafe fn stj_u8(k: R<4>, v: R<4>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words4(k), words4(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..16 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u8).write_unaligned(x[j] as u8);
	}
}
#[inline]
pub unsafe fn stjf_u8(v: R<4>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words4(v);
	for j in 0..16 {
		(at(j) as *mut u8).write_unaligned(x[j] as u8);
	}
}
#[inline(always)]
pub unsafe fn sta_u8(a: R<8>, k: R<4>, v: R<4>) {
	let at = addrs_w(a, k);
	stj_u8(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn sta_u8_o(a: R<8>, k: R<4>, v: R<4>) {
	sta_u8_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], k[0], k[1], k[2], k[3], v[0], v[1], v[2], v[3])
}
#[inline(never)]
unsafe extern "C" fn sta_u8_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t) {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	let k = R([k0, k1, k2, k3]);
	let v = R([v0, v1, v2, v3]);
	sta_u8(a, k, v)
}
#[inline(always)]
pub unsafe fn staf_u8(a: R<8>, v: R<4>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 4]));
	stjf_u8(v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn staf_u8_o(a: R<8>, v: R<4>) {
	staf_u8_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], v[0], v[1], v[2], v[3])
}
#[inline(never)]
unsafe extern "C" fn staf_u8_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t) {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	let v = R([v0, v1, v2, v3]);
	staf_u8(a, v)
}
#[inline(always)]
pub unsafe fn stg_u8(b: *mut u8, ix: R<4>, s: usize, k: R<4>, v: R<4>) {
	let i = words4(ix);
	stj_u8(k, v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stg_u8_o(b: *mut u8, ix: R<4>, s: usize, k: R<4>, v: R<4>) {
	stg_u8_c(b, ix[0], ix[1], ix[2], ix[3], s, k[0], k[1], k[2], k[3], v[0], v[1], v[2], v[3])
}
#[inline(never)]
unsafe extern "C" fn stg_u8_c(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, s: usize, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t) {
	let ix = R([ix0, ix1, ix2, ix3]);
	let k = R([k0, k1, k2, k3]);
	let v = R([v0, v1, v2, v3]);
	stg_u8(b, ix, s, k, v)
}
#[inline(always)]
pub unsafe fn stgf_u8(b: *mut u8, ix: R<4>, s: usize, v: R<4>) {
	let i = words4(ix);
	stjf_u8(v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stgf_u8_o(b: *mut u8, ix: R<4>, s: usize, v: R<4>) {
	stgf_u8_c(b, ix[0], ix[1], ix[2], ix[3], s, v[0], v[1], v[2], v[3])
}
#[inline(never)]
unsafe extern "C" fn stgf_u8_c(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, s: usize, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t) {
	let ix = R([ix0, ix1, ix2, ix3]);
	let v = R([v0, v1, v2, v3]);
	stgf_u8(b, ix, s, v)
}
#[inline]
pub unsafe fn ldj_i8(mut at: impl FnMut(usize) -> *const u8) -> R<4> {
	let mut g = [0u32; 16];
	for j in 0..16 {
		let v = (at(j) as *const i8).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs4(g)
}
#[inline(always)]
pub unsafe fn lda_i8(a: R<8>, k: R<4>) -> R<4> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		if !any(&k) {
			return splat(0);
		}
		let v = (p0 as *const i8).read_unaligned();
		return splat(v as i32 as u32);
	}
	let at = addrs_w(a, k);
	ldj_i8(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn lda_i8_o(a: R<8>, k: R<4>) -> R<4> {
	lda_i8_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], k[0], k[1], k[2], k[3])
}
#[inline(never)]
unsafe extern "C" fn lda_i8_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t) -> R<4> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	let k = R([k0, k1, k2, k3]);
	lda_i8(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_i8(a: R<8>) -> R<4> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const i8).read_unaligned();
		return splat(v as i32 as u32);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 4]));
	ldj_i8(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_i8_o(a: R<8>) -> R<4> {
	ldaf_i8_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])
}
#[inline(never)]
unsafe extern "C" fn ldaf_i8_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t) -> R<4> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	ldaf_i8(a)
}
#[inline(always)]
pub unsafe fn ldg_i8(b: *const u8, ix: R<4>, s: usize) -> R<4> {
	ld_i8(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_i8_o(b: *const u8, ix: R<4>, s: usize) -> R<4> {
	ldg_i8_c(b, ix[0], ix[1], ix[2], ix[3], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_i8_c(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, s: usize) -> R<4> {
	let ix = R([ix0, ix1, ix2, ix3]);
	ldg_i8(b, ix, s)
}
#[inline]
pub unsafe fn ldj_u16(mut at: impl FnMut(usize) -> *const u8) -> R<4> {
	let mut g = [0u32; 16];
	for j in 0..16 {
		let v = (at(j) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs4(g)
}
#[inline(always)]
pub unsafe fn lda_u16(a: R<8>, k: R<4>) -> R<4> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		if !any(&k) {
			return splat(0);
		}
		let v = (p0 as *const u16).read_unaligned();
		return splat(v as u32);
	}
	let at = addrs_w(a, k);
	ldj_u16(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn lda_u16_o(a: R<8>, k: R<4>) -> R<4> {
	lda_u16_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], k[0], k[1], k[2], k[3])
}
#[inline(never)]
unsafe extern "C" fn lda_u16_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t) -> R<4> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	let k = R([k0, k1, k2, k3]);
	lda_u16(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_u16(a: R<8>) -> R<4> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const u16).read_unaligned();
		return splat(v as u32);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 4]));
	ldj_u16(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_u16_o(a: R<8>) -> R<4> {
	ldaf_u16_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])
}
#[inline(never)]
unsafe extern "C" fn ldaf_u16_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t) -> R<4> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	ldaf_u16(a)
}
#[inline(always)]
pub unsafe fn ldg_u16(b: *const u8, ix: R<4>, s: usize) -> R<4> {
	ld_u16(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_u16_o(b: *const u8, ix: R<4>, s: usize) -> R<4> {
	ldg_u16_c(b, ix[0], ix[1], ix[2], ix[3], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_u16_c(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, s: usize) -> R<4> {
	let ix = R([ix0, ix1, ix2, ix3]);
	ldg_u16(b, ix, s)
}
#[inline]
pub unsafe fn stj_u16(k: R<4>, v: R<4>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words4(k), words4(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..16 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u16).write_unaligned(x[j] as u16);
	}
}
#[inline]
pub unsafe fn stjf_u16(v: R<4>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words4(v);
	for j in 0..16 {
		(at(j) as *mut u16).write_unaligned(x[j] as u16);
	}
}
#[inline(always)]
pub unsafe fn sta_u16(a: R<8>, k: R<4>, v: R<4>) {
	let at = addrs_w(a, k);
	stj_u16(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn sta_u16_o(a: R<8>, k: R<4>, v: R<4>) {
	sta_u16_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], k[0], k[1], k[2], k[3], v[0], v[1], v[2], v[3])
}
#[inline(never)]
unsafe extern "C" fn sta_u16_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t) {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	let k = R([k0, k1, k2, k3]);
	let v = R([v0, v1, v2, v3]);
	sta_u16(a, k, v)
}
#[inline(always)]
pub unsafe fn staf_u16(a: R<8>, v: R<4>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 4]));
	stjf_u16(v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn staf_u16_o(a: R<8>, v: R<4>) {
	staf_u16_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], v[0], v[1], v[2], v[3])
}
#[inline(never)]
unsafe extern "C" fn staf_u16_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t) {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	let v = R([v0, v1, v2, v3]);
	staf_u16(a, v)
}
#[inline(always)]
pub unsafe fn stg_u16(b: *mut u8, ix: R<4>, s: usize, k: R<4>, v: R<4>) {
	let i = words4(ix);
	stj_u16(k, v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stg_u16_o(b: *mut u8, ix: R<4>, s: usize, k: R<4>, v: R<4>) {
	stg_u16_c(b, ix[0], ix[1], ix[2], ix[3], s, k[0], k[1], k[2], k[3], v[0], v[1], v[2], v[3])
}
#[inline(never)]
unsafe extern "C" fn stg_u16_c(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, s: usize, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t) {
	let ix = R([ix0, ix1, ix2, ix3]);
	let k = R([k0, k1, k2, k3]);
	let v = R([v0, v1, v2, v3]);
	stg_u16(b, ix, s, k, v)
}
#[inline(always)]
pub unsafe fn stgf_u16(b: *mut u8, ix: R<4>, s: usize, v: R<4>) {
	let i = words4(ix);
	stjf_u16(v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stgf_u16_o(b: *mut u8, ix: R<4>, s: usize, v: R<4>) {
	stgf_u16_c(b, ix[0], ix[1], ix[2], ix[3], s, v[0], v[1], v[2], v[3])
}
#[inline(never)]
unsafe extern "C" fn stgf_u16_c(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, s: usize, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t) {
	let ix = R([ix0, ix1, ix2, ix3]);
	let v = R([v0, v1, v2, v3]);
	stgf_u16(b, ix, s, v)
}
#[inline]
pub unsafe fn ldj_i16(mut at: impl FnMut(usize) -> *const u8) -> R<4> {
	let mut g = [0u32; 16];
	for j in 0..16 {
		let v = (at(j) as *const i16).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs4(g)
}
#[inline(always)]
pub unsafe fn lda_i16(a: R<8>, k: R<4>) -> R<4> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		if !any(&k) {
			return splat(0);
		}
		let v = (p0 as *const i16).read_unaligned();
		return splat(v as i32 as u32);
	}
	let at = addrs_w(a, k);
	ldj_i16(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn lda_i16_o(a: R<8>, k: R<4>) -> R<4> {
	lda_i16_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], k[0], k[1], k[2], k[3])
}
#[inline(never)]
unsafe extern "C" fn lda_i16_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t) -> R<4> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	let k = R([k0, k1, k2, k3]);
	lda_i16(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_i16(a: R<8>) -> R<4> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const i16).read_unaligned();
		return splat(v as i32 as u32);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 4]));
	ldj_i16(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_i16_o(a: R<8>) -> R<4> {
	ldaf_i16_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])
}
#[inline(never)]
unsafe extern "C" fn ldaf_i16_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t) -> R<4> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	ldaf_i16(a)
}
#[inline(always)]
pub unsafe fn ldg_i16(b: *const u8, ix: R<4>, s: usize) -> R<4> {
	ld_i16(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_i16_o(b: *const u8, ix: R<4>, s: usize) -> R<4> {
	ldg_i16_c(b, ix[0], ix[1], ix[2], ix[3], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_i16_c(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, s: usize) -> R<4> {
	let ix = R([ix0, ix1, ix2, ix3]);
	ldg_i16(b, ix, s)
}
#[inline]
pub unsafe fn ldj_u32(mut at: impl FnMut(usize) -> *const u8) -> R<4> {
	let mut g = [0u32; 16];
	for j in 0..16 {
		let v = (at(j) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs4(g)
}
#[inline(always)]
pub unsafe fn lda_u32(a: R<8>, k: R<4>) -> R<4> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		if !any(&k) {
			return splat(0);
		}
		let v = (p0 as *const u32).read_unaligned();
		return splat(v as u32);
	}
	let at = addrs_w(a, k);
	ldj_u32(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn lda_u32_o(a: R<8>, k: R<4>) -> R<4> {
	lda_u32_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], k[0], k[1], k[2], k[3])
}
#[inline(never)]
unsafe extern "C" fn lda_u32_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t) -> R<4> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	let k = R([k0, k1, k2, k3]);
	lda_u32(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_u32(a: R<8>) -> R<4> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const u32).read_unaligned();
		return splat(v as u32);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 4]));
	ldj_u32(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_u32_o(a: R<8>) -> R<4> {
	ldaf_u32_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])
}
#[inline(never)]
unsafe extern "C" fn ldaf_u32_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t) -> R<4> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	ldaf_u32(a)
}
#[inline(always)]
pub unsafe fn ldg_u32(b: *const u8, ix: R<4>, s: usize) -> R<4> {
	ld_u32(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_u32_o(b: *const u8, ix: R<4>, s: usize) -> R<4> {
	ldg_u32_c(b, ix[0], ix[1], ix[2], ix[3], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_u32_c(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, s: usize) -> R<4> {
	let ix = R([ix0, ix1, ix2, ix3]);
	ldg_u32(b, ix, s)
}
#[inline]
pub unsafe fn stj_u32(k: R<4>, v: R<4>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words4(k), words4(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..16 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u32).write_unaligned(x[j] as u32);
	}
}
#[inline]
pub unsafe fn stjf_u32(v: R<4>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words4(v);
	for j in 0..16 {
		(at(j) as *mut u32).write_unaligned(x[j] as u32);
	}
}
#[inline(always)]
pub unsafe fn sta_u32(a: R<8>, k: R<4>, v: R<4>) {
	let at = addrs_w(a, k);
	stj_u32(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn sta_u32_o(a: R<8>, k: R<4>, v: R<4>) {
	sta_u32_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], k[0], k[1], k[2], k[3], v[0], v[1], v[2], v[3])
}
#[inline(never)]
unsafe extern "C" fn sta_u32_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t) {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	let k = R([k0, k1, k2, k3]);
	let v = R([v0, v1, v2, v3]);
	sta_u32(a, k, v)
}
#[inline(always)]
pub unsafe fn staf_u32(a: R<8>, v: R<4>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 4]));
	stjf_u32(v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn staf_u32_o(a: R<8>, v: R<4>) {
	staf_u32_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], v[0], v[1], v[2], v[3])
}
#[inline(never)]
unsafe extern "C" fn staf_u32_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t) {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	let v = R([v0, v1, v2, v3]);
	staf_u32(a, v)
}
#[inline(always)]
pub unsafe fn stg_u32(b: *mut u8, ix: R<4>, s: usize, k: R<4>, v: R<4>) {
	let i = words4(ix);
	stj_u32(k, v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stg_u32_o(b: *mut u8, ix: R<4>, s: usize, k: R<4>, v: R<4>) {
	stg_u32_c(b, ix[0], ix[1], ix[2], ix[3], s, k[0], k[1], k[2], k[3], v[0], v[1], v[2], v[3])
}
#[inline(never)]
unsafe extern "C" fn stg_u32_c(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, s: usize, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t) {
	let ix = R([ix0, ix1, ix2, ix3]);
	let k = R([k0, k1, k2, k3]);
	let v = R([v0, v1, v2, v3]);
	stg_u32(b, ix, s, k, v)
}
#[inline(always)]
pub unsafe fn stgf_u32(b: *mut u8, ix: R<4>, s: usize, v: R<4>) {
	let i = words4(ix);
	stjf_u32(v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stgf_u32_o(b: *mut u8, ix: R<4>, s: usize, v: R<4>) {
	stgf_u32_c(b, ix[0], ix[1], ix[2], ix[3], s, v[0], v[1], v[2], v[3])
}
#[inline(never)]
unsafe extern "C" fn stgf_u32_c(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, s: usize, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t) {
	let ix = R([ix0, ix1, ix2, ix3]);
	let v = R([v0, v1, v2, v3]);
	stgf_u32(b, ix, s, v)
}
#[inline]
pub unsafe fn ldj_u64(mut at: impl FnMut(usize) -> *const u8) -> R<8> {
	let mut g = [0u32; 32];
	for j in 0..16 {
		let v = (at(j) as *const u64).read_unaligned();
		g[j] = v as u32;
		g[16 + j] = (v >> 32) as u32;
	}
	regs8(g)
}
#[inline(always)]
pub unsafe fn lda_u64(a: R<8>, k: R<4>) -> R<8> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		if !any(&k) {
			return splat64(0);
		}
		let v = (p0 as *const u64).read_unaligned();
		return splat64(v);
	}
	let at = addrs_w(a, k);
	ldj_u64(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn lda_u64_o(a: R<8>, k: R<4>) -> R<8> {
	lda_u64_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], k[0], k[1], k[2], k[3])
}
#[inline(never)]
unsafe extern "C" fn lda_u64_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t) -> R<8> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	let k = R([k0, k1, k2, k3]);
	lda_u64(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_u64(a: R<8>) -> R<8> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const u64).read_unaligned();
		return splat64(v);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 4]));
	ldj_u64(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_u64_o(a: R<8>) -> R<8> {
	ldaf_u64_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])
}
#[inline(never)]
unsafe extern "C" fn ldaf_u64_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t) -> R<8> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	ldaf_u64(a)
}
#[inline(always)]
pub unsafe fn ldg_u64(b: *const u8, ix: R<4>, s: usize) -> R<8> {
	ld_u64(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_u64_o(b: *const u8, ix: R<4>, s: usize) -> R<8> {
	ldg_u64_c(b, ix[0], ix[1], ix[2], ix[3], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_u64_c(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, s: usize) -> R<8> {
	let ix = R([ix0, ix1, ix2, ix3]);
	ldg_u64(b, ix, s)
}
#[inline]
pub unsafe fn stj_u64(k: R<4>, v: R<8>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words4(k), words8(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..16 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u64).write_unaligned((x[16 + j] as u64) << 32 | x[j] as u64);
	}
}
#[inline]
pub unsafe fn stjf_u64(v: R<8>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words8(v);
	for j in 0..16 {
		(at(j) as *mut u64).write_unaligned((x[16 + j] as u64) << 32 | x[j] as u64);
	}
}
#[inline(always)]
pub unsafe fn sta_u64(a: R<8>, k: R<4>, v: R<8>) {
	let at = addrs_w(a, k);
	stj_u64(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn sta_u64_o(a: R<8>, k: R<4>, v: R<8>) {
	sta_u64_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], k[0], k[1], k[2], k[3], v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
}
#[inline(never)]
unsafe extern "C" fn sta_u64_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t) {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	let k = R([k0, k1, k2, k3]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7]);
	sta_u64(a, k, v)
}
#[inline(always)]
pub unsafe fn staf_u64(a: R<8>, v: R<8>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 4]));
	stjf_u64(v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn staf_u64_o(a: R<8>, v: R<8>) {
	staf_u64_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
}
#[inline(never)]
unsafe extern "C" fn staf_u64_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t) {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7]);
	staf_u64(a, v)
}
#[inline(always)]
pub unsafe fn stg_u64(b: *mut u8, ix: R<4>, s: usize, k: R<4>, v: R<8>) {
	let i = words4(ix);
	stj_u64(k, v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stg_u64_o(b: *mut u8, ix: R<4>, s: usize, k: R<4>, v: R<8>) {
	stg_u64_c(b, ix[0], ix[1], ix[2], ix[3], s, k[0], k[1], k[2], k[3], v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
}
#[inline(never)]
unsafe extern "C" fn stg_u64_c(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, s: usize, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t) {
	let ix = R([ix0, ix1, ix2, ix3]);
	let k = R([k0, k1, k2, k3]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7]);
	stg_u64(b, ix, s, k, v)
}
#[inline(always)]
pub unsafe fn stgf_u64(b: *mut u8, ix: R<4>, s: usize, v: R<8>) {
	let i = words4(ix);
	stjf_u64(v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stgf_u64_o(b: *mut u8, ix: R<4>, s: usize, v: R<8>) {
	stgf_u64_c(b, ix[0], ix[1], ix[2], ix[3], s, v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
}
#[inline(never)]
unsafe extern "C" fn stgf_u64_c(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, s: usize, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t) {
	let ix = R([ix0, ix1, ix2, ix3]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7]);
	stgf_u64(b, ix, s, v)
}
/// Where a load reads when no lane of its mask runs (a block entered under a uniform branch none of its lanes
/// takes): zeros, as a store's lanes that are off write to a sink. Its loads' constant offsets lie inside it.
pub static NO_LANE: [u8; 4096] = [0; 4096];
/// Each lane's address of its halves `lo` and `hi`; a lane mask `k` has off, `NO_LANE`'s.
#[inline(always)]
pub unsafe fn addrs(lo: R<4>, hi: R<4>, k: R<4>) -> [usize; 16] {
	let z = vdupq_n_u64(NO_LANE.as_ptr() as u64);
	let mut a = [0usize; 16];
	for r in 0..4 {
		let (v0, m0) = (vzip1q_u32(lo[r], hi[r]), vzip1q_u32(k[r], k[r]));
		let (v1, m1) = (vzip2q_u32(lo[r], hi[r]), vzip2q_u32(k[r], k[r]));
		let v0 = vbslq_u64(vreinterpretq_u64_u32(m0), vreinterpretq_u64_u32(v0), z);
		let v1 = vbslq_u64(vreinterpretq_u64_u32(m1), vreinterpretq_u64_u32(v1), z);
		a[4 * r] = vgetq_lane_u64::<0>(v0) as usize;
		a[4 * r + 1] = vgetq_lane_u64::<1>(v0) as usize;
		a[4 * r + 2] = vgetq_lane_u64::<0>(v1) as usize;
		a[4 * r + 3] = vgetq_lane_u64::<1>(v1) as usize;
	}
	a
}
/// Whether every lane of 64-bit address vector `a` holds the same pointer, and lane 0's address.
#[inline(always)]
pub unsafe fn all_eq_w(a: R<8>) -> (bool, u64) {
	let (l0, h0) = (vgetq_lane_u32::<0>(a[0]), vgetq_lane_u32::<0>(a[4]));
	let (vl, vh) = (vdupq_n_u32(l0), vdupq_n_u32(h0));
	let mut eq = vandq_u32(vceqq_u32(a[0], vl), vceqq_u32(a[4], vh));
	for r in 1..4 {
		eq = vandq_u32(eq, vandq_u32(vceqq_u32(a[r], vl), vceqq_u32(a[r + 4], vh)));
	}
	(vminvq_u32(eq) != 0, ((h0 as u64) << 32) | (l0 as u64))
}
/// Software L1 prefetch of a uniform pointer `ukl_prefetch`.
#[inline(always)]
pub unsafe fn prefetch_u(_p: *const u8) {}
/// Software L1 prefetch of each active lane's 64-bit pointer `ukl_prefetch`.
#[inline(always)]
pub unsafe fn prefetch_w(_a: R<8>, _k: R<4>) {}
/// Each lane's address of its 64-bit value `a`'s halves `addrs`.
#[inline(always)]
pub unsafe fn addrs_w(a: R<8>, k: R<4>) -> [usize; 16] {
	addrs(lo(a), hi(a), k)
}
/// Whether every active lane of `k` holds the same `u32` value in `v` (empty mask: `true`).
#[inline(always)]
pub unsafe fn all_eq_r(v: &R<4>, k: &R<4>) -> bool {
	let b = bits(k);
	if b == 0 {
		return true;
	}
	let f = b.trailing_zeros() as usize % 16;
	let v0 = vdupq_n_u32(words4(*v)[f]);
	let mut diff = Z4;
	for r in 0..4 {
		diff[r] = vandq_u32(k[r], veorq_u32(v[r], v0));
	}
	!any(&diff)
}
#[inline(always)]
pub unsafe fn bsl_w(k: R<4>, a: R<8>, b: R<8>) -> R<8> {
	{ let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = vbslq_u32(k[r % 4], a[r], b[r]); r += 1; } _o }
}
/// Each lane's 64-bit values' sum, difference, product, shifts, order and equality, of their halves.
#[inline(always)]
pub unsafe fn add64(a: R<8>, b: R<8>) -> R<8> {
	let mut out = Z8;
	for r in 0..4 {
		let lo = vaddq_u32(a[r], b[r]);
		out[r] = lo;
		out[r + 4] = vadcq_u32(a[r + 4], b[r + 4], vcltq_u32(lo, a[r]));
	}
	out
}
#[inline(always)]
pub unsafe fn sub64(a: R<8>, b: R<8>) -> R<8> {
	{ let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = if r < 4 { vsubq_u32(a[r], b[r]) } else { vsbcq_u32(a[r], b[r], vcltq_u32(a[r - 4], b[r - 4])) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn mul64(a: R<8>, b: R<8>) -> R<8> {
	let mut out = Z8;
	for r in 0..4 {
		let p0 = vreinterpretq_u32_u64(vmull_u32(vget_low_u32(a[r]), vget_low_u32(b[r])));
		let p1 = vreinterpretq_u32_u64(vmull_high_u32(a[r], b[r]));
		out[r] = vuzp1q_u32(p0, p1);
		out[r + 4] = vmlaq_u32(vmlaq_u32(vuzp2q_u32(p0, p1), a[r], b[r + 4]), b[r], a[r + 4]);
	}
	out
}
#[inline(always)]
pub unsafe fn shl64(a: R<8>, c: u32) -> R<8> {
	let c = c & 63;
	if c == 0 { return a; }
	if c == 32 { return { let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = if r < 4 { Z } else { a[r - 4] }; r += 1; } _o }; }
	let (s, d) = (vdupq_n_s32(c as i32), vdupq_n_s32(c as i32 - 32));
	{ let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = if r < 4 { vshlq_u32(a[r], s) } else { vorrq_u32(vshlq_u32(a[r], s), vshlq_u32(a[r - 4], d)) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn shr64(a: R<8>, c: u32) -> R<8> {
	let c = c & 63;
	if c == 0 { return a; }
	if c == 32 { return { let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = if r < 4 { a[r + 4] } else { Z }; r += 1; } _o }; }
	let (n, u) = (vdupq_n_s32(-(c as i32)), vdupq_n_s32(32 - c as i32));
	{ let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = if r < 4 { vorrq_u32(vshlq_u32(a[r], n), vshlq_u32(a[r + 4], u)) } else { vshlq_u32(a[r], n) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn sar64(a: R<8>, c: u32) -> R<8> {
	let c = c & 63;
	if c == 0 { return a; }
	let sr = |x: uint32x4_t, k: i32| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vdupq_n_s32(-k)));
	if c >= 32 {
		return { let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = if r < 4 { sr(a[r + 4], c as i32 - 32) } else { sr(a[r], 31) }; r += 1; } _o };
	}
	{ let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = if r < 4 { vorrq_u32(vshlq_u32(a[r], vdupq_n_s32(-(c as i32))), vshlq_u32(a[r + 4], vdupq_n_s32(32 - c as i32))) } else { sr(a[r], c as i32) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn shlv64(a: R<8>, c: R<4>) -> R<8> {
	let mut _o = R([Z; 8]);
	let mut r = 0usize;
	while r < 8 {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 4], vdupq_n_u32(63)));
		_o.0[r] = if r < 4 { vshlq_u32(a[r], c) } else { vorrq_u32(vshlq_u32(a[r], c), vshlq_u32(a[r - 4], vsubq_s32(c, vdupq_n_s32(32)))) };
		r += 1;
	}
	_o
}
#[inline(always)]
pub unsafe fn shrv64(a: R<8>, c: R<4>) -> R<8> {
	let mut _o = R([Z; 8]);
	let mut r = 0usize;
	while r < 8 {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 4], vdupq_n_u32(63)));
		_o.0[r] = if r < 4 { vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + 4], vsubq_s32(vdupq_n_s32(32), c))) } else { vshlq_u32(a[r], vnegq_s32(c)) };
		r += 1;
	}
	_o
}
#[inline(always)]
pub unsafe fn sarv64(a: R<8>, c: R<4>) -> R<8> {
	let sr = |x: uint32x4_t, k: int32x4_t| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vnegq_s32(k)));
	let mut _o = R([Z; 8]);
	let mut r = 0usize;
	while r < 8 {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 4], vdupq_n_u32(63)));
		_o.0[r] = if r < 4 {
			let big = vcgeq_s32(c, vdupq_n_s32(32));
			vbslq_u32(big, sr(a[r + 4], vsubq_s32(c, vdupq_n_s32(32))), vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + 4], vsubq_s32(vdupq_n_s32(32), c))))
		} else {
			sr(a[r], c)
		};
		r += 1;
	}
	_o
}
/// Each lane's signed 32-bit value as 64 bits.
#[inline(always)]
pub unsafe fn sx64(a: R<4>) -> R<8> {
	{ let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = if r < 4 { a[r] } else { vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(a[r - 4]))) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn lt64(a: R<8>, b: R<8>) -> R<4> {
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = vlt64q_u32(a[r], a[r + 4], b[r], b[r + 4]); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn lt64s(a: R<8>, b: R<8>) -> R<4> {
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = vlt64sq_u32(a[r], a[r + 4], b[r], b[r + 4]); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn ge64(a: R<8>, b: R<8>) -> R<4> {
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = vmvnq_u32(vlt64q_u32(a[r], a[r + 4], b[r], b[r + 4])); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn ge64s(a: R<8>, b: R<8>) -> R<4> {
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = vmvnq_u32(vlt64sq_u32(a[r], a[r + 4], b[r], b[r + 4])); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn eq64(a: R<8>, b: R<8>) -> R<4> {
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = veq64q_u32(a[r], a[r + 4], b[r], b[r + 4]); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn ne64(a: R<8>, b: R<8>) -> R<4> {
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = vmvnq_u32(veq64q_u32(a[r], a[r + 4], b[r], b[r + 4])); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn cat_w(a: R<4>, b: R<4>) -> R<8> {
	{ let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = if r < 4 { a[r] } else { b[r - 4] }; r += 1; } _o }
}
/// Registers' lanes as words, and words as registers' lanes.
#[inline(always)]
pub unsafe fn words4(a: R<4>) -> [u32; 16] {
    core::mem::transmute::<R<4>, [u32; 16]>(a)
}
#[inline(always)]
pub unsafe fn regs4(a: [u32; 16]) -> R<4> {
    core::mem::transmute::<[u32; 16], R<4>>(a)
}
#[inline(always)]
pub unsafe fn words8(a: R<8>) -> [u32; 32] {
    core::mem::transmute::<R<8>, [u32; 32]>(a)
}
#[inline(always)]
pub unsafe fn regs8(a: [u32; 32]) -> R<8> {
    core::mem::transmute::<[u32; 32], R<8>>(a)
}
