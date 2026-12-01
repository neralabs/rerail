//! `label_leaves` at 8 lanes (2 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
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

/// The program's constant memory, which its `__constant` variables are.
static DATA: [u8; 4133] = [16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 110, 111, 100, 101, 67, 111, 117, 110, 116, 44, 119, 111, 114, 100, 115, 44, 114, 101, 115, 117, 108, 116, 65, 114, 101, 110, 97, 44, 116, 97, 115, 107, 67, 111, 117, 110, 116, 44, 105, 116, 101, 109, 67, 111, 117, 110, 116, 44, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 44, 114, 111, 117, 110, 100, 44, 102, 105, 110, 105, 115, 104, 44, 114, 101, 99, 117, 114, 115, 105, 118, 101, 44, 108, 97, 115, 116, 76, 101, 118, 101, 108, 44, 102, 105, 108, 101, 67, 111, 117, 110, 116, 44, 115, 116, 101, 112, 115, 44, 112, 114, 111, 102, 105, 108, 101, 44, 113, 117, 101, 117, 101, 44, 98, 117, 100, 103, 101, 116, 44, 108, 97, 110, 101, 115, 44, 102, 114, 97, 109, 101, 115, 0, 0, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 32, 43, 32, 108, 97, 98, 101, 108, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 115, 99, 114, 97, 116, 99, 104, 44, 32, 34, 91, 114, 111, 119, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 108, 97, 103, 115, 44, 32, 34, 91, 54, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 79, 112, 44, 32, 111, 112, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 99, 111, 117, 110, 116, 115, 44, 32, 34, 91, 115, 108, 111, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 110, 111, 100, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 83, 116, 97, 116, 117, 115, 44, 32, 115, 116, 97, 116, 117, 115, 101, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 115, 107, 67, 111, 117, 110, 116, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 105, 100, 44, 0, 0, 0, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 108, 97, 103, 115, 44, 32, 34, 91, 54, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 105, 100, 44, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 32, 43, 32, 108, 97, 98, 101, 108, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 77, 105, 99, 114, 111, 80, 97, 115, 115, 44, 32, 112, 97, 115, 115, 101, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 111, 114, 100, 115, 44, 32, 34, 91, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 105, 116, 101, 109, 115, 44, 32, 34, 91, 114, 111, 111, 116, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 115, 99, 114, 97, 116, 99, 104, 44, 32, 34, 91, 114, 111, 119, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 108, 97, 103, 115, 44, 32, 34, 91, 54, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 101, 120, 116, 115, 44, 32, 34, 91, 116, 101, 120, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 99, 111, 117, 110, 116, 115, 44, 32, 34, 91, 115, 108, 111, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 110, 111, 100, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 77, 105, 99, 114, 111, 70, 114, 97, 109, 101, 44, 32, 115, 116, 97, 99, 107, 115, 44, 32, 34, 91, 116, 104, 114, 101, 97, 100, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 102, 114, 97, 109, 101, 115, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 113, 115, 108, 111, 116, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 113, 117, 101, 117, 101, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 113, 99, 111, 110, 116, 114, 111, 108, 44, 32, 34, 91, 53, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 113, 105, 116, 101, 109, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 113, 117, 101, 117, 101, 32, 42, 32, 50, 48, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 115, 116, 97, 116, 115, 44, 32, 34, 91, 51, 32, 42, 32, 112, 97, 115, 115, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 105, 100, 44, 32, 44, 32, 71, 83, 90, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 103, 114, 105, 100, 44, 32, 44, 32, 76, 65, 78, 69, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 97, 110, 101, 44, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 32, 43, 32, 108, 97, 98, 101, 108, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 77, 105, 99, 114, 111, 80, 97, 115, 115, 44, 32, 112, 97, 115, 115, 101, 115, 44, 32, 34, 91, 112, 97, 115, 115, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 111, 114, 100, 115, 44, 32, 34, 91, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 105, 116, 101, 109, 115, 44, 32, 34, 91, 114, 111, 111, 116, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 115, 99, 114, 97, 116, 99, 104, 44, 32, 34, 91, 114, 111, 119, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 108, 97, 103, 115, 44, 32, 34, 91, 54, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 101, 120, 116, 115, 44, 32, 34, 91, 116, 101, 120, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 99, 111, 117, 110, 116, 115, 44, 32, 34, 91, 115, 108, 111, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 110, 111, 100, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 71, 114, 111, 117, 112, 76, 101, 118, 101, 108, 44, 32, 108, 101, 118, 101, 108, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 79, 112, 44, 32, 111, 112, 115, 44, 32, 34, 91, 111, 112, 115, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 77, 105, 99, 114, 111, 70, 114, 97, 109, 101, 44, 32, 115, 116, 97, 99, 107, 115, 44, 32, 34, 91, 116, 104, 114, 101, 97, 100, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 102, 114, 97, 109, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 83, 72, 65, 82, 69, 68, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 99, 104, 97, 110, 103, 101, 100, 44, 32, 49, 44, 32, 84, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 105, 108, 101, 44, 32, 44, 32, 76, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 97, 110, 101, 44, 32, 44, 32, 76, 83, 90, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 105, 100, 116, 104, 44, 32, 44, 32, 76, 65, 78, 69, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 115, 105, 109, 100, 76, 97, 110, 101, 44, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 32, 43, 32, 108, 97, 98, 101, 108, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 82, 111, 111, 116, 80, 97, 115, 115, 44, 32, 112, 97, 115, 115, 101, 115, 44, 32, 34, 91, 112, 97, 115, 115, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 111, 114, 100, 115, 44, 32, 34, 91, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 82, 111, 111, 116, 73, 116, 101, 109, 44, 32, 105, 116, 101, 109, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 105, 116, 101, 109, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 101, 120, 116, 115, 44, 32, 34, 91, 116, 101, 120, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 114, 101, 99, 111, 114, 100, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 32, 42, 32, 50, 48, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 99, 117, 114, 115, 111, 114, 44, 32, 34, 91, 50, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 97, 105, 108, 117, 114, 101, 115, 44, 32, 34, 91, 112, 97, 115, 115, 101, 115, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 82, 111, 111, 116, 70, 114, 97, 109, 101, 44, 32, 115, 116, 97, 99, 107, 115, 44, 32, 34, 91, 116, 104, 114, 101, 97, 100, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 102, 114, 97, 109, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 105, 100, 44, 32, 44, 32, 71, 83, 90, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 103, 114, 105, 100, 44, 0, 0, 0, 0, 0, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 101, 115, 116, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 101, 97, 118, 101, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 32, 42, 32, 115, 104, 97, 112, 101, 46, 114, 101, 99, 117, 114, 115, 105, 118, 101, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 105, 100, 44, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 112, 97, 114, 101, 110, 116, 115, 44, 32, 34, 91, 51, 50, 32, 42, 32, 115, 104, 97, 112, 101, 46, 114, 101, 99, 117, 114, 115, 105, 118, 101, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 83, 72, 65, 82, 69, 68, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 117, 112, 44, 32, 50, 48, 52, 56, 44, 32, 83, 72, 65, 82, 69, 68, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 115, 44, 32, 50, 53, 55, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 103, 105, 100, 44, 32, 44, 32, 84, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 98, 108, 111, 99, 107, 44, 32, 44, 32, 76, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 97, 110, 101, 44, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 32, 43, 32, 108, 97, 98, 101, 108, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 70, 111, 114, 109, 117, 108, 97, 44, 32, 102, 111, 114, 109, 117, 108, 97, 115, 44, 32, 34, 91, 102, 111, 114, 109, 117, 108, 97, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 111, 114, 100, 115, 44, 32, 34, 91, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 114, 111, 111, 116, 115, 44, 32, 34, 91, 114, 117, 108, 101, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 115, 99, 114, 97, 116, 99, 104, 44, 32, 34, 91, 102, 111, 114, 109, 117, 108, 97, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 113, 117, 101, 117, 101, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 101, 97, 118, 101, 115, 44, 32, 34, 91, 108, 101, 97, 118, 101, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 114, 101, 99, 117, 114, 115, 105, 118, 101, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 112, 114, 111, 103, 114, 97, 109, 44, 32, 34, 91, 112, 114, 111, 103, 114, 97, 109, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 70, 111, 114, 109, 117, 108, 97, 84, 97, 114, 103, 101, 116, 44, 32, 116, 97, 114, 103, 101, 116, 115, 44, 32, 34, 91, 116, 97, 114, 103, 101, 116, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 97, 98, 101, 108, 83, 99, 114, 97, 116, 99, 104, 44, 32, 34, 91, 114, 111, 119, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 114, 117, 108, 101, 115, 44, 32, 34, 91, 114, 117, 108, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 101, 120, 116, 115, 44, 32, 34, 91, 116, 101, 120, 116, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 108, 97, 103, 115, 44, 32, 34, 91, 52, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 112, 97, 114, 101, 110, 116, 115, 44, 32, 34, 91, 51, 50, 32, 42, 32, 115, 104, 97, 112, 101, 46, 114, 101, 99, 117, 114, 115, 105, 118, 101, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 112, 104, 97, 115, 101, 113, 117, 101, 117, 101, 44, 32, 34, 91, 54, 32, 43, 32, 51, 32, 42, 32, 102, 111, 114, 109, 117, 108, 97, 115, 32, 43, 32, 99, 97, 112, 97, 99, 105, 116, 121, 93, 34, 44, 32, 83, 72, 65, 82, 69, 68, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 112, 97, 114, 116, 44, 32, 54, 52, 44, 32, 83, 72, 65, 82, 69, 68, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 111, 111, 107, 44, 32, 50, 44, 32, 76, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 97, 110, 101, 44, 0];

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

