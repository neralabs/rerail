//! The prelude of every kernel's Rust at 32 lanes on NEON (8 registers a value), written by rerail-ukl-vec's Rust
//! (`rs::prelude`): do not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _checked_in_one` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use core::arch::aarch64::*;

/// Lane `j`'s index in its register's `j`: `[0, 1, 2, 3]`, then `[4, 5, 6, 7]`, ...: a chunk's lanes.
pub const LANE: [[u32; 4]; 8] = [[0, 1, 2, 3], [4, 5, 6, 7], [8, 9, 10, 11], [12, 13, 14, 15], [16, 17, 18, 19], [20, 21, 22, 23], [24, 25, 26, 27], [28, 29, 30, 31]];

/// Registers: a value's lanes, `8` of them each lane's 32 bits, `16` each lane's 64 (its low halves, then its high).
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
		unsafe { add64_n(self, b) }
	}
}
impl core::ops::Sub for R<4> {
	type Output = R<4>;
	#[inline(always)]
	fn sub(self, b: R<4>) -> R<4> {
		unsafe { sub64_n(self, b) }
	}
}
impl core::ops::Mul for R<4> {
	type Output = R<4>;
	#[inline(always)]
	fn mul(self, b: R<4>) -> R<4> {
		unsafe { mul64_n(self, b) }
	}
}
pub const Z8: R<8> = R([Z; 8]);
pub const Z16: R<16> = R([Z; 16]);
pub const Z2: R<2> = R([Z; 2]);
pub const Z4: R<4> = R([Z; 4]);

/// Whether a lane of mask `k` is on: a comparison of its bits, which the compiler folds where it knows `k`.
#[inline(always)]
pub unsafe fn any(k: &R<8>) -> bool {
    let mut x = k[0];
    for r in 1..8 {
        x = vorrq_u32(x, k[r]);
    }
    core::mem::transmute::<uint32x4_t, u128>(x) != 0
}

/// Whether every lane of mask `k` is on, the same way.
#[inline(always)]
pub unsafe fn all(k: &R<8>) -> bool {
    let mut x = k[0];
    for r in 1..8 {
        x = vandq_u32(x, k[r]);
    }
    core::mem::transmute::<uint32x4_t, u128>(x) == u128::MAX
}

/// Mask `k`'s lanes as bits, lane `j` bit `j`.
#[inline(always)]
pub unsafe fn bits(k: &R<8>) -> u32 {
    let u0 = vuzp1q_u16(vreinterpretq_u16_u32(k[0]), vreinterpretq_u16_u32(k[1]));
let u1 = vuzp1q_u16(vreinterpretq_u16_u32(k[2]), vreinterpretq_u16_u32(k[3]));
let u2 = vuzp1q_u16(vreinterpretq_u16_u32(k[4]), vreinterpretq_u16_u32(k[5]));
let u3 = vuzp1q_u16(vreinterpretq_u16_u32(k[6]), vreinterpretq_u16_u32(k[7]));
let b0 = vuzp1q_u8(vreinterpretq_u8_u16(u0), vreinterpretq_u8_u16(u1));
let b1 = vuzp1q_u8(vreinterpretq_u8_u16(u2), vreinterpretq_u8_u16(u3));
let w = vld1q_u8([1u8, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128].as_ptr());
let p0 = vpaddq_u8(vandq_u8(b0, w), vandq_u8(b1, w));
let p1 = vpaddq_u8(p0, p0);
let p2 = vpaddq_u8(p1, p1);
vgetq_lane_u32(vreinterpretq_u32_u8(p2), 0)
}

