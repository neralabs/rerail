//! The prelude of every kernel's Rust at 32 lanes on AVX-512 (2 registers a value), written by rerail-ukl-vec's Rust
//! (`rs::prelude`): do not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _checked_in_one` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::x86::avx512::*;

/// Lane `j`'s index in its register's `j`: `[0, 1, 2, 3]`, then `[4, 5, 6, 7]`, ...: a chunk's lanes.
pub const LANE: [[u32; 16]; 2] = [[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15], [16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31]];

/// Registers: a value's lanes, `2` of them each lane's 32 bits, `4` each lane's 64 (its low halves, then its high).
/// `&`, `|`, `^` and `!` are each register's; `+`, `-` and `*` each lane's.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct R<const K: usize>(pub [Reg; K]);
impl<const K: usize> core::ops::Deref for R<K> {
	type Target = [Reg; K];
	#[inline(always)]
	fn deref(&self) -> &[Reg; K] {
		&self.0
	}
}
impl<const K: usize> core::ops::DerefMut for R<K> {
	#[inline(always)]
	fn deref_mut(&mut self) -> &mut [Reg; K] {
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
pub const Z2: R<2> = R([Z; 2]);
pub const Z4: R<4> = R([Z; 4]);

/// Whether a lane of mask `k` is on: a comparison of its bits, which the compiler folds where it knows `k`.
#[inline(always)]
pub unsafe fn any(k: &R<2>) -> bool {
    let mut x = k[0];
    for r in 1..2 {
        x = vorrq_u32(x, k[r]);
    }
    vanyq_u32(x)
}

/// Whether every lane of mask `k` is on, the same way.
#[inline(always)]
pub unsafe fn all(k: &R<2>) -> bool {
    let mut x = k[0];
    for r in 1..2 {
        x = vandq_u32(x, k[r]);
    }
    vallq_u32(x)
}

/// Mask `k`'s lanes as bits, lane `j` bit `j`.
#[inline(always)]
pub unsafe fn bits(k: &R<2>) -> u32 {
    let mut b = 0u32;
    for r in 0..2 {
        b |= vmaskq_u32(k[r]) << (16 * r);
    }
    b
}

/// The largest and the least of the lanes of `a`; the largest of those mask `k` has on (0 for one off).
#[inline(always)]
pub unsafe fn maxv(a: &R<2>) -> u32 {
    let mut m = a[0];
    for r in 1..2 {
        m = vmaxq_u32(m, a[r]);
    }
    vmaxvq_u32(m)
}
#[inline(always)]
pub unsafe fn minv(a: &R<2>) -> u32 {
    let mut m = a[0];
    for r in 1..2 {
        m = vminq_u32(m, a[r]);
    }
    vminvq_u32(m)
}
#[inline(always)]
pub unsafe fn maxv_on(k: &R<2>, a: &R<2>) -> u32 {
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
pub unsafe fn vcneq_u32(a: Reg, b: Reg) -> Reg {
	vmvnq_u32(vceqq_u32(a, b))
}
#[inline(always)]
pub unsafe fn vadcq_u32(a: Reg, b: Reg, c: Reg) -> Reg {
	vsubq_u32(vaddq_u32(a, b), c)
}
#[inline(always)]
pub unsafe fn vsbcq_u32(a: Reg, b: Reg, c: Reg) -> Reg {
	vaddq_u32(vsubq_u32(a, b), c)
}
/// The zero register.
pub const Z: Reg = unsafe { core::mem::transmute::<[u32; 16], Reg>([0; 16]) };
/// A value in every lane.
#[inline(always)]
pub unsafe fn splat(x: u32) -> R<2> {
	R([vdupq_n_u32(x); 2])
}
/// A 64-bit value in every lane: its halves.
#[inline(always)]
pub unsafe fn splat64(v: u64) -> R<4> {
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = vdupq_n_u32(if r < 2 { v as u32 } else { (v >> 32) as u32 }); r += 1; } _o }
}
/// Lanes `f + j`.
#[inline(always)]
pub unsafe fn iota(f: u32) -> R<2> {
	{ let mut _o = R([Z; 2]); let mut r = 0usize; while r < 2 { _o.0[r] = vaddq_u32(vdupq_n_u32(f), vld1q_u32(LANE[r].as_ptr())); r += 1; } _o }
}
/// An array's first registers, and those from its 2th (a 64-bit value's halves).
#[inline(always)]
pub unsafe fn lo<const N: usize, const M: usize>(a: R<M>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = a[r]; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn hi<const N: usize, const M: usize>(a: R<M>) -> R<N> {
	{ let mut _o = R([Z; N]); let mut r = 0usize; while r < N { _o.0[r] = a[r + 2]; r += 1; } _o }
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
pub unsafe fn ix_on(k: R<2>, a: R<2>) -> R<2> {
	let s = vdupq_n_u32(maxv_on(&k, &a));
	{ let mut _o = R([Z; 2]); let mut r = 0usize; while r < 2 { _o.0[r] = vbslq_u32(k[r], a[r], s); r += 1; } _o }
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn ld_u8(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	let a = words2(ix);
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (b.add(a[j] as usize * s) as *const u8).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn ld_i8(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	let a = words2(ix);
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (b.add(a[j] as usize * s) as *const i8).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs2(g)
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn ld_u16(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	let a = words2(ix);
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (b.add(a[j] as usize * s) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn ld_i16(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	let a = words2(ix);
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (b.add(a[j] as usize * s) as *const i16).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs2(g)
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn ld_u32(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	let a = words2(ix);
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (b.add(a[j] as usize * s) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn ld_u64(b: *const u8, ix: R<2>, s: usize) -> R<4> {
	let a = words2(ix);
	let mut g = [0u32; 64];
	for j in 0..32 {
		let v = (b.add(a[j] as usize * s) as *const u64).read_unaligned();
		g[j] = v as u32;
		g[32 + j] = (v >> 32) as u32;
	}
	regs4(g)
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn ldj_u8(mut at: impl FnMut(usize) -> *const u8) -> R<2> {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u8).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline(always)]
pub unsafe fn lda_u8(a: R<4>, k: R<2>) -> R<2> {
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
pub unsafe fn lda_u8_o(a: R<4>, k: R<2>) -> R<2> {
	lda_u8(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_u8(a: R<4>) -> R<2> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const u8).read_unaligned();
		return splat(v as u32);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 2]));
	ldj_u8(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_u8_o(a: R<4>) -> R<2> {
	ldaf_u8(a)
}
#[inline(always)]
pub unsafe fn ldg_u8(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ld_u8(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_u8_o(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ldg_u8(b, ix, s)
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn stj_u8(k: R<2>, v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words2(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u8).write_unaligned(x[j] as u8);
	}
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn stjf_u8(v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words2(v);
	for j in 0..32 {
		(at(j) as *mut u8).write_unaligned(x[j] as u8);
	}
}
#[inline(always)]
pub unsafe fn sta_u8(a: R<4>, k: R<2>, v: R<2>) {
	let at = addrs_w(a, k);
	stj_u8(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn sta_u8_o(a: R<4>, k: R<2>, v: R<2>) {
	sta_u8(a, k, v)
}
#[inline(always)]
pub unsafe fn staf_u8(a: R<4>, v: R<2>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 2]));
	stjf_u8(v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn staf_u8_o(a: R<4>, v: R<2>) {
	staf_u8(a, v)
}
#[inline(always)]
pub unsafe fn stg_u8(b: *mut u8, ix: R<2>, s: usize, k: R<2>, v: R<2>) {
	let i = words2(ix);
	stj_u8(k, v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stg_u8_o(b: *mut u8, ix: R<2>, s: usize, k: R<2>, v: R<2>) {
	stg_u8(b, ix, s, k, v)
}
#[inline(always)]
pub unsafe fn stgf_u8(b: *mut u8, ix: R<2>, s: usize, v: R<2>) {
	let i = words2(ix);
	stjf_u8(v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stgf_u8_o(b: *mut u8, ix: R<2>, s: usize, v: R<2>) {
	stgf_u8(b, ix, s, v)
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn ldj_i8(mut at: impl FnMut(usize) -> *const u8) -> R<2> {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const i8).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs2(g)
}
#[inline(always)]
pub unsafe fn lda_i8(a: R<4>, k: R<2>) -> R<2> {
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
pub unsafe fn lda_i8_o(a: R<4>, k: R<2>) -> R<2> {
	lda_i8(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_i8(a: R<4>) -> R<2> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const i8).read_unaligned();
		return splat(v as i32 as u32);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 2]));
	ldj_i8(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_i8_o(a: R<4>) -> R<2> {
	ldaf_i8(a)
}
#[inline(always)]
pub unsafe fn ldg_i8(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ld_i8(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_i8_o(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ldg_i8(b, ix, s)
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn ldj_u16(mut at: impl FnMut(usize) -> *const u8) -> R<2> {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline(always)]
pub unsafe fn lda_u16(a: R<4>, k: R<2>) -> R<2> {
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
pub unsafe fn lda_u16_o(a: R<4>, k: R<2>) -> R<2> {
	lda_u16(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_u16(a: R<4>) -> R<2> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const u16).read_unaligned();
		return splat(v as u32);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 2]));
	ldj_u16(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_u16_o(a: R<4>) -> R<2> {
	ldaf_u16(a)
}
#[inline(always)]
pub unsafe fn ldg_u16(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ld_u16(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_u16_o(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ldg_u16(b, ix, s)
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn stj_u16(k: R<2>, v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words2(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u16).write_unaligned(x[j] as u16);
	}
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn stjf_u16(v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words2(v);
	for j in 0..32 {
		(at(j) as *mut u16).write_unaligned(x[j] as u16);
	}
}
#[inline(always)]
pub unsafe fn sta_u16(a: R<4>, k: R<2>, v: R<2>) {
	let at = addrs_w(a, k);
	stj_u16(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn sta_u16_o(a: R<4>, k: R<2>, v: R<2>) {
	sta_u16(a, k, v)
}
#[inline(always)]
pub unsafe fn staf_u16(a: R<4>, v: R<2>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 2]));
	stjf_u16(v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn staf_u16_o(a: R<4>, v: R<2>) {
	staf_u16(a, v)
}
#[inline(always)]
pub unsafe fn stg_u16(b: *mut u8, ix: R<2>, s: usize, k: R<2>, v: R<2>) {
	let i = words2(ix);
	stj_u16(k, v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stg_u16_o(b: *mut u8, ix: R<2>, s: usize, k: R<2>, v: R<2>) {
	stg_u16(b, ix, s, k, v)
}
#[inline(always)]
pub unsafe fn stgf_u16(b: *mut u8, ix: R<2>, s: usize, v: R<2>) {
	let i = words2(ix);
	stjf_u16(v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stgf_u16_o(b: *mut u8, ix: R<2>, s: usize, v: R<2>) {
	stgf_u16(b, ix, s, v)
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn ldj_i16(mut at: impl FnMut(usize) -> *const u8) -> R<2> {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const i16).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs2(g)
}
#[inline(always)]
pub unsafe fn lda_i16(a: R<4>, k: R<2>) -> R<2> {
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
pub unsafe fn lda_i16_o(a: R<4>, k: R<2>) -> R<2> {
	lda_i16(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_i16(a: R<4>) -> R<2> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const i16).read_unaligned();
		return splat(v as i32 as u32);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 2]));
	ldj_i16(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_i16_o(a: R<4>) -> R<2> {
	ldaf_i16(a)
}
#[inline(always)]
pub unsafe fn ldg_i16(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ld_i16(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_i16_o(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ldg_i16(b, ix, s)
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn ldj_u32(mut at: impl FnMut(usize) -> *const u8) -> R<2> {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs2(g)
}
#[inline(always)]
pub unsafe fn lda_u32(a: R<4>, k: R<2>) -> R<2> {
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
pub unsafe fn lda_u32_o(a: R<4>, k: R<2>) -> R<2> {
	lda_u32(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_u32(a: R<4>) -> R<2> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const u32).read_unaligned();
		return splat(v as u32);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 2]));
	ldj_u32(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_u32_o(a: R<4>) -> R<2> {
	ldaf_u32(a)
}
#[inline(always)]
pub unsafe fn ldg_u32(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ld_u32(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_u32_o(b: *const u8, ix: R<2>, s: usize) -> R<2> {
	ldg_u32(b, ix, s)
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn stj_u32(k: R<2>, v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words2(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u32).write_unaligned(x[j] as u32);
	}
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn stjf_u32(v: R<2>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words2(v);
	for j in 0..32 {
		(at(j) as *mut u32).write_unaligned(x[j] as u32);
	}
}
#[inline(always)]
pub unsafe fn sta_u32(a: R<4>, k: R<2>, v: R<2>) {
	let at = addrs_w(a, k);
	stj_u32(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn sta_u32_o(a: R<4>, k: R<2>, v: R<2>) {
	sta_u32(a, k, v)
}
#[inline(always)]
pub unsafe fn staf_u32(a: R<4>, v: R<2>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 2]));
	stjf_u32(v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn staf_u32_o(a: R<4>, v: R<2>) {
	staf_u32(a, v)
}
#[inline(always)]
pub unsafe fn stg_u32(b: *mut u8, ix: R<2>, s: usize, k: R<2>, v: R<2>) {
	let i = words2(ix);
	stj_u32(k, v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stg_u32_o(b: *mut u8, ix: R<2>, s: usize, k: R<2>, v: R<2>) {
	stg_u32(b, ix, s, k, v)
}
#[inline(always)]
pub unsafe fn stgf_u32(b: *mut u8, ix: R<2>, s: usize, v: R<2>) {
	let i = words2(ix);
	stjf_u32(v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stgf_u32_o(b: *mut u8, ix: R<2>, s: usize, v: R<2>) {
	stgf_u32(b, ix, s, v)
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn ldj_u64(mut at: impl FnMut(usize) -> *const u8) -> R<4> {
	let mut g = [0u32; 64];
	for j in 0..32 {
		let v = (at(j) as *const u64).read_unaligned();
		g[j] = v as u32;
		g[32 + j] = (v >> 32) as u32;
	}
	regs4(g)
}
#[inline(always)]
pub unsafe fn lda_u64(a: R<4>, k: R<2>) -> R<4> {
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
pub unsafe fn lda_u64_o(a: R<4>, k: R<2>) -> R<4> {
	lda_u64(a, k)
}
#[inline(always)]
pub unsafe fn ldaf_u64(a: R<4>) -> R<4> {
	let (eq, p0) = all_eq_w(a);
	if eq {
		let v = (p0 as *const u64).read_unaligned();
		return splat64(v);
	}
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 2]));
	ldj_u64(|j| at[j] as *const u8)
}
#[inline(always)]
pub unsafe fn ldaf_u64_o(a: R<4>) -> R<4> {
	ldaf_u64(a)
}
#[inline(always)]
pub unsafe fn ldg_u64(b: *const u8, ix: R<2>, s: usize) -> R<4> {
	ld_u64(b, ix, s)
}
#[inline(always)]
pub unsafe fn ldg_u64_o(b: *const u8, ix: R<2>, s: usize) -> R<4> {
	ldg_u64(b, ix, s)
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn stj_u64(k: R<2>, v: R<4>, mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words2(k), words4(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u64).write_unaligned((x[32 + j] as u64) << 32 | x[j] as u64);
	}
}
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn stjf_u64(v: R<4>, mut at: impl FnMut(usize) -> *mut u8) {
	let x = words4(v);
	for j in 0..32 {
		(at(j) as *mut u64).write_unaligned((x[32 + j] as u64) << 32 | x[j] as u64);
	}
}
#[inline(always)]
pub unsafe fn sta_u64(a: R<4>, k: R<2>, v: R<4>) {
	let at = addrs_w(a, k);
	stj_u64(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn sta_u64_o(a: R<4>, k: R<2>, v: R<4>) {
	sta_u64(a, k, v)
}
#[inline(always)]
pub unsafe fn staf_u64(a: R<4>, v: R<4>) {
	let at = addrs_w(a, R([vdupq_n_u32(u32::MAX); 2]));
	stjf_u64(v, |j| at[j] as *mut u8)
}
#[inline(always)]
pub unsafe fn staf_u64_o(a: R<4>, v: R<4>) {
	staf_u64(a, v)
}
#[inline(always)]
pub unsafe fn stg_u64(b: *mut u8, ix: R<2>, s: usize, k: R<2>, v: R<4>) {
	let i = words2(ix);
	stj_u64(k, v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stg_u64_o(b: *mut u8, ix: R<2>, s: usize, k: R<2>, v: R<4>) {
	stg_u64(b, ix, s, k, v)
}
#[inline(always)]
pub unsafe fn stgf_u64(b: *mut u8, ix: R<2>, s: usize, v: R<4>) {
	let i = words2(ix);
	stjf_u64(v, |j| b.wrapping_add(i[j] as usize * s))
}
#[inline(always)]
pub unsafe fn stgf_u64_o(b: *mut u8, ix: R<2>, s: usize, v: R<4>) {
	stgf_u64(b, ix, s, v)
}
/// Where a load reads when no lane of its mask runs (a block entered under a uniform branch none of its lanes
/// takes): zeros, as a store's lanes that are off write to a sink. Its loads' constant offsets lie inside it.
pub static NO_LANE: [u8; 4096] = [0; 4096];
/// Each lane's address of its halves `lo` and `hi`; a lane mask `k` has off, `NO_LANE`'s.
#[inline(always)]
pub unsafe fn addrs(lo: R<2>, hi: R<2>, k: R<2>) -> [usize; 32] {
	let mut a = [0usize; 32];
	let fb = NO_LANE.as_ptr() as u64;
	for r in 0..2 {
		let part = vzip_addrs_u64(lo[r], hi[r], k[r], fb);
		for j in 0..16 {
			a[16 * r + j] = part[j];
		}
	}
	a
}
/// Whether every lane of 64-bit address vector `a` holds the same pointer, and lane 0's address.
#[inline(always)]
pub unsafe fn all_eq_w(a: R<4>) -> (bool, u64) {
	let (mut eq, p0) = vpair_all_eq(a[0], a[2]);
	for r in 1..2 {
		let (er, pr) = vpair_all_eq(a[r], a[r + 2]);
		eq &= er && pr == p0;
	}
	(eq, p0)
}
/// Software L1 prefetch of a uniform pointer `ukl_prefetch`.
#[inline(always)]
pub unsafe fn prefetch_u(p: *const u8) {
	vprefetch_t0(p);
}
/// Software L1 prefetch of each active lane's 64-bit pointer `ukl_prefetch`.
#[inline(always)]
pub unsafe fn prefetch_w(a: R<4>, k: R<2>) {
	let (eq, p0) = all_eq_w(a);
	if eq {
		if any(&k) { vprefetch_t0(p0 as *const u8); }
		return;
	}
	let at = addrs_w(a, k);
	for j in 0..32 { vprefetch_t0(at[j] as *const u8); }
}
/// Each lane's address of its 64-bit value `a`'s halves `addrs`.
#[inline(always)]
pub unsafe fn addrs_w(a: R<4>, k: R<2>) -> [usize; 32] {
	addrs(lo(a), hi(a), k)
}
/// Whether every active lane of `k` holds the same `u32` value in `v` (empty mask: `true`).
#[inline(always)]
pub unsafe fn all_eq_r(v: &R<2>, k: &R<2>) -> bool {
	let b = bits(k);
	if b == 0 {
		return true;
	}
	let f = b.trailing_zeros() as usize % 32;
	let v0 = vdupq_n_u32(words2(*v)[f]);
	let mut diff = Z2;
	for r in 0..2 {
		diff[r] = vandq_u32(k[r], veorq_u32(v[r], v0));
	}
	!any(&diff)
}
#[inline(always)]
pub unsafe fn bsl_w(k: R<2>, a: R<4>, b: R<4>) -> R<4> {
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = vbslq_u32(k[r % 2], a[r], b[r]); r += 1; } _o }
}
/// Each lane's 64-bit values' sum, difference, product, shifts, order and equality, of their halves.
#[inline(always)]
pub unsafe fn add64(a: R<4>, b: R<4>) -> R<4> {
	let mut out = Z4;
	for r in 0..2 {
		let (lo, hi) = vadd64_pair(a[r], a[r + 2], b[r], b[r + 2]);
		out[r] = lo;
		out[r + 2] = hi;
	}
	out
}
#[inline(always)]
pub unsafe fn sub64(a: R<4>, b: R<4>) -> R<4> {
	let mut out = Z4;
	for r in 0..2 {
		let (lo, hi) = vsub64_pair(a[r], a[r + 2], b[r], b[r + 2]);
		out[r] = lo;
		out[r + 2] = hi;
	}
	out
}
#[inline(always)]
pub unsafe fn mul64(a: R<4>, b: R<4>) -> R<4> {
	let mut out = Z4;
	for r in 0..2 {
		let (lo, hi) = vmul64_pair(a[r], a[r + 2], b[r], b[r + 2]);
		out[r] = lo;
		out[r + 2] = hi;
	}
	out
}
#[inline(always)]
pub unsafe fn shl64(a: R<4>, c: u32) -> R<4> {
	let c = c & 63;
	if c == 0 { return a; }
	if c == 32 { return { let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { Z } else { a[r - 2] }; r += 1; } _o }; }
	if c > 32 { return { let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { Z } else { vshl_u32_s(a[r - 2], c - 32) }; r += 1; } _o }; }
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { vshl_u32_s(a[r], c) } else { vorrq_u32(vshl_u32_s(a[r], c), vshr_u32_s(a[r - 2], 32 - c)) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn shr64(a: R<4>, c: u32) -> R<4> {
	let c = c & 63;
	if c == 0 { return a; }
	if c == 32 { return { let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { a[r + 2] } else { Z }; r += 1; } _o }; }
	if c > 32 { return { let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { vshr_u32_s(a[r + 2], c - 32) } else { Z }; r += 1; } _o }; }
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { vorrq_u32(vshr_u32_s(a[r], c), vshl_u32_s(a[r + 2], 32 - c)) } else { vshr_u32_s(a[r], c) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn sar64(a: R<4>, c: u32) -> R<4> {
	let c = c & 63;
	if c == 0 { return a; }
	if c >= 32 { return { let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { vsar_u32_s(a[r + 2], c - 32) } else { vsar_u32_s(a[r], 31) }; r += 1; } _o }; }
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { vorrq_u32(vshr_u32_s(a[r], c), vshl_u32_s(a[r + 2], 32 - c)) } else { vsar_u32_s(a[r], c) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn shlv64(a: R<4>, c: R<2>) -> R<4> {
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
pub unsafe fn shrv64(a: R<4>, c: R<2>) -> R<4> {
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
pub unsafe fn sarv64(a: R<4>, c: R<2>) -> R<4> {
	let sr = |x: Reg, k: RegI| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vnegq_s32(k)));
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
/// Each lane's signed 32-bit value as 64 bits.
#[inline(always)]
pub unsafe fn sx64(a: R<2>) -> R<4> {
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { a[r] } else { vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(a[r - 2]))) }; r += 1; } _o }
}
#[inline(always)]
pub unsafe fn lt64(a: R<4>, b: R<4>) -> R<2> {
	{ let mut _o = R([Z; 2]); let mut r = 0usize; while r < 2 { _o.0[r] = vlt64q_u32(a[r], a[r + 2], b[r], b[r + 2]); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn lt64s(a: R<4>, b: R<4>) -> R<2> {
	{ let mut _o = R([Z; 2]); let mut r = 0usize; while r < 2 { _o.0[r] = vlt64sq_u32(a[r], a[r + 2], b[r], b[r + 2]); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn ge64(a: R<4>, b: R<4>) -> R<2> {
	{ let mut _o = R([Z; 2]); let mut r = 0usize; while r < 2 { _o.0[r] = vmvnq_u32(vlt64q_u32(a[r], a[r + 2], b[r], b[r + 2])); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn ge64s(a: R<4>, b: R<4>) -> R<2> {
	{ let mut _o = R([Z; 2]); let mut r = 0usize; while r < 2 { _o.0[r] = vmvnq_u32(vlt64sq_u32(a[r], a[r + 2], b[r], b[r + 2])); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn eq64(a: R<4>, b: R<4>) -> R<2> {
	{ let mut _o = R([Z; 2]); let mut r = 0usize; while r < 2 { _o.0[r] = veq64q_u32(a[r], a[r + 2], b[r], b[r + 2]); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn ne64(a: R<4>, b: R<4>) -> R<2> {
	{ let mut _o = R([Z; 2]); let mut r = 0usize; while r < 2 { _o.0[r] = vmvnq_u32(veq64q_u32(a[r], a[r + 2], b[r], b[r + 2])); r += 1; } _o }
}
#[inline(always)]
pub unsafe fn cat_w(a: R<2>, b: R<2>) -> R<4> {
	{ let mut _o = R([Z; 4]); let mut r = 0usize; while r < 4 { _o.0[r] = if r < 2 { a[r] } else { b[r - 2] }; r += 1; } _o }
}
/// Registers' lanes as words, and words as registers' lanes.
#[inline(always)]
pub unsafe fn words2(a: R<2>) -> [u32; 32] {
    core::mem::transmute::<R<2>, [u32; 32]>(a)
}
#[inline(always)]
pub unsafe fn regs2(a: [u32; 32]) -> R<2> {
    core::mem::transmute::<[u32; 32], R<2>>(a)
}
#[inline(always)]
pub unsafe fn words4(a: R<4>) -> [u32; 64] {
    core::mem::transmute::<R<4>, [u32; 64]>(a)
}
#[inline(always)]
pub unsafe fn regs4(a: [u32; 64]) -> R<4> {
    core::mem::transmute::<[u32; 64], R<4>>(a)
}
