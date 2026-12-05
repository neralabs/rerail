//! `label_parents` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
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

/// The program's constant memory, which its `__constant` variables are.
static DATA: [u8; 4133] = [16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 110, 111, 100, 101, 67, 111, 117, 110, 116, 44, 119, 111, 114, 100, 115, 44, 114, 101, 115, 117, 108, 116, 65, 114, 101, 110, 97, 44, 116, 97, 115, 107, 67, 111, 117, 110, 116, 44, 105, 116, 101, 109, 67, 111, 117, 110, 116, 44, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 44, 114, 111, 117, 110, 100, 44, 102, 105, 110, 105, 115, 104, 44, 114, 101, 99, 117, 114, 115, 105, 118, 101, 44, 108, 97, 115, 116, 76, 101, 118, 101, 108, 44, 102, 105, 108, 101, 67, 111, 117, 110, 116, 44, 115, 116, 101, 112, 115, 44, 112, 114, 111, 102, 105, 108, 101, 44, 113, 117, 101, 117, 101, 44, 98, 117, 100, 103, 101, 116, 44, 108, 97, 110, 101, 115, 44, 102, 114, 97, 109, 101, 115, 0, 0, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 32, 43, 32, 108, 97, 98, 101, 108, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 115, 99, 114, 97, 116, 99, 104, 44, 32, 34, 91, 114, 111, 119, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 108, 97, 103, 115, 44, 32, 34, 91, 54, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 79, 112, 44, 32, 111, 112, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 99, 111, 117, 110, 116, 115, 44, 32, 34, 91, 115, 108, 111, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 110, 111, 100, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 83, 116, 97, 116, 117, 115, 44, 32, 115, 116, 97, 116, 117, 115, 101, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 115, 107, 67, 111, 117, 110, 116, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 105, 100, 44, 0, 0, 0, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 108, 97, 103, 115, 44, 32, 34, 91, 54, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 105, 100, 44, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 32, 43, 32, 108, 97, 98, 101, 108, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 77, 105, 99, 114, 111, 80, 97, 115, 115, 44, 32, 112, 97, 115, 115, 101, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 111, 114, 100, 115, 44, 32, 34, 91, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 105, 116, 101, 109, 115, 44, 32, 34, 91, 114, 111, 111, 116, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 115, 99, 114, 97, 116, 99, 104, 44, 32, 34, 91, 114, 111, 119, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 108, 97, 103, 115, 44, 32, 34, 91, 54, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 101, 120, 116, 115, 44, 32, 34, 91, 116, 101, 120, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 99, 111, 117, 110, 116, 115, 44, 32, 34, 91, 115, 108, 111, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 110, 111, 100, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 77, 105, 99, 114, 111, 70, 114, 97, 109, 101, 44, 32, 115, 116, 97, 99, 107, 115, 44, 32, 34, 91, 116, 104, 114, 101, 97, 100, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 102, 114, 97, 109, 101, 115, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 113, 115, 108, 111, 116, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 113, 117, 101, 117, 101, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 113, 99, 111, 110, 116, 114, 111, 108, 44, 32, 34, 91, 53, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 113, 105, 116, 101, 109, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 113, 117, 101, 117, 101, 32, 42, 32, 50, 48, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 115, 116, 97, 116, 115, 44, 32, 34, 91, 51, 32, 42, 32, 112, 97, 115, 115, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 105, 100, 44, 32, 44, 32, 71, 83, 90, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 103, 114, 105, 100, 44, 32, 44, 32, 76, 65, 78, 69, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 97, 110, 101, 44, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 32, 43, 32, 108, 97, 98, 101, 108, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 77, 105, 99, 114, 111, 80, 97, 115, 115, 44, 32, 112, 97, 115, 115, 101, 115, 44, 32, 34, 91, 112, 97, 115, 115, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 111, 114, 100, 115, 44, 32, 34, 91, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 105, 116, 101, 109, 115, 44, 32, 34, 91, 114, 111, 111, 116, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 115, 99, 114, 97, 116, 99, 104, 44, 32, 34, 91, 114, 111, 119, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 108, 97, 103, 115, 44, 32, 34, 91, 54, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 101, 120, 116, 115, 44, 32, 34, 91, 116, 101, 120, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 99, 111, 117, 110, 116, 115, 44, 32, 34, 91, 115, 108, 111, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 110, 111, 100, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 71, 114, 111, 117, 112, 76, 101, 118, 101, 108, 44, 32, 108, 101, 118, 101, 108, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 79, 112, 44, 32, 111, 112, 115, 44, 32, 34, 91, 111, 112, 115, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 77, 105, 99, 114, 111, 70, 114, 97, 109, 101, 44, 32, 115, 116, 97, 99, 107, 115, 44, 32, 34, 91, 116, 104, 114, 101, 97, 100, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 102, 114, 97, 109, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 83, 72, 65, 82, 69, 68, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 99, 104, 97, 110, 103, 101, 100, 44, 32, 49, 44, 32, 84, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 105, 108, 101, 44, 32, 44, 32, 76, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 97, 110, 101, 44, 32, 44, 32, 76, 83, 90, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 105, 100, 116, 104, 44, 32, 44, 32, 76, 65, 78, 69, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 115, 105, 109, 100, 76, 97, 110, 101, 44, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 32, 43, 32, 108, 97, 98, 101, 108, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 82, 111, 111, 116, 80, 97, 115, 115, 44, 32, 112, 97, 115, 115, 101, 115, 44, 32, 34, 91, 112, 97, 115, 115, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 111, 114, 100, 115, 44, 32, 34, 91, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 82, 111, 111, 116, 73, 116, 101, 109, 44, 32, 105, 116, 101, 109, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 105, 116, 101, 109, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 101, 120, 116, 115, 44, 32, 34, 91, 116, 101, 120, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 114, 101, 99, 111, 114, 100, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 32, 42, 32, 50, 48, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 99, 117, 114, 115, 111, 114, 44, 32, 34, 91, 50, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 97, 105, 108, 117, 114, 101, 115, 44, 32, 34, 91, 112, 97, 115, 115, 101, 115, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 82, 111, 111, 116, 70, 114, 97, 109, 101, 44, 32, 115, 116, 97, 99, 107, 115, 44, 32, 34, 91, 116, 104, 114, 101, 97, 100, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 102, 114, 97, 109, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 105, 100, 44, 32, 44, 32, 71, 83, 90, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 103, 114, 105, 100, 44, 0, 0, 0, 0, 0, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 101, 115, 116, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 101, 97, 118, 101, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 32, 42, 32, 115, 104, 97, 112, 101, 46, 114, 101, 99, 117, 114, 115, 105, 118, 101, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 105, 100, 44, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 112, 97, 114, 101, 110, 116, 115, 44, 32, 34, 91, 51, 50, 32, 42, 32, 115, 104, 97, 112, 101, 46, 114, 101, 99, 117, 114, 115, 105, 118, 101, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 83, 72, 65, 82, 69, 68, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 117, 112, 44, 32, 50, 48, 52, 56, 44, 32, 83, 72, 65, 82, 69, 68, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 115, 44, 32, 50, 53, 55, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 103, 105, 100, 44, 32, 44, 32, 84, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 98, 108, 111, 99, 107, 44, 32, 44, 32, 76, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 97, 110, 101, 44, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 32, 43, 32, 108, 97, 98, 101, 108, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 70, 111, 114, 109, 117, 108, 97, 44, 32, 102, 111, 114, 109, 117, 108, 97, 115, 44, 32, 34, 91, 102, 111, 114, 109, 117, 108, 97, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 111, 114, 100, 115, 44, 32, 34, 91, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 114, 111, 111, 116, 115, 44, 32, 34, 91, 114, 117, 108, 101, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 115, 99, 114, 97, 116, 99, 104, 44, 32, 34, 91, 102, 111, 114, 109, 117, 108, 97, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 113, 117, 101, 117, 101, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 101, 97, 118, 101, 115, 44, 32, 34, 91, 108, 101, 97, 118, 101, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 114, 101, 99, 117, 114, 115, 105, 118, 101, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 112, 114, 111, 103, 114, 97, 109, 44, 32, 34, 91, 112, 114, 111, 103, 114, 97, 109, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 70, 111, 114, 109, 117, 108, 97, 84, 97, 114, 103, 101, 116, 44, 32, 116, 97, 114, 103, 101, 116, 115, 44, 32, 34, 91, 116, 97, 114, 103, 101, 116, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 97, 98, 101, 108, 83, 99, 114, 97, 116, 99, 104, 44, 32, 34, 91, 114, 111, 119, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 114, 117, 108, 101, 115, 44, 32, 34, 91, 114, 117, 108, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 101, 120, 116, 115, 44, 32, 34, 91, 116, 101, 120, 116, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 108, 97, 103, 115, 44, 32, 34, 91, 52, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 112, 97, 114, 101, 110, 116, 115, 44, 32, 34, 91, 51, 50, 32, 42, 32, 115, 104, 97, 112, 101, 46, 114, 101, 99, 117, 114, 115, 105, 118, 101, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 112, 104, 97, 115, 101, 113, 117, 101, 117, 101, 44, 32, 34, 91, 54, 32, 43, 32, 51, 32, 42, 32, 102, 111, 114, 109, 117, 108, 97, 115, 32, 43, 32, 99, 97, 112, 97, 99, 105, 116, 121, 93, 34, 44, 32, 83, 72, 65, 82, 69, 68, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 112, 97, 114, 116, 44, 32, 54, 52, 44, 32, 83, 72, 65, 82, 69, 68, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 111, 111, 107, 44, 32, 50, 44, 32, 76, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 97, 110, 101, 44, 0];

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