/// `label_leaves_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2sr4g_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x15: [R<2>; 8] = [Z2; 8];
	let mut x9: u32 = 0;
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13, mut x18, mut x25, mut x28, mut x29, mut x30, mut x31] = [Z2; 13];
	let mut x19 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	if (((x3.wrapping_add(40usize) as *const u32).read_unaligned()) == (0u32)) {
		return;
	}
	let t0 = Z2;
	x6 = t0;
	x7 = R([vdupq_n_u32((x3.wrapping_add(40usize) as *const u32).read_unaligned()); 2]);
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words2(x6);
				let mut x6_j: u32 = t4[j];
				let t5 = words2(x7);
				let mut x7_j: u32 = t5[j];
				let t6 = words2(x8);
				let mut x8_j: u32 = t6[j];
				loop {
					if !(x7_j.wrapping_sub(x6_j) > 1u32) { break; }
					x8_j = x6_j.wrapping_add(x7_j).checked_div(2u32).unwrap_or(0);
					if (((((arg0.wrapping_add((((x8_j) as u64)).wrapping_mul(136u64) as usize).wrapping_add(8usize) as *const u32).read_unaligned()).checked_div(32u32).unwrap_or(0)).wrapping_add((2u32).wrapping_mul(x8_j))) <= ((gid0).wrapping_add(j as u32))) {
						x6_j = x8_j;
					} else {
						x7_j = x8_j;
					}
				}
				let mut t7 = words2(x6);
				t7[j] = x6_j as u32;
				x6 = regs2(t7);
				let mut t8 = words2(x7);
				t8[j] = x7_j as u32;
				x7 = regs2(t8);
				let mut t9 = words2(x8);
				t9[j] = x8_j as u32;
				x8 = regs2(t9);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t10: R<2> = R([vsubq_u32(x7[0], x6[0]), vsubq_u32(x7[1], x6[1])]);
		let t11 = R([vdupq_n_u32(1u32); 2]);
		let t12: R<2> = R([vcgtq_u32(t10[0], t11[0]), vcgtq_u32(t10[1], t11[1])]);
		t1 = R([vandq_u32(t1[0], t12[0]), vandq_u32(t1[1], t12[1])]);
		if !any(&t1) { break; }
		let t13: R<2> = R([vaddq_u32(x6[0], x7[0]), vaddq_u32(x6[1], x7[1])]);
		x8 = R([vshlq_u32(t13[0], vdupq_n_s32(-1)), vshlq_u32(t13[1], vdupq_n_s32(-1))]);
		let t14 = vdupq_n_u32(maxv_on(&t1, &x8));
		let t15: R<2> = R([vbslq_u32(t1[0], x8[0], t14), vbslq_u32(t1[1], x8[1], t14)]);
		let mut t16 = Z2;
		let t17 = minv(&t15);
		if t17 == maxv(&t15) {
			t16 = R([vdupq_n_u32(((arg0.wrapping_add(8u64 as usize) as *const u8).add(t17 as usize * 136) as *const u32).read_unaligned() as u32); 2]);
		} else {
			t16[0] = vsetq_lane_u32::<0>(((arg0.wrapping_add(8u64 as usize) as *const u8).add(vgetq_lane_u32::<0>(t15[0]) as usize * 136) as *const u32).read_unaligned() as u32, t16[0]);
			t16[0] = vsetq_lane_u32::<1>(((arg0.wrapping_add(8u64 as usize) as *const u8).add(vgetq_lane_u32::<1>(t15[0]) as usize * 136) as *const u32).read_unaligned() as u32, t16[0]);
			t16[0] = vsetq_lane_u32::<2>(((arg0.wrapping_add(8u64 as usize) as *const u8).add(vgetq_lane_u32::<2>(t15[0]) as usize * 136) as *const u32).read_unaligned() as u32, t16[0]);
			t16[0] = vsetq_lane_u32::<3>(((arg0.wrapping_add(8u64 as usize) as *const u8).add(vgetq_lane_u32::<3>(t15[0]) as usize * 136) as *const u32).read_unaligned() as u32, t16[0]);
			t16[1] = vsetq_lane_u32::<0>(((arg0.wrapping_add(8u64 as usize) as *const u8).add(vgetq_lane_u32::<0>(t15[1]) as usize * 136) as *const u32).read_unaligned() as u32, t16[1]);
			t16[1] = vsetq_lane_u32::<1>(((arg0.wrapping_add(8u64 as usize) as *const u8).add(vgetq_lane_u32::<1>(t15[1]) as usize * 136) as *const u32).read_unaligned() as u32, t16[1]);
			t16[1] = vsetq_lane_u32::<2>(((arg0.wrapping_add(8u64 as usize) as *const u8).add(vgetq_lane_u32::<2>(t15[1]) as usize * 136) as *const u32).read_unaligned() as u32, t16[1]);
			t16[1] = vsetq_lane_u32::<3>(((arg0.wrapping_add(8u64 as usize) as *const u8).add(vgetq_lane_u32::<3>(t15[1]) as usize * 136) as *const u32).read_unaligned() as u32, t16[1]);
		}
		let t18: R<2> = R([vshlq_u32(t16[0], vdupq_n_s32(-5)), vshlq_u32(t16[1], vdupq_n_s32(-5))]);
		let t19 = R([vdupq_n_u32(2u32); 2]);
		let t20: R<2> = R([vmulq_u32(t19[0], x8[0]), vmulq_u32(t19[1], x8[1])]);
		let t21: R<2> = R([vaddq_u32(t18[0], t20[0]), vaddq_u32(t18[1], t20[1])]);
		let t22: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t23: R<2> = R([vcleq_u32(t21[0], t22[0]), vcleq_u32(t21[1], t22[1])]);
		let t24: R<2> = R([vandq_u32(t1[0], t23[0]), vandq_u32(t1[1], t23[1])]);
		{
			x6 = R([vbslq_u32(t24[0], x8[0], x6[0]), vbslq_u32(t24[1], x8[1], x6[1])]);
		}
		let t25: R<2> = R([vbicq_u32(t1[0], t23[0]), vbicq_u32(t1[1], t23[1])]);
		{
			x7 = R([vbslq_u32(t25[0], x8[0], x7[0]), vbslq_u32(t25[1], x8[1], x7[1])]);
		}
	}
	let t26 = vdupq_n_u32(maxv_on(&live, &x6));
	let t27: R<2> = R([vbslq_u32(live[0], x6[0], t26), vbslq_u32(live[1], x6[1], t26)]);
	let mut t28 = Z2;
	let t29 = minv(&t27);
	if t29 == maxv(&t27) {
		t28 = R([vdupq_n_u32(((arg0.wrapping_add(8u64 as usize) as *const u8).add(t29 as usize * 136) as *const u32).read_unaligned() as u32); 2]);
	} else {
		t28[0] = vsetq_lane_u32::<0>(((arg0.wrapping_add(8u64 as usize) as *const u8).add(vgetq_lane_u32::<0>(t27[0]) as usize * 136) as *const u32).read_unaligned() as u32, t28[0]);
		t28[0] = vsetq_lane_u32::<1>(((arg0.wrapping_add(8u64 as usize) as *const u8).add(vgetq_lane_u32::<1>(t27[0]) as usize * 136) as *const u32).read_unaligned() as u32, t28[0]);
		t28[0] = vsetq_lane_u32::<2>(((arg0.wrapping_add(8u64 as usize) as *const u8).add(vgetq_lane_u32::<2>(t27[0]) as usize * 136) as *const u32).read_unaligned() as u32, t28[0]);
		t28[0] = vsetq_lane_u32::<3>(((arg0.wrapping_add(8u64 as usize) as *const u8).add(vgetq_lane_u32::<3>(t27[0]) as usize * 136) as *const u32).read_unaligned() as u32, t28[0]);
		t28[1] = vsetq_lane_u32::<0>(((arg0.wrapping_add(8u64 as usize) as *const u8).add(vgetq_lane_u32::<0>(t27[1]) as usize * 136) as *const u32).read_unaligned() as u32, t28[1]);
		t28[1] = vsetq_lane_u32::<1>(((arg0.wrapping_add(8u64 as usize) as *const u8).add(vgetq_lane_u32::<1>(t27[1]) as usize * 136) as *const u32).read_unaligned() as u32, t28[1]);
		t28[1] = vsetq_lane_u32::<2>(((arg0.wrapping_add(8u64 as usize) as *const u8).add(vgetq_lane_u32::<2>(t27[1]) as usize * 136) as *const u32).read_unaligned() as u32, t28[1]);
		t28[1] = vsetq_lane_u32::<3>(((arg0.wrapping_add(8u64 as usize) as *const u8).add(vgetq_lane_u32::<3>(t27[1]) as usize * 136) as *const u32).read_unaligned() as u32, t28[1]);
	}
	let t30: R<2> = R([vshlq_u32(t28[0], vdupq_n_s32(-5)), vshlq_u32(t28[1], vdupq_n_s32(-5))]);
	let t31 = R([vdupq_n_u32(2u32); 2]);
	let t32: R<2> = R([vmulq_u32(t31[0], x6[0]), vmulq_u32(t31[1], x6[1])]);
	x10 = R([vaddq_u32(t30[0], t32[0]), vaddq_u32(t30[1], t32[1])]);
	let t33: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
	let t34: R<2> = R([vcltq_u32(t33[0], x10[0]), vcltq_u32(t33[1], x10[1])]);
	let t35: R<2> = R([vandq_u32(live[0], t34[0]), vandq_u32(live[1], t34[1])]);
	{
		live = R([vbicq_u32(live[0], t35[0]), vbicq_u32(live[1], t35[1])]);
	}
	if any(&live) {
		x11 = R([vsubq_u32(t33[0], x10[0]), vsubq_u32(t33[1], x10[1])]);
		let t36 = vdupq_n_u32(maxv_on(&live, &x6));
		let t37: R<2> = R([vbslq_u32(live[0], x6[0], t36), vbslq_u32(live[1], x6[1], t36)]);
		let mut t38 = Z2;
		let t39 = minv(&t37);
		if t39 == maxv(&t37) {
			t38 = R([vdupq_n_u32(((arg0.wrapping_add(4u64 as usize) as *const u8).add(t39 as usize * 136) as *const u32).read_unaligned() as u32); 2]);
		} else {
			t38[0] = vsetq_lane_u32::<0>(((arg0.wrapping_add(4u64 as usize) as *const u8).add(vgetq_lane_u32::<0>(t37[0]) as usize * 136) as *const u32).read_unaligned() as u32, t38[0]);
			t38[0] = vsetq_lane_u32::<1>(((arg0.wrapping_add(4u64 as usize) as *const u8).add(vgetq_lane_u32::<1>(t37[0]) as usize * 136) as *const u32).read_unaligned() as u32, t38[0]);
			t38[0] = vsetq_lane_u32::<2>(((arg0.wrapping_add(4u64 as usize) as *const u8).add(vgetq_lane_u32::<2>(t37[0]) as usize * 136) as *const u32).read_unaligned() as u32, t38[0]);
			t38[0] = vsetq_lane_u32::<3>(((arg0.wrapping_add(4u64 as usize) as *const u8).add(vgetq_lane_u32::<3>(t37[0]) as usize * 136) as *const u32).read_unaligned() as u32, t38[0]);
			t38[1] = vsetq_lane_u32::<0>(((arg0.wrapping_add(4u64 as usize) as *const u8).add(vgetq_lane_u32::<0>(t37[1]) as usize * 136) as *const u32).read_unaligned() as u32, t38[1]);
			t38[1] = vsetq_lane_u32::<1>(((arg0.wrapping_add(4u64 as usize) as *const u8).add(vgetq_lane_u32::<1>(t37[1]) as usize * 136) as *const u32).read_unaligned() as u32, t38[1]);
			t38[1] = vsetq_lane_u32::<2>(((arg0.wrapping_add(4u64 as usize) as *const u8).add(vgetq_lane_u32::<2>(t37[1]) as usize * 136) as *const u32).read_unaligned() as u32, t38[1]);
			t38[1] = vsetq_lane_u32::<3>(((arg0.wrapping_add(4u64 as usize) as *const u8).add(vgetq_lane_u32::<3>(t37[1]) as usize * 136) as *const u32).read_unaligned() as u32, t38[1]);
		}
		x12 = t38;
		let t40 = R([vdupq_n_u32(32u32); 2]);
		let t41: R<2> = R([vmulq_u32(x11[0], t40[0]), vmulq_u32(x11[1], t40[1])]);
		let t42: R<2> = R([vcgeq_u32(t41[0], x12[0]), vcgeq_u32(t41[1], x12[1])]);
		let t43: R<2> = R([vandq_u32(live[0], t42[0]), vandq_u32(live[1], t42[1])]);
		{
			live = R([vbicq_u32(live[0], t43[0]), vbicq_u32(live[1], t43[1])]);
		}
		if any(&live) {
			let t44: R<2> = R([vmulq_u32(x11[0], t40[0]), vmulq_u32(x11[1], t40[1])]);
			let t45: R<2> = R([vsubq_u32(x12[0], t44[0]), vsubq_u32(x12[1], t44[1])]);
			x13 = b1_sl_p(l, lid0, live, 32u32, t45);
			x14 = 0u32;
			't46: loop {
				if !(x14 < (x3.wrapping_add(20usize) as *const u32).read_unaligned()) { break; }
				x16 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(x16 < 8u32) { break; }
					let t47 = (x16 as u64).wrapping_mul(4u64) as usize / 4;
					x15[t47] = R([vbslq_u32(live[0], t0[0], x15[t47][0]), vbslq_u32(live[1], t0[1], x15[t47][1])]);
					let t48 = x16;
					x16 = x16.wrapping_add(1u32);
				}
				x17 = 0u32;
				let mut t49 = live;
				let mut t50 = Z2;
				loop {
					// Lanes part: each its own rounds.
					let t51 = R([vdupq_n_u32(x17); 2]);
					let t52: R<2> = R([vcltq_u32(t51[0], x13[0]), vcltq_u32(t51[1], x13[1])]);
					t49 = R([vandq_u32(vbicq_u32(t49[0], t50[0]), t52[0]), vandq_u32(vbicq_u32(t49[1], t50[1]), t52[1])]);
					if !any(&t49) { break; }
					let t53: R<2> = R([vmulq_u32(x11[0], t40[0]), vmulq_u32(x11[1], t40[1])]);
					let t54 = R([vdupq_n_u32(x17); 2]);
					x18 = R([vaddq_u32(t53[0], t54[0]), vaddq_u32(t53[1], t54[1])]);
					let t55: R<4>;
					let t56 = bits(&t49);
					if t56.count_ones() <= 2 {
						let t57 = words2(x6);
						let t58 = words2(x18);
						let mut t59 = [0u32; 16];
						let mut t60 = t56;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							let t61 = b2_r4ss_p(l, lid0, R([vdupq_n_u32(u32::MAX); 2]), arg4, (arg0 as *const u8).wrapping_add((t57[j] as usize).wrapping_mul(136)), t58[j]);
							t59[j] = vgetq_lane_u32::<0>(t61[0]);
							t59[8 + j] = vgetq_lane_u32::<0>(t61[2]);
						}
						t55 = regs4(t59);
					} else {
						t55 = b2_r4al136r0l_p(l, lid0, t49, arg4, arg0, x6, x18);
					}
					x19 = t55;
					let t62 = words2(R([x19[0], x19[1]]));
					let t63 = words2(R([x19[2], x19[3]]));
					let t64 = bits(&t49);
					let t65 = t64.trailing_zeros() as usize % 8;
					let t66: [usize; 8] = if t64 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t64 >> 0 & 1 != 0 { 0 } else { t65 }; ((t63[j] as u64) << 32 | t62[j] as u64) as usize }, { let j = if t64 >> 1 & 1 != 0 { 1 } else { t65 }; ((t63[j] as u64) << 32 | t62[j] as u64) as usize }, { let j = if t64 >> 2 & 1 != 0 { 2 } else { t65 }; ((t63[j] as u64) << 32 | t62[j] as u64) as usize }, { let j = if t64 >> 3 & 1 != 0 { 3 } else { t65 }; ((t63[j] as u64) << 32 | t62[j] as u64) as usize }, { let j = if t64 >> 4 & 1 != 0 { 4 } else { t65 }; ((t63[j] as u64) << 32 | t62[j] as u64) as usize }, { let j = if t64 >> 5 & 1 != 0 { 5 } else { t65 }; ((t63[j] as u64) << 32 | t62[j] as u64) as usize }, { let j = if t64 >> 6 & 1 != 0 { 6 } else { t65 }; ((t63[j] as u64) << 32 | t62[j] as u64) as usize }, { let j = if t64 >> 7 & 1 != 0 { 7 } else { t65 }; ((t63[j] as u64) << 32 | t62[j] as u64) as usize }] };
					x20 = 0u32;
					't67: loop {
						// Rounds of one condition: every lane goes on.
						if !(x20 < 8u32) { break; }
						x21 = x14.wrapping_add(x20);
						if ((x21) >= ((x3.wrapping_add(20usize) as *const u32).read_unaligned())) {
							break 't67;
						}
						x22 = (arg1.wrapping_add((x21 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						x23 = x22 & 255u32;
						x24 = x22.wrapping_shr(8u32 as u32);
						if ((x23) == (1u32)) {
							let mut t68 = Z2;
							t68[0] = vsetq_lane_u32::<0>((t66[0] as *const u16).read_unaligned() as u32, t68[0]);
							t68[0] = vsetq_lane_u32::<1>((t66[1] as *const u16).read_unaligned() as u32, t68[0]);
							t68[0] = vsetq_lane_u32::<2>((t66[2] as *const u16).read_unaligned() as u32, t68[0]);
							t68[0] = vsetq_lane_u32::<3>((t66[3] as *const u16).read_unaligned() as u32, t68[0]);
							t68[1] = vsetq_lane_u32::<0>((t66[4] as *const u16).read_unaligned() as u32, t68[1]);
							t68[1] = vsetq_lane_u32::<1>((t66[5] as *const u16).read_unaligned() as u32, t68[1]);
							t68[1] = vsetq_lane_u32::<2>((t66[6] as *const u16).read_unaligned() as u32, t68[1]);
							t68[1] = vsetq_lane_u32::<3>((t66[7] as *const u16).read_unaligned() as u32, t68[1]);
							let t69 = R([vdupq_n_u32(x24); 2]);
							let t70: R<2> = R([vceqq_u32(t68[0], t69[0]), vceqq_u32(t68[1], t69[1])]);
							x25 = R([vbslq_u32(t49[0], t70[0], x25[0]), vbslq_u32(t49[1], t70[1], x25[1])]);
						} else {
							if ((x23) == (2u32)) {
								let t71: R<2> = R([vaddq_u32(x19[0], t31[0]), vaddq_u32(x19[1], t31[1])]);
								let t72: R<2> = R([vcltq_u32(t71[0], x19[0]), vcltq_u32(t71[1], x19[1])]);
								let t73: R<4> = R([t71[0], t71[1], vadcq_u32(x19[2], vdupq_n_u32(0), t72[0]), vadcq_u32(x19[3], vdupq_n_u32(0), t72[1])]);
								let t74: [usize; 8] = core::array::from_fn(|j| t66[j].wrapping_add(2u64 as u64 as usize));
								let mut t75 = Z2;
								t75[0] = vsetq_lane_u32::<0>((t74[0] as *const u16).read_unaligned() as u32, t75[0]);
								t75[0] = vsetq_lane_u32::<1>((t74[1] as *const u16).read_unaligned() as u32, t75[0]);
								t75[0] = vsetq_lane_u32::<2>((t74[2] as *const u16).read_unaligned() as u32, t75[0]);
								t75[0] = vsetq_lane_u32::<3>((t74[3] as *const u16).read_unaligned() as u32, t75[0]);
								t75[1] = vsetq_lane_u32::<0>((t74[4] as *const u16).read_unaligned() as u32, t75[1]);
								t75[1] = vsetq_lane_u32::<1>((t74[5] as *const u16).read_unaligned() as u32, t75[1]);
								t75[1] = vsetq_lane_u32::<2>((t74[6] as *const u16).read_unaligned() as u32, t75[1]);
								t75[1] = vsetq_lane_u32::<3>((t74[7] as *const u16).read_unaligned() as u32, t75[1]);
								let t76 = R([vdupq_n_u32(x24); 2]);
								let t77: R<2> = R([vceqq_u32(t75[0], t76[0]), vceqq_u32(t75[1], t76[1])]);
								x25 = R([vbslq_u32(t49[0], t77[0], x25[0]), vbslq_u32(t49[1], t77[1], x25[1])]);
							} else {
								if ((x23) == (3u32)) {
									x26 = x24 & 255u32;
									x27 = x24.wrapping_shr(8u32 as u32);
									let t78 = R([vdupq_n_u32(4u32); 2]);
									let t79: R<2> = R([vaddq_u32(x19[0], t78[0]), vaddq_u32(x19[1], t78[1])]);
									let t80: R<2> = R([vcltq_u32(t79[0], x19[0]), vcltq_u32(t79[1], x19[1])]);
									let t81: R<4> = R([t79[0], t79[1], vadcq_u32(x19[2], vdupq_n_u32(0), t80[0]), vadcq_u32(x19[3], vdupq_n_u32(0), t80[1])]);
									let t82: [usize; 8] = core::array::from_fn(|j| t66[j].wrapping_add(4u64 as u64 as usize));
									let mut t83 = Z2;
									t83[0] = vsetq_lane_u32::<0>((t82[0] as *const u8).read_unaligned() as u32, t83[0]);
									t83[0] = vsetq_lane_u32::<1>((t82[1] as *const u8).read_unaligned() as u32, t83[0]);
									t83[0] = vsetq_lane_u32::<2>((t82[2] as *const u8).read_unaligned() as u32, t83[0]);
									t83[0] = vsetq_lane_u32::<3>((t82[3] as *const u8).read_unaligned() as u32, t83[0]);
									t83[1] = vsetq_lane_u32::<0>((t82[4] as *const u8).read_unaligned() as u32, t83[1]);
									t83[1] = vsetq_lane_u32::<1>((t82[5] as *const u8).read_unaligned() as u32, t83[1]);
									t83[1] = vsetq_lane_u32::<2>((t82[6] as *const u8).read_unaligned() as u32, t83[1]);
									t83[1] = vsetq_lane_u32::<3>((t82[7] as *const u8).read_unaligned() as u32, t83[1]);
									let t84 = R([vdupq_n_u32(x26); 2]);
									let t85: R<2> = R([vandq_u32(t83[0], t84[0]), vandq_u32(t83[1], t84[1])]);
									let t86 = R([vdupq_n_u32(x26); 2]);
									let t87: R<2> = R([vceqq_u32(t85[0], t86[0]), vceqq_u32(t85[1], t86[1])]);
									let t88: R<2> = R([vaddq_u32(x19[0], t78[0]), vaddq_u32(x19[1], t78[1])]);
									let t89: R<2> = R([vcltq_u32(t88[0], x19[0]), vcltq_u32(t88[1], x19[1])]);
									let t90: R<4> = R([t88[0], t88[1], vadcq_u32(x19[2], vdupq_n_u32(0), t89[0]), vadcq_u32(x19[3], vdupq_n_u32(0), t89[1])]);
									let t91: [usize; 8] = core::array::from_fn(|j| t66[j].wrapping_add(4u64 as u64 as usize));
									let mut t92 = Z2;
									t92[0] = vsetq_lane_u32::<0>((t91[0] as *const u8).read_unaligned() as u32, t92[0]);
									t92[0] = vsetq_lane_u32::<1>((t91[1] as *const u8).read_unaligned() as u32, t92[0]);
									t92[0] = vsetq_lane_u32::<2>((t91[2] as *const u8).read_unaligned() as u32, t92[0]);
									t92[0] = vsetq_lane_u32::<3>((t91[3] as *const u8).read_unaligned() as u32, t92[0]);
									t92[1] = vsetq_lane_u32::<0>((t91[4] as *const u8).read_unaligned() as u32, t92[1]);
									t92[1] = vsetq_lane_u32::<1>((t91[5] as *const u8).read_unaligned() as u32, t92[1]);
									t92[1] = vsetq_lane_u32::<2>((t91[6] as *const u8).read_unaligned() as u32, t92[1]);
									t92[1] = vsetq_lane_u32::<3>((t91[7] as *const u8).read_unaligned() as u32, t92[1]);
									let t93 = R([vdupq_n_u32(x27); 2]);
									let t94: R<2> = R([vandq_u32(t92[0], t93[0]), vandq_u32(t92[1], t93[1])]);
									let t95: R<2> = R([vceqq_u32(t94[0], t0[0]), vceqq_u32(t94[1], t0[1])]);
									let t96: R<2> = R([vandq_u32(t87[0], t95[0]), vandq_u32(t87[1], t95[1])]);
									x25 = R([vbslq_u32(t49[0], t96[0], x25[0]), vbslq_u32(t49[1], t96[1], x25[1])]);
								} else {
									if ((x23) == (18u32)) {
										let t97: R<2>;
										let t98 = bits(&t49);
										if t98.count_ones() <= 2 {
											let t99 = words2(x6);
											let t100 = words2(x18);
											let mut t101 = [0u32; 8];
											let mut t102 = t98;
											while t102 != 0 {
												let j = t102.trailing_zeros() as usize;
												t102 &= t102 - 1;
												let t103 = b3_r4ss_p(l, lid0, R([vdupq_n_u32(u32::MAX); 2]), arg4, (arg0 as *const u8).wrapping_add((t99[j] as usize).wrapping_mul(136)), t100[j]);
												t101[j] = vgetq_lane_u32::<0>(t103[0]);
											}
											t97 = regs2(t101);
										} else {
											t97 = b3_r4al136r0l_p(l, lid0, t49, arg4, arg0, x6, x18);
										}
										let t104 = R([vdupq_n_u32(4294967295u32); 2]);
										let t105: R<2> = R([vcneq_u32(t97[0], t104[0]), vcneq_u32(t97[1], t104[1])]);
										x25 = R([vbslq_u32(t49[0], t105[0], x25[0]), vbslq_u32(t49[1], t105[1], x25[1])]);
									} else {
										if ((x23) == (22u32)) {
											let t106 = R([vdupq_n_u32(if 0i32 != 0 { u32::MAX } else { 0 }); 2]);
											x25 = R([vbslq_u32(t49[0], t106[0], x25[0]), vbslq_u32(t49[1], t106[1], x25[1])]);
											let t107: R<2>;
											let t108 = bits(&t49);
											if t108.count_ones() <= 2 {
												let t109 = words2(x6);
												let t110 = words2(x18);
												let mut t111 = [0u32; 8];
												let mut t112 = t108;
												while t112 != 0 {
													let j = t112.trailing_zeros() as usize;
													t112 &= t112 - 1;
													let t113 = b4_r4ss_p(l, lid0, R([vdupq_n_u32(u32::MAX); 2]), arg4, (arg0 as *const u8).wrapping_add((t109[j] as usize).wrapping_mul(136)), t110[j]);
													t111[j] = vgetq_lane_u32::<0>(t113[0]);
												}
												t107 = regs2(t111);
											} else {
												t107 = b4_r4al136r0l_p(l, lid0, t49, arg4, arg0, x6, x18);
											}
											x28 = t107;
											let t114: R<2>;
											let t115 = bits(&t49);
											if t115.count_ones() <= 2 {
												let t116 = words2(x6);
												let t117 = words2(x18);
												let t118 = words2(x28);
												let mut t119 = [0u32; 8];
												let mut t120 = t115;
												while t120 != 0 {
													let j = t120.trailing_zeros() as usize;
													t120 &= t120 - 1;
													let t121 = b5_r4sss_p(l, lid0, R([vdupq_n_u32(u32::MAX); 2]), arg4, (arg0 as *const u8).wrapping_add((t116[j] as usize).wrapping_mul(136)), t117[j], t118[j]);
													t119[j] = vgetq_lane_u32::<0>(t121[0]);
												}
												t114 = regs2(t119);
											} else {
												t114 = b5_r4al136r0ll_p(l, lid0, t49, arg4, arg0, x6, x18, x28);
											}
											x29 = R([vbslq_u32(t49[0], t114[0], x29[0]), vbslq_u32(t49[1], t114[1], x29[1])]);
											let mut t122 = t49;
											let mut t123 = Z2;
											loop {
												// Lanes part: each its own rounds.
												let t124 = R([vdupq_n_u32(4294967295u32); 2]);
												let t125: R<2> = R([vcneq_u32(x29[0], t124[0]), vcneq_u32(x29[1], t124[1])]);
												t122 = R([vandq_u32(vbicq_u32(t122[0], t123[0]), t125[0]), vandq_u32(vbicq_u32(t122[1], t123[1]), t125[1])]);
												if !any(&t122) { break; }
												let t126: R<2>;
												let t127 = bits(&t122);
												if t127.count_ones() <= 2 {
													let t128 = words2(x6);
													let t129 = words2(x29);
													let mut t130 = [0u32; 8];
													let mut t131 = t127;
													while t131 != 0 {
														let j = t131.trailing_zeros() as usize;
														t131 &= t131 - 1;
														let t132 = b6_r4ss_p(l, lid0, R([vdupq_n_u32(u32::MAX); 2]), arg4, (arg0 as *const u8).wrapping_add((t128[j] as usize).wrapping_mul(136)), t129[j]);
														t130[j] = vgetq_lane_u32::<0>(t132[0]);
													}
													t126 = regs2(t130);
												} else {
													t126 = b6_r4al136r0l_p(l, lid0, t122, arg4, arg0, x6, x29);
												}
												let t133 = R([vdupq_n_u32(1u32); 2]);
												let t134: R<2> = R([vandq_u32(t126[0], t133[0]), vandq_u32(t126[1], t133[1])]);
												let t135: R<2> = R([vcneq_u32(t134[0], t0[0]), vcneq_u32(t134[1], t0[1])]);
												let t136: R<2> = R([vandq_u32(t122[0], t135[0]), vandq_u32(t122[1], t135[1])]);
												if any(&t136) {
													let t137 = R([vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }); 2]);
													x25 = R([vbslq_u32(t136[0], t137[0], x25[0]), vbslq_u32(t136[1], t137[1], x25[1])]);
													t123 = R([vorrq_u32(t123[0], t136[0]), vorrq_u32(t123[1], t136[1])]);
												}
												let t138: R<2> = R([vbicq_u32(vandq_u32(t122[0], live[0]), t123[0]), vbicq_u32(vandq_u32(t122[1], live[1]), t123[1])]);
												let t139: R<2>;
												let t140 = bits(&t138);
												if t140.count_ones() <= 2 {
													let t141 = words2(x6);
													let t142 = words2(x29);
													let t143 = words2(x28);
													let mut t144 = [0u32; 8];
													let mut t145 = t140;
													while t145 != 0 {
														let j = t145.trailing_zeros() as usize;
														t145 &= t145 - 1;
														let t146 = b5_r4sss_p(l, lid0, R([vdupq_n_u32(u32::MAX); 2]), arg4, (arg0 as *const u8).wrapping_add((t141[j] as usize).wrapping_mul(136)), t142[j], t143[j]);
														t144[j] = vgetq_lane_u32::<0>(t146[0]);
													}
													t139 = regs2(t144);
												} else {
													t139 = b5_r4al136r0ll_p(l, lid0, t138, arg4, arg0, x6, x29, x28);
												}
												x29 = R([vbslq_u32(t138[0], t139[0], x29[0]), vbslq_u32(t138[1], t139[1], x29[1])]);
											}
										} else {
											if ((x23) == (21u32)) {
												let t147 = R([vdupq_n_u32(if 0i32 != 0 { u32::MAX } else { 0 }); 2]);
												x25 = R([vbslq_u32(t49[0], t147[0], x25[0]), vbslq_u32(t49[1], t147[1], x25[1])]);
												let t148: R<2>;
												let t149 = bits(&t49);
												if t149.count_ones() <= 2 {
													let t150 = words2(x6);
													let t151 = words2(x18);
													let mut t152 = [0u32; 8];
													let mut t153 = t149;
													while t153 != 0 {
														let j = t153.trailing_zeros() as usize;
														t153 &= t153 - 1;
														let t154 = b7_r4ss_p(l, lid0, R([vdupq_n_u32(u32::MAX); 2]), arg4, (arg0 as *const u8).wrapping_add((t150[j] as usize).wrapping_mul(136)), t151[j]);
														t152[j] = vgetq_lane_u32::<0>(t154[0]);
													}
													t148 = regs2(t152);
												} else {
													t148 = b7_r4al136r0l_p(l, lid0, t49, arg4, arg0, x6, x18);
												}
												x30 = t148;
												let t155: R<2>;
												let t156 = bits(&t49);
												if t156.count_ones() <= 2 {
													let t157 = words2(x6);
													let t158 = words2(x18);
													let mut t159 = [0u32; 8];
													let mut t160 = t156;
													while t160 != 0 {
														let j = t160.trailing_zeros() as usize;
														t160 &= t160 - 1;
														let t161 = b8_r4ss_p(l, lid0, R([vdupq_n_u32(u32::MAX); 2]), arg4, (arg0 as *const u8).wrapping_add((t157[j] as usize).wrapping_mul(136)), t158[j]);
														t159[j] = vgetq_lane_u32::<0>(t161[0]);
													}
													t155 = regs2(t159);
												} else {
													t155 = b8_r4al136r0l_p(l, lid0, t49, arg4, arg0, x6, x18);
												}
												x31 = R([vbslq_u32(t49[0], t155[0], x31[0]), vbslq_u32(t49[1], t155[1], x31[1])]);
												let mut t162 = t49;
												let mut t163 = Z2;
												loop {
													// Lanes part: each its own rounds.
													let t164 = R([vdupq_n_u32(4294967295u32); 2]);
													let t165: R<2> = R([vcneq_u32(x31[0], t164[0]), vcneq_u32(x31[1], t164[1])]);
													t162 = R([vandq_u32(vbicq_u32(t162[0], t163[0]), t165[0]), vandq_u32(vbicq_u32(t162[1], t163[1]), t165[1])]);
													if !any(&t162) { break; }
													let t166: R<2>;
													let t167 = bits(&t162);
													if t167.count_ones() <= 2 {
														let t168 = words2(x6);
														let t169 = words2(x31);
														let mut t170 = [0u32; 8];
														let mut t171 = t167;
														while t171 != 0 {
															let j = t171.trailing_zeros() as usize;
															t171 &= t171 - 1;
															let t172 = b6_r4ss_p(l, lid0, R([vdupq_n_u32(u32::MAX); 2]), arg4, (arg0 as *const u8).wrapping_add((t168[j] as usize).wrapping_mul(136)), t169[j]);
															t170[j] = vgetq_lane_u32::<0>(t172[0]);
														}
														t166 = regs2(t170);
													} else {
														t166 = b6_r4al136r0l_p(l, lid0, t162, arg4, arg0, x6, x31);
													}
													let t173 = R([vdupq_n_u32(1u32); 2]);
													let t174: R<2> = R([vandq_u32(t166[0], t173[0]), vandq_u32(t166[1], t173[1])]);
													let t175: R<2> = R([vcneq_u32(t174[0], t0[0]), vcneq_u32(t174[1], t0[1])]);
													let t176: R<2> = R([vandq_u32(t162[0], t175[0]), vandq_u32(t162[1], t175[1])]);
													if any(&t176) {
														let t177 = R([vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }); 2]);
														x25 = R([vbslq_u32(t176[0], t177[0], x25[0]), vbslq_u32(t176[1], t177[1], x25[1])]);
														t163 = R([vorrq_u32(t163[0], t176[0]), vorrq_u32(t163[1], t176[1])]);
													}
													let t178: R<2> = R([vbicq_u32(vandq_u32(t162[0], live[0]), t163[0]), vbicq_u32(vandq_u32(t162[1], live[1]), t163[1])]);
													let t179: R<2>;
													let t180 = bits(&t178);
													if t180.count_ones() <= 2 {
														let t181 = words2(x6);
														let t182 = words2(x31);
														let t183 = words2(x30);
														let mut t184 = [0u32; 8];
														let mut t185 = t180;
														while t185 != 0 {
															let j = t185.trailing_zeros() as usize;
															t185 &= t185 - 1;
															let t186 = b5_r4sss_p(l, lid0, R([vdupq_n_u32(u32::MAX); 2]), arg4, (arg0 as *const u8).wrapping_add((t181[j] as usize).wrapping_mul(136)), t182[j], t183[j]);
															t184[j] = vgetq_lane_u32::<0>(t186[0]);
														}
														t179 = regs2(t184);
													} else {
														t179 = b5_r4al136r0ll_p(l, lid0, t178, arg4, arg0, x6, x31, x30);
													}
													x31 = R([vbslq_u32(t178[0], t179[0], x31[0]), vbslq_u32(t178[1], t179[1], x31[1])]);
												}
											} else {
												if ((x23) == (19u32)) {
													let t187: R<2>;
													let t188 = bits(&t49);
													if t188.count_ones() <= 2 {
														let t189 = words2(x6);
														let t190 = words2(x18);
														let mut t191 = [0u32; 8];
														let mut t192 = t188;
														while t192 != 0 {
															let j = t192.trailing_zeros() as usize;
															t192 &= t192 - 1;
															let t193 = b9_r4ss_p(l, lid0, R([vdupq_n_u32(u32::MAX); 2]), arg4, (arg0 as *const u8).wrapping_add((t189[j] as usize).wrapping_mul(136)), t190[j]);
															t191[j] = vgetq_lane_u32::<0>(t193[0]);
														}
														t187 = regs2(t191);
													} else {
														t187 = b9_r4al136r0l_p(l, lid0, t49, arg4, arg0, x6, x18);
													}
													let t194 = R([vdupq_n_u32(1u32); 2]);
													let t195: R<2> = R([vcgtq_u32(t187[0], t194[0]), vcgtq_u32(t187[1], t194[1])]);
													x25 = R([vbslq_u32(t49[0], t195[0], x25[0]), vbslq_u32(t49[1], t195[1], x25[1])]);
												} else {
													let t196 = R([vdupq_n_u32(if 0i32 != 0 { u32::MAX } else { 0 }); 2]);
													x25 = R([vbslq_u32(t49[0], t196[0], x25[0]), vbslq_u32(t49[1], t196[1], x25[1])]);
													x32 = 0u32;
													let mut t197 = t49;
													let mut t198 = Z2;
													loop {
														// Lanes part: each its own rounds.
														let t199 = R([vdupq_n_u32(5u32); 2]);
														let t200: R<2> = R([vaddq_u32(x19[0], t199[0]), vaddq_u32(x19[1], t199[1])]);
														let t201: R<2> = R([vcltq_u32(t200[0], x19[0]), vcltq_u32(t200[1], x19[1])]);
														let t202: R<4> = R([t200[0], t200[1], vadcq_u32(x19[2], vdupq_n_u32(0), t201[0]), vadcq_u32(x19[3], vdupq_n_u32(0), t201[1])]);
														let t203: [usize; 8] = core::array::from_fn(|j| t66[j].wrapping_add(5u64 as u64 as usize));
														let mut t204 = Z2;
														t204[0] = vsetq_lane_u32::<0>((t203[0] as *const u8).read_unaligned() as u32, t204[0]);
														t204[0] = vsetq_lane_u32::<1>((t203[1] as *const u8).read_unaligned() as u32, t204[0]);
														t204[0] = vsetq_lane_u32::<2>((t203[2] as *const u8).read_unaligned() as u32, t204[0]);
														t204[0] = vsetq_lane_u32::<3>((t203[3] as *const u8).read_unaligned() as u32, t204[0]);
														t204[1] = vsetq_lane_u32::<0>((t203[4] as *const u8).read_unaligned() as u32, t204[1]);
														t204[1] = vsetq_lane_u32::<1>((t203[5] as *const u8).read_unaligned() as u32, t204[1]);
														t204[1] = vsetq_lane_u32::<2>((t203[6] as *const u8).read_unaligned() as u32, t204[1]);
														t204[1] = vsetq_lane_u32::<3>((t203[7] as *const u8).read_unaligned() as u32, t204[1]);
														let t205 = R([vdupq_n_u32(x32); 2]);
														let t206: R<2> = R([vcltq_u32(t205[0], t204[0]), vcltq_u32(t205[1], t204[1])]);
														t197 = R([vandq_u32(vbicq_u32(t197[0], t198[0]), t206[0]), vandq_u32(vbicq_u32(t197[1], t198[1]), t206[1])]);
														if !any(&t197) { break; }
														let t207 = R([vdupq_n_u32(8u32); 2]);
														let t208: R<2> = R([vaddq_u32(x19[0], t207[0]), vaddq_u32(x19[1], t207[1])]);
														let t209: R<2> = R([vcltq_u32(t208[0], x19[0]), vcltq_u32(t208[1], x19[1])]);
														let t210: R<4> = R([t208[0], t208[1], vadcq_u32(x19[2], vdupq_n_u32(0), t209[0]), vadcq_u32(x19[3], vdupq_n_u32(0), t209[1])]);
														let t211: [usize; 8] = core::array::from_fn(|j| t66[j].wrapping_add(8u64 as u64 as usize));
														let t212: u64 = (x32 as u64).wrapping_mul(2u64);
														let t213 = R([vdupq_n_u32(t212 as u32); 2]);
														let t214 = R([vdupq_n_u32((t212 >> 32) as u32); 2]);
														let t215: R<2> = R([vaddq_u32(t210[0], t213[0]), vaddq_u32(t210[1], t213[1])]);
														let t216: R<2> = R([vcltq_u32(t215[0], t210[0]), vcltq_u32(t215[1], t210[1])]);
														let t217: R<4> = R([t215[0], t215[1], vadcq_u32(t210[2], t214[0], t216[0]), vadcq_u32(t210[3], t214[1], t216[1])]);
														let t218: [usize; 8] = core::array::from_fn(|j| t211[j].wrapping_add((x32 as u64).wrapping_mul(2u64) as u64 as usize));
														let mut t219 = Z2;
														t219[0] = vsetq_lane_u32::<0>((t218[0] as *const u16).read_unaligned() as u32, t219[0]);
														t219[0] = vsetq_lane_u32::<1>((t218[1] as *const u16).read_unaligned() as u32, t219[0]);
														t219[0] = vsetq_lane_u32::<2>((t218[2] as *const u16).read_unaligned() as u32, t219[0]);
														t219[0] = vsetq_lane_u32::<3>((t218[3] as *const u16).read_unaligned() as u32, t219[0]);
														t219[1] = vsetq_lane_u32::<0>((t218[4] as *const u16).read_unaligned() as u32, t219[1]);
														t219[1] = vsetq_lane_u32::<1>((t218[5] as *const u16).read_unaligned() as u32, t219[1]);
														t219[1] = vsetq_lane_u32::<2>((t218[6] as *const u16).read_unaligned() as u32, t219[1]);
														t219[1] = vsetq_lane_u32::<3>((t218[7] as *const u16).read_unaligned() as u32, t219[1]);
														let t220 = R([vdupq_n_u32(x24); 2]);
														let t221: R<2> = R([vceqq_u32(t219[0], t220[0]), vceqq_u32(t219[1], t220[1])]);
														let t222: R<2> = R([vandq_u32(t197[0], t221[0]), vandq_u32(t197[1], t221[1])]);
														if any(&t222) {
															let t223 = R([vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }); 2]);
															x25 = R([vbslq_u32(t222[0], t223[0], x25[0]), vbslq_u32(t222[1], t223[1], x25[1])]);
															t198 = R([vorrq_u32(t198[0], t222[0]), vorrq_u32(t198[1], t222[1])]);
														}
														let t224: R<2> = R([vbicq_u32(vandq_u32(t197[0], live[0]), t198[0]), vbicq_u32(vandq_u32(t197[1], live[1]), t198[1])]);
														if any(&t224) {
															let t225: R<2> = R([vaddq_u32(x19[0], t207[0]), vaddq_u32(x19[1], t207[1])]);
															let t226: R<2> = R([vcltq_u32(t225[0], x19[0]), vcltq_u32(t225[1], x19[1])]);
															let t227: R<4> = R([t225[0], t225[1], vadcq_u32(x19[2], vdupq_n_u32(0), t226[0]), vadcq_u32(x19[3], vdupq_n_u32(0), t226[1])]);
															let t228: [usize; 8] = core::array::from_fn(|j| t66[j].wrapping_add(8u64 as u64 as usize));
															let t229: u64 = (x32 as u64).wrapping_mul(2u64);
															let t230 = R([vdupq_n_u32(t229 as u32); 2]);
															let t231 = R([vdupq_n_u32((t229 >> 32) as u32); 2]);
															let t232: R<2> = R([vaddq_u32(t227[0], t230[0]), vaddq_u32(t227[1], t230[1])]);
															let t233: R<2> = R([vcltq_u32(t232[0], t227[0]), vcltq_u32(t232[1], t227[1])]);
															let t234: R<4> = R([t232[0], t232[1], vadcq_u32(t227[2], t231[0], t233[0]), vadcq_u32(t227[3], t231[1], t233[1])]);
															let t235: [usize; 8] = core::array::from_fn(|j| t228[j].wrapping_add((x32 as u64).wrapping_mul(2u64) as u64 as usize));
															let mut t236 = Z2;
															t236[0] = vsetq_lane_u32::<0>((t235[0] as *const u16).read_unaligned() as u32, t236[0]);
															t236[0] = vsetq_lane_u32::<1>((t235[1] as *const u16).read_unaligned() as u32, t236[0]);
															t236[0] = vsetq_lane_u32::<2>((t235[2] as *const u16).read_unaligned() as u32, t236[0]);
															t236[0] = vsetq_lane_u32::<3>((t235[3] as *const u16).read_unaligned() as u32, t236[0]);
															t236[1] = vsetq_lane_u32::<0>((t235[4] as *const u16).read_unaligned() as u32, t236[1]);
															t236[1] = vsetq_lane_u32::<1>((t235[5] as *const u16).read_unaligned() as u32, t236[1]);
															t236[1] = vsetq_lane_u32::<2>((t235[6] as *const u16).read_unaligned() as u32, t236[1]);
															t236[1] = vsetq_lane_u32::<3>((t235[7] as *const u16).read_unaligned() as u32, t236[1]);
															let t237 = R([vdupq_n_u32(x24); 2]);
															let t238: R<2> = R([vcgtq_u32(t236[0], t237[0]), vcgtq_u32(t236[1], t237[1])]);
															let t239: R<2> = R([vandq_u32(t224[0], t238[0]), vandq_u32(t224[1], t238[1])]);
															if any(&t239) {
																t198 = R([vorrq_u32(t198[0], t239[0]), vorrq_u32(t198[1], t239[1])]);
															}
														}
														let t240: R<2> = R([vbicq_u32(vandq_u32(t197[0], live[0]), t198[0]), vbicq_u32(vandq_u32(t197[1], live[1]), t198[1])]);
														let t241 = x32;
														x32 = x32.wrapping_add(1u32);
													}
												}
											}
										}
									}
								}
							}
						}
						let t242 = (x20 as u64).wrapping_mul(4u64) as usize / 4;
						let t243: R<2> = R([vshrq_n_u32::<31>(x25[0]), vshrq_n_u32::<31>(x25[1])]);
						let t244: R<2> = R([vshlq_u32(t243[0], vdupq_n_s32((x17 & 31) as i32)), vshlq_u32(t243[1], vdupq_n_s32((x17 & 31) as i32))]);
						let t245: R<2> = R([vorrq_u32(x15[t242][0], t244[0]), vorrq_u32(x15[t242][1], t244[1])]);
						x15[t242] = R([vbslq_u32(t49[0], t245[0], x15[t242][0]), vbslq_u32(t49[1], t245[1], x15[t242][1])]);
						let t246 = x20;
						x20 = x20.wrapping_add(1u32);
					}
					let t247: R<2> = R([vbicq_u32(vandq_u32(t49[0], live[0]), t50[0]), vbicq_u32(vandq_u32(t49[1], live[1]), t50[1])]);
					let t248 = x17;
					x17 = x17.wrapping_add(1u32);
				}
				x33 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					let mut t249: bool = x33 < 8u32;
					if t249 {
						t249 = x14.wrapping_add(x33) < (x3.wrapping_add(20usize) as *const u32).read_unaligned();
					}
					if !t249 { break; }
					let t250 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
					let t251 = R([vdupq_n_u32(x14.wrapping_add(x33).wrapping_mul((x3.wrapping_add(32usize) as *const u32).read_unaligned())); 2]);
					let t252: R<2> = R([vaddq_u32(t251[0], x10[0]), vaddq_u32(t251[1], x10[1])]);
					let t253: R<2> = R([vaddq_u32(t252[0], x11[0]), vaddq_u32(t252[1], x11[1])]);
					let mut t254w = 0u32;
					let t254 = core::hint::black_box(&raw mut t254w);
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, (arg2 as *mut u32).add(vgetq_lane_u32::<0>(t253[0]) as usize), t254).write(vgetq_lane_u32::<0>(x15[t250][0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, (arg2 as *mut u32).add(vgetq_lane_u32::<1>(t253[0]) as usize), t254).write(vgetq_lane_u32::<1>(x15[t250][0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, (arg2 as *mut u32).add(vgetq_lane_u32::<2>(t253[0]) as usize), t254).write(vgetq_lane_u32::<2>(x15[t250][0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, (arg2 as *mut u32).add(vgetq_lane_u32::<3>(t253[0]) as usize), t254).write(vgetq_lane_u32::<3>(x15[t250][0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, (arg2 as *mut u32).add(vgetq_lane_u32::<0>(t253[1]) as usize), t254).write(vgetq_lane_u32::<0>(x15[t250][1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, (arg2 as *mut u32).add(vgetq_lane_u32::<1>(t253[1]) as usize), t254).write(vgetq_lane_u32::<1>(x15[t250][1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, (arg2 as *mut u32).add(vgetq_lane_u32::<2>(t253[1]) as usize), t254).write(vgetq_lane_u32::<2>(x15[t250][1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, (arg2 as *mut u32).add(vgetq_lane_u32::<3>(t253[1]) as usize), t254).write(vgetq_lane_u32::<3>(x15[t250][1]));
					let t255 = x33;
					x33 = x33.wrapping_add(1u32);
				}
				x14 = x14.wrapping_add(8u32);
			}
		}
	}
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b1_ss_f(l: &Launch, lid0: u32, x0: u32, x1: u32) -> u32 {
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
unsafe fn b1_sl_p(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: R<2>) -> R<2> {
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

/// `tape_code`.
#[inline(always)]
unsafe fn b2_r4ss_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, x1: *const u8, x2: u32) -> R<4> {
    let a0: u32 = (x1.wrapping_add(84usize) as *const u32).read_unaligned();
	let mut x3: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = b10_r4s_p(l, lid0, live, arg4, x1);
	let t0 = b11_sss_p(l, lid0, live, x3, x1, x2);
	let t1: R<2> = R([vmulq_u32(t0[0], vdupq_n_u32(24)), vmulq_u32(t0[1], vdupq_n_u32(24))]);
	let t2: R<2> = R([vmulhiq_u32(t0[0], vdupq_n_u32(24)), vmulhiq_u32(t0[1], vdupq_n_u32(24))]);
	let t3: R<4> = R([t1[0], t1[1], t2[0], t2[1]]);
	let t4: u64 = x3.wrapping_add(((a0 as i32) as u64) as usize) as usize as u64;
	let t5 = R([vdupq_n_u32(t4 as u32); 2]);
	let t6 = R([vdupq_n_u32((t4 >> 32) as u32); 2]);
	let t7: R<2> = R([vaddq_u32(t5[0], t3[0]), vaddq_u32(t5[1], t3[1])]);
	let t8: R<2> = R([vcltq_u32(t7[0], t5[0]), vcltq_u32(t7[1], t5[1])]);
	let t9: R<4> = R([t7[0], t7[1], vadcq_u32(t6[0], t3[2], t8[0]), vadcq_u32(t6[1], t3[3], t8[1])]);
	res = R([t9[0], t9[1], t9[2], t9[3]]);
	return res;
}

/// `tape_code`.
#[inline(always)]
unsafe fn b2_r4al136r0l_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<4> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = b10_r4al136r0_p(l, lid0, live, arg4, arg0, x1i);
	let t0 = words2(R([x3[0], x3[1]]));
	let t1 = words2(R([x3[2], x3[3]]));
	let t2 = bits(&live);
	let t3 = t2.trailing_zeros() as usize % 8;
	let t4: [usize; 8] = if t2 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t2 >> 0 & 1 != 0 { 0 } else { t3 }; ((t1[j] as u64) << 32 | t0[j] as u64) as usize }, { let j = if t2 >> 1 & 1 != 0 { 1 } else { t3 }; ((t1[j] as u64) << 32 | t0[j] as u64) as usize }, { let j = if t2 >> 2 & 1 != 0 { 2 } else { t3 }; ((t1[j] as u64) << 32 | t0[j] as u64) as usize }, { let j = if t2 >> 3 & 1 != 0 { 3 } else { t3 }; ((t1[j] as u64) << 32 | t0[j] as u64) as usize }, { let j = if t2 >> 4 & 1 != 0 { 4 } else { t3 }; ((t1[j] as u64) << 32 | t0[j] as u64) as usize }, { let j = if t2 >> 5 & 1 != 0 { 5 } else { t3 }; ((t1[j] as u64) << 32 | t0[j] as u64) as usize }, { let j = if t2 >> 6 & 1 != 0 { 6 } else { t3 }; ((t1[j] as u64) << 32 | t0[j] as u64) as usize }, { let j = if t2 >> 7 & 1 != 0 { 7 } else { t3 }; ((t1[j] as u64) << 32 | t0[j] as u64) as usize }] };
	let t5 = vdupq_n_u32(maxv_on(&live, &x1i));
	let t6: R<2> = R([vbslq_u32(live[0], x1i[0], t5), vbslq_u32(live[1], x1i[1], t5)]);
	let mut t7 = Z2;
	let t8 = minv(&t6);
	if t8 == maxv(&t6) {
		t7 = R([vdupq_n_u32(((arg0.wrapping_add(84u64 as usize) as *const u8).add(t8 as usize * 136) as *const u32).read_unaligned() as u32); 2]);
	} else {
		t7[0] = vsetq_lane_u32::<0>(((arg0.wrapping_add(84u64 as usize) as *const u8).add(vgetq_lane_u32::<0>(t6[0]) as usize * 136) as *const u32).read_unaligned() as u32, t7[0]);
		t7[0] = vsetq_lane_u32::<1>(((arg0.wrapping_add(84u64 as usize) as *const u8).add(vgetq_lane_u32::<1>(t6[0]) as usize * 136) as *const u32).read_unaligned() as u32, t7[0]);
		t7[0] = vsetq_lane_u32::<2>(((arg0.wrapping_add(84u64 as usize) as *const u8).add(vgetq_lane_u32::<2>(t6[0]) as usize * 136) as *const u32).read_unaligned() as u32, t7[0]);
		t7[0] = vsetq_lane_u32::<3>(((arg0.wrapping_add(84u64 as usize) as *const u8).add(vgetq_lane_u32::<3>(t6[0]) as usize * 136) as *const u32).read_unaligned() as u32, t7[0]);
		t7[1] = vsetq_lane_u32::<0>(((arg0.wrapping_add(84u64 as usize) as *const u8).add(vgetq_lane_u32::<0>(t6[1]) as usize * 136) as *const u32).read_unaligned() as u32, t7[1]);
		t7[1] = vsetq_lane_u32::<1>(((arg0.wrapping_add(84u64 as usize) as *const u8).add(vgetq_lane_u32::<1>(t6[1]) as usize * 136) as *const u32).read_unaligned() as u32, t7[1]);
		t7[1] = vsetq_lane_u32::<2>(((arg0.wrapping_add(84u64 as usize) as *const u8).add(vgetq_lane_u32::<2>(t6[1]) as usize * 136) as *const u32).read_unaligned() as u32, t7[1]);
		t7[1] = vsetq_lane_u32::<3>(((arg0.wrapping_add(84u64 as usize) as *const u8).add(vgetq_lane_u32::<3>(t6[1]) as usize * 136) as *const u32).read_unaligned() as u32, t7[1]);
	}
	let t9: R<2> = R([vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(t7[0]))), vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(t7[1])))]);
	let t10: R<4> = R([t7[0], t7[1], t9[0], t9[1]]);
	let t11: R<2> = R([vaddq_u32(x3[0], t10[0]), vaddq_u32(x3[1], t10[1])]);
	let t12: R<2> = R([vcltq_u32(t11[0], x3[0]), vcltq_u32(t11[1], x3[1])]);
	let t13: R<4> = R([t11[0], t11[1], vadcq_u32(x3[2], t10[2], t12[0]), vadcq_u32(x3[3], t10[3], t12[1])]);
	let t14 = b11_lal136r0l_p(l, lid0, live, x3, arg0, x1i, x2);
	let t15: R<2> = R([vmulq_u32(t14[0], vdupq_n_u32(24)), vmulq_u32(t14[1], vdupq_n_u32(24))]);
	let t16: R<2> = R([vmulhiq_u32(t14[0], vdupq_n_u32(24)), vmulhiq_u32(t14[1], vdupq_n_u32(24))]);
	let t17: R<2> = R([vaddq_u32(t13[0], t15[0]), vaddq_u32(t13[1], t15[1])]);
	let t18: R<2> = R([vcltq_u32(t17[0], t13[0]), vcltq_u32(t17[1], t13[1])]);
	res = R([t17[0], t17[1], vadcq_u32(t13[2], t16[0], t18[0]), vadcq_u32(t13[3], t16[1], t18[1])]);
	return res;
}

/// `tape_next`.
#[inline(always)]
unsafe fn b3_r4ss_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b10_r4s_p(l, lid0, live, arg4, x1);
	res = b12_sss_p(l, lid0, live, t0, x1, x2);
	return res;
}

/// `tape_next`.
#[inline(always)]
unsafe fn b3_r4al136r0l_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b10_r4al136r0_p(l, lid0, live, arg4, arg0, x1i);
	res = b12_lal136r0l_p(l, lid0, live, t0, arg0, x1i, x2);
	return res;
}

/// `tape_siblings_end`.
#[inline(always)]
unsafe fn b4_r4ss_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = b13_r4ss_p(l, lid0, live, arg4, x1, x2);
	let t0 = R([vdupq_n_u32(4294967295u32); 2]);
	let t1: R<2> = R([vceqq_u32(x3[0], t0[0]), vceqq_u32(x3[1], t0[1])]);
	let mut t2 = Z2;
	let t3: R<2> = R([vandq_u32(live[0], t1[0]), vandq_u32(live[1], t1[1])]);
	let t4: R<2> = R([vbicq_u32(live[0], t1[0]), vbicq_u32(live[1], t1[1])]);
	{
		let t5 = Z2;
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0]), vbslq_u32(t3[1], t5[1], t2[1])]);
	}
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = words2(x3);
			let mut t9 = [0u32; 8];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = b7_r4ss_p(l, lid0, R([vdupq_n_u32(u32::MAX); 2]), arg4, x1, t8[j]);
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
			}
			t6 = regs2(t9);
		} else {
			t6 = b7_r4sl_p(l, lid0, t4, arg4, x1, x3);
		}
		t2 = R([vbslq_u32(t4[0], t6[0], t2[0]), vbslq_u32(t4[1], t6[1], t2[1])]);
	}
	res = t2;
	return res;
}