/// The largest and the least of the lanes of `a`; the largest of those mask `k` has on (0 for one off).
#[inline(always)]
pub unsafe fn maxv(a: &R<8>) -> u32 {
    let mut m = a[0];
    for r in 1..8 {
        m = vmaxq_u32(m, a[r]);
    }
    vmaxvq_u32(m)
}
#[inline(always)]
pub unsafe fn minv(a: &R<8>) -> u32 {
    let mut m = a[0];
    for r in 1..8 {
        m = vminq_u32(m, a[r]);
    }
    vminvq_u32(m)
}
#[inline(always)]
pub unsafe fn maxv_on(k: &R<8>, a: &R<8>) -> u32 {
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
pub unsafe fn splat(x: u32) -> R<8> {
	R([vdupq_n_u32(x); 8])
}
/// A 64-bit value in every lane: its halves.
#[inline(always)]
pub unsafe fn splat64(v: u64) -> R<16> {
	{ let mut _o = R([Z; 16]); let mut r = 0usize; while r < 16 { _o.0[r] = vdupq_n_u32(if r < 8 { v as u32 } else { (v >> 32) as u32 }); r += 1; } _o }
}
/// Lanes `f + j`.
#[inline(always)]
pub unsafe fn iota(f: u32) -> R<8> {
	{ let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = vaddq_u32(vdupq_n_u32(f), vld1q_u32(LANE[r].as_ptr())); r += 1; } _o }
}
/// An array's first registers, and those from its 8th (a 64-bit value's halves).
#[inline(always)]
pub unsafe fn lo<const N: usize, const M: usize>(a: R<M>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = a[r]; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn hi<const N: usize, const M: usize>(a: R<M>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = a[r + 8]; r += 1; } _o }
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
pub unsafe fn ix_on(k: R<8>, a: R<8>) -> R<8> {
	let s = vdupq_n_u32(maxv_on(&k, &a));
	{ let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = vbslq_u32(k[r], a[r], s); r += 1; } _o }
}
#[inline]
pub unsafe fn ld_u8(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	let a = words8(ix);
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (b.add(a[j] as usize * s) as *const u8).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline]
pub unsafe fn ld_i8(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	let a = words8(ix);
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (b.add(a[j] as usize * s) as *const i8).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs8(g)
}
#[inline]
pub unsafe fn ld_u16(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	let a = words8(ix);
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (b.add(a[j] as usize * s) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline]
pub unsafe fn ld_i16(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	let a = words8(ix);
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (b.add(a[j] as usize * s) as *const i16).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs8(g)
}
#[inline]
pub unsafe fn ld_u32(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	let a = words8(ix);
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (b.add(a[j] as usize * s) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline]
pub unsafe fn ld_u64(b: *const u8, ix: R<8>, s: usize) -> R<16> {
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
pub unsafe fn ldj_u8(mut at: impl FnMut(usize) -> *const u8) -> R<8> {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u8).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline(always)]
pub unsafe fn lda_u8(a: R<16>, k: R<8>) -> R<8> {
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
pub unsafe fn lda_u8_o(a: R<16>, k: R<8>) -> R<8> {
	lda_u8_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15], k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7])
}
#[inline(never)]
unsafe extern "C" fn lda_u8_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, k4: uint32x4_t, k5: uint32x4_t, k6: uint32x4_t, k7: uint32x4_t) -> R<8> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	let k = R([k0, k1, k2, k3, k4, k5, k6, k7]);
	lda_u8(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_u8(a: R<16>) -> R<8> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const u8).read_unaligned();
		return splat(v as u32);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 8]));
	ldj_u8(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_u8_o(a: R<16>) -> R<8> {
	ldaf_u8_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15])
}
#[inline(never)]
unsafe extern "C" fn ldaf_u8_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t) -> R<8> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	ldaf_u8(a)
}
#[inline(always)]
pub unsafe fn ldg_u8(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	ld_u8(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_u8_o(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	ldg_u8_c(b, ix[0], ix[1], ix[2], ix[3], ix[4], ix[5], ix[6], ix[7], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_u8_c(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, ix4: uint32x4_t, ix5: uint32x4_t, ix6: uint32x4_t, ix7: uint32x4_t, s: usize) -> R<8> {
	let ix = R([ix0, ix1, ix2, ix3, ix4, ix5, ix6, ix7]);
	ldg_u8(b, ix, s)
}
#[inline]
pub unsafe fn stj_u8(k: R<8>, v: R<8>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words8(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u8).write_unaligned(x[j] as u8);
	}
}
#[inline]
pub unsafe fn stjf_u8(v: R<8>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words8(v);
	for j in 0..32 {
		(at(j) as *mut u8).write_unaligned(x[j] as u8);
	}
}
#[inline(always)]
pub unsafe fn sta_u8(a: R<16>, k: R<8>, v: R<8>) {
	let at = addrs_w(a, k);
	stj_u8(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn sta_u8_o(a: R<16>, k: R<8>, v: R<8>) {
	sta_u8_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15], k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
}
#[inline(never)]
unsafe extern "C" fn sta_u8_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, k4: uint32x4_t, k5: uint32x4_t, k6: uint32x4_t, k7: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t) {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	let k = R([k0, k1, k2, k3, k4, k5, k6, k7]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7]);
	sta_u8(a, k, v)
}
#[inline(always)]
pub unsafe fn staf_u8(a: R<16>, v: R<8>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 8]));
	stjf_u8(v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn staf_u8_o(a: R<16>, v: R<8>) {
	staf_u8_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15], v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
}
#[inline(never)]
unsafe extern "C" fn staf_u8_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t) {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7]);
	staf_u8(a, v)
}
#[inline(always)]
pub unsafe fn stg_u8(b: *mut u8, ix: R<8>, s: usize, k: R<8>, v: R<8>) {
	let i = words8(ix);
	stj_u8(k, v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stg_u8_o(b: *mut u8, ix: R<8>, s: usize, k: R<8>, v: R<8>) {
	stg_u8_c(b, ix[0], ix[1], ix[2], ix[3], ix[4], ix[5], ix[6], ix[7], s, k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
}
#[inline(never)]
unsafe extern "C" fn stg_u8_c(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, ix4: uint32x4_t, ix5: uint32x4_t, ix6: uint32x4_t, ix7: uint32x4_t, s: usize, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, k4: uint32x4_t, k5: uint32x4_t, k6: uint32x4_t, k7: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t) {
	let ix = R([ix0, ix1, ix2, ix3, ix4, ix5, ix6, ix7]);
	let k = R([k0, k1, k2, k3, k4, k5, k6, k7]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7]);
	stg_u8(b, ix, s, k, v)
}
#[inline(always)]
pub unsafe fn stgf_u8(b: *mut u8, ix: R<8>, s: usize, v: R<8>) {
	let i = words8(ix);
	stjf_u8(v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stgf_u8_o(b: *mut u8, ix: R<8>, s: usize, v: R<8>) {
	stgf_u8_c(b, ix[0], ix[1], ix[2], ix[3], ix[4], ix[5], ix[6], ix[7], s, v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
}
#[inline(never)]
unsafe extern "C" fn stgf_u8_c(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, ix4: uint32x4_t, ix5: uint32x4_t, ix6: uint32x4_t, ix7: uint32x4_t, s: usize, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t) {
	let ix = R([ix0, ix1, ix2, ix3, ix4, ix5, ix6, ix7]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7]);
	stgf_u8(b, ix, s, v)
}
#[inline]
pub unsafe fn ldj_i8(mut at: impl FnMut(usize) -> *const u8) -> R<8> {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const i8).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs8(g)
}
#[inline(always)]
pub unsafe fn lda_i8(a: R<16>, k: R<8>) -> R<8> {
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
pub unsafe fn lda_i8_o(a: R<16>, k: R<8>) -> R<8> {
	lda_i8_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15], k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7])
}
#[inline(never)]
unsafe extern "C" fn lda_i8_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, k4: uint32x4_t, k5: uint32x4_t, k6: uint32x4_t, k7: uint32x4_t) -> R<8> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	let k = R([k0, k1, k2, k3, k4, k5, k6, k7]);
	lda_i8(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_i8(a: R<16>) -> R<8> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const i8).read_unaligned();
		return splat(v as i32 as u32);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 8]));
	ldj_i8(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_i8_o(a: R<16>) -> R<8> {
	ldaf_i8_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15])
}
#[inline(never)]
unsafe extern "C" fn ldaf_i8_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t) -> R<8> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	ldaf_i8(a)
}
#[inline(always)]
pub unsafe fn ldg_i8(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	ld_i8(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_i8_o(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	ldg_i8_c(b, ix[0], ix[1], ix[2], ix[3], ix[4], ix[5], ix[6], ix[7], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_i8_c(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, ix4: uint32x4_t, ix5: uint32x4_t, ix6: uint32x4_t, ix7: uint32x4_t, s: usize) -> R<8> {
	let ix = R([ix0, ix1, ix2, ix3, ix4, ix5, ix6, ix7]);
	ldg_i8(b, ix, s)
}
#[inline]
pub unsafe fn ldj_u16(mut at: impl FnMut(usize) -> *const u8) -> R<8> {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline(always)]
pub unsafe fn lda_u16(a: R<16>, k: R<8>) -> R<8> {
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
pub unsafe fn lda_u16_o(a: R<16>, k: R<8>) -> R<8> {
	lda_u16_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15], k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7])
}
#[inline(never)]
unsafe extern "C" fn lda_u16_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, k4: uint32x4_t, k5: uint32x4_t, k6: uint32x4_t, k7: uint32x4_t) -> R<8> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	let k = R([k0, k1, k2, k3, k4, k5, k6, k7]);
	lda_u16(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_u16(a: R<16>) -> R<8> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const u16).read_unaligned();
		return splat(v as u32);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 8]));
	ldj_u16(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_u16_o(a: R<16>) -> R<8> {
	ldaf_u16_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15])
}
#[inline(never)]
unsafe extern "C" fn ldaf_u16_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t) -> R<8> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	ldaf_u16(a)
}
#[inline(always)]
pub unsafe fn ldg_u16(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	ld_u16(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_u16_o(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	ldg_u16_c(b, ix[0], ix[1], ix[2], ix[3], ix[4], ix[5], ix[6], ix[7], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_u16_c(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, ix4: uint32x4_t, ix5: uint32x4_t, ix6: uint32x4_t, ix7: uint32x4_t, s: usize) -> R<8> {
	let ix = R([ix0, ix1, ix2, ix3, ix4, ix5, ix6, ix7]);
	ldg_u16(b, ix, s)
}
#[inline]
pub unsafe fn stj_u16(k: R<8>, v: R<8>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words8(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u16).write_unaligned(x[j] as u16);
	}
}
#[inline]
pub unsafe fn stjf_u16(v: R<8>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words8(v);
	for j in 0..32 {
		(at(j) as *mut u16).write_unaligned(x[j] as u16);
	}
}
#[inline(always)]
pub unsafe fn sta_u16(a: R<16>, k: R<8>, v: R<8>) {
	let at = addrs_w(a, k);
	stj_u16(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn sta_u16_o(a: R<16>, k: R<8>, v: R<8>) {
	sta_u16_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15], k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
}
#[inline(never)]
unsafe extern "C" fn sta_u16_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, k4: uint32x4_t, k5: uint32x4_t, k6: uint32x4_t, k7: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t) {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	let k = R([k0, k1, k2, k3, k4, k5, k6, k7]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7]);
	sta_u16(a, k, v)
}
#[inline(always)]
pub unsafe fn staf_u16(a: R<16>, v: R<8>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 8]));
	stjf_u16(v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn staf_u16_o(a: R<16>, v: R<8>) {
	staf_u16_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15], v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
}
#[inline(never)]
unsafe extern "C" fn staf_u16_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t) {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7]);
	staf_u16(a, v)
}
#[inline(always)]
pub unsafe fn stg_u16(b: *mut u8, ix: R<8>, s: usize, k: R<8>, v: R<8>) {
	let i = words8(ix);
	stj_u16(k, v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stg_u16_o(b: *mut u8, ix: R<8>, s: usize, k: R<8>, v: R<8>) {
	stg_u16_c(b, ix[0], ix[1], ix[2], ix[3], ix[4], ix[5], ix[6], ix[7], s, k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
}
#[inline(never)]
unsafe extern "C" fn stg_u16_c(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, ix4: uint32x4_t, ix5: uint32x4_t, ix6: uint32x4_t, ix7: uint32x4_t, s: usize, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, k4: uint32x4_t, k5: uint32x4_t, k6: uint32x4_t, k7: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t) {
	let ix = R([ix0, ix1, ix2, ix3, ix4, ix5, ix6, ix7]);
	let k = R([k0, k1, k2, k3, k4, k5, k6, k7]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7]);
	stg_u16(b, ix, s, k, v)
}
#[inline(always)]
pub unsafe fn stgf_u16(b: *mut u8, ix: R<8>, s: usize, v: R<8>) {
	let i = words8(ix);
	stjf_u16(v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stgf_u16_o(b: *mut u8, ix: R<8>, s: usize, v: R<8>) {
	stgf_u16_c(b, ix[0], ix[1], ix[2], ix[3], ix[4], ix[5], ix[6], ix[7], s, v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
}
#[inline(never)]
unsafe extern "C" fn stgf_u16_c(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, ix4: uint32x4_t, ix5: uint32x4_t, ix6: uint32x4_t, ix7: uint32x4_t, s: usize, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t) {
	let ix = R([ix0, ix1, ix2, ix3, ix4, ix5, ix6, ix7]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7]);
	stgf_u16(b, ix, s, v)
}
#[inline]
pub unsafe fn ldj_i16(mut at: impl FnMut(usize) -> *const u8) -> R<8> {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const i16).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs8(g)
}
#[inline(always)]
pub unsafe fn lda_i16(a: R<16>, k: R<8>) -> R<8> {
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
pub unsafe fn lda_i16_o(a: R<16>, k: R<8>) -> R<8> {
	lda_i16_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15], k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7])
}
#[inline(never)]
unsafe extern "C" fn lda_i16_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, k4: uint32x4_t, k5: uint32x4_t, k6: uint32x4_t, k7: uint32x4_t) -> R<8> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	let k = R([k0, k1, k2, k3, k4, k5, k6, k7]);
	lda_i16(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_i16(a: R<16>) -> R<8> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const i16).read_unaligned();
		return splat(v as i32 as u32);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 8]));
	ldj_i16(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_i16_o(a: R<16>) -> R<8> {
	ldaf_i16_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15])
}
#[inline(never)]
unsafe extern "C" fn ldaf_i16_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t) -> R<8> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	ldaf_i16(a)
}
#[inline(always)]
pub unsafe fn ldg_i16(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	ld_i16(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_i16_o(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	ldg_i16_c(b, ix[0], ix[1], ix[2], ix[3], ix[4], ix[5], ix[6], ix[7], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_i16_c(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, ix4: uint32x4_t, ix5: uint32x4_t, ix6: uint32x4_t, ix7: uint32x4_t, s: usize) -> R<8> {
	let ix = R([ix0, ix1, ix2, ix3, ix4, ix5, ix6, ix7]);
	ldg_i16(b, ix, s)
}
#[inline]
pub unsafe fn ldj_u32(mut at: impl FnMut(usize) -> *const u8) -> R<8> {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline(always)]
pub unsafe fn lda_u32(a: R<16>, k: R<8>) -> R<8> {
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
pub unsafe fn lda_u32_o(a: R<16>, k: R<8>) -> R<8> {
	lda_u32_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15], k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7])
}
#[inline(never)]
unsafe extern "C" fn lda_u32_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, k4: uint32x4_t, k5: uint32x4_t, k6: uint32x4_t, k7: uint32x4_t) -> R<8> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	let k = R([k0, k1, k2, k3, k4, k5, k6, k7]);
	lda_u32(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_u32(a: R<16>) -> R<8> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const u32).read_unaligned();
		return splat(v as u32);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 8]));
	ldj_u32(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_u32_o(a: R<16>) -> R<8> {
	ldaf_u32_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15])
}
#[inline(never)]
unsafe extern "C" fn ldaf_u32_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t) -> R<8> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	ldaf_u32(a)
}
#[inline(always)]
pub unsafe fn ldg_u32(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	ld_u32(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_u32_o(b: *const u8, ix: R<8>, s: usize) -> R<8> {
	ldg_u32_c(b, ix[0], ix[1], ix[2], ix[3], ix[4], ix[5], ix[6], ix[7], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_u32_c(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, ix4: uint32x4_t, ix5: uint32x4_t, ix6: uint32x4_t, ix7: uint32x4_t, s: usize) -> R<8> {
	let ix = R([ix0, ix1, ix2, ix3, ix4, ix5, ix6, ix7]);
	ldg_u32(b, ix, s)
}
#[inline]
pub unsafe fn stj_u32(k: R<8>, v: R<8>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words8(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u32).write_unaligned(x[j] as u32);
	}
}
#[inline]
pub unsafe fn stjf_u32(v: R<8>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words8(v);
	for j in 0..32 {
		(at(j) as *mut u32).write_unaligned(x[j] as u32);
	}
}
#[inline(always)]
pub unsafe fn sta_u32(a: R<16>, k: R<8>, v: R<8>) {
	let at = addrs_w(a, k);
	stj_u32(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn sta_u32_o(a: R<16>, k: R<8>, v: R<8>) {
	sta_u32_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15], k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
}
#[inline(never)]
unsafe extern "C" fn sta_u32_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, k4: uint32x4_t, k5: uint32x4_t, k6: uint32x4_t, k7: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t) {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	let k = R([k0, k1, k2, k3, k4, k5, k6, k7]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7]);
	sta_u32(a, k, v)
}
#[inline(always)]
pub unsafe fn staf_u32(a: R<16>, v: R<8>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 8]));
	stjf_u32(v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn staf_u32_o(a: R<16>, v: R<8>) {
	staf_u32_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15], v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
}
#[inline(never)]
unsafe extern "C" fn staf_u32_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t) {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7]);
	staf_u32(a, v)
}
#[inline(always)]
pub unsafe fn stg_u32(b: *mut u8, ix: R<8>, s: usize, k: R<8>, v: R<8>) {
	let i = words8(ix);
	stj_u32(k, v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stg_u32_o(b: *mut u8, ix: R<8>, s: usize, k: R<8>, v: R<8>) {
	stg_u32_c(b, ix[0], ix[1], ix[2], ix[3], ix[4], ix[5], ix[6], ix[7], s, k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
}
#[inline(never)]
unsafe extern "C" fn stg_u32_c(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, ix4: uint32x4_t, ix5: uint32x4_t, ix6: uint32x4_t, ix7: uint32x4_t, s: usize, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, k4: uint32x4_t, k5: uint32x4_t, k6: uint32x4_t, k7: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t) {
	let ix = R([ix0, ix1, ix2, ix3, ix4, ix5, ix6, ix7]);
	let k = R([k0, k1, k2, k3, k4, k5, k6, k7]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7]);
	stg_u32(b, ix, s, k, v)
}
#[inline(always)]
pub unsafe fn stgf_u32(b: *mut u8, ix: R<8>, s: usize, v: R<8>) {
	let i = words8(ix);
	stjf_u32(v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stgf_u32_o(b: *mut u8, ix: R<8>, s: usize, v: R<8>) {
	stgf_u32_c(b, ix[0], ix[1], ix[2], ix[3], ix[4], ix[5], ix[6], ix[7], s, v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
}
#[inline(never)]
unsafe extern "C" fn stgf_u32_c(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, ix4: uint32x4_t, ix5: uint32x4_t, ix6: uint32x4_t, ix7: uint32x4_t, s: usize, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t) {
	let ix = R([ix0, ix1, ix2, ix3, ix4, ix5, ix6, ix7]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7]);
	stgf_u32(b, ix, s, v)
}
#[inline]
pub unsafe fn ldj_u64(mut at: impl FnMut(usize) -> *const u8) -> R<16> {
	let mut g = [0u32; 64];
	for j in 0..32 {
		let v = (at(j) as *const u64).read_unaligned();
		g[j] = v as u32;
		g[32 + j] = (v >> 32) as u32;
	}
	regs16(g)
}
#[inline(always)]
pub unsafe fn lda_u64(a: R<16>, k: R<8>) -> R<16> {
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
pub unsafe fn lda_u64_o(a: R<16>, k: R<8>) -> R<16> {
	lda_u64_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15], k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7])
}
#[inline(never)]
unsafe extern "C" fn lda_u64_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, k4: uint32x4_t, k5: uint32x4_t, k6: uint32x4_t, k7: uint32x4_t) -> R<16> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	let k = R([k0, k1, k2, k3, k4, k5, k6, k7]);
	lda_u64(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_u64(a: R<16>) -> R<16> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const u64).read_unaligned();
		return splat64(v);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 8]));
	ldj_u64(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_u64_o(a: R<16>) -> R<16> {
	ldaf_u64_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15])
}
#[inline(never)]
unsafe extern "C" fn ldaf_u64_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t) -> R<16> {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	ldaf_u64(a)
}
#[inline(always)]
pub unsafe fn ldg_u64(b: *const u8, ix: R<8>, s: usize) -> R<16> {
	ld_u64(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_u64_o(b: *const u8, ix: R<8>, s: usize) -> R<16> {
	ldg_u64_c(b, ix[0], ix[1], ix[2], ix[3], ix[4], ix[5], ix[6], ix[7], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_u64_c(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, ix4: uint32x4_t, ix5: uint32x4_t, ix6: uint32x4_t, ix7: uint32x4_t, s: usize) -> R<16> {
	let ix = R([ix0, ix1, ix2, ix3, ix4, ix5, ix6, ix7]);
	ldg_u64(b, ix, s)
}
#[inline]
pub unsafe fn stj_u64(k: R<8>, v: R<16>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words16(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u64).write_unaligned((x[32 + j] as u64) << 32 | x[j] as u64);
	}
}
#[inline]
pub unsafe fn stjf_u64(v: R<16>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words16(v);
	for j in 0..32 {
		(at(j) as *mut u64).write_unaligned((x[32 + j] as u64) << 32 | x[j] as u64);
	}
}
#[inline(always)]
pub unsafe fn sta_u64(a: R<16>, k: R<8>, v: R<16>) {
	let at = addrs_w(a, k);
	stj_u64(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn sta_u64_o(a: R<16>, k: R<8>, v: R<16>) {
	sta_u64_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15], k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10], v[11], v[12], v[13], v[14], v[15])
}
#[inline(never)]
unsafe extern "C" fn sta_u64_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, k4: uint32x4_t, k5: uint32x4_t, k6: uint32x4_t, k7: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t, v8: uint32x4_t, v9: uint32x4_t, v10: uint32x4_t, v11: uint32x4_t, v12: uint32x4_t, v13: uint32x4_t, v14: uint32x4_t, v15: uint32x4_t) {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	let k = R([k0, k1, k2, k3, k4, k5, k6, k7]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15]);
	sta_u64(a, k, v)
}
#[inline(always)]
pub unsafe fn staf_u64(a: R<16>, v: R<16>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 8]));
	stjf_u64(v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn staf_u64_o(a: R<16>, v: R<16>) {
	staf_u64_c(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15], v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10], v[11], v[12], v[13], v[14], v[15])
}
#[inline(never)]
unsafe extern "C" fn staf_u64_c(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, a4: uint32x4_t, a5: uint32x4_t, a6: uint32x4_t, a7: uint32x4_t, a8: uint32x4_t, a9: uint32x4_t, a10: uint32x4_t, a11: uint32x4_t, a12: uint32x4_t, a13: uint32x4_t, a14: uint32x4_t, a15: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t, v8: uint32x4_t, v9: uint32x4_t, v10: uint32x4_t, v11: uint32x4_t, v12: uint32x4_t, v13: uint32x4_t, v14: uint32x4_t, v15: uint32x4_t) {
	let a = R([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15]);
	staf_u64(a, v)
}
#[inline(always)]
pub unsafe fn stg_u64(b: *mut u8, ix: R<8>, s: usize, k: R<8>, v: R<16>) {
	let i = words8(ix);
	stj_u64(k, v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stg_u64_o(b: *mut u8, ix: R<8>, s: usize, k: R<8>, v: R<16>) {
	stg_u64_c(b, ix[0], ix[1], ix[2], ix[3], ix[4], ix[5], ix[6], ix[7], s, k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10], v[11], v[12], v[13], v[14], v[15])
}
#[inline(never)]
unsafe extern "C" fn stg_u64_c(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, ix4: uint32x4_t, ix5: uint32x4_t, ix6: uint32x4_t, ix7: uint32x4_t, s: usize, k0: uint32x4_t, k1: uint32x4_t, k2: uint32x4_t, k3: uint32x4_t, k4: uint32x4_t, k5: uint32x4_t, k6: uint32x4_t, k7: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t, v8: uint32x4_t, v9: uint32x4_t, v10: uint32x4_t, v11: uint32x4_t, v12: uint32x4_t, v13: uint32x4_t, v14: uint32x4_t, v15: uint32x4_t) {
	let ix = R([ix0, ix1, ix2, ix3, ix4, ix5, ix6, ix7]);
	let k = R([k0, k1, k2, k3, k4, k5, k6, k7]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15]);
	stg_u64(b, ix, s, k, v)
}
#[inline(always)]
pub unsafe fn stgf_u64(b: *mut u8, ix: R<8>, s: usize, v: R<16>) {
	let i = words8(ix);
	stjf_u64(v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stgf_u64_o(b: *mut u8, ix: R<8>, s: usize, v: R<16>) {
	stgf_u64_c(b, ix[0], ix[1], ix[2], ix[3], ix[4], ix[5], ix[6], ix[7], s, v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10], v[11], v[12], v[13], v[14], v[15])
}
#[inline(never)]
unsafe extern "C" fn stgf_u64_c(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, ix2: uint32x4_t, ix3: uint32x4_t, ix4: uint32x4_t, ix5: uint32x4_t, ix6: uint32x4_t, ix7: uint32x4_t, s: usize, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t, v4: uint32x4_t, v5: uint32x4_t, v6: uint32x4_t, v7: uint32x4_t, v8: uint32x4_t, v9: uint32x4_t, v10: uint32x4_t, v11: uint32x4_t, v12: uint32x4_t, v13: uint32x4_t, v14: uint32x4_t, v15: uint32x4_t) {
	let ix = R([ix0, ix1, ix2, ix3, ix4, ix5, ix6, ix7]);
	let v = R([v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15]);
	stgf_u64(b, ix, s, v)
}
/// Where a load reads when no lane of its mask runs (a block entered under a uniform branch none of its lanes
/// takes): zeros, as a store's lanes that are off write to a sink. Its loads' constant offsets lie inside it.
pub static NO_LANE: [u8; 4096] = [0; 4096];
/// Each lane's address of its halves `lo` and `hi`; a lane mask `k` has off, `NO_LANE`'s.
#[inline(always)]
pub unsafe fn addrs(lo: R<8>, hi: R<8>, k: R<8>) -> [usize; 32] {
	let z = vdupq_n_u64(NO_LANE.as_ptr() as u64);
	let mut a = [0usize; 32];
	for r in 0..8 {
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
pub unsafe fn all_eq_w(a: R<16>) -> (bool, u64) {
	let (l0, h0) = (vgetq_lane_u32::<0>(a[0]), vgetq_lane_u32::<0>(a[8]));
	let (vl, vh) = (vdupq_n_u32(l0), vdupq_n_u32(h0));
	let mut eq = vandq_u32(vceqq_u32(a[0], vl), vceqq_u32(a[8], vh));
	for r in 1..8 {
		eq = vandq_u32(eq, vandq_u32(vceqq_u32(a[r], vl), vceqq_u32(a[r + 8], vh)));
	}
	(vminvq_u32(eq) != 0, ((h0 as u64) << 32) | (l0 as u64))
}
/// Software L1 prefetch of a uniform pointer `ukl_prefetch`.
#[inline(always)]
pub unsafe fn prefetch_u(_p: *const u8) {}
/// Software L1 prefetch of each active lane's 64-bit pointer `ukl_prefetch`.
#[inline(always)]
pub unsafe fn prefetch_w(_a: R<16>, _k: R<8>) {}
/// Each lane's address of its 64-bit value `a`'s halves `addrs`.
#[inline(always)]
pub unsafe fn addrs_w(a: R<16>, k: R<8>) -> [usize; 32] {
	addrs(lo(a), hi(a), k)
}
/// Whether every active lane of `k` holds the same `u32` value in `v` (empty mask: `true`).
#[inline(always)]
pub unsafe fn all_eq_r(v: &R<8>, k: &R<8>) -> bool {
	let b = bits(k);
	if b == 0 {
		return true;
	}
	let f = b.trailing_zeros() as usize % 32;
	let v0 = vdupq_n_u32(words8(*v)[f]);
	let mut diff = Z8;
	for r in 0..8 {
		diff[r] = vandq_u32(k[r], veorq_u32(v[r], v0));
	}
	!any(&diff)
}
#[inline(always)]
pub unsafe fn bsl_w(k: R<8>, a: R<16>, b: R<16>) -> R<16> {
	{ let mut _o = R([Z; 16]); let mut r = 0usize; while r < 16 { _o.0[r] = vbslq_u32(k[r % 8], a[r], b[r]); r += 1; } _o }
}
/// Each lane's 64-bit values' sum, difference, product, shifts, order and equality, of their halves.
#[inline(always)]
pub unsafe fn add64(a: R<16>, b: R<16>) -> R<16> {
	let mut out = Z16;
	for r in 0..8 {
		let lo = vaddq_u32(a[r], b[r]);
		out[r] = lo;
		out[r + 8] = vadcq_u32(a[r + 8], b[r + 8], vcltq_u32(lo, a[r]));
	}
	out
}
#[inline(always)]
pub unsafe fn sub64(a: R<16>, b: R<16>) -> R<16> {
	{ let mut _o = R([Z; 16]); let mut r = 0usize; while r < 16 { _o.0[r] = if r < 8 { vsubq_u32(a[r], b[r]) } else { vsbcq_u32(a[r], b[r], vcltq_u32(a[r - 8], b[r - 8])) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn mul64(a: R<16>, b: R<16>) -> R<16> {
	let mut out = Z16;
	for r in 0..8 {
		let p0 = vreinterpretq_u32_u64(vmull_u32(vget_low_u32(a[r]), vget_low_u32(b[r])));
		let p1 = vreinterpretq_u32_u64(vmull_high_u32(a[r], b[r]));
		out[r] = vuzp1q_u32(p0, p1);
		out[r + 8] = vmlaq_u32(vmlaq_u32(vuzp2q_u32(p0, p1), a[r], b[r + 8]), b[r], a[r + 8]);
	}
	out
}
#[inline(always)]
pub unsafe fn shl64(a: R<16>, c: u32) -> R<16> {
	let c = c & 63;
	if c == 0 { return a; }
	if c == 32 { return { let mut _o = R([Z; 16]); let mut r = 0usize; while r < 16 { _o.0[r] = if r < 8 { Z } else { a[r - 8] }; r += 1; } _o }; }
	let (s, d) = (vdupq_n_s32(c as i32), vdupq_n_s32(c as i32 - 32));
	{ let mut _o = R([Z; 16]); let mut r = 0usize; while r < 16 { _o.0[r] = if r < 8 { vshlq_u32(a[r], s) } else { vorrq_u32(vshlq_u32(a[r], s), vshlq_u32(a[r - 8], d)) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn shr64(a: R<16>, c: u32) -> R<16> {
	let c = c & 63;
	if c == 0 { return a; }
	if c == 32 { return { let mut _o = R([Z; 16]); let mut r = 0usize; while r < 16 { _o.0[r] = if r < 8 { a[r + 8] } else { Z }; r += 1; } _o }; }
	let (n, u) = (vdupq_n_s32(-(c as i32)), vdupq_n_s32(32 - c as i32));
	{ let mut _o = R([Z; 16]); let mut r = 0usize; while r < 16 { _o.0[r] = if r < 8 { vorrq_u32(vshlq_u32(a[r], n), vshlq_u32(a[r + 8], u)) } else { vshlq_u32(a[r], n) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn sar64(a: R<16>, c: u32) -> R<16> {
	let c = c & 63;
	if c == 0 { return a; }
	let sr = |x: uint32x4_t, k: i32| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vdupq_n_s32(-k)));
	if c >= 32 {
		return { let mut _o = R([Z; 16]); let mut r = 0usize; while r < 16 { _o.0[r] = if r < 8 { sr(a[r + 8], c as i32 - 32) } else { sr(a[r], 31) }; r += 1; } _o };
	}
	{ let mut _o = R([Z; 16]); let mut r = 0usize; while r < 16 { _o.0[r] = if r < 8 { vorrq_u32(vshlq_u32(a[r], vdupq_n_s32(-(c as i32))), vshlq_u32(a[r + 8], vdupq_n_s32(32 - c as i32))) } else { sr(a[r], c as i32) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn shlv64(a: R<16>, c: R<8>) -> R<16> {
	let mut _o = R([Z; 16]);
	let mut r = 0usize;
	while r < 16 {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 8], vdupq_n_u32(63)));
		_o.0[r] = if r < 8 { vshlq_u32(a[r], c) } else { vorrq_u32(vshlq_u32(a[r], c), vshlq_u32(a[r - 8], vsubq_s32(c, vdupq_n_s32(32)))) };
		r += 1;
	}
	_o
}
#[inline(always)]
pub unsafe fn shrv64(a: R<16>, c: R<8>) -> R<16> {
	let mut _o = R([Z; 16]);
	let mut r = 0usize;
	while r < 16 {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 8], vdupq_n_u32(63)));
		_o.0[r] = if r < 8 { vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + 8], vsubq_s32(vdupq_n_s32(32), c))) } else { vshlq_u32(a[r], vnegq_s32(c)) };
		r += 1;
	}
	_o
}
#[inline(always)]
pub unsafe fn sarv64(a: R<16>, c: R<8>) -> R<16> {
	let sr = |x: uint32x4_t, k: int32x4_t| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vnegq_s32(k)));
	let mut _o = R([Z; 16]);
	let mut r = 0usize;
	while r < 16 {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 8], vdupq_n_u32(63)));
		_o.0[r] = if r < 8 {
			let big = vcgeq_s32(c, vdupq_n_s32(32));
			vbslq_u32(big, sr(a[r + 8], vsubq_s32(c, vdupq_n_s32(32))), vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + 8], vsubq_s32(vdupq_n_s32(32), c))))
		} else {
			sr(a[r], c)
		};
		r += 1;
	}
	_o
}
/// Each lane's signed 32-bit value as 64 bits.
#[inline(always)]
pub unsafe fn sx64(a: R<8>) -> R<16> {
	{ let mut _o = R([Z; 16]); let mut r = 0usize; while r < 16 { _o.0[r] = if r < 8 { a[r] } else { vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(a[r - 8]))) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn lt64(a: R<16>, b: R<16>) -> R<8> {
	{ let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = vlt64q_u32(a[r], a[r + 8], b[r], b[r + 8]); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn lt64s(a: R<16>, b: R<16>) -> R<8> {
	{ let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = vlt64sq_u32(a[r], a[r + 8], b[r], b[r + 8]); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn ge64(a: R<16>, b: R<16>) -> R<8> {
	{ let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = vmvnq_u32(vlt64q_u32(a[r], a[r + 8], b[r], b[r + 8])); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn ge64s(a: R<16>, b: R<16>) -> R<8> {
	{ let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = vmvnq_u32(vlt64sq_u32(a[r], a[r + 8], b[r], b[r + 8])); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn eq64(a: R<16>, b: R<16>) -> R<8> {
	{ let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = veq64q_u32(a[r], a[r + 8], b[r], b[r + 8]); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn ne64(a: R<16>, b: R<16>) -> R<8> {
	{ let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = vmvnq_u32(veq64q_u32(a[r], a[r + 8], b[r], b[r + 8])); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn cat_w(a: R<8>, b: R<8>) -> R<16> {
	{ let mut _o = R([Z; 16]); let mut r = 0usize; while r < 16 { _o.0[r] = if r < 8 { a[r] } else { b[r - 8] }; r += 1; } _o }
}
/// Registers' lanes as words, and words as registers' lanes.
#[inline(always)]
pub unsafe fn words8(a: R<8>) -> [u32; 32] {
    core::mem::transmute::<R<8>, [u32; 32]>(a)
}
#[inline(always)]
pub unsafe fn regs8(a: [u32; 32]) -> R<8> {
    core::mem::transmute::<[u32; 32], R<8>>(a)
}
#[inline(always)]
pub unsafe fn words16(a: R<16>) -> [u32; 64] {
    core::mem::transmute::<R<16>, [u32; 64]>(a)
}
#[inline(always)]
pub unsafe fn regs16(a: [u32; 64]) -> R<16> {
    core::mem::transmute::<[u32; 64], R<16>>(a)
}
/// The prelude at 8 lanes, for a call that runs a chunk of 8 at a time.
pub const LANE_N: [[u32; 4]; 2] = [[0, 1, 2, 3], [4, 5, 6, 7]];
/// Whether a lane of mask `k` is on: a comparison of its bits_n, which the compiler folds where it knows `k`.
#[inline(always)]
pub unsafe fn any_n(k: &R<2>) -> bool {
    let mut x = k[0];
    for r in 1..2 {
        x = vorrq_u32(x, k[r]);
    }
    core::mem::transmute::<uint32x4_t, u128>(x) != 0
}

/// Whether every lane of mask `k` is on, the same way.
#[inline(always)]
pub unsafe fn all_n(k: &R<2>) -> bool {
    let mut x = k[0];
    for r in 1..2 {
        x = vandq_u32(x, k[r]);
    }
    core::mem::transmute::<uint32x4_t, u128>(x) == u128::MAX
}

/// Mask `k`'s lanes as bits_n, lane `j` bit `j`.
#[inline(always)]
pub unsafe fn bits_n(k: &R<2>) -> u32 {
    let u0 = vuzp1q_u16(vreinterpretq_u16_u32(k[0]), vreinterpretq_u16_u32(k[1]));
let w = vld1q_u16([1u16, 2, 4, 8, 16, 32, 64, 128].as_ptr());
vaddvq_u16(vandq_u16(u0, w)) as u32
}

/// The largest and the least of the lanes of `a`; the largest of those mask `k` has on (0 for one off).
#[inline(always)]
pub unsafe fn maxv_n(a: &R<2>) -> u32 {
    let mut m = a[0];
    for r in 1..2 {
        m = vmaxq_u32(m, a[r]);
    }
    vmaxvq_u32(m)
}
#[inline(always)]
pub unsafe fn minv_n(a: &R<2>) -> u32 {
    let mut m = a[0];
    for r in 1..2 {
        m = vminq_u32(m, a[r]);
    }
    vminvq_u32(m)
}
#[inline(always)]
pub unsafe fn maxv_on_n(k: &R<2>, a: &R<2>) -> u32 {
    let mut m = vandq_u32(k[0], a[0]);
    for r in 1..2 {
        m = vmaxq_u32(m, vandq_u32(k[r], a[r]));
    }
    vmaxvq_u32(m)
}

/// A value in every lane.
#[inline(always)]
pub unsafe fn splat_n(x: u32) -> R<2> {
	R([vdupq_n_u32(x); 2])
}
/// A 64-bit value in every lane: its halves.
#[inline(always)]
pub unsafe fn splat64_n(v: u64) -> R<4> {
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = vdupq_n_u32(if r < 2 { v as u32 } else { (v >> 32) as u32 }); r += 1; } _o }
}
/// Lanes `f + j`.
#[inline(always)]
pub unsafe fn iota_n(f: u32) -> R<2> {
	{ let mut _o = R([Z; 2]); let mut r = 0usize; while r < 2 { _o.0[r] = vaddq_u32(vdupq_n_u32(f), vld1q_u32(LANE_N[r].as_ptr())); r += 1; } _o }
}
/// An array's first registers, and those from its 2th (a 64-bit value's halves).
#[inline(always)]
pub unsafe fn lo_n<const N: usize, const M: usize>(a: R<M>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = a[r]; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn hi_n<const N: usize, const M: usize>(a: R<M>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = a[r + 2]; r += 1; } _o }
}
/// The lanes' indexes `a` where mask `k` is on, else the largest of those (a lane that does not run loads where one that does
/// does).
#[inline(always)]
pub unsafe fn ix_on_n(k: R<2>, a: R<2>) -> R<2> {
	let s = vdupq_n_u32(maxv_on_n(&k, &a));
	{ let mut _o = R([Z; 2]); let mut r = 0usize; while r < 2 { _o.0[r] = vbslq_u32(k[r], a[r], s); r += 1; } _o }
}
#[inline]
pub unsafe fn ld_u8_n(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	let a = words2(ix);
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (b.add(a[j] as usize * s) as *const u8).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline]
pub unsafe fn ld_i8_n(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	let a = words2(ix);
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (b.add(a[j] as usize * s) as *const i8).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs2(g)
}
#[inline]
pub unsafe fn ld_u16_n(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	let a = words2(ix);
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (b.add(a[j] as usize * s) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline]
pub unsafe fn ld_i16_n(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	let a = words2(ix);
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (b.add(a[j] as usize * s) as *const i16).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs2(g)
}
#[inline]
pub unsafe fn ld_u32_n(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	let a = words2(ix);
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (b.add(a[j] as usize * s) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline]
pub unsafe fn ld_u64_n(b: *const u8, ix: R<2>, s: usize) -> R<4> {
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
pub unsafe fn ldj_u8_n(mut at: impl FnMut(usize) -> *const u8) -> R<2> {
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (at(j) as *const u8).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline(always)]
pub unsafe fn lda_u8_n(a: R<4>, k: R<2>) -> R<2> {
	let (eq, p0) = all_eq_w_n(a);
	if eq {
		if !any_n(&k) {
			return splat_n(0);
		}
		let v = (p0 as *const u8).read_unaligned();
		return splat_n(v as u32);
	}
	let at = addrs_w_n(a, k);
	ldj_u8_n(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn lda_u8_o_n(a: R<4>, k: R<2>) -> R<2> {
	lda_u8_c_n(a[0], a[1], a[2], a[3], k[0], k[1])
}
#[inline(never)]
unsafe extern "C" fn lda_u8_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t) -> R<2> {
	let a = R([a0, a1, a2, a3]);
	let k = R([k0, k1]);
	lda_u8_n(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_u8_n(a: R<4>) -> R<2> {
	let (eq, p0) = all_eq_w_n(a);
	if eq {
		let v = (p0 as *const u8).read_unaligned();
		return splat_n(v as u32);
	}
	let at = addrs_w_n(a, R([vdupq_n_u32(u32::MAX); 2]));
	ldj_u8_n(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_u8_o_n(a: R<4>) -> R<2> {
	ldaf_u8_c_n(a[0], a[1], a[2], a[3])
}
#[inline(never)]
unsafe extern "C" fn ldaf_u8_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t) -> R<2> {
	let a = R([a0, a1, a2, a3]);
	ldaf_u8_n(a)
}
#[inline(always)]
pub unsafe fn ldg_u8_n(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ld_u8_n(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_u8_o_n(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ldg_u8_c_n(b, ix[0], ix[1], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_u8_c_n(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, s: usize) -> R<2> {
	let ix = R([ix0, ix1]);
	ldg_u8_n(b, ix, s)
}
#[inline]
pub unsafe fn stj_u8_n(k: R<2>, v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words2(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..8 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u8).write_unaligned(x[j] as u8);
	}
}
#[inline]
pub unsafe fn stjf_u8_n(v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words2(v);
	for j in 0..8 {
		(at(j) as *mut u8).write_unaligned(x[j] as u8);
	}
}
#[inline(always)]
pub unsafe fn sta_u8_n(a: R<4>, k: R<2>, v: R<2>) {
	let at = addrs_w_n(a, k);
	stj_u8_n(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn sta_u8_o_n(a: R<4>, k: R<2>, v: R<2>) {
	sta_u8_c_n(a[0], a[1], a[2], a[3], k[0], k[1], v[0], v[1])
}
#[inline(never)]
unsafe extern "C" fn sta_u8_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t) {
	let a = R([a0, a1, a2, a3]);
	let k = R([k0, k1]);
	let v = R([v0, v1]);
	sta_u8_n(a, k, v)
}
#[inline(always)]
pub unsafe fn staf_u8_n(a: R<4>, v: R<2>) {
	let at = addrs_w_n(a, R([vdupq_n_u32(u32::MAX); 2]));
	stjf_u8_n(v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn staf_u8_o_n(a: R<4>, v: R<2>) {
	staf_u8_c_n(a[0], a[1], a[2], a[3], v[0], v[1])
}
#[inline(never)]
unsafe extern "C" fn staf_u8_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t) {
	let a = R([a0, a1, a2, a3]);
	let v = R([v0, v1]);
	staf_u8_n(a, v)
}
#[inline(always)]
pub unsafe fn stg_u8_n(b: *mut u8, ix: R<2>, s: usize, k: R<2>, v: R<2>) {
	let i = words2(ix);
	stj_u8_n(k, v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stg_u8_o_n(b: *mut u8, ix: R<2>, s: usize, k: R<2>, v: R<2>) {
	stg_u8_c_n(b, ix[0], ix[1], s, k[0], k[1], v[0], v[1])
}
#[inline(never)]
unsafe extern "C" fn stg_u8_c_n(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, s: usize, k0: uint32x4_t, k1: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t) {
	let ix = R([ix0, ix1]);
	let k = R([k0, k1]);
	let v = R([v0, v1]);
	stg_u8_n(b, ix, s, k, v)
}
#[inline(always)]
pub unsafe fn stgf_u8_n(b: *mut u8, ix: R<2>, s: usize, v: R<2>) {
	let i = words2(ix);
	stjf_u8_n(v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stgf_u8_o_n(b: *mut u8, ix: R<2>, s: usize, v: R<2>) {
	stgf_u8_c_n(b, ix[0], ix[1], s, v[0], v[1])
}
#[inline(never)]
unsafe extern "C" fn stgf_u8_c_n(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, s: usize, v0: uint32x4_t, v1: uint32x4_t) {
	let ix = R([ix0, ix1]);
	let v = R([v0, v1]);
	stgf_u8_n(b, ix, s, v)
}
#[inline]
pub unsafe fn ldj_i8_n(mut at: impl FnMut(usize) -> *const u8) -> R<2> {
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (at(j) as *const i8).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs2(g)
}
#[inline(always)]
pub unsafe fn lda_i8_n(a: R<4>, k: R<2>) -> R<2> {
	let (eq, p0) = all_eq_w_n(a);
	if eq {
		if !any_n(&k) {
			return splat_n(0);
		}
		let v = (p0 as *const i8).read_unaligned();
		return splat_n(v as i32 as u32);
	}
	let at = addrs_w_n(a, k);
	ldj_i8_n(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn lda_i8_o_n(a: R<4>, k: R<2>) -> R<2> {
	lda_i8_c_n(a[0], a[1], a[2], a[3], k[0], k[1])
}
#[inline(never)]
unsafe extern "C" fn lda_i8_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t) -> R<2> {
	let a = R([a0, a1, a2, a3]);
	let k = R([k0, k1]);
	lda_i8_n(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_i8_n(a: R<4>) -> R<2> {
	let (eq, p0) = all_eq_w_n(a);
	if eq {
		let v = (p0 as *const i8).read_unaligned();
		return splat_n(v as i32 as u32);
	}
	let at = addrs_w_n(a, R([vdupq_n_u32(u32::MAX); 2]));
	ldj_i8_n(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_i8_o_n(a: R<4>) -> R<2> {
	ldaf_i8_c_n(a[0], a[1], a[2], a[3])
}
#[inline(never)]
unsafe extern "C" fn ldaf_i8_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t) -> R<2> {
	let a = R([a0, a1, a2, a3]);
	ldaf_i8_n(a)
}
#[inline(always)]
pub unsafe fn ldg_i8_n(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ld_i8_n(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_i8_o_n(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ldg_i8_c_n(b, ix[0], ix[1], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_i8_c_n(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, s: usize) -> R<2> {
	let ix = R([ix0, ix1]);
	ldg_i8_n(b, ix, s)
}
#[inline]
pub unsafe fn ldj_u16_n(mut at: impl FnMut(usize) -> *const u8) -> R<2> {
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (at(j) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline(always)]
pub unsafe fn lda_u16_n(a: R<4>, k: R<2>) -> R<2> {
	let (eq, p0) = all_eq_w_n(a);
	if eq {
		if !any_n(&k) {
			return splat_n(0);
		}
		let v = (p0 as *const u16).read_unaligned();
		return splat_n(v as u32);
	}
	let at = addrs_w_n(a, k);
	ldj_u16_n(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn lda_u16_o_n(a: R<4>, k: R<2>) -> R<2> {
	lda_u16_c_n(a[0], a[1], a[2], a[3], k[0], k[1])
}
#[inline(never)]
unsafe extern "C" fn lda_u16_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t) -> R<2> {
	let a = R([a0, a1, a2, a3]);
	let k = R([k0, k1]);
	lda_u16_n(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_u16_n(a: R<4>) -> R<2> {
	let (eq, p0) = all_eq_w_n(a);
	if eq {
		let v = (p0 as *const u16).read_unaligned();
		return splat_n(v as u32);
	}
	let at = addrs_w_n(a, R([vdupq_n_u32(u32::MAX); 2]));
	ldj_u16_n(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_u16_o_n(a: R<4>) -> R<2> {
	ldaf_u16_c_n(a[0], a[1], a[2], a[3])
}
#[inline(never)]
unsafe extern "C" fn ldaf_u16_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t) -> R<2> {
	let a = R([a0, a1, a2, a3]);
	ldaf_u16_n(a)
}
#[inline(always)]
pub unsafe fn ldg_u16_n(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ld_u16_n(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_u16_o_n(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ldg_u16_c_n(b, ix[0], ix[1], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_u16_c_n(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, s: usize) -> R<2> {
	let ix = R([ix0, ix1]);
	ldg_u16_n(b, ix, s)
}
#[inline]
pub unsafe fn stj_u16_n(k: R<2>, v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words2(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..8 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u16).write_unaligned(x[j] as u16);
	}
}
#[inline]
pub unsafe fn stjf_u16_n(v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words2(v);
	for j in 0..8 {
		(at(j) as *mut u16).write_unaligned(x[j] as u16);
	}
}
#[inline(always)]
pub unsafe fn sta_u16_n(a: R<4>, k: R<2>, v: R<2>) {
	let at = addrs_w_n(a, k);
	stj_u16_n(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn sta_u16_o_n(a: R<4>, k: R<2>, v: R<2>) {
	sta_u16_c_n(a[0], a[1], a[2], a[3], k[0], k[1], v[0], v[1])
}
#[inline(never)]
unsafe extern "C" fn sta_u16_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t) {
	let a = R([a0, a1, a2, a3]);
	let k = R([k0, k1]);
	let v = R([v0, v1]);
	sta_u16_n(a, k, v)
}
#[inline(always)]
pub unsafe fn staf_u16_n(a: R<4>, v: R<2>) {
	let at = addrs_w_n(a, R([vdupq_n_u32(u32::MAX); 2]));
	stjf_u16_n(v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn staf_u16_o_n(a: R<4>, v: R<2>) {
	staf_u16_c_n(a[0], a[1], a[2], a[3], v[0], v[1])
}
#[inline(never)]
unsafe extern "C" fn staf_u16_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t) {
	let a = R([a0, a1, a2, a3]);
	let v = R([v0, v1]);
	staf_u16_n(a, v)
}
#[inline(always)]
pub unsafe fn stg_u16_n(b: *mut u8, ix: R<2>, s: usize, k: R<2>, v: R<2>) {
	let i = words2(ix);
	stj_u16_n(k, v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stg_u16_o_n(b: *mut u8, ix: R<2>, s: usize, k: R<2>, v: R<2>) {
	stg_u16_c_n(b, ix[0], ix[1], s, k[0], k[1], v[0], v[1])
}
#[inline(never)]
unsafe extern "C" fn stg_u16_c_n(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, s: usize, k0: uint32x4_t, k1: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t) {
	let ix = R([ix0, ix1]);
	let k = R([k0, k1]);
	let v = R([v0, v1]);
	stg_u16_n(b, ix, s, k, v)
}
#[inline(always)]
pub unsafe fn stgf_u16_n(b: *mut u8, ix: R<2>, s: usize, v: R<2>) {
	let i = words2(ix);
	stjf_u16_n(v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stgf_u16_o_n(b: *mut u8, ix: R<2>, s: usize, v: R<2>) {
	stgf_u16_c_n(b, ix[0], ix[1], s, v[0], v[1])
}
#[inline(never)]
unsafe extern "C" fn stgf_u16_c_n(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, s: usize, v0: uint32x4_t, v1: uint32x4_t) {
	let ix = R([ix0, ix1]);
	let v = R([v0, v1]);
	stgf_u16_n(b, ix, s, v)
}
#[inline]
pub unsafe fn ldj_i16_n(mut at: impl FnMut(usize) -> *const u8) -> R<2> {
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (at(j) as *const i16).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs2(g)
}
#[inline(always)]
pub unsafe fn lda_i16_n(a: R<4>, k: R<2>) -> R<2> {
	let (eq, p0) = all_eq_w_n(a);
	if eq {
		if !any_n(&k) {
			return splat_n(0);
		}
		let v = (p0 as *const i16).read_unaligned();
		return splat_n(v as i32 as u32);
	}
	let at = addrs_w_n(a, k);
	ldj_i16_n(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn lda_i16_o_n(a: R<4>, k: R<2>) -> R<2> {
	lda_i16_c_n(a[0], a[1], a[2], a[3], k[0], k[1])
}
#[inline(never)]
unsafe extern "C" fn lda_i16_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t) -> R<2> {
	let a = R([a0, a1, a2, a3]);
	let k = R([k0, k1]);
	lda_i16_n(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_i16_n(a: R<4>) -> R<2> {
	let (eq, p0) = all_eq_w_n(a);
	if eq {
		let v = (p0 as *const i16).read_unaligned();
		return splat_n(v as i32 as u32);
	}
	let at = addrs_w_n(a, R([vdupq_n_u32(u32::MAX); 2]));
	ldj_i16_n(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_i16_o_n(a: R<4>) -> R<2> {
	ldaf_i16_c_n(a[0], a[1], a[2], a[3])
}
#[inline(never)]
unsafe extern "C" fn ldaf_i16_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t) -> R<2> {
	let a = R([a0, a1, a2, a3]);
	ldaf_i16_n(a)
}
#[inline(always)]
pub unsafe fn ldg_i16_n(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ld_i16_n(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_i16_o_n(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ldg_i16_c_n(b, ix[0], ix[1], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_i16_c_n(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, s: usize) -> R<2> {
	let ix = R([ix0, ix1]);
	ldg_i16_n(b, ix, s)
}
#[inline]
pub unsafe fn ldj_u32_n(mut at: impl FnMut(usize) -> *const u8) -> R<2> {
	let mut g = [0u32; 8];
	for j in 0..8 {
		let v = (at(j) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline(always)]
pub unsafe fn lda_u32_n(a: R<4>, k: R<2>) -> R<2> {
	let (eq, p0) = all_eq_w_n(a);
	if eq {
		if !any_n(&k) {
			return splat_n(0);
		}
		let v = (p0 as *const u32).read_unaligned();
		return splat_n(v as u32);
	}
	let at = addrs_w_n(a, k);
	ldj_u32_n(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn lda_u32_o_n(a: R<4>, k: R<2>) -> R<2> {
	lda_u32_c_n(a[0], a[1], a[2], a[3], k[0], k[1])
}
#[inline(never)]
unsafe extern "C" fn lda_u32_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t) -> R<2> {
	let a = R([a0, a1, a2, a3]);
	let k = R([k0, k1]);
	lda_u32_n(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_u32_n(a: R<4>) -> R<2> {
	let (eq, p0) = all_eq_w_n(a);
	if eq {
		let v = (p0 as *const u32).read_unaligned();
		return splat_n(v as u32);
	}
	let at = addrs_w_n(a, R([vdupq_n_u32(u32::MAX); 2]));
	ldj_u32_n(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_u32_o_n(a: R<4>) -> R<2> {
	ldaf_u32_c_n(a[0], a[1], a[2], a[3])
}
#[inline(never)]
unsafe extern "C" fn ldaf_u32_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t) -> R<2> {
	let a = R([a0, a1, a2, a3]);
	ldaf_u32_n(a)
}
#[inline(always)]
pub unsafe fn ldg_u32_n(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ld_u32_n(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_u32_o_n(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ldg_u32_c_n(b, ix[0], ix[1], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_u32_c_n(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, s: usize) -> R<2> {
	let ix = R([ix0, ix1]);
	ldg_u32_n(b, ix, s)
}
#[inline]
pub unsafe fn stj_u32_n(k: R<2>, v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words2(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..8 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u32).write_unaligned(x[j] as u32);
	}
}
#[inline]
pub unsafe fn stjf_u32_n(v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words2(v);
	for j in 0..8 {
		(at(j) as *mut u32).write_unaligned(x[j] as u32);
	}
}
#[inline(always)]
pub unsafe fn sta_u32_n(a: R<4>, k: R<2>, v: R<2>) {
	let at = addrs_w_n(a, k);
	stj_u32_n(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn sta_u32_o_n(a: R<4>, k: R<2>, v: R<2>) {
	sta_u32_c_n(a[0], a[1], a[2], a[3], k[0], k[1], v[0], v[1])
}
#[inline(never)]
unsafe extern "C" fn sta_u32_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t) {
	let a = R([a0, a1, a2, a3]);
	let k = R([k0, k1]);
	let v = R([v0, v1]);
	sta_u32_n(a, k, v)
}
#[inline(always)]
pub unsafe fn staf_u32_n(a: R<4>, v: R<2>) {
	let at = addrs_w_n(a, R([vdupq_n_u32(u32::MAX); 2]));
	stjf_u32_n(v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn staf_u32_o_n(a: R<4>, v: R<2>) {
	staf_u32_c_n(a[0], a[1], a[2], a[3], v[0], v[1])
}
#[inline(never)]
unsafe extern "C" fn staf_u32_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t) {
	let a = R([a0, a1, a2, a3]);
	let v = R([v0, v1]);
	staf_u32_n(a, v)
}
#[inline(always)]
pub unsafe fn stg_u32_n(b: *mut u8, ix: R<2>, s: usize, k: R<2>, v: R<2>) {
	let i = words2(ix);
	stj_u32_n(k, v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stg_u32_o_n(b: *mut u8, ix: R<2>, s: usize, k: R<2>, v: R<2>) {
	stg_u32_c_n(b, ix[0], ix[1], s, k[0], k[1], v[0], v[1])
}
#[inline(never)]
unsafe extern "C" fn stg_u32_c_n(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, s: usize, k0: uint32x4_t, k1: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t) {
	let ix = R([ix0, ix1]);
	let k = R([k0, k1]);
	let v = R([v0, v1]);
	stg_u32_n(b, ix, s, k, v)
}
#[inline(always)]
pub unsafe fn stgf_u32_n(b: *mut u8, ix: R<2>, s: usize, v: R<2>) {
	let i = words2(ix);
	stjf_u32_n(v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stgf_u32_o_n(b: *mut u8, ix: R<2>, s: usize, v: R<2>) {
	stgf_u32_c_n(b, ix[0], ix[1], s, v[0], v[1])
}
#[inline(never)]
unsafe extern "C" fn stgf_u32_c_n(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, s: usize, v0: uint32x4_t, v1: uint32x4_t) {
	let ix = R([ix0, ix1]);
	let v = R([v0, v1]);
	stgf_u32_n(b, ix, s, v)
}
#[inline]
pub unsafe fn ldj_u64_n(mut at: impl FnMut(usize) -> *const u8) -> R<4> {
	let mut g = [0u32; 16];
	for j in 0..8 {
		let v = (at(j) as *const u64).read_unaligned();
		g[j] = v as u32;
		g[8 + j] = (v >> 32) as u32;
	}
	regs4(g)
}
#[inline(always)]
pub unsafe fn lda_u64_n(a: R<4>, k: R<2>) -> R<4> {
	let (eq, p0) = all_eq_w_n(a);
	if eq {
		if !any_n(&k) {
			return splat64_n(0);
		}
		let v = (p0 as *const u64).read_unaligned();
		return splat64_n(v);
	}
	let at = addrs_w_n(a, k);
	ldj_u64_n(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn lda_u64_o_n(a: R<4>, k: R<2>) -> R<4> {
	lda_u64_c_n(a[0], a[1], a[2], a[3], k[0], k[1])
}
#[inline(never)]
unsafe extern "C" fn lda_u64_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t) -> R<4> {
	let a = R([a0, a1, a2, a3]);
	let k = R([k0, k1]);
	lda_u64_n(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_u64_n(a: R<4>) -> R<4> {
	let (eq, p0) = all_eq_w_n(a);
	if eq {
		let v = (p0 as *const u64).read_unaligned();
		return splat64_n(v);
	}
	let at = addrs_w_n(a, R([vdupq_n_u32(u32::MAX); 2]));
	ldj_u64_n(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_u64_o_n(a: R<4>) -> R<4> {
	ldaf_u64_c_n(a[0], a[1], a[2], a[3])
}
#[inline(never)]
unsafe extern "C" fn ldaf_u64_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t) -> R<4> {
	let a = R([a0, a1, a2, a3]);
	ldaf_u64_n(a)
}
#[inline(always)]
pub unsafe fn ldg_u64_n(b: *const u8, ix: R<2>, s: usize) -> R<4> {
	ld_u64_n(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_u64_o_n(b: *const u8, ix: R<2>, s: usize) -> R<4> {
	ldg_u64_c_n(b, ix[0], ix[1], s)
}
#[inline(never)]
unsafe extern "C" fn ldg_u64_c_n(b: *const u8, ix0: uint32x4_t, ix1: uint32x4_t, s: usize) -> R<4> {
	let ix = R([ix0, ix1]);
	ldg_u64_n(b, ix, s)
}
#[inline]
pub unsafe fn stj_u64_n(k: R<2>, v: R<4>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words4(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..8 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u64).write_unaligned((x[8 + j] as u64) << 32 | x[j] as u64);
	}
}
#[inline]
pub unsafe fn stjf_u64_n(v: R<4>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words4(v);
	for j in 0..8 {
		(at(j) as *mut u64).write_unaligned((x[8 + j] as u64) << 32 | x[j] as u64);
	}
}
#[inline(always)]
pub unsafe fn sta_u64_n(a: R<4>, k: R<2>, v: R<4>) {
	let at = addrs_w_n(a, k);
	stj_u64_n(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn sta_u64_o_n(a: R<4>, k: R<2>, v: R<4>) {
	sta_u64_c_n(a[0], a[1], a[2], a[3], k[0], k[1], v[0], v[1], v[2], v[3])
}
#[inline(never)]
unsafe extern "C" fn sta_u64_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, k0: uint32x4_t, k1: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t) {
	let a = R([a0, a1, a2, a3]);
	let k = R([k0, k1]);
	let v = R([v0, v1, v2, v3]);
	sta_u64_n(a, k, v)
}
#[inline(always)]
pub unsafe fn staf_u64_n(a: R<4>, v: R<4>) {
	let at = addrs_w_n(a, R([vdupq_n_u32(u32::MAX); 2]));
	stjf_u64_n(v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn staf_u64_o_n(a: R<4>, v: R<4>) {
	staf_u64_c_n(a[0], a[1], a[2], a[3], v[0], v[1], v[2], v[3])
}
#[inline(never)]
unsafe extern "C" fn staf_u64_c_n(a0: uint32x4_t, a1: uint32x4_t, a2: uint32x4_t, a3: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t) {
	let a = R([a0, a1, a2, a3]);
	let v = R([v0, v1, v2, v3]);
	staf_u64_n(a, v)
}
#[inline(always)]
pub unsafe fn stg_u64_n(b: *mut u8, ix: R<2>, s: usize, k: R<2>, v: R<4>) {
	let i = words2(ix);
	stj_u64_n(k, v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stg_u64_o_n(b: *mut u8, ix: R<2>, s: usize, k: R<2>, v: R<4>) {
	stg_u64_c_n(b, ix[0], ix[1], s, k[0], k[1], v[0], v[1], v[2], v[3])
}
#[inline(never)]
unsafe extern "C" fn stg_u64_c_n(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, s: usize, k0: uint32x4_t, k1: uint32x4_t, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t) {
	let ix = R([ix0, ix1]);
	let k = R([k0, k1]);
	let v = R([v0, v1, v2, v3]);
	stg_u64_n(b, ix, s, k, v)
}
#[inline(always)]
pub unsafe fn stgf_u64_n(b: *mut u8, ix: R<2>, s: usize, v: R<4>) {
	let i = words2(ix);
	stjf_u64_n(v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stgf_u64_o_n(b: *mut u8, ix: R<2>, s: usize, v: R<4>) {
	stgf_u64_c_n(b, ix[0], ix[1], s, v[0], v[1], v[2], v[3])
}
#[inline(never)]
unsafe extern "C" fn stgf_u64_c_n(b: *mut u8, ix0: uint32x4_t, ix1: uint32x4_t, s: usize, v0: uint32x4_t, v1: uint32x4_t, v2: uint32x4_t, v3: uint32x4_t) {
	let ix = R([ix0, ix1]);
	let v = R([v0, v1, v2, v3]);
	stgf_u64_n(b, ix, s, v)
}
/// Each lane's address of its halves `lo_n` and `hi_n`; a lane mask `k` has off, `NO_LANE`'s.
#[inline(always)]
pub unsafe fn addrs_n(lo_n: R<2>, hi_n: R<2>, k: R<2>) -> [usize; 8] {
	let z = vdupq_n_u64(NO_LANE.as_ptr() as u64);
	let mut a = [0usize; 8];
	for r in 0..2 {
		let (v0, m0) = (vzip1q_u32(lo_n[r], hi_n[r]), vzip1q_u32(k[r], k[r]));
		let (v1, m1) = (vzip2q_u32(lo_n[r], hi_n[r]), vzip2q_u32(k[r], k[r]));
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
pub unsafe fn all_eq_w_n(a: R<4>) -> (bool, u64) {
	let (l0, h0) = (vgetq_lane_u32::<0>(a[0]), vgetq_lane_u32::<0>(a[2]));
	let (vl, vh) = (vdupq_n_u32(l0), vdupq_n_u32(h0));
	let mut eq = vandq_u32(vceqq_u32(a[0], vl), vceqq_u32(a[2], vh));
	for r in 1..2 {
		eq = vandq_u32(eq, vandq_u32(vceqq_u32(a[r], vl), vceqq_u32(a[r + 2], vh)));
	}
	(vminvq_u32(eq) != 0, ((h0 as u64) << 32) | (l0 as u64))
}
/// Software L1 prefetch of a uniform pointer `ukl_prefetch`.
#[inline(always)]
pub unsafe fn prefetch_u_n(_p: *const u8) {}
/// Software L1 prefetch of each active lane's 64-bit pointer `ukl_prefetch`.
#[inline(always)]
pub unsafe fn prefetch_w_n(_a: R<4>, _k: R<2>) {}
/// Each lane's address of its 64-bit value `a`'s halves `addrs_n`.
#[inline(always)]
pub unsafe fn addrs_w_n(a: R<4>, k: R<2>) -> [usize; 8] {
	addrs_n(lo_n(a), hi_n(a), k)
}
/// Whether every active lane of `k` holds the same `u32` value in `v` (empty mask: `true`).
#[inline(always)]
pub unsafe fn all_eq_r_n(v: &R<2>, k: &R<2>) -> bool {
	let b = bits_n(k);
	if b == 0 {
		return true;
	}
	let f = b.trailing_zeros() as usize % 8;
	let v0 = vdupq_n_u32(words2(*v)[f]);
	let mut diff = Z2;
	for r in 0..2 {
		diff[r] = vandq_u32(k[r], veorq_u32(v[r], v0));
	}
	!any_n(&diff)
}
#[inline(always)]
pub unsafe fn bsl_w_n(k: R<2>, a: R<4>, b: R<4>) -> R<4> {
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = vbslq_u32(k[r % 2], a[r], b[r]); r += 1; } _o }
}
/// Each lane's 64-bit values' sum, difference, product, shifts, order and equality, of their halves.
#[inline(always)]
pub unsafe fn add64_n(a: R<4>, b: R<4>) -> R<4> {
	let mut out = Z4;
	for r in 0..2 {
		let lo_n = vaddq_u32(a[r], b[r]);
		out[r] = lo_n;
		out[r + 2] = vadcq_u32(a[r + 2], b[r + 2], vcltq_u32(lo_n, a[r]));
	}
	out
}
#[inline(always)]
pub unsafe fn sub64_n(a: R<4>, b: R<4>) -> R<4> {
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { vsubq_u32(a[r], b[r]) } else { vsbcq_u32(a[r], b[r], vcltq_u32(a[r - 2], b[r - 2])) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn mul64_n(a: R<4>, b: R<4>) -> R<4> {
	let mut out = Z4;
	for r in 0..2 {
		let p0 = vreinterpretq_u32_u64(vmull_u32(vget_low_u32(a[r]), vget_low_u32(b[r])));
		let p1 = vreinterpretq_u32_u64(vmull_high_u32(a[r], b[r]));
		out[r] = vuzp1q_u32(p0, p1);
		out[r + 2] = vmlaq_u32(vmlaq_u32(vuzp2q_u32(p0, p1), a[r], b[r + 2]), b[r], a[r + 2]);
	}
	out
}
#[inline(always)]
pub unsafe fn shl64_n(a: R<4>, c: u32) -> R<4> {
	let c = c & 63;
	if c == 0 { return a; }
	if c == 32 { return { let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { Z } else { a[r - 2] }; r += 1; } _o }; }
	let (s, d) = (vdupq_n_s32(c as i32), vdupq_n_s32(c as i32 - 32));
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { vshlq_u32(a[r], s) } else { vorrq_u32(vshlq_u32(a[r], s), vshlq_u32(a[r - 2], d)) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn shr64_n(a: R<4>, c: u32) -> R<4> {
	let c = c & 63;
	if c == 0 { return a; }
	if c == 32 { return { let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { a[r + 2] } else { Z }; r += 1; } _o }; }
	let (n, u) = (vdupq_n_s32(-(c as i32)), vdupq_n_s32(32 - c as i32));
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { vorrq_u32(vshlq_u32(a[r], n), vshlq_u32(a[r + 2], u)) } else { vshlq_u32(a[r], n) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn sar64_n(a: R<4>, c: u32) -> R<4> {
	let c = c & 63;
	if c == 0 { return a; }
	let sr = |x: uint32x4_t, k: i32| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vdupq_n_s32(-k)));
	if c >= 32 {
		return { let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { sr(a[r + 2], c as i32 - 32) } else { sr(a[r], 31) }; r += 1; } _o };
	}
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { vorrq_u32(vshlq_u32(a[r], vdupq_n_s32(-(c as i32))), vshlq_u32(a[r + 2], vdupq_n_s32(32 - c as i32))) } else { sr(a[r], c as i32) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn shlv64_n(a: R<4>, c: R<2>) -> R<4> {
	let mut _o = R([Z; 4]);
	let mut r = 0usize;
	while r < 4 {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 2], vdupq_n_u32(63)));
		_o.0[r] = if r < 2 { vshlq_u32(a[r], c) } else { vorrq_u32(vshlq_u32(a[r], c), vshlq_u32(a[r - 2], vsubq_s32(c, vdupq_n_s32(32)))) };
		r += 1;
	}
	_o
}
#[inline(always)]
pub unsafe fn shrv64_n(a: R<4>, c: R<2>) -> R<4> {
	let mut _o = R([Z; 4]);
	let mut r = 0usize;
	while r < 4 {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 2], vdupq_n_u32(63)));
		_o.0[r] = if r < 2 { vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + 2], vsubq_s32(vdupq_n_s32(32), c))) } else { vshlq_u32(a[r], vnegq_s32(c)) };
		r += 1;
	}
	_o
}
#[inline(always)]
pub unsafe fn sarv64_n(a: R<4>, c: R<2>) -> R<4> {
	let sr = |x: uint32x4_t, k: int32x4_t| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vnegq_s32(k)));
	let mut _o = R([Z; 4]);
	let mut r = 0usize;
	while r < 4 {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 2], vdupq_n_u32(63)));
		_o.0[r] = if r < 2 {
			let big = vcgeq_s32(c, vdupq_n_s32(32));
			vbslq_u32(big, sr(a[r + 2], vsubq_s32(c, vdupq_n_s32(32))), vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + 2], vsubq_s32(vdupq_n_s32(32), c))))
		} else {
			sr(a[r], c)
		};
		r += 1;
	}
	_o
}
/// Each lane's signed 32-bit value as 64 bits_n.
#[inline(always)]
pub unsafe fn sx64_n(a: R<2>) -> R<4> {
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { a[r] } else { vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(a[r - 2]))) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn lt64_n(a: R<4>, b: R<4>) -> R<2> {
	{ let mut _o = R([Z; 2]); let mut r = 0usize; while r < 2 { _o.0[r] = vlt64q_u32(a[r], a[r + 2], b[r], b[r + 2]); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn lt64s_n(a: R<4>, b: R<4>) -> R<2> {
	{ let mut _o = R([Z; 2]); let mut r = 0usize; while r < 2 { _o.0[r] = vlt64sq_u32(a[r], a[r + 2], b[r], b[r + 2]); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn ge64_n(a: R<4>, b: R<4>) -> R<2> {
	{ let mut _o = R([Z; 2]); let mut r = 0usize; while r < 2 { _o.0[r] = vmvnq_u32(vlt64q_u32(a[r], a[r + 2], b[r], b[r + 2])); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn ge64s_n(a: R<4>, b: R<4>) -> R<2> {
	{ let mut _o = R([Z; 2]); let mut r = 0usize; while r < 2 { _o.0[r] = vmvnq_u32(vlt64sq_u32(a[r], a[r + 2], b[r], b[r + 2])); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn eq64_n(a: R<4>, b: R<4>) -> R<2> {
	{ let mut _o = R([Z; 2]); let mut r = 0usize; while r < 2 { _o.0[r] = veq64q_u32(a[r], a[r + 2], b[r], b[r + 2]); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn ne64_n(a: R<4>, b: R<4>) -> R<2> {
	{ let mut _o = R([Z; 2]); let mut r = 0usize; while r < 2 { _o.0[r] = vmvnq_u32(veq64q_u32(a[r], a[r + 2], b[r], b[r + 2])); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn cat_w_n(a: R<2>, b: R<2>) -> R<4> {
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { a[r] } else { b[r - 2] }; r += 1; } _o }
}
/// Registers' lanes as words, and words as registers' lanes.
#[inline(always)]
pub unsafe fn words2(a: R<2>) -> [u32; 8] {
    core::mem::transmute::<R<2>, [u32; 8]>(a)
}
#[inline(always)]
pub unsafe fn regs2(a: [u32; 8]) -> R<2> {
    core::mem::transmute::<[u32; 8], R<2>>(a)
}
#[inline(always)]
pub unsafe fn words4(a: R<4>) -> [u32; 16] {
    core::mem::transmute::<R<4>, [u32; 16]>(a)
}
#[inline(always)]
pub unsafe fn regs4(a: [u32; 16]) -> R<4> {
    core::mem::transmute::<[u32; 16], R<4>>(a)
}
/// Chunk `c`'s registers of a value, at 8 lanes; the chunks' values joined.
#[inline(always)]
pub unsafe fn n32(a: R<8>, c: usize) -> R<2> {
	{ let mut _o = R([Z; 2]); let mut r = 0usize; while r < 2 { _o.0[r] = a[2 * c + r]; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn n64(a: R<16>, c: usize) -> R<4> {
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = a[2 * c + r % 2 + 8 * (r / 2)]; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn j32(a: [R<2>; 4]) -> R<8> {
	{ let mut _o = R([Z; 8]); let mut r = 0usize; while r < 8 { _o.0[r] = a[r / 2][r % 2]; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn j64(a: [R<4>; 4]) -> R<16> {
	{ let mut _o = R([Z; 16]); let mut r = 0usize; while r < 16 { _o.0[r] = a[r % 8 / 2][r % 2 + 2 * (r / 8)]; r += 1; } _o }
}