/// `label_parents_inner`.
#[inline(always)]
unsafe fn b0_r0r1sr3r6o6gsi_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, x2: *const u8, arg3: *const u8, arg6: *const u8, arg6_x5: *const u8, x7: u32, x8: u32, phase: u32, st: *mut u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x2.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x10, mut x11, mut x12, mut x14, mut x15, mut x16, mut x17, mut x18] = [Z8; 8];
	let mut live = k;
	if phase > 0 {
		live = (st as *const R<8>).read_unaligned();
		if !any(&live) { return; }
	}
	if phase == 0 {
		'phase: {
			if ((a0) == (0u32)) {
				live = Z8;
				break 'phase;
			}
			x9 = gid0;
			let t0 = Z8;
			x10 = t0;
			x11 = splat(a0);
			let mut t1 = live;
			loop {
				let t2 = bits(&t1);
				if t2.count_ones() <= 2 {
					let mut t3 = t2;
					while t3 != 0 {
						let j = t3.trailing_zeros() as usize;
						t3 &= t3 - 1;
						let mut x9_j: u32 = x9.wrapping_add(j as u32);
						let t4 = words8(x10);
						let mut x10_j: u32 = t4[j];
						let t5 = words8(x11);
						let mut x11_j: u32 = t5[j];
						let t6 = words8(x12);
						let mut x12_j: u32 = t6[j];
						loop {
							if !(x11_j.wrapping_sub(x10_j) > 1u32) { break; }
							x12_j = x10_j.wrapping_add(x11_j).checked_div(2u32).unwrap_or(0);
							if (((((arg0.wrapping_add((((x12_j) as u64)).wrapping_mul(136u64) as usize).wrapping_add(8usize) as *const u32).read_unaligned()).checked_div(32u32).unwrap_or(0)).wrapping_add((2u32).wrapping_mul(x12_j))) <= (x9_j)) {
								x10_j = x12_j;
							} else {
								x11_j = x12_j;
							}
						}
						let mut t7 = words8(x10);
						t7[j] = x10_j as u32;
						x10 = regs8(t7);
						let mut t8 = words8(x11);
						t8[j] = x11_j as u32;
						x11 = regs8(t8);
						let mut t9 = words8(x12);
						t9[j] = x12_j as u32;
						x12 = regs8(t9);
					}
					break;
				}
				// Lanes part: each its own rounds.
				let t10 = x11 - x10;
				let t11 = splat(1u32);
				let t12 = cgt_r(t10, t11);
				t1 = t1 & t12;
				if !any(&t1) { break; }
				let t13 = x10 + x11;
				x12 = R(core::array::from_fn(|r| vshlq_u32(t13[r], vdupq_n_s32(-1))));
				let t14 = ix_on(t1, x12);
				let t15 = ld_u32(arg0.wrapping_add(8u64 as usize) as *const u8, t14, 136);
				let t16: R<8> = R(core::array::from_fn(|r| vshlq_u32(t15[r], vdupq_n_s32(-5))));
				let t17 = splat(2u32);
				let t18 = t17 * x12;
				let t19 = t16 + t18;
				let t20 = iota(x9);
				let t21 = cle_r(t19, t20);
				let t22 = t1 & t21;
				{
					x10 = bsl_r(t22, x12, x10);
				}
				let t23 = t1 & !t21;
				{
					x11 = bsl_r(t23, x12, x11);
				}
			}
			let t24 = ix_on(live, x10);
			let t25 = ld_u32(arg0.wrapping_add(8u64 as usize) as *const u8, t24, 136);
			let t26: R<8> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32(-5))));
			let t27 = splat(2u32);
			let t28 = t27 * x10;
			x14 = t26 + t28;
			let t29 = ix_on(live, x10);
			x15 = ld_u32(arg0.wrapping_add(4u64 as usize) as *const u8, t29, 136);
			let t30 = iota(x9);
			x16 = t30 - x14;
			let t31 = cge_r(t30, x14);
			let t32 = live & t31;
			let mut t33: R<8> = t31;
			if any(&t32) {
				let t34 = splat(a1);
				let t35 = clt_r(t30, t34);
				t33 = bsl_r(t32, t35, t33);
			}
			let t36 = splat(32u32);
			let t37 = x16 * t36;
			let t38 = clt_r(t37, x15);
			x17 = t33 & t38;
			let t39 = !x17;
			let mut t40 = Z8;
			let t41 = live & t39;
			let t42 = live & !t39;
			{
				t40 = bsl_r(t41, t0, t40);
			}
			{
				let t43 = x16 * t36;
				let t44 = t43 + t36;
				let t45 = cle_r(t44, x15);
				let mut t46 = Z8;
				let t47 = t42 & t45;
				let t48 = t42 & !t45;
				{
					let t49 = splat(4294967295u32);
					t46 = bsl_r(t47, t49, t46);
				}
				{
					let t50 = x16 * t36;
					let t51 = x15 - t50;
					let t52 = splat(1u32);
					let t53: R<8> = R(core::array::from_fn(|r| vshlq_u32(t52[r], vreinterpretq_s32_u32(vandq_u32(t51[r], vdupq_n_u32(31))))));
					let t54 = t53 - t52;
					t46 = bsl_r(t48, t54, t46);
				}
				t40 = bsl_r(t42, t46, t40);
			}
			x18 = t40;
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, x7.wrapping_mul(64u32), arg6, arg6_x5, 0u32, st.add(3072));
		}
		(st as *mut R<8>).write_unaligned(live);
		(st.add(256) as *mut u32).write_unaligned(x9);
		(st.add(512) as *mut R<8>).write_unaligned(x10);
		(st.add(1536) as *mut R<8>).write_unaligned(x14);
		(st.add(2048) as *mut R<8>).write_unaligned(x16);
		(st.add(2560) as *mut R<8>).write_unaligned(x18);
		(st.add(2816) as *mut u32).write_unaligned(x19);
	}
	if phase == 1 {
		x10 = (st.add(512) as *const R<8>).read_unaligned();
		x14 = (st.add(1536) as *const R<8>).read_unaligned();
		x16 = (st.add(2048) as *const R<8>).read_unaligned();
		x18 = (st.add(2560) as *const R<8>).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, x7.wrapping_mul(64u32), arg6, arg6_x5, 1u32, st.add(3072));
		}
		(st as *mut R<8>).write_unaligned(live);
	}
	if phase == 2 {
		x10 = (st.add(512) as *const R<8>).read_unaligned();
		x14 = (st.add(1536) as *const R<8>).read_unaligned();
		x16 = (st.add(2048) as *const R<8>).read_unaligned();
		x18 = (st.add(2560) as *const R<8>).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, x7.wrapping_mul(64u32), arg6, arg6_x5, 2u32, st.add(3072));
		}
		(st as *mut R<8>).write_unaligned(live);
	}
	if phase == 3 {
		x10 = (st.add(512) as *const R<8>).read_unaligned();
		x14 = (st.add(1536) as *const R<8>).read_unaligned();
		x16 = (st.add(2048) as *const R<8>).read_unaligned();
		x18 = (st.add(2560) as *const R<8>).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, x7.wrapping_mul(64u32), arg6, arg6_x5, 3u32, st.add(3072));
		}
		(st as *mut R<8>).write_unaligned(live);
	}
	if phase == 4 {
		x10 = (st.add(512) as *const R<8>).read_unaligned();
		x14 = (st.add(1536) as *const R<8>).read_unaligned();
		x16 = (st.add(2048) as *const R<8>).read_unaligned();
		x18 = (st.add(2560) as *const R<8>).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, x7.wrapping_mul(64u32), arg6, arg6_x5, 4u32, st.add(3072));
		}
		(st as *mut R<8>).write_unaligned(live);
	}
	if phase == 5 {
		x10 = (st.add(512) as *const R<8>).read_unaligned();
		x14 = (st.add(1536) as *const R<8>).read_unaligned();
		x16 = (st.add(2048) as *const R<8>).read_unaligned();
		x18 = (st.add(2560) as *const R<8>).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, x7.wrapping_mul(64u32), arg6, arg6_x5, 5u32, st.add(3072));
		}
		(st as *mut R<8>).write_unaligned(live);
	}
	if phase == 6 {
		x9 = (st.add(256) as *const u32).read_unaligned();
		x10 = (st.add(512) as *const R<8>).read_unaligned();
		x14 = (st.add(1536) as *const R<8>).read_unaligned();
		x16 = (st.add(2048) as *const R<8>).read_unaligned();
		x18 = (st.add(2560) as *const R<8>).read_unaligned();
		x19 = (st.add(2816) as *const u32).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, x7.wrapping_mul(64u32), arg6, arg6_x5, 6u32, st.add(3072));
			let t55 = iota(x9);
			let t56 = splat(a1);
			let t57 = clt_r(t55, t56);
			let t58 = live & t57;
			if any(&t58) {
				x19 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(x19 < 32u32) { break; }
					let mut t59: R<8>;
					if all(&t58) {
						let t60 = (arg6 as *const u32).add(x8.wrapping_add(x19.wrapping_mul(64u32)) as usize);
						t59 = R([vld1q_u32(t60.add(0)), vld1q_u32(t60.add(4)), vld1q_u32(t60.add(8)), vld1q_u32(t60.add(12)), vld1q_u32(t60.add(16)), vld1q_u32(t60.add(20)), vld1q_u32(t60.add(24)), vld1q_u32(t60.add(28))]);
					} else {
						let t61 = iota(x8.wrapping_add(x19.wrapping_mul(64u32)));
						let t62 = ix_on(t58, t61);
						let t63 = arg6 as *const u32;
						let mut t64 = Z8;
						let t65 = words8(t62);
						t64 = ldj_u32(|j| t63.add(t65[j] as usize) as *const u8);
						t59 = t64;
					}
					if ((x9.wrapping_mul(32u32).wrapping_add(x19)) as u64) + 31 * ((32u32) as u64) <= u32::MAX as u64 {
						let t66 = (arg1 as *mut u32).add(x9.wrapping_mul(32u32).wrapping_add(x19) as usize);
						let t67 = 32u32 as usize;
						stj_u32(t58, t59, |j| t66.add(j * t67) as *mut u8);
					} else {
						let t68: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(32u32).wrapping_add(x19)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(32u32))));
						let t69 = words8(t68);
						stj_u32(t58, t59, |j| (arg1 as *mut u32).add(t69[j] as usize) as *mut u8);
					}
					let t70 = x19;
					x19 = x19.wrapping_add(1u32);
				}
			}
		}
	}
}

/// `label_parents_inner`.
#[inline(always)]
unsafe fn b0_r0r1sr3r6o6gsi_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8, arg3: *const u8, arg6: *const u8, arg6_x5: *const u8, x7: u32, x8: u32, phase: u32, st: *mut u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x2.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x10, mut x11, mut x12, mut x14, mut x15, mut x16, mut x17, mut x18] = [Z8; 8];
	let mut live = splat(u32::MAX);
	if phase > 0 {
		live = (st as *const R<8>).read_unaligned();
		if !any(&live) { return; }
	}
	if phase == 0 {
		'phase: {
			if ((a0) == (0u32)) {
				live = Z8;
				break 'phase;
			}
			x9 = gid0;
			let t0 = Z8;
			x10 = t0;
			x11 = splat(a0);
			let mut t1 = live;
			loop {
				let t2 = bits(&t1);
				if t2.count_ones() <= 2 {
					let mut t3 = t2;
					while t3 != 0 {
						let j = t3.trailing_zeros() as usize;
						t3 &= t3 - 1;
						let mut x9_j: u32 = x9.wrapping_add(j as u32);
						let t4 = words8(x10);
						let mut x10_j: u32 = t4[j];
						let t5 = words8(x11);
						let mut x11_j: u32 = t5[j];
						let t6 = words8(x12);
						let mut x12_j: u32 = t6[j];
						loop {
							if !(x11_j.wrapping_sub(x10_j) > 1u32) { break; }
							x12_j = x10_j.wrapping_add(x11_j).checked_div(2u32).unwrap_or(0);
							if (((((arg0.wrapping_add((((x12_j) as u64)).wrapping_mul(136u64) as usize).wrapping_add(8usize) as *const u32).read_unaligned()).checked_div(32u32).unwrap_or(0)).wrapping_add((2u32).wrapping_mul(x12_j))) <= (x9_j)) {
								x10_j = x12_j;
							} else {
								x11_j = x12_j;
							}
						}
						let mut t7 = words8(x10);
						t7[j] = x10_j as u32;
						x10 = regs8(t7);
						let mut t8 = words8(x11);
						t8[j] = x11_j as u32;
						x11 = regs8(t8);
						let mut t9 = words8(x12);
						t9[j] = x12_j as u32;
						x12 = regs8(t9);
					}
					break;
				}
				// Lanes part: each its own rounds.
				let t10 = x11 - x10;
				let t11 = splat(1u32);
				let t12 = cgt_r(t10, t11);
				t1 = t1 & t12;
				if !any(&t1) { break; }
				let t13 = x10 + x11;
				x12 = R(core::array::from_fn(|r| vshlq_u32(t13[r], vdupq_n_s32(-1))));
				let t14 = ix_on(t1, x12);
				let t15 = ld_u32(arg0.wrapping_add(8u64 as usize) as *const u8, t14, 136);
				let t16: R<8> = R(core::array::from_fn(|r| vshlq_u32(t15[r], vdupq_n_s32(-5))));
				let t17 = splat(2u32);
				let t18 = t17 * x12;
				let t19 = t16 + t18;
				let t20 = iota(x9);
				let t21 = cle_r(t19, t20);
				let t22 = t1 & t21;
				{
					x10 = bsl_r(t22, x12, x10);
				}
				let t23 = t1 & !t21;
				{
					x11 = bsl_r(t23, x12, x11);
				}
			}
			let t24 = ld_u32(arg0.wrapping_add(8u64 as usize) as *const u8, x10, 136);
			let t25: R<8> = R(core::array::from_fn(|r| vshlq_u32(t24[r], vdupq_n_s32(-5))));
			let t26 = splat(2u32);
			let t27 = t26 * x10;
			x14 = t25 + t27;
			x15 = ld_u32(arg0.wrapping_add(4u64 as usize) as *const u8, x10, 136);
			let t28 = iota(x9);
			x16 = t28 - x14;
			let t29 = cge_r(t28, x14);
			let mut t30: R<8> = t29;
			if any(&t29) {
				let t31 = splat(a1);
				let t32 = clt_r(t28, t31);
				t30 = bsl_r(t29, t32, t30);
			}
			let t33 = splat(32u32);
			let t34 = x16 * t33;
			let t35 = clt_r(t34, x15);
			x17 = t30 & t35;
			let t36 = !x17;
			let mut t37 = Z8;
			let t38 = !t36;
			{
				t37 = bsl_r(t36, t0, t37);
			}
			{
				let t39 = x16 * t33;
				let t40 = t39 + t33;
				let t41 = cle_r(t40, x15);
				let mut t42 = Z8;
				let t43 = t38 & t41;
				let t44 = t38 & !t41;
				{
					let t45 = splat(4294967295u32);
					t42 = bsl_r(t43, t45, t42);
				}
				{
					let t46 = x16 * t33;
					let t47 = x15 - t46;
					let t48 = splat(1u32);
					let t49: R<8> = R(core::array::from_fn(|r| vshlq_u32(t48[r], vreinterpretq_s32_u32(vandq_u32(t47[r], vdupq_n_u32(31))))));
					let t50 = t49 - t48;
					t42 = bsl_r(t44, t50, t42);
				}
				t37 = bsl_r(t38, t42, t37);
			}
			x18 = t37;
			b1_r0sr3al136lllisr6o6_p(l, lid0, splat(u32::MAX), arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, x7.wrapping_mul(64u32), arg6, arg6_x5, 0u32, st.add(3072));
		}
		(st as *mut R<8>).write_unaligned(live);
		(st.add(256) as *mut u32).write_unaligned(x9);
		(st.add(512) as *mut R<8>).write_unaligned(x10);
		(st.add(1536) as *mut R<8>).write_unaligned(x14);
		(st.add(2048) as *mut R<8>).write_unaligned(x16);
		(st.add(2560) as *mut R<8>).write_unaligned(x18);
		(st.add(2816) as *mut u32).write_unaligned(x19);
	}
	if phase == 1 {
		x10 = (st.add(512) as *const R<8>).read_unaligned();
		x14 = (st.add(1536) as *const R<8>).read_unaligned();
		x16 = (st.add(2048) as *const R<8>).read_unaligned();
		x18 = (st.add(2560) as *const R<8>).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, x7.wrapping_mul(64u32), arg6, arg6_x5, 1u32, st.add(3072));
		}
		(st as *mut R<8>).write_unaligned(live);
	}
	if phase == 2 {
		x10 = (st.add(512) as *const R<8>).read_unaligned();
		x14 = (st.add(1536) as *const R<8>).read_unaligned();
		x16 = (st.add(2048) as *const R<8>).read_unaligned();
		x18 = (st.add(2560) as *const R<8>).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, x7.wrapping_mul(64u32), arg6, arg6_x5, 2u32, st.add(3072));
		}
		(st as *mut R<8>).write_unaligned(live);
	}
	if phase == 3 {
		x10 = (st.add(512) as *const R<8>).read_unaligned();
		x14 = (st.add(1536) as *const R<8>).read_unaligned();
		x16 = (st.add(2048) as *const R<8>).read_unaligned();
		x18 = (st.add(2560) as *const R<8>).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, x7.wrapping_mul(64u32), arg6, arg6_x5, 3u32, st.add(3072));
		}
		(st as *mut R<8>).write_unaligned(live);
	}
	if phase == 4 {
		x10 = (st.add(512) as *const R<8>).read_unaligned();
		x14 = (st.add(1536) as *const R<8>).read_unaligned();
		x16 = (st.add(2048) as *const R<8>).read_unaligned();
		x18 = (st.add(2560) as *const R<8>).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, x7.wrapping_mul(64u32), arg6, arg6_x5, 4u32, st.add(3072));
		}
		(st as *mut R<8>).write_unaligned(live);
	}
	if phase == 5 {
		x10 = (st.add(512) as *const R<8>).read_unaligned();
		x14 = (st.add(1536) as *const R<8>).read_unaligned();
		x16 = (st.add(2048) as *const R<8>).read_unaligned();
		x18 = (st.add(2560) as *const R<8>).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, x7.wrapping_mul(64u32), arg6, arg6_x5, 5u32, st.add(3072));
		}
		(st as *mut R<8>).write_unaligned(live);
	}
	if phase == 6 {
		x9 = (st.add(256) as *const u32).read_unaligned();
		x10 = (st.add(512) as *const R<8>).read_unaligned();
		x14 = (st.add(1536) as *const R<8>).read_unaligned();
		x16 = (st.add(2048) as *const R<8>).read_unaligned();
		x18 = (st.add(2560) as *const R<8>).read_unaligned();
		x19 = (st.add(2816) as *const u32).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, x7.wrapping_mul(64u32), arg6, arg6_x5, 6u32, st.add(3072));
			let t51 = iota(x9);
			let t52 = splat(a1);
			let t53 = clt_r(t51, t52);
			let t54 = live & t53;
			if any(&t54) {
				x19 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(x19 < 32u32) { break; }
					let mut t55: R<8>;
					if all(&t54) {
						let t56 = (arg6 as *const u32).add(x8.wrapping_add(x19.wrapping_mul(64u32)) as usize);
						t55 = R([vld1q_u32(t56.add(0)), vld1q_u32(t56.add(4)), vld1q_u32(t56.add(8)), vld1q_u32(t56.add(12)), vld1q_u32(t56.add(16)), vld1q_u32(t56.add(20)), vld1q_u32(t56.add(24)), vld1q_u32(t56.add(28))]);
					} else {
						let t57 = iota(x8.wrapping_add(x19.wrapping_mul(64u32)));
						let t58 = ix_on(t54, t57);
						let t59 = arg6 as *const u32;
						let mut t60 = Z8;
						let t61 = words8(t58);
						t60 = ldj_u32(|j| t59.add(t61[j] as usize) as *const u8);
						t55 = t60;
					}
					if ((x9.wrapping_mul(32u32).wrapping_add(x19)) as u64) + 31 * ((32u32) as u64) <= u32::MAX as u64 {
						let t62 = (arg1 as *mut u32).add(x9.wrapping_mul(32u32).wrapping_add(x19) as usize);
						let t63 = 32u32 as usize;
						stj_u32(t54, t55, |j| t62.add(j * t63) as *mut u8);
					} else {
						let t64: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(32u32).wrapping_add(x19)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(32u32))));
						let t65 = words8(t64);
						stj_u32(t54, t55, |j| (arg1 as *mut u32).add(t65[j] as usize) as *mut u8);
					}
					let t66 = x19;
					x19 = x19.wrapping_add(1u32);
				}
			}
		}
	}
}