/// `tape_siblings_end`.
#[inline(always)]
unsafe fn b4_r4al136r0l_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = b13_r4al136r0l_p(l, lid0, live, arg4, arg0, x1i, x2);
	let t0 = R([vdupq_n_u32(4294967295u32); 2]);
	let t1: R<2> = R([vceqq_u32(x3[0], t0[0]), vceqq_u32(x3[1], t0[1])]);
	let mut t2 = Z2;
	let t3: R<2> = R([vandq_u32(live[0], t1[0]), vandq_u32(live[1], t1[1])]);
	let t4: R<2> = R([vbicq_u32(live[0], t1[0]), vbicq_u32(live[1], t1[1])]);
	{
		let t5 = Z2;
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0]), vbslq_u32(t3[1], t5[1], t2[1])]);
	}
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = words2(x1i);
			let t9 = words2(x3);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = b7_r4ss_p(l, lid0, R([vdupq_n_u32(u32::MAX); 2]), arg4, (arg0 as *const u8).wrapping_add((t8[j] as usize).wrapping_mul(136)), t9[j]);
				t10[j] = vgetq_lane_u32::<0>(t12[0]);
			}
			t6 = regs2(t10);
		} else {
			t6 = b7_r4al136r0l_p(l, lid0, t4, arg4, arg0, x1i, x3);
		}
		t2 = R([vbslq_u32(t4[0], t6[0], t2[0]), vbslq_u32(t4[1], t6[1], t2[1])]);
	}
	res = t2;
	return res;
}

/// `tape_next_in`.
#[inline(always)]
unsafe fn b5_r4sss_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b10_r4s_p(l, lid0, live, arg4, x1);
	res = b14_ssss_p(l, lid0, live, t0, x1, x2, x3);
	return res;
}

/// `tape_next_in`.
#[inline(always)]
unsafe fn b5_r4al136r0ll_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, arg0: *const u8, x1i: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b10_r4al136r0_p(l, lid0, live, arg4, arg0, x1i);
	res = b14_lal136r0ll_p(l, lid0, live, t0, arg0, x1i, x2, x3);
	return res;
}

/// `tape_flags`.
#[inline(always)]
unsafe fn b6_r4ss_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = b2_r4ss_p(l, lid0, live, arg4, x1, x2);
	let t1 = R([vdupq_n_u32(4u32); 2]);
	let t2: R<2> = R([vaddq_u32(t0[0], t1[0]), vaddq_u32(t0[1], t1[1])]);
	let t3: R<2> = R([vcltq_u32(t2[0], t0[0]), vcltq_u32(t2[1], t0[1])]);
	let t4: R<4> = R([t2[0], t2[1], vadcq_u32(t0[2], vdupq_n_u32(0), t3[0]), vadcq_u32(t0[3], vdupq_n_u32(0), t3[1])]);
	let t5 = words2(R([t4[0], t4[1]]));
	let t6 = words2(R([t4[2], t4[3]]));
	let t7 = bits(&live);
	let t8 = t7.trailing_zeros() as usize % 8;
	let t9: [usize; 8] = if t7 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t7 >> 0 & 1 != 0 { 0 } else { t8 }; ((t6[j] as u64) << 32 | t5[j] as u64) as usize }, { let j = if t7 >> 1 & 1 != 0 { 1 } else { t8 }; ((t6[j] as u64) << 32 | t5[j] as u64) as usize }, { let j = if t7 >> 2 & 1 != 0 { 2 } else { t8 }; ((t6[j] as u64) << 32 | t5[j] as u64) as usize }, { let j = if t7 >> 3 & 1 != 0 { 3 } else { t8 }; ((t6[j] as u64) << 32 | t5[j] as u64) as usize }, { let j = if t7 >> 4 & 1 != 0 { 4 } else { t8 }; ((t6[j] as u64) << 32 | t5[j] as u64) as usize }, { let j = if t7 >> 5 & 1 != 0 { 5 } else { t8 }; ((t6[j] as u64) << 32 | t5[j] as u64) as usize }, { let j = if t7 >> 6 & 1 != 0 { 6 } else { t8 }; ((t6[j] as u64) << 32 | t5[j] as u64) as usize }, { let j = if t7 >> 7 & 1 != 0 { 7 } else { t8 }; ((t6[j] as u64) << 32 | t5[j] as u64) as usize }] };
	let mut t10 = Z2;
	t10[0] = vsetq_lane_u32::<0>((t9[0] as *const u8).read_unaligned() as u32, t10[0]);
	t10[0] = vsetq_lane_u32::<1>((t9[1] as *const u8).read_unaligned() as u32, t10[0]);
	t10[0] = vsetq_lane_u32::<2>((t9[2] as *const u8).read_unaligned() as u32, t10[0]);
	t10[0] = vsetq_lane_u32::<3>((t9[3] as *const u8).read_unaligned() as u32, t10[0]);
	t10[1] = vsetq_lane_u32::<0>((t9[4] as *const u8).read_unaligned() as u32, t10[1]);
	t10[1] = vsetq_lane_u32::<1>((t9[5] as *const u8).read_unaligned() as u32, t10[1]);
	t10[1] = vsetq_lane_u32::<2>((t9[6] as *const u8).read_unaligned() as u32, t10[1]);
	t10[1] = vsetq_lane_u32::<3>((t9[7] as *const u8).read_unaligned() as u32, t10[1]);
	res = t10;
	return res;
}

/// `tape_flags`.
#[inline(always)]
unsafe fn b6_r4al136r0l_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = b2_r4al136r0l_p(l, lid0, live, arg4, arg0, x1i, x2);
	let t1 = R([vdupq_n_u32(4u32); 2]);
	let t2: R<2> = R([vaddq_u32(t0[0], t1[0]), vaddq_u32(t0[1], t1[1])]);
	let t3: R<2> = R([vcltq_u32(t2[0], t0[0]), vcltq_u32(t2[1], t0[1])]);
	let t4: R<4> = R([t2[0], t2[1], vadcq_u32(t0[2], vdupq_n_u32(0), t3[0]), vadcq_u32(t0[3], vdupq_n_u32(0), t3[1])]);
	let t5 = words2(R([t4[0], t4[1]]));
	let t6 = words2(R([t4[2], t4[3]]));
	let t7 = bits(&live);
	let t8 = t7.trailing_zeros() as usize % 8;
	let t9: [usize; 8] = if t7 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t7 >> 0 & 1 != 0 { 0 } else { t8 }; ((t6[j] as u64) << 32 | t5[j] as u64) as usize }, { let j = if t7 >> 1 & 1 != 0 { 1 } else { t8 }; ((t6[j] as u64) << 32 | t5[j] as u64) as usize }, { let j = if t7 >> 2 & 1 != 0 { 2 } else { t8 }; ((t6[j] as u64) << 32 | t5[j] as u64) as usize }, { let j = if t7 >> 3 & 1 != 0 { 3 } else { t8 }; ((t6[j] as u64) << 32 | t5[j] as u64) as usize }, { let j = if t7 >> 4 & 1 != 0 { 4 } else { t8 }; ((t6[j] as u64) << 32 | t5[j] as u64) as usize }, { let j = if t7 >> 5 & 1 != 0 { 5 } else { t8 }; ((t6[j] as u64) << 32 | t5[j] as u64) as usize }, { let j = if t7 >> 6 & 1 != 0 { 6 } else { t8 }; ((t6[j] as u64) << 32 | t5[j] as u64) as usize }, { let j = if t7 >> 7 & 1 != 0 { 7 } else { t8 }; ((t6[j] as u64) << 32 | t5[j] as u64) as usize }] };
	let mut t10 = Z2;
	t10[0] = vsetq_lane_u32::<0>((t9[0] as *const u8).read_unaligned() as u32, t10[0]);
	t10[0] = vsetq_lane_u32::<1>((t9[1] as *const u8).read_unaligned() as u32, t10[0]);
	t10[0] = vsetq_lane_u32::<2>((t9[2] as *const u8).read_unaligned() as u32, t10[0]);
	t10[0] = vsetq_lane_u32::<3>((t9[3] as *const u8).read_unaligned() as u32, t10[0]);
	t10[1] = vsetq_lane_u32::<0>((t9[4] as *const u8).read_unaligned() as u32, t10[1]);
	t10[1] = vsetq_lane_u32::<1>((t9[5] as *const u8).read_unaligned() as u32, t10[1]);
	t10[1] = vsetq_lane_u32::<2>((t9[6] as *const u8).read_unaligned() as u32, t10[1]);
	t10[1] = vsetq_lane_u32::<3>((t9[7] as *const u8).read_unaligned() as u32, t10[1]);
	res = t10;
	return res;
}

/// `tape_end_of`.
#[inline(always)]
unsafe fn b7_r4ss_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b10_r4s_p(l, lid0, live, arg4, x1);
	res = b15_sss_p(l, lid0, live, t0, x1, x2);
	return res;
}

/// `tape_end_of`.
#[inline(always)]
unsafe fn b7_r4sl_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, x1: *const u8, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b10_r4s_p(l, lid0, live, arg4, x1);
	res = b15_ssl_p(l, lid0, live, t0, x1, x2);
	return res;
}

/// `tape_end_of`.
#[inline(always)]
unsafe fn b7_r4al136r0l_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b10_r4al136r0_p(l, lid0, live, arg4, arg0, x1i);
	res = b15_lal136r0l_p(l, lid0, live, t0, arg0, x1i, x2);
	return res;
}

/// `tape_first_child`.
#[inline(always)]
unsafe fn b8_r4ss_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b10_r4s_p(l, lid0, live, arg4, x1);
	res = b16_sss_p(l, lid0, live, t0, x1, x2);
	return res;
}

/// `tape_first_child`.
#[inline(always)]
unsafe fn b8_r4al136r0l_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b10_r4al136r0_p(l, lid0, live, arg4, arg0, x1i);
	res = b16_lal136r0l_p(l, lid0, live, t0, arg0, x1i, x2);
	return res;
}

/// `tape_size`.
#[inline(always)]
unsafe fn b9_r4ss_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b10_r4s_p(l, lid0, live, arg4, x1);
	let t1: R<2>;
	let t2 = bits(&live);
	let mut t3 = [0u32; 8];
	let mut t4 = t2;
	while t4 != 0 {
		let j = t4.trailing_zeros() as usize;
		t4 &= t4 - 1;
		let t5 = b17_sss_f(l, lid0, t0, x1, x2);
		t3[j] = vgetq_lane_u32::<0>(t5[0]);
	}
	t1 = regs2(t3);
	res = t1;
	return res;
}

/// `tape_size`.
#[inline(always)]
unsafe fn b9_r4al136r0l_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b10_r4al136r0_p(l, lid0, live, arg4, arg0, x1i);
	let t1: R<2>;
	let t2 = bits(&live);
	let t3 = words4(t0);
	let t4 = words2(x1i);
	let t5 = words2(x2);
	let mut t6 = [0u32; 8];
	let mut t7 = t2;
	while t7 != 0 {
		let j = t7.trailing_zeros() as usize;
		t7 &= t7 - 1;
		let t8 = b17_sss_f(l, lid0, ((t3[8 + j] as u64) << 32 | t3[j] as u64) as usize as *const u8, (arg0 as *const u8).wrapping_add((t4[j] as usize).wrapping_mul(136)), t5[j]);
		t6[j] = vgetq_lane_u32::<0>(t8[0]);
	}
	t1 = regs2(t6);
	res = t1;
	return res;
}

/// `tape_doc`.
#[inline(always)]
unsafe fn b10_r4s_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(124usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = (arg4.wrapping_add((a0 as u64).wrapping_mul(8u64) as usize) as *const *const u8).read_unaligned().wrapping_add((a1 as u64) as usize);
	return res;
}

/// `tape_doc`.
#[inline(always)]
unsafe fn b10_r4al136r0_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, arg0: *const u8, x1i: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = vdupq_n_u32(maxv_on(&live, &x1i));
	let t1: R<2> = R([vbslq_u32(live[0], x1i[0], t0), vbslq_u32(live[1], x1i[1], t0)]);
	let mut t2 = Z2;
	let t3 = minv(&t1);
	if t3 == maxv(&t1) {
		t2 = R([vdupq_n_u32(((arg0.wrapping_add(124u64 as usize) as *const u8).add(t3 as usize * 136) as *const u32).read_unaligned() as u32); 2]);
	} else {
		t2[0] = vsetq_lane_u32::<0>(((arg0.wrapping_add(124u64 as usize) as *const u8).add(vgetq_lane_u32::<0>(t1[0]) as usize * 136) as *const u32).read_unaligned() as u32, t2[0]);
		t2[0] = vsetq_lane_u32::<1>(((arg0.wrapping_add(124u64 as usize) as *const u8).add(vgetq_lane_u32::<1>(t1[0]) as usize * 136) as *const u32).read_unaligned() as u32, t2[0]);
		t2[0] = vsetq_lane_u32::<2>(((arg0.wrapping_add(124u64 as usize) as *const u8).add(vgetq_lane_u32::<2>(t1[0]) as usize * 136) as *const u32).read_unaligned() as u32, t2[0]);
		t2[0] = vsetq_lane_u32::<3>(((arg0.wrapping_add(124u64 as usize) as *const u8).add(vgetq_lane_u32::<3>(t1[0]) as usize * 136) as *const u32).read_unaligned() as u32, t2[0]);
		t2[1] = vsetq_lane_u32::<0>(((arg0.wrapping_add(124u64 as usize) as *const u8).add(vgetq_lane_u32::<0>(t1[1]) as usize * 136) as *const u32).read_unaligned() as u32, t2[1]);
		t2[1] = vsetq_lane_u32::<1>(((arg0.wrapping_add(124u64 as usize) as *const u8).add(vgetq_lane_u32::<1>(t1[1]) as usize * 136) as *const u32).read_unaligned() as u32, t2[1]);
		t2[1] = vsetq_lane_u32::<2>(((arg0.wrapping_add(124u64 as usize) as *const u8).add(vgetq_lane_u32::<2>(t1[1]) as usize * 136) as *const u32).read_unaligned() as u32, t2[1]);
		t2[1] = vsetq_lane_u32::<3>(((arg0.wrapping_add(124u64 as usize) as *const u8).add(vgetq_lane_u32::<3>(t1[1]) as usize * 136) as *const u32).read_unaligned() as u32, t2[1]);
	}
	let t4 = vdupq_n_u32(maxv_on(&live, &t2));
	let t5: R<2> = R([vbslq_u32(live[0], t2[0], t4), vbslq_u32(live[1], t2[1], t4)]);
	let mut t6 = Z4;
	let t7 = minv(&t5);
	if t7 == maxv(&t5) {
		let t8 = ((arg4 as *const u8).add(t7 as usize * 8) as *const u64).read_unaligned();
		t6 = R([vdupq_n_u32(t8 as u32), vdupq_n_u32(t8 as u32), vdupq_n_u32((t8 >> 32) as u32), vdupq_n_u32((t8 >> 32) as u32)]);
	} else {
		{ let v = ((arg4 as *const u8).add(vgetq_lane_u32::<0>(t5[0]) as usize * 8) as *const u64).read_unaligned(); t6[0] = vsetq_lane_u32::<0>(v as u32, t6[0]); t6[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t6[2]); }
		{ let v = ((arg4 as *const u8).add(vgetq_lane_u32::<1>(t5[0]) as usize * 8) as *const u64).read_unaligned(); t6[0] = vsetq_lane_u32::<1>(v as u32, t6[0]); t6[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t6[2]); }
		{ let v = ((arg4 as *const u8).add(vgetq_lane_u32::<2>(t5[0]) as usize * 8) as *const u64).read_unaligned(); t6[0] = vsetq_lane_u32::<2>(v as u32, t6[0]); t6[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t6[2]); }
		{ let v = ((arg4 as *const u8).add(vgetq_lane_u32::<3>(t5[0]) as usize * 8) as *const u64).read_unaligned(); t6[0] = vsetq_lane_u32::<3>(v as u32, t6[0]); t6[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t6[2]); }
		{ let v = ((arg4 as *const u8).add(vgetq_lane_u32::<0>(t5[1]) as usize * 8) as *const u64).read_unaligned(); t6[1] = vsetq_lane_u32::<0>(v as u32, t6[1]); t6[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t6[3]); }
		{ let v = ((arg4 as *const u8).add(vgetq_lane_u32::<1>(t5[1]) as usize * 8) as *const u64).read_unaligned(); t6[1] = vsetq_lane_u32::<1>(v as u32, t6[1]); t6[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t6[3]); }
		{ let v = ((arg4 as *const u8).add(vgetq_lane_u32::<2>(t5[1]) as usize * 8) as *const u64).read_unaligned(); t6[1] = vsetq_lane_u32::<2>(v as u32, t6[1]); t6[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t6[3]); }
		{ let v = ((arg4 as *const u8).add(vgetq_lane_u32::<3>(t5[1]) as usize * 8) as *const u64).read_unaligned(); t6[1] = vsetq_lane_u32::<3>(v as u32, t6[1]); t6[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t6[3]); }
	}
	let t9 = vdupq_n_u32(maxv_on(&live, &x1i));
	let t10: R<2> = R([vbslq_u32(live[0], x1i[0], t9), vbslq_u32(live[1], x1i[1], t9)]);
	let mut t11 = Z2;
	let t12 = minv(&t10);
	if t12 == maxv(&t10) {
		t11 = R([vdupq_n_u32(((arg0 as *const u8).add(t12 as usize * 136) as *const u32).read_unaligned() as u32); 2]);
	} else {
		t11[0] = vsetq_lane_u32::<0>(((arg0 as *const u8).add(vgetq_lane_u32::<0>(t10[0]) as usize * 136) as *const u32).read_unaligned() as u32, t11[0]);
		t11[0] = vsetq_lane_u32::<1>(((arg0 as *const u8).add(vgetq_lane_u32::<1>(t10[0]) as usize * 136) as *const u32).read_unaligned() as u32, t11[0]);
		t11[0] = vsetq_lane_u32::<2>(((arg0 as *const u8).add(vgetq_lane_u32::<2>(t10[0]) as usize * 136) as *const u32).read_unaligned() as u32, t11[0]);
		t11[0] = vsetq_lane_u32::<3>(((arg0 as *const u8).add(vgetq_lane_u32::<3>(t10[0]) as usize * 136) as *const u32).read_unaligned() as u32, t11[0]);
		t11[1] = vsetq_lane_u32::<0>(((arg0 as *const u8).add(vgetq_lane_u32::<0>(t10[1]) as usize * 136) as *const u32).read_unaligned() as u32, t11[1]);
		t11[1] = vsetq_lane_u32::<1>(((arg0 as *const u8).add(vgetq_lane_u32::<1>(t10[1]) as usize * 136) as *const u32).read_unaligned() as u32, t11[1]);
		t11[1] = vsetq_lane_u32::<2>(((arg0 as *const u8).add(vgetq_lane_u32::<2>(t10[1]) as usize * 136) as *const u32).read_unaligned() as u32, t11[1]);
		t11[1] = vsetq_lane_u32::<3>(((arg0 as *const u8).add(vgetq_lane_u32::<3>(t10[1]) as usize * 136) as *const u32).read_unaligned() as u32, t11[1]);
	}
	let t13: R<2> = R([vaddq_u32(t6[0], t11[0]), vaddq_u32(t6[1], t11[1])]);
	let t14: R<2> = R([vcltq_u32(t13[0], t6[0]), vcltq_u32(t13[1], t6[1])]);
	res = R([t13[0], t13[1], vadcq_u32(t6[2], vdupq_n_u32(0), t14[0]), vadcq_u32(t6[3], vdupq_n_u32(0), t14[1])]);
	return res;
}

/// `tape_number`.
#[inline(always)]
unsafe fn b11_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = b18_sss_p(l, lid0, live, x0, x1, x2);
	return res;
}

/// `tape_number`.
#[inline(always)]
unsafe fn b11_lal136r0l_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = b18_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	return res;
}

/// `clif_tape_next`.
#[inline(always)]
unsafe fn b12_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = b19_sss_p(l, lid0, live, x0, x1, x2);
	return res;
}

/// `clif_tape_next`.
#[inline(always)]
unsafe fn b12_lal136r0l_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = b19_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	return res;
}

/// `tape_parent`.
#[inline(always)]
unsafe fn b13_r4ss_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b10_r4s_p(l, lid0, live, arg4, x1);
	res = b20_sss_p(l, lid0, live, t0, x1, x2);
	return res;
}

/// `tape_parent`.
#[inline(always)]
unsafe fn b13_r4al136r0l_p(l: &Launch, lid0: u32, k: R<2>, arg4: *const u8, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b10_r4al136r0_p(l, lid0, live, arg4, arg0, x1i);
	res = b20_lal136r0l_p(l, lid0, live, t0, arg0, x1i, x2);
	return res;
}

/// `clif_tape_next_in`.
#[inline(always)]
unsafe fn b14_ssss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = b21_ssss_p(l, lid0, live, x0, x1, x2, x3);
	return res;
}

/// `clif_tape_next_in`.
#[inline(always)]
unsafe fn b14_lal136r0ll_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = b21_lal136r0ll_p(l, lid0, live, x0, arg0, x1i, x2, x3);
	return res;
}

/// `clif_tape_end_of`.
#[inline(always)]
unsafe fn b15_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = b22_sss_p(l, lid0, live, x0, x1, x2);
	return res;
}

/// `clif_tape_end_of`.
#[inline(always)]
unsafe fn b15_ssl_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = b22_ssl_p(l, lid0, live, x0, x1, x2);
	return res;
}

/// `clif_tape_end_of`.
#[inline(always)]
unsafe fn b15_lal136r0l_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = b22_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	return res;
}

/// `clif_tape_first_child`.
#[inline(always)]
unsafe fn b16_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = b23_sss_p(l, lid0, live, x0, x1, x2);
	return res;
}

/// `clif_tape_first_child`.
#[inline(always)]
unsafe fn b16_lal136r0l_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = b23_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	return res;
}

/// `clif_tape_size`.
#[inline(always)]
unsafe fn b17_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res = Z2;
	res = b24_sss_f(l, lid0, x0, x1, x2);
	return res;
}

/// `clif_tape_number`.
#[inline(always)]
unsafe fn b18_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = b25_sss_p(l, lid0, live, x0, x1, x2);
	return res;
}

/// `clif_tape_number`.
#[inline(always)]
unsafe fn b18_lal136r0l_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = b25_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	return res;
}

/// `clif_f16_next`.
#[inline(always)]
unsafe fn b19_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = b26_sss_p(l, lid0, live, x0, x1, x2);
	let t0 = R([vdupq_n_u32(4294967295u32); 2]);
	let t1: R<2> = R([vceqq_u32(x3[0], t0[0]), vceqq_u32(x3[1], t0[1])]);
	let mut t2 = Z2;
	let t3: R<2> = R([vandq_u32(live[0], t1[0]), vandq_u32(live[1], t1[1])]);
	let t4: R<2> = R([vbicq_u32(live[0], t1[0]), vbicq_u32(live[1], t1[1])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0]), vbslq_u32(t3[1], t0[1], t2[1])]);
	}
	if any(&t4) {
		let t5 = b22_ssl_p(l, lid0, t4, x0, x1, x3);
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = words2(t5);
			let mut t9 = [0u32; 8];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = b21_ssss_f(l, lid0, x0, x1, x2, t8[j]);
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
			}
			t6 = regs2(t9);
		} else {
			t6 = b21_sssl_p(l, lid0, t4, x0, x1, x2, t5);
		}
		t2 = R([vbslq_u32(t4[0], t6[0], t2[0]), vbslq_u32(t4[1], t6[1], t2[1])]);
	}
	res = t2;
	return res;
}

/// `clif_f16_next`.
#[inline(always)]
unsafe fn b19_lal136r0l_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = b26_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	let t0 = R([vdupq_n_u32(4294967295u32); 2]);
	let t1: R<2> = R([vceqq_u32(x3[0], t0[0]), vceqq_u32(x3[1], t0[1])]);
	let mut t2 = Z2;
	let t3: R<2> = R([vandq_u32(live[0], t1[0]), vandq_u32(live[1], t1[1])]);
	let t4: R<2> = R([vbicq_u32(live[0], t1[0]), vbicq_u32(live[1], t1[1])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0]), vbslq_u32(t3[1], t0[1], t2[1])]);
	}
	if any(&t4) {
		let t5 = b22_lal136r0l_p(l, lid0, t4, x0, arg0, x1i, x3);
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = words4(x0);
			let t9 = words2(x1i);
			let t10 = words2(x2);
			let t11 = words2(t5);
			let mut t12 = [0u32; 8];
			let mut t13 = t7;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = b21_ssss_f(l, lid0, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, (arg0 as *const u8).wrapping_add((t9[j] as usize).wrapping_mul(136)), t10[j], t11[j]);
				t12[j] = vgetq_lane_u32::<0>(t14[0]);
			}
			t6 = regs2(t12);
		} else {
			t6 = b21_lal136r0ll_p(l, lid0, t4, x0, arg0, x1i, x2, t5);
		}
		t2 = R([vbslq_u32(t4[0], t6[0], t2[0]), vbslq_u32(t4[1], t6[1], t2[1])]);
	}
	res = t2;
	return res;
}

/// `clif_tape_parent`.
#[inline(always)]
unsafe fn b20_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = b26_sss_p(l, lid0, live, x0, x1, x2);
	return res;
}

/// `clif_tape_parent`.
#[inline(always)]
unsafe fn b20_lal136r0l_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = b26_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	return res;
}

/// `clif_f16_next_in`.
#[inline(always)]
unsafe fn b21_ssss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	x4 = b22_sss_p(l, lid0, live, x0, x1, x2);
	let t0 = R([vdupq_n_u32(x3); 2]);
	let t1: R<2> = R([vcltq_u32(x4[0], t0[0]), vcltq_u32(x4[1], t0[1])]);
	let mut t2 = Z2;
	let t3: R<2> = R([vandq_u32(live[0], t1[0]), vandq_u32(live[1], t1[1])]);
	let t4: R<2> = R([vbicq_u32(live[0], t1[0]), vbicq_u32(live[1], t1[1])]);
	{
		t2 = R([vbslq_u32(t3[0], x4[0], t2[0]), vbslq_u32(t3[1], x4[1], t2[1])]);
	}
	{
		let t5 = R([vdupq_n_u32(4294967295u32); 2]);
		t2 = R([vbslq_u32(t4[0], t5[0], t2[0]), vbslq_u32(t4[1], t5[1], t2[1])]);
	}
	res = t2;
	return res;
}

/// `clif_f16_next_in`.
#[inline(always)]
unsafe fn b21_ssss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<2> {
	let mut x4 = Z2;
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res = Z2;
	x4 = b22_sss_f(l, lid0, x0, x1, x2);
	let t0 = R([vdupq_n_u32(x3); 2]);
	let t1: R<2> = R([vcltq_u32(x4[0], t0[0]), vcltq_u32(x4[1], t0[1])]);
	let mut t2 = Z2;
	let t3: R<2> = R([vmvnq_u32(t1[0]), vmvnq_u32(t1[1])]);
	{
		t2 = R([vbslq_u32(t1[0], x4[0], t2[0]), vbslq_u32(t1[1], x4[1], t2[1])]);
	}
	{
		let t4 = R([vdupq_n_u32(4294967295u32); 2]);
		t2 = R([vbslq_u32(t3[0], t4[0], t2[0]), vbslq_u32(t3[1], t4[1], t2[1])]);
	}
	res = t2;
	return res;
}

/// `clif_f16_next_in`.
#[inline(always)]
unsafe fn b21_sssl_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	x4 = b22_sss_p(l, lid0, live, x0, x1, x2);
	let t0: R<2> = R([vcltq_u32(x4[0], x3[0]), vcltq_u32(x4[1], x3[1])]);
	let mut t1 = Z2;
	let t2: R<2> = R([vandq_u32(live[0], t0[0]), vandq_u32(live[1], t0[1])]);
	let t3: R<2> = R([vbicq_u32(live[0], t0[0]), vbicq_u32(live[1], t0[1])]);
	{
		t1 = R([vbslq_u32(t2[0], x4[0], t1[0]), vbslq_u32(t2[1], x4[1], t1[1])]);
	}
	{
		let t4 = R([vdupq_n_u32(4294967295u32); 2]);
		t1 = R([vbslq_u32(t3[0], t4[0], t1[0]), vbslq_u32(t3[1], t4[1], t1[1])]);
	}
	res = t1;
	return res;
}

/// `clif_f16_next_in`.
#[inline(always)]
unsafe fn b21_lal136r0ll_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	x4 = b22_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	let t0: R<2> = R([vcltq_u32(x4[0], x3[0]), vcltq_u32(x4[1], x3[1])]);
	let mut t1 = Z2;
	let t2: R<2> = R([vandq_u32(live[0], t0[0]), vandq_u32(live[1], t0[1])]);
	let t3: R<2> = R([vbicq_u32(live[0], t0[0]), vbicq_u32(live[1], t0[1])]);
	{
		t1 = R([vbslq_u32(t2[0], x4[0], t1[0]), vbslq_u32(t2[1], x4[1], t1[1])]);
	}
	{
		let t4 = R([vdupq_n_u32(4294967295u32); 2]);
		t1 = R([vbslq_u32(t3[0], t4[0], t1[0]), vbslq_u32(t3[1], t4[1], t1[1])]);
	}
	res = t1;
	return res;
}

/// `clif_f16_end_of`.
#[inline(always)]
unsafe fn b22_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b24_sss_p(l, lid0, live, x0, x1, x2);
	res = b27_sssl_p(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `clif_f16_end_of`.
#[inline(always)]
unsafe fn b22_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res = Z2;
	let t0 = b24_sss_f(l, lid0, x0, x1, x2);
	res = b27_sssl_f(l, lid0, x0, x1, x2, t0);
	return res;
}

/// `clif_f16_end_of`.
#[inline(always)]
unsafe fn b22_ssl_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b24_ssl_p(l, lid0, live, x0, x1, x2);
	res = b27_ssll_p(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `clif_f16_end_of`.
#[inline(always)]
unsafe fn b22_lal136r0l_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b24_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	res = b27_lal136r0ll_p(l, lid0, live, x0, arg0, x1i, x2, t0);
	return res;
}

/// `clif_f16_first_child`.
#[inline(always)]
unsafe fn b23_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b24_sss_p(l, lid0, live, x0, x1, x2);
	let t1 = R([vdupq_n_u32(1u32); 2]);
	let t2: R<2> = R([vcgtq_u32(t0[0], t1[0]), vcgtq_u32(t0[1], t1[1])]);
	let mut t3 = Z2;
	let t4: R<2> = R([vandq_u32(live[0], t2[0]), vandq_u32(live[1], t2[1])]);
	let t5: R<2> = R([vbicq_u32(live[0], t2[0]), vbicq_u32(live[1], t2[1])]);
	{
		let t6 = R([vdupq_n_u32(x2.wrapping_add(1u32)); 2]);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0]), vbslq_u32(t4[1], t6[1], t3[1])]);
	}
	{
		let t7 = R([vdupq_n_u32(4294967295u32); 2]);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0]), vbslq_u32(t5[1], t7[1], t3[1])]);
	}
	res = t3;
	return res;
}

/// `clif_f16_first_child`.
#[inline(always)]
unsafe fn b23_lal136r0l_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b24_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	let t1 = R([vdupq_n_u32(1u32); 2]);
	let t2: R<2> = R([vcgtq_u32(t0[0], t1[0]), vcgtq_u32(t0[1], t1[1])]);
	let mut t3 = Z2;
	let t4: R<2> = R([vandq_u32(live[0], t2[0]), vandq_u32(live[1], t2[1])]);
	let t5: R<2> = R([vbicq_u32(live[0], t2[0]), vbicq_u32(live[1], t2[1])]);
	{
		let t6: R<2> = R([vaddq_u32(x2[0], t1[0]), vaddq_u32(x2[1], t1[1])]);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0]), vbslq_u32(t4[1], t6[1], t3[1])]);
	}
	{
		let t7 = R([vdupq_n_u32(4294967295u32); 2]);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0]), vbslq_u32(t5[1], t7[1], t3[1])]);
	}
	res = t3;
	return res;
}

/// `clif_f16_size`.
#[inline(always)]
unsafe fn b24_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = b28_sss_p(l, lid0, live, x0, x1, x2);
	let t0 = R([vdupq_n_u32(1u32); 2]);
	let t1: R<2> = R([vandq_u32(x3[0], t0[0]), vandq_u32(x3[1], t0[1])]);
	let t2 = Z2;
	let t3: R<2> = R([vceqq_u32(t1[0], t2[0]), vceqq_u32(t1[1], t2[1])]);
	let t4: R<2> = R([vmvnq_u32(t3[0]), vmvnq_u32(t3[1])]);
	let mut t5 = Z2;
	let t6: R<2> = R([vandq_u32(live[0], t4[0]), vandq_u32(live[1], t4[1])]);
	let t7: R<2> = R([vbicq_u32(live[0], t4[0]), vbicq_u32(live[1], t4[1])]);
	{
		t5 = R([vbslq_u32(t6[0], t0[0], t5[0]), vbslq_u32(t6[1], t0[1], t5[1])]);
	}
	if any(&t7) {
		let t8: R<4> = R([vorrq_u32(vshrq_n_u32::<1>(x3[0]), vshlq_n_u32::<31>(x3[2])), vorrq_u32(vshrq_n_u32::<1>(x3[1]), vshlq_n_u32::<31>(x3[3])), vshrq_n_u32::<1>(x3[2]), vshrq_n_u32::<1>(x3[3])]);
		let t9: R<2> = R([t8[0], t8[1]]);
		let t10: R<2>;
		let t11 = bits(&t7);
		if t11.count_ones() <= 2 {
			let t12 = words2(t9);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = b29_ss_f(l, lid0, t12[j], 1u32);
				t13[j] = t15;
			}
			t10 = regs2(t13);
		} else {
			t10 = b29_ls_p(l, lid0, t7, t9, 1u32);
		}
		t5 = R([vbslq_u32(t7[0], t10[0], t5[0]), vbslq_u32(t7[1], t10[1], t5[1])]);
	}
	res = t5;
	return res;
}

/// `clif_f16_size`.
#[inline(always)]
unsafe fn b24_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3 = Z4;
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res = Z2;
	x3 = b28_sss_f(l, lid0, x0, x1, x2);
	let t0 = R([vdupq_n_u32(1u32); 2]);
	let t1: R<2> = R([vandq_u32(x3[0], t0[0]), vandq_u32(x3[1], t0[1])]);
	let t2 = Z2;
	let t3: R<2> = R([vceqq_u32(t1[0], t2[0]), vceqq_u32(t1[1], t2[1])]);
	let t4: R<2> = R([vmvnq_u32(t3[0]), vmvnq_u32(t3[1])]);
	let mut t5 = Z2;
	let t6: R<2> = R([vmvnq_u32(t4[0]), vmvnq_u32(t4[1])]);
	{
		t5 = R([vbslq_u32(t4[0], t0[0], t5[0]), vbslq_u32(t4[1], t0[1], t5[1])]);
	}
	if any(&t6) {
		let t7: R<4> = R([vorrq_u32(vshrq_n_u32::<1>(x3[0]), vshlq_n_u32::<31>(x3[2])), vorrq_u32(vshrq_n_u32::<1>(x3[1]), vshlq_n_u32::<31>(x3[3])), vshrq_n_u32::<1>(x3[2]), vshrq_n_u32::<1>(x3[3])]);
		let t8: R<2> = R([t7[0], t7[1]]);
		let t9: R<2>;
		let t10 = bits(&t6);
		if t10.count_ones() <= 2 {
			let t11 = words2(t8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = b29_ss_f(l, lid0, t11[j], 1u32);
				t12[j] = t14;
			}
			t9 = regs2(t12);
		} else {
			t9 = b29_ls_p(l, lid0, t6, t8, 1u32);
		}
		t5 = R([vbslq_u32(t6[0], t9[0], t5[0]), vbslq_u32(t6[1], t9[1], t5[1])]);
	}
	res = t5;
	return res;
}

/// `clif_f16_size`.
#[inline(always)]
unsafe fn b24_ssl_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = b28_ssl_p(l, lid0, live, x0, x1, x2);
	let t0 = R([vdupq_n_u32(1u32); 2]);
	let t1: R<2> = R([vandq_u32(x3[0], t0[0]), vandq_u32(x3[1], t0[1])]);
	let t2 = Z2;
	let t3: R<2> = R([vceqq_u32(t1[0], t2[0]), vceqq_u32(t1[1], t2[1])]);
	let t4: R<2> = R([vmvnq_u32(t3[0]), vmvnq_u32(t3[1])]);
	let mut t5 = Z2;
	let t6: R<2> = R([vandq_u32(live[0], t4[0]), vandq_u32(live[1], t4[1])]);
	let t7: R<2> = R([vbicq_u32(live[0], t4[0]), vbicq_u32(live[1], t4[1])]);
	{
		t5 = R([vbslq_u32(t6[0], t0[0], t5[0]), vbslq_u32(t6[1], t0[1], t5[1])]);
	}
	if any(&t7) {
		let t8: R<4> = R([vorrq_u32(vshrq_n_u32::<1>(x3[0]), vshlq_n_u32::<31>(x3[2])), vorrq_u32(vshrq_n_u32::<1>(x3[1]), vshlq_n_u32::<31>(x3[3])), vshrq_n_u32::<1>(x3[2]), vshrq_n_u32::<1>(x3[3])]);
		let t9: R<2> = R([t8[0], t8[1]]);
		let t10: R<2>;
		let t11 = bits(&t7);
		if t11.count_ones() <= 2 {
			let t12 = words2(t9);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = b29_ss_f(l, lid0, t12[j], 1u32);
				t13[j] = t15;
			}
			t10 = regs2(t13);
		} else {
			t10 = b29_ls_p(l, lid0, t7, t9, 1u32);
		}
		t5 = R([vbslq_u32(t7[0], t10[0], t5[0]), vbslq_u32(t7[1], t10[1], t5[1])]);
	}
	res = t5;
	return res;
}

/// `clif_f16_size`.
#[inline(always)]
unsafe fn b24_lal136r0l_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = b28_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	let t0 = R([vdupq_n_u32(1u32); 2]);
	let t1: R<2> = R([vandq_u32(x3[0], t0[0]), vandq_u32(x3[1], t0[1])]);
	let t2 = Z2;
	let t3: R<2> = R([vceqq_u32(t1[0], t2[0]), vceqq_u32(t1[1], t2[1])]);
	let t4: R<2> = R([vmvnq_u32(t3[0]), vmvnq_u32(t3[1])]);
	let mut t5 = Z2;
	let t6: R<2> = R([vandq_u32(live[0], t4[0]), vandq_u32(live[1], t4[1])]);
	let t7: R<2> = R([vbicq_u32(live[0], t4[0]), vbicq_u32(live[1], t4[1])]);
	{
		t5 = R([vbslq_u32(t6[0], t0[0], t5[0]), vbslq_u32(t6[1], t0[1], t5[1])]);
	}
	if any(&t7) {
		let t8: R<4> = R([vorrq_u32(vshrq_n_u32::<1>(x3[0]), vshlq_n_u32::<31>(x3[2])), vorrq_u32(vshrq_n_u32::<1>(x3[1]), vshlq_n_u32::<31>(x3[3])), vshrq_n_u32::<1>(x3[2]), vshrq_n_u32::<1>(x3[3])]);
		let t9: R<2> = R([t8[0], t8[1]]);
		let t10: R<2>;
		let t11 = bits(&t7);
		if t11.count_ones() <= 2 {
			let t12 = words2(t9);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = b29_ss_f(l, lid0, t12[j], 1u32);
				t13[j] = t15;
			}
			t10 = regs2(t13);
		} else {
			t10 = b29_ls_p(l, lid0, t7, t9, 1u32);
		}
		t5 = R([vbslq_u32(t7[0], t10[0], t5[0]), vbslq_u32(t7[1], t10[1], t5[1])]);
	}
	res = t5;
	return res;
}

/// `clif_f16_number`.
#[inline(always)]
unsafe fn b25_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = b31_ssss_p(l, lid0, live, x0, x1, 0u32, x2.wrapping_shr(10u32 as u32));
	let t1 = b30_sssss_p(l, lid0, live, x0, x1, t0, x2 & 1023u32, 1u32);
	x3 = t1 as u32;
	x4 = b32_sss_p(l, lid0, live, x0, x1, 76u32);
	if ((x3) < (x4)) {
		res = R([vdupq_n_u32(x3); 2]);
		return res;
	}
	let t2: R<4>;
	let t3 = bits(&live);
	let mut t4 = [0u32; 16];
	let mut t5 = t3;
	while t5 != 0 {
		let j = t5.trailing_zeros() as usize;
		t5 &= t5 - 1;
		let t6 = b33_ssss_f(l, lid0, x0, x1, 0u32, x2);
		let t7: u64 = t6;
		t4[j] = t7 as u32;
		t4[8 + j] = (t7 >> 32) as u32;
	}
	t2 = regs4(t4);
	x5 = R([t2[0], t2[1]]);
	let t8 = b32_sss_p(l, lid0, live, x0, x1, 80u32);
	let t9 = R([vdupq_n_u32(x4.wrapping_add(x3.wrapping_sub(x4).wrapping_mul(t8))); 2]);
	res = R([vaddq_u32(t9[0], x5[0]), vaddq_u32(t9[1], x5[1])]);
	return res;
}

/// `clif_f16_number`.
#[inline(always)]
unsafe fn b25_lal136r0l_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))), vshlq_u32(x2[1], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t1 = b31_lal136r0sl_p(l, lid0, live, x0, arg0, x1i, 0u32, t0);
	let t2 = R([vdupq_n_u32(1023u32); 2]);
	let t3: R<2> = R([vandq_u32(x2[0], t2[0]), vandq_u32(x2[1], t2[1])]);
	let t4 = b30_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, t1, t3, 1u32);
	x3 = R([t4[0], t4[1]]);
	x4 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 76u32);
	let t5: R<2> = R([vcltq_u32(x3[0], x4[0]), vcltq_u32(x3[1], x4[1])]);
	let t6: R<2> = R([vandq_u32(live[0], t5[0]), vandq_u32(live[1], t5[1])]);
	{
		res = R([vbslq_u32(t6[0], x3[0], res[0]), vbslq_u32(t6[1], x3[1], res[1])]);
		live = R([vbicq_u32(live[0], t6[0]), vbicq_u32(live[1], t6[1])]);
	}
	if any(&live) {
		let t7: R<4>;
		let t8 = bits(&live);
		let t9 = words4(x0);
		let t10 = words2(x1i);
		let t11 = words2(x2);
		let mut t12 = [0u32; 16];
		let mut t13 = t8;
		while t13 != 0 {
			let j = t13.trailing_zeros() as usize;
			t13 &= t13 - 1;
			let t14 = b33_ssss_f(l, lid0, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, (arg0 as *const u8).wrapping_add((t10[j] as usize).wrapping_mul(136)), 0u32, t11[j]);
			let t15: u64 = t14;
			t12[j] = t15 as u32;
			t12[8 + j] = (t15 >> 32) as u32;
		}
		t7 = regs4(t12);
		x5 = R([t7[0], t7[1]]);
		let t16: R<2> = R([vsubq_u32(x3[0], x4[0]), vsubq_u32(x3[1], x4[1])]);
		let t17 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 80u32);
		let t18: R<2> = R([vmulq_u32(t16[0], t17[0]), vmulq_u32(t16[1], t17[1])]);
		let t19: R<2> = R([vaddq_u32(x4[0], t18[0]), vaddq_u32(x4[1], t18[1])]);
		let t20: R<2> = R([vaddq_u32(t19[0], x5[0]), vaddq_u32(t19[1], x5[1])]);
		res = R([vbslq_u32(live[0], t20[0], res[0]), vbslq_u32(live[1], t20[1], res[1])]);
		live = R([vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])]);
	}
	res
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b26_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = b34_sss_p(l, lid0, live, x0, x1, x2);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1: u64 = 1u64.wrapping_shl(32u64 as u32);
		let t2 = R([vdupq_n_u32(t1 as u32); 2]);
		let t3 = R([vdupq_n_u32((t1 >> 32) as u32); 2]);
		let t4: R<4> = R([vandq_u32(x3[0], t2[0]), vandq_u32(x3[1], t2[1]), vandq_u32(x3[2], t3[0]), vandq_u32(x3[3], t3[1])]);
		let t5 = Z2;
		let t6: R<2> = R([veq64q_u32(t4[0], t4[2], t5[0], vdupq_n_u32(0)), veq64q_u32(t4[1], t4[3], t5[1], vdupq_n_u32(0))]);
		let t7: R<2> = R([vmvnq_u32(t6[0]), vmvnq_u32(t6[1])]);
		t0 = R([vandq_u32(t0[0], t7[0]), vandq_u32(t0[1], t7[1])]);
		if !any(&t0) { break; }
		let t8: R<2> = R([x3[0], x3[1]]);
		let t9 = b34_ssl_p(l, lid0, t0, x0, x1, t8);
		x3 = R([vbslq_u32(t0[0], t9[0], x3[0]), vbslq_u32(t0[1], t9[1], x3[1]), vbslq_u32(t0[0], t9[2], x3[2]), vbslq_u32(t0[1], t9[3], x3[3])]);
	}
	res = R([x3[0], x3[1]]);
	return res;
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b26_lal136r0l_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = b34_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1: u64 = 1u64.wrapping_shl(32u64 as u32);
		let t2 = R([vdupq_n_u32(t1 as u32); 2]);
		let t3 = R([vdupq_n_u32((t1 >> 32) as u32); 2]);
		let t4: R<4> = R([vandq_u32(x3[0], t2[0]), vandq_u32(x3[1], t2[1]), vandq_u32(x3[2], t3[0]), vandq_u32(x3[3], t3[1])]);
		let t5 = Z2;
		let t6: R<2> = R([veq64q_u32(t4[0], t4[2], t5[0], vdupq_n_u32(0)), veq64q_u32(t4[1], t4[3], t5[1], vdupq_n_u32(0))]);
		let t7: R<2> = R([vmvnq_u32(t6[0]), vmvnq_u32(t6[1])]);
		t0 = R([vandq_u32(t0[0], t7[0]), vandq_u32(t0[1], t7[1])]);
		if !any(&t0) { break; }
		let t8: R<2> = R([x3[0], x3[1]]);
		let t9 = b34_lal136r0l_p(l, lid0, t0, x0, arg0, x1i, t8);
		x3 = R([vbslq_u32(t0[0], t9[0], x3[0]), vbslq_u32(t0[1], t9[1], x3[1]), vbslq_u32(t0[0], t9[2], x3[2]), vbslq_u32(t0[1], t9[3], x3[3])]);
	}
	res = R([x3[0], x3[1]]);
	return res;
}