/// `phase_parents`.
#[inline(always)]
unsafe fn b1_r0sr3al136lllisr6o6_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: u32, arg3: *const u8, x3b: *const u8, x3i: R<8>, x4: R<8>, x5: R<8>, x6: R<8>, x7: u32, x8: u32, arg6: *const u8, arg6_x10: *const u8, phase: u32, st: *mut u8) {
	let mut x11: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let [mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x20, mut x21, mut x22, mut x25, mut x26, mut x27] = [Z8; 12];
	let mut live = k;
	if phase > 0 {
		live = (st as *const R<8>).read_unaligned();
		if !any(&live) { return; }
	}
	if phase == 0 {
		'phase: {
			let t0 = iota(x7);
			let t1 = Z8;
			let t2 = ceq_r(t0, t1);
			let t3 = live & t2;
			{
				let t4 = bits(&t3);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					b2_o6s_f(l, lid0, arg6_x10.wrapping_add(256u64.wrapping_mul(4u64) as usize), 0u32);
				}
			}
		}
		(st as *mut R<8>).write_unaligned(live);
		(st.add(256) as *mut u32).write_unaligned(x11);
		(st.add(512) as *mut R<8>).write_unaligned(x12);
		(st.add(768) as *mut R<8>).write_unaligned(x13);
		(st.add(1024) as *mut R<8>).write_unaligned(x14);
		(st.add(1280) as *mut R<8>).write_unaligned(x15);
		(st.add(1536) as *mut u32).write_unaligned(x16);
		(st.add(1792) as *mut u32).write_unaligned(x17);
		(st.add(2048) as *mut R<8>).write_unaligned(x18);
		(st.add(2304) as *mut R<8>).write_unaligned(x19);
		(st.add(2560) as *mut R<8>).write_unaligned(x20);
		(st.add(2816) as *mut R<8>).write_unaligned(x21);
		(st.add(3072) as *mut R<8>).write_unaligned(x22);
		(st.add(3328) as *mut u32).write_unaligned(x23);
		(st.add(3584) as *mut u32).write_unaligned(x24);
		(st.add(3840) as *mut R<8>).write_unaligned(x25);
		(st.add(4096) as *mut R<8>).write_unaligned(x26);
		(st.add(4352) as *mut R<8>).write_unaligned(x27);
	}
	if phase == 1 {
		x11 = (st.add(256) as *const u32).read_unaligned();
		x12 = (st.add(512) as *const R<8>).read_unaligned();
		x13 = (st.add(768) as *const R<8>).read_unaligned();
		x14 = (st.add(1024) as *const R<8>).read_unaligned();
		x15 = (st.add(1280) as *const R<8>).read_unaligned();
		'phase: {
			x11 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(x11 < 32u32) { break; }
				let t6 = splat(32u32);
				let t7 = x5 * t6;
				let t8 = splat(x11);
				x12 = t7 + t8;
				x13 = splat(4294967295u32);
				let t9: R<8> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))));
				let t10 = splat(1u32);
				let t11 = t9 & t10;
				let t12 = Z8;
				let t13 = cne_r(t11, t12);
				let t14 = cgt_r(x12, t12);
				let t15 = t13 & t14;
				let t16 = live & t15;
				if any(&t16) {
					let t17 = b5_r3al136_p(l, lid0, t16, arg3, x3b, x3i);
					let t18 = x12 - t10;
					let t19 = b4_lal136l_p(l, lid0, t16, t17, x3b, x3i, t18);
					x14 = lo(t19);
					let t20 = x14 & t10;
					let t21 = ceq_r(t20, t12);
					let mut t22 = Z8;
					let t23 = t16 & t21;
					let t24 = t16 & !t21;
					{
						let t25 = x12 - t10;
						t22 = bsl_r(t23, t25, t22);
					}
					{
						let t26 = splat(2u32);
						let t27 = x14 & t26;
						let t28 = cne_r(t27, t12);
						let mut t29 = Z8;
						let t30 = t24 & t28;
						let t31 = t24 & !t28;
						{
							let t32: R<8> = R(core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32((2u32 & 31) as i32)))));
							let t33 = x12 - t32;
							t29 = bsl_r(t30, t33, t29);
						}
						{
							let t34: R<8> = R(core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32((2u32 & 31) as i32)))));
							let t35 = x12 - t34;
							let t36 = splat(2147483648u32);
							let t37 = t36 | t35;
							t29 = bsl_r(t31, t37, t29);
						}
						t22 = bsl_r(t24, t29, t22);
					}
					x13 = bsl_r(t16, t22, x13);
					let t38 = splat(2147483648u32);
					let t39 = x13 & t38;
					let t40 = cne_r(t39, t12);
					let t41 = splat(!2147483648u32);
					let t42 = x13 & t41;
					let t43: R<8> = R(core::array::from_fn(|r| vshlq_u32(t42[r], vdupq_n_s32(-5))));
					let t44 = x4 + t43;
					let t45 = splat(x8);
					let t46 = clt_r(t44, t45);
					let t47 = t40 & t46;
					let t48 = t16 & t47;
					if any(&t48) {
						x15 = b6_o6s_p(l, lid0, t48, arg6_x10.wrapping_add(256u64.wrapping_mul(4u64) as usize), 1u32);
						let t49 = splat(256u32);
						let t50 = clt_r(x15, t49);
						let t51 = t48 & t50;
						{
							let t52: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(32u32).wrapping_add(x11)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(32u32))));
							let t53 = words8(x15);
							stj_u32(t51, t52, |j| (arg6_x10 as *mut u32).add(t53[j] as usize) as *mut u8);
						}
						let t54 = t48 & !t50;
						if any(&t54) {
							let t55 = splat(!2147483648u32);
							let t56 = x13 & t55;
							let t57: R<8>;
							let t58 = bits(&t54);
							if t58.count_ones() <= 2 {
								let t59 = words8(x3i);
								let t60 = words8(t56);
								let mut t61 = [0u32; 32];
								let mut t62 = t58;
								while t62 != 0 {
									let j = t62.trailing_zeros() as usize;
									t62 &= t62 - 1;
									let t63 = b7_r3ss_p(l, lid0, splat(u32::MAX), arg3, (x3b as *const u8).wrapping_add((t59[j] as usize).wrapping_mul(136)), t60[j]);
									t61[j] = vgetq_lane_u32::<0>(t63[0]);
								}
								t57 = regs8(t61);
							} else {
								t57 = b7_r3al136l_p(l, lid0, t54, arg3, x3b, x3i, t56);
							}
							x13 = bsl_r(t54, t57, x13);
						}
					}
				}
				let t64 = (arg6 as *mut u32).add(x7.wrapping_add(x11.wrapping_mul(64u32)) as usize);
				if all(&live) {
					vst1q_u32(t64.add(0), x13[0]);
					vst1q_u32(t64.add(4), x13[1]);
					vst1q_u32(t64.add(8), x13[2]);
					vst1q_u32(t64.add(12), x13[3]);
					vst1q_u32(t64.add(16), x13[4]);
					vst1q_u32(t64.add(20), x13[5]);
					vst1q_u32(t64.add(24), x13[6]);
					vst1q_u32(t64.add(28), x13[7]);
				} else {
					stj_u32(live, x13, |j| t64.add(j) as *mut u8);
				}
				let t65 = x11;
				x11 = x11.wrapping_add(1u32);
			}
		}
		(st as *mut R<8>).write_unaligned(live);
	}
	if phase == 2 {
		x16 = (st.add(1536) as *const u32).read_unaligned();
		x17 = (st.add(1792) as *const u32).read_unaligned();
		x18 = (st.add(2048) as *const R<8>).read_unaligned();
		x19 = (st.add(2304) as *const R<8>).read_unaligned();
		x20 = (st.add(2560) as *const R<8>).read_unaligned();
		x21 = (st.add(2816) as *const R<8>).read_unaligned();
		x22 = (st.add(3072) as *const R<8>).read_unaligned();
		'phase: {
			let t66 = b9_o6_p(l, lid0, live, arg6_x10.wrapping_add(256u64.wrapping_mul(4u64) as usize));
			x16 = b8_ss_p(l, lid0, live, t66, 256u32);
			x17 = x7;
			let mut t67 = live;
			loop {
				// Lanes part: each its own rounds.
				let t68 = iota(x17);
				let t69 = splat(x16);
				let t70 = clt_r(t68, t69);
				t67 = t67 & t70;
				if !any(&t67) { break; }
				let mut t71: R<8>;
				if all(&t67) {
					let t72 = (arg6_x10 as *const u32).add(x17 as usize);
					t71 = R([vld1q_u32(t72.add(0)), vld1q_u32(t72.add(4)), vld1q_u32(t72.add(8)), vld1q_u32(t72.add(12)), vld1q_u32(t72.add(16)), vld1q_u32(t72.add(20)), vld1q_u32(t72.add(24)), vld1q_u32(t72.add(28))]);
				} else {
					let t73 = ix_on(t67, t68);
					let t74 = arg6_x10 as *const u32;
					let mut t75 = Z8;
					let t76 = words8(t73);
					t75 = ldj_u32(|j| t74.add(t76[j] as usize) as *const u8);
					t71 = t75;
				}
				x18 = t71;
				let t77: R<8> = R(core::array::from_fn(|r| vshlq_u32(x18[r], vdupq_n_s32(-5))));
				let t78 = splat(x8);
				x19 = t78 + t77;
				x20 = Z8;
				x21 = splat(x1);
				let mut t79 = t67;
				loop {
					let t80 = bits(&t79);
					if t80.count_ones() <= 2 {
						let mut t81 = t80;
						while t81 != 0 {
							let j = t81.trailing_zeros() as usize;
							t81 &= t81 - 1;
							let t82 = words8(x19);
							let mut x19_j: u32 = t82[j];
							let t83 = words8(x20);
							let mut x20_j: u32 = t83[j];
							let t84 = words8(x21);
							let mut x21_j: u32 = t84[j];
							let t85 = words8(x22);
							let mut x22_j: u32 = t85[j];
							loop {
								if !(x21_j.wrapping_sub(x20_j) > 1u32) { break; }
								x22_j = x20_j.wrapping_add(x21_j).checked_div(2u32).unwrap_or(0);
								if (((((arg0.wrapping_add((((x22_j) as u64)).wrapping_mul(136u64) as usize).wrapping_add(8usize) as *const u32).read_unaligned()).checked_div(32u32).unwrap_or(0)).wrapping_add((2u32).wrapping_mul(x22_j))) <= (x19_j)) {
									x20_j = x22_j;
								} else {
									x21_j = x22_j;
								}
							}
							let mut t86 = words8(x20);
							t86[j] = x20_j as u32;
							x20 = regs8(t86);
							let mut t87 = words8(x21);
							t87[j] = x21_j as u32;
							x21 = regs8(t87);
							let mut t88 = words8(x22);
							t88[j] = x22_j as u32;
							x22 = regs8(t88);
						}
						break;
					}
					// Lanes part: each its own rounds.
					let t89 = x21 - x20;
					let t90 = splat(1u32);
					let t91 = cgt_r(t89, t90);
					t79 = t79 & t91;
					if !any(&t79) { break; }
					let t92 = x20 + x21;
					x22 = R(core::array::from_fn(|r| vshlq_u32(t92[r], vdupq_n_s32(-1))));
					let t93 = ix_on(t79, x22);
					let t94 = ld_u32(arg0.wrapping_add(8u64 as usize) as *const u8, t93, 136);
					let t95: R<8> = R(core::array::from_fn(|r| vshlq_u32(t94[r], vdupq_n_s32(-5))));
					let t96 = splat(2u32);
					let t97 = t96 * x22;
					let t98 = t95 + t97;
					let t99 = cle_r(t98, x19);
					let t100 = t79 & t99;
					{
						x20 = bsl_r(t100, x22, x20);
					}
					let t101 = t79 & !t99;
					{
						x21 = bsl_r(t101, x22, x21);
					}
				}
				let t102: R<8> = R(core::array::from_fn(|r| vandq_u32(x18[r], vdupq_n_u32(31u32))));
				let t103 = splat(64u32);
				let t104 = t102 * t103;
				let t105: R<8> = R(core::array::from_fn(|r| vshlq_u32(x18[r], vdupq_n_s32(-5))));
				let t106 = t104 + t105;
				let t107 = ix_on(t67, t106);
				let t108 = arg6 as *const u32;
				let mut t109 = Z8;
				let t110 = words8(t107);
				t109 = ldj_u32(|j| t108.add(t110[j] as usize) as *const u8);
				let t111 = splat(!2147483648u32);
				let t112 = t109 & t111;
				let t113: R<8>;
				let t114 = bits(&t67);
				if t114.count_ones() <= 2 {
					let t115 = words8(x20);
					let t116 = words8(t112);
					let mut t117 = [0u32; 32];
					let mut t118 = t114;
					while t118 != 0 {
						let j = t118.trailing_zeros() as usize;
						t118 &= t118 - 1;
						let t119 = b7_r3ss_p(l, lid0, splat(u32::MAX), arg3, (arg0 as *const u8).wrapping_add((t115[j] as usize).wrapping_mul(136)), t116[j]);
						t117[j] = vgetq_lane_u32::<0>(t119[0]);
					}
					t113 = regs8(t117);
				} else {
					t113 = b7_r3al136r0l_p(l, lid0, t67, arg3, arg0, x20, t112);
				}
				let t120: R<8> = R(core::array::from_fn(|r| vandq_u32(x18[r], vdupq_n_u32(31u32))));
				let t121 = t120 * t103;
				let t122: R<8> = R(core::array::from_fn(|r| vshlq_u32(x18[r], vdupq_n_s32(-5))));
				let t123 = t121 + t122;
				let t124 = words8(t123);
				stj_u32(t67, t113, |j| (arg6 as *mut u32).add(t124[j] as usize) as *mut u8);
				let t125 = t67 & live;
				x17 = x17.wrapping_add(64u32);
			}
		}
		(st as *mut R<8>).write_unaligned(live);
	}
	if phase == 3 {
		x23 = (st.add(3328) as *const u32).read_unaligned();
		x24 = (st.add(3584) as *const u32).read_unaligned();
		x25 = (st.add(3840) as *const R<8>).read_unaligned();
		x26 = (st.add(4096) as *const R<8>).read_unaligned();
		x27 = (st.add(4352) as *const R<8>).read_unaligned();
		'phase: {
			x23 = 0u32;
			x24 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(x24 < 32u32) { break; }
				let mut t126 = Z8;
				let mut t127: R<8>;
				if all(&live) {
					let t128 = (arg6 as *const u32).add(x7.wrapping_add(x24.wrapping_mul(64u32)) as usize);
					t127 = R([vld1q_u32(t128.add(0)), vld1q_u32(t128.add(4)), vld1q_u32(t128.add(8)), vld1q_u32(t128.add(12)), vld1q_u32(t128.add(16)), vld1q_u32(t128.add(20)), vld1q_u32(t128.add(24)), vld1q_u32(t128.add(28))]);
				} else {
					let t129 = iota(x7.wrapping_add(x24.wrapping_mul(64u32)));
					let t130 = ix_on(live, t129);
					let t131 = arg6 as *const u32;
					let mut t132 = Z8;
					let t133 = words8(t130);
					t132 = ldj_u32(|j| t131.add(t133[j] as usize) as *const u8);
					t127 = t132;
				}
				x25 = t127;
				let t134 = splat(4294967295u32);
				let t135 = ceq_r(x25, t134);
				let t136 = splat(2147483648u32);
				let t137 = x25 & t136;
				let t138 = Z8;
				let t139 = ceq_r(t137, t138);
				let t140 = t135 | t139;
				let t141 = live & t140;
				if any(&t141) {
					t126 = t126 | t141;
				}
				let t142: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(live[r], live[r]), t126[r])));
				if any(&t142) {
					let t143 = splat(!2147483648u32);
					let t144 = x25 & t143;
					x26 = bsl_r(t142, t144, x26);
					let t145: R<8> = R(core::array::from_fn(|r| vshlq_u32(x26[r], vdupq_n_s32(-5))));
					x27 = x4 + t145;
					let t146 = splat(x8);
					let t147 = cge_r(x27, t146);
					let t148 = splat(x8.wrapping_add(64u32));
					let t149 = clt_r(x27, t148);
					let t150 = t147 & t149;
					let t151 = t142 & t150;
					if any(&t151) {
						let t152: R<8> = R(core::array::from_fn(|r| vandq_u32(x26[r], vdupq_n_u32(31u32))));
						let t153 = splat(64u32);
						let t154 = t152 * t153;
						let t155 = splat(x8);
						let t156 = x27 - t155;
						let t157 = t154 + t156;
						let t158 = ix_on(t151, t157);
						let t159 = arg6 as *const u32;
						let mut t160 = Z8;
						let t161 = words8(t158);
						t160 = ldj_u32(|j| t159.add(t161[j] as usize) as *const u8);
						let t162 = (arg6 as *mut u32).add(x7.wrapping_add(x24.wrapping_mul(64u32)) as usize);
						if all(&t151) {
							vst1q_u32(t162.add(0), t160[0]);
							vst1q_u32(t162.add(4), t160[1]);
							vst1q_u32(t162.add(8), t160[2]);
							vst1q_u32(t162.add(12), t160[3]);
							vst1q_u32(t162.add(16), t160[4]);
							vst1q_u32(t162.add(20), t160[5]);
							vst1q_u32(t162.add(24), t160[6]);
							vst1q_u32(t162.add(28), t160[7]);
						} else {
							stj_u32(t151, t160, |j| t162.add(j) as *mut u8);
						}
					}
				}
				let t163 = x24;
				x24 = x24.wrapping_add(1u32);
			}
		}
		(st as *mut R<8>).write_unaligned(live);
		(st.add(3328) as *mut u32).write_unaligned(x23);
		(st.add(3584) as *mut u32).write_unaligned(x24);
		(st.add(3840) as *mut R<8>).write_unaligned(x25);
		(st.add(4096) as *mut R<8>).write_unaligned(x26);
		(st.add(4352) as *mut R<8>).write_unaligned(x27);
	}
	if phase == 4 {
		x23 = (st.add(3328) as *const u32).read_unaligned();
		x24 = (st.add(3584) as *const u32).read_unaligned();
		x25 = (st.add(3840) as *const R<8>).read_unaligned();
		x26 = (st.add(4096) as *const R<8>).read_unaligned();
		x27 = (st.add(4352) as *const R<8>).read_unaligned();
		'phase: {
			x23 = 1u32;
			x24 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(x24 < 32u32) { break; }
				let mut t164 = Z8;
				let mut t165: R<8>;
				if all(&live) {
					let t166 = (arg6 as *const u32).add(x7.wrapping_add(x24.wrapping_mul(64u32)) as usize);
					t165 = R([vld1q_u32(t166.add(0)), vld1q_u32(t166.add(4)), vld1q_u32(t166.add(8)), vld1q_u32(t166.add(12)), vld1q_u32(t166.add(16)), vld1q_u32(t166.add(20)), vld1q_u32(t166.add(24)), vld1q_u32(t166.add(28))]);
				} else {
					let t167 = iota(x7.wrapping_add(x24.wrapping_mul(64u32)));
					let t168 = ix_on(live, t167);
					let t169 = arg6 as *const u32;
					let mut t170 = Z8;
					let t171 = words8(t168);
					t170 = ldj_u32(|j| t169.add(t171[j] as usize) as *const u8);
					t165 = t170;
				}
				x25 = t165;
				let t172 = splat(4294967295u32);
				let t173 = ceq_r(x25, t172);
				let t174 = splat(2147483648u32);
				let t175 = x25 & t174;
				let t176 = Z8;
				let t177 = ceq_r(t175, t176);
				let t178 = t173 | t177;
				let t179 = live & t178;
				if any(&t179) {
					t164 = t164 | t179;
				}
				let t180: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(live[r], live[r]), t164[r])));
				if any(&t180) {
					let t181 = splat(!2147483648u32);
					let t182 = x25 & t181;
					x26 = bsl_r(t180, t182, x26);
					let t183: R<8> = R(core::array::from_fn(|r| vshlq_u32(x26[r], vdupq_n_s32(-5))));
					x27 = x4 + t183;
					let t184 = splat(x8);
					let t185 = cge_r(x27, t184);
					let t186 = splat(x8.wrapping_add(64u32));
					let t187 = clt_r(x27, t186);
					let t188 = t185 & t187;
					let t189 = t180 & t188;
					if any(&t189) {
						let t190: R<8> = R(core::array::from_fn(|r| vandq_u32(x26[r], vdupq_n_u32(31u32))));
						let t191 = splat(64u32);
						let t192 = t190 * t191;
						let t193 = splat(x8);
						let t194 = x27 - t193;
						let t195 = t192 + t194;
						let t196 = ix_on(t189, t195);
						let t197 = arg6 as *const u32;
						let mut t198 = Z8;
						let t199 = words8(t196);
						t198 = ldj_u32(|j| t197.add(t199[j] as usize) as *const u8);
						let t200 = (arg6 as *mut u32).add(x7.wrapping_add(x24.wrapping_mul(64u32)) as usize);
						if all(&t189) {
							vst1q_u32(t200.add(0), t198[0]);
							vst1q_u32(t200.add(4), t198[1]);
							vst1q_u32(t200.add(8), t198[2]);
							vst1q_u32(t200.add(12), t198[3]);
							vst1q_u32(t200.add(16), t198[4]);
							vst1q_u32(t200.add(20), t198[5]);
							vst1q_u32(t200.add(24), t198[6]);
							vst1q_u32(t200.add(28), t198[7]);
						} else {
							stj_u32(t189, t198, |j| t200.add(j) as *mut u8);
						}
					}
				}
				let t201 = x24;
				x24 = x24.wrapping_add(1u32);
			}
		}
		(st as *mut R<8>).write_unaligned(live);
		(st.add(3328) as *mut u32).write_unaligned(x23);
		(st.add(3584) as *mut u32).write_unaligned(x24);
		(st.add(3840) as *mut R<8>).write_unaligned(x25);
		(st.add(4096) as *mut R<8>).write_unaligned(x26);
		(st.add(4352) as *mut R<8>).write_unaligned(x27);
	}
	if phase == 5 {
		x23 = (st.add(3328) as *const u32).read_unaligned();
		x24 = (st.add(3584) as *const u32).read_unaligned();
		x25 = (st.add(3840) as *const R<8>).read_unaligned();
		x26 = (st.add(4096) as *const R<8>).read_unaligned();
		x27 = (st.add(4352) as *const R<8>).read_unaligned();
		'phase: {
			x23 = 2u32;
			x24 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(x24 < 32u32) { break; }
				let mut t202 = Z8;
				let mut t203: R<8>;
				if all(&live) {
					let t204 = (arg6 as *const u32).add(x7.wrapping_add(x24.wrapping_mul(64u32)) as usize);
					t203 = R([vld1q_u32(t204.add(0)), vld1q_u32(t204.add(4)), vld1q_u32(t204.add(8)), vld1q_u32(t204.add(12)), vld1q_u32(t204.add(16)), vld1q_u32(t204.add(20)), vld1q_u32(t204.add(24)), vld1q_u32(t204.add(28))]);
				} else {
					let t205 = iota(x7.wrapping_add(x24.wrapping_mul(64u32)));
					let t206 = ix_on(live, t205);
					let t207 = arg6 as *const u32;
					let mut t208 = Z8;
					let t209 = words8(t206);
					t208 = ldj_u32(|j| t207.add(t209[j] as usize) as *const u8);
					t203 = t208;
				}
				x25 = t203;
				let t210 = splat(4294967295u32);
				let t211 = ceq_r(x25, t210);
				let t212 = splat(2147483648u32);
				let t213 = x25 & t212;
				let t214 = Z8;
				let t215 = ceq_r(t213, t214);
				let t216 = t211 | t215;
				let t217 = live & t216;
				if any(&t217) {
					t202 = t202 | t217;
				}
				let t218: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(live[r], live[r]), t202[r])));
				if any(&t218) {
					let t219 = splat(!2147483648u32);
					let t220 = x25 & t219;
					x26 = bsl_r(t218, t220, x26);
					let t221: R<8> = R(core::array::from_fn(|r| vshlq_u32(x26[r], vdupq_n_s32(-5))));
					x27 = x4 + t221;
					let t222 = splat(x8);
					let t223 = cge_r(x27, t222);
					let t224 = splat(x8.wrapping_add(64u32));
					let t225 = clt_r(x27, t224);
					let t226 = t223 & t225;
					let t227 = t218 & t226;
					if any(&t227) {
						let t228: R<8> = R(core::array::from_fn(|r| vandq_u32(x26[r], vdupq_n_u32(31u32))));
						let t229 = splat(64u32);
						let t230 = t228 * t229;
						let t231 = splat(x8);
						let t232 = x27 - t231;
						let t233 = t230 + t232;
						let t234 = ix_on(t227, t233);
						let t235 = arg6 as *const u32;
						let mut t236 = Z8;
						let t237 = words8(t234);
						t236 = ldj_u32(|j| t235.add(t237[j] as usize) as *const u8);
						let t238 = (arg6 as *mut u32).add(x7.wrapping_add(x24.wrapping_mul(64u32)) as usize);
						if all(&t227) {
							vst1q_u32(t238.add(0), t236[0]);
							vst1q_u32(t238.add(4), t236[1]);
							vst1q_u32(t238.add(8), t236[2]);
							vst1q_u32(t238.add(12), t236[3]);
							vst1q_u32(t238.add(16), t236[4]);
							vst1q_u32(t238.add(20), t236[5]);
							vst1q_u32(t238.add(24), t236[6]);
							vst1q_u32(t238.add(28), t236[7]);
						} else {
							stj_u32(t227, t236, |j| t238.add(j) as *mut u8);
						}
					}
				}
				let t239 = x24;
				x24 = x24.wrapping_add(1u32);
			}
		}
		(st as *mut R<8>).write_unaligned(live);
	}
	if phase == 6 {
		'phase: {
		}
	}
}