/// `clif_t_hop`.
#[inline(always)]
unsafe fn b27_sssl_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = R([vdupq_n_u32(x2); 2]);
	let t1: R<2> = R([vaddq_u32(t0[0], x3[0]), vaddq_u32(t0[1], x3[1])]);
	let t2 = b29_ls_p(l, lid0, live, t1, x2.wrapping_add(1u32));
	let mut t3: bool = 16u32 != 0u32;
	if t3 {
		t3 = 4u32 == 12u32;
	}
	let t4: u32;
	if t3 {
		t4 = 16u32;
	} else {
		t4 = (x1.wrapping_add((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	}
	let t5 = b36_ls_p(l, lid0, live, t2, t4);
	res = b29_ls_p(l, lid0, live, t5, x2.wrapping_add(1u32));
	return res;
}

/// `clif_t_hop`.
#[inline(always)]
unsafe fn b27_sssl_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: R<2>) -> R<2> {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res = Z2;
	let t0 = R([vdupq_n_u32(x2); 2]);
	let t1: R<2> = R([vaddq_u32(t0[0], x3[0]), vaddq_u32(t0[1], x3[1])]);
	let t2 = b35_ls_f(l, lid0, t1, x2.wrapping_add(1u32));
	let mut t3: bool = 16u32 != 0u32;
	if t3 {
		t3 = 4u32 == 12u32;
	}
	let t4: u32;
	if t3 {
		t4 = 16u32;
	} else {
		t4 = (x1.wrapping_add((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	}
	let t5 = b36_ls_f(l, lid0, t2, t4);
	res = b35_ls_f(l, lid0, t5, x2.wrapping_add(1u32));
	return res;
}

/// `clif_t_hop`.
#[inline(always)]
unsafe fn b27_ssll_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = R([vaddq_u32(x2[0], x3[0]), vaddq_u32(x2[1], x3[1])]);
	let t1 = R([vdupq_n_u32(1u32); 2]);
	let t2: R<2> = R([vaddq_u32(x2[0], t1[0]), vaddq_u32(x2[1], t1[1])]);
	let t3 = b35_ll_p(l, lid0, live, t0, t2);
	let mut t4: bool = 16u32 != 0u32;
	if t4 {
		t4 = 4u32 == 12u32;
	}
	let t5: u32;
	if t4 {
		t5 = 16u32;
	} else {
		t5 = (x1.wrapping_add((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	}
	let t6 = b36_ls_p(l, lid0, live, t3, t5);
	let t7: R<2> = R([vaddq_u32(x2[0], t1[0]), vaddq_u32(x2[1], t1[1])]);
	res = b35_ll_p(l, lid0, live, t6, t7);
	return res;
}

/// `clif_t_hop`.
#[inline(always)]
unsafe fn b27_lal136r0ll_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = R([vaddq_u32(x2[0], x3[0]), vaddq_u32(x2[1], x3[1])]);
	let t1 = R([vdupq_n_u32(1u32); 2]);
	let t2: R<2> = R([vaddq_u32(x2[0], t1[0]), vaddq_u32(x2[1], t1[1])]);
	let t3 = b35_ll_p(l, lid0, live, t0, t2);
	let mut t4: bool = 16u32 != 0u32;
	if t4 {
		t4 = 4u32 == 12u32;
	}
	let t5: R<2>;
	if t4 {
		t5 = R([vdupq_n_u32(16u32); 2]);
	} else {
		let t6 = vdupq_n_u32(maxv_on(&live, &x1i));
		let t7: R<2> = R([vbslq_u32(live[0], x1i[0], t6), vbslq_u32(live[1], x1i[1], t6)]);
		let mut t8 = Z2;
		let t9 = minv(&t7);
		if t9 == maxv(&t7) {
			t8 = R([vdupq_n_u32(((arg0.wrapping_add((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(t9 as usize * 136) as *const u32).read_unaligned() as u32); 2]);
		} else {
			t8[0] = vsetq_lane_u32::<0>(((arg0.wrapping_add((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(vgetq_lane_u32::<0>(t7[0]) as usize * 136) as *const u32).read_unaligned() as u32, t8[0]);
			t8[0] = vsetq_lane_u32::<1>(((arg0.wrapping_add((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(vgetq_lane_u32::<1>(t7[0]) as usize * 136) as *const u32).read_unaligned() as u32, t8[0]);
			t8[0] = vsetq_lane_u32::<2>(((arg0.wrapping_add((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(vgetq_lane_u32::<2>(t7[0]) as usize * 136) as *const u32).read_unaligned() as u32, t8[0]);
			t8[0] = vsetq_lane_u32::<3>(((arg0.wrapping_add((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(vgetq_lane_u32::<3>(t7[0]) as usize * 136) as *const u32).read_unaligned() as u32, t8[0]);
			t8[1] = vsetq_lane_u32::<0>(((arg0.wrapping_add((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(vgetq_lane_u32::<0>(t7[1]) as usize * 136) as *const u32).read_unaligned() as u32, t8[1]);
			t8[1] = vsetq_lane_u32::<1>(((arg0.wrapping_add((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(vgetq_lane_u32::<1>(t7[1]) as usize * 136) as *const u32).read_unaligned() as u32, t8[1]);
			t8[1] = vsetq_lane_u32::<2>(((arg0.wrapping_add((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(vgetq_lane_u32::<2>(t7[1]) as usize * 136) as *const u32).read_unaligned() as u32, t8[1]);
			t8[1] = vsetq_lane_u32::<3>(((arg0.wrapping_add((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(vgetq_lane_u32::<3>(t7[1]) as usize * 136) as *const u32).read_unaligned() as u32, t8[1]);
		}
		t5 = t8;
	}
	let t10 = b36_ll_p(l, lid0, live, t3, t5);
	let t11: R<2> = R([vaddq_u32(x2[0], t1[0]), vaddq_u32(x2[1], t1[1])]);
	res = b35_ll_p(l, lid0, live, t10, t11);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b28_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = b37_ssss_p(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b28_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> R<4> {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res = Z4;
	res = b37_ssss_p(l, lid0, R([vdupq_n_u32(u32::MAX); 2]), x0, x1, 0u32, x2);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b28_ssl_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0: u64 = x0 as usize as u64;
	let t1 = R([vdupq_n_u32(t0 as u32); 2]);
	let t2 = R([vdupq_n_u32((t0 >> 32) as u32); 2]);
	let t3: R<4> = R([t1[0], t1[1], t2[0], t2[1]]);
	res = b37_lssl_p(l, lid0, live, t3, x1, 0u32, x2);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b28_lal136r0l_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = b37_lal136r0sl_p(l, lid0, live, x0, arg0, x1i, 0u32, x2);
	return res;
}

/// `ukl_max`.
#[inline(always)]
unsafe fn b29_ss_f(l: &Launch, lid0: u32, x0: u32, x1: u32) -> u32 {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x1;
	} else {
		t0 = x0;
	}
	res = t0;
	return res;
}

/// `ukl_max`.
#[inline(always)]
unsafe fn b29_ls_p(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = R([vdupq_n_u32(x1); 2]);
	let t1: R<2> = R([vcltq_u32(x0[0], t0[0]), vcltq_u32(x0[1], t0[1])]);
	let mut t2 = Z2;
	let t3: R<2> = R([vandq_u32(live[0], t1[0]), vandq_u32(live[1], t1[1])]);
	let t4: R<2> = R([vbicq_u32(live[0], t1[0]), vbicq_u32(live[1], t1[1])]);
	{
		let t5 = R([vdupq_n_u32(x1); 2]);
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0]), vbslq_u32(t3[1], t5[1], t2[1])]);
	}
	{
		t2 = R([vbslq_u32(t4[0], x0[0], t2[0]), vbslq_u32(t4[1], x0[1], t2[1])]);
	}
	res = t2;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b30_sssss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = b38_ssss_p(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b30_sssss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u64 {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res: u64 = 0;
	res = b38_ssss_f(l, lid0, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b30_lssls_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: u32, x3: R<2>, x4: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = b38_lsls_p(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b30_lslls_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>, x3: R<2>, x4: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = b38_llls_p(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b30_lal136r0lls_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>, x3: R<2>, x4: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = b38_llls_p(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b31_ssss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = b32_sss_p(l, lid0, live, x0, x1, 40u32);
	let t1 = b39_sss_p(l, lid0, live, x0, x1, 0u32);
	x4 = x3.wrapping_mul(t0).wrapping_add(t1);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t2 = b32_sss_p(l, lid0, live, x0, x1, 4u32);
	x5 = b40_ss_p(l, lid0, live, t2.wrapping_sub(x3.wrapping_shl(10u32 as u32)), 1024u32);
	let t3 = b39_sss_p(l, lid0, live, x0, x1, x2);
	res = x4.wrapping_add(x5.wrapping_mul(t3));
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b31_lssl_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: u32, x3: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = b32_lss_p(l, lid0, live, x0, x1, 40u32);
	let t1 = R([vdupq_n_u32(t0); 2]);
	let t2: R<2> = R([vmulq_u32(x3[0], t1[0]), vmulq_u32(x3[1], t1[1])]);
	let t3 = b39_lss_p(l, lid0, live, x0, x1, 0u32);
	let t4 = R([vdupq_n_u32(t3); 2]);
	x4 = R([vaddq_u32(t2[0], t4[0]), vaddq_u32(t2[1], t4[1])]);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t5 = b32_lss_p(l, lid0, live, x0, x1, 4u32);
	let t6: R<2> = R([vshlq_u32(x3[0], vdupq_n_s32((10u32 & 31) as i32)), vshlq_u32(x3[1], vdupq_n_s32((10u32 & 31) as i32))]);
	let t7 = R([vdupq_n_u32(t5); 2]);
	let t8: R<2> = R([vsubq_u32(t7[0], t6[0]), vsubq_u32(t7[1], t6[1])]);
	x5 = b36_ls_p(l, lid0, live, t8, 1024u32);
	let t9 = b39_lss_p(l, lid0, live, x0, x1, x2);
	let t10 = R([vdupq_n_u32(t9); 2]);
	let t11: R<2> = R([vmulq_u32(x5[0], t10[0]), vmulq_u32(x5[1], t10[1])]);
	res = R([vaddq_u32(x4[0], t11[0]), vaddq_u32(x4[1], t11[1])]);
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b31_lal136r0sl_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: u32, x3: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 40u32);
	let t1: R<2> = R([vmulq_u32(x3[0], t0[0]), vmulq_u32(x3[1], t0[1])]);
	let t2 = b39_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 0u32);
	x4 = R([vaddq_u32(t1[0], t2[0]), vaddq_u32(t1[1], t2[1])]);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 4u32);
	let t4: R<2> = R([vshlq_u32(x3[0], vdupq_n_s32((10u32 & 31) as i32)), vshlq_u32(x3[1], vdupq_n_s32((10u32 & 31) as i32))]);
	let t5: R<2> = R([vsubq_u32(t3[0], t4[0]), vsubq_u32(t3[1], t4[1])]);
	x5 = b36_ls_p(l, lid0, live, t5, 1024u32);
	let t6 = b39_lal136r0s_p(l, lid0, live, x0, arg0, x1i, x2);
	let t7: R<2> = R([vmulq_u32(x5[0], t6[0]), vmulq_u32(x5[1], t6[1])]);
	res = R([vaddq_u32(x4[0], t7[0]), vaddq_u32(x4[1], t7[1])]);
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b32_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = 16u32 != 0u32;
	if t0 {
		t0 = x2 == 12u32;
	}
	let t1: u32;
	if t0 {
		t1 = 16u32;
	} else {
		t1 = (x1.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	}
	res = t1;
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b32_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res: u32 = 0;
	let mut t0: bool = 16u32 != 0u32;
	if t0 {
		t0 = x2 == 12u32;
	}
	let t1: u32;
	if t0 {
		t1 = 16u32;
	} else {
		t1 = (x1.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	}
	res = t1;
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b32_lss_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = 16u32 != 0u32;
	if t0 {
		t0 = x2 == 12u32;
	}
	let t1: u32;
	if t0 {
		t1 = 16u32;
	} else {
		t1 = (x1.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	}
	res = t1;
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b32_lal136r0s_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0: bool = 16u32 != 0u32;
	if t0 {
		t0 = x2 == 12u32;
	}
	let t1: R<2>;
	if t0 {
		t1 = R([vdupq_n_u32(16u32); 2]);
	} else {
		let t2 = vdupq_n_u32(maxv_on(&live, &x1i));
		let t3: R<2> = R([vbslq_u32(live[0], x1i[0], t2), vbslq_u32(live[1], x1i[1], t2)]);
		let mut t4 = Z2;
		let t5 = minv(&t3);
		if t5 == maxv(&t3) {
			t4 = R([vdupq_n_u32(((arg0.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(t5 as usize * 136) as *const u32).read_unaligned() as u32); 2]);
		} else {
			t4[0] = vsetq_lane_u32::<0>(((arg0.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(vgetq_lane_u32::<0>(t3[0]) as usize * 136) as *const u32).read_unaligned() as u32, t4[0]);
			t4[0] = vsetq_lane_u32::<1>(((arg0.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(vgetq_lane_u32::<1>(t3[0]) as usize * 136) as *const u32).read_unaligned() as u32, t4[0]);
			t4[0] = vsetq_lane_u32::<2>(((arg0.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(vgetq_lane_u32::<2>(t3[0]) as usize * 136) as *const u32).read_unaligned() as u32, t4[0]);
			t4[0] = vsetq_lane_u32::<3>(((arg0.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(vgetq_lane_u32::<3>(t3[0]) as usize * 136) as *const u32).read_unaligned() as u32, t4[0]);
			t4[1] = vsetq_lane_u32::<0>(((arg0.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(vgetq_lane_u32::<0>(t3[1]) as usize * 136) as *const u32).read_unaligned() as u32, t4[1]);
			t4[1] = vsetq_lane_u32::<1>(((arg0.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(vgetq_lane_u32::<1>(t3[1]) as usize * 136) as *const u32).read_unaligned() as u32, t4[1]);
			t4[1] = vsetq_lane_u32::<2>(((arg0.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(vgetq_lane_u32::<2>(t3[1]) as usize * 136) as *const u32).read_unaligned() as u32, t4[1]);
			t4[1] = vsetq_lane_u32::<3>(((arg0.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8).add(vgetq_lane_u32::<3>(t3[1]) as usize * 136) as *const u32).read_unaligned() as u32, t4[1]);
		}
		t1 = t4;
	}
	res = t1;
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b33_ssss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u64 {
	let mut x4: u32 = 0;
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
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res: u64 = 0;
	x4 = b32_sss_f(l, lid0, x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = b32_sss_f(l, lid0, x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = x3.wrapping_shr(10u32 as u32);
	let t0 = b30_sssss_f(l, lid0, x0, x1, x5, x6.wrapping_mul(4u32), 4u32);
	x7 = t0 as u32;
	let t1 = b30_sssss_f(l, lid0, x0, x1, x5, x6.wrapping_mul(4u32).wrapping_add(4u32), 4u32);
	x8 = t1 as u32;
	let t2 = b32_sss_f(l, lid0, x0, x1, 4u32);
	x9 = t2.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	x10 = b1_ss_f(l, lid0, 4u32, x9.wrapping_sub(x6.wrapping_mul(4u32)));
	x11 = x3.wrapping_shr(8u32 as u32) & 3u32;
	let t3: u32;
	if ((x11) == (0u32)) {
		t3 = 0u32;
	} else {
		let t4 = b1_ss_f(l, lid0, x7.wrapping_add(2u32.wrapping_mul(x11.wrapping_sub(1u32))), x8);
		let t5 = b30_sssss_f(l, lid0, x0, x1, x4, t4, 2u32);
		t3 = t5 as u32;
	}
	x12 = t3;
	let t6 = b1_ss_f(l, lid0, x7.wrapping_add(2u32.wrapping_mul(x11)), x8);
	let t7 = b30_sssss_f(l, lid0, x0, x1, x4, t6, 2u32);
	x13 = t7 as u32;
	x14 = x7.wrapping_add(2u32.wrapping_mul(x10));
	x15 = x3 & 255u32;
	x16 = 9259542123273814144u64;
	x17 = (x15 as u64).wrapping_mul(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(x19 < x13) { break; }
		let t8 = b1_ss_f(l, lid0, x14.wrapping_add(x19), x8);
		x20 = b30_sssss_f(l, lid0, x0, x1, x4, t8, 8u32);
		x21 = (x20 | x16).wrapping_sub(x17 & (!x16));
		x22 = x16 & (((!x20) & x17) | ((!(x20 ^ x17)) & (!x21)));
		x23 = x13.wrapping_sub(x19);
		let t9: u64;
		if ((x23) >= (8u32)) {
			t9 = x22;
		} else {
			t9 = x22 & 1u64.wrapping_shl((8u32.wrapping_mul(x23) as u64) as u32).wrapping_sub(1u64);
		}
		let t10 = b41_s_f(l, lid0, t9);
		x18 = x18.wrapping_add(t10);
		x19 = x19.wrapping_add(8u32);
	}
	x12 = x18;
	let t11 = b32_sss_f(l, lid0, x0, x1, 16u32);
	x24 = t11.wrapping_shr((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t12 = b1_ss_f(l, lid0, x7.wrapping_add(2u32.wrapping_mul(x10.wrapping_sub(1u32))), x8);
	let t13 = b30_sssss_f(l, lid0, x0, x1, x4, t12, 2u32);
	x25 = t13 as u32;
	x26 = b1_ss_f(l, lid0, x14.wrapping_add(x25).wrapping_add(x12.wrapping_mul(x24)), x8);
	let t14 = b30_sssss_f(l, lid0, x0, x1, x4, x26, 8u32);
	let t15 = b42_s_f(l, lid0, x24);
	res = t14 & t15;
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b33_lssl_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: u32, x3: R<2>) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let mut x16: u64 = 0;
	let mut x24: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x25, mut x26] = [Z2; 14];
	let [mut x17, mut x20, mut x21, mut x22] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	x4 = b32_lss_p(l, lid0, live, x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = b32_lss_p(l, lid0, live, x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))), vshlq_u32(x3[1], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t0 = R([vdupq_n_u32(4u32); 2]);
	let t1: R<2> = R([vmulq_u32(x6[0], t0[0]), vmulq_u32(x6[1], t0[1])]);
	let t2 = b30_lssls_p(l, lid0, live, x0, x1, x5, t1, 4u32);
	x7 = R([t2[0], t2[1]]);
	let t3: R<2> = R([vmulq_u32(x6[0], t0[0]), vmulq_u32(x6[1], t0[1])]);
	let t4: R<2> = R([vaddq_u32(t3[0], t0[0]), vaddq_u32(t3[1], t0[1])]);
	let t5 = b30_lssls_p(l, lid0, live, x0, x1, x5, t4, 4u32);
	x8 = R([t5[0], t5[1]]);
	let t6 = b32_lss_p(l, lid0, live, x0, x1, 4u32);
	x9 = t6.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	let t7: R<2> = R([vmulq_u32(x6[0], t0[0]), vmulq_u32(x6[1], t0[1])]);
	let t8 = R([vdupq_n_u32(x9); 2]);
	let t9: R<2> = R([vsubq_u32(t8[0], t7[0]), vsubq_u32(t8[1], t7[1])]);
	x10 = b1_sl_p(l, lid0, live, 4u32, t9);
	let t10: R<2> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32))), vshlq_u32(x3[1], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t11 = R([vdupq_n_u32(3u32); 2]);
	x11 = R([vandq_u32(t10[0], t11[0]), vandq_u32(t10[1], t11[1])]);
	let t12 = Z2;
	let t13: R<2> = R([vceqq_u32(x11[0], t12[0]), vceqq_u32(x11[1], t12[1])]);
	let mut t14 = Z2;
	let t15: R<2> = R([vandq_u32(live[0], t13[0]), vandq_u32(live[1], t13[1])]);
	let t16: R<2> = R([vbicq_u32(live[0], t13[0]), vbicq_u32(live[1], t13[1])]);
	{
		t14 = R([vbslq_u32(t15[0], t12[0], t14[0]), vbslq_u32(t15[1], t12[1], t14[1])]);
	}
	if any(&t16) {
		let t17 = R([vdupq_n_u32(1u32); 2]);
		let t18: R<2> = R([vsubq_u32(x11[0], t17[0]), vsubq_u32(x11[1], t17[1])]);
		let t19 = R([vdupq_n_u32(2u32); 2]);
		let t20: R<2> = R([vmulq_u32(t19[0], t18[0]), vmulq_u32(t19[1], t18[1])]);
		let t21: R<2> = R([vaddq_u32(x7[0], t20[0]), vaddq_u32(x7[1], t20[1])]);
		let t22 = b36_ll_p(l, lid0, t16, t21, x8);
		let t23 = b30_lssls_p(l, lid0, t16, x0, x1, x4, t22, 2u32);
		let t24: R<2> = R([t23[0], t23[1]]);
		t14 = R([vbslq_u32(t16[0], t24[0], t14[0]), vbslq_u32(t16[1], t24[1], t14[1])]);
	}
	x12 = t14;
	let t25 = R([vdupq_n_u32(2u32); 2]);
	let t26: R<2> = R([vmulq_u32(t25[0], x11[0]), vmulq_u32(t25[1], x11[1])]);
	let t27: R<2> = R([vaddq_u32(x7[0], t26[0]), vaddq_u32(x7[1], t26[1])]);
	let t28 = b36_ll_p(l, lid0, live, t27, x8);
	let t29 = b30_lssls_p(l, lid0, live, x0, x1, x4, t28, 2u32);
	x13 = R([t29[0], t29[1]]);
	let t30: R<2> = R([vmulq_u32(t25[0], x10[0]), vmulq_u32(t25[1], x10[1])]);
	x14 = R([vaddq_u32(x7[0], t30[0]), vaddq_u32(x7[1], t30[1])]);
	let t31 = R([vdupq_n_u32(255u32); 2]);
	x15 = R([vandq_u32(x3[0], t31[0]), vandq_u32(x3[1], t31[1])]);
	x16 = 9259542123273814144u64;
	let t32 = R([vdupq_n_u32(16843009u32); 2]);
	let t33: R<2> = R([vmulhiq_u32(x15[0], t32[0]), vmulhiq_u32(x15[1], t32[1])]);
	x17 = R([vmulq_u32(x15[0], t32[0]), vmulq_u32(x15[1], t32[1]), vmlaq_u32(t33[0], x15[0], t32[0]), vmlaq_u32(t33[1], x15[1], t32[1])]);
	x18 = x12;
	x19 = x12;
	let mut t34 = live;
	loop {
		// Lanes part: each its own rounds.
		let t35: R<2> = R([vcltq_u32(x19[0], x13[0]), vcltq_u32(x19[1], x13[1])]);
		t34 = R([vandq_u32(t34[0], t35[0]), vandq_u32(t34[1], t35[1])]);
		if !any(&t34) { break; }
		let t36: R<2> = R([vaddq_u32(x14[0], x19[0]), vaddq_u32(x14[1], x19[1])]);
		let t37 = b36_ll_p(l, lid0, t34, t36, x8);
		x20 = b30_lssls_p(l, lid0, t34, x0, x1, x4, t37, 8u32);
		let t38: u64 = x16;
		let t39 = R([vdupq_n_u32(t38 as u32); 2]);
		let t40 = R([vdupq_n_u32((t38 >> 32) as u32); 2]);
		let t41: R<4> = R([vorrq_u32(x20[0], t39[0]), vorrq_u32(x20[1], t39[1]), vorrq_u32(x20[2], t40[0]), vorrq_u32(x20[3], t40[1])]);
		let t42: u64 = !x16;
		let t43 = R([vdupq_n_u32(t42 as u32); 2]);
		let t44 = R([vdupq_n_u32((t42 >> 32) as u32); 2]);
		let t45: R<4> = R([vandq_u32(x17[0], t43[0]), vandq_u32(x17[1], t43[1]), vandq_u32(x17[2], t44[0]), vandq_u32(x17[3], t44[1])]);
		let t46: R<2> = R([vcltq_u32(t41[0], t45[0]), vcltq_u32(t41[1], t45[1])]);
		x21 = R([vsubq_u32(t41[0], t45[0]), vsubq_u32(t41[1], t45[1]), vsbcq_u32(t41[2], t45[2], t46[0]), vsbcq_u32(t41[3], t45[3], t46[1])]);
		let t47: R<4> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t48: R<4> = R([vandq_u32(t47[0], x17[0]), vandq_u32(t47[1], x17[1]), vandq_u32(t47[2], x17[2]), vandq_u32(t47[3], x17[3])]);
		let t49: R<4> = R([veorq_u32(x20[0], x17[0]), veorq_u32(x20[1], x17[1]), veorq_u32(x20[2], x17[2]), veorq_u32(x20[3], x17[3])]);
		let t50: R<4> = R(core::array::from_fn(|r| vmvnq_u32(t49[r])));
		let t51: R<4> = R(core::array::from_fn(|r| vmvnq_u32(x21[r])));
		let t52: R<4> = R([vandq_u32(t50[0], t51[0]), vandq_u32(t50[1], t51[1]), vandq_u32(t50[2], t51[2]), vandq_u32(t50[3], t51[3])]);
		let t53: R<4> = R([vorrq_u32(t48[0], t52[0]), vorrq_u32(t48[1], t52[1]), vorrq_u32(t48[2], t52[2]), vorrq_u32(t48[3], t52[3])]);
		let t54: u64 = x16;
		let t55 = R([vdupq_n_u32(t54 as u32); 2]);
		let t56 = R([vdupq_n_u32((t54 >> 32) as u32); 2]);
		x22 = R([vandq_u32(t55[0], t53[0]), vandq_u32(t55[1], t53[1]), vandq_u32(t56[0], t53[2]), vandq_u32(t56[1], t53[3])]);
		x23 = R([vsubq_u32(x13[0], x19[0]), vsubq_u32(x13[1], x19[1])]);
		let t57 = R([vdupq_n_u32(8u32); 2]);
		let t58: R<2> = R([vcgeq_u32(x23[0], t57[0]), vcgeq_u32(x23[1], t57[1])]);
		let mut t59 = Z4;
		let t60: R<2> = R([vandq_u32(t34[0], t58[0]), vandq_u32(t34[1], t58[1])]);
		let t61: R<2> = R([vbicq_u32(t34[0], t58[0]), vbicq_u32(t34[1], t58[1])]);
		{
			t59 = R([vbslq_u32(t60[0], x22[0], t59[0]), vbslq_u32(t60[1], x22[1], t59[1]), vbslq_u32(t60[0], x22[2], t59[2]), vbslq_u32(t60[1], x22[3], t59[3])]);
		}
		{
			let t62: R<2> = R([vmulq_u32(t57[0], x23[0]), vmulq_u32(t57[1], x23[1])]);
			let t63 = R([vdupq_n_u32(1u32); 2]);
			let t64: R<2> = R([t62[0], t62[1]]);
			let t65: R<2> = R([vandq_u32(t64[0], vdupq_n_u32(63)), vandq_u32(t64[1], vdupq_n_u32(63))]);
			let t66: R<4> = R([vshlq_u32(t63[0], vreinterpretq_s32_u32(t65[0])), vshlq_u32(t63[1], vreinterpretq_s32_u32(t65[1])), vshlq_u32(t63[0], vsubq_s32(vreinterpretq_s32_u32(t65[0]), vdupq_n_s32(32))), vshlq_u32(t63[1], vsubq_s32(vreinterpretq_s32_u32(t65[1]), vdupq_n_s32(32)))]);
			let t67: R<2> = R([vcltq_u32(t66[0], t63[0]), vcltq_u32(t66[1], t63[1])]);
			let t68: R<4> = R([vsubq_u32(t66[0], t63[0]), vsubq_u32(t66[1], t63[1]), vsbcq_u32(t66[2], vdupq_n_u32(0), t67[0]), vsbcq_u32(t66[3], vdupq_n_u32(0), t67[1])]);
			let t69: R<4> = R([vandq_u32(x22[0], t68[0]), vandq_u32(x22[1], t68[1]), vandq_u32(x22[2], t68[2]), vandq_u32(x22[3], t68[3])]);
			t59 = R([vbslq_u32(t61[0], t69[0], t59[0]), vbslq_u32(t61[1], t69[1], t59[1]), vbslq_u32(t61[0], t69[2], t59[2]), vbslq_u32(t61[1], t69[3], t59[3])]);
		}
		let t70 = b41_l_p(l, lid0, t34, t59);
		let t71: R<2> = R([vaddq_u32(x18[0], t70[0]), vaddq_u32(x18[1], t70[1])]);
		x18 = R([vbslq_u32(t34[0], t71[0], x18[0]), vbslq_u32(t34[1], t71[1], x18[1])]);
		let t72: R<2> = R([vandq_u32(t34[0], live[0]), vandq_u32(t34[1], live[1])]);
		x19 = R([vaddq_u32(x19[0], t57[0]), vaddq_u32(x19[1], t57[1])]);
	}
	x12 = x18;
	let t73 = b32_lss_p(l, lid0, live, x0, x1, 16u32);
	x24 = t73.wrapping_shr((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t74 = R([vdupq_n_u32(1u32); 2]);
	let t75: R<2> = R([vsubq_u32(x10[0], t74[0]), vsubq_u32(x10[1], t74[1])]);
	let t76: R<2> = R([vmulq_u32(t25[0], t75[0]), vmulq_u32(t25[1], t75[1])]);
	let t77: R<2> = R([vaddq_u32(x7[0], t76[0]), vaddq_u32(x7[1], t76[1])]);
	let t78 = b36_ll_p(l, lid0, live, t77, x8);
	let t79 = b30_lssls_p(l, lid0, live, x0, x1, x4, t78, 2u32);
	x25 = R([t79[0], t79[1]]);
	let t80: R<2> = R([vaddq_u32(x14[0], x25[0]), vaddq_u32(x14[1], x25[1])]);
	let t81 = R([vdupq_n_u32(x24); 2]);
	let t82: R<2> = R([vmulq_u32(x12[0], t81[0]), vmulq_u32(x12[1], t81[1])]);
	let t83: R<2> = R([vaddq_u32(t80[0], t82[0]), vaddq_u32(t80[1], t82[1])]);
	x26 = b36_ll_p(l, lid0, live, t83, x8);
	let t84 = b30_lssls_p(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t85 = b42_s_p(l, lid0, live, x24);
	let t86: u64 = t85;
	let t87 = R([vdupq_n_u32(t86 as u32); 2]);
	let t88 = R([vdupq_n_u32((t86 >> 32) as u32); 2]);
	res = R([vandq_u32(t84[0], t87[0]), vandq_u32(t84[1], t87[1]), vandq_u32(t84[2], t88[0]), vandq_u32(t84[3], t88[1])]);
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b33_lal136r0sl_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: u32, x3: R<2>) -> R<4> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z2; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	x4 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))), vshlq_u32(x3[1], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t0 = R([vdupq_n_u32(4u32); 2]);
	let t1: R<2> = R([vmulq_u32(x6[0], t0[0]), vmulq_u32(x6[1], t0[1])]);
	let t2 = b30_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x5, t1, 4u32);
	x7 = R([t2[0], t2[1]]);
	let t3: R<2> = R([vmulq_u32(x6[0], t0[0]), vmulq_u32(x6[1], t0[1])]);
	let t4: R<2> = R([vaddq_u32(t3[0], t0[0]), vaddq_u32(t3[1], t0[1])]);
	let t5 = b30_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x5, t4, 4u32);
	x8 = R([t5[0], t5[1]]);
	let t6 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 4u32);
	let t7 = R([vdupq_n_u32(255u32); 2]);
	let t8: R<2> = R([vaddq_u32(t6[0], t7[0]), vaddq_u32(t6[1], t7[1])]);
	x9 = R([vshlq_u32(t8[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32))), vshlq_u32(t8[1], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t9: R<2> = R([vmulq_u32(x6[0], t0[0]), vmulq_u32(x6[1], t0[1])]);
	let t10: R<2> = R([vsubq_u32(x9[0], t9[0]), vsubq_u32(x9[1], t9[1])]);
	x10 = b1_sl_p(l, lid0, live, 4u32, t10);
	let t11: R<2> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32))), vshlq_u32(x3[1], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t12 = R([vdupq_n_u32(3u32); 2]);
	x11 = R([vandq_u32(t11[0], t12[0]), vandq_u32(t11[1], t12[1])]);
	let t13 = Z2;
	let t14: R<2> = R([vceqq_u32(x11[0], t13[0]), vceqq_u32(x11[1], t13[1])]);
	let mut t15 = Z2;
	let t16: R<2> = R([vandq_u32(live[0], t14[0]), vandq_u32(live[1], t14[1])]);
	let t17: R<2> = R([vbicq_u32(live[0], t14[0]), vbicq_u32(live[1], t14[1])]);
	{
		t15 = R([vbslq_u32(t16[0], t13[0], t15[0]), vbslq_u32(t16[1], t13[1], t15[1])]);
	}
	if any(&t17) {
		let t18 = R([vdupq_n_u32(1u32); 2]);
		let t19: R<2> = R([vsubq_u32(x11[0], t18[0]), vsubq_u32(x11[1], t18[1])]);
		let t20 = R([vdupq_n_u32(2u32); 2]);
		let t21: R<2> = R([vmulq_u32(t20[0], t19[0]), vmulq_u32(t20[1], t19[1])]);
		let t22: R<2> = R([vaddq_u32(x7[0], t21[0]), vaddq_u32(x7[1], t21[1])]);
		let t23 = b36_ll_p(l, lid0, t17, t22, x8);
		let t24 = b30_lal136r0lls_p(l, lid0, t17, x0, arg0, x1i, x4, t23, 2u32);
		let t25: R<2> = R([t24[0], t24[1]]);
		t15 = R([vbslq_u32(t17[0], t25[0], t15[0]), vbslq_u32(t17[1], t25[1], t15[1])]);
	}
	x12 = t15;
	let t26 = R([vdupq_n_u32(2u32); 2]);
	let t27: R<2> = R([vmulq_u32(t26[0], x11[0]), vmulq_u32(t26[1], x11[1])]);
	let t28: R<2> = R([vaddq_u32(x7[0], t27[0]), vaddq_u32(x7[1], t27[1])]);
	let t29 = b36_ll_p(l, lid0, live, t28, x8);
	let t30 = b30_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x4, t29, 2u32);
	x13 = R([t30[0], t30[1]]);
	let t31: R<2> = R([vmulq_u32(t26[0], x10[0]), vmulq_u32(t26[1], x10[1])]);
	x14 = R([vaddq_u32(x7[0], t31[0]), vaddq_u32(x7[1], t31[1])]);
	x15 = R([vandq_u32(x3[0], t7[0]), vandq_u32(x3[1], t7[1])]);
	x16 = 9259542123273814144u64;
	let t32 = R([vdupq_n_u32(16843009u32); 2]);
	let t33: R<2> = R([vmulhiq_u32(x15[0], t32[0]), vmulhiq_u32(x15[1], t32[1])]);
	x17 = R([vmulq_u32(x15[0], t32[0]), vmulq_u32(x15[1], t32[1]), vmlaq_u32(t33[0], x15[0], t32[0]), vmlaq_u32(t33[1], x15[1], t32[1])]);
	x18 = x12;
	x19 = x12;
	let mut t34 = live;
	loop {
		// Lanes part: each its own rounds.
		let t35: R<2> = R([vcltq_u32(x19[0], x13[0]), vcltq_u32(x19[1], x13[1])]);
		t34 = R([vandq_u32(t34[0], t35[0]), vandq_u32(t34[1], t35[1])]);
		if !any(&t34) { break; }
		let t36: R<2> = R([vaddq_u32(x14[0], x19[0]), vaddq_u32(x14[1], x19[1])]);
		let t37 = b36_ll_p(l, lid0, t34, t36, x8);
		x20 = b30_lal136r0lls_p(l, lid0, t34, x0, arg0, x1i, x4, t37, 8u32);
		let t38: u64 = x16;
		let t39 = R([vdupq_n_u32(t38 as u32); 2]);
		let t40 = R([vdupq_n_u32((t38 >> 32) as u32); 2]);
		let t41: R<4> = R([vorrq_u32(x20[0], t39[0]), vorrq_u32(x20[1], t39[1]), vorrq_u32(x20[2], t40[0]), vorrq_u32(x20[3], t40[1])]);
		let t42: u64 = !x16;
		let t43 = R([vdupq_n_u32(t42 as u32); 2]);
		let t44 = R([vdupq_n_u32((t42 >> 32) as u32); 2]);
		let t45: R<4> = R([vandq_u32(x17[0], t43[0]), vandq_u32(x17[1], t43[1]), vandq_u32(x17[2], t44[0]), vandq_u32(x17[3], t44[1])]);
		let t46: R<2> = R([vcltq_u32(t41[0], t45[0]), vcltq_u32(t41[1], t45[1])]);
		x21 = R([vsubq_u32(t41[0], t45[0]), vsubq_u32(t41[1], t45[1]), vsbcq_u32(t41[2], t45[2], t46[0]), vsbcq_u32(t41[3], t45[3], t46[1])]);
		let t47: R<4> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t48: R<4> = R([vandq_u32(t47[0], x17[0]), vandq_u32(t47[1], x17[1]), vandq_u32(t47[2], x17[2]), vandq_u32(t47[3], x17[3])]);
		let t49: R<4> = R([veorq_u32(x20[0], x17[0]), veorq_u32(x20[1], x17[1]), veorq_u32(x20[2], x17[2]), veorq_u32(x20[3], x17[3])]);
		let t50: R<4> = R(core::array::from_fn(|r| vmvnq_u32(t49[r])));
		let t51: R<4> = R(core::array::from_fn(|r| vmvnq_u32(x21[r])));
		let t52: R<4> = R([vandq_u32(t50[0], t51[0]), vandq_u32(t50[1], t51[1]), vandq_u32(t50[2], t51[2]), vandq_u32(t50[3], t51[3])]);
		let t53: R<4> = R([vorrq_u32(t48[0], t52[0]), vorrq_u32(t48[1], t52[1]), vorrq_u32(t48[2], t52[2]), vorrq_u32(t48[3], t52[3])]);
		let t54: u64 = x16;
		let t55 = R([vdupq_n_u32(t54 as u32); 2]);
		let t56 = R([vdupq_n_u32((t54 >> 32) as u32); 2]);
		x22 = R([vandq_u32(t55[0], t53[0]), vandq_u32(t55[1], t53[1]), vandq_u32(t56[0], t53[2]), vandq_u32(t56[1], t53[3])]);
		x23 = R([vsubq_u32(x13[0], x19[0]), vsubq_u32(x13[1], x19[1])]);
		let t57 = R([vdupq_n_u32(8u32); 2]);
		let t58: R<2> = R([vcgeq_u32(x23[0], t57[0]), vcgeq_u32(x23[1], t57[1])]);
		let mut t59 = Z4;
		let t60: R<2> = R([vandq_u32(t34[0], t58[0]), vandq_u32(t34[1], t58[1])]);
		let t61: R<2> = R([vbicq_u32(t34[0], t58[0]), vbicq_u32(t34[1], t58[1])]);
		{
			t59 = R([vbslq_u32(t60[0], x22[0], t59[0]), vbslq_u32(t60[1], x22[1], t59[1]), vbslq_u32(t60[0], x22[2], t59[2]), vbslq_u32(t60[1], x22[3], t59[3])]);
		}
		{
			let t62: R<2> = R([vmulq_u32(t57[0], x23[0]), vmulq_u32(t57[1], x23[1])]);
			let t63 = R([vdupq_n_u32(1u32); 2]);
			let t64: R<2> = R([t62[0], t62[1]]);
			let t65: R<2> = R([vandq_u32(t64[0], vdupq_n_u32(63)), vandq_u32(t64[1], vdupq_n_u32(63))]);
			let t66: R<4> = R([vshlq_u32(t63[0], vreinterpretq_s32_u32(t65[0])), vshlq_u32(t63[1], vreinterpretq_s32_u32(t65[1])), vshlq_u32(t63[0], vsubq_s32(vreinterpretq_s32_u32(t65[0]), vdupq_n_s32(32))), vshlq_u32(t63[1], vsubq_s32(vreinterpretq_s32_u32(t65[1]), vdupq_n_s32(32)))]);
			let t67: R<2> = R([vcltq_u32(t66[0], t63[0]), vcltq_u32(t66[1], t63[1])]);
			let t68: R<4> = R([vsubq_u32(t66[0], t63[0]), vsubq_u32(t66[1], t63[1]), vsbcq_u32(t66[2], vdupq_n_u32(0), t67[0]), vsbcq_u32(t66[3], vdupq_n_u32(0), t67[1])]);
			let t69: R<4> = R([vandq_u32(x22[0], t68[0]), vandq_u32(x22[1], t68[1]), vandq_u32(x22[2], t68[2]), vandq_u32(x22[3], t68[3])]);
			t59 = R([vbslq_u32(t61[0], t69[0], t59[0]), vbslq_u32(t61[1], t69[1], t59[1]), vbslq_u32(t61[0], t69[2], t59[2]), vbslq_u32(t61[1], t69[3], t59[3])]);
		}
		let t70 = b41_l_p(l, lid0, t34, t59);
		let t71: R<2> = R([vaddq_u32(x18[0], t70[0]), vaddq_u32(x18[1], t70[1])]);
		x18 = R([vbslq_u32(t34[0], t71[0], x18[0]), vbslq_u32(t34[1], t71[1], x18[1])]);
		let t72: R<2> = R([vandq_u32(t34[0], live[0]), vandq_u32(t34[1], live[1])]);
		x19 = R([vaddq_u32(x19[0], t57[0]), vaddq_u32(x19[1], t57[1])]);
	}
	x12 = x18;
	let t73 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 16u32);
	let t74: R<2> = R([vshlq_u32(t73[0], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32))), vshlq_u32(t73[1], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))]);
	let t75 = R([vdupq_n_u32(15u32); 2]);
	x24 = R([vandq_u32(t74[0], t75[0]), vandq_u32(t74[1], t75[1])]);
	let t76 = R([vdupq_n_u32(1u32); 2]);
	let t77: R<2> = R([vsubq_u32(x10[0], t76[0]), vsubq_u32(x10[1], t76[1])]);
	let t78: R<2> = R([vmulq_u32(t26[0], t77[0]), vmulq_u32(t26[1], t77[1])]);
	let t79: R<2> = R([vaddq_u32(x7[0], t78[0]), vaddq_u32(x7[1], t78[1])]);
	let t80 = b36_ll_p(l, lid0, live, t79, x8);
	let t81 = b30_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x4, t80, 2u32);
	x25 = R([t81[0], t81[1]]);
	let t82: R<2> = R([vaddq_u32(x14[0], x25[0]), vaddq_u32(x14[1], x25[1])]);
	let t83: R<2> = R([vmulq_u32(x12[0], x24[0]), vmulq_u32(x12[1], x24[1])]);
	let t84: R<2> = R([vaddq_u32(t82[0], t83[0]), vaddq_u32(t82[1], t83[1])]);
	x26 = b36_ll_p(l, lid0, live, t84, x8);
	let t85 = b30_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x4, x26, 8u32);
	let t86 = b42_l_p(l, lid0, live, x24);
	res = R([vandq_u32(t85[0], t86[0]), vandq_u32(t85[1], t86[1]), vandq_u32(t85[2], t86[2]), vandq_u32(t85[3], t86[3])]);
	return res;
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b34_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<4> {
	let mut x3: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	if ((x2) == (0u32)) {
		let t0 = R([vdupq_n_u32(4294967295u32); 2]);
		res = R([t0[0], t0[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
		return res;
	}
	x3 = x2.wrapping_sub(1u32);
	x4 = b28_sss_p(l, lid0, live, x0, x1, x3);
	let t1 = R([vdupq_n_u32(1u32); 2]);
	let t2: R<2> = R([vandq_u32(x4[0], t1[0]), vandq_u32(x4[1], t1[1])]);
	let t3 = Z2;
	let t4: R<2> = R([vceqq_u32(t2[0], t3[0]), vceqq_u32(t2[1], t3[1])]);
	let t5: R<2> = R([vandq_u32(live[0], t4[0]), vandq_u32(live[1], t4[1])]);
	{
		let t6: u64 = x3 as u64;
		let t7 = R([vdupq_n_u32(t6 as u32); 2]);
		let t8 = R([vdupq_n_u32((t6 >> 32) as u32); 2]);
		let t9: R<4> = R([t7[0], t7[1], t8[0], t8[1]]);
		res = R([vbslq_u32(t5[0], t9[0], res[0]), vbslq_u32(t5[1], t9[1], res[1]), vbslq_u32(t5[0], t9[2], res[2]), vbslq_u32(t5[1], t9[3], res[3])]);
		live = R([vbicq_u32(live[0], t5[0]), vbicq_u32(live[1], t5[1])]);
	}
	if any(&live) {
		let t10: R<4> = R([vorrq_u32(vshrq_n_u32::<2>(x4[0]), vshlq_n_u32::<30>(x4[2])), vorrq_u32(vshrq_n_u32::<2>(x4[1]), vshlq_n_u32::<30>(x4[3])), vshrq_n_u32::<2>(x4[2]), vshrq_n_u32::<2>(x4[3])]);
		x5 = R([t10[0], t10[1]]);
		let t11: R<2> = R([vsubq_u32(x5[0], t1[0]), vsubq_u32(x5[1], t1[1])]);
		let t12 = R([vdupq_n_u32(x2); 2]);
		let t13: R<2> = R([vcgeq_u32(t11[0], t12[0]), vcgeq_u32(t11[1], t12[1])]);
		let t14: R<2> = R([vandq_u32(live[0], t13[0]), vandq_u32(live[1], t13[1])]);
		{
			let t15 = R([vdupq_n_u32(4294967295u32); 2]);
			let t16: R<4> = R([t15[0], t15[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
			res = R([vbslq_u32(t14[0], t16[0], res[0]), vbslq_u32(t14[1], t16[1], res[1]), vbslq_u32(t14[0], t16[2], res[2]), vbslq_u32(t14[1], t16[3], res[3])]);
			live = R([vbicq_u32(live[0], t14[0]), vbicq_u32(live[1], t14[1])]);
		}
		if any(&live) {
			let t17 = R([vdupq_n_u32(x2); 2]);
			x6 = R([vsubq_u32(t17[0], x5[0]), vsubq_u32(t17[1], x5[1])]);
			let t18 = R([vdupq_n_u32(2u32); 2]);
			let t19: R<2> = R([vandq_u32(x4[0], t18[0]), vandq_u32(x4[1], t18[1])]);
			let t20: R<2> = R([vceqq_u32(t19[0], t3[0]), vceqq_u32(t19[1], t3[1])]);
			let t21: R<2> = R([vmvnq_u32(t20[0]), vmvnq_u32(t20[1])]);
			let t22: R<2> = R([vandq_u32(live[0], t21[0]), vandq_u32(live[1], t21[1])]);
			{
				let t23: R<4> = R([x6[0], x6[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
				res = R([vbslq_u32(t22[0], t23[0], res[0]), vbslq_u32(t22[1], t23[1], res[1]), vbslq_u32(t22[0], t23[2], res[2]), vbslq_u32(t22[1], t23[3], res[3])]);
				live = R([vbicq_u32(live[0], t22[0]), vbicq_u32(live[1], t22[1])]);
			}
			if any(&live) {
				let t24: R<2> = R([vceqq_u32(x6[0], t3[0]), vceqq_u32(x6[1], t3[1])]);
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
					let t31: R<4> = R([vorrq_u32(t29[0], x6[0]), vorrq_u32(t29[1], x6[1]), t30[0], t30[1]]);
					res = R([vbslq_u32(live[0], t31[0], res[0]), vbslq_u32(live[1], t31[1], res[1]), vbslq_u32(live[0], t31[2], res[2]), vbslq_u32(live[1], t31[3], res[3])]);
					live = R([vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])]);
				}
			}
		}
	}
	res
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b34_ssl_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<4> {
	let [mut x3, mut x5, mut x6] = [Z2; 3];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0 = Z2;
	let t1: R<2> = R([vceqq_u32(x2[0], t0[0]), vceqq_u32(x2[1], t0[1])]);
	let t2: R<2> = R([vandq_u32(live[0], t1[0]), vandq_u32(live[1], t1[1])]);
	{
		let t3 = R([vdupq_n_u32(4294967295u32); 2]);
		let t4: R<4> = R([t3[0], t3[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
		res = R([vbslq_u32(t2[0], t4[0], res[0]), vbslq_u32(t2[1], t4[1], res[1]), vbslq_u32(t2[0], t4[2], res[2]), vbslq_u32(t2[1], t4[3], res[3])]);
		live = R([vbicq_u32(live[0], t2[0]), vbicq_u32(live[1], t2[1])]);
	}
	if any(&live) {
		let t5 = R([vdupq_n_u32(1u32); 2]);
		x3 = R([vsubq_u32(x2[0], t5[0]), vsubq_u32(x2[1], t5[1])]);
		x4 = b28_ssl_p(l, lid0, live, x0, x1, x3);
		let t6: R<2> = R([vandq_u32(x4[0], t5[0]), vandq_u32(x4[1], t5[1])]);
		let t7: R<2> = R([vceqq_u32(t6[0], t0[0]), vceqq_u32(t6[1], t0[1])]);
		let t8: R<2> = R([vandq_u32(live[0], t7[0]), vandq_u32(live[1], t7[1])]);
		{
			let t9: R<4> = R([x3[0], x3[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
			res = R([vbslq_u32(t8[0], t9[0], res[0]), vbslq_u32(t8[1], t9[1], res[1]), vbslq_u32(t8[0], t9[2], res[2]), vbslq_u32(t8[1], t9[3], res[3])]);
			live = R([vbicq_u32(live[0], t8[0]), vbicq_u32(live[1], t8[1])]);
		}
		if any(&live) {
			let t10: R<4> = R([vorrq_u32(vshrq_n_u32::<2>(x4[0]), vshlq_n_u32::<30>(x4[2])), vorrq_u32(vshrq_n_u32::<2>(x4[1]), vshlq_n_u32::<30>(x4[3])), vshrq_n_u32::<2>(x4[2]), vshrq_n_u32::<2>(x4[3])]);
			x5 = R([t10[0], t10[1]]);
			let t11: R<2> = R([vsubq_u32(x5[0], t5[0]), vsubq_u32(x5[1], t5[1])]);
			let t12: R<2> = R([vcgeq_u32(t11[0], x2[0]), vcgeq_u32(t11[1], x2[1])]);
			let t13: R<2> = R([vandq_u32(live[0], t12[0]), vandq_u32(live[1], t12[1])]);
			{
				let t14 = R([vdupq_n_u32(4294967295u32); 2]);
				let t15: R<4> = R([t14[0], t14[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
				res = R([vbslq_u32(t13[0], t15[0], res[0]), vbslq_u32(t13[1], t15[1], res[1]), vbslq_u32(t13[0], t15[2], res[2]), vbslq_u32(t13[1], t15[3], res[3])]);
				live = R([vbicq_u32(live[0], t13[0]), vbicq_u32(live[1], t13[1])]);
			}
			if any(&live) {
				x6 = R([vsubq_u32(x2[0], x5[0]), vsubq_u32(x2[1], x5[1])]);
				let t16 = R([vdupq_n_u32(2u32); 2]);
				let t17: R<2> = R([vandq_u32(x4[0], t16[0]), vandq_u32(x4[1], t16[1])]);
				let t18: R<2> = R([vceqq_u32(t17[0], t0[0]), vceqq_u32(t17[1], t0[1])]);
				let t19: R<2> = R([vmvnq_u32(t18[0]), vmvnq_u32(t18[1])]);
				let t20: R<2> = R([vandq_u32(live[0], t19[0]), vandq_u32(live[1], t19[1])]);
				{
					let t21: R<4> = R([x6[0], x6[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
					res = R([vbslq_u32(t20[0], t21[0], res[0]), vbslq_u32(t20[1], t21[1], res[1]), vbslq_u32(t20[0], t21[2], res[2]), vbslq_u32(t20[1], t21[3], res[3])]);
					live = R([vbicq_u32(live[0], t20[0]), vbicq_u32(live[1], t20[1])]);
				}
				if any(&live) {
					let t22: R<2> = R([vceqq_u32(x6[0], t0[0]), vceqq_u32(x6[1], t0[1])]);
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
						let t29: R<4> = R([vorrq_u32(t27[0], x6[0]), vorrq_u32(t27[1], x6[1]), t28[0], t28[1]]);
						res = R([vbslq_u32(live[0], t29[0], res[0]), vbslq_u32(live[1], t29[1], res[1]), vbslq_u32(live[0], t29[2], res[2]), vbslq_u32(live[1], t29[3], res[3])]);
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
unsafe fn b34_lal136r0l_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: R<2>) -> R<4> {
	let [mut x3, mut x5, mut x6] = [Z2; 3];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0 = Z2;
	let t1: R<2> = R([vceqq_u32(x2[0], t0[0]), vceqq_u32(x2[1], t0[1])]);
	let t2: R<2> = R([vandq_u32(live[0], t1[0]), vandq_u32(live[1], t1[1])]);
	{
		let t3 = R([vdupq_n_u32(4294967295u32); 2]);
		let t4: R<4> = R([t3[0], t3[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
		res = R([vbslq_u32(t2[0], t4[0], res[0]), vbslq_u32(t2[1], t4[1], res[1]), vbslq_u32(t2[0], t4[2], res[2]), vbslq_u32(t2[1], t4[3], res[3])]);
		live = R([vbicq_u32(live[0], t2[0]), vbicq_u32(live[1], t2[1])]);
	}
	if any(&live) {
		let t5 = R([vdupq_n_u32(1u32); 2]);
		x3 = R([vsubq_u32(x2[0], t5[0]), vsubq_u32(x2[1], t5[1])]);
		x4 = b28_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x3);
		let t6: R<2> = R([vandq_u32(x4[0], t5[0]), vandq_u32(x4[1], t5[1])]);
		let t7: R<2> = R([vceqq_u32(t6[0], t0[0]), vceqq_u32(t6[1], t0[1])]);
		let t8: R<2> = R([vandq_u32(live[0], t7[0]), vandq_u32(live[1], t7[1])]);
		{
			let t9: R<4> = R([x3[0], x3[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
			res = R([vbslq_u32(t8[0], t9[0], res[0]), vbslq_u32(t8[1], t9[1], res[1]), vbslq_u32(t8[0], t9[2], res[2]), vbslq_u32(t8[1], t9[3], res[3])]);
			live = R([vbicq_u32(live[0], t8[0]), vbicq_u32(live[1], t8[1])]);
		}
		if any(&live) {
			let t10: R<4> = R([vorrq_u32(vshrq_n_u32::<2>(x4[0]), vshlq_n_u32::<30>(x4[2])), vorrq_u32(vshrq_n_u32::<2>(x4[1]), vshlq_n_u32::<30>(x4[3])), vshrq_n_u32::<2>(x4[2]), vshrq_n_u32::<2>(x4[3])]);
			x5 = R([t10[0], t10[1]]);
			let t11: R<2> = R([vsubq_u32(x5[0], t5[0]), vsubq_u32(x5[1], t5[1])]);
			let t12: R<2> = R([vcgeq_u32(t11[0], x2[0]), vcgeq_u32(t11[1], x2[1])]);
			let t13: R<2> = R([vandq_u32(live[0], t12[0]), vandq_u32(live[1], t12[1])]);
			{
				let t14 = R([vdupq_n_u32(4294967295u32); 2]);
				let t15: R<4> = R([t14[0], t14[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
				res = R([vbslq_u32(t13[0], t15[0], res[0]), vbslq_u32(t13[1], t15[1], res[1]), vbslq_u32(t13[0], t15[2], res[2]), vbslq_u32(t13[1], t15[3], res[3])]);
				live = R([vbicq_u32(live[0], t13[0]), vbicq_u32(live[1], t13[1])]);
			}
			if any(&live) {
				x6 = R([vsubq_u32(x2[0], x5[0]), vsubq_u32(x2[1], x5[1])]);
				let t16 = R([vdupq_n_u32(2u32); 2]);
				let t17: R<2> = R([vandq_u32(x4[0], t16[0]), vandq_u32(x4[1], t16[1])]);
				let t18: R<2> = R([vceqq_u32(t17[0], t0[0]), vceqq_u32(t17[1], t0[1])]);
				let t19: R<2> = R([vmvnq_u32(t18[0]), vmvnq_u32(t18[1])]);
				let t20: R<2> = R([vandq_u32(live[0], t19[0]), vandq_u32(live[1], t19[1])]);
				{
					let t21: R<4> = R([x6[0], x6[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
					res = R([vbslq_u32(t20[0], t21[0], res[0]), vbslq_u32(t20[1], t21[1], res[1]), vbslq_u32(t20[0], t21[2], res[2]), vbslq_u32(t20[1], t21[3], res[3])]);
					live = R([vbicq_u32(live[0], t20[0]), vbicq_u32(live[1], t20[1])]);
				}
				if any(&live) {
					let t22: R<2> = R([vceqq_u32(x6[0], t0[0]), vceqq_u32(x6[1], t0[1])]);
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
						let t29: R<4> = R([vorrq_u32(t27[0], x6[0]), vorrq_u32(t27[1], x6[1]), t28[0], t28[1]]);
						res = R([vbslq_u32(live[0], t29[0], res[0]), vbslq_u32(live[1], t29[1], res[1]), vbslq_u32(live[0], t29[2], res[2]), vbslq_u32(live[1], t29[3], res[3])]);
						live = R([vbicq_u32(live[0], live[0]), vbicq_u32(live[1], live[1])]);
					}
				}
			}
		}
	}
	res
}


/// `ukl_max`.
#[inline(always)]
unsafe fn b35_ls_f(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res = Z2;
	let t0 = R([vdupq_n_u32(x1); 2]);
	let t1: R<2> = R([vcltq_u32(x0[0], t0[0]), vcltq_u32(x0[1], t0[1])]);
	let mut t2 = Z2;
	let t3: R<2> = R([vmvnq_u32(t1[0]), vmvnq_u32(t1[1])]);
	{
		let t4 = R([vdupq_n_u32(x1); 2]);
		t2 = R([vbslq_u32(t1[0], t4[0], t2[0]), vbslq_u32(t1[1], t4[1], t2[1])]);
	}
	{
		t2 = R([vbslq_u32(t3[0], x0[0], t2[0]), vbslq_u32(t3[1], x0[1], t2[1])]);
	}
	res = t2;
	return res;
}

/// `ukl_max`.
#[inline(always)]
unsafe fn b35_ll_p(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R([vcltq_u32(x0[0], x1[0]), vcltq_u32(x0[1], x1[1])]);
	let mut t1 = Z2;
	let t2: R<2> = R([vandq_u32(live[0], t0[0]), vandq_u32(live[1], t0[1])]);
	let t3: R<2> = R([vbicq_u32(live[0], t0[0]), vbicq_u32(live[1], t0[1])]);
	{
		t1 = R([vbslq_u32(t2[0], x1[0], t1[0]), vbslq_u32(t2[1], x1[1], t1[1])]);
	}
	{
		t1 = R([vbslq_u32(t3[0], x0[0], t1[0]), vbslq_u32(t3[1], x0[1], t1[1])]);
	}
	res = t1;
	return res;
}


/// `ukl_min`.
#[inline(always)]
unsafe fn b36_ls_p(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32) -> R<2> {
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

/// `ukl_min`.
#[inline(always)]
unsafe fn b36_ls_f(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res = Z2;
	let t0 = R([vdupq_n_u32(x1); 2]);
	let t1: R<2> = R([vcltq_u32(x0[0], t0[0]), vcltq_u32(x0[1], t0[1])]);
	let mut t2 = Z2;
	let t3: R<2> = R([vmvnq_u32(t1[0]), vmvnq_u32(t1[1])]);
	{
		t2 = R([vbslq_u32(t1[0], x0[0], t2[0]), vbslq_u32(t1[1], x0[1], t2[1])]);
	}
	{
		let t4 = R([vdupq_n_u32(x1); 2]);
		t2 = R([vbslq_u32(t3[0], t4[0], t2[0]), vbslq_u32(t3[1], t4[1], t2[1])]);
	}
	res = t2;
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b36_ll_p(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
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

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b37_ssss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut live = k;
	let mut res = Z4;
	x4 = b43_sss_p(l, lid0, live, x0, x1, x2);
	x5 = b31_ssss_p(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), x3.wrapping_shr(10u32 as u32));
	x6 = b42_s_p(l, lid0, live, x4);
	let t0 = b30_sssss_p(l, lid0, live, x0, x1, x5, (x3 & 1023u32).wrapping_mul(x4), 8u32);
	x7 = t0 & x6;
	let t1: R<4>;
	if ((x7) == (x6)) {
		let t2: R<4>;
		let t3 = bits(&live);
		let mut t4 = [0u32; 16];
		let mut t5 = t3;
		while t5 != 0 {
			let j = t5.trailing_zeros() as usize;
			t5 &= t5 - 1;
			let t6 = b33_ssss_f(l, lid0, x0, x1, x2.wrapping_add(1u32), x3);
			let t7: u64 = t6;
			t4[j] = t7 as u32;
			t4[8 + j] = (t7 >> 32) as u32;
		}
		t2 = regs4(t4);
		t1 = t2;
	} else {
		let t8: u64 = x7;
		let t9 = R([vdupq_n_u32(t8 as u32); 2]);
		let t10 = R([vdupq_n_u32((t8 >> 32) as u32); 2]);
		t1 = R([t9[0], t9[1], t10[0], t10[1]]);
	}
	res = t1;
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b37_lssl_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: u32, x3: R<2>) -> R<4> {
	let mut x4: u32 = 0;
	let mut x6: u64 = 0;
	let mut x5 = Z2;
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z4;
	x4 = b43_lss_p(l, lid0, live, x0, x1, x2);
	let t0: R<2> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))), vshlq_u32(x3[1], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	x5 = b31_lssl_p(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = b42_s_p(l, lid0, live, x4);
	let t1 = R([vdupq_n_u32(1023u32); 2]);
	let t2: R<2> = R([vandq_u32(x3[0], t1[0]), vandq_u32(x3[1], t1[1])]);
	let t3 = R([vdupq_n_u32(x4); 2]);
	let t4: R<2> = R([vmulq_u32(t2[0], t3[0]), vmulq_u32(t2[1], t3[1])]);
	let t5 = b30_lslls_p(l, lid0, live, x0, x1, x5, t4, 8u32);
	let t6: u64 = x6;
	let t7 = R([vdupq_n_u32(t6 as u32); 2]);
	let t8 = R([vdupq_n_u32((t6 >> 32) as u32); 2]);
	x7 = R([vandq_u32(t5[0], t7[0]), vandq_u32(t5[1], t7[1]), vandq_u32(t5[2], t8[0]), vandq_u32(t5[3], t8[1])]);
	let t9: u64 = x6;
	let t10 = R([vdupq_n_u32(t9 as u32); 2]);
	let t11 = R([vdupq_n_u32((t9 >> 32) as u32); 2]);
	let t12: R<2> = R([veq64q_u32(x7[0], x7[2], t10[0], t11[0]), veq64q_u32(x7[1], x7[3], t10[1], t11[1])]);
	let mut t13 = Z4;
	let t14: R<2> = R([vandq_u32(live[0], t12[0]), vandq_u32(live[1], t12[1])]);
	let t15: R<2> = R([vbicq_u32(live[0], t12[0]), vbicq_u32(live[1], t12[1])]);
	if any(&t14) {
		let t16: R<4>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let t18 = words4(x0);
			let t19 = words2(x3);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = b33_ssss_f(l, lid0, ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, x1, x2.wrapping_add(1u32), t19[j]);
				let t23: u64 = t22;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t16 = regs4(t20);
		} else {
			t16 = b33_lssl_p(l, lid0, t14, x0, x1, x2.wrapping_add(1u32), x3);
		}
		t13 = R([vbslq_u32(t14[0], t16[0], t13[0]), vbslq_u32(t14[1], t16[1], t13[1]), vbslq_u32(t14[0], t16[2], t13[2]), vbslq_u32(t14[1], t16[3], t13[3])]);
	}
	{
		t13 = R([vbslq_u32(t15[0], x7[0], t13[0]), vbslq_u32(t15[1], x7[1], t13[1]), vbslq_u32(t15[0], x7[2], t13[2]), vbslq_u32(t15[1], x7[3], t13[3])]);
	}
	res = t13;
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b37_lal136r0sl_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: u32, x3: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	x4 = b43_lal136r0s_p(l, lid0, live, x0, arg0, x1i, x2);
	let t0: R<2> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))), vshlq_u32(x3[1], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	x5 = b31_lal136r0sl_p(l, lid0, live, x0, arg0, x1i, 1u32.wrapping_add(x2), t0);
	x6 = b42_l_p(l, lid0, live, x4);
	let t1 = R([vdupq_n_u32(1023u32); 2]);
	let t2: R<2> = R([vandq_u32(x3[0], t1[0]), vandq_u32(x3[1], t1[1])]);
	let t3: R<2> = R([vmulq_u32(t2[0], x4[0]), vmulq_u32(t2[1], x4[1])]);
	let t4 = b30_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x5, t3, 8u32);
	x7 = R([vandq_u32(t4[0], x6[0]), vandq_u32(t4[1], x6[1]), vandq_u32(t4[2], x6[2]), vandq_u32(t4[3], x6[3])]);
	let t5: R<2> = R([veq64q_u32(x7[0], x7[2], x6[0], x6[2]), veq64q_u32(x7[1], x7[3], x6[1], x6[3])]);
	let mut t6 = Z4;
	let t7: R<2> = R([vandq_u32(live[0], t5[0]), vandq_u32(live[1], t5[1])]);
	let t8: R<2> = R([vbicq_u32(live[0], t5[0]), vbicq_u32(live[1], t5[1])]);
	if any(&t7) {
		let t9: R<4>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words4(x0);
			let t12 = words2(x1i);
			let t13 = words2(x3);
			let mut t14 = [0u32; 16];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = b33_ssss_f(l, lid0, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, (arg0 as *const u8).wrapping_add((t12[j] as usize).wrapping_mul(136)), x2.wrapping_add(1u32), t13[j]);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t9 = regs4(t14);
		} else {
			t9 = b33_lal136r0sl_p(l, lid0, t7, x0, arg0, x1i, x2.wrapping_add(1u32), x3);
		}
		t6 = R([vbslq_u32(t7[0], t9[0], t6[0]), vbslq_u32(t7[1], t9[1], t6[1]), vbslq_u32(t7[0], t9[2], t6[2]), vbslq_u32(t7[1], t9[3], t6[3])]);
	}
	{
		t6 = R([vbslq_u32(t8[0], x7[0], t6[0]), vbslq_u32(t8[1], x7[1], t6[1]), vbslq_u32(t8[0], x7[2], t6[2]), vbslq_u32(t8[1], x7[3], t6[3])]);
	}
	res = t6;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b38_ssss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = b44_sss_p(l, lid0, live, x0, (x1 as u64).wrapping_add(x2 as u64), x3);
	let t0: u64;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = b45_s_p(l, lid0, live, 8u32.wrapping_mul(x3));
		t0 = x4 & t1;
	}
	res = t0;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b38_ssss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res: u64 = 0;
	x4 = b44_sss_f(l, lid0, x0, (x1 as u64).wrapping_add(x2 as u64), x3);
	let t0: u64;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = b45_s_f(l, lid0, 8u32.wrapping_mul(x3));
		t0 = x4 & t1;
	}
	res = t0;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b38_lsls_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: u32) -> R<4> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	x4 = b44_lal1s_p(l, lid0, live, x0, (x1 as u64) as usize as *const u8, x2, x3);
	let t0: R<4>;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = b45_s_p(l, lid0, live, 8u32.wrapping_mul(x3));
		let t2: u64 = t1;
		let t3 = R([vdupq_n_u32(t2 as u32); 2]);
		let t4 = R([vdupq_n_u32((t2 >> 32) as u32); 2]);
		t0 = R([vandq_u32(x4[0], t3[0]), vandq_u32(x4[1], t3[1]), vandq_u32(x4[2], t4[0]), vandq_u32(x4[3], t4[1])]);
	}
	res = t0;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b38_llls_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<4> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = R([vaddq_u32(x1[0], x2[0]), vaddq_u32(x1[1], x2[1])]);
	let t1: R<2> = R([vcltq_u32(t0[0], x1[0]), vcltq_u32(t0[1], x1[1])]);
	let t2: R<4> = R([t0[0], t0[1], vshrq_n_u32::<31>(t1[0]), vshrq_n_u32::<31>(t1[1])]);
	x4 = b44_lls_p(l, lid0, live, x0, t2, x3);
	let t3: R<4>;
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = b45_s_p(l, lid0, live, 8u32.wrapping_mul(x3));
		let t5: u64 = t4;
		let t6 = R([vdupq_n_u32(t5 as u32); 2]);
		let t7 = R([vdupq_n_u32((t5 >> 32) as u32); 2]);
		t3 = R([vandq_u32(x4[0], t6[0]), vandq_u32(x4[1], t6[1]), vandq_u32(x4[2], t7[0]), vandq_u32(x4[3], t7[1])]);
	}
	res = t3;
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b39_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = b32_sss_p(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b39_lss_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = b32_lss_p(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b39_lal136r0s_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b40_ss_p(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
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


/// `ukl_popcount64`.
#[inline(always)]
unsafe fn b41_s_f(l: &Launch, lid0: u32, x0: u64) -> u32 {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res: u32 = 0;
	res = ((x0 as u64).count_ones() as u64) as u32;
	return res;
}

/// `ukl_popcount64`.
#[inline(always)]
unsafe fn b41_l_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = R([vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[0])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[2]))))), vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[1])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[3])))))]);
	return res;
}

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b42_s_p(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u64 {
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
unsafe fn b42_s_f(l: &Launch, lid0: u32, x0: u32) -> u64 {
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

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b42_l_p(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = R([vdupq_n_u32(8u32); 2]);
	let t1: R<2> = R([vcgeq_u32(x0[0], t0[0]), vcgeq_u32(x0[1], t0[1])]);
	let mut t2 = Z4;
	let t3: R<2> = R([vandq_u32(live[0], t1[0]), vandq_u32(live[1], t1[1])]);
	let t4: R<2> = R([vbicq_u32(live[0], t1[0]), vbicq_u32(live[1], t1[1])]);
	{
		let t5: u64 = !0u64;
		let t6 = R([vdupq_n_u32(t5 as u32); 2]);
		let t7 = R([vdupq_n_u32((t5 >> 32) as u32); 2]);
		let t8: R<4> = R([t6[0], t6[1], t7[0], t7[1]]);
		t2 = R([vbslq_u32(t3[0], t8[0], t2[0]), vbslq_u32(t3[1], t8[1], t2[1]), vbslq_u32(t3[0], t8[2], t2[2]), vbslq_u32(t3[1], t8[3], t2[3])]);
	}
	{
		let t9: R<2> = R([vmulq_u32(x0[0], t0[0]), vmulq_u32(x0[1], t0[1])]);
		let t10 = R([vdupq_n_u32(1u32); 2]);
		let t11: R<2> = R([t9[0], t9[1]]);
		let t12: R<2> = R([vandq_u32(t11[0], vdupq_n_u32(63)), vandq_u32(t11[1], vdupq_n_u32(63))]);
		let t13: R<4> = R([vshlq_u32(t10[0], vreinterpretq_s32_u32(t12[0])), vshlq_u32(t10[1], vreinterpretq_s32_u32(t12[1])), vshlq_u32(t10[0], vsubq_s32(vreinterpretq_s32_u32(t12[0]), vdupq_n_s32(32))), vshlq_u32(t10[1], vsubq_s32(vreinterpretq_s32_u32(t12[1]), vdupq_n_s32(32)))]);
		let t14: R<2> = R([vcltq_u32(t13[0], t10[0]), vcltq_u32(t13[1], t10[1])]);
		let t15: R<4> = R([vsubq_u32(t13[0], t10[0]), vsubq_u32(t13[1], t10[1]), vsbcq_u32(t13[2], vdupq_n_u32(0), t14[0]), vsbcq_u32(t13[3], vdupq_n_u32(0), t14[1])]);
		t2 = R([vbslq_u32(t4[0], t15[0], t2[0]), vbslq_u32(t4[1], t15[1], t2[1]), vbslq_u32(t4[0], t15[2], t2[2]), vbslq_u32(t4[1], t15[3], t2[3])]);
	}
	res = t2;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b43_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = b32_sss_p(l, lid0, live, x0, x1, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x2) as u32) & 15u32;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b43_lss_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = b32_lss_p(l, lid0, live, x0, x1, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x2) as u32) & 15u32;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b43_lal136r0s_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg0: *const u8, x1i: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 16u32);
	let t1: R<2> = R([vshlq_u32(t0[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32))), vshlq_u32(t0[1], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))]);
	let t2 = R([vdupq_n_u32(15u32); 2]);
	res = R([vandq_u32(t1[0], t2[0]), vandq_u32(t1[1], t2[1])]);
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b44_sss_p(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u32) -> u64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u64).read_unaligned();
		return res;
	}
	if ((x2) == (4u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u32).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (2u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u16).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (1u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u8).read_unaligned() as u64;
		return res;
	}
	x3 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x4 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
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
unsafe fn b44_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64, x2: u32) -> u64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res: u64 = 0;
	if ((x2) == (8u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u64).read_unaligned();
		return res;
	}
	if ((x2) == (4u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u32).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (2u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u16).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (1u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u8).read_unaligned() as u64;
		return res;
	}
	x3 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x4 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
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
unsafe fn b44_lls_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<4> {
	let mut x4 = Z2;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0: R<2> = R([vaddq_u32(x0[0], x1[0]), vaddq_u32(x0[1], x1[1])]);
		let t1: R<2> = R([vcltq_u32(t0[0], x0[0]), vcltq_u32(t0[1], x0[1])]);
		let t2: R<4> = R([t0[0], t0[1], vadcq_u32(x0[2], x1[2], t1[0]), vadcq_u32(x0[3], x1[3], t1[1])]);
		let t3 = words2(R([t2[0], t2[1]]));
		let t4 = words2(R([t2[2], t2[3]]));
		let t5 = bits(&live);
		let t6 = t5.trailing_zeros() as usize % 8;
		let t7: [usize; 8] = if t5 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t5 >> 0 & 1 != 0 { 0 } else { t6 }; ((t4[j] as u64) << 32 | t3[j] as u64) as usize }, { let j = if t5 >> 1 & 1 != 0 { 1 } else { t6 }; ((t4[j] as u64) << 32 | t3[j] as u64) as usize }, { let j = if t5 >> 2 & 1 != 0 { 2 } else { t6 }; ((t4[j] as u64) << 32 | t3[j] as u64) as usize }, { let j = if t5 >> 3 & 1 != 0 { 3 } else { t6 }; ((t4[j] as u64) << 32 | t3[j] as u64) as usize }, { let j = if t5 >> 4 & 1 != 0 { 4 } else { t6 }; ((t4[j] as u64) << 32 | t3[j] as u64) as usize }, { let j = if t5 >> 5 & 1 != 0 { 5 } else { t6 }; ((t4[j] as u64) << 32 | t3[j] as u64) as usize }, { let j = if t5 >> 6 & 1 != 0 { 6 } else { t6 }; ((t4[j] as u64) << 32 | t3[j] as u64) as usize }, { let j = if t5 >> 7 & 1 != 0 { 7 } else { t6 }; ((t4[j] as u64) << 32 | t3[j] as u64) as usize }] };
		let mut t8 = Z4;
		{ let v = (t7[0] as *const u64).read_unaligned(); t8[0] = vsetq_lane_u32::<0>(v as u32, t8[0]); t8[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t8[2]); }
		{ let v = (t7[1] as *const u64).read_unaligned(); t8[0] = vsetq_lane_u32::<1>(v as u32, t8[0]); t8[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t8[2]); }
		{ let v = (t7[2] as *const u64).read_unaligned(); t8[0] = vsetq_lane_u32::<2>(v as u32, t8[0]); t8[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t8[2]); }
		{ let v = (t7[3] as *const u64).read_unaligned(); t8[0] = vsetq_lane_u32::<3>(v as u32, t8[0]); t8[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t8[2]); }
		{ let v = (t7[4] as *const u64).read_unaligned(); t8[1] = vsetq_lane_u32::<0>(v as u32, t8[1]); t8[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t8[3]); }
		{ let v = (t7[5] as *const u64).read_unaligned(); t8[1] = vsetq_lane_u32::<1>(v as u32, t8[1]); t8[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t8[3]); }
		{ let v = (t7[6] as *const u64).read_unaligned(); t8[1] = vsetq_lane_u32::<2>(v as u32, t8[1]); t8[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t8[3]); }
		{ let v = (t7[7] as *const u64).read_unaligned(); t8[1] = vsetq_lane_u32::<3>(v as u32, t8[1]); t8[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t8[3]); }
		res = t8;
		return res;
	}
	if ((x2) == (4u32)) {
		let t9: R<2> = R([vaddq_u32(x0[0], x1[0]), vaddq_u32(x0[1], x1[1])]);
		let t10: R<2> = R([vcltq_u32(t9[0], x0[0]), vcltq_u32(t9[1], x0[1])]);
		let t11: R<4> = R([t9[0], t9[1], vadcq_u32(x0[2], x1[2], t10[0]), vadcq_u32(x0[3], x1[3], t10[1])]);
		let t12 = words2(R([t11[0], t11[1]]));
		let t13 = words2(R([t11[2], t11[3]]));
		let t14 = bits(&live);
		let t15 = t14.trailing_zeros() as usize % 8;
		let t16: [usize; 8] = if t14 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t14 >> 0 & 1 != 0 { 0 } else { t15 }; ((t13[j] as u64) << 32 | t12[j] as u64) as usize }, { let j = if t14 >> 1 & 1 != 0 { 1 } else { t15 }; ((t13[j] as u64) << 32 | t12[j] as u64) as usize }, { let j = if t14 >> 2 & 1 != 0 { 2 } else { t15 }; ((t13[j] as u64) << 32 | t12[j] as u64) as usize }, { let j = if t14 >> 3 & 1 != 0 { 3 } else { t15 }; ((t13[j] as u64) << 32 | t12[j] as u64) as usize }, { let j = if t14 >> 4 & 1 != 0 { 4 } else { t15 }; ((t13[j] as u64) << 32 | t12[j] as u64) as usize }, { let j = if t14 >> 5 & 1 != 0 { 5 } else { t15 }; ((t13[j] as u64) << 32 | t12[j] as u64) as usize }, { let j = if t14 >> 6 & 1 != 0 { 6 } else { t15 }; ((t13[j] as u64) << 32 | t12[j] as u64) as usize }, { let j = if t14 >> 7 & 1 != 0 { 7 } else { t15 }; ((t13[j] as u64) << 32 | t12[j] as u64) as usize }] };
		let mut t17 = Z2;
		t17[0] = vsetq_lane_u32::<0>((t16[0] as *const u32).read_unaligned() as u32, t17[0]);
		t17[0] = vsetq_lane_u32::<1>((t16[1] as *const u32).read_unaligned() as u32, t17[0]);
		t17[0] = vsetq_lane_u32::<2>((t16[2] as *const u32).read_unaligned() as u32, t17[0]);
		t17[0] = vsetq_lane_u32::<3>((t16[3] as *const u32).read_unaligned() as u32, t17[0]);
		t17[1] = vsetq_lane_u32::<0>((t16[4] as *const u32).read_unaligned() as u32, t17[1]);
		t17[1] = vsetq_lane_u32::<1>((t16[5] as *const u32).read_unaligned() as u32, t17[1]);
		t17[1] = vsetq_lane_u32::<2>((t16[6] as *const u32).read_unaligned() as u32, t17[1]);
		t17[1] = vsetq_lane_u32::<3>((t16[7] as *const u32).read_unaligned() as u32, t17[1]);
		res = R([t17[0], t17[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
		return res;
	}
	if ((x2) == (2u32)) {
		let t18: R<2> = R([vaddq_u32(x0[0], x1[0]), vaddq_u32(x0[1], x1[1])]);
		let t19: R<2> = R([vcltq_u32(t18[0], x0[0]), vcltq_u32(t18[1], x0[1])]);
		let t20: R<4> = R([t18[0], t18[1], vadcq_u32(x0[2], x1[2], t19[0]), vadcq_u32(x0[3], x1[3], t19[1])]);
		let t21 = words2(R([t20[0], t20[1]]));
		let t22 = words2(R([t20[2], t20[3]]));
		let t23 = bits(&live);
		let t24 = t23.trailing_zeros() as usize % 8;
		let t25: [usize; 8] = if t23 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t23 >> 0 & 1 != 0 { 0 } else { t24 }; ((t22[j] as u64) << 32 | t21[j] as u64) as usize }, { let j = if t23 >> 1 & 1 != 0 { 1 } else { t24 }; ((t22[j] as u64) << 32 | t21[j] as u64) as usize }, { let j = if t23 >> 2 & 1 != 0 { 2 } else { t24 }; ((t22[j] as u64) << 32 | t21[j] as u64) as usize }, { let j = if t23 >> 3 & 1 != 0 { 3 } else { t24 }; ((t22[j] as u64) << 32 | t21[j] as u64) as usize }, { let j = if t23 >> 4 & 1 != 0 { 4 } else { t24 }; ((t22[j] as u64) << 32 | t21[j] as u64) as usize }, { let j = if t23 >> 5 & 1 != 0 { 5 } else { t24 }; ((t22[j] as u64) << 32 | t21[j] as u64) as usize }, { let j = if t23 >> 6 & 1 != 0 { 6 } else { t24 }; ((t22[j] as u64) << 32 | t21[j] as u64) as usize }, { let j = if t23 >> 7 & 1 != 0 { 7 } else { t24 }; ((t22[j] as u64) << 32 | t21[j] as u64) as usize }] };
		let mut t26 = Z2;
		t26[0] = vsetq_lane_u32::<0>((t25[0] as *const u16).read_unaligned() as u32, t26[0]);
		t26[0] = vsetq_lane_u32::<1>((t25[1] as *const u16).read_unaligned() as u32, t26[0]);
		t26[0] = vsetq_lane_u32::<2>((t25[2] as *const u16).read_unaligned() as u32, t26[0]);
		t26[0] = vsetq_lane_u32::<3>((t25[3] as *const u16).read_unaligned() as u32, t26[0]);
		t26[1] = vsetq_lane_u32::<0>((t25[4] as *const u16).read_unaligned() as u32, t26[1]);
		t26[1] = vsetq_lane_u32::<1>((t25[5] as *const u16).read_unaligned() as u32, t26[1]);
		t26[1] = vsetq_lane_u32::<2>((t25[6] as *const u16).read_unaligned() as u32, t26[1]);
		t26[1] = vsetq_lane_u32::<3>((t25[7] as *const u16).read_unaligned() as u32, t26[1]);
		res = R([t26[0], t26[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
		return res;
	}
	if ((x2) == (1u32)) {
		let t27: R<2> = R([vaddq_u32(x0[0], x1[0]), vaddq_u32(x0[1], x1[1])]);
		let t28: R<2> = R([vcltq_u32(t27[0], x0[0]), vcltq_u32(t27[1], x0[1])]);
		let t29: R<4> = R([t27[0], t27[1], vadcq_u32(x0[2], x1[2], t28[0]), vadcq_u32(x0[3], x1[3], t28[1])]);
		let t30 = words2(R([t29[0], t29[1]]));
		let t31 = words2(R([t29[2], t29[3]]));
		let t32 = bits(&live);
		let t33 = t32.trailing_zeros() as usize % 8;
		let t34: [usize; 8] = if t32 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t32 >> 0 & 1 != 0 { 0 } else { t33 }; ((t31[j] as u64) << 32 | t30[j] as u64) as usize }, { let j = if t32 >> 1 & 1 != 0 { 1 } else { t33 }; ((t31[j] as u64) << 32 | t30[j] as u64) as usize }, { let j = if t32 >> 2 & 1 != 0 { 2 } else { t33 }; ((t31[j] as u64) << 32 | t30[j] as u64) as usize }, { let j = if t32 >> 3 & 1 != 0 { 3 } else { t33 }; ((t31[j] as u64) << 32 | t30[j] as u64) as usize }, { let j = if t32 >> 4 & 1 != 0 { 4 } else { t33 }; ((t31[j] as u64) << 32 | t30[j] as u64) as usize }, { let j = if t32 >> 5 & 1 != 0 { 5 } else { t33 }; ((t31[j] as u64) << 32 | t30[j] as u64) as usize }, { let j = if t32 >> 6 & 1 != 0 { 6 } else { t33 }; ((t31[j] as u64) << 32 | t30[j] as u64) as usize }, { let j = if t32 >> 7 & 1 != 0 { 7 } else { t33 }; ((t31[j] as u64) << 32 | t30[j] as u64) as usize }] };
		let mut t35 = Z2;
		t35[0] = vsetq_lane_u32::<0>((t34[0] as *const u8).read_unaligned() as u32, t35[0]);
		t35[0] = vsetq_lane_u32::<1>((t34[1] as *const u8).read_unaligned() as u32, t35[0]);
		t35[0] = vsetq_lane_u32::<2>((t34[2] as *const u8).read_unaligned() as u32, t35[0]);
		t35[0] = vsetq_lane_u32::<3>((t34[3] as *const u8).read_unaligned() as u32, t35[0]);
		t35[1] = vsetq_lane_u32::<0>((t34[4] as *const u8).read_unaligned() as u32, t35[1]);
		t35[1] = vsetq_lane_u32::<1>((t34[5] as *const u8).read_unaligned() as u32, t35[1]);
		t35[1] = vsetq_lane_u32::<2>((t34[6] as *const u8).read_unaligned() as u32, t35[1]);
		t35[1] = vsetq_lane_u32::<3>((t34[7] as *const u8).read_unaligned() as u32, t35[1]);
		res = R([t35[0], t35[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
		return res;
	}
	let t36: R<2> = R([vaddq_u32(x0[0], x1[0]), vaddq_u32(x0[1], x1[1])]);
	let t37: R<2> = R([vcltq_u32(t36[0], x0[0]), vcltq_u32(t36[1], x0[1])]);
	let t38: R<4> = R([t36[0], t36[1], vadcq_u32(x0[2], x1[2], t37[0]), vadcq_u32(x0[3], x1[3], t37[1])]);
	let t39: R<2> = R([vaddq_u32(x0[0], x1[0]), vaddq_u32(x0[1], x1[1])]);
	let t40: R<2> = R([vcltq_u32(t39[0], x0[0]), vcltq_u32(t39[1], x0[1])]);
	let t41: R<4> = R([t39[0], t39[1], vadcq_u32(x0[2], x1[2], t40[0]), vadcq_u32(x0[3], x1[3], t40[1])]);
	let t42 = R([vdupq_n_u32(7u32); 2]);
	let t43: R<2> = R([vandq_u32(t41[0], t42[0]), vandq_u32(t41[1], t42[1])]);
	let t44: R<2> = R([vcltq_u32(t38[0], t43[0]), vcltq_u32(t38[1], t43[1])]);
	x3 = R([vsubq_u32(t38[0], t43[0]), vsubq_u32(t38[1], t43[1]), vsbcq_u32(t38[2], vdupq_n_u32(0), t44[0]), vsbcq_u32(t38[3], vdupq_n_u32(0), t44[1])]);
	let t45 = words2(R([x3[0], x3[1]]));
	let t46 = words2(R([x3[2], x3[3]]));
	let t47 = bits(&live);
	let t48 = t47.trailing_zeros() as usize % 8;
	let t49: [usize; 8] = if t47 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t47 >> 0 & 1 != 0 { 0 } else { t48 }; ((t46[j] as u64) << 32 | t45[j] as u64) as usize }, { let j = if t47 >> 1 & 1 != 0 { 1 } else { t48 }; ((t46[j] as u64) << 32 | t45[j] as u64) as usize }, { let j = if t47 >> 2 & 1 != 0 { 2 } else { t48 }; ((t46[j] as u64) << 32 | t45[j] as u64) as usize }, { let j = if t47 >> 3 & 1 != 0 { 3 } else { t48 }; ((t46[j] as u64) << 32 | t45[j] as u64) as usize }, { let j = if t47 >> 4 & 1 != 0 { 4 } else { t48 }; ((t46[j] as u64) << 32 | t45[j] as u64) as usize }, { let j = if t47 >> 5 & 1 != 0 { 5 } else { t48 }; ((t46[j] as u64) << 32 | t45[j] as u64) as usize }, { let j = if t47 >> 6 & 1 != 0 { 6 } else { t48 }; ((t46[j] as u64) << 32 | t45[j] as u64) as usize }, { let j = if t47 >> 7 & 1 != 0 { 7 } else { t48 }; ((t46[j] as u64) << 32 | t45[j] as u64) as usize }] };
	let t50: R<2> = R([vaddq_u32(x0[0], x1[0]), vaddq_u32(x0[1], x1[1])]);
	let t51: R<2> = R([vcltq_u32(t50[0], x0[0]), vcltq_u32(t50[1], x0[1])]);
	let t52: R<4> = R([t50[0], t50[1], vadcq_u32(x0[2], x1[2], t51[0]), vadcq_u32(x0[3], x1[3], t51[1])]);
	let t53: R<2> = R([vandq_u32(t52[0], t42[0]), vandq_u32(t52[1], t42[1])]);
	let t54 = R([vdupq_n_u32(8u32); 2]);
	x4 = R([vmulq_u32(t53[0], t54[0]), vmulq_u32(t53[1], t54[1])]);
	let mut t55 = Z4;
	{ let v = (t49[0] as *const u64).read_unaligned(); t55[0] = vsetq_lane_u32::<0>(v as u32, t55[0]); t55[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t55[2]); }
	{ let v = (t49[1] as *const u64).read_unaligned(); t55[0] = vsetq_lane_u32::<1>(v as u32, t55[0]); t55[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t55[2]); }
	{ let v = (t49[2] as *const u64).read_unaligned(); t55[0] = vsetq_lane_u32::<2>(v as u32, t55[0]); t55[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t55[2]); }
	{ let v = (t49[3] as *const u64).read_unaligned(); t55[0] = vsetq_lane_u32::<3>(v as u32, t55[0]); t55[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t55[2]); }
	{ let v = (t49[4] as *const u64).read_unaligned(); t55[1] = vsetq_lane_u32::<0>(v as u32, t55[1]); t55[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t55[3]); }
	{ let v = (t49[5] as *const u64).read_unaligned(); t55[1] = vsetq_lane_u32::<1>(v as u32, t55[1]); t55[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t55[3]); }
	{ let v = (t49[6] as *const u64).read_unaligned(); t55[1] = vsetq_lane_u32::<2>(v as u32, t55[1]); t55[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t55[3]); }
	{ let v = (t49[7] as *const u64).read_unaligned(); t55[1] = vsetq_lane_u32::<3>(v as u32, t55[1]); t55[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t55[3]); }
	let t56: R<2> = R([x4[0], x4[1]]);
	let t57: R<2> = R([vandq_u32(t56[0], vdupq_n_u32(63)), vandq_u32(t56[1], vdupq_n_u32(63))]);
	x5 = R([vorrq_u32(vshlq_u32(t55[0], vnegq_s32(vreinterpretq_s32_u32(t57[0]))), vshlq_u32(t55[2], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t57[0])))), vorrq_u32(vshlq_u32(t55[1], vnegq_s32(vreinterpretq_s32_u32(t57[1]))), vshlq_u32(t55[3], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t57[1])))), vshlq_u32(t55[2], vnegq_s32(vreinterpretq_s32_u32(t57[0]))), vshlq_u32(t55[3], vnegq_s32(vreinterpretq_s32_u32(t57[1])))]);
	let t58 = Z2;
	let t59: R<2> = R([vcneq_u32(x4[0], t58[0]), vcneq_u32(x4[1], t58[1])]);
	let t60 = R([vdupq_n_u32(x2.wrapping_mul(8u32)); 2]);
	let t61: R<2> = R([vaddq_u32(x4[0], t60[0]), vaddq_u32(x4[1], t60[1])]);
	let t62 = R([vdupq_n_u32(64u32); 2]);
	let t63: R<2> = R([vcgtq_u32(t61[0], t62[0]), vcgtq_u32(t61[1], t62[1])]);
	let t64: R<2> = R([vandq_u32(t59[0], t63[0]), vandq_u32(t59[1], t63[1])]);
	let mut t65 = Z4;
	let t66: R<2> = R([vandq_u32(live[0], t64[0]), vandq_u32(live[1], t64[1])]);
	let t67: R<2> = R([vbicq_u32(live[0], t64[0]), vbicq_u32(live[1], t64[1])]);
	{
		let t68: u64 = 1u64.wrapping_mul(8u64);
		let t69 = R([vdupq_n_u32(t68 as u32); 2]);
		let t70 = R([vdupq_n_u32((t68 >> 32) as u32); 2]);
		let t71: R<2> = R([vaddq_u32(x3[0], t69[0]), vaddq_u32(x3[1], t69[1])]);
		let t72: R<2> = R([vcltq_u32(t71[0], x3[0]), vcltq_u32(t71[1], x3[1])]);
		let t73: R<4> = R([t71[0], t71[1], vadcq_u32(x3[2], t70[0], t72[0]), vadcq_u32(x3[3], t70[1], t72[1])]);
		let t74: [usize; 8] = core::array::from_fn(|j| t49[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let mut t75 = Z4;
		{ let v = (t74[0] as *const u64).read_unaligned(); t75[0] = vsetq_lane_u32::<0>(v as u32, t75[0]); t75[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t75[2]); }
		{ let v = (t74[1] as *const u64).read_unaligned(); t75[0] = vsetq_lane_u32::<1>(v as u32, t75[0]); t75[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t75[2]); }
		{ let v = (t74[2] as *const u64).read_unaligned(); t75[0] = vsetq_lane_u32::<2>(v as u32, t75[0]); t75[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t75[2]); }
		{ let v = (t74[3] as *const u64).read_unaligned(); t75[0] = vsetq_lane_u32::<3>(v as u32, t75[0]); t75[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t75[2]); }
		{ let v = (t74[4] as *const u64).read_unaligned(); t75[1] = vsetq_lane_u32::<0>(v as u32, t75[1]); t75[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t75[3]); }
		{ let v = (t74[5] as *const u64).read_unaligned(); t75[1] = vsetq_lane_u32::<1>(v as u32, t75[1]); t75[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t75[3]); }
		{ let v = (t74[6] as *const u64).read_unaligned(); t75[1] = vsetq_lane_u32::<2>(v as u32, t75[1]); t75[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t75[3]); }
		{ let v = (t74[7] as *const u64).read_unaligned(); t75[1] = vsetq_lane_u32::<3>(v as u32, t75[1]); t75[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t75[3]); }
		let t76: R<2> = R([vsubq_u32(t62[0], x4[0]), vsubq_u32(t62[1], x4[1])]);
		let t77: R<2> = R([t76[0], t76[1]]);
		let t78: R<2> = R([vandq_u32(t77[0], vdupq_n_u32(63)), vandq_u32(t77[1], vdupq_n_u32(63))]);
		let t79: R<4> = R([vshlq_u32(t75[0], vreinterpretq_s32_u32(t78[0])), vshlq_u32(t75[1], vreinterpretq_s32_u32(t78[1])), vorrq_u32(vshlq_u32(t75[2], vreinterpretq_s32_u32(t78[0])), vshlq_u32(t75[0], vsubq_s32(vreinterpretq_s32_u32(t78[0]), vdupq_n_s32(32)))), vorrq_u32(vshlq_u32(t75[3], vreinterpretq_s32_u32(t78[1])), vshlq_u32(t75[1], vsubq_s32(vreinterpretq_s32_u32(t78[1]), vdupq_n_s32(32))))]);
		let t80: R<4> = R([vorrq_u32(x5[0], t79[0]), vorrq_u32(x5[1], t79[1]), vorrq_u32(x5[2], t79[2]), vorrq_u32(x5[3], t79[3])]);
		t65 = R([vbslq_u32(t66[0], t80[0], t65[0]), vbslq_u32(t66[1], t80[1], t65[1]), vbslq_u32(t66[0], t80[2], t65[2]), vbslq_u32(t66[1], t80[3], t65[3])]);
	}
	{
		t65 = R([vbslq_u32(t67[0], x5[0], t65[0]), vbslq_u32(t67[1], x5[1], t65[1]), vbslq_u32(t67[0], x5[2], t65[2]), vbslq_u32(t67[1], x5[3], t65[3])]);
	}
	res = t65;
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b44_lal1s_p(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: R<2>, x2: u32) -> R<4> {
	let mut x4 = Z2;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0: R<2> = R([x1i[0], x1i[1]]);
		let t1: u64 = x1b as usize as u64;
		let t2 = R([vdupq_n_u32(t1 as u32); 2]);
		let t3 = R([vdupq_n_u32((t1 >> 32) as u32); 2]);
		let t4: R<2> = R([vaddq_u32(t2[0], t0[0]), vaddq_u32(t2[1], t0[1])]);
		let t5: R<2> = R([vcltq_u32(t4[0], t2[0]), vcltq_u32(t4[1], t2[1])]);
		let t6: R<4> = R([t4[0], t4[1], vadcq_u32(t3[0], vdupq_n_u32(0), t5[0]), vadcq_u32(t3[1], vdupq_n_u32(0), t5[1])]);
		let t7: R<2> = R([vaddq_u32(x0[0], t6[0]), vaddq_u32(x0[1], t6[1])]);
		let t8: R<2> = R([vcltq_u32(t7[0], x0[0]), vcltq_u32(t7[1], x0[1])]);
		let t9: R<4> = R([t7[0], t7[1], vadcq_u32(x0[2], t6[2], t8[0]), vadcq_u32(x0[3], t6[3], t8[1])]);
		let t10 = words2(R([t9[0], t9[1]]));
		let t11 = words2(R([t9[2], t9[3]]));
		let t12 = bits(&live);
		let t13 = t12.trailing_zeros() as usize % 8;
		let t14: [usize; 8] = if t12 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t12 >> 0 & 1 != 0 { 0 } else { t13 }; ((t11[j] as u64) << 32 | t10[j] as u64) as usize }, { let j = if t12 >> 1 & 1 != 0 { 1 } else { t13 }; ((t11[j] as u64) << 32 | t10[j] as u64) as usize }, { let j = if t12 >> 2 & 1 != 0 { 2 } else { t13 }; ((t11[j] as u64) << 32 | t10[j] as u64) as usize }, { let j = if t12 >> 3 & 1 != 0 { 3 } else { t13 }; ((t11[j] as u64) << 32 | t10[j] as u64) as usize }, { let j = if t12 >> 4 & 1 != 0 { 4 } else { t13 }; ((t11[j] as u64) << 32 | t10[j] as u64) as usize }, { let j = if t12 >> 5 & 1 != 0 { 5 } else { t13 }; ((t11[j] as u64) << 32 | t10[j] as u64) as usize }, { let j = if t12 >> 6 & 1 != 0 { 6 } else { t13 }; ((t11[j] as u64) << 32 | t10[j] as u64) as usize }, { let j = if t12 >> 7 & 1 != 0 { 7 } else { t13 }; ((t11[j] as u64) << 32 | t10[j] as u64) as usize }] };
		let mut t15 = Z4;
		{ let v = (t14[0] as *const u64).read_unaligned(); t15[0] = vsetq_lane_u32::<0>(v as u32, t15[0]); t15[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t15[2]); }
		{ let v = (t14[1] as *const u64).read_unaligned(); t15[0] = vsetq_lane_u32::<1>(v as u32, t15[0]); t15[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t15[2]); }
		{ let v = (t14[2] as *const u64).read_unaligned(); t15[0] = vsetq_lane_u32::<2>(v as u32, t15[0]); t15[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t15[2]); }
		{ let v = (t14[3] as *const u64).read_unaligned(); t15[0] = vsetq_lane_u32::<3>(v as u32, t15[0]); t15[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t15[2]); }
		{ let v = (t14[4] as *const u64).read_unaligned(); t15[1] = vsetq_lane_u32::<0>(v as u32, t15[1]); t15[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t15[3]); }
		{ let v = (t14[5] as *const u64).read_unaligned(); t15[1] = vsetq_lane_u32::<1>(v as u32, t15[1]); t15[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t15[3]); }
		{ let v = (t14[6] as *const u64).read_unaligned(); t15[1] = vsetq_lane_u32::<2>(v as u32, t15[1]); t15[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t15[3]); }
		{ let v = (t14[7] as *const u64).read_unaligned(); t15[1] = vsetq_lane_u32::<3>(v as u32, t15[1]); t15[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t15[3]); }
		res = t15;
		return res;
	}
	if ((x2) == (4u32)) {
		let t16: R<2> = R([x1i[0], x1i[1]]);
		let t17: u64 = x1b as usize as u64;
		let t18 = R([vdupq_n_u32(t17 as u32); 2]);
		let t19 = R([vdupq_n_u32((t17 >> 32) as u32); 2]);
		let t20: R<2> = R([vaddq_u32(t18[0], t16[0]), vaddq_u32(t18[1], t16[1])]);
		let t21: R<2> = R([vcltq_u32(t20[0], t18[0]), vcltq_u32(t20[1], t18[1])]);
		let t22: R<4> = R([t20[0], t20[1], vadcq_u32(t19[0], vdupq_n_u32(0), t21[0]), vadcq_u32(t19[1], vdupq_n_u32(0), t21[1])]);
		let t23: R<2> = R([vaddq_u32(x0[0], t22[0]), vaddq_u32(x0[1], t22[1])]);
		let t24: R<2> = R([vcltq_u32(t23[0], x0[0]), vcltq_u32(t23[1], x0[1])]);
		let t25: R<4> = R([t23[0], t23[1], vadcq_u32(x0[2], t22[2], t24[0]), vadcq_u32(x0[3], t22[3], t24[1])]);
		let t26 = words2(R([t25[0], t25[1]]));
		let t27 = words2(R([t25[2], t25[3]]));
		let t28 = bits(&live);
		let t29 = t28.trailing_zeros() as usize % 8;
		let t30: [usize; 8] = if t28 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t28 >> 0 & 1 != 0 { 0 } else { t29 }; ((t27[j] as u64) << 32 | t26[j] as u64) as usize }, { let j = if t28 >> 1 & 1 != 0 { 1 } else { t29 }; ((t27[j] as u64) << 32 | t26[j] as u64) as usize }, { let j = if t28 >> 2 & 1 != 0 { 2 } else { t29 }; ((t27[j] as u64) << 32 | t26[j] as u64) as usize }, { let j = if t28 >> 3 & 1 != 0 { 3 } else { t29 }; ((t27[j] as u64) << 32 | t26[j] as u64) as usize }, { let j = if t28 >> 4 & 1 != 0 { 4 } else { t29 }; ((t27[j] as u64) << 32 | t26[j] as u64) as usize }, { let j = if t28 >> 5 & 1 != 0 { 5 } else { t29 }; ((t27[j] as u64) << 32 | t26[j] as u64) as usize }, { let j = if t28 >> 6 & 1 != 0 { 6 } else { t29 }; ((t27[j] as u64) << 32 | t26[j] as u64) as usize }, { let j = if t28 >> 7 & 1 != 0 { 7 } else { t29 }; ((t27[j] as u64) << 32 | t26[j] as u64) as usize }] };
		let mut t31 = Z2;
		t31[0] = vsetq_lane_u32::<0>((t30[0] as *const u32).read_unaligned() as u32, t31[0]);
		t31[0] = vsetq_lane_u32::<1>((t30[1] as *const u32).read_unaligned() as u32, t31[0]);
		t31[0] = vsetq_lane_u32::<2>((t30[2] as *const u32).read_unaligned() as u32, t31[0]);
		t31[0] = vsetq_lane_u32::<3>((t30[3] as *const u32).read_unaligned() as u32, t31[0]);
		t31[1] = vsetq_lane_u32::<0>((t30[4] as *const u32).read_unaligned() as u32, t31[1]);
		t31[1] = vsetq_lane_u32::<1>((t30[5] as *const u32).read_unaligned() as u32, t31[1]);
		t31[1] = vsetq_lane_u32::<2>((t30[6] as *const u32).read_unaligned() as u32, t31[1]);
		t31[1] = vsetq_lane_u32::<3>((t30[7] as *const u32).read_unaligned() as u32, t31[1]);
		res = R([t31[0], t31[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
		return res;
	}
	if ((x2) == (2u32)) {
		let t32: R<2> = R([x1i[0], x1i[1]]);
		let t33: u64 = x1b as usize as u64;
		let t34 = R([vdupq_n_u32(t33 as u32); 2]);
		let t35 = R([vdupq_n_u32((t33 >> 32) as u32); 2]);
		let t36: R<2> = R([vaddq_u32(t34[0], t32[0]), vaddq_u32(t34[1], t32[1])]);
		let t37: R<2> = R([vcltq_u32(t36[0], t34[0]), vcltq_u32(t36[1], t34[1])]);
		let t38: R<4> = R([t36[0], t36[1], vadcq_u32(t35[0], vdupq_n_u32(0), t37[0]), vadcq_u32(t35[1], vdupq_n_u32(0), t37[1])]);
		let t39: R<2> = R([vaddq_u32(x0[0], t38[0]), vaddq_u32(x0[1], t38[1])]);
		let t40: R<2> = R([vcltq_u32(t39[0], x0[0]), vcltq_u32(t39[1], x0[1])]);
		let t41: R<4> = R([t39[0], t39[1], vadcq_u32(x0[2], t38[2], t40[0]), vadcq_u32(x0[3], t38[3], t40[1])]);
		let t42 = words2(R([t41[0], t41[1]]));
		let t43 = words2(R([t41[2], t41[3]]));
		let t44 = bits(&live);
		let t45 = t44.trailing_zeros() as usize % 8;
		let t46: [usize; 8] = if t44 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t44 >> 0 & 1 != 0 { 0 } else { t45 }; ((t43[j] as u64) << 32 | t42[j] as u64) as usize }, { let j = if t44 >> 1 & 1 != 0 { 1 } else { t45 }; ((t43[j] as u64) << 32 | t42[j] as u64) as usize }, { let j = if t44 >> 2 & 1 != 0 { 2 } else { t45 }; ((t43[j] as u64) << 32 | t42[j] as u64) as usize }, { let j = if t44 >> 3 & 1 != 0 { 3 } else { t45 }; ((t43[j] as u64) << 32 | t42[j] as u64) as usize }, { let j = if t44 >> 4 & 1 != 0 { 4 } else { t45 }; ((t43[j] as u64) << 32 | t42[j] as u64) as usize }, { let j = if t44 >> 5 & 1 != 0 { 5 } else { t45 }; ((t43[j] as u64) << 32 | t42[j] as u64) as usize }, { let j = if t44 >> 6 & 1 != 0 { 6 } else { t45 }; ((t43[j] as u64) << 32 | t42[j] as u64) as usize }, { let j = if t44 >> 7 & 1 != 0 { 7 } else { t45 }; ((t43[j] as u64) << 32 | t42[j] as u64) as usize }] };
		let mut t47 = Z2;
		t47[0] = vsetq_lane_u32::<0>((t46[0] as *const u16).read_unaligned() as u32, t47[0]);
		t47[0] = vsetq_lane_u32::<1>((t46[1] as *const u16).read_unaligned() as u32, t47[0]);
		t47[0] = vsetq_lane_u32::<2>((t46[2] as *const u16).read_unaligned() as u32, t47[0]);
		t47[0] = vsetq_lane_u32::<3>((t46[3] as *const u16).read_unaligned() as u32, t47[0]);
		t47[1] = vsetq_lane_u32::<0>((t46[4] as *const u16).read_unaligned() as u32, t47[1]);
		t47[1] = vsetq_lane_u32::<1>((t46[5] as *const u16).read_unaligned() as u32, t47[1]);
		t47[1] = vsetq_lane_u32::<2>((t46[6] as *const u16).read_unaligned() as u32, t47[1]);
		t47[1] = vsetq_lane_u32::<3>((t46[7] as *const u16).read_unaligned() as u32, t47[1]);
		res = R([t47[0], t47[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
		return res;
	}
	if ((x2) == (1u32)) {
		let t48: R<2> = R([x1i[0], x1i[1]]);
		let t49: u64 = x1b as usize as u64;
		let t50 = R([vdupq_n_u32(t49 as u32); 2]);
		let t51 = R([vdupq_n_u32((t49 >> 32) as u32); 2]);
		let t52: R<2> = R([vaddq_u32(t50[0], t48[0]), vaddq_u32(t50[1], t48[1])]);
		let t53: R<2> = R([vcltq_u32(t52[0], t50[0]), vcltq_u32(t52[1], t50[1])]);
		let t54: R<4> = R([t52[0], t52[1], vadcq_u32(t51[0], vdupq_n_u32(0), t53[0]), vadcq_u32(t51[1], vdupq_n_u32(0), t53[1])]);
		let t55: R<2> = R([vaddq_u32(x0[0], t54[0]), vaddq_u32(x0[1], t54[1])]);
		let t56: R<2> = R([vcltq_u32(t55[0], x0[0]), vcltq_u32(t55[1], x0[1])]);
		let t57: R<4> = R([t55[0], t55[1], vadcq_u32(x0[2], t54[2], t56[0]), vadcq_u32(x0[3], t54[3], t56[1])]);
		let t58 = words2(R([t57[0], t57[1]]));
		let t59 = words2(R([t57[2], t57[3]]));
		let t60 = bits(&live);
		let t61 = t60.trailing_zeros() as usize % 8;
		let t62: [usize; 8] = if t60 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t60 >> 0 & 1 != 0 { 0 } else { t61 }; ((t59[j] as u64) << 32 | t58[j] as u64) as usize }, { let j = if t60 >> 1 & 1 != 0 { 1 } else { t61 }; ((t59[j] as u64) << 32 | t58[j] as u64) as usize }, { let j = if t60 >> 2 & 1 != 0 { 2 } else { t61 }; ((t59[j] as u64) << 32 | t58[j] as u64) as usize }, { let j = if t60 >> 3 & 1 != 0 { 3 } else { t61 }; ((t59[j] as u64) << 32 | t58[j] as u64) as usize }, { let j = if t60 >> 4 & 1 != 0 { 4 } else { t61 }; ((t59[j] as u64) << 32 | t58[j] as u64) as usize }, { let j = if t60 >> 5 & 1 != 0 { 5 } else { t61 }; ((t59[j] as u64) << 32 | t58[j] as u64) as usize }, { let j = if t60 >> 6 & 1 != 0 { 6 } else { t61 }; ((t59[j] as u64) << 32 | t58[j] as u64) as usize }, { let j = if t60 >> 7 & 1 != 0 { 7 } else { t61 }; ((t59[j] as u64) << 32 | t58[j] as u64) as usize }] };
		let mut t63 = Z2;
		t63[0] = vsetq_lane_u32::<0>((t62[0] as *const u8).read_unaligned() as u32, t63[0]);
		t63[0] = vsetq_lane_u32::<1>((t62[1] as *const u8).read_unaligned() as u32, t63[0]);
		t63[0] = vsetq_lane_u32::<2>((t62[2] as *const u8).read_unaligned() as u32, t63[0]);
		t63[0] = vsetq_lane_u32::<3>((t62[3] as *const u8).read_unaligned() as u32, t63[0]);
		t63[1] = vsetq_lane_u32::<0>((t62[4] as *const u8).read_unaligned() as u32, t63[1]);
		t63[1] = vsetq_lane_u32::<1>((t62[5] as *const u8).read_unaligned() as u32, t63[1]);
		t63[1] = vsetq_lane_u32::<2>((t62[6] as *const u8).read_unaligned() as u32, t63[1]);
		t63[1] = vsetq_lane_u32::<3>((t62[7] as *const u8).read_unaligned() as u32, t63[1]);
		res = R([t63[0], t63[1], vdupq_n_u32(0), vdupq_n_u32(0)]);
		return res;
	}
	let t64: R<2> = R([x1i[0], x1i[1]]);
	let t65: u64 = x1b as usize as u64;
	let t66 = R([vdupq_n_u32(t65 as u32); 2]);
	let t67 = R([vdupq_n_u32((t65 >> 32) as u32); 2]);
	let t68: R<2> = R([vaddq_u32(t66[0], t64[0]), vaddq_u32(t66[1], t64[1])]);
	let t69: R<2> = R([vcltq_u32(t68[0], t66[0]), vcltq_u32(t68[1], t66[1])]);
	let t70: R<4> = R([t68[0], t68[1], vadcq_u32(t67[0], vdupq_n_u32(0), t69[0]), vadcq_u32(t67[1], vdupq_n_u32(0), t69[1])]);
	let t71: R<2> = R([vaddq_u32(x0[0], t70[0]), vaddq_u32(x0[1], t70[1])]);
	let t72: R<2> = R([vcltq_u32(t71[0], x0[0]), vcltq_u32(t71[1], x0[1])]);
	let t73: R<4> = R([t71[0], t71[1], vadcq_u32(x0[2], t70[2], t72[0]), vadcq_u32(x0[3], t70[3], t72[1])]);
	let t74: R<2> = R([x1i[0], x1i[1]]);
	let t75: u64 = x1b as usize as u64;
	let t76 = R([vdupq_n_u32(t75 as u32); 2]);
	let t77 = R([vdupq_n_u32((t75 >> 32) as u32); 2]);
	let t78: R<2> = R([vaddq_u32(t76[0], t74[0]), vaddq_u32(t76[1], t74[1])]);
	let t79: R<2> = R([vcltq_u32(t78[0], t76[0]), vcltq_u32(t78[1], t76[1])]);
	let t80: R<4> = R([t78[0], t78[1], vadcq_u32(t77[0], vdupq_n_u32(0), t79[0]), vadcq_u32(t77[1], vdupq_n_u32(0), t79[1])]);
	let t81: R<2> = R([vaddq_u32(x0[0], t80[0]), vaddq_u32(x0[1], t80[1])]);
	let t82: R<2> = R([vcltq_u32(t81[0], x0[0]), vcltq_u32(t81[1], x0[1])]);
	let t83: R<4> = R([t81[0], t81[1], vadcq_u32(x0[2], t80[2], t82[0]), vadcq_u32(x0[3], t80[3], t82[1])]);
	let t84 = R([vdupq_n_u32(7u32); 2]);
	let t85: R<2> = R([vandq_u32(t83[0], t84[0]), vandq_u32(t83[1], t84[1])]);
	let t86: R<2> = R([vcltq_u32(t73[0], t85[0]), vcltq_u32(t73[1], t85[1])]);
	x3 = R([vsubq_u32(t73[0], t85[0]), vsubq_u32(t73[1], t85[1]), vsbcq_u32(t73[2], vdupq_n_u32(0), t86[0]), vsbcq_u32(t73[3], vdupq_n_u32(0), t86[1])]);
	let t87 = words2(R([x3[0], x3[1]]));
	let t88 = words2(R([x3[2], x3[3]]));
	let t89 = bits(&live);
	let t90 = t89.trailing_zeros() as usize % 8;
	let t91: [usize; 8] = if t89 == 0 { [NO_LANE.as_ptr() as usize; 8] } else { [{ let j = if t89 >> 0 & 1 != 0 { 0 } else { t90 }; ((t88[j] as u64) << 32 | t87[j] as u64) as usize }, { let j = if t89 >> 1 & 1 != 0 { 1 } else { t90 }; ((t88[j] as u64) << 32 | t87[j] as u64) as usize }, { let j = if t89 >> 2 & 1 != 0 { 2 } else { t90 }; ((t88[j] as u64) << 32 | t87[j] as u64) as usize }, { let j = if t89 >> 3 & 1 != 0 { 3 } else { t90 }; ((t88[j] as u64) << 32 | t87[j] as u64) as usize }, { let j = if t89 >> 4 & 1 != 0 { 4 } else { t90 }; ((t88[j] as u64) << 32 | t87[j] as u64) as usize }, { let j = if t89 >> 5 & 1 != 0 { 5 } else { t90 }; ((t88[j] as u64) << 32 | t87[j] as u64) as usize }, { let j = if t89 >> 6 & 1 != 0 { 6 } else { t90 }; ((t88[j] as u64) << 32 | t87[j] as u64) as usize }, { let j = if t89 >> 7 & 1 != 0 { 7 } else { t90 }; ((t88[j] as u64) << 32 | t87[j] as u64) as usize }] };
	let t92: R<2> = R([x1i[0], x1i[1]]);
	let t93: u64 = x1b as usize as u64;
	let t94 = R([vdupq_n_u32(t93 as u32); 2]);
	let t95 = R([vdupq_n_u32((t93 >> 32) as u32); 2]);
	let t96: R<2> = R([vaddq_u32(t94[0], t92[0]), vaddq_u32(t94[1], t92[1])]);
	let t97: R<2> = R([vcltq_u32(t96[0], t94[0]), vcltq_u32(t96[1], t94[1])]);
	let t98: R<4> = R([t96[0], t96[1], vadcq_u32(t95[0], vdupq_n_u32(0), t97[0]), vadcq_u32(t95[1], vdupq_n_u32(0), t97[1])]);
	let t99: R<2> = R([vaddq_u32(x0[0], t98[0]), vaddq_u32(x0[1], t98[1])]);
	let t100: R<2> = R([vcltq_u32(t99[0], x0[0]), vcltq_u32(t99[1], x0[1])]);
	let t101: R<4> = R([t99[0], t99[1], vadcq_u32(x0[2], t98[2], t100[0]), vadcq_u32(x0[3], t98[3], t100[1])]);
	let t102: R<2> = R([vandq_u32(t101[0], t84[0]), vandq_u32(t101[1], t84[1])]);
	let t103 = R([vdupq_n_u32(8u32); 2]);
	x4 = R([vmulq_u32(t102[0], t103[0]), vmulq_u32(t102[1], t103[1])]);
	let mut t104 = Z4;
	{ let v = (t91[0] as *const u64).read_unaligned(); t104[0] = vsetq_lane_u32::<0>(v as u32, t104[0]); t104[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t104[2]); }
	{ let v = (t91[1] as *const u64).read_unaligned(); t104[0] = vsetq_lane_u32::<1>(v as u32, t104[0]); t104[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t104[2]); }
	{ let v = (t91[2] as *const u64).read_unaligned(); t104[0] = vsetq_lane_u32::<2>(v as u32, t104[0]); t104[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t104[2]); }
	{ let v = (t91[3] as *const u64).read_unaligned(); t104[0] = vsetq_lane_u32::<3>(v as u32, t104[0]); t104[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t104[2]); }
	{ let v = (t91[4] as *const u64).read_unaligned(); t104[1] = vsetq_lane_u32::<0>(v as u32, t104[1]); t104[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t104[3]); }
	{ let v = (t91[5] as *const u64).read_unaligned(); t104[1] = vsetq_lane_u32::<1>(v as u32, t104[1]); t104[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t104[3]); }
	{ let v = (t91[6] as *const u64).read_unaligned(); t104[1] = vsetq_lane_u32::<2>(v as u32, t104[1]); t104[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t104[3]); }
	{ let v = (t91[7] as *const u64).read_unaligned(); t104[1] = vsetq_lane_u32::<3>(v as u32, t104[1]); t104[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t104[3]); }
	let t105: R<2> = R([x4[0], x4[1]]);
	let t106: R<2> = R([vandq_u32(t105[0], vdupq_n_u32(63)), vandq_u32(t105[1], vdupq_n_u32(63))]);
	x5 = R([vorrq_u32(vshlq_u32(t104[0], vnegq_s32(vreinterpretq_s32_u32(t106[0]))), vshlq_u32(t104[2], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t106[0])))), vorrq_u32(vshlq_u32(t104[1], vnegq_s32(vreinterpretq_s32_u32(t106[1]))), vshlq_u32(t104[3], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t106[1])))), vshlq_u32(t104[2], vnegq_s32(vreinterpretq_s32_u32(t106[0]))), vshlq_u32(t104[3], vnegq_s32(vreinterpretq_s32_u32(t106[1])))]);
	let t107 = Z2;
	let t108: R<2> = R([vcneq_u32(x4[0], t107[0]), vcneq_u32(x4[1], t107[1])]);
	let t109 = R([vdupq_n_u32(x2.wrapping_mul(8u32)); 2]);
	let t110: R<2> = R([vaddq_u32(x4[0], t109[0]), vaddq_u32(x4[1], t109[1])]);
	let t111 = R([vdupq_n_u32(64u32); 2]);
	let t112: R<2> = R([vcgtq_u32(t110[0], t111[0]), vcgtq_u32(t110[1], t111[1])]);
	let t113: R<2> = R([vandq_u32(t108[0], t112[0]), vandq_u32(t108[1], t112[1])]);
	let mut t114 = Z4;
	let t115: R<2> = R([vandq_u32(live[0], t113[0]), vandq_u32(live[1], t113[1])]);
	let t116: R<2> = R([vbicq_u32(live[0], t113[0]), vbicq_u32(live[1], t113[1])]);
	{
		let t117: u64 = 1u64.wrapping_mul(8u64);
		let t118 = R([vdupq_n_u32(t117 as u32); 2]);
		let t119 = R([vdupq_n_u32((t117 >> 32) as u32); 2]);
		let t120: R<2> = R([vaddq_u32(x3[0], t118[0]), vaddq_u32(x3[1], t118[1])]);
		let t121: R<2> = R([vcltq_u32(t120[0], x3[0]), vcltq_u32(t120[1], x3[1])]);
		let t122: R<4> = R([t120[0], t120[1], vadcq_u32(x3[2], t119[0], t121[0]), vadcq_u32(x3[3], t119[1], t121[1])]);
		let t123: [usize; 8] = core::array::from_fn(|j| t91[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let mut t124 = Z4;
		{ let v = (t123[0] as *const u64).read_unaligned(); t124[0] = vsetq_lane_u32::<0>(v as u32, t124[0]); t124[2] = vsetq_lane_u32::<0>((v >> 32) as u32, t124[2]); }
		{ let v = (t123[1] as *const u64).read_unaligned(); t124[0] = vsetq_lane_u32::<1>(v as u32, t124[0]); t124[2] = vsetq_lane_u32::<1>((v >> 32) as u32, t124[2]); }
		{ let v = (t123[2] as *const u64).read_unaligned(); t124[0] = vsetq_lane_u32::<2>(v as u32, t124[0]); t124[2] = vsetq_lane_u32::<2>((v >> 32) as u32, t124[2]); }
		{ let v = (t123[3] as *const u64).read_unaligned(); t124[0] = vsetq_lane_u32::<3>(v as u32, t124[0]); t124[2] = vsetq_lane_u32::<3>((v >> 32) as u32, t124[2]); }
		{ let v = (t123[4] as *const u64).read_unaligned(); t124[1] = vsetq_lane_u32::<0>(v as u32, t124[1]); t124[3] = vsetq_lane_u32::<0>((v >> 32) as u32, t124[3]); }
		{ let v = (t123[5] as *const u64).read_unaligned(); t124[1] = vsetq_lane_u32::<1>(v as u32, t124[1]); t124[3] = vsetq_lane_u32::<1>((v >> 32) as u32, t124[3]); }
		{ let v = (t123[6] as *const u64).read_unaligned(); t124[1] = vsetq_lane_u32::<2>(v as u32, t124[1]); t124[3] = vsetq_lane_u32::<2>((v >> 32) as u32, t124[3]); }
		{ let v = (t123[7] as *const u64).read_unaligned(); t124[1] = vsetq_lane_u32::<3>(v as u32, t124[1]); t124[3] = vsetq_lane_u32::<3>((v >> 32) as u32, t124[3]); }
		let t125: R<2> = R([vsubq_u32(t111[0], x4[0]), vsubq_u32(t111[1], x4[1])]);
		let t126: R<2> = R([t125[0], t125[1]]);
		let t127: R<2> = R([vandq_u32(t126[0], vdupq_n_u32(63)), vandq_u32(t126[1], vdupq_n_u32(63))]);
		let t128: R<4> = R([vshlq_u32(t124[0], vreinterpretq_s32_u32(t127[0])), vshlq_u32(t124[1], vreinterpretq_s32_u32(t127[1])), vorrq_u32(vshlq_u32(t124[2], vreinterpretq_s32_u32(t127[0])), vshlq_u32(t124[0], vsubq_s32(vreinterpretq_s32_u32(t127[0]), vdupq_n_s32(32)))), vorrq_u32(vshlq_u32(t124[3], vreinterpretq_s32_u32(t127[1])), vshlq_u32(t124[1], vsubq_s32(vreinterpretq_s32_u32(t127[1]), vdupq_n_s32(32))))]);
		let t129: R<4> = R([vorrq_u32(x5[0], t128[0]), vorrq_u32(x5[1], t128[1]), vorrq_u32(x5[2], t128[2]), vorrq_u32(x5[3], t128[3])]);
		t114 = R([vbslq_u32(t115[0], t129[0], t114[0]), vbslq_u32(t115[1], t129[1], t114[1]), vbslq_u32(t115[0], t129[2], t114[2]), vbslq_u32(t115[1], t129[3], t114[3])]);
	}
	{
		t114 = R([vbslq_u32(t116[0], x5[0], t114[0]), vbslq_u32(t116[1], x5[1], t114[1]), vbslq_u32(t116[0], x5[2], t114[2]), vbslq_u32(t116[1], x5[3], t114[3])]);
	}
	res = t114;
	return res;
}

/// `ukl_mask64`.
#[inline(always)]
unsafe fn b45_s_p(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u64 {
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
unsafe fn b45_s_f(l: &Launch, lid0: u32, x0: u32) -> u64 {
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

/// The group `l.group`'s threads, 8 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn label_leaves_w8(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let x3: *const u8 = *argv.add(3);
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let x6: u32 = (*argv.add(6) as *const u32).read_unaligned();
	let mut t1525: bool = !arg5.is_null();
	if t1525 {
		let mut t1526: bool = l.group[0] >= (arg5.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t1526 {
			t1526 = l.group[1] >= (arg5.wrapping_add((x6.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t1527: bool = t1526;
		if !t1527 {
			t1527 = l.group[2] >= (arg5.wrapping_add((x6.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t1525 = t1527;
	}
	if t1525 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 8 <= n {
		let mut live = R([vdupq_n_u32(u32::MAX); 2]);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2sr4g_p(l, lid0, R([vdupq_n_u32(u32::MAX); 2]), arg0, arg1, arg2, x3, arg4);
		}
		lid0 += 8;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t1528: R<2> = R([vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[0].as_ptr())), vdupq_n_u32(n)), vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[1].as_ptr())), vdupq_n_u32(n))]);
		let mut live = t1528;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2sr4g_p(l, lid0, live, arg0, arg1, arg2, x3, arg4);
		}
	}
}