/// `ukl_atomic_store_local`.
#[inline(always)]
unsafe fn b2_o6s_f(l: &Launch, lid0: u32, arg6_x0: *const u8, x1: u32) {
	let mut live = splat(u32::MAX);
	(arg6_x0 as *mut u32).write_unaligned(x1);
}

/// `clif_tape_slot`.
#[inline(always)]
unsafe fn b4_lal136l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: R<8>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b10_lal136l_p(l, lid0, live, x0, x1b, x1i, x2);
	return res;
}

/// `tape_doc`.
#[inline(always)]
unsafe fn b5_r3s_p(l: &Launch, lid0: u32, k: R<8>, arg3: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(124usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = arg3.wrapping_add(((((a0 as u64).wrapping_shl(32u64 as u32) | (a1 as u64)) as i64) as u64) as usize);
	return res;
}

/// `tape_doc`.
#[inline(always)]
unsafe fn b5_r3al136_p(l: &Launch, lid0: u32, k: R<8>, arg3: *const u8, x1b: *const u8, x1i: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1i);
	let t1 = ld_u32(x1b.wrapping_add(124u64 as usize) as *const u8, t0, 136);
	let t2: R<8> = lo(t1);
	let t3 = shl64(cat_w(t2, Z8), 32u64 as u32);
	let t4 = ix_on(live, x1i);
	let t5 = ld_u32(x1b as *const u8, t4, 136);
	let t6: R<8> = lo(t5);
	let t7 = t3 | cat_w(t6, Z8);
	let t8 = cat_w(live, live);
	let t9 = t7 & t8;
	res = splat64(arg3 as usize as u64) + t9;
	return res;
}

/// `tape_doc`.
#[inline(always)]
unsafe fn b5_r3al136r0_p(l: &Launch, lid0: u32, k: R<8>, arg3: *const u8, arg0: *const u8, x1i: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1i);
	let t1 = ld_u32(arg0.wrapping_add(124u64 as usize) as *const u8, t0, 136);
	let t2: R<8> = lo(t1);
	let t3 = shl64(cat_w(t2, Z8), 32u64 as u32);
	let t4 = ix_on(live, x1i);
	let t5 = ld_u32(arg0 as *const u8, t4, 136);
	let t6: R<8> = lo(t5);
	let t7 = t3 | cat_w(t6, Z8);
	let t8 = cat_w(live, live);
	let t9 = t7 & t8;
	res = splat64(arg3 as usize as u64) + t9;
	return res;
}

/// `ukl_atomic_add_local`.
#[inline(always)]
unsafe fn b6_o6s_p(l: &Launch, lid0: u32, k: R<8>, arg6_x0: *const u8, x1: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 32];
	for r in 0..8 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); }
	let mut t1 = [0u32; 32];
	let mut t2 = 0u32;
	for j in 0..32 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: R<8> = R([vld1q_u32(t1.as_ptr().add(0)), vld1q_u32(t1.as_ptr().add(4)), vld1q_u32(t1.as_ptr().add(8)), vld1q_u32(t1.as_ptr().add(12)), vld1q_u32(t1.as_ptr().add(16)), vld1q_u32(t1.as_ptr().add(20)), vld1q_u32(t1.as_ptr().add(24)), vld1q_u32(t1.as_ptr().add(28))]);
	let t4 = AtomicU32::from_ptr(arg6_x0 as *mut u32).fetch_add(x1.wrapping_mul(t2), Relaxed);
	res = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(t4), t3[r], vdupq_n_u32(x1))));
	return res;
}

/// `tape_parent`.
#[inline(always)]
unsafe fn b7_r3ss_p(l: &Launch, lid0: u32, k: R<8>, arg3: *const u8, x1: *const u8, x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b5_r3s_p(l, lid0, live, arg3, x1);
	res = b11_sss_p(l, lid0, live, t0, x1, x2);
	return res;
}

/// `tape_parent`.
#[inline(always)]
unsafe fn b7_r3al136l_p(l: &Launch, lid0: u32, k: R<8>, arg3: *const u8, x1b: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b5_r3al136_p(l, lid0, live, arg3, x1b, x1i);
	res = b11_lal136l_p(l, lid0, live, t0, x1b, x1i, x2);
	return res;
}

/// `tape_parent`.
#[inline(always)]
unsafe fn b7_r3al136r0l_p(l: &Launch, lid0: u32, k: R<8>, arg3: *const u8, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b5_r3al136r0_p(l, lid0, live, arg3, arg0, x1i);
	res = b11_lal136r0l_p(l, lid0, live, t0, arg0, x1i, x2);
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b8_ss_p(l: &Launch, lid0: u32, k: R<8>, x0: u32, x1: u32) -> u32 {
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

/// `ukl_atomic_load_local`.
#[inline(always)]
unsafe fn b9_o6_p(l: &Launch, lid0: u32, k: R<8>, arg6_x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (arg6_x0 as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b10_sss_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b12_ssss_p(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b10_ssl_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = splat64(x0 as usize as u64);
	res = b12_lssl_p(l, lid0, live, t0, x1, 0u32, x2);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b10_lal136l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: R<8>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b12_lal136sl_p(l, lid0, live, x0, x1b, x1i, 0u32, x2);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b10_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b12_lal136r0sl_p(l, lid0, live, x0, arg0, x1i, 0u32, x2);
	return res;
}

/// `clif_tape_parent`.
#[inline(always)]
unsafe fn b11_sss_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b13_sss_p(l, lid0, live, x0, x1, x2);
	return res;
}

/// `clif_tape_parent`.
#[inline(always)]
unsafe fn b11_lal136l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b13_lal136l_p(l, lid0, live, x0, x1b, x1i, x2);
	return res;
}

/// `clif_tape_parent`.
#[inline(always)]
unsafe fn b11_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b13_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b12_ssss_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<16> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut live = k;
	let mut res = Z16;
	x4 = b14_sss_p(l, lid0, live, x0, x1, x2);
	x5 = b15_ssss_p(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), x3.wrapping_shr(10u32 as u32));
	x6 = b16_s_p(l, lid0, live, x4);
	let t0 = b17_sssss_p(l, lid0, live, x0, x1, x5, (x3 & 1023u32).wrapping_mul(x4), 8u32);
	x7 = t0 & x6;
	let t1: R<16>;
	if ((x7) == (x6)) {
		let t2: R<16>;
		let t3 = bits(&live);
		let mut t4 = [0u32; 64];
		let mut t5 = t3;
		while t5 != 0 {
			let j = t5.trailing_zeros() as usize;
			t5 &= t5 - 1;
			let t6 = b18_ssss_f(l, lid0, x0, x1, x2.wrapping_add(1u32), x3);
			let t7: u64 = t6;
			t4[j] = t7 as u32;
			t4[32 + j] = (t7 >> 32) as u32;
		}
		t2 = regs16(t4);
		t1 = t2;
	} else {
		t1 = splat64(x7);
	}
	res = t1;
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b12_lssl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: u32, x3: R<8>) -> R<16> {
	let mut x4: u32 = 0;
	let mut x6: u64 = 0;
	let mut x5 = Z8;
	let mut x7 = Z16;
	let mut live = k;
	let mut res = Z16;
	x4 = b14_lss_p(l, lid0, live, x0, x1, x2);
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	x5 = b15_lssl_p(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = b16_s_p(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = x3 & t1;
	let t3 = splat(x4);
	let t4 = t2 * t3;
	let t5 = b17_lslls_p(l, lid0, live, x0, x1, x5, t4, 8u32);
	x7 = t5 & splat64(x6);
	let t6 = eq64(x7, splat64(x6));
	let mut t7 = Z16;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any(&t8) {
		let t10: R<16>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = words16(x0);
			let t13 = words8(x3);
			let mut t14 = [0u32; 64];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = b18_ssss_f(l, lid0, ((t12[32 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x1, x2.wrapping_add(1u32), t13[j]);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[32 + j] = (t17 >> 32) as u32;
			}
			t10 = regs16(t14);
		} else {
			t10 = b18_lssl_p(l, lid0, t8, x0, x1, x2.wrapping_add(1u32), x3);
		}
		t7 = bsl_w(t8, t10, t7);
	}
	{
		t7 = bsl_w(t9, x7, t7);
	}
	res = t7;
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b12_lal136sl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: R<8>, x2: u32, x3: R<8>) -> R<16> {
	let [mut x4, mut x5] = [Z8; 2];
	let [mut x6, mut x7] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	x4 = b14_lal136s_p(l, lid0, live, x0, x1b, x1i, x2);
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	x5 = b15_lal136sl_p(l, lid0, live, x0, x1b, x1i, 1u32.wrapping_add(x2), t0);
	x6 = b16_l_p(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = x3 & t1;
	let t3 = t2 * x4;
	let t4 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x5, t3, 8u32);
	x7 = t4 & x6;
	let t5 = eq64(x7, x6);
	let mut t6 = Z16;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9: R<16>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words16(x0);
			let t12 = words8(x1i);
			let t13 = words8(x3);
			let mut t14 = [0u32; 64];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = b18_ssss_f(l, lid0, ((t11[32 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, (x1b as *const u8).wrapping_add((t12[j] as usize).wrapping_mul(136)), x2.wrapping_add(1u32), t13[j]);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[32 + j] = (t17 >> 32) as u32;
			}
			t9 = regs16(t14);
		} else {
			t9 = b18_lal136sl_p(l, lid0, t7, x0, x1b, x1i, x2.wrapping_add(1u32), x3);
		}
		t6 = bsl_w(t7, t9, t6);
	}
	{
		t6 = bsl_w(t8, x7, t6);
	}
	res = t6;
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b12_lal136r0sl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: u32, x3: R<8>) -> R<16> {
	let [mut x4, mut x5] = [Z8; 2];
	let [mut x6, mut x7] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	x4 = b14_lal136r0s_p(l, lid0, live, x0, arg0, x1i, x2);
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	x5 = b15_lal136r0sl_p(l, lid0, live, x0, arg0, x1i, 1u32.wrapping_add(x2), t0);
	x6 = b16_l_p(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = x3 & t1;
	let t3 = t2 * x4;
	let t4 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x5, t3, 8u32);
	x7 = t4 & x6;
	let t5 = eq64(x7, x6);
	let mut t6 = Z16;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9: R<16>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words16(x0);
			let t12 = words8(x1i);
			let t13 = words8(x3);
			let mut t14 = [0u32; 64];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = b18_ssss_f(l, lid0, ((t11[32 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, (arg0 as *const u8).wrapping_add((t12[j] as usize).wrapping_mul(136)), x2.wrapping_add(1u32), t13[j]);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[32 + j] = (t17 >> 32) as u32;
			}
			t9 = regs16(t14);
		} else {
			t9 = b18_lal136r0sl_p(l, lid0, t7, x0, arg0, x1i, x2.wrapping_add(1u32), x3);
		}
		t6 = bsl_w(t7, t9, t6);
	}
	{
		t6 = bsl_w(t8, x7, t6);
	}
	res = t6;
	return res;
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b13_sss_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: u32) -> R<8> {
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z8;
	x3 = b19_sss_p(l, lid0, live, x0, x1, x2);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = x3 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<8> = lo(x3);
		let t4 = b19_ssl_p(l, lid0, t0, x0, x1, t3);
		x3 = bsl_w(t0, t4, x3);
	}
	res = lo(x3);
	return res;
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b13_lal136l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z8;
	x3 = b19_lal136l_p(l, lid0, live, x0, x1b, x1i, x2);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = x3 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<8> = lo(x3);
		let t4 = b19_lal136l_p(l, lid0, t0, x0, x1b, x1i, t3);
		x3 = bsl_w(t0, t4, x3);
	}
	res = lo(x3);
	return res;
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b13_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z8;
	x3 = b19_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = x3 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<8> = lo(x3);
		let t4 = b19_lal136r0l_p(l, lid0, t0, x0, arg0, x1i, t3);
		x3 = bsl_w(t0, t4, x3);
	}
	res = lo(x3);
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b14_sss_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = b20_sss_p(l, lid0, live, x0, x1, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x2) as u32) & 15u32;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b14_lss_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = b20_lss_p(l, lid0, live, x0, x1, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x2) as u32) & 15u32;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b14_lal136s_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: R<8>, x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, 16u32);
	let t1: R<8> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b14_lal136r0s_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 16u32);
	let t1: R<8> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b15_ssss_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = b20_sss_p(l, lid0, live, x0, x1, 40u32);
	let t1 = b21_sss_p(l, lid0, live, x0, x1, 0u32);
	x4 = x3.wrapping_mul(t0).wrapping_add(t1);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t2 = b20_sss_p(l, lid0, live, x0, x1, 4u32);
	x5 = b8_ss_p(l, lid0, live, t2.wrapping_sub(x3.wrapping_shl(10u32 as u32)), 1024u32);
	let t3 = b21_sss_p(l, lid0, live, x0, x1, x2);
	res = x4.wrapping_add(x5.wrapping_mul(t3));
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b15_lssl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: u32, x3: R<8>) -> R<8> {
	let [mut x4, mut x5] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	let t0 = b20_lss_p(l, lid0, live, x0, x1, 40u32);
	let t1 = splat(t0);
	let t2 = x3 * t1;
	let t3 = b21_lss_p(l, lid0, live, x0, x1, 0u32);
	let t4 = splat(t3);
	x4 = t2 + t4;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t5 = b20_lss_p(l, lid0, live, x0, x1, 4u32);
	let t6: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t7 = splat(t5);
	let t8 = t7 - t6;
	x5 = b22_ls_p(l, lid0, live, t8, 1024u32);
	let t9 = b21_lss_p(l, lid0, live, x0, x1, x2);
	let t10 = splat(t9);
	let t11 = x5 * t10;
	res = x4 + t11;
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b15_lal136sl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: R<8>, x2: u32, x3: R<8>) -> R<8> {
	let [mut x4, mut x5] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	let t0 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, 40u32);
	let t1 = x3 * t0;
	let t2 = b21_lal136s_p(l, lid0, live, x0, x1b, x1i, 0u32);
	x4 = t1 + t2;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, 4u32);
	let t4: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	x5 = b22_ls_p(l, lid0, live, t5, 1024u32);
	let t6 = b21_lal136s_p(l, lid0, live, x0, x1b, x1i, x2);
	let t7 = x5 * t6;
	res = x4 + t7;
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b15_lal136r0sl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: u32, x3: R<8>) -> R<8> {
	let [mut x4, mut x5] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	let t0 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 40u32);
	let t1 = x3 * t0;
	let t2 = b21_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 0u32);
	x4 = t1 + t2;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 4u32);
	let t4: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	x5 = b22_ls_p(l, lid0, live, t5, 1024u32);
	let t6 = b21_lal136r0s_p(l, lid0, live, x0, arg0, x1i, x2);
	let t7 = x5 * t6;
	res = x4 + t7;
	return res;
}

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b16_s_p(l: &Launch, lid0: u32, k: R<8>, x0: u32) -> u64 {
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
unsafe fn b16_s_f(l: &Launch, lid0: u32, x0: u32) -> u64 {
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

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b16_l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = splat(8u32);
	let t1 = cge_r(x0, t0);
	let mut t2 = Z16;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat64(!0u64);
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = x0 * t0;
		let t7: R<8> = lo(t6);
		let t8 = shlv64(splat64(1u64), t7);
		let t9 = t8 - splat64(1u64);
		t2 = bsl_w(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b17_sssss_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = b23_ssss_p(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b17_sssss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u64 {
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	res = b23_ssss_f(l, lid0, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b17_lssls_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: u32, x3: R<8>, x4: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b23_lsls_p(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b17_lslls_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: R<8>, x3: R<8>, x4: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b23_llls_p(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b17_lal136lls_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: R<8>, x2: R<8>, x3: R<8>, x4: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b23_llls_p(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b17_lal136r0lls_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>, x3: R<8>, x4: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b23_llls_p(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b18_ssss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u64 {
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
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x4 = b20_sss_f(l, lid0, x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = b20_sss_f(l, lid0, x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = x3.wrapping_shr(10u32 as u32);
	let t0 = b17_sssss_f(l, lid0, x0, x1, x5, x6.wrapping_mul(4u32), 4u32);
	x7 = t0 as u32;
	let t1 = b17_sssss_f(l, lid0, x0, x1, x5, x6.wrapping_mul(4u32).wrapping_add(4u32), 4u32);
	x8 = t1 as u32;
	let t2 = b20_sss_f(l, lid0, x0, x1, 4u32);
	x9 = t2.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	x10 = b24_ss_f(l, lid0, 4u32, x9.wrapping_sub(x6.wrapping_mul(4u32)));
	x11 = x3.wrapping_shr(8u32 as u32) & 3u32;
	let t3: u32;
	if ((x11) == (0u32)) {
		t3 = 0u32;
	} else {
		let t4 = b24_ss_f(l, lid0, x7.wrapping_add(2u32.wrapping_mul(x11.wrapping_sub(1u32))), x8);
		let t5 = b17_sssss_f(l, lid0, x0, x1, x4, t4, 2u32);
		t3 = t5 as u32;
	}
	x12 = t3;
	let t6 = b24_ss_f(l, lid0, x7.wrapping_add(2u32.wrapping_mul(x11)), x8);
	let t7 = b17_sssss_f(l, lid0, x0, x1, x4, t6, 2u32);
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
		let t8 = b24_ss_f(l, lid0, x14.wrapping_add(x19), x8);
		x20 = b17_sssss_f(l, lid0, x0, x1, x4, t8, 8u32);
		x21 = (x20 | x16).wrapping_sub(x17 & (!x16));
		x22 = x16 & (((!x20) & x17) | ((!(x20 ^ x17)) & (!x21)));
		x23 = x13.wrapping_sub(x19);
		let t9: u64;
		if ((x23) >= (8u32)) {
			t9 = x22;
		} else {
			t9 = x22 & 1u64.wrapping_shl((8u32.wrapping_mul(x23) as u64) as u32).wrapping_sub(1u64);
		}
		let t10 = b26_s_f(l, lid0, t9);
		x18 = x18.wrapping_add(t10);
		x19 = x19.wrapping_add(8u32);
	}
	x12 = x18;
	let t11 = b20_sss_f(l, lid0, x0, x1, 16u32);
	x24 = t11.wrapping_shr((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t12 = b24_ss_f(l, lid0, x7.wrapping_add(2u32.wrapping_mul(x10.wrapping_sub(1u32))), x8);
	let t13 = b17_sssss_f(l, lid0, x0, x1, x4, t12, 2u32);
	x25 = t13 as u32;
	x26 = b24_ss_f(l, lid0, x14.wrapping_add(x25).wrapping_add(x12.wrapping_mul(x24)), x8);
	let t14 = b17_sssss_f(l, lid0, x0, x1, x4, x26, 8u32);
	let t15 = b16_s_f(l, lid0, x24);
	res = t14 & t15;
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b18_lssl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: u32, x3: R<8>) -> R<16> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let mut x16: u64 = 0;
	let mut x24: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x25, mut x26] = [Z8; 14];
	let [mut x17, mut x20, mut x21, mut x22] = [Z16; 4];
	let mut live = k;
	let mut res = Z16;
	x4 = b20_lss_p(l, lid0, live, x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = b20_lss_p(l, lid0, live, x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t0 = splat(4u32);
	let t1 = x6 * t0;
	let t2 = b17_lssls_p(l, lid0, live, x0, x1, x5, t1, 4u32);
	x7 = lo(t2);
	let t3 = x6 * t0;
	let t4 = t3 + t0;
	let t5 = b17_lssls_p(l, lid0, live, x0, x1, x5, t4, 4u32);
	x8 = lo(t5);
	let t6 = b20_lss_p(l, lid0, live, x0, x1, 4u32);
	x9 = t6.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	let t7 = x6 * t0;
	let t8 = splat(x9);
	let t9 = t8 - t7;
	x10 = b24_sl_p(l, lid0, live, 4u32, t9);
	let t10: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t11 = splat(3u32);
	x11 = t10 & t11;
	let t12 = Z8;
	let t13 = ceq_r(x11, t12);
	let mut t14 = Z8;
	let t15 = live & t13;
	let t16 = live & !t13;
	{
		t14 = bsl_r(t15, t12, t14);
	}
	if any(&t16) {
		let t17 = splat(1u32);
		let t18 = x11 - t17;
		let t19 = splat(2u32);
		let t20 = t19 * t18;
		let t21 = x7 + t20;
		let t22 = b25_ll_p(l, lid0, t16, t21, x8);
		let t23 = b17_lssls_p(l, lid0, t16, x0, x1, x4, t22, 2u32);
		let t24: R<8> = lo(t23);
		t14 = bsl_r(t16, t24, t14);
	}
	x12 = t14;
	let t25 = splat(2u32);
	let t26 = t25 * x11;
	let t27 = x7 + t26;
	let t28 = b25_ll_p(l, lid0, live, t27, x8);
	let t29 = b17_lssls_p(l, lid0, live, x0, x1, x4, t28, 2u32);
	x13 = lo(t29);
	let t30 = t25 * x10;
	x14 = x7 + t30;
	let t31 = splat(255u32);
	x15 = x3 & t31;
	x16 = 9259542123273814144u64;
	let t32: R<8> = lo(x15);
	x17 = cat_w(t32, Z8) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t33 = live;
	loop {
		// Lanes part: each its own rounds.
		let t34 = clt_r(x19, x13);
		t33 = t33 & t34;
		if !any(&t33) { break; }
		let t35 = x14 + x19;
		let t36 = b25_ll_p(l, lid0, t33, t35, x8);
		x20 = b17_lssls_p(l, lid0, t33, x0, x1, x4, t36, 8u32);
		let t37 = x20 | splat64(x16);
		let t38 = x17 & splat64(!x16);
		x21 = t37 - t38;
		let t39: R<16> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t40 = t39 & x17;
		let t41 = x20 ^ x17;
		let t42 = !t41;
		let t43 = !x21;
		let t44 = t42 & t43;
		let t45 = t40 | t44;
		x22 = splat64(x16) & t45;
		x23 = x13 - x19;
		let t46 = splat(8u32);
		let t47 = cge_r(x23, t46);
		let mut t48 = Z16;
		let t49 = t33 & t47;
		let t50 = t33 & !t47;
		{
			t48 = bsl_w(t49, x22, t48);
		}
		{
			let t51 = t46 * x23;
			let t52: R<8> = lo(t51);
			let t53 = shlv64(splat64(1u64), t52);
			let t54 = t53 - splat64(1u64);
			let t55 = x22 & t54;
			t48 = bsl_w(t50, t55, t48);
		}
		let t56 = b26_l_p(l, lid0, t33, t48);
		let t57 = x18 + t56;
		x18 = bsl_r(t33, t57, x18);
		let t58 = t33 & live;
		x19 = x19 + t46;
	}
	x12 = x18;
	let t59 = b20_lss_p(l, lid0, live, x0, x1, 16u32);
	x24 = t59.wrapping_shr((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t60 = splat(1u32);
	let t61 = x10 - t60;
	let t62 = t25 * t61;
	let t63 = x7 + t62;
	let t64 = b25_ll_p(l, lid0, live, t63, x8);
	let t65 = b17_lssls_p(l, lid0, live, x0, x1, x4, t64, 2u32);
	x25 = lo(t65);
	let t66 = x14 + x25;
	let t67 = splat(x24);
	let t68 = x12 * t67;
	let t69 = t66 + t68;
	x26 = b25_ll_p(l, lid0, live, t69, x8);
	let t70 = b17_lssls_p(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t71 = b16_s_p(l, lid0, live, x24);
	res = t70 & splat64(t71);
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b18_lal136sl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: R<8>, x2: u32, x3: R<8>) -> R<16> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z8; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z16; 4];
	let mut live = k;
	let mut res = Z16;
	x4 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t0 = splat(4u32);
	let t1 = x6 * t0;
	let t2 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x5, t1, 4u32);
	x7 = lo(t2);
	let t3 = x6 * t0;
	let t4 = t3 + t0;
	let t5 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x5, t4, 4u32);
	x8 = lo(t5);
	let t6 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, 4u32);
	let t7 = splat(255u32);
	let t8 = t6 + t7;
	x9 = R(core::array::from_fn(|r| vshlq_u32(t8[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t9 = x6 * t0;
	let t10 = x9 - t9;
	x10 = b24_sl_p(l, lid0, live, 4u32, t10);
	let t11: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t12 = splat(3u32);
	x11 = t11 & t12;
	let t13 = Z8;
	let t14 = ceq_r(x11, t13);
	let mut t15 = Z8;
	let t16 = live & t14;
	let t17 = live & !t14;
	{
		t15 = bsl_r(t16, t13, t15);
	}
	if any(&t17) {
		let t18 = splat(1u32);
		let t19 = x11 - t18;
		let t20 = splat(2u32);
		let t21 = t20 * t19;
		let t22 = x7 + t21;
		let t23 = b25_ll_p(l, lid0, t17, t22, x8);
		let t24 = b17_lal136lls_p(l, lid0, t17, x0, x1b, x1i, x4, t23, 2u32);
		let t25: R<8> = lo(t24);
		t15 = bsl_r(t17, t25, t15);
	}
	x12 = t15;
	let t26 = splat(2u32);
	let t27 = t26 * x11;
	let t28 = x7 + t27;
	let t29 = b25_ll_p(l, lid0, live, t28, x8);
	let t30 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x4, t29, 2u32);
	x13 = lo(t30);
	let t31 = t26 * x10;
	x14 = x7 + t31;
	x15 = x3 & t7;
	x16 = 9259542123273814144u64;
	let t32: R<8> = lo(x15);
	x17 = cat_w(t32, Z8) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t33 = live;
	loop {
		// Lanes part: each its own rounds.
		let t34 = clt_r(x19, x13);
		t33 = t33 & t34;
		if !any(&t33) { break; }
		let t35 = x14 + x19;
		let t36 = b25_ll_p(l, lid0, t33, t35, x8);
		x20 = b17_lal136lls_p(l, lid0, t33, x0, x1b, x1i, x4, t36, 8u32);
		let t37 = x20 | splat64(x16);
		let t38 = x17 & splat64(!x16);
		x21 = t37 - t38;
		let t39: R<16> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t40 = t39 & x17;
		let t41 = x20 ^ x17;
		let t42 = !t41;
		let t43 = !x21;
		let t44 = t42 & t43;
		let t45 = t40 | t44;
		x22 = splat64(x16) & t45;
		x23 = x13 - x19;
		let t46 = splat(8u32);
		let t47 = cge_r(x23, t46);
		let mut t48 = Z16;
		let t49 = t33 & t47;
		let t50 = t33 & !t47;
		{
			t48 = bsl_w(t49, x22, t48);
		}
		{
			let t51 = t46 * x23;
			let t52: R<8> = lo(t51);
			let t53 = shlv64(splat64(1u64), t52);
			let t54 = t53 - splat64(1u64);
			let t55 = x22 & t54;
			t48 = bsl_w(t50, t55, t48);
		}
		let t56 = b26_l_p(l, lid0, t33, t48);
		let t57 = x18 + t56;
		x18 = bsl_r(t33, t57, x18);
		let t58 = t33 & live;
		x19 = x19 + t46;
	}
	x12 = x18;
	let t59 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, 16u32);
	let t60: R<8> = R(core::array::from_fn(|r| vshlq_u32(t59[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))));
	let t61 = splat(15u32);
	x24 = t60 & t61;
	let t62 = splat(1u32);
	let t63 = x10 - t62;
	let t64 = t26 * t63;
	let t65 = x7 + t64;
	let t66 = b25_ll_p(l, lid0, live, t65, x8);
	let t67 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x4, t66, 2u32);
	x25 = lo(t67);
	let t68 = x14 + x25;
	let t69 = x12 * x24;
	let t70 = t68 + t69;
	x26 = b25_ll_p(l, lid0, live, t70, x8);
	let t71 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x4, x26, 8u32);
	let t72 = b16_l_p(l, lid0, live, x24);
	res = t71 & t72;
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b18_lal136r0sl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: u32, x3: R<8>) -> R<16> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z8; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z16; 4];
	let mut live = k;
	let mut res = Z16;
	x4 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t0 = splat(4u32);
	let t1 = x6 * t0;
	let t2 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x5, t1, 4u32);
	x7 = lo(t2);
	let t3 = x6 * t0;
	let t4 = t3 + t0;
	let t5 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x5, t4, 4u32);
	x8 = lo(t5);
	let t6 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 4u32);
	let t7 = splat(255u32);
	let t8 = t6 + t7;
	x9 = R(core::array::from_fn(|r| vshlq_u32(t8[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t9 = x6 * t0;
	let t10 = x9 - t9;
	x10 = b24_sl_p(l, lid0, live, 4u32, t10);
	let t11: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t12 = splat(3u32);
	x11 = t11 & t12;
	let t13 = Z8;
	let t14 = ceq_r(x11, t13);
	let mut t15 = Z8;
	let t16 = live & t14;
	let t17 = live & !t14;
	{
		t15 = bsl_r(t16, t13, t15);
	}
	if any(&t17) {
		let t18 = splat(1u32);
		let t19 = x11 - t18;
		let t20 = splat(2u32);
		let t21 = t20 * t19;
		let t22 = x7 + t21;
		let t23 = b25_ll_p(l, lid0, t17, t22, x8);
		let t24 = b17_lal136r0lls_p(l, lid0, t17, x0, arg0, x1i, x4, t23, 2u32);
		let t25: R<8> = lo(t24);
		t15 = bsl_r(t17, t25, t15);
	}
	x12 = t15;
	let t26 = splat(2u32);
	let t27 = t26 * x11;
	let t28 = x7 + t27;
	let t29 = b25_ll_p(l, lid0, live, t28, x8);
	let t30 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x4, t29, 2u32);
	x13 = lo(t30);
	let t31 = t26 * x10;
	x14 = x7 + t31;
	x15 = x3 & t7;
	x16 = 9259542123273814144u64;
	let t32: R<8> = lo(x15);
	x17 = cat_w(t32, Z8) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t33 = live;
	loop {
		// Lanes part: each its own rounds.
		let t34 = clt_r(x19, x13);
		t33 = t33 & t34;
		if !any(&t33) { break; }
		let t35 = x14 + x19;
		let t36 = b25_ll_p(l, lid0, t33, t35, x8);
		x20 = b17_lal136r0lls_p(l, lid0, t33, x0, arg0, x1i, x4, t36, 8u32);
		let t37 = x20 | splat64(x16);
		let t38 = x17 & splat64(!x16);
		x21 = t37 - t38;
		let t39: R<16> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t40 = t39 & x17;
		let t41 = x20 ^ x17;
		let t42 = !t41;
		let t43 = !x21;
		let t44 = t42 & t43;
		let t45 = t40 | t44;
		x22 = splat64(x16) & t45;
		x23 = x13 - x19;
		let t46 = splat(8u32);
		let t47 = cge_r(x23, t46);
		let mut t48 = Z16;
		let t49 = t33 & t47;
		let t50 = t33 & !t47;
		{
			t48 = bsl_w(t49, x22, t48);
		}
		{
			let t51 = t46 * x23;
			let t52: R<8> = lo(t51);
			let t53 = shlv64(splat64(1u64), t52);
			let t54 = t53 - splat64(1u64);
			let t55 = x22 & t54;
			t48 = bsl_w(t50, t55, t48);
		}
		let t56 = b26_l_p(l, lid0, t33, t48);
		let t57 = x18 + t56;
		x18 = bsl_r(t33, t57, x18);
		let t58 = t33 & live;
		x19 = x19 + t46;
	}
	x12 = x18;
	let t59 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 16u32);
	let t60: R<8> = R(core::array::from_fn(|r| vshlq_u32(t59[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))));
	let t61 = splat(15u32);
	x24 = t60 & t61;
	let t62 = splat(1u32);
	let t63 = x10 - t62;
	let t64 = t26 * t63;
	let t65 = x7 + t64;
	let t66 = b25_ll_p(l, lid0, live, t65, x8);
	let t67 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x4, t66, 2u32);
	x25 = lo(t67);
	let t68 = x14 + x25;
	let t69 = x12 * x24;
	let t70 = t68 + t69;
	x26 = b25_ll_p(l, lid0, live, t70, x8);
	let t71 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x4, x26, 8u32);
	let t72 = b16_l_p(l, lid0, live, x24);
	res = t71 & t72;
	return res;
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b19_sss_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: u32) -> R<16> {
	let mut x3: u32 = 0;
	let [mut x5, mut x6] = [Z8; 2];
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z16;
	if ((x2) == (0u32)) {
		res = splat64(4294967295u64);
		return res;
	}
	x3 = x2.wrapping_sub(1u32);
	x4 = b10_sss_p(l, lid0, live, x0, x1, x3);
	let t0 = splat(1u32);
	let t1 = lo(x4) & t0;
	let t2 = eq64(cat_w(t1, Z8), splat64(0u64));
	let t3 = live & t2;
	{
		let t4 = splat64(x3 as u64);
		res = bsl_w(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = shr64(x4, 2u64 as u32);
		x5 = lo(t5);
		let t6 = x5 - t0;
		let t7 = splat(x2);
		let t8 = cge_r(t6, t7);
		let t9 = live & t8;
		{
			let t10 = splat64(4294967295u64);
			res = bsl_w(t9, t10, res);
			live = live & !t9;
		}
		if any(&live) {
			let t11 = splat(x2);
			x6 = t11 - x5;
			let t12 = splat(2u32);
			let t13 = lo(x4) & t12;
			let t14 = ne64(cat_w(t13, Z8), splat64(0u64));
			let t15 = live & t14;
			{
				let t16 = cat_w(lo(x6), Z8);
				res = bsl_w(t15, t16, res);
				live = live & !t15;
			}
			if any(&live) {
				let t17 = Z8;
				let t18 = ceq_r(x6, t17);
				let t19 = live & t18;
				{
					let t20 = splat64(4294967295u64);
					res = bsl_w(t19, t20, res);
					live = live & !t19;
				}
				if any(&live) {
					let t21: u64 = 1u64.wrapping_shl(32u64 as u32);
					let t22 = splat(t21 as u32);
					let t23 = splat((t21 >> 32) as u32);
					let t24 = t22 | x6;
					let t25 = cat_w(t24, lo(t23));
					res = bsl_w(live, t25, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b19_ssl_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>) -> R<16> {
	let [mut x3, mut x5, mut x6] = [Z8; 3];
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z16;
	let t0 = Z8;
	let t1 = ceq_r(x2, t0);
	let t2 = live & t1;
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(1u32);
		x3 = x2 - t4;
		x4 = b10_ssl_p(l, lid0, live, x0, x1, x3);
		let t5 = lo(x4) & t4;
		let t6 = eq64(cat_w(t5, Z8), splat64(0u64));
		let t7 = live & t6;
		{
			let t8 = cat_w(lo(x3), Z8);
			res = bsl_w(t7, t8, res);
			live = live & !t7;
		}
		if any(&live) {
			let t9 = shr64(x4, 2u64 as u32);
			x5 = lo(t9);
			let t10 = x5 - t4;
			let t11 = cge_r(t10, x2);
			let t12 = live & t11;
			{
				let t13 = splat64(4294967295u64);
				res = bsl_w(t12, t13, res);
				live = live & !t12;
			}
			if any(&live) {
				x6 = x2 - x5;
				let t14 = splat(2u32);
				let t15 = lo(x4) & t14;
				let t16 = ne64(cat_w(t15, Z8), splat64(0u64));
				let t17 = live & t16;
				{
					let t18 = cat_w(lo(x6), Z8);
					res = bsl_w(t17, t18, res);
					live = live & !t17;
				}
				if any(&live) {
					let t19 = ceq_r(x6, t0);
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
						let t25 = t23 | x6;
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

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b19_lal136l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: R<8>, x2: R<8>) -> R<16> {
	let [mut x3, mut x5, mut x6] = [Z8; 3];
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z16;
	let t0 = Z8;
	let t1 = ceq_r(x2, t0);
	let t2 = live & t1;
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(1u32);
		x3 = x2 - t4;
		x4 = b10_lal136l_p(l, lid0, live, x0, x1b, x1i, x3);
		let t5 = lo(x4) & t4;
		let t6 = eq64(cat_w(t5, Z8), splat64(0u64));
		let t7 = live & t6;
		{
			let t8 = cat_w(lo(x3), Z8);
			res = bsl_w(t7, t8, res);
			live = live & !t7;
		}
		if any(&live) {
			let t9 = shr64(x4, 2u64 as u32);
			x5 = lo(t9);
			let t10 = x5 - t4;
			let t11 = cge_r(t10, x2);
			let t12 = live & t11;
			{
				let t13 = splat64(4294967295u64);
				res = bsl_w(t12, t13, res);
				live = live & !t12;
			}
			if any(&live) {
				x6 = x2 - x5;
				let t14 = splat(2u32);
				let t15 = lo(x4) & t14;
				let t16 = ne64(cat_w(t15, Z8), splat64(0u64));
				let t17 = live & t16;
				{
					let t18 = cat_w(lo(x6), Z8);
					res = bsl_w(t17, t18, res);
					live = live & !t17;
				}
				if any(&live) {
					let t19 = ceq_r(x6, t0);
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
						let t25 = t23 | x6;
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

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b19_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<16> {
	let [mut x3, mut x5, mut x6] = [Z8; 3];
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z16;
	let t0 = Z8;
	let t1 = ceq_r(x2, t0);
	let t2 = live & t1;
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(1u32);
		x3 = x2 - t4;
		x4 = b10_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x3);
		let t5 = lo(x4) & t4;
		let t6 = eq64(cat_w(t5, Z8), splat64(0u64));
		let t7 = live & t6;
		{
			let t8 = cat_w(lo(x3), Z8);
			res = bsl_w(t7, t8, res);
			live = live & !t7;
		}
		if any(&live) {
			let t9 = shr64(x4, 2u64 as u32);
			x5 = lo(t9);
			let t10 = x5 - t4;
			let t11 = cge_r(t10, x2);
			let t12 = live & t11;
			{
				let t13 = splat64(4294967295u64);
				res = bsl_w(t12, t13, res);
				live = live & !t12;
			}
			if any(&live) {
				x6 = x2 - x5;
				let t14 = splat(2u32);
				let t15 = lo(x4) & t14;
				let t16 = ne64(cat_w(t15, Z8), splat64(0u64));
				let t17 = live & t16;
				{
					let t18 = cat_w(lo(x6), Z8);
					res = bsl_w(t17, t18, res);
					live = live & !t17;
				}
				if any(&live) {
					let t19 = ceq_r(x6, t0);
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
						let t25 = t23 | x6;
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

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b20_sss_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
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
unsafe fn b20_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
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
unsafe fn b20_lss_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: u32) -> u32 {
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
unsafe fn b20_lal136s_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: R<8>, x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let mut t0: bool = 16u32 != 0u32;
	if t0 {
		t0 = x2 == 12u32;
	}
	let t1: R<8>;
	if t0 {
		t1 = splat(16u32);
	} else {
		let t2 = ix_on(live, x1i);
		t1 = ld_u32(x1b.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8, t2, 136);
	}
	res = t1;
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b20_lal136r0s_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let mut t0: bool = 16u32 != 0u32;
	if t0 {
		t0 = x2 == 12u32;
	}
	let t1: R<8>;
	if t0 {
		t1 = splat(16u32);
	} else {
		let t2 = ix_on(live, x1i);
		t1 = ld_u32(arg0.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8, t2, 136);
	}
	res = t1;
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b21_sss_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = b20_sss_p(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b21_lss_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = b20_lss_p(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b21_lal136s_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: R<8>, x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b21_lal136r0s_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}


/// `ukl_min`.
#[inline(always)]
unsafe fn b22_ls_p(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: u32) -> R<8> {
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
unsafe fn b23_ssss_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = b27_sss_p(l, lid0, live, x0, (x1 as u64).wrapping_add(x2 as u64), x3);
	let t0: u64;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = b28_s_p(l, lid0, live, 8u32.wrapping_mul(x3));
		t0 = x4 & t1;
	}
	res = t0;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b23_ssss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x4 = b27_sss_f(l, lid0, x0, (x1 as u64).wrapping_add(x2 as u64), x3);
	let t0: u64;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = b28_s_f(l, lid0, 8u32.wrapping_mul(x3));
		t0 = x4 & t1;
	}
	res = t0;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b23_lsls_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u32, x2: R<8>, x3: u32) -> R<16> {
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z16;
	x4 = b27_lal1s_p(l, lid0, live, x0, (x1 as u64) as usize as *const u8, x2, x3);
	let t0: R<16>;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = b28_s_p(l, lid0, live, 8u32.wrapping_mul(x3));
		t0 = x4 & splat64(t1);
	}
	res = t0;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b23_llls_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: u32) -> R<16> {
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z16;
	let t0: R<8> = lo(x1);
	let t1: R<8> = lo(x2);
	let t2 = cat_w(t0, Z8) + cat_w(t1, Z8);
	x4 = b27_lls_p(l, lid0, live, x0, t2, x3);
	let t3: R<16>;
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = b28_s_p(l, lid0, live, 8u32.wrapping_mul(x3));
		t3 = x4 & splat64(t4);
	}
	res = t3;
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b24_ss_f(l: &Launch, lid0: u32, x0: u32, x1: u32) -> u32 {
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
unsafe fn b24_sl_p(l: &Launch, lid0: u32, k: R<8>, x0: u32, x1: R<8>) -> R<8> {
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
unsafe fn b25_ll_p(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>) -> R<8> {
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
unsafe fn b26_s_f(l: &Launch, lid0: u32, x0: u64) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = ((x0 as u64).count_ones() as u64) as u32;
	return res;
}

/// `ukl_popcount64`.
#[inline(always)]
unsafe fn b26_l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = R(core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r + 8])))))));
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b27_sss_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: u64, x2: u32) -> u64 {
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
unsafe fn b27_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: u64, x2: u32) -> u64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = splat(u32::MAX);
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
unsafe fn b27_lls_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u32) -> R<16> {
	let mut x4 = Z8;
	let [mut x3, mut x5] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = x0 + x1;
		res = lda_u64(t0, live);
		return res;
	}
	if ((x2) == (4u32)) {
		let t1 = x0 + x1;
		let t2 = lda_u32(t1, live);
		res = cat_w(lo(t2), Z8);
		return res;
	}
	if ((x2) == (2u32)) {
		let t3 = x0 + x1;
		let t4 = lda_u16(t3, live);
		res = cat_w(lo(t4), Z8);
		return res;
	}
	if ((x2) == (1u32)) {
		let t5 = x0 + x1;
		let t6 = lda_u8(t5, live);
		res = cat_w(lo(t6), Z8);
		return res;
	}
	let t7 = x0 + x1;
	let t8 = x0 + x1;
	let t9 = splat(7u32);
	let t10 = lo(t8) & t9;
	let t11: R<8> = lo(t10);
	x3 = t7 - cat_w(t11, Z8);
	let t12 = addrs_w(x3, live);
	let t13 = x0 + x1;
	let t14 = lo(t13) & t9;
	let t15 = splat(8u32);
	x4 = t14 * t15;
	let t16 = ldj_u64(|j| (t12[j] as *const u8) as *const u8);
	let t17: R<8> = lo(x4);
	x5 = shrv64(t16, t17);
	let t18 = Z8;
	let t19 = cne_r(x4, t18);
	let t20 = splat(x2.wrapping_mul(8u32));
	let t21 = x4 + t20;
	let t22 = splat(64u32);
	let t23 = cgt_r(t21, t22);
	let t24 = t19 & t23;
	let mut t25 = Z16;
	let t26 = live & t24;
	let t27 = live & !t24;
	{
		let t28 = x3 + splat64(1u64.wrapping_mul(8u64));
		let t29: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
		let t31 = t22 - x4;
		let t32: R<8> = lo(t31);
		let t33 = shlv64(t30, t32);
		let t34 = x5 | t33;
		t25 = bsl_w(t26, t34, t25);
	}
	{
		t25 = bsl_w(t27, x5, t25);
	}
	res = t25;
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b27_lal1s_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: R<8>, x2: u32) -> R<16> {
	let mut x4 = Z8;
	let [mut x3, mut x5] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0: R<8> = lo(x1i);
		let t1 = splat64(x1b as usize as u64) + cat_w(t0, Z8);
		let t2 = cat_w(lo(t1), hi(t1));
		let t3 = x0 + t2;
		res = lda_u64(t3, live);
		return res;
	}
	if ((x2) == (4u32)) {
		let t4: R<8> = lo(x1i);
		let t5 = splat64(x1b as usize as u64) + cat_w(t4, Z8);
		let t6 = cat_w(lo(t5), hi(t5));
		let t7 = x0 + t6;
		let t8 = lda_u32(t7, live);
		res = cat_w(lo(t8), Z8);
		return res;
	}
	if ((x2) == (2u32)) {
		let t9: R<8> = lo(x1i);
		let t10 = splat64(x1b as usize as u64) + cat_w(t9, Z8);
		let t11 = cat_w(lo(t10), hi(t10));
		let t12 = x0 + t11;
		let t13 = lda_u16(t12, live);
		res = cat_w(lo(t13), Z8);
		return res;
	}
	if ((x2) == (1u32)) {
		let t14: R<8> = lo(x1i);
		let t15 = splat64(x1b as usize as u64) + cat_w(t14, Z8);
		let t16 = cat_w(lo(t15), hi(t15));
		let t17 = x0 + t16;
		let t18 = lda_u8(t17, live);
		res = cat_w(lo(t18), Z8);
		return res;
	}
	let t19: R<8> = lo(x1i);
	let t20 = splat64(x1b as usize as u64) + cat_w(t19, Z8);
	let t21 = cat_w(lo(t20), hi(t20));
	let t22 = x0 + t21;
	let t23: R<8> = lo(x1i);
	let t24 = splat64(x1b as usize as u64) + cat_w(t23, Z8);
	let t25 = cat_w(lo(t24), hi(t24));
	let t26 = x0 + t25;
	let t27 = splat(7u32);
	let t28 = lo(t26) & t27;
	let t29: R<8> = lo(t28);
	x3 = t22 - cat_w(t29, Z8);
	let t30 = addrs_w(x3, live);
	let t31: R<8> = lo(x1i);
	let t32 = splat64(x1b as usize as u64) + cat_w(t31, Z8);
	let t33 = cat_w(lo(t32), hi(t32));
	let t34 = x0 + t33;
	let t35 = lo(t34) & t27;
	let t36 = splat(8u32);
	x4 = t35 * t36;
	let t37 = ldj_u64(|j| (t30[j] as *const u8) as *const u8);
	let t38: R<8> = lo(x4);
	x5 = shrv64(t37, t38);
	let t39 = Z8;
	let t40 = cne_r(x4, t39);
	let t41 = splat(x2.wrapping_mul(8u32));
	let t42 = x4 + t41;
	let t43 = splat(64u32);
	let t44 = cgt_r(t42, t43);
	let t45 = t40 & t44;
	let mut t46 = Z16;
	let t47 = live & t45;
	let t48 = live & !t45;
	{
		let t49 = x3 + splat64(1u64.wrapping_mul(8u64));
		let t50: [usize; 32] = core::array::from_fn(|j| t30[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t51 = ldj_u64(|j| (t50[j] as *const u8) as *const u8);
		let t52 = t43 - x4;
		let t53: R<8> = lo(t52);
		let t54 = shlv64(t51, t53);
		let t55 = x5 | t54;
		t46 = bsl_w(t47, t55, t46);
	}
	{
		t46 = bsl_w(t48, x5, t46);
	}
	res = t46;
	return res;
}

/// `ukl_mask64`.
#[inline(always)]
unsafe fn b28_s_p(l: &Launch, lid0: u32, k: R<8>, x0: u32) -> u64 {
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
unsafe fn b28_s_f(l: &Launch, lid0: u32, x0: u32) -> u64 {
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

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn label_parents_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let x2: *const u8 = *argv.add(2);
	let arg3: *const u8 = (*argv.add(3) as *const *const u8).read_unaligned();
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let x5: u32 = (*argv.add(5) as *const u32).read_unaligned();
	let mut tg = [0u64; 1153];
	let arg6: *const u8 = tg.as_mut_ptr() as *const u8;
	let mut t1265: bool = !arg4.is_null();
	if t1265 {
		let mut t1266: bool = l.group[0] >= (arg4.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t1266 {
			t1266 = l.group[1] >= (arg4.wrapping_add((x5.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t1267: bool = t1266;
		if !t1267 {
			t1267 = l.group[2] >= (arg4.wrapping_add((x5.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t1265 = t1267;
	}
	if t1265 {
		return;
	}
	// Phases: each chunk's, then the next phase's (its barriers).
	let mut state: Vec<u8> = Vec::with_capacity(n.div_ceil(32) as usize * 7680);
	let st: *mut u8 = state.as_mut_ptr();
	{
		let phase = 0u32;
		let mut lid0 = 0u32;
		while lid0 + 32 <= n {
			let mut live = splat(u32::MAX);
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1sr3r6o6gsi_f(l, lid0, arg0, arg1, x2, arg3, arg6, arg6.wrapping_add(8192), l.group[0], lid0, phase, st.add((lid0 / 32) as usize * 7680));
			}
			lid0 += 32;
		}
		if lid0 < n {
			// Lanes part: the group's last threads, those under `n`.
			let t1268: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
			let mut live = t1268;
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1sr3r6o6gsi_p(l, lid0, live, arg0, arg1, x2, arg3, arg6, arg6.wrapping_add(8192), l.group[0], lid0, phase, st.add((lid0 / 32) as usize * 7680));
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
				b0_r0r1sr3r6o6gsi_f(l, lid0, arg0, arg1, x2, arg3, arg6, arg6.wrapping_add(8192), l.group[0], lid0, phase, st.add((lid0 / 32) as usize * 7680));
			}
			lid0 += 32;
		}
		if lid0 < n {
			// Lanes part: the group's last threads, those under `n`.
			let t1269: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
			let mut live = t1269;
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1sr3r6o6gsi_p(l, lid0, live, arg0, arg1, x2, arg3, arg6, arg6.wrapping_add(8192), l.group[0], lid0, phase, st.add((lid0 / 32) as usize * 7680));
			}
		}
	}
	{
		let phase = 2u32;
		let mut lid0 = 0u32;
		while lid0 + 32 <= n {
			let mut live = splat(u32::MAX);
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1sr3r6o6gsi_f(l, lid0, arg0, arg1, x2, arg3, arg6, arg6.wrapping_add(8192), l.group[0], lid0, phase, st.add((lid0 / 32) as usize * 7680));
			}
			lid0 += 32;
		}
		if lid0 < n {
			// Lanes part: the group's last threads, those under `n`.
			let t1270: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
			let mut live = t1270;
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1sr3r6o6gsi_p(l, lid0, live, arg0, arg1, x2, arg3, arg6, arg6.wrapping_add(8192), l.group[0], lid0, phase, st.add((lid0 / 32) as usize * 7680));
			}
		}
	}
	{
		let phase = 3u32;
		let mut lid0 = 0u32;
		while lid0 + 32 <= n {
			let mut live = splat(u32::MAX);
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1sr3r6o6gsi_f(l, lid0, arg0, arg1, x2, arg3, arg6, arg6.wrapping_add(8192), l.group[0], lid0, phase, st.add((lid0 / 32) as usize * 7680));
			}
			lid0 += 32;
		}
		if lid0 < n {
			// Lanes part: the group's last threads, those under `n`.
			let t1271: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
			let mut live = t1271;
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1sr3r6o6gsi_p(l, lid0, live, arg0, arg1, x2, arg3, arg6, arg6.wrapping_add(8192), l.group[0], lid0, phase, st.add((lid0 / 32) as usize * 7680));
			}
		}
	}
	{
		let phase = 4u32;
		let mut lid0 = 0u32;
		while lid0 + 32 <= n {
			let mut live = splat(u32::MAX);
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1sr3r6o6gsi_f(l, lid0, arg0, arg1, x2, arg3, arg6, arg6.wrapping_add(8192), l.group[0], lid0, phase, st.add((lid0 / 32) as usize * 7680));
			}
			lid0 += 32;
		}
		if lid0 < n {
			// Lanes part: the group's last threads, those under `n`.
			let t1272: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
			let mut live = t1272;
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1sr3r6o6gsi_p(l, lid0, live, arg0, arg1, x2, arg3, arg6, arg6.wrapping_add(8192), l.group[0], lid0, phase, st.add((lid0 / 32) as usize * 7680));
			}
		}
	}
	{
		let phase = 5u32;
		let mut lid0 = 0u32;
		while lid0 + 32 <= n {
			let mut live = splat(u32::MAX);
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1sr3r6o6gsi_f(l, lid0, arg0, arg1, x2, arg3, arg6, arg6.wrapping_add(8192), l.group[0], lid0, phase, st.add((lid0 / 32) as usize * 7680));
			}
			lid0 += 32;
		}
		if lid0 < n {
			// Lanes part: the group's last threads, those under `n`.
			let t1273: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
			let mut live = t1273;
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1sr3r6o6gsi_p(l, lid0, live, arg0, arg1, x2, arg3, arg6, arg6.wrapping_add(8192), l.group[0], lid0, phase, st.add((lid0 / 32) as usize * 7680));
			}
		}
	}
	{
		let phase = 6u32;
		let mut lid0 = 0u32;
		while lid0 + 32 <= n {
			let mut live = splat(u32::MAX);
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1sr3r6o6gsi_f(l, lid0, arg0, arg1, x2, arg3, arg6, arg6.wrapping_add(8192), l.group[0], lid0, phase, st.add((lid0 / 32) as usize * 7680));
			}
			lid0 += 32;
		}
		if lid0 < n {
			// Lanes part: the group's last threads, those under `n`.
			let t1274: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
			let mut live = t1274;
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1sr3r6o6gsi_p(l, lid0, live, arg0, arg1, x2, arg3, arg6, arg6.wrapping_add(8192), l.group[0], lid0, phase, st.add((lid0 / 32) as usize * 7680));
			}
		}
	}
}
